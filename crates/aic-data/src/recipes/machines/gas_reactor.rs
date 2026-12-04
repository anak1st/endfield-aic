use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{EnvironmentKind, EnvironmentRequirement, RecipeDef, RecipeId, RecipeKind};

/// 气体反应炉配方（共 2 条，按版本 v1.4 → v1.7 顺序排列）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::ReactGasScorchedCuprium,
        name: "气态灼铜（酸气）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_4,
        buildings: &[BuildingId::GasReactor],
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::GasRedCuprium,
                amount: 2.0,
            },
            ItemAmount {
                item: ItemId::Xiragen,
                amount: 1.0,
            },
        ],
        outputs: &[ItemAmount {
            item: ItemId::GasScorchedCuprium,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::AcidGas,
            emitter: BuildingId::GasDispersingUnit,
            units: 1,
        }),
    },
    // 实机为 50% 概率产出清型辉铜气 x2、50% 概率产出浊型辉铜气 x2，静态规划按期望值 1:1 建模。
    RecipeDef {
        id: RecipeId::ReactBrightCupriumGas,
        name: "辉铜气（50% 清/浊期望）",
        kind: RecipeKind::Crafting,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::GasReactor],
        building_mode: Some(BuildingMode::Gas),
        duration_secs: 2.0,
        inputs: &[
            ItemAmount {
                item: ItemId::GasEquprium,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::GasEquiranite,
                amount: 1.0,
            },
        ],
        outputs: &[
            ItemAmount {
                item: ItemId::ClearBrightCupriumGas,
                amount: 1.0,
            },
            ItemAmount {
                item: ItemId::TurbidBrightCupriumGas,
                amount: 1.0,
            },
        ],
        activation_inputs: &[],
        environment: None,
    },
];
