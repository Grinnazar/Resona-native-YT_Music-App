//! "Metal stage": the animated, music-driven backdrop of the full-screen artwork view for rock and
//! metal tracks.
//!
//! [`climax`] reads the loudness of the whole song and schedules the eruptions, [`director`] listens
//! to the audio and decides *what* else happens, [`actors`], [`singer`], [`drummer`] and [`pit`] decide
//! *how* it looks as poses, [`hair`] lets their hair fly, [`powers`] and [`particles`] add lightning, sound
//! waves, lava, smoke and fire, and [`gpu`] draws it all.
//! Nothing here runs, and no memory is held, unless that view is open.

mod actors;
mod assets;
pub mod climax;
mod director;
mod drummer;
mod gpu;
mod hair;
mod moves;
mod particles;
mod pit;
mod powers;
mod puppet;
mod rig;
mod singer;

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use audio_engine::{AudioTelemetrySnapshot, SongLoudnessStatus};
use eframe::{egui_glow, glow};

use actors::{Cast, StageEvent};
use assets::DecodedArt;
use director::{Cues, Director, DirectorInput, STRIKE_FALL_SECS, hash01, smoothstep};
use gpu::{GpuStage, StageFrame};
use particles::Particles;
use rig::{V2, v2};

const CANVAS: V2 = v2(2560.0, 1600.0);
/// Longest simulated step; slower frames play in slow motion instead of exploding.
const MAX_DT: f32 = 0.05;
/// Canvas pixels the lava front travels at full volume; the longest vein is ~770 long.
const LAVA_REACH: f32 = 920.0;

enum Art {
    Idle,
    Loading(std::thread::JoinHandle<Result<Box<DecodedArt>, String>>),
    Ready(Box<GpuStage>),
    Failed,
}

struct Shared {
    art: Art,
    frame: StageFrame,
    lava_spots: Option<Vec<V2>>,
}

fn lock(m: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The running show for one track.
struct Show {
    track: String,
    director: Director,
    cast: Cast,
    fx: Option<Particles>,
    cues: Cues,
    time: f32,
    main_flow: f32,
    small_flow: f32,
    shake: f32,
    push_in: f32,
    flash: f32,
    lightning: f32,
    /// How far lava has run down the small volcano (px).
    far_flow: f32,
    moon_red: f32,
    last_position: f32,
    /// Song position when the curtain went up.
    joined_at: Option<f32>,
}

pub struct StageInput<'a> {
    pub now: Instant,
    pub snap: AudioTelemetrySnapshot,
    pub track: &'a str,
    pub position_secs: f32,
    pub duration_secs: f32,
    pub playing: bool,
    /// Loudness of the whole song, which decides when the volcano erupts.
    pub loudness: SongLoudnessStatus,
}

pub struct MetalStage {
    shared: Arc<Mutex<Shared>>,
    show: Option<Show>,
    last: Option<Instant>,
    /// Eases to a freeze-frame when paused and back to full speed on play.
    speed: f32,
    appear: f32,
}

impl Default for MetalStage {
    fn default() -> Self {
        Self {
            shared: Arc::new(Mutex::new(Shared {
                art: Art::Idle,
                frame: StageFrame::default(),
                lava_spots: None,
            })),
            show: None,
            last: None,
            speed: 1.0,
            appear: 0.0,
        }
    }
}

fn track_seed(track: &str) -> u32 {
    track.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)) | 1
}

impl Show {
    fn new(track: &str) -> Result<Show, String> {
        let seed = track_seed(track);
        Ok(Show {
            track: track.to_owned(),
            director: Director::new(seed),
            cast: Cast::new(&assets::skeletons()?, seed)?,
            fx: None,
            cues: Cues::default(),
            time: 40.0 + 60.0 * hash01(seed),
            main_flow: 0.0,
            small_flow: 0.0,
            shake: 0.0,
            push_in: 0.0,
            flash: 0.0,
            lightning: 0.0,
            far_flow: 0.0,
            moon_red: 0.0,
            last_position: 0.0,
            joined_at: None,
        })
    }

    /// Schedules the eruptions as soon as the loudness of the song is known.
    fn script(&mut self, input: &StageInput<'_>) {
        let joined_at = *self.joined_at.get_or_insert(input.position_secs);
        if !self.director.needs_script() {
            return;
        }
        match &input.loudness {
            SongLoudnessStatus::Measuring => {}
            SongLoudnessStatus::Ready(song) => {
                let mut plan = climax::plan(song, 0.0);
                let missed = |t: &f32| (joined_at..=input.position_secs).contains(t);
                if plan.times.iter().any(missed) && plan.times.iter().all(|t| *t <= input.position_secs) {
                    // Measuring took longer than the song needed to get there; take the next best.
                    plan = climax::plan(song, input.position_secs + 1.0);
                }
                tracing::info!(track = %self.track, eruptions = ?plan.times, "stage scripted from the song's loudness");
                self.director.follow(plan);
            }
            SongLoudnessStatus::Unavailable => self.director.improvise(input.duration_secs),
        }
    }

    fn step(&mut self, dt: f32, input: &StageInput<'_>, frame: &mut StageFrame, spots: Option<&Vec<V2>>) {
        self.time += dt;
        self.script(input);
        self.cues = self.director.step(DirectorInput {
            dt,
            snap: input.snap,
            position_secs: input.position_secs,
            duration_secs: input.duration_secs,
        });
        let c = &self.cues;
        self.main_flow += dt * (0.55 + 0.85 * c.energy + 1.3 * c.eruption_env);
        self.small_flow += dt * (0.12 + 1.10 * c.volume + 0.9 * c.eruption_env);
        self.cast.step(c, dt, &mut frame.cast);

        let decay = |v: &mut f32, tau: f32| *v *= (-dt / tau).exp();
        decay(&mut self.shake, 0.28);
        decay(&mut self.push_in, 0.55);
        decay(&mut self.flash, 0.22);
        decay(&mut self.lightning, 0.16);
        for ev in &frame.cast.events {
            if let StageEvent::Shake(p) = ev {
                self.shake = self.shake.max(*p);
            }
        }
        if c.eruption_now {
            self.shake = 1.5;
            self.push_in = 1.0;
            self.flash = 1.0;
        }
        self.shake = self.shake.max(0.55 * c.eruption_env * (1.0 - smoothstep(2.0, 6.0, c.eruption.unwrap_or(9.0))));
        self.shake = self.shake.max(0.16 * c.omen);
        self.push_in = self.push_in.max(0.35 * c.hit * c.loud);
        let strike = c.snare_now && c.loud > 0.6 && hash01((c.beat * 8.0) as u32 ^ self.director.seed()) < 0.10 + 0.22 * c.eruption_env;
        if strike || c.eruption_now {
            self.lightning = 1.0;
        }
        self.moon_red += (1.0 - (-dt / 2.0f32).exp()) * (0.25 * c.loud + 0.75 * c.eruption_env - self.moon_red);

        // Lava runs down the small volcano while it erupts; afterwards the streams dry out from below.
        self.far_flow = match c.far_eruption {
            Some(t) if t < 6.5 => (self.far_flow + 62.0 * dt * c.far_burst).min(190.0),
            _ => (self.far_flow - 45.0 * dt).max(0.0),
        };
        if c.strike.is_some_and(|(t, power)| power >= 1.0 && t >= STRIKE_FALL_SECS && t - dt < STRIKE_FALL_SECS) {
            self.shake = self.shake.max(0.8);
        }

        if self.fx.is_none() {
            self.fx = spots.map(|s| Particles::new(self.director.seed(), s.clone()));
        }
        if let Some(fx) = &mut self.fx {
            fx.step(dt, c, &frame.cast);
            frame.slots = fx.build(&frame.cast, &mut frame.quads);
        }
    }
}

impl MetalStage {
    /// Advances the show. Call once per frame while the view is visible.
    pub fn update(&mut self, input: &StageInput<'_>) {
        let raw_dt = self.last.map_or(1.0 / 60.0, |l| input.now.saturating_duration_since(l).as_secs_f32());
        self.last = Some(input.now);
        let dt = raw_dt.min(MAX_DT);

        // A new track, or the same one from the top, is a new show with a fresh eruption budget.
        let restart = match &self.show {
            Some(s) => s.track != input.track || (s.last_position > 20.0 && input.position_secs < 3.0),
            None => true,
        };
        if restart {
            match Show::new(input.track) {
                Ok(show) => self.show = Some(show),
                Err(err) => {
                    tracing::error!(error = %err, "metal stage is unavailable");
                    lock(&self.shared).art = Art::Failed;
                    return;
                }
            }
        }
        let mut shared = lock(&self.shared);
        let shared = &mut *shared;
        if matches!(shared.art, Art::Idle) {
            shared.art = match std::thread::Builder::new()
                .name("stage-art".into())
                .spawn(|| assets::decode_art().map(Box::new))
            {
                Ok(job) => Art::Loading(job),
                Err(_) => Art::Failed,
            };
        }
        if matches!(shared.art, Art::Ready(_)) {
            self.appear = (self.appear + dt / 0.7).min(1.0);
        }
        let goal = if input.playing { 1.0 } else { 0.0 };
        self.speed += (1.0 - (-dt / 0.35).exp()) * (goal - self.speed);
        if self.speed < 0.01 {
            self.speed = 0.0;
        }
        if let Some(show) = &mut self.show {
            show.last_position = input.position_secs;
            if self.speed > 0.0 || shared.frame.cast.sprites.is_empty() {
                show.step((dt * self.speed).max(1e-4), input, &mut shared.frame, shared.lava_spots.as_ref());
            }
        }
    }

    /// Adds the scene to `painter`. `shade` is the title area that needs a calm background.
    pub fn paint(&self, painter: &egui::Painter, rect: egui::Rect, shade: Option<egui::Rect>) {
        let Some(show) = &self.show else { return };
        {
            let mut shared = lock(&self.shared);
            if matches!(shared.art, Art::Failed) {
                return;
            }
            let c = &show.cues;
            let (origin, scale) = fit(rect.width(), rect.height());
            let t = show.time;
            let wobble = v2((t * 47.0).sin() + 0.6 * (t * 71.0).sin(), (t * 53.0).cos() + 0.6 * (t * 83.0).sin()) * (7.0 * show.shake);
            // Slow breathing camera plus a push-in on the big hits. Always >= 1 so edges never show.
            let zoom = 1.012 + 0.006 * (t * 0.13).sin() + 0.030 * show.push_in + 0.012 * show.shake.min(1.0);
            let center = v2(1280.0, 860.0);
            let to_ndc = |p: V2| {
                let q = center + (p - center) * zoom + wobble;
                let s = v2((q.x - origin.x) * scale.x, (q.y - origin.y) * scale.y);
                v2(s.x / rect.width() * 2.0 - 1.0, 1.0 - s.y / rect.height() * 2.0)
            };
            let (a, b) = (to_ndc(v2(0.0, 0.0)), to_ndc(CANVAS));
            let view = [(b.x - a.x) / CANVAS.x, (b.y - a.y) / CANVAS.y, a.x, a.y];
            let to_canvas = |p: egui::Pos2| v2((p.x - rect.min.x) / scale.x + origin.x, (p.y - rect.min.y) / scale.y + origin.y);
            let u = &mut shared.frame.uniforms;
            u.view = view;
            // Wrapped so mediump-ish drivers keep their precision on long sessions.
            u.time = [t % 3_600.0, show.main_flow, show.small_flow, c.beat];
            u.music = [c.energy, c.loud, c.kick, c.snare];
            u.erupt = [c.eruption_env, c.eruption.unwrap_or(0.0), show.flash, show.lightning];
            u.light = [c.bass, c.hit, show.moon_red, smoothstep(0.0, 1.0, self.appear)];
            u.shade = shade.map_or([-1.0e5, -1.0e5, 1.0, 1.0], |r| {
                let (s0, s1) = (to_canvas(r.min), to_canvas(r.max));
                [(s0.x + s1.x) * 0.5, (s0.y + s1.y) * 0.5, (s1.x - s0.x) * 0.5, (s1.y - s0.y) * 0.5]
            });
            u.veins = [c.lava * LAVA_REACH, (0.22 * c.energy + 0.25 * c.loud * c.kick + c.far_burst).min(1.2), c.volume, c.omen];
            u.far = [show.far_flow, c.far_eruption.map_or(0.0, |_| c.far_burst), 0.0, 0.0];
            u.fog_density = 1.0;
        }
        let shared = Arc::clone(&self.shared);
        painter.add(egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |_info, painter| {
                draw(&mut lock(&shared), painter.gl());
            })),
        });
    }

    /// True while frames have to keep coming even though the music is paused.
    pub fn is_settling(&self) -> bool {
        self.show.is_some() && (self.speed > 0.0 || self.appear < 1.0) && !self.failed()
    }

    pub fn has_art(&self) -> bool {
        matches!(lock(&self.shared).art, Art::Ready(_))
    }

    pub fn failed(&self) -> bool {
        matches!(lock(&self.shared).art, Art::Failed)
    }

    /// Ends the show and frees all GPU memory (~60 MB) through a last, invisible paint callback.
    pub fn retire(&mut self, ctx: &egui::Context) {
        if self.show.take().is_none() {
            return;
        }
        self.last = None;
        self.appear = 0.0;
        self.speed = 1.0;
        let shared = Arc::clone(&self.shared);
        let rect = egui::Rect::from_min_size(ctx.content_rect().min, egui::vec2(1.0, 1.0));
        ctx.layer_painter(egui::LayerId::background()).add(egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |_info, painter| {
                destroy(&mut lock(&shared), painter.gl());
            })),
        });
    }

    pub fn destroy_gl(&self, gl: &glow::Context) {
        destroy(&mut lock(&self.shared), gl);
    }
}

fn destroy(shared: &mut Shared, gl: &glow::Context) {
    // A failed stage stays failed; a decoder still running is simply detached.
    if !matches!(shared.art, Art::Failed) {
        if let Art::Ready(gpu) = std::mem::replace(&mut shared.art, Art::Idle) {
            gpu.destroy(gl);
        }
    }
    shared.frame = StageFrame::default();
    shared.lava_spots = None;
}

fn draw(shared: &mut Shared, gl: &glow::Context) {
    if matches!(&shared.art, Art::Loading(job) if job.is_finished()) {
        // Counts as failed until everything below worked out.
        if let Art::Loading(job) = std::mem::replace(&mut shared.art, Art::Failed) {
            let built = job
                .join()
                .map_err(|_| "decoder thread panicked".to_owned())
                .and_then(|r| r)
                .and_then(|art| Ok((GpuStage::new(gl, &art)?, art.lava_spots)));
            match built {
                Ok((gpu, spots)) => {
                    shared.art = Art::Ready(Box::new(gpu));
                    shared.lava_spots = Some(spots);
                }
                Err(err) => tracing::error!(error = %err, "metal stage failed to start, using the plain backdrop"),
            }
        }
    }
    if let Art::Ready(gpu) = &mut shared.art {
        gpu.draw(gl, &shared.frame);
    }
}

/// "Cover" fit of the canvas into a view: returns the canvas point at the view's top-left corner and
/// the canvas → view scale per axis. Slightly odd aspect ratios are absorbed by a small stretch.
fn fit(w: f32, h: f32) -> (V2, V2) {
    let (sx, sy) = (w / CANVAS.x, h / CANVAS.y);
    let s = sx.max(sy);
    let scale = v2(sx.max(s / 1.07), sy.max(s / 1.07));
    let spare = v2(CANVAS.x - w / scale.x, CANVAS.y - h / scale.y);
    // Too wide: keep both the band's feet and some sky above the crater. Too narrow: crop both
    // sides evenly.
    (v2(spare.x * 0.5, spare.y * 0.52), scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_always_covers_the_window() {
        for (w, h) in [(1280.0, 760.0), (1920.0, 1080.0), (3440.0, 1440.0), (960.0, 620.0), (900.0, 1200.0)] {
            let (o, s) = fit(w, h);
            assert!(o.x >= -0.01 && o.y >= -0.01, "{w}x{h}: {o:?}");
            assert!(o.x + w / s.x <= CANVAS.x + 0.5 && o.y + h / s.y <= CANVAS.y + 0.5, "{w}x{h}");
            assert!((s.x / s.y - 1.0).abs() < 0.08, "{w}x{h} stretched {}", s.x / s.y);
            // The eruption needs air above the crater and the band needs a floor.
            assert!(o.y < particles::CRATER.y - 100.0 && o.y + h / s.y > 1_330.0, "{w}x{h}: {o:?}");
        }
    }

    #[test]
    fn pausing_freezes_and_a_new_track_restarts() {
        let mut stage = MetalStage::default();
        let t0 = Instant::now();
        let mut at = |ms: u64, track: &str, playing: bool| {
            stage.update(&StageInput {
                now: t0 + std::time::Duration::from_millis(ms),
                snap: AudioTelemetrySnapshot { loudness_db: -8.0, ..Default::default() },
                track, position_secs: ms as f32 / 1000.0, duration_secs: 200.0, playing,
                loudness: SongLoudnessStatus::Unavailable,
            });
            (stage.show.as_ref().unwrap().time, stage.speed)
        };
        for i in 0..60 {
            at(i * 16, "a", true);
        }
        for i in 60..400 {
            at(i * 16, "a", false);
        }
        let (t1, speed) = at(6_500, "a", false);
        assert_eq!(speed, 0.0);
        assert_eq!(at(7_000, "a", false).0, t1, "time keeps running while paused");
        at(7_016, "b", true);
        assert_eq!(stage.show.as_ref().unwrap().track, "b");
    }
}
