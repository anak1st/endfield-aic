//! HTTP 路由装配模块。

pub mod blueprints;
pub mod data;
pub mod plan;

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
        .route(
            "/blueprints/{region}",
            get(blueprints::get_region_blueprint),
        )
        .route("/data/status", get(data::get_data_status))
        .route("/data/restore", post(data::restore_bundled_data))
        .route("/plan", post(plan::run_plan))
        .fallback(unknown_endpoint)
}

/// 未匹配的路径统一返回中文 JSON 错误。
async fn unknown_endpoint() -> ApiError {
    ApiError::NotFound("接口不存在".to_string())
}
