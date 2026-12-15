//! 本地三层多存档管理 HTTP 接口（`/api/saves`）。

use std::collections::BTreeMap;
use std::sync::Arc;

use aic_data::{CATALOG, RegionId};
use aic_sim::RegionSave;
use axum::Json;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::error::ApiError;
use crate::history::RegionHistory;
use crate::saves::{GameSaveDetail, GameSaveSummary, SaveSlotMeta, SaveStoreError, SnapshotMeta};
use crate::session::SessionSnapshot;

/// 新建存档时单个地区的初始化来源。
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SaveSeedMode {
    /// 空白地区（每座基地居中预置协议核心或次级核心，矿产默认按地区上限开启）。
    #[default]
    Blank,
    /// 从该地区内置蓝图目录装配初始工厂与启动要求。
    Blueprint,
}

/// `POST /api/saves` 请求体：创建一份涵盖全游戏全部地区的新本地存档。
#[derive(Debug, Deserialize)]
pub struct CreateSaveRequest {
    /// 存档展示名称（为空时自动生成默认名）。
    #[serde(default)]
    pub name: String,
    /// 初始打开的地区（默认 `valley_iv` 四号谷地）。
    #[serde(default)]
    pub active_region: Option<String>,
    /// 所有地区的默认初始化模式（默认 `blank`）。
    #[serde(default)]
    pub seed: SaveSeedMode,
    /// 可选：按地区分别覆写初始化模式（例如四号谷地用 `blueprint`、武陵用 `blank`）。
    #[serde(default)]
    pub region_seeds: BTreeMap<String, SaveSeedMode>,
    /// 创建后是否立即加载到活跃游戏会话（默认 `false`）。
    #[serde(default)]
    pub load: bool,
    /// 当 `load = true` 时，会话初始是否处于暂停态（默认 `false`）。
    #[serde(default)]
    pub paused: bool,
}

/// `POST /api/saves` 响应体。
#[derive(Debug, Serialize)]
pub struct CreateSaveResponse {
    /// 新建第一层存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 首条第二层初始快照元信息。
    pub snapshot: SnapshotMeta,
    /// 若请求指定 `load = true`，则附带已激活的整游会话快照。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionSnapshot>,
}

/// `PATCH /api/saves/{id}` 重命名请求体。
#[derive(Debug, Deserialize)]
pub struct RenameSaveRequest {
    /// 新的存档展示名称。
    pub name: String,
}

/// `DELETE /api/saves/{id}` 响应体。
#[derive(Debug, Serialize)]
pub struct DeleteSaveResponse {
    /// 已删除的第一层存档标识。
    pub deleted_id: String,
}

/// `DELETE /api/saves/{id}/snapshots/{snapshot_id}` 响应体。
#[derive(Debug, Serialize)]
pub struct DeleteSnapshotResponse {
    /// 所属存档标识。
    pub save_id: String,
    /// 已删除的第二层快照标识。
    pub deleted_snapshot_id: String,
}

/// 将存档存储层错误映射为统一 HTTP 状态码与中文提示。
pub(crate) fn map_store_error(err: SaveStoreError) -> ApiError {
    match err {
        SaveStoreError::InvalidInput(msg) => ApiError::BadRequest(msg),
        SaveStoreError::NotFound(msg) => ApiError::NotFound(msg),
        SaveStoreError::Storage(msg) => ApiError::Internal(msg),
    }
}

/// `GET /api/saves`：列出本地全部第一层游戏存档槽位摘要（按最后保存时间倒序）。
pub async fn list_saves(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<GameSaveSummary>>, ApiError> {
    let store = state.save_store();
    let list = tokio::task::spawn_blocking(move || store.list())
        .await
        .map_err(|err| ApiError::Internal(format!("扫描存档任务异常中断：{err}")))?
        .map_err(map_store_error)?;
    Ok(Json(list))
}

/// `GET /api/saves/{id}`：读取指定存档槽位元信息及其全部第二层时间线快照列表。
pub async fn get_save(
    State(state): State<Arc<AppState>>,
    Path(save_id): Path<String>,
) -> Result<Json<GameSaveDetail>, ApiError> {
    let store = state.save_store();
    let detail = tokio::task::spawn_blocking(move || store.get_detail(&save_id))
        .await
        .map_err(|err| ApiError::Internal(format!("读取存档详情任务异常中断：{err}")))?
        .map_err(map_store_error)?;
    Ok(Json(detail))
}

/// `POST /api/saves`：创建包含全部地区（四号谷地 + 武陵）的新游戏存档，并可选立即加载进入会话。
pub async fn create_save(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateSaveRequest>,
) -> Result<Json<CreateSaveResponse>, ApiError> {
    let active_region = match req.active_region.as_deref() {
        Some(slug) => RegionId::from_slug(slug)
            .ok_or_else(|| ApiError::BadRequest(format!("未知地区标识：{slug}")))?,
        None => RegionId::ValleyIv,
    };

    let mut per_region_seed = BTreeMap::new();
    for (slug, mode) in &req.region_seeds {
        let rid = RegionId::from_slug(slug)
            .ok_or_else(|| ApiError::BadRequest(format!("region_seeds 中存在未知地区：{slug}")))?;
        per_region_seed.insert(rid, *mode);
    }

    let trimmed_name = req.name.trim().to_string();
    let name = if trimmed_name.is_empty() {
        match req.seed {
            SaveSeedMode::Blank => "新建游戏存档".to_string(),
            SaveSeedMode::Blueprint => "蓝图开局存档".to_string(),
        }
    } else {
        trimmed_name
    };

    let state_bg = Arc::clone(&state);
    let default_seed = req.seed;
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
                    let dir = state_bg.builtin_blueprints_dir().join(rid.as_str());
                    if !dir.is_dir() {
                        return Err(ApiError::NotFound(format!(
                            "未找到地区 {} 的内置蓝图目录",
                            rid.as_str()
                        )));
                    }
                    let cached = state_bg
                        .blueprint_cache
                        .load_or_refresh(rid, &dir)
                        .map_err(ApiError::Internal)?;
                    cached.save.clone()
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

        let store = state_bg.save_store();
        store
            .create_save(
                name,
                active_region,
                active_zones,
                regions,
                histories,
                0,
                Some("初始建档".to_string()),
            )
            .map_err(map_store_error)
    })
    .await
    .map_err(|err| ApiError::Internal(format!("创建存档任务异常中断：{err}")))??;

    let slot = loaded.slot.clone();
    let snapshot = loaded.snapshot.clone();
    let session = if req.load {
        let state_load = Arc::clone(&state);
        let paused = req.paused;
        let snap = tokio::task::spawn_blocking(move || {
            state_load.session.load_from_snapshot(loaded, paused)
        })
        .await
        .map_err(|err| ApiError::Internal(format!("加载新存档任务异常中断：{err}")))?
        .map_err(ApiError::Internal)?;
        Some(snap)
    } else {
        None
    };

    Ok(Json(CreateSaveResponse {
        slot,
        snapshot,
        session,
    }))
}

/// `PATCH /api/saves/{id}`：重命名已有第一层游戏存档槽位。
pub async fn rename_save(
    State(state): State<Arc<AppState>>,
    Path(save_id): Path<String>,
    Json(req): Json<RenameSaveRequest>,
) -> Result<Json<SaveSlotMeta>, ApiError> {
    let store = state.save_store();
    let id_for_io = save_id.clone();
    let name_for_io = req.name.clone();
    let slot = tokio::task::spawn_blocking(move || store.rename(&id_for_io, &name_for_io))
        .await
        .map_err(|err| ApiError::Internal(format!("重命名存档任务异常中断：{err}")))?
        .map_err(map_store_error)?;

    state.session.sync_save_name(&save_id, &slot.name);
    Ok(Json(slot))
}

/// `DELETE /api/saves/{id}`：删除整个第一层存档目录；若当前会话正关联该存档则解绑但不强杀游玩。
pub async fn delete_save(
    State(state): State<Arc<AppState>>,
    Path(save_id): Path<String>,
) -> Result<Json<DeleteSaveResponse>, ApiError> {
    let store = state.save_store();
    let id_for_io = save_id.clone();
    tokio::task::spawn_blocking(move || store.delete_save(&id_for_io))
        .await
        .map_err(|err| ApiError::Internal(format!("删除存档任务异常中断：{err}")))?
        .map_err(map_store_error)?;

    state.session.detach_if_save(&save_id);
    Ok(Json(DeleteSaveResponse {
        deleted_id: save_id,
    }))
}

/// `DELETE /api/saves/{id}/snapshots/{snapshot_id}`：删除某存档内的单条第二层时间线保存记录。
pub async fn delete_snapshot(
    State(state): State<Arc<AppState>>,
    Path((save_id, snapshot_id)): Path<(String, String)>,
) -> Result<Json<DeleteSnapshotResponse>, ApiError> {
    let store = state.save_store();
    let sid = save_id.clone();
    let snap_id = snapshot_id.clone();
    tokio::task::spawn_blocking(move || store.delete_snapshot(&sid, &snap_id))
        .await
        .map_err(|err| ApiError::Internal(format!("删除快照任务异常中断：{err}")))?
        .map_err(map_store_error)?;

    Ok(Json(DeleteSnapshotResponse {
        save_id,
        deleted_snapshot_id: snapshot_id,
    }))
}
