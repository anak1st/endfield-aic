use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 平衡炉配方
pub const RECIPES: &[RecipeDef] = &[RecipeDef {
    id: RecipeId::BalanceHeavyXiranite,
    name: "重息壤（平衡炉）",
    kind: RecipeKind::Crafting,
    introduced_in: GameVersion::V1_7,
    buildings: &[BuildingId::ForgeOfEquilibrium],
    building_mode: Some(BuildingMode::Normal),
    duration_secs: 10.0,
    inputs: &[
        ItemAmount {
            item: ItemId::Luminarite,
            amount: 5.0,
        },
        ItemAmount {
            item: ItemId::Turbidarite,
            amount: 5.0,
        },
    ],
    outputs: &[ItemAmount {
        item: ItemId::HeavyXiranite,
        amount: 2.0,
    }],
    activation_inputs: &[],
    environment: None,
}];
