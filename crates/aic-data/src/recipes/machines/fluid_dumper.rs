use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};

/// 给水器倾倒配方（水或酸直接销毁，不产出物品）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::DumpCleanWater,
        name: "倾倒清水",
        kind: RecipeKind::Disposal,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::FluidDumper, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 0.5,
        inputs: &[ItemAmount {
            item: ItemId::WaterClean,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::DumpPrecipitationAcid,
        name: "倾倒沉积酸",
        kind: RecipeKind::Disposal,
        introduced_in: GameVersion::V1_2,
        buildings: RecipeBuildings::new(BuildingId::FluidDumper, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 0.5,
        inputs: &[ItemAmount {
            item: ItemId::AcidPrecipitation,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
];
