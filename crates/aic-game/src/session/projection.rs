//! 从指定地区的 `SimWorld` 与 `SessionTelemetry` 投影轻量化 2Hz 动态帧与单台设备实时详情。

use std::collections::BTreeMap;

use aic_data::{ItemId, RegionId};
use aic_sim::formation::theoretical_layers;
use aic_sim::world::ItemBuffer;
use aic_sim::{SimWorld, TICKS_PER_SEC};

use crate::session::protocol::{
    CellItemFrame, DepartedItemFrame, DeviceRuntimeDetail, DeviceStatusFrame, FormationFrame,
    FormationStateFrame, SimFrame, SlotItemFrame,
};
use crate::session::telemetry::SessionTelemetry;

/// 构造 `SimFrame` 所需的会话级头信息。
#[derive(Debug, Clone, Copy)]
pub struct FrameHeader<'a> {
    /// 当前会话标识。
    pub session_id: &'a str,
    /// 全游戏统一会话拍号。
    pub unified_tick: u64,
    /// 静态布局版本号。
    pub layout_rev: u64,
    /// 当前是否暂停。
    pub paused: bool,
    /// 当前倍速。
    pub speed: u8,
    /// 当前观看基地 `zone`。
    pub active_zone: &'a str,
}

/// 投影当前查看地区与基地的 2Hz 动态帧（使用统一观测层去抖后的状态与粘性通道）。
pub fn project_sim_frame(
    world: &SimWorld,
    telemetry: &SessionTelemetry,
    header: FrameHeader<'_>,
    inspected_detail: Option<DeviceRuntimeDetail>,
) -> SimFrame {
    let target_base_idx = world
        .compiled()
        .bases
        .iter()
        .position(|b| b.zone == header.active_zone);

    let mut cell_items = Vec::new();
    let mut departed_items = Vec::new();
    let mut device_statuses = Vec::new();
    let mut formations = Vec::new();

    if let Some(base_idx) = target_base_idx {
        for node in &world.compiled().nodes {
            if node.base_idx != base_idx {
                continue;
            }
            for (offset, &[x, y]) in node.cell_positions.iter().enumerate() {
                let slot = world.cells()[node.cell_offset + offset];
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

        for dep in world.departed_items() {
            if dep.base_idx != base_idx {
                continue;
            }
            departed_items.push(DepartedItemFrame {
                channel: dep.channel,
                x: dep.x,
                y: dep.y,
                item_id: dep.item_id,
            });
        }

        for (dev_idx, dev) in world.compiled().devices.iter().enumerate() {
            if dev.base_idx != base_idx {
                continue;
            }
            device_statuses.push(DeviceStatusFrame {
                pos: dev.pos,
                kind: dev.kind,
                status: telemetry.device_status(dev_idx),
            });
        }

        for (zone_idx, zone) in world.compiled().formations.iter().enumerate() {
            if zone.base_idx != base_idx {
                continue;
            }
            let Some(theoretical) = theoretical_layers(zone).formation_state() else {
                continue;
            };
            formations.push(FormationFrame {
                rect: zone.rect,
                theoretical: formation_state_frame(theoretical),
                actual: telemetry
                    .formation_actual(zone_idx)
                    .map(formation_state_frame),
                belt_cell_count: zone.belt_cells.len().min(u16::MAX as usize) as u16,
                channels: telemetry.formation_channels(world, zone_idx),
            });
        }
        formations
            .sort_by_key(|frame| (frame.rect[1], frame.rect[0], frame.rect[3], frame.rect[2]));
    }

    let mut warehouse = BTreeMap::new();
    for &item in ItemId::ALL {
        let count = world.warehouse()[item.index()];
        if count > 0 {
            warehouse.insert(item, count);
        }
    }

    SimFrame {
        session_id: header.session_id.to_string(),
        tick: header.unified_tick,
        world_secs: header.unified_tick / TICKS_PER_SEC,
        layout_rev: header.layout_rev,
        paused: header.paused,
        speed: header.speed,
        region: world.compiled().region,
        zone: header.active_zone.to_string(),
        power_generation_w: world.current_power_generation(),
        power_demand_w: world.total_power_demand(),
        power_outage: telemetry.power_outage(),
        cell_items,
        departed_items,
        device_statuses,
        formations,
        warehouse,
        warehouse_cap: world.warehouse_cap(),
        inspected_device: inspected_detail,
    }
}

/// 按 `(region, zone, pos)` 查找并投影单台状态设备的完整实时内部详情。
pub fn project_device_detail(
    world: &SimWorld,
    telemetry: &SessionTelemetry,
    region: RegionId,
    zone: &str,
    pos: [u16; 2],
) -> Option<DeviceRuntimeDetail> {
    let base_idx = world.compiled().bases.iter().position(|b| b.zone == zone)?;
    let (dev_idx, dev) = world
        .compiled()
        .devices
        .iter()
        .enumerate()
        .find(|(_, d)| d.base_idx == base_idx && d.pos == pos)?;
    let st = &world.device_states()[dev_idx];

    Some(DeviceRuntimeDetail {
        region,
        zone: zone.to_string(),
        pos: dev.pos,
        kind: dev.kind,
        status: telemetry.device_status(dev_idx),
        activated: telemetry.device_activated(dev_idx),
        inputs: project_buffer(&st.inputs),
        outputs: project_buffer(&st.outputs),
        channels: telemetry.device_channels(world, dev_idx),
        environments: telemetry.device_environments(dev_idx),
        activation_speed_per_min: telemetry.device_activation_speed_per_min(dev_idx),
    })
}

/// 将阵列类型与阶数转换为协议帧。
fn formation_state_frame(state: aic_sim::formation::FormationState) -> FormationStateFrame {
    FormationStateFrame {
        kind: state.kind,
        layers: state.layers.min(u8::MAX as usize) as u8,
    }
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
