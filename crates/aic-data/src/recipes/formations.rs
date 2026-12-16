//! 阵列原地转化静态规则表。
//!
//! 声明各相位的结算周期、叠层转化百分比与原始到产物的物品映射。

use crate::items::ItemId;
use crate::recipes::{FormationPhase, FormationPhaseRule};

/// 4 阶明/晦阵列 1~4 层转化百分比。
const RATIOS_LIGHT_DARK: &[u8] = &[20, 40, 60, 100];
/// 平衡阵列 1~2 层转化百分比。
const RATIOS_EQUILIBRIUM: &[u8] = &[40, 80];

/// 全量阵列相位原地转化规则表。
pub const FORMATION_RULES: &[FormationPhaseRule] = &[
    FormationPhaseRule {
        phase: FormationPhase::Light,
        period_secs: 10,
        projection_units_per_layer: 1,
        layer_ratios_pct: RATIOS_LIGHT_DARK,
        conversions: &[
            (ItemId::Xiranite, ItemId::Luminarite),
            (ItemId::Cuprium, ItemId::CupriumLumin),
        ],
    },
    FormationPhaseRule {
        phase: FormationPhase::Dark,
        period_secs: 10,
        projection_units_per_layer: 1,
        layer_ratios_pct: RATIOS_LIGHT_DARK,
        conversions: &[
            (ItemId::Xiranite, ItemId::Turbidarite),
            (ItemId::Cuprium, ItemId::CupriumTurbid),
        ],
    },
    FormationPhaseRule {
        phase: FormationPhase::Equilibrium,
        period_secs: 10,
        projection_units_per_layer: 2,
        layer_ratios_pct: RATIOS_EQUILIBRIUM,
        conversions: &[
            (ItemId::Xiranite, ItemId::Equiranite),
            (ItemId::Cuprium, ItemId::Equprium),
        ],
    },
];

/// 按相位查找对应的阵列转化规则。
pub const fn formation_rule(phase: FormationPhase) -> &'static FormationPhaseRule {
    match phase {
        FormationPhase::Light => &FORMATION_RULES[0],
        FormationPhase::Dark => &FORMATION_RULES[1],
        FormationPhase::Equilibrium => &FORMATION_RULES[2],
    }
}
