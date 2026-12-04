use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 精炼炉配方（按先四号谷地、后武陵及版本 v1.0 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::RefineFerrium,
        name: "蓝铁块",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::RefiningUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::FerriumOre,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::Ferrium,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::RefineCarbonFromSandleaf,
        name: "碳块（砂叶）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::RefiningUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Sandleaf,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::Carbon,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::RefineStabilizedCarbon,
        name: "稳定碳块",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::RefiningUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::DenseCarbonPowder,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::StabilizedCarbon,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::RefineCarbonFromJincao,
        name: "碳块（锦草）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::RefiningUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[ItemAmount {
            item: ItemId::Jincao,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::Carbon,
            amount: 2.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::RefineCuprium,
        name: "赤铜块",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: &[BuildingId::RefiningUnit],
        building_mode: Some(BuildingMode::Liquid),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumOre,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::CleanWater,
                amount: 1.0,
            },
        ],
        outputs: &[
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::Sewage,
                amount: 1.0,
            },
        ],
        activation_inputs: &[],
        environment: None,
    },
];
