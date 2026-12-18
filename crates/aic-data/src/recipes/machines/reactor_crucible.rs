use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 反应池 / 扩容反应池共用配方（共 8 条，按武陵版本 v1.0 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::MixLiquidXiranite,
        name: "液化息壤",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(
            BuildingId::ReactorCrucible,
            &[BuildingId::ReactorCrucibleExpanded],
        ),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Xiranite,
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
                item: ItemId::XiraniteLiquid,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::MixJincaoSolution,
        name: "锦草溶液",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(
            BuildingId::ReactorCrucible,
            &[BuildingId::ReactorCrucibleExpanded],
        ),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::JincaoPowder,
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
                item: ItemId::JincaoSolution,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::MixYazhenSolution,
        name: "芽针溶液",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(
            BuildingId::ReactorCrucible,
            &[BuildingId::ReactorCrucibleExpanded],
        ),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::YazhenPowder,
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
                item: ItemId::YazhenSolution,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::MixXirconEffluent,
        name: "壤晶废液",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(
            BuildingId::ReactorCrucible,
            &[BuildingId::ReactorCrucibleExpanded],
        ),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::XiraniteLiquid,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::Sewage,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[
                RecipeOutput {
                    item: ItemId::XirconEffluent,
                    amount: 1.0,
                    primary: true,
                },
                RecipeOutput {
                    item: ItemId::XirconEffluentInert,
                    amount: 1.0,
                    primary: false,
                },
            ],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::MixXircon,
        name: "壤晶",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(
            BuildingId::ReactorCrucible,
            &[BuildingId::ReactorCrucibleExpanded],
        ),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::XirconEffluent,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::FerriumPowder,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[
                RecipeOutput {
                    item: ItemId::Xircon,
                    amount: 1.0,
                    primary: true,
                },
                RecipeOutput {
                    item: ItemId::Sewage,
                    amount: 1.0,
                    primary: false,
                },
            ],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::MixLiquidHeavyXiranite,
        name: "液化重息壤",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_2,
        buildings: RecipeBuildings::new(
            BuildingId::ReactorCrucible,
            &[BuildingId::ReactorCrucibleExpanded],
        ),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::XiraniteHeavy,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::AcidPrecipitation,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::XiraniteHeavyLiquid,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::MixCupriumSolution,
        name: "赤铜溶液",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_2,
        buildings: RecipeBuildings::new(
            BuildingId::ReactorCrucible,
            &[BuildingId::ReactorCrucibleExpanded],
        ),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumPowder,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::AcidPrecipitation,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumSolution,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::MixRedCuprium,
        name: "赫铜块（反应池）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_2,
        buildings: RecipeBuildings::new(
            BuildingId::ReactorCrucible,
            &[BuildingId::ReactorCrucibleExpanded],
        ),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumRedSolution,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::FerriumPowder,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[
                RecipeOutput {
                    item: ItemId::CupriumRed,
                    amount: 1.0,
                    primary: true,
                },
                RecipeOutput {
                    item: ItemId::Sewage,
                    amount: 1.0,
                    primary: false,
                },
            ],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
