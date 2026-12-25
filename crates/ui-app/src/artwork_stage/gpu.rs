//! Multi-pass HDR renderer for the artwork stage (OpenGL 3.3 core / GLES 3.0).
//!
//! opaque scene (MSAA) -> resolve -> low-res volumetrics (temporally accumulated) -> transparents
//! -> bloom chain -> filmic composite straight into egui's framebuffer.

use std::sync::{Arc, Mutex, OnceLock};

use eframe::egui_glow;
use eframe::glow::{self, HasContext};

use super::body::Skeleton;
use super::frame::*;
use super::geom::{RigidMesh, SkinMesh, SkinVert, Vert};
use super::world::{NOISE2_N, NOISE3_N, WorldData};

/// Everything built off-thread that the GPU needs exactly once.
pub struct StageAssets {
    pub world: WorldData,
    /// Parallel to `skins`.
    pub skeletons: Vec<Skeleton>,
    pub skins: Vec<SkinMesh>,
    pub props: Vec<RigidMesh>,
}

/// Shader source by file name. The render lab reads from disk so looks can be tuned without rebuilds.
macro_rules! src {
    ($f:literal) => {{
        #[cfg(not(test))]
        {
            std::borrow::Cow::Borrowed(include_str!(concat!("shaders/", $f)))
        }
        #[cfg(test)]
        {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/src/artwork_stage/shaders/",
                $f
            );
            std::borrow::Cow::<'static, str>::Owned(std::fs::read_to_string(path).expect(path))
        }
    }};
}

const FULL_VERT: &str = r#"
out vec2 v_uv;
void main() {
    vec2 p = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);
    v_uv = p * 0.5 + 0.5;
    gl_Position = vec4(p, 1.0, 1.0);
}
"#;

const BLOOM_LEVELS: usize = 6;

struct GpuMesh {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    ibo: glow::Buffer,
    count: i32,
}

struct Target {
    tex: glow::Texture,
    fbo: glow::Framebuffer,
    w: i32,
    h: i32,
}

struct Targets {
    w: i32,
    h: i32,
    samples: i32,
    ms_fbo: glow::Framebuffer,
    ms_color: glow::Renderbuffer,
    ms_depth: glow::Renderbuffer,
    /// Resolved HDR colour with the resolved depth attached for depth-tested transparents.
    scene: Target,
    /// Same colour texture without depth, so depth can be sampled while blending volumetrics.
    scene_nodepth: glow::Framebuffer,
    depth_tex: glow::Texture,
    vol: [Target; 2],
    bloom: Vec<Target>,
}

struct Programs {
    sky: glow::Program,
    terrain: glow::Program,
    lake: glow::Program,
    rock: glow::Program,
    prop: glow::Program,
    skin: glow::Program,
    capsule: glow::Program,
    ribbon: glow::Program,
    glow: glow::Program,
    particle: glow::Program,
    ember: glow::Program,
    fountain: glow::Program,
    volume: glow::Program,
    volume_mix: glow::Program,
    down: glow::Program,
    up: glow::Program,
    composite: glow::Program,
}

struct Gpu {
    programs: Programs,
    ubo: glow::Buffer,
    empty_vao: glow::VertexArray,
    noise2: glow::Texture,
    noise3: glow::Texture,
    normal_ao: glow::Texture,
    lava: glow::Texture,
    bones: glow::Texture,
    terrain: GpuMesh,
    plateau: GpuMesh,
    lake: GpuMesh,
    skins: Vec<GpuMesh>,
    props: Vec<GpuMesh>,
    /// One shared streaming buffer per instance / dynamic vertex layout.
    prop_inst: glow::Buffer,
    capsule_vao: glow::VertexArray,
    capsule_inst: glow::Buffer,
    ribbon_vao: glow::VertexArray,
    ribbon_buf: glow::Buffer,
    particle_vao: glow::VertexArray,
    particle_inst: glow::Buffer,
    targets: Option<Targets>,
    scale: f32,
    timer: Option<Timer>,
    vol_index: usize,
    history_valid: bool,
    frame: u32,
    last_serial: Option<u64>,
}

/// Round-robin `GL_TIME_ELAPSED` queries; results are read several frames late to never stall.
struct Timer {
    queries: [glow::Query; 4],
    pending: [bool; 4],
    next: usize,
    ema_ms: f32,
    settled: u32,
}

#[derive(Default)]
pub struct StageGpuBank {
    inner: Mutex<BankState>,
    pub assets: OnceLock<StageAssets>,
}

#[derive(Default)]
struct BankState {
    gpu: Option<Gpu>,
    failed: bool,
}

/// Where the composite pass lands inside the bound framebuffer.
#[derive(Clone, Copy, Debug)]
pub struct OutputRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl StageGpuBank {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// `true` once GL setup failed; callers fall back to the plain ambient glow.
    pub fn failed(&self) -> bool {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).failed
    }

    pub fn make_callback(
        self: &Arc<Self>,
        rect: egui::Rect,
        frame: Arc<Mutex<FrameData>>,
    ) -> egui::PaintCallback {
        let bank = Arc::clone(self);
        egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                let vp = info.viewport_in_pixels();
                let frame = frame.lock().unwrap_or_else(|e| e.into_inner());
                bank.paint(
                    painter.gl(),
                    &frame,
                    OutputRect {
                        x: vp.left_px,
                        y: vp.from_bottom_px,
                        w: vp.width_px,
                        h: vp.height_px,
                    },
                );
            })),
        }
    }

    pub fn paint(&self, gl: &glow::Context, frame: &FrameData, out: OutputRect) {
        let Some(assets) = self.assets.get() else {
            return;
        };
        let mut st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if st.failed || out.w < 16 || out.h < 16 || frame.globals.len() != GLOBALS {
            return;
        }
        if st.gpu.is_none() {
            match unsafe { Gpu::new(gl, assets) } {
                Ok(g) => {
                    tracing::info!("cinematic artwork stage ready");
                    st.gpu = Some(g);
                }
                Err(err) => {
                    tracing::error!(error = %err, "cinematic artwork stage unavailable");
                    st.failed = true;
                    return;
                }
            }
        }
        if let Some(g) = st.gpu.as_mut() {
            if let Err(err) = unsafe { g.render(gl, frame, out) } {
                tracing::error!(error = %err, "cinematic artwork stage stopped");
                st.failed = true;
            }
        }
    }

    /// Smoothed GPU milliseconds and current internal resolution scale (diagnostics).
    #[cfg(test)]
    pub fn stats(&self) -> Option<(f32, f32)> {
        let st = self.inner.lock().ok()?;
        let g = st.gpu.as_ref()?;
        Some((g.timer.as_ref()?.ema_ms, g.scale))
    }

    #[cfg(test)]
    pub fn force_scale(&self, scale: f32) {
        if let Ok(mut st) = self.inner.lock() {
            if let Some(g) = st.gpu.as_mut() {
                g.scale = scale;
            }
        }
    }

    pub fn destroy(&self, gl: &glow::Context) {
        let mut st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(g) = st.gpu.take() {
            unsafe { g.destroy(gl) };
        }
    }
}

fn bytes<T: Copy>(s: &[T]) -> &[u8] {
    // SAFETY: only used with `repr(C)` / primitive float and integer types without padding.
    unsafe { std::slice::from_raw_parts(s.as_ptr().cast::<u8>(), std::mem::size_of_val(s)) }
}

fn glsl_header(gl: &glow::Context) -> Result<&'static str, String> {
    let v = gl.version();
    if v.is_embedded {
        if v.major < 3 {
            return Err(format!("OpenGL ES {}.{} is too old", v.major, v.minor));
        }
        Ok(
            "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\nprecision highp sampler3D;\n",
        )
    } else if (v.major, v.minor) >= (3, 3) {
        Ok("#version 330 core\n")
    } else {
        Err(format!("OpenGL {}.{} is too old", v.major, v.minor))
    }
}

unsafe fn program(
    gl: &glow::Context,
    header: &str,
    name: &str,
    vert: &str,
    frag: &str,
) -> Result<glow::Program, String> {
    unsafe {
        let p = gl.create_program()?;
        for (kind, body) in [(glow::VERTEX_SHADER, vert), (glow::FRAGMENT_SHADER, frag)] {
            let s = gl.create_shader(kind)?;
            gl.shader_source(s, &format!("{header}{}\n{body}", src!("common.glsl")));
            gl.compile_shader(s);
            if !gl.get_shader_compile_status(s) {
                let stage = if kind == glow::VERTEX_SHADER {
                    "vert"
                } else {
                    "frag"
                };
                return Err(format!("{name}.{stage}: {}", gl.get_shader_info_log(s)));
            }
            gl.attach_shader(p, s);
            gl.delete_shader(s);
        }
        gl.link_program(p);
        if !gl.get_program_link_status(p) {
            return Err(format!("{name} link: {}", gl.get_program_info_log(p)));
        }
        if let Some(i) = gl.get_uniform_block_index(p, "Globals") {
            gl.uniform_block_binding(p, i, 0);
        }
        gl.use_program(Some(p));
        for (unit, sampler) in SAMPLERS.iter().enumerate() {
            if let Some(l) = gl.get_uniform_location(p, sampler) {
                gl.uniform_1_i32(Some(&l), unit as i32);
            }
        }
        Ok(p)
    }
}

/// Fixed texture units shared by every program.
const SAMPLERS: [&str; 8] = [
    "u_noise2",
    "u_noise3",
    "u_normal_ao",
    "u_lava",
    "u_bones",
    "u_src",
    "u_depth",
    "u_aux",
];
const UNIT_SRC: u32 = 5;
const UNIT_DEPTH: u32 = 6;
const UNIT_AUX: u32 = 7;

struct TexDesc {
    internal: u32,
    format: u32,
    ty: u32,
    linear: bool,
    repeat: bool,
    mips: bool,
}

const RGBA8_MIP_REPEAT: TexDesc = TexDesc {
    internal: glow::RGBA8,
    format: glow::RGBA,
    ty: glow::UNSIGNED_BYTE,
    linear: true,
    repeat: true,
    mips: true,
};
const RGBA8_MIP_CLAMP: TexDesc = TexDesc {
    repeat: false,
    ..RGBA8_MIP_REPEAT
};
const HDR: TexDesc = TexDesc {
    internal: glow::RGBA16F,
    format: glow::RGBA,
    ty: glow::HALF_FLOAT,
    linear: true,
    repeat: false,
    mips: false,
};
const DEPTH: TexDesc = TexDesc {
    internal: glow::DEPTH_COMPONENT24,
    format: glow::DEPTH_COMPONENT,
    ty: glow::UNSIGNED_INT,
    linear: false,
    repeat: false,
    mips: false,
};

unsafe fn tex2d(
    gl: &glow::Context,
    w: i32,
    h: i32,
    d: &TexDesc,
    data: Option<&[u8]>,
) -> Result<glow::Texture, String> {
    unsafe {
        let t = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        let wrap = if d.repeat {
            glow::REPEAT
        } else {
            glow::CLAMP_TO_EDGE
        } as i32;
        let mag = if d.linear {
            glow::LINEAR
        } else {
            glow::NEAREST
        } as i32;
        let min = if d.mips {
            glow::LINEAR_MIPMAP_LINEAR as i32
        } else {
            mag
        };
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, min);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, mag);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, wrap);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, wrap);
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            d.internal as i32,
            w,
            h,
            0,
            d.format,
            d.ty,
            glow::PixelUnpackData::Slice(data),
        );
        if d.mips {
            gl.generate_mipmap(glow::TEXTURE_2D);
        }
        Ok(t)
    }
}

unsafe fn target(gl: &glow::Context, w: i32, h: i32) -> Result<Target, String> {
    unsafe {
        let tex = tex2d(gl, w, h, &HDR, None)?;
        let fbo = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(tex),
            0,
        );
        check_fbo(gl, "hdr target")?;
        Ok(Target { tex, fbo, w, h })
    }
}

unsafe fn check_fbo(gl: &glow::Context, what: &str) -> Result<(), String> {
    let s = unsafe { gl.check_framebuffer_status(glow::FRAMEBUFFER) };
    if s == glow::FRAMEBUFFER_COMPLETE {
        Ok(())
    } else {
        Err(format!("{what} framebuffer incomplete (0x{s:x})"))
    }
}

/// Declares float attributes from the bound buffer; each entry is `(location, components, offset)`.
unsafe fn attribs(gl: &glow::Context, stride: usize, divisor: u32, list: &[(u32, i32, usize)]) {
    for &(loc, n, off) in list {
        unsafe {
            gl.enable_vertex_attrib_array(loc);
            gl.vertex_attrib_pointer_f32(loc, n, glow::FLOAT, false, stride as i32, off as i32);
            gl.vertex_attrib_divisor(loc, divisor);
        }
    }
}

unsafe fn mesh<T: Copy>(
    gl: &glow::Context,
    v: &[T],
    idx: &[u32],
    layout: impl Fn(&glow::Context),
) -> Result<GpuMesh, String> {
    unsafe {
        let vao = gl.create_vertex_array()?;
        let vbo = gl.create_buffer()?;
        let ibo = gl.create_buffer()?;
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(v), glow::STATIC_DRAW);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ibo));
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes(idx), glow::STATIC_DRAW);
        layout(gl);
        gl.bind_vertex_array(None);
        Ok(GpuMesh {
            vao,
            vbo,
            ibo,
            count: idx.len() as i32,
        })
    }
}

fn vert_layout(gl: &glow::Context) {
    let stride = std::mem::size_of::<Vert>();
    unsafe {
        attribs(gl, stride, 0, &[(0, 3, 0), (1, 3, 12)]);
        gl.enable_vertex_attrib_array(2);
        gl.vertex_attrib_pointer_f32(2, 4, glow::UNSIGNED_BYTE, true, stride as i32, 24);
    }
}

impl Gpu {
    unsafe fn new(gl: &glow::Context, a: &StageAssets) -> Result<Self, String> {
        unsafe {
            let header = glsl_header(gl)?;
            let lighting = src!("lighting.glsl");
            let lit = |body: &str| format!("{lighting}\n{body}");
            let mk = |name: &str, v: &str, f: &str| program(gl, header, name, v, f);
            let actor = lit(&src!("actor.frag"));
            let particle_frag = src!("particle.frag");
            let programs = Programs {
                sky: mk("sky", FULL_VERT, &lit(&src!("sky.frag")))?,
                terrain: mk(
                    "terrain",
                    &src!("terrain.vert"),
                    &lit(&src!("terrain.frag")),
                )?,
                lake: mk("lake", &src!("lake.vert"), &lit(&src!("lake.frag")))?,
                rock: mk("rock", &src!("rock.vert"), &lit(&src!("rock.frag")))?,
                prop: mk("prop", &src!("prop.vert"), &actor)?,
                skin: mk("skin", &src!("skin.vert"), &actor)?,
                capsule: mk("capsule", &src!("capsule.vert"), &actor)?,
                ribbon: mk("ribbon", &src!("ribbon.vert"), &lit(&src!("ribbon.frag")))?,
                glow: mk("glow", &src!("ribbon.vert"), &src!("glow.frag"))?,
                particle: mk("particle", &src!("particle.vert"), &particle_frag)?,
                ember: mk("ember", &src!("ember.vert"), &particle_frag)?,
                fountain: mk("fountain", &src!("fountain.vert"), &particle_frag)?,
                volume: mk("volume", FULL_VERT, &lit(&src!("volume.frag")))?,
                volume_mix: mk("volume_mix", FULL_VERT, &src!("volume_mix.frag"))?,
                down: mk("down", FULL_VERT, &src!("down.frag"))?,
                up: mk("up", FULL_VERT, &src!("up.frag"))?,
                composite: mk("composite", FULL_VERT, &src!("composite.frag"))?,
            };

            let ubo = gl.create_buffer()?;
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(ubo));
            gl.buffer_data_size(
                glow::UNIFORM_BUFFER,
                (GLOBALS * 16) as i32,
                glow::DYNAMIC_DRAW,
            );

            gl.active_texture(glow::TEXTURE0);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let w = &a.world;
            let n2 = NOISE2_N as i32;
            let noise2 = tex2d(gl, n2, n2, &RGBA8_MIP_REPEAT, Some(&w.noise2))?;
            let ns = w.size as i32;
            let normal_ao = tex2d(gl, ns, ns, &RGBA8_MIP_CLAMP, Some(&w.normal_ao))?;
            let ls = w.lava_size as i32;
            let lava = tex2d(gl, ls, ls, &RGBA8_MIP_CLAMP, Some(&w.lava))?;
            let n3 = NOISE3_N as i32;
            let noise3 = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_3D, Some(noise3));
            for (k, v) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::REPEAT),
                (glow::TEXTURE_WRAP_T, glow::REPEAT),
                (glow::TEXTURE_WRAP_R, glow::REPEAT),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_3D, k, v as i32);
            }
            gl.tex_image_3d(
                glow::TEXTURE_3D,
                0,
                glow::RGBA8 as i32,
                n3,
                n3,
                n3,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&w.noise3)),
            );
            gl.generate_mipmap(glow::TEXTURE_3D);
            gl.bind_texture(glow::TEXTURE_3D, None);
            let bones = tex2d(
                gl,
                BONE_TEXELS as i32,
                MAX_CHARS as i32,
                &TexDesc {
                    internal: glow::RGBA32F,
                    format: glow::RGBA,
                    ty: glow::FLOAT,
                    linear: false,
                    repeat: false,
                    mips: false,
                },
                None,
            )?;

            let pos_only = |gl: &glow::Context| attribs(gl, 12, 0, &[(0, 3, 0)]);
            let terrain = mesh(gl, &w.terrain_verts, &w.terrain_idx, pos_only)?;
            let lake = mesh(gl, &w.lake_verts, &w.lake_idx, pos_only)?;
            let plateau = mesh(gl, &w.plateau.v, &w.plateau.i, vert_layout)?;
            let mut skins = Vec::new();
            for m in &a.skins {
                skins.push(mesh(gl, &m.v, &m.i, |gl| {
                    vert_layout_skin(gl);
                })?);
            }
            let prop_inst = gl.create_buffer()?;
            let mut props = Vec::new();
            for m in &a.props {
                props.push(mesh(gl, &m.v, &m.i, |gl| {
                    vert_layout(gl);
                    gl.bind_buffer(glow::ARRAY_BUFFER, Some(prop_inst));
                    attribs(gl, 64, 1, &[(4, 4, 0), (5, 4, 16), (6, 4, 32), (7, 4, 48)]);
                })?);
            }

            let stream = |divisor: u32, stride: usize, list: &[(u32, i32, usize)]| {
                let vao = gl.create_vertex_array()?;
                let buf = gl.create_buffer()?;
                gl.bind_vertex_array(Some(vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(buf));
                attribs(gl, stride, divisor, list);
                gl.bind_vertex_array(None);
                Ok::<_, String>((vao, buf))
            };
            let (capsule_vao, capsule_inst) = stream(1, 48, &[(0, 4, 0), (1, 4, 16), (2, 4, 32)])?;
            let (ribbon_vao, ribbon_buf) = stream(0, 44, &[(0, 3, 0), (1, 4, 12), (2, 4, 28)])?;
            let (particle_vao, particle_inst) =
                stream(1, 64, &[(0, 4, 0), (1, 4, 16), (2, 4, 32), (3, 4, 48)])?;
            let empty_vao = gl.create_vertex_array()?;

            let timer = if gl.version().is_embedded {
                None
            } else {
                Some(Timer {
                    queries: [
                        gl.create_query()?,
                        gl.create_query()?,
                        gl.create_query()?,
                        gl.create_query()?,
                    ],
                    pending: [false; 4],
                    next: 0,
                    ema_ms: 0.0,
                    settled: 0,
                })
            };

            Ok(Self {
                programs,
                ubo,
                empty_vao,
                noise2,
                noise3,
                normal_ao,
                lava,
                bones,
                terrain,
                plateau,
                lake,
                skins,
                props,
                prop_inst,
                capsule_vao,
                capsule_inst,
                ribbon_vao,
                ribbon_buf,
                particle_vao,
                particle_inst,
                targets: None,
                scale: 0.7,
                timer,
                vol_index: 0,
                history_valid: false,
                frame: 0,
                last_serial: None,
            })
        }
    }

    unsafe fn build_targets(
        gl: &glow::Context,
        w: i32,
        h: i32,
        samples: i32,
    ) -> Result<Targets, String> {
        unsafe {
            let max = gl.get_parameter_i32(glow::MAX_SAMPLES);
            let samples = samples.min(max).max(1);
            let rb = |fmt: u32| -> Result<glow::Renderbuffer, String> {
                let r = gl.create_renderbuffer()?;
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(r));
                gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, samples, fmt, w, h);
                Ok(r)
            };
            let ms_color = rb(glow::RGBA16F)?;
            let ms_depth = rb(glow::DEPTH_COMPONENT24)?;
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            let ms_fbo = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(ms_fbo));
            for (slot, r) in [
                (glow::COLOR_ATTACHMENT0, ms_color),
                (glow::DEPTH_ATTACHMENT, ms_depth),
            ] {
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, slot, glow::RENDERBUFFER, Some(r));
            }
            check_fbo(gl, "multisampled scene")?;

            let depth_tex = tex2d(gl, w, h, &DEPTH, None)?;
            let scene = target(gl, w, h)?;
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::TEXTURE_2D,
                Some(depth_tex),
                0,
            );
            check_fbo(gl, "resolved scene")?;
            let scene_nodepth = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(scene_nodepth));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(scene.tex),
                0,
            );
            check_fbo(gl, "scene colour")?;

            let (vw, vh) = ((w / 3).max(8), (h / 3).max(8));
            let vol = [target(gl, vw, vh)?, target(gl, vw, vh)?];
            let mut bloom = Vec::new();
            let (mut bw, mut bh) = (w, h);
            for _ in 0..BLOOM_LEVELS {
                bw = (bw / 2).max(2);
                bh = (bh / 2).max(2);
                bloom.push(target(gl, bw, bh)?);
            }
            Ok(Targets {
                w,
                h,
                samples,
                ms_fbo,
                ms_color,
                ms_depth,
                scene,
                scene_nodepth,
                depth_tex,
                vol,
                bloom,
            })
        }
    }

    unsafe fn drop_targets(gl: &glow::Context, t: Targets) {
        unsafe {
            gl.delete_framebuffer(t.ms_fbo);
            gl.delete_framebuffer(t.scene_nodepth);
            gl.delete_renderbuffer(t.ms_color);
            gl.delete_renderbuffer(t.ms_depth);
            gl.delete_texture(t.depth_tex);
            let [a, b] = t.vol;
            for x in t.bloom.into_iter().chain([t.scene, a, b]) {
                gl.delete_framebuffer(x.fbo);
                gl.delete_texture(x.tex);
            }
        }
    }

    /// Reads finished timer queries and nudges the internal resolution toward the time budget.
    unsafe fn adapt_scale(&mut self, gl: &glow::Context, q: &Quality, out: OutputRect) {
        let line_cap = q.max_lines / out.h as f32;
        let hi = q.max_scale.min(line_cap).max(0.2);
        let lo = q.min_scale.min(hi);
        if let Some(t) = &mut self.timer {
            for i in 0..t.queries.len() {
                let done = t.pending[i]
                    && unsafe {
                        gl.get_query_parameter_u32(t.queries[i], glow::QUERY_RESULT_AVAILABLE)
                    } != 0;
                if done {
                    let ns =
                        unsafe { gl.get_query_parameter_u32(t.queries[i], glow::QUERY_RESULT) };
                    t.pending[i] = false;
                    let ms = ns as f32 * 1e-6;
                    t.ema_ms = if t.ema_ms <= 0.0 {
                        ms
                    } else {
                        t.ema_ms + (ms - t.ema_ms) * 0.08
                    };
                    t.settled += 1;
                }
            }
            if t.settled >= 40 && t.ema_ms > 0.05 {
                let want = (self.scale * (q.budget_ms / t.ema_ms).sqrt()).clamp(lo, hi);
                let rel = want / self.scale;
                // Hysteresis: drop quickly when over budget, climb back only with clear headroom.
                if rel < 0.93 || rel > 1.18 {
                    self.scale += (want - self.scale) * 0.6;
                    t.ema_ms = 0.0;
                }
                t.settled = 0;
            }
        }
        self.scale = self.scale.clamp(lo, hi);
    }

    unsafe fn bind_tex(gl: &glow::Context, unit: u32, t: glow::Texture) {
        unsafe {
            gl.active_texture(glow::TEXTURE0 + unit);
            gl.bind_texture(glow::TEXTURE_2D, Some(t));
        }
    }

    unsafe fn stream<T: Copy>(gl: &glow::Context, buf: glow::Buffer, data: &[T]) {
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buf));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(data), glow::STREAM_DRAW);
        }
    }

    unsafe fn render(
        &mut self,
        gl: &glow::Context,
        f: &FrameData,
        out: OutputRect,
    ) -> Result<(), String> {
        unsafe {
            let prev_fbo = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
            self.adapt_scale(gl, &f.quality, out);
            let even = |v: f32| ((v / 8.0).round() as i32 * 8).max(16);
            let w = even(out.w as f32 * self.scale);
            let h = even(out.h as f32 * self.scale);
            let samples = f.quality.samples;
            let stale = self.targets.as_ref().is_none_or(|t| {
                t.w != w || t.h != h || (t.samples != samples && samples <= t.samples)
            });
            gl.disable(glow::SCISSOR_TEST);
            let mut redraw = self.last_serial != Some(f.serial);
            if stale {
                if let Some(t) = self.targets.take() {
                    Self::drop_targets(gl, t);
                }
                gl.active_texture(glow::TEXTURE0 + UNIT_SRC);
                self.targets = Some(Self::build_targets(gl, w, h, samples)?);
                self.history_valid = false;
                redraw = true;
            }

            let mut globals = f.globals.clone();
            globals[26] = [w as f32, h as f32, out.w as f32, out.h as f32];
            // Golden-ratio sequence for the ray-march jitter; the integer part flags usable history.
            self.frame = self.frame.wrapping_add(1);
            let phase = (self.frame % 1024) as f32 * 0.618_034;
            globals[27][3] = phase.fract() * 0.999 + if self.history_valid { 1.0 } else { 0.0 };
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.ubo));
            gl.buffer_data_u8_slice(glow::UNIFORM_BUFFER, bytes(&globals), glow::DYNAMIC_DRAW);
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, 0, Some(self.ubo));

            Self::bind_tex(gl, 0, self.noise2);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_3D, Some(self.noise3));
            Self::bind_tex(gl, 2, self.normal_ao);
            Self::bind_tex(gl, 3, self.lava);
            Self::bind_tex(gl, 4, self.bones);

            if redraw {
                let slot = self
                    .timer
                    .as_ref()
                    .and_then(|t| (!t.pending[t.next]).then_some(t.next));
                if let (Some(t), Some(s)) = (&self.timer, slot) {
                    gl.begin_query(glow::TIME_ELAPSED, t.queries[s]);
                }
                self.draw_scene(gl, f)?;
                if let (Some(t), Some(s)) = (&mut self.timer, slot) {
                    gl.end_query(glow::TIME_ELAPSED);
                    t.pending[s] = true;
                    t.next = (s + 1) % t.queries.len();
                }
                self.last_serial = Some(f.serial);
            }

            // Final composite into egui's framebuffer.
            let t = self.targets.as_ref().ok_or("render targets missing")?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, prev_fbo);
            gl.viewport(out.x, out.y, out.w, out.h);
            gl.enable(glow::SCISSOR_TEST);
            // Premultiplied, so the stage cross-fades in over the ambient glow.
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.disable(glow::DEPTH_TEST);
            Self::bind_tex(gl, UNIT_SRC, t.scene.tex);
            Self::bind_tex(gl, UNIT_AUX, t.bloom[0].tex);
            Self::bind_tex(gl, UNIT_DEPTH, t.bloom[2].tex);
            self.fullscreen(gl, self.programs.composite);

            for unit in 0..8 {
                gl.active_texture(glow::TEXTURE0 + unit);
                gl.bind_texture(glow::TEXTURE_2D, None);
            }
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_3D, None);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_buffer(glow::UNIFORM_BUFFER, None);
            gl.use_program(None);
            Ok(())
        }
    }

    unsafe fn fullscreen(&self, gl: &glow::Context, p: glow::Program) {
        unsafe {
            gl.use_program(Some(p));
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    unsafe fn draw_scene(&mut self, gl: &glow::Context, f: &FrameData) -> Result<(), String> {
        unsafe {
            let t = self.targets.as_ref().ok_or("render targets missing")?;
            let p = &self.programs;
            let elements = |m: &GpuMesh| {
                gl.bind_vertex_array(Some(m.vao));
                gl.draw_elements(glow::TRIANGLES, m.count, glow::UNSIGNED_INT, 0);
            };

            // --- Opaque, nearest first so hidden terrain is rejected early ---
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.ms_fbo));
            gl.viewport(0, 0, t.w, t.h);
            gl.color_mask(true, true, true, true);
            gl.depth_mask(true);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.disable(glow::BLEND);
            gl.disable(glow::CULL_FACE);
            gl.clear_depth_f32(1.0);
            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            if !f.bones.is_empty() {
                gl.active_texture(glow::TEXTURE4);
                gl.tex_sub_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    0,
                    0,
                    BONE_TEXELS as i32,
                    ((f.bones.len() / BONE_TEXELS).min(MAX_CHARS)) as i32,
                    glow::RGBA,
                    glow::FLOAT,
                    glow::PixelUnpackData::Slice(Some(bytes(&f.bones))),
                );
                gl.use_program(Some(p.skin));
                let first = gl.get_uniform_location(p.skin, "u_first");
                for d in &f.skins {
                    let Some(m) = self.skins.get(d.mesh as usize) else {
                        continue;
                    };
                    gl.uniform_1_i32(first.as_ref(), d.first as i32);
                    gl.bind_vertex_array(Some(m.vao));
                    gl.draw_elements_instanced(
                        glow::TRIANGLES,
                        m.count,
                        glow::UNSIGNED_INT,
                        0,
                        d.count as i32,
                    );
                }
            }
            if !f.ribbons.is_empty() {
                gl.use_program(Some(p.ribbon));
                gl.bind_vertex_array(Some(self.ribbon_vao));
                Self::stream(gl, self.ribbon_buf, &f.ribbons);
                gl.draw_arrays(glow::TRIANGLES, 0, f.ribbons.len() as i32);
            }
            if !f.capsules.is_empty() {
                gl.use_program(Some(p.capsule));
                gl.bind_vertex_array(Some(self.capsule_vao));
                Self::stream(gl, self.capsule_inst, &f.capsules);
                gl.draw_arrays_instanced(
                    glow::TRIANGLES,
                    0,
                    CAPSULE_VERTS,
                    f.capsules.len() as i32,
                );
            }
            gl.use_program(Some(p.prop));
            for (m, inst) in self.props.iter().zip(&f.props) {
                if inst.is_empty() || m.count == 0 {
                    continue;
                }
                Self::stream(gl, self.prop_inst, inst);
                gl.bind_vertex_array(Some(m.vao));
                gl.draw_elements_instanced(
                    glow::TRIANGLES,
                    m.count,
                    glow::UNSIGNED_INT,
                    0,
                    inst.len() as i32,
                );
            }
            gl.use_program(Some(p.rock));
            elements(&self.plateau);
            gl.use_program(Some(p.lake));
            elements(&self.lake);
            gl.use_program(Some(p.terrain));
            elements(&self.terrain);
            self.fullscreen(gl, p.sky);

            // --- Resolve ---
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(t.ms_fbo));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(t.scene.fbo));
            gl.blit_framebuffer(
                0,
                0,
                t.w,
                t.h,
                0,
                0,
                t.w,
                t.h,
                glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT,
                glow::NEAREST,
            );

            // --- Volumetrics: clouds, eruption column, valley fog ---
            gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(false);
            let (cur, old) = (self.vol_index, 1 - self.vol_index);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.vol[cur].fbo));
            gl.viewport(0, 0, t.vol[cur].w, t.vol[cur].h);
            Self::bind_tex(gl, UNIT_DEPTH, t.depth_tex);
            Self::bind_tex(gl, UNIT_SRC, t.vol[old].tex);
            self.fullscreen(gl, p.volume);

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.scene_nodepth));
            gl.viewport(0, 0, t.w, t.h);
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            // Destination alpha marks performers for the composite pass; leave it alone.
            gl.blend_func_separate(glow::ONE, glow::SRC_ALPHA, glow::ZERO, glow::ONE);
            Self::bind_tex(gl, UNIT_SRC, t.vol[cur].tex);
            self.fullscreen(gl, p.volume_mix);

            // --- Transparents (premultiplied; alpha 0 = additive) ---
            Self::bind_tex(gl, UNIT_DEPTH, self.noise2);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.scene.fbo));
            gl.enable(glow::DEPTH_TEST);
            gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE);
            if !f.glow.is_empty() {
                gl.use_program(Some(p.glow));
                gl.bind_vertex_array(Some(self.ribbon_vao));
                Self::stream(gl, self.ribbon_buf, &f.glow);
                gl.draw_arrays(glow::TRIANGLES, 0, f.glow.len() as i32);
            }
            if f.fountain > 0 {
                gl.use_program(Some(p.fountain));
                gl.bind_vertex_array(Some(self.empty_vao));
                gl.draw_arrays_instanced(glow::TRIANGLES, 0, 6, f.fountain as i32);
            }
            if !f.particles.is_empty() {
                gl.use_program(Some(p.particle));
                gl.bind_vertex_array(Some(self.particle_vao));
                Self::stream(gl, self.particle_inst, &f.particles);
                gl.draw_arrays_instanced(glow::TRIANGLES, 0, 6, f.particles.len() as i32);
            }
            if f.embers > 0 {
                gl.use_program(Some(p.ember));
                gl.bind_vertex_array(Some(self.empty_vao));
                gl.draw_arrays_instanced(glow::TRIANGLES, 0, 6, f.embers as i32);
            }

            // --- Bloom ---
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);
            let mut src = &t.scene;
            for b in &t.bloom {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(b.fbo));
                gl.viewport(0, 0, b.w, b.h);
                Self::bind_tex(gl, UNIT_SRC, src.tex);
                self.fullscreen(gl, p.down);
                src = b;
            }
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE);
            for i in (0..BLOOM_LEVELS - 1).rev() {
                let b = &t.bloom[i];
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(b.fbo));
                gl.viewport(0, 0, b.w, b.h);
                Self::bind_tex(gl, UNIT_SRC, t.bloom[i + 1].tex);
                self.fullscreen(gl, p.up);
            }
            gl.disable(glow::BLEND);
            gl.depth_mask(true);
            gl.depth_func(glow::LESS);
            self.vol_index = old;
            self.history_valid = true;
            Ok(())
        }
    }

    unsafe fn destroy(mut self, gl: &glow::Context) {
        unsafe {
            if let Some(t) = self.targets.take() {
                Self::drop_targets(gl, t);
            }
            let p = &self.programs;
            for prog in [
                p.sky,
                p.terrain,
                p.lake,
                p.rock,
                p.prop,
                p.skin,
                p.capsule,
                p.ribbon,
                p.glow,
                p.particle,
                p.ember,
                p.fountain,
                p.volume,
                p.volume_mix,
                p.down,
                p.up,
                p.composite,
            ] {
                gl.delete_program(prog);
            }
            for tex in [
                self.noise2,
                self.noise3,
                self.normal_ao,
                self.lava,
                self.bones,
            ] {
                gl.delete_texture(tex);
            }
            for m in self.skins.iter().chain(&self.props).chain([
                &self.terrain,
                &self.plateau,
                &self.lake,
            ]) {
                gl.delete_vertex_array(m.vao);
                gl.delete_buffer(m.vbo);
                gl.delete_buffer(m.ibo);
            }
            for vao in [
                self.empty_vao,
                self.capsule_vao,
                self.ribbon_vao,
                self.particle_vao,
            ] {
                gl.delete_vertex_array(vao);
            }
            for b in [
                self.ubo,
                self.prop_inst,
                self.capsule_inst,
                self.ribbon_buf,
                self.particle_inst,
            ] {
                gl.delete_buffer(b);
            }
            if let Some(t) = self.timer {
                t.queries.into_iter().for_each(|q| gl.delete_query(q));
            }
        }
    }
}

/// Vertices generated per capsule in `capsule.vert` (8 sides, 5 rings + caps).
const CAPSULE_VERTS: i32 = 8 * 5 * 6;

fn vert_layout_skin(gl: &glow::Context) {
    let stride = std::mem::size_of::<SkinVert>();
    unsafe {
        attribs(gl, stride, 0, &[(0, 3, 0), (1, 3, 12)]);
        for (loc, norm, off) in [(2, true, 24), (3, false, 28), (4, true, 32)] {
            gl.enable_vertex_attrib_array(loc);
            gl.vertex_attrib_pointer_f32(loc, 4, glow::UNSIGNED_BYTE, norm, stride as i32, off);
        }
    }
}
