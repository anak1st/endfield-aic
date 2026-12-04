//! 物品领域数据结构定义（物理形态、官方分类与静态定义）。

use serde::{Deserialize, Serialize};

use crate::items::ItemId;

/// 物品的物理传输形态（决定使用传送带还是管道运输）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemMatter {
    /// 固态物品（走传送带）。
    Solid,
    /// 液态流体（走管道）。
    Liquid,
    /// 气态流体（走管道）。
    Gas,
}

/// 游戏内官方物品分类（4 大分类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemCategory {
    /// 自然资源（矿石、清水、沉积酸、息壤气、惰气、农作物等）。
    NaturalResource,
    /// 工业产物（各类粉末、金属块、息壤、废液、零件与工业组件）。
    IndustrialProduct,
    /// 可用道具（各类电池、药剂等消耗/使用品）。
    UsableItem,
    /// 功能道具（如各地区调度券）。
    FunctionalItem,
}

/// 物品静态定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ItemDef {
    /// 物品唯一强类型标识。
    pub id: ItemId,
    /// 游戏内官方中文名称。
    pub name: &'static str,
    /// 物理传输形态（固态 / 液态 / 气态）。
    pub matter: ItemMatter,
    /// 游戏内官方物品分类。
    pub category: ItemCategory,
    /// 单格堆叠上限；液体与气体无堆叠概念，记为 `None`。
    pub stack: Option<u32>,
}
