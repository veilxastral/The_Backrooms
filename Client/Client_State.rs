//! Shared engine state, input accumulator, and JNI JSON HUD snapshot builder.

use std::collections::{HashSet, VecDeque};
use std::f32::consts::PI;

use backrooms_core::math::wrap_angle;
use backrooms_core::proto::{
    ChatEntry, Difficulty, EntityState, ExitGateState, FlareState, FuseState, GameMode,
    HazmatColor, ItemKind, PingMarker, PlayerInput, PlayerState, RoomSnapshot, RoomSummary,
    RunStats, WorldEvent, WorldSnapshot,
};
use backrooms_core::world::{BiomeId, ChunkCoord, WorldCache, CELL_SIZE};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppMode {
    Menu,
    Connecting,
    OnlineLobby,
    SoloPlaying,
    OnlinePlaying,
    Ended,
    Error,
}

impl AppMode {
    pub fn as_str(self) -> &'static str {
        match self {
            AppMode::Menu => "menu",
            AppMode::Connecting => "connecting",
            AppMode::OnlineLobby => "online_lobby",
            AppMode::SoloPlaying | AppMode::OnlinePlaying => "playing",
            AppMode::Ended => "ended",
            AppMode::Error => "error",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ClientSettings {
    pub quality_level: i32,
    pub vhs_fx: bool,
    pub fov_deg: f32,
    pub master_vol: f32,
    pub ambience_vol: f32,
    pub sfx_vol: f32,
    pub invert_y: bool,
    pub touch_sens: f32,
    pub suit_skin_id: u32,
    pub footprint_style_id: u32,
}

impl Default for ClientSettings {
    fn default() -> Self {
        Self {
            quality_level: 2,
            vhs_fx: true,
            fov_deg: 74.0,
            master_vol: 0.9,
            ambience_vol: 0.78,
            sfx_vol: 0.92,
            invert_y: false,
            touch_sens: 1.0,
            suit_skin_id: 0,
            footprint_style_id: 0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LiveInput {
    pub move_x: f32,
    pub move_z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub sprint: bool,
    pub crouch: bool,
    pub jump_requested: bool,
    pub interact_held: bool,
    pub toggle_flashlight: bool,
    pub drop_flare: bool,
    pub use_almond: bool,
    pub quick_ping: Option<backrooms_core::proto::QuickPingKind>,
    pub seq: u32,
}

impl LiveInput {
    pub fn take_jump_request(&mut self) -> bool {
        std::mem::take(&mut self.jump_requested)
    }

    pub fn drain_to_proto(&mut self) -> PlayerInput {
        self.seq = self.seq.wrapping_add(1);
        let inp = PlayerInput {
            seq: self.seq,
            move_x: self.move_x,
            move_z: self.move_z,
            yaw: self.yaw,
            pitch: self.pitch,
            sprint: self.sprint,
            crouch: self.crouch,
            interact_held: self.interact_held,
            toggle_flashlight: self.toggle_flashlight,
            drop_flare: self.drop_flare,
            use_almond: self.use_almond,
            quick_ping: self.quick_ping,
        };
        self.toggle_flashlight = false;
        self.drop_flare = false;
        self.use_almond = false;
        self.quick_ping = None;
        inp
    }
}

pub struct ClientState {
    pub mode: AppMode,
    pub connected: bool,
    pub player_id: u32,
    pub player_name: String,
    pub player_color: HazmatColor,
    pub rtt_ms: u32,
    pub fps: u32,
    pub error_msg: String,
    pub room: Option<RoomSnapshot>,
    pub rooms: Vec<RoomSummary>,
    pub chat_feed: VecDeque<ChatEntry>,
    pub stats: Option<RunStats>,
    pub active_note_id: i32,
    pub settings: ClientSettings,
    pub input: LiveInput,
    // World replication mirror (used for rendering + HUD computation)
    pub world_seed: u64,
    pub biome_lock: Option<BiomeId>,
    pub match_mode: GameMode,
    pub match_difficulty: Difficulty,
    pub time_sec: f32,
    pub escapes: u32,
    pub players: Vec<PlayerState>,
    pub entities: Vec<EntityState>,
    pub collected_pickups: HashSet<u64>,
    pub flares: Vec<FlareState>,
    pub fuses: Vec<FuseState>,
    pub exit_gates: Vec<ExitGateState>,
    pub pings: Vec<PingMarker>,
    pub pending_audio_events: Vec<WorldEvent>,
    pub smoothed_cam_x: f32,
    pub smoothed_cam_y: f32,
    pub smoothed_cam_z: f32,
    pub solo_reset_requested: bool,
    pub menu_time: f32,
    // Smooth biome transition & dynamic FOV
    pub last_biome: Option<BiomeId>,
    pub transition_fx: f32,
    pub dyn_fov_deg: f32,
    // Active locomotion state exposed to HUD & renderer (updated in Solo & Online)
    pub loco_grounded: bool,
    pub loco_crouch_blend: f32,
    pub loco_land_dip: f32,
    pub loco_air_factor: f32,
    // Online client-side vertical predictor (against untouched server)
    pub ol_foot_y: f32,
    pub ol_vy: f32,
    pub ol_grounded: bool,
    pub ol_coyote: f32,
    pub ol_jump_buf: f32,
    pub ol_crouch_blend: f32,
    pub ol_crouch_vel: f32,
    pub ol_land_dip: f32,
    pub ol_prev_crouching: bool,
}

impl Default for ClientState {
    fn default() -> Self {
        Self {
            mode: AppMode::Menu,
            connected: false,
            player_id: 1,
            player_name: "Gezgin".to_string(),
            player_color: HazmatColor::HazardYellow,
            rtt_ms: 0,
            fps: 60,
            error_msg: String::new(),
            room: None,
            rooms: Vec::new(),
            chat_feed: VecDeque::new(),
            stats: None,
            active_note_id: -1,
            settings: ClientSettings::default(),
            input: LiveInput::default(),
            world_seed: 4815162342,
            biome_lock: None,
            match_mode: GameMode::Endless,
            match_difficulty: Difficulty::Normal,
            time_sec: 0.0,
            escapes: 0,
            players: Vec::new(),
            entities: Vec::new(),
            collected_pickups: HashSet::new(),
            flares: Vec::new(),
            fuses: Vec::new(),
            exit_gates: Vec::new(),
            pings: Vec::new(),
            pending_audio_events: Vec::new(),
            smoothed_cam_x: 8.5 * CELL_SIZE,
            smoothed_cam_y: 1.66,
            smoothed_cam_z: 8.5 * CELL_SIZE,
            solo_reset_requested: false,
            menu_time: 0.0,
            last_biome: None,
            transition_fx: 0.0,
            dyn_fov_deg: 74.0,
            loco_grounded: true,
            loco_crouch_blend: 0.0,
            loco_land_dip: 0.0,
            loco_air_factor: 0.0,
            ol_foot_y: 0.0,
            ol_vy: 0.0,
            ol_grounded: true,
            ol_coyote: 0.11,
            ol_jump_buf: 0.0,
            ol_crouch_blend: 0.0,
            ol_crouch_vel: 0.0,
            ol_land_dip: 0.0,
            ol_prev_crouching: false,
        }
    }
}

impl ClientState {
    pub fn push_chat(&mut self, entry: ChatEntry) {
        self.chat_feed.push_back(entry);
        while self.chat_feed.len() > 36 {
            self.chat_feed.pop_front();
        }
    }

    pub fn apply_snapshot(&mut self, snap: WorldSnapshot) {
        self.world_seed = snap.seed;
        self.biome_lock = snap.biome_lock;
        self.time_sec = snap.time_sec;
        self.escapes = snap.escapes;
        self.players = snap.players;
        self.entities = snap.entities;
        for id in snap.collected_pickups {
            self.collected_pickups.insert(id);
        }
        self.flares = snap.flares;
        self.fuses = snap.fuses;
        self.exit_gates = snap.exit_gates;
        self.pings = snap.pings;
        for ev in snap.events {
            if let WorldEvent::PickupCollected {
                player_id,
                kind: ItemKind::LoreNote,
                note_id,
                ..
            } = &ev
            {
                if *player_id == self.player_id {
                    self.active_note_id = *note_id as i32;
                }
            }
            self.pending_audio_events.push(ev);
        }
    }

    pub fn clear_match_state(&mut self) {
        self.players.clear();
        self.entities.clear();
        self.collected_pickups.clear();
        self.flares.clear();
        self.fuses.clear();
        self.exit_gates.clear();
        self.pings.clear();
        self.active_note_id = -1;
        self.stats = None;
        self.time_sec = 0.0;
        self.escapes = 0;
        self.input.move_x = 0.0;
        self.input.move_z = 0.0;
        self.input.sprint = false;
        self.input.crouch = false;
        self.input.jump_requested = false;
        self.input.interact_held = false;
        self.input.toggle_flashlight = false;
        self.input.drop_flare = false;
        self.input.use_almond = false;
        self.input.quick_ping = None;
        self.input.yaw = 0.0;
        self.input.pitch = 0.0;
        self.smoothed_cam_y = 1.66;
        self.last_biome = None;
        self.transition_fx = 0.0;
        self.dyn_fov_deg = self.settings.fov_deg;
        self.loco_grounded = true;
        self.loco_crouch_blend = 0.0;
        self.loco_land_dip = 0.0;
        self.loco_air_factor = 0.0;
        self.ol_foot_y = 0.0;
        self.ol_vy = 0.0;
        self.ol_grounded = true;
        self.ol_coyote = 0.11;
        self.ol_jump_buf = 0.0;
        self.ol_crouch_blend = 0.0;
        self.ol_crouch_vel = 0.0;
        self.ol_land_dip = 0.0;
        self.ol_prev_crouching = false;
    }

    pub fn local_player(&self) -> Option<&PlayerState> {
        self.players.iter().find(|p| p.id == self.player_id).or_else(|| self.players.first())
    }

    pub fn entity_danger(&self) -> f32 {
        let Some(me) = self.local_player() else {
            return 0.0;
        };
        let mut danger = 0.0f32;
        for e in &self.entities {
            let d = ((e.x - me.x).powi(2) + (e.z - me.z).powi(2)).sqrt();
            let prox = (1.0 - (d / 20.0).clamp(0.0, 1.0)).powf(1.4);
            let mult = if e.state == backrooms_core::proto::EntityAiState::Chase {
                1.0
            } else {
                0.55
            };
            danger = danger.max(prox * mult);
        }
        danger.clamp(0.0, 1.0)
    }

    pub fn compute_interact_hint(&self, world: &mut WorldCache) -> String {
        let Some(me) = self.local_player() else {
            return String::new();
        };
        if me.downed {
            return String::new();
        }
        // Check downed teammates
        for p in &self.players {
            if p.id != me.id && p.downed {
                let d = ((p.x - me.x).powi(2) + (p.z - me.z).powi(2)).sqrt();
                if d < 2.8 {
                    return format!("REVIVE:{}", p.name);
                }
            }
        }
        // Check open exit gates
        for g in &self.exit_gates {
            let d = ((g.x - me.x).powi(2) + (g.z - me.z).powi(2)).sqrt();
            if d < 3.0 {
                if g.open {
                    return "EXIT_OPEN".to_string();
                } else {
                    return format!("EXIT_LOCKED:{}/{}", g.fuses_active, g.fuses_required);
                }
            }
        }
        // Check fuses
        for f in &self.fuses {
            if !f.activated {
                let d = ((f.x - me.x).powi(2) + (f.z - me.z).powi(2)).sqrt();
                if d < 2.8 {
                    return "FUSE".to_string();
                }
            }
        }
        // Nearby uncollected pickups hint
        let cc = ChunkCoord::from_world(me.x, me.z);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let c = world.get_or_generate(ChunkCoord { cx: cc.cx + dx, cz: cc.cz + dz });
                for pk in &c.pickups {
                    if self.collected_pickups.contains(&pk.id) {
                        continue;
                    }
                    let d = ((pk.x - me.x).powi(2) + (pk.z - me.z).powi(2)).sqrt();
                    if d < 2.7 {
                        return match pk.kind {
                            backrooms_core::world::SpawnItemKind::AlmondWater => "PICKUP_ALMOND",
                            backrooms_core::world::SpawnItemKind::Battery => "PICKUP_BATTERY",
                            backrooms_core::world::SpawnItemKind::Glowstick => "PICKUP_GLOWSTICK",
                            backrooms_core::world::SpawnItemKind::LoreNote => "PICKUP_NOTE",
                        }
                        .to_string();
                    }
                }
            }
        }
        String::new()
    }

    pub fn build_ui_json(&self, world: &mut WorldCache) -> String {
        let hud = if let Some(me) = self.local_player() {
            let cc = ChunkCoord::from_world(me.x, me.z);
            let mut markers: Vec<HudMarker> = Vec::new();
            let danger = self.entity_danger();

            // Teammates
            for p in &self.players {
                if p.id == me.id {
                    continue;
                }
                let (dist, bearing) = relative_bearing(me.x, me.z, self.input.yaw, p.x, p.z);
                if dist < 160.0 {
                    markers.push(HudMarker {
                        kind: "teammate",
                        label: p.name.clone(),
                        x: p.x,
                        z: p.z,
                        dist,
                        bearing_deg: bearing,
                        sub: p.color as u8,
                    });
                }
            }
            // Pings
            for pm in &self.pings {
                let (dist, bearing) = relative_bearing(me.x, me.z, self.input.yaw, pm.x, pm.z);
                markers.push(HudMarker {
                    kind: "ping",
                    label: format!("{:?}", pm.kind),
                    x: pm.x,
                    z: pm.z,
                    dist,
                    bearing_deg: bearing,
                    sub: pm.kind as u8,
                });
            }
            // Fuses & exit gates
            let mut fuses_active = 0u8;
            let mut fuses_required = 3u8;
            let mut exit_open = false;
            let mut best_gate_dist = f32::MAX;
            for g in &self.exit_gates {
                let (dist, bearing) = relative_bearing(me.x, me.z, self.input.yaw, g.x, g.z);
                if dist < best_gate_dist {
                    best_gate_dist = dist;
                    fuses_active = g.fuses_active;
                    fuses_required = g.fuses_required;
                    exit_open = g.open;
                }
                if dist < 180.0 {
                    markers.push(HudMarker {
                        kind: "exit",
                        label: "EXIT".into(),
                        x: g.x,
                        z: g.z,
                        dist,
                        bearing_deg: bearing,
                        sub: if g.open { 1 } else { 0 },
                    });
                }
            }
            for f in &self.fuses {
                if f.activated {
                    continue;
                }
                let (dist, bearing) = relative_bearing(me.x, me.z, self.input.yaw, f.x, f.z);
                if dist < 140.0 {
                    markers.push(HudMarker {
                        kind: "fuse",
                        label: "FUSE".into(),
                        x: f.x,
                        z: f.z,
                        dist,
                        bearing_deg: bearing,
                        sub: 0,
                    });
                }
            }
            // Entities only appear on radar when very close (tension!)
            for e in &self.entities {
                let (dist, bearing) = relative_bearing(me.x, me.z, self.input.yaw, e.x, e.z);
                if dist < 24.0 {
                    markers.push(HudMarker {
                        kind: "entity",
                        label: format!("{:?}", e.kind),
                        x: e.x,
                        z: e.z,
                        dist,
                        bearing_deg: bearing,
                        sub: e.kind as u8,
                    });
                }
            }

            let interact_hint = self.compute_interact_hint(world);
            Some(HudPayload {
                x: me.x,
                y: me.y,
                z: me.z,
                yaw: self.input.yaw,
                chunk_x: cc.cx,
                chunk_z: cc.cz,
                biome: me.biome as u8,
                biome_name_tr: me.biome.name_tr(),
                biome_name_en: me.biome.name_en(),
                health: me.health,
                stamina: me.stamina,
                sanity: me.sanity,
                battery: me.battery,
                flashlight_on: me.flashlight_on,
                sprinting: me.sprinting,
                crouching: if self.mode == AppMode::OnlinePlaying {
                    self.ol_prev_crouching
                } else {
                    me.crouching
                },
                airborne: !self.loco_grounded,
                crouch_blend: self.loco_crouch_blend.clamp(0.0, 1.0),
                land_dip: self.loco_land_dip.clamp(0.0, 1.0),
                transition_fx: self.transition_fx.clamp(0.0, 1.0),
                downed: me.downed,
                revive_progress: me.revive_progress,
                glowsticks: me.glowsticks,
                almond_waters: me.almond_waters,
                notes_found: me.notes_found,
                distance_m: me.distance_m,
                escapes: self.escapes,
                entity_danger: danger,
                fuses_active,
                fuses_required,
                exit_open,
                interact_hint,
                active_note_id: self.active_note_id,
                time_sec: self.time_sec,
                markers,
            })
        } else {
            None
        };

        let chat_vec: Vec<&ChatEntry> = self.chat_feed.iter().collect();
        let payload = UiStatePayload {
            mode: self.mode.as_str(),
            connected: self.connected,
            player_id: self.player_id,
            rtt_ms: self.rtt_ms,
            fps: self.fps,
            error_msg: &self.error_msg,
            room: &self.room,
            rooms: &self.rooms,
            hud,
            stats: &self.stats,
            chat_feed: chat_vec,
        };
        serde_json::to_string(&payload).unwrap_or_else(|_| "{\"mode\":\"menu\"}".to_string())
    }
}

fn relative_bearing(ox: f32, oz: f32, yaw: f32, tx: f32, tz: f32) -> (f32, f32) {
    let dx = tx - ox;
    let dz = tz - oz;
    let dist = (dx * dx + dz * dz).sqrt();
    // Matches forward_from_yaw_pitch (yaw=0 faces -Z, positive yaw rotates right toward +X).
    let world_angle = dx.atan2(-dz);
    let rel = wrap_angle(world_angle - yaw);
    (dist, rel * (180.0 / PI))
}

#[derive(Serialize)]
struct HudMarker {
    kind: &'static str,
    label: String,
    x: f32,
    z: f32,
    dist: f32,
    bearing_deg: f32,
    sub: u8,
}

#[derive(Serialize)]
struct HudPayload {
    x: f32,
    y: f32,
    z: f32,
    yaw: f32,
    chunk_x: i32,
    chunk_z: i32,
    biome: u8,
    biome_name_tr: &'static str,
    biome_name_en: &'static str,
    health: f32,
    stamina: f32,
    sanity: f32,
    battery: f32,
    flashlight_on: bool,
    sprinting: bool,
    crouching: bool,
    airborne: bool,
    crouch_blend: f32,
    land_dip: f32,
    transition_fx: f32,
    downed: bool,
    revive_progress: f32,
    glowsticks: u8,
    almond_waters: u8,
    notes_found: u16,
    distance_m: f32,
    escapes: u32,
    entity_danger: f32,
    fuses_active: u8,
    fuses_required: u8,
    exit_open: bool,
    interact_hint: String,
    active_note_id: i32,
    time_sec: f32,
    markers: Vec<HudMarker>,
}

#[derive(Serialize)]
struct UiStatePayload<'a> {
    mode: &'static str,
    connected: bool,
    player_id: u32,
    rtt_ms: u32,
    fps: u32,
    error_msg: &'a str,
    room: &'a Option<RoomSnapshot>,
    rooms: &'a Vec<RoomSummary>,
    hud: Option<HudPayload>,
    stats: &'a Option<RunStats>,
    chat_feed: Vec<&'a ChatEntry>,
}
