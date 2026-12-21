//! 近期配方通道展示、精确停滞诊断与阵列虚拟设备通道观测。
//!
//! 规则：
//! - 单通道设备（生产机、热能池、气体散布机、明晦炉）：一个槽位保存当前或最近配方，
//!   切换新配方时立即覆盖；模式变化后不属于当前候选集的旧配方会被清除；
//! - 多通道反应池：按 `RecipeId` 去重，上限 `REACTOR_MAX_STICKY_CHANNELS` 条；活跃通道
//!   不淘汰，空闲后按最久未活跃顺序 LRU 淘汰，候选集变化时同步清除失效配方；
//! - 5×5 阵列虚拟设备：按转化输入物品去重记录当前或最近出现过的通道；区内无带格、
//!   失去理论阵列或新相位不再支持该输入时清除，不按事件次数增长。

use std::collections::{BTreeMap, BTreeSet};

use aic_data::{
    CATALOG, FormationKind, ItemId, REBUILDING_SUPPLY_RECIPE, RecipeDef, RecipeId, RecipeKind,
    formation_rule,
};
use aic_sim::compiler::{CompiledDevice, CompiledFormationZone, DeviceBehavior};
use aic_sim::formation::{FormationState, active_layers, theoretical_layers};
use aic_sim::world::{
    DeviceState, ItemBuffer, REACTOR_MAX_RECENT_RECIPES, RECENT_RECIPE_TTL_TICKS,
};
use aic_sim::{SimWorld, TICKS_PER_SEC};

use crate::session::protocol::{ChannelHaltReason, ChannelProgressFrame};
use crate::session::telemetry::stable::{DEFAULT_HOLD_TICKS, StableState};

/// 反应池活跃加最近配方缓存的上限条数。
pub const REACTOR_MAX_STICKY_CHANNELS: usize = REACTOR_MAX_RECENT_RECIPES;

/// 单条设备或阵列的近期配方通道缓存。
#[derive(Debug, Clone)]
pub struct StickyChannel {
    /// 记忆的配方标识。
    pub recipe: RecipeId,
    /// 最近观测到的剩余拍数。
    pub remaining_ticks: u32,
    /// 经去抖后的停滞原因（`None` 表示运行中）。
    pub halt: StableState<Option<ChannelHaltReason>>,
    /// 最近一次处于物理活跃态的拍号（反应池 LRU 淘汰依据）。
    pub last_active_tick: u64,
}

/// 单台设备的配方通道记忆模型。
#[derive(Debug, Clone)]
pub enum DeviceChannelMemory {
    /// 无配方通道的设备（仓储、暗管、供电桩等）。
    None,
    /// 单通道近期配方记忆（动态切换立即覆盖，空闲满 10 分钟淘汰）。
    Single(Option<StickyChannel>),
    /// 多通道反应池的活跃与有界最近配方（按配方定义序排列，空闲满 10 分钟淘汰）。
    Reactor(BTreeMap<RecipeId, StickyChannel>),
    /// 重建供应端口的联合任务交付通道（经去抖后的停滞状态）。
    RebuildingSupply(StableState<Option<ChannelHaltReason>>),
}

impl DeviceChannelMemory {
    /// 从当前物理世界为单台设备初始化通道记忆（读档时直接沿用持久化 `recent_recipes` 与在运行通道）。
    pub fn from_world(world: &SimWorld, dev_idx: usize) -> Self {
        let dev = &world.compiled().devices[dev_idx];
        let st = &world.device_states()[dev_idx];
        let tick = world.tick();
        match &dev.behavior {
            DeviceBehavior::Machine { .. }
            | DeviceBehavior::ThermalGenerator { .. }
            | DeviceBehavior::EnvironmentEmitter { .. }
            | DeviceBehavior::FormationEmitter { .. } => {
                let initial = active_single_channel(dev, st)
                    .filter(|&(recipe, _)| recipe_allowed_for_device(dev, recipe))
                    .map(|(recipe, remaining_ticks)| {
                        let (raw_halt, _) = raw_active_halt(world, dev, remaining_ticks);
                        StickyChannel {
                            recipe,
                            remaining_ticks,
                            halt: StableState::new(raw_halt, DEFAULT_HOLD_TICKS),
                            last_active_tick: tick,
                        }
                    });
                let sticky = initial.or_else(|| {
                    st.recent_recipes
                        .iter()
                        .copied()
                        .filter(|entry| {
                            recipe_allowed_for_device(dev, entry.recipe)
                                && tick.saturating_sub(entry.last_active_tick)
                                    < RECENT_RECIPE_TTL_TICKS
                        })
                        .max_by_key(|entry| entry.last_active_tick)
                        .map(|entry| {
                            let (raw_halt, _) = raw_idle_halt(world, dev, st, entry.recipe);
                            StickyChannel {
                                recipe: entry.recipe,
                                remaining_ticks: recipe_total_ticks(entry.recipe),
                                halt: StableState::new(Some(raw_halt), DEFAULT_HOLD_TICKS),
                                last_active_tick: entry.last_active_tick.min(tick),
                            }
                        })
                });
                Self::Single(sticky)
            }
            DeviceBehavior::Reactor { .. } => {
                let mut map = BTreeMap::new();
                for ch in st
                    .channels
                    .iter()
                    .filter(|ch| recipe_allowed_for_device(dev, ch.recipe))
                {
                    let (raw_halt, _) = raw_active_halt(world, dev, ch.remaining_ticks);
                    map.insert(
                        ch.recipe,
                        StickyChannel {
                            recipe: ch.recipe,
                            remaining_ticks: ch.remaining_ticks,
                            halt: StableState::new(raw_halt, DEFAULT_HOLD_TICKS),
                            last_active_tick: tick,
                        },
                    );
                }
                for &entry in &st.recent_recipes {
                    if map.contains_key(&entry.recipe)
                        || !recipe_allowed_for_device(dev, entry.recipe)
                        || tick.saturating_sub(entry.last_active_tick) >= RECENT_RECIPE_TTL_TICKS
                    {
                        continue;
                    }
                    let (raw_halt, _) = raw_idle_halt(world, dev, st, entry.recipe);
                    map.insert(
                        entry.recipe,
                        StickyChannel {
                            recipe: entry.recipe,
                            remaining_ticks: recipe_total_ticks(entry.recipe),
                            halt: StableState::new(Some(raw_halt), DEFAULT_HOLD_TICKS),
                            last_active_tick: entry.last_active_tick.min(tick),
                        },
                    );
                }
                Self::Reactor(map)
            }
            DeviceBehavior::RebuildingSupplyPort { quotas, .. } => {
                let (raw_halt, _) = raw_rebuilding_halt(world, dev, quotas);
                Self::RebuildingSupply(StableState::new(raw_halt, DEFAULT_HOLD_TICKS))
            }
            _ => Self::None,
        }
    }

    /// 每拍更新设备的通道记忆与停滞状态（统一按 10 分钟空闲时长淘汰历史配方）。
    pub fn observe(&mut self, world: &SimWorld, dev_idx: usize) {
        let dev = &world.compiled().devices[dev_idx];
        let st = &world.device_states()[dev_idx];
        let tick = world.tick();
        match self {
            Self::None => {}
            Self::RebuildingSupply(halt_state) => {
                if let DeviceBehavior::RebuildingSupplyPort { quotas, .. } = &dev.behavior {
                    let (raw_halt, immediate) = raw_rebuilding_halt(world, dev, quotas);
                    halt_state.update(raw_halt, immediate);
                }
            }
            Self::Single(slot) => {
                if let Some((recipe, remaining_ticks)) = active_single_channel(dev, st) {
                    let (raw_halt, immediate) = raw_active_halt(world, dev, remaining_ticks);
                    match slot {
                        Some(entry) if entry.recipe == recipe => {
                            entry.remaining_ticks = remaining_ticks;
                            entry.last_active_tick = tick;
                            entry.halt.update(raw_halt, immediate);
                        }
                        _ => {
                            // 首次启动或动态配方切换：立即覆盖旧记录并无延迟进入当前状态。
                            *slot = Some(StickyChannel {
                                recipe,
                                remaining_ticks,
                                halt: StableState::new(raw_halt, DEFAULT_HOLD_TICKS),
                                last_active_tick: tick,
                            });
                        }
                    }
                } else {
                    // 物理通道为空时保留最近一条；模式不兼容或空闲满 10 分钟则自动淘汰。
                    if slot.as_ref().is_some_and(|entry| {
                        !recipe_allowed_for_device(dev, entry.recipe)
                            || tick.saturating_sub(entry.last_active_tick)
                                >= RECENT_RECIPE_TTL_TICKS
                    }) {
                        *slot = None;
                    }
                    if slot.is_none()
                        && let Some(entry) = st
                            .recent_recipes
                            .iter()
                            .copied()
                            .filter(|entry| {
                                recipe_allowed_for_device(dev, entry.recipe)
                                    && tick.saturating_sub(entry.last_active_tick)
                                        < RECENT_RECIPE_TTL_TICKS
                            })
                            .max_by_key(|entry| entry.last_active_tick)
                    {
                        let (raw_halt, _) = raw_idle_halt(world, dev, st, entry.recipe);
                        *slot = Some(StickyChannel {
                            recipe: entry.recipe,
                            remaining_ticks: recipe_total_ticks(entry.recipe),
                            halt: StableState::new(Some(raw_halt), DEFAULT_HOLD_TICKS),
                            last_active_tick: entry.last_active_tick.min(tick),
                        });
                        return;
                    }
                    if let Some(entry) = slot {
                        let (raw_halt, immediate) = raw_idle_halt(world, dev, st, entry.recipe);
                        entry.halt.update(Some(raw_halt), immediate);
                        if entry.halt.value().is_none() {
                            // 紧耦合短空窗期间让进度条停在完成边缘，避免回跳
                            entry.remaining_ticks = 0;
                        }
                    }
                }
            }
            Self::Reactor(map) => {
                let mut active_recipes = BTreeSet::new();
                for ch in &st.channels {
                    if !recipe_allowed_for_device(dev, ch.recipe) {
                        continue;
                    }
                    active_recipes.insert(ch.recipe);
                    let (raw_halt, immediate) = raw_active_halt(world, dev, ch.remaining_ticks);
                    match map.get_mut(&ch.recipe) {
                        Some(entry) => {
                            entry.remaining_ticks = ch.remaining_ticks;
                            entry.last_active_tick = tick;
                            entry.halt.update(raw_halt, immediate);
                        }
                        None => {
                            map.insert(
                                ch.recipe,
                                StickyChannel {
                                    recipe: ch.recipe,
                                    remaining_ticks: ch.remaining_ticks,
                                    halt: StableState::new(raw_halt, DEFAULT_HOLD_TICKS),
                                    last_active_tick: tick,
                                },
                            );
                        }
                    }
                }

                // 模式变更失效或空闲满 10 分钟的非活跃配方自动淘汰。
                map.retain(|&recipe, entry| {
                    active_recipes.contains(&recipe)
                        || (recipe_allowed_for_device(dev, recipe)
                            && tick.saturating_sub(entry.last_active_tick)
                                < RECENT_RECIPE_TTL_TICKS)
                });

                for (&recipe, entry) in map.iter_mut() {
                    if active_recipes.contains(&recipe) {
                        continue;
                    }
                    let (raw_halt, immediate) = raw_idle_halt(world, dev, st, recipe);
                    entry.halt.update(Some(raw_halt), immediate);
                    if entry.halt.value().is_none() {
                        entry.remaining_ticks = 0;
                    }
                }

                // 超出有界容量时，按最久未活跃（LRU）淘汰非活跃记录。
                while map.len() > REACTOR_MAX_STICKY_CHANNELS {
                    let victim = map
                        .iter()
                        .filter(|(rid, _)| !active_recipes.contains(rid))
                        .min_by_key(|(_, entry)| entry.last_active_tick)
                        .map(|(&rid, _)| rid);
                    let Some(rid) = victim else {
                        break;
                    };
                    map.remove(&rid);
                }
            }
        }
    }

    /// 返回参与理论折算的近期配方列表；单通道至多一条，反应池为活跃与有界最近集合。
    pub fn cached_recipes(&self) -> Vec<RecipeId> {
        match self {
            Self::None | Self::RebuildingSupply(_) => Vec::new(),
            Self::Single(slot) => slot.iter().map(|entry| entry.recipe).collect(),
            Self::Reactor(map) => map.keys().copied().collect(),
        }
    }

    /// 投影为按配方定义顺序排列的前端通道帧列表。
    pub fn project(&self, world: &SimWorld, dev_idx: usize) -> Vec<ChannelProgressFrame> {
        let dev = &world.compiled().devices[dev_idx];
        let st = &world.device_states()[dev_idx];
        if let (
            Self::RebuildingSupply(halt_state),
            DeviceBehavior::RebuildingSupplyPort {
                cycle_ticks,
                quotas,
                ..
            },
        ) = (self, &dev.behavior)
        {
            return rebuilding_supply_channels(
                world,
                dev,
                *cycle_ticks,
                quotas,
                *halt_state.value(),
            );
        }
        let mut frames = match self {
            Self::None | Self::RebuildingSupply(_) => Vec::new(),
            Self::Single(slot) => slot
                .iter()
                .map(|entry| build_channel_frame(dev, st, entry))
                .collect(),
            Self::Reactor(map) => map
                .values()
                .map(|entry| build_channel_frame(dev, st, entry))
                .collect(),
        };
        frames.sort_by_key(|frame| frame.recipe.index());
        frames
    }
}

/// 判定重建供应端口联合交付通道的原始停滞原因与是否立即切换。
fn raw_rebuilding_halt(
    world: &SimWorld,
    dev: &CompiledDevice,
    quotas: &[aic_data::RebuildingSupplyQuota],
) -> (Option<ChannelHaltReason>, bool) {
    if dev.disabled {
        return (Some(ChannelHaltReason::Disabled), true);
    }
    if dev.requires_grid && !dev.in_power_range {
        return (Some(ChannelHaltReason::Unpowered), true);
    }
    if dev.requires_grid && world.power_outage() {
        return (Some(ChannelHaltReason::Unpowered), false);
    }
    let any_missing = quotas.iter().any(|quota| {
        world
            .rebuilding_supply()
            .get(&quota.item)
            .copied()
            .unwrap_or(0)
            < u64::from(quota.amount)
    });
    if any_missing {
        (Some(ChannelHaltReason::MissingInputs), false)
    } else {
        (None, true)
    }
}

/// 将重建供应端口的联合任务交付投影为单条周期通道（5 : 5 : 10 成套扣除）。
///
/// 端口不保存独立加工通道，只按全区共享的 10s 周期联合判定：
/// 任意一种任务物品不足单周期配额时显示缺料并列出全部缺失项，三项全齐时按周期推进进度。
fn rebuilding_supply_channels(
    world: &SimWorld,
    dev: &CompiledDevice,
    cycle_ticks: u64,
    quotas: &[aic_data::RebuildingSupplyQuota],
    halt: Option<ChannelHaltReason>,
) -> Vec<ChannelProgressFrame> {
    let total_ticks = u32::try_from(cycle_ticks).unwrap_or(u32::MAX).max(1);
    let remaining_ticks = total_ticks
        .saturating_sub((world.tick() % cycle_ticks.max(1)) as u32)
        .max(1);
    let missing_inputs = if halt == Some(ChannelHaltReason::MissingInputs) && !dev.disabled {
        quotas
            .iter()
            .filter(|quota| {
                world
                    .rebuilding_supply()
                    .get(&quota.item)
                    .copied()
                    .unwrap_or(0)
                    < u64::from(quota.amount)
            })
            .map(|quota| quota.item)
            .collect()
    } else {
        Vec::new()
    };
    vec![ChannelProgressFrame {
        recipe: REBUILDING_SUPPLY_RECIPE,
        remaining_ticks: if halt.is_some() {
            total_ticks
        } else {
            remaining_ticks
        },
        total_ticks,
        halt,
        missing_inputs,
    }]
}

/// 单个 5×5 阵列虚拟设备的通道记忆项（按可转化输入原料归类）。
#[derive(Debug, Clone)]
struct StickyFormationChannel {
    /// 可转化输入物品（如息壤、赤铜）。
    input: ItemId,
    /// 最近一次在阵列区内看到该原料或其转化产物的拍号。
    last_seen_tick: u64,
    /// 经去抖后的停滞原因（`None` 表示运行中）。
    halt: StableState<Option<ChannelHaltReason>>,
    /// 冻结的剩余拍数（停滞时使用）。
    frozen_remaining_ticks: u32,
}

/// 单个 5×5 阵列区的统一观测状态（实际类型阶数去抖 + 10 分钟带格归属与转化通道）。
#[derive(Debug, Clone)]
pub struct FormationZoneTelemetry {
    /// 经去抖后的实际阵列状态。
    actual: StableState<Option<FormationState>>,
    /// 该阵列区最近 10 分钟出现过的可转化原料对应的运行通道。
    channels: BTreeMap<ItemId, StickyFormationChannel>,
    /// 与 `formation_zone.belt_cells` 一一对应的单格最近归属 `(可转化输入物品, 最近见到拍号)`（互斥、满 10 分钟淘汰）。
    cell_owners: Vec<Option<(ItemId, u64)>>,
}

impl FormationZoneTelemetry {
    /// 从当前物理世界初始化单个阵列区的观测态。
    pub fn from_world(world: &SimWorld, formation_zone: &CompiledFormationZone) -> Self {
        let initial_actual = active_layers(world, formation_zone).formation_state();
        let mut telemetry = Self {
            actual: StableState::new(initial_actual, DEFAULT_HOLD_TICKS),
            channels: BTreeMap::new(),
            cell_owners: vec![None; formation_zone.belt_cells.len()],
        };
        telemetry.observe_channels(world, formation_zone, true);
        telemetry
    }

    /// 每拍更新阵列实际状态与粘性运行通道。
    pub fn observe(&mut self, world: &SimWorld, formation_zone: &CompiledFormationZone) {
        let raw_actual = active_layers(world, formation_zone).formation_state();
        let immediate = formation_state_is_upgrade(*self.actual.value(), raw_actual);
        self.actual.update(raw_actual, immediate);
        self.observe_channels(world, formation_zone, false);
    }

    /// 返回经去抖后的阵列实际状态。
    pub fn actual(&self) -> Option<FormationState> {
        *self.actual.value()
    }

    /// 投影当前阵列区的运行通道列表（按配方定义顺序稳定排列）。
    pub fn project_channels(
        &self,
        world: &SimWorld,
        formation_zone: &CompiledFormationZone,
    ) -> Vec<ChannelProgressFrame> {
        let Some(display_state) =
            (*self.actual.value()).or_else(|| theoretical_layers(formation_zone).formation_state())
        else {
            return Vec::new();
        };
        let rule = formation_rule(display_state.kind);
        let period_ticks = (u32::from(rule.period_secs) * TICKS_PER_SEC as u32).max(1);
        let live_remaining = period_ticks - ((world.tick() % u64::from(period_ticks)) as u32);

        let mut frames = Vec::new();
        for entry in self.channels.values() {
            let Some(recipe) =
                formation_recipe_for(display_state.kind, display_state.layers, entry.input)
            else {
                continue;
            };
            let halt = *entry.halt.value();
            let remaining_ticks = if halt.is_some() {
                entry.frozen_remaining_ticks
            } else {
                live_remaining
            };
            let missing_inputs = if halt == Some(ChannelHaltReason::MissingInputs) {
                vec![entry.input]
            } else {
                Vec::new()
            };
            frames.push(ChannelProgressFrame {
                recipe,
                remaining_ticks,
                total_ticks: period_ticks,
                halt,
                missing_inputs,
            });
        }
        frames.sort_by_key(|frame| frame.recipe.index());
        frames
    }

    /// 扫描阵列区内传送带格与来源设备状态，刷新单格 10 分钟归属与转化通道。
    fn observe_channels(
        &mut self,
        world: &SimWorld,
        zone: &CompiledFormationZone,
        initializing: bool,
    ) {
        let Some(display_state) =
            (*self.actual.value()).or_else(|| theoretical_layers(zone).formation_state())
        else {
            self.channels.clear();
            self.cell_owners.fill(None);
            return;
        };
        let rule = formation_rule(display_state.kind);
        if zone.belt_cells.is_empty() {
            self.channels.clear();
            self.cell_owners.clear();
            return;
        }
        if self.cell_owners.len() != zone.belt_cells.len() {
            self.cell_owners.resize(zone.belt_cells.len(), None);
        }
        let period_ticks = u64::from(rule.period_secs) * TICKS_PER_SEC;
        let period_u32 = (period_ticks as u32).max(1);
        let live_remaining = period_u32 - ((world.tick() % period_ticks.max(1)) as u32);
        let tick = world.tick();

        // 统计阵列区内当前存在的原料（已原地转化的产物也计入对应原料在场，避免 4 阶 100% 转化当拍闪断），
        // 同时维护每格独立的 10 分钟归属，确保同区多种物品严格互斥。
        let mut present_inputs = BTreeSet::new();
        for (slot_idx, &cell_idx) in zone.belt_cells.iter().enumerate() {
            let matched = world.cells()[cell_idx].item.and_then(|item| {
                rule.conversions
                    .iter()
                    .find(|&&(input, output)| input == item || output == item)
                    .map(|&(input, _)| input)
            });
            if let Some(input) = matched {
                present_inputs.insert(input);
                self.cell_owners[slot_idx] = Some((input, tick));
            } else if let Some((owner_input, seen_tick)) = self.cell_owners[slot_idx]
                && (!rule
                    .conversions
                    .iter()
                    .any(|&(from, _)| from == owner_input)
                    || tick.saturating_sub(seen_tick) >= RECENT_RECIPE_TTL_TICKS)
            {
                self.cell_owners[slot_idx] = None;
            }
        }

        // 相位不再支持或空闲满 10 分钟的转化通道自动淘汰。
        self.channels.retain(|input, entry| {
            rule.conversions.iter().any(|&(from, _)| from == *input)
                && (present_inputs.contains(input)
                    || tick.saturating_sub(entry.last_seen_tick) < RECENT_RECIPE_TTL_TICKS)
        });

        let inactive_halt = if self.actual.value().is_some() {
            None
        } else {
            Some(formation_inactive_halt(world, zone))
        };

        for &input in &present_inputs {
            self.channels
                .entry(input)
                .and_modify(|entry| {
                    entry.last_seen_tick = tick;
                })
                .or_insert_with(|| {
                    let initial_halt = inactive_halt.map(|(reason, _)| reason);
                    StickyFormationChannel {
                        input,
                        last_seen_tick: tick,
                        halt: StableState::new(initial_halt, DEFAULT_HOLD_TICKS),
                        frozen_remaining_ticks: live_remaining,
                    }
                });
        }

        if initializing {
            return;
        }

        for entry in self.channels.values_mut() {
            let (raw_halt, immediate) = if let Some((reason, immediate)) = inactive_halt {
                (Some(reason), immediate)
            } else if present_inputs.contains(&entry.input)
                || tick.saturating_sub(entry.last_seen_tick) < period_ticks
            {
                (None, true)
            } else {
                (Some(ChannelHaltReason::MissingInputs), false)
            };
            let was_halted = entry.halt.value().is_some();
            entry.halt.update(raw_halt, immediate);
            if !was_halted && entry.halt.value().is_some() {
                entry.frozen_remaining_ticks = live_remaining;
            }
        }
    }

    /// 返回参与理论折算的 `(可转化输入物品, 归属带格数)` 汇总（单格只归属一种物品，严格互斥）。
    pub fn cached_input_cells(&self) -> Vec<(ItemId, usize)> {
        let mut counts: BTreeMap<ItemId, usize> = BTreeMap::new();
        for &(input, _) in self.cell_owners.iter().flatten() {
            *counts.entry(input).or_insert(0) += 1;
        }
        counts.into_iter().collect()
    }
}

/// 判定阵列实际状态切换是否属于恢复或升阶（零延迟立即展示）。
fn formation_state_is_upgrade(
    displayed: Option<FormationState>,
    raw: Option<FormationState>,
) -> bool {
    match (displayed, raw) {
        (None, Some(_)) => true,
        (Some(old), Some(new)) => new.layers > old.layers,
        _ => false,
    }
}

/// 判定阵列来源全部失活时的停滞原因（手动关闭 > 无供电 > 未激活）。
fn formation_inactive_halt(
    world: &SimWorld,
    zone: &CompiledFormationZone,
) -> (ChannelHaltReason, bool) {
    let all_disabled = !zone.contributors.is_empty()
        && zone
            .contributors
            .iter()
            .all(|&(dev_idx, _)| world.compiled().devices[dev_idx].disabled);
    if all_disabled {
        return (ChannelHaltReason::Disabled, true);
    }
    let any_unpowered = zone.contributors.iter().any(|&(dev_idx, _)| {
        let dev = &world.compiled().devices[dev_idx];
        !dev.disabled && dev.requires_grid && (!dev.in_power_range || world.power_outage())
    });
    if any_unpowered {
        let immediate = zone.contributors.iter().all(|&(dev_idx, _)| {
            let dev = &world.compiled().devices[dev_idx];
            dev.disabled || !dev.in_power_range
        });
        return (ChannelHaltReason::Unpowered, immediate);
    }
    (ChannelHaltReason::MissingActivation, false)
}

/// 提取单通道设备当前物理上正在推进或阻塞的 `(配方, 剩余拍数)`。
fn active_single_channel(dev: &CompiledDevice, st: &DeviceState) -> Option<(RecipeId, u32)> {
    match &dev.behavior {
        DeviceBehavior::Machine { .. } | DeviceBehavior::ThermalGenerator { .. } => st
            .channels
            .first()
            .map(|ch| (ch.recipe, ch.remaining_ticks)),
        DeviceBehavior::EnvironmentEmitter {
            maintenance_recipes,
            ..
        } => {
            if st.activation_energy == 0 {
                return None;
            }
            let current_env = st.active_environment?;
            let recipe = maintenance_recipes
                .iter()
                .copied()
                .find(|&rid| CATALOG.recipe(rid).kind.emitted_environment() == Some(current_env))?;
            let total = recipe_total_ticks(recipe);
            let rem = ((st.activation_energy - 1) % total) + 1;
            Some((recipe, rem))
        }
        DeviceBehavior::FormationEmitter {
            maintenance_recipes,
            ..
        } => {
            if st.activation_energy == 0 {
                return None;
            }
            let recipe = maintenance_recipes
                .iter()
                .copied()
                .find(|&rid| CATALOG.recipe(rid).kind.is_formation_maintenance())?;
            let total = recipe_total_ticks(recipe);
            let rem = ((st.activation_energy - 1) % total) + 1;
            Some((recipe, rem))
        }
        _ => None,
    }
}

/// 判断配方是否仍属于设备当前模式或角色允许的配方集。
fn recipe_allowed_for_device(dev: &CompiledDevice, recipe: RecipeId) -> bool {
    match &dev.behavior {
        DeviceBehavior::Machine {
            candidate_recipes, ..
        }
        | DeviceBehavior::Reactor {
            candidate_recipes, ..
        }
        | DeviceBehavior::ThermalGenerator {
            candidate_recipes, ..
        } => candidate_recipes.contains(&recipe),
        DeviceBehavior::EnvironmentEmitter {
            maintenance_recipes,
            ..
        }
        | DeviceBehavior::FormationEmitter {
            maintenance_recipes,
            ..
        } => maintenance_recipes.contains(&recipe),
        _ => false,
    }
}

/// 判定物理活跃通道的实时停滞原因及是否立即切换。
fn raw_active_halt(
    world: &SimWorld,
    dev: &CompiledDevice,
    remaining_ticks: u32,
) -> (Option<ChannelHaltReason>, bool) {
    if dev.disabled {
        return (Some(ChannelHaltReason::Disabled), true);
    }
    if dev.requires_grid && !dev.in_power_range {
        return (Some(ChannelHaltReason::Unpowered), true);
    }
    if dev.requires_grid && world.power_outage() {
        return (Some(ChannelHaltReason::Unpowered), false);
    }
    if remaining_ticks == 0 {
        return (Some(ChannelHaltReason::OutputBlocked), false);
    }
    (None, true)
}

/// 判定空闲/粘性保留通道的精确停滞原因（按唯一优先级：关闭 > 无电 > 未激活 > 缺环境 > 缺料）。
fn raw_idle_halt(
    world: &SimWorld,
    dev: &CompiledDevice,
    st: &DeviceState,
    recipe_id: RecipeId,
) -> (ChannelHaltReason, bool) {
    if dev.disabled {
        return (ChannelHaltReason::Disabled, true);
    }
    if dev.requires_grid && !dev.in_power_range {
        return (ChannelHaltReason::Unpowered, true);
    }
    if dev.requires_grid && world.power_outage() {
        return (ChannelHaltReason::Unpowered, false);
    }
    if let DeviceBehavior::Machine {
        activation,
        covering_emitters,
        ..
    } = &dev.behavior
    {
        if activation.is_some() && !st.is_activated() {
            return (ChannelHaltReason::MissingActivation, false);
        }
        if let Some(env_req) = CATALOG.recipe(recipe_id).environment {
            let env_ok = covering_emitters.iter().any(|&emitter_idx| {
                let emitter = &world.device_states()[emitter_idx];
                world.device_can_operate(emitter_idx)
                    && emitter.is_activated()
                    && emitter.active_environment == Some(env_req.kind)
            });
            if !env_ok {
                return (ChannelHaltReason::MissingEnvironment, false);
            }
        }
    }
    (ChannelHaltReason::MissingInputs, false)
}

/// 将单条粘性通道记录投影为前端协议帧，并在缺料停滞时实时计算具体缺失原料。
fn build_channel_frame(
    dev: &CompiledDevice,
    st: &DeviceState,
    entry: &StickyChannel,
) -> ChannelProgressFrame {
    let halt = *entry.halt.value();
    let missing_inputs = if halt == Some(ChannelHaltReason::MissingInputs) {
        let input_buf = match dev.behavior {
            DeviceBehavior::EnvironmentEmitter { .. } | DeviceBehavior::FormationEmitter { .. } => {
                &st.activation
            }
            _ => &st.inputs,
        };
        missing_inputs_for(input_buf, CATALOG.recipe(entry.recipe))
    } else {
        Vec::new()
    };
    ChannelProgressFrame {
        recipe: entry.recipe,
        remaining_ticks: entry.remaining_ticks,
        total_ticks: recipe_total_ticks(entry.recipe),
        halt,
        missing_inputs,
    }
}

/// 统计缓存中数量不足单周期需求的原料列表。
fn missing_inputs_for(buf: &ItemBuffer, recipe: &RecipeDef) -> Vec<ItemId> {
    recipe
        .inputs
        .iter()
        .filter(|inp| buf.count(inp.item) < inp.amount.round() as u32)
        .map(|inp| inp.item)
        .collect()
}

/// 按阵列类型、阶数与输入原料查找对应的阵列转化配方。
fn formation_recipe_for(kind: FormationKind, layers: usize, input: ItemId) -> Option<RecipeId> {
    let rule = formation_rule(kind);
    let max_layers = rule.layer_ratios_pct.len();
    let clamped = layers.clamp(1, max_layers) as u8;
    let target_units = clamped * rule.formation_units_per_layer;
    CATALOG
        .recipes()
        .find(|r| {
            matches!(r.kind, RecipeKind::Formation { kind: rk } if rk == kind)
                && r.formation
                    .is_some_and(|req| req.kind == kind && req.units == target_units)
                && r.inputs.iter().any(|inp| inp.item == input)
        })
        .map(|r| r.id)
}

/// 返回配方完整周期对应的拍数。
pub fn recipe_total_ticks(recipe: RecipeId) -> u32 {
    ((CATALOG.recipe(recipe).duration_secs * TICKS_PER_SEC as f64).round() as u32).max(1)
}
