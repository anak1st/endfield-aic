use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};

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
        outputs: &[ItemAmount {
            item: ItemId::WaterClean,
            amount: 1.0,
        }],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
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
        outputs: &[ItemAmount {
            item: ItemId::AcidPrecipitation,
            amount: 1.0,
        }],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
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
        outputs: &[ItemAmount {
            item: ItemId::Xiragen,
            amount: 1.0,
        }],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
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
        outputs: &[ItemAmount {
            item: ItemId::Inergen,
            amount: 1.0,
        }],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
];
