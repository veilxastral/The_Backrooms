//! Studio-grade smooth-shaded 3D characters, all 6 canonical entities, all 28 world props,
//! pickups, objectives, contact shadows, and volumetric shaft models.

use crate::chunk_mesh::Vertex;
use crate::glb::PropAssetBank;
use crate::rig::{
    eval_humanoid_rig, eval_quadruped_rig, eval_secondary_chain, sample_hazmat_locomotion,
    sample_humanoid_clip, AnimClip, HumanoidDimensions, HumanoidPose,
};
use crate::shaders::{SceneUniforms, VolUniforms};
use crate::textures::{MaterialId, TextureAtlas};
use backrooms_core::math::Mat4;
use backrooms_core::proto::{
    EntityAiState, EntityKind, EntityState, ExitGateState, FlareState, FuseState, PingMarker,
    PlayerState, QuickPingKind,
};
use backrooms_core::world::{BiomeId, LightSpec, PickupSpawn, PropKind, PropSpec, SpawnItemKind};
use glow::HasContext;
use std::f32::consts::{PI, TAU};

pub use crate::rig::rotate_z;

pub struct PrimitiveMesh {
    pub vao: glow::VertexArray,
    pub vbo: glow::Buffer,
    pub ebo: glow::Buffer,
    pub index_count: i32,
}

impl PrimitiveMesh {
    pub unsafe fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
            gl.delete_buffer(self.ebo);
        }
    }
}

pub struct Primitives {
    pub cube: PrimitiveMesh,
    pub cylinder: PrimitiveMesh,
    pub sphere: PrimitiveMesh,
    pub quad: PrimitiveMesh,
    pub vol_cone: PrimitiveMesh,
    pub smiler_grin: PrimitiveMesh,
    pub diamond: PrimitiveMesh,
    // Studio-grade smooth-shaded high-detail v2.0 / v3.0 primitives
    pub rounded_box: PrimitiveMesh,
    pub capsule: PrimitiveMesh,
    pub cone: PrimitiveMesh,
    pub torus: PrimitiveMesh,
    pub arch_tube: PrimitiveMesh,
    pub lathe_bottle: PrimitiveMesh,
    pub open_sleeve: PrimitiveMesh,
    pub lathe_balloon: PrimitiveMesh,
    pub lathe_lamp: PrimitiveMesh,
    pub lathe_gravestone: PrimitiveMesh,
    pub lathe_torso: PrimitiveMesh,
    pub shadow_disc: PrimitiveMesh,
    // All 17 verified CC0 1.0 Poly Haven baked PBR prop assets (~2.42 MiB raw)
    pub assets: PropAssetBank,
}

impl Primitives {
    pub unsafe fn create(gl: &glow::Context) -> Result<Self, String> {
        unsafe {
            Ok(Self {
                cube: upload_mesh(gl, &build_cube())?,
                cylinder: upload_mesh(gl, &build_cylinder(18))?,
                sphere: upload_mesh(gl, &build_sphere(16, 12))?,
                quad: upload_mesh(gl, &build_quad())?,
                vol_cone: upload_mesh(gl, &build_open_cone(20))?,
                smiler_grin: upload_mesh(gl, &build_smiler_grin())?,
                diamond: upload_mesh(gl, &build_diamond())?,
                rounded_box: upload_mesh(gl, &build_rounded_box(0.14, 3))?,
                capsule: upload_mesh(gl, &build_capsule(14, 5, 0.50, 1.0))?,
                cone: upload_mesh(gl, &build_cone(16))?,
                torus: upload_mesh(gl, &build_torus(22, 10, 0.42, 0.08, TAU))?,
                arch_tube: upload_mesh(gl, &build_arch_tube(18, 10, 0.50, 0.055))?,
                lathe_bottle: upload_mesh(gl, &build_lathe(18, &BOTTLE_PROFILE))?,
                open_sleeve: upload_mesh(gl, &build_open_sleeve(18, 0.485, 0.36))?,
                lathe_balloon: upload_mesh(gl, &build_lathe(18, &BALLOON_PROFILE))?,
                lathe_lamp: upload_mesh(gl, &build_lathe(14, &LAMP_PROFILE))?,
                lathe_gravestone: upload_mesh(gl, &build_gravestone())?,
                lathe_torso: upload_mesh(gl, &build_lathe(18, &TORSO_PROFILE))?,
                shadow_disc: upload_mesh(gl, &build_disc(20))?,
                assets: PropAssetBank::load(gl)?,
            })
        }
    }

    pub unsafe fn destroy(&self, gl: &glow::Context) {
        unsafe {
            self.cube.destroy(gl);
            self.cylinder.destroy(gl);
            self.sphere.destroy(gl);
            self.quad.destroy(gl);
            self.vol_cone.destroy(gl);
            self.smiler_grin.destroy(gl);
            self.diamond.destroy(gl);
            self.rounded_box.destroy(gl);
            self.capsule.destroy(gl);
            self.cone.destroy(gl);
            self.torus.destroy(gl);
            self.arch_tube.destroy(gl);
            self.lathe_bottle.destroy(gl);
            self.open_sleeve.destroy(gl);
            self.lathe_balloon.destroy(gl);
            self.lathe_lamp.destroy(gl);
            self.lathe_gravestone.destroy(gl);
            self.lathe_torso.destroy(gl);
            self.shadow_disc.destroy(gl);
            self.assets.destroy(gl);
        }
    }
}

/// Exact inverse-transpose upper-3x3 matrix for lighting normals (supports non-uniform scale).
pub fn normal_mat3(m: &Mat4) -> [f32; 9] {
    let a = &m.0;
    let c0 = [a[0], a[1], a[2]];
    let c1 = [a[4], a[5], a[6]];
    let c2 = [a[8], a[9], a[10]];
    let cross = |u: [f32; 3], v: [f32; 3]| {
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    };
    let cof0 = cross(c1, c2);
    let cof1 = cross(c2, c0);
    let cof2 = cross(c0, c1);
    let det = c0[0] * cof0[0] + c0[1] * cof0[1] + c0[2] * cof0[2];
    if det.abs() < 1e-8 {
        return [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    }
    let inv = 1.0 / det;
    [
        cof0[0] * inv, cof0[1] * inv, cof0[2] * inv,
        cof1[0] * inv, cof1[1] * inv, cof1[2] * inv,
        cof2[0] * inv, cof2[1] * inv, cof2[2] * inv,
    ]
}

#[inline]
fn trs(pos: [f32; 3], rx: f32, ry: f32, rz: f32, scl: [f32; 3]) -> Mat4 {
    Mat4::translation(pos[0], pos[1], pos[2])
        .mul(Mat4::rotate_y(ry))
        .mul(Mat4::rotate_x(rx))
        .mul(rotate_z(rz))
        .mul(Mat4::scale(scl[0], scl[1], scl[2]))
}

#[derive(Clone, Copy)]
pub struct DrawStyle {
    pub mat: MaterialId,
    pub tint: [f32; 3],
    pub emissive: [f32; 3],
    pub emissive_strength: f32,
    pub rough: f32, // < 0 uses ORM texture
    pub metal: f32, // < 0 uses ORM texture
    pub unlit: bool,
    pub alpha: f32,
}

impl Default for DrawStyle {
    fn default() -> Self {
        Self {
            mat: MaterialId::SolidWhite,
            tint: [1.0, 1.0, 1.0],
            emissive: [0.0, 0.0, 0.0],
            emissive_strength: 0.0,
            rough: 0.55,
            metal: 0.0,
            unlit: false,
            alpha: 1.0,
        }
    }
}

#[inline]
fn solid(tint: [f32; 3], rough: f32, metal: f32) -> DrawStyle {
    DrawStyle {
        mat: MaterialId::SolidWhite,
        tint,
        rough,
        metal,
        ..Default::default()
    }
}

#[inline]
fn glow_style(col: [f32; 3], strength: f32) -> DrawStyle {
    DrawStyle {
        tint: col,
        emissive: col,
        emissive_strength: strength,
        unlit: true,
        ..Default::default()
    }
}

pub unsafe fn draw_mesh(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    mesh: &PrimitiveMesh,
    model: &Mat4,
    style: DrawStyle,
) {
    unsafe {
        atlas.bind(gl, style.mat);
        gl.uniform_matrix_4_f32_slice(u.model.as_ref(), false, &model.0);
        let nm = normal_mat3(model);
        gl.uniform_matrix_3_f32_slice(u.normal_mat.as_ref(), false, &nm);
        gl.uniform_2_f32(u.uv_scale.as_ref(), 1.0, 1.0);
        gl.uniform_2_f32(u.uv_offset.as_ref(), 0.0, 0.0);
        gl.uniform_3_f32(u.tint.as_ref(), style.tint[0], style.tint[1], style.tint[2]);
        gl.uniform_3_f32(u.emissive_color.as_ref(), style.emissive[0], style.emissive[1], style.emissive[2]);
        gl.uniform_1_f32(u.emissive_strength.as_ref(), style.emissive_strength);
        gl.uniform_1_f32(u.alpha.as_ref(), style.alpha);
        gl.uniform_1_f32(u.use_vertex_color.as_ref(), 0.0);
        gl.uniform_1_f32(u.roughness_override.as_ref(), style.rough);
        gl.uniform_1_f32(u.metalness_override.as_ref(), style.metal);
        gl.uniform_1_f32(u.unlit.as_ref(), if style.unlit { 1.0 } else { 0.0 });
        gl.uniform_1_f32(u.is_pool_tile.as_ref(), 0.0);
        gl.uniform_1_f32(u.is_wet_floor.as_ref(), 0.0);
        gl.uniform_1_f32(u.normal_strength.as_ref(), if style.mat == MaterialId::SolidWhite { 0.0 } else { 0.85 });

        gl.bind_vertex_array(Some(mesh.vao));
        gl.draw_elements(glow::TRIANGLES, mesh.index_count, glow::UNSIGNED_INT, 0);
    }
}

pub unsafe fn draw_vol_mesh(
    gl: &glow::Context,
    u: &VolUniforms,
    mesh: &PrimitiveMesh,
    model: &Mat4,
    color: [f32; 3],
    opacity: f32,
    edge_power: f32,
) {
    unsafe {
        gl.uniform_matrix_4_f32_slice(u.model.as_ref(), false, &model.0);
        let nm = normal_mat3(model);
        gl.uniform_matrix_3_f32_slice(u.normal_mat.as_ref(), false, &nm);
        gl.uniform_3_f32(u.color.as_ref(), color[0], color[1], color[2]);
        gl.uniform_1_f32(u.opacity.as_ref(), opacity);
        gl.uniform_1_f32(u.edge_power.as_ref(), edge_power);
        gl.bind_vertex_array(Some(mesh.vao));
        gl.draw_elements(glow::TRIANGLES, mesh.index_count, glow::UNSIGNED_INT, 0);
    }
}

/// Queue a volumetric cone beam (collected during opaque pass, rendered later with additive blend).
pub struct VolItem {
    pub model: Mat4,
    pub color: [f32; 3],
    pub opacity: f32,
    pub edge_power: f32,
    pub use_diamond: bool,
    pub use_sphere: bool,
}

/// Soft concentric grounded contact shadow disc (rendered immediately via brief alpha blend).
pub unsafe fn draw_contact_shadow(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    x: f32,
    floor_y: f32,
    z: f32,
    radius_x: f32,
    radius_z: f32,
    strength: f32,
) {
    let s = strength.clamp(0.05, 0.85);
    unsafe {
        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        gl.depth_mask(false);
        for (scale, a_mult, dy) in [(1.18f32, 0.24f32, 0.008f32), (0.82, 0.36, 0.011), (0.48, 0.48, 0.014)] {
            let m = trs([x, floor_y + dy, z], 0.0, 0.0, 0.0, [radius_x * scale * 2.0, 1.0, radius_z * scale * 2.0]);
            draw_mesh(
                gl,
                u,
                atlas,
                &prims.shadow_disc,
                &m,
                DrawStyle {
                    tint: [0.01, 0.01, 0.015],
                    unlit: true,
                    alpha: s * a_mult,
                    emissive_strength: 0.0,
                    ..Default::default()
                },
            );
        }
        gl.depth_mask(true);
        gl.disable(glow::BLEND);
    }
}

/// Helper: draws a smooth limb capsule spanning downward from origin by `len` with diameter `dia`.
#[inline]
unsafe fn draw_limb(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    joint: &Mat4,
    len: f32,
    dia: f32,
    style: DrawStyle,
) {
    let m = joint.mul(trs([0.0, -len * 0.5, 0.0], 0.0, 0.0, 0.0, [dia, len, dia]));
    unsafe { draw_mesh(gl, u, atlas, &prims.capsule, &m, style) };
}

/// Unified dispatcher rendering ANY of the 6 canonical Backrooms entities with grounded shadows.
pub unsafe fn draw_entity(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    e: &EntityState,
    cam_pos: [f32; 3],
    floor_y: f32,
    time_sec: f32,
    vols: &mut Vec<VolItem>,
) {
    match e.kind {
        EntityKind::Bacteria => unsafe { draw_bacteria(gl, u, atlas, prims, e, floor_y, time_sec) },
        EntityKind::Smiler => unsafe {
            gl.disable(glow::CULL_FACE);
            draw_smiler(gl, u, atlas, prims, e, cam_pos, floor_y, time_sec, vols);
            gl.enable(glow::CULL_FACE);
        },
        EntityKind::Hound => unsafe { draw_hound(gl, u, atlas, prims, e, floor_y, time_sec) },
        EntityKind::Partygoer => unsafe { draw_partygoer(gl, u, atlas, prims, e, floor_y, time_sec, vols) },
        EntityKind::SkinStealer => unsafe { draw_skin_stealer(gl, u, atlas, prims, e, floor_y, time_sec) },
        EntityKind::PlushDino => unsafe { draw_plush_dino(gl, u, atlas, prims, e, floor_y, time_sec, vols) },
    }
}

/// High-detail articulated Hazmat Explorer teammate with contoured bio-suit, brass helmet collar,
/// curved reflective visor, dual O2 tanks w/ pressure gauge & breathing hose, utility pouches & flashlight.
pub unsafe fn draw_hazmat_player(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    p: &PlayerState,
    floor_y: f32,
    time_sec: f32,
    vols: &mut Vec<VolItem>,
) {
    let crouch_blend = if p.crouching { 1.0 } else { 0.0 };
    unsafe {
        draw_hazmat_player_ex(gl, u, atlas, prims, p, floor_y, time_sec, vols, crouch_blend, 0.0, 0.0, 0.0);
    }
}

/// Extended articulated Hazmat Explorer renderer with smooth crouch, jump/fall airtime, and landing dip blending.
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_hazmat_player_ex(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    p: &PlayerState,
    floor_y: f32,
    time_sec: f32,
    vols: &mut Vec<VolItem>,
    crouch_blend: f32,
    air_factor: f32,
    vy: f32,
    land_dip: f32,
) {
    let suit = p.color.rgb();
    let suit_shadow = [suit[0] * 0.80, suit[1] * 0.80, suit[2] * 0.82];
    let dark_trim = [0.10, 0.11, 0.12];
    let rubber_col = [0.07, 0.075, 0.085];
    let brass_col = [0.76, 0.58, 0.24];
    let tank_col = [0.80, 0.78, 0.72];

    let speed = (p.vx * p.vx + p.vz * p.vz).sqrt();
    let seed = p.id as f32 * 3.17;
    let air_clamped = air_factor.clamp(0.0, 1.0);

    let pose: HumanoidPose = sample_hazmat_locomotion(
        p.walk_phase,
        speed,
        p.sprinting,
        crouch_blend,
        air_clamped,
        vy,
        land_dip,
        p.downed,
        time_sec,
        seed,
    );

    // Aim right arm smoothly toward camera pitch when flashlight is active
    let mut final_pose = pose;
    if !p.downed && p.flashlight_on {
        final_pose.r_arm_rot = [PI * 0.44 + p.pitch * 0.55, -0.06, 0.12];
        final_pose.r_forearm_rot = [0.14, 0.0, 0.0];
        final_pose.r_hand_rot = [0.08, 0.0, 0.0];
    }
    final_pose.head_rot[0] += p.pitch * 0.42;

    let jump_lift = if !p.downed { (p.y - floor_y - 1.66).max(0.0) } else { 0.0 };
    let eff_air = air_clamped.max((jump_lift / 0.35).clamp(0.0, 1.0));
    let root = Mat4::translation(p.x, floor_y + jump_lift, p.z).mul(Mat4::rotate_y(-p.yaw));
    let rig = eval_humanoid_rig(root, &HumanoidDimensions::HAZMAT, &final_pose);

    let suit_style = solid(suit, 0.52, 0.06);
    let suit_rib = solid(suit_shadow, 0.62, 0.04);
    let trim_style = DrawStyle { mat: MaterialId::PropMetal, tint: dark_trim, rough: 0.55, metal: 0.30, ..Default::default() };
    let brass_style = DrawStyle { mat: MaterialId::PropMetal, tint: brass_col, rough: 0.28, metal: 0.90, ..Default::default() };
    let rubber_style = solid(rubber_col, 0.72, 0.08);
    let tank_style = DrawStyle { mat: MaterialId::PropMetal, tint: tank_col, rough: 0.26, metal: 0.78, ..Default::default() };

    unsafe {
        // Grounded soft contact shadow (widens and softens subtly while airborne)
        let shadow_r = (if p.downed { 0.78 } else { 0.46 }) * (1.0 + eff_air * 0.22);
        let shadow_s = 0.62 * (1.0 - eff_air * 0.48);
        draw_contact_shadow(gl, u, atlas, prims, p.x, floor_y, p.z, shadow_r, shadow_r, shadow_s);

        // Pelvis + continuous abdomen bridge + utility belt + 4 tactical pouches
        draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.pelvis.mul(trs([0.0, 0.02, 0.0], 0.0, 0.0, 0.0, [0.36, 0.22, 0.24])), suit_style);
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.pelvis.mul(trs([0.0, 0.16, 0.0], 0.0, 0.0, 0.0, [0.34, 0.28, 0.24])), suit_rib);
        draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.pelvis.mul(trs([0.0, 0.11, 0.0], 0.0, 0.0, 0.0, [0.40, 0.075, 0.27])), trim_style);
        for (px, pz) in [(-0.17f32, -0.10f32), (0.17, -0.10), (-0.18, 0.08), (0.18, 0.08)] {
            draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.pelvis.mul(trs([px, 0.09, pz], 0.0, 0.0, 0.0, [0.08, 0.11, 0.07])), rubber_style);
        }
        // Center belt buckle
        draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.pelvis.mul(trs([0.0, 0.11, -0.14], 0.0, 0.0, 0.0, [0.08, 0.06, 0.03])), brass_style);

        // Contoured bio-suit torso anchored down into waist (zero waist gap!) + chest harness straps
        draw_mesh(gl, u, atlas, &prims.lathe_torso, &rig.spine.mul(trs([0.0, -0.22, 0.0], 0.0, 0.0, 0.0, [0.49, 0.74, 0.35])), suit_style);
        draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.chest.mul(trs([0.0, -0.08, -0.155], 0.0, 0.0, 0.0, [0.16, 0.12, 0.04])), trim_style);
        // Radio chest lamp glint
        draw_mesh(gl, u, atlas, &prims.sphere, &rig.chest.mul(trs([0.05, -0.06, -0.178], 0.0, 0.0, 0.0, [0.026, 0.026, 0.02])), glow_style([0.22, 0.96, 0.50], 2.2));
        for sx in [-0.125f32, 0.125] {
            draw_mesh(gl, u, atlas, &prims.capsule, &rig.chest.mul(trs([sx, -0.10, -0.135], 0.05, 0.0, 0.0, [0.048, 0.36, 0.03])), rubber_style);
            draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.chest.mul(trs([sx * 1.4, 0.02, 0.0], 0.0, 0.0, sx * -0.9, [0.15, 0.07, 0.22])), suit_rib);
        }

        // Oxygen backpack housing + twin capsule tanks + brass valves + gauge + curved hose
        draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.chest.mul(trs([0.0, -0.12, 0.19], 0.0, 0.0, 0.0, [0.34, 0.42, 0.12])), trim_style);
        for sx in [-0.095f32, 0.095] {
            draw_mesh(gl, u, atlas, &prims.capsule, &rig.chest.mul(trs([sx, -0.12, 0.275], 0.0, 0.0, 0.0, [0.135, 0.46, 0.135])), tank_style);
            // Brass top valve manifold + collar band
            draw_mesh(gl, u, atlas, &prims.cylinder, &rig.chest.mul(trs([sx, 0.12, 0.275], 0.0, 0.0, 0.0, [0.06, 0.055, 0.06])), brass_style);
            draw_mesh(gl, u, atlas, &prims.torus, &rig.chest.mul(trs([sx, -0.02, 0.275], PI * 0.5, 0.0, 0.0, [0.165, 0.165, 0.14])), rubber_style);
        }
        // Cross manifold + pressure gauge dial
        draw_mesh(gl, u, atlas, &prims.cylinder, &rig.chest.mul(trs([0.0, 0.135, 0.275], 0.0, 0.0, PI * 0.5, [0.036, 0.22, 0.036])), brass_style);
        draw_mesh(gl, u, atlas, &prims.cylinder, &rig.chest.mul(trs([0.0, 0.16, 0.30], PI * 0.5, 0.0, 0.0, [0.055, 0.025, 0.055])), solid([0.92, 0.94, 0.90], 0.25, 0.1));
        // Curved rubber breathing hose looping from right tank over shoulder to helmet chin
        draw_mesh(gl, u, atlas, &prims.arch_tube, &rig.chest.mul(trs([0.125, 0.10, 0.08], 0.0, PI * 0.5, 0.0, [0.39, 0.26, 0.26])), rubber_style);

        // Status LED beacon on backpack (green OK / blinking red when downed)
        let led_col = if p.downed {
            if (time_sec * 6.0).sin() > 0.0 { [1.0, 0.15, 0.08] } else { [0.22, 0.02, 0.02] }
        } else {
            [0.18, 0.96, 0.45]
        };
        draw_mesh(gl, u, atlas, &prims.sphere, &rig.chest.mul(trs([0.0, 0.04, 0.268], 0.0, 0.0, 0.0, [0.06, 0.06, 0.05])), glow_style(led_col, 2.8));

        // Circular brass helmet collar seal + smooth dome helmet + curved dark visor w/ chin rim light
        draw_mesh(gl, u, atlas, &prims.torus, &rig.neck.mul(trs([0.0, -0.02, 0.0], 0.0, 0.0, 0.0, [0.28, 0.22, 0.28])), brass_style);
        draw_mesh(gl, u, atlas, &prims.sphere, &rig.head.mul(trs([0.0, 0.06, 0.0], 0.0, 0.0, 0.0, [0.31, 0.34, 0.32])), suit_style);
        draw_mesh(gl, u, atlas, &prims.torus, &rig.head.mul(trs([0.0, 0.06, -0.10], PI * 0.5, 0.0, 0.0, [0.26, 0.14, 0.21])), trim_style);
        draw_mesh(
            gl,
            u,
            atlas,
            &prims.sphere,
            &rig.head.mul(trs([0.0, 0.06, -0.105], 0.0, 0.0, 0.0, [0.245, 0.195, 0.135])),
            DrawStyle {
                tint: [0.05, 0.08, 0.11],
                emissive: [0.96, 0.72, 0.36],
                emissive_strength: 0.20,
                rough: 0.07,
                metal: 0.88,
                ..Default::default()
            },
        );
        // Subtle warm internal chin-light rim inside visor bottom
        draw_mesh(
            gl,
            u,
            atlas,
            &prims.sphere,
            &rig.head.mul(trs([0.0, -0.015, -0.14], 0.0, 0.0, 0.0, [0.09, 0.022, 0.04])),
            glow_style([1.0, 0.78, 0.42], 0.85),
        );

        // Articulated legs: thigh -> knee pad -> shin -> ribbed boot
        for (thigh, shin, foot) in [(rig.l_thigh, rig.l_shin, rig.l_foot), (rig.r_thigh, rig.r_shin, rig.r_foot)] {
            draw_limb(gl, u, atlas, prims, &thigh, HumanoidDimensions::HAZMAT.thigh_len, 0.215, suit_style);
            draw_mesh(gl, u, atlas, &prims.rounded_box, &shin.mul(trs([0.0, 0.01, -0.085], 0.0, 0.0, 0.0, [0.135, 0.12, 0.06])), rubber_style);
            draw_limb(gl, u, atlas, prims, &shin, HumanoidDimensions::HAZMAT.shin_len, 0.19, suit_style);
            // Boot ankle cuff + treaded boot sole
            draw_mesh(gl, u, atlas, &prims.torus, &foot.mul(trs([0.0, 0.09, 0.0], 0.0, 0.0, 0.0, [0.175, 0.16, 0.175])), suit_rib);
            draw_mesh(gl, u, atlas, &prims.rounded_box, &foot.mul(trs([0.0, 0.055, -0.045], 0.0, 0.0, 0.0, [0.175, 0.115, 0.295])), trim_style);
        }

        // Articulated left arm: upper arm -> elbow cuff -> forearm -> glove
        draw_limb(gl, u, atlas, prims, &rig.l_upper_arm, HumanoidDimensions::HAZMAT.upper_arm_len, 0.155, suit_style);
        draw_mesh(gl, u, atlas, &prims.sphere, &rig.l_forearm.mul(Mat4::scale(0.135, 0.135, 0.135)), suit_rib);
        draw_limb(gl, u, atlas, prims, &rig.l_forearm, HumanoidDimensions::HAZMAT.forearm_len, 0.14, suit_style);
        draw_mesh(gl, u, atlas, &prims.torus, &rig.l_hand.mul(trs([0.0, 0.03, 0.0], 0.0, 0.0, 0.0, [0.125, 0.11, 0.125])), rubber_style);
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.l_hand.mul(trs([0.0, -0.055, 0.0], 0.0, 0.0, 0.0, [0.105, 0.125, 0.115])), trim_style);

        // Articulated right arm holding ergonomic heavy-duty flashlight
        draw_limb(gl, u, atlas, prims, &rig.r_upper_arm, HumanoidDimensions::HAZMAT.upper_arm_len, 0.155, suit_style);
        draw_mesh(gl, u, atlas, &prims.sphere, &rig.r_forearm.mul(Mat4::scale(0.135, 0.135, 0.135)), suit_rib);
        draw_limb(gl, u, atlas, prims, &rig.r_forearm, HumanoidDimensions::HAZMAT.forearm_len, 0.14, suit_style);
        draw_mesh(gl, u, atlas, &prims.torus, &rig.r_hand.mul(trs([0.0, 0.03, 0.0], 0.0, 0.0, 0.0, [0.125, 0.11, 0.125])), rubber_style);
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.r_hand.mul(trs([0.0, -0.055, 0.0], 0.0, 0.0, 0.0, [0.105, 0.125, 0.115])), trim_style);

        // Sculpted tactical aluminum flashlight body + flared bezel head + reflector lens
        let fl_body = rig.r_hand.mul(trs([0.0, -0.10, -0.04], 0.0, 0.0, 0.0, [0.052, 0.22, 0.052]));
        draw_mesh(gl, u, atlas, &prims.capsule, &fl_body, DrawStyle { mat: MaterialId::PropMetal, tint: [0.15, 0.16, 0.18], rough: 0.30, metal: 0.92, ..Default::default() });
        let fl_head = rig.r_hand.mul(trs([0.0, -0.22, -0.04], PI, 0.0, 0.0, [0.082, 0.075, 0.082]));
        draw_mesh(gl, u, atlas, &prims.cone, &fl_head, DrawStyle { mat: MaterialId::PropMetal, tint: [0.22, 0.23, 0.26], rough: 0.25, metal: 0.95, ..Default::default() });

        if p.flashlight_on && p.battery > 0.5 && !p.downed {
            let lens_m = rig.r_hand.mul(trs([0.0, -0.255, -0.04], 0.0, 0.0, 0.0, [0.068, 0.018, 0.068]));
            draw_mesh(gl, u, atlas, &prims.cylinder, &lens_m, glow_style([1.0, 0.95, 0.80], 4.2));
            let cone_m = rig.r_hand
                .mul(Mat4::translation(0.0, -2.12, -0.04))
                .mul(Mat4::rotate_x(PI))
                .mul(Mat4::scale(1.45, 3.7, 1.45));
            vols.push(VolItem {
                model: cone_m,
                color: [1.0, 0.94, 0.76],
                opacity: 0.14,
                edge_power: 1.8,
                use_diamond: false,
                use_sphere: false,
            });
        }
    }
}

/// The Bacteria / Howler: terrifying ~2.7m tall organic-wire horror with crooked ribcage struts,
/// writhing secondary shoulder tendrils, elongated spider arms, splayed claws, and gaunt skull.
pub unsafe fn draw_bacteria(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    e: &EntityState,
    floor_y: f32,
    time_sec: f32,
) {
    let chase = matches!(e.state, EntityAiState::Chase);
    let freq = if chase { 14.5 } else { 4.2 };
    let seed = e.id as f32 * 7.31;
    let jit = |s: f32| {
        ((time_sec * freq + seed + s).sin() * 0.5 + (time_sec * freq * 2.17 + s * 3.1).cos() * 0.5)
            * (0.07 + e.twitch * 0.24 + if chase { 0.14 } else { 0.0 })
    };

    let mut pose = sample_humanoid_clip(AnimClip::from_ai_state(e.state), time_sec * if chase { 9.2 } else { 3.3 } + seed, time_sec, seed);
    pose.spine_rot[2] += 0.10 + jit(2.1) * 0.45;
    pose.head_rot[2] += -0.22 + jit(9.9) * 0.9;
    pose.head_rot[0] += jit(7.7) * 0.4;
    pose.l_arm_rot[0] += jit(4.1) * 0.4;
    pose.r_arm_rot[0] += jit(8.2) * 0.4;

    let root = Mat4::translation(e.x, floor_y, e.z).mul(Mat4::rotate_y(-e.yaw + jit(0.3) * 0.5));
    let rig = eval_humanoid_rig(root, &HumanoidDimensions::BACTERIA, &pose);

    let wire_style = DrawStyle { mat: MaterialId::L2Steel, tint: [0.068, 0.062, 0.056], rough: 0.72, metal: 0.24, ..Default::default() };
    let dark_joint = solid([0.036, 0.033, 0.032], 0.84, 0.12);
    let eye_col = if chase { [1.0, 0.82, 0.56] } else { [0.88, 0.86, 0.78] };

    unsafe {
        draw_contact_shadow(gl, u, atlas, prims, e.x, floor_y, e.z, 0.56, 0.56, 0.68);

        // Multi-segment curved crooked spine & asymmetric ribcage wire cluster (continuous waist bridge)
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.pelvis.mul(trs([0.0, 0.14, 0.0], 0.0, 0.0, 0.06, [0.22, 0.44, 0.16])), dark_joint);
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.spine.mul(trs([0.0, 0.02, 0.0], 0.0, 0.0, 0.0, [0.105, 0.78, 0.095])), wire_style);
        draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.chest.mul(trs([0.0, -0.10, 0.0], 0.06, 0.24, -0.12, [0.28, 0.44, 0.14])), dark_joint);
        // Jagged organic ribcage wire struts
        for (oy, ang_z, len, dx) in [(-0.22f32, 0.85f32, 0.56f32, -0.12f32), (-0.08, -0.78, 0.68, 0.14), (0.04, 1.32, 0.74, 0.04), (0.14, -1.18, 0.62, -0.06)] {
            draw_mesh(gl, u, atlas, &prims.capsule, &rig.chest.mul(trs([dx, oy, 0.03], 0.12, 0.0, ang_z, [0.042, len, 0.042])), wire_style);
        }

        // Writhing secondary shoulder tendrils (4-segment sinusoidal lag chains!)
        for (sx, base_rz, phase_o) in [(-0.22f32, -0.58f32, 0.0f32), (-0.12, -0.28, 2.1), (0.20, 0.54, 4.3), (0.10, 0.30, 5.8)] {
            let anchor = rig.chest.mul(Mat4::translation(sx, 0.08, 0.06));
            let chain = eval_secondary_chain::<4>(anchor, 0.19, 0.24, base_rz, 0.28, 0.34, if chase { 9.5 } else { 3.6 }, time_sec, seed + phase_o, true);
            for (i, seg) in chain.iter().enumerate() {
                let d = 0.044 - i as f32 * 0.008;
                draw_mesh(gl, u, atlas, &prims.capsule, &seg.mul(trs([0.0, 0.095, 0.0], 0.0, 0.0, 0.0, [d, 0.22, d])), wire_style);
            }
        }

        // Elongated jointed legs + knee knots + splayed 3-claw feet
        for (thigh, shin, foot) in [(rig.l_thigh, rig.l_shin, rig.l_foot), (rig.r_thigh, rig.r_shin, rig.r_foot)] {
            draw_limb(gl, u, atlas, prims, &thigh, HumanoidDimensions::BACTERIA.thigh_len, 0.092, wire_style);
            draw_mesh(gl, u, atlas, &prims.sphere, &shin.mul(Mat4::scale(0.115, 0.115, 0.115)), dark_joint);
            draw_limb(gl, u, atlas, prims, &shin, HumanoidDimensions::BACTERIA.shin_len, 0.068, wire_style);
            for c_ang in [-0.42f32, 0.0, 0.42] {
                draw_mesh(gl, u, atlas, &prims.cone, &foot.mul(trs([c_ang * 0.09, 0.01, -0.10], -PI * 0.46, c_ang, 0.0, [0.038, 0.25, 0.038])), dark_joint);
            }
        }

        // Hyper-long spider-like arms + curved claw fingers
        for (ua, fa, hand) in [(rig.l_upper_arm, rig.l_forearm, rig.l_hand), (rig.r_upper_arm, rig.r_forearm, rig.r_hand)] {
            draw_limb(gl, u, atlas, prims, &ua, HumanoidDimensions::BACTERIA.upper_arm_len, 0.050, wire_style);
            draw_mesh(gl, u, atlas, &prims.sphere, &fa.mul(Mat4::scale(0.082, 0.082, 0.082)), dark_joint);
            draw_limb(gl, u, atlas, prims, &fa, HumanoidDimensions::BACTERIA.forearm_len, 0.038, wire_style);
            for f in [-0.38f32, -0.12, 0.14, 0.40] {
                draw_mesh(gl, u, atlas, &prims.cone, &hand.mul(trs([f * 0.10, -0.13, -0.02], PI + 0.30, 0.0, f * 0.65, [0.020, 0.28, 0.020])), dark_joint);
            }
        }

        // Gaunt tilted skull with hollow eye pits, gaping jaw, crooked antlers & pinpoint glints
        draw_mesh(gl, u, atlas, &prims.sphere, &rig.head.mul(trs([0.0, 0.10, -0.02], 0.0, 0.0, 0.0, [0.22, 0.30, 0.22])), dark_joint);
        // Gaping elongated jaw
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.head.mul(trs([0.0, -0.08, -0.06], 0.38 + jit(5.1) * 0.5, 0.0, 0.0, [0.10, 0.20, 0.09])), wire_style);
        // Hollow recessed dark eye pits
        for sx in [-0.052f32, 0.055] {
            draw_mesh(gl, u, atlas, &prims.sphere, &rig.head.mul(trs([sx, 0.10, -0.105], 0.0, 0.0, 0.0, [0.055, 0.065, 0.04])), solid([0.008, 0.008, 0.010], 0.95, 0.0));
            draw_mesh(gl, u, atlas, &prims.sphere, &rig.head.mul(trs([sx, 0.10, -0.122], 0.0, 0.0, 0.0, [0.022, 0.018, 0.018])), glow_style(eye_col, if chase { 3.8 } else { 2.0 }));
        }
        // Crooked wire antlers erupting off skull
        draw_mesh(gl, u, atlas, &prims.arch_tube, &rig.head.mul(trs([-0.12, 0.22, 0.0], 0.15, 0.4, 0.72, [0.28, 0.34, 0.28])), wire_style);
        draw_mesh(gl, u, atlas, &prims.arch_tube, &rig.head.mul(trs([0.13, 0.18, 0.02], -0.12, -0.35, -0.68, [0.24, 0.30, 0.24])), wire_style);
    }
}

/// The Smiler: layered void cloak/shadow vortex, orbiting dark shards, blinking predatory eyes,
/// and 18 individually sculpted curved upper & lower luminescent fangs along a wide crescent!
pub unsafe fn draw_smiler(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    e: &EntityState,
    cam_pos: [f32; 3],
    floor_y: f32,
    time_sec: f32,
    vols: &mut Vec<VolItem>,
) {
    let dx = cam_pos[0] - e.x;
    let dz = cam_pos[2] - e.z;
    let face_ry = dx.atan2(dz);
    let hover = (time_sec * 2.1 + e.id as f32).sin() * 0.09;
    let chase = matches!(e.state, EntityAiState::Chase);
    let twitch = if chase { (time_sec * 21.0).sin() * 0.045 } else { 0.0 };
    let root = Mat4::translation(e.x, floor_y + 1.56 + hover, e.z).mul(Mat4::rotate_y(face_ry + twitch));

    let void_core = DrawStyle { tint: [0.008, 0.008, 0.012], unlit: true, emissive_strength: 0.0, ..Default::default() };
    let grin_strength = if chase { 3.3 } else { 2.5 };
    let glow_white = glow_style([0.98, 0.99, 1.0], grin_strength);

    // Subtle periodic eye narrowing/blink
    let blink_cycle = (time_sec * 0.65 + e.id as f32 * 1.9).sin();
    let eye_h = if chase { 0.135 } else if blink_cycle > 0.94 { 0.032 } else { 0.175 };

    unsafe {
        draw_contact_shadow(gl, u, atlas, prims, e.x, floor_y, e.z, 0.72, 0.72, 0.75);

        // Layered void cloak / shadow vortex behind the grin
        draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(Mat4::scale(0.98, 1.42, 0.42)), void_core);
        draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([0.0, -0.35, -0.06], 0.0, 0.0, 0.0, [0.80, 1.15, 0.36])), void_core);
        draw_mesh(gl, u, atlas, &prims.torus, &root.mul(trs([0.0, 0.04, 0.02], PI * 0.5, time_sec * 0.9, 0.0, [1.22, 0.45, 1.62])), void_core);

        // 8 orbiting dark smoke shards swirling around the vortex rim
        for i in 0..8 {
            let a = (i as f32 / 8.0) * TAU + time_sec * if i % 2 == 0 { 1.1 } else { -0.85 };
            let rx = a.cos() * (0.62 + (i % 3) as f32 * 0.08);
            let ry = a.sin() * (0.78 + (i % 2) as f32 * 0.09);
            let shard = root.mul(trs([rx, ry, -0.04], time_sec * 2.0 + i as f32, a, i as f32 * 0.7, [0.16, 0.34, 0.08]));
            draw_mesh(gl, u, atlas, &prims.diamond, &shard, void_core);
        }

        // Thin razor crescent rim base + 18 individually sculpted curved upper & lower fangs (9 + 9)
        draw_mesh(gl, u, atlas, &prims.smiler_grin, &root.mul(trs([0.0, -0.10, 0.25], 0.0, 0.0, 0.0, [0.92, 0.76, 1.0])), glow_white);
        for i in 0..9 {
            let t = (i as f32 / 8.0) * 2.0 - 1.0; // -1..1
            let x = t * 0.44;
            let arc_y = t * t * 0.29 - 0.19;
            let scale_mid = (1.0 - t * t * 0.72).max(0.32);
            let curve_z = -t * 0.36;
            // Upper fang curving down-inward
            let uf = root.mul(trs([x, arc_y + 0.08 * scale_mid, 0.27], PI - 0.18, 0.0, curve_z, [0.042 * scale_mid, 0.22 * scale_mid, 0.036 * scale_mid]));
            draw_mesh(gl, u, atlas, &prims.cone, &uf, glow_white);
            // Lower fang curving up-inward (staggered slightly for nightmare bite)
            let lx = x + if i < 4 { 0.022 } else if i > 4 { -0.022 } else { 0.0 };
            let ly = arc_y - 0.11 * scale_mid;
            let lf = root.mul(trs([lx, ly, 0.27], 0.18, 0.0, -curve_z * 0.85, [0.038 * scale_mid, 0.18 * scale_mid, 0.034 * scale_mid]));
            draw_mesh(gl, u, atlas, &prims.cone, &lf, glow_white);
        }

        // Slanted glowing almond predatory eyes
        for sx in [-0.23f32, 0.23] {
            let slant = if chase { sx * -1.4 } else { sx * -0.58 };
            let eye = root.mul(trs([sx, 0.34, 0.26], 0.0, 0.0, slant, [0.18, eye_h, 0.05]));
            draw_mesh(gl, u, atlas, &prims.sphere, &eye, glow_white);
        }
    }

    vols.push(VolItem {
        model: root.mul(trs([0.0, 0.05, 0.22], 0.0, 0.0, 0.0, [1.32, 1.32, 0.48])),
        color: if chase { [1.0, 0.78, 0.74] } else { [0.76, 0.84, 1.0] },
        opacity: if chase { 0.12 } else { 0.065 },
        edge_power: 3.4,
        use_diamond: false,
        use_sphere: true,
    });
}

/// The Hound: quadruped crouched hair-covered hunter with digitigrade hind limbs,
/// shaggy shoulder ruff, long clawed forelimbs, and glowing eyes peering from dark matted hair.
pub unsafe fn draw_hound(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    e: &EntityState,
    floor_y: f32,
    time_sec: f32,
) {
    let chase = matches!(e.state, EntityAiState::Chase);
    let seed = e.id as f32 * 5.21;
    let phase = time_sec * if chase { 11.5 } else { 4.8 } + seed;
    let root = Mat4::translation(e.x, floor_y, e.z).mul(Mat4::rotate_y(-e.yaw));
    let rig = eval_quadruped_rig(root, AnimClip::from_ai_state(e.state), phase, time_sec, seed);

    let skin_style = solid([0.16, 0.12, 0.10], 0.80, 0.04);
    let dark_hair = solid([0.045, 0.040, 0.038], 0.90, 0.02);
    let claw_style = solid([0.52, 0.46, 0.38], 0.45, 0.15);
    let eye_col = if chase { [1.0, 0.46, 0.14] } else { [1.0, 0.82, 0.44] };

    unsafe {
        draw_contact_shadow(gl, u, atlas, prims, e.x, floor_y, e.z, 0.48, 0.72, 0.65);

        // Arched muscular spine & pelvis/ribcage (fuller silhouette visible from head-on)
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.hips.mul(trs([0.0, 0.04, 0.0], PI * 0.5, 0.0, 0.0, [0.40, 0.56, 0.38])), skin_style);
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.spine.mul(trs([0.0, 0.08, 0.0], PI * 0.5, 0.0, 0.0, [0.34, 0.62, 0.32])), skin_style);
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.chest.mul(trs([0.0, 0.06, 0.0], PI * 0.48, 0.0, 0.0, [0.46, 0.62, 0.44])), skin_style);

        // Shaggy raised shoulder ruff & matted mane spikes
        for i in 0..7 {
            let fx = (i as f32 - 3.0) * 0.055;
            let rz = (i as f32 - 3.0) * 0.24;
            draw_mesh(gl, u, atlas, &prims.cone, &rig.chest.mul(trs([fx, 0.18, -0.02], -0.45, 0.0, rz, [0.10, 0.28, 0.10])), dark_hair);
        }

        // Front long clawed grasping limbs
        for (up, lo) in [(rig.fl_upper, rig.fl_lower), (rig.fr_upper, rig.fr_lower)] {
            draw_limb(gl, u, atlas, prims, &up, 0.34, 0.115, skin_style);
            draw_mesh(gl, u, atlas, &prims.sphere, &lo.mul(Mat4::scale(0.10, 0.10, 0.10)), skin_style);
            draw_limb(gl, u, atlas, prims, &lo, 0.34, 0.09, skin_style);
            for cx in [-0.04f32, 0.0, 0.04] {
                draw_mesh(gl, u, atlas, &prims.cone, &lo.mul(trs([cx, -0.35, -0.06], -PI * 0.44, 0.0, 0.0, [0.024, 0.14, 0.024])), claw_style);
            }
        }

        // Digitigrade bent hind legs (thigh -> shin -> hock -> clawed paw)
        for (th, sh, hk) in [(rig.bl_thigh, rig.bl_shin, rig.bl_hock), (rig.br_thigh, rig.br_shin, rig.br_hock)] {
            draw_limb(gl, u, atlas, prims, &th, 0.30, 0.14, skin_style);
            draw_limb(gl, u, atlas, prims, &sh, 0.26, 0.095, skin_style);
            draw_limb(gl, u, atlas, prims, &hk, 0.24, 0.075, skin_style);
            for cx in [-0.03f32, 0.03] {
                draw_mesh(gl, u, atlas, &prims.cone, &hk.mul(trs([cx, -0.25, -0.05], -PI * 0.45, 0.0, 0.0, [0.022, 0.12, 0.022])), claw_style);
            }
        }

        // Hunched neck + matted hair cowl covering face + glowing peering eyes
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.neck.mul(trs([0.0, 0.04, -0.06], PI * 0.44, 0.0, 0.0, [0.22, 0.26, 0.20])), dark_hair);
        draw_mesh(gl, u, atlas, &prims.sphere, &rig.head.mul(trs([0.0, 0.0, 0.0], 0.0, 0.0, 0.0, [0.28, 0.26, 0.30])), dark_hair);
        // Hanging matted hair curtains draping past jaw
        for sx in [-0.11f32, -0.05, 0.05, 0.11] {
            draw_mesh(gl, u, atlas, &prims.cone, &rig.head.mul(trs([sx, -0.10, -0.08], PI - 0.12, 0.0, sx * 0.9, [0.08, 0.28, 0.08])), dark_hair);
        }
        // Fierce glowing amber-white eyes peering between hair strands
        for sx in [-0.058f32, 0.058] {
            draw_mesh(gl, u, atlas, &prims.sphere, &rig.head.mul(trs([sx, 0.02, -0.145], 0.0, 0.0, 0.0, [0.042, 0.030, 0.025])), glow_style(eye_col, if chase { 3.9 } else { 2.4 }));
        }
        // Snarling jaw fangs peeking beneath cowl
        for sx in [-0.045f32, 0.0, 0.045] {
            draw_mesh(gl, u, atlas, &prims.cone, &rig.head.mul(trs([sx, -0.09, -0.14], PI, 0.0, 0.0, [0.022, 0.06, 0.022])), claw_style);
        }

        // Twitching thin tail chain
        let tail = eval_secondary_chain::<3>(rig.hips.mul(Mat4::translation(0.0, 0.08, 0.20)), 0.16, 0.95, 0.0, 0.22, 0.35, if chase { 9.0 } else { 4.2 }, time_sec, seed, true);
        for (i, seg) in tail.iter().enumerate() {
            let d = 0.055 - i as f32 * 0.014;
            draw_mesh(gl, u, atlas, &prims.capsule, &seg.mul(trs([0.0, 0.08, 0.0], 0.0, 0.0, 0.0, [d, 0.18, d])), skin_style);
        }
    }
}

/// The Partygoer (`=)`): uncanny tall yellow suit biped, stitched crimson smiley mask,
/// tubular arms with serrated claw-mitts, and bobbing glossy helium balloon on curved string!
pub unsafe fn draw_partygoer(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    e: &EntityState,
    floor_y: f32,
    time_sec: f32,
    vols: &mut Vec<VolItem>,
) {
    let chase = matches!(e.state, EntityAiState::Chase);
    let seed = e.id as f32 * 4.19;
    let mut pose = sample_humanoid_clip(AnimClip::from_ai_state(e.state), time_sec * if chase { 7.8 } else { 3.1 } + seed, time_sec, seed);
    pose.neck_rot[2] = 0.18 + (time_sec * 1.4 + seed).sin() * 0.12;
    pose.head_rot[2] = 0.22;
    // Left arm lifted slightly holding the balloon string
    if !chase {
        pose.l_arm_rot = [0.68, 0.0, -0.26];
        pose.l_forearm_rot = [0.85, 0.0, 0.0];
    }

    let root = Mat4::translation(e.x, floor_y, e.z).mul(Mat4::rotate_y(-e.yaw));
    let rig = eval_humanoid_rig(root, &HumanoidDimensions::PARTYGOER, &pose);

    let yellow_suit = solid([0.92, 0.78, 0.18], 0.66, 0.02);
    let yellow_dark = solid([0.74, 0.56, 0.10], 0.74, 0.02);
    let crimson_stitch = solid([0.62, 0.06, 0.08], 0.58, 0.04);
    let balloon_col = if e.id % 2 == 0 { [0.92, 0.14, 0.16] } else { [0.98, 0.80, 0.14] };

    unsafe {
        draw_contact_shadow(gl, u, atlas, prims, e.x, floor_y, e.z, 0.44, 0.44, 0.60);

        // Tall uncanny rubber-yellow torso & pelvis (continuous waist bridge)
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.pelvis.mul(trs([0.0, 0.14, 0.0], 0.0, 0.0, 0.0, [0.30, 0.42, 0.24])), yellow_suit);
        draw_mesh(gl, u, atlas, &prims.lathe_torso, &rig.spine.mul(trs([0.0, -0.26, 0.0], 0.0, 0.0, 0.0, [0.40, 0.88, 0.30])), yellow_suit);
        // Subtle stitched red party-shirt buttons down chest
        for by in [-0.14f32, -0.02, 0.10] {
            draw_mesh(gl, u, atlas, &prims.sphere, &rig.chest.mul(trs([0.0, by, -0.145], 0.0, 0.0, 0.0, [0.036, 0.036, 0.02])), crimson_stitch);
        }

        // Tubular floppy legs
        for (th, sh, ft) in [(rig.l_thigh, rig.l_shin, rig.l_foot), (rig.r_thigh, rig.r_shin, rig.r_foot)] {
            draw_limb(gl, u, atlas, prims, &th, HumanoidDimensions::PARTYGOER.thigh_len, 0.14, yellow_suit);
            draw_limb(gl, u, atlas, prims, &sh, HumanoidDimensions::PARTYGOER.shin_len, 0.125, yellow_suit);
            draw_mesh(gl, u, atlas, &prims.rounded_box, &ft.mul(trs([0.0, 0.05, -0.04], 0.0, 0.0, 0.0, [0.14, 0.10, 0.26])), yellow_dark);
        }

        // Long tubular sleeves + serrated crimson claw-mitts (`=)` arm-mouths!)
        for (ua, fa, hd) in [(rig.l_upper_arm, rig.l_forearm, rig.l_hand), (rig.r_upper_arm, rig.r_forearm, rig.r_hand)] {
            draw_limb(gl, u, atlas, prims, &ua, HumanoidDimensions::PARTYGOER.upper_arm_len, 0.12, yellow_suit);
            draw_limb(gl, u, atlas, prims, &fa, HumanoidDimensions::PARTYGOER.forearm_len, 0.115, yellow_suit);
            draw_mesh(gl, u, atlas, &prims.torus, &hd.mul(trs([0.0, 0.02, 0.0], 0.0, 0.0, 0.0, [0.12, 0.10, 0.12])), crimson_stitch);
            draw_mesh(gl, u, atlas, &prims.sphere, &hd.mul(trs([0.0, -0.08, 0.0], 0.0, 0.0, 0.0, [0.12, 0.14, 0.10])), crimson_stitch);
            for fx in [-0.04f32, 0.0, 0.04] {
                draw_mesh(gl, u, atlas, &prims.cone, &hd.mul(trs([fx, -0.17, -0.02], PI, 0.0, 0.0, [0.022, 0.085, 0.022])), solid([0.96, 0.94, 0.88], 0.35, 0.05));
            }
        }

        // Drooping pale-yellow mask head with curved stitched crimson `:)` smiley mouth
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.neck.mul(trs([0.0, 0.04, 0.0], 0.0, 0.0, 0.0, [0.14, 0.16, 0.14])), yellow_dark);
        draw_mesh(gl, u, atlas, &prims.sphere, &rig.head.mul(trs([0.0, 0.08, 0.0], 0.0, 0.0, 0.0, [0.30, 0.33, 0.28])), yellow_suit);
        // Stitched hollow crimson eyes `=`
        for sx in [-0.075f32, 0.075] {
            draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.head.mul(trs([sx, 0.13, -0.135], 0.0, 0.0, 0.0, [0.028, 0.075, 0.02])), crimson_stitch);
        }
        // Wide stitched curved smile `)` formed from arch tube
        draw_mesh(gl, u, atlas, &prims.arch_tube, &rig.head.mul(trs([0.0, 0.055, -0.132], PI * 0.08, 0.0, PI, [0.18, 0.12, 0.08])), crimson_stitch);

        // Bobbing glossy helium balloon on curved swaying string anchored to left wrist
        let str_chain = eval_secondary_chain::<4>(rig.l_hand.mul(Mat4::translation(0.0, -0.06, -0.04)), 0.26, 0.06, -0.04, 0.10, 0.12, 2.2, time_sec, seed, true);
        for seg in &str_chain {
            draw_mesh(gl, u, atlas, &prims.cylinder, &seg.mul(trs([0.0, 0.13, 0.0], 0.0, 0.0, 0.0, [0.008, 0.27, 0.008])), solid([0.88, 0.88, 0.84], 0.65, 0.0));
        }
        let b_pos = str_chain[3].mul(Mat4::translation(0.0, 0.26, 0.0));
        draw_mesh(gl, u, atlas, &prims.lathe_balloon, &b_pos.mul(Mat4::scale(0.32, 0.40, 0.32)), solid(balloon_col, 0.14, 0.08));
        vols.push(VolItem {
            model: b_pos.mul(trs([0.0, 0.20, 0.0], 0.0, 0.0, 0.0, [0.45, 0.52, 0.45])),
            color: balloon_col,
            opacity: 0.08,
            edge_power: 2.2,
            use_diamond: false,
            use_sphere: true,
        });
    }
}

/// Skin-Stealer: bulky unsettling asymmetrical humanoid w/ sagging right shoulder, pale stitched
/// seam torso, oversized dangling forearms, hollow socket face, stiff shuffle -> explosive jerky chase.
pub unsafe fn draw_skin_stealer(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    e: &EntityState,
    floor_y: f32,
    time_sec: f32,
) {
    let chase = matches!(e.state, EntityAiState::Chase);
    let seed = e.id as f32 * 6.43;
    let mut pose = sample_humanoid_clip(AnimClip::from_ai_state(e.state), time_sec * if chase { 10.2 } else { 2.7 } + seed, time_sec, seed);
    // Unsettling sagging right shoulder & stiff limp tilt
    pose.r_clavicle_rot[2] += -0.26;
    pose.chest_rot[2] += -0.10;
    pose.head_rot[2] += 0.24 + if chase { (time_sec * 18.0).sin() * 0.15 } else { 0.0 };

    let root = Mat4::translation(e.x, floor_y, e.z).mul(Mat4::rotate_y(-e.yaw));
    let rig = eval_humanoid_rig(root, &HumanoidDimensions::SKIN_STEALER, &pose);

    let flesh_style = solid([0.66, 0.58, 0.52], 0.72, 0.02);
    let seam_style = solid([0.18, 0.07, 0.06], 0.85, 0.04);
    let socket_style = solid([0.02, 0.02, 0.025], 0.92, 0.0);

    unsafe {
        draw_contact_shadow(gl, u, atlas, prims, e.x, floor_y, e.z, 0.52, 0.52, 0.68);

        // Bulky asymmetrical stitched torso (continuous waist bridge)
        draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.pelvis.mul(trs([0.0, 0.04, 0.0], 0.0, 0.0, 0.0, [0.40, 0.24, 0.28])), flesh_style);
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.pelvis.mul(trs([0.0, 0.16, 0.0], 0.0, 0.0, 0.0, [0.38, 0.30, 0.28])), flesh_style);
        draw_mesh(gl, u, atlas, &prims.lathe_torso, &rig.spine.mul(trs([0.0, -0.26, 0.0], 0.0, 0.0, -0.06, [0.54, 0.88, 0.38])), flesh_style);
        // Diagonal dark stitched seam across torso with cross-stitches
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.chest.mul(trs([0.0, -0.08, -0.18], 0.0, 0.0, 0.52, [0.022, 0.56, 0.022])), seam_style);
        for i in 0..6 {
            let t = i as f32 * 0.08 - 0.20;
            draw_mesh(gl, u, atlas, &prims.cube, &rig.chest.mul(trs([t * -0.5, -0.08 + t * 0.86, -0.19], 0.0, 0.0, -1.05, [0.065, 0.012, 0.012])), seam_style);
        }

        // Thick uneven legs
        for (th, sh, ft, s_mul) in [(rig.l_thigh, rig.l_shin, rig.l_foot, 1.0f32), (rig.r_thigh, rig.r_shin, rig.r_foot, 1.12)] {
            draw_limb(gl, u, atlas, prims, &th, HumanoidDimensions::SKIN_STEALER.thigh_len, 0.18 * s_mul, flesh_style);
            draw_limb(gl, u, atlas, prims, &sh, HumanoidDimensions::SKIN_STEALER.shin_len, 0.155 * s_mul, flesh_style);
            draw_mesh(gl, u, atlas, &prims.rounded_box, &ft.mul(trs([0.0, 0.055, -0.05], 0.0, 0.0, 0.0, [0.18 * s_mul, 0.11, 0.30])), flesh_style);
        }

        // Oversized dangling forearms & large pale grasping hands
        for (ua, fa, hd) in [(rig.l_upper_arm, rig.l_forearm, rig.l_hand), (rig.r_upper_arm, rig.r_forearm, rig.r_hand)] {
            draw_limb(gl, u, atlas, prims, &ua, HumanoidDimensions::SKIN_STEALER.upper_arm_len, 0.15, flesh_style);
            draw_limb(gl, u, atlas, prims, &fa, HumanoidDimensions::SKIN_STEALER.forearm_len, 0.165, flesh_style);
            draw_mesh(gl, u, atlas, &prims.rounded_box, &hd.mul(trs([0.0, -0.07, 0.0], 0.0, 0.0, 0.0, [0.13, 0.18, 0.11])), flesh_style);
            for fx in [-0.045f32, -0.015, 0.015, 0.045] {
                draw_mesh(gl, u, atlas, &prims.capsule, &hd.mul(trs([fx, -0.18, -0.02], 0.25, 0.0, 0.0, [0.024, 0.12, 0.024])), seam_style);
            }
        }

        // Thick hunched neck + hollow socket face with uncanny faint eye gleam
        draw_mesh(gl, u, atlas, &prims.capsule, &rig.neck.mul(trs([0.0, 0.02, 0.0], 0.0, 0.0, 0.0, [0.22, 0.16, 0.20])), flesh_style);
        draw_mesh(gl, u, atlas, &prims.sphere, &rig.head.mul(trs([0.0, 0.08, 0.0], 0.0, 0.0, 0.0, [0.28, 0.34, 0.27])), flesh_style);
        for sx in [-0.068f32, 0.068] {
            draw_mesh(gl, u, atlas, &prims.sphere, &rig.head.mul(trs([sx, 0.11, -0.115], 0.0, 0.0, 0.0, [0.065, 0.078, 0.04])), socket_style);
            draw_mesh(gl, u, atlas, &prims.sphere, &rig.head.mul(trs([sx, 0.11, -0.135], 0.0, 0.0, 0.0, [0.018, 0.018, 0.014])), glow_style([0.92, 0.90, 0.80], if chase { 2.8 } else { 1.3 }));
        }
        draw_mesh(gl, u, atlas, &prims.rounded_box, &rig.head.mul(trs([0.0, -0.02, -0.118], 0.0, 0.0, 0.08, [0.13, 0.055, 0.03])), socket_style);
    }
}

/// Plush Dino (`Level 18` & `Level 906`): adorable friendly rounded teal-green dinosaur mascot
/// with chubby torso, rounded snout, button eyes, dorsal crest plates, wagging tail & guiding hop!
pub unsafe fn draw_plush_dino(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    e: &EntityState,
    floor_y: f32,
    time_sec: f32,
    vols: &mut Vec<VolItem>,
) {
    let seed = e.id as f32 * 2.13;
    let hop = (time_sec * 4.2 + seed).sin().max(0.0) * 0.12;
    let sway = (time_sec * 2.1 + seed).sin() * 0.08;
    let root = Mat4::translation(e.x, floor_y + hop, e.z).mul(Mat4::rotate_y(-e.yaw)).mul(rotate_z(sway));

    let plush_teal = solid([0.16, 0.72, 0.62], 0.86, 0.0);
    let plush_belly = solid([0.84, 0.92, 0.76], 0.88, 0.0);
    let crest_col = solid([0.94, 0.78, 0.24], 0.82, 0.0);
    let button_eye = solid([0.05, 0.06, 0.08], 0.12, 0.25);

    unsafe {
        draw_contact_shadow(gl, u, atlas, prims, e.x, floor_y, e.z, 0.40, 0.44, 0.42);

        // Chubby rounded torso + pale plush belly patch
        draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([0.0, 0.50, 0.0], 0.14, 0.0, 0.0, [0.56, 0.64, 0.52])), plush_teal);
        draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([0.0, 0.48, -0.14], 0.14, 0.0, 0.0, [0.38, 0.44, 0.30])), plush_belly);

        // Stubby cute rounded legs & feet
        let leg_s = (time_sec * 4.2 + seed).sin() * 0.25;
        for (sx, dir) in [(-0.18f32, 1.0f32), (0.18, -1.0)] {
            draw_mesh(gl, u, atlas, &prims.capsule, &root.mul(trs([sx, 0.18, 0.0], leg_s * dir, 0.0, 0.0, [0.20, 0.30, 0.22])), plush_teal);
            draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([sx, 0.07, -0.06], 0.0, 0.0, 0.0, [0.20, 0.13, 0.26])), plush_teal);
        }
        // Stubby waving plush arms
        for (sx, dir) in [(-0.26f32, -1.0f32), (0.26, 1.0)] {
            draw_mesh(gl, u, atlas, &prims.capsule, &root.mul(trs([sx, 0.62, -0.12], 0.65 + (time_sec * 3.0).sin() * 0.25 * dir, 0.0, sx * 1.4, [0.14, 0.24, 0.14])), plush_teal);
        }

        // Cute rounded head + rounded snout + glossy button eyes w/ catchlight glint
        let head = root.mul(trs([0.0, 0.88, -0.10], 0.06 + (time_sec * 2.1 + seed).cos() * 0.06, (time_sec * 1.5 + seed).sin() * 0.14, 0.0, [1.0, 1.0, 1.0]));
        draw_mesh(gl, u, atlas, &prims.sphere, &head.mul(Mat4::scale(0.42, 0.36, 0.40)), plush_teal);
        draw_mesh(gl, u, atlas, &prims.sphere, &head.mul(trs([0.0, -0.04, -0.18], 0.0, 0.0, 0.0, [0.28, 0.20, 0.24])), plush_teal);
        for sx in [-0.12f32, 0.12] {
            draw_mesh(gl, u, atlas, &prims.sphere, &head.mul(trs([sx, 0.06, -0.165], 0.0, 0.0, 0.0, [0.068, 0.068, 0.045])), button_eye);
            draw_mesh(gl, u, atlas, &prims.sphere, &head.mul(trs([sx - 0.014, 0.075, -0.188], 0.0, 0.0, 0.0, [0.018, 0.018, 0.015])), glow_style([1.0, 1.0, 1.0], 1.8));
        }

        // 5 cute rounded dorsal crest plates down back & head
        for (y, z, s) in [(1.06f32, -0.02f32, 0.09f32), (0.94, 0.09, 0.10), (0.78, 0.18, 0.11), (0.60, 0.25, 0.10), (0.42, 0.27, 0.08)] {
            draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([0.0, y, z], 0.0, 0.0, 0.0, [0.065, s, s * 1.15])), crest_col);
        }

        // Wagging cute tail chain
        let tail = eval_secondary_chain::<3>(root.mul(Mat4::translation(0.0, 0.36, 0.22)), 0.16, 1.15, 0.0, 0.10, 0.36, 5.2, time_sec, seed, true);
        for (i, seg) in tail.iter().enumerate() {
            let d = 0.20 - i as f32 * 0.05;
            draw_mesh(gl, u, atlas, &prims.capsule, &seg.mul(trs([0.0, 0.08, 0.0], 0.0, 0.0, 0.0, [d, 0.20, d])), plush_teal);
        }
    }

    vols.push(VolItem {
        model: root.mul(trs([0.0, 0.62, 0.0], 0.0, 0.0, 0.0, [0.95, 1.05, 0.95])),
        color: [0.46, 1.0, 0.86],
        opacity: 0.09,
        edge_power: 2.2,
        use_diamond: false,
        use_sphere: true,
    });
}

/// Helper: mount a CC0 security camera facing local `-Z` with a pulsing red recording LED.
unsafe fn draw_security_camera_with_led(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    mount: &Mat4,
    time_sec: f32,
    seed: f32,
    pbr_default: DrawStyle,
) {
    // security_camera_01.bmesh has bracket base near -Z and lens hood facing +Z.
    // Rotating Y by PI points the lens along -Z; +X tilt angles +Z downward into the corridor.
    let cam_m = mount
        .mul(Mat4::rotate_y(PI))
        .mul(Mat4::rotate_x(0.24))
        .mul(Mat4::scale(1.15, 1.15, 1.15));
    unsafe {
        prims.assets.security_camera.draw(gl, u, atlas, &cam_m, pbr_default);
        let rec_on = (time_sec * 3.1 + seed).sin() > -0.15;
        let led_col = if rec_on {
            [1.0, 0.14, 0.10]
        } else {
            [0.24, 0.03, 0.03]
        };
        let led_m = cam_m.mul(trs([0.052, 0.232, 0.270], 0.0, 0.0, 0.0, [0.022, 0.022, 0.022]));
        draw_mesh(gl, u, atlas, &prims.sphere, &led_m, glow_style(led_col, if rec_on { 3.4 } else { 0.4 }));
    }
}

/// High-detail multi-part models for ALL 28 world `PropKind`s (integrating all 17 real CC0
/// Poly Haven textured PBR meshes with smooth-shaded procedural hero assemblies!).
pub unsafe fn draw_world_prop(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    prop: &PropSpec,
    floor_y: f32,
    ceiling_h: f32,
    time_sec: f32,
    vols: &mut Vec<VolItem>,
) {
    let root = Mat4::translation(prop.x, floor_y, prop.z).mul(Mat4::rotate_y(-prop.yaw));
    let prop_hash = (prop.x.round() as i32).wrapping_add(prop.z.round() as i32);
    let pbr_default = DrawStyle {
        mat: MaterialId::SolidWhite,
        tint: [1.0, 1.0, 1.0],
        rough: -1.0,
        metal: -1.0,
        ..Default::default()
    };

    unsafe {
        match prop.kind {
            PropKind::WetFloorSign => {
                // Real CC0 Poly Haven WetFloorSign_01 (228 tris, crisp "CAUTION WET FLOOR" PBR maps)
                gl.disable(glow::CULL_FACE);
                prims.assets.wet_floor_sign.draw(gl, u, atlas, &root.mul(Mat4::scale(1.18, 1.18, 1.18)), pbr_default);
                gl.enable(glow::CULL_FACE);
            }
            PropKind::Barrel => {
                // Real CC0 Poly Haven Barrel_01 (2,682 tris, weathered rusty red explosive drum)
                prims.assets.barrel.draw(gl, u, atlas, &root.mul(Mat4::scale(1.06, 1.06, 1.06)), pbr_default);
            }
            PropKind::CrtTerminal => {
                // Real CC0 Poly Haven wooden_table_02 + Television_01 CRT + vintage_flashlight + cassette_player!
                prims.assets.wooden_table.draw(gl, u, atlas, &root, pbr_default);
                let tv_m = root.mul(trs([0.0, 0.80, 0.08], 0.0, PI, 0.0, [1.22, 1.22, 1.22]));
                prims.assets.television.draw(gl, u, atlas, &tv_m, pbr_default);
                // Glowing phosphor green CRT glass overlay (`REALITY.EXE` terminal pulse)
                let pulse = 0.85 + 0.15 * (time_sec * 8.0 + prop.x).sin();
                draw_mesh(gl, u, atlas, &prims.quad, &root.mul(trs([0.080, 1.135, -0.186], 0.0, PI, 0.0, [0.35, 0.30, 1.0])), glow_style([0.16, 0.96, 0.44], 1.7 * pulse));
                // Mechanical retro keyboard in front of screen
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.822, -0.27], -0.08, 0.0, 0.0, [0.44, 0.036, 0.15])), solid([0.78, 0.75, 0.68], 0.55, 0.08));
                // Tabletop CC0 accessories grounded at y=0.80
                prims.assets.vintage_flashlight.draw(gl, u, atlas, &root.mul(trs([-0.42, 0.80, -0.08], 0.0, 0.72, 0.0, [1.25, 1.25, 1.25])), pbr_default);
                prims.assets.cassette_player.draw(gl, u, atlas, &root.mul(trs([0.42, 0.80, -0.10], 0.0, -0.38, 0.0, [1.25, 1.25, 1.25])), pbr_default);
            }
            PropKind::OfficeDesk => {
                // Real CC0 Poly Haven wooden_table_02 + monitor + keyboard + school_chair + metal_trash_can + cassette_player
                prims.assets.wooden_table.draw(gl, u, atlas, &root.mul(Mat4::scale(1.12, 1.0, 1.0)), pbr_default);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.22, 0.825, -0.08], 0.0, -0.22, 0.0, [0.22, 0.05, 0.18])), solid([0.62, 0.60, 0.56], 0.55, 0.08));
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.22, 1.02, -0.08], 0.0, -0.22, 0.0, [0.44, 0.36, 0.36])), solid([0.76, 0.74, 0.68], 0.52, 0.08));
                draw_mesh(gl, u, atlas, &prims.quad, &root.mul(trs([0.18, 1.03, 0.105], 0.0, -0.22, 0.0, [0.34, 0.25, 1.0])), solid([0.12, 0.18, 0.20], 0.12, 0.25));
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([-0.04, 0.825, 0.16], 0.0, -0.10, 0.0, [0.40, 0.035, 0.14])), solid([0.80, 0.78, 0.74], 0.56, 0.06));
                // Real CC0 cassette_player resting on tabletop (y=0.80)
                prims.assets.cassette_player.draw(gl, u, atlas, &root.mul(trs([-0.38, 0.80, -0.06], 0.0, 0.32, 0.0, [1.25, 1.25, 1.25])), pbr_default);
                // Real CC0 school_chair tucked in front facing desk (seat front is +Z -> rotate Y by PI)
                prims.assets.school_chair.draw(gl, u, atlas, &root.mul(trs([-0.14, 0.0, 0.64], 0.0, PI + 0.34, 0.0, [0.96, 0.96, 0.96])), pbr_default);
                // Real CC0 metal_trash_can beside the desk
                prims.assets.trash_can.draw(gl, u, atlas, &root.mul(trs([0.92, 0.0, 0.14], 0.0, 0.28, 0.0, [0.62, 0.62, 0.62])), pbr_default);
            }
            PropKind::Bookshelf => {
                // Real CC0 Poly Haven Shelf_01 populated with rows of varied colorful books!
                gl.disable(glow::CULL_FACE);
                prims.assets.shelf.draw(gl, u, atlas, &root.mul(Mat4::scale(1.12, 1.02, 1.15)), pbr_default);
                gl.enable(glow::CULL_FACE);
                let book_cols = [[0.58, 0.16, 0.16], [0.16, 0.32, 0.54], [0.22, 0.44, 0.26], [0.68, 0.52, 0.18], [0.44, 0.24, 0.48], [0.68, 0.64, 0.52]];
                for row in 0..4 {
                    let y = 0.22 + row as f32 * 0.44;
                    for b in 0..9 {
                        let bx = -0.44 + b as f32 * 0.105;
                        let h = 0.24 + ((row * 7 + b * 3) % 4) as f32 * 0.028;
                        let col = book_cols[(row * 5 + b * 2) % book_cols.len()];
                        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([bx, y + h * 0.5, 0.02], 0.0, 0.0, if (row + b) % 7 == 0 { 0.14 } else { 0.0 }, [0.068, h, 0.19])), solid(col, 0.78, 0.02));
                    }
                }
                // Classic nightstand accent beside alternating bookshelves
                if (prop_hash & 1) == 0 {
                    prims.assets.nightstand.draw(gl, u, atlas, &root.mul(trs([0.88, 0.0, 0.06], 0.0, 0.08, 0.0, [0.95, 0.95, 0.95])), pbr_default);
                }
            }
            PropKind::PartyTable => {
                // Real CC0 Poly Haven wooden_table_02 + striped party tablecloth + suspicious cake + hats + 2 monobloc chairs!
                prims.assets.wooden_table.draw(gl, u, atlas, &root.mul(Mat4::scale(1.18, 1.0, 1.12)), pbr_default);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.805, 0.0], 0.0, 0.0, 0.0, [1.38, 0.03, 0.84])), solid([0.96, 0.92, 0.86], 0.82, 0.0));
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.66, 0.41], 0.0, 0.0, 0.0, [1.36, 0.28, 0.02])), solid([0.88, 0.24, 0.28], 0.78, 0.0));
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.66, -0.41], 0.0, 0.0, 0.0, [1.36, 0.28, 0.02])), solid([0.22, 0.66, 0.88], 0.78, 0.0));
                // Suspicious frosted cake + glowing candles
                draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([0.0, 0.89, 0.0], 0.0, 0.0, 0.0, [0.34, 0.14, 0.34])), solid([0.94, 0.82, 0.84], 0.68, 0.0));
                draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([0.0, 0.97, 0.0], 0.0, 0.0, 0.0, [0.36, 0.04, 0.36])), solid([0.78, 0.16, 0.22], 0.42, 0.05));
                for cx in [-0.07f32, 0.0, 0.07] {
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([cx, 1.03, 0.0], 0.0, 0.0, 0.0, [0.02, 0.09, 0.02])), solid([0.98, 0.94, 0.56], 0.5, 0.0));
                    draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([cx, 1.09, 0.0], 0.0, 0.0, 0.0, [0.025, 0.04, 0.025])), glow_style([1.0, 0.72, 0.24], 3.4));
                }
                // Party hats
                draw_mesh(gl, u, atlas, &prims.cone, &root.mul(trs([-0.42, 0.91, 0.12], 0.0, 0.0, 0.0, [0.16, 0.22, 0.16])), solid([0.96, 0.82, 0.20], 0.65, 0.0));
                draw_mesh(gl, u, atlas, &prims.cone, &root.mul(trs([0.44, 0.91, -0.10], 0.0, 0.0, 0.0, [0.16, 0.22, 0.16])), solid([0.24, 0.72, 0.92], 0.65, 0.0));
                // Two real CC0 monobloc chairs facing inward toward table (seat front is +Z)
                prims.assets.monobloc_chair.draw(gl, u, atlas, &root.mul(trs([-0.36, 0.0, -0.78], 0.0, 0.16, 0.0, [0.98, 0.98, 0.98])), pbr_default);
                prims.assets.monobloc_chair.draw(gl, u, atlas, &root.mul(trs([0.38, 0.0, 0.78], 0.0, PI - 0.18, 0.0, [0.98, 0.98, 0.98])), pbr_default);
            }
            PropKind::SupplyCrate => {
                // Real CC0 wooden_crate_01 (h=0.348 -> 1.35x = 0.470m) + stacked cardboard_box_01 + occasional vintage_flashlight
                prims.assets.wooden_crate.draw(gl, u, atlas, &root.mul(Mat4::scale(1.35, 1.35, 1.35)), pbr_default);
                if (prop_hash & 1) == 0 {
                    // Cardboard box stacked offset on top + flashlight resting beside it
                    prims.assets.cardboard_box.draw(gl, u, atlas, &root.mul(trs([-0.16, 0.470, 0.02], 0.0, 0.18, 0.0, [1.22, 1.22, 1.22])), pbr_default);
                    prims.assets.vintage_flashlight.draw(gl, u, atlas, &root.mul(trs([0.34, 0.470, 0.06], 0.0, 0.75, 0.0, [1.25, 1.25, 1.25])), pbr_default);
                } else {
                    // Two stacked wooden crates + cardboard box on top
                    prims.assets.wooden_crate.draw(gl, u, atlas, &root.mul(trs([0.02, 0.470, -0.01], 0.0, 0.12, 0.0, [1.24, 1.24, 1.24])), pbr_default);
                    prims.assets.cardboard_box.draw(gl, u, atlas, &root.mul(trs([-0.06, 0.901, 0.0], 0.0, -0.22, 0.0, [1.35, 1.35, 1.35])), pbr_default);
                }
            }
            PropKind::MetalCabinet => {
                if (prop_hash & 1) == 0 {
                    // Real CC0 industrial steel_frame_shelves_01 populated on middle shelf (y=1.13m) with cardboard_box & plastic_thermos!
                    gl.disable(glow::CULL_FACE);
                    prims.assets.steel_shelves.draw(gl, u, atlas, &root, pbr_default);
                    gl.enable(glow::CULL_FACE);
                    prims.assets.cardboard_box.draw(gl, u, atlas, &root.mul(trs([-0.22, 1.13, 0.0], 0.0, PI * 0.5 + 0.08, 0.0, [0.95, 0.95, 0.95])), pbr_default);
                    prims.assets.plastic_thermos.draw(gl, u, atlas, &root.mul(trs([0.28, 1.13, 0.04], 0.0, -0.35, 0.0, [1.18, 1.18, 1.18])), DrawStyle { tint: [0.94, 0.99, 1.0], rough: -1.0, metal: -1.0, ..Default::default() });
                    prims.assets.cardboard_box.draw(gl, u, atlas, &root.mul(trs([0.16, 0.62, 0.0], 0.0, PI * 0.5 - 0.10, 0.0, [1.05, 1.05, 1.05])), pbr_default);
                } else {
                    let body = DrawStyle { mat: MaterialId::PropMetal, tint: [0.36, 0.40, 0.42], rough: 0.48, metal: 0.72, ..Default::default() };
                    let trim = DrawStyle { mat: MaterialId::PropMetal, tint: [0.22, 0.24, 0.26], rough: 0.36, metal: 0.88, ..Default::default() };
                    draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.88, 0.0], 0.0, 0.0, 0.0, [0.82, 1.76, 0.50])), body);
                    for sx in [-0.20f32, 0.20] {
                        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([sx, 0.88, -0.255], 0.0, 0.0, 0.0, [0.36, 1.56, 0.03])), body);
                        draw_mesh(gl, u, atlas, &prims.capsule, &root.mul(trs([sx * 0.45, 0.94, -0.285], 0.0, 0.0, 0.0, [0.024, 0.16, 0.024])), trim);
                    }
                    for ly in [1.46f32, 1.53, 1.60] {
                        draw_mesh(gl, u, atlas, &prims.cube, &root.mul(trs([0.0, ly, -0.275], 0.2, 0.0, 0.0, [0.58, 0.025, 0.02])), trim);
                    }
                }
            }
            PropKind::OverheadPipeX | PropKind::OverheadPipeZ => {
                let ry = if prop.kind == PropKind::OverheadPipeX { 0.0 } else { PI * 0.5 };
                let pipe_st = DrawStyle { mat: MaterialId::RustPipe, tint: [0.76, 0.58, 0.46], rough: 0.52, metal: 0.72, ..Default::default() };
                let p_root = Mat4::translation(prop.x, (ceiling_h - 0.34).max(2.15), prop.z).mul(Mat4::rotate_y(ry));
                draw_mesh(gl, u, atlas, &prims.cylinder, &p_root.mul(trs([0.0, 0.0, 0.0], 0.0, 0.0, PI * 0.5, [0.22, 3.24, 0.22])), pipe_st);
                for fx in [-1.1f32, 0.0, 1.1] {
                    draw_mesh(gl, u, atlas, &prims.torus, &p_root.mul(trs([fx, 0.0, 0.0], 0.0, 0.0, PI * 0.5, [0.30, 0.26, 0.30])), pipe_st);
                }
                // Red gate valve wheel
                draw_mesh(gl, u, atlas, &prims.torus, &p_root.mul(trs([0.45, -0.20, 0.0], 0.0, 0.0, 0.0, [0.24, 0.20, 0.24])), solid([0.78, 0.16, 0.12], 0.42, 0.35));
            }
            PropKind::HazardSign => {
                let steel = solid([0.28, 0.30, 0.32], 0.45, 0.80);
                for sx in [-0.30f32, 0.30] {
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([sx, 0.65, 0.0], 0.0, 0.0, 0.0, [0.055, 1.30, 0.055])), steel);
                    draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([sx, 0.04, 0.0], 0.0, 0.0, 0.0, [0.18, 0.08, 0.36])), steel);
                }
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 1.16, 0.0], 0.0, 0.0, 0.0, [0.82, 0.48, 0.06])), DrawStyle { mat: MaterialId::HazardStripe, rough: 0.45, metal: 0.15, ..Default::default() });
                // Vivid red CC0 fire extinguisher beside the hazard barricade
                prims.assets.fire_extinguisher.draw(gl, u, atlas, &root.mul(trs([0.64, 0.0, 0.06], 0.0, 0.38, 0.0, [1.15, 1.15, 1.15])), pbr_default);
            }
            PropKind::FloorPuddle => {
                gl.enable(glow::BLEND);
                gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
                gl.depth_mask(false);
                draw_mesh(gl, u, atlas, &prims.shadow_disc, &root.mul(trs([0.0, 0.012, 0.0], 0.0, 0.0, 0.0, [1.55, 1.0, 1.25])), DrawStyle { tint: [0.08, 0.11, 0.13], rough: 0.06, metal: 0.25, alpha: 0.62, ..Default::default() });
                gl.depth_mask(true);
                gl.disable(glow::BLEND);
            }
            PropKind::SkylightBeam => {
                vols.push(VolItem {
                    model: trs([prop.x, ceiling_h * 0.5, prop.z], 0.0, 0.0, 0.0, [1.9, ceiling_h, 1.9]),
                    color: [0.86, 0.96, 1.0],
                    opacity: 0.09,
                    edge_power: 1.9,
                    use_diamond: false,
                    use_sphere: false,
                });
            }
            PropKind::WallVent => {
                let metal = solid([0.42, 0.44, 0.46], 0.45, 0.78);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 1.65, 0.0], 0.0, 0.0, 0.0, [0.78, 0.48, 0.08])), metal);
                for i in 0..5 {
                    let ly = 1.48 + i as f32 * 0.085;
                    draw_mesh(gl, u, atlas, &prims.cube, &root.mul(trs([0.0, ly, -0.045], 0.35, 0.0, 0.0, [0.68, 0.025, 0.04])), solid([0.14, 0.16, 0.18], 0.55, 0.65));
                }
                if (prop_hash & 1) == 0 {
                    draw_security_camera_with_led(gl, u, atlas, prims, &root.mul(Mat4::translation(0.58, 2.08, -0.10)), time_sec, prop.x, pbr_default);
                }
            }
            PropKind::SchoolLocker => {
                let blue = DrawStyle { mat: MaterialId::PropMetal, tint: [0.28, 0.40, 0.54], rough: 0.46, metal: 0.55, ..Default::default() };
                let dark = solid([0.16, 0.18, 0.20], 0.45, 0.80);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.98, 0.0], 0.0, 0.0, 0.0, [0.92, 1.96, 0.46])), blue);
                for sx in [-0.22f32, 0.22] {
                    draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([sx, 0.98, -0.235], 0.0, 0.0, 0.0, [0.41, 1.82, 0.028])), blue);
                    for ly in [1.62f32, 1.69, 1.76, 0.28, 0.35] {
                        draw_mesh(gl, u, atlas, &prims.cube, &root.mul(trs([sx, ly, -0.252], 0.2, 0.0, 0.0, [0.26, 0.022, 0.02])), dark);
                    }
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([sx + 0.12, 1.05, -0.26], PI * 0.5, 0.0, 0.0, [0.06, 0.03, 0.06])), solid([0.82, 0.84, 0.86], 0.22, 0.92));
                    draw_mesh(gl, u, atlas, &prims.cube, &root.mul(trs([sx, 1.48, -0.252], 0.0, 0.0, 0.0, [0.10, 0.05, 0.015])), solid([0.85, 0.84, 0.78], 0.35, 0.5));
                    // Rear structural seam & top vents for open-corridor views
                    draw_mesh(gl, u, atlas, &prims.cube, &root.mul(trs([sx, 0.98, 0.232], 0.0, 0.0, 0.0, [0.36, 1.78, 0.016])), dark);
                }
                // Nearby CC0 school_chair & metal_trash_can
                prims.assets.school_chair.draw(gl, u, atlas, &root.mul(trs([0.82, 0.0, -0.44], 0.0, 0.45, 0.0, [0.95, 0.95, 0.95])), pbr_default);
                prims.assets.trash_can.draw(gl, u, atlas, &root.mul(trs([-0.78, 0.0, -0.32], 0.0, -0.25, 0.0, [0.60, 0.60, 0.60])), pbr_default);
            }
            PropKind::StreetLamp => {
                let iron = DrawStyle { mat: MaterialId::PropMetal, tint: [0.14, 0.16, 0.18], rough: 0.46, metal: 0.82, ..Default::default() };
                draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([0.0, 0.25, 0.0], 0.0, 0.0, 0.0, [0.28, 0.50, 0.28])), iron);
                draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([0.0, 2.35, 0.0], 0.0, 0.0, 0.0, [0.11, 3.85, 0.11])), iron);
                draw_mesh(gl, u, atlas, &prims.arch_tube, &root.mul(trs([0.0, 4.22, -0.45], 0.0, PI * 0.5, 0.0, [0.92, 0.64, 0.92])), iron);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 4.50, -0.92], 0.08, 0.0, 0.0, [0.30, 0.12, 0.48])), iron);
                draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([0.0, 4.41, -0.96], 0.0, 0.0, 0.0, [0.22, 0.10, 0.32])), glow_style([1.0, 0.72, 0.30], 3.5));
                if (prop_hash & 1) == 0 {
                    prims.assets.trash_can.draw(gl, u, atlas, &root.mul(trs([0.58, 0.0, 0.12], 0.0, 0.42, 0.0, [0.85, 0.85, 0.85])), pbr_default);
                }
                vols.push(VolItem {
                    model: root.mul(trs([0.0, 2.25, -0.96], 0.0, 0.0, 0.0, [2.1, 4.4, 2.1])),
                    color: [1.0, 0.72, 0.32],
                    opacity: 0.13,
                    edge_power: 1.9,
                    use_diamond: false,
                    use_sphere: false,
                });
            }
            PropKind::ArcadeCabinet => {
                let accent = if ((prop.x + prop.z) as i32).abs() % 2 == 0 { [1.0, 0.18, 0.62] } else { [0.14, 0.96, 1.0] };
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.92, 0.0], 0.0, 0.0, 0.0, [0.76, 1.84, 0.68])), solid([0.10, 0.09, 0.16], 0.42, 0.25));
                // Glowing neon marquee header
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 1.72, -0.35], 0.0, 0.0, 0.0, [0.70, 0.22, 0.06])), glow_style(accent, 2.6));
                // Angled glowing CRT play screen
                draw_mesh(gl, u, atlas, &prims.quad, &root.mul(trs([0.0, 1.24, -0.32], -0.22, PI, 0.0, [0.56, 0.44, 1.0])), glow_style([0.22, 0.92, 0.88], 1.8));
                // Control deck + joystick + glowing buttons
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.92, -0.44], 0.12, 0.0, 0.0, [0.72, 0.10, 0.28])), solid([0.18, 0.16, 0.26], 0.40, 0.20));
                draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([-0.18, 1.00, -0.45], 0.0, 0.0, 0.0, [0.02, 0.09, 0.02])), solid([0.75, 0.78, 0.82], 0.2, 0.9));
                draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([-0.18, 1.06, -0.45], 0.0, 0.0, 0.0, [0.065, 0.065, 0.065])), glow_style([1.0, 0.20, 0.28], 1.4));
                for (bx, bc) in [(0.08f32, [0.22, 1.0, 0.45]), (0.18, [1.0, 0.86, 0.18])] {
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([bx, 0.975, -0.45], 0.12, 0.0, 0.0, [0.055, 0.02, 0.055])), glow_style(bc, 1.2));
                }
            }
            PropKind::HospitalGurney => {
                let chrome = solid([0.74, 0.78, 0.80], 0.24, 0.90);
                // 4 caster wheels + tubular legs + frame + mattress + tipped crimson sheet
                for (lx, lz) in [(-0.34f32, -0.82f32), (0.34, -0.82), (-0.34, 0.82), (0.34, 0.82)] {
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([lx, 0.08, lz], 0.0, 0.0, PI * 0.5, [0.16, 0.06, 0.16])), solid([0.12, 0.12, 0.14], 0.75, 0.1));
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([lx, 0.44, lz], 0.0, 0.0, 0.0, [0.048, 0.68, 0.048])), chrome);
                }
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.76, 0.0], 0.0, 0.0, 0.0, [0.80, 0.08, 1.88])), chrome);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.86, 0.0], 0.0, 0.0, 0.0, [0.76, 0.14, 1.82])), solid([0.86, 0.85, 0.82], 0.82, 0.0));
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.08, 0.90, 0.18], 0.0, 0.18, 0.14, [0.84, 0.10, 1.24])), solid([0.62, 0.16, 0.18], 0.88, 0.0));
                // Side guard rails
                for sx in [-0.41f32, 0.41] {
                    draw_mesh(gl, u, atlas, &prims.capsule, &root.mul(trs([sx, 1.02, 0.0], PI * 0.5, 0.0, 0.0, [0.036, 1.25, 0.036])), chrome);
                }
                if (prop_hash & 1) == 0 {
                    prims.assets.fire_extinguisher.draw(gl, u, atlas, &root.mul(trs([0.72, 0.0, -0.58], 0.0, -0.45, 0.0, [1.10, 1.10, 1.10])), pbr_default);
                }
            }
            PropKind::PartyBalloon => {
                let cols = [[0.94, 0.16, 0.22], [0.98, 0.80, 0.14], [0.16, 0.78, 0.96]];
                for i in 0..3 {
                    let a = (i as f32 / 3.0) * TAU + prop.x;
                    let bob = (time_sec * 1.9 + i as f32 * 2.1 + prop.z).sin() * 0.08;
                    let ox = a.cos() * 0.22;
                    let oz = a.sin() * 0.22;
                    let h = 1.65 + (i as f32) * 0.22 + bob;
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([ox * 0.5, h * 0.5, oz * 0.5], ox * 0.18, 0.0, -oz * 0.18, [0.008, h, 0.008])), solid([0.92, 0.92, 0.90], 0.6, 0.0));
                    draw_mesh(gl, u, atlas, &prims.lathe_balloon, &root.mul(trs([ox, h, oz], 0.0, 0.0, 0.0, [0.34, 0.44, 0.34])), solid(cols[i], 0.12, 0.08));
                }
            }
            PropKind::Gravestone => {
                let stone = DrawStyle { mat: MaterialId::L1Concrete, tint: [0.46, 0.48, 0.45], rough: 0.88, metal: 0.02, ..Default::default() };
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.10, 0.0], 0.0, 0.0, 0.0, [0.76, 0.20, 0.34])), stone);
                draw_mesh(gl, u, atlas, &prims.lathe_gravestone, &root.mul(trs([0.0, 0.18, 0.0], 0.0, 0.0, 0.0, [0.64, 1.05, 0.18])), stone);
                draw_mesh(gl, u, atlas, &prims.cube, &root.mul(trs([0.0, 0.78, -0.092], 0.0, 0.0, 0.0, [0.06, 0.28, 0.02])), solid([0.24, 0.26, 0.24], 0.95, 0.0));
                draw_mesh(gl, u, atlas, &prims.cube, &root.mul(trs([0.0, 0.84, -0.092], 0.0, 0.0, 0.0, [0.18, 0.055, 0.02])), solid([0.24, 0.26, 0.24], 0.95, 0.0));
            }
            PropKind::PineTree => {
                let bark = solid([0.24, 0.17, 0.12], 0.92, 0.0);
                let needles = solid([0.09, 0.22, 0.14], 0.86, 0.0);
                draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([0.0, 1.15, 0.0], 0.0, 0.0, 0.0, [0.30, 2.30, 0.30])), bark);
                for (y, r, h, rot) in [(1.9f32, 1.95f32, 1.45f32, 0.0f32), (2.75, 1.56, 1.35, 0.5), (3.55, 1.18, 1.20, 1.1), (4.25, 0.76, 1.05, 1.7)] {
                    draw_mesh(gl, u, atlas, &prims.cone, &root.mul(trs([0.0, y, 0.0], 0.0, rot, 0.0, [r, h, r])), needles);
                }
            }
            PropKind::CrimsonTree => {
                let bark = solid([0.14, 0.06, 0.08], 0.90, 0.0);
                let crimson = DrawStyle { tint: [0.68, 0.10, 0.18], emissive: [0.46, 0.04, 0.10], emissive_strength: 0.42, rough: 0.78, ..Default::default() };
                draw_mesh(gl, u, atlas, &prims.capsule, &root.mul(trs([0.0, 1.65, 0.0], 0.08, 0.0, -0.06, [0.38, 3.4, 0.38])), bark);
                for (ox, oy, oz, rx, rz, s) in [(0.55f32, 2.85f32, 0.15f32, 0.3f32, -0.65f32, 1.15f32), (-0.52, 3.0, -0.18, -0.25, 0.62, 1.05), (0.05, 3.55, -0.35, 0.42, 0.1, 1.25)] {
                    draw_mesh(gl, u, atlas, &prims.capsule, &root.mul(trs([ox * 0.5, oy - 0.35, oz * 0.5], rx, 0.0, rz, [0.16, 1.4, 0.16])), bark);
                    draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([ox, oy, oz], 0.0, 0.0, 0.0, [s * 1.45, s * 0.85, s * 1.35])), crimson);
                }
                draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([0.0, 4.1, 0.0], 0.0, 0.0, 0.0, [2.1, 1.2, 2.0])), crimson);
            }
            PropKind::Chandelier => {
                let brass = DrawStyle { mat: MaterialId::PropMetal, tint: [0.88, 0.68, 0.28], rough: 0.24, metal: 0.94, ..Default::default() };
                let ch_y = (ceiling_h - 0.95).max(2.35);
                let c_root = Mat4::translation(prop.x, ch_y, prop.z);
                draw_mesh(gl, u, atlas, &prims.cylinder, &c_root.mul(trs([0.0, 0.46, 0.0], 0.0, 0.0, 0.0, [0.06, 0.96, 0.06])), brass);
                draw_mesh(gl, u, atlas, &prims.torus, &c_root.mul(trs([0.0, 0.0, 0.0], 0.0, 0.0, 0.0, [1.22, 0.65, 1.22])), brass);
                for i in 0..6 {
                    let a = (i as f32 / 6.0) * TAU;
                    let arm = c_root.mul(Mat4::rotate_y(a));
                    draw_mesh(gl, u, atlas, &prims.arch_tube, &arm.mul(trs([0.625, 0.0, 0.0], PI, 0.0, 0.0, [0.23, 0.24, 0.24])), brass);
                    draw_mesh(gl, u, atlas, &prims.lathe_lamp, &arm.mul(trs([0.74, -0.01, 0.0], 0.0, 0.0, 0.0, [0.14, 0.18, 0.14])), glow_style([1.0, 0.86, 0.56], 2.9));
                }
                vols.push(VolItem {
                    model: c_root.mul(trs([0.0, 0.05, 0.0], 0.0, 0.0, 0.0, [2.1, 1.5, 2.1])),
                    color: [1.0, 0.80, 0.42],
                    opacity: 0.12,
                    edge_power: 2.2,
                    use_diamond: false,
                    use_sphere: true,
                });
            }
            PropKind::ParkedCar => {
                // Sleek retro sedan silhouette w/ rounded cabin, tinted glass, wheels & headlights/taillights
                let paint = solid([0.22, 0.26, 0.34], 0.22, 0.68);
                let glass = DrawStyle { tint: [0.06, 0.09, 0.12], rough: 0.06, metal: 0.88, ..Default::default() };
                let wheel = solid([0.08, 0.08, 0.09], 0.82, 0.10);
                let rim = solid([0.72, 0.74, 0.78], 0.24, 0.92);
                // Main lower chassis & sculpted upper cabin
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.64, 0.0], 0.0, 0.0, 0.0, [1.82, 0.62, 4.18])), paint);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 1.16, 0.22], 0.0, 0.0, 0.0, [1.56, 0.56, 2.16])), paint);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 1.16, 0.22], 0.0, 0.0, 0.0, [1.60, 0.40, 2.02])), glass);
                // Chrome bumpers
                for bz in [-2.12f32, 2.12] {
                    draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.42, bz], 0.0, 0.0, 0.0, [1.84, 0.14, 0.12])), rim);
                }
                // 4 wheels w/ shiny rims
                for (wx, wz) in [(-0.88f32, -1.28f32), (0.88, -1.28), (-0.88, 1.28), (0.88, 1.28)] {
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([wx, 0.34, wz], 0.0, 0.0, PI * 0.5, [0.68, 0.26, 0.68])), wheel);
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([wx * 1.12, 0.34, wz], 0.0, 0.0, PI * 0.5, [0.38, 0.06, 0.38])), rim);
                }
                // Amber headlights (-Z) & crimson taillights (+Z)
                for sx in [-0.62f32, 0.62] {
                    draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([sx, 0.68, -2.09], 0.0, 0.0, 0.0, [0.34, 0.16, 0.05])), glow_style([1.0, 0.90, 0.66], 3.2));
                    draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([sx, 0.68, 2.09], 0.0, 0.0, 0.0, [0.34, 0.14, 0.05])), glow_style([1.0, 0.14, 0.10], 2.4));
                }
            }
            PropKind::HayBale => {
                let straw = DrawStyle { mat: MaterialId::L0Carpet, tint: [0.88, 0.72, 0.32], rough: 0.94, metal: 0.0, ..Default::default() };
                let twine = solid([0.36, 0.24, 0.14], 0.88, 0.0);
                draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([0.0, 0.66, 0.0], 0.0, 0.0, PI * 0.5, [1.32, 1.48, 1.32])), straw);
                for tx in [-0.42f32, 0.42] {
                    draw_mesh(gl, u, atlas, &prims.torus, &root.mul(trs([tx, 0.66, 0.0], 0.0, 0.0, PI * 0.5, [1.40, 0.20, 1.40])), twine);
                }
            }
            PropKind::VendingMachine => {
                let body = solid([0.16, 0.38, 0.52], 0.38, 0.55);
                let dark = solid([0.09, 0.13, 0.18], 0.55, 0.65);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 1.06, 0.0], 0.0, 0.0, 0.0, [1.08, 2.12, 0.82])), body);
                // Rear compressor grille & power cord panel so back views look authentic
                draw_mesh(gl, u, atlas, &prims.cube, &root.mul(trs([0.0, 0.52, 0.418], 0.0, 0.0, 0.0, [0.76, 0.64, 0.02])), dark);
                for ly in [1.18f32, 1.32, 1.46, 1.60, 1.74] {
                    draw_mesh(gl, u, atlas, &prims.cube, &root.mul(trs([0.0, ly, 0.418], 0.0, 0.0, 0.0, [0.80, 0.035, 0.02])), dark);
                }
                // Illuminated cyan Almond Water showcase window
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([-0.10, 1.32, -0.405], 0.0, 0.0, 0.0, [0.68, 1.18, 0.05])), glow_style([0.22, 0.88, 0.96], 1.5));
                // Tiny glowing Almond Water bottle silhouettes lined up inside
                for r in 0..3 {
                    for c in 0..4 {
                        draw_mesh(gl, u, atlas, &prims.lathe_bottle, &root.mul(trs([-0.31 + c as f32 * 0.14, 0.90 + r as f32 * 0.34, -0.43], 0.0, 0.0, 0.0, [0.09, 0.22, 0.09])), solid([0.92, 0.98, 1.0], 0.2, 0.2));
                    }
                }
                // Dispense chute + keypad + metal_trash_can beside the machine
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([-0.10, 0.38, -0.415], 0.0, 0.0, 0.0, [0.64, 0.28, 0.06])), solid([0.06, 0.07, 0.08], 0.5, 0.4));
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.38, 1.24, -0.425], 0.0, 0.0, 0.0, [0.16, 0.34, 0.04])), solid([0.14, 0.15, 0.18], 0.3, 0.7));
                prims.assets.trash_can.draw(gl, u, atlas, &root.mul(trs([0.86, 0.0, -0.04], 0.0, 0.15, 0.0, [0.78, 0.78, 0.78])), pbr_default);
            }
            PropKind::AngelStatue => {
                let marble = DrawStyle { mat: MaterialId::L1Concrete, tint: [0.84, 0.83, 0.79], rough: 0.58, metal: 0.02, ..Default::default() };
                // Stepped pedestal
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.18, 0.0], 0.0, 0.0, 0.0, [0.96, 0.36, 0.96])), marble);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.56, 0.0], 0.0, 0.0, 0.0, [0.72, 0.56, 0.72])), marble);
                // Robed angelic body + bowed head + serene halo ring
                draw_mesh(gl, u, atlas, &prims.cone, &root.mul(trs([0.0, 1.48, 0.0], 0.0, 0.0, 0.0, [0.58, 1.32, 0.48])), marble);
                draw_mesh(gl, u, atlas, &prims.lathe_torso, &root.mul(trs([0.0, 1.72, 0.0], 0.0, 0.0, 0.0, [0.42, 0.52, 0.30])), marble);
                draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([0.0, 2.34, -0.04], 0.18, 0.0, 0.0, [0.24, 0.28, 0.24])), marble);
                draw_mesh(gl, u, atlas, &prims.torus, &root.mul(trs([0.0, 2.58, 0.04], 0.25, 0.0, 0.0, [0.38, 0.18, 0.38])), glow_style([1.0, 0.92, 0.68], 1.8));
                // Swept sculpted feathered wings
                for sx in [-1.0f32, 1.0] {
                    draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([sx * 0.44, 1.98, 0.16], 0.20, sx * -0.42, sx * -0.52, [0.68, 0.92, 0.10])), marble);
                    draw_mesh(gl, u, atlas, &prims.cone, &root.mul(trs([sx * 0.74, 2.18, 0.26], 0.15, sx * -0.42, sx * -0.82, [0.28, 0.96, 0.09])), marble);
                }
            }
            PropKind::PoolLadder => {
                let chrome = DrawStyle { mat: MaterialId::PropMetal, tint: [0.84, 0.88, 0.90], rough: 0.14, metal: 0.96, ..Default::default() };
                for sx in [-0.30f32, 0.30] {
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([sx, 0.45, -0.18], 0.0, 0.0, 0.0, [0.055, 1.15, 0.055])), chrome);
                    draw_mesh(gl, u, atlas, &prims.arch_tube, &root.mul(trs([sx, 1.02, 0.05], 0.0, PI * 0.5, 0.0, [0.54, 0.58, 0.54])), chrome);
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([sx, 0.52, 0.28], 0.0, 0.0, 0.0, [0.055, 1.02, 0.055])), chrome);
                    // Deck escutcheon mount plates
                    draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([sx, 0.02, 0.28], 0.0, 0.0, 0.0, [0.14, 0.04, 0.14])), chrome);
                }
                for ry in [0.26f32, 0.54, 0.82] {
                    draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, ry, -0.18], 0.0, 0.0, 0.0, [0.60, 0.045, 0.09])), chrome);
                }
                // Iconic liminal white monobloc chair angled near alternating pool ladders on deck side (+Z)
                if (prop_hash & 1) == 0 {
                    prims.assets.monobloc_chair.draw(gl, u, atlas, &root.mul(trs([0.82, 0.0, 0.68], 0.0, -2.35, 0.0, [0.96, 0.96, 0.96])), pbr_default);
                }
            }
        }
    }
}

/// Collectible world pickups: Hero Almond Water bottle (`AlmondLabel` sleeve) / `plastic_thermos`,
/// 9V copper-top alkaline Battery, tactical chemical Glowstick, and archival VHS LoreNote + `cassette_player`.
pub unsafe fn draw_pickup(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    p: &PickupSpawn,
    floor_y: f32,
    time_sec: f32,
    vols: &mut Vec<VolItem>,
) {
    let bob = (time_sec * 2.4 + (p.id % 97) as f32).sin() * 0.045;
    let spin = time_sec * 1.15 + (p.id % 31) as f32;

    match p.kind {
        SpawnItemKind::AlmondWater => {
            if p.id % 4 == 0 {
                // Alternating hero style: CC0 Poly Haven plastic_thermos reserve canteen
                let m = trs([p.x, floor_y + 0.12 + bob, p.z], 0.0, spin, 0.04, [1.45, 1.45, 1.45]);
                unsafe {
                    draw_contact_shadow(gl, u, atlas, prims, p.x, floor_y, p.z, 0.22, 0.22, 0.36);
                    prims.assets.plastic_thermos.draw(
                        gl,
                        u,
                        atlas,
                        &m,
                        DrawStyle {
                            tint: [0.95, 1.0, 1.0],
                            emissive: [0.06, 0.42, 0.48],
                            emissive_strength: 0.28,
                            rough: -1.0,
                            metal: -1.0,
                            ..Default::default()
                        },
                    );
                }
                vols.push(VolItem {
                    model: trs([p.x, floor_y + 0.34 + bob, p.z], 0.0, 0.0, 0.0, [0.46, 0.56, 0.46]),
                    color: [0.28, 0.94, 0.98],
                    opacity: 0.17,
                    edge_power: 1.9,
                    use_diamond: false,
                    use_sphere: true,
                });
            } else {
                // Iconic Backrooms Almond Water Bottle (inner cream-aqua liquid + translucent frosted glass
                // shell + crisp wrap-around AlmondLabel sleeve + ribbed blue/metallic cap & tamper ring).
                let base = trs([p.x, floor_y + 0.13 + bob, p.z], 0.0, spin, 0.05, [0.26, 0.48, 0.26]);
                unsafe {
                    draw_contact_shadow(gl, u, atlas, prims, p.x, floor_y, p.z, 0.20, 0.20, 0.36);

                    // 1. Inner cream-aqua almond water liquid core (narrower 0.90x, shorter 0.78x)
                    let liquid_m = base.mul(trs([0.0, 0.025, 0.0], 0.0, 0.0, 0.0, [0.90, 0.78, 0.90]));
                    draw_mesh(
                        gl,
                        u,
                        atlas,
                        &prims.lathe_bottle,
                        &liquid_m,
                        DrawStyle {
                            tint: [0.80, 0.96, 0.94],
                            emissive: [0.16, 0.58, 0.62],
                            emissive_strength: 0.52,
                            rough: 0.16,
                            metal: 0.05,
                            ..Default::default()
                        },
                    );
                    // Meniscus ring glint at liquid surface
                    let meniscus_m = base.mul(trs([0.0, 0.54, 0.0], 0.0, 0.0, 0.0, [0.80, 0.12, 0.80]));
                    draw_mesh(
                        gl,
                        u,
                        atlas,
                        &prims.torus,
                        &meniscus_m,
                        DrawStyle {
                            tint: [0.92, 0.99, 0.99],
                            emissive: [0.34, 0.80, 0.84],
                            emissive_strength: 0.48,
                            rough: 0.08,
                            metal: 0.10,
                            ..Default::default()
                        },
                    );

                    // 2. Outer translucent frosted glass bottle silhouette (depth-safe after opaque liquid)
                    gl.enable(glow::BLEND);
                    gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
                    gl.depth_mask(false);
                    draw_mesh(
                        gl,
                        u,
                        atlas,
                        &prims.lathe_bottle,
                        &base,
                        DrawStyle {
                            tint: [0.86, 0.97, 0.98],
                            emissive: [0.12, 0.42, 0.48],
                            emissive_strength: 0.18,
                            rough: 0.10,
                            metal: 0.08,
                            alpha: 0.38,
                            ..Default::default()
                        },
                    );
                    gl.depth_mask(true);
                    gl.disable(glow::BLEND);

                    // 3. Crisp wrap-around M.E.G. ALMOND WATER / BADEM SUYU cylindrical sleeve outside glass
                    // Muted warm emissive keeps dark teal ink razor-sharp while staying legible in dim halls.
                    let sleeve_m = base.mul(trs([0.0, 0.35, 0.0], 0.0, 0.0, 0.0, [1.0, 1.0, 1.0]));
                    draw_mesh(
                        gl,
                        u,
                        atlas,
                        &prims.open_sleeve,
                        &sleeve_m,
                        DrawStyle {
                            mat: MaterialId::AlmondLabel,
                            tint: [1.0, 1.0, 1.0],
                            emissive: [0.24, 0.23, 0.20],
                            emissive_strength: 0.22,
                            rough: 0.42,
                            metal: 0.02,
                            ..Default::default()
                        },
                    );

                    // 4. Safety tamper ring + ribbed royal-blue/metallic screw cap
                    let tamper_m = base.mul(trs([0.0, 0.905, 0.0], 0.0, 0.0, 0.0, [0.47, 0.26, 0.47]));
                    draw_mesh(gl, u, atlas, &prims.torus, &tamper_m, solid([0.06, 0.38, 0.56], 0.34, 0.15));
                    let cap_m = base.mul(trs([0.0, 0.975, 0.0], 0.0, 0.0, 0.0, [0.42, 0.105, 0.42]));
                    draw_mesh(
                        gl,
                        u,
                        atlas,
                        &prims.cylinder,
                        &cap_m,
                        DrawStyle {
                            mat: MaterialId::PropMetal,
                            tint: [0.12, 0.46, 0.72],
                            rough: 0.26,
                            metal: 0.58,
                            ..Default::default()
                        },
                    );
                    let cap_rim = base.mul(trs([0.0, 1.028, 0.0], 0.0, 0.0, 0.0, [0.42, 0.18, 0.42]));
                    draw_mesh(gl, u, atlas, &prims.torus, &cap_rim, solid([0.24, 0.60, 0.84], 0.22, 0.65));
                }
                vols.push(VolItem {
                    model: trs([p.x, floor_y + 0.36 + bob, p.z], 0.0, 0.0, 0.0, [0.48, 0.58, 0.48]),
                    color: [0.40, 0.92, 0.88],
                    opacity: 0.16,
                    edge_power: 1.9,
                    use_diamond: false,
                    use_sphere: true,
                });
            }
        }
        SpawnItemKind::Battery => {
            // Detailed 9V copper-top alkaline battery with charcoal lower body, metallic copper collar,
            // silver trim bands, embossed +/- polarity plates, and circular/hex-style dual snap terminals.
            let body_root = trs([p.x, floor_y + 0.22 + bob, p.z], 0.10, spin * 0.9, 0.0, [1.0, 1.0, 1.0]);
            let silver = DrawStyle {
                mat: MaterialId::PropMetal,
                tint: [0.84, 0.87, 0.90],
                rough: 0.20,
                metal: 0.94,
                ..Default::default()
            };
            unsafe {
                draw_contact_shadow(gl, u, atlas, prims, p.x, floor_y, p.z, 0.18, 0.16, 0.34);
                // Dark matte charcoal lower body
                draw_mesh(
                    gl,
                    u,
                    atlas,
                    &prims.rounded_box,
                    &body_root.mul(trs([0.0, -0.02, 0.0], 0.0, 0.0, 0.0, [0.185, 0.22, 0.122])),
                    solid([0.09, 0.095, 0.105], 0.44, 0.30),
                );
                // Lower silver heel rim plate
                draw_mesh(
                    gl,
                    u,
                    atlas,
                    &prims.rounded_box,
                    &body_root.mul(trs([0.0, -0.128, 0.0], 0.0, 0.0, 0.0, [0.188, 0.022, 0.126])),
                    silver,
                );
                // Crisp copper-amber upper collar
                draw_mesh(
                    gl,
                    u,
                    atlas,
                    &prims.rounded_box,
                    &body_root.mul(trs([0.0, 0.095, 0.0], 0.0, 0.0, 0.0, [0.190, 0.092, 0.128])),
                    DrawStyle {
                        tint: [0.92, 0.52, 0.16],
                        emissive: [0.76, 0.36, 0.08],
                        emissive_strength: 0.58,
                        rough: 0.25,
                        metal: 0.85,
                        ..Default::default()
                    },
                );
                // Silver mid-seam collar trim ring
                draw_mesh(
                    gl,
                    u,
                    atlas,
                    &prims.rounded_box,
                    &body_root.mul(trs([0.0, 0.048, 0.0], 0.0, 0.0, 0.0, [0.194, 0.015, 0.132])),
                    silver,
                );
                // Embossed '+' / '-' polarity plates on front (-Z) & back (+Z)
                for z_dir in [-0.064f32, 0.064] {
                    // '+' emblem on left side
                    draw_mesh(gl, u, atlas, &prims.cube, &body_root.mul(trs([-0.048, 0.095, z_dir], 0.0, 0.0, 0.0, [0.036, 0.010, 0.008])), silver);
                    draw_mesh(gl, u, atlas, &prims.cube, &body_root.mul(trs([-0.048, 0.095, z_dir], 0.0, 0.0, 0.0, [0.010, 0.036, 0.008])), silver);
                    // '-' emblem on right side
                    draw_mesh(gl, u, atlas, &prims.cube, &body_root.mul(trs([0.048, 0.095, z_dir], 0.0, 0.0, 0.0, [0.036, 0.010, 0.008])), silver);
                }
                // Dual silver 9V snap terminals: positive circular stud & negative flared hex-like cup
                draw_mesh(gl, u, atlas, &prims.cylinder, &body_root.mul(trs([-0.048, 0.160, 0.0], 0.0, 0.0, 0.0, [0.040, 0.042, 0.040])), silver);
                draw_mesh(gl, u, atlas, &prims.cylinder, &body_root.mul(trs([0.048, 0.156, 0.0], 0.0, 0.0, 0.0, [0.056, 0.036, 0.056])), silver);
                draw_mesh(gl, u, atlas, &prims.rounded_box, &body_root.mul(trs([0.048, 0.172, 0.0], 0.0, PI * 0.25, 0.0, [0.058, 0.014, 0.058])), silver);
            }
            vols.push(VolItem {
                model: trs([p.x, floor_y + 0.24 + bob, p.z], 0.0, 0.0, 0.0, [0.42, 0.42, 0.42]),
                color: [1.0, 0.68, 0.25],
                opacity: 0.15,
                edge_power: 1.9,
                use_diamond: false,
                use_sphere: true,
            });
        }
        SpawnItemKind::Glowstick => {
            // Tactical chemical glowstick: bright inner liquid ampoule + translucent outer sheath + fluted cap & lanyard loop
            // (prims.capsule has diameter 0.50, so scale 0.112 -> 0.056m OD matching the 0.064m cap!)
            let root = trs([p.x, floor_y + 0.18 + bob * 0.5, p.z], 1.18, spin, 0.22, [1.0, 1.0, 1.0]);
            let c = [0.22, 1.0, 0.48];
            let rubber = solid([0.09, 0.10, 0.11], 0.68, 0.14);
            unsafe {
                // Bright inner glowing liquid ampoule core
                draw_mesh(gl, u, atlas, &prims.capsule, &root.mul(trs([0.0, -0.02, 0.0], 0.0, 0.0, 0.0, [0.076, 0.31, 0.076])), glow_style(c, 4.2));
                // Translucent outer tinted sheath
                gl.enable(glow::BLEND);
                gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
                gl.depth_mask(false);
                draw_mesh(
                    gl,
                    u,
                    atlas,
                    &prims.capsule,
                    &root.mul(trs([0.0, -0.02, 0.0], 0.0, 0.0, 0.0, [0.112, 0.37, 0.112])),
                    DrawStyle {
                        tint: [0.58, 1.0, 0.76],
                        emissive: c,
                        emissive_strength: 0.45,
                        rough: 0.12,
                        metal: 0.04,
                        alpha: 0.38,
                        ..Default::default()
                    },
                );
                gl.depth_mask(true);
                gl.disable(glow::BLEND);
                // Fluted dark rubber top cap, collar ribs, and hanging lanyard loop
                draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([0.0, 0.18, 0.0], 0.0, 0.0, 0.0, [0.064, 0.075, 0.064])), rubber);
                draw_mesh(gl, u, atlas, &prims.torus, &root.mul(trs([0.0, 0.155, 0.0], 0.0, 0.0, 0.0, [0.076, 0.08, 0.076])), rubber);
                draw_mesh(gl, u, atlas, &prims.torus, &root.mul(trs([0.0, 0.195, 0.0], 0.0, 0.0, 0.0, [0.076, 0.08, 0.076])), rubber);
                draw_mesh(gl, u, atlas, &prims.torus, &root.mul(trs([0.0, 0.238, 0.0], PI * 0.5, 0.0, 0.0, [0.055, 0.06, 0.055])), rubber);
                // Bottom sealed base plug
                draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([0.0, -0.20, 0.0], 0.0, 0.0, 0.0, [0.060, 0.036, 0.060])), rubber);
            }
            vols.push(VolItem {
                model: trs([p.x, floor_y + 0.18, p.z], 0.0, 0.0, 0.0, [0.55, 0.44, 0.55]),
                color: c,
                opacity: 0.24,
                edge_power: 1.8,
                use_diamond: false,
                use_sphere: true,
            });
        }
        SpawnItemKind::LoreNote => {
            // Curled VHS archival field report: angled clipboard folio + printed NotePaper sheet + CC0 cassette_player!
            let yaw = spin * 0.28;
            let folio_root = trs([p.x - 0.08, floor_y + 0.11 + bob * 0.35, p.z], -PI * 0.5 + 0.32, yaw, 0.04, [1.0, 1.0, 1.0]);
            unsafe {
                draw_contact_shadow(gl, u, atlas, prims, p.x, floor_y, p.z, 0.36, 0.30, 0.32);
                // Dark backing clipboard folio + metal clip
                draw_mesh(gl, u, atlas, &prims.rounded_box, &folio_root.mul(trs([0.0, 0.0, -0.015], 0.0, 0.0, 0.0, [0.40, 0.52, 0.022])), solid([0.16, 0.13, 0.10], 0.72, 0.08));
                draw_mesh(gl, u, atlas, &prims.rounded_box, &folio_root.mul(trs([0.0, 0.235, 0.008], 0.0, 0.0, 0.0, [0.16, 0.055, 0.025])), DrawStyle { mat: MaterialId::PropMetal, tint: [0.76, 0.78, 0.80], rough: 0.25, metal: 0.90, ..Default::default() });
                // Printed M.E.G. archival report paper (muted warm emissive keeps ink & red stamp legible)
                draw_mesh(
                    gl,
                    u,
                    atlas,
                    &prims.quad,
                    &folio_root.mul(trs([0.0, -0.01, 0.006], 0.0, 0.0, 0.0, [0.35, 0.45, 1.0])),
                    DrawStyle {
                        mat: MaterialId::NotePaper,
                        tint: [1.0, 1.0, 1.0],
                        emissive: [0.24, 0.22, 0.17],
                        emissive_strength: 0.28,
                        rough: 0.78,
                        metal: 0.0,
                        ..Default::default()
                    },
                );
                // Real CC0 Poly Haven cassette_player resting right next to the field report (scaled 2.1x)
                let tape_m = trs([p.x + 0.30, floor_y, p.z + 0.06], 0.0, yaw - 0.45, 0.0, [2.1, 2.1, 2.1]);
                prims.assets.cassette_player.draw(
                    gl,
                    u,
                    atlas,
                    &tape_m,
                    DrawStyle {
                        tint: [1.0, 1.0, 1.0],
                        rough: -1.0,
                        metal: -1.0,
                        ..Default::default()
                    },
                );
            }
            vols.push(VolItem {
                model: trs([p.x, floor_y + 0.18, p.z], 0.0, 0.0, 0.0, [0.56, 0.34, 0.56]),
                color: [1.0, 0.90, 0.56],
                opacity: 0.14,
                edge_power: 2.0,
                use_diamond: false,
                use_sphere: true,
            });
        }
    }
}

/// Active thrown Glowstick Flare casting neon colored glow.
pub unsafe fn draw_flare(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    f: &FlareState,
    floor_y: f32,
    vols: &mut Vec<VolItem>,
) {
    let fade = (f.life_left / 5.0).clamp(0.15, 1.0);
    let m = trs([f.x, floor_y + 0.045, f.z], PI * 0.5, f.id as f32 * 1.3, 0.05, [0.062, 0.46, 0.062]);
    let c = f.color;
    unsafe {
        draw_mesh(gl, u, atlas, &prims.capsule, &m, glow_style(c, 5.2 * fade));
    }
    vols.push(VolItem {
        model: trs([f.x, floor_y + 0.12, f.z], 0.0, 0.0, 0.0, [0.85, 0.52, 0.85]),
        color: c,
        opacity: 0.36 * fade,
        edge_power: 1.9,
        use_diamond: false,
        use_sphere: true,
    });
}

/// Industrial Fuse Box objective on steel pedestal with knife switch, LED indicator & security camera.
pub unsafe fn draw_fuse_box(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    f: &FuseState,
    floor_y: f32,
    time_sec: f32,
    vols: &mut Vec<VolItem>,
) {
    let root = Mat4::translation(f.x, floor_y, f.z).mul(Mat4::rotate_y(-f.yaw));
    let led_col = if f.activated { [0.18, 1.0, 0.42] } else { [1.0, 0.22, 0.14] };
    let pulse = if f.activated { 1.0 } else { 0.65 + 0.35 * (time_sec * 5.0).sin() };
    let pbr_default = DrawStyle { mat: MaterialId::SolidWhite, tint: [1.0, 1.0, 1.0], rough: -1.0, metal: -1.0, ..Default::default() };

    unsafe {
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.04, 0.0], 0.0, 0.0, 0.0, [0.58, 0.08, 0.44])), DrawStyle { mat: MaterialId::PropMetal, tint: [0.22, 0.24, 0.25], rough: 0.52, metal: 0.78, ..Default::default() });
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 0.62, 0.0], 0.0, 0.0, 0.0, [0.16, 1.12, 0.14])), DrawStyle { mat: MaterialId::PropMetal, tint: [0.28, 0.30, 0.32], rough: 0.48, metal: 0.80, ..Default::default() });
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 1.28, 0.0], 0.0, 0.0, 0.0, [0.56, 0.74, 0.30])), DrawStyle { mat: MaterialId::PropMetal, tint: [0.36, 0.39, 0.38], rough: 0.44, metal: 0.75, ..Default::default() });
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 1.62, -0.155], 0.0, 0.0, 0.0, [0.54, 0.11, 0.03])), DrawStyle { mat: MaterialId::HazardStripe, tint: [1.0, 1.0, 1.0], rough: 0.55, metal: 0.1, ..Default::default() });
        let lever_rx = if f.activated { -0.55 } else { 0.65 };
        draw_mesh(gl, u, atlas, &prims.capsule, &root.mul(trs([0.14, 1.28, -0.19], lever_rx, 0.0, 0.0, [0.06, 0.32, 0.06])), DrawStyle { mat: MaterialId::RustPipe, tint: [0.95, 0.72, 0.28], rough: 0.26, metal: 0.90, ..Default::default() });
        let led_style = glow_style(led_col, 2.3 * pulse);
        draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([-0.12, 1.38, -0.165], 0.0, 0.0, 0.0, [0.11, 0.11, 0.06])), led_style);
        draw_mesh(gl, u, atlas, &prims.lathe_lamp, &root.mul(trs([0.0, 1.66, 0.0], 0.0, 0.0, 0.0, [0.16, 0.22, 0.16])), led_style);
        // Slim steel conduit mount + CC0 security_camera overlooking the fuse panel corridor
        draw_mesh(gl, u, atlas, &prims.cylinder, &root.mul(trs([0.22, 1.92, 0.08], 0.0, 0.0, 0.0, [0.04, 0.56, 0.04])), DrawStyle { mat: MaterialId::PropMetal, tint: [0.24, 0.26, 0.28], rough: 0.45, metal: 0.82, ..Default::default() });
        draw_security_camera_with_led(gl, u, atlas, prims, &root.mul(Mat4::translation(0.22, 2.08, -0.02)), time_sec, f.x + f.z, pbr_default);
    }
    vols.push(VolItem {
        model: root.mul(trs([0.0, 1.78, 0.0], 0.0, 0.0, 0.0, [0.76, 0.76, 0.76])),
        color: led_col,
        opacity: 0.16 * pulse,
        edge_power: 2.0,
        use_diamond: false,
        use_sphere: true,
    });
}

/// Imposing industrial Exit Elevator Gate with sliding double brushed-steel doors,
/// 3 overhead fuse indicator LEDs, security camera, and luminous rescue interior glow when open!
pub unsafe fn draw_exit_gate(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    g: &ExitGateState,
    floor_y: f32,
    time_sec: f32,
    vols: &mut Vec<VolItem>,
) {
    let root = Mat4::translation(g.x, floor_y, g.z).mul(Mat4::rotate_y(-g.yaw));
    let frame_style = DrawStyle { mat: MaterialId::PropMetal, tint: [0.24, 0.26, 0.28], rough: 0.48, metal: 0.80, ..Default::default() };
    let door_style = DrawStyle { mat: MaterialId::PropMetal, tint: [0.68, 0.72, 0.74], rough: 0.28, metal: 0.92, ..Default::default() };
    let pbr_default = DrawStyle { mat: MaterialId::SolidWhite, tint: [1.0, 1.0, 1.0], rough: -1.0, metal: -1.0, ..Default::default() };
    let slide = if g.open { 0.68 } else { 0.0 };
    let sign_col = if g.open { [0.18, 1.0, 0.50] } else { [1.0, 0.24, 0.14] };

    unsafe {
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([-1.42, 1.48, 0.0], 0.0, 0.0, 0.0, [0.42, 2.96, 0.72])), frame_style);
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([1.42, 1.48, 0.0], 0.0, 0.0, 0.0, [0.42, 2.96, 0.72])), frame_style);
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 2.74, 0.0], 0.0, 0.0, 0.0, [3.26, 0.48, 0.76])), frame_style);
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 2.50, -0.39], 0.0, 0.0, 0.0, [2.46, 0.16, 0.05])), DrawStyle { mat: MaterialId::HazardStripe, rough: 0.5, metal: 0.15, ..Default::default() });
        let back_col = if g.open { [0.42, 0.88, 0.56] } else { [0.06, 0.07, 0.08] };
        draw_mesh(
            gl, u, atlas, &prims.cube,
            &root.mul(trs([0.0, 1.26, 0.28], 0.0, 0.0, 0.0, [2.36, 2.52, 0.14])),
            DrawStyle {
                mat: MaterialId::L1Concrete,
                tint: back_col,
                emissive: if g.open { [0.22, 0.92, 0.48] } else { [0.0, 0.0, 0.0] },
                emissive_strength: if g.open { 1.05 } else { 0.0 },
                ..Default::default()
            },
        );
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([-0.60 - slide, 1.26, -0.14], 0.0, 0.0, 0.0, [1.18, 2.50, 0.08])), door_style);
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.60 + slide, 1.26, -0.14], 0.0, 0.0, 0.0, [1.18, 2.50, 0.08])), door_style);
        let pulse = 0.88 + 0.12 * (time_sec * 4.0).sin();
        draw_mesh(gl, u, atlas, &prims.rounded_box, &root.mul(trs([0.0, 2.86, -0.40], 0.0, 0.0, 0.0, [1.22, 0.18, 0.06])), glow_style(sign_col, 1.85 * pulse));
        let req = g.fuses_required.max(1).min(3) as usize;
        for i in 0..req {
            let lit = (i as u8) < g.fuses_active;
            let lc = if lit { [0.16, 0.98, 0.42] } else { [0.95, 0.18, 0.12] };
            let ox = (i as f32 - (req - 1) as f32 * 0.5) * 0.54;
            draw_mesh(gl, u, atlas, &prims.sphere, &root.mul(trs([ox, 2.66, -0.41], 0.0, 0.0, 0.0, [0.14, 0.14, 0.07])), glow_style(lc, if lit { 2.1 } else { 1.4 }));
        }
        // High-mounted CC0 security_camera angled downward across the Exit Gate threshold
        draw_security_camera_with_led(
            gl,
            u,
            atlas,
            prims,
            &root.mul(Mat4::translation(1.18, 2.98, -0.34)).mul(Mat4::rotate_y(-0.22)),
            time_sec,
            g.x + g.z,
            pbr_default,
        );
    }
    if g.open {
        vols.push(VolItem {
            model: root.mul(trs([0.0, 1.35, -1.20], -PI * 0.5, 0.0, 0.0, [1.45, 2.2, 1.45])),
            color: [0.30, 0.96, 0.56],
            opacity: 0.12,
            edge_power: 1.7,
            use_diamond: false,
            use_sphere: false,
        });
    } else {
        vols.push(VolItem {
            model: root.mul(trs([0.0, 2.86, -0.45], 0.0, 0.0, 0.0, [1.3, 0.60, 0.80])),
            color: sign_col,
            opacity: 0.16,
            edge_power: 1.8,
            use_diamond: false,
            use_sphere: true,
        });
    }
}

/// Quick ping marker beacon visible across hallways.
pub fn queue_ping_marker(p: &PingMarker, time_sec: f32, vols: &mut Vec<VolItem>) {
    let col = match p.kind {
        QuickPingKind::Danger => [1.0, 0.20, 0.18],
        QuickPingKind::Item => [0.18, 0.90, 1.0],
        QuickPingKind::Here => [1.0, 0.84, 0.22],
        QuickPingKind::GroupUp => [0.28, 1.0, 0.45],
        QuickPingKind::Exit => [0.22, 1.0, 0.68],
    };
    let fade = (p.ttl / 2.0).clamp(0.0, 1.0);
    let bob = (time_sec * 4.0 + p.id as f32).sin() * 0.12;
    vols.push(VolItem {
        model: trs([p.x, p.y + 0.9 + bob, p.z], 0.0, time_sec * 2.0, 0.0, [0.28, 0.40, 0.28]),
        color: col,
        opacity: 0.65 * fade,
        edge_power: 1.0,
        use_diamond: true,
        use_sphere: false,
    });
    vols.push(VolItem {
        model: trs([p.x, p.y + 1.5, p.z], 0.0, 0.0, 0.0, [0.12, 2.6, 0.12]),
        color: col,
        opacity: 0.22 * fade,
        edge_power: 1.6,
        use_diamond: false,
        use_sphere: false,
    });
}

/// Glowing fluorescent panel diffuser + optional volumetric dust cone shaft underneath.
pub unsafe fn draw_ceiling_diffuser(
    gl: &glow::Context,
    u: &SceneUniforms,
    atlas: &TextureAtlas,
    prims: &Primitives,
    light: &LightSpec,
    biome: BiomeId,
    flicker_mult: f32,
    vols: &mut Vec<VolItem>,
) {
    let alive = light.intensity > 0.01 && flicker_mult > 0.04;
    let (sx, sz) = match biome {
        BiomeId::Level0Lobby | BiomeId::Level1Habitable | BiomeId::Level4Office | BiomeId::Level52School => (1.42, 0.54),
        BiomeId::Level2PipeDreams | BiomeId::Level3Electrical | BiomeId::LevelRun => (1.44, 0.22),
        BiomeId::Poolrooms => (2.18, 2.18),
        _ => (1.28, 0.44),
    };
    let m = trs([light.x, light.y + 0.01, light.z], PI * 0.5, 0.0, 0.0, [sx, sz, 1.0]);
    let panel_col = if alive {
        [
            (light.color[0] * flicker_mult).min(1.0),
            (light.color[1] * flicker_mult).min(1.0),
            (light.color[2] * flicker_mult).min(1.0),
        ]
    } else {
        [0.18, 0.17, 0.15]
    };
    unsafe {
        draw_mesh(
            gl, u, atlas, &prims.quad, &m,
            DrawStyle {
                mat: MaterialId::LightDiffuser,
                tint: panel_col,
                emissive: if alive { light.color } else { [0.0, 0.0, 0.0] },
                emissive_strength: if alive { 2.6 * flicker_mult } else { 0.0 },
                unlit: alive,
                rough: 0.3,
                ..Default::default()
            },
        );
    }

    if alive {
        let (cone_h, cone_r, op) = match biome {
            BiomeId::Poolrooms => (4.55, 2.55, 0.24),
            BiomeId::Level0Lobby => (2.6, 1.35, 0.045 * flicker_mult),
            BiomeId::Level1Habitable => (3.0, 1.55, 0.068 * flicker_mult),
            BiomeId::Level2PipeDreams => (2.3, 1.25, 0.072 * flicker_mult),
            BiomeId::LevelRun => (2.9, 1.45, 0.095 * flicker_mult),
            BiomeId::Level3999Arcade => (3.4, 1.65, 0.085 * flicker_mult),
            _ => (2.7, 1.35, 0.052 * flicker_mult),
        };
        vols.push(VolItem {
            model: trs([light.x, light.y - cone_h * 0.5, light.z], 0.0, 0.0, 0.0, [cone_r, cone_h, cone_r]),
            color: light.color,
            opacity: op,
            edge_power: 1.9,
            use_diamond: false,
            use_sphere: false,
        });
    }
}

// ============================================================================
// High-detail smooth-shaded primitive mesh builders
// ============================================================================

const BOTTLE_PROFILE: &[(f32, f32)] = &[
    (0.0, 0.0), (0.42, 0.02), (0.48, 0.08), (0.46, 0.42), (0.48, 0.58), (0.42, 0.68), (0.20, 0.80), (0.18, 0.92), (0.22, 0.96), (0.18, 1.0), (0.0, 1.0),
];
const BALLOON_PROFILE: &[(f32, f32)] = &[
    (0.0, 0.0), (0.07, 0.03), (0.04, 0.07), (0.16, 0.16), (0.34, 0.36), (0.48, 0.58), (0.49, 0.72), (0.40, 0.88), (0.22, 0.97), (0.0, 1.0),
];
const LAMP_PROFILE: &[(f32, f32)] = &[
    (0.0, 0.0), (0.18, 0.02), (0.24, 0.18), (0.38, 0.45), (0.40, 0.68), (0.26, 0.88), (0.08, 0.98), (0.0, 1.0),
];
const TORSO_PROFILE: &[(f32, f32)] = &[
    (0.0, 0.0), (0.34, 0.03), (0.36, 0.14), (0.33, 0.34), (0.41, 0.56), (0.49, 0.78), (0.47, 0.91), (0.28, 0.98), (0.0, 1.0),
];

unsafe fn upload_mesh(
    gl: &glow::Context,
    data: &(Vec<Vertex>, Vec<u32>),
) -> Result<PrimitiveMesh, String> {
    let (verts, indices) = data;
    unsafe {
        let vao = gl.create_vertex_array()?;
        let vbo = gl.create_buffer()?;
        let ebo = gl.create_buffer()?;
        gl.bind_vertex_array(Some(vao));

        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        let vb = std::slice::from_raw_parts(
            verts.as_ptr() as *const u8,
            verts.len() * std::mem::size_of::<Vertex>(),
        );
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, vb, glow::STATIC_DRAW);

        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
        let ib = std::slice::from_raw_parts(
            indices.as_ptr() as *const u8,
            indices.len() * std::mem::size_of::<u32>(),
        );
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, ib, glow::STATIC_DRAW);

        let stride = std::mem::size_of::<Vertex>() as i32;
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 12);
        gl.enable_vertex_attrib_array(2);
        gl.vertex_attrib_pointer_f32(2, 2, glow::FLOAT, false, stride, 24);
        gl.enable_vertex_attrib_array(3);
        gl.vertex_attrib_pointer_f32(3, 3, glow::FLOAT, false, stride, 32);
        gl.enable_vertex_attrib_array(4);
        gl.vertex_attrib_pointer_f32(4, 4, glow::FLOAT, false, stride, 44);
        gl.bind_vertex_array(None);

        Ok(PrimitiveMesh { vao, vbo, ebo, index_count: indices.len() as i32 })
    }
}

#[inline]
fn norm3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1e-6 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0, 1.0, 0.0] }
}

fn push_v(verts: &mut Vec<Vertex>, pos: [f32; 3], normal: [f32; 3], uv: [f32; 2], tangent: [f32; 3]) {
    verts.push(Vertex { pos, normal: norm3(normal), uv, tangent: norm3(tangent), color_ao: [1.0, 1.0, 1.0, 1.0] });
}

fn build_quad() -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::with_capacity(4);
    push_v(&mut v, [-0.5, -0.5, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0], [1.0, 0.0, 0.0]);
    push_v(&mut v, [0.5, -0.5, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0], [1.0, 0.0, 0.0]);
    push_v(&mut v, [0.5, 0.5, 0.0], [0.0, 0.0, 1.0], [1.0, 1.0], [1.0, 0.0, 0.0]);
    push_v(&mut v, [-0.5, 0.5, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0], [1.0, 0.0, 0.0]);
    (v, vec![0, 1, 2, 0, 2, 3])
}

fn build_disc(segs: usize) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::with_capacity(segs + 2);
    let mut idx = Vec::with_capacity(segs * 3);
    push_v(&mut v, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.5, 0.5], [1.0, 0.0, 0.0]);
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * TAU;
        push_v(&mut v, [a.cos() * 0.5, 0.0, a.sin() * 0.5], [0.0, 1.0, 0.0], [a.cos() * 0.5 + 0.5, a.sin() * 0.5 + 0.5], [1.0, 0.0, 0.0]);
    }
    for s in 0..segs as u32 {
        idx.extend_from_slice(&[0, s + 2, s + 1]);
    }
    (v, idx)
}

fn build_cube() -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::with_capacity(24);
    let mut i = Vec::with_capacity(36);
    let faces: [([f32; 3], [f32; 3], [[f32; 3]; 4]); 6] = [
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]]),
        ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [[0.5, -0.5, -0.5], [-0.5, -0.5, -0.5], [-0.5, 0.5, -0.5], [0.5, 0.5, -0.5]]),
        ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [[0.5, -0.5, 0.5], [0.5, -0.5, -0.5], [0.5, 0.5, -0.5], [0.5, 0.5, 0.5]]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [[-0.5, -0.5, -0.5], [-0.5, -0.5, 0.5], [-0.5, 0.5, 0.5], [-0.5, 0.5, -0.5]]),
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [[-0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.5, 0.5, -0.5], [-0.5, 0.5, -0.5]]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [[-0.5, -0.5, -0.5], [0.5, -0.5, -0.5], [0.5, -0.5, 0.5], [-0.5, -0.5, 0.5]]),
    ];
    for (n, t, pts) in faces {
        let base = v.len() as u32;
        push_v(&mut v, pts[0], n, [0.0, 0.0], t);
        push_v(&mut v, pts[1], n, [1.0, 0.0], t);
        push_v(&mut v, pts[2], n, [1.0, 1.0], t);
        push_v(&mut v, pts[3], n, [0.0, 1.0], t);
        i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    (v, i)
}

/// Smooth-shaded beveled rounded unit box projected onto inner core + radius `r`.
fn build_rounded_box(r: f32, sub: usize) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    let core = (0.5 - r).max(0.05);
    let faces: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ];
    let n = sub + 2; // grid steps per face
    for (fnrm, fu, fv) in faces {
        let base = v.len() as u32;
        for j in 0..=n {
            let tv = j as f32 / n as f32;
            let sv = tv * 2.0 - 1.0;
            for i in 0..=n {
                let tu = i as f32 / n as f32;
                let su = tu * 2.0 - 1.0;
                let px = (fnrm[0] + fu[0] * su + fv[0] * sv) * 0.5;
                let py = (fnrm[1] + fu[1] * su + fv[1] * sv) * 0.5;
                let pz = (fnrm[2] + fu[2] * su + fv[2] * sv) * 0.5;
                let cx = px.clamp(-core, core);
                let cy = py.clamp(-core, core);
                let cz = pz.clamp(-core, core);
                let dx = px - cx;
                let dy = py - cy;
                let dz = pz - cz;
                let dlen = (dx * dx + dy * dy + dz * dz).sqrt();
                let (nx, ny, nz) = if dlen > 1e-6 { (dx / dlen, dy / dlen, dz / dlen) } else { (fnrm[0], fnrm[1], fnrm[2]) };
                push_v(&mut v, [cx + nx * r, cy + ny * r, cz + nz * r], [nx, ny, nz], [tu, tv], fu);
            }
        }
        let stride = (n + 1) as u32;
        for j in 0..n as u32 {
            for i in 0..n as u32 {
                let a = base + j * stride + i;
                let b = a + stride;
                idx.extend_from_slice(&[a, a + 1, b + 1, a, b + 1, b]);
            }
        }
    }
    (v, idx)
}

/// Smooth hemisphere-capped Capsule aligned along Y, total height `total_h`, diameter `dia`.
fn build_capsule(lon: usize, hemi_rings: usize, dia: f32, total_h: f32) -> (Vec<Vertex>, Vec<u32>) {
    let r = dia * 0.5;
    let cyl_half = (total_h * 0.5 - r).max(0.0);
    let mut prof: Vec<(f32, f32)> = Vec::with_capacity(hemi_rings * 2 + 2);
    for i in 0..=hemi_rings {
        let a = -PI * 0.5 + (i as f32 / hemi_rings as f32) * PI * 0.5;
        prof.push((a.cos() * r, -cyl_half + a.sin() * r));
    }
    for i in 0..=hemi_rings {
        let a = (i as f32 / hemi_rings as f32) * PI * 0.5;
        prof.push((a.cos() * r, cyl_half + a.sin() * r));
    }
    build_lathe(lon, &prof)
}

/// Smooth revolved lathe mesh from bottom-to-top `(radius, y)` profile with CCW outward winding.
fn build_lathe(segs: usize, profile: &[(f32, f32)]) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    let pn = profile.len();
    for (pi, &(r, y)) in profile.iter().enumerate() {
        let (pr, py) = if pi > 0 { profile[pi - 1] } else { (r, y) };
        let (nr, ny) = if pi + 1 < pn { profile[pi + 1] } else { (r, y) };
        let dr = nr - pr;
        let dy = ny - py;
        let t_len = (dr * dr + dy * dy).sqrt().max(1e-6);
        let n_rad = dy / t_len;
        let n_y = -dr / t_len;
        let vt = pi as f32 / (pn - 1).max(1) as f32;
        for s in 0..=segs {
            let ut = s as f32 / segs as f32;
            let th = ut * TAU;
            let ct = th.cos();
            let st = th.sin();
            push_v(&mut v, [ct * r, y, st * r], [ct * n_rad, n_y, st * n_rad], [ut, vt], [-st, 0.0, ct]);
        }
    }
    let stride = (segs + 1) as u32;
    for pi in 0..(pn - 1) as u32 {
        for s in 0..segs as u32 {
            let a = pi * stride + s;
            let b = a + stride;
            // Bottom-to-top lathe outward CCW winding: (b - a) x (a+1 - a) = +normal
            idx.extend_from_slice(&[a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    (v, idx)
}

/// Smooth Torus or partial Arc tube (`arc_rad = PI` yields a clean arch tube / gooseneck!).
fn build_torus(major_segs: usize, minor_segs: usize, major_r: f32, minor_r: f32, arc_rad: f32) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    for i in 0..=major_segs {
        let u = i as f32 / major_segs as f32;
        let th = u * arc_rad;
        let ct = th.cos();
        let st = th.sin();
        for j in 0..=minor_segs {
            let vv = j as f32 / minor_segs as f32;
            let ph = vv * TAU;
            let cp = ph.cos();
            let sp = ph.sin();
            let rr = major_r + minor_r * cp;
            let px = rr * ct;
            let py = minor_r * sp;
            let pz = rr * st;
            let nx = cp * ct;
            let ny = sp;
            let nz = cp * st;
            push_v(&mut v, [px, py, pz], [nx, ny, nz], [u, vv], [-st, 0.0, ct]);
        }
    }
    let stride = (minor_segs + 1) as u32;
    for i in 0..major_segs as u32 {
        for j in 0..minor_segs as u32 {
            let a = i * stride + j;
            let b = a + stride;
            idx.extend_from_slice(&[a, a + 1, b + 1, a, b + 1, b]);
        }
    }
    (v, idx)
}

/// Upright half-torus arch tube in the XY plane curving from `(-major_r,0,0)` over `(0,+major_r,0)` to `(+major_r,0,0)`.
fn build_arch_tube(major_segs: usize, minor_segs: usize, major_r: f32, minor_r: f32) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    for i in 0..=major_segs {
        let u = i as f32 / major_segs as f32;
        let th = u * PI;
        let ct = th.cos();
        let st = th.sin();
        for j in 0..=minor_segs {
            let vv = j as f32 / minor_segs as f32;
            let ph = vv * TAU;
            let cp = ph.cos();
            let sp = ph.sin();
            let rr = major_r + minor_r * cp;
            let px = rr * ct;
            let py = rr * st;
            let pz = minor_r * sp;
            let nx = cp * ct;
            let ny = cp * st;
            let nz = sp;
            push_v(&mut v, [px, py, pz], [nx, ny, nz], [u, vv], [-st, ct, 0.0]);
        }
    }
    let stride = (minor_segs + 1) as u32;
    for i in 0..major_segs as u32 {
        for j in 0..minor_segs as u32 {
            let a = i * stride + j;
            let b = a + stride;
            // Upright XY arch outward CCW winding: (b - a) x (a+1 - a) = +normal
            idx.extend_from_slice(&[a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    (v, idx)
}

/// Closed smooth tapered Cone (apex at +0.5, circular base diameter 1.0 at -0.5).
fn build_cone(segs: usize) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * TAU;
        let c = a.cos();
        let sn = a.sin();
        let u = s as f32 / segs as f32;
        let n = norm3([c, 0.5, sn]);
        push_v(&mut v, [c * 0.5, -0.5, sn * 0.5], n, [u, 0.0], [-sn, 0.0, c]);
        push_v(&mut v, [0.0, 0.5, 0.0], n, [u, 1.0], [-sn, 0.0, c]);
    }
    for s in 0..segs as u32 {
        let b = s * 2;
        idx.extend_from_slice(&[b, b + 3, b + 2]);
    }
    let bc = v.len() as u32;
    push_v(&mut v, [0.0, -0.5, 0.0], [0.0, -1.0, 0.0], [0.5, 0.5], [1.0, 0.0, 0.0]);
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * TAU;
        push_v(&mut v, [a.cos() * 0.5, -0.5, a.sin() * 0.5], [0.0, -1.0, 0.0], [a.cos() * 0.5 + 0.5, a.sin() * 0.5 + 0.5], [1.0, 0.0, 0.0]);
    }
    for s in 0..segs as u32 {
        idx.extend_from_slice(&[bc, bc + 1 + s, bc + 2 + s]);
    }
    (v, idx)
}

/// Arched gravestone prism resting on y=0 with smooth rounded top crown.
fn build_gravestone() -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    let segs = 12usize;
    let mut outline: Vec<[f32; 2]> = Vec::new();
    outline.push([-0.5, 0.0]);
    outline.push([0.5, 0.0]);
    for i in 0..=segs {
        let a = (i as f32 / segs as f32) * PI;
        outline.push([a.cos() * 0.5, 0.52 + a.sin() * 0.44]);
    }
    let n = outline.len();
    let fc = v.len() as u32;
    push_v(&mut v, [0.0, 0.45, -0.5], [0.0, 0.0, -1.0], [0.5, 0.5], [-1.0, 0.0, 0.0]);
    for p in &outline {
        push_v(&mut v, [p[0], p[1], -0.5], [0.0, 0.0, -1.0], [p[0] + 0.5, p[1]], [-1.0, 0.0, 0.0]);
    }
    let bc = v.len() as u32;
    push_v(&mut v, [0.0, 0.45, 0.5], [0.0, 0.0, 1.0], [0.5, 0.5], [1.0, 0.0, 0.0]);
    for p in &outline {
        push_v(&mut v, [p[0], p[1], 0.5], [0.0, 0.0, 1.0], [p[0] + 0.5, p[1]], [1.0, 0.0, 0.0]);
    }
    for i in 0..n as u32 {
        let next = (i + 1) % n as u32;
        idx.extend_from_slice(&[fc, fc + 1 + next, fc + 1 + i]);
        idx.extend_from_slice(&[bc, bc + 1 + i, bc + 1 + next]);
        let p0 = outline[i as usize];
        let p1 = outline[next as usize];
        let en = norm3([p1[1] - p0[1], -(p1[0] - p0[0]), 0.0]);
        let base = v.len() as u32;
        push_v(&mut v, [p0[0], p0[1], -0.5], en, [0.0, 0.0], [0.0, 0.0, 1.0]);
        push_v(&mut v, [p1[0], p1[1], -0.5], en, [1.0, 0.0], [0.0, 0.0, 1.0]);
        push_v(&mut v, [p1[0], p1[1], 0.5], en, [1.0, 1.0], [0.0, 0.0, 1.0]);
        push_v(&mut v, [p0[0], p0[1], 0.5], en, [0.0, 1.0], [0.0, 0.0, 1.0]);
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    (v, idx)
}

fn build_cylinder(segs: usize) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * TAU;
        let c = a.cos();
        let sn = a.sin();
        let u = s as f32 / segs as f32;
        push_v(&mut v, [c * 0.5, -0.5, sn * 0.5], [c, 0.0, sn], [u, 0.0], [-sn, 0.0, c]);
        push_v(&mut v, [c * 0.5, 0.5, sn * 0.5], [c, 0.0, sn], [u, 1.0], [-sn, 0.0, c]);
    }
    for s in 0..segs {
        let b = (s * 2) as u32;
        idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
    }
    let tc = v.len() as u32;
    push_v(&mut v, [0.0, 0.5, 0.0], [0.0, 1.0, 0.0], [0.5, 0.5], [1.0, 0.0, 0.0]);
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * TAU;
        push_v(&mut v, [a.cos() * 0.5, 0.5, a.sin() * 0.5], [0.0, 1.0, 0.0], [a.cos() * 0.5 + 0.5, a.sin() * 0.5 + 0.5], [1.0, 0.0, 0.0]);
    }
    for s in 0..segs {
        idx.extend_from_slice(&[tc, tc + 1 + (s + 1) as u32, tc + 1 + s as u32]);
    }
    let bc = v.len() as u32;
    push_v(&mut v, [0.0, -0.5, 0.0], [0.0, -1.0, 0.0], [0.5, 0.5], [1.0, 0.0, 0.0]);
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * TAU;
        push_v(&mut v, [a.cos() * 0.5, -0.5, a.sin() * 0.5], [0.0, -1.0, 0.0], [a.cos() * 0.5 + 0.5, a.sin() * 0.5 + 0.5], [1.0, 0.0, 0.0]);
    }
    for s in 0..segs {
        idx.extend_from_slice(&[bc, bc + 1 + s as u32, bc + 1 + (s + 1) as u32]);
    }
    (v, idx)
}

fn build_sphere(lon: usize, lat: usize) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    for y in 0..=lat {
        let vt = y as f32 / lat as f32;
        let phi = vt * PI;
        let sp = phi.sin();
        let cp = phi.cos();
        for x in 0..=lon {
            let ut = x as f32 / lon as f32;
            let th = ut * TAU;
            let st = th.sin();
            let ct = th.cos();
            let nx = sp * ct;
            let ny = cp;
            let nz = sp * st;
            push_v(&mut v, [nx * 0.5, ny * 0.5, nz * 0.5], [nx, ny, nz], [ut, 1.0 - vt], [-st, 0.0, ct]);
        }
    }
    let stride = (lon + 1) as u32;
    for y in 0..lat as u32 {
        for x in 0..lon as u32 {
            let a = y * stride + x;
            let b = a + stride;
            idx.extend_from_slice(&[a, a + 1, b + 1, a, b + 1, b]);
        }
    }
    (v, idx)
}

/// Open cylindrical label sleeve centered at origin with outward CCW winding.
/// UV `u=0.5` faces `+Z` (left-to-right reading when viewed from outside) and `v=0..1` runs bottom-to-top.
fn build_open_sleeve(segs: usize, radius: f32, height: f32) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::with_capacity((segs + 1) * 2);
    let mut idx = Vec::with_capacity(segs * 6);
    let half_h = height * 0.5;
    for s in 0..=segs {
        let u = s as f32 / segs as f32;
        let th = (u - 0.5) * TAU;
        let st = th.sin();
        let ct = th.cos();
        let nx = st;
        let nz = ct;
        let tan = [ct, 0.0, -st];
        push_v(&mut v, [nx * radius, -half_h, nz * radius], [nx, 0.0, nz], [u, 0.0], tan);
        push_v(&mut v, [nx * radius, half_h, nz * radius], [nx, 0.0, nz], [u, 1.0], tan);
    }
    for s in 0..segs as u32 {
        let b = s * 2;
        // (b+2 - b) x (b+3 - b) = +T x (+T + +Y) = +N outward
        idx.extend_from_slice(&[b, b + 2, b + 3, b, b + 3, b + 1]);
    }
    (v, idx)
}

fn build_open_cone(segs: usize) -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    let r_top = 0.24f32;
    let r_bot = 0.62f32;
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * TAU;
        let c = a.cos();
        let sn = a.sin();
        let u = s as f32 / segs as f32;
        let nn = norm3([c, 0.35, sn]);
        push_v(&mut v, [c * r_bot, -0.5, sn * r_bot], nn, [u, 0.0], [-sn, 0.0, c]);
        push_v(&mut v, [c * r_top, 0.5, sn * r_top], nn, [u, 1.0], [-sn, 0.0, c]);
    }
    for s in 0..segs {
        let b = (s * 2) as u32;
        idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
    }
    (v, idx)
}

fn build_smiler_grin() -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    let segs = 22;
    for i in 0..=segs {
        let t = (i as f32 / segs as f32) * 2.0 - 1.0;
        let x = t * 0.52;
        let arc_y = t * t * 0.36 - 0.14;
        let thick = (1.0 - t * t).max(0.0).sqrt() * 0.055 + 0.008;
        push_v(&mut v, [x, arc_y - thick * 0.5, 0.0], [0.0, 0.0, 1.0], [0.5, 0.0], [1.0, 0.0, 0.0]);
        push_v(&mut v, [x, arc_y + thick * 0.5, 0.0], [0.0, 0.0, 1.0], [0.5, 1.0], [1.0, 0.0, 0.0]);
    }
    for i in 0..segs as u32 {
        let b = i * 2;
        idx.extend_from_slice(&[b, b + 2, b + 3, b, b + 3, b + 1]);
    }
    (v, idx)
}

fn build_diamond() -> (Vec<Vertex>, Vec<u32>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    let top = [0.0, 0.6, 0.0];
    let bot = [0.0, -0.6, 0.0];
    let ring = [[0.45, 0.0, 0.0], [0.0, 0.0, 0.45], [-0.45, 0.0, 0.0], [0.0, 0.0, -0.45]];
    for i in 0..4 {
        let a = ring[i];
        let b = ring[(i + 1) % 4];
        let n = [a[0] + b[0], 0.5, a[2] + b[2]];
        let base = v.len() as u32;
        push_v(&mut v, top, n, [0.5, 1.0], [1.0, 0.0, 0.0]);
        push_v(&mut v, a, n, [0.0, 0.5], [1.0, 0.0, 0.0]);
        push_v(&mut v, b, n, [1.0, 0.5], [1.0, 0.0, 0.0]);
        idx.extend_from_slice(&[base, base + 2, base + 1]);

        let nb = [a[0] + b[0], -0.5, a[2] + b[2]];
        let base2 = v.len() as u32;
        push_v(&mut v, bot, nb, [0.5, 0.0], [1.0, 0.0, 0.0]);
        push_v(&mut v, b, nb, [1.0, 0.5], [1.0, 0.0, 0.0]);
        push_v(&mut v, a, nb, [0.0, 0.5], [1.0, 0.0, 0.0]);
        idx.extend_from_slice(&[base2, base2 + 2, base2 + 1]);
    }
    (v, idx)
}
