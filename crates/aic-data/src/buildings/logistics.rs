use crate::buildings::PlacementScope;
use crate::buildings::presets::{MODES_NORMAL, belt_in, belt_out, pipe_in, pipe_out};
use crate::buildings::{
    AdmissionSpec, BuildingCategory, BuildingDef, BuildingId, BuildingRole, ConduitFlow,
    HeightRange, LogisticsKind, PortDef, PortKind, PowerProfile,
};
use crate::common::{Direction, GameVersion};

/// 暗管端点的独立内部缓存上限（出入口各自维护单槽单品种缓存）。
const CONDUIT_BUFFER_CAPACITY: u32 = 500;
/// 物品准入口的限速与定量通行静态规则（6~30/min 步进 6，支持定量上限）。
const ADMISSION_BELT: AdmissionSpec = AdmissionSpec {
    min_rate_per_min: 6,
    max_rate_per_min: 30,
    rate_step_per_min: 6,
    supports_limit: true,
};
/// 管道准入口的限速与定量通行静态规则（6~60/min 步进 6，不支持定量上限）。
const ADMISSION_PIPE: AdmissionSpec = AdmissionSpec {
    min_rate_per_min: 6,
    max_rate_per_min: 60,
    rate_step_per_min: 6,
    supports_limit: false,
};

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

/// 暗管入口（3×3）：西中 `(0, 1) W` 单管入。
const PORTS_3X3_CONDUIT_IN: &[PortDef] = &[pipe_in(0, 1, Direction::West)];
/// 暗管出口（3×3）：东中 `(2, 1) E` 单管出。
const PORTS_3X3_CONDUIT_OUT: &[PortDef] = &[pipe_out(2, 1, Direction::East)];
/// 多口暗管入口（3×5）：西侧 `(0, 1),(0, 3) W` 双管入。
const PORTS_3X5_CONDUIT_IN: &[PortDef] = &[
    pipe_in(0, 1, Direction::West),
    pipe_in(0, 3, Direction::West),
];
/// 多口暗管出口（3×5）：东侧 `(2, 1),(2, 3) E` 双管出。
const PORTS_3X5_CONDUIT_OUT: &[PortDef] = &[
    pipe_out(2, 1, Direction::East),
    pipe_out(2, 3, Direction::East),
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
            admission: None,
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
            admission: None,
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
            admission: None,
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
            admission: None,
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
            admission: Some(ADMISSION_BELT),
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
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::SUSPENDED,
        role: BuildingRole::Logistics {
            channel: PortKind::Pipe,
            kind: LogisticsKind::Path,
            admission: None,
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
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Logistics {
            channel: PortKind::Pipe,
            kind: LogisticsKind::Splitter,
            admission: None,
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
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Logistics {
            channel: PortKind::Pipe,
            kind: LogisticsKind::Converger,
            admission: None,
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
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Logistics {
            channel: PortKind::Pipe,
            kind: LogisticsKind::Connector,
            admission: None,
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_PIPE_CONNECTOR,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ConduitInlet,
        name: "暗管入口",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_1,
        modes: MODES_NORMAL,
        width: 3,
        height: 3,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Conduit {
            flow: ConduitFlow::Inlet,
            capacity: CONDUIT_BUFFER_CAPACITY,
        },
        placement: PlacementScope::Both,
        ports: PORTS_3X3_CONDUIT_IN,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ConduitOutlet,
        name: "暗管出口",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_1,
        modes: MODES_NORMAL,
        width: 3,
        height: 3,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Conduit {
            flow: ConduitFlow::Outlet,
            capacity: CONDUIT_BUFFER_CAPACITY,
        },
        placement: PlacementScope::Both,
        ports: PORTS_3X3_CONDUIT_OUT,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ConduitInletManifold,
        name: "多口暗管入口",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_1,
        modes: MODES_NORMAL,
        width: 3,
        height: 5,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Conduit {
            flow: ConduitFlow::Inlet,
            capacity: CONDUIT_BUFFER_CAPACITY,
        },
        placement: PlacementScope::Both,
        ports: PORTS_3X5_CONDUIT_IN,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ConduitOutletManifold,
        name: "多口暗管出口",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_1,
        modes: MODES_NORMAL,
        width: 3,
        height: 5,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Conduit {
            flow: ConduitFlow::Outlet,
            capacity: CONDUIT_BUFFER_CAPACITY,
        },
        placement: PlacementScope::Both,
        ports: PORTS_3X5_CONDUIT_OUT,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::PipeAdmission,
        name: "管道准入口",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_4,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::SUSPENDED,
        role: BuildingRole::Logistics {
            channel: PortKind::Pipe,
            kind: LogisticsKind::Admission,
            admission: Some(ADMISSION_PIPE),
        },
        placement: PlacementScope::Base,
        ports: PORTS_1X1_PIPE,
        ranges: &[],
    },
];
