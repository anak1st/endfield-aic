//! 终末地特有附加机制核算器：固定激活消耗与区域覆盖环境设备。
//!
//! 统一基于 `aic-data` 的通用元数据（`RecipeDef::activation_inputs`、
//! `RecipeDef::environment` 与环境域能力表）进行核算，
//! 不针对特定配方写死特判。

use std::collections::BTreeMap;

use aic_data::{
    BuildingId, CATALOG, EnvironmentEmitterDef, EnvironmentKind, ItemId, RecipeDef, RecipeId,
    environment_domain,
};
use serde::{Deserialize, Serialize};

use crate::formation::{FormationLaneSummary, build_formation_lanes};
use crate::request::EffectiveRules;
use crate::workload::{CEIL_EPS, safe_ceil};

/// 同相位阵列区沿对角线串接时，单条链最多包含的 5×5 区域数。
const MAX_PROJECTION_CHAIN_ZONES: u32 = 3;
/// 一对斜向相邻的 5×5 区域最多能同时连接的分影明晦炉数量。
const MAX_BIPOLAR_PER_ZONE_PAIR: u32 = 2;

/// 单类环境发射设备的规划分配明细。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentAllocation {
    /// 环境发射设备标识。
    pub emitter: BuildingId,
    /// 环境发射设备中文名称。
    pub emitter_name: String,
    /// 提供的环境域类别中文名。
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
    /// 环境域类别中文名。
    pub label: String,
    /// 满足工艺需求理论所需发射设备台数。
    pub required_count: u32,
    /// 在地区上限内实际分配到的台数。
    pub allocated_count: u32,
    /// 地区允许该设备的建造上限。
    pub limit: u32,
}

/// 附加机制核算总结果（激活消耗 + 环境发射设备维持消耗）。
#[derive(Debug, Clone, Default)]
pub(crate) struct AuxiliarySummary {
    /// 按配方记录的固定激活消耗明细（走 `ActivationInput` 独立通道）。
    pub activation_by_recipe: BTreeMap<RecipeId, Vec<(ItemId, f64)>>,
    /// 所有环境发射设备的分配列表。
    pub environment_allocations: Vec<EnvironmentAllocation>,
    /// 生产侧阵列配方的整带、阵列区与投影核算结果。
    pub formation_lanes: Vec<FormationLaneSummary>,
    /// 环境发射设备受地区建造上限截断后的缺口列表。
    pub environment_shortfalls: Vec<EnvironmentShortfall>,
    /// 环境维持配方对应的整数运行台数（用于并入 BOM、依赖图与树视图）。
    pub maintenance_recipe_machines: BTreeMap<RecipeId, f64>,
    /// 需要回灌到上游需求链的全部附加原料需求（激活消耗 + 环境维持消耗）。
    pub extra_demands: BTreeMap<ItemId, f64>,
}

impl AuxiliarySummary {
    /// 返回环境维持配方实际使用的发射设备建筑；没有分配记录时返回 `None`。
    pub fn maintenance_emitter(&self, recipe: RecipeId) -> Option<BuildingId> {
        self.environment_allocations
            .iter()
            .find(|allocation| allocation.maintenance_recipe == recipe)
            .map(|allocation| allocation.emitter)
    }
}

/// 根据当前各生产配方的运行台数，核算固定激活消耗与环境发射设备需求（遵循禁用配方与建筑上限）。
pub(crate) fn compute_auxiliary_demands(
    recipe_machines: &BTreeMap<RecipeId, f64>,
    rules: &EffectiveRules,
) -> AuxiliarySummary {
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
        let actual_machines = safe_ceil(machines) as f64;
        let mut items = Vec::with_capacity(recipe.activation_inputs.len());
        for act in recipe.activation_inputs {
            let rate = actual_machines * act.per_min;
            items.push((act.item, rate));
            *summary.extra_demands.entry(act.item).or_insert(0.0) += rate;
        }
        summary.activation_by_recipe.insert(rid, items);
    }

    // 2. 汇总阵列直穿与常规设备的覆盖需求，并按环境域类别分别折算发射设备台数。
    let formation_lanes = build_formation_lanes(recipe_machines);
    let emitter_demands = collect_environment_emitters(recipe_machines, &formation_lanes, rules);
    summary.formation_lanes = formation_lanes;

    // 3. 每个环境域类别独立核算发射设备；明、晦、衡不共享投影台数。
    allocate_environment_demands(&emitter_demands, rules, &mut summary);

    summary
}

/// 按环境域类别汇总所需的发射设备台数：`类别 -> 发射设备 -> 台数`。
fn collect_environment_emitters(
    recipe_machines: &BTreeMap<RecipeId, f64>,
    formation_lanes: &[FormationLaneSummary],
    rules: &EffectiveRules,
) -> BTreeMap<EnvironmentKind, BTreeMap<BuildingId, u32>> {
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
        let units = safe_ceil(machines) * u32::from(env.units);
        *units_by_kind
            .entry(env.kind)
            .or_default()
            .entry(emitter)
            .or_insert(0) += units;
    }

    let mut required_by_kind = BTreeMap::new();
    for (kind, emitters) in units_by_kind {
        for (emitter, units) in emitters {
            let capacity = environment_domain(kind)
                .emitter(emitter)
                .map_or(1, |def| u32::from(def.capacity).max(1));
            *required_by_kind
                .entry(kind)
                .or_insert_with(BTreeMap::new)
                .entry(emitter)
                .or_insert(0) += units.div_ceil(capacity);
        }
    }

    for lane in formation_lanes {
        let Some(emitter) = rules.environment_emitter(lane.environment_kind) else {
            continue;
        };
        let capacity = environment_domain(lane.environment_kind)
            .emitter(emitter)
            .map_or(1, |def| u32::from(def.capacity).max(1));
        let required = formation_emitter_count(lane, capacity);
        *required_by_kind
            .entry(lane.environment_kind)
            .or_default()
            .entry(emitter)
            .or_insert(0) += required;
    }
    required_by_kind
}

/// 按单条斜向阵列链的几何约束，折算一种相位的发射设备台数。
///
/// 一对斜向相邻的 5×5 区域最多允许两台分影明晦炉同时连接（每台各贡献一片投影）；
/// 链内最多允许 [`MAX_PROJECTION_CHAIN_ZONES`] 个区域，超出后分组计算。长链可以拆成
/// 多条短链；这里取拆法中的最小台数。单侧明晦炉只有一片投影，不参与跨区复用。
fn projection_phase_emitters(zones: u32, layers_per_zone: u32, capacity: u32) -> u32 {
    if zones == 0 || layers_per_zone == 0 {
        return 0;
    }
    if capacity <= 1 {
        return zones.saturating_mul(layers_per_zone);
    }
    if capacity != 2 {
        return zones.saturating_mul(layers_per_zone).div_ceil(capacity);
    }

    let mut best = vec![u32::MAX; zones as usize + 1];
    best[0] = 0;
    for zone_count in 1..=zones as usize {
        for chain_len in 1..=MAX_PROJECTION_CHAIN_ZONES.min(zone_count as u32) {
            let previous = best[zone_count - chain_len as usize];
            let candidate = previous.saturating_add(chain_emitters(chain_len, layers_per_zone));
            best[zone_count] = best[zone_count].min(candidate);
        }
    }
    best[zones as usize]
}

/// 单条不超过三区的链，在两端最多各接两台双投影设备时的最少设备数。
fn chain_emitters(zones: u32, layers_per_zone: u32) -> u32 {
    match zones {
        0 => 0,
        1 => layers_per_zone,
        2 if layers_per_zone <= 1 => layers_per_zone,
        2 => MAX_BIPOLAR_PER_ZONE_PAIR + 2 * (layers_per_zone - MAX_BIPOLAR_PER_ZONE_PAIR),
        3 if layers_per_zone == 0 => 0,
        3 if layers_per_zone == 1 => 2,
        // 两端各有两片来自相邻区的投影，各缺 `layers-2` 片；中区最多得到四片。
        3 => {
            2 * MAX_BIPOLAR_PER_ZONE_PAIR
                + 2 * (layers_per_zone - MAX_BIPOLAR_PER_ZONE_PAIR)
                + layers_per_zone.saturating_sub(2 * MAX_BIPOLAR_PER_ZONE_PAIR)
        }
        _ => unreachable!("单条投影链最多三区"),
    }
}

/// 按阵列相位折算一组阵列区所需的发射设备台数。
fn formation_emitter_count(lane: &FormationLaneSummary, capacity: u32) -> u32 {
    match lane.environment_kind {
        EnvironmentKind::LightProjection | EnvironmentKind::DarkProjection => {
            projection_phase_emitters(lane.min_zones, lane.projection_units_per_zone, capacity)
        }
        EnvironmentKind::DualProjection => {
            let layers_per_zone = lane.projection_units_per_zone / 2;
            2 * projection_phase_emitters(lane.min_zones, layers_per_zone, capacity)
        }
        _ => lane.projections.div_ceil(capacity.max(1)),
    }
}

/// 按环境域类别应用发射设备台数与地区建造上限。
fn allocate_environment_demands(
    required_by_kind: &BTreeMap<EnvironmentKind, BTreeMap<BuildingId, u32>>,
    rules: &EffectiveRules,
    summary: &mut AuxiliarySummary,
) {
    let mut remaining_limits = rules.building_limits.clone();
    for (&kind, emitters) in required_by_kind {
        for (&emitter, &required) in emitters {
            if required == 0 {
                continue;
            }
            let Some(emitter_def) = environment_domain(kind).emitter(emitter) else {
                continue;
            };
            let mut allocated = required;
            if let Some(remaining) = remaining_limits.get_mut(&emitter) {
                allocated = allocated.min(*remaining);
                *remaining = remaining.saturating_sub(allocated);
            }
            if allocated < required
                && let Some(&limit) = rules.building_limits.get(&emitter)
            {
                summary.environment_shortfalls.push(EnvironmentShortfall {
                    emitter,
                    label: env_kind_label(kind).to_string(),
                    required_count: required,
                    allocated_count: allocated,
                    limit,
                });
            }
            if let Some(maint_recipe) = maintenance_recipe_for(emitter, emitter_def, kind, rules) {
                push_env_allocation(
                    summary,
                    emitter,
                    env_kind_label(kind).to_string(),
                    maint_recipe,
                    allocated,
                );
            }
        }
    }
}

/// 从环境域能力表登记的顺序中，选择当前规则允许且发射类别匹配的维持配方。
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
                && recipe
                    .kind
                    .emitted_environment()
                    .is_some_and(|emission| emission.satisfies(kind))
        })
}

/// 将环境设备分配结果写入汇总并回灌其维持原料需求。
fn push_env_allocation(
    summary: &mut AuxiliarySummary,
    emitter: BuildingId,
    label: String,
    maintenance_recipe: RecipeId,
    emitter_count: u32,
) {
    if emitter_count == 0 {
        return;
    }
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
    summary.environment_allocations.push(EnvironmentAllocation {
        emitter,
        emitter_name: building.name.to_string(),
        label,
        maintenance_recipe,
        maintenance_recipe_name: recipe.name.to_string(),
        emitter_count,
        maintenance_inputs,
    });
}

/// 返回环境域类别对应的中文简短标签。
fn env_kind_label(kind: EnvironmentKind) -> &'static str {
    match kind {
        EnvironmentKind::InertGas => "惰气",
        EnvironmentKind::AcidGas => "酸气",
        EnvironmentKind::WaterVapor => "水蒸气",
        EnvironmentKind::Xiragen => "息壤气",
        EnvironmentKind::LightProjection => "明投影",
        EnvironmentKind::DarkProjection => "晦投影",
        EnvironmentKind::DualProjection => "明/晦投影",
    }
}

#[cfg(test)]
mod tests {
    use super::projection_phase_emitters;

    /// 三区四层明/晦串链需 8 台；单个四层区需 4 台。
    #[test]
    fn projection_chain_counts_follow_three_zone_limit() {
        assert_eq!(projection_phase_emitters(1, 4, 2), 4);
        assert_eq!(projection_phase_emitters(2, 4, 2), 6);
        assert_eq!(projection_phase_emitters(3, 4, 2), 8);
        assert_eq!(projection_phase_emitters(3, 1, 2), 2);
        assert_eq!(projection_phase_emitters(6, 4, 2), 16);
    }

    /// 单侧明晦炉只有一片投影，不参与相邻区串链复用。
    #[test]
    fn single_projection_emitter_cannot_share_a_chain() {
        assert_eq!(projection_phase_emitters(3, 4, 1), 12);
    }
}
