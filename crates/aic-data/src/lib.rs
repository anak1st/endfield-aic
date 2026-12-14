//! `aic-data` —— 终末地工业（AIC）内置静态游戏数据底座。
//!
//! 本 crate 作为整个工作区的**单一事实来源（Single Source of Truth）**，
//! 采用**按领域内聚（Domain-First）**的目录划分：
//! - `common`：跨领域基础值类型（`GameVersion`、`Direction`、`ItemAmount`、`RateAmount`）；
//! - `items`：物品标识（`ItemId`）、结构（`ItemDef`）及官方 4 大物品分类表；
//! - `buildings`：建筑标识（`BuildingId`）、结构（`BuildingDef`/端口/覆盖）及官方 8 大建筑分类表；
//! - `recipes`：配方标识（`RecipeId`）、结构（`RecipeDef`/环境依赖）、默认优先级及按具体设备拆分的配方表；
//! - `regions`：地区标识（`RegionId`）、基地约束结构（`RegionDef`/`BaseAreaDef`）及四号谷地/武陵预设；
//! - `catalog`：只读统一查询目录 `Catalog` 与全局单例 `CATALOG`。
//!
//! 顶层重导出所有对外常用类型与标识，外部 crate 直接通过 `aic_data::*` 使用即可。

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
    ConduitFlow, LocalRect, LogisticsKind, PlacementLayer, PlacementScope, PortDef, PortFlow,
    PortKind, PowerProfile, ProjectionKind, RangeEffect, RangeMatch, WarehouseRole,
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
