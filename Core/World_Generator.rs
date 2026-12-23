//! Shared deterministic infinite chunk generator, biome rules, and collision queries.

use crate::math::{hash_coords, hash_f32, smooth_value_noise_2d, Rng64, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

pub const CHUNK_SIZE: i32 = 16;
pub const CELL_SIZE: f32 = 3.2;
pub const CHUNK_WORLD_SIZE: f32 = (CHUNK_SIZE as f32) * CELL_SIZE; // 51.2m per chunk
pub const PLAYER_RADIUS: f32 = 0.42;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChunkCoord {
    pub cx: i32,
    pub cz: i32,
}

impl ChunkCoord {
    #[inline]
    pub fn from_world(x: f32, z: f32) -> Self {
        Self {
            cx: (x / CHUNK_WORLD_SIZE).floor() as i32,
            cz: (z / CHUNK_WORLD_SIZE).floor() as i32,
        }
    }

    #[inline]
    pub fn origin_world(self) -> (f32, f32) {
        (
            self.cx as f32 * CHUNK_WORLD_SIZE,
            self.cz as f32 * CHUNK_WORLD_SIZE,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum BiomeId {
    Level0Lobby = 0,
    Level1Habitable = 1,
    Level2PipeDreams = 2,
    Poolrooms = 3,
    Level3Electrical = 4,
    Level4Office = 5,
    Level5Hotel = 6,
    Level6LightsOut = 7,
    Level7Thalassophobia = 8,
    Level8Caves = 9,
    Level9Suburbs = 10,
    Level10Wheatfield = 11,
    Level11City = 12,
    Level14Paradise = 13,
    Level18Memories = 14,
    Level52School = 15,
    Level69RoadTrip = 16,
    Level94Motion = 17,
    Level97Lighthouse = 18,
    Level188Courtyard = 19,
    Level906Archive = 20,
    LevelFun = 21,
    LevelRun = 22,
    LevelTheEnd = 23,
    Level3999Arcade = 24,
}

impl BiomeId {
    pub const ALL: [BiomeId; 25] = [
        Self::Level0Lobby,
        Self::Level1Habitable,
        Self::Level2PipeDreams,
        Self::Poolrooms,
        Self::Level3Electrical,
        Self::Level4Office,
        Self::Level5Hotel,
        Self::Level6LightsOut,
        Self::Level7Thalassophobia,
        Self::Level8Caves,
        Self::Level9Suburbs,
        Self::Level10Wheatfield,
        Self::Level11City,
        Self::Level14Paradise,
        Self::Level18Memories,
        Self::Level52School,
        Self::Level69RoadTrip,
        Self::Level94Motion,
        Self::Level97Lighthouse,
        Self::Level188Courtyard,
        Self::Level906Archive,
        Self::LevelFun,
        Self::LevelRun,
        Self::LevelTheEnd,
        Self::Level3999Arcade,
    ];

    pub fn from_u8(v: u8) -> Self {
        Self::ALL[(v as usize) % Self::ALL.len()]
    }

    pub fn spec(self) -> &'static crate::levels::LevelSpec {
        crate::levels::level_spec(self)
    }

    pub fn ceiling_height(self) -> f32 {
        self.spec().ceiling_height
    }

    pub fn fog_color(self) -> [f32; 3] {
        self.spec().fog_color
    }

    pub fn fog_density(self) -> f32 {
        self.spec().fog_density
    }

    pub fn ambient_color(self) -> [f32; 3] {
        self.spec().ambient_color
    }

    pub fn code(self) -> &'static str {
        self.spec().code
    }

    pub fn name_tr(self) -> &'static str {
        self.spec().name_tr
    }

    pub fn name_en(self) -> &'static str {
        self.spec().name_en
    }

    pub fn hazard_tr(self) -> &'static str {
        self.spec().hazard_tr
    }

    pub fn hazard_en(self) -> &'static str {
        self.spec().hazard_en
    }

    pub fn rule_tr(self) -> &'static str {
        self.spec().rule_tr
    }

    pub fn rule_en(self) -> &'static str {
        self.spec().rule_en
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TileType {
    Floor = 0,
    Wall = 1,
    Pillar = 2,
    ShallowWater = 3,
    GrateFloor = 4,
    WoodFloor = 5,
    CeramicTile = 6,
    Asphalt = 7,
    Grass = 8,
    RedCarpet = 9,
    Linoleum = 10,
}

impl TileType {
    #[inline]
    pub fn is_solid(self) -> bool {
        matches!(self, TileType::Wall | TileType::Pillar)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightMode {
    Steady,
    Hum,
    Flicker,
    Dead,
    Strobe,
}

#[derive(Clone, Copy, Debug)]
pub struct LightSpec {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub color: [f32; 3],
    pub intensity: f32,
    pub seed: f32,
    pub mode: LightMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    OfficeDesk,
    SupplyCrate,
    MetalCabinet,
    OverheadPipeX,
    OverheadPipeZ,
    HazardSign,
    FloorPuddle,
    SkylightBeam,
    WallVent,
    WetFloorSign,
    SchoolLocker,
    Bookshelf,
    CrtTerminal,
    StreetLamp,
    ArcadeCabinet,
    HospitalGurney,
    PartyBalloon,
    PartyTable,
    Gravestone,
    PineTree,
    CrimsonTree,
    Chandelier,
    Barrel,
    ParkedCar,
    HayBale,
    VendingMachine,
    AngelStatue,
    PoolLadder,
}

#[derive(Clone, Copy, Debug)]
pub struct PropSpec {
    pub kind: PropKind,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpawnItemKind {
    AlmondWater,
    Battery,
    Glowstick,
    LoreNote,
}

#[derive(Clone, Copy, Debug)]
pub struct PickupSpawn {
    pub id: u64,
    pub kind: SpawnItemKind,
    pub x: f32,
    pub z: f32,
    pub note_id: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct FuseSpawn {
    pub id: u64,
    pub sector_key: (i32, i32),
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ExitGateSpawn {
    pub id: u64,
    pub sector_key: (i32, i32),
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}

#[derive(Clone, Debug)]
pub struct ChunkData {
    pub coord: ChunkCoord,
    pub biome: BiomeId,
    pub ceiling_height: f32,
    pub tiles: [TileType; (CHUNK_SIZE * CHUNK_SIZE) as usize],
    /// Deterministic stain/variant seed per cell [0.0, 1.0].
    pub variants: [f32; (CHUNK_SIZE * CHUNK_SIZE) as usize],
    pub lights: Vec<LightSpec>,
    pub props: Vec<PropSpec>,
    pub pickups: Vec<PickupSpawn>,
    pub fuses: Vec<FuseSpawn>,
    pub exit_gate: Option<ExitGateSpawn>,
}

impl ChunkData {
    #[inline]
    pub fn idx(lx: i32, lz: i32) -> usize {
        (lz * CHUNK_SIZE + lx) as usize
    }

    #[inline]
    pub fn tile(&self, lx: i32, lz: i32) -> TileType {
        if lx < 0 || lz < 0 || lx >= CHUNK_SIZE || lz >= CHUNK_SIZE {
            return TileType::Wall;
        }
        self.tiles[Self::idx(lx, lz)]
    }

    #[inline]
    pub fn set_tile(&mut self, lx: i32, lz: i32, t: TileType) {
        if lx >= 0 && lz >= 0 && lx < CHUNK_SIZE && lz < CHUNK_SIZE {
            self.tiles[Self::idx(lx, lz)] = t;
        }
    }

    #[inline]
    pub fn cell_center(&self, lx: i32, lz: i32) -> (f32, f32) {
        let (ox, oz) = self.coord.origin_world();
        (
            ox + (lx as f32 + 0.5) * CELL_SIZE,
            oz + (lz as f32 + 0.5) * CELL_SIZE,
        )
    }
}

/// Choose biome deterministically for an infinite chunk coordinate.
/// Origin neighborhood always starts in iconic Level 0 Lobby when unlocked;
/// traveling across infinite chunks weaves all 25 canonical Backrooms levels.
pub fn biome_for_chunk(seed: u64, coord: ChunkCoord, biome_lock: Option<BiomeId>) -> BiomeId {
    if let Some(locked) = biome_lock {
        return locked;
    }
    let dist_chunks = ((coord.cx * coord.cx + coord.cz * coord.cz) as f32).sqrt();
    if dist_chunks < 1.6 {
        return BiomeId::Level0Lobby;
    }
    // Check special sanctuary pockets cleanly.
    let n_pool = smooth_value_noise_2d(seed, coord.cx as f32 * 0.23, coord.cz as f32 * 0.23, 901);
    if n_pool > 0.84 && dist_chunks >= 2.2 {
        return BiomeId::Poolrooms;
    }
    // Macro cellular zone index cycles smoothly across all 25 levels as you explore infinitely.
    let macro_x = (coord.cx as f32 * 0.25).floor() as i32;
    let macro_z = (coord.cz as f32 * 0.25).floor() as i32;
    let h = hash_coords(seed, macro_x, macro_z, 0x2525_CAFE);
    let idx = (h % (BiomeId::ALL.len() as u64)) as usize;
    BiomeId::ALL[idx]
}

/// Symmetric deterministic border openings between two adjacent chunks.
/// axis = 0 -> horizontal edge separating (cx, cz) north edge and (cx, cz-1) south edge.
/// axis = 1 -> vertical edge separating (cx, cz) west edge and (cx-1, cz) east edge.
fn edge_openings(seed: u64, edge_cx: i32, edge_cz: i32, axis: u64) -> [i32; 3] {
    let mut rng = Rng64::new(hash_coords(seed, edge_cx, edge_cz, 0xE06E + axis * 97));
    let a = 2 + rng.range_u32(3) as i32; // 2..=4
    let b = 7 + rng.range_u32(2) as i32; // 7..=8
    let c = 11 + rng.range_u32(3) as i32; // 11..=13
    [a, b, c]
}

fn sector_key_for_chunk(coord: ChunkCoord) -> (i32, i32) {
    // 3x3 chunk sectors (~153m x 153m) each host 3 fuse boxes + 1 elevator exit gate.
    (coord.cx.div_euclid(3), coord.cz.div_euclid(3))
}

fn carve_rect(chunk: &mut ChunkData, x0: i32, z0: i32, x1: i32, z1: i32, floor: TileType) {
    for z in z0..=z1 {
        for x in x0..=x1 {
            if x >= 1 && z >= 1 && x < CHUNK_SIZE - 1 && z < CHUNK_SIZE - 1 {
                chunk.set_tile(x, z, floor);
            }
        }
    }
}

pub fn generate_chunk(seed: u64, coord: ChunkCoord, biome_lock: Option<BiomeId>) -> ChunkData {
    use crate::levels::{LayoutKind, LevelRule};

    let biome = biome_for_chunk(seed, coord, biome_lock);
    let spec = biome.spec();
    let ceil = spec.ceiling_height;
    let base_floor = spec.base_floor;

    let mut chunk = ChunkData {
        coord,
        biome,
        ceiling_height: ceil,
        tiles: [TileType::Wall; (CHUNK_SIZE * CHUNK_SIZE) as usize],
        variants: [0.0; (CHUNK_SIZE * CHUNK_SIZE) as usize],
        lights: Vec::with_capacity(24),
        props: Vec::with_capacity(28),
        pickups: Vec::with_capacity(8),
        fuses: Vec::new(),
        exit_gate: None,
    };

    let mut rng = Rng64::new(hash_coords(seed, coord.cx, coord.cz, 0xBAC4_2026));

    // Fill per-cell texture variation deterministically.
    for z in 0..CHUNK_SIZE {
        for x in 0..CHUNK_SIZE {
            chunk.variants[ChunkData::idx(x, z)] =
                hash_f32(seed, coord.cx * CHUNK_SIZE + x, coord.cz * CHUNK_SIZE + z, 113);
        }
    }

    // 1. Distinct architectural geometry tailored to all 25 canonical Backrooms levels!
    let style = rng.range_u32(4);
    match spec.layout {
        LayoutKind::LobbyPartitions => {
            if coord.cx == 0 && coord.cz == 0 {
                carve_rect(&mut chunk, 2, 2, 13, 13, TileType::Floor);
                for &px in &[4, 11] {
                    chunk.set_tile(px, 4, TileType::Pillar);
                    chunk.set_tile(px, 11, TileType::Pillar);
                }
                chunk.set_tile(6, 5, TileType::Wall);
                chunk.set_tile(7, 5, TileType::Wall);
                chunk.set_tile(9, 10, TileType::Wall);
                chunk.set_tile(10, 10, TileType::Wall);
                chunk.set_tile(3, 8, TileType::Wall);
                chunk.set_tile(12, 7, TileType::Wall);
            } else if style == 0 {
                carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Floor);
                for z in (3..=12).step_by(3) {
                    for x in (3..=12).step_by(3) {
                        if rng.chance(0.82) {
                            chunk.set_tile(x, z, TileType::Pillar);
                        }
                    }
                }
            } else if style == 1 {
                carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Floor);
                for z in 1..15 {
                    if z != 3 && z != 4 && z != 8 && z != 12 {
                        chunk.set_tile(5, z, TileType::Wall);
                        chunk.set_tile(10, z, TileType::Wall);
                    }
                }
                for x in 1..15 {
                    if x != 2 && x != 3 && x != 7 && x != 8 && x != 12 && x != 13 {
                        chunk.set_tile(x, 6, TileType::Wall);
                        chunk.set_tile(x, 11, TileType::Wall);
                    }
                }
                for _ in 0..8 {
                    let rx = 2 + rng.range_u32(12) as i32;
                    let rz = 2 + rng.range_u32(12) as i32;
                    chunk.set_tile(rx, rz, TileType::Floor);
                }
            } else {
                for i in 0..5 {
                    let w = 3 + rng.range_u32(5) as i32;
                    let h = 3 + rng.range_u32(5) as i32;
                    let x0 = 1 + rng.range_u32((CHUNK_SIZE - 2 - w).max(1) as u32) as i32;
                    let z0 = 1 + rng.range_u32((CHUNK_SIZE - 2 - h).max(1) as u32) as i32;
                    carve_rect(&mut chunk, x0, z0, x0 + w, z0 + h, TileType::Floor);
                    if i == 0 {
                        chunk.set_tile((x0 + 1).clamp(2, 13), (z0 + 1).clamp(2, 13), TileType::Pillar);
                    }
                }
                carve_rect(&mut chunk, 2, 7, 13, 8, TileType::Floor);
                carve_rect(&mut chunk, 7, 2, 8, 13, TileType::Floor);
            }
        }
        LayoutKind::ConcreteWarehouse => {
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Floor);
            for z in (3..=12).step_by(4) {
                for x in (3..=12).step_by(4) {
                    chunk.set_tile(x, z, TileType::Pillar);
                }
            }
            if style % 2 == 0 {
                for x in 1..15 {
                    if x < 6 || x > 9 {
                        chunk.set_tile(x, 7, TileType::Wall);
                    }
                }
            } else {
                for z in 1..15 {
                    if z < 5 || z > 10 {
                        chunk.set_tile(8, z, TileType::Wall);
                    }
                }
            }
        }
        LayoutKind::TightPipeTunnels => {
            carve_rect(&mut chunk, 2, 2, 13, 3, base_floor);
            carve_rect(&mut chunk, 2, 7, 13, 8, base_floor);
            carve_rect(&mut chunk, 2, 12, 13, 13, base_floor);
            carve_rect(&mut chunk, 2, 2, 3, 13, base_floor);
            carve_rect(&mut chunk, 7, 2, 8, 13, base_floor);
            carve_rect(&mut chunk, 12, 2, 13, 13, base_floor);
            let extra_x = 4 + rng.range_u32(3) as i32;
            let extra_z = 4 + rng.range_u32(3) as i32;
            carve_rect(&mut chunk, extra_x, extra_z, extra_x + 2, extra_z + 2, TileType::Floor);
            chunk.set_tile(5, 5, TileType::Wall);
            chunk.set_tile(10, 10, TileType::Wall);
        }
        LayoutKind::ElectricalSubstation => {
            // Brick breaker halls + generator bays + central Angel Sanctum alcove!
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Floor);
            for z in (4..=11).step_by(3) {
                chunk.set_tile(4, z, TileType::Pillar);
                chunk.set_tile(11, z, TileType::Pillar);
            }
            for x in 2..=5 {
                chunk.set_tile(x, 7, TileType::Wall);
            }
            for x in 10..=13 {
                chunk.set_tile(x, 7, TileType::Wall);
            }
            chunk.set_tile(6, 3, TileType::GrateFloor);
            chunk.set_tile(7, 3, TileType::GrateFloor);
            chunk.set_tile(8, 12, TileType::GrateFloor);
            chunk.set_tile(9, 12, TileType::GrateFloor);
        }
        LayoutKind::OfficeCubicles => {
            // Corporate grid of cubicle bays and bright main aisle.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Floor);
            for &bx in &[3, 6, 10, 13] {
                chunk.set_tile(bx, 4, TileType::Pillar);
                chunk.set_tile(bx, 5, TileType::Wall);
                chunk.set_tile(bx, 10, TileType::Wall);
                chunk.set_tile(bx, 11, TileType::Pillar);
            }
            carve_rect(&mut chunk, 7, 1, 8, 14, TileType::Linoleum);
        }
        LayoutKind::HotelCorridors => {
            // Grand Art Deco red-carpet corridor loop with chandelier ballroom center & rooms.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::RedCarpet);
            for z in 4..=11 {
                if z != 7 && z != 8 {
                    chunk.set_tile(4, z, TileType::Wall);
                    chunk.set_tile(11, z, TileType::Wall);
                }
            }
            for x in 4..=11 {
                if x != 7 && x != 8 {
                    chunk.set_tile(x, 4, TileType::Wall);
                    chunk.set_tile(x, 11, TileType::Wall);
                }
            }
            // Checkerboard marble dancefloor in central ballroom.
            carve_rect(&mut chunk, 6, 6, 9, 9, TileType::CeramicTile);
        }
        LayoutKind::PitchBlackMaze => {
            // Claustrophobic dark concrete labyrinth — stay close to walls!
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Floor);
            for z in (3..=12).step_by(3) {
                for x in 2..14 {
                    if (x + z) % 5 != 0 {
                        chunk.set_tile(x, z, TileType::Wall);
                    }
                }
            }
            carve_rect(&mut chunk, 7, 1, 8, 14, TileType::Floor);
            carve_rect(&mut chunk, 1, 7, 14, 8, TileType::Floor);
        }
        LayoutKind::FloodedOceanHouse => {
            // Vast frigid ocean with wooden plank piers and solitary house island.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::ShallowWater);
            // Cross wooden boardwalk docks
            carve_rect(&mut chunk, 7, 1, 8, 14, TileType::WoodFloor);
            carve_rect(&mut chunk, 1, 7, 14, 8, TileType::WoodFloor);
            if coord.cx == 0 && coord.cz == 0 {
                // Iconic entrance island platform
                carve_rect(&mut chunk, 5, 5, 10, 10, TileType::WoodFloor);
            }
            chunk.set_tile(3, 3, TileType::Pillar);
            chunk.set_tile(12, 3, TileType::Pillar);
            chunk.set_tile(3, 12, TileType::Pillar);
            chunk.set_tile(12, 12, TileType::Pillar);
        }
        LayoutKind::CavernSystem => {
            // Organic rocky caves carved via radial noise chambers & winding passages.
            for z in 1..CHUNK_SIZE - 1 {
                for x in 1..CHUNK_SIZE - 1 {
                    let n = smooth_value_noise_2d(
                        seed,
                        (coord.cx * CHUNK_SIZE + x) as f32 * 0.24,
                        (coord.cz * CHUNK_SIZE + z) as f32 * 0.24,
                        808,
                    );
                    if n > 0.36 {
                        chunk.set_tile(x, z, if n > 0.72 { TileType::ShallowWater } else { TileType::Asphalt });
                    } else if n > 0.28 {
                        chunk.set_tile(x, z, TileType::Pillar);
                    }
                }
            }
            carve_rect(&mut chunk, 6, 2, 9, 13, TileType::Asphalt);
            carve_rect(&mut chunk, 2, 6, 13, 9, TileType::Asphalt);
        }
        LayoutKind::SuburbanNight => {
            // Midnight wet-asphalt streets bordered by yard lawns & dark house facades.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Grass);
            carve_rect(&mut chunk, 6, 1, 9, 14, TileType::Asphalt);
            carve_rect(&mut chunk, 1, 6, 14, 9, TileType::Asphalt);
            // Four corner suburban house blocks (solid facades)
            carve_rect(&mut chunk, 2, 2, 4, 4, TileType::Wall);
            carve_rect(&mut chunk, 11, 2, 13, 4, TileType::Wall);
            carve_rect(&mut chunk, 2, 11, 4, 13, TileType::Wall);
            carve_rect(&mut chunk, 11, 11, 13, 13, TileType::Wall);
        }
        LayoutKind::EndlessWheatfield => {
            // Wide open misty farmland with dirt tire-track roads & wooden barn alcove.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Grass);
            carve_rect(&mut chunk, 7, 1, 8, 14, TileType::Asphalt);
            if style == 0 {
                // Wooden barn footprint with broad doors
                carve_rect(&mut chunk, 2, 2, 5, 5, TileType::WoodFloor);
                chunk.set_tile(2, 2, TileType::Pillar);
                chunk.set_tile(5, 2, TileType::Pillar);
                chunk.set_tile(2, 5, TileType::Pillar);
                chunk.set_tile(5, 5, TileType::Pillar);
            } else {
                chunk.set_tile(3, 3, TileType::Pillar);
                chunk.set_tile(12, 12, TileType::Pillar);
            }
        }
        LayoutKind::EndlessCity => {
            // Monumental urban avenues flanked by skyscraper block corners.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Asphalt);
            carve_rect(&mut chunk, 2, 2, 4, 4, TileType::Wall);
            carve_rect(&mut chunk, 11, 2, 13, 4, TileType::Wall);
            carve_rect(&mut chunk, 2, 11, 4, 13, TileType::Wall);
            carve_rect(&mut chunk, 11, 11, 13, 13, TileType::Wall);
            // Raised concrete sidewalks
            carve_rect(&mut chunk, 5, 1, 5, 14, TileType::Linoleum);
            carve_rect(&mut chunk, 10, 1, 10, 14, TileType::Linoleum);
        }
        LayoutKind::CrimsonForest => {
            // Open crimson dew-grass meadow dotted with dark tree pillars & moonlit pool center.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Grass);
            if style % 2 == 0 {
                carve_rect(&mut chunk, 6, 6, 9, 9, TileType::ShallowWater);
            }
            for &tx in &[3, 12] {
                for &tz in &[3, 12] {
                    if rng.chance(0.75) {
                        chunk.set_tile(tx, tz, TileType::Pillar);
                    }
                }
            }
        }
        LayoutKind::MemoriesDaycare => {
            // Pastel playrooms with cozy warm wood floors & central soft playmat islands.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::WoodFloor);
            carve_rect(&mut chunk, 5, 5, 10, 10, TileType::RedCarpet);
            for z in 1..15 {
                if z != 7 && z != 8 && z != 3 && z != 12 {
                    chunk.set_tile(4, z, TileType::Wall);
                }
            }
            chunk.set_tile(11, 4, TileType::Pillar);
            chunk.set_tile(11, 11, TileType::Pillar);
        }
        LayoutKind::PoolroomsSanctuary => {
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::ShallowWater);
            for i in 1..15 {
                chunk.set_tile(i, 1, TileType::Floor);
                chunk.set_tile(i, 14, TileType::Floor);
                chunk.set_tile(1, i, TileType::Floor);
                chunk.set_tile(14, i, TileType::Floor);
            }
            for &px in &[4, 11] {
                for &pz in &[4, 11] {
                    chunk.set_tile(px, pz, TileType::Pillar);
                }
            }
            if style == 1 {
                carve_rect(&mut chunk, 6, 6, 9, 9, TileType::Floor);
            }
        }
        LayoutKind::SchoolHalls => {
            // Classic school corridor spine with open classroom wings flanking left/right.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Linoleum);
            for z in 1..15 {
                if z != 3 && z != 4 && z != 11 && z != 12 {
                    chunk.set_tile(5, z, TileType::Wall);
                    chunk.set_tile(10, z, TileType::Wall);
                }
            }
            for x in 1..=4 {
                chunk.set_tile(x, 8, TileType::Wall);
            }
            for x in 11..=14 {
                chunk.set_tile(x, 8, TileType::Wall);
            }
        }
        LayoutKind::FoggyHighway => {
            // Wide multi-lane straight north-south asphalt highway flanked by concrete barrier walls!
            carve_rect(&mut chunk, 4, 1, 11, 14, TileType::Asphalt);
            for z in 1..15 {
                chunk.set_tile(3, z, TileType::Wall);
                chunk.set_tile(12, z, TileType::Wall);
            }
            // Side maintenance shoulders so border openings still connect smoothly
            carve_rect(&mut chunk, 1, 1, 2, 14, TileType::Linoleum);
            carve_rect(&mut chunk, 13, 1, 14, 14, TileType::Linoleum);
            chunk.set_tile(3, 7, TileType::Asphalt);
            chunk.set_tile(3, 8, TileType::Asphalt);
            chunk.set_tile(12, 7, TileType::Asphalt);
            chunk.set_tile(12, 8, TileType::Asphalt);
        }
        LayoutKind::MotionHills => {
            // Surreal miniature pastel village with winding roads & identical toy houses!
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Grass);
            carve_rect(&mut chunk, 6, 1, 9, 14, TileType::Linoleum);
            carve_rect(&mut chunk, 1, 6, 14, 9, TileType::Linoleum);
            carve_rect(&mut chunk, 2, 2, 4, 4, TileType::Pillar);
            carve_rect(&mut chunk, 11, 11, 13, 13, TileType::Pillar);
        }
        LayoutKind::LighthouseIsland => {
            // Dark grass island ringed with ocean water & central lighthouse pillar tower.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::ShallowWater);
            carve_rect(&mut chunk, 3, 3, 12, 12, TileType::Grass);
            carve_rect(&mut chunk, 7, 7, 8, 8, TileType::Pillar);
            carve_rect(&mut chunk, 7, 1, 8, 14, TileType::WoodFloor);
            carve_rect(&mut chunk, 1, 7, 14, 8, TileType::WoodFloor);
        }
        LayoutKind::WindowCourtyard => {
            // Stark white monumental hotel atrium with central wooden circle platform!
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Linoleum);
            carve_rect(&mut chunk, 6, 6, 9, 9, TileType::WoodFloor);
            for &px in &[3, 12] {
                for &pz in &[3, 12] {
                    chunk.set_tile(px, pz, TileType::Pillar);
                }
            }
            for x in 1..15 {
                if x < 6 || x > 9 {
                    chunk.set_tile(x, 1, TileType::Wall);
                    chunk.set_tile(x, 14, TileType::Wall);
                }
            }
        }
        LayoutKind::CygnusLibrary => {
            // Grand Victorian astral library with blue velvet aisle & oak book-pillar colonnades!
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::WoodFloor);
            carve_rect(&mut chunk, 6, 1, 9, 14, TileType::RedCarpet);
            for z in (3..=12).step_by(3) {
                chunk.set_tile(4, z, TileType::Pillar);
                chunk.set_tile(11, z, TileType::Pillar);
            }
        }
        LayoutKind::FunhousePlayrooms => {
            // Cheerful creepy party hall with checkered ceramic tiles & partition wings!
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::CeramicTile);
            for z in (4..=11).step_by(4) {
                chunk.set_tile(3, z, TileType::Wall);
                chunk.set_tile(4, z, TileType::Wall);
                chunk.set_tile(11, z, TileType::Wall);
                chunk.set_tile(12, z, TileType::Wall);
            }
            chunk.set_tile(7, 5, TileType::Pillar);
            chunk.set_tile(8, 10, TileType::Pillar);
        }
        LayoutKind::RunForYourLife => {
            // Iconic dead-straight crimson hospital sprint corridor!
            carve_rect(&mut chunk, 5, 1, 10, 14, TileType::Linoleum);
            for z in 1..15 {
                chunk.set_tile(4, z, TileType::Wall);
                chunk.set_tile(11, z, TileType::Wall);
            }
            // Side service doors linking border openings so infinite grid invariants hold.
            carve_rect(&mut chunk, 1, 2, 14, 3, TileType::Linoleum);
            carve_rect(&mut chunk, 1, 12, 14, 13, TileType::Linoleum);
            chunk.set_tile(4, 7, TileType::Linoleum);
            chunk.set_tile(11, 7, TileType::Linoleum);
        }
        LayoutKind::TheEndLibrary => {
            // Quiet beige modern public library aisles with central terminal clearing.
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::Floor);
            for &sx in &[3, 5, 10, 12] {
                for z in 3..=6 {
                    chunk.set_tile(sx, z, TileType::Wall);
                }
                for z in 9..=12 {
                    chunk.set_tile(sx, z, TileType::Wall);
                }
            }
            carve_rect(&mut chunk, 6, 6, 9, 9, TileType::Linoleum);
        }
        LayoutKind::NeonArcade => {
            // Open retro neon arcade paradise with pillar banks & checkered walkways!
            carve_rect(&mut chunk, 1, 1, 14, 14, TileType::CeramicTile);
            for &px in &[4, 11] {
                chunk.set_tile(px, 5, TileType::Pillar);
                chunk.set_tile(px, 10, TileType::Pillar);
            }
            carve_rect(&mut chunk, 6, 1, 9, 14, TileType::RedCarpet);
        }
    }

    // 2. Enforce exact deterministic border doorways and carve inward connectors so every edge links seamlessly.
    let north = edge_openings(seed, coord.cx, coord.cz, 0);
    let south = edge_openings(seed, coord.cx, coord.cz + 1, 0);
    let west = edge_openings(seed, coord.cx, coord.cz, 1);
    let east = edge_openings(seed, coord.cx + 1, coord.cz, 1);

    let ring_floor = match biome {
        BiomeId::Poolrooms => TileType::Floor,
        BiomeId::Level7Thalassophobia | BiomeId::Level97Lighthouse => TileType::WoodFloor,
        _ => base_floor,
    };

    for &x in &north {
        for dx in 0..=1 {
            let xx = (x + dx).clamp(1, CHUNK_SIZE - 2);
            chunk.set_tile(xx, 0, ring_floor);
            chunk.set_tile(xx, 1, ring_floor);
            chunk.set_tile(xx, 2, ring_floor);
            chunk.set_tile(xx, 3, ring_floor);
        }
    }
    for &x in &south {
        for dx in 0..=1 {
            let xx = (x + dx).clamp(1, CHUNK_SIZE - 2);
            chunk.set_tile(xx, CHUNK_SIZE - 1, ring_floor);
            chunk.set_tile(xx, CHUNK_SIZE - 2, ring_floor);
            chunk.set_tile(xx, CHUNK_SIZE - 3, ring_floor);
            chunk.set_tile(xx, CHUNK_SIZE - 4, ring_floor);
        }
    }
    for &z in &west {
        for dz in 0..=1 {
            let zz = (z + dz).clamp(1, CHUNK_SIZE - 2);
            chunk.set_tile(0, zz, ring_floor);
            chunk.set_tile(1, zz, ring_floor);
            chunk.set_tile(2, zz, ring_floor);
            chunk.set_tile(3, zz, ring_floor);
        }
    }
    for &z in &east {
        for dz in 0..=1 {
            let zz = (z + dz).clamp(1, CHUNK_SIZE - 2);
            chunk.set_tile(CHUNK_SIZE - 1, zz, ring_floor);
            chunk.set_tile(CHUNK_SIZE - 2, zz, ring_floor);
            chunk.set_tile(CHUNK_SIZE - 3, zz, ring_floor);
            chunk.set_tile(CHUNK_SIZE - 4, zz, ring_floor);
        }
    }

    for i in 1..(CHUNK_SIZE - 1) {
        if chunk.tile(i, 2).is_solid() {
            chunk.set_tile(i, 2, ring_floor);
        }
        if chunk.tile(i, CHUNK_SIZE - 3).is_solid() {
            chunk.set_tile(i, CHUNK_SIZE - 3, ring_floor);
        }
        if chunk.tile(2, i).is_solid() {
            chunk.set_tile(2, i, ring_floor);
        }
        if chunk.tile(CHUNK_SIZE - 3, i).is_solid() {
            chunk.set_tile(CHUNK_SIZE - 3, i, ring_floor);
        }
    }

    // Keep exact hero spawn area clear at chunk (0,0) around cell (8,8).
    if coord.cx == 0 && coord.cz == 0 {
        carve_rect(&mut chunk, 6, 6, 10, 10, ring_floor);
    }

    // 3. Ceiling / street / strobe lighting profiles driven by LevelSpec.
    let step = match spec.layout {
        LayoutKind::LobbyPartitions | LayoutKind::SchoolHalls | LayoutKind::FunhousePlayrooms => 3,
        LayoutKind::PoolroomsSanctuary | LayoutKind::EndlessWheatfield | LayoutKind::EndlessCity => 5,
        _ => 4,
    };
    for lz in (2..CHUNK_SIZE - 1).step_by(step) {
        for lx in (2..CHUNK_SIZE - 1).step_by(step) {
            if chunk.tile(lx, lz).is_solid() {
                continue;
            }
            let (wx, wz) = chunk.cell_center(lx, lz);
            let roll = rng.next_f32();
            let (mode, intensity, color) = match spec.rule {
                LevelRule::DarknessSuppression => {
                    if roll < 0.85 {
                        (LightMode::Dead, 0.0, spec.light_color)
                    } else {
                        (LightMode::Flicker, 0.22, spec.light_color)
                    }
                }
                LevelRule::RelentlessChase => (LightMode::Strobe, spec.light_intensity, spec.light_color),
                LevelRule::StrobeLighthouse => (LightMode::Strobe, spec.light_intensity, spec.light_color),
                LevelRule::SanitySanctuary | LevelRule::ArcadeFinale | LevelRule::LibraryEtiquette => {
                    let col = if biome == BiomeId::Level3999Arcade && (lx + lz) % 2 == 0 {
                        [1.0, 0.26, 0.65]
                    } else {
                        spec.light_color
                    };
                    (LightMode::Steady, spec.light_intensity, col)
                }
                LevelRule::FlickerBlackout | LevelRule::HeatExhaustion => {
                    if roll < 0.20 {
                        (LightMode::Dead, 0.0, spec.light_color)
                    } else if roll < 0.52 {
                        (LightMode::Flicker, spec.light_intensity, spec.light_color)
                    } else {
                        (LightMode::Hum, spec.light_intensity * 0.9, spec.light_color)
                    }
                }
                _ => {
                    let is_hero = coord.cx == 0 && coord.cz == 0 && (lx == 8 || lx == 5 || lx == 11);
                    if is_hero {
                        (LightMode::Hum, spec.light_intensity * 1.08, spec.light_color)
                    } else if roll < 0.09 {
                        (LightMode::Dead, 0.0, spec.light_color)
                    } else if roll < 0.26 {
                        (LightMode::Flicker, spec.light_intensity * 0.92, spec.light_color)
                    } else {
                        (LightMode::Hum, spec.light_intensity, spec.light_color)
                    }
                }
            };
            chunk.lights.push(LightSpec {
                x: wx,
                y: ceil - 0.06,
                z: wz,
                color,
                intensity,
                seed: rng.range_f32(0.0, 100.0),
                mode,
            });
            if matches!(biome, BiomeId::Poolrooms | BiomeId::Level906Archive | BiomeId::Level18Memories) {
                chunk.props.push(PropSpec {
                    kind: PropKind::SkylightBeam,
                    x: wx,
                    z: wz,
                    yaw: 0.0,
                });
            }
        }
    }

    // 4. Rich thematic environmental storytelling props across all 25 levels!
    let prop_budget = match spec.layout {
        LayoutKind::PoolroomsSanctuary | LayoutKind::EndlessWheatfield => 8,
        LayoutKind::TightPipeTunnels | LayoutKind::ElectricalSubstation | LayoutKind::RunForYourLife => 18,
        _ => 13,
    };
    for _ in 0..prop_budget {
        let lx = 2 + rng.range_u32((CHUNK_SIZE - 4) as u32) as i32;
        let lz = 2 + rng.range_u32((CHUNK_SIZE - 4) as u32) as i32;
        if chunk.tile(lx, lz).is_solid() {
            continue;
        }
        if coord.cx == 0 && coord.cz == 0 && (lx - 8).abs() <= 2 && (lz - 8).abs() <= 2 {
            continue;
        }
        let near_wall = chunk.tile(lx + 1, lz) == TileType::Wall
            || chunk.tile(lx - 1, lz) == TileType::Wall
            || chunk.tile(lx, lz + 1) == TileType::Wall
            || chunk.tile(lx, lz - 1) == TileType::Wall;
        let (wx, wz) = chunk.cell_center(lx, lz);
        let yaw = (rng.range_u32(4) as f32) * std::f32::consts::FRAC_PI_2;
        let r = rng.next_f32();
        let kind = match spec.layout {
            LayoutKind::LobbyPartitions => {
                if near_wall && r < 0.30 {
                    PropKind::OfficeDesk
                } else if near_wall && r < 0.52 {
                    PropKind::WallVent
                } else if r < 0.68 {
                    PropKind::WetFloorSign
                } else if r < 0.86 {
                    PropKind::FloorPuddle
                } else {
                    PropKind::SupplyCrate
                }
            }
            LayoutKind::ConcreteWarehouse => {
                if r < 0.30 { PropKind::SupplyCrate }
                else if r < 0.50 { PropKind::Barrel }
                else if r < 0.68 { PropKind::MetalCabinet }
                else if r < 0.84 { PropKind::FloorPuddle }
                else { PropKind::HazardSign }
            }
            LayoutKind::TightPipeTunnels => {
                if r < 0.38 { PropKind::OverheadPipeX }
                else if r < 0.76 { PropKind::OverheadPipeZ }
                else { PropKind::Barrel }
            }
            LayoutKind::ElectricalSubstation => {
                if r < 0.32 { PropKind::MetalCabinet }
                else if r < 0.58 { PropKind::Barrel }
                else if r < 0.78 { PropKind::HazardSign }
                else { PropKind::AngelStatue }
            }
            LayoutKind::OfficeCubicles => {
                if r < 0.42 { PropKind::OfficeDesk }
                else if r < 0.64 { PropKind::VendingMachine }
                else if r < 0.82 { PropKind::WetFloorSign }
                else { PropKind::CrtTerminal }
            }
            LayoutKind::HotelCorridors => {
                if r < 0.32 { PropKind::Chandelier }
                else if r < 0.60 { PropKind::Bookshelf }
                else if r < 0.80 { PropKind::MetalCabinet }
                else { PropKind::WetFloorSign }
            }
            LayoutKind::PitchBlackMaze => {
                if r < 0.45 { PropKind::Barrel } else { PropKind::WallVent }
            }
            LayoutKind::FloodedOceanHouse => {
                if r < 0.50 { PropKind::PoolLadder } else { PropKind::Barrel }
            }
            LayoutKind::CavernSystem => {
                if r < 0.55 { PropKind::Barrel } else { PropKind::FloorPuddle }
            }
            LayoutKind::SuburbanNight => {
                if r < 0.42 { PropKind::StreetLamp }
                else if r < 0.72 { PropKind::PineTree }
                else { PropKind::ParkedCar }
            }
            LayoutKind::EndlessWheatfield => {
                if r < 0.55 { PropKind::HayBale } else { PropKind::PineTree }
            }
            LayoutKind::EndlessCity => {
                if r < 0.36 { PropKind::StreetLamp }
                else if r < 0.66 { PropKind::ParkedCar }
                else { PropKind::VendingMachine }
            }
            LayoutKind::CrimsonForest => PropKind::CrimsonTree,
            LayoutKind::MemoriesDaycare => {
                if r < 0.45 { PropKind::PartyTable }
                else if r < 0.75 { PropKind::PartyBalloon }
                else { PropKind::Bookshelf }
            }
            LayoutKind::PoolroomsSanctuary => {
                if r < 0.55 { PropKind::PoolLadder } else { PropKind::WetFloorSign }
            }
            LayoutKind::SchoolHalls => {
                if r < 0.42 { PropKind::SchoolLocker }
                else if r < 0.72 { PropKind::OfficeDesk }
                else { PropKind::WetFloorSign }
            }
            LayoutKind::FoggyHighway => {
                if r < 0.52 { PropKind::ParkedCar } else { PropKind::StreetLamp }
            }
            LayoutKind::MotionHills => {
                if r < 0.40 { PropKind::CrtTerminal }
                else if r < 0.72 { PropKind::PineTree }
                else { PropKind::StreetLamp }
            }
            LayoutKind::LighthouseIsland => {
                if r < 0.65 { PropKind::Gravestone } else { PropKind::PineTree }
            }
            LayoutKind::WindowCourtyard => {
                if r < 0.42 { PropKind::WetFloorSign }
                else if r < 0.72 { PropKind::OfficeDesk }
                else { PropKind::Chandelier }
            }
            LayoutKind::CygnusLibrary => {
                if r < 0.56 { PropKind::Bookshelf }
                else if r < 0.78 { PropKind::Chandelier }
                else { PropKind::AngelStatue }
            }
            LayoutKind::FunhousePlayrooms => {
                if r < 0.55 { PropKind::PartyBalloon } else { PropKind::PartyTable }
            }
            LayoutKind::RunForYourLife => {
                if r < 0.70 { PropKind::HospitalGurney } else { PropKind::HazardSign }
            }
            LayoutKind::TheEndLibrary => {
                if r < 0.58 { PropKind::Bookshelf } else { PropKind::CrtTerminal }
            }
            LayoutKind::NeonArcade => {
                if r < 0.68 { PropKind::ArcadeCabinet }
                else if r < 0.88 { PropKind::VendingMachine }
                else { PropKind::PartyBalloon }
            }
        };
        chunk.props.push(PropSpec { kind, x: wx, z: wz, yaw });
    }

    // 5. Loot & Lore spawns (extra batteries in Level 6/8, extra Almond Water in Level 4/Level !).
    let pickup_count = if coord.cx == 0 && coord.cz == 0 {
        3
    } else if matches!(biome, BiomeId::LevelRun | BiomeId::Level3Electrical | BiomeId::Level4Office) {
        3 + rng.range_u32(2) as usize
    } else {
        1 + rng.range_u32(3) as usize
    };
    for i in 0..pickup_count {
        for _ in 0..10 {
            let lx = if coord.cx == 0 && coord.cz == 0 && i == 0 {
                7
            } else if coord.cx == 0 && coord.cz == 0 && i == 1 {
                9
            } else {
                2 + rng.range_u32((CHUNK_SIZE - 4) as u32) as i32
            };
            let lz = if coord.cx == 0 && coord.cz == 0 && i == 0 {
                6
            } else if coord.cx == 0 && coord.cz == 0 && i == 1 {
                6
            } else {
                2 + rng.range_u32((CHUNK_SIZE - 4) as u32) as i32
            };
            if !chunk.tile(lx, lz).is_solid() {
                let (wx, wz) = chunk.cell_center(lx, lz);
                let kind = if coord.cx == 0 && coord.cz == 0 && i == 0 {
                    SpawnItemKind::AlmondWater
                } else if coord.cx == 0 && coord.cz == 0 && i == 1 {
                    SpawnItemKind::Battery
                } else if coord.cx == 0 && coord.cz == 0 && i == 2 {
                    SpawnItemKind::LoreNote
                } else {
                    let r = rng.next_f32();
                    if r < 0.34 {
                        SpawnItemKind::AlmondWater
                    } else if r < 0.68 {
                        SpawnItemKind::Battery
                    } else if r < 0.88 {
                        SpawnItemKind::Glowstick
                    } else {
                        SpawnItemKind::LoreNote
                    }
                };
                let id = hash_coords(seed, coord.cx, coord.cz, 5000 + i as u64);
                let note_id = (hash_coords(seed, coord.cx, coord.cz, 9000 + i as u64) % 8) as u16;
                chunk.pickups.push(PickupSpawn { id, kind, x: wx, z: wz, note_id });
                break;
            }
        }
    }

    // 6. Sector Objectives (every 3x3 chunk sector has 3 Fuse Boxes + 1 Exit Elevator Gate).
    let sector = sector_key_for_chunk(coord);
    let local_cx = coord.cx.rem_euclid(3);
    let local_cz = coord.cz.rem_euclid(3);
    let slot = local_cz * 3 + local_cx;
    // Place Exit Gate in center chunk (1,1) of each sector; Fuses in slots (0,0), (2,0), (1,2).
    if slot == 4 {
        let (wx, wz) = chunk.cell_center(8, 3);
        // Ensure space around exit gate is open floor.
        carve_rect(&mut chunk, 7, 2, 9, 5, ring_floor);
        chunk.exit_gate = Some(ExitGateSpawn {
            id: hash_coords(seed, sector.0, sector.1, 77777),
            sector_key: sector,
            x: wx,
            z: wz,
            yaw: 0.0,
        });
    } else if slot == 0 || slot == 2 || slot == 7 {
        let (wx, wz) = chunk.cell_center(5, 5);
        carve_rect(&mut chunk, 4, 4, 6, 6, ring_floor);
        chunk.fuses.push(FuseSpawn {
            id: hash_coords(seed, coord.cx, coord.cz, 88888 + slot as u64),
            sector_key: sector,
            x: wx,
            z: wz,
            yaw: (slot as f32) * std::f32::consts::FRAC_PI_2,
        });
    }

    chunk
}

/// LRU infinite chunk cache used identically by client renderer, server, and local simulation.
pub struct WorldCache {
    seed: u64,
    biome_lock: Option<BiomeId>,
    capacity: usize,
    map: HashMap<ChunkCoord, ChunkData>,
    order: VecDeque<ChunkCoord>,
}

impl WorldCache {
    pub fn new(seed: u64, biome_lock: Option<BiomeId>, capacity: usize) -> Self {
        Self {
            seed,
            biome_lock,
            capacity: capacity.max(16),
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn biome_lock(&self) -> Option<BiomeId> {
        self.biome_lock
    }

    pub fn reset(&mut self, seed: u64, biome_lock: Option<BiomeId>) {
        if self.seed != seed || self.biome_lock != biome_lock {
            self.seed = seed;
            self.biome_lock = biome_lock;
            self.map.clear();
            self.order.clear();
        }
    }

    pub fn get_or_generate(&mut self, coord: ChunkCoord) -> &ChunkData {
        if !self.map.contains_key(&coord) {
            let chunk = generate_chunk(self.seed, coord, self.biome_lock);
            self.map.insert(coord, chunk);
            self.order.push_back(coord);
            while self.order.len() > self.capacity {
                if let Some(old) = self.order.pop_front() {
                    self.map.remove(&old);
                }
            }
        }
        self.map.get(&coord).expect("chunk just inserted")
    }

    pub fn tile_at_world(&mut self, x: f32, z: f32) -> TileType {
        let gx = (x / CELL_SIZE).floor() as i32;
        let gz = (z / CELL_SIZE).floor() as i32;
        let coord = ChunkCoord {
            cx: gx.div_euclid(CHUNK_SIZE),
            cz: gz.div_euclid(CHUNK_SIZE),
        };
        let lx = gx.rem_euclid(CHUNK_SIZE);
        let lz = gz.rem_euclid(CHUNK_SIZE);
        self.get_or_generate(coord).tile(lx, lz)
    }

    pub fn biome_at_world(&mut self, x: f32, z: f32) -> BiomeId {
        let coord = ChunkCoord::from_world(x, z);
        self.get_or_generate(coord).biome
    }

    pub fn ceiling_at_world(&mut self, x: f32, z: f32) -> f32 {
        let coord = ChunkCoord::from_world(x, z);
        self.get_or_generate(coord).ceiling_height
    }

    pub fn is_solid_world(&mut self, x: f32, z: f32) -> bool {
        self.tile_at_world(x, z).is_solid()
    }

    /// Sliding circle-vs-tile collision across infinite chunk borders.
    pub fn resolve_move(&mut self, x: f32, z: f32, dx: f32, dz: f32, radius: f32) -> (f32, f32) {
        let mut nx = x + dx;
        let mut nz = z;
        if self.collides_circle(nx, nz, radius) {
            nx = x;
        }
        nz = z + dz;
        if self.collides_circle(nx, nz, radius) {
            nz = z;
        }
        // Push gently out if overlapping (e.g. spawn/teleports).
        let (fx, fz) = self.depush(nx, nz, radius);
        (fx, fz)
    }

    pub fn collides_circle(&mut self, x: f32, z: f32, r: f32) -> bool {
        let min_gx = ((x - r) / CELL_SIZE).floor() as i32;
        let max_gx = ((x + r) / CELL_SIZE).floor() as i32;
        let min_gz = ((z - r) / CELL_SIZE).floor() as i32;
        let max_gz = ((z + r) / CELL_SIZE).floor() as i32;
        for gz in min_gz..=max_gz {
            for gx in min_gx..=max_gx {
                let wx = (gx as f32 + 0.5) * CELL_SIZE;
                let wz = (gz as f32 + 0.5) * CELL_SIZE;
                if self.is_solid_world(wx, wz) {
                    let x0 = gx as f32 * CELL_SIZE;
                    let z0 = gz as f32 * CELL_SIZE;
                    let cx = x.clamp(x0, x0 + CELL_SIZE);
                    let cz = z.clamp(z0, z0 + CELL_SIZE);
                    let dist_sq = (x - cx) * (x - cx) + (z - cz) * (z - cz);
                    if dist_sq < r * r {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn depush(&mut self, mut x: f32, mut z: f32, r: f32) -> (f32, f32) {
        let min_gx = ((x - r) / CELL_SIZE).floor() as i32;
        let max_gx = ((x + r) / CELL_SIZE).floor() as i32;
        let min_gz = ((z - r) / CELL_SIZE).floor() as i32;
        let max_gz = ((z + r) / CELL_SIZE).floor() as i32;
        for gz in min_gz..=max_gz {
            for gx in min_gx..=max_gx {
                let x0 = gx as f32 * CELL_SIZE;
                let z0 = gz as f32 * CELL_SIZE;
                if self.is_solid_world(x0 + CELL_SIZE * 0.5, z0 + CELL_SIZE * 0.5) {
                    let cx = x.clamp(x0, x0 + CELL_SIZE);
                    let cz = z.clamp(z0, z0 + CELL_SIZE);
                    let vx = x - cx;
                    let vz = z - cz;
                    let d2 = vx * vx + vz * vz;
                    if d2 > 1e-6 && d2 < r * r {
                        let d = d2.sqrt();
                        let push = r - d;
                        x += (vx / d) * push;
                        z += (vz / d) * push;
                    }
                }
            }
        }
        (x, z)
    }

    /// Simple DDA line-of-sight query across infinite grid.
    pub fn line_of_sight(&mut self, a: Vec3, b: Vec3) -> bool {
        let dx = b.x - a.x;
        let dz = b.z - a.z;
        let dist = (dx * dx + dz * dz).sqrt();
        if dist < 0.2 {
            return true;
        }
        let steps = (dist / 0.55).ceil() as i32;
        for i in 1..steps {
            let t = i as f32 / steps as f32;
            if self.is_solid_world(a.x + dx * t, a.z + dz * t) {
                return false;
            }
        }
        true
    }

    /// Safe deterministic spawn point for player slot inside chunk (0,0).
    pub fn spawn_point(&mut self, slot: usize) -> (f32, f32) {
        let center_x = 8.5 * CELL_SIZE;
        let center_z = 8.5 * CELL_SIZE;
        let offsets = [
            (0.0, 0.0),
            (-1.8, 0.0),
            (1.8, 0.0),
            (0.0, 1.8),
            (-1.8, 1.8),
            (1.8, 1.8),
            (-1.8, -1.8),
            (1.8, -1.8),
        ];
        let (ox, oz) = offsets[slot % offsets.len()];
        self.depush(center_x + ox, center_z + oz, PLAYER_RADIUS)
    }
}
