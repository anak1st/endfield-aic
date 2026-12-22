//! 随包内置数据状态查询与覆盖恢复 HTTP 接口。

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Deserialize;

use crate::AppState;
use crate::bundled_data::{
    BundledDataStatus, RestoreDataResponse, inspect_bundled_status, restore_bundled_scopes,
};
use crate::error::ApiError;

/// 覆盖恢复请求体。
#[derive(Debug, Default, Deserialize)]
pub struct RestoreDataRequest {
    /// 指定恢复的作用域列表；为空时恢复全部可用作用域。
    #[serde(default)]
    pub scopes: Vec<String>,
}

/// `GET /api/data/status`：查询随包资源可用状态与各作用域文件数。
pub async fn get_data_status(
    State(state): State<Arc<AppState>>,
) -> Result<Json<BundledDataStatus>, ApiError> {
    let _guard = state.builtin_data_lock.lock().await;
    let task_state = Arc::clone(&state);
    let status = tokio::task::spawn_blocking(move || {
        inspect_bundled_status(task_state.distinct_bundled_dir())
    })
    .await
    .map_err(|err| ApiError::Internal(format!("查询数据状态任务异常中断：{err}")))?;

    Ok(Json(status))
}

/// `POST /api/data/restore`：直接将随包内置数据覆盖写入 `data_dir` 并清空缓存；若直读源目录则仅刷新缓存。
pub async fn restore_bundled_data(
    State(state): State<Arc<AppState>>,
    payload: Option<Json<RestoreDataRequest>>,
) -> Result<Json<RestoreDataResponse>, ApiError> {
    let requested_scopes = payload.map(|p| p.0.scopes).unwrap_or_default();

    let _guard = state.builtin_data_lock.lock().await;
    let task_state = Arc::clone(&state);
    let response = tokio::task::spawn_blocking(move || {
        let response = restore_bundled_scopes(
            task_state.distinct_bundled_dir(),
            &task_state.data_dir,
            &requested_scopes,
        )?;
        task_state.blueprint_cache().clear();
        Ok::<RestoreDataResponse, ApiError>(response)
    })
    .await
    .map_err(|err| ApiError::Internal(format!("覆盖恢复任务异常中断：{err}")))??;

    Ok(Json(response))
}
