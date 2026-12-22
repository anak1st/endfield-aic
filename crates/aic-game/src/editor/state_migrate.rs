//! 拓扑重编时的运行态快照迁移与拆除物品结算（固态退总仓、液/气清空）。

use std::collections::{BTreeMap, HashMap};

use aic_data::{BuildingId, BuildingRole, CATALOG, ItemId, LogisticsKind, PortKind};
use aic_sim::compiler::LogisticsNodeKind;
use aic_sim::save::{CellSnapshot, NodeSnapshot, WorldSnapshot};
use aic_sim::world::SimWorld;

use crate::editor::path_ops::SplitPathMigration;

/// 将固态物品按地区总仓上限退回共享总仓（超出上限丢弃，液/气态直接忽略）。
pub(crate) fn refund_solid_to_warehouse(
    warehouse: &mut BTreeMap<ItemId, u64>,
    warehouse_cap: u64,
    item: ItemId,
    count: u64,
) {
    if count == 0 || !CATALOG.item(item).matter.is_solid() {
        return;
    }
    let entry = warehouse.entry(item).or_insert(0);
    *entry = entry.saturating_add(count).min(warehouse_cap);
}

/// 将指定建筑的运行态锚点从 `old_pos` 迁移到 `new_pos`（支持移动与原地旋转）。
pub(crate) fn migrate_moved_building_snapshot(
    snapshot: &mut WorldSnapshot,
    zone: &str,
    kind: BuildingId,
    old_pos: [u16; 2],
    new_pos: [u16; 2],
) {
    if old_pos == new_pos {
        return;
    }
    for device in &mut snapshot.devices {
        if device.zone == zone && device.kind == kind && device.pos == old_pos {
            device.pos = new_pos;
        }
    }
    if let Some(channel) = logistics_functional_channel(kind) {
        for node in &mut snapshot.nodes {
            if node.zone == zone
                && node.channel == channel
                && !node.kind.is_segment()
                && node.start_pos == old_pos
                && node.end_pos == old_pos
            {
                node.start_pos = new_pos;
                node.end_pos = new_pos;
            }
        }
    }
}

/// 结算被拆除建筑的内部缓存与单格物流槽位：固态退回共享总仓，液/气态清空，并从快照移除。
pub(crate) fn settle_deleted_building_snapshot(
    warehouse: &mut BTreeMap<ItemId, u64>,
    warehouse_cap: u64,
    snapshot: &mut WorldSnapshot,
    zone: &str,
    kind: BuildingId,
    pos: [u16; 2],
) {
    snapshot.devices.retain(|device| {
        if device.zone == zone && device.kind == kind && device.pos == pos {
            for slot in device
                .inputs
                .iter()
                .chain(device.outputs.iter())
                .chain(device.activation.iter())
            {
                refund_solid_to_warehouse(
                    warehouse,
                    warehouse_cap,
                    slot.item,
                    u64::from(slot.count),
                );
            }
            false
        } else {
            true
        }
    });

    if let Some(channel) = logistics_functional_channel(kind) {
        snapshot.nodes.retain(|node| {
            if node.zone == zone
                && node.channel == channel
                && !node.kind.is_segment()
                && node.start_pos == pos
                && node.end_pos == pos
            {
                for cell in &node.cells {
                    refund_solid_to_warehouse(warehouse, warehouse_cap, cell.item, 1);
                }
                false
            } else {
                true
            }
        });
    }
}

/// 结算整条被删除路径段的在途物品：固态退回总仓，液/气态清空，并移除旧节点快照。
pub(crate) fn settle_deleted_path_segment_snapshot(
    warehouse: &mut BTreeMap<ItemId, u64>,
    warehouse_cap: u64,
    snapshot: &mut WorldSnapshot,
    zone: &str,
    channel: PortKind,
    old_cells: &[[u16; 2]],
) {
    let Some(&start_pos) = old_cells.first() else {
        return;
    };
    let Some(&end_pos) = old_cells.last() else {
        return;
    };
    let seg_kind = segment_node_kind(channel);
    let len = old_cells.len();

    if let Some(pos_idx) = snapshot.nodes.iter().position(|node| {
        node.zone == zone
            && node.channel == channel
            && node.kind == seg_kind
            && node.start_pos == start_pos
            && node.end_pos == end_pos
            && node.cell_len == len
    }) {
        let removed = snapshot.nodes.remove(pos_idx);
        for cell in removed.cells {
            refund_solid_to_warehouse(warehouse, warehouse_cap, cell.item, 1);
        }
    }
}

/// 迁移被删除单格或在线替换后的路径段：存活格按坐标保留 `(物品, 冷却)`，被删格结算回总仓。
pub(crate) fn migrate_split_path_snapshot(
    warehouse: &mut BTreeMap<ItemId, u64>,
    warehouse_cap: u64,
    snapshot: &mut WorldSnapshot,
    zone: &str,
    migration: &SplitPathMigration,
) {
    let Some(&old_start) = migration.old_cells.first() else {
        return;
    };
    let Some(&old_end) = migration.old_cells.last() else {
        return;
    };
    let seg_kind = segment_node_kind(migration.channel);
    let old_len = migration.old_cells.len();

    let Some(pos_idx) = snapshot.nodes.iter().position(|node| {
        node.zone == zone
            && node.channel == migration.channel
            && node.kind == seg_kind
            && node.start_pos == old_start
            && node.end_pos == old_end
            && node.cell_len == old_len
    }) else {
        return;
    };

    let old_node = snapshot.nodes.remove(pos_idx);
    let mut item_by_coord: HashMap<[u16; 2], (ItemId, u8)> = HashMap::new();
    for cell in old_node.cells {
        if let Some(&coord) = migration.old_cells.get(cell.offset) {
            item_by_coord.insert(coord, (cell.item, cell.cooldown));
        }
    }

    if let Some((item, _)) = item_by_coord.remove(&migration.removed_cell) {
        refund_solid_to_warehouse(warehouse, warehouse_cap, item, 1);
    }

    for new_cells in &migration.new_segments {
        let (Some(&start_pos), Some(&end_pos)) = (new_cells.first(), new_cells.last()) else {
            continue;
        };
        let mut cells = Vec::new();
        for (offset, &coord) in new_cells.iter().enumerate() {
            if let Some((item, cooldown)) = item_by_coord.remove(&coord) {
                cells.push(CellSnapshot {
                    offset,
                    item,
                    cooldown,
                });
            }
        }
        if !cells.is_empty() {
            snapshot.nodes.push(NodeSnapshot {
                zone: zone.to_string(),
                channel: migration.channel,
                kind: seg_kind,
                start_pos,
                end_pos,
                cell_len: new_cells.len(),
                out_cursor: 0,
                in_cursor: 0,
                window_quota: 0,
                window_rem: 0,
                total_passed: 0,
                cells,
            });
        }
    }

    // 兜底结算任何未能归属到新段的残留固态物品。
    for (_, (item, _)) in item_by_coord {
        refund_solid_to_warehouse(warehouse, warehouse_cap, item, 1);
    }
}

/// 统计指定设备在快照中的全部固态缓存件数（用于模式切换后自动退回被清洗掉的固态物品）。
pub(crate) fn collect_device_solid_counts_from_snapshot(
    snapshot: &WorldSnapshot,
    zone: &str,
    kind: BuildingId,
    pos: [u16; 2],
) -> BTreeMap<ItemId, u64> {
    let mut counts = BTreeMap::new();
    for device in &snapshot.devices {
        if device.zone == zone && device.kind == kind && device.pos == pos {
            for slot in device
                .inputs
                .iter()
                .chain(device.outputs.iter())
                .chain(device.activation.iter())
            {
                if CATALOG.item(slot.item).matter.is_solid() {
                    *counts.entry(slot.item).or_insert(0) += u64::from(slot.count);
                }
            }
        }
    }
    counts
}

/// 对比指定设备重编前后的固态缓存数量，将因模式切换等原因被清洗的固态物品退回共享总仓。
pub(crate) fn refund_cleaned_device_solids(
    world: &mut SimWorld,
    zone: &str,
    pos: [u16; 2],
    before: &BTreeMap<ItemId, u64>,
) {
    if before.is_empty() {
        return;
    }
    let mut after: BTreeMap<ItemId, u64> = BTreeMap::new();
    if let Some(dev_idx) = world.find_device_index(zone, pos) {
        let st = &world.device_states()[dev_idx];
        for &(item, count) in st
            .inputs
            .slots
            .iter()
            .chain(st.outputs.slots.iter())
            .chain(st.activation.slots.iter())
        {
            if CATALOG.item(item).matter.is_solid() {
                *after.entry(item).or_insert(0) += u64::from(count);
            }
        }
    }
    for (&item, &before_count) in before {
        let after_count = after.get(&item).copied().unwrap_or(0);
        if before_count > after_count {
            world.add_warehouse_clamped(item, before_count - after_count);
        }
    }
}

/// 判断建筑是否为 1×1 物流功能件，并返回其所属通道类型。
fn logistics_functional_channel(kind: BuildingId) -> Option<PortKind> {
    match CATALOG.building(kind).role {
        BuildingRole::Logistics {
            channel,
            kind: logistics_kind,
            ..
        } if logistics_kind != LogisticsKind::Path => Some(channel),
        _ => None,
    }
}

/// 返回通道对应的连续路径节点类型。
const fn segment_node_kind(channel: PortKind) -> LogisticsNodeKind {
    match channel {
        PortKind::Belt => LogisticsNodeKind::BeltSegment,
        PortKind::Pipe => LogisticsNodeKind::PipeSegment,
    }
}
