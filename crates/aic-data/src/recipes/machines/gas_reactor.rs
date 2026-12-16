use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{
    EnvironmentKind, EnvironmentRequirement, OutputBranch, RecipeBuildings, RecipeDef, RecipeId,
    RecipeKind,
};

/// 辉铜气离散仿真真实概率分支（50% 清型 ×2 / 50% 浊型 ×2）。
pub const BRIGHT_CUPRIUM_GAS_BRANCHES: &[OutputBranch] = &[
    OutputBranch {
        weight: 1,
        outputs: &[ItemAmount {
            item: ItemId::CupriumBrightGasClear,
            amount: 2.0,
        }],
    },
    OutputBranch {
        weight: 1,
        outputs: &[ItemAmount {
            item: ItemId::CupriumBrightGasTurbid,
            amount: 2.0,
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
        outputs: &[ItemAmount {
            item: ItemId::CupriumScorchedGas,
            amount: 1.0,
        }],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::AcidGas,
            units: 1,
        }),
    },
    // 实机为 50% 概率产出清型辉铜气 x2、50% 概率产出浊型辉铜气 x2；静态 outputs 仅作为规划期望值 1:1，离散仿真默认按 output_branches 掷骰。
    RecipeDef {
        id: RecipeId::ReactBrightCupriumGas,
        name: "辉铜气（50% 清/浊期望）",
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
        outputs: &[
            ItemAmount {
                item: ItemId::CupriumBrightGasClear,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::CupriumBrightGasTurbid,
                amount: 1.0,
            },
        ],
        primary_output: Some(ItemId::CupriumBrightGasClear),
        output_branches: BRIGHT_CUPRIUM_GAS_BRANCHES,
        activation_inputs: &[],
        environment: None,
    },
];
