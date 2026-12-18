//! `aic-server` 单人本地 HTTP 与 WebSocket 传输服务壳。
//!
//! 负责暴露蓝图、产线规划、多存档、实时游戏会话与随包数据恢复接口，并可选托管前端静态产物；
//! 实时会话状态、多存档读写与历史桶聚合等游戏领域逻辑位于 `aic-game`。

pub mod config;
pub mod error;
pub mod routes;

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use aic_game::{BlueprintCache, GameRuntime};
use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, Method, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use tokio::sync::{Mutex, Notify, RwLock};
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
    /// 协调随包内置数据的覆盖恢复与读取，避免扫描蓝图时读到写入中的集合。
    pub builtin_data_lock: RwLock<()>,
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
            builtin_data_lock: RwLock::new(()),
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
        if !bundled.is_dir() {
            return None;
        }
        let same_path = match (fs::canonicalize(bundled), fs::canonicalize(&self.data_dir)) {
            (Ok(a), Ok(b)) => a == b,
            _ => bundled == self.data_dir,
        };
        if same_path { None } else { Some(bundled) }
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
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::Duration;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use serde_json::Value;
    use tokio::sync::Notify;
    use tower::ServiceExt;

    use super::{AppState, build_router, build_router_with_web};

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
    }

    async fn get_json(uri: &str) -> (StatusCode, Value) {
        let app = build_router(AppState::new(workspace_root().join("data")));
        let resp = app
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .body(Body::empty())
                    .expect("构造测试请求失败"),
            )
            .await
            .expect("路由调度失败");
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), 16 * 1024 * 1024)
            .await
            .expect("读取响应体失败");
        let json: Value = serde_json::from_slice(&bytes).expect("响应体应为合法 JSON");
        (status, json)
    }

    async fn request_json(app: axum::Router, method: &str, uri: &str) -> (StatusCode, Value) {
        let resp = app
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .body(Body::empty())
                    .expect("构造测试请求失败"),
            )
            .await
            .expect("路由调度失败");
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), 16 * 1024 * 1024)
            .await
            .expect("读取响应体失败");
        let json: Value = serde_json::from_slice(&bytes).expect("响应体应为合法 JSON");
        (status, json)
    }

    /// 校验蓝图接口可列出扁平条目并读取完整详情。
    #[tokio::test]
    async fn blueprints_endpoints_list_flat_entries_and_load_detail() {
        let (status, list) = get_json("/api/blueprints").await;
        assert_eq!(status, StatusCode::OK, "蓝图平铺摘要列表应返回 200");
        let entries = list.as_array().expect("蓝图列表应为数组");
        assert_eq!(entries.len(), 7, "应扫描到全部 7 张内置扁平蓝图");
        assert!(
            entries
                .iter()
                .all(|e| e["source"] == "builtin" && e["valid"] == true),
            "全部内置蓝图应标为 builtin 且结构合法"
        );

        let valley_hub = entries
            .iter()
            .find(|e| e["id"] == "valley_iv_hub")
            .expect("应包含四号谷地枢纽区内置蓝图");
        assert_eq!(valley_hub["has_core_suggestion"], true);
        assert!(
            valley_hub["info"]["tags"]
                .as_array()
                .is_some_and(|tags| tags.iter().any(|t| t == "四号谷地")),
            "地区应作为 tag 收录在 info.tags 中"
        );

        let (status, detail) = get_json("/api/blueprints/builtin/valley_iv_hub").await;
        assert_eq!(status, StatusCode::OK, "单张蓝图详情接口应返回 200");
        assert_eq!(detail["source"], "builtin");
        assert_eq!(detail["id"], "valley_iv_hub");
        assert!(
            detail["blueprint"]["requirements"]["core"].is_object(),
            "四号谷地枢纽区协议核心应位于 requirements.core 建议区"
        );
        assert!(
            detail["validation"]["issues"]
                .as_array()
                .is_some_and(|issues| issues.iter().all(|issue| issue["severity"] != "error")),
            "在建议基地下的参考校验应无阻塞错误"
        );

        let (bad_status, _) = get_json("/api/blueprints/unknown_source/valley_iv_hub").await;
        assert_eq!(
            bad_status,
            StatusCode::BAD_REQUEST,
            "未知蓝图来源应返回 400"
        );
    }

    /// 校验未知 API 路径返回 JSON 错误而非页面 HTML。
    #[tokio::test]
    async fn unknown_api_endpoint_returns_json_error() {
        let (status, body) = get_json("/api/unknown").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "未知接口应返回 404");
        assert!(
            body["error"]
                .as_str()
                .is_some_and(|msg| msg.contains("接口")),
            "未知接口应返回中文 JSON 错误体"
        );
    }

    /// 校验纯 Web 模式声明不可退出并拒绝退出请求。
    #[tokio::test]
    async fn pure_web_mode_declares_quit_unavailable_and_rejects_it() {
        let app = build_router(AppState::new(workspace_root().join("data")));
        let (status, capabilities) =
            request_json(app.clone(), "GET", "/api/app/capabilities").await;
        assert_eq!(status, StatusCode::OK, "能力接口应返回 200");
        assert_eq!(
            capabilities["can_quit"], false,
            "纯前端模式应声明不能结束应用"
        );

        let (status, body) = request_json(app, "POST", "/api/app/quit").await;
        assert_eq!(
            status,
            StatusCode::FORBIDDEN,
            "纯前端模式直接请求退出接口应返回 403"
        );
        assert!(
            body["error"]
                .as_str()
                .is_some_and(|msg| msg.contains("浏览器模式")),
            "拒绝退出应给出纯前端模式的中文原因"
        );
    }

    /// 校验宿主模式声明可退出，并在响应后通知关闭。
    #[tokio::test]
    async fn host_mode_declares_quit_available_and_notifies_after_response() {
        let quit_signal = Arc::new(Notify::new());
        let app = build_router(
            AppState::new(workspace_root().join("data")).with_quit_signal(quit_signal.clone()),
        );
        let (status, capabilities) =
            request_json(app.clone(), "GET", "/api/app/capabilities").await;
        assert_eq!(status, StatusCode::OK, "能力接口应返回 200");
        assert_eq!(capabilities["can_quit"], true, "宿主模式应声明允许退出");

        let (status, body) = request_json(app, "POST", "/api/app/quit").await;
        assert_eq!(status, StatusCode::OK, "宿主模式退出请求应返回 200");
        assert_eq!(body["closing"], true, "应确认宿主已接管退出");
        tokio::time::timeout(Duration::from_millis(500), quit_signal.notified())
            .await
            .expect("保存关闭会话后应唤醒宿主退出信号");
    }

    /// 校验前端静态回退只服务页面路由，不吞掉 API 错误。
    #[tokio::test]
    async fn static_fallback_serves_index_without_swallowing_api_errors() {
        let dir = std::env::temp_dir().join(format!(
            "aic-server-static-{}-{}",
            std::process::id(),
            line!()
        ));
        fs::create_dir_all(&dir).expect("创建临时静态目录失败");
        fs::write(dir.join("index.html"), "<html>index-ok</html>").expect("写入 index.html 失败");

        let app = build_router_with_web(
            AppState::new(workspace_root().join("data")),
            Some(dir.clone()),
        );
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/deep/link")
                    .body(Body::empty())
                    .expect("构造测试请求失败"),
            )
            .await
            .expect("路由调度失败");
        assert_eq!(
            resp.status(),
            StatusCode::OK,
            "未知前端路径应回退到 index.html 并返回 200"
        );
        let bytes = to_bytes(resp.into_body(), 1024 * 1024)
            .await
            .expect("读取响应体失败");
        assert!(
            String::from_utf8_lossy(&bytes).contains("index-ok"),
            "回退响应应为 index.html 内容"
        );

        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/api/unknown")
                    .body(Body::empty())
                    .expect("构造测试请求失败"),
            )
            .await
            .expect("路由调度失败");
        assert_eq!(
            resp.status(),
            StatusCode::NOT_FOUND,
            "未知接口不应被静态回退吞掉"
        );

        fs::remove_dir_all(&dir).ok();
    }

    /// 校验损坏的用户蓝图被隔离，其余用户蓝图增删改查正常。
    #[tokio::test]
    async fn corrupt_blueprint_file_is_isolated_and_user_crud_works() {
        let dir = std::env::temp_dir().join(format!(
            "aic-server-isolate-{}-{}",
            std::process::id(),
            line!()
        ));
        let builtin_dst = dir.join("blueprints/builtin");
        let user_dst = dir.join("blueprints/user");
        fs::create_dir_all(&builtin_dst).expect("创建临时内置目录失败");
        fs::create_dir_all(&user_dst).expect("创建临时用户目录失败");

        let src_city = workspace_root().join("data/blueprints/builtin/wuling_city.json");
        fs::copy(&src_city, builtin_dst.join("wuling_city.json")).expect("复制蓝图失败");
        fs::write(builtin_dst.join("broken_bp.json"), "{ invalid json").expect("写入损坏文件失败");

        let app = build_router(AppState::new(dir.clone()));

        // 保存一张自定义用户蓝图（不绑定地区，仅带标签）
        let save_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/blueprints/user")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "id": "my_module",
                            "blueprint": {
                                "placement": {
                                    "buildings": [
                                        { "id": "b0", "kind": "refining_unit", "pos": [0, 0] }
                                    ]
                                },
                                "info": {
                                    "name": "通用精炼模块",
                                    "tags": ["通用", "精炼"]
                                }
                            }
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(save_resp.status(), StatusCode::OK);

        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/blueprints")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), 16 * 1024 * 1024).await.unwrap();
        let entries: Value = serde_json::from_slice(&bytes).unwrap();
        let arr = entries.as_array().unwrap();
        assert_eq!(
            arr.len(),
            3,
            "应返回 1 张用户蓝图 + 1 张健康内置 + 1 张降级损坏内置"
        );

        let broken = arr.iter().find(|r| r["id"] == "broken_bp").unwrap();
        assert_eq!(broken["valid"], false);
        assert!(broken["error"].as_str().is_some());

        let custom = arr.iter().find(|r| r["id"] == "my_module").unwrap();
        assert_eq!(custom["source"], "user");
        assert_eq!(custom["valid"], true);

        // 删除用户蓝图
        let del_resp = app
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri("/api/blueprints/user/my_module")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del_resp.status(), StatusCode::OK);
        assert!(!user_dst.join("my_module.json").exists());

        fs::remove_dir_all(&dir).ok();
    }

    /// 校验规划接口返回图树并拒绝空目标。
    #[tokio::test]
    async fn plan_endpoint_returns_graph_trees_and_rejects_empty_targets() {
        let app = build_router(AppState::new(workspace_root().join("data")));

        let ok_body = serde_json::json!({
            "region": "wuling",
            "targets": [{ "item": "battery_wuling_sc", "rate_per_min": 6.0 }]
        });
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/plan")
                    .header("content-type", "application/json")
                    .body(Body::from(ok_body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "合法规划请求应返回 200");
        let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await.unwrap();
        let result: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(result["region"].as_str(), Some("wuling"));
        assert!(
            result["graph"]["nodes"]
                .as_array()
                .is_some_and(|n| !n.is_empty()),
            "规划结果应包含非空依赖图节点"
        );
        assert!(
            result["tree_roots"]
                .as_array()
                .is_some_and(|t| !t.is_empty()),
            "规划结果应包含非空多树视图根节点"
        );

        let bad_body = serde_json::json!({
            "region": "wuling",
            "targets": []
        });
        let bad_resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/plan")
                    .header("content-type", "application/json")
                    .body(Body::from(bad_body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            bad_resp.status(),
            StatusCode::BAD_REQUEST,
            "空目标规划请求应返回 400"
        );
    }

    /// 校验内置数据状态查询与覆盖恢复不改动用户文件。
    #[tokio::test]
    async fn bundled_data_status_and_restore_overwrite_builtin_without_touching_user_files() {
        let base = std::env::temp_dir().join(format!(
            "aic-server-restore-{}-{}",
            std::process::id(),
            line!()
        ));
        let bundled = base.join("bundled");
        let data = base.join("data");
        let bundled_builtin = bundled.join("blueprints/builtin");
        let data_builtin = data.join("blueprints/builtin");
        let user_dir = data.join("blueprints/user");

        fs::create_dir_all(&bundled_builtin).unwrap();
        fs::create_dir_all(&data_builtin).unwrap();
        fs::create_dir_all(&user_dir).unwrap();

        let src_city = workspace_root().join("data/blueprints/builtin/wuling_city.json");
        fs::copy(&src_city, bundled_builtin.join("wuling_city.json")).unwrap();
        // 模拟本地被用户修改/旧版本覆盖的内置蓝图与额外的用户自建蓝图
        fs::write(data_builtin.join("wuling_city.json"), "{ invalid json").unwrap();
        fs::write(user_dir.join("my_custom.json"), "{\"placement\":{}}").unwrap();

        let app = build_router(AppState::with_bundled_dir(data.clone(), Some(bundled)));

        let status_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/data/status")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(status_resp.status(), StatusCode::OK);
        let status_json: Value = serde_json::from_slice(
            &to_bytes(status_resp.into_body(), 1024 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(status_json["has_bundled_source"], true);
        assert_eq!(status_json["scopes"][0]["id"], "blueprints");
        assert_eq!(status_json["scopes"][0]["file_count"], 1);

        let restore_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/data/restore")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"scopes":["blueprints"]}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(restore_resp.status(), StatusCode::OK);
        let restore_json: Value = serde_json::from_slice(
            &to_bytes(restore_resp.into_body(), 1024 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(restore_json["files_written"], 1);
        assert_eq!(restore_json["direct_source"], false);

        // 未配置随包源时也应直接返回 200（仅清空缓存，不报错）
        let direct_app = build_router(AppState::new(data.clone()));
        let direct_resp = direct_app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/data/restore")
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(direct_resp.status(), StatusCode::OK);
        let direct_json: Value = serde_json::from_slice(
            &to_bytes(direct_resp.into_body(), 1024 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(direct_json["direct_source"], true);
        assert_eq!(direct_json["files_written"], 0);

        // 恢复后应能正常读取蓝图，且自带 builtin 来源和图标；用户目录文件完好保留
        let list_resp = app
            .oneshot(
                Request::builder()
                    .uri("/api/blueprints")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(list_resp.status(), StatusCode::OK);
        let list_json: Value = serde_json::from_slice(
            &to_bytes(list_resp.into_body(), 4 * 1024 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        let entries = list_json.as_array().unwrap();
        let city = entries
            .iter()
            .find(|e| e["id"] == "wuling_city")
            .expect("应恢复内置武陵城蓝图");
        assert_eq!(city["valid"], true);
        assert_eq!(city["source"], "builtin");
        assert!(city["info"]["icon"].is_object());
        assert!(user_dir.join("my_custom.json").is_file());

        fs::remove_dir_all(&base).ok();
    }

    /// 校验配置接口返回默认值并持久化到配置文件。
    #[tokio::test]
    async fn config_endpoint_defaults_and_persists_to_config_json() {
        let dir = std::env::temp_dir().join(format!(
            "aic-server-config-{}-{}",
            std::process::id(),
            line!()
        ));
        fs::create_dir_all(&dir).expect("创建临时配置目录失败");
        let app = build_router(AppState::new(dir.clone()));

        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/config")
                    .body(Body::empty())
                    .expect("构造配置读取请求失败"),
            )
            .await
            .expect("路由调度失败");
        assert_eq!(resp.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &to_bytes(resp.into_body(), 1024 * 1024)
                .await
                .expect("读取响应体失败"),
        )
        .expect("配置响应应为合法 JSON");
        assert_eq!(body["render_fps"], 60, "缺少配置文件时应返回默认帧率");

        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/api/config")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"render_fps":120}"#))
                    .expect("构造配置写入请求失败"),
            )
            .await
            .expect("路由调度失败");
        assert_eq!(resp.status(), StatusCode::OK);
        let saved: Value = serde_json::from_str(
            &fs::read_to_string(dir.join("config.json")).expect("应写入 config.json"),
        )
        .expect("config.json 应为合法 JSON");
        assert_eq!(saved["render_fps"], 120);

        let resp = app
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/api/config")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"render_fps":45}"#))
                    .expect("构造非法配置请求失败"),
            )
            .await
            .expect("路由调度失败");
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let unchanged: Value = serde_json::from_str(
            &fs::read_to_string(dir.join("config.json")).expect("已有配置应保留"),
        )
        .expect("config.json 应为合法 JSON");
        assert_eq!(unchanged["render_fps"], 120, "非法配置不应覆盖已有值");

        fs::remove_dir_all(&dir).ok();
    }
}
