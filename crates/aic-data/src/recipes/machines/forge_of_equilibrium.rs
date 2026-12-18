use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 平衡炉配方（共 3 条，全量 v1.7）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::BalanceRedCuprium,
        name: "赫铜块（平衡炉）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ForgeOfEquilibrium, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumLumin,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::CupriumTurbid,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumRed,
                amount: 5.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::BalanceHeavyXiranite,
        name: "重息壤（平衡炉）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ForgeOfEquilibrium, &[]),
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
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::XiraniteHeavy,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::BalanceBrightCuprium,
        name: "辉铜（平衡炉）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::ForgeOfEquilibrium, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Equiranite,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::Equprium,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumBright,
                amount: 5.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
