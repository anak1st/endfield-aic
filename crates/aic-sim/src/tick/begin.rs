//! Phase A：周期资源补给、实时电网校验、暗管传输、冷却刷新、到期配方结算与反应池阻塞清槽。

use std::sync::Arc;

use aic_data::{CATALOG, ItemId, discrete_output_branches};

use crate::compiler::DeviceBehavior;
use crate::ledger::{LedgerEvent, Meter};
use crate::world::{
    CONDUIT_BUFFER_CAP, MAX_COLD_START_BLACKOUT_TICKS, PERIOD_10S_TICKS, PowerMode, SimWorld,
    SlotLimit,
};

/// 执行前置结算：电网校验、资源补给、暗管传输、物流冷却刷新、配方到期结算与反应池阻塞清槽。
///
/// 必须先校验电网再发放周期资源，确保断电终止拍不会在 `tick` 未推进时提前修改仓库与配额。
pub(super) fn tick_begin(world: &mut SimWorld, meter: Meter) {
    refresh_power_grid(world);
    if world.terminated_by_blackout {
        return;
    }
    supply_regional_resources(world, meter);
    transfer_conduits(world, meter);
    refresh_logistics_nodes(world, meter);
    advance_and_settle_devices(world, meter);
    apply_reactor_blockage_auto_clear(world, meter);
}

/// 每 10 秒按精确 `1/6` 整数余数补给地区有限矿/气。
fn supply_regional_resources(world: &mut SimWorld, meter: Meter) {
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
            if added > 0 {
                meter.record(
                    &mut world.metrics,
                    LedgerEvent::MinedIn { item, count: added },
                );
                meter.record(
                    &mut world.metrics,
                    LedgerEvent::Produced { item, count: added },
                );
            }
        } else {
            q.available = (q.available + grant).min(q.per_min);
        }
    }
}

/// 实时刷新全区电网状态（`Strict` 模式下欠电即全区停机，无按比例降速）。
fn refresh_power_grid(world: &mut SimWorld) {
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
        if world.options.stop_on_blackout
            && (!world.compiled.has_connected_thermal_generator
                || world.consecutive_blackout_ticks >= MAX_COLD_START_BLACKOUT_TICKS)
        {
            world.terminated_by_blackout = true;
        }
    } else {
        world.power_outage = false;
        world.consecutive_blackout_ticks = 0;
    }
}

/// 执行边界外部暗管出口供料与基地内部暗管配对传输。
fn transfer_conduits(world: &mut SimWorld, meter: Meter) {
    let compiled = Arc::clone(&world.compiled);
    for (dev_idx, dev) in compiled.devices.iter().enumerate() {
        if let DeviceBehavior::ConduitOutlet { source: Some(item) } = dev.behavior {
            let max_in = dev.ports.len() as u32;
            let current = world.devices[dev_idx].inputs.count(item);
            let want = max_in.min(CONDUIT_BUFFER_CAP.saturating_sub(current));
            if want == 0
                || !world.devices[dev_idx].inputs.can_add(
                    item,
                    1,
                    CONDUIT_BUFFER_CAP,
                    SlotLimit::single(),
                )
            {
                continue;
            }
            let granted = take_external_resource(world, item, want);
            if granted > 0 {
                let added = world.devices[dev_idx].inputs.try_add(
                    item,
                    granted,
                    CONDUIT_BUFFER_CAP,
                    SlotLimit::single(),
                );
                debug_assert!(added, "外部供料已预检容量却写入失败");
                if added {
                    let count = u64::from(granted);
                    meter.record(&mut world.metrics, LedgerEvent::ExternalIn { item, count });
                    meter.record(&mut world.metrics, LedgerEvent::Produced { item, count });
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
                    c > 0
                        && world.devices[link.outlet_device].inputs.can_add(
                            it,
                            1,
                            CONDUIT_BUFFER_CAP,
                            SlotLimit::single(),
                        )
                })
                .map(|&(it, _)| it);
            let Some(item) = candidate else { break };
            if world.devices[link.outlet_device].inputs.try_add(
                item,
                1,
                CONDUIT_BUFFER_CAP,
                SlotLimit::single(),
            ) {
                world.devices[link.inlet_device].inputs.remove(item, 1);
                moved += 1;
            } else {
                break;
            }
        }
    }
}

/// 刷新全量物流格槽冷却、准入口 10s 限流窗与边界外部供料准入口。
fn refresh_logistics_nodes(world: &mut SimWorld, meter: Meter) {
    for cell in &mut world.cells {
        cell.cooldown = cell.cooldown.saturating_sub(1);
    }
    let refresh_window = world.tick.is_multiple_of(PERIOD_10S_TICKS);
    let compiled = Arc::clone(&world.compiled);
    for (nid, cnode) in compiled.nodes.iter().enumerate() {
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
                    meter.record(
                        &mut world.metrics,
                        LedgerEvent::ExternalIn {
                            item: src_item,
                            count: 1,
                        },
                    );
                    meter.record(
                        &mut world.metrics,
                        LedgerEvent::Produced {
                            item: src_item,
                            count: 1,
                        },
                    );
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
fn advance_and_settle_devices(world: &mut SimWorld, meter: Meter) {
    for dev_idx in 0..world.compiled.devices.len() {
        let can_operate = world.device_can_operate(dev_idx);
        let st = &mut world.devices[dev_idx];
        for cd in &mut st.port_cooldowns {
            *cd = cd.saturating_sub(1);
        }
        if !st.activation_channels.is_empty() {
            for rem in &mut st.activation_channels {
                *rem = rem.saturating_sub(1);
            }
            st.activation_channels.retain(|&rem| rem > 0);
            if st.activation_channels.is_empty() {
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
        if any_working {
            meter.record(
                &mut world.metrics,
                LedgerEvent::DeviceWorking { device: dev_idx },
            );
        } else if any_blocked {
            meter.record(
                &mut world.metrics,
                LedgerEvent::DeviceBlocked { device: dev_idx },
            );
        }

        let dev = &world.compiled.devices[dev_idx];
        let mut i = 0;
        while i < st.channels.len() {
            if st.channels[i].remaining_ticks > 0 {
                i += 1;
                continue;
            }
            let recipe = CATALOG.recipe(st.channels[i].recipe);
            let resolved_outputs = st.channels[i]
                .output_branch
                .and_then(|idx| discrete_output_branches(recipe.id).get(idx as usize))
                .map_or(recipe.outputs, |b| b.outputs);
            match &dev.behavior {
                DeviceBehavior::Machine {
                    slot_cap,
                    output_slots,
                    ..
                } => {
                    let outputs: Vec<(ItemId, u32)> = resolved_outputs
                        .iter()
                        .map(|o| (o.item, o.amount.round() as u32))
                        .collect();
                    let can_fit = st.outputs.can_add_all(&outputs, *slot_cap, *output_slots);
                    if can_fit {
                        for &(item, amt) in &outputs {
                            if amt == 0 {
                                continue;
                            }
                            let added = st.outputs.try_add(item, amt, *slot_cap, *output_slots);
                            debug_assert!(added, "机器产物已预检槽位却写入失败");
                            if added {
                                meter.record(
                                    &mut world.metrics,
                                    LedgerEvent::Produced {
                                        item,
                                        count: u64::from(amt),
                                    },
                                );
                            }
                        }
                        st.channels.remove(i);
                        meter.record(
                            &mut world.metrics,
                            LedgerEvent::DeviceCycleCompleted { device: dev_idx },
                        );
                    } else {
                        i += 1;
                    }
                }
                DeviceBehavior::Reactor {
                    slot_cap,
                    shared_slots,
                    ..
                } => {
                    let outputs: Vec<(ItemId, u32)> = resolved_outputs
                        .iter()
                        .map(|o| (o.item, o.amount.round() as u32))
                        .collect();
                    let limit = SlotLimit::Shared(*shared_slots);
                    let can_fit = st.inputs.can_add_all(&outputs, *slot_cap, limit);
                    if can_fit {
                        for &(item, amt) in &outputs {
                            if amt == 0 {
                                continue;
                            }
                            let added = st.inputs.try_add(item, amt, *slot_cap, limit);
                            debug_assert!(added, "反应釜产物已预检槽位却写入失败");
                            if added {
                                meter.record(
                                    &mut world.metrics,
                                    LedgerEvent::Produced {
                                        item,
                                        count: u64::from(amt),
                                    },
                                );
                            }
                        }
                        st.channels.remove(i);
                        meter.record(
                            &mut world.metrics,
                            LedgerEvent::DeviceCycleCompleted { device: dev_idx },
                        );
                    } else {
                        i += 1;
                    }
                }
                DeviceBehavior::ThermalGenerator { .. } => {
                    st.channels.remove(i);
                    meter.record(
                        &mut world.metrics,
                        LedgerEvent::DeviceCycleCompleted { device: dev_idx },
                    );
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
fn apply_reactor_blockage_auto_clear(world: &mut SimWorld, meter: Meter) {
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
            if meter.is_enabled() {
                let is_recipe_output = candidate_recipes
                    .iter()
                    .any(|&rid| CATALOG.recipe(rid).outputs.iter().any(|o| o.item == it));
                if !is_recipe_output {
                    meter.record(
                        &mut world.metrics,
                        LedgerEvent::Consumed {
                            item: it,
                            count: u64::from(cnt),
                        },
                    );
                }
            }
        }
        meter.record(
            &mut world.metrics,
            LedgerEvent::DeviceOverflowCleared {
                device: dev_idx,
                count: total_cleared,
            },
        );
    }
}

/// 从地区外部资源配额池取出最多 `want` 件（无限资源直接全额放行）。
fn take_external_resource(world: &mut SimWorld, item: ItemId, want: u32) -> u32 {
    let idx = item.index();
    let q = &mut world.quotas[idx];
    if !q.is_limited {
        return want;
    }
    let grant = (want as u64).min(q.available);
    q.available -= grant;
    grant as u32
}
