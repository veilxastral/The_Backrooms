//! Thread-safe multi-room lobby manager, session grace windows, host migration,
//! and per-room 20 Hz authoritative simulation loop.

use crate::filter::{
    TokenBucket, generate_room_code, normalize_room_code, sanitize_chat_message, sanitize_input,
    sanitize_player_name, validate_room_name,
};
use backrooms_core::proto::{
    ChatEntry, ClientMsg, Difficulty, GameMode, HazmatColor, PlayerInput, PlayerLobbyInfo,
    PROTOCOL_VERSION, RoomPhase, RoomSettings, RoomSnapshot, RoomSummary, ServerMsg,
};
use backrooms_core::sim::MatchSimulation;
use backrooms_core::world::BiomeId;
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{mpsc, watch};
use tokio::time::MissedTickBehavior;
use uuid::Uuid;

pub const OUTBOUND_CHANNEL_CAP: usize = 256;
pub const CONTROL_RESERVE_SLOTS: usize = 32;
pub const SIM_COMMAND_CHANNEL_CAP: usize = 512;

#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub reconnect_grace: Duration,
    pub empty_room_grace: Duration,
    pub tick_interval: Duration,
    pub cleanup_interval: Duration,
    pub max_rooms: usize,
    pub max_chat_history: usize,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            reconnect_grace: Duration::from_secs(30),
            empty_room_grace: Duration::from_secs(30),
            tick_interval: Duration::from_millis(50), // 20 Hz authoritative simulation
            cleanup_interval: Duration::from_secs(1),
            max_rooms: 512,
            max_chat_history: 50,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub rooms: usize,
    pub players: usize,
    pub uptime_sec: u64,
}

enum SimCommand {
    Input {
        player_id: u32,
        input: PlayerInput,
    },
    AddPlayer {
        id: u32,
        name: String,
        color: HazmatColor,
        ping_ms: u32,
    },
    RemovePlayer {
        id: u32,
    },
}

struct PlayerSession {
    id: u32,
    reconnect_token: String,
    name: String,
    color: HazmatColor,
    ping_ms: u32,
    room_code: Option<String>,
    connected: bool,
    disconnected_at: Option<Instant>,
    conn_id: u64,
    tx: Option<mpsc::Sender<ServerMsg>>,
    chat_limiter: TokenBucket,
}

struct RoomMember {
    id: u32,
    ready: bool,
}

struct Room {
    code: String,
    host_id: u32,
    phase: RoomPhase,
    settings: RoomSettings,
    members: Vec<RoomMember>,
    recent_chat: VecDeque<ChatEntry>,
    last_activity_ms: u64,
    empty_since: Option<Instant>,
    match_gen: u64,
    sim_tx: Option<mpsc::Sender<SimCommand>>,
    sim_cancel: Option<watch::Sender<bool>>,
}

struct ServerInner {
    next_player_id: u32,
    next_conn_id: u64,
    players: HashMap<u32, PlayerSession>,
    tokens: HashMap<String, u32>,
    rooms: HashMap<String, Room>,
}

#[derive(Clone)]
pub struct AppState {
    inner: Arc<Mutex<ServerInner>>,
    config: Arc<ServerConfig>,
    start_instant: Instant,
    shutdown_tx: watch::Sender<bool>,
    shutdown_rx: watch::Receiver<bool>,
    active_connections: Arc<AtomicU64>,
}

impl AppState {
    pub fn new(config: ServerConfig) -> Self {
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        Self {
            inner: Arc::new(Mutex::new(ServerInner {
                next_player_id: 1,
                next_conn_id: 1,
                players: HashMap::new(),
                tokens: HashMap::new(),
                rooms: HashMap::new(),
            })),
            config: Arc::new(config),
            start_instant: Instant::now(),
            shutdown_tx,
            shutdown_rx,
            active_connections: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn config(&self) -> &ServerConfig {
        &self.config
    }

    pub fn now_monotonic_ms(&self) -> u64 {
        self.start_instant.elapsed().as_millis() as u64
    }

    pub fn subscribe_shutdown(&self) -> watch::Receiver<bool> {
        self.shutdown_rx.clone()
    }

    pub fn trigger_shutdown(&self) {
        let _ = self.shutdown_tx.send(true);
        let mut inner = self.lock();
        for room in inner.rooms.values_mut() {
            if let Some(cancel) = room.sim_cancel.take() {
                let _ = cancel.send(true);
            }
            room.sim_tx = None;
        }
    }

    pub fn allocate_conn_id(&self) -> u64 {
        self.active_connections.fetch_add(1, Ordering::Relaxed);
        let mut inner = self.lock();
        let id = inner.next_conn_id;
        inner.next_conn_id += 1;
        id
    }

    pub fn release_conn(&self) {
        self.active_connections.fetch_sub(1, Ordering::Relaxed);
    }

    pub fn health(&self) -> HealthResponse {
        let inner = self.lock();
        let connected_players = inner.players.values().filter(|p| p.connected).count();
        HealthResponse {
            ok: true,
            rooms: inner.rooms.len(),
            players: connected_players,
            uptime_sec: self.start_instant.elapsed().as_secs(),
        }
    }

    pub fn list_public_rooms(&self) -> Vec<RoomSummary> {
        let inner = self.lock();
        build_public_room_list(&inner)
    }

    /// Handles a single decoded `ClientMsg`. Returns `Some(player_id)` if `Hello` authenticated this socket.
    pub fn handle_message(
        &self,
        conn_id: u64,
        authed_player_id: Option<u32>,
        tx: &mpsc::Sender<ServerMsg>,
        msg: ClientMsg,
    ) -> Option<u32> {
        match msg {
            ClientMsg::Ping { client_ms } => {
                send_control(
                    tx,
                    ServerMsg::Pong {
                        client_ms,
                        server_ms: self.now_monotonic_ms(),
                    },
                );
                None
            }
            ClientMsg::ListRooms => {
                let rooms = self.list_public_rooms();
                send_control(tx, ServerMsg::RoomList { rooms });
                None
            }
            ClientMsg::Hello {
                protocol_version,
                player_name,
                color,
                reconnect_token,
            } => {
                if authed_player_id.is_some() {
                    send_error(tx, "ALREADY_AUTHENTICATED", "Session is already initialized.");
                    return None;
                }
                self.handle_hello(conn_id, tx, protocol_version, player_name, color, reconnect_token)
            }
            other => {
                let Some(player_id) = authed_player_id else {
                    send_error(tx, "UNAUTHENTICATED", "Send Hello before other commands.");
                    return None;
                };
                self.handle_authed_message(player_id, tx, other);
                None
            }
        }
    }

    fn handle_hello(
        &self,
        conn_id: u64,
        tx: &mpsc::Sender<ServerMsg>,
        protocol_version: u32,
        player_name: String,
        color: HazmatColor,
        reconnect_token: Option<String>,
    ) -> Option<u32> {
        if protocol_version != PROTOCOL_VERSION {
            send_error(
                tx,
                "PROTOCOL_MISMATCH",
                &format!("Expected protocol version {PROTOCOL_VERSION}, got {protocol_version}."),
            );
            return None;
        }

        let now_ms = self.now_monotonic_ms();
        let sanitized_name = sanitize_player_name(&player_name);
        let server_version = env!("CARGO_PKG_VERSION").to_string();

        let mut inner = self.lock();

        // Attempt reconnect into a disconnected session within the 30s grace window.
        if let Some(tok) = reconnect_token
            && let Some(&existing_id) = inner.tokens.get(&tok)
            && let Some(existing) = inner.players.get(&existing_id)
        {
            let within_grace = !existing.connected
                && existing
                    .disconnected_at
                    .is_some_and(|t| t.elapsed() <= self.config.reconnect_grace);
            if within_grace {
                let room_code = {
                    let s = inner.players.get_mut(&existing_id).expect("checked");
                    s.connected = true;
                    s.disconnected_at = None;
                    s.conn_id = conn_id;
                    s.tx = Some(tx.clone());
                    if s.room_code.is_none() {
                        s.name = sanitized_name;
                        s.color = color;
                    }
                    s.room_code.clone()
                };
                let player_name_now = inner.players[&existing_id].name.clone();

                send_control(
                    tx,
                    ServerMsg::Welcome {
                        player_id: existing_id,
                        reconnect_token: tok,
                        server_version,
                    },
                );

                if let Some(code) = room_code {
                    let room_exists = inner
                        .rooms
                        .get(&code)
                        .is_some_and(|r| r.members.iter().any(|m| m.id == existing_id));
                    if room_exists {
                        let any_other_connected = inner.rooms[&code]
                            .members
                            .iter()
                            .any(|m| m.id != existing_id && is_connected(&inner, m.id));
                        let entry = system_chat(format!("{player_name_now} reconnected."));
                        let max_hist = self.config.max_chat_history;
                        let (match_started, snapshot, others) = {
                            let room = inner.rooms.get_mut(&code).expect("checked");
                            room.empty_since = None;
                            room.last_activity_ms = now_ms;
                            if !any_other_connected {
                                room.host_id = existing_id;
                            }
                            push_chat(room, entry.clone(), max_hist);
                            let ms = if room.phase == RoomPhase::Playing {
                                Some(ServerMsg::MatchStarted {
                                    seed: room.settings.seed,
                                    biome_lock: room.settings.biome_lock,
                                    mode: room.settings.mode,
                                    difficulty: room.settings.difficulty,
                                })
                            } else {
                                None
                            };
                            (ms, room.code.clone(), other_connected_ids(room, existing_id))
                        };
                        let snap = build_room_snapshot(&inner, &snapshot);
                        send_control(tx, ServerMsg::RoomJoined { snapshot: snap.clone() });
                        if let Some(ms) = match_started {
                            send_control(tx, ms);
                        }
                        broadcast_to_ids(&inner, &others, ServerMsg::RoomUpdated { snapshot: snap });
                        broadcast_to_ids(&inner, &others, ServerMsg::ChatMessage { entry });
                    } else if let Some(s) = inner.players.get_mut(&existing_id) {
                        s.room_code = None;
                    }
                }
                return Some(existing_id);
            }
        }

        // Fresh session allocation.
        let id = inner.next_player_id;
        inner.next_player_id += 1;
        let token = Uuid::new_v4().to_string();
        inner.tokens.insert(token.clone(), id);
        inner.players.insert(
            id,
            PlayerSession {
                id,
                reconnect_token: token.clone(),
                name: sanitized_name,
                color,
                ping_ms: 0,
                room_code: None,
                connected: true,
                disconnected_at: None,
                conn_id,
                tx: Some(tx.clone()),
                // 5-message burst, refills 1 message every ~1.18s.
                chat_limiter: TokenBucket::new(5.0, 0.85),
            },
        );

        send_control(
            tx,
            ServerMsg::Welcome {
                player_id: id,
                reconnect_token: token,
                server_version,
            },
        );
        Some(id)
    }

    fn handle_authed_message(
        &self,
        player_id: u32,
        tx: &mpsc::Sender<ServerMsg>,
        msg: ClientMsg,
    ) {
        match msg {
            ClientMsg::CreateRoom { settings } => self.create_room(player_id, tx, settings),
            ClientMsg::JoinRoom { code } => self.join_room(player_id, tx, code),
            ClientMsg::LeaveRoom => self.leave_room(player_id, tx),
            ClientMsg::SetReady { ready } => self.set_ready(player_id, tx, ready),
            ClientMsg::SetColor { color } => self.set_color(player_id, tx, color),
            ClientMsg::UpdateRoomSettings { settings } => {
                self.update_room_settings(player_id, tx, settings);
            }
            ClientMsg::StartMatch => self.start_match(player_id, tx),
            ClientMsg::KickPlayer { target_id } => self.kick_player(player_id, tx, target_id),
            ClientMsg::ReturnToLobby => self.return_to_lobby(player_id, tx),
            ClientMsg::Chat { text } => self.handle_chat(player_id, tx, text),
            ClientMsg::Input { input } => self.handle_input(player_id, input),
            ClientMsg::Hello { .. } | ClientMsg::ListRooms | ClientMsg::Ping { .. } => {}
        }
    }

    fn create_room(
        &self,
        player_id: u32,
        tx: &mpsc::Sender<ServerMsg>,
        mut settings: RoomSettings,
    ) {
        let valid_name = match validate_room_name(&settings.name) {
            Ok(n) => n,
            Err(reason) => {
                send_error(tx, "INVALID_ROOM_NAME", reason);
                return;
            }
        };
        settings.name = valid_name;
        settings.max_players = settings.max_players.clamp(1, 8);

        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();
        let Some(player) = inner.players.get(&player_id) else {
            return;
        };
        if player.room_code.is_some() {
            send_error(tx, "ALREADY_IN_ROOM", "Leave your current room first.");
            return;
        }
        if inner.rooms.len() >= self.config.max_rooms {
            send_error(tx, "SERVER_FULL", "Maximum number of active rooms reached.");
            return;
        }

        let mut code = generate_room_code();
        let mut attempts = 0;
        while inner.rooms.contains_key(&code) {
            code = generate_room_code();
            attempts += 1;
            if attempts > 1000 {
                send_error(tx, "CODE_EXHAUSTED", "Unable to allocate a room code.");
                return;
            }
        }

        let creator_name = player.name.clone();
        let mut room = Room {
            code: code.clone(),
            host_id: player_id,
            phase: RoomPhase::Lobby,
            settings,
            members: vec![RoomMember {
                id: player_id,
                ready: false,
            }],
            recent_chat: VecDeque::new(),
            last_activity_ms: now_ms,
            empty_since: None,
            match_gen: 0,
            sim_tx: None,
            sim_cancel: None,
        };
        push_chat(
            &mut room,
            system_chat(format!("{creator_name} created room {code}.")),
            self.config.max_chat_history,
        );

        inner.rooms.insert(code.clone(), room);
        inner
            .players
            .get_mut(&player_id)
            .expect("checked")
            .room_code = Some(code.clone());

        let snapshot = build_room_snapshot(&inner, &code);
        send_control(tx, ServerMsg::RoomJoined { snapshot });
    }

    fn join_room(&self, player_id: u32, tx: &mpsc::Sender<ServerMsg>, raw_code: String) {
        let code = normalize_room_code(&raw_code);
        if code.is_empty() {
            send_error(tx, "INVALID_ROOM_CODE", "Room code cannot be empty.");
            return;
        }

        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();
        let Some((player_name, player_color, player_ping, current_room)) = inner
            .players
            .get(&player_id)
            .map(|p| (p.name.clone(), p.color, p.ping_ms, p.room_code.clone()))
        else {
            return;
        };

        if let Some(cur) = current_room {
            if cur == code && inner.rooms.contains_key(&cur) {
                let snapshot = build_room_snapshot(&inner, &cur);
                send_control(tx, ServerMsg::RoomJoined { snapshot });
                return;
            }
            send_error(tx, "ALREADY_IN_ROOM", "Leave your current room first.");
            return;
        }

        let Some(room) = inner.rooms.get(&code) else {
            send_error(tx, "ROOM_NOT_FOUND", "No room matches that code.");
            return;
        };
        if room.members.len() as u8 >= room.settings.max_players {
            send_error(tx, "ROOM_FULL", "This room is already full.");
            return;
        }

        let was_empty = !room.members.iter().any(|m| is_connected(&inner, m.id));
        let late_join_info = if room.phase == RoomPhase::Playing {
            Some((
                room.settings.seed,
                room.settings.biome_lock,
                room.settings.mode,
                room.settings.difficulty,
                room.sim_tx.clone(),
            ))
        } else {
            None
        };

        let entry = system_chat(format!("{player_name} joined the squad."));
        let max_hist = self.config.max_chat_history;
        let others = {
            let room = inner.rooms.get_mut(&code).expect("checked");
            if was_empty {
                room.host_id = player_id;
            }
            room.empty_since = None;
            room.last_activity_ms = now_ms;
            room.members.push(RoomMember {
                id: player_id,
                ready: false,
            });
            push_chat(room, entry.clone(), max_hist);
            other_connected_ids(room, player_id)
        };
        inner
            .players
            .get_mut(&player_id)
            .expect("checked")
            .room_code = Some(code.clone());

        let snapshot = build_room_snapshot(&inner, &code);
        send_control(
            tx,
            ServerMsg::RoomJoined {
                snapshot: snapshot.clone(),
            },
        );
        if let Some((seed, biome_lock, mode, difficulty, sim_tx)) = late_join_info {
            send_control(
                tx,
                ServerMsg::MatchStarted {
                    seed,
                    biome_lock,
                    mode,
                    difficulty,
                },
            );
            if let Some(sim_tx) = sim_tx {
                let _ = sim_tx.try_send(SimCommand::AddPlayer {
                    id: player_id,
                    name: player_name,
                    color: player_color,
                    ping_ms: player_ping,
                });
            }
        }
        broadcast_to_ids(&inner, &others, ServerMsg::RoomUpdated { snapshot });
        broadcast_to_ids(&inner, &others, ServerMsg::ChatMessage { entry });
    }

    fn leave_room(&self, player_id: u32, tx: &mpsc::Sender<ServerMsg>) {
        let now = Instant::now();
        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();
        let Some((code, player_name)) = inner
            .players
            .get(&player_id)
            .and_then(|p| p.room_code.clone().map(|c| (c, p.name.clone())))
        else {
            send_error(tx, "NOT_IN_ROOM", "You are not currently in a room.");
            return;
        };
        inner
            .players
            .get_mut(&player_id)
            .expect("checked")
            .room_code = None;
        send_control(tx, ServerMsg::RoomLeft);

        if let Some(room) = inner.rooms.get_mut(&code) {
            room.members.retain(|m| m.id != player_id);
            room.last_activity_ms = now_ms;
            if let Some(sim_tx) = &room.sim_tx {
                let _ = sim_tx.try_send(SimCommand::RemovePlayer { id: player_id });
            }
        }

        let Some(room_exists) = inner.rooms.get(&code).map(|_| ()) else {
            return;
        };
        let _ = room_exists;

        let remaining_connected: Vec<u32> = inner.rooms[&code]
            .members
            .iter()
            .filter(|m| is_connected(&inner, m.id))
            .map(|m| m.id)
            .collect();

        if remaining_connected.is_empty() {
            if let Some(room) = inner.rooms.get_mut(&code) {
                room.empty_since = Some(now);
            }
            return;
        }

        let mut notices = vec![system_chat(format!("{player_name} left the room."))];
        if inner.rooms[&code].host_id == player_id {
            let new_host_id = remaining_connected[0];
            let new_host_name = player_name_of(&inner, new_host_id);
            inner.rooms.get_mut(&code).expect("checked").host_id = new_host_id;
            notices.push(system_chat(format!("{new_host_name} is now the host.")));
        }
        let max_hist = self.config.max_chat_history;
        if let Some(room) = inner.rooms.get_mut(&code) {
            for entry in &notices {
                push_chat(room, entry.clone(), max_hist);
            }
        }
        let snapshot = build_room_snapshot(&inner, &code);
        broadcast_to_ids(&inner, &remaining_connected, ServerMsg::RoomUpdated { snapshot });
        for entry in notices {
            broadcast_to_ids(
                &inner,
                &remaining_connected,
                ServerMsg::ChatMessage { entry },
            );
        }
    }

    fn set_ready(&self, player_id: u32, tx: &mpsc::Sender<ServerMsg>, ready: bool) {
        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();
        let Some(code) = inner.players.get(&player_id).and_then(|p| p.room_code.clone()) else {
            send_error(tx, "NOT_IN_ROOM", "Join a room first.");
            return;
        };
        let Some(room) = inner.rooms.get_mut(&code) else {
            send_error(tx, "ROOM_NOT_FOUND", "Room no longer exists.");
            return;
        };
        if room.phase != RoomPhase::Lobby {
            send_error(tx, "MATCH_IN_PROGRESS", "Ready state can only be changed in the lobby.");
            return;
        }
        if let Some(member) = room.members.iter_mut().find(|m| m.id == player_id) {
            member.ready = ready;
            room.last_activity_ms = now_ms;
        }
        let snapshot = build_room_snapshot(&inner, &code);
        broadcast_room(&inner, &code, ServerMsg::RoomUpdated { snapshot });
    }

    fn set_color(&self, player_id: u32, tx: &mpsc::Sender<ServerMsg>, color: HazmatColor) {
        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();
        let code = {
            let Some(player) = inner.players.get_mut(&player_id) else {
                return;
            };
            player.color = color;
            player.room_code.clone()
        };
        if let Some(code) = code
            && let Some(room) = inner.rooms.get_mut(&code)
        {
            room.last_activity_ms = now_ms;
            let snapshot = build_room_snapshot(&inner, &code);
            broadcast_room(&inner, &code, ServerMsg::RoomUpdated { snapshot });
        } else {
            send_error(tx, "NOT_IN_ROOM", "Color saved for your next room.");
        }
    }

    fn update_room_settings(
        &self,
        player_id: u32,
        tx: &mpsc::Sender<ServerMsg>,
        mut settings: RoomSettings,
    ) {
        let valid_name = match validate_room_name(&settings.name) {
            Ok(n) => n,
            Err(reason) => {
                send_error(tx, "INVALID_ROOM_NAME", reason);
                return;
            }
        };
        settings.name = valid_name;

        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();
        let Some(code) = inner.players.get(&player_id).and_then(|p| p.room_code.clone()) else {
            send_error(tx, "NOT_IN_ROOM", "Join a room first.");
            return;
        };
        let Some(room) = inner.rooms.get_mut(&code) else {
            send_error(tx, "ROOM_NOT_FOUND", "Room no longer exists.");
            return;
        };
        if room.host_id != player_id {
            send_error(tx, "NOT_HOST", "Only the host can update room settings.");
            return;
        }
        if room.phase == RoomPhase::Playing {
            send_error(
                tx,
                "MATCH_IN_PROGRESS",
                "Cannot change room settings while a match is running.",
            );
            return;
        }
        let min_players = room.members.len().clamp(1, 8) as u8;
        settings.max_players = settings.max_players.clamp(min_players, 8);
        room.settings = settings;
        room.last_activity_ms = now_ms;

        let snapshot = build_room_snapshot(&inner, &code);
        broadcast_room(&inner, &code, ServerMsg::RoomUpdated { snapshot });
    }

    fn kick_player(&self, player_id: u32, tx: &mpsc::Sender<ServerMsg>, target_id: u32) {
        if target_id == player_id {
            send_error(tx, "INVALID_TARGET", "You cannot kick yourself.");
            return;
        }
        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();
        let Some(code) = inner.players.get(&player_id).and_then(|p| p.room_code.clone()) else {
            send_error(tx, "NOT_IN_ROOM", "Join a room first.");
            return;
        };
        let Some(room) = inner.rooms.get_mut(&code) else {
            send_error(tx, "ROOM_NOT_FOUND", "Room no longer exists.");
            return;
        };
        if room.host_id != player_id {
            send_error(tx, "NOT_HOST", "Only the host can kick players.");
            return;
        }
        let Some(pos) = room.members.iter().position(|m| m.id == target_id) else {
            send_error(tx, "PLAYER_NOT_FOUND", "Player is not in this room.");
            return;
        };
        room.members.remove(pos);
        room.last_activity_ms = now_ms;
        if let Some(sim_tx) = &room.sim_tx {
            let _ = sim_tx.try_send(SimCommand::RemovePlayer { id: target_id });
        }

        let target_name = player_name_of(&inner, target_id);
        let entry = system_chat(format!("{target_name} was kicked from the room."));
        let max_hist = self.config.max_chat_history;
        if let Some(room) = inner.rooms.get_mut(&code) {
            push_chat(room, entry.clone(), max_hist);
        }

        if let Some(target_session) = inner.players.get_mut(&target_id) {
            target_session.room_code = None;
            if let Some(target_tx) = &target_session.tx {
                send_error(target_tx, "KICKED", "You were kicked by the host.");
                send_control(target_tx, ServerMsg::RoomLeft);
            }
        }

        let snapshot = build_room_snapshot(&inner, &code);
        broadcast_room(&inner, &code, ServerMsg::RoomUpdated { snapshot });
        broadcast_room(&inner, &code, ServerMsg::ChatMessage { entry });
    }

    fn start_match(&self, player_id: u32, tx: &mpsc::Sender<ServerMsg>) {
        let now_ms = self.now_monotonic_ms();
        let (code, match_gen, seed, biome_lock, mode, difficulty, initial_players, cancel_rx, sim_rx) = {
            let mut inner = self.lock();
            let Some(code) = inner.players.get(&player_id).and_then(|p| p.room_code.clone())
            else {
                send_error(tx, "NOT_IN_ROOM", "Join a room first.");
                return;
            };
            let (is_host, phase, settings, member_ids) = match inner.rooms.get(&code) {
                Some(r) => (
                    r.host_id == player_id,
                    r.phase,
                    r.settings.clone(),
                    r.members.iter().map(|m| m.id).collect::<Vec<_>>(),
                ),
                None => {
                    send_error(tx, "ROOM_NOT_FOUND", "Room no longer exists.");
                    return;
                }
            };
            if !is_host {
                send_error(tx, "NOT_HOST", "Only the host can start the match.");
                return;
            }
            if phase == RoomPhase::Playing {
                send_error(tx, "ALREADY_PLAYING", "A match is already in progress.");
                return;
            }

            let initial_players: Vec<(u32, String, HazmatColor, u32)> = member_ids
                .into_iter()
                .filter_map(|id| {
                    inner
                        .players
                        .get(&id)
                        .map(|p| (p.id, p.name.clone(), p.color, p.ping_ms))
                })
                .collect();

            let (sim_tx, sim_rx) = mpsc::channel(SIM_COMMAND_CHANNEL_CAP);
            let (cancel_tx, cancel_rx) = watch::channel(false);

            let entry = system_chat("Match started. Stay together.");
            let max_hist = self.config.max_chat_history;
            let match_gen = {
                let room = inner.rooms.get_mut(&code).expect("checked");
                if let Some(old_cancel) = room.sim_cancel.take() {
                    let _ = old_cancel.send(true);
                }
                room.match_gen += 1;
                room.phase = RoomPhase::Playing;
                room.last_activity_ms = now_ms;
                room.sim_tx = Some(sim_tx);
                room.sim_cancel = Some(cancel_tx);
                push_chat(room, entry.clone(), max_hist);
                room.match_gen
            };

            let snapshot = build_room_snapshot(&inner, &code);
            broadcast_room(&inner, &code, ServerMsg::RoomUpdated { snapshot });
            broadcast_room(&inner, &code, ServerMsg::ChatMessage { entry });
            broadcast_room(
                &inner,
                &code,
                ServerMsg::MatchStarted {
                    seed: settings.seed,
                    biome_lock: settings.biome_lock,
                    mode: settings.mode,
                    difficulty: settings.difficulty,
                },
            );

            (
                code,
                match_gen,
                settings.seed,
                settings.biome_lock,
                settings.mode,
                settings.difficulty,
                initial_players,
                cancel_rx,
                sim_rx,
            )
        };

        let state = self.clone();
        tokio::spawn(run_room_simulation(
            state,
            code,
            match_gen,
            seed,
            biome_lock,
            mode,
            difficulty,
            initial_players,
            sim_rx,
            cancel_rx,
        ));
    }

    fn return_to_lobby(&self, player_id: u32, tx: &mpsc::Sender<ServerMsg>) {
        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();
        let Some(code) = inner.players.get(&player_id).and_then(|p| p.room_code.clone()) else {
            send_error(tx, "NOT_IN_ROOM", "Join a room first.");
            return;
        };
        let Some(room) = inner.rooms.get_mut(&code) else {
            send_error(tx, "ROOM_NOT_FOUND", "Room no longer exists.");
            return;
        };
        if room.host_id != player_id {
            send_error(tx, "NOT_HOST", "Only the host can return the room to lobby.");
            return;
        }
        if let Some(cancel) = room.sim_cancel.take() {
            let _ = cancel.send(true);
        }
        room.sim_tx = None;
        room.match_gen += 1;
        room.phase = RoomPhase::Lobby;
        room.last_activity_ms = now_ms;
        for m in &mut room.members {
            m.ready = false;
        }
        let entry = system_chat("Returned to lobby.");
        push_chat(room, entry.clone(), self.config.max_chat_history);

        let snapshot = build_room_snapshot(&inner, &code);
        broadcast_room(&inner, &code, ServerMsg::RoomUpdated { snapshot });
        broadcast_room(&inner, &code, ServerMsg::ChatMessage { entry });
    }

    fn handle_chat(&self, player_id: u32, tx: &mpsc::Sender<ServerMsg>, raw_text: String) {
        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();
        let (code, sender_name, allowed) = {
            let Some(player) = inner.players.get_mut(&player_id) else {
                return;
            };
            let Some(code) = player.room_code.clone() else {
                send_error(tx, "NOT_IN_ROOM", "Join a room to chat.");
                return;
            };
            let allowed = player.chat_limiter.try_consume(1.0);
            (code, player.name.clone(), allowed)
        };
        if !allowed {
            send_error(tx, "RATE_LIMITED", "Sending messages too quickly.");
            return;
        }
        let text = match sanitize_chat_message(&raw_text) {
            Ok(t) => t,
            Err(reason) => {
                send_error(tx, "INVALID_CHAT", reason);
                return;
            }
        };

        let entry = ChatEntry {
            sender_id: player_id,
            sender_name,
            text,
            is_system: false,
            ts_ms: unix_ts_ms(),
        };
        let max_hist = self.config.max_chat_history;
        if let Some(room) = inner.rooms.get_mut(&code) {
            room.last_activity_ms = now_ms;
            push_chat(room, entry.clone(), max_hist);
            broadcast_room(&inner, &code, ServerMsg::ChatMessage { entry });
        }
    }

    fn handle_input(&self, player_id: u32, input: PlayerInput) {
        let sim_tx = {
            let inner = self.lock();
            let Some(code) = inner.players.get(&player_id).and_then(|p| p.room_code.as_ref())
            else {
                return;
            };
            inner
                .rooms
                .get(code)
                .filter(|r| r.phase == RoomPhase::Playing)
                .and_then(|r| r.sim_tx.clone())
        };
        if let Some(sim_tx) = sim_tx {
            let _ = sim_tx.try_send(SimCommand::Input {
                player_id,
                input: sanitize_input(input),
            });
        }
    }

    /// Marks a connection disconnected, triggers immediate host migration if needed,
    /// and starts the 30-second reconnect grace window.
    pub fn on_disconnect(&self, player_id: u32, conn_id: u64) {
        let now = Instant::now();
        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();

        let (code, player_name) = {
            let Some(session) = inner.players.get_mut(&player_id) else {
                return;
            };
            // Ignore stale disconnect events if the player already reconnected on a newer socket.
            if session.conn_id != conn_id {
                return;
            }
            session.connected = false;
            session.disconnected_at = Some(now);
            session.tx = None;
            (session.room_code.clone(), session.name.clone())
        };

        let Some(code) = code else {
            return;
        };
        if !inner.rooms.contains_key(&code) {
            return;
        }

        let remaining_connected: Vec<u32> = inner.rooms[&code]
            .members
            .iter()
            .filter(|m| m.id != player_id && is_connected(&inner, m.id))
            .map(|m| m.id)
            .collect();

        if remaining_connected.is_empty() {
            if let Some(room) = inner.rooms.get_mut(&code) {
                room.empty_since = Some(now);
                room.last_activity_ms = now_ms;
            }
            return;
        }

        let mut notices = vec![system_chat(format!(
            "{player_name} disconnected (30s grace window)."
        ))];
        if inner.rooms[&code].host_id == player_id {
            let new_host_id = remaining_connected[0];
            let new_host_name = player_name_of(&inner, new_host_id);
            inner.rooms.get_mut(&code).expect("checked").host_id = new_host_id;
            notices.push(system_chat(format!("{new_host_name} is now the host.")));
        }

        let max_hist = self.config.max_chat_history;
        if let Some(room) = inner.rooms.get_mut(&code) {
            room.last_activity_ms = now_ms;
            for entry in &notices {
                push_chat(room, entry.clone(), max_hist);
            }
        }

        let snapshot = build_room_snapshot(&inner, &code);
        broadcast_to_ids(&inner, &remaining_connected, ServerMsg::RoomUpdated { snapshot });
        for entry in notices {
            broadcast_to_ids(
                &inner,
                &remaining_connected,
                ServerMsg::ChatMessage { entry },
            );
        }
    }

    /// Reaps expired disconnected player sessions and empty rooms past their grace window.
    pub fn run_cleanup_tick(&self) {
        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();

        // 1. Collect expired disconnected players.
        let expired_players: Vec<(u32, String, Option<String>, String)> = inner
            .players
            .values()
            .filter(|p| {
                !p.connected
                    && p.disconnected_at
                        .is_some_and(|t| t.elapsed() >= self.config.reconnect_grace)
            })
            .map(|p| {
                (
                    p.id,
                    p.reconnect_token.clone(),
                    p.room_code.clone(),
                    p.name.clone(),
                )
            })
            .collect();

        for (pid, token, room_code, pname) in expired_players {
            inner.tokens.remove(&token);
            inner.players.remove(&pid);

            if let Some(code) = room_code
                && inner.rooms.contains_key(&code)
            {
                let sim_tx = {
                    let room = inner.rooms.get_mut(&code).expect("checked");
                    room.members.retain(|m| m.id != pid);
                    room.last_activity_ms = now_ms;
                    room.sim_tx.clone()
                };
                if let Some(sim_tx) = sim_tx {
                    let _ = sim_tx.try_send(SimCommand::RemovePlayer { id: pid });
                }

                let remaining_connected: Vec<u32> = inner.rooms[&code]
                    .members
                    .iter()
                    .filter(|m| is_connected(&inner, m.id))
                    .map(|m| m.id)
                    .collect();

                if remaining_connected.is_empty() {
                    if let Some(room) = inner.rooms.get_mut(&code)
                        && room.empty_since.is_none()
                    {
                        room.empty_since = Some(Instant::now());
                    }
                } else {
                    let mut notices = vec![system_chat(format!("{pname} timed out."))];
                    if inner.rooms[&code].host_id == pid {
                        let new_host_id = remaining_connected[0];
                        let new_host_name = player_name_of(&inner, new_host_id);
                        inner.rooms.get_mut(&code).expect("checked").host_id = new_host_id;
                        notices.push(system_chat(format!("{new_host_name} is now the host.")));
                    }
                    let max_hist = self.config.max_chat_history;
                    if let Some(room) = inner.rooms.get_mut(&code) {
                        for entry in &notices {
                            push_chat(room, entry.clone(), max_hist);
                        }
                    }
                    let snapshot = build_room_snapshot(&inner, &code);
                    broadcast_to_ids(
                        &inner,
                        &remaining_connected,
                        ServerMsg::RoomUpdated { snapshot },
                    );
                    for entry in notices {
                        broadcast_to_ids(
                            &inner,
                            &remaining_connected,
                            ServerMsg::ChatMessage { entry },
                        );
                    }
                }
            }
        }

        // 2. Delete empty rooms after the empty-room grace window.
        let expired_rooms: Vec<String> = inner
            .rooms
            .values()
            .filter(|r| {
                r.empty_since
                    .is_some_and(|t| t.elapsed() >= self.config.empty_room_grace)
            })
            .map(|r| r.code.clone())
            .collect();

        for code in expired_rooms {
            if let Some(mut room) = inner.rooms.remove(&code) {
                if let Some(cancel) = room.sim_cancel.take() {
                    let _ = cancel.send(true);
                }
                room.sim_tx = None;
                for m in room.members {
                    if let Some(p) = inner.players.get_mut(&m.id)
                        && p.room_code.as_deref() == Some(code.as_str())
                    {
                        p.room_code = None;
                    }
                }
            }
        }
    }

    fn room_sim_recipients(&self, room_code: &str, match_gen: u64) -> Option<Vec<mpsc::Sender<ServerMsg>>> {
        let inner = self.lock();
        let room = inner.rooms.get(room_code)?;
        if room.match_gen != match_gen || room.phase != RoomPhase::Playing {
            return None;
        }
        if room.empty_since.is_some() {
            return Some(Vec::new());
        }
        let txs = room
            .members
            .iter()
            .filter_map(|m| inner.players.get(&m.id).and_then(|p| p.tx.clone()))
            .collect();
        Some(txs)
    }

    fn on_match_ended(&self, room_code: &str, match_gen: u64, reason: &str) {
        let now_ms = self.now_monotonic_ms();
        let mut inner = self.lock();
        let Some(room) = inner.rooms.get_mut(room_code) else {
            return;
        };
        if room.match_gen != match_gen || room.phase != RoomPhase::Playing {
            return;
        }
        room.phase = RoomPhase::Ended;
        room.sim_tx = None;
        room.sim_cancel = None;
        room.last_activity_ms = now_ms;
        let entry = system_chat(format!("Match ended: {reason}."));
        push_chat(room, entry.clone(), self.config.max_chat_history);
        let snapshot = build_room_snapshot(&inner, room_code);
        broadcast_room(&inner, room_code, ServerMsg::RoomUpdated { snapshot });
        broadcast_room(&inner, room_code, ServerMsg::ChatMessage { entry });
    }

    fn lock(&self) -> MutexGuard<'_, ServerInner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Spawns the periodic background task that reaps expired sessions and empty rooms.
pub fn spawn_cleanup_task(state: AppState) -> tokio::task::JoinHandle<()> {
    let mut shutdown_rx = state.subscribe_shutdown();
    let interval_dur = state.config().cleanup_interval;
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(interval_dur);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    state.run_cleanup_tick();
                }
                _ = shutdown_rx.changed() => {
                    break;
                }
            }
        }
    })
}

#[allow(clippy::too_many_arguments)]
async fn run_room_simulation(
    state: AppState,
    room_code: String,
    match_gen: u64,
    seed: u64,
    biome_lock: Option<BiomeId>,
    mode: GameMode,
    difficulty: Difficulty,
    initial_players: Vec<(u32, String, HazmatColor, u32)>,
    mut sim_rx: mpsc::Receiver<SimCommand>,
    mut cancel_rx: watch::Receiver<bool>,
) {
    let mut sim = MatchSimulation::new(seed, biome_lock, mode, difficulty);
    for (id, name, color, ping_ms) in initial_players {
        sim.add_player(id, name, color);
        sim.set_player_ping(id, ping_ms);
    }

    let tick_dur = state.config().tick_interval;
    let dt = tick_dur.as_secs_f32();
    let mut ticker = tokio::time::interval(tick_dur);
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = cancel_rx.changed() => {
                break;
            }
            _ = ticker.tick() => {
                // Drain queued player inputs, late joins, and removals before advancing tick.
                while let Ok(cmd) = sim_rx.try_recv() {
                    match cmd {
                        SimCommand::Input { player_id, input } => {
                            sim.apply_input(player_id, input);
                        }
                        SimCommand::AddPlayer { id, name, color, ping_ms } => {
                            sim.add_player(id, name, color);
                            sim.set_player_ping(id, ping_ms);
                        }
                        SimCommand::RemovePlayer { id } => {
                            sim.remove_player(id);
                        }
                    }
                }

                let Some(recipients) = state.room_sim_recipients(&room_code, match_gen) else {
                    break;
                };
                if recipients.is_empty() {
                    // Room temporarily empty within grace window; pause stepping.
                    continue;
                }

                sim.step(dt);
                let snapshot = sim.build_snapshot();
                let ws_msg = ServerMsg::WorldState { snapshot };
                for tx in &recipients {
                    send_snapshot(tx, ws_msg.clone());
                }

                if let Some(stats) = sim.ended.clone() {
                    let reason = stats.reason.clone();
                    let end_msg = ServerMsg::MatchEnded { stats };
                    for tx in &recipients {
                        send_control(tx, end_msg.clone());
                    }
                    state.on_match_ended(&room_code, match_gen, &reason);
                    break;
                }
            }
        }
    }
}

fn send_control(tx: &mpsc::Sender<ServerMsg>, msg: ServerMsg) {
    let _ = tx.try_send(msg);
}

fn send_snapshot(tx: &mpsc::Sender<ServerMsg>, msg: ServerMsg) {
    // Reserve channel headroom so critical lobby/match control frames are never starved.
    if tx.capacity() > CONTROL_RESERVE_SLOTS {
        let _ = tx.try_send(msg);
    }
}

fn send_error(tx: &mpsc::Sender<ServerMsg>, code: &str, message: &str) {
    send_control(
        tx,
        ServerMsg::Error {
            code: code.to_string(),
            message: message.to_string(),
        },
    );
}

fn is_connected(inner: &ServerInner, player_id: u32) -> bool {
    inner.players.get(&player_id).is_some_and(|p| p.connected)
}

fn player_name_of(inner: &ServerInner, player_id: u32) -> String {
    inner
        .players
        .get(&player_id)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "Unknown".to_string())
}

fn other_connected_ids(room: &Room, exclude_id: u32) -> Vec<u32> {
    room.members
        .iter()
        .filter(|m| m.id != exclude_id)
        .map(|m| m.id)
        .collect()
}

fn broadcast_room(inner: &ServerInner, room_code: &str, msg: ServerMsg) {
    let Some(room) = inner.rooms.get(room_code) else {
        return;
    };
    for member in &room.members {
        if let Some(tx) = inner.players.get(&member.id).and_then(|p| p.tx.as_ref()) {
            send_control(tx, msg.clone());
        }
    }
}

fn broadcast_to_ids(inner: &ServerInner, ids: &[u32], msg: ServerMsg) {
    for &id in ids {
        if let Some(tx) = inner.players.get(&id).and_then(|p| p.tx.as_ref()) {
            send_control(tx, msg.clone());
        }
    }
}

fn build_room_snapshot(inner: &ServerInner, code: &str) -> RoomSnapshot {
    let room = &inner.rooms[code];
    let players = room
        .members
        .iter()
        .filter_map(|m| {
            let p = inner.players.get(&m.id)?;
            Some(PlayerLobbyInfo {
                id: p.id,
                name: p.name.clone(),
                color: p.color,
                ready: m.ready,
                is_host: p.id == room.host_id,
                ping_ms: p.ping_ms,
                connected: p.connected,
            })
        })
        .collect();

    RoomSnapshot {
        code: room.code.clone(),
        host_id: room.host_id,
        phase: room.phase,
        settings: room.settings.clone(),
        players,
        recent_chat: room.recent_chat.iter().cloned().collect(),
    }
}

fn build_public_room_list(inner: &ServerInner) -> Vec<RoomSummary> {
    let mut entries: Vec<(u64, RoomSummary)> = inner
        .rooms
        .values()
        .filter(|r| r.settings.is_public)
        .filter_map(|r| {
            let connected_count = r
                .members
                .iter()
                .filter(|m| is_connected(inner, m.id))
                .count();
            if connected_count == 0 {
                return None;
            }
            let summary = RoomSummary {
                code: r.code.clone(),
                name: r.settings.name.clone(),
                host_name: player_name_of(inner, r.host_id),
                player_count: connected_count.min(u8::MAX as usize) as u8,
                max_players: r.settings.max_players,
                phase: r.phase,
                mode: r.settings.mode,
                difficulty: r.settings.difficulty,
                seed: r.settings.seed,
                biome_lock: r.settings.biome_lock,
            };
            Some((r.last_activity_ms, summary))
        })
        .collect();

    entries.sort_by(|(act_a, a), (act_b, b)| {
        b.player_count
            .cmp(&a.player_count)
            .then_with(|| act_b.cmp(act_a))
            .then_with(|| a.code.cmp(&b.code))
    });

    entries.into_iter().map(|(_, s)| s).collect()
}

fn push_chat(room: &mut Room, entry: ChatEntry, max_history: usize) {
    room.recent_chat.push_back(entry);
    while room.recent_chat.len() > max_history {
        room.recent_chat.pop_front();
    }
}

fn system_chat(text: impl Into<String>) -> ChatEntry {
    ChatEntry {
        sender_id: 0,
        sender_name: "SYSTEM".to_string(),
        text: text.into(),
        is_system: true,
        ts_ms: unix_ts_ms(),
    }
}

pub fn unix_ts_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
