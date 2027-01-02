//! The star carrier, the story for cinematic music: a wanderer finds a fallen star and carries it
//! through printed worlds. In each of them a star animal wakes up, plays, and then stays in the sky
//! for the rest of the song. It is drawn with ink lines by the graphics card, as sharp as the
//! screen: the story writes a [`pen::Sheet`], [`gpu`] prints it.

pub mod acts;
pub mod beasts;
#[cfg(feature = "workbench")]
pub mod bench;
pub mod canal;
pub mod court;
pub mod deep;
pub mod dust;
pub mod gpu;
pub mod guests;
pub mod hills;
pub mod lake;
pub mod party;
pub mod pen;
pub mod press;
pub mod spirits;
pub mod titan;
pub mod tree;
pub mod walker;

use std::sync::Arc;

use acts::{Act, Kind};
use dust::Dust;
use pen::{Pen, Reveal, Sheet};
use press::Press;

use super::script::Cast;
use super::{Frame, Tick};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{ease, lerp, Rng};
use spirits::{Met, Spirit};
use walker::Dress;

/// What all acts share.
pub struct World {
    pub rng: Rng,
    pub seed: f32,
    /// Width of the picture and of the column in the middle that cover and controls may take up.
    pub w: f32,
    pub gap: f32,
    /// Seconds since the story began.
    pub t: f32,
    pub audio: BarAudio,
    /// Loudness, evened out a little and a lot.
    pub level: f32,
    pub heat: f32,
    bands: [f32; 32],
    pub dust: Dust,
    pub dress: Dress,
    /// The star animals that are in the sky by now.
    pub met: Vec<Met>,
}

impl World {
    fn new(mut rng: Rng, seed: f32, frame: Frame) -> Self {
        let dress = [walker::RED, walker::BLUE, walker::DARK, walker::PALE][rng.below(4)];
        Self {
            rng,
            seed,
            w: frame.w as f32,
            gap: frame.gap,
            t: 0.0,
            audio: BarAudio::default(),
            level: 0.0,
            heat: 0.0,
            bands: [0.0; 32],
            dust: Dust::default(),
            dress,
            met: Vec::new(),
        }
    }

    /// One of the frequency bands, from deep (0) to bright (1).
    pub fn band(&self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0) * 31.0;
        let i = (x as usize).min(30);
        lerp(self.bands[i], self.bands[i + 1], x - i as f32)
    }

    /// Middle of the free place left (-1) or right (1) of the cover.
    pub fn side(&self, s: f32) -> f32 {
        let free = ((self.w - self.gap) * 0.5).max(self.w * 0.22);
        self.w * 0.5 + s * (self.w * 0.5 - free * 0.52)
    }

    /// This animal now stands in the sky.
    pub fn meet(&mut self, who: Spirit) {
        if self.met.iter().all(|m| m.who != who) {
            self.met.push(Met { who, since: self.t });
        }
    }

    fn hear(&mut self, t: &Tick) {
        self.t += t.dt;
        self.audio = *t.audio;
        ease(&mut self.level, t.audio.rms.max(0.8 * t.audio.loud), 0.12, t.dt);
        ease(&mut self.heat, t.audio.heat, 1.2, t.dt);
        for (b, a) in self.bands.iter_mut().zip(&t.audio.bands) {
            ease(b, *a, if *a > *b { 0.03 } else { 0.22 }, t.dt);
        }
    }
}

struct Leaving {
    act: Box<dyn Act>,
    /// Its chapter: for this scene the time goes on where it was.
    index: usize,
    /// What flies in the old scene stays in it.
    dust: Dust,
    k: f32,
    kind: f32,
}

pub struct Heavens {
    w: World,
    cast: Cast<Kind>,
    act: Box<dyn Act>,
    /// The chapter that is playing.
    index: usize,
    /// The act before, until the new print has come through.
    leaving: Option<Leaving>,
    press: Arc<Press>,
    room: Sheet,
}

/// Seconds a new print takes to come through the old one.
const TURN: f32 = 2.6;

impl Heavens {
    /// Engraving takes a moment, so `press` may bring the plates of the same seed along.
    pub fn new(seed: f32, frame: Frame, t: &Tick, press: Option<Arc<Press>>) -> Self {
        let mut rng = Rng::new(seed, 0x57A2);
        let cast = Cast::new(t.chapters, t.index, &mut rng, acts::pool);
        let mut w = World::new(rng, seed, frame);
        // Whoever comes in later finds what has happened so far.
        for k in &cast.scenes[..t.index.min(cast.scenes.len())] {
            if let Some(s) = k.spirit() {
                w.meet(s);
            }
        }
        for m in &mut w.met {
            m.since = -9.0;
        }
        let act = acts::begin(cast.now, &mut w, t);
        Self { w, cast, act, index: t.index, leaving: None, press: press.unwrap_or_else(|| Arc::new(Press::new(seed))), room: Sheet::default() }
    }

    pub fn press(&self) -> Arc<Press> {
        Arc::clone(&self.press)
    }

    pub fn step(&mut self, t: &Tick) {
        self.w.hear(t);
        let was = self.cast.now;
        if self.cast.turn(t.chapters, t.index) {
            // Even when somebody skipped the moment in which they met.
            if let Some(s) = was.spirit() {
                self.w.meet(s);
            }
            let dust = std::mem::take(&mut self.w.dust);
            let new = acts::begin(self.cast.now, &mut self.w, t);
            let kind = self.w.rng.below(3) as f32;
            self.leaving = Some(Leaving { act: std::mem::replace(&mut self.act, new), index: self.index, dust, k: 0.0, kind });
        }
        if let Some(l) = &mut self.leaving {
            l.k += t.dt / TURN;
            std::mem::swap(&mut self.w.dust, &mut l.dust);
            l.act.step(&mut self.w, &Tick { index: l.index, ..*t });
            self.w.dust.step(t.dt, self.w.t);
            std::mem::swap(&mut self.w.dust, &mut l.dust);
            if l.k >= 1.0 {
                self.leaving = None;
            }
        }
        self.index = t.index;
        self.act.step(&mut self.w, t);
        self.w.dust.step(t.dt, self.w.t);
    }

    pub fn replan(&mut self, t: &Tick, seed: f32) {
        let mut rng = Rng::new(seed, 0x57A3);
        self.cast.replan(t.chapters, t.index, t.pos, &mut rng, acts::pool);
    }

    /// Writes the picture. `before` is one from another story that fades away, `k` how far that is.
    pub fn draw(&mut self, before: Option<(&Sheet, f32)>) -> Sheet {
        let w = &mut self.w;
        let mut pen = Pen::new(std::mem::take(&mut self.room), w.w);
        pen.sheet.time = w.t;
        pen.sheet.seed = w.seed;
        pen.sheet.press = Some(Arc::clone(&self.press));
        let a = &w.audio;
        pen.sheet.sound = [[a.rms, a.bass, a.mid, a.high], [w.level, a.pulse, a.flash, w.heat]];
        for (i, b) in w.bands.iter().enumerate() {
            pen.sheet.bands[i / 4][i % 4] = *b;
        }
        let mid = self.act.middle(w).into();
        pen.sheet.reveal = Reveal { at: mid, k: 1.0, kind: 0.0 };
        if let Some((old, k)) = before {
            pen.trace(old);
            pen.fresh = true;
            pen.sheet.reveal = Reveal { at: mid, k, kind: 2.0 };
        } else if let Some(l) = &mut self.leaving {
            std::mem::swap(&mut w.dust, &mut l.dust);
            l.act.draw(w, &mut pen);
            std::mem::swap(&mut w.dust, &mut l.dust);
            pen.fresh = true;
            pen.sheet.reveal = Reveal { at: mid, k: l.k, kind: l.kind };
        }
        pen.eye = pen::Eye { at: egui::vec2(w.w * 0.5, pen::TALL * 0.5), zoom: 1.0, roll: 0.0 };
        pen.veil = 1.0;
        pen.dry();
        self.act.draw(w, &mut pen);
        pen.sheet
    }

    /// Takes back a sheet that is no longer needed, for its memory.
    pub fn give_back(&mut self, sheet: Sheet) {
        self.room = sheet;
    }
}
