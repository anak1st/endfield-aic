//! `aic-server` 集成测试共用辅助：RAII 临时目录、合成内置蓝图与 HTTP JSON 请求封装。

#![allow(dead_code)]

use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;

static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

/// 测试用临时目录守卫：离开作用域（含断言失败 panic）时自动清理整个目录。
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// 创建带唯一后缀的空临时目录。
    pub fn new(tag: &str) -> Self {
        let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "aic-server-test-{tag}-{}-{seq}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        fs::create_dir_all(&path).expect("创建临时测试目录失败");
        Self { path }
    }

    /// 返回目录拥有的 `PathBuf` 拷贝（用于传入接收所有权的构造器）。
    pub fn to_path_buf(&self) -> PathBuf {
        self.path.clone()
    }
}

impl Deref for TempDir {
    type Target = Path;

    fn deref(&self) -> &Self::Target {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// 构造一张合法的自包含四号谷地枢纽区合成内置蓝图 JSON（含建议核心、标签与图标）。
pub fn sample_valley_hub_blueprint_json() -> Value {
    json!({
        "placement": {
            "buildings": [
                { "id": "b0", "kind": "refining_unit", "pos": [2, 2] }
            ]
        },
        "info": {
            "name": "枢纽区合成测试蓝图",
            "icon": { "building": "refining_unit" },
            "tags": ["四号谷地", "合成测试"]
        },
        "requirements": {
            "intended": { "region": "valley_iv", "zone": "hub" },
            "core": { "kind": "protocol_core", "pos": [12, 12] }
        }
    })
}

/// 构造一张合法的自包含武陵城合成内置蓝图 JSON（含建议核心、标签与物品图标）。
pub fn sample_wuling_city_blueprint_json() -> Value {
    json!({
        "placement": {
            "buildings": [
                { "id": "b0", "kind": "refining_unit", "pos": [2, 2] }
            ]
        },
        "info": {
            "name": "武陵城合成测试蓝图",
            "icon": { "item": "battery_wuling_sc" },
            "tags": ["武陵", "合成测试"]
        },
        "requirements": {
            "intended": { "region": "wuling", "zone": "city" },
            "core": { "kind": "protocol_core", "pos": [16, 16] }
        }
    })
}

/// 在指定根目录的 `blueprints/builtin/` 下写入自包含合成内置蓝图，彻底脱离仓库真实 `data/`。
pub fn seed_synthetic_builtin_blueprints(root: &Path) {
    let builtin_dir = root.join("blueprints/builtin");
    fs::create_dir_all(&builtin_dir).expect("创建临时内置蓝图目录失败");
    write_json_file(
        &builtin_dir.join("valley_iv_hub.json"),
        &sample_valley_hub_blueprint_json(),
    );
    write_json_file(
        &builtin_dir.join("wuling_city.json"),
        &sample_wuling_city_blueprint_json(),
    );
}

/// 将 JSON 序列化写入目标文件。
pub fn write_json_file(path: &Path, value: &Value) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("创建目标父目录失败");
    }
    let text = serde_json::to_string_pretty(value).expect("序列化测试 JSON 失败");
    fs::write(path, text).expect("写入测试 JSON 文件失败");
}

/// 向 Axum 路由发送单次 HTTP 请求并解析 JSON 响应体。
pub async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    let req_body = if let Some(payload) = body {
        builder = builder.header("content-type", "application/json");
        Body::from(payload.to_string())
    } else {
        Body::empty()
    };
    let resp = app
        .clone()
        .oneshot(builder.body(req_body).expect("构造测试请求失败"))
        .await
        .expect("路由调度失败");
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 16 * 1024 * 1024)
        .await
        .expect("读取响应体失败");
    let parsed: Value = serde_json::from_slice(&bytes).expect("响应体应为合法 JSON");
    (status, parsed)
}
