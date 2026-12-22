//! `aic-server` 单人本地 HTTP 与 WebSocket 传输服务壳。
//!
//! 负责暴露蓝图、产线规划、多存档、实时游戏会话与随包数据恢复接口，并可选托管前端静态产物；
//! 实时会话状态、多存档读写与历史桶聚合等游戏领域逻辑位于 `aic-game`。

pub mod bundled_data;
pub mod config;
pub mod error;
pub mod routes;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use aic_game::{BlueprintCache, GameRuntime};
use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, Method, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use tokio::sync::{Mutex, Notify};
use tower_http::compression::CompressionLayer;
use tower_http::cors::{AllowHeaders, AllowOrigin, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::error::ApiError;

/// 服务端共享配置态。
pub struct AppState {
    /// 可读写数据根目录（内置蓝图位于 `<data_dir>/blueprints/builtin/`，用户蓝图位于 `<data_dir>/blueprints/user/`，存档位于 `<data_dir>/saves/`）。
    pub data_dir: PathBuf,
    /// 可选的随包只读默认资源目录（打包桌面端等环境用于恢复覆盖本地默认数据）。
    pub bundled_dir: Option<PathBuf>,
    /// 单人游戏运行时门面（统一持有多存档、实时会话与蓝图缓存）。
    pub game: GameRuntime,
    /// 可选的宿主退出信号：存在时允许通过接口结束宿主应用，并在保存会话后唤醒。
    quit_signal: Option<Arc<Notify>>,
    /// 串行化随包内置数据的覆盖恢复与读取，避免恢复期间扫描到写入中的目录。
    pub builtin_data_lock: Mutex<()>,
    /// 串行化应用级本地配置文件的读写。
    config_lock: Mutex<()>,
}

impl fmt::Debug for AppState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppState")
            .field("data_dir", &self.data_dir)
            .field("bundled_dir", &self.bundled_dir)
            .field("game", &self.game)
            .field("can_quit_app", &self.can_quit_app())
            .finish()
    }
}

impl AppState {
    /// 以指定数据目录初始化共享服务态（不含独立随包资源目录）。
    pub fn new(data_dir: PathBuf) -> Self {
        Self::with_bundled_dir(data_dir, None)
    }

    /// 以指定数据目录与可选随包资源目录初始化共享服务态。
    pub fn with_bundled_dir(data_dir: PathBuf, bundled_dir: Option<PathBuf>) -> Self {
        let game = GameRuntime::new(data_dir.join("saves"));
        Self {
            data_dir,
            bundled_dir,
            game,
            quit_signal: None,
            builtin_data_lock: Mutex::new(()),
            config_lock: Mutex::new(()),
        }
    }

    /// 绑定宿主退出信号；绑定后本进程才允许响应「结束游戏」请求。
    pub fn with_quit_signal(mut self, signal: Arc<Notify>) -> Self {
        self.quit_signal = Some(signal);
        self
    }

    /// 当前服务是否允许结束宿主应用（纯前端浏览器模式为 `false`）。
    pub fn can_quit_app(&self) -> bool {
        self.quit_signal.is_some()
    }

    /// 获取宿主退出信号；仅在允许结束应用的模式下存在。
    pub fn quit_signal(&self) -> Option<Arc<Notify>> {
        self.quit_signal.clone()
    }

    /// 返回数据目录下的蓝图总目录路径。
    pub fn blueprints_dir(&self) -> PathBuf {
        self.data_dir.join("blueprints")
    }

    /// 返回内置蓝图目录路径（`<data_dir>/blueprints/builtin`）。
    pub fn builtin_blueprints_dir(&self) -> PathBuf {
        self.blueprints_dir().join("builtin")
    }

    /// 返回用户蓝图目录路径（`<data_dir>/blueprints/user`）。
    pub fn user_blueprints_dir(&self) -> PathBuf {
        self.blueprints_dir().join("user")
    }

    /// 返回本地多存档目录路径（`<data_dir>/saves`）。
    pub fn saves_dir(&self) -> PathBuf {
        self.data_dir.join("saves")
    }

    /// 返回应用级本地配置文件路径（`<data_dir>/config.json`）。
    pub fn config_path(&self) -> PathBuf {
        self.data_dir.join("config.json")
    }

    /// 返回蓝图目录缓存引用。
    pub fn blueprint_cache(&self) -> &BlueprintCache {
        self.game.blueprint_cache()
    }

    /// 当配置了有效且不同于 `data_dir` 的随包资源目录时返回其路径，避免开发态自我覆盖。
    pub fn distinct_bundled_dir(&self) -> Option<&Path> {
        let bundled = self.bundled_dir.as_deref()?;
        if !bundled.is_dir() || bundled_data::same_dir(bundled, &self.data_dir) {
            return None;
        }
        Some(bundled)
    }
}

/// 仅放行本机回环地址与 Tauri 桌面来源，防止任意外部网页跨域访问本地服务。
fn is_allowed_local_origin(origin: &HeaderValue) -> bool {
    let Ok(text) = origin.to_str() else {
        return false;
    };
    let lower = text.to_ascii_lowercase();
    let Some(rest) = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))
        .or_else(|| lower.strip_prefix("tauri://"))
    else {
        return false;
    };
    let host = if let Some(after_bracket) = rest.strip_prefix('[') {
        after_bracket.split(']').next().unwrap_or("")
    } else {
        rest.split([':', '/']).next().unwrap_or("")
    };
    matches!(host, "localhost" | "127.0.0.1" | "::1" | "tauri.localhost")
}

/// 构建带本机跨域保护与请求日志中间件的纯 API Axum 路由。
pub fn build_router(state: AppState) -> Router {
    build_router_with_web(state, None)
}

/// 拦截非本机来源的跨站 WebSocket 握手与状态变更请求（防止外部网页通过表单 POST 或 WS 操控本地服务）。
async fn verify_local_origin(req: Request, next: Next) -> Response {
    let is_mutation = !matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    let is_ws_upgrade = req
        .headers()
        .get(header::UPGRADE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("websocket"))
        || req.uri().path() == "/api/session/ws";

    if (is_mutation || is_ws_upgrade)
        && let Some(origin) = req.headers().get(header::ORIGIN)
        && !is_allowed_local_origin(origin)
    {
        return ApiError::Forbidden("拒绝来自非本机域的跨站请求".to_string()).into_response();
    }

    next.run(req).await
}

/// 构建完整 Axum 路由；若提供前端构建产物目录，则同时托管静态文件并启用 SPA 回退。
pub fn build_router_with_web(state: AppState, web_dir: Option<PathBuf>) -> Router {
    let shared = Arc::new(state);
    let mut router = Router::new().nest("/api", routes::api_router().with_state(shared));
    if let Some(dir) = web_dir {
        let index_file = dir.join("index.html");
        let serve = ServeDir::new(dir).fallback(ServeFile::new(index_file));
        router = router.fallback_service(serve);
    }
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(|origin, _| {
            is_allowed_local_origin(origin)
        }))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(AllowHeaders::mirror_request());
    router
        .layer(middleware::from_fn(verify_local_origin))
        .layer(CompressionLayer::new())
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::is_allowed_local_origin;

    /// 校验本机 Origin 判定仅放行回环地址与 Tauri 桌面来源。
    #[test]
    fn allowed_local_origin_accepts_loopback_and_rejects_external_hosts() {
        for allowed in [
            "http://localhost:5173",
            "http://127.0.0.1:3000",
            "http://[::1]:8080",
            "https://localhost",
            "tauri://localhost",
            "http://tauri.localhost",
        ] {
            let header = HeaderValue::from_str(allowed).expect("合法 HeaderValue");
            assert!(is_allowed_local_origin(&header), "应放行 {allowed}");
        }

        for rejected in [
            "https://attacker.example",
            "http://localhost.attacker.example",
            "http://192.168.1.10:5173",
            "file:///tmp/index.html",
        ] {
            let header = HeaderValue::from_str(rejected).expect("合法 HeaderValue");
            assert!(!is_allowed_local_origin(&header), "应拦截 {rejected}");
        }
    }
}
