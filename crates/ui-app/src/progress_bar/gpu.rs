//! OpenGL side of the custom progress bars: uploads one [`Picture`] and draws it.
//!
//! Works with desktop GL 3.1 and GLES 3.0. A style's shader is compiled the first time it is shown.

use std::sync::{Arc, Mutex};

use eframe::egui_glow::{self, ShaderVersion};
use eframe::glow::{self, HasContext};

use super::classifier::ProgressGenre;
use super::scene::sprites::{Sprite, SPRITE_FLOATS};
use super::scene::{Picture, ROW_LEN, ROWS};

const COMMON: &str = include_str!("shaders/common.glsl");
const SPRITE_VERT: &str = include_str!("shaders/sprite.vert");
const SPRITE_FRAG: &str = include_str!("shaders/sprite.frag");

/// One shader per style, in the order of [`ProgressGenre::ALL`].
const BODIES: [&str; ProgressGenre::ALL.len()] = [
    include_str!("shaders/01_vine.frag"),
    include_str!("shaders/02_piano.frag"),
    include_str!("shaders/03_lava.frag"),
    include_str!("shaders/04_electric.frag"),
    include_str!("shaders/05_water.frag"),
    include_str!("shaders/06_tube.frag"),
    include_str!("shaders/07_bass.frag"),
    include_str!("shaders/08_laser.frag"),
    include_str!("shaders/09_meadow.frag"),
    include_str!("shaders/10_stars.frag"),
    include_str!("shaders/11_pixel.frag"),
    include_str!("shaders/12_goth.frag"),
    include_str!("shaders/13_candy.frag"),
];

/// Covers the whole viewport and hands the position in points to the style's shader.
const BODY_VERT: &str = r"
uniform vec4 u[12];
out vec2 v_p;
void main() {
    vec2 c = vec2(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0);
    gl_Position = vec4(c, 0.0, 1.0);
    vec2 t = c * 0.5 + 0.5;
    v_p = vec2(mix(-u[0].w, u[0].x + u[0].w, t.x), mix(-u[0].z, u[0].y, t.y));
}
";

pub const UNIFORMS: usize = 12;
/// Texels per row of the sprite texture; a sprite takes three.
const SPRITE_ROW: usize = 510;
const SPRITE_ROWS: usize = 32;
const MAX_SPRITES: usize = SPRITE_ROW / 3 * SPRITE_ROWS;

/// One draw of the bar.
#[derive(Clone)]
pub struct Frame {
    pub genre: ProgressGenre,
    pub pic: Arc<Picture>,
    /// Changes whenever `pic` does, so an unchanged picture is not uploaded again.
    pub serial: u64,
    /// Always on top: the playhead.
    pub over: Vec<Sprite>,
    pub uniforms: [[f32; 4]; UNIFORMS],
}

struct Program {
    id: glow::Program,
    uniforms: Option<glow::UniformLocation>,
    base: Option<glow::UniformLocation>,
}

/// A texture that grows with what is uploaded into it.
struct Canvas {
    id: glow::Texture,
    size: [usize; 2],
}

struct Resources {
    header: &'static str,
    vao: glow::VertexArray,
    rows: glow::Texture,
    sprites: glow::Texture,
    field: Canvas,
    pixels: Canvas,
    sprite_program: Program,
    /// `None`: not needed yet. `Some(None)`: does not compile on this machine.
    bodies: [Option<Option<Program>>; BODIES.len()],
    uploaded: u64,
    instances: Vec<Sprite>,
    halves: Vec<u16>,
}

/// Shared handle that creates its GL objects lazily on the render thread.
#[derive(Default)]
pub struct Gpu {
    state: Mutex<State>,
}

#[derive(Default)]
enum State {
    #[default]
    Fresh,
    Ready(Box<Resources>),
    Failed,
}

impl Gpu {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn paint(&self, gl: &glow::Context, frame: &Frame) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(*state, State::Fresh) {
            *state = match unsafe { Resources::new(gl) } {
                Ok(res) => State::Ready(Box::new(res)),
                Err(err) => {
                    tracing::error!("custom progress bar needs newer graphics drivers: {err}");
                    State::Failed
                }
            };
        }
        if let State::Ready(res) = &mut *state {
            unsafe { res.draw(gl, frame) };
        }
    }

    /// Releases the GL objects on window exit.
    pub fn destroy(&self, gl: &glow::Context) {
        let state = std::mem::take(&mut *self.state.lock().unwrap_or_else(|e| e.into_inner()));
        if let State::Ready(res) = state {
            unsafe {
                for p in res.bodies.into_iter().flatten().flatten().chain([res.sprite_program]) {
                    gl.delete_program(p.id);
                }
                for t in [res.rows, res.sprites, res.field.id, res.pixels.id] {
                    gl.delete_texture(t);
                }
                gl.delete_vertex_array(res.vao);
            }
        }
    }

    /// Creates a paint callback ready to hand to `painter.add(...)`.
    pub fn callback(self: &Arc<Self>, rect: egui::Rect, frame: Frame) -> egui::PaintCallback {
        let gpu = Arc::clone(self);
        egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |_info, painter| {
                gpu.paint(painter.gl(), &frame);
            })),
        }
    }
}

/// Any plain-number slice as bytes for a GL upload.
fn bytes<T: Copy>(values: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast(), std::mem::size_of_val(values)) }
}

/// Converts to a 16-bit float; tiny values become zero.
#[inline]
fn half(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = (bits >> 16) & 0x8000;
    let exp = ((bits >> 23) & 0xFF) as i32 - 112;
    let magnitude = match exp {
        i32::MIN..=0 => 0,
        1..=30 => ((exp as u32) << 10) | ((bits >> 13) & 0x3FF),
        _ => 0x7BFF,
    };
    (sign | magnitude) as u16
}

impl Resources {
    unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        let header = match ShaderVersion::get(gl) {
            ShaderVersion::Es300 | ShaderVersion::Es100 => {
                "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n"
            }
            ShaderVersion::Gl140 | ShaderVersion::Gl120 => "#version 140\n",
        };
        let sprite_program = compile(gl, header, SPRITE_VERT, SPRITE_FRAG)?;
        let vao = gl.create_vertex_array()?;
        let rows = texture(gl, glow::NEAREST)?;
        allocate(gl, glow::RGBA32F, glow::FLOAT, [ROW_LEN, ROWS]);
        let sprites = texture(gl, glow::NEAREST)?;
        allocate(gl, glow::RGBA32F, glow::FLOAT, [SPRITE_ROW, SPRITE_ROWS]);
        Ok(Self {
            header,
            vao,
            rows,
            sprites,
            field: Canvas { id: texture(gl, glow::LINEAR)?, size: [0, 0] },
            pixels: Canvas { id: texture(gl, glow::NEAREST)?, size: [0, 0] },
            sprite_program,
            bodies: Default::default(),
            uploaded: u64::MAX,
            instances: Vec::new(),
            halves: Vec::new(),
        })
    }

    unsafe fn upload(&mut self, gl: &glow::Context, frame: &Frame) {
        let pic = &frame.pic;
        self.instances.clear();
        let room = MAX_SPRITES - frame.over.len();
        let back = pic.back.len().min(room);
        self.instances.extend_from_slice(&pic.back[..back]);
        self.instances.extend(pic.front.iter().take(room - back));
        self.instances.extend_from_slice(&frame.over);
        // Whole texture rows only.
        const PER_ROW: usize = SPRITE_ROW / 3;
        let lines = self.instances.len().div_ceil(PER_ROW);
        self.instances.resize(lines * PER_ROW, Sprite::default());
        if lines > 0 {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.sprites));
            write(gl, glow::FLOAT, [SPRITE_ROW, lines], bytes(&self.instances));
        }
        if frame.serial == self.uploaded {
            return;
        }
        self.uploaded = frame.serial;
        if !pic.rows.is_empty() {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.rows));
            write(gl, glow::FLOAT, [ROW_LEN, pic.rows.len() / ROW_LEN], bytes(&pic.rows));
        }
        if !pic.field.is_empty() {
            self.halves.clear();
            self.halves.extend(pic.field.texels.iter().flatten().map(|v| half(*v)));
            self.field.fill(gl, glow::RGBA16F, glow::HALF_FLOAT, [pic.field.w, pic.field.h], bytes(&self.halves));
        }
        if !pic.pixels.px.is_empty() {
            self.pixels.fill(gl, glow::RGBA8, glow::UNSIGNED_BYTE, [pic.pixels.w, pic.pixels.h], bytes(&pic.pixels.px));
        }
    }

    unsafe fn draw(&mut self, gl: &glow::Context, frame: &Frame) {
        let slot = &mut self.bodies[frame.genre.index()];
        if slot.is_none() {
            let source = BODIES[frame.genre.index()];
            *slot = Some(match compile(gl, self.header, BODY_VERT, source) {
                Ok(p) => Some(p),
                Err(err) => {
                    tracing::error!(style = ?frame.genre, "progress bar shader failed: {err}");
                    None
                }
            });
        }
        gl.active_texture(glow::TEXTURE0);
        self.upload(gl, frame);

        // Premultiplied alpha: solid things cover what is behind them, light only adds.
        gl.enable(glow::BLEND);
        gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
        gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ONE_MINUS_DST_ALPHA, glow::ONE);
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::CULL_FACE);
        gl.bind_vertex_array(Some(self.vao));
        for (unit, tex) in [self.rows, self.field.id, self.pixels.id, self.sprites].into_iter().enumerate() {
            gl.active_texture(glow::TEXTURE0 + unit as u32);
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        }

        let back = frame.pic.back.len().min(MAX_SPRITES - frame.over.len());
        let front = frame.pic.front.len().min(MAX_SPRITES - frame.over.len() - back);
        let uniforms = frame.uniforms.as_flattened();
        let sprites = |from: usize, count: usize| {
            if count > 0 {
                gl.use_program(Some(self.sprite_program.id));
                gl.uniform_4_f32_slice(self.sprite_program.uniforms.as_ref(), uniforms);
                gl.uniform_1_i32(self.sprite_program.base.as_ref(), from as i32);
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, count as i32);
            }
        };
        sprites(0, back);
        if let Some(Some(body)) = &self.bodies[frame.genre.index()] {
            gl.use_program(Some(body.id));
            gl.uniform_4_f32_slice(body.uniforms.as_ref(), uniforms);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
        sprites(back, front + frame.over.len());

        for unit in (0..4).rev() {
            gl.active_texture(glow::TEXTURE0 + unit);
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }
}

impl Canvas {
    unsafe fn fill(&mut self, gl: &glow::Context, format: u32, kind: u32, size: [usize; 2], data: &[u8]) {
        gl.bind_texture(glow::TEXTURE_2D, Some(self.id));
        if self.size != size {
            self.size = size;
            allocate(gl, format, kind, size);
        }
        write(gl, kind, size, data);
    }
}

unsafe fn texture(gl: &glow::Context, filter: u32) -> Result<glow::Texture, String> {
    let id = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(id));
    for (key, value) in [
        (glow::TEXTURE_MIN_FILTER, filter),
        (glow::TEXTURE_MAG_FILTER, filter),
        (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
        (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
    ] {
        gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
    }
    Ok(id)
}

unsafe fn allocate(gl: &glow::Context, format: u32, kind: u32, size: [usize; 2]) {
    let (w, h) = (size[0] as i32, size[1] as i32);
    gl.tex_image_2d(glow::TEXTURE_2D, 0, format as i32, w, h, 0, glow::RGBA, kind, glow::PixelUnpackData::Slice(None));
}

unsafe fn write(gl: &glow::Context, kind: u32, size: [usize; 2], data: &[u8]) {
    let (w, h) = (size[0] as i32, size[1] as i32);
    let data = glow::PixelUnpackData::Slice(Some(data));
    gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, w, h, glow::RGBA, kind, data);
}

unsafe fn compile(gl: &glow::Context, header: &str, vert: &str, frag: &str) -> Result<Program, String> {
    let stage = |kind, source: String| -> Result<glow::Shader, String> {
        let shader = gl.create_shader(kind)?;
        gl.shader_source(shader, &source);
        gl.compile_shader(shader);
        if gl.get_shader_compile_status(shader) {
            return Ok(shader);
        }
        let log = gl.get_shader_info_log(shader);
        gl.delete_shader(shader);
        Err(log)
    };
    let vs = stage(glow::VERTEX_SHADER, format!("{header}{vert}"))?;
    let fs = stage(glow::FRAGMENT_SHADER, format!("{header}{COMMON}\n#line 1\n{frag}")).inspect_err(|_| gl.delete_shader(vs))?;
    let id = gl.create_program()?;
    for s in [vs, fs] {
        gl.attach_shader(id, s);
    }
    gl.link_program(id);
    for s in [vs, fs] {
        gl.detach_shader(id, s);
        gl.delete_shader(s);
    }
    if !gl.get_program_link_status(id) {
        let log = gl.get_program_info_log(id);
        gl.delete_program(id);
        return Err(log);
    }
    gl.use_program(Some(id));
    for (unit, name) in ["u_rows", "u_field", "u_pixels", "u_sprites"].into_iter().enumerate() {
        gl.uniform_1_i32(gl.get_uniform_location(id, name).as_ref(), unit as i32);
    }
    gl.use_program(None);
    Ok(Program { id, uniforms: gl.get_uniform_location(id, "u"), base: gl.get_uniform_location(id, "u_base") })
}

const _: () = assert!(std::mem::size_of::<Sprite>() == SPRITE_FLOATS * 4);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats_round_trip() {
        let back = |h: u16| {
            let (sign, exp, frac) = (h >> 15, i32::from(h >> 10 & 31), f32::from(h & 1023) / 1024.0);
            let v = if exp == 0 { 0.0 } else { (1.0 + frac) * 2f32.powi(exp - 15) };
            if sign == 1 { -v } else { v }
        };
        for v in [0.0, 0.5, 1.0, -1.0, 0.123, 3.75, -260.0, 1234.5] {
            assert!((back(half(v)) - v).abs() <= v.abs() * 0.001, "{v}");
        }
        assert_eq!(half(1e-7), 0);
        assert!(back(half(1e9)) > 60_000.0);
    }
}
