//! 仿真内核底层常量、物品缓存原语与通用辅助函数（无上层模块依赖）。
//!
//! 本模块处于 `aic-sim` 依赖图最底层，仅依赖 `aic-data` 与 `serde`，
//! 供 `factory`、`compiler`、`world`、`tick` 与 `save` 单向复用，避免跨层循环引用。

use aic_data::{
    ACTIVATION_RATE_MAX_PER_MIN, ACTIVATION_RATE_MIN_PER_MIN, CATALOG, ItemId, ItemMatter,
    RecipeId, SlotCounts,
};
use serde::{Deserialize, Serialize};

/// 2Hz 固定步长下的每秒 tick 数。
pub const TICKS_PER_SEC: u64 = 2;
/// 周期性结算边界（10 秒 = 20 ticks）。
pub const PERIOD_10S_TICKS: u64 = 10 * TICKS_PER_SEC;
/// 每分钟 tick 数（60 秒 = 120 ticks）。
pub const TICKS_PER_MIN: u64 = 60 * TICKS_PER_SEC;
/// 默认随机分支种子：固定种子保证同一存档的仿真可复现，产出仍按权重真实掷骰。
pub const DEFAULT_STOCHASTIC_SEED: u64 = 42;
/// 设备近期配方记忆的空闲淘汰时长（10 分钟 = 1200 ticks）。
pub const RECENT_RECIPE_TTL_TICKS: u64 = 10 * TICKS_PER_MIN;
/// 多通道反应池近期配方记忆的上限条数。
pub const REACTOR_MAX_RECENT_RECIPES: usize = 6;
/// 严格电网模式下允许冷启动等待燃料到达热能池的最大连续断电时长（10 分钟）。
pub const MAX_COLD_START_BLACKOUT_TICKS: u64 = 10 * TICKS_PER_MIN;

/// 激活槽位从最低维持速度到最高速度之间的离散档位数（`30/min ÷ 6/min = 5`）。
pub const ACTIVATION_MAX_STEPS: u32 = ACTIVATION_RATE_MAX_PER_MIN / ACTIVATION_RATE_MIN_PER_MIN;
/// 激活槽位内部物品缓存容量，与最大速率档位数一致。
pub const ACTIVATION_BUFFER_CAP: u32 = ACTIVATION_MAX_STEPS;
/// 单件激活物料注入的能量单位（对应 10 秒 = 20 ticks）。
pub const ACTIVATION_UNIT_ENERGY: u32 = PERIOD_10S_TICKS as u32;
/// 最低档（6/min）吸收上游物流到达抖动的正向能量容差（2 ticks）。
pub const ACTIVATION_SLACK: u32 = 2;
/// 激活漏桶能量上限（`5 × 20 = 100`）。
pub const ACTIVATION_MAX_ENERGY: u32 = ACTIVATION_UNIT_ENERGY * ACTIVATION_MAX_STEPS;

/// 按当前激活能量返回单拍消耗量（单槽漏桶模型，带 `ACTIVATION_SLACK` 抖动容差）。
///
/// 最低档（`1..=22`）保持每拍消耗 1 点能量以吸收 `6/min` 上游物流的抖动；
/// 更高能量按每 20 点升一档，最高每拍消耗 5 点（对应 `30/min` 满速消耗）。
pub const fn activation_drain_per_tick(energy: u32) -> u32 {
    if energy == 0 {
        0
    } else if energy <= ACTIVATION_UNIT_ENERGY + ACTIVATION_SLACK {
        1
    } else {
        let step = energy.div_ceil(ACTIVATION_UNIT_ENERGY);
        if step > ACTIVATION_MAX_STEPS {
            ACTIVATION_MAX_STEPS
        } else {
            step
        }
    }
}

/// 返回物品物态对应的中文标签。
pub const fn matter_label(matter: ItemMatter) -> &'static str {
    match matter {
        ItemMatter::Solid => "固态",
        ItemMatter::Liquid => "液态",
        ItemMatter::Gas => "气态",
    }
}

/// 序列化辅助判定：`u8` 为 `0` 时跳过输出。
pub(crate) fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

/// 序列化辅助判定：`u16` 为 `0` 时跳过输出。
pub(crate) fn is_zero_u16(v: &u16) -> bool {
    *v == 0
}

/// 序列化辅助判定：`u32` 为 `0` 时跳过输出。
pub(crate) fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

/// 序列化辅助判定：`u64` 为 `0` 时跳过输出。
pub(crate) fn is_zero_u64(v: &u64) -> bool {
    *v == 0
}

/// 序列化辅助判定：`usize` 为 `0` 时跳过输出。
pub(crate) fn is_zero_usize(v: &usize) -> bool {
    *v == 0
}

/// 序列化辅助判定：布尔字段为 `false` 时跳过输出。
pub(crate) fn is_false(v: &bool) -> bool {
    !*v
}

/// 缓存槽位容量约束。
///
/// `Shared` 是全部物态共享的槽位池（反应池等）；`Separate` 按物态分池计数（常规生产设备）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotLimit {
    /// 所有物态共享同一个槽位池。
    Shared(usize),
    /// 固态与流态（液态/气态）各自独立计数。
    Separate(SlotCounts),
}

impl SlotLimit {
    /// 固定单槽：只容纳一种物品。
    pub const fn single() -> Self {
        Self::Shared(1)
    }

    /// 统计缓存中与 `item` 同池的已用槽位数。
    fn used_by(self, buffer: &ItemBuffer, item: ItemId) -> usize {
        match self {
            Self::Shared(_) => buffer.slots.len(),
            Self::Separate(_) => {
                let is_solid = CATALOG.item(item).matter.is_solid();
                buffer
                    .slots
                    .iter()
                    .filter(|(id, _)| CATALOG.item(*id).matter.is_solid() == is_solid)
                    .count()
            }
        }
    }

    /// 与 `item` 同池的槽位上限。
    fn limit_for(self, item: ItemId) -> usize {
        match self {
            Self::Shared(limit) => limit,
            Self::Separate(counts) => usize::from(if CATALOG.item(item).matter.is_solid() {
                counts.solid
            } else {
                counts.fluid
            }),
        }
    }

    /// 判断当前缓存能否为一批尚未入槽的物品各新增一个槽位。
    ///
    /// `new_items` 必须都是当前缓存中不存在的物品，且已按种类去重。
    fn has_room_for_new(self, buffer: &ItemBuffer, new_items: &[ItemId]) -> bool {
        match self {
            Self::Shared(max_slots) => buffer.slots.len() + new_items.len() <= max_slots,
            Self::Separate(_) => {
                let new_solid = new_items
                    .iter()
                    .filter(|&&item| CATALOG.item(item).matter.is_solid())
                    .count();
                let new_fluid = new_items.len() - new_solid;
                if let Some(&probe) = new_items
                    .iter()
                    .find(|&&item| CATALOG.item(item).matter.is_solid())
                    && self.used_by(buffer, probe) + new_solid > self.limit_for(probe)
                {
                    return false;
                }
                if let Some(&probe) = new_items
                    .iter()
                    .find(|&&item| !CATALOG.item(item).matter.is_solid())
                    && self.used_by(buffer, probe) + new_fluid > self.limit_for(probe)
                {
                    return false;
                }
                true
            }
        }
    }
}

/// 紧凑多槽物品存储（零哈希查找热路径操作）。
#[derive(Debug, Clone, Default)]
pub struct ItemBuffer {
    /// 非空物品槽列表：每项为 `(物品标识, 当前数量)`。
    pub slots: Vec<(ItemId, u32)>,
}

impl ItemBuffer {
    /// 查询某物品当前数量。
    pub fn count(&self, item: ItemId) -> u32 {
        self.slots
            .iter()
            .find(|(id, _)| *id == item)
            .map_or(0, |(_, c)| *c)
    }

    /// 统计缓冲内所有物品总件数。
    pub fn total_count(&self) -> u32 {
        self.slots.iter().map(|&(_, c)| c).sum()
    }

    /// 预检单种物品能否按“单槽堆叠上限 + 槽位约束”写入。
    pub fn can_add(&self, item: ItemId, amount: u32, cap_per_item: u32, limit: SlotLimit) -> bool {
        if let Some(&(_, c)) = self.slots.iter().find(|(id, _)| *id == item) {
            c.saturating_add(amount) <= cap_per_item
        } else {
            amount <= cap_per_item && limit.has_room_for_new(self, &[item])
        }
    }

    /// 预检一批产出能否同时写入（完整校验每种物品堆叠上限与新增槽位占用，避免半途丢料）。
    pub fn can_add_all(
        &self,
        items: &[(ItemId, u32)],
        cap_per_item: u32,
        limit: SlotLimit,
    ) -> bool {
        let mut added: Vec<(ItemId, u32)> = Vec::with_capacity(items.len());
        for &(item, amt) in items {
            if amt == 0 {
                continue;
            }
            if let Some((_, sum)) = added.iter_mut().find(|(id, _)| *id == item) {
                *sum = sum.saturating_add(amt);
            } else {
                added.push((item, amt));
            }
        }
        let mut new_items = Vec::new();
        for (item, amt) in &added {
            let cur = self.count(*item);
            if cur.saturating_add(*amt) > cap_per_item {
                return false;
            }
            if cur == 0 {
                new_items.push(*item);
            }
        }
        limit.has_room_for_new(self, &new_items)
    }

    /// 按“每格最多堆叠 `cap_per_item`、槽位约束由 `limit` 给出、每种物品独占 1 格”尝试存入。
    pub fn try_add(
        &mut self,
        item: ItemId,
        amount: u32,
        cap_per_item: u32,
        limit: SlotLimit,
    ) -> bool {
        if !self.can_add(item, amount, cap_per_item, limit) {
            return false;
        }
        if let Some((_, c)) = self.slots.iter_mut().find(|(id, _)| *id == item) {
            *c += amount;
        } else {
            self.slots.push((item, amount));
        }
        true
    }

    /// 按多槽共享堆叠规则尝试存入（同一物品可跨槽堆叠，总占格数不超过 `slot_count`）。
    pub fn try_add_slotted(
        &mut self,
        item: ItemId,
        amount: u32,
        slot_cap: u32,
        slot_count: usize,
    ) -> bool {
        let cap = slot_cap.max(1);
        let used_slots: usize = self
            .slots
            .iter()
            .map(|&(_, c)| c.div_ceil(cap) as usize)
            .sum();
        if let Some((_, c)) = self.slots.iter_mut().find(|(id, _)| *id == item) {
            let old_s = (*c).div_ceil(cap) as usize;
            let new_s = (*c + amount).div_ceil(cap) as usize;
            if used_slots - old_s + new_s > slot_count {
                return false;
            }
            *c += amount;
            true
        } else {
            let need_s = amount.div_ceil(cap) as usize;
            if used_slots + need_s > slot_count {
                return false;
            }
            self.slots.push((item, amount));
            true
        }
    }

    /// 按多槽共享堆叠规则尽量存入至多 `amount` 件物品，返回实际存入件数。
    pub fn add_slotted_clamped(
        &mut self,
        item: ItemId,
        amount: u32,
        slot_cap: u32,
        slot_count: usize,
    ) -> u32 {
        if amount == 0 || slot_count == 0 {
            return 0;
        }
        let cap = slot_cap.max(1);
        let used_slots: usize = self
            .slots
            .iter()
            .map(|&(_, c)| c.div_ceil(cap) as usize)
            .sum();
        if let Some((_, c)) = self.slots.iter_mut().find(|(id, _)| *id == item) {
            let old_slots = (*c).div_ceil(cap) as usize;
            let other_slots = used_slots.saturating_sub(old_slots);
            let max_slots = slot_count.saturating_sub(other_slots);
            let max_total = (max_slots as u64)
                .saturating_mul(u64::from(cap))
                .min(u64::from(u32::MAX)) as u32;
            let room = max_total.saturating_sub(*c);
            let added = amount.min(room);
            *c += added;
            added
        } else {
            let free_slots = slot_count.saturating_sub(used_slots);
            let max_add = (free_slots as u64)
                .saturating_mul(u64::from(cap))
                .min(u64::from(u32::MAX)) as u32;
            let added = amount.min(max_add);
            if added > 0 {
                self.slots.push((item, added));
            }
            added
        }
    }

    /// 按“每格最多堆叠 `cap_per_item`、槽位约束由 `limit` 给出、每种物品独占 1 格”尽量存入至多 `amount` 件，返回实际存入件数。
    pub fn add_clamped(
        &mut self,
        item: ItemId,
        amount: u32,
        cap_per_item: u32,
        limit: SlotLimit,
    ) -> u32 {
        if amount == 0 || cap_per_item == 0 {
            return 0;
        }
        if let Some((_, c)) = self.slots.iter_mut().find(|(id, _)| *id == item) {
            let room = cap_per_item.saturating_sub(*c);
            let added = amount.min(room);
            *c += added;
            added
        } else if limit.has_room_for_new(self, &[item]) {
            let added = amount.min(cap_per_item);
            if added > 0 {
                self.slots.push((item, added));
            }
            added
        } else {
            0
        }
    }

    /// 扣除 `amount` 件物品（调用前需确保数量充足）。
    pub fn remove(&mut self, item: ItemId, amount: u32) -> bool {
        if let Some(pos) = self.slots.iter().position(|(id, _)| *id == item) {
            if self.slots[pos].1 < amount {
                return false;
            }
            self.slots[pos].1 -= amount;
            if self.slots[pos].1 == 0 {
                self.slots.swap_remove(pos);
            }
            true
        } else {
            false
        }
    }
}

/// 设备近期运行过的配方记录（供通道展示、报表理论折算与跨存档恢复，空闲满 10 分钟自动淘汰）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentRecipe {
    /// 配方标识。
    pub recipe: RecipeId,
    /// 最近一次处于运行态的世界拍号。
    pub last_active_tick: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 校验单物品独占槽位缓存（`try_add` / `remove`）的堆叠上限、槽数上限与清空回收。
    #[test]
    fn item_buffer_try_add_enforces_distinct_slots_and_cap() {
        let mut buf = ItemBuffer::default();
        assert!(buf.try_add(ItemId::OriginiumOre, 30, 50, SlotLimit::Shared(2)));
        assert!(buf.try_add(ItemId::OriginiumOre, 20, 50, SlotLimit::Shared(2)));
        assert!(
            !buf.try_add(ItemId::OriginiumOre, 1, 50, SlotLimit::Shared(2)),
            "超出单槽上限 50 时应拒收"
        );

        assert!(buf.try_add(ItemId::CupriumOre, 10, 50, SlotLimit::Shared(2)));
        assert!(
            !buf.try_add(ItemId::Carbon, 1, 50, SlotLimit::Shared(2)),
            "已占满 2 个独立物品槽时应拒绝第 3 种物品"
        );
        assert_eq!(buf.total_count(), 60);

        assert!(!buf.remove(ItemId::CupriumOre, 11), "库存不足时扣除应失败");
        assert!(buf.remove(ItemId::CupriumOre, 10));
        assert_eq!(buf.count(ItemId::CupriumOre), 0);
        // 清空后应释放槽位，允许新物品进入
        assert!(buf.try_add(ItemId::Carbon, 5, 50, SlotLimit::Shared(2)));
        assert_eq!(buf.count(ItemId::Carbon), 5);
    }

    /// 校验多槽共享堆叠缓存（`try_add_slotted` 与 `add_slotted_clamped`）的跨槽容量边界。
    #[test]
    fn item_buffer_slotted_methods_track_multi_slot_capacity() {
        let mut buf = ItemBuffer::default();
        // 6 槽 × 50 堆叠：同物品可存满 300 件，第 301 件被拒
        assert!(buf.try_add_slotted(ItemId::OriginiumOre, 50, 50, 6));
        assert!(buf.try_add_slotted(ItemId::OriginiumOre, 250, 50, 6));
        assert!(!buf.try_add_slotted(ItemId::OriginiumOre, 1, 50, 6));

        // 取出 51 件后剩余 249 件（占 5 槽），允许混装 1 槽其他物品（最多 50 件）
        assert!(buf.remove(ItemId::OriginiumOre, 51));
        assert_eq!(buf.add_slotted_clamped(ItemId::CupriumOre, 80, 50, 6), 50);
        assert_eq!(buf.count(ItemId::CupriumOre), 50);
        assert_eq!(
            buf.add_slotted_clamped(ItemId::OriginiumOre, 10, 50, 6),
            1,
            "已有 249 件仍可补满第 5 槽的最后 1 个空位"
        );
        assert_eq!(buf.count(ItemId::OriginiumOre), 250);
    }

    /// 校验批量产出预检（`can_add_all`）同时拦截多新产物超槽与同物品堆叠溢出。
    #[test]
    fn item_buffer_can_add_all_checks_combined_distinct_slots() {
        let mut buf = ItemBuffer::default();
        assert!(buf.try_add(ItemId::OriginiumOre, 45, 50, SlotLimit::Shared(2)));

        // 仅剩 1 个空闲槽：同时写入 2 种新产物必须整体拒绝，避免半途丢料
        assert!(
            !buf.can_add_all(
                &[(ItemId::CupriumOre, 1), (ItemId::Carbon, 1)],
                50,
                SlotLimit::Shared(2)
            ),
            "剩余 1 槽无法同时容纳 2 种新产物"
        );
        // 已有物品 + 1 种新产物恰好占满 2 槽，允许通过
        assert!(buf.can_add_all(
            &[(ItemId::OriginiumOre, 5), (ItemId::Carbon, 10)],
            50,
            SlotLimit::Shared(2)
        ));
        // 已有物品超堆叠上限则拒绝
        assert!(!buf.can_add_all(&[(ItemId::OriginiumOre, 6)], 50, SlotLimit::Shared(2)));
    }

    /// 校验按物态分池的槽位约束：固态与流态各自计数，批量预检同时受两类池与堆叠上限限制。
    #[test]
    fn item_buffer_slot_limit_separates_solid_and_fluid_pools() {
        let limit = SlotLimit::Separate(SlotCounts::new(1, 1));
        let mut buf = ItemBuffer::default();
        assert!(buf.try_add(ItemId::Carbon, 10, 50, limit));
        assert!(
            !buf.try_add(ItemId::CarbonStabilized, 1, 50, limit),
            "固态槽已满后不得再放入第二种固态物品"
        );
        assert!(buf.try_add(ItemId::WaterClean, 10, 50, limit));
        assert!(
            !buf.try_add(ItemId::Sewage, 1, 50, limit),
            "流态槽已满后不得再放入第二种流态物品"
        );
        assert!(buf.can_add_all(&[(ItemId::Carbon, 5), (ItemId::WaterClean, 5)], 50, limit));
        assert!(!buf.can_add_all(&[(ItemId::Carbon, 41), (ItemId::WaterClean, 5)], 50, limit));
        assert!(!buf.can_add_all(&[(ItemId::CupriumOre, 1)], 50, limit));
    }
}
