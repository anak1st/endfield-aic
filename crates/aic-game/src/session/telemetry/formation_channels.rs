//! 5×5 明晦阵列虚拟设备的实时观测：实际阵列类型阶数去抖、单格 10 分钟归属与转化通道。

use std::collections::{BTreeMap, BTreeSet};

use aic_data::{CATALOG, FormationKind, ItemId, RecipeId, RecipeKind, formation_rule};
use aic_sim::compiler::CompiledFormationZone;
use aic_sim::formation::{FormationState, active_layers, theoretical_layers};
use aic_sim::world::RECENT_RECIPE_TTL_TICKS;
use aic_sim::{SimWorld, TICKS_PER_SEC};

use crate::session::protocol::{ChannelHaltReason, ChannelProgressFrame};
use crate::session::telemetry::stable::{DEFAULT_HOLD_TICKS, StableState};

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
