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

/// 重建供应端口一次结算对一种任务物品的消耗量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebuildingSupplyQuota {
    /// 任务物品标识。
    pub item: ItemId,
    /// 对应的一次交付配方标识。
    pub recipe: RecipeId,
    /// 每个结算周期最多消耗的件数。
    pub amount: u32,
}

/// 重建供应端口每个结算周期消耗的三种任务物品和数量。
///
/// 三个物品各有独立缓存和独立周期判定；某项库存不足一次完整数量时本周期不交付该项。
pub const REBUILDING_SUPPLY_QUOTAS: &[RebuildingSupplyQuota] = &[
    RebuildingSupplyQuota {
        item: ItemId::CupkgLuminariteComponent,
        recipe: RecipeId::DeliverCupkgLuminariteComponent,
        amount: 5,
    },
    RebuildingSupplyQuota {
        item: ItemId::CupkgHeavyIc,
        recipe: RecipeId::DeliverCupkgHeavyIc,
        amount: 5,
    },
    RebuildingSupplyQuota {
        item: ItemId::CupriumBrightCube,
        recipe: RecipeId::DeliverCupriumBrightCube,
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
