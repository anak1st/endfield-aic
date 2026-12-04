//! 官方物品分类：可用道具。

use crate::items::{ItemCategory, ItemDef, ItemId};
use crate::items::solid;

/// 可用道具物品列表（各类电池、药剂等）。
pub const ITEMS: &[ItemDef] = &[
    solid(
        ItemId::LcWulingBattery,
        "低容武陵电池",
        ItemCategory::UsableItem,
    ),
    solid(
        ItemId::ScWulingBattery,
        "中容武陵电池",
        ItemCategory::UsableItem,
    ),
    solid(
        ItemId::HcWulingBattery,
        "高容武陵电池",
        ItemCategory::UsableItem,
    ),
];
