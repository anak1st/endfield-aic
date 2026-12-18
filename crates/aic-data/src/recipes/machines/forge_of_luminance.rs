use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};

/// 分影明晦炉运行配方
pub const RECIPES: &[RecipeDef] = &[RecipeDef {
    id: RecipeId::RunForgeOfLuminance,
    name: "明晦炉阵列维持",
    kind: RecipeKind::FormationMaintenance,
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
    activation_inputs: &[],
    environment: None,
    formation: None,
}];
