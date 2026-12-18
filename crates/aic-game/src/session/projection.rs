//! 从指定地区的 `SimWorld` 投影轻量化 2Hz 动态帧与单台设备实时详情。

use std::collections::BTreeMap;

use aic_data::{CATALOG, ItemId, RecipeId, RegionId};
use aic_sim::compiler::{CompiledDevice, DeviceBehavior};
use aic_sim::formation::{active_layers, theoretical_layers};
use aic_sim::world::{DeviceState, ItemBuffer};
use aic_sim::{SimWorld, TICKS_PER_SEC};

use crate::session::channel_memory::{RECENT_CHANNEL_TTL_TICKS, RecentChannels};
use crate::session::protocol::{
    CellItemFrame, ChannelProgressFrame, DepartedItemFrame, DeviceEnvironmentFrame,
    DeviceRunStatus, DeviceRuntimeDetail, DeviceStatusFrame, FormationFrame, FormationStateFrame,
    SimFrame, SlotItemFrame,
};
use crate::session::recent_activation::RecentActivations;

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

/// 计算单台设备在当前拍的视觉运行状态。
pub fn project_device_status(
    world: &SimWorld,
    dev: &CompiledDevice,
    st: &DeviceState,
) -> DeviceRunStatus {
    if dev.disabled {
        return DeviceRunStatus::Disabled;
    }
    if dev.requires_grid && (!dev.in_power_range || world.power_outage()) {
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
        DeviceBehavior::EnvironmentEmitter { .. } | DeviceBehavior::FormationEmitter { .. } => {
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

/// 投影当前查看地区与基地的 2Hz 动态帧（使用全游戏统一会话拍号）。
pub fn project_sim_frame(
    world: &SimWorld,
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
                status: project_device_status(world, dev, &world.device_states()[dev_idx]),
            });
        }

        for zone in &world.compiled().formations {
            if zone.base_idx != base_idx {
                continue;
            }
            let Some(theoretical) = theoretical_layers(zone).formation_state() else {
                continue;
            };
            formations.push(FormationFrame {
                rect: zone.rect,
                theoretical: formation_state_frame(theoretical),
                actual: active_layers(world, zone)
                    .formation_state()
                    .map(formation_state_frame),
                belt_cell_count: zone.belt_cells.len().min(u16::MAX as usize) as u16,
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
        power_outage: world.power_outage(),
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
    recent_channels: &RecentChannels,
    recent_activations: &RecentActivations,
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

    let mut channels: Vec<ChannelProgressFrame> = st
        .channels
        .iter()
        .map(|ch| ChannelProgressFrame {
            recipe: ch.recipe,
            remaining_ticks: ch.remaining_ticks,
            total_ticks: recipe_total_ticks(ch.recipe),
            blocked: ch.remaining_ticks == 0,
            stale: false,
        })
        .collect();
    channels.extend(project_emitter_channels(dev, st));

    if let Some(recent) = recent_channels.for_device(dev_idx) {
        for record in recent.values() {
            if channels.iter().any(|ch| ch.recipe == record.recipe) {
                continue;
            }
            if world.tick().saturating_sub(record.last_active_tick) >= RECENT_CHANNEL_TTL_TICKS {
                continue;
            }
            channels.push(ChannelProgressFrame {
                recipe: record.recipe,
                remaining_ticks: record.remaining_ticks,
                total_ticks: recipe_total_ticks(record.recipe),
                blocked: record.remaining_ticks == 0,
                stale: true,
            });
        }
    }
    sort_channels(&mut channels);

    Some(DeviceRuntimeDetail {
        region,
        zone: zone.to_string(),
        pos: dev.pos,
        kind: dev.kind,
        status: project_device_status(world, dev, st),
        activated: st.is_activated(),
        inputs: project_buffer(&st.inputs),
        outputs: project_buffer(&st.outputs),
        channels,
        environments: project_environments(world, dev),
        activation_speed_per_min: matches!(
            dev.behavior,
            DeviceBehavior::Machine {
                activation: Some(_),
                ..
            } | DeviceBehavior::EnvironmentEmitter { .. }
                | DeviceBehavior::FormationEmitter { .. }
        )
        .then(|| recent_activations.speed_per_min(dev_idx)),
    })
}

/// 将阵列类型与阶数转换为协议帧。
fn formation_state_frame(state: aic_sim::formation::FormationState) -> FormationStateFrame {
    FormationStateFrame {
        kind: state.kind,
        layers: state.layers.min(u8::MAX as usize) as u8,
    }
}

/// 将气体环境发射器与阵列来源设备的激活维持通道投影为运行通道。
fn project_emitter_channels(dev: &CompiledDevice, st: &DeviceState) -> Vec<ChannelProgressFrame> {
    let recipe = match &dev.behavior {
        DeviceBehavior::EnvironmentEmitter {
            maintenance_recipes,
            ..
        } => {
            let Some(current_env) = st.active_environment else {
                return Vec::new();
            };
            maintenance_recipes.iter().copied().find(|&recipe_id| {
                CATALOG.recipe(recipe_id).kind.emitted_environment() == Some(current_env)
            })
        }
        DeviceBehavior::FormationEmitter {
            maintenance_recipes,
            ..
        } => maintenance_recipes
            .iter()
            .copied()
            .find(|&recipe_id| CATALOG.recipe(recipe_id).kind.is_formation_maintenance()),
        _ => return Vec::new(),
    };
    let Some(recipe) = recipe else {
        return Vec::new();
    };
    if st.activation_energy == 0 {
        return Vec::new();
    }
    let total_ticks = recipe_total_ticks(recipe);
    let remaining_ticks = ((st.activation_energy - 1) % total_ticks) + 1;
    vec![ChannelProgressFrame {
        recipe,
        remaining_ticks,
        total_ticks,
        blocked: false,
        stale: false,
    }]
}

/// 候选配方需要的环境，以及当前覆盖发射器是否满足该环境。
///
/// 阵列是独立虚拟设备，不属于设备环境状态，不进入这里。
fn project_environments(world: &SimWorld, dev: &CompiledDevice) -> Vec<DeviceEnvironmentFrame> {
    let DeviceBehavior::Machine {
        candidate_recipes,
        covering_emitters,
        ..
    } = &dev.behavior
    else {
        return Vec::new();
    };
    let mut envs = BTreeMap::new();
    for &recipe_id in candidate_recipes {
        if let Some(environment) = CATALOG.recipe(recipe_id).environment {
            envs.entry(environment.kind).or_insert(false);
        }
    }
    for (env, active) in &mut envs {
        *active = covering_emitters.iter().any(|&emitter_idx| {
            let emitter = &world.device_states()[emitter_idx];
            world.device_can_operate(emitter_idx)
                && emitter.is_activated()
                && emitter.active_environment == Some(*env)
        });
    }
    envs.into_iter()
        .map(|(kind, active)| DeviceEnvironmentFrame { kind, active })
        .collect()
}

/// 返回配方完整周期对应的拍数。
fn recipe_total_ticks(recipe: RecipeId) -> u32 {
    ((CATALOG.recipe(recipe).duration_secs * TICKS_PER_SEC as f64).round() as u32).max(1)
}

/// 按配方定义顺序排列通道，保证跨拍与跨连接顺序稳定。
fn sort_channels(channels: &mut [ChannelProgressFrame]) {
    channels.sort_by_key(|channel| channel.recipe.index());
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

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(recipe: RecipeId, stale: bool) -> ChannelProgressFrame {
        ChannelProgressFrame {
            recipe,
            remaining_ticks: 1,
            total_ticks: 2,
            blocked: false,
            stale,
        }
    }

    #[test]
    fn channels_are_sorted_by_recipe_definition_order() {
        let mut channels = vec![
            channel(RecipeId::RefineSteel, true),
            channel(RecipeId::ExtractAmethystOre, false),
            channel(RecipeId::ExtractOriginiumOre, true),
        ];
        sort_channels(&mut channels);
        assert_eq!(
            channels.iter().map(|ch| ch.recipe).collect::<Vec<_>>(),
            vec![
                RecipeId::ExtractOriginiumOre,
                RecipeId::ExtractAmethystOre,
                RecipeId::RefineSteel,
            ],
            "当前通道与最近通道应统一按配方定义顺序排列"
        );
    }
}
