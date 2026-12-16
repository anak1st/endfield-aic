use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::{
    FUEL_BATTERY_VALLEY_HC, FUEL_BATTERY_VALLEY_LC, FUEL_BATTERY_VALLEY_SC, FUEL_BATTERY_WULING_HC,
    FUEL_BATTERY_WULING_LC, FUEL_BATTERY_WULING_SC, FUEL_ORIGINIUM_ORE, ItemId,
};
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};

/// 热能池发电配方（共 7 条，按先四号谷地、后武陵及版本 v1.0 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::BurnOriginiumOre,
        name: "发电（源矿）",
        kind: RecipeKind::PowerGeneration {
            power_w: FUEL_ORIGINIUM_ORE.power_w,
        },
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ThermalBank, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: FUEL_ORIGINIUM_ORE.burn_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::OriginiumOre,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::BurnLcValleyBattery,
        name: "发电（低容谷地电池）",
        kind: RecipeKind::PowerGeneration {
            power_w: FUEL_BATTERY_VALLEY_LC.power_w,
        },
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ThermalBank, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: FUEL_BATTERY_VALLEY_LC.burn_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::BatteryValleyLc,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::BurnScValleyBattery,
        name: "发电（中容谷地电池）",
        kind: RecipeKind::PowerGeneration {
            power_w: FUEL_BATTERY_VALLEY_SC.power_w,
        },
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ThermalBank, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: FUEL_BATTERY_VALLEY_SC.burn_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::BatteryValleySc,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::BurnHcValleyBattery,
        name: "发电（高容谷地电池）",
        kind: RecipeKind::PowerGeneration {
            power_w: FUEL_BATTERY_VALLEY_HC.power_w,
        },
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ThermalBank, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: FUEL_BATTERY_VALLEY_HC.burn_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::BatteryValleyHc,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::BurnLcWulingBattery,
        name: "发电（低容武陵电池）",
        kind: RecipeKind::PowerGeneration {
            power_w: FUEL_BATTERY_WULING_LC.power_w,
        },
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ThermalBank, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: FUEL_BATTERY_WULING_LC.burn_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::BatteryWulingLc,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::BurnScWulingBattery,
        name: "发电（中容武陵电池）",
        kind: RecipeKind::PowerGeneration {
            power_w: FUEL_BATTERY_WULING_SC.power_w,
        },
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::ThermalBank, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: FUEL_BATTERY_WULING_SC.burn_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::BatteryWulingSc,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::BurnHcWulingBattery,
        name: "发电（高容武陵电池）",
        kind: RecipeKind::PowerGeneration {
            power_w: FUEL_BATTERY_WULING_HC.power_w,
        },
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ThermalBank, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: FUEL_BATTERY_WULING_HC.burn_secs as f64,
        inputs: &[ItemAmount {
            item: ItemId::BatteryWulingHc,
            amount: 1.0,
        }],
        outputs: &[],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
];
