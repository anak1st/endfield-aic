//! HTTP 路由装配模块。

pub mod blueprints;
pub mod data;
pub mod plan;
pub mod saves;
pub mod session;

use std::sync::Arc;

use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;

use crate::AppState;
use crate::error::ApiError;

/// 服务健康检查响应。
#[derive(Debug, Serialize)]
struct HealthResponse {
    /// 服务状态标记。
    status: &'static str,
}

/// `GET /api/health`：基础存活探针。
async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

/// 组装全部 `/api/*` 路由表。
pub fn api_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health))
        .route("/blueprints", get(blueprints::list_blueprints))
        .route("/blueprints/user", post(blueprints::save_user_blueprint))
        .route(
            "/blueprints/user/{id}",
            axum::routing::delete(blueprints::delete_user_blueprint),
        )
        .route(
            "/blueprints/{source}/{id}",
            get(blueprints::get_blueprint_detail),
        )
        .route("/data/status", get(data::get_data_status))
        .route("/data/restore", post(data::restore_bundled_data))
        .route("/plan", post(plan::run_plan))
        .route("/saves", get(saves::list_saves).post(saves::create_save))
        .route(
            "/saves/{id}",
            get(saves::get_save)
                .patch(saves::rename_save)
                .delete(saves::delete_save),
        )
        .route(
            "/saves/{id}/snapshots/{snapshot_id}",
            axum::routing::delete(saves::delete_snapshot),
        )
        .route("/session/load", post(session::load_session))
        .route("/session/save", post(session::save_session))
        .route("/session/close", post(session::close_session))
        .route("/session/ws", get(session::session_ws))
        .fallback(unknown_endpoint)
}

/// 未匹配的路径统一返回中文 JSON 错误。
async fn unknown_endpoint() -> ApiError {
    ApiError::NotFound("接口不存在".to_string())
}
