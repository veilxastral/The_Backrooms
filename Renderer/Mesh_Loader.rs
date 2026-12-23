//! Zero-dependency binary `.bmesh` (CC0 baked prop PBR assets) and minimal `.glb` parser/uploader.
//!
//! Uses only `std` + `glow` + `backrooms_core` — zero extra Cargo dependencies.

use crate::chunk_mesh::Vertex;
use crate::entities::{normal_mat3, DrawStyle};
use crate::shaders::SceneUniforms;
use crate::textures::{MaterialId, TextureAtlas};
use backrooms_core::math::Mat4;
use glow::HasContext;
use std::collections::HashMap;

pub const BMSH_MAGIC: &[u8; 4] = b"BMSH";
pub const BMSH_FLAG_ALBEDO: u16 = 0x01;
pub const BMSH_FLAG_NORMAL: u16 = 0x02;
pub const BMSH_FLAG_ORM: u16 = 0x04;
pub const BMSH_FLAG_U32_INDICES: u16 = 0x08;

/// Decoded RGBA8 image ready for GLES 3.0 texture upload.
pub struct DecodedTexture {
    pub width: i32,
    pub height: i32,
    pub rgba: Vec<u8>,
}

/// CPU-side parsed static mesh with optional embedded PBR textures.
pub struct BmeshData {
    pub verts: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub albedo: Option<DecodedTexture>,
    pub normal: Option<DecodedTexture>,
    pub orm: Option<DecodedTexture>,
}

/// GPU-resident static prop mesh with optional embedded PBR albedo/normal/ORM textures.
pub struct GpuPropMesh {
    pub vao: glow::VertexArray,
    pub vbo: glow::Buffer,
    pub ebo: glow::Buffer,
    pub index_count: i32,
    pub albedo_tex: Option<glow::Texture>,
    pub normal_tex: Option<glow::Texture>,
    pub orm_tex: Option<glow::Texture>,
}

impl GpuPropMesh {
    pub unsafe fn upload(gl: &glow::Context, data: &BmeshData) -> Result<Self, String> {
        unsafe {
            let vao = gl.create_vertex_array()?;
            let vbo = gl.create_buffer()?;
            let ebo = gl.create_buffer()?;
            gl.bind_vertex_array(Some(vao));

            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            let vb = std::slice::from_raw_parts(
                data.verts.as_ptr() as *const u8,
                data.verts.len() * std::mem::size_of::<Vertex>(),
            );
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, vb, glow::STATIC_DRAW);

            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
            let ib = std::slice::from_raw_parts(
                data.indices.as_ptr() as *const u8,
                data.indices.len() * std::mem::size_of::<u32>(),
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

            let albedo_tex = match &data.albedo {
                Some(t) => Some(upload_rgba8_mip(gl, t.width, t.height, &t.rgba)?),
                None => None,
            };
            let normal_tex = match &data.normal {
                Some(t) => Some(upload_rgba8_mip(gl, t.width, t.height, &t.rgba)?),
                None => None,
            };
            let orm_tex = match &data.orm {
                Some(t) => Some(upload_rgba8_mip(gl, t.width, t.height, &t.rgba)?),
                None => None,
            };

            Ok(Self {
                vao,
                vbo,
                ebo,
                index_count: data.indices.len() as i32,
                albedo_tex,
                normal_tex,
                orm_tex,
            })
        }
    }

    pub unsafe fn draw(
        &self,
        gl: &glow::Context,
        u: &SceneUniforms,
        atlas: &TextureAtlas,
        model: &Mat4,
        style: DrawStyle,
    ) {
        unsafe {
            // Bind atlas defaults first so any missing embedded map falls back cleanly.
            atlas.bind(gl, style.mat);
            if let Some(tex) = self.albedo_tex {
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            }
            if let Some(tex) = self.normal_tex {
                gl.active_texture(glow::TEXTURE1);
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            }
            if let Some(tex) = self.orm_tex {
                gl.active_texture(glow::TEXTURE2);
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            }
            gl.active_texture(glow::TEXTURE0);

            gl.uniform_matrix_4_f32_slice(u.model.as_ref(), false, &model.0);
            let nm = normal_mat3(model);
            gl.uniform_matrix_3_f32_slice(u.normal_mat.as_ref(), false, &nm);
            gl.uniform_2_f32(u.uv_scale.as_ref(), 1.0, 1.0);
            gl.uniform_2_f32(u.uv_offset.as_ref(), 0.0, 0.0);
            gl.uniform_3_f32(u.tint.as_ref(), style.tint[0], style.tint[1], style.tint[2]);
            gl.uniform_3_f32(
                u.emissive_color.as_ref(),
                style.emissive[0],
                style.emissive[1],
                style.emissive[2],
            );
            gl.uniform_1_f32(u.emissive_strength.as_ref(), style.emissive_strength);
            gl.uniform_1_f32(u.alpha.as_ref(), style.alpha);
            gl.uniform_1_f32(u.use_vertex_color.as_ref(), 0.0);
            gl.uniform_1_f32(u.roughness_override.as_ref(), style.rough);
            gl.uniform_1_f32(u.metalness_override.as_ref(), style.metal);
            gl.uniform_1_f32(u.unlit.as_ref(), if style.unlit { 1.0 } else { 0.0 });
            gl.uniform_1_f32(u.is_pool_tile.as_ref(), 0.0);
            gl.uniform_1_f32(u.is_wet_floor.as_ref(), 0.0);
            let nrm_str = if self.normal_tex.is_some() {
                1.0
            } else if style.mat == MaterialId::SolidWhite {
                0.0
            } else {
                0.85
            };
            gl.uniform_1_f32(u.normal_strength.as_ref(), nrm_str);

            gl.bind_vertex_array(Some(self.vao));
            gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
        }
    }

    pub unsafe fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
            gl.delete_buffer(self.ebo);
            if let Some(t) = self.albedo_tex {
                gl.delete_texture(t);
            }
            if let Some(t) = self.normal_tex {
                gl.delete_texture(t);
            }
            if let Some(t) = self.orm_tex {
                gl.delete_texture(t);
            }
        }
    }
}

/// Curated bank of all 38 verified CC0 1.0 hero prop & sculpted entity meshes embedded via `include_bytes!`.
/// 29 Poly Haven photogrammetry props + 6 Grab3D horror props + 3 decimated sculpted horror entities (~4.82 MiB raw).
pub struct PropAssetBank {
    pub wet_floor_sign: GpuPropMesh,
    pub television: GpuPropMesh,
    pub barrel: GpuPropMesh,
    pub wooden_table: GpuPropMesh,
    pub shelf: GpuPropMesh,
    pub cardboard_box: GpuPropMesh,
    pub wooden_crate: GpuPropMesh,
    pub steel_shelves: GpuPropMesh,
    pub fire_extinguisher: GpuPropMesh,
    pub monobloc_chair: GpuPropMesh,
    pub school_chair: GpuPropMesh,
    pub nightstand: GpuPropMesh,
    pub trash_can: GpuPropMesh,
    pub security_camera: GpuPropMesh,
    pub cassette_player: GpuPropMesh,
    pub vintage_flashlight: GpuPropMesh,
    pub plastic_thermos: GpuPropMesh,
    // Phase 2 — 12 Poly Haven CC0 1.0 photogrammetry props
    pub wheelchair: GpuPropMesh,
    pub power_box: GpuPropMesh,
    pub payphone: GpuPropMesh,
    pub boombox: GpuPropMesh,
    pub portable_generator: GpuPropMesh,
    pub roller_shutter_door: GpuPropMesh,
    pub worn_metal_rack: GpuPropMesh,
    pub industrial_lamp: GpuPropMesh,
    pub wall_clock: GpuPropMesh,
    pub road_barrier: GpuPropMesh,
    pub tool_cart: GpuPropMesh,
    pub megaphone: GpuPropMesh,
    // Phase 2 — 6 Grab3D CC0 1.0 horror props
    pub hospital_gurney: GpuPropMesh,
    pub barricaded_door: GpuPropMesh,
    pub dress_mannequin: GpuPropMesh,
    pub old_camcorder: GpuPropMesh,
    pub porcelain_mask: GpuPropMesh,
    pub creepy_puppet: GpuPropMesh,
    // Phase 2 — 3 decimated Grab3D CC0 1.0 sculpted horror entities
    pub backrooms_entity: GpuPropMesh,
    pub horror_monster: GpuPropMesh,
    pub dire_wolf: GpuPropMesh,
}

static WET_FLOOR_SIGN_BMESH: &[u8] = include_bytes!("Assets/Wet_Floor_Sign.bmesh");
static TELEVISION_01_BMESH: &[u8] = include_bytes!("Assets/Television_One.bmesh");
static BARREL_01_BMESH: &[u8] = include_bytes!("Assets/Barrel_One.bmesh");
static WOODEN_TABLE_02_BMESH: &[u8] = include_bytes!("Assets/Wooden_Table_Two.bmesh");
static SHELF_01_BMESH: &[u8] = include_bytes!("Assets/Shelf_One.bmesh");
static CARDBOARD_BOX_01_BMESH: &[u8] = include_bytes!("Assets/Cardboard_Box_One.bmesh");
static WOODEN_CRATE_01_BMESH: &[u8] = include_bytes!("Assets/Wooden_Crate_One.bmesh");
static STEEL_FRAME_SHELVES_01_BMESH: &[u8] =
    include_bytes!("Assets/Steel_Frame_Shelves_One.bmesh");
static FIRE_EXTINGUISHER_01_BMESH: &[u8] =
    include_bytes!("Assets/Fire_Extinguisher_One.bmesh");
static MONOBLOC_CHAIR_01_BMESH: &[u8] = include_bytes!("Assets/Monobloc_Chair_One.bmesh");
static SCHOOL_CHAIR_01_BMESH: &[u8] = include_bytes!("Assets/School_Chair_One.bmesh");
static CLASSIC_NIGHTSTAND_01_BMESH: &[u8] =
    include_bytes!("Assets/Classic_Nightstand_One.bmesh");
static METAL_TRASH_CAN_BMESH: &[u8] = include_bytes!("Assets/Metal_Trash_Can.bmesh");
static SECURITY_CAMERA_01_BMESH: &[u8] = include_bytes!("Assets/Security_Camera_One.bmesh");
static CASSETTE_PLAYER_BMESH: &[u8] = include_bytes!("Assets/Cassette_Player.bmesh");
static VINTAGE_FLASHLIGHT_BMESH: &[u8] = include_bytes!("Assets/Vintage_Flashlight.bmesh");
static PLASTIC_THERMOS_BMESH: &[u8] = include_bytes!("Assets/Plastic_Thermos.bmesh");

static WHEELCHAIR_ONE_BMESH: &[u8] = include_bytes!("Assets/Wheelchair_One.bmesh");
static POWER_BOX_ONE_BMESH: &[u8] = include_bytes!("Assets/Power_Box_One.bmesh");
static PAYPHONE_ONE_BMESH: &[u8] = include_bytes!("Assets/Payphone_One.bmesh");
static BOOMBOX_ONE_BMESH: &[u8] = include_bytes!("Assets/Boombox_One.bmesh");
static PORTABLE_GENERATOR_BMESH: &[u8] = include_bytes!("Assets/Portable_Generator.bmesh");
static ROLLER_SHUTTER_DOOR_BMESH: &[u8] = include_bytes!("Assets/Roller_Shutter_Door.bmesh");
static WORN_METAL_RACK_BMESH: &[u8] = include_bytes!("Assets/Worn_Metal_Rack.bmesh");
static INDUSTRIAL_LAMP_BMESH: &[u8] = include_bytes!("Assets/Industrial_Lamp.bmesh");
static WALL_CLOCK_BMESH: &[u8] = include_bytes!("Assets/Wall_Clock.bmesh");
static ROAD_BARRIER_BMESH: &[u8] = include_bytes!("Assets/Road_Barrier.bmesh");
static TOOL_CART_BMESH: &[u8] = include_bytes!("Assets/Tool_Cart.bmesh");
static MEGAPHONE_ONE_BMESH: &[u8] = include_bytes!("Assets/Megaphone_One.bmesh");

static HOSPITAL_GURNEY_BMESH: &[u8] = include_bytes!("Assets/Hospital_Gurney.bmesh");
static BARRICADED_DOOR_BMESH: &[u8] = include_bytes!("Assets/Barricaded_Door.bmesh");
static DRESS_MANNEQUIN_BMESH: &[u8] = include_bytes!("Assets/Dress_Mannequin.bmesh");
static OLD_CAMCORDER_BMESH: &[u8] = include_bytes!("Assets/Old_Camcorder.bmesh");
static PORCELAIN_MASK_BMESH: &[u8] = include_bytes!("Assets/Porcelain_Mask.bmesh");
static CREEPY_PUPPET_BMESH: &[u8] = include_bytes!("Assets/Creepy_Puppet.bmesh");

static BACKROOMS_ENTITY_BMESH: &[u8] = include_bytes!("Assets/Backrooms_Entity.bmesh");
static HORROR_MONSTER_BMESH: &[u8] = include_bytes!("Assets/Horror_Monster.bmesh");
static DIRE_WOLF_BMESH: &[u8] = include_bytes!("Assets/Dire_Wolf.bmesh");

impl PropAssetBank {
    pub unsafe fn load(gl: &glow::Context) -> Result<Self, String> {
        unsafe {
            let load_one = |bytes: &[u8], label: &str| -> Result<GpuPropMesh, String> {
                let parsed = parse_bmesh(bytes).map_err(|e| format!("{label}: {e}"))?;
                GpuPropMesh::upload(gl, &parsed)
            };
            Ok(Self {
                wet_floor_sign: load_one(WET_FLOOR_SIGN_BMESH, "Wet_Floor_Sign")?,
                television: load_one(TELEVISION_01_BMESH, "Television_One")?,
                barrel: load_one(BARREL_01_BMESH, "Barrel_One")?,
                wooden_table: load_one(WOODEN_TABLE_02_BMESH, "Wooden_Table_Two")?,
                shelf: load_one(SHELF_01_BMESH, "Shelf_One")?,
                cardboard_box: load_one(CARDBOARD_BOX_01_BMESH, "Cardboard_Box_One")?,
                wooden_crate: load_one(WOODEN_CRATE_01_BMESH, "Wooden_Crate_One")?,
                steel_shelves: load_one(STEEL_FRAME_SHELVES_01_BMESH, "Steel_Frame_Shelves_One")?,
                fire_extinguisher: load_one(FIRE_EXTINGUISHER_01_BMESH, "Fire_Extinguisher_One")?,
                monobloc_chair: load_one(MONOBLOC_CHAIR_01_BMESH, "Monobloc_Chair_One")?,
                school_chair: load_one(SCHOOL_CHAIR_01_BMESH, "School_Chair_One")?,
                nightstand: load_one(CLASSIC_NIGHTSTAND_01_BMESH, "Classic_Nightstand_One")?,
                trash_can: load_one(METAL_TRASH_CAN_BMESH, "Metal_Trash_Can")?,
                security_camera: load_one(SECURITY_CAMERA_01_BMESH, "Security_Camera_One")?,
                cassette_player: load_one(CASSETTE_PLAYER_BMESH, "Cassette_Player")?,
                vintage_flashlight: load_one(VINTAGE_FLASHLIGHT_BMESH, "Vintage_Flashlight")?,
                plastic_thermos: load_one(PLASTIC_THERMOS_BMESH, "Plastic_Thermos")?,
                wheelchair: load_one(WHEELCHAIR_ONE_BMESH, "Wheelchair_One")?,
                power_box: load_one(POWER_BOX_ONE_BMESH, "Power_Box_One")?,
                payphone: load_one(PAYPHONE_ONE_BMESH, "Payphone_One")?,
                boombox: load_one(BOOMBOX_ONE_BMESH, "Boombox_One")?,
                portable_generator: load_one(PORTABLE_GENERATOR_BMESH, "Portable_Generator")?,
                roller_shutter_door: load_one(ROLLER_SHUTTER_DOOR_BMESH, "Roller_Shutter_Door")?,
                worn_metal_rack: load_one(WORN_METAL_RACK_BMESH, "Worn_Metal_Rack")?,
                industrial_lamp: load_one(INDUSTRIAL_LAMP_BMESH, "Industrial_Lamp")?,
                wall_clock: load_one(WALL_CLOCK_BMESH, "Wall_Clock")?,
                road_barrier: load_one(ROAD_BARRIER_BMESH, "Road_Barrier")?,
                tool_cart: load_one(TOOL_CART_BMESH, "Tool_Cart")?,
                megaphone: load_one(MEGAPHONE_ONE_BMESH, "Megaphone_One")?,
                hospital_gurney: load_one(HOSPITAL_GURNEY_BMESH, "Hospital_Gurney")?,
                barricaded_door: load_one(BARRICADED_DOOR_BMESH, "Barricaded_Door")?,
                dress_mannequin: load_one(DRESS_MANNEQUIN_BMESH, "Dress_Mannequin")?,
                old_camcorder: load_one(OLD_CAMCORDER_BMESH, "Old_Camcorder")?,
                porcelain_mask: load_one(PORCELAIN_MASK_BMESH, "Porcelain_Mask")?,
                creepy_puppet: load_one(CREEPY_PUPPET_BMESH, "Creepy_Puppet")?,
                backrooms_entity: load_one(BACKROOMS_ENTITY_BMESH, "Backrooms_Entity")?,
                horror_monster: load_one(HORROR_MONSTER_BMESH, "Horror_Monster")?,
                dire_wolf: load_one(DIRE_WOLF_BMESH, "Dire_Wolf")?,
            })
        }
    }

    pub unsafe fn destroy(&self, gl: &glow::Context) {
        unsafe {
            self.wet_floor_sign.destroy(gl);
            self.television.destroy(gl);
            self.barrel.destroy(gl);
            self.wooden_table.destroy(gl);
            self.shelf.destroy(gl);
            self.cardboard_box.destroy(gl);
            self.wooden_crate.destroy(gl);
            self.steel_shelves.destroy(gl);
            self.fire_extinguisher.destroy(gl);
            self.monobloc_chair.destroy(gl);
            self.school_chair.destroy(gl);
            self.nightstand.destroy(gl);
            self.trash_can.destroy(gl);
            self.security_camera.destroy(gl);
            self.cassette_player.destroy(gl);
            self.vintage_flashlight.destroy(gl);
            self.plastic_thermos.destroy(gl);
            self.wheelchair.destroy(gl);
            self.power_box.destroy(gl);
            self.payphone.destroy(gl);
            self.boombox.destroy(gl);
            self.portable_generator.destroy(gl);
            self.roller_shutter_door.destroy(gl);
            self.worn_metal_rack.destroy(gl);
            self.industrial_lamp.destroy(gl);
            self.wall_clock.destroy(gl);
            self.road_barrier.destroy(gl);
            self.tool_cart.destroy(gl);
            self.megaphone.destroy(gl);
            self.hospital_gurney.destroy(gl);
            self.barricaded_door.destroy(gl);
            self.dress_mannequin.destroy(gl);
            self.old_camcorder.destroy(gl);
            self.porcelain_mask.destroy(gl);
            self.creepy_puppet.destroy(gl);
            self.backrooms_entity.destroy(gl);
            self.horror_monster.destroy(gl);
            self.dire_wolf.destroy(gl);
        }
    }
}

unsafe fn upload_rgba8_mip(
    gl: &glow::Context,
    w: i32,
    h: i32,
    rgba: &[u8],
) -> Result<glow::Texture, String> {
    unsafe {
        let tex = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            w,
            h,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(rgba)),
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::LINEAR_MIPMAP_LINEAR as i32,
        );
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::REPEAT as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::REPEAT as i32);
        gl.generate_mipmap(glow::TEXTURE_2D);
        Ok(tex)
    }
}

/// Safe binary cursor reader.
struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.pos.checked_add(n).ok_or("bmesh offset overflow")?;
        if end > self.data.len() {
            return Err("unexpected EOF in bmesh".to_string());
        }
        let s = &self.data[self.pos..end];
        self.pos = end;
        Ok(s)
    }

    fn read_u16(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn read_u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_f32(&mut self) -> Result<f32, String> {
        let b = self.take(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
}

/// Parse a compact `.bmesh` v1 binary mesh into CPU vertices, indices, and optional PBR maps.
pub fn parse_bmesh(bytes: &[u8]) -> Result<BmeshData, String> {
    let mut c = Cursor::new(bytes);
    let magic = c.take(4)?;
    if magic != BMSH_MAGIC {
        return Err("invalid BMSH magic".to_string());
    }
    let version = c.read_u16()?;
    if version != 1 {
        return Err(format!("unsupported BMSH version {version}"));
    }
    let flags = c.read_u16()?;
    let vcount = c.read_u32()? as usize;
    let icount = c.read_u32()? as usize;
    let tex_w = c.read_u16()? as usize;
    let tex_h = c.read_u16()? as usize;
    let _reserved = c.read_u32()?;

    let mut verts = Vec::with_capacity(vcount);
    for _ in 0..vcount {
        let pos = [c.read_f32()?, c.read_f32()?, c.read_f32()?];
        let normal = [c.read_f32()?, c.read_f32()?, c.read_f32()?];
        let uv = [c.read_f32()?, c.read_f32()?];
        let tangent = [c.read_f32()?, c.read_f32()?, c.read_f32()?];
        verts.push(Vertex {
            pos,
            normal,
            uv,
            tangent,
            color_ao: [1.0, 1.0, 1.0, 1.0],
        });
    }

    let mut indices = Vec::with_capacity(icount);
    if flags & BMSH_FLAG_U32_INDICES != 0 {
        for _ in 0..icount {
            indices.push(c.read_u32()?);
        }
    } else {
        for _ in 0..icount {
            indices.push(c.read_u16()? as u32);
        }
    }

    let albedo = if flags & BMSH_FLAG_ALBEDO != 0 && tex_w > 0 && tex_h > 0 {
        let pal = c.take(256 * 3)?;
        let idx = c.take(tex_w * tex_h)?;
        let mut rgba = Vec::with_capacity(tex_w * tex_h * 4);
        for &pi in idx {
            let p = pi as usize * 3;
            rgba.push(pal[p]);
            rgba.push(pal[p + 1]);
            rgba.push(pal[p + 2]);
            rgba.push(255);
        }
        Some(DecodedTexture {
            width: tex_w as i32,
            height: tex_h as i32,
            rgba,
        })
    } else {
        None
    };

    let normal = if flags & BMSH_FLAG_NORMAL != 0 {
        let nw = c.read_u16()? as usize;
        let nh = c.read_u16()? as usize;
        let xy = c.take(nw * nh * 2)?;
        let mut rgba = Vec::with_capacity(nw * nh * 4);
        for i in 0..(nw * nh) {
            let rx = xy[i * 2];
            let ry = xy[i * 2 + 1];
            let nx = (rx as f32 / 255.0) * 2.0 - 1.0;
            let ny = (ry as f32 / 255.0) * 2.0 - 1.0;
            let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
            let rz = ((nz * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            rgba.push(rx);
            rgba.push(ry);
            rgba.push(rz);
            rgba.push(255);
        }
        Some(DecodedTexture {
            width: nw as i32,
            height: nh as i32,
            rgba,
        })
    } else {
        None
    };

    let orm = if flags & BMSH_FLAG_ORM != 0 {
        let ow = c.read_u16()? as usize;
        let oh = c.read_u16()? as usize;
        let rgb = c.take(ow * oh * 3)?;
        let mut rgba = Vec::with_capacity(ow * oh * 4);
        for i in 0..(ow * oh) {
            rgba.push(rgb[i * 3]); // R = roughness
            rgba.push(rgb[i * 3 + 1]); // G = metalness
            rgba.push(rgb[i * 3 + 2]); // B = cavity AO
            rgba.push(0); // A = wetness
        }
        Some(DecodedTexture {
            width: ow as i32,
            height: oh as i32,
            rgba,
        })
    } else {
        None
    };

    Ok(BmeshData {
        verts,
        indices,
        albedo,
        normal,
        orm,
    })
}

// ============================================================================
// Minimal zero-dependency GLB 2.0 binary static mesh parser (runtime utility)
// ============================================================================

#[allow(dead_code)]
#[derive(Debug, Clone)]
enum JsonVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(HashMap<String, JsonVal>),
}

impl JsonVal {
    fn as_obj(&self) -> Option<&HashMap<String, JsonVal>> {
        match self {
            JsonVal::Obj(m) => Some(m),
            _ => None,
        }
    }
    fn as_arr(&self) -> Option<&[JsonVal]> {
        match self {
            JsonVal::Arr(a) => Some(a),
            _ => None,
        }
    }
    fn as_usize(&self) -> Option<usize> {
        match self {
            JsonVal::Num(n) if *n >= 0.0 => Some(*n as usize),
            _ => None,
        }
    }
    fn get(&self, key: &str) -> Option<&JsonVal> {
        self.as_obj().and_then(|m| m.get(key))
    }
    fn at(&self, idx: usize) -> Option<&JsonVal> {
        self.as_arr().and_then(|a| a.get(idx))
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    i: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.i < self.bytes.len() {
            match self.bytes[self.i] {
                b' ' | b'\t' | b'\r' | b'\n' => self.i += 1,
                _ => break,
            }
        }
    }

    fn parse_val(&mut self) -> Result<JsonVal, String> {
        self.skip_ws();
        let b = *self.bytes.get(self.i).ok_or("unexpected JSON EOF")?;
        match b {
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b'"' => Ok(JsonVal::Str(self.parse_str()?)),
            b't' => {
                self.i += 4;
                Ok(JsonVal::Bool(true))
            }
            b'f' => {
                self.i += 5;
                Ok(JsonVal::Bool(false))
            }
            b'n' => {
                self.i += 4;
                Ok(JsonVal::Null)
            }
            b'-' | b'0'..=b'9' => self.parse_num(),
            _ => Err(format!("unexpected JSON byte: {}", b as char)),
        }
    }

    fn parse_str(&mut self) -> Result<String, String> {
        self.i += 1; // '"'
        let mut s = String::new();
        while self.i < self.bytes.len() {
            let b = self.bytes[self.i];
            self.i += 1;
            if b == b'"' {
                return Ok(s);
            }
            if b == b'\\' && self.i < self.bytes.len() {
                let esc = self.bytes[self.i];
                self.i += 1;
                match esc {
                    b'"' => s.push('"'),
                    b'\\' => s.push('\\'),
                    b'/' => s.push('/'),
                    b'n' => s.push('\n'),
                    b'r' => s.push('\r'),
                    b't' => s.push('\t'),
                    b'u' => {
                        self.i = (self.i + 4).min(self.bytes.len());
                    }
                    _ => s.push(esc as char),
                }
            } else {
                s.push(b as char);
            }
        }
        Err("unterminated JSON string".to_string())
    }

    fn parse_num(&mut self) -> Result<JsonVal, String> {
        let start = self.i;
        while self.i < self.bytes.len() {
            match self.bytes[self.i] {
                b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9' => self.i += 1,
                _ => break,
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.i]).map_err(|_| "bad utf8 num")?;
        let n = s.parse::<f64>().map_err(|_| format!("bad JSON num: {s}"))?;
        Ok(JsonVal::Num(n))
    }

    fn parse_arr(&mut self) -> Result<JsonVal, String> {
        self.i += 1; // '['
        let mut out = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.i) == Some(&b']') {
            self.i += 1;
            return Ok(JsonVal::Arr(out));
        }
        loop {
            out.push(self.parse_val()?);
            self.skip_ws();
            match self.bytes.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    return Ok(JsonVal::Arr(out));
                }
                _ => return Err("expected ',' or ']'".to_string()),
            }
        }
    }

    fn parse_obj(&mut self) -> Result<JsonVal, String> {
        self.i += 1; // '{'
        let mut map = HashMap::new();
        self.skip_ws();
        if self.bytes.get(self.i) == Some(&b'}') {
            self.i += 1;
            return Ok(JsonVal::Obj(map));
        }
        loop {
            self.skip_ws();
            let k = self.parse_str()?;
            self.skip_ws();
            if self.bytes.get(self.i) != Some(&b':') {
                return Err("expected ':'".to_string());
            }
            self.i += 1;
            let v = self.parse_val()?;
            map.insert(k, v);
            self.skip_ws();
            match self.bytes.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    return Ok(JsonVal::Obj(map));
                }
                _ => return Err("expected ',' or '}'".to_string()),
            }
        }
    }
}

/// Parse primitive 0 of mesh 0 from a raw glTF 2.0 binary (`.glb`) buffer into `BmeshData` (geometry only).
pub fn parse_glb_geometry(glb_bytes: &[u8]) -> Result<BmeshData, String> {
    if glb_bytes.len() < 20 {
        return Err("GLB too small".to_string());
    }
    let magic = u32::from_le_bytes(glb_bytes[0..4].try_into().unwrap());
    let version = u32::from_le_bytes(glb_bytes[4..8].try_into().unwrap());
    if magic != 0x4654_6C67 || version != 2 {
        return Err("invalid GLB 2.0 header".to_string());
    }

    let mut pos = 12usize;
    let mut json_slice: Option<&[u8]> = None;
    let mut bin_slice: Option<&[u8]> = None;
    while pos + 8 <= glb_bytes.len() {
        let clen = u32::from_le_bytes(glb_bytes[pos..pos + 4].try_into().unwrap()) as usize;
        let ctype = u32::from_le_bytes(glb_bytes[pos + 4..pos + 8].try_into().unwrap());
        pos += 8;
        if pos + clen > glb_bytes.len() {
            return Err("GLB chunk exceeds file length".to_string());
        }
        match ctype {
            0x4E4F_534A => json_slice = Some(&glb_bytes[pos..pos + clen]), // "JSON"
            0x004E_4942 => bin_slice = Some(&glb_bytes[pos..pos + clen]),  // "BIN\0"
            _ => {}
        }
        pos += clen;
    }

    let json_bytes = json_slice.ok_or("GLB missing JSON chunk")?;
    let bin = bin_slice.ok_or("GLB missing BIN chunk")?;
    let mut jp = JsonParser { bytes: json_bytes, i: 0 };
    let root = jp.parse_val()?;

    let accs = root.get("accessors").and_then(|v| v.as_arr()).ok_or("missing accessors")?;
    let bvs = root.get("bufferViews").and_then(|v| v.as_arr()).ok_or("missing bufferViews")?;
    let prim = root
        .get("meshes")
        .and_then(|m| m.at(0))
        .and_then(|m| m.get("primitives"))
        .and_then(|p| p.at(0))
        .ok_or("missing mesh primitive 0")?;
    let attrs = prim.get("attributes").ok_or("missing attributes")?;

    let read_acc_meta = |idx: usize| -> Result<(usize, usize, usize, usize), String> {
        let a = accs.get(idx).ok_or("bad accessor idx")?;
        let bv_i = a.get("bufferView").and_then(|v| v.as_usize()).ok_or("missing bufferView")?;
        let bv = bvs.get(bv_i).ok_or("bad bufferView idx")?;
        let comp = a.get("componentType").and_then(|v| v.as_usize()).ok_or("missing componentType")?;
        let count = a.get("count").and_then(|v| v.as_usize()).ok_or("missing count")?;
        let base = bv.get("byteOffset").and_then(|v| v.as_usize()).unwrap_or(0)
            + a.get("byteOffset").and_then(|v| v.as_usize()).unwrap_or(0);
        let stride = bv.get("byteStride").and_then(|v| v.as_usize()).unwrap_or(0);
        Ok((comp, count, base, stride))
    };

    let read_f32_vec = |idx: usize, ncomp: usize| -> Result<Vec<[f32; 3]>, String> {
        let (comp, count, base, stride) = read_acc_meta(idx)?;
        if comp != 5126 {
            return Err("expected FLOAT accessor".to_string());
        }
        let step = if stride == 0 { ncomp * 4 } else { stride };
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let off = base + i * step;
            if off + ncomp * 4 > bin.len() {
                return Err("GLB accessor overflow".to_string());
            }
            let x = f32::from_le_bytes(bin[off..off + 4].try_into().unwrap());
            let y = f32::from_le_bytes(bin[off + 4..off + 8].try_into().unwrap());
            let z = if ncomp >= 3 {
                f32::from_le_bytes(bin[off + 8..off + 12].try_into().unwrap())
            } else {
                0.0
            };
            out.push([x, y, z]);
        }
        Ok(out)
    };

    let pos_idx = attrs.get("POSITION").and_then(|v| v.as_usize()).ok_or("missing POSITION")?;
    let positions = read_f32_vec(pos_idx, 3)?;
    let normals = if let Some(ni) = attrs.get("NORMAL").and_then(|v| v.as_usize()) {
        read_f32_vec(ni, 3)?
    } else {
        vec![[0.0, 1.0, 0.0]; positions.len()]
    };
    let uvs = if let Some(ti) = attrs.get("TEXCOORD_0").and_then(|v| v.as_usize()) {
        read_f32_vec(ti, 2)?
    } else {
        vec![[0.0, 0.0, 0.0]; positions.len()]
    };

    let indices = if let Some(ii) = prim.get("indices").and_then(|v| v.as_usize()) {
        let (comp, count, base, stride) = read_acc_meta(ii)?;
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let v = match comp {
                5121 => {
                    let s = if stride == 0 { 1 } else { stride };
                    bin[base + i * s] as u32
                }
                5123 => {
                    let s = if stride == 0 { 2 } else { stride };
                    u16::from_le_bytes(bin[base + i * s..base + i * s + 2].try_into().unwrap()) as u32
                }
                5125 => {
                    let s = if stride == 0 { 4 } else { stride };
                    u32::from_le_bytes(bin[base + i * s..base + i * s + 4].try_into().unwrap())
                }
                _ => return Err("unsupported GLB index type".to_string()),
            };
            out.push(v);
        }
        out
    } else {
        (0..positions.len() as u32).collect()
    };

    let mut verts: Vec<Vertex> = (0..positions.len())
        .map(|i| Vertex {
            pos: positions[i],
            normal: normals[i],
            uv: [uvs[i][0], 1.0 - uvs[i][1]],
            tangent: [1.0, 0.0, 0.0],
            color_ao: [1.0, 1.0, 1.0, 1.0],
        })
        .collect();
    compute_vertex_tangents(&mut verts, &indices);

    Ok(BmeshData {
        verts,
        indices,
        albedo: None,
        normal: None,
        orm: None,
    })
}

fn compute_vertex_tangents(verts: &mut [Vertex], indices: &[u32]) {
    let mut acc = vec![[0.0f32; 3]; verts.len()];
    for tri in indices.chunks_exact(3) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if i0 >= verts.len() || i1 >= verts.len() || i2 >= verts.len() {
            continue;
        }
        let (p0, p1, p2) = (verts[i0].pos, verts[i1].pos, verts[i2].pos);
        let (u0, u1, u2) = (verts[i0].uv, verts[i1].uv, verts[i2].uv);
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let du1 = u1[0] - u0[0];
        let dv1 = u1[1] - u0[1];
        let du2 = u2[0] - u0[0];
        let dv2 = u2[1] - u0[1];
        let det = du1 * dv2 - du2 * dv1;
        if det.abs() < 1e-8 {
            continue;
        }
        let inv = 1.0 / det;
        let t = [
            (e1[0] * dv2 - e2[0] * dv1) * inv,
            (e1[1] * dv2 - e2[1] * dv1) * inv,
            (e1[2] * dv2 - e2[2] * dv1) * inv,
        ];
        for ii in [i0, i1, i2] {
            acc[ii][0] += t[0];
            acc[ii][1] += t[1];
            acc[ii][2] += t[2];
        }
    }
    for (v, t) in verts.iter_mut().zip(acc.into_iter()) {
        let n = v.normal;
        let dot = n[0] * t[0] + n[1] * t[1] + n[2] * t[2];
        let tx = t[0] - n[0] * dot;
        let ty = t[1] - n[1] * dot;
        let tz = t[2] - n[2] * dot;
        let len = (tx * tx + ty * ty + tz * tz).sqrt();
        if len > 1e-6 {
            v.tangent = [tx / len, ty / len, tz / len];
        }
    }
}
