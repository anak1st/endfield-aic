//! Phase A：周期资源补给、实时电网校验、暗管传输、冷却刷新、到期配方结算与反应池阻塞清槽。

use aic_data::{CATALOG, ItemId};

use crate::compiler::DeviceBehavior;
use crate::world::{
    CONDUIT_BUFFER_CAP, MAX_COLD_START_BLACKOUT_TICKS, PERIOD_10S_TICKS, PowerMode, SimWorld,
};

/// 执行前置结算：资源补给、电网状态校验、暗管传输、物流冷却刷新、配方到期结算与反应池阻塞清槽。
pub(super) fn tick_begin(world: &mut SimWorld<'_>) {
    let measure = world.in_measure_window();

    supply_regional_resources(world, measure);
    refresh_power_grid(world);
    if world.terminated_by_blackout {
        return;
    }
    transfer_conduits(world, measure);
    refresh_logistics_nodes(world, measure);
    advance_and_settle_devices(world, measure);
    apply_reactor_blockage_auto_clear(world, measure);
}

/// 每 10 秒按精确 `1/6` 整数余数补给地区有限矿/气。
fn supply_regional_resources(world: &mut SimWorld<'_>, measure: bool) {
    if !world.tick.is_multiple_of(PERIOD_10S_TICKS) {
        return;
    }
    for &item in ItemId::ALL {
        let idx = item.index();
        let q = &mut world.quotas[idx];
        if !q.is_limited || q.per_min == 0 {
            continue;
        }
        let total = q.sixth_remainder + q.per_min;
        let grant = total / 6;
        q.sixth_remainder = total % 6;
        if grant == 0 {
            continue;
        }
        if CATALOG.item(item).form.is_solid() {
            let space = world.warehouse_cap.saturating_sub(world.warehouse[idx]);
            let added = grant.min(space);
            world.warehouse[idx] += added;
            if measure {
                world.metrics.mined_in[idx] += added;
                world.metrics.produced[idx] += added;
            }
        } else {
            q.available = (q.available + grant).min(q.per_min);
        }
    }
}

/// 实时刷新全区电网状态（`Strict` 模式下欠电即全区停机，无按比例降速）。
fn refresh_power_grid(world: &mut SimWorld<'_>) {
    if world.options.power_mode != PowerMode::Strict {
        world.power_outage = false;
        world.consecutive_blackout_ticks = 0;
        return;
    }
    let power_gen = world.current_power_generation();
    let demand = world.total_power_demand();
    if power_gen < demand {
        world.power_outage = true;
        world.consecutive_blackout_ticks += 1;
        if !world.compiled.has_connected_thermal_generator
            || world.consecutive_blackout_ticks >= MAX_COLD_START_BLACKOUT_TICKS
        {
            world.terminated_by_blackout = true;
        }
    } else {
        world.power_outage = false;
        world.consecutive_blackout_ticks = 0;
    }
}

/// 执行边界外部暗管出口供料与基地内部暗管配对传输。
fn transfer_conduits(world: &mut SimWorld<'_>, measure: bool) {
    for (dev_idx, dev) in world.compiled.devices.iter().enumerate() {
        if let DeviceBehavior::ConduitOutlet { source: Some(item) } = dev.behavior {
            let max_in = dev.ports.len() as u32;
            let current = world.devices[dev_idx].inputs.count(item);
            let want = max_in.min(CONDUIT_BUFFER_CAP.saturating_sub(current));
            if want == 0 {
                continue;
            }
            let granted = take_external_resource(world, item, want);
            if granted > 0 {
                world.devices[dev_idx]
                    .inputs
                    .try_add(item, granted, CONDUIT_BUFFER_CAP, 4);
                if measure {
                    let idx = item.index();
                    world.metrics.external_in[idx] += granted as u64;
                    world.metrics.produced[idx] += granted as u64;
                }
            }
        }
    }

    for link in &world.compiled.conduit_links {
        let mut moved = 0u32;
        while moved < link.max_per_tick {
            let candidate = world.devices[link.inlet_device]
                .inputs
                .slots
                .iter()
                .find(|&&(it, c)| {
                    c > 0 && world.devices[link.outlet_device].inputs.count(it) < CONDUIT_BUFFER_CAP
                })
                .map(|&(it, _)| it);
            let Some(item) = candidate else { break };
            world.devices[link.inlet_device].inputs.remove(item, 1);
            world.devices[link.outlet_device]
                .inputs
                .try_add(item, 1, CONDUIT_BUFFER_CAP, 8);
            moved += 1;
        }
    }
}

/// 刷新全量物流格槽冷却、准入口 10s 限流窗与边界外部供料准入口。
fn refresh_logistics_nodes(world: &mut SimWorld<'_>, measure: bool) {
    for cell in &mut world.cells {
        cell.cooldown = cell.cooldown.saturating_sub(1);
    }
    let refresh_window = world.tick.is_multiple_of(PERIOD_10S_TICKS);
    for (nid, cnode) in world.compiled.nodes.iter().enumerate() {
        if refresh_window && let Some(rate) = cnode.rate_limit_per_min {
            let st = &mut world.nodes[nid];
            let total = st.window_rem + rate;
            st.window_quota = total / 6;
            st.window_rem = total % 6;
        }
        if let Some(src_item) = cnode.external_source {
            let head = cnode.cell_offset;
            if world.cells[head].item.is_none() {
                let within_rate =
                    cnode.rate_limit_per_min.is_none() || world.nodes[nid].window_quota > 0;
                let within_limit = cnode
                    .total_limit
                    .is_none_or(|lim| world.nodes[nid].total_passed < lim);
                if within_rate && within_limit && take_external_resource(world, src_item, 1) == 1 {
                    world.cells[head].item = Some(src_item);
                    world.cells[head].cooldown = 0;
                    let st = &mut world.nodes[nid];
                    if cnode.rate_limit_per_min.is_some() {
                        st.window_quota -= 1;
                    }
                    if cnode.total_limit.is_some() {
                        st.total_passed = st.total_passed.saturating_add(1);
                    }
                    if measure {
                        let idx = src_item.index();
                        world.metrics.external_in[idx] += 1;
                        world.metrics.produced[idx] += 1;
                    }
                }
            }
        }
    }
}

/// 刷新设备端口冷却、激活倒计时，并推进与结算所有到期配方通道。
///
/// 关键约束：
/// - 端口冷却与激活倒计时每拍均推进（即便设备停电或关闭）；
/// - 配方加工倒计时与到期出料仅在 `device_can_operate` 为真时执行；
/// - 输出缓存放不下完整单周期产物时，通道保留 `remaining_ticks == 0` 计入输出阻塞。
fn advance_and_settle_devices(world: &mut SimWorld<'_>, measure: bool) {
    for dev_idx in 0..world.compiled.devices.len() {
        let can_operate = world.device_can_operate(dev_idx);
        let st = &mut world.devices[dev_idx];
        for cd in &mut st.port_cooldowns {
            *cd = cd.saturating_sub(1);
        }
        if st.active_ticks > 0 {
            st.active_ticks -= 1;
            if st.active_ticks == 0 {
                st.active_emission = None;
            }
        }

        if st.channels.is_empty() || !can_operate {
            continue;
        }

        let mut any_working = false;
        let mut any_blocked = false;
        for ch in &mut st.channels {
            if ch.remaining_ticks > 0 {
                ch.remaining_ticks -= 1;
                any_working = true;
            } else {
                any_blocked = true;
            }
        }
        if measure {
            let dm = &mut world.metrics.devices[dev_idx];
            if any_working {
                dm.working_ticks += 1;
            } else if any_blocked {
                dm.blocked_ticks += 1;
            }
        }

        let dev = &world.compiled.devices[dev_idx];
        let mut i = 0;
        while i < st.channels.len() {
            if st.channels[i].remaining_ticks > 0 {
                i += 1;
                continue;
            }
            let recipe = CATALOG.recipe(st.channels[i].recipe);
            match &dev.behavior {
                DeviceBehavior::Machine {
                    slot_cap,
                    max_output_slots,
                    ..
                } => {
                    let can_fit = recipe.outputs.iter().all(|o| {
                        let amt = o.amount.round() as u32;
                        st.outputs.count(o.item) + amt <= *slot_cap
                    });
                    if can_fit {
                        for o in recipe.outputs {
                            let amt = o.amount.round() as u32;
                            st.outputs
                                .try_add(o.item, amt, *slot_cap, *max_output_slots);
                            if measure {
                                world.metrics.produced[o.item.index()] += amt as u64;
                            }
                        }
                        st.channels.remove(i);
                        if measure {
                            world.metrics.devices[dev_idx].completed_cycles += 1;
                        }
                    } else {
                        i += 1;
                    }
                }
                DeviceBehavior::Reactor {
                    slot_cap,
                    max_channels,
                    ..
                } => {
                    let can_fit = recipe.outputs.iter().all(|o| {
                        let amt = o.amount.round() as u32;
                        st.inputs.count(o.item) + amt <= *slot_cap
                            && (st.inputs.count(o.item) > 0
                                || st.inputs.slots.len() < *max_channels)
                    });
                    if can_fit {
                        for o in recipe.outputs {
                            let amt = o.amount.round() as u32;
                            st.inputs.try_add(o.item, amt, *slot_cap, *max_channels);
                            if measure {
                                world.metrics.produced[o.item.index()] += amt as u64;
                            }
                        }
                        st.channels.remove(i);
                        if measure {
                            world.metrics.devices[dev_idx].completed_cycles += 1;
                        }
                    } else {
                        i += 1;
                    }
                }
                DeviceBehavior::ThermalGenerator { .. } => {
                    st.channels.remove(i);
                    if measure {
                        world.metrics.devices[dev_idx].completed_cycles += 1;
                    }
                }
                _ => {
                    st.channels.remove(i);
                }
            }
        }
    }
}

/// 反应池通用复数配方阻塞自动清槽机制（输出阻塞通道数达阈值时清空共享缓冲槽）。
///
/// 清槽统计口径：
/// - 配方自身产物在产出时已被记为 `produced`，清槽不重复扣为原料消耗；
/// - 通过传送带送入共享槽的非配方固态物品被清槽后计入 `consumed`，准确反映净消耗。
fn apply_reactor_blockage_auto_clear(world: &mut SimWorld<'_>, measure: bool) {
    for dev_idx in 0..world.compiled.devices.len() {
        let DeviceBehavior::Reactor {
            candidate_recipes,
            auto_clear_blocked_channels: Some(threshold),
            ..
        } = &world.compiled.devices[dev_idx].behavior
        else {
            continue;
        };
        let blocked_count = world.devices[dev_idx]
            .channels
            .iter()
            .filter(|ch| ch.remaining_ticks == 0)
            .count();
        if blocked_count < *threshold {
            continue;
        }
        let cleared = std::mem::take(&mut world.devices[dev_idx].inputs.slots);
        let mut total_cleared = 0u64;
        for (it, cnt) in cleared {
            total_cleared += cnt as u64;
            if measure {
                let is_recipe_output = candidate_recipes
                    .iter()
                    .any(|&rid| CATALOG.recipe(rid).outputs.iter().any(|o| o.item == it));
                if !is_recipe_output {
                    world.metrics.consumed[it.index()] += cnt as u64;
                }
            }
        }
        if measure {
            world.metrics.devices[dev_idx].overflow_cleared += total_cleared;
        }
    }
}

/// 从地区外部资源配额池取出最多 `want` 件（无限资源直接全额放行）。
fn take_external_resource(world: &mut SimWorld<'_>, item: ItemId, want: u32) -> u32 {
    let idx = item.index();
    let q = &mut world.quotas[idx];
    if !q.is_limited {
        return want;
    }
    let grant = (want as u64).min(q.available);
    q.available -= grant;
    grant as u32
}
