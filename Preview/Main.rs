//! Headless Linux Mesa EGL (GLES 3.0) visual verification harness for BACKROOMS: LIMINAL v3.0.0.
//! Renders ALL 25 Backrooms levels + 3 showcase shots (28 × 1280×720 PNGs) into
//! /home/antigravity/backrooms-liminal/previews/.

use backrooms_core::proto::{
    EntityAiState, EntityKind, EntityState, ExitGateState, FlareState, FuseState, HazmatColor,
    PingMarker, PlayerState, QuickPingKind,
};
use backrooms_core::world::{
    BiomeId, ChunkCoord, PickupSpawn, PropKind, PropSpec, SpawnItemKind, TileType, WorldCache,
    CELL_SIZE,
};
use backrooms_renderer::{RenderScene, Renderer};
use std::ffi::{c_char, c_int, c_void, CString};
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::Path;
use std::ptr;

const WIDTH: i32 = 1280;
const HEIGHT: i32 = 720;

const RTLD_LAZY: c_int = 1;
const RTLD_GLOBAL: c_int = 0x100;

const EGL_NONE: c_int = 0x3038;
const EGL_RED_SIZE: c_int = 0x3024;
const EGL_GREEN_SIZE: c_int = 0x3023;
const EGL_BLUE_SIZE: c_int = 0x3022;
const EGL_ALPHA_SIZE: c_int = 0x3021;
const EGL_DEPTH_SIZE: c_int = 0x3025;
const EGL_RENDERABLE_TYPE: c_int = 0x3040;
const EGL_SURFACE_TYPE: c_int = 0x3033;
const EGL_PBUFFER_BIT: c_int = 0x0001;
const EGL_OPENGL_ES3_BIT: c_int = 0x0040;
const EGL_OPENGL_ES_API: u32 = 0x30A0;
const EGL_CONTEXT_CLIENT_VERSION: c_int = 0x3098;
const EGL_WIDTH: c_int = 0x3057;
const EGL_HEIGHT: c_int = 0x3056;
const EGL_DEFAULT_DISPLAY: *mut c_void = ptr::null_mut();

type EglDisplay = *mut c_void;
type EglConfig = *mut c_void;
type EglContext = *mut c_void;
type EglSurface = *mut c_void;

unsafe extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

struct EglSession {
    lib_egl: *mut c_void,
    lib_gles: *mut c_void,
    display: EglDisplay,
    context: EglContext,
    surface: EglSurface,
    egl_get_proc: unsafe extern "C" fn(*const c_char) -> *const c_void,
    egl_destroy_surface: unsafe extern "C" fn(EglDisplay, EglSurface) -> u32,
    egl_destroy_context: unsafe extern "C" fn(EglDisplay, EglContext) -> u32,
    egl_terminate: unsafe extern "C" fn(EglDisplay) -> u32,
    egl_make_current: unsafe extern "C" fn(EglDisplay, EglSurface, EglSurface, EglContext) -> u32,
}

unsafe fn load_sym<T: Copy>(lib: *mut c_void, name: &str) -> Result<T, String> {
    let cs = CString::new(name).unwrap();
    let ptr = unsafe { dlsym(lib, cs.as_ptr()) };
    if ptr.is_null() {
        return Err(format!("missing symbol {name}"));
    }
    Ok(unsafe { *(&ptr as *const *mut c_void as *const T) })
}

impl EglSession {
    unsafe fn init(width: i32, height: i32) -> Result<Self, String> {
        unsafe {
            let egl_name = CString::new("libEGL.so.1").unwrap();
            let lib_egl = dlopen(egl_name.as_ptr(), RTLD_LAZY | RTLD_GLOBAL);
            if lib_egl.is_null() {
                return Err("failed to dlopen libEGL.so.1".to_string());
            }
            let gles_name = CString::new("libGLESv2.so.2").unwrap();
            let lib_gles = dlopen(gles_name.as_ptr(), RTLD_LAZY | RTLD_GLOBAL);
            if lib_gles.is_null() {
                dlclose(lib_egl);
                return Err("failed to dlopen libGLESv2.so.2".to_string());
            }

            let egl_get_display: unsafe extern "C" fn(*mut c_void) -> EglDisplay =
                load_sym(lib_egl, "eglGetDisplay")?;
            let egl_initialize: unsafe extern "C" fn(EglDisplay, *mut c_int, *mut c_int) -> u32 =
                load_sym(lib_egl, "eglInitialize")?;
            let egl_bind_api: unsafe extern "C" fn(u32) -> u32 = load_sym(lib_egl, "eglBindAPI")?;
            let egl_choose_config: unsafe extern "C" fn(
                EglDisplay,
                *const c_int,
                *mut EglConfig,
                c_int,
                *mut c_int,
            ) -> u32 = load_sym(lib_egl, "eglChooseConfig")?;
            let egl_create_pbuffer: unsafe extern "C" fn(
                EglDisplay,
                EglConfig,
                *const c_int,
            ) -> EglSurface = load_sym(lib_egl, "eglCreatePbufferSurface")?;
            let egl_create_context: unsafe extern "C" fn(
                EglDisplay,
                EglConfig,
                EglContext,
                *const c_int,
            ) -> EglContext = load_sym(lib_egl, "eglCreateContext")?;
            let egl_make_current: unsafe extern "C" fn(
                EglDisplay,
                EglSurface,
                EglSurface,
                EglContext,
            ) -> u32 = load_sym(lib_egl, "eglMakeCurrent")?;
            let egl_get_proc: unsafe extern "C" fn(*const c_char) -> *const c_void =
                load_sym(lib_egl, "eglGetProcAddress")?;
            let egl_destroy_surface: unsafe extern "C" fn(EglDisplay, EglSurface) -> u32 =
                load_sym(lib_egl, "eglDestroySurface")?;
            let egl_destroy_context: unsafe extern "C" fn(EglDisplay, EglContext) -> u32 =
                load_sym(lib_egl, "eglDestroyContext")?;
            let egl_terminate: unsafe extern "C" fn(EglDisplay) -> u32 =
                load_sym(lib_egl, "eglTerminate")?;
            let egl_get_error: unsafe extern "C" fn() -> c_int = load_sym(lib_egl, "eglGetError")?;

            // Prefer surfaceless Mesa platform display when headless, else default display.
            let mut display = ptr::null_mut();
            if let Ok(egl_get_platform_display) = load_sym::<
                unsafe extern "C" fn(u32, *mut c_void, *const isize) -> EglDisplay,
            >(lib_egl, "eglGetPlatformDisplay")
            {
                const EGL_PLATFORM_SURFACELESS_MESA: u32 = 0x31DD;
                display = egl_get_platform_display(
                    EGL_PLATFORM_SURFACELESS_MESA,
                    ptr::null_mut(),
                    ptr::null(),
                );
            }
            if display.is_null() {
                display = egl_get_display(EGL_DEFAULT_DISPLAY);
            }
            if display.is_null() {
                return Err(format!("eglGetDisplay failed (0x{:x})", egl_get_error()));
            }

            let mut major = 0;
            let mut minor = 0;
            if egl_initialize(display, &mut major, &mut minor) == 0 {
                return Err(format!("eglInitialize failed (0x{:x})", egl_get_error()));
            }
            println!("EGL initialized: {major}.{minor}");

            if egl_bind_api(EGL_OPENGL_ES_API) == 0 {
                return Err(format!("eglBindAPI failed (0x{:x})", egl_get_error()));
            }

            let attribs = [
                EGL_SURFACE_TYPE,
                EGL_PBUFFER_BIT,
                EGL_RENDERABLE_TYPE,
                EGL_OPENGL_ES3_BIT,
                EGL_RED_SIZE,
                8,
                EGL_GREEN_SIZE,
                8,
                EGL_BLUE_SIZE,
                8,
                EGL_ALPHA_SIZE,
                8,
                EGL_DEPTH_SIZE,
                24,
                EGL_NONE,
            ];
            let mut config: EglConfig = ptr::null_mut();
            let mut num_configs = 0;
            if egl_choose_config(display, attribs.as_ptr(), &mut config, 1, &mut num_configs) == 0
                || num_configs < 1
            {
                return Err(format!("eglChooseConfig failed (0x{:x})", egl_get_error()));
            }

            let pb_attribs = [EGL_WIDTH, width, EGL_HEIGHT, height, EGL_NONE];
            let surface = egl_create_pbuffer(display, config, pb_attribs.as_ptr());
            if surface.is_null() {
                return Err(format!("eglCreatePbufferSurface failed (0x{:x})", egl_get_error()));
            }

            let ctx_attribs = [EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE];
            let context =
                egl_create_context(display, config, ptr::null_mut(), ctx_attribs.as_ptr());
            if context.is_null() {
                return Err(format!("eglCreateContext ES3 failed (0x{:x})", egl_get_error()));
            }

            if egl_make_current(display, surface, surface, context) == 0 {
                return Err(format!("eglMakeCurrent failed (0x{:x})", egl_get_error()));
            }

            Ok(Self {
                lib_egl,
                lib_gles,
                display,
                context,
                surface,
                egl_get_proc,
                egl_destroy_surface,
                egl_destroy_context,
                egl_terminate,
                egl_make_current,
            })
        }
    }

    fn proc_addr(&self, name: &str) -> *const c_void {
        let cs = CString::new(name).unwrap();
        let p = unsafe { (self.egl_get_proc)(cs.as_ptr()) };
        if !p.is_null() {
            return p;
        }
        unsafe { dlsym(self.lib_gles, cs.as_ptr()) }
    }
}

impl Drop for EglSession {
    fn drop(&mut self) {
        unsafe {
            (self.egl_make_current)(
                self.display,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            (self.egl_destroy_context)(self.display, self.context);
            (self.egl_destroy_surface)(self.display, self.surface);
            (self.egl_terminate)(self.display);
            dlclose(self.lib_gles);
            dlclose(self.lib_egl);
        }
    }
}

fn save_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let ref mut w = BufWriter::new(file);
    let mut enc = png::Encoder::new(w, width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| format!("png header: {e}"))?;
    writer.write_image_data(rgba).map_err(|e| format!("png write: {e}"))
}

fn image_stats(rgba: &[u8]) -> (f32, f32, f32, f32, f32) {
    let pixels = (rgba.len() / 4).max(1) as f64;
    let mut sr = 0.0f64;
    let mut sg = 0.0f64;
    let mut sb = 0.0f64;
    let mut non_black = 0usize;
    let mut lum_sum = 0.0f64;
    let mut lum_sq = 0.0f64;
    for chunk in rgba.chunks_exact(4) {
        let r = chunk[0] as f64;
        let g = chunk[1] as f64;
        let b = chunk[2] as f64;
        sr += r;
        sg += g;
        sb += b;
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        lum_sum += lum;
        lum_sq += lum * lum;
        if r + g + b > 12.0 {
            non_black += 1;
        }
    }
    let mr = sr / pixels;
    let mg = sg / pixels;
    let mb = sb / pixels;
    let ml = lum_sum / pixels;
    let var = (lum_sq / pixels - ml * ml).max(0.0);
    (
        mr as f32,
        mg as f32,
        mb as f32,
        var.sqrt() as f32,
        (non_black as f64 / pixels * 100.0) as f32,
    )
}

/// Find a guaranteed open walkable spot and unobstructed forward sightline inside chunk `(cx, cz)`.
/// Returns `(cam_pos_xz, forward_dir_xz, yaw, corridor_cells)`.
fn find_open_spot(
    world: &mut WorldCache,
    cx: i32,
    cz: i32,
    eye_y: f32,
    prefer_water: bool,
) -> ([f32; 3], [f32; 2], f32, i32) {
    let chunk = world.get_or_generate(ChunkCoord { cx, cz }).clone();
    let ok = |t: TileType| {
        if prefer_water {
            t == TileType::ShallowWater
        } else {
            !t.is_solid()
        }
    };
    let mut best = (8i32, 10i32, 0i32, -1i32, 0.0f32, -1i32);
    for lz in 2..14 {
        for lx in 2..14 {
            if !ok(chunk.tile(lx, lz)) {
                continue;
            }
            for &(dx, dz, yaw) in &[
                (0i32, -1i32, 0.0f32),
                (1, 0, std::f32::consts::FRAC_PI_2),
                (0, 1, std::f32::consts::PI),
                (-1, 0, -std::f32::consts::FRAC_PI_2),
            ] {
                let mut dist = 0i32;
                for s in 1..12 {
                    let nx = lx + dx * s;
                    let nz = lz + dz * s;
                    if nx < 1 || nz < 1 || nx >= 15 || nz >= 15 || !ok(chunk.tile(nx, nz)) {
                        break;
                    }
                    dist = s;
                }
                // Bonus for open neighbors perpendicular to view so props/characters have breathing room.
                let mut open_side = 0i32;
                if !chunk.tile(lx - dz, lz + dx).is_solid() {
                    open_side += 1;
                }
                if !chunk.tile(lx + dz, lz - dx).is_solid() {
                    open_side += 1;
                }
                let score = dist * 4 + open_side;
                if score > best.5 {
                    best = (lx, lz, dx, dz, yaw, score);
                }
            }
        }
    }
    let (wx, wz) = chunk.cell_center(best.0, best.1);
    let dist_cells = best.5 / 4;
    let dir = [best.2 as f32, best.3 as f32];
    if world.collides_circle(wx, wz, 0.55) {
        let (dx, dz) = world.spawn_point(0);
        return ([dx, eye_y, dz], [0.0, -1.0], 0.0, dist_cells.max(1));
    }
    ([wx, eye_y, wz], dir, best.4, dist_cells.max(1))
}

/// Find a safe walkable world coordinate near `(tx, tz)` by nudging around if blocked.
fn safe_point(world: &mut WorldCache, tx: f32, tz: f32) -> (f32, f32) {
    if !world.collides_circle(tx, tz, 0.45) {
        return (tx, tz);
    }
    for r in 1..=6 {
        let rf = r as f32 * 0.65;
        for &(ox, oz) in &[
            (rf, 0.0),
            (-rf, 0.0),
            (0.0, rf),
            (0.0, -rf),
            (rf, rf),
            (-rf, rf),
            (rf, -rf),
            (-rf, -rf),
        ] {
            if !world.collides_circle(tx + ox, tz + oz, 0.45) {
                return (tx + ox, tz + oz);
            }
        }
    }
    world.spawn_point(0)
}

fn yaw_toward(from: [f32; 3], to_x: f32, to_z: f32) -> f32 {
    let dx = to_x - from[0];
    let dz = to_z - from[2];
    dx.atan2(-dz)
}

fn make_player(
    id: u32,
    name: &str,
    color: HazmatColor,
    pos: [f32; 3],
    yaw: f32,
    pitch: f32,
    speed_z: f32,
    sprinting: bool,
    crouching: bool,
    walk_phase: f32,
    biome: BiomeId,
) -> PlayerState {
    PlayerState {
        id,
        name: name.to_string(),
        color,
        x: pos[0],
        y: pos[1],
        z: pos[2],
        yaw,
        pitch,
        vx: yaw.sin() * speed_z,
        vz: -yaw.cos() * speed_z,
        sprinting,
        crouching,
        flashlight_on: true,
        battery: 88.0,
        stamina: 90.0,
        sanity: 82.0,
        health: 100.0,
        downed: false,
        revive_progress: 0.0,
        glowsticks: 3,
        almond_waters: 1,
        notes_found: 1,
        distance_m: 18.0,
        ping_ms: 24,
        walk_phase,
        biome,
    }
}

fn make_entity(
    id: u32,
    kind: EntityKind,
    x: f32,
    z: f32,
    look_from: [f32; 3],
    state: EntityAiState,
    twitch: f32,
) -> EntityState {
    EntityState {
        id,
        kind,
        x,
        y: 0.0,
        z,
        yaw: yaw_toward([x, 0.0, z], look_from[0], look_from[2]),
        state,
        twitch,
        target_player: if kind == EntityKind::PlushDino {
            None
        } else {
            Some(1)
        },
    }
}

fn right_of(dir: [f32; 2]) -> [f32; 2] {
    [-dir[1], dir[0]]
}

fn main() {
    let out_dir = Path::new("/home/antigravity/backrooms-liminal/previews");
    fs::create_dir_all(out_dir).expect("create previews dir");

    // Clean stale PNGs so no old 01..14 duplicates remain.
    if let Ok(entries) = fs::read_dir(out_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("png") {
                let _ = fs::remove_file(p);
            }
        }
    }

    let egl = unsafe { EglSession::init(WIDTH, HEIGHT) }.expect("EGL init failed");
    let mut renderer = unsafe { Renderer::new(|s| egl.proc_addr(s), WIDTH, HEIGHT) }
        .expect("Renderer init failed");
    renderer.set_quality(3, true, 74.0);

    let seed = 4815162342u64;
    let mut stats_rows: Vec<(String, f32, f32, f32, f32, f32)> = Vec::with_capacity(28);

    // -------------------------------------------------------------------------
    // 01: Level 0 Lobby — Hazmat Teammate + Bacteria + Clear Almond Water Bottle
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed, Some(BiomeId::Level0Lobby), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.62, false);
        let r = right_of(dir);
        let (tx, tz) = safe_point(&mut world, eye[0] + dir[0] * 4.4 - r[0] * 1.15, eye[2] + dir[1] * 4.4 - r[1] * 1.15);
        let (bx, bz) = safe_point(&mut world, eye[0] + dir[0] * 7.8 + r[0] * 0.45, eye[2] + dir[1] * 7.8 + r[1] * 0.45);
        let (ax, az) = safe_point(&mut world, eye[0] + dir[0] * 2.0 + r[0] * 0.72, eye[2] + dir[1] * 2.0 + r[1] * 0.72);
        let players = vec![make_player(
            2,
            "Kaan",
            HazmatColor::SafetyOrange,
            [tx, 1.66, tz],
            yaw_toward([tx, 1.66, tz], bx, bz),
            0.05,
            2.1,
            false,
            false,
            1.1,
            BiomeId::Level0Lobby,
        )];
        let entities = vec![make_entity(1, EntityKind::Bacteria, bx, bz, eye, EntityAiState::Chase, 0.72)];
        let flares = vec![FlareState {
            id: 1,
            x: eye[0] + dir[0] * 3.8 - r[0] * 1.9,
            y: 0.0,
            z: eye[2] + dir[1] * 3.8 - r[1] * 1.9,
            color: [0.18, 1.0, 0.46],
            life_left: 42.0,
        }];
        let extra_pickups = vec![PickupSpawn {
            id: 31, // id % 4 != 0 (Hero Almond Water) & id % 31 == 0
            kind: SpawnItemKind::AlmondWater,
            x: ax,
            z: az,
            note_id: 0,
        }];
        // Align AlmondLabel (+Z at spin=0) cleanly toward camera at eye looking along base_yaw.
        let label_spin_t = (-base_yaw).rem_euclid(std::f32::consts::TAU) / 1.15;
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: -0.05,
            time_sec: label_spin_t,
            sanity: 82.0,
            entity_danger: 0.18,
            flashlight_on: true,
            battery: 90.0,
            local_player_id: 1,
            players: &players,
            entities: &entities,
            flares: &flares,
            extra_pickups: &extra_pickups,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "01_level0_lobby.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 02: Level 1 Habitable Zone — Hound + CC0 Wooden Crates & Steel Shelves
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 11, Some(BiomeId::Level1Habitable), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.62, false);
        let r = right_of(dir);
        let (hx, hz) = safe_point(&mut world, eye[0] + dir[0] * 6.5, eye[2] + dir[1] * 6.5);
        let entities = vec![make_entity(2, EntityKind::Hound, hx, hz, eye, EntityAiState::Chase, 0.42)];
        let extra_props = vec![
            PropSpec {
                kind: PropKind::SupplyCrate,
                x: eye[0] + dir[0] * 4.2 - r[0] * 1.65,
                z: eye[2] + dir[1] * 4.2 - r[1] * 1.65,
                yaw: base_yaw + 0.35,
            },
            PropSpec {
                kind: PropKind::MetalCabinet,
                x: eye[0] + dir[0] * 5.0 + r[0] * 1.75,
                z: eye[2] + dir[1] * 5.0 + r[1] * 1.75,
                yaw: base_yaw - 0.5,
            },
        ];
        let flares = vec![FlareState {
            id: 2,
            x: eye[0] + dir[0] * 4.8 + r[0] * 0.65,
            y: 0.0,
            z: eye[2] + dir[1] * 4.8 + r[1] * 0.65,
            color: [1.0, 0.62, 0.16],
            life_left: 38.0,
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: -0.03,
            time_sec: 2.3,
            sanity: 84.0,
            entity_danger: 0.25,
            flashlight_on: true,
            battery: 90.0,
            entities: &entities,
            flares: &flares,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "02_level1_habitable.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 03: Level 2 Pipe Dreams — Smiler + Overhead Pipes
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 23, Some(BiomeId::Level2PipeDreams), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.56, false);
        let r = right_of(dir);
        let (sx, sz) = safe_point(&mut world, eye[0] + dir[0] * 7.2 + r[0] * 1.15, eye[2] + dir[1] * 7.2 + r[1] * 1.15);
        let entities = vec![make_entity(3, EntityKind::Smiler, sx, sz, eye, EntityAiState::Stalk, 0.30)];
        let extra_props = vec![
            PropSpec {
                kind: PropKind::OverheadPipeX,
                x: eye[0] + dir[0] * 3.5,
                z: eye[2] + dir[1] * 3.5,
                yaw: 0.0,
            },
            PropSpec {
                kind: PropKind::OverheadPipeZ,
                x: eye[0] + dir[0] * 5.8 + r[0] * 0.4,
                z: eye[2] + dir[1] * 5.8 + r[1] * 0.4,
                yaw: 0.0,
            },
        ];
        let flares = vec![FlareState {
            id: 3,
            x: eye[0] + dir[0] * 3.6 - r[0] * 0.55,
            y: 0.0,
            z: eye[2] + dir[1] * 3.6 - r[1] * 0.55,
            color: [1.0, 0.34, 0.10],
            life_left: 26.0,
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.03,
            time_sec: 4.5,
            sanity: 62.0,
            entity_danger: 0.32,
            flashlight_on: true,
            battery: 66.0,
            entities: &entities,
            flares: &flares,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "03_level2_pipedreams.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 04: Level 3 Electrical Station — Brick Walls + Sparks + Fuse Box + Fire Extinguisher
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 31, Some(BiomeId::Level3Electrical), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.62, false);
        let r = right_of(dir);
        let (fx, fz) = safe_point(&mut world, eye[0] + dir[0] * 4.5 - r[0] * 0.85, eye[2] + dir[1] * 4.5 - r[1] * 0.85);
        let fuses = vec![FuseState {
            id: 401,
            sector_x: 0,
            sector_z: 0,
            x: fx,
            z: fz,
            yaw: yaw_toward([fx, 0.0, fz], eye[0], eye[2]),
            activated: false,
        }];
        let extra_props = vec![
            PropSpec {
                kind: PropKind::HazardSign, // Includes CC0 fire_extinguisher!
                x: eye[0] + dir[0] * 4.2 + r[0] * 0.85,
                z: eye[2] + dir[1] * 4.2 + r[1] * 0.85,
                yaw: yaw_toward(
                    [eye[0] + dir[0] * 4.2 + r[0] * 0.85, 0.0, eye[2] + dir[1] * 4.2 + r[1] * 0.85],
                    eye[0],
                    eye[2],
                ),
            },
            PropSpec {
                kind: PropKind::OverheadPipeX,
                x: eye[0] + dir[0] * 3.8,
                z: eye[2] + dir[1] * 3.8,
                yaw: 0.0,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: -0.02,
            time_sec: 2.1,
            sanity: 80.0,
            entity_danger: 0.08,
            flashlight_on: true,
            battery: 88.0,
            fuses: &fuses,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "04_level3_electrical.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 05: Level 4 Abandoned Office — Desks, School Chairs, Trash Cans, CRT/Cassette
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 44, Some(BiomeId::Level4Office), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.62, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::OfficeDesk, // Desk + school_chair + trash_can + cassette_player
                x: eye[0] + dir[0] * 4.0 - r[0] * 1.15,
                z: eye[2] + dir[1] * 4.0 - r[1] * 1.15,
                yaw: base_yaw + 0.28,
            },
            PropSpec {
                kind: PropKind::CrtTerminal, // Table + Television_01 CRT + cassette_player
                x: eye[0] + dir[0] * 4.8 + r[0] * 1.25,
                z: eye[2] + dir[1] * 4.8 + r[1] * 1.25,
                yaw: base_yaw + std::f32::consts::PI - 0.35,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: -0.06,
            time_sec: 1.9,
            sanity: 94.0,
            entity_danger: 0.0,
            flashlight_on: true,
            battery: 94.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "05_level4_office.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 06: Level 5 Terror Hotel — Wallpaper, Red Carpet, Chandelier, Skin-Stealer
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 55, Some(BiomeId::Level5Hotel), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.62, false);
        let (ex, ez) = safe_point(&mut world, eye[0] + dir[0] * 6.8, eye[2] + dir[1] * 6.8);
        let entities = vec![make_entity(6, EntityKind::SkinStealer, ex, ez, eye, EntityAiState::Stalk, 0.16)];
        let extra_props = vec![PropSpec {
            kind: PropKind::Chandelier,
            x: eye[0] + dir[0] * 4.6,
            z: eye[2] + dir[1] * 4.6,
            yaw: 0.0,
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.04,
            time_sec: 3.1,
            sanity: 82.0,
            entity_danger: 0.20,
            flashlight_on: true,
            battery: 92.0,
            entities: &entities,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "06_level5_hotel.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 07: Level 6 Lights Out — Flashlight Cone Carving Through Darkness + Smiler
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 66, Some(BiomeId::Level6LightsOut), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.60, false);
        let (ex, ez) = safe_point(&mut world, eye[0] + dir[0] * 6.2, eye[2] + dir[1] * 6.2);
        let entities = vec![make_entity(7, EntityKind::Smiler, ex, ez, eye, EntityAiState::Stalk, 0.45)];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.01,
            time_sec: 2.8,
            sanity: 55.0,
            entity_danger: 0.36,
            flashlight_on: true,
            battery: 84.0,
            entities: &entities,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "07_level6_lights_out.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 08: Level 7 Thalassophobia — Ocean Slate/Wood Deck + Deep Dark Water
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 77, Some(BiomeId::Level7Thalassophobia), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.72, false);
        let r = right_of(dir);
        let flares = vec![FlareState {
            id: 8,
            x: eye[0] + dir[0] * 4.5 + r[0] * 0.6,
            y: 0.0,
            z: eye[2] + dir[1] * 4.5 + r[1] * 0.6,
            color: [0.35, 0.78, 1.0],
            life_left: 40.0,
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: -0.10,
            time_sec: 4.1,
            sanity: 76.0,
            entity_danger: 0.05,
            flashlight_on: true,
            battery: 90.0,
            flares: &flares,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "08_level7_thalassophobia.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 09: Level 8 Cave System — Dark Cavern Rock + Crimson Vein Trim + Hound
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 88, Some(BiomeId::Level8Caves), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.58, false);
        let r = right_of(dir);
        let (ex, ez) = safe_point(&mut world, eye[0] + dir[0] * 6.0, eye[2] + dir[1] * 6.0);
        let entities = vec![make_entity(9, EntityKind::Hound, ex, ez, eye, EntityAiState::Stalk, 0.35)];
        let flares = vec![FlareState {
            id: 9,
            x: eye[0] + dir[0] * 3.8 - r[0] * 0.7,
            y: 0.0,
            z: eye[2] + dir[1] * 3.8 - r[1] * 0.7,
            color: [1.0, 0.25, 0.16],
            life_left: 35.0,
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: -0.02,
            time_sec: 3.4,
            sanity: 68.0,
            entity_danger: 0.22,
            flashlight_on: true,
            battery: 82.0,
            entities: &entities,
            flares: &flares,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "09_level8_caves.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 10: Level 9 Darkened Suburbs — Clapboard Houses, Street Lamps, Moon Sky, Trash Can
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 91, Some(BiomeId::Level9Suburbs), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.66, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::StreetLamp, // StreetLamp includes CC0 trash_can!
                x: eye[0] + dir[0] * 5.2 - r[0] * 1.9,
                z: eye[2] + dir[1] * 5.2 - r[1] * 1.9,
                yaw: base_yaw,
            },
            PropSpec {
                kind: PropKind::ParkedCar,
                x: eye[0] + dir[0] * 8.4 + r[0] * 2.2,
                z: eye[2] + dir[1] * 8.4 + r[1] * 2.2,
                yaw: base_yaw + 0.15,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.12, // Showcase crescent moon night sky & houses
            time_sec: 2.6,
            sanity: 86.0,
            entity_danger: 0.0,
            flashlight_on: true,
            battery: 90.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "10_level9_suburbs.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 11: Level 10 Field of Wheat — Golden Wheat, Hay Bales, Overcast Daylight Sky
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 101, Some(BiomeId::Level10Wheatfield), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.68, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::HayBale,
                x: eye[0] + dir[0] * 4.5 - r[0] * 1.4,
                z: eye[2] + dir[1] * 4.5 - r[1] * 1.4,
                yaw: 0.4,
            },
            PropSpec {
                kind: PropKind::HayBale,
                x: eye[0] + dir[0] * 7.2 + r[0] * 1.9,
                z: eye[2] + dir[1] * 7.2 + r[1] * 1.9,
                yaw: 1.1,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.08,
            time_sec: 3.3,
            sanity: 100.0,
            entity_danger: 0.0,
            flashlight_on: false,
            battery: 100.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "11_level10_wheatfield.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 12: Level 11 Endless City — Twilight Metropolis Sky, Buildings, Car, Street Lamp
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 111, Some(BiomeId::Level11City), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.72, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::ParkedCar,
                x: eye[0] + dir[0] * 6.0 - r[0] * 1.8,
                z: eye[2] + dir[1] * 6.0 - r[1] * 1.8,
                yaw: base_yaw + 0.08,
            },
            PropSpec {
                kind: PropKind::StreetLamp,
                x: eye[0] + dir[0] * 5.2 + r[0] * 2.0,
                z: eye[2] + dir[1] * 5.2 + r[1] * 2.0,
                yaw: base_yaw,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.14,
            time_sec: 4.8,
            sanity: 98.0,
            entity_danger: 0.0,
            flashlight_on: false,
            battery: 100.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "12_level11_city.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 13: Level 14 Paradise — Starlit Indigo Sky + Crimson Moon + Crimson Trees
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 14, Some(BiomeId::Level14Paradise), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.68, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::CrimsonTree,
                x: eye[0] + dir[0] * 6.5 - r[0] * 2.6,
                z: eye[2] + dir[1] * 6.5 - r[1] * 2.6,
                yaw: 0.3,
            },
            PropSpec {
                kind: PropKind::CrimsonTree,
                x: eye[0] + dir[0] * 8.2 + r[0] * 2.8,
                z: eye[2] + dir[1] * 8.2 + r[1] * 2.8,
                yaw: 1.7,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.18, // Showcase crimson moon open sky dome
            time_sec: 4.2,
            sanity: 72.0,
            entity_danger: 0.04,
            flashlight_on: true,
            battery: 90.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "13_level14_crimson_sky.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 14: Level 18 Memories — Pastel Daycare Wallpaper + Friendly PlushDino
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 18, Some(BiomeId::Level18Memories), 64);
        let (raw_eye, dir, _base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.56, false);
        let r = right_of(dir);
        let (cx, cz) = safe_point(&mut world, raw_eye[0] - r[0] * 0.75 + dir[0] * 0.9, raw_eye[2] - r[1] * 0.75 + dir[1] * 0.9);
        let eye = [cx, 1.52, cz];
        let (ex, ez) = safe_point(&mut world, eye[0] + dir[0] * 3.8, eye[2] + dir[1] * 3.8);
        let entities = vec![make_entity(14, EntityKind::PlushDino, ex, ez, eye, EntityAiState::Patrol, 0.0)];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: yaw_toward(eye, ex, ez),
            cam_pitch: -0.08,
            time_sec: 2.3,
            sanity: 100.0,
            entity_danger: 0.0,
            flashlight_on: false,
            battery: 100.0,
            entities: &entities,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "14_level18_memories.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 15: Level 37 Poolrooms — Turquoise Tiles, Caustics, Pool Ladder, Monobloc Chair
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 41, Some(BiomeId::Poolrooms), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.72, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::PoolLadder, // Alternates iconic white monobloc chair on deck side
                x: eye[0] + dir[0] * 4.8 + r[0] * 1.15,
                z: eye[2] + dir[1] * 4.8 + r[1] * 1.15,
                yaw: base_yaw,
            },
            PropSpec {
                kind: PropKind::PoolLadder,
                x: eye[0] + dir[0] * 7.6 - r[0] * 1.45,
                z: eye[2] + dir[1] * 7.6 - r[1] * 1.45,
                yaw: base_yaw + std::f32::consts::FRAC_PI_2,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: -0.04,
            time_sec: 5.2,
            sanity: 100.0,
            entity_danger: 0.0,
            flashlight_on: false,
            battery: 100.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "15_level37_poolrooms.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 16: Level 52 School Halls — Cinderblock, Lockers, School Chairs, Trash Can
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 52, Some(BiomeId::Level52School), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.62, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::SchoolLocker, // Includes school_chair & metal_trash_can
                x: eye[0] + dir[0] * 4.4 - r[0] * 1.35,
                z: eye[2] + dir[1] * 4.4 - r[1] * 1.35,
                yaw: base_yaw + std::f32::consts::FRAC_PI_2,
            },
            PropSpec {
                kind: PropKind::SchoolLocker,
                x: eye[0] + dir[0] * 6.8 + r[0] * 1.35,
                z: eye[2] + dir[1] * 6.8 + r[1] * 1.35,
                yaw: base_yaw - std::f32::consts::FRAC_PI_2,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: -0.02,
            time_sec: 2.7,
            sanity: 94.0,
            entity_danger: 0.0,
            flashlight_on: true,
            battery: 95.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "16_level52_school.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 17: Level 69 Road Trip — Foggy Highway Asphalt, Parked Car, Storm Sky
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 69, Some(BiomeId::Level69RoadTrip), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.66, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::ParkedCar,
                x: eye[0] + dir[0] * 6.2 + r[0] * 1.35,
                z: eye[2] + dir[1] * 6.2 + r[1] * 1.35,
                yaw: base_yaw - 0.12,
            },
            PropSpec {
                kind: PropKind::StreetLamp,
                x: eye[0] + dir[0] * 8.0 - r[0] * 2.2,
                z: eye[2] + dir[1] * 8.0 - r[1] * 2.2,
                yaw: base_yaw,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.08,
            time_sec: 4.0,
            sanity: 82.0,
            entity_danger: 0.0,
            flashlight_on: true,
            battery: 88.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "17_level69_roadtrip.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 18: Level 94 Motion — Surreal Grassy Dream Hills + Painted Clouds
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 94, Some(BiomeId::Level94Motion), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.72, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::PineTree,
                x: eye[0] + dir[0] * 7.5 - r[0] * 2.8,
                z: eye[2] + dir[1] * 7.5 - r[1] * 2.8,
                yaw: 0.5,
            },
            PropSpec {
                kind: PropKind::HayBale,
                x: eye[0] + dir[0] * 5.6 + r[0] * 2.2,
                z: eye[2] + dir[1] * 5.6 + r[1] * 2.2,
                yaw: 0.9,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.14,
            time_sec: 3.9,
            sanity: 92.0,
            entity_danger: 0.0,
            flashlight_on: false,
            battery: 100.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "18_level94_motion.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 19: Level 97 Lighthouse — Coastal Stone/Brick, Stormy Moon Sky, Haze
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 97, Some(BiomeId::Level97Lighthouse), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.74, false);
        let r = right_of(dir);
        let extra_props = vec![PropSpec {
            kind: PropKind::AngelStatue,
            x: eye[0] + dir[0] * 6.4 + r[0] * 1.4,
            z: eye[2] + dir[1] * 6.4 + r[1] * 1.4,
            yaw: yaw_toward(
                [eye[0] + dir[0] * 6.4 + r[0] * 1.4, 0.0, eye[2] + dir[1] * 6.4 + r[1] * 1.4],
                eye[0],
                eye[2],
            ),
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.12,
            time_sec: 5.5,
            sanity: 84.0,
            entity_danger: 0.0,
            flashlight_on: true,
            battery: 90.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "19_level97_lighthouse.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 20: Level 188 Courtyard — Brutalist Beige Hotel Courtyard Window Facade
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 188, Some(BiomeId::Level188Courtyard), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.66, false);
        let r = right_of(dir);
        let extra_props = vec![PropSpec {
            kind: PropKind::VendingMachine,
            x: eye[0] + dir[0] * 5.6 + r[0] * 1.8,
            z: eye[2] + dir[1] * 5.6 + r[1] * 1.8,
            yaw: base_yaw - 0.6,
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.08, // Tilt up slightly to reveal brutalist courtyard windows
            time_sec: 2.2,
            sanity: 90.0,
            entity_danger: 0.0,
            flashlight_on: false,
            battery: 100.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "20_level188_courtyard.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 21: Level 906 Cygnus Archive — Mahogany Library, Bookshelf, Brass Chandelier
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 906, Some(BiomeId::Level906Archive), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.66, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::Bookshelf,
                x: eye[0] + dir[0] * 4.8 - r[0] * 1.6,
                z: eye[2] + dir[1] * 4.8 - r[1] * 1.6,
                yaw: base_yaw + 0.55,
            },
            PropSpec {
                kind: PropKind::Chandelier,
                x: eye[0] + dir[0] * 4.6,
                z: eye[2] + dir[1] * 4.6,
                yaw: 0.0,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.06,
            time_sec: 5.0,
            sanity: 100.0,
            entity_danger: 0.0,
            flashlight_on: false,
            battery: 100.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "21_level906_archive.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 22: Level Fun =) — Party Wallpaper, Balloons, Party Table w/ Monobloc Chairs, Partygoer
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 67, Some(BiomeId::LevelFun), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.58, false);
        let r = right_of(dir);
        let (ex, ez) = safe_point(&mut world, eye[0] + dir[0] * 6.5, eye[2] + dir[1] * 6.5);
        let entities = vec![make_entity(22, EntityKind::Partygoer, ex, ez, eye, EntityAiState::Stalk, 0.22)];
        let extra_props = vec![
            PropSpec {
                kind: PropKind::PartyTable, // Includes cake + 2 CC0 monobloc chairs!
                x: eye[0] + dir[0] * 4.4 - r[0] * 1.45,
                z: eye[2] + dir[1] * 4.4 - r[1] * 1.45,
                yaw: base_yaw + 0.3,
            },
            PropSpec {
                kind: PropKind::PartyBalloon,
                x: eye[0] + dir[0] * 4.2 + r[0] * 1.55,
                z: eye[2] + dir[1] * 4.2 + r[1] * 1.55,
                yaw: 0.0,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.0,
            time_sec: 3.6,
            sanity: 66.0,
            entity_danger: 0.24,
            flashlight_on: true,
            battery: 85.0,
            entities: &entities,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "22_level_fun.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 23: Level ! ("Run For Your Life!") — Blood-Red Subway Tiles, Gurney, Extinguisher, Chase
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 99, Some(BiomeId::LevelRun), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.56, false);
        let r = right_of(dir);
        let (sx, sz) = safe_point(&mut world, eye[0] + dir[0] * 7.2 + r[0] * 0.4, eye[2] + dir[1] * 7.2 + r[1] * 0.4);
        let (hx, hz) = safe_point(&mut world, eye[0] + dir[0] * 5.6 - r[0] * 0.75, eye[2] + dir[1] * 5.6 - r[1] * 0.75);
        let entities = vec![
            make_entity(23, EntityKind::Smiler, sx, sz, eye, EntityAiState::Chase, 0.7),
            make_entity(24, EntityKind::Hound, hx, hz, eye, EntityAiState::Chase, 0.5),
        ];
        let extra_props = vec![PropSpec {
            kind: PropKind::HospitalGurney, // Includes CC0 fire_extinguisher!
            x: eye[0] + dir[0] * 4.2 + r[0] * 1.35,
            z: eye[2] + dir[1] * 4.2 + r[1] * 1.35,
            yaw: base_yaw + 0.12,
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.02,
            time_sec: 0.35, // Bright emergency red strobe peak!
            sanity: 44.0,
            entity_danger: 0.52,
            flashlight_on: true,
            battery: 68.0,
            entities: &entities,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "23_level_run.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 24: Level The End — Dusty Ivory Library, Bookshelf, CRT Terminal, Security Camera (via Fuse)
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 240, Some(BiomeId::LevelTheEnd), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.64, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::Bookshelf,
                x: eye[0] + dir[0] * 5.2 - r[0] * 1.65,
                z: eye[2] + dir[1] * 5.2 - r[1] * 1.65,
                yaw: base_yaw + 0.45,
            },
            PropSpec {
                kind: PropKind::CrtTerminal,
                x: eye[0] + dir[0] * 4.2 + r[0] * 0.95,
                z: eye[2] + dir[1] * 4.2 + r[1] * 0.95,
                yaw: base_yaw + std::f32::consts::PI - 0.3,
            },
        ];
        // Fuse box objective renders the mounted industrial security camera overhead!
        let (fx, fz) = safe_point(&mut world, eye[0] + dir[0] * 6.8 + r[0] * 2.55, eye[2] + dir[1] * 6.8 + r[1] * 2.55);
        let fuses = vec![FuseState {
            id: 2401,
            sector_x: 0,
            sector_z: 0,
            x: fx,
            z: fz,
            yaw: yaw_toward([fx, 0.0, fz], eye[0], eye[2]) + std::f32::consts::PI,
            activated: true,
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.02,
            time_sec: 3.0,
            sanity: 90.0,
            entity_danger: 0.0,
            flashlight_on: true,
            battery: 92.0,
            fuses: &fuses,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "24_level_the_end.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 25: Level 3999 The True Ending — Neon Purple/Cyan Arcade + Cabinets
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 3999, Some(BiomeId::Level3999Arcade), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.62, false);
        let r = right_of(dir);
        let extra_props = vec![
            PropSpec {
                kind: PropKind::ArcadeCabinet,
                x: eye[0] + dir[0] * 4.2 - r[0] * 1.9,
                z: eye[2] + dir[1] * 4.2 - r[1] * 1.9,
                yaw: base_yaw + std::f32::consts::PI + 0.42,
            },
            PropSpec {
                kind: PropKind::ArcadeCabinet,
                x: eye[0] + dir[0] * 4.6 + r[0] * 1.9,
                z: eye[2] + dir[1] * 4.6 + r[1] * 1.9,
                yaw: base_yaw + std::f32::consts::PI - 0.42,
            },
        ];
        let scene = RenderScene {
            cam_eye: [eye[0] - r[0] * 0.72, eye[1], eye[2] - r[1] * 0.72],
            cam_yaw: base_yaw + 0.08,
            cam_pitch: 0.04,
            time_sec: 6.1,
            sanity: 100.0,
            entity_danger: 0.0,
            flashlight_on: true,
            battery: 100.0,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "25_level3999_arcade.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 26: Hero Items Close-Up Showcase — Almond Water (`AlmondLabel` facing cam!),
    //     CC0 `plastic_thermos`, 9V Copper-Top Battery, Glowstick, VHS LoreNote + Cassette Player
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed, Some(BiomeId::Level0Lobby), 64);
        let (base_pos, _, _, _) = find_open_spot(&mut world, 0, 0, 0.80, false);
        // Aim straight down -Z so local +Z on AlmondLabel (at spin = 0.0, time_sec = 0.0) faces DEAD-ON camera!
        let cx = base_pos[0];
        let cz = base_pos[2];
        let eye = [cx, 0.78, cz + 1.26];
        // Collect any chunk-spawned world pickups nearby so nothing clips the hero staging.
        let collected_pickups: Vec<u64> = world
            .get_or_generate(ChunkCoord { cx: 0, cz: 0 })
            .pickups
            .iter()
            .map(|p| p.id)
            .collect();

        // Using time_sec = 0.0 and ids divisible by 31 aligns labels dead-on; Glowstick uses id=95 for broadside view!
        let extra_pickups = vec![
            // Center Hero: Almond Water Bottle (31 % 4 == 3 != 0, 31 % 31 == 0 -> label faces +Z camera!)
            PickupSpawn {
                id: 31,
                kind: SpawnItemKind::AlmondWater,
                x: cx,
                z: cz + 0.08,
                note_id: 0,
            },
            // Left Hero: Alternating CC0 Poly Haven plastic_thermos (124 % 4 == 0, 124 % 31 == 0)
            PickupSpawn {
                id: 124,
                kind: SpawnItemKind::AlmondWater,
                x: cx - 0.50,
                z: cz + 0.02,
                note_id: 0,
            },
            // Mid-Left: 9V Copper-Top Alkaline Battery (62 % 31 == 0)
            PickupSpawn {
                id: 62,
                kind: SpawnItemKind::Battery,
                x: cx - 0.25,
                z: cz + 0.24,
                note_id: 0,
            },
            // Mid-Right: Tactical Chemical Glowstick (95 % 31 == 2 -> broadside diagonal across floor!)
            PickupSpawn {
                id: 95,
                kind: SpawnItemKind::Glowstick,
                x: cx + 0.27,
                z: cz + 0.26,
                note_id: 0,
            },
            // Right Hero: VHS LoreNote Folio + CC0 cassette_player (155 % 31 == 0)
            PickupSpawn {
                id: 155,
                kind: SpawnItemKind::LoreNote,
                x: cx + 0.64,
                z: cz - 0.04,
                note_id: 2,
            },
        ];
        // Subtle flanking CC0 accents behind the hero lineup.
        let extra_props = vec![
            PropSpec {
                kind: PropKind::SupplyCrate,
                x: cx - 1.52,
                z: cz - 1.55,
                yaw: 0.36,
            },
            PropSpec {
                kind: PropKind::HazardSign, // Includes CC0 fire_extinguisher!
                x: cx + 1.08,
                z: cz - 1.65,
                yaw: -0.25,
            },
        ];
        // Place warm fill flare behind camera lens so it lights the hero lineup without entering frame.
        let flares = vec![FlareState {
            id: 26,
            x: cx + 0.35,
            y: 0.0,
            z: cz + 2.25,
            color: [1.0, 0.94, 0.80],
            life_left: 50.0,
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: 0.0,
            cam_pitch: -0.34,
            time_sec: 0.0,
            sanity: 100.0,
            entity_danger: 0.0,
            flashlight_on: true,
            battery: 100.0,
            collected_pickups: &collected_pickups,
            flares: &flares,
            extra_pickups: &extra_pickups,
            extra_props: &extra_props,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "26_items_almond_water.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 27: Squad Locomotion Showcase in Level 1 — Sprinting, Crouching, Mid-Jump Airborne
    //     + Exit Elevator + Security Camera + Fuse Box behind them!
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 19, Some(BiomeId::Level1Habitable), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.54, false);
        let r = right_of(dir);
        let (gx, gz) = safe_point(&mut world, eye[0] + dir[0] * 7.8, eye[2] + dir[1] * 7.8);
        let (fx, fz) = safe_point(&mut world, eye[0] + dir[0] * 6.4 + r[0] * 2.55, eye[2] + dir[1] * 6.4 + r[1] * 2.55);

        let (p_sprint_x, p_sprint_z) = safe_point(&mut world, eye[0] + dir[0] * 4.4 - r[0] * 1.75, eye[2] + dir[1] * 4.4 - r[1] * 1.75);
        let (p_crouch_x, p_crouch_z) = safe_point(&mut world, eye[0] + dir[0] * 4.1 - r[0] * 0.45, eye[2] + dir[1] * 4.1 - r[1] * 0.45);
        let (p_jump_x, p_jump_z) = safe_point(&mut world, eye[0] + dir[0] * 4.2 + r[0] * 0.85, eye[2] + dir[1] * 4.2 + r[1] * 0.85);

        let face_cam = |x: f32, z: f32| yaw_toward([x, 0.0, z], eye[0], eye[2]) + 0.35;
        let players = vec![
            // Standing / Sprinting
            make_player(
                2,
                "Efe",
                HazmatColor::HazardYellow,
                [p_sprint_x, 1.66, p_sprint_z],
                face_cam(p_sprint_x, p_sprint_z),
                0.04,
                6.2,
                true,
                false,
                1.2,
                BiomeId::Level1Habitable,
            ),
            // Crouching
            make_player(
                3,
                "Deniz",
                HazmatColor::SafetyOrange,
                [p_crouch_x, 1.02, p_crouch_z],
                face_cam(p_crouch_x, p_crouch_z),
                0.08,
                1.9,
                false,
                true,
                0.7,
                BiomeId::Level1Habitable,
            ),
            // Mid-Jump Airborne (id == local_player_id so draw_hazmat_player_ex receives air_factor=1.0!)
            make_player(
                1,
                "Kaan",
                HazmatColor::DeepTeal,
                [p_jump_x, 2.35, p_jump_z],
                yaw_toward([p_jump_x, 0.0, p_jump_z], eye[0], eye[2]) - 0.32,
                -0.06,
                3.2,
                false,
                false,
                2.0,
                BiomeId::Level1Habitable,
            ),
        ];
        let exit_gates = vec![ExitGateState {
            id: 277,
            sector_x: 0,
            sector_z: 0,
            x: gx,
            z: gz,
            yaw: yaw_toward([gx, 0.0, gz], eye[0], eye[2]) + std::f32::consts::PI,
            fuses_active: 3,
            fuses_required: 3,
            open: true,
        }];
        let fuses = vec![FuseState {
            id: 278,
            sector_x: 0,
            sector_z: 0,
            x: fx,
            z: fz,
            yaw: yaw_toward([fx, 0.0, fz], eye[0], eye[2]),
            activated: true,
        }];
        let pings = vec![PingMarker {
            id: 27,
            sender_id: 2,
            sender_name: "Efe".to_string(),
            kind: QuickPingKind::Exit,
            x: gx,
            y: 0.0,
            z: gz - 0.3,
            ttl: 6.0,
        }];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: -0.02,
            time_sec: 2.6,
            sanity: 94.0,
            entity_danger: 0.0,
            flashlight_on: true,
            battery: 92.0,
            local_player_id: 1,
            players: &players,
            fuses: &fuses,
            exit_gates: &exit_gates,
            pings: &pings,
            draw_local_body: true,
            air_factor: 1.0,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "27_locomotion_crouch_jump.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 28: Noclip Level Transition VFX Showcase (`transition_fx = 0.62`, Level 14 / Fun pulse)
    // -------------------------------------------------------------------------
    {
        let mut world = WorldCache::new(seed + 14, Some(BiomeId::Level14Paradise), 64);
        let (eye, dir, base_yaw, _) = find_open_spot(&mut world, 0, 0, 1.66, false);
        let r = right_of(dir);
        let (ex, ez) = safe_point(&mut world, eye[0] + dir[0] * 6.0, eye[2] + dir[1] * 6.0);
        let entities = vec![make_entity(28, EntityKind::Partygoer, ex, ez, eye, EntityAiState::Stalk, 0.35)];
        let extra_props = vec![
            PropSpec {
                kind: PropKind::CrimsonTree,
                x: eye[0] + dir[0] * 7.2 - r[0] * 2.3,
                z: eye[2] + dir[1] * 7.2 - r[1] * 2.3,
                yaw: 0.2,
            },
            PropSpec {
                kind: PropKind::PartyBalloon,
                x: eye[0] + dir[0] * 4.5 + r[0] * 1.4,
                z: eye[2] + dir[1] * 4.5 + r[1] * 1.4,
                yaw: 0.0,
            },
        ];
        let scene = RenderScene {
            cam_eye: eye,
            cam_yaw: base_yaw,
            cam_pitch: 0.12,
            time_sec: 4.9,
            sanity: 58.0,
            entity_danger: 0.35,
            flashlight_on: true,
            battery: 80.0,
            entities: &entities,
            extra_props: &extra_props,
            transition_fx: 0.62,
            ..Default::default()
        };
        capture(&mut renderer, &mut world, &scene, out_dir, "28_noclip_transition_fx.png", &mut stats_rows);
    }

    // -------------------------------------------------------------------------
    // 29, 30 & 31: Phase 2/3 CC0 Entities, Props, and Cosmetics/Footprints Showcases
    // -------------------------------------------------------------------------
    for (mode, fname) in [
        (0u32, "29_phase2_entities_showcase.png"),
        (1u32, "30_phase2_props_showcase.png"),
        (2u32, "31_phase3_cosmetics_showcase.png"),
    ] {
        renderer.render_showcase(mode);
        renderer.render_showcase(mode);
        let rgba = renderer.read_pixels_rgba();
        let (mr, mg, mb, std_lum, non_black) = image_stats(&rgba);
        save_png(&out_dir.join(fname), WIDTH as u32, HEIGHT as u32, &rgba)
            .expect("save showcase png failed");
        println!(
            "Saved {fname} | mean RGB=({mr:.1}, {mg:.1}, {mb:.1}) | lum std={std_lum:.1} | non-black={non_black:.1}%"
        );
        stats_rows.push((fname.to_string(), mr, mg, mb, std_lum, non_black));
    }

    if let Some(err) = renderer.last_error() {
        eprintln!("Renderer reported error: {err}");
        std::process::exit(1);
    }
    println!("\n=== SUMMARY: ALL {} PREVIEW SCREENSHOTS (1280x720) ===", stats_rows.len());
    for (name, mr, mg, mb, std_lum, non_black) in &stats_rows {
        println!(
            "{name:<32} | mean RGB=({mr:5.1}, {mg:5.1}, {mb:5.1}) | lum std={std_lum:5.1} | non-black={non_black:5.1}%"
        );
    }
    println!("Output directory: {}", out_dir.display());
    let _ = CELL_SIZE;
}

fn capture(
    renderer: &mut Renderer,
    world: &mut WorldCache,
    scene: &RenderScene,
    out_dir: &Path,
    filename: &str,
    rows: &mut Vec<(String, f32, f32, f32, f32, f32)>,
) {
    let path = out_dir.join(filename);
    // Render twice so lazy GPU uploads and chunk meshes settle cleanly before readback.
    renderer.render_frame(world, scene);
    renderer.render_frame(world, scene);
    let rgba = renderer.read_pixels_rgba();
    let (mr, mg, mb, std_lum, non_black) = image_stats(&rgba);
    save_png(&path, WIDTH as u32, HEIGHT as u32, &rgba).expect("save png failed");
    println!(
        "Saved {filename} | mean RGB=({mr:.1}, {mg:.1}, {mb:.1}) | lum std={std_lum:.1} | non-black={non_black:.1}%"
    );
    rows.push((filename.to_string(), mr, mg, mb, std_lum, non_black));
}
