use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{EnvironmentKind, EnvironmentRequirement, RecipeDef, RecipeId, RecipeKind};

/// 提纯机配方（共 7 条，按版本 v1.2 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::PurifyXirconEffluent,
        name: "壤晶废液（提纯机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_2,
        buildings: &[BuildingId::PurificationUnit],
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::InertXirconEffluent,
            amount: 4.0,
        }],
        outputs: &[
            ItemAmount {
                item: ItemId::XirconEffluent,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::CleanWater,
                amount: 1.0,
            },
        ],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PurifyRedCupriumSolution,
        name: "赫铜溶液（提纯机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_2,
        buildings: &[BuildingId::PurificationUnit],
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumSolution,
            amount: 4.0,
        }],
        outputs: &[
            ItemAmount {
                item: ItemId::RedCupriumSolution,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::PrecipitationAcid,
                amount: 1.0,
            },
        ],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PurifyGasRedCuprium,
        name: "气态赫铜（提纯机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: &[BuildingId::PurificationUnit],
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::GasCuprium,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::FilterCore,
                amount: 2.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::GasRedCuprium,
            amount: 2.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PurifyGasRedCupriumInert,
        name: "气态赫铜（提纯机·惰气）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: &[BuildingId::PurificationUnit],
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::GasCuprium,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::FilterCore,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::GasRedCuprium,
            amount: 2.0,
        }],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::InertGas,
            emitter: BuildingId::GasDispersingUnit,
            units: 1,
        }),
    },
    RecipeDef {
        id: RecipeId::PurifyHeavyXiragen,
        name: "重息壤气（提纯机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: &[BuildingId::PurificationUnit],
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
            item: ItemId::HeavyXiragen,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PurifyHeavyXiragenInert,
        name: "重息壤气（提纯机·惰气）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: &[BuildingId::PurificationUnit],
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
            item: ItemId::HeavyXiragen,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::InertGas,
            emitter: BuildingId::GasDispersingUnit,
            units: 1,
        }),
    },
    RecipeDef {
        id: RecipeId::PurifyClearBrightCupriumGas,
        name: "清型辉铜气（提纯机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::PurificationUnit],
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::TurbidBrightCupriumGas,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::FilterCore,
                amount: 2.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::ClearBrightCupriumGas,
            amount: 2.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
];
