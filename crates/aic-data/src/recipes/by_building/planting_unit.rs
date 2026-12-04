use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 种植机配方
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::PlantSandleaf,
        name: "种植砂叶",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::PlantingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::SandleafSeed,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::Sandleaf,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PlantJincao,
        name: "种植锦草",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::PlantingUnit],
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::JincaoSeed,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::CleanWater,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::Jincao,
            amount: 2.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
];
