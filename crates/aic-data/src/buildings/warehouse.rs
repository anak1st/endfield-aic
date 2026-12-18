use crate::buildings::PlacementScope;
use crate::buildings::presets::{
    MODES_GAS, MODES_LIQUID, MODES_LIQUID_GAS, MODES_NORMAL, belt_in, belt_out, belt_out_slotted,
    pipe_in, pipe_out,
};
use crate::buildings::{
    BuildingCategory, BuildingDef, BuildingId, BuildingRole, ConduitFlow, HeightRange, PortDef,
    PowerProfile, WarehouseRole,
};
use crate::common::{Direction, GameVersion};

/// 协议核心（9×9）精确物理端口：
/// - 北侧 7 个传送带输入（`x = 1..=7, y = 0`）
/// - 南侧 7 个传送带输入（`x = 1..=7, y = 8`）
/// - 西侧 3 个传送带输出（`w1..w3`，`x = 0, y = 1, 4, 7`）
/// - 东侧 3 个传送带输出（`e1..e3`，`x = 8, y = 1, 4, 7`）
const PORTS_9X9_PROTOCOL_CORE: &[PortDef] = &[
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_in(3, 0, Direction::North),
    belt_in(4, 0, Direction::North),
    belt_in(5, 0, Direction::North),
    belt_in(6, 0, Direction::North),
    belt_in(7, 0, Direction::North),
    belt_in(1, 8, Direction::South),
    belt_in(2, 8, Direction::South),
    belt_in(3, 8, Direction::South),
    belt_in(4, 8, Direction::South),
    belt_in(5, 8, Direction::South),
    belt_in(6, 8, Direction::South),
    belt_in(7, 8, Direction::South),
    belt_out_slotted(0, 1, Direction::West, "w1"),
    belt_out_slotted(0, 4, Direction::West, "w2"),
    belt_out_slotted(0, 7, Direction::West, "w3"),
    belt_out_slotted(8, 1, Direction::East, "e1"),
    belt_out_slotted(8, 4, Direction::East, "e2"),
    belt_out_slotted(8, 7, Direction::East, "e3"),
];

/// 协议储存箱（3×3）：北 3 带入、南 3 带出。
const PORTS_3X3_PROTOCOL_STASH: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
    belt_out(0, 2, Direction::South),
    belt_out(1, 2, Direction::South),
    belt_out(2, 2, Direction::South),
];

/// 仓库存货口（3×1）：北中 `(1, 0) N` 带入。
const PORTS_3X1_LOADER: &[PortDef] = &[belt_in(1, 0, Direction::North)];
/// 仓库取货口（3×1）：南中 `(1, 0) S` 带出。
const PORTS_3X1_UNLOADER: &[PortDef] = &[belt_out(1, 0, Direction::South)];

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

/// 储液罐 / 储气罐（3×3）：西中 `(0, 1) W` 单管入、东中 `(2, 1) E` 单管出。
const PORTS_3X3_TANK_IO: &[PortDef] = &[
    pipe_in(0, 1, Direction::West),
    pipe_out(2, 1, Direction::East),
];

/// 重建供应端口（3×3）：北 3 带入。
const PORTS_3X3_SUPPLY_PORT: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
];

/// 官方分类：仓库存取
pub const WAREHOUSE_BUILDINGS: &[BuildingDef] = &[
    BuildingDef {
        id: BuildingId::ProtocolCore,
        name: "协议核心",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 9,
        height: 9,
        power: PowerProfile::BaseSupply { output_w: 200 },
        height_range: HeightRange::FULL,
        role: BuildingRole::Warehouse(WarehouseRole::Core),
        placement: PlacementScope::Base,
        ports: PORTS_9X9_PROTOCOL_CORE,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ProtocolCoreSub,
        name: "次级协议核心",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 9,
        height: 9,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Warehouse(WarehouseRole::Core),
        placement: PlacementScope::Base,
        ports: PORTS_9X9_PROTOCOL_CORE,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ProtocolStash,
        name: "协议储存箱",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 3,
        height: 3,
        power: PowerProfile::Consumer { demand_w: 5 },
        height_range: HeightRange::FULL,
        role: BuildingRole::Warehouse(WarehouseRole::Stash {
            slot_count: 6,
            slot_cap: 50,
            upload_interval_secs: 10,
        }),
        placement: PlacementScope::Base,
        ports: PORTS_3X3_PROTOCOL_STASH,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::WarehouseBusSource,
        name: "存取线源桩",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 4,
        height: 4,
        power: PowerProfile::Passive,
        height_range: HeightRange::GROUND,
        role: BuildingRole::Warehouse(WarehouseRole::BusSource),
        placement: PlacementScope::Base,
        ports: &[],
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::WarehouseBusSegment,
        name: "存取线基段",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 4,
        height: 8,
        power: PowerProfile::Passive,
        height_range: HeightRange::GROUND,
        role: BuildingRole::Warehouse(WarehouseRole::BusSegment),
        placement: PlacementScope::Base,
        ports: &[],
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::WarehouseLoader,
        name: "仓库存货口",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 3,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::GROUND,
        role: BuildingRole::Warehouse(WarehouseRole::Loader),
        placement: PlacementScope::Base,
        ports: PORTS_3X1_LOADER,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::WarehouseUnloader,
        name: "仓库取货口",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_0,
        modes: MODES_NORMAL,
        width: 3,
        height: 1,
        power: PowerProfile::Passive,
        height_range: HeightRange::GROUND,
        role: BuildingRole::Warehouse(WarehouseRole::Unloader),
        placement: PlacementScope::Base,
        ports: PORTS_3X1_UNLOADER,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ConduitInlet,
        name: "暗管入口",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_1,
        modes: MODES_LIQUID_GAS,
        width: 3,
        height: 3,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Conduit {
            flow: ConduitFlow::Inlet,
        },
        placement: PlacementScope::Both,
        ports: PORTS_3X3_CONDUIT_IN,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ConduitOutlet,
        name: "暗管出口",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_1,
        modes: MODES_LIQUID_GAS,
        width: 3,
        height: 3,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Conduit {
            flow: ConduitFlow::Outlet,
        },
        placement: PlacementScope::Both,
        ports: PORTS_3X3_CONDUIT_OUT,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ConduitInletManifold,
        name: "多口暗管入口",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_1,
        modes: MODES_LIQUID_GAS,
        width: 3,
        height: 5,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Conduit {
            flow: ConduitFlow::Inlet,
        },
        placement: PlacementScope::Both,
        ports: PORTS_3X5_CONDUIT_IN,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::ConduitOutletManifold,
        name: "多口暗管出口",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_1,
        modes: MODES_LIQUID_GAS,
        width: 3,
        height: 5,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Conduit {
            flow: ConduitFlow::Outlet,
        },
        placement: PlacementScope::Both,
        ports: PORTS_3X5_CONDUIT_OUT,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::TankLiquid,
        name: "储液罐",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_1,
        modes: MODES_LIQUID,
        width: 3,
        height: 3,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Warehouse(WarehouseRole::Tank { capacity: 500 }),
        placement: PlacementScope::Base,
        ports: PORTS_3X3_TANK_IO,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::TankGas,
        name: "储气罐",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_4,
        modes: MODES_GAS,
        width: 3,
        height: 3,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Warehouse(WarehouseRole::Tank { capacity: 500 }),
        placement: PlacementScope::Base,
        ports: PORTS_3X3_TANK_IO,
        ranges: &[],
    },
    BuildingDef {
        id: BuildingId::RebuildingSupplyPort,
        name: "重建供应端口",
        category: BuildingCategory::Warehouse,
        introduced_in: GameVersion::V1_7,
        modes: MODES_NORMAL,
        width: 3,
        height: 3,
        power: PowerProfile::Passive,
        height_range: HeightRange::FULL,
        role: BuildingRole::Warehouse(WarehouseRole::RebuildingSupply),
        placement: PlacementScope::Base,
        ports: PORTS_3X3_SUPPLY_PORT,
        ranges: &[],
    },
];
