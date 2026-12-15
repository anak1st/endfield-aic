use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 配件机配方（共 10 条，按先四号谷地、后武陵及版本 v1.0 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    crate::recipe! {
        id: RecipeId::FitAmethystPart,
        name: "紫晶零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::AmethystFiber,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::AmethystPart,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::FitCrystonPart,
        name: "高晶零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CrystonFiber,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CrystonPart,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::FitFerriumPart,
        name: "铁制零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Ferrium,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::FerriumPart,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::FitSteelPart,
        name: "钢制零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Steel,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::SteelPart,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::FitCupriumPart,
        name: "赤铜零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CupriumPart,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::FitRedCupriumPart,
        name: "赫铜零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_2,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumRed,
            amount: 5.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CupriumRedPart,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::FitScorchedCupriumPart,
        name: "灼铜零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumScorched,
            amount: 5.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CupriumScorchedPart,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::FitLuminCupriumPart,
        name: "明状赤铜零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumLumin,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CupriumLuminPart,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::FitTurbidCupriumPart,
        name: "晦状赤铜零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumTurbid,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CupriumTurbidPart,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::FitBrightCupriumPart,
        name: "辉铜零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumBright,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CupriumBrightPart,
            amount: 1.0,
        }],
    },
];
