//! 串联存档存储与单人实时会话的运行时门面。
//!
//! 会改变活跃会话的保存、读档、创建、关闭、删除与重命名通过可等待的生命周期事务串行执行；
//! 列表与详情等纯读取由 `SaveStore` 的读写锁支持并发，不与写盘互斥成请求失败。
//! 保存、切档前保存与退出前保存都使用同一套流程，不存在落盘后按版本号回写的分支。

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use aic_data::{CATALOG, RegionId};
use aic_sim::RegionSave;
use serde::Deserialize;
use thiserror::Error;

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

/// 游戏运行时门面的领域错误分类（由调用层按需映射为 HTTP 状态码或 CLI 错误）。
#[derive(Debug, Error)]
pub enum GameRuntimeError {
    /// 请求参数不合法或违反业务保护约束（如删除活跃存档、删除唯一快照）。
    #[error("{0}")]
    InvalidInput(String),
    /// 目标资源不存在（存档、快照或内置蓝图目录缺失）。
    #[error("{0}")]
    NotFound(String),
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

/// 单人游戏运行时门面：统一持有本地多存档、实时会话管理器与蓝图缓存。
pub struct GameRuntime {
    /// 本地多存档存储句柄。
    save_store: SaveStore,
    /// 实时全游戏会话管理器。
    session: Arc<GameSessionManager>,
    /// 蓝图扁平目录缓存。
    blueprint_cache: Arc<BlueprintCache>,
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
        }
    }

    /// 返回共享的本地多存档存储句柄。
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

    /// 读取指定存档详情及其全部时间线保存列表（整档 fail-closed）。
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
    ///
    /// 如果当前已有会话且要求立即加载，会先在同一个生命周期事务内保存当前会话，再切到新存档。
    pub async fn create_save(
        &self,
        params: CreateSaveParams,
    ) -> Result<CreateSaveOutcome, GameRuntimeError> {
        let _transaction = self.session.begin_archive_transaction().await;
        let CreateSaveParams {
            name,
            active_region,
            default_seed,
            per_region_seed,
            builtin_blueprints_dir,
            load,
            paused,
        } = params;

        if load && self.session.has_active_session() {
            self.save_current_session("切换前保存").await?;
        }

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

    /// 加载指定存档的最新一份存档（或指定历史快照）并激活实时会话。
    ///
    /// 切档前一定先保存当前会话；保存失败则留在原会话，不执行加载。
    pub async fn load_save(
        &self,
        save_id: String,
        snapshot_id: Option<String>,
        paused: bool,
    ) -> Result<SessionSnapshot, GameRuntimeError> {
        let _transaction = self.session.begin_archive_transaction().await;

        // 在切档前保存之前先确定目标，避免“切换前保存”恰好成为同一存档的新最新一份。
        let target_id = match snapshot_id {
            Some(id) => Some(id),
            None => {
                let store = self.save_store.clone();
                let detail_save_id = save_id.clone();
                tokio::task::spawn_blocking(move || {
                    store
                        .get_detail(&detail_save_id)
                        .map(|detail| detail.snapshots.first().map(|snapshot| snapshot.id.clone()))
                })
                .await
                .map_err(|err| {
                    GameRuntimeError::Storage(format!("读取存档详情任务异常中断：{err}"))
                })?
                .map_err(GameRuntimeError::from)?
            }
        };

        if self.session.has_active_session() {
            self.save_current_session("切换前保存").await?;
        }

        let store = self.save_store.clone();
        let loaded =
            tokio::task::spawn_blocking(move || store.load(&save_id, target_id.as_deref()))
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

    /// 手动保存当前活跃会话。
    pub async fn save_active_session(
        &self,
        label: Option<String>,
    ) -> Result<SaveSessionOutcome, GameRuntimeError> {
        let _transaction = self.session.begin_archive_transaction().await;
        let resolved_label = label
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| Some("手动保存".to_string()));
        let (session_id, loaded) = self
            .save_current_session(resolved_label.as_deref().unwrap_or("手动保存"))
            .await?;
        Ok(SaveSessionOutcome {
            session_id,
            slot: loaded.slot,
            snapshot: loaded.snapshot,
        })
    }

    /// 调用方必须已经持有生命周期事务。捕获当前会话并追加快照；成功后不按版本号回写任何状态。
    async fn save_current_session(
        &self,
        label: &str,
    ) -> Result<(String, crate::saves::LoadedSnapshot), GameRuntimeError> {
        let captured = self
            .session
            .capture_state()
            .map_err(GameRuntimeError::InvalidInput)?;
        let session_id = captured.session_id.clone();
        let target_id = captured.save_id.clone().ok_or_else(|| {
            GameRuntimeError::InvalidInput("当前存档已不存在，无法保存".to_string())
        })?;
        let draft = captured.into_draft(SaveSnapshotKind::Manual, Some(label.to_string()));
        let store = self.save_store.clone();
        let loaded = tokio::task::spawn_blocking(move || store.append_snapshot(&target_id, draft))
            .await
            .map_err(|err| GameRuntimeError::Storage(format!("落盘保存任务异常中断：{err}")))?
            .map_err(GameRuntimeError::from)?;
        Ok((session_id, loaded))
    }

    /// 重命名已有存档槽位并同步刷新活跃会话展示名。
    pub async fn rename_save(
        &self,
        save_id: String,
        new_name: String,
    ) -> Result<SaveSlotMeta, GameRuntimeError> {
        let _transaction = self.session.begin_archive_transaction().await;
        let store = self.save_store.clone();
        let id_for_io = save_id.clone();
        let slot = tokio::task::spawn_blocking(move || store.rename(&id_for_io, &new_name))
            .await
            .map_err(|err| GameRuntimeError::Storage(format!("重命名存档任务异常中断：{err}")))?
            .map_err(GameRuntimeError::from)?;

        self.session.sync_save_name(&save_id, &slot.name);
        Ok(slot)
    }

    /// 删除非活跃的整个存档槽位。
    pub async fn delete_save(&self, save_id: String) -> Result<(), GameRuntimeError> {
        let _transaction = self.session.begin_archive_transaction().await;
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

    /// 删除指定存档内的任意一条快照；活跃存档也可以删，但至少保留一条。
    pub async fn delete_snapshot(
        &self,
        save_id: String,
        snapshot_id: String,
    ) -> Result<(), GameRuntimeError> {
        let _transaction = self.session.begin_archive_transaction().await;
        let store = self.save_store.clone();
        tokio::task::spawn_blocking(move || store.delete_snapshot(&save_id, &snapshot_id))
            .await
            .map_err(|err| GameRuntimeError::Storage(format!("删除快照任务异常中断：{err}")))?
            .map_err(GameRuntimeError::from)
    }

    /// 退出当前活跃会话：一定先保存成功，失败则留在会话里；没有活跃会话时是空操作。
    pub async fn close_session(&self) -> Result<(), GameRuntimeError> {
        let _transaction = self.session.begin_archive_transaction().await;
        if self.session.has_active_session() {
            self.save_current_session("退出前保存").await?;
        }
        self.session.close();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// 生命周期事务进行期间：列表与详情仍可读取，保存请求排队等待而不是立即失败。
    #[tokio::test]
    async fn archive_reads_run_during_transaction_and_lifecycle_waits() {
        let dir = std::env::temp_dir().join(format!(
            "aic-game-transaction-{}-{}",
            std::process::id(),
            crate::saves::current_unix_ms()
        ));
        std::fs::create_dir_all(&dir).expect("创建测试目录失败");
        let runtime = GameRuntime::new(dir.join("saves"));

        let created = runtime
            .create_save(CreateSaveParams {
                name: "并发测试档".to_string(),
                active_region: RegionId::ValleyIv,
                default_seed: SaveSeedMode::Blank,
                per_region_seed: BTreeMap::new(),
                builtin_blueprints_dir: dir.join("blueprints/builtin"),
                load: true,
                paused: true,
            })
            .await
            .expect("创建并加载测试存档失败");
        let save_id = created.slot.id;

        // 模拟一个正在进行中的生命周期事务（如读档或保存的落盘阶段）。
        let transaction = runtime.session().begin_archive_transaction().await;

        let listed = tokio::time::timeout(Duration::from_millis(500), runtime.list_saves())
            .await
            .expect("列表读取不应等待生命周期事务结束")
            .expect("生命周期事务期间列表读取应成功");
        assert_eq!(listed.len(), 1, "应能读取到已创建的存档");

        let detail = tokio::time::timeout(
            Duration::from_millis(500),
            runtime.get_save_detail(save_id.clone()),
        )
        .await
        .expect("详情读取不应等待生命周期事务结束")
        .expect("生命周期事务期间详情读取应成功");
        assert_eq!(detail.snapshots.len(), 1, "应能读取到初始快照");

        // 写事务在互斥锁上排队等待，而不是收到冲突错误。
        assert!(
            tokio::time::timeout(
                Duration::from_millis(80),
                runtime.save_active_session(Some("排队保存".to_string())),
            )
            .await
            .is_err(),
            "生命周期事务进行中，保存请求应处于等待状态"
        );

        drop(transaction);
        let saved = runtime
            .save_active_session(Some("排队保存".to_string()))
            .await
            .expect("释放事务后排队语义下的保存应成功");
        assert_eq!(saved.slot.id, save_id);
        runtime.close_session().await.expect("关闭会话失败");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
