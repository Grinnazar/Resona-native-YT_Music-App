//! Tells the story on a thread of its own: moves the world, draws it and hands over the finished
//! pictures. The player never waits for it, and the thread sleeps while nobody asks for a picture.

use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::Arc;

use egui::{Color32, ColorImage, Vec2};

use super::canvas::{Canvas, bayer, ink};
use super::script::{self, Chapter};
use super::heavens::{Heavens, pen::Sheet};
use super::neon::{Neon, film::Film, model::Library};
use super::saga::{Saga, film::Film as Stage};
use super::{DT, Frame, Theme, Tick, night::Night, voyage::Voyage};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::hash;

/// One step of the song.
#[derive(Clone, Copy)]
pub struct Beat {
    pub audio: BarAudio,
    /// Second of the song.
    pub pos: f32,
    /// Length of the step in seconds.
    pub dt: f32,
}

/// Everything a story needs to begin, at any place of the song.
pub struct Start {
    pub theme: Theme,
    pub seed: f32,
    pub frame: Frame,
    pub chapters: Arc<[Chapter]>,
    pub pos: f32,
}

/// What the next picture should show.
#[derive(Default)]
pub struct Order {
    pub start: Option<Start>,
    /// The chapters are better known now.
    pub chapters: Option<Arc<[Chapter]>>,
    pub beats: Vec<Beat>,
    /// Middle and half size of the place where the title stands.
    pub title: Option<[Vec2; 2]>,
}

/// A finished picture: big pixels, or a list of things for the graphics card to print.
#[derive(Clone)]
pub enum Page {
    Pixels(Arc<ColorImage>),
    Print(Arc<Sheet>),
    /// A place in three dimensions, and what was built for it.
    Film(Arc<Film>, Arc<Library>),
    /// Layers of paper with a lamp in front of them.
    Stage(Arc<Stage>),
}

enum Plot {
    Voyage(Box<Voyage>),
    Night(Box<Night>),
    Heavens(Box<Heavens>),
    Neon(Box<Neon>),
    Saga(Box<Saga>),
}

struct Story {
    plot: Plot,
    seed: f32,
    chapters: Arc<[Chapter]>,
    last: Beat,
}

impl Story {
    /// `before` is what was told until now; the same song goes on with the same plates.
    fn begin(s: Start, before: Option<&Self>) -> Self {
        let last = Beat { audio: BarAudio::default(), pos: s.pos, dt: DT };
        let tick = Tick { dt: DT, audio: &last.audio, chapters: &s.chapters, index: script::at(&s.chapters, s.pos), pos: s.pos };
        let plot = match s.theme {
            Theme::Voyage => Plot::Voyage(Box::new(Voyage::new(s.seed, s.frame, &tick))),
            Theme::Night => Plot::Night(Box::new(Night::new(s.seed, s.frame, &tick))),
            Theme::Stars => {
                let press = before.filter(|b| b.seed == s.seed).and_then(|b| if let Plot::Heavens(h) = &b.plot { Some(h.press()) } else { None });
                Plot::Heavens(Box::new(Heavens::new(s.seed, s.frame, &tick, press)))
            }
            Theme::Neon => {
                let library = before.and_then(|b| if let Plot::Neon(n) = &b.plot { Some(n.library()) } else { None });
                Plot::Neon(Box::new(Neon::new(s.seed, s.frame, &tick, library)))
            }
            Theme::Saga => {
                let grain = before.and_then(|b| if let Plot::Saga(s) = &b.plot { Some(s.grain()) } else { None });
                Plot::Saga(Box::new(Saga::new(s.seed, s.frame, &tick, grain)))
            }
        };
        Self { plot, seed: s.seed, chapters: s.chapters, last }
    }

    fn step(&mut self, beat: &Beat) {
        self.last = *beat;
        let tick = Tick { dt: beat.dt, audio: &beat.audio, chapters: &self.chapters, index: script::at(&self.chapters, beat.pos), pos: beat.pos };
        match &mut self.plot {
            Plot::Voyage(v) => v.step(&tick),
            Plot::Night(n) => n.step(&tick),
            Plot::Heavens(h) => h.step(&tick),
            Plot::Neon(n) => n.step(&tick),
            Plot::Saga(s) => s.step(&tick),
        }
    }

    fn replan(&mut self, chapters: Arc<[Chapter]>) {
        self.chapters = chapters;
        let last = self.last;
        let tick = Tick { dt: last.dt, audio: &last.audio, chapters: &self.chapters, index: script::at(&self.chapters, last.pos), pos: last.pos };
        match &mut self.plot {
            Plot::Voyage(v) => v.replan(&tick, self.seed),
            Plot::Night(n) => n.replan(&tick, self.seed),
            Plot::Heavens(h) => h.replan(&tick, self.seed),
            Plot::Neon(n) => n.replan(&tick, self.seed),
            Plot::Saga(s) => s.replan(&tick, self.seed),
        }
    }

    fn draw(&mut self, c: &mut Canvas) {
        match &mut self.plot {
            Plot::Voyage(v) => v.draw(c),
            Plot::Night(n) => n.draw(c),
            Plot::Heavens(_) | Plot::Neon(_) | Plot::Saga(_) => {}
        }
    }
}

/// Seconds one story takes to dissolve into the next one.
const DISSOLVE: f32 = 0.9;

fn tell(orders: &Receiver<Order>, pictures: &Sender<Page>) {
    let mut story: Option<Story> = None;
    let mut canvas = Canvas::default();
    let mut before: Option<(Canvas, f32)> = None;
    // The last printed page, the one of another story that fades away, and a running number.
    let mut page: Option<Arc<Sheet>> = None;
    let mut used: Option<Arc<Sheet>> = None;
    let mut old_page: Option<(Arc<Sheet>, f32)> = None;
    let mut serial = 0;
    // The same for films.
    let mut film: Option<Arc<Film>> = None;
    let mut old_film: Option<Arc<Film>> = None;
    let mut stage: Option<Arc<Stage>> = None;
    let mut old_stage: Option<Arc<Stage>> = None;
    while let Ok(order) = orders.recv() {
        if let Some(start) = order.start {
            let print = matches!(start.theme, Theme::Stars | Theme::Neon | Theme::Saga);
            old_page = page.take().filter(|_| print).map(|p| (p, 0.0));
            let mut old = std::mem::take(&mut canvas);
            before = None;
            if !print {
                canvas.resize(start.frame.w, start.frame.h);
                if (old.w, old.h) != (canvas.w, canvas.h) {
                    old.resize(canvas.w, canvas.h);
                    old.px.fill(ink(0, 0, 0));
                }
                before = Some((old, 0.0));
            }
            story = Some(Story::begin(start, story.as_ref()));
        }
        let Some(story) = &mut story else { continue };
        if let Some(chapters) = order.chapters {
            story.replan(chapters);
        }
        if let Plot::Saga(s) = &mut story.plot {
            s.covered(order.title.is_some());
        }
        for beat in &order.beats {
            story.step(beat);
        }
        if let Plot::Neon(n) = &mut story.plot {
            page = None;
            if let Some(film) = std::mem::replace(&mut old_film, film.take()).and_then(|f| Arc::try_unwrap(f).ok()) {
                n.give_back(film);
            }
            let mut fresh = n.draw();
            serial += 1;
            fresh.serial = serial;
            fresh.title = order.title.map_or([0.0; 4], |[m, half]| [m.x, 1.0 - m.y, half.x, half.y]);
            let fresh = Arc::new(fresh);
            film = Some(Arc::clone(&fresh));
            if pictures.send(Page::Film(fresh, n.library())).is_err() {
                return;
            }
            continue;
        }
        if let Plot::Saga(s) = &mut story.plot {
            page = None;
            if let Some(old) = std::mem::replace(&mut old_stage, stage.take()).and_then(|f| Arc::try_unwrap(f).ok()) {
                s.give_back(old);
            }
            let mut fresh = s.draw();
            fresh.grain.texels();
            serial += 1;
            fresh.serial = serial;
            fresh.title = order.title.map_or([0.0; 4], |[m, half]| [m.x, 1.0 - m.y, half.x, half.y]);
            let fresh = Arc::new(fresh);
            stage = Some(Arc::clone(&fresh));
            if pictures.send(Page::Stage(fresh)).is_err() {
                return;
            }
            continue;
        }
        let passed = order.beats.iter().map(|b| b.dt).sum::<f32>().max(DT) / DISSOLVE;
        if let Plot::Heavens(h) = &mut story.plot {
            if let Some((_, k)) = &mut old_page {
                *k += passed;
            }
            old_page = old_page.filter(|p| p.1 < 1.0);
            // The page before the last one is not on the screen any more: write on it again.
            if let Some(sheet) = std::mem::replace(&mut used, page.take()).and_then(|p| Arc::try_unwrap(p).ok()) {
                h.give_back(sheet);
            }
            let mut sheet = h.draw(old_page.as_ref().map(|(p, k)| (&**p, *k)));
            serial += 1;
            sheet.serial = serial;
            sheet.title = order.title.map_or([0.0; 4], |[m, half]| [m.x, m.y, half.x, half.y]);
            let sheet = Arc::new(sheet);
            page = Some(Arc::clone(&sheet));
            if pictures.send(Page::Print(sheet)).is_err() {
                return;
            }
            continue;
        }
        story.draw(&mut canvas);
        if let Some([mid, half]) = order.title {
            shade(&mut canvas, mid, half, 0.66);
        }
        let mut fade = None;
        if let Some((old, k)) = &mut before {
            *k += passed;
            fade = (*k < 1.0).then_some((&*old, *k));
        }
        let image = picture(&canvas, fade);
        if fade.is_none() {
            before = None;
        }
        if pictures.send(Page::Pixels(Arc::new(image))).is_err() {
            return;
        }
    }
}

/// The finished picture; while a story begins, parts of the old one are still to be seen.
fn picture(c: &Canvas, fade: Option<(&Canvas, f32)>) -> ColorImage {
    let color = |p: [u8; 4]| Color32::from_rgb(p[0], p[1], p[2]);
    let pixels = match fade {
        None => c.px.iter().map(|p| color(*p)).collect(),
        Some((old, k)) => (0..c.h)
            .flat_map(|y| (0..c.w).map(move |x| (x, y)))
            .map(|(x, y)| {
                let i = (y * c.w + x) as usize;
                // In blocks of four pixels, and inside them pixel by pixel.
                let turn = 0.7 * hash((x >> 2).wrapping_mul(7919) ^ (y >> 2).wrapping_mul(104_729)) + 0.3 * bayer(x, y);
                color(if turn < k { c.px[i] } else { old.px[i] })
            })
            .collect(),
    };
    ColorImage::new([c.w as usize, c.h as usize], pixels)
}

/// Dithered patch of darkness behind the title, so it can be read in any weather.
pub fn shade(c: &mut Canvas, mid: Vec2, half: Vec2, force: f32) {
    let dark = ink(8, 9, 16);
    let half = half.max(Vec2::splat(1.0));
    for y in (mid.y - half.y).max(0.0) as i32..(mid.y + half.y).min(c.h as f32) as i32 {
        for x in (mid.x - half.x).max(0.0) as i32..(mid.x + half.x).min(c.w as f32) as i32 {
            let (u, v) = ((x as f32 + 0.5 - mid.x) / half.x, (y as f32 + 0.5 - mid.y) / half.y);
            let k = (1.0 - u.powi(4)).max(0.0) * (1.0 - v.powi(4)).max(0.0);
            let a = ((k * force) * 8.0 + bayer(x, y) * 0.9 - 0.4).round().max(0.0) / 8.0;
            c.mix(x, y, dark, a);
        }
    }
}

/// The other end of the thread. Dropping it ends the story and frees everything.
pub struct Teller {
    orders: Sender<Order>,
    pictures: Receiver<Page>,
    busy: bool,
}

impl Teller {
    pub fn new() -> std::io::Result<Self> {
        let (orders, inbox) = channel();
        let (outbox, pictures) = channel();
        std::thread::Builder::new().name("tale".into()).spawn(move || tell(&inbox, &outbox))?;
        Ok(Self { orders, pictures, busy: false })
    }

    /// Does it still work on the last picture?
    pub fn busy(&self) -> bool {
        self.busy
    }

    pub fn order(&mut self, order: Order) {
        self.busy = self.orders.send(order).is_ok();
    }

    /// The picture that was ordered last, once it is ready.
    pub fn collect(&mut self, wait: bool) -> Option<Page> {
        if !self.busy {
            return None;
        }
        let picture = if wait { self.pictures.recv().map_err(|_| TryRecvError::Disconnected) } else { self.pictures.try_recv() };
        self.busy = matches!(picture, Err(TryRecvError::Empty));
        picture.ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress_bar::scene::rng::Rng;

    /// Sound that no song has: everything at once, or nothing at all.
    fn noise(rng: &mut Rng, wild: f32) -> BarAudio {
        let mut a = BarAudio::default();
        if rng.chance(1.0 - wild) {
            return a;
        }
        for v in [&mut a.rms, &mut a.bass, &mut a.mid, &mut a.high, &mut a.heat, &mut a.loud, &mut a.flash, &mut a.pulse] {
            *v = rng.unit();
        }
        a.beat = rng.chance(0.08);
        a.kick = rng.chance(0.08);
        a.snare = rng.chance(0.08);
        a.drop = if rng.chance(0.01) { rng.unit() } else { 0.0 };
        a.bands = std::array::from_fn(|_| rng.unit());
        a.notes = std::array::from_fn(|_| rng.unit());
        a.wave = std::array::from_fn(|_| rng.signed());
        a
    }

    /// Tells `songs` stories in windows of any size, `steps` steps each, with jumps and new plans.
    fn torture(theme: Theme, seed: f32, songs: usize, steps: usize, every: usize) {
        let mut rng = Rng::new(seed, 0x70_41);
        for n in 0..songs {
            let view = egui::vec2(rng.range(120.0, 3800.0), rng.range(120.0, 2200.0));
            let pixels = !matches!(theme, Theme::Stars | Theme::Neon | Theme::Saga);
            let frame = if pixels { Frame::fit(view, 1.0).1 } else { Frame::print(view) };
            let secs = rng.range(8.0, 420.0);
            let mut chapters: Arc<[Chapter]> = script::guess(secs, rng.unit()).into();
            let mut pos = if n % 3 == 0 { 0.0 } else { rng.range(0.0, secs) };
            let seed = rng.unit();
            let start = |chapters: &Arc<[Chapter]>, pos: f32| Start { theme, seed, frame, chapters: Arc::clone(chapters), pos };
            let mut story = Story::begin(start(&chapters, pos), None);
            let mut c = Canvas::default();
            if pixels {
                c.resize(frame.w, frame.h);
            }
            let mut old: Option<Sheet> = None;
            let wild = rng.unit();
            // Some take longer steps on a slow machine.
            let dt = if theme.can_slow_down() && n % 2 == 1 { super::super::LONG_DT } else { DT };
            for i in 0..steps {
                let audio = noise(&mut rng, wild);
                story.step(&Beat { audio, pos, dt });
                if i % every == 0 {
                    if let Plot::Heavens(h) = &mut story.plot {
                        // Now and then over a picture of another story.
                        let k = rng.unit();
                        let sheet = h.draw(old.as_ref().filter(|_| k < 0.3).map(|o| (o, k)));
                        super::super::heavens::acts::tests::check(&sheet, "torture");
                        old = Some(sheet).filter(|s| s.marks.len() < 20_000);
                    }
                    if let Plot::Neon(n) = &mut story.plot {
                        let film = n.draw();
                        film.check("torture");
                        n.give_back(film);
                    }
                    if let Plot::Saga(s) = &mut story.plot {
                        let film = s.draw();
                        film.check("torture");
                        s.give_back(film);
                    }
                    story.draw(&mut c);
                }
                pos += dt;
                if rng.chance(0.0015) {
                    let old = script::at(&chapters, pos);
                    pos = rng.range(0.0, secs + 4.0);
                    let new = script::at(&chapters, pos);
                    if new < old || new > old + 1 {
                        story = Story::begin(start(&chapters, pos), Some(&story));
                    }
                }
                if rng.chance(0.0005) {
                    chapters = script::guess(secs, rng.unit()).into();
                    story.replan(Arc::clone(&chapters));
                }
            }
            if pixels {
                assert!(c.px.iter().all(|p| p[3] != 0 || p[..3] == [0; 3]) && c.px.len() == (frame.w * frame.h) as usize);
            }
        }
    }

    #[test]
    fn the_voyage_survives_any_song_window_and_jump() {
        torture(Theme::Voyage, 0.41, 14, 45, 22);
    }

    #[test]
    fn the_night_survives_any_song_window_and_jump() {
        torture(Theme::Night, 0.17, 14, 45, 22);
    }

    #[test]
    fn the_stars_survive_any_song_window_and_jump() {
        torture(Theme::Stars, 0.29, 14, 45, 22);
    }

    #[test]
    fn the_neon_quarter_survives_any_song_window_and_jump() {
        torture(Theme::Neon, 0.63, 14, 45, 15);
    }

    #[test]
    fn the_paper_saga_survives_any_song_window_and_jump() {
        torture(Theme::Saga, 0.77, 14, 45, 15);
    }

    /// The thorough versions, for optimised builds:
    /// `TORTURE=0.3 cargo test --release -p ui-app torture -- --ignored`
    fn seed() -> f32 {
        std::env::var("TORTURE").ok().and_then(|s| s.parse().ok()).unwrap_or(0.5)
    }

    #[test]
    #[ignore = "takes a minute even in an optimised build"]
    fn torture_the_voyage() {
        torture(Theme::Voyage, seed(), 10, 6000, 40);
    }

    #[test]
    #[ignore = "takes a minute even in an optimised build"]
    fn torture_the_night() {
        torture(Theme::Night, seed(), 10, 6000, 40);
    }

    #[test]
    #[ignore = "takes a minute even in an optimised build"]
    fn torture_the_stars() {
        torture(Theme::Stars, seed(), 20, 9000, 40);
    }

    #[test]
    #[ignore = "takes a minute even in an optimised build"]
    fn torture_the_neon_quarter() {
        torture(Theme::Neon, seed(), 16, 9000, 30);
    }

    #[test]
    #[ignore = "takes a minute even in an optimised build"]
    fn torture_the_paper_saga() {
        torture(Theme::Saga, seed(), 16, 9000, 30);
    }
}
