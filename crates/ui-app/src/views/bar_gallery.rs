//! `--demo-view bars`: every look of the custom progress bar on one page, for recordings.

use std::time::Instant;

use audio_engine::{AudioSpectrum, AudioTelemetrySnapshot};
use egui::{Align2, Color32, FontId, Rect, pos2, vec2};

use crate::progress_bar::{BAR_DOWN, BAR_UP, BarTouch, ProgressBarController, ProgressBarStyle, ProgressGenre};
use crate::theme::{self, AlbumPalette};

const ROW_H: f32 = BAR_UP + BAR_DOWN + 14.0;

struct Bar {
    genre: ProgressGenre,
    controller: ProgressBarController,
}

pub struct BarGallery {
    bars: Vec<Bar>,
    /// Plays a fixed routine of hovering, clicking, dragging and pausing instead of plain playback.
    scripted: bool,
    /// Window managers enlarge tiny windows; the page keeps the size that was asked for.
    size: Option<[f32; 2]>,
    progress: f32,
    touch: BarTouch,
}

impl BarGallery {
    pub fn new(only: Option<ProgressGenre>, scripted: bool, size: Option<[f32; 2]>, seed: Option<f32>) -> Self {
        let bars = ProgressGenre::BARS
            .into_iter()
            .filter(|g| only.is_none_or(|o| o == *g))
            .map(|genre| {
                let mut controller = ProgressBarController::default();
                if let Some(seed) = seed {
                    controller.set_seed(seed);
                }
                Bar { genre, controller }
            })
            .collect();
        Self { bars, scripted, size, progress: 0.5, touch: BarTouch::default() }
    }

    pub fn step(&mut self, secs: f32, progress: f32, snap: AudioTelemetrySnapshot, spectrum: &AudioSpectrum, now: Instant) {
        self.progress = progress;
        self.touch = BarTouch::default();
        let mut playing = true;
        if self.scripted {
            let t = secs.rem_euclid(12.0);
            let slide = |from: f32, to: f32, start: f32, end: f32| from + (to - from) * ((t - start) / (end - start)).clamp(0.0, 1.0);
            let hand = |x: f32| BarTouch { hover: 1.0, x, y: 2.0, ..Default::default() };
            match t {
                0.8..2.6 => self.touch = hand(slide(0.10, 0.45, 0.8, 2.6)),
                2.6..4.0 => {
                    self.progress = 0.75;
                    self.touch = BarTouch { clicked: (t < 2.62).then_some(0.75), ..hand(0.75) };
                }
                4.0..6.8 => {
                    self.progress = if t < 5.4 { slide(0.75, 0.32, 4.2, 5.1) } else { slide(0.32, 0.66, 5.4, 6.3) };
                    self.touch = BarTouch { dragging: true, ..hand(self.progress) };
                }
                6.8.. => self.progress = 0.66,
                _ => {}
            }
            playing = (0.5..8.6).contains(&t);
        }
        for bar in &mut self.bars {
            bar.controller.report_interaction(self.touch);
            bar.controller.update_frame(
                true,
                ProgressBarStyle::Fixed(bar.genre),
                None,
                None,
                self.progress,
                playing,
                playing,
                snap,
                spectrum,
                false,
                now,
            );
        }
    }

    pub fn paint(&self, ctx: &egui::Context, palette: &AlbumPalette) {
        let painter = ctx.layer_painter(egui::LayerId::background());
        painter.rect_filled(ctx.content_rect(), 0.0, Color32::from_rgb(0x16, 0x1A, 0x22));
        let screen = self.size.map_or(ctx.content_rect(), |s| Rect::from_min_size(ctx.content_rect().min, s.into()));
        let columns = if self.bars.len() > 1 && screen.width() > 1000.0 { 2 } else { 1 };
        let rows = self.bars.len().div_ceil(columns);
        let cell = vec2(screen.width() / columns as f32, ROW_H.max(screen.height() / rows as f32).min(ROW_H + 30.0));
        for (i, bar) in self.bars.iter().enumerate() {
            let min = screen.min + vec2((i / rows) as f32 * cell.x, (i % rows) as f32 * cell.y);
            painter.text(min + vec2(8.0, 3.0), Align2::LEFT_TOP, bar.genre.short_label(), FontId::proportional(9.0), theme::TEXT_MUTED);
            let rail = min.y + cell.y - BAR_DOWN - 2.0;
            let rect = Rect::from_min_max(pos2(min.x + 26.0, rail - 10.0), pos2(min.x + cell.x - 26.0, rail + 10.0));
            bar.controller.paint(
                &painter,
                rect,
                palette,
                self.progress,
                self.touch.hover,
                self.touch.x,
                if self.touch.dragging { 1.0 } else { 0.0 },
                true,
                BAR_UP,
                BAR_DOWN,
            );
        }
    }

    pub fn destroy_gl(&self, gl: &eframe::glow::Context) {
        for bar in &self.bars {
            bar.controller.destroy_gl(gl);
        }
    }
}
