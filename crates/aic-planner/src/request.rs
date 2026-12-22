//! 静态产线规划请求模型、组合配方编译与规则合并逻辑。
//!
//! 统一将原子配方与组合配方（内置 + 自定义）编译为可调度工艺单元 `ProcessDef`，
//! 并结合地区约束、配方覆写、禁用列表与上限覆写生成只读规则上下文。

use std::collections::{BTreeMap, BTreeSet};

use aic_data::{
    BuildingId, BuildingMode, CATALOG, EnvironmentEmitterDef, EnvironmentKind, FormationEmitterDef,
    FormationKind, ItemId, ItemMatter, RecipeDef, RecipeId, RegionDef, RegionId,
    environment_domain, formation_domain,
};
use serde::{Deserialize, Serialize};

use crate::EPS;
use crate::error::PlanError;

/// 单个目标产物的每分钟期望产出速率。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanTarget {
    /// 目标产物强类型标识。
    pub item: ItemId,
    /// 目标速率（个/分钟）。
    pub rate_per_min: f64,
}

/// 规划器统一调度的工艺标识（原子配方或组合配方）。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessId {
    /// 游戏内真实单机原子配方。
    Atomic(RecipeId),
    /// 内置或用户自定义的组合配方（按英文标识索引）。
    Composite(String),
}

impl From<RecipeId> for ProcessId {
    fn from(rid: RecipeId) -> Self {
        Self::Atomic(rid)
    }
}

/// 用户自定义的组合配方（按固定台数比例组合多条原子配方）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomCompositeRecipe {
    /// 组合配方唯一标识（可在配方覆写与禁用列表中引用）。
    pub id: String,
    /// 组合配方中文展示名称。
    pub name: String,
    /// 成员原子配方及单个组合单位的理论台数比例。
    pub members: Vec<(RecipeId, f64)>,
}

/// 静态产线规划请求。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanRequest {
    /// 目标工业地区（决定管道能力、资源配额与设备上限）。
    pub region: RegionId,
    /// 目标产物与期望净产出速率列表。
    pub targets: Vec<PlanTarget>,
    /// 中间或共享产物的稳态总产速控制项（锁定该物品全区稳态总产出速率）。
    #[serde(default)]
    pub production_targets: BTreeMap<ItemId, f64>,
    /// 用户自定义的组合配方列表。
    #[serde(default)]
    pub custom_composites: Vec<CustomCompositeRecipe>,
    /// 用户自定义配方优先级链覆写（顺序由高到低，支持原子配方与组合配方）。
    #[serde(default)]
    pub recipe_overrides: BTreeMap<ItemId, Vec<ProcessId>>,
    /// 用户显式禁用的原子配方或组合配方集合。
    #[serde(default)]
    pub disabled_recipes: BTreeSet<ProcessId>,
    /// 视作外部已有库存直供的物品集合（不再向上展开生产链）。
    #[serde(default)]
    pub external_inputs: BTreeSet<ItemId>,
    /// 地区建筑数量上限覆写（`None` 表示取消对应上限）。
    #[serde(default)]
    pub building_limit_overrides: BTreeMap<BuildingId, Option<u32>>,
    /// 地区自然资源供应上限覆写（`None` 表示不设上限）。
    #[serde(default)]
    pub resource_limit_overrides: BTreeMap<ItemId, Option<f64>>,
    /// 是否强制执行地区设备数量上限截断回退（默认 `true`）。
    #[serde(default = "default_true")]
    pub enforce_building_limits: bool,
}

fn default_true() -> bool {
    true
}

impl PlanRequest {
    /// 构造一个指定地区与目标列表的默认规划请求。
    pub fn new(region: RegionId, targets: Vec<PlanTarget>) -> Self {
        Self {
            region,
            targets,
            production_targets: BTreeMap::new(),
            custom_composites: Vec::new(),
            recipe_overrides: BTreeMap::new(),
            disabled_recipes: BTreeSet::new(),
            external_inputs: BTreeSet::new(),
            building_limit_overrides: BTreeMap::new(),
            resource_limit_overrides: BTreeMap::new(),
            enforce_building_limits: true,
        }
    }
}

/// 编译后的统一可调度工艺单元（原子配方与组合配方采用同一数学表示）。
#[derive(Debug, Clone)]
pub(crate) struct ProcessDef {
    /// 工艺唯一标识。
    pub id: ProcessId,
    /// 中文展示名。
    pub name: String,
    /// 成员原子配方与单个工艺单位对应的理论台数比例（原子配方即为 `[(rid, 1.0)]`）。
    pub members: Vec<(RecipeId, f64)>,
    /// 单个工艺单位合并抵消后的净工艺输入速率（个/分钟）。
    pub net_inputs: Vec<(ItemId, f64)>,
    /// 单个工艺单位合并抵消后的净产出速率（个/分钟）。
    pub net_outputs: Vec<(ItemId, f64)>,
    /// 单个工艺单位涉及的建筑台数权重（用于地区建筑上限截断）。
    pub building_weights: BTreeMap<BuildingId, f64>,
}

impl ProcessDef {
    /// 由单条原子配方构造工艺单元。
    pub fn from_atomic(recipe: &RecipeDef) -> Self {
        let mut net_inputs = Vec::new();
        let mut net_outputs = Vec::new();
        for input in recipe.inputs {
            let net =
                recipe.input_rate_per_min(input.item) - recipe.output_rate_per_min(input.item);
            if net > EPS {
                net_inputs.push((input.item, net));
            }
        }
        for (item, _) in recipe.expected_outputs() {
            let net = recipe.output_rate_per_min(item) - recipe.input_rate_per_min(item);
            if net > EPS {
                net_outputs.push((item, net));
            }
        }
        let mut building_weights = BTreeMap::new();
        building_weights.insert(recipe.default_building(), 1.0);
        Self {
            id: ProcessId::Atomic(recipe.id),
            name: recipe.name.to_string(),
            members: vec![(recipe.id, 1.0)],
            net_inputs,
            net_outputs,
            building_weights,
        }
    }

    /// 由多条原子配方按固定台数比例线性合成组合工艺单元。
    pub fn from_composite(id: String, name: String, members: Vec<(RecipeId, f64)>) -> Self {
        let mut net_balance: BTreeMap<ItemId, f64> = BTreeMap::new();
        let mut building_weights: BTreeMap<BuildingId, f64> = BTreeMap::new();

        for &(rid, ratio) in &members {
            let r = CATALOG.recipe(rid);
            *building_weights.entry(r.default_building()).or_insert(0.0) += ratio;
            for input in r.inputs {
                *net_balance.entry(input.item).or_insert(0.0) -=
                    ratio * r.input_rate_per_min(input.item);
            }
            for (item, _) in r.expected_outputs() {
                *net_balance.entry(item).or_insert(0.0) += ratio * r.output_rate_per_min(item);
            }
        }

        let mut net_inputs = Vec::new();
        let mut net_outputs = Vec::new();
        for (item, delta) in net_balance {
            if delta > 1e-6 {
                net_outputs.push((item, delta));
            } else if delta < -1e-6 {
                net_inputs.push((item, -delta));
            }
        }

        Self {
            id: ProcessId::Composite(id),
            name,
            members,
            net_inputs,
            net_outputs,
            building_weights,
        }
    }

    /// 判断是否为组合工艺（包含多条成员配方或显式组合标识）。
    pub fn is_composite(&self) -> bool {
        matches!(self.id, ProcessId::Composite(_))
    }

    /// 查询该工艺单位对指定物品的净产出速率（个/分钟）。
    pub fn net_output_of(&self, item: ItemId) -> f64 {
        self.net_outputs
            .iter()
            .find_map(|&(id, rate)| (id == item).then_some(rate))
            .unwrap_or(0.0)
    }

    /// 查询该工艺单位对指定物品的净消耗速率（个/分钟）。
    pub fn net_input_of(&self, item: ItemId) -> f64 {
        self.net_inputs
            .iter()
            .find_map(|&(id, rate)| (id == item).then_some(rate))
            .unwrap_or(0.0)
    }
}

/// 规则合并后的规划上下文（只读，供展开器与闭环求解器复用）。
#[derive(Debug, Clone)]
pub(crate) struct EffectiveRules {
    /// 当前地区标识。
    pub region: RegionId,
    /// 合并后的有效建筑上限（仅在 `enforce_building_limits` 为 `true` 时生效）。
    pub building_limits: BTreeMap<BuildingId, u32>,
    /// 合并后的自然资源供应上限（用于报表占比与超限告警）。
    pub resource_limits: BTreeMap<ItemId, f64>,
    /// 外部直供物品集合。
    pub external_inputs: BTreeSet<ItemId>,
    /// 仅作为其他配方副产物出现、无独立主生产路线的物品集合。
    pub byproduct_only_items: BTreeSet<ItemId>,
    /// 当前地区和禁用规则下允许执行的底层原子配方集合。
    pub allowed_atomic: BTreeSet<RecipeId>,
    /// 当前规则下为每类气体环境需求选定的发射设备。
    pub environment_emitters: BTreeMap<EnvironmentKind, BuildingId>,
    /// 当前规则下为每个阵列相位选定的阵列来源设备。
    pub formation_emitters: BTreeMap<FormationKind, BuildingId>,
    /// 全量已注册的工艺单元字典（原子 + 内置组合 + 用户自定义组合）。
    pub processes: BTreeMap<ProcessId, ProcessDef>,
    /// 每个物品合并后的最终有序候选工艺列表。
    pub candidates_by_item: BTreeMap<ItemId, Vec<ProcessId>>,
}

/// 规划请求可接受的最小正目标速率（避免低于求解精度被静默吞成空报告）。
pub const MIN_TARGET_RATE: f64 = 1e-4;
/// 规划请求可接受的最大单项目标速率（每分钟件数，防止极端数值导致台数与功率溢出）。
pub const MAX_TARGET_RATE: f64 = 1e6;
/// 自定义组合配方单个成员允许的最大台数比例。
const MAX_COMPOSITE_RATIO: f64 = 1e6;
/// 资源上限覆写允许的最大有限速率。
const MAX_RESOURCE_LIMIT: f64 = 1e9;

impl EffectiveRules {
    /// 返回当前规则下用于满足某类环境需求的发射设备。
    pub fn environment_emitter(&self, kind: EnvironmentKind) -> Option<BuildingId> {
        self.environment_emitters.get(&kind).copied()
    }

    /// 返回当前规则下用于提供某阵列类型的阵列来源设备。
    pub fn formation_emitter(&self, kind: FormationKind) -> Option<BuildingId> {
        self.formation_emitters.get(&kind).copied()
    }

    /// 校验请求并与 `aic-data` 默认规则合并，构建确定性规划规则上下文。
    pub fn build(request: &PlanRequest) -> Result<Self, PlanError> {
        validate_request(request)?;
        let processes = build_processes(request)?;
        let region_def = CATALOG.region(request.region);
        let building_limits = merge_building_limits(request, region_def);
        let resource_limits = merge_resource_limits(request, region_def);
        let allowed_atomic = prune_allowed_atomic(request, region_def, &building_limits);
        let environment_emitters =
            resolve_environment_emitters(&allowed_atomic, region_def, &building_limits);
        let formation_emitters =
            resolve_formation_emitters(&allowed_atomic, region_def, &building_limits);
        let allowed_processes = filter_allowed_processes(request, &processes, &allowed_atomic);
        let byproduct_only_items = find_byproduct_only_items(request, &allowed_atomic);
        let candidates_by_item = build_candidates(request, &processes, &allowed_processes);

        Ok(Self {
            region: request.region,
            building_limits,
            resource_limits,
            external_inputs: request.external_inputs.clone(),
            byproduct_only_items,
            allowed_atomic,
            environment_emitters,
            formation_emitters,
            processes,
            candidates_by_item,
        })
    }

    /// 获取已注册的工艺单元定义。
    pub fn process(&self, id: &ProcessId) -> &ProcessDef {
        self.processes
            .get(id)
            .expect("活跃 ProcessId 必已注册在 EffectiveRules::processes 中")
    }

    /// 获取某物品在当前规则下的候选工艺列表（按优先级从高到低）。
    pub fn candidates(&self, item: ItemId) -> &[ProcessId] {
        self.candidates_by_item
            .get(&item)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// 判断某候选工艺在生产 `target_item` 时是否受副产物供给池限流。
    pub fn byproduct_limiting_inputs(
        &self,
        target_item: ItemId,
        candidate_idx: usize,
        proc_def: &ProcessDef,
    ) -> Vec<(ItemId, f64)> {
        let later_candidates = &self.candidates(target_item)[candidate_idx + 1..];
        if later_candidates.is_empty() {
            return Vec::new();
        }
        let mut limiting = Vec::new();
        for &(input_item, net_in) in &proc_def.net_inputs {
            if !self.byproduct_only_items.contains(&input_item) || net_in <= EPS {
                continue;
            }
            let has_fallback_without_b = later_candidates
                .iter()
                .any(|later_pid| self.process(later_pid).net_input_of(input_item) <= EPS);
            if has_fallback_without_b {
                limiting.push((input_item, net_in));
            }
        }
        limiting
    }
}

/// 校验目标速率、资源上限覆写的基本合法性。
fn validate_request(request: &PlanRequest) -> Result<(), PlanError> {
    if request.targets.is_empty() && request.production_targets.is_empty() {
        return Err(PlanError::EmptyTargets);
    }
    for target in &request.targets {
        if !target.rate_per_min.is_finite()
            || target.rate_per_min < MIN_TARGET_RATE
            || target.rate_per_min > MAX_TARGET_RATE
        {
            return Err(PlanError::InvalidTargetRate {
                item: CATALOG.item(target.item).name,
                rate: target.rate_per_min,
            });
        }
    }
    for (&item, &rate) in &request.production_targets {
        if !rate.is_finite() || !(MIN_TARGET_RATE..=MAX_TARGET_RATE).contains(&rate) {
            return Err(PlanError::InvalidTargetRate {
                item: CATALOG.item(item).name,
                rate,
            });
        }
    }
    for (&item, &limit_opt) in &request.resource_limit_overrides {
        if let Some(limit) = limit_opt
            && (!limit.is_finite() || !(0.0..=MAX_RESOURCE_LIMIT).contains(&limit))
        {
            return Err(PlanError::InvalidResourceLimit {
                item: CATALOG.item(item).name,
                limit,
            });
        }
    }
    Ok(())
}

/// 注册全部原子配方、内置组合配方与用户自定义组合配方，并校验配方覆写。
fn build_processes(request: &PlanRequest) -> Result<BTreeMap<ProcessId, ProcessDef>, PlanError> {
    let mut processes: BTreeMap<ProcessId, ProcessDef> = BTreeMap::new();
    for recipe in CATALOG.recipes() {
        if recipe.kind.is_delivery() {
            continue;
        }
        let def = ProcessDef::from_atomic(recipe);
        processes.insert(def.id.clone(), def);
    }
    for comp in CATALOG.composite_recipes() {
        let members: Vec<(RecipeId, f64)> = comp
            .members
            .iter()
            .map(|m| (m.recipe, m.machines))
            .collect();
        let def = ProcessDef::from_composite(comp.id.to_string(), comp.name.to_string(), members);
        processes.insert(def.id.clone(), def);
    }
    for custom in &request.custom_composites {
        let id = custom.id.trim();
        let name = custom.name.trim();
        if id.is_empty() || name.is_empty() {
            return Err(PlanError::InvalidCompositeRecipe {
                name: custom.name.clone(),
                reason: "标识与名称均不能为空".to_string(),
            });
        }
        if custom.members.is_empty() {
            return Err(PlanError::InvalidCompositeRecipe {
                name: name.to_string(),
                reason: "成员配方列表不能为空".to_string(),
            });
        }
        for &(rid, ratio) in &custom.members {
            if !ratio.is_finite() || ratio <= 0.0 || ratio > MAX_COMPOSITE_RATIO {
                return Err(PlanError::InvalidCompositeRecipe {
                    name: name.to_string(),
                    reason: format!(
                        "成员「{}」的台数比例必须为不超过 {MAX_COMPOSITE_RATIO:.0} 的正有限数（当前为 {ratio}）",
                        CATALOG.recipe(rid).name
                    ),
                });
            }
        }
        let pid = ProcessId::Composite(id.to_string());
        if processes.contains_key(&pid) {
            return Err(PlanError::InvalidCompositeRecipe {
                name: name.to_string(),
                reason: format!("组合标识「{id}」已存在"),
            });
        }
        let def =
            ProcessDef::from_composite(id.to_string(), name.to_string(), custom.members.clone());
        if def.net_outputs.is_empty() {
            return Err(PlanError::InvalidCompositeRecipe {
                name: name.to_string(),
                reason: "合并抵消后没有任何净产出物品".to_string(),
            });
        }
        processes.insert(pid, def);
    }

    for (&item, procs) in &request.recipe_overrides {
        for pid in procs {
            let proc_def = processes.get(pid).ok_or_else(|| match pid {
                ProcessId::Composite(id) => PlanError::UnknownCompositeRecipe { id: id.clone() },
                ProcessId::Atomic(rid) => PlanError::InvalidRecipeOverride {
                    item: CATALOG.item(item).name,
                    recipe: CATALOG.recipe(*rid).name.to_string(),
                },
            })?;
            if proc_def.net_output_of(item) <= EPS {
                return Err(PlanError::InvalidRecipeOverride {
                    item: CATALOG.item(item).name,
                    recipe: proc_def.name.clone(),
                });
            }
        }
    }
    for pid in &request.disabled_recipes {
        if !processes.contains_key(pid) {
            return Err(match pid {
                ProcessId::Composite(id) => PlanError::UnknownCompositeRecipe { id: id.clone() },
                ProcessId::Atomic(rid) => PlanError::InvalidDisabledRecipe {
                    recipe: CATALOG.recipe(*rid).name.to_string(),
                },
            });
        }
    }
    Ok(processes)
}

/// 合并地区默认建筑上限与请求覆写。
fn merge_building_limits(
    request: &PlanRequest,
    region_def: &RegionDef,
) -> BTreeMap<BuildingId, u32> {
    let mut limits = BTreeMap::new();
    if !request.enforce_building_limits {
        return limits;
    }
    for &(building, limit) in region_def.building_limits {
        limits.insert(building, limit);
    }
    for (&building, &override_opt) in &request.building_limit_overrides {
        match override_opt {
            Some(limit) => {
                limits.insert(building, limit);
            }
            None => {
                limits.remove(&building);
            }
        }
    }
    limits
}

/// 合并地区默认资源上限与请求覆写。
fn merge_resource_limits(request: &PlanRequest, region_def: &RegionDef) -> BTreeMap<ItemId, f64> {
    let mut limits = BTreeMap::new();
    for limit in region_def.resource_limits {
        limits.insert(limit.item, limit.per_min);
    }
    for (&item, &override_opt) in &request.resource_limit_overrides {
        match override_opt {
            Some(limit) => {
                limits.insert(item, limit);
            }
            None => {
                limits.remove(&item);
            }
        }
    }
    limits
}

/// 判断某个气体环境激发设备在当前规则下是否真正可用。
fn environment_emitter_available(
    kind: EnvironmentKind,
    emitter: &EnvironmentEmitterDef,
    allowed_atomic: &BTreeSet<RecipeId>,
    building_limits: &BTreeMap<BuildingId, u32>,
    region_def: &RegionDef,
) -> bool {
    let building = CATALOG.building(emitter.building);
    let cap_ok = building_limits
        .get(&emitter.building)
        .is_none_or(|&lim| lim > 0);
    let pipe_ok = region_def.supports_pipes || building.modes.contains(&BuildingMode::Normal);
    let maint_ok = emitter.maintenance_recipes.iter().any(|&mid| {
        allowed_atomic.contains(&mid)
            && CATALOG.recipe(mid).buildings.contains(&emitter.building)
            && CATALOG.recipe(mid).kind.emitted_environment() == Some(kind)
    });
    cap_ok && pipe_ok && maint_ok
}

/// 为某类气体环境需求选择当前规则下可用的激发设备：优先能力表标记的默认设备，否则取首个可用候选。
fn select_environment_emitter(
    kind: EnvironmentKind,
    allowed_atomic: &BTreeSet<RecipeId>,
    region_def: &RegionDef,
    building_limits: &BTreeMap<BuildingId, u32>,
) -> Option<&'static EnvironmentEmitterDef> {
    let emitters = environment_domain(kind).emitters;
    let is_available = |emitter: &EnvironmentEmitterDef| {
        environment_emitter_available(kind, emitter, allowed_atomic, building_limits, region_def)
    };
    emitters
        .iter()
        .find(|emitter| emitter.preferred && is_available(emitter))
        .or_else(|| emitters.iter().find(|emitter| is_available(emitter)))
}

/// 为每类气体环境需求固定规划期间使用的激发设备。
fn resolve_environment_emitters(
    allowed_atomic: &BTreeSet<RecipeId>,
    region_def: &RegionDef,
    building_limits: &BTreeMap<BuildingId, u32>,
) -> BTreeMap<EnvironmentKind, BuildingId> {
    EnvironmentKind::ALL
        .iter()
        .copied()
        .filter_map(|kind| {
            select_environment_emitter(kind, allowed_atomic, region_def, building_limits)
                .map(|emitter| (kind, emitter.building))
        })
        .collect()
}

/// 判断某个阵列来源设备（明晦炉）在当前规则下是否真正可用。
fn formation_emitter_available(
    emitter: &FormationEmitterDef,
    allowed_atomic: &BTreeSet<RecipeId>,
    building_limits: &BTreeMap<BuildingId, u32>,
    region_def: &RegionDef,
) -> bool {
    let building = CATALOG.building(emitter.building);
    let cap_ok = building_limits
        .get(&emitter.building)
        .is_none_or(|&lim| lim > 0);
    let pipe_ok = region_def.supports_pipes || building.modes.contains(&BuildingMode::Normal);
    let maint_ok = emitter.maintenance_recipes.iter().any(|&mid| {
        allowed_atomic.contains(&mid)
            && CATALOG.recipe(mid).buildings.contains(&emitter.building)
            && CATALOG.recipe(mid).kind.is_formation_maintenance()
    });
    cap_ok && pipe_ok && maint_ok
}

/// 为某阵列类型选择当前规则下可用的阵列来源设备：优先默认设备，否则取首个可用候选。
fn select_formation_emitter(
    kind: FormationKind,
    allowed_atomic: &BTreeSet<RecipeId>,
    region_def: &RegionDef,
    building_limits: &BTreeMap<BuildingId, u32>,
) -> Option<&'static FormationEmitterDef> {
    let emitters = formation_domain(kind).emitters;
    let is_available = |emitter: &FormationEmitterDef| {
        formation_emitter_available(emitter, allowed_atomic, building_limits, region_def)
    };
    emitters
        .iter()
        .find(|emitter| emitter.preferred && is_available(emitter))
        .or_else(|| emitters.iter().find(|emitter| is_available(emitter)))
}

/// 为每种阵列类型固定规划期间使用的阵列来源设备。
fn resolve_formation_emitters(
    allowed_atomic: &BTreeSet<RecipeId>,
    region_def: &RegionDef,
    building_limits: &BTreeMap<BuildingId, u32>,
) -> BTreeMap<FormationKind, BuildingId> {
    FormationKind::ALL
        .iter()
        .copied()
        .filter_map(|kind| {
            select_formation_emitter(kind, allowed_atomic, region_def, building_limits)
                .map(|emitter| (kind, emitter.building))
        })
        .collect()
}

/// 初筛并迭代剪枝地区允许、且所有投入都可由外部输入或允许配方获得的原子配方。
fn prune_allowed_atomic(
    request: &PlanRequest,
    region_def: &RegionDef,
    building_limits: &BTreeMap<BuildingId, u32>,
) -> BTreeSet<RecipeId> {
    let mut allowed: BTreeSet<RecipeId> = CATALOG
        .recipes()
        .filter(|r| !r.kind.is_delivery())
        .filter(|r| !request.disabled_recipes.contains(&ProcessId::Atomic(r.id)))
        .filter(|r| is_recipe_allowed_in_region(r, region_def.supports_pipes))
        .filter(|r| {
            r.buildings
                .iter()
                .any(|building| building_limits.get(&building).copied() != Some(0))
        })
        .map(|r| r.id)
        .collect();

    loop {
        let mut producible: BTreeSet<ItemId> = request.external_inputs.clone();
        for &rid in &allowed {
            let r = CATALOG.recipe(rid);
            for (item, _) in r.expected_outputs() {
                if r.output_rate_per_min(item) > r.input_rate_per_min(item) {
                    producible.insert(item);
                }
            }
        }

        let before = allowed.len();
        let snapshot_allowed = allowed.clone();
        allowed.retain(|&rid| {
            let r = CATALOG.recipe(rid);
            let inputs_ok = r.inputs.iter().all(|i| producible.contains(&i.item));
            let acts_ok = r
                .activation_inputs
                .iter()
                .all(|a| producible.contains(&a.item));
            let env_ok = match r.environment {
                Some(env) => select_environment_emitter(
                    env.kind,
                    &snapshot_allowed,
                    region_def,
                    building_limits,
                )
                .is_some(),
                None => true,
            };
            let formation_ok = match r.formation {
                Some(requirement) => select_formation_emitter(
                    requirement.kind,
                    &snapshot_allowed,
                    region_def,
                    building_limits,
                )
                .is_some(),
                None => true,
            };
            inputs_ok && acts_ok && env_ok && formation_ok
        });
        if allowed.len() == before {
            break;
        }
    }
    allowed
}

/// 保留所有成员原子配方均可用、且自身未被禁用的组合或原子工艺。
fn filter_allowed_processes(
    request: &PlanRequest,
    processes: &BTreeMap<ProcessId, ProcessDef>,
    allowed_atomic: &BTreeSet<RecipeId>,
) -> BTreeSet<ProcessId> {
    processes
        .iter()
        .filter(|(pid, def)| {
            !request.disabled_recipes.contains(*pid)
                && def
                    .members
                    .iter()
                    .all(|(rid, _)| allowed_atomic.contains(rid))
        })
        .map(|(pid, _)| pid.clone())
        .collect()
}

/// 识别仅作为其他配方副产物出现、没有独立主生产路线的物品。
fn find_byproduct_only_items(
    request: &PlanRequest,
    allowed_atomic: &BTreeSet<RecipeId>,
) -> BTreeSet<ItemId> {
    let mut byproduct_only = BTreeSet::new();
    for &item in ItemId::ALL {
        if request.external_inputs.contains(&item) || request.recipe_overrides.contains_key(&item) {
            continue;
        }
        let producers: Vec<&RecipeDef> = allowed_atomic
            .iter()
            .map(|&rid| CATALOG.recipe(rid))
            .filter(|r| r.output_rate_per_min(item) > r.input_rate_per_min(item))
            .collect();
        if producers.is_empty() {
            continue;
        }
        let has_primary_producer = producers.iter().any(|r| r.has_primary_output(item));
        if !has_primary_producer {
            byproduct_only.insert(item);
        }
    }
    byproduct_only
}

/// 为所有物品构建最终有序候选工艺链，默认优先挂载内置标准组合配方。
fn build_candidates(
    request: &PlanRequest,
    processes: &BTreeMap<ProcessId, ProcessDef>,
    allowed_processes: &BTreeSet<ProcessId>,
) -> BTreeMap<ItemId, Vec<ProcessId>> {
    let mut candidates_by_item = BTreeMap::new();
    for &item in ItemId::ALL {
        if request.external_inputs.contains(&item) {
            candidates_by_item.insert(item, Vec::new());
            continue;
        }
        let raw_order: Vec<ProcessId> = match request.recipe_overrides.get(&item) {
            Some(custom) => custom.clone(),
            None => {
                let mut list = Vec::new();
                if let Some(comp) = CATALOG.default_composite_for(item) {
                    list.push(ProcessId::Composite(comp.id.to_string()));
                }
                for rid in CATALOG.default_recipes_for(item) {
                    list.push(ProcessId::Atomic(rid));
                }
                list
            }
        };
        let filtered: Vec<ProcessId> = raw_order
            .into_iter()
            .filter(|pid| allowed_processes.contains(pid))
            .filter(|pid| {
                processes
                    .get(pid)
                    .is_some_and(|p| p.net_output_of(item) > EPS)
            })
            .collect();
        candidates_by_item.insert(item, filtered);
    }
    candidates_by_item
}

/// 判断单条原子配方是否满足地区的基础物流能力要求。
fn is_recipe_allowed_in_region(recipe: &RecipeDef, supports_pipes: bool) -> bool {
    if supports_pipes {
        return true;
    }
    if matches!(
        recipe.building_mode,
        Some(BuildingMode::Liquid | BuildingMode::Gas)
    ) {
        return false;
    }
    let default_building = CATALOG.building(recipe.default_building());
    if !default_building.modes.contains(&BuildingMode::Normal) {
        return false;
    }
    let uses_fluid_or_gas = recipe
        .inputs
        .iter()
        .map(|x| x.item)
        .chain(recipe.expected_outputs().into_iter().map(|(item, _)| item))
        .chain(recipe.activation_inputs.iter().map(|x| x.item))
        .any(|id| {
            matches!(
                CATALOG.item(id).matter(),
                ItemMatter::Liquid | ItemMatter::Gas
            )
        });
    !uses_fluid_or_gas
}
