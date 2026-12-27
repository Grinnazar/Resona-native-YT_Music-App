//! OpenGL side of the stage: uploads the artwork once, then draws ~45 calls per frame.

use std::collections::HashMap;

use eframe::egui_glow::ShaderVersion;
use eframe::glow::{self, HasContext};

use super::actors::{CastFrame, Layer, SpriteDraw};
use super::assets::{self, DecodedArt, Pixels};
use super::hair::{HairMesh, HairVertex, Run};
use super::particles::{FLOATS_PER_VERTEX, SLOTS, Slot};
use super::rig::{self, VERTEX_STRIDE};

const COMMON: &str = include_str!("shaders/common.glsl");
const SCREEN_VERT: &str = include_str!("shaders/screen.vert");

/// Uniforms shared by every pass, see `common.glsl`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SceneUniforms {
    pub view: [f32; 4],
    pub time: [f32; 4],
    pub music: [f32; 4],
    pub erupt: [f32; 4],
    pub light: [f32; 4],
    pub shade: [f32; 4],
    pub veins: [f32; 4],
    pub far: [f32; 4],
    pub fog_density: f32,
}

/// One frame handed from the UI thread to the paint callback; buffers are reused between frames.
#[derive(Default)]
pub struct StageFrame {
    pub uniforms: SceneUniforms,
    pub cast: CastFrame,
    pub quads: Vec<f32>,
    pub slots: [(i32, i32); SLOTS],
}

struct Program {
    id: glow::Program,
    uniforms: HashMap<&'static str, glow::UniformLocation>,
}

const UNIFORMS: [&str; 20] = [
    "u_veins", "u_far",
    "u_view", "u_time", "u_music", "u_erupt", "u_light", "u_noise", "u_plate", "u_maps", "u_glow",
    "u_flow", "u_atlas", "u_fog", "u_shade", "u_tint", "u_look", "u_side", "u_bones", "u_bones[0]",
];

pub struct GpuStage {
    backdrop: Program,
    fog: Program,
    sprite: Program,
    particle: Program,
    empty_vao: glow::VertexArray,
    mesh_vao: glow::VertexArray,
    quad_vao: glow::VertexArray,
    buffers: Vec<glow::Buffer>,
    quad_vbo: glow::Buffer,
    quad_ibo: glow::Buffer,
    quad_capacity: usize,
    hair_vao: glow::VertexArray,
    hair_vbo: glow::Buffer,
    hair_ibo: glow::Buffer,
    textures: Vec<glow::Texture>,
    atlas_texel: [f32; 2],
}

/// Texture units, in the order of `GpuStage::textures`.
const TEXTURE_UNITS: [&str; 6] = ["u_noise", "u_plate", "u_atlas", "u_maps", "u_glow", "u_flow"];

unsafe fn compile(gl: &glow::Context, name: &str, vert: &str, frag: &str, attribs: &[&str]) -> Result<Program, String> {
    let header = match ShaderVersion::get(gl) {
        ShaderVersion::Es300 => {
            "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n"
        }
        _ => "#version 140\n",
    };
    unsafe {
        let shader = |kind: u32, src: String| -> Result<glow::Shader, String> {
            let s = gl.create_shader(kind).map_err(|e| format!("{name}: {e}"))?;
            gl.shader_source(s, &src);
            gl.compile_shader(s);
            if gl.get_shader_compile_status(s) {
                Ok(s)
            } else {
                let log = gl.get_shader_info_log(s);
                gl.delete_shader(s);
                Err(format!("{name}: {log}"))
            }
        };
        let vs = shader(glow::VERTEX_SHADER, format!("{header}{vert}"))?;
        let fs = match shader(glow::FRAGMENT_SHADER, format!("{header}{COMMON}{frag}")) {
            Ok(fs) => fs,
            Err(e) => {
                gl.delete_shader(vs);
                return Err(e);
            }
        };
        let id = gl.create_program().map_err(|e| format!("{name}: {e}"))?;
        gl.attach_shader(id, vs);
        gl.attach_shader(id, fs);
        for (i, a) in attribs.iter().enumerate() {
            gl.bind_attrib_location(id, i as u32, a);
        }
        gl.link_program(id);
        for s in [vs, fs] {
            gl.detach_shader(id, s);
            gl.delete_shader(s);
        }
        if !gl.get_program_link_status(id) {
            let log = gl.get_program_info_log(id);
            gl.delete_program(id);
            return Err(format!("{name} link: {log}"));
        }
        let uniforms = UNIFORMS
            .iter()
            .filter_map(|&n| gl.get_uniform_location(id, n).map(|l| (n, l)))
            .collect::<HashMap<_, _>>();
        gl.use_program(Some(id));
        for (unit, n) in TEXTURE_UNITS.iter().enumerate() {
            if let Some(l) = uniforms.get(n) {
                gl.uniform_1_i32(Some(l), unit as i32);
            }
        }
        gl.use_program(None);
        Ok(Program { id, uniforms })
    }
}

impl Program {
    unsafe fn vec4(&self, gl: &glow::Context, name: &str, v: [f32; 4]) {
        unsafe { gl.uniform_4_f32(self.uniforms.get(name), v[0], v[1], v[2], v[3]) }
    }
}

unsafe fn texture(gl: &glow::Context, repeat: bool, mips: bool, upload: impl FnOnce()) -> Result<glow::Texture, String> {
    unsafe {
        let t = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        let wrap = if repeat { glow::REPEAT } else { glow::CLAMP_TO_EDGE } as i32;
        let min = if mips { glow::LINEAR_MIPMAP_LINEAR } else { glow::LINEAR } as i32;
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, wrap);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, wrap);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, min);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        upload();
        if mips {
            gl.generate_mipmap(glow::TEXTURE_2D);
        }
        gl.bind_texture(glow::TEXTURE_2D, None);
        Ok(t)
    }
}

unsafe fn rgba_texture(gl: &glow::Context, px: &Pixels, repeat: bool, mips: bool) -> Result<glow::Texture, String> {
    unsafe {
        texture(gl, repeat, mips, || {
            gl.tex_image_2d(
                glow::TEXTURE_2D, 0, glow::RGBA8 as i32, px.width, px.height, 0, glow::RGBA,
                glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&px.rgba)),
            );
        })
    }
}

/// Plain numbers without padding, which may be handed to the driver as raw bytes.
trait Plain: Copy {}
impl Plain for f32 {}
impl Plain for u16 {}
impl Plain for HairVertex {}

fn as_bytes<T: Plain>(v: &[T]) -> &[u8] {
    // SAFETY: `Plain` types have no padding and every byte of them is initialised.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

impl GpuStage {
    pub fn new(gl: &glow::Context, art: &DecodedArt) -> Result<GpuStage, String> {
        let (verts, indices) = rig::parse_mesh(assets::RIGS_BIN)?;
        unsafe {
            let backdrop = compile(gl, "backdrop", SCREEN_VERT, include_str!("shaders/backdrop.frag"), &[])?;
            let fog = compile(gl, "fog", SCREEN_VERT, include_str!("shaders/fog.frag"), &[])?;
            let sprite = compile(
                gl, "sprite", include_str!("shaders/sprite.vert"), include_str!("shaders/sprite.frag"),
                &["a_pos", "a_uv", "a_bone", "a_weight"],
            )?;
            let particle = compile(
                gl, "particle", include_str!("shaders/particle.vert"), include_str!("shaders/particle.frag"),
                &["a_pos", "a_uv", "a_info", "a_color"],
            )?;

            let (fw, fh, flow) = &art.flow;
            let textures = vec![
                rgba_texture(gl, &art.noise, true, true)?,
                rgba_texture(gl, &art.plate, false, true)?,
                rgba_texture(gl, &art.atlas, false, true)?,
                rgba_texture(gl, &art.maps, false, false)?,
                rgba_texture(gl, &art.glow, false, false)?,
                texture(gl, false, false, || {
                    gl.tex_image_2d(
                        glow::TEXTURE_2D, 0, glow::RG16F as i32, *fw, *fh, 0, glow::RG, glow::FLOAT,
                        glow::PixelUnpackData::Slice(Some(as_bytes(flow))),
                    );
                })?,
            ];

            let empty_vao = gl.create_vertex_array()?;
            let mesh_vao = gl.create_vertex_array()?;
            let (vbo, ibo) = (gl.create_buffer()?, gl.create_buffer()?);
            gl.bind_vertex_array(Some(mesh_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, verts, glow::STATIC_DRAW);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ibo));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, indices, glow::STATIC_DRAW);
            let skinned = || {
                let stride = VERTEX_STRIDE as i32;
                gl.vertex_attrib_pointer_f32(0, 2, glow::SHORT, false, stride, 0);
                gl.vertex_attrib_pointer_f32(1, 2, glow::UNSIGNED_SHORT, true, stride, 4);
                gl.vertex_attrib_pointer_f32(2, 4, glow::UNSIGNED_BYTE, false, stride, 8);
                gl.vertex_attrib_pointer_f32(3, 4, glow::UNSIGNED_BYTE, true, stride, 12);
                (0..4).for_each(|i| gl.enable_vertex_attrib_array(i));
            };
            skinned();

            // Hair has the same vertices, but new ones every frame.
            let hair_vao = gl.create_vertex_array()?;
            let (hair_vbo, hair_ibo) = (gl.create_buffer()?, gl.create_buffer()?);
            gl.bind_vertex_array(Some(hair_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(hair_vbo));
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(hair_ibo));
            skinned();

            let quad_vao = gl.create_vertex_array()?;
            let (quad_vbo, quad_ibo) = (gl.create_buffer()?, gl.create_buffer()?);
            gl.bind_vertex_array(Some(quad_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(quad_vbo));
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(quad_ibo));
            let stride = (FLOATS_PER_VERTEX * 4) as i32;
            for (i, (n, at)) in [(2, 0), (2, 8), (4, 16), (4, 32)].into_iter().enumerate() {
                gl.vertex_attrib_pointer_f32(i as u32, n, glow::FLOAT, false, stride, at);
                gl.enable_vertex_attrib_array(i as u32);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, None);

            Ok(GpuStage {
                backdrop, fog, sprite, particle, empty_vao, mesh_vao, quad_vao,
                buffers: vec![vbo, ibo, quad_vbo, quad_ibo, hair_vbo, hair_ibo],
                quad_vbo, quad_ibo, quad_capacity: 0, hair_vao, hair_vbo, hair_ibo, textures,
                atlas_texel: [1.0 / art.atlas.width as f32, 1.0 / art.atlas.height as f32],
            })
        }
    }

    unsafe fn begin(&self, gl: &glow::Context, p: &Program, u: &SceneUniforms) {
        unsafe {
            gl.use_program(Some(p.id));
            for (n, v) in [("u_view", u.view), ("u_time", u.time), ("u_music", u.music), ("u_erupt", u.erupt), ("u_light", u.light), ("u_shade", u.shade), ("u_veins", u.veins), ("u_far", u.far)] {
                p.vec4(gl, n, v);
            }
        }
    }

    unsafe fn upload_quads(&mut self, gl: &glow::Context, quads: &[f32]) {
        let count = quads.len() / (4 * FLOATS_PER_VERTEX);
        unsafe {
            gl.bind_vertex_array(Some(self.quad_vao));
            if count > self.quad_capacity {
                self.quad_capacity = count.next_power_of_two().max(512);
                let idx: Vec<u8> = (0..self.quad_capacity as u32)
                    .flat_map(|q| [0, 1, 2, 0, 2, 3].map(|k| q * 4 + k))
                    .flat_map(u32::to_ne_bytes)
                    .collect();
                gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.quad_ibo));
                gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, &idx, glow::STATIC_DRAW);
            }
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.quad_vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_bytes(quads), glow::STREAM_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
    }

    unsafe fn upload_hair(&self, gl: &glow::Context, hair: &HairMesh) {
        unsafe {
            gl.bind_vertex_array(Some(self.hair_vao));
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.hair_ibo));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, as_bytes(&hair.indices), glow::STREAM_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.hair_vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_bytes(&hair.vertices), glow::STREAM_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
    }

    unsafe fn particles(&self, gl: &glow::Context, frame: &StageFrame, slot: Slot) {
        let (first, count) = frame.slots[slot as usize];
        if count == 0 {
            return;
        }
        unsafe {
            self.begin(gl, &self.particle, &frame.uniforms);
            gl.bind_vertex_array(Some(self.quad_vao));
            gl.draw_elements(glow::TRIANGLES, count * 6, glow::UNSIGNED_INT, first * 6 * 4);
        }
    }

    unsafe fn sprites(&self, gl: &glow::Context, frame: &StageFrame, layer: Layer) {
        let mut list = frame.cast.sprites.iter().filter(|s| s.layer == layer).peekable();
        if list.peek().is_none() {
            return;
        }
        let p = &self.sprite;
        unsafe {
            self.begin(gl, p, &frame.uniforms);
            let bones = p.uniforms.get("u_bones[0]").or_else(|| p.uniforms.get("u_bones"));
            for s in list {
                let SpriteDraw { bones: m, bone_count, tint, look, mirror, .. } = s;
                gl.uniform_4_f32_slice(bones, m[..bone_count * 2].as_flattened());
                p.vec4(gl, "u_look", *look);
                let part = |vao, (first, count): Run, shade: f32, strands: f32| {
                    if count > 0 {
                        gl.bind_vertex_array(Some(vao));
                        p.vec4(gl, "u_tint", [tint[0] * shade, tint[1] * shade, tint[2] * shade, tint[3]]);
                        p.vec4(gl, "u_side", [*mirror, self.atlas_texel[0], self.atlas_texel[1], strands]);
                        gl.draw_elements(glow::TRIANGLES, count, glow::UNSIGNED_SHORT, first * 2);
                    }
                };
                let end = s.first_index + s.index_count;
                let ribbons = |[under, over]: [Run; 2]| {
                    part(self.hair_vao, under, 0.50, 1.0);
                    part(self.hair_vao, over, 1.0, 1.0);
                };
                if let Some(h) = &s.hair {
                    ribbons(h.back);
                    part(self.mesh_vao, (s.first_index, h.split - s.first_index), 1.0, 0.0);
                    ribbons(h.front);
                    part(self.mesh_vao, (h.split, end - h.split), 1.0, 0.0);
                } else {
                    part(self.mesh_vao, (s.first_index, s.index_count), 1.0, 0.0);
                }
            }
        }
    }

    unsafe fn fog(&self, gl: &glow::Context, u: &SceneUniforms, layer: f32) {
        unsafe {
            self.begin(gl, &self.fog, u);
            self.fog.vec4(gl, "u_fog", [layer, u.fog_density, 0.0, 0.0]);
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    pub fn draw(&mut self, gl: &glow::Context, frame: &StageFrame) {
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
            // Premultiplied everywhere: alpha 0 with colour is a pure light contribution.
            gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ONE_MINUS_DST_ALPHA, glow::ONE);
            for (unit, t) in self.textures.iter().enumerate() {
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(*t));
            }
            self.upload_quads(gl, &frame.quads);
            self.upload_hair(gl, &frame.cast.hair);

            self.begin(gl, &self.backdrop, &frame.uniforms);
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);

            self.sprites(gl, frame, Layer::FarSky);
            self.particles(gl, frame, Slot::FarPeak);
            self.particles(gl, frame, Slot::FarFire);
            self.particles(gl, frame, Slot::Plume);
            self.sprites(gl, frame, Layer::Sky);
            self.particles(gl, frame, Slot::Air);
            self.particles(gl, frame, Slot::LakeBack);
            self.sprites(gl, frame, Layer::Lake);
            self.particles(gl, frame, Slot::LakeFront);
            self.fog(gl, &frame.uniforms, 0.0);
            self.particles(gl, frame, Slot::GroundShadow);
            self.sprites(gl, frame, Layer::Ground);
            self.particles(gl, frame, Slot::Dust);
            self.fog(gl, &frame.uniforms, 1.0);
            self.particles(gl, frame, Slot::FrontShadow);
            self.sprites(gl, frame, Layer::Front);
            self.particles(gl, frame, Slot::Front);
            self.fog(gl, &frame.uniforms, 2.0);

            for unit in (0..self.textures.len() as u32).rev() {
                gl.active_texture(glow::TEXTURE0 + unit);
                gl.bind_texture(glow::TEXTURE_2D, None);
            }
            gl.bind_vertex_array(None);
            gl.use_program(None);
        }
    }

    pub fn destroy(self, gl: &glow::Context) {
        unsafe {
            for p in [self.backdrop, self.fog, self.sprite, self.particle] {
                gl.delete_program(p.id);
            }
            self.textures.into_iter().for_each(|t| gl.delete_texture(t));
            self.buffers.into_iter().for_each(|b| gl.delete_buffer(b));
            for v in [self.empty_vao, self.mesh_vao, self.quad_vao, self.hair_vao] {
                gl.delete_vertex_array(v);
            }
        }
    }
}
