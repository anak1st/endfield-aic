//! 按具体执行设备拆分的配方静态数据表。
//!
//! 一设备一文件（源头矿机与泵类适度聚合），方便对照游戏内每台设备的配方列表逐项核对与增补。

pub mod arrays;
pub mod dismantling_unit;
pub mod filling_unit;
pub mod fitting_unit;
pub mod fluid_dumper;
pub mod forge_of_equilibrium;
pub mod forge_of_luminance;
pub mod forge_of_the_sky;
pub mod gas_dispersing_unit;
pub mod gas_reactor;
pub mod gear_assembly_unit;
pub mod grinding_unit;
pub mod mining_rigs;
pub mod moulding_unit;
pub mod packaging_unit;
pub mod planting_unit;
pub mod pumps;
pub mod purification_unit;
pub mod reactor_crucible;
pub mod rebuilding_supply;
pub mod refining_unit;
pub mod seed_picking_unit;
pub mod shredding_unit;
pub mod thermal_bank;
pub mod transmuting_unit_fluid_gas;
pub mod transmuting_unit_solid_gas;
pub mod waste_treatment_unit;
pub mod water_purifier_node;

use crate::recipes::RecipeDef;

/// 按具体设备汇总的全量静态配方分组表（严格按四号谷地低→高，再武陵 v1.0 → v1.7 设备顺序排列）。
pub const RECIPE_GROUPS: &[&[RecipeDef]] = &[
    mining_rigs::RECIPES,
    pumps::RECIPES,
    fluid_dumper::RECIPES,
    water_purifier_node::RECIPES,
    refining_unit::RECIPES,
    shredding_unit::RECIPES,
    fitting_unit::RECIPES,
    moulding_unit::RECIPES,
    seed_picking_unit::RECIPES,
    planting_unit::RECIPES,
    waste_treatment_unit::RECIPES,
    gear_assembly_unit::RECIPES,
    filling_unit::RECIPES,
    packaging_unit::RECIPES,
    grinding_unit::RECIPES,
    dismantling_unit::RECIPES,
    reactor_crucible::RECIPES,
    forge_of_the_sky::RECIPES,
    purification_unit::RECIPES,
    transmuting_unit_solid_gas::RECIPES,
    gas_reactor::RECIPES,
    transmuting_unit_fluid_gas::RECIPES,
    forge_of_equilibrium::RECIPES,
    thermal_bank::RECIPES,
    gas_dispersing_unit::RECIPES,
    forge_of_luminance::RECIPES,
    arrays::RECIPES,
    rebuilding_supply::RECIPES,
];
