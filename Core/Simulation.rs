//! Authoritative match simulation shared by backrooms-server and Solo/local mode.

use crate::math::{forward_from_yaw_pitch, wrap_angle, Rng64, Vec3};
use crate::proto::{
    Difficulty, EntityAiState, EntityKind, EntityState, ExitGateState, FlareState, FuseState,
    GameMode, HazmatColor, ItemKind, PingMarker, PlayerInput, PlayerState, QuickPingKind,
    RunStats, WorldEvent, WorldSnapshot,
};
use crate::world::{
    BiomeId, ChunkCoord, SpawnItemKind, TileType, WorldCache, CELL_SIZE, PLAYER_RADIUS,
};
use std::collections::{HashMap, HashSet};

const WALK_SPEED: f32 = 3.85;
const SPRINT_SPEED: f32 = 6.65;
const CROUCH_SPEED: f32 = 2.05;
const EYE_STAND: f32 = 1.66;
const EYE_CROUCH: f32 = 1.02;
const FUSES_REQUIRED: u8 = 3;

const GRAVITY: f32 = 21.5;
const JUMP_VEL: f32 = 7.45;
const JUMP_VEL_LOW_STAMINA: f32 = 5.6;
const JUMP_STAMINA_COST: f32 = 10.0;
const LOW_STAMINA_JUMP_THRESHOLD: f32 = 8.0;
const COYOTE_TIME_SEC: f32 = 0.11;
const JUMP_BUFFER_SEC: f32 = 0.12;
const CEILING_HEAD_CLEARANCE: f32 = 0.30;
const MAX_LAND_DIP: f32 = 0.18;
const LAND_DIP_IMPACT_SCALE: f32 = 9.0;
const LAND_DIP_RECOVERY_RATE: f32 = 11.0;

// Second-order crouch spring: crisp critically-damped dip down (~0.16s), buoyant stand-up (~0.22s).
const CROUCH_DOWN_OMEGA: f32 = 28.0;
const CROUCH_DOWN_ZETA: f32 = 1.0;
const CROUCH_UP_OMEGA: f32 = 20.0;
const CROUCH_UP_ZETA: f32 = 0.78;
const MAX_SPRING_STEP_DT: f32 = 0.004;

/// Read-only per-player vertical locomotion and posture transition state polled after `step()`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlayerLocomotion {
    pub foot_y: f32,
    pub vy: f32,
    pub grounded: bool,
    pub crouch_blend: f32,
    pub land_dip: f32,
    pub just_jumped: bool,
    pub just_landed_impact: f32,
    pub posture_changed_to_crouch: Option<bool>,
}

struct SimPlayer {
    state: PlayerState,
    pending_input: PlayerInput,
    attack_cd: f32,
    revive_target: Option<u32>,
    noise_level: f32,
    foot_y: f32,
    vy: f32,
    grounded: bool,
    coyote_timer: f32,
    jump_buffer: f32,
    jump_requested: bool,
    crouch_blend: f32,
    crouch_vel: f32,
    land_dip: f32,
    prev_crouching: bool,
    last_land_impact: f32,
    last_jumped: bool,
    last_posture_changed_to_crouch: Option<bool>,
}

struct SimEntity {
    state: EntityState,
    speed: f32,
    patrol_target: (f32, f32),
    state_timer: f32,
    shriek_cd: f32,
    attack_cd: f32,
    last_heard: Option<(f32, f32)>,
}

pub struct MatchSimulation {
    pub world: WorldCache,
    pub mode: GameMode,
    pub difficulty: Difficulty,
    pub tick: u64,
    pub time_sec: f32,
    pub escapes: u32,
    pub fuses_total: u32,
    pub notes_total: u32,
    pub revives_total: u32,
    pub max_distance_m: f32,
    pub ended: Option<RunStats>,
    players: HashMap<u32, SimPlayer>,
    player_order: Vec<u32>,
    entities: Vec<SimEntity>,
    collected_pickups: HashSet<u64>,
    activated_fuses: HashSet<u64>,
    opened_gates: HashSet<(i32, i32)>,
    flares: Vec<FlareState>,
    pings: Vec<PingMarker>,
    pending_events: Vec<WorldEvent>,
    next_entity_id: u32,
    next_flare_id: u32,
    next_ping_id: u32,
    rng: Rng64,
    spawn_timer: f32,
}

impl MatchSimulation {
    pub fn new(seed: u64, biome_lock: Option<BiomeId>, mode: GameMode, difficulty: Difficulty) -> Self {
        Self {
            world: WorldCache::new(seed, biome_lock, 96),
            mode,
            difficulty,
            tick: 0,
            time_sec: 0.0,
            escapes: 0,
            fuses_total: 0,
            notes_total: 0,
            revives_total: 0,
            max_distance_m: 0.0,
            ended: None,
            players: HashMap::new(),
            player_order: Vec::new(),
            entities: Vec::new(),
            collected_pickups: HashSet::new(),
            activated_fuses: HashSet::new(),
            opened_gates: HashSet::new(),
            flares: Vec::new(),
            pings: Vec::new(),
            pending_events: Vec::new(),
            next_entity_id: 1,
            next_flare_id: 1,
            next_ping_id: 1,
            rng: Rng64::new(seed ^ 0x51A7_E999),
            spawn_timer: 4.5,
        }
    }

    pub fn add_player(&mut self, id: u32, name: String, color: HazmatColor) {
        let slot = self.player_order.len();
        let (sx, sz) = self.world.spawn_point(slot);
        let biome = self.world.biome_at_world(sx, sz);
        let p = PlayerState {
            id,
            name,
            color,
            x: sx,
            y: EYE_STAND,
            z: sz,
            yaw: 0.0,
            pitch: 0.0,
            vx: 0.0,
            vz: 0.0,
            sprinting: false,
            crouching: false,
            flashlight_on: true,
            battery: 100.0,
            stamina: 100.0,
            sanity: 100.0,
            health: 100.0,
            downed: false,
            revive_progress: 0.0,
            glowsticks: 4,
            almond_waters: 1,
            notes_found: 0,
            distance_m: 0.0,
            ping_ms: 0,
            walk_phase: 0.0,
            biome,
        };
        self.players.insert(
            id,
            SimPlayer {
                state: p,
                pending_input: PlayerInput::default(),
                attack_cd: 0.0,
                revive_target: None,
                noise_level: 0.0,
                foot_y: 0.0,
                vy: 0.0,
                grounded: true,
                coyote_timer: COYOTE_TIME_SEC,
                jump_buffer: 0.0,
                jump_requested: false,
                crouch_blend: 0.0,
                crouch_vel: 0.0,
                land_dip: 0.0,
                prev_crouching: false,
                last_land_impact: 0.0,
                last_jumped: false,
                last_posture_changed_to_crouch: None,
            },
        );
        if !self.player_order.contains(&id) {
            self.player_order.push(id);
        }
    }

    pub fn remove_player(&mut self, id: u32) {
        self.players.remove(&id);
        self.player_order.retain(|&pid| pid != id);
    }

    pub fn set_player_ping(&mut self, id: u32, ping_ms: u32) {
        if let Some(p) = self.players.get_mut(&id) {
            p.state.ping_ms = ping_ms;
        }
    }

    /// Request a jump for `id` on the next simulation tick (buffered if airborne).
    pub fn trigger_jump(&mut self, id: u32) {
        if let Some(p) = self.players.get_mut(&id) {
            if !p.state.downed {
                p.jump_requested = true;
            }
        }
    }

    /// Query read-only vertical locomotion and posture transition state for `id`.
    pub fn player_locomotion(&self, id: u32) -> PlayerLocomotion {
        self.players
            .get(&id)
            .map(|p| PlayerLocomotion {
                foot_y: p.foot_y,
                vy: p.vy,
                grounded: p.grounded,
                crouch_blend: p.crouch_blend,
                land_dip: p.land_dip,
                just_jumped: p.last_jumped,
                just_landed_impact: p.last_land_impact,
                posture_changed_to_crouch: p.last_posture_changed_to_crouch,
            })
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub(crate) fn set_airborne_coyote_for_test(
        &mut self,
        id: u32,
        foot_y: f32,
        vy: f32,
        coyote_timer: f32,
    ) {
        if let Some(p) = self.players.get_mut(&id) {
            p.foot_y = foot_y;
            p.vy = vy;
            p.grounded = false;
            p.coyote_timer = coyote_timer;
        }
    }

    #[cfg(test)]
    pub(crate) fn set_stamina_for_test(&mut self, id: u32, stamina: f32) {
        if let Some(p) = self.players.get_mut(&id) {
            p.state.stamina = stamina;
        }
    }

    pub fn apply_input(&mut self, id: u32, input: PlayerInput) {
        if let Some(p) = self.players.get_mut(&id) {
            // Merge one-shot edge triggers so no button tap is lost between 20Hz ticks.
            let prev = &mut p.pending_input;
            prev.seq = input.seq;
            prev.move_x = input.move_x.clamp(-1.0, 1.0);
            prev.move_z = input.move_z.clamp(-1.0, 1.0);
            prev.yaw = input.yaw;
            prev.pitch = input.pitch.clamp(-1.38, 1.38);
            prev.sprint = input.sprint;
            prev.crouch = input.crouch;
            prev.interact_held = input.interact_held;
            prev.toggle_flashlight |= input.toggle_flashlight;
            prev.drop_flare |= input.drop_flare;
            prev.use_almond |= input.use_almond;
            if input.quick_ping.is_some() {
                prev.quick_ping = input.quick_ping;
            }
        }
    }

    pub fn player_state(&self, id: u32) -> Option<&PlayerState> {
        self.players.get(&id).map(|p| &p.state)
    }

    /// Spawn a dramatic preview entity cleanly for screenshots or tests.
    pub fn spawn_entity_at(&mut self, kind: EntityKind, x: f32, z: f32, state: EntityAiState) -> u32 {
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        self.entities.push(SimEntity {
            state: EntityState {
                id,
                kind,
                x,
                y: 0.0,
                z,
                yaw: 0.0,
                state,
                twitch: 0.0,
                target_player: None,
            },
            speed: match kind {
                EntityKind::Bacteria => 3.55 * self.difficulty.entity_speed_mult(),
                EntityKind::Smiler => 4.25 * self.difficulty.entity_speed_mult(),
                EntityKind::Hound => 4.85 * self.difficulty.entity_speed_mult(),
                EntityKind::Partygoer => 3.35 * self.difficulty.entity_speed_mult(),
                EntityKind::SkinStealer => 3.90 * self.difficulty.entity_speed_mult(),
                EntityKind::PlushDino => 2.60,
            },
            patrol_target: (x + 12.0, z),
            state_timer: 6.0,
            shriek_cd: 0.0,
            attack_cd: 0.0,
            last_heard: None,
        });
        id
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.001, 0.1);
        if self.ended.is_some() {
            return;
        }
        self.tick += 1;
        self.time_sec += dt;

        // 1. Update all players.
        let origin_x = 8.5 * CELL_SIZE;
        let origin_z = 8.5 * CELL_SIZE;
        let pids = self.player_order.clone();
        let mut active_player_positions: Vec<(u32, Vec3, f32, bool, f32, f32)> = Vec::new();
        let mut player_count = 0usize;
        let mut downed_count = 0usize;

        for pid in pids {
            let input = match self.players.get_mut(&pid) {
                Some(p) => {
                    let inp = p.pending_input.clone();
                    p.pending_input.toggle_flashlight = false;
                    p.pending_input.drop_flare = false;
                    p.pending_input.use_almond = false;
                    p.pending_input.quick_ping = None;
                    inp
                }
                None => continue,
            };

            let (px, pz, biome, yaw, pitch, flashlight_on, battery, noise_level) = {
                let p = self.players.get_mut(&pid).expect("exists");
                player_count += 1;
                p.attack_cd = (p.attack_cd - dt).max(0.0);
                p.state.yaw = input.yaw;
                p.state.pitch = input.pitch.clamp(-1.38, 1.38);
                p.last_jumped = false;
                p.last_land_impact = 0.0;
                p.last_posture_changed_to_crouch = None;

                if p.state.downed {
                    downed_count += 1;
                    p.state.vx = 0.0;
                    p.state.vz = 0.0;
                    p.state.sprinting = false;
                    p.state.crouching = false;
                    p.prev_crouching = false;
                    p.jump_requested = false;
                    p.jump_buffer = 0.0;
                    p.coyote_timer = 0.0;
                    p.foot_y = 0.0;
                    p.vy = 0.0;
                    p.grounded = true;
                    p.land_dip = 0.0;
                    p.crouch_vel = 0.0;
                    p.state.y += (0.58 - p.state.y) * (dt * 6.0);
                    p.noise_level = 0.1;
                    (
                        p.state.x,
                        p.state.z,
                        p.state.biome,
                        p.state.yaw,
                        p.state.pitch,
                        false,
                        p.state.battery,
                        0.1,
                    )
                } else {
                    // Toggle flashlight
                    if input.toggle_flashlight && p.state.battery > 1.0 {
                        p.state.flashlight_on = !p.state.flashlight_on;
                        self.pending_events.push(WorldEvent::FlashlightClicked {
                            player_id: pid,
                            on: p.state.flashlight_on,
                            x: p.state.x,
                            z: p.state.z,
                        });
                    }
                    if p.state.battery <= 0.0 {
                        p.state.flashlight_on = false;
                    }

                    // Drink Almond Water
                    if input.use_almond && p.state.almond_waters > 0 {
                        p.state.almond_waters -= 1;
                        p.state.sanity = (p.state.sanity + 45.0).min(100.0);
                        p.state.stamina = (p.state.stamina + 60.0).min(100.0);
                        p.state.health = (p.state.health + 35.0).min(100.0);
                        self.pending_events.push(WorldEvent::AlmondUsed { player_id: pid });
                    }

                    // Movement vector in camera horizontal basis (yaw=0 -> -Z).
                    let forward_x = p.state.yaw.sin();
                    let forward_z = -p.state.yaw.cos();
                    let right_x = p.state.yaw.cos();
                    let right_z = p.state.yaw.sin();

                    let mut mx = right_x * input.move_x + forward_x * input.move_z;
                    let mut mz = right_z * input.move_x + forward_z * input.move_z;
                    let mag = (mx * mx + mz * mz).sqrt();
                    if mag > 1.0 {
                        mx /= mag;
                        mz /= mag;
                    }

                    let mut wants_crouch = input.crouch;

                    // Pre-landing jump buffer + coyote-time grace check.
                    let just_buffered = p.jump_requested;
                    if just_buffered {
                        p.jump_buffer = JUMP_BUFFER_SEC;
                        p.jump_requested = false;
                    }
                    if p.grounded {
                        p.coyote_timer = COYOTE_TIME_SEC;
                    }
                    let mut jumped_now = false;
                    if p.jump_buffer > 0.0 && p.coyote_timer > 0.0 {
                        // Jumping while crouched smoothly auto-stands first.
                        if p.state.crouching || wants_crouch {
                            wants_crouch = false;
                            p.pending_input.crouch = false;
                        }
                        if p.state.stamina <= LOW_STAMINA_JUMP_THRESHOLD {
                            p.vy = JUMP_VEL_LOW_STAMINA;
                        } else {
                            p.vy = JUMP_VEL;
                            p.state.stamina = (p.state.stamina - JUMP_STAMINA_COST).max(0.0);
                        }
                        p.grounded = false;
                        p.coyote_timer = 0.0;
                        p.jump_buffer = 0.0;
                        p.last_jumped = true;
                        jumped_now = true;
                    }

                    let wants_sprint = input.sprint && !wants_crouch && mag > 0.25 && p.state.stamina > 8.0;
                    p.state.sprinting = wants_sprint;
                    p.state.crouching = wants_crouch;
                    if p.state.crouching != p.prev_crouching {
                        p.last_posture_changed_to_crouch = Some(p.state.crouching);
                        p.prev_crouching = p.state.crouching;
                    }

                    let speed = if p.state.crouching {
                        CROUCH_SPEED
                    } else if p.state.sprinting {
                        SPRINT_SPEED
                    } else {
                        WALK_SPEED
                    };

                    let (nx, nz) = self.world.resolve_move(
                        p.state.x,
                        p.state.z,
                        mx * speed * dt,
                        mz * speed * dt,
                        PLAYER_RADIUS,
                    );
                    p.state.vx = (nx - p.state.x) / dt;
                    p.state.vz = (nz - p.state.z) / dt;
                    p.state.x = nx;
                    p.state.z = nz;

                    let move_speed = (p.state.vx * p.state.vx + p.state.vz * p.state.vz).sqrt();
                    if p.grounded {
                        p.state.walk_phase += move_speed * dt * 1.45;
                    }

                    // Resolve destination biome before vertical clamp so low ceilings always hold.
                    let b = self.world.biome_at_world(p.state.x, p.state.z);
                    let spec = b.spec();
                    p.state.biome = b;

                    // Sub-stepped damped spring for crouch/stand posture blend.
                    let target_crouch = if p.state.crouching { 1.0 } else { 0.0 };
                    let (omega, zeta) = if p.state.crouching {
                        (CROUCH_DOWN_OMEGA, CROUCH_DOWN_ZETA)
                    } else {
                        (CROUCH_UP_OMEGA, CROUCH_UP_ZETA)
                    };
                    let k = omega * omega;
                    let c = 2.0 * zeta * omega;
                    let substeps = ((dt / MAX_SPRING_STEP_DT).ceil() as usize).clamp(1, 32);
                    let sdt = dt / substeps as f32;
                    for _ in 0..substeps {
                        let accel = -k * (p.crouch_blend - target_crouch) - c * p.crouch_vel;
                        p.crouch_vel += accel * sdt;
                        p.crouch_blend += p.crouch_vel * sdt;
                    }
                    p.crouch_blend = p.crouch_blend.clamp(-0.06, 1.02);
                    if (p.crouch_blend - target_crouch).abs() < 0.0005 && p.crouch_vel.abs() < 0.005 {
                        p.crouch_blend = target_crouch;
                        p.crouch_vel = 0.0;
                    }
                    let eye_height = EYE_STAND + (EYE_CROUCH - EYE_STAND) * p.crouch_blend;

                    // Vertical jump/gravity arc with ceiling clamp and landing compression impulse.
                    let max_head_y = b.ceiling_height() - CEILING_HEAD_CLEARANCE;
                    let mut landed_now = false;
                    if !p.grounded {
                        p.vy -= GRAVITY * dt;
                        p.foot_y += p.vy * dt;
                        let max_foot_y = (max_head_y - eye_height).max(0.0);
                        if p.foot_y >= max_foot_y {
                            p.foot_y = max_foot_y;
                            if p.vy > 0.0 {
                                p.vy = 0.0;
                            }
                        }
                        if p.foot_y <= 0.0 {
                            let impact = (-p.vy).max(0.0);
                            p.foot_y = 0.0;
                            p.vy = 0.0;
                            p.grounded = true;
                            p.coyote_timer = COYOTE_TIME_SEC;
                            if impact > 0.25 {
                                p.last_land_impact = impact;
                                let dip_impulse = ((impact / LAND_DIP_IMPACT_SCALE) * MAX_LAND_DIP)
                                    .clamp(0.0, MAX_LAND_DIP);
                                p.land_dip = p.land_dip.max(dip_impulse);
                                landed_now = true;
                            }
                        }
                    }
                    if !landed_now && p.land_dip > 0.0 {
                        p.land_dip *= (-LAND_DIP_RECOVERY_RATE * dt).exp();
                        if p.land_dip < 0.0005 {
                            p.land_dip = 0.0;
                        }
                    }
                    if !p.grounded && p.coyote_timer > 0.0 {
                        p.coyote_timer = (p.coyote_timer - dt).max(0.0);
                    }
                    if !just_buffered && !jumped_now && p.jump_buffer > 0.0 {
                        p.jump_buffer = (p.jump_buffer - dt).max(0.0);
                    }

                    p.state.y = (p.foot_y + eye_height - p.land_dip).clamp(0.45, max_head_y);

                    // Stamina
                    if p.state.sprinting && move_speed > 1.0 {
                        p.state.stamina = (p.state.stamina - 22.0 * dt).max(0.0);
                    } else {
                        let regen = if move_speed < 0.2 { 19.0 } else { 11.0 };
                        p.state.stamina = (p.state.stamina + regen * dt).min(100.0);
                    }

                    // Battery drain driven by canonical LevelSpec (Level 6 / 8 drain faster!).
                    if p.state.flashlight_on {
                        p.state.battery = (p.state.battery - 0.82 * spec.battery_drain_mult * dt).max(0.0);
                    }
                    // Level 6 Lights Out suppresses flashlight intermittently.
                    if spec.rule == crate::levels::LevelRule::DarknessSuppression
                        && (self.time_sec * 3.5).sin() > 0.72
                    {
                        p.state.battery = (p.state.battery - 0.25 * dt).max(0.0);
                    }
                    // Level ! ("Run For Your Life") boosts stamina recovery slightly to reward weaving/sprinting.
                    if spec.rule == crate::levels::LevelRule::RelentlessChase {
                        p.state.stamina = (p.state.stamina + 8.0 * dt).min(100.0);
                    }

                    let dist = ((p.state.x - origin_x).powi(2) + (p.state.z - origin_z).powi(2)).sqrt();
                    p.state.distance_m = dist;
                    if dist > self.max_distance_m {
                        self.max_distance_m = dist;
                    }

                    // Canonical sanity dynamics per level (Poolrooms/L10/L18/L906/L3999 restore!).
                    let s_mult = self.difficulty.sanity_drain_mult();
                    let base_s = spec.sanity_rate;
                    let delta_sanity = if base_s > 0.0 {
                        base_s
                    } else if p.state.flashlight_on {
                        base_s
                    } else {
                        base_s * 1.65 - 0.55
                    };
                    let adjusted = if delta_sanity < 0.0 {
                        delta_sanity * s_mult
                    } else {
                        delta_sanity
                    };
                    p.state.sanity = (p.state.sanity + adjusted * dt).clamp(0.0, 100.0);

                    // Sound level for AI detection across all 11 floor materials.
                    let tile = self.world.tile_at_world(p.state.x, p.state.z);
                    let surface_mult = match tile {
                        TileType::GrateFloor => 1.65,
                        TileType::ShallowWater => 1.40,
                        TileType::CeramicTile | TileType::Linoleum => 1.15,
                        TileType::Grass | TileType::RedCarpet => 0.75,
                        _ => 1.0,
                    };
                    p.noise_level = if p.state.crouching {
                        0.15 * move_speed
                    } else if p.state.sprinting {
                        2.8 * surface_mult
                    } else if move_speed > 0.4 {
                        0.95 * surface_mult
                    } else {
                        0.05
                    };
                    if p.last_jumped {
                        p.noise_level = p.noise_level.max(1.55 * surface_mult);
                    }
                    if p.last_land_impact > 0.25 {
                        let crouch_scale = if p.state.crouching { 0.55 } else { 1.0 };
                        p.noise_level = p.noise_level.max(
                            (p.last_land_impact * 0.42 * surface_mult * crouch_scale)
                                .clamp(0.4, 3.6),
                        );
                    }

                    // Drop glowstick flare
                    if input.drop_flare && p.state.glowsticks > 0 {
                        p.state.glowsticks -= 1;
                        let fx = p.state.x + forward_x * 1.1;
                        let fz = p.state.z + forward_z * 1.1;
                        let fid = self.next_flare_id;
                        self.next_flare_id += 1;
                        let flare_color = match p.state.color {
                            HazmatColor::HazardYellow => [0.22, 1.0, 0.56],
                            HazmatColor::SafetyOrange => [1.0, 0.52, 0.16],
                            HazmatColor::DeepTeal => [0.22, 0.92, 1.0],
                            _ => [0.35, 1.0, 0.48],
                        };
                        self.flares.push(FlareState {
                            id: fid,
                            x: fx,
                            y: 0.09,
                            z: fz,
                            color: flare_color,
                            life_left: 180.0,
                        });
                        if self.flares.len() > 28 {
                            self.flares.remove(0);
                        }
                        self.pending_events.push(WorldEvent::FlareDropped {
                            player_id: pid,
                            x: fx,
                            z: fz,
                        });
                    }

                    // Quick ping marker
                    if let Some(kind) = input.quick_ping {
                        let ping_id = self.next_ping_id;
                        self.next_ping_id += 1;
                        let px_mark = p.state.x + forward_x * 2.0;
                        let pz_mark = p.state.z + forward_z * 2.0;
                        self.pings.push(PingMarker {
                            id: ping_id,
                            sender_id: pid,
                            sender_name: p.state.name.clone(),
                            kind,
                            x: px_mark,
                            y: 1.5,
                            z: pz_mark,
                            ttl: 12.0,
                        });
                        if self.pings.len() > 12 {
                            self.pings.remove(0);
                        }
                        if kind == QuickPingKind::Here || kind == QuickPingKind::GroupUp {
                            p.noise_level = p.noise_level.max(2.2);
                        }
                    }

                    (
                        p.state.x,
                        p.state.z,
                        p.state.biome,
                        p.state.yaw,
                        p.state.pitch,
                        p.state.flashlight_on,
                        p.state.battery,
                        p.noise_level,
                    )
                }
            };

            let _ = biome;
            // Collect pickups, activate fuse boxes, check exit gates in surrounding 3x3 chunk neighborhood.
            if !self.players.get(&pid).map(|p| p.state.downed).unwrap_or(true) {
                self.process_interactions(pid, px, pz, input.interact_held, dt);
                active_player_positions.push((
                    pid,
                    Vec3::new(px, EYE_STAND, pz),
                    yaw,
                    flashlight_on && battery > 1.0,
                    pitch,
                    noise_level,
                ));
            }
        }

        // 2. Decay flares and pings.
        for f in &mut self.flares {
            f.life_left -= dt;
        }
        self.flares.retain(|f| f.life_left > 0.0);
        for pm in &mut self.pings {
            pm.ttl -= dt;
        }
        self.pings.retain(|pm| pm.ttl > 0.0);

        // 3. Manage dynamic infinite-world entity spawning & despawning using canonical LevelSpec rosters!
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 && !active_player_positions.is_empty() {
            let target_idx = self.rng.range_u32(active_player_positions.len() as u32) as usize;
            let (_, pos, _, _, _, _) = active_player_positions[target_idx];
            let biome = self.world.biome_at_world(pos.x, pos.z);
            let spec = biome.spec();
            self.spawn_timer = if spec.rule == crate::levels::LevelRule::RelentlessChase {
                3.2
            } else {
                7.0
            };
            let max_ents = ((active_player_positions.len().max(1)
                * self.difficulty.max_entities_per_player()) as f32
                * spec.entity_spawn_mult)
                .ceil() as usize;
            let max_ents = max_ents.min(8);
            if self.entities.len() < max_ents && !spec.entities.is_empty() {
                let angle = self.rng.range_f32(0.0, std::f32::consts::TAU);
                let dist = if spec.rule == crate::levels::LevelRule::RelentlessChase {
                    18.0
                } else {
                    self.rng.range_f32(20.0, 36.0)
                };
                let sx = pos.x + angle.cos() * dist;
                let sz = pos.z + angle.sin() * dist;
                if !self.world.is_solid_world(sx, sz) {
                    let kind = spec.entities[self.rng.range_u32(spec.entities.len() as u32) as usize];
                    let init_state = if spec.rule == crate::levels::LevelRule::RelentlessChase {
                        EntityAiState::Chase
                    } else {
                        EntityAiState::Patrol
                    };
                    self.spawn_entity_at(kind, sx, sz, init_state);
                }
            }
        }

        // Despawn entities that fall far behind all players in the infinite map.
        if !active_player_positions.is_empty() {
            self.entities.retain(|e| {
                active_player_positions
                    .iter()
                    .any(|(_, p, _, _, _, _)| ((e.state.x - p.x).powi(2) + (e.state.z - p.z).powi(2)).sqrt() < 86.0)
            });
        }

        // 4. Update entity AI.
        self.step_entities(dt, &active_player_positions);

        // 5. Check total wipe (all players downed in non-empty match).
        if player_count > 0 && downed_count == player_count && self.time_sec > 3.0 {
            self.ended = Some(RunStats {
                elapsed_sec: self.time_sec,
                max_distance_m: self.max_distance_m,
                escapes: self.escapes,
                fuses_activated: self.fuses_total,
                notes_found: self.notes_total,
                revives: self.revives_total,
                reason: "WIPE".to_string(),
            });
        }
    }

    fn process_interactions(&mut self, pid: u32, px: f32, pz: f32, interact_held: bool, dt: f32) {
        let cc = ChunkCoord::from_world(px, pz);
        let mut to_collect: Vec<(u64, SpawnItemKind, u16, f32, f32)> = Vec::new();
        let mut to_activate_fuse: Vec<(u64, (i32, i32), f32, f32)> = Vec::new();
        let mut to_check_gate: Vec<(i32, i32, f32, f32)> = Vec::new();

        for dz in -1..=1 {
            for dx in -1..=1 {
                let c = self.world.get_or_generate(ChunkCoord { cx: cc.cx + dx, cz: cc.cz + dz });
                for pk in &c.pickups {
                    if self.collected_pickups.contains(&pk.id) {
                        continue;
                    }
                    let d = ((px - pk.x).powi(2) + (pz - pk.z).powi(2)).sqrt();
                    if d < 1.65 || (d < 2.6 && interact_held) {
                        to_collect.push((pk.id, pk.kind, pk.note_id, pk.x, pk.z));
                    }
                }
                if interact_held {
                    for f in &c.fuses {
                        if !self.activated_fuses.contains(&f.id) {
                            let d = ((px - f.x).powi(2) + (pz - f.z).powi(2)).sqrt();
                            if d < 2.55 {
                                to_activate_fuse.push((f.id, f.sector_key, f.x, f.z));
                            }
                        }
                    }
                }
                if let Some(g) = &c.exit_gate {
                    let d = ((px - g.x).powi(2) + (pz - g.z).powi(2)).sqrt();
                    if d < 2.8 {
                        to_check_gate.push((g.sector_key.0, g.sector_key.1, g.x, g.z));
                    }
                }
            }
        }

        for (id, sk, note_id, ix, iz) in to_collect {
            if !self.collected_pickups.insert(id) {
                continue;
            }
            let item_kind = match sk {
                SpawnItemKind::AlmondWater => {
                    if let Some(p) = self.players.get_mut(&pid) {
                        p.state.almond_waters = p.state.almond_waters.saturating_add(1);
                        p.state.sanity = (p.state.sanity + 12.0).min(100.0);
                    }
                    ItemKind::AlmondWater
                }
                SpawnItemKind::Battery => {
                    if let Some(p) = self.players.get_mut(&pid) {
                        p.state.battery = (p.state.battery + 45.0).min(100.0);
                    }
                    self.pending_events.push(WorldEvent::BatteryUsed { player_id: pid });
                    ItemKind::Battery
                }
                SpawnItemKind::Glowstick => {
                    if let Some(p) = self.players.get_mut(&pid) {
                        p.state.glowsticks = p.state.glowsticks.saturating_add(2).min(12);
                    }
                    ItemKind::Glowstick
                }
                SpawnItemKind::LoreNote => {
                    if let Some(p) = self.players.get_mut(&pid) {
                        p.state.notes_found += 1;
                    }
                    self.notes_total += 1;
                    ItemKind::LoreNote
                }
            };
            self.pending_events.push(WorldEvent::PickupCollected {
                player_id: pid,
                pickup_id: id,
                kind: item_kind,
                note_id,
                x: ix,
                z: iz,
            });
        }

        for (fid, sector, fx, fz) in to_activate_fuse {
            if !self.activated_fuses.insert(fid) {
                continue;
            }
            self.fuses_total += 1;
            if let Some(p) = self.players.get_mut(&pid) {
                p.noise_level = 3.6; // Breaker clunk draws nearby entities!
            }
            self.pending_events.push(WorldEvent::FuseActivated {
                player_id: pid,
                fuse_id: fid,
                sector_x: sector.0,
                sector_z: sector.1,
                x: fx,
                z: fz,
            });
            let active_in_sector = self.count_sector_fuses(sector);
            if active_in_sector >= FUSES_REQUIRED && self.opened_gates.insert(sector) {
                self.pending_events.push(WorldEvent::ExitOpened {
                    sector_x: sector.0,
                    sector_z: sector.1,
                    x: fx,
                    z: fz,
                });
            }
        }

        // Check stepping into an open elevator exit gate -> sector escape reward & advance!
        for (sx, sz, gx, gz) in to_check_gate {
            if self.opened_gates.contains(&(sx, sz)) && interact_held {
                self.escapes += 1;
                self.pending_events.push(WorldEvent::SectorEscaped {
                    sector_x: sx,
                    sector_z: sz,
                    escapes: self.escapes,
                });
                if self.mode == GameMode::EscapeFuses {
                    self.ended = Some(RunStats {
                        elapsed_sec: self.time_sec,
                        max_distance_m: self.max_distance_m,
                        escapes: self.escapes,
                        fuses_activated: self.fuses_total,
                        notes_found: self.notes_total,
                        revives: self.revives_total,
                        reason: "ESCAPED".to_string(),
                    });
                } else {
                    // In Endless mode, advance to next canonical linked Backrooms level or deeper fresh chunks!
                    if let Some(cur_lock) = self.world.biome_lock() {
                        let next_b = cur_lock.spec().next_biome;
                        self.world.reset(self.world.seed().wrapping_add(1), Some(next_b));
                        let (rx, rz) = self.world.spawn_point(0);
                        for (i, p) in self.players.values_mut().enumerate() {
                            let (sx, sz) = self.world.resolve_move(rx + (i as f32) * 0.8, rz, 0.0, 0.0, PLAYER_RADIUS);
                            p.state.x = sx;
                            p.state.z = sz;
                            p.state.biome = next_b;
                            p.state.downed = false;
                            p.state.health = 100.0;
                            p.state.sanity = (p.state.sanity + 35.0).min(100.0);
                            p.foot_y = 0.0;
                            p.vy = 0.0;
                            p.grounded = true;
                            p.coyote_timer = COYOTE_TIME_SEC;
                            p.jump_buffer = 0.0;
                            p.jump_requested = false;
                            p.land_dip = 0.0;
                        }
                    } else {
                        let nx = gx + 153.6;
                        let nz = gz + 51.2;
                        for p in self.players.values_mut() {
                            let (rx, rz) = self.world.resolve_move(nx, nz, 0.0, 0.0, PLAYER_RADIUS);
                            p.state.x = rx;
                            p.state.z = rz;
                            p.state.downed = false;
                            p.state.health = 100.0;
                            p.state.sanity = (p.state.sanity + 35.0).min(100.0);
                            p.foot_y = 0.0;
                            p.vy = 0.0;
                            p.grounded = true;
                            p.coyote_timer = COYOTE_TIME_SEC;
                            p.jump_buffer = 0.0;
                            p.jump_requested = false;
                            p.land_dip = 0.0;
                        }
                    }
                    self.entities.clear();
                }
            }
        }

        // Cooperative teammate revive when holding interact within 2.5m of a downed player.
        if interact_held {
            let mut revive_id: Option<u32> = None;
            for (&other_id, other) in &self.players {
                if other_id != pid && other.state.downed {
                    let d = ((px - other.state.x).powi(2) + (pz - other.state.z).powi(2)).sqrt();
                    if d < 2.6 {
                        revive_id = Some(other_id);
                        break;
                    }
                }
            }
            if let Some(target_id) = revive_id {
                if let Some(me) = self.players.get_mut(&pid) {
                    me.revive_target = Some(target_id);
                }
                if let Some(target) = self.players.get_mut(&target_id) {
                    target.state.revive_progress += dt * 0.45;
                    if target.state.revive_progress >= 1.0 {
                        target.state.revive_progress = 0.0;
                        target.state.downed = false;
                        target.state.health = 65.0;
                        target.state.sanity = (target.state.sanity + 20.0).min(100.0);
                        self.revives_total += 1;
                        self.pending_events.push(WorldEvent::PlayerRevived {
                            player_id: target_id,
                            reviver_id: pid,
                            x: target.state.x,
                            z: target.state.z,
                        });
                    }
                }
            }
        } else if let Some(me) = self.players.get_mut(&pid) {
            me.revive_target = None;
        }
    }

    fn count_sector_fuses(&mut self, sector: (i32, i32)) -> u8 {
        let mut count = 0u8;
        let base_cx = sector.0 * 3;
        let base_cz = sector.1 * 3;
        for dz in 0..3 {
            for dx in 0..3 {
                let c = self.world.get_or_generate(ChunkCoord {
                    cx: base_cx + dx,
                    cz: base_cz + dz,
                });
                for f in &c.fuses {
                    if self.activated_fuses.contains(&f.id) {
                        count = count.saturating_add(1);
                    }
                }
            }
        }
        count
    }

    fn step_entities(&mut self, dt: f32, players: &[(u32, Vec3, f32, bool, f32, f32)]) {
        for e in &mut self.entities {
            e.shriek_cd = (e.shriek_cd - dt).max(0.0);
            e.attack_cd = (e.attack_cd - dt).max(0.0);
            e.state.twitch = (self.time_sec * 17.0 + e.state.id as f32 * 3.1).sin();
            e.state_timer -= dt;

            // Find closest visible or audible player.
            let e_pos = Vec3::new(e.state.x, 1.4, e.state.z);
            let mut best_target: Option<(u32, Vec3, f32, bool)> = None;
            let mut best_dist = f32::MAX;
            let mut repelled_by_light = false;

            for &(pid, ppos, yaw, fl_on, pitch, noise) in players {
                let dist = e_pos.dist_xz(ppos);
                let has_los = dist < 24.0 && self.world.line_of_sight(e_pos, ppos);
                let heard = noise > 1.3 && dist < (noise * 8.5);
                if (has_los || heard) && dist < best_dist {
                    best_dist = dist;
                    best_target = Some((pid, ppos, dist, has_los));
                }
                // Smilers recoil when aimed directly at with an active flashlight!
                if e.state.kind == EntityKind::Smiler && fl_on && dist < 16.0 && has_los {
                    let look = forward_from_yaw_pitch(yaw, pitch);
                    let to_ent = e_pos.sub(ppos).normalize();
                    if look.dot(to_ent) > 0.87 {
                        repelled_by_light = true;
                        best_target = Some((pid, ppos, dist, true));
                    }
                }
                if heard {
                    e.last_heard = Some((ppos.x, ppos.z));
                }
            }

            // Friendly mascot Plush Dino (Level 18 Memories / Level 906 Cygnus Archive) restores sanity & guides!
            if e.state.kind == EntityKind::PlushDino {
                if let Some(&(pid, ppos, _, _, _, _)) = players
                    .iter()
                    .min_by(|a, b| e_pos.dist_xz(a.1).total_cmp(&e_pos.dist_xz(b.1)))
                {
                    let d = e_pos.dist_xz(ppos);
                    if d < 6.0 {
                        if let Some(pl) = self.players.get_mut(&pid) {
                            pl.state.sanity = (pl.state.sanity + 6.0 * dt).min(100.0);
                            pl.state.health = (pl.state.health + 2.5 * dt).min(100.0);
                        }
                    }
                    if d > 3.5 && d < 28.0 {
                        let dx = ppos.x - e.state.x;
                        let dz = ppos.z - e.state.z;
                        let len = (dx * dx + dz * dz).sqrt().max(0.01);
                        let (nx, nz) = self.world.resolve_move(
                            e.state.x,
                            e.state.z,
                            (dx / len) * e.speed * dt,
                            (dz / len) * e.speed * dt,
                            0.35,
                        );
                        e.state.x = nx;
                        e.state.z = nz;
                        e.state.yaw = dx.atan2(-dz);
                    }
                }
                e.state.state = EntityAiState::Patrol;
                continue;
            }

            let prev_state = e.state.state;
            let mut move_dir: Option<(f32, f32, f32)> = None;

            if repelled_by_light {
                e.state.state = EntityAiState::Retreat;
                if let Some((_, ppos, _, _)) = best_target {
                    let dx = e.state.x - ppos.x;
                    let dz = e.state.z - ppos.z;
                    move_dir = Some((dx, dz, e.speed * 0.92));
                }
            } else if let Some((pid, ppos, dist, has_los)) = best_target {
                e.state.target_player = Some(pid);
                if has_los && (dist < 17.0 || e.state.state == EntityAiState::Chase) {
                    e.state.state = EntityAiState::Chase;
                    e.state_timer = 4.5;
                    if prev_state != EntityAiState::Chase && e.shriek_cd <= 0.0 {
                        e.shriek_cd = 7.0;
                        self.pending_events.push(WorldEvent::EntityShriek {
                            entity_id: e.state.id,
                            kind: e.state.kind,
                            x: e.state.x,
                            z: e.state.z,
                        });
                    }
                    let chase_mult = if e.state.kind == EntityKind::Smiler { 1.15 } else { 1.08 };
                    move_dir = Some((ppos.x - e.state.x, ppos.z - e.state.z, e.speed * chase_mult));
                    // Inflict sanity dread during close proximity chase.
                    if let Some(pl) = self.players.get_mut(&pid) {
                        let dread = (1.0 - (dist / 18.0).clamp(0.0, 1.0)) * 9.5;
                        pl.state.sanity = (pl.state.sanity - dread * dt).max(0.0);
                    }
                    // Melee attack if caught.
                    if dist < 1.38 && e.attack_cd <= 0.0 {
                        e.attack_cd = 2.0;
                        if let Some(pl) = self.players.get_mut(&pid) {
                            if pl.attack_cd <= 0.0 && !pl.state.downed {
                                pl.attack_cd = 1.6;
                                let dmg = match self.difficulty {
                                    Difficulty::Explorer => 28.0,
                                    Difficulty::Normal => 42.0,
                                    Difficulty::Nightmare => 60.0,
                                };
                                pl.state.health = (pl.state.health - dmg).max(0.0);
                                pl.state.sanity = (pl.state.sanity - 18.0).max(0.0);
                                let became_downed = pl.state.health <= 0.0;
                                if became_downed {
                                    pl.state.downed = true;
                                    pl.state.revive_progress = 0.0;
                                }
                                self.pending_events.push(WorldEvent::PlayerDamaged {
                                    player_id: pid,
                                    downed: became_downed,
                                    x: pl.state.x,
                                    z: pl.state.z,
                                });
                            }
                        }
                    }
                } else {
                    e.state.state = EntityAiState::Investigate;
                    move_dir = Some((ppos.x - e.state.x, ppos.z - e.state.z, e.speed * 0.72));
                }
            } else if let Some((hx, hz)) = e.last_heard {
                e.state.state = EntityAiState::Search;
                let d = ((hx - e.state.x).powi(2) + (hz - e.state.z).powi(2)).sqrt();
                if d < 1.6 {
                    e.last_heard = None;
                } else {
                    move_dir = Some((hx - e.state.x, hz - e.state.z, e.speed * 0.65));
                }
            } else {
                e.state.state = EntityAiState::Patrol;
                e.state.target_player = None;
                let d = ((e.patrol_target.0 - e.state.x).powi(2)
                    + (e.patrol_target.1 - e.state.z).powi(2))
                .sqrt();
                if d < 1.8 || e.state_timer <= 0.0 {
                    e.state_timer = 7.0;
                    let ang = self.rng.range_f32(0.0, std::f32::consts::TAU);
                    let r = self.rng.range_f32(8.0, 20.0);
                    e.patrol_target = (e.state.x + ang.cos() * r, e.state.z + ang.sin() * r);
                }
                move_dir = Some((
                    e.patrol_target.0 - e.state.x,
                    e.patrol_target.1 - e.state.z,
                    e.speed * 0.45,
                ));
            }

            if let Some((dx, dz, spd)) = move_dir {
                let len = (dx * dx + dz * dz).sqrt();
                if len > 0.05 {
                    let nx_dir = dx / len;
                    let nz_dir = dz / len;
                    let (nx, nz) = self.world.resolve_move(
                        e.state.x,
                        e.state.z,
                        nx_dir * spd * dt,
                        nz_dir * spd * dt,
                        0.45,
                    );
                    e.state.x = nx;
                    e.state.z = nz;
                    let desired_yaw = nx_dir.atan2(-nz_dir);
                    let diff = wrap_angle(desired_yaw - e.state.yaw);
                    e.state.yaw += diff * (dt * 7.5).min(1.0);
                }
            }
        }
    }

    pub fn build_snapshot(&mut self) -> WorldSnapshot {
        let mut fuses: Vec<FuseState> = Vec::new();
        let mut exit_gates: Vec<ExitGateState> = Vec::new();
        let mut seen_chunks = HashSet::new();
        let mut seen_gates = HashSet::new();

        let p_coords: Vec<ChunkCoord> = self
            .players
            .values()
            .map(|p| ChunkCoord::from_world(p.state.x, p.state.z))
            .collect();

        for cc in p_coords {
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let c_coord = ChunkCoord { cx: cc.cx + dx, cz: cc.cz + dz };
                    if !seen_chunks.insert(c_coord) {
                        continue;
                    }
                    let c = self.world.get_or_generate(c_coord);
                    let local_fuses: Vec<_> = c.fuses.clone();
                    let local_gate = c.exit_gate;
                    for f in local_fuses {
                        fuses.push(FuseState {
                            id: f.id,
                            sector_x: f.sector_key.0,
                            sector_z: f.sector_key.1,
                            x: f.x,
                            z: f.z,
                            yaw: f.yaw,
                            activated: self.activated_fuses.contains(&f.id),
                        });
                    }
                    if let Some(g) = local_gate {
                        if seen_gates.insert(g.id) {
                            let active = self.count_sector_fuses(g.sector_key);
                            exit_gates.push(ExitGateState {
                                id: g.id,
                                sector_x: g.sector_key.0,
                                sector_z: g.sector_key.1,
                                x: g.x,
                                z: g.z,
                                yaw: g.yaw,
                                fuses_active: active,
                                fuses_required: FUSES_REQUIRED,
                                open: active >= FUSES_REQUIRED,
                            });
                        }
                    }
                }
            }
        }

        let players: Vec<PlayerState> = self
            .player_order
            .iter()
            .filter_map(|id| self.players.get(id).map(|p| p.state.clone()))
            .collect();
        let entities: Vec<EntityState> = self.entities.iter().map(|e| e.state.clone()).collect();
        let collected_pickups: Vec<u64> = self
            .collected_pickups
            .iter()
            .copied()
            .take(512)
            .collect();
        let events = std::mem::take(&mut self.pending_events);

        WorldSnapshot {
            tick: self.tick,
            time_sec: self.time_sec,
            seed: self.world.seed(),
            biome_lock: self.world.biome_lock(),
            escapes: self.escapes,
            players,
            entities,
            collected_pickups,
            flares: self.flares.clone(),
            fuses,
            exit_gates,
            pings: self.pings.clone(),
            events,
        }
    }
}
