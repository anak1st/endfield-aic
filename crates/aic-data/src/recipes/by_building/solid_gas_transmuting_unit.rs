use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount, RateAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 固气转化机配方
pub const RECIPES: &[RecipeDef] = &[RecipeDef {
    id: RecipeId::XiraniteFromXiragen,
    name: "息壤（固气转化机）",
    kind: RecipeKind::Crafting,
    introduced_in: GameVersion::V1_4,
    buildings: &[BuildingId::SolidGasTransmutingUnit],
    building_mode: Some(BuildingMode::Solid),
    duration_secs: 2.0,
    inputs: &[ItemAmount {
        item: ItemId::Xiragen,
        amount: 1.0,
    }],
    outputs: &[ItemAmount {
        item: ItemId::Xiranite,
        amount: 1.0,
    }],
    activation_inputs: &[RateAmount {
        item: ItemId::Xiragen,
        per_min: 6.0,
    }],
    environment: None,
}];
