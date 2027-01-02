//! Shows a [`Film`] with OpenGL 3.1 or GLES 3.0: real light, a wet floor that mirrors, and glow.
//! Shaders are compiled and places are uploaded when they are needed for the first time.

use std::sync::{Arc, Mutex};

use eframe::egui_glow::{self, ShaderVersion};
use eframe::glow::{self, HasContext};

use super::film::{Block, Figure, Film, Glow, Shot, GROUPS, HEAD, LIGHTS};
use super::model::{Library, Mesh, Model, Stage, CORNER, PRINT, TILE, TILES};
use super::space::V3;
use crate::tale::heavens::press;
use crate::theme::SceneResolution;

const COMMON: &str = include_str!("shaders/common.glsl");
const LIGHTING: &str = include_str!("shaders/light.glsl");
const FULL: &str = include_str!("shaders/full.vert");

/// Every shader and the textures and numbers it may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Work {
    Set,
    Figure,
    Block,
    Glow,
    Sky,
    Turn,
    Shrink,
    Grow,
    Finish,
    Shape,
}

const WORKS: usize = 10;

impl Work {
    /// In the order of their numbers.
    const ALL: [Work; WORKS] = [Work::Set, Work::Figure, Work::Block, Work::Glow, Work::Sky, Work::Turn, Work::Shrink, Work::Grow, Work::Finish, Work::Shape];

    fn source(self) -> [&'static str; 2] {
        match self {
            Work::Set => [include_str!("shaders/set.vert"), include_str!("shaders/set.frag")],
            Work::Figure => [include_str!("shaders/figure.vert"), include_str!("shaders/figure.frag")],
            Work::Block => [include_str!("shaders/block.vert"), include_str!("shaders/block.frag")],
            Work::Glow => [include_str!("shaders/glow.vert"), include_str!("shaders/glow.frag")],
            Work::Sky => [FULL, include_str!("shaders/sky.frag")],
            Work::Turn => [FULL, include_str!("shaders/turn.frag")],
            Work::Shrink => [FULL, include_str!("shaders/shrink.frag")],
            Work::Grow => [FULL, include_str!("shaders/grow.frag")],
            Work::Finish => [FULL, include_str!("shaders/finish.frag")],
            Work::Shape => [include_str!("shaders/shape.vert"), include_str!("shaders/shape.frag")],
        }
    }
}

/// Textures in the order of their units.
const TEXTURES: [&str; 8] = ["u_tiles", "u_light", "u_print", "u_data", "u_noise", "u_mirror", "u_cover", "u_other"];
/// Numbers that every shader knows, see `common.glsl`.
const NUMBERS: usize = 107;
/// Texels in one row of the data texture, and the most rows.
const ROW: usize = 256;
const MOST_ROWS: usize = 384;
/// Steps of the glow, each half as large.
const STEPS: usize = 6;
/// The scene is painted with at most this many pixels and then enlarged, unless somebody asks for more.
const MOST_PIXELS: f32 = 1_640_000.0;
/// The graphics card may take this long for one picture, in milliseconds.
const BUDGET: f32 = 10.5;

/// Rows of four numbers that fit on the graphics card for one picture.
#[cfg(test)]
pub const ROOM: usize = ROW * MOST_ROWS;

/// Where a shader keeps one of its numbers; nothing if it has no use for it.
type Spot = Option<glow::UniformLocation>;

struct Program {
    id: glow::Program,
    numbers: Spot,
    own: Spot,
    base: Spot,
    step: Spot,
}

struct Shape {
    vao: glow::VertexArray,
    buffers: [glow::Buffer; 2],
    lo: V3,
    size: V3,
    kind: u32,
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
    /// Painted with several samples per pixel, then smoothed into `shots`.
    many: glow::Framebuffer,
    many_parts: [glow::Renderbuffer; 2],
    shots: [Target; 2],
    turn: Target,
    mirror: Target,
    mirror_depth: glow::Renderbuffer,
    steps: Vec<Target>,
}

struct Placed {
    stage: Arc<Stage>,
    shape: Shape,
    light: glow::Texture,
    used: u64,
}

struct Known {
    model: Arc<Model>,
    shape: Shape,
}

/// How long the graphics card takes, and what follows from it.
#[derive(Default)]
struct Watch {
    queries: Vec<glow::Query>,
    running: std::collections::VecDeque<glow::Query>,
    ms: f32,
}

struct Resources {
    header: &'static str,
    empty: glow::VertexArray,
    data: glow::Texture,
    rows: usize,
    noise: glow::Texture,
    tiles: glow::Texture,
    print: glow::Texture,
    black: glow::Texture,
    programs: [Option<Option<Program>>; WORKS],
    room: Option<Room>,
    placed: Vec<Placed>,
    known: Vec<Known>,
    shown: u64,
    packed: Vec<[f32; 4]>,
    /// Where the things of both shots begin in the data texture.
    starts: [[usize; 4]; 2],
    samples: i32,
    format: u32,
    /// Share of the pixels that is really painted.
    scale: f32,
    watch: Option<Watch>,
    slow: u32,
}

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
    fn paint(&self, painter: &egui_glow::Painter, film: &Film, library: &Library, cover: Option<glow::Texture>, size: [i32; 2], resolution: SceneResolution) {
        let gl: &glow::Context = painter.gl();
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(*state, State::Fresh) {
            *state = match unsafe { Resources::new(gl, library) } {
                Ok(res) => State::Ready(Box::new(res)),
                Err(err) => {
                    tracing::error!("the neon story needs newer graphics drivers: {err}");
                    State::Failed
                }
            };
        }
        if let State::Ready(res) = &mut *state {
            if let Err(err) = unsafe { res.show(gl, film, cover, size, resolution) } {
                tracing::error!("the neon story stops: {err}");
                if let State::Ready(res) = std::mem::replace(&mut *state, State::Failed) {
                    unsafe { res.destroy(gl) };
                }
            }
        }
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

    pub fn callback(self: &Arc<Self>, rect: egui::Rect, film: Arc<Film>, library: Arc<Library>, cover: Option<egui::TextureId>, resolution: SceneResolution) -> egui::PaintCallback {
        let gpu = Arc::clone(self);
        egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                let cover = cover.and_then(|id| painter.texture(id));
                let v = info.viewport_in_pixels();
                gpu.paint(painter, &film, &library, cover, [v.width_px, v.height_px], resolution);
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

/// Layout of the corners: which of the eight numbers are how large, counted, and where they lie.
const SET_LAYOUT: &[(i32, u32, bool, i32)] = &[
    (4, glow::UNSIGNED_SHORT, true, 0),
    (4, glow::UNSIGNED_BYTE, false, 8),
    (4, glow::UNSIGNED_SHORT, true, 12),
    (4, glow::UNSIGNED_BYTE, true, 20),
    (4, glow::UNSIGNED_BYTE, true, 24),
    (4, glow::UNSIGNED_BYTE, true, 28),
];
const FIGURE_LAYOUT: &[(i32, u32, bool, i32)] = &[
    (4, glow::UNSIGNED_SHORT, true, 0),
    (4, glow::UNSIGNED_BYTE, false, 8),
    (2, glow::UNSIGNED_SHORT, true, 12),
    (4, glow::UNSIGNED_BYTE, true, 16),
    (4, glow::UNSIGNED_BYTE, true, 20),
    (4, glow::UNSIGNED_BYTE, false, 24),
    (4, glow::UNSIGNED_BYTE, true, 28),
];

impl Shape {
    unsafe fn new(gl: &glow::Context, mesh: &Mesh, layout: &[(i32, u32, bool, i32)]) -> Result<Self, String> {
        let vao = gl.create_vertex_array()?;
        let buffers = [gl.create_buffer()?, gl.create_buffer()?];
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffers[0]));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &mesh.corners, glow::STATIC_DRAW);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(buffers[1]));
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, &mesh.triangles, glow::STATIC_DRAW);
        for (i, (n, kind, unit, at)) in layout.iter().enumerate() {
            gl.enable_vertex_attrib_array(i as u32);
            gl.vertex_attrib_pointer_f32(i as u32, *n, *kind, *unit, CORNER as i32, *at);
        }
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, None);
        Ok(Self { vao, buffers, lo: mesh.lo, size: mesh.hi - mesh.lo, kind: if mesh.wide { glow::UNSIGNED_INT } else { glow::UNSIGNED_SHORT } })
    }

    unsafe fn delete(&self, gl: &glow::Context) {
        gl.delete_vertex_array(self.vao);
        for b in self.buffers {
            gl.delete_buffer(b);
        }
    }

    fn bytes_per(&self) -> usize {
        if self.kind == glow::UNSIGNED_INT { 4 } else { 2 }
    }
}

impl Target {
    unsafe fn new(gl: &glow::Context, w: i32, h: i32, format: u32, small: u32) -> Result<Self, String> {
        let texture = texture(gl, glow::TEXTURE_2D, small, glow::CLAMP_TO_EDGE)?;
        let (order, kind) = if format == glow::RGBA8 { (glow::RGBA, glow::UNSIGNED_BYTE) } else if format == glow::RGBA16F { (glow::RGBA, glow::HALF_FLOAT) } else { (glow::RGB, glow::HALF_FLOAT) };
        gl.tex_image_2d(glow::TEXTURE_2D, 0, format as i32, w, h, 0, order, kind, glow::PixelUnpackData::Slice(None));
        if small == glow::LINEAR_MIPMAP_LINEAR {
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, 4);
            gl.generate_mipmap(glow::TEXTURE_2D);
        }
        let fbo = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(texture), 0);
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

/// Rows of numbers that one figure takes.
fn rows_of(f: &Figure) -> usize {
    HEAD + 3 * f.model.binds.len()
}

/// How many of the first figures are the same and can be drawn at once. Fur has to be alone.
fn crowd(list: &[Figure]) -> usize {
    let Some(f) = list.first() else { return 1 };
    if f.model.parts.iter().any(|p| p.surface == "fur") {
        return 1;
    }
    let rows = rows_of(f);
    list.iter().enumerate().take_while(|(n, o)| Arc::ptr_eq(&o.model, &f.model) && o.from == f.from + n * rows).count().max(1)
}

unsafe fn whole(gl: &glow::Context, what: &str) -> Result<(), String> {
    match gl.check_framebuffer_status(glow::FRAMEBUFFER) {
        glow::FRAMEBUFFER_COMPLETE => Ok(()),
        s => Err(format!("{what} cannot be painted on ({s:#x})")),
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
        let half = |v: i32| (v / 2).max(1);
        let mirror = Target::new(gl, half(w), half(h), format, glow::LINEAR_MIPMAP_LINEAR)?;
        let mirror_depth = gl.create_renderbuffer()?;
        gl.bind_renderbuffer(glow::RENDERBUFFER, Some(mirror_depth));
        gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT24, half(w), half(h));
        gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(mirror_depth));
        whole(gl, "the mirror")?;
        gl.bind_renderbuffer(glow::RENDERBUFFER, None);
        let full = || Target::new(gl, w, h, format, glow::LINEAR);
        let mut steps = Vec::new();
        for i in 1..=STEPS {
            steps.push(Target::new(gl, (w >> i).max(2), (h >> i).max(2), format, glow::LINEAR)?);
        }
        Ok(Self { w, h, many, many_parts, shots: [full()?, full()?], turn: full()?, mirror, mirror_depth, steps })
    }

    unsafe fn delete(&self, gl: &glow::Context) {
        gl.delete_framebuffer(self.many);
        for p in self.many_parts.iter().chain([&self.mirror_depth]) {
            gl.delete_renderbuffer(*p);
        }
        for t in self.shots.iter().chain([&self.turn, &self.mirror]).chain(&self.steps) {
            t.delete(gl);
        }
    }
}

impl Watch {
    /// Begins to measure; true when `end` has to follow.
    unsafe fn begin(&mut self, gl: &glow::Context) -> bool {
        while let Some(q) = self.running.front().copied() {
            if gl.get_query_parameter_u32(q, glow::QUERY_RESULT_AVAILABLE) == 0 {
                break;
            }
            let ms = gl.get_query_parameter_u32(q, glow::QUERY_RESULT) as f32 / 1e6;
            self.ms = if self.ms == 0.0 { ms } else { self.ms * 0.9 + ms * 0.1 };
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

impl Resources {
    unsafe fn new(gl: &glow::Context, library: &Library) -> Result<Self, String> {
        let old = matches!(ShaderVersion::get(gl), ShaderVersion::Es300 | ShaderVersion::Es100);
        let header = if old {
            "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\nprecision highp sampler2DArray;\n"
        } else {
            "#version 140\n"
        };
        let paper = library.paper().ok_or("the surfaces are missing")?;
        let empty = gl.create_vertex_array()?;
        gl.active_texture(glow::TEXTURE0);
        let data = texture(gl, glow::TEXTURE_2D, glow::NEAREST, glow::CLAMP_TO_EDGE)?;
        let noise = texture(gl, glow::TEXTURE_2D, glow::LINEAR_MIPMAP_LINEAR, glow::REPEAT)?;
        let grain = press::noise();
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA16F as i32, 256, 256, 0, glow::RGBA, glow::FLOAT, glow::PixelUnpackData::Slice(Some(bytes(&grain))));
        gl.generate_mipmap(glow::TEXTURE_2D);
        let print = texture(gl, glow::TEXTURE_2D, glow::LINEAR_MIPMAP_LINEAR, glow::CLAMP_TO_EDGE)?;
        let side = PRINT as i32;
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::SRGB8_ALPHA8 as i32, side, side, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&paper.print)));
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, 5);
        gl.generate_mipmap(glow::TEXTURE_2D);
        let black = texture(gl, glow::TEXTURE_2D, glow::LINEAR, glow::CLAMP_TO_EDGE)?;
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, 1, 1, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&[0, 0, 0, 0])));
        let tiles = texture(gl, glow::TEXTURE_2D_ARRAY, glow::LINEAR_MIPMAP_LINEAR, glow::REPEAT)?;
        let side = TILE as i32;
        gl.tex_image_3d(glow::TEXTURE_2D_ARRAY, 0, glow::RGBA8 as i32, side, side, TILES as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&paper.tiles)));
        gl.generate_mipmap(glow::TEXTURE_2D_ARRAY);
        let sharp = gl.supported_extensions();
        if sharp.contains("GL_EXT_texture_filter_anisotropic") || sharp.contains("GL_ARB_texture_filter_anisotropic") {
            // Streets are looked at from the side.
            gl.tex_parameter_f32(glow::TEXTURE_2D_ARRAY, 0x84FE, 4.0);
        }
        let timed = !old || sharp.contains("GL_EXT_disjoint_timer_query");
        let samples = gl.get_parameter_i32(glow::MAX_SAMPLES).clamp(1, 4);
        // Eleven bits per colour are enough for light and take half the memory.
        let mut format = glow::R11F_G11F_B10F;
        for f in [glow::R11F_G11F_B10F, glow::RGBA16F, glow::RGBA8] {
            format = f;
            let test = Target::new(gl, 8, 8, f, glow::LINEAR)?;
            let good = whole(gl, "test").is_ok();
            test.delete(gl);
            if good {
                break;
            }
        }
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
        Ok(Self {
            header,
            empty,
            data,
            rows: 0,
            noise,
            tiles,
            print,
            black,
            programs: Default::default(),
            room: None,
            placed: Vec::new(),
            known: Vec::new(),
            shown: u64::MAX,
            packed: Vec::new(),
            starts: [[0; 4]; 2],
            samples,
            format,
            scale: 1.0,
            watch: timed.then(Watch::default),
            slow: 0,
        })
    }

    unsafe fn destroy(self, gl: &glow::Context) {
        for p in self.programs.into_iter().flatten().flatten() {
            gl.delete_program(p.id);
        }
        for t in [self.data, self.noise, self.tiles, self.print, self.black] {
            gl.delete_texture(t);
        }
        if let Some(room) = &self.room {
            room.delete(gl);
        }
        for p in &self.placed {
            p.shape.delete(gl);
            gl.delete_texture(p.light);
        }
        for k in &self.known {
            k.shape.delete(gl);
        }
        for w in self.watch.into_iter() {
            for q in w.queries.into_iter().chain(w.running) {
                gl.delete_query(q);
            }
        }
        gl.delete_vertex_array(self.empty);
    }

    unsafe fn work(&mut self, gl: &glow::Context, work: Work) -> Option<(glow::Program, Spot, Spot, Spot)> {
        let header = self.header;
        self.programs[work as usize]
            .get_or_insert_with(|| match compile(gl, header, work) {
                Ok(p) => Some(p),
                Err(err) => {
                    tracing::error!(?work, "shader does not compile: {err}");
                    None
                }
            })
            .as_ref()
            .map(|p| (p.id, p.numbers, p.own, p.base))
    }

    /// Paints the film, unless it is the same as last time, and puts it on the screen.
    unsafe fn show(&mut self, gl: &glow::Context, film: &Film, cover: Option<glow::Texture>, size: [i32; 2], resolution: SceneResolution) -> Result<(), String> {
        let mut box_ = [0; 4];
        let mut view = [0; 4];
        gl.get_parameter_i32_slice(glow::SCISSOR_BOX, &mut box_);
        gl.get_parameter_i32_slice(glow::VIEWPORT, &mut view);
        let screen = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
        if size[0] < 2 || size[1] < 2 {
            return Ok(());
        }
        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::CULL_FACE);
        gl.disable(glow::FRAMEBUFFER_SRGB);
        let measured = match &mut self.watch {
            Some(w) => w.begin(gl),
            None => false,
        };
        if film.serial != self.shown {
            self.fit(gl, size, resolution)?;
            self.upload(gl, film)?;
            if self.shown == u64::MAX || film.serial != self.shown {
                self.shown = film.serial;
            }
            if let Some(before) = &film.before {
                let first = film.turn == super::film::Turn::Door;
                // Whoever flies through a door sees the new scene in it.
                if first {
                    self.shot(gl, film, &film.now, 0, cover, false);
                    self.shot(gl, film, before, 1, cover, true);
                } else {
                    self.shot(gl, film, before, 1, cover, false);
                    self.shot(gl, film, &film.now, 0, cover, false);
                }
                self.turn(gl, film);
            } else {
                self.shot(gl, film, &film.now, 0, cover, false);
            }
            self.glow(gl, film);
            // The other shaders get ready one by one, so that no change of scene has to wait for them.
            if let Some(i) = self.programs.iter().position(Option::is_none) {
                self.work(gl, Work::ALL[i]);
            }
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
        gl.viewport(view[0], view[1], view[2], view[3]);
        gl.enable(glow::SCISSOR_TEST);
        gl.scissor(box_[0], box_[1], box_[2], box_[3]);
        self.finish(gl, film, size);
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

    /// Chooses how many pixels are painted: what was asked for, or as many as this machine can do in time.
    unsafe fn fit(&mut self, gl: &glow::Context, size: [i32; 2], resolution: SceneResolution) -> Result<(), String> {
        let asked = resolution.share(size[1] as f32);
        let most = (MOST_PIXELS / (size[0] as f32 * size[1] as f32)).sqrt().min(1.0);
        if let Some(w) = self.watch.as_ref().filter(|_| asked.is_none()) {
            self.slow = if w.ms > BUDGET && self.scale > 0.5 { self.slow + 1 } else { 0 };
            if self.slow > 45 {
                self.scale = (self.scale * (BUDGET / w.ms).sqrt().clamp(0.8, 0.95)).max(0.5);
                self.slow = 0;
                tracing::debug!(ms = w.ms, scale = self.scale, "fewer pixels for the neon story");
            }
        }
        let k = asked.unwrap_or(most * self.scale);
        let want = [((size[0] as f32 * k) as i32).max(8), ((size[1] as f32 * k) as i32).max(8)];
        if !self.room.as_ref().is_some_and(|r| r.w == want[0] && r.h == want[1]) {
            if let Some(old) = self.room.take() {
                old.delete(gl);
            }
            self.room = Some(Room::new(gl, want[0], want[1], self.format, self.samples)?);
        }
        Ok(())
    }

    /// Brings everything of this picture to the graphics card.
    unsafe fn upload(&mut self, gl: &glow::Context, film: &Film) -> Result<(), String> {
        self.packed.clear();
        for (i, shot) in std::iter::once(&film.now).chain(&film.before).enumerate() {
            for (n, part) in [(0, rows(&shot.blocks)), (2, &shot.bones[..]), (3, rows(&shot.clear))] {
                self.starts[i][n] = self.packed.len();
                self.packed.extend_from_slice(part);
            }
            if let Some(stage) = &shot.stage {
                self.place(gl, stage, film.serial)?;
            }
            for f in &shot.figures {
                if !self.known.iter().any(|k| Arc::ptr_eq(&k.model, &f.model)) {
                    self.known.push(Known { model: Arc::clone(&f.model), shape: Shape::new(gl, &f.model.mesh, FIGURE_LAYOUT)? });
                }
            }
        }
        // Lights in the air come last: if there are too many of them, nothing else is missing.
        for (i, shot) in std::iter::once(&film.now).chain(&film.before).enumerate() {
            self.starts[i][1] = self.packed.len();
            self.packed.extend_from_slice(rows(&shot.glows));
        }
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

    unsafe fn place(&mut self, gl: &glow::Context, stage: &Arc<Stage>, serial: u64) -> Result<(), String> {
        if let Some(p) = self.placed.iter_mut().find(|p| Arc::ptr_eq(&p.stage, stage)) {
            p.used = serial;
            return Ok(());
        }
        // Two places are enough: the one on stage and the one before.
        while self.placed.len() >= 2 {
            let old = (0..self.placed.len()).min_by_key(|i| self.placed[*i].used).unwrap_or(0);
            let p = self.placed.swap_remove(old);
            p.shape.delete(gl);
            gl.delete_texture(p.light);
        }
        let light = texture(gl, glow::TEXTURE_2D_ARRAY, glow::LINEAR, glow::CLAMP_TO_EDGE)?;
        let (side, layers) = (stage.side as i32, stage.light.len() / (stage.side * stage.side * 4));
        gl.tex_image_3d(glow::TEXTURE_2D_ARRAY, 0, glow::RGBA8 as i32, side, side, layers as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&stage.light)));
        self.placed.push(Placed { stage: Arc::clone(stage), shape: Shape::new(gl, &stage.mesh, SET_LAYOUT)?, light, used: serial });
        Ok(())
    }

    /// All numbers of one shot, in the order of `common.glsl`.
    fn numbers(&self, film: &Film, shot: &Shot, size: [f32; 2], flip: bool) -> [[f32; 4]; NUMBERS] {
        let mut g = [[0.0f32; 4]; NUMBERS];
        g[0] = [size[0], size[1], film.time, film.seed];
        g[1] = film.sound[0];
        g[2] = film.sound[1];
        g[3..11].copy_from_slice(&film.bands);
        g[11] = shot.eye.at.with(f32::from(u8::from(flip)));
        g[12] = shot.fog;
        g[13] = [shot.wet, shot.rain, shot.mirror.unwrap_or(-1e6), shot.sky as u8 as f32];
        g[14..18].copy_from_slice(&shot.knobs);
        for (i, a) in shot.aux.iter().enumerate() {
            g[18 + i / 4][i % 4] = *a;
        }
        for i in 0..GROUPS {
            let l = shot.lamps[i];
            let k = shot.stage.as_ref().map_or(1.0, |s| s.scale[i]);
            g[22 + i] = [l[0] * k, l[1] * k, l[2] * k, l[3]];
        }
        for (i, l) in shot.lights.iter().take(LIGHTS).enumerate() {
            g[30 + i * 2] = l.at.with(l.reach);
            g[31 + i * 2] = [l.color[0], l.color[1], l.color[2], 0.0];
        }
        g[46..52].copy_from_slice(&shot.rings);
        if let Some(stage) = &shot.stage {
            // The lamps that matter most from here shine on things.
            let mut best: Vec<(f32, &super::model::Lamp)> = stage.lamps.iter().map(|l| (l.flux / (4.0 + (V3::from(l.at) - shot.eye.at).len().powi(2)), l)).collect();
            best.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (i, (_, l)) in best.iter().take(8).enumerate() {
                let (at, half) = (l.at, l.half);
                g[52 + i * 3] = [at[0], at[1], at[2], l.group as f32];
                g[53 + i * 3] = [half[0], half[1], half[2], l.flux];
                g[54 + i * 3] = [l.rgb[0], l.rgb[1], l.rgb[2], l.wide];
            }
        }
        g[76..92].copy_from_slice(&film.wave);
        let m = shot.eye.matrix(film.aspect, flip.then(|| shot.mirror.unwrap_or(0.0)));
        for i in 0..4 {
            g[92 + i] = [m[i * 4], m[i * 4 + 1], m[i * 4 + 2], m[i * 4 + 3]];
        }
        let [r, u, f] = shot.eye.axes();
        g[96] = r.with((shot.eye.open * 0.5).tan() * film.aspect);
        g[97] = u.with((shot.eye.open * 0.5).tan());
        g[98] = f.with(film.aspect);
        let l = shot.look;
        g[99] = [l.exposure, l.bloom, l.glitch, l.melt];
        g[100] = [l.split, l.dots, 0.0, 0.0];
        g[101] = [film.k, film.turn as u8 as f32, film.middle[0], film.middle[1]];
        g[102] = film.title;
        g[103] = shot.haze;
        let [below, above] = shot.ambient.unwrap_or([shot.lamps[6], shot.lamps[7]]);
        g[104] = below;
        g[105] = above;
        g[106] = shot.sun;
        g
    }

    unsafe fn textures(&self, gl: &glow::Context, stage: Option<&Arc<Stage>>, mirror: glow::Texture, cover: Option<glow::Texture>, other: glow::Texture) {
        let light = stage.and_then(|s| self.placed.iter().find(|p| Arc::ptr_eq(&p.stage, s))).map(|p| p.light);
        let flat = glow::TEXTURE_2D;
        let list = [
            (glow::TEXTURE_2D_ARRAY, Some(self.tiles)),
            (glow::TEXTURE_2D_ARRAY, light.or(Some(self.tiles))),
            (flat, Some(self.print)),
            (flat, Some(self.data)),
            (flat, Some(self.noise)),
            (flat, Some(mirror)),
            (flat, cover.or(Some(self.black))),
            (flat, Some(other)),
        ];
        for (unit, (kind, tex)) in list.into_iter().enumerate() {
            gl.active_texture(glow::TEXTURE0 + unit as u32);
            gl.bind_texture(kind, tex);
        }
    }

    /// Paints one shot into its picture. `door`: the other shot can be seen in it.
    unsafe fn shot(&mut self, gl: &glow::Context, film: &Film, shot: &Shot, slot: usize, cover: Option<glow::Texture>, door: bool) {
        let Some(room) = &self.room else { return };
        let (w, h) = (room.w, room.h);
        let (many, target, mirror) = (room.many, room.shots[slot].fbo, (room.mirror.fbo, room.mirror.texture, room.mirror.w, room.mirror.h));
        let other = if door { room.shots[0].texture } else { self.black };
        gl.enable(glow::DEPTH_TEST);
        gl.depth_func(glow::LEQUAL);
        gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
        if shot.mirror.is_some() {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(mirror.0));
            gl.viewport(0, 0, mirror.2, mirror.3);
            self.textures(gl, shot.stage.as_ref(), self.black, cover, other);
            self.things(gl, film, shot, slot, [mirror.2 as f32, mirror.3 as f32], true);
            gl.active_texture(glow::TEXTURE5);
            gl.bind_texture(glow::TEXTURE_2D, Some(mirror.1));
            gl.generate_mipmap(glow::TEXTURE_2D);
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(many));
        gl.viewport(0, 0, w, h);
        self.textures(gl, shot.stage.as_ref(), if shot.mirror.is_some() { mirror.1 } else { self.black }, cover, other);
        self.things(gl, film, shot, slot, [w as f32, h as f32], false);
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::BLEND);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(many));
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(target));
        gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
    }

    unsafe fn things(&mut self, gl: &glow::Context, film: &Film, shot: &Shot, slot: usize, size: [f32; 2], flip: bool) {
        gl.depth_mask(true);
        gl.disable(glow::BLEND);
        gl.clear_color(0.0, 0.0, 0.0, 1.0);
        gl.clear_depth_f32(1.0);
        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        let g = self.numbers(film, shot, size, flip);
        let [blocks, glows, bones, clear] = self.starts[slot];
        let stage = shot.stage.as_ref().and_then(|s| self.placed.iter().position(|p| Arc::ptr_eq(&p.stage, s)));
        if let (Some(i), Some((id, numbers, own, _)), false) = (stage, self.work(gl, Work::Shape), flip) {
            let p = &self.placed[i];
            gl.color_mask(false, false, false, false);
            gl.use_program(Some(id));
            gl.uniform_4_f32_slice(numbers.as_ref(), g.as_flattened());
            gl.uniform_4_f32_slice(own.as_ref(), [p.shape.lo.with(0.0), p.shape.size.with(0.0)].as_flattened());
            gl.bind_vertex_array(Some(p.shape.vao));
            gl.draw_elements(glow::TRIANGLES, p.stage.solid as i32, p.shape.kind, 0);
            gl.color_mask(true, true, true, true);
        }
        if let (Some(i), Some((id, numbers, own, _))) = (stage, self.work(gl, Work::Set)) {
            let p = &self.placed[i];
            gl.use_program(Some(id));
            gl.uniform_4_f32_slice(numbers.as_ref(), g.as_flattened());
            gl.uniform_4_f32_slice(own.as_ref(), [p.shape.lo.with(0.0), p.shape.size.with(0.0)].as_flattened());
            gl.bind_vertex_array(Some(p.shape.vao));
            gl.draw_elements(glow::TRIANGLES, p.stage.solid as i32, p.shape.kind, 0);
        }
        self.blocks(gl, &g, blocks, shot.blocks.len());
        if let Some((id, numbers, own, base)) = self.work(gl, Work::Figure) {
            gl.use_program(Some(id));
            gl.uniform_4_f32_slice(numbers.as_ref(), g.as_flattened());
            let step = self.programs[Work::Figure as usize].as_ref().and_then(Option::as_ref).and_then(|p| p.step);
            let mut next = 0;
            while let Some(f) = shot.figures.get(next) {
                let crowd = crowd(&shot.figures[next..]);
                next += crowd;
                let Some(k) = self.known.iter().find(|k| Arc::ptr_eq(&k.model, &f.model)) else { continue };
                gl.uniform_1_i32(base.as_ref(), (bones + f.from) as i32);
                gl.uniform_1_i32(step.as_ref(), if crowd > 1 { rows_of(f) as i32 } else { 0 });
                gl.bind_vertex_array(Some(k.shape.vao));
                for part in f.model.parts.iter().filter(|p| !p.clear()) {
                    let shells = match (part.surface.as_str(), flip) {
                        ("fur", false) => (20.0 / f.far.max(1.2)).clamp(2.0, 16.0) as i32,
                        ("fur", true) => 1,
                        _ => crowd as i32,
                    };
                    let uv = f.model.uv;
                    let own_rows = [k.shape.lo.with(shells as f32), k.shape.size.with(f.far), uv];
                    gl.uniform_4_f32_slice(own.as_ref(), own_rows.as_flattened());
                    gl.draw_elements_instanced(glow::TRIANGLES, part.count as i32, k.shape.kind, (part.first * k.shape.bytes_per()) as i32, shells);
                }
            }
        }
        if let Some((id, numbers, ..)) = self.work(gl, Work::Sky) {
            gl.depth_mask(false);
            gl.use_program(Some(id));
            gl.uniform_4_f32_slice(numbers.as_ref(), g.as_flattened());
            gl.bind_vertex_array(Some(self.empty));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
        gl.enable(glow::BLEND);
        gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        gl.depth_mask(false);
        if let (Some(i), Some((id, ..)), false) = (stage, self.work(gl, Work::Set), flip) {
            let p = &self.placed[i];
            if p.stage.mesh.count > p.stage.solid {
                gl.use_program(Some(id));
                gl.bind_vertex_array(Some(p.shape.vao));
                gl.draw_elements(glow::TRIANGLES, (p.stage.mesh.count - p.stage.solid) as i32, p.shape.kind, (p.stage.solid * p.shape.bytes_per()) as i32);
            }
        }
        self.blocks(gl, &g, clear, shot.clear.len());
        if let Some((id, numbers, own, base)) = self.work(gl, Work::Figure) {
            let step = self.programs[Work::Figure as usize].as_ref().and_then(Option::as_ref).and_then(|p| p.step);
            let mut next = 0;
            while let Some(f) = shot.figures.get(next) {
                let crowd = crowd(&shot.figures[next..]);
                next += crowd;
                let Some(k) = self.known.iter().find(|k| Arc::ptr_eq(&k.model, &f.model)) else { continue };
                for part in f.model.parts.iter().filter(|p| p.clear()) {
                    gl.use_program(Some(id));
                    gl.uniform_4_f32_slice(numbers.as_ref(), g.as_flattened());
                    gl.uniform_1_i32(base.as_ref(), (bones + f.from) as i32);
                    gl.uniform_1_i32(step.as_ref(), if crowd > 1 { rows_of(f) as i32 } else { 0 });
                    gl.bind_vertex_array(Some(k.shape.vao));
                    gl.uniform_4_f32_slice(own.as_ref(), [k.shape.lo.with(1.0), k.shape.size.with(f.far), f.model.uv].as_flattened());
                    gl.draw_elements_instanced(glow::TRIANGLES, part.count as i32, k.shape.kind, (part.first * k.shape.bytes_per()) as i32, crowd as i32);
                }
            }
        }
        if !shot.glows.is_empty() {
            if let Some((id, numbers, _, base)) = self.work(gl, Work::Glow) {
                gl.use_program(Some(id));
                gl.uniform_4_f32_slice(numbers.as_ref(), g.as_flattened());
                gl.uniform_1_i32(base.as_ref(), glows as i32);
                gl.bind_vertex_array(Some(self.empty));
                let most = (ROW * MOST_ROWS).saturating_sub(glows) / (std::mem::size_of::<Glow>() / 16);
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, shot.glows.len().min(most) as i32);
            }
        }
        gl.disable(glow::BLEND);
        gl.depth_mask(true);
    }

    unsafe fn blocks(&mut self, gl: &glow::Context, g: &[[f32; 4]; NUMBERS], from: usize, count: usize) {
        let most = (ROW * MOST_ROWS).saturating_sub(from) / (std::mem::size_of::<Block>() / 16);
        if count == 0 {
            return;
        }
        if let Some((id, numbers, _, base)) = self.work(gl, Work::Block) {
            gl.use_program(Some(id));
            gl.uniform_4_f32_slice(numbers.as_ref(), g.as_flattened());
            gl.uniform_1_i32(base.as_ref(), from as i32);
            gl.bind_vertex_array(Some(self.empty));
            gl.draw_arrays_instanced(glow::TRIANGLES, 0, 36, count.min(most) as i32);
        }
    }

    /// A pass over the whole picture that reads one or two others.
    unsafe fn pass(&mut self, gl: &glow::Context, work: Work, g: &[[f32; 4]; NUMBERS], own: [f32; 4], a: glow::Texture, b: glow::Texture) {
        let Some((id, numbers, at, _)) = self.work(gl, work) else { return };
        gl.active_texture(glow::TEXTURE5);
        gl.bind_texture(glow::TEXTURE_2D, Some(a));
        gl.active_texture(glow::TEXTURE7);
        gl.bind_texture(glow::TEXTURE_2D, Some(b));
        gl.active_texture(glow::TEXTURE4);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.noise));
        gl.use_program(Some(id));
        gl.uniform_4_f32_slice(numbers.as_ref(), g.as_flattened());
        gl.uniform_4_f32_slice(at.as_ref(), &own);
        gl.bind_vertex_array(Some(self.empty));
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }

    unsafe fn turn(&mut self, gl: &glow::Context, film: &Film) {
        let Some(room) = &self.room else { return };
        let (a, b, size) = (room.shots[1].texture, room.shots[0].texture, [room.w as f32, room.h as f32]);
        room.turn.bind(gl);
        let g = self.numbers(film, &film.now, size, false);
        self.pass(gl, Work::Turn, &g, [0.0; 4], a, b);
    }

    /// Light that spills over: ever smaller copies, added up again.
    unsafe fn glow(&mut self, gl: &glow::Context, film: &Film) {
        let Some(room) = &self.room else { return };
        let from = if film.before.is_some() { &room.turn } else { &room.shots[0] };
        let mut source = (from.texture, from.w, from.h);
        let steps: Vec<_> = room.steps.iter().map(|t| (t.fbo, t.texture, t.w, t.h)).collect();
        let g = self.numbers(film, &film.now, [room.w as f32, room.h as f32], false);
        for (i, (fbo, texture, w, h)) in steps.iter().enumerate() {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(*fbo));
            gl.viewport(0, 0, *w, *h);
            self.pass(gl, Work::Shrink, &g, [1.0 / source.1 as f32, 1.0 / source.2 as f32, i as f32, 0.0], source.0, self.black);
            source = (*texture, *w, *h);
        }
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE, glow::ONE);
        for i in (1..steps.len()).rev() {
            let (fbo, _, w, h) = steps[i - 1];
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.viewport(0, 0, w, h);
            self.pass(gl, Work::Grow, &g, [1.0 / steps[i].2 as f32, 1.0 / steps[i].3 as f32, i as f32, 0.0], steps[i].1, self.black);
        }
        gl.disable(glow::BLEND);
    }

    unsafe fn finish(&mut self, gl: &glow::Context, film: &Film, size: [i32; 2]) {
        let Some(room) = &self.room else { return };
        let from = if film.before.is_some() { &room.turn } else { &room.shots[0] };
        let (a, b, own) = (from.texture, room.steps[0].texture, [size[0] as f32, size[1] as f32, 1.0 / room.w as f32, 1.0 / room.h as f32]);
        let g = self.numbers(film, &film.now, [room.w as f32, room.h as f32], false);
        gl.disable(glow::BLEND);
        gl.disable(glow::DEPTH_TEST);
        self.pass(gl, Work::Finish, &g, own, a, b);
    }
}

unsafe fn compile(gl: &glow::Context, header: &str, work: Work) -> Result<Program, String> {
    let [vert, frag] = work.source();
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
    let vs = stage(glow::VERTEX_SHADER, format!("{header}{COMMON}\n#line 1\n{vert}"))?;
    let lit = if matches!(work, Work::Set | Work::Figure | Work::Block) { LIGHTING } else { "" };
    let fs = stage(glow::FRAGMENT_SHADER, format!("{header}{COMMON}\n{lit}\n#line 1\n{frag}")).inspect_err(|_| gl.delete_shader(vs))?;
    let id = gl.create_program()?;
    for s in [vs, fs] {
        gl.attach_shader(id, s);
    }
    for i in 0..FIGURE_LAYOUT.len() as u32 {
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

const _: () = assert!(HEAD == 8);
