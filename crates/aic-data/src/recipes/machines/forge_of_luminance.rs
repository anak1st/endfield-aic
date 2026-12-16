use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{EnvironmentEmission, RecipeBuildings, RecipeDef, RecipeId, RecipeKind};

/// 分影明晦炉运行配方
pub const RECIPES: &[RecipeDef] = &[RecipeDef {
    id: RecipeId::RunForgeOfLuminance,
    name: "分影明晦炉投影维持",
    kind: RecipeKind::EnvironmentMaintenance {
        emits: EnvironmentEmission::LuminanceProjection,
    },
    introduced_in: GameVersion::V1_7,
    buildings: RecipeBuildings::new(
        BuildingId::ForgeOfLuminanceBipolar,
        &[BuildingId::ForgeOfLuminance],
    ),
    building_mode: Some(BuildingMode::Gas),
    duration_secs: 10.0,
    inputs: &[ItemAmount {
        item: ItemId::Xiragen,
        amount: 1.0,
    }],
    outputs: &[],
    primary_output: None,
    output_branches: &[],
    activation_inputs: &[],
    environment: None,
}];
