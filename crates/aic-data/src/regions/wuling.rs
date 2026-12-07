//! 武陵地区预设与下辖工业基地（按任务解锁先后与版本顺序排列）。
//!
//! 武陵基地内通过「仓库存取线源桩（核心）+ 仓库存取线基段」自主拼搭存取线，两者均有单基地数量上限。
//!
//! 注：v1.6 解锁的「武陵农用地」与「缘缘庄」仅限建造农田设施、无法建造传统工业设备，
//! 不计入工业产线规划与布局基地列表。

use crate::buildings::BuildingId;
use crate::common::{GameVersion, RateAmount};
use crate::items::ItemId;
use crate::regions::{BaseAreaDef, BaseKind, RegionDef, RegionId, WarehouseBusSpec};

/// 武陵下辖工业基地列表（按任务解锁先后排序）。
pub const BASES: &[BaseAreaDef] = &[
    BaseAreaDef {
        region: RegionId::Wuling,
        zone: "city",
        zone_name: "武陵城",
        name: "协议核心区",
        kind: BaseKind::MainBase,
        introduced_in: GameVersion::V1_0,
        width: 80,
        height: 80,
        outer_ring: 10,
        warehouse_bus: WarehouseBusSpec::BuildableComponents {
            max_sources: Some(2),
            max_segments: Some(25),
        },
        max_pipe_logistics: Some(128),
        building_limits: &[],
    },
    BaseAreaDef {
        region: RegionId::Wuling,
        zone: "jingyu_valley",
        zone_name: "景玉谷",
        name: "天王坪援建点",
        kind: BaseKind::SubBase,
        introduced_in: GameVersion::V1_0,
        width: 50,
        height: 50,
        outer_ring: 10,
        warehouse_bus: WarehouseBusSpec::BuildableComponents {
            max_sources: Some(2),
            max_segments: Some(12),
        },
        max_pipe_logistics: Some(64),
        building_limits: &[],
    },
    BaseAreaDef {
        region: RegionId::Wuling,
        zone: "shoudun",
        zone_name: "首墩",
        name: "心脏修缮站",
        kind: BaseKind::SubBase,
        introduced_in: GameVersion::V1_1,
        width: 50,
        height: 50,
        outer_ring: 10,
        warehouse_bus: WarehouseBusSpec::BuildableComponents {
            max_sources: Some(2),
            max_segments: Some(12),
        },
        max_pipe_logistics: Some(64),
        building_limits: &[],
    },
    BaseAreaDef {
        region: RegionId::Wuling,
        zone: "yinglongguan",
        zone_name: "应龙关",
        name: "盈天台建设站",
        kind: BaseKind::SubBase,
        introduced_in: GameVersion::V1_4,
        width: 50,
        height: 50,
        outer_ring: 10,
        warehouse_bus: WarehouseBusSpec::BuildableComponents {
            max_sources: Some(2),
            max_segments: Some(12),
        },
        max_pipe_logistics: Some(64),
        building_limits: &[],
    },
    BaseAreaDef {
        region: RegionId::Wuling,
        zone: "old_dam",
        zone_name: "旧水坝",
        name: "旧水坝建设点",
        kind: BaseKind::SubBase,
        introduced_in: GameVersion::V1_7,
        width: 65,
        height: 65,
        outer_ring: 10,
        warehouse_bus: WarehouseBusSpec::BuildableComponents {
            max_sources: Some(3),
            max_segments: Some(35),
        },
        max_pipe_logistics: Some(96),
        building_limits: &[],
    },
];

/// 武陵完整地区预设。
pub const REGION: RegionDef = RegionDef {
    id: RegionId::Wuling,
    name: "武陵",
    warehouse_cap_per_item: 90_000,
    supports_pipes: true,
    resource_limits: &[
        RateAmount {
            item: ItemId::OriginiumOre,
            per_min: 600.0,
        },
        RateAmount {
            item: ItemId::CupriumOre,
            per_min: 600.0,
        },
        RateAmount {
            item: ItemId::FerriumOre,
            per_min: 120.0,
        },
        RateAmount {
            item: ItemId::AmethystOre,
            per_min: 0.0,
        },
        RateAmount {
            item: ItemId::Xiragen,
            per_min: 340.0,
        },
        RateAmount {
            item: ItemId::Inergen,
            per_min: 540.0,
        },
    ],
    building_limits: &[(BuildingId::ForgeOfTheSky, 16)],
    bases: BASES,
};
