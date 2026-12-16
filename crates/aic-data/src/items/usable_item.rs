//! 官方物品分类：可用道具（按四号谷地低→高，再武陵 v1.0 → v1.7 任务引入顺序排列）。

use crate::items::presets::{
    FUEL_BATTERY_VALLEY_HC, FUEL_BATTERY_VALLEY_LC, FUEL_BATTERY_VALLEY_SC, FUEL_BATTERY_WULING_HC,
    FUEL_BATTERY_WULING_LC, FUEL_BATTERY_WULING_SC, solid, solid_fuel,
};
use crate::items::{ItemCategory, ItemDef, ItemId};

/// 可用道具物品列表（爆炸物、药剂、食品、软饮、针剂与电池）。
pub const ITEMS: &[ItemDef] = &[
    // 四号谷地可用道具（低 → 高）
    solid(
        ItemId::IndustrialExplosive,
        "工业爆炸物",
        ItemCategory::UsableItem,
    ),
    solid(ItemId::BuckCapsule, "荞愈胶囊", ItemCategory::UsableItem),
    solid(ItemId::CitromeCanned, "柑实罐头", ItemCategory::UsableItem),
    solid_fuel(
        ItemId::BatteryValleyLc,
        "低容谷地电池",
        ItemCategory::UsableItem,
        FUEL_BATTERY_VALLEY_LC,
    ),
    solid(
        ItemId::BuckCapsuleB,
        "优质荞愈胶囊",
        ItemCategory::UsableItem,
    ),
    solid(
        ItemId::CitromeCannedB,
        "优质柑实罐头",
        ItemCategory::UsableItem,
    ),
    solid_fuel(
        ItemId::BatteryValleySc,
        "中容谷地电池",
        ItemCategory::UsableItem,
        FUEL_BATTERY_VALLEY_SC,
    ),
    solid(
        ItemId::BuckCapsuleA,
        "精选荞愈胶囊",
        ItemCategory::UsableItem,
    ),
    solid(
        ItemId::CitromeCannedA,
        "精选柑实罐头",
        ItemCategory::UsableItem,
    ),
    solid_fuel(
        ItemId::BatteryValleyHc,
        "高容谷地电池",
        ItemCategory::UsableItem,
        FUEL_BATTERY_VALLEY_HC,
    ),
    // 武陵可用道具（v1.0 → v1.7）
    solid(ItemId::JincaoDrink, "锦草软饮", ItemCategory::UsableItem),
    solid(ItemId::YazhenSyringe, "芽针针剂", ItemCategory::UsableItem),
    solid_fuel(
        ItemId::BatteryWulingLc,
        "低容武陵电池",
        ItemCategory::UsableItem,
        FUEL_BATTERY_WULING_LC,
    ),
    solid(ItemId::JincaoTea, "优质锦草软饮", ItemCategory::UsableItem),
    solid(
        ItemId::YazhenSyringeA,
        "优质芽针针剂",
        ItemCategory::UsableItem,
    ),
    solid_fuel(
        ItemId::BatteryWulingSc,
        "中容武陵电池",
        ItemCategory::UsableItem,
        FUEL_BATTERY_WULING_SC,
    ),
    solid_fuel(
        ItemId::BatteryWulingHc,
        "高容武陵电池",
        ItemCategory::UsableItem,
        FUEL_BATTERY_WULING_HC,
    ),
];
