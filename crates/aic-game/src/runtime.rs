//! 单人游戏运行时：一个任务独占全部会话与存档状态，所有操作都经命令队列串行执行。
//!
//! 活跃会话、当前视角、当前连接和自动存档计时都归同一个 [`GameActor`] 所有；
//! HTTP、WebSocket、2Hz 时钟与自动存档通过同一队列进入它。读档、保存、删除与推进
//! 因此只有一种顺序，失败也不会留下半更新的内存状态。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use aic_data::{CATALOG, ItemId, RegionId};
use aic_sim::{BaseFactory, RegionSave, SimOptions, SimWorld, TICKS_PER_SEC, ValidationReport};
use serde::Deserialize;
use thiserror::Error;
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use crate::history::{HistoryTracker, RegionHistory};
use crate::library::BlueprintCache;
use crate::production::{ProductionReport, build_production_report};
use crate::saves::{
    AUTO_SAVE_INTERVAL_SECS, GameSaveDetail, GameSaveSummary, LoadedSnapshot, SaveSlotMeta,
    SaveSnapshotKind, SaveStore, SaveStoreError, SnapshotDraft, SnapshotMeta,
};
use crate::session::projection::{FrameHeader, project_inspected_detail, project_sim_frame};
use crate::session::protocol::{
    ClientMessage, ServerMessage, SessionRegionSnapshot, SessionSnapshot, SimFrame,
    ViewSubscription,
};
use crate::session::telemetry::SessionTelemetry;

/// 实时会话允许的最大单次手动快进拍数（10 分钟 = 1200 拍）。
pub const MAX_MANUAL_STEP_TICKS: u32 = 1200;

/// 会话实例递增序号。
static SESSION_SEQ: AtomicU64 = AtomicU64::new(0);

/// 允许的播放倍速档位。
pub fn is_valid_speed(speed: u8) -> bool {
    matches!(speed, 1 | 2 | 4)
}

/// 根据倍速计算相邻两拍的推进间隔（1× 为 500ms，即 2Hz）。
fn tick_interval_for_speed(speed: u8) -> Duration {
    match speed {
        2 => Duration::from_millis(250),
        4 => Duration::from_millis(125),
        _ => Duration::from_millis(500),
    }
}

/// 新建存档时单个地区的初始化来源。
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SaveSeedMode {
    /// 空白地区（每座基地居中预置协议核心或次级核心，矿产默认按地区上限开启）。
    #[default]
    Blank,
    /// 从内置蓝图目录装配初始工厂与启动要求。
    Blueprint,
}

/// 创建新存档事务的输入参数。
#[derive(Debug, Clone)]
pub struct CreateSaveParams {
    /// 玩家可读存档展示名称。
    pub name: String,
    /// 初始打开的地区。
    pub active_region: RegionId,
    /// 所有地区的默认初始化来源。
    pub default_seed: SaveSeedMode,
    /// 可选：按地区覆写初始化来源。
    pub per_region_seed: BTreeMap<RegionId, SaveSeedMode>,
    /// 内置蓝图目录路径（仅在 `SaveSeedMode::Blueprint` 时读取）。
    pub builtin_blueprints_dir: std::path::PathBuf,
    /// 创建完成后是否立即加载进入活跃会话。
    pub load: bool,
    /// 立即加载时会话初始是否处于暂停态。
    pub paused: bool,
}

/// 创建新存档事务的输出结果。
#[derive(Debug, Clone)]
pub struct CreateSaveOutcome {
    /// 新建存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 首条初始存档元信息。
    pub snapshot: SnapshotMeta,
    /// 若指定立即加载，则附带已激活的整游会话骨架。
    pub session: Option<SessionSnapshot>,
}

/// 手动保存活跃会话事务的输出结果。
#[derive(Debug, Clone)]
pub struct SaveSessionOutcome {
    /// 提交对应的会话实例标识（用于区分实时的会话）。
    pub session_id: String,
    /// 所属存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 新落盘的一份存档元信息。
    pub snapshot: SnapshotMeta,
}

/// 游戏运行时门面的领域错误分类。
#[derive(Debug, Error)]
pub enum GameRuntimeError {
    /// 请求参数不合法或违反业务保护约束。
    #[error("{0}")]
    InvalidInput(String),
    /// 目标资源不存在。
    #[error("{0}")]
    NotFound(String),
    /// 磁盘存储、反序列化或存档内容校验失败。
    #[error("{0}")]
    Storage(String),
}

impl From<SaveStoreError> for GameRuntimeError {
    fn from(err: SaveStoreError) -> Self {
        match err {
            SaveStoreError::InvalidInput(msg) => Self::InvalidInput(msg),
            SaveStoreError::NotFound(msg) => Self::NotFound(msg),
            SaveStoreError::Storage(msg) => Self::Storage(msg),
        }
    }
}

/// 由共享状态所有者处理的命令。所有会改变状态的操作都只有一个入口。
enum Command {
    /// 列出存档摘要。
    ListSaves(Reply<Vec<GameSaveSummary>>),
    /// 读取存档详情。
    GetSaveDetail {
        save_id: String,
        reply: Reply<GameSaveDetail>,
    },
    /// 创建存档。
    CreateSave {
        params: CreateSaveParams,
        reply: Reply<CreateSaveOutcome>,
    },
    /// 读取并激活存档。
    LoadSave {
        save_id: String,
        snapshot_id: Option<String>,
        paused: bool,
        reply: Reply<SessionSnapshot>,
    },
    /// 保存当前会话。
    SaveActive {
        label: Option<String>,
        reply: Reply<SaveSessionOutcome>,
    },
    /// 重命名存档。
    RenameSave {
        save_id: String,
        new_name: String,
        reply: Reply<SaveSlotMeta>,
    },
    /// 删除存档。
    DeleteSave { save_id: String, reply: Reply<()> },
    /// 删除单条快照。
    DeleteSnapshot {
        save_id: String,
        snapshot_id: String,
        reply: Reply<()>,
    },
    /// 关闭当前会话。
    CloseSession(Reply<()>),
    /// 读取当前会话静态骨架。
    Snapshot(Reply<Option<SessionSnapshot>>),
    /// 手动推进。
    StepTicks { ticks: u32, reply: Reply<u64> },
    /// 修改暂停与倍速。
    SetPlayback {
        paused: Option<bool>,
        speed: Option<u8>,
        reply: Reply<u64>,
    },
    /// 修改共享总仓。
    AdjustWarehouse {
        region: RegionId,
        item: ItemId,
        set: Option<u64>,
        delta: Option<i64>,
        reply: Reply<u64>,
    },
    /// 读取某地区历史。
    RegionHistory {
        region: RegionId,
        reply: Reply<Option<RegionHistory>>,
    },
    /// 汇总某地区生产报表。
    ProductionReport {
        region: Option<RegionId>,
        reply: Reply<ProductionReport>,
    },
    /// 捕获当前会话状态。
    CaptureState(Reply<CapturedSessionState>),
    /// 注册唯一活跃的 WebSocket 连接。
    ConnectWs {
        outbound: mpsc::UnboundedSender<ServerMessage>,
        kick: oneshot::Sender<()>,
        reply: Reply<u64>,
    },
    /// 注销一条连接。
    DisconnectWs { conn_id: u64 },
    /// 处理连接收到的一帧文本。
    WsText { conn_id: u64, text: String },
}

/// 同步回复通道。
type Reply<T> = oneshot::Sender<Result<T, GameRuntimeError>>;

/// 单人游戏运行时命令句柄。
///
/// 句柄本身不保存游戏状态，不能直接读写存档或会话；只能向单一所有者提交命令。
#[derive(Clone)]
pub struct GameRuntime {
    /// 命令发送端。
    commands: mpsc::UnboundedSender<Command>,
    /// 蓝图文件缓存仍独立于会话状态，按目录指纹刷新。
    blueprint_cache: Arc<BlueprintCache>,
}

impl std::fmt::Debug for GameRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameRuntime").finish_non_exhaustive()
    }
}

impl GameRuntime {
    /// 创建运行时并启动状态所有者任务；必须在 Tokio 运行时内调用。
    pub fn new(saves_dir: std::path::PathBuf) -> Self {
        let (commands, receiver) = mpsc::unbounded_channel();
        let blueprint_cache = Arc::new(BlueprintCache::default());
        let actor = GameActor::new(SaveStore::new(saves_dir), Arc::clone(&blueprint_cache));
        tokio::spawn(actor.run(receiver));
        Self {
            commands,
            blueprint_cache,
        }
    }

    /// 返回蓝图目录缓存引用。
    pub fn blueprint_cache(&self) -> &BlueprintCache {
        &self.blueprint_cache
    }

    /// 向所有者提交一条需要回复的命令。
    async fn dispatch<T>(
        &self,
        build: impl FnOnce(Reply<T>) -> Command,
    ) -> Result<T, GameRuntimeError> {
        let (reply, response) = oneshot::channel();
        self.commands
            .send(build(reply))
            .map_err(|_| runtime_stopped())?;
        response.await.map_err(|_| runtime_stopped())?
    }

    /// 列出全部本地游戏存档摘要（按最后保存时间倒序）。
    pub async fn list_saves(&self) -> Result<Vec<GameSaveSummary>, GameRuntimeError> {
        self.dispatch(Command::ListSaves).await
    }

    /// 读取指定存档详情及其全部时间线快照。
    pub async fn get_save_detail(
        &self,
        save_id: String,
    ) -> Result<GameSaveDetail, GameRuntimeError> {
        self.dispatch(|reply| Command::GetSaveDetail { save_id, reply })
            .await
    }

    /// 创建一份包含全部地区的新存档，并可选立即加载进入会话。
    pub async fn create_save(
        &self,
        params: CreateSaveParams,
    ) -> Result<CreateSaveOutcome, GameRuntimeError> {
        self.dispatch(|reply| Command::CreateSave { params, reply })
            .await
    }

    /// 加载指定存档的最新快照或指定历史快照。
    pub async fn load_save(
        &self,
        save_id: String,
        snapshot_id: Option<String>,
        paused: bool,
    ) -> Result<SessionSnapshot, GameRuntimeError> {
        self.dispatch(|reply| Command::LoadSave {
            save_id,
            snapshot_id,
            paused,
            reply,
        })
        .await
    }

    /// 手动保存当前会话。
    pub async fn save_active_session(
        &self,
        label: Option<String>,
    ) -> Result<SaveSessionOutcome, GameRuntimeError> {
        self.dispatch(|reply| Command::SaveActive { label, reply })
            .await
    }

    /// 重命名存档槽。
    pub async fn rename_save(
        &self,
        save_id: String,
        new_name: String,
    ) -> Result<SaveSlotMeta, GameRuntimeError> {
        self.dispatch(|reply| Command::RenameSave {
            save_id,
            new_name,
            reply,
        })
        .await
    }

    /// 删除非活跃存档槽。
    pub async fn delete_save(&self, save_id: String) -> Result<(), GameRuntimeError> {
        self.dispatch(|reply| Command::DeleteSave { save_id, reply })
            .await
    }

    /// 删除存档内的一条快照。
    pub async fn delete_snapshot(
        &self,
        save_id: String,
        snapshot_id: String,
    ) -> Result<(), GameRuntimeError> {
        self.dispatch(|reply| Command::DeleteSnapshot {
            save_id,
            snapshot_id,
            reply,
        })
        .await
    }

    /// 保存并关闭当前会话；没有活跃会话时为空操作。
    pub async fn close_session(&self) -> Result<(), GameRuntimeError> {
        self.dispatch(Command::CloseSession).await
    }

    /// 读取当前会话静态骨架。
    pub async fn snapshot(&self) -> Option<SessionSnapshot> {
        self.dispatch(Command::Snapshot).await.ok().flatten()
    }

    /// 手动推进全部地区。
    pub async fn step_ticks(&self, ticks: u32) -> Result<u64, GameRuntimeError> {
        self.dispatch(|reply| Command::StepTicks { ticks, reply })
            .await
    }

    /// 修改暂停状态或倍速。
    pub async fn set_playback(
        &self,
        paused: Option<bool>,
        speed: Option<u8>,
    ) -> Result<u64, GameRuntimeError> {
        self.dispatch(|reply| Command::SetPlayback {
            paused,
            speed,
            reply,
        })
        .await
    }

    /// 修改指定地区共享总仓。
    pub async fn adjust_warehouse(
        &self,
        region: RegionId,
        item: ItemId,
        set: Option<u64>,
        delta: Option<i64>,
    ) -> Result<u64, GameRuntimeError> {
        self.dispatch(|reply| Command::AdjustWarehouse {
            region,
            item,
            set,
            delta,
            reply,
        })
        .await
    }

    /// 读取某地区当前内存中的生产历史。
    pub async fn region_history(&self, region: RegionId) -> Option<RegionHistory> {
        self.dispatch(|reply| Command::RegionHistory { region, reply })
            .await
            .ok()
            .flatten()
    }

    /// 汇总当前会话中指定地区的生产报表；省略地区时使用会话默认查看地区。
    pub async fn production_report(
        &self,
        region: Option<RegionId>,
    ) -> Result<ProductionReport, GameRuntimeError> {
        self.dispatch(|reply| Command::ProductionReport { region, reply })
            .await
    }

    /// 捕获当前会话状态副本（供测试或工具查看）。
    pub async fn capture_state(&self) -> Result<CapturedSessionState, GameRuntimeError> {
        self.dispatch(Command::CaptureState).await
    }

    /// 注册唯一活跃的 WebSocket 连接。
    pub async fn connect_ws(
        &self,
        outbound: mpsc::UnboundedSender<ServerMessage>,
        kick: oneshot::Sender<()>,
    ) -> Result<u64, GameRuntimeError> {
        self.dispatch(|reply| Command::ConnectWs {
            outbound,
            kick,
            reply,
        })
        .await
    }

    /// 通知所有者某条连接已断开。
    pub fn disconnect_ws(&self, conn_id: u64) {
        let _ = self.commands.send(Command::DisconnectWs { conn_id });
    }

    /// 把一行客户端文本交给所有者解析与执行。
    pub fn receive_ws_text(&self, conn_id: u64, text: String) {
        let _ = self.commands.send(Command::WsText { conn_id, text });
    }
}

/// 单次会话状态捕获结果。
#[derive(Debug, Clone)]
pub struct CapturedSessionState {
    /// 捕获时刻的会话实例标识。
    pub session_id: String,
    /// 关联的本地存档标识。
    pub save_id: Option<String>,
    /// 关联存档的展示名称。
    pub save_name: String,
    /// 捕获时刻的全游戏统一会话拍号。
    pub tick: u64,
    /// 捕获时刻的默认地区。
    pub active_region: RegionId,
    /// 捕获时刻各地区的当前基地。
    pub active_zones: BTreeMap<RegionId, String>,
    /// 捕获时刻各地区的独立存档。
    pub regions: BTreeMap<RegionId, RegionSave>,
    /// 捕获时刻各地区的生产历史。
    pub histories: BTreeMap<RegionId, RegionHistory>,
    /// 捕获时刻的收藏物品。
    pub favorite_items: BTreeSet<ItemId>,
}

impl CapturedSessionState {
    /// 转换为持久化写入草稿。
    fn into_draft(self, kind: SaveSnapshotKind, label: Option<String>) -> SnapshotDraft {
        SnapshotDraft {
            kind,
            label,
            active_region: self.active_region,
            active_zones: self.active_zones,
            regions: self.regions,
            histories: self.histories,
            favorite_items: self.favorite_items,
            tick: self.tick,
        }
    }
}

/// 单个地区在会话内的运行态容器。
struct RegionRuntime {
    /// 所在地区。
    region: RegionId,
    /// 最近查看的基地。
    last_zone: String,
    /// 地区内有序基地列表。
    ordered_zones: Vec<String>,
    /// 各基地静态布局。
    bases: BTreeMap<String, BaseFactory>,
    /// 各基地静态校验结果。
    validations: Vec<ValidationReport>,
    /// 独立物理世界。
    world: SimWorld,
    /// 独立生产历史采样器。
    history: HistoryTracker,
    /// 会话级统一观测层（去抖状态、永久配方记忆与 `Median-3` 实时吞吐，不入存档）。
    telemetry: SessionTelemetry,
}

impl RegionRuntime {
    /// 投影为前端初始化使用的地区静态摘要。
    fn to_region_snapshot(&self) -> SessionRegionSnapshot {
        SessionRegionSnapshot {
            region: self.region,
            region_name: CATALOG.region(self.region).name,
            default_zone: self.last_zone.clone(),
            ordered_zones: self.ordered_zones.clone(),
            bases: self.bases.clone(),
            validations: self.validations.clone(),
        }
    }
}

/// 一局正在运行的整游会话。
struct ActiveSession {
    /// 本次加载生成的会话标识。
    session_id: String,
    /// 所属存档槽标识。
    save_id: Option<String>,
    /// 所属存档名称。
    save_name: String,
    /// 静态布局版本号。
    layout_rev: u64,
    /// 是否暂停。
    paused: bool,
    /// 当前倍速。
    speed: u8,
    /// 全游戏统一拍号。
    unified_tick: u64,
    /// 当前查看的默认地区。
    last_region: RegionId,
    /// 各地区独立运行态。
    regions: BTreeMap<RegionId, RegionRuntime>,
    /// 当前存档收藏的物品。
    favorite_items: BTreeSet<ItemId>,
}

impl ActiveSession {
    /// 返回连接建立或存档恢复时使用的默认视角。
    fn default_view(&self) -> ViewSubscription {
        let runtime = self
            .regions
            .get(&self.last_region)
            .or_else(|| self.regions.values().next())
            .expect("活跃游戏会话至少包含一个地区");
        ViewSubscription {
            region: runtime.region,
            zone: runtime.last_zone.clone(),
            inspect: None,
        }
    }

    /// 同步推进所有地区 1 拍并累计历史。
    fn step_all_regions_once(&mut self) {
        self.unified_tick += 1;
        for runtime in self.regions.values_mut() {
            runtime.world.step();
            runtime.history.on_tick(&runtime.world, self.unified_tick);
            runtime.telemetry.observe(&runtime.world);
        }
    }

    /// 按指定视角投影动态帧。
    fn project_frame_for(&self, view: &ViewSubscription) -> SimFrame {
        let runtime = self
            .regions
            .get(&view.region)
            .or_else(|| self.regions.get(&self.last_region))
            .or_else(|| self.regions.values().next())
            .expect("活跃游戏会话至少包含一个地区");
        let zone = if runtime.ordered_zones.iter().any(|zone| zone == &view.zone) {
            view.zone.as_str()
        } else {
            runtime.last_zone.as_str()
        };
        let inspected_detail = view.inspect.and_then(|pos| {
            project_inspected_detail(
                &runtime.world,
                &runtime.telemetry,
                runtime.region,
                zone,
                pos,
            )
        });
        project_sim_frame(
            &runtime.world,
            &runtime.telemetry,
            FrameHeader {
                session_id: &self.session_id,
                unified_tick: self.unified_tick,
                layout_rev: self.layout_rev,
                paused: self.paused,
                speed: self.speed,
                active_zone: zone,
            },
            inspected_detail,
        )
    }

    /// 投影静态骨架。
    fn project_snapshot(&self) -> SessionSnapshot {
        let default = self.default_view();
        let regions = self
            .regions
            .iter()
            .map(|(&region, runtime)| (region, runtime.to_region_snapshot()))
            .collect();
        SessionSnapshot {
            session_id: self.session_id.clone(),
            save_id: self.save_id.clone(),
            save_name: self.save_name.clone(),
            layout_rev: self.layout_rev,
            default_region: default.region,
            default_zone: default.zone,
            paused: self.paused,
            speed: self.speed,
            tick: self.unified_tick,
            world_secs: self.unified_tick / TICKS_PER_SEC,
            regions,
            favorite_items: self.favorite_items.iter().copied().collect(),
        }
    }

    /// 捕获当前整游状态。
    fn capture_state(&self) -> CapturedSessionState {
        let mut active_zones = BTreeMap::new();
        let mut regions = BTreeMap::new();
        let mut histories = BTreeMap::new();
        for (&region, runtime) in &self.regions {
            active_zones.insert(region, runtime.last_zone.clone());
            regions.insert(region, runtime.world.capture_save(runtime.bases.clone()));
            histories.insert(region, runtime.history.history().clone());
        }
        CapturedSessionState {
            session_id: self.session_id.clone(),
            save_id: self.save_id.clone(),
            save_name: self.save_name.clone(),
            tick: self.unified_tick,
            active_region: self.last_region,
            active_zones,
            regions,
            histories,
            favorite_items: self.favorite_items.clone(),
        }
    }
}

/// 当前唯一活跃的 WebSocket 连接。
struct WsConnection {
    /// 连接标识。
    id: u64,
    /// 向该连接发送消息的队列。
    outbound: mpsc::UnboundedSender<ServerMessage>,
    /// 新连接接管时通知旧连接退出。
    kick: oneshot::Sender<()>,
}

/// 独占全部游戏运行态的状态所有者。
struct GameActor {
    /// 存档存储（只在该任务内使用）。
    store: SaveStore,
    /// 蓝图目录缓存。
    blueprint_cache: Arc<BlueprintCache>,
    /// 当前活跃会话。
    active: Option<ActiveSession>,
    /// 当前连接的订阅视角。
    view: Option<ViewSubscription>,
    /// 当前唯一活跃连接。
    connection: Option<WsConnection>,
    /// 下一个自动推进的到期时刻。
    tick_deadline: Option<Instant>,
    /// 下一次自动存档的到期时刻。
    auto_save_deadline: Option<Instant>,
    /// 下一个连接标识。
    next_conn_id: u64,
}

impl GameActor {
    /// 创建空闲所有者。
    fn new(store: SaveStore, blueprint_cache: Arc<BlueprintCache>) -> Self {
        Self {
            store,
            blueprint_cache,
            active: None,
            view: None,
            connection: None,
            tick_deadline: None,
            auto_save_deadline: None,
            next_conn_id: 0,
        }
    }

    /// 事件循环：命令、推进与自动存档共用同一条串行执行路径。
    async fn run(mut self, mut commands: mpsc::UnboundedReceiver<Command>) {
        loop {
            let tick_deadline = self.tick_deadline;
            let auto_save_deadline = self.auto_save_deadline;
            tokio::select! {
                command = commands.recv() => {
                    let Some(command) = command else { break };
                    self.handle_command(command).await;
                }
                _ = wait_until(tick_deadline) => self.tick_once(),
                _ = wait_until(auto_save_deadline) => self.auto_save().await,
            }
        }
    }

    /// 处理一条命令。磁盘操作由阻塞线程池完成，完成前本任务不处理任何其他命令。
    async fn handle_command(&mut self, command: Command) {
        match command {
            Command::ListSaves(reply) => {
                let store = self.store.clone();
                let result = in_blocking("扫描存档", move || {
                    store.list().map_err(GameRuntimeError::from)
                })
                .await;
                let _ = reply.send(result);
            }
            Command::GetSaveDetail { save_id, reply } => {
                let store = self.store.clone();
                let result = in_blocking("读取存档详情", move || {
                    store.get_detail(&save_id).map_err(GameRuntimeError::from)
                })
                .await;
                let _ = reply.send(result);
            }
            Command::CreateSave { params, reply } => {
                let result = self.create_save(params).await;
                let _ = reply.send(result);
            }
            Command::LoadSave {
                save_id,
                snapshot_id,
                paused,
                reply,
            } => {
                let result = self.load_save(save_id, snapshot_id, paused).await;
                let _ = reply.send(result);
            }
            Command::SaveActive { label, reply } => {
                let label = label
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| "手动保存".to_string());
                let result = self
                    .append_current_snapshot(&label, SaveSnapshotKind::Manual)
                    .await
                    .map(|(session_id, loaded)| SaveSessionOutcome {
                        session_id,
                        slot: loaded.slot,
                        snapshot: loaded.snapshot,
                    });
                let _ = reply.send(result);
            }
            Command::RenameSave {
                save_id,
                new_name,
                reply,
            } => {
                let store = self.store.clone();
                let active_save_id = save_id.clone();
                let result = in_blocking("重命名存档", move || {
                    store
                        .rename(&save_id, &new_name)
                        .map_err(GameRuntimeError::from)
                })
                .await;
                if let Ok(slot) = &result
                    && let Some(active) = self.active.as_mut()
                    && active.save_id.as_deref() == Some(active_save_id.as_str())
                {
                    active.save_name = slot.name.clone();
                }
                let _ = reply.send(result);
            }
            Command::DeleteSave { save_id, reply } => {
                let result = if self
                    .active
                    .as_ref()
                    .is_some_and(|active| active.save_id.as_deref() == Some(save_id.as_str()))
                {
                    Err(GameRuntimeError::InvalidInput(
                        "当前正在游玩该存档，请先退出当前会话后再删除".to_string(),
                    ))
                } else {
                    let store = self.store.clone();
                    in_blocking("删除存档", move || {
                        store.delete_save(&save_id).map_err(GameRuntimeError::from)
                    })
                    .await
                };
                let _ = reply.send(result);
            }
            Command::DeleteSnapshot {
                save_id,
                snapshot_id,
                reply,
            } => {
                let store = self.store.clone();
                let result = in_blocking("删除快照", move || {
                    store
                        .delete_snapshot(&save_id, &snapshot_id)
                        .map_err(GameRuntimeError::from)
                })
                .await;
                let _ = reply.send(result);
            }
            Command::CloseSession(reply) => {
                let result = self.close_session().await;
                let _ = reply.send(result);
            }
            Command::Snapshot(reply) => {
                let _ = reply.send(Ok(self
                    .active
                    .as_ref()
                    .map(ActiveSession::project_snapshot)));
            }
            Command::StepTicks { ticks, reply } => {
                let _ = reply.send(self.step_ticks_inner(ticks));
            }
            Command::SetPlayback {
                paused,
                speed,
                reply,
            } => {
                let _ = reply.send(self.set_playback_inner(paused, speed));
            }
            Command::AdjustWarehouse {
                region,
                item,
                set,
                delta,
                reply,
            } => {
                let _ = reply.send(self.adjust_warehouse_inner(region, item, set, delta));
            }
            Command::RegionHistory { region, reply } => {
                let history = self
                    .active
                    .as_ref()
                    .and_then(|active| active.regions.get(&region))
                    .map(|runtime| runtime.history.history().clone());
                let _ = reply.send(Ok(history));
            }
            Command::ProductionReport { region, reply } => {
                let _ = reply.send(self.production_report_inner(region));
            }
            Command::CaptureState(reply) => {
                let result = self
                    .active
                    .as_ref()
                    .map(ActiveSession::capture_state)
                    .ok_or_else(|| {
                        GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string())
                    });
                let _ = reply.send(result);
            }
            Command::ConnectWs {
                outbound,
                kick,
                reply,
            } => {
                let conn_id = self.next_conn_id;
                self.next_conn_id = self.next_conn_id.wrapping_add(1);
                if let Some(old) = self.connection.take() {
                    let _ = old.kick.send(());
                }
                self.connection = Some(WsConnection {
                    id: conn_id,
                    outbound,
                    kick,
                });
                self.view = self.active.as_ref().map(ActiveSession::default_view);
                self.send_initial_state();
                let _ = reply.send(Ok(conn_id));
            }
            Command::DisconnectWs { conn_id } => {
                if self
                    .connection
                    .as_ref()
                    .is_some_and(|connection| connection.id == conn_id)
                {
                    self.connection = None;
                    self.view = None;
                }
            }
            Command::WsText { conn_id, text } => self.handle_ws_text(conn_id, &text),
        }
    }

    /// 创建新存档，并按请求立即激活。
    async fn create_save(
        &mut self,
        params: CreateSaveParams,
    ) -> Result<CreateSaveOutcome, GameRuntimeError> {
        let CreateSaveParams {
            name,
            active_region,
            default_seed,
            per_region_seed,
            builtin_blueprints_dir,
            load,
            paused,
        } = params;

        if load && self.active.is_some() {
            self.append_current_snapshot("切换前保存", SaveSnapshotKind::Manual)
                .await?;
        }

        let store = self.store.clone();
        let cache = Arc::clone(&self.blueprint_cache);
        let loaded = in_blocking("创建存档", move || {
            let mut regions = BTreeMap::new();
            let mut histories = BTreeMap::new();
            let mut active_zones = BTreeMap::new();
            for region_def in CATALOG.regions() {
                let region = region_def.id;
                let seed_mode = per_region_seed
                    .get(&region)
                    .copied()
                    .unwrap_or(default_seed);
                let save = match seed_mode {
                    SaveSeedMode::Blank => RegionSave::new_blank_region(region),
                    SaveSeedMode::Blueprint => {
                        if !builtin_blueprints_dir.is_dir() {
                            return Err(GameRuntimeError::NotFound(
                                "未找到内置蓝图目录".to_string(),
                            ));
                        }
                        cache
                            .load_region_seed(region, &builtin_blueprints_dir)
                            .map_err(GameRuntimeError::Storage)?
                    }
                };
                let default_zone = save
                    .ordered_bases()
                    .ok()
                    .and_then(|bases| bases.first().map(|(base, _)| base.zone.to_string()))
                    .unwrap_or_else(|| region_def.bases[0].zone.to_string());
                active_zones.insert(region, default_zone);
                regions.insert(region, save);
                histories.insert(region, RegionHistory::default());
            }
            let draft = SnapshotDraft {
                kind: SaveSnapshotKind::Manual,
                label: Some("初始建档".to_string()),
                active_region,
                active_zones,
                regions,
                histories,
                favorite_items: BTreeSet::new(),
                tick: 0,
            };
            store
                .create_save(name, draft)
                .map_err(GameRuntimeError::from)
        })
        .await?;

        let slot = loaded.slot.clone();
        let snapshot = loaded.snapshot.clone();
        let session = if load {
            Some(self.activate_loaded(loaded, paused).await?)
        } else {
            None
        };
        Ok(CreateSaveOutcome {
            slot,
            snapshot,
            session,
        })
    }

    /// 加载指定存档；同存档的“加载最新”是幂等操作，显式快照才执行回档式切档。
    async fn load_save(
        &mut self,
        save_id: String,
        snapshot_id: Option<String>,
        paused: bool,
    ) -> Result<SessionSnapshot, GameRuntimeError> {
        if snapshot_id.is_none()
            && self
                .active
                .as_ref()
                .is_some_and(|active| active.save_id.as_deref() == Some(save_id.as_str()))
        {
            return self
                .active
                .as_ref()
                .map(ActiveSession::project_snapshot)
                .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()));
        }

        if self.active.is_some() {
            self.append_current_snapshot("切换前保存", SaveSnapshotKind::Manual)
                .await?;
        }
        let store = self.store.clone();
        let loaded = in_blocking("读取存档", move || {
            store
                .load(&save_id, snapshot_id.as_deref())
                .map_err(GameRuntimeError::from)
        })
        .await?;
        self.activate_loaded(loaded, paused).await
    }

    /// 把已读入的整游状态编译为活跃会话并通知当前连接。
    async fn activate_loaded(
        &mut self,
        loaded: LoadedSnapshot,
        paused: bool,
    ) -> Result<SessionSnapshot, GameRuntimeError> {
        let active = in_blocking("激活游戏会话", move || {
            build_active_session(loaded, paused)
        })
        .await?;
        let snapshot = active.project_snapshot();
        self.active = Some(active);
        self.view = self.active.as_ref().map(ActiveSession::default_view);
        self.reset_timers();
        self.send_initial_state();
        Ok(snapshot)
    }

    /// 保存当前会话并追加一条手动快照。
    async fn append_current_snapshot(
        &mut self,
        label: &str,
        kind: SaveSnapshotKind,
    ) -> Result<(String, LoadedSnapshot), GameRuntimeError> {
        let captured = self
            .active
            .as_ref()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?
            .capture_state();
        let session_id = captured.session_id.clone();
        let save_id = captured.save_id.clone().ok_or_else(|| {
            GameRuntimeError::InvalidInput("当前存档已不存在，无法保存".to_string())
        })?;
        let draft = captured.into_draft(kind, Some(label.to_string()));
        let store = self.store.clone();
        let loaded = in_blocking("保存存档", move || {
            store
                .append_snapshot(&save_id, draft)
                .map_err(GameRuntimeError::from)
        })
        .await?;
        Ok((session_id, loaded))
    }

    /// 保存当前会话的退出前快照并回到空闲态。
    async fn close_session(&mut self) -> Result<(), GameRuntimeError> {
        if self.active.is_none() {
            return Ok(());
        }
        self.append_current_snapshot("退出前保存", SaveSnapshotKind::Manual)
            .await?;
        self.active = None;
        self.view = None;
        self.tick_deadline = None;
        self.auto_save_deadline = None;
        self.send_message(ServerMessage::Idle);
        Ok(())
    }

    /// 重新计算推进与自动存档的下一截止时间。
    fn reset_timers(&mut self) {
        let now = Instant::now();
        self.tick_deadline = self
            .active
            .as_ref()
            .filter(|active| !active.paused)
            .map(|active| now + tick_interval_for_speed(active.speed));
        self.auto_save_deadline = self
            .active
            .as_ref()
            .map(|_| now + Duration::from_secs(AUTO_SAVE_INTERVAL_SECS));
    }

    /// 推进 1 拍并安排下一拍。
    fn tick_once(&mut self) {
        let Some(active) = self.active.as_mut() else {
            self.tick_deadline = None;
            return;
        };
        if active.paused {
            self.tick_deadline = None;
            return;
        }
        active.step_all_regions_once();
        self.tick_deadline = Some(Instant::now() + tick_interval_for_speed(active.speed));
        self.send_frame();
    }

    /// 自动存档到点后写盘，并通知当前连接。
    async fn auto_save(&mut self) {
        if self.active.is_none() {
            self.auto_save_deadline = None;
            return;
        }
        match self
            .append_current_snapshot("自动存档", SaveSnapshotKind::Auto)
            .await
        {
            Ok((_, loaded)) => {
                self.send_message(ServerMessage::AutoSaved {
                    save_id: loaded.slot.id,
                    snapshot_id: loaded.snapshot.id,
                    tick: loaded.snapshot.tick,
                });
            }
            Err(err) => tracing::warn!("后台自动存档失败：{err}"),
        }
        self.auto_save_deadline =
            Some(Instant::now() + Duration::from_secs(AUTO_SAVE_INTERVAL_SECS));
    }

    /// 修改订阅视角并记录默认地区/基地。
    fn resolve_subscription(
        &mut self,
        region: RegionId,
        zone: Option<&str>,
        inspect: Option<[u16; 2]>,
    ) -> Result<(ViewSubscription, u64), GameRuntimeError> {
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        let target = active.regions.get_mut(&region).ok_or_else(|| {
            GameRuntimeError::InvalidInput(format!("当前存档不存在地区：{}", region.as_str()))
        })?;
        let resolved_zone = match zone {
            Some(zone) => {
                if !target.ordered_zones.iter().any(|value| value == zone) {
                    return Err(GameRuntimeError::InvalidInput(format!(
                        "地区 {} 不存在基地：{zone}",
                        CATALOG.region(region).name
                    )));
                }
                zone.to_string()
            }
            None => target.last_zone.clone(),
        };
        target.last_zone = resolved_zone.clone();
        active.last_region = region;
        Ok((
            ViewSubscription {
                region,
                zone: resolved_zone,
                inspect,
            },
            active.layout_rev,
        ))
    }

    /// 应用播放控制。
    fn set_playback_inner(
        &mut self,
        paused: Option<bool>,
        speed: Option<u8>,
    ) -> Result<u64, GameRuntimeError> {
        if let Some(speed) = speed
            && !is_valid_speed(speed)
        {
            return Err(GameRuntimeError::InvalidInput(format!(
                "不支持的倍速值 {speed}，仅支持 1 / 2 / 4"
            )));
        }
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        let changed_speed = speed.is_some();
        if let Some(paused) = paused {
            active.paused = paused;
        }
        if let Some(speed) = speed {
            active.speed = speed;
        }
        let layout_rev = active.layout_rev;
        if active.paused {
            self.tick_deadline = None;
        } else if changed_speed || paused.is_some() || self.tick_deadline.is_none() {
            self.tick_deadline = Some(Instant::now() + tick_interval_for_speed(active.speed));
        }
        Ok(layout_rev)
    }

    /// 手动推进指定拍数。
    fn step_ticks_inner(&mut self, ticks: u32) -> Result<u64, GameRuntimeError> {
        if ticks == 0 || ticks > MAX_MANUAL_STEP_TICKS {
            return Err(GameRuntimeError::InvalidInput(format!(
                "单次步进拍数必须在 1..={MAX_MANUAL_STEP_TICKS} 之间"
            )));
        }
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        for _ in 0..ticks {
            active.step_all_regions_once();
        }
        Ok(active.layout_rev)
    }

    /// 应用共享总仓调节。
    fn adjust_warehouse_inner(
        &mut self,
        region: RegionId,
        item: ItemId,
        set: Option<u64>,
        delta: Option<i64>,
    ) -> Result<u64, GameRuntimeError> {
        let edit = match (set, delta) {
            (None, None) => {
                return Err(GameRuntimeError::InvalidInput(
                    "请指定 set 或 delta 数量参数".to_string(),
                ));
            }
            (Some(_), Some(_)) => {
                return Err(GameRuntimeError::InvalidInput(
                    "set 与 delta 只能二选一".to_string(),
                ));
            }
            (Some(value), None) => value.min(self.warehouse_cap_for(region)?),
            (None, Some(delta)) => {
                let cap = self.warehouse_cap_for(region)?;
                let current = self.warehouse_value(region, item)?;
                if delta >= 0 {
                    current.saturating_add(delta as u64).min(cap)
                } else {
                    current.saturating_sub(delta.unsigned_abs())
                }
            }
        };
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        let runtime = active.regions.get_mut(&region).ok_or_else(|| {
            GameRuntimeError::InvalidInput(format!("当前存档不存在地区：{}", region.as_str()))
        })?;
        runtime.world.set_warehouse_count(item, edit);
        Ok(active.layout_rev)
    }

    /// 更新当前存档的物品收藏，返回按默认物品顺序排列的当前收藏列表。
    fn set_favorite_item_inner(
        &mut self,
        item: ItemId,
        favorite: bool,
    ) -> Result<Vec<ItemId>, GameRuntimeError> {
        let active = self
            .active
            .as_mut()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        if favorite {
            active.favorite_items.insert(item);
        } else {
            active.favorite_items.remove(&item);
        }
        Ok(active.favorite_items.iter().copied().collect())
    }

    /// 读取某地区总仓单物品上限。
    fn warehouse_cap_for(&self, region: RegionId) -> Result<u64, GameRuntimeError> {
        self.active
            .as_ref()
            .and_then(|active| active.regions.get(&region))
            .map(|runtime| runtime.world.warehouse_cap())
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))
    }

    /// 读取某地区总仓当前库存。
    fn warehouse_value(&self, region: RegionId, item: ItemId) -> Result<u64, GameRuntimeError> {
        self.active
            .as_ref()
            .and_then(|active| active.regions.get(&region))
            .map(|runtime| runtime.world.warehouse()[item.index()])
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))
    }

    /// 汇总当前会话中指定地区的生产报表；省略地区时使用会话当前查看地区。
    fn production_report_inner(
        &self,
        region: Option<RegionId>,
    ) -> Result<ProductionReport, GameRuntimeError> {
        let active = self
            .active
            .as_ref()
            .ok_or_else(|| GameRuntimeError::InvalidInput("当前未加载游戏存档".to_string()))?;
        let region = region.unwrap_or(active.last_region);
        let runtime = active.regions.get(&region).ok_or_else(|| {
            GameRuntimeError::InvalidInput(format!("当前存档不存在地区：{}", region.as_str()))
        })?;
        let recipe_cache = runtime.telemetry.theoretical_recipe_cache();
        Ok(build_production_report(
            &active.session_id,
            region,
            active.unified_tick,
            active.paused,
            &runtime.world,
            runtime.history.history(),
            &recipe_cache,
        ))
    }

    /// 向当前连接发送一条消息；发送失败时释放失效连接。
    fn send_message(&mut self, message: ServerMessage) {
        let failed = self
            .connection
            .as_ref()
            .is_some_and(|connection| connection.outbound.send(message).is_err());
        if failed {
            self.connection = None;
            self.view = None;
        }
    }

    /// 发送当前查看视角的最新动态帧。
    fn send_frame(&mut self) {
        let frame = match (&self.active, &self.view) {
            (Some(active), Some(view)) => active.project_frame_for(view),
            _ => return,
        };
        self.send_message(ServerMessage::Frame(Box::new(frame)));
    }

    /// 连接建立或切档后发送静态骨架与首帧。
    fn send_initial_state(&mut self) {
        let message = match &self.active {
            Some(active) => {
                if self.view.is_none() {
                    self.view = Some(active.default_view());
                }
                ServerMessage::Snapshot(Box::new(active.project_snapshot()))
            }
            None => ServerMessage::Idle,
        };
        self.send_message(message);
        if self.active.is_some() {
            self.send_frame();
        }
    }

    /// 解析并执行当前连接的一条上行文本。
    fn handle_ws_text(&mut self, conn_id: u64, text: &str) {
        if self
            .connection
            .as_ref()
            .is_none_or(|connection| connection.id != conn_id)
        {
            return;
        }
        let message = match serde_json::from_str::<ClientMessage>(text) {
            Ok(message) => message,
            Err(err) => {
                self.send_ack(None, Err(format!("消息格式不合法：{err}")));
                return;
            }
        };
        match message {
            ClientMessage::Ping => self.send_message(ServerMessage::Pong),
            ClientMessage::Subscribe {
                req_id,
                region,
                zone,
                inspect,
            } => match self.resolve_subscription(region, zone.as_deref(), inspect) {
                Ok((view, layout_rev)) => {
                    self.view = Some(view);
                    if req_id.is_some() {
                        self.send_ack(req_id, Ok(layout_rev));
                    }
                    self.send_frame();
                }
                Err(err) => self.send_ack(req_id, Err(err.to_string())),
            },
            ClientMessage::Playback {
                req_id,
                paused,
                speed,
            } => {
                let result = self.set_playback_inner(paused, speed);
                let ok = result.is_ok();
                self.send_ack(req_id, result.map_err(|err| err.to_string()));
                if ok && self.active.is_some() {
                    self.send_frame();
                }
            }
            ClientMessage::Step { req_id, ticks } => {
                let result = self.step_ticks_inner(ticks);
                let ok = result.is_ok();
                self.send_ack(req_id, result.map_err(|err| err.to_string()));
                if ok && self.active.is_some() {
                    self.send_frame();
                }
            }
            ClientMessage::AdjustWarehouse {
                req_id,
                region,
                item,
                set,
                delta,
            } => {
                let target_region = region
                    .or_else(|| self.view.as_ref().map(|view| view.region))
                    .or_else(|| self.active.as_ref().map(|active| active.last_region));
                let result = match target_region {
                    Some(region) => self
                        .adjust_warehouse_inner(region, item, set, delta)
                        .map_err(|err| err.to_string()),
                    None => Err("当前未加载游戏存档".to_string()),
                };
                let ok = result.is_ok();
                self.send_ack(req_id, result);
                if ok {
                    self.send_frame();
                }
            }
            ClientMessage::SetFavoriteItem {
                req_id,
                item,
                favorite,
            } => {
                let layout_rev = self.active.as_ref().map_or(0, |active| active.layout_rev);
                match self.set_favorite_item_inner(item, favorite) {
                    Ok(items) => {
                        self.send_ack(req_id, Ok(layout_rev));
                        self.send_message(ServerMessage::FavoriteItems { items });
                    }
                    Err(err) => self.send_ack(req_id, Err(err.to_string())),
                }
            }
        }
    }

    /// 向当前连接发送命令回执。
    fn send_ack(&mut self, req_id: Option<String>, result: Result<u64, String>) {
        let message = match result {
            Ok(layout_rev) => ServerMessage::Ack {
                req_id,
                ok: true,
                error: None,
                layout_rev: Some(layout_rev),
            },
            Err(error) => ServerMessage::Ack {
                req_id,
                ok: false,
                error: Some(error),
                layout_rev: None,
            },
        };
        self.send_message(message);
    }
}

/// 在阻塞线程池执行磁盘操作；调用期间状态所有者等待结果。
async fn in_blocking<T, F>(label: &str, task: F) -> Result<T, GameRuntimeError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, GameRuntimeError> + Send + 'static,
{
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|err| GameRuntimeError::Storage(format!("{label}任务异常中断：{err}")))?
}

/// 由已加载的存档构建活跃会话；所有缺失或无效字段都直接拒绝。
fn build_active_session(
    mut loaded: LoadedSnapshot,
    paused: bool,
) -> Result<ActiveSession, GameRuntimeError> {
    let mut compiled_regions = BTreeMap::new();
    for region_def in CATALOG.regions() {
        let region = region_def.id;
        let region_save = loaded.regions.remove(&region).ok_or_else(|| {
            GameRuntimeError::Storage(format!("存档缺少地区：{}", region.as_str()))
        })?;
        let history = loaded.histories.remove(&region).ok_or_else(|| {
            GameRuntimeError::Storage(format!("存档缺少地区历史：{}", region.as_str()))
        })?;
        let validations = region_save.validate().map_err(|err| {
            GameRuntimeError::Storage(format!(
                "地区 {} 静态校验失败：{err}",
                CATALOG.region(region).name
            ))
        })?;
        let ordered_zones: Vec<String> = validations.iter().map(|item| item.zone.clone()).collect();
        if ordered_zones.is_empty() {
            return Err(GameRuntimeError::Storage(format!(
                "地区 {} 不包含任何工业基地",
                CATALOG.region(region).name
            )));
        }
        let options = SimOptions {
            stop_on_blackout: false,
            ..SimOptions::default()
        };
        let world = region_save.into_world(options).map_err(|err| {
            GameRuntimeError::Storage(format!(
                "地区 {} 编译恢复失败：{err}",
                CATALOG.region(region).name
            ))
        })?;
        let last_zone = loaded
            .snapshot
            .active_zones
            .get(&region)
            .filter(|zone| ordered_zones.iter().any(|item| item == *zone))
            .cloned()
            .ok_or_else(|| {
                GameRuntimeError::Storage(format!(
                    "存档中地区 {} 的默认基地无效",
                    CATALOG.region(region).name
                ))
            })?;
        let history = HistoryTracker::new(history, &world);
        let telemetry = SessionTelemetry::new(&world);
        compiled_regions.insert(
            region,
            RegionRuntime {
                region,
                last_zone,
                ordered_zones,
                bases: region_save.bases,
                validations,
                world,
                history,
                telemetry,
            },
        );
    }
    if !loaded.regions.is_empty() || !loaded.histories.is_empty() {
        return Err(GameRuntimeError::Storage("存档包含未知地区".to_string()));
    }

    let last_region = loaded.snapshot.active_region;
    if !compiled_regions.contains_key(&last_region) {
        return Err(GameRuntimeError::Storage(
            "存档的 active_region 无效".to_string(),
        ));
    }
    let session_id = format!(
        "sess-{}-{}",
        crate::saves::current_unix_ms(),
        SESSION_SEQ.fetch_add(1, Ordering::Relaxed)
    );
    Ok(ActiveSession {
        session_id,
        save_id: Some(loaded.slot.id),
        save_name: loaded.slot.name,
        layout_rev: 1,
        paused,
        speed: 1,
        unified_tick: loaded.snapshot.tick,
        last_region,
        regions: compiled_regions,
        favorite_items: loaded.favorite_items,
    })
}

/// 等待一个可选截止时间；`None` 时永远不触发。
async fn wait_until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => std::future::pending::<()>().await,
    }
}

/// 命令所有者已停止时的错误。
fn runtime_stopped() -> GameRuntimeError {
    GameRuntimeError::Storage("游戏运行时已停止".to_string())
}
