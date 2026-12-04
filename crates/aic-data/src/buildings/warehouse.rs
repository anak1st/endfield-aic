use crate::buildings::{MODES_NORMAL, belt_in, belt_out};
use crate::buildings::{BuildingCategory, BuildingDef, BuildingId, OverflowPolicy, PortDef};
use crate::common::{Direction, GameVersion};

/// 协议核心（9×9）精确物理端口：
/// - 北侧 7 个传送带输入（`x = 1..=7, y = 0`）
/// - 南侧 7 个传送带输入（`x = 1..=7, y = 8`）
/// - 西侧 3 个传送带输出（`x = 0, y = 1, 4, 7`）
/// - 东侧 3 个传送带输出（`x = 8, y = 1, 4, 7`）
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
    belt_out(0, 1, Direction::West),
    belt_out(0, 4, Direction::West),
    belt_out(0, 7, Direction::West),
    belt_out(8, 1, Direction::East),
    belt_out(8, 4, Direction::East),
    belt_out(8, 7, Direction::East),
];

/// 官方分类：仓库存取
pub const WAREHOUSE_BUILDINGS: &[BuildingDef] = &[BuildingDef {
    id: BuildingId::ProtocolCore,
    name: "协议核心",
    category: BuildingCategory::Warehouse,
    introduced_in: GameVersion::V1_0,
    modes: MODES_NORMAL,
    width: 9,
    height: 9,
    power_usage: 0,
    power_output: 200,
    ports: PORTS_9X9_PROTOCOL_CORE,
    coverage: None,
    overflow: OverflowPolicy::Block,
}];
