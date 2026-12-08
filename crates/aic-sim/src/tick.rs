//! 2Hz 固定步长两阶段离散推演引擎。
//!
//! 每个 tick（0.5s）分为三步：
//! 1. `tick_begin`：10s 周期有限资源补给、外圈供料注入、内部暗管传输、冷却与准入令牌刷新、配方进度推进与完工结算；
//! 2. `tick_transfer`：高优汇流仲裁、设备出料与物流节点推进（含分流轮询/背压溢出、桥接器双独立通道、准入口过滤限流）；
//! 3. `tick_finish`：激活通道续期、空转设备锁料开机、10s 周期协议储存箱提交与 5×5 明/晦/衡阵列原地转化。

use aic_data::{
    CATALOG, EnvironmentKind, ItemId, ItemMatter, PortFlow, PortKind, ProjectionKind, RecipeDef,
};

use crate::compiler::{
    ChannelKind, DeviceBehavior, Endpoint, FormationMode, LogisticsNodeKind,
};
use crate::world::{
    ActiveChannel, CONDUIT_BUFFER_CAP, FullWarehousePolicy, MACHINE_SLOT_CAP, PERIOD_10S_TICKS,
    STASH_ITEM_CAP, STASH_UPLOAD_PERIOD_TICKS, SimWorld,
};

/// 推进一个离散 tick（0.5 秒）。
pub fn tick_step(world: &mut SimWorld<'_>) {
    // 刚进入稳态统计窗口时重置累计指标并记录总仓基线
    if world.tick == world.warmup_ticks {
        world.metrics.reset();
        for d in &mut world.devices {
            d.working_ticks = 0;
            d.blocked_ticks = 0;
            d.completed_cycles = 0;
            d.overflow_cleared = 0;
        }
        world.warehouse_at_warmup.clone_from(&world.warehouse);
    }

    tick_begin(world);
    tick_transfer(world);
    tick_finish(world);

    if world.in_measure_window() {
        world.metrics.ticks += 1;
        world.metrics.total_power_gen_ticks += world.current_power_generation() as u64;
    }
    world.tick += 1;
}

/// Phase A：周期供给、暗管传输、冷却/限流刷新与配方结算。
fn tick_begin(world: &mut SimWorld<'_>) {
    let measure = world.in_measure_window();

    // 1. 每 10 秒按精确 1/6 整数余数补给地区有限矿/气
    if world.tick.is_multiple_of(PERIOD_10S_TICKS) {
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
            if CATALOG.item(item).matter == ItemMatter::Solid {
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

    // 2. 外部边界流体/气体注入（未配对暗管出口）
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

    // 3. 基地内部暗管配对传输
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

    // 4. 刷新物流节点冷却与准入口 10s 限流窗口，并处理边界外部供料准入口
    let refresh_window = world.tick.is_multiple_of(PERIOD_10S_TICKS);
    for (nid, cnode) in world.compiled.nodes.iter().enumerate() {
        let st = &mut world.nodes[nid];
        st.cooldown = st.cooldown.saturating_sub(1);
        if refresh_window
            && let Some(rate) = cnode.rate_limit_per_min
        {
            let total = st.window_rem + rate;
            st.window_quota = total / 6;
            st.window_rem = total % 6;
        }
        if let Some(src_item) = cnode.external_source
            && world.nodes[nid].item.is_none()
        {
            let within_rate =
                cnode.rate_limit_per_min.is_none() || world.nodes[nid].window_quota > 0;
            let within_limit =
                cnode.total_limit.is_none_or(|lim| world.nodes[nid].total_passed < lim);
            if within_rate && within_limit && take_external_resource(world, src_item, 1) == 1 {
                let st = &mut world.nodes[nid];
                st.item = Some(src_item);
                st.cooldown = 0;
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

    // 5. 刷新设备端口冷却、激活计时，推进并结算到期配方
    for (dev_idx, dev) in world.compiled.devices.iter().enumerate() {
        let st = &mut world.devices[dev_idx];
        for cd in &mut st.port_cooldowns {
            *cd = cd.saturating_sub(1);
        }
        if st.active_ticks > 0 {
            st.active_ticks -= 1;
            if st.active_ticks == 0 {
                st.active_gas = None;
            }
        }

        if st.channels.is_empty() {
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
            if any_working {
                st.working_ticks += 1;
            } else if any_blocked {
                st.blocked_ticks += 1;
            }
        }

        // 结算已到期的通道
        let mut i = 0;
        while i < st.channels.len() {
            if st.channels[i].remaining_ticks > 0 {
                i += 1;
                continue;
            }
            let recipe = CATALOG.recipe(st.channels[i].recipe);
            match &dev.behavior {
                DeviceBehavior::Production { .. } => {
                    let can_fit = recipe.outputs.iter().all(|o| {
                        let amt = o.amount.round() as u32;
                        st.outputs.count(o.item) + amt <= MACHINE_SLOT_CAP
                    });
                    if can_fit {
                        for o in recipe.outputs {
                            let amt = o.amount.round() as u32;
                            st.outputs.try_add(o.item, amt, MACHINE_SLOT_CAP, 8);
                            if measure {
                                world.metrics.produced[o.item.index()] += amt as u64;
                            }
                        }
                        st.channels.remove(i);
                        if measure {
                            st.completed_cycles += 1;
                        }
                    } else {
                        i += 1;
                    }
                }
                DeviceBehavior::Crucible {
                    auto_clear,
                    has_connected_output,
                    ..
                } => {
                    let can_fit = recipe.outputs.iter().all(|o| {
                        let amt = o.amount.round() as u32;
                        st.inputs.count(o.item) + amt <= MACHINE_SLOT_CAP
                    });
                    if can_fit || *auto_clear {
                        for o in recipe.outputs {
                            let amt = o.amount.round() as u32;
                            let dropped = st.inputs.add_clamped(o.item, amt, MACHINE_SLOT_CAP);
                            if measure {
                                world.metrics.produced[o.item.index()] += (amt - dropped) as u64;
                                st.overflow_cleared += dropped as u64;
                            }
                        }
                        // 无输出口的自动清空反应池发生全阻塞清空时，一并销毁池内非本配方原料的堆积固体
                        if !can_fit && *auto_clear && !*has_connected_output {
                            let mut kept = Vec::with_capacity(st.inputs.slots.len());
                            for (it, cnt) in st.inputs.slots.drain(..) {
                                let is_recipe_io = recipe.inputs.iter().any(|x| x.item == it)
                                    || recipe.outputs.iter().any(|x| x.item == it);
                                if is_recipe_io {
                                    kept.push((it, cnt));
                                } else if measure {
                                    world.metrics.consumed[it.index()] += cnt as u64;
                                    st.overflow_cleared += cnt as u64;
                                }
                            }
                            st.inputs.slots = kept;
                        }
                        st.channels.remove(i);
                        if measure {
                            st.completed_cycles += 1;
                        }
                    } else {
                        i += 1;
                    }
                }
                DeviceBehavior::ThermalBank { .. } => {
                    st.channels.remove(i);
                    if measure {
                        st.completed_cycles += 1;
                    }
                }
                _ => {
                    st.channels.remove(i);
                }
            }
        }
    }
}

/// 从地区外部资源配额池取出最多 `want` 件（无限资源如清水/沉积酸直接全额放行）。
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

/// Phase B：全网物流推进（分流轮询、汇流优先级仲裁、桥接双通道与设备口收发）。
fn tick_transfer(world: &mut SimWorld<'_>) {
    let max_passes = match world.options.warehouse_policy {
        FullWarehousePolicy::SinglePassStrict => 1,
        FullWarehousePolicy::OutBeforeIn | FullWarehousePolicy::MultiPassConverge => 12,
    };

    // OutBeforeIn 策略优先拉取所有仓库取货口，先腾出总仓余量
    if world.options.warehouse_policy == FullWarehousePolicy::OutBeforeIn {
        transfer_push_unloaders(world);
    }

    for _pass in 0..max_passes {
        let mut moved = false;

        // 1. 多输入汇流器优先按优先级组 + 轮询游标主动拉料（保证多路汇流公平与高优回流优先）
        for nid in 0..world.compiled.nodes.len() {
            if world.compiled.nodes[nid].kind == LogisticsNodeKind::Converger
                && world.compiled.nodes[nid].inputs.len() > 1
                && transfer_pull_converger(world, nid)
            {
                moved = true;
            }
        }

        // 2. 物流节点向下游推进（倒序有助于长直传送带在单拍内整列无间隙推进）
        for nid in (0..world.compiled.nodes.len()).rev() {
            if transfer_push_node(world, nid) {
                moved = true;
            }
        }

        // 3. 状态设备输出口向下游推送（含生产机、反应池、储存箱、暗管出口、取货口）
        for dev_idx in 0..world.compiled.devices.len() {
            if transfer_push_device(world, dev_idx) {
                moved = true;
            }
        }

        if !moved {
            break;
        }
    }
}

/// 专门执行所有仓库取货口的出货（用于 `OutBeforeIn` 策略首轮先出后进）。
fn transfer_push_unloaders(world: &mut SimWorld<'_>) {
    for dev_idx in 0..world.compiled.devices.len() {
        if matches!(
            world.compiled.devices[dev_idx].behavior,
            DeviceBehavior::WarehouseUnloader { .. }
        ) {
            transfer_push_device(world, dev_idx);
        }
    }
}

/// 多输入汇流器按优先级组降序 + 组内轮询游标从上游拉取 1 件物品。
fn transfer_pull_converger(world: &mut SimWorld<'_>, dst_nid: usize) -> bool {
    if world.nodes[dst_nid].item.is_some() {
        return false;
    }
    let inputs = &world.compiled.nodes[dst_nid].inputs;
    let n = inputs.len();
    if n == 0 {
        return false;
    }
    let cursor = world.nodes[dst_nid].in_cursor % n;

    // 两轮优先级扫描：先高优（>5），再常规（<=5）
    for high_only in [true, false] {
        for offset in 0..n {
            let idx = (cursor + offset) % n;
            let edge = inputs[idx];
            if high_only && edge.priority <= 5 {
                continue;
            }
            if !high_only && edge.priority > 5 {
                continue;
            }
            if transfer_pull_endpoint(world, edge.target, dst_nid) {
                world.nodes[dst_nid].in_cursor = (idx + 1) % n;
                return true;
            }
        }
    }
    false
}

/// 从上游端点拉取 1 件物品进入已空闲的 `dst_nid`（仅用于汇流器主动拉料）。
fn transfer_pull_endpoint(
    world: &mut SimWorld<'_>,
    src: Endpoint,
    dst_nid: usize,
) -> bool {
    let dst_period = world.compiled.nodes[dst_nid].channel.period_ticks();
    match src {
        Endpoint::Node(src_nid) => {
            if world.nodes[src_nid].cooldown > 0 {
                return false;
            }
            let Some(item) = world.nodes[src_nid].item else {
                return false;
            };
            if !node_can_accept(world, dst_nid, item) {
                return false;
            }
            world.nodes[src_nid].item = None;
            node_accept(world, dst_nid, item, dst_period);
            true
        }
        Endpoint::DevicePort { device, port } => {
            if world.devices[device].port_cooldowns[port] > 0 {
                return false;
            }
            let Some(item) = device_output_peek(world, device, port) else {
                return false;
            };
            if !node_can_accept(world, dst_nid, item) {
                return false;
            }
            device_output_take(world, device, port, item);
            node_accept(world, dst_nid, item, dst_period);
            let pkind = world.compiled.devices[device].ports[port].kind;
            world.devices[device].port_cooldowns[port] = port_period_ticks(pkind);
            true
        }
    }
}

/// 物流节点 `src_nid` 尝试将槽内物品推送至其下游边之一（支持分流器轮询与背压溢出）。
fn transfer_push_node(world: &mut SimWorld<'_>, src_nid: usize) -> bool {
    if world.nodes[src_nid].cooldown > 0 {
        return false;
    }
    let Some(item) = world.nodes[src_nid].item else {
        return false;
    };
    let outputs = &world.compiled.nodes[src_nid].outputs;
    let n = outputs.len();
    if n == 0 {
        return false;
    }
    let cursor = world.nodes[src_nid].out_cursor % n;

    for offset in 0..n {
        let idx = (cursor + offset) % n;
        let target = outputs[idx].target;
        // 多输入汇流器由 transfer_pull_converger 统一仲裁，避免被固定顺序抢占
        if let Endpoint::Node(dst_nid) = target
            && world.compiled.nodes[dst_nid].kind == LogisticsNodeKind::Converger
            && world.compiled.nodes[dst_nid].inputs.len() > 1
        {
            continue;
        }
        if deliver_endpoint(world, target, item) {
            world.nodes[src_nid].item = None;
            world.nodes[src_nid].out_cursor = (idx + 1) % n;
            return true;
        }
    }
    false
}

/// 设备 `dev_idx` 的所有输出口尝试向下游推送 1 件物品（多口可同拍并行，单口受传送带/管道周期约束）。
fn transfer_push_device(world: &mut SimWorld<'_>, dev_idx: usize) -> bool {
    if let DeviceBehavior::ProtocolStash {
        damping_priority_ports,
        ..
    } = &world.compiled.devices[dev_idx].behavior
        && !damping_priority_ports.is_empty()
    {
        return transfer_push_damping_stash(world, dev_idx);
    }

    let port_len = world.compiled.devices[dev_idx].ports.len();
    if port_len == 0 {
        return false;
    }
    let mut moved = false;

    for port_idx in 0..port_len {
        let port = &world.compiled.devices[dev_idx].ports[port_idx];
        if port.flow != PortFlow::Output {
            continue;
        }
        let Some(edge) = port.link else { continue };
        if world.devices[dev_idx].port_cooldowns[port_idx] > 0 {
            continue;
        }
        // 若目标是双/三输入汇流器，让汇流器主动仲裁
        if let Endpoint::Node(dst_nid) = edge.target
            && world.compiled.nodes[dst_nid].kind == LogisticsNodeKind::Converger
            && world.compiled.nodes[dst_nid].inputs.len() > 1
        {
            continue;
        }
        let Some(item) = device_output_peek(world, dev_idx, port_idx) else {
            continue;
        };
        if deliver_endpoint(world, edge.target, item) {
            device_output_take(world, dev_idx, port_idx, item);
            world.devices[dev_idx].port_cooldowns[port_idx] = port_period_ticks(port.kind);
            moved = true;
        }
    }
    moved
}

/// 按阻尼优先级推送已触发汇流器优先判断的协议储存箱（箱内无积压时严格溢流，积压后退化）。
fn transfer_push_damping_stash(world: &mut SimWorld<'_>, dev_idx: usize) -> bool {
    let total_items = world.devices[dev_idx].inputs.total_count();
    if total_items == 0 {
        return false;
    }
    let priority_ports = match &world.compiled.devices[dev_idx].behavior {
        DeviceBehavior::ProtocolStash {
            damping_priority_ports,
            ..
        } => damping_priority_ports.clone(),
        _ => return false,
    };
    let strict_overflow = total_items == 1;
    let mut moved = false;

    for port_idx in priority_ports {
        let Some(edge) = world.compiled.devices[dev_idx].ports[port_idx].link else {
            continue;
        };
        let Some(item) = device_output_peek(world, dev_idx, port_idx) else {
            break;
        };
        if world.devices[dev_idx].port_cooldowns[port_idx] > 0 {
            // 高优路线下游未堵塞时等待冷却结束，不误泄向低优溢流口
            if strict_overflow && endpoint_has_space(world, edge.target, item) {
                break;
            }
            continue;
        }
        if deliver_endpoint(world, edge.target, item) {
            device_output_take(world, dev_idx, port_idx, item);
            let pkind = world.compiled.devices[dev_idx].ports[port_idx].kind;
            world.devices[dev_idx].port_cooldowns[port_idx] = port_period_ticks(pkind);
            moved = true;
            if strict_overflow {
                break;
            }
        }
    }
    moved
}

/// 检查目标端点当前是否存在空位（用于冷却期内判断是否发生下游真堵塞）。
fn endpoint_has_space(world: &SimWorld<'_>, target: Endpoint, item: ItemId) -> bool {
    match target {
        Endpoint::Node(nid) => node_can_accept(world, nid, item),
        Endpoint::DevicePort { device, .. } => match world.compiled.devices[device].behavior {
            DeviceBehavior::ProtocolStash { .. } => {
                world.devices[device].inputs.count(item) < STASH_ITEM_CAP
            }
            DeviceBehavior::WarehouseLoader => world.warehouse[item.index()] < world.warehouse_cap,
            _ => true,
        },
    }
}

/// 查看设备指定输出口当前可送出的候选物品（不扣除）。
fn device_output_peek(world: &SimWorld<'_>, dev_idx: usize, port_idx: usize) -> Option<ItemId> {
    let dev = &world.compiled.devices[dev_idx];
    let port = &dev.ports[port_idx];
    let filter = port.item_filter;
    let match_matter = |it: ItemId| -> bool {
        if let Some(f) = filter
            && it != f
        {
            return false;
        }
        let m = CATALOG.item(it).matter;
        match port.kind {
            PortKind::Belt => m == ItemMatter::Solid,
            PortKind::Pipe => matches!(m, ItemMatter::Liquid | ItemMatter::Gas),
        }
    };

    match &dev.behavior {
        DeviceBehavior::WarehouseUnloader { item } => {
            if !dev.disabled && world.warehouse[item.index()] > 0 && match_matter(*item) {
                Some(*item)
            } else {
                None
            }
        }
        DeviceBehavior::Production { .. } => world.devices[dev_idx]
            .outputs
            .slots
            .iter()
            .find(|&&(it, c)| c > 0 && match_matter(it))
            .map(|&(it, _)| it),
        DeviceBehavior::Crucible {
            candidate_recipes, ..
        } => {
            // 反应池/扩容反应池：若端口显式指定了产物过滤，仅放行该物品；否则放行候选配方可产出的匹配态物品
            world.devices[dev_idx]
                .inputs
                .slots
                .iter()
                .find(|&&(it, c)| {
                    if c == 0 || !match_matter(it) {
                        return false;
                    }
                    if filter.is_some() {
                        return true;
                    }
                    candidate_recipes
                        .iter()
                        .any(|&rid| CATALOG.recipe(rid).outputs.iter().any(|o| o.item == it))
                })
                .map(|&(it, _)| it)
        }
        DeviceBehavior::ProtocolStash { .. } | DeviceBehavior::ConduitOutlet { .. } => {
            world.devices[dev_idx]
                .inputs
                .slots
                .iter()
                .find(|&&(it, c)| c > 0 && match_matter(it))
                .map(|&(it, _)| it)
        }
        _ => None,
    }
}

/// 从设备指定输出口实际扣除 1 件物品。
fn device_output_take(world: &mut SimWorld<'_>, dev_idx: usize, _port_idx: usize, item: ItemId) {
    match world.compiled.devices[dev_idx].behavior {
        DeviceBehavior::WarehouseUnloader { .. } => {
            world.warehouse[item.index()] -= 1;
            if world.in_measure_window() {
                world.metrics.warehouse_out[item.index()] += 1;
            }
        }
        DeviceBehavior::Production { .. } => {
            world.devices[dev_idx].outputs.remove(item, 1);
        }
        DeviceBehavior::Crucible { .. }
        | DeviceBehavior::ProtocolStash { .. }
        | DeviceBehavior::ConduitOutlet { .. } => {
            world.devices[dev_idx].inputs.remove(item, 1);
        }
        _ => {}
    }
}

/// 尝试将 1 件物品送入目标端点（物流节点或设备输入口）。
fn deliver_endpoint(world: &mut SimWorld<'_>, target: Endpoint, item: ItemId) -> bool {
    match target {
        Endpoint::Node(nid) => {
            if !node_can_accept(world, nid, item) {
                return false;
            }
            let period = world.compiled.nodes[nid].channel.period_ticks();
            node_accept(world, nid, item, period);
            true
        }
        Endpoint::DevicePort { device, port } => deliver_device(world, device, port, item),
    }
}

fn node_can_accept(world: &SimWorld<'_>, nid: usize, item: ItemId) -> bool {
    let cnode = &world.compiled.nodes[nid];
    let st = &world.nodes[nid];
    if st.item.is_some() {
        return false;
    }
    if let Some(f) = cnode.item_filter
        && item != f
    {
        return false;
    }
    if cnode.rate_limit_per_min.is_some() && st.window_quota == 0 {
        return false;
    }
    if let Some(lim) = cnode.total_limit
        && st.total_passed >= lim
    {
        return false;
    }
    true
}

fn node_accept(world: &mut SimWorld<'_>, nid: usize, item: ItemId, period: u8) {
    let cnode = &world.compiled.nodes[nid];
    let st = &mut world.nodes[nid];
    st.item = Some(item);
    st.cooldown = period;
    if cnode.rate_limit_per_min.is_some() {
        st.window_quota = st.window_quota.saturating_sub(1);
    }
    if cnode.total_limit.is_some() {
        st.total_passed = st.total_passed.saturating_add(1);
    }
}

/// 尝试将 1 件物品送入设备指定输入/激活口。
fn deliver_device(
    world: &mut SimWorld<'_>,
    dev_idx: usize,
    port_idx: usize,
    item: ItemId,
) -> bool {
    let dev = &world.compiled.devices[dev_idx];
    let port = &dev.ports[port_idx];
    if world.devices[dev_idx].port_cooldowns[port_idx] > 0 {
        return false;
    }
    let measure = world.in_measure_window();
    let cd = port_period_ticks(port.kind);

    let accepted = match &dev.behavior {
        DeviceBehavior::WarehouseLoader => {
            if dev.disabled {
                return false;
            }
            let idx = item.index();
            if world.warehouse[idx] < world.warehouse_cap {
                world.warehouse[idx] += 1;
                if measure {
                    world.metrics.warehouse_in[idx] += 1;
                }
                true
            } else {
                if measure {
                    world.metrics.warehouse_full_rejects[idx] += 1;
                }
                false
            }
        }
        DeviceBehavior::RebuildingSupplyPort => {
            if measure {
                world.metrics.rebuilding_delivered[item.index()] += 1;
            }
            true
        }
        DeviceBehavior::ProtocolStash { .. } => {
            world.devices[dev_idx]
                .inputs
                .try_add(item, 1, STASH_ITEM_CAP, 6)
        }
        DeviceBehavior::ConduitInlet { sink } => {
            if *sink {
                if measure {
                    world.metrics.external_sunk[item.index()] += 1;
                }
                true
            } else {
                world.devices[dev_idx]
                    .inputs
                    .try_add(item, 1, CONDUIT_BUFFER_CAP, 8)
            }
        }
        DeviceBehavior::GasDisperser => {
            matches!(item, ItemId::Inergen | ItemId::Acridgen)
                && world.devices[dev_idx]
                    .activation
                    .try_add(item, 1, MACHINE_SLOT_CAP, 2)
        }
        DeviceBehavior::LuminanceForge { .. } => {
            item == ItemId::Xiragen
                && world.devices[dev_idx]
                    .activation
                    .try_add(item, 1, MACHINE_SLOT_CAP, 1)
        }
        DeviceBehavior::ThermalBank { candidate_recipes } => {
            let valid = candidate_recipes
                .iter()
                .any(|&rid| CATALOG.recipe(rid).inputs.iter().any(|i| i.item == item));
            valid
                && world.devices[dev_idx]
                    .inputs
                    .try_add(item, 1, MACHINE_SLOT_CAP, 4)
        }
        DeviceBehavior::Crucible {
            candidate_recipes,
            max_channels,
            auto_clear,
            has_connected_output,
        } => {
            let valid = if *auto_clear && !*has_connected_output {
                let m = CATALOG.item(item).matter;
                match port.kind {
                    PortKind::Belt => m == ItemMatter::Solid,
                    PortKind::Pipe => matches!(m, ItemMatter::Liquid | ItemMatter::Gas),
                }
            } else {
                candidate_recipes
                    .iter()
                    .any(|&rid| CATALOG.recipe(rid).inputs.iter().any(|i| i.item == item))
            };
            valid
                && world.devices[dev_idx]
                    .inputs
                    .try_add(item, 1, MACHINE_SLOT_CAP, *max_channels)
        }
        DeviceBehavior::Production {
            candidate_recipes,
            activation_item,
            ..
        } => {
            if port.flow == PortFlow::ActivationInput {
                *activation_item == Some(item)
                    && world.devices[dev_idx]
                        .activation
                        .try_add(item, 1, MACHINE_SLOT_CAP, 1)
            } else {
                let valid = candidate_recipes
                    .iter()
                    .any(|&rid| CATALOG.recipe(rid).inputs.iter().any(|i| i.item == item));
                valid
                    && world.devices[dev_idx]
                        .inputs
                        .try_add(item, 1, MACHINE_SLOT_CAP, 6)
            }
        }
        _ => false,
    };

    if accepted {
        world.devices[dev_idx].port_cooldowns[port_idx] = cd;
    }
    accepted
}

const fn port_period_ticks(kind: PortKind) -> u8 {
    match kind {
        PortKind::Belt => ChannelKind::Belt.period_ticks(),
        PortKind::Pipe => ChannelKind::Pipe.period_ticks(),
    }
}

/// Phase C：激活通道续期、空转设备开机、10s 协议储存箱提交与 5×5 明/晦/衡阵列原地转化。
fn tick_finish(world: &mut SimWorld<'_>) {
    let measure = world.in_measure_window();

    // 1. 激活通道独立续期（气体散布机、明晦炉、固气/液气转化机每 10s 固定消耗 1 单位）
    for dev_idx in 0..world.compiled.devices.len() {
        let dev = &world.compiled.devices[dev_idx];
        if dev.disabled || (CATALOG.building(dev.kind).power_usage > 0 && !dev.powered) {
            continue;
        }
        if world.devices[dev_idx].active_ticks > 0 {
            continue;
        }
        match &dev.behavior {
            DeviceBehavior::GasDisperser => {
                if let Some(gas) = world.devices[dev_idx]
                    .activation
                    .take_one_matching(|it| matches!(it, ItemId::Inergen | ItemId::Acridgen))
                {
                    world.devices[dev_idx].active_ticks = PERIOD_10S_TICKS as u32;
                    world.devices[dev_idx].active_gas = Some(gas);
                    if measure {
                        world.metrics.consumed[gas.index()] += 1;
                    }
                }
            }
            DeviceBehavior::LuminanceForge { .. } => {
                if world.devices[dev_idx].activation.remove(ItemId::Xiragen, 1) {
                    world.devices[dev_idx].active_ticks = PERIOD_10S_TICKS as u32;
                    if measure {
                        world.metrics.consumed[ItemId::Xiragen.index()] += 1;
                    }
                }
            }
            DeviceBehavior::Production {
                activation_item: Some(act),
                ..
            } => {
                let act = *act;
                if world.devices[dev_idx].activation.remove(act, 1) {
                    world.devices[dev_idx].active_ticks = PERIOD_10S_TICKS as u32;
                    if measure {
                        world.metrics.consumed[act.index()] += 1;
                    }
                }
            }
            _ => {}
        }
    }

    // 2. 空转设备与空闲通道锁料开机
    for dev_idx in 0..world.compiled.devices.len() {
        let dev = &world.compiled.devices[dev_idx];
        if dev.disabled || (CATALOG.building(dev.kind).power_usage > 0 && !dev.powered) {
            continue;
        }
        match &dev.behavior {
            DeviceBehavior::Production {
                candidate_recipes,
                activation_item,
                covering_dispersers,
                ..
            } => {
                if !world.devices[dev_idx].channels.is_empty() {
                    continue;
                }
                if activation_item.is_some() && world.devices[dev_idx].active_ticks == 0 {
                    continue;
                }
                let chosen = candidate_recipes.iter().copied().find(|&rid| {
                    let r = CATALOG.recipe(rid);
                    environment_satisfied(world, r, covering_dispersers)
                        && has_all_inputs(&world.devices[dev_idx].inputs, r)
                });
                if let Some(rid) = chosen {
                    start_recipe(world, dev_idx, rid, measure);
                }
            }
            DeviceBehavior::Crucible {
                candidate_recipes,
                max_channels,
                ..
            } => {
                while world.devices[dev_idx].channels.len() < *max_channels {
                    let chosen = candidate_recipes.iter().copied().find(|&rid| {
                        let already = world.devices[dev_idx]
                            .channels
                            .iter()
                            .any(|ch| ch.recipe == rid);
                        !already && has_all_inputs(&world.devices[dev_idx].inputs, CATALOG.recipe(rid))
                    });
                    if let Some(rid) = chosen {
                        start_recipe(world, dev_idx, rid, measure);
                    } else {
                        break;
                    }
                }
            }
            DeviceBehavior::ThermalBank { candidate_recipes } => {
                if !world.devices[dev_idx].channels.is_empty() {
                    continue;
                }
                let chosen = candidate_recipes
                    .iter()
                    .copied()
                    .find(|&rid| has_all_inputs(&world.devices[dev_idx].inputs, CATALOG.recipe(rid)));
                if let Some(rid) = chosen {
                    start_recipe(world, dev_idx, rid, measure);
                }
            }
            _ => {}
        }
    }

    // 3. 周期结算：协议储存箱按 3s 周期远程上传（优先级低于同拍存货口）；10s 周期结算 5×5 明/晦/衡阵列
    if world.tick % STASH_UPLOAD_PERIOD_TICKS == STASH_UPLOAD_PERIOD_TICKS - 1 {
        settle_stash(world, measure);
    }
    if world.tick % PERIOD_10S_TICKS == PERIOD_10S_TICKS - 1 {
        settle_formation(world, measure);
    }
}

fn environment_satisfied(
    world: &SimWorld<'_>,
    recipe: &RecipeDef,
    covering_dispersers: &[usize],
) -> bool {
    let Some(env) = recipe.environment else {
        return true;
    };
    let req_gas = match env.kind {
        EnvironmentKind::InertGas => ItemId::Inergen,
        EnvironmentKind::AcidGas => ItemId::Acridgen,
        _ => return true,
    };
    covering_dispersers
        .iter()
        .any(|&d| world.devices[d].active_ticks > 0 && world.devices[d].active_gas == Some(req_gas))
}

fn has_all_inputs(buf: &crate::world::ItemBuffer, recipe: &RecipeDef) -> bool {
    recipe
        .inputs
        .iter()
        .all(|i| buf.count(i.item) >= i.amount.round() as u32)
}

fn start_recipe(world: &mut SimWorld<'_>, dev_idx: usize, rid: aic_data::RecipeId, measure: bool) {
    let recipe = CATALOG.recipe(rid);
    for i in recipe.inputs {
        let amt = i.amount.round() as u32;
        world.devices[dev_idx].inputs.remove(i.item, amt);
        if measure {
            world.metrics.consumed[i.item.index()] += amt as u64;
        }
    }
    let duration_ticks = (recipe.duration_secs * 2.0).round().max(1.0) as u32;
    world.devices[dev_idx].channels.push(ActiveChannel {
        recipe: rid,
        remaining_ticks: duration_ticks,
    });
}

/// 周期性将处于通电且非本地模式的协议储存箱内剩余物品远程上传至地区共享总仓。
fn settle_stash(world: &mut SimWorld<'_>, measure: bool) {
    for (dev_idx, dev) in world.compiled.devices.iter().enumerate() {
        let DeviceBehavior::ProtocolStash {
            has_connected_output,
            can_upload,
            ..
        } = dev.behavior
        else {
            continue;
        };
        if !can_upload {
            continue;
        }
        let slots = std::mem::take(&mut world.devices[dev_idx].inputs.slots);
        let mut remaining = Vec::new();
        for (item, mut count) in slots {
            // 若储存箱接有下游出料口，保留最多 1 件作直通缓存避免下一拍断流，其余全部回收入仓
            let reserve = if has_connected_output { 1 } else { 0 };
            let to_submit = count.saturating_sub(reserve);
            if to_submit > 0 {
                let idx = item.index();
                let space = world.warehouse_cap.saturating_sub(world.warehouse[idx]);
                let moved = (to_submit as u64).min(space);
                world.warehouse[idx] += moved;
                count -= moved as u32;
                if measure {
                    world.metrics.warehouse_in[idx] += moved;
                    if moved < to_submit as u64 {
                        world.metrics.warehouse_full_rejects[idx] += 1;
                    }
                }
            }
            if count > 0 {
                remaining.push((item, count));
            }
        }
        world.devices[dev_idx].inputs.slots = remaining;
    }
}

/// 每 10 秒结算所有 5×5 明/晦/衡投影区的原地传送带转化。
fn settle_formation(world: &mut SimWorld<'_>, measure: bool) {
    for (zone_idx, zone) in world.compiled.formations.iter().enumerate() {
        let mut light_layers = 0usize;
        let mut dark_layers = 0usize;
        for &(forge_idx, proj) in &zone.contributors {
            if world.devices[forge_idx].active_ticks > 0 {
                match proj {
                    ProjectionKind::Light => light_layers += 1,
                    ProjectionKind::Dark => dark_layers += 1,
                }
            }
        }
        if light_layers == 0 && dark_layers == 0 {
            continue;
        }
        let (mode, ratio_pct): (FormationMode, u64) = if light_layers > 0 && dark_layers > 0 {
            let layers = light_layers.min(dark_layers);
            let pct = match layers {
                1 => 40,
                _ => 80,
            };
            (FormationMode::Equilibrium, pct)
        } else if light_layers > 0 {
            let pct = match light_layers {
                1 => 20,
                2 => 40,
                3 => 60,
                _ => 100,
            };
            (FormationMode::Light, pct)
        } else {
            let pct = match dark_layers {
                1 => 20,
                2 => 40,
                3 => 60,
                _ => 100,
            };
            (FormationMode::Dark, pct)
        };

        // 收集当前 5×5 区域内所有承载可转化物料（息壤 / 赤铜块）的传送带槽位
        let mut candidates = Vec::new();
        for &nid in &zone.belt_nodes {
            if let Some(it) = world.nodes[nid].item
                && matches!(it, ItemId::Xiranite | ItemId::Cuprium)
            {
                candidates.push(nid);
            }
        }
        if candidates.is_empty() {
            continue;
        }

        // 确定性整数比例配额（避免浮点误差与随机抖动）
        let total = world.formation_accum[zone_idx] + (candidates.len() as u64) * ratio_pct;
        let quota = (total / 100).min(candidates.len() as u64) as usize;
        world.formation_accum[zone_idx] = total % 100;

        // 均匀跨步挑选 `quota` 个槽位进行原地转化（避免偏向固定单条传送带）
        let len = candidates.len();
        let phase = (world.tick / PERIOD_10S_TICKS) as usize;
        for k in 0..quota {
            let pick = (k * len / quota + phase) % len;
            let nid = candidates[pick];
            let Some(old) = world.nodes[nid].item else {
                continue;
            };
            let new_item = match (mode, old) {
                (FormationMode::Light, ItemId::Xiranite) => ItemId::Luminarite,
                (FormationMode::Light, ItemId::Cuprium) => ItemId::CupriumLumin,
                (FormationMode::Dark, ItemId::Xiranite) => ItemId::Turbidarite,
                (FormationMode::Dark, ItemId::Cuprium) => ItemId::CupriumTurbid,
                (FormationMode::Equilibrium, ItemId::Xiranite) => ItemId::Equiranite,
                (FormationMode::Equilibrium, ItemId::Cuprium) => ItemId::Equprium,
                _ => continue,
            };
            world.nodes[nid].item = Some(new_item);
            if measure {
                world.metrics.consumed[old.index()] += 1;
                world.metrics.produced[new_item.index()] += 1;
            }
        }
    }
}
