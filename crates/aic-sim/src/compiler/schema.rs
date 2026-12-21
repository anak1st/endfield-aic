//! 编译后的扁平整数索引拓扑结构定义。
//!
//! 编译阶段将声明式基地实体坐标转换为紧凑整数索引图，使热路径仿真无需查哈希表或做坐标运算。

use std::collections::BTreeMap;

use aic_data::{
    BuildingId, FormationPolarity, ItemId, ItemMatter, PortFlow, PortKind, RebuildingSupplyQuota,
    RecipeId, RegionId,
};
use serde::{Deserialize, Serialize};

use crate::world::{SlotLimit, TICKS_PER_SEC};

/// 物流通道类型（决定单格移动周期与所属网格层）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelKind {
    /// 传送带通道：单格移动周期 4 tick（2.0s，即 30/min）。
    Belt,
    /// 管道通道：单格移动周期 1 tick（0.5s，即 120/min）。
    Pipe,
}

impl ChannelKind {
    /// 返回 2Hz 仿真步长下的单格移动周期（tick 数）。
    pub fn period_ticks(self) -> u8 {
        let ticks_per_minute = 60.0 * TICKS_PER_SEC as f64;
        let capacity = match self {
            Self::Belt => aic_data::BELT_CAPACITY_PER_MIN,
            Self::Pipe => aic_data::PIPE_CAPACITY_PER_MIN,
        };
        let period = ticks_per_minute / capacity;
        debug_assert!(
            (period - period.round()).abs() < 1e-9,
            "物流通道满载能力必须整除每分钟拍数"
        );
        period.round().max(1.0) as u8
    }

    /// 由建筑物理端口通道类型转换为物流通道类型。
    pub const fn from_port_kind(kind: PortKind) -> Self {
        match kind {
            PortKind::Belt => Self::Belt,
            PortKind::Pipe => Self::Pipe,
        }
    }
}

/// 拓扑有向边端点：物流节点或设备物理端口。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Endpoint {
    /// 物流节点索引。
    Node(usize),
    /// 设备物理端口。
    DevicePort {
        /// 设备索引。
        device: usize,
        /// 设备内部端口索引。
        port: usize,
    },
}

/// 物流节点类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogisticsNodeKind {
    /// 连续传送带段（内部包含多格格槽，在拓扑分层中整体计为 1 个元件）。
    BeltSegment,
    /// 连续管道段（内部包含多格格槽，在拓扑分层中整体计为 1 个元件）。
    PipeSegment,
    /// 1 进 3 出分流器。
    Splitter,
    /// 3 进 1 出汇流器（主动向下游空位拉取上游物料）。
    Converger,
    /// 十字桥接器的南北独立通道。
    ConnectorNs,
    /// 十字桥接器的东西独立通道。
    ConnectorEw,
    /// 1 进 1 出准入口（支持物品过滤、速率限流、定量通行与边界供料）。
    Admission,
}

impl LogisticsNodeKind {
    /// 判断是否为连续折线段节点（同拓扑层排序时，1×1 功能件优先于连续路径段）。
    pub const fn is_segment(self) -> bool {
        matches!(self, Self::BeltSegment | Self::PipeSegment)
    }

    /// 判断是否为汇流器节点（采用主动 Pull 模式）。
    pub const fn is_converger(self) -> bool {
        matches!(self, Self::Converger)
    }
}

/// 编译后的物流节点（1 格功能件或 N 格连续路径段）。
#[derive(Debug, Clone)]
pub struct CompiledNode {
    /// 所属基地索引。
    pub base_idx: usize,
    /// 所属物流通道类型（传送带或管道）。
    pub channel: ChannelKind,
    /// 物流节点功能类别。
    pub kind: LogisticsNodeKind,
    /// 该节点所属的 1×1 物流功能件建筑原型；连续路径段为 `None`。
    ///
    /// 桥接器的一个建筑实例会对应南北、东西两个节点，两者共享同一建筑原型。
    pub building_kind: Option<BuildingId>,
    /// 节点起点网格坐标（1×1 功能件与终点相同，路径段为首格坐标）。
    pub start_pos: [u16; 2],
    /// 节点终点网格坐标（1×1 功能件与起点相同，路径段为尾格坐标）。
    pub end_pos: [u16; 2],
    /// 起始格槽下标。
    pub cell_offset: usize,
    /// 占用的连续格槽数（功能件为 1，路径段为展开格数）。
    pub cell_len: usize,
    /// 展开后的逐格网格坐标（与 `cell_offset..cell_offset + cell_len` 一一对应）。
    pub cell_positions: Vec<[u16; 2]>,
    /// 放置序号，用于同拓扑层内的确定性排序。
    pub placement_order: usize,
    /// 可选物品过滤。
    pub item_filter: Option<ItemId>,
    /// 可选限流速率（个/分钟）。
    pub rate_limit_per_min: Option<u32>,
    /// 可选定量通行上限（累计放行满该数量后停止放行）。
    pub total_limit: Option<u32>,
    /// 可选外部边界供料物品。
    pub external_source: Option<ItemId>,
    /// 上游连入端点列表。
    pub inputs: Vec<Endpoint>,
    /// 下游连出端点列表。
    pub outputs: Vec<Endpoint>,
}

/// 设备物理端口的编译描述。
#[derive(Debug, Clone)]
pub struct CompiledPort {
    /// 端口物流通道类型（传送带或管道）。
    pub kind: PortKind,
    /// 端口流向（工艺输入、激活输入或产物输出）。
    pub flow: PortFlow,
    /// 可选输出物品过滤。
    pub item_filter: Option<ItemId>,
    /// 连接的对端端点（未连接时为 `None`）。
    pub link: Option<Endpoint>,
}

/// 编译后的设备功能行为（完全由建筑原型数据驱动）。
#[derive(Debug, Clone)]
pub enum DeviceBehavior {
    /// 常规单通道生产设备（独立输入/输出缓存，按候选配方白名单收料）。
    Machine {
        /// 该设备在此模式下可自动执行的候选配方列表（环境依赖优先、多原料优先）。
        candidate_recipes: Vec<RecipeId>,
        /// 允许送入常规输入口的物品白名单（按 `ItemId::index()` 索引）。
        accepted_inputs: [bool; ItemId::COUNT],
        /// 可选激活口续期规格：`(激活物品, 单次续期持续 tick 数)`。
        activation: Option<(ItemId, u32)>,
        /// 空间上覆盖该设备的环境发射器设备索引列表。
        covering_emitters: Vec<usize>,
        /// 单槽最大堆叠数量（固态/液态/气态均为 50）。
        slot_cap: u32,
        /// 当前模式下输入缓存的槽位约束。
        input_slots: SlotLimit,
        /// 当前模式下输出缓存的槽位约束。
        output_slots: SlotLimit,
    },
    /// 共享缓存反应设备（按缓存内的原料自动执行不同配方；输出阻塞达到阈值时可触发自动清槽）。
    Reactor {
        /// 可按共享缓存状态自动启动的候选配方列表。
        candidate_recipes: Vec<RecipeId>,
        /// 允许送入管道输入口的流体/气体白名单（按 `ItemId::index()` 索引）。
        accepted_pipe_inputs: [bool; ItemId::COUNT],
        /// 单槽最大堆叠数量。
        slot_cap: u32,
        /// 共享缓冲槽数。
        shared_slots: usize,
        /// 输出阻塞通道数达到该阈值时清空共享缓冲槽；`None` 表示不清槽。
        auto_clear_blocked_channels: Option<usize>,
    },
    /// 气体环境发射器（消耗维持气体激活，向周边提供气体环境）。
    EnvironmentEmitter {
        /// 该设备可执行的气体环境维持配方列表。
        maintenance_recipes: Vec<RecipeId>,
        /// 允许送入激活口的气体白名单（按 `ItemId::index()` 索引）。
        accepted_gases: [bool; ItemId::COUNT],
    },
    /// 明晦炉等阵列来源设备（消耗维持气体激活，使已配置的 5×5 阵列进入运行态）。
    FormationEmitter {
        /// 该设备可执行的阵列维持配方列表。
        maintenance_recipes: Vec<RecipeId>,
        /// 允许送入激活口的气体白名单（按 `ItemId::index()` 索引）。
        accepted_gases: [bool; ItemId::COUNT],
    },
    /// 燃料热能发电站（接收可燃燃料并按对应发电配方动态发电）。
    ThermalGenerator {
        /// 可执行的燃烧发电配方列表。
        candidate_recipes: Vec<RecipeId>,
        /// 允许送入输入口的燃料白名单（按 `ItemId::index()` 索引）。
        accepted_fuels: [bool; ItemId::COUNT],
        /// 燃料输入单槽堆叠上限。
        slot_cap: u32,
    },
    /// 协议核心（14 路传送带输入直存入总仓，6 路传送带输出按端口配置物品从总仓出货）。
    ProtocolCore,
    /// 仓库取货口（配置物品时从地区共享总仓持续拉取该固态物品；未配置时为空闲不出货）。
    WarehouseUnloader {
        /// 可选的出货物品标识；`None` 表示空置不出货。
        item: Option<ItemId>,
    },
    /// 仓库存货口（将输入的固态物品直接写入地区共享总仓）。
    WarehouseLoader,
    /// 协议储存箱与储液/储气罐（本地多槽缓存；无线模式下按周期上传滞留积压件，按物态过滤入库）。
    ProtocolStash {
        /// 允许存放的物品物态（储存箱为固态，储液罐为液态，储气罐为气态）。
        accepted_matter: ItemMatter,
        /// 是否允许按周期无线上传至总仓（需通电、未手动关闭且未启用仓储模式）。
        can_upload: bool,
        /// 本地独立缓存槽数量。
        slot_count: usize,
        /// 单槽堆叠上限。
        slot_cap: u32,
        /// 无线上传结算周期（tick 数）。
        upload_interval_ticks: u64,
    },
    /// 重建供应端口：只接收三种重建任务物品，入料进入全区共享的重建缓存并按固定周期结算。
    RebuildingSupplyPort {
        /// 每种任务物品各自的缓存上限。
        item_capacity: u32,
        /// 任务物品消耗结算周期（tick 数）。
        cycle_ticks: u64,
        /// 每个周期对三种任务物品的消耗配额。
        quotas: &'static [RebuildingSupplyQuota],
    },
    /// 暗管入口（配对时向对应出口直传；未配对且标记外排时销毁排放）。
    ConduitInlet {
        /// 是否作为外部排污/泄洪终点。
        sink: bool,
        /// 入口端点独立内部缓存上限（单槽单品种）。
        capacity: u32,
    },
    /// 暗管出口（配对时从入口收料；未配对且声明外部气/液源时从基地外注料）。
    ConduitOutlet {
        /// 可选外部边界供料物品。
        source: Option<ItemId>,
        /// 出口端点独立内部缓存上限（单槽单品种）。
        capacity: u32,
    },
    /// 纯结构、供电或无搬运逻辑的静态设施。
    Passive,
}

/// 编译后的运行态设备静态元数据。
#[derive(Debug, Clone)]
pub struct CompiledDevice {
    /// 所属基地索引。
    pub base_idx: usize,
    /// 建筑类型标识。
    pub kind: BuildingId,
    /// 在所属基地内的左上角坐标 `[x, y]`。
    pub pos: [u16; 2],
    /// 顺时针旋转角度（`0` / `90` / `180` / `270`）。
    pub rot: u16,
    /// 是否处于手动关闭状态。
    pub disabled: bool,
    /// 是否需要接入电网才能运行。
    pub requires_grid: bool,
    /// 是否处于本基地供电覆盖范围内。
    pub in_power_range: bool,
    /// 基地建筑实例中显式声明的预装启动物料列表。
    pub initial_items: Vec<(ItemId, u32)>,
    /// 该实例启用的物理端口列表。
    pub ports: Vec<CompiledPort>,
    /// 设备行为原型与编译期参数。
    pub behavior: DeviceBehavior,
}

/// 基地内部暗管直连配对关系。
#[derive(Debug, Clone, Copy)]
pub struct CompiledConduitLink {
    /// 暗管入口设备索引。
    pub inlet_device: usize,
    /// 暗管出口设备索引。
    pub outlet_device: usize,
    /// 单 tick（0.5s）最大传送件数（取入口与出口物理端口数的较小值）。
    pub max_per_tick: u32,
}

/// 单个阵列投影区的编译数据。
#[derive(Debug, Clone)]
pub struct CompiledFormationZone {
    /// 所属基地索引。
    pub base_idx: usize,
    /// 投影区在基地世界坐标中的矩形 `[x, y, width, height]`。
    pub rect: [u16; 4],
    /// 投射到此区域的 `(发射设备索引, 明/晦极性)` 贡献者列表。
    pub contributors: Vec<(usize, FormationPolarity)>,
    /// 落入该投影区内的地面传送带格槽下标列表。
    pub belt_cells: Vec<usize>,
}

/// 单拍物流搬运调度原语（由编译器按逆拓扑推拉分层顺序预排）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferAction {
    /// 推进单个物流节点（路径段先推尾格再整体内移；单格功能件推向非汇流下游）。
    NodeStep(usize),
    /// 汇流器主动按轮询游标从上游拉取 1 件物品进入空闲格槽。
    ConvergerPull(usize),
    /// 状态设备向其连接的非汇流输出口推送物品。
    DevicePush(usize),
}

/// 单座基地的编译摘要。
#[derive(Debug, Clone)]
pub struct CompiledBaseInfo {
    /// 基地所在区域标识。
    pub zone: String,
    /// 区域中文名。
    pub zone_name: String,
    /// 基地中文名。
    pub base_name: String,
    /// 基地网格宽度。
    pub width: u16,
    /// 基地网格高度。
    pub height: u16,
    /// 本基地额定总耗电（W）。
    pub power_demand: u32,
    /// 本基地实建建筑数量统计（BOM）。
    pub building_counts: BTreeMap<BuildingId, u32>,
}

/// 编译后的全地区多基地仿真拓扑。
#[derive(Debug, Clone)]
pub struct CompiledRegion {
    /// 所属地区标识。
    pub region: RegionId,
    /// 参与联合仿真的各基地摘要。
    pub bases: Vec<CompiledBaseInfo>,
    /// 全局物流格槽总数（所有物流节点 `cell_len` 之和）。
    pub total_cells: usize,
    /// 全地区编译后的物流节点列表。
    pub nodes: Vec<CompiledNode>,
    /// 全地区编译后的状态设备列表。
    pub devices: Vec<CompiledDevice>,
    /// 全地区暗管内部直连配对列表。
    pub conduit_links: Vec<CompiledConduitLink>,
    /// 全地区阵列投影区列表。
    pub formations: Vec<CompiledFormationZone>,
    /// 由各基地实景合并出的冷启动共享总仓初始库存。
    pub initial_warehouse: BTreeMap<ItemId, u64>,
    /// 逆拓扑推拉分层主调度表。
    pub transfer_schedule: Vec<TransferAction>,
    /// 纯物流闭环上的回边补偿调度表。
    pub cycle_followup_actions: Vec<TransferAction>,
    /// 仓库取货口设备索引列表。
    pub unloader_devices: Vec<usize>,
    /// 热能发电站设备索引列表。
    pub thermal_generators: Vec<usize>,
    /// 是否存在至少一台未关闭且接有燃料输入路径的热能发电站。
    pub has_connected_thermal_generator: bool,
}
