//! Everything small that flies through the air for a moment: shreds of paper, sparks, snow, leaves,
//! lightning; and what people throw at each other.

use std::sync::Arc;

use egui::{Vec2, vec2};

use super::air::{Hue, Hues};
use super::film::{Air as Lit, Film, Glow, Place, Quat, Shape, Tone, V3, v3};
use super::fx::Cuts;
use super::land::{Land, Season, Site, color};
use super::paper::{Desk, Model, Paint, Stuff, hex, lay, poly, shade};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{Rgb, Rng, lerp, noise1, smoothstep};

struct Crumb {
    at: V3,
    v: V3,
    shape: Shape,
    size: f32,
    turn: [f32; 2],
    spin: [f32; 2],
    color: Rgb,
    light: f32,
    age: f32,
    life: f32,
    drag: f32,
    weight: f32,
    seed: f32,
    /// Stays where it falls.
    lands: bool,
}

/// A hot spark: a short line of light.
struct Hot {
    at: V3,
    v: V3,
    color: Rgb,
    age: f32,
    life: f32,
    weight: f32,
}

struct Ring {
    at: V3,
    r: f32,
    color: Rgb,
    age: f32,
    life: f32,
}

struct Bolt {
    way: Vec<V3>,
    wide: f32,
    color: Rgb,
    age: f32,
    life: f32,
}

/// What falls from the sky.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fall {
    #[default]
    Nothing,
    Snow,
    Leaves,
    Petals,
    Ash,
    Embers,
    Rain,
}

impl Fall {
    pub fn of(site: Site, season: Season) -> Self {
        match (site, season) {
            (Site::Cave, _) => Fall::Nothing,
            (Site::Ash, _) => Fall::Embers,
            (Site::Burnt | Site::Battlefield, s) if s != Season::Winter => Fall::Ash,
            (Site::Snow, _) | (_, Season::Winter) => Fall::Snow,
            (Site::Cliffs | Site::Summit | Site::Shore, _) => Fall::Nothing,
            (_, Season::Autumn) => Fall::Leaves,
            (_, Season::Spring) => Fall::Petals,
            _ => Fall::Nothing,
        }
    }
}

const MOST: usize = 900;

#[derive(Default)]
pub struct Sparks {
    crumbs: Vec<Crumb>,
    hot: Vec<Hot>,
    rings: Vec<Ring>,
    bolts: Vec<Bolt>,
    /// How much of the weather falls: comes and goes slowly.
    pub force: f32,
    fall: Fall,
}

fn at(p: Vec2, z: f32) -> V3 {
    v3(p.x, p.y, z)
}

impl Sparks {
    fn crumb(&mut self, c: Crumb) {
        if self.crumbs.len() < MOST {
            self.crumbs.push(c);
        }
    }

    /// Shreds of paper that burst out of something that was hit. `way`: the push of the blow.
    pub fn shreds(&mut self, rng: &mut Rng, p: Vec2, z: f32, n: usize, colors: &[Rgb], way: Vec2, force: f32) {
        for _ in 0..n {
            let a = rng.range(0.0, std::f32::consts::TAU);
            let v = way * rng.range(0.3, 1.1) + Vec2::angled(a) * force * rng.range(0.25, 1.0) + vec2(0.0, force * 0.35);
            let c = colors[rng.below(colors.len())];
            let light = rng.range(-0.15, 0.15);
            let crumb = Crumb { at: at(p + Vec2::angled(a) * 0.12, z + rng.range(0.0, 0.3)), v: v3(v.x, v.y, rng.range(-0.5, 1.4)), shape: Shape::Shred, size: rng.range(0.05, 0.15), turn: [rng.range(0.0, 6.0), rng.range(0.0, 6.0)], spin: [rng.signed() * 13.0, rng.signed() * 13.0], color: shade(c, light), light: 0.0, age: 0.0, life: rng.range(1.0, 2.6), drag: 1.9, weight: rng.range(5.0, 8.0), seed: rng.unit(), lands: true };
            self.crumb(crumb);
        }
    }

    /// Dust from the ground: low, wide, soon gone.
    pub fn dust(&mut self, rng: &mut Rng, p: Vec2, z: f32, n: usize, c: Rgb, wide: f32, up: f32) {
        for _ in 0..n {
            let s = rng.signed();
            let k = rng.range(0.0, 0.25);
            let crumb = Crumb { at: at(p + vec2(s * wide * 0.4, 0.03), z + rng.signed() * 0.3), v: v3(s * wide * rng.range(0.8, 2.4), up * rng.range(0.3, 1.0), rng.signed() * 0.6), shape: if rng.chance(0.7) { Shape::Shred } else { Shape::Dot }, size: rng.range(0.035, 0.12), turn: [rng.unit() * 6.0, rng.unit() * 6.0], spin: [rng.signed() * 7.0, rng.signed() * 7.0], color: shade(c, k), light: 0.0, age: 0.0, life: rng.range(0.35, 0.95), drag: 3.6, weight: 6.5, seed: rng.unit(), lands: true };
            self.crumb(crumb);
        }
    }

    /// Hot sparks from metal on metal, or from a fire.
    pub fn sparks(&mut self, rng: &mut Rng, p: Vec2, z: f32, n: usize, c: Rgb, way: Vec2, force: f32) {
        for _ in 0..n {
            if self.hot.len() >= 220 {
                return;
            }
            let v = way * rng.range(0.4, 1.2) + Vec2::angled(rng.range(0.0, 6.28)) * force * rng.range(0.3, 1.0);
            self.hot.push(Hot { at: at(p, z + rng.range(0.05, 0.3)), v: v3(v.x, v.y, rng.signed()), color: c, age: 0.0, life: rng.range(0.18, 0.62), weight: 9.0 });
        }
    }

    pub fn ring(&mut self, p: Vec2, z: f32, r: f32, c: Rgb, life: f32) {
        if self.rings.len() < 24 {
            self.rings.push(Ring { at: at(p, z), r, color: c, age: 0.0, life });
        }
    }

    /// Lightning from one place to another, with one or two branches.
    pub fn bolt(&mut self, rng: &mut Rng, a: V3, b: V3, wide: f32, c: Rgb) {
        if self.bolts.len() > 14 {
            return;
        }
        let way = |rng: &mut Rng, a: V3, b: V3, wild: f32| -> Vec<V3> {
            let n = 9;
            (0..=n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    let off = if i == 0 || i == n { 0.0 } else { wild };
                    a + (b - a) * t + v3(rng.signed() * off, rng.signed() * off * 0.5, 0.0)
                })
                .collect()
        };
        let wild = (b - a).len() * 0.055;
        let main = way(rng, a, b, wild);
        for _ in 0..2 {
            let i = 2 + rng.below(5);
            let from = main[i];
            let to = from + v3(rng.signed() * wild * 5.0, (b.y - a.y) * 0.25, 0.0);
            let side = way(rng, from, to, wild * 0.6);
            self.bolts.push(Bolt { way: side, wide: wide * 0.5, color: c, age: 0.0, life: 0.16 });
        }
        self.bolts.push(Bolt { way: main, wide, color: c, age: 0.0, life: 0.24 });
    }

    /// Lets something fall from the sky; `sees` is what the camera shows at the road.
    pub fn weather(&mut self, rng: &mut Rng, dt: f32, fall: Fall, sees: [f32; 4], hues: &Hues, audio: &BarAudio, wind: f32) {
        if fall != self.fall {
            self.force = (self.force - dt * 0.9).max(0.0);
            if self.force <= 0.0 {
                self.fall = fall;
            }
        } else {
            self.force = (self.force + dt * 0.5).min(1.0);
        }
        let [l, r, lo, hi] = sees;
        let (rate, shape) = match self.fall {
            Fall::Nothing => return,
            Fall::Snow => (46.0, Shape::Flake),
            Fall::Leaves => (7.0, Shape::Leaf),
            Fall::Petals => (9.0, Shape::Leaf),
            Fall::Ash => (22.0, Shape::Shred),
            Fall::Embers => (30.0, Shape::Shred),
            Fall::Rain => (150.0, Shape::Streak),
        };
        let mut much = rate * self.force * (0.5 + 0.9 * audio.loud + 0.5 * audio.bass) * dt;
        while much > 0.0 {
            if !rng.chance(much.min(1.0)) {
                much -= 1.0;
                continue;
            }
            much -= 1.0;
            let z = rng.range(-5.5, 4.0);
            let k = (16.0 - z) / 16.0;
            let x = lerp(l, r, 0.5) + (r - l) * k * rng.range(-0.55, 0.85);
            let top = lerp(lo, hi, 0.5) + (hi - lo) * 0.56 * k;
            let (v, size, light, color, life, weight) = match self.fall {
                Fall::Snow => (v3(-1.6 - 2.2 * wind, -rng.range(1.1, 2.0), 0.0), rng.range(0.05, 0.14), 0.12, [0.93, 0.96, 1.0], 7.0, 0.35),
                Fall::Leaves => (v3(-1.8 - 2.0 * wind, -rng.range(0.7, 1.2), 0.0), rng.range(0.10, 0.17), 0.0, color(hues, [Hue::Leaf0, Hue::Leaf1, Hue::Leaf2][rng.below(3)]), 8.0, 0.4),
                Fall::Petals => (v3(-1.5 - 1.6 * wind, -rng.range(0.5, 0.9), 0.0), rng.range(0.055, 0.09), 0.06, color(hues, [Hue::Leaf0, Hue::Leaf1][rng.below(2)]), 9.0, 0.25),
                Fall::Embers if rng.chance(0.55) => (v3(-0.8 - wind, rng.range(0.8, 2.6), 0.0), rng.range(0.025, 0.06), 2.4, color(hues, Hue::Fire), 3.6, -0.6),
                Fall::Rain => (v3(-2.6 - 2.4 * wind, -rng.range(12.0, 15.0), 0.0), rng.range(0.28, 0.55), 0.22, [0.66, 0.76, 0.90], 1.5, 0.0),
                _ => (v3(-0.9 - wind, -rng.range(0.4, 0.9), 0.0), rng.range(0.035, 0.09), 0.0, shade(color(hues, Hue::Stone2), rng.range(-0.5, 0.0)), 8.0, 0.2),
            };
            let from = if v.y > 0.0 { rng.range(lo, lerp(lo, hi, 0.6)) } else { rng.range(lerp(lo, hi, 0.7), top + 0.6) };
            let mut c = Crumb { at: v3(x, if self.force < 1.0 || v.y > 0.0 { from } else { top + rng.range(0.0, 0.6) }, z), v, shape, size, turn: [rng.unit() * 6.0, rng.unit() * 6.0], spin: [rng.signed() * 2.6, rng.signed() * 2.0], color, light, age: 0.0, life, drag: 0.0, weight, seed: rng.unit(), lands: false };
            if shape == Shape::Streak {
                // Rain points where it falls.
                (c.turn, c.spin) = ([v.y.atan2(v.x), 0.0], [0.0; 2]);
            }
            self.crumb(c);
        }
    }

    pub fn step(&mut self, dt: f32, land: &Land, time: f32) {
        let mut wet = Vec::new();
        for c in &mut self.crumbs {
            c.age += dt;
            if c.shape == Shape::Streak {
                c.at = c.at + c.v * dt;
                let ground = land.floor(c.at.x) + 0.02;
                if c.at.y < ground && c.at.z > -2.4 && c.at.z < 1.0 {
                    c.age = c.life;
                    if c.seed < 0.5 {
                        wet.push(v3(c.at.x, ground, c.at.z));
                    }
                }
                continue;
            }
            if c.lands {
                let slow = (-c.drag * dt).exp();
                c.v = v3(c.v.x * slow, (c.v.y - c.weight * dt) * slow, c.v.z * slow);
            } else {
                // Swings from side to side like a card that falls.
                c.v.x += (noise1(time * 0.9 + c.seed * 60.0) * 1.6 - 0.2 * (c.v.x + 1.8)) * dt * 2.0;
            }
            c.at = c.at + c.v * dt;
            let ground = land.floor(c.at.x) + 0.02;
            if c.at.y < ground && c.at.z > -2.4 && c.at.z < 1.0 {
                c.at.y = ground;
                c.v = v3(0.0, 0.0, 0.0);
                c.spin = [0.0; 2];
                c.turn[0] = 1.5;
                if !c.lands {
                    c.age = c.age.max(c.life - 0.8);
                }
            }
            c.turn[0] += c.spin[0] * dt;
            c.turn[1] += c.spin[1] * dt;
        }
        self.crumbs.retain(|c| c.age < c.life && c.at.y > land.floor(c.at.x) - 9.0);
        // Drops that burst on the road.
        for (i, at) in wet.into_iter().enumerate() {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            self.crumb(Crumb { at, v: v3(0.9 * side, 1.7, 0.0), shape: Shape::Dot, size: 0.026, turn: [0.0; 2], spin: [0.0; 2], color: [0.66, 0.76, 0.90], light: 0.22, age: 0.0, life: 0.30, drag: 0.0, weight: 9.0, seed: 0.0, lands: true });
        }
        for h in &mut self.hot {
            h.age += dt;
            h.v.y -= h.weight * dt;
            h.at = h.at + h.v * dt;
            let ground = land.floor(h.at.x);
            if h.at.y < ground {
                h.at.y = ground;
                h.v = v3(h.v.x * 0.6, h.v.y.abs() * 0.4, h.v.z);
            }
        }
        self.hot.retain(|h| h.age < h.life);
        for r in &mut self.rings {
            r.age += dt;
        }
        self.rings.retain(|r| r.age < r.life);
        for b in &mut self.bolts {
            b.age += dt;
        }
        self.bolts.retain(|b| b.age < b.life);
    }

    pub fn draw(&self, film: &mut Film, night: f32) {
        let dim = 1.0 - 0.25 * night;
        for c in &self.crumbs {
            let k = smoothstep(0.0, 0.12, c.age) * (1.0 - smoothstep(c.life - 0.35, c.life, c.age));
            film.bit(c.shape, c.at, c.size * k, c.turn, c.seed, c.color.map(|v| v * dim), c.light);
        }
        for h in &self.hot {
            let k = 1.0 - h.age / h.life;
            film.glows.push(Glow::line(Lit::Spark, h.at - h.v * 0.028, h.at + h.v * 0.008, 0.030 + 0.02 * k, h.color.map(|v| v * 2.6 * k)));
        }
        for r in &self.rings {
            let t = r.age / r.life;
            let grow = 1.0 - (1.0 - t).powi(3);
            film.glows.push(Glow::new(Lit::Ring, r.at, r.r * (0.15 + 0.95 * grow), r.color.map(|v| v * (1.0 - t).powi(2))));
        }
        for b in &self.bolts {
            let t = b.age / b.life;
            // Lightning flickers.
            let k = (1.0 - t) * if (b.age * 60.0) as i32 % 3 == 1 { 0.35 } else { 1.0 };
            for w in b.way.windows(2) {
                film.glows.push(Glow::line(Lit::Beam, w[0], w[1], b.wide, b.color.map(|v| v * 3.0 * k)));
            }
            if let Some(end) = b.way.last() {
                film.glows.push(Glow::new(Lit::Halo, *end, b.wide * 14.0, b.color.map(|v| v * 0.7 * k)));
            }
        }
    }
}

/// Things that fly at somebody.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missile {
    Fire,
    Ice,
    /// Light from the sky or from a hand: it is there at once.
    Storm,
    Arrow,
    Knife,
    Rock,
}

pub struct Shot {
    pub kind: Missile,
    pub at: Vec2,
    pub z: f32,
    pub v: Vec2,
    pub age: f32,
    /// Who threw it, and whom it shall hit.
    pub by: usize,
    pub whom: usize,
    /// Seconds until it is there.
    pub left: f32,
    /// The last spell of a fight is much larger than the others.
    pub size: f32,
}

impl Shot {
    pub fn new(kind: Missile, from: Vec2, to: Vec2, by: usize, whom: usize) -> Self {
        let pace = match kind {
            Missile::Fire => 17.0,
            Missile::Ice => 21.0,
            Missile::Storm => 400.0,
            Missile::Arrow => 27.0,
            Missile::Knife => 20.0,
            Missile::Rock => 9.0,
        };
        let long = ((to - from).length() / pace).max(0.02);
        // Heavy things fly in a bow.
        let drop = if kind == Missile::Rock { 9.0 } else { 0.0 };
        let v = (to - from) / long + vec2(0.0, 0.5 * drop * long);
        Self { kind, at: from, z: 0.12, v, age: 0.0, by, whom, left: long, size: 1.0 }
    }

    /// True when it has arrived.
    pub fn step(&mut self, rng: &mut Rng, dt: f32, sparks: &mut Sparks, hues: &Hues) -> bool {
        self.age += dt;
        self.left -= dt;
        if self.kind == Missile::Rock {
            self.v.y -= 9.0 * dt;
        }
        self.at += self.v * dt;
        let way = self.v.normalized();
        match self.kind {
            Missile::Fire => sparks.sparks(rng, self.at, self.z, 2, color(hues, Hue::Fire), -way * 2.0, 1.6),
            Missile::Ice => sparks.sparks(rng, self.at, self.z, 1, [0.45, 0.85, 1.0], -way * 2.0, 1.0),
            _ => {}
        }
        self.left <= 0.0
    }
}

/// Sheets for everything that is thrown.
pub struct Missiles {
    shard: Arc<Model>,
    knife: Arc<Model>,
    rock: Arc<Model>,
    arrow: Arc<Model>,
}

impl Missiles {
    pub fn new(rng: &mut Rng) -> Self {
        let mut d = Desk::new(0.015);
        for (i, (a, k)) in [(0.0f32, 1.0f32), (0.30, 0.62), (-0.32, 0.55)].into_iter().enumerate() {
            d.on(lay(0.0, 0.0).turn(a).size(k).z(0.05 * i as f32), |d| {
                d.lay(&poly(&[(-0.42, 0.0), (0.10, -0.12), (0.62, 0.0), (0.10, 0.12)]), 0.0, Paint::new(hex(0x8ADFFF)).glow(0.5).of(Stuff::Foil));
                d.lay(&poly(&[(-0.42, 0.0), (0.10, 0.0), (0.62, 0.0), (0.10, 0.12)]), 0.02, Paint::new(hex(0xE6FAFF)).glow(0.6));
            });
        }
        let shard = d.done();
        let mut d = Desk::new(0.010);
        d.lay(&poly(&[(-0.05, -0.05), (0.30, -0.02), (0.36, 0.0), (0.30, 0.04), (-0.05, 0.05)]), 0.0, Paint::new(hex(0xB9C2D0)).foil(0.6));
        d.lay(&poly(&[(-0.10, -0.09), (-0.04, -0.09), (-0.04, 0.09), (-0.10, 0.09)]), 0.01, Paint::new(hex(0xC9A24A)));
        d.lay(&poly(&[(-0.26, -0.03), (-0.09, -0.03), (-0.09, 0.03), (-0.26, 0.03)]), 0.0, Paint::new(hex(0x2E2622)));
        let knife = d.done();
        let mut d = Desk::new(0.018);
        for i in 0..3 {
            let k = 1.0 - 0.27 * i as f32;
            let l = super::paper::blob(rng, 0.42 * k, 0.36 * k, 7, 0.10);
            d.lay(&l, 0.06 * i as f32, Paint::new(shade(hex(0x5E5A5C), -0.1 + 0.14 * i as f32)).of(Stuff::Crumpled));
        }
        let rock = d.done();
        Self { shard, knife, rock, arrow: super::arms::arrow(&super::dress::Dress::default().dyes) }
    }

    pub fn draw(&self, film: &mut Film, cuts: &Cuts, hues: &Hues, s: &Shot, audio: &BarAudio) {
        let p = at(s.at, s.z);
        let a = s.v.y.atan2(s.v.x);
        let flat = |a: f32| Quat::about(v3(0.0, 0.0, 1.0), a);
        match s.kind {
            Missile::Fire => cuts.ball(film, hues, p, a, 0.62 * s.size, s.age, audio),
            Missile::Ice => {
                film.put(&self.shard, &Place::new(p, flat(a), 0.95 * s.size), &Tone { glow: 1.3, ..Tone::default() });
                film.glows.push(Glow::new(Lit::Halo, p, 1.1 * s.size, [0.10, 0.28, 0.40]));
            }
            Missile::Storm => {}
            Missile::Arrow => film.put(&self.arrow, &Place::new(p, flat(a), s.size.sqrt()), &Tone::default()),
            Missile::Knife => film.put(&self.knife, &Place::new(p, flat(a - s.age * 26.0), 1.25), &Tone::default()),
            Missile::Rock => film.put(&self.rock, &Place::new(p, flat(-s.age * 5.0), 1.35), &Tone::default()),
        }
    }
}
