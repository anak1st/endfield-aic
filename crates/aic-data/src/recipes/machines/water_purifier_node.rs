use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 净水节点配方（3 进污口满载 `360/min`，按 `30 污水 → 1 壤晶废液` 输出最高 `12/min` 壤晶废液）。
pub const RECIPES: &[RecipeDef] = &[RecipeDef {
    id: RecipeId::PurifySewageAtNode,
    name: "壤晶废液（净水节点）",
    kind: RecipeKind::Crafting,
    introduced_in: GameVersion::V1_4,
    buildings: &[BuildingId::WaterPurifierNode],
    building_mode: Some(BuildingMode::Liquid),
    duration_secs: 5.0,
    inputs: &[ItemAmount {
        item: ItemId::Sewage,
        amount: 30.0,
    }],
    outputs: &[ItemAmount {
        item: ItemId::XirconEffluent,
        amount: 1.0,
    }],
    activation_inputs: &[],
    environment: None,
}];
