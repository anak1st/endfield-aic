//! 单人游戏运行时：一个任务独占全部会话与存档状态，所有操作都经命令队列串行执行。
//!
//! - [`handle`]：对外暴露的薄命令句柄 [`GameRuntime`] 与命令枚举；
//! - [`session`]：活跃整游会话聚合（各地区物理世界、历史采样器、观测层与帧投影）；
//! - [`actor`]：单一所有者事件循环、存档事务与单人 WebSocket 会话控制。

mod actor;
mod handle;
pub(crate) mod session;

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use aic_data::{ItemId, RegionId};
use aic_sim::RegionSave;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::history::RegionHistory;
use crate::saves::{SaveSlotMeta, SaveSnapshotKind, SaveStoreError, SnapshotDraft, SnapshotMeta};
use crate::session::protocol::SessionLayout;

pub use handle::GameRuntime;

/// 实时会话允许的最大单次手动快进拍数（10 分钟 = 1200 拍）。
pub const MAX_MANUAL_STEP_TICKS: u32 = 1200;

/// 允许的播放倍速档位。
pub fn is_valid_speed(speed: u8) -> bool {
    matches!(speed, 1 | 2 | 4)
}

/// 根据倍速计算相邻两拍的推进间隔（1× 为 500ms，即 2Hz）。
pub(crate) fn tick_interval_for_speed(speed: u8) -> Duration {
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
    pub seed: SaveSeedMode,
    /// 可选：按地区覆写初始化来源。
    pub region_seeds: BTreeMap<RegionId, SaveSeedMode>,
    /// 内置蓝图目录路径（仅在 `SaveSeedMode::Blueprint` 时读取）。
    pub builtin_blueprints_dir: std::path::PathBuf,
    /// 创建完成后是否立即加载进入活跃会话。
    pub load: bool,
    /// 立即加载时会话初始是否处于暂停态。
    pub paused: bool,
}

/// 创建新存档事务的输出结果。
#[derive(Debug, Clone, Serialize)]
pub struct CreateSaveOutcome {
    /// 新建存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 首条初始存档元信息。
    pub snapshot: SnapshotMeta,
    /// 若指定立即加载，则附带已激活的整游会话静态布局骨架。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionLayout>,
}

/// 手动保存活跃会话事务的输出结果。
#[derive(Debug, Clone, Serialize)]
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
    pub(crate) fn into_draft(self, kind: SaveSnapshotKind, label: Option<String>) -> SnapshotDraft {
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
