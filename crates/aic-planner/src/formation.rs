//! 阵列直穿带与投影的统一核算。
//!
//! 推荐摆法是一片 `5×5` 阵列区铺五条直线满带，每条完整穿过五格；本模块把求解得到的
//! 理论直穿格数折算为整带、阵列区和投影片数，供环境设备核算与规划报表共同读取。

use std::collections::BTreeMap;

use aic_data::{
    BELT_CAPACITY_PER_MIN, BuildingId, CATALOG, FORMATION_BELTS_PER_ZONE, FormationKind, ItemId,
    RecipeId, RecipeKind,
};
use serde::{Deserialize, Serialize};

use crate::workload::{CEIL_EPS, safe_ceil};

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
) -> Vec<FormationLaneSummary> {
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
        let discrete_belts = safe_ceil(continuous_belts);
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
        accumulator.discrete_belts += discrete_belts;
    }

    by_building
        .into_iter()
        .map(|(building, mut accumulator)| {
            accumulator
                .items
                .sort_by_key(|item| (item.input_item, item.output_item));
            let min_zones = accumulator
                .discrete_belts
                .div_ceil(u32::from(FORMATION_BELTS_PER_ZONE));
            FormationLaneSummary {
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
                formation_units: min_zones * accumulator.formation_units_per_zone,
            }
        })
        .collect()
}

/// 同相位阵列区沿对角线串接时，单条链最多包含的 5×5 区域数。
const MAX_FORMATION_CHAIN_ZONES: u32 = 3;
/// 一对斜向相邻的 5×5 区域最多能同时连接的分影明晦炉数量。
const MAX_BIPOLAR_PER_ZONE_PAIR: u32 = 2;

/// 按单条斜向阵列链的几何约束，折算一种相位的来源设备台数。
///
/// 一对斜向相邻的 5×5 区域最多允许两台分影明晦炉同时连接（每台各贡献一片阵列区）；
/// 链内最多允许 [`MAX_FORMATION_CHAIN_ZONES`] 个区域，超出后分组计算。长链可以拆成
/// 多条短链；这里取拆法中的最小台数。单侧明晦炉只有一片阵列区，不参与跨区复用。
pub(crate) fn formation_phase_emitters(zones: u32, layers_per_zone: u32, capacity: u32) -> u32 {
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
        for chain_len in 1..=MAX_FORMATION_CHAIN_ZONES.min(zone_count as u32) {
            let previous = best[zone_count - chain_len as usize];
            let candidate = previous.saturating_add(chain_emitters(chain_len, layers_per_zone));
            best[zone_count] = best[zone_count].min(candidate);
        }
    }
    best[zones as usize]
}

/// 单条不超过三区的链，在两端最多各接两台分影明晦炉时的最少设备数。
fn chain_emitters(zones: u32, layers_per_zone: u32) -> u32 {
    match zones {
        0 => 0,
        1 => layers_per_zone,
        2 if layers_per_zone <= 1 => layers_per_zone,
        2 => MAX_BIPOLAR_PER_ZONE_PAIR + 2 * (layers_per_zone - MAX_BIPOLAR_PER_ZONE_PAIR),
        3 if layers_per_zone == 0 => 0,
        3 if layers_per_zone == 1 => 2,
        // 两端各有两片来自相邻区的阵列区，各缺 `layers-2` 片；中区最多得到四片。
        3 => {
            2 * MAX_BIPOLAR_PER_ZONE_PAIR
                + 2 * (layers_per_zone - MAX_BIPOLAR_PER_ZONE_PAIR)
                + layers_per_zone.saturating_sub(2 * MAX_BIPOLAR_PER_ZONE_PAIR)
        }
        _ => unreachable!("单条阵列链最多三区"),
    }
}

/// 按阵列相位折算一组阵列区所需的来源设备台数。
pub(crate) fn formation_emitter_count(lane: &FormationLaneSummary, capacity: u32) -> u32 {
    match lane.formation_kind {
        FormationKind::Light | FormationKind::Dark => {
            formation_phase_emitters(lane.min_zones, lane.formation_units_per_zone, capacity)
        }
        FormationKind::Equilibrium => {
            let layers_per_zone = lane.formation_units_per_zone / 2;
            2 * formation_phase_emitters(lane.min_zones, layers_per_zone, capacity)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{build_formation_lanes, formation_phase_emitters};
    use aic_data::{
        CATALOG, FORMATION_BELTS_PER_ZONE, FORMATION_CELLS_PER_ZONE, FormationKind, RecipeId,
    };
    use std::collections::BTreeMap;

    fn lanes(entries: &[(RecipeId, f64)]) -> Vec<super::FormationLaneSummary> {
        build_formation_lanes(&entries.iter().copied().collect::<BTreeMap<_, _>>())
    }

    #[test]
    fn one_array_zone_is_five_full_belts_and_twenty_five_cells() {
        assert_eq!(FORMATION_CELLS_PER_ZONE, 25);
        assert_eq!(FORMATION_BELTS_PER_ZONE, 5);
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
        assert_eq!(formation_phase_emitters(1, 4, 2), 4);
        assert_eq!(formation_phase_emitters(2, 4, 2), 6);
        assert_eq!(formation_phase_emitters(3, 4, 2), 8);
        assert_eq!(formation_phase_emitters(3, 1, 2), 2);
        assert_eq!(formation_phase_emitters(6, 4, 2), 16);
    }

    /// 单侧明晦炉只有一片阵列区，不参与相邻区串链复用。
    #[test]
    fn single_formation_emitter_cannot_share_a_chain() {
        assert_eq!(formation_phase_emitters(3, 4, 1), 12);
    }
}
