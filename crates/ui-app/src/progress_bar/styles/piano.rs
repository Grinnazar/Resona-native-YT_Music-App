//! 02 · Classical: a keyboard that is really played. The analyzer names the notes that sound, their
//! keys go down on springs, and every tone rises from its key as a ribbon of light.

use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{curl, ease, mix_rgb, scale_rgb, smoothstep, Rgb, Rng, Spring};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage};

/// Back end of the keys, where the light comes out.
const BACK: f32 = 7.0;
const RISE: f32 = 27.0;
/// White keys of a full piano, from A0 to C8.
const WHITES: usize = 52;
/// Which of the twelve semitones from C on are black keys, and how far these sit off the gap.
const BLACK: [Option<f32>; 12] = [None, Some(-0.12), None, Some(0.12), None, None, Some(-0.14), None, Some(0.0), None, Some(0.14), None];

struct Key {
    x: f32,
    black: bool,
    /// Note (index into the analyzer's 88) this key stands for.
    note: usize,
    down: Spring,
    held: bool,
    light: f32,
}

/// One note of the music. On a long bar several keys can play it, and every strike picks another one.
struct Tone {
    keys: Vec<usize>,
    /// The key that plays it right now or did so last.
    at: usize,
    held: bool,
    /// Lowest level since the last strike, so a repeated tone strikes again.
    valley: f32,
}

struct Ribbon {
    x: f32,
    wide: f32,
    low: f32,
    high: f32,
    key: Option<usize>,
    power: f32,
    rgb: Rgb,
}

struct Dust {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    size: f32,
    rgb: Rgb,
}

pub struct Piano {
    keys: Vec<Key>,
    tones: Vec<Tone>,
    key_w: f32,
    ribbons: Vec<Ribbon>,
    dust: Vec<Dust>,
    glow: Vec<f32>,
    rng: Rng,
}

impl Piano {
    pub fn new(stage: Stage, _head: f32, seed: f32) -> Self {
        // A short bar shows the middle of the keyboard, a long one several keyboards side by side.
        let fits = (stage.w / 11.0).round().max(7.0) as usize;
        let (count, first) = if fits <= WHITES {
            (fits, 23usize.saturating_sub(fits / 2) / 7 * 7 + 2)
        } else {
            (WHITES * ((stage.w / (WHITES as f32 * 12.5)).round() as usize).max(1), 0)
        };
        let key_w = stage.w / count as f32;
        let mut keys = Vec::new();
        for i in 0..count {
            let white = (first + i) % WHITES;
            let note = white_to_note(white);
            keys.push(Key::new((i as f32 + 0.5) * key_w, false, note));
            // A0 is note 0, so C is every note that leaves 3 modulo 12.
            if let Some(off) = BLACK[(note + 1 + 9) % 12] {
                if i + 1 < count && note + 1 < 88 {
                    keys.push(Key::new((i as f32 + 1.0 + off) * key_w, true, note + 1));
                }
            }
        }
        let mut tones: Vec<Tone> = (0..88).map(|_| Tone { keys: Vec::new(), at: 0, held: false, valley: 0.0 }).collect();
        for (i, k) in keys.iter().enumerate() {
            tones[k.note].keys.push(i);
        }
        Self { keys, tones, key_w, ribbons: Vec::new(), dust: Vec::new(), glow: vec![0.0; 256], rng: Rng::new(seed, 32) }
    }

    fn strike(&mut self, i: usize, power: f32) {
        let k = &self.keys[i];
        let pitch = k.note as f32 / 87.0;
        // Deep tones glow like amber, high ones like moonlight.
        let rgb = if pitch < 0.5 { mix_rgb([1.0, 0.50, 0.16], [1.0, 0.80, 0.42], pitch * 2.0) } else { mix_rgb([1.0, 0.80, 0.42], [0.80, 0.90, 1.0], pitch * 2.0 - 1.0) };
        let wide = self.key_w * if k.black { 0.25 } else { 0.34 };
        let x = k.x;
        self.ribbons.push(Ribbon { x, wide, low: BACK + 3.0, high: BACK + 3.0, key: Some(i), power, rgb });
        for _ in 0..(3.0 + 9.0 * power) as usize {
            let r = &mut self.rng;
            self.dust.push(Dust {
                x: x + r.signed() * self.key_w * 0.4, y: BACK + 2.0 + r.unit() * 3.0, vx: r.normal() * 9.0, vy: r.range(14.0, 62.0) * (0.5 + 0.6 * power),
                age: 0.0, life: r.range(0.8, 2.4), size: r.range(0.35, 0.85), rgb,
            });
        }
    }

    fn play(&mut self, m: &Moment) {
        let short = self.keys.len() < 80;
        for note in 0..self.tones.len() {
            if self.tones[note].keys.is_empty() {
                continue;
            }
            let level = level_of(m.audio, note, short);
            let t = &mut self.tones[note];
            t.valley = t.valley.min(level);
            if level > 0.34 && level - t.valley > if t.held { 0.30 } else { 0.12 } {
                t.valley = level;
                t.held = true;
                self.keys[t.at].held = false;
                t.at = t.keys[self.rng.below(t.keys.len())];
                let i = t.at;
                self.keys[i].held = true;
                // The hand leaves the key for a moment before it strikes again.
                self.keys[i].down.v = -14.0;
                for r in self.ribbons.iter_mut().filter(|r| r.key == Some(i)) {
                    r.key = None;
                }
                self.strike(i, level);
            } else if level < 0.20 {
                t.held = false;
                t.valley = level;
                self.keys[t.at].held = false;
            }
            let k = &mut self.keys[self.tones[note].at];
            if k.held {
                ease(&mut k.light, 0.35 + 0.65 * level, 0.02, m.dt);
            }
        }
        for i in 0..self.keys.len() {
            let k = &mut self.keys[i];
            let mut target = if k.held { 1.0 } else { 0.0 };
            // The user can play too.
            if m.pointer.is_some_and(|p| (p.x - k.x).abs() < self.key_w * if k.black { 0.3 } else { 0.5 } && p.y < 12.0) {
                target = 1.0f32;
            }
            k.down.step(target, 8.5, 0.48, m.dt);
            if !k.held {
                ease(&mut k.light, 0.0, 0.22, m.dt);
            }
        }
        if let Some(x) = m.click {
            if let Some(i) = (0..self.keys.len()).min_by(|&a, &b| (self.keys[a].x - x).abs().total_cmp(&(self.keys[b].x - x).abs())) {
                self.strike(i, 0.9);
            }
        }
    }
}

impl Key {
    fn new(x: f32, black: bool, note: usize) -> Self {
        Self { x, black, note, down: Spring::default(), held: false, light: 0.0 }
    }
}

/// The analyzer's note (0 = A0) of a white key.
fn white_to_note(white: usize) -> usize {
    const STEPS: [usize; 7] = [0, 2, 3, 5, 7, 8, 10]; // A B C D E F G
    white / 7 * 12 + STEPS[white % 7]
}

/// Loudness of a note. Tones outside of a short keyboard are played an octave closer to its middle.
fn level_of(a: &BarAudio, note: usize, short: bool) -> f32 {
    let mut level = a.notes[note];
    if short {
        if note < 36 {
            level = level.max(if note >= 24 { a.notes[note - 12] * 0.9 } else { 0.0 }).max(if (24..36).contains(&note) { a.notes[note - 24] * 0.8 } else { 0.0 });
        } else if note >= 60 && note + 12 < 88 {
            level = level.max(a.notes[note + 12] * 0.9);
        }
    }
    level
}

impl Scene for Piano {
    fn step(&mut self, m: &Moment) {
        self.play(m);
        for r in &mut self.ribbons {
            r.high += RISE * m.dt;
            match r.key {
                Some(i) if self.keys[i].held => {}
                _ => {
                    r.key = None;
                    r.low += RISE * m.dt;
                }
            }
            // The upper end comes apart into dust.
            let top = r.high.min(m.stage.up);
            if top > 20.0 && self.rng.rate(5.0 * r.power, m.dt) {
                let g = &mut self.rng;
                self.dust.push(Dust {
                    x: r.x + g.signed() * r.wide, y: g.range(r.low.max(18.0).min(top), top), vx: g.normal() * 5.0, vy: g.range(10.0, 30.0), age: 0.0, life: g.range(0.6, 1.7), size: g.range(0.3, 0.7), rgb: r.rgb,
                });
            }
        }
        self.ribbons.retain(|r| r.low < m.stage.up);
        for d in &mut self.dust {
            d.age += m.dt;
            let (u, v) = curl(d.x * 0.040, d.y * 0.045, m.time * 0.4);
            let k = 1.0 - (-m.dt * 1.8).exp();
            let hand = m.pointer.map_or(0.0, |p| (1.0 - ((d.x - p.x).powi(2) + (d.y - p.y).powi(2)).sqrt() / 24.0).max(0.0) * p.vx * 0.5);
            d.vx += (u * 11.0 + hand - d.vx) * k;
            d.vy += (v * 9.0 + 9.0 - d.vy) * k;
            d.x += d.vx * m.dt;
            d.y += d.vy * m.dt;
        }
        self.dust.retain(|d| d.age < d.life);
        if self.dust.len() > 900 {
            self.dust.drain(..self.dust.len() - 900);
        }
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let up = m.stage.up;
        for r in &self.ribbons {
            // Light fades on its way up, and while a tone is held it slowly gets weaker.
            let shine = |y: f32| (0.35 + 0.65 * r.power) * smoothstep(up + 4.0, 12.0, y).powf(1.4);
            let (low, high) = (r.low, r.high.min(up));
            if high - low < 0.4 {
                continue;
            }
            // Split long ribbons, so the fade stays smooth.
            let pieces = ((high - low) / 14.0).ceil();
            for i in 0..pieces as usize {
                let (a, b) = (low + (high - low) * i as f32 / pieces, low + (high - low) * (i + 1) as f32 / pieces);
                pic.back.push(Sprite::along(Shape::Beam, [r.x, a], [r.x, b], r.wide, r.rgb, 0.0).with(shine(a), shine(b)));
            }
        }
        self.glow.fill(0.0);
        let n = self.glow.len();
        let to_row = n as f32 / m.stage.w;
        for k in &self.keys {
            let press = k.down.x.clamp(-0.12, 1.2);
            let reach = (22.0 * to_row).ceil() as isize;
            if k.light > 0.01 {
                let c = (k.x * to_row) as isize;
                for j in (c - reach).max(0)..=(c + reach).min(n as isize - 1) {
                    let d = (j as f32 + 0.5) / to_row - k.x;
                    self.glow[j as usize] += k.light * (-d * d / 90.0).exp();
                }
                pic.front.push(Sprite::glow(k.x, BACK + 2.0, 11.0, scale_rgb([1.0, 0.72, 0.34], 0.40 * k.light)));
            }
            let slot = (k.x / self.key_w) as usize;
            if k.black {
                pic.row_mut(1)[slot.min(255)] = [press, k.light, k.x, 1.0];
            } else {
                pic.row_mut(0)[slot.min(255)] = [press, k.light, 0.0, 0.0];
            }
        }
        for (cell, g) in pic.row_mut(2).iter_mut().zip(&self.glow) {
            *cell = [*g, 0.0, 0.0, 0.0];
        }
        pic.knobs[0] = [self.key_w, BACK, 0.0, 0.0];
        for d in &self.dust {
            let k = d.age / d.life;
            let glow = smoothstep(0.0, 0.08, k) * (1.0 - k);
            pic.front.push(Sprite::glow(d.x, d.y, d.size * 3.8, scale_rgb(d.rgb, glow * 0.6)));
            pic.front.push(Sprite::round(Shape::Ball, d.x, d.y, d.size * 0.6, scale_rgb([1.0, 0.94, 0.78], glow), glow * 0.5));
        }
    }
}
