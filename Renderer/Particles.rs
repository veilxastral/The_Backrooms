//! Zero-alloc-per-frame GPU atmospheric particle system wrapping infinitely
//! around the camera inside a 22m × 22m × 6m scrolling volume across all 25 levels.

use crate::shaders::{compile_program, ParticleUniforms, PARTICLE_FS, PARTICLE_VS};
use backrooms_core::levels::ParticleKind;
use backrooms_core::math::{Mat4, Rng64};
use glow::HasContext;

const MAX_PARTICLES: usize = 650;

#[repr(C)]
#[derive(Clone, Copy)]
struct ParticleVertex {
    seed: [f32; 3],
    corner: [f32; 2],
}

pub struct ParticleSystem {
    program: glow::Program,
    uniforms: ParticleUniforms,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
}

impl ParticleSystem {
    pub unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        let program = unsafe { compile_program(gl, PARTICLE_VS, PARTICLE_FS, "particles")? };
        let uniforms = unsafe { ParticleUniforms::load(gl, program) };

        let mut rng = Rng64::new(0x9A71_C1E5_2026_0025);
        let mut verts = Vec::with_capacity(MAX_PARTICLES * 6);
        let corners: [[f32; 2]; 6] = [
            [-1.0, -1.0],
            [1.0, -1.0],
            [1.0, 1.0],
            [-1.0, -1.0],
            [1.0, 1.0],
            [-1.0, 1.0],
        ];
        for _ in 0..MAX_PARTICLES {
            let seed = [rng.next_f32(), rng.next_f32(), rng.next_f32()];
            for &corner in &corners {
                verts.push(ParticleVertex { seed, corner });
            }
        }

        let (vao, vbo) = unsafe {
            let vao = gl.create_vertex_array()?;
            let vbo = gl.create_buffer()?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            let bytes = std::slice::from_raw_parts(
                verts.as_ptr() as *const u8,
                verts.len() * std::mem::size_of::<ParticleVertex>(),
            );
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STATIC_DRAW);

            let stride = std::mem::size_of::<ParticleVertex>() as i32;
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(1, 2, glow::FLOAT, false, stride, 12);
            gl.bind_vertex_array(None);
            (vao, vbo)
        };

        Ok(Self {
            program,
            uniforms,
            vao,
            vbo,
        })
    }

    pub unsafe fn render(
        &self,
        gl: &glow::Context,
        view_proj: &Mat4,
        cam_eye: [f32; 3],
        time_sec: f32,
        kind: ParticleKind,
        ceiling_h: f32,
    ) {
        unsafe {
            self.render_with_fog(gl, view_proj, cam_eye, time_sec, kind, ceiling_h, 0.032);
        }
    }

    pub unsafe fn render_with_fog(
        &self,
        gl: &glow::Context,
        view_proj: &Mat4,
        cam_eye: [f32; 3],
        time_sec: f32,
        kind: ParticleKind,
        ceiling_h: f32,
        fog_density: f32,
    ) {
        let (kind_id, count, additive) = match kind {
            ParticleKind::None => return,
            ParticleKind::DustMotes => (1, 320, false),
            ParticleKind::Steam => (2, 160, false),
            ParticleKind::Sparks => (3, 380, true),
            ParticleKind::WaterMist => (4, 280, false),
            ParticleKind::Spores => (5, 300, true),
            ParticleKind::Rain => (6, MAX_PARTICLES, false),
            ParticleKind::CrimsonPetals => (7, 420, false),
            ParticleKind::Confetti => (8, 440, false),
            ParticleKind::Embers => (9, 460, true),
            ParticleKind::NeonMotes => (10, 340, true),
        };

        // Extract orthonormal camera right/up billboard axes directly from column-major view_proj
        let m = &view_proj.0;
        let cam_right = normalize3([m[0], m[4], m[8]], [1.0, 0.0, 0.0]);
        let cam_up = normalize3([m[1], m[5], m[9]], [0.0, 1.0, 0.0]);

        unsafe {
            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(false);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            if additive {
                gl.blend_func(glow::ONE, glow::ONE);
            } else {
                gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            }

            gl.use_program(Some(self.program));
            let u = &self.uniforms;
            gl.uniform_matrix_4_f32_slice(u.view_proj.as_ref(), false, &view_proj.0);
            gl.uniform_3_f32(u.cam_pos.as_ref(), cam_eye[0], cam_eye[1], cam_eye[2]);
            gl.uniform_3_f32(u.cam_right.as_ref(), cam_right[0], cam_right[1], cam_right[2]);
            gl.uniform_3_f32(u.cam_up.as_ref(), cam_up[0], cam_up[1], cam_up[2]);
            gl.uniform_1_f32(u.time.as_ref(), time_sec);
            gl.uniform_1_i32(u.kind.as_ref(), kind_id);
            gl.uniform_1_f32(u.ceiling_h.as_ref(), ceiling_h);
            gl.uniform_1_f32(u.fog_density.as_ref(), fog_density);

            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, (count * 6) as i32);
            gl.bind_vertex_array(None);

            gl.enable(glow::CULL_FACE);
            gl.depth_mask(true);
            gl.disable(glow::BLEND);
        }
    }

    pub unsafe fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
            gl.delete_program(self.program);
        }
    }
}

#[inline]
fn normalize3(v: [f32; 3], fallback: [f32; 3]) -> [f32; 3] {
    let l2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if l2 > 1e-8 {
        let inv = 1.0 / l2.sqrt();
        [v[0] * inv, v[1] * inv, v[2] * inv]
    } else {
        fallback
    }
}
