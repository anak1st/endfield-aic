use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{EnvironmentEmission, EnvironmentKind, RecipeDef, RecipeId, RecipeKind};

/// 气体散布机运行配方
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::DisperseInergen,
        name: "气体散布（惰气）",
        kind: RecipeKind::EnvironmentMaintenance {
            emits: EnvironmentEmission::Gas(EnvironmentKind::InertGas),
        },
        introduced_in: GameVersion::V1_4,
        buildings: &[BuildingId::GasDispersingUnit],
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Inergen,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::DisperseAcridgen,
        name: "气体散布（酸气）",
        kind: RecipeKind::EnvironmentMaintenance {
            emits: EnvironmentEmission::Gas(EnvironmentKind::AcidGas),
        },
        introduced_in: GameVersion::V1_4,
        buildings: &[BuildingId::GasDispersingUnit],
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Acridgen,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::DisperseSteam,
        name: "气体散布（水蒸气）",
        kind: RecipeKind::EnvironmentMaintenance {
            emits: EnvironmentEmission::Gas(EnvironmentKind::WaterVapor),
        },
        introduced_in: GameVersion::V1_4,
        buildings: &[BuildingId::GasDispersingUnit],
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Steam,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::DisperseXiragen,
        name: "气体散布（息壤气）",
        kind: RecipeKind::EnvironmentMaintenance {
            emits: EnvironmentEmission::Gas(EnvironmentKind::Xiragen),
        },
        introduced_in: GameVersion::V1_4,
        buildings: &[BuildingId::GasDispersingUnit],
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Xiragen,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
    },
];
