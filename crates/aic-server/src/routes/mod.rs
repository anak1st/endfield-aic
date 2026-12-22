//! HTTP 路由装配模块。

pub mod app;
pub mod blueprints;
pub mod config;
pub mod data;
pub mod plan;
pub mod saves;
pub mod session;

use std::sync::Arc;

use axum::Router;
use axum::routing::{delete, get, post};

use crate::AppState;
use crate::error::ApiError;

/// 组装全部 `/api/*` 路由表。
pub fn api_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(app::health))
        .route("/app/capabilities", get(app::app_capabilities))
        .route("/app/quit", post(app::quit_app))
        .route(
            "/config",
            get(config::get_config).put(config::update_config),
        )
        .route("/blueprints", get(blueprints::list_blueprints))
        .route("/blueprints/user", post(blueprints::save_user_blueprint))
        .route(
            "/blueprints/user/{id}",
            delete(blueprints::delete_user_blueprint),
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
            delete(saves::delete_snapshot),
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
