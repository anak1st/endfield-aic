use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 采种机配方（按先四号谷地、后武陵及版本顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::PickSandleafSeed,
        name: "采种砂叶",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::SeedPickingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Sandleaf,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::SandleafSeed,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PickBuckflowerSeed,
        name: "采种荞花",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::SeedPickingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Buckflower,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BuckflowerSeed,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PickCitromeSeed,
        name: "采种柑实",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::SeedPickingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Citrome,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CitromeSeed,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PickAketineSeed,
        name: "采种酮化灌木",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::SeedPickingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Aketine,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::AketineSeed,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PickJincaoSeed,
        name: "采种锦草",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::SeedPickingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Jincao,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::JincaoSeed,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PickYazhenSeed,
        name: "采种芽针",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::SeedPickingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Yazhen,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::YazhenSeed,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
