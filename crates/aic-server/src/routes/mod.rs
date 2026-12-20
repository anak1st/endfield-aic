//! HTTP 路由装配模块。

pub mod blueprints;
pub mod config;
pub mod data;
pub mod plan;
pub mod saves;
pub mod session;

use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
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

/// 宿主能力声明响应。
#[derive(Debug, Serialize)]
struct HostCapabilitiesResponse {
    /// 当前服务是否允许结束宿主应用进程。
    can_quit: bool,
}

/// `GET /api/app/capabilities`：声明前端能否在页面内结束整个应用。
async fn app_capabilities(State(state): State<Arc<AppState>>) -> Json<HostCapabilitiesResponse> {
    Json(HostCapabilitiesResponse {
        can_quit: state.can_quit_app(),
    })
}

/// 应用退出请求响应。
#[derive(Debug, Serialize)]
struct QuitAppResponse {
    /// 宿主已接受退出请求（保存成功后才会返回）。
    closing: bool,
}

/// `POST /api/app/quit`：仅在宿主模式可用；先保存并关闭会话，再通知宿主优雅停机。
async fn quit_app(State(state): State<Arc<AppState>>) -> Result<Json<QuitAppResponse>, ApiError> {
    let Some(signal) = state.quit_signal() else {
        return Err(ApiError::Forbidden(
            "当前为纯前端浏览器模式，不能在页面内结束应用；请直接关闭页面".to_string(),
        ));
    };
    state.game.close_session().await?;
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(60)).await;
        signal.notify_one();
    });
    Ok(Json(QuitAppResponse { closing: true }))
}

/// 组装全部 `/api/*` 路由表。
pub fn api_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health))
        .route("/app/capabilities", get(app_capabilities))
        .route("/app/quit", post(quit_app))
        .route(
            "/config",
            get(config::get_config).put(config::update_config),
        )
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
        .route("/session/report", get(session::production_report))
        .route("/session/close", post(session::close_session))
        .route("/session/ws", get(session::session_ws))
        .fallback(unknown_endpoint)
}

/// 未匹配的路径统一返回中文 JSON 错误。
async fn unknown_endpoint() -> ApiError {
    ApiError::NotFound("接口不存在".to_string())
}
