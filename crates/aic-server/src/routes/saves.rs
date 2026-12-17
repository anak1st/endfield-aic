//! 本地多存档管理 HTTP 接口（`/api/saves`）。

use std::collections::BTreeMap;
use std::sync::Arc;

use aic_data::RegionId;
use aic_game::{
    CreateSaveParams, GameSaveDetail, GameSaveSummary, SaveSeedMode, SaveSlotMeta, SessionSnapshot,
    SnapshotMeta,
};
use axum::Json;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::error::ApiError;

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

/// `GET /api/saves`：列出本地全部第一层游戏存档槽位摘要（按最后保存时间倒序）。
pub async fn list_saves(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<GameSaveSummary>>, ApiError> {
    let list = state.game.list_saves().await?;
    Ok(Json(list))
}

/// `GET /api/saves/{id}`：读取指定存档槽位元信息及其全部第二层时间线快照列表。
pub async fn get_save(
    State(state): State<Arc<AppState>>,
    Path(save_id): Path<String>,
) -> Result<Json<GameSaveDetail>, ApiError> {
    let detail = state.game.get_save_detail(save_id).await?;
    Ok(Json(detail))
}

/// `POST /api/saves`：创建包含全部地区的新游戏存档，并可选立即加载进入会话。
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

    let _read_guard = state.builtin_data_lock.read().await;
    let outcome = state
        .game
        .create_save(CreateSaveParams {
            name,
            active_region,
            default_seed: req.seed,
            per_region_seed,
            builtin_blueprints_dir: state.builtin_blueprints_dir(),
            load: req.load,
            paused: req.paused,
        })
        .await?;

    Ok(Json(CreateSaveResponse {
        slot: outcome.slot,
        snapshot: outcome.snapshot,
        session: outcome.session,
    }))
}

/// `PATCH /api/saves/{id}`：重命名已有第一层游戏存档槽位。
pub async fn rename_save(
    State(state): State<Arc<AppState>>,
    Path(save_id): Path<String>,
    Json(req): Json<RenameSaveRequest>,
) -> Result<Json<SaveSlotMeta>, ApiError> {
    let slot = state.game.rename_save(save_id, req.name).await?;
    Ok(Json(slot))
}

/// `DELETE /api/saves/{id}`：删除整个第一层存档目录；禁止删除当前正在游玩的活跃存档。
pub async fn delete_save(
    State(state): State<Arc<AppState>>,
    Path(save_id): Path<String>,
) -> Result<Json<DeleteSaveResponse>, ApiError> {
    state.game.delete_save(save_id.clone()).await?;
    Ok(Json(DeleteSaveResponse {
        deleted_id: save_id,
    }))
}

/// `DELETE /api/saves/{id}/snapshots/{snapshot_id}`：删除某存档内的单条第二层时间线保存记录。
pub async fn delete_snapshot(
    State(state): State<Arc<AppState>>,
    Path((save_id, snapshot_id)): Path<(String, String)>,
) -> Result<Json<DeleteSnapshotResponse>, ApiError> {
    state
        .game
        .delete_snapshot(save_id.clone(), snapshot_id.clone())
        .await?;
    Ok(Json(DeleteSnapshotResponse {
        save_id,
        deleted_snapshot_id: snapshot_id,
    }))
}
