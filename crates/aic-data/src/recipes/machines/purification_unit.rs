use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{
    EnvironmentKind, EnvironmentRequirement, RecipeBuildings, RecipeDef, RecipeId, RecipeKind,
};

/// 提纯机配方（共 7 条，按版本 v1.2 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::PurifyXirconEffluent,
        name: "壤晶废液（提纯机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_2,
        buildings: RecipeBuildings::new(BuildingId::PurificationUnit, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::XirconEffluentInert,
            amount: 4.0,
        }],
        outputs: &[
            ItemAmount {
                item: ItemId::XirconEffluent,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::WaterClean,
                amount: 1.0,
            },
        ],
        primary_output: Some(ItemId::XirconEffluent),
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PurifyRedCupriumSolution,
        name: "赫铜溶液（提纯机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_2,
        buildings: RecipeBuildings::new(BuildingId::PurificationUnit, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumSolution,
            amount: 4.0,
        }],
        outputs: &[
            ItemAmount {
                item: ItemId::CupriumRedSolution,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::AcidPrecipitation,
                amount: 1.0,
            },
        ],
        primary_output: Some(ItemId::CupriumRedSolution),
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PurifyGasRedCuprium,
        name: "气态赫铜（提纯机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::PurificationUnit, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumGas,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::FilterCore,
                amount: 2.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::CupriumRedGas,
            amount: 2.0,
        }],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PurifyGasRedCupriumInert,
        name: "气态赫铜（提纯机·惰气）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::PurificationUnit, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumGas,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::FilterCore,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::CupriumRedGas,
            amount: 2.0,
        }],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::InertGas,
            units: 1,
        }),
    },
    RecipeDef {
        id: RecipeId::PurifyHeavyXiragen,
        name: "重息壤气（提纯机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::PurificationUnit, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Xiragen,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::FilterCore,
                amount: 2.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::XiragenHeavy,
            amount: 1.0,
        }],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PurifyHeavyXiragenInert,
        name: "重息壤气（提纯机·惰气）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::PurificationUnit, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Xiragen,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::FilterCore,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::XiragenHeavy,
            amount: 1.0,
        }],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::InertGas,
            units: 1,
        }),
    },
    RecipeDef {
        id: RecipeId::PurifyClearBrightCupriumGas,
        name: "清型辉铜气（提纯机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::PurificationUnit, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumBrightGasTurbid,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::FilterCore,
                amount: 2.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::CupriumBrightGasClear,
            amount: 2.0,
        }],
        primary_output: None,
        output_branches: &[],
        activation_inputs: &[],
        environment: None,
    },
];
