//! Stories for the full-screen artwork view: a voyage for chiptunes and a night in the graveyard for
//! goth, both in pixels, a journey with a fallen star for cinematic music, in ink, and a night in a
//! neon quarter for synthwave, in 3D, and a warrior on his way up a mountain for rock and metal, cut
//! from paper. Every play of a song gives another story: [`script`] cuts the song into chapters by its
//! loudness, [`voyage`], [`night`], [`heavens`], [`neon`] and [`saga`] choose a scene for each of them
//! and act it out, and [`teller`] does the work on its own thread.
//!
//! Nothing here runs, and no memory is held, unless that view is open.

pub mod canvas;
pub mod climax;
pub mod cloth;
pub mod heavens;
pub mod neon;
pub mod night;
pub mod pace;
pub mod saga;
pub mod script;
pub mod teller;
pub mod voyage;

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use audio_engine::{AudioSpectrum, AudioTelemetrySnapshot, SongLoudnessStatus};
use egui::{Color32, Rect, TextureHandle, TextureOptions, Vec2, pos2, vec2};

use crate::progress_bar::ProgressGenre;
use crate::progress_bar::audio::{BarAudio, Listener};
use crate::theme::SceneResolution;
use heavens::{gpu::Gpu, pen::Sheet};
use neon::{film::Film, model::Library};
use pace::Pace;
use script::Chapter;
use teller::{Beat, Order, Page, Start, Teller};

/// Length of one step of the story in seconds.
pub const DT: f32 = 1.0 / 60.0;
/// The same for a machine that cannot draw 60 pictures per second.
const LONG_DT: f32 = 1.0 / pace::SLOW;
/// Frames that come this fast show most steps of a story more than once.
const QUICK: f32 = 0.0105;
/// Longest time one frame may stand for; slower machines get slow motion.
const MAX_DT: f32 = 0.1;
/// Steps that may wait for the thread before the oldest ones are left out.
const MAX_QUEUE: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Voyage,
    Night,
    Stars,
    Neon,
    Saga,
}

impl Theme {
    pub fn of(genre: ProgressGenre) -> Option<Self> {
        match genre {
            ProgressGenre::ChiptunePixel => Some(Theme::Voyage),
            ProgressGenre::GothDarkwave => Some(Theme::Night),
            ProgressGenre::CinematicScore => Some(Theme::Stars),
            ProgressGenre::SynthwaveRetro => Some(Theme::Neon),
            ProgressGenre::MetalHardRock => Some(Theme::Saga),
            _ => None,
        }
    }

    /// The 3D stories are a lot of work for the graphics card, and may move in longer steps.
    pub fn can_slow_down(self) -> bool {
        matches!(self, Theme::Neon | Theme::Saga)
    }
}

/// Size of the picture in its own big pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub w: i32,
    pub h: i32,
    /// Width of the column in the middle that cover and controls take up.
    pub gap: f32,
}

/// Width of the control deck in points.
const DECK: f32 = 516.0;
/// The picture is about this high; more pixels would not look like the old days.
const TALL: f32 = 270.0;
const NARROWEST: f32 = 400.0;
const MOST_PIXELS: f32 = 200_000.0;

impl Frame {
    /// Screen pixels per picture pixel and the frame that fills a view of this size.
    pub fn fit(view: Vec2, pixels_per_point: f32) -> (i32, Self) {
        let size = (view * pixels_per_point).max(Vec2::splat(1.0));
        let cell = (size.y / TALL).min(size.x / NARROWEST).round().max((size.x * size.y / MOST_PIXELS).sqrt().ceil()).max(1.0);
        let gap = DECK.min(view.x - 64.0).max(0.0) * pixels_per_point / cell;
        (cell as i32, Self { w: (size.x / cell).ceil() as i32, h: (size.y / cell).ceil() as i32, gap })
    }

    /// The same for a story that is printed: always equally high, the graphics card does the rest.
    pub fn print(view: Vec2) -> Self {
        let high = heavens::pen::TALL;
        let k = high / view.y.max(1.0);
        Self { w: (view.x * k).round().clamp(200.0, 8000.0) as i32, h: high as i32, gap: DECK.min(view.x - 64.0).max(0.0) * k }
    }
}

/// One step of the story.
#[derive(Clone, Copy)]
pub struct Tick<'a> {
    pub dt: f32,
    pub audio: &'a BarAudio,
    pub chapters: &'a [Chapter],
    pub index: usize,
    /// Second of the song.
    pub pos: f32,
}

impl Tick<'_> {
    pub fn chapter(&self) -> Chapter {
        self.chapters[self.index.min(self.chapters.len() - 1)]
    }

    /// Seconds since this chapter began and until it ends.
    pub fn since(&self) -> f32 {
        self.pos - self.chapter().from
    }

    pub fn left(&self) -> f32 {
        self.chapter().to - self.pos
    }

    /// Seconds until the big moment of this chapter; negative afterwards.
    pub fn to_peak(self) -> f32 {
        self.chapter().peak - self.pos
    }
}

pub struct TaleInput<'a> {
    pub now: Instant,
    pub snap: AudioTelemetrySnapshot,
    pub spectrum: &'a AudioSpectrum,
    /// False while there is no analysis, for example when muted.
    pub live: bool,
    pub track: &'a str,
    pub position_secs: f32,
    pub duration_secs: f32,
    pub playing: bool,
    pub loudness: SongLoudnessStatus,
    /// Size of the view in points.
    pub view: Vec2,
    pub pixels_per_point: f32,
    pub resolution: SceneResolution,
    /// Pictures per second; without a rate there is only one when [`Tale::finish`] asks for it.
    pub rate: Option<f32>,
}

/// Where the chapters come from.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Source {
    Guess(f32),
    Song,
}

/// One play of a song. It outlives the view, so the same story goes on when it is opened again.
struct Play {
    track: String,
    seed: f32,
    chapters: Arc<[Chapter]>,
    source: Source,
    last: f32,
}

#[derive(Default)]
pub struct Tale {
    /// Always tells the same stories, for recordings.
    pub fixed_seed: Option<f32>,
    play: Option<Play>,
    teller: Option<Teller>,
    /// What the teller tells right now.
    now: Option<(Theme, Frame)>,
    cell: i32,
    /// Seconds for which the window has had another size.
    resized: f32,
    ear: Listener,
    queue: Vec<Beat>,
    order: Order,
    owed: f32,
    /// Eases to a freeze-frame when paused and back to full speed on play.
    speed: f32,
    /// How fast and how sharp this machine can show a 3D story.
    pace: Pace,
    /// Length of the steps right now.
    step: f32,
    /// Share of the frames that come faster than a story needs them, from 0 to 1.
    quick: f32,
    resolution: SceneResolution,
    last: Option<Instant>,
    fresh: Option<Page>,
    /// The page the graphics card prints, for stories in ink.
    sheet: Option<Arc<Sheet>>,
    press: Arc<Gpu>,
    /// The film the graphics card shows, for the story in the neon quarter.
    film: Option<(Arc<Film>, Arc<Library>)>,
    projector: Arc<neon::gpu::Gpu>,
    /// The stage of the paper theatre, for the story of the warrior.
    stage: Option<Arc<saga::film::Film>>,
    lantern: Arc<saga::gpu::Gpu>,
    /// Cover of the song, for scenes in which it hangs on a wall.
    pub cover: Option<egui::TextureId>,
    texture: Option<TextureHandle>,
    title: Option<Rect>,
    failed: bool,
}

/// As wide as the view, or cut off at the sides until the next picture fits.
fn cover(rect: Rect, aspect: f32) -> Rect {
    let wide = rect.width().max(rect.height() * aspect);
    Rect::from_center_size(rect.center(), vec2(wide, wide / aspect.max(0.01)))
}

/// Where a place lies in the page, from 0 to 1.
fn part(r: Rect, page: Rect) -> Rect {
    Rect::from_min_max(((r.min - page.min) / page.size()).to_pos2(), ((r.max - page.min) / page.size()).to_pos2())
}

/// Another number for every play.
fn fresh_seed(track: &str) -> f32 {
    let clock = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() ^ d.as_secs() as u32);
    let mixed = track.bytes().fold(clock ^ 0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    (mixed >> 8) as f32 / (1u32 << 24) as f32
}

impl Tale {
    /// Goes on with the story. Call once per frame while the view is visible.
    pub fn update(&mut self, theme: Theme, input: &TaleInput<'_>) {
        if self.failed {
            return;
        }
        let real = self.last.map_or(DT, |l| input.now.saturating_duration_since(l).as_secs_f32());
        let dt = real.min(MAX_DT);
        self.resolution = input.resolution;
        if self.last.replace(input.now).is_none() {
            self.speed = f32::from(u8::from(input.playing));
        }
        let (cell, frame) = match theme {
            Theme::Stars | Theme::Neon | Theme::Saga => (1, Frame::print(input.view)),
            _ => Frame::fit(input.view, input.pixels_per_point),
        };
        let mut start = self.keep_time(input);
        match self.now {
            Some((t, f)) if t == theme => {
                // Somebody drags the edge of the window: wait until it has found its size. A jump,
                // for example to the whole screen, needs a new picture at once.
                let ratio = |old: i32, new: i32| (old * self.cell) as f32 / (new * cell).max(1) as f32;
                let jump = [ratio(f.w, frame.w), ratio(f.h, frame.h)].iter().any(|k| !(0.8..1.25).contains(k));
                self.resized = if f == frame { 0.0 } else { self.resized + dt };
                start |= self.resized > 0.3 || jump;
            }
            _ => start = true,
        }
        let Some(play) = &self.play else { return };
        if start {
            self.now = Some((theme, frame));
            self.cell = cell;
            self.resized = 0.0;
            // The window may be on another screen now.
            self.quick = 0.0;
            self.queue.clear();
            self.order = Order { start: Some(Start { theme, seed: play.seed, frame, chapters: Arc::clone(&play.chapters), pos: input.position_secs }), ..Order::default() };
        }

        let goal = f32::from(u8::from(input.playing));
        self.speed += (1.0 - (-dt / 0.35).exp()) * (goal - self.speed);
        if self.speed < 0.01 {
            self.speed = 0.0;
        }
        let paced = input.rate.filter(|_| theme.can_slow_down());
        if let Some(rate) = paced {
            // The neon story chooses the size of its pictures itself.
            self.pace.ask(rate, theme == Theme::Saga && input.resolution == SceneResolution::Auto);
        }
        let step = if paced.is_some() && self.pace.slow() { LONG_DT } else { DT };
        self.step = step;
        let waits = self.due().is_some();
        if !waits {
            self.quick += (f32::from(u8::from(real < QUICK)) - self.quick) * 0.05;
        }
        // A screen is never quite on time. If it shows about one picture per step, each of them gets one.
        let even = !waits && (dt / step - 1.0).abs() < 0.12;
        self.owed += self.speed * if even { step } else { dt };
        let steps = ((self.owed + 1e-4) / step) as usize;
        self.owed = (self.owed - steps as f32 * step).max(0.0);
        for i in (0..steps).rev() {
            self.ear.step(step, input.live, input.playing, &input.snap, input.spectrum);
            self.queue.push(Beat { audio: self.ear.now, pos: (input.position_secs - i as f32 * step).max(0.0), dt: step });
        }
        let Some(mut rate) = input.rate else { return };
        while self.queue.len() > MAX_QUEUE {
            // Too slow: leave out a step, but never a beat.
            let lost = self.queue.remove(0).audio;
            let next = &mut self.queue[0].audio;
            next.beat |= lost.beat;
            next.kick |= lost.kick;
            next.snare |= lost.snare;
            next.drop = next.drop.max(lost.drop);
        }
        let fresh = self.collect(false);
        if paced.is_some() {
            if start || self.speed < 0.99 {
                self.pace.settle();
            } else {
                self.pace.step(real, fresh);
            }
            rate = self.pace.rate();
        }
        let every = (1.0 / (rate.max(1.0) * step)).round().max(1.0) as usize;
        if self.order.start.is_some() || self.queue.len() >= every {
            self.send();
        }
    }

    /// Notices new songs and jumps, and plans the chapters. True when the story has to begin anew.
    fn keep_time(&mut self, input: &TaleInput<'_>) -> bool {
        let pos = input.position_secs;
        let again = self.play.as_ref().is_none_or(|p| p.track != input.track || p.last > 20.0 && pos < 3.0);
        if again {
            let seed = self.fixed_seed.unwrap_or_else(|| fresh_seed(input.track));
            let chapters = script::guess(input.duration_secs, seed).into();
            self.play = Some(Play { track: input.track.to_owned(), seed, chapters, source: Source::Guess(input.duration_secs), last: pos });
        }
        let Some(play) = &mut self.play else { return true };
        let known = match (&input.loudness, play.source) {
            (SongLoudnessStatus::Ready(song), Source::Guess(_)) => Some((script::plan(song), Source::Song)),
            (_, Source::Guess(secs)) if (secs - input.duration_secs).abs() > 2.0 => Some((script::guess(input.duration_secs, play.seed), Source::Guess(input.duration_secs))),
            _ => None,
        };
        if let Some((chapters, source)) = known {
            tracing::debug!(?chapters, "story planned");
            play.chapters = chapters.into();
            play.source = source;
            self.order.chapters = Some(Arc::clone(&play.chapters));
        }
        // Skipping a chapter would leave out what happens in it.
        let (old, new) = (script::at(&play.chapters, play.last), script::at(&play.chapters, pos));
        play.last = pos;
        again || new < old || new > old + 1
    }

    fn send(&mut self) {
        if self.teller.is_none() {
            match Teller::new() {
                Ok(t) => self.teller = Some(t),
                Err(err) => {
                    tracing::error!(error = %err, "no thread for the story, using the plain backdrop");
                    self.failed = true;
                    return;
                }
            }
        }
        let title = self.title.map(|r| [r.center().to_vec2(), r.size() * 0.5]);
        let Some(teller) = self.teller.as_mut().filter(|t| !t.busy()) else { return };
        let mut order = std::mem::take(&mut self.order);
        order.beats = std::mem::take(&mut self.queue);
        order.title = title;
        teller.order(order);
    }

    /// Takes the finished picture, if there is a new one.
    fn collect(&mut self, wait: bool) -> bool {
        let Some(page) = self.teller.as_mut().and_then(|t| t.collect(wait)) else { return false };
        self.fresh = Some(page);
        true
    }

    /// When the next step is due, on a fast screen or a slow machine. The same picture once more would
    /// only delay the next one. Other screens show every step at once and set the rhythm themselves.
    pub fn due(&self) -> Option<Instant> {
        let waits = self.speed > 0.99 && (self.quick > 0.3 || self.step > DT);
        self.last.filter(|_| waits).map(|l| l + Duration::from_secs_f32((self.step - self.owed).max(0.0)))
    }

    /// Waits until everything that was heard so far is in the picture.
    pub fn finish(&mut self) {
        self.collect(true);
        if self.order.start.is_some() || !self.queue.is_empty() {
            self.send();
            self.collect(true);
        }
    }

    /// Shows the newest picture. `title` is the area that needs a calm background, if there is one.
    pub fn paint(&mut self, painter: &egui::Painter, rect: Rect, title: Option<Rect>) {
        let resolution = self.resolution;
        if let Some(page) = &self.fresh {
            // Another kind of story: the graphics card can forget the one before.
            if !matches!(page, Page::Print(_)) && self.sheet.take().is_some() {
                painter.add(self.press.retire(rect));
            }
            if !matches!(page, Page::Film(..)) && self.film.take().is_some() {
                painter.add(self.projector.retire(rect));
            }
            if !matches!(page, Page::Stage(_)) && self.stage.take().is_some() {
                painter.add(self.lantern.retire(rect));
            }
        }
        match self.fresh.take() {
            Some(Page::Pixels(image)) => {
                match &mut self.texture {
                    Some(t) => t.set(image, TextureOptions::NEAREST),
                    None => self.texture = Some(painter.ctx().load_texture("tale", image, TextureOptions::NEAREST)),
                }
            }
            Some(Page::Print(sheet)) => {
                self.sheet = Some(sheet);
                self.texture = None;
            }
            Some(Page::Film(film, library)) => {
                self.film = Some((film, library));
                self.texture = None;
            }
            Some(Page::Stage(stage)) => {
                self.stage = Some(stage);
                self.texture = None;
            }
            None => {}
        }
        if let Some(stage) = &self.stage {
            let page = cover(rect, stage.aspect);
            self.title = title.map(|r| part(r, page));
            painter.with_clip_rect(rect).add(self.lantern.callback(page, Arc::clone(stage), resolution, self.pace.size()));
            return;
        }
        if let Some((film, library)) = &self.film {
            let page = cover(rect, film.aspect);
            self.title = title.map(|r| part(r, page));
            painter.with_clip_rect(rect).add(self.projector.callback(page, Arc::clone(film), Arc::clone(library), self.cover, resolution));
            return;
        }
        if let Some(sheet) = &self.sheet {
            // The picture covers the view, whatever shape that has in the meantime.
            let k = (rect.width() / sheet.w).max(rect.height() / heavens::pen::TALL);
            let page = Rect::from_center_size(rect.center(), vec2(sheet.w, heavens::pen::TALL) * k);
            self.title = title.map(|r| Rect::from_min_max(((r.min - page.min) / k).to_pos2(), ((r.max - page.min) / k).to_pos2()));
            painter.with_clip_rect(rect).add(self.press.callback(page, Arc::clone(sheet), resolution));
            return;
        }
        let ppp = painter.ctx().pixels_per_point();
        let cell = self.cell.max(1) as f32 / ppp;
        let Some(texture) = &self.texture else { return };
        let size = texture.size_vec2() * cell;
        // Until the next story begins, the old picture is stretched over a window that has grown.
        let grow = (rect.width() / size.x).max(rect.height() / size.y).max(1.0);
        let size = size * grow;
        let snap = |v: f32| (v * ppp).floor() / ppp;
        let from = pos2(snap(rect.center().x - size.x * 0.5), snap(rect.center().y - size.y * 0.5));
        self.title = title.map(|r| Rect::from_min_max(((r.min - from) / (cell * grow)).to_pos2(), ((r.max - from) / (cell * grow)).to_pos2()));
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.with_clip_rect(rect).image(texture.id(), Rect::from_min_size(from, vec2(size.x, size.y)), whole, Color32::WHITE);
    }

    /// False when this machine cannot show such a story.
    pub fn can_tell(&self, theme: Theme) -> bool {
        !self.failed
            && match theme {
                Theme::Stars => !self.press.failed(),
                Theme::Neon => !self.projector.failed(),
                Theme::Saga => !self.lantern.failed(),
                _ => true,
            }
    }

    /// True while frames have to keep coming even though the music is paused.
    pub fn is_settling(&self) -> bool {
        !self.failed && self.now.is_some() && (self.speed > 0.0 || self.fresh.is_some() || self.teller.as_ref().is_some_and(Teller::busy))
    }

    /// Frees what the story has on the graphics card.
    pub fn destroy_gl(&self, gl: &eframe::glow::Context) {
        self.press.destroy(gl);
        self.projector.destroy(gl);
        self.lantern.destroy(gl);
    }

    /// Ends the story and frees everything it needed. Opened again, it goes on where the song is.
    pub fn retire(&mut self, ctx: &egui::Context) {
        if self.now.take().is_none() {
            return;
        }
        // A last callback nobody sees.
        let corner = Rect::from_min_size(ctx.content_rect().min, vec2(1.0, 1.0));
        let last = ctx.layer_painter(egui::LayerId::background());
        if self.sheet.is_some() {
            last.add(self.press.retire(corner));
        }
        if self.film.is_some() {
            last.add(self.projector.retire(corner));
        }
        if self.stage.is_some() {
            last.add(self.lantern.retire(corner));
        }
        *self = Self {
            play: self.play.take(),
            fixed_seed: self.fixed_seed,
            failed: self.failed,
            pace: std::mem::take(&mut self.pace),
            press: Arc::clone(&self.press),
            projector: Arc::clone(&self.projector),
            lantern: Arc::clone(&self.lantern),
            ..Self::default()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input<'a>(now: Instant, track: &'a str, pos: f32, spectrum: &'a AudioSpectrum) -> TaleInput<'a> {
        TaleInput {
            now,
            snap: AudioTelemetrySnapshot::default(),
            spectrum,
            live: false,
            track,
            position_secs: pos,
            duration_secs: 120.0,
            playing: true,
            loudness: SongLoudnessStatus::Unavailable,
            view: vec2(420.0, 280.0),
            pixels_per_point: 1.0,
            resolution: SceneResolution::Auto,
            rate: Some(30.0),
        }
    }

    #[test]
    fn pictures_fill_every_window_with_big_pixels() {
        for (w, h, ppp) in [(1280.0, 760.0, 1.0), (1920.0, 1080.0, 1.0), (3440.0, 1440.0, 1.0), (960.0, 620.0, 1.0), (900.0, 1200.0, 1.0), (1920.0, 1080.0, 2.0), (1536.0, 864.0, 1.25)] {
            let (cell, f) = Frame::fit(vec2(w, h), ppp);
            assert!(f.w * cell >= (w * ppp) as i32 && f.h * cell >= (h * ppp) as i32, "{w}x{h}: {cell} {f:?}");
            assert!(f.w * f.h <= 205_000 && f.h >= 230 && cell >= 2, "{w}x{h}: {cell} {f:?}");
            assert!(f.gap < f.w as f32, "{f:?}");
        }
    }

    #[test]
    fn a_story_goes_on_after_the_view_was_closed_but_a_new_play_is_a_new_one() {
        let spectrum = AudioSpectrum::default();
        let mut tale = Tale::default();
        let t0 = Instant::now();
        let step = |tale: &mut Tale, i: u32, track: &str, pos: f32| {
            tale.update(Theme::Voyage, &input(t0 + std::time::Duration::from_millis(u64::from(i) * 17), track, pos, &spectrum));
            tale.finish();
        };
        for i in 0..30 {
            step(&mut tale, i, "a", 50.0 + i as f32 * 0.017);
        }
        assert!(matches!(&tale.fresh, Some(Page::Pixels(p)) if p.width() == 420 && p.pixels.iter().any(|c| c.r() > 40)));
        let seed = tale.play.as_ref().unwrap().seed;
        tale.retire(&egui::Context::default());
        assert!(tale.teller.is_none() && tale.now.is_none());
        step(&mut tale, 40, "a", 52.0);
        assert_eq!(tale.play.as_ref().unwrap().seed, seed);
        step(&mut tale, 41, "a", 0.1);
        let second = tale.play.as_ref().unwrap().seed;
        assert_ne!(second, seed);
        step(&mut tale, 42, "b", 0.2);
        assert_ne!(tale.play.as_ref().unwrap().seed, second);
    }

    #[test]
    fn a_resized_window_gets_a_new_picture_and_a_jump_a_new_scene() {
        let spectrum = AudioSpectrum::default();
        for theme in [Theme::Voyage, Theme::Night, Theme::Stars, Theme::Neon, Theme::Saga] {
            let mut tale = Tale::default();
            let t0 = Instant::now();
            for i in 0..80u64 {
                // Dragged from one size to another, then a jump to the end of the song.
                let pos = if i < 60 { 20.0 + i as f32 * 0.017 } else { 110.0 };
                let mut now = input(t0 + std::time::Duration::from_millis(i * 17), "a", pos, &spectrum);
                now.view = vec2(420.0 + 8.0 * (i as f32 - 10.0).clamp(0.0, 20.0), 280.0);
                tale.update(theme, &now);
                tale.finish();
                let frame = if matches!(theme, Theme::Stars | Theme::Neon | Theme::Saga) { Frame::print(now.view) } else { Frame::fit(now.view, 1.0).1 };
                if i == 0 || i == 79 {
                    let size = match &tale.fresh {
                        Some(Page::Pixels(p)) => [p.size[0] as i32, p.size[1] as i32],
                        Some(Page::Print(s)) => [s.w as i32, 1000],
                        Some(Page::Film(f, _)) => [(f.aspect * 1000.0).round() as i32, 1000],
                        Some(Page::Stage(f)) => [(f.aspect * 1000.0).round() as i32, 1000],
                        None => [0, 0],
                    };
                    assert_eq!(size, [frame.w, frame.h], "{theme:?} {i}");
                }
            }
        }
    }

    #[test]
    fn a_paused_story_stands_still() {
        let spectrum = AudioSpectrum::default();
        let mut tale = Tale::default();
        let t0 = Instant::now();
        for i in 0..240u64 {
            let mut now = input(t0 + std::time::Duration::from_millis(i * 17), "a", 20.0, &spectrum);
            now.playing = i < 20;
            tale.update(Theme::Night, &now);
            tale.finish();
            tale.fresh = None;
        }
        assert!(tale.speed == 0.0 && tale.queue.is_empty() && !tale.is_settling());
    }
}
