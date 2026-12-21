//! 本地多存档的数据模型、写入草稿与错误分类。
//!
//! 存档槽是归类，槽位下每份快照文件（`snapshots/<snapshot_id>.json`）才是一份完整存档（保存点）。

use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

use aic_data::{ItemId, RegionId};
use aic_sim::RegionSave;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::history::RegionHistory;

/// 存档槽与单文件快照的格式版本号。
pub const GAME_SAVE_FORMAT_VERSION: u32 = 5;
/// 自动存档触发周期（真实时间 10 分钟）。
pub const AUTO_SAVE_INTERVAL_SECS: u64 = 600;
/// 单个游戏存档下自动存档的最大保留份数（超出自动清理最旧自动存档）。
pub const AUTO_SAVE_MAX_COUNT: usize = 10;

/// 单次保存记录的来源类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SaveSnapshotKind {
    /// 玩家显式触发的手动保存或初始建档（永久保留）。
    Manual,
    /// 后台按 10 分钟周期触发的自动存档（按上限滚动清理）。
    Auto,
}

impl SaveSnapshotKind {
    /// 返回用于快照文件名后缀的简短标识。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Auto => "auto",
        }
    }
}

/// 第一层：游戏存档槽位持久化元信息（`<save_id>/save.json`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSlotMeta {
    /// 存档格式版本号。
    pub version: u32,
    /// 存档唯一目录标识。
    pub id: String,
    /// 玩家可读存档名称。
    pub name: String,
    /// 存档创建时间戳（Unix 毫秒）。
    pub created_at_ms: u64,
    /// 最近一次保存或重命名时间戳（Unix 毫秒）。
    pub updated_at_ms: u64,
}

/// 单个地区在快照元数据中的轻量概况。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotRegionSummary {
    /// 所属地区中文名。
    pub region_name: String,
    /// 地区包含的工业基地数量。
    pub base_count: usize,
    /// 地区全部基地建筑总数。
    pub building_count: usize,
    /// 地区共享总仓当前非零物品种类数。
    pub warehouse_item_kinds: usize,
}

/// 单次保存点的元信息（内嵌于单文件快照 `snapshots/<snapshot_id>.json`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMeta {
    /// 快照格式版本号。
    pub version: u32,
    /// 快照唯一标识（同时作为文件名主体）。
    pub id: String,
    /// 槽内单调递增提交序号（从 `1` 起步，用于决定最新快照、排序与自动裁剪，不受系统墙钟回拨影响）。
    pub seq: u64,
    /// 保存来源（手动保存或自动存档）。
    pub kind: SaveSnapshotKind,
    /// 可选保存备注（如「初始建档」「手动保存」）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// 本次保存时间戳（Unix 毫秒）。
    pub created_at_ms: u64,
    /// 全游戏统一世界拍号。
    pub tick: u64,
    /// 统一世界累计运行秒数。
    pub world_secs: u64,
    /// 保存时玩家正在查看的地区。
    pub active_region: RegionId,
    /// 各地区各自上次查看的基地 `zone`。
    pub active_zones: BTreeMap<RegionId, String>,
    /// 各地区建筑与库存概况摘要（同时作为读档完整性校验的权威地区清单）。
    pub regions: BTreeMap<RegionId, SnapshotRegionSummary>,
}

/// 写入单条第二层快照所需的完整结构化草稿。
#[derive(Debug, Clone)]
pub struct SnapshotDraft {
    /// 保存来源类型（手动保存或自动存档）。
    pub kind: SaveSnapshotKind,
    /// 可选保存备注。
    pub label: Option<String>,
    /// 保存时玩家正在查看的地区。
    pub active_region: RegionId,
    /// 各地区最近查看的基地 `zone`。
    pub active_zones: BTreeMap<RegionId, String>,
    /// 各地区物理存档快照。
    pub regions: BTreeMap<RegionId, RegionSave>,
    /// 各地区多级生产历史。
    pub histories: BTreeMap<RegionId, RegionHistory>,
    /// 玩家在当前存档中收藏的物品，随快照恢复。
    pub favorite_items: BTreeSet<ItemId>,
    /// 捕获时刻的世界拍号。
    pub tick: u64,
}

/// 从磁盘加载的完整存档数据包（包含各地区独立 `RegionSave` 与 `RegionHistory`）。
#[derive(Debug, Clone)]
pub struct LoadedSnapshot {
    /// 所属第一层存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 当前加载的第二层快照元信息。
    pub snapshot: SnapshotMeta,
    /// 各地区独立实体布局、总仓与物理运行态快照。
    pub regions: BTreeMap<RegionId, RegionSave>,
    /// 各地区独立多级生产历史统计。
    pub histories: BTreeMap<RegionId, RegionHistory>,
    /// 玩家在当前存档中收藏的物品。
    pub favorite_items: BTreeSet<ItemId>,
}

/// 存档列表条目摘要（单个损坏存档整体标记 `valid = false`，不影响列表展示其他独立存档）。
#[derive(Debug, Clone, Serialize)]
pub struct GameSaveSummary {
    /// 存档唯一标识。
    pub id: String,
    /// 玩家可读存档名称。
    pub name: String,
    /// 存档创建时间戳（Unix 毫秒）。
    pub created_at_ms: u64,
    /// 最后保存时间戳（Unix 毫秒）。
    pub updated_at_ms: u64,
    /// 当前第二层保存记录总数。
    pub snapshot_count: usize,
    /// 最新一次保存的元数据摘要（损坏时为 `None`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest: Option<SnapshotMeta>,
    /// 存档是否完整可用。
    pub valid: bool,
    /// 存档损坏时的中文错误原因。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// 单个游戏存档的详情视图（第一层元信息 + 全部第二层时间线保存列表）。
#[derive(Debug, Clone, Serialize)]
pub struct GameSaveDetail {
    /// 第一层存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 第二层全部历史保存记录（按时间倒序排列）。
    pub snapshots: Vec<SnapshotMeta>,
}

/// 存档存储层错误分类。
#[derive(Debug, Error)]
pub enum SaveStoreError {
    /// 存档或快照标识/名称不合法或违反保护约束。
    #[error("{0}")]
    InvalidInput(String),
    /// 目标存档或快照不存在。
    #[error("{0}")]
    NotFound(String),
    /// 磁盘 IO、版本不支持或整档完整性校验失败。
    #[error("{0}")]
    Storage(String),
}

/// 返回当前系统 Unix 毫秒时间戳。
pub fn current_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
