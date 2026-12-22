//! 双来源平铺蓝图管理 HTTP 接口（`builtin` 只读 + `user` 可读写）。

use std::sync::Arc;

use aic_blueprint::Blueprint;
use aic_game::{BlueprintDetail, BlueprintSource, BlueprintSummary};
use axum::Json;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::error::ApiError;

/// `POST /api/blueprints/user` 保存用户蓝图请求体。
#[derive(Debug, Deserialize)]
pub struct SaveUserBlueprintRequest {
    /// 可选目标文件 ID（省略时按时间戳自动生成；覆盖已有用户蓝图时传入原 ID）。
    #[serde(default)]
    pub id: Option<String>,
    /// 完整蓝图文档。
    pub blueprint: Blueprint,
}

/// `DELETE /api/blueprints/user/{id}` 响应体。
#[derive(Debug, Serialize)]
pub struct DeleteBlueprintResponse {
    /// 已删除的用户蓝图标识。
    pub deleted_id: String,
}

/// `GET /api/blueprints`：平铺列出 `blueprints/builtin/` 与 `blueprints/user/` 下的全部蓝图摘要。
pub async fn list_blueprints(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<BlueprintSummary>>, ApiError> {
    let _guard = state.builtin_data_lock.lock().await;
    let task_state = Arc::clone(&state);
    let list = tokio::task::spawn_blocking(move || -> Result<Vec<BlueprintSummary>, ApiError> {
        let builtin = task_state
            .blueprint_cache()
            .list_source(
                BlueprintSource::Builtin,
                &task_state.builtin_blueprints_dir(),
            )
            .map_err(ApiError::Internal)?;
        let user = task_state
            .blueprint_cache()
            .list_source(BlueprintSource::User, &task_state.user_blueprints_dir())
            .map_err(ApiError::Internal)?;

        let mut merged = Vec::with_capacity(builtin.len() + user.len());
        merged.extend(user.iter().cloned());
        merged.extend(builtin.iter().cloned());
        Ok(merged)
    })
    .await
    .map_err(|err| ApiError::Internal(format!("蓝图扫描任务异常中断：{err}")))??;

    Ok(Json(list))
}

/// `GET /api/blueprints/{source}/{id}`：读取单张蓝图的完整结构与预览视图。
pub async fn get_blueprint_detail(
    State(state): State<Arc<AppState>>,
    Path((source_slug, id)): Path<(String, String)>,
) -> Result<Json<BlueprintDetail>, ApiError> {
    let source = BlueprintSource::from_slug(&source_slug)
        .ok_or_else(|| ApiError::BadRequest(format!("未知蓝图来源：{source_slug}")))?;

    let _guard = if source == BlueprintSource::Builtin {
        Some(state.builtin_data_lock.lock().await)
    } else {
        None
    };
    let task_state = Arc::clone(&state);
    let detail = tokio::task::spawn_blocking(move || -> Result<BlueprintDetail, ApiError> {
        let dir = match source {
            BlueprintSource::Builtin => task_state.builtin_blueprints_dir(),
            BlueprintSource::User => task_state.user_blueprints_dir(),
        };
        task_state
            .blueprint_cache()
            .load_detail(source, &dir, &id)
            .map_err(ApiError::from)
    })
    .await
    .map_err(|err| ApiError::Internal(format!("读取蓝图任务异常中断：{err}")))??;

    Ok(Json(detail))
}

/// `POST /api/blueprints/user`：校验并原子保存一张用户蓝图到 `blueprints/user/`。
pub async fn save_user_blueprint(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SaveUserBlueprintRequest>,
) -> Result<Json<BlueprintSummary>, ApiError> {
    let summary = tokio::task::spawn_blocking(move || -> Result<BlueprintSummary, ApiError> {
        state
            .blueprint_cache()
            .save_user_blueprint(&state.user_blueprints_dir(), req.id, req.blueprint)
            .map_err(ApiError::from)
    })
    .await
    .map_err(|err| ApiError::Internal(format!("保存用户蓝图任务异常中断：{err}")))??;

    Ok(Json(summary))
}

/// `DELETE /api/blueprints/user/{id}`：删除一张用户自建蓝图（内置蓝图只读不可删除）。
pub async fn delete_user_blueprint(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<DeleteBlueprintResponse>, ApiError> {
    let id_bg = id.clone();
    tokio::task::spawn_blocking(move || -> Result<(), ApiError> {
        state
            .blueprint_cache()
            .delete_user_blueprint(&state.user_blueprints_dir(), &id_bg)
            .map_err(ApiError::from)
    })
    .await
    .map_err(|err| ApiError::Internal(format!("删除用户蓝图任务异常中断：{err}")))??;

    Ok(Json(DeleteBlueprintResponse { deleted_id: id }))
}
