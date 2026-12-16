use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};

/// 净水节点配方：按 3 个进污管口满速吞吐（`360/min`）建模的污水处理装置。
///
/// 壤晶废液产量极低，仿真不追踪该产物，也不保留输出槽位以免堵塞。
pub const RECIPES: &[RecipeDef] = &[RecipeDef {
    id: RecipeId::PurifySewageAtNode,
    name: "污水处理（净水节点）",
    kind: RecipeKind::Disposal,
    introduced_in: GameVersion::V1_4,
    buildings: RecipeBuildings::new(BuildingId::WaterPurifierNode, &[]),
    building_mode: Some(BuildingMode::Liquid),
    duration_secs: 5.0,
    inputs: &[ItemAmount {
        item: ItemId::Sewage,
        amount: 30.0,
    }],
    outputs: &[],
    primary_output: None,
    output_branches: &[],
    activation_inputs: &[],
    environment: None,
}];
