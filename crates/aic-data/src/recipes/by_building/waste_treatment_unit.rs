use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 废料处理机配方
pub const RECIPES: &[RecipeDef] = &[RecipeDef {
    id: RecipeId::TreatInertXirconEffluent,
    name: "废料处理（惰性壤晶废液）",
    kind: RecipeKind::Disposal,
    introduced_in: GameVersion::V1_1,
    buildings: &[BuildingId::WasteTreatmentUnit],
    building_mode: Some(BuildingMode::Liquid),
    duration_secs: 2.0,
    inputs: &[ItemAmount {
        item: ItemId::InertXirconEffluent,
        amount: 1.0,
    }],
    outputs: &[],
    activation_inputs: &[],
    environment: None,
}];
