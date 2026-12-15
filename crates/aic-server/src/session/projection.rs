//! 从指定地区的 `SimWorld` 投影轻量化 2Hz 动态帧与单台设备实时详情。

use std::collections::BTreeMap;

use aic_data::{CATALOG, ItemId, RegionId};
use aic_sim::compiler::{CompiledDevice, DeviceBehavior};
use aic_sim::world::{DeviceState, ItemBuffer};
use aic_sim::{SimWorld, TICKS_PER_SEC};

use crate::session::protocol::{
    CellItemFrame, ChannelProgressFrame, DeviceRunStatus, DeviceRuntimeDetail, DeviceStatusFrame,
    SimFrame, SlotItemFrame,
};

/// 计算单台设备在当前拍的视觉运行状态。
pub fn project_device_status(
    world: &SimWorld,
    dev: &CompiledDevice,
    st: &DeviceState,
) -> DeviceRunStatus {
    if dev.disabled {
        return DeviceRunStatus::Disabled;
    }
    if dev.requires_grid && (!dev.in_power_range || world.power_outage) {
        return DeviceRunStatus::Unpowered;
    }
    match dev.behavior {
        DeviceBehavior::Passive => DeviceRunStatus::Passive,
        DeviceBehavior::Machine { .. }
        | DeviceBehavior::Reactor { .. }
        | DeviceBehavior::ThermalGenerator { .. } => {
            if st.channels.is_empty() {
                DeviceRunStatus::Idle
            } else if st.channels.iter().any(|ch| ch.remaining_ticks > 0) {
                DeviceRunStatus::Working
            } else {
                DeviceRunStatus::Blocked
            }
        }
        DeviceBehavior::EnvironmentEmitter { .. } => {
            if st.is_activated() {
                DeviceRunStatus::Working
            } else {
                DeviceRunStatus::Idle
            }
        }
        DeviceBehavior::WarehouseUnloader { item } => {
            if item.is_some() {
                DeviceRunStatus::Working
            } else {
                DeviceRunStatus::Idle
            }
        }
        DeviceBehavior::ProtocolCore
        | DeviceBehavior::WarehouseLoader
        | DeviceBehavior::ProtocolStash { .. }
        | DeviceBehavior::RebuildingSupplyPort
        | DeviceBehavior::ConduitInlet { .. }
        | DeviceBehavior::ConduitOutlet { .. } => DeviceRunStatus::Working,
    }
}

/// 投影当前查看地区与基地的 2Hz 动态帧（使用全游戏统一世界拍号）。
#[allow(clippy::too_many_arguments)]
pub fn project_sim_frame(
    world: &SimWorld,
    unified_tick: u64,
    session_id: &str,
    layout_rev: u64,
    state_rev: u64,
    saved_rev: u64,
    dirty: bool,
    paused: bool,
    speed: u8,
    active_zone: &str,
    inspected_detail: Option<DeviceRuntimeDetail>,
) -> SimFrame {
    let target_base_idx = world
        .compiled
        .bases
        .iter()
        .position(|b| b.zone == active_zone);

    let mut cell_items = Vec::new();
    let mut device_statuses = Vec::new();

    if let Some(base_idx) = target_base_idx {
        for node in &world.compiled.nodes {
            if node.base_idx != base_idx {
                continue;
            }
            for (offset, &[x, y]) in node.cell_positions.iter().enumerate() {
                let slot = world.cells[node.cell_offset + offset];
                if let Some(item_id) = slot.item {
                    cell_items.push(CellItemFrame {
                        channel: node.channel,
                        x,
                        y,
                        item_id,
                        cooldown: slot.cooldown,
                    });
                }
            }
        }

        for (dev_idx, dev) in world.compiled.devices.iter().enumerate() {
            if dev.base_idx != base_idx {
                continue;
            }
            device_statuses.push(DeviceStatusFrame {
                pos: dev.pos,
                kind: dev.kind,
                status: project_device_status(world, dev, &world.devices[dev_idx]),
            });
        }
    }

    let mut warehouse = BTreeMap::new();
    for &item in ItemId::ALL {
        let count = world.warehouse[item.index()];
        if count > 0 {
            warehouse.insert(item, count);
        }
    }

    SimFrame {
        session_id: session_id.to_string(),
        tick: unified_tick,
        world_secs: unified_tick / TICKS_PER_SEC,
        layout_rev,
        state_rev,
        saved_rev,
        dirty,
        paused,
        speed,
        region: world.compiled.region,
        zone: active_zone.to_string(),
        power_generation_w: world.current_power_generation(),
        power_demand_w: world.total_power_demand(),
        power_outage: world.power_outage,
        cell_items,
        device_statuses,
        warehouse,
        warehouse_cap: world.warehouse_cap,
        inspected_device: inspected_detail,
    }
}

/// 按 `(region, zone, pos)` 查找并投影单台状态设备的完整实时内部详情。
pub fn project_device_detail(
    world: &SimWorld,
    region: RegionId,
    zone: &str,
    pos: [u16; 2],
) -> Option<DeviceRuntimeDetail> {
    let base_idx = world.compiled.bases.iter().position(|b| b.zone == zone)?;
    let (dev_idx, dev) = world
        .compiled
        .devices
        .iter()
        .enumerate()
        .find(|(_, d)| d.base_idx == base_idx && d.pos == pos)?;
    let st = &world.devices[dev_idx];

    let channels = st
        .channels
        .iter()
        .map(|ch| {
            let total_ticks = ((CATALOG.recipe(ch.recipe).duration_secs * TICKS_PER_SEC as f64)
                .round() as u32)
                .max(1);
            ChannelProgressFrame {
                recipe: ch.recipe,
                remaining_ticks: ch.remaining_ticks,
                total_ticks,
                blocked: ch.remaining_ticks == 0,
            }
        })
        .collect();

    Some(DeviceRuntimeDetail {
        region,
        zone: zone.to_string(),
        pos: dev.pos,
        kind: dev.kind,
        status: project_device_status(world, dev, st),
        activated: st.is_activated(),
        activation_remaining_ticks: st.max_active_ticks(),
        inputs: project_buffer(&st.inputs),
        outputs: project_buffer(&st.outputs),
        activation: project_buffer(&st.activation),
        channels,
    })
}

/// 将紧凑物品缓冲投影为有序前端槽位列表。
fn project_buffer(buffer: &ItemBuffer) -> Vec<SlotItemFrame> {
    let mut slots: Vec<SlotItemFrame> = buffer
        .slots
        .iter()
        .map(|&(item, count)| SlotItemFrame { item, count })
        .collect();
    slots.sort_by_key(|s| s.item.index());
    slots
}
