//! Lightweight non-blocking WebSocket worker thread for authoritative online multiplayer.
//! Supports reconnect tokens, live RTT pings, lobby RPCs, and 20 Hz gameplay input streaming.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use backrooms_core::proto::{ClientMsg, HazmatColor, ServerMsg, PROTOCOL_VERSION};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{connect, Message, WebSocket};

use crate::state::{AppMode, ClientState};

pub struct NetClient {
    tx: Sender<ClientMsg>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl NetClient {
    pub fn spawn(
        url: String,
        player_name: String,
        color: HazmatColor,
        state: Arc<Mutex<ClientState>>,
    ) -> Self {
        let (tx, rx) = mpsc::channel::<ClientMsg>();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_clone = stop.clone();

        let handle = thread::Builder::new()
            .name("backrooms-net".into())
            .spawn(move || {
                run_network_loop(url, player_name, color, state, rx, stop_clone);
            })
            .expect("spawn net thread");

        Self {
            tx,
            stop,
            handle: Some(handle),
        }
    }

    pub fn send(&self, msg: ClientMsg) {
        let _ = self.tx.send(msg);
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn set_nonblocking(ws: &mut WebSocket<MaybeTlsStream<std::net::TcpStream>>) {
    match ws.get_mut() {
        MaybeTlsStream::Plain(s) => {
            let _ = s.set_nonblocking(true);
        }
        MaybeTlsStream::Rustls(s) => {
            let _ = s.sock.set_nonblocking(true);
        }
        _ => {}
    }
}

fn run_network_loop(
    url: String,
    player_name: String,
    color: HazmatColor,
    state: Arc<Mutex<ClientState>>,
    rx: Receiver<ClientMsg>,
    stop: Arc<AtomicBool>,
) {
    // Keep `ring` for Android NDK cross-builds without requiring cmake/nasm; migrate to aws-lc-rs later for PQ TLS.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let mut reconnect_token: Option<String> = None;
    let start_epoch = Instant::now();

    while !stop.load(Ordering::Acquire) {
        if let Ok(mut st) = state.lock() {
            st.mode = AppMode::Connecting;
            st.connected = false;
            st.error_msg.clear();
        }

        let mut ws = match connect(&url) {
            Ok((socket, _)) => socket,
            Err(e) => {
                if let Ok(mut st) = state.lock() {
                    st.connected = false;
                    st.mode = AppMode::Error;
                    st.error_msg = format!("Sunucu bağlantısı kurulamadı: {e}");
                }
                // Wait briefly before retry unless stopped.
                for _ in 0..20 {
                    if stop.load(Ordering::Acquire) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(120));
                }
                continue;
            }
        };

        set_nonblocking(&mut ws);

        // Send Hello handshake immediately
        let hello = ClientMsg::Hello {
            protocol_version: PROTOCOL_VERSION,
            player_name: player_name.clone(),
            color,
            reconnect_token: reconnect_token.clone(),
        };
        if let Ok(txt) = serde_json::to_string(&hello) {
            let _ = ws.send(Message::Text(txt.into()));
        }

        let mut last_ping = Instant::now();
        let mut last_input = Instant::now();
        let mut last_rooms_poll = Instant::now();

        while !stop.load(Ordering::Acquire) {
            // 1. Flush outgoing UI commands
            while let Ok(msg) = rx.try_recv() {
                if let Ok(txt) = serde_json::to_string(&msg) {
                    if ws.send(Message::Text(txt.into())).is_err() {
                        break;
                    }
                }
            }

            // 2. Send 20 Hz gameplay input while playing online
            if last_input.elapsed() >= Duration::from_millis(50) {
                last_input = Instant::now();
                let maybe_input = state.lock().ok().and_then(|mut st| {
                    if st.mode == AppMode::OnlinePlaying && st.connected {
                        Some(st.input.drain_to_proto())
                    } else {
                        None
                    }
                });
                if let Some(input) = maybe_input {
                    if let Ok(txt) = serde_json::to_string(&ClientMsg::Input { input }) {
                        if ws.send(Message::Text(txt.into())).is_err() {
                            break;
                        }
                    }
                }
            }

            // 3. Periodic RTT ping
            if last_ping.elapsed() >= Duration::from_secs(2) {
                last_ping = Instant::now();
                let ms = start_epoch.elapsed().as_millis() as u64;
                if let Ok(txt) = serde_json::to_string(&ClientMsg::Ping { client_ms: ms }) {
                    let _ = ws.send(Message::Text(txt.into()));
                }
            }

            // 4. Refresh room browser list gently when idle in online lobby without a room
            if last_rooms_poll.elapsed() >= Duration::from_secs(4) {
                last_rooms_poll = Instant::now();
                let needs_rooms = state
                    .lock()
                    .ok()
                    .map(|st| st.connected && st.mode == AppMode::OnlineLobby && st.room.is_none())
                    .unwrap_or(false);
                if needs_rooms {
                    if let Ok(txt) = serde_json::to_string(&ClientMsg::ListRooms) {
                        let _ = ws.send(Message::Text(txt.into()));
                    }
                }
            }

            // 5. Read incoming server frames
            let mut disconnected = false;
            loop {
                match ws.read() {
                    Ok(Message::Text(txt)) => {
                        if let Ok(msg) = serde_json::from_str::<ServerMsg>(&txt) {
                            handle_server_msg(msg, &state, &mut reconnect_token, start_epoch);
                        }
                    }
                    Ok(Message::Ping(p)) => {
                        let _ = ws.send(Message::Pong(p));
                    }
                    Ok(Message::Close(_)) => {
                        disconnected = true;
                        break;
                    }
                    Ok(_) => {}
                    Err(tungstenite::Error::Io(ref e))
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            || e.kind() == std::io::ErrorKind::TimedOut =>
                    {
                        break;
                    }
                    Err(_) => {
                        disconnected = true;
                        break;
                    }
                }
            }

            if disconnected {
                break;
            }
            thread::sleep(Duration::from_millis(8));
        }

        let _ = ws.close(None);
        if stop.load(Ordering::Acquire) {
            return;
        }
        if let Ok(mut st) = state.lock() {
            st.connected = false;
        }
        thread::sleep(Duration::from_millis(900));
    }
}

fn handle_server_msg(
    msg: ServerMsg,
    state: &Arc<Mutex<ClientState>>,
    reconnect_token: &mut Option<String>,
    start_epoch: Instant,
) {
    let Ok(mut st) = state.lock() else {
        return;
    };
    match msg {
        ServerMsg::Welcome {
            player_id,
            reconnect_token: tok,
            ..
        } => {
            st.connected = true;
            st.player_id = player_id;
            st.error_msg.clear();
            *reconnect_token = Some(tok);
            if st.mode == AppMode::Connecting || st.mode == AppMode::Error {
                st.mode = AppMode::OnlineLobby;
            }
        }
        ServerMsg::RoomList { rooms } => {
            st.rooms = rooms;
        }
        ServerMsg::RoomJoined { snapshot } => {
            st.world_seed = snapshot.settings.seed;
            st.biome_lock = snapshot.settings.biome_lock;
            st.match_mode = snapshot.settings.mode;
            st.match_difficulty = snapshot.settings.difficulty;
            st.chat_feed.clear();
            for entry in &snapshot.recent_chat {
                st.push_chat(entry.clone());
            }
            st.room = Some(snapshot);
            if st.mode != AppMode::OnlinePlaying {
                st.mode = AppMode::OnlineLobby;
            }
        }
        ServerMsg::RoomUpdated { snapshot } => {
            if snapshot.phase == backrooms_core::proto::RoomPhase::Lobby
                && st.mode == AppMode::OnlinePlaying
            {
                st.clear_match_state();
                st.mode = AppMode::OnlineLobby;
            }
            st.room = Some(snapshot);
        }
        ServerMsg::RoomLeft => {
            st.room = None;
            st.clear_match_state();
            st.mode = AppMode::OnlineLobby;
        }
        ServerMsg::ChatMessage { entry } => {
            st.push_chat(entry);
        }
        ServerMsg::MatchStarted {
            seed,
            biome_lock,
            mode,
            difficulty,
        } => {
            st.clear_match_state();
            st.world_seed = seed;
            st.biome_lock = biome_lock;
            st.match_mode = mode;
            st.match_difficulty = difficulty;
            st.mode = AppMode::OnlinePlaying;
        }
        ServerMsg::WorldState { snapshot } => {
            st.apply_snapshot(snapshot);
            if st.mode != AppMode::Ended {
                st.mode = AppMode::OnlinePlaying;
            }
        }
        ServerMsg::MatchEnded { stats } => {
            st.stats = Some(stats);
            st.mode = AppMode::Ended;
        }
        ServerMsg::Error { message, .. } => {
            st.error_msg = message;
        }
        ServerMsg::Pong { client_ms, .. } => {
            let now_ms = start_epoch.elapsed().as_millis() as u64;
            if now_ms >= client_ms {
                st.rtt_ms = (now_ms - client_ms) as u32;
            }
        }
    }
}
