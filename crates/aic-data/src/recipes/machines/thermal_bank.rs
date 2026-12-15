use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 热能池发电配方（共 7 条，按先四号谷地、后武陵及版本 v1.0 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    crate::recipe! {
        id: RecipeId::BurnOriginiumOre,
        name: "发电（源矿）",
        kind: RecipeKind::PowerGeneration { power_w: 50 },
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::ThermalBank],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 8.0,
        inputs: &[ItemAmount {
            item: ItemId::OriginiumOre,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::BurnLcValleyBattery,
        name: "发电（低容谷地电池）",
        kind: RecipeKind::PowerGeneration { power_w: 220 },
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::ThermalBank],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 40.0,
        inputs: &[ItemAmount {
            item: ItemId::BatteryValleyLc,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::BurnScValleyBattery,
        name: "发电（中容谷地电池）",
        kind: RecipeKind::PowerGeneration { power_w: 420 },
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::ThermalBank],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 40.0,
        inputs: &[ItemAmount {
            item: ItemId::BatteryValleySc,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::BurnHcValleyBattery,
        name: "发电（高容谷地电池）",
        kind: RecipeKind::PowerGeneration { power_w: 1100 },
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::ThermalBank],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 40.0,
        inputs: &[ItemAmount {
            item: ItemId::BatteryValleyHc,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::BurnLcWulingBattery,
        name: "发电（低容武陵电池）",
        kind: RecipeKind::PowerGeneration { power_w: 1600 },
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::ThermalBank],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 40.0,
        inputs: &[ItemAmount {
            item: ItemId::BatteryWulingLc,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::BurnScWulingBattery,
        name: "发电（中容武陵电池）",
        kind: RecipeKind::PowerGeneration { power_w: 3200 },
        introduced_in: GameVersion::V1_1,
        buildings: &[BuildingId::ThermalBank],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 40.0,
        inputs: &[ItemAmount {
            item: ItemId::BatteryWulingSc,
            amount: 1.0,
        }],
    },
    crate::recipe! {
        id: RecipeId::BurnHcWulingBattery,
        name: "发电（高容武陵电池）",
        kind: RecipeKind::PowerGeneration { power_w: 6400 },
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::ThermalBank],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 40.0,
        inputs: &[ItemAmount {
            item: ItemId::BatteryWulingHc,
            amount: 1.0,
        }],
    },
];
