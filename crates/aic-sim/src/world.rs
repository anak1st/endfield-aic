//! 离散仿真运行态世界与共享资源池。
//!
//! 全量运行态采用紧凑扁平数组（按节点索引、设备索引与 `ItemId::index()` 直接寻址），
//! 在 2Hz 热循环中零哈希查找、零堆分配。

use aic_data::{BuildingId, CATALOG, ItemId, ItemMatter, RecipeId, RegionDef};

use crate::compiler::{CompiledRegion, DeviceBehavior};

/// 单格默认缓冲槽容量（对应实机生产设备 50 格堆栈上限）。
pub const MACHINE_SLOT_CAP: u32 = 50;
/// 暗管端点的流体缓冲容量（保持与单机槽位一致，加快稳态收敛且不影响 120/240/min 满速吞吐）。
pub const CONDUIT_BUFFER_CAP: u32 = 50;
/// 协议储存箱单物品缓冲上限（6 槽 × 50）。
pub const STASH_ITEM_CAP: u32 = 300;
/// 2Hz 固定步长下的每秒 tick 数。
pub const TICKS_PER_SEC: u64 = 2;
/// 周期性结算边界（10 秒 = 20 ticks）。
pub const PERIOD_10S_TICKS: u64 = 20;
/// 协议储存箱周期性远程上传间隔（3 秒 = 6 ticks）。
pub const STASH_UPLOAD_PERIOD_TICKS: u64 = 6;
/// 每分钟 tick 数（60 秒 = 120 ticks）。
pub const TICKS_PER_MIN: u64 = 120;

/// 共享总仓在满仓临界点上的判定策略（用于压测不同服务端实现下的防堵鲁棒性）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FullWarehousePolicy {
    /// 先执行出仓再执行入仓，减少满仓边界顿挫。
    #[default]
    OutBeforeIn,
    /// 多轮收敛重扫（单 tick 内只要有出仓腾出空位，同拍入仓即可补入）。
    MultiPassConverge,
    /// 严格单轮按实体顺序扫描（最严苛压测模式）。
    SinglePassStrict,
}

/// 仿真运行参数配置。
#[derive(Debug, Clone)]
pub struct SimOptions {
    /// 总仿真时长（秒），默认 86400 秒（24 小时）。
    pub duration_secs: u64,
    /// 预热时长（秒），稳态速率仅统计 `[warmup_secs, duration_secs)` 窗口，默认 3600 秒（1 小时）。
    pub warmup_secs: u64,
    /// 满仓边界策略开关。
    pub warehouse_policy: FullWarehousePolicy,
    /// 地区共享仓库单物品上限（默认取 `RegionDef::warehouse_cap_per_item`）。
    pub warehouse_cap_override: Option<u64>,
    /// 是否为农作种子/原植物与矿物预置启动底料（避免零库存冷启动卡死正增益种植闭环）。
    pub seed_initial_stock: bool,
}

impl Default for SimOptions {
    fn default() -> Self {
        Self {
            duration_secs: 24 * 3600,
            warmup_secs: 3600,
            warehouse_policy: FullWarehousePolicy::OutBeforeIn,
            warehouse_cap_override: None,
            seed_initial_stock: true,
        }
    }
}

/// 1 槽物流节点运行态。
#[derive(Debug, Clone, Default)]
pub struct NodeState {
    /// 当前槽内物品。
    pub item: Option<ItemId>,
    /// 距可移出的剩余冷却 tick（进入时设为周期：传送带 4、管道 1）。
    pub cooldown: u8,
    /// 分流器多出口轮询游标。
    pub out_cursor: usize,
    /// 汇流器多入口轮询游标。
    pub in_cursor: usize,
    /// 准入口当前 10 秒窗口剩余可放行件数。
    pub window_quota: u32,
    /// 准入口 `1/6` 余数累加器（支持非 6 倍数限流速率精确无漂移）。
    pub window_rem: u32,
    /// 准入口定量通行累计已放行件数。
    pub total_passed: u32,
}

/// 生产通道运行态（常规机 1 条，反应池 5 条，扩容反应池 8 条）。
#[derive(Debug, Clone, Copy)]
pub struct ActiveChannel {
    pub recipe: RecipeId,
    /// 剩余加工 tick 数；为 0 表示加工完成但输出槽满（阻塞等待）。
    pub remaining_ticks: u32,
}

/// 紧凑多槽物品存储（零堆分配热路径操作）。
#[derive(Debug, Clone, Default)]
pub struct ItemBuffer {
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

    /// 尝试存入 `amount` 件物品（受 `cap_per_item` 与 `max_distinct` 限制）。
    pub fn try_add(
        &mut self,
        item: ItemId,
        amount: u32,
        cap_per_item: u32,
        max_distinct: usize,
    ) -> bool {
        if let Some((_, c)) = self.slots.iter_mut().find(|(id, _)| *id == item) {
            if *c + amount > cap_per_item {
                return false;
            }
            *c += amount;
            true
        } else {
            if self.slots.len() >= max_distinct || amount > cap_per_item {
                return false;
            }
            self.slots.push((item, amount));
            true
        }
    }

    /// 存入最多不超过 `cap_per_item` 的数量，返回被溢出丢弃的数量（用于 `auto_clear`）。
    pub fn add_clamped(&mut self, item: ItemId, amount: u32, cap_per_item: u32) -> u32 {
        if let Some((_, c)) = self.slots.iter_mut().find(|(id, _)| *id == item) {
            let space = cap_per_item.saturating_sub(*c);
            let added = amount.min(space);
            *c += added;
            amount - added
        } else {
            let added = amount.min(cap_per_item);
            if added > 0 {
                self.slots.push((item, added));
            }
            amount - added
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

    /// 取出 1 件满足条件的物品（用于设备输出口拉料）。
    pub fn take_one_matching<F>(&mut self, mut predicate: F) -> Option<ItemId>
    where
        F: FnMut(ItemId) -> bool,
    {
        let pos = self
            .slots
            .iter()
            .position(|&(id, count)| count > 0 && predicate(id))?;
        let item = self.slots[pos].0;
        self.slots[pos].1 -= 1;
        if self.slots[pos].1 == 0 {
            self.slots.swap_remove(pos);
        }
        Some(item)
    }
}

/// 单个状态设备的运行态。
#[derive(Debug, Clone, Default)]
pub struct DeviceState {
    /// 输入缓存（对于反应池/扩容反应池/协议储存箱/暗管，亦为主共享缓存）。
    pub inputs: ItemBuffer,
    /// 输出缓存（常规生产机独立于输入缓存）。
    pub outputs: ItemBuffer,
    /// 激活口专用缓存（息壤气 / 液化息壤 / 惰气 / 酸气）。
    pub activation: ItemBuffer,
    /// 当前激活状态剩余 tick（>0 表示已激活）。
    pub active_ticks: u32,
    /// 气体散布机当前生效的气体类型。
    pub active_gas: Option<ItemId>,
    /// 正在运行或输出阻塞中的配方通道。
    pub channels: Vec<ActiveChannel>,
    /// 统计窗口内的工作 tick 计数。
    pub working_ticks: u64,
    /// 统计窗口内的输出阻塞 tick 计数。
    pub blocked_ticks: u64,
    /// 统计窗口内完成的制作周期数。
    pub completed_cycles: u64,
    /// 统计窗口内自动溢流清理件数。
    pub overflow_cleared: u64,
    /// 端口级传送带冷却计时器（确保每个物理带口严格不超过 1 件 / 4 tick = 30/min）。
    pub port_cooldowns: Vec<u8>,
}

/// 单个地区有限自然资源的精确 `1/6` 余数累加池。
#[derive(Debug, Clone, Copy, Default)]
pub struct ResourceQuota {
    /// 是否受地区配额上限约束。
    pub is_limited: bool,
    /// 每分钟配额（整数）。
    pub per_min: u64,
    /// `1/6` 单位余数累加器（每 10s 累加 `per_min`，每满 6 释放 1 件完整物品）。
    pub sixth_remainder: u64,
    /// 当前可用配额库存（仅气体/外部流体使用；固态矿直接注入共享总仓）。
    pub available: u64,
}

/// 稳态统计窗口内的全量计数快照。
#[derive(Debug, Clone)]
pub struct WindowMetrics {
    /// 统计窗口时长（tick 数）。
    pub ticks: u64,
    /// 各物品由生产/阵列/外部产出的总件数。
    pub produced: Vec<u64>,
    /// 各物品被生产/激活/燃烧/处理消耗的总件数。
    pub consumed: Vec<u64>,
    /// 各物品存入共享总仓（存货口 + 协议储存箱）的总件数。
    pub warehouse_in: Vec<u64>,
    /// 各物品从共享总仓（取货口）取出的总件数。
    pub warehouse_out: Vec<u64>,
    /// 各物品由地区矿机注入总仓的总件数。
    pub mined_in: Vec<u64>,
    /// 各物品由基地外圈水泵/气泵/酸泵注入的总件数。
    pub external_in: Vec<u64>,
    /// 各物品经未配对暗管入口排出的总件数。
    pub external_sunk: Vec<u64>,
    /// 各物品交付至重建供应端口的总件数。
    pub rebuilding_delivered: Vec<u64>,
    /// 各物品因满仓拒收的次数（用于诊断爆仓风险）。
    pub warehouse_full_rejects: Vec<u64>,
    /// 窗口内总发电量积分（W × tick）。
    pub total_power_gen_ticks: u64,
}

impl WindowMetrics {
    pub fn new() -> Self {
        let n = ItemId::COUNT;
        Self {
            ticks: 0,
            produced: vec![0; n],
            consumed: vec![0; n],
            warehouse_in: vec![0; n],
            warehouse_out: vec![0; n],
            mined_in: vec![0; n],
            external_in: vec![0; n],
            external_sunk: vec![0; n],
            rebuilding_delivered: vec![0; n],
            warehouse_full_rejects: vec![0; n],
            total_power_gen_ticks: 0,
        }
    }

    pub fn reset(&mut self) {
        self.ticks = 0;
        self.produced.fill(0);
        self.consumed.fill(0);
        self.warehouse_in.fill(0);
        self.warehouse_out.fill(0);
        self.mined_in.fill(0);
        self.external_in.fill(0);
        self.external_sunk.fill(0);
        self.rebuilding_delivered.fill(0);
        self.warehouse_full_rejects.fill(0);
        self.total_power_gen_ticks = 0;
    }
}

impl Default for WindowMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// 离散仿真运行态世界。
pub struct SimWorld<'a> {
    pub compiled: &'a CompiledRegion,
    pub region_def: &'static RegionDef,
    pub options: SimOptions,
    pub tick: u64,
    pub warmup_ticks: u64,
    pub warehouse_cap: u64,
    /// 地区共享总仓库存（按 `ItemId::index()` 索引）。
    pub warehouse: Vec<u64>,
    /// 各有限自然资源的 `1/6` 余数配额池（按 `ItemId::index()` 索引）。
    pub quotas: Vec<ResourceQuota>,
    /// 所有 1 槽物流节点运行态。
    pub nodes: Vec<NodeState>,
    /// 所有状态设备运行态。
    pub devices: Vec<DeviceState>,
    /// 阵列转化确定性配额累加器（按 `formations` 索引）。
    pub formation_accum: Vec<u64>,
    /// 稳态统计窗口数据。
    pub metrics: WindowMetrics,
    /// 预热结束时的仓库快照，用于核算稳态净库存变化趋势。
    pub warehouse_at_warmup: Vec<u64>,
}

impl<'a> SimWorld<'a> {
    /// 根据编译拓扑与运行选项初始化仿真世界。
    pub fn new(compiled: &'a CompiledRegion, options: SimOptions) -> Self {
        let region_def = CATALOG.region(compiled.region);
        let warehouse_cap = options
            .warehouse_cap_override
            .unwrap_or(region_def.warehouse_cap_per_item as u64);
        let warmup_ticks = options.warmup_secs * TICKS_PER_SEC;

        let mut warehouse = vec![0u64; ItemId::COUNT];
        let mut quotas = vec![ResourceQuota::default(); ItemId::COUNT];

        for lim in region_def.resource_limits {
            let idx = lim.item.index();
            quotas[idx] = ResourceQuota {
                is_limited: true,
                per_min: lim.per_min.round() as u64,
                sixth_remainder: 0,
                available: 0,
            };
        }

        // 启动底料：给农作植物与可开采原矿预置少量启动库存，防止正增益种植环与多基地初始冷启动死锁
        if options.seed_initial_stock {
            for &item in &[
                ItemId::OriginiumOre,
                ItemId::CupriumOre,
                ItemId::FerriumOre,
                ItemId::Sandleaf,
                ItemId::Jincao,
                ItemId::Yazhen,
                ItemId::Xiranite,
                ItemId::Cuprium,
            ] {
                let idx = item.index();
                if CATALOG.item(item).matter == ItemMatter::Solid {
                    // 仅对本地区未禁采或合法存在的物品注入启动库存
                    let banned = quotas[idx].is_limited && quotas[idx].per_min == 0;
                    if !banned {
                        warehouse[idx] = 2_000.min(warehouse_cap);
                    }
                }
            }
            // 给有限气体预充 10 秒配额
            for q in &mut quotas {
                if q.is_limited && q.per_min > 0 {
                    q.available = q.per_min / 6;
                }
            }
        }

        let nodes = vec![NodeState::default(); compiled.nodes.len()];
        let devices = compiled
            .devices
            .iter()
            .map(|d| {
                let mut st = DeviceState {
                    port_cooldowns: vec![0; d.ports.len()],
                    ..DeviceState::default()
                };
                if options.seed_initial_stock {
                    match d.behavior {
                        DeviceBehavior::Production {
                            seed_item: Some(seed),
                            ..
                        } => {
                            st.inputs
                                .try_add(seed, MACHINE_SLOT_CAP, MACHINE_SLOT_CAP, 6);
                        }
                        DeviceBehavior::ProtocolStash {
                            seed_item: Some(seed),
                            ..
                        } => {
                            // 植物初始化启动箱默认预装 200 件启动原植物（4 组）
                            st.inputs.try_add(seed, 200, STASH_ITEM_CAP, 6);
                        }
                        _ => {}
                    }
                }
                st
            })
            .collect();
        let formation_accum = vec![0u64; compiled.formations.len()];

        Self {
            compiled,
            region_def,
            options,
            tick: 0,
            warmup_ticks,
            warehouse_cap,
            warehouse_at_warmup: warehouse.clone(),
            warehouse,
            quotas,
            nodes,
            devices,
            formation_accum,
            metrics: WindowMetrics::new(),
        }
    }

    /// 当前 tick 是否处于稳态统计窗口内。
    #[inline]
    pub fn in_measure_window(&self) -> bool {
        self.tick >= self.warmup_ticks
    }

    /// 计算全地区当前总发电功率（协议核心自带 200W + 所有正在燃烧的热能池）。
    pub fn current_power_generation(&self) -> u32 {
        let mut total_gen = 200u32; // 地区协议核心基础供电
        for (idx, dev) in self.compiled.devices.iter().enumerate() {
            if dev.kind == BuildingId::ThermalBank && !self.devices[idx].channels.is_empty() {
                let recipe = self.devices[idx].channels[0].recipe;
                total_gen += thermal_bank_power_for_recipe(recipe);
            }
        }
        total_gen
    }

    /// 计算全地区实建设备额定总耗电。
    pub fn total_power_demand(&self) -> u32 {
        self.compiled.bases.iter().map(|b| b.power_demand).sum()
    }

    /// 判断设备是否为反应池/扩容反应池等共享缓冲型设备。
    pub fn is_crucible(&self, dev_idx: usize) -> bool {
        matches!(
            self.compiled.devices[dev_idx].behavior,
            DeviceBehavior::Crucible { .. }
        )
    }
}

/// 不同燃料在热能池中的额定发电功率（W）。
pub const fn thermal_bank_power_for_recipe(recipe: RecipeId) -> u32 {
    match recipe {
        RecipeId::BurnOriginiumOre => 50,
        RecipeId::BurnLcValleyBattery => 220,
        RecipeId::BurnScValleyBattery => 420,
        RecipeId::BurnHcValleyBattery => 1100,
        RecipeId::BurnLcWulingBattery => 1600,
        RecipeId::BurnScWulingBattery => 3200,
        RecipeId::BurnHcWulingBattery => 6400,
        _ => 1100,
    }
}
