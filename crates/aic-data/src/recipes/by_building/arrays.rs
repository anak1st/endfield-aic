use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{EnvironmentKind, EnvironmentRequirement, RecipeDef, RecipeId, RecipeKind};

/// 明/晦/衡阵列原地转化配方
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::FormLuminariteT4,
        name: "明状息壤（4阶阵列·明）",
        kind: RecipeKind::Formation,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::LArrayT4],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::Luminarite,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::LightProjection,
            emitter: BuildingId::BipolarForgeOfLuminance,
            units: 4,
        }),
    },
    RecipeDef {
        id: RecipeId::FormTurbidariteT4,
        name: "晦状息壤（4阶阵列·晦）",
        kind: RecipeKind::Formation,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::TArrayT4],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::Turbidarite,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::DarkProjection,
            emitter: BuildingId::BipolarForgeOfLuminance,
            units: 4,
        }),
    },
    RecipeDef {
        id: RecipeId::FormEquiraniteT2,
        name: "衡息壤（2阶阵列·衡 80%）",
        kind: RecipeKind::Formation,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::EArrayT2],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[
            ItemAmount {
                item: ItemId::Equiranite,
                amount: 0.8,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 0.2,
            },
        ],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::DualProjection,
            emitter: BuildingId::BipolarForgeOfLuminance,
            units: 4,
        }),
    },
    RecipeDef {
        id: RecipeId::FormLuminCuprium,
        name: "明状赤铜（阵列·明）",
        kind: RecipeKind::Formation,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::LArrayT4],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            ItemAmount {
                item: ItemId::LuminCuprium,
                amount: 0.6,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.4,
            },
        ],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::LightProjection,
            emitter: BuildingId::BipolarForgeOfLuminance,
            units: 3,
        }),
    },
    RecipeDef {
        id: RecipeId::FormTurbidCuprium,
        name: "晦状赤铜（阵列·晦）",
        kind: RecipeKind::Formation,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::TArrayT4],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            ItemAmount {
                item: ItemId::TurbidCuprium,
                amount: 0.6,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.4,
            },
        ],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::DarkProjection,
            emitter: BuildingId::BipolarForgeOfLuminance,
            units: 3,
        }),
    },
    RecipeDef {
        id: RecipeId::FormEqupriumT2,
        name: "衡铜（2阶阵列·衡 80%）",
        kind: RecipeKind::Formation,
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::EArrayT2],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            ItemAmount {
                item: ItemId::Equprium,
                amount: 0.8,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.2,
            },
        ],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::DualProjection,
            emitter: BuildingId::BipolarForgeOfLuminance,
            units: 4,
        }),
    },
];
