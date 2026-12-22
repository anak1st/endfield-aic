//! 设备物理运行态的语义锚点匹配、白名单与容量清洗恢复。

use std::collections::{BTreeMap, HashMap, VecDeque};

use aic_data::{BuildingId, CATALOG, ItemId, ItemMatter, RecipeId};

use crate::compiler::{CompiledDevice, DeviceBehavior, port_period_ticks};
use crate::primitives::{
    ACTIVATION_BUFFER_CAP, ACTIVATION_MAX_ENERGY, ItemBuffer, REACTOR_MAX_RECENT_RECIPES,
    RECENT_RECIPE_TTL_TICKS, RecentRecipe, SlotLimit, TICKS_PER_SEC, matter_label,
};
use crate::save::schema::{ActiveChannelSnapshot, DeviceSnapshot, SlotSnapshot};
use crate::world::{ActiveChannel, DeviceState, SimWorld};

/// 按 `(zone, kind, pos)` 语义锚点恢复全部设备物理状态，并对非法物品、容量溢出与不兼容通道做安全清洗。
pub(super) fn restore_devices(world: &mut SimWorld, snapshots: &[DeviceSnapshot]) {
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
        world.devices[dev_idx] = DeviceState {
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
    st: &mut DeviceState,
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
            let label = matter_label(*accepted_matter);
            for &SlotSnapshot { item, count } in &ds.inputs {
                if count == 0 {
                    continue;
                }
                if CATALOG.item(item).matter() != *accepted_matter {
                    warnings.push(format!(
                        "存档恢复：{dev_label} 仅允许存放{label}物品，已丢弃「{}」x{count}",
                        CATALOG.item(item).name
                    ));
                    continue;
                }
                let accepted = st
                    .inputs
                    .add_slotted_clamped(item, count, *slot_cap, *slot_count);
                let dropped = count - accepted;
                if dropped > 0 {
                    warnings.push(format!(
                        "存档恢复：{dev_label} 缓存容量溢出，「{}」已裁剪丢弃 {dropped} 件",
                        CATALOG.item(item).name
                    ));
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
pub(super) fn restore_channels(
    target: &mut Vec<ActiveChannel>,
    src: &[ActiveChannelSnapshot],
    candidates: &[RecipeId],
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
        let max_ticks =
            (CATALOG.recipe(ch.recipe).duration_secs * TICKS_PER_SEC as f64).round() as u32;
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
    allowed_recipes: &[RecipeId],
    max_entries: usize,
    world_tick: u64,
) {
    let fallback_tick = world_tick.saturating_sub(1);
    let mut by_recipe: BTreeMap<RecipeId, u64> = BTreeMap::new();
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
