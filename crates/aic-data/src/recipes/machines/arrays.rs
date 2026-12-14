use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{
    EnvironmentKind, EnvironmentRequirement, FormationPhase, RecipeDef, RecipeId, RecipeKind,
};

/// 明/晦/衡阵列直穿转化配方（4阶明/晦 100% 转化，1阶衡 40% + 60% 返料，2阶衡 80% + 20% 返料）。
pub const RECIPES: &[RecipeDef] = &[
    RecipeDef {
        id: RecipeId::FormLuminariteT4,
        name: "明状息壤（4阶阵列·明）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Light,
        },
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::ArrayLightT4],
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
            emitter: BuildingId::ForgeOfLuminanceBipolar,
            units: 4,
        }),
    },
    RecipeDef {
        id: RecipeId::FormTurbidariteT4,
        name: "晦状息壤（4阶阵列·晦）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Dark,
        },
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::ArrayDarkT4],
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
            emitter: BuildingId::ForgeOfLuminanceBipolar,
            units: 4,
        }),
    },
    RecipeDef {
        id: RecipeId::FormEquiraniteT1,
        name: "衡息壤（1阶阵列·衡 40%）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Equilibrium,
        },
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::ArrayEquilibriumT1],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        outputs: &[
            ItemAmount {
                item: ItemId::Equiranite,
                amount: 0.4,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 0.6,
            },
        ],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::DualProjection,
            emitter: BuildingId::ForgeOfLuminanceBipolar,
            units: 2,
        }),
    },
    RecipeDef {
        id: RecipeId::FormEquiraniteT2,
        name: "衡息壤（2阶阵列·衡 80%）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Equilibrium,
        },
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::ArrayEquilibriumT2],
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
            emitter: BuildingId::ForgeOfLuminanceBipolar,
            units: 4,
        }),
    },
    RecipeDef {
        id: RecipeId::FormCupriumLuminT4,
        name: "明状赤铜（4阶阵列·明）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Light,
        },
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::ArrayLightT4],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CupriumLumin,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::LightProjection,
            emitter: BuildingId::ForgeOfLuminanceBipolar,
            units: 4,
        }),
    },
    RecipeDef {
        id: RecipeId::FormCupriumTurbidT4,
        name: "晦状赤铜（4阶阵列·晦）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Dark,
        },
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::ArrayDarkT4],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[ItemAmount {
            item: ItemId::CupriumTurbid,
            amount: 1.0,
        }],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::DarkProjection,
            emitter: BuildingId::ForgeOfLuminanceBipolar,
            units: 4,
        }),
    },
    RecipeDef {
        id: RecipeId::FormEqupriumT1,
        name: "衡铜（1阶阵列·衡 40%）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Equilibrium,
        },
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::ArrayEquilibriumT1],
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs: &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        outputs: &[
            ItemAmount {
                item: ItemId::Equprium,
                amount: 0.4,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.6,
            },
        ],
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: EnvironmentKind::DualProjection,
            emitter: BuildingId::ForgeOfLuminanceBipolar,
            units: 2,
        }),
    },
    RecipeDef {
        id: RecipeId::FormEqupriumT2,
        name: "衡铜（2阶阵列·衡 80%）",
        kind: RecipeKind::Formation {
            phase: FormationPhase::Equilibrium,
        },
        introduced_in: GameVersion::V1_7,
        buildings: &[BuildingId::ArrayEquilibriumT2],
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
            emitter: BuildingId::ForgeOfLuminanceBipolar,
            units: 4,
        }),
    },
];
