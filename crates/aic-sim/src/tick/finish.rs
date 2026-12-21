//! Phase C：物流后补结算、激活续期、空转设备锁料开机、10s 储存箱上传、
//! 重建供应端口 10s 任务消耗与 5×5 阵列原地转化。

use std::sync::Arc;

use aic_data::{
    CATALOG, REBUILDING_SUPPLY_CYCLE_SECS, REBUILDING_SUPPLY_QUOTAS, RecipeDef, RecipeId,
    formation_rule,
};

use crate::compiler::DeviceBehavior;
use crate::ledger::{LedgerEvent, Meter};
use crate::world::{ACTIVATION_MAX_ENERGY, ActiveChannel, ItemBuffer, SimWorld, TICKS_PER_SEC};

/// 执行后置结算：物流后补结算、激活续期、空转开机、储存箱周期上传、
/// 重建供应端口周期消耗与阵列原地转化。
pub(super) fn tick_finish(world: &mut SimWorld, meter: Meter) {
    settle_post_transfer_devices(world, meter);
    renew_activations(world, meter);
    start_idle_devices(world, meter);
    settle_stash(world, meter);
    settle_rebuilding_supply(world, meter);
    settle_formation(world, meter);
    refresh_recent_recipes(world);
}

/// 物流阶段从输出槽拉走货物后，立即补结算等待输出空间的到期配方通道，消除满槽边界的 1 拍假阻塞。
fn settle_post_transfer_devices(world: &mut SimWorld, meter: Meter) {
    for dev_idx in 0..world.compiled.devices.len() {
        if !world.device_can_operate(dev_idx) {
            continue;
        }
        if world.devices[dev_idx]
            .channels
            .iter()
            .any(|ch| ch.remaining_ticks == 0)
        {
            super::begin::settle_ready_channels(world, dev_idx, meter);
        }
    }
}

/// 环境发射器与设备激活口独立续期：单槽漏桶累加能量，直至不足以再装入单件激活能量。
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
                let recipes = maintenance_recipes.clone();
                renew_emitter_activation(world, dev_idx, &recipes, true, meter);
            }
            DeviceBehavior::FormationEmitter {
                maintenance_recipes,
                ..
            } => {
                let recipes = maintenance_recipes.clone();
                renew_emitter_activation(world, dev_idx, &recipes, false, meter);
            }
            DeviceBehavior::Machine {
                activation: Some((act_item, ticks)),
                ..
            } => {
                let (act_item, unit_energy) = (*act_item, (*ticks).max(1));
                while world.devices[dev_idx].activation_energy + unit_energy
                    <= ACTIVATION_MAX_ENERGY
                {
                    if !world.devices[dev_idx].activation.remove(act_item, 1) {
                        break;
                    }
                    world.devices[dev_idx].activation_energy += unit_energy;
                    world.devices[dev_idx].activation_consumed_total += 1;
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

/// 为环境发射器或阵列来源设备执行维持配方续期。
fn renew_emitter_activation(
    world: &mut SimWorld,
    dev_idx: usize,
    maintenance_recipes: &[RecipeId],
    tracks_environment: bool,
    meter: Meter,
) {
    loop {
        let current_env = world.devices[dev_idx].active_environment;
        let current_energy = world.devices[dev_idx].activation_energy;
        let chosen = maintenance_recipes.iter().copied().find(|&rid| {
            let recipe = CATALOG.recipe(rid);
            let unit_energy = (recipe.duration_secs * TICKS_PER_SEC as f64)
                .round()
                .max(1.0) as u32;
            let env_ok = !tracks_environment
                || current_env.is_none_or(|env| recipe.kind.emitted_environment() == Some(env));
            current_energy + unit_energy <= ACTIVATION_MAX_ENERGY
                && env_ok
                && has_all_inputs(&world.devices[dev_idx].activation, recipe)
        });
        let Some(rid) = chosen else {
            break;
        };
        let recipe = CATALOG.recipe(rid);
        for i in recipe.inputs {
            let amt = i.amount.round() as u32;
            world.devices[dev_idx].activation.remove(i.item, amt);
            world.devices[dev_idx].activation_consumed_total += u64::from(amt);
            meter.record(
                &mut world.metrics,
                LedgerEvent::Consumed {
                    item: i.item,
                    count: u64::from(amt),
                },
            );
        }
        let unit_energy = (recipe.duration_secs * TICKS_PER_SEC as f64)
            .round()
            .max(1.0) as u32;
        let tick = world.tick;
        world.devices[dev_idx].activation_energy += unit_energy;
        world.devices[dev_idx].record_single_recent_recipe(rid, tick);
        if tracks_environment {
            world.devices[dev_idx].active_environment = recipe.kind.emitted_environment();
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
            && world.devices[d].active_environment == Some(env.kind)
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
    let outcome_index = pick_outcome_index(world, rid);
    world.devices[dev_idx].channels.push(ActiveChannel {
        recipe: rid,
        remaining_ticks: duration_ticks,
        outcome_index,
    });
    let tick = world.tick;
    if matches!(
        world.compiled.devices[dev_idx].behavior,
        DeviceBehavior::Reactor { .. }
    ) {
        world.devices[dev_idx].record_reactor_recent_recipe(rid, tick);
    } else {
        world.devices[dev_idx].record_single_recent_recipe(rid, tick);
    }
}

/// 每拍刷新活跃通道的近期配方时间戳，并淘汰空闲满 10 分钟的历史配方记录。
fn refresh_recent_recipes(world: &mut SimWorld) {
    let tick = world.tick;
    for dev_idx in 0..world.compiled.devices.len() {
        let emitter_active = matches!(
            world.compiled.devices[dev_idx].behavior,
            DeviceBehavior::EnvironmentEmitter { .. } | DeviceBehavior::FormationEmitter { .. }
        ) && world.device_can_operate(dev_idx)
            && world.devices[dev_idx].is_activated();
        world.devices[dev_idx].prune_expired_recent_recipes(tick, emitter_active);
    }
}

/// 配方有多个互斥产出结果时按权重抽取并锁定本周期结果下标；固定产出返回 `None`。
fn pick_outcome_index(world: &mut SimWorld, rid: RecipeId) -> Option<u8> {
    let outcomes = CATALOG.recipe(rid).outputs;
    if outcomes.len() <= 1 {
        return None;
    }
    let total_weight: u32 = outcomes.iter().map(|outcome| outcome.weight).sum();
    let mut roll = world.next_weighted_roll(total_weight);
    for (idx, outcome) in outcomes.iter().enumerate() {
        if roll < outcome.weight {
            return u8::try_from(idx).ok();
        }
        roll -= outcome.weight;
    }
    u8::try_from(outcomes.len().saturating_sub(1)).ok()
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
                    LedgerEvent::WarehouseFullRejected {
                        item,
                        count: u64::from(count),
                    },
                );
            }
            if count > 0 {
                remaining.push((item, count));
            }
        }
        world.devices[dev_idx].inputs.slots = remaining;
    }
}

/// 按 10s 周期原子结算全区所有重建供应端口共享的任务物品仓库：
/// 三种任务物品必须同时达到 5 : 5 : 10 配额才会一起扣除；
/// 缺少任意一种时本周期整体跳过，其余已达标物品继续留在缓存中积压。
fn settle_rebuilding_supply(world: &mut SimWorld, meter: Meter) {
    let cycle_ticks = u64::from(REBUILDING_SUPPLY_CYCLE_SECS) * TICKS_PER_SEC;
    if cycle_ticks == 0 || world.tick % cycle_ticks != cycle_ticks - 1 {
        return;
    }
    let has_port = world
        .compiled
        .devices
        .iter()
        .any(|dev| matches!(dev.behavior, DeviceBehavior::RebuildingSupplyPort { .. }));
    if !has_port {
        return;
    }
    let all_ready = REBUILDING_SUPPLY_QUOTAS.iter().all(|quota| {
        world
            .rebuilding_supply
            .get(&quota.item)
            .copied()
            .unwrap_or(0)
            >= u64::from(quota.amount)
    });
    if !all_ready {
        return;
    }
    for &quota in REBUILDING_SUPPLY_QUOTAS {
        if let Some(stored) = world.rebuilding_supply.get_mut(&quota.item) {
            *stored -= u64::from(quota.amount);
            if *stored == 0 {
                world.rebuilding_supply.remove(&quota.item);
            }
        }
        meter.record(
            &mut world.metrics,
            LedgerEvent::RebuildingDelivered {
                item: quota.item,
                count: u64::from(quota.amount),
            },
        );
    }
}

/// 按 `aic-data` 的 `FORMATION_RULES` 周期结算所有 5×5 阵列区的原地传送带转化。
///
/// 结算步骤：
/// 1. 统计阵列区内当前激活贡献者的明/晦阶数（同一阵列区的来源必须完全重合）；
/// 2. 按明晦是否同时存在确定生效阵列类型（明阵、晦阵或衡阵，衡阵取较低阶数）；
/// 3. 阵列区内每个可转化传送带格独立按该阶数比例抽签；
/// 4. 抽中该格时，就地把它上面的物品替换为转化产物。
fn settle_formation(world: &mut SimWorld, meter: Meter) {
    let compiled = world.compiled.clone();
    for zone in &compiled.formations {
        let Some(state) = crate::formation::active_layers(world, zone).formation_state() else {
            continue;
        };
        let (kind, layers) = (state.kind, state.layers);
        let rule = formation_rule(kind);
        let period_ticks = u64::from(rule.period_secs) * TICKS_PER_SEC;
        if period_ticks == 0 || world.tick % period_ticks != period_ticks - 1 {
            continue;
        }
        let ratio_pct = u32::from(rule.ratio_pct_for_layers(layers));
        if ratio_pct == 0 {
            continue;
        }
        for &cell_idx in &zone.belt_cells {
            let Some(old) = world.cells[cell_idx].item else {
                continue;
            };
            let Some(new_item) = rule.convert(old) else {
                continue;
            };
            if world.next_weighted_roll(100) >= ratio_pct {
                continue;
            }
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use aic_data::{
        BuildingId, CATALOG, Direction, FormationKind, FormationPolarity, ItemId, RegionId,
    };

    use crate::factory::BuildingPlacement;
    use crate::formation::{FormationLayers, FormationState};
    use crate::{BaseFactory, PathSegment, PowerMode, SimOptions, SimWorld, region_compile};

    fn forge_at(pos: [u16; 2]) -> BuildingPlacement {
        BuildingPlacement {
            kind: BuildingId::ForgeOfLuminance,
            pos,
            rot: 0,
            mode: None,
            item: None,
            rate: None,
            limit: None,
            disabled: false,
            storage_mode: false,
            initial_items: BTreeMap::new(),
            formations: vec![FormationPolarity::Light],
            auto_clear: false,
            outputs: BTreeMap::new(),
            source: None,
            sink: false,
        }
    }

    fn belt(points: Vec<[u16; 2]>) -> PathSegment {
        PathSegment {
            dir_in: Direction::West,
            dir_out: Direction::East,
            pts: points,
        }
    }

    fn world_after_nineteen_ticks(belts: Vec<PathSegment>) -> SimWorld {
        let base = CATALOG
            .base(RegionId::Wuling, "city")
            .expect("武陵城基地应存在");
        let factory = BaseFactory {
            buildings: vec![forge_at([2, 2])],
            belts,
            ..BaseFactory::default()
        };
        let compiled =
            region_compile(RegionId::Wuling, &[(base, &factory)]).expect("阵列布局应能编译");
        let mut world = SimWorld::new(
            Arc::new(compiled),
            SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            },
        );
        for _ in 0..19 {
            assert!(world.step());
        }
        let forge = world
            .compiled()
            .devices
            .iter()
            .position(|device| device.kind == BuildingId::ForgeOfLuminance)
            .expect("应存在单侧明晦炉");
        world.devices[forge].activation_energy = 20;
        world
    }

    /// 重建供应端口每 10s 按 5/5/10 消耗三种任务物品，缓存变化不进入共享总仓。
    #[test]
    fn rebuilding_supply_consumes_shared_quota_periodically_across_ports() {
        use aic_data::{
            REBUILDING_SUPPLY_CYCLE_SECS, REBUILDING_SUPPLY_ITEM_CAPACITY, REBUILDING_SUPPLY_QUOTAS,
        };

        use crate::world::TICKS_PER_SEC;

        let base = CATALOG
            .base(RegionId::Wuling, "city")
            .expect("武陵城基地应存在");
        let factory = BaseFactory {
            buildings: [[2, 2], [7, 2]]
                .into_iter()
                .map(|pos| BuildingPlacement {
                    kind: BuildingId::RebuildingSupplyPort,
                    pos,
                    rot: 0,
                    mode: None,
                    item: None,
                    rate: None,
                    limit: None,
                    disabled: false,
                    storage_mode: false,
                    initial_items: BTreeMap::new(),
                    formations: Vec::new(),
                    auto_clear: false,
                    outputs: BTreeMap::new(),
                    source: None,
                    sink: false,
                })
                .collect(),
            ..BaseFactory::default()
        };
        let compiled =
            region_compile(RegionId::Wuling, &[(base, &factory)]).expect("重建端口应能编译");
        let mut world = SimWorld::new(Arc::new(compiled), SimOptions::default());
        assert_eq!(world.compiled().devices.len(), 2);
        for quota in REBUILDING_SUPPLY_QUOTAS {
            world
                .rebuilding_supply
                .insert(quota.item, u64::from(REBUILDING_SUPPLY_ITEM_CAPACITY));
        }
        // 本用例只向共享重建缓存直接装料，不设置任何先入总仓的后续布局；
        // 因此只检查这三个任务物品自身的存放位置，不假设未来蓝图不能以仓库为中转。
        for quota in REBUILDING_SUPPLY_QUOTAS {
            assert_eq!(
                world.warehouse()[quota.item.index()],
                0,
                "重建任务物品应留在独立的重建共享仓库里"
            );
        }
        let cycle_ticks = u64::from(REBUILDING_SUPPLY_CYCLE_SECS) * TICKS_PER_SEC;
        for _ in 0..cycle_ticks - 1 {
            assert!(world.step());
        }
        for quota in REBUILDING_SUPPLY_QUOTAS {
            assert_eq!(
                world.rebuilding_supply.get(&quota.item).copied(),
                Some(u64::from(REBUILDING_SUPPLY_ITEM_CAPACITY)),
                "未到 10s 周期边界不应提前消耗"
            );
        }

        assert!(world.step(), "第 10s 边界应正常完成周期结算");
        for quota in REBUILDING_SUPPLY_QUOTAS {
            assert_eq!(
                world.rebuilding_supply.get(&quota.item).copied(),
                Some(u64::from(REBUILDING_SUPPLY_ITEM_CAPACITY - quota.amount)),
                "{:?} 在多个端口共享时仍只按全区一份每周期 {} 件消耗",
                quota.item,
                quota.amount
            );
            assert_eq!(
                world.metrics().rebuilding_delivered[quota.item.index()],
                u64::from(quota.amount),
                "计量口径应记录实际消耗量"
            );
            assert_eq!(
                world.metrics().consumed[quota.item.index()],
                u64::from(quota.amount),
                "重建交付应同时计入物品总消耗，供报表历史和现状汇总"
            );
        }
        for quota in REBUILDING_SUPPLY_QUOTAS {
            assert_eq!(
                world.warehouse()[quota.item.index()],
                0,
                "共享重建库存的周期消耗不应改写这三个物品的地区总仓库存"
            );
        }

        // 共享库存中任意一项不足一次完整配额时，本周期整套不扣除，其余两项继续留在缓存中积压。
        let insufficient = REBUILDING_SUPPLY_QUOTAS[0];
        world.rebuilding_supply.insert(insufficient.item, 3);
        let delivered_before: Vec<_> = REBUILDING_SUPPLY_QUOTAS
            .iter()
            .map(|q| world.metrics().rebuilding_delivered[q.item.index()])
            .collect();
        for _ in 0..cycle_ticks {
            assert!(world.step());
        }
        assert_eq!(
            world.rebuilding_supply.get(&insufficient.item).copied(),
            Some(3),
            "不足 5 件时不应扣掉这 3 件"
        );
        for (quota, before) in REBUILDING_SUPPLY_QUOTAS.iter().zip(delivered_before) {
            assert_eq!(
                world.metrics().rebuilding_delivered[quota.item.index()],
                before,
                "任意一项不足时，{:?} 本周期也不应单独扣除交付",
                quota.item
            );
        }
        for quota in &REBUILDING_SUPPLY_QUOTAS[1..] {
            assert_eq!(
                world.rebuilding_supply.get(&quota.item).copied(),
                Some(u64::from(REBUILDING_SUPPLY_ITEM_CAPACITY - quota.amount)),
                "缺少第一项时，{:?} 应保持原库存继续积压",
                quota.item
            );
        }
    }

    /// 校验任意连续转弯传送带格都能完整解析与运行。
    #[test]
    fn arbitrary_bent_belt_cells_are_supported() {
        // 东侧投影片内的 U 形传送带与普通直线传送带没有行为区别，7 个带格都应各自独立抽签。
        let world =
            world_after_nineteen_ticks(vec![belt(vec![[11, 2], [13, 2], [13, 4], [11, 4]])]);
        let zones = &world.compiled().formations;
        assert_eq!(zones.len(), 1);
        assert_eq!(zones[0].belt_cells.len(), 7, "弯折路径的 7 格都应被收集");

        let cells = zones[0].belt_cells.clone();
        let mut world = world;
        for &cell in &cells {
            world.cells[cell].item = Some(ItemId::Xiranite);
        }
        let before = world.metrics().produced[ItemId::Luminarite.index()];
        assert!(world.step());
        assert!(
            world.departed_items().is_empty(),
            "阵列原地转化不应产出路径离队事件"
        );
        let converted = world.metrics().produced[ItemId::Luminarite.index()] - before;
        assert_eq!(
            converted, 1,
            "默认种子下 7 个 20% 的独立判定应恰好转化 1 格"
        );
    }

    /// 校验空格传送带不消耗阵列转化机会。
    #[test]
    fn empty_belt_cells_do_not_consume_conversion_chances() {
        let world =
            world_after_nineteen_ticks(vec![belt(vec![[11, 2], [13, 2], [13, 4], [11, 4]])]);
        let cells = world.compiled().formations[0].belt_cells.clone();
        let mut world = world;
        // 第一个带格留空，其余 6 格放可转化物品；空格不参加抽签，不应占掉任何名额。
        for &cell in &cells[1..] {
            world.cells[cell].item = Some(ItemId::Xiranite);
        }
        let before = world.metrics().produced[ItemId::Luminarite.index()];
        assert!(world.step());
        assert_eq!(
            world.metrics().produced[ItemId::Luminarite.index()] - before,
            1,
            "空格不消耗抽签机会，默认种子下剩余 6 格中仍有 1 格转化为明状息壤"
        );
    }

    fn compile_forge_world(forge: BuildingPlacement) -> SimWorld {
        let base = CATALOG
            .base(RegionId::Wuling, "city")
            .expect("武陵城基地应存在");
        let factory = BaseFactory {
            buildings: vec![forge],
            ..BaseFactory::default()
        };
        let compiled =
            region_compile(RegionId::Wuling, &[(base, &factory)]).expect("阵列布局应能编译");
        SimWorld::new(
            Arc::new(compiled),
            SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            },
        )
    }

    /// 校验阵列形态始终存在，理论层数不受明晦炉开关影响。
    #[test]
    fn formation_shape_always_exists_and_theory_ignores_forge_switch() {
        let mut disabled = forge_at([2, 2]);
        disabled.disabled = true;
        disabled.formations.clear();
        let world = compile_forge_world(disabled);
        let zone = world
            .compiled()
            .formations
            .first()
            .expect("关闭的明晦炉仍应产生阵列区")
            .clone();
        assert_eq!(
            zone.contributors[0].1,
            FormationPolarity::Light,
            "未配置阵列极性时应缺省为明"
        );
        assert_eq!(
            crate::formation::theoretical_layers(&zone),
            crate::formation::FormationLayers { light: 1, dark: 0 },
            "理论层数只按已放置来源计算，不受炉子关闭影响"
        );
        assert_eq!(
            crate::formation::active_layers(&world, &zone),
            crate::formation::FormationLayers::default(),
            "关闭的炉子不贡献实际层数"
        );

        let enabled_world = compile_forge_world(forge_at([2, 2]));
        let enabled_zone = enabled_world.compiled().formations[0].clone();
        assert_eq!(
            crate::formation::active_layers(&enabled_world, &enabled_zone),
            crate::formation::FormationLayers::default(),
            "未激活的明晦炉不贡献实际层数"
        );
        let mut enabled_world = enabled_world;
        let forge_idx = enabled_world
            .compiled()
            .devices
            .iter()
            .position(|device| device.kind == BuildingId::ForgeOfLuminance)
            .expect("应存在明晦炉设备");
        enabled_world.devices[forge_idx].activation_energy = 20;
        assert_eq!(
            crate::formation::active_layers(&enabled_world, &enabled_zone),
            crate::formation::FormationLayers { light: 1, dark: 0 },
            "实际层数只按已激活来源计算"
        );
    }

    /// 校验配对成衡的阵列区按最低层数确定衡阵列形态。
    #[test]
    fn formation_kind_pairs_min_layers_as_equilibrium() {
        assert_eq!(
            FormationLayers { light: 1, dark: 2 }.formation_state(),
            Some(FormationState {
                kind: FormationKind::Equilibrium,
                layers: 1,
            }),
            "1 层明 + 2 层晦应按 1 阶衡阵结算"
        );
        assert_eq!(
            FormationLayers { light: 0, dark: 3 }.formation_state(),
            Some(FormationState {
                kind: FormationKind::Dark,
                layers: 3,
            })
        );
        assert_eq!(
            FormationLayers { light: 0, dark: 0 }.formation_state(),
            None
        );
    }
}
