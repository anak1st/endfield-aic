//! `aic-game` 实时游戏运行态、三层本地多存档、生产历史与蓝图目录索引库。
//!
//! 本库承接所有与传输协议（HTTP / WebSocket）无关的单人游戏领域逻辑：
//! - `history`：地区三档产耗历史时间桶（60 分钟 / 24 小时 / 7 天）与相位持久化采样器；
//! - `saves`：三层本地多存档读写、按权威 `(session_id, state_rev)` 提交最新指针与整档 fail-closed 完整性校验；
//! - `session`：单人单会话多地区 2Hz 同步推演、唯一连接接管与实时帧投影；
//! - `library`：扁平蓝图目录指纹缓存、单图隔离摘要与蓝图开局装配；
//! - `runtime`：串联存档与会话生命周期的事务门面，消除读档、保存与删档之间的竞态。

pub mod history;
pub mod library;
pub mod runtime;
pub mod saves;
pub mod session;

pub use history::{
    BUCKETS_1H_CAP, BUCKETS_1M_CAP, BUCKETS_12H_CAP, HISTORY_FORMAT_VERSION, HistoryBucket,
    HistoryTracker, PendingRollup, RegionHistory,
};
pub use library::{BlueprintCache, BlueprintSource, BlueprintSummary, validate_against_intended};
pub use runtime::{
    CreateSaveOutcome, CreateSaveParams, GameRuntime, GameRuntimeError, SaveSeedMode,
    SaveSessionOutcome,
};
pub use saves::{
    AUTO_SAVE_INTERVAL_SECS, AUTO_SAVE_MAX_COUNT, GAME_SAVE_FORMAT_VERSION, GameSaveDetail,
    GameSaveSummary, LoadedSnapshot, SaveSlotMeta, SaveSnapshotKind, SaveStore, SaveStoreError,
    SavedSnapshot, SnapshotDraft, SnapshotMeta, SnapshotRegionSummary, current_unix_ms,
};
pub use session::{
    CapturedSessionState, CellItemFrame, ChannelProgressFrame, ClientMessage, DeviceRunStatus,
    DeviceRuntimeDetail, DeviceStatusFrame, GameSessionManager, MAX_MANUAL_STEP_TICKS,
    SaveCommitInfo, ServerMessage, SessionRegionSnapshot, SessionSignal, SessionSnapshot, SimFrame,
    SlotItemFrame, ViewSubscription, is_valid_speed,
};
