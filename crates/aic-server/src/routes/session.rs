//! 游戏会话生命周期 HTTP 接口与单人唯一实时 WebSocket 通道。
//!
//! HTTP 与 WebSocket 都只向 `GameRuntime` 的命令队列提交操作；当前视角、会话身份与
//! 接管关系保存在状态所有者内，连接任务不持有可直接修改的游戏状态。

use std::sync::Arc;

use aic_data::RegionId;
use aic_game::{ClientMessage, ProductionReport, SaveSessionOutcome, ServerMessage, SessionLayout};
use axum::Json;
use axum::extract::Query;
use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot};

use crate::AppState;
use crate::error::ApiError;

/// 单人会话被新 WebSocket 连接接管时下发的专用关闭码（客户端收到后应停止自动重连）。
pub const WS_CLOSE_SUPERSEDED: u16 = 4001;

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

/// `POST /api/session/save` 请求体（仅在当前运行中的存档下追加手动保存点）。
#[derive(Debug, Deserialize)]
pub struct SaveSessionRequest {
    /// 可选的本次保存名称或备注（如「建完电池线」）。
    #[serde(default)]
    pub label: Option<String>,
}

/// `POST /api/session/close` 响应体。
#[derive(Debug, Serialize)]
pub struct CloseSessionResponse {
    /// 关闭确认标志。
    pub closed: bool,
}

/// `GET /api/session/report` 查询参数。
#[derive(Debug, Default, Deserialize)]
pub struct ProductionReportQuery {
    /// 报表地区；省略时使用当前会话默认查看地区。
    #[serde(default)]
    pub region: Option<RegionId>,
}

/// `POST /api/session/load`：从磁盘读取指定存档的最新或指定历史快照，并激活实时游戏会话。
pub async fn load_session(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoadSessionRequest>,
) -> Result<Json<SessionLayout>, ApiError> {
    let layout = state
        .game
        .load_save(req.save_id, req.snapshot_id, req.paused)
        .await?;
    Ok(Json(layout))
}

/// `POST /api/session/save`：在当前运行中的存档下追加一条新手动快照。
pub async fn save_session(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SaveSessionRequest>,
) -> Result<Json<SaveSessionOutcome>, ApiError> {
    let outcome = state.game.save_active_session(req.label).await?;
    Ok(Json(outcome))
}

/// `POST /api/session/close`：先保存当前状态，成功后再关闭会话并通知连接进入空闲态。
pub async fn close_session(
    State(state): State<Arc<AppState>>,
) -> Result<Json<CloseSessionResponse>, ApiError> {
    state.game.close_session().await?;
    Ok(Json(CloseSessionResponse { closed: true }))
}

/// `GET /api/session/report`：汇总当前会话中指定地区的历史曲线、现状与理论值。
pub async fn production_report(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ProductionReportQuery>,
) -> Result<Json<ProductionReport>, ApiError> {
    let report = state.game.production_report(query.region).await?;
    Ok(Json(report))
}

/// `GET /api/session/ws`：升级为局内实时全双工 WebSocket 连接。
pub async fn session_ws(
    State(state): State<Arc<AppState>>,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws_connection(state, socket))
}

/// 连接只负责搬运消息。快照、帧、回执与自动存档通知都由状态所有者生成。
async fn handle_ws_connection(state: Arc<AppState>, mut socket: WebSocket) {
    let (outbound, mut outbound_rx) = mpsc::unbounded_channel::<ServerMessage>();
    let (kick, mut kicked_rx) = oneshot::channel();
    let Ok(conn_id) = state.game.connect_ws(outbound, kick).await else {
        return;
    };

    loop {
        tokio::select! {
            _ = &mut kicked_rx => {
                tracing::info!(conn_id, "单人会话已被新 WebSocket 连接接管，发送 4001 关闭旧连接");
                send_superseded_close(&mut socket).await;
                break;
            }
            message = outbound_rx.recv() => {
                let Some(message) = message else {
                    // 接管时发送端先发 kick 再关闭队列；即使 select 先选到这里，
                    // 也必须让旧客户端收到 4001，而不是误判成普通断线。
                    if kicked_rx.try_recv().is_ok() {
                        send_superseded_close(&mut socket).await;
                    }
                    break;
                };
                if send_msg(&mut socket, &message).await.is_err() {
                    break;
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        match serde_json::from_str::<ClientMessage>(&text) {
                            Ok(message) => state.game.send_ws_message(conn_id, message),
                            Err(err) => {
                                let ack = ServerMessage::Ack {
                                    req_id: None,
                                    ok: false,
                                    error: Some(format!("消息格式不合法：{err}")),
                                    layout_rev: None,
                                };
                                if send_msg(&mut socket, &ack).await.is_err() {
                                    break;
                                }
                            }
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

    state.game.disconnect_ws(conn_id);
}

/// 向被新连接接管的旧连接发送专用关闭帧。
async fn send_superseded_close(socket: &mut WebSocket) {
    let _ = socket
        .send(Message::Close(Some(CloseFrame {
            code: WS_CLOSE_SUPERSEDED,
            reason: "superseded".into(),
        })))
        .await;
}

/// 将服务端消息序列化为 JSON 文本帧发送到 WebSocket。
async fn send_msg(socket: &mut WebSocket, msg: &ServerMessage) -> Result<(), axum::Error> {
    let Ok(payload) = serde_json::to_string(msg) else {
        return Ok(());
    };
    socket.send(Message::Text(payload.into())).await
}
