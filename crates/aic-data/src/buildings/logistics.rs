use crate::buildings::PlacementScope;
use crate::buildings::presets::{
    MODES_LIQUID_GAS, MODES_NORMAL, belt_in, belt_out, pipe_in, pipe_out,
};
use crate::buildings::{
    BuildingCategory, BuildingDef, BuildingId, BuildingRole, HeightRange, LogisticsKind, PortDef,
    PortKind, PowerProfile,
};
use crate::common::{Direction, GameVersion};

const PORTS_1X1_BELT: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_out(0, 0, Direction::South),
];

const PORTS_1X1_BELT_SPLITTER: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_out(0, 0, Direction::East),
    belt_out(0, 0, Direction::West),
    belt_out(0, 0, Direction::South),
];

const PORTS_1X1_BELT_CONVERGER: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(0, 0, Direction::East),
    belt_in(0, 0, Direction::West),
    belt_out(0, 0, Direction::South),
];

const PORTS_1X1_BELT_CONNECTOR: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(0, 0, Direction::South),
    belt_out(0, 0, Direction::North),
    belt_out(0, 0, Direction::South),
    belt_in(0, 0, Direction::East),
    belt_in(0, 0, Direction::West),
    belt_out(0, 0, Direction::East),
    belt_out(0, 0, Direction::West),
];

const PORTS_1X1_PIPE: &[PortDef] = &[
    pipe_in(0, 0, Direction::North),
    pipe_out(0, 0, Direction::South),
];

const PORTS_1X1_PIPE_SPLITTER: &[PortDef] = &[
    pipe_in(0, 0, Direction::North),
    pipe_out(0, 0, Direction::East),
    pipe_out(0, 0, Direction::West),
    pipe_out(0, 0, Direction::South),
];

const PORTS_1X1_PIPE_CONVERGER: &[PortDef] = &[
    pipe_in(0, 0, Direction::North),
    pipe_in(0, 0, Direction::East),
    pipe_in(0, 0, Direction::West),
    pipe_out(0, 0, Direction::South),
];

const PORTS_1X1_PIPE_CONNECTOR: &[PortDef] = &[
    pipe_in(0, 0, Direction::North),
    pipe_in(0, 0, Direction::South),
    pipe_out(0, 0, Direction::North),
    pipe_out(0, 0, Direction::South),
    pipe_in(0, 0, Direction::East),
    pipe_in(0, 0, Direction::West),
    pipe_out(0, 0, Direction::East),
    pipe_out(0, 0, Direction::West),
];

/// 官方分类：物流设备
pub const LOGISTICS_BUILDINGS: &[BuildingDef] = &[
    BuildingDef {
        id: BuildingId::Belt,
        name: "传送带",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::GROUND,
        role: BuildingRole::Logistics {
            channel: PortKind::Belt,
            kind: LogisticsKind::Path,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_BELT,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::BeltSplitter,
        name: "分流器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::GROUND,
        role: BuildingRole::Logistics {
            channel: PortKind::Belt,
            kind: LogisticsKind::Splitter,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_BELT_SPLITTER,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::BeltConverger,
        name: "汇流器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::GROUND,
        role: BuildingRole::Logistics {
            channel: PortKind::Belt,
            kind: LogisticsKind::Converger,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_BELT_CONVERGER,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::BeltConnector,
        name: "桥接器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::GROUND,
        role: BuildingRole::Logistics {
            channel: PortKind::Belt,
            kind: LogisticsKind::Connector,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_BELT_CONNECTOR,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::BeltAdmission,
        name: "物品准入口",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::GROUND,
        role: BuildingRole::Logistics {
            channel: PortKind::Belt,
            kind: LogisticsKind::Admission,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_BELT,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::Pipe,
        name: "管道",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID_GAS,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::SUSPENDED,
        role: BuildingRole::Logistics {
            channel: PortKind::Pipe,
            kind: LogisticsKind::Path,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_PIPE,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::PipeSplitter,
        name: "管道分流器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID_GAS,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Logistics {
            channel: PortKind::Pipe,
            kind: LogisticsKind::Splitter,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_PIPE_SPLITTER,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::PipeConverger,
        name: "管道汇流器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID_GAS,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Logistics {
            channel: PortKind::Pipe,
            kind: LogisticsKind::Converger,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_PIPE_CONVERGER,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::PipeConnector,
        name: "管道桥接器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID_GAS,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Logistics {
            channel: PortKind::Pipe,
            kind: LogisticsKind::Connector,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_PIPE_CONNECTOR,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::PipeAdmission,
        name: "管道准入口",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_4,
        modes: MODES_LIQUID_GAS,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::SUSPENDED,
        role: BuildingRole::Logistics {
            channel: PortKind::Pipe,
            kind: LogisticsKind::Admission,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_PIPE,
        ranges: &[],
    },
];
