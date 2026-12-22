//! 实时游戏会话的跨边界消息、当前观看视角订阅与 2Hz 帧数据结构定义。

use std::collections::BTreeMap;

use aic_data::{
    BuildingId, Direction, EnvironmentKind, FormationKind, ItemId, PortKind, RecipeId, RegionId,
};
use aic_sim::compiler::LogisticsNodeKind;
use aic_sim::{BaseFactory, DeviceBufferPool, ValidationReport};
use serde::{Deserialize, Serialize};

use crate::editor::{BuildingConfigPatch, DeviceItemTransferOp};

/// 当前单人客户端的观看视角订阅（地区、基地及可选检视设备坐标）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewSubscription {
    /// 当前正在查看的地区。
    pub region: RegionId,
    /// 当前正在查看的基地 `zone`。
    pub zone: String,
    /// 可选：当前正在检视实时内部详情的设备左上角坐标（归属于当前 `region` 与 `zone`）。
    pub inspect: Option<[u16; 2]>,
}

/// 单个设备在当前拍的实时视觉运行状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceRunStatus {
    /// 正在加工、发电、传输或激活生效。
    Working,
    /// 通电启用但暂缺原料或未配置出货。
    Idle,
    /// 加工完成但输出槽满，阻塞等待下游消化。
    Blocked,
    /// 未处于供电覆盖区或全区断电。
    Unpowered,
    /// 玩家手动关闭停机。
    Disabled,
    /// 无运行态逻辑的结构或供电设施。
    Passive,
}

/// 单个非空物流格槽（传送带或管道）的 2Hz 帧条目。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellItemFrame {
    /// 物流通道类型（传送带或管道）。
    pub channel: PortKind,
    /// 格槽 X 坐标。
    pub x: u16,
    /// 格槽 Y 坐标。
    pub y: u16,
    /// 当前格内物品内部标识。
    pub item: ItemId,
    /// 距可移出本格的剩余冷却拍数。
    pub cooldown: u8,
}

/// 刚离开连续路径段尾格进入下游设备或功能件的物品事件（供前端播放离场尾段）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepartedItemFrame {
    /// 物流通道类型（传送带或管道）。
    pub channel: PortKind,
    /// 路径尾格 X 坐标。
    pub x: u16,
    /// 路径尾格 Y 坐标。
    pub y: u16,
    /// 离队物品内部标识。
    pub item: ItemId,
}

/// 当前查看基地内单台设备的简明状态摘要。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceStatusFrame {
    /// 设备左上角网格坐标 `[x, y]`。
    pub pos: [u16; 2],
    /// 建筑类型标识。
    pub kind: BuildingId,
    /// 当前拍运行状态。
    pub status: DeviceRunStatus,
}

/// 设备内部单个物品槽的实时数量。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotItemFrame {
    /// 物品内部标识。
    pub item: ItemId,
    /// 当前数量。
    pub count: u32,
}

/// 配方通道未推进或停滞时的精确根因（按唯一优先级判定）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelHaltReason {
    /// 设备被手动关闭停机。
    Disabled,
    /// 设备未处于供电范围或全区断电。
    Unpowered,
    /// 加工完成但输出缓冲已满，等待下游消化。
    OutputBlocked,
    /// 激活槽位未激活（缺激活供料）。
    MissingActivation,
    /// 所需外部环境未满足。
    MissingEnvironment,
    /// 缺少单周期所需原料。
    MissingInputs,
}

/// 设备内部单条加工或发电通道的实时进度。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelProgressFrame {
    /// 当前正在执行或最近缓存中的配方标识。
    pub recipe: RecipeId,
    /// 剩余加工拍数（为 `0` 表示加工完成等待输出或短空窗收尾）。
    pub remaining_ticks: u32,
    /// 该配方完整周期的拍数。
    pub total_ticks: u32,
    /// 当前停滞原因；`None` 表示正在正常推进。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub halt: Option<ChannelHaltReason>,
    /// 当 `halt == Some(MissingInputs)` 时列出具体数量不足的原料标识。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing_inputs: Vec<ItemId>,
}

/// 设备可受环境影响的类别与当前环境状态。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceEnvironmentFrame {
    /// 环境类别（稳定环境、酸性环境、湿润环境、息壤环境）。
    pub kind: EnvironmentKind,
    /// 当前是否处于该环境。
    pub active: bool,
}

/// 阵列的类型与有效阶数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormationStateFrame {
    /// 阵列类型（明阵 / 晦阵 / 衡阵）。
    pub kind: FormationKind,
    /// 有效阶数。
    pub layers: u8,
}

/// 当前基地的一片 5×5 阵列虚拟设备运行态。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormationFrame {
    /// 阵列区在基地坐标中的矩形 `[x, y, width, height]`。
    pub rect: [u16; 4],
    /// 全部已放置来源设备决定的理论状态。
    pub theoretical: FormationStateFrame,
    /// 当前未关闭且已激活的来源设备决定的实际状态；未运行为 `null`。
    pub actual: Option<FormationStateFrame>,
    /// 落入阵列区的地面传送带格数量。
    pub belt_cell_count: u16,
    /// 该阵列区当前或最近缓存过的转化通道列表。
    #[serde(default)]
    pub channels: Vec<ChannelProgressFrame>,
}

/// 单条 1×1 物流功能件通道的实时运行态。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogisticsChannelRuntimeDetail {
    /// 物流节点功能类别；桥接器分为南北与东西两条独立通道。
    pub kind: LogisticsNodeKind,
    /// 当前位于该单格槽位的物品；空格为 `None`。
    pub item: Option<ItemId>,
    /// 配有定量上限时，该节点累计已放行的件数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_passed: Option<u32>,
}

/// 被玩家点开检视的单台设备完整实时内部状态。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceRuntimeDetail {
    /// 所属地区标识。
    pub region: RegionId,
    /// 所属基地 `zone`。
    pub zone: String,
    /// 设备左上角坐标 `[x, y]`。
    pub pos: [u16; 2],
    /// 设备类型标识。
    pub kind: BuildingId,
    /// 按设备类型区分的内部运行态。
    #[serde(flatten)]
    pub state: DeviceRuntimeState,
}

/// 设备内部运行态：有状态设备使用缓存/配方通道，1×1 物流功能件使用单格通道。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "detail_kind", rename_all = "snake_case")]
pub enum DeviceRuntimeState {
    /// 有状态生产、发电、仓储或静态设备。
    Device {
        /// 当前运行状态。
        status: DeviceRunStatus,
        /// 激活槽位当前是否处于生效态。
        activated: bool,
        /// 输入缓存（对反应池/储存箱/暗管亦为主共享缓存）。
        inputs: Vec<SlotItemFrame>,
        /// 输出缓存（常规生产设备）。
        outputs: Vec<SlotItemFrame>,
        /// 正在运行或阻塞的配方通道列表。
        channels: Vec<ChannelProgressFrame>,
        /// 该设备可受其影响的环境状态（不含阵列）。
        environments: Vec<DeviceEnvironmentFrame>,
        /// 最近 10 秒实际激活消耗换算的每分钟速度（6/min 步进）；无激活槽位为 `null`。
        activation_speed_per_min: Option<u16>,
    },
    /// 1×1 物流功能件（分流、汇流、桥接或准入口）。
    Logistics {
        /// 所属物流通道类型。
        channel: PortKind,
        /// 该建筑包含的单格功能通道；普通功能件 1 条，桥接器 2 条。
        channels: Vec<LogisticsChannelRuntimeDetail>,
    },
}

/// 按当前观看视角投影的轻量化 2Hz 实时动态帧。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimFrame {
    /// 当前会话实例标识。
    pub session_id: String,
    /// 全游戏统一会话拍号（每拍 0.5 秒）。
    pub tick: u64,
    /// 统一会话累计运行总秒数。
    pub world_secs: u64,
    /// 静态布局版本号（每次布局变动递增）。
    pub layout_rev: u64,
    /// 当前是否暂停。
    pub paused: bool,
    /// 当前倍速（`1` / `2` / `4`）。
    pub speed: u8,
    /// 本帧供电、仓库与画面所属的订阅地区。
    pub region: RegionId,
    /// 本帧在途物品与设备状态所属的订阅基地 `zone`。
    pub zone: String,
    /// 当前订阅地区的实时总发电功率（W）。
    pub power_generation_w: u32,
    /// 当前订阅地区的额定总耗电功率（W）。
    pub power_demand_w: u32,
    /// 当前订阅地区是否处于断电状态。
    pub power_outage: bool,
    /// 当前订阅基地内全部非空物流格槽的在途物品列表。
    pub cell_items: Vec<CellItemFrame>,
    /// 当前订阅基地内本拍刚离开连续路径段尾格进入下游非路径端点的物品事件列表。
    #[serde(default)]
    pub departed_items: Vec<DepartedItemFrame>,
    /// 当前订阅基地内全部状态设备的运行状态摘要。
    pub device_statuses: Vec<DeviceStatusFrame>,
    /// 当前订阅基地的 5×5 阵列虚拟设备列表。
    pub formations: Vec<FormationFrame>,
    /// 当前订阅地区的共享总仓非零库存表（各地区完全独立）。
    pub warehouse: BTreeMap<ItemId, u64>,
    /// 当前订阅地区的单种物品总仓上限。
    pub warehouse_cap: u64,
    /// 若当前检视坐标对应可投影对象，则随帧附带其完整运行态。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inspected: Option<DeviceRuntimeDetail>,
}

/// 单个地区在会话静态布局骨架中的布局与校验视图。
#[derive(Debug, Clone, Serialize)]
pub struct SessionRegionLayout {
    /// 地区标识。
    pub region: RegionId,
    /// 地区中文名。
    pub region_name: &'static str,
    /// 该地区默认打开的基地 `zone`（沿用上次存档记录）。
    pub default_zone: String,
    /// 该地区内有序基地 `zone` 列表。
    pub ordered_zones: Vec<String>,
    /// 该地区各基地静态实体布局。
    pub bases: BTreeMap<String, BaseFactory>,
    /// 与 `ordered_zones` 一一对应的静态校验报告。
    pub validations: Vec<ValidationReport>,
}

/// 当前活跃整游会话的静态布局骨架（连接建立、读档或布局重编译后下发一次）。
#[derive(Debug, Clone, Serialize)]
pub struct SessionLayout {
    /// 当前会话实例标识。
    pub session_id: String,
    /// 关联的本地存档槽位标识。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save_id: Option<String>,
    /// 存档展示名称。
    pub save_name: String,
    /// 静态布局版本号。
    pub layout_rev: u64,
    /// 存档记录的默认打开地区。
    pub default_region: RegionId,
    /// 存档记录的默认打开基地 `zone`。
    pub default_zone: String,
    /// 当前是否暂停。
    pub paused: bool,
    /// 当前倍速（`1` / `2` / `4`）。
    pub speed: u8,
    /// 全游戏统一会话拍号。
    pub tick: u64,
    /// 统一会话累计运行总秒数。
    pub world_secs: u64,
    /// 全游戏全部地区的静态布局与校验信息（按地区独立隔离）。
    pub regions: BTreeMap<RegionId, SessionRegionLayout>,
    /// 当前存档里收藏的物品。
    pub favorite_items: Vec<ItemId>,
}

/// 单座基地静态布局增量更新消息（局内编辑生效后下发，不重置视角或相机）。
#[derive(Debug, Clone, Serialize)]
pub struct BaseLayoutUpdate {
    /// 当前会话实例标识。
    pub session_id: String,
    /// 最新静态布局版本号。
    pub layout_rev: u64,
    /// 发生变动的地区标识。
    pub region: RegionId,
    /// 发生变动的基地 `zone`。
    pub zone: String,
    /// 该基地最新静态实体布局。
    pub factory: BaseFactory,
    /// 该基地最新静态校验报告。
    pub validation: ValidationReport,
}

/// 服务端经 WebSocket 下行发送给客户端的有序消息。
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    /// 当前无活跃游戏会话（初始空闲态或本局已关闭）。
    Idle,
    /// 整局静态布局骨架（连上、读档时推送，紧随其后会推当前视角首帧）。
    Layout(Box<SessionLayout>),
    /// 局内实时编辑后下发的单基地增量布局与校验更新。
    LayoutUpdated(Box<BaseLayoutUpdate>),
    /// 按当前视角订阅投影的 2Hz 实时动态帧。
    Frame(Box<SimFrame>),
    /// 局内实时命令的执行回执（与客户端上行 `req_id` 一一对应）。
    Ack {
        /// 客户端上行携带的请求标识（若提供）。
        #[serde(skip_serializing_if = "Option::is_none")]
        req_id: Option<String>,
        /// 命令是否执行成功。
        ok: bool,
        /// 失败时的中文错误提示。
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
        /// 当前布局版本号。
        #[serde(skip_serializing_if = "Option::is_none")]
        layout_rev: Option<u64>,
    },
    /// 后台 10 分钟自动存档完成通知。
    AutoSaved {
        /// 所属存档标识。
        save_id: String,
        /// 新生成的自动存档快照标识。
        snapshot_id: String,
        /// 存档时刻的统一会话拍号。
        tick: u64,
    },
    /// 当前存档的收藏物品已更新。
    FavoriteItems {
        /// 按默认物品顺序排列的收藏物品。
        items: Vec<ItemId>,
    },
    /// 心跳响应。
    Pong,
}

/// 客户端经 WebSocket 上行发送的局内订阅与实时操作命令。
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    /// 切换当前观看视角（地区、基地及可选检视设备坐标）。
    Subscribe {
        /// 可选请求标识（提供时会收到对应 `ack`）。
        #[serde(default)]
        req_id: Option<String>,
        /// 目标地区。
        region: RegionId,
        /// 可选目标基地 `zone`（省略时沿用该地区默认基地）。
        #[serde(default)]
        zone: Option<String>,
        /// 可选：当前点开检视实时详情的设备坐标；`null` 或省略表示不检视任何设备。
        #[serde(default)]
        inspect: Option<[u16; 2]>,
    },
    /// 控制全局暂停/继续与播放倍速（`1` / `2` / `4`）。
    Playback {
        /// 可选请求标识。
        #[serde(default)]
        req_id: Option<String>,
        /// 可选：设置暂停或继续。
        #[serde(default)]
        paused: Option<bool>,
        /// 可选：设置播放倍速。
        #[serde(default)]
        speed: Option<u8>,
    },
    /// 手动同步步进全部地区指定拍数（常用于暂停态单步调试或快进）。
    Step {
        /// 可选请求标识。
        #[serde(default)]
        req_id: Option<String>,
        /// 步进拍数（默认 `1`，上限 `1200`）。
        #[serde(default = "default_step_ticks")]
        ticks: u32,
    },
    /// 手动向指定地区（默认当前查看地区）共享总仓放入或调节启动材料。
    AdjustWarehouse {
        /// 可选请求标识。
        #[serde(default)]
        req_id: Option<String>,
        /// 可选目标地区（省略时取当前订阅地区）。
        #[serde(default)]
        region: Option<RegionId>,
        /// 物品内部标识。
        item: ItemId,
        /// 直接设置为指定数量（与 `delta` 二选一，自动按地区上限裁剪）。
        #[serde(default)]
        set: Option<u64>,
        /// 相对当前库存增减的数量。
        #[serde(default)]
        delta: Option<i64>,
    },
    /// 收藏或取消收藏一个物品。
    SetFavoriteItem {
        /// 可选请求标识。
        #[serde(default)]
        req_id: Option<String>,
        /// 物品内部标识。
        item: ItemId,
        /// `true` 表示收藏，`false` 表示取消收藏。
        favorite: bool,
    },
    /// 摆放建筑或 1×1 物流功能件（同通道路径格上放 1×1 功能件时自动打断替换）。
    PlaceBuilding {
        #[serde(default)]
        req_id: Option<String>,
        region: RegionId,
        zone: String,
        kind: BuildingId,
        pos: [u16; 2],
        #[serde(default)]
        rot: u16,
    },
    /// 移动并/或原地旋转已有建筑（含协议核心/次级核心）。
    MoveBuilding {
        #[serde(default)]
        req_id: Option<String>,
        region: RegionId,
        zone: String,
        pos: [u16; 2],
        #[serde(default)]
        kind: Option<BuildingId>,
        new_pos: [u16; 2],
        new_rot: u16,
    },
    /// 删除指定坐标处的建筑（拒绝协议核心/次级核心）。
    DeleteBuilding {
        #[serde(default)]
        req_id: Option<String>,
        region: RegionId,
        zone: String,
        pos: [u16; 2],
        #[serde(default)]
        kind: Option<BuildingId>,
    },
    /// 修改建筑配置参数（启停、模式、选品、限速定量、外供排污、阵列极性等）。
    UpdateBuildingConfig {
        #[serde(default)]
        req_id: Option<String>,
        region: RegionId,
        zone: String,
        pos: [u16; 2],
        #[serde(default)]
        kind: Option<BuildingId>,
        patch: BuildingConfigPatch,
    },
    /// 在地区共享总仓与设备缓存槽之间手动塞料、取料或清空槽位。
    TransferDeviceItem {
        #[serde(default)]
        req_id: Option<String>,
        region: RegionId,
        zone: String,
        pos: [u16; 2],
        pool: DeviceBufferPool,
        #[serde(flatten)]
        op: DeviceItemTransferOp,
    },
    /// 铺设一段正交传送带或高架管道路径。
    PlacePath {
        #[serde(default)]
        req_id: Option<String>,
        region: RegionId,
        zone: String,
        channel: PortKind,
        dir_in: Direction,
        dir_out: Direction,
        pts: Vec<[u16; 2]>,
    },
    /// 删除包含指定格的路径单格（自动拆分左右残余段）。
    DeletePathCell {
        #[serde(default)]
        req_id: Option<String>,
        region: RegionId,
        zone: String,
        channel: PortKind,
        cell: [u16; 2],
    },
    /// 删除包含指定格的整条连续路径段（不跨节点）。
    DeletePathSegment {
        #[serde(default)]
        req_id: Option<String>,
        region: RegionId,
        zone: String,
        channel: PortKind,
        cell: [u16; 2],
    },
    /// 配对基地内一组暗管入口与出口。
    SetConduitLink {
        #[serde(default)]
        req_id: Option<String>,
        region: RegionId,
        zone: String,
        inlet_pos: [u16; 2],
        outlet_pos: [u16; 2],
    },
    /// 解除包含指定暗管端点的配对关系。
    RemoveConduitLink {
        #[serde(default)]
        req_id: Option<String>,
        region: RegionId,
        zone: String,
        pos: [u16; 2],
    },
    /// 心跳保活探测。
    Ping,
}

fn default_step_ticks() -> u32 {
    1
}
