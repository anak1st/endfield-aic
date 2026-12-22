//! 仿真世界运行态快照拍摄（`SimWorld` → 共享总仓与 `WorldSnapshot`）。

use std::collections::BTreeMap;

use aic_data::ItemId;

use crate::primitives::ItemBuffer;
use crate::save::schema::{
    ActiveChannelSnapshot, CellSnapshot, DeviceSnapshot, NodeSnapshot, QuotaSnapshot, SlotSnapshot,
    WorldSnapshot,
};
use crate::world::SimWorld;

/// 将当前 `SimWorld` 的实时物理状态拍摄为可持久化的地区共享总仓与 `WorldSnapshot`。
pub fn capture_world_snapshot(world: &SimWorld) -> (BTreeMap<ItemId, u64>, WorldSnapshot) {
    let mut warehouse = BTreeMap::new();
    for &item in ItemId::ALL {
        let count = world.warehouse[item.index()];
        if count > 0 {
            warehouse.insert(item, count);
        }
    }

    let mut quotas = BTreeMap::new();
    for &item in ItemId::ALL {
        let q = world.quotas[item.index()];
        if q.is_limited && (q.sixth_remainder > 0 || q.available > 0) {
            quotas.insert(
                item,
                QuotaSnapshot {
                    sixth_remainder: q.sixth_remainder,
                    available: q.available,
                },
            );
        }
    }

    let mut devices = Vec::new();
    for (dev_idx, dev) in world.compiled.devices.iter().enumerate() {
        let st = &world.devices[dev_idx];
        let has_cooldown = st.port_cooldowns.iter().any(|&c| c > 0);
        if st.inputs.slots.is_empty()
            && st.outputs.slots.is_empty()
            && st.activation.slots.is_empty()
            && st.activation_energy == 0
            && st.active_environment.is_none()
            && st.channels.is_empty()
            && st.recent_recipes.is_empty()
            && st.out_cursor == 0
            && !has_cooldown
        {
            continue;
        }
        let zone = world.compiled.bases[dev.base_idx].zone.clone();
        devices.push(DeviceSnapshot {
            zone,
            kind: dev.kind,
            pos: dev.pos,
            inputs: buffer_to_slots(&st.inputs),
            outputs: buffer_to_slots(&st.outputs),
            activation: buffer_to_slots(&st.activation),
            activation_energy: st.activation_energy,
            active_environment: st.active_environment,
            channels: st
                .channels
                .iter()
                .map(|c| ActiveChannelSnapshot {
                    recipe: c.recipe,
                    remaining_ticks: c.remaining_ticks,
                    outcome_index: c.outcome_index,
                })
                .collect(),
            recent_recipes: st.recent_recipes.clone(),
            out_cursor: st.out_cursor,
            port_cooldowns: if has_cooldown {
                st.port_cooldowns.clone()
            } else {
                Vec::new()
            },
        });
    }

    let mut nodes = Vec::new();
    for (nid, node) in world.compiled.nodes.iter().enumerate() {
        let ns = &world.nodes[nid];
        let mut cells = Vec::new();
        for offset in 0..node.cell_len {
            let slot = world.cells[node.cell_offset + offset];
            if let Some(item) = slot.item {
                cells.push(CellSnapshot {
                    offset,
                    item,
                    cooldown: slot.cooldown,
                });
            }
        }
        if cells.is_empty()
            && ns.out_cursor == 0
            && ns.in_cursor == 0
            && ns.window_quota == 0
            && ns.window_rem == 0
            && ns.total_passed == 0
        {
            continue;
        }
        let zone = world.compiled.bases[node.base_idx].zone.clone();
        nodes.push(NodeSnapshot {
            zone,
            channel: node.channel,
            kind: node.kind,
            start_pos: node.start_pos,
            end_pos: node.end_pos,
            cell_len: node.cell_len,
            out_cursor: ns.out_cursor,
            in_cursor: ns.in_cursor,
            window_quota: ns.window_quota,
            window_rem: ns.window_rem,
            total_passed: ns.total_passed,
            cells,
        });
    }

    let snapshot = WorldSnapshot {
        tick: world.tick,
        power_outage: world.power_outage,
        consecutive_blackout_ticks: world.consecutive_blackout_ticks,
        rng_state: world.rng_state,
        quotas,
        rebuilding_supply: world.rebuilding_supply.clone(),
        devices,
        nodes,
    };
    (warehouse, snapshot)
}

/// 将 `ItemBuffer` 按原始槽位顺序转为 `SlotSnapshot` 列表。
fn buffer_to_slots(buf: &ItemBuffer) -> Vec<SlotSnapshot> {
    buf.slots
        .iter()
        .filter(|&&(_, count)| count > 0)
        .map(|&(item, count)| SlotSnapshot { item, count })
        .collect()
}
