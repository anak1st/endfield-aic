use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 粉碎机配方（按先四号谷地、后武陵及版本 v1.0 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::ShredOriginiumPowder,
        name: "源石粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::ShreddingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::OriginiumOre,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::OriginiumPowder,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredFerriumPowder,
        name: "蓝铁粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::ShreddingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Ferrium,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::FerriumPowder,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredCarbonPowder,
        name: "碳粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::ShreddingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Carbon,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CarbonPowder,
            amount: 2.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredSandleafPowder,
        name: "砂叶粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::ShreddingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Sandleaf,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::SandleafPowder,
            amount: 3.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredCupriumPowder,
        name: "赤铜粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: &[BuildingId::ShreddingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CupriumPowder,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
];
