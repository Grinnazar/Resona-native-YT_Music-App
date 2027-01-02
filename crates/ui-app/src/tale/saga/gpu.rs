//! Shows a [`Film`] with OpenGL 3.1 or GLES 3.0. A large lamp shines on layers of paper: what it sees
//! is drawn first, and that gives every sheet its soft shadow on the ones behind it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use eframe::egui_glow::{self, ShaderVersion};
use eframe::glow::{self, HasContext};

use super::film::{self, Film, LIGHTS, Piece, V3, Way};
use super::grain;
use super::paper::{Corner, Model};
use crate::theme::SceneResolution;

const COMMON: &str = include_str!("shaders/common.glsl");
const FULL: &str = include_str!("shaders/full.vert");
const SHEET: [&str; 2] = [include_str!("shaders/sheet.vert"), include_str!("shaders/sheet.frag")];

/// Every shader; those for sheets come once for the picture, once for shadows and once for the way they face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Work {
    Stiff,
    Half,
    Chain,
    StiffShape,
    HalfShape,
    ChainShape,
    StiffFace,
    HalfFace,
    ChainFace,
    Near,
    Shade,
    Bit,
    Glow,
    Shrink,
    Grow,
    Finish,
}

const WORKS: usize = 16;

impl Work {
    fn source(self) -> (&'static str, [&'static str; 2]) {
        match self {
            Work::Stiff => ("", SHEET),
            Work::Half => ("#define HALF\n", SHEET),
            Work::Chain => ("#define CHAIN\n", SHEET),
            Work::StiffShape => ("#define DEPTH\n", SHEET),
            Work::HalfShape => ("#define HALF\n#define DEPTH\n", SHEET),
            Work::ChainShape => ("#define CHAIN\n#define DEPTH\n", SHEET),
            Work::StiffFace => ("#define FACE\n", SHEET),
            Work::HalfFace => ("#define HALF\n#define FACE\n", SHEET),
            Work::ChainFace => ("#define CHAIN\n#define FACE\n", SHEET),
            Work::Near => ("", [FULL, include_str!("shaders/near.frag")]),
            Work::Shade => ("", [FULL, include_str!("shaders/shade.frag")]),
            Work::Bit => ("", [include_str!("shaders/bit.vert"), include_str!("shaders/bit.frag")]),
            Work::Glow => ("", [include_str!("shaders/glow.vert"), include_str!("shaders/glow.frag")]),
            Work::Shrink => ("", [FULL, include_str!("shaders/shrink.frag")]),
            Work::Grow => ("", [FULL, include_str!("shaders/grow.frag")]),
            Work::Finish => ("", [FULL, include_str!("shaders/finish.frag")]),
        }
    }
}

/// Textures in the order of their units.
const TEXTURES: [&str; 7] = ["u_paper", "u_data", "u_shadow", "u_near", "u_depth", "u_a", "u_b"];
/// Numbers that every shader knows, see `common.glsl`.
const NUMBERS: usize = 50;
type Numbers = [[f32; 4]; NUMBERS];
/// Texels in one row of the data texture, and the most rows.
const ROW: usize = 256;
const MOST_ROWS: usize = 256;
/// Rows of four numbers that fit on the graphics card for one picture.
pub const ROOM: usize = ROW * MOST_ROWS;
/// Steps of the glow, each half as large.
const STEPS: usize = 6;
/// The scene is painted with at most this many pixels and then enlarged, unless somebody asks for more:
/// all of them on a screen of 1920 x 1200.
const MOST_PIXELS: f32 = 2_310_000.0;
/// Size of the picture that the lamp sees.
const SHADOW: [i32; 2] = [1536, 1152];
/// Pictures after which a model nobody uses is forgotten.
const FORGET: u64 = 150;

type Spot = Option<glow::UniformLocation>;

struct Program {
    id: glow::Program,
    numbers: Spot,
    own: Spot,
    base: Spot,
    step: Spot,
}

struct Known {
    /// Kept, so that nothing else can get the same address.
    _model: Arc<Model>,
    vao: glow::VertexArray,
    buffers: [glow::Buffer; 2],
    count: i32,
    used: u64,
}

struct Target {
    fbo: glow::Framebuffer,
    texture: glow::Texture,
    w: i32,
    h: i32,
}

/// Everything whose size depends on the window.
struct Room {
    w: i32,
    h: i32,
    /// Painted with several samples per pixel, then smoothed into `shot`.
    many: glow::Framebuffer,
    many_parts: [glow::Renderbuffer; 2],
    shot: Target,
    /// Half as large: how far away everything is, which way it faces, and how much light gets there.
    depth: Target,
    facing: glow::Texture,
    light: Target,
    steps: Vec<Target>,
}

/// Measures how long the graphics card takes. Only for the workbench.
#[derive(Default)]
struct Watch {
    queries: Vec<glow::Query>,
    running: std::collections::VecDeque<glow::Query>,
}

struct Resources {
    header: &'static str,
    empty: glow::VertexArray,
    data: glow::Texture,
    rows: usize,
    paper: glow::Texture,
    shadow: Target,
    near: Target,
    programs: [Option<Option<Program>>; WORKS],
    room: Option<Room>,
    known: HashMap<*const Model, Known>,
    shown: u64,
    packed: Vec<[f32; 4]>,
    /// Where shreds and lights begin in the data texture.
    starts: [usize; 2],
    samples: i32,
    format: u32,
    watch: Option<Watch>,
}

// The addresses are only compared, never followed.
unsafe impl Send for Resources {}

#[derive(Default)]
enum State {
    #[default]
    Fresh,
    Ready(Box<Resources>),
    Failed,
}

/// Creates its GL objects the first time something is shown.
#[derive(Default)]
pub struct Gpu(Mutex<State>);

impl Gpu {
    fn paint(&self, painter: &egui_glow::Painter, film: &Film, size: [i32; 2], sharp: f32) {
        let gl: &glow::Context = painter.gl();
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        // Whoever draws next expects to find the screen as it was.
        let screen = unsafe { gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING) };
        if matches!(*state, State::Fresh) {
            *state = match unsafe { Resources::new(gl, film) } {
                Ok(res) => State::Ready(Box::new(res)),
                Err(err) => {
                    tracing::error!("the paper story needs newer graphics drivers: {err}");
                    State::Failed
                }
            };
        }
        if let State::Ready(res) = &mut *state {
            if let Err(err) = unsafe { res.show(gl, film, screen, size, sharp) } {
                tracing::error!("the paper story stops: {err}");
                if let State::Ready(res) = std::mem::replace(&mut *state, State::Failed) {
                    unsafe { res.destroy(gl) };
                }
            }
        }
        unsafe { gl.bind_framebuffer(glow::FRAMEBUFFER, screen) };
    }

    pub fn failed(&self) -> bool {
        matches!(*self.0.lock().unwrap_or_else(|e| e.into_inner()), State::Failed)
    }

    /// Frees everything on the graphics card. It comes back when it is needed again.
    pub fn destroy(&self, gl: &glow::Context) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(*state, State::Ready(_)) {
            if let State::Ready(res) = std::mem::take(&mut *state) {
                unsafe { res.destroy(gl) };
            }
        }
    }

    /// `able`: size of the picture along one side that this machine can do, if nobody has asked for another.
    pub fn callback(self: &Arc<Self>, rect: egui::Rect, film: Arc<Film>, resolution: SceneResolution, able: f32) -> egui::PaintCallback {
        let gpu = Arc::clone(self);
        egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                let v = info.viewport_in_pixels();
                let most = (MOST_PIXELS / (v.width_px * v.height_px).max(1) as f32).sqrt().min(1.0);
                let sharp = resolution.share(v.height_px as f32).unwrap_or(most * able);
                gpu.paint(painter, &film, [v.width_px, v.height_px], sharp);
            })),
        }
    }

    /// Frees everything at the next chance the painter gets.
    pub fn retire(self: &Arc<Self>, rect: egui::Rect) -> egui::PaintCallback {
        let gpu = Arc::clone(self);
        egui::PaintCallback { rect, callback: Arc::new(egui_glow::CallbackFn::new(move |_, painter| gpu.destroy(painter.gl()))) }
    }
}

fn bytes<T: Copy>(values: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast(), std::mem::size_of_val(values)) }
}

/// The same numbers as rows of four.
fn rows<T: Copy>(values: &[T]) -> &[[f32; 4]] {
    const { assert!(std::mem::size_of::<T>().is_multiple_of(16)) };
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast(), std::mem::size_of_val(values) / 16) }
}

unsafe fn texture(gl: &glow::Context, target: u32, small: u32, wrap: u32) -> Result<glow::Texture, String> {
    let id = gl.create_texture()?;
    gl.bind_texture(target, Some(id));
    let large = if small == glow::NEAREST { glow::NEAREST } else { glow::LINEAR };
    for (key, value) in [(glow::TEXTURE_MIN_FILTER, small), (glow::TEXTURE_MAG_FILTER, large), (glow::TEXTURE_WRAP_S, wrap), (glow::TEXTURE_WRAP_T, wrap)] {
        gl.tex_parameter_i32(target, key, value as i32);
    }
    Ok(id)
}

unsafe fn whole(gl: &glow::Context, what: &str) -> Result<(), String> {
    match gl.check_framebuffer_status(glow::FRAMEBUFFER) {
        glow::FRAMEBUFFER_COMPLETE => Ok(()),
        s => Err(format!("{what} cannot be painted on ({s:#x})")),
    }
}

impl Known {
    unsafe fn new(gl: &glow::Context, model: &Arc<Model>) -> Result<Self, String> {
        let vao = gl.create_vertex_array()?;
        let buffers = [gl.create_buffer()?, gl.create_buffer()?];
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffers[0]));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&model.corners), glow::STATIC_DRAW);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(buffers[1]));
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes(&model.triangles), glow::STATIC_DRAW);
        let size = std::mem::size_of::<Corner>() as i32;
        for (i, (n, kind, at)) in [(3, glow::FLOAT, 0), (4, glow::BYTE, 12), (4, glow::UNSIGNED_BYTE, 16), (4, glow::UNSIGNED_BYTE, 20)].into_iter().enumerate() {
            gl.enable_vertex_attrib_array(i as u32);
            gl.vertex_attrib_pointer_f32(i as u32, n, kind, kind != glow::FLOAT, size, at);
        }
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, None);
        Ok(Self { _model: Arc::clone(model), vao, buffers, count: model.triangles.len() as i32, used: 0 })
    }

    unsafe fn delete(&self, gl: &glow::Context) {
        gl.delete_vertex_array(self.vao);
        for b in self.buffers {
            gl.delete_buffer(b);
        }
    }
}

impl Target {
    unsafe fn new(gl: &glow::Context, w: i32, h: i32, format: u32) -> Result<Self, String> {
        let deep = format == glow::DEPTH_COMPONENT24;
        let texture = texture(gl, glow::TEXTURE_2D, if deep { glow::NEAREST } else { glow::LINEAR }, glow::CLAMP_TO_EDGE)?;
        let (order, kind) = match format {
            glow::DEPTH_COMPONENT24 => (glow::DEPTH_COMPONENT, glow::UNSIGNED_INT),
            glow::RGBA8 => (glow::RGBA, glow::UNSIGNED_BYTE),
            glow::RGBA16F => (glow::RGBA, glow::HALF_FLOAT),
            _ => (glow::RGB, glow::HALF_FLOAT),
        };
        gl.tex_image_2d(glow::TEXTURE_2D, 0, format as i32, w, h, 0, order, kind, glow::PixelUnpackData::Slice(None));
        let fbo = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        let slot = if deep { glow::DEPTH_ATTACHMENT } else { glow::COLOR_ATTACHMENT0 };
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, slot, glow::TEXTURE_2D, Some(texture), 0);
        if deep {
            gl.draw_buffers(&[glow::NONE]);
            gl.read_buffer(glow::NONE);
        }
        Ok(Self { fbo, texture, w, h })
    }

    unsafe fn delete(&self, gl: &glow::Context) {
        gl.delete_framebuffer(self.fbo);
        gl.delete_texture(self.texture);
    }

    unsafe fn bind(&self, gl: &glow::Context) {
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
        gl.viewport(0, 0, self.w, self.h);
    }
}

impl Room {
    unsafe fn new(gl: &glow::Context, w: i32, h: i32, format: u32, samples: i32) -> Result<Self, String> {
        let many = gl.create_framebuffer()?;
        let many_parts = [gl.create_renderbuffer()?, gl.create_renderbuffer()?];
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(many));
        for (part, format, slot) in [(many_parts[0], format, glow::COLOR_ATTACHMENT0), (many_parts[1], glow::DEPTH_COMPONENT24, glow::DEPTH_ATTACHMENT)] {
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(part));
            gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, samples, format, w, h);
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, slot, glow::RENDERBUFFER, Some(part));
        }
        whole(gl, "the scene")?;
        gl.bind_renderbuffer(glow::RENDERBUFFER, None);
        let shot = Target::new(gl, w, h, format)?;
        let depth = Target::new(gl, (w / 2).max(2), (h / 2).max(2), glow::DEPTH_COMPONENT24)?;
        let facing = texture(gl, glow::TEXTURE_2D, glow::NEAREST, glow::CLAMP_TO_EDGE)?;
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGB10_A2 as i32, depth.w, depth.h, 0, glow::RGBA, glow::UNSIGNED_INT_2_10_10_10_REV, glow::PixelUnpackData::Slice(None));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(facing), 0);
        gl.draw_buffers(&[glow::COLOR_ATTACHMENT0]);
        whole(gl, "the depth of the scene")?;
        let light = Target::new(gl, depth.w, depth.h, glow::RGBA16F)?;
        whole(gl, "the light of the scene")?;
        let mut steps = Vec::new();
        for i in 1..=STEPS {
            steps.push(Target::new(gl, (w >> i).max(2), (h >> i).max(2), format)?);
        }
        Ok(Self { w, h, many, many_parts, shot, depth, facing, light, steps })
    }

    unsafe fn delete(&self, gl: &glow::Context) {
        gl.delete_framebuffer(self.many);
        for p in self.many_parts {
            gl.delete_renderbuffer(p);
        }
        for t in [&self.shot, &self.depth, &self.light].into_iter().chain(&self.steps) {
            t.delete(gl);
        }
        gl.delete_texture(self.facing);
    }
}

impl Watch {
    /// Begins to measure; true when `end` has to follow.
    unsafe fn begin(&mut self, gl: &glow::Context) -> bool {
        if !cfg!(feature = "workbench") {
            return false;
        }
        while let Some(q) = self.running.front().copied() {
            if gl.get_query_parameter_u32(q, glow::QUERY_RESULT_AVAILABLE) == 0 {
                break;
            }
            eprintln!("MS {:.2}", gl.get_query_parameter_u32(q, glow::QUERY_RESULT) as f32 / 1e6);
            self.running.pop_front();
            self.queries.push(q);
        }
        if self.running.len() > 3 {
            return false;
        }
        let Some(q) = self.queries.pop().or_else(|| gl.create_query().ok()) else { return false };
        gl.begin_query(glow::TIME_ELAPSED, q);
        self.running.push_back(q);
        true
    }
}

/// What the lamp has to look at, so that everything in the picture gets its shadows.
struct Beam {
    axes: [V3; 3],
    half: [f32; 2],
    mid: [f32; 2],
}

const LAMP_NEAR: f32 = 1.0;
const LAMP_FAR: f32 = 110.0;

fn beam(film: &Film) -> Beam {
    let lamp = &film.lamp;
    let axes = film::axes(lamp.at, lamp.look, 0.0);
    let [r, u, f] = film.eye.axes();
    let [hx, hy] = film.eye.half(film.aspect);
    let mut box_ = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
    for far in [6.0, 12.0, 24.0, 58.0] {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let d = film.eye.at + (f + r * (x * hx) + u * (y * hy)) * far - lamp.at;
            let deep = d.dot(axes[2]).max(1.2);
            let (a, b) = ((d.dot(axes[0]) / deep).clamp(-2.4, 2.4), (d.dot(axes[1]) / deep).clamp(-2.4, 2.4));
            box_ = [box_[0].min(a), box_[1].max(a), box_[2].min(b), box_[3].max(b)];
        }
    }
    Beam {
        axes,
        half: [(box_[1] - box_[0]).max(0.1) * 0.51, (box_[3] - box_[2]).max(0.1) * 0.51],
        mid: [(box_[0] + box_[1]) * 0.5, (box_[2] + box_[3]) * 0.5],
    }
}

/// The two numbers that turn one over the distance into a depth: `a + b / distance`.
fn depth(near: f32, far: f32) -> [f32; 2] {
    [(far + near) / (far - near), -2.0 * far * near / (far - near)]
}

/// All numbers of one picture, in the order of `common.glsl`. `lamp`: seen from there.
fn numbers(film: &Film, size: [f32; 2], beam: &Beam, lamp: bool) -> Numbers {
    let mut g = [[0.0f32; 4]; NUMBERS];
    let rgb = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
    g[0] = [size[0], size[1], film.time, film.seed];
    g[1] = film.sound[0];
    g[2] = film.sound[1];
    g[3..11].copy_from_slice(&film.bands);
    g[11] = film.eye.at.with(0.0);
    g[12] = rgb(film.haze, film.dense);
    g[13] = [film.clear, film.wind, film.lamp.wide, 0.0];
    let m = if lamp { film::matrix(film.lamp.at, beam.axes, beam.half, beam.mid, LAMP_NEAR, LAMP_FAR) } else { film.eye.matrix(film.aspect) };
    for i in 0..4 {
        g[14 + i] = [m[i * 4], m[i * 4 + 1], m[i * 4 + 2], m[i * 4 + 3]];
    }
    g[18] = film.lamp.at.with(0.0);
    g[19] = beam.axes[0].with(0.5 / beam.half[0]);
    g[20] = beam.axes[1].with(0.5 / beam.half[1]);
    g[21] = beam.axes[2].with(0.0);
    let [a, b] = depth(LAMP_NEAR, LAMP_FAR);
    g[22] = [beam.mid[0], beam.mid[1], a, b];
    g[23] = rgb(film.lamp.color, 0.0);
    g[24] = rgb(film.below, 0.0);
    g[25] = rgb(film.above, 0.0);
    let [r, u, f] = film.eye.axes();
    let [hx, hy] = film.eye.half(film.aspect);
    g[26] = r.with(hx);
    g[27] = u.with(hy);
    g[28] = f.with(film.aspect);
    for (i, l) in film.lights.iter().take(LIGHTS).enumerate() {
        g[29 + i * 2] = l.at.with(l.reach);
        g[30 + i * 2] = rgb(l.color, 0.0);
    }
    let l = film.look;
    g[45] = [l.exposure, l.bloom, l.vignette, l.vivid];
    g[46] = rgb(l.ink[0], l.punch);
    g[47] = rgb(l.ink[1], 0.0);
    g[48] = film.title;
    let [a, b] = depth(film::NEAR, film::FAR);
    g[49] = [a, b, 0.0, 0.0];
    g
}

/// How many of the first sheets are the same and can be drawn at once.
fn stack(list: &[&Piece], rows: usize) -> usize {
    let first = list[0];
    list.iter().enumerate().take_while(|(n, p)| Arc::ptr_eq(&p.model, &first.model) && p.row == first.row + n * rows).count().max(1)
}

impl Resources {
    unsafe fn new(gl: &glow::Context, film: &Film) -> Result<Self, String> {
        let old = matches!(ShaderVersion::get(gl), ShaderVersion::Es300 | ShaderVersion::Es100);
        let header = if old {
            "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\nprecision highp sampler2DArray;\nprecision highp sampler2DShadow;\n"
        } else {
            "#version 140\n"
        };
        let empty = gl.create_vertex_array()?;
        gl.active_texture(glow::TEXTURE0);
        let data = texture(gl, glow::TEXTURE_2D, glow::NEAREST, glow::CLAMP_TO_EDGE)?;
        let paper = texture(gl, glow::TEXTURE_2D_ARRAY, glow::LINEAR_MIPMAP_LINEAR, glow::REPEAT)?;
        let side = grain::SIDE as i32;
        gl.tex_image_3d(glow::TEXTURE_2D_ARRAY, 0, glow::RGBA8 as i32, side, side, grain::LAYERS as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(film.grain.texels())));
        gl.generate_mipmap(glow::TEXTURE_2D_ARRAY);
        let can = gl.supported_extensions();
        if can.contains("GL_EXT_texture_filter_anisotropic") || can.contains("GL_ARB_texture_filter_anisotropic") {
            // The path is looked at from the side.
            gl.tex_parameter_f32(glow::TEXTURE_2D_ARRAY, 0x84FE, 4.0);
        }
        let timed = !old || can.contains("GL_EXT_disjoint_timer_query");
        let samples = gl.get_parameter_i32(glow::MAX_SAMPLES).clamp(1, 4);
        // Eleven bits per colour are enough for light and take half the memory.
        let mut format = glow::R11F_G11F_B10F;
        for f in [glow::R11F_G11F_B10F, glow::RGBA16F, glow::RGBA8] {
            format = f;
            let test = Target::new(gl, 8, 8, f)?;
            let good = whole(gl, "test").is_ok();
            test.delete(gl);
            if good {
                break;
            }
        }
        let shadow = Target::new(gl, SHADOW[0], SHADOW[1], glow::DEPTH_COMPONENT24)?;
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL as i32);
        whole(gl, "the shadow")?;
        let near = Target::new(gl, SHADOW[0] / 4, SHADOW[1] / 4, glow::RGBA16F)?;
        whole(gl, "the small shadow")?;
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
        Ok(Self {
            header,
            empty,
            data,
            rows: 0,
            paper,
            shadow,
            near,
            programs: Default::default(),
            room: None,
            known: HashMap::new(),
            shown: u64::MAX,
            packed: Vec::new(),
            starts: [0; 2],
            samples,
            format,
            watch: timed.then(Watch::default),
        })
    }

    unsafe fn destroy(self, gl: &glow::Context) {
        for p in self.programs.into_iter().flatten().flatten() {
            gl.delete_program(p.id);
        }
        for t in [self.data, self.paper] {
            gl.delete_texture(t);
        }
        self.shadow.delete(gl);
        self.near.delete(gl);
        if let Some(room) = &self.room {
            room.delete(gl);
        }
        for k in self.known.values() {
            k.delete(gl);
        }
        for w in self.watch.into_iter() {
            for q in w.queries.into_iter().chain(w.running) {
                gl.delete_query(q);
            }
        }
        gl.delete_vertex_array(self.empty);
    }

    /// Gets a shader ready to draw with these numbers.
    unsafe fn work(&mut self, gl: &glow::Context, work: Work, g: &Numbers) -> Option<[Spot; 3]> {
        let header = self.header;
        let p = self.programs[work as usize]
            .get_or_insert_with(|| match compile(gl, header, work) {
                Ok(p) => Some(p),
                Err(err) => {
                    tracing::error!(?work, "shader does not compile: {err}");
                    None
                }
            })
            .as_ref()?;
        gl.use_program(Some(p.id));
        gl.uniform_4_f32_slice(p.numbers.as_ref(), g.as_flattened());
        Some([p.own, p.base, p.step])
    }

    /// Paints the film, unless it is the same as last time, and puts it on the screen. `sharp`: share of
    /// the pixels along one side that are really painted.
    unsafe fn show(&mut self, gl: &glow::Context, film: &Film, screen: Option<glow::Framebuffer>, size: [i32; 2], sharp: f32) -> Result<(), String> {
        let mut box_ = [0; 4];
        let mut view = [0; 4];
        gl.get_parameter_i32_slice(glow::SCISSOR_BOX, &mut box_);
        gl.get_parameter_i32_slice(glow::VIEWPORT, &mut view);
        if size[0] < 2 || size[1] < 2 {
            return Ok(());
        }
        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::CULL_FACE);
        gl.disable(glow::FRAMEBUFFER_SRGB);
        let fresh = film.serial != self.shown;
        // The same picture once more costs next to nothing and says nothing about the work.
        let measured = fresh && self.watch.as_mut().is_some_and(|w| w.begin(gl));
        let beam = beam(film);
        if fresh {
            self.fit(gl, size.map(|s| ((s as f32 * sharp).round() as i32).max(8)))?;
            self.upload(gl, film)?;
            self.shown = film.serial;
            self.shapes(gl, film, &beam);
            self.scene(gl, film, &beam);
            self.glow(gl, film, &beam);
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
        gl.viewport(view[0], view[1], view[2], view[3]);
        gl.enable(glow::SCISSOR_TEST);
        gl.scissor(box_[0], box_[1], box_[2], box_[3]);
        self.finish(gl, film, &beam, size);
        if measured {
            gl.end_query(glow::TIME_ELAPSED);
        }
        for unit in (0..TEXTURES.len() as u32).rev() {
            gl.active_texture(glow::TEXTURE0 + unit);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
        }
        gl.bind_vertex_array(None);
        gl.use_program(None);
        Ok(())
    }

    /// Makes sure that there is a place to paint this many pixels.
    unsafe fn fit(&mut self, gl: &glow::Context, size: [i32; 2]) -> Result<(), String> {
        if !self.room.as_ref().is_some_and(|r| [r.w, r.h] == size) {
            if let Some(old) = self.room.take() {
                old.delete(gl);
            }
            self.room = Some(Room::new(gl, size[0], size[1], self.format, self.samples)?);
        }
        Ok(())
    }

    /// Brings everything of this picture to the graphics card.
    unsafe fn upload(&mut self, gl: &glow::Context, film: &Film) -> Result<(), String> {
        for p in &film.pieces {
            match self.known.entry(Arc::as_ptr(&p.model)) {
                std::collections::hash_map::Entry::Occupied(mut k) => k.get_mut().used = film.serial,
                std::collections::hash_map::Entry::Vacant(v) => v.insert(Known::new(gl, &p.model)?).used = film.serial,
            }
        }
        self.known.retain(|_, k| {
            let keep = k.used + FORGET > film.serial;
            if !keep {
                k.delete(gl);
            }
            keep
        });
        self.packed.clear();
        self.packed.extend_from_slice(&film.rows);
        self.starts[0] = self.packed.len();
        self.packed.extend_from_slice(rows(&film.bits));
        self.starts[1] = self.packed.len();
        self.packed.extend_from_slice(rows(&film.glows));
        let rows = self.packed.len().div_ceil(ROW).clamp(1, MOST_ROWS);
        self.packed.resize(rows * ROW, [0.0; 4]);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.data));
        if rows > self.rows {
            self.rows = (rows + rows / 4 + 4).min(MOST_ROWS);
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA32F as i32, ROW as i32, self.rows as i32, 0, glow::RGBA, glow::FLOAT, glow::PixelUnpackData::Slice(None));
        }
        let data = glow::PixelUnpackData::Slice(Some(bytes(&self.packed)));
        gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, ROW as i32, rows as i32, glow::RGBA, glow::FLOAT, data);
        Ok(())
    }

    unsafe fn bind(&self, gl: &glow::Context, list: [Option<glow::Texture>; 7]) {
        for (unit, tex) in list.into_iter().enumerate() {
            gl.active_texture(glow::TEXTURE0 + unit as u32);
            gl.bind_texture(if unit == 0 { glow::TEXTURE_2D_ARRAY } else { glow::TEXTURE_2D }, tex);
        }
    }

    /// Whether the depth of the shadow is compared or can be read as it is.
    unsafe fn compare(&self, gl: &glow::Context, yes: bool) {
        gl.active_texture(glow::TEXTURE2);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.shadow.texture));
        let (mode, filter) = if yes { (glow::COMPARE_REF_TO_TEXTURE, glow::LINEAR) } else { (glow::NONE, glow::NEAREST) };
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_MODE, mode as i32);
        for key in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, key, filter as i32);
        }
    }

    unsafe fn sheets(&mut self, gl: &glow::Context, film: &Film, g: &Numbers, works: [Work; 3], lamp: bool) {
        for (way, work, rows) in [(Way::Stiff, works[0], film::STIFF), (Way::Half, works[1], film::HALF), (Way::Chain, works[2], 0)] {
            let list: Vec<&Piece> = film.pieces.iter().filter(|p| p.way == way && (p.casts || !lamp)).collect();
            if list.is_empty() {
                continue;
            }
            let Some([_, base, step]) = self.work(gl, work, g) else { continue };
            gl.uniform_1_i32(step.as_ref(), rows as i32);
            let mut next = 0;
            while let Some(p) = list.get(next) {
                let count = if rows > 0 { stack(&list[next..], rows) } else { 1 };
                next += count;
                let Some(k) = self.known.get(&Arc::as_ptr(&p.model)) else { continue };
                gl.uniform_1_i32(base.as_ref(), p.row as i32);
                gl.bind_vertex_array(Some(k.vao));
                gl.draw_elements_instanced(glow::TRIANGLES, k.count, glow::UNSIGNED_INT, 0, count as i32);
            }
        }
    }

    /// How far away everything is, from the lamp and from the camera, and how much light gets there.
    unsafe fn shapes(&mut self, gl: &glow::Context, film: &Film, beam: &Beam) {
        let Some(room) = &self.room else { return };
        let (depth, size) = (room.depth.fbo, [room.depth.w, room.depth.h]);
        let (light, seen) = (room.light.fbo, [Some(room.depth.texture), Some(room.facing)]);
        gl.enable(glow::DEPTH_TEST);
        gl.depth_func(glow::LEQUAL);
        gl.depth_mask(true);
        gl.disable(glow::BLEND);
        gl.clear_depth_f32(1.0);
        self.bind(gl, [None, Some(self.data), None, None, None, None, None]);
        self.shadow.bind(gl);
        gl.clear(glow::DEPTH_BUFFER_BIT);
        self.sheets(gl, film, &numbers(film, [SHADOW[0] as f32, SHADOW[1] as f32], beam, true), [Work::StiffShape, Work::HalfShape, Work::ChainShape], true);
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(depth));
        gl.viewport(0, 0, size[0], size[1]);
        gl.clear(glow::DEPTH_BUFFER_BIT);
        let g = numbers(film, [size[0] as f32, size[1] as f32], beam, false);
        self.sheets(gl, film, &g, [Work::StiffFace, Work::HalfFace, Work::ChainFace], false);
        gl.disable(glow::DEPTH_TEST);
        self.compare(gl, false);
        self.near.bind(gl);
        self.bind(gl, [None, None, None, None, Some(self.shadow.texture), None, None]);
        if self.work(gl, Work::Near, &g).is_some() {
            gl.bind_vertex_array(Some(self.empty));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
        self.compare(gl, true);
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(light));
        gl.viewport(0, 0, size[0], size[1]);
        self.bind(gl, [None, None, Some(self.shadow.texture), Some(self.near.texture), seen[0], seen[1], None]);
        if self.work(gl, Work::Shade, &g).is_some() {
            gl.bind_vertex_array(Some(self.empty));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    unsafe fn scene(&mut self, gl: &glow::Context, film: &Film, beam: &Beam) {
        let Some(room) = &self.room else { return };
        let (w, h, many, shot, light) = (room.w, room.h, room.many, room.shot.fbo, room.light.texture);
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(many));
        gl.viewport(0, 0, w, h);
        gl.enable(glow::DEPTH_TEST);
        let c = film.haze;
        gl.clear_color(c[0], c[1], c[2], 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        self.bind(gl, [Some(self.paper), Some(self.data), None, None, None, Some(light), None]);
        let g = numbers(film, [w as f32, h as f32], beam, false);
        self.sheets(gl, film, &g, [Work::Stiff, Work::Half, Work::Chain], false);
        let most = |from: usize| ROOM.saturating_sub(from) / 3;
        let bits = film.bits.len().min(most(self.starts[0]));
        if bits > 0 {
            let from = self.starts[0] as i32;
            if let Some([_, base, _]) = self.work(gl, Work::Bit, &g) {
                gl.enable(glow::SAMPLE_ALPHA_TO_COVERAGE);
                gl.uniform_1_i32(base.as_ref(), from);
                gl.bind_vertex_array(Some(self.empty));
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, bits as i32);
                gl.disable(glow::SAMPLE_ALPHA_TO_COVERAGE);
            }
        }
        let glows = film.glows.len().min(most(self.starts[1]));
        if glows > 0 {
            let from = self.starts[1] as i32;
            if let Some([_, base, _]) = self.work(gl, Work::Glow, &g) {
                gl.enable(glow::BLEND);
                gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
                gl.blend_func(glow::ONE, glow::ONE);
                gl.depth_mask(false);
                gl.uniform_1_i32(base.as_ref(), from);
                gl.bind_vertex_array(Some(self.empty));
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, glows as i32);
                gl.depth_mask(true);
                gl.disable(glow::BLEND);
            }
        }
        gl.disable(glow::DEPTH_TEST);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(many));
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(shot));
        gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
    }

    /// A pass over the whole picture that reads one or two others.
    unsafe fn pass(&mut self, gl: &glow::Context, work: Work, g: &Numbers, own: [f32; 4], a: glow::Texture, b: Option<glow::Texture>) {
        self.bind(gl, [None, None, None, None, None, Some(a), b]);
        if let Some([at, ..]) = self.work(gl, work, g) {
            gl.uniform_4_f32_slice(at.as_ref(), &own);
            gl.bind_vertex_array(Some(self.empty));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    /// Light that spills over: ever smaller copies, added up again.
    unsafe fn glow(&mut self, gl: &glow::Context, film: &Film, beam: &Beam) {
        let Some(room) = &self.room else { return };
        let mut source = (room.shot.texture, room.w, room.h);
        let steps: Vec<_> = room.steps.iter().map(|t| (t.fbo, t.texture, t.w, t.h)).collect();
        let g = numbers(film, [room.w as f32, room.h as f32], beam, false);
        for (i, (fbo, texture, w, h)) in steps.iter().enumerate() {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(*fbo));
            gl.viewport(0, 0, *w, *h);
            self.pass(gl, Work::Shrink, &g, [1.0 / source.1 as f32, 1.0 / source.2 as f32, i as f32, 0.0], source.0, None);
            source = (*texture, *w, *h);
        }
        gl.enable(glow::BLEND);
        gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
        gl.blend_func(glow::ONE, glow::ONE);
        for i in (1..steps.len()).rev() {
            let (fbo, _, w, h) = steps[i - 1];
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.viewport(0, 0, w, h);
            self.pass(gl, Work::Grow, &g, [1.0 / steps[i].2 as f32, 1.0 / steps[i].3 as f32, i as f32, 0.0], steps[i].1, None);
        }
        gl.disable(glow::BLEND);
    }

    unsafe fn finish(&mut self, gl: &glow::Context, film: &Film, beam: &Beam, size: [i32; 2]) {
        let Some(room) = &self.room else { return };
        let (a, b, own) = (room.shot.texture, room.steps[0].texture, [size[0] as f32, size[1] as f32, 0.0, 0.0]);
        let g = numbers(film, [room.w as f32, room.h as f32], beam, false);
        gl.disable(glow::BLEND);
        gl.disable(glow::DEPTH_TEST);
        self.pass(gl, Work::Finish, &g, own, a, Some(b));
    }
}

unsafe fn compile(gl: &glow::Context, header: &str, work: Work) -> Result<Program, String> {
    let (defines, [vert, frag]) = work.source();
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
    let vs = stage(glow::VERTEX_SHADER, format!("{header}{defines}{COMMON}\n#line 1\n{vert}"))?;
    let fs = stage(glow::FRAGMENT_SHADER, format!("{header}{defines}{COMMON}\n#line 1\n{frag}")).inspect_err(|_| gl.delete_shader(vs))?;
    let id = gl.create_program()?;
    for s in [vs, fs] {
        gl.attach_shader(id, s);
    }
    for i in 0..4 {
        gl.bind_attrib_location(id, i, &format!("a_{i}"));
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
    for (unit, name) in TEXTURES.into_iter().enumerate() {
        gl.uniform_1_i32(gl.get_uniform_location(id, name).as_ref(), unit as i32);
    }
    Ok(Program { id, numbers: gl.get_uniform_location(id, "g"), own: gl.get_uniform_location(id, "own"), base: gl.get_uniform_location(id, "u_base"), step: gl.get_uniform_location(id, "u_step") })
}
