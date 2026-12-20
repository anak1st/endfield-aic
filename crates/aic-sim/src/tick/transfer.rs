//! Phase B：按逆拓扑推拉分层调度表推进全网物流与设备端口收发。

use aic_data::{CATALOG, ItemId, PortFlow, PortKind};

use crate::compiler::{ChannelKind, DeviceBehavior, Endpoint, TransferAction};
use crate::ledger::{LedgerEvent, Meter};
use crate::world::{
    ACTIVATION_BUFFER_CAP, CONDUIT_BUFFER_CAP, DepartedCellItem, FullWarehousePolicy, SimWorld,
    SlotLimit,
};

/// 按预编译的逆拓扑推拉分层调度表执行单拍全网物流搬运。
///
/// 执行步骤：
/// 1. 若满仓策略为 `OutBeforeIn`，先推一轮仓库取货口，为同拍后续入仓腾出边界空位；
/// 2. 顺序执行逆拓扑推拉分层主调度表（先下游后上游，同层内按阻尼/放置序竞争）；
/// 3. 执行纯物流闭环回边补偿表，防止紧环管道因单向扫描掉速；
/// 4. 若满仓策略为 `MultiPassConverge`，再重扫一轮主调度表以收敛边界交互。
pub(super) fn tick_transfer(world: &mut SimWorld, meter: Meter) {
    if world.options.warehouse_policy == FullWarehousePolicy::OutBeforeIn {
        for i in 0..world.compiled.unloader_devices.len() {
            let dev_idx = world.compiled.unloader_devices[i];
            transfer_push_device(world, dev_idx, meter);
        }
    }

    let sched_len = world.compiled.transfer_schedule.len();
    for i in 0..sched_len {
        let action = world.compiled.transfer_schedule[i];
        execute_transfer_action(world, action, meter);
    }

    let cyc_len = world.compiled.cycle_followup_actions.len();
    for i in 0..cyc_len {
        let action = world.compiled.cycle_followup_actions[i];
        execute_transfer_action(world, action, meter);
    }

    if world.options.warehouse_policy == FullWarehousePolicy::MultiPassConverge {
        for i in 0..sched_len {
            let action = world.compiled.transfer_schedule[i];
            execute_transfer_action(world, action, meter);
        }
    }
}

/// 分发执行单条物流搬运调度原语。
#[inline]
fn execute_transfer_action(world: &mut SimWorld, action: TransferAction, meter: Meter) {
    match action {
        TransferAction::NodeStep(nid) => {
            transfer_step_node(world, nid, meter);
        }
        TransferAction::ConvergerPull(nid) => {
            transfer_pull_converger(world, nid, meter);
        }
        TransferAction::DevicePush(dev_idx) => {
            transfer_push_device(world, dev_idx, meter);
        }
    }
}

/// 推进单个物流节点：将尾格推送至非汇流下游，并将多格路径段内部格槽从尾向头整体顺移。
fn transfer_step_node(world: &mut SimWorld, nid: usize, meter: Meter) -> bool {
    let cnode = &world.compiled.nodes[nid];
    let head = cnode.cell_offset;
    let len = cnode.cell_len;
    let tail = head + len - 1;
    let period = cnode.channel.period_ticks();
    let mut moved = false;

    // 1. 尾格冷却归零时，按输出轮询游标尝试向非汇流下游推送。
    if world.cells[tail].cooldown == 0
        && let Some(item) = world.cells[tail].item
    {
        let out_len = cnode.outputs.len();
        if out_len > 0 {
            let cursor = world.nodes[nid].out_cursor % out_len;
            for offset in 0..out_len {
                let idx = (cursor + offset) % out_len;
                let target = world.compiled.nodes[nid].outputs[idx];
                if let Endpoint::Node(dst_nid) = target
                    && world.compiled.nodes[dst_nid].kind.is_converger()
                {
                    continue;
                }
                if deliver_endpoint(world, target, item, meter) {
                    world.cells[tail].item = None;
                    world.nodes[nid].out_cursor = (idx + 1) % out_len;
                    record_node_departure(world, nid, target, item);
                    moved = true;
                    break;
                }
            }
        }
    }

    // 2. 对多格连续路径段，从尾向头逐格推进冷却到期的物品。
    if len > 1 {
        for cell_idx in (head..tail).rev() {
            if world.cells[cell_idx].cooldown == 0
                && world.cells[cell_idx + 1].item.is_none()
                && let Some(item) = world.cells[cell_idx].item
            {
                world.cells[cell_idx].item = None;
                world.cells[cell_idx + 1].item = Some(item);
                world.cells[cell_idx + 1].cooldown = period;
                moved = true;
            }
        }
    }

    moved
}

/// 汇流器按轮询游标主动从上游输入口拉取 1 件物品进入空闲格槽。
fn transfer_pull_converger(world: &mut SimWorld, dst_nid: usize, meter: Meter) -> bool {
    let dst_cell = world.compiled.nodes[dst_nid].cell_offset;
    if world.cells[dst_cell].item.is_some() {
        return false;
    }
    let n = world.compiled.nodes[dst_nid].inputs.len();
    if n == 0 {
        return false;
    }
    let cursor = world.nodes[dst_nid].in_cursor % n;

    for offset in 0..n {
        let idx = (cursor + offset) % n;
        let src = world.compiled.nodes[dst_nid].inputs[idx];
        if transfer_pull_endpoint(world, src, dst_nid, meter) {
            world.nodes[dst_nid].in_cursor = (idx + 1) % n;
            return true;
        }
    }
    false
}

/// 尝试令汇流器从指定上游端点（物流节点尾格或设备输出口）拉取 1 件可接收物品。
fn transfer_pull_endpoint(
    world: &mut SimWorld,
    src: Endpoint,
    dst_nid: usize,
    meter: Meter,
) -> bool {
    let dst_period = world.compiled.nodes[dst_nid].channel.period_ticks();
    match src {
        Endpoint::Node(src_nid) => {
            let src_node = &world.compiled.nodes[src_nid];
            let src_tail = src_node.cell_offset + src_node.cell_len - 1;
            if world.cells[src_tail].cooldown > 0 {
                return false;
            }
            let Some(item) = world.cells[src_tail].item else {
                return false;
            };
            if !node_can_accept(world, dst_nid, item) {
                return false;
            }
            world.cells[src_tail].item = None;
            node_accept(world, dst_nid, item, dst_period);
            record_node_departure(world, src_nid, Endpoint::Node(dst_nid), item);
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
            device_output_take(world, device, item, meter);
            node_accept(world, dst_nid, item, dst_period);
            let pkind = world.compiled.devices[device].ports[port].kind;
            world.devices[device].port_cooldowns[port] = port_period_ticks(pkind);
            true
        }
    }
}

/// 状态设备向非汇流输出口推送物品（按 `out_cursor` 轮询起点，多口有货时同拍并行）。
fn transfer_push_device(world: &mut SimWorld, dev_idx: usize, meter: Meter) -> bool {
    let port_len = world.compiled.devices[dev_idx].ports.len();
    if port_len == 0 {
        return false;
    }
    let start = world.devices[dev_idx].out_cursor % port_len;
    let mut moved = false;
    let mut next_cursor = start;

    for offset in 0..port_len {
        let port_idx = (start + offset) % port_len;
        let port = &world.compiled.devices[dev_idx].ports[port_idx];
        if port.flow != PortFlow::Output {
            continue;
        }
        let Some(target) = port.link else { continue };
        if world.devices[dev_idx].port_cooldowns[port_idx] > 0 {
            continue;
        }
        if let Endpoint::Node(dst_nid) = target
            && world.compiled.nodes[dst_nid].kind.is_converger()
        {
            continue;
        }
        let Some(item) = device_output_peek(world, dev_idx, port_idx) else {
            continue;
        };
        let pkind = port.kind;
        if deliver_endpoint(world, target, item, meter) {
            device_output_take(world, dev_idx, item, meter);
            world.devices[dev_idx].port_cooldowns[port_idx] = port_period_ticks(pkind);
            next_cursor = (port_idx + 1) % port_len;
            moved = true;
        }
    }
    if moved {
        world.devices[dev_idx].out_cursor = next_cursor;
    }
    moved
}

/// 探查设备指定输出口当前可送出的首件合法物品（不扣减库存）。
///
/// 会同时检查输出口可选的 `item_filter` 以及端口物理形态约束（传送带仅固态、管道仅液/气态）。
fn device_output_peek(world: &SimWorld, dev_idx: usize, port_idx: usize) -> Option<ItemId> {
    let dev = &world.compiled.devices[dev_idx];
    let port = &dev.ports[port_idx];
    let filter = port.item_filter;
    let match_matter = |it: ItemId| -> bool {
        if let Some(f) = filter
            && it != f
        {
            return false;
        }
        port.kind.accepts(CATALOG.item(it).matter())
    };

    match &dev.behavior {
        DeviceBehavior::WarehouseUnloader { item } => {
            let item = (*item)?;
            (world.warehouse[item.index()] > 0 && match_matter(item)).then_some(item)
        }
        DeviceBehavior::ProtocolCore => {
            let item = filter?;
            (world.warehouse[item.index()] > 0 && match_matter(item)).then_some(item)
        }
        DeviceBehavior::Machine { .. } => world.devices[dev_idx]
            .outputs
            .slots
            .iter()
            .find(|&&(it, c)| c > 0 && match_matter(it))
            .map(|&(it, _)| it),
        DeviceBehavior::Reactor { .. } => {
            // 反应池的共享缓存混放原料与产物，只有显式选品的输出口才允许取料。
            let item = filter?;
            (world.devices[dev_idx].inputs.count(item) > 0 && match_matter(item)).then_some(item)
        }
        DeviceBehavior::ProtocolStash { .. } | DeviceBehavior::ConduitOutlet { .. } => world
            .devices[dev_idx]
            .inputs
            .slots
            .iter()
            .find(|&&(it, c)| c > 0 && match_matter(it))
            .map(|&(it, _)| it),
        _ => None,
    }
}

/// 在下游确认接收后，从设备对应缓存或地区总仓中正式扣减 1 件已送出物品。
fn device_output_take(world: &mut SimWorld, dev_idx: usize, item: ItemId, meter: Meter) {
    match world.compiled.devices[dev_idx].behavior {
        DeviceBehavior::WarehouseUnloader { .. } | DeviceBehavior::ProtocolCore => {
            world.warehouse[item.index()] -= 1;
            meter.record(
                &mut world.metrics,
                LedgerEvent::WarehouseOut { item, count: 1 },
            );
        }
        DeviceBehavior::Machine { .. } => {
            world.devices[dev_idx].outputs.remove(item, 1);
        }
        DeviceBehavior::Reactor { .. }
        | DeviceBehavior::ProtocolStash { .. }
        | DeviceBehavior::ConduitOutlet { .. } => {
            world.devices[dev_idx].inputs.remove(item, 1);
        }
        _ => {}
    }
}

/// 向目标端点（物流节点头格或设备输入口）投递 1 件物品，返回是否成功接收。
fn deliver_endpoint(world: &mut SimWorld, target: Endpoint, item: ItemId, meter: Meter) -> bool {
    match target {
        Endpoint::Node(nid) => {
            if !node_can_accept(world, nid, item) {
                return false;
            }
            let period = world.compiled.nodes[nid].channel.period_ticks();
            node_accept(world, nid, item, period);
            true
        }
        Endpoint::DevicePort { device, port } => deliver_device(world, device, port, item, meter),
    }
}

/// 判定物流节点头格是否空闲，且满足准入口的物品过滤、10s 限流配额与定量上限约束。
fn node_can_accept(world: &SimWorld, nid: usize, item: ItemId) -> bool {
    let cnode = &world.compiled.nodes[nid];
    let head = cnode.cell_offset;
    if world.cells[head].item.is_some() {
        return false;
    }
    if let Some(f) = cnode.item_filter
        && item != f
    {
        return false;
    }
    let st = &world.nodes[nid];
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

/// 将物品正式写入物流节点头格、设置冷却周期，并扣减准入口限流/定量计数器。
fn node_accept(world: &mut SimWorld, nid: usize, item: ItemId, period: u8) {
    let cnode = &world.compiled.nodes[nid];
    let head = cnode.cell_offset;
    world.cells[head].item = Some(item);
    world.cells[head].cooldown = period;
    let st = &mut world.nodes[nid];
    if cnode.rate_limit_per_min.is_some() {
        st.window_quota = st.window_quota.saturating_sub(1);
    }
    if cnode.total_limit.is_some() {
        st.total_passed = st.total_passed.saturating_add(1);
    }
}

/// 尝试将 1 件物品投递至状态设备的指定输入口，按 `DeviceBehavior` 执行白名单与容量校验。
///
/// 特殊行为：
/// - 反应池传送带输入口接收任意固态物品（不限于配方原料），管道输入口则按配方流体白名单过滤；
/// - 协议储存箱采用多槽共用堆叠（`try_add_slotted`），即便电源关闭仍允许正常收料与出料。
fn deliver_device(
    world: &mut SimWorld,
    dev_idx: usize,
    port_idx: usize,
    item: ItemId,
    meter: Meter,
) -> bool {
    let dev = &world.compiled.devices[dev_idx];
    let port = &dev.ports[port_idx];
    if world.devices[dev_idx].port_cooldowns[port_idx] > 0 {
        return false;
    }
    let cd = port_period_ticks(port.kind);

    let accepted = match &dev.behavior {
        DeviceBehavior::WarehouseLoader | DeviceBehavior::ProtocolCore => {
            let idx = item.index();
            if world.warehouse[idx] < world.warehouse_cap {
                world.warehouse[idx] += 1;
                meter.record(
                    &mut world.metrics,
                    LedgerEvent::WarehouseIn { item, count: 1 },
                );
                true
            } else {
                meter.record(
                    &mut world.metrics,
                    LedgerEvent::WarehouseFullRejected { item },
                );
                false
            }
        }
        DeviceBehavior::RebuildingSupplyPort {
            item_capacity,
            quotas,
            ..
        } => {
            let accepted_item = quotas.iter().any(|quota| quota.item == item);
            if !accepted_item {
                false
            } else {
                let stored = world.rebuilding_supply.entry(item).or_insert(0);
                if *stored < u64::from(*item_capacity) {
                    *stored += 1;
                    true
                } else {
                    false
                }
            }
        }
        DeviceBehavior::ProtocolStash {
            accepted_matter,
            slot_count,
            slot_cap,
            ..
        } => {
            CATALOG.item(item).matter() == *accepted_matter
                && world.devices[dev_idx]
                    .inputs
                    .try_add_slotted(item, 1, *slot_cap, *slot_count)
        }
        DeviceBehavior::ConduitInlet { sink } => {
            if *sink {
                meter.record(
                    &mut world.metrics,
                    LedgerEvent::ExternalSunk { item, count: 1 },
                );
                true
            } else {
                world.devices[dev_idx].inputs.try_add(
                    item,
                    1,
                    CONDUIT_BUFFER_CAP,
                    SlotLimit::single(),
                )
            }
        }
        DeviceBehavior::EnvironmentEmitter {
            maintenance_recipes,
            accepted_gases,
            ..
        } => {
            let matches_active = match world.devices[dev_idx].active_environment {
                None => true,
                Some(current_gas) => maintenance_recipes.iter().any(|&rid| {
                    let recipe = CATALOG.recipe(rid);
                    recipe.kind.emitted_environment() == Some(current_gas)
                        && recipe.inputs.iter().any(|inp| inp.item == item)
                }),
            };
            accepted_gases[item.index()]
                && matches_active
                && world.devices[dev_idx].activation.try_add(
                    item,
                    1,
                    ACTIVATION_BUFFER_CAP,
                    SlotLimit::single(),
                )
        }
        DeviceBehavior::FormationEmitter { accepted_gases, .. } => {
            accepted_gases[item.index()]
                && world.devices[dev_idx].activation.try_add(
                    item,
                    1,
                    ACTIVATION_BUFFER_CAP,
                    SlotLimit::single(),
                )
        }
        DeviceBehavior::ThermalGenerator {
            accepted_fuels,
            slot_cap,
            ..
        } => {
            accepted_fuels[item.index()]
                && world.devices[dev_idx]
                    .inputs
                    .try_add(item, 1, *slot_cap, SlotLimit::single())
        }
        DeviceBehavior::Reactor {
            accepted_pipe_inputs,
            slot_cap,
            shared_slots,
            ..
        } => {
            let valid = match port.kind {
                PortKind::Belt => CATALOG.item(item).matter.is_solid(),
                PortKind::Pipe => accepted_pipe_inputs[item.index()],
            };
            valid
                && world.devices[dev_idx].inputs.try_add(
                    item,
                    1,
                    *slot_cap,
                    SlotLimit::Shared(*shared_slots),
                )
        }
        DeviceBehavior::Machine {
            accepted_inputs,
            activation,
            slot_cap,
            input_slots,
            ..
        } => {
            if port.flow == PortFlow::ActivationInput {
                activation.is_some_and(|(act_item, _)| act_item == item)
                    && world.devices[dev_idx].activation.try_add(
                        item,
                        1,
                        ACTIVATION_BUFFER_CAP,
                        SlotLimit::single(),
                    )
            } else {
                accepted_inputs[item.index()]
                    && world.devices[dev_idx]
                        .inputs
                        .try_add(item, 1, *slot_cap, *input_slots)
            }
        }
        _ => false,
    };

    if accepted {
        world.devices[dev_idx].port_cooldowns[port_idx] = cd;
    }
    accepted
}

/// 记录物流节点的放行计数；若源节点是连续路径段且下游为非路径端点，则登记一条离队事件。
fn record_node_departure(world: &mut SimWorld, src_nid: usize, target: Endpoint, item_id: ItemId) {
    world.node_passed_total[src_nid] += 1;
    let src_node = &world.compiled.nodes[src_nid];
    if !src_node.kind.is_segment() {
        return;
    }
    let enters_segment = matches!(
        target,
        Endpoint::Node(dst_nid) if world.compiled.nodes[dst_nid].kind.is_segment()
    );
    if !enters_segment {
        world.departed_items.push(DepartedCellItem {
            base_idx: src_node.base_idx,
            channel: src_node.channel,
            x: src_node.end_pos[0],
            y: src_node.end_pos[1],
            item_id,
        });
    }
}

/// 返回指定物理端口类型的单件收发冷却周期（tick 数）。
fn port_period_ticks(kind: PortKind) -> u8 {
    match kind {
        PortKind::Belt => ChannelKind::Belt.period_ticks(),
        PortKind::Pipe => ChannelKind::Pipe.period_ticks(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use aic_data::{
        BuildingId, ItemId, PortFlow, PortKind, REBUILDING_SUPPLY_CYCLE_SECS,
        REBUILDING_SUPPLY_ITEM_CAPACITY, REBUILDING_SUPPLY_QUOTAS, RegionId,
    };

    use super::{deliver_device, device_output_peek};
    use crate::compiler::{CompiledDevice, CompiledPort, CompiledRegion, DeviceBehavior};
    use crate::ledger::Meter;
    use crate::world::{SimOptions, SimWorld, SlotLimit, TICKS_PER_SEC};

    /// 反应池共享缓存混放原料与产物，输出口必须显式选品才会出料。
    #[test]
    fn reactor_output_requires_a_configured_item_filter() {
        let item = ItemId::Xiranite;
        let device = CompiledDevice {
            base_idx: 0,
            kind: BuildingId::ReactorCrucible,
            pos: [0, 0],
            rot: 0,
            disabled: false,
            requires_grid: false,
            in_power_range: true,
            initial_items: Vec::new(),
            ports: vec![
                CompiledPort {
                    kind: PortKind::Belt,
                    flow: PortFlow::Output,
                    item_filter: None,
                    link: None,
                },
                CompiledPort {
                    kind: PortKind::Belt,
                    flow: PortFlow::Output,
                    item_filter: Some(item),
                    link: None,
                },
            ],
            behavior: DeviceBehavior::Reactor {
                candidate_recipes: Vec::new(),
                accepted_pipe_inputs: [false; ItemId::COUNT],
                slot_cap: 50,
                shared_slots: 4,
                auto_clear_blocked_channels: None,
            },
        };
        let compiled = CompiledRegion {
            region: RegionId::Wuling,
            bases: Vec::new(),
            total_cells: 0,
            nodes: Vec::new(),
            devices: vec![device],
            conduit_links: Vec::new(),
            initial_warehouse: BTreeMap::new(),
            transfer_schedule: Vec::new(),
            cycle_followup_actions: Vec::new(),
            unloader_devices: Vec::new(),
            thermal_generators: Vec::new(),
            has_connected_thermal_generator: false,
            formations: Vec::new(),
        };
        let mut world = SimWorld::new(Arc::new(compiled), SimOptions::default());
        assert!(
            world.devices[0]
                .inputs
                .try_add(item, 1, 50, SlotLimit::Shared(4))
        );

        assert_eq!(
            device_output_peek(&world, 0, 0),
            None,
            "未配置选品的反应池输出口不应出料"
        );
        assert_eq!(
            device_output_peek(&world, 0, 1),
            Some(item),
            "已配置选品的反应池输出口应允许对应产物出料"
        );
    }

    /// 多个重建供应端口共享同一任务物品仓库：只接收三种物品，每种共享 8000 上限。
    #[test]
    fn rebuilding_supply_ports_share_item_store_and_reject_other_items() {
        let device = CompiledDevice {
            base_idx: 0,
            kind: BuildingId::RebuildingSupplyPort,
            pos: [0, 0],
            rot: 0,
            disabled: false,
            requires_grid: false,
            in_power_range: true,
            initial_items: Vec::new(),
            ports: vec![CompiledPort {
                kind: PortKind::Belt,
                flow: PortFlow::Input,
                item_filter: None,
                link: None,
            }],
            behavior: DeviceBehavior::RebuildingSupplyPort {
                item_capacity: REBUILDING_SUPPLY_ITEM_CAPACITY,
                cycle_ticks: u64::from(REBUILDING_SUPPLY_CYCLE_SECS) * TICKS_PER_SEC,
                quotas: REBUILDING_SUPPLY_QUOTAS,
            },
        };
        let mut second_port = device.clone();
        second_port.pos = [3, 0];
        let compiled = CompiledRegion {
            region: RegionId::Wuling,
            bases: Vec::new(),
            total_cells: 0,
            nodes: Vec::new(),
            devices: vec![device, second_port],
            conduit_links: Vec::new(),
            initial_warehouse: BTreeMap::new(),
            transfer_schedule: Vec::new(),
            cycle_followup_actions: Vec::new(),
            unloader_devices: Vec::new(),
            thermal_generators: Vec::new(),
            has_connected_thermal_generator: false,
            formations: Vec::new(),
        };
        let mut world = SimWorld::new(Arc::new(compiled), SimOptions::default());
        let meter = Meter::new(false);

        assert!(
            !deliver_device(&mut world, 0, 0, ItemId::OriginiumOre, meter),
            "重建供应端口不应接收非任务物品"
        );
        for quota in REBUILDING_SUPPLY_QUOTAS {
            world.devices[0].port_cooldowns[0] = 0;
            world.devices[1].port_cooldowns[0] = 0;
            assert!(
                deliver_device(&mut world, 0, 0, quota.item, meter),
                "重建供应端口应接收任务物品 {:?}",
                quota.item
            );
            assert!(
                deliver_device(&mut world, 1, 0, quota.item, meter),
                "另一个重建供应端口应共享接收任务物品 {:?}",
                quota.item
            );
            assert_eq!(
                world.rebuilding_supply.get(&quota.item).copied(),
                Some(2),
                "两个端口的入料应累计到同一个共享仓库"
            );
        }

        let full_item = REBUILDING_SUPPLY_QUOTAS[0].item;
        world
            .rebuilding_supply
            .insert(full_item, u64::from(REBUILDING_SUPPLY_ITEM_CAPACITY));
        world.devices[0].port_cooldowns[0] = 0;
        assert!(
            !deliver_device(&mut world, 0, 0, full_item, meter),
            "共享仓库达到独立上限后第一个端口应拒收"
        );
        world.devices[1].port_cooldowns[0] = 0;
        assert!(
            !deliver_device(&mut world, 1, 0, full_item, meter),
            "共享仓库满后其他端口也应拒收"
        );
        assert_eq!(
            world.rebuilding_supply.get(&full_item).copied(),
            Some(u64::from(REBUILDING_SUPPLY_ITEM_CAPACITY)),
            "超过共享上限的尝试不能写入缓存"
        );
    }
}
