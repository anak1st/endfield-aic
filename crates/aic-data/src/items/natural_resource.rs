//! 官方物品分类：自然资源。

use crate::items::{ItemCategory, ItemDef, ItemId};
use crate::items::{gas, liquid, solid};

/// 自然资源物品列表（矿石、水源、沉积酸、气体与农作物原料）。
pub const ITEMS: &[ItemDef] = &[
    solid(ItemId::OriginiumOre, "源矿", ItemCategory::NaturalResource),
    solid(ItemId::FerriumOre, "蓝铁矿", ItemCategory::NaturalResource),
    solid(ItemId::CupriumOre, "赤铜矿", ItemCategory::NaturalResource),
    solid(ItemId::AmethystOre, "紫晶矿", ItemCategory::NaturalResource),
    liquid(ItemId::CleanWater, "清水", ItemCategory::NaturalResource),
    liquid(
        ItemId::PrecipitationAcid,
        "沉积酸",
        ItemCategory::NaturalResource,
    ),
    gas(ItemId::Xiragen, "息壤气", ItemCategory::NaturalResource),
    gas(ItemId::Inergen, "惰气", ItemCategory::NaturalResource),
    solid(ItemId::Sandleaf, "砂叶", ItemCategory::NaturalResource),
    solid(ItemId::Jincao, "锦草", ItemCategory::NaturalResource),
];
