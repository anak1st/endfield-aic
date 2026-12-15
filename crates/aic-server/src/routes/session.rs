//! 游戏会话生命周期 HTTP 接口与局内唯一实时 WebSocket 通道。
//!
//! 职责边界严格正交：
//! - HTTP（`/api/session/{load,save,close}`）：只负责开局/读档回档、落盘保存与关闭本局；
//! - WebSocket（`/api/session/ws`）：独占局内一切实时互动——每条连接私有维护观看视角订阅（`subscribe`），
//!   发送局内操作命令（`playback` / `step` / `adjust_warehouse` 等）并有序接收 `ack`、`snapshot` 与 2Hz `frame`。

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast::error::RecvError;

use crate::AppState;
use crate::error::ApiError;
use crate::routes::saves::map_store_error;
use crate::saves::{SaveSlotMeta, SaveSnapshotKind, SnapshotMeta};
use crate::session::{
    ClientMessage, ServerMessage, SessionSignal, SessionSnapshot, ViewSubscription,
};

/// `POST /api/session/load` 请求体（支持加载最新快照或回档至指定历史快照）。
#[derive(Debug, Deserialize)]
pub struct LoadSessionRequest {
    /// 第一层本地存档标识。
    pub save_id: String,
    /// 可选：第二层历史快照标识（省略时加载该存档的最新保存点）。
    #[serde(default)]
    pub snapshot_id: Option<String>,
    /// 加载后是否默认暂停（默认 `false`）。
    #[serde(default)]
    pub paused: bool,
}

/// `POST /api/session/save` 请求体（仅在当前运行中的存档下追加新保存点）。
#[derive(Debug, Deserialize)]
pub struct SaveSessionRequest {
    /// 可选的本次保存名称或备注（如「建完电池线」）。
    #[serde(default)]
    pub label: Option<String>,
    /// 本次保存来源分类（默认 `manual`）。
    #[serde(default)]
    pub kind: Option<SaveSnapshotKind>,
}

/// `POST /api/session/save` 响应体。
#[derive(Debug, Serialize)]
pub struct SaveSessionResponse {
    /// 所属第一层存档槽位元信息。
    pub slot: SaveSlotMeta,
    /// 新落盘的第二层快照元信息。
    pub snapshot: SnapshotMeta,
    /// 保存提交后当前活跃会话的权威状态版本号。
    pub state_rev: u64,
    /// 保存提交后已落盘覆盖的状态版本号。
    pub saved_rev: u64,
    /// 保存提交后当前会话是否仍有未保存修改。
    pub dirty: bool,
}

/// `POST /api/session/close` 响应体。
#[derive(Debug, Serialize)]
pub struct CloseSessionResponse {
    /// 关闭确认标志。
    pub closed: bool,
}

/// `POST /api/session/load`：从磁盘读取指定存档的最新或指定历史快照，并激活实时游戏会话。
pub async fn load_session(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoadSessionRequest>,
) -> Result<Json<SessionSnapshot>, ApiError> {
    let store = state.save_store();
    let save_id = req.save_id.clone();
    let snapshot_id = req.snapshot_id.clone();
    let loaded = tokio::task::spawn_blocking(move || store.load(&save_id, snapshot_id.as_deref()))
        .await
        .map_err(|err| ApiError::Internal(format!("读取存档快照任务异常中断：{err}")))?
        .map_err(map_store_error)?;

    let state_bg = Arc::clone(&state);
    let paused = req.paused;
    let snapshot =
        tokio::task::spawn_blocking(move || state_bg.session.load_from_snapshot(loaded, paused))
            .await
            .map_err(|err| ApiError::Internal(format!("激活游戏会话异常中断：{err}")))?
            .map_err(ApiError::BadRequest)?;

    Ok(Json(snapshot))
}

/// `POST /api/session/save`：在当前运行中的存档下追加一条新时间线快照（不跨总存档）。
pub async fn save_session(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SaveSessionRequest>,
) -> Result<Json<SaveSessionResponse>, ApiError> {
    let captured = state
        .session
        .capture_state()
        .map_err(ApiError::BadRequest)?;
    let target_id = captured
        .save_id
        .ok_or_else(|| ApiError::BadRequest("当前存档已不存在，无法保存".to_string()))?;
    let store = state.save_store();
    let kind = req.kind.unwrap_or(SaveSnapshotKind::Manual);
    let label = req
        .label
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            Some(match kind {
                SaveSnapshotKind::Manual => "手动保存".to_string(),
                SaveSnapshotKind::Auto => "自动存档".to_string(),
            })
        });

    let captured_session_id = captured.session_id.clone();
    let captured_state_rev = captured.state_rev;

    let saved = tokio::task::spawn_blocking(move || {
        store.append_snapshot(
            &target_id,
            None,
            kind,
            label,
            captured.active_region,
            captured.active_zones,
            captured.regions,
            captured.histories,
            captured.tick,
        )
    })
    .await
    .map_err(|err| ApiError::Internal(format!("落盘保存任务异常中断：{err}")))?
    .map_err(map_store_error)?;

    let (state_rev, saved_rev, dirty) = state
        .session
        .mark_saved(
            &captured_session_id,
            captured_state_rev,
            saved.slot.id.clone(),
            saved.slot.name.clone(),
            saved.snapshot.id.clone(),
        )
        .unwrap_or((captured_state_rev, captured_state_rev, false));
    Ok(Json(SaveSessionResponse {
        slot: saved.slot,
        snapshot: saved.snapshot,
        state_rev,
        saved_rev,
        dirty,
    }))
}

/// `POST /api/session/close`：关闭当前活跃的游戏会话，并通知所有已连接客户端进入空闲态。
pub async fn close_session(State(state): State<Arc<AppState>>) -> Json<CloseSessionResponse> {
    state.session.close();
    Json(CloseSessionResponse { closed: true })
}

/// `GET /api/session/ws`：升级为局内实时全双工 WebSocket 连接。
pub async fn session_ws(
    State(state): State<Arc<AppState>>,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws_connection(state, socket))
}

/// 处理唯一活跃 WebSocket 客户端连接（新连接自动接管并关闭旧连接）：
/// 1. 维护当前查看视角订阅与已下发的 `(session_id, layout_rev)` 检查点；
/// 2. 连上即推送 `idle` 或 `snapshot + frame`；
/// 3. 循环响应服务端内部信号、接管关闭信号与客户端控制命令，广播滞后时按检查点补齐生命周期变化。
async fn handle_ws_connection(state: Arc<AppState>, mut socket: WebSocket) {
    let (conn_id, mut kicked_rx) = state.session.register_ws_connection();
    let mut rx = state.session.subscribe_signals();
    let mut view: Option<ViewSubscription> = state.session.default_view();
    let mut sent_checkpoint: Option<(String, u64)> = None;

    if push_initial_state(&state, &mut socket, &mut view, &mut sent_checkpoint)
        .await
        .is_err()
    {
        state.session.unregister_ws_connection(conn_id);
        return;
    }

    loop {
        tokio::select! {
            _ = &mut kicked_rx => {
                tracing::info!(conn_id, "单人会话已被新 WebSocket 连接接管，主动关闭旧连接");
                let _ = socket.send(Message::Close(None)).await;
                break;
            }
            recv = rx.recv() => {
                match recv {
                    Ok(signal) => {
                        if handle_signal(&state, &mut socket, &mut view, &mut sent_checkpoint, signal).await.is_err() {
                            break;
                        }
                    }
                    Err(RecvError::Lagged(skipped)) => {
                        tracing::debug!(skipped, "WebSocket 客户端消费滞后，按检查点同步最新生命周期与帧");
                        if resync_after_lag(&state, &mut socket, &mut view, &mut sent_checkpoint).await.is_err() {
                            break;
                        }
                    }
                    Err(RecvError::Closed) => break,
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        if handle_client_text(&state, &mut socket, &mut view, &text).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        if socket.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }
        }
    }

    state.session.unregister_ws_connection(conn_id);
}

/// 广播队列滞后时，根据本地已下发检查点补发 `Idle`、`Snapshot + Frame` 或最新 `Frame`。
async fn resync_after_lag(
    state: &Arc<AppState>,
    socket: &mut WebSocket,
    view: &mut Option<ViewSubscription>,
    sent_checkpoint: &mut Option<(String, u64)>,
) -> Result<(), axum::Error> {
    let Some(snapshot) = state.session.snapshot() else {
        *view = None;
        if sent_checkpoint.take().is_some() {
            send_msg(socket, &ServerMessage::Idle).await?;
        }
        return Ok(());
    };

    let current_cp = (snapshot.session_id.clone(), snapshot.layout_rev);
    let session_changed = sent_checkpoint
        .as_ref()
        .is_none_or(|(sid, _)| *sid != current_cp.0);
    let needs_snapshot = sent_checkpoint.as_ref() != Some(&current_cp);

    if needs_snapshot {
        if session_changed || view.is_none() {
            *view = Some(ViewSubscription {
                region: snapshot.default_region,
                zone: snapshot.default_zone.clone(),
                inspect: None,
            });
        }
        let sub = view.as_ref().expect("视角已初始化");
        send_msg(socket, &ServerMessage::Snapshot(Box::new(snapshot))).await?;
        *sent_checkpoint = Some(current_cp);
        if let Some(frame) = state.session.project_frame(sub) {
            send_msg(socket, &ServerMessage::Frame(Box::new(frame))).await?;
        }
        return Ok(());
    }

    if let Some(sub) = view.as_ref()
        && let Some(frame) = state.session.project_frame(sub)
    {
        send_msg(socket, &ServerMessage::Frame(Box::new(frame))).await?;
    }
    Ok(())
}

/// 连接建立或切换存档后，向当前连接下发初始状态（`idle` 或 `snapshot + frame`）并记录检查点。
async fn push_initial_state(
    state: &Arc<AppState>,
    socket: &mut WebSocket,
    view: &mut Option<ViewSubscription>,
    sent_checkpoint: &mut Option<(String, u64)>,
) -> Result<(), axum::Error> {
    let Some(snapshot) = state.session.snapshot() else {
        *view = None;
        *sent_checkpoint = None;
        return send_msg(socket, &ServerMessage::Idle).await;
    };
    let cp = (snapshot.session_id.clone(), snapshot.layout_rev);
    let sub = view.get_or_insert_with(|| ViewSubscription {
        region: snapshot.default_region,
        zone: snapshot.default_zone.clone(),
        inspect: None,
    });
    send_msg(socket, &ServerMessage::Snapshot(Box::new(snapshot))).await?;
    *sent_checkpoint = Some(cp);
    if let Some(frame) = state.session.project_frame(sub) {
        send_msg(socket, &ServerMessage::Frame(Box::new(frame))).await?;
    }
    Ok(())
}

/// 响应服务端内部广播信号并按当前视角推送消息。
async fn handle_signal(
    state: &Arc<AppState>,
    socket: &mut WebSocket,
    view: &mut Option<ViewSubscription>,
    sent_checkpoint: &mut Option<(String, u64)>,
    signal: SessionSignal,
) -> Result<(), axum::Error> {
    match signal {
        SessionSignal::Tick { .. } => {
            if let Some(sub) = view.as_ref()
                && let Some(frame) = state.session.project_frame(sub)
            {
                send_msg(socket, &ServerMessage::Frame(Box::new(frame))).await?;
            }
            Ok(())
        }
        SessionSignal::SnapshotChanged {
            session_replaced, ..
        } => {
            if session_replaced || view.is_none() {
                *view = state.session.default_view();
            }
            push_initial_state(state, socket, view, sent_checkpoint).await
        }
        SessionSignal::AutoSaved {
            save_id,
            snapshot_id,
            tick,
            saved_rev,
            dirty,
        } => {
            send_msg(
                socket,
                &ServerMessage::AutoSaved {
                    save_id,
                    snapshot_id,
                    tick,
                    saved_rev,
                    dirty,
                },
            )
            .await
        }
        SessionSignal::Closed => {
            *view = None;
            *sent_checkpoint = None;
            send_msg(socket, &ServerMessage::Idle).await
        }
    }
}

/// 解析并执行本条连接上行发送的视角订阅或局内操作命令，并按需回发有序 `ack`。
async fn handle_client_text(
    state: &Arc<AppState>,
    socket: &mut WebSocket,
    view: &mut Option<ViewSubscription>,
    text: &str,
) -> Result<(), axum::Error> {
    let msg = match serde_json::from_str::<ClientMessage>(text) {
        Ok(parsed) => parsed,
        Err(err) => {
            return send_msg(
                socket,
                &ServerMessage::Ack {
                    req_id: None,
                    ok: false,
                    error: Some(format!("消息格式不合法：{err}")),
                    layout_rev: None,
                },
            )
            .await;
        }
    };

    match msg {
        ClientMessage::Ping => send_msg(socket, &ServerMessage::Pong).await,
        ClientMessage::Subscribe {
            req_id,
            region,
            zone,
            inspect,
        } => match state
            .session
            .resolve_subscription(region, zone.as_deref(), inspect)
        {
            Ok((next_view, layout_rev)) => {
                *view = Some(next_view.clone());
                if req_id.is_some() {
                    send_msg(
                        socket,
                        &ServerMessage::Ack {
                            req_id,
                            ok: true,
                            error: None,
                            layout_rev: Some(layout_rev),
                        },
                    )
                    .await?;
                }
                if let Some(frame) = state.session.project_frame(&next_view) {
                    send_msg(socket, &ServerMessage::Frame(Box::new(frame))).await?;
                }
                Ok(())
            }
            Err(reason) => {
                send_msg(
                    socket,
                    &ServerMessage::Ack {
                        req_id,
                        ok: false,
                        error: Some(reason),
                        layout_rev: None,
                    },
                )
                .await
            }
        },
        ClientMessage::Playback {
            req_id,
            paused,
            speed,
        } => send_command_ack(socket, req_id, state.session.set_playback(paused, speed)).await,
        ClientMessage::Step { req_id, ticks } => {
            let state_bg = Arc::clone(state);
            let res = tokio::task::spawn_blocking(move || state_bg.session.step_ticks(ticks))
                .await
                .unwrap_or_else(|err| Err(format!("步进任务异常中断：{err}")));
            send_command_ack(socket, req_id, res).await
        }
        ClientMessage::AdjustWarehouse {
            req_id,
            region,
            item,
            set,
            delta,
        } => {
            let target_region = region
                .or_else(|| view.as_ref().map(|v| v.region))
                .or_else(|| state.session.default_view().map(|v| v.region));
            let res = match target_region {
                Some(rid) => state.session.adjust_warehouse(rid, item, set, delta),
                None => Err("当前未加载游戏存档".to_string()),
            };
            send_command_ack(socket, req_id, res).await
        }
    }
}

/// 将命令执行结果统一包装为 `ServerMessage::Ack` 下发。
async fn send_command_ack(
    socket: &mut WebSocket,
    req_id: Option<String>,
    result: Result<u64, String>,
) -> Result<(), axum::Error> {
    let msg = match result {
        Ok(layout_rev) => ServerMessage::Ack {
            req_id,
            ok: true,
            error: None,
            layout_rev: Some(layout_rev),
        },
        Err(reason) => ServerMessage::Ack {
            req_id,
            ok: false,
            error: Some(reason),
            layout_rev: None,
        },
    };
    send_msg(socket, &msg).await
}

/// 将服务端消息序列化为 JSON 文本帧发送到 WebSocket。
async fn send_msg(socket: &mut WebSocket, msg: &ServerMessage) -> Result<(), axum::Error> {
    let Ok(payload) = serde_json::to_string(msg) else {
        return Ok(());
    };
    socket.send(Message::Text(payload.into())).await
}
