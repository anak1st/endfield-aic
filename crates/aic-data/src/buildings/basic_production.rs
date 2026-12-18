use crate::buildings::PlacementScope;
use crate::buildings::presets::{
    MODES_LIQUID_GAS, MODES_NORMAL, MODES_NORMAL_GAS, MODES_NORMAL_LIQUID, belt_in, belt_out,
    machine_role, pipe_in, pipe_in_mode, pipe_out_mode,
};
use crate::buildings::{
    BuildingCategory, BuildingDef, BuildingId, BuildingMode, HeightRange, MachineSlotLayout,
    PortDef, PowerProfile,
};
use crate::common::{Direction, GameVersion};

const PORTS_3X3_BELT_IO: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_out(0, 2, Direction::South),
    belt_out(1, 2, Direction::South),
    belt_out(2, 2, Direction::South),
];

/// 精炼炉（3×3）：北 3 带入、南 3 带出；液体模式额外西侧 `(0,1) W` 管入、东侧 `(2,1) E` 管出。
const PORTS_3X3_REFINING: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    pipe_in_mode(0, 1, Direction::West, BuildingMode::Liquid),
    pipe_out_mode(2, 1, Direction::East, BuildingMode::Liquid),
    belt_out(0, 2, Direction::South),
    belt_out(1, 2, Direction::South),
    belt_out(2, 2, Direction::South),
];

/// 塑形机（3×3）：北 3 带入、南 3 带出；气体模式额外西侧 `(0,1) W` 管入。
const PORTS_3X3_MOULDING: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    pipe_in_mode(0, 1, Direction::West, BuildingMode::Gas),
    belt_out(0, 2, Direction::South),
    belt_out(1, 2, Direction::South),
    belt_out(2, 2, Direction::South),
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

/// 种植机（5×5）：北 5 带入、南 5 带出；液体模式额外西侧 `(0,2) W` 管入。
const PORTS_5X5_PLANTING: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    belt_in(4, 0, Direction::North),
    pipe_in_mode(0, 2, Direction::West, BuildingMode::Liquid),
    belt_out(0, 4, Direction::South),
    belt_out(1, 4, Direction::South),
    belt_out(2, 4, Direction::South),
    belt_out(3, 4, Direction::South),
    belt_out(4, 4, Direction::South),
];

/// 废料处理机（3×3）：西侧 `(0,1) W` 单管输入。
const PORTS_3X3_PIPE_IN_WEST: &[PortDef] = &[pipe_in(0, 1, Direction::West)];

/// 官方分类：基础生产（严格按四号谷地低→高、再武陵的任务节点引入顺序排列）。
pub const BASIC_PRODUCTION_BUILDINGS: &[BuildingDef] = &[
    BuildingDef {
        id: BuildingId::RefiningUnit,
        name: "精炼炉",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL_LIQUID,
        width: 3,
        height: 3,
        power: PowerProfile::Consumer { demand_w: 5 },
        height_range: HeightRange::FULL,
        role: machine_role(&[
            MachineSlotLayout::new(BuildingMode::Normal, 1, 0, 1, 0),
            MachineSlotLayout::new(BuildingMode::Liquid, 1, 1, 1, 1),
        ]),
        placement: PlacementScope::Base,
        ports: PORTS_3X3_REFINING,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ShreddingUnit,
        name: "粉碎机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 3,
        height: 3,
        power: PowerProfile::Consumer { demand_w: 5 },
        height_range: HeightRange::FULL,
        role: machine_role(&[MachineSlotLayout::new(BuildingMode::Normal, 1, 0, 1, 0)]),
        placement: PlacementScope::Base,
        ports: PORTS_3X3_BELT_IO,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::FittingUnit,
        name: "配件机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 3,
        height: 3,
        power: PowerProfile::Consumer { demand_w: 20 },
        height_range: HeightRange::FULL,
        role: machine_role(&[MachineSlotLayout::new(BuildingMode::Normal, 1, 0, 1, 0)]),
        placement: PlacementScope::Base,
        ports: PORTS_3X3_BELT_IO,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::MouldingUnit,
        name: "塑形机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL_GAS,
        width: 3,
        height: 3,
        power: PowerProfile::Consumer { demand_w: 10 },
        height_range: HeightRange::FULL,
        role: machine_role(&[
            MachineSlotLayout::new(BuildingMode::Normal, 1, 0, 1, 0),
            MachineSlotLayout::new(BuildingMode::Gas, 1, 1, 1, 0),
        ]),
        placement: PlacementScope::Base,
        ports: PORTS_3X3_MOULDING,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::SeedPickingUnit,
        name: "采种机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 5,
        height: 5,
        power: PowerProfile::Consumer { demand_w: 10 },
        height_range: HeightRange::FULL,
        role: machine_role(&[MachineSlotLayout::new(BuildingMode::Normal, 1, 0, 1, 0)]),
        placement: PlacementScope::Base,
        ports: PORTS_5X5_BELT_IO,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::PlantingUnit,
        name: "种植机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL_LIQUID,
        width: 5,
        height: 5,
        power: PowerProfile::Consumer { demand_w: 20 },
        height_range: HeightRange::FULL,
        role: machine_role(&[
            MachineSlotLayout::new(BuildingMode::Normal, 1, 0, 1, 0),
            MachineSlotLayout::new(BuildingMode::Liquid, 1, 1, 1, 0),
        ]),
        placement: PlacementScope::Base,
        ports: PORTS_5X5_PLANTING,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::WasteTreatmentUnit,
        name: "废料处理机",
        category: BuildingCategory::BasicProduction,
        introduced_in: GameVersion::V1_1,
        modes: MODES_LIQUID_GAS,
        width: 3,
        height: 3,
        power: PowerProfile::Consumer { demand_w: 50 },
        height_range: HeightRange::FULL,
        role: machine_role(&[
            MachineSlotLayout::new(BuildingMode::Liquid, 0, 1, 0, 0),
            MachineSlotLayout::new(BuildingMode::Gas, 0, 1, 0, 0),
        ]),
        placement: PlacementScope::Base,
        ports: PORTS_3X3_PIPE_IN_WEST,
        ranges: &[],
    },
];
