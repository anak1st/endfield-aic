//! 物品静态数据表。
//!
//! 按游戏内官方 4 类物品顺序（自然资源、工业产物、可用道具、功能道具）集中维护，
//! 并通过辅助构造函数统一设置固态堆叠上限与流体无堆叠属性。

use crate::ids::ItemId;
use crate::types::{ItemCategory, ItemDef, ItemMatter};

/// 构造固态物品定义（默认单格堆叠上限 50）。
const fn solid(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        matter: ItemMatter::Solid,
        category,
        stack: Some(50),
    }
}

/// 构造液态物品定义（走管道，无堆叠上限）。
const fn liquid(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        matter: ItemMatter::Liquid,
        category,
        stack: None,
    }
}

/// 构造气态物品定义（走管道，无堆叠上限）。
const fn gas(id: ItemId, name: &'static str, category: ItemCategory) -> ItemDef {
    ItemDef {
        id,
        name,
        matter: ItemMatter::Gas,
        category,
        stack: None,
    }
}

/// 全量内置物品定义表。
pub const ITEMS: &[ItemDef] = &[
    // 自然资源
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
    // 工业产物
    liquid(ItemId::Sewage, "污水", ItemCategory::IndustrialProduct),
    gas(ItemId::Acridgen, "酸气", ItemCategory::IndustrialProduct),
    solid(
        ItemId::SandleafSeed,
        "砂叶种子",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::SandleafPowder,
        "砂叶粉末",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::JincaoSeed,
        "锦草种子",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::OriginiumPowder,
        "源石粉末",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::DenseOriginiumPowder,
        "致密源石粉末",
        ItemCategory::IndustrialProduct,
    ),
    solid(ItemId::Ferrium, "蓝铁块", ItemCategory::IndustrialProduct),
    solid(
        ItemId::FerriumPowder,
        "蓝铁粉末",
        ItemCategory::IndustrialProduct,
    ),
    solid(ItemId::Cuprium, "赤铜块", ItemCategory::IndustrialProduct),
    solid(
        ItemId::CupriumPowder,
        "赤铜粉末",
        ItemCategory::IndustrialProduct,
    ),
    solid(ItemId::Carbon, "碳块", ItemCategory::IndustrialProduct),
    solid(
        ItemId::CarbonPowder,
        "碳粉末",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::DenseCarbonPowder,
        "致密碳粉末",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::StabilizedCarbon,
        "稳定碳块",
        ItemCategory::IndustrialProduct,
    ),
    solid(ItemId::Xiranite, "息壤", ItemCategory::IndustrialProduct),
    liquid(
        ItemId::LiquidXiranite,
        "液化息壤",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::HeavyXiranite,
        "重息壤",
        ItemCategory::IndustrialProduct,
    ),
    liquid(
        ItemId::LiquidHeavyXiranite,
        "液化重息壤",
        ItemCategory::IndustrialProduct,
    ),
    liquid(
        ItemId::XirconEffluent,
        "壤晶废液",
        ItemCategory::IndustrialProduct,
    ),
    liquid(
        ItemId::InertXirconEffluent,
        "惰性壤晶废液",
        ItemCategory::IndustrialProduct,
    ),
    solid(ItemId::Xircon, "壤晶", ItemCategory::IndustrialProduct),
    solid(
        ItemId::Luminarite,
        "明状息壤",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::Turbidarite,
        "晦状息壤",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::Equiranite,
        "衡息壤",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::LuminCuprium,
        "明状赤铜",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::TurbidCuprium,
        "晦状赤铜",
        ItemCategory::IndustrialProduct,
    ),
    solid(ItemId::Equprium, "衡铜", ItemCategory::IndustrialProduct),
    solid(
        ItemId::LuminCupriumPart,
        "明状赤铜零件",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::TurbidCupriumPart,
        "晦状赤铜零件",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::CupkgLuminariteComponent,
        "铜封明壤元件",
        ItemCategory::IndustrialProduct,
    ),
    solid(
        ItemId::CupkgHeavyIc,
        "铜封重装组件",
        ItemCategory::IndustrialProduct,
    ),
    // 可用道具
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
