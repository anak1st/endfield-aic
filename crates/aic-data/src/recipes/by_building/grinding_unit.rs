use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 研磨机配方
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::GrindDenseOriginiumPowder,
        name: "致密源石粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::GrindingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::OriginiumPowder,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::SandleafPowder,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::DenseOriginiumPowder,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::GrindDenseCarbonPowder,
        name: "致密碳粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::GrindingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CarbonPowder,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::SandleafPowder,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::DenseCarbonPowder,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
];
