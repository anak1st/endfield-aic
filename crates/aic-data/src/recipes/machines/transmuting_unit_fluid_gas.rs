use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount, RateAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 液气转化机每台固定每分钟激活消耗（独立激活管道通入 `6/min` 液化息壤）。
const LIQUID_XIRANITE_ACTIVATION: &[RateAmount] = &[RateAmount {
    item: ItemId::XiraniteLiquid,
    per_min: 6.0,
}];

/// 液气转化机配方（共 12 条，全量 v1.4；每条均含独立 `6/min` 液化息壤激活消耗）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::TransmuteWaterFromSteam,
        name: "清水（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Steam,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::WaterClean,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteSteamFromWater,
        name: "水蒸气（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::WaterClean,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Steam,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteAcidFromAcridgen,
        name: "沉积酸（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Acridgen,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::AcidPrecipitation,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteAcridgenFromAcid,
        name: "酸气（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::AcidPrecipitation,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::Acridgen,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteLiquidXiraniteFromXiragen,
        name: "液化息壤（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Xiragen,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::XiraniteLiquid,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteXiragenFromLiquidXiranite,
        name: "息壤气（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::XiraniteLiquid,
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
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteLiquidHeavyXiraniteFromGas,
        name: "液化重息壤（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::XiragenHeavy,
            amount: 5.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::XiraniteHeavyLiquid,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteHeavyXiragenFromLiquid,
        name: "重息壤气（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::XiraniteHeavyLiquid,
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
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteCupriumSolutionFromGas,
        name: "赤铜溶液（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumGas,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumSolution,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteGasCupriumFromSolution,
        name: "气态赤铜（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumSolution,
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
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteRedCupriumSolutionFromGas,
        name: "赫铜溶液（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumRedGas,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumRedSolution,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::TransmuteGasRedCupriumFromSolution,
        name: "气态赫铜（液气转化机）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::TransmutingUnitFluidGas, &[]),
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumRedSolution,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumRedGas,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: LIQUID_XIRANITE_ACTIVATION,
        environment: None,
        formation: None,
    },
];
