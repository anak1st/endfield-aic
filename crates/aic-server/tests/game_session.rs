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
    let src = workspace_root().join("blueprints/builtin");
    let dst = dir.join("blueprints/builtin");
    fs::create_dir_all(&dst).expect("创建临时内置蓝图目录失败");
    for entry in fs::read_dir(&src).expect("读取内置蓝图目录失败") {
        let entry = entry.expect("读取目录项失败");
        if entry.path().extension().and_then(|s| s.to_str()) == Some("json") {
            fs::copy(entry.path(), dst.join(entry.file_name())).expect("复制内置蓝图失败");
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
    let builtin_dir = dir.join("blueprints/builtin");
    let valley_save = state
        .blueprint_cache
        .load_region_seed(RegionId::ValleyIv, &builtin_dir)
        .unwrap();
    let wuling_save = state
        .blueprint_cache
        .load_region_seed(RegionId::Wuling, &builtin_dir)
        .unwrap();

    let mut regions = BTreeMap::new();
    regions.insert(RegionId::ValleyIv, valley_save);
    regions.insert(RegionId::Wuling, wuling_save);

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

/// 验证状态版本事务、防串档回写、禁删活跃存档与唯一快照、损坏 fail-closed、60 拍历史相位保持、单连接接管与跨站 Origin 拦截。
#[tokio::test]
async fn single_user_session_transactions_integrity_history_phase_and_origin_guard() {
    let dir = make_temp_data_dir("hardening");
    let state = AppState::new(dir.clone());
    let store = state.save_store();

    // 1. 创建两份空白存档 A 与 B
    let make_blank = |name: &str| {
        let mut regions = BTreeMap::new();
        regions.insert(
            RegionId::ValleyIv,
            RegionSave::new_blank_region(RegionId::ValleyIv),
        );
        regions.insert(
            RegionId::Wuling,
            RegionSave::new_blank_region(RegionId::Wuling),
        );
        let mut histories = BTreeMap::new();
        histories.insert(RegionId::ValleyIv, RegionHistory::default());
        histories.insert(RegionId::Wuling, RegionHistory::default());
        let mut active_zones = BTreeMap::new();
        active_zones.insert(RegionId::ValleyIv, "hub".to_string());
        active_zones.insert(RegionId::Wuling, "city".to_string());
        store
            .create_save(
                name.to_string(),
                RegionId::ValleyIv,
                active_zones,
                regions,
                histories,
                0,
                Some("初始建档".to_string()),
            )
            .unwrap()
    };

    let loaded_a = make_blank("存档A");
    let save_a_id = loaded_a.slot.id.clone();
    let only_snap_a = loaded_a.snapshot.id.clone();
    let loaded_b = make_blank("存档B");
    let save_b_id = loaded_b.slot.id.clone();

    // 2. 加载 A：验证 state_rev / saved_rev / dirty 权威语义（不因保存期间推进拍而误清脏）
    let snap_a = state
        .session
        .load_from_snapshot(loaded_a, true)
        .expect("加载 A 应成功");
    assert_eq!(snap_a.state_rev, 0);
    assert_eq!(snap_a.saved_rev, 0);
    assert!(!snap_a.dirty);

    // 暂停态调节仓库也必须递增 state_rev 并标为 dirty
    state
        .session
        .adjust_warehouse(RegionId::ValleyIv, ItemId::OriginiumOre, Some(100), None)
        .unwrap();
    let frame_after_wh = state
        .session
        .project_frame(&ViewSubscription {
            region: RegionId::ValleyIv,
            zone: "hub".to_string(),
            inspect: None,
        })
        .unwrap();
    assert_eq!(frame_after_wh.state_rev, 1);
    assert_eq!(frame_after_wh.saved_rev, 0);
    assert!(frame_after_wh.dirty);

    // 捕获 rev=1 的快照后，再推进 3 拍到 rev=4，再提交 rev=1 的保存
    let cap_rev1 = state.session.capture_state().unwrap();
    assert_eq!(cap_rev1.session_id, snap_a.session_id);
    assert_eq!(cap_rev1.state_rev, 1);
    state.session.step_ticks(3).unwrap();

    let saved_a2 = store
        .append_snapshot(
            &save_a_id,
            None,
            SaveSnapshotKind::Manual,
            Some("rev1".to_string()),
            cap_rev1.active_region,
            cap_rev1.active_zones.clone(),
            cap_rev1.regions.clone(),
            cap_rev1.histories.clone(),
            cap_rev1.tick,
        )
        .unwrap();
    let committed = state
        .session
        .mark_saved(
            &cap_rev1.session_id,
            cap_rev1.state_rev,
            saved_a2.slot.id.clone(),
            saved_a2.slot.name.clone(),
            saved_a2.snapshot.id.clone(),
        )
        .expect("同会话回写应成功");
    assert_eq!(
        committed,
        (4, 1, true),
        "保存期间继续推进拍后仍应保持 dirty"
    );

    // 3. 切换到 B 后，旧会话 A 的延迟 mark_saved 必须被拒绝，绝不能污染 B
    let snap_b = state
        .session
        .load_from_snapshot(loaded_b, true)
        .expect("加载 B 应成功");
    assert_ne!(snap_b.session_id, snap_a.session_id);
    let stale = state.session.mark_saved(
        &cap_rev1.session_id,
        cap_rev1.state_rev,
        save_a_id.clone(),
        "存档A".to_string(),
        saved_a2.snapshot.id.clone(),
    );
    assert!(stale.is_none(), "已切换会话后旧保存回写必须被忽略");
    assert_eq!(
        state.session.snapshot().unwrap().save_id.as_deref(),
        Some(save_b_id.as_str()),
        "当前会话 B 绑定的 save_id 不得被 A 污染"
    );

    // 4. 单人单连接 WS 接管：第二条连接注册时旧连接立刻收到接管通知，且旧连接注销不清除新连接
    let (conn1, mut kicked1) = state.session.register_ws_connection();
    let (conn2, mut kicked2) = state.session.register_ws_connection();
    assert!(
        kicked1.try_recv().is_ok(),
        "注册新 WS 连接后旧连接必须立即收到接管关闭信号"
    );
    state.session.unregister_ws_connection(conn1);
    assert!(
        matches!(
            kicked2.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty)
        ),
        "旧连接注销不得影响新活跃连接"
    );
    state.session.unregister_ws_connection(conn2);

    // 5. HTTP 校验：禁删当前活跃存档 B、禁删 B 的唯一快照、拦截跨站 Origin
    let app = build_router(state);

    let (status, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/saves/{save_b_id}"),
        None,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "必须禁止删除当前正在游玩的存档"
    );

    let only_snap_b = store.get_detail(&save_b_id).unwrap().snapshots[0]
        .id
        .clone();
    let (status, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/saves/{save_b_id}/snapshots/{only_snap_b}"),
        None,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "必须禁止删除存档内唯一保留的快照"
    );

    // 恶意跨站 Origin 触发 POST /api/session/close 与 GET /api/session/ws 必须被 403 拦截
    let evil_close_req = Request::builder()
        .method(Method::POST)
        .uri("/api/session/close")
        .header("origin", "https://evil.example")
        .body(Body::empty())
        .unwrap();
    let evil_close_resp = app.clone().oneshot(evil_close_req).await.unwrap();
    assert_eq!(
        evil_close_resp.status(),
        StatusCode::FORBIDDEN,
        "非本机 Origin 的状态变更 POST 必须返回 403"
    );

    let evil_ws_req = Request::builder()
        .method(Method::GET)
        .uri("/api/session/ws")
        .header("origin", "https://evil.example")
        .header("upgrade", "websocket")
        .header("connection", "upgrade")
        .body(Body::empty())
        .unwrap();
    let evil_ws_resp = app.clone().oneshot(evil_ws_req).await.unwrap();
    assert_eq!(
        evil_ws_resp.status(),
        StatusCode::FORBIDDEN,
        "非本机 Origin 的 WebSocket 握手必须返回 403"
    );

    // 6. 删除非活跃存档 A 后，向已删槽位 append_snapshot 必须返回 NotFound 且目录不复活
    let (status, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/saves/{save_a_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let append_err = store
        .append_snapshot(
            &save_a_id,
            None,
            SaveSnapshotKind::Auto,
            Some("迟到的自动存档".to_string()),
            cap_rev1.active_region,
            cap_rev1.active_zones,
            cap_rev1.regions,
            cap_rev1.histories,
            cap_rev1.tick,
        )
        .expect_err("向已删除槽位追加快照必须失败");
    assert!(
        matches!(append_err, aic_server::saves::SaveStoreError::NotFound(_)),
        "向已删槽位追加应返回 NotFound，实际：{append_err:?}"
    );
    assert!(
        !dir.join("saves").join(&save_a_id).exists(),
        "迟到的自动存档不得复活已删除的存档目录"
    );

    // 7. 损坏 fail-closed：破坏历史 JSON 与删除清单声明地区后 load 必须报错
    let snap_b_dir = dir
        .join("saves")
        .join(&save_b_id)
        .join("snapshots")
        .join(&only_snap_b);
    let hist_wuling_path = snap_b_dir.join("history/wuling.json");
    let orig_hist = fs::read_to_string(&hist_wuling_path).unwrap();
    fs::write(&hist_wuling_path, "{ broken json").unwrap();
    assert!(
        store.load(&save_b_id, Some(&only_snap_b)).is_err(),
        "损坏的历史 JSON 必须 fail-closed 报错而非静默清零"
    );
    fs::write(&hist_wuling_path, orig_hist).unwrap();

    let reg_wuling_path = snap_b_dir.join("regions/wuling.json");
    fs::remove_file(&reg_wuling_path).unwrap();
    assert!(
        store.load(&save_b_id, Some(&only_snap_b)).is_err(),
        "快照清单声明的地区缺失时必须 fail-closed 报错而非静默补空白开局"
    );

    let _ = only_snap_a;
    fs::remove_dir_all(&dir).ok();
}

/// 验证 60 拍（非 120 拍整数倍）存读档续跑时，1 分钟历史桶相位与产耗计数与连续跑 120 拍严格一致。
#[tokio::test]
async fn history_bucket_phase_survives_mid_minute_save_and_reload() {
    let dir = make_temp_data_dir("history_phase");
    let state = AppState::new(dir.clone());
    let store = state.save_store();

    let valley_save = aic_blueprint::load_region_blueprints(
        &dir.join("blueprints/builtin"),
        Some("valley_iv"),
        None,
    )
    .unwrap()
    .to_save()
    .unwrap();
    let wuling_save = aic_blueprint::load_region_blueprints(
        &dir.join("blueprints/builtin"),
        Some("wuling"),
        None,
    )
    .unwrap()
    .to_save()
    .unwrap();

    let make_save = |name: &str| {
        let mut regions = BTreeMap::new();
        regions.insert(RegionId::ValleyIv, valley_save.clone());
        regions.insert(RegionId::Wuling, wuling_save.clone());
        let mut histories = BTreeMap::new();
        histories.insert(RegionId::ValleyIv, RegionHistory::default());
        histories.insert(RegionId::Wuling, RegionHistory::default());
        let mut active_zones = BTreeMap::new();
        active_zones.insert(RegionId::ValleyIv, "hub".to_string());
        active_zones.insert(RegionId::Wuling, "city".to_string());
        store
            .create_save(
                name.to_string(),
                RegionId::ValleyIv,
                active_zones,
                regions,
                histories,
                0,
                None,
            )
            .unwrap()
    };

    // 基线：连续跑满 120 拍
    let base_loaded = make_save("连续120拍");
    state.session.load_from_snapshot(base_loaded, true).unwrap();
    state.session.step_ticks(120).unwrap();
    let baseline_hist = state.session.region_history(RegionId::ValleyIv).unwrap();
    assert_eq!(baseline_hist.buckets_1m.len(), 1);
    assert_eq!(baseline_hist.buckets_1m[0].end_tick, 120);

    // 对照：跑 60 拍 → 落盘 → 重新读档 → 再跑 60 拍
    let split_loaded = make_save("分段60加60");
    let split_save_id = split_loaded.slot.id.clone();
    state
        .session
        .load_from_snapshot(split_loaded, true)
        .unwrap();
    state.session.step_ticks(60).unwrap();
    let mid_hist = state.session.region_history(RegionId::ValleyIv).unwrap();
    assert_eq!(mid_hist.buckets_1m.len(), 0);
    assert_eq!(mid_hist.ticks_since_sample, 60);

    let cap_60 = state.session.capture_state().unwrap();
    let saved_60 = store
        .append_snapshot(
            &split_save_id,
            None,
            SaveSnapshotKind::Manual,
            Some("60拍存档".to_string()),
            cap_60.active_region,
            cap_60.active_zones,
            cap_60.regions,
            cap_60.histories,
            cap_60.tick,
        )
        .unwrap();

    let reloaded = store
        .load(&split_save_id, Some(&saved_60.snapshot.id))
        .unwrap();
    state.session.load_from_snapshot(reloaded, true).unwrap();
    state.session.step_ticks(60).unwrap();

    let split_hist = state.session.region_history(RegionId::ValleyIv).unwrap();
    assert_eq!(
        split_hist.buckets_1m.len(),
        1,
        "第 60 拍存读档再跑 60 拍后应在 120 拍准时结算第 1 个 1 分钟桶"
    );
    assert_eq!(split_hist.buckets_1m[0].end_tick, 120);
    assert_eq!(
        split_hist.buckets_1m[0], baseline_hist.buckets_1m[0],
        "分段存读档得到的 1 分钟产耗桶必须与连续推进 120 拍完全一致"
    );

    state.session.close();
    fs::remove_dir_all(&dir).ok();
}
