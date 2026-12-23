//! Library surface for the authoritative BACKROOMS: LIMINAL multiplayer server.

#[path = "Content_Filter.rs"]
pub mod filter;
#[path = "Server_State.rs"]
pub mod state;
#[path = "Websocket_Handler.rs"]
pub mod ws;

use axum::extract::State;
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
pub use state::{AppState, HealthResponse, ServerConfig, spawn_cleanup_task};
use tokio::net::TcpListener;

/// Builds the Axum router exposing `/healthz`, `/api/rooms`, and `/ws`.
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz_handler))
        .route("/api/rooms", get(rooms_handler))
        .route("/ws", get(ws::ws_handler))
        .with_state(state)
}

async fn healthz_handler(State(state): State<AppState>) -> Response {
    let mut resp = Json(state.health()).into_response();
    attach_cors_headers(resp.headers_mut());
    resp
}

async fn rooms_handler(State(state): State<AppState>) -> Response {
    let mut resp = Json(state.list_public_rooms()).into_response();
    attach_cors_headers(resp.headers_mut());
    resp
}

fn attach_cors_headers(headers: &mut axum::http::HeaderMap) {
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
}

/// Runs the server on an already-bound `TcpListener` until `shutdown` resolves.
pub async fn serve_listener<F>(
    listener: TcpListener,
    state: AppState,
    shutdown: F,
) -> std::io::Result<()>
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    let cleanup = spawn_cleanup_task(state.clone());
    let app = build_router(state.clone());
    let shutdown_state = state.clone();
    let result = axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            shutdown.await;
            shutdown_state.trigger_shutdown();
        })
        .await;
    state.trigger_shutdown();
    let _ = cleanup.await;
    result
}
