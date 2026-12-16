//! 官方物品分类：自然资源（按四号谷地低→高，再武陵 v1.0 → v1.4 任务引入顺序排列）。

use crate::items::presets::{FUEL_ORIGINIUM_ORE, gas, liquid, solid, solid_fuel};
use crate::items::{ItemCategory, ItemDef, ItemId};

/// 自然资源物品列表（矿石、农作物、水源、沉积酸与气体）。
pub const ITEMS: &[ItemDef] = &[
    // 四号谷地自然资源（低 → 高）
    solid_fuel(
        ItemId::OriginiumOre,
        "源矿",
        ItemCategory::NaturalResource,
        FUEL_ORIGINIUM_ORE,
    ),
    solid(ItemId::AmethystOre, "紫晶矿", ItemCategory::NaturalResource),
    solid(ItemId::FerriumOre, "蓝铁矿", ItemCategory::NaturalResource),
    solid(ItemId::Buckflower, "荞花", ItemCategory::NaturalResource),
    solid(ItemId::Citrome, "柑实", ItemCategory::NaturalResource),
    solid(ItemId::Aketine, "酮化灌木", ItemCategory::NaturalResource),
    solid(ItemId::Sandleaf, "砂叶", ItemCategory::NaturalResource),
    // 武陵自然资源（v1.0 → v1.4）
    liquid(ItemId::WaterClean, "清水", ItemCategory::NaturalResource),
    solid(ItemId::Jincao, "锦草", ItemCategory::NaturalResource),
    solid(ItemId::Yazhen, "芽针", ItemCategory::NaturalResource),
    solid(ItemId::CupriumOre, "赤铜矿", ItemCategory::NaturalResource),
    liquid(
        ItemId::AcidPrecipitation,
        "沉积酸",
        ItemCategory::NaturalResource,
    ),
    gas(ItemId::Xiragen, "息壤气", ItemCategory::NaturalResource),
    gas(ItemId::Inergen, "惰气", ItemCategory::NaturalResource),
];
