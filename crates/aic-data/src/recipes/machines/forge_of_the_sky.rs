use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{
    EnvironmentKind, EnvironmentRequirement, RecipeBuildings, RecipeDef, RecipeId, RecipeKind,
};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 天有洪炉配方（按武陵版本 v1.0 → v1.7 顺序排列；规划优先级由 `priorities.rs` 独立控制）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::XiraniteFromStabilizedCarbon,
        name: "息壤（稳定碳块）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ForgeOfTheSky, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CarbonStabilized,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::WaterClean,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Xiranite,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::ForgeHeavyXiranite,
        name: "重息壤",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_2,
        buildings: RecipeBuildings::new(BuildingId::ForgeOfTheSky, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::XirconEffluent,
                amount: 5.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::XiraniteHeavy,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::XiraniteFromCarbon,
        name: "息壤（碳块·惰气）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::ForgeOfTheSky, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Carbon,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::WaterClean,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Xiranite,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::InertGas,
            units: 1,
        }),
        formation: None,
    },
];
