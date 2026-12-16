//! 阵列直穿带与投影的统一核算。
//!
//! 推荐摆法是一片 `5×5` 阵列区铺五条直线满带，每条完整穿过五格；本模块把求解得到的
//! 理论直穿格数折算为整带、阵列区和投影片数，供环境设备核算与规划报表共同读取。

use std::collections::BTreeMap;

use aic_data::{
    BELT_CAPACITY_PER_MIN, BuildingId, CATALOG, EnvironmentKind, FORMATION_BELTS_PER_ZONE, ItemId,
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
    /// 阵列提供的环境需求类别。
    pub environment_kind: EnvironmentKind,
    /// 每片阵列区所需投影单位数。
    pub projection_units_per_zone: u32,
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
    /// 该类阵列所需的总投影片数。
    pub projections: u32,
}

struct LaneAccumulator {
    items: Vec<FormationItemLane>,
    environment_kind: EnvironmentKind,
    projection_units_per_zone: u32,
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
        let Some(environment) = recipe.environment else {
            continue;
        };
        let input_item = recipe
            .inputs
            .first()
            .map_or(ItemId::Xiranite, |input| input.item);
        let output_item = recipe.primary_output().unwrap_or(input_item);
        let gross_belt_rate_per_min = units * recipe.input_rate_per_min(input_item);
        let continuous_belts = gross_belt_rate_per_min / BELT_CAPACITY_PER_MIN;
        let discrete_belts = safe_ceil(continuous_belts);
        let net_output_per_min = recipe
            .outputs
            .iter()
            .map(|output| {
                units
                    * (recipe.output_rate_per_min(output.item)
                        - recipe.input_rate_per_min(output.item))
                    .max(0.0)
            })
            .sum::<f64>();
        let building = recipe.default_building();
        let accumulator = by_building
            .entry(building)
            .or_insert_with(|| LaneAccumulator {
                items: Vec::new(),
                environment_kind: environment.kind,
                projection_units_per_zone: u32::from(environment.units),
                net_output_per_min: 0.0,
                gross_belt_rate_per_min: 0.0,
                exact_cells: 0.0,
                discrete_belts: 0,
            });
        debug_assert_eq!(accumulator.environment_kind, environment.kind);
        debug_assert_eq!(
            accumulator.projection_units_per_zone,
            u32::from(environment.units)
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
                environment_kind: accumulator.environment_kind,
                projection_units_per_zone: accumulator.projection_units_per_zone,
                items: accumulator.items,
                net_output_per_min: accumulator.net_output_per_min,
                gross_belt_rate_per_min: accumulator.gross_belt_rate_per_min,
                exact_cells: accumulator.exact_cells,
                continuous_belts: accumulator.gross_belt_rate_per_min / BELT_CAPACITY_PER_MIN,
                discrete_belts: accumulator.discrete_belts,
                min_zones,
                projections: min_zones * accumulator.projection_units_per_zone,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::build_formation_lanes;
    use aic_data::{
        CATALOG, EnvironmentKind, FORMATION_BELTS_PER_ZONE, FORMATION_CELLS_PER_ZONE, RecipeId,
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
        assert_eq!(lane.projection_units_per_zone, 1);
        assert_eq!(lane.projections, 1);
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
        assert_eq!(lane.environment_kind, EnvironmentKind::DualProjection);
        assert_eq!(lane.min_zones, 1);
        assert_eq!(lane.projection_units_per_zone, 4);
        assert_eq!(lane.projections, 4);
        assert_eq!(CATALOG.item(lane.items[0].input_item).name, "息壤");
    }
}
