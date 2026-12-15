//! Phase C：激活消耗续期、空转设备锁料开机、10s 协议储存箱积压上传与 5×5 阵列原地转化。

use std::sync::Arc;

use aic_data::{
    CATALOG, FormationPhase, ProjectionKind, RecipeDef, RecipeId, discrete_output_branches,
    formation_rule,
};

use crate::compiler::{DeviceBehavior, emission_matches_requirement};
use crate::ledger::{LedgerEvent, Meter};
use crate::world::{ACTIVATION_MAX_CHANNELS, ActiveChannel, ItemBuffer, SimWorld, TICKS_PER_SEC};

/// 执行后置结算：激活消耗续期、空转设备锁料开机、协议储存箱周期上传与阵列原地转化。
pub(super) fn tick_finish(world: &mut SimWorld, meter: Meter) {
    renew_activations(world, meter);
    start_idle_devices(world, meter);
    settle_stash(world, meter);
    settle_formation(world, meter);
}

/// 环境发射器与设备激活口独立续期：按 10s 离散计量，最多保留 `ACTIVATION_MAX_CHANNELS` 次待结算消耗。
fn renew_activations(world: &mut SimWorld, meter: Meter) {
    for dev_idx in 0..world.compiled.devices.len() {
        if !world.device_can_operate(dev_idx) {
            continue;
        }
        match &world.compiled.devices[dev_idx].behavior {
            DeviceBehavior::EnvironmentEmitter {
                maintenance_recipes,
                ..
            } => {
                while world.devices[dev_idx].activation_channels.len() < ACTIVATION_MAX_CHANNELS {
                    let current_emission = world.devices[dev_idx].active_emission;
                    let chosen = maintenance_recipes.iter().copied().find(|&rid| {
                        let recipe = CATALOG.recipe(rid);
                        let emission_ok = current_emission.is_none()
                            || recipe.kind.emitted_environment() == current_emission;
                        emission_ok && has_all_inputs(&world.devices[dev_idx].activation, recipe)
                    });
                    let Some(rid) = chosen else {
                        break;
                    };
                    let recipe = CATALOG.recipe(rid);
                    for i in recipe.inputs {
                        let amt = i.amount.round() as u32;
                        world.devices[dev_idx].activation.remove(i.item, amt);
                        meter.record(
                            &mut world.metrics,
                            LedgerEvent::Consumed {
                                item: i.item,
                                count: u64::from(amt),
                            },
                        );
                    }
                    let ticks = (recipe.duration_secs * TICKS_PER_SEC as f64)
                        .round()
                        .max(1.0) as u32;
                    world.devices[dev_idx].activation_channels.push(ticks);
                    world.devices[dev_idx].active_emission = recipe.kind.emitted_environment();
                }
            }
            DeviceBehavior::Machine {
                activation: Some((act_item, ticks)),
                ..
            } => {
                let (act_item, ticks) = (*act_item, *ticks);
                while world.devices[dev_idx].activation_channels.len() < ACTIVATION_MAX_CHANNELS {
                    if !world.devices[dev_idx].activation.remove(act_item, 1) {
                        break;
                    }
                    world.devices[dev_idx].activation_channels.push(ticks);
                    meter.record(
                        &mut world.metrics,
                        LedgerEvent::Consumed {
                            item: act_item,
                            count: 1,
                        },
                    );
                }
            }
            _ => {}
        }
    }
}

/// 空转设备、反应池空闲通道与热能发电站锁料开机。
fn start_idle_devices(world: &mut SimWorld, meter: Meter) {
    let compiled = Arc::clone(&world.compiled);
    for dev_idx in 0..compiled.devices.len() {
        if !world.device_can_operate(dev_idx) {
            continue;
        }
        match &compiled.devices[dev_idx].behavior {
            DeviceBehavior::Machine {
                candidate_recipes,
                activation,
                covering_emitters,
                ..
            } => {
                if !world.devices[dev_idx].channels.is_empty()
                    || world.devices[dev_idx].inputs.slots.is_empty()
                {
                    continue;
                }
                if activation.is_some() && !world.devices[dev_idx].is_activated() {
                    continue;
                }
                let chosen = candidate_recipes.iter().copied().find(|&rid| {
                    let r = CATALOG.recipe(rid);
                    environment_satisfied(world, r, covering_emitters)
                        && has_all_inputs(&world.devices[dev_idx].inputs, r)
                });
                if let Some(rid) = chosen {
                    start_recipe(world, dev_idx, rid, meter);
                }
            }
            DeviceBehavior::Reactor {
                candidate_recipes, ..
            } => {
                if world.devices[dev_idx].inputs.slots.is_empty() {
                    continue;
                }
                // 反应池按共享缓存里已有的原料自动匹配配方，实际可并行数量由共享槽位自然限制。
                loop {
                    let chosen = candidate_recipes.iter().copied().find(|&rid| {
                        let already = world.devices[dev_idx]
                            .channels
                            .iter()
                            .any(|ch| ch.recipe == rid);
                        !already
                            && has_all_inputs(&world.devices[dev_idx].inputs, CATALOG.recipe(rid))
                    });
                    if let Some(rid) = chosen {
                        start_recipe(world, dev_idx, rid, meter);
                    } else {
                        break;
                    }
                }
            }
            DeviceBehavior::ThermalGenerator {
                candidate_recipes, ..
            } => {
                if !world.devices[dev_idx].channels.is_empty()
                    || world.devices[dev_idx].inputs.slots.is_empty()
                {
                    continue;
                }
                let chosen = candidate_recipes.iter().copied().find(|&rid| {
                    has_all_inputs(&world.devices[dev_idx].inputs, CATALOG.recipe(rid))
                });
                if let Some(rid) = chosen {
                    start_recipe(world, dev_idx, rid, meter);
                }
            }
            _ => {}
        }
    }
}

/// 判定指定生产配方所需的外部气体环境域是否已被至少一台激活中的覆盖发射器满足。
fn environment_satisfied(
    world: &SimWorld,
    recipe: &RecipeDef,
    covering_emitters: &[usize],
) -> bool {
    let Some(env) = recipe.environment else {
        return true;
    };
    covering_emitters.iter().any(|&d| {
        world.device_can_operate(d)
            && world.devices[d].is_activated()
            && world.devices[d]
                .active_emission
                .is_some_and(|em| emission_matches_requirement(em, env.kind))
    })
}

/// 校验目标缓存中是否同时齐备指定配方单周期所需的全部原料。
fn has_all_inputs(buf: &ItemBuffer, recipe: &RecipeDef) -> bool {
    recipe
        .inputs
        .iter()
        .all(|i| buf.count(i.item) >= i.amount.round() as u32)
}

/// 从设备输入缓存中锁定并扣除单周期原料，压入一条新的活跃加工通道。
fn start_recipe(world: &mut SimWorld, dev_idx: usize, rid: RecipeId, meter: Meter) {
    let recipe = CATALOG.recipe(rid);
    for i in recipe.inputs {
        let amt = i.amount.round() as u32;
        world.devices[dev_idx].inputs.remove(i.item, amt);
        meter.record(
            &mut world.metrics,
            LedgerEvent::Consumed {
                item: i.item,
                count: u64::from(amt),
            },
        );
    }
    let duration_ticks = (recipe.duration_secs * TICKS_PER_SEC as f64)
        .round()
        .max(1.0) as u32;
    let output_branch = pick_output_branch(world, rid);
    world.devices[dev_idx].channels.push(ActiveChannel {
        recipe: rid,
        remaining_ticks: duration_ticks,
        output_branch,
    });
}

/// 若仿真开启了随机分支模式且配方声明了概率产出分支，则按权重抽取并锁定本周期分支下标。
fn pick_output_branch(world: &mut SimWorld, rid: RecipeId) -> Option<u8> {
    let branches = discrete_output_branches(rid);
    if branches.is_empty() {
        return None;
    }
    let total_weight: u32 = branches.iter().map(|b| b.weight).sum();
    let mut roll = world.next_weighted_roll(total_weight)?;
    for (idx, branch) in branches.iter().enumerate() {
        if roll < branch.weight {
            return u8::try_from(idx).ok();
        }
        roll -= branch.weight;
    }
    u8::try_from(branches.len().saturating_sub(1)).ok()
}

/// 按固定周期将协议储存箱当前槽位中滞留的物品上传至地区共享总仓。
fn settle_stash(world: &mut SimWorld, meter: Meter) {
    if world.power_outage {
        return;
    }
    for dev_idx in 0..world.compiled.devices.len() {
        let DeviceBehavior::ProtocolStash {
            can_upload,
            upload_interval_ticks,
            ..
        } = world.compiled.devices[dev_idx].behavior
        else {
            continue;
        };
        if !can_upload
            || upload_interval_ticks == 0
            || world.tick % upload_interval_ticks != upload_interval_ticks - 1
            || world.devices[dev_idx].inputs.slots.is_empty()
        {
            continue;
        }
        let slots = std::mem::take(&mut world.devices[dev_idx].inputs.slots);
        let mut remaining = Vec::new();
        for (item, mut count) in slots {
            let idx = item.index();
            let space = world.warehouse_cap.saturating_sub(world.warehouse[idx]);
            let moved = (count as u64).min(space);
            world.warehouse[idx] += moved;
            count -= moved as u32;
            meter.record(
                &mut world.metrics,
                LedgerEvent::WarehouseIn { item, count: moved },
            );
            if count > 0 {
                meter.record(
                    &mut world.metrics,
                    LedgerEvent::WarehouseFullRejected { item },
                );
            }
            if count > 0 {
                remaining.push((item, count));
            }
        }
        world.devices[dev_idx].inputs.slots = remaining;
    }
}

/// 按 `aic-data` 的 `FORMATION_RULES` 周期结算所有 5×5 投影区的原地传送带转化。
///
/// 结算步骤：
/// 1. 统计当前激活中贡献者的明/晦叠层数，确定生效相位（纯明、纯晦或明晦平衡）及转化比例；
/// 2. 扫描落入投影区的全部传送带格槽，筛选出可转化的候选格；
/// 3. 通过确定性百分比累加器计算本周期精准转化配额，并按随周期滚动的均匀步长就地替换物品。
fn settle_formation(world: &mut SimWorld, meter: Meter) {
    for (zone_idx, zone) in world.compiled.formations.iter().enumerate() {
        let mut light_layers = 0usize;
        let mut dark_layers = 0usize;
        for &(forge_idx, proj) in &zone.contributors {
            if world.device_can_operate(forge_idx) && world.devices[forge_idx].is_activated() {
                match proj {
                    ProjectionKind::Light => light_layers += 1,
                    ProjectionKind::Dark => dark_layers += 1,
                }
            }
        }
        if light_layers == 0 && dark_layers == 0 {
            continue;
        }
        let (phase, layers) = if light_layers > 0 && dark_layers > 0 {
            (FormationPhase::Equilibrium, light_layers.min(dark_layers))
        } else if light_layers > 0 {
            (FormationPhase::Light, light_layers)
        } else {
            (FormationPhase::Dark, dark_layers)
        };
        let rule = formation_rule(phase);
        let period_ticks = u64::from(rule.period_secs) * TICKS_PER_SEC;
        if period_ticks == 0 || world.tick % period_ticks != period_ticks - 1 {
            continue;
        }
        let ratio_pct = u64::from(rule.ratio_pct_for_layers(layers));
        if ratio_pct == 0 {
            continue;
        }

        let mut candidates = Vec::new();
        for &cell_idx in &zone.belt_cells {
            if let Some(it) = world.cells[cell_idx].item
                && rule.convert(it).is_some()
            {
                candidates.push(cell_idx);
            }
        }
        if candidates.is_empty() {
            continue;
        }

        let total = world.formation_accum[zone_idx] + (candidates.len() as u64) * ratio_pct;
        let quota = (total / 100).min(candidates.len() as u64) as usize;
        world.formation_accum[zone_idx] = total % 100;

        let len = candidates.len();
        let phase_offset = (world.tick / period_ticks) as usize;
        for k in 0..quota {
            let pick = (k * len / quota + phase_offset) % len;
            let cell_idx = candidates[pick];
            let Some(old) = world.cells[cell_idx].item else {
                continue;
            };
            let Some(new_item) = rule.convert(old) else {
                continue;
            };
            world.cells[cell_idx].item = Some(new_item);
            meter.record(
                &mut world.metrics,
                LedgerEvent::Consumed {
                    item: old,
                    count: 1,
                },
            );
            meter.record(
                &mut world.metrics,
                LedgerEvent::Produced {
                    item: new_item,
                    count: 1,
                },
            );
        }
    }
}
