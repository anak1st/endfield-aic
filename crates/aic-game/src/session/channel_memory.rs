//! 设备最近通道的观察缓存。
//!
//! 这里只保存会话展示所需的最近通道快照，不改变物理运行态，也不进入存档。
//! 多通道设备按配方分别保留；单通道设备只保留一条，并在切换到新配方时清除旧记录。

use std::collections::BTreeMap;

use aic_data::RecipeId;
use aic_sim::TICKS_PER_SEC;
use aic_sim::compiler::DeviceBehavior;
use aic_sim::world::{ActiveChannel, SimWorld};

/// 最近通道的保留时长（模拟拍，60 秒）。
pub const RECENT_CHANNEL_TTL_TICKS: u64 = 60 * TICKS_PER_SEC;

/// 单条最近通道的快照。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecentChannel {
    /// 配方标识。
    pub recipe: RecipeId,
    /// 最后一次观察到的剩余加工拍数。
    pub remaining_ticks: u32,
    /// 最后一次观察到该通道的模拟拍号。
    pub last_active_tick: u64,
}

/// 整个会话的最近通道缓存，按编译后的设备下标排列。
#[derive(Debug, Clone, Default)]
pub struct RecentChannels {
    /// 每台设备最近出现过的通道，按配方定义顺序排列。
    devices: Vec<BTreeMap<RecipeId, RecentChannel>>,
}

impl RecentChannels {
    /// 按设备数量创建空缓存。
    pub fn new(device_count: usize) -> Self {
        Self {
            devices: (0..device_count).map(|_| BTreeMap::new()).collect(),
        }
    }

    /// 返回指定设备的最近通道。
    pub fn for_device(&self, device_index: usize) -> Option<&BTreeMap<RecipeId, RecentChannel>> {
        self.devices.get(device_index)
    }

    /// 用当前世界的全部设备更新缓存并清理过期记录。
    pub fn observe(&mut self, world: &SimWorld) {
        let tick = world.tick();
        let compiled = world.compiled();
        for (device_index, state) in world.device_states().iter().enumerate() {
            let Some(dev) = compiled.devices.get(device_index) else {
                continue;
            };
            let Some(memory) = self.devices.get_mut(device_index) else {
                continue;
            };
            let multi_channel = matches!(dev.behavior, DeviceBehavior::Reactor { .. });
            Self::observe_device(memory, tick, multi_channel, &state.channels);
        }
    }

    /// 更新单台设备的最近通道；单通道设备切换配方时清除旧历史。
    fn observe_device(
        memory: &mut BTreeMap<RecipeId, RecentChannel>,
        tick: u64,
        multi_channel: bool,
        channels: &[ActiveChannel],
    ) {
        if channels.is_empty() {
            Self::retain_unexpired(memory, tick);
            return;
        }

        if multi_channel {
            for channel in channels {
                memory.insert(
                    channel.recipe,
                    RecentChannel {
                        recipe: channel.recipe,
                        remaining_ticks: channel.remaining_ticks,
                        last_active_tick: tick,
                    },
                );
            }
        } else {
            // 单通道设备只保留一条；新配方启动即视为切换，旧配方历史立即清除。
            memory.clear();
            if let Some(channel) = channels.first() {
                memory.insert(
                    channel.recipe,
                    RecentChannel {
                        recipe: channel.recipe,
                        remaining_ticks: channel.remaining_ticks,
                        last_active_tick: tick,
                    },
                );
            }
        }
        Self::retain_unexpired(memory, tick);
    }

    /// 删除超过保留时长的最近通道记录。
    fn retain_unexpired(memory: &mut BTreeMap<RecipeId, RecentChannel>, tick: u64) {
        memory.retain(|_, recent| {
            tick.saturating_sub(recent.last_active_tick) < RECENT_CHANNEL_TTL_TICKS
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(recipe: RecipeId, remaining_ticks: u32) -> ActiveChannel {
        ActiveChannel {
            recipe,
            remaining_ticks,
            outcome_index: None,
        }
    }

    #[test]
    fn single_channel_device_keeps_one_record_and_clears_on_recipe_switch() {
        let mut memory = BTreeMap::new();
        let recipe_a = RecipeId::ExtractOriginiumOre;
        let recipe_b = RecipeId::ExtractAmethystOre;

        RecentChannels::observe_device(&mut memory, 0, false, &[channel(recipe_a, 5)]);
        assert_eq!(memory.len(), 1, "单通道设备只保留一条记录");
        assert!(memory.contains_key(&recipe_a));

        RecentChannels::observe_device(&mut memory, 1, false, &[]);
        assert!(memory.contains_key(&recipe_a), "空通道期间保留最近配方");

        RecentChannels::observe_device(&mut memory, 30, false, &[channel(recipe_b, 5)]);
        assert_eq!(memory.len(), 1, "切换配方后旧历史应立即清除");
        assert!(!memory.contains_key(&recipe_a));
        assert!(memory.contains_key(&recipe_b));
    }

    #[test]
    fn recent_channel_expires_after_sixty_seconds_without_activity() {
        let mut memory = BTreeMap::new();
        let recipe = RecipeId::ExtractOriginiumOre;

        RecentChannels::observe_device(&mut memory, 0, false, &[channel(recipe, 5)]);
        RecentChannels::observe_device(&mut memory, 119, false, &[]);
        assert!(memory.contains_key(&recipe), "119 拍时仍应保留");

        RecentChannels::observe_device(&mut memory, 120, false, &[]);
        assert!(memory.is_empty(), "满 120 拍后应清除");
    }

    #[test]
    fn multi_channel_device_keeps_records_for_each_recipe() {
        let mut memory = BTreeMap::new();
        let recipe_a = RecipeId::ExtractOriginiumOre;
        let recipe_b = RecipeId::ExtractAmethystOre;

        RecentChannels::observe_device(
            &mut memory,
            0,
            true,
            &[channel(recipe_a, 5), channel(recipe_b, 8)],
        );
        RecentChannels::observe_device(&mut memory, 1, true, &[]);
        assert_eq!(memory.len(), 2, "多通道设备按配方分别保留");

        RecentChannels::observe_device(&mut memory, 60, true, &[channel(recipe_b, 3)]);
        RecentChannels::observe_device(&mut memory, 120, true, &[]);
        assert!(!memory.contains_key(&recipe_a), "先停止的配方先过期");
        assert!(memory.contains_key(&recipe_b), "仍活跃过的配方继续保留");

        RecentChannels::observe_device(&mut memory, 180, true, &[]);
        assert!(memory.is_empty(), "所有配方到期后清空");
    }
}
