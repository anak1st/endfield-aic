//! 仿真世界与存档运行态快照之间的拍摄（`capture`）与鲁棒恢复（`restore`）。
//!
//! 恢复过程采用「按语义坐标锚点对齐 + 逐项合法性清洗」策略：
//! - 拓扑与数据完好时实现 100% 逐 tick 严格无损恢复；
//! - 若存档文件经过手工编辑或蓝图增删，自动裁剪溢出数值、剔除非法物理形态物品与不兼容配方通道，
//!   并将全部修复动作记录为可读中文告警，避免一刀切报错导致整份存档不可用。

use std::collections::{BTreeMap, HashMap, VecDeque};

use aic_data::{BuildingId, CATALOG, ItemId, ItemMatter, PortKind};

use crate::compiler::{ChannelKind, CompiledDevice, DeviceBehavior, LogisticsNodeKind};
use crate::save::schema::{
    ActiveChannelSnapshot, CellSnapshot, DeviceSnapshot, FormationSnapshot, NodeSnapshot,
    QuotaSnapshot, SlotSnapshot, WorldSnapshot,
};
use crate::world::{
    ACTIVATION_BUFFER_CAP, ACTIVATION_MAX_CHANNELS, ActiveChannel, CONDUIT_BUFFER_CAP, CellSlot,
    ItemBuffer, PowerMode, SimWorld, SlotLimit,
};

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
            && st.activation_channels.is_empty()
            && st.active_emission.is_none()
            && st.channels.is_empty()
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
            active_ticks: st.max_active_ticks(),
            activation_channels: st.activation_channels.clone(),
            active_emission: st.active_emission,
            channels: st
                .channels
                .iter()
                .map(|c| ActiveChannelSnapshot {
                    recipe: c.recipe,
                    remaining_ticks: c.remaining_ticks,
                    output_branch: c.output_branch,
                })
                .collect(),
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

    let mut formations = Vec::new();
    for (fid, fz) in world.compiled.formations.iter().enumerate() {
        let accum = world.formation_accum[fid];
        if accum > 0 {
            let zone = world.compiled.bases[fz.base_idx].zone.clone();
            formations.push(FormationSnapshot {
                zone,
                rect: fz.rect,
                accum,
            });
        }
    }

    let snapshot = WorldSnapshot {
        tick: world.tick,
        power_outage: world.power_outage,
        consecutive_blackout_ticks: world.consecutive_blackout_ticks,
        rng_state: world.rng_state,
        quotas,
        devices,
        nodes,
        formations,
    };
    (warehouse, snapshot)
}

/// 将外部存档中的 `WorldSnapshot` 鲁棒恢复到已编译的 `SimWorld` 中。
///
/// 恢复步骤：
/// 1. 恢复世界时钟与电网断电状态（无限电力模式自动清除断电标记）；
/// 2. 按物品标识恢复地区有限资源配额池，自动归并异常 `1/6` 余数并忽略非限额物品；
/// 3. 按 `(zone, kind, pos)` 语义锚点恢复各设备缓存、配方通道、激活态与端口冷却，并逐项校验白名单与槽位容量；
/// 4. 按 `(zone, channel, kind, start_pos, end_pos, cell_len)` 恢复各物流节点状态与在途格槽，剔除跨形态物品与溢出冷却；
/// 5. 按 `(zone, rect)` 恢复明晦投影阵列余数累加器。
pub fn restore_world_snapshot(world: &mut SimWorld, snap: &WorldSnapshot) {
    // 1. 世界时钟、随机状态与电网状态
    world.tick = snap.tick;
    if let Some(rng) = snap.rng_state {
        world.rng_state = Some(rng);
    }
    if world.options.power_mode == PowerMode::Infinite {
        world.power_outage = false;
        world.consecutive_blackout_ticks = 0;
    } else {
        world.power_outage = snap.power_outage;
        world.consecutive_blackout_ticks = snap.consecutive_blackout_ticks;
    }

    // 2. 有限自然资源配额池
    for (&item, &qs) in &snap.quotas {
        let q = &mut world.quotas[item.index()];
        if !q.is_limited {
            world.restore_warnings.push(format!(
                "存档恢复：物品「{}」在当前地区不受资源配额限制，已忽略其配额快照",
                CATALOG.item(item).name
            ));
            continue;
        }
        let mut avail = qs.available;
        let mut rem = qs.sixth_remainder;
        if rem >= 6 {
            let carry = rem / 6;
            rem %= 6;
            avail = avail.saturating_add(carry);
            world.restore_warnings.push(format!(
                "存档恢复：资源「{}」的 1/6 余数 {} 超出范围，已归并 {carry} 件至可用配额",
                CATALOG.item(item).name,
                qs.sixth_remainder
            ));
        }
        q.sixth_remainder = rem;
        q.available = avail;
    }

    // 3. 设备物理运行态按语义锚点匹配与清洗恢复
    restore_devices(world, &snap.devices);

    // 4. 物流节点与稀疏在途格槽按语义锚点匹配与清洗恢复
    restore_nodes(world, &snap.nodes);

    // 5. 阵列投影区余数累加器恢复
    restore_formations(world, &snap.formations);
}

/// 按 `(zone, kind, pos)` 语义锚点恢复全部设备物理状态，并对非法物品、容量溢出与不兼容通道做安全清洗。
fn restore_devices(world: &mut SimWorld, snapshots: &[DeviceSnapshot]) {
    let mut index_by_anchor: HashMap<(&str, BuildingId, [u16; 2]), VecDeque<usize>> =
        HashMap::new();
    for (dev_idx, dev) in world.compiled.devices.iter().enumerate() {
        let zone = world.compiled.bases[dev.base_idx].zone.as_str();
        index_by_anchor
            .entry((zone, dev.kind, dev.pos))
            .or_default()
            .push_back(dev_idx);
    }

    // 记录被快照覆盖的设备，其余快照中未出现的老设备（当存档已有运行态时）应清空默认初装料，
    // 但若是快照里显式无记录、且原本是冷启动空设备则本来就是空的；若用户新粘贴了带 initial_items 的设备，
    // 只有快照中未匹配到的新设备才保留冷启动预装料。
    // 为保证未编辑存档下「空设备不写入快照」时的 100% 精确还原，需要清空已存在于存档基地但初装料在运行中已消耗完的设备：
    // 具体做法：只有 `snap.tick > 0` 时，先把现有全部设备清零再回填快照（若新增了未出现在原存档的带 initial_items 设备，
    // 只要它被新放在空位上，由于我们无法区分“旧设备消耗完了”和“新设备刚放下”，按统一规则：带运行态的存档以快照为设备实时权威状态）。
    if snap_has_progressed(world.tick, snapshots) {
        for (dev_idx, dev) in world.compiled.devices.iter().enumerate() {
            world.devices[dev_idx] = crate::world::DeviceState {
                port_cooldowns: vec![0; dev.ports.len()],
                ..Default::default()
            };
        }
    }

    let mut unmatched = 0usize;
    for ds in snapshots {
        let key = (ds.zone.as_str(), ds.kind, ds.pos);
        let Some(dev_idx) = index_by_anchor.get_mut(&key).and_then(VecDeque::pop_front) else {
            unmatched += 1;
            continue;
        };
        let dev = &world.compiled.devices[dev_idx];
        restore_single_device(
            dev,
            ds,
            &mut world.devices[dev_idx],
            &mut world.restore_warnings,
        );
    }

    if unmatched > 0 {
        world.restore_warnings.push(format!(
            "存档恢复：{unmatched} 台设备的旧运行态因布局变动未匹配到对应位置，已安全忽略"
        ));
    }
}

/// 判定存档运行态是否已推进（推进后设备实时缓存以运行态快照为准，不再重复注入冷启动预装底料）。
fn snap_has_progressed(tick: u64, snapshots: &[DeviceSnapshot]) -> bool {
    tick > 0 || !snapshots.is_empty()
}

/// 清洗并恢复单台设备的缓存、激活态、配方通道与端口冷却。
fn restore_single_device(
    dev: &CompiledDevice,
    ds: &DeviceSnapshot,
    st: &mut crate::world::DeviceState,
    warnings: &mut Vec<String>,
) {
    let dev_label = format!(
        "{}({},{})",
        CATALOG.building(dev.kind).name,
        dev.pos[0],
        dev.pos[1]
    );

    // 清空原状态后再逐项校验装填
    st.inputs.slots.clear();
    st.outputs.slots.clear();
    st.activation.slots.clear();
    st.activation_channels.clear();
    st.active_emission = None;
    st.channels.clear();
    st.out_cursor = 0;
    st.port_cooldowns.resize(dev.ports.len(), 0);
    st.port_cooldowns.fill(0);

    match &dev.behavior {
        DeviceBehavior::Machine {
            candidate_recipes,
            accepted_inputs,
            activation,
            slot_cap,
            input_slots,
            output_slots,
            ..
        } => {
            fill_checked_buffer(
                &mut st.inputs,
                &ds.inputs,
                *slot_cap,
                *input_slots,
                |item| accepted_inputs[item.index()],
                &dev_label,
                "输入槽",
                warnings,
            );
            fill_checked_buffer(
                &mut st.outputs,
                &ds.outputs,
                *slot_cap,
                *output_slots,
                |_| true,
                &dev_label,
                "输出槽",
                warnings,
            );
            if let Some((act_item, _)) = *activation {
                fill_checked_buffer(
                    &mut st.activation,
                    &ds.activation,
                    ACTIVATION_BUFFER_CAP,
                    SlotLimit::single(),
                    |item| item == act_item,
                    &dev_label,
                    "激活槽",
                    warnings,
                );
                restore_activation_channels(
                    &mut st.activation_channels,
                    &ds.activation_channels,
                    ds.active_ticks,
                    &dev_label,
                    warnings,
                );
            } else if !ds.activation.is_empty()
                || !ds.activation_channels.is_empty()
                || ds.active_ticks > 0
            {
                warnings.push(format!(
                    "存档恢复：{dev_label} 不具备激活口，已清理多余激活态"
                ));
            }
            restore_channels(
                &mut st.channels,
                &ds.channels,
                candidate_recipes,
                Some(1),
                &dev_label,
                warnings,
            );
        }
        DeviceBehavior::Reactor {
            candidate_recipes,
            accepted_pipe_inputs,
            slot_cap,
            shared_slots,
            ..
        } => {
            fill_checked_buffer(
                &mut st.inputs,
                &ds.inputs,
                *slot_cap,
                SlotLimit::Shared(*shared_slots),
                |item| {
                    CATALOG.item(item).matter() == ItemMatter::Solid
                        || accepted_pipe_inputs[item.index()]
                        || candidate_recipes
                            .iter()
                            .any(|&rid| CATALOG.recipe(rid).outputs.iter().any(|o| o.item == item))
                },
                &dev_label,
                "共享槽",
                warnings,
            );
            if !ds.outputs.is_empty() {
                warnings.push(format!(
                    "存档恢复：{dev_label} 为共享缓存反应设备，已忽略多余独立输出槽"
                ));
            }
            restore_channels(
                &mut st.channels,
                &ds.channels,
                candidate_recipes,
                None,
                &dev_label,
                warnings,
            );
        }
        DeviceBehavior::ThermalGenerator {
            candidate_recipes,
            accepted_fuels,
            slot_cap,
        } => {
            fill_checked_buffer(
                &mut st.inputs,
                &ds.inputs,
                *slot_cap,
                SlotLimit::single(),
                |item| accepted_fuels[item.index()],
                &dev_label,
                "燃料槽",
                warnings,
            );
            restore_channels(
                &mut st.channels,
                &ds.channels,
                candidate_recipes,
                Some(1),
                &dev_label,
                warnings,
            );
        }
        DeviceBehavior::EnvironmentEmitter { accepted_gases, .. } => {
            fill_checked_buffer(
                &mut st.activation,
                &ds.activation,
                ACTIVATION_BUFFER_CAP,
                SlotLimit::single(),
                |item| accepted_gases[item.index()],
                &dev_label,
                "供气槽",
                warnings,
            );
            restore_activation_channels(
                &mut st.activation_channels,
                &ds.activation_channels,
                ds.active_ticks,
                &dev_label,
                warnings,
            );
            if st.is_activated() {
                st.active_emission = ds.active_emission;
            }
        }
        DeviceBehavior::ProtocolStash {
            accepted_matter,
            slot_count,
            slot_cap,
            ..
        } => {
            let matter_label = match accepted_matter {
                ItemMatter::Solid => "固态",
                ItemMatter::Liquid => "液态",
                ItemMatter::Gas => "气态",
            };
            for &SlotSnapshot { item, count } in &ds.inputs {
                if count == 0 {
                    continue;
                }
                if CATALOG.item(item).matter() != *accepted_matter {
                    warnings.push(format!(
                        "存档恢复：{dev_label} 仅允许存放{matter_label}物品，已丢弃「{}」x{count}",
                        CATALOG.item(item).name
                    ));
                    continue;
                }
                if !st
                    .inputs
                    .try_add_slotted(item, count, *slot_cap, *slot_count)
                {
                    // 尝试尽可能装入合法上限，超出部分裁剪并告警
                    let mut accepted = 0u32;
                    let mut remain = count;
                    while remain > 0 {
                        let step = remain.min((*slot_cap).max(1));
                        if st
                            .inputs
                            .try_add_slotted(item, step, *slot_cap, *slot_count)
                        {
                            accepted += step;
                            remain -= step;
                        } else if step > 1 {
                            // 逐件补满最后一格残余空间
                            for _ in 0..step {
                                if st.inputs.try_add_slotted(item, 1, *slot_cap, *slot_count) {
                                    accepted += 1;
                                } else {
                                    break;
                                }
                            }
                            break;
                        } else {
                            break;
                        }
                    }
                    let dropped = count - accepted;
                    if dropped > 0 {
                        warnings.push(format!(
                            "存档恢复：{dev_label} 缓存容量溢出，「{}」已裁剪丢弃 {dropped} 件",
                            CATALOG.item(item).name
                        ));
                    }
                }
            }
        }
        DeviceBehavior::ConduitInlet { .. } | DeviceBehavior::ConduitOutlet { .. } => {
            fill_checked_buffer(
                &mut st.inputs,
                &ds.inputs,
                CONDUIT_BUFFER_CAP,
                SlotLimit::single(),
                |item| {
                    matches!(
                        CATALOG.item(item).matter(),
                        ItemMatter::Liquid | ItemMatter::Gas
                    )
                },
                &dev_label,
                "暗管缓冲",
                warnings,
            );
        }
        _ => {
            if !ds.inputs.is_empty() || !ds.outputs.is_empty() || !ds.channels.is_empty() {
                warnings.push(format!(
                    "存档恢复：{dev_label} 不具备本地存储或加工状态，已忽略冗余运行态"
                ));
            }
        }
    }

    // 安全恢复输出口轮询游标与端口冷却
    let port_count = dev.ports.len();
    if port_count > 0 {
        st.out_cursor = ds.out_cursor % port_count;
    }
    for (p_idx, &raw_cd) in ds.port_cooldowns.iter().enumerate() {
        if p_idx >= port_count {
            warnings.push(format!(
                "存档恢复：{dev_label} 端口冷却数组长度超出当前端口数 {port_count}，已截断"
            ));
            break;
        }
        let max_cd = ChannelKind::from_port_kind(dev.ports[p_idx].kind).period_ticks();
        if raw_cd > max_cd {
            warnings.push(format!(
                "存档恢复：{dev_label} 端口 #{p_idx} 冷却 {raw_cd} 超过通道上限 {max_cd}，已裁剪"
            ));
            st.port_cooldowns[p_idx] = max_cd;
        } else {
            st.port_cooldowns[p_idx] = raw_cd;
        }
    }
}

/// 按白名单、单槽堆叠上限与最大独立槽数安全装填缓存，非法物品丢弃、溢出数量裁剪并记告警。
#[allow(clippy::too_many_arguments)]
fn fill_checked_buffer<F>(
    buf: &mut ItemBuffer,
    src: &[SlotSnapshot],
    slot_cap: u32,
    limit: SlotLimit,
    is_allowed: F,
    dev_label: &str,
    slot_label: &str,
    warnings: &mut Vec<String>,
) where
    F: Fn(ItemId) -> bool,
{
    for &SlotSnapshot { item, count } in src {
        if count == 0 {
            continue;
        }
        if !is_allowed(item) {
            warnings.push(format!(
                "存档恢复：{dev_label} 的{slot_label}包含不合法物品「{}」x{count}，已清理",
                CATALOG.item(item).name
            ));
            continue;
        }
        let existing = buf.count(item);
        let avail_cap = slot_cap.saturating_sub(existing);
        let clamped = count.min(avail_cap);
        if clamped < count {
            warnings.push(format!(
                "存档恢复：{dev_label} 的{slot_label}中「{}」数量 {} 超出堆叠上限 {slot_cap}，已裁剪",
                CATALOG.item(item).name,
                existing.saturating_add(count)
            ));
        }
        if clamped == 0 {
            continue;
        }
        if !buf.try_add(item, clamped, slot_cap, limit) {
            warnings.push(format!(
                "存档恢复：{dev_label} 的{slot_label}槽位已满，已丢弃「{}」x{clamped}",
                CATALOG.item(item).name
            ));
        }
    }
}

/// 校验并恢复激活口的待结算消耗计时列表（兼容仅带 `active_ticks` 的旧版快照）。
fn restore_activation_channels(
    target: &mut Vec<u32>,
    channels: &[u32],
    legacy_active_ticks: u32,
    dev_label: &str,
    warnings: &mut Vec<String>,
) {
    if !channels.is_empty() {
        for &ticks in channels {
            if ticks == 0 {
                continue;
            }
            if target.len() >= ACTIVATION_MAX_CHANNELS {
                warnings.push(format!(
                    "存档恢复：{dev_label} 激活消耗次数超出上限 {ACTIVATION_MAX_CHANNELS}，已丢弃多余计时"
                ));
                break;
            }
            target.push(ticks);
        }
    } else if legacy_active_ticks > 0 {
        target.push(legacy_active_ticks);
    }
}

/// 校验并恢复设备配方加工通道，剔除不再属于候选配方的非法通道及超出显式上限的通道。
fn restore_channels(
    target: &mut Vec<ActiveChannel>,
    src: &[ActiveChannelSnapshot],
    candidates: &[aic_data::RecipeId],
    channel_limit: Option<usize>,
    dev_label: &str,
    warnings: &mut Vec<String>,
) {
    for &ch in src {
        if let Some(limit) = channel_limit
            && target.len() >= limit
        {
            warnings.push(format!(
                "存档恢复：{dev_label} 配方通道数超出上限 {limit}，已丢弃多余通道"
            ));
            break;
        }
        if !candidates.contains(&ch.recipe) {
            warnings.push(format!(
                "存档恢复：{dev_label} 中的配方「{}」不再受当前设备模式支持，已清理",
                CATALOG.recipe(ch.recipe).name
            ));
            continue;
        }
        let max_ticks = (CATALOG.recipe(ch.recipe).duration_secs * 2.0).round() as u32;
        let remaining = if ch.remaining_ticks > max_ticks {
            warnings.push(format!(
                "存档恢复：{dev_label} 配方「{}」剩余耗时 {} ticks 超出周期上限 {}，已裁剪",
                CATALOG.recipe(ch.recipe).name,
                ch.remaining_ticks,
                max_ticks
            ));
            max_ticks
        } else {
            ch.remaining_ticks
        };
        target.push(ActiveChannel {
            recipe: ch.recipe,
            remaining_ticks: remaining,
            output_branch: ch.output_branch,
        });
    }
}

/// 按语义坐标锚点恢复物流节点控制态与稀疏在途格槽，并校验通道物理形态与冷却上限。
fn restore_nodes(world: &mut SimWorld, snapshots: &[NodeSnapshot]) {
    type NodeAnchor<'a> = (
        &'a str,
        ChannelKind,
        LogisticsNodeKind,
        [u16; 2],
        [u16; 2],
        usize,
    );
    let mut index_by_anchor: HashMap<NodeAnchor<'_>, VecDeque<usize>> = HashMap::new();
    for (nid, node) in world.compiled.nodes.iter().enumerate() {
        let zone = world.compiled.bases[node.base_idx].zone.as_str();
        index_by_anchor
            .entry((
                zone,
                node.channel,
                node.kind,
                node.start_pos,
                node.end_pos,
                node.cell_len,
            ))
            .or_default()
            .push_back(nid);
    }

    let mut unmatched = 0usize;
    for ns in snapshots {
        let key = (
            ns.zone.as_str(),
            ns.channel,
            ns.kind,
            ns.start_pos,
            ns.end_pos,
            ns.cell_len,
        );
        let Some(nid) = index_by_anchor.get_mut(&key).and_then(VecDeque::pop_front) else {
            unmatched += 1;
            continue;
        };
        let node = &world.compiled.nodes[nid];
        let state = &mut world.nodes[nid];
        state.out_cursor = if node.outputs.is_empty() {
            0
        } else {
            ns.out_cursor % node.outputs.len()
        };
        state.in_cursor = if node.inputs.is_empty() {
            0
        } else {
            ns.in_cursor % node.inputs.len()
        };
        state.window_quota = ns.window_quota;
        state.window_rem = ns.window_rem;
        state.total_passed = ns.total_passed;

        let max_cd = node.channel.period_ticks();
        let port_kind = match node.channel {
            ChannelKind::Belt => PortKind::Belt,
            ChannelKind::Pipe => PortKind::Pipe,
        };
        for &cell in &ns.cells {
            if cell.offset >= node.cell_len {
                world.restore_warnings.push(format!(
                    "存档恢复：基地 {} 物流节点({},{}) 格槽偏移 {} 越界（长度 {}），已忽略",
                    ns.zone, node.start_pos[0], node.start_pos[1], cell.offset, node.cell_len
                ));
                continue;
            }
            if !item_matches_channel(cell.item, port_kind) {
                world.restore_warnings.push(format!(
                    "存档恢复：基地 {} 物流节点({},{}) 包含与通道形态不匹配的物品「{}」，已清理",
                    ns.zone,
                    node.start_pos[0],
                    node.start_pos[1],
                    CATALOG.item(cell.item).name
                ));
                continue;
            }
            let cooldown = if cell.cooldown > max_cd {
                world.restore_warnings.push(format!(
                    "存档恢复：基地 {} 物流节点({},{}) 格槽冷却 {} 超出通道上限 {max_cd}，已裁剪",
                    ns.zone, node.start_pos[0], node.start_pos[1], cell.cooldown
                ));
                max_cd
            } else {
                cell.cooldown
            };
            world.cells[node.cell_offset + cell.offset] = CellSlot {
                item: Some(cell.item),
                cooldown,
            };
        }
    }

    if unmatched > 0 {
        world.restore_warnings.push(format!(
            "存档恢复：{unmatched} 个物流节点的旧在途状态因布局变动未匹配到对应路径，已安全忽略"
        ));
    }
}

/// 按 `(zone, rect)` 恢复明晦投影阵列余数累加器。
fn restore_formations(world: &mut SimWorld, snapshots: &[FormationSnapshot]) {
    let mut index_by_anchor: HashMap<(&str, [u16; 4]), usize> = HashMap::new();
    for (fid, fz) in world.compiled.formations.iter().enumerate() {
        let zone = world.compiled.bases[fz.base_idx].zone.as_str();
        index_by_anchor.insert((zone, fz.rect), fid);
    }

    for fs in snapshots {
        if let Some(&fid) = index_by_anchor.get(&(fs.zone.as_str(), fs.rect)) {
            world.formation_accum[fid] = fs.accum % 100;
        }
    }
}

/// 将 `ItemBuffer` 按原始槽位顺序转为 `SlotSnapshot` 列表。
fn buffer_to_slots(buf: &ItemBuffer) -> Vec<SlotSnapshot> {
    buf.slots
        .iter()
        .filter(|&&(_, count)| count > 0)
        .map(|&(item, count)| SlotSnapshot { item, count })
        .collect()
}

/// 判定物品物理形态是否与物流通道匹配。
fn item_matches_channel(item: ItemId, kind: PortKind) -> bool {
    kind.accepts(CATALOG.item(item).matter())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factory::{BaseFactory, BuildingPlacement, PathSegment};
    use crate::save::RegionSave;
    use crate::world::{PowerMode, SimOptions};
    use aic_data::{Direction, RecipeId, RegionId};

    fn make_placement(kind: BuildingId, pos: [u16; 2]) -> BuildingPlacement {
        BuildingPlacement {
            kind,
            pos,
            rot: 0,
            mode: None,
            item: None,
            rate: None,
            limit: None,
            disabled: false,
            storage_mode: false,
            initial_items: Default::default(),
            projections: Vec::new(),
            auto_clear: false,
            outputs: Default::default(),
            source: None,
            sink: false,
        }
    }

    /// 反应池恢复不设固定通道上限，显式声明通道上限的设备仍须按上限裁剪。
    #[test]
    fn restore_channels_respects_optional_channel_limit() {
        let candidates = [
            RecipeId::MixLiquidXiranite,
            RecipeId::MixJincaoSolution,
            RecipeId::MixYazhenSolution,
            RecipeId::MixXirconEffluent,
            RecipeId::MixXircon,
        ];
        let source: Vec<ActiveChannelSnapshot> = candidates
            .iter()
            .map(|&recipe| ActiveChannelSnapshot {
                recipe,
                remaining_ticks: 4,
                output_branch: None,
            })
            .collect();

        let mut restored = Vec::new();
        let mut warnings = Vec::new();
        restore_channels(
            &mut restored,
            &source,
            &candidates,
            None,
            "反应池",
            &mut warnings,
        );
        assert_eq!(
            restored.len(),
            candidates.len(),
            "未设上限的反应池应保留全部合法通道"
        );
        assert!(
            warnings.is_empty(),
            "合法通道恢复不应产生告警：{warnings:?}"
        );

        let mut limited = Vec::new();
        let mut limited_warnings = Vec::new();
        restore_channels(
            &mut limited,
            &source,
            &candidates,
            Some(1),
            "单通道设备",
            &mut limited_warnings,
        );
        assert_eq!(limited.len(), 1, "显式通道上限仍应限制恢复数量");
        assert!(
            limited_warnings
                .iter()
                .any(|warning| warning.contains("配方通道数超出上限 1")),
            "裁剪超限通道时应给出中文告警：{limited_warnings:?}"
        );
    }

    /// 校验被手工篡改或布局变动后的脏存档能够鲁棒恢复：
    /// 裁剪溢出库存、清理跨形态非法物品与非法配方通道、保留其余合法运行态并产出清晰中文告警。
    #[test]
    fn dirty_edited_save_recovers_robustly_with_diagnostics() {
        let base = CATALOG.base(RegionId::ValleyIv, "pass").unwrap();
        let factory = BaseFactory {
            buildings: vec![
                make_placement(BuildingId::RelayTower, [0, 0]),
                make_placement(BuildingId::RefiningUnit, [4, 2]),
            ],
            belts: vec![PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[7, 3], [9, 3]],
            }],
            ..BaseFactory::default()
        };

        let mut save = RegionSave::from_bases(RegionId::ValleyIv, &[(base, &factory)]);
        // 1. 注入严重超出地区仓库上限的总仓库存
        save.warehouse.insert(ItemId::OriginiumOre, 999_999_999);
        // 2. 注入被篡改的运行态快照（含非法物品、溢出堆叠、非法配方、超上限冷却、已删设备残留）
        save.runtime = Some(WorldSnapshot {
            tick: 100,
            power_outage: false,
            consecutive_blackout_ticks: 0,
            rng_state: None,
            quotas: BTreeMap::from([(
                ItemId::OriginiumOre,
                QuotaSnapshot {
                    sixth_remainder: 19,
                    available: 5,
                },
            )]),
            devices: vec![
                DeviceSnapshot {
                    zone: "pass".to_string(),
                    kind: BuildingId::RefiningUnit,
                    pos: [4, 2],
                    inputs: vec![
                        // 非法液态物品（常规精炼炉固态模式不应接收清水）
                        SlotSnapshot {
                            item: ItemId::WaterClean,
                            count: 10,
                        },
                        // 合法矿石但数量严重溢出单槽堆叠上限 50
                        SlotSnapshot {
                            item: ItemId::OriginiumOre,
                            count: 500,
                        },
                    ],
                    outputs: Vec::new(),
                    activation: Vec::new(),
                    active_ticks: 20,
                    activation_channels: Vec::new(),
                    active_emission: None,
                    channels: vec![ActiveChannelSnapshot {
                        // 水泵抽水配方不属于精炼炉，应被清理
                        recipe: RecipeId::PumpCleanWater,
                        remaining_ticks: 10,
                        output_branch: None,
                    }],
                    out_cursor: 99,
                    port_cooldowns: vec![99],
                },
                // 已从基地删除的幽灵设备快照
                DeviceSnapshot {
                    zone: "pass".to_string(),
                    kind: BuildingId::ShreddingUnit,
                    pos: [25, 25],
                    inputs: Vec::new(),
                    outputs: Vec::new(),
                    activation: Vec::new(),
                    active_ticks: 0,
                    activation_channels: Vec::new(),
                    active_emission: None,
                    channels: Vec::new(),
                    out_cursor: 0,
                    port_cooldowns: Vec::new(),
                },
            ],
            nodes: vec![NodeSnapshot {
                zone: "pass".to_string(),
                channel: ChannelKind::Belt,
                kind: LogisticsNodeKind::BeltSegment,
                start_pos: [7, 3],
                end_pos: [9, 3],
                cell_len: 3,
                out_cursor: 0,
                in_cursor: 0,
                window_quota: 0,
                window_rem: 0,
                total_passed: 0,
                cells: vec![
                    // 非法：液态塞上传送带
                    CellSnapshot {
                        offset: 0,
                        item: ItemId::WaterClean,
                        cooldown: 1,
                    },
                    // 合法物品但冷却值溢出（传送带周期上限为 4）
                    CellSnapshot {
                        offset: 1,
                        item: ItemId::Origocrust,
                        cooldown: 99,
                    },
                    // 越界偏移
                    CellSnapshot {
                        offset: 8,
                        item: ItemId::Origocrust,
                        cooldown: 1,
                    },
                ],
            }],
            formations: Vec::new(),
        });

        let (report, next_save) = save
            .simulate(SimOptions {
                duration_secs: 20,
                warmup_secs: 0,
                power_mode: PowerMode::Infinite,
                ..SimOptions::default()
            })
            .expect("脏存档应通过鲁棒恢复顺利推进而不崩溃");

        let cap = CATALOG.region(RegionId::ValleyIv).warehouse_cap_per_item as u64;
        assert!(
            *next_save.warehouse.get(&ItemId::OriginiumOre).unwrap_or(&0) <= cap,
            "总仓溢出库存应已被安全裁剪至上限 {cap}"
        );
        assert!(
            report.warnings.iter().any(|w| w.contains("超出地区上限")),
            "应产出总仓溢出裁剪告警：{:?}",
            report.warnings
        );
        assert!(
            report.warnings.iter().any(|w| w.contains("不合法物品")),
            "应产出设备非法物品清理告警：{:?}",
            report.warnings
        );
        assert!(
            report.warnings.iter().any(|w| w.contains("超出堆叠上限")),
            "应产出设备堆叠溢出裁剪告警：{:?}",
            report.warnings
        );
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("不再受当前设备模式支持")),
            "应产出非法配方通道清理告警：{:?}",
            report.warnings
        );
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("与通道形态不匹配")),
            "应产出传送带非法液态物品清理告警：{:?}",
            report.warnings
        );
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("未匹配到对应位置")),
            "应产出已删设备快照忽略告警：{:?}",
            report.warnings
        );
        // 合法的源矿在裁剪至 50 后仍应正常由精炼炉烧制出晶体外壳
        assert!(
            report
                .item_stat(ItemId::Origocrust)
                .is_some_and(|s| s.produced_per_min > 0.0),
            "合法缓存经裁剪恢复后应继续正常生产"
        );
    }
}
