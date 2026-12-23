//! Infinite 25-level biome-aware chunk mesh streaming with cross-border face culling,
//! baked smooth corner AO, architectural trim/beams, open-sky support, frustum culling,
//! and LRU eviction.

use crate::textures::MaterialId;
use backrooms_core::math::Mat4;
use backrooms_core::world::{
    BiomeId, ChunkCoord, ChunkData, LightSpec, PickupSpawn, PropKind, PropSpec, TileType,
    WorldCache, CELL_SIZE, CHUNK_SIZE, CHUNK_WORLD_SIZE,
};
use glow::HasContext;
use std::collections::HashMap;
use std::f32::consts::TAU;

pub const POOL_FLOOR_Y: f32 = -0.08;
pub const POOL_WATER_Y: f32 = 0.19;
pub const POOL_DECK_Y: f32 = 0.24;

const FLOOD_FLOOR_Y: f32 = -0.16;
const FLOOD_WATER_Y: f32 = -0.03;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub tangent: [f32; 3],
    pub color_ao: [f32; 4], // rgb = tint, a = baked AO
}

pub struct GpuBatch {
    pub material: MaterialId,
    pub is_water: bool,
    pub is_pool_tile: bool,
    pub is_wet_floor: bool,
    pub tint_override: [f32; 4], // rgb = target sRGB tint, a = luminance-preserving blend [0..1]
    pub parallax_strength: f32,
    pub is_outdoor: bool,
    pub water_tint: [f32; 3],
    pub vao: glow::VertexArray,
    pub vbo: glow::Buffer,
    pub ebo: glow::Buffer,
    pub index_count: i32,
}

impl GpuBatch {
    pub unsafe fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
            gl.delete_buffer(self.ebo);
        }
    }
}

pub struct ChunkMesh {
    pub coord: ChunkCoord,
    pub biome: BiomeId,
    pub ceiling_height: f32,
    pub has_open_sky: bool,
    pub min_b: [f32; 3],
    pub max_b: [f32; 3],
    pub batches: Vec<GpuBatch>,
    pub lights: Vec<LightSpec>,
    pub pickups: Vec<PickupSpawn>,
    /// All thematic props spawned in this chunk (all 28 `PropKind` variants).
    /// Skip `is_static_baked_prop(p.kind)` when forwarding to `entities::draw_world_prop`.
    pub chunk_props: Vec<PropSpec>,
    pub last_used_frame: u64,
}

impl ChunkMesh {
    pub unsafe fn destroy(&self, gl: &glow::Context) {
        unsafe {
            for b in &self.batches {
                b.destroy(gl);
            }
        }
    }
}

/// Returns true for architectural/flush props already baked into static chunk geometry
/// (`OverheadPipeX`, `OverheadPipeZ`, `FloorPuddle`, `WallVent`).
#[inline]
pub fn is_static_baked_prop(kind: PropKind) -> bool {
    matches!(
        kind,
        PropKind::OverheadPipeX | PropKind::OverheadPipeZ | PropKind::FloorPuddle | PropKind::WallVent
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct BatchKey {
    material: MaterialId,
    is_water: bool,
    is_pool_tile: bool,
    is_wet_floor: bool,
    /// Quantized tint override bytes [r,g,b,a] so recolored carpets/linoleum split cleanly.
    tint_override_u8: [u8; 4],
    parallax_u8: u8,
    is_outdoor: bool,
    water_tint_u8: [u8; 3],
}

impl BatchKey {
    fn new(
        material: MaterialId,
        is_pool_tile: bool,
        is_wet_floor: bool,
        is_outdoor: bool,
        parallax: f32,
    ) -> Self {
        Self {
            material,
            is_water: false,
            is_pool_tile,
            is_wet_floor,
            tint_override_u8: [0, 0, 0, 0],
            parallax_u8: (parallax.clamp(0.0, 0.04) * 255.0 / 0.04).round() as u8,
            is_outdoor,
            water_tint_u8: [0, 0, 0],
        }
    }

    fn with_override(mut self, rgb: [f32; 3], strength: f32) -> Self {
        self.tint_override_u8 = [
            to_u8(rgb[0]),
            to_u8(rgb[1]),
            to_u8(rgb[2]),
            to_u8(strength),
        ];
        self
    }

    fn water(water_tint: [f32; 3], is_outdoor: bool) -> Self {
        Self {
            material: MaterialId::SolidWhite,
            is_water: true,
            is_pool_tile: false,
            is_wet_floor: false,
            tint_override_u8: [0, 0, 0, 0],
            parallax_u8: 0,
            is_outdoor,
            water_tint_u8: [to_u8(water_tint[0]), to_u8(water_tint[1]), to_u8(water_tint[2])],
        }
    }
}

#[inline]
fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

#[derive(Default)]
struct CpuBatch {
    verts: Vec<Vertex>,
    indices: Vec<u32>,
}

impl CpuBatch {
    fn push_quad(
        &mut self,
        p0: [f32; 3],
        p1: [f32; 3],
        p2: [f32; 3],
        p3: [f32; 3],
        normal: [f32; 3],
        tangent: [f32; 3],
        uv0: [f32; 2],
        uv1: [f32; 2],
        uv2: [f32; 2],
        uv3: [f32; 2],
        ao: [f32; 4],
        rgb: [f32; 3],
    ) {
        let base = self.verts.len() as u32;
        self.verts.push(Vertex { pos: p0, normal, uv: uv0, tangent, color_ao: [rgb[0], rgb[1], rgb[2], ao[0]] });
        self.verts.push(Vertex { pos: p1, normal, uv: uv1, tangent, color_ao: [rgb[0], rgb[1], rgb[2], ao[1]] });
        self.verts.push(Vertex { pos: p2, normal, uv: uv2, tangent, color_ao: [rgb[0], rgb[1], rgb[2], ao[2]] });
        self.verts.push(Vertex { pos: p3, normal, uv: uv3, tangent, color_ao: [rgb[0], rgb[1], rgb[2], ao[3]] });
        // Flip quad diagonal to eliminate corner AO interpolation artifacts.
        if ao[0] + ao[2] < ao[1] + ao[3] {
            self.indices.extend_from_slice(&[base + 1, base + 2, base + 3, base + 1, base + 3, base]);
        } else {
            self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    fn push_box(
        &mut self,
        cx: f32,
        cy: f32,
        cz: f32,
        hx: f32,
        hy: f32,
        hz: f32,
        uv_scale: [f32; 2],
        ao_b: f32,
        ao_t: f32,
        rgb: [f32; 3],
    ) {
        let x0 = cx - hx;
        let x1 = cx + hx;
        let y0 = cy - hy;
        let y1 = cy + hy;
        let z0 = cz - hz;
        let z1 = cz + hz;
        let us = uv_scale[0];
        let vs = uv_scale[1];
        // +Z
        self.push_quad([x0,y0,z1],[x1,y0,z1],[x1,y1,z1],[x0,y1,z1],[0.0,0.0,1.0],[1.0,0.0,0.0],[0.0,0.0],[us,0.0],[us,vs],[0.0,vs],[ao_b,ao_b,ao_t,ao_t],rgb);
        // -Z
        self.push_quad([x1,y0,z0],[x0,y0,z0],[x0,y1,z0],[x1,y1,z0],[0.0,0.0,-1.0],[-1.0,0.0,0.0],[0.0,0.0],[us,0.0],[us,vs],[0.0,vs],[ao_b,ao_b,ao_t,ao_t],rgb);
        // +X
        self.push_quad([x1,y0,z1],[x1,y0,z0],[x1,y1,z0],[x1,y1,z1],[1.0,0.0,0.0],[0.0,0.0,-1.0],[0.0,0.0],[us,0.0],[us,vs],[0.0,vs],[ao_b,ao_b,ao_t,ao_t],rgb);
        // -X
        self.push_quad([x0,y0,z0],[x0,y0,z1],[x0,y1,z1],[x0,y1,z0],[-1.0,0.0,0.0],[0.0,0.0,1.0],[0.0,0.0],[us,0.0],[us,vs],[0.0,vs],[ao_b,ao_b,ao_t,ao_t],rgb);
        // +Y
        self.push_quad([x0,y1,z1],[x1,y1,z1],[x1,y1,z0],[x0,y1,z0],[0.0,1.0,0.0],[1.0,0.0,0.0],[0.0,0.0],[us,0.0],[us,vs],[0.0,vs],[ao_t,ao_t,ao_t,ao_t],rgb);
        // -Y
        self.push_quad([x0,y0,z0],[x1,y0,z0],[x1,y0,z1],[x0,y0,z1],[0.0,-1.0,0.0],[1.0,0.0,0.0],[0.0,0.0],[us,0.0],[us,vs],[0.0,vs],[ao_b,ao_b,ao_b,ao_b],rgb);
    }

    /// Add horizontal cylinder along X or Z axis with smooth normals & tangents.
    fn push_pipe(
        &mut self,
        p_start: [f32; 3],
        p_end: [f32; 3],
        radius: f32,
        segs: usize,
        along_x: bool,
        rgb: [f32; 3],
    ) {
        let len = if along_x {
            (p_end[0] - p_start[0]).abs()
        } else {
            (p_end[2] - p_start[2]).abs()
        };
        let u_max = (len / 1.6).max(0.5);
        for i in 0..segs {
            let a0 = (i as f32 / segs as f32) * TAU;
            let a1 = ((i + 1) as f32 / segs as f32) * TAU;
            let c0 = a0.cos();
            let s0 = a0.sin();
            let c1 = a1.cos();
            let s1 = a1.sin();
            let v0 = i as f32 / segs as f32;
            let v1 = (i + 1) as f32 / segs as f32;
            if along_x {
                let t = [1.0, 0.0, 0.0];
                let q0 = [p_start[0], p_start[1] + s0 * radius, p_start[2] + c0 * radius];
                let q1 = [p_end[0], p_end[1] + s0 * radius, p_end[2] + c0 * radius];
                let q2 = [p_end[0], p_end[1] + s1 * radius, p_end[2] + c1 * radius];
                let q3 = [p_start[0], p_start[1] + s1 * radius, p_start[2] + c1 * radius];
                let base = self.verts.len() as u32;
                let n0 = [0.0, s0, c0];
                let n1 = [0.0, s1, c1];
                let ao0 = 0.62 + 0.36 * (s0 * 0.5 + 0.5);
                let ao1 = 0.62 + 0.36 * (s1 * 0.5 + 0.5);
                self.verts.push(Vertex { pos: q0, normal: n0, uv: [0.0, v0], tangent: t, color_ao: [rgb[0], rgb[1], rgb[2], ao0] });
                self.verts.push(Vertex { pos: q1, normal: n0, uv: [u_max, v0], tangent: t, color_ao: [rgb[0], rgb[1], rgb[2], ao0] });
                self.verts.push(Vertex { pos: q2, normal: n1, uv: [u_max, v1], tangent: t, color_ao: [rgb[0], rgb[1], rgb[2], ao1] });
                self.verts.push(Vertex { pos: q3, normal: n1, uv: [0.0, v1], tangent: t, color_ao: [rgb[0], rgb[1], rgb[2], ao1] });
                self.indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
            } else {
                let t = [0.0, 0.0, 1.0];
                let q0 = [p_start[0] + c0 * radius, p_start[1] + s0 * radius, p_start[2]];
                let q1 = [p_end[0] + c0 * radius, p_end[1] + s0 * radius, p_end[2]];
                let q2 = [p_end[0] + c1 * radius, p_end[1] + s1 * radius, p_end[2]];
                let q3 = [p_start[0] + c1 * radius, p_start[1] + s1 * radius, p_start[2]];
                let base = self.verts.len() as u32;
                let n0 = [c0, s0, 0.0];
                let n1 = [c1, s1, 0.0];
                let ao0 = 0.62 + 0.36 * (s0 * 0.5 + 0.5);
                let ao1 = 0.62 + 0.36 * (s1 * 0.5 + 0.5);
                self.verts.push(Vertex { pos: q0, normal: n0, uv: [0.0, v0], tangent: t, color_ao: [rgb[0], rgb[1], rgb[2], ao0] });
                self.verts.push(Vertex { pos: q1, normal: n0, uv: [u_max, v0], tangent: t, color_ao: [rgb[0], rgb[1], rgb[2], ao0] });
                self.verts.push(Vertex { pos: q2, normal: n1, uv: [u_max, v1], tangent: t, color_ao: [rgb[0], rgb[1], rgb[2], ao1] });
                self.verts.push(Vertex { pos: q3, normal: n1, uv: [0.0, v1], tangent: t, color_ao: [rgb[0], rgb[1], rgb[2], ao1] });
                self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }
    }
}

/// 18x18 padded neighborhood snapshot so chunk edges cull faces and bake corner AO seamlessly.
struct Neighborhood {
    tiles: [TileType; 18 * 18],
}

impl Neighborhood {
    fn from_world(world: &mut WorldCache, coord: ChunkCoord) -> (Self, ChunkData) {
        let mut tiles = [TileType::Wall; 18 * 18];
        let center = world.get_or_generate(coord).clone();
        for lz in -1..=CHUNK_SIZE {
            for lx in -1..=CHUNK_SIZE {
                let t = if lx >= 0 && lz >= 0 && lx < CHUNK_SIZE && lz < CHUNK_SIZE {
                    center.tile(lx, lz)
                } else {
                    let gcx = coord.cx + lx.div_euclid(CHUNK_SIZE);
                    let gcz = coord.cz + lz.div_euclid(CHUNK_SIZE);
                    let nlx = lx.rem_euclid(CHUNK_SIZE);
                    let nlz = lz.rem_euclid(CHUNK_SIZE);
                    world.get_or_generate(ChunkCoord { cx: gcx, cz: gcz }).tile(nlx, nlz)
                };
                tiles[((lz + 1) * 18 + (lx + 1)) as usize] = t;
            }
        }
        (Self { tiles }, center)
    }

    #[inline]
    fn tile(&self, lx: i32, lz: i32) -> TileType {
        let ix = (lx + 1).clamp(0, 17);
        let iz = (lz + 1).clamp(0, 17);
        self.tiles[(iz * 18 + ix) as usize]
    }

    #[inline]
    fn solid(&self, lx: i32, lz: i32) -> bool {
        self.tile(lx, lz).is_solid()
    }

    #[inline]
    fn corner_ao(&self, lx: i32, lz: i32, dx: i32, dz: i32) -> f32 {
        let s1 = self.solid(lx + dx, lz) as u8;
        let s2 = self.solid(lx, lz + dz) as u8;
        let c = self.solid(lx + dx, lz + dz) as u8;
        if s1 == 1 && s2 == 1 {
            0.38
        } else {
            1.0 - 0.19 * (s1 + s2 + c) as f32
        }
    }
}

struct BiomeStyle {
    wall_mat: MaterialId,
    wall_rgb: [f32; 3],
    wall_parallax: f32,
    floor_mat: MaterialId,
    floor_rgb: [f32; 3],
    floor_parallax: f32,
    ceil_mat: MaterialId,
    ceil_rgb: [f32; 3],
    trim_mat: MaterialId,
    trim_rgb: [f32; 3],
    is_pool: bool,
    is_wet_floor: bool,
    is_outdoor: bool,
    water_tint: [f32; 3],
}

/// Calibrate texture tint against neutral texture brightness so levels keep rich contrast
/// and never crush to dark mud under multiplication.
#[inline]
fn tint_for(rgb: [f32; 3], gain: f32) -> [f32; 3] {
    [
        (rgb[0] * gain).clamp(0.06, 1.12),
        (rgb[1] * gain).clamp(0.06, 1.12),
        (rgb[2] * gain).clamp(0.06, 1.12),
    ]
}

fn biome_style(biome: BiomeId) -> BiomeStyle {
    let spec = biome.spec();
    let white = [1.0, 1.0, 1.0];
    match biome {
        BiomeId::Level0Lobby => BiomeStyle {
            wall_mat: MaterialId::L0Wallpaper,
            wall_rgb: white,
            wall_parallax: 0.015,
            floor_mat: MaterialId::L0Carpet,
            floor_rgb: white,
            floor_parallax: 0.016,
            ceil_mat: MaterialId::L0Ceiling,
            ceil_rgb: white,
            trim_mat: MaterialId::WoodBaseboard,
            trim_rgb: white,
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: false,
            water_tint: [0.06, 0.34, 0.38],
        },
        BiomeId::Level1Habitable => BiomeStyle {
            wall_mat: MaterialId::L1Concrete,
            wall_rgb: white,
            wall_parallax: 0.018,
            floor_mat: MaterialId::L1Floor,
            floor_rgb: white,
            floor_parallax: 0.014,
            ceil_mat: MaterialId::L1Concrete,
            ceil_rgb: [0.76, 0.78, 0.80],
            trim_mat: MaterialId::HazardStripe,
            trim_rgb: white,
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: false,
            water_tint: [0.08, 0.14, 0.16],
        },
        BiomeId::Level2PipeDreams => BiomeStyle {
            wall_mat: MaterialId::L2Steel,
            wall_rgb: white,
            wall_parallax: 0.024,
            floor_mat: MaterialId::L2Grate,
            floor_rgb: white,
            floor_parallax: 0.028,
            ceil_mat: MaterialId::L2Steel,
            ceil_rgb: [0.85, 0.80, 0.76],
            trim_mat: MaterialId::RustPipe,
            trim_rgb: white,
            is_pool: false,
            is_wet_floor: false,
            is_outdoor: false,
            water_tint: [0.10, 0.09, 0.08],
        },
        BiomeId::Poolrooms => BiomeStyle {
            wall_mat: MaterialId::PoolTile,
            wall_rgb: white,
            wall_parallax: 0.012,
            floor_mat: MaterialId::PoolTile,
            floor_rgb: white,
            floor_parallax: 0.012,
            ceil_mat: MaterialId::PoolTile,
            ceil_rgb: [0.94, 0.99, 1.0],
            trim_mat: MaterialId::PoolTile,
            trim_rgb: [0.84, 0.96, 0.98],
            is_pool: true,
            is_wet_floor: false,
            is_outdoor: false,
            water_tint: [0.06, 0.34, 0.38],
        },
        BiomeId::Level3Electrical => BiomeStyle {
            wall_mat: MaterialId::BrickWall,
            wall_rgb: white,
            wall_parallax: 0.028,
            floor_mat: MaterialId::L1Floor,
            floor_rgb: [0.88, 0.86, 0.82],
            floor_parallax: 0.014,
            ceil_mat: MaterialId::L1Concrete,
            ceil_rgb: [0.58, 0.56, 0.54],
            trim_mat: MaterialId::HazardStripe,
            trim_rgb: white,
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: false,
            water_tint: [0.05, 0.08, 0.09],
        },
        BiomeId::Level4Office => BiomeStyle {
            wall_mat: MaterialId::DrywallOffice,
            wall_rgb: tint_for(spec.wall_rgb, 1.12),
            wall_parallax: 0.010,
            floor_mat: MaterialId::L0Carpet,
            floor_rgb: white, // overridden via tint_override to sleek cool office blue-grey
            floor_parallax: 0.014,
            ceil_mat: MaterialId::DrywallOffice,
            ceil_rgb: [0.96, 0.99, 1.03],
            trim_mat: MaterialId::PropMetal,
            trim_rgb: tint_for(spec.trim_rgb, 1.15),
            is_pool: false,
            is_wet_floor: false,
            is_outdoor: false,
            water_tint: [0.08, 0.16, 0.22],
        },
        BiomeId::Level5Hotel => BiomeStyle {
            wall_mat: MaterialId::HotelWallpaper,
            wall_rgb: white,
            wall_parallax: 0.016,
            floor_mat: MaterialId::RedCarpet,
            floor_rgb: white,
            floor_parallax: 0.016,
            ceil_mat: MaterialId::WoodPlanks,
            ceil_rgb: [0.46, 0.30, 0.22],
            trim_mat: MaterialId::WoodBaseboard,
            trim_rgb: [1.05, 0.88, 0.62],
            is_pool: false,
            is_wet_floor: false,
            is_outdoor: false,
            water_tint: [0.12, 0.06, 0.06],
        },
        BiomeId::Level6LightsOut => BiomeStyle {
            wall_mat: MaterialId::L1Concrete,
            wall_rgb: [0.28, 0.30, 0.35],
            wall_parallax: 0.018,
            floor_mat: MaterialId::L1Floor,
            floor_rgb: [0.28, 0.31, 0.36],
            floor_parallax: 0.016,
            ceil_mat: MaterialId::DarkCaveRock,
            ceil_rgb: [0.18, 0.20, 0.24],
            trim_mat: MaterialId::PropMetal,
            trim_rgb: [0.35, 0.40, 0.48],
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: false,
            water_tint: [0.02, 0.03, 0.04],
        },
        BiomeId::Level7Thalassophobia => BiomeStyle {
            wall_mat: MaterialId::OceanSlate,
            wall_rgb: [0.96, 1.0, 1.04],
            wall_parallax: 0.028,
            floor_mat: MaterialId::WoodPlanks,
            floor_rgb: [0.62, 0.54, 0.46],
            floor_parallax: 0.022,
            ceil_mat: MaterialId::L1Concrete,
            ceil_rgb: [0.56, 0.64, 0.72],
            trim_mat: MaterialId::WoodBaseboard,
            trim_rgb: [0.72, 0.68, 0.62],
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: false,
            water_tint: [0.018, 0.078, 0.135],
        },
        BiomeId::Level8Caves => BiomeStyle {
            wall_mat: MaterialId::DarkCaveRock,
            wall_rgb: [0.64, 0.61, 0.59],
            wall_parallax: 0.032,
            floor_mat: MaterialId::DarkCaveRock,
            floor_rgb: [0.50, 0.52, 0.56],
            floor_parallax: 0.028,
            ceil_mat: MaterialId::DarkCaveRock,
            ceil_rgb: [0.48, 0.46, 0.45],
            trim_mat: MaterialId::DarkCaveRock,
            trim_rgb: [0.85, 0.30, 0.34], // crimson cavern moss mineral vein trim!
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: false,
            water_tint: [0.028, 0.165, 0.185],
        },
        BiomeId::Level9Suburbs => BiomeStyle {
            wall_mat: MaterialId::SuburbSiding,
            wall_rgb: [0.90, 0.94, 1.02],
            wall_parallax: 0.026,
            floor_mat: MaterialId::AsphaltRoad,
            floor_rgb: [0.70, 0.76, 0.86],
            floor_parallax: 0.018,
            ceil_mat: MaterialId::L1Concrete,
            ceil_rgb: white,
            trim_mat: MaterialId::WoodBaseboard,
            trim_rgb: [0.78, 0.80, 0.84],
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: true,
            water_tint: [0.02, 0.04, 0.08],
        },
        BiomeId::Level10Wheatfield => BiomeStyle {
            wall_mat: MaterialId::WoodPlanks,
            wall_rgb: [0.92, 0.78, 0.48],
            wall_parallax: 0.024,
            floor_mat: MaterialId::WheatGround,
            floor_rgb: [1.04, 0.98, 0.84],
            floor_parallax: 0.026,
            ceil_mat: MaterialId::L0Ceiling,
            ceil_rgb: white,
            trim_mat: MaterialId::WoodBaseboard,
            trim_rgb: [0.92, 0.72, 0.46],
            is_pool: false,
            is_wet_floor: false,
            is_outdoor: true,
            water_tint: [0.08, 0.14, 0.14],
        },
        BiomeId::Level11City => BiomeStyle {
            wall_mat: MaterialId::DrywallOffice,
            wall_rgb: tint_for(spec.wall_rgb, 1.15),
            wall_parallax: 0.014,
            floor_mat: MaterialId::AsphaltRoad,
            floor_rgb: [0.85, 0.88, 0.94],
            floor_parallax: 0.018,
            ceil_mat: MaterialId::L1Concrete,
            ceil_rgb: white,
            trim_mat: MaterialId::PropMetal,
            trim_rgb: [0.88, 0.76, 0.62],
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: true,
            water_tint: [0.05, 0.11, 0.16],
        },
        BiomeId::Level14Paradise => BiomeStyle {
            wall_mat: MaterialId::DarkCaveRock,
            wall_rgb: [0.68, 0.24, 0.34],
            wall_parallax: 0.028,
            floor_mat: MaterialId::GrassField,
            floor_rgb: [0.96, 0.22, 0.32],
            floor_parallax: 0.020,
            ceil_mat: MaterialId::DarkCaveRock,
            ceil_rgb: white,
            trim_mat: MaterialId::WoodBaseboard,
            trim_rgb: [0.95, 0.58, 0.68],
            is_pool: false,
            is_wet_floor: false,
            is_outdoor: true,
            water_tint: [0.14, 0.025, 0.085],
        },
        BiomeId::Level18Memories => BiomeStyle {
            wall_mat: MaterialId::DaycarePastel,
            wall_rgb: [1.02, 1.0, 0.98],
            wall_parallax: 0.014,
            floor_mat: MaterialId::WoodPlanks,
            floor_rgb: [1.06, 0.96, 0.82],
            floor_parallax: 0.016,
            ceil_mat: MaterialId::DrywallOffice,
            ceil_rgb: [1.04, 0.99, 0.93],
            trim_mat: MaterialId::WoodBaseboard,
            trim_rgb: [0.70, 0.88, 0.98],
            is_pool: false,
            is_wet_floor: false,
            is_outdoor: false,
            water_tint: [0.12, 0.26, 0.32],
        },
        BiomeId::Level52School => BiomeStyle {
            wall_mat: MaterialId::SchoolLockerTile,
            wall_rgb: [1.0, 1.0, 0.98],
            wall_parallax: 0.018,
            floor_mat: MaterialId::LinoleumCheck,
            floor_rgb: tint_for(spec.floor_rgb, 1.08),
            floor_parallax: 0.012,
            ceil_mat: MaterialId::DrywallOffice,
            ceil_rgb: [0.96, 0.98, 0.99],
            trim_mat: MaterialId::PropMetal,
            trim_rgb: [0.34, 0.56, 0.66],
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: false,
            water_tint: [0.08, 0.14, 0.16],
        },
        BiomeId::Level69RoadTrip => BiomeStyle {
            wall_mat: MaterialId::L1Concrete,
            wall_rgb: [0.76, 0.78, 0.82],
            wall_parallax: 0.020,
            floor_mat: MaterialId::AsphaltRoad,
            floor_rgb: [0.68, 0.72, 0.78],
            floor_parallax: 0.018,
            ceil_mat: MaterialId::L1Concrete,
            ceil_rgb: white,
            trim_mat: MaterialId::HazardStripe,
            trim_rgb: white,
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: true,
            water_tint: [0.02, 0.03, 0.05],
        },
        BiomeId::Level94Motion => BiomeStyle {
            wall_mat: MaterialId::DrywallOffice,
            wall_rgb: tint_for(spec.wall_rgb, 1.08),
            wall_parallax: 0.010,
            floor_mat: MaterialId::GrassField,
            floor_rgb: [0.44, 0.96, 0.42],
            floor_parallax: 0.018,
            ceil_mat: MaterialId::L0Ceiling,
            ceil_rgb: white,
            trim_mat: MaterialId::PropMetal,
            trim_rgb: [0.95, 0.56, 0.70],
            is_pool: false,
            is_wet_floor: false,
            is_outdoor: true,
            water_tint: [0.08, 0.24, 0.36],
        },
        BiomeId::Level97Lighthouse => BiomeStyle {
            wall_mat: MaterialId::BrickWall,
            wall_rgb: [1.05, 1.08, 1.12],
            wall_parallax: 0.026,
            floor_mat: MaterialId::GrassField,
            floor_rgb: [0.40, 0.58, 0.44],
            floor_parallax: 0.020,
            ceil_mat: MaterialId::OceanSlate,
            ceil_rgb: white,
            trim_mat: MaterialId::OceanSlate,
            trim_rgb: [0.76, 0.82, 0.88],
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: true,
            water_tint: [0.018, 0.058, 0.115],
        },
        BiomeId::Level188Courtyard => BiomeStyle {
            wall_mat: MaterialId::CourtyardFacade,
            wall_rgb: [1.06, 1.05, 1.03], // subtle warm window-bounce luminance
            wall_parallax: 0.024,
            floor_mat: MaterialId::LinoleumCheck,
            floor_rgb: [0.94, 0.96, 0.99],
            floor_parallax: 0.010,
            ceil_mat: MaterialId::CourtyardFacade,
            ceil_rgb: [0.88, 0.95, 1.04],
            trim_mat: MaterialId::PropMetal,
            trim_rgb: [0.16, 0.19, 0.24],
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: true,
            water_tint: [0.10, 0.16, 0.20],
        },
        BiomeId::Level906Archive => BiomeStyle {
            wall_mat: MaterialId::ArchiveMahogany,
            wall_rgb: [1.0, 0.98, 0.94],
            wall_parallax: 0.022,
            floor_mat: MaterialId::WoodPlanks,
            floor_rgb: [0.66, 0.46, 0.30],
            floor_parallax: 0.016,
            ceil_mat: MaterialId::WoodPlanks,
            ceil_rgb: [0.28, 0.30, 0.48],
            trim_mat: MaterialId::WoodBaseboard,
            trim_rgb: [1.10, 0.92, 0.52], // antique brass-oak trim!
            is_pool: false,
            is_wet_floor: false,
            is_outdoor: false,
            water_tint: [0.05, 0.10, 0.22],
        },
        BiomeId::LevelFun => BiomeStyle {
            wall_mat: MaterialId::FunWallpaper,
            wall_rgb: white,
            wall_parallax: 0.012,
            floor_mat: MaterialId::LinoleumCheck,
            floor_rgb: [1.05, 0.96, 0.84],
            floor_parallax: 0.010,
            ceil_mat: MaterialId::DrywallOffice,
            ceil_rgb: [1.02, 0.90, 0.95],
            trim_mat: MaterialId::PropMetal,
            trim_rgb: [1.05, 0.34, 0.38],
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: false,
            water_tint: [0.22, 0.08, 0.12],
        },
        BiomeId::LevelRun => BiomeStyle {
            wall_mat: MaterialId::HospitalTile,
            wall_rgb: [0.96, 0.62, 0.60],
            wall_parallax: 0.022,
            floor_mat: MaterialId::LinoleumCheck,
            floor_rgb: [0.54, 0.24, 0.24],
            floor_parallax: 0.014,
            ceil_mat: MaterialId::L1Concrete,
            ceil_rgb: [0.52, 0.14, 0.14],
            trim_mat: MaterialId::HazardStripe,
            trim_rgb: [1.10, 0.28, 0.24],
            is_pool: false,
            is_wet_floor: true,
            is_outdoor: false,
            water_tint: [0.16, 0.02, 0.02],
        },
        BiomeId::LevelTheEnd => BiomeStyle {
            wall_mat: MaterialId::LibraryStucco,
            wall_rgb: [1.02, 1.0, 0.96],
            wall_parallax: 0.016,
            floor_mat: MaterialId::LinoleumCheck,
            floor_rgb: tint_for(spec.floor_rgb, 1.18),
            floor_parallax: 0.012,
            ceil_mat: MaterialId::LibraryStucco,
            ceil_rgb: [0.98, 0.96, 0.92],
            trim_mat: MaterialId::PropMetal,
            trim_rgb: [0.34, 0.96, 0.58], // iconic phosphor CRT terminal accent strip!
            is_pool: false,
            is_wet_floor: false,
            is_outdoor: false,
            water_tint: [0.06, 0.12, 0.08],
        },
        BiomeId::Level3999Arcade => BiomeStyle {
            wall_mat: MaterialId::ArcadeWall,
            wall_rgb: white,
            wall_parallax: 0.020,
            floor_mat: MaterialId::ArcadeCarpet,
            floor_rgb: white,
            floor_parallax: 0.014,
            ceil_mat: MaterialId::ArcadeWall,
            ceil_rgb: [0.46, 0.34, 0.66],
            trim_mat: MaterialId::PropMetal,
            trim_rgb: [1.12, 0.34, 0.80], // neon magenta edge trim!
            is_pool: false,
            is_wet_floor: false,
            is_outdoor: false,
            water_tint: [0.10, 0.24, 0.38],
        },
    }
}

#[inline]
fn mat_repeats_y(m: MaterialId) -> bool {
    !matches!(
        m,
        MaterialId::L0Wallpaper
            | MaterialId::L1Concrete
            | MaterialId::L2Steel
            | MaterialId::WoodBaseboard
            | MaterialId::DaycarePastel
            | MaterialId::HospitalTile
            | MaterialId::SuburbSiding
            | MaterialId::ArchiveMahogany
            | MaterialId::ArcadeWall
            | MaterialId::SchoolLockerTile
            | MaterialId::LibraryStucco
            | MaterialId::CourtyardFacade
            | MaterialId::OceanSlate
            | MaterialId::AlmondLabel
            | MaterialId::NotePaper
    )
}

fn push_banded_wall(
    batch: &mut CpuBatch,
    p0: [f32; 3],
    p1: [f32; 3],
    y_bot: f32,
    y_top: f32,
    normal: [f32; 3],
    tangent: [f32; 3],
    ao_left: f32,
    ao_right: f32,
    u0: f32,
    u1: f32,
    repeat_y: bool,
    rgb: [f32; 3],
) {
    let h = y_top - y_bot;
    let band_b = (y_bot + 0.34).min(y_bot + h * 0.25);
    let band_t = (y_top - 0.38).max(y_top - h * 0.25);
    let ys = [y_bot, band_b, band_t, y_top];
    let v_total = if repeat_y { (h / 3.2).max(1.0) } else { 1.0 };
    let v_scale = [
        0.0f32,
        ((band_b - y_bot) / h) * v_total,
        ((band_t - y_bot) / h) * v_total,
        v_total,
    ];
    let v_ao = [0.64f32, 0.96, 0.97, 0.72];

    for i in 0..3 {
        let ya = ys[i];
        let yb = ys[i + 1];
        let va = v_scale[i];
        let vb = v_scale[i + 1];
        let aob = v_ao[i];
        let aot = v_ao[i + 1];
        batch.push_quad(
            [p0[0], ya, p0[2]],
            [p1[0], ya, p1[2]],
            [p1[0], yb, p1[2]],
            [p0[0], yb, p0[2]],
            normal,
            tangent,
            [u0, va],
            [u1, va],
            [u1, vb],
            [u0, vb],
            [ao_left * aob, ao_right * aob, ao_right * aot, ao_left * aot],
            rgb,
        );
    }
}

fn push_pool_wall(
    batch: &mut CpuBatch,
    p0: [f32; 3],
    p1: [f32; 3],
    y_bot: f32,
    y_top: f32,
    normal: [f32; 3],
    tangent: [f32; 3],
    ao_left: f32,
    ao_right: f32,
    rgb: [f32; 3],
) {
    let h = y_top - y_bot;
    let v_max = (h / 3.2).max(1.0);
    batch.push_quad(
        [p0[0], y_bot, p0[2]],
        [p1[0], y_bot, p1[2]],
        [p1[0], y_top, p1[2]],
        [p0[0], y_top, p0[2]],
        normal,
        tangent,
        [0.0, 0.0],
        [1.5, 0.0],
        [1.5, v_max],
        [0.0, v_max],
        [ao_left * 0.80, ao_right * 0.80, ao_right * 0.88, ao_left * 0.88],
        rgb,
    );
}

/// Resolve per-tile floor material, UV bounds, tint, and optional hue-override.
fn resolve_floor_tile(
    biome: BiomeId,
    tile: TileType,
    style: &BiomeStyle,
    lx: i32,
    lz: i32,
    variant: f32,
) -> (BatchKey, [f32; 4], [f32; 3]) {
    let spec = biome.spec();
    let wx = lx as f32;
    let wz = lz as f32;
    let macro_uv = [wx * 0.5, wz * 0.5, wx * 0.5 + 0.5, wz * 0.5 + 0.5];
    let unit_uv = [wx, wz, wx + 1.0, wz + 1.0];

    match tile {
        TileType::GrateFloor => (
            BatchKey::new(MaterialId::L2Grate, false, false, style.is_outdoor, 0.030),
            unit_uv,
            [1.0, 1.0, 1.0],
        ),
        TileType::WoodFloor => {
            let rgb = match biome {
                BiomeId::Level7Thalassophobia => [0.64, 0.56, 0.48],
                BiomeId::Level10Wheatfield => [0.84, 0.68, 0.46],
                BiomeId::Level18Memories => [1.08, 0.96, 0.82],
                BiomeId::Level97Lighthouse => [0.56, 0.54, 0.52],
                BiomeId::Level188Courtyard => [0.76, 0.62, 0.46],
                BiomeId::Level906Archive => [0.64, 0.46, 0.34],
                _ => [0.92, 0.84, 0.72],
            };
            (
                BatchKey::new(MaterialId::WoodPlanks, false, biome == BiomeId::Level7Thalassophobia, style.is_outdoor, 0.020),
                unit_uv,
                rgb,
            )
        }
        TileType::CeramicTile => {
            if biome == BiomeId::Level3999Arcade {
                // Iconic neon retro cosmic starry arcade carpet across main floor!
                (
                    BatchKey::new(MaterialId::ArcadeCarpet, false, false, false, 0.015),
                    macro_uv,
                    [1.0, 1.0, 1.0],
                )
            } else if biome == BiomeId::LevelFun {
                (
                    BatchKey::new(MaterialId::LinoleumCheck, false, true, false, 0.010),
                    unit_uv,
                    [1.05, 0.96, 0.84],
                )
            } else if biome == BiomeId::Level5Hotel {
                // Checkerboard marble dancefloor in central ballroom
                (
                    BatchKey::new(MaterialId::LinoleumCheck, false, true, false, 0.010),
                    unit_uv,
                    [1.0, 0.95, 0.88],
                )
            } else {
                (
                    BatchKey::new(MaterialId::PoolTile, style.is_pool, false, style.is_outdoor, 0.012),
                    [0.0, 0.0, 1.5, 1.5],
                    [1.0, 1.0, 1.0],
                )
            }
        }
        TileType::Asphalt => {
            if biome == BiomeId::Level8Caves {
                (
                    BatchKey::new(MaterialId::DarkCaveRock, false, true, false, 0.028),
                    macro_uv,
                    [0.52, 0.54, 0.58],
                )
            } else if biome == BiomeId::Level10Wheatfield {
                // Dusty dirt farm track cutting through wheatfield
                (
                    BatchKey::new(MaterialId::AsphaltRoad, false, false, true, 0.018),
                    macro_uv,
                    [0.92, 0.76, 0.52],
                )
            } else {
                (
                    BatchKey::new(MaterialId::AsphaltRoad, false, true, style.is_outdoor, 0.018),
                    macro_uv,
                    match biome {
                        BiomeId::Level9Suburbs => [0.70, 0.76, 0.86],
                        BiomeId::Level69RoadTrip => [0.64, 0.68, 0.74],
                        _ => [0.85, 0.88, 0.94],
                    },
                )
            }
        }
        TileType::Grass => {
            if biome == BiomeId::Level10Wheatfield {
                (
                    BatchKey::new(MaterialId::WheatGround, false, false, style.is_outdoor, 0.026),
                    [wx * 0.42, wz * 0.42, wx * 0.42 + 0.42, wz * 0.42 + 0.42],
                    [1.04, 0.98, 0.84],
                )
            } else {
                let rgb = match biome {
                    BiomeId::Level9Suburbs => [0.34, 0.44, 0.36],
                    BiomeId::Level14Paradise => [0.96, 0.22, 0.34],
                    BiomeId::Level94Motion => [0.46, 0.98, 0.44],
                    BiomeId::Level97Lighthouse => [0.36, 0.54, 0.40],
                    _ => tint_for(spec.floor_rgb, 1.2),
                };
                (
                    BatchKey::new(MaterialId::GrassField, false, false, style.is_outdoor, 0.022),
                    macro_uv,
                    rgb,
                )
            }
        }
        TileType::RedCarpet => {
            if biome == BiomeId::Level906Archive {
                // Luminance-preserving royal astral blue velvet runner!
                (
                    BatchKey::new(MaterialId::RedCarpet, false, false, false, 0.016)
                        .with_override([0.20, 0.38, 0.78], 0.95),
                    unit_uv,
                    [1.0, 1.0, 1.0],
                )
            } else if biome == BiomeId::Level18Memories {
                (
                    BatchKey::new(MaterialId::RedCarpet, false, false, false, 0.014)
                        .with_override([0.86, 0.58, 0.66], 0.90),
                    unit_uv,
                    [1.0, 1.0, 1.0],
                )
            } else if biome == BiomeId::Level3999Arcade {
                (
                    BatchKey::new(MaterialId::RedCarpet, false, false, false, 0.016)
                        .with_override([0.78, 0.22, 0.86], 0.92),
                    unit_uv,
                    [1.0, 1.0, 1.0],
                )
            } else {
                (
                    BatchKey::new(MaterialId::RedCarpet, false, false, false, 0.016),
                    unit_uv,
                    [1.0, 1.0, 1.0],
                )
            }
        }
        TileType::Linoleum => {
            let rgb = match biome {
                BiomeId::Level4Office => [0.84, 0.88, 0.92],
                BiomeId::Level11City => [0.88, 0.90, 0.92], // concrete sidewalk
                BiomeId::Level52School => [0.96, 0.92, 0.84],
                BiomeId::Level69RoadTrip => [0.64, 0.66, 0.70],
                BiomeId::Level94Motion => [1.02, 0.98, 0.92],
                BiomeId::Level188Courtyard => [0.94, 0.96, 0.99],
                BiomeId::LevelRun => [0.68, 0.30, 0.30], // crimson hospital sprint tile!
                BiomeId::LevelTheEnd => [0.86, 0.84, 0.78],
                _ => tint_for(spec.floor_rgb, 1.15),
            };
            let lin_uv = match biome {
                BiomeId::LevelRun => [wx * 0.85, wz * 0.85, wx * 0.85 + 0.85, wz * 0.85 + 0.85],
                BiomeId::LevelTheEnd => [wx * 1.25, wz * 1.25, wx * 1.25 + 1.25, wz * 1.25 + 1.25],
                BiomeId::Level52School => [wx * 1.15, wz * 1.15, wx * 1.15 + 1.15, wz * 1.15 + 1.15],
                _ => unit_uv,
            };
            (
                BatchKey::new(MaterialId::LinoleumCheck, false, true, style.is_outdoor, style.floor_parallax),
                lin_uv,
                rgb,
            )
        }
        TileType::ShallowWater => (
            BatchKey::new(style.floor_mat, style.is_pool, true, style.is_outdoor, style.floor_parallax),
            if style.is_pool { [0.0, 0.0, 1.5, 1.5] } else { macro_uv },
            if style.is_pool { [0.92, 0.98, 1.0] } else { style.floor_rgb },
        ),
        _ => {
            // TileType::Floor (default biome floor)
            let mut key = BatchKey::new(
                style.floor_mat,
                style.is_pool,
                style.is_wet_floor,
                style.is_outdoor,
                style.floor_parallax,
            );
            let mut rgb = style.floor_rgb;
            let uv = if biome == BiomeId::Level0Lobby {
                let ox_u = (variant * 4.0).floor() * 0.25;
                let oy_v = (variant * 13.0).fract() * 0.5;
                [ox_u, oy_v, ox_u + 1.0, oy_v + 1.0]
            } else if biome == BiomeId::Level4Office {
                // Cool slate-grey corporate office carpet via tint_override
                key = key.with_override([0.46, 0.51, 0.58], 0.92);
                rgb = [1.0, 1.0, 1.0];
                macro_uv
            } else if matches!(
                biome,
                BiomeId::Level1Habitable
                    | BiomeId::Level3Electrical
                    | BiomeId::Level6LightsOut
                    | BiomeId::Level8Caves
            ) {
                macro_uv
            } else if biome == BiomeId::LevelTheEnd {
                [wx * 1.25, wz * 1.25, wx * 1.25 + 1.25, wz * 1.25 + 1.25]
            } else if biome == BiomeId::Poolrooms {
                [0.0, 0.0, 1.5, 1.5]
            } else if biome == BiomeId::Level2PipeDreams {
                rgb = [0.75, 0.72, 0.68];
                unit_uv
            } else {
                unit_uv
            };
            (key, uv, rgb)
        }
    }
}

pub unsafe fn build_chunk_mesh(
    gl: &glow::Context,
    world: &mut WorldCache,
    coord: ChunkCoord,
    frame_idx: u64,
) -> Result<ChunkMesh, String> {
    let (hood, chunk) = Neighborhood::from_world(world, coord);
    let biome = chunk.biome;
    let spec = biome.spec();
    let ceil = chunk.ceiling_height;
    let open_sky = spec.has_open_sky;
    let (ox, oz) = coord.origin_world();
    let style = biome_style(biome);

    let mut builders: HashMap<BatchKey, CpuBatch> = HashMap::new();
    let wall_key = BatchKey::new(style.wall_mat, style.is_pool, false, style.is_outdoor, style.wall_parallax);
    let ceil_key = BatchKey::new(style.ceil_mat, style.is_pool, false, false, if style.is_pool { 0.012 } else { 0.010 });
    let trim_key = BatchKey::new(style.trim_mat, style.is_pool, false, style.is_outdoor, 0.012);
    let metal_key = BatchKey::new(MaterialId::PropMetal, false, false, style.is_outdoor, 0.008);
    let pipe_key = BatchKey::new(MaterialId::RustPipe, false, false, style.is_outdoor, 0.018);
    let water_key = BatchKey::water(style.water_tint, style.is_outdoor);
    let puddle_key = BatchKey::new(MaterialId::L1Floor, false, true, style.is_outdoor, 0.006);
    let wall_rep_y = mat_repeats_y(style.wall_mat);

    for lz in 0..CHUNK_SIZE {
        for lx in 0..CHUNK_SIZE {
            let t = chunk.tile(lx, lz);
            let x0 = ox + lx as f32 * CELL_SIZE;
            let x1 = x0 + CELL_SIZE;
            let z0 = oz + lz as f32 * CELL_SIZE;
            let z1 = z0 + CELL_SIZE;
            let variant = chunk.variants[ChunkData::idx(lx, lz)];

            if t.is_solid() {
                let y_bot = if style.is_pool {
                    POOL_FLOOR_Y
                } else if matches!(biome, BiomeId::Level7Thalassophobia | BiomeId::Level8Caves | BiomeId::Level14Paradise | BiomeId::Level97Lighthouse) {
                    FLOOD_FLOOR_Y
                } else {
                    0.0
                };
                let (u0, u1) = if matches!(
                    style.wall_mat,
                    MaterialId::CourtyardFacade
                        | MaterialId::ArchiveMahogany
                        | MaterialId::ArcadeWall
                        | MaterialId::DaycarePastel
                        | MaterialId::SchoolLockerTile
                        | MaterialId::SuburbSiding
                ) {
                    (0.0, 1.0)
                } else {
                    (variant * 0.25, variant * 0.25 + 1.0)
                };

                // +X (East)
                if !hood.solid(lx + 1, lz) {
                    let ao_l = if hood.solid(lx + 1, lz + 1) { 0.56 } else { 1.0 };
                    let ao_r = if hood.solid(lx + 1, lz - 1) { 0.56 } else { 1.0 };
                    let wb = builders.entry(wall_key).or_default();
                    if style.is_pool {
                        push_pool_wall(wb, [x1, 0.0, z1], [x1, 0.0, z0], y_bot, ceil, [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], ao_l, ao_r, style.wall_rgb);
                    } else {
                        push_banded_wall(wb, [x1, 0.0, z1], [x1, 0.0, z0], y_bot, ceil, [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], ao_l, ao_r, u0, u1, wall_rep_y, style.wall_rgb);
                    }
                    emit_wall_trim(&mut builders, trim_key, biome, &style, [x1, 0.0, z1], [x1, 0.0, z0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], ceil);
                }
                // -X (West)
                if !hood.solid(lx - 1, lz) {
                    let ao_l = if hood.solid(lx - 1, lz - 1) { 0.56 } else { 1.0 };
                    let ao_r = if hood.solid(lx - 1, lz + 1) { 0.56 } else { 1.0 };
                    let wb = builders.entry(wall_key).or_default();
                    if style.is_pool {
                        push_pool_wall(wb, [x0, 0.0, z0], [x0, 0.0, z1], y_bot, ceil, [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], ao_l, ao_r, style.wall_rgb);
                    } else {
                        push_banded_wall(wb, [x0, 0.0, z0], [x0, 0.0, z1], y_bot, ceil, [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], ao_l, ao_r, u0, u1, wall_rep_y, style.wall_rgb);
                    }
                    emit_wall_trim(&mut builders, trim_key, biome, &style, [x0, 0.0, z0], [x0, 0.0, z1], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], ceil);
                }
                // +Z (South)
                if !hood.solid(lx, lz + 1) {
                    let ao_l = if hood.solid(lx - 1, lz + 1) { 0.56 } else { 1.0 };
                    let ao_r = if hood.solid(lx + 1, lz + 1) { 0.56 } else { 1.0 };
                    let wb = builders.entry(wall_key).or_default();
                    if style.is_pool {
                        push_pool_wall(wb, [x0, 0.0, z1], [x1, 0.0, z1], y_bot, ceil, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], ao_l, ao_r, style.wall_rgb);
                    } else {
                        push_banded_wall(wb, [x0, 0.0, z1], [x1, 0.0, z1], y_bot, ceil, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], ao_l, ao_r, u0, u1, wall_rep_y, style.wall_rgb);
                    }
                    emit_wall_trim(&mut builders, trim_key, biome, &style, [x0, 0.0, z1], [x1, 0.0, z1], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], ceil);
                }
                // -Z (North)
                if !hood.solid(lx, lz - 1) {
                    let ao_l = if hood.solid(lx + 1, lz - 1) { 0.56 } else { 1.0 };
                    let ao_r = if hood.solid(lx - 1, lz - 1) { 0.56 } else { 1.0 };
                    let wb = builders.entry(wall_key).or_default();
                    if style.is_pool {
                        push_pool_wall(wb, [x1, 0.0, z0], [x0, 0.0, z0], y_bot, ceil, [0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], ao_l, ao_r, style.wall_rgb);
                    } else {
                        push_banded_wall(wb, [x1, 0.0, z0], [x0, 0.0, z0], y_bot, ceil, [0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], ao_l, ao_r, u0, u1, wall_rep_y, style.wall_rgb);
                    }
                    emit_wall_trim(&mut builders, trim_key, biome, &style, [x1, 0.0, z0], [x0, 0.0, z0], [0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], ceil);
                }

                // Cap open-sky building/barrier/column tops cleanly
                if open_sky {
                    let cap_rgb = [
                        (style.wall_rgb[0] * 0.72).max(0.06),
                        (style.wall_rgb[1] * 0.72).max(0.06),
                        (style.wall_rgb[2] * 0.72).max(0.06),
                    ];
                    builders.entry(wall_key).or_default().push_quad(
                        [x0, ceil, z1],
                        [x1, ceil, z1],
                        [x1, ceil, z0],
                        [x0, ceil, z0],
                        [0.0, 1.0, 0.0],
                        [1.0, 0.0, 0.0],
                        [0.0, 0.0],
                        [1.0, 0.0],
                        [1.0, 1.0],
                        [0.0, 1.0],
                        [0.85, 0.85, 0.85, 0.85],
                        cap_rgb,
                    );
                }
            } else {
                // Walkable open floor
                let ao_00 = hood.corner_ao(lx, lz, -1, 1);  // (x0, z1)
                let ao_10 = hood.corner_ao(lx, lz, 1, 1);   // (x1, z1)
                let ao_11 = hood.corner_ao(lx, lz, 1, -1);  // (x1, z0)
                let ao_01 = hood.corner_ao(lx, lz, -1, -1); // (x0, z0)

                let (dry_y, bed_y, water_y) = if style.is_pool {
                    (POOL_DECK_Y, POOL_FLOOR_Y, POOL_WATER_Y)
                } else {
                    (0.0, FLOOD_FLOOR_Y, FLOOD_WATER_Y)
                };
                let floor_y = if t == TileType::ShallowWater { bed_y } else { dry_y };
                let (floor_key, uvs, tint) = resolve_floor_tile(biome, t, &style, lx, lz, variant);

                builders.entry(floor_key).or_default().push_quad(
                    [x0, floor_y, z1],
                    [x1, floor_y, z1],
                    [x1, floor_y, z0],
                    [x0, floor_y, z0],
                    [0.0, 1.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [uvs[0], uvs[1]],
                    [uvs[2], uvs[1]],
                    [uvs[2], uvs[3]],
                    [uvs[0], uvs[3]],
                    [ao_00, ao_10, ao_11, ao_01],
                    tint,
                );

                // Translucent animated water plane + coping side edges against adjacent dry ground/piers
                if t == TileType::ShallowWater {
                    let fb = builders.entry(floor_key).or_default();
                    let is_dry = |nx: i32, nz: i32| {
                        let nt = hood.tile(nx, nz);
                        !nt.is_solid() && nt != TileType::ShallowWater
                    };
                    let cope_rgb = if style.is_pool { [0.95, 1.0, 1.0] } else { [0.68, 0.64, 0.58] };
                    if is_dry(lx + 1, lz) {
                        fb.push_quad([x1,bed_y,z0],[x1,bed_y,z1],[x1,dry_y,z1],[x1,dry_y,z0],[-1.0,0.0,0.0],[0.0,0.0,1.0],[0.0,0.0],[1.0,0.0],[1.0,0.14],[0.0,0.14],[0.60,0.60,0.92,0.92],cope_rgb);
                    }
                    if is_dry(lx - 1, lz) {
                        fb.push_quad([x0,bed_y,z1],[x0,bed_y,z0],[x0,dry_y,z0],[x0,dry_y,z1],[1.0,0.0,0.0],[0.0,0.0,-1.0],[0.0,0.0],[1.0,0.0],[1.0,0.14],[0.0,0.14],[0.60,0.60,0.92,0.92],cope_rgb);
                    }
                    if is_dry(lx, lz + 1) {
                        fb.push_quad([x1,bed_y,z1],[x0,bed_y,z1],[x0,dry_y,z1],[x1,dry_y,z1],[0.0,0.0,-1.0],[-1.0,0.0,0.0],[0.0,0.0],[1.0,0.0],[1.0,0.14],[0.0,0.14],[0.60,0.60,0.92,0.92],cope_rgb);
                    }
                    if is_dry(lx, lz - 1) {
                        fb.push_quad([x0,bed_y,z0],[x1,bed_y,z0],[x1,dry_y,z0],[x0,dry_y,z0],[0.0,0.0,1.0],[1.0,0.0,0.0],[0.0,0.0],[1.0,0.0],[1.0,0.14],[0.0,0.14],[0.60,0.60,0.92,0.92],cope_rgb);
                    }
                    let w_ao = |dx: i32, dz: i32| -> f32 {
                        let s1 = hood.tile(lx + dx, lz) != TileType::ShallowWater;
                        let s2 = hood.tile(lx, lz + dz) != TileType::ShallowWater;
                        let c = hood.tile(lx + dx, lz + dz) != TileType::ShallowWater;
                        if s1 || s2 || c { 0.45 } else { 1.0 }
                    };
                    builders.entry(water_key).or_default().push_quad(
                        [x0, water_y, z1],
                        [x1, water_y, z1],
                        [x1, water_y, z0],
                        [x0, water_y, z0],
                        [0.0, 1.0, 0.0],
                        [1.0, 0.0, 0.0],
                        [0.0, 0.0],
                        [1.0, 0.0],
                        [1.0, 1.0],
                        [0.0, 1.0],
                        [w_ao(-1, 1), w_ao(1, 1), w_ao(1, -1), w_ao(-1, -1)],
                        [1.0, 1.0, 1.0],
                    );
                }

                // Ceiling quad (skipped on outdoor open-sky levels so SKY_FS shines right through!)
                if !open_sky {
                    let cao_00 = hood.corner_ao(lx, lz, -1, -1); // (x0, z0)
                    let cao_10 = hood.corner_ao(lx, lz, 1, -1);  // (x1, z0)
                    let cao_11 = hood.corner_ao(lx, lz, 1, 1);   // (x1, z1)
                    let cao_01 = hood.corner_ao(lx, lz, -1, 1);  // (x0, z1)
                    let c_uv = if matches!(biome, BiomeId::Level0Lobby | BiomeId::Level4Office | BiomeId::Level52School | BiomeId::LevelTheEnd) {
                        1.0
                    } else {
                        1.5
                    };
                    builders.entry(ceil_key).or_default().push_quad(
                        [x0, ceil, z0],
                        [x1, ceil, z0],
                        [x1, ceil, z1],
                        [x0, ceil, z1],
                        [0.0, -1.0, 0.0],
                        [1.0, 0.0, 0.0],
                        [0.0, 0.0],
                        [c_uv, 0.0],
                        [c_uv, c_uv],
                        [0.0, c_uv],
                        [cao_00, cao_10, cao_11, cao_01],
                        style.ceil_rgb,
                    );

                    // Signature architectural ceiling ribs / beams / pipes per biome
                    let cx = (x0 + x1) * 0.5;
                    let cz = (z0 + z1) * 0.5;
                    match biome {
                        BiomeId::Level1Habitable if lx % 4 == 3 || lz % 4 == 3 => {
                            let cb = builders.entry(ceil_key).or_default();
                            if lx % 4 == 3 {
                                cb.push_box(cx, ceil - 0.14, cz, 0.24, 0.14, CELL_SIZE * 0.5, [0.4, 0.2], 0.76, 0.88, [0.78, 0.80, 0.82]);
                            }
                            if lz % 4 == 3 {
                                cb.push_box(cx, ceil - 0.14, cz, CELL_SIZE * 0.5, 0.14, 0.24, [0.4, 0.2], 0.76, 0.88, [0.78, 0.80, 0.82]);
                            }
                        }
                        BiomeId::Level2PipeDreams | BiomeId::Level3Electrical => {
                            if lx % 2 == 0 {
                                let cb = builders.entry(metal_key).or_default();
                                cb.push_box(cx, ceil - 0.08, cz, 0.09, 0.08, CELL_SIZE * 0.5, [0.2, 1.0], 0.70, 0.85, [0.34, 0.30, 0.27]);
                            }
                            if lx == 7 || lz == 7 {
                                let pb = builders.entry(pipe_key).or_default();
                                let py = ceil - 0.30;
                                if lx == 7 {
                                    pb.push_pipe([x0 + 0.35, py, z0], [x0 + 0.35, py, z1], 0.095, 8, false, [0.95, 0.72, 0.52]);
                                    pb.push_pipe([x0 + 0.62, py - 0.06, z0], [x0 + 0.62, py - 0.06, z1], 0.062, 6, false, [0.76, 0.56, 0.42]);
                                }
                                if lz == 7 {
                                    pb.push_pipe([x0, py - 0.04, z0 + 0.38], [x1, py - 0.04, z0 + 0.38], 0.085, 8, true, [0.88, 0.66, 0.48]);
                                }
                            }
                        }
                        BiomeId::LevelRun if lx == 5 || lx == 10 => {
                            // Overhead emergency hospital conduits reinforcing intense sprint tunnel perspective
                            let pb = builders.entry(metal_key).or_default();
                            pb.push_pipe([cx, ceil - 0.18, z0], [cx, ceil - 0.18, z1], 0.06, 6, false, [0.46, 0.14, 0.14]);
                        }
                        BiomeId::Level5Hotel | BiomeId::Level906Archive if lx % 4 == 0 || lz % 4 == 0 => {
                            // Coffered mahogany timber ceiling beams
                            let cb = builders.entry(trim_key).or_default();
                            if lx % 4 == 0 {
                                cb.push_box(cx, ceil - 0.12, cz, 0.14, 0.12, CELL_SIZE * 0.5, [0.4, 1.0], 0.68, 0.85, style.trim_rgb);
                            }
                        }
                        BiomeId::Level3999Arcade if lz % 3 == 0 => {
                            // Retro neon-accented ceiling truss beam
                            let cb = builders.entry(trim_key).or_default();
                            cb.push_box(cx, ceil - 0.09, cz, CELL_SIZE * 0.5, 0.07, 0.08, [1.0, 0.2], 0.85, 1.0, [0.98, 0.24, 0.72]);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // Recessed ceiling fixture housings (skipped on outdoor open-sky levels!)
    if !open_sky {
        for l in &chunk.lights {
            let mb = builders.entry(metal_key).or_default();
            match biome {
                BiomeId::Level2PipeDreams | BiomeId::Level3Electrical => {
                    mb.push_box(l.x, ceil - 0.04, l.z - 0.14, 0.76, 0.04, 0.03, [1.0, 0.1], 0.6, 0.75, [0.28, 0.24, 0.21]);
                    mb.push_box(l.x, ceil - 0.04, l.z + 0.14, 0.76, 0.04, 0.03, [1.0, 0.1], 0.6, 0.75, [0.28, 0.24, 0.21]);
                    mb.push_box(l.x - 0.74, ceil - 0.04, l.z, 0.03, 0.04, 0.14, [0.2, 0.1], 0.6, 0.75, [0.28, 0.24, 0.21]);
                    mb.push_box(l.x + 0.74, ceil - 0.04, l.z, 0.03, 0.04, 0.14, [0.2, 0.1], 0.6, 0.75, [0.28, 0.24, 0.21]);
                }
                BiomeId::Poolrooms => {
                    let r = 1.15;
                    mb.push_box(l.x, ceil - 0.08, l.z - r, r + 0.08, 0.08, 0.09, [1.0, 0.2], 0.9, 1.0, [0.78, 0.92, 0.94]);
                    mb.push_box(l.x, ceil - 0.08, l.z + r, r + 0.08, 0.08, 0.09, [1.0, 0.2], 0.9, 1.0, [0.78, 0.92, 0.94]);
                    mb.push_box(l.x - r, ceil - 0.08, l.z, 0.09, 0.08, r, [1.0, 0.2], 0.9, 1.0, [0.78, 0.92, 0.94]);
                    mb.push_box(l.x + r, ceil - 0.08, l.z, 0.09, 0.08, r, [1.0, 0.2], 0.9, 1.0, [0.78, 0.92, 0.94]);
                }
                BiomeId::LevelRun => {
                    // Emergency cage warning housing
                    mb.push_box(l.x, ceil - 0.045, l.z - 0.18, 0.62, 0.045, 0.035, [1.0, 0.1], 0.6, 0.8, [0.65, 0.12, 0.12]);
                    mb.push_box(l.x, ceil - 0.045, l.z + 0.18, 0.62, 0.045, 0.035, [1.0, 0.1], 0.6, 0.8, [0.65, 0.12, 0.12]);
                }
                _ => {
                    // Crisp recessed troffer surround frame
                    let fx = 0.74;
                    let fz = 0.30;
                    mb.push_box(l.x, ceil - 0.035, l.z - fz, fx, 0.035, 0.045, [1.0, 0.2], 0.65, 0.8, [0.38, 0.38, 0.36]);
                    mb.push_box(l.x, ceil - 0.035, l.z + fz, fx, 0.035, 0.045, [1.0, 0.2], 0.65, 0.8, [0.38, 0.38, 0.36]);
                    mb.push_box(l.x - fx, ceil - 0.035, l.z, 0.045, 0.035, fz, [0.3, 0.2], 0.65, 0.8, [0.38, 0.38, 0.36]);
                    mb.push_box(l.x + fx, ceil - 0.035, l.z, 0.045, 0.035, fz, [0.3, 0.2], 0.65, 0.8, [0.38, 0.38, 0.36]);
                }
            }
        }
    }

    // Bake only architectural/surface-embedded props directly into the static chunk mesh;
    // all remaining 24 thematic props (and full `chunk_props` list) are forwarded to `entities::draw_world_prop`.
    for prop in &chunk.props {
        match prop.kind {
            PropKind::OverheadPipeX | PropKind::OverheadPipeZ if !open_sky => {
                let along_x = prop.kind == PropKind::OverheadPipeX;
                let pb = builders.entry(pipe_key).or_default();
                let py = ceil - 0.36;
                let hspan = CELL_SIZE * 0.5;
                if along_x {
                    pb.push_pipe([prop.x - hspan, py, prop.z - 0.26], [prop.x + hspan, py, prop.z - 0.26], 0.11, 8, true, [0.95, 0.82, 0.72]);
                    pb.push_pipe([prop.x - hspan, py - 0.08, prop.z + 0.12], [prop.x + hspan, py - 0.08, prop.z + 0.12], 0.075, 8, true, [1.0, 0.68, 0.45]);
                    pb.push_pipe([prop.x - hspan, py + 0.06, prop.z + 0.34], [prop.x + hspan, py + 0.06, prop.z + 0.34], 0.045, 6, true, [0.48, 0.46, 0.44]);
                    let mb = builders.entry(metal_key).or_default();
                    for ox_f in [-0.95f32, 0.95] {
                        mb.push_box(prop.x + ox_f, py + 0.18, prop.z + 0.02, 0.04, 0.18, 0.46, [0.3, 0.3], 0.75, 0.9, [0.36, 0.34, 0.33]);
                    }
                } else {
                    pb.push_pipe([prop.x - 0.26, py, prop.z - hspan], [prop.x - 0.26, py, prop.z + hspan], 0.11, 8, false, [0.95, 0.82, 0.72]);
                    pb.push_pipe([prop.x + 0.12, py - 0.08, prop.z - hspan], [prop.x + 0.12, py - 0.08, prop.z + hspan], 0.075, 8, false, [1.0, 0.68, 0.45]);
                    pb.push_pipe([prop.x + 0.34, py + 0.06, prop.z - hspan], [prop.x + 0.34, py + 0.06, prop.z + hspan], 0.045, 6, false, [0.48, 0.46, 0.44]);
                    let mb = builders.entry(metal_key).or_default();
                    for oz_f in [-0.95f32, 0.95] {
                        mb.push_box(prop.x + 0.02, py + 0.18, prop.z + oz_f, 0.46, 0.18, 0.04, [0.3, 0.3], 0.75, 0.9, [0.36, 0.34, 0.33]);
                    }
                }
            }
            PropKind::FloorPuddle if !style.is_pool => {
                let pb = builders.entry(puddle_key).or_default();
                let r = 0.72 + ((prop.yaw * 0.7).sin().abs()) * 0.42;
                pb.push_quad(
                    [prop.x - r, 0.008, prop.z + r * 0.85],
                    [prop.x + r * 0.9, 0.008, prop.z + r * 0.7],
                    [prop.x + r, 0.008, prop.z - r * 0.85],
                    [prop.x - r * 0.8, 0.008, prop.z - r],
                    [0.0, 1.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [0.0, 0.0],
                    [1.0, 0.0],
                    [1.0, 1.0],
                    [0.0, 1.0],
                    [0.9, 0.9, 0.9, 0.9],
                    [0.32, 0.34, 0.30],
                );
            }
            PropKind::WallVent => {
                emit_wall_vent(&hood, coord, ceil, &mut builders, metal_key, prop.x, prop.z);
            }
            _ => {}
        }
    }

    // Sort batches deterministically to minimize GL texture swaps.
    let mut entries: Vec<(BatchKey, CpuBatch)> = builders
        .into_iter()
        .filter(|(_, cpu)| !cpu.indices.is_empty())
        .collect();
    entries.sort_by_key(|(k, _)| (k.is_water, k.material as usize, k.tint_override_u8));

    let mut batches = Vec::with_capacity(entries.len());
    for (key, cpu) in entries {
        let batch = unsafe { upload_batch(gl, key, &cpu)? };
        batches.push(batch);
    }

    Ok(ChunkMesh {
        coord,
        biome,
        ceiling_height: ceil,
        has_open_sky: open_sky,
        min_b: [ox, -0.25, oz],
        max_b: [ox + CHUNK_WORLD_SIZE, ceil + 0.25, oz + CHUNK_WORLD_SIZE],
        batches,
        lights: chunk.lights,
        pickups: chunk.pickups,
        chunk_props: chunk.props,
        last_used_frame: frame_idx,
    })
}

fn emit_wall_trim(
    builders: &mut HashMap<BatchKey, CpuBatch>,
    trim_key: BatchKey,
    biome: BiomeId,
    style: &BiomeStyle,
    p0: [f32; 3],
    p1: [f32; 3],
    normal: [f32; 3],
    tangent: [f32; 3],
    ceil: f32,
) {
    let off = 0.028;
    let dx = normal[0] * off;
    let dz = normal[2] * off;
    let q0 = [p0[0] + dx, 0.0, p0[2] + dz];
    let q1 = [p1[0] + dx, 0.0, p1[2] + dz];
    let tr = style.trim_rgb;

    match biome {
        BiomeId::Level0Lobby | BiomeId::Level5Hotel | BiomeId::Level906Archive | BiomeId::Level18Memories | BiomeId::LevelTheEnd => {
            let tb = builders.entry(trim_key).or_default();
            let h = if biome == BiomeId::Level5Hotel || biome == BiomeId::Level906Archive { 0.88 } else { 0.21 };
            tb.push_quad(
                [q0[0], 0.0, q0[2]], [q1[0], 0.0, q1[2]],
                [q1[0], h, q1[2]], [q0[0], h, q0[2]],
                normal, tangent,
                [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0],
                [0.62, 0.62, 0.88, 0.88], tr,
            );
            // Beveled top cap (chair rail for Hotel/Archive, baseboard cap for others)
            tb.push_quad(
                [q0[0], h, q0[2]], [q1[0], h, q1[2]],
                [p1[0], h, p1[2]], [p0[0], h, p0[2]],
                [0.0, 1.0, 0.0], tangent,
                [0.0, 0.85], [1.0, 0.85], [1.0, 1.0], [0.0, 1.0],
                [0.88, 0.88, 0.72, 0.72], tr,
            );
            // Crown molding strip near ceiling
            let ch = if biome == BiomeId::Level5Hotel || biome == BiomeId::Level906Archive { 0.14 } else { 0.06 };
            let cx = normal[0] * 0.025;
            let cz = normal[2] * 0.025;
            tb.push_quad(
                [p0[0] + cx, ceil - ch, p0[2] + cz], [p1[0] + cx, ceil - ch, p1[2] + cz],
                [p1[0] + cx, ceil, p1[2] + cz], [p0[0] + cx, ceil, p0[2] + cz],
                normal, tangent,
                [0.0, 0.0], [1.0, 0.0], [1.0, 0.4], [0.0, 0.4],
                [0.72, 0.72, 0.58, 0.58], tr,
            );
        }
        BiomeId::Level1Habitable | BiomeId::Level3Electrical | BiomeId::Level69RoadTrip | BiomeId::LevelRun => {
            let tb = builders.entry(trim_key).or_default();
            let y1 = if biome == BiomeId::LevelRun { 0.24 } else { 0.40 };
            tb.push_quad(
                [q0[0], 0.0, q0[2]], [q1[0], 0.0, q1[2]],
                [q1[0], y1, q1[2]], [q0[0], y1, q0[2]],
                normal, tangent,
                [0.0, 0.0], [1.25, 0.0], [1.25, 1.0], [0.0, 1.0],
                [0.70, 0.70, 0.96, 0.96], tr,
            );
            if biome == BiomeId::LevelRun {
                // Mid-wall crimson emergency stripe for intense sprint depth cues!
                tb.push_quad(
                    [q0[0], 1.22, q0[2]], [q1[0], 1.22, q1[2]],
                    [q1[0], 1.38, q1[2]], [q0[0], 1.38, q0[2]],
                    normal, tangent,
                    [0.0, 0.0], [1.0, 0.0], [1.0, 0.5], [0.0, 0.5],
                    [0.95, 0.95, 0.95, 0.95], [1.0, 0.14, 0.14],
                );
            }
        }
        BiomeId::Level2PipeDreams => {
            let tb = builders.entry(trim_key).or_default();
            let along_x = tangent[0].abs() > 0.5;
            let wx = normal[0] * 0.14;
            let wz = normal[2] * 0.14;
            tb.push_pipe([p0[0] + wx, 0.85, p0[2] + wz], [p1[0] + wx, 0.85, p1[2] + wz], 0.068, 6, along_x, [0.92, 0.72, 0.56]);
            tb.push_pipe([p0[0] + wx, ceil - 0.52, p0[2] + wz], [p1[0] + wx, ceil - 0.52, p1[2] + wz], 0.095, 6, along_x, [0.76, 0.68, 0.62]);
        }
        BiomeId::Level188Courtyard => {
            // Iconic stark black hotel courtyard recessed window frames!
            let tb = builders.entry(trim_key).or_default();
            let xm = 0.5 * (q0[0] + q1[0]);
            let zm = 0.5 * (q0[2] + q1[2]);
            let win_rows = [1.65f32, 3.65, 5.25];
            for wy in win_rows {
                if wy + 0.65 >= ceil {
                    continue;
                }
                let hx = if tangent[0].abs() > 0.5 { 0.88 } else { 0.03 };
                let hz = if tangent[2].abs() > 0.5 { 0.88 } else { 0.03 };
                tb.push_box(xm, wy, zm, hx, 0.62, hz, [1.0, 1.0], 0.25, 0.35, [0.06, 0.07, 0.10]);
            }
        }
        BiomeId::Level3999Arcade => {
            // Glowing-feel neon magenta & cyan edge baseboard + ceiling cove strip
            let tb = builders.entry(trim_key).or_default();
            tb.push_quad(
                [q0[0], 0.0, q0[2]], [q1[0], 0.0, q1[2]],
                [q1[0], 0.18, q1[2]], [q0[0], 0.18, q0[2]],
                normal, tangent,
                [0.0, 0.0], [1.0, 0.0], [1.0, 0.5], [0.0, 0.5],
                [0.95, 0.95, 0.95, 0.95], [1.0, 0.24, 0.72],
            );
            tb.push_quad(
                [q0[0], ceil - 0.14, q0[2]], [q1[0], ceil - 0.14, q1[2]],
                [q1[0], ceil, q1[2]], [q0[0], ceil, q0[2]],
                normal, tangent,
                [0.0, 0.0], [1.0, 0.0], [1.0, 0.5], [0.0, 0.5],
                [0.95, 0.95, 0.95, 0.95], [0.16, 0.96, 0.98],
            );
        }
        BiomeId::LevelFun | BiomeId::Level52School | BiomeId::Level4Office => {
            let tb = builders.entry(trim_key).or_default();
            tb.push_quad(
                [q0[0], 0.0, q0[2]], [q1[0], 0.0, q1[2]],
                [q1[0], 0.18, q1[2]], [q0[0], 0.18, q0[2]],
                normal, tangent,
                [0.0, 0.0], [1.0, 0.0], [1.0, 0.4], [0.0, 0.4],
                [0.72, 0.72, 0.92, 0.92], tr,
            );
        }
        BiomeId::Level8Caves => {
            // Subtle crimson moss band clinging to lower damp rock walls
            let tb = builders.entry(trim_key).or_default();
            tb.push_quad(
                [q0[0], 0.0, q0[2]], [q1[0], 0.0, q1[2]],
                [q1[0], 0.34, q1[2]], [q0[0], 0.34, q0[2]],
                normal, tangent,
                [0.0, 0.0], [1.0, 0.0], [1.0, 0.35], [0.0, 0.35],
                [0.58, 0.58, 0.76, 0.76], tr,
            );
        }
        BiomeId::Poolrooms => {}
        _ => {
            // Subtle grounding plinth for remaining outdoor/specialty levels
            let tb = builders.entry(trim_key).or_default();
            tb.push_quad(
                [q0[0], 0.0, q0[2]], [q1[0], 0.0, q1[2]],
                [q1[0], 0.22, q1[2]], [q0[0], 0.22, q0[2]],
                normal, tangent,
                [0.0, 0.0], [1.0, 0.0], [1.0, 0.4], [0.0, 0.4],
                [0.64, 0.64, 0.86, 0.86], tr,
            );
        }
    }
}

fn emit_wall_vent(
    hood: &Neighborhood,
    coord: ChunkCoord,
    ceil: f32,
    builders: &mut HashMap<BatchKey, CpuBatch>,
    metal_key: BatchKey,
    wx: f32,
    wz: f32,
) {
    let (ox, oz) = coord.origin_world();
    let lx = ((wx - ox) / CELL_SIZE).floor() as i32;
    let lz = ((wz - oz) / CELL_SIZE).floor() as i32;
    let mb = builders.entry(metal_key).or_default();
    let vy = (ceil - 0.68).max(1.2);
    let x0 = ox + lx as f32 * CELL_SIZE;
    let z0 = oz + lz as f32 * CELL_SIZE;
    let cx = x0 + CELL_SIZE * 0.5;
    let cz = z0 + CELL_SIZE * 0.5;
    if hood.solid(lx + 1, lz) {
        mb.push_box(x0 + CELL_SIZE - 0.03, vy, cz, 0.03, 0.22, 0.34, [0.6, 0.4], 0.65, 0.85, [0.42, 0.44, 0.44]);
    } else if hood.solid(lx - 1, lz) {
        mb.push_box(x0 + 0.03, vy, cz, 0.03, 0.22, 0.34, [0.6, 0.4], 0.65, 0.85, [0.42, 0.44, 0.44]);
    } else if hood.solid(lx, lz + 1) {
        mb.push_box(cx, vy, z0 + CELL_SIZE - 0.03, 0.34, 0.22, 0.03, [0.6, 0.4], 0.65, 0.85, [0.42, 0.44, 0.44]);
    } else if hood.solid(lx, lz - 1) {
        mb.push_box(cx, vy, z0 + 0.03, 0.34, 0.22, 0.03, [0.6, 0.4], 0.65, 0.85, [0.42, 0.44, 0.44]);
    }
}

unsafe fn upload_batch(
    gl: &glow::Context,
    key: BatchKey,
    cpu: &CpuBatch,
) -> Result<GpuBatch, String> {
    unsafe {
        let vao = gl.create_vertex_array()?;
        let vbo = gl.create_buffer()?;
        let ebo = gl.create_buffer()?;

        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        let vbytes = std::slice::from_raw_parts(
            cpu.verts.as_ptr() as *const u8,
            cpu.verts.len() * std::mem::size_of::<Vertex>(),
        );
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, vbytes, glow::STATIC_DRAW);

        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
        let ibytes = std::slice::from_raw_parts(
            cpu.indices.as_ptr() as *const u8,
            cpu.indices.len() * std::mem::size_of::<u32>(),
        );
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, ibytes, glow::STATIC_DRAW);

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
        Ok(GpuBatch {
            material: key.material,
            is_water: key.is_water,
            is_pool_tile: key.is_pool_tile,
            is_wet_floor: key.is_wet_floor,
            tint_override: [
                key.tint_override_u8[0] as f32 / 255.0,
                key.tint_override_u8[1] as f32 / 255.0,
                key.tint_override_u8[2] as f32 / 255.0,
                key.tint_override_u8[3] as f32 / 255.0,
            ],
            parallax_strength: (key.parallax_u8 as f32 / 255.0) * 0.04,
            is_outdoor: key.is_outdoor,
            water_tint: [
                key.water_tint_u8[0] as f32 / 255.0,
                key.water_tint_u8[1] as f32 / 255.0,
                key.water_tint_u8[2] as f32 / 255.0,
            ],
            vao,
            vbo,
            ebo,
            index_count: cpu.indices.len() as i32,
        })
    }
}

/// Gribb-Hartmann frustum planes extracted from column-major view-projection matrix.
pub struct Frustum {
    planes: [[f32; 4]; 6],
}

impl Frustum {
    pub fn from_mat4(m: &Mat4) -> Self {
        let a = &m.0;
        let row = |r: usize| [a[r], a[4 + r], a[8 + r], a[12 + r]];
        let r0 = row(0);
        let r1 = row(1);
        let r2 = row(2);
        let r3 = row(3);
        let add = |p: [f32; 4], q: [f32; 4]| [p[0]+q[0], p[1]+q[1], p[2]+q[2], p[3]+q[3]];
        let sub = |p: [f32; 4], q: [f32; 4]| [p[0]-q[0], p[1]-q[1], p[2]-q[2], p[3]-q[3]];
        let mut planes = [
            add(r3, r0),
            sub(r3, r0),
            add(r3, r1),
            sub(r3, r1),
            add(r3, r2),
            sub(r3, r2),
        ];
        for p in &mut planes {
            let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt().max(1e-6);
            p[0] /= l;
            p[1] /= l;
            p[2] /= l;
            p[3] /= l;
        }
        Self { planes }
    }

    pub fn intersects_aabb(&self, min_b: [f32; 3], max_b: [f32; 3]) -> bool {
        for p in &self.planes {
            let px = if p[0] >= 0.0 { max_b[0] } else { min_b[0] };
            let py = if p[1] >= 0.0 { max_b[1] } else { min_b[1] };
            let pz = if p[2] >= 0.0 { max_b[2] } else { min_b[2] };
            if p[0] * px + p[1] * py + p[2] * pz + p[3] < 0.0 {
                return false;
            }
        }
        true
    }
}

pub struct ChunkGpuCache {
    seed: u64,
    biome_lock: Option<BiomeId>,
    pub map: HashMap<ChunkCoord, ChunkMesh>,
    frame_idx: u64,
}

impl ChunkGpuCache {
    pub fn new() -> Self {
        Self {
            seed: u64::MAX,
            biome_lock: None,
            map: HashMap::new(),
            frame_idx: 0,
        }
    }

    pub unsafe fn clear(&mut self, gl: &glow::Context) {
        unsafe {
            for (_, m) in self.map.drain() {
                m.destroy(gl);
            }
        }
    }

    pub unsafe fn update_streaming(
        &mut self,
        gl: &glow::Context,
        world: &mut WorldCache,
        cam_pos: [f32; 3],
        radius: i32,
    ) -> Result<(), String> {
        self.frame_idx = self.frame_idx.wrapping_add(1);
        if self.seed != world.seed() || self.biome_lock != world.biome_lock() {
            unsafe { self.clear(gl) };
            self.seed = world.seed();
            self.biome_lock = world.biome_lock();
        }

        let center = ChunkCoord::from_world(cam_pos[0], cam_pos[2]);
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let cc = ChunkCoord { cx: center.cx + dx, cz: center.cz + dz };
                if let Some(m) = self.map.get_mut(&cc) {
                    m.last_used_frame = self.frame_idx;
                } else {
                    let mesh = unsafe { build_chunk_mesh(gl, world, cc, self.frame_idx)? };
                    self.map.insert(cc, mesh);
                }
            }
        }

        // LRU eviction keeps GPU memory bounded even 50,000 meters from origin.
        let side = (radius * 2 + 2) as usize;
        let max_chunks = (side * side).max(25);
        while self.map.len() > max_chunks {
            if let Some((&oldest_k, _)) = self.map.iter().min_by_key(|(_, m)| m.last_used_frame) {
                if let Some(removed) = self.map.remove(&oldest_k) {
                    unsafe { removed.destroy(gl) };
                }
            } else {
                break;
            }
        }
        Ok(())
    }
}
