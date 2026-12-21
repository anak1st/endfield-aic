//! 终末地特有附加机制核算器：固定激活消耗、环境发射设备与阵列来源设备。
//!
//! 环境按 `RecipeDef::environment` 与环境能力表核算；
//! 阵列按 `RecipeDef::formation`、阵列相位规则与阵列来源能力表核算。
//! 两套规则独立处理，不针对特定配方写死特判。

use std::collections::BTreeMap;

use aic_data::{
    BuildingId, CATALOG, EnvironmentEmitterDef, EnvironmentKind, FormationEmitterDef,
    FormationKind, ItemId, RecipeDef, RecipeId, environment_domain, formation_domain,
};
use serde::{Deserialize, Serialize};

use crate::error::PlanError;
use crate::formation::{FormationLaneSummary, build_formation_lanes, formation_emitter_count};
use crate::request::EffectiveRules;
use crate::workload::{CEIL_EPS, checked_ceil};

/// 单类环境发射设备的规划分配明细。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentAllocation {
    /// 环境发射设备标识。
    pub emitter: BuildingId,
    /// 环境发射设备中文名称。
    pub emitter_name: String,
    /// 散布的环境类别中文名。
    pub label: String,
    /// 该环境设备执行的周期性维持配方标识。
    pub maintenance_recipe: RecipeId,
    /// 维持配方中文名称。
    pub maintenance_recipe_name: String,
    /// 所需发射设备整数台数。
    pub emitter_count: u32,
    /// 维持消耗明细（物品、总每分钟速率）。
    pub maintenance_inputs: Vec<(ItemId, f64)>,
}

/// 环境发射设备受地区建造上限截断后产生的台数缺口记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EnvironmentShortfall {
    /// 受限的环境发射设备标识。
    pub emitter: BuildingId,
    /// 环境类别中文名。
    pub label: String,
    /// 满足工艺需求理论所需发射设备台数。
    pub required_count: u32,
    /// 在地区上限内实际分配到的台数。
    pub allocated_count: u32,
    /// 地区允许该设备的建造上限。
    pub limit: u32,
}

/// 单类阵列相位来源设备的规划分配明细。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormationAllocation {
    /// 阵列来源设备标识。
    pub emitter: BuildingId,
    /// 阵列来源设备中文名称。
    pub emitter_name: String,
    /// 提供的阵列相位中文名。
    pub label: String,
    /// 该设备执行的阵列维持配方标识。
    pub maintenance_recipe: RecipeId,
    /// 维持配方中文名称。
    pub maintenance_recipe_name: String,
    /// 所需来源设备整数台数。
    pub emitter_count: u32,
    /// 维持消耗明细（物品、总每分钟速率）。
    pub maintenance_inputs: Vec<(ItemId, f64)>,
}

/// 阵列来源设备受地区建造上限截断后产生的台数缺口记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FormationShortfall {
    /// 受限的阵列来源设备标识。
    pub emitter: BuildingId,
    /// 阵列相位中文名。
    pub label: String,
    /// 满足理论所需来源设备台数。
    pub required_count: u32,
    /// 在地区上限内实际分配到的台数。
    pub allocated_count: u32,
    /// 地区允许该设备的建造上限。
    pub limit: u32,
}

/// 附加机制核算总结果（激活消耗 + 环境与阵列来源维持消耗）。
#[derive(Debug, Clone, Default)]
pub(crate) struct AuxiliarySummary {
    /// 按配方记录的固定激活消耗明细（走 `ActivationInput` 独立通道）。
    pub activation_by_recipe: BTreeMap<RecipeId, Vec<(ItemId, f64)>>,
    /// 所有环境发射设备的分配列表。
    pub environment_allocations: Vec<EnvironmentAllocation>,
    /// 所有阵列相位来源设备的分配列表。
    pub formation_allocations: Vec<FormationAllocation>,
    /// 生产侧阵列配方的整带、阵列区与阵列单位核算结果。
    pub formation_lanes: Vec<FormationLaneSummary>,
    /// 环境发射设备受地区建造上限截断后的缺口列表。
    pub environment_shortfalls: Vec<EnvironmentShortfall>,
    /// 阵列来源设备受地区建造上限截断后的缺口列表。
    pub formation_shortfalls: Vec<FormationShortfall>,
    /// 维持配方对应的整数运行台数（用于并入 BOM、依赖图与树视图）。
    pub maintenance_recipe_machines: BTreeMap<RecipeId, f64>,
    /// 需要回灌到上游需求链的全部附加原料需求（激活消耗 + 环境与阵列维持消耗）。
    pub extra_demands: BTreeMap<ItemId, f64>,
}

impl AuxiliarySummary {
    /// 返回维持配方实际使用的来源设备建筑；没有分配记录时返回 `None`。
    pub fn maintenance_emitter(&self, recipe: RecipeId) -> Option<BuildingId> {
        self.environment_allocations
            .iter()
            .find(|allocation| allocation.maintenance_recipe == recipe)
            .map(|allocation| allocation.emitter)
            .or_else(|| {
                self.formation_allocations
                    .iter()
                    .find(|allocation| allocation.maintenance_recipe == recipe)
                    .map(|allocation| allocation.emitter)
            })
    }
}

/// 根据当前各生产配方的运行台数，核算固定激活消耗、环境发射与阵列来源设备需求。
pub(crate) fn compute_auxiliary_demands(
    recipe_machines: &BTreeMap<RecipeId, f64>,
    rules: &EffectiveRules,
) -> Result<AuxiliarySummary, PlanError> {
    let mut summary = AuxiliarySummary::default();

    // 1. 核算每条带 `activation_inputs` 的配方的固定激活消耗（按向上取整台数、每台一路最低维持计）。
    for (&rid, &machines) in recipe_machines {
        if machines <= CEIL_EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        if recipe.activation_inputs.is_empty() {
            continue;
        }
        let actual_machines = f64::from(checked_ceil(
            machines,
            &format!("配方「{}」激活设备台数", recipe.name),
        )?);
        let mut items = Vec::with_capacity(recipe.activation_inputs.len());
        for act in recipe.activation_inputs {
            let rate = actual_machines * act.per_min;
            if !rate.is_finite() {
                return Err(PlanError::NumericOverflow {
                    reason: format!("配方「{}」激活消耗速率溢出", recipe.name),
                });
            }
            items.push((act.item, rate));
            *summary.extra_demands.entry(act.item).or_insert(0.0) += rate;
        }
        summary.activation_by_recipe.insert(rid, items);
    }

    // 2. 汇总环境覆盖需求与阵列相位需求，分别折算来源设备台数。
    let formation_lanes = build_formation_lanes(recipe_machines)?;
    let environment_demands = collect_environment_emitters(recipe_machines, rules)?;
    let formation_demands = collect_formation_emitters(&formation_lanes, rules)?;
    summary.formation_lanes = formation_lanes;

    // 3. 共享同一份地区建筑上限余量，分别应用环境与阵列来源分配。
    let mut remaining_limits = rules.building_limits.clone();
    allocate_environment_demands(
        &environment_demands,
        rules,
        &mut remaining_limits,
        &mut summary,
    );
    allocate_formation_demands(
        &formation_demands,
        rules,
        &mut remaining_limits,
        &mut summary,
    );

    Ok(summary)
}

/// 按环境类别汇总所需的发射设备台数：`类别 -> 发射设备 -> 台数`。
fn collect_environment_emitters(
    recipe_machines: &BTreeMap<RecipeId, f64>,
    rules: &EffectiveRules,
) -> Result<BTreeMap<EnvironmentKind, BTreeMap<BuildingId, u32>>, PlanError> {
    let mut units_by_kind: BTreeMap<EnvironmentKind, BTreeMap<BuildingId, u32>> = BTreeMap::new();
    for (&rid, &machines) in recipe_machines {
        if machines <= CEIL_EPS {
            continue;
        }
        let recipe = CATALOG.recipe(rid);
        if recipe.kind.is_formation() {
            continue;
        }
        let Some(env) = recipe.environment else {
            continue;
        };
        let Some(emitter) = rules.environment_emitter(env.kind) else {
            continue;
        };
        let actual_machines =
            checked_ceil(machines, &format!("配方「{}」环境需求台数", recipe.name))?;
        let units = actual_machines
            .checked_mul(u32::from(env.units))
            .ok_or_else(|| PlanError::NumericOverflow {
                reason: format!("配方「{}」环境覆盖单元数溢出", recipe.name),
            })?;
        let slot = units_by_kind
            .entry(env.kind)
            .or_default()
            .entry(emitter)
            .or_insert(0);
        *slot = slot
            .checked_add(units)
            .ok_or_else(|| PlanError::NumericOverflow {
                reason: format!(
                    "环境设备「{}」覆盖需求总单元数溢出",
                    CATALOG.building(emitter).name
                ),
            })?;
    }

    let mut required_by_kind: BTreeMap<EnvironmentKind, BTreeMap<BuildingId, u32>> =
        BTreeMap::new();
    for (kind, emitters) in units_by_kind {
        for (emitter, units) in emitters {
            let capacity = environment_domain(kind)
                .emitter(emitter)
                .map_or(1, |def| u32::from(def.capacity).max(1));
            let needed = units.div_ceil(capacity);
            let slot = required_by_kind
                .entry(kind)
                .or_default()
                .entry(emitter)
                .or_insert(0);
            *slot = slot
                .checked_add(needed)
                .ok_or_else(|| PlanError::NumericOverflow {
                    reason: format!("环境设备「{}」所需台数溢出", CATALOG.building(emitter).name),
                })?;
        }
    }

    Ok(required_by_kind)
}

/// 按阵列类型汇总所需的来源设备台数：`类型 -> 来源设备 -> 台数`。
fn collect_formation_emitters(
    formation_lanes: &[FormationLaneSummary],
    rules: &EffectiveRules,
) -> Result<BTreeMap<FormationKind, BTreeMap<BuildingId, u32>>, PlanError> {
    let mut required_by_kind: BTreeMap<FormationKind, BTreeMap<BuildingId, u32>> = BTreeMap::new();
    for lane in formation_lanes {
        let kind = lane.formation_kind;
        let Some(emitter) = rules.formation_emitter(kind) else {
            continue;
        };
        let capacity = formation_domain(kind)
            .emitter(emitter)
            .map_or(1, |def| u32::from(def.capacity).max(1));
        let required = formation_emitter_count(lane, capacity)?;
        let slot = required_by_kind
            .entry(kind)
            .or_default()
            .entry(emitter)
            .or_insert(0);
        *slot = slot
            .checked_add(required)
            .ok_or_else(|| PlanError::NumericOverflow {
                reason: format!("阵列设备「{}」所需台数溢出", CATALOG.building(emitter).name),
            })?;
    }
    Ok(required_by_kind)
}

/// 按地区建筑上限扣减可用台数；若触发截断则返回 `(实际分配台数, Some(地区上限))`。
fn allocate_within_limit(
    emitter: BuildingId,
    required: u32,
    rules: &EffectiveRules,
    remaining_limits: &mut BTreeMap<BuildingId, u32>,
) -> (u32, Option<u32>) {
    let mut allocated = required;
    if let Some(remaining) = remaining_limits.get_mut(&emitter) {
        allocated = allocated.min(*remaining);
        *remaining = remaining.saturating_sub(allocated);
    }
    let capped_limit = (allocated < required)
        .then(|| rules.building_limits.get(&emitter).copied())
        .flatten();
    (allocated, capped_limit)
}

/// 累计维持配方台数并回灌其维持原料需求，返回 `(建筑中文名, 配方中文名, 维持原料明细)`。
fn record_maintenance_demand(
    summary: &mut AuxiliarySummary,
    emitter: BuildingId,
    maintenance_recipe: RecipeId,
    emitter_count: u32,
) -> (String, String, Vec<(ItemId, f64)>) {
    let building = CATALOG.building(emitter);
    let recipe: &RecipeDef = CATALOG.recipe(maintenance_recipe);
    let mut maintenance_inputs = Vec::with_capacity(recipe.inputs.len());
    for input in recipe.inputs {
        let rate = f64::from(emitter_count) * recipe.input_rate_per_min(input.item);
        maintenance_inputs.push((input.item, rate));
        *summary.extra_demands.entry(input.item).or_insert(0.0) += rate;
    }
    *summary
        .maintenance_recipe_machines
        .entry(maintenance_recipe)
        .or_insert(0.0) += f64::from(emitter_count);
    (
        building.name.to_string(),
        recipe.name.to_string(),
        maintenance_inputs,
    )
}

/// 按环境类别应用发射设备台数与地区建造上限。
fn allocate_environment_demands(
    required_by_kind: &BTreeMap<EnvironmentKind, BTreeMap<BuildingId, u32>>,
    rules: &EffectiveRules,
    remaining_limits: &mut BTreeMap<BuildingId, u32>,
    summary: &mut AuxiliarySummary,
) {
    for (&kind, emitters) in required_by_kind {
        for (&emitter, &required) in emitters {
            if required == 0 {
                continue;
            }
            let Some(emitter_def) = environment_domain(kind).emitter(emitter) else {
                continue;
            };
            let (allocated, capped_limit) =
                allocate_within_limit(emitter, required, rules, remaining_limits);
            if let Some(limit) = capped_limit {
                summary.environment_shortfalls.push(EnvironmentShortfall {
                    emitter,
                    label: env_kind_label(kind).to_string(),
                    required_count: required,
                    allocated_count: allocated,
                    limit,
                });
            }
            if allocated == 0 {
                continue;
            }
            if let Some(maint_recipe) = maintenance_recipe_for(emitter, emitter_def, kind, rules) {
                let (emitter_name, maintenance_recipe_name, maintenance_inputs) =
                    record_maintenance_demand(summary, emitter, maint_recipe, allocated);
                summary.environment_allocations.push(EnvironmentAllocation {
                    emitter,
                    emitter_name,
                    label: env_kind_label(kind).to_string(),
                    maintenance_recipe: maint_recipe,
                    maintenance_recipe_name,
                    emitter_count: allocated,
                    maintenance_inputs,
                });
            }
        }
    }
}

/// 从环境域能力表登记的顺序中，选择当前规则允许且散布环境匹配的维持配方。
fn maintenance_recipe_for(
    emitter: BuildingId,
    emitter_def: &EnvironmentEmitterDef,
    kind: EnvironmentKind,
    rules: &EffectiveRules,
) -> Option<RecipeId> {
    emitter_def
        .maintenance_recipes
        .iter()
        .copied()
        .find(|&recipe_id| {
            let recipe = CATALOG.recipe(recipe_id);
            rules.allowed_atomic.contains(&recipe_id)
                && recipe.buildings.contains(&emitter)
                && recipe.kind.emitted_environment() == Some(kind)
        })
}

/// 按阵列类型应用来源设备台数与地区建造上限。
fn allocate_formation_demands(
    required_by_kind: &BTreeMap<FormationKind, BTreeMap<BuildingId, u32>>,
    rules: &EffectiveRules,
    remaining_limits: &mut BTreeMap<BuildingId, u32>,
    summary: &mut AuxiliarySummary,
) {
    for (&kind, emitters) in required_by_kind {
        for (&emitter, &required) in emitters {
            if required == 0 {
                continue;
            }
            let Some(emitter_def) = formation_domain(kind).emitter(emitter) else {
                continue;
            };
            let (allocated, capped_limit) =
                allocate_within_limit(emitter, required, rules, remaining_limits);
            if let Some(limit) = capped_limit {
                summary.formation_shortfalls.push(FormationShortfall {
                    emitter,
                    label: formation_kind_label(kind).to_string(),
                    required_count: required,
                    allocated_count: allocated,
                    limit,
                });
            }
            if allocated == 0 {
                continue;
            }
            if let Some(maint_recipe) =
                formation_maintenance_recipe_for(emitter, emitter_def, rules)
            {
                let (emitter_name, maintenance_recipe_name, maintenance_inputs) =
                    record_maintenance_demand(summary, emitter, maint_recipe, allocated);
                summary.formation_allocations.push(FormationAllocation {
                    emitter,
                    emitter_name,
                    label: formation_kind_label(kind).to_string(),
                    maintenance_recipe: maint_recipe,
                    maintenance_recipe_name,
                    emitter_count: allocated,
                    maintenance_inputs,
                });
            }
        }
    }
}

/// 从阵列来源能力表中选择当前规则允许且为阵列维持的配方。
fn formation_maintenance_recipe_for(
    emitter: BuildingId,
    emitter_def: &FormationEmitterDef,
    rules: &EffectiveRules,
) -> Option<RecipeId> {
    emitter_def
        .maintenance_recipes
        .iter()
        .copied()
        .find(|&recipe_id| {
            let recipe = CATALOG.recipe(recipe_id);
            rules.allowed_atomic.contains(&recipe_id)
                && recipe.buildings.contains(&emitter)
                && recipe.kind.is_formation_maintenance()
        })
}

/// 返回阵列类型对应的中文名称。
fn formation_kind_label(kind: FormationKind) -> &'static str {
    match kind {
        FormationKind::Light => "明阵",
        FormationKind::Dark => "晦阵",
        FormationKind::Equilibrium => "衡阵",
    }
}

/// 返回环境类别对应的中文名称。
fn env_kind_label(kind: EnvironmentKind) -> &'static str {
    match kind {
        EnvironmentKind::InertGas => "稳定环境",
        EnvironmentKind::AcidGas => "酸性环境",
        EnvironmentKind::WaterVapor => "湿润环境",
        EnvironmentKind::Xiragen => "息壤环境",
    }
}
