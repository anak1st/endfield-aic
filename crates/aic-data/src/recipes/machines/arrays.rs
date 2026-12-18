use crate::buildings::{BuildingId, BuildingMode};
use crate::common::{GameVersion, ItemAmount};
use crate::items::ItemId;
use crate::recipes::{
    FormationKind, FormationRequirement, FormationRule, RecipeBuildings, RecipeDef, RecipeId,
    RecipeKind, RecipeOutcome, RecipeOutput, formation_rule,
};

/// 根据 `FORMATION_RULES` 的周期、各阶转化百分比与阵列单位生成单条阵列配方。
macro_rules! formation_recipe {
    ($id:ident, $name:literal, $kind:ident, $tier:expr, $building:ident, $input:ident => $output:ident) => {{
        const RULE: &FormationRule = formation_rule(FormationKind::$kind);
        const PCT: u32 = RULE.ratio_pct_for_layers($tier) as u32;
        const INPUTS: &[ItemAmount] = &[ItemAmount {
            item: ItemId::$input,
            amount: 1.0,
        }];
        const OUT_CONVERTED: &[RecipeOutput] = &[RecipeOutput {
            item: ItemId::$output,
            amount: 1.0,
            primary: true,
        }];
        const OUT_RETURN: &[RecipeOutput] = &[RecipeOutput {
            item: ItemId::$input,
            amount: 1.0,
            primary: false,
        }];
        const OUTCOMES_FULL: &[RecipeOutcome] = &[RecipeOutcome {
            weight: PCT,
            outputs: OUT_CONVERTED,
        }];
        const OUTCOMES_SPLIT: &[RecipeOutcome] = &[
            RecipeOutcome {
                weight: PCT,
                outputs: OUT_CONVERTED,
            },
            RecipeOutcome {
                weight: 100 - PCT,
                outputs: OUT_RETURN,
            },
        ];
        RecipeDef {
            id: RecipeId::$id,
            name: $name,
            kind: RecipeKind::Formation {
                kind: FormationKind::$kind,
            },
            introduced_in: GameVersion::V1_7,
            buildings: RecipeBuildings::new(BuildingId::$building, &[]),
            building_mode: Some(BuildingMode::Normal),
            duration_secs: RULE.period_secs as f64,
            inputs: INPUTS,
            outputs: if PCT >= 100 {
                OUTCOMES_FULL
            } else {
                OUTCOMES_SPLIT
            },
            activation_inputs: &[],
            environment: None,
            formation: Some(FormationRequirement {
                kind: FormationKind::$kind,
                units: ($tier as u8) * RULE.formation_units_per_layer,
            }),
        }
    }};
}

/// 明/晦/衡阵列直穿转化配方。
///
/// 周期、各阶产出与返料权重、投影单位均由 `FORMATION_RULES` 编译期推导，
/// 本表只声明配方身份、阵列阶数、执行建筑与转化前后物品。
pub const RECIPES: &[RecipeDef] = &[
    formation_recipe!(FormLuminariteT1, "明状息壤（1阶阵列·明）", Light, 1, ArrayLightT1, Xiranite => Luminarite),
    formation_recipe!(FormLuminariteT2, "明状息壤（2阶阵列·明）", Light, 2, ArrayLightT2, Xiranite => Luminarite),
    formation_recipe!(FormLuminariteT3, "明状息壤（3阶阵列·明）", Light, 3, ArrayLightT3, Xiranite => Luminarite),
    formation_recipe!(FormLuminariteT4, "明状息壤（4阶阵列·明）", Light, 4, ArrayLightT4, Xiranite => Luminarite),
    formation_recipe!(FormTurbidariteT1, "晦状息壤（1阶阵列·晦）", Dark, 1, ArrayDarkT1, Xiranite => Turbidarite),
    formation_recipe!(FormTurbidariteT2, "晦状息壤（2阶阵列·晦）", Dark, 2, ArrayDarkT2, Xiranite => Turbidarite),
    formation_recipe!(FormTurbidariteT3, "晦状息壤（3阶阵列·晦）", Dark, 3, ArrayDarkT3, Xiranite => Turbidarite),
    formation_recipe!(FormTurbidariteT4, "晦状息壤（4阶阵列·晦）", Dark, 4, ArrayDarkT4, Xiranite => Turbidarite),
    formation_recipe!(FormEquiraniteT1, "衡息壤（1阶阵列·衡）", Equilibrium, 1, ArrayEquilibriumT1, Xiranite => Equiranite),
    formation_recipe!(FormEquiraniteT2, "衡息壤（2阶阵列·衡）", Equilibrium, 2, ArrayEquilibriumT2, Xiranite => Equiranite),
    formation_recipe!(FormCupriumLuminT1, "明状赤铜（1阶阵列·明）", Light, 1, ArrayLightT1, Cuprium => CupriumLumin),
    formation_recipe!(FormCupriumLuminT2, "明状赤铜（2阶阵列·明）", Light, 2, ArrayLightT2, Cuprium => CupriumLumin),
    formation_recipe!(FormCupriumLuminT3, "明状赤铜（3阶阵列·明）", Light, 3, ArrayLightT3, Cuprium => CupriumLumin),
    formation_recipe!(FormCupriumLuminT4, "明状赤铜（4阶阵列·明）", Light, 4, ArrayLightT4, Cuprium => CupriumLumin),
    formation_recipe!(FormCupriumTurbidT1, "晦状赤铜（1阶阵列·晦）", Dark, 1, ArrayDarkT1, Cuprium => CupriumTurbid),
    formation_recipe!(FormCupriumTurbidT2, "晦状赤铜（2阶阵列·晦）", Dark, 2, ArrayDarkT2, Cuprium => CupriumTurbid),
    formation_recipe!(FormCupriumTurbidT3, "晦状赤铜（3阶阵列·晦）", Dark, 3, ArrayDarkT3, Cuprium => CupriumTurbid),
    formation_recipe!(FormCupriumTurbidT4, "晦状赤铜（4阶阵列·晦）", Dark, 4, ArrayDarkT4, Cuprium => CupriumTurbid),
    formation_recipe!(FormEqupriumT1, "衡铜（1阶阵列·衡）", Equilibrium, 1, ArrayEquilibriumT1, Cuprium => Equprium),
    formation_recipe!(FormEqupriumT2, "衡铜（2阶阵列·衡）", Equilibrium, 2, ArrayEquilibriumT2, Cuprium => Equprium),
];
