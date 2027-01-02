//! A picture beside the screen. A full-screen scene that would cost too much at the size of the window
//! is painted here with fewer pixels and then enlarged. The picture stays, so a frame of the interface
//! in which the scene did not move costs next to nothing.

use eframe::egui_glow::ShaderVersion;
use eframe::glow::{self, HasContext};

const VERT: &str = "out vec2 v_uv;
void main() {
    vec2 at = vec2((gl_VertexID == 1) ? 2.0 : 0.0, (gl_VertexID == 2) ? 2.0 : 0.0);
    v_uv = at;
    gl_Position = vec4(at * 2.0 - 1.0, 0.0, 1.0);
}";
const FRAG: &str = "uniform sampler2D u_picture;
in vec2 v_uv;
out vec4 o_color;
void main() { o_color = texture(u_picture, v_uv); }";

struct Picture {
    size: [i32; 2],
    fbo: glow::Framebuffer,
    texture: glow::Texture,
    /// Number of the scene that is on it.
    shows: Option<u64>,
}

/// One for every scene that paints straight onto the screen. Holds nothing until it is needed.
#[derive(Default)]
pub struct Easel {
    tools: Option<(glow::Program, glow::VertexArray)>,
    picture: Option<Picture>,
}

impl Easel {
    /// Shows scene number `serial` in the current viewport. `paint` is only called when that one is not
    /// on the picture yet, and gets the height it should paint for.
    ///
    /// # Safety
    /// `gl` has to be current, and always the same one.
    pub unsafe fn show(&mut self, gl: &glow::Context, share: f32, serial: u64, paint: impl FnOnce(f32)) -> Result<(), String> {
        unsafe {
            let mut view = [0; 4];
            gl.get_parameter_i32_slice(glow::VIEWPORT, &mut view);
            if view[2] < 1 || view[3] < 1 {
                return Ok(());
            }
            let size = [view[2], view[3]].map(|v| ((v as f32 * share).round() as i32).max(1));
            let screen = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
            self.fit(gl, size, screen)?;
            let Some(picture) = &mut self.picture else { return Ok(()) };
            if picture.shows != Some(serial) {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(picture.fbo));
                gl.viewport(0, 0, size[0], size[1]);
                gl.disable(glow::SCISSOR_TEST);
                gl.clear_color(0.0, 0.0, 0.0, 0.0);
                gl.clear(glow::COLOR_BUFFER_BIT);
                paint(size[1] as f32);
                picture.shows = Some(serial);
                gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
                gl.viewport(view[0], view[1], view[2], view[3]);
                gl.enable(glow::SCISSOR_TEST);
            }
            let (program, corners) = match self.tools {
                Some(t) => t,
                None => *self.tools.insert((compile(gl)?, gl.create_vertex_array()?)),
            };
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
            gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(picture.texture));
            gl.use_program(Some(program));
            gl.bind_vertex_array(Some(corners));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
            gl.use_program(None);
            gl.bind_texture(glow::TEXTURE_2D, None);
            Ok(())
        }
    }

    unsafe fn fit(&mut self, gl: &glow::Context, size: [i32; 2], screen: Option<glow::Framebuffer>) -> Result<(), String> {
        if self.picture.as_ref().is_some_and(|p| p.size == size) {
            return Ok(());
        }
        unsafe {
            self.forget(gl);
            gl.active_texture(glow::TEXTURE0);
            let texture = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            for (key, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
            }
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, size[0], size[1], 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
            gl.bind_texture(glow::TEXTURE_2D, None);
            let fbo = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(texture), 0);
            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
            self.picture = Some(Picture { size, fbo, texture, shows: None });
            if status != glow::FRAMEBUFFER_COMPLETE {
                self.forget(gl);
                return Err(format!("no picture beside the screen ({status:#x})"));
            }
        }
        Ok(())
    }

    /// Frees the picture, for scenes that paint on the screen again.
    ///
    /// # Safety
    /// See [`Easel::show`].
    pub unsafe fn forget(&mut self, gl: &glow::Context) {
        if let Some(p) = self.picture.take() {
            unsafe {
                gl.delete_framebuffer(p.fbo);
                gl.delete_texture(p.texture);
            }
        }
    }

    /// # Safety
    /// See [`Easel::show`].
    pub unsafe fn destroy(mut self, gl: &glow::Context) {
        unsafe {
            self.forget(gl);
            if let Some((program, corners)) = self.tools {
                gl.delete_program(program);
                gl.delete_vertex_array(corners);
            }
        }
    }
}

unsafe fn compile(gl: &glow::Context) -> Result<glow::Program, String> {
    let header = match ShaderVersion::get(gl) {
        ShaderVersion::Es300 | ShaderVersion::Es100 => "#version 300 es\nprecision highp float;\nprecision highp int;\n",
        _ => "#version 140\n",
    };
    unsafe {
        let program = gl.create_program()?;
        let mut good = true;
        let mut log = String::new();
        for (kind, source) in [(glow::VERTEX_SHADER, VERT), (glow::FRAGMENT_SHADER, FRAG)] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, &format!("{header}{source}"));
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                good = false;
                log += &gl.get_shader_info_log(shader);
            }
            gl.attach_shader(program, shader);
            // Goes away together with the program.
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        if !good || !gl.get_program_link_status(program) {
            log += &gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(log);
        }
        Ok(program)
    }
}
