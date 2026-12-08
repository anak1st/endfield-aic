use crate::buildings::presets::{LAYER_GROUND, MODES_NORMAL, belt_in};
use crate::buildings::{
    BuildingCategory, BuildingDef, BuildingId, BuildingRange, BuildingRole, LocalRect, PortDef,
    PowerProfile, RangeEffect, RangeMatch,
};
use crate::common::{Direction, GameVersion};

/// 热能池（2×2）北侧双带输入口。
const PORTS_2X2_THERMAL_BANK: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
];

/// 供电桩 12×12 供电覆盖范围（相对 2×2 左上角偏移 `-5..+7`）。
const RANGES_RELAY_TOWER: &[BuildingRange] = &[BuildingRange {
    rect: LocalRect {
        x: -5,
        y: -5,
        width: 12,
        height: 12,
    },
    match_rule: RangeMatch::Intersects,
    effect: RangeEffect::PowerGrid,
}];

/// 官方分类：电力供应
pub const POWER_BUILDINGS: &[BuildingDef] = &[
    BuildingDef {
        id: BuildingId::RelayTower,
        name: "供电桩",
        category: BuildingCategory::Power,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 2,
        height: 2,
        power: PowerProfile::Passive,
        layer: LAYER_GROUND,
        role: BuildingRole::Infrastructure,
        ports: &[],
        ranges: RANGES_RELAY_TOWER,
    },
    BuildingDef {
        id: BuildingId::ThermalBank,
        name: "热能池",
        category: BuildingCategory::Power,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 2,
        height: 2,
        power: PowerProfile::Generator,
        layer: LAYER_GROUND,
        role: BuildingRole::ThermalGenerator { slot_cap: 50 },
        ports: PORTS_2X2_THERMAL_BANK,
        ranges: &[],
    },
];
