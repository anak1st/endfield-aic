//! 游戏运行时命令定义与对外门面句柄 [`GameRuntime`]。

use std::sync::Arc;

use aic_data::{ItemId, RegionId};
use tokio::sync::{mpsc, oneshot};

use crate::editor::{EditOperation, EditOutcome};
use crate::history::RegionHistory;
use crate::library::BlueprintCache;
use crate::production::ProductionReport;
use crate::runtime::actor::GameActor;
use crate::runtime::{
    CapturedSessionState, CreateSaveOutcome, CreateSaveParams, GameRuntimeError, SaveSessionOutcome,
};
use crate::saves::{GameSaveDetail, GameSaveSummary, SaveSlotMeta, SaveStore};
use crate::session::protocol::{ClientMessage, ServerMessage, SessionLayout};

/// 同步回复通道。
pub(crate) type Reply<T> = oneshot::Sender<Result<T, GameRuntimeError>>;

/// 由单一状态所有者串行处理的运行时命令。
pub(crate) enum Command {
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
        reply: Reply<SessionLayout>,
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
    Layout(Reply<Option<SessionLayout>>),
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
    /// 执行一条实时编辑操作（建造、移动、旋转、删除、配置、路径或手动塞取料）。
    ApplyEdit {
        op: EditOperation,
        reply: Reply<EditOutcome>,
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
    /// 处理连接收到的一条已解码客户端消息。
    WsMessage {
        conn_id: u64,
        message: ClientMessage,
    },
}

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
    ) -> Result<SessionLayout, GameRuntimeError> {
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

    /// 读取当前会话静态布局骨架。
    pub async fn layout(&self) -> Option<SessionLayout> {
        self.dispatch(Command::Layout).await.ok().flatten()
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

    /// 执行一条局内实时编辑操作。
    pub async fn apply_edit(&self, op: EditOperation) -> Result<EditOutcome, GameRuntimeError> {
        self.dispatch(|reply| Command::ApplyEdit { op, reply })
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

    /// 提交一条已由传输层解码完成的客户端控制消息。
    pub fn send_ws_message(&self, conn_id: u64, message: ClientMessage) {
        let _ = self.commands.send(Command::WsMessage { conn_id, message });
    }
}

/// 命令所有者已停止时的错误。
fn runtime_stopped() -> GameRuntimeError {
    GameRuntimeError::Storage("游戏运行时已停止".to_string())
}
