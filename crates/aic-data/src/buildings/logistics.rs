use crate::buildings::{MODES_LIQUID_GAS, MODES_NORMAL, belt_in, belt_out, pipe_in, pipe_out};
use crate::buildings::{BuildingCategory, BuildingDef, BuildingId, OverflowPolicy, PortDef};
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
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_BELT,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::BeltSplitter,
        name: "分流器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_BELT_SPLITTER,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::BeltConverger,
        name: "汇流器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_BELT_CONVERGER,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::BeltConnector,
        name: "桥接器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_BELT_CONNECTOR,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::BeltAdmission,
        name: "物品准入口",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_BELT,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::Pipe,
        name: "管道",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID_GAS,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_PIPE,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::PipeSplitter,
        name: "管道分流器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID_GAS,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_PIPE_SPLITTER,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::PipeConverger,
        name: "管道汇流器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID_GAS,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_PIPE_CONVERGER,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::PipeConnector,
        name: "管道桥接器",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID_GAS,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_PIPE_CONNECTOR,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::PipeAdmission,
        name: "管道准入口",
        category: BuildingCategory::Logistics,
        introduced_in: GameVersion::V1_4,
        modes: MODES_LIQUID_GAS,
        width: 1,
        height: 1,
        power_usage: 0,
        power_output: 0,
        ports: PORTS_1X1_PIPE,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
];
