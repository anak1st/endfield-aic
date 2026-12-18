//! 通用 10 秒滑动窗与 `Median-3` 实时吞吐采样器。
//!
//! 同时服务于激活消耗速率与传送带/管道节点实时流量：
//! 底层以 20 拍（10 秒）环形窗记录精确单拍增量，对外输出最近 3 拍窗口值的中位数并按物理上限钳位，
//! 以 6/min 为步进消除相位共振导致的单拍 `0 / 12` 跳变与超上限假读数。

/// 10 秒实时吞吐窗口对应的仿真拍数（2Hz × 10s）。
pub const RATE_WINDOW_TICKS: usize = 20;

/// 通用实时速率滑动窗口（20 拍环形窗 + `Median-3` 去尖峰 + 物理上限钳位）。
#[derive(Debug, Clone)]
pub struct RateWindow {
    /// 最近 20 拍的单拍增量环形数组。
    samples: [u32; RATE_WINDOW_TICKS],
    /// 下一次写入的环形槽下标。
    cursor: usize,
    /// 当前 20 拍窗口内累计件数。
    sum: u32,
    /// 最近 3 拍的窗口累计值，用于计算 `Median-3` 过滤单拍尖峰。
    recent_sums: [u32; 3],
    /// 上一拍观测到的单调累计总量。
    last_total: u64,
    /// 该通道在 10 秒窗口内的物理上限（传送带 5、激活槽 5、管道 20）。
    max_per_window: u32,
}

impl RateWindow {
    /// 以当前单调累计总量与 10 秒物理上限初始化空窗口。
    pub fn new(initial_total: u64, max_per_window: u32) -> Self {
        Self {
            samples: [0; RATE_WINDOW_TICKS],
            cursor: 0,
            sum: 0,
            recent_sums: [0; 3],
            last_total: initial_total,
            max_per_window,
        }
    }

    /// 推进一拍并写入最新累计总量的单拍增量。
    pub fn observe(&mut self, current_total: u64) {
        let delta = current_total
            .saturating_sub(self.last_total)
            .min(u64::from(u32::MAX)) as u32;
        self.last_total = current_total;
        let old = self.samples[self.cursor];
        self.samples[self.cursor] = delta;
        self.cursor = (self.cursor + 1) % RATE_WINDOW_TICKS;
        self.sum = self.sum.saturating_sub(old).saturating_add(delta);
        self.recent_sums = [self.recent_sums[1], self.recent_sums[2], self.sum];
    }

    /// 返回经 `Median-3` 去尖峰与上限钳位后的每分钟速率（6/min 步进）。
    pub fn rate_per_min(&self) -> u16 {
        let filtered = median3(self.recent_sums).min(self.max_per_window);
        filtered.saturating_mul(6).min(u32::from(u16::MAX)) as u16
    }
}

/// 返回 3 个无符号整数的中位数。
fn median3([a, b, c]: [u32; 3]) -> u32 {
    a.max(b).min(a.min(b).max(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 校验三拍中值过滤抑制 6/min 采样窗口的相位尖峰。
    #[test]
    fn median3_suppresses_6_per_min_phase_jitter_spikes() {
        let mut window = RateWindow::new(0, 5);
        let mut total = 0u64;
        // 交替 19 拍 / 21 拍到达（长期精确 6/min），前 25 拍预热后应全程锁定 6/min
        let arrivals = [0u64, 19, 40, 59, 80, 99, 120];
        for tick in 0..135u64 {
            if arrivals.contains(&tick) {
                total += 1;
            }
            window.observe(total);
            if tick >= 22 {
                assert_eq!(
                    window.rate_per_min(),
                    6,
                    "第 {tick} 拍 19/21 拍抖动不应跳变为 0 或 12"
                );
            }
        }
    }

    /// 校验速率上限钳位到通道物理容量，停滞时干净降速。
    #[test]
    fn clamps_to_physical_cap_and_drops_cleanly_on_halt() {
        let mut window = RateWindow::new(0, 5);
        let mut total = 0u64;
        // 极端短时突发 8 件也不得超过 30/min（窗口上限 5）
        for _ in 0..8 {
            total += 1;
            window.observe(total);
        }
        assert_eq!(window.rate_per_min(), 30, "速率不得超过通道物理上限 30/min");

        // 停止后满 20 拍窗口再过 1 拍应干脆归零
        for _ in 0..22 {
            window.observe(total);
        }
        assert_eq!(window.rate_per_min(), 0, "停流滑出窗口后应干脆归零");
    }

    /// 校验真实 21/min 流量在 18 与 24/min 显示间交替而非被平滑掉。
    #[test]
    fn preserves_genuine_21_per_min_alternation() {
        let mut window = RateWindow::new(0, 5);
        let mut total = 0u64;
        // 每 40 拍精确送出 7 件（21/min），窗口内真实在 3 与 4 之间长周期交替
        let mut saw_18 = false;
        let mut saw_24 = false;
        for tick in 0..120u64 {
            if (tick * 7) % 40 < 7 {
                total += 1;
            }
            window.observe(total);
            if tick >= 25 {
                let rate = window.rate_per_min();
                assert!(
                    rate == 18 || rate == 24,
                    "21/min 真实吞吐应在 18/24 之间切换，实测 {rate}"
                );
                saw_18 |= rate == 18;
                saw_24 |= rate == 24;
            }
        }
        assert!(saw_18 && saw_24, "应忠实反映 18/min 与 24/min 交替而不抹平");
    }
}
