//! Headless render lab: `cargo test --release -p ui-app stage_lab -- --ignored --nocapture`.
//!
//! Renders scripted scenarios to PNG through an offscreen EGL context so the stage can be judged
//! without playing music. Controlled by environment variables:
//! `LAB_OUT` (dir), `LAB_SCENES` (comma list), `LAB_SIZE` (`WxH`), `LAB_SCALE`, `LAB_FRAMES`,
//! `LAB_EVERY`, `LAB_GPU` (EGL device index), `LAB_ES` (1 = OpenGL ES 3), `LAB_QUALITY` (0..2),
//! `LAB_GUESTS`, `LAB_WARM`, `LAB_AFTER`, `LAB_PROGRESS`, `LAB_BPM`, `LAB_UI`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use eframe::glow::{self, HasContext};
use glutin::api::egl::{device::Device, display::Display};
use glutin::config::{ConfigSurfaceTypes, ConfigTemplateBuilder};
use glutin::context::{ContextApi, ContextAttributesBuilder, Version};
use glutin::display::GlDisplay;

use super::director::View;
use super::frame::{FrameData, Quality};
use super::gpu::{OutputRect, StageGpuBank};
use super::{Show, build_assets};

fn env<T: std::str::FromStr>(key: &str, default: T) -> T {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// `(name, seed, energy, warm-up seconds, prime an eruption)`
const SCENES: &[(&str, f32, f32, f32, bool)] = &[
    ("calm", 0.10, 0.16, 12.0, false),
    ("groove", 0.35, 0.55, 14.0, false),
    ("heavy", 0.60, 0.95, 16.0, false),
    ("strain", 0.35, 0.95, 16.0, true),
    ("erupt", 0.60, 0.95, 16.0, true),
    ("dawn", 0.85, 0.75, 14.0, false),
];

#[test]
#[ignore = "needs a GPU; writes PNG files"]
fn stage_lab() {
    let out_dir = PathBuf::from(env("LAB_OUT", "target/stage-lab".to_owned()));
    std::fs::create_dir_all(&out_dir).expect("create output dir");
    let size: String = env("LAB_SIZE", "1910x1000".to_owned());
    let (w, h) = size.split_once('x').expect("LAB_SIZE=WxH");
    let (w, h): (i32, i32) = (w.parse().expect("width"), h.parse().expect("height"));
    let want: String = env("LAB_SCENES", "groove".to_owned());

    let device = Device::query_devices()
        .expect("EGL devices")
        .nth(env("LAB_GPU", 0usize))
        .expect("EGL device");
    // SAFETY: standard headless EGL bring-up; the context stays current on this thread.
    let gl = unsafe {
        let display = Display::with_device(&device, None).expect("EGL display");
        let template = ConfigTemplateBuilder::new()
            .with_surface_type(ConfigSurfaceTypes::empty())
            .build();
        let config = display
            .find_configs(template)
            .expect("configs")
            .next()
            .expect("config");
        let attrs = ContextAttributesBuilder::new()
            .with_context_api(if env("LAB_ES", 0) == 1 {
                ContextApi::Gles(Some(Version::new(3, 0)))
            } else {
                ContextApi::OpenGl(Some(Version::new(3, 3)))
            })
            .build(None);
        let ctx = display.create_context(&config, &attrs).expect("context");
        std::mem::forget(ctx.make_current_surfaceless().expect("surfaceless"));
        glow::Context::from_loader_function_cstr(|s| display.get_proc_address(s))
    };
    println!("GPU: {}", unsafe {
        gl.get_parameter_string(glow::RENDERER)
    });

    let t = Instant::now();
    let assets = build_assets(4, 1.0);
    println!("assets built in {:.2}s", t.elapsed().as_secs_f32());
    let bank = StageGpuBank::new();
    assert!(bank.assets.set(assets).is_ok());
    let assets = bank.assets.get().expect("assets");

    let (fbo, tex) = unsafe {
        let tex = gl.create_texture().expect("tex");
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            w,
            h,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(None),
        );
        let fbo = gl.create_framebuffer().expect("fbo");
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(tex),
            0,
        );
        gl.scissor(0, 0, w, h);
        (fbo, tex)
    };

    let dt = 1.0 / 60.0;
    let frames: usize = env("LAB_FRAMES", 1);
    let every: usize = env("LAB_EVERY", 6);
    let scale: f32 = env("LAB_SCALE", 0.75);
    let hide_ui: bool = env("LAB_UI", 1) == 0;
    for &(name, seed, energy, warm, erupt) in SCENES {
        if !want.split(',').any(|s| s == name || s == "all") {
            continue;
        }
        let bpm = env("LAB_BPM", 132.0);
        let view = View {
            aspect: w as f32 / h as f32,
            progress: env("LAB_PROGRESS", 0.18),
            ..View::default()
        };
        let mut show = Show::new(seed, assets);
        show.crowd_size = [16, 30, 46][env("LAB_QUALITY", 2usize).min(2)];
        for _ in 0..(env("LAB_WARM", warm) / dt) as usize {
            show.step_synth(dt, energy, bpm, &view);
        }
        if env("LAB_GUESTS", 0) == 1 {
            show.titan.summon();
            show.dragon.summon();
            for _ in 0..(env("LAB_AFTER", 6.0) / dt) as usize {
                show.step_synth(dt, energy, bpm, &view);
            }
        }
        if erupt {
            show.director.prime_eruption();
            let limit = if name == "strain" { 1.1 } else { 30.0 };
            let mut t = 0.0;
            while t < limit && !show.director.is_erupting() {
                show.step_synth(dt, energy, bpm, &view);
                t += dt;
            }
            for _ in 0..(env("LAB_AFTER", 2.4) / dt) as usize {
                show.step_synth(dt, energy, bpm, &view);
            }
        }
        let mut frame = FrameData {
            quality: match env("LAB_QUALITY", 2) {
                0 => Quality::EFFICIENT,
                1 => Quality::BALANCED,
                _ => Quality::BEAUTIFUL,
            },
            ..FrameData::default()
        };
        let out = OutputRect { x: 0, y: 0, w, h };
        let draw = |show: &Show, frame: &mut FrameData| {
            show.write(frame, &view);
            unsafe { gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo)) };
            bank.force_scale(scale);
            bank.paint(&gl, frame, out);
            assert!(!bank.failed(), "renderer failed");
            let err = unsafe { gl.get_error() };
            assert_eq!(err, glow::NO_ERROR, "GL error 0x{err:x}");
        };
        // Let the temporal volumetrics converge.
        for _ in 0..24 {
            show.step_synth(dt, energy, bpm, &view);
            draw(&show, &mut frame);
        }
        for i in 0..frames {
            for _ in 0..if i == 0 { 0 } else { every } {
                show.step_synth(dt, energy, bpm, &view);
                draw(&show, &mut frame);
            }
            let mut px = vec![0u8; (w * h * 4) as usize];
            unsafe {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
                gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
                gl.read_pixels(
                    0,
                    0,
                    w,
                    h,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelPackData::Slice(Some(&mut px)),
                );
            }
            let row = w as usize * 4;
            let mut img = Vec::with_capacity(px.len() / 4 * 3);
            for y in (0..h as usize).rev() {
                for (x, c) in px[y * row..(y + 1) * row].chunks_exact(4).enumerate() {
                    let ui = !hide_ui
                        && ui_mock(x as f32 / w as f32, 1.0 - y as f32 / h as f32, view.aspect);
                    let k = if ui { 0.25 } else { 1.0 };
                    img.extend(
                        c[..3]
                            .iter()
                            .map(|v| (*v as f32 * k + (1.0 - k) * 40.0) as u8),
                    );
                }
            }
            let file = out_dir.join(if frames == 1 {
                format!("{name}.png")
            } else {
                format!("{name}_{i:03}.png")
            });
            image::save_buffer(&file, &img, w as u32, h as u32, image::ColorType::Rgb8)
                .expect("save png");
        }
        // Timing pass.
        for _ in 0..90 {
            show.step_synth(dt, energy, bpm, &view);
            draw(&show, &mut frame);
            unsafe { gl.finish() };
        }
        let t = Instant::now();
        for _ in 0..240 {
            show.step_synth(dt, energy, bpm, &view);
            show.write(&mut frame, &view);
        }
        let cpu = t.elapsed().as_secs_f32() / 240.0 * 1000.0;
        println!("{name}: gpu/scale {:?}  cpu sim {cpu:.2} ms", bank.stats());
    }
    bank.destroy(&gl);
    unsafe {
        gl.delete_framebuffer(fbo);
        gl.delete_texture(tex);
    }
    drop(Arc::new(()));
}

/// Dims the regions covered by the cover art and the transport deck, for composition checks.
fn ui_mock(x: f32, y_top: f32, aspect: f32) -> bool {
    let dx = (x - 0.5) * aspect;
    let art = dx.abs() < 0.228 && (0.07..0.525).contains(&y_top);
    let deck = dx.abs() < 0.30 && (0.712..0.922).contains(&y_top);
    art || deck
}
