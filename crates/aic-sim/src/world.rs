//! 离散仿真运行态世界与共享资源池。
//!
//! 全量运行态采用紧凑扁平数组（按格槽索引、节点索引、设备索引与 `ItemId::index()` 直接寻址），
//! 所有冷启动仓库库存与设备预装物料均来自基地实景配置或运行参数，引擎内部零硬编码底料。

use std::collections::BTreeMap;
use std::sync::Arc;

use aic_data::{
    BuildingId, CATALOG, EnvironmentKind, ItemId, ItemMatter, PortKind, REBUILDING_SUPPLY_QUOTAS,
    RecipeId,
};
use serde::{Deserialize, Serialize};

use crate::compiler::{CompiledRegion, DeviceBehavior};
pub use crate::primitives::{
    ACTIVATION_BUFFER_CAP, ACTIVATION_MAX_ENERGY, ACTIVATION_MAX_STEPS, ACTIVATION_SLACK,
    ACTIVATION_UNIT_ENERGY, DEFAULT_STOCHASTIC_SEED, ItemBuffer, MAX_COLD_START_BLACKOUT_TICKS,
    PERIOD_10S_TICKS, REACTOR_MAX_RECENT_RECIPES, RECENT_RECIPE_TTL_TICKS, RecentRecipe, SlotLimit,
    TICKS_PER_MIN, TICKS_PER_SEC, activation_drain_per_tick,
};

/// 电力仿真模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PowerMode {
    /// 真实电网模式：实时核算发电与耗电，欠电即全区断电停机（无按比例降速）；
    /// 若全区无可用热能发电供料链路或连续断电超时，则提前中止仿真并汇报断电诊断。
    #[default]
    Strict,
    /// 无限电力模式：忽略电网发电缺口（仅统计额定耗电与实际发电），用于局部产线调试。
    Infinite,
}

/// 共享总仓在满仓临界点上的进出顺序策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FullWarehousePolicy {
    /// 先执行出仓再执行入仓。
    #[default]
    OutBeforeIn,
    /// 单拍内按调度表额外重扫一轮，吸收同拍出仓腾出的空位。
    MultiPassConverge,
    /// 严格单轮按调度表顺序扫描。
    SinglePassStrict,
}

/// 仿真运行参数配置。
#[derive(Debug, Clone)]
pub struct SimOptions {
    /// 总仿真时长（秒），默认 86400 秒（24 小时）。
    pub duration_secs: u64,
    /// 预热时长（秒），稳态速率仅统计 `[warmup_secs, duration_secs)` 窗口，默认 3600 秒（1 小时）。
    pub warmup_secs: u64,
    /// 电力仿真模式（默认 `PowerMode::Strict`）。
    pub power_mode: PowerMode,
    /// 满仓边界策略开关。
    pub warehouse_policy: FullWarehousePolicy,
    /// 地区共享仓库单物品上限（默认取 `RegionDef::warehouse_cap_per_item`）。
    pub warehouse_cap_override: Option<u64>,
    /// 额外覆盖/注入的地区总仓冷启动初始库存（合并于基地声明的 `initial_warehouse` 之上）。
    pub initial_warehouse_override: BTreeMap<ItemId, u64>,
    /// 随机产出种子；默认固定为 [`DEFAULT_STOCHASTIC_SEED`]，按真实概率掷骰。
    pub stochastic_seed: u64,
    /// 严格电网下无可用热能发电或连续断电超时时是否中止仿真（批处理默认 `true`，实时游戏会话为 `false`）。
    pub stop_on_blackout: bool,
}

impl Default for SimOptions {
    fn default() -> Self {
        Self {
            duration_secs: 24 * 3600,
            warmup_secs: 3600,
            power_mode: PowerMode::Strict,
            warehouse_policy: FullWarehousePolicy::OutBeforeIn,
            warehouse_cap_override: None,
            initial_warehouse_override: BTreeMap::new(),
            stochastic_seed: DEFAULT_STOCHASTIC_SEED,
            stop_on_blackout: true,
        }
    }
}

/// 单个 1×1 物流格槽运行态（路径段由连续多个 `CellSlot` 组成，1×1 功能件占 1 格）。
#[derive(Debug, Clone, Copy, Default)]
pub struct CellSlot {
    /// 当前槽内物品。
    pub item: Option<ItemId>,
    /// 距可移出的剩余冷却 tick（进入时设为通道周期：传送带 4、管道 1）。
    pub cooldown: u8,
}

/// 物流节点级控制态（轮询游标与准入口限流/定量计数器）。
#[derive(Debug, Clone, Default)]
pub struct NodeState {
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

/// 单个生产或发电通道的运行态。
#[derive(Debug, Clone, Copy)]
pub struct ActiveChannel {
    /// 当前正在执行或等待输出清空的配方标识。
    pub recipe: RecipeId,
    /// 剩余加工 tick 数；为 0 表示加工完成但输出槽满（阻塞等待）。
    pub remaining_ticks: u32,
    /// 若该周期按真实概率抽中了随机产出分支，则锁定对应分支下标（输出阻塞期间不重抽）。
    pub outcome_index: Option<u8>,
}

/// 单个状态设备的纯物理运行态（不含窗口期统计计数，支持直接序列化进存档）。
#[derive(Debug, Clone, Default)]
pub struct DeviceState {
    /// 输入缓存（对于反应池/协议储存箱/暗管，亦为主共享缓存）。
    pub inputs: ItemBuffer,
    /// 输出缓存（常规单通道生产机独立于输入缓存）。
    pub outputs: ItemBuffer,
    /// 激活口专用缓存（单槽上限 `ACTIVATION_BUFFER_CAP`）。
    pub activation: ItemBuffer,
    /// 激活口当前剩余能量（单槽漏桶，非零即处于激活态，上限 `ACTIVATION_MAX_ENERGY`）。
    pub activation_energy: u32,
    /// 气体环境发射器当前生效的环境类别（由维持配方数据驱动）。
    pub active_environment: Option<EnvironmentKind>,
    /// 激活槽位累计实际消耗件数（非存档运行计数，供会话按窗口统计速度）。
    pub activation_consumed_total: u64,
    /// 正在运行或输出阻塞中的配方通道。
    pub channels: Vec<ActiveChannel>,
    /// 近期运行过的配方记录（单通道至多 1 条，反应池至多 `REACTOR_MAX_RECENT_RECIPES` 条；空闲满 10 分钟淘汰）。
    pub recent_recipes: Vec<RecentRecipe>,
    /// 多非汇流输出口轮询游标（保证多路输出共享优先级时公平交替）。
    pub out_cursor: usize,
    /// 端口级传送带/管道冷却计时器（确保每个物理口严格遵循通道速率上限）。
    pub port_cooldowns: Vec<u8>,
}

impl DeviceState {
    /// 判断设备激活口当前是否处于生效状态（能量非零）。
    pub fn is_activated(&self) -> bool {
        self.activation_energy > 0
    }

    /// 返回最近一次活跃的配方标识（若有）。
    pub fn last_recipe(&self) -> Option<RecipeId> {
        self.recent_recipes
            .iter()
            .max_by_key(|entry| entry.last_active_tick)
            .map(|entry| entry.recipe)
    }

    /// 记录单通道设备的当前/最近配方（切换配方时立即覆盖旧记录）。
    pub fn record_single_recent_recipe(&mut self, recipe: RecipeId, tick: u64) {
        self.recent_recipes.clear();
        self.recent_recipes.push(RecentRecipe {
            recipe,
            last_active_tick: tick,
        });
    }

    /// 记录多通道反应池的当前/最近配方（按配方去重，超出上限时按最久未活跃淘汰非活跃项）。
    pub fn record_reactor_recent_recipe(&mut self, recipe: RecipeId, tick: u64) {
        if let Some(entry) = self
            .recent_recipes
            .iter_mut()
            .find(|entry| entry.recipe == recipe)
        {
            entry.last_active_tick = tick;
        } else {
            self.recent_recipes.push(RecentRecipe {
                recipe,
                last_active_tick: tick,
            });
            self.recent_recipes.sort_by_key(|entry| entry.recipe);
        }
        while self.recent_recipes.len() > REACTOR_MAX_RECENT_RECIPES {
            let victim_idx = self
                .recent_recipes
                .iter()
                .enumerate()
                .filter(|(_, entry)| !self.channels.iter().any(|ch| ch.recipe == entry.recipe))
                .min_by_key(|(_, entry)| entry.last_active_tick)
                .map(|(idx, _)| idx);
            let Some(idx) = victim_idx else {
                break;
            };
            self.recent_recipes.remove(idx);
        }
    }

    /// 淘汰已空闲满 10 分钟的过期近期配方（正在活跃运行中的通道永不淘汰）。
    pub fn prune_expired_recent_recipes(&mut self, tick: u64, emitter_active: bool) {
        if emitter_active {
            for entry in &mut self.recent_recipes {
                entry.last_active_tick = tick;
            }
            return;
        }
        for ch in &self.channels {
            if let Some(entry) = self
                .recent_recipes
                .iter_mut()
                .find(|entry| entry.recipe == ch.recipe)
            {
                entry.last_active_tick = tick;
            }
        }
        self.recent_recipes.retain(|entry| {
            self.channels.iter().any(|ch| ch.recipe == entry.recipe)
                || tick.saturating_sub(entry.last_active_tick) < RECENT_RECIPE_TTL_TICKS
        });
    }
}

/// 本拍从连续路径段尾格移出至下游非路径端点的物品事件（仅保留最近一拍，不写入存档）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepartedCellItem {
    /// 所属基地索引。
    pub base_idx: usize,
    /// 物流通道类型（传送带或管道）。
    pub channel: PortKind,
    /// 路径尾格 X 坐标。
    pub x: u16,
    /// 路径尾格 Y 坐标。
    pub y: u16,
    /// 离队物品标识。
    pub item: ItemId,
}

/// 单个设备在观测窗口内的统计计数（仅用于生成稳态报告，不影响物理演化也不写入存档）。
#[derive(Debug, Clone, Copy, Default)]
pub struct DeviceMetrics {
    /// 统计窗口内的工作 tick 计数。
    pub working_ticks: u64,
    /// 统计窗口内的输出阻塞 tick 计数。
    pub blocked_ticks: u64,
    /// 统计窗口内完成的制作周期数。
    pub completed_cycles: u64,
    /// 统计窗口内因阻塞自动清槽清理的总件数。
    pub overflow_cleared: u64,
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
    /// 各物品离开可用流的总件数：配方原料、激活、燃烧、废料处理、清槽销毁、
    /// 重建交付与外排都计入；`mining/external/rebuilding/external_sunk` 是细分子项。
    pub consumed: Vec<u64>,
    /// 各物品存入共享总仓（存货口 + 协议储存箱）的总件数。
    pub warehouse_in: Vec<u64>,
    /// 各物品从共享总仓（取货口）取出的总件数。
    pub warehouse_out: Vec<u64>,
    /// 各物品由地区矿机注入总仓的总件数（`produced` 的细分子项）。
    pub mined_in: Vec<u64>,
    /// 各物品由基地外圈水泵/气泵/酸泵注入的总件数。
    pub external_in: Vec<u64>,
    /// 各物品经未配对暗管入口排出的总件数（同时计入 `consumed`）。
    pub external_sunk: Vec<u64>,
    /// 各物品交付至重建供应端口的总件数（同时计入 `consumed`）。
    pub rebuilding_delivered: Vec<u64>,
    /// 地区总仓满仓拒收计数。
    pub warehouse_full_rejects: Vec<u64>,
    /// 窗口内总发电量积分（W × tick）。
    pub total_power_gen_ticks: u64,
    /// 窗口内全区断电停机的 tick 数。
    pub blackout_ticks: u64,
    /// 各设备在观测窗口内的工作/阻塞/清槽计数（按设备索引排列）。
    pub devices: Vec<DeviceMetrics>,
}

impl WindowMetrics {
    /// 初始化全零稳态统计窗口。
    pub fn new(device_count: usize) -> Self {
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
            blackout_ticks: 0,
            devices: vec![DeviceMetrics::default(); device_count],
        }
    }

    /// 清零全部累计统计，进入正式稳态观测窗口。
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
        self.blackout_ticks = 0;
        self.devices.fill(DeviceMetrics::default());
    }
}

impl Default for WindowMetrics {
    fn default() -> Self {
        Self::new(0)
    }
}

/// 离散仿真运行态世界。
pub struct SimWorld {
    /// 预编译的全地区静态拓扑与调度表共享只读句柄。
    pub(crate) compiled: Arc<CompiledRegion>,
    /// 本次仿真的运行参数配置。
    pub(crate) options: SimOptions,
    /// 当前已推进的世界累计离散拍号（从 0 开始，每拍 0.5 秒；断点续跑时递增延续）。
    pub(crate) tick: u64,
    /// 当前是否开启稳态指标采样（仅控制观测统计，不影响物理世界演化）。
    pub(crate) measuring: bool,
    /// 地区共享总仓单种物品的最大存储上限。
    pub(crate) warehouse_cap: u64,
    /// 协议核心提供的常驻基础供电功率（W）。
    pub(crate) base_power_supply_w: u32,
    /// 全区额定总耗电功率（W）。
    pub(crate) total_power_demand_w: u32,
    /// 当前拍是否处于全区断电停机状态。
    pub(crate) power_outage: bool,
    /// 连续断电累计 tick 数。
    pub(crate) consecutive_blackout_ticks: u64,
    /// 是否因不可恢复的断电提前终止仿真。
    pub(crate) terminated_by_blackout: bool,
    /// 随机产出伪随机数状态。
    pub(crate) rng_state: u64,
    /// 地区共享总仓库存（按 `ItemId::index()` 索引）。
    pub(crate) warehouse: Vec<u64>,
    /// 全区所有重建供应端口共享的独立任务物品缓存（不参与地区总仓的出入仓与容量上限）。
    pub(crate) rebuilding_supply: BTreeMap<ItemId, u64>,
    /// 各有限自然资源的 `1/6` 余数配额池（按 `ItemId::index()` 索引）。
    pub(crate) quotas: Vec<ResourceQuota>,
    /// 全局扁平物流格槽数组。
    pub(crate) cells: Vec<CellSlot>,
    /// 所有物流节点的控制态。
    pub(crate) nodes: Vec<NodeState>,
    /// 各物流节点从世界创建以来累计向下游放行的件数（不写入存档，供会话窗口计算速率）。
    pub(crate) node_passed_total: Vec<u64>,
    /// 最近一拍离开连续路径段尾格进入下游非路径端点的物品事件（每拍开始清空，不写入存档）。
    pub(crate) departed_items: Vec<DepartedCellItem>,
    /// 所有状态设备的物理运行态。
    pub(crate) devices: Vec<DeviceState>,
    /// 稳态统计窗口数据（与物理运行态解耦）。
    pub(crate) metrics: WindowMetrics,
    /// 开启观测窗口时的共享总仓库存快照。
    pub(crate) warehouse_at_measure_start: Vec<u64>,
    /// 从存档鲁棒恢复运行态期间收集的诊断告警（如溢出裁剪、非法物品清理等）。
    pub(crate) restore_warnings: Vec<String>,
}

/// 设备内部可手动存取的缓存池目标。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceBufferPool {
    /// 输入缓存（对于反应池、协议储存箱、储罐、暗管、重建供应端口亦为主共享缓存）。
    Input,
    /// 输出缓存（常规生产设备）。
    Output,
}

impl SimWorld {
    /// 根据编译拓扑与运行选项初始化仿真世界（冷启动库存完全来自基地实景配置与选项覆盖）。
    ///
    /// 初始化步骤：
    /// 1. 按地区静态规格初始化有限自然资源的 `1/6` 余数配额池；
    /// 2. 注入基地声明的 `initial_warehouse` 与运行参数覆盖的冷启动总仓库存；
    /// 3. 为全局物流格槽、节点状态与状态设备分配扁平数组，并装填各设备显式预装物料；
    /// 4. 读取协议核心常驻基础供电功率与全区额定总耗电。
    pub fn new(compiled: Arc<CompiledRegion>, options: SimOptions) -> Self {
        let region_def = CATALOG.region(compiled.region);
        let warehouse_cap = options
            .warehouse_cap_override
            .unwrap_or(region_def.warehouse_cap_per_item as u64);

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

        // 加载基地声明的冷启动仓库库存，再用运行参数覆盖
        for (&item, &count) in &compiled.initial_warehouse {
            warehouse[item.index()] = count.min(warehouse_cap);
        }
        for (&item, &count) in &options.initial_warehouse_override {
            warehouse[item.index()] = count.min(warehouse_cap);
        }

        let cells = vec![CellSlot::default(); compiled.total_cells];
        let node_count = compiled.nodes.len();
        let nodes = vec![NodeState::default(); node_count];
        let node_passed_total = vec![0u64; node_count];
        let devices: Vec<DeviceState> = compiled
            .devices
            .iter()
            .map(|d| {
                let mut st = DeviceState {
                    port_cooldowns: vec![0; d.ports.len()],
                    ..DeviceState::default()
                };
                for &(item, count) in &d.initial_items {
                    if count == 0 {
                        continue;
                    }
                    let _ = match &d.behavior {
                        DeviceBehavior::LocalStorage {
                            accepted_matter,
                            slot_count,
                            slot_cap,
                            ..
                        } if CATALOG.item(item).matter() == *accepted_matter => st
                            .inputs
                            .try_add_slotted(item, count, *slot_cap, *slot_count),
                        DeviceBehavior::Machine {
                            accepted_inputs,
                            slot_cap,
                            input_slots,
                            ..
                        } if accepted_inputs[item.index()] => {
                            st.inputs.try_add(item, count, *slot_cap, *input_slots)
                        }
                        DeviceBehavior::Reactor {
                            accepted_pipe_inputs,
                            slot_cap,
                            shared_slots,
                            ..
                        } if CATALOG.item(item).matter.is_solid()
                            || accepted_pipe_inputs[item.index()] =>
                        {
                            st.inputs.try_add(
                                item,
                                count,
                                *slot_cap,
                                SlotLimit::Shared(*shared_slots),
                            )
                        }
                        DeviceBehavior::ThermalGenerator {
                            accepted_fuels,
                            slot_cap,
                            ..
                        } if accepted_fuels[item.index()] => {
                            st.inputs
                                .try_add(item, count, *slot_cap, SlotLimit::single())
                        }
                        DeviceBehavior::EnvironmentEmitter { accepted_gases, .. }
                        | DeviceBehavior::FormationEmitter { accepted_gases, .. }
                            if accepted_gases[item.index()] =>
                        {
                            st.activation.try_add(
                                item,
                                count,
                                ACTIVATION_BUFFER_CAP,
                                SlotLimit::single(),
                            )
                        }
                        _ => false,
                    };
                }
                st
            })
            .collect();
        let base_power_supply_w = CATALOG
            .building(BuildingId::ProtocolCore)
            .base_power_output();
        let total_power_demand_w = compiled.bases.iter().map(|b| b.power_demand).sum();
        let device_count = devices.len();

        let rng_state = options.stochastic_seed;
        Self {
            compiled,
            options,
            tick: 0,
            measuring: true,
            warehouse_cap,
            base_power_supply_w,
            total_power_demand_w,
            power_outage: false,
            consecutive_blackout_ticks: 0,
            terminated_by_blackout: false,
            rng_state,
            warehouse_at_measure_start: warehouse.clone(),
            warehouse,
            rebuilding_supply: BTreeMap::new(),
            quotas,
            cells,
            nodes,
            node_passed_total,
            departed_items: Vec::new(),
            devices,
            metrics: WindowMetrics::new(device_count),
            restore_warnings: Vec::new(),
        }
    }

    /// 只读访问本次仿真的编译拓扑。
    pub fn compiled(&self) -> &CompiledRegion {
        &self.compiled
    }

    /// 单台设备从世界创建以来累计实际消耗的激活物料件数。
    pub fn device_activation_consumed_total(&self, dev_idx: usize) -> u64 {
        self.devices[dev_idx].activation_consumed_total
    }

    /// 单个物流节点从世界创建以来累计向下游放行的物品件数。
    pub fn node_passed_total(&self, node_idx: usize) -> u64 {
        self.node_passed_total[node_idx]
    }

    /// 读取单个物流节点的轮询游标与准入口限流控制态。
    pub fn node_state(&self, node_idx: usize) -> &NodeState {
        &self.nodes[node_idx]
    }

    /// 最近一拍从连续路径段尾格离队进入下游非路径端点的物品事件列表。
    pub fn departed_items(&self) -> &[DepartedCellItem] {
        &self.departed_items
    }

    /// 存档恢复过程中记录的清洗与裁剪诊断告警列表。
    pub fn restore_warnings(&self) -> &[String] {
        &self.restore_warnings
    }

    /// 当前世界累计离散拍号。
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// 当前拍是否处于全区断电停机状态。
    pub fn power_outage(&self) -> bool {
        self.power_outage
    }

    /// 是否因不可恢复的断电提前终止仿真。
    pub fn terminated_by_blackout(&self) -> bool {
        self.terminated_by_blackout
    }

    /// 是否正在采集稳态指标。
    pub fn measuring(&self) -> bool {
        self.measuring
    }

    /// 开启或关闭稳态指标采样；不改变任何物理运行态或已累计的观测计数。
    pub fn set_measuring(&mut self, enabled: bool) {
        self.measuring = enabled;
    }

    /// 只读访问稳态指标观测数据。
    pub fn metrics(&self) -> &WindowMetrics {
        &self.metrics
    }

    /// 共享总仓单种物品的容量上限。
    pub fn warehouse_cap(&self) -> u64 {
        self.warehouse_cap
    }

    /// 按 `ItemId::index()` 索引的共享总仓只读库存表。
    pub fn warehouse(&self) -> &[u64] {
        &self.warehouse
    }

    /// 全区重建供应端口共享的独立任务物品缓存。
    pub fn rebuilding_supply(&self) -> &BTreeMap<ItemId, u64> {
        &self.rebuilding_supply
    }

    /// 将共享总仓内指定物品数量设为 `count`，自动裁剪到容量上限。
    pub fn set_warehouse_count(&mut self, item: ItemId, count: u64) {
        self.warehouse[item.index()] = count.min(self.warehouse_cap);
    }

    /// 向共享总仓安全追加固态物品数量（超出地区上限部分自动丢弃，非固态直接忽略）。
    pub fn add_warehouse_clamped(&mut self, item: ItemId, count: u64) {
        if count == 0 || !CATALOG.item(item).matter.is_solid() {
            return;
        }
        let idx = item.index();
        self.warehouse[idx] = self.warehouse[idx]
            .saturating_add(count)
            .min(self.warehouse_cap);
    }

    /// 查找指定 `(zone, pos)` 对应的已编译状态设备索引。
    pub fn find_device_index(&self, zone: &str, pos: [u16; 2]) -> Option<usize> {
        self.compiled
            .devices
            .iter()
            .position(|dev| self.compiled.bases[dev.base_idx].zone == zone && dev.pos == pos)
    }

    /// 从地区共享总仓向指定设备的输入/共享缓存手动塞入固态物品，返回实际塞入件数。
    pub fn deposit_to_device(
        &mut self,
        zone: &str,
        pos: [u16; 2],
        item: ItemId,
        count: u32,
    ) -> Result<u32, String> {
        if count == 0 {
            return Err("塞入数量必须大于 0".to_string());
        }
        if !CATALOG.item(item).matter.is_solid() {
            return Err("仅支持从地区共享总仓向设备塞入固态物品".to_string());
        }
        let dev_idx = self
            .find_device_index(zone, pos)
            .ok_or_else(|| format!("坐标 ({},{}) 处未找到可存取缓存的设备", pos[0], pos[1]))?;
        let available = self.warehouse[item.index()];
        if available == 0 {
            return Err(format!("地区共享总仓中没有「{}」", CATALOG.item(item).name));
        }
        let requested = u64::from(count).min(available) as u32;
        let behavior = self.compiled.devices[dev_idx].behavior.clone();
        let added = match behavior {
            DeviceBehavior::Machine {
                accepted_inputs,
                slot_cap,
                input_slots,
                ..
            } => {
                if !accepted_inputs[item.index()] {
                    return Err(format!(
                        "该设备当前模式不接收「{}」",
                        CATALOG.item(item).name
                    ));
                }
                self.devices[dev_idx]
                    .inputs
                    .add_clamped(item, requested, slot_cap, input_slots)
            }
            DeviceBehavior::Reactor {
                slot_cap,
                shared_slots,
                ..
            } => self.devices[dev_idx].inputs.add_clamped(
                item,
                requested,
                slot_cap,
                SlotLimit::Shared(shared_slots),
            ),
            DeviceBehavior::ThermalGenerator {
                accepted_fuels,
                slot_cap,
                ..
            } => {
                if !accepted_fuels[item.index()] {
                    return Err(format!("热能池不接收燃料「{}」", CATALOG.item(item).name));
                }
                self.devices[dev_idx].inputs.add_clamped(
                    item,
                    requested,
                    slot_cap,
                    SlotLimit::single(),
                )
            }
            DeviceBehavior::LocalStorage {
                accepted_matter,
                slot_count,
                slot_cap,
                ..
            } => {
                if accepted_matter != ItemMatter::Solid {
                    return Err("该储罐仅存放流体或气体，不能从共享总仓塞入固态物品".to_string());
                }
                self.devices[dev_idx]
                    .inputs
                    .add_slotted_clamped(item, requested, slot_cap, slot_count)
            }
            DeviceBehavior::RebuildingSupplyPort { item_capacity, .. } => {
                if !REBUILDING_SUPPLY_QUOTAS.iter().any(|q| q.item == item) {
                    return Err(format!(
                        "重建供应端口仅接收重建任务物品，不接收「{}」",
                        CATALOG.item(item).name
                    ));
                }
                let entry = self.rebuilding_supply.entry(item).or_insert(0);
                let room = u64::from(item_capacity).saturating_sub(*entry);
                let moved = u64::from(requested).min(room);
                *entry += moved;
                moved as u32
            }
            _ => {
                return Err("该设备不支持手动塞入物料".to_string());
            }
        };
        if added == 0 {
            return Err("目标设备缓存槽已满".to_string());
        }
        self.warehouse[item.index()] -= u64::from(added);
        Ok(added)
    }

    /// 从指定设备缓存槽手动取回固态物品到地区共享总仓，返回实际取回件数。
    pub fn withdraw_from_device(
        &mut self,
        zone: &str,
        pos: [u16; 2],
        pool: DeviceBufferPool,
        item: ItemId,
        count: u32,
    ) -> Result<u32, String> {
        if count == 0 {
            return Err("取出数量必须大于 0".to_string());
        }
        if !CATALOG.item(item).matter.is_solid() {
            return Err("液态或气态物品不能存入共享总仓，请使用清空操作".to_string());
        }
        let dev_idx = self
            .find_device_index(zone, pos)
            .ok_or_else(|| format!("坐标 ({},{}) 处未找到可存取缓存的设备", pos[0], pos[1]))?;
        let warehouse_room = self
            .warehouse_cap
            .saturating_sub(self.warehouse[item.index()]);
        if warehouse_room == 0 {
            return Err(format!(
                "地区共享总仓中「{}」已达上限，无法继续取回",
                CATALOG.item(item).name
            ));
        }

        let moved = if matches!(
            self.compiled.devices[dev_idx].behavior,
            DeviceBehavior::RebuildingSupplyPort { .. }
        ) {
            if pool != DeviceBufferPool::Input {
                return Err("重建供应端口没有独立的输出缓存".to_string());
            }
            let current = self.rebuilding_supply.get(&item).copied().unwrap_or(0);
            if current == 0 {
                return Err(format!("重建供应缓存中没有「{}」", CATALOG.item(item).name));
            }
            let take = u64::from(count).min(current).min(warehouse_room);
            let next = current - take;
            if next == 0 {
                self.rebuilding_supply.remove(&item);
            } else {
                self.rebuilding_supply.insert(item, next);
            }
            take as u32
        } else {
            let buffer = match pool {
                DeviceBufferPool::Input => &mut self.devices[dev_idx].inputs,
                DeviceBufferPool::Output => &mut self.devices[dev_idx].outputs,
            };
            let current = buffer.count(item);
            if current == 0 {
                return Err(format!("目标缓存槽中没有「{}」", CATALOG.item(item).name));
            }
            let take = u64::from(count.min(current)).min(warehouse_room) as u32;
            buffer.remove(item, take);
            take
        };

        self.warehouse[item.index()] += u64::from(moved);
        Ok(moved)
    }

    /// 清空指定设备缓存槽中的单个物品（固态物品按上限退回地区共享总仓，液/气态直接清空）。
    pub fn clear_device_slot(
        &mut self,
        zone: &str,
        pos: [u16; 2],
        pool: DeviceBufferPool,
        item: ItemId,
    ) -> Result<u32, String> {
        let dev_idx = self
            .find_device_index(zone, pos)
            .ok_or_else(|| format!("坐标 ({},{}) 处未找到可存取缓存的设备", pos[0], pos[1]))?;
        let removed = if matches!(
            self.compiled.devices[dev_idx].behavior,
            DeviceBehavior::RebuildingSupplyPort { .. }
        ) {
            if pool != DeviceBufferPool::Input {
                return Err("重建供应端口没有独立的输出缓存".to_string());
            }
            let current = self.rebuilding_supply.remove(&item).unwrap_or(0);
            if current == 0 {
                return Err(format!("重建供应缓存中没有「{}」", CATALOG.item(item).name));
            }
            current.min(u64::from(u32::MAX)) as u32
        } else {
            let buffer = match pool {
                DeviceBufferPool::Input => &mut self.devices[dev_idx].inputs,
                DeviceBufferPool::Output => &mut self.devices[dev_idx].outputs,
            };
            let current = buffer.count(item);
            if current == 0 {
                return Err(format!("目标缓存槽中没有「{}」", CATALOG.item(item).name));
            }
            buffer.remove(item, current);
            current
        };

        if CATALOG.item(item).matter.is_solid() {
            self.add_warehouse_clamped(item, u64::from(removed));
        }
        Ok(removed)
    }

    /// 只读访问全局扁平物流格槽数组。
    pub fn cells(&self) -> &[CellSlot] {
        &self.cells
    }

    /// 只读访问全部状态设备的物理运行态。
    pub fn device_states(&self) -> &[DeviceState] {
        &self.devices
    }

    /// 向指定设备追加一条活跃加工通道（供场景测试与运行态注入使用）。
    pub fn push_active_channel(&mut self, device: usize, channel: ActiveChannel) {
        self.devices[device].channels.push(channel);
    }

    /// 重置并开启稳态指标观测窗口（仅影响最终报告统计，不改变任何物理运行态）。
    pub fn begin_measure_window(&mut self) {
        self.metrics.reset();
        self.warehouse_at_measure_start.clone_from(&self.warehouse);
        self.measuring = true;
    }

    /// 按 SplitMix64 推进伪随机状态并抽取 `[0, total_weight)` 区间整数。
    pub fn next_weighted_roll(&mut self, total_weight: u32) -> u32 {
        if total_weight == 0 {
            return 0;
        }
        self.rng_state = self.rng_state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng_state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        let r = z ^ (z >> 31);
        (r % u64::from(total_weight)) as u32
    }

    /// 计算全地区当前实时总发电功率（协议核心常驻基础供电 + 所有未停机热能池配方发电）。
    pub fn current_power_generation(&self) -> u32 {
        let mut total_gen = self.base_power_supply_w;
        for &idx in &self.compiled.thermal_generators {
            if self.compiled.devices[idx].disabled {
                continue;
            }
            if let Some(ch) = self.devices[idx].channels.first() {
                total_gen += CATALOG.recipe(ch.recipe).kind.power_output_w();
            }
        }
        total_gen
    }

    /// 返回全地区实建设备额定总耗电（W）。
    #[inline]
    pub fn total_power_demand(&self) -> u32 {
        self.total_power_demand_w
    }

    /// 推进一个 2Hz 离散拍（0.5 秒），返回是否继续运行。
    #[inline]
    pub fn step(&mut self) -> bool {
        crate::tick::tick_step(self)
    }

    /// 判断指定设备当前拍是否处于可工作状态（未手动关闭，且若需电网供电则未断电并在供电区内）。
    #[inline]
    pub fn device_can_operate(&self, dev_idx: usize) -> bool {
        let dev = &self.compiled.devices[dev_idx];
        if dev.disabled {
            return false;
        }
        if dev.requires_grid && (!dev.in_power_range || self.power_outage) {
            return false;
        }
        true
    }
}
