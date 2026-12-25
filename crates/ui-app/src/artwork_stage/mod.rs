//! Fullscreen cinematic artwork stages.
//!
//! Metal / hard rock plays on **the Caldera**: a real-time 3D world where a band and a crowd perform
//! in front of a lava lake and a volcano whose behaviour is driven by the song. Everything is
//! procedural; static assets are baked once on worker threads the first time the stage opens.

mod audio;
mod beasts;
mod body;
mod crowd;
mod director;
mod frame;
mod geom;
mod gpu;
#[cfg(all(test, target_os = "linux"))]
mod lab;
mod math;
mod performers;
mod props;
mod rig;
mod world;

use std::sync::{Arc, Mutex};
use std::time::Instant;

use audio_engine::AudioTelemetrySnapshot;
use egui::{Painter, Rect};

use crate::progress_bar::ProgressGenre;
use crate::theme::{AlbumPalette, ReactiveLevel};
use audio::{AudioFeel, Feel};
use beasts::{Dragon, Titan};
use crowd::Crowd;
use director::{Director, View};
use frame::{FrameData, Quality};
use gpu::{StageAssets, StageGpuBank};
use math::{V3, v3};
use performers::Band;

/// Builds all static geometry, textures and characters (about a second on worker threads).
fn build_assets(threads: usize, detail: f32) -> StageAssets {
    use body::{FEMALE, MALE, Outfit};
    std::thread::scope(|s| {
        // Order matches `frame::Skin`.
        let jobs = [
            s.spawn(move || body::hero(&MALE, Outfit::Guitarist, true, detail)),
            s.spawn(move || body::hero(&FEMALE, Outfit::Singer, false, detail)),
            s.spawn(move || body::fan(&MALE, detail)),
            s.spawn(move || body::fan(&FEMALE, detail)),
            s.spawn(move || body::titan(detail)),
        ];
        let world = world::build(threads, detail);
        let (skeletons, skins) = jobs
            .into_iter()
            .map(|j| j.join().expect("character sculpting panicked"))
            .unzip();
        StageAssets {
            world,
            skins,
            skeletons,
            props: props::build(),
        }
    })
}

/// One running show: musical feel plus every simulated actor.
struct Show {
    audio: AudioFeel,
    feel: Feel,
    director: Director,
    band: Band,
    crowd: Crowd,
    titan: Titan,
    dragon: Dragon,
    crowd_size: usize,
}

impl Show {
    fn new(seed: f32, assets: &StageAssets) -> Self {
        let sk = &assets.skeletons;
        Self {
            audio: AudioFeel::default(),
            feel: Feel::default(),
            director: Director::new(seed, assets.world.crater),
            band: Band::new(&sk[0], &sk[1], seed),
            crowd: Crowd::new(&sk[2], &sk[3], seed),
            titan: Titan::new(&sk[4], seed),
            dragon: Dragon::new(seed),
            crowd_size: Quality::BEAUTIFUL.crowd,
        }
    }

    fn step(&mut self, dt: f32, snap: AudioTelemetrySnapshot, view: &View) {
        self.feel = self.audio.step(dt, snap);
        self.director.step(dt, &self.feel);
        self.band.step(dt, &self.feel, &mut self.director, view);
        self.crowd
            .step(dt, &self.feel, &mut self.director, view, self.crowd_size);
        self.titan.step(dt, &self.feel, &mut self.director, view);
        self.dragon.step(dt, &self.feel, &mut self.director, view);
    }

    /// Advances with synthetic music of the given energy (demo mode, buffering, warm-up).
    fn step_synth(&mut self, dt: f32, energy: f32, bpm: f32, view: &View) {
        let s = self.audio.synth(dt, energy, bpm);
        self.step(dt, s, view);
    }

    fn write(&self, out: &mut FrameData, view: &View) {
        out.clear();
        self.director.write(out, &self.feel, view);
        self.band
            .write(out, self.director.cam.pos, &self.feel, view);
        self.crowd.write(out, &self.director);
        self.titan.write(out);
        self.dragon.write(out);
        if let Some(p) = self.director.dragon_fire {
            out.globals[35] = [p.x, p.y, p.z, self.dragon.breath()];
        }
        out.serial = out.serial.wrapping_add(1);
    }
}

fn color(c: egui::Color32) -> V3 {
    let f = |v: u8| (v as f32 / 255.0).powf(2.2);
    v3(f(c.r()), f(c.g()), f(c.b()))
}

/// Preview scenarios for `--demo-stage` (screenshots and the live demo without music).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StageDemo {
    Calm,
    #[default]
    Groove,
    Heavy,
    Eruption,
    /// Heavy music with the lava titan and the dragon already on their way.
    Guests,
}

impl StageDemo {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "calm" | "quiet" => Self::Calm,
            "groove" | "verse" => Self::Groove,
            "heavy" | "chorus" => Self::Heavy,
            "eruption" | "erupt" | "climax" => Self::Eruption,
            "guests" | "titan" | "dragon" => Self::Guests,
            _ => return None,
        })
    }

    const fn energy(self) -> f32 {
        match self {
            Self::Calm => 0.16,
            Self::Groove => 0.55,
            Self::Heavy | Self::Eruption | Self::Guests => 0.95,
        }
    }
}

/// Everything `ArtworkStageController::update` needs from the app for one frame.
pub struct StageInput<'a> {
    /// Overlay is open and the window is visible.
    pub active: bool,
    pub genre: ProgressGenre,
    pub track_id: Option<&'a str>,
    pub track_seed: f32,
    pub is_playing: bool,
    pub animations_enabled: bool,
    pub live_telemetry: bool,
    pub snap: AudioTelemetrySnapshot,
    pub level: ReactiveLevel,
    pub screenshot: bool,
    pub now: Instant,
}

/// Owned by `YtMusicApp`; does zero CPU and GPU work unless a stage is on screen.
pub struct ArtworkStageController {
    bank: Arc<StageGpuBank>,
    baking: bool,
    show: Option<Show>,
    track_id: Option<String>,
    frame: Arc<Mutex<FrameData>>,
    view: View,
    drawn: Mutex<Option<View>>,
    dirty: bool,
    quality: Quality,
    opacity: f32,
    /// Seconds of hidden simulation left before the stage may appear.
    warmup: f32,
    last_tick: Instant,
    pub demo: Option<StageDemo>,
}

impl ArtworkStageController {
    pub fn new(demo: Option<StageDemo>) -> Self {
        Self {
            bank: StageGpuBank::new(),
            baking: false,
            show: None,
            track_id: None,
            frame: Arc::new(Mutex::new(FrameData::default())),
            view: View::default(),
            drawn: Mutex::new(None),
            dirty: false,
            quality: Quality::default(),
            opacity: 0.0,
            warmup: 0.0,
            last_tick: Instant::now(),
            demo,
        }
    }

    /// `true` if a cinematic stage exists for `genre` and the GPU can run it.
    pub fn has_scene_for(&self, genre: ProgressGenre) -> bool {
        matches!(genre, ProgressGenre::MetalHardRock) && !self.bank.failed()
    }

    /// 0 while assets are still baking, fading to 1 once the stage is live.
    pub fn opacity(&self) -> f32 {
        self.opacity
    }

    pub fn destroy_gl(&self, gl: &eframe::glow::Context) {
        self.bank.destroy(gl);
    }

    fn bake(&mut self, ctx: &egui::Context, blocking: bool) {
        if self.baking {
            return;
        }
        self.baking = true;
        let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
        let threads = (cores / 2).clamp(1, 4);
        if blocking {
            let _ = self.bank.assets.set(build_assets(threads, 1.0));
            return;
        }
        let bank = Arc::clone(&self.bank);
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("resona-stage-bake".into())
            .spawn(move || {
                let _ = bank.assets.set(build_assets(threads, 1.0));
                ctx.request_repaint();
            });
        if let Err(err) = spawned {
            tracing::error!(error = %err, "could not start stage baking");
            self.baking = false;
        }
    }

    pub fn update(&mut self, ctx: &egui::Context, inp: StageInput<'_>) {
        let dt = inp
            .now
            .saturating_duration_since(self.last_tick)
            .as_secs_f32()
            .clamp(0.0, 0.05);
        self.last_tick = inp.now;
        if !inp.active || !self.has_scene_for(inp.genre) {
            self.opacity = 0.0;
            return;
        }
        self.quality = match inp.level {
            ReactiveLevel::Subtle => Quality::EFFICIENT,
            ReactiveLevel::Dynamic => Quality::BALANCED,
            ReactiveLevel::Vivid => Quality::BEAUTIFUL,
        };
        self.bake(ctx, inp.screenshot);
        let Some(assets) = self.bank.assets.get() else {
            return;
        };

        let still = inp.screenshot || !inp.animations_enabled;
        if self.show.is_none() || inp.track_id != self.track_id.as_deref() {
            self.track_id = inp.track_id.map(str::to_owned);
            self.show = Some(Show::new(inp.track_seed, assets));
            // Hair, cloth and crowd settle off screen before the stage fades in.
            self.warmup = if still || self.demo.is_some() {
                14.0
            } else {
                2.5
            };
            self.opacity = 0.0;
        }
        let Some(show) = &mut self.show else {
            return;
        };
        show.crowd_size = self.quality.crowd;
        if self.warmup > 0.0 {
            const STEP: f32 = 1.0 / 45.0;
            let energy = self
                .demo
                .map_or(if still { 0.55 } else { 0.35 }, StageDemo::energy);
            // Spread over several frames so changing tracks never stalls the interface.
            let mut budget = if still || self.demo.is_some() {
                usize::MAX
            } else {
                8
            };
            while self.warmup > 0.0 && budget > 0 {
                show.step_synth(STEP, energy, 128.0, &self.view);
                self.warmup -= STEP;
                budget -= 1;
            }
            self.dirty = true;
            if self.warmup > 0.0 {
                ctx.request_repaint();
                return;
            }
            if self.demo == Some(StageDemo::Guests) {
                show.titan.summon();
                show.dragon.summon();
                for _ in 0..if still { 380 } else { 1 } {
                    show.step_synth(STEP, energy, 128.0, &self.view);
                }
            }
            if self.demo == Some(StageDemo::Eruption) {
                show.director.prime_eruption();
                let mut after = 0.0;
                for _ in 0..2400 {
                    show.step_synth(STEP, energy, 128.0, &self.view);
                    after += if show.director.is_erupting() {
                        STEP
                    } else {
                        0.0
                    };
                    if after > 2.6 {
                        break;
                    }
                }
            }
        }

        if still {
            self.opacity = 1.0;
            return;
        }
        if self.opacity < 1.0 {
            // Fades in even while paused.
            self.opacity = (self.opacity + dt * 1.6).min(1.0);
            ctx.request_repaint();
        }
        if !inp.is_playing || dt <= 0.0 {
            return;
        }
        if inp.live_telemetry && inp.snap.rms > 0.0015 {
            show.step(dt, inp.snap, &self.view);
        } else {
            let energy = self.demo.map_or(0.30, StageDemo::energy);
            show.step_synth(dt, energy, 128.0, &self.view);
        }
        self.dirty = true;
    }

    /// Queues the stage behind the fullscreen artwork.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &mut self,
        painter: &Painter,
        screen: Rect,
        art_center: egui::Pos2,
        art_side: f32,
        stage_rect: Rect,
        palette: &AlbumPalette,
        progress: f32,
    ) {
        if screen.width() <= 8.0 || screen.height() <= 8.0 {
            return;
        }
        let view = View {
            aspect: screen.width() / screen.height(),
            art_uv: [
                (art_center.x - screen.min.x) / screen.width(),
                (screen.max.y - art_center.y) / screen.height(),
            ],
            art_half: art_side * 0.5 / screen.height(),
            stage_half_w: stage_rect.width() * 0.5 / screen.width(),
            accent: color(palette.primary),
            accent2: color(palette.secondary),
            progress: progress.clamp(0.0, 1.0),
        };
        self.view = view;
        let Some(show) = &self.show else {
            return;
        };
        {
            let mut drawn = self.drawn.lock().unwrap_or_else(|e| e.into_inner());
            let mut frame = self.frame.lock().unwrap_or_else(|e| e.into_inner());
            frame.quality = self.quality;
            if self.dirty || drawn.is_none_or(|d| !d.same_layout(&view)) {
                show.write(&mut frame, &view);
                *drawn = Some(view);
                self.dirty = false;
            }
            frame.globals[34][2] = self.opacity;
        }
        painter.add(
            self.bank
                .make_callback(screen.expand(1.0), Arc::clone(&self.frame)),
        );
    }
}
