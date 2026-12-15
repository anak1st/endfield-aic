use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{
    EnvironmentKind, EnvironmentRequirement, FormationPhase, RecipeDef, RecipeId, RecipeKind,
};

/// 构造单个阵列直穿转化配方（根据相位自动匹配所需投影环境域）。
const fn formation_recipe(
    id: RecipeId,
    name: &'static str,
    phase: FormationPhase,
    buildings: &'static [BuildingId],
    env_units: u8,
    inputs: &'static [ItemAmount],
    outputs: &'static [ItemAmount],
) -> RecipeDef {
    let env_kind = match phase {
        FormationPhase::Light => EnvironmentKind::LightProjection,
        FormationPhase::Dark => EnvironmentKind::DarkProjection,
        FormationPhase::Equilibrium => EnvironmentKind::DualProjection,
    };
    RecipeDef {
        id,
        name,
        kind: RecipeKind::Formation { phase },
        introduced_in: GameVersion::V1_7,
        buildings,
        building_mode: Some(BuildingMode::Normal),
        duration_secs: 10.0,
        inputs,
        outputs,
        activation_inputs: &[],
        environment: Some(EnvironmentRequirement {
            kind: env_kind,
            emitter: BuildingId::ForgeOfLuminanceBipolar,
            units: env_units,
        }),
    }
}

/// 明/晦/衡阵列直穿转化配方：
/// - 明/晦阵列 1~4 阶分别为 20% / 40% / 60% / 100% 转化（1~3 阶伴随 80% / 60% / 40% 未转化返料）；
/// - 衡阵列 1~2 阶分别为 40% / 80% 转化（伴随 60% / 20% 未转化返料）。
pub const RECIPES: &[RecipeDef] = &[
    // ==================== 明状息壤（1~4阶阵列·明） ====================
    formation_recipe(
        RecipeId::FormLuminariteT1,
        "明状息壤（1阶阵列·明 20%）",
        FormationPhase::Light,
        &[BuildingId::ArrayLightT1],
        1,
        &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::Luminarite,
                amount: 0.2,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 0.8,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormLuminariteT2,
        "明状息壤（2阶阵列·明 40%）",
        FormationPhase::Light,
        &[BuildingId::ArrayLightT2],
        2,
        &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::Luminarite,
                amount: 0.4,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 0.6,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormLuminariteT3,
        "明状息壤（3阶阵列·明 60%）",
        FormationPhase::Light,
        &[BuildingId::ArrayLightT3],
        3,
        &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::Luminarite,
                amount: 0.6,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 0.4,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormLuminariteT4,
        "明状息壤（4阶阵列·明 100%）",
        FormationPhase::Light,
        &[BuildingId::ArrayLightT4],
        4,
        &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        &[ItemAmount {
            item: ItemId::Luminarite,
            amount: 1.0,
        }],
    ),
    // ==================== 晦状息壤（1~4阶阵列·晦） ====================
    formation_recipe(
        RecipeId::FormTurbidariteT1,
        "晦状息壤（1阶阵列·晦 20%）",
        FormationPhase::Dark,
        &[BuildingId::ArrayDarkT1],
        1,
        &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::Turbidarite,
                amount: 0.2,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 0.8,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormTurbidariteT2,
        "晦状息壤（2阶阵列·晦 40%）",
        FormationPhase::Dark,
        &[BuildingId::ArrayDarkT2],
        2,
        &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::Turbidarite,
                amount: 0.4,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 0.6,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormTurbidariteT3,
        "晦状息壤（3阶阵列·晦 60%）",
        FormationPhase::Dark,
        &[BuildingId::ArrayDarkT3],
        3,
        &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::Turbidarite,
                amount: 0.6,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 0.4,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormTurbidariteT4,
        "晦状息壤（4阶阵列·晦 100%）",
        FormationPhase::Dark,
        &[BuildingId::ArrayDarkT4],
        4,
        &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        &[ItemAmount {
            item: ItemId::Turbidarite,
            amount: 1.0,
        }],
    ),
    // ==================== 衡息壤（1~2阶阵列·衡） ====================
    formation_recipe(
        RecipeId::FormEquiraniteT1,
        "衡息壤（1阶阵列·衡 40%）",
        FormationPhase::Equilibrium,
        &[BuildingId::ArrayEquilibriumT1],
        2,
        &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::Equiranite,
                amount: 0.4,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 0.6,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormEquiraniteT2,
        "衡息壤（2阶阵列·衡 80%）",
        FormationPhase::Equilibrium,
        &[BuildingId::ArrayEquilibriumT2],
        4,
        &[ItemAmount {
            item: ItemId::Xiranite,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::Equiranite,
                amount: 0.8,
            },
            ItemAmount {
                item: ItemId::Xiranite,
                amount: 0.2,
            },
        ],
    ),
    // ==================== 明状赤铜（1~4阶阵列·明） ====================
    formation_recipe(
        RecipeId::FormCupriumLuminT1,
        "明状赤铜（1阶阵列·明 20%）",
        FormationPhase::Light,
        &[BuildingId::ArrayLightT1],
        1,
        &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::CupriumLumin,
                amount: 0.2,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.8,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormCupriumLuminT2,
        "明状赤铜（2阶阵列·明 40%）",
        FormationPhase::Light,
        &[BuildingId::ArrayLightT2],
        2,
        &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::CupriumLumin,
                amount: 0.4,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.6,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormCupriumLuminT3,
        "明状赤铜（3阶阵列·明 60%）",
        FormationPhase::Light,
        &[BuildingId::ArrayLightT3],
        3,
        &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::CupriumLumin,
                amount: 0.6,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.4,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormCupriumLuminT4,
        "明状赤铜（4阶阵列·明 100%）",
        FormationPhase::Light,
        &[BuildingId::ArrayLightT4],
        4,
        &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        &[ItemAmount {
            item: ItemId::CupriumLumin,
            amount: 1.0,
        }],
    ),
    // ==================== 晦状赤铜（1~4阶阵列·晦） ====================
    formation_recipe(
        RecipeId::FormCupriumTurbidT1,
        "晦状赤铜（1阶阵列·晦 20%）",
        FormationPhase::Dark,
        &[BuildingId::ArrayDarkT1],
        1,
        &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::CupriumTurbid,
                amount: 0.2,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.8,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormCupriumTurbidT2,
        "晦状赤铜（2阶阵列·晦 40%）",
        FormationPhase::Dark,
        &[BuildingId::ArrayDarkT2],
        2,
        &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::CupriumTurbid,
                amount: 0.4,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.6,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormCupriumTurbidT3,
        "晦状赤铜（3阶阵列·晦 60%）",
        FormationPhase::Dark,
        &[BuildingId::ArrayDarkT3],
        3,
        &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::CupriumTurbid,
                amount: 0.6,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.4,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormCupriumTurbidT4,
        "晦状赤铜（4阶阵列·晦 100%）",
        FormationPhase::Dark,
        &[BuildingId::ArrayDarkT4],
        4,
        &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        &[ItemAmount {
            item: ItemId::CupriumTurbid,
            amount: 1.0,
        }],
    ),
    // ==================== 衡铜（1~2阶阵列·衡） ====================
    formation_recipe(
        RecipeId::FormEqupriumT1,
        "衡铜（1阶阵列·衡 40%）",
        FormationPhase::Equilibrium,
        &[BuildingId::ArrayEquilibriumT1],
        2,
        &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::Equprium,
                amount: 0.4,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.6,
            },
        ],
    ),
    formation_recipe(
        RecipeId::FormEqupriumT2,
        "衡铜（2阶阵列·衡 80%）",
        FormationPhase::Equilibrium,
        &[BuildingId::ArrayEquilibriumT2],
        4,
        &[ItemAmount {
            item: ItemId::Cuprium,
            amount: 1.0,
        }],
        &[
            ItemAmount {
                item: ItemId::Equprium,
                amount: 0.8,
            },
            ItemAmount {
                item: ItemId::Cuprium,
                amount: 0.2,
            },
        ],
    ),
];
