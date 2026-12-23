//! Deterministic high-res procedural PBR-style texture generator (albedo + normal + ORM).
//! ORM channels: R = roughness, G = metalness, B = cavity AO, A = wetness mask.

use glow::HasContext;
use std::f32::consts::TAU;

const TEXTURE_MAX_ANISOTROPY_EXT: u32 = 0x84FE;
const MAX_TEXTURE_MAX_ANISOTROPY_EXT: u32 = 0x84FF;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum MaterialId {
    L0Wallpaper = 0,
    L0Carpet = 1,
    L0Ceiling = 2,
    L1Concrete = 3,
    L1Floor = 4,
    L2Steel = 5,
    L2Grate = 6,
    PoolTile = 7,
    WoodBaseboard = 8,
    HazardStripe = 9,
    LightDiffuser = 10,
    PropWoodCrate = 11,
    PropMetal = 12,
    RustPipe = 13,
    SolidWhite = 14,
    BrickWall = 15,
    DrywallOffice = 16,
    HotelWallpaper = 17,
    RedCarpet = 18,
    DarkCaveRock = 19,
    AsphaltRoad = 20,
    GrassField = 21,
    WoodPlanks = 22,
    LinoleumCheck = 23,
    ArcadeCarpet = 24,
    FunWallpaper = 25,
    DaycarePastel = 26,
    HospitalTile = 27,
    SuburbSiding = 28,
    WheatGround = 29,
    ArchiveMahogany = 30,
    ArcadeWall = 31,
    SchoolLockerTile = 32,
    LibraryStucco = 33,
    CourtyardFacade = 34,
    OceanSlate = 35,
    AlmondLabel = 36,
    NotePaper = 37,
}

impl MaterialId {
    pub const COUNT: usize = 38;
    pub const ALL: [MaterialId; Self::COUNT] = [
        Self::L0Wallpaper,
        Self::L0Carpet,
        Self::L0Ceiling,
        Self::L1Concrete,
        Self::L1Floor,
        Self::L2Steel,
        Self::L2Grate,
        Self::PoolTile,
        Self::WoodBaseboard,
        Self::HazardStripe,
        Self::LightDiffuser,
        Self::PropWoodCrate,
        Self::PropMetal,
        Self::RustPipe,
        Self::SolidWhite,
        Self::BrickWall,
        Self::DrywallOffice,
        Self::HotelWallpaper,
        Self::RedCarpet,
        Self::DarkCaveRock,
        Self::AsphaltRoad,
        Self::GrassField,
        Self::WoodPlanks,
        Self::LinoleumCheck,
        Self::ArcadeCarpet,
        Self::FunWallpaper,
        Self::DaycarePastel,
        Self::HospitalTile,
        Self::SuburbSiding,
        Self::WheatGround,
        Self::ArchiveMahogany,
        Self::ArcadeWall,
        Self::SchoolLockerTile,
        Self::LibraryStucco,
        Self::CourtyardFacade,
        Self::OceanSlate,
        Self::AlmondLabel,
        Self::NotePaper,
    ];
}

pub struct MaterialTextures {
    pub albedo: glow::Texture,
    pub normal: glow::Texture,
    pub orm: glow::Texture,
}

pub struct TextureAtlas {
    pub materials: [MaterialTextures; MaterialId::COUNT],
}

impl TextureAtlas {
    pub unsafe fn generate(gl: &glow::Context) -> Result<Self, String> {
        let max_aniso = unsafe {
            let exts = gl.supported_extensions();
            if exts.contains("GL_EXT_texture_filter_anisotropic")
                || exts.contains("EXT_texture_filter_anisotropic")
            {
                gl.get_parameter_f32(MAX_TEXTURE_MAX_ANISOTROPY_EXT)
                    .clamp(1.0, 8.0)
            } else {
                1.0
            }
        };

        let mut list: Vec<MaterialTextures> = Vec::with_capacity(MaterialId::COUNT);
        for id in 0..MaterialId::COUNT {
            let mat = match id {
                0 => gen_l0_wallpaper(512),
                1 => gen_l0_carpet(512),
                2 => gen_l0_ceiling(512),
                3 => gen_l1_concrete(512),
                4 => gen_l1_floor(512),
                5 => gen_l2_steel(512),
                6 => gen_l2_grate(512),
                7 => gen_pool_tile(512),
                8 => gen_wood_baseboard(256),
                9 => gen_hazard_stripe(256),
                10 => gen_light_diffuser(256),
                11 => gen_prop_wood_crate(256),
                12 => gen_prop_metal(256),
                13 => gen_rust_pipe(256),
                14 => gen_solid_white(4),
                15 => gen_brick_wall(512),
                16 => gen_drywall_office(512),
                17 => gen_hotel_wallpaper(512),
                18 => gen_red_carpet(512),
                19 => gen_dark_cave_rock(512),
                20 => gen_asphalt_road(512),
                21 => gen_grass_field(512),
                22 => gen_wood_planks(512),
                23 => gen_linoleum_check(512),
                24 => gen_arcade_carpet(512),
                25 => gen_fun_wallpaper(512),
                26 => gen_daycare_pastel(512),
                27 => gen_hospital_tile(512),
                28 => gen_suburb_siding(512),
                29 => gen_wheat_ground(512),
                30 => gen_archive_mahogany(512),
                31 => gen_arcade_wall(512),
                32 => gen_school_locker_tile(512),
                33 => gen_library_stucco(512),
                34 => gen_courtyard_facade(512),
                35 => gen_ocean_slate(512),
                36 => gen_almond_label(512, 256),
                37 => gen_note_paper(256),
                _ => gen_solid_white(4),
            };
            let repeat_x = id != 37;
            let repeat_y = !matches!(
                id,
                0 | 3 | 5 | 8 | 26 | 27 | 28 | 30 | 31 | 32 | 33 | 34 | 35 | 36 | 37
            );
            let tex = unsafe {
                MaterialTextures {
                    albedo: upload_rgba(gl, mat.size, mat.height, &mat.albedo, repeat_x, repeat_y, max_aniso)?,
                    normal: upload_rgba(gl, mat.size, mat.height, &mat.normal, repeat_x, repeat_y, max_aniso)?,
                    orm: upload_rgba(gl, mat.size, mat.height, &mat.orm, repeat_x, repeat_y, max_aniso)?,
                }
            };
            list.push(tex);
        }

        let materials: [MaterialTextures; MaterialId::COUNT] = list
            .try_into()
            .map_err(|_| "failed to assemble MaterialTextures array".to_string())?;
        Ok(Self { materials })
    }

    pub unsafe fn bind(&self, gl: &glow::Context, id: MaterialId) {
        let m = &self.materials[id as usize];
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(m.albedo));
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(m.normal));
            gl.active_texture(glow::TEXTURE2);
            gl.bind_texture(glow::TEXTURE_2D, Some(m.orm));
        }
    }

    pub unsafe fn destroy(&self, gl: &glow::Context) {
        unsafe {
            for m in &self.materials {
                gl.delete_texture(m.albedo);
                gl.delete_texture(m.normal);
                gl.delete_texture(m.orm);
            }
        }
    }
}

struct CpuMaterial {
    size: i32,
    height: i32,
    albedo: Vec<u8>,
    normal: Vec<u8>,
    orm: Vec<u8>,
}

impl CpuMaterial {
    fn square(size: usize, albedo: Vec<u8>, normal: Vec<u8>, orm: Vec<u8>) -> Self {
        Self {
            size: size as i32,
            height: size as i32,
            albedo,
            normal,
            orm,
        }
    }
}

unsafe fn upload_rgba(
    gl: &glow::Context,
    width: i32,
    height: i32,
    pixels: &[u8],
    repeat_x: bool,
    repeat_y: bool,
    max_aniso: f32,
) -> Result<glow::Texture, String> {
    unsafe {
        let tex = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            width,
            height,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(pixels)),
        );
        gl.generate_mipmap(glow::TEXTURE_2D);
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::LINEAR_MIPMAP_LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_S,
            if repeat_x {
                glow::REPEAT as i32
            } else {
                glow::CLAMP_TO_EDGE as i32
            },
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_T,
            if repeat_y {
                glow::REPEAT as i32
            } else {
                glow::CLAMP_TO_EDGE as i32
            },
        );
        if max_aniso > 1.0 && width >= 64 && height >= 64 {
            gl.tex_parameter_f32(glow::TEXTURE_2D, TEXTURE_MAX_ANISOTROPY_EXT, max_aniso);
        }
        Ok(tex)
    }
}

#[inline]
fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(1_442_695_041);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

#[inline]
fn tile_noise(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    let p = period.max(1);
    let x = u * p as f32;
    let y = v * p as f32;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let x0 = ix.rem_euclid(p);
    let x1 = (ix + 1).rem_euclid(p);
    let y0 = iy.rem_euclid(p);
    let y1 = (iy + 1).rem_euclid(p);
    let n00 = hash2(x0, y0, seed);
    let n10 = hash2(x1, y0, seed);
    let n01 = hash2(x0, y1, seed);
    let n11 = hash2(x1, y1, seed);
    let nx0 = n00 + (n10 - n00) * sx;
    let nx1 = n01 + (n11 - n01) * sx;
    nx0 + (nx1 - nx0) * sy
}

#[inline]
fn tile_fbm(u: f32, v: f32, base_period: i32, octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.5f32;
    let mut norm = 0.0f32;
    let mut p = base_period;
    for o in 0..octaves {
        sum += amp * tile_noise(u, v, p, seed.wrapping_add(o * 97));
        norm += amp;
        amp *= 0.5;
        p *= 2;
    }
    sum / norm.max(1e-5)
}

#[inline]
fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

#[inline]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp01((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}

#[inline]
fn to_u8(v: f32) -> u8 {
    (clamp01(v) * 255.0 + 0.5) as u8
}

#[inline]
fn push_rgba(dst: &mut Vec<u8>, r: f32, g: f32, b: f32, a: f32) {
    dst.push(to_u8(r));
    dst.push(to_u8(g));
    dst.push(to_u8(b));
    dst.push(to_u8(a));
}

fn build_normals_wh(
    width: usize,
    height: usize,
    heights: &[f32],
    strength: f32,
    wrap_x: bool,
    wrap_y: bool,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height * 4);
    let w = width as isize;
    let h_sz = height as isize;
    for y in 0..h_sz {
        let ym = if wrap_y { (y - 1).rem_euclid(h_sz) } else { (y - 1).max(0) } as usize;
        let yp = if wrap_y { (y + 1).rem_euclid(h_sz) } else { (y + 1).min(h_sz - 1) } as usize;
        let yc = y as usize;
        for x in 0..w {
            let xm = if wrap_x { (x - 1).rem_euclid(w) } else { (x - 1).max(0) } as usize;
            let xp = if wrap_x { (x + 1).rem_euclid(w) } else { (x + 1).min(w - 1) } as usize;
            let xc = x as usize;
            let h_l = heights[yc * width + xm];
            let h_r = heights[yc * width + xp];
            let h_d = heights[ym * width + xc];
            let h_u = heights[yp * width + xc];
            let dx = (h_r - h_l) * strength;
            let dy = (h_u - h_d) * strength;
            let inv = 1.0 / (dx * dx + dy * dy + 1.0).sqrt();
            let nx = -dx * inv;
            let ny = -dy * inv;
            let nz = inv;
            let h_val = clamp01(heights[yc * width + xc]);
            push_rgba(&mut out, nx * 0.5 + 0.5, ny * 0.5 + 0.5, nz * 0.5 + 0.5, h_val);
        }
    }
    out
}

fn build_normals(size: usize, heights: &[f32], strength: f32, wrap_y: bool) -> Vec<u8> {
    build_normals_wh(size, size, heights, strength, true, wrap_y)
}

/// Iconic Backrooms Level 0 mono-yellow wallpaper with vertical chevron/arrow damask motif,
/// subtle vertical roll seams, fine paper fiber grain, and damp bottom water staining.
fn gen_l0_wallpaper(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let base_yellow = [0.76, 0.67, 0.30];
    let stripe_yellow = [0.68, 0.59, 0.25];
    let accent_cream = [0.83, 0.74, 0.36];
    let stain_brown = [0.36, 0.29, 0.13];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        // Bottom water stain & gentle top ceiling dust band (V=0 bottom, V=1 top).
        let bottom_damp = (1.0 - smoothstep(0.0, 0.30, v)).powf(1.55);
        let top_shadow = smoothstep(0.84, 1.0, v) * 0.28;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let col_idx = (u * 8.0).floor() as i32;
            let su = (u * 8.0).fract();

            // Alternating thin pinstripe & wide chevron-arrow damask column.
            let mut col = base_yellow;
            let mut h = 0.5;
            if col_idx % 2 == 0 {
                // Fine vertical ribbing
                let rib = (su * 6.0 * TAU).sin() * 0.5 + 0.5;
                col = mix3(stripe_yellow, base_yellow, 0.35 + 0.65 * rib);
                h += rib * 0.08;
            } else {
                // Classic iconic vertical chevron/arrowhead motif
                let sv = (v * 14.0).fract();
                let dist_center = (su - 0.5).abs();
                let chev = (sv - (0.5 - dist_center) * 1.15).abs();
                let chev_band = (1.0 - smoothstep(0.04, 0.13, chev))
                    * (1.0 - smoothstep(0.28, 0.42, dist_center));
                let dot_line = 1.0 - smoothstep(0.03, 0.08, dist_center);
                let dot_v = (v * 14.0 * TAU).cos() * 0.5 + 0.5;
                let motif = clamp01(chev_band * 0.72 + dot_line * dot_v * 0.45);
                col = mix3(col, accent_cream, motif * 0.55);
                // Slight border pin-stripes flanking chevron band
                let edge = 1.0 - smoothstep(0.02, 0.07, dist_center.min((0.5 - dist_center).abs()));
                let border = 1.0 - smoothstep(0.0, 0.06, (su - 0.08).abs().min((su - 0.92).abs()));
                col = mix3(col, stripe_yellow, border * 0.65);
                let _ = edge;
                h += motif * 0.14 - border * 0.05;
            }

            // Paper roll seam every 1/4 width
            let seam_d = (u * 4.0).fract();
            let seam = 1.0 - smoothstep(0.0, 0.012, seam_d.min(1.0 - seam_d));
            col = mix3(col, [0.46, 0.39, 0.17], seam * 0.42);
            h -= seam * 0.16;

            // Paper fiber & aged yellowing blotches
            let fiber = tile_fbm(u, v, 32, 3, 11);
            let blotch = tile_fbm(u, v, 6, 4, 29);
            col = mix3(col, [0.58, 0.49, 0.21], smoothstep(0.55, 0.88, blotch) * 0.35);
            let grain = (fiber - 0.5) * 0.07;
            col = [col[0] + grain, col[1] + grain * 0.9, col[2] + grain * 0.5];
            h += (fiber - 0.5) * 0.08;

            // Irregular water stain creeping up from floor
            let stain_noise = tile_fbm(u, v, 10, 4, 43);
            let damp_mask = clamp01(bottom_damp * (0.45 + 0.95 * stain_noise));
            let tide_line = smoothstep(0.28, 0.36, damp_mask) * (1.0 - smoothstep(0.36, 0.46, damp_mask));
            col = mix3(col, stain_brown, damp_mask * 0.62 + tide_line * 0.22);
            col = mix3(col, [0.35, 0.30, 0.15], top_shadow);

            let rough = clamp01(0.84 - damp_mask * 0.26 + (fiber - 0.5) * 0.08);
            let ao = clamp01(1.0 - seam * 0.42 - damp_mask * 0.22 - top_shadow * 0.4);
            let wet = clamp01(damp_mask * 0.7);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, wet);
        }
    }
    let normal = build_normals(size, &heights, 2.8, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Damp olive-mustard commercial loop-pile carpet with irregular dark wet patches.
fn gen_l0_carpet(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let dry_a = [0.56, 0.48, 0.24];
    let dry_b = [0.42, 0.36, 0.18];
    let damp_col = [0.22, 0.19, 0.10];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            // Commercial loop-pile weave tuned to avoid moire shimmering at grazing angles
            let wx = (u * 38.0 * TAU).sin() * 0.5 + 0.5;
            let wy = (v * 38.0 * TAU).cos() * 0.5 + 0.5;
            let weave = wx * 0.52 + wy * 0.48;
            let micro = hash2(x as i32, y as i32, 701);
            let tuft = tile_fbm(u, v, 18, 3, 733);
            let broad = tile_fbm(u, v, 4, 4, 757);
            let damp_n = tile_fbm(u, v, 5, 4, 787);
            let wet = smoothstep(0.54, 0.78, damp_n);

            let mut col = mix3(dry_b, dry_a, weave * 0.38 + tuft * 0.62);
            // Faint office traffic darkening & speckling
            col = mix3(col, [0.34, 0.29, 0.15], smoothstep(0.42, 0.75, broad) * 0.35);
            let speck = (micro - 0.5) * 0.06;
            col = [col[0] + speck, col[1] + speck * 0.85, col[2] + speck * 0.55];
            // Damp wet patches darken strongly and drop roughness smoothly
            col = mix3(col, damp_col, wet * 0.68);

            let h = weave * 0.18 + tuft * 0.58 + micro * 0.24;
            let rough = clamp01(mix(0.92, 0.28, wet) + (tuft - 0.5) * 0.08);
            let ao = clamp01(0.80 + weave * 0.12 + tuft * 0.10 - wet * 0.14);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, wet * 0.8);
        }
    }
    let normal = build_normals(size, &heights, 2.5, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// 2x2 Acoustic drop-ceiling tiles with fissured mineral texture, metallic T-bar seams,
/// and subtle brown water-leak stains.
fn gen_l0_ceiling(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let ty = (v * 2.0).floor() as i32;
        let fv = (v * 2.0).fract();
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let tx = (u * 2.0).floor() as i32;
            let fu = (u * 2.0).fract();

            let edge_d = fu.min(1.0 - fu).min(fv.min(1.0 - fv));
            let is_tbar = 1.0 - smoothstep(0.022, 0.036, edge_d);
            let recess = (1.0 - smoothstep(0.036, 0.056, edge_d)) * (1.0 - is_tbar);

            let tile_tint = (hash2(tx, ty, 303) - 0.5) * 0.08;
            let fine = tile_fbm(u, v, 48, 3, 311);
            let fissures = smoothstep(0.64, 0.78, tile_fbm(u * 1.0, v * 2.0, 18, 3, 337));
            let pore = if hash2(x as i32, y as i32, 353) > 0.94 { 1.0 } else { 0.0 };

            let mut col = [
                0.76 + tile_tint - fissures * 0.14 - pore * 0.18,
                0.73 + tile_tint - fissures * 0.15 - pore * 0.18,
                0.57 + tile_tint * 0.7 - fissures * 0.12 - pore * 0.15,
            ];
            let grain = (fine - 0.5) * 0.06;
            col = [col[0] + grain, col[1] + grain, col[2] + grain * 0.8];

            // Water leak stain ring on panel (1,0)
            let dx = fu - 0.62;
            let dy = fv - 0.36;
            let r = (dx * dx + dy * dy).sqrt();
            let ring_n = tile_fbm(u, v, 10, 3, 379);
            let stain_mask = if tx == 1 && ty == 0 {
                let d = r + (ring_n - 0.5) * 0.12;
                let inner = 1.0 - smoothstep(0.18, 0.32, d);
                let ring = smoothstep(0.16, 0.25, d) * (1.0 - smoothstep(0.25, 0.34, d));
                clamp01(inner * 0.45 + ring * 0.65)
            } else {
                0.0
            };
            col = mix3(col, [0.46, 0.38, 0.21], stain_mask * 0.65);

            // Metallic T-bar frame
            let tbar_col = [0.56, 0.55, 0.48];
            col = mix3(col, tbar_col, is_tbar);
            col = mix3(col, [0.30, 0.28, 0.22], recess * 0.55);

            let h = mix(0.60 - fissures * 0.14 - pore * 0.18 + (fine - 0.5) * 0.04, 0.80, is_tbar)
                - recess * 0.22;
            let rough = mix(clamp01(0.92 - stain_mask * 0.2), 0.36, is_tbar);
            let metal = is_tbar * 0.72;
            let ao = clamp01(1.0 - recess * 0.50 - fissures * 0.24 - pore * 0.30 - stain_mask * 0.15);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, metal, ao, stain_mask * 0.35);
        }
    }
    let normal = build_normals(size, &heights, 2.2, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 1 brutalist poured concrete walls with formwork tie-rod holes, panel seams, and water streaks.
fn gen_l1_concrete(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let damp_b = (1.0 - smoothstep(0.0, 0.35, v)).powf(1.4);
        let seam_h = 1.0 - smoothstep(0.0, 0.012, (v * 2.0).fract().min(1.0 - (v * 2.0).fract()));
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let fu = (u * 2.0).fract();
            let fv = (v * 2.0).fract();
            let seam_v = 1.0 - smoothstep(0.0, 0.012, fu.min(1.0 - fu));
            let seam = seam_h.max(seam_v);

            let macro_n = tile_fbm(u, v, 5, 4, 401);
            let micro_n = tile_fbm(u, v, 36, 3, 419);
            let streak = tile_fbm(u * 4.0, v * 0.35, 16, 3, 439);
            let drip = smoothstep(0.58, 0.85, streak) * (0.35 + 0.65 * (1.0 - v));

            let mut col = mix3([0.36, 0.39, 0.40], [0.54, 0.56, 0.55], macro_n);
            let g = (micro_n - 0.5) * 0.09;
            col = [col[0] + g, col[1] + g, col[2] + g];
            col = mix3(col, [0.22, 0.24, 0.25], drip * 0.45 + damp_b * 0.42);
            col = mix3(col, [0.18, 0.19, 0.20], seam * 0.62);

            // Tie-rod formwork holes (4 per panel)
            let mut hole_mask = 0.0f32;
            let mut rust_drip = 0.0f32;
            for &hx in &[0.22f32, 0.78] {
                for &hy in &[0.26f32, 0.74] {
                    let dx = fu - hx;
                    let dy = fv - hy;
                    let d = (dx * dx + dy * dy).sqrt();
                    hole_mask = hole_mask.max(1.0 - smoothstep(0.022, 0.036, d));
                    if dy < 0.0 && dx.abs() < 0.03 {
                        rust_drip = rust_drip.max((1.0 - smoothstep(0.0, 0.028, dx.abs())) * (1.0 - smoothstep(0.0, 0.28, -dy)) * 0.65);
                    }
                }
            }
            col = mix3(col, [0.30, 0.20, 0.12], rust_drip * 0.72);
            col = mix3(col, [0.11, 0.12, 0.13], hole_mask);

            // Subtle lower warning scuff shadow right above baseboard plinth
            let plinth_shadow = 1.0 - smoothstep(0.0, 0.11, v);
            col = mix3(col, [0.14, 0.15, 0.16], plinth_shadow * 0.48);

            let h = 0.55 + (micro_n - 0.5) * 0.24 + (macro_n - 0.5) * 0.12 - seam * 0.28 - hole_mask * 0.45;
            let wet = clamp01(damp_b * 0.7 + drip * 0.55);
            let rough = clamp01(mix(0.88, 0.30, wet) + (micro_n - 0.5) * 0.1);
            let ao = clamp01(1.0 - seam * 0.45 - hole_mask * 0.75 - plinth_shadow * 0.25);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, wet);
        }
    }
            let normal = build_normals(size, &heights, 3.0, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 1 dark garage concrete floor with expansion cuts and wet glossy puddles.
fn gen_l1_floor(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let seam_y = 1.0 - smoothstep(0.0, 0.010, v.min(1.0 - v));
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let seam_x = 1.0 - smoothstep(0.0, 0.010, u.min(1.0 - u));
            let seam = seam_x.max(seam_y);

            let macro_n = tile_fbm(u, v, 4, 4, 503);
            let micro_n = tile_fbm(u, v, 40, 3, 521);
            let wet = smoothstep(0.54, 0.72, tile_fbm(u, v, 3, 4, 547));

            let mut col = mix3([0.26, 0.28, 0.29], [0.40, 0.42, 0.43], macro_n);
            let g = (micro_n - 0.5) * 0.07;
            col = [col[0] + g, col[1] + g, col[2] + g];
            // Oil & tire grime sheen
            let scuff = smoothstep(0.66, 0.85, tile_fbm(u * 2.0, v * 0.5, 6, 3, 563));
            col = mix3(col, [0.15, 0.16, 0.17], scuff * 0.42 + wet * 0.44 + seam * 0.52);

            let h = 0.5 + (micro_n - 0.5) * 0.10 * (1.0 - wet * 0.8) - seam * 0.26;
            let rough = clamp01(mix(0.76, 0.11, wet) + (micro_n - 0.5) * 0.06);
            let ao = clamp01(1.0 - seam * 0.55);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, wet);
        }
    }
    let normal = build_normals(size, &heights, 2.8, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 2 dark riveted industrial steel panels with heavy vertical rust drips.
fn gen_l2_steel(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let fy = (v * 2.0).fract();
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let fx = (u * 2.0).fract();
            let seam_d = fx.min(1.0 - fx).min(fy.min(1.0 - fy));
            let seam = 1.0 - smoothstep(0.0, 0.022, seam_d);

            // Rivets along panel border
            let mut rivet = 0.0f32;
            let near_vx = fx < 0.065 || fx > 0.935;
            let near_hy = fy < 0.065 || fy > 0.935;
            if near_vx {
                let rx = if fx < 0.5 { fx - 0.04 } else { fx - 0.96 };
                let ry = ((fy * 8.0).fract() - 0.5) / 8.0;
                rivet = rivet.max(1.0 - smoothstep(0.011, 0.020, (rx * rx + ry * ry).sqrt()));
            }
            if near_hy {
                let ry = if fy < 0.5 { fy - 0.04 } else { fy - 0.96 };
                let rx = ((fx * 8.0).fract() - 0.5) / 8.0;
                rivet = rivet.max(1.0 - smoothstep(0.011, 0.020, (rx * rx + ry * ry).sqrt()));
            }

            let brush = tile_fbm(u * 2.0, v * 0.5, 20, 3, 601);
            let rust_base = tile_fbm(u, v, 7, 4, 617);
            let rust_drip = tile_fbm(u * 3.0, v * 0.35, 14, 3, 641);
            let rust = clamp01(smoothstep(0.50, 0.78, rust_base * 0.65 + rust_drip * 0.55) + (1.0 - v) * 0.25);

            let steel = mix3([0.23, 0.20, 0.19], [0.34, 0.30, 0.27], brush);
            let rust_col = mix3([0.39, 0.16, 0.07], [0.58, 0.26, 0.10], rust_drip);
            let mut col = mix3(steel, rust_col, rust * 0.78);
            col = mix3(col, [0.42, 0.35, 0.29], rivet * 0.55);
            col = mix3(col, [0.07, 0.06, 0.06], seam * 0.75);

            // Soot darkening near floor and ceiling
            let grime = ((1.0 - smoothstep(0.0, 0.18, v)) + smoothstep(0.84, 1.0, v)) * 0.42;
            col = mix3(col, [0.08, 0.06, 0.05], clamp01(grime));

            let h = 0.5 + (brush - 0.5) * 0.08 + rust * 0.06 + rivet * 0.34 - seam * 0.30;
            let rough = clamp01(mix(0.42, 0.86, rust) + (brush - 0.5) * 0.08);
            let metal = clamp01(mix(0.82, 0.14, rust));
            let ao = clamp01(1.0 - seam * 0.65 - grime * 0.32);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, metal, ao, 0.20 * (1.0 - rust));
        }
    }
    let normal = build_normals(size, &heights, 4.2, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 2 industrial slotted metal grate & diamond-plate catwalk floor.
fn gen_l2_grate(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let gx = (u * 8.0).fract();
            let gy = (v * 8.0).fract();
            let major = (u.min(1.0 - u).min(v.min(1.0 - v)) < 0.045) as u8 as f32;
            let cross = ((u - 0.5).abs() < 0.032 || (v - 0.5).abs() < 0.032) as u8 as f32;
            let bar_x = 1.0 - smoothstep(0.16, 0.24, gx.min(1.0 - gx));
            let bar_y = 1.0 - smoothstep(0.12, 0.20, gy.min(1.0 - gy));
            let metal_mask = clamp01(bar_x.max(bar_y).max(major).max(cross));

            // Diamond tread on main cross-frame bars
            let diag_a = ((u + v) * 28.0).fract() - 0.5;
            let diag_b = ((u - v) * 28.0).fract() - 0.5;
            let tread = ((1.0 - smoothstep(0.08, 0.16, diag_a.abs()))
                * (1.0 - smoothstep(0.20, 0.35, diag_b.abs())))
                * major.max(cross);

            let rust = smoothstep(0.56, 0.85, tile_fbm(u, v, 8, 3, 811));
            let wear = tile_fbm(u, v, 24, 3, 829);

            let metal_col = mix3([0.26, 0.24, 0.22], [0.46, 0.40, 0.34], wear);
            let rusted = mix3(metal_col, [0.46, 0.21, 0.10], rust * 0.65);
            let void_col = [0.03, 0.025, 0.022];
            let col = mix3(void_col, rusted, metal_mask);

            let h = mix(0.02, 0.72 + tread * 0.20 + (wear - 0.5) * 0.04, metal_mask);
            let rough = mix(0.95, clamp01(mix(0.32, 0.80, rust)), metal_mask);
            let metal = mix(0.0, clamp01(mix(0.88, 0.2, rust)), metal_mask);
            let ao = mix(0.08, 0.92, metal_mask);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, metal, ao, 0.28 * metal_mask);
        }
    }
    let normal = build_normals(size, &heights, 5.2, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Poolrooms crisp glossy square ceramic tiles (8x8 grid per texture repeat) with subtle
/// bevels and clean recessed grey-teal grout lines.
fn gen_pool_tile(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let tiles = 8.0f32;
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let ty = (v * tiles).floor() as i32;
        let fv = (v * tiles).fract();
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let tx = (u * tiles).floor() as i32;
            let fu = (u * tiles).fract();

            let edge = fu.min(1.0 - fu).min(fv.min(1.0 - fv));
            let grout = 1.0 - smoothstep(0.025, 0.050, edge);
            let bevel = smoothstep(0.042, 0.095, edge);

            // Subtle per-tile color shift (authentic dreamy ivory/pale-aqua ceramic look)
            let rnd = hash2(tx, ty, 907);
            let glaze_n = tile_fbm(u, v, 16, 3, 929);
            let base_tile = [
                0.85 + (rnd - 0.5) * 0.045 + (glaze_n - 0.5) * 0.015,
                0.92 + (rnd - 0.5) * 0.035 + (glaze_n - 0.5) * 0.015,
                0.92 + (rnd - 0.5) * 0.028 + (glaze_n - 0.5) * 0.015,
            ];
            let grout_col = [0.50, 0.60, 0.62];
            let col = mix3(base_tile, grout_col, grout);

            // Crisp flat ceramic faces with subtle bevels (no wavy pillar distortion!)
            let warp = ((fu * std::f32::consts::PI).sin() * (fv * std::f32::consts::PI).sin()) * 0.014
                + (glaze_n - 0.5) * 0.012;
            let h = mix(0.84 + warp + (bevel - 1.0) * 0.16, 0.28, grout);
            let rough = mix(0.11 + (rnd * 0.05), 0.86, grout);
            let ao = mix(0.98, 0.56, grout);
            let wet = (1.0 - grout) * 0.68;

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.04 * (1.0 - grout), ao, wet);
        }
    }
    let normal = build_normals(size, &heights, 3.0, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Dark scuffed walnut/brown office baseboard wood molding.
fn gen_wood_baseboard(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let bevel_lip = smoothstep(0.76, 0.88, v) * (1.0 - smoothstep(0.92, 1.0, v));
        let scuff_b = 1.0 - smoothstep(0.0, 0.22, v);
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let grain = tile_fbm(u * 0.5, v * 5.0, 12, 3, 1009);
            let fine = tile_fbm(u, v * 12.0, 16, 2, 1021);
            let mut col = mix3([0.19, 0.12, 0.07], [0.31, 0.20, 0.11], grain * 0.7 + fine * 0.3);
            col = mix3(col, [0.36, 0.24, 0.14], bevel_lip * 0.35);
            col = mix3(col, [0.11, 0.08, 0.05], scuff_b * 0.45);
            let h = 0.5 + bevel_lip * 0.30 + (grain - 0.5) * 0.12;
            let rough = clamp01(0.54 + scuff_b * 0.25 + (fine - 0.5) * 0.08);
            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, clamp01(1.0 - scuff_b * 0.3), 0.15);
        }
    }
    let normal = build_normals(size, &heights, 4.5, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Worn industrial yellow-and-black diagonal caution hazard stripe band.
fn gen_hazard_stripe(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let border = (v < 0.08 || v > 0.92) as u8 as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let band = ((u + v) * 4.0).fract();
            let is_yellow = smoothstep(0.47, 0.51, band) * (1.0 - smoothstep(0.96, 1.0, band));
            let wear = tile_fbm(u, v, 14, 4, 1103);
            let chip = smoothstep(0.68, 0.80, wear);

            let mut col = mix3([0.11, 0.11, 0.12], [0.88, 0.68, 0.10], is_yellow);
            col = mix3(col, [0.16, 0.16, 0.17], border);
            col = mix3(col, [0.24, 0.24, 0.23], chip * 0.55);

            let h = 0.55 - chip * 0.18 + is_yellow * 0.04;
            let rough = clamp01(mix(0.48, 0.82, chip));
            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.05, clamp01(1.0 - chip * 0.2), 0.12);
        }
    }
    let normal = build_normals(size, &heights, 4.0, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Fluorescent ceiling troffer diffuser with prismatic pattern & 2 glowing internal tubes.
fn gen_light_diffuser(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let t1 = (-((v - 0.30) * 6.5).powi(2)).exp();
        let t2 = (-((v - 0.70) * 6.5).powi(2)).exp();
        let tubes = clamp01(t1 + t2);
        let edge_v = v.min(1.0 - v);
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let edge_u = u.min(1.0 - u);
            let frame = 1.0 - smoothstep(0.03, 0.06, edge_u.min(edge_v));
            let prism = ((u * 40.0 * TAU).sin() * (v * 20.0 * TAU).sin()) * 0.5 + 0.5;
            let dust = smoothstep(0.68, 0.90, tile_fbm(u, v, 8, 3, 1201));

            let mut col = mix3([0.82, 0.80, 0.72], [1.0, 0.99, 0.94], tubes * 0.85);
            col = mix3(col, [0.58, 0.54, 0.44], dust * 0.25);
            col = [col[0] * (0.94 + prism * 0.06), col[1] * (0.94 + prism * 0.06), col[2] * (0.93 + prism * 0.07)];
            col = mix3(col, [0.22, 0.22, 0.21], frame);

            heights[y * size + x] = 0.5 + prism * 0.08 + frame * 0.25;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, mix(0.28, 0.65, frame), frame * 0.7, 1.0 - dust * 0.15, 0.0);
        }
    }
    let normal = build_normals(size, &heights, 3.0, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Slatted pine wood crate / office desk wood material.
fn gen_prop_wood_crate(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let plank_id = (v * 5.0).floor() as i32;
        let fv = (v * 5.0).fract();
        let seam = 1.0 - smoothstep(0.025, 0.055, fv.min(1.0 - fv));
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let shift = hash2(plank_id, 0, 1301);
            let grain = tile_fbm(u * 0.5 + shift, v * 5.0, 14, 3, 1319);
            let knot = tile_fbm(u, v, 8, 3, 1361);
            let base = mix3([0.38, 0.27, 0.16], [0.58, 0.43, 0.27], grain * 0.75 + shift * 0.25);
            let col = mix3(base, [0.16, 0.11, 0.07], seam * 0.8 + smoothstep(0.76, 0.90, knot) * 0.35);

            heights[y * size + x] = 0.55 + (grain - 0.5) * 0.14 - seam * 0.42;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, clamp01(0.76 + (grain - 0.5) * 0.14), 0.0, clamp01(1.0 - seam * 0.6), 0.0);
        }
    }
    let normal = build_normals(size, &heights, 5.2, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Brushed industrial stainless / painted steel for cabinets, elevator doors, vents, and fuse box.
fn gen_prop_metal(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let brush = tile_fbm(u * 0.4, v * 8.0, 16, 3, 1409);
            let smear = tile_fbm(u, v, 6, 3, 1429);
            let c = 0.64 + (brush - 0.5) * 0.12 + (smear - 0.5) * 0.08;
            heights[y * size + x] = 0.5 + (brush - 0.5) * 0.12;
            push_rgba(&mut albedo, c * 0.96, c * 0.98, c, 1.0);
            push_rgba(&mut orm, clamp01(0.32 + (smear - 0.5) * 0.16), 0.85, 0.96, 0.1);
        }
    }
    let normal = build_normals(size, &heights, 3.2, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Oxidized rust/copper industrial piping with seam bands.
fn gen_rust_pipe(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let rust = tile_fbm(u, v, 8, 4, 1511);
            let grime = tile_fbm(u * 2.0, v * 2.0, 16, 3, 1531);
            let base = mix3([0.38, 0.21, 0.12], [0.58, 0.30, 0.14], rust);
            let col = mix3(base, [0.16, 0.14, 0.11], smoothstep(0.58, 0.85, grime) * 0.65);
            heights[y * size + x] = 0.5 + (rust - 0.5) * 0.22;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, clamp01(0.45 + rust * 0.35), clamp01(0.68 - rust * 0.45), 0.9, 0.15);
        }
    }
    let normal = build_normals(size, &heights, 5.0, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Utility solid white texture for untextured colored models (flares, visor, Smiler teeth, etc.).
fn gen_solid_white(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut normal = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    for _ in 0..n {
        push_rgba(&mut albedo, 1.0, 1.0, 1.0, 1.0);
        push_rgba(&mut normal, 0.5, 0.5, 1.0, 1.0);
        push_rgba(&mut orm, 0.5, 0.0, 1.0, 0.0);
    }
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Aged electrical substation running-bond brick masonry with recessed mortar, soot streaks,
/// chipped brick faces, efflorescence salt patches, and strong relief height for parallax.
fn gen_brick_wall(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let rows = 10.0f32;
    let cols = 5.0f32;
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let ry = (v * rows).floor() as i32;
        let fv = (v * rows).fract();
        let row_shift = if ry.rem_euclid(2) == 0 { 0.0 } else { 0.5 };
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let uc = u * cols + row_shift;
            let cx = uc.floor() as i32;
            let fu = uc.fract();

            // Slightly irregular mortar edges for hand-laid aged masonry look
            let edge_n = (tile_fbm(u, v, 24, 2, 1601) - 0.5) * 0.032;
            let mortar_u = fu.min(1.0 - fu) + edge_n * 0.5;
            let mortar_v = fv.min(1.0 - fv) + edge_n;
            let is_brick = smoothstep(0.032, 0.068, mortar_u) * smoothstep(0.060, 0.115, mortar_v);

            let rnd = hash2(cx.rem_euclid(cols as i32), ry.rem_euclid(rows as i32), 1607);
            let rnd2 = hash2(cx.rem_euclid(cols as i32), ry.rem_euclid(rows as i32), 1619);
            let grain = tile_fbm(u, v, 32, 3, 1627);
            let macro_n = tile_fbm(u, v, 5, 3, 1637);
            let streak = tile_fbm(u * 3.0, v * 0.4, 12, 2, 1657);
            let soot = smoothstep(0.58, 0.86, streak) * 0.52;
            let efflo = smoothstep(0.72, 0.90, macro_n) * (1.0 - soot) * 0.30;

            let brick_a = [0.46, 0.25, 0.19];
            let brick_b = [0.33, 0.22, 0.19];
            let brick_c = [0.41, 0.32, 0.28];
            let mut bcol = mix3(brick_b, brick_a, rnd);
            bcol = mix3(bcol, brick_c, rnd2 * 0.48);
            let g = (grain - 0.5) * 0.12;
            bcol = [bcol[0] + g, bcol[1] + g * 0.85, bcol[2] + g * 0.78];
            bcol = mix3(bcol, [0.68, 0.66, 0.63], efflo);
            bcol = mix3(bcol, [0.16, 0.15, 0.14], soot);

            let mortar_col = mix3([0.34, 0.32, 0.29], [0.48, 0.45, 0.41], grain * 0.7 + 0.15);
            let col = mix3(mortar_col, bcol, is_brick);

            let chip = smoothstep(0.72, 0.88, tile_fbm(u, v, 20, 2, 1669)) * 0.14;
            let h = clamp01(mix(0.18 + grain * 0.08, 0.76 + (rnd - 0.5) * 0.12 + (grain - 0.5) * 0.14 - chip, is_brick));
            let wet = clamp01(soot * 0.55 + (1.0 - is_brick) * 0.25);
            let rough = clamp01(mix(0.95, 0.84 - soot * 0.22 + (grain - 0.5) * 0.10, is_brick));
            let ao = clamp01(mix(0.45, 0.98 - soot * 0.18, is_brick));

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, wet);
        }
    }
    let normal = build_normals(size, &heights, 5.2, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Clean corporate paneled drywall with fine orange-peel stipple, vertical taped seam joints,
/// and subtle satin paint variation. High-value neutral base tints cleanly for L4/L52/L188/The End.
fn gen_drywall_office(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let col_id = (u * 2.0).floor() as i32;
            let fu = (u * 2.0).fract();
            let seam_d = fu.min(1.0 - fu);
            let seam_groove = 1.0 - smoothstep(0.0, 0.012, seam_d);
            let seam_tape = 1.0 - smoothstep(0.0, 0.032, seam_d);

            let stipple = tile_fbm(u, v, 48, 2, 1709);
            let roller = tile_fbm(u * 0.6, v * 2.0, 12, 2, 1721);
            let macro_n = tile_fbm(u, v, 4, 3, 1733);
            let panel_shift = (hash2(col_id, 0, 1741) - 0.5) * 0.025;

            let base = 0.87 + panel_shift + (macro_n - 0.5) * 0.045 + (stipple - 0.5) * 0.035 + (roller - 0.5) * 0.022;
            let mut col = [base, base * 0.995, base * 0.985];
            col = mix3(col, [0.73, 0.72, 0.70], seam_groove * 0.45);
            // Subtle light scuff specks
            let scuff = smoothstep(0.79, 0.92, tile_fbm(u, v, 14, 2, 1753));
            col = mix3(col, [0.68, 0.67, 0.65], scuff * 0.18);

            let h = clamp01(0.55 + (stipple - 0.5) * 0.14 + (roller - 0.5) * 0.06 + seam_tape * 0.06 - seam_groove * 0.22);
            let rough = clamp01(0.70 + (stipple - 0.5) * 0.10 - seam_tape * 0.05);
            let ao = clamp01(1.0 - seam_groove * 0.28 - scuff * 0.08);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, 0.05);
        }
    }
    let normal = build_normals(size, &heights, 2.0, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Opulent Art Deco burgundy-mahogany & gilded antique-gold scalloped damask wallpaper for Level 5 Hotel.
fn gen_hotel_wallpaper(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let velvet_dark = [0.30, 0.075, 0.085];
    let velvet_mid = [0.43, 0.115, 0.12];
    let gold_col = [0.80, 0.64, 0.27];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let sx = u * 4.0;
            let sy = v * 4.0;
            let row = sy.floor() as i32;
            let fu = (sx + if row.rem_euclid(2) == 0 { 0.0 } else { 0.5 }).fract() - 0.5;
            let fv = sy.fract();

            // Art Deco layered scalloped fan & vertical sun-rays
            let r = (fu * fu * 1.15 + fv * fv).sqrt();
            let ang = fu.atan2(fv + 0.001);
            let arc1 = 1.0 - smoothstep(0.015, 0.038, (r - 0.44).abs());
            let arc2 = 1.0 - smoothstep(0.012, 0.032, (r - 0.30).abs());
            let arc3 = 1.0 - smoothstep(0.010, 0.026, (r - 0.17).abs());
            let rays = (1.0 - smoothstep(0.05, 0.13, (ang * 7.0).sin().abs()))
                * smoothstep(0.14, 0.20, r)
                * (1.0 - smoothstep(0.41, 0.46, r));
            let center_gem = 1.0 - smoothstep(0.04, 0.08, fu.abs() + (fv - 0.08).abs());
            let gold_mask = clamp01(arc1.max(arc2 * 0.85).max(arc3 * 0.75).max(rays * 0.65).max(center_gem * 0.85));

            // Fine embossed silk-flock diamond weave in the burgundy background
            let silk = ((u * 40.0 + v * 40.0) * TAU).sin() * ((u * 40.0 - v * 40.0) * TAU).sin();
            let fiber = tile_fbm(u, v, 24, 2, 1801);
            let age = tile_fbm(u, v, 6, 3, 1811);
            let seam_d = (u * 2.0).fract();
            let seam = 1.0 - smoothstep(0.0, 0.010, seam_d.min(1.0 - seam_d));

            let mut col = mix3(velvet_dark, velvet_mid, 0.35 + silk * 0.14 + age * 0.45);
            col = mix3(col, gold_col, gold_mask * (0.78 + (fiber - 0.5) * 0.16));
            col = mix3(col, [0.18, 0.05, 0.05], seam * 0.50);

            let h = clamp01(0.42 + silk * 0.03 + gold_mask * 0.30 + (fiber - 0.5) * 0.06 - seam * 0.18);
            let rough = clamp01(mix(0.86, 0.30, gold_mask) + (fiber - 0.5) * 0.08);
            let metal = gold_mask * 0.76;
            let ao = clamp01(1.0 - seam * 0.45 - (1.0 - gold_mask) * 0.10);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, metal, ao, 0.06);
        }
    }
    let normal = build_normals(size, &heights, 3.2, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Plush woven dark crimson hotel carpet with golden diamond-trellis & rosette medallion motif.
/// Can be hue-shifted cleanly to royal astral blue (Level 906) via Shader u_tint_override!
fn gen_red_carpet(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let crimson_a = [0.56, 0.095, 0.115];
    let crimson_b = [0.36, 0.055, 0.075];
    let motif_gold = [0.82, 0.62, 0.28];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let gu = (u * 4.0).fract() - 0.5;
            let gv = (v * 4.0).fract() - 0.5;
            let diamond = gu.abs() + gv.abs();
            let trellis = 1.0 - smoothstep(0.018, 0.042, (diamond - 0.48).abs());
            let inner_d = 1.0 - smoothstep(0.014, 0.036, (diamond - 0.24).abs());
            let rosette_r = (gu * gu + gv * gv).sqrt();
            let petal = (gu.atan2(gv) * 4.0).cos() * 0.035;
            let rosette = (1.0 - smoothstep(0.08, 0.125, rosette_r + petal))
                * smoothstep(0.028, 0.048, rosette_r);
            let corner_dot = 1.0 - smoothstep(0.035, 0.065, ((gu.abs() - 0.5).powi(2) + (gv.abs() - 0.5).powi(2)).sqrt());
            let gold_m = clamp01(trellis * 0.92 + inner_d * 0.48 + rosette * 0.85 + corner_dot * 0.72);

            let wx = (u * 44.0 * TAU).sin() * 0.5 + 0.5;
            let wy = (v * 44.0 * TAU).cos() * 0.5 + 0.5;
            let tuft = tile_fbm(u, v, 20, 2, 1901);
            let wear = tile_fbm(u, v, 5, 3, 1913);
            let micro = hash2(x as i32, y as i32, 1931);

            let mut col = mix3(crimson_b, crimson_a, 0.35 + tuft * 0.45 + (wx * wy) * 0.20);
            col = mix3(col, motif_gold, gold_m * 0.76);
            col = mix3(col, [0.22, 0.04, 0.05], smoothstep(0.55, 0.88, wear) * 0.28);
            let speck = (micro - 0.5) * 0.05;
            col = [col[0] + speck, col[1] + speck * 0.7, col[2] + speck * 0.6];

            let h = clamp01(0.45 + tuft * 0.25 + (wx + wy) * 0.08 + gold_m * 0.18 + (micro - 0.5) * 0.10);
            let rough = clamp01(0.92 - gold_m * 0.24 + (tuft - 0.5) * 0.08);
            let ao = clamp01(0.78 + tuft * 0.14 + gold_m * 0.08);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, gold_m * 0.22, ao, 0.04);
        }
    }
    let normal = build_normals(size, &heights, 2.8, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Jagged wet limestone/basalt strata with horizontal sedimentary ledges, fractures, and damp sheen
/// for Level 8 Cave Systems (high relief neutral stone tints cleanly across dark caves & forest bark).
fn gen_dark_cave_rock(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let warp = tile_fbm(u, v, 4, 3, 2003);
            let strata_v = (v * 6.0 + warp * 1.45) * TAU;
            let strata = strata_v.sin() * 0.5 + 0.5;
            let rough_rock = tile_fbm(u, v, 10, 3, 2017);
            let detail = tile_fbm(u, v, 28, 2, 2029);
            let crack_n = (tile_fbm(u + warp * 0.12, v, 8, 3, 2039) - 0.5).abs();
            let crack = 1.0 - smoothstep(0.015, 0.055, crack_n);
            let damp = smoothstep(0.52, 0.80, tile_fbm(u * 2.0, v * 0.5, 6, 3, 2053));

            let mut col = mix3([0.36, 0.35, 0.34], [0.64, 0.62, 0.59], strata * 0.48 + rough_rock * 0.52);
            let g = (detail - 0.5) * 0.12;
            col = [col[0] + g, col[1] + g, col[2] + g];
            // Mineral glint fleck
            let fleck = if hash2(x as i32, y as i32, 2069) > 0.992 { 0.22 } else { 0.0 };
            col = [col[0] + fleck, col[1] + fleck, col[2] + fleck * 1.1];
            col = mix3(col, [0.16, 0.15, 0.15], crack * 0.72 + damp * 0.30);

            let h = clamp01(0.28 + strata * 0.32 + rough_rock * 0.24 + detail * 0.16 - crack * 0.42);
            let wet = clamp01(damp * 0.80 + crack * 0.45);
            let rough = clamp01(mix(0.88, 0.24, wet) + (detail - 0.5) * 0.10 - fleck * 2.0);
            let ao = clamp01(1.0 - crack * 0.62 - (1.0 - strata) * 0.20);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.02 + fleck * 1.5, ao, wet);
        }
    }
    let normal = build_normals(size, &heights, 5.6, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Cracked wet dark asphalt with aggregate mineral specks, tar-sealed meandering cracks,
/// tire-track polish variation, and glossy rainwater patches for Levels 9, 11, and 69.
fn gen_asphalt_road(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let agg = hash2(x as i32, y as i32, 2111);
            let med = tile_fbm(u, v, 24, 2, 2129);
            let macro_n = tile_fbm(u, v, 5, 3, 2141);
            let puddle = smoothstep(0.56, 0.75, tile_fbm(u, v, 3, 3, 2153));
            let crack_d = (tile_fbm(u, v, 6, 3, 2161) - 0.5).abs();
            let crack = 1.0 - smoothstep(0.008, 0.024, crack_d);
            // Faint weathered aggregate sparkles
            let speck = if agg > 0.94 { 0.16 } else { (agg - 0.5) * 0.07 };

            let mut col = mix3([0.28, 0.29, 0.31], [0.44, 0.45, 0.48], med * 0.55 + macro_n * 0.45);
            col = [col[0] + speck, col[1] + speck, col[2] + speck * 1.05];
            // Tar crack seams & wet rainwater darkening
            col = mix3(col, [0.10, 0.11, 0.12], crack * 0.75);
            col = mix3(col, [0.18, 0.20, 0.23], puddle * 0.50);

            let h = clamp01(0.52 + (med - 0.5) * 0.22 * (1.0 - puddle * 0.75) + (agg - 0.5) * 0.14 * (1.0 - puddle * 0.85) - crack * 0.36);
            let wet = clamp01(puddle * 0.92 + crack * 0.25);
            let rough = clamp01(mix(0.84, 0.09, puddle) + (med - 0.5) * 0.08 - crack * 0.15);
            let ao = clamp01(1.0 - crack * 0.52 - (1.0 - med) * 0.10);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, wet);
        }
    }
    let normal = build_normals(size, &heights, 3.8, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Lush windswept blade-textured organic grass ground. Neutral-bright luminance tints cleanly into
/// L10 golden wheatfield, L14 crimson dew-forest, L94 vibrant toy-town meadow, and L97 dark sea moss!
fn gen_grass_field(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let wind = tile_fbm(u, v, 5, 3, 2203);
            let tuft_a = tile_fbm(u + wind * 0.06, v * 2.5, 18, 2, 2213);
            let tuft_b = tile_fbm(u * 2.4, v + wind * 0.06, 22, 2, 2221);
            let blades = clamp01(tuft_a * 0.55 + tuft_b * 0.45);
            let soil = smoothstep(0.65, 0.85, 1.0 - wind) * 0.35;
            let micro = hash2(x as i32, y as i32, 2237);

            // Bright neutral-organic grass so level tint_rgb controls wheat/emerald/crimson faithfully
            let mut col = mix3([0.52, 0.58, 0.46], [0.92, 0.96, 0.84], blades * 0.85 + (micro - 0.5) * 0.14);
            col = mix3(col, [0.46, 0.40, 0.32], soil);
            // Tiny pale seed/clover tips
            let tip = smoothstep(0.76, 0.93, blades * wind + micro * 0.18);
            col = mix3(col, [1.0, 0.99, 0.90], tip * 0.35);

            let h = clamp01(0.26 + blades * 0.58 + (micro - 0.5) * 0.16 - soil * 0.16);
            let rough = clamp01(0.86 - tip * 0.16 + (micro - 0.5) * 0.08);
            let ao = clamp01(0.62 + blades * 0.34 - soil * 0.12);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, 0.12);
        }
    }
    let normal = build_normals(size, &heights, 4.0, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Warm weathered hardwood / pier dock planks with staggered seams, flowing annual grain,
/// knot rings, iron nail heads, and subtle damp varnish variation for L7, L10, L18, and L906.
fn gen_wood_planks(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let rows = 6.0f32;
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let ry = (v * rows).floor() as i32;
        let fv = (v * rows).fract();
        let shift = (ry.rem_euclid(3) as f32) * 0.37;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let uc = (u + shift).fract();
            let seam_v = 1.0 - smoothstep(0.014, 0.036, fv.min(1.0 - fv));
            let seam_u = 1.0 - smoothstep(0.004, 0.014, uc.min(1.0 - uc));
            let seam = seam_v.max(seam_u);

            let plank_r = hash2(ry.rem_euclid(rows as i32), 0, 2309);
            let grain_warp = tile_fbm(u * 0.7 + plank_r, v * 4.5, 10, 2, 2311);
            let ring = ((fv * 11.0 + grain_warp * 3.8 + plank_r * 5.0) * TAU).sin() * 0.5 + 0.5;
            let fiber = tile_fbm(u * 0.5 + plank_r, v * 12.0, 16, 2, 2333);
            let knot = smoothstep(0.80, 0.94, tile_fbm(u + plank_r, v * 2.0, 8, 2, 2347));

            // Two iron nails near each butt joint
            let near_end = (uc - 0.025).abs().min((uc - 0.975).abs());
            let near_side = (fv - 0.25).abs().min((fv - 0.75).abs());
            let nail = 1.0 - smoothstep(0.009, 0.018, (near_end * near_end * 4.0 + near_side * near_side).sqrt());

            let dark = [0.46, 0.36, 0.26];
            let light = [0.76, 0.62, 0.46];
            let mut col = mix3(dark, light, ring * 0.42 + fiber * 0.38 + plank_r * 0.20);
            col = mix3(col, [0.24, 0.17, 0.12], knot * 0.55 + seam * 0.78);
            col = mix3(col, [0.22, 0.23, 0.25], nail * 0.85);

            let h = clamp01(0.62 + (ring - 0.5) * 0.10 + (fiber - 0.5) * 0.08 - seam * 0.46 - nail * 0.14);
            let rough = clamp01(mix(0.60 + (fiber - 0.5) * 0.12, 0.40, nail));
            let metal = nail * 0.82;
            let ao = clamp01(1.0 - seam * 0.62 - knot * 0.22);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, metal, ao, 0.18 * (1.0 - seam));
        }
    }
    let normal = build_normals(size, &heights, 4.4, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Speckled school/hospital/courtyard waxed VCT linoleum checkerboard tile (4x4 per repeat)
/// with terrazzo mineral flecks, fine beveled seams, and subtle satin floor-wax gloss.
fn gen_linoleum_check(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let tiles = 4.0f32;
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let ty = (v * tiles).floor() as i32;
        let fv = (v * tiles).fract();
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let tx = (u * tiles).floor() as i32;
            let fu = (u * tiles).fract();

            let edge = fu.min(1.0 - fu).min(fv.min(1.0 - fv));
            let seam = 1.0 - smoothstep(0.012, 0.026, edge);
            let checker = ((tx + ty).rem_euclid(2)) as f32;
            let rnd = hash2(tx, ty, 2411);
            let fleck_h = hash2((x / 2) as i32, (y / 2) as i32, 2423);
            let fleck_m = if fleck_h > 0.88 { 1.0 } else if fleck_h < 0.08 { -1.0 } else { 0.0 };
            let scuff = smoothstep(0.68, 0.88, tile_fbm(u, v, 7, 3, 2437));

            let base_v = mix(0.88, 0.72, checker) + (rnd - 0.5) * 0.04;
            let mut col = [base_v, base_v * 0.995, base_v * 0.985];
            if fleck_m > 0.5 {
                col = mix3(col, [0.95, 0.94, 0.92], 0.55);
            } else if fleck_m < -0.5 {
                col = mix3(col, [0.46, 0.45, 0.44], 0.45);
            }
            col = mix3(col, [0.48, 0.47, 0.45], scuff * 0.20 + seam * 0.62);

            let h = clamp01(mix(0.76 + (rnd - 0.5) * 0.02, 0.36, seam));
            let rough = clamp01(mix(0.24 + scuff * 0.22, 0.80, seam));
            let ao = clamp01(mix(0.98, 0.62, seam));
            let wet = (1.0 - seam) * (0.42 - scuff * 0.25).max(0.0);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, wet);
        }
    }
    let normal = build_normals(size, &heights, 2.8, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Iconic retro 90s cosmic black-indigo arcade carpet with vibrant magenta, electric cyan,
/// violet & golden geometric squiggles, starbursts, triangles, and confetti specks for Level 3999!
fn gen_arcade_carpet(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let base_a = [0.06, 0.04, 0.13];
    let base_b = [0.11, 0.07, 0.22];
    let magenta = [0.98, 0.18, 0.66];
    let cyan = [0.12, 0.94, 0.98];
    let purple = [0.58, 0.24, 0.98];
    let gold = [1.0, 0.84, 0.22];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let tuft = tile_fbm(u, v, 24, 2, 2503);
            let micro = hash2(x as i32, y as i32, 2521);
            let mut col = mix3(base_a, base_b, tuft * 0.85 + micro * 0.15);
            let mut motif = 0.0f32;

            // Grid of retro geometric icons (4x4 cell repeat)
            let cx = (u * 4.0).floor() as i32;
            let cy = (v * 4.0).floor() as i32;
            let fu = (u * 4.0).fract() - 0.5;
            let fv = (v * 4.0).fract() - 0.5;
            let cell_kind = (cx * 3 + cy * 7).rem_euclid(4);
            let rot = hash2(cx, cy, 2539) * TAU;
            let rc = rot.cos();
            let rs = rot.sin();
            let pu = fu * rc - fv * rs;
            let pv = fu * rs + fv * rc;

            match cell_kind {
                0 => {
                    // Neon zigzag squiggle
                    let s = 1.0 - smoothstep(0.032, 0.056, (pv - (pu * 15.0).sin() * 0.085).abs());
                    let m = s * (1.0 - smoothstep(0.24, 0.30, pu.abs()));
                    col = mix3(col, magenta, m);
                    motif = motif.max(m);
                }
                1 => {
                    // Crisp hollow electric cyan triangle + inner glow ring
                    let qx = pu.abs();
                    let qy = pv + 0.06;
                    let side_d = (qx * 0.866 + qy * 0.5 - 0.145).abs();
                    let base_d = (qy + 0.145).abs();
                    let tri_outline = (1.0 - smoothstep(0.024, 0.048, side_d))
                        * (1.0 - smoothstep(0.24, 0.28, (qy - 0.04).abs()))
                        * (1.0 - smoothstep(0.24, 0.29, qx));
                    let base_line = (1.0 - smoothstep(0.024, 0.048, base_d))
                        * (1.0 - smoothstep(0.21, 0.26, qx));
                    let m = tri_outline.max(base_line);
                    col = mix3(col, cyan, m);
                    motif = motif.max(m);
                }
                2 => {
                    // Purple starburst diamond
                    let star = (pu.abs().sqrt() + pv.abs().sqrt()) - 0.42;
                    let m = 1.0 - smoothstep(0.0, 0.08, star.abs());
                    col = mix3(col, purple, m);
                    motif = motif.max(m);
                }
                _ => {
                    // Golden retro cross/plus & orbiting dots
                    let bar1 = (1.0 - smoothstep(0.028, 0.050, pu.abs())) * (1.0 - smoothstep(0.14, 0.19, pv.abs()));
                    let bar2 = (1.0 - smoothstep(0.028, 0.050, pv.abs())) * (1.0 - smoothstep(0.14, 0.19, pu.abs()));
                    let m = bar1.max(bar2);
                    col = mix3(col, gold, m);
                    motif = motif.max(m);
                }
            }

            // Scattered tiny colorful confetti stars between major motifs
            let su = (u * 12.0).floor() as i32;
            let sv = (v * 12.0).floor() as i32;
            let sfu = (u * 12.0).fract() - 0.5;
            let sfv = (v * 12.0).fract() - 0.5;
            let sr = hash2(su, sv, 2557);
            if sr > 0.72 {
                let d = (sfu * sfu + sfv * sfv).sqrt();
                let dot = 1.0 - smoothstep(0.09, 0.15, d);
                let dc = if sr > 0.92 { gold } else if sr > 0.85 { cyan } else { magenta };
                col = mix3(col, dc, dot * 0.92);
                motif = motif.max(dot * 0.7);
            }

            let h = clamp01(0.42 + tuft * 0.28 + motif * 0.14 + (micro - 0.5) * 0.14);
            let rough = clamp01(0.92 - motif * 0.12 + (tuft - 0.5) * 0.06);
            let ao = clamp01(0.84 + motif * 0.14 + (tuft - 0.5) * 0.08);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, 0.0);
        }
    }
    let normal = build_normals(size, &heights, 2.6, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Cheerful yet unsettling pastel-yellow & coral striped birthday party room wallpaper for Level Fun =).
fn gen_fun_wallpaper(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let yellow = [0.97, 0.86, 0.34];
    let coral = [0.93, 0.45, 0.44];
    let cream = [0.99, 0.94, 0.78];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let stripe_id = (u * 8.0).floor() as i32;
            let su = (u * 8.0).fract();
            let is_coral = stripe_id.rem_euclid(2) == 0;
            let edge = 1.0 - smoothstep(0.0, 0.045, su.min(1.0 - su));

            let mut col = if is_coral { coral } else { yellow };
            // Delicate cream pinstripe flanking every broad stripe
            col = mix3(col, cream, edge * 0.88);

            // Subtle cheerful diamond/polka-dot row inside yellow stripes
            if !is_coral {
                let dv = (v * 6.0).fract() - 0.5;
                let du = su - 0.5;
                let dot = 1.0 - smoothstep(0.09, 0.14, (du * du * 0.65 + dv * dv).sqrt());
                col = mix3(col, [0.96, 0.98, 0.99], dot * 0.42);
            }

            // Painted plaster micro-grain & subtle aged scuff smudges
            let grain = tile_fbm(u, v, 32, 2, 2609);
            let age = smoothstep(0.66, 0.88, tile_fbm(u, v, 6, 3, 2621));
            col = [
                col[0] + (grain - 0.5) * 0.04,
                col[1] + (grain - 0.5) * 0.04,
                col[2] + (grain - 0.5) * 0.04,
            ];
            col = mix3(col, [0.46, 0.32, 0.24], age * 0.22);

            let h = clamp01(0.50 + edge * 0.08 + (grain - 0.5) * 0.12);
            let rough = clamp01(0.76 + (grain - 0.5) * 0.08);
            let ao = clamp01(1.0 - edge * 0.14 - age * 0.12);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, 0.05);
        }
    }
    let normal = build_normals(size, &heights, 2.4, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 18 (Memories · Daycare): nostalgic faded pastel beadboard wainscoting,
/// painted star/block frieze border, and warm cream upper plaster with faded clouds & stars.
fn gen_daycare_pastel(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let pastel_cols: [[f32; 3]; 4] = [
        [0.68, 0.84, 0.92], // baby sky blue
        [0.95, 0.89, 0.64], // butter yellow
        [0.72, 0.88, 0.78], // sage mint
        [0.93, 0.76, 0.79], // blush pink
    ];
    let cream = [0.93, 0.89, 0.81];
    let rail_col = [0.89, 0.85, 0.76];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let top_dust = smoothstep(0.86, 1.0, v) * 0.22;
        let bot_scuff = (1.0 - smoothstep(0.0, 0.14, v)) * 0.20;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let fiber = tile_fbm(u, v, 32, 2, 2707);
            let age = tile_fbm(u, v, 6, 3, 2719);

            let mut col = cream;
            let mut h = 0.52 + (fiber - 0.5) * 0.06;
            let mut rough = 0.78;
            let mut ao = 1.0f32;

            if v < 0.38 {
                // Pastel painted vertical beadboard wainscoting
                let plank_id = (u * 8.0).floor() as i32;
                let pu = (u * 8.0).fract();
                let groove = 1.0 - smoothstep(0.0, 0.048, pu.min(1.0 - pu));
                let wood_g = tile_fbm(u * 0.7, v * 5.0, 12, 2, 2729);
                let pcol = pastel_cols[plank_id.rem_euclid(4) as usize];
                col = mix3(pcol, [pcol[0] * 0.88, pcol[1] * 0.88, pcol[2] * 0.88], (wood_g - 0.5) * 0.4 + 0.2);
                col = mix3(col, [0.44, 0.40, 0.36], groove * 0.46);
                h = 0.58 - groove * 0.30 + (wood_g - 0.5) * 0.06;
                rough = 0.56 + groove * 0.20;
                ao = 1.0 - groove * 0.38;
            } else if v < 0.49 {
                // Cheerful chair-rail & pastel star/block frieze wallpaper band
                let rail_bot = 1.0 - smoothstep(0.0, 0.018, (v - 0.38).abs());
                let rail_top = 1.0 - smoothstep(0.0, 0.015, (v - 0.49).abs());
                let cell_id = (u * 6.0).floor() as i32;
                let fu = (u * 6.0).fract() - 0.5;
                let fv = (v - 0.435) / 0.05;
                let bcol = pastel_cols[(cell_id + 1).rem_euclid(4) as usize];
                col = mix3(rail_col, [0.96, 0.94, 0.88], 0.55);
                if cell_id.rem_euclid(2) == 0 {
                    // Rounded pastel toy block
                    let bx = (fu.abs() - 0.20).max(0.0);
                    let by = (fv.abs() - 0.56).max(0.0);
                    let blk = 1.0 - smoothstep(0.04, 0.08, (bx * bx + by * by).sqrt());
                    col = mix3(col, bcol, blk * 0.86);
                    h = 0.62 + blk * 0.10;
                } else {
                    // Cute 5-point-ish painted star
                    let ang = fv.atan2(fu + 1e-4);
                    let r = (fu * fu * 1.4 + fv * fv * 0.35).sqrt();
                    let star_r = 0.22 + 0.08 * (ang * 5.0).cos();
                    let star = 1.0 - smoothstep(star_r - 0.04, star_r + 0.02, r);
                    col = mix3(col, bcol, star * 0.90);
                    h = 0.62 + star * 0.08;
                }
                col = mix3(col, [0.76, 0.72, 0.66], (rail_bot + rail_top).clamp(0.0, 1.0) * 0.45);
                h += rail_bot * 0.28 + rail_top * 0.20;
                rough = 0.52;
                ao = 1.0 - (1.0 - smoothstep(0.38, 0.405, v)) * 0.20;
            } else {
                // Upper warm cream wallpaper with faded clouds & tiny stars
                let cx = (u * 2.0).floor() as i32;
                let cu = (u * 2.0).fract() - 0.5;
                let cv = (v - 0.73) * 2.6;
                let shift = if cx % 2 == 0 { -0.10 } else { 0.10 };
                let c1 = ((cu + 0.14).powi(2) + (cv - shift).powi(2)).sqrt();
                let c2 = ((cu).powi(2) + (cv - shift - 0.11).powi(2)).sqrt();
                let c3 = ((cu - 0.15).powi(2) + (cv - shift).powi(2)).sqrt();
                let cloud = 1.0 - smoothstep(0.11, 0.16, c1.min(c2 * 0.92).min(c3));
                col = mix3(col, [0.80, 0.88, 0.94], cloud * 0.55);
                // Scattered delicate faded gold/blush stars
                let su = (u * 6.0).fract() - 0.5;
                let sv = ((v - 0.49) * 4.0).fract() - 0.5;
                let sr = hash2((u * 6.0).floor() as i32, ((v - 0.49) * 4.0).floor() as i32, 2741);
                if sr > 0.45 {
                    let sd = (su * su + sv * sv).sqrt();
                    let cross = su.abs().min(sv.abs()) * 2.2 + sd * 0.65;
                    let star = 1.0 - smoothstep(0.08, 0.15, cross);
                    let sc = if sr > 0.75 { pastel_cols[1] } else { pastel_cols[3] };
                    col = mix3(col, sc, star * 0.75);
                }
                let seam_d = (u * 4.0).fract();
                let seam = 1.0 - smoothstep(0.0, 0.010, seam_d.min(1.0 - seam_d));
                col = mix3(col, [0.68, 0.62, 0.54], seam * 0.35);
                h -= seam * 0.10;
            }

            // Soft nostalgic aging & faint crayon/smudge marks
            col = mix3(col, [0.62, 0.55, 0.46], smoothstep(0.62, 0.90, age) * 0.18 + top_dust + bot_scuff);
            let g = (fiber - 0.5) * 0.035;
            col = [col[0] + g, col[1] + g, col[2] + g * 0.9];

            heights[y * size + x] = clamp01(h);
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, clamp01(rough + (fiber - 0.5) * 0.08), 0.0, clamp01(ao - top_dust * 0.2), bot_scuff * 0.25);
        }
    }
    let normal = build_normals(size, &heights, 3.0, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level ! (Run For Your Life!): clinical cracked glossy white-grey subway wall tiles
/// with dark grimy grout, hairline fractures, and blood-tinted damp smears creeping upward.
fn gen_hospital_tile(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let cols = 4.0f32;
    let rows = 8.0f32;
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let ry = (v * rows).floor() as i32;
        let fv = (v * rows).fract();
        let shift = if ry.rem_euclid(2) == 0 { 0.0 } else { 0.5 };
        let low_blood = (1.0 - smoothstep(0.0, 0.46, v)).powf(1.3);
        let top_grime = smoothstep(0.76, 1.0, v) * 0.45;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let uc = u * cols + shift;
            let cx = uc.floor() as i32;
            let fu = uc.fract();

            let edge_u = fu.min(1.0 - fu);
            let edge_v = fv.min(1.0 - fv);
            let is_tile = smoothstep(0.020, 0.042, edge_u) * smoothstep(0.036, 0.072, edge_v);
            let bevel = smoothstep(0.042, 0.095, edge_u) * smoothstep(0.072, 0.14, edge_v);

            let rnd = hash2(cx.rem_euclid(cols as i32), ry.rem_euclid(rows as i32), 2801);
            let glaze = tile_fbm(u, v, 14, 3, 2819);
            let crack_n = (tile_fbm(u + rnd * 0.4, v, 10, 3, 2833) - 0.5).abs();
            let crack = if rnd > 0.62 {
                (1.0 - smoothstep(0.005, 0.016, crack_n)) * is_tile
            } else {
                0.0
            };

            let tile_base = [
                0.78 + (rnd - 0.5) * 0.07 + (glaze - 0.5) * 0.05,
                0.77 + (rnd - 0.5) * 0.06 + (glaze - 0.5) * 0.04,
                0.74 + (rnd - 0.5) * 0.06 + (glaze - 0.5) * 0.04,
            ];
            let grout_col = [0.22, 0.18, 0.17];
            let mut col = mix3(grout_col, tile_base, is_tile);
            col = mix3(col, [0.14, 0.09, 0.09], crack * 0.85);

            // Blood-tinted rust/crimson drip smears & damp grime
            let drip = tile_fbm(u * 4.5, v * 0.42, 12, 3, 2851);
            let smear = tile_fbm(u, v, 7, 4, 2861);
            let blood_mask = clamp01(low_blood * (0.40 + drip * 0.85) + smoothstep(0.70, 0.88, smear) * 0.42);
            let blood_col = mix3([0.36, 0.045, 0.045], [0.56, 0.075, 0.065], drip);
            col = mix3(col, blood_col, blood_mask * 0.72);
            col = mix3(col, [0.26, 0.18, 0.16], top_grime * (0.5 + smear * 0.5));

            let h = clamp01(mix(0.20, 0.80 + (bevel - 1.0) * 0.14 - crack * 0.34, is_tile));
            let wet = clamp01((is_tile * 0.55 + blood_mask * 0.45) * (1.0 - crack * 0.6));
            let rough = clamp01(mix(0.92, 0.18 + (1.0 - bevel) * 0.14 + crack * 0.55, is_tile) - blood_mask * 0.06);
            let ao = clamp01(mix(0.45, 0.96 - crack * 0.50, is_tile) - top_grime * 0.25);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.02, ao, wet);
        }
    }
    let normal = build_normals(size, &heights, 4.0, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 9 (Darkened Suburbs): weathered nocturnal horizontal clapboard house siding
/// with deep lap-shadow relief, peeling muted blue-grey paint, and damp algae streaks.
fn gen_suburb_siding(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let courses = 24.0f32;
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let cy = (v * courses).floor() as i32;
        let fv = (v * courses).fract();
        let algae_b = (1.0 - smoothstep(0.0, 0.34, v)).powf(1.35);
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let row_shift = hash2(cy, 0, 2903);
            // Overlapping clapboard cross-slope & sharp shadow lip at bottom edge (fv = 0)
            let lap_lip = 1.0 - smoothstep(0.0, 0.14, fv);
            let plank_seam = 1.0 - smoothstep(0.0, 0.012, (u + row_shift).fract().min(1.0 - (u + row_shift).fract()));
            let corner_trim = 1.0 - smoothstep(0.025, 0.042, u.min(1.0 - u));

            let wood_g = tile_fbm(u * 0.6 + row_shift, v * courses * 0.5, 16, 2, 2917);
            let peel = smoothstep(0.70, 0.86, tile_fbm(u, v, 10, 3, 2927));
            let algae_n = tile_fbm(u * 3.0, v * 0.5, 10, 3, 2939);
            let algae = clamp01(algae_b * (0.35 + algae_n * 0.90) + lap_lip * smoothstep(0.58, 0.86, algae_n) * 0.45);

            let paint_a = [0.44, 0.48, 0.53];
            let paint_b = [0.35, 0.38, 0.43];
            let mut col = mix3(paint_b, paint_a, row_shift * 0.35 + wood_g * 0.45 + fv * 0.20);
            col = mix3(col, [0.24, 0.21, 0.19], peel * 0.55);
            col = mix3(col, [0.16, 0.24, 0.17], algae * 0.62);
            col = mix3(col, [0.14, 0.16, 0.19], lap_lip * 0.68 + plank_seam * 0.45);
            // Vertical pale corner fascia board
            col = mix3(col, [0.58, 0.60, 0.62], corner_trim * 0.90);

            let slope_h = 0.72 - fv * 0.34;
            let h = clamp01(mix(slope_h + (wood_g - 0.5) * 0.06 - peel * 0.08 - lap_lip * 0.28, 0.88, corner_trim));
            let wet = clamp01(algae * 0.72 + lap_lip * 0.25);
            let rough = clamp01(mix(0.76, 0.34, wet) + peel * 0.14);
            let ao = clamp01(1.0 - lap_lip * 0.58 - plank_seam * 0.35 - corner_trim * 0.06);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, wet);
        }
    }
    let normal = build_normals(size, &heights, 5.0, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 10 (Bumper Crop · Wheatfield): golden directional flattened wheat/straw field
/// ground texture with furrow ridges, directional stalks, and sunlit chaff tips.
fn gen_wheat_ground(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            // Broad parallel harvest furrow ridges running along Z/V
            let furrow = ((u * 4.0 * TAU).cos() * 0.5 + 0.5).powf(0.82);
            let wind = tile_fbm(u, v, 4, 3, 3001);
            // Directional flattened straw stalks angled slightly with wind
            let stalk_a = tile_fbm((u * 14.0 + wind * 0.25).fract(), v * 2.4, 18, 2, 3011);
            let stalk_b = tile_fbm((u * 20.0 - wind * 0.18).fract(), (v * 3.0 + u * 0.5).fract(), 16, 2, 3023);
            let straw = clamp01(stalk_a * 0.56 + stalk_b * 0.44);
            let chaff = smoothstep(0.68, 0.88, straw * (0.45 + furrow * 0.70));
            let micro = hash2(x as i32, y as i32, 3037);

            let soil_col = [0.34, 0.25, 0.13];
            let straw_mid = [0.76, 0.58, 0.22];
            let straw_gold = [0.95, 0.80, 0.36];
            let mut col = mix3(soil_col, straw_mid, clamp01(furrow * 0.72 + straw * 0.42));
            col = mix3(col, straw_gold, clamp01(chaff * 0.85 + smoothstep(0.62, 0.92, straw) * furrow * 0.38));
            let speck = (micro - 0.5) * 0.06;
            col = [col[0] + speck, col[1] + speck * 0.85, col[2] + speck * 0.45];

            let h = clamp01(0.18 + furrow * 0.38 + straw * 0.36 + (micro - 0.5) * 0.08);
            let rough = clamp01(0.90 - chaff * 0.22 + (micro - 0.5) * 0.06);
            let ao = clamp01(0.50 + furrow * 0.34 + straw * 0.16);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, 0.04);
        }
    }
    let normal = build_normals(size, &heights, 4.4, true);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 906 (The Cygnus Archive): ornate carved Victorian dark mahogany bookshelves
/// filled with gold-banded leather tomes, lower raised-panel cabinets, and brass inlay trim.
fn gen_archive_mahogany(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let spine_palette: [[f32; 3]; 7] = [
        [0.44, 0.11, 0.12], // oxblood
        [0.12, 0.26, 0.17], // forest green
        [0.12, 0.18, 0.38], // astral navy
        [0.52, 0.34, 0.14], // saddle ochre
        [0.34, 0.14, 0.28], // plum
        [0.24, 0.15, 0.11], // espresso
        [0.62, 0.54, 0.38], // aged vellum
    ];
    let mahog_dark = [0.18, 0.095, 0.06];
    let mahog_light = [0.34, 0.17, 0.10];
    let brass = [0.84, 0.67, 0.28];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let bay = (u * 2.0).floor() as i32;
            let bu = (u * 2.0).fract();
            let grain = tile_fbm(u * 0.8, v * 4.5, 14, 2, 3109);
            let mut col = mix3(mahog_dark, mahog_light, grain);
            let mut h = 0.68 + (grain - 0.5) * 0.06;
            let mut rough = 0.42;
            let mut metal = 0.0f32;
            let mut ao = 0.94f32;

            let pilaster = bu < 0.08 || bu > 0.92;
            let brass_inlay = (bu - 0.05).abs() < 0.011 || (bu - 0.95).abs() < 0.011;

            if v < 0.24 {
                // Carved Victorian raised-panel wainscot cabinet
                let px = bu;
                let py = v / 0.24;
                let outer_r = px > 0.12 && px < 0.88 && py > 0.16 && py < 0.86;
                let inner_r = px > 0.20 && px < 0.80 && py > 0.28 && py < 0.74;
                let bevel = outer_r && !inner_r;
                if bevel {
                    col = mix3(col, [0.10, 0.05, 0.03], 0.55);
                    h = 0.50;
                    ao = 0.66;
                } else if inner_r {
                    col = mix3(mahog_dark, [0.40, 0.21, 0.12], grain * 0.85);
                    h = 0.78;
                }
                let rail_lip = (v - 0.23).abs() < 0.016;
                if rail_lip {
                    col = brass;
                    metal = 0.86;
                    rough = 0.24;
                    h = 0.88;
                }
            } else if v >= 0.89 {
                // Ornate mahogany crown frieze + antique brass molding
                let band = (v - 0.91).abs() < 0.014 || (v - 0.97).abs() < 0.012;
                if band {
                    col = brass;
                    metal = 0.85;
                    rough = 0.26;
                    h = 0.90;
                } else {
                    col = mix3(mahog_dark, mahog_light, 0.45 + ((u * 24.0 * TAU).sin() * 0.5 + 0.5) * 0.3);
                    h = 0.82;
                }
            } else if !pilaster {
                // 6 shelves filled with varied leather-bound books
                let sv_all = (v - 0.24) / 0.65;
                let shelf_id = (sv_all * 6.0).floor() as i32;
                let sv = (sv_all * 6.0).fract();
                if sv < 0.13 {
                    // Mahogany shelf lip + brass edge pin
                    let lip_gold = (sv - 0.095).abs() < 0.016;
                    if lip_gold {
                        col = brass;
                        metal = 0.82;
                        rough = 0.28;
                    } else {
                        col = mix3(mahog_dark, mahog_light, grain * 0.65);
                    }
                    h = 0.76;
                    ao = 0.90;
                } else {
                    // Books row sitting between bu = 0.08..0.92
                    let inner_u = (bu - 0.08) / 0.84;
                    let slot_f = inner_u * 14.0;
                    let book_id = slot_f.floor() as i32;
                    let bfu = slot_f.fract();
                    let seed_h = hash2(book_id + bay * 31, shelf_id, 3121);
                    let book_top = 0.66 + seed_h * 0.30;
                    if sv > book_top || seed_h < 0.08 {
                        // Recessed shadowed bookshelf back panel
                        col = [0.06, 0.035, 0.025];
                        h = 0.14;
                        ao = 0.26;
                        rough = 0.90;
                    } else {
                        let gap = 1.0 - smoothstep(0.0, 0.10, bfu.min(1.0 - bfu));
                        let pal = spine_palette[hash2(book_id, shelf_id + bay * 13, 3137).mul_add(7.0, 0.0) as usize % 7];
                        let rounded = (bfu * std::f32::consts::PI).sin();
                        col = mix3([pal[0] * 0.65, pal[1] * 0.65, pal[2] * 0.65], pal, rounded * 0.85);
                        // Gold-leaf embossed spine bands
                        let rel_y = (sv - 0.13) / (book_top - 0.13).max(0.1);
                        let gold_band = ((rel_y - 0.18).abs() < 0.035 || (rel_y - 0.82).abs() < 0.035 || (seed_h > 0.52 && (rel_y - 0.50).abs() < 0.04))
                            && gap < 0.5;
                        if gold_band {
                            col = mix3(col, brass, 0.85);
                            metal = 0.72;
                            rough = 0.30;
                        } else {
                            rough = 0.66;
                        }
                        col = mix3(col, [0.05, 0.03, 0.02], gap * 0.78);
                        h = 0.38 + rounded * 0.22 - gap * 0.24;
                        ao = 0.72 + rounded * 0.24 - gap * 0.36;
                    }
                }
            } else {
                // Carved fluted mahogany pilaster with vertical brass inlay
                let flute = (bu * 40.0 * TAU).cos() * 0.5 + 0.5;
                col = mix3(mahog_dark, mahog_light, 0.35 + flute * 0.45);
                h = 0.80 + flute * 0.10;
                if brass_inlay && v >= 0.24 && v < 0.89 {
                    col = brass;
                    metal = 0.86;
                    rough = 0.22;
                    h = 0.90;
                }
            }

            heights[y * size + x] = clamp01(h);
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, clamp01(rough), metal, clamp01(ao), 0.06);
        }
    }
    let normal = build_normals(size, &heights, 4.6, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 3999 (The True Ending · Arcade): retro 80s dark purple/cyan geometric
/// acoustic grid paneling with recessed anodized diamond tiles & neon trim channels.
fn gen_arcade_wall(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let panel_dark = [0.09, 0.06, 0.19];
    let panel_mid = [0.16, 0.10, 0.32];
    let cyan = [0.14, 0.92, 0.98];
    let magenta = [0.98, 0.20, 0.74];
    let violet = [0.54, 0.24, 0.96];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let micro = tile_fbm(u, v, 28, 2, 3203);

            let mut col = mix3(panel_dark, panel_mid, micro * 0.45 + (1.0 - (v - 0.5).abs() * 1.4).max(0.0) * 0.35);
            let mut h = 0.52 + (micro - 0.5) * 0.04;
            let mut rough = 0.78;
            let mut metal = 0.10f32;
            let ao: f32;

            // Acoustic recessed grid channels (4x4)
            let gu = (u * 4.0).fract();
            let gv = (v * 4.0).fract();
            let edge_g = gu.min(1.0 - gu).min(gv.min(1.0 - gv));
            let grid_line = 1.0 - smoothstep(0.015, 0.036, edge_g);
            let bevel = 1.0 - smoothstep(0.036, 0.075, edge_g);

            // Subtle retro diagonal diamond weave inside panels
            let du = (gu - 0.5).abs();
            let dv = (gv - 0.5).abs();
            let diamond_line = 1.0 - smoothstep(0.012, 0.030, (du + dv - 0.34).abs());
            col = mix3(col, violet, diamond_line * 0.58);
            col = mix3(col, cyan, grid_line * 0.85);
            col = mix3(col, [0.22, 0.13, 0.42], bevel * (1.0 - grid_line) * 0.45);
            h = h + grid_line * 0.24 - bevel * 0.10 + diamond_line * 0.08;
            metal = metal.max(grid_line * 0.65);
            rough = mix(rough, 0.20, grid_line * 0.85 + diamond_line * 0.45);
            ao = 1.0 - bevel * 0.22;

            // Upper & lower horizontal neon trim conduit strips
            let mag_low = 1.0 - smoothstep(0.008, 0.022, (v - 0.12).abs());
            let cyan_low = 1.0 - smoothstep(0.005, 0.014, (v - 0.155).abs());
            let cyan_hi = 1.0 - smoothstep(0.008, 0.022, (v - 0.86).abs());
            let mag_hi = 1.0 - smoothstep(0.005, 0.014, (v - 0.825).abs());

            let mag_band = mag_low.max(mag_hi);
            let cy_band = cyan_low.max(cyan_hi);
            col = mix3(col, magenta, mag_band * 0.96);
            col = mix3(col, cyan, cy_band * 0.96);
            h += (mag_band + cy_band).clamp(0.0, 1.0) * 0.26;
            rough = mix(rough, 0.14, (mag_band + cy_band).clamp(0.0, 1.0));
            metal = metal.max((mag_band + cy_band).clamp(0.0, 1.0) * 0.45);

            heights[y * size + x] = clamp01(h);
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, clamp01(rough), metal, clamp01(ao), 0.12);
        }
    }
    let normal = build_normals(size, &heights, 3.8, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 52 (School Halls): warm 1990s painted concrete cinderblock half-wall with
/// teal-slate enamel dado, crisp locker-band accent stripe, and aged cream upper blocks.
fn gen_school_locker_tile(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let rows = 10.0f32;
    let cols = 4.0f32;
    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let ry = (v * rows).floor() as i32;
        let fv = (v * rows).fract();
        let shift = if ry.rem_euclid(2) == 0 { 0.0 } else { 0.5 };
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let uc = u * cols + shift;
            let cx = uc.floor() as i32;
            let fu = uc.fract();

            let is_block = smoothstep(0.016, 0.036, fu.min(1.0 - fu))
                * smoothstep(0.032, 0.068, fv.min(1.0 - fv));
            let rnd = hash2(cx.rem_euclid(cols as i32), ry.rem_euclid(rows as i32), 3301);
            let pores = tile_fbm(u, v, 36, 3, 3313);
            let scuff = smoothstep(0.68, 0.88, tile_fbm(u, v, 10, 3, 3323));

            let paint_base = if v < 0.44 {
                // Retro teal-slate semi-gloss enamel dado
                [0.25, 0.49, 0.50]
            } else if v < 0.456 || (v >= 0.484 && v < 0.50) {
                // Navy accent pin framing locker stripe
                [0.16, 0.25, 0.34]
            } else if v < 0.484 {
                // Crisp cream locker-band center stripe
                [0.92, 0.89, 0.80]
            } else {
                // Warm aged 90s cream upper cinderblock
                [0.86, 0.83, 0.74]
            };

            let block_shift = (rnd - 0.5) * 0.035 + (pores - 0.5) * 0.05;
            let mut col = [
                paint_base[0] + block_shift,
                paint_base[1] + block_shift,
                paint_base[2] + block_shift * 0.9,
            ];
            let mortar_col = [col[0] * 0.78, col[1] * 0.78, col[2] * 0.78];
            col = mix3(mortar_col, col, is_block);
            // Backpack / shoe scuff darkening near floor & waist line
            let scuff_band = (1.0 - smoothstep(0.0, 0.16, v)) * 0.32
                + (1.0 - smoothstep(0.0, 0.08, (v - 0.44).abs())) * 0.12;
            col = mix3(col, [0.36, 0.34, 0.30], scuff * scuff_band);

            let h = clamp01(mix(0.32, 0.68 + (pores - 0.5) * 0.16, is_block));
            let rough = clamp01(if v < 0.50 { 0.48 } else { 0.70 } + (1.0 - is_block) * 0.20 + (pores - 0.5) * 0.08);
            let ao = clamp01(mix(0.68, 0.98, is_block));

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, if v < 0.44 { 0.18 } else { 0.05 });
        }
    }
    let normal = build_normals(size, &heights, 3.6, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// The End (Level 601 Library): aged ivory stucco library plaster with dusty damp
/// vertical streaks, subtle trowel relief, crazing cracks, and warm oak chair rail.
fn gen_library_stucco(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let top_damp = smoothstep(0.56, 1.0, v).powf(1.3);
        let bot_dust = (1.0 - smoothstep(0.0, 0.18, v)) * 0.25;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let trowel = tile_fbm(u * 2.0, v * 1.4, 14, 3, 3407);
            let stipple = tile_fbm(u, v, 36, 2, 3413);
            let streak = tile_fbm(u * 4.2, v * 0.35, 12, 3, 3433);
            let crack_n = (tile_fbm(u, v, 8, 3, 3449) - 0.5).abs();
            let crack = 1.0 - smoothstep(0.004, 0.012, crack_n);

            let mut col = mix3([0.78, 0.74, 0.65], [0.89, 0.86, 0.77], trowel * 0.6 + stipple * 0.4);
            let damp = clamp01(top_damp * (0.35 + streak * 0.85));
            col = mix3(col, [0.49, 0.45, 0.37], damp * 0.46 + bot_dust);
            col = mix3(col, [0.44, 0.40, 0.34], crack * 0.40);

            let mut h = 0.54 + (trowel - 0.5) * 0.16 + (stipple - 0.5) * 0.10 - crack * 0.20;
            let mut rough = 0.84 - damp * 0.18;
            let mut ao = 1.0 - damp * 0.22 - crack * 0.26;

            // Warm oak wood rail & wainscoting zone
            if v < 0.28 {
                let grain = tile_fbm(u * 0.5, v * 6.0, 14, 2, 3461);
                let panel_s = 1.0 - smoothstep(0.0, 0.02, (u * 2.0).fract().min(1.0 - (u * 2.0).fract()));
                let rail_lip = 1.0 - smoothstep(0.0, 0.020, (v - 0.27).abs());
                let wood = mix3([0.38, 0.26, 0.16], [0.54, 0.39, 0.24], grain);
                col = mix3(wood, [0.22, 0.15, 0.09], panel_s * 0.48);
                col = mix3(col, [0.60, 0.45, 0.29], rail_lip * 0.42);
                h = 0.64 + rail_lip * 0.24 + (grain - 0.5) * 0.06 - panel_s * 0.14;
                rough = 0.52;
                ao = 1.0 - panel_s * 0.30;
            }

            heights[y * size + x] = clamp01(h);
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, clamp01(rough), 0.0, clamp01(ao), damp * 0.32);
        }
    }
    let normal = build_normals(size, &heights, 3.0, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 188 (Courtyard of Windows): iconic brutalist beige concrete hotel facade
/// with 2×3 repeating recessed windows (col centers u=0.25/0.75, row centers v=0.24/0.54/0.82),
/// cross mullions, rain streaks below sills, blind dark glass & eerie dimly lit curtain panes.
fn gen_courtyard_facade(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let win_cols = [0.25f32, 0.75f32];
    let win_rows = [0.24f32, 0.54f32, 0.82f32];
    let half_w = 0.145f32;
    let half_h = 0.092f32;

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let macro_n = tile_fbm(u, v, 6, 3, 3511);
            let micro_n = tile_fbm(u, v, 32, 2, 3527);
            let streak = tile_fbm(u * 6.0, v * 0.4, 10, 3, 3539);
            let seam_h = 1.0 - smoothstep(0.0, 0.008, ((v - 0.09).rem_euclid(0.30)).min(0.30 - (v - 0.09).rem_euclid(0.30)));
            let seam_v = 1.0 - smoothstep(0.0, 0.008, (u * 2.0).fract().min(1.0 - (u * 2.0).fract()));

            let mut col = mix3([0.70, 0.67, 0.62], [0.83, 0.80, 0.75], macro_n * 0.65 + micro_n * 0.35);
            col = mix3(col, [0.54, 0.51, 0.47], seam_h.max(seam_v) * 0.45);
            let mut h = 0.74 + (micro_n - 0.5) * 0.10 - seam_h.max(seam_v) * 0.16;
            let mut rough = 0.84;
            let mut metal = 0.0f32;
            let mut ao = 0.96f32;
            let mut wet = 0.06f32;

            // Rain staining below each concrete sill
            let mut sill_stain = 0.0f32;
            for (ci, &wc) in win_cols.iter().enumerate() {
                for (ri, &wr) in win_rows.iter().enumerate() {
                    let dx = u - wc;
                    let dy = v - wr;
                    if dy < -half_h && dx.abs() < half_w + 0.025 {
                        let d_below = (-half_h - dy) / 0.14;
                        if d_below < 1.0 {
                            sill_stain = sill_stain.max((1.0 - d_below) * (0.45 + streak * 0.65));
                        }
                    }
                    // Projecting outer concrete sill lip
                    if dx.abs() < half_w + 0.032 && dy >= -half_h - 0.024 && dy < -half_h {
                        col = [0.66, 0.63, 0.58];
                        h = 0.94;
                        ao = 0.92;
                    }
                    // Recessed dark charcoal window opening
                    if dx.abs() < half_w && dy.abs() < half_h {
                        let frame_x = dx.abs() > half_w - 0.014;
                        let frame_y = dy.abs() > half_h - 0.012;
                        let mullion = dx.abs() < 0.008 || dy.abs() < 0.007;
                        if frame_x || frame_y || mullion {
                            col = [0.10, 0.11, 0.13];
                            h = 0.42;
                            rough = 0.36;
                            metal = 0.72;
                            ao = 0.64;
                        } else {
                            // Glass panes: mostly eerie blind dark slate/obsidian; subtle curtains/warm dim glow
                            let pane_ref = (1.0 - (dy + half_h) / (half_h * 2.0)) * 0.12;
                            if ci == 1 && ri == 1 && dy > -0.02 {
                                // Faint eerie amber-lit hotel room glow
                                let curtain = ((dx * 48.0 * TAU).sin() * 0.5 + 0.5) * 0.25 + 0.75;
                                col = [0.76 * curtain, 0.58 * curtain, 0.30 * curtain];
                                rough = 0.20;
                            } else if ci == 0 && ri == 2 {
                                // Pale blue-grey closed venetian blinds
                                let slat = ((dy * 90.0 * TAU).sin() * 0.5 + 0.5) * 0.28;
                                col = [0.22 + slat * 0.35, 0.27 + slat * 0.38, 0.34 + slat * 0.40];
                                rough = 0.14;
                            } else {
                                // Unsettling blind obsidian glass reflecting overcast courtyard mist
                                col = [0.055 + pane_ref * 0.7, 0.075 + pane_ref * 0.85, 0.10 + pane_ref];
                                rough = 0.08;
                            }
                            h = 0.16;
                            metal = 0.18;
                            ao = 0.48;
                            wet = 0.90;
                        }
                    }
                }
            }
            if h > 0.60 {
                col = mix3(col, [0.42, 0.40, 0.36], sill_stain * 0.48);
                wet = (wet + sill_stain * 0.25).clamp(0.0, 1.0);
            }

            heights[y * size + x] = clamp01(h);
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, clamp01(rough), metal, clamp01(ao), wet);
        }
    }
    let normal = build_normals(size, &heights, 5.2, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Level 7 (Thalassophobia): drenched dark barnacled coastal slate concrete foundation
/// with horizontal tide marks, pale salt crust, algae grime, and glossy wet spray sheen.
fn gen_ocean_slate(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        let wet_zone = 1.0 - smoothstep(0.24, 0.44, v);
        let algae_zone = 1.0 - smoothstep(0.0, 0.28, v);
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let strata_warp = tile_fbm(u, v, 5, 3, 3607);
            let strata = ((v * 8.0 + strata_warp * 0.9) * TAU).sin() * 0.5 + 0.5;
            let grain = tile_fbm(u, v, 24, 3, 3617);
            let crack_n = (tile_fbm(u + strata_warp * 0.08, v, 8, 3, 3623) - 0.5).abs();
            let crack = 1.0 - smoothstep(0.012, 0.038, crack_n);

            // Salt tide crust right near high-water line
            let tide_y = 0.32 + (strata_warp - 0.5) * 0.06;
            let salt_band = (1.0 - smoothstep(0.0, 0.055, (v - tide_y).abs())) * (0.4 + grain * 0.6);

            let mut col = mix3([0.16, 0.20, 0.24], [0.34, 0.40, 0.45], strata * 0.5 + grain * 0.5);
            col = mix3(col, [0.10, 0.19, 0.15], algae_zone * (0.35 + strata_warp * 0.55));
            col = mix3(col, [0.64, 0.69, 0.72], salt_band * 0.58);
            col = mix3(col, [0.06, 0.08, 0.10], crack * 0.70);

            // Procedural barnacle shell clusters below high tide
            let mut barn = 0.0f32;
            if v < 0.36 {
                let bu = (u * 18.0).floor() as i32;
                let bv = (v * 18.0).floor() as i32;
                let br = hash2(bu, bv, 3643);
                if br > 0.68 {
                    let fu = (u * 18.0).fract() - 0.5;
                    let fv = (v * 18.0).fract() - 0.5;
                    let d = (fu * fu + fv * fv).sqrt();
                    let ring = smoothstep(0.10, 0.20, d) * (1.0 - smoothstep(0.24, 0.34, d));
                    barn = ring;
                    col = mix3(col, [0.66, 0.68, 0.64], ring * 0.85);
                }
            }

            let h = clamp01(0.42 + strata * 0.22 + (grain - 0.5) * 0.14 - crack * 0.36 + barn * 0.32);
            let wet = clamp01(wet_zone * 0.90 + crack * 0.35 + (1.0 - v) * 0.25);
            let rough = clamp01(mix(0.84, 0.18, wet) + salt_band * 0.35 + barn * 0.28);
            let ao = clamp01(1.0 - crack * 0.62 - algae_zone * 0.18);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, wet);
        }
    }
    let normal = build_normals(size, &heights, 5.2, false);
    CpuMaterial::square(size, albedo, normal, orm)
}

/// Crisp 5x7 uppercase bitmap glyphs for genuine legible archival typography on AlmondLabel & NotePaper.
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        '0' => [0b01110, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b01110],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
        ':' => [0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        _ => [0; 7],
    }
}

/// Draw upright text into aRGBA buffer where y=0 is bottom (OpenGL V=0) and y=h-1 is top (V=1).
fn draw_bitmap_text(
    albedo: &mut [u8],
    heights: &mut [f32],
    w: usize,
    h: usize,
    text: &str,
    center_x: usize,
    y_top: usize,
    scale: usize,
    color: [f32; 3],
    alpha: f32,
) {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() || scale == 0 {
        return;
    }
    let adv = 6 * scale;
    let total_w = chars.len() * adv - scale;
    let start_x = center_x.saturating_sub(total_w / 2);
    for (ci, &ch) in chars.iter().enumerate() {
        let rows = glyph_5x7(ch);
        let gx = start_x + ci * adv;
        for (ry, &bits) in rows.iter().enumerate() {
            for rx in 0..5 {
                if (bits & (1 << (4 - rx))) == 0 {
                    continue;
                }
                for sy in 0..scale {
                    let yy = match y_top.checked_sub(ry * scale + sy) {
                        Some(v) if v < h => v,
                        _ => continue,
                    };
                    for sx in 0..scale {
                        let xx = gx + rx * scale + sx;
                        if xx >= w {
                            continue;
                        }
                        let i = (yy * w + xx) * 4;
                        albedo[i] = to_u8(mix(albedo[i] as f32 / 255.0, color[0], alpha));
                        albedo[i + 1] = to_u8(mix(albedo[i + 1] as f32 / 255.0, color[1], alpha));
                        albedo[i + 2] = to_u8(mix(albedo[i + 2] as f32 / 255.0, color[2], alpha));
                        heights[yy * w + xx] = (heights[yy * w + xx] + 0.06 * alpha).clamp(0.0, 1.0);
                    }
                }
            }
        }
    }
}

/// Crisp vintage cream & royal-teal M.E.G. "ALMOND WATER" / "BADEM SUYU" bottle wrap-around label (512×256).
fn gen_almond_label(w: usize, h_sz: usize) -> CpuMaterial {
    let n = w * h_sz;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let cream = [0.93, 0.89, 0.78];
    let teal = [0.06, 0.34, 0.38];
    let teal_deep = [0.04, 0.22, 0.26];
    let gold = [0.76, 0.60, 0.24];
    let ink = [0.10, 0.16, 0.18];

    for y in 0..h_sz {
        let v = (y as f32 + 0.5) / h_sz as f32;
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let fiber = tile_fbm(u * 2.0, v, 24, 2, 3701);
            let stain_n = tile_fbm(u * 2.0, v, 7, 3, 3719);
            let edge_stain = (1.0 - smoothstep(0.0, 0.18, v)).powf(1.6) * smoothstep(0.35, 0.82, stain_n);

            let mut col = mix3(cream, [0.88, 0.83, 0.71], (fiber - 0.5) * 0.5 + 0.25);
            let mut h = 0.52 + (fiber - 0.5) * 0.04;
            let mut rough = 0.44 + (fiber - 0.5) * 0.08;
            let mut metal = 0.0f32;
            let wet = edge_stain * 0.45;

            // Top & bottom royal-teal banner bands + gold double-ruled border
            if !(0.13..=0.87).contains(&v) {
                col = mix3(teal, teal_deep, (v - 0.5).abs() * 0.6);
                rough = 0.34;
            }
            let gold_rule = (v - 0.13).abs() < 0.014
                || (v - 0.165).abs() < 0.008
                || (v - 0.87).abs() < 0.014
                || (v - 0.835).abs() < 0.008;
            if gold_rule {
                col = gold;
                metal = 0.74;
                rough = 0.26;
                h = 0.62;
            }

            // Side vertical divider bars separating front label from side hydration specs
            let div = ((u - 0.26).abs() < 0.005 || (u - 0.74).abs() < 0.005) && (0.18..0.82).contains(&v);
            if div {
                col = teal;
            }

            // Center geometric almond-drop emblem in royal teal & gold oval
            let dx = (u - 0.5) * 2.0; // aspect-corrected
            let dy = v - 0.67;
            let oval = (dx * dx * 18.0 + dy * dy * 48.0).sqrt();
            if (oval - 1.0).abs() < 0.09 {
                col = gold;
                metal = 0.72;
                rough = 0.28;
            } else if oval < 0.91 {
                col = teal_deep;
                // stylized almond/water drop silhouette
                let drop_d = ((dx * 7.2).powi(2) * (1.15 - (dy * 5.0).clamp(-0.6, 0.85)) + (dy * 9.5).powi(2)).sqrt();
                if drop_d < 0.62 {
                    col = [0.95, 0.92, 0.84];
                }
            }

            // Left panel hydration bar gauge lines
            if (0.06..0.20).contains(&u) && (0.28..0.60).contains(&v) {
                let lv = (v - 0.28) / 0.32;
                let bar = (lv * 5.0).fract();
                if bar > 0.25 && bar < 0.75 {
                    let fill_w = 0.06 + 0.14 * (0.45 + 0.55 * (1.0 - (lv - 0.5).abs()));
                    col = if u < fill_w { teal } else { [0.76, 0.72, 0.62] };
                }
            }

            // Right panel vintage lot barcode stripes
            if (0.79..0.94).contains(&u) && (0.22..0.40).contains(&v) {
                let bx = ((u - 0.79) * 180.0).floor() as i32;
                if hash2(bx, 7, 3733) > 0.44 {
                    col = ink;
                }
            }

            // Subtle aged water-stain patina
            col = mix3(col, [0.58, 0.50, 0.34], edge_stain * 0.44);
            let ao = clamp01(1.0 - edge_stain * 0.14);

            heights[y * w + x] = clamp01(h);
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, clamp01(rough), metal, ao, wet.clamp(0.0, 1.0));
        }
    }

    // Crisp upright vintage label typography
    draw_bitmap_text(&mut albedo, &mut heights, w, h_sz, "M.E.G. SUPPLY", w / 2, 240, 2, [0.95, 0.90, 0.74], 0.96);
    draw_bitmap_text(&mut albedo, &mut heights, w, h_sz, "ALMOND WATER", w / 2, 128, 3, teal_deep, 0.96);
    draw_bitmap_text(&mut albedo, &mut heights, w, h_sz, "BADEM SUYU", w / 2, 92, 2, gold, 0.96);
    draw_bitmap_text(&mut albedo, &mut heights, w, h_sz, "500 ML", w / 2, 24, 2, [0.95, 0.90, 0.74], 0.92);

    draw_bitmap_text(&mut albedo, &mut heights, w, h_sz, "WATER", 66, 190, 2, ink, 0.90);
    draw_bitmap_text(&mut albedo, &mut heights, w, h_sz, "SANITY +35", 446, 192, 1, teal_deep, 0.92);
    draw_bitmap_text(&mut albedo, &mut heights, w, h_sz, "LOT 037-B", 446, 152, 1, ink, 0.88);
    draw_bitmap_text(&mut albedo, &mut heights, w, h_sz, "PURE", 446, 128, 2, teal, 0.90);

    let normal = build_normals_wh(w, h_sz, &heights, 2.2, true, false);
    CpuMaterial { size: w as i32, height: h_sz as i32, albedo, normal, orm }
}

/// Typed archival M.E.G. field report note paper with fold creases, faded typewriter lines,
/// angled red CLASSIFIED stamp mark, and realistic coffee ring stain (256×256).
fn gen_note_paper(size: usize) -> CpuMaterial {
    let n = size * size;
    let mut albedo = Vec::with_capacity(n * 4);
    let mut orm = Vec::with_capacity(n * 4);
    let mut heights = vec![0.0f32; n];

    let paper = [0.91, 0.87, 0.77];
    let edge_col = [0.68, 0.61, 0.49];
    let ink = [0.16, 0.15, 0.14];
    let red_ink = [0.68, 0.14, 0.14];

    for y in 0..size {
        let v = (y as f32 + 0.5) / size as f32;
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let fiber = tile_fbm(u, v, 28, 2, 3803);
            let fox = smoothstep(0.66, 0.92, tile_fbm(u, v, 8, 3, 3821));
            let edge_d = u.min(1.0 - u).min(v.min(1.0 - v));
            let edge_age = (1.0 - smoothstep(0.0, 0.14, edge_d)).powf(1.5);

            let mut col = mix3(paper, [0.85, 0.80, 0.69], (fiber - 0.5) * 0.45 + fox * 0.45);
            col = mix3(col, edge_col, edge_age * 0.55);

            // Fold creases dividing sheet into quarters
            let crease_h = 1.0 - smoothstep(0.0, 0.015, (v - 0.50).abs());
            let crease_v = 1.0 - smoothstep(0.0, 0.012, (u - 0.50).abs());
            let crease = crease_h.max(crease_v);
            col = mix3(col, [0.62, 0.57, 0.46], crease * 0.25);

            // Header divider rule
            if ((v - 0.81).abs() < 0.008 || (v - 0.79).abs() < 0.004) && (0.09..0.91).contains(&u) {
                col = mix3(col, ink, 0.82);
            }

            // Realistic typewriter body lines with word-gap rhythm
            for row in 0..10 {
                let ly = 0.72 - row as f32 * 0.056;
                let line_len = 0.48 + hash2(row, 3, 3833) * 0.34;
                if (v - ly).abs() < 0.0085 && u > 0.10 && u < 0.10 + line_len {
                    let word_n = tile_fbm(u * 3.5, row as f32 * 0.23, 8, 1, 3851);
                    let char_n = hash2((u * 120.0) as i32, row, 3863);
                    if word_n > 0.26 && char_n > 0.24 {
                        let fade = 0.45 + char_n * 0.40;
                        col = mix3(col, ink, fade);
                    }
                }
            }

            // Coffee ring stain near lower-left / right corner
            let crx = u - 0.78;
            let cry = v - 0.24;
            let cr = (crx * crx + cry * cry).sqrt();
            let ring_wob = (tile_fbm(u, v, 10, 2, 3877) - 0.5) * 0.016;
            let cd = cr + ring_wob;
            let ring = smoothstep(0.115, 0.128, cd) * (1.0 - smoothstep(0.128, 0.142, cd));
            let ring_in = (1.0 - smoothstep(0.08, 0.13, cd)) * 0.10;
            col = mix3(col, [0.44, 0.28, 0.13], clamp01(ring * 0.56 + ring_in));

            // Angled crimson CLASSIFIED rubber stamp frame + lettering around (u=0.65, v=0.21)
            let ang = 0.22f32;
            let sx = (u - 0.65) * ang.cos() + (v - 0.21) * ang.sin();
            let sy = -(u - 0.65) * ang.sin() + (v - 0.21) * ang.cos();
            let box_edge = ((sx.abs() - 0.22).abs() < 0.011 && sy.abs() < 0.064)
                || ((sy.abs() - 0.058).abs() < 0.010 && sx.abs() < 0.226);
            let mut stamp_text = false;
            if sx.abs() < 0.195 && sy.abs() < 0.036 {
                let word = b"CLASSIFIED";
                let tx = ((sx + 0.195) / 0.39) * (word.len() as f32 * 6.0 - 1.0);
                let ty = ((0.036 - sy) / 0.072) * 7.0;
                let ci = (tx / 6.0).floor() as usize;
                let px = (tx.rem_euclid(6.0)).floor() as usize;
                let py = (ty.floor() as usize).min(6);
                if ci < word.len() && px < 5 {
                    let bits = glyph_5x7(word[ci] as char)[py];
                    stamp_text = (bits & (1 << (4 - px))) != 0;
                }
            }
            if box_edge || stamp_text {
                let ink_worn = smoothstep(0.16, 0.52, fiber);
                col = mix3(col, red_ink, (if stamp_text { 0.84 } else { 0.78 }) * ink_worn);
            }

            let h = clamp01(0.55 + (fiber - 0.5) * 0.08 - crease * 0.20);
            let rough = clamp01(0.88 - ring * 0.14);
            let ao = clamp01(1.0 - crease * 0.22 - edge_age * 0.18);

            heights[y * size + x] = h;
            push_rgba(&mut albedo, col[0], col[1], col[2], 1.0);
            push_rgba(&mut orm, rough, 0.0, ao, ring * 0.22);
        }
    }

    draw_bitmap_text(&mut albedo, &mut heights, size, size, "M.E.G. REPORT", size / 2, 232, 2, ink, 0.90);
    draw_bitmap_text(&mut albedo, &mut heights, size, size, "FILE 037-B", size / 2, 214, 1, [0.32, 0.30, 0.26], 0.85);

    let normal = build_normals_wh(size, size, &heights, 2.0, false, false);
    CpuMaterial::square(size, albedo, normal, orm)
}


