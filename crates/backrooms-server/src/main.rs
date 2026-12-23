//! Authoritative multiplayer server binary for BACKROOMS: LIMINAL.

use backrooms_core::proto::PROTOCOL_VERSION;
use backrooms_server::{AppState, ServerConfig, serve_listener};
use std::env;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr: SocketAddr = format!("{host}:{port}").parse()?;

    let listener = TcpListener::bind(addr).await?;
    let local_addr = listener.local_addr()?;
    let state = AppState::new(ServerConfig::default());

    eprintln!(
        "backrooms-server v{} listening on http://{} (ws://{}/ws, protocol v{}, 20 Hz)",
        env!("CARGO_PKG_VERSION"),
        local_addr,
        local_addr,
        PROTOCOL_VERSION
    );

    serve_listener(listener, state, shutdown_signal()).await?;
    eprintln!("backrooms-server shut down cleanly.");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            eprintln!("Received Ctrl+C; draining connections...");
        }
        _ = terminate => {
            eprintln!("Received SIGTERM; draining connections...");
        }
    }
}
