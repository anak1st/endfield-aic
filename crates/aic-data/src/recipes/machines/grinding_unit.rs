use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 研磨机配方（共 7 条，全量 v1.0）。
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
        id: RecipeId::GrindDenseOrigocrustPowder,
        name: "致密晶体粉末（研磨）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::GrindingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::OrigocrustPowder,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::SandleafPowder,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::DenseOrigocrustPowder,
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
    RecipeDef {
        id: RecipeId::GrindCrystonPowder,
        name: "高晶粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::GrindingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::AmethystPowder,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::SandleafPowder,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::CrystonPowder,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::GrindDenseFerriumPowder,
        name: "致密蓝铁粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::GrindingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::FerriumPowder,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::SandleafPowder,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::DenseFerriumPowder,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::GrindGroundBuckflowerPowder,
        name: "细磨荞花粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::GrindingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::BuckflowerPowder,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::SandleafPowder,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::GroundBuckflowerPowder,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::GrindGroundCitromePowder,
        name: "细磨柑实粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::GrindingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CitromePowder,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::SandleafPowder,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::GroundCitromePowder,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
];
