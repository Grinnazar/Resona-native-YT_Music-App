//! Rolling country made of lines. Every hill is a print of its own, so trees and travellers stand
//! between them. The ground is measured in `R`, how far below the eye it lies (this is also how
//! big things are there), and `X`, how far aside in units of `R`. `dunes.frag` knows the same rules.

use std::f32::consts::TAU;

use egui::{vec2, Vec2};

use super::pen::{rgb, Land, Pen, Place, KNOBS, TALL};
use super::press::Plate;
use super::World;
use crate::progress_bar::scene::rng::{hash, lerp, mix_rgb, noise1, smoothstep, Rgb, Rng};

/// How many units of depth one `e`-fold of `R` is.
pub const SLANT: f32 = 3.1;

#[derive(Debug, Clone, Copy)]
pub struct Tone {
    pub sky: [Rgb; 2],
    pub light: Rgb,
    pub paper: [Rgb; 2],
    pub ink: [Rgb; 2],
    /// Trees: light, shade, lines.
    pub tree: [Rgb; 3],
    pub haze: Rgb,
    /// Stars, rings around the light, rays.
    pub heaven: [f32; 3],
    /// Share of the ground that is inked, and how dotted it is far away.
    pub share: f32,
    pub dots: f32,
}

impl Tone {
    pub fn mix(&self, b: &Self, k: f32) -> Self {
        let c = |a: Rgb, b: Rgb| mix_rgb(a, b, k);
        Self {
            sky: [c(self.sky[0], b.sky[0]), c(self.sky[1], b.sky[1])],
            light: c(self.light, b.light),
            paper: [c(self.paper[0], b.paper[0]), c(self.paper[1], b.paper[1])],
            ink: [c(self.ink[0], b.ink[0]), c(self.ink[1], b.ink[1])],
            tree: std::array::from_fn(|i| c(self.tree[i], b.tree[i])),
            haze: c(self.haze, b.haze),
            heaven: std::array::from_fn(|i| lerp(self.heaven[i], b.heaven[i], k)),
            share: lerp(self.share, b.share, k),
            dots: lerp(self.dots, b.dots, k),
        }
    }
}

/// Red lines on cream paper under a dusky sky.
pub const VERMILION: Tone = Tone {
    sky: [rgb(0x1b1f3d), rgb(0xe9b98f)],
    light: rgb(0xfff1cf),
    paper: [rgb(0xe9cfb0), rgb(0xe6dcc8)],
    ink: [rgb(0xc22a1a), rgb(0xc9604a)],
    tree: [rgb(0xe9e4da), rgb(0xa79f9a), rgb(0x3a2c2c)],
    haze: rgb(0xe9c9a4),
    heaven: [1.0, 0.75, 0.0],
    share: 0.60,
    dots: 0.35,
};
/// Snow in the blue hour, with one warm light.
pub const SNOW: Tone = Tone {
    sky: [rgb(0x0b1533), rgb(0x6f8fb4)],
    light: rgb(0xfff4d8),
    paper: [rgb(0xe8eef4), rgb(0xb9cbdc)],
    ink: [rgb(0x4c6f9c), rgb(0x6c8bb0)],
    tree: [rgb(0xf2f5f8), rgb(0x8ba4c0), rgb(0x1a2540)],
    haze: rgb(0x93adc9),
    heaven: [1.0, 0.55, 0.0],
    share: 0.30,
    dots: 0.20,
};
/// Gold lines on midnight.
pub const MIDNIGHT: Tone = Tone {
    sky: [rgb(0x050714), rgb(0x2a2358)],
    light: rgb(0xffe2a0),
    paper: [rgb(0x15183a), rgb(0x2b2a5c)],
    ink: [rgb(0xe8b45a), rgb(0x9a7fae)],
    tree: [rgb(0x8f86c4), rgb(0x3a3570), rgb(0x080818)],
    haze: rgb(0x3c3472),
    heaven: [1.0, 0.8, 0.0],
    share: 0.36,
    dots: 0.15,
};
/// A red land under a black sky, for storms and records.
pub const EMBER: Tone = Tone {
    sky: [rgb(0x0c0a12), rgb(0x5b1a1c)],
    light: rgb(0xffb36a),
    paper: [rgb(0xb9a593), rgb(0x9d8a80)],
    ink: [rgb(0xb81f14), rgb(0x7a2a24)],
    tree: [rgb(0x5a4440), rgb(0x2c1f22), rgb(0x120c10)],
    haze: rgb(0x7a3029),
    heaven: [0.9, 0.7, 0.35],
    share: 0.72,
    dots: 0.8,
};

#[derive(Debug, Clone, Copy)]
pub struct Hill {
    /// Height of the crest in the middle, and how far below the eye it is.
    pub base: f32,
    pub low: f32,
    pub swing: [f32; 2],
    pub freq: [f32; 2],
    pub phase: [f32; 2],
}

/// Rings in the ground around a place.
#[derive(Debug, Clone, Copy, Default)]
pub struct Whirl {
    /// The hill it is on.
    pub hill: usize,
    pub x: f32,
    pub z: f32,
    pub size: f32,
    pub spin: f32,
}

/// A shake that runs through the ground.
#[derive(Debug, Clone, Copy)]
pub struct Wave {
    pub x: f32,
    pub z: f32,
    pub age: f32,
    pub force: f32,
}

const WAVE_SPEED: f32 = 2.1;

impl Wave {
    fn radius(&self) -> f32 {
        self.age * WAVE_SPEED
    }

    fn strength(&self) -> f32 {
        self.force * (-self.age * 0.55).exp()
    }
}

/// A row of trees: how far below the eye, distance between them, size, and what grows there.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    pub hill: usize,
    pub r: f32,
    pub every: f32,
    pub size: f32,
    pub thorn: bool,
}

pub struct Hills {
    pub tone: Tone,
    pub hills: Vec<Hill>,
    pub rows: Vec<Row>,
    pub whirls: Vec<Whirl>,
    pub waves: Vec<Wave>,
    /// Middle of the view, how far we have come forwards and aside.
    pub vx: f32,
    pub way: f32,
    pub aside: f32,
    /// Lines per unit of depth.
    pub dense: f32,
    /// Light in the sky: place, size, strength.
    pub sun: [f32; 4],
    /// Path: aside, half width, bends, how clear it is.
    pub path: [f32; 4],
    pub haze: f32,
    pub seed: f32,
    /// How far the land has sunk below us.
    pub sunk: f32,
    /// Seconds since the trees woke up, for the lights in their crowns.
    pub lit: f32,
}

impl Hills {
    /// `count` hills, the horizon at height `horizon`, the nearest crest at `near`.
    pub fn new(rng: &mut Rng, w: f32, tone: Tone, count: usize, horizon: f32, near: f32) -> Self {
        let n = count.max(2) as f32 - 1.0;
        let hills = (0..count)
            .map(|i| {
                let k = i as f32 / n;
                let base = lerp(horizon, near, k.powf(1.35));
                let steep = 10.0 + 34.0 * k;
                Hill {
                    base,
                    low: 34.0 * (1.0 + 5.2 * k * k + 1.6 * k),
                    swing: [steep * rng.range(0.7, 1.2), steep * rng.range(0.25, 0.5)],
                    freq: [rng.range(0.0022, 0.0040) * (1.3 - 0.5 * k), rng.range(0.006, 0.010) * (1.3 - 0.5 * k)],
                    phase: [rng.unit() * TAU, rng.unit() * TAU],
                }
            })
            .collect();
        Self {
            tone,
            hills,
            rows: Vec::new(),
            whirls: Vec::new(),
            waves: Vec::new(),
            vx: w * 0.5,
            way: rng.range(0.0, 40.0),
            aside: rng.range(0.0, 40.0),
            dense: 7.0,
            sun: [w * rng.range(0.25, 0.75), horizon * rng.range(0.30, 0.55), 20.0, 0.6],
            path: [0.0; 4],
            haze: 0.55,
            seed: rng.unit(),
            lit: 0.0,
            sunk: 0.0,
        }
    }

    /// Trees on all hills but the nearest: denser and smaller the farther away.
    pub fn plant(&mut self, rng: &mut Rng, dense: f32, thorn: f32) {
        for (i, h) in self.hills.iter().enumerate().take(self.hills.len() - 1) {
            let next = self.hills[i + 1].low;
            let rows = 1 + usize::from(i < 3) + usize::from(i < 2);
            for k in 0..rows {
                let r = h.low + (next - h.low).max(20.0) * 0.42 * (k as f32 + 0.15) / rows as f32;
                self.rows.push(Row { hill: i, r, every: rng.range(0.8, 1.25) / dense, size: rng.range(1.45, 1.8), thorn: rng.chance(thorn) });
            }
        }
    }

    fn drift(&self, h: &Hill) -> f32 {
        self.aside * h.low
    }

    pub fn crest(&self, i: usize, x: f32) -> f32 {
        let h = &self.hills[i];
        let x = x + self.drift(h) - self.vx;
        let (a, b) = (h.freq[0], h.freq[1]);
        h.base + h.swing[0] * (x * a + h.phase[0]).sin() + h.swing[1] * (x * b + h.phase[1]).sin() + h.swing[1] * 0.32 * (x * b * 2.63 + h.phase[1] * 1.7).sin()
    }

    /// Where a place of the ground is in the picture.
    pub fn spot(&self, hill: usize, x: f32, r: f32) -> Vec2 {
        let px = self.vx + (x - self.aside) * r;
        vec2(px, self.crest(hill, px) + r - self.hills[hill].low)
    }

    /// `X` and `R` of a place in the picture.
    pub fn ground(&self, hill: usize, p: Vec2) -> (f32, f32) {
        let r = (p.y - self.crest(hill, p.x) + self.hills[hill].low).max(4.0);
        ((p.x - self.vx) / r + self.aside, r)
    }

    pub fn depth(&self, r: f32) -> f32 {
        self.way - r.max(4.0).ln() * SLANT
    }

    /// The ground shakes from here.
    pub fn shake(&mut self, x: f32, r: f32, force: f32) {
        if self.waves.len() >= 4 {
            // The weakest one makes room.
            let weak = (0..self.waves.len()).min_by(|a, b| self.waves[*a].strength().total_cmp(&self.waves[*b].strength())).unwrap_or(0);
            self.waves.remove(weak);
        }
        self.waves.push(Wave { x, z: self.depth(r), age: 0.0, force });
    }

    pub fn step(&mut self, dt: f32) {
        for w in &mut self.waves {
            w.age += dt;
        }
        self.waves.retain(|w| w.strength() > 0.02);
    }

    /// How much a wave tips what stands here; it swings back and comes to rest.
    pub fn tilt(&self, x: f32, r: f32) -> f32 {
        self.waves
            .iter()
            .map(|w| {
                let d = vec2(x - w.x, self.depth(r) - w.z);
                let late = w.age - d.length() / WAVE_SPEED;
                if late <= 0.0 { 0.0 } else { w.force * d.x.signum() * (-late * 2.6).exp() * (late * 9.0).sin() / (1.0 + 0.3 * d.length()) }
            })
            .sum::<f32>()
            .clamp(-1.0, 1.0)
    }

    pub fn sky(&self, pen: &mut Pen, w: &World) {
        let mut u = [[0.0; 4]; KNOBS];
        let t = &self.tone;
        let low = self.hills.iter().map(|h| h.base).fold(TALL, f32::min) + self.sunk;
        u[0] = [0.0, low + 90.0, 0.0, 0.0];
        u[1] = [t.sky[0][0], t.sky[0][1], t.sky[0][2], 0.0];
        u[2] = [t.sky[1][0], t.sky[1][1], t.sky[1][2], low];
        u[3] = [t.heaven[0], t.heaven[1], t.heaven[2], 0.0];
        u[4] = self.sun;
        u[4][3] *= 0.85 + 0.35 * w.level;
        u[5] = [t.light[0], t.light[1], t.light[2], 0.0];
        pen.land(Land { place: Place::Dunes, knobs: u });
    }

    pub fn hill(&self, pen: &mut Pen, i: usize) {
        let (h, t) = (&self.hills[i], &self.tone);
        let n = (self.hills.len() - 1).max(1) as f32;
        let k = i as f32 / n;
        let sway = h.swing[0] + h.swing[1] * 1.32;
        // Below the lowest place of the next two hills nothing is to be seen.
        let end = self.hills.get(i + 1).map_or(TALL, |b| b.base + b.swing[0] + b.swing[1] * 1.32 + 8.0);
        let mut u = [[0.0; 4]; KNOBS];
        let c4 = |c: Rgb, w: f32| [c[0], c[1], c[2], w];
        let zoomed = pen.eye.zoom != 1.0 || pen.eye.at != vec2(w_mid(pen), TALL * 0.5) || pen.eye.roll != 0.0;
        u[0] = if zoomed { [0.0, TALL, 1.0, t.share] } else { [h.base - sway - 2.0, end, 1.0, t.share] };
        u[1] = c4(t.paper[0], 60.0);
        u[2] = c4(t.paper[1], 330.0);
        u[3] = c4(t.ink[0], 0.0);
        u[4] = c4(t.ink[1], 0.0);
        let x = self.drift(h) - self.vx;
        u[5] = [h.base, h.swing[0], h.freq[0], h.phase[0] + x * h.freq[0]];
        // The third wave is a multiple of the second one, so its phase has to follow by hand.
        u[6] = [h.swing[1], h.freq[1], h.phase[1] + x * h.freq[1], h.low];
        u[20] = [h.swing[1] * 0.32, h.freq[1] * 2.63, h.phase[1] * 1.7 + x * h.freq[1] * 2.63, 0.0];
        u[7] = [self.vx, self.way, self.aside, self.dense];
        for (slot, w) in u[8..12].iter_mut().zip(self.whirls.iter().filter(|q| q.hill == i)) {
            *slot = [w.x, w.z, w.size, w.spin];
        }
        for (slot, w) in u[12..16].iter_mut().zip(&self.waves) {
            *slot = [w.x, w.z, w.radius(), w.strength()];
        }
        u[16] = self.path;
        u[17] = c4(t.haze, self.haze * (1.0 - k).powf(1.4));
        u[18] = [t.dots, 0.55, self.seed + i as f32 * 0.13, 0.0];
        pen.land(Land { place: Place::Dunes, knobs: u });
    }

    /// The trees of one hill, those in the back first.
    pub fn trees(&self, pen: &mut Pen, w: &World, hill: usize) {
        for (n, row) in self.rows.iter().enumerate().filter(|(_, r)| r.hill == hill) {
            let half = (w.w * 0.5 / row.r + row.size) / row.every;
            let mid = self.aside / row.every;
            let far = 1.0 - smoothstep(40.0, 260.0, row.r);
            for i in (mid - half).floor() as i32..=(mid + half).ceil() as i32 {
                let id = i.wrapping_mul(131) ^ (n as i32 * 7919 + (self.seed * 1e4) as i32);
                let h = |k: i32| hash(id.wrapping_mul(17).wrapping_add(k));
                // Groves and clearings.
                if noise1(i as f32 * row.every * 0.55 + n as f32 * 9.1 + self.seed * 50.0) + 0.45 < h(1) * 0.9 {
                    continue;
                }
                let x = (i as f32 + 0.8 * (h(2) - 0.5)) * row.every;
                let r = row.r * (1.0 + 0.10 * (h(3) - 0.5));
                let foot = self.spot(hill, x, r);
                let size = r * row.size * (0.75 + 0.5 * h(4));
                // Every tree listens to one band and stretches a little when it sounds.
                let ear = w.band(h(5));
                let tip = self.tilt(x, r) * 0.30 + 0.025 * noise1(w.t * 0.5 + x * 0.7) * (1.0 + 2.0 * w.level);
                let up = vec2(tip.sin(), -tip.cos()) * size * (1.0 + 0.07 * ear);
                let plate = if row.thorn { Plate::Thorn((h(6) * 4.0) as u8) } else { Plate::Dome((h(6) * 6.0) as u8) };
                let haze = self.haze * 0.75 * far;
                let glow = (self.lit * ear * ear).min(0.8);
                let inks = [
                    mix_rgb(mix_rgb(self.tone.tree[0], self.tone.haze, haze), self.tone.light, glow),
                    mix_rgb(self.tone.tree[1], self.tone.haze, haze),
                    mix_rgb(self.tone.tree[2], self.tone.haze, haze * 0.9),
                ];
                let wide = if h(7) < 0.5 { 1.0 } else { -1.0 } * (0.9 + 0.3 * h(8));
                pen.print(plate, foot + vec2(0.0, size * 0.015), up, wide, inks, 0.44 + 0.12 * ear + 0.10 * h(9), 1.0);
            }
        }
    }

    /// Everything; `between` is called after every hill, for what stands on it.
    pub fn draw(&self, pen: &mut Pen, w: &World, mut between: impl FnMut(&mut Pen, usize)) {
        for i in 0..self.hills.len() {
            self.hill(pen, i);
            self.trees(pen, w, i);
            between(pen, i);
        }
    }
}

fn w_mid(pen: &Pen) -> f32 {
    pen.sheet.w * 0.5
}
