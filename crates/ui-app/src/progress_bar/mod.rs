pub mod classifier;
pub mod genre_lookup;
pub mod gpu;
pub mod sim;

use std::sync::Arc;
use std::time::Instant;

use audio_engine::AudioTelemetrySnapshot;
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};
use tokio::runtime::Handle;
use ytm_api::TrackMetaHints;
use ytm_core::Track;

pub use classifier::{ProgressBarStyle, ProgressGenre};
use classifier::{EarlyAudioAccumulator, classify_track};
use genre_lookup::GenreLookupService;
use gpu::{ProgressDrawPayload, ProgressGpuBank};
use sim::{ProgressSimulation, SimFrameOutputs, SimInput};

use crate::theme::{self, AlbumPalette};

/// Smoothed audio levels dedicated to the adaptive progress bar (independent of `music_reactive_enabled`).
#[derive(Debug, Clone, Copy, Default)]
struct ProgressAudioSmoother {
    rms: f32,
    bass: f32,
    mid: f32,
    high: f32,
    heat: f32,
    drop_flash: f32,
    beat_pulse: f32,
    last_drop_seq: u32,
    last_beat_seq: u32,
}

impl ProgressAudioSmoother {
    fn step(
        &mut self,
        dt: f32,
        live: bool,
        snap: AudioTelemetrySnapshot,
        is_playing: bool,
        time: f32,
    ) -> bool {
        let chase = |cur: &mut f32, target: f32, atk: f32, rel: f32| {
            let tau = if target > *cur { atk } else { rel };
            let a = (1.0 - (-dt / tau).exp()).clamp(0.0, 1.0);
            *cur = (*cur + a * (target - *cur)).clamp(0.0, 1.0);
        };

        let (t_rms, t_bass, t_mid, t_high, t_heat) = if live && snap.rms > 0.002 {
            (snap.rms, snap.bass, snap.mid, snap.high, snap.heat)
        } else if is_playing {
            // Subtle musical motion fallback during brief buffering or silent intros / demo mode
            let b = (time * 3.8).sin().abs().powf(2.2) * 0.52 + 0.16;
            let m = (time * 2.5 + 0.9).sin() * 0.22 + 0.36;
            let h = (time * 5.2 + 1.7).cos().abs() * 0.34 + 0.14;
            (0.42 + 0.12 * (time * 1.9).sin(), b, m, h, 0.35)
        } else {
            (0.0, 0.0, 0.0, 0.0, 0.0)
        };

        chase(&mut self.rms, t_rms, 0.04, 0.18);
        chase(&mut self.bass, t_bass, 0.03, 0.16);
        chase(&mut self.mid, t_mid, 0.045, 0.18);
        chase(&mut self.high, t_high, 0.035, 0.14);
        chase(&mut self.heat, t_heat, 0.18, 0.55);

        self.drop_flash *= (-dt / 0.22).exp();
        self.beat_pulse *= (-dt / 0.14).exp();

        let mut beat_fired = false;
        if live {
            if snap.drop_seq != self.last_drop_seq {
                self.drop_flash = self.drop_flash.max(snap.drop_strength.clamp(0.35, 1.0));
                self.beat_pulse = 1.0;
                beat_fired = true;
            }
            if snap.beat_seq != self.last_beat_seq {
                self.beat_pulse = self.beat_pulse.max(0.85);
                beat_fired = true;
            }
            self.last_drop_seq = snap.drop_seq;
            self.last_beat_seq = snap.beat_seq;
        } else if is_playing {
            let prev_tick = ((time - dt) * 2.1).floor();
            let cur_tick = (time * 2.1).floor();
            if cur_tick > prev_tick {
                self.beat_pulse = 0.72;
                beat_fired = true;
            }
        }
        beat_fired
    }
}

/// Top-level controller owned by `YtMusicApp` managing song classification, physics, and GL shaders.
pub struct ProgressBarController {
    gpu: Arc<ProgressGpuBank>,
    sim: ProgressSimulation,
    audio: ProgressAudioSmoother,
    early_audio: EarlyAudioAccumulator,
    genre_lookup: Option<GenreLookupService>,

    classified_genre: ProgressGenre,
    classified_confident: bool,
    refined_from_audio: bool,
    applied_meta_hints: bool,
    needs_sim_reset: bool,
    last_sim_progress: f32,
    track_id: Option<String>,
    track_seed: f32,
    context_hint: Option<String>,

    last_tick: Instant,
    sim_time: f32,
    last_outputs: SimFrameOutputs,
    cached_data_arc: Arc<[f32]>,
    prewarmed_for_screenshot: bool,
    interactive_settle_until: Option<Instant>,

    // Latest UI hover/click telemetry fed back from player_bar / artwork_overlay
    pending_hover_t: f32,
    pending_hover_x: f32,
    pending_dragging: bool,
    pending_click_x: Option<f32>,
}

impl Default for ProgressBarController {
    fn default() -> Self {
        let sim = ProgressSimulation::new(ProgressGenre::default(), 0.37);
        let cached_data_arc: Arc<[f32]> = Arc::from(sim.data_rgba.as_slice());
        Self {
            gpu: ProgressGpuBank::new(),
            sim,
            audio: ProgressAudioSmoother::default(),
            early_audio: EarlyAudioAccumulator::default(),
            genre_lookup: None,
            classified_genre: ProgressGenre::default(),
            classified_confident: false,
            refined_from_audio: false,
            applied_meta_hints: false,
            needs_sim_reset: false,
            last_sim_progress: 0.0,
            track_id: None,
            track_seed: 0.37,
            context_hint: None,
            last_tick: Instant::now(),
            sim_time: 1.08,
            last_outputs: SimFrameOutputs::default(),
            cached_data_arc,
            prewarmed_for_screenshot: false,
            interactive_settle_until: None,
            pending_hover_t: 0.0,
            pending_hover_x: 0.5,
            pending_dragging: false,
            pending_click_x: None,
        }
    }
}

impl ProgressBarController {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::default()
    }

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

    /// Records the user's current browsing context (playlist name, Explore mood/genre, artist)
    /// so tracks launched from that screen inherit helpful genre hints at song start.
    pub fn set_context_hint(&mut self, hint: Option<String>) {
        self.context_hint = hint;
    }

    /// Genre of the current track itself, no matter which bar style the user locked in.
    pub fn track_genre(&self) -> ProgressGenre {
        self.classified_genre
    }

    /// Returns the currently active progress bar style (`Fixed(g)` override or classified track genre).
    #[inline]
    pub fn active_genre(&self, style_setting: ProgressBarStyle) -> ProgressGenre {
        match style_setting {
            ProgressBarStyle::Auto => self.classified_genre,
            ProgressBarStyle::Fixed(g) => g,
        }
    }

    /// Returns `true` if recent hover/click interaction still wants smooth repaints while paused.
    pub fn wants_interactive_repaint(&self, now: Instant) -> bool {
        self.interactive_settle_until.is_some_and(|until| now < until)
    }

    /// Reports scrub-bar pointer interaction from the view so physics (piano keys, water splash) respond!
    pub fn report_interaction(
        &mut self,
        hover_t: f32,
        hover_x: f32,
        dragging: bool,
        clicked_x: Option<f32>,
    ) {
        if hover_t > 0.05 || dragging || clicked_x.is_some() {
            self.pending_hover_t = self.pending_hover_t.max(hover_t);
            self.pending_hover_x = hover_x.clamp(0.0, 1.0);
            self.pending_dragging |= dragging;
            if let Some(cx) = clicked_x {
                self.pending_click_x = Some(cx.clamp(0.0, 1.0));
                self.interactive_settle_until =
                    Some(Instant::now() + std::time::Duration::from_millis(650));
            } else if hover_t > 0.25 || dragging {
                self.interactive_settle_until =
                    Some(Instant::now() + std::time::Duration::from_millis(320));
            }
        }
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
            self.needs_sim_reset = true;
            self.early_audio.reset(snap.beat_seq);
            self.prewarmed_for_screenshot = false;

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
                    "refined adaptive progress bar genre from early-song audio features"
                );
            }
        }

        if !enabled {
            self.pending_hover_t = 0.0;
            self.pending_dragging = false;
            self.pending_click_x = None;
            return remote_updated;
        }

        let target_genre = self.active_genre(style_setting);
        let progress_delta = (progress - self.last_sim_progress).abs();
        let big_progress_jump = progress_delta > 0.06;

        if self.sim.genre() != target_genre || self.needs_sim_reset || big_progress_jump {
            self.sim.reset(target_genre, self.track_seed);
            self.needs_sim_reset = false;
            self.prewarmed_for_screenshot = false;
            // Pre-warm live style switch / focus-restore jump / seek so visuals match `progress` immediately!
            let warm_steps = if progress > 0.01 { 85 } else { 15 };
            self.sim.prewarm(progress, self.track_seed, warm_steps);
            self.cached_data_arc = Arc::from(self.sim.data_rgba.as_slice());
            self.last_sim_progress = progress;
        }

        if screenshot_mode {
            if !self.prewarmed_for_screenshot {
                self.sim.reset(target_genre, self.track_seed);
                self.sim.prewarm(progress, self.track_seed, 120);
                self.sim_time = 3.2;
                self.audio.rms = 0.70;
                self.audio.bass = 0.78;
                self.audio.mid = 0.64;
                self.audio.high = 0.62;
                self.audio.heat = 0.74;
                self.audio.drop_flash = 0.45;
                self.audio.beat_pulse = 0.85;
                self.last_outputs = self.sim.step(SimInput {
                    dt: 1.0 / 60.0,
                    time: self.sim_time,
                    progress,
                    is_playing: true,
                    rms: self.audio.rms,
                    bass: self.audio.bass,
                    mid: self.audio.mid,
                    high: self.audio.high,
                    heat: self.audio.heat,
                    drop_flash: self.audio.drop_flash,
                    beat_pulse: self.audio.beat_pulse,
                    beat_fired: true,
                    hover_t: 0.0,
                    hover_x: progress,
                    dragging: false,
                    clicked_x: None,
                    seed: self.track_seed,
                });
                self.cached_data_arc = Arc::from(self.sim.data_rgba.as_slice());
                self.last_sim_progress = progress;
                self.prewarmed_for_screenshot = true;
            }
            return remote_updated;
        }

        // Advance simulation clock & physics smoothly when playing, during hover/click settle,
        // OR whenever playback progress moved (e.g. seek while paused or unfocused position sync).
        let progress_moved = progress_delta > 0.001;
        let interactive_active =
            self.pending_hover_t > 0.05 || self.pending_dragging || self.pending_click_x.is_some()
                || self.wants_interactive_repaint(now);
        if is_playing || interactive_active || progress_moved {
            self.sim_time += dt;
            let beat_fired =
                self.audio
                    .step(dt, live_telemetry, snap, is_playing, self.sim_time);

            let input = SimInput {
                dt,
                time: self.sim_time,
                progress,
                is_playing,
                rms: self.audio.rms,
                bass: self.audio.bass,
                mid: self.audio.mid,
                high: self.audio.high,
                heat: self.audio.heat,
                drop_flash: self.audio.drop_flash,
                beat_pulse: self.audio.beat_pulse,
                beat_fired,
                hover_t: self.pending_hover_t,
                hover_x: self.pending_hover_x,
                dragging: self.pending_dragging,
                clicked_x: self.pending_click_x.take(),
                seed: self.track_seed,
            };
            self.last_outputs = self.sim.step(input);
            self.cached_data_arc = Arc::from(self.sim.data_rgba.as_slice());
            self.last_sim_progress = progress;
        } else {
            self.pending_click_x = None;
        }

        // Clear per-frame interaction accumulators for the next render pass
        self.pending_hover_t = 0.0;
        self.pending_dragging = false;
        remote_updated
    }

    /// Paints the unclipped GPU Genre-Adaptive Progress Line + Stitch glowing playhead pill.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &self,
        painter: &Painter,
        bar_rect: Rect,
        style_setting: ProgressBarStyle,
        palette: &AlbumPalette,
        progress: f32,
        is_playing: bool,
        hover_t: f32,
        hover_x_norm: f32,
        drag_t: f32,
        has_duration: bool,
        pad_up: f32,
        pad_down: f32,
    ) {
        let genre = self.active_genre(style_setting);
        let pad_x = 18.0;
        let rail_y = bar_rect.center().y;

        let shader_rect = Rect::from_min_max(
            pos2(bar_rect.min.x - pad_x, rail_y - pad_up),
            pos2(bar_rect.max.x + pad_x, rail_y + pad_down),
        );
        if shader_rect.width() <= 4.0 || shader_rect.height() <= 4.0 {
            return;
        }

        // Compute normalized UV coordinates of `bar_rect` inside `shader_rect`
        // Remember OpenGL UV origin is bottom-left (`v = 0` at `shader_rect.max.y`, `v = 1` at `shader_rect.min.y`)!
        let bar_u0 = (bar_rect.min.x - shader_rect.min.x) / shader_rect.width();
        let bar_u1 = (bar_rect.max.x - shader_rect.min.x) / shader_rect.width();
        let rail_v = (shader_rect.max.y - rail_y) / shader_rect.height();

        let payload = ProgressDrawPayload {
            genre,
            rect_uniform: [bar_u0, bar_u1, rail_v, bar_rect.width()],
            size_pt: [shader_rect.width(), shader_rect.height()],
            progress: progress.clamp(0.0, 1.0),
            time: self.sim_time,
            audio: [
                self.audio.rms,
                self.audio.bass,
                self.audio.mid,
                self.audio.high,
            ],
            audio2: [
                self.audio.heat,
                self.audio.drop_flash,
                self.audio.beat_pulse,
                hover_t,
            ],
            interact: [
                hover_x_norm.clamp(0.0, 1.0),
                drag_t,
                if is_playing { 1.0 } else { 0.0 },
                self.last_outputs.particle_count as f32,
            ],
            accent: [
                palette.primary.r() as f32 / 255.0,
                palette.primary.g() as f32 / 255.0,
                palette.primary.b() as f32 / 255.0,
                self.last_outputs.cap_recoil_x,
            ],
            extra: [
                self.last_outputs.cap_melt_heat,
                self.last_outputs.global_warmth,
                self.track_seed,
                1.0,
            ],
            data_rgba: Arc::clone(&self.cached_data_arc),
        };

        // 1. Submit unclipped GPU shader callback
        let unclipped = painter.with_clip_rect(shader_rect.expand(4.0));
        unclipped.add(self.gpu.make_callback(shader_rect, payload));

        // 2. Crisp Stitch Scrub Playhead Pill right at the active progress point!
        if has_duration {
            let recoil = if genre == ProgressGenre::SynthwaveRetro {
                self.last_outputs.cap_recoil_x
            } else {
                0.0
            };
            let cap_x = (bar_rect.min.x + bar_rect.width() * progress.clamp(0.0, 1.0) + recoil)
                .clamp(bar_rect.min.x + 3.0, bar_rect.max.x - 3.0);
            let cap_center = pos2(cap_x, rail_y);
            let pill_h = match genre {
                ProgressGenre::ClassicalPiano | ProgressGenre::HipHopTrap => 22.0,
                _ => 19.0,
            };
            paint_stitch_playhead(
                &unclipped,
                cap_center,
                pill_h,
                genre,
                palette,
                (hover_t + drag_t * 0.45).clamp(0.0, 1.0),
                if genre == ProgressGenre::SynthwaveRetro {
                    self.last_outputs.cap_melt_heat
                } else {
                    0.0
                },
            );
        }
    }
}

/// Paints the crisp vertical Stitch scrub playhead (`w-2 h-5 rounded-pill bg-action-bright`
/// with genre-matched neon glow halo; for Laser #8, adds an incandescent molten left wall
/// showing the high-energy laser actively melting and pushing the control rectangle!).
fn paint_stitch_playhead(
    painter: &Painter,
    center: Pos2,
    height: f32,
    genre: ProgressGenre,
    palette: &AlbumPalette,
    hover_t: f32,
    melt_heat: f32,
) {
    let glow_col = genre.playhead_glow();
    let w = 7.4 + hover_t * 1.3;
    let h = height + hover_t * 2.2;
    let cap_rect = Rect::from_center_size(center, vec2(w, h));
    let cr = CornerRadius::same((w * 0.5).round().clamp(3.0, 5.0) as u8);

    // Multi-pass genre-matched Stitch ambient playhead glow (`shadow-[0_0_12px_rgba(...)]`)
    painter.circle_filled(
        center,
        h * 0.72 + hover_t * 3.0,
        theme::with_alpha(glow_col, (34.0 + hover_t * 32.0).round() as u8),
    );
    painter.circle_filled(
        center,
        h * 0.45 + hover_t * 1.5,
        theme::with_alpha(glow_col, (62.0 + hover_t * 42.0).round() as u8),
    );

    // Crisp subtle dark drop shadow behind pill
    painter.rect_filled(
        cap_rect.translate(Vec2::new(0.0, 1.0)).expand(0.6),
        cr,
        Color32::from_black_alpha(90),
    );

    // Brushed action-bright pill body (`#F4F5F7`)
    let body_col = theme::blend_rgb(
        Color32::from_rgb(0xE2, 0xE7, 0xF0),
        theme::ACTION_BRIGHT,
        0.55 + hover_t * 0.45,
    );
    painter.rect_filled(cap_rect, cr, body_col);

    // Subtle crisp Stitch border (`border-border-strong`)
    painter.rect_stroke(
        cap_rect,
        cr,
        Stroke::new(
            1.0_f32,
            theme::blend_rgb(palette.border_strong, glow_col, 0.28 + hover_t * 0.42),
        ),
        StrokeKind::Inside,
    );

    // Top specular catchlight inside playhead pill
    let hi_rect = Rect::from_min_max(
        pos2(cap_rect.min.x + 1.4, cap_rect.min.y + 1.4),
        pos2(cap_rect.max.x - 1.4, cap_rect.center().y),
    );
    painter.rect_filled(
        hi_rect,
        CornerRadius::same(2),
        Color32::from_rgba_unmultiplied(255, 255, 255, 115),
    );

    // SPECIAL LASER EFFECT (#8): Molten incandescent left wall where the laser burns & pushes!
    if melt_heat > 0.05 {
        let mh = melt_heat.clamp(0.0, 1.0);
        // Orange-amber heated metal gradient bleeding across the left half of the control rectangle
        let heat_rect = Rect::from_min_max(
            pos2(cap_rect.min.x + 0.5, cap_rect.min.y + 1.5),
            pos2(cap_rect.center().x + 1.2, cap_rect.max.y - 1.5),
        );
        painter.rect_filled(
            heat_rect,
            CornerRadius::same(2),
            Color32::from_rgba_unmultiplied(255, 128, 38, (mh * 175.0).round() as u8),
        );
        // Blinding white-cyan molten ablation spot right where the laser beam impacts the left face!
        let impact_pt = pos2(cap_rect.min.x + 1.0, cap_rect.center().y);
        painter.circle_filled(
            impact_pt,
            4.8 + mh * 2.2,
            Color32::from_rgba_unmultiplied(56, 232, 255, (mh * 155.0).round() as u8),
        );
        painter.circle_filled(
            impact_pt,
            2.6 + mh * 1.1,
            Color32::from_rgba_unmultiplied(255, 245, 215, (mh * 245.0).round() as u8),
        );
    }
}
