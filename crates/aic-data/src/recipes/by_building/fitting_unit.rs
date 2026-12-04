use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 配件机配方
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::FitLuminCupriumPart,
        name: "明状赤铜零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::LuminCuprium,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::LuminCupriumPart,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::FitTurbidCupriumPart,
        name: "晦状赤铜零件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::FittingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::TurbidCuprium,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::TurbidCupriumPart,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
];
