use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount, RateAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 固气转化机每台固定每分钟激活消耗（独立激活管道通入 `6/min` 息壤气）。
const XIRAGEN_ACTIVATION: &[RateAmount] = &[RateAmount {
    item: ItemId::Xiragen,
    per_min: 6.0,
}];

/// 固气转化机配方（共 16 条，按版本 v1.4 → v1.7 顺序排列；每条均含独立 `6/min` 息壤气激活消耗）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::XiraniteFromXiragen,
        name: "息壤（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Solid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Xiragen,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Xiranite,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::XiragenFromXiranite,
        name: "息壤气（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Xiragen,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::HeavyXiraniteFromGas,
        name: "重息壤（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Solid),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::XiragenHeavy,
            amount: 5.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::XiraniteHeavy,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::HeavyXiragenFromSolid,
        name: "重息壤气（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::XiraniteHeavy,
            amount: 2.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::XiragenHeavy,
                amount: 5.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::CupriumFromGas,
        name: "赤铜块（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Solid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumGas,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Cuprium,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::GasCupriumFromSolid,
        name: "气态赤铜（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 2.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumGas,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::RedCupriumFromGas,
        name: "赫铜块（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Solid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumRedGas,
            amount: 2.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumRed,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::GasRedCupriumFromSolid,
        name: "气态赫铜（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumRed,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumRedGas,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ScorchedCupriumFromGas,
        name: "灼铜块（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Solid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumScorchedGas,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumScorched,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::GasScorchedCupriumFromSolid,
        name: "气态灼铜（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumScorched,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumScorchedGas,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::EquiraniteFromGas,
        name: "衡息壤（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Solid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::EquiraniteGas,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Equiranite,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::GasEquiraniteFromSolid,
        name: "气态衡息壤（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Equiranite,
            amount: 2.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::EquiraniteGas,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::EqupriumFromGas,
        name: "衡铜（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Solid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::EqupriumGas,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Equprium,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::GasEqupriumFromSolid,
        name: "气态衡铜（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Equprium,
            amount: 2.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::EqupriumGas,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::BrightCupriumFromGas,
        name: "辉铜（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Solid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumBrightGasClear,
            amount: 2.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumBright,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ClearBrightCupriumGasFromSolid,
        name: "清型辉铜气（固气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitSolidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumBright,
            amount: 2.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumBrightGasClear,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: XIRAGEN_ACTIVATION,
        environment: None,
    },
];
