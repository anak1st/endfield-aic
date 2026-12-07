//! 跨领域共享的基础值类型与强类型 ID 生成宏。
//!
//! 本模块只承载被多个数据领域共同依赖的轻量原语：
//! - `define_id_enum!`：为各领域的强类型枚举统一生成 `ALL`、`COUNT`、`as_str`、`index`、`from_slug` 与 `Display`；
//! - `GameVersion`：建筑、配方与基地首次引入的版本号元数据；
//! - `Direction`：2D 基地网格四向枚举（北/东/南/西）；
//! - `ItemAmount` / `RateAmount`：单周期物品数量与每分钟流量速率。

use serde::{Deserialize, Serialize};
use std::fmt;

use crate::items::ItemId;

/// 声明强类型标识枚举的内部宏。
///
/// 所有物品、建筑、配方、地区均使用官方英文 `snake_case` 作为稳定字符串标识，
/// 同时枚举判别值可直接作为紧凑数组下标（`index()`），避免在热循环中进行哈希查找。
///
/// 自动生成：
/// - `ALL`：按注册顺序排列的全量枚举切片，方便穷举与完整性自检；
/// - `COUNT`：枚举项总数，可用于编译期定长数组；
/// - `as_str` / `from_slug` / `Display`：与 `serde(rename_all = "snake_case")` 保持一致的字符串互转；
/// - `index`：将枚举值转为 `usize` 索引。
macro_rules! define_id_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $(
                $variant:ident => $slug:literal
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name {
            $($variant),*
        }

        impl $name {
            /// 全量枚举项切片（按定义顺序）。
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
            /// 枚举项总数。
            pub const COUNT: usize = Self::ALL.len();

            /// 返回与官方英文对应的稳定 `snake_case` 标识字符串。
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $slug),*
                }
            }

            /// 返回连续的 `usize` 数组下标，便于在规划与仿真热路径上用数组直寻。
            pub const fn index(self) -> usize {
                self as usize
            }

            /// 按精确的 `snake_case` 字符串反查枚举项。
            pub fn from_slug(slug: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|id| id.as_str() == slug)
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

pub(crate) use define_id_enum;

/// 建筑、配方或基地首次引入的游戏版本号。
///
/// 仅用于文档记录与版本追溯，**不作为**规划器默认配方优先级的隐式排序依据；
/// 配方优先级统一在 `recipes::priorities` 中显式声明。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GameVersion {
    /// 公测基础工业版本（四号谷地 + 武陵一期）。
    #[serde(rename = "1.0")]
    V1_0,
    /// 武陵二期（水驱矿机、精炼炉液体模式、废料处理机、暗管等）。
    #[serde(rename = "1.1")]
    V1_1,
    /// 武陵三期与实验园区（扩容反应池、提纯机、净水节点、二型耐酸水泵等）。
    #[serde(rename = "1.2")]
    V1_2,
    /// 气体工业大版本（气体收集泵、气体散布机、固气/液气转化机、管道准入口限速等）。
    #[serde(rename = "1.4")]
    V1_4,
    /// 武陵矿点与气矿扩充版本。
    #[serde(rename = "1.5")]
    V1_5,
    /// 武陵矿点与气矿进一步扩充版本。
    #[serde(rename = "1.6")]
    V1_6,
    /// 武陵旧水坝与明晦科技版本（明晦炉、分影明晦炉、平衡炉、明/晦/衡阵列等）。
    #[serde(rename = "1.7")]
    V1_7,
}

impl GameVersion {
    /// 返回形如 `"v1.4"` 的版本号展示文本。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V1_0 => "v1.0",
            Self::V1_1 => "v1.1",
            Self::V1_2 => "v1.2",
            Self::V1_4 => "v1.4",
            Self::V1_5 => "v1.5",
            Self::V1_6 => "v1.6",
            Self::V1_7 => "v1.7",
        }
    }
}

impl fmt::Display for GameVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 2D 基地网格上的四个基本朝向（以北为上、东为右、设备旋转角 `0°` 为基准）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    /// 返回顺时针旋转 `rot` 度（90 的整数倍）后的朝向。
    pub const fn rotate_cw(self, rot: u16) -> Self {
        let idx = match self {
            Self::North => 0,
            Self::East => 1,
            Self::South => 2,
            Self::West => 3,
        };
        match (idx + (rot / 90) % 4) % 4 {
            0 => Self::North,
            1 => Self::East,
            2 => Self::South,
            _ => Self::West,
        }
    }

    /// 返回相反朝向。
    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    /// 返回该方向对应的单格坐标增量 `(dx, dy)`（北为 `-y`，东为 `+x`）。
    pub const fn delta(self) -> (i32, i32) {
        match self {
            Self::North => (0, -1),
            Self::East => (1, 0),
            Self::South => (0, 1),
            Self::West => (-1, 0),
        }
    }
}

/// 单次制作周期内的物品数量。
///
/// 使用浮点数以统一表达概率转化类配方的期望产出（例如 `0.8` 成品 + `0.2` 返料）。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ItemAmount {
    /// 涉及的物品标识。
    pub item: ItemId,
    /// 单周期消耗或产出的数量。
    pub amount: f64,
}

/// 按分钟计量的持续流量速率（单位：个/分钟）。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RateAmount {
    /// 涉及的物品标识。
    pub item: ItemId,
    /// 每分钟持续速率。
    pub per_min: f64,
}
