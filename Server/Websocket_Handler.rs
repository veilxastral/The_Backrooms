//! WebSocket upgrade handler and per-connection read/write loops.

use crate::filter::TokenBucket;
use crate::state::{AppState, OUTBOUND_CHANNEL_CAP};
use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;
use backrooms_core::proto::{ClientMsg, ServerMsg};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;

const MAX_WS_MESSAGE_BYTES: usize = 64 * 1024;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.max_message_size(MAX_WS_MESSAGE_BYTES)
        .max_frame_size(MAX_WS_MESSAGE_BYTES)
        .on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let conn_id = state.allocate_conn_id();
    let (mut ws_tx, mut ws_rx) = socket.split();
    let (out_tx, mut out_rx) = mpsc::channel::<ServerMsg>(OUTBOUND_CHANNEL_CAP);
    let mut shutdown_rx = state.subscribe_shutdown();

    let writer_task = tokio::spawn(async move {
        while let Some(msg) = out_rx.recv().await {
            let payload = match serde_json::to_string(&msg) {
                Ok(s) => s,
                Err(_) => continue,
            };
            if ws_tx.send(Message::Text(payload.into())).await.is_err() {
                break;
            }
        }
        let _ = ws_tx
            .send(Message::Close(Some(CloseFrame {
                code: axum::extract::ws::close_code::NORMAL,
                reason: "connection closing".into(),
            })))
            .await;
    });

    let mut authed_player_id: Option<u32> = None;
    let mut ingress_limiter = TokenBucket::new(160.0, 120.0);

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                break;
            }
            next = ws_rx.next() => {
                let Some(Ok(frame)) = next else {
                    break;
                };
                match frame {
                    Message::Text(text) => {
                        if !ingress_limiter.try_consume(1.0) {
                            let _ = out_tx.try_send(ServerMsg::Error {
                                code: "RATE_LIMITED".to_string(),
                                message: "Too many requests.".to_string(),
                            });
                            continue;
                        }
                        let decoded: ClientMsg = match serde_json::from_str(&text) {
                            Ok(msg) => msg,
                            Err(err) => {
                                let _ = out_tx.try_send(ServerMsg::Error {
                                    code: "BAD_MESSAGE".to_string(),
                                    message: format!("Invalid JSON message: {err}"),
                                });
                                continue;
                            }
                        };
                        if let Some(pid) = state.handle_message(conn_id, authed_player_id, &out_tx, decoded) {
                            authed_player_id = Some(pid);
                        }
                    }
                    Message::Close(_) => break,
                    Message::Binary(_) => {
                        let _ = out_tx.try_send(ServerMsg::Error {
                            code: "UNSUPPORTED_FRAME".to_string(),
                            message: "Binary frames are not supported; send JSON text frames.".to_string(),
                        });
                    }
                    // Ping/Pong frames are answered automatically by axum/tungstenite.
                    Message::Ping(_) | Message::Pong(_) => {}
                }
            }
        }
    }

    if let Some(pid) = authed_player_id {
        state.on_disconnect(pid, conn_id);
    }
    drop(out_tx);
    let _ = writer_task.await;
    state.release_conn();
}
