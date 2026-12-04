use crate::buildings::{
    MODES_LIQUID, MODES_NORMAL, MODES_NORMAL_LIQUID, belt_in, belt_out, mode_pipe_in,
    mode_pipe_out, pipe_in,
};
use crate::buildings::{BuildingCategory, BuildingDef, BuildingId, BuildingMode, OverflowPolicy, PortDef};
use crate::common::{Direction, GameVersion};

const PORTS_3X3_BELT_IO: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_out(0, 2, Direction::South),
    belt_out(1, 2, Direction::South),
    belt_out(2, 2, Direction::South),
];

const PORTS_3X3_REFINING: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    mode_pipe_in(1, 0, Direction::North, BuildingMode::Liquid),
    belt_out(0, 2, Direction::South),
    belt_out(1, 2, Direction::South),
    belt_out(2, 2, Direction::South),
    mode_pipe_out(1, 2, Direction::South, BuildingMode::Liquid),
];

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

const PORTS_5X5_PLANTING: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    belt_in(4, 0, Direction::North),
    mode_pipe_in(2, 0, Direction::North, BuildingMode::Liquid),
    belt_out(0, 4, Direction::South),
    belt_out(1, 4, Direction::South),
    belt_out(2, 4, Direction::South),
    belt_out(3, 4, Direction::South),
    belt_out(4, 4, Direction::South),
];

const PORTS_3X3_PIPE_IN: &[PortDef] = &[pipe_in(1, 0, Direction::North)];

/// 官方分类：基础生产
pub const BASIC_PRODUCTION_BUILDINGS: &[BuildingDef] = &[
    BuildingDef {
        id: BuildingId::RefiningUnit,
        name: "精炼炉",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL_LIQUID,
        width: 3,
        height: 3,
        power_usage: 5,
        power_output: 0,
        ports: PORTS_3X3_REFINING,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::ShreddingUnit,
        name: "粉碎机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 3,
        height: 3,
        power_usage: 5,
        power_output: 0,
        ports: PORTS_3X3_BELT_IO,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::FittingUnit,
        name: "配件机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 3,
        height: 3,
        power_usage: 20,
        power_output: 0,
        ports: PORTS_3X3_BELT_IO,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::PlantingUnit,
        name: "种植机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL_LIQUID,
        width: 5,
        height: 5,
        power_usage: 20,
        power_output: 0,
        ports: PORTS_5X5_PLANTING,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::SeedPickingUnit,
        name: "采种机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 5,
        height: 5,
        power_usage: 10,
        power_output: 0,
        ports: PORTS_5X5_BELT_IO,
        coverage: None,
        overflow: OverflowPolicy::Block,
    },
    BuildingDef {
        id: BuildingId::WasteTreatmentUnit,
        name: "废料处理机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_1,
        modes: MODES_LIQUID,
        width: 3,
        height: 3,
        power_usage: 50,
        power_output: 0,
        ports: PORTS_3X3_PIPE_IN,
        coverage: None,
        overflow: OverflowPolicy::AutoClear,
    },
];
