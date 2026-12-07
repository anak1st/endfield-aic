//! 四号谷地地区预设与下辖工业基地（1 主基地 + 3 副基地，均于 v1.0 解锁）。
//!
//! 四号谷地不支持管道物流与息壤系设备；仓库存取线固定预建于基地外沿指定边界，
//! 不占用基地内部格且与长度无关，沿所列方向整边全覆盖。

use crate::common::{Direction, GameVersion, RateAmount};
use crate::items::ItemId;
use crate::regions::{BaseAreaDef, BaseKind, RegionDef, RegionId, WarehouseBusSpec};

/// 四号谷地下辖工业基地列表（按任务解锁顺序排列）。
pub const BASES: &[BaseAreaDef] = &[
    BaseAreaDef {
        region: RegionId::ValleyIv,
        zone: "hub",
        zone_name: "枢纽区",
        name: "协议核心区",
        kind: BaseKind::MainBase,
        introduced_in: GameVersion::V1_0,
        width: 70,
        height: 70,
        outer_ring: 5,
        warehouse_bus: WarehouseBusSpec::FixedPerimeter {
            edges: &[Direction::North, Direction::West],
        },
        max_pipe_logistics: None,
        building_limits: &[],
    },
    BaseAreaDef {
        region: RegionId::ValleyIv,
        zone: "pass",
        zone_name: "谷地通道",
        name: "难民暂居处",
        kind: BaseKind::SubBase,
        introduced_in: GameVersion::V1_0,
        width: 40,
        height: 40,
        outer_ring: 5,
        warehouse_bus: WarehouseBusSpec::FixedPerimeter {
            edges: &[Direction::North],
        },
        max_pipe_logistics: None,
        building_limits: &[],
    },
    BaseAreaDef {
        region: RegionId::ValleyIv,
        zone: "originium_park",
        zone_name: "源石研究园",
        name: "基建前站",
        kind: BaseKind::SubBase,
        introduced_in: GameVersion::V1_0,
        width: 40,
        height: 40,
        outer_ring: 5,
        warehouse_bus: WarehouseBusSpec::FixedPerimeter {
            edges: &[Direction::North],
        },
        max_pipe_logistics: None,
        building_limits: &[],
    },
    BaseAreaDef {
        region: RegionId::ValleyIv,
        zone: "power_plateau",
        zone_name: "供能高地",
        name: "重建指挥部",
        kind: BaseKind::SubBase,
        introduced_in: GameVersion::V1_0,
        width: 40,
        height: 40,
        outer_ring: 5,
        warehouse_bus: WarehouseBusSpec::FixedPerimeter {
            edges: &[Direction::North],
        },
        max_pipe_logistics: None,
        building_limits: &[],
    },
];

/// 四号谷地完整地区预设。
pub const REGION: RegionDef = RegionDef {
    id: RegionId::ValleyIv,
    name: "四号谷地",
    warehouse_cap_per_item: 90_000,
    supports_pipes: false,
    resource_limits: &[
        RateAmount {
            item: ItemId::OriginiumOre,
            per_min: 560.0,
        },
        RateAmount {
            item: ItemId::AmethystOre,
            per_min: 240.0,
        },
        RateAmount {
            item: ItemId::FerriumOre,
            per_min: 1080.0,
        },
        RateAmount {
            item: ItemId::CupriumOre,
            per_min: 0.0,
        },
    ],
    building_limits: &[],
    bases: BASES,
};
