use crate::ids::{BuildingId, ItemId, RecipeId};
use crate::types::{BuildingMode, GameVersion, ItemAmount, RecipeDef, RecipeKind};

/// 分影明晦炉运行配方
pub const RECIPES: &[RecipeDef] = &[RecipeDef {
    id: RecipeId::RunBipolarForge,
    name: "分影明晦炉投影维持",
    kind: RecipeKind::EnvironmentMaintenance,
    introduced_in: GameVersion::V1_7,
    buildings: &[BuildingId::BipolarForgeOfLuminance],
    building_mode: Some(BuildingMode::Gas),
    duration_secs: 10.0,
    inputs: &[ItemAmount {
        item: ItemId::Xiragen,
        amount: 1.0,
    }],
    outputs: &[],
    activation_inputs: &[],
    environment: None,
}];
