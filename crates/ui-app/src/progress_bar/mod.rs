//! The animated progress bar: a small piece of the story that a song tells in full screen.
//!
//! [`ProgressBarController`] finds out what kind of music a song is, feeds the bar's [`scene::Scene`]
//! with audio and pointer input, and paints the result. Songs without a story have the plain slider.
//! It only does work while the bar is visible, the window has focus and something moves.

pub mod audio;
pub mod classifier;
pub mod genre_lookup;
pub mod gpu;
pub mod scene;
pub mod styles;

use std::cell::Cell;
use std::sync::Arc;
use std::time::{Duration, Instant};

use audio_engine::{AudioSpectrum, AudioTelemetrySnapshot};
use egui::{Painter, Rect, pos2};
use tokio::runtime::Handle;
use ytm_api::TrackMetaHints;
use ytm_core::Track;

pub use classifier::{CLI_NAMES, ProgressBarStyle, ProgressGenre};
pub use scene::SIDE as BAR_SIDE;
use audio::Listener;
use classifier::{EarlyAudioAccumulator, classify_track};
use genre_lookup::GenreLookupService;
use gpu::{Frame, Gpu, UNIFORMS};
use scene::rng::{ease, smoothstep};
use scene::{Moment, Picture, Pointer, SIDE, Scene, Stage};

use crate::theme::AlbumPalette;

/// Room a bar gets above and below its rail, in points.
pub const BAR_UP: f32 = 54.0;
pub const BAR_DOWN: f32 = 26.0;

/// Motion goes on this long after the music stops, so liquids and leaves come to rest.
const SETTLE: Duration = Duration::from_millis(2800);
/// In the last part of it time itself runs slower and slower, until the picture stands still.
const SLOW_DOWN: Duration = Duration::from_millis(1300);
/// Seconds; springs and waves become unstable if time jumps too far.
const LONGEST_STEP: f32 = 0.030;
/// Steps a fresh scene runs unseen, so it does not appear in its start position.
const WARM_UP_STEPS: usize = 24;

/// What the mouse did to the bar since the last frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BarTouch {
    /// 0..1, eased by the view.
    pub hover: f32,
    /// Position along the rail in `[0, 1]`.
    pub x: f32,
    /// Height above the rail in points.
    pub y: f32,
    pub dragging: bool,
    pub clicked: Option<f32>,
}

/// Scene of the song that is playing plus everything needed to redraw it.
struct Show {
    scene: Box<dyn Scene>,
    genre: ProgressGenre,
    stage: Stage,
    time: f32,
    head: f32,
    pointer: Option<Pointer>,
}

/// Owned by the app; see the module docs.
pub struct ProgressBarController {
    gpu: Arc<Gpu>,
    show: Option<Show>,
    /// Finished pictures; a small ring, because the GPU may still hold the last one.
    pictures: [Arc<Picture>; 3],
    serial: u64,
    listener: Listener,
    early_audio: EarlyAudioAccumulator,
    genre_lookup: Option<GenreLookupService>,

    classified_genre: ProgressGenre,
    classified_confident: bool,
    refined_from_audio: bool,
    applied_meta_hints: bool,
    track_id: Option<String>,
    track_seed: f32,
    context_hint: Option<String>,

    last_tick: Instant,
    settle_until: Option<Instant>,
    /// Speed of time in the scene, `[0, 1]`.
    pace: f32,
    was_playing: bool,
    touch: BarTouch,
    /// Size of the bar when it was last painted, and since when it has been that size.
    painted: Cell<Option<Stage>>,
    painted_since: Cell<Instant>,
}

impl Default for ProgressBarController {
    fn default() -> Self {
        Self {
            gpu: Gpu::new(),
            show: None,
            pictures: Default::default(),
            serial: 0,
            listener: Listener::default(),
            early_audio: EarlyAudioAccumulator::default(),
            genre_lookup: None,
            classified_genre: ProgressGenre::default(),
            classified_confident: false,
            refined_from_audio: false,
            applied_meta_hints: false,
            track_id: None,
            track_seed: 0.37,
            context_hint: None,
            last_tick: Instant::now(),
            settle_until: None,
            pace: 1.0,
            was_playing: false,
            touch: BarTouch::default(),
            painted: Cell::new(None),
            painted_since: Cell::new(Instant::now()),
        }
    }
}

impl ProgressBarController {
    /// Creates a controller with background iTunes + MusicBrainz + disk-cached genre lookup.
    pub fn with_runtime(rt_handle: Handle) -> Self {
        Self {
            genre_lookup: Some(GenreLookupService::new(rt_handle)),
            ..Self::default()
        }
    }

    /// Cleanly destroys GL programs/textures on app shutdown.
    pub fn destroy_gl(&self, gl: &eframe::glow::Context) {
        self.gpu.destroy(gl);
    }

    /// For the page that shows all bars: which of the many variants of a bar this is.
    pub fn set_seed(&mut self, seed: f32) {
        self.track_seed = seed;
    }

    /// Records the user's current browsing context (playlist name, Explore mood/genre, artist)
    /// so tracks launched from that screen inherit helpful genre hints at song start.
    pub fn set_context_hint(&mut self, hint: Option<String>) {
        self.context_hint = hint;
    }

    /// Returns the currently active progress bar style (`Fixed(g)` override or classified track genre).
    #[inline]
    pub fn active_genre(&self, style_setting: ProgressBarStyle) -> ProgressGenre {
        match style_setting {
            ProgressBarStyle::Auto => self.classified_genre,
            ProgressBarStyle::Fixed(g) => g,
        }
    }

    /// Whether this song has an animated bar. All others get the plain slider.
    pub fn is_animated(&self, style_setting: ProgressBarStyle) -> bool {
        self.active_genre(style_setting).bar().is_some()
    }

    /// Whether somebody has to listen to the song: for a bar that moves, or to find out which style fits.
    pub fn listens(&self, style_setting: ProgressBarStyle, on_bar: bool) -> bool {
        on_bar && self.is_animated(style_setting) || !self.is_sure(style_setting) && self.track_id.is_some()
    }

    /// False while the style of the song is only a first guess.
    pub fn is_sure(&self, style_setting: ProgressBarStyle) -> bool {
        matches!(style_setting, ProgressBarStyle::Fixed(_)) || self.classified_confident || self.refined_from_audio
    }

    /// Returns `true` while the bar still moves although no music plays (hover, seek, settling).
    pub fn wants_interactive_repaint(&self, now: Instant) -> bool {
        self.settle_until.is_some_and(|until| now < until)
    }

    /// Reports pointer interaction from the view, so the physics can respond to it.
    pub fn report_interaction(&mut self, touch: BarTouch) {
        if touch.hover > 0.05 || touch.dragging || touch.clicked.is_some() {
            self.touch.hover = self.touch.hover.max(touch.hover);
            self.touch.x = touch.x.clamp(0.0, 1.0);
            self.touch.y = touch.y;
            self.touch.dragging |= touch.dragging;
            self.touch.clicked = touch.clicked.or(self.touch.clicked);
            let rest = if touch.clicked.is_some() || touch.dragging { SETTLE } else { SLOW_DOWN };
            self.settle(Instant::now() + rest);
        }
    }

    fn settle(&mut self, until: Instant) {
        self.settle_until = Some(self.settle_until.map_or(until, |u| u.max(until)));
    }

    /// Classifies the track when a new song starts, applies cached/remote genre lookups and
    /// optional late `/player` metadata hints, and advances the active physics simulation for this frame.
    /// Returns `true` if an async genre lookup resolved for the current track (caller should repaint).
    #[allow(clippy::too_many_arguments)]
    pub fn update_frame(
        &mut self,
        enabled: bool,
        style_setting: ProgressBarStyle,
        track: Option<&Track>,
        meta_hints: Option<&TrackMetaHints>,
        progress: f32,
        is_playing: bool,
        live_telemetry: bool,
        snap: AudioTelemetrySnapshot,
        spectrum: &AudioSpectrum,
        screenshot_mode: bool,
        now: Instant,
    ) -> bool {
        let dt = now
            .saturating_duration_since(self.last_tick)
            .as_secs_f32()
            .clamp(0.001, 0.05);
        self.last_tick = now;

        let mut remote_updated = false;

        // 0. Poll completed async iTunes / MusicBrainz genre lookups
        if let Some(svc) = self.genre_lookup.as_mut() {
            for res in svc.poll() {
                if self.track_id.as_deref() == Some(res.video_id.as_str()) {
                    if let Some(hit) = res.resolved {
                        self.classified_genre = hit.genre;
                        self.classified_confident = true;
                        remote_updated = true;
                        tracing::info!(
                            video_id = %res.video_id,
                            genre = ?hit.genre,
                            raw = %hit.raw_label,
                            source = %hit.source,
                            "resolved track genre from remote metadata"
                        );
                    }
                }
            }
        }

        // 1. Detect song change -> classify immediately on song start!
        let new_id = track.map(|t| t.video_id.as_str());
        if new_id != self.track_id.as_deref() {
            self.track_id = new_id.map(str::to_owned);
            self.applied_meta_hints = false;
            self.refined_from_audio = false;
            self.show = None;
            self.early_audio.reset(snap.beat_seq);

            if let Some(tr) = track {
                let primary_artist = tr.artists.first().map(String::as_str);
                let local = classify_track(tr, self.context_hint.as_deref(), meta_hints);
                self.track_seed = local.seed;
                self.applied_meta_hints = meta_hints.is_some();

                // Check local disk cache (track or artist) first for instant, accurate genre
                if let Some(cached) = self
                    .genre_lookup
                    .as_ref()
                    .and_then(|svc| svc.cached_lookup(&tr.video_id, primary_artist))
                    .cloned()
                {
                    self.classified_genre = cached.genre;
                    self.classified_confident = true;
                    tracing::info!(
                        video_id = %tr.video_id,
                        title = %tr.title,
                        genre = ?cached.genre,
                        raw = %cached.raw_label,
                        source = %cached.source,
                        "classified track from local genre cache"
                    );
                } else {
                    self.classified_genre = local.genre;
                    self.classified_confident = local.confident;
                    if let Some(svc) = self.genre_lookup.as_mut() {
                        svc.request_lookup(&tr.video_id, &tr.title, primary_artist);
                    }
                    tracing::info!(
                        video_id = %tr.video_id,
                        title = %tr.title,
                        genre = ?local.genre,
                        confident = local.confident,
                        "classified track locally; queued remote genre lookup"
                    );
                }
            }
        } else if !self.applied_meta_hints {
            // If YouTube `/player` finished resolving ~100ms after track switch, upgrade classification once!
            if let (Some(tr), Some(hints)) = (track, meta_hints) {
                self.applied_meta_hints = true;
                if !self.classified_confident && !self.refined_from_audio {
                    let res = classify_track(tr, self.context_hint.as_deref(), Some(hints));
                    if res.confident {
                        self.classified_genre = res.genre;
                        self.classified_confident = true;
                    }
                }
            }
        }

        // 2. Early-song real-time audio feature refinement for tracks with ambiguous metadata
        if !self.classified_confident
            && !self.refined_from_audio
            && matches!(style_setting, ProgressBarStyle::Auto)
            && live_telemetry
            && is_playing
        {
            self.early_audio.push(
                dt,
                snap.rms,
                snap.bass,
                snap.mid,
                snap.high,
                snap.centroid,
                snap.onset,
                snap.zcr,
                snap.heat,
                snap.beat_seq,
            );
            if self.early_audio.is_ready() {
                let refined = self.early_audio.classify_audio(self.track_seed);
                self.classified_genre = refined;
                self.refined_from_audio = true;
                tracing::info!(
                    genre = ?refined,
                    "refined the kind of music from the first seconds of the song"
                );
            }
        }

        let genre = self.active_genre(style_setting);
        if !enabled || genre.bar().is_none() {
            self.show = None;
            self.touch = BarTouch::default();
            return remote_updated;
        }

        let stage = self.painted.get().unwrap_or(Stage { w: 360.0, up: BAR_UP, down: BAR_DOWN });
        let progress = progress.clamp(0.0, 1.0);
        let fresh = match &self.show {
            Some(show) => show.genre != genre || self.outgrown(show.stage, stage, now),
            None => true,
        };
        if fresh {
            self.show = Some(Show {
                scene: styles::build(genre, stage, progress * stage.w, self.track_seed),
                genre,
                stage,
                time: 0.0,
                head: progress * stage.w,
                pointer: None,
            });
        }

        if self.was_playing && !is_playing {
            self.settle(now + SETTLE);
        }
        self.was_playing = is_playing;
        let moved = self.show.as_ref().is_some_and(|s| (s.head - progress * s.stage.w).abs() > 0.02);
        if moved && !is_playing {
            self.settle(now + SETTLE);
        }

        if screenshot_mode {
            if fresh {
                for _ in 0..WARM_UP_STEPS * 6 {
                    self.advance(1.0 / 60.0, progress, true, false, &snap, spectrum);
                }
                self.publish();
            }
            return remote_updated;
        }
        if fresh {
            for _ in 0..WARM_UP_STEPS {
                self.advance(1.0 / 60.0, progress, is_playing, live_telemetry, &snap, spectrum);
            }
        }
        if fresh || is_playing || moved || self.wants_interactive_repaint(now) {
            let left = self.settle_until.map_or(0.0, |until| until.saturating_duration_since(now).as_secs_f32());
            let pace = if is_playing { 1.0 } else { smoothstep(0.0, SLOW_DOWN.as_secs_f32(), left) };
            ease(&mut self.pace, pace, 0.08, dt);
            // When frames take long, the physics still moves on in small steps.
            let parts = (dt / LONGEST_STEP).ceil().max(1.0);
            for _ in 0..parts as usize {
                self.advance(dt * self.pace.max(0.01) / parts, progress, is_playing, live_telemetry, &snap, spectrum);
            }
            self.publish();
        }
        // The views report the pointer again before the next frame.
        self.touch = BarTouch { x: self.touch.x, y: self.touch.y, ..Default::default() };
        remote_updated
    }

    /// A scene is rebuilt for a new bar size, but not on every frame while a window edge is dragged.
    fn outgrown(&self, built: Stage, painted: Stage, now: Instant) -> bool {
        let same = (built.w - painted.w).abs() < 0.6 && built.up == painted.up && built.down == painted.down;
        let far_off = !(0.8..1.25).contains(&(painted.w / built.w));
        !same && (far_off || now.saturating_duration_since(self.painted_since.get()) > Duration::from_millis(180))
    }

    fn advance(
        &mut self,
        dt: f32,
        progress: f32,
        is_playing: bool,
        live: bool,
        snap: &AudioTelemetrySnapshot,
        spectrum: &AudioSpectrum,
    ) {
        self.listener.step(dt, live, is_playing, snap, spectrum);
        let Some(show) = &mut self.show else { return };
        let w = show.stage.w;
        show.time += dt;
        show.head = progress * w;
        let touch = self.touch;
        show.pointer = (touch.hover > 0.2 || touch.dragging).then(|| {
            let (x, y) = (touch.x * w, touch.y);
            let speed = |from: f32, to: f32| ((to - from) / dt).clamp(-900.0, 900.0);
            let (vx, vy) = show.pointer.map_or((0.0, 0.0), |p| (speed(p.x, x), speed(p.y, y)));
            Pointer { x, y, vx, vy }
        });
        let click = self.touch.clicked.take().map(|c| c * w);
        let m = Moment {
            dt, time: show.time, stage: show.stage, head: show.head,
            audio: &self.listener.now, pointer: show.pointer, click,
        };
        show.scene.step(&m);
    }

    /// Lets the scene draw itself into a picture nobody is using any more.
    fn publish(&mut self) {
        let Some(show) = &mut self.show else { return };
        self.pictures.rotate_right(1);
        self.serial += 1;
        let slot = &mut self.pictures[0];
        if Arc::get_mut(slot).is_none() {
            *slot = Arc::default();
        }
        if let Some(pic) = Arc::get_mut(slot) {
            pic.clear();
            let m = Moment {
                dt: 0.0, time: show.time, stage: show.stage, head: show.head,
                audio: &self.listener.now, pointer: show.pointer, click: None,
            };
            show.scene.draw(&m, pic);
        }
    }

    /// Paints the bar around `bar_rect`, whose centre line is the rail.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &self,
        painter: &Painter,
        bar_rect: Rect,
        palette: &AlbumPalette,
        progress: f32,
        hover_t: f32,
        hover_x_norm: f32,
        drag_t: f32,
        has_duration: bool,
        up: f32,
        down: f32,
    ) {
        let stage = Stage { w: bar_rect.width(), up, down };
        if stage.w < 40.0 {
            return;
        }
        if self.painted.get() != Some(stage) {
            self.painted.set(Some(stage));
            self.painted_since.set(Instant::now());
        }
        let Some(show) = &self.show else { return };
        let rail_y = bar_rect.center().y;
        let rect = Rect::from_min_max(
            pos2(bar_rect.min.x - SIDE, rail_y - up),
            pos2(bar_rect.max.x + SIDE, rail_y + down),
        );
        // The picture may still be of another size for a moment; then it is stretched to fit.
        let w = show.stage.w;
        let head = progress.clamp(0.0, 1.0) * w;
        let pic = &self.pictures[0];
        let a = &self.listener.now;
        let accent = [palette.primary.r(), palette.primary.g(), palette.primary.b()].map(|c| f32::from(c) / 255.0);
        let pixel = 1.0 / painter.ctx().pixels_per_point();
        let mut uniforms = [[0.0; 4]; UNIFORMS];
        uniforms[0] = [w, up, down, SIDE];
        uniforms[1] = [head, show.time, self.track_seed, pixel];
        uniforms[2] = [a.rms, a.bass, a.mid, a.high];
        uniforms[3] = [a.loud, a.heat, a.flash, a.pulse];
        uniforms[4] = [hover_x_norm * w, hover_t, drag_t, painter.opacity()];
        uniforms[5] = [accent[0], accent[1], accent[2], 0.0];
        uniforms[6] = pic.knobs[0];
        uniforms[7] = pic.knobs[1];
        uniforms[8] = pic.field.rect();
        uniforms[9] = pic.pixels.rect();
        let over = if has_duration {
            styles::playhead(show.genre, head, (hover_t + drag_t * 0.45).min(1.0), a)
        } else {
            Vec::new()
        };
        let frame = Frame { genre: show.genre, pic: Arc::clone(pic), serial: self.serial, over, uniforms };
        painter.with_clip_rect(rect.expand(4.0)).add(self.gpu.callback(rect, frame));
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Plays `secs` of loud music or silence and returns how far the time in the scene got.
    fn run(bar: &mut ProgressBarController, now: &mut Instant, secs: f32, playing: bool) -> f32 {
        let from = bar.show.as_ref().map_or(0.0, |s| s.time);
        let snap = AudioTelemetrySnapshot { rms: 0.6, bass: 0.7, loudness_db: -12.0, ..Default::default() };
        for _ in 0..(secs * 60.0) as u32 {
            *now += Duration::from_secs_f32(1.0 / 60.0);
            let style = ProgressBarStyle::Fixed(ProgressGenre::ChiptunePixel);
            bar.update_frame(true, style, None, None, 0.5, playing, playing, snap, &AudioSpectrum::default(), false, *now);
        }
        bar.show.as_ref().map_or(0.0, |s| s.time) - from
    }

    #[test]
    fn a_pause_slows_time_down_to_a_standstill_and_costs_nothing_after_that() {
        let mut bar = ProgressBarController::default();
        let mut now = Instant::now();
        run(&mut bar, &mut now, 1.0, true);
        assert!(run(&mut bar, &mut now, 1.0, true) > 0.98);
        let full = run(&mut bar, &mut now, 1.5, false);
        let slow = run(&mut bar, &mut now, 1.1, false);
        let last = run(&mut bar, &mut now, 0.3, false);
        assert!(full > 1.45 && (0.4..0.9).contains(&slow) && last < 0.04, "{full} {slow} {last}");
        let drawn = bar.serial;
        assert!(!bar.wants_interactive_repaint(now));
        assert_eq!(run(&mut bar, &mut now, 1.0, false), 0.0);
        assert_eq!(bar.serial, drawn);
        assert!(run(&mut bar, &mut now, 1.0, true) > 0.85);
    }
}
