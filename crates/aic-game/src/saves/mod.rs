//! 本地多存档存储模块（`<data_dir>/saves/`）。
//!
//! 目录结构：
//! - 存档槽（归类）：`<save_id>/save.json`；
//! - 一份实际存档：`<save_id>/snapshots/<snapshot_id>.json`，内含元信息、全部地区存档与历史；
//! - 最新一份与自动裁剪均按槽内单调提交序号 `seq` 决定。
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
