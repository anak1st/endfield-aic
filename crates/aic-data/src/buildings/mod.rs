//! 建筑与设备领域静态数据模块。
//!
//! 内聚管理建筑标识（`id`）、强类型结构定义（`schema`）以及按游戏内建造栏官方分类拆分的设备表
//! （物流设备、资源开采、仓库存取、基础生产、合成制造、电力供应、功能设备；战斗辅助保留于枚举扩展位）。
//! 暗管是管道的特殊形式，归属物流设备，不接入共享总仓。
//! 重建供应端口虽归在游戏内仓库存取分类，但行为与共享仓库无关，数据单独成表。

pub mod advanced_manufacturing;
pub mod basic_production;
pub mod functional;
pub mod id;
pub mod logistics;
pub mod power;
mod presets;
pub mod rebuilding_supply;
pub mod resource_extraction;
pub mod schema;
pub mod warehouse;

pub use id::BuildingId;
pub use schema::{
    AdmissionSpec, BuildingCategory, BuildingDef, BuildingMode, BuildingRange, BuildingRole,
    ConduitFlow, FormationPolarity, HeightRange, LocalRect, LogisticsKind, MachineSlotLayout,
    PlacementScope, PortDef, PortFlow, PortKind, PowerProfile, RangeEffect, RangeMatch, SlotCounts,
    WarehouseRole,
};

/// 全量建筑分组表：先按游戏内官方分类顺序，末尾单列独立的重建供应端口。
pub const BUILDING_GROUPS: &[&[BuildingDef]] = &[
    logistics::LOGISTICS_BUILDINGS,
    resource_extraction::RESOURCE_EXTRACTION_BUILDINGS,
    warehouse::WAREHOUSE_BUILDINGS,
    basic_production::BASIC_PRODUCTION_BUILDINGS,
    advanced_manufacturing::ADVANCED_MANUFACTURING_BUILDINGS,
    power::POWER_BUILDINGS,
    functional::FUNCTIONAL_BUILDINGS,
    rebuilding_supply::REBUILDING_SUPPLY_BUILDINGS,
];
