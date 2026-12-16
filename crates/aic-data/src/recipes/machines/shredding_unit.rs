use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 粉碎机配方（按先四号谷地、后武陵及版本 v1.0 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::ShredOriginiumPowder,
        name: "源石粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::OriginiumOre,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::OriginiumPowder,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredOrigocrustPowder,
        name: "晶体外壳粉末（粉碎）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Origocrust,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::OrigocrustPowder,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredAmethystPowder,
        name: "紫晶粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::AmethystFiber,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::AmethystPowder,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredFerriumPowder,
        name: "蓝铁粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Ferrium,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::FerriumPowder,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredCarbonPowder,
        name: "碳粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Carbon,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CarbonPowder,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredSandleafPowder,
        name: "砂叶粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Sandleaf,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::SandleafPowder,
                amount: 3.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredBuckflowerPowder,
        name: "荞花粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Buckflower,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BuckflowerPowder,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredCitromePowder,
        name: "柑实粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Citrome,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CitromePowder,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredAketinePowder,
        name: "酮化灌木粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Aketine,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::AketinePowder,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredJincaoPowder,
        name: "锦草粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Jincao,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::JincaoPowder,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredYazhenPowder,
        name: "芽针粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Yazhen,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::YazhenPowder,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::ShredCupriumPowder,
        name: "赤铜粉末",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::ShreddingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumPowder,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
    },
];
