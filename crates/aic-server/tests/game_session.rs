//! `aic-server` 真实 HTTP 生命周期与真实 TCP WebSocket 端到端集成测试。

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use aic_server::routes::session::WS_CLOSE_SUPERSEDED;
use aic_server::{AppState, build_router};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tower::ServiceExt;

static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

/// 构造包含四号谷地与武陵内置蓝图的独立临时 `data_dir`。
fn make_temp_data_dir(tag: &str) -> PathBuf {
    let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "aic-server-e2e-{tag}-{}-{seq}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    let src = workspace_root().join("data/blueprints/builtin");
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

/// 极简 RFC 6455 客户端帧枚举（仅用于测试真实 TCP WebSocket 握手、文本帧与关闭码）。
#[derive(Debug)]
enum WsFrame {
    Text(String),
    Close { code: u16, reason: String },
    Other,
}

/// 通过真实 TCP 连接完成 WebSocket 握手并返回可读写流。
async fn ws_connect(addr: std::net::SocketAddr, origin: &str) -> Result<TcpStream, String> {
    let mut stream = TcpStream::connect(addr)
        .await
        .map_err(|e| format!("TCP 连接失败：{e}"))?;
    let req = format!(
        "GET /api/session/ws HTTP/1.1\r\n\
         Host: {addr}\r\n\
         Origin: {origin}\r\n\
         Upgrade: websocket\r\n\
         Connection: Upgrade\r\n\
         Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\
         Sec-WebSocket-Version: 13\r\n\r\n"
    );
    stream
        .write_all(req.as_bytes())
        .await
        .map_err(|e| format!("发送握手请求失败：{e}"))?;

    let mut header_buf = Vec::new();
    let mut byte = [0u8; 1];
    while !header_buf.ends_with(b"\r\n\r\n") {
        stream
            .read_exact(&mut byte)
            .await
            .map_err(|e| format!("读取握手响应失败：{e}"))?;
        header_buf.push(byte[0]);
    }
    let header_str = String::from_utf8_lossy(&header_buf);
    let status_line = header_str.lines().next().unwrap_or_default().to_string();
    if !status_line.contains("101") {
        return Err(status_line);
    }
    Ok(stream)
}

/// 发送客户端掩码文本帧（RFC 6455 要求客户端到服务端帧必须置位 MASK）。
async fn ws_send_text(stream: &mut TcpStream, text: &str) {
    let payload = text.as_bytes();
    let mask = [0x12u8, 0x34, 0x56, 0x78];
    let mut frame = Vec::with_capacity(14 + payload.len());
    frame.push(0x81); // FIN + Text
    if payload.len() < 126 {
        frame.push(0x80 | (payload.len() as u8));
    } else if payload.len() <= u16::MAX as usize {
        frame.push(0x80 | 126);
        frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    } else {
        frame.push(0x80 | 127);
        frame.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    }
    frame.extend_from_slice(&mask);
    for (i, b) in payload.iter().enumerate() {
        frame.push(b ^ mask[i % 4]);
    }
    stream
        .write_all(&frame)
        .await
        .expect("发送 WebSocket 文本帧失败");
}

/// 读取服务端下发的下一帧（服务端帧不带掩码）。
async fn ws_read_frame(stream: &mut TcpStream) -> WsFrame {
    let mut head = [0u8; 2];
    stream
        .read_exact(&mut head)
        .await
        .expect("读取 WebSocket 帧头失败");
    let opcode = head[0] & 0x0f;
    let masked = (head[1] & 0x80) != 0;
    let len_code = head[1] & 0x7f;
    let payload_len: usize = match len_code {
        0..=125 => usize::from(len_code),
        126 => {
            let mut ext = [0u8; 2];
            stream.read_exact(&mut ext).await.expect("读取扩展长度失败");
            usize::from(u16::from_be_bytes(ext))
        }
        127 => {
            let mut ext = [0u8; 8];
            stream.read_exact(&mut ext).await.expect("读取扩展长度失败");
            u64::from_be_bytes(ext) as usize
        }
        _ => unreachable!(),
    };
    let mask_key = if masked {
        let mut k = [0u8; 4];
        stream.read_exact(&mut k).await.expect("读取掩码失败");
        Some(k)
    } else {
        None
    };
    let mut payload = vec![0u8; payload_len];
    if payload_len > 0 {
        stream
            .read_exact(&mut payload)
            .await
            .expect("读取帧载荷失败");
    }
    if let Some(k) = mask_key {
        for (i, b) in payload.iter_mut().enumerate() {
            *b ^= k[i % 4];
        }
    }
    match opcode {
        0x1 => WsFrame::Text(String::from_utf8(payload).expect("文本帧应为合法 UTF-8")),
        0x8 => {
            let code = if payload.len() >= 2 {
                u16::from_be_bytes([payload[0], payload[1]])
            } else {
                0
            };
            let reason = if payload.len() > 2 {
                String::from_utf8_lossy(&payload[2..]).into_owned()
            } else {
                String::new()
            };
            WsFrame::Close { code, reason }
        }
        _ => WsFrame::Other,
    }
}

/// 验证完整 HTTP 存档与会话生命周期：建档、加载、保存回执携带 `session_id`、
/// 禁止删除活跃存档与唯一快照、损坏存档整档标错、以及跨站 Origin 拦截。
#[tokio::test]
async fn http_saves_and_session_lifecycle_roundtrip() {
    let dir = make_temp_data_dir("http-lifecycle");
    let app = build_router(AppState::new(dir.clone()));

    // 1. 建档并立即加载（蓝图开局）
    let (status, created) = send_json(
        &app,
        Method::POST,
        "/api/saves",
        Some(json!({
            "name": "四号谷地主档",
            "active_region": "valley_iv",
            "seed": "blueprint",
            "load": true,
            "paused": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "建档并加载应成功");
    let save_id = created["slot"]["id"].as_str().unwrap().to_string();
    let init_snap_id = created["snapshot"]["id"].as_str().unwrap().to_string();
    let session_id = created["session"]["session_id"]
        .as_str()
        .unwrap()
        .to_string();
    // 2. 生产报表接口归属当前实时会话，空历史也应返回完整骨架
    let (status, report) = send_json(
        &app,
        Method::GET,
        "/api/session/report?region=valley_iv",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "读取生产报表应成功");
    assert_eq!(report["session_id"], session_id);
    assert_eq!(report["region"], "valley_iv");
    assert_eq!(report["paused"], true);
    assert_eq!(report["completed_minutes"], 0);
    let items = report["items"].as_array().expect("报表物品应为数组");
    assert_eq!(items.len(), 3, "空历史仍应返回地区资源配额的理论供给");
    let ore = items
        .iter()
        .find(|item| item["item"] == "originium_ore")
        .expect("报表应包含源矿理论供给");
    assert_eq!(ore["actual"]["produced_per_min"], 0.0);
    assert_eq!(ore["theoretical"]["produced_per_min"], 560.0);
    assert_eq!(ore["series_60m"]["end_ticks"], json!([]));
    // 3. 禁止删除活跃存档与唯一快照（HTTP 400）
    let (status, _) = send_json(&app, Method::DELETE, &format!("/api/saves/{save_id}"), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "不得删除活跃存档");

    let (status, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/saves/{save_id}/snapshots/{init_snap_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "不得删除存档内唯一快照");

    // 4. 手动保存回执携带 session_id、槽位与新存档元信息
    let (status, saved) = send_json(
        &app,
        Method::POST,
        "/api/session/save",
        Some(json!({ "label": "阶段存档" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "手动保存应成功");
    assert_eq!(saved["session_id"], session_id);
    assert_eq!(saved["snapshot"]["kind"], "manual");

    // 5. 重命名并校验详情包含两条时间线快照
    let (status, renamed) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/saves/{save_id}"),
        Some(json!({ "name": "四号谷地毕业档" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(renamed["name"], "四号谷地毕业档");

    let (status, detail) =
        send_json(&app, Method::GET, &format!("/api/saves/{save_id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["snapshots"].as_array().map(Vec::len), Some(2));

    // 6. 跨站恶意 Origin 写请求必须返回 403
    let evil_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/session/close")
                .header("origin", "https://evil.example.com")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(evil_resp.status(), StatusCode::FORBIDDEN);

    // 7. 关闭会话后允许删除存档
    let (status, closed) = send_json(&app, Method::POST, "/api/session/close", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(closed["closed"], true);

    let (status, _) = send_json(&app, Method::DELETE, &format!("/api/saves/{save_id}"), None).await;
    assert_eq!(status, StatusCode::OK, "关闭会话后应允许删除存档");

    let _ = fs::remove_dir_all(&dir);
}

/// 并发读取存档列表/详情，以及与手动保存同时读取，均应排队或并发完成而不是返回冲突错误。
#[tokio::test]
async fn concurrent_save_reads_and_manual_save_succeed_without_conflict() {
    let dir = make_temp_data_dir("concurrent-saves");
    let app = build_router(AppState::new(dir.clone()));

    let (status, created) = send_json(
        &app,
        Method::POST,
        "/api/saves",
        Some(json!({
            "name": "并发读取测试档",
            "active_region": "valley_iv",
            "seed": "blank",
            "load": true,
            "paused": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "并发测试建档应成功");
    let save_id = created["slot"]["id"].as_str().unwrap().to_string();
    let detail_uri = format!("/api/saves/{save_id}");

    for round in 0..5 {
        let (list_result, detail_result) = tokio::join!(
            send_json(&app, Method::GET, "/api/saves", None),
            send_json(&app, Method::GET, &detail_uri, None),
        );
        assert_eq!(
            list_result.0,
            StatusCode::OK,
            "第 {round} 轮并发列表读取应成功"
        );
        assert_eq!(
            detail_result.0,
            StatusCode::OK,
            "第 {round} 轮并发详情读取应成功"
        );
    }

    for round in 0..3 {
        let label = format!("并发保存-{round}");
        let (save_result, detail_result) = tokio::join!(
            send_json(
                &app,
                Method::POST,
                "/api/session/save",
                Some(json!({ "label": label })),
            ),
            send_json(&app, Method::GET, &detail_uri, None),
        );
        assert_eq!(save_result.0, StatusCode::OK, "第 {round} 轮手动保存应成功");
        assert_eq!(
            detail_result.0,
            StatusCode::OK,
            "第 {round} 轮与保存并发的详情读取应成功"
        );
    }

    let (status, detail) = send_json(&app, Method::GET, &detail_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        detail["snapshots"].as_array().map(Vec::len),
        Some(4),
        "初始快照加三次并发保存都应落盘"
    );

    let _ = fs::remove_dir_all(&dir);
}

/// 真实 TCP WebSocket 端到端测试：
/// - 校验外部 Origin 握手被拒绝（403）；
/// - 连接 A 建立后收到 snapshot + frame，并可执行局内命令收到 ack；
/// - 连接 B 随后接入接管会话时，连接 A 必须收到明确关闭码 `4001 (superseded)`，连接 B 正常工作。
#[tokio::test]
async fn real_ws_single_connection_takeover_sends_4001_superseded_close_frame() {
    let dir = make_temp_data_dir("real-ws");
    let state = AppState::new(dir.clone());
    // 预先创建一个暂停态空白存档并加载，便于 WS 建立后立即验证 snapshot + frame + 命令回执
    let created = state
        .game
        .create_save(aic_game::CreateSaveParams {
            name: "实时 WS 测试档".to_string(),
            active_region: aic_data::RegionId::ValleyIv,
            default_seed: aic_game::SaveSeedMode::Blank,
            per_region_seed: Default::default(),
            builtin_blueprints_dir: dir.join("blueprints/builtin"),
            load: true,
            paused: true,
        })
        .await
        .expect("预建测试存档失败");
    let expected_session_id = created.session.expect("应激活会话").session_id;

    let app = build_router(state);
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("绑定测试端口失败");
    let addr = listener.local_addr().expect("获取测试端口失败");
    let server_task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    // 1. 非本机 Origin 的 WS 握手必须返回 403
    let evil = ws_connect(addr, "https://attacker.example").await;
    assert!(
        evil.as_ref().is_err_and(|line| line.contains("403")),
        "非本机 Origin 的 WS 握手应被 403 拦截，实际：{evil:?}"
    );

    // 2. 本机连接 A 接入，收到首包 snapshot + frame
    let mut client_a = ws_connect(addr, "http://127.0.0.1:5173")
        .await
        .expect("客户端 A 握手失败");
    let first_msg = tokio::time::timeout(Duration::from_secs(2), ws_read_frame(&mut client_a))
        .await
        .expect("读取首包超时");
    let WsFrame::Text(snap_text) = first_msg else {
        panic!("首包应为 snapshot 文本帧，实际：{first_msg:?}");
    };
    let snap_json: Value = serde_json::from_str(&snap_text).unwrap();
    assert_eq!(snap_json["type"], "snapshot");
    assert_eq!(snap_json["session_id"], expected_session_id);

    let second_msg = tokio::time::timeout(Duration::from_secs(2), ws_read_frame(&mut client_a))
        .await
        .expect("读取首帧超时");
    let WsFrame::Text(frame_text) = second_msg else {
        panic!("第二包应为 frame 文本帧，实际：{second_msg:?}");
    };
    let frame_json: Value = serde_json::from_str(&frame_text).unwrap();
    assert_eq!(frame_json["type"], "frame");

    // 3. 客户端 A 发送手动步进命令并验证收到 ack 与推进后帧
    ws_send_text(
        &mut client_a,
        &json!({ "type": "step", "req_id": "req-step-1", "ticks": 2 }).to_string(),
    )
    .await;
    let mut got_ack = false;
    let mut got_advanced_frame = false;
    for _ in 0..4 {
        let frame = tokio::time::timeout(Duration::from_secs(2), ws_read_frame(&mut client_a))
            .await
            .expect("等待步进响应超时");
        if let WsFrame::Text(txt) = frame {
            let v: Value = serde_json::from_str(&txt).unwrap();
            if v["type"] == "ack" && v["req_id"] == "req-step-1" && v["ok"] == true {
                got_ack = true;
            } else if v["type"] == "frame" && v["tick"] == 2 {
                got_advanced_frame = true;
            }
        }
        if got_ack && got_advanced_frame {
            break;
        }
    }
    assert!(
        got_ack && got_advanced_frame,
        "客户端 A 应收到步进 ack 与推进到 2 拍的新帧"
    );

    // 4. 客户端 B 接入接管会话：客户端 A 必须收到 4001 (superseded) 关闭帧，客户端 B 正常收到 snapshot
    let mut client_b = ws_connect(addr, "http://localhost:5173")
        .await
        .expect("客户端 B 握手失败");

    let close_frame = tokio::time::timeout(Duration::from_secs(2), ws_read_frame(&mut client_a))
        .await
        .expect("等待旧连接关闭帧超时");
    match close_frame {
        WsFrame::Close { code, reason } => {
            assert_eq!(code, WS_CLOSE_SUPERSEDED, "旧连接应收到 4001 关闭码");
            assert_eq!(reason, "superseded", "关闭原因应为 superseded");
        }
        other => panic!("旧连接应收到 4001 Close 帧，实际收到：{other:?}"),
    }

    let b_first = tokio::time::timeout(Duration::from_secs(2), ws_read_frame(&mut client_b))
        .await
        .expect("等待新连接首包超时");
    let WsFrame::Text(b_snap) = b_first else {
        panic!("新连接首包应为 snapshot，实际：{b_first:?}");
    };
    let b_json: Value = serde_json::from_str(&b_snap).unwrap();
    assert_eq!(b_json["type"], "snapshot");
    assert_eq!(b_json["tick"], 2, "新连接应继承当前权威拍号 2");

    server_task.abort();
    let _ = fs::remove_dir_all(&dir);
}
