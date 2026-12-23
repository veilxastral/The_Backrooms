//! End-to-end multi-client WebSocket and HTTP integration tests for backrooms-server.

use backrooms_core::proto::{
    ClientMsg, Difficulty, GameMode, HazmatColor, PROTOCOL_VERSION, PlayerInput, QuickPingKind,
    RoomPhase, RoomSettings, ServerMsg,
};
use backrooms_core::world::{
    BiomeId, CELL_SIZE, CHUNK_SIZE, ChunkCoord, WorldCache,
};
use backrooms_server::{AppState, ServerConfig, serve_listener};
use futures_util::{SinkExt, StreamExt};
use std::collections::{HashMap, HashSet, VecDeque};
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

type WsClient = WebSocketStream<MaybeTlsStream<TcpStream>>;

struct TestServer {
    addr: SocketAddr,
    shutdown_tx: Option<oneshot::Sender<()>>,
    handle: Option<tokio::task::JoinHandle<()>>,
}

impl TestServer {
    async fn start(config: ServerConfig) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("local_addr");
        let state = AppState::new(config);
        let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
        let handle = tokio::spawn(async move {
            let _ = serve_listener(listener, state, async move {
                let _ = shutdown_rx.await;
            })
            .await;
        });
        Self {
            addr,
            shutdown_tx: Some(shutdown_tx),
            handle: Some(handle),
        }
    }

    fn ws_url(&self) -> String {
        format!("ws://{}/ws", self.addr)
    }

    async fn http_get_json(&self, path: &str) -> (u16, serde_json::Value) {
        let mut stream = TcpStream::connect(self.addr).await.expect("http connect");
        let req = format!(
            "GET {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            self.addr
        );
        stream.write_all(req.as_bytes()).await.expect("http write");
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).await.expect("http read");
        let text = String::from_utf8(raw).expect("utf8 response");
        let (headers, body) = text.split_once("\r\n\r\n").expect("http split");
        let status_line = headers.lines().next().expect("status line");
        let status: u16 = status_line
            .split_whitespace()
            .nth(1)
            .expect("status code")
            .parse()
            .expect("parse status");
        let json: serde_json::Value = serde_json::from_str(body).expect("json body");
        (status, json)
    }

    async fn shutdown(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(h) = self.handle.take() {
            let _ = tokio::time::timeout(Duration::from_secs(3), h).await;
        }
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

async fn connect_ws(url: &str) -> WsClient {
    let (stream, _) = connect_async(url).await.expect("ws connect");
    stream
}

async fn send_msg(ws: &mut WsClient, msg: &ClientMsg) {
    let text = serde_json::to_string(msg).expect("serialize ClientMsg");
    ws.send(Message::Text(text.into())).await.expect("ws send");
}

async fn recv_msg(ws: &mut WsClient, timeout_dur: Duration) -> ServerMsg {
    let deadline = tokio::time::sleep(timeout_dur);
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            _ = &mut deadline => panic!("timed out waiting for ServerMsg after {timeout_dur:?}"),
            item = ws.next() => {
                match item {
                    Some(Ok(Message::Text(txt))) => {
                        return serde_json::from_str(&txt).expect("deserialize ServerMsg");
                    }
                    Some(Ok(Message::Ping(_))) | Some(Ok(Message::Pong(_))) => continue,
                    other => panic!("unexpected ws frame while awaiting ServerMsg: {other:?}"),
                }
            }
        }
    }
}

async fn recv_until<F, T>(ws: &mut WsClient, timeout_dur: Duration, mut pred: F) -> T
where
    F: FnMut(ServerMsg) -> Option<T>,
{
    let start = Instant::now();
    while start.elapsed() < timeout_dur {
        let left = timeout_dur.saturating_sub(start.elapsed());
        let msg = recv_msg(ws, left).await;
        if let Some(val) = pred(msg) {
            return val;
        }
    }
    panic!("timed out waiting for matching ServerMsg after {timeout_dur:?}");
}

async fn hello(ws: &mut WsClient, name: &str, color: HazmatColor, token: Option<String>) -> (u32, String) {
    send_msg(
        ws,
        &ClientMsg::Hello {
            protocol_version: PROTOCOL_VERSION,
            player_name: name.to_string(),
            color,
            reconnect_token: token,
        },
    )
    .await;
    recv_until(ws, Duration::from_secs(3), |m| match m {
        ServerMsg::Welcome {
            player_id,
            reconnect_token,
            ..
        } => Some((player_id, reconnect_token)),
        other => panic!("expected Welcome, got {other:?}"),
    })
    .await
}

/// Computes a shortest open-cell path from spawn (slot 0) to the nearest open tile in an adjacent chunk.
fn bfs_path_to_adjacent_chunk(seed: u64, biome_lock: Option<BiomeId>) -> (ChunkCoord, Vec<(f32, f32)>) {
    let mut cache = WorldCache::new(seed, biome_lock, 32);
    let (sx, sz) = cache.spawn_point(0);
    let start_chunk = ChunkCoord::from_world(sx, sz);
    let start_cell = ((sx / CELL_SIZE).floor() as i32, (sz / CELL_SIZE).floor() as i32);

    let mut queue = VecDeque::new();
    let mut came_from: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    let mut visited = HashSet::new();
    queue.push_back(start_cell);
    visited.insert(start_cell);

    let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut goal = None;

    while let Some((cx, cz)) = queue.pop_front() {
        let chunk_x = cx.div_euclid(CHUNK_SIZE);
        let chunk_z = cz.div_euclid(CHUNK_SIZE);
        if (chunk_x != start_chunk.cx || chunk_z != start_chunk.cz)
            && ((cx + 1) as f32 * CELL_SIZE >= 0.0 || (cx) as f32 * CELL_SIZE <= 0.0)
        {
            goal = Some((cx, cz));
            break;
        }
        if (cx - start_cell.0).abs() > 40 || (cz - start_cell.1).abs() > 40 {
            continue;
        }
        for (dx, dz) in dirs {
            let next = (cx + dx, cz + dz);
            if !visited.insert(next) {
                continue;
            }
            let wx = (next.0 as f32 + 0.5) * CELL_SIZE;
            let wz = (next.1 as f32 + 0.5) * CELL_SIZE;
            if !cache.is_solid_world(wx, wz) {
                came_from.insert(next, (cx, cz));
                queue.push_back(next);
            }
        }
    }

    let mut cur = goal.expect("reachable adjacent chunk tile");
    let mut cells = vec![cur];
    while let Some(&prev) = came_from.get(&cur) {
        if prev == start_cell {
            break;
        }
        cells.push(prev);
        cur = prev;
    }
    cells.reverse();
    let waypoints = cells
        .into_iter()
        .map(|(x, z)| ((x as f32 + 0.5) * CELL_SIZE, (z as f32 + 0.5) * CELL_SIZE))
        .collect();
    (start_chunk, waypoints)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn four_player_full_multiplayer_flow_and_host_migration() {
    let server = TestServer::start(ServerConfig::default()).await;
    let url = server.ws_url();

    // 1. Connect 4 concurrent WebSocket clients and verify unique IDs + reconnect tokens.
    let mut c1 = connect_ws(&url).await;
    let mut c2 = connect_ws(&url).await;
    let mut c3 = connect_ws(&url).await;
    let mut c4 = connect_ws(&url).await;

    let ((id1, tok1), (id2, tok2), (id3, tok3), (id4, tok4)) = tokio::join!(
        hello(&mut c1, "Alpha", HazmatColor::HazardYellow, None),
        hello(&mut c2, "Bravo", HazmatColor::SafetyOrange, None),
        hello(&mut c3, "Charlie", HazmatColor::BioWhite, None),
        hello(&mut c4, "Delta", HazmatColor::DeepTeal, None),
    );
    let ids: HashSet<u32> = [id1, id2, id3, id4].into_iter().collect();
    let tokens: HashSet<&str> = [tok1.as_str(), tok2.as_str(), tok3.as_str(), tok4.as_str()]
        .into_iter()
        .collect();
    assert_eq!(ids.len(), 4, "player IDs must be unique");
    assert_eq!(tokens.len(), 4, "reconnect tokens must be unique");
    assert!(tok1.len() >= 16);

    // 2. Client 1 creates a public room with max_players clamped properly.
    let seed = 4815162342u64;
    let settings = RoomSettings {
        name: "  Sector Zero  ".to_string(),
        max_players: 4,
        is_public: true,
        mode: GameMode::Endless,
        difficulty: Difficulty::Normal,
        seed,
        biome_lock: Some(BiomeId::Poolrooms),
    };
    send_msg(&mut c1, &ClientMsg::CreateRoom { settings }).await;
    let room_code = recv_until(&mut c1, Duration::from_secs(3), |m| match m {
        ServerMsg::RoomJoined { snapshot } => {
            assert_eq!(snapshot.host_id, id1);
            assert_eq!(snapshot.settings.name, "Sector Zero");
            assert_eq!(snapshot.code.len(), 6);
            for ch in snapshot.code.chars() {
                assert!(!matches!(ch, 'I' | 'O' | '0' | '1'));
            }
            Some(snapshot.code)
        }
        other => panic!("expected RoomJoined, got {other:?}"),
    })
    .await;

    // 3. Clients 2/3/4 discover room via ListRooms and join using case-insensitive room code.
    for client in [&mut c2, &mut c3, &mut c4] {
        send_msg(client, &ClientMsg::ListRooms).await;
        recv_until(client, Duration::from_secs(3), |m| match m {
            ServerMsg::RoomList { rooms } => {
                assert!(rooms.iter().any(|r| r.code == room_code));
                Some(())
            }
            _ => None,
        })
        .await;
    }

    send_msg(&mut c2, &ClientMsg::JoinRoom { code: room_code.to_lowercase() }).await;
    send_msg(&mut c3, &ClientMsg::JoinRoom { code: room_code.clone() }).await;
    send_msg(&mut c4, &ClientMsg::JoinRoom { code: format!("  {}  ", room_code.to_lowercase()) }).await;
    for client in [&mut c2, &mut c3, &mut c4] {
        recv_until(client, Duration::from_secs(3), |m| match m {
            ServerMsg::RoomJoined { snapshot } if snapshot.code == room_code => Some(()),
            _ => None,
        })
        .await;
    }

    // Wait until host sees all 4 players in the room snapshot.
    recv_until(&mut c1, Duration::from_secs(3), |m| match m {
        ServerMsg::RoomUpdated { snapshot } if snapshot.players.len() == 4 => Some(()),
        _ => None,
    })
    .await;

    // 4. Verify /healthz and /api/rooms HTTP JSON endpoints.
    let (hz_status, hz_json) = server.http_get_json("/healthz").await;
    assert_eq!(hz_status, 200);
    assert_eq!(hz_json["ok"], true);
    assert_eq!(hz_json["rooms"], 1);
    assert_eq!(hz_json["players"], 4);
    assert!(hz_json["uptime_sec"].is_u64());

    let (rm_status, rm_json) = server.http_get_json("/api/rooms").await;
    assert_eq!(rm_status, 200);
    let rooms_arr = rm_json.as_array().expect("rooms array");
    assert_eq!(rooms_arr.len(), 1);
    assert_eq!(rooms_arr[0]["code"], room_code);
    assert_eq!(rooms_arr[0]["player_count"], 4);

    // 5. Ready states, chat broadcast (with profanity filter + length cap), settings update, Ping/Pong.
    send_msg(&mut c2, &ClientMsg::SetReady { ready: true }).await;
    send_msg(&mut c3, &ClientMsg::SetReady { ready: true }).await;
    recv_until(&mut c1, Duration::from_secs(3), |m| match m {
        ServerMsg::RoomUpdated { snapshot }
            if snapshot.players.iter().filter(|p| p.ready).count() == 2 =>
        {
            Some(())
        }
        _ => None,
    })
    .await;

    // Non-host cannot update settings.
    let updated_settings = RoomSettings {
        name: "Deep Pool Squad".to_string(),
        max_players: 6,
        is_public: true,
        mode: GameMode::Endless,
        difficulty: Difficulty::Explorer,
        seed,
        biome_lock: Some(BiomeId::Poolrooms),
    };
    send_msg(&mut c2, &ClientMsg::UpdateRoomSettings { settings: updated_settings.clone() }).await;
    recv_until(&mut c2, Duration::from_secs(3), |m| match m {
        ServerMsg::Error { code, .. } if code == "NOT_HOST" => Some(()),
        _ => None,
    })
    .await;

    // Host updates settings -> broadcast to everyone.
    send_msg(&mut c1, &ClientMsg::UpdateRoomSettings { settings: updated_settings }).await;
    for client in [&mut c1, &mut c2, &mut c3, &mut c4] {
        recv_until(client, Duration::from_secs(3), |m| match m {
            ServerMsg::RoomUpdated { snapshot }
                if snapshot.settings.name == "Deep Pool Squad"
                    && snapshot.settings.max_players == 6
                    && snapshot.settings.difficulty == Difficulty::Explorer =>
            {
                Some(())
            }
            _ => None,
        })
        .await;
    }

    // Chat broadcast with profanity masking & length cap.
    let long_chat = format!("hello shit {}", "z".repeat(280));
    send_msg(&mut c2, &ClientMsg::Chat { text: long_chat }).await;
    for client in [&mut c1, &mut c2, &mut c3, &mut c4] {
        recv_until(client, Duration::from_secs(3), |m| match m {
            ServerMsg::ChatMessage { entry } if !entry.is_system && entry.sender_id == id2 => {
                assert!(entry.text.contains("****"));
                assert!(entry.text.chars().count() <= 240);
                Some(())
            }
            _ => None,
        })
        .await;
    }

    // Ping/Pong returns exact client_ms and monotonic server_ms.
    send_msg(&mut c4, &ClientMsg::Ping { client_ms: 123456 }).await;
    recv_until(&mut c4, Duration::from_secs(3), |m| match m {
        ServerMsg::Pong { client_ms, server_ms } => {
            assert_eq!(client_ms, 123456);
            assert!(server_ms < 60_000);
            Some(())
        }
        _ => None,
    })
    .await;

    // 6. Host starts match -> all 4 receive MatchStarted and ~20Hz WorldState snapshots.
    send_msg(&mut c1, &ClientMsg::StartMatch).await;
    for client in [&mut c1, &mut c2, &mut c3, &mut c4] {
        recv_until(client, Duration::from_secs(3), |m| match m {
            ServerMsg::MatchStarted {
                seed: s,
                biome_lock,
                mode,
                difficulty,
            } => {
                assert_eq!(s, seed);
                assert_eq!(biome_lock, Some(BiomeId::Poolrooms));
                assert_eq!(mode, GameMode::Endless);
                assert_eq!(difficulty, Difficulty::Explorer);
                Some(())
            }
            _ => None,
        })
        .await;
    }

    // Verify cadence (~20 Hz) across 6 consecutive WorldState snapshots on client 4.
    let mut ticks = Vec::new();
    let mut first_snap_at = None;
    let mut last_snap_at = None;
    while ticks.len() < 6 {
        let msg = recv_msg(&mut c4, Duration::from_secs(2)).await;
        if let ServerMsg::WorldState { snapshot } = msg {
            assert_eq!(snapshot.players.len(), 4);
            let now = Instant::now();
            if first_snap_at.is_none() {
                first_snap_at = Some(now);
            }
            last_snap_at = Some(now);
            ticks.push(snapshot.tick);
        }
    }
    let span = last_snap_at.unwrap().duration_since(first_snap_at.unwrap());
    assert!(
        span >= Duration::from_millis(160) && span <= Duration::from_millis(600),
        "expected ~250ms span for 6 ticks at 20Hz, got {span:?} (ticks={ticks:?})"
    );
    assert!(ticks.windows(2).all(|w| w[1] > w[0]));

    // 7. Players drop flare, emit quick ping, sprint, and Client 1 crosses a chunk border.
    let (start_chunk, waypoints) = bfs_path_to_adjacent_chunk(seed, Some(BiomeId::Poolrooms));
    assert!(!waypoints.is_empty());

    send_msg(
        &mut c2,
        &ClientMsg::Input {
            input: PlayerInput {
                seq: 1,
                drop_flare: true,
                ..Default::default()
            },
        },
    )
    .await;
    send_msg(
        &mut c3,
        &ClientMsg::Input {
            input: PlayerInput {
                seq: 1,
                quick_ping: Some(QuickPingKind::Danger),
                ..Default::default()
            },
        },
    )
    .await;

    let mut saw_flare = false;
    let mut saw_ping = false;
    let mut saw_sprint = false;
    let mut crossed_chunk = false;
    let mut wp_idx = 0usize;
    let mut seq = 1u32;

    let move_deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < move_deadline && !(saw_flare && saw_ping && saw_sprint && crossed_chunk) {
        let msg = recv_msg(&mut c1, Duration::from_secs(2)).await;
        if let ServerMsg::WorldState { snapshot } = msg {
            if !snapshot.flares.is_empty() {
                saw_flare = true;
            }
            if snapshot
                .pings
                .iter()
                .any(|p| p.sender_id == id3 && p.kind == QuickPingKind::Danger)
            {
                saw_ping = true;
            }
            if let Some(p1) = snapshot.players.iter().find(|p| p.id == id1) {
                if p1.sprinting {
                    saw_sprint = true;
                }
                let cur_chunk = ChunkCoord::from_world(p1.x, p1.z);
                if cur_chunk != start_chunk {
                    crossed_chunk = true;
                    continue;
                }
                while wp_idx + 1 < waypoints.len() {
                    let (wx, wz) = waypoints[wp_idx];
                    let dist = ((wx - p1.x).powi(2) + (wz - p1.z).powi(2)).sqrt();
                    if dist < 1.0 {
                        wp_idx += 1;
                    } else {
                        break;
                    }
                }
                let (tx, tz) = waypoints[wp_idx];
                let dx = tx - p1.x;
                let dz = tz - p1.z;
                let len = (dx * dx + dz * dz).sqrt().max(0.001);
                seq += 1;
                // yaw = 0 -> forward is -Z, right is +X.
                send_msg(
                    &mut c1,
                    &ClientMsg::Input {
                        input: PlayerInput {
                            seq,
                            move_x: dx / len,
                            move_z: -dz / len,
                            yaw: 0.0,
                            pitch: 0.0,
                            sprint: true,
                            ..Default::default()
                        },
                    },
                )
                .await;
            }
        }
    }

    assert!(saw_flare, "expected flare from client 2 in WorldState");
    assert!(saw_ping, "expected quick ping from client 3 in WorldState");
    assert!(saw_sprint, "expected client 1 to sprint in WorldState");
    assert!(crossed_chunk, "expected client 1 to cross chunk border from {start_chunk:?}");

    // 8. Host disconnects -> automatic host migration to Bravo (id2) with system chat notice.
    let _ = c1.close(None).await;
    drop(c1);

    let mut migrated_host = None;
    let mut saw_migration_notice = false;
    let migrate_deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < migrate_deadline && (migrated_host.is_none() || !saw_migration_notice) {
        match recv_msg(&mut c2, Duration::from_secs(2)).await {
            ServerMsg::RoomUpdated { snapshot } => {
                if snapshot.host_id != id1 {
                    let expected_first = snapshot
                        .players
                        .iter()
                        .find(|p| p.id != id1 && p.connected)
                        .expect("next connected member")
                        .id;
                    assert_eq!(snapshot.host_id, expected_first);
                    assert!(snapshot.players.iter().any(|p| p.id == expected_first && p.is_host));
                    assert!(snapshot.players.iter().any(|p| p.id == id1 && !p.connected));
                    migrated_host = Some(snapshot.host_id);
                }
            }
            ServerMsg::ChatMessage { entry } if entry.is_system && entry.text.contains("now the host") => {
                saw_migration_notice = true;
            }
            _ => {}
        }
    }
    assert!(matches!(migrated_host, Some(h) if h == id2 || h == id3 || h == id4));
    assert!(saw_migration_notice);

    // Client 1 reconnects inside 30s grace window using its token -> retains ID & re-enters match.
    let mut c1_re = connect_ws(&url).await;
    let (re_id, re_tok) = hello(&mut c1_re, "Alpha", HazmatColor::HazardYellow, Some(tok1.clone())).await;
    assert_eq!(re_id, id1);
    assert_eq!(re_tok, tok1);
    let migrated_host_id = migrated_host.expect("migrated host id");
    recv_until(&mut c1_re, Duration::from_secs(3), |m| match m {
        ServerMsg::RoomJoined { snapshot } => {
            assert_eq!(snapshot.code, room_code);
            // Host already migrated to the next connected member, so reconnect keeps that host.
            assert_eq!(snapshot.host_id, migrated_host_id);
            Some(())
        }
        _ => None,
    })
    .await;
    recv_until(&mut c1_re, Duration::from_secs(3), |m| match m {
        ServerMsg::MatchStarted { seed: s, .. } if s == seed => Some(()),
        _ => None,
    })
    .await;

    server.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn late_join_kick_return_to_lobby_rate_limit_and_grace_reaping() {
    let config = ServerConfig {
        reconnect_grace: Duration::from_millis(250),
        empty_room_grace: Duration::from_millis(250),
        cleanup_interval: Duration::from_millis(50),
        ..ServerConfig::default()
    };
    let server = TestServer::start(config).await;
    let url = server.ws_url();

    let mut host = connect_ws(&url).await;
    let mut late = connect_ws(&url).await;
    let (host_id, _) = hello(&mut host, "Host", HazmatColor::HazardYellow, None).await;
    let (late_id, _) = hello(&mut late, "Latecomer", HazmatColor::FieldOlive, None).await;

    send_msg(
        &mut host,
        &ClientMsg::CreateRoom {
            settings: RoomSettings {
                name: "Late Join Test".to_string(),
                max_players: 4,
                is_public: true,
                mode: GameMode::Endless,
                difficulty: Difficulty::Normal,
                seed: 999,
                biome_lock: Some(BiomeId::Level0Lobby),
            },
        },
    )
    .await;
    let code = recv_until(&mut host, Duration::from_secs(3), |m| match m {
        ServerMsg::RoomJoined { snapshot } => Some(snapshot.code),
        _ => None,
    })
    .await;

    // Host starts match solo.
    send_msg(&mut host, &ClientMsg::StartMatch).await;
    recv_until(&mut host, Duration::from_secs(3), |m| match m {
        ServerMsg::MatchStarted { .. } => Some(()),
        _ => None,
    })
    .await;

    // Late join while Playing -> immediately gets RoomJoined + MatchStarted + appears in WorldState.
    send_msg(&mut late, &ClientMsg::JoinRoom { code: code.clone() }).await;
    recv_until(&mut late, Duration::from_secs(3), |m| match m {
        ServerMsg::RoomJoined { snapshot } if snapshot.phase == RoomPhase::Playing => Some(()),
        _ => None,
    })
    .await;
    recv_until(&mut late, Duration::from_secs(3), |m| match m {
        ServerMsg::MatchStarted { seed: 999, .. } => Some(()),
        _ => None,
    })
    .await;
    recv_until(&mut late, Duration::from_secs(3), |m| match m {
        ServerMsg::WorldState { snapshot }
            if snapshot.players.iter().any(|p| p.id == late_id)
                && snapshot.players.iter().any(|p| p.id == host_id) =>
        {
            Some(())
        }
        _ => None,
    })
    .await;

    // Chat rate limit triggers after burst of 5 messages.
    for i in 0..8 {
        send_msg(&mut late, &ClientMsg::Chat { text: format!("spam {i}") }).await;
    }
    recv_until(&mut late, Duration::from_secs(3), |m| match m {
        ServerMsg::Error { code, .. } if code == "RATE_LIMITED" => Some(()),
        _ => None,
    })
    .await;

    // Host returns room to Lobby while keeping both players.
    send_msg(&mut host, &ClientMsg::ReturnToLobby).await;
    for client in [&mut host, &mut late] {
        recv_until(client, Duration::from_secs(3), |m| match m {
            ServerMsg::RoomUpdated { snapshot }
                if snapshot.phase == RoomPhase::Lobby && snapshot.players.len() == 2 =>
            {
                Some(())
            }
            _ => None,
        })
        .await;
    }

    // Host kicks latecomer.
    send_msg(&mut host, &ClientMsg::KickPlayer { target_id: late_id }).await;
    recv_until(&mut late, Duration::from_secs(3), |m| match m {
        ServerMsg::RoomLeft => Some(()),
        _ => None,
    })
    .await;
    recv_until(&mut host, Duration::from_secs(3), |m| match m {
        ServerMsg::RoomUpdated { snapshot } if snapshot.players.len() == 1 => Some(()),
        _ => None,
    })
    .await;

    // Host leaves and both disconnect -> room is deleted after empty_room_grace.
    send_msg(&mut host, &ClientMsg::LeaveRoom).await;
    recv_until(&mut host, Duration::from_secs(3), |m| match m {
        ServerMsg::RoomLeft => Some(()),
        _ => None,
    })
    .await;
    tokio::time::sleep(Duration::from_millis(450)).await;
    let (status, hz) = server.http_get_json("/healthz").await;
    assert_eq!(status, 200);
    assert_eq!(hz["rooms"], 0);

    server.shutdown().await;
}
