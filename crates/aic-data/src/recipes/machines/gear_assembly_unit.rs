use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{RecipeBuildings, RecipeDef, RecipeId, RecipeKind};
use crate::recipes::{RecipeOutcome, RecipeOutput};

/// 装备原件机配方（共 7 条，按先四号谷地、后武陵及版本 v1.0 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::AssembleAmethystComponent,
        name: "紫晶装备原件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::GearAssemblyUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Origocrust,
                amount: 5.0,
            },
            ItemAmount {
                item: ItemId::AmethystFiber,
                amount: 5.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::AmethystComponent,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::AssembleFerriumComponent,
        name: "蓝铁装备原件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::GearAssemblyUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::Origocrust,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::Ferrium,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::FerriumComponent,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::AssembleCrystonComponent,
        name: "高晶装备原件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::GearAssemblyUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::OrigocrustPacked,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::CrystonFiber,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CrystonComponent,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::AssembleXiraniteComponent,
        name: "息壤装备原件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_0,
        buildings: RecipeBuildings::new(BuildingId::GearAssemblyUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::OrigocrustPacked,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::XiraniteComponent,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::AssembleCupriumComponent,
        name: "赤铜装备原件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_1,
        buildings: RecipeBuildings::new(BuildingId::GearAssemblyUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumPart,
                amount: 10.0,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 10.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumComponent,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::AssembleRedCupriumComponent,
        name: "赫铜装备原件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_2,
        buildings: RecipeBuildings::new(BuildingId::GearAssemblyUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumRedPart,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::XiraniteHeavy,
                amount: 2.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumRedComponent,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
    RecipeDef {
        id: RecipeId::AssembleScorchedCupriumComponent,
        name: "灼铜装备原件",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: RecipeBuildings::new(BuildingId::GearAssemblyUnit, &[]),
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[
            ItemAmount {
                item: ItemId::CupriumScorchedPart,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::XiraniteHeavy,
                amount: 2.0,
            },
        ],
        outputs: &[RecipeOutcome {
            weight: 1,
            outputs: &[RecipeOutput {
                item: ItemId::CupriumScorchedComponent,
                amount: 1.0,
                primary: true,
            }],
        }],
        activation_inputs: &[],
        environment: None,
        formation: None,
    },
];
