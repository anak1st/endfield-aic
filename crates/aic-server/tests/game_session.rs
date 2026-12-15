//! 全游戏三层多存档与正交双层（HTTP 生命周期 + WS 局内通道）集成测试。

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use aic_data::{ItemId, RegionId};
use aic_server::history::RegionHistory;
use aic_server::saves::{AUTO_SAVE_MAX_COUNT, SaveSnapshotKind, SaveStore};
use aic_server::session::{SessionSignal, ViewSubscription};
use aic_server::{AppState, build_router};
use aic_sim::RegionSave;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;

/// 返回工作区根目录，便于复制内置蓝图构造独立临时数据目录。
fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

/// 构造包含四号谷地与武陵内置蓝图的独立临时 `data_dir`。
fn make_temp_data_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "aic-server-game-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    for slug in ["valley_iv", "wuling"] {
        let src = workspace_root().join("blueprints/builtin").join(slug);
        let dst = dir.join("blueprints/builtin").join(slug);
        fs::create_dir_all(&dst).expect("创建临时内置蓝图目录失败");
        for entry in fs::read_dir(&src).expect("读取内置蓝图目录失败") {
            let entry = entry.expect("读取目录项失败");
            if entry.path().extension().and_then(|s| s.to_str()) == Some("json") {
                fs::copy(entry.path(), dst.join(entry.file_name())).expect("复制内置蓝图失败");
            }
        }
    }
    dir
}

/// 向 Axum 路由发送 JSON 请求并解析响应状态码与 JSON 载荷。
async fn send_json(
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

/// 验证三层目录多存档生命周期、损坏目录隔离、路径防护以及自动存档 10 份滚动上限。
#[tokio::test]
async fn three_tier_saves_crud_isolation_and_auto_save_pruning() {
    let dir = make_temp_data_dir("crud");
    let app = build_router(AppState::new(dir.clone()));

    let (status, empty) = send_json(&app, Method::GET, "/api/saves", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty.as_array().map(Vec::len), Some(0));

    let (status, created) = send_json(
        &app,
        Method::POST,
        "/api/saves",
        Some(json!({
            "name": "四号谷地主档",
            "active_region": "valley_iv",
            "seed": "blueprint"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let save_id = created["slot"]["id"].as_str().unwrap().to_string();
    let init_snap_id = created["snapshot"]["id"].as_str().unwrap().to_string();
    assert_eq!(created["snapshot"]["active_region"], "valley_iv");

    // 核实真实三层磁盘目录结构存在
    let snap_root = dir
        .join("saves")
        .join(&save_id)
        .join("snapshots")
        .join(&init_snap_id);
    assert!(dir.join("saves").join(&save_id).join("save.json").is_file());
    assert!(snap_root.join("snapshot.json").is_file());
    assert!(snap_root.join("regions/valley_iv.json").is_file());
    assert!(snap_root.join("regions/wuling.json").is_file());
    assert!(snap_root.join("history/valley_iv.json").is_file());
    assert!(snap_root.join("history/wuling.json").is_file());

    // 损坏槽位单条隔离
    let broken_dir = dir.join("saves/broken_slot");
    fs::create_dir_all(&broken_dir).unwrap();
    fs::write(broken_dir.join("save.json"), "{ invalid json").unwrap();
    let (status, list) = send_json(&app, Method::GET, "/api/saves", None).await;
    assert_eq!(status, StatusCode::OK);
    let items = list.as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(
        items.iter().find(|x| x["id"] == "broken_slot").unwrap()["valid"],
        false
    );

    // 连续写入 12 份自动存档，验证最多保留 10 份自动存档且不删手动存档
    let store = SaveStore::new(dir.join("saves"));
    let loaded = store.load(&save_id, None).unwrap();
    for step in 1..=12u64 {
        store
            .append_snapshot(
                &save_id,
                None,
                SaveSnapshotKind::Auto,
                Some(format!("自动存档#{step}")),
                RegionId::ValleyIv,
                loaded.snapshot.active_zones.clone(),
                loaded.regions.clone(),
                loaded.histories.clone(),
                step * 20,
            )
            .expect("追加自动存档应成功");
    }
    let detail = store.get_detail(&save_id).unwrap();
    assert_eq!(
        detail
            .snapshots
            .iter()
            .filter(|s| s.kind == SaveSnapshotKind::Auto)
            .count(),
        AUTO_SAVE_MAX_COUNT
    );
    assert_eq!(
        detail
            .snapshots
            .iter()
            .filter(|s| s.kind == SaveSnapshotKind::Manual)
            .count(),
        1
    );

    // 重命名、非法 ID 拦截与删除
    let (status, renamed) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/saves/{save_id}"),
        Some(json!({ "name": "重命名主档" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(renamed["name"].as_str(), Some("重命名主档"));

    let (bad_status, _) = send_json(&app, Method::GET, "/api/saves/Bad_UPPER", None).await;
    assert_eq!(bad_status, StatusCode::BAD_REQUEST);

    let (del_status, _) =
        send_json(&app, Method::DELETE, &format!("/api/saves/{save_id}"), None).await;
    assert_eq!(del_status, StatusCode::OK);
    let (miss_status, _) =
        send_json(&app, Method::GET, &format!("/api/saves/{save_id}"), None).await;
    assert_eq!(miss_status, StatusCode::NOT_FOUND);

    fs::remove_dir_all(&dir).ok();
}

/// 验证每条连接独立视角投影（多窗口同时看不同地区互不抢视角）、仓库隔离、1 分钟历史桶与回档一致。
#[tokio::test]
async fn per_connection_views_warehouse_isolation_history_and_rollback() {
    let dir = make_temp_data_dir("views");
    let state = AppState::new(dir.clone());
    let store = state.save_store();

    // 1. 构造两区均由蓝图开局的整游存档并直接加载进会话
    let valley_bp = state
        .blueprint_cache
        .load_or_refresh(
            RegionId::ValleyIv,
            &dir.join("blueprints/builtin/valley_iv"),
        )
        .unwrap();
    let wuling_bp = state
        .blueprint_cache
        .load_or_refresh(RegionId::Wuling, &dir.join("blueprints/builtin/wuling"))
        .unwrap();

    let mut regions = BTreeMap::new();
    regions.insert(RegionId::ValleyIv, valley_bp.save.clone());
    regions.insert(RegionId::Wuling, wuling_bp.save.clone());

    let mut histories = BTreeMap::new();
    histories.insert(RegionId::ValleyIv, RegionHistory::default());
    histories.insert(RegionId::Wuling, RegionHistory::default());

    let mut active_zones = BTreeMap::new();
    active_zones.insert(RegionId::ValleyIv, "hub".to_string());
    active_zones.insert(RegionId::Wuling, "city".to_string());

    let created = store
        .create_save(
            "多窗口独立视角测试".to_string(),
            RegionId::ValleyIv,
            active_zones,
            regions,
            histories,
            0,
            Some("初始建档".to_string()),
        )
        .unwrap();
    let save_id = created.slot.id.clone();

    let snap = state
        .session
        .load_from_snapshot(created, true)
        .expect("加载整游存档应成功");
    let hub_first_pos = snap.regions[&RegionId::ValleyIv].bases["hub"].buildings[0].pos;

    // 2. 两条连接同时各自维护不同视角：A 看四号谷地枢纽区并检视设备，B 看武陵城
    let view_a = ViewSubscription {
        region: RegionId::ValleyIv,
        zone: "hub".to_string(),
        inspect: Some(hub_first_pos),
    };
    let view_b = ViewSubscription {
        region: RegionId::Wuling,
        zone: "city".to_string(),
        inspect: None,
    };

    // 手动往四号谷地放入 500 源矿，随后同步推进 120 拍（1 分钟 = 1 个 1m 历史桶）
    state
        .session
        .adjust_warehouse(RegionId::ValleyIv, ItemId::OriginiumOre, Some(500), None)
        .unwrap();
    state.session.step_ticks(120).unwrap();

    let frame_a = state.session.project_frame(&view_a).unwrap();
    let frame_b = state.session.project_frame(&view_b).unwrap();
    assert_eq!(frame_a.tick, 120);
    assert_eq!(frame_b.tick, 120);
    assert_eq!(frame_a.region, RegionId::ValleyIv);
    assert_eq!(frame_b.region, RegionId::Wuling);
    assert!(frame_a.inspected_device.is_some());
    assert!(frame_b.inspected_device.is_none());
    assert!(!frame_a.cell_items.is_empty());
    assert!(!frame_b.cell_items.is_empty());
    assert_ne!(frame_a.warehouse, frame_b.warehouse);

    // 3. 在 120 拍保存一份快照，再推进 120 拍保存第二份快照，然后回档到 120 拍
    let cap_120 = state.session.capture_state().unwrap();
    let saved_120 = store
        .append_snapshot(
            &save_id,
            None,
            SaveSnapshotKind::Manual,
            Some("120拍".to_string()),
            cap_120.active_region,
            cap_120.active_zones,
            cap_120.regions,
            cap_120.histories,
            cap_120.tick,
        )
        .unwrap();
    assert_eq!(saved_120.histories[&RegionId::ValleyIv].buckets_1m.len(), 1);

    state.session.step_ticks(120).unwrap();
    let cap_240 = state.session.capture_state().unwrap();
    let saved_240 = store
        .append_snapshot(
            &save_id,
            None,
            SaveSnapshotKind::Manual,
            Some("240拍".to_string()),
            cap_240.active_region,
            cap_240.active_zones,
            cap_240.regions,
            cap_240.histories,
            cap_240.tick,
        )
        .unwrap();
    assert_eq!(saved_240.histories[&RegionId::ValleyIv].buckets_1m.len(), 2);

    // 通过 HTTP 生命周期接口回档到 120 拍快照
    let app = build_router(state);
    let (status, rolled) = send_json(
        &app,
        Method::POST,
        "/api/session/load",
        Some(json!({
            "save_id": save_id,
            "snapshot_id": saved_120.snapshot.id,
            "paused": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rolled["tick"].as_u64(), Some(120));

    fs::remove_dir_all(&dir).ok();
}

/// 验证两区旧档 tick 不一致时自动按最小 tick 对齐，且后台 4× 驱动广播 `SessionSignal::Tick`。
#[tokio::test]
async fn unified_tick_uses_minimum_across_regions_and_driver_broadcasts_signals() {
    let dir = make_temp_data_dir("min_tick");
    let state = AppState::new(dir.clone());
    let mut rx = state.session.subscribe_signals();
    let store = state.save_store();

    let mut valley = RegionSave::new_blank_region(RegionId::ValleyIv);
    valley.runtime = Some(aic_sim::WorldSnapshot {
        tick: 12,
        ..Default::default()
    });
    let mut wuling = RegionSave::new_blank_region(RegionId::Wuling);
    wuling.runtime = Some(aic_sim::WorldSnapshot {
        tick: 30,
        ..Default::default()
    });

    let mut regions = BTreeMap::new();
    regions.insert(RegionId::ValleyIv, valley);
    regions.insert(RegionId::Wuling, wuling);

    let mut histories = BTreeMap::new();
    histories.insert(RegionId::ValleyIv, RegionHistory::default());
    histories.insert(RegionId::Wuling, RegionHistory::default());

    let mut active_zones = BTreeMap::new();
    active_zones.insert(RegionId::ValleyIv, "hub".to_string());
    active_zones.insert(RegionId::Wuling, "city".to_string());

    let loaded = store
        .create_save(
            "最小拍号对齐测试".to_string(),
            RegionId::ValleyIv,
            active_zones,
            regions,
            histories,
            12,
            None,
        )
        .unwrap();

    let snap = state
        .session
        .load_from_snapshot(loaded, true)
        .expect("加载存档应成功");
    assert_eq!(snap.tick, 12, "两区拍号不一致时必须统一取最小值（12）对齐");

    // 非法倍速拒绝
    assert!(state.session.set_playback(None, Some(3)).is_err());

    state
        .session
        .set_playback(Some(false), Some(4))
        .expect("开启 4× 实时推演应成功");

    let reached_tick = tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if let Ok(SessionSignal::Tick { tick }) = rx.recv().await
                && tick >= 14
            {
                return tick;
            }
        }
    })
    .await
    .expect("2 秒内后台 4× 驱动循环应推进并广播至少 2 拍");
    assert!(reached_tick >= 14);

    state.session.close();
    fs::remove_dir_all(&dir).ok();
}
