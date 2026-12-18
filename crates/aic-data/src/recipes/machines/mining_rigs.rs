use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::ExtractOriginiumOre,
        name: "开采源矿",
        kind: RecipeKind::Extraction,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(
            BuildingId::MiningRigElectric,
            &[BuildingId::MiningRigElectricMk2],
        ),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 3.0,
        inputs: &[],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::OriginiumOre,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::ExtractAmethystOre,
        name: "开采紫晶矿",
        kind: RecipeKind::Extraction,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(
            BuildingId::MiningRigElectric,
            &[BuildingId::MiningRigElectricMk2],
        ),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 3.0,
        inputs: &[],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::AmethystOre,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::ExtractFerriumOre,
        name: "开采蓝铁矿",
        kind: RecipeKind::Extraction,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::MiningRigElectricMk2, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 3.0,
        inputs: &[],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::FerriumOre,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::ExtractCupriumOre,
        name: "开采赤铜矿",
        kind: RecipeKind::Extraction,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::MiningRigHydro, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 3.0,
        inputs: &[ItemAmount {
            item: ItemId::WaterClean,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumOre,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
