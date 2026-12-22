//! `aic-server` HTTP 接口集成测试：
//! 覆盖蓝图查询与用户 CRUD、规划接口、宿主退出能力、前端静态回退、随包数据恢复与本地配置持久化。
//! 全部用例使用自包含临时目录与合成蓝图，不依赖仓库 `data/`。

mod common;

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use aic_server::{AppState, build_router, build_router_with_web};
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use tokio::sync::Notify;
use tower::ServiceExt;

use common::{
    TempDir, sample_wuling_city_blueprint_json, seed_synthetic_builtin_blueprints, send_json,
    write_json_file,
};

/// 校验蓝图接口可列出扁平条目并读取完整详情，同时拒绝未知来源。
#[tokio::test]
async fn blueprints_endpoints_list_flat_entries_and_load_detail() {
    let dir = TempDir::new("bp-list");
    seed_synthetic_builtin_blueprints(&dir);
    let app = build_router(AppState::new(dir.to_path_buf()));

    let (status, list) = send_json(&app, Method::GET, "/api/blueprints", None).await;
    assert_eq!(status, StatusCode::OK, "蓝图平铺摘要列表应返回 200");
    let entries = list.as_array().expect("蓝图列表应为数组");
    assert_eq!(entries.len(), 2, "应扫描到全部 2 张合成内置蓝图");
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

    let (status, detail) = send_json(
        &app,
        Method::GET,
        "/api/blueprints/builtin/valley_iv_hub",
        None,
    )
    .await;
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

    let (bad_status, _) = send_json(
        &app,
        Method::GET,
        "/api/blueprints/unknown_source/valley_iv_hub",
        None,
    )
    .await;
    assert_eq!(
        bad_status,
        StatusCode::BAD_REQUEST,
        "未知蓝图来源应返回 400"
    );
}

/// 校验未知 API 路径返回 JSON 错误而非页面 HTML。
#[tokio::test]
async fn unknown_api_endpoint_returns_json_error() {
    let dir = TempDir::new("unknown-api");
    let app = build_router(AppState::new(dir.to_path_buf()));

    let (status, body) = send_json(&app, Method::GET, "/api/unknown", None).await;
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
    let dir = TempDir::new("pure-web-quit");
    let app = build_router(AppState::new(dir.to_path_buf()));

    let (status, capabilities) = send_json(&app, Method::GET, "/api/app/capabilities", None).await;
    assert_eq!(status, StatusCode::OK, "能力接口应返回 200");
    assert_eq!(
        capabilities["can_quit"], false,
        "纯前端模式应声明不能结束应用"
    );

    let (status, body) = send_json(&app, Method::POST, "/api/app/quit", None).await;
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
    let dir = TempDir::new("host-quit");
    let quit_signal = Arc::new(Notify::new());
    let app = build_router(AppState::new(dir.to_path_buf()).with_quit_signal(quit_signal.clone()));

    let (status, capabilities) = send_json(&app, Method::GET, "/api/app/capabilities", None).await;
    assert_eq!(status, StatusCode::OK, "能力接口应返回 200");
    assert_eq!(capabilities["can_quit"], true, "宿主模式应声明允许退出");

    let (status, body) = send_json(&app, Method::POST, "/api/app/quit", None).await;
    assert_eq!(status, StatusCode::OK, "宿主模式退出请求应返回 200");
    assert_eq!(body["closing"], true, "应确认宿主已接管退出");
    tokio::time::timeout(Duration::from_millis(500), quit_signal.notified())
        .await
        .expect("保存关闭会话后应唤醒宿主退出信号");
}

/// 校验前端静态回退只服务页面路由，不吞掉 API 错误。
#[tokio::test]
async fn static_fallback_serves_index_without_swallowing_api_errors() {
    let base = TempDir::new("static-fallback");
    let data_dir = base.join("data");
    let web_dir = base.join("web");
    fs::create_dir_all(&data_dir).expect("创建临时数据目录失败");
    fs::create_dir_all(&web_dir).expect("创建临时静态目录失败");
    fs::write(web_dir.join("index.html"), "<html>index-ok</html>").expect("写入 index.html 失败");

    let app = build_router_with_web(AppState::new(data_dir), Some(web_dir));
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
}

/// 校验损坏的蓝图文件被隔离，其余用户蓝图增删改查正常。
#[tokio::test]
async fn corrupt_blueprint_file_is_isolated_and_user_crud_works() {
    let dir = TempDir::new("bp-isolate");
    let builtin_dst = dir.join("blueprints/builtin");
    let user_dst = dir.join("blueprints/user");
    fs::create_dir_all(&builtin_dst).expect("创建临时内置目录失败");
    fs::create_dir_all(&user_dst).expect("创建临时用户目录失败");

    write_json_file(
        &builtin_dst.join("wuling_city.json"),
        &sample_wuling_city_blueprint_json(),
    );
    fs::write(builtin_dst.join("broken_bp.json"), "{ invalid json").expect("写入损坏文件失败");

    let app = build_router(AppState::new(dir.to_path_buf()));

    // 保存一张自定义用户蓝图（不绑定地区，仅带标签）
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/blueprints/user",
        Some(json!({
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
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, entries) = send_json(&app, Method::GET, "/api/blueprints", None).await;
    assert_eq!(status, StatusCode::OK);
    let arr = entries.as_array().expect("蓝图列表应为数组");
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
    let (status, _) = send_json(&app, Method::DELETE, "/api/blueprints/user/my_module", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!user_dst.join("my_module.json").exists());
}

/// 校验规划接口返回图树并拒绝空目标。
#[tokio::test]
async fn plan_endpoint_returns_graph_trees_and_rejects_empty_targets() {
    let dir = TempDir::new("plan");
    let app = build_router(AppState::new(dir.to_path_buf()));

    let (status, result) = send_json(
        &app,
        Method::POST,
        "/api/plan",
        Some(json!({
            "region": "wuling",
            "targets": [{ "item": "battery_wuling_sc", "rate_per_min": 6.0 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "合法规划请求应返回 200");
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

    let (bad_status, _) = send_json(
        &app,
        Method::POST,
        "/api/plan",
        Some(json!({
            "region": "wuling",
            "targets": []
        })),
    )
    .await;
    assert_eq!(
        bad_status,
        StatusCode::BAD_REQUEST,
        "空目标规划请求应返回 400"
    );
}

/// 校验内置数据状态查询与覆盖恢复不改动用户文件。
#[tokio::test]
async fn bundled_data_status_and_restore_overwrite_builtin_without_touching_user_files() {
    let base = TempDir::new("bundled-restore");
    let bundled = base.join("bundled");
    let data = base.join("data");
    let bundled_builtin = bundled.join("blueprints/builtin");
    let data_builtin = data.join("blueprints/builtin");
    let user_dir = data.join("blueprints/user");

    fs::create_dir_all(&bundled_builtin).unwrap();
    fs::create_dir_all(&data_builtin).unwrap();
    fs::create_dir_all(&user_dir).unwrap();

    write_json_file(
        &bundled_builtin.join("wuling_city.json"),
        &sample_wuling_city_blueprint_json(),
    );
    // 模拟本地被用户修改/损坏的内置蓝图与额外的用户自建蓝图
    fs::write(data_builtin.join("wuling_city.json"), "{ invalid json").unwrap();
    fs::write(user_dir.join("my_custom.json"), "{\"placement\":{}}").unwrap();

    let app = build_router(AppState::with_bundled_dir(data.clone(), Some(bundled)));

    let (status, status_json) = send_json(&app, Method::GET, "/api/data/status", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(status_json["has_bundled_source"], true);
    assert_eq!(status_json["scopes"][0]["id"], "blueprints");
    assert_eq!(status_json["scopes"][0]["file_count"], 1);

    let (status, restore_json) = send_json(
        &app,
        Method::POST,
        "/api/data/restore",
        Some(json!({ "scopes": ["blueprints"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(restore_json["files_written"], 1);
    assert_eq!(restore_json["direct_source"], false);

    // 未配置随包源时也应直接返回 200（仅清空缓存，不报错）
    let direct_app = build_router(AppState::new(data.clone()));
    let (status, direct_json) = send_json(
        &direct_app,
        Method::POST,
        "/api/data/restore",
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(direct_json["direct_source"], true);
    assert_eq!(direct_json["files_written"], 0);

    // 恢复后应能正常读取蓝图，且保留 builtin 来源与图标；用户目录文件完好保留
    let (status, list_json) = send_json(&app, Method::GET, "/api/blueprints", None).await;
    assert_eq!(status, StatusCode::OK);
    let entries = list_json.as_array().unwrap();
    let city = entries
        .iter()
        .find(|e| e["id"] == "wuling_city")
        .expect("应恢复内置武陵城蓝图");
    assert_eq!(city["valid"], true);
    assert_eq!(city["source"], "builtin");
    assert!(city["info"]["icon"].is_object());
    assert!(user_dir.join("my_custom.json").is_file());
}

/// 校验配置接口返回默认值并持久化到配置文件。
#[tokio::test]
async fn config_endpoint_defaults_and_persists_to_config_json() {
    let dir = TempDir::new("config");
    let app = build_router(AppState::new(dir.to_path_buf()));

    let (status, body) = send_json(&app, Method::GET, "/api/config", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["render_fps"], 60, "缺少配置文件时应返回默认帧率");

    let (status, _) = send_json(
        &app,
        Method::PUT,
        "/api/config",
        Some(json!({ "render_fps": 120 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let saved: Value = serde_json::from_str(
        &fs::read_to_string(dir.join("config.json")).expect("应写入 config.json"),
    )
    .expect("config.json 应为合法 JSON");
    assert_eq!(saved["render_fps"], 120);

    let (status, _) = send_json(
        &app,
        Method::PUT,
        "/api/config",
        Some(json!({ "render_fps": 45 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let unchanged: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("config.json")).expect("已有配置应保留"))
            .expect("config.json 应为合法 JSON");
    assert_eq!(unchanged["render_fps"], 120, "非法配置不应覆盖已有值");
}
