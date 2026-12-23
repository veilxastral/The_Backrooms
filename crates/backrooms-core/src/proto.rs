//! Versioned multiplayer & UI protocol shared across server, core sim, and Android client.

use crate::world::BiomeId;
use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum HazmatColor {
    HazardYellow = 0,
    SafetyOrange = 1,
    BioWhite = 2,
    SlateSteel = 3,
    FieldOlive = 4,
    DeepTeal = 5,
}

impl HazmatColor {
    pub fn rgb(self) -> [f32; 3] {
        match self {
            HazmatColor::HazardYellow => [0.92, 0.78, 0.16],
            HazmatColor::SafetyOrange => [0.93, 0.42, 0.14],
            HazmatColor::BioWhite => [0.85, 0.87, 0.84],
            HazmatColor::SlateSteel => [0.46, 0.54, 0.62],
            HazmatColor::FieldOlive => [0.45, 0.54, 0.34],
            HazmatColor::DeepTeal => [0.18, 0.66, 0.68],
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v % 6 {
            0 => Self::HazardYellow,
            1 => Self::SafetyOrange,
            2 => Self::BioWhite,
            3 => Self::SlateSteel,
            4 => Self::FieldOlive,
            _ => Self::DeepTeal,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameMode {
    Endless,
    EscapeFuses,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Explorer,
    Normal,
    Nightmare,
}

impl Difficulty {
    pub fn entity_speed_mult(self) -> f32 {
        match self {
            Difficulty::Explorer => 0.72,
            Difficulty::Normal => 1.0,
            Difficulty::Nightmare => 1.24,
        }
    }

    pub fn sanity_drain_mult(self) -> f32 {
        match self {
            Difficulty::Explorer => 0.5,
            Difficulty::Normal => 1.0,
            Difficulty::Nightmare => 1.55,
        }
    }

    pub fn max_entities_per_player(self) -> usize {
        match self {
            Difficulty::Explorer => 1,
            Difficulty::Normal => 2,
            Difficulty::Nightmare => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoomPhase {
    Lobby,
    Playing,
    Ended,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomSettings {
    pub name: String,
    pub max_players: u8,
    pub is_public: bool,
    pub mode: GameMode,
    pub difficulty: Difficulty,
    pub seed: u64,
    pub biome_lock: Option<BiomeId>,
}

impl Default for RoomSettings {
    fn default() -> Self {
        Self {
            name: "Liminal Squad".to_string(),
            max_players: 4,
            is_public: true,
            mode: GameMode::Endless,
            difficulty: Difficulty::Normal,
            seed: 4815162342,
            biome_lock: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomSummary {
    pub code: String,
    pub name: String,
    pub host_name: String,
    pub player_count: u8,
    pub max_players: u8,
    pub phase: RoomPhase,
    pub mode: GameMode,
    pub difficulty: Difficulty,
    pub seed: u64,
    pub biome_lock: Option<BiomeId>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerLobbyInfo {
    pub id: u32,
    pub name: String,
    pub color: HazmatColor,
    pub ready: bool,
    pub is_host: bool,
    pub ping_ms: u32,
    pub connected: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatEntry {
    pub sender_id: u32,
    pub sender_name: String,
    pub text: String,
    pub is_system: bool,
    pub ts_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomSnapshot {
    pub code: String,
    pub host_id: u32,
    pub phase: RoomPhase,
    pub settings: RoomSettings,
    pub players: Vec<PlayerLobbyInfo>,
    pub recent_chat: Vec<ChatEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuickPingKind {
    Danger,
    Item,
    Here,
    GroupUp,
    Exit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum EntityKind {
    Bacteria = 0,
    Smiler = 1,
    Hound = 2,
    Partygoer = 3,
    SkinStealer = 4,
    PlushDino = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityAiState {
    Patrol,
    Investigate,
    Stalk,
    Chase,
    Retreat,
    Search,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemKind {
    AlmondWater,
    Battery,
    Glowstick,
    LoreNote,
}

/// Authoritative per-player state sent in 20 Hz world snapshots.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerState {
    pub id: u32,
    pub name: String,
    pub color: HazmatColor,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub vx: f32,
    pub vz: f32,
    pub sprinting: bool,
    pub crouching: bool,
    pub flashlight_on: bool,
    pub battery: f32,
    pub stamina: f32,
    pub sanity: f32,
    pub health: f32,
    pub downed: bool,
    pub revive_progress: f32,
    pub glowsticks: u8,
    pub almond_waters: u8,
    pub notes_found: u16,
    pub distance_m: f32,
    pub ping_ms: u32,
    pub walk_phase: f32,
    pub biome: BiomeId,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EntityState {
    pub id: u32,
    pub kind: EntityKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub state: EntityAiState,
    pub twitch: f32,
    pub target_player: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FlareState {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub color: [f32; 3],
    pub life_left: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FuseState {
    pub id: u64,
    pub sector_x: i32,
    pub sector_z: i32,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub activated: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExitGateState {
    pub id: u64,
    pub sector_x: i32,
    pub sector_z: i32,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub fuses_active: u8,
    pub fuses_required: u8,
    pub open: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PingMarker {
    pub id: u32,
    pub sender_id: u32,
    pub sender_name: String,
    pub kind: QuickPingKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub ttl: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum WorldEvent {
    PickupCollected {
        player_id: u32,
        pickup_id: u64,
        kind: ItemKind,
        note_id: u16,
        x: f32,
        z: f32,
    },
    FuseActivated {
        player_id: u32,
        fuse_id: u64,
        sector_x: i32,
        sector_z: i32,
        x: f32,
        z: f32,
    },
    ExitOpened {
        sector_x: i32,
        sector_z: i32,
        x: f32,
        z: f32,
    },
    SectorEscaped {
        sector_x: i32,
        sector_z: i32,
        escapes: u32,
    },
    FlareDropped {
        player_id: u32,
        x: f32,
        z: f32,
    },
    EntityShriek {
        entity_id: u32,
        kind: EntityKind,
        x: f32,
        z: f32,
    },
    PlayerDamaged {
        player_id: u32,
        downed: bool,
        x: f32,
        z: f32,
    },
    PlayerRevived {
        player_id: u32,
        reviver_id: u32,
        x: f32,
        z: f32,
    },
    AlmondUsed {
        player_id: u32,
    },
    BatteryUsed {
        player_id: u32,
    },
    FlashlightClicked {
        player_id: u32,
        on: bool,
        x: f32,
        z: f32,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RunStats {
    pub elapsed_sec: f32,
    pub max_distance_m: f32,
    pub escapes: u32,
    pub fuses_activated: u32,
    pub notes_found: u32,
    pub revives: u32,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub tick: u64,
    pub time_sec: f32,
    pub seed: u64,
    pub biome_lock: Option<BiomeId>,
    pub escapes: u32,
    pub players: Vec<PlayerState>,
    pub entities: Vec<EntityState>,
    pub collected_pickups: Vec<u64>,
    pub flares: Vec<FlareState>,
    pub fuses: Vec<FuseState>,
    pub exit_gates: Vec<ExitGateState>,
    pub pings: Vec<PingMarker>,
    pub events: Vec<WorldEvent>,
}

/// Player input frame submitted continuously during active gameplay.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PlayerInput {
    pub seq: u32,
    /// Strafe input [-1.0, 1.0].
    pub move_x: f32,
    /// Forward input [-1.0, 1.0].
    pub move_z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub sprint: bool,
    pub crouch: bool,
    pub interact_held: bool,
    pub toggle_flashlight: bool,
    pub drop_flare: bool,
    pub use_almond: bool,
    pub quick_ping: Option<QuickPingKind>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMsg {
    Hello {
        protocol_version: u32,
        player_name: String,
        color: HazmatColor,
        reconnect_token: Option<String>,
    },
    ListRooms,
    CreateRoom {
        settings: RoomSettings,
    },
    JoinRoom {
        code: String,
    },
    LeaveRoom,
    SetReady {
        ready: bool,
    },
    SetColor {
        color: HazmatColor,
    },
    UpdateRoomSettings {
        settings: RoomSettings,
    },
    StartMatch,
    KickPlayer {
        target_id: u32,
    },
    ReturnToLobby,
    Chat {
        text: String,
    },
    Input {
        input: PlayerInput,
    },
    Ping {
        client_ms: u64,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ServerMsg {
    Welcome {
        player_id: u32,
        reconnect_token: String,
        server_version: String,
    },
    RoomList {
        rooms: Vec<RoomSummary>,
    },
    RoomJoined {
        snapshot: RoomSnapshot,
    },
    RoomUpdated {
        snapshot: RoomSnapshot,
    },
    RoomLeft,
    ChatMessage {
        entry: ChatEntry,
    },
    MatchStarted {
        seed: u64,
        biome_lock: Option<BiomeId>,
        mode: GameMode,
        difficulty: Difficulty,
    },
    WorldState {
        snapshot: WorldSnapshot,
    },
    MatchEnded {
        stats: RunStats,
    },
    Error {
        code: String,
        message: String,
    },
    Pong {
        client_ms: u64,
        server_ms: u64,
    },
}
