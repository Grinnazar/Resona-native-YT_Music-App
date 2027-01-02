//! Prints a [`Sheet`] with OpenGL 3.1 or GLES 3.0. A world's shader is compiled the first time the
//! story comes there.

use std::sync::{Arc, Mutex};

use eframe::egui_glow::{self, ShaderVersion};
use eframe::glow::{self, HasContext};

use super::pen::{Corner, Mark, Part, Place, Sheet, KNOBS};
use super::press::{self, Press};
use crate::easel::Easel;
use crate::theme::SceneResolution;

const COMMON: &str = include_str!("shaders/common.glsl");
const EYE: &str = include_str!("shaders/eye.glsl");
const MARK: [&str; 2] = [include_str!("shaders/mark.vert"), include_str!("shaders/mark.frag")];
const SHAPE: [&str; 2] = [include_str!("shaders/shape.vert"), include_str!("shaders/shape.frag")];
const LAND_VERT: &str = include_str!("shaders/land.vert");
const FINISH: &str = include_str!("shaders/finish.frag");
/// In the order of [`Place`].
const LANDS: [&str; Place::COUNT] = [
    include_str!("shaders/dunes.frag"),
    include_str!("shaders/lake.frag"),
    include_str!("shaders/court.frag"),
    include_str!("shaders/canal.frag"),
    include_str!("shaders/deep.frag"),
];

/// Numbers that every shader knows, see `common.glsl`.
const GLOBALS: usize = 16;
const EYE_AT: usize = 13;
/// Marks in one row of their texture, and the most rows.
const ROW: usize = 256;
const MOST_ROWS: usize = 256;

struct Program {
    id: glow::Program,
    globals: Option<glow::UniformLocation>,
    knobs: Option<glow::UniformLocation>,
    base: Option<glow::UniformLocation>,
}

struct Resources {
    header: &'static str,
    empty: glow::VertexArray,
    shapes: glow::VertexArray,
    corners: glow::Buffer,
    marks: glow::Texture,
    rows: usize,
    noise: glow::Texture,
    press: glow::Texture,
    /// The plates that are on the graphics card.
    pressed: Option<Arc<Press>>,
    mark: Program,
    shape: Program,
    finish: Program,
    /// `None`: not needed yet. `Some(None)`: does not compile on this machine.
    lands: [Option<Option<Program>>; Place::COUNT],
    uploaded: u64,
    padded: Vec<Mark>,
}

#[derive(Default)]
enum State {
    #[default]
    Fresh,
    Ready(Box<Resources>, Easel),
    Failed,
}

/// Creates its GL objects the first time something is printed.
#[derive(Default)]
pub struct Gpu(Mutex<State>);

impl Gpu {
    fn paint(&self, gl: &glow::Context, sheet: &Sheet, high: f32, resolution: SceneResolution) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(*state, State::Fresh) {
            *state = match unsafe { Resources::new(gl) } {
                Ok(res) => State::Ready(Box::new(res), Easel::default()),
                Err(err) => {
                    tracing::error!("the star story needs newer graphics drivers: {err}");
                    State::Failed
                }
            };
        }
        if let State::Ready(res, easel) = &mut *state {
            // Printed once and then shown again until the next sheet comes.
            let share = resolution.share(high).unwrap_or(1.0);
            if let Err(err) = unsafe { easel.show(gl, share, sheet.serial, |high| res.print(gl, sheet, high)) } {
                tracing::error!("the star story stops: {err}");
                *state = State::Failed;
            }
        }
    }

    /// True when this machine cannot print: its graphics drivers are too old.
    pub fn failed(&self) -> bool {
        matches!(*self.0.lock().unwrap_or_else(|e| e.into_inner()), State::Failed)
    }

    /// Frees everything on the graphics card. It comes back when it is needed again.
    pub fn destroy(&self, gl: &glow::Context) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(*state, State::Ready(..)) {
            if let State::Ready(res, easel) = std::mem::take(&mut *state) {
                unsafe {
                    res.destroy(gl);
                    easel.destroy(gl);
                }
            }
        }
    }

    pub fn callback(self: &Arc<Self>, rect: egui::Rect, sheet: Arc<Sheet>, resolution: SceneResolution) -> egui::PaintCallback {
        let gpu = Arc::clone(self);
        egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                gpu.paint(painter.gl(), &sheet, info.viewport_in_pixels().height_px as f32, resolution);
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

impl Resources {
    unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        let header = match ShaderVersion::get(gl) {
            ShaderVersion::Es300 | ShaderVersion::Es100 => {
                "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n"
            }
            ShaderVersion::Gl140 | ShaderVersion::Gl120 => "#version 140\n",
        };
        let mark = compile(gl, header, MARK[0], MARK[1])?;
        let shape = compile(gl, header, SHAPE[0], SHAPE[1])?;
        let finish = compile(gl, header, LAND_VERT, FINISH)?;
        let empty = gl.create_vertex_array()?;
        let shapes = gl.create_vertex_array()?;
        let corners = gl.create_buffer()?;
        gl.bind_vertex_array(Some(shapes));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(corners));
        let stride = std::mem::size_of::<Corner>() as i32;
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 4, glow::FLOAT, false, stride, 8);
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);

        let marks = texture(gl, glow::NEAREST, glow::NEAREST, glow::CLAMP_TO_EDGE)?;
        let noise = texture(gl, glow::LINEAR_MIPMAP_LINEAR, glow::LINEAR, glow::REPEAT)?;
        let data = press::noise();
        fill(gl, 256, glow::RGBA16F, glow::FLOAT, bytes(&data));
        let press = texture(gl, glow::LINEAR_MIPMAP_LINEAR, glow::LINEAR, glow::CLAMP_TO_EDGE)?;
        // Deeper than this the plates would run into each other.
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, 5);
        gl.bind_texture(glow::TEXTURE_2D, None);
        Ok(Self {
            header,
            empty,
            shapes,
            corners,
            marks,
            rows: 0,
            noise,
            press,
            pressed: None,
            mark,
            shape,
            finish,
            lands: Default::default(),
            uploaded: u64::MAX,
            padded: Vec::new(),
        })
    }

    unsafe fn destroy(self, gl: &glow::Context) {
        for p in self.lands.into_iter().flatten().flatten().chain([self.mark, self.shape, self.finish]) {
            gl.delete_program(p.id);
        }
        for t in [self.marks, self.noise, self.press] {
            gl.delete_texture(t);
        }
        gl.delete_buffer(self.corners);
        gl.delete_vertex_array(self.empty);
        gl.delete_vertex_array(self.shapes);
    }

    unsafe fn upload(&mut self, gl: &glow::Context, sheet: &Sheet) {
        if sheet.serial == self.uploaded {
            return;
        }
        self.uploaded = sheet.serial;
        if let Some(press) = &sheet.press {
            if !self.pressed.as_ref().is_some_and(|p| Arc::ptr_eq(p, press)) {
                gl.bind_texture(glow::TEXTURE_2D, Some(self.press));
                fill(gl, press::SIDE, glow::RGBA8, glow::UNSIGNED_BYTE, bytes(&press.px));
                self.pressed = Some(Arc::clone(press));
            }
        }
        // Whole texture rows only.
        let rows = sheet.marks.len().div_ceil(ROW).min(MOST_ROWS);
        self.padded.clear();
        self.padded.extend_from_slice(&sheet.marks[..sheet.marks.len().min(rows * ROW)]);
        self.padded.resize(rows * ROW, Mark::default());
        gl.bind_texture(glow::TEXTURE_2D, Some(self.marks));
        let (w, format) = (ROW as i32 * 4, glow::RGBA32F as i32);
        if rows > self.rows {
            self.rows = (rows + rows / 4 + 4).min(MOST_ROWS);
            gl.tex_image_2d(glow::TEXTURE_2D, 0, format, w, self.rows as i32, 0, glow::RGBA, glow::FLOAT, glow::PixelUnpackData::Slice(None));
        }
        if rows > 0 {
            let data = glow::PixelUnpackData::Slice(Some(bytes(&self.padded)));
            gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, w, rows as i32, glow::RGBA, glow::FLOAT, data);
        }
        if !sheet.corners.is_empty() {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.corners));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&sheet.corners), glow::STREAM_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
    }

    unsafe fn print(&mut self, gl: &glow::Context, sheet: &Sheet, high: f32) {
        gl.active_texture(glow::TEXTURE0);
        self.upload(gl, sheet);
        for (unit, tex) in [self.press, self.noise, self.marks].into_iter().enumerate() {
            gl.active_texture(glow::TEXTURE0 + unit as u32);
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        }
        // Premultiplied alpha: ink covers what is below, light only adds.
        gl.enable(glow::BLEND);
        gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
        gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::CULL_FACE);
        gl.clear_color(0.02, 0.02, 0.04, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT);

        let mut g = [[0.0f32; 4]; GLOBALS];
        g[0] = [sheet.w, sheet.time, super::pen::TALL / high.max(1.0), sheet.seed];
        g[1] = sheet.sound[0];
        g[2] = sheet.sound[1];
        g[3..11].copy_from_slice(&sheet.bands);
        let r = sheet.reveal;
        g[11] = [r.at[0], r.at[1], r.k, r.kind];
        g[12] = sheet.title;
        for batch in &sheet.batches {
            let e = batch.eye;
            g[EYE_AT] = [e.at.x, e.at.y, e.zoom, e.roll];
            g[EYE_AT + 1] = [batch.mirror[0], batch.mirror[1], f32::from(u8::from(batch.fresh)), 0.0];
            match &batch.part {
                Part::Land(i) => {
                    let land = &sheet.lands[*i];
                    if let Some(p) = self.land(gl, land.place) {
                        let (id, globals, knobs) = (p.id, p.globals, p.knobs);
                        gl.bind_vertex_array(Some(self.empty));
                        gl.use_program(Some(id));
                        gl.uniform_4_f32_slice(globals.as_ref(), g.as_flattened());
                        gl.uniform_4_f32_slice(knobs.as_ref(), land.knobs.as_flattened());
                        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
                    }
                }
                Part::Marks(r) => {
                    let (from, to) = (r.start.min(ROW * MOST_ROWS), r.end.min(ROW * MOST_ROWS));
                    if to > from {
                        gl.bind_vertex_array(Some(self.empty));
                        gl.use_program(Some(self.mark.id));
                        gl.uniform_4_f32_slice(self.mark.globals.as_ref(), g.as_flattened());
                        gl.uniform_1_i32(self.mark.base.as_ref(), from as i32);
                        gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, (to - from) as i32);
                    }
                }
                Part::Shapes(r) => {
                    gl.bind_vertex_array(Some(self.shapes));
                    gl.use_program(Some(self.shape.id));
                    gl.uniform_4_f32_slice(self.shape.globals.as_ref(), g.as_flattened());
                    gl.draw_arrays(glow::TRIANGLES, r.start as i32, r.len() as i32);
                }
            }
        }
        #[cfg(feature = "workbench")]
        let finished = super::bench::bare().is_none();
        #[cfg(not(feature = "workbench"))]
        let finished = true;
        if finished {
            gl.bind_vertex_array(Some(self.empty));
            gl.use_program(Some(self.finish.id));
            gl.uniform_4_f32_slice(self.finish.globals.as_ref(), g.as_flattened());
            gl.uniform_4_f32_slice(self.finish.knobs.as_ref(), [[0.0f32, super::pen::TALL, 0.0, 0.0]; KNOBS].as_flattened());
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        }

        for unit in (0..3).rev() {
            gl.active_texture(glow::TEXTURE0 + unit);
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }

    unsafe fn land(&mut self, gl: &glow::Context, place: Place) -> Option<&Program> {
        let header = self.header;
        self.lands[place as usize]
            .get_or_insert_with(|| match compile(gl, header, LAND_VERT, LANDS[place as usize]) {
                Ok(p) => Some(p),
                Err(err) => {
                    tracing::error!(?place, "world cannot be printed: {err}");
                    None
                }
            })
            .as_ref()
    }
}

unsafe fn texture(gl: &glow::Context, small: u32, large: u32, wrap: u32) -> Result<glow::Texture, String> {
    let id = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(id));
    for (key, value) in [
        (glow::TEXTURE_MIN_FILTER, small),
        (glow::TEXTURE_MAG_FILTER, large),
        (glow::TEXTURE_WRAP_S, wrap),
        (glow::TEXTURE_WRAP_T, wrap),
    ] {
        gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
    }
    Ok(id)
}

/// Fills the bound texture with a square picture and all its smaller versions.
unsafe fn fill(gl: &glow::Context, side: usize, format: u32, kind: u32, data: &[u8]) {
    let side = side as i32;
    gl.tex_image_2d(glow::TEXTURE_2D, 0, format as i32, side, side, 0, glow::RGBA, kind, glow::PixelUnpackData::Slice(Some(data)));
    gl.generate_mipmap(glow::TEXTURE_2D);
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
    let vs = stage(glow::VERTEX_SHADER, format!("{header}{EYE}\n#line 1\n{vert}"))?;
    let fs = stage(glow::FRAGMENT_SHADER, format!("{header}{EYE}\n{COMMON}\n#line 1\n{frag}")).inspect_err(|_| gl.delete_shader(vs))?;
    let id = gl.create_program()?;
    for s in [vs, fs] {
        gl.attach_shader(id, s);
    }
    gl.bind_attrib_location(id, 0, "a_at");
    gl.bind_attrib_location(id, 1, "a_color");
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
    for (unit, name) in ["u_press", "u_noise", "u_marks"].into_iter().enumerate() {
        gl.uniform_1_i32(gl.get_uniform_location(id, name).as_ref(), unit as i32);
    }
    gl.use_program(None);
    Ok(Program { id, globals: gl.get_uniform_location(id, "g"), knobs: gl.get_uniform_location(id, "u"), base: gl.get_uniform_location(id, "u_base") })
}
