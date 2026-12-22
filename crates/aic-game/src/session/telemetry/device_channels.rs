//! 实体设备（单通道生产机、多通道反应池、环境激发机、明晦炉、重建供应端口）近期配方与停滞诊断。
//!
//! 规则：
//! - 单通道设备：一个槽位保存当前或最近配方，切换新配方时立即覆盖；模式变更或空闲满 10 分钟淘汰；
//! - 多通道反应池：按 `RecipeId` 去重，上限 `REACTOR_MAX_STICKY_CHANNELS` 条；活跃通道不淘汰，
//!   空闲按 10 分钟或 LRU 淘汰，候选集变化时同步清除失效配方；
//! - 重建供应端口：按共享任务仓库与联合配额周期投影单条交付通道。

use std::collections::{BTreeMap, BTreeSet};

use aic_data::{CATALOG, ItemId, REBUILDING_SUPPLY_RECIPE, RecipeDef, RecipeId};
use aic_sim::compiler::{CompiledDevice, DeviceBehavior};
use aic_sim::world::{
    DeviceState, ItemBuffer, REACTOR_MAX_RECENT_RECIPES, RECENT_RECIPE_TTL_TICKS,
};
use aic_sim::{SimWorld, TICKS_PER_SEC};

use crate::session::protocol::{ChannelHaltReason, ChannelProgressFrame};
use crate::session::telemetry::stable::{DEFAULT_HOLD_TICKS, StableState};

/// 反应池活跃加最近配方缓存的上限条数。
pub const REACTOR_MAX_STICKY_CHANNELS: usize = REACTOR_MAX_RECENT_RECIPES;

/// 单条设备的近期配方通道缓存。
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
                            *slot = Some(StickyChannel {
                                recipe,
                                remaining_ticks,
                                halt: StableState::new(raw_halt, DEFAULT_HOLD_TICKS),
                                last_active_tick: tick,
                            });
                        }
                    }
                } else {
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

/// 返回配方完整周期对应的拍数。
pub fn recipe_total_ticks(recipe: RecipeId) -> u32 {
    ((CATALOG.recipe(recipe).duration_secs * TICKS_PER_SEC as f64).round() as u32).max(1)
}
