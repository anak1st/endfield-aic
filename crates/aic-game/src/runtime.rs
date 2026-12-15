//! 串联存档存储与单人实时会话的生命周期事务门面。
//!
//! 通过统一的 `lifecycle_lock` 串行化「建档并加载」「读档」「删档」「删快照」「关闭会话」，
//! 避免删除活跃存档与读档之间的 TOCTOU 竞态，同时向传输层隐藏阻塞线程池调度细节。

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use aic_data::{CATALOG, RegionId};
use aic_sim::RegionSave;
use serde::Deserialize;
use thiserror::Error;
use tokio::sync::Mutex as AsyncMutex;

use crate::history::RegionHistory;
use crate::library::BlueprintCache;
use crate::saves::{
    GameSaveDetail, GameSaveSummary, SaveSlotMeta, SaveSnapshotKind, SaveStore, SaveStoreError,
    SnapshotDraft, SnapshotMeta,
};
use crate::session::{GameSessionManager, SessionSnapshot};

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
    pub builtin_blueprints_dir: PathBuf,
    /// 创建完成后是否立即加载进入活跃会话。
    pub load: bool,
    /// 立即加载时会话初始是否处于暂停态。
    pub paused: bool,
}

/// 创建新存档事务的输出结果。
#[derive(Debug, Clone)]
pub struct CreateSaveOutcome {
    /// 新建第一层存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 首条第二层初始快照元信息。
    pub snapshot: SnapshotMeta,
    /// 若指定立即加载，则附带已激活的整游会话骨架。
    pub session: Option<SessionSnapshot>,
}

/// 手动保存活跃会话事务的输出结果。
#[derive(Debug, Clone)]
pub struct SaveSessionOutcome {
    /// 提交对应的会话实例标识（前端用于核对响应归属）。
    pub session_id: String,
    /// 所属第一层存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 新落盘的第二层快照元信息。
    pub snapshot: SnapshotMeta,
    /// 本次落盘是否成为该槽位的最新快照。
    pub became_latest: bool,
    /// 提交后当前活跃会话的权威状态版本号。
    pub state_rev: u64,
    /// 提交后已落盘覆盖的状态版本号。
    pub saved_rev: u64,
    /// 提交后当前会话是否仍有未保存修改。
    pub dirty: bool,
}

/// 游戏运行时门面的领域错误分类（由调用层按需映射为 HTTP 状态码或 CLI 错误）。
#[derive(Debug, Error)]
pub enum GameRuntimeError {
    /// 请求参数不合法或违反业务保护约束（如删除活跃存档、删除唯一快照）。
    #[error("{0}")]
    InvalidInput(String),
    /// 目标资源不存在（存档、快照或内置蓝图目录缺失）。
    #[error("{0}")]
    NotFound(String),
    /// 会话状态已变更，当前保存提交已过期（如落盘期间已切档或关闭会话）。
    #[error("{0}")]
    Conflict(String),
    /// 磁盘存储、反序列化或后台任务执行失败。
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

/// 单人游戏运行时门面：统一持有三层多存档、实时会话管理器、蓝图缓存与生命周期事务锁。
pub struct GameRuntime {
    /// 三层本地多存档存储句柄。
    save_store: SaveStore,
    /// 实时全游戏会话管理器。
    session: Arc<GameSessionManager>,
    /// 蓝图扁平目录缓存。
    blueprint_cache: Arc<BlueprintCache>,
    /// 串行化建档加载、读档、删档、删快照与关闭会话的异步生命周期锁。
    lifecycle_lock: AsyncMutex<()>,
}

impl std::fmt::Debug for GameRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameRuntime")
            .field("saves_dir", &self.save_store.dir())
            .finish_non_exhaustive()
    }
}

impl GameRuntime {
    /// 以指定存档目录初始化游戏运行时门面。
    pub fn new(saves_dir: PathBuf) -> Self {
        let save_store = SaveStore::new(saves_dir);
        let session = Arc::new(GameSessionManager::new(save_store.clone()));
        Self {
            save_store,
            session,
            blueprint_cache: Arc::new(BlueprintCache::default()),
            lifecycle_lock: AsyncMutex::new(()),
        }
    }

    /// 返回共享的三层多存档存储句柄。
    pub fn save_store(&self) -> SaveStore {
        self.save_store.clone()
    }

    /// 返回实时会话管理器引用。
    pub fn session(&self) -> &GameSessionManager {
        &self.session
    }

    /// 返回蓝图目录缓存引用。
    pub fn blueprint_cache(&self) -> &BlueprintCache {
        &self.blueprint_cache
    }

    /// 列出全部本地游戏存档摘要（按最后保存时间倒序）。
    pub async fn list_saves(&self) -> Result<Vec<GameSaveSummary>, GameRuntimeError> {
        let store = self.save_store.clone();
        tokio::task::spawn_blocking(move || store.list())
            .await
            .map_err(|err| GameRuntimeError::Storage(format!("扫描存档任务异常中断：{err}")))?
            .map_err(Into::into)
    }

    /// 读取指定存档详情及其全部第二层时间线快照（整档 fail-closed）。
    pub async fn get_save_detail(
        &self,
        save_id: String,
    ) -> Result<GameSaveDetail, GameRuntimeError> {
        let store = self.save_store.clone();
        tokio::task::spawn_blocking(move || store.get_detail(&save_id))
            .await
            .map_err(|err| GameRuntimeError::Storage(format!("读取存档详情任务异常中断：{err}")))?
            .map_err(Into::into)
    }

    /// 创建包含全部地区的新本地存档，并可选立即加载进入活跃会话。
    pub async fn create_save(
        &self,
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
        let _lifecycle_guard = if load {
            Some(self.lifecycle_lock.lock().await)
        } else {
            None
        };

        let store = self.save_store.clone();
        let cache = Arc::clone(&self.blueprint_cache);
        let loaded = tokio::task::spawn_blocking(move || {
            let mut regions = BTreeMap::new();
            let mut histories = BTreeMap::new();
            let mut active_zones = BTreeMap::new();

            for region_def in CATALOG.regions() {
                let rid = region_def.id;
                let seed_mode = per_region_seed.get(&rid).copied().unwrap_or(default_seed);
                let save = match seed_mode {
                    SaveSeedMode::Blank => RegionSave::new_blank_region(rid),
                    SaveSeedMode::Blueprint => {
                        if !builtin_blueprints_dir.is_dir() {
                            return Err(GameRuntimeError::NotFound(
                                "未找到内置蓝图目录".to_string(),
                            ));
                        }
                        cache
                            .load_region_seed(rid, &builtin_blueprints_dir)
                            .map_err(GameRuntimeError::Storage)?
                    }
                };

                let default_zone = save
                    .ordered_bases()
                    .ok()
                    .and_then(|list| list.first().map(|(b, _)| b.zone.to_string()))
                    .unwrap_or_else(|| region_def.bases[0].zone.to_string());

                active_zones.insert(rid, default_zone);
                regions.insert(rid, save);
                histories.insert(rid, RegionHistory::default());
            }

            let draft = SnapshotDraft {
                session_id: None,
                state_rev: 0,
                kind: SaveSnapshotKind::Manual,
                label: Some("初始建档".to_string()),
                active_region,
                active_zones,
                regions,
                histories,
                tick: 0,
            };
            store
                .create_save(name, draft)
                .map_err(GameRuntimeError::from)
        })
        .await
        .map_err(|err| GameRuntimeError::Storage(format!("创建存档任务异常中断：{err}")))??;

        let slot = loaded.slot.clone();
        let snapshot = loaded.snapshot.clone();
        let session = if load {
            let session_mgr = Arc::clone(&self.session);
            let snap =
                tokio::task::spawn_blocking(move || session_mgr.load_from_snapshot(loaded, paused))
                    .await
                    .map_err(|err| {
                        GameRuntimeError::Storage(format!("加载新存档任务异常中断：{err}"))
                    })?
                    .map_err(GameRuntimeError::Storage)?;
            Some(snap)
        } else {
            None
        };

        Ok(CreateSaveOutcome {
            slot,
            snapshot,
            session,
        })
    }

    /// 加载指定存档的最新快照（或历史快照）并激活实时会话（受生命周期锁保护）。
    pub async fn load_save(
        &self,
        save_id: String,
        snapshot_id: Option<String>,
        paused: bool,
    ) -> Result<SessionSnapshot, GameRuntimeError> {
        let _guard = self.lifecycle_lock.lock().await;
        let store = self.save_store.clone();
        let loaded =
            tokio::task::spawn_blocking(move || store.load(&save_id, snapshot_id.as_deref()))
                .await
                .map_err(|err| {
                    GameRuntimeError::Storage(format!("读取存档快照任务异常中断：{err}"))
                })?
                .map_err(GameRuntimeError::from)?;

        let session_mgr = Arc::clone(&self.session);
        tokio::task::spawn_blocking(move || session_mgr.load_from_snapshot(loaded, paused))
            .await
            .map_err(|err| GameRuntimeError::Storage(format!("激活游戏会话异常中断：{err}")))?
            .map_err(GameRuntimeError::InvalidInput)
    }

    /// 手动保存当前活跃会话，落盘后校验会话身份；若落盘期间已切换/关闭会话则返回 `Conflict`。
    pub async fn save_active_session(
        &self,
        label: Option<String>,
    ) -> Result<SaveSessionOutcome, GameRuntimeError> {
        let captured = self
            .session
            .capture_state()
            .map_err(GameRuntimeError::InvalidInput)?;
        let target_id = captured.save_id.clone().ok_or_else(|| {
            GameRuntimeError::InvalidInput("当前存档已不存在，无法保存".to_string())
        })?;

        let resolved_label = label
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| Some("手动保存".to_string()));

        let captured_session_id = captured.session_id.clone();
        let captured_state_rev = captured.state_rev;
        let draft = captured.into_draft(SaveSnapshotKind::Manual, resolved_label);

        let store = self.save_store.clone();
        let saved = tokio::task::spawn_blocking(move || store.append_snapshot(&target_id, draft))
            .await
            .map_err(|err| GameRuntimeError::Storage(format!("落盘保存任务异常中断：{err}")))?
            .map_err(GameRuntimeError::from)?;

        let Some(commit) = self.session.mark_saved(
            &captured_session_id,
            captured_state_rev,
            saved.loaded.slot.id.clone(),
            saved.loaded.slot.name.clone(),
            saved.loaded.snapshot.id.clone(),
            saved.became_latest,
        ) else {
            return Err(GameRuntimeError::Conflict(
                "保存落盘期间游戏会话已切换或关闭，请确认当前会话状态".to_string(),
            ));
        };

        Ok(SaveSessionOutcome {
            session_id: captured_session_id,
            slot: saved.loaded.slot,
            snapshot: saved.loaded.snapshot,
            became_latest: saved.became_latest,
            state_rev: commit.state_rev,
            saved_rev: commit.saved_rev,
            dirty: commit.dirty,
        })
    }

    /// 重命名已有第一层存档槽位并同步刷新活跃会话展示名。
    pub async fn rename_save(
        &self,
        save_id: String,
        new_name: String,
    ) -> Result<SaveSlotMeta, GameRuntimeError> {
        let store = self.save_store.clone();
        let id_for_io = save_id.clone();
        let slot = tokio::task::spawn_blocking(move || store.rename(&id_for_io, &new_name))
            .await
            .map_err(|err| GameRuntimeError::Storage(format!("重命名存档任务异常中断：{err}")))?
            .map_err(GameRuntimeError::from)?;

        self.session.sync_save_name(&save_id, &slot.name);
        Ok(slot)
    }

    /// 原子校验非活跃状态并删除整个第一层存档目录（与 `load_save` 共用生命周期锁，杜绝 TOCTOU）。
    pub async fn delete_save(&self, save_id: String) -> Result<(), GameRuntimeError> {
        let _guard = self.lifecycle_lock.lock().await;
        if self.session.is_active_save(&save_id) {
            return Err(GameRuntimeError::InvalidInput(
                "当前正在游玩该存档，请先退出当前会话后再删除".to_string(),
            ));
        }

        let store = self.save_store.clone();
        tokio::task::spawn_blocking(move || store.delete_save(&save_id))
            .await
            .map_err(|err| GameRuntimeError::Storage(format!("删除存档任务异常中断：{err}")))?
            .map_err(GameRuntimeError::from)
    }

    /// 删除指定存档内的单条第二层快照（受生命周期锁保护）。
    pub async fn delete_snapshot(
        &self,
        save_id: String,
        snapshot_id: String,
    ) -> Result<(), GameRuntimeError> {
        let _guard = self.lifecycle_lock.lock().await;
        let store = self.save_store.clone();
        tokio::task::spawn_blocking(move || store.delete_snapshot(&save_id, &snapshot_id))
            .await
            .map_err(|err| GameRuntimeError::Storage(format!("删除快照任务异常中断：{err}")))?
            .map_err(GameRuntimeError::from)
    }

    /// 关闭当前活跃游戏会话（受生命周期锁保护）。
    pub async fn close_session(&self) {
        let _guard = self.lifecycle_lock.lock().await;
        self.session.close();
    }
}
