//! 设备激活消耗的最近 10 秒滚动统计缓存。
//!
//! 缓存不属于物理世界与存档；每个仿真拍推进后观察一次累计消耗差值，
//! 以 20 拍（10 秒）为窗口换算成以 6/min 为步进的显示速度。

use aic_sim::SimWorld;

/// 最近 10 秒窗口对应的仿真拍数。
const WINDOW_TICKS: usize = 20;

/// 各设备最近 10 秒的激活消耗滚动窗口。
#[derive(Debug, Clone)]
pub struct RecentActivations {
    /// 每个窗口槽位保存的单拍消耗件数。
    samples: Vec<[u32; WINDOW_TICKS]>,
    /// 当前 10 秒窗口内累计消耗件数。
    sums: Vec<u32>,
    /// 上一拍观察到的设备累计消耗量。
    last_totals: Vec<u64>,
}

impl RecentActivations {
    /// 以当前世界的设备累计值为基线创建空窗口。
    pub fn new(world: &SimWorld) -> Self {
        let device_count = world.compiled().devices.len();
        let last_totals = (0..device_count)
            .map(|dev_idx| world.device_activation_consumed_total(dev_idx))
            .collect();
        Self {
            samples: vec![[0; WINDOW_TICKS]; device_count],
            sums: vec![0; device_count],
            last_totals,
        }
    }

    /// 每个仿真拍推进后调用，把新增消耗写入环形窗口。
    pub fn observe(&mut self, world: &SimWorld) {
        let cursor = world.tick() as usize % WINDOW_TICKS;
        for dev_idx in 0..self.last_totals.len() {
            let current = world.device_activation_consumed_total(dev_idx);
            let delta = current
                .saturating_sub(self.last_totals[dev_idx])
                .min(u64::from(u32::MAX)) as u32;
            self.last_totals[dev_idx] = current;
            let old = self.samples[dev_idx][cursor];
            self.samples[dev_idx][cursor] = delta;
            self.sums[dev_idx] = self.sums[dev_idx].saturating_sub(old).saturating_add(delta);
        }
    }

    /// 返回指定设备最近 10 秒激活消耗换算的每分钟速度（6/min 步进）。
    pub fn speed_per_min(&self, dev_idx: usize) -> u16 {
        self.sums
            .get(dev_idx)
            .copied()
            .unwrap_or(0)
            .saturating_mul(6)
            .min(u32::from(u16::MAX)) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::WINDOW_TICKS;

    #[test]
    fn window_is_ten_seconds_at_two_hz() {
        assert_eq!(WINDOW_TICKS, 20);
    }
}
