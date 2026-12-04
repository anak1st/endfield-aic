//! 工业地区预设表（资源上限、设备上限、总仓容量与基地边界）。
//!
//! 矿物与气体供应上限统一按当前最新版本最高配额录入。

use crate::ids::{BuildingId, ItemId, RegionId};
use crate::types::{BaseAreaDef, RateAmount, RegionDef};

/// 武陵地区下辖可建造基地规格列表。
const WULING_BASES: &[BaseAreaDef] = &[
    BaseAreaDef {
        id: "wuling_protocol_core",
        name: "协议核心区",
        width: 80,
        height: 80,
        outer_ring: 10,
        max_pipe_logistics: Some(128),
    },
    BaseAreaDef {
        id: "wuling_tianwangping_aid",
        name: "天王坪援建点",
        width: 50,
        height: 50,
        outer_ring: 10,
        max_pipe_logistics: Some(64),
    },
    BaseAreaDef {
        id: "wuling_heart_repair_station",
        name: "心脏修缮站",
        width: 50,
        height: 50,
        outer_ring: 10,
        max_pipe_logistics: Some(64),
    },
    BaseAreaDef {
        id: "wuling_yingtiantai_station",
        name: "盈天台建设站",
        width: 50,
        height: 50,
        outer_ring: 10,
        max_pipe_logistics: Some(64),
    },
    BaseAreaDef {
        id: "wuling_old_dam_site",
        name: "旧水坝建设点",
        width: 65,
        height: 65,
        outer_ring: 10,
        max_pipe_logistics: Some(64),
    },
    BaseAreaDef {
        id: "wuling_agricultural_land",
        name: "武陵农用地",
        width: 44,
        height: 44,
        outer_ring: 20,
        max_pipe_logistics: None,
    },
    BaseAreaDef {
        id: "wuling_yuanyuan_zhuang",
        name: "缘缘庄",
        width: 38,
        height: 38,
        outer_ring: 20,
        max_pipe_logistics: None,
    },
];

/// 四号谷地地区下辖可建造基地规格列表。
const VALLEY_IV_BASES: &[BaseAreaDef] = &[BaseAreaDef {
    id: "valley_iv_protocol_core",
    name: "四号谷地协议核心区",
    width: 72,
    height: 72,
    outer_ring: 8,
    max_pipe_logistics: None,
}];

/// 全量内置地区预设表（先四号谷地，后武陵）。
pub const REGIONS: &[RegionDef] = &[
    RegionDef {
        id: RegionId::ValleyIv,
        name: "四号谷地",
        warehouse_cap_per_item: 90_000,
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
        bases: VALLEY_IV_BASES,
    },
    RegionDef {
        id: RegionId::Wuling,
        name: "武陵",
        warehouse_cap_per_item: 90_000,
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
        bases: WULING_BASES,
    },
];
