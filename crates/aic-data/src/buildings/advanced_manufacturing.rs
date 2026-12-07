use crate::buildings::{
    MODES_GAS, MODES_LIQUID, MODES_LIQUID_GAS, MODES_NORMAL, MODES_NORMAL_LIQUID,
    MODES_SOLID_GAS, belt_in, belt_out, pipe_activate, pipe_in, pipe_in_mode, pipe_out,
    pipe_out_mode,
};
use crate::buildings::{
    BuildingCategory, BuildingDef, BuildingId, BuildingMode, OverflowPolicy, PortDef,
    PortFlow, PortKind,
};
use crate::common::{Direction, GameVersion};

/// 构造仅在指定运行模式下启用的传送带输入口。
const fn belt_in_mode(x: u8, y: u8, dir: Direction, mode: BuildingMode) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Belt,
        flow: PortFlow::Input,
        mode: Some(mode),
    }
}

/// 构造仅在指定运行模式下启用的传送带输出口。
const fn belt_out_mode(x: u8, y: u8, dir: Direction, mode: BuildingMode) -> PortDef {
    PortDef {
        x,
        y,
        dir,
        kind: PortKind::Belt,
        flow: PortFlow::Output,
        mode: Some(mode),
    }
}

/// 6×4 四号谷地合成设备（装备原件机、灌装机基础、封装机、研磨机）：北 6 带入、南 6 带出。
const PORTS_6X4_BELT_IO: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    belt_in(4, 0, Direction::North),
    belt_in(5, 0, Direction::North),
    belt_out(0, 3, Direction::South),
    belt_out(1, 3, Direction::South),
    belt_out(2, 3, Direction::South),
    belt_out(3, 3, Direction::South),
    belt_out(4, 3, Direction::South),
    belt_out(5, 3, Direction::South),
];

/// 灌装机（6×4）：北 6 带入、南 6 带出；液体模式额外西侧 `(0,1) W` 管入。
const PORTS_6X4_FILLING: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    belt_in(4, 0, Direction::North),
    belt_in(5, 0, Direction::North),
    pipe_in_mode(0, 1, Direction::West, BuildingMode::Liquid),
    belt_out(0, 3, Direction::South),
    belt_out(1, 3, Direction::South),
    belt_out(2, 3, Direction::South),
    belt_out(3, 3, Direction::South),
    belt_out(4, 3, Direction::South),
    belt_out(5, 3, Direction::South),
];

/// 平衡炉（5×5）：北 5 带入、南 5 带出。
const PORTS_5X5_BELT_IO: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    belt_in(4, 0, Direction::North),
    belt_out(0, 4, Direction::South),
    belt_out(1, 4, Direction::South),
    belt_out(2, 4, Direction::South),
    belt_out(3, 4, Direction::South),
    belt_out(4, 4, Direction::South),
];

/// 天有洪炉（5×5）：北 5 带入、南 5 带出 + 西侧 `(0,2) W` 单管输入。
const PORTS_5X5_FORGE: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    belt_in(4, 0, Direction::North),
    pipe_in(0, 2, Direction::West),
    belt_out(0, 4, Direction::South),
    belt_out(1, 4, Direction::South),
    belt_out(2, 4, Direction::South),
    belt_out(3, 4, Direction::South),
    belt_out(4, 4, Direction::South),
];

/// 反应池（5×5）：北 2 带入 `(1,0),(3,0)`、南 2 带出 `(1,4),(3,4)` + 西 2 管入 `(0,1),(0,3)` + 东 2 管出 `(4,1),(4,3)`。
const PORTS_5X5_REACTOR: &[PortDef] = &[
    belt_in(1, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    pipe_in(0, 1, Direction::West),
    pipe_in(0, 3, Direction::West),
    belt_out(1, 4, Direction::South),
    belt_out(3, 4, Direction::South),
    pipe_out(4, 1, Direction::East),
    pipe_out(4, 3, Direction::East),
];

/// 扩容反应池（6×5）：北 4 带入 `(1..=4, 0)`、南 4 带出 `(1..=4, 4)` + 西 2 管入 `(0,1),(0,3)` + 东 2 管出 `(5,1),(5,3)`。
const PORTS_6X5_EXPANDED_CRUCIBLE: &[PortDef] = &[
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    belt_in(4, 0, Direction::North),
    pipe_in(0, 1, Direction::West),
    pipe_in(0, 3, Direction::West),
    belt_out(1, 4, Direction::South),
    belt_out(2, 4, Direction::South),
    belt_out(3, 4, Direction::South),
    belt_out(4, 4, Direction::South),
    pipe_out(5, 1, Direction::East),
    pipe_out(5, 3, Direction::East),
];

/// 提纯机（5×5）：
/// - 东侧双管出 `(4,1),(4,3) E` 全模式通用
/// - 液体模式：西 2 管入 `(0,1),(0,3) W`
/// - 气体模式：北 5 带入 `(0..=4,0) N`（进分离芯）+ 西 1 管入 `(0,2) W`
const PORTS_5X5_PURIFIER: &[PortDef] = &[
    pipe_in_mode(0, 1, Direction::West, BuildingMode::Liquid),
    pipe_in_mode(0, 3, Direction::West, BuildingMode::Liquid),
    belt_in_mode(0, 0, Direction::North, BuildingMode::Gas),
    belt_in_mode(1, 0, Direction::North, BuildingMode::Gas),
    belt_in_mode(2, 0, Direction::North, BuildingMode::Gas),
    belt_in_mode(3, 0, Direction::North, BuildingMode::Gas),
    belt_in_mode(4, 0, Direction::North, BuildingMode::Gas),
    pipe_in_mode(0, 2, Direction::West, BuildingMode::Gas),
    pipe_out(4, 1, Direction::East),
    pipe_out(4, 3, Direction::East),
];

/// 液气转化机（5×5）：北中 `(2,0) N` 管激（液化息壤）+ 西 2 管入 `(0,1),(0,3)` + 东 2 管出 `(4,1),(4,3)`。
const PORTS_5X5_FLUID_GAS_TRANSMUTING: &[PortDef] = &[
    pipe_activate(2, 0, Direction::North),
    pipe_in(0, 1, Direction::West),
    pipe_in(0, 3, Direction::West),
    pipe_out(4, 1, Direction::East),
    pipe_out(4, 3, Direction::East),
];

/// 固气转化机（5×5）：
/// - 北中 `(2,0) N` 管激（息壤气）
/// - 固体模式（气转固）：西 2 管入 `(0,1),(0,3)` + 南 2 带出 `(1,4),(3,4)`
/// - 气体模式（固转气）：北 2 带入 `(1,0),(3,0)` + 东 2 管出 `(4,1),(4,3)`
const PORTS_5X5_SOLID_GAS_TRANSMUTING: &[PortDef] = &[
    pipe_activate(2, 0, Direction::North),
    pipe_in_mode(0, 1, Direction::West, BuildingMode::Solid),
    pipe_in_mode(0, 3, Direction::West, BuildingMode::Solid),
    belt_out_mode(1, 4, Direction::South, BuildingMode::Solid),
    belt_out_mode(3, 4, Direction::South, BuildingMode::Solid),
    belt_in_mode(1, 0, Direction::North, BuildingMode::Gas),
    belt_in_mode(3, 0, Direction::North, BuildingMode::Gas),
    pipe_out_mode(4, 1, Direction::East, BuildingMode::Gas),
    pipe_out_mode(4, 3, Direction::East, BuildingMode::Gas),
];

/// 气体反应炉（5×5）：西 2 管入 `(0,1),(0,3)` + 东 2 管出 `(4,1),(4,3)`。
const PORTS_5X5_GAS_IO: &[PortDef] = &[
    pipe_in(0, 1, Direction::West),
    pipe_in(0, 3, Direction::West),
    pipe_out(4, 1, Direction::East),
    pipe_out(4, 3, Direction::East),
];

/// 官方分类：合成制造（严格按四号谷地低→高，再武陵 v1.0 → v1.7 任务引入顺序排列）。
pub const ADVANCED_MANUFACTURING_BUILDINGS: &[BuildingDef] = &[
    BuildingDef {
        id: BuildingId::GearAssemblyUnit,
        name: "装备原件机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 6,
        height: 4,
        power_usage: 10,
        power_output: 0,
        ports: PORTS_6X4_BELT_IO,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::FillingUnit,
        name: "灌装机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL_LIQUID,
        width: 6,
        height: 4,
        power_usage: 20,
        power_output: 0,
        ports: PORTS_6X4_FILLING,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::PackagingUnit,
        name: "封装机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 6,
        height: 4,
        power_usage: 20,
        power_output: 0,
        ports: PORTS_6X4_BELT_IO,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::GrindingUnit,
        name: "研磨机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 6,
        height: 4,
        power_usage: 50,
        power_output: 0,
        ports: PORTS_6X4_BELT_IO,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ReactorCrucible,
        name: "反应池",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID,
        width: 5,
        height: 5,
        power_usage: 50,
        power_output: 0,
        ports: PORTS_5X5_REACTOR,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ForgeOfTheSky,
        name: "天有洪炉",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID,
        width: 5,
        height: 5,
        power_usage: 50,
        power_output: 0,
        ports: PORTS_5X5_FORGE,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ReactorCrucibleExpanded,
        name: "扩容反应池",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_2,
        modes: MODES_LIQUID,
        width: 6,
        height: 5,
        power_usage: 100,
        power_output: 0,
        ports: PORTS_6X5_EXPANDED_CRUCIBLE,
        coverage: None,
        overflow: OverflowPolicy::AutoClear,
    },
    BuildingDef {
        id: BuildingId::PurificationUnit,
        name: "提纯机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_2,
        modes: MODES_LIQUID_GAS,
        width: 5,
        height: 5,
        power_usage: 50,
        power_output: 0,
        ports: PORTS_5X5_PURIFIER,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::TransmutingUnitSolidGas,
        name: "固气转化机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_4,
        modes: MODES_SOLID_GAS,
        width: 5,
        height: 5,
        power_usage: 50,
        power_output: 0,
        ports: PORTS_5X5_SOLID_GAS_TRANSMUTING,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::GasReactor,
        name: "气体反应炉",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_4,
        modes: MODES_GAS,
        width: 5,
        height: 5,
        power_usage: 50,
        power_output: 0,
        ports: PORTS_5X5_GAS_IO,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::TransmutingUnitFluidGas,
        name: "液气转化机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_4,
        modes: MODES_LIQUID_GAS,
        width: 5,
        height: 5,
        power_usage: 50,
        power_output: 0,
        ports: PORTS_5X5_FLUID_GAS_TRANSMUTING,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ForgeOfEquilibrium,
        name: "平衡炉",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_7,
        modes: MODES_NORMAL,
        width: 5,
        height: 5,
        power_usage: 50,
        power_output: 0,
        ports: PORTS_5X5_BELT_IO,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
];
