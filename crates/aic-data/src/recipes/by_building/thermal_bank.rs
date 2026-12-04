use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 热能池发电配方
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::BurnLcWulingBattery,
        name: "发电（低容武陵电池）",
        kind: RecipeKind::PowerGeneration,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::ThermalBank],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 40.0,
        inputs: &[ItemAmount {
            item: ItemId::LcWulingBattery,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::BurnScWulingBattery,
        name: "发电（中容武陵电池）",
        kind: RecipeKind::PowerGeneration,
        introduced_in: GameVersion::V1_1,
        buildings: &[BuildingId::ThermalBank],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 40.0,
        inputs: &[ItemAmount {
            item: ItemId::ScWulingBattery,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::BurnHcWulingBattery,
        name: "发电（高容武陵电池）",
        kind: RecipeKind::PowerGeneration,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::ThermalBank],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 40.0,
        inputs: &[ItemAmount {
            item: ItemId::HcWulingBattery,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
    },
];
