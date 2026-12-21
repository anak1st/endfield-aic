//! Phase A：实时电网校验、周期资源补给、暗管传输、冷却刷新、配方推进结算与反应池阻塞清槽。

use std::sync::Arc;

use aic_data::{CATALOG, ItemId};

use crate::compiler::DeviceBehavior;
use crate::ledger::{LedgerEvent, Meter};
use crate::world::{
    MAX_COLD_START_BLACKOUT_TICKS, PERIOD_10S_TICKS, PowerMode, SimWorld, SlotLimit,
    activation_drain_per_tick,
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
    refresh_logistics_nodes(world);
    supply_external_sources(world, meter);
    transfer_conduits(world);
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
        if CATALOG.item(item).matter.is_solid() {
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
            let rejected = grant.saturating_sub(added);
            if rejected > 0 {
                meter.record(
                    &mut world.metrics,
                    LedgerEvent::WarehouseFullRejected {
                        item,
                        count: rejected,
                    },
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

/// 外部供源拉取目标（单件请求单位，用于有限资源供不应求时的公平随机竞争）。
#[derive(Clone, Copy)]
enum ExternalSupplyTarget {
    /// 未配对暗管出口设备索引与单槽容量上限。
    ConduitOutlet { dev_idx: usize, capacity: u32 },
    /// 贴边外部供料准入口节点索引。
    AdmissionNode { nid: usize },
}

/// 统一执行暗管出口与贴边准入口的外部供料：
/// - 无限资源直接全额满足；
/// - 有限资源（如息壤气、惰气）在本拍总需求不超过剩余配额时直接全额满足（零随机消耗）；
/// - 一旦供不应求，按世界可复现 RNG 对竞争同一资源的单件请求洗牌后依次发放，避免末尾入口被饿死。
fn supply_external_sources(world: &mut SimWorld, meter: Meter) {
    let compiled = Arc::clone(&world.compiled);
    let mut limited_requests: Vec<(ItemId, ExternalSupplyTarget)> = Vec::new();

    for (dev_idx, dev) in compiled.devices.iter().enumerate() {
        let DeviceBehavior::ConduitOutlet {
            source: Some(item),
            capacity,
        } = dev.behavior
        else {
            continue;
        };
        let max_in = dev.ports.len() as u32;
        let current = world.devices[dev_idx].inputs.count(item);
        let want = max_in.min(capacity.saturating_sub(current));
        if want == 0
            || !world.devices[dev_idx]
                .inputs
                .can_add(item, 1, capacity, SlotLimit::single())
        {
            continue;
        }
        if !world.quotas[item.index()].is_limited {
            grant_to_conduit_outlet(world, dev_idx, item, want, capacity, meter);
        } else {
            for _ in 0..want {
                limited_requests.push((
                    item,
                    ExternalSupplyTarget::ConduitOutlet { dev_idx, capacity },
                ));
            }
        }
    }

    for (nid, cnode) in compiled.nodes.iter().enumerate() {
        let Some(src_item) = cnode.external_source else {
            continue;
        };
        let head = cnode.cell_offset;
        if world.cells[head].item.is_some() {
            continue;
        }
        let within_rate = cnode.rate_limit_per_min.is_none() || world.nodes[nid].window_quota > 0;
        let within_limit = cnode
            .total_limit
            .is_none_or(|lim| world.nodes[nid].total_passed < lim);
        if !within_rate || !within_limit {
            continue;
        }
        if !world.quotas[src_item.index()].is_limited {
            grant_to_admission_node(world, &compiled, nid, src_item, meter);
        } else {
            limited_requests.push((src_item, ExternalSupplyTarget::AdmissionNode { nid }));
        }
    }

    if limited_requests.is_empty() {
        return;
    }

    // 仅在存在“总请求量大于剩余配额”的真实竞争物品时才对请求洗牌，非竞争场景不消耗 RNG。
    let mut demand_by_item = [0u64; ItemId::COUNT];
    for &(item, _) in &limited_requests {
        demand_by_item[item.index()] += 1;
    }
    let has_contention = limited_requests
        .iter()
        .any(|&(item, _)| demand_by_item[item.index()] > world.quotas[item.index()].available);
    if has_contention {
        for i in (1..limited_requests.len()).rev() {
            let j = world.next_weighted_roll((i + 1) as u32) as usize;
            limited_requests.swap(i, j);
        }
    }

    for (item, target) in limited_requests {
        if take_external_resource(world, item, 1) == 0 {
            continue;
        }
        match target {
            ExternalSupplyTarget::ConduitOutlet { dev_idx, capacity } => {
                grant_to_conduit_outlet(world, dev_idx, item, 1, capacity, meter);
            }
            ExternalSupplyTarget::AdmissionNode { nid } => {
                grant_to_admission_node(world, &compiled, nid, item, meter);
            }
        }
    }
}

/// 将已获批的外部供料写入暗管出口缓存并记账。
fn grant_to_conduit_outlet(
    world: &mut SimWorld,
    dev_idx: usize,
    item: ItemId,
    granted: u32,
    capacity: u32,
    meter: Meter,
) {
    let added = world.devices[dev_idx]
        .inputs
        .try_add(item, granted, capacity, SlotLimit::single());
    debug_assert!(added, "外部供料已预检容量却写入失败");
    if added {
        let count = u64::from(granted);
        meter.record(&mut world.metrics, LedgerEvent::ExternalIn { item, count });
        meter.record(&mut world.metrics, LedgerEvent::Produced { item, count });
    }
}

/// 将已获批的 1 件外部供料写入贴边准入口首格并扣减窗口/定量计数。
fn grant_to_admission_node(
    world: &mut SimWorld,
    compiled: &crate::compiler::CompiledRegion,
    nid: usize,
    src_item: ItemId,
    meter: Meter,
) {
    let cnode = &compiled.nodes[nid];
    let head = cnode.cell_offset;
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

/// 执行基地内部暗管配对传输。
fn transfer_conduits(world: &mut SimWorld) {
    for link in &world.compiled.conduit_links {
        let outlet_cap = match world.compiled.devices[link.outlet_device].behavior {
            DeviceBehavior::ConduitOutlet { capacity, .. } => capacity,
            _ => continue,
        };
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
                            outlet_cap,
                            SlotLimit::single(),
                        )
                })
                .map(|&(it, _)| it);
            let Some(item) = candidate else { break };
            if world.devices[link.outlet_device].inputs.try_add(
                item,
                1,
                outlet_cap,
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

/// 刷新全量物流格槽冷却与准入口 10s 限流窗配额。
fn refresh_logistics_nodes(world: &mut SimWorld) {
    for cell in &mut world.cells {
        cell.cooldown = cell.cooldown.saturating_sub(1);
    }
    let refresh_window = world.tick.is_multiple_of(PERIOD_10S_TICKS);
    if !refresh_window {
        return;
    }
    let compiled = Arc::clone(&world.compiled);
    for (nid, cnode) in compiled.nodes.iter().enumerate() {
        if let Some(rate) = cnode.rate_limit_per_min {
            let st = &mut world.nodes[nid];
            let total = st.window_rem + rate;
            st.window_quota = total / 6;
            st.window_rem = total % 6;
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
        if st.activation_energy > 0 {
            let drain = activation_drain_per_tick(st.activation_energy);
            st.activation_energy = st.activation_energy.saturating_sub(drain);
            if st.activation_energy == 0 {
                st.active_environment = None;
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

        settle_ready_channels(world, dev_idx, meter);
    }
}

/// 结算指定设备上全部已完成（`remaining_ticks == 0`）的配方通道。
///
/// 输出槽空间足够时写入产物并释放通道；若输出槽暂满则保留通道等待物流腾出空间。
pub(super) fn settle_ready_channels(world: &mut SimWorld, dev_idx: usize, meter: Meter) {
    let dev = &world.compiled.devices[dev_idx];
    let st = &mut world.devices[dev_idx];
    let mut i = 0;
    while i < st.channels.len() {
        if st.channels[i].remaining_ticks > 0 {
            i += 1;
            continue;
        }
        let recipe = CATALOG.recipe(st.channels[i].recipe);
        let resolved_outputs = st.channels[i]
            .outcome_index
            .and_then(|idx| recipe.outputs.get(idx as usize))
            .or_else(|| recipe.outputs.first())
            .map_or(&[][..], |outcome| outcome.outputs);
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

/// 反应池通用复数配方阻塞自动清槽机制（输出阻塞通道数达阈值时清空共享缓冲槽）。
///
/// 在 Phase A 末尾、Phase B 物流搬运之前执行，同拍新送入的物料不会被本次清槽误清。
///
/// 清槽统计规则：被清掉的每件物品都作为销毁计入 `consumed`；配方产物此前已计入
/// `produced`，两者同时存在才能如实反映“产出后又被销毁”。`overflow_cleared`
/// 只额外记录该设备的清槽件数，供诊断清槽频率，不替代按物品的消耗计量。
pub(super) fn apply_reactor_blockage_auto_clear(world: &mut SimWorld, meter: Meter) {
    for dev_idx in 0..world.compiled.devices.len() {
        let DeviceBehavior::Reactor {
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
            meter.record(
                &mut world.metrics,
                LedgerEvent::Consumed {
                    item: it,
                    count: u64::from(cnt),
                },
            );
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
