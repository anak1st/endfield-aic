//! HTTP 路由装配模块。

pub mod blueprints;
pub mod catalog;

use std::sync::Arc;

use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

use crate::AppState;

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
        .route("/api/health", get(health))
        .route("/api/catalog", get(catalog::get_catalog))
        .route("/api/blueprints", get(blueprints::list_blueprints))
        .route(
            "/api/blueprints/{region}",
            get(blueprints::get_region_blueprint),
        )
}
