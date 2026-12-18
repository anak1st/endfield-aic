//! 应用级本地配置接口（`<data_dir>/config.json`）。

use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use crate::AppState;
use crate::config::AppConfig;
use crate::error::ApiError;

/// `GET /api/config`：读取应用级本地配置（文件不存在时为默认值）。
pub async fn get_config(State(state): State<Arc<AppState>>) -> Json<AppConfig> {
    let _guard = state.config_lock.lock().await;
    Json(AppConfig::load_or_default(&state.config_path()))
}

/// `PUT /api/config`：校验并原子写入应用级本地配置。
pub async fn update_config(
    State(state): State<Arc<AppState>>,
    Json(config): Json<AppConfig>,
) -> Result<Json<AppConfig>, ApiError> {
    config.validate().map_err(ApiError::BadRequest)?;
    let _guard = state.config_lock.lock().await;
    config
        .save(&state.config_path())
        .map_err(ApiError::Internal)?;
    Ok(Json(config))
}
