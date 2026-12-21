//! 单拍观测记账：`Meter` 决定是否采样，`LedgerEvent` 描述发生的计量事实。
//!
//! 物理演化代码只上报事件，不直接关心统计窗口开关；全部计数规则集中在
//! `LedgerEvent::record` 内，避免同一个布尔分支散落在各阶段。

use aic_data::ItemId;

use crate::world::WindowMetrics;

/// 观测统计的采样开关，随 tick 各阶段按值传递。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Meter {
    /// 当前是否处于稳态指标观测窗口。
    enabled: bool,
}

impl Meter {
    /// 使用观测窗口开关构造采样器。
    pub(crate) const fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    /// 记录一条计量事实；未开启观测时直接忽略。
    pub(crate) fn record(self, metrics: &mut WindowMetrics, event: LedgerEvent) {
        if self.enabled {
            event.record(metrics);
        }
    }
}

/// 单拍内发生的一条计量事实。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LedgerEvent {
    /// 生产、阵列转化或外部供料产生了指定数量物品。
    Produced { item: ItemId, count: u64 },
    /// 物品被配方、激活、燃烧、清槽、重建交付或外排销毁而离开可用流。
    Consumed { item: ItemId, count: u64 },
    /// 地区矿机向共享总仓注入了指定数量物品。
    MinedIn { item: ItemId, count: u64 },
    /// 基地外圈泵或气矿注入了指定数量物品。
    ExternalIn { item: ItemId, count: u64 },
    /// 未配对暗管外排了指定数量物品（同时是总消耗的子项）。
    ExternalSunk { item: ItemId, count: u64 },
    /// 指定数量物品存入了共享总仓。
    WarehouseIn { item: ItemId, count: u64 },
    /// 指定数量物品从共享总仓取出。
    WarehouseOut { item: ItemId, count: u64 },
    /// 共享总仓满仓拒收了指定件数物品。
    WarehouseFullRejected { item: ItemId, count: u64 },
    /// 重建供应端口在周期结算中消耗并交付了指定数量的任务物品（同时是总消耗的子项）。
    RebuildingDelivered { item: ItemId, count: u64 },
    /// 设备本拍处于运行态。
    DeviceWorking { device: usize },
    /// 设备本拍处于输出阻塞态。
    DeviceBlocked { device: usize },
    /// 设备完成了一个制作周期。
    DeviceCycleCompleted { device: usize },
    /// 反应池自动清槽丢弃了指定数量物品。
    DeviceOverflowCleared { device: usize, count: u64 },
    /// 一个 tick 完整结束时的电网与断电样本。
    Tick {
        power_generation_w: u32,
        power_outage: bool,
    },
}

impl LedgerEvent {
    /// 将事件累加到观测窗口计数中。
    fn record(self, metrics: &mut WindowMetrics) {
        match self {
            Self::Produced { item, count } => metrics.produced[item.index()] += count,
            Self::Consumed { item, count } => metrics.consumed[item.index()] += count,
            Self::MinedIn { item, count } => metrics.mined_in[item.index()] += count,
            Self::ExternalIn { item, count } => metrics.external_in[item.index()] += count,
            Self::ExternalSunk { item, count } => {
                metrics.external_sunk[item.index()] += count;
                metrics.consumed[item.index()] += count;
            }
            Self::WarehouseIn { item, count } => metrics.warehouse_in[item.index()] += count,
            Self::WarehouseOut { item, count } => metrics.warehouse_out[item.index()] += count,
            Self::WarehouseFullRejected { item, count } => {
                metrics.warehouse_full_rejects[item.index()] += count;
            }
            Self::RebuildingDelivered { item, count } => {
                metrics.rebuilding_delivered[item.index()] += count;
                metrics.consumed[item.index()] += count;
            }
            Self::DeviceWorking { device } => metrics.devices[device].working_ticks += 1,
            Self::DeviceBlocked { device } => metrics.devices[device].blocked_ticks += 1,
            Self::DeviceCycleCompleted { device } => metrics.devices[device].completed_cycles += 1,
            Self::DeviceOverflowCleared { device, count } => {
                metrics.devices[device].overflow_cleared += count;
            }
            Self::Tick {
                power_generation_w,
                power_outage,
            } => {
                metrics.ticks += 1;
                metrics.total_power_gen_ticks += u64::from(power_generation_w);
                if power_outage {
                    metrics.blackout_ticks += 1;
                }
            }
        }
    }
}
