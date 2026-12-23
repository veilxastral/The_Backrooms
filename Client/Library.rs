//! BACKROOMS: LIMINAL native Android client library (`libbackrooms.so`).
//! Bridges Kotlin Jetpack Compose UI -> EGL/GLES 3.0 render thread, AAudio DSP,
//! in-process Solo authoritative sim, and non-blocking WebSocket multiplayer client.

#![cfg_attr(not(target_os = "android"), allow(dead_code, unused_imports))]

#[cfg(target_os = "android")]
#[path = "Android_Audio.rs"]
mod aaudio;
#[cfg(target_os = "android")]
#[path = "Graphics_Context.rs"]
mod egl;
#[path = "Network_Client.rs"]
mod net;
#[path = "Client_State.rs"]
mod state;

use std::sync::{Arc, Mutex, OnceLock};

#[cfg(target_os = "android")]
use std::ffi::c_void;
#[cfg(target_os = "android")]
use std::sync::mpsc::{self, Receiver, Sender};
#[cfg(target_os = "android")]
use std::thread;
#[cfg(target_os = "android")]
use std::time::{Duration, Instant};

use backrooms_core::proto::{ClientMsg, Difficulty, GameMode, HazmatColor, QuickPingKind};
use backrooms_core::world::{BiomeId, WorldCache};
use net::NetClient;
use state::{AppMode, ClientState};

#[cfg(target_os = "android")]
enum RenderCmd {
    SurfaceCreated(*mut c_void),
    SurfaceChanged(i32, i32),
    SurfaceDestroyed,
    Pause,
    Resume,
    Shutdown,
}

#[cfg(target_os = "android")]
unsafe impl Send for RenderCmd {}

struct EngineController {
    state: Arc<Mutex<ClientState>>,
    world_for_ui: Mutex<WorldCache>,
    net: Mutex<Option<NetClient>>,
    #[cfg(target_os = "android")]
    render_tx: Sender<RenderCmd>,
    #[cfg(target_os = "android")]
    audio: Mutex<Option<aaudio::AAudioOutput>>,
    audio_engine: Arc<Mutex<backrooms_audio::AudioEngine>>,
}

static ENGINE: OnceLock<EngineController> = OnceLock::new();

fn engine() -> &'static EngineController {
    ENGINE.get_or_init(|| {
        let state = Arc::new(Mutex::new(ClientState::default()));
        let audio_engine = Arc::new(Mutex::new(backrooms_audio::AudioEngine::new(48_000)));
        #[cfg(target_os = "android")]
        let audio = Mutex::new(aaudio::AAudioOutput::start(audio_engine.clone()));
        #[cfg(target_os = "android")]
        let (render_tx, render_rx) = mpsc::channel::<RenderCmd>();
        #[cfg(target_os = "android")]
        {
            let st_clone = state.clone();
            let aud_clone = audio_engine.clone();
            let _ = thread::Builder::new()
                .name("backrooms-render".into())
                .spawn(move || render_thread_main(render_rx, st_clone, aud_clone));
        }
        EngineController {
            state,
            world_for_ui: Mutex::new(WorldCache::new(4815162342, None, 32)),
            net: Mutex::new(None),
            #[cfg(target_os = "android")]
            render_tx,
            #[cfg(target_os = "android")]
            audio,
            audio_engine,
        }
    })
}

#[cfg(target_os = "android")]
#[link(name = "android")]
unsafe extern "C" {
    fn ANativeWindow_fromSurface(env: *mut c_void, surface: *mut c_void) -> *mut c_void;
    fn ANativeWindow_release(window: *mut c_void);
}

#[cfg(target_os = "android")]
fn render_thread_main(
    rx: Receiver<RenderCmd>,
    state: Arc<Mutex<ClientState>>,
    audio_engine: Arc<Mutex<backrooms_audio::AudioEngine>>,
) {
    use backrooms_core::sim::MatchSimulation;
    use backrooms_core::world::CELL_SIZE;
    use backrooms_renderer::{RenderScene, Renderer};

    const EYE_STAND: f32 = 1.66;
    const EYE_CROUCH: f32 = 1.02;
    const GRAVITY: f32 = 21.5;
    const JUMP_VEL: f32 = 7.45;
    const JUMP_VEL_LOW_STAMINA: f32 = 5.6;
    const LOW_STAMINA_JUMP_THRESHOLD: f32 = 8.0;
    const COYOTE: f32 = 0.11;
    const BUFFER: f32 = 0.12;
    const CEILING_HEAD_CLEARANCE: f32 = 0.30;
    const MAX_LAND_DIP: f32 = 0.18;
    const LAND_DIP_IMPACT_SCALE: f32 = 9.0;
    const LAND_DIP_RECOVERY_RATE: f32 = 11.0;
    const CROUCH_DOWN_OMEGA: f32 = 28.0;
    const CROUCH_DOWN_ZETA: f32 = 1.0;
    const CROUCH_UP_OMEGA: f32 = 20.0;
    const CROUCH_UP_ZETA: f32 = 0.78;
    const MAX_SPRING_STEP_DT: f32 = 0.004;

    let mut native_win: *mut c_void = std::ptr::null_mut();
    let mut egl_state: Option<egl::EglState> = None;
    let mut renderer: Option<Renderer> = None;
    let mut world_cache = WorldCache::new(4815162342, None, 64);
    let mut solo_sim: Option<MatchSimulation> = None;
    let mut paused = false;

    let mut last_frame = Instant::now();
    let mut fps_timer = Instant::now();
    let mut fps_frames = 0u32;

    loop {
        while let Ok(cmd) = rx.try_recv() {
            match cmd {
                RenderCmd::SurfaceCreated(win) => {
                    if !native_win.is_null() {
                        unsafe { ANativeWindow_release(native_win) };
                    }
                    native_win = win;
                    match &mut egl_state {
                        Some(egl) => {
                            if let Err(_e) = egl.rebind_surface(native_win) {
                                renderer = None;
                                egl_state = None;
                                if let Ok(ne) = egl::EglState::init(native_win) {
                                    renderer = unsafe {
                                        Renderer::new(egl::EglState::get_proc_address, ne.width, ne.height).ok()
                                    };
                                    egl_state = Some(ne);
                                }
                            }
                        }
                        None => {
                            if let Ok(ne) = egl::EglState::init(native_win) {
                                renderer = unsafe {
                                    Renderer::new(egl::EglState::get_proc_address, ne.width, ne.height).ok()
                                };
                                egl_state = Some(ne);
                            }
                        }
                    }
                }
                RenderCmd::SurfaceChanged(w, h) => {
                    if let Some(egl) = &mut egl_state {
                        egl.update_size(w, h);
                    }
                    if let Some(ren) = &mut renderer {
                        ren.resize(w, h);
                    }
                }
                RenderCmd::SurfaceDestroyed => {
                    renderer = None;
                    egl_state = None;
                    if !native_win.is_null() {
                        unsafe { ANativeWindow_release(native_win) };
                        native_win = std::ptr::null_mut();
                    }
                }
                RenderCmd::Pause => paused = true,
                RenderCmd::Resume => {
                    paused = false;
                    last_frame = Instant::now();
                }
                RenderCmd::Shutdown => {
                    drop(renderer);
                    drop(egl_state);
                    if !native_win.is_null() {
                        unsafe { ANativeWindow_release(native_win) };
                    }
                    return;
                }
            }
        }

        if paused || egl_state.is_none() || renderer.is_none() {
            thread::sleep(Duration::from_millis(24));
            continue;
        }

        let now = Instant::now();
        let dt = now.duration_since(last_frame).as_secs_f32().clamp(0.001, 0.06);
        last_frame = now;

        // Gather input / mode / settings + tick in-process Solo authoritative sim (or Online predictor).
        let (
            mode,
            seed,
            biome_lock,
            settings,
            audio_evs,
            danger,
            me_snapshot,
            cam_eye,
            cam_yaw,
            cam_pitch,
            time_sec,
            sanity,
            flashlight_on,
            battery,
            local_player_id,
            players,
            entities,
            collected_pickups,
            flares,
            fuses,
            exit_gates,
            pings,
            just_jumped,
            just_landed_impact,
            posture_changed,
            transitioned_biome,
            transition_fx,
            crouch_blend,
            air_factor,
            land_dip,
            eff_grounded,
            eff_crouching,
            dyn_fov_deg,
        ) = {
            let Ok(mut st) = state.lock() else {
                continue;
            };
            st.menu_time += dt;

            let mut just_jumped = false;
            let mut just_landed_impact = 0.0f32;
            let mut posture_changed: Option<bool> = None;
            let mut transitioned_biome: Option<BiomeId> = None;
            let mut predicted_eye_y: Option<f32> = None;

            if st.solo_reset_requested {
                st.solo_reset_requested = false;
                let mut sim = MatchSimulation::new(
                    st.world_seed,
                    st.biome_lock,
                    st.match_mode,
                    st.match_difficulty,
                );
                sim.add_player(1, st.player_name.clone(), st.player_color);
                st.player_id = 1;
                solo_sim = Some(sim);
            }
            if st.mode != AppMode::SoloPlaying {
                solo_sim = None;
            }
            if let Some(sim) = &mut solo_sim {
                let jump_req = st.input.take_jump_request();
                let inp = st.input.drain_to_proto();
                sim.apply_input(1, inp);
                if jump_req {
                    sim.trigger_jump(1);
                }
                sim.step(dt);
                let loco = sim.player_locomotion(1);
                just_jumped = loco.just_jumped;
                just_landed_impact = loco.just_landed_impact;
                posture_changed = loco.posture_changed_to_crouch;
                st.loco_grounded = loco.grounded;
                st.loco_crouch_blend = loco.crouch_blend;
                st.loco_land_dip = (loco.land_dip / MAX_LAND_DIP).clamp(0.0, 1.0);
                st.loco_air_factor = if loco.grounded {
                    0.0
                } else {
                    (loco.foot_y / 0.35).clamp(0.25, 1.0)
                };
                let snap = sim.build_snapshot();
                st.apply_snapshot(snap);
                if let Some(stats) = sim.ended.clone() {
                    st.stats = Some(stats);
                    st.mode = AppMode::Ended;
                }
            }

            let evs = std::mem::take(&mut st.pending_audio_events);
            let danger = st.entity_danger();
            let me = st.local_player().cloned();

            // Online mode client-side vertical predictor (against untouched authoritative server).
            if st.mode == AppMode::OnlinePlaying {
                if let Some(p) = &me {
                    if p.downed {
                        st.input.take_jump_request();
                        st.ol_foot_y = 0.0;
                        st.ol_vy = 0.0;
                        st.ol_grounded = true;
                        st.ol_coyote = 0.0;
                        st.ol_jump_buf = 0.0;
                        st.ol_land_dip = 0.0;
                        st.ol_crouch_vel = 0.0;
                        st.ol_prev_crouching = false;
                        st.loco_grounded = true;
                        st.loco_land_dip = 0.0;
                        st.loco_air_factor = 0.0;
                    } else {
                        let jump_req = st.input.take_jump_request();
                        if jump_req {
                            st.ol_jump_buf = BUFFER;
                        }
                        if st.ol_grounded {
                            st.ol_coyote = COYOTE;
                        }
                        let mut wants_crouch = st.input.crouch;
                        let mut jumped_now = false;
                        if st.ol_jump_buf > 0.0 && st.ol_coyote > 0.0 {
                            if st.ol_prev_crouching || wants_crouch {
                                wants_crouch = false;
                                st.input.crouch = false;
                            }
                            st.ol_vy = if p.stamina <= LOW_STAMINA_JUMP_THRESHOLD {
                                JUMP_VEL_LOW_STAMINA
                            } else {
                                JUMP_VEL
                            };
                            st.ol_grounded = false;
                            st.ol_coyote = 0.0;
                            st.ol_jump_buf = 0.0;
                            just_jumped = true;
                            jumped_now = true;
                        }
                        if wants_crouch != st.ol_prev_crouching {
                            posture_changed = Some(wants_crouch);
                            st.ol_prev_crouching = wants_crouch;
                        }

                        // Sub-stepped damped spring for crouch/stand posture blend.
                        let target_crouch = if wants_crouch { 1.0 } else { 0.0 };
                        let (omega, zeta) = if wants_crouch {
                            (CROUCH_DOWN_OMEGA, CROUCH_DOWN_ZETA)
                        } else {
                            (CROUCH_UP_OMEGA, CROUCH_UP_ZETA)
                        };
                        let k = omega * omega;
                        let c = 2.0 * zeta * omega;
                        let substeps = ((dt / MAX_SPRING_STEP_DT).ceil() as usize).clamp(1, 32);
                        let sdt = dt / substeps as f32;
                        for _ in 0..substeps {
                            let accel = -k * (st.ol_crouch_blend - target_crouch) - c * st.ol_crouch_vel;
                            st.ol_crouch_vel += accel * sdt;
                            st.ol_crouch_blend += st.ol_crouch_vel * sdt;
                        }
                        st.ol_crouch_blend = st.ol_crouch_blend.clamp(-0.06, 1.02);
                        if (st.ol_crouch_blend - target_crouch).abs() < 0.0005
                            && st.ol_crouch_vel.abs() < 0.005
                        {
                            st.ol_crouch_blend = target_crouch;
                            st.ol_crouch_vel = 0.0;
                        }
                        let eye_height = EYE_STAND + (EYE_CROUCH - EYE_STAND) * st.ol_crouch_blend;

                        // Vertical jump/gravity arc with ceiling clamp and landing dip.
                        let max_head_y = p.biome.ceiling_height() - CEILING_HEAD_CLEARANCE;
                        let mut landed_now = false;
                        if !st.ol_grounded {
                            st.ol_vy -= GRAVITY * dt;
                            st.ol_foot_y += st.ol_vy * dt;
                            let max_foot_y = (max_head_y - eye_height).max(0.0);
                            if st.ol_foot_y >= max_foot_y {
                                st.ol_foot_y = max_foot_y;
                                if st.ol_vy > 0.0 {
                                    st.ol_vy = 0.0;
                                }
                            }
                            if st.ol_foot_y <= 0.0 {
                                let impact = (-st.ol_vy).max(0.0);
                                st.ol_foot_y = 0.0;
                                st.ol_vy = 0.0;
                                st.ol_grounded = true;
                                st.ol_coyote = COYOTE;
                                if impact > 0.25 {
                                    just_landed_impact = impact;
                                    let dip_impulse = ((impact / LAND_DIP_IMPACT_SCALE) * MAX_LAND_DIP)
                                        .clamp(0.0, MAX_LAND_DIP);
                                    st.ol_land_dip = st.ol_land_dip.max(dip_impulse);
                                    landed_now = true;
                                }
                            }
                        }
                        if !landed_now && st.ol_land_dip > 0.0 {
                            st.ol_land_dip *= (-LAND_DIP_RECOVERY_RATE * dt).exp();
                            if st.ol_land_dip < 0.0005 {
                                st.ol_land_dip = 0.0;
                            }
                        }
                        if !st.ol_grounded && st.ol_coyote > 0.0 {
                            st.ol_coyote = (st.ol_coyote - dt).max(0.0);
                        }
                        if !jump_req && !jumped_now && st.ol_jump_buf > 0.0 {
                            st.ol_jump_buf = (st.ol_jump_buf - dt).max(0.0);
                        }

                        st.loco_grounded = st.ol_grounded;
                        st.loco_crouch_blend = st.ol_crouch_blend;
                        st.loco_land_dip = (st.ol_land_dip / MAX_LAND_DIP).clamp(0.0, 1.0);
                        st.loco_air_factor = if st.ol_grounded {
                            0.0
                        } else {
                            (st.ol_foot_y / 0.35).clamp(0.25, 1.0)
                        };
                        predicted_eye_y = Some(
                            (st.ol_foot_y + eye_height - st.ol_land_dip).clamp(0.45, max_head_y),
                        );
                    }
                }
            }

            // Detect biome transitions during active play and decay transition FX pulse (~0.95s).
            if matches!(st.mode, AppMode::SoloPlaying | AppMode::OnlinePlaying) {
                if let Some(p) = &me {
                    if st.last_biome.is_some() && st.last_biome != Some(p.biome) {
                        st.transition_fx = 1.0;
                        transitioned_biome = Some(p.biome);
                    }
                    st.last_biome = Some(p.biome);
                }
            }
            if st.transition_fx > 0.0 {
                st.transition_fx = (st.transition_fx - dt / 0.95).max(0.0);
            }

            // Subtle dynamic FOV punch smoothed over dt (sprint +5.5, airborne +2.0, crouch -3.5).
            let (is_sprinting, is_grounded, eff_cb) = match (st.mode, &me) {
                (AppMode::SoloPlaying | AppMode::OnlinePlaying, Some(p)) if !p.downed => {
                    (p.sprinting, st.loco_grounded, st.loco_crouch_blend.clamp(0.0, 1.0))
                }
                _ => (false, true, 0.0),
            };
            let target_fov = (st.settings.fov_deg
                + if is_sprinting { 5.5 } else { 0.0 }
                + if !is_grounded { 2.0 } else { 0.0 }
                - eff_cb * 3.5)
                .clamp(55.0, 100.0);
            st.dyn_fov_deg += (target_fov - st.dyn_fov_deg) * (dt * 10.0).min(1.0);

            let eff_crouching = match (st.mode, &me) {
                (AppMode::OnlinePlaying, _) => st.ol_prev_crouching,
                (_, Some(p)) => p.crouching,
                _ => false,
            };

            // Compute camera pose (live orbiting atmospheric Level 0 corridor during menu/lobby!)
            let (cam_x, cam_y, cam_z, yaw, pitch, fl_on, battery, sanity) = match (st.mode, &me) {
                (AppMode::SoloPlaying | AppMode::OnlinePlaying | AppMode::Ended, Some(p)) => {
                    let speed = (p.vx * p.vx + p.vz * p.vz).sqrt();
                    let bob_amp = if eff_crouching {
                        0.024
                    } else if p.sprinting {
                        0.072
                    } else {
                        0.042
                    };
                    let bob_y = if !st.loco_grounded || p.downed {
                        0.0
                    } else if speed > 0.3 {
                        (p.walk_phase * 2.0).sin() * bob_amp
                    } else {
                        (st.menu_time * 1.1).sin() * 0.008
                    };
                    // Subtle camera shake when entity chases closely
                    let shake = if danger > 0.35 {
                        ((st.menu_time * 38.0).sin() * 0.025) * danger
                    } else {
                        0.0
                    };
                    // Smooth interpolation prevents jitter against 20Hz online server snapshots.
                    let lerp_xz = (dt * 16.0).min(1.0);
                    let lerp_y = (dt * 26.0).min(1.0);
                    let target_y = predicted_eye_y.unwrap_or(p.y) + bob_y;
                    st.smoothed_cam_x += (p.x - st.smoothed_cam_x) * lerp_xz;
                    st.smoothed_cam_y += (target_y - st.smoothed_cam_y) * lerp_y;
                    st.smoothed_cam_z += (p.z - st.smoothed_cam_z) * lerp_xz;
                    (
                        st.smoothed_cam_x + shake,
                        st.smoothed_cam_y,
                        st.smoothed_cam_z,
                        st.input.yaw,
                        st.input.pitch,
                        p.flashlight_on && p.battery > 0.5 && !p.downed,
                        p.battery,
                        p.sanity,
                    )
                }
                _ => {
                    // Slow cinematic eerie orbit inside iconic Level 0 spawn corridor.
                    let t = st.menu_time * 0.22;
                    let cx = 8.5 * CELL_SIZE + t.sin() * 2.1;
                    let cz = 8.8 * CELL_SIZE + (t * 0.6).cos() * 1.5;
                    let cy = 1.62 + (t * 1.7).sin() * 0.05;
                    let yaw = (t * 0.45).sin() * 0.65;
                    let pitch = -0.04 + (t * 0.9).cos() * 0.04;
                    (cx, cy, cz, yaw, pitch, true, 100.0, 92.0)
                }
            };

            let collected_vec: Vec<u64> = st.collected_pickups.iter().copied().collect();
            (
                st.mode,
                st.world_seed,
                st.biome_lock,
                st.settings.clone(),
                evs,
                danger,
                me,
                [cam_x, cam_y, cam_z],
                yaw,
                pitch,
                if st.time_sec > 0.0 { st.time_sec } else { st.menu_time },
                sanity,
                fl_on,
                battery,
                st.player_id,
                st.players.clone(),
                st.entities.clone(),
                collected_vec,
                st.flares.clone(),
                st.fuses.clone(),
                st.exit_gates.clone(),
                st.pings.clone(),
                just_jumped,
                just_landed_impact,
                posture_changed,
                transitioned_biome,
                st.transition_fx,
                eff_cb,
                st.loco_air_factor,
                st.loco_land_dip,
                is_grounded,
                eff_crouching,
                st.dyn_fov_deg,
            )
        };

        world_cache.reset(seed, biome_lock);

        // Update procedural horror audio engine (non-blocking).
        if let Ok(mut aud) = audio_engine.try_lock() {
            aud.set_volumes(settings.master_vol, settings.ambience_vol, settings.sfx_vol);
            let tile = world_cache.tile_at_world(cam_eye[0], cam_eye[2]);
            let biome = world_cache.biome_at_world(cam_eye[0], cam_eye[2]);
            let walk_speed = if eff_grounded {
                me_snapshot
                    .as_ref()
                    .map(|p| (p.vx * p.vx + p.vz * p.vz).sqrt())
                    .unwrap_or(0.0)
            } else {
                0.0
            };
            let playing = matches!(mode, AppMode::SoloPlaying | AppMode::OnlinePlaying);
            aud.update_listener(
                cam_eye[0],
                cam_eye[2],
                cam_yaw,
                biome,
                tile,
                sanity,
                danger,
                (time_sec * 11.0).sin() * 0.5 + 0.5,
                walk_speed,
                eff_crouching,
                playing,
            );
            if let Some(new_biome) = transitioned_biome {
                aud.trigger_level_transition(new_biome);
            }
            if just_jumped {
                aud.trigger_jump();
            }
            if just_landed_impact > 0.25 {
                aud.trigger_land(tile, just_landed_impact);
            }
            if let Some(to_crouch) = posture_changed {
                aud.trigger_posture_change(to_crouch);
            }
            for ev in &audio_evs {
                aud.trigger_event(ev, local_player_id);
            }
        }

        if let (Some(ren), Some(egl)) = (&mut renderer, &egl_state) {
            let scene = RenderScene {
                cam_eye,
                cam_yaw,
                cam_pitch,
                time_sec,
                sanity,
                entity_danger: danger,
                flashlight_on,
                battery,
                local_player_id,
                players: &players,
                entities: &entities,
                collected_pickups: &collected_pickups,
                flares: &flares,
                fuses: &fuses,
                exit_gates: &exit_gates,
                pings: &pings,
                draw_local_body: false,
                transition_fx,
                crouch_blend,
                air_factor,
                land_dip,
                suit_skin_id: settings.suit_skin_id,
                footprint_style_id: settings.footprint_style_id,
                extra_pickups: &[],
                extra_props: &[],
            };
            ren.set_quality(settings.quality_level, settings.vhs_fx, dyn_fov_deg);
            ren.render_frame(&mut world_cache, &scene);
            let _ = egl.swap_buffers();
        }

        fps_frames += 1;
        if fps_timer.elapsed() >= Duration::from_secs(1) {
            if let Ok(mut st) = state.lock() {
                st.fps = fps_frames;
            }
            fps_frames = 0;
            fps_timer = Instant::now();
        }
    }
}

fn parse_biome_lock(v: i32) -> Option<BiomeId> {
    if v >= 0 && v < BiomeId::ALL.len() as i32 {
        Some(BiomeId::from_u8(v as u8))
    } else {
        None
    }
}

fn parse_mode(v: i32) -> GameMode {
    if v == 1 {
        GameMode::EscapeFuses
    } else {
        GameMode::Endless
    }
}

fn parse_difficulty(v: i32) -> Difficulty {
    match v {
        0 => Difficulty::Explorer,
        2 => Difficulty::Nightmare,
        _ => Difficulty::Normal,
    }
}

// =========================================================================
// JNI Entry Points matching JNI_CONTRACT.md (`com.liminal.backrooms.NativeBridge`)
// =========================================================================

#[cfg(target_os = "android")]
fn read_jstring(env: &mut jni::EnvUnowned<'_>, s: &jni::objects::JString<'_>) -> Option<String> {
    env.with_env(|env| s.try_to_string(env).map(Some))
        .resolve::<jni::errors::LogErrorAndDefault>()
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeOnSurfaceCreated<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    surface: jni::objects::JObject<'local>,
) {
    let raw_env = env
        .with_env(|env| Ok::<_, jni::errors::Error>(env.get_raw()))
        .resolve::<jni::errors::LogErrorAndDefault>();
    if raw_env.is_null() {
        return;
    }
    let win = unsafe {
        ANativeWindow_fromSurface(raw_env as *mut c_void, surface.as_raw() as *mut c_void)
    };
    if !win.is_null() {
        let _ = engine().render_tx.send(RenderCmd::SurfaceCreated(win));
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeOnSurfaceChanged<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    width: jni::sys::jint,
    height: jni::sys::jint,
) {
    let _ = engine().render_tx.send(RenderCmd::SurfaceChanged(width, height));
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeOnSurfaceDestroyed<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
) {
    let _ = engine().render_tx.send(RenderCmd::SurfaceDestroyed);
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeOnResume<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
) {
    let e = engine();
    let _ = e.render_tx.send(RenderCmd::Resume);
    if let Ok(aud) = e.audio.lock() {
        if let Some(a) = aud.as_ref() {
            a.resume();
        }
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeOnPause<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
) {
    let e = engine();
    let _ = e.render_tx.send(RenderCmd::Pause);
    if let Ok(aud) = e.audio.lock() {
        if let Some(a) = aud.as_ref() {
            a.pause();
        }
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeOnDestroy<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
) {
    let e = engine();
    if let Ok(mut n) = e.net.lock() {
        if let Some(client) = n.take() {
            client.stop();
        }
    }
    let _ = e.render_tx.send(RenderCmd::Shutdown);
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeStartSolo<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    player_name: jni::objects::JString<'local>,
    color_idx: jni::sys::jint,
    mode_idx: jni::sys::jint,
    difficulty_idx: jni::sys::jint,
    seed: jni::sys::jlong,
    biome_lock: jni::sys::jint,
) {
    let name: String = read_jstring(&mut env, &player_name).unwrap_or_else(|| "Gezgin".into());
    let e = engine();
    if let Ok(mut n) = e.net.lock() {
        if let Some(client) = n.take() {
            client.stop();
        }
    }
    if let Ok(mut st) = e.state.lock() {
        st.clear_match_state();
        st.player_name = name;
        st.player_color = HazmatColor::from_u8(color_idx.max(0) as u8);
        st.match_mode = parse_mode(mode_idx);
        st.match_difficulty = parse_difficulty(difficulty_idx);
        st.world_seed = if seed == 0 { 4815162342 } else { seed as u64 };
        st.biome_lock = parse_biome_lock(biome_lock);
        st.room = None;
        st.connected = false;
        st.mode = AppMode::SoloPlaying;
        st.solo_reset_requested = true;
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeConnectOnline<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    server_url: jni::objects::JString<'local>,
    player_name: jni::objects::JString<'local>,
    color_idx: jni::sys::jint,
) {
    let url: String = read_jstring(&mut env, &server_url)
        .unwrap_or_else(|| "wss://backrooms.eaquel.blahaj.tr/ws".into());
    let name: String = read_jstring(&mut env, &player_name).unwrap_or_else(|| "Gezgin".into());
    let color = HazmatColor::from_u8(color_idx.max(0) as u8);

    let e = engine();
    if let Ok(mut n) = e.net.lock() {
        if let Some(old) = n.take() {
            old.stop();
        }
        if let Ok(mut st) = e.state.lock() {
            st.player_name = name.clone();
            st.player_color = color;
            st.room = None;
            st.rooms.clear();
            st.mode = AppMode::Connecting;
            st.error_msg.clear();
        }
        *n = Some(NetClient::spawn(url, name, color, e.state.clone()));
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeDisconnectOnline<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
) {
    let e = engine();
    if let Ok(mut n) = e.net.lock() {
        if let Some(old) = n.take() {
            old.stop();
        }
    }
    if let Ok(mut st) = e.state.lock() {
        st.connected = false;
        st.room = None;
        st.rooms.clear();
        st.clear_match_state();
        st.mode = AppMode::Menu;
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeReturnToMenu<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
) {
    let e = engine();
    if let Ok(mut n) = e.net.lock() {
        if let Some(old) = n.take() {
            old.stop();
        }
    }
    if let Ok(mut st) = e.state.lock() {
        st.connected = false;
        st.room = None;
        st.clear_match_state();
        st.mode = AppMode::Menu;
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeSendClientJson<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    json: jni::objects::JString<'local>,
) {
    let Some(s) = read_jstring(&mut env, &json) else {
        return;
    };
    // Special local UI hook: dismiss active note modal via {"type":"DismissNote"}
    if s.contains("DismissNote") {
        if let Ok(mut st) = engine().state.lock() {
            st.active_note_id = -1;
        }
        return;
    }
    let Ok(msg) = serde_json::from_str::<ClientMsg>(&s) else {
        return;
    };
    if let Ok(mut aud) = engine().audio_engine.try_lock() {
        aud.trigger_ui_click();
    }
    if let Ok(n) = engine().net.lock() {
        if let Some(client) = n.as_ref() {
            client.send(msg);
        }
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeSetMoveInput<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    move_x: jni::sys::jfloat,
    move_z: jni::sys::jfloat,
    sprint: jni::sys::jboolean,
    crouch: jni::sys::jboolean,
    interact_held: jni::sys::jboolean,
) {
    if let Ok(mut st) = engine().state.lock() {
        st.input.move_x = move_x.clamp(-1.0, 1.0);
        st.input.move_z = move_z.clamp(-1.0, 1.0);
        st.input.sprint = sprint;
        st.input.crouch = crouch;
        st.input.interact_held = interact_held;
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeAddLookDelta<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    delta_yaw_rad: jni::sys::jfloat,
    delta_pitch_rad: jni::sys::jfloat,
) {
    if let Ok(mut st) = engine().state.lock() {
        st.input.yaw += delta_yaw_rad;
        st.input.pitch = (st.input.pitch + delta_pitch_rad).clamp(-1.35, 1.35);
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeTriggerAction<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    action_code: jni::sys::jint,
) {
    if let Ok(mut st) = engine().state.lock() {
        match action_code {
            1 => st.input.toggle_flashlight = true,
            2 => st.input.drop_flare = true,
            3 => st.input.use_almond = true,
            4 => st.input.quick_ping = Some(QuickPingKind::Danger),
            5 => st.input.quick_ping = Some(QuickPingKind::Item),
            6 => st.input.quick_ping = Some(QuickPingKind::Here),
            7 => st.input.quick_ping = Some(QuickPingKind::GroupUp),
            8 => st.input.quick_ping = Some(QuickPingKind::Exit),
            9 => {
                st.input.jump_requested = true;
                st.input.crouch = false;
            }
            _ => {}
        }
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeApplySettings<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    quality_level: jni::sys::jint,
    vhs_fx_enabled: jni::sys::jboolean,
    fov_deg: jni::sys::jfloat,
    master_vol: jni::sys::jfloat,
    ambience_vol: jni::sys::jfloat,
    sfx_vol: jni::sys::jfloat,
    invert_y: jni::sys::jboolean,
    touch_sens: jni::sys::jfloat,
) {
    let e = engine();
    if let Ok(mut st) = e.state.lock() {
        st.settings.quality_level = quality_level.clamp(0, 3);
        st.settings.vhs_fx = vhs_fx_enabled;
        st.settings.fov_deg = fov_deg.clamp(60.0, 95.0);
        st.settings.master_vol = master_vol.clamp(0.0, 1.0);
        st.settings.ambience_vol = ambience_vol.clamp(0.0, 1.0);
        st.settings.sfx_vol = sfx_vol.clamp(0.0, 1.0);
        st.settings.invert_y = invert_y;
        st.settings.touch_sens = touch_sens.clamp(0.3, 3.0);
    }
    if let Ok(mut aud) = e.audio_engine.try_lock() {
        aud.set_volumes(master_vol, ambience_vol, sfx_vol);
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativeApplyCosmetics<'local>(
    _env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    suit_skin_id: jni::sys::jint,
    footprint_style_id: jni::sys::jint,
) {
    if let Ok(mut st) = engine().state.lock() {
        st.settings.suit_skin_id = suit_skin_id.clamp(0, 7) as u32;
        st.settings.footprint_style_id = footprint_style_id.clamp(0, 5) as u32;
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_liminal_backrooms_NativeBridge_nativePollStateJson<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
) -> jni::sys::jstring {
    let e = engine();
    let json = match (e.state.lock(), e.world_for_ui.lock()) {
        (Ok(st), Ok(mut wc)) => {
            wc.reset(st.world_seed, st.biome_lock);
            st.build_ui_json(&mut wc)
        }
        _ => "{\"mode\":\"menu\"}".to_string(),
    };
    env.with_env(|env| env.new_string(json).map(|s| s.into_raw()))
        .resolve::<jni::errors::LogErrorAndDefault>()
}
