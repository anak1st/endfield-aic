//! `aic-game` 实时游戏运行态、本地多存档、生产历史与蓝图目录索引库。
//!
//! 本库承接所有与传输协议（HTTP / WebSocket）无关的单人游戏领域逻辑：
//! - `history`：地区三档产耗历史时间桶（60 分钟 / 24 小时 / 7 天）与相位持久化采样器；
//! - `production`：把地区历史、最近完整分钟实际值与运行配方、供源和阵列的理论满载值聚合为生产报表；
//! - `saves`：存档槽与单文件快照读写；追加快照不修改槽位元信息，整档 fail-closed 解析校验；
//! - `session`：会话协议、视角订阅与实时帧投影的纯数据结构；
//! - `library`：扁平蓝图目录指纹缓存、单图隔离摘要与蓝图开局装配；
//! - `runtime`：单一所有者任务独占会话、存档与连接状态，HTTP 与 WebSocket 均只通过命令句柄访问。

pub mod editor;
mod file_id;
pub mod history;
pub mod library;
pub mod production;
pub mod runtime;
pub mod saves;
pub mod session;

pub use aic_sim::{DeviceBufferPool, atomic_write_string};
pub use editor::{BuildingConfigPatch, DeviceItemTransferOp, EditOperation, EditOutcome};
pub use file_id::is_valid_file_id;
pub use history::{
    BUCKETS_1H_CAP, BUCKETS_1M_CAP, BUCKETS_12H_CAP, HISTORY_FORMAT_VERSION, HistoryBucket,
    HistoryTracker, PendingRollup, RegionHistory,
};
pub use library::{
    BlueprintCache, BlueprintDetail, BlueprintLibraryError, BlueprintSource, BlueprintSummary,
    validate_against_intended,
};
pub use production::{
    ProductionItemReport, ProductionRate, ProductionReport, ProductionSeries,
    TheoreticalRecipeCache, build_production_report,
};
pub use runtime::{
    CapturedSessionState, CreateSaveOutcome, CreateSaveParams, GameRuntime, GameRuntimeError,
    MAX_MANUAL_STEP_TICKS, SaveSeedMode, SaveSessionOutcome, is_valid_speed,
};
pub use saves::{
    AUTO_SAVE_INTERVAL_SECS, AUTO_SAVE_MAX_COUNT, GAME_SAVE_FORMAT_VERSION, GameSaveDetail,
    GameSaveSummary, LoadedSnapshot, SaveSlotMeta, SaveSnapshotKind, SaveStore, SaveStoreError,
    SnapshotDraft, SnapshotMeta, SnapshotRegionSummary, current_unix_ms,
};
pub use session::{
    BaseLayoutUpdate, CellItemFrame, ChannelHaltReason, ChannelProgressFrame, ClientMessage,
    DepartedItemFrame, DeviceEnvironmentFrame, DeviceRunStatus, DeviceRuntimeDetail,
    DeviceRuntimeState, DeviceStatusFrame, FormationFrame, FormationStateFrame,
    LogisticsChannelRuntimeDetail, ServerMessage, SessionLayout, SessionRegionLayout, SimFrame,
    SlotItemFrame, ViewSubscription,
};
