//! `aic-server` 薄领域接口服务库。
//!
//! 仅向上层客户端暴露蓝图装配存档（`aic-blueprint` / `RegionSave`）及静态校验报告
//! （`ValidationReport`），不持有静态目录、图片贴图与前端视图渲染状态。

pub mod error;
pub mod routes;

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use tower_http::compression::CompressionLayer;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

/// 服务端共享配置态。
#[derive(Debug, Clone)]
pub struct AppState {
    /// 可读写数据根目录（内部蓝图默认位于 `<data_dir>/blueprints/<region>/`）。
    pub data_dir: PathBuf,
}

impl AppState {
    /// 返回数据目录下的蓝图子目录路径。
    pub fn blueprints_dir(&self) -> PathBuf {
        self.data_dir.join("blueprints")
    }
}

/// 构建带跨域与请求日志中间件的纯 API Axum 路由。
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
    router
        .layer(CompressionLayer::new())
        .layer(CorsLayer::permissive())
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
        let app = build_router(AppState {
            data_dir: workspace_root(),
        });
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

        let app = build_router_with_web(
            AppState {
                data_dir: workspace_root(),
            },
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
}
