//! 重建供应端口：只接收并周期消耗重建禁区任务物品的独立终端。
//!
//! 它的缓存与地区共享总仓完全隔离，也不使用 `WarehouseRole` 的仓库逻辑。

use crate::buildings::presets::{MODES_NORMAL, belt_in};
use crate::buildings::{
    BuildingCategory, BuildingDef, BuildingId, BuildingRole, HeightRange, PlacementScope, PortDef,
    PowerProfile,
};
use crate::common::{Direction, GameVersion};
use crate::items::ItemId;
use crate::recipes::RecipeId;

/// 重建供应端口每种任务物品的独立缓存上限。
pub const REBUILDING_SUPPLY_ITEM_CAPACITY: u32 = 8000;

/// 重建供应端口任务物品的结算周期（秒）。
pub const REBUILDING_SUPPLY_CYCLE_SECS: u16 = 10;

/// 重建供应端口联合交付对应的唯一配方标识。
pub const REBUILDING_SUPPLY_RECIPE: RecipeId = RecipeId::DeliverRebuildingSupply;

/// 重建供应端口一次联合结算中单项任务物品的消耗配额。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebuildingSupplyQuota {
    /// 任务物品标识。
    pub item: ItemId,
    /// 每个结算周期成套扣除该物品的件数。
    pub amount: u32,
}

/// 重建供应端口每个 10s 周期成套消耗的三种任务物品与配额（5 : 5 : 10）。
///
/// 三种物品各有独立上限 8000 的共享缓存，但周期扣除为原子联合判定：
/// 任意一种不足单次配额时，本周期整套不扣除，其余物品继续留在缓存中积压。
pub const REBUILDING_SUPPLY_QUOTAS: &[RebuildingSupplyQuota] = &[
    RebuildingSupplyQuota {
        item: ItemId::CupkgLuminariteComponent,
        amount: 5,
    },
    RebuildingSupplyQuota {
        item: ItemId::CupkgHeavyIc,
        amount: 5,
    },
    RebuildingSupplyQuota {
        item: ItemId::CupriumBrightCube,
        amount: 10,
    },
];

/// 重建供应端口（3×3）：北 3 带入。
const PORTS_3X3_SUPPLY_PORT: &[PortDef] = &[
    belt_in(0, 0, Direction::North),
    belt_in(1, 0, Direction::North),
    belt_in(2, 0, Direction::North),
];

/// 官方分类仍属仓库存取，行为独立于共享总仓与仓库角色。
pub const REBUILDING_SUPPLY_BUILDINGS: &[BuildingDef] = &[BuildingDef {
    id: BuildingId::RebuildingSupplyPort,
    name: "重建供应端口",
    category: BuildingCategory::Warehouse,
    introduced_in: GameVersion::V1_7,
    modes: MODES_NORMAL,
    width: 3,
    height: 3,
    power: PowerProfile::Passive,
    height_range: HeightRange::FULL,
    role: BuildingRole::RebuildingSupply,
    placement: PlacementScope::Base,
    ports: PORTS_3X3_SUPPLY_PORT,
    ranges: &[],
}];
