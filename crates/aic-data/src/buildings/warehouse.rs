use crate::buildings::MODES_NORMAL;
use crate::buildings::{BuildingCategory, BuildingDef, BuildingId, OverflowPolicy};
use crate::common::GameVersion;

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
    ports: &[],
    coverage: None,
    overflow: OverflowPolicy::Block,
}];
