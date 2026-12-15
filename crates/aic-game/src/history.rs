//! 地区生产与消耗三档曲线历史时间桶（供生产报表曲线图与回档一致的历史趋势使用）。
//!
//! 历史数据按地区独立维护并随每次保存落盘到第三层 `history/<region>.json`，对应曲线图三档点位：
//! - 最近 60 分钟：60 个点（每 1 分钟 = 120 拍 1 点）；
//! - 最近 24 小时：24 个点（每 1 小时 1 点，由 60 个 1 分钟桶聚合）；
//! - 最近 7 天：14 个点（每 12 小时 1 点，由 12 个 1 小时桶聚合）。
//!
//! 每桶以整数件数稀疏记录非零变化物品，渲染曲线时按档位时长折算为「个/分钟」，零浮点累积漂移且体积恒定有界。

use std::collections::{BTreeMap, VecDeque};

use aic_data::ItemId;
use aic_sim::SimWorld;
use aic_sim::world::TICKS_PER_MIN;
use serde::{Deserialize, Serialize};

/// 历史数据格式版本号。
pub const HISTORY_FORMAT_VERSION: u32 = 1;
/// 最近 60 分钟档位容量（每 1 分钟 1 点，共 60 点）。
pub const BUCKETS_1M_CAP: usize = 60;
/// 最近 24 小时档位容量（每 1 小时 1 点，共 24 点）。
pub const BUCKETS_1H_CAP: usize = 24;
/// 最近 7 天档位容量（每 12 小时 1 点，共 14 点）。
pub const BUCKETS_12H_CAP: usize = 14;

/// 单个时间桶内的稀疏产耗统计（仅记录非零变化物品）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryBucket {
    /// 本桶结算时的统一世界拍号。
    pub end_tick: u64,
    /// 本桶内各物品产出总件数。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub produced: BTreeMap<ItemId, u64>,
    /// 本桶内各物品消耗总件数。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub consumed: BTreeMap<ItemId, u64>,
}

impl HistoryBucket {
    /// 将另一桶的产耗计数叠加到当前聚合桶中，并更新截止拍号。
    fn merge_from(&mut self, other: &Self) {
        self.end_tick = other.end_tick;
        for (&item, &count) in &other.produced {
            *self.produced.entry(item).or_insert(0) += count;
        }
        for (&item, &count) in &other.consumed {
            *self.consumed.entry(item).or_insert(0) += count;
        }
    }
}

/// 尚未凑满上一级桶的中间累加器（随存档持久化，保证断点续跑跨桶统计不丢失）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingRollup {
    /// 当前已累入的子桶数量。
    #[serde(default)]
    pub count: u8,
    /// 当前累计的产耗汇总。
    #[serde(default)]
    pub bucket: HistoryBucket,
}

/// 单个地区完整的三档生产消耗历史数据（对应第三层 `history/<region>.json`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionHistory {
    /// 历史格式版本号。
    #[serde(default = "default_history_version")]
    pub version: u32,
    /// 最近 60 分钟（每 1 分钟 1 点，最多 60 点）。
    #[serde(default)]
    pub buckets_1m: VecDeque<HistoryBucket>,
    /// 最近 24 小时（每 1 小时 1 点，最多 24 点）。
    #[serde(default)]
    pub buckets_1h: VecDeque<HistoryBucket>,
    /// 最近 7 天（每 12 小时 1 点，最多 14 点）。
    #[serde(default)]
    pub buckets_12h: VecDeque<HistoryBucket>,
    /// 距下一个 1 小时点的中间累加器（满 60 个 1 分钟桶归并）。
    #[serde(default)]
    pub pending_1h: PendingRollup,
    /// 距下一个 12 小时点的中间累加器（满 12 个 1 小时桶归并）。
    #[serde(default)]
    pub pending_12h: PendingRollup,
    /// 当前尚未凑满 1 分钟（120 拍）的已累计推进拍数（持久化保证任意拍存读档不丢相位）。
    #[serde(default)]
    pub ticks_since_sample: u64,
    /// 当前未满 1 分钟桶内已累计的产出增量（持久化避免读档后丢弃半分钟累计产耗）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pending_1m_produced: BTreeMap<ItemId, u64>,
    /// 当前未满 1 分钟桶内已累计的消耗增量。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pending_1m_consumed: BTreeMap<ItemId, u64>,
}

fn default_history_version() -> u32 {
    HISTORY_FORMAT_VERSION
}

impl Default for RegionHistory {
    fn default() -> Self {
        Self {
            version: HISTORY_FORMAT_VERSION,
            buckets_1m: VecDeque::new(),
            buckets_1h: VecDeque::new(),
            buckets_12h: VecDeque::new(),
            pending_1h: PendingRollup::default(),
            pending_12h: PendingRollup::default(),
            ticks_since_sample: 0,
            pending_1m_produced: BTreeMap::new(),
            pending_1m_consumed: BTreeMap::new(),
        }
    }
}

impl RegionHistory {
    /// 推入一个新的 1 分钟桶，并按 `60 → 12` 层级自动向上归并到 24 小时（24 点）与 7 天（14 点）档位。
    pub fn push_1m_bucket(&mut self, bucket_1m: HistoryBucket) {
        push_bounded(&mut self.buckets_1m, bucket_1m.clone(), BUCKETS_1M_CAP);

        self.pending_1h.bucket.merge_from(&bucket_1m);
        self.pending_1h.count += 1;
        if self.pending_1h.count >= 60 {
            let b1h = std::mem::take(&mut self.pending_1h.bucket);
            self.pending_1h.count = 0;
            push_bounded(&mut self.buckets_1h, b1h.clone(), BUCKETS_1H_CAP);

            self.pending_12h.bucket.merge_from(&b1h);
            self.pending_12h.count += 1;
            if self.pending_12h.count >= 12 {
                let b12h = std::mem::take(&mut self.pending_12h.bucket);
                self.pending_12h.count = 0;
                push_bounded(&mut self.buckets_12h, b12h, BUCKETS_12H_CAP);
            }
        }
    }
}

/// 绑定到单个 `SimWorld` 的运行期历史采样器（按 120 拍 = 1 分钟边界自动切桶）。
#[derive(Debug, Clone)]
pub struct HistoryTracker {
    /// 当前地区持久化历史数据本体（含未满 1 分钟的相位与中间累计量）。
    history: RegionHistory,
    /// 上一拍结算时的世界累计产出基线。
    last_produced: Vec<u64>,
    /// 上一拍结算时的世界累计消耗基线。
    last_consumed: Vec<u64>,
}

impl HistoryTracker {
    /// 从已恢复的历史数据与当前仿真世界初始化采样器基线（保留历史中持久化的采样相位与半桶增量）。
    pub fn new(mut history: RegionHistory, world: &SimWorld) -> Self {
        history.ticks_since_sample %= TICKS_PER_MIN;
        Self {
            history,
            last_produced: world.metrics().produced.clone(),
            last_consumed: world.metrics().consumed.clone(),
        }
    }

    /// 每推进 1 拍后调用；逐拍吸收产耗增量，累计满 120 拍（1 分钟）时结算一个新 1 分钟桶并向上归并。
    pub fn on_tick(&mut self, world: &SimWorld, unified_tick: u64) {
        for &item in ItemId::ALL {
            let idx = item.index();
            let cur_prod = world.metrics().produced[idx];
            let cur_cons = world.metrics().consumed[idx];
            let delta_prod = cur_prod.saturating_sub(self.last_produced[idx]);
            let delta_cons = cur_cons.saturating_sub(self.last_consumed[idx]);
            self.last_produced[idx] = cur_prod;
            self.last_consumed[idx] = cur_cons;
            if delta_prod > 0 {
                *self.history.pending_1m_produced.entry(item).or_insert(0) += delta_prod;
            }
            if delta_cons > 0 {
                *self.history.pending_1m_consumed.entry(item).or_insert(0) += delta_cons;
            }
        }

        self.history.ticks_since_sample += 1;
        if self.history.ticks_since_sample < TICKS_PER_MIN {
            return;
        }
        self.history.ticks_since_sample = 0;

        let bucket = HistoryBucket {
            end_tick: unified_tick,
            produced: std::mem::take(&mut self.history.pending_1m_produced),
            consumed: std::mem::take(&mut self.history.pending_1m_consumed),
        };
        self.history.push_1m_bucket(bucket);
    }

    /// 获取当前完整历史数据的只读引用（用于落盘快照或报表读取）。
    pub fn history(&self) -> &RegionHistory {
        &self.history
    }
}

/// 推入元素到定长环形队列，超出容量时淘汰最旧元素。
fn push_bounded<T>(queue: &mut VecDeque<T>, item: T, cap: usize) {
    if queue.len() >= cap {
        queue.pop_front();
    }
    queue.push_back(item);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证 `60 × 1m → 1h(24点)`、`12 × 1h → 12h(14点)` 三档聚合与容量上限。
    #[test]
    fn history_rollups_aggregate_60m_24h_7d_14pts_and_enforce_caps() {
        let mut hist = RegionHistory::default();
        // 模拟 8 天（8 × 24 × 60 = 11520 个 1 分钟桶），验证 60 点 / 24 点 / 14 点上限与准确聚合
        let total_1m: u64 = 8 * 24 * 60;
        for i in 1..=total_1m {
            let mut b = HistoryBucket {
                end_tick: i * TICKS_PER_MIN,
                ..HistoryBucket::default()
            };
            b.produced.insert(ItemId::OriginiumOre, 10);
            b.consumed.insert(ItemId::OriginiumOre, 4);
            hist.push_1m_bucket(b);
        }

        assert_eq!(
            hist.buckets_1m.len(),
            BUCKETS_1M_CAP,
            "最近 60 分钟应保留 60 点"
        );
        assert_eq!(
            hist.buckets_1h.len(),
            BUCKETS_1H_CAP,
            "最近 24 小时应保留 24 点"
        );
        assert_eq!(
            hist.buckets_12h.len(),
            BUCKETS_12H_CAP,
            "最近 7 天应保留 14 点（每 12 小时 1 点）"
        );
        assert_eq!(
            hist.buckets_1m[0].produced.get(&ItemId::OriginiumOre),
            Some(&10)
        );
        assert_eq!(
            hist.buckets_1h[0].produced.get(&ItemId::OriginiumOre),
            Some(&600)
        );
        assert_eq!(
            hist.buckets_12h[0].produced.get(&ItemId::OriginiumOre),
            Some(&7200)
        );
        assert_eq!(
            hist.buckets_12h[0].consumed.get(&ItemId::OriginiumOre),
            Some(&2880)
        );
    }
}
