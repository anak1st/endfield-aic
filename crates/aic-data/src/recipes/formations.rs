//! 阵列原地转化静态规则表。
//!
//! 声明各阵列类型的结算周期、各阶转化百分比与原始到产物的物品映射。

use crate::items::ItemId;
use crate::recipes::{FormationKind, FormationRule};

/// 规划采用的最优阵列摆法：一片 `5×5` 区域内五条直线满带，每条穿过五格。
pub const FORMATION_ZONE_SIDE: u8 = 5;
/// 一片阵列区可容纳的直线满带条数。
pub const FORMATION_BELTS_PER_ZONE: u8 = FORMATION_ZONE_SIDE;
/// 每条完整直穿带占用的格数。
pub const FORMATION_CELLS_PER_BELT: u8 = FORMATION_ZONE_SIDE;
/// 一片阵列区的直穿总格数（五条带各占五格）。
pub const FORMATION_CELLS_PER_ZONE: u16 =
    FORMATION_BELTS_PER_ZONE as u16 * FORMATION_CELLS_PER_BELT as u16;

/// 规划器在有限基地尺寸下折算来源设备台数时，单条斜向串链计入的最大 5×5 阵列区数。
///
/// 该数值仅用于规划估算；实际基地摆放只受场地边界、建筑碰撞与 5×5 阵列区重合规则约束。
pub const FORMATION_PLAN_MAX_CHAIN_ZONES: u32 = 3;
/// 规划器估算斜向相邻 5×5 阵列区复用时，每对相邻区最多计入的分影明晦炉台数。
pub const FORMATION_PLAN_MAX_BIPOLAR_PER_PAIR: u32 = 2;

/// 4 阶明/晦阵列 1~4 层转化百分比。
const RATIOS_LIGHT_DARK: &[u8] = &[20, 40, 60, 100];
/// 平衡阵列 1~2 层转化百分比。
const RATIOS_EQUILIBRIUM: &[u8] = &[40, 80];

/// 明阵原地转化规则。
const FORMATION_RULE_LIGHT: FormationRule = FormationRule {
    kind: FormationKind::Light,
    period_secs: 10,
    formation_units_per_layer: 1,
    layer_ratios_pct: RATIOS_LIGHT_DARK,
    conversions: &[
        (ItemId::Xiranite, ItemId::Luminarite),
        (ItemId::Cuprium, ItemId::CupriumLumin),
    ],
};

/// 晦阵原地转化规则。
const FORMATION_RULE_DARK: FormationRule = FormationRule {
    kind: FormationKind::Dark,
    period_secs: 10,
    formation_units_per_layer: 1,
    layer_ratios_pct: RATIOS_LIGHT_DARK,
    conversions: &[
        (ItemId::Xiranite, ItemId::Turbidarite),
        (ItemId::Cuprium, ItemId::CupriumTurbid),
    ],
};

/// 衡阵原地转化规则。
const FORMATION_RULE_EQUILIBRIUM: FormationRule = FormationRule {
    kind: FormationKind::Equilibrium,
    period_secs: 10,
    formation_units_per_layer: 2,
    layer_ratios_pct: RATIOS_EQUILIBRIUM,
    conversions: &[
        (ItemId::Xiranite, ItemId::Equiranite),
        (ItemId::Cuprium, ItemId::Equprium),
    ],
};

/// 全量阵列原地转化规则表。
pub const FORMATION_RULES: &[FormationRule] = &[
    FORMATION_RULE_LIGHT,
    FORMATION_RULE_DARK,
    FORMATION_RULE_EQUILIBRIUM,
];

/// 按阵列类型查找对应的阵列转化规则。
pub const fn formation_rule(kind: FormationKind) -> &'static FormationRule {
    match kind {
        FormationKind::Light => &FORMATION_RULE_LIGHT,
        FormationKind::Dark => &FORMATION_RULE_DARK,
        FormationKind::Equilibrium => &FORMATION_RULE_EQUILIBRIUM,
    }
}
