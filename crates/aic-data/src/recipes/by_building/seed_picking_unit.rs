use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 采种机配方
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::PickSandleafSeed,
        name: "采种砂叶",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::SeedPickingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Sandleaf,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::SandleafSeed,
            amount: 2.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PickJincaoSeed,
        name: "采种锦草",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::SeedPickingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Jincao,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::JincaoSeed,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
];
