//! 物品领域静态数据模块。
//!
//! 内聚管理物品强类型标识（`id`）、物品元数据结构（`schema`）以及按游戏内官方 4 类分类拆分的物品表
//! （自然资源、工业产物、可用道具、功能道具）。

pub mod functional_item;
pub mod id;
pub mod industrial_product;
pub mod natural_resource;
mod presets;
pub mod schema;
pub mod usable_item;

pub use id::ItemId;
pub(crate) use presets::{
    FUEL_BATTERY_VALLEY_HC, FUEL_BATTERY_VALLEY_LC, FUEL_BATTERY_VALLEY_SC, FUEL_BATTERY_WULING_HC,
    FUEL_BATTERY_WULING_LC, FUEL_BATTERY_WULING_SC, FUEL_ORIGINIUM_ORE,
};
pub use schema::{
    BELT_CAPACITY_PER_MIN, FuelSpec, ItemCategory, ItemDef, ItemForm, ItemMatter,
    PIPE_CAPACITY_PER_MIN,
};

/// 按官方物品分类顺序汇总的全量物品分组表。
pub const ITEM_GROUPS: &[&[ItemDef]] = &[
    natural_resource::ITEMS,
    industrial_product::ITEMS,
    usable_item::ITEMS,
    functional_item::ITEMS,
];
