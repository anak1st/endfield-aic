//! 生产报表：把地区历史桶、最近完整分钟的实际值与理论满速产耗汇总为一次响应。
//!
//! 现状来自逐拍账本；理论来自各设备的近期配方缓存、外部供源、资源配额与特殊终端的
//! 固定需求。两者互不约束，理论消耗高于理论产出正是原料缺口的提示。

use std::collections::VecDeque;

use aic_data::{BELT_CAPACITY_PER_MIN, CATALOG, ItemId, PIPE_CAPACITY_PER_MIN, RecipeId, RegionId};
use aic_sim::SimWorld;
use aic_sim::compiler::{ChannelKind, DeviceBehavior};
use aic_sim::formation::theoretical_layers;
use aic_sim::world::TICKS_PER_MIN;
use serde::Serialize;

use crate::history::{HistoryBucket, RegionHistory};

/// 一个物品在一分钟内的生产与消耗速率（件/分钟）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct ProductionRate {
    /// 每分钟产出件数。
    pub produced_per_min: f64,
    /// 每分钟消耗件数。
    pub consumed_per_min: f64,
}

/// 一档历史曲线：每个点对应一个已结算时间桶，并保留桶结束时的统一会话拍号。
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ProductionSeries {
    /// 每个点对应的统一会话拍号，与下面两条速率数组逐项对齐。
    pub end_ticks: Vec<u64>,
    /// 每个时间桶折算后的每分钟产出件数。
    pub produced_per_min: Vec<f64>,
    /// 每个时间桶折算后的每分钟消耗件数。
    pub consumed_per_min: Vec<f64>,
}

/// 理论折算所读取的近期配方缓存快照。
///
/// 普通单通道设备每个设备至多一条配方；反应池为当前活跃通道与有界最近配方（空闲满 10 分钟淘汰）；
/// 阵列区按区内每格传送带最近 10 分钟归属的可转化原料汇总独立格数（互斥、可直接相加）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TheoreticalRecipeCache {
    /// 按编译设备下标排列的缓存配方列表。
    pub device_recipes: Vec<Vec<RecipeId>>,
    /// 按编译阵列区下标排列的 `(可转化输入物品, 归属带格数)` 列表（单格只归属一种物品）。
    pub formation_input_cells: Vec<Vec<(ItemId, usize)>>,
}

/// 单个物品的现状、理论与三档历史。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProductionItemReport {
    /// 物品标识。
    pub item: ItemId,
    /// 最近一个已结算的 1 分钟桶内的实际产耗速率。
    pub actual: ProductionRate,
    /// 未关闭设备近期配方缓存、外部供源、资源配额、重建终端与阵列共享容量的满速折算。
    ///
    /// 产量与消耗各自独立汇总；消耗大于产量表示理论原料需求高于本地理论供给。
    pub theoretical: ProductionRate,
    /// 最近 60 分钟逐分钟历史。
    pub series_60m: ProductionSeries,
    /// 最近 24 小时逐小时历史。
    pub series_24h: ProductionSeries,
    /// 最近 7 天每 12 小时历史。
    pub series_7d: ProductionSeries,
}

/// 单个地区的生产报表。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProductionReport {
    /// 生成报表时的实时会话标识，供前端丢弃切档后的旧响应。
    pub session_id: String,
    /// 地区标识。
    pub region: RegionId,
    /// 地区中文名。
    pub region_name: &'static str,
    /// 当前统一会话拍号。
    pub tick: u64,
    /// 当前会话是否暂停。
    pub paused: bool,
    /// 最近 1 分钟档已积累的完整采样点数（最多 60）。
    pub completed_minutes: usize,
    /// 有实际、理论或历史流量的物品列表，保持 `ItemId::ALL` 的默认目录顺序。
    pub items: Vec<ProductionItemReport>,
}

/// 汇总一个地区的生产报表。
///
/// 现状取最近一个完整 1 分钟历史桶；理论按未关闭设备的近期配方缓存、外部供源、
/// 地区资源配额、重建终端的固定交付配额与阵列区已记录的转化输入折算满速需求。
pub fn build_production_report(
    session_id: &str,
    region: RegionId,
    unified_tick: u64,
    paused: bool,
    world: &SimWorld,
    history: &RegionHistory,
    recipe_cache: &TheoreticalRecipeCache,
) -> ProductionReport {
    debug_assert_eq!(world.compiled().region, region);

    let mut theoretical_produced = vec![0.0; ItemId::COUNT];
    let mut theoretical_consumed = vec![0.0; ItemId::COUNT];
    collect_theoretical_rates(
        world,
        recipe_cache,
        &mut theoretical_produced,
        &mut theoretical_consumed,
    );

    let latest_actual = history.buckets_1m.back();
    let item_count = ItemId::ALL.len();
    let mut items = Vec::with_capacity(item_count);
    for &item in ItemId::ALL {
        let idx = item.index();
        let actual = latest_actual.map_or_else(ProductionRate::default, |bucket| ProductionRate {
            produced_per_min: bucket_count(&bucket.produced, item) as f64,
            consumed_per_min: bucket_count(&bucket.consumed, item) as f64,
        });
        let theoretical = ProductionRate {
            produced_per_min: theoretical_produced[idx],
            consumed_per_min: theoretical_consumed[idx],
        };
        let series_60m = history_series(&history.buckets_1m, item, 1.0);
        let series_24h = history_series(&history.buckets_1h, item, 60.0);
        let series_7d = history_series(&history.buckets_12h, item, 720.0);

        let has_flow = actual.produced_per_min > 0.0
            || actual.consumed_per_min > 0.0
            || theoretical.produced_per_min > 0.0
            || theoretical.consumed_per_min > 0.0
            || series_has_flow(&series_60m)
            || series_has_flow(&series_24h)
            || series_has_flow(&series_7d);
        if !has_flow {
            continue;
        }
        items.push(ProductionItemReport {
            item,
            actual,
            theoretical,
            series_60m,
            series_24h,
            series_7d,
        });
    }

    ProductionReport {
        session_id: session_id.to_string(),
        region,
        region_name: CATALOG.region(region).name,
        tick: unified_tick,
        paused,
        completed_minutes: history.buckets_1m.len(),
        items,
    }
}

/// 从历史桶构造单个物品的一档速率曲线；桶内存放的是整段计数，按每桶分钟数折算。
fn history_series(
    buckets: &VecDeque<HistoryBucket>,
    item: ItemId,
    minutes_per_bucket: f64,
) -> ProductionSeries {
    let mut series = ProductionSeries::default();
    for bucket in buckets {
        series.end_ticks.push(bucket.end_tick);
        series
            .produced_per_min
            .push(bucket_count(&bucket.produced, item) as f64 / minutes_per_bucket);
        series
            .consumed_per_min
            .push(bucket_count(&bucket.consumed, item) as f64 / minutes_per_bucket);
    }
    series
}

/// 读取桶内指定物品的数量，缺失时按零处理。
fn bucket_count(counts: &std::collections::BTreeMap<ItemId, u64>, item: ItemId) -> u64 {
    counts.get(&item).copied().unwrap_or(0)
}

/// 历史曲线是否存在任意非零点。
fn series_has_flow(series: &ProductionSeries) -> bool {
    series
        .produced_per_min
        .iter()
        .chain(series.consumed_per_min.iter())
        .any(|value| *value > 0.0)
}

/// 汇总理论满载产耗：未关闭设备的近期配方缓存、外部供源、地区资源配额、
/// 重建终端的固定配额与阵列区已记录的转化输入。
///
/// 理论产量与理论消耗分别汇总，不按另一侧截断；消耗高于产量用于提示原料供给不足。
fn collect_theoretical_rates(
    world: &SimWorld,
    recipe_cache: &TheoreticalRecipeCache,
    produced: &mut [f64],
    consumed: &mut [f64],
) {
    for (dev_idx, dev) in world.compiled().devices.iter().enumerate() {
        if dev.disabled {
            continue;
        }
        let Some(recipes) = recipe_cache.device_recipes.get(dev_idx) else {
            continue;
        };
        for &recipe in recipes {
            add_recipe_full_load(recipe, produced, consumed);
        }
    }

    collect_external_source_rates(world, produced);
    collect_rebuilding_supply_rates(world, consumed);
    collect_theoretical_formation_rates(world, recipe_cache, produced, consumed);
}

/// 把指定配方按满速周期折算后累加到产耗数组。
fn add_recipe_full_load(recipe_id: RecipeId, produced: &mut [f64], consumed: &mut [f64]) {
    let recipe = CATALOG.recipe(recipe_id);
    let cycles_per_min = recipe.cycles_per_min();
    for input in recipe.inputs {
        consumed[input.item.index()] += input.amount * cycles_per_min;
    }
    for activation in recipe.activation_inputs {
        consumed[activation.item.index()] += activation.per_min;
    }
    for (item, amount) in recipe.expected_outputs() {
        produced[item.index()] += amount * cycles_per_min;
    }
}

/// 汇总重建供应端口的固定周期消耗配额。
///
/// 全地区端口共享一套重建缓存和同一个周期，同一时刻只结算一份配额：5 / 5 / 10 件每
/// 10 秒，折合 30 / 30 / 60 件/分钟。只要地区存在重建供应端口就计入一次，不按端口数倍增。
fn collect_rebuilding_supply_rates(world: &SimWorld, consumed: &mut [f64]) {
    let Some((cycle_ticks, quotas)) = world
        .compiled()
        .devices
        .iter()
        .find_map(|dev| match &dev.behavior {
            DeviceBehavior::RebuildingSupplyPort {
                cycle_ticks,
                quotas,
                ..
            } => Some((*cycle_ticks, *quotas)),
            _ => None,
        })
        .filter(|(cycle_ticks, _)| *cycle_ticks > 0)
    else {
        return;
    };
    let cycles_per_min = TICKS_PER_MIN as f64 / cycle_ticks as f64;
    for quota in quotas {
        consumed[quota.item.index()] += quota.amount as f64 * cycles_per_min;
    }
}

/// 汇总外部供源的理论供给上限：只计配了源物品的暗管出口与外部输入准入口。
fn collect_external_source_rates(world: &SimWorld, produced: &mut [f64]) {
    let mut source_capacity = vec![0.0; ItemId::COUNT];
    for dev in &world.compiled().devices {
        if let DeviceBehavior::ConduitOutlet {
            source: Some(item), ..
        } = &dev.behavior
        {
            source_capacity[item.index()] += dev.ports.len() as f64 * TICKS_PER_MIN as f64;
        }
    }
    for (nid, node) in world.compiled().nodes.iter().enumerate() {
        let Some(item) = node.external_source else {
            continue;
        };
        if let Some(limit) = node.total_limit
            && world.node_state(nid).total_passed >= limit
        {
            continue;
        }
        let channel_cap = match node.channel {
            ChannelKind::Belt => BELT_CAPACITY_PER_MIN,
            ChannelKind::Pipe => PIPE_CAPACITY_PER_MIN,
        };
        let rate_cap = node.rate_limit_per_min.map_or(channel_cap, f64::from);
        source_capacity[item.index()] += rate_cap.min(channel_cap);
    }

    let region = CATALOG.region(world.compiled().region);
    for &item in ItemId::ALL {
        let idx = item.index();
        let resource_limit = region
            .resource_limits
            .iter()
            .find(|limit| limit.item == item);
        match resource_limit {
            Some(limit) if CATALOG.item(item).matter.is_solid() => {
                produced[idx] += limit.per_min;
            }
            Some(limit) => {
                produced[idx] += source_capacity[idx].min(limit.per_min);
            }
            None => {
                produced[idx] += source_capacity[idx];
            }
        }
    }
}

/// 汇总各阵列区按带格 10 分钟归属统计的理论转化速率。
///
/// 阵列区内的每个传送带格同一时刻最多归属一种可转化原料，因此同区多种原料的理论消耗与产出
/// 严格互斥、可直接相加；理论相位/阶数取全部已放置来源设备，单格速率为 `转化率 × 60 / 周期`。
fn collect_theoretical_formation_rates(
    world: &SimWorld,
    recipe_cache: &TheoreticalRecipeCache,
    produced: &mut [f64],
    consumed: &mut [f64],
) {
    for (zone_idx, zone) in world.compiled().formations.iter().enumerate() {
        let Some(cached_cells) = recipe_cache.formation_input_cells.get(zone_idx) else {
            continue;
        };
        if cached_cells.is_empty() {
            continue;
        }
        let Some(state) = theoretical_layers(zone).formation_state() else {
            continue;
        };
        let rule = aic_data::formation_rule(state.kind);
        let ratio = f64::from(rule.ratio_pct_for_layers(state.layers)) / 100.0;
        let period_secs = f64::from(rule.period_secs.max(1));
        let conversions_per_cell_per_min = ratio * 60.0 / period_secs;
        if conversions_per_cell_per_min <= 0.0 {
            continue;
        }
        for &(cached_input, cell_count) in cached_cells {
            if cell_count == 0 {
                continue;
            }
            let Some(&(input, output)) = rule
                .conversions
                .iter()
                .find(|&&(from, _)| from == cached_input)
            else {
                continue;
            };
            let capacity_per_min = conversions_per_cell_per_min * cell_count as f64;
            consumed[input.index()] += capacity_per_min;
            produced[output.index()] += capacity_per_min;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use aic_data::{BuildingId, CATALOG, Direction, FormationPolarity, ItemId, RecipeId, RegionId};
    use aic_sim::{
        BaseFactory, BuildingPlacement, PathSegment, PowerMode, SimOptions, SimWorld,
        region_compile,
    };

    use super::*;
    use crate::session::telemetry::SessionTelemetry;

    fn place(kind: BuildingId, pos: [u16; 2]) -> BuildingPlacement {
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
            initial_items: BTreeMap::new(),
            formations: Vec::new(),
            auto_clear: false,
            outputs: BTreeMap::new(),
            source: None,
            sink: false,
        }
    }

    /// 校验三档历史按 1 / 60 / 720 分钟折算，现状取最近完整分钟。
    #[test]
    fn report_converts_history_buckets_to_per_minute_rates() {
        let base = CATALOG.base(RegionId::ValleyIv, "pass").unwrap();
        let factory = BaseFactory::default();
        let compiled = region_compile(RegionId::ValleyIv, &[(base, &factory)]).unwrap();
        let world = SimWorld::new(Arc::new(compiled), SimOptions::default());

        let item = ItemId::OriginiumOre;
        let mut history = RegionHistory::default();
        let mut first = HistoryBucket {
            end_tick: 120,
            ..HistoryBucket::default()
        };
        first.produced.insert(item, 12);
        first.consumed.insert(item, 3);
        let mut latest = HistoryBucket {
            end_tick: 240,
            ..HistoryBucket::default()
        };
        latest.produced.insert(item, 20);
        latest.consumed.insert(item, 5);
        history.push_1m_bucket(first);
        history.push_1m_bucket(latest);
        history.buckets_1h.push_back(HistoryBucket {
            end_tick: 7200,
            produced: BTreeMap::from([(item, 120)]),
            consumed: BTreeMap::from([(item, 60)]),
        });
        history.buckets_12h.push_back(HistoryBucket {
            end_tick: 86_400,
            produced: BTreeMap::from([(item, 720)]),
            consumed: BTreeMap::from([(item, 360)]),
        });

        let report = build_production_report(
            "sess-test",
            RegionId::ValleyIv,
            240,
            false,
            &world,
            &history,
            &TheoreticalRecipeCache::default(),
        );
        let row = report
            .items
            .iter()
            .find(|row| row.item == item)
            .expect("有历史流量的物品应出现在报表中");
        assert_eq!(row.actual.produced_per_min, 20.0);
        assert_eq!(row.actual.consumed_per_min, 5.0);
        assert_eq!(row.series_60m.end_ticks, vec![120, 240]);
        assert_eq!(row.series_60m.produced_per_min, vec![12.0, 20.0]);
        assert_eq!(row.series_60m.consumed_per_min, vec![3.0, 5.0]);
        assert_eq!(row.series_24h.produced_per_min, vec![2.0]);
        assert_eq!(row.series_24h.consumed_per_min, vec![1.0]);
        assert_eq!(row.series_7d.produced_per_min, vec![1.0]);
        assert_eq!(row.series_7d.consumed_per_min, vec![0.5]);
        assert_eq!(report.completed_minutes, 2);
        assert_eq!(report.region_name, "四号谷地");
        let ore = report
            .items
            .iter()
            .find(|row| row.item == ItemId::OriginiumOre)
            .expect("地区资源配额应出现在理论列");
        assert_eq!(ore.theoretical.produced_per_min, 560.0);
        assert_eq!(ore.actual.produced_per_min, 20.0);
        let reported_order: Vec<usize> = report.items.iter().map(|row| row.item.index()).collect();
        let mut default_order = reported_order.clone();
        default_order.sort_unstable();
        assert_eq!(reported_order, default_order, "报表应保持物品默认目录顺序");
    }

    /// 校验理论满载速率取自未关闭设备保留的最后配方，并按配方满速输入/输出折算。
    #[test]
    fn report_keeps_theoretical_rates_from_last_device_recipe() {
        let base = CATALOG.base(RegionId::ValleyIv, "pass").unwrap();
        let mut refining = place(BuildingId::RefiningUnit, [4, 2]);
        refining.initial_items.insert(ItemId::OriginiumOre, 1);
        let factory = BaseFactory {
            buildings: vec![refining],
            ..BaseFactory::default()
        };
        let compiled = region_compile(RegionId::ValleyIv, &[(base, &factory)]).unwrap();
        let mut world = SimWorld::new(
            Arc::new(compiled),
            SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            },
        );
        assert!(world.step(), "首拍应启动精炼通道");
        let recipe_id = world.device_states()[0]
            .last_recipe()
            .expect("启动后应保留最后运行配方");
        for _ in 0..6 {
            assert!(world.step(), "配方倒计时应正常推进");
        }
        assert!(
            world.device_states()[0].channels.is_empty(),
            "原料耗尽后应回到空闲并清空活跃通道"
        );
        assert_eq!(
            world.device_states()[0].last_recipe(),
            Some(recipe_id),
            "空闲后 10 分钟内仍应保留最后运行配方"
        );
        let telemetry = SessionTelemetry::new(&world);
        let recipe_cache = telemetry.theoretical_recipe_cache();

        let report = build_production_report(
            "sess-test",
            RegionId::ValleyIv,
            1,
            false,
            &world,
            &RegionHistory::default(),
            &recipe_cache,
        );
        let recipe = CATALOG.recipe(recipe_id);
        let input = recipe.inputs[0].item;
        let (output, output_per_cycle) = recipe.expected_outputs()[0];
        let input_row = report
            .items
            .iter()
            .find(|row| row.item == input)
            .expect("理论原料消耗应计入报表");
        assert!(
            (input_row.theoretical.consumed_per_min - recipe.input_rate_per_min(input)).abs()
                < 1e-9
        );
        let output_row = report
            .items
            .iter()
            .find(|row| row.item == output)
            .expect("理论产物产出应计入报表");
        assert!(
            (output_row.theoretical.produced_per_min - output_per_cycle * recipe.cycles_per_min())
                .abs()
                < 1e-9
        );
        assert_eq!(
            recipe_id,
            RecipeId::RefineOrigocrustFromOre,
            "首条候选配方应来自精炼炉默认矿石精炼"
        );
    }

    /// 校验配置了源物品的外部供源会把供水/供气上限计入理论生产。
    #[test]
    fn report_counts_external_source_capacity() {
        let base = CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap();
        let mut outlet = place(BuildingId::ConduitOutletManifold, [10, 10]);
        outlet.source = Some(ItemId::WaterClean);
        let factory = BaseFactory {
            buildings: vec![outlet],
            ..BaseFactory::default()
        };
        let compiled = region_compile(RegionId::Wuling, &[(base, &factory)]).unwrap();
        let expected = compiled.devices[0].ports.len() as f64 * 120.0;
        let world = SimWorld::new(
            Arc::new(compiled),
            SimOptions {
                power_mode: PowerMode::Infinite,
                ..SimOptions::default()
            },
        );

        let report = build_production_report(
            "sess-test",
            RegionId::Wuling,
            1,
            false,
            &world,
            &RegionHistory::default(),
            &TheoreticalRecipeCache::default(),
        );
        let water = report
            .items
            .iter()
            .find(|row| row.item == ItemId::WaterClean)
            .expect("外部供水应生成理论生产行");
        assert_eq!(water.theoretical.produced_per_min, expected);
        assert_eq!(water.actual.produced_per_min, 0.0);
    }

    /// 校验阵列理论值只取近期缓存转化通道与静态共享池容量，不按全部可能转化或带格物品算。
    #[test]
    fn report_uses_cached_formation_inputs_for_static_capacity() {
        let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
        let factory = BaseFactory {
            buildings: vec![BuildingPlacement {
                formations: vec![FormationPolarity::Light],
                ..place(BuildingId::ForgeOfLuminance, [2, 2])
            }],
            belts: vec![PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[11, 2], [13, 2], [13, 4], [11, 4]],
            }],
            ..BaseFactory::default()
        };
        let compiled = region_compile(RegionId::Wuling, &[(base, &factory)]).unwrap();
        let world = SimWorld::new(Arc::new(compiled), SimOptions::default());
        let cells = world.compiled().formations[0].belt_cells.len();
        assert_eq!(cells, 7, "示例弯折带应有 7 格落在 5×5 阵列区内");

        let report = build_production_report(
            "sess-test",
            RegionId::Wuling,
            1,
            false,
            &world,
            &RegionHistory::default(),
            &TheoreticalRecipeCache {
                device_recipes: vec![Vec::new()],
                formation_input_cells: vec![vec![(ItemId::Cuprium, 4), (ItemId::Xiranite, 3)]],
            },
        );
        // 单台明晦炉为 1 阶明阵：每格每 10 秒 20% 概率转化；4 格归属赤铜（4.8/min）、3 格归属息壤（3.6/min），严格互斥可相加。
        let expected_cuprium = 4.0 * 0.2 * 6.0;
        let expected_xiranite = 3.0 * 0.2 * 6.0;
        let row = |item: ItemId| report.items.iter().find(|row| row.item == item);
        let cuprium_lumin = row(ItemId::CupriumLumin).expect("缓存的赤铜转化应生成产物行");
        assert!((cuprium_lumin.theoretical.produced_per_min - expected_cuprium).abs() < 1e-9);
        assert_eq!(cuprium_lumin.theoretical.consumed_per_min, 0.0);
        let cuprium = row(ItemId::Cuprium).expect("缓存的赤铜转化应生成原料行");
        assert!((cuprium.theoretical.consumed_per_min - expected_cuprium).abs() < 1e-9);
        assert_eq!(cuprium.theoretical.produced_per_min, 0.0);
        let luminarite = row(ItemId::Luminarite).expect("归属息壤的 3 格应独立计算产物行");
        assert!((luminarite.theoretical.produced_per_min - expected_xiranite).abs() < 1e-9);
    }

    /// 重建终端的固定交付只按地区共享一份配额折算，不随端口数量倍增。
    #[test]
    fn report_counts_shared_rebuilding_quota_once_per_region() {
        use aic_data::{REBUILDING_SUPPLY_CYCLE_SECS, REBUILDING_SUPPLY_QUOTAS};

        let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
        let factory = BaseFactory {
            buildings: vec![
                place(BuildingId::RebuildingSupplyPort, [2, 2]),
                place(BuildingId::RebuildingSupplyPort, [7, 2]),
            ],
            ..BaseFactory::default()
        };
        let compiled = region_compile(RegionId::Wuling, &[(base, &factory)]).unwrap();
        let world = SimWorld::new(Arc::new(compiled), SimOptions::default());
        let report = build_production_report(
            "sess-test",
            RegionId::Wuling,
            1,
            false,
            &world,
            &RegionHistory::default(),
            &TheoreticalRecipeCache::default(),
        );

        for quota in REBUILDING_SUPPLY_QUOTAS {
            let expected = f64::from(quota.amount) * 60.0 / f64::from(REBUILDING_SUPPLY_CYCLE_SECS);
            let row = report
                .items
                .iter()
                .find(|row| row.item == quota.item)
                .expect("重建配额应生成理论消耗行");
            assert!((row.theoretical.consumed_per_min - expected).abs() < 1e-9);
            assert_eq!(row.theoretical.produced_per_min, 0.0);
        }
    }
}
