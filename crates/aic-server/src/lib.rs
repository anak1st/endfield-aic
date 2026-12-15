//! `aic-server` 本地 HTTP 接口服务库。
//!
//! 负责暴露蓝图存档、产线规划与随包默认数据恢复接口，并可选托管前端静态产物；
//! 不持有游戏静态目录，也不参与前端渲染。

pub mod cache;
pub mod error;
pub mod history;
pub mod routes;
pub mod saves;
pub mod session;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::http::{HeaderValue, Method};
use tower_http::compression::CompressionLayer;
use tower_http::cors::{AllowHeaders, AllowOrigin, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::cache::BlueprintCache;
use crate::saves::SaveStore;
use crate::session::GameSessionManager;

/// 服务端共享配置态。
#[derive(Debug)]
pub struct AppState {
    /// 可读写数据根目录（内置蓝图位于 `<data_dir>/blueprints/builtin/`，用户蓝图位于 `<data_dir>/blueprints/user/`，存档位于 `<data_dir>/saves/`）。
    pub data_dir: PathBuf,
    /// 可选的随包只读默认资源目录（打包桌面端等环境用于恢复覆盖本地默认数据）。
    pub bundled_dir: Option<PathBuf>,
    /// 按目录修改指纹缓存的蓝图装配与校验结果。
    pub blueprint_cache: BlueprintCache,
    /// 实时游戏会话管理器（维护当前活跃世界、2Hz 推演任务与 WebSocket 帧广播）。
    pub session: GameSessionManager,
}

impl AppState {
    /// 以指定数据目录初始化共享服务态（不含独立随包资源目录）。
    pub fn new(data_dir: PathBuf) -> Self {
        Self::with_bundled_dir(data_dir, None)
    }

    /// 以指定数据目录与可选随包资源目录初始化共享服务态。
    pub fn with_bundled_dir(data_dir: PathBuf, bundled_dir: Option<PathBuf>) -> Self {
        let save_store = SaveStore::new(data_dir.join("saves"));
        Self {
            data_dir,
            bundled_dir,
            blueprint_cache: BlueprintCache::default(),
            session: GameSessionManager::new(save_store),
        }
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

    /// 构造绑定当前数据目录的本地多存档读写器。
    pub fn save_store(&self) -> SaveStore {
        SaveStore::new(self.saves_dir())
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
        .layer(CompressionLayer::new())
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use serde_json::Value;
    use tower::ServiceExt;

    use super::{AppState, build_router, build_router_with_web};

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
    }

    async fn get_json(uri: &str) -> (StatusCode, Value) {
        let app = build_router(AppState::new(workspace_root()));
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

    #[tokio::test]
    async fn blueprints_endpoints_load_both_regions_and_reject_unknown() {
        let (status, list) = get_json("/api/blueprints").await;
        assert_eq!(status, StatusCode::OK, "蓝图摘要列表应返回 200");
        let regions = list.as_array().expect("蓝图列表应为数组");
        assert_eq!(regions.len(), 2, "应扫描到四号谷地与武陵两套地区蓝图");

        let (status, wuling) = get_json("/api/blueprints/wuling").await;
        assert_eq!(status, StatusCode::OK, "武陵蓝图接口应返回 200");
        assert_eq!(wuling["save"]["region"].as_str(), Some("wuling"));
        assert_eq!(
            wuling["ordered_zones"].as_array().map(Vec::len),
            Some(3),
            "武陵应返回 3 座有序基地"
        );
        assert!(
            wuling["validations"]
                .as_array()
                .expect("校验报告应为数组")
                .iter()
                .all(|r| r["errors"].as_array().is_some_and(Vec::is_empty)),
            "武陵内置蓝图静态校验应全部无阻塞错误"
        );

        let (bad_status, _) = get_json("/api/blueprints/unknown_region").await;
        assert_eq!(
            bad_status,
            StatusCode::BAD_REQUEST,
            "未知地区标识应返回 400"
        );
    }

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

    #[tokio::test]
    async fn static_fallback_serves_index_without_swallowing_api_errors() {
        let dir = std::env::temp_dir().join(format!(
            "aic-server-static-{}-{}",
            std::process::id(),
            line!()
        ));
        fs::create_dir_all(&dir).expect("创建临时静态目录失败");
        fs::write(dir.join("index.html"), "<html>index-ok</html>").expect("写入 index.html 失败");

        let app = build_router_with_web(AppState::new(workspace_root()), Some(dir.clone()));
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

    #[tokio::test]
    async fn corrupt_region_is_isolated_in_list_endpoint_and_rev_is_stable() {
        let dir = std::env::temp_dir().join(format!(
            "aic-server-isolate-{}-{}",
            std::process::id(),
            line!()
        ));
        let wuling_src = workspace_root().join("blueprints/builtin/wuling");
        let wuling_dst = dir.join("blueprints/builtin/wuling");
        let valley_dst = dir.join("blueprints/builtin/valley_iv");
        fs::create_dir_all(&wuling_dst).expect("创建临时武陵目录失败");
        fs::create_dir_all(&valley_dst).expect("创建临时谷地目录失败");
        for entry in fs::read_dir(&wuling_src).expect("读取武陵蓝图失败") {
            let entry = entry.expect("读取目录项失败");
            if entry.path().extension().and_then(|s| s.to_str()) == Some("json") {
                fs::copy(entry.path(), wuling_dst.join(entry.file_name())).expect("复制蓝图失败");
            }
        }
        // 故意在四号谷地写入损坏 JSON
        fs::write(valley_dst.join("hub.json"), "{ invalid json").expect("写入损坏文件失败");

        let app = build_router(AppState::new(dir.clone()));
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
        assert_eq!(
            resp.status(),
            StatusCode::OK,
            "单区损坏时 /api/blueprints 仍应返回 200 并隔离错误"
        );
        let bytes = to_bytes(resp.into_body(), 16 * 1024 * 1024).await.unwrap();
        let list: Value = serde_json::from_slice(&bytes).unwrap();
        let regions = list.as_array().unwrap();
        assert_eq!(regions.len(), 2);

        let valley = regions
            .iter()
            .find(|r| r["region"] == "valley_iv")
            .expect("应保留降级的四号谷地条目");
        assert_eq!(valley["valid"], false);
        assert!(
            valley["error"].as_str().is_some(),
            "降级地区应附带中文错误原因"
        );

        let wuling = regions
            .iter()
            .find(|r| r["region"] == "wuling")
            .expect("健康的武陵地区应正常返回");
        assert_eq!(wuling["valid"], true);
        let rev1 = wuling["layout_rev"].as_str().expect("应返回 layout_rev");

        // 第二次请求命中缓存且 layout_rev 保持不变
        let resp2 = app
            .oneshot(
                Request::builder()
                    .uri("/api/blueprints/wuling")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp2.status(), StatusCode::OK);
        let bytes2 = to_bytes(resp2.into_body(), 16 * 1024 * 1024).await.unwrap();
        let body2: Value = serde_json::from_slice(&bytes2).unwrap();
        assert_eq!(body2["layout_rev"].as_str(), Some(rev1));

        fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn plan_endpoint_returns_graph_trees_and_rejects_empty_targets() {
        let app = build_router(AppState::new(workspace_root()));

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

    #[tokio::test]
    async fn bundled_data_status_and_restore_overwrite_builtin_without_touching_user_files() {
        let base = std::env::temp_dir().join(format!(
            "aic-server-restore-{}-{}",
            std::process::id(),
            line!()
        ));
        let bundled = base.join("bundled");
        let data = base.join("data");
        let bundled_wuling = bundled.join("blueprints/builtin/wuling");
        let data_wuling = data.join("blueprints/builtin/wuling");
        let user_dir = data.join("blueprints/user");

        fs::create_dir_all(&bundled_wuling).unwrap();
        fs::create_dir_all(&data_wuling).unwrap();
        fs::create_dir_all(&user_dir).unwrap();

        let src_city = workspace_root().join("blueprints/builtin/wuling/city.json");
        fs::copy(&src_city, bundled_wuling.join("city.json")).unwrap();
        // 模拟本地被用户修改/旧版本覆盖的内置蓝图与额外的用户自建蓝图
        fs::write(data_wuling.join("city.json"), "{ invalid json").unwrap();
        fs::write(user_dir.join("my_custom.json"), "{\"keep\":true}").unwrap();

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
        let wuling = list_json.as_array().unwrap().first().unwrap();
        assert_eq!(wuling["valid"], true);
        assert_eq!(wuling["bases"][0]["source"], "builtin");
        assert!(wuling["bases"][0]["info"]["icon"].is_object());
        assert!(user_dir.join("my_custom.json").is_file());

        fs::remove_dir_all(&base).ok();
    }
}
