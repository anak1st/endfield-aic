//! 物品领域静态数据模块。
//!
//! 内聚管理物品强类型标识（`id`）、物品元数据结构（`schema`）以及按游戏内官方 4 类分类拆分的物品表
//! （自然资源、工业产物、可用道具、功能道具）。

pub mod functional_item;
pub mod id;
pub mod industrial_product;
pub mod natural_resource;
pub mod schema;
pub mod usable_item;

pub use id::ItemId;
pub use schema::{ItemCategory, ItemDef, ItemMatter};

/// 按官方物品分类顺序汇总的全量物品分组表。
pub const ITEM_GROUPS: &[&[ItemDef]] = &[
    natural_resource::ITEMS,
    industrial_product::ITEMS,
    usable_item::ITEMS,
    functional_item::ITEMS,
];

/// 构造固态物品定义（默认单格堆叠上限 50）。
pub(crate) const fn solid(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        matter: ItemMatter::Solid,
        category,
        stack: Some(50),
    }
}

/// 构造液态物品定义（走管道，无堆叠上限）。
pub(crate) const fn liquid(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        matter: ItemMatter::Liquid,
        category,
        stack: None,
    }
}

/// 构造气态物品定义（走管道，无堆叠上限）。
pub(crate) const fn gas(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        matter: ItemMatter::Gas,
        category,
        stack: None,
    }
}
