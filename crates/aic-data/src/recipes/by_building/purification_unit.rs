use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 提纯机配方
pub const RECIPES: &[RecipeDef] = &[RecipeDef {
    id: RecipeId::PurifyXirconEffluent,
    name: "壤晶废液（提纯机）",
    kind: RecipeKind::Crafting,
    introduced_in: GameVersion::V1_2,
    buildings: &[BuildingId::PurificationUnit],
    building_mode: Some(BuildingMode::Liquid),
    duration_secs: 2.0,
    inputs: &[ItemAmount {
        item: ItemId::InertXirconEffluent,
        amount: 4.0,
    }],
    outputs: &[
        ItemAmount {
            item: ItemId::XirconEffluent,
            amount: 1.0,
        },
        ItemAmount {
            item: ItemId::CleanWater,
            amount: 1.0,
        },
    ],
    activation_inputs: &[],
    environment: None,
}];
