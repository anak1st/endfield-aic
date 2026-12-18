use crate::buildings::{BuildingId, BuildingMode};
use crate::common::GameVersion;
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::PumpCleanWater,
        name: "抽清水",
        kind: RecipeKind::Extraction,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::PumpFluid, &[BuildingId::PumpAcidMk2]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 1.0,
        inputs: &[],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::WaterClean,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PumpPrecipitationAcid,
        name: "抽沉积酸",
        kind: RecipeKind::Extraction,
        introduced_in: GameVersion::V1_2,
        buildings: RecipeBuildings::new(BuildingId::PumpAcidMk2, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 1.0,
        inputs: &[],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::AcidPrecipitation,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::ExtractXiragen,
        name: "采集息壤气",
        kind: RecipeKind::Extraction,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::PumpGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 3.0,
        inputs: &[],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Xiragen,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::ExtractInergen,
        name: "采集惰气",
        kind: RecipeKind::Extraction,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::PumpGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 3.0,
        inputs: &[],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Inergen,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
