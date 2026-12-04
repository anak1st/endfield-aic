//! 配方静态数据模块。
//!
//! 按具体执行设备本身拆分为独立子模块（一设备一文件，源头矿机与泵类适度聚合），
//! 方便对照游戏内每台设备的配方列表逐项核对与增补。

pub mod arrays;
pub mod bipolar_forge_of_luminance;
pub mod fitting_unit;
pub mod forge_of_equilibrium;
pub mod forge_of_the_sky;
pub mod gas_dispersing_unit;
pub mod grinding_unit;
pub mod mining_rigs;
pub mod packaging_unit;
pub mod planting_unit;
pub mod pumps_and_extractors;
pub mod purification_unit;
pub mod reactor_crucible;
pub mod refining_unit;
pub mod seed_picking_unit;
pub mod shredding_unit;
pub mod solid_gas_transmuting_unit;
pub mod thermal_bank;
pub mod waste_treatment_unit;

use crate::types::RecipeDef;

/// 按具体设备汇总的全量静态配方分组表。
pub const RECIPE_GROUPS: &[&[RecipeDef]] = &[
    mining_rigs::RECIPES,
    pumps_and_extractors::RECIPES,
    refining_unit::RECIPES,
    shredding_unit::RECIPES,
    fitting_unit::RECIPES,
    planting_unit::RECIPES,
    seed_picking_unit::RECIPES,
    waste_treatment_unit::RECIPES,
    grinding_unit::RECIPES,
    packaging_unit::RECIPES,
    forge_of_the_sky::RECIPES,
    reactor_crucible::RECIPES,
    purification_unit::RECIPES,
    solid_gas_transmuting_unit::RECIPES,
    forge_of_equilibrium::RECIPES,
    thermal_bank::RECIPES,
    gas_dispersing_unit::RECIPES,
    bipolar_forge_of_luminance::RECIPES,
    arrays::RECIPES,
];
