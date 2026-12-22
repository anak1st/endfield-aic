//! 明晦阵列（5×5 虚拟生产设备区域与明晦炉来源）规划核算模块。
//!
//! 将阵列配方的理论直穿格数折算为整带、5×5 阵列区与阵列单位，
//! 并核算对应明晦炉来源设备的整数台数、地区上限缺口与维持原料消耗。

use std::collections::BTreeMap;

use aic_data::{
    BELT_CAPACITY_PER_MIN, BuildingId, CATALOG, FORMATION_BELTS_PER_ZONE, FormationEmitterDef,
    FormationKind, ItemId, RecipeDef, RecipeId, RecipeKind, formation_domain,
};
use serde::{Deserialize, Serialize};

use crate::auxiliary::allocate_within_limit;
use crate::error::PlanError;
use crate::request::EffectiveRules;
use crate::workload::{CEIL_EPS, checked_ceil};

/// 规划器在有限基地尺寸下折算来源设备台数时，单条斜向串链计入的最大 5×5 阵列区数。
///
/// 该数值仅用于规划估算；实际基地摆放只受场地边界、建筑碰撞与 5×5 阵列区重合规则约束。
pub const FORMATION_PLAN_MAX_CHAIN_ZONES: u32 = 3;
/// 规划器估算斜向相邻 5×5 阵列区复用时，每对相邻区最多计入的分影明晦炉台数。
pub const FORMATION_PLAN_MAX_BIPOLAR_PER_PAIR: u32 = 2;

/// 单个物品在明晦阵列上的直穿过带明细。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormationItemLane {
    /// 过阵原料物品标识。
    pub input_item: ItemId,
    /// 过阵原料中文名。
    pub input_name: String,
    /// 转化产出物品标识。
    pub output_item: ItemId,
    /// 转化产出中文名。
    pub output_name: String,
    /// 净产出速率（个/分钟）。
    pub net_output_per_min: f64,
    /// 含自返料在内的过阵传送带总流量（个/分钟）。
    pub gross_belt_rate_per_min: f64,
    /// 理论直穿格数。
    pub exact_cells: f64,
    /// 理论连续过阵带数（按传送带满载速率折算）。
    pub continuous_belts: f64,
    /// 该物品不混带所需的整带条数。
    pub discrete_belts: u32,
}

/// 明晦阵列直穿过带与投影理论下限单类汇总。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormationLaneSummary {
    /// 阵列类型标识。
    pub building: BuildingId,
    /// 阵列中文名。
    pub building_name: String,
    /// 阵列类型（明阵 / 晦阵 / 衡阵）。
    pub formation_kind: FormationKind,
    /// 每片阵列区所需阵列单位数。
    pub formation_units_per_zone: u32,
    /// 该阵列上按物品拆分的过带明细。
    pub items: Vec<FormationItemLane>,
    /// 净产出速率合计（个/分钟）。
    pub net_output_per_min: f64,
    /// 含自返料在内的过阵传送带总流量合计（个/分钟）。
    pub gross_belt_rate_per_min: f64,
    /// 理论直穿格数合计。
    pub exact_cells: f64,
    /// 理论连续过阵带数合计（按传送带满载速率折算）。
    pub continuous_belts: f64,
    /// 按单物品不混带分别向上取整后的整带条数合计。
    pub discrete_belts: u32,
    /// 按一片 `5×5` 阵列区五条满带折算的理论最少阵列区数。
    pub min_zones: u32,
    /// 该类阵列所需的总阵列单位数。
    pub formation_units: u32,
}

/// 单类阵列相位来源设备（明晦炉）的规划分配明细。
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

/// 明晦阵列规划核算总结果（阵列区过带汇总 + 明晦炉来源分配 + 维持消耗）。
#[derive(Debug, Clone, Default)]
pub(crate) struct FormationSummary {
    /// 生产侧阵列配方的整带、阵列区与阵列单位核算结果。
    pub lanes: Vec<FormationLaneSummary>,
    /// 所有阵列相位来源设备的分配列表。
    pub allocations: Vec<FormationAllocation>,
    /// 阵列来源设备受地区建造上限截断后的缺口列表。
    pub shortfalls: Vec<FormationShortfall>,
    /// 阵列维持配方对应的整数运行台数。
    pub maintenance_recipe_machines: BTreeMap<RecipeId, f64>,
    /// 阵列维持消耗产生的附加原料需求。
    pub extra_demands: BTreeMap<ItemId, f64>,
}

impl FormationSummary {
    /// 返回阵列维持配方实际使用的来源设备建筑；无对应分配时返回 `None`。
    pub fn maintenance_emitter(&self, recipe: RecipeId) -> Option<BuildingId> {
        self.allocations
            .iter()
            .find(|allocation| allocation.maintenance_recipe == recipe)
            .map(|allocation| allocation.emitter)
    }
}

/// 根据各生产配方的运行规模，核算阵列过带、阵列区、明晦炉台数及维持原料消耗。
pub(crate) fn compute_formation_demands(
    recipe_machines: &BTreeMap<RecipeId, f64>,
    rules: &EffectiveRules,
    remaining_limits: &mut BTreeMap<BuildingId, u32>,
) -> Result<FormationSummary, PlanError> {
    let lanes = build_formation_lanes(recipe_machines)?;
    let required_by_kind = collect_formation_emitters(&lanes, rules)?;
    let mut summary = FormationSummary {
        lanes,
        ..FormationSummary::default()
    };

    for (&kind, emitters) in &required_by_kind {
        for (&emitter, &required) in emitters {
            if required == 0 {
                continue;
            }
            let Some(emitter_def) = formation_domain(kind).emitter(emitter) else {
                continue;
            };
            let Some(maint_recipe) = formation_maintenance_recipe(emitter, emitter_def, rules)
            else {
                continue;
            };
            let (allocated, capped_limit) =
                allocate_within_limit(emitter, required, rules, remaining_limits);
            if let Some(limit) = capped_limit {
                summary.shortfalls.push(FormationShortfall {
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

            let building = CATALOG.building(emitter);
            let recipe: &RecipeDef = CATALOG.recipe(maint_recipe);
            let mut maintenance_inputs = Vec::with_capacity(recipe.inputs.len());
            for input in recipe.inputs {
                let rate = f64::from(allocated) * recipe.input_rate_per_min(input.item);
                maintenance_inputs.push((input.item, rate));
                *summary.extra_demands.entry(input.item).or_insert(0.0) += rate;
            }
            *summary
                .maintenance_recipe_machines
                .entry(maint_recipe)
                .or_insert(0.0) += f64::from(allocated);

            summary.allocations.push(FormationAllocation {
                emitter,
                emitter_name: building.name.to_string(),
                label: formation_kind_label(kind).to_string(),
                maintenance_recipe: maint_recipe,
                maintenance_recipe_name: recipe.name.to_string(),
                emitter_count: allocated,
                maintenance_inputs,
            });
        }
    }

    Ok(summary)
}

/// 按阵列类型汇总所需的明晦炉来源设备台数：`类型 -> 来源设备 -> 台数`。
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

/// 从阵列来源能力表中选择当前规则允许且为阵列维持的配方。
fn formation_maintenance_recipe(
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

struct LaneAccumulator {
    items: Vec<FormationItemLane>,
    formation_kind: FormationKind,
    formation_units_per_zone: u32,
    net_output_per_min: f64,
    gross_belt_rate_per_min: f64,
    exact_cells: f64,
    discrete_belts: u32,
}

/// 将各阵列配方的理论直穿格数汇总为整带、阵列区和投影片数。
pub(crate) fn build_formation_lanes(
    recipe_units: &BTreeMap<RecipeId, f64>,
) -> Result<Vec<FormationLaneSummary>, PlanError> {
    let mut by_building: BTreeMap<BuildingId, LaneAccumulator> = BTreeMap::new();
    for (&recipe_id, &units) in recipe_units {
        if units <= CEIL_EPS {
            continue;
        }
        let recipe = CATALOG.recipe(recipe_id);
        if !matches!(recipe.kind, RecipeKind::Formation { .. }) {
            continue;
        }
        let Some(requirement) = recipe.formation else {
            continue;
        };
        let Some(input_item) = recipe.inputs.first().map(|input| input.item) else {
            debug_assert!(false, "阵列配方 {:?} 缺少输入物品", recipe_id);
            continue;
        };
        let output_item = recipe.primary_output().unwrap_or(input_item);
        let gross_belt_rate_per_min = units * recipe.input_rate_per_min(input_item);
        let continuous_belts = gross_belt_rate_per_min / BELT_CAPACITY_PER_MIN;
        let discrete_belts = checked_ceil(
            continuous_belts,
            &format!("阵列配方「{}」整带数", recipe.name),
        )?;
        let net_output_per_min = recipe
            .expected_outputs()
            .into_iter()
            .map(|(item, _)| {
                units
                    * (recipe.output_rate_per_min(item) - recipe.input_rate_per_min(item)).max(0.0)
            })
            .sum::<f64>();
        let building = recipe.default_building();
        let accumulator = by_building
            .entry(building)
            .or_insert_with(|| LaneAccumulator {
                items: Vec::new(),
                formation_kind: requirement.kind,
                formation_units_per_zone: u32::from(requirement.units),
                net_output_per_min: 0.0,
                gross_belt_rate_per_min: 0.0,
                exact_cells: 0.0,
                discrete_belts: 0,
            });
        debug_assert_eq!(accumulator.formation_kind, requirement.kind);
        debug_assert_eq!(
            accumulator.formation_units_per_zone,
            u32::from(requirement.units)
        );
        accumulator.items.push(FormationItemLane {
            input_item,
            input_name: CATALOG.item(input_item).name.to_string(),
            output_item,
            output_name: CATALOG.item(output_item).name.to_string(),
            net_output_per_min,
            gross_belt_rate_per_min,
            exact_cells: units,
            continuous_belts,
            discrete_belts,
        });
        accumulator.net_output_per_min += net_output_per_min;
        accumulator.gross_belt_rate_per_min += gross_belt_rate_per_min;
        accumulator.exact_cells += units;
        accumulator.discrete_belts = accumulator
            .discrete_belts
            .checked_add(discrete_belts)
            .ok_or_else(|| PlanError::NumericOverflow {
                reason: format!(
                    "阵列建筑「{}」整带总数溢出",
                    CATALOG.building(building).name
                ),
            })?;
    }

    let mut lanes = Vec::with_capacity(by_building.len());
    for (building, mut accumulator) in by_building {
        accumulator
            .items
            .sort_by_key(|item| (item.input_item, item.output_item));
        let min_zones = accumulator
            .discrete_belts
            .div_ceil(u32::from(FORMATION_BELTS_PER_ZONE));
        let formation_units = min_zones
            .checked_mul(accumulator.formation_units_per_zone)
            .ok_or_else(|| PlanError::NumericOverflow {
                reason: format!(
                    "阵列建筑「{}」总阵列片数溢出",
                    CATALOG.building(building).name
                ),
            })?;
        lanes.push(FormationLaneSummary {
            building,
            building_name: CATALOG.building(building).name.to_string(),
            formation_kind: accumulator.formation_kind,
            formation_units_per_zone: accumulator.formation_units_per_zone,
            items: accumulator.items,
            net_output_per_min: accumulator.net_output_per_min,
            gross_belt_rate_per_min: accumulator.gross_belt_rate_per_min,
            exact_cells: accumulator.exact_cells,
            continuous_belts: accumulator.gross_belt_rate_per_min / BELT_CAPACITY_PER_MIN,
            discrete_belts: accumulator.discrete_belts,
            min_zones,
            formation_units,
        });
    }
    Ok(lanes)
}

/// 按有限基地尺寸下的斜向阵列链估算模型，折算一种阵列类型的来源设备台数。
///
/// 一对斜向相邻的 5×5 区域最多计入 [`FORMATION_PLAN_MAX_BIPOLAR_PER_PAIR`] 台分影明晦炉
/// （每台各贡献一片阵列区），单条斜链受基地尺寸限制最多按
/// [`FORMATION_PLAN_MAX_CHAIN_ZONES`] 个区域分组折算；长链按恒定空间周期化拆成台数最少的多段。
/// 单侧明晦炉只有一片阵列区，不参与跨区复用。
pub(crate) fn formation_emitters(
    zones: u32,
    layers_per_zone: u32,
    capacity: u32,
) -> Result<u32, PlanError> {
    if zones == 0 || layers_per_zone == 0 {
        return Ok(0);
    }
    if capacity <= 1 {
        return zones
            .checked_mul(layers_per_zone)
            .ok_or_else(|| PlanError::NumericOverflow {
                reason: "单侧阵列来源设备台数溢出".to_string(),
            });
    }
    if capacity != 2 {
        let total_layers =
            zones
                .checked_mul(layers_per_zone)
                .ok_or_else(|| PlanError::NumericOverflow {
                    reason: "阵列来源设备总层数溢出".to_string(),
                })?;
        return Ok(total_layers.div_ceil(capacity));
    }

    // 链长取值仅为 1..=3（最小公倍数 6），任意大区数均可先剥离单位区成本最低的整段，
    // 仅对至多 11 区的余部运行常数空间动态规划，避免大数值分配巨量内存。
    let (best_len, best_cost) = (1..=FORMATION_PLAN_MAX_CHAIN_ZONES)
        .map(|len| (len, chain_emitters(len, layers_per_zone)))
        .min_by(|&(len_a, cost_a), &(len_b, cost_b)| {
            (u64::from(cost_a) * u64::from(len_b)).cmp(&(u64::from(cost_b) * u64::from(len_a)))
        })
        .expect("链长上限至少为 1");

    const DP_TAIL_LIMIT: u32 = 12;
    let (bulk_chunks, tail_zones) = if zones >= DP_TAIL_LIMIT {
        let chunks = (zones - 6) / best_len;
        (chunks, zones - chunks * best_len)
    } else {
        (0, zones)
    };
    let bulk_cost =
        bulk_chunks
            .checked_mul(best_cost)
            .ok_or_else(|| PlanError::NumericOverflow {
                reason: "阵列来源设备台数溢出".to_string(),
            })?;

    let mut best = [u32::MAX; DP_TAIL_LIMIT as usize];
    best[0] = 0;
    for zone_count in 1..=(tail_zones as usize) {
        for chain_len in 1..=FORMATION_PLAN_MAX_CHAIN_ZONES.min(zone_count as u32) {
            let previous = best[zone_count - chain_len as usize];
            if let Some(candidate) =
                previous.checked_add(chain_emitters(chain_len, layers_per_zone))
            {
                best[zone_count] = best[zone_count].min(candidate);
            }
        }
    }
    let tail_cost = best[tail_zones as usize];
    if tail_cost == u32::MAX {
        return Err(PlanError::NumericOverflow {
            reason: "阵列来源设备台数溢出".to_string(),
        });
    }
    bulk_cost
        .checked_add(tail_cost)
        .ok_or_else(|| PlanError::NumericOverflow {
            reason: "阵列来源设备台数溢出".to_string(),
        })
}

/// 单条不超过上限区数的斜链，在相邻区对间按分影炉复用上限折算的最少设备数。
fn chain_emitters(zones: u32, layers_per_zone: u32) -> u32 {
    let pair_cap = FORMATION_PLAN_MAX_BIPOLAR_PER_PAIR;
    match zones {
        0 => 0,
        1 => layers_per_zone,
        2 if layers_per_zone <= 1 => layers_per_zone,
        2 => pair_cap + 2 * (layers_per_zone - pair_cap),
        3 if layers_per_zone == 0 => 0,
        3 if layers_per_zone == 1 => 2,
        // 两端各有两片来自相邻区的阵列区，各缺 `layers-2` 片；中区最多得到四片。
        3 => {
            2 * pair_cap
                + 2 * (layers_per_zone - pair_cap)
                + layers_per_zone.saturating_sub(2 * pair_cap)
        }
        _ => unreachable!("单条阵列链长度不超过 FORMATION_PLAN_MAX_CHAIN_ZONES"),
    }
}

/// 按阵列类型折算一组阵列区所需的来源设备台数。
pub(crate) fn formation_emitter_count(
    lane: &FormationLaneSummary,
    capacity: u32,
) -> Result<u32, PlanError> {
    match lane.formation_kind {
        FormationKind::Light | FormationKind::Dark => {
            formation_emitters(lane.min_zones, lane.formation_units_per_zone, capacity)
        }
        FormationKind::Equilibrium => {
            let layers_per_zone = lane.formation_units_per_zone / 2;
            let per_side = formation_emitters(lane.min_zones, layers_per_zone, capacity)?;
            per_side
                .checked_mul(2)
                .ok_or_else(|| PlanError::NumericOverflow {
                    reason: "衡阵列双侧来源设备台数溢出".to_string(),
                })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{build_formation_lanes, formation_emitters};
    use aic_data::{CATALOG, FormationKind, RecipeId};
    use std::collections::BTreeMap;

    fn lanes(entries: &[(RecipeId, f64)]) -> Vec<super::FormationLaneSummary> {
        build_formation_lanes(&entries.iter().copied().collect::<BTreeMap<_, _>>())
            .expect("测试阵列用例不应溢出")
    }

    /// 校验单个阵列区的直穿格数、连续带数与实际可建造整带数换算。
    #[test]
    fn one_array_zone_is_five_full_belts_and_twenty_five_cells() {
        let result = lanes(&[(RecipeId::FormLuminariteT1, 25.0)]);
        assert_eq!(result.len(), 1);
        let lane = &result[0];
        assert_eq!(lane.exact_cells, 25.0);
        assert_eq!(lane.continuous_belts, 5.0);
        assert_eq!(lane.discrete_belts, 5);
        assert_eq!(lane.min_zones, 1);
        assert_eq!(lane.formation_units_per_zone, 1);
        assert_eq!(lane.formation_units, 1);
    }

    /// 校验直穿格数不足整区时只调整带数与区数，不改变原始格数。
    #[test]
    fn array_rounding_only_changes_belt_and_zone_counts() {
        let one_cell = &lanes(&[(RecipeId::FormLuminariteT1, 1.0)])[0];
        assert_eq!(one_cell.exact_cells, 1.0);
        assert_eq!(one_cell.discrete_belts, 1);
        assert_eq!(one_cell.min_zones, 1);

        let partial = &lanes(&[(RecipeId::FormLuminariteT1, 13.0)])[0];
        assert_eq!(partial.exact_cells, 13.0);
        assert_eq!(partial.continuous_belts, 2.6);
        assert_eq!(partial.discrete_belts, 3);
        assert_eq!(partial.min_zones, 1);
    }

    /// 校验不同阵列配方在整带取整前不能共享容量，需按区扩容。
    #[test]
    fn different_recipes_cannot_share_a_belt_before_zone_rounding() {
        let result = lanes(&[
            (RecipeId::FormLuminariteT1, 12.0),
            (RecipeId::FormCupriumLuminT1, 12.0),
        ]);
        assert_eq!(result.len(), 1);
        let lane = &result[0];
        assert_eq!(lane.continuous_belts, 4.8);
        assert_eq!(lane.discrete_belts, 6);
        assert_eq!(lane.min_zones, 2);
    }

    /// 校验衡阵列区按成对投影折算层数。
    #[test]
    fn equilibrium_zone_requires_both_projection_sides() {
        let result = lanes(&[(RecipeId::FormEquiraniteT2, 25.0)]);
        let lane = &result[0];
        assert_eq!(lane.formation_kind, FormationKind::Equilibrium);
        assert_eq!(lane.min_zones, 1);
        assert_eq!(lane.formation_units_per_zone, 4);
        assert_eq!(lane.formation_units, 4);
        assert_eq!(CATALOG.item(lane.items[0].input_item).name, "息壤");
    }

    /// 三区四层明/晦串链需 8 台；单个四层区需 4 台。
    #[test]
    fn formation_chain_counts_follow_three_zone_limit() {
        assert_eq!(formation_emitters(1, 4, 2).unwrap(), 4);
        assert_eq!(formation_emitters(2, 4, 2).unwrap(), 6);
        assert_eq!(formation_emitters(3, 4, 2).unwrap(), 8);
        assert_eq!(formation_emitters(3, 1, 2).unwrap(), 2);
        assert_eq!(formation_emitters(6, 4, 2).unwrap(), 16);
        // 容量为 1 的单侧明晦炉没有相邻区复用空间。
        assert_eq!(formation_emitters(3, 4, 1).unwrap(), 12);
    }
}
