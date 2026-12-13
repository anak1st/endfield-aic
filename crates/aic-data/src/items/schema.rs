//! 物品领域数据结构定义（物理形态、燃料特性、官方分类与静态定义）。

use serde::{Deserialize, Serialize};

use crate::items::ItemId;

/// 物品的物理传输形态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemMatter {
    /// 固态物品。
    Solid,
    /// 液态流体。
    Liquid,
    /// 气态流体。
    Gas,
}

/// 单条传送带的理论满载速率（个/分钟）。
pub const BELT_CAPACITY_PER_MIN: f64 = 30.0;
/// 单条管道的理论满载速率（个/分钟）。
pub const PIPE_CAPACITY_PER_MIN: f64 = 120.0;

impl ItemMatter {
    /// 该物态可用的单条物流通道满载速率（个/分钟）：固态走传送带，液/气态走管道。
    pub const fn channel_capacity_per_min(self) -> f64 {
        match self {
            Self::Solid => BELT_CAPACITY_PER_MIN,
            Self::Liquid | Self::Gas => PIPE_CAPACITY_PER_MIN,
        }
    }
}

/// 物品的物理承载形式（固态携带单格堆叠上限，液/气态无堆叠概念）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemForm {
    /// 固态物品。
    Solid {
        /// 单个槽位允许堆叠的最大件数。
        stack: u32,
    },
    /// 液态流体。
    Liquid,
    /// 气态流体。
    Gas,
}

impl ItemForm {
    /// 返回对应的轻量物理形态枚举。
    pub const fn matter(self) -> ItemMatter {
        match self {
            Self::Solid { .. } => ItemMatter::Solid,
            Self::Liquid => ItemMatter::Liquid,
            Self::Gas => ItemMatter::Gas,
        }
    }

    /// 若为固态物品则返回单格堆叠上限；液/气态返回 `None`。
    pub const fn stack(self) -> Option<u32> {
        match self {
            Self::Solid { stack } => Some(stack),
            Self::Liquid | Self::Gas => None,
        }
    }

    /// 是否为固态物品。
    pub const fn is_solid(self) -> bool {
        matches!(self, Self::Solid { .. })
    }
}

/// 物品作为热能池燃料的固有发电参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FuelSpec {
    /// 在热能池中燃烧时的额定发电功率（W）。
    pub power_w: u32,
    /// 单件燃料的燃烧持续时间（秒）。
    pub burn_secs: u32,
}

/// 游戏内官方物品分类（4 大分类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemCategory {
    /// 自然资源（开采类原矿、自然流体、自然气体与农作物）。
    NaturalResource,
    /// 工业产物（冶炼、加工、化工、合成得到的中间品与工业组件）。
    IndustrialProduct,
    /// 可用道具（消耗型电池、药剂等终端可用物品）。
    UsableItem,
    /// 功能道具（地区调度与任务流转类道具）。
    FunctionalItem,
}

/// 物品静态定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ItemDef {
    /// 物品唯一强类型标识。
    pub id: ItemId,
    /// 游戏内官方中文名称。
    pub name: &'static str,
    /// 物理承载形式（固态含堆叠上限，液/气态无堆叠）。
    pub form: ItemForm,
    /// 游戏内官方物品分类。
    pub category: ItemCategory,
    /// 若该物品可在热能池燃烧发电，则声明其燃料参数。
    pub fuel: Option<FuelSpec>,
}

impl ItemDef {
    /// 返回物品的物理传输形态。
    pub const fn matter(&self) -> ItemMatter {
        self.form.matter()
    }

    /// 返回物品的单格堆叠上限（液/气态为 `None`）。
    pub const fn stack(&self) -> Option<u32> {
        self.form.stack()
    }
}
