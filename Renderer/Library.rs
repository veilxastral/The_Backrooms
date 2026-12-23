//! Studio-grade GLES 3.0 (#version 300 es) 3D renderer for BACKROOMS: LIMINAL.
//! Works identically on Android (eglGetProcAddress) and Linux Mesa headless EGL.

#[path = "Chunk_Geometry.rs"]
pub mod chunk_mesh;
#[path = "Entities.rs"]
pub mod entities;
#[path = "Mesh_Loader.rs"]
pub mod glb;
#[path = "Particles.rs"]
pub mod particles;
#[path = "Skeleton_Rig.rs"]
pub mod rig;
#[path = "Shaders.rs"]
pub mod shaders;
#[path = "Textures.rs"]
pub mod textures;

use chunk_mesh::{is_static_baked_prop, ChunkGpuCache, Frustum, POOL_DECK_Y, POOL_WATER_Y};
use entities::{
    draw_ceiling_diffuser, draw_entity, draw_exit_gate, draw_flare, draw_footprints, draw_fuse_box,
    draw_hazmat_player, draw_hazmat_player_ex, draw_pickup, draw_vol_mesh, draw_world_prop,
    queue_ping_marker, FootprintStamp, Primitives, VolItem,
};
use glow::HasContext;
use particles::ParticleSystem;
use shaders::{
    compile_program, SceneUniforms, SkyUniforms, VolUniforms, WaterUniforms, BLOOM_EXTRACT_FS,
    BLUR_FS, POST_FS, POST_VS, SCENE_FS, SCENE_VS, SKY_FS, SKY_VS, VOL_FS, VOL_VS, WATER_FS,
    WATER_VS,
};
use std::collections::HashSet;
use std::ffi::c_void;
use textures::{MaterialId, TextureAtlas};

use backrooms_core::levels::LevelRule;
use backrooms_core::math::{forward_from_yaw_pitch, Mat4, Vec3};
use backrooms_core::proto::{
    EntityKind, EntityState, ExitGateState, FlareState, FuseState, PingMarker, PlayerState,
};
use backrooms_core::world::{BiomeId, LightMode, TileType, WorldCache};

/// Per-frame dynamic scene state submitted by client or preview harness.
pub struct RenderScene<'a> {
    pub cam_eye: [f32; 3],
    pub cam_yaw: f32,
    pub cam_pitch: f32,
    pub time_sec: f32,
    pub sanity: f32,
    pub entity_danger: f32,
    pub flashlight_on: bool,
    pub battery: f32,
    pub local_player_id: u32,
    pub players: &'a [PlayerState],
    pub entities: &'a [EntityState],
    pub collected_pickups: &'a [u64],
    pub flares: &'a [FlareState],
    pub fuses: &'a [FuseState],
    pub exit_gates: &'a [ExitGateState],
    pub pings: &'a [PingMarker],
    pub draw_local_body: bool,
    pub transition_fx: f32,
    pub crouch_blend: f32,
    pub air_factor: f32,
    pub land_dip: f32,
    pub suit_skin_id: u32,
    pub footprint_style_id: u32,
    pub extra_pickups: &'a [backrooms_core::world::PickupSpawn],
    pub extra_props: &'a [backrooms_core::world::PropSpec],
}

impl Default for RenderScene<'static> {
    fn default() -> Self {
        Self {
            cam_eye: [27.2, 1.66, 27.2],
            cam_yaw: 0.0,
            cam_pitch: 0.0,
            time_sec: 0.0,
            sanity: 100.0,
            entity_danger: 0.0,
            flashlight_on: true,
            battery: 100.0,
            local_player_id: 0,
            players: &[],
            entities: &[],
            collected_pickups: &[],
            flares: &[],
            fuses: &[],
            exit_gates: &[],
            pings: &[],
            draw_local_body: false,
            transition_fx: 0.0,
            crouch_blend: 0.0,
            air_factor: 0.0,
            land_dip: 0.0,
            suit_skin_id: 0,
            footprint_style_id: 0,
            extra_pickups: &[],
            extra_props: &[],
        }
    }
}

struct PostTarget {
    scene_fbo: glow::Framebuffer,
    scene_color: glow::Texture,
    scene_depth: glow::Renderbuffer,
    bloom_fbo_a: glow::Framebuffer,
    bloom_tex_a: glow::Texture,
    bloom_fbo_b: glow::Framebuffer,
    bloom_tex_b: glow::Texture,
    bloom_w: i32,
    bloom_h: i32,
    use_float: bool,
}

impl PostTarget {
    unsafe fn create(gl: &glow::Context, width: i32, height: i32, use_float: bool) -> Result<Self, String> {
        let w = width.max(64);
        let h = height.max(64);
        // Half-resolution bloom eliminates coarse blockiness on crisp thin emissives (e.g. Smiler teeth).
        let bw = (w / 2).max(32);
        let bh = (h / 2).max(32);

        let (internal_fmt, data_type) = if use_float {
            (glow::RGBA16F as i32, glow::HALF_FLOAT)
        } else {
            (glow::RGBA8 as i32, glow::UNSIGNED_BYTE)
        };

        unsafe {
            let scene_fbo = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(scene_fbo));

            let scene_color = create_rt_tex(gl, w, h, internal_fmt, data_type)?;
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(scene_color),
                0,
            );

            let scene_depth = gl.create_renderbuffer()?;
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(scene_depth));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT24, w, h);
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::RENDERBUFFER,
                Some(scene_depth),
            );

            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            if status != glow::FRAMEBUFFER_COMPLETE {
                // Fallback to DEPTH_COMPONENT16 before giving up on FBO entirely.
                gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT16, w, h);
                if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                    gl.delete_renderbuffer(scene_depth);
                    gl.delete_texture(scene_color);
                    gl.delete_framebuffer(scene_fbo);
                    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                    return Err(format!("scene FBO incomplete: 0x{status:x}"));
                }
            }

            let bloom_fbo_a = gl.create_framebuffer()?;
            let bloom_tex_a = create_rt_tex(gl, bw, bh, internal_fmt, data_type)?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(bloom_fbo_a));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(bloom_tex_a),
                0,
            );
            let sa = gl.check_framebuffer_status(glow::FRAMEBUFFER);

            let bloom_fbo_b = gl.create_framebuffer()?;
            let bloom_tex_b = create_rt_tex(gl, bw, bh, internal_fmt, data_type)?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(bloom_fbo_b));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(bloom_tex_b),
                0,
            );
            let sb = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);

            if sa != glow::FRAMEBUFFER_COMPLETE || sb != glow::FRAMEBUFFER_COMPLETE {
                gl.delete_texture(bloom_tex_b);
                gl.delete_framebuffer(bloom_fbo_b);
                gl.delete_texture(bloom_tex_a);
                gl.delete_framebuffer(bloom_fbo_a);
                gl.delete_renderbuffer(scene_depth);
                gl.delete_texture(scene_color);
                gl.delete_framebuffer(scene_fbo);
                return Err(format!("bloom FBO incomplete: 0x{sa:x}, 0x{sb:x}"));
            }

            Ok(Self {
                scene_fbo,
                scene_color,
                scene_depth,
                bloom_fbo_a,
                bloom_tex_a,
                bloom_fbo_b,
                bloom_tex_b,
                bloom_w: bw,
                bloom_h: bh,
                use_float,
            })
        }
    }

    unsafe fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_texture(self.bloom_tex_b);
            gl.delete_framebuffer(self.bloom_fbo_b);
            gl.delete_texture(self.bloom_tex_a);
            gl.delete_framebuffer(self.bloom_fbo_a);
            gl.delete_renderbuffer(self.scene_depth);
            gl.delete_texture(self.scene_color);
            gl.delete_framebuffer(self.scene_fbo);
        }
    }
}

unsafe fn create_rt_tex(
    gl: &glow::Context,
    w: i32,
    h: i32,
    internal_fmt: i32,
    data_type: u32,
) -> Result<glow::Texture, String> {
    unsafe {
        let t = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            internal_fmt,
            w,
            h,
            0,
            glow::RGBA,
            data_type,
            glow::PixelUnpackData::Slice(None),
        );
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        Ok(t)
    }
}

pub struct Renderer {
    gl: glow::Context,
    width: i32,
    height: i32,
    quality: i32,
    vhs_fx: bool,
    fov_deg: f32,
    supports_float_fbo: bool,

    scene_prog: glow::Program,
    scene_u: SceneUniforms,
    water_prog: glow::Program,
    water_u: WaterUniforms,
    vol_prog: glow::Program,
    vol_u: VolUniforms,
    sky_prog: glow::Program,
    sky_u: SkyUniforms,
    bloom_extract_prog: glow::Program,
    blur_prog: glow::Program,
    post_prog: glow::Program,
    u_transition_fx: Option<glow::UniformLocation>,
    empty_vao: glow::VertexArray,

    textures: TextureAtlas,
    prims: Primitives,
    particles: ParticleSystem,
    chunks: ChunkGpuCache,
    post: Option<PostTarget>,
    vol_queue: Vec<VolItem>,
    collected_set: HashSet<u64>,
    footprints: Vec<FootprintStamp>,
    last_step_pos: Option<[f32; 2]>,
    step_left: bool,
    prev_biome: Option<BiomeId>,
    cur_fog_col: [f32; 3],
    cur_fog_density: f32,
    cur_ambient_col: [f32; 3],
    cur_sky_tint: [f32; 3],
    cur_exposure: f32,
    transition_pulse: f32,
    last_time_sec: f32,
    last_error: Option<String>,
}

impl Renderer {
    pub unsafe fn new(
        mut get_proc: impl FnMut(&str) -> *const c_void,
        width: i32,
        height: i32,
    ) -> Result<Self, String> {
        let gl = unsafe { glow::Context::from_loader_function(|s| get_proc(s)) };
        let w = width.max(64);
        let h = height.max(64);

        let exts = gl.supported_extensions();
        let supports_float_fbo = exts.contains("GL_EXT_color_buffer_float")
            || exts.contains("EXT_color_buffer_float")
            || exts.contains("GL_EXT_color_buffer_half_float");

        let (scene_prog, water_prog, vol_prog, sky_prog, bloom_extract_prog, blur_prog, post_prog) = unsafe {
            (
                compile_program(&gl, SCENE_VS, SCENE_FS, "scene")?,
                compile_program(&gl, WATER_VS, WATER_FS, "water")?,
                compile_program(&gl, VOL_VS, VOL_FS, "volumetric")?,
                compile_program(&gl, SKY_VS, SKY_FS, "sky")?,
                compile_program(&gl, POST_VS, BLOOM_EXTRACT_FS, "bloom_extract")?,
                compile_program(&gl, POST_VS, BLUR_FS, "blur")?,
                compile_program(&gl, POST_VS, POST_FS, "post")?,
            )
        };

        let scene_u = unsafe { SceneUniforms::load(&gl, scene_prog) };
        let water_u = unsafe { WaterUniforms::load(&gl, water_prog) };
        let vol_u = unsafe { VolUniforms::load(&gl, vol_prog) };
        let sky_u = unsafe { SkyUniforms::load(&gl, sky_prog) };
        let u_transition_fx = unsafe { gl.get_uniform_location(post_prog, "u_transition_fx") };
        let empty_vao = unsafe { gl.create_vertex_array()? };

        unsafe {
            gl.use_program(Some(scene_prog));
            gl.uniform_1_i32(scene_u.albedo.as_ref(), 0);
            gl.uniform_1_i32(scene_u.normal.as_ref(), 1);
            gl.uniform_1_i32(scene_u.orm.as_ref(), 2);

            gl.use_program(Some(bloom_extract_prog));
            gl.uniform_1_i32(gl.get_uniform_location(bloom_extract_prog, "u_scene").as_ref(), 0);
            gl.use_program(Some(blur_prog));
            gl.uniform_1_i32(gl.get_uniform_location(blur_prog, "u_tex").as_ref(), 0);
            gl.use_program(Some(post_prog));
            gl.uniform_1_i32(gl.get_uniform_location(post_prog, "u_scene").as_ref(), 0);
            gl.uniform_1_i32(gl.get_uniform_location(post_prog, "u_bloom").as_ref(), 1);
            gl.uniform_1_f32(u_transition_fx.as_ref(), 0.0);
        }

        let textures = unsafe { TextureAtlas::generate(&gl)? };
        let prims = unsafe { Primitives::create(&gl)? };
        let particles = unsafe { ParticleSystem::new(&gl)? };

        let post = unsafe {
            PostTarget::create(&gl, w, h, supports_float_fbo)
                .or_else(|_| PostTarget::create(&gl, w, h, false))
                .ok()
        };

        Ok(Self {
            gl,
            width: w,
            height: h,
            quality: 2,
            vhs_fx: true,
            fov_deg: 74.0,
            supports_float_fbo,
            scene_prog,
            scene_u,
            water_prog,
            water_u,
            vol_prog,
            vol_u,
            sky_prog,
            sky_u,
            bloom_extract_prog,
            blur_prog,
            post_prog,
            u_transition_fx,
            empty_vao,
            textures,
            prims,
            particles,
            chunks: ChunkGpuCache::new(),
            post,
            vol_queue: Vec::with_capacity(192),
            collected_set: HashSet::new(),
            footprints: Vec::with_capacity(96),
            last_step_pos: None,
            step_left: true,
            prev_biome: None,
            cur_fog_col: [0.0, 0.0, 0.0],
            cur_fog_density: 0.04,
            cur_ambient_col: [0.0, 0.0, 0.0],
            cur_sky_tint: [0.0, 0.0, 0.0],
            cur_exposure: 1.44,
            transition_pulse: 0.0,
            last_time_sec: 0.0,
            last_error: None,
        })
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        let w = width.max(64);
        let h = height.max(64);
        if w == self.width && h == self.height {
            return;
        }
        self.width = w;
        self.height = h;
        if let Some(old) = self.post.take() {
            unsafe { old.destroy(&self.gl) };
        }
        if self.quality > 0 {
            self.post = unsafe {
                PostTarget::create(&self.gl, w, h, self.supports_float_fbo)
                    .or_else(|_| PostTarget::create(&self.gl, w, h, false))
                    .ok()
            };
        }
    }

    pub fn set_quality(&mut self, quality: i32, vhs_fx: bool, fov_deg: f32) {
        let q = quality.clamp(0, 3);
        self.vhs_fx = vhs_fx;
        self.fov_deg = fov_deg.clamp(55.0, 100.0);
        if q != self.quality {
            self.quality = q;
            if q == 0 {
                if let Some(old) = self.post.take() {
                    unsafe { old.destroy(&self.gl) };
                }
            } else if self.post.is_none() {
                self.post = unsafe {
                    PostTarget::create(&self.gl, self.width, self.height, self.supports_float_fbo)
                        .or_else(|_| PostTarget::create(&self.gl, self.width, self.height, false))
                        .ok()
                };
            }
        }
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn render_frame(&mut self, world: &mut WorldCache, scene: &RenderScene) {
        let chunk_radius = match self.quality {
            0 | 1 => 2,
            _ => 3,
        };
        if let Err(e) = unsafe { self.chunks.update_streaming(&self.gl, world, scene.cam_eye, chunk_radius) } {
            self.last_error = Some(e);
            return;
        }

        let biome = world.biome_at_world(scene.cam_eye[0], scene.cam_eye[2]);
        let spec = biome.spec();
        let target_fog_col = spec.fog_color;
        let target_fog_density = spec.fog_density * 0.78;
        let target_ambient_col = spec.ambient_color;
        let target_sky_tint = if spec.has_open_sky {
            spec.ceil_rgb
        } else {
            [
                spec.light_color[0] * 0.45 + spec.ceil_rgb[0] * 0.55,
                spec.light_color[1] * 0.45 + spec.ceil_rgb[1] * 0.55,
                spec.light_color[2] * 0.45 + spec.ceil_rgb[2] * 0.55,
            ]
        };
        let target_exposure = match biome {
            BiomeId::Level0Lobby => 1.44,
            BiomeId::Level1Habitable => 1.68,
            BiomeId::Level2PipeDreams => 1.76,
            BiomeId::Poolrooms => 1.18,
            BiomeId::Level3Electrical => 1.68,
            BiomeId::Level4Office => 1.38,
            BiomeId::Level5Hotel => 1.62,
            BiomeId::Level6LightsOut => 2.55,
            BiomeId::Level7Thalassophobia => 1.75,
            BiomeId::Level8Caves => 2.05,
            BiomeId::Level9Suburbs => 1.72,
            BiomeId::Level10Wheatfield => 1.16,
            BiomeId::Level11City => 1.18,
            BiomeId::Level14Paradise => 1.56,
            BiomeId::Level18Memories => 1.24,
            BiomeId::Level52School => 1.36,
            BiomeId::Level69RoadTrip => 1.80,
            BiomeId::Level94Motion => 1.18,
            BiomeId::Level97Lighthouse => 1.78,
            BiomeId::Level188Courtyard => 1.32,
            BiomeId::Level906Archive => 1.58,
            BiomeId::LevelFun => 1.28,
            BiomeId::LevelRun => 1.68,
            BiomeId::LevelTheEnd => 1.34,
            BiomeId::Level3999Arcade => 2.18,
        };

        let dt = scene.time_sec - self.last_time_sec;
        let snap = self.prev_biome.is_none() || dt <= 0.0 || dt > 1.0;
        if snap {
            self.cur_fog_col = target_fog_col;
            self.cur_fog_density = target_fog_density;
            self.cur_ambient_col = target_ambient_col;
            self.cur_sky_tint = target_sky_tint;
            self.cur_exposure = target_exposure;
            self.transition_pulse = 0.0;
        } else {
            if self.prev_biome != Some(biome) {
                self.transition_pulse = 1.0;
            }
            self.transition_pulse = (self.transition_pulse - dt / 0.95).max(0.0);
            let a = 1.0 - (-dt * 3.5).exp();
            for i in 0..3 {
                self.cur_fog_col[i] += (target_fog_col[i] - self.cur_fog_col[i]) * a;
                self.cur_ambient_col[i] += (target_ambient_col[i] - self.cur_ambient_col[i]) * a;
                self.cur_sky_tint[i] += (target_sky_tint[i] - self.cur_sky_tint[i]) * a;
            }
            self.cur_fog_density += (target_fog_density - self.cur_fog_density) * a;
            self.cur_exposure += (target_exposure - self.cur_exposure) * a;
        }
        self.prev_biome = Some(biome);
        self.last_time_sec = scene.time_sec;
        let effective_tr = scene.transition_fx.max(self.transition_pulse).clamp(0.0, 1.0);

        let fog_col = self.cur_fog_col;
        let fog_density = self.cur_fog_density;
        let ambient_col = self.cur_ambient_col;
        let sky_tint = self.cur_sky_tint;
        let exposure = self.cur_exposure;

        let eye = Vec3::new(scene.cam_eye[0], scene.cam_eye[1], scene.cam_eye[2]);
        let fwd = forward_from_yaw_pitch(scene.cam_yaw, scene.cam_pitch);
        let right = fwd.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
        let up = right.cross(fwd).normalize();
        let aspect = self.width as f32 / self.height.max(1) as f32;
        let tan_half_fov = (self.fov_deg.to_radians() * 0.5).tan();
        let proj = Mat4::perspective(self.fov_deg.to_radians(), aspect, 0.12, 180.0);
        let view = Mat4::look_at(eye, eye.add(fwd), up);
        let view_proj = proj.mul(view);
        let frustum = Frustum::from_mat4(&view_proj);

        // Handheld flashlight offset & organic jitter / low-battery flicker / Level 6 suppression
        let t = scene.time_sec;
        let sway_x = (t * 1.9).sin() * 0.012;
        let sway_y = (t * 3.1).cos() * 0.008;
        let fl_pos = eye.add(right.scale(0.16)).add(up.scale(-0.14)).add(fwd.scale(0.08));
        let fl_dir = fwd.add(right.scale(-0.04 + sway_x)).add(up.scale(-0.02 + sway_y)).normalize();
        let bat_flicker = if scene.battery < 18.0 {
            let s = (t * 17.0).sin() * (t * 31.0).cos();
            if s > 0.55 { 0.25 } else { (scene.battery / 18.0).clamp(0.25, 1.0) }
        } else {
            1.0
        };
        let dark_suppress = if spec.rule == LevelRule::DarknessSuppression {
            0.34 + 0.14 * (t * 9.3).sin().abs()
        } else {
            1.0
        };
        let fl_intensity = if scene.flashlight_on && scene.battery > 0.2 {
            1.0 * bat_flicker * dark_suppress
        } else {
            0.0
        };

        // Collect visible chunks + sort nearest 8 active lights
        let mut visible_coords = Vec::with_capacity(self.chunks.map.len());
        let mut light_candidates: Vec<(f32, [f32; 3], [f32; 3], f32, BiomeId)> = Vec::with_capacity(64);
        for (&coord, cm) in &self.chunks.map {
            if !frustum.intersects_aabb(cm.min_b, cm.max_b) {
                continue;
            }
            visible_coords.push(coord);
            for l in &cm.lights {
                let flk = light_flicker(l.mode, l.seed, t);
                let eff = l.intensity * flk;
                if eff > 0.04 {
                    let dx = l.x - eye.x;
                    let dy = l.y - eye.y;
                    let dz = l.z - eye.z;
                    let d2 = dx * dx + dy * dy + dz * dz;
                    if d2 < 48.0 * 48.0 {
                        light_candidates.push((d2, [l.x, l.y, l.z], [l.color[0] * eff, l.color[1] * eff, l.color[2] * eff], eff, cm.biome));
                    }
                }
            }
        }
        light_candidates.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let num_lights = light_candidates.len().min(8);

        // Sort nearest 4 active glowstick flares (plus open exit gate emerald spill!)
        let mut flare_candidates: Vec<(f32, [f32; 4], [f32; 4])> = Vec::with_capacity(8);
        for f in scene.flares {
            let fade = (f.life_left / 5.0).clamp(0.15, 1.0);
            let dx = f.x - eye.x;
            let dz = f.z - eye.z;
            let d2 = dx * dx + dz * dz;
            flare_candidates.push((
                d2,
                [f.x, f.y + 0.25, f.z, 13.0],
                [f.color[0] * 1.45 * fade, f.color[1] * 1.45 * fade, f.color[2] * 1.45 * fade, 1.0],
            ));
        }
        for g in scene.exit_gates {
            if g.open {
                let dx = g.x - eye.x;
                let dz = g.z - eye.z;
                flare_candidates.push((
                    dx * dx + dz * dz,
                    [g.x, 1.5, g.z, 16.0],
                    [0.36, 1.0, 0.58, 1.0],
                ));
            }
        }
        for f in scene.fuses {
            let dx = f.x - eye.x;
            let dz = f.z - eye.z;
            let d2 = dx * dx + dz * dz;
            if d2 < 24.0 * 24.0 {
                let col = if f.activated { [0.22, 1.0, 0.45, 1.0] } else { [1.0, 0.20, 0.14, 1.0] };
                flare_candidates.push((d2 + 8.0, [f.x, 1.55, f.z, 8.5], col));
            }
        }
        flare_candidates.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let num_flares = flare_candidates.len().min(4);

        let use_post = self.quality > 0 && self.post.is_some();
        let apply_inline_tonemap = if use_post { 0.0 } else { 1.0 };

        self.vol_queue.clear();
        self.collected_set.clear();
        for &id in scene.collected_pickups {
            self.collected_set.insert(id);
        }

        let gl = &self.gl;
        unsafe {
            // Bind scene FBO or default framebuffer
            if let Some(ref pt) = self.post {
                if use_post {
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(pt.scene_fbo));
                } else {
                    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                }
            } else {
                gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            }

            gl.viewport(0, 0, self.width, self.height);
            let clear_lin = [fog_col[0].powf(2.2), fog_col[1].powf(2.2), fog_col[2].powf(2.2)];
            gl.clear_color(clear_lin[0], clear_lin[1], clear_lin[2], 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            // 0. Open Sky Dome Pass for outdoor Backrooms levels (L9, L10, L11, L14, L69, L94, L97)
            if spec.has_open_sky {
                let sky_style = match biome {
                    BiomeId::Level9Suburbs => 0,
                    BiomeId::Level10Wheatfield => 1,
                    BiomeId::Level11City => 2,
                    BiomeId::Level14Paradise => 3,
                    BiomeId::Level69RoadTrip => 4,
                    BiomeId::Level94Motion => 5,
                    BiomeId::Level97Lighthouse => 6,
                    _ => 1,
                };
                gl.disable(glow::DEPTH_TEST);
                gl.depth_mask(false);
                gl.disable(glow::BLEND);
                gl.use_program(Some(self.sky_prog));
                let sku = &self.sky_u;
                gl.uniform_3_f32(sku.cam_fwd.as_ref(), fwd.x, fwd.y, fwd.z);
                gl.uniform_3_f32(sku.cam_right.as_ref(), right.x, right.y, right.z);
                gl.uniform_3_f32(sku.cam_up.as_ref(), up.x, up.y, up.z);
                gl.uniform_1_f32(sku.tan_half_fov.as_ref(), tan_half_fov);
                gl.uniform_1_f32(sku.aspect.as_ref(), aspect);
                gl.uniform_1_f32(sku.time.as_ref(), t);
                gl.uniform_1_i32(sku.sky_style.as_ref(), sky_style);
                gl.uniform_3_f32(sku.fog_color.as_ref(), fog_col[0], fog_col[1], fog_col[2]);
                gl.uniform_3_f32(sku.sky_zenith.as_ref(), spec.ceil_rgb[0], spec.ceil_rgb[1], spec.ceil_rgb[2]);
                gl.uniform_3_f32(sku.sky_horizon.as_ref(), fog_col[0], fog_col[1], fog_col[2]);
                gl.uniform_1_f32(sku.exposure.as_ref(), exposure);
                gl.uniform_1_f32(sku.apply_tonemap.as_ref(), apply_inline_tonemap);
                gl.bind_vertex_array(Some(self.empty_vao));
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.bind_vertex_array(None);
            }

            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.disable(glow::BLEND);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            gl.front_face(glow::CCW);

            // Upload shared frame uniforms to scene shader
            let su = &self.scene_u;
            gl.use_program(Some(self.scene_prog));
            gl.uniform_matrix_4_f32_slice(su.view_proj.as_ref(), false, &view_proj.0);
            gl.uniform_3_f32(su.cam_pos.as_ref(), eye.x, eye.y, eye.z);
            gl.uniform_1_f32(su.time.as_ref(), t);
            gl.uniform_3_f32(su.fog_color.as_ref(), fog_col[0], fog_col[1], fog_col[2]);
            gl.uniform_1_f32(su.fog_density.as_ref(), fog_density);
            gl.uniform_3_f32(su.ambient_color.as_ref(), ambient_col[0], ambient_col[1], ambient_col[2]);
            gl.uniform_3_f32(su.sky_tint.as_ref(), sky_tint[0], sky_tint[1], sky_tint[2]);
            gl.uniform_3_f32(su.flash_pos.as_ref(), fl_pos.x, fl_pos.y, fl_pos.z);
            gl.uniform_3_f32(su.flash_dir.as_ref(), fl_dir.x, fl_dir.y, fl_dir.z);
            gl.uniform_3_f32(su.flash_color.as_ref(), 1.0, 0.96, 0.86);
            gl.uniform_1_f32(su.flash_intensity.as_ref(), fl_intensity);
            gl.uniform_1_f32(su.apply_tonemap.as_ref(), apply_inline_tonemap);
            gl.uniform_1_f32(su.exposure.as_ref(), exposure);

            gl.uniform_1_i32(su.num_lights.as_ref(), num_lights as i32);
            for i in 0..num_lights {
                let (_, lp, lc, _, lb) = light_candidates[i];
                let rad = match lb {
                    BiomeId::Poolrooms => 22.0,
                    BiomeId::Level0Lobby => 15.5,
                    BiomeId::Level1Habitable => 17.5,
                    BiomeId::Level2PipeDreams => 14.0,
                    _ if lb.spec().has_open_sky => 26.0,
                    _ => 17.0,
                };
                let down_bias = if lb == BiomeId::Poolrooms || lb.spec().has_open_sky { 0.35 } else { 0.55 };
                gl.uniform_4_f32(su.light_pos[i].as_ref(), lp[0], lp[1], lp[2], rad);
                gl.uniform_4_f32(su.light_color[i].as_ref(), lc[0], lc[1], lc[2], down_bias);
            }
            gl.uniform_1_i32(su.num_flares.as_ref(), num_flares as i32);
            for i in 0..num_flares {
                let (_, fp, fc) = flare_candidates[i];
                gl.uniform_4_f32(su.flare_pos[i].as_ref(), fp[0], fp[1], fp[2], fp[3]);
                gl.uniform_4_f32(su.flare_color[i].as_ref(), fc[0], fc[1], fc[2], fc[3]);
            }

            // 1. Opaque world chunk geometry (with parallax relief & per-biome tint overrides!)
            let ident = Mat4::identity();
            let ident3 = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
            gl.uniform_matrix_4_f32_slice(su.model.as_ref(), false, &ident.0);
            gl.uniform_matrix_3_f32_slice(su.normal_mat.as_ref(), false, &ident3);
            gl.uniform_2_f32(su.uv_scale.as_ref(), 1.0, 1.0);
            gl.uniform_2_f32(su.uv_offset.as_ref(), 0.0, 0.0);
            gl.uniform_3_f32(su.tint.as_ref(), 1.0, 1.0, 1.0);
            gl.uniform_3_f32(su.emissive_color.as_ref(), 0.0, 0.0, 0.0);
            gl.uniform_1_f32(su.emissive_strength.as_ref(), 0.0);
            gl.uniform_1_f32(su.alpha.as_ref(), 1.0);
            gl.uniform_1_f32(su.use_vertex_color.as_ref(), 1.0);
            gl.uniform_1_f32(su.roughness_override.as_ref(), -1.0);
            gl.uniform_1_f32(su.metalness_override.as_ref(), -1.0);
            gl.uniform_1_f32(su.unlit.as_ref(), 0.0);
            gl.uniform_1_f32(su.normal_strength.as_ref(), 1.0);

            for &coord in &visible_coords {
                if let Some(cm) = self.chunks.map.get(&coord) {
                    for b in &cm.batches {
                        if b.is_water {
                            continue;
                        }
                        self.textures.bind(gl, b.material);
                        gl.uniform_1_f32(su.is_pool_tile.as_ref(), if b.is_pool_tile { 1.0 } else { 0.0 });
                        gl.uniform_1_f32(su.is_wet_floor.as_ref(), if b.is_wet_floor { 1.0 } else { 0.0 });
                        gl.uniform_4_f32(
                            su.tint_override.as_ref(),
                            b.tint_override[0],
                            b.tint_override[1],
                            b.tint_override[2],
                            b.tint_override[3],
                        );
                        gl.uniform_1_f32(
                            su.parallax_strength.as_ref(),
                            if self.quality >= 1 { b.parallax_strength } else { 0.0 },
                        );
                        gl.uniform_1_f32(su.is_outdoor.as_ref(), if b.is_outdoor { 1.0 } else { 0.0 });
                        gl.bind_vertex_array(Some(b.vao));
                        gl.draw_elements(glow::TRIANGLES, b.index_count, glow::UNSIGNED_INT, 0);
                    }
                }
            }

            // Reset v2.0 wall/floor modifiers before drawing dynamic props, characters & entities!
            gl.uniform_4_f32(su.tint_override.as_ref(), 0.0, 0.0, 0.0, 0.0);
            gl.uniform_1_f32(su.parallax_strength.as_ref(), 0.0);
            gl.uniform_1_f32(su.is_outdoor.as_ref(), if spec.has_open_sky { 1.0 } else { 0.0 });
            gl.uniform_1_f32(su.is_pool_tile.as_ref(), 0.0);
            gl.uniform_1_f32(su.is_wet_floor.as_ref(), 0.0);

            // 2. Dynamic glowing ceiling diffusers + volumetric cones for visible lights (skip open sky)
            for &coord in &visible_coords {
                if let Some(cm) = self.chunks.map.get(&coord) {
                    if cm.has_open_sky {
                        continue;
                    }
                    for l in &cm.lights {
                        let dx = l.x - eye.x;
                        let dz = l.z - eye.z;
                        if dx * dx + dz * dz < 68.0 * 68.0 {
                            let flk = light_flicker(l.mode, l.seed, t);
                            draw_ceiling_diffuser(gl, su, &self.textures, &self.prims, l, cm.biome, flk, &mut self.vol_queue);
                        }
                    }
                }
            }

            // 2b. High-Detail 28 Thematic World Props (includes real CC0 Poly Haven .bmesh assets!)
            for &coord in &visible_coords {
                if let Some(cm) = self.chunks.map.get(&coord) {
                    for prop in &cm.chunk_props {
                        if is_static_baked_prop(prop.kind) {
                            continue;
                        }
                        let dx = prop.x - eye.x;
                        let dz = prop.z - eye.z;
                        if dx * dx + dz * dz < 56.0 * 56.0 {
                            let fy = surface_floor_y(world, prop.x, prop.z);
                            draw_world_prop(
                                gl,
                                su,
                                &self.textures,
                                &self.prims,
                                prop,
                                fy,
                                cm.ceiling_height,
                                t,
                                &mut self.vol_queue,
                            );
                        }
                    }
                }
            }
            for prop in scene.extra_props {
                if !is_static_baked_prop(prop.kind) {
                    let fy = surface_floor_y(world, prop.x, prop.z);
                    let ceil_h = world.biome_at_world(prop.x, prop.z).ceiling_height();
                    draw_world_prop(gl, su, &self.textures, &self.prims, prop, fy, ceil_h, t, &mut self.vol_queue);
                }
            }

            // 3. Pickups (skip collected IDs)
            for &coord in &visible_coords {
                if let Some(cm) = self.chunks.map.get(&coord) {
                    for p in &cm.pickups {
                        if self.collected_set.contains(&p.id) {
                            continue;
                        }
                        let dx = p.x - eye.x;
                        let dz = p.z - eye.z;
                        if dx * dx + dz * dz < 42.0 * 42.0 {
                            let fy = surface_floor_y(world, p.x, p.z);
                            if p.kind == backrooms_core::world::SpawnItemKind::LoreNote {
                                gl.disable(glow::CULL_FACE);
                            }
                            draw_pickup(gl, su, &self.textures, &self.prims, p, fy, t, &mut self.vol_queue);
                            if p.kind == backrooms_core::world::SpawnItemKind::LoreNote {
                                gl.enable(glow::CULL_FACE);
                            }
                        }
                    }
                }
            }
            for p in scene.extra_pickups {
                if self.collected_set.contains(&p.id) {
                    continue;
                }
                let fy = surface_floor_y(world, p.x, p.z);
                if p.kind == backrooms_core::world::SpawnItemKind::LoreNote {
                    gl.disable(glow::CULL_FACE);
                }
                draw_pickup(gl, su, &self.textures, &self.prims, p, fy, t, &mut self.vol_queue);
                if p.kind == backrooms_core::world::SpawnItemKind::LoreNote {
                    gl.enable(glow::CULL_FACE);
                }
            }

            // 4. Sector Objectives (Fuse Boxes & Exit Elevator Gates) & Active Flares
            for f in scene.fuses {
                let fy = surface_floor_y(world, f.x, f.z);
                draw_fuse_box(gl, su, &self.textures, &self.prims, f, fy, t, &mut self.vol_queue);
            }
            for g in scene.exit_gates {
                let fy = surface_floor_y(world, g.x, g.z);
                draw_exit_gate(gl, su, &self.textures, &self.prims, g, fy, t, &mut self.vol_queue);
            }
            for f in scene.flares {
                let fy = surface_floor_y(world, f.x, f.z);
                draw_flare(gl, su, &self.textures, &self.prims, f, fy, &mut self.vol_queue);
            }

            // 4b. Persistent Cosmetic Floor Footprint Trail (ring-buffered 96 stamps, zero allocs/frame)
            if scene.local_player_id != 0 && scene.air_factor < 0.25 && scene.time_sec > 0.05 {
                let cur_xz = [eye.x, eye.z];
                let should_stamp = match self.last_step_pos {
                    None => {
                        self.last_step_pos = Some(cur_xz);
                        false
                    }
                    Some(prev) => {
                        let dx = cur_xz[0] - prev[0];
                        let dz = cur_xz[1] - prev[1];
                        let d2 = dx * dx + dz * dz;
                        if d2 > 36.0 {
                            self.last_step_pos = Some(cur_xz);
                            false
                        } else {
                            d2 >= 0.56 * 0.56
                        }
                    }
                };
                if should_stamp {
                    self.last_step_pos = Some(cur_xz);
                    let lat = if self.step_left { -0.14f32 } else { 0.14f32 };
                    let rx = scene.cam_yaw.cos() * lat;
                    let rz = scene.cam_yaw.sin() * lat;
                    let fx = eye.x + rx;
                    let fz = eye.z + rz;
                    let fy = surface_floor_y(world, fx, fz);
                    if self.footprints.len() >= 96 {
                        self.footprints.remove(0);
                    }
                    self.footprints.push(FootprintStamp {
                        x: fx,
                        floor_y: fy,
                        z: fz,
                        yaw: scene.cam_yaw,
                        is_left: self.step_left,
                        born_sec: scene.time_sec,
                        style_id: scene.footprint_style_id,
                    });
                    self.step_left = !self.step_left;
                }
            }
            self.footprints.retain(|st| {
                let age = scene.time_sec - st.born_sec;
                (0.0..=14.0).contains(&age)
            });
            draw_footprints(gl, su, &self.textures, &self.prims, &self.footprints, scene.time_sec);

            // 5. High-Detail Rigged Hazmat Explorer players
            for p in scene.players {
                if !scene.draw_local_body && p.id == scene.local_player_id {
                    continue;
                }
                let fy = surface_floor_y(world, p.x, p.z);
                if p.id == scene.local_player_id {
                    let cb = if scene.crouch_blend > 0.001 {
                        scene.crouch_blend
                    } else if p.crouching {
                        1.0
                    } else {
                        0.0
                    };
                    draw_hazmat_player_ex(
                        gl,
                        su,
                        &self.textures,
                        &self.prims,
                        p,
                        fy,
                        t,
                        &mut self.vol_queue,
                        cb,
                        scene.air_factor,
                        0.0,
                        scene.land_dip,
                        scene.suit_skin_id,
                    );
                } else {
                    draw_hazmat_player(gl, su, &self.textures, &self.prims, p, fy, t, &mut self.vol_queue);
                }
            }

            // 6. All 6 Rigged Canonical Entities (Bacteria, Smiler, Hound, Partygoer, SkinStealer, PlushDino)
            for e in scene.entities {
                let fy = surface_floor_y(world, e.x, e.z);
                let double_sided = e.kind == EntityKind::Smiler;
                if double_sided {
                    gl.disable(glow::CULL_FACE);
                }
                draw_entity(
                    gl,
                    su,
                    &self.textures,
                    &self.prims,
                    e,
                    [eye.x, eye.y, eye.z],
                    fy,
                    t,
                    &mut self.vol_queue,
                );
                if double_sided {
                    gl.enable(glow::CULL_FACE);
                }
            }

            // Queue ping marker beacons
            for ping in scene.pings {
                queue_ping_marker(ping, t, &mut self.vol_queue);
            }

            // 7. Translucent Animated Water Surface Pass (Poolrooms, L7 Ocean, L8 Caves, L14 Pool, L97 Sea)
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            gl.depth_mask(false);
            let wu = &self.water_u;
            gl.use_program(Some(self.water_prog));
            gl.uniform_matrix_4_f32_slice(wu.view_proj.as_ref(), false, &view_proj.0);
            gl.uniform_3_f32(wu.cam_pos.as_ref(), eye.x, eye.y, eye.z);
            gl.uniform_1_f32(wu.time.as_ref(), t);
            gl.uniform_3_f32(wu.fog_color.as_ref(), fog_col[0], fog_col[1], fog_col[2]);
            gl.uniform_1_f32(wu.fog_density.as_ref(), fog_density);
            gl.uniform_3_f32(wu.flash_pos.as_ref(), fl_pos.x, fl_pos.y, fl_pos.z);
            gl.uniform_3_f32(wu.flash_dir.as_ref(), fl_dir.x, fl_dir.y, fl_dir.z);
            gl.uniform_1_f32(wu.flash_intensity.as_ref(), fl_intensity);
            gl.uniform_1_f32(wu.apply_tonemap.as_ref(), apply_inline_tonemap);
            gl.uniform_1_f32(wu.exposure.as_ref(), exposure);
            gl.uniform_3_f32(wu.sky_tint.as_ref(), sky_tint[0], sky_tint[1], sky_tint[2]);
            gl.uniform_1_i32(wu.num_lights.as_ref(), num_lights as i32);
            for i in 0..num_lights {
                let (_, lp, lc, _, lb) = light_candidates[i];
                let rad = if lb == BiomeId::Poolrooms { 22.0 } else { 15.0 };
                gl.uniform_4_f32(wu.light_pos[i].as_ref(), lp[0], lp[1], lp[2], rad);
                gl.uniform_4_f32(wu.light_color[i].as_ref(), lc[0], lc[1], lc[2], 0.5);
            }
            for &coord in &visible_coords {
                if let Some(cm) = self.chunks.map.get(&coord) {
                    for b in &cm.batches {
                        if b.is_water {
                            gl.uniform_3_f32(
                                wu.water_tint.as_ref(),
                                b.water_tint[0],
                                b.water_tint[1],
                                b.water_tint[2],
                            );
                            gl.bind_vertex_array(Some(b.vao));
                            gl.draw_elements(glow::TRIANGLES, b.index_count, glow::UNSIGNED_INT, 0);
                        }
                    }
                }
            }

            // 8. Soft Additive Volumetric Light Shafts / Halos / Pings
            gl.blend_func(glow::SRC_ALPHA, glow::ONE);
            let vu = &self.vol_u;
            gl.use_program(Some(self.vol_prog));
            gl.uniform_matrix_4_f32_slice(vu.view_proj.as_ref(), false, &view_proj.0);
            gl.uniform_3_f32(vu.cam_pos.as_ref(), eye.x, eye.y, eye.z);
            gl.uniform_1_f32(vu.time.as_ref(), t);
            gl.uniform_1_f32(vu.fog_density.as_ref(), fog_density);
            for v in &self.vol_queue {
                let mesh = if v.use_diamond {
                    &self.prims.diamond
                } else if v.use_sphere {
                    &self.prims.sphere
                } else {
                    &self.prims.vol_cone
                };
                draw_vol_mesh(gl, vu, mesh, &v.model, v.color, v.opacity, v.edge_power);
            }

            // 8b. GPU Atmospheric Particles (DustMotes, Steam, Sparks, Rain, Petals, Confetti, Embers, Neon)
            if self.quality >= 1 {
                self.particles.render_with_fog(
                    gl,
                    &view_proj,
                    [eye.x, eye.y, eye.z],
                    t,
                    spec.particle,
                    spec.ceiling_height,
                    fog_density,
                );
            }

            gl.depth_mask(true);
            gl.disable(glow::BLEND);

            // 9. Offscreen Bloom + AgX Filmic + Found-Footage VHS Post Pass
            if use_post {
                if let Some(ref pt) = self.post {
                    gl.disable(glow::DEPTH_TEST);
                    gl.bind_vertex_array(Some(self.empty_vao));

                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(pt.bloom_fbo_a));
                    gl.viewport(0, 0, pt.bloom_w, pt.bloom_h);
                    gl.use_program(Some(self.bloom_extract_prog));
                    gl.active_texture(glow::TEXTURE0);
                    gl.bind_texture(glow::TEXTURE_2D, Some(pt.scene_color));
                    let thresh = if pt.use_float { 1.08 } else { 0.80 };
                    gl.uniform_1_f32(
                        gl.get_uniform_location(self.bloom_extract_prog, "u_threshold").as_ref(),
                        thresh,
                    );
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);

                    gl.use_program(Some(self.blur_prog));
                    let dir_loc = gl.get_uniform_location(self.blur_prog, "u_dir");
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(pt.bloom_fbo_b));
                    gl.bind_texture(glow::TEXTURE_2D, Some(pt.bloom_tex_a));
                    gl.uniform_2_f32(dir_loc.as_ref(), 1.0 / pt.bloom_w as f32, 0.0);
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);

                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(pt.bloom_fbo_a));
                    gl.bind_texture(glow::TEXTURE_2D, Some(pt.bloom_tex_b));
                    gl.uniform_2_f32(dir_loc.as_ref(), 0.0, 1.0 / pt.bloom_h as f32);
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);

                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(pt.bloom_fbo_b));
                    gl.bind_texture(glow::TEXTURE_2D, Some(pt.bloom_tex_a));
                    gl.uniform_2_f32(dir_loc.as_ref(), 1.85 / pt.bloom_w as f32, 0.0);
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(pt.bloom_fbo_a));
                    gl.bind_texture(glow::TEXTURE_2D, Some(pt.bloom_tex_b));
                    gl.uniform_2_f32(dir_loc.as_ref(), 0.0, 1.85 / pt.bloom_h as f32);
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);

                    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                    gl.viewport(0, 0, self.width, self.height);
                    gl.use_program(Some(self.post_prog));
                    gl.active_texture(glow::TEXTURE0);
                    gl.bind_texture(glow::TEXTURE_2D, Some(pt.scene_color));
                    gl.active_texture(glow::TEXTURE1);
                    gl.bind_texture(glow::TEXTURE_2D, Some(pt.bloom_tex_a));
                    gl.uniform_1_f32(
                        gl.get_uniform_location(self.post_prog, "u_bloom_strength").as_ref(),
                        match biome {
                            BiomeId::Level3999Arcade => 0.42,
                            BiomeId::LevelRun => 0.38,
                            BiomeId::Poolrooms => 0.28,
                            BiomeId::Level2PipeDreams => 0.34,
                            _ => 0.30,
                        },
                    );
                    gl.uniform_1_f32(gl.get_uniform_location(self.post_prog, "u_exposure").as_ref(), exposure);
                    gl.uniform_1_f32(gl.get_uniform_location(self.post_prog, "u_time").as_ref(), t);
                    gl.uniform_1_f32(
                        gl.get_uniform_location(self.post_prog, "u_vhs_fx").as_ref(),
                        if self.vhs_fx { 1.0 } else { 0.0 },
                    );
                    gl.uniform_1_f32(gl.get_uniform_location(self.post_prog, "u_sanity").as_ref(), scene.sanity);
                    gl.uniform_1_f32(
                        gl.get_uniform_location(self.post_prog, "u_danger").as_ref(),
                        scene.entity_danger.clamp(0.0, 1.0),
                    );
                    gl.uniform_1_f32(self.u_transition_fx.as_ref(), effective_tr);
                    gl.uniform_2_f32(
                        gl.get_uniform_location(self.post_prog, "u_resolution").as_ref(),
                        self.width as f32,
                        self.height as f32,
                    );
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);
                    gl.bind_vertex_array(None);
                    gl.enable(glow::DEPTH_TEST);
                }
            }

            self.textures.bind(gl, MaterialId::SolidWhite);
            gl.bind_vertex_array(None);
        }
    }

    /// Renders a brightly lit neutral gallery showcase of Phase 2 CC0 assets (`mode=0`: 3 sculpted
    /// horror entities via their live draw functions; `mode=1`: all 18 new CC0 props arranged in 2 rows).
    pub fn render_showcase(&mut self, mode: u32) {
        let gl = &self.gl;
        let eye = match mode {
            0 => Vec3::new(0.0, 1.55, 5.25),
            2 => Vec3::new(0.0, 2.15, 5.35),
            _ => Vec3::new(0.0, 2.55, 8.20),
        };
        let target = match mode {
            0 => Vec3::new(0.0, 1.25, 0.0),
            2 => Vec3::new(0.0, 0.78, 0.40),
            _ => Vec3::new(0.0, 0.90, -0.45),
        };
        let fwd = target.sub(eye).normalize();
        let right = fwd.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
        let up = right.cross(fwd).normalize();
        let view = Mat4::look_at(eye, target, up);
        let aspect = (self.width as f32 / self.height.max(1) as f32).max(0.5);
        let proj = Mat4::perspective(52.0f32.to_radians(), aspect, 0.1, 60.0);
        let view_proj = proj.mul(view);
        let su = &self.scene_u;
        let pbr = entities::DrawStyle {
            mat: MaterialId::SolidWhite,
            tint: [1.0, 1.0, 1.0],
            rough: -1.0,
            metal: -1.0,
            ..Default::default()
        };
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, self.width, self.height);
            gl.clear_color(0.18, 0.20, 0.24, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.disable(glow::BLEND);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            gl.front_face(glow::CCW);

            gl.use_program(Some(self.scene_prog));
            gl.uniform_matrix_4_f32_slice(su.view_proj.as_ref(), false, &view_proj.0);
            gl.uniform_3_f32(su.cam_pos.as_ref(), eye.x, eye.y, eye.z);
            gl.uniform_1_f32(su.time.as_ref(), 0.0);
            gl.uniform_3_f32(su.fog_color.as_ref(), 0.28, 0.30, 0.34);
            gl.uniform_1_f32(su.fog_density.as_ref(), 0.008);
            gl.uniform_3_f32(su.ambient_color.as_ref(), 0.65, 0.68, 0.72);
            gl.uniform_3_f32(su.sky_tint.as_ref(), 0.45, 0.48, 0.54);
            gl.uniform_3_f32(su.flash_pos.as_ref(), eye.x, eye.y + 0.5, eye.z);
            gl.uniform_3_f32(su.flash_dir.as_ref(), fwd.x, fwd.y, fwd.z);
            gl.uniform_3_f32(su.flash_color.as_ref(), 1.0, 0.97, 0.92);
            gl.uniform_1_f32(su.flash_intensity.as_ref(), 2.40);
            gl.uniform_1_f32(su.apply_tonemap.as_ref(), 1.0);
            gl.uniform_1_f32(su.exposure.as_ref(), 1.65);
            gl.uniform_4_f32(su.tint_override.as_ref(), 0.0, 0.0, 0.0, 0.0);
            gl.uniform_1_f32(su.parallax_strength.as_ref(), 0.0);
            gl.uniform_1_f32(su.is_outdoor.as_ref(), 0.0);

            let lights = [
                ([-3.8f32, 4.4f32, 4.6f32, 22.0f32], [1.45f32, 1.40f32, 1.32f32, 0.05f32]),
                ([3.8, 4.4, 4.6, 22.0], [1.20, 1.32, 1.48, 0.05]),
                ([0.0, 5.2, -1.5, 22.0], [1.35, 1.35, 1.35, 0.15]),
            ];
            gl.uniform_1_i32(su.num_lights.as_ref(), lights.len() as i32);
            for (i, (lp, lc)) in lights.iter().enumerate() {
                gl.uniform_4_f32(su.light_pos[i].as_ref(), lp[0], lp[1], lp[2], lp[3]);
                gl.uniform_4_f32(su.light_color[i].as_ref(), lc[0], lc[1], lc[2], lc[3]);
            }
            gl.uniform_1_i32(su.num_flares.as_ref(), 0);

            // Studio gallery floor & subtle backdrop
            let floor_m = Mat4::translation(0.0, -0.05, 0.0).mul(Mat4::scale(24.0, 0.1, 18.0));
            entities::draw_mesh(
                gl,
                su,
                &self.textures,
                &self.prims.cube,
                &floor_m,
                entities::DrawStyle {
                    mat: MaterialId::L1Concrete,
                    tint: [0.58, 0.60, 0.62],
                    rough: 0.72,
                    metal: 0.04,
                    ..Default::default()
                },
            );
            let wall_m = Mat4::translation(0.0, 4.5, -5.0).mul(Mat4::scale(24.0, 9.0, 0.2));
            entities::draw_mesh(
                gl,
                su,
                &self.textures,
                &self.prims.cube,
                &wall_m,
                entities::DrawStyle {
                    mat: MaterialId::L0Wallpaper,
                    tint: [0.54, 0.56, 0.60],
                    rough: 0.85,
                    metal: 0.0,
                    ..Default::default()
                },
            );

            if mode == 0 {
                let mut vols = Vec::new();
                let entities_list = [
                    EntityState {
                        id: 1,
                        kind: EntityKind::Bacteria,
                        x: -2.05,
                        y: 0.0,
                        z: 0.0,
                        yaw: std::f32::consts::PI, // Face +Z camera (-Z front rotated 180 deg)
                        state: backrooms_core::proto::EntityAiState::Stalk,
                        twitch: 0.0,
                        target_player: None,
                    },
                    EntityState {
                        id: 2,
                        kind: EntityKind::SkinStealer,
                        x: 0.10,
                        y: 0.0,
                        z: 0.0,
                        yaw: std::f32::consts::PI,
                        state: backrooms_core::proto::EntityAiState::Stalk,
                        twitch: 0.0,
                        target_player: None,
                    },
                    EntityState {
                        id: 3,
                        kind: EntityKind::Hound,
                        x: 2.15,
                        y: 0.0,
                        z: 0.35,
                        yaw: std::f32::consts::PI - 0.55,
                        state: backrooms_core::proto::EntityAiState::Stalk,
                        twitch: 0.0,
                        target_player: None,
                    },
                ];
                for e in &entities_list {
                    draw_entity(
                        gl,
                        su,
                        &self.textures,
                        &self.prims,
                        e,
                        [eye.x, eye.y, eye.z],
                        0.0,
                        0.0,
                        &mut vols,
                    );
                }
            } else if mode == 2 {
                // Phase 3 showcase: 4 distinct Hazmat Costumes + glowing floor Footprint Trails
                let mut vols = Vec::new();
                let mut stamps = Vec::new();
                let lineup: [(u32, u32, f32, f32); 4] = [
                    (0, 2, -2.55, 0.35), // Classic Yellow + Amber Flare footprints
                    (5, 3, -0.85, 0.15), // Poolrooms Teal + Almond Cyan footprints
                    (6, 4, 0.85, -0.15), // Crimson Runner + Crimson Echo footprints
                    (7, 5, 2.55, -0.35), // Liminal Gold + Void Static footprints
                ];
                for (i, (skin_id, fp_id, px, yaw_off)) in lineup.into_iter().enumerate() {
                    let p = PlayerState {
                        id: 100 + i as u32,
                        name: format!("S{skin_id}"),
                        color: backrooms_core::proto::HazmatColor::HazardYellow,
                        x: px,
                        y: 1.66,
                        z: -0.65,
                        yaw: std::f32::consts::PI + yaw_off,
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
                        glowsticks: 3,
                        almond_waters: 1,
                        notes_found: 0,
                        distance_m: 12.0,
                        ping_ms: 15,
                        walk_phase: i as f32 * 0.9,
                        biome: BiomeId::Level0Lobby,
                    };
                    draw_hazmat_player_ex(
                        gl,
                        su,
                        &self.textures,
                        &self.prims,
                        &p,
                        0.0,
                        0.8,
                        &mut vols,
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                        skin_id,
                    );
                    for s in 0..5 {
                        let z = -0.10 + s as f32 * 0.56;
                        let is_left = s % 2 == 0;
                        let x = px + if is_left { -0.14 } else { 0.14 };
                        stamps.push(FootprintStamp {
                            x,
                            floor_y: 0.0,
                            z,
                            yaw: std::f32::consts::PI,
                            is_left,
                            born_sec: (s as f32) * 0.8,
                            style_id: fp_id,
                        });
                    }
                }
                draw_footprints(gl, su, &self.textures, &self.prims, &stamps, 3.6);
            } else {
                gl.disable(glow::CULL_FACE);
                let back_row: [(&glb::GpuPropMesh, f32, f32, f32, f32); 8] = [
                    (&self.prims.assets.barricaded_door, -5.6, -2.5, 0.0, 0.96),
                    (&self.prims.assets.roller_shutter_door, -4.1, -2.5, 0.0, 0.94),
                    (&self.prims.assets.worn_metal_rack, -2.6, -2.5, 0.0, 0.96),
                    (&self.prims.assets.dress_mannequin, -1.1, -2.4, 0.0, 1.0),
                    (&self.prims.assets.payphone, 0.25, -2.4, 0.0, 1.0),
                    (&self.prims.assets.road_barrier, 1.95, -2.4, 0.0, 1.0),
                    (&self.prims.assets.hospital_gurney, 3.85, -2.2, 0.30, 1.0),
                    (&self.prims.assets.wheelchair, 5.45, -2.1, -0.35, 1.0),
                ];
                for (mesh, x, z, ry, sc) in back_row {
                    let m = Mat4::translation(x, 0.0, z)
                        .mul(Mat4::rotate_y(ry))
                        .mul(Mat4::scale(sc, sc, sc));
                    mesh.draw(gl, su, &self.textures, &m, pbr);
                }
                let front_row: [(&glb::GpuPropMesh, f32, f32, f32, f32); 10] = [
                    (&self.prims.assets.tool_cart, -5.1, 0.65, 0.15, 1.0),
                    (&self.prims.assets.portable_generator, -3.55, 0.70, -0.25, 1.05),
                    (&self.prims.assets.power_box, -2.15, 0.75, 0.0, 1.0),
                    (&self.prims.assets.industrial_lamp, -0.95, 0.80, 0.0, 1.15),
                    (&self.prims.assets.wall_clock, 0.0, 1.15, 0.0, 1.45),
                    (&self.prims.assets.boombox, 0.95, 0.85, 0.0, 1.55),
                    (&self.prims.assets.creepy_puppet, 2.05, 0.72, -0.20, 1.08),
                    (&self.prims.assets.old_camcorder, 3.10, 0.95, 0.45, 2.1),
                    (&self.prims.assets.porcelain_mask, 4.00, 1.05, 0.0, 2.1),
                    (&self.prims.assets.megaphone, 4.95, 0.95, -0.45, 2.0),
                ];
                for (mesh, x, z, ry, sc) in front_row {
                    let m = Mat4::translation(x, 0.0, z)
                        .mul(Mat4::rotate_y(ry))
                        .mul(Mat4::scale(sc, sc, sc));
                    mesh.draw(gl, su, &self.textures, &m, pbr);
                }
                gl.enable(glow::CULL_FACE);
            }
            self.textures.bind(gl, MaterialId::SolidWhite);
            gl.bind_vertex_array(None);
        }
    }

    /// Reads the rendered frame as top-down RGBA8 bytes (flipped vertically from OpenGL bottom-up origin).
    pub fn read_pixels_rgba(&self) -> Vec<u8> {
        let row_bytes = (self.width * 4) as usize;
        let mut raw = vec![0u8; row_bytes * self.height as usize];
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            self.gl.finish();
            self.gl.read_pixels(
                0,
                0,
                self.width,
                self.height,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut raw)),
            );
        }
        let mut flipped = vec![0u8; raw.len()];
        let h = self.height as usize;
        for y in 0..h {
            let src = (h - 1 - y) * row_bytes;
            let dst = y * row_bytes;
            flipped[dst..dst + row_bytes].copy_from_slice(&raw[src..src + row_bytes]);
        }
        flipped
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            if let Some(ref pt) = self.post {
                pt.destroy(&self.gl);
            }
            self.particles.destroy(&self.gl);
            self.chunks.clear(&self.gl);
            self.prims.destroy(&self.gl);
            self.textures.destroy(&self.gl);
            self.gl.delete_vertex_array(self.empty_vao);
            self.gl.delete_program(self.post_prog);
            self.gl.delete_program(self.blur_prog);
            self.gl.delete_program(self.bloom_extract_prog);
            self.gl.delete_program(self.sky_prog);
            self.gl.delete_program(self.vol_prog);
            self.gl.delete_program(self.water_prog);
            self.gl.delete_program(self.scene_prog);
        }
    }
}

fn light_flicker(mode: LightMode, seed: f32, t: f32) -> f32 {
    match mode {
        LightMode::Dead => 0.0,
        LightMode::Steady => 1.0,
        LightMode::Hum => {
            0.94 + 0.06 * (t * 7.5 + seed).sin() * (t * 19.3 + seed * 1.7).cos()
        }
        LightMode::Flicker => {
            let p = (t * 4.2 + seed).sin() + 0.65 * (t * 13.7 + seed * 2.1).sin() + 0.45 * (t * 29.0 + seed * 0.7).cos();
            if p < -1.15 {
                0.14
            } else if p < -0.55 {
                0.55
            } else {
                1.0
            }
        }
        LightMode::Strobe => {
            let s = (t * 6.5 + seed * 0.25).sin();
            if s > 0.15 { 1.25 } else { 0.22 }
        }
    }
}

fn surface_floor_y(world: &mut WorldCache, x: f32, z: f32) -> f32 {
    let biome = world.biome_at_world(x, z);
    if matches!(biome, BiomeId::Poolrooms | BiomeId::Level7Thalassophobia | BiomeId::Level97Lighthouse) {
        if world.tile_at_world(x, z) == TileType::ShallowWater {
            POOL_WATER_Y - 0.14
        } else {
            POOL_DECK_Y
        }
    } else {
        0.0
    }
}

pub fn init() {}
