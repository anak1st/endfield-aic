use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 拆解机配方：拆解当前保留的 4 种溶液瓶，回收空瓶与溶液。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::DismantleFerriumBottleJincao,
        name: "拆解蓝铁瓶(锦草溶液)",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::DismantlingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::FerriumBottleJincao,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[
                RecipeOutput {
                    item: ItemId::FerriumBottle,
                    amount: 1.0,
                    primary: true,
                },
                RecipeOutput {
                    item: ItemId::JincaoSolution,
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
        id: RecipeId::DismantleFerriumBottleYazhen,
        name: "拆解蓝铁瓶(芽针溶液)",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::DismantlingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::FerriumBottleYazhen,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[
                RecipeOutput {
                    item: ItemId::FerriumBottle,
                    amount: 1.0,
                    primary: true,
                },
                RecipeOutput {
                    item: ItemId::YazhenSolution,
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
        id: RecipeId::DismantleCupriumBottleJincao,
        name: "拆解赤铜瓶(锦草溶液)",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::DismantlingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumBottleJincao,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[
                RecipeOutput {
                    item: ItemId::CupriumBottle,
                    amount: 1.0,
                    primary: true,
                },
                RecipeOutput {
                    item: ItemId::JincaoSolution,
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
        id: RecipeId::DismantleCupriumBottleYazhen,
        name: "拆解赤铜瓶(芽针溶液)",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::DismantlingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::CupriumBottleYazhen,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[
                RecipeOutput {
                    item: ItemId::CupriumBottle,
                    amount: 1.0,
                    primary: true,
                },
                RecipeOutput {
                    item: ItemId::YazhenSolution,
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
