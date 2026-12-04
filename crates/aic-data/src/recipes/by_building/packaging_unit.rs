use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeDef, RecipeId, RecipeKind};

/// 封装机配方（按先四号谷地、后武陵及版本 v1.0 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::PackageLcWulingBattery,
        name: "低容武陵电池",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: &[BuildingId::PackagingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::DenseOriginiumPowder,
                amount: 15.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::LcWulingBattery,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PackageScWulingBattery,
        name: "中容武陵电池",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: &[BuildingId::PackagingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Xircon,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::DenseOriginiumPowder,
                amount: 20.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::ScWulingBattery,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PackageHcWulingBattery,
        name: "高容武陵电池",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::PackagingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Equiranite,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::DenseOriginiumPowder,
                amount: 20.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::HcWulingBattery,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PackageCupkgLuminariteComponent,
        name: "铜封明壤元件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::PackagingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::LuminCupriumPart,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::Luminarite,
                amount: 5.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::CupkgLuminariteComponent,
            amount: 5.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
    RecipeDef {
        id: RecipeId::PackageCupkgHeavyIc,
        name: "铜封重装组件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::PackagingUnit],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::TurbidCupriumPart,
                amount: 15.0,
            },
            ItemAmount {
                item: ItemId::HeavyXiranite,
                amount: 2.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::CupkgHeavyIc,
            amount: 5.0,
        }],
        activation_inputs: &[],
        environment: None,
    },
];
