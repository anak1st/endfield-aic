//! 生产报表：把地区历史桶、最近完整分钟的实际值与设备配方、外部供源、资源配额和
//! 生效阵列的理论满载值汇总为前端一次请求即可展示的数据。

use std::collections::VecDeque;

use aic_data::{CATALOG, ItemId, RegionId};
use aic_sim::SimWorld;
use aic_sim::compiler::DeviceBehavior;
use aic_sim::formation::active_layers;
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

/// 单个物品的现状、理论与三档历史。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProductionItemReport {
    /// 物品标识。
    pub item: ItemId,
    /// 最近一个已结算的 1 分钟桶内的实际产耗速率。
    pub actual: ProductionRate,
    /// 当前可运行设备的活跃配方通道满速折算，以及当前生效阵列的转化估算。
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
/// 现状取最近一个完整 1 分钟历史桶；理论汇总未关闭设备的活跃或最近运行配方通道、
/// 外部供源与地区资源配额，阵列按当前生效阶数和区内已出现可转化物品的传送带格折算。
pub fn build_production_report(
    session_id: &str,
    region: RegionId,
    unified_tick: u64,
    paused: bool,
    world: &SimWorld,
    history: &RegionHistory,
) -> ProductionReport {
    debug_assert_eq!(world.compiled().region, region);

    let mut theoretical_produced = vec![0.0; ItemId::COUNT];
    let mut theoretical_consumed = vec![0.0; ItemId::COUNT];
    collect_theoretical_rates(world, &mut theoretical_produced, &mut theoretical_consumed);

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

/// 汇总理论满载产耗：未关闭设备的活跃通道或保留的最后配方、外部供源与地区资源配额。
fn collect_theoretical_rates(world: &SimWorld, produced: &mut [f64], consumed: &mut [f64]) {
    for (dev_idx, dev) in world.compiled().devices.iter().enumerate() {
        if dev.disabled {
            continue;
        }
        let state = &world.device_states()[dev_idx];
        if !state.channels.is_empty() {
            for channel in &state.channels {
                add_recipe_full_load(channel.recipe, produced, consumed);
            }
        } else if let Some(recipe) = state.last_recipe {
            add_recipe_full_load(recipe, produced, consumed);
        }
    }

    collect_external_source_rates(world, produced);
    collect_active_formation_rates(world, produced, consumed);
}

/// 把指定配方按满速周期折算后累加到产耗数组。
fn add_recipe_full_load(recipe_id: aic_data::RecipeId, produced: &mut [f64], consumed: &mut [f64]) {
    let recipe = CATALOG.recipe(recipe_id);
    let cycles_per_min = recipe.cycles_per_min();
    for input in recipe.inputs {
        consumed[input.item.index()] += input.amount * cycles_per_min;
    }
    for (item, amount) in recipe.expected_outputs() {
        produced[item.index()] += amount * cycles_per_min;
    }
}

/// 汇总外部供源的理论供给上限：只计配了源物品的暗管出口与外部输入准入口。
fn collect_external_source_rates(world: &SimWorld, produced: &mut [f64]) {
    let mut source_capacity = vec![0.0; ItemId::COUNT];
    for dev in &world.compiled().devices {
        if let DeviceBehavior::ConduitOutlet { source: Some(item) } = &dev.behavior {
            source_capacity[item.index()] += dev.ports.len() as f64 * TICKS_PER_MIN as f64;
        }
    }
    for node in &world.compiled().nodes {
        if let Some(item) = node.external_source {
            let rate_cap = node
                .rate_limit_per_min
                .map_or(TICKS_PER_MIN as f64, f64::from);
            source_capacity[item.index()] += rate_cap.min(TICKS_PER_MIN as f64);
        }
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

/// 汇总当前生效阵列区内已承载可转化物品的传送带格满速转化速率。
fn collect_active_formation_rates(world: &SimWorld, produced: &mut [f64], consumed: &mut [f64]) {
    for zone in &world.compiled().formations {
        let Some(state) = active_layers(world, zone).formation_state() else {
            continue;
        };
        let rule = aic_data::formation_rule(state.kind);
        let ratio = f64::from(rule.ratio_pct_for_layers(state.layers)) / 100.0;
        let period_secs = f64::from(rule.period_secs.max(1));
        let conversions_per_min = ratio * 60.0 / period_secs;
        if conversions_per_min <= 0.0 {
            continue;
        }
        for &cell_idx in &zone.belt_cells {
            let Some(item) = world.cells()[cell_idx].item else {
                continue;
            };
            let Some(&(input, output)) = rule
                .conversions
                .iter()
                .find(|&&(input, output)| input == item || output == item)
            else {
                continue;
            };
            consumed[input.index()] += conversions_per_min;
            produced[output.index()] += conversions_per_min;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use aic_data::{BuildingId, CATALOG, ItemId, RecipeId, RegionId};
    use aic_sim::{
        BaseFactory, BuildingPlacement, PowerMode, SimOptions, SimWorld, region_compile,
    };

    use super::*;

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
            .last_recipe
            .expect("启动后应保留最后运行配方");
        for _ in 0..6 {
            assert!(world.step(), "配方倒计时应正常推进");
        }
        assert!(
            world.device_states()[0].channels.is_empty(),
            "原料耗尽后应回到空闲并清空活跃通道"
        );
        assert_eq!(
            world.device_states()[0].last_recipe,
            Some(recipe_id),
            "空闲后仍应保留最后运行配方"
        );

        let report = build_production_report(
            "sess-test",
            RegionId::ValleyIv,
            1,
            false,
            &world,
            &RegionHistory::default(),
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
        );
        let water = report
            .items
            .iter()
            .find(|row| row.item == ItemId::WaterClean)
            .expect("外部供水应生成理论生产行");
        assert_eq!(water.theoretical.produced_per_min, expected);
        assert_eq!(water.actual.produced_per_min, 0.0);
    }
}
