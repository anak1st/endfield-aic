use crate::buildings::PlacementScope;
use crate::buildings::presets::{
    MODES_GAS, MODES_LIQUID, MODES_LIQUID_GAS, MODES_NORMAL, MODES_NORMAL_LIQUID, MODES_SOLID_GAS,
    belt_in, belt_out, belt_out_slotted, machine_role, pipe_activate, pipe_in, pipe_in_mode,
    pipe_out, pipe_out_mode, pipe_out_slotted,
};
use crate::buildings::{
    BuildingCategory, BuildingDef, BuildingId, BuildingMode, BuildingRole, HeightRange,
    MachineSlotLayout, PortDef, PortFlow, PortKind, PowerProfile,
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
        slot: None,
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
        slot: None,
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

/// 拆解机（6×4）：北 6 带入、南 6 带出 + 东侧 `(5,1) E` 单管输出（液/气）。
const PORTS_6X4_DISMANTLING: &[PortDef] = &[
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
    pipe_out(5, 1, Direction::East),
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

/// 反应池（5×5）：北 2 带入、南 2 带出（`solid`）+ 西 2 管入 + 东 2 管出（`fluid_b` / `fluid_a`）。
const PORTS_5X5_REACTOR: &[PortDef] = &[
    belt_in(1, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    pipe_in(0, 1, Direction::West),
    pipe_in(0, 3, Direction::West),
    belt_out_slotted(1, 4, Direction::South, "solid"),
    belt_out_slotted(3, 4, Direction::South, "solid"),
    pipe_out_slotted(4, 1, Direction::East, "fluid_b"),
    pipe_out_slotted(4, 3, Direction::East, "fluid_a"),
];

/// 扩容反应池（6×5）：北 4 带入、南 4 带出（`solid`）+ 西 2 管入 + 东 2 管出（`fluid_b` / `fluid_a`）。
const PORTS_6X5_EXPANDED_CRUCIBLE: &[PortDef] = &[
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    belt_in(4, 0, Direction::North),
    pipe_in(0, 1, Direction::West),
    pipe_in(0, 3, Direction::West),
    belt_out_slotted(1, 4, Direction::South, "solid"),
    belt_out_slotted(2, 4, Direction::South, "solid"),
    belt_out_slotted(3, 4, Direction::South, "solid"),
    belt_out_slotted(4, 4, Direction::South, "solid"),
    pipe_out_slotted(5, 1, Direction::East, "fluid_b"),
    pipe_out_slotted(5, 3, Direction::East, "fluid_a"),
];

/// 提纯机（5×5）：东 2 管出；液体模式西 2 管入；气体模式北 5 带入 + 西 1 管入。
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

/// 液气转化机（5×5）：北中管激 + 西 2 管入 + 东 2 管出。
const PORTS_5X5_FLUID_GAS_TRANSMUTING: &[PortDef] = &[
    pipe_activate(2, 0, Direction::North),
    pipe_in(0, 1, Direction::West),
    pipe_in(0, 3, Direction::West),
    pipe_out(4, 1, Direction::East),
    pipe_out(4, 3, Direction::East),
];

/// 固气转化机（5×5）：北中管激；固体模式西 2 管入 + 南 2 带出；气体模式北 2 带入 + 东 2 管出。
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

/// 气体反应炉（5×5）：西 2 管入 + 东 2 管出。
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
        power: PowerProfile::Consumer { demand_w: 10 },
        height_range: HeightRange::FULL,
        role: machine_role(&[MachineSlotLayout::new(BuildingMode::Normal, 2, 0, 1, 0)]),
        placement: PlacementScope::Base,
        ports: PORTS_6X4_BELT_IO,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::FillingUnit,
        name: "灌装机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL_LIQUID,
        width: 6,
        height: 4,
        power: PowerProfile::Consumer { demand_w: 20 },
        height_range: HeightRange::FULL,
        role: machine_role(&[
            MachineSlotLayout::new(BuildingMode::Normal, 2, 0, 1, 0),
            MachineSlotLayout::new(BuildingMode::Liquid, 1, 1, 1, 0),
        ]),
        placement: PlacementScope::Base,
        ports: PORTS_6X4_FILLING,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::PackagingUnit,
        name: "封装机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 6,
        height: 4,
        power: PowerProfile::Consumer { demand_w: 20 },
        height_range: HeightRange::FULL,
        role: machine_role(&[MachineSlotLayout::new(BuildingMode::Normal, 2, 0, 1, 0)]),
        placement: PlacementScope::Base,
        ports: PORTS_6X4_BELT_IO,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::GrindingUnit,
        name: "研磨机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 6,
        height: 4,
        power: PowerProfile::Consumer { demand_w: 50 },
        height_range: HeightRange::FULL,
        role: machine_role(&[MachineSlotLayout::new(BuildingMode::Normal, 2, 0, 1, 0)]),
        placement: PlacementScope::Base,
        ports: PORTS_6X4_BELT_IO,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::DismantlingUnit,
        name: "拆解机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 6,
        height: 4,
        power: PowerProfile::Consumer { demand_w: 20 },
        height_range: HeightRange::FULL,
        role: machine_role(&[MachineSlotLayout::new(BuildingMode::Normal, 1, 0, 1, 1)]),
        placement: PlacementScope::Base,
        ports: PORTS_6X4_DISMANTLING,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ReactorCrucible,
        name: "反应池",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID,
        width: 5,
        height: 5,
        power: PowerProfile::Consumer { demand_w: 50 },
        height_range: HeightRange::FULL,
        role: BuildingRole::Reactor {
            slot_cap: 50,
            shared_slots: 5,
            auto_clear_blocked_channels: None,
        },
        placement: PlacementScope::Base,
        ports: PORTS_5X5_REACTOR,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ForgeOfTheSky,
        name: "天有洪炉",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_0,
        modes: MODES_LIQUID,
        width: 5,
        height: 5,
        power: PowerProfile::Consumer { demand_w: 50 },
        height_range: HeightRange::FULL,
        role: machine_role(&[MachineSlotLayout::new(BuildingMode::Liquid, 1, 1, 1, 0)]),
        placement: PlacementScope::Base,
        ports: PORTS_5X5_FORGE,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ReactorCrucibleExpanded,
        name: "扩容反应池",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_2,
        modes: MODES_LIQUID,
        width: 6,
        height: 5,
        power: PowerProfile::Consumer { demand_w: 100 },
        height_range: HeightRange::FULL,
        role: BuildingRole::Reactor {
            slot_cap: 50,
            shared_slots: 8,
            auto_clear_blocked_channels: Some(2),
        },
        placement: PlacementScope::Base,
        ports: PORTS_6X5_EXPANDED_CRUCIBLE,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::PurificationUnit,
        name: "提纯机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_2,
        modes: MODES_LIQUID_GAS,
        width: 5,
        height: 5,
        power: PowerProfile::Consumer { demand_w: 50 },
        height_range: HeightRange::FULL,
        role: machine_role(&[
            MachineSlotLayout::new(BuildingMode::Liquid, 0, 1, 0, 2),
            MachineSlotLayout::new(BuildingMode::Gas, 1, 1, 0, 1),
        ]),
        placement: PlacementScope::Base,
        ports: PORTS_5X5_PURIFIER,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::TransmutingUnitSolidGas,
        name: "固气转化机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_4,
        modes: MODES_SOLID_GAS,
        width: 5,
        height: 5,
        power: PowerProfile::Consumer { demand_w: 50 },
        height_range: HeightRange::FULL,
        role: machine_role(&[
            MachineSlotLayout::new(BuildingMode::Solid, 0, 1, 1, 0),
            MachineSlotLayout::new(BuildingMode::Gas, 1, 0, 0, 1),
        ]),
        placement: PlacementScope::Base,
        ports: PORTS_5X5_SOLID_GAS_TRANSMUTING,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::GasReactor,
        name: "气体反应炉",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_4,
        modes: MODES_GAS,
        width: 5,
        height: 5,
        power: PowerProfile::Consumer { demand_w: 50 },
        height_range: HeightRange::FULL,
        role: machine_role(&[MachineSlotLayout::new(BuildingMode::Gas, 0, 2, 0, 2)]),
        placement: PlacementScope::Base,
        ports: PORTS_5X5_GAS_IO,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::TransmutingUnitFluidGas,
        name: "液气转化机",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_4,
        modes: MODES_LIQUID_GAS,
        width: 5,
        height: 5,
        power: PowerProfile::Consumer { demand_w: 50 },
        height_range: HeightRange::FULL,
        role: machine_role(&[
            MachineSlotLayout::new(BuildingMode::Liquid, 0, 1, 0, 1),
            MachineSlotLayout::new(BuildingMode::Gas, 0, 1, 0, 1),
        ]),
        placement: PlacementScope::Base,
        ports: PORTS_5X5_FLUID_GAS_TRANSMUTING,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ForgeOfEquilibrium,
        name: "平衡炉",
        category: BuildingCategory::AdvancedManufacturing,
        introduced_in: GameVersion::V1_7,
        modes: MODES_NORMAL,
        width: 5,
        height: 5,
        power: PowerProfile::Consumer { demand_w: 50 },
        height_range: HeightRange::FULL,
        role: machine_role(&[MachineSlotLayout::new(BuildingMode::Normal, 2, 0, 1, 0)]),
        placement: PlacementScope::Base,
        ports: PORTS_5X5_BELT_IO,
        ranges: &[],
    },
];
