use crate::buildings::{MODES_NORMAL, belt_in};
use crate::buildings::{BuildingCategory, BuildingDef, BuildingId, OverflowPolicy, PortDef};
use crate::common::{Direction, GameVersion};

/// 热能池（2×2）北侧双带输入口。
const PORTS_2X2_THERMAL_BANK: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
];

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
        power_usage: 0,
        power_output: 0,
        ports: &[],
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ThermalBank,
        name: "热能池",
        category: BuildingCategory::Power,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 2,
        height: 2,
        power_usage: 0,
        power_output: 1100,
        ports: PORTS_2X2_THERMAL_BANK,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
];
