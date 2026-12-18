use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 封装机配方（共 15 条，按先四号谷地、后武陵及版本 v1.0 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::PackageLcValleyBattery,
        name: "低容谷地电池",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::AmethystPart,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::OriginiumPowder,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BatteryValleyLc,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageScValleyBattery,
        name: "中容谷地电池",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::FerriumPart,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::OriginiumPowder,
                amount: 15.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BatteryValleySc,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageHcValleyBattery,
        name: "高容谷地电池",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::SteelPart,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::OriginiumPowderDense,
                amount: 15.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BatteryValleyHc,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageIndustrialExplosive,
        name: "工业爆炸物",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::AmethystPart,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::AketinePowder,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::IndustrialExplosive,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageLcWulingBattery,
        name: "低容武陵电池",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::OriginiumPowderDense,
                amount: 15.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BatteryWulingLc,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageJincaoDrink,
        name: "锦草软饮",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::FerriumPart,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::FerriumBottleJincao,
                amount: 5.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::JincaoDrink,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageYazhenSyringe,
        name: "芽针针剂",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::FerriumPart,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::FerriumBottleYazhen,
                amount: 5.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::YazhenSyringe,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageScWulingBattery,
        name: "中容武陵电池",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Xircon,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::OriginiumPowderDense,
                amount: 20.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BatteryWulingSc,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageJincaoTea,
        name: "优质锦草软饮",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumPart,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::CupriumBottleJincao,
                amount: 5.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::JincaoTea,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageYazhenSyringeA,
        name: "优质芽针针剂",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumPart,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::CupriumBottleYazhen,
                amount: 5.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::YazhenSyringeA,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageFilterCore,
        name: "分离芯",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumJar,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 1.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::FilterCore,
                amount: 2.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageHcWulingBattery,
        name: "高容武陵电池",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Equiranite,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::OriginiumPowderDense,
                amount: 20.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::BatteryWulingHc,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageCupkgLuminariteComponent,
        name: "铜封明壤元件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumLuminPart,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::Luminarite,
                amount: 5.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupkgLuminariteComponent,
                amount: 5.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageCupkgHeavyIc,
        name: "铜封重装组件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumTurbidPart,
                amount: 15.0,
            },
            ItemAmount {
                item: ItemId::XiraniteHeavy,
                amount: 2.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupkgHeavyIc,
                amount: 5.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::PackageBrightCupriumCube,
        name: "辉铜能量块",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: RecipeBuildings::new(BuildingId::PackagingUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumBrightPart,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::OriginiumPowderDense,
                amount: 5.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumBrightCube,
                amount: 5.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
