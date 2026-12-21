//! `aic-data` —— 终末地工业（AIC）内置静态游戏数据。
//!
//! 整个工作区共用的静态数据定义，按领域拆分模块：
//! - `common`：基础值类型（`GameVersion`、`Direction`、`ItemAmount`、`RateAmount`）；
//! - `items`：物品标识（`ItemId`）、定义（`ItemDef`）与物品分类表；
//! - `buildings`：建筑标识（`BuildingId`）、定义（`BuildingDef`、端口与覆盖）与建筑分类表；
//! - `recipes`：配方标识（`RecipeId`）、定义（`RecipeDef`）、默认优先级与配方表；
//! - `environment`：气体环境域与发射设备的能力关系表（覆盖能力、维持配方与默认优先次序）；
//! - `formation`：阵列类型与来源设备的能力关系表（覆盖能力、维持配方与默认优先次序）；
//! - `regions`：地区标识（`RegionId`）、基地规格与地区预设；
//! - `catalog`：只读统一查询入口 `Catalog` 与全局单例 `CATALOG`。
//!
//! 顶层重导出常用类型与标识，外部通过 `aic_data::*` 访问即可。

pub mod buildings;
pub mod catalog;
pub mod common;
pub mod environment;
pub mod formation;
pub mod items;
pub mod recipes;
pub mod regions;

#[cfg(test)]
mod tests;

pub use buildings::rebuilding_supply::{
    REBUILDING_SUPPLY_CYCLE_SECS, REBUILDING_SUPPLY_ITEM_CAPACITY, REBUILDING_SUPPLY_QUOTAS,
    REBUILDING_SUPPLY_RECIPE, RebuildingSupplyQuota,
};
pub use buildings::{
    AdmissionSpec, BuildingCategory, BuildingDef, BuildingId, BuildingMode, BuildingRange,
    BuildingRole, ConduitFlow, FormationPolarity, HeightRange, LocalRect, LogisticsKind,
    MachineSlotLayout, PlacementScope, PortDef, PortFlow, PortKind, PowerProfile, RangeEffect,
    RangeMatch, SlotCounts, WarehouseRole,
};
pub use catalog::{CATALOG, Catalog};
pub use common::{Direction, GameVersion, ItemAmount, RateAmount};
pub use environment::{
    ENVIRONMENT_DOMAINS, EnvironmentDomainDef, EnvironmentEmitterDef, environment_domain,
};
pub use formation::{FORMATION_DOMAINS, FormationDomainDef, FormationEmitterDef, formation_domain};
pub use items::{
    BELT_CAPACITY_PER_MIN, FuelSpec, ItemCategory, ItemDef, ItemId, ItemMatter,
    PIPE_CAPACITY_PER_MIN,
};
pub use recipes::{
    ACTIVATION_RATE_MAX_PER_MIN, ACTIVATION_RATE_MIN_PER_MIN, CompositeMember, CompositeRecipeDef,
    EnvironmentKind, EnvironmentRequirement, FORMATION_BELTS_PER_ZONE, FORMATION_CELLS_PER_BELT,
    FORMATION_CELLS_PER_ZONE, FORMATION_PLAN_MAX_BIPOLAR_PER_PAIR, FORMATION_PLAN_MAX_CHAIN_ZONES,
    FORMATION_RULES, FORMATION_ZONE_SIDE, FormationKind, FormationRequirement, FormationRule,
    PriorityRule, RecipeBuildings, RecipeDef, RecipeId, RecipeKind, RecipeOutcome, RecipeOutput,
    formation_rule,
};
pub use regions::{BaseAreaDef, BaseKind, RegionDef, RegionId, WarehouseBusSpec};
