//! 应用存活探针与桌面宿主生命周期接口（`/api/health`、`/api/app/*`）。

use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::extract::State;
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
pub async fn health() -> Json<impl Serialize> {
    Json(HealthResponse { status: "ok" })
}

/// 宿主能力声明响应。
#[derive(Debug, Serialize)]
struct HostCapabilitiesResponse {
    /// 当前服务是否允许结束宿主应用进程。
    can_quit: bool,
}

/// `GET /api/app/capabilities`：声明前端能否在页面内结束整个应用。
pub async fn app_capabilities(State(state): State<Arc<AppState>>) -> Json<impl Serialize> {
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
pub async fn quit_app(
    State(state): State<Arc<AppState>>,
) -> Result<Json<impl Serialize>, ApiError> {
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
