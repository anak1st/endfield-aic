//! 仿真世界与存档运行态快照之间的拍摄（`capture`）与鲁棒恢复（`restore`）。
//!
//! 恢复过程采用「按语义坐标锚点对齐 + 逐项合法性清洗」策略：
//! - 拓扑与数据完好时，可逐 tick 精确恢复运行态；
//! - 若存档文件经过手工编辑或蓝图增删，自动裁剪溢出数值、剔除非法物理形态物品与不兼容配方通道，
//!   并将全部修复动作记录为可读中文告警，而不是因单点不一致使整份存档不可用。

use std::collections::{BTreeMap, HashMap, VecDeque};

use aic_data::{
    BuildingId, CATALOG, ItemId, ItemMatter, PortKind, REBUILDING_SUPPLY_ITEM_CAPACITY,
    REBUILDING_SUPPLY_QUOTAS,
};

use crate::compiler::{
    CompiledDevice, CompiledNode, DeviceBehavior, LogisticsNodeKind, port_period_ticks,
};
use crate::save::schema::{
    ActiveChannelSnapshot, CellSnapshot, DeviceSnapshot, NodeSnapshot, QuotaSnapshot, SlotSnapshot,
    WorldSnapshot,
};
use crate::world::{
    ACTIVATION_BUFFER_CAP, ACTIVATION_MAX_ENERGY, ActiveChannel, CellSlot, ItemBuffer, NodeState,
    PowerMode, REACTOR_MAX_RECENT_RECIPES, RECENT_RECIPE_TTL_TICKS, RecentRecipe, SimWorld,
    SlotLimit,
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

/// 将外部存档中的 `WorldSnapshot` 鲁棒恢复到已编译的 `SimWorld` 中。
///
/// 恢复步骤：
/// 1. 恢复世界时钟与电网断电状态（无限电力模式自动清除断电标记）；
/// 2. 按物品标识恢复地区有限资源配额池，自动归并异常 `1/6` 余数并忽略非限额物品；
/// 3. 恢复全区共享的重建供应端口任务物品缓存；
/// 4. 按 `(zone, kind, pos)` 语义锚点恢复各设备缓存、配方通道、激活态与端口冷却，并逐项校验白名单与槽位容量；
/// 5. 按 `(zone, channel, kind, start_pos, end_pos, cell_len)` 恢复各物流节点状态与在途格槽，剔除跨形态物品与溢出冷却。
pub fn restore_world_snapshot(world: &mut SimWorld, snap: &WorldSnapshot) {
    // 1. 世界时钟、随机状态与电网状态
    world.tick = snap.tick;
    world.rng_state = snap.rng_state;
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

    // 3. 恢复重建供应共享仓库（仅保留合法任务物品并按单品种容量上限钳位）
    world.rebuilding_supply.clear();
    let max_cap = u64::from(REBUILDING_SUPPLY_ITEM_CAPACITY);
    for (&item, &count) in &snap.rebuilding_supply {
        if count == 0 {
            continue;
        }
        let is_quota_item = REBUILDING_SUPPLY_QUOTAS.iter().any(|q| q.item == item);
        if !is_quota_item {
            world.restore_warnings.push(format!(
                "存档恢复：重建供应缓存中的物品「{}」不是重建任务物品，已忽略",
                CATALOG.item(item).name
            ));
            continue;
        }
        let clamped = count.min(max_cap);
        if clamped < count {
            world.restore_warnings.push(format!(
                "存档恢复：重建供应缓存中的「{}」数量 {} 超出上限 {}，已截断",
                CATALOG.item(item).name,
                count,
                max_cap
            ));
        }
        world.rebuilding_supply.insert(item, clamped);
    }

    // 4. 设备物理运行态按语义锚点匹配与清洗恢复
    restore_devices(world, &snap.devices);

    // 5. 物流节点与稀疏在途格槽按语义锚点匹配与清洗恢复
    restore_nodes(world, &snap.nodes);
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

    // 只要存档携带运行态快照，实时设备缓存就完全以快照为准：
    // 先无条件清空全部冷启动预装态，再按语义锚点回填，避免“总仓按快照清空、设备却残留预装料”的混合中间态。
    for (dev_idx, dev) in world.compiled.devices.iter().enumerate() {
        world.devices[dev_idx] = crate::world::DeviceState {
            port_cooldowns: vec![0; dev.ports.len()],
            ..Default::default()
        };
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
            world.tick,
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

/// 清洗并恢复单台设备的缓存、激活态、配方通道与端口冷却。
fn restore_single_device(
    dev: &CompiledDevice,
    ds: &DeviceSnapshot,
    world_tick: u64,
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
    st.activation_energy = 0;
    st.active_environment = None;
    st.channels.clear();
    st.recent_recipes.clear();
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
                restore_activation_energy(
                    &mut st.activation_energy,
                    ds.activation_energy,
                    &dev_label,
                    warnings,
                );
            } else if !ds.activation.is_empty() || ds.activation_energy > 0 {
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
            restore_recent_recipes(
                &mut st.recent_recipes,
                &st.channels,
                ds,
                candidate_recipes,
                1,
                world_tick,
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
                            .any(|&rid| CATALOG.recipe(rid).produces_item(item))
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
            restore_recent_recipes(
                &mut st.recent_recipes,
                &st.channels,
                ds,
                candidate_recipes,
                REACTOR_MAX_RECENT_RECIPES,
                world_tick,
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
            restore_recent_recipes(
                &mut st.recent_recipes,
                &st.channels,
                ds,
                candidate_recipes,
                1,
                world_tick,
            );
        }
        DeviceBehavior::EnvironmentEmitter {
            maintenance_recipes,
            accepted_gases,
            ..
        } => {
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
            restore_activation_energy(
                &mut st.activation_energy,
                ds.activation_energy,
                &dev_label,
                warnings,
            );
            restore_recent_recipes(
                &mut st.recent_recipes,
                &st.channels,
                ds,
                maintenance_recipes,
                1,
                world_tick,
            );
            let restored_last = st.last_recipe();
            if st.is_activated() {
                if let Some(env) = ds.active_environment {
                    let matching_recipes: Vec<_> = maintenance_recipes
                        .iter()
                        .copied()
                        .filter(|&rid| CATALOG.recipe(rid).kind.emitted_environment() == Some(env))
                        .collect();
                    let gas_matches = st.activation.slots.is_empty()
                        || matching_recipes.iter().any(|&rid| {
                            CATALOG.recipe(rid).inputs.iter().any(|inp| {
                                st.activation
                                    .slots
                                    .iter()
                                    .any(|&(it, cnt)| cnt > 0 && it == inp.item)
                            })
                        });
                    if matching_recipes.is_empty() || !gas_matches {
                        warnings.push(format!(
                            "存档恢复：{dev_label} 的活跃环境 {env:?} 与维持配方或当前供气不匹配，已清除"
                        ));
                    } else {
                        st.active_environment = Some(env);
                    }
                } else if let Some(env) =
                    restored_last.and_then(|rid| CATALOG.recipe(rid).kind.emitted_environment())
                {
                    st.active_environment = Some(env);
                }
            }
            if let Some(active_env) = st.active_environment {
                st.recent_recipes.retain(|entry| {
                    CATALOG.recipe(entry.recipe).kind.emitted_environment() == Some(active_env)
                });
            }
        }
        DeviceBehavior::FormationEmitter {
            maintenance_recipes,
            accepted_gases,
            ..
        } => {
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
            restore_activation_energy(
                &mut st.activation_energy,
                ds.activation_energy,
                &dev_label,
                warnings,
            );
            if ds.active_environment.is_some() {
                warnings.push(format!(
                    "存档恢复：{dev_label} 为阵列来源设备，不支持气体环境状态，已忽略"
                ));
            }
            restore_recent_recipes(
                &mut st.recent_recipes,
                &st.channels,
                ds,
                maintenance_recipes,
                1,
                world_tick,
            );
        }
        DeviceBehavior::LocalStorage {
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
        DeviceBehavior::ConduitInlet { capacity, .. }
        | DeviceBehavior::ConduitOutlet { capacity, .. } => {
            fill_checked_buffer(
                &mut st.inputs,
                &ds.inputs,
                *capacity,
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
        let max_cd = port_period_ticks(dev.ports[p_idx].kind);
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

/// 校验并恢复激活口能量，超出漏桶上限时裁剪并记告警。
fn restore_activation_energy(
    target: &mut u32,
    energy: u32,
    dev_label: &str,
    warnings: &mut Vec<String>,
) {
    if energy > ACTIVATION_MAX_ENERGY {
        warnings.push(format!(
            "存档恢复：{dev_label} 激活能量 {energy} 超出上限 {ACTIVATION_MAX_ENERGY}，已裁剪"
        ));
        *target = ACTIVATION_MAX_ENERGY;
    } else {
        *target = energy;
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
        let recipe = CATALOG.recipe(ch.recipe);
        let outcome_index = match ch.outcome_index {
            Some(index) if usize::from(index) < recipe.outputs.len() => Some(index),
            Some(index) => {
                warnings.push(format!(
                    "存档恢复：{dev_label} 配方「{}」的产出结果下标 {} 超出当前结果数 {}，已清除",
                    recipe.name,
                    index,
                    recipe.outputs.len()
                ));
                None
            }
            None => None,
        };
        target.push(ActiveChannel {
            recipe: ch.recipe,
            remaining_ticks: remaining,
            outcome_index,
        });
    }
}

/// 恢复设备的近期配方记录：钳位未来拍号、剔除非法或已满 10 分钟过期的条目，并补齐当前活跃通道。
fn restore_recent_recipes(
    target: &mut Vec<RecentRecipe>,
    active_channels: &[ActiveChannel],
    ds: &DeviceSnapshot,
    allowed_recipes: &[aic_data::RecipeId],
    max_entries: usize,
    world_tick: u64,
) {
    let fallback_tick = world_tick.saturating_sub(1);
    let mut by_recipe: BTreeMap<aic_data::RecipeId, u64> = BTreeMap::new();
    for &entry in &ds.recent_recipes {
        if !allowed_recipes.contains(&entry.recipe) {
            continue;
        }
        let clamped_tick = entry.last_active_tick.min(world_tick);
        if world_tick.saturating_sub(clamped_tick) >= RECENT_RECIPE_TTL_TICKS {
            continue;
        }
        by_recipe
            .entry(entry.recipe)
            .and_modify(|t| *t = (*t).max(clamped_tick))
            .or_insert(clamped_tick);
    }
    for ch in active_channels {
        if allowed_recipes.contains(&ch.recipe) {
            by_recipe.entry(ch.recipe).or_insert(fallback_tick);
        }
    }

    let mut entries: Vec<RecentRecipe> = by_recipe
        .into_iter()
        .map(|(recipe, last_active_tick)| RecentRecipe {
            recipe,
            last_active_tick,
        })
        .collect();
    while entries.len() > max_entries {
        let victim = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| !active_channels.iter().any(|ch| ch.recipe == entry.recipe))
            .min_by_key(|(_, entry)| entry.last_active_tick)
            .map(|(idx, _)| idx);
        let Some(idx) = victim else {
            break;
        };
        entries.remove(idx);
    }
    *target = entries;
}

/// 按语义坐标锚点恢复物流节点控制态与稀疏在途格槽，并校验通道物理形态与冷却上限。
fn restore_nodes(world: &mut SimWorld, snapshots: &[NodeSnapshot]) {
    type NodeAnchor<'a> = (
        &'a str,
        PortKind,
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

    // 物流运行态以快照为准：清空全部格槽与控制态后再按锚点回填，
    // 避免零状态节点或旧运行态残留绕过清洗。
    for cell in &mut world.cells {
        *cell = CellSlot::default();
    }
    for state in &mut world.nodes {
        *state = NodeState::default();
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
        restore_node_control(node, ns, state, &mut world.restore_warnings);

        let max_cd = port_period_ticks(node.channel);
        let port_kind = node.channel;
        let mut seen_offsets = vec![false; node.cell_len];
        for &cell in &ns.cells {
            if cell.offset >= node.cell_len {
                world.restore_warnings.push(format!(
                    "存档恢复：基地 {} 物流节点({},{}) 格槽偏移 {} 越界（长度 {}），已忽略",
                    ns.zone, node.start_pos[0], node.start_pos[1], cell.offset, node.cell_len
                ));
                continue;
            }
            if std::mem::replace(&mut seen_offsets[cell.offset], true) {
                world.restore_warnings.push(format!(
                    "存档恢复：基地 {} 物流节点({},{}) 的格槽偏移 {} 重复，已忽略后出现的条目",
                    ns.zone, node.start_pos[0], node.start_pos[1], cell.offset
                ));
                continue;
            }
            if !port_kind.accepts(CATALOG.item(cell.item).matter()) {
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

/// 按节点类型、限流速率与定量上限校验并恢复控制计数，忽略不适用于该节点的脏字段。
fn restore_node_control(
    node: &CompiledNode,
    ns: &NodeSnapshot,
    state: &mut NodeState,
    warnings: &mut Vec<String>,
) {
    let label = format!(
        "基地 {} 物流节点({},{})",
        ns.zone, node.start_pos[0], node.start_pos[1]
    );
    let admission = node.kind == LogisticsNodeKind::Admission;

    if let Some(rate) = node.rate_limit_per_min.filter(|_| admission) {
        let max_quota = rate.div_ceil(6);
        if ns.window_quota > max_quota {
            warnings.push(format!(
                "存档恢复：{label} 准入口窗口配额 {} 超过当前速率上限 {max_quota}，已裁剪",
                ns.window_quota
            ));
        }
        state.window_quota = ns.window_quota.min(max_quota);
        if ns.window_rem >= 6 {
            warnings.push(format!(
                "存档恢复：{label} 准入口 1/6 余数 {} 超出范围，已规范到 0..6",
                ns.window_rem
            ));
        }
        state.window_rem = ns.window_rem % 6;
    } else if ns.window_quota != 0 || ns.window_rem != 0 {
        warnings.push(format!(
            "存档恢复：{label} 未配置有效限流却带有窗口配额/余数，已清零"
        ));
    }

    if let Some(limit) = node.total_limit.filter(|_| admission) {
        if ns.total_passed > limit {
            warnings.push(format!(
                "存档恢复：{label} 累计通行 {} 超过定量上限 {limit}，已裁剪",
                ns.total_passed
            ));
        }
        state.total_passed = ns.total_passed.min(limit);
    } else if ns.total_passed != 0 {
        warnings.push(format!(
            "存档恢复：{label} 未配置定量上限却带有累计通行量，已清零"
        ));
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
            formations: Vec::new(),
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
                outcome_index: None,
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

    /// 全区共享的重建仓库应以当前格式原样往返。
    #[test]
    fn shared_rebuilding_store_roundtrips_through_snapshot() {
        let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
        let factory = BaseFactory {
            buildings: vec![make_placement(BuildingId::RebuildingSupplyPort, [4, 2])],
            ..BaseFactory::default()
        };
        let mut save = RegionSave::from_bases(RegionId::Wuling, &[(base, &factory)]);
        let allowed = ItemId::CupkgLuminariteComponent;
        let cube = ItemId::CupriumBrightCube;
        save.runtime = Some(WorldSnapshot {
            tick: 7,
            rebuilding_supply: BTreeMap::from([(allowed, 5), (cube, 8000)]),
            ..WorldSnapshot::default()
        });

        let world = save
            .into_world(SimOptions {
                power_mode: PowerMode::Infinite,
                ..SimOptions::default()
            })
            .expect("带共享重建缓存的存档应能恢复");
        assert_eq!(world.rebuilding_supply().get(&allowed), Some(&5));
        assert_eq!(world.rebuilding_supply().get(&cube), Some(&8000));

        let roundtrip = world.capture_save(BTreeMap::from([("city".to_string(), factory)]));
        let snapshot = roundtrip.runtime.expect("运行态应随存档保存");
        assert_eq!(
            snapshot.rebuilding_supply,
            BTreeMap::from([(allowed, 5), (cube, 8000)]),
            "共享重建缓存应完整写入下一份快照"
        );
    }

    /// 被手工篡改的重建供应缓存应剔除非任务物品并截断超上限数量，同时输出恢复告警。
    #[test]
    fn dirty_rebuilding_supply_is_sanitized_with_warnings() {
        let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
        let factory = BaseFactory {
            buildings: vec![make_placement(BuildingId::RebuildingSupplyPort, [4, 2])],
            ..BaseFactory::default()
        };
        let mut save = RegionSave::from_bases(RegionId::Wuling, &[(base, &factory)]);
        let cap = u64::from(REBUILDING_SUPPLY_ITEM_CAPACITY);
        save.runtime = Some(WorldSnapshot {
            tick: 10,
            rebuilding_supply: BTreeMap::from([
                (ItemId::CupkgLuminariteComponent, cap + 500),
                (ItemId::OriginiumOre, 42),
                (ItemId::CupriumBrightCube, 0),
            ]),
            ..WorldSnapshot::default()
        });

        let world = save
            .into_world(SimOptions {
                power_mode: PowerMode::Infinite,
                ..SimOptions::default()
            })
            .expect("脏重建供应快照应能清洗恢复");
        assert_eq!(
            world.rebuilding_supply(),
            &BTreeMap::from([(ItemId::CupkgLuminariteComponent, cap)]),
            "应仅保留合法任务物品并钳位到上限"
        );
        assert!(
            world
                .restore_warnings()
                .iter()
                .any(|w| w.contains("不是重建任务物品")),
            "剔除非任务物品时应给出告警：{:?}",
            world.restore_warnings()
        );
        assert!(
            world
                .restore_warnings()
                .iter()
                .any(|w| w.contains("超出上限")),
            "超上限截断时应给出告警：{:?}",
            world.restore_warnings()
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
            rng_state: 0,
            rebuilding_supply: BTreeMap::new(),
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
                    activation_energy: 20,
                    active_environment: None,
                    channels: vec![ActiveChannelSnapshot {
                        // 水泵抽水配方不属于精炼炉，应被清理
                        recipe: RecipeId::PumpCleanWater,
                        remaining_ticks: 10,
                        outcome_index: None,
                    }],
                    recent_recipes: Vec::new(),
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
                    activation_energy: 0,
                    active_environment: None,
                    channels: Vec::new(),
                    recent_recipes: Vec::new(),
                    out_cursor: 0,
                    port_cooldowns: Vec::new(),
                },
            ],
            nodes: vec![NodeSnapshot {
                zone: "pass".to_string(),
                channel: PortKind::Belt,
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

    /// 准入口窗口配额、余数与累计通行量必须按当前节点配置夹取，不适用节点不得残留脏计数。
    #[test]
    fn restore_node_control_clamps_admission_counters_and_clears_irrelevant_fields() {
        let admission = CompiledNode {
            base_idx: 0,
            channel: PortKind::Belt,
            kind: LogisticsNodeKind::Admission,
            building_kind: Some(BuildingId::BeltAdmission),
            start_pos: [2, 2],
            end_pos: [2, 2],
            cell_offset: 0,
            cell_len: 1,
            cell_positions: vec![[2, 2]],
            placement_order: 0,
            item_filter: None,
            rate_limit_per_min: Some(12),
            total_limit: Some(3),
            external_source: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
        };
        let snapshot = NodeSnapshot {
            zone: "city".to_string(),
            channel: PortKind::Belt,
            kind: LogisticsNodeKind::Admission,
            start_pos: [2, 2],
            end_pos: [2, 2],
            cell_len: 1,
            out_cursor: 0,
            in_cursor: 0,
            window_quota: 999,
            window_rem: 17,
            total_passed: 999,
            cells: Vec::new(),
        };
        let mut state = NodeState::default();
        let mut warnings = Vec::new();
        restore_node_control(&admission, &snapshot, &mut state, &mut warnings);
        assert_eq!(state.window_quota, 2, "12/min 每 10 秒窗口最多发放 2 件");
        assert_eq!(state.window_rem, 5, "1/6 余数应规范到 0..6");
        assert_eq!(state.total_passed, 3, "累计通行量不得超过当前定量上限");
        assert_eq!(
            warnings.len(),
            3,
            "三项被裁剪字段都应有中文告警：{warnings:?}"
        );

        let mut valid = NodeState::default();
        let mut valid_snapshot = snapshot.clone();
        valid_snapshot.window_quota = 2;
        valid_snapshot.window_rem = 4;
        valid_snapshot.total_passed = 2;
        let mut valid_warnings = Vec::new();
        restore_node_control(&admission, &valid_snapshot, &mut valid, &mut valid_warnings);
        assert_eq!(valid.window_quota, 2);
        assert_eq!(valid.window_rem, 4);
        assert_eq!(valid.total_passed, 2);
        assert!(
            valid_warnings.is_empty(),
            "合法计数恢复不应改值或告警：{valid_warnings:?}"
        );

        let splitter = CompiledNode {
            kind: LogisticsNodeKind::Splitter,
            building_kind: Some(BuildingId::BeltSplitter),
            rate_limit_per_min: None,
            total_limit: None,
            ..admission.clone()
        };
        let dirty_splitter = NodeSnapshot {
            kind: LogisticsNodeKind::Splitter,
            window_quota: 7,
            window_rem: 4,
            total_passed: 9,
            ..snapshot.clone()
        };
        let mut splitter_state = NodeState::default();
        let mut splitter_warnings = Vec::new();
        restore_node_control(
            &splitter,
            &dirty_splitter,
            &mut splitter_state,
            &mut splitter_warnings,
        );
        assert_eq!(splitter_state.window_quota, 0);
        assert_eq!(splitter_state.window_rem, 0);
        assert_eq!(splitter_state.total_passed, 0);
        assert!(
            splitter_warnings
                .iter()
                .any(|w| w.contains("未配置有效限流"))
                && splitter_warnings
                    .iter()
                    .any(|w| w.contains("未配置定量上限")),
            "不适用字段应清零并给出告警：{splitter_warnings:?}"
        );

        let mut no_rate = NodeState::default();
        let mut no_rate_snapshot = snapshot.clone();
        no_rate_snapshot.window_quota = 5;
        no_rate_snapshot.window_rem = 2;
        no_rate_snapshot.total_passed = 0;
        let mut no_rate_warnings = Vec::new();
        let unlimited = CompiledNode {
            rate_limit_per_min: None,
            ..admission.clone()
        };
        restore_node_control(
            &unlimited,
            &no_rate_snapshot,
            &mut no_rate,
            &mut no_rate_warnings,
        );
        assert_eq!(no_rate.window_quota, 0, "无限流配置时不得接受配额快照");
        assert_eq!(no_rate.window_rem, 0);
        assert!(
            no_rate_warnings
                .iter()
                .any(|w| w.contains("未配置有效限流")),
            "忽略无主窗口计数时应告警：{no_rate_warnings:?}"
        );
    }
}
