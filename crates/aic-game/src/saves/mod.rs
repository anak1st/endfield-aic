//! 本地多存档存储模块（`<data_dir>/saves/`）。
//!
//! 目录结构：
//! - 存档槽（归类）：`<save_id>/save.json`；
//! - 一份实际存档：`<save_id>/snapshots/<snapshot_id>/`，下含 `snapshot.json`、`regions/<region>.json` 与 `history/<region>.json`；
//! - 最新一份按保存时间取。
//!
//! 完整性边界采用整档 fail-closed：任一快照元数据、地区清单或所声明的地区/历史文件缺失或损坏，均将整个存档判为损坏拒绝加载。

pub mod model;
pub mod store;

pub use model::{
    AUTO_SAVE_INTERVAL_SECS, AUTO_SAVE_MAX_COUNT, GAME_SAVE_FORMAT_VERSION, GameSaveDetail,
    GameSaveSummary, LoadedSnapshot, SaveSlotMeta, SaveSnapshotKind, SaveStoreError, SnapshotDraft,
    SnapshotMeta, SnapshotRegionSummary, current_unix_ms,
};
pub use store::SaveStore;
