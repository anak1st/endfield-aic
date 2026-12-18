use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{
    EnvironmentKind, EnvironmentRequirement, RecipeBuildings, RecipeDef, RecipeId, RecipeKind,
    RecipeOutcome, RecipeOutput,
};

/// 辉铜气的两种互斥结果：各 50% 概率产出清型 ×2 或浊型 ×2。
pub const BRIGHT_CUPRIUM_GAS_OUTCOMES: &[RecipeOutcome] = &[
    RecipeOutcome {
        weight: 1,
        outputs: &[RecipeOutput {
            item: ItemId::CupriumBrightGasClear,
            amount: 2.0,
            primary: true,
        }],
    },
    RecipeOutcome {
        weight: 1,
        outputs: &[RecipeOutput {
            item: ItemId::CupriumBrightGasTurbid,
            amount: 2.0,
            primary: false,
        }],
    },
];

/// 气体反应炉配方（共 2 条，按版本 v1.4 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::ReactGasScorchedCuprium,
        name: "气态灼铜（酸气）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::GasReactor, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumRedGas,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::Xiragen,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumScorchedGas,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::AcidGas,
            units: 1,
        }),
        formation: None,
    },
    RecipeDef {
        id: RecipeId::ReactBrightCupriumGas,
        name: "辉铜气（50% 清型 / 50% 浊型）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::GasReactor, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::EqupriumGas,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::EquiraniteGas,
                amount: 1.0,
            },
        ],
        outputs: BRIGHT_CUPRIUM_GAS_OUTCOMES,
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
