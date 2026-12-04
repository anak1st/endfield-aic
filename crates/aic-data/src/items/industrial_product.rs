//! 官方物品分类：工业产物。

use crate::items::{ItemCategory, ItemDef, ItemId};
use crate::items::{gas, liquid, solid};

/// 工业产物物品列表（各类中间材料、液体/气体产物、明晦产物与工业组件）。
pub const ITEMS: &[ItemDef] = &[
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
];
