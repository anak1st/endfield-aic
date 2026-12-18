use crate::buildings::PlacementScope;
use crate::buildings::presets::{MODES_NORMAL, belt_in};
use crate::buildings::{
    BuildingCategory, BuildingDef, BuildingId, BuildingRange, BuildingRole, HeightRange, LocalRect,
    PortDef, PowerProfile, RangeEffect, RangeMatch,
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

/// 中继器 7×7 供电覆盖范围（相对 3×3 左上角偏移 `-2..+4`）。
const RANGES_RELAY_POLE: &[BuildingRange] = &[BuildingRange {
    rect: LocalRect {
        x: -2,
        y: -2,
        width: 7,
        height: 7,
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
        height_range: HeightRange::FULL,
        role: BuildingRole::Infrastructure,
        placement: PlacementScope::Both,
        ports: &[],
        ranges: RANGES_RELAY_TOWER,
    },
    BuildingDef {
        id: BuildingId::RelayTowerXiranite,
        name: "息壤供电桩",
        category: BuildingCategory::Power,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 2,
        height: 2,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        placement: PlacementScope::Both,
        role: BuildingRole::Infrastructure,
        ports: &[],
        ranges: RANGES_RELAY_TOWER,
    },
    BuildingDef {
        id: BuildingId::RelayPole,
        name: "中继器",
        category: BuildingCategory::Power,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 3,
        height: 3,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        placement: PlacementScope::Both,
        role: BuildingRole::Infrastructure,
        ports: &[],
        ranges: RANGES_RELAY_POLE,
    },
    BuildingDef {
        id: BuildingId::RelayPoleXiranite,
        name: "息壤中继器",
        category: BuildingCategory::Power,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 3,
        height: 3,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        placement: PlacementScope::Both,
        role: BuildingRole::Infrastructure,
        ports: &[],
        ranges: RANGES_RELAY_POLE,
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
        height_range: HeightRange::FULL,
        role: BuildingRole::ThermalGenerator { slot_cap: 50 },
        placement: PlacementScope::Base,
        ports: PORTS_2X2_THERMAL_BANK,
        ranges: &[],
    },
];
