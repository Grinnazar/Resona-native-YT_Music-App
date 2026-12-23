use std::sync::{Arc, Mutex};

use eframe::egui_glow::{self, ShaderVersion};
use eframe::glow::{self, HasContext};

use super::classifier::ProgressGenre;
use super::sim::{DATA_TEX_H, DATA_TEX_W};

const COMMON_GLSL: &str = include_str!("shaders/common.glsl");

const FRAG_SOURCES: [&str; 10] = [
    include_str!("shaders/01_vine.frag"),
    include_str!("shaders/02_piano.frag"),
    include_str!("shaders/03_lava.frag"),
    include_str!("shaders/04_spark.frag"),
    include_str!("shaders/05_water.frag"),
    include_str!("shaders/06_tube.frag"),
    include_str!("shaders/07_eq.frag"),
    include_str!("shaders/08_laser.frag"),
    include_str!("shaders/09_firefly.frag"),
    include_str!("shaders/10_constellation.frag"),
];

const VERT_BODY: &str = r#"
out vec2 v_uv;
void main() {
    vec2 pos = vec2(
        (gl_VertexID == 1) ? 3.0 : -1.0,
        (gl_VertexID == 2) ? 3.0 : -1.0
    );
    gl_Position = vec4(pos, 0.0, 1.0);
    v_uv = pos * 0.5 + 0.5;
}
"#;

/// Per-draw uniforms + simulation data snapshot cloned cleanly into each `egui::PaintCallback`.
#[derive(Clone)]
pub struct ProgressDrawPayload {
    pub genre: ProgressGenre,
    pub rect_uniform: [f32; 4], // (bar_u0, bar_u1, rail_v, bar_w_pt)
    pub size_pt: [f32; 2],      // (viewport_w_pt, viewport_h_pt)
    pub progress: f32,
    pub time: f32,
    pub audio: [f32; 4],        // (rms, bass, mid, high)
    pub audio2: [f32; 4],       // (heat, drop_flash, beat_pulse, hover_t)
    pub interact: [f32; 4],     // (hover_x_norm, dragging_t, is_playing, particle_count)
    pub accent: [f32; 4],       // (primary_r, primary_g, primary_b, cap_recoil_x)
    pub extra: [f32; 4],        // (cap_melt_heat, global_warmth, track_seed, master_alpha)
    pub data_rgba: Arc<[f32]>,  // DATA_TEX_W * DATA_TEX_H * 4 floats
}

struct CompiledProgram {
    program: glow::Program,
    u_data: Option<glow::UniformLocation>,
    u_rect: Option<glow::UniformLocation>,
    u_size: Option<glow::UniformLocation>,
    u_progress: Option<glow::UniformLocation>,
    u_time: Option<glow::UniformLocation>,
    u_audio: Option<glow::UniformLocation>,
    u_audio2: Option<glow::UniformLocation>,
    u_interact: Option<glow::UniformLocation>,
    u_accent: Option<glow::UniformLocation>,
    u_extra: Option<glow::UniformLocation>,
}

struct GpuResources {
    vao: glow::VertexArray,
    data_tex: glow::Texture,
    programs: [Option<CompiledProgram>; 10],
}

/// Thread-safe lazy OpenGL 3.3 / GLSL 140 / GLES 3.00 shader bank for all 10 progress bars.
#[derive(Default)]
pub struct ProgressGpuBank {
    inner: Mutex<Option<GpuResources>>,
    failed: Mutex<bool>,
}

impl ProgressGpuBank {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Compiles shaders lazily on the OpenGL render thread and executes the draw for `payload`.
    pub fn paint(self: &Arc<Self>, gl: &glow::Context, payload: &ProgressDrawPayload) {
        if *self.failed.lock().unwrap_or_else(|e| e.into_inner()) {
            return;
        }
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_none() {
            match init_gpu_resources(gl) {
                Ok(res) => *guard = Some(res),
                Err(err) => {
                    tracing::error!(error = %err, "failed to initialize adaptive progress bar GL shaders");
                    *self.failed.lock().unwrap_or_else(|e| e.into_inner()) = true;
                    return;
                }
            }
        }
        let Some(res) = guard.as_ref() else {
            return;
        };
        let Some(prog) = res.programs[payload.genre.index()].as_ref() else {
            return;
        };

        unsafe {
            // Upload 256 x 4 RGBA32F simulation + particle data texture (~16 KB, <0.01ms!)
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(res.data_tex));
            let bytes: &[u8] = std::slice::from_raw_parts(
                payload.data_rgba.as_ptr() as *const u8,
                payload.data_rgba.len() * std::mem::size_of::<f32>(),
            );
            gl.tex_sub_image_2d(
                glow::TEXTURE_2D,
                0,
                0,
                0,
                DATA_TEX_W as i32,
                DATA_TEX_H as i32,
                glow::RGBA,
                glow::FLOAT,
                glow::PixelUnpackData::Slice(Some(bytes)),
            );

            // Premultiplied alpha compositing (exact match with egui_glow):
            // src.rgb * 1 + dst.rgb * (1 - src.a) => solid surfaces occlude & emissive glows ADD!
            gl.enable(glow::BLEND);
            gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
            gl.blend_func_separate(
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ONE_MINUS_DST_ALPHA,
                glow::ONE,
            );
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);

            gl.use_program(Some(prog.program));
            gl.uniform_1_i32(prog.u_data.as_ref(), 0);
            gl.uniform_4_f32(
                prog.u_rect.as_ref(),
                payload.rect_uniform[0],
                payload.rect_uniform[1],
                payload.rect_uniform[2],
                payload.rect_uniform[3],
            );
            gl.uniform_2_f32(prog.u_size.as_ref(), payload.size_pt[0], payload.size_pt[1]);
            gl.uniform_1_f32(prog.u_progress.as_ref(), payload.progress);
            gl.uniform_1_f32(prog.u_time.as_ref(), payload.time);
            gl.uniform_4_f32(
                prog.u_audio.as_ref(),
                payload.audio[0],
                payload.audio[1],
                payload.audio[2],
                payload.audio[3],
            );
            gl.uniform_4_f32(
                prog.u_audio2.as_ref(),
                payload.audio2[0],
                payload.audio2[1],
                payload.audio2[2],
                payload.audio2[3],
            );
            gl.uniform_4_f32(
                prog.u_interact.as_ref(),
                payload.interact[0],
                payload.interact[1],
                payload.interact[2],
                payload.interact[3],
            );
            gl.uniform_4_f32(
                prog.u_accent.as_ref(),
                payload.accent[0],
                payload.accent[1],
                payload.accent[2],
                payload.accent[3],
            );
            gl.uniform_4_f32(
                prog.u_extra.as_ref(),
                payload.extra[0],
                payload.extra[1],
                payload.extra[2],
                payload.extra[3],
            );

            gl.bind_vertex_array(Some(res.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.use_program(None);
        }
    }

    /// Cleanly releases OpenGL resources on window exit.
    pub fn destroy(&self, gl: &glow::Context) {
        if let Some(res) = self.inner.lock().unwrap_or_else(|e| e.into_inner()).take() {
            unsafe {
                for p in res.programs.into_iter().flatten() {
                    gl.delete_program(p.program);
                }
                gl.delete_texture(res.data_tex);
                gl.delete_vertex_array(res.vao);
            }
        }
    }

    /// Creates an `egui::PaintCallback` ready to hand to `painter.add(...)`.
    pub fn make_callback(
        self: &Arc<Self>,
        rect: egui::Rect,
        payload: ProgressDrawPayload,
    ) -> egui::PaintCallback {
        let bank = Arc::clone(self);
        egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |_info, painter| {
                bank.paint(painter.gl(), &payload);
            })),
        }
    }
}

fn glsl_header(ver: ShaderVersion) -> &'static str {
    match ver {
        ShaderVersion::Es300 => "#version 300 es\nprecision highp float;\nprecision highp int;\n",
        ShaderVersion::Gl140 => "#version 140\n",
        ShaderVersion::Gl120 | ShaderVersion::Es100 => "#version 140\n",
    }
}

fn init_gpu_resources(gl: &glow::Context) -> Result<GpuResources, String> {
    let ver = ShaderVersion::get(gl);
    let header = glsl_header(ver);
    let vert_src = format!("{header}{VERT_BODY}");

    unsafe {
        let vao = gl
            .create_vertex_array()
            .map_err(|e| format!("create_vertex_array: {e}"))?;

        let data_tex = gl
            .create_texture()
            .map_err(|e| format!("create_texture: {e}"))?;
        gl.bind_texture(glow::TEXTURE_2D, Some(data_tex));
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::NEAREST as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::NEAREST as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_S,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_T,
            glow::CLAMP_TO_EDGE as i32,
        );
        let zeros = vec![0u8; DATA_TEX_W * DATA_TEX_H * 4 * std::mem::size_of::<f32>()];
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA32F as i32,
            DATA_TEX_W as i32,
            DATA_TEX_H as i32,
            0,
            glow::RGBA,
            glow::FLOAT,
            glow::PixelUnpackData::Slice(Some(&zeros)),
        );
        gl.bind_texture(glow::TEXTURE_2D, None);

        let mut programs: [Option<CompiledProgram>; 10] = Default::default();
        let mut compiled_ok = 0usize;
        for (idx, frag_body) in FRAG_SOURCES.iter().enumerate() {
            let frag_src = format!("{header}{COMMON_GLSL}\n{frag_body}");
            match compile_program(gl, &vert_src, &frag_src, idx) {
                Ok(p) => {
                    programs[idx] = Some(p);
                    compiled_ok += 1;
                }
                Err(err) => {
                    tracing::error!(shader_index = idx + 1, error = %err, "progress bar GLSL compile failed");
                }
            }
        }
        if compiled_ok == 0 {
            gl.delete_texture(data_tex);
            gl.delete_vertex_array(vao);
            return Err("all 10 progress bar GLSL shaders failed to compile".into());
        }
        tracing::info!(
            compiled_ok,
            ?ver,
            "initialized Genre-Adaptive Progress Lines OpenGL shader bank"
        );
        Ok(GpuResources {
            vao,
            data_tex,
            programs,
        })
    }
}

unsafe fn compile_program(
    gl: &glow::Context,
    vert_src: &str,
    frag_src: &str,
    idx: usize,
) -> Result<CompiledProgram, String> {
    let vs = gl
        .create_shader(glow::VERTEX_SHADER)
        .map_err(|e| format!("vs create: {e}"))?;
    gl.shader_source(vs, vert_src);
    gl.compile_shader(vs);
    if !gl.get_shader_compile_status(vs) {
        let log = gl.get_shader_info_log(vs);
        gl.delete_shader(vs);
        return Err(format!("vs[{idx}] compile error: {log}"));
    }

    let fs = gl
        .create_shader(glow::FRAGMENT_SHADER)
        .map_err(|e| format!("fs create: {e}"))?;
    gl.shader_source(fs, frag_src);
    gl.compile_shader(fs);
    if !gl.get_shader_compile_status(fs) {
        let log = gl.get_shader_info_log(fs);
        gl.delete_shader(vs);
        gl.delete_shader(fs);
        return Err(format!("fs[{idx}] compile error: {log}"));
    }

    let program = gl
        .create_program()
        .map_err(|e| format!("program create: {e}"))?;
    gl.attach_shader(program, vs);
    gl.attach_shader(program, fs);
    gl.link_program(program);
    gl.detach_shader(program, vs);
    gl.detach_shader(program, fs);
    gl.delete_shader(vs);
    gl.delete_shader(fs);

    if !gl.get_program_link_status(program) {
        let log = gl.get_program_info_log(program);
        gl.delete_program(program);
        return Err(format!("link[{idx}] error: {log}"));
    }

    Ok(CompiledProgram {
        u_data: gl.get_uniform_location(program, "u_data"),
        u_rect: gl.get_uniform_location(program, "u_rect"),
        u_size: gl.get_uniform_location(program, "u_size"),
        u_progress: gl.get_uniform_location(program, "u_progress"),
        u_time: gl.get_uniform_location(program, "u_time"),
        u_audio: gl.get_uniform_location(program, "u_audio"),
        u_audio2: gl.get_uniform_location(program, "u_audio2"),
        u_interact: gl.get_uniform_location(program, "u_interact"),
        u_accent: gl.get_uniform_location(program, "u_accent"),
        u_extra: gl.get_uniform_location(program, "u_extra"),
        program,
    })
}
