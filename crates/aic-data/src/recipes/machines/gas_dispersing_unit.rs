use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{EnvironmentKind, RecipeBuildings, RecipeDef, RecipeId, RecipeKind};

/// 气体散布机运行配方：消耗对应气体物品，向周围散布对应环境。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::DisperseInergen,
        name: "气体散布（惰气）",
        kind: RecipeKind::EnvironmentMaintenance {
            environment: EnvironmentKind::InertGas,
        },
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::GasDispersingUnit, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Inergen,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::DisperseAcridgen,
        name: "气体散布（酸气）",
        kind: RecipeKind::EnvironmentMaintenance {
            environment: EnvironmentKind::AcidGas,
        },
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::GasDispersingUnit, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Acridgen,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::DisperseSteam,
        name: "气体散布（水蒸气）",
        kind: RecipeKind::EnvironmentMaintenance {
            environment: EnvironmentKind::WaterVapor,
        },
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::GasDispersingUnit, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Steam,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::DisperseXiragen,
        name: "气体散布（息壤气）",
        kind: RecipeKind::EnvironmentMaintenance {
            environment: EnvironmentKind::Xiragen,
        },
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::GasDispersingUnit, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Xiragen,
            amount: 1.0,
        }],
        outputs: &[],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
