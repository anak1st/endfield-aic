//! 三层本地多存档存储模块（`<data_dir>/saves/`）。
//!
//! 目录结构：
//! - 第一层：`<save_id>/save.json`（槽位元信息与权威 `latest_snapshot_id` / `latest_state_rev`）；
//! - 第二层：`<save_id>/snapshots/<snapshot_id>/snapshot.json`（时间线保存点元信息与地区清单）；
//! - 第三层：`regions/<region>.json`（独立物理世界快照）与 `history/<region>.json`（独立三档生产历史）。
//!
//! 完整性边界采用整档 fail-closed：任一快照元数据、地区清单或所声明的地区/历史文件缺失或损坏，均将整个存档判为损坏拒绝加载。

pub mod model;
pub mod store;

pub use model::{
    AUTO_SAVE_INTERVAL_SECS, AUTO_SAVE_MAX_COUNT, GAME_SAVE_FORMAT_VERSION, GameSaveDetail,
    GameSaveSummary, LoadedSnapshot, SaveSlotMeta, SaveSnapshotKind, SaveStoreError, SavedSnapshot,
    SnapshotDraft, SnapshotMeta, SnapshotRegionSummary, current_unix_ms,
};
pub use store::SaveStore;
