//! `aic-data` —— 终末地工业（AIC）内置静态游戏数据。
//!
//! 整个工作区共用的静态数据定义，按领域拆分模块：
//! - `common`：基础值类型（`GameVersion`、`Direction`、`ItemAmount`、`RateAmount`）；
//! - `items`：物品标识（`ItemId`）、定义（`ItemDef`）与物品分类表；
//! - `buildings`：建筑标识（`BuildingId`）、定义（`BuildingDef`、端口与覆盖）与建筑分类表；
//! - `recipes`：配方标识（`RecipeId`）、定义（`RecipeDef`）、默认优先级与配方表；
//! - `regions`：地区标识（`RegionId`）、基地规格与地区预设；
//! - `catalog`：只读统一查询入口 `Catalog` 与全局单例 `CATALOG`。
//!
//! 顶层重导出常用类型与标识，外部通过 `aic_data::*` 访问即可。

/// 构造一条配方；`outputs`、`activation_inputs`、`environment` 省略时分别取空、
/// 空与无环境要求，其余字段按命名显式书写。
macro_rules! recipe {
    (
        id: $id:expr,
        name: $name:expr,
        kind: $kind:expr,
        introduced_in: $introduced_in:expr,
        buildings: $buildings:expr,
        building_mode: $building_mode:expr,
        duration_secs: $duration_secs:expr,
        inputs: $inputs:expr,
        $(outputs: $outputs:expr,)?
        $(activation_inputs: $activation_inputs:expr,)?
        $(environment: $environment:expr,)?
    ) => {
        $crate::recipes::RecipeDef {
            id: $id,
            name: $name,
            kind: $kind,
            introduced_in: $introduced_in,
            buildings: $buildings,
            building_mode: $building_mode,
            duration_secs: $duration_secs,
            inputs: $inputs,
            outputs: recipe!(@slice $($outputs)?),
            activation_inputs: recipe!(@slice $($activation_inputs)?),
            environment: recipe!(@option $($environment)?),
        }
    };
    (@slice $value:expr) => { $value };
    (@slice) => { &[] };
    (@option $value:expr) => { $value };
    (@option) => { None };
}

pub(crate) use recipe;

pub mod buildings;
pub mod catalog;
pub mod common;
pub mod items;
pub mod recipes;
pub mod regions;

#[cfg(test)]
mod tests;

pub use buildings::{
    BuildingCategory, BuildingDef, BuildingId, BuildingMode, BuildingRange, BuildingRole,
    ConduitFlow, LocalRect, LogisticsKind, MachineSlotLayout, PlacementLayer, PlacementScope,
    PortDef, PortFlow, PortKind, PowerProfile, ProjectionKind, RangeEffect, RangeMatch, SlotCounts,
    WarehouseRole,
};
pub use catalog::{CATALOG, Catalog};
pub use common::{Direction, GameVersion, ItemAmount, RateAmount};
pub use items::{
    BELT_CAPACITY_PER_MIN, FuelSpec, ItemCategory, ItemDef, ItemForm, ItemId, ItemMatter,
    PIPE_CAPACITY_PER_MIN,
};
pub use recipes::{
    CompositeMember, CompositeRecipeDef, EnvironmentEmission, EnvironmentKind,
    EnvironmentRequirement, FORMATION_RULES, FormationPhase, FormationPhaseRule, OutputBranch,
    PriorityRule, RecipeDef, RecipeId, RecipeKind, discrete_output_branches, formation_rule,
};
pub use regions::{BaseAreaDef, BaseKind, RegionDef, RegionId, WarehouseBusSpec};
