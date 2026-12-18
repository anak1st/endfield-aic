use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 灌装机配方（共 10 条：6 条成品胶囊/罐头 + 4 条下游封装必需溶液瓶；跳过不常用的杂项瓶子×液体灌装）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::FillBuckCapsule,
        name: "荞愈胶囊",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::FillingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::AmethystBottle,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::BuckflowerPowder,
                amount: 5.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BuckCapsule,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::FillBuckCapsuleB,
        name: "优质荞愈胶囊",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::FillingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::FerriumBottle,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::BuckflowerPowder,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BuckCapsuleB,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::FillBuckCapsuleA,
        name: "精选荞愈胶囊",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::FillingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::SteelBottle,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::BuckflowerPowderGround,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BuckCapsuleA,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::FillCannedCitrome,
        name: "柑实罐头",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::FillingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::AmethystBottle,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::CitromePowder,
                amount: 5.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CitromeCanned,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::FillCannedCitromeB,
        name: "优质柑实罐头",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::FillingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::FerriumBottle,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::CitromePowder,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CitromeCannedB,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::FillCannedCitromeA,
        name: "精选柑实罐头",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::FillingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::SteelBottle,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::CitromePowderGround,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CitromeCannedA,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::FillFerriumBottleJincao,
        name: "蓝铁瓶(锦草溶液)",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::FillingUnit, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::FerriumBottle,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::JincaoSolution,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::FerriumBottleJincao,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::FillFerriumBottleYazhen,
        name: "蓝铁瓶(芽针溶液)",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::FillingUnit, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::FerriumBottle,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::YazhenSolution,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::FerriumBottleYazhen,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::FillCupriumBottleJincao,
        name: "赤铜瓶(锦草溶液)",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::FillingUnit, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumBottle,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::JincaoSolution,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumBottleJincao,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::FillCupriumBottleYazhen,
        name: "赤铜瓶(芽针溶液)",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::FillingUnit, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumBottle,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::YazhenSolution,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumBottleYazhen,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
