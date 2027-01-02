//! What every carpenter, mason and smith of this land needs again and again: beams, shingles, windows,
//! lanterns, skulls. The places themselves are put together from these parts.

use std::f32::consts::{PI, TAU};

use egui::{Vec2, vec2};

use crate::progress_bar::scene::rng::{Rgb, Rng, lerp, mix_rgb, noise1};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Desk, Lay, Line, Model, Paint, Stuff, blob, curve, disc, hex, lay, poly, shade, star, strip, teeth};
use crate::tale::saga::props::ink;

pub type P = (f32, f32);

fn v(p: P) -> Vec2 {
    vec2(p.0, p.1)
}

fn light(c: Rgb) -> f32 {
    c[0] * 0.30 + c[1] * 0.59 + c[2] * 0.11
}

/// Everything a place is painted with, mixed once from the colours of its land.
pub struct Inks {
    pub season: Season,
    pub beam: Paint,
    pub plank: Paint,
    pub wall: Paint,
    pub stone: Paint,
    pub rock: Paint,
    pub roof: Paint,
    pub roof2: Paint,
    /// Inside of rooms without light.
    pub dark: Paint,
    /// Everything right in front of the viewer.
    pub front: Paint,
    pub iron: Paint,
    pub steel: Paint,
    pub gold: Paint,
    pub bone: Paint,
    pub straw: Paint,
    pub coal: Paint,
    pub glow: Paint,
    /// Hotter than a window: embers, iron in the fire.
    pub hot: Paint,
    pub cloth: [Paint; 3],
    pub leaf: [Paint; 3],
    pub turf: Paint,
    pub fir: Paint,
    pub water: Paint,
    pub foam: Paint,
    /// Only in winter.
    pub snow: Option<Paint>,
}

impl Inks {
    pub fn new(hues: &Hues, season: Season) -> Self {
        let c = |h: Hue| ink(hues, h).top;
        let pale = if light(c(Hue::Cloud)) > light(c(Hue::Cloud2)) { c(Hue::Cloud) } else { c(Hue::Cloud2) };
        let (trunk, wall, fire) = (c(Hue::Trunk), mix_rgb(c(Hue::Stone), pale, 0.55), c(Hue::Fire));
        let plank = mix_rgb(trunk, wall, 0.36);
        let iron = mix_rgb(c(Hue::Front), hex(0x4C505B), 0.60);
        let leaf = [Hue::Leaf0, Hue::Leaf1, Hue::Leaf2].map(|h| ink(hues, h));
        Self {
            season,
            beam: Paint::new(shade(trunk, -0.10)).of(Stuff::Bark),
            plank: Paint::fade(shade(plank, 0.05), shade(plank, -0.16)).of(Stuff::Bark),
            wall: Paint::fade(shade(wall, 0.08), shade(wall, -0.16)),
            stone: Paint::new(mix_rgb(c(Hue::Stone), wall, 0.25)).of(Stuff::Crumpled),
            rock: Paint::new(c(Hue::Stone2)).of(Stuff::Crumpled),
            roof: leaf[0],
            roof2: leaf[1],
            dark: Paint::new(shade(mix_rgb(c(Hue::Front), trunk, 0.35), -0.30)),
            front: ink(hues, Hue::Front),
            iron: Paint::fade(shade(iron, 0.10), shade(iron, -0.12)).foil(0.35).of(Stuff::Card),
            steel: Paint::fade(mix_rgb(iron, hex(0xDDE1E8), 0.78), mix_rgb(iron, hex(0xC9CDD6), 0.50)).foil(0.8).of(Stuff::Card),
            gold: Paint::fade(mix_rgb(fire, hex(0xF0C060), 0.62), mix_rgb(fire, hex(0xB8761C), 0.62)).foil(0.8).of(Stuff::Card),
            bone: Paint::fade(hex(0xEFE6D2), hex(0xC9BBA0)),
            straw: Paint::new(mix_rgb(leaf[2].top, hex(0xE3BE72), 0.55)).of(Stuff::Strips),
            coal: Paint::new(mix_rgb(c(Hue::Front), hex(0x17151A), 0.55)).of(Stuff::Bark),
            glow: Paint::fade(mix_rgb(fire, [1.0, 0.93, 0.70], 0.42), mix_rgb(fire, [1.0, 0.80, 0.45], 0.15)).of(Stuff::Tissue).glow(0.72),
            hot: Paint::fade(mix_rgb(fire, [1.0, 0.90, 0.55], 0.30), mix_rgb(fire, [0.9, 0.20, 0.05], 0.45)).of(Stuff::Tissue).glow(0.95),
            cloth: leaf.map(|p| p.of(Stuff::Cloth)),
            leaf: if season == Season::Summer { hues.summer().map(Paint::new) } else { leaf }.map(|p| p.of(Stuff::Rough)),
            turf: ink(hues, Hue::Turf).of(Stuff::Rough),
            fir: ink(hues, Hue::Pine0),
            water: ink(hues, Hue::Water),
            foam: Paint::new(mix_rgb(c(Hue::Water), [0.98, 0.98, 1.0], 0.78)).of(Stuff::Rough),
            snow: (season == Season::Winter).then(|| Paint::fade([0.97, 0.98, 1.0], [0.84, 0.89, 0.96]).of(Stuff::Rough)),
        }
    }

    /// Light that a lamp or a fire of this land throws around itself.
    pub fn lamp(&self, k: f32) -> Rgb {
        self.hot.top.map(|v| v * k)
    }
}

/// How a roof is covered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cover {
    /// Pointed shingles, like scales.
    Scales,
    /// Slates with gaps between them.
    Slates,
    Straw,
}

/// Pictures for signs and banners, about 1 m tall around the origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Boot,
    Sword,
    Mug,
    Hammer,
    Fish,
    Skull,
    Sun,
    Claw,
}

impl Mark {
    pub const SIGNS: [Mark; 6] = [Mark::Boot, Mark::Sword, Mark::Mug, Mark::Hammer, Mark::Fish, Mark::Skull];

    pub fn line(self) -> Line {
        match self {
            Mark::Boot => poly(&[(-0.24, 0.50), (0.14, 0.44), (0.11, 0.02), (0.46, -0.20), (0.50, -0.46), (0.02, -0.46), (0.0, -0.36), (-0.10, -0.46), (-0.28, -0.46), (-0.20, -0.02)]),
            Mark::Sword => poly(&[(0.0, -0.62), (0.09, -0.46), (0.08, 0.14), (0.30, 0.16), (0.30, 0.27), (0.07, 0.27), (0.07, 0.48), (0.13, 0.56), (0.0, 0.64), (-0.13, 0.56), (-0.07, 0.48), (-0.07, 0.27), (-0.30, 0.27), (-0.30, 0.16), (-0.08, 0.14), (-0.09, -0.46)]),
            Mark::Mug => poly(&[(-0.34, -0.44), (0.18, -0.44), (0.20, -0.26), (0.46, -0.22), (0.48, 0.20), (0.22, 0.24), (0.24, 0.32), (0.10, 0.50), (-0.02, 0.36), (-0.16, 0.54), (-0.28, 0.36), (-0.42, 0.40), (-0.38, 0.10)]),
            Mark::Hammer => poly(&[(-0.06, -0.60), (0.08, -0.60), (0.07, 0.10), (0.34, 0.08), (0.46, 0.24), (0.36, 0.46), (-0.34, 0.46), (-0.34, 0.10), (-0.07, 0.10)]),
            Mark::Fish => poly(&[(-0.56, 0.0), (-0.22, 0.20), (0.08, 0.22), (0.26, 0.05), (0.52, 0.28), (0.42, 0.0), (0.52, -0.26), (0.26, -0.05), (0.06, -0.20), (-0.24, -0.18)]),
            Mark::Skull => poly(&[(-0.16, -0.46), (-0.06, -0.36), (0.0, -0.48), (0.06, -0.36), (0.16, -0.46), (0.18, -0.14), (0.36, -0.02), (0.40, 0.26), (0.22, 0.48), (0.0, 0.54), (-0.22, 0.48), (-0.40, 0.26), (-0.36, -0.02), (-0.18, -0.14)]),
            Mark::Sun => star(0.52, 0.27, 9),
            Mark::Claw => poly(&[(-0.44, 0.40), (-0.20, 0.52), (-0.22, 0.02), (-0.06, 0.52), (0.10, 0.52), (0.04, 0.0), (0.26, 0.48), (0.42, 0.34), (0.24, -0.20), (0.04, -0.56), (-0.10, -0.30), (-0.34, -0.18)]),
        }
    }
}

/// Bends everything that was cut straight: that way a house leans over with all of its windows.
/// `fold`: the way it faces afterwards.
pub fn bent(d: Desk, fold: P, f: impl Fn(Vec2) -> Vec2) -> Model {
    let mut m = d.model();
    for c in &mut m.corners {
        let p = f(vec2(c.at[0], c.at[1]));
        (c.at[0], c.at[1]) = (p.x, p.y);
        if fold != (0.0, 0.0) {
            let n = [f32::from(c.normal[0]) / 127.0 + fold.0, f32::from(c.normal[1]) / 127.0 + fold.1, f32::from(c.normal[2]) / 127.0];
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-3);
            for (to, v) in c.normal.iter_mut().zip(n) {
                *to = (v / l * 126.0) as i8;
            }
        }
    }
    m
}

/// Somebody with a desk, the colours of the land and a hand that is never quite steady.
pub struct Cutter<'a> {
    pub d: Desk,
    pub rng: &'a mut Rng,
    pub i: &'a Inks,
}

impl<'a> Cutter<'a> {
    pub fn new(edge: f32, rng: &'a mut Rng, i: &'a Inks) -> Self {
        Self { d: Desk::new(edge), rng, i }
    }

    /// Cuts a part on a desk of its own.
    pub fn part(&mut self, f: impl FnOnce(&mut Self)) -> Desk {
        let mut own = Desk::new(self.d.edge);
        std::mem::swap(&mut self.d, &mut own);
        f(self);
        std::mem::swap(&mut self.d, &mut own);
        own
    }

    /// Cuts a part and glues it on at `l`.
    pub fn on(&mut self, l: Lay, f: impl FnOnce(&mut Self)) {
        let part = self.part(f).model();
        self.d.glue(&part, l);
    }

    /// The same for something that hangs from (0, 0): it swings in the wind, `long` metres further down the most.
    pub fn hung(&mut self, l: Lay, long: f32, f: impl FnOnce(&mut Self)) {
        // Cut upside down, because sheets only bend towards their upper end.
        let part = self.part(|c| {
            let inner = c.part(f).model();
            c.d.glue(&inner, lay(0.0, 0.0).turn(PI));
        });
        let mut m = part.model();
        for c in &mut m.corners {
            c.more[0] = ((c.at[1] / long.max(0.01)).clamp(0.0, 1.0) * 255.0) as u8;
        }
        self.d.glue(&m, Lay { turn: l.turn + PI, ..l });
    }

    pub fn cut(&mut self, p: &[P], z: f32, paint: Paint) {
        self.d.lay(&poly(p), z, paint);
    }

    pub fn slab(&mut self, x: f32, y: f32, w: f32, h: f32, z: f32, paint: Paint) {
        self.cut(&[(x - w * 0.5, y), (x + w * 0.5, y), (x + w * 0.5, y + h), (x - w * 0.5, y + h)], z, paint);
    }

    /// Any number up to `k` in both directions.
    pub fn off(&mut self, k: f32) -> f32 {
        self.rng.signed() * k
    }

    // ------------------------------------------------------------------ wood and stone

    /// A beam between two points. Nothing that was made with an axe is quite even.
    pub fn beam(&mut self, a: P, b: P, w: f32, z: f32, paint: Paint) {
        let d = v(b) - v(a);
        let n = vec2(-d.y, d.x) * (w * 0.5 / d.length().max(1e-4));
        let k: [f32; 4] = std::array::from_fn(|_| self.rng.range(0.84, 1.14));
        let line = [v(a) - n * k[0], v(b) - n * k[1], v(b) + n * k[2], v(a) + n * k[3]];
        let stuff = if paint.shine > 0.0 { paint.stuff } else if d.y.abs() > d.x.abs() { Stuff::Bark } else { Stuff::Strips };
        let paint = paint.shade(0.06 * self.rng.signed()).of(stuff);
        self.d.lay(&line, z, paint);
    }

    /// A branch or a root: a crooked strip through all points that ends `b` wide.
    pub fn limb(&mut self, way: &[P], a: f32, b: f32, z: f32, paint: Paint) {
        let l: Line = way.iter().map(|p| v(*p)).collect();
        self.d.lay(&strip(&l, a, b), z, paint);
    }

    /// Planks side by side; `low` and `top` say where each of them begins and ends, `tip` how pointed it is.
    #[allow(clippy::too_many_arguments)]
    pub fn planks(&mut self, x: [f32; 2], n: usize, z: f32, paint: Paint, tip: f32, low: impl Fn(f32) -> f32, top: impl Fn(f32) -> f32) {
        let w = (x[1] - x[0]) / n as f32;
        for k in 0..n {
            let (a, b) = (x[0] + w * (k as f32 + 0.05), x[0] + w * (k as f32 + 0.93));
            let j: [f32; 4] = std::array::from_fn(|_| self.rng.signed() * w * 0.10);
            let mut l = vec![vec2(a + j[0], low(a) + j[1]), vec2(b, low(b) - j[1]), vec2(b + j[2], top(b) + j[3])];
            if tip != 0.0 {
                let m = (a + b) * 0.5;
                l.push(vec2(m + j[1], top(m) + tip * (1.0 + j[0] / w * 3.0)));
            }
            l.push(vec2(a, top(a) - j[3]));
            let paint = paint.shade(self.rng.range(-0.16, 0.10)).of(Stuff::Bark);
            self.d.lay(&l, z + 0.006 * (k % 3) as f32, paint);
        }
    }

    /// Boards one above the other between two heights, `left` and `right` are their ends.
    #[allow(clippy::too_many_arguments)]
    pub fn boards(&mut self, y: [f32; 2], n: usize, z: f32, paint: Paint, left: impl Fn(f32) -> f32, right: impl Fn(f32) -> f32) {
        let h = (y[1] - y[0]) / n as f32;
        for k in 0..n {
            let (a, b) = (y[0] + h * (k as f32 + 0.04), y[0] + h * (k as f32 + 0.94));
            let j: [f32; 4] = std::array::from_fn(|_| self.rng.signed() * h * 0.14);
            let paint = paint.shade(self.rng.range(-0.16, 0.10)).of(Stuff::Strips);
            self.cut(&[(left(a) + j[0], a), (right(a) + j[1], a + j[2] * 0.6), (right(b) + j[3], b), (left(b) - j[0], b + j[3] * 0.6)], z + 0.008 * k as f32, paint);
        }
    }

    /// Rough stones in rows; some are missing, so that the sheet under them shows.
    #[allow(clippy::too_many_arguments)]
    pub fn masonry(&mut self, y: [f32; 2], rows: usize, size: f32, z: f32, paint: Paint, left: impl Fn(f32) -> f32, right: impl Fn(f32) -> f32) {
        let h = (y[1] - y[0]) / rows as f32;
        for r in 0..rows {
            let (a, b) = (y[0] + h * (r as f32 + 0.06), y[0] + h * (r as f32 + 0.94));
            let m = (a + b) * 0.5;
            let (mut x, end) = (left(m), right(m));
            if r % 2 == 1 {
                x -= size * 0.3;
            }
            while x < end - size * 0.12 {
                let w = size * self.rng.range(0.6, 1.45);
                let (p, q) = (x.max(left(m)) + size * 0.03, (x + w).min(end) - size * 0.03);
                x += w;
                if q - p < size * 0.16 || self.rng.chance(0.09) {
                    continue;
                }
                let mut j = |k: f32| self.rng.range(0.0, k);
                let (e, f) = (size * 0.10, h * 0.16);
                let mut l = vec![(p + j(e), a + j(f)), (q - j(e), a + j(f)), (q - j(e * 1.5), b - j(f)), (p + j(e * 1.5), b - j(f))];
                if w > size * 1.15 {
                    l.insert(2, (q, m + j(f)));
                }
                let paint = paint.shade(self.rng.range(-0.20, 0.16)).tilt(self.rng.signed() * 0.12, self.rng.signed() * 0.16);
                let up = self.rng.range(0.0, 0.03);
                self.cut(&l, z + up, paint);
            }
        }
    }

    /// Stones around an arch from angle `from` to `to`.
    pub fn arch(&mut self, at: P, r: f32, wide: f32, n: usize, turn: [f32; 2], z: f32, paint: Paint) {
        for k in 0..n {
            let a = |t: f32| Vec2::angled(lerp(turn[0], turn[1], (k as f32 + t) / n as f32));
            let (p, q) = (a(0.06), a(0.94));
            let out = r + wide * self.rng.range(0.88, 1.18);
            let l: Line = [p * r, q * r, q * out, p * out].iter().map(|x| v(at) + *x).collect();
            let paint = paint.shade(self.rng.range(-0.16, 0.14));
            self.d.lay(&l, z + self.rng.range(0.0, 0.02), paint);
        }
    }

    /// Covers a roof row by row from the eaves up; every row lies on the one below it.
    #[allow(clippy::too_many_arguments)]
    pub fn cover(&mut self, kind: Cover, y: [f32; 2], size: f32, z: f32, paint: Paint, left: impl Fn(f32) -> f32, right: impl Fn(f32) -> f32) {
        let tall = y[1] - y[0];
        let rows = (tall / (size * if kind == Cover::Straw { 2.6 } else { 1.05 })).round().max(2.0) as usize;
        let step = tall / rows as f32;
        for r in 0..rows {
            let a = y[0] + step * r as f32;
            let b = if r + 1 == rows { y[1] } else { a + step * 1.3 };
            let (xa, xb) = (left(a), right(a));
            let wide = size * [1.0, 1.25, 0.62][kind as usize];
            let n = ((xb - xa) / wide).round().max(2.0) as usize;
            let w = (xb - xa) / n as f32;
            let half = if r % 2 == 1 { 0.5 } else { 0.0 };
            let mut l = vec![vec2(xa, a)];
            let mut x = xa - w * half;
            while x < xb - w * 0.05 {
                let (p, q) = (x.max(xa), (x + w).min(xb));
                x += w;
                if q - p < w * 0.3 {
                    continue;
                }
                let drop = step * self.rng.range(0.22, 0.46);
                match kind {
                    Cover::Scales => {
                        l.push(vec2(lerp(p, q, 0.5 + 0.10 * self.rng.signed()), a - drop));
                        l.push(vec2(q, a + step * 0.10));
                    }
                    Cover::Slates => {
                        l.push(vec2(p + w * 0.07, a - drop * 0.7));
                        l.push(vec2(q - w * 0.05, a - drop * self.rng.range(0.4, 0.8)));
                        l.push(vec2(q, a + step * 0.24));
                    }
                    Cover::Straw => {
                        l.push(vec2(lerp(p, q, self.rng.range(0.3, 0.7)), a - drop * self.rng.range(0.4, 1.1)));
                        l.push(vec2(q, a + step * self.rng.range(0.02, 0.16)));
                    }
                }
            }
            l.push(vec2(xb, a));
            l.push(vec2(right(b), b));
            l.push(vec2(left(b), b));
            let own = paint.shade(if r % 2 == 0 { -0.05 } else { 0.04 } + self.rng.signed() * 0.04);
            let own = Paint { low: shade(own.low, -0.10), ..own }.tilt(self.rng.signed() * 0.06, 0.30);
            self.d.lay(&l, z + 0.024 * r as f32, if kind == Cover::Straw { own.of(Stuff::Bark) } else { own });
        }
    }

    /// Beams over a plaster wall, `bays` fields side by side. In a field whose bit is set in `open` there is a
    /// window or a door, the others get a cross or a brace.
    pub fn timbers(&mut self, x: [f32; 2], y: [f32; 2], bays: usize, open: u32, z: f32, w: f32) {
        let wood = self.i.beam;
        let at = |k: usize| lerp(x[0], x[1], k as f32 / bays as f32);
        for k in 0..bays {
            let (a, b) = (at(k), at(k + 1));
            if open >> k & 1 == 1 {
                continue;
            }
            match self.rng.below(4) {
                0 => {
                    self.beam((a, y[0]), (b, y[1]), w * 0.75, z, wood);
                    self.beam((b, y[0]), (a, y[1]), w * 0.75, z + 0.012, wood);
                }
                1 => self.beam((a, y[0]), (b, y[1]), w * 0.8, z, wood),
                2 => self.beam((b, y[0]), (a, y[1]), w * 0.8, z, wood),
                _ => {
                    let m = lerp(y[0], y[1], 0.52);
                    self.beam((a, m), (b, m), w * 0.8, z, wood);
                    self.beam((a, y[0]), ((a + b) * 0.5, m), w * 0.7, z + 0.012, wood);
                    self.beam((b, y[0]), ((a + b) * 0.5, m), w * 0.7, z + 0.018, wood);
                }
            }
        }
        for k in 0..=bays {
            let j = self.off(0.03);
            self.beam((at(k) + j, y[0]), (at(k) - j, y[1]), w, z + 0.025, wood);
        }
        for (k, h) in y.into_iter().enumerate() {
            self.beam((x[0] - 0.06, h), (x[1] + 0.06, h), w * 1.15, z + 0.035 + 0.01 * k as f32, wood);
        }
    }

    // ------------------------------------------------------------------ parts of houses

    /// A window with light behind it. `kind`: 0 plain, 1 pointed, 2 with shutters, 3 with a little roof.
    pub fn window(&mut self, x: f32, y: f32, w: f32, h: f32, z: f32, kind: usize) {
        let i = self.i;
        let tip = if kind == 1 { w * 0.9 } else { 0.0 };
        let shape = |a: f32, lo: f32, hi: f32, tip: f32| -> Line {
            if tip > 0.0 {
                poly(&[(x - a, lo), (x + a, lo), (x + a, hi), (x + a * 0.62, hi + tip * 0.62), (x, hi + tip), (x - a * 0.62, hi + tip * 0.62), (x - a, hi)])
            } else {
                poly(&[(x - a, lo), (x + a, lo), (x + a, hi), (x - a, hi)])
            }
        };
        let (a, f) = (w * 0.5, 0.07);
        let bar = (w * 0.05).max(0.022);
        if w < 0.32 {
            // Too small for a real frame, a sill, and for what lies on it.
            self.d.lay(&shape(a + f, y - f, y + h + f, tip * 1.18), z, i.beam.shade(0.10));
            self.d.lay(&shape(a, y, y + h, tip), z + 0.02, i.glow);
            self.cut(&[(x - bar, y - 0.02), (x + bar, y - 0.02), (x + bar, y + h + tip * 0.86), (x - bar, y + h + tip * 0.86)], z + 0.035, i.beam);
            return;
        }
        self.d.lay(&shape(a + 0.03, y - 0.03, y + h + 0.03, tip), z, i.glow);
        self.cut(&[(x - bar, y - 0.02), (x + bar, y - 0.02), (x + bar, y + h + tip * 0.86), (x - bar, y + h + tip * 0.86)], z + 0.025, i.beam);
        self.cut(&[(x - a - 0.02, y + h * 0.52), (x + a + 0.02, y + h * 0.55), (x + a + 0.02, y + h * 0.55 + bar * 2.0), (x - a - 0.02, y + h * 0.52 + bar * 2.0)], z + 0.032, i.beam);
        self.d.lay_open(&shape(a + f, y - f, y + h + f, tip * 1.18), &[shape(a, y, y + h, tip)], z + 0.045, i.beam.shade(0.10));
        if kind == 2 {
            for s in [-1.0f32, 1.0] {
                let (p, wide) = (x + s * (a + f + 0.02), w * 0.52);
                let droop = self.rng.range(-0.02, 0.05);
                let door = i.roof2.shade(0.05).tilt(s * 0.3, 0.0);
                self.cut(&[(p, y - 0.04), (p + s * wide, y - 0.04 - droop), (p + s * wide, y + h + 0.02 - droop), (p, y + h + 0.04)], z + 0.06, door);
                for &k in if w > 0.5 { &[0.24, 0.72][..] } else { &[0.46] } {
                    self.cut(&[(p + s * wide * 0.12, y + h * k), (p + s * wide * 0.88, y + h * k - droop), (p + s * wide * 0.88, y + h * (k + 0.07) - droop), (p + s * wide * 0.12, y + h * (k + 0.07))], z + 0.075, door.shade(-0.35));
                }
            }
        }
        if kind == 3 {
            let (l, r, up) = (x - a - 0.22, x + a + 0.22, y + h + 0.10);
            self.cut(&[(l, up - 0.06), (x, up + 0.10), (r, up - 0.06), (r - 0.04, up + 0.08), (x, up + 0.40), (l + 0.04, up + 0.08)], z + 0.09, i.roof2);
        }
        let sill = i.plank.shade(0.10);
        self.beam((x - a - 0.14, y - f - 0.02), (x + a + 0.14, y - f - 0.02), 0.075, z + 0.09, sill);
        match i.season {
            Season::Winter => self.drift(&[(x - a - 0.15, y - f), (x + a + 0.15, y - f)], 0.09, z + 0.11),
            Season::Spring | Season::Summer if self.rng.chance(0.45) => {
                let n = (w / 0.19).round().max(2.0) as usize;
                let l = teeth(&poly(&[(x + a + 0.06, y - f + 0.02), (x - a - 0.06, y - f + 0.02)]), 0.13, -0.13, 0.0, self.rng);
                self.d.lay(&l, z + 0.10, i.turf);
                for k in 0..n {
                    let at = lay(lerp(x - a, x + a, (k as f32 + 0.5) / n as f32), y - f + self.rng.range(0.06, 0.13)).turn(k as f32);
                    let l = star(0.066, 0.026, 4);
                    self.d.on(at, |d| {
                        d.lay(&l, z + 0.12, i.leaf[k % 2 * 2]);
                    });
                }
            }
            _ => {}
        }
    }

    /// A heavy door with iron bands, `pointed` or straight.
    pub fn door(&mut self, x: f32, y: f32, w: f32, h: f32, z: f32, pointed: bool) {
        let i = self.i;
        let a = w * 0.5;
        let tip = if pointed { w * 0.42 } else { 0.0 };
        let f = 0.12;
        self.cut(&[(x - a - f, y), (x + a + f, y), (x + a + f, y + h - tip + 0.02), (x, y + h + f * 1.4), (x - a - f, y + h - tip + 0.02)], z, i.beam);
        self.cut(&[(x - a, y), (x + a, y), (x + a, y + h - tip), (x, y + h), (x - a, y + h - tip)], z + 0.02, i.dark);
        let top = |px: f32| y + h - tip * ((px - x).abs() / a).min(1.0) - 0.03;
        self.planks([x - a + 0.02, x + a - 0.02], 4, z + 0.03, i.plank.shade(-0.18), 0.0, |_| y, top);
        for k in [0.20, 0.64] {
            let at = y + h * k;
            self.cut(&[(x - a + 0.02, at), (x + a * 0.55, at - 0.01), (x + a * 0.80, at + 0.035), (x + a * 0.55, at + 0.08), (x - a + 0.02, at + 0.07)], z + 0.06, i.iron);
        }
        self.ring(x + a * 0.62, y + h * 0.46, 0.055, z + 0.07, i.gold);
        self.slab(x, y - 0.10, w + 0.44, 0.13, z + 0.09, i.stone);
        if i.snow.is_some() {
            self.drift(&[(x - a - 0.22, y + 0.02), (x + a + 0.22, y + 0.02)], 0.06, z + 0.11);
        }
    }

    pub fn ring(&mut self, x: f32, y: f32, r: f32, z: f32, paint: Paint) {
        let (out, hole) = (disc(r, 8), disc(r * 0.52, 6));
        self.d.on(lay(x, y), |d| {
            d.lay_open(&out, &[hole], z, paint);
        });
    }

    /// A chimney of rough stones that grows a little crooked.
    pub fn chimney(&mut self, x: f32, y: [f32; 2], w: f32, z: f32) {
        let i = self.i;
        let a = w * 0.5;
        let lean = self.off(0.10);
        let side = |s: f32| move |h: f32| x + s * a + lean * ((h - y[0]) / (y[1] - y[0]));
        self.cut(&[(x - a, y[0]), (x + a, y[0]), (x + a + lean, y[1]), (x - a + lean, y[1])], z, i.rock.shade(-0.25));
        let rows = ((y[1] - y[0]) / 0.26).round().max(2.0) as usize;
        self.masonry(y, rows, 0.30, z + 0.03, i.stone, side(-1.06), side(1.06));
        let t = y[1];
        self.cut(&[(x - a - 0.09 + lean, t), (x + a + 0.09 + lean, t + 0.02), (x + a + 0.05 + lean, t + 0.13), (x - a - 0.06 + lean, t + 0.12)], z + 0.07, i.rock);
        self.cut(&[(x - a * 0.5 + lean, t + 0.10), (x + a * 0.5 + lean, t + 0.10), (x + a * 0.38 + lean, t + 0.34), (x - a * 0.38 + lean, t + 0.34)], z + 0.04, i.roof2.shade(-0.2));
        self.drift(&[(x - a - 0.08 + lean, t + 0.12), (x + a + 0.08 + lean, t + 0.13)], 0.12, z + 0.09);
    }

    /// The pointed end of a roof: the ends of the shingles, and boards with horns in front of them. The wall
    /// under it is `half` wide on each side and `up` high.
    pub fn verge(&mut self, x: f32, y: f32, half: f32, up: f32, z: f32) {
        let i = self.i;
        let k = up / half;
        let out = half + 0.30;
        let foot = y - 0.30 * k;
        let back = |s: f32| [(x, y + up + 0.26), (x + s * out, foot + 0.06), (x + s * (out - 0.30), foot + 0.02), (x, y + up - 0.24)];
        for s in [-1.0f32, 1.0] {
            // Teeth only on the outer side.
            let p = back(s);
            let (a, b) = (v(p[0]), v(p[1]));
            let n = ((b - a).length() / 0.28).round().max(3.0) as usize;
            let way = (b - a) / n as f32;
            let side = vec2(-way.y, way.x).normalized() * s;
            let mut l = Line::new();
            for t in 0..n {
                l.push(a + way * t as f32);
                l.push(a + way * (t as f32 + 0.85) + side * (0.09 * self.rng.range(0.7, 1.3)));
            }
            l.extend([b, v(p[2]), v(p[3])]);
            self.d.lay(&l, z, i.roof.shade(if s < 0.0 { 0.05 } else { -0.12 }).tilt(s * 0.35, 0.3));
            // The board runs past the top and ends as a horn.
            let (w, over) = (0.085, 0.36 + 0.22 * half.min(1.4));
            let dir = (a - b).normalized();
            let n = vec2(-dir.y, dir.x);
            let (foot, top) = (b - side * 0.14 + dir * 0.02, a - side * 0.14);
            let horn = top + dir * over;
            let l = vec![foot - n * w, top - n * w, top + dir * over * 0.55 - n * w * 0.7 - vec2(s * 0.03, 0.0), horn - vec2(s * 0.16, -0.02), top + dir * over * 0.50 + n * w * 0.6, top + n * w, foot + n * w, foot - dir * 0.10];
            self.d.lay(&l, z + if s < 0.0 { 0.05 } else { 0.07 }, i.plank.shade(0.06).tilt(s * 0.2, 0.2));
        }
        self.drift(&[(x - out + 0.04, foot + 0.12), (x, y + up + 0.28), (x + out - 0.04, foot + 0.12)], 0.12, z + 0.10);
    }

    // ------------------------------------------------------------------ small things

    /// Snow that lies on an edge, only in winter.
    pub fn drift(&mut self, edge: &[P], thick: f32, z: f32) {
        let Some(snow) = self.i.snow else { return };
        self.heap(edge, thick, z, snow);
    }

    /// Anything soft that lies on an edge.
    pub fn heap(&mut self, edge: &[P], thick: f32, z: f32, paint: Paint) {
        let mut edge: Line = edge.iter().map(|p| v(*p)).collect();
        if edge.first().map(|p| p.x) > edge.last().map(|p| p.x) {
            edge.reverse();
        }
        let (mut up, mut low) = (Line::new(), Line::new());
        for w in edge.windows(2) {
            let (a, b) = (w[0], w[1]);
            let n = ((b - a).length() / (thick * 1.6).max(0.28)).ceil().clamp(2.0, 14.0) as usize;
            for k in 0..n {
                let p = a + (b - a) * (k as f32 / n as f32);
                up.push(p + vec2(0.0, thick * self.rng.range(0.55, 1.15)));
                low.push(p - vec2(0.0, thick * if k % 2 == 0 { self.rng.range(0.0, 0.4) } else { self.rng.range(0.5, 1.3) }));
            }
        }
        if let (Some(a), Some(b)) = (edge.first(), edge.last()) {
            up[0] = *a + vec2(0.0, thick * 0.2);
            up.push(*b + vec2(0.0, thick * 0.1));
        }
        low.reverse();
        up.extend(low);
        self.d.lay(&up, z, paint);
    }

    /// Icicles along an edge, only in winter.
    pub fn icicles(&mut self, a: P, b: P, long: f32, z: f32) {
        let Some(snow) = self.i.snow else { return };
        let n = ((v(b) - v(a)).length() / 0.25).round().max(2.0) as usize;
        let mut l = vec![v(b), v(a)];
        for k in 0..n {
            let t = |s: f32| v(a) + (v(b) - v(a)) * ((k as f32 + s) / n as f32);
            l.push(t(0.5) - vec2(0.0, long * self.rng.range(0.2, 1.2)));
            l.push(t(0.96) - vec2(0.0, 0.04));
        }
        self.d.lay(&l, z, Paint::new(mix_rgb(snow.low, [0.62, 0.78, 0.95], 0.35)).foil(0.6));
    }

    /// Leaves that lie or hang around: green, or red and yellow in autumn.
    pub fn leaves(&mut self, at: P, w: f32, h: f32, n: usize, z: f32) {
        let i = self.i;
        for k in 0..n {
            let (x, y, s, a) = (at.0 + self.off(w), at.1 + self.off(h), self.rng.range(0.05, 0.10), self.rng.range(0.0, TAU));
            let l = poly(&[(-s, 0.0), (-s * 0.1, -s * 0.5), (s, 0.0), (-s * 0.1, s * 0.5)]);
            self.d.on(lay(x, y).turn(a), |d| {
                d.lay(&l, z + 0.01 * (k % 4) as f32, i.leaf[k % 3]);
            });
        }
    }

    pub fn lantern(&mut self, x: f32, y: f32, s: f32, z: f32) {
        let i = self.i;
        self.on(lay(x, y).size(s).z(z), |c| {
            c.cut(&[(-0.03, 0.0), (0.03, 0.0), (0.03, -0.12), (-0.03, -0.12)], 0.0, i.iron);
            c.cut(&[(-0.15, -0.20), (0.15, -0.20), (0.12, -0.62), (-0.12, -0.62)], 0.0, i.glow.glow(1.0));
            c.cut(&[(-0.22, -0.24), (0.22, -0.24), (0.07, -0.06), (-0.07, -0.06)], 0.05, i.iron);
            for s in [-0.14f32, 0.0, 0.14] {
                c.cut(&[(s - 0.018, -0.22), (s + 0.018, -0.22), (s * 0.82 + 0.018, -0.64), (s * 0.82 - 0.018, -0.64)], 0.03, i.iron);
            }
            c.cut(&[(-0.17, -0.60), (0.17, -0.60), (0.10, -0.70), (0.0, -0.80), (-0.10, -0.70)], 0.05, i.iron);
        });
    }

    /// A sign with a cut-out picture on an iron arm that reaches out to `side`.
    pub fn sign(&mut self, x: f32, y: f32, side: f32, z: f32, mark: Mark) {
        let i = self.i;
        self.on(lay(x, y).wide(side, 1.0).z(z), |c| {
            c.cut(&[(0.0, 0.0), (0.98, 0.02), (1.10, 0.10), (0.98, 0.09), (0.0, 0.08)], 0.0, i.iron);
            c.cut(&[(0.0, 0.42), (0.05, 0.46), (0.72, 0.09), (0.60, 0.08)], 0.012, i.iron);
        });
        let kind = self.rng.below(3);
        let l = match kind {
            0 => poly(&[(-0.38, -0.12), (0.38, -0.12), (0.38, -0.62), (0.0, -0.94), (-0.38, -0.62)]),
            1 => disc(0.44, 9).into_iter().map(|p| p + vec2(0.0, -0.54)).collect(),
            _ => poly(&[(-0.40, -0.18), (0.0, -0.10), (0.40, -0.18), (0.36, -0.80), (-0.36, -0.80)]),
        };
        let hole: Line = mark.line().into_iter().map(|p| p * 0.52 + vec2(0.0, if kind == 0 { -0.44 } else { -0.50 })).collect();
        self.hung(lay(x + side * 0.60, y + 0.03).z(z), 1.2, |c| {
            for s in [-0.24f32, 0.24] {
                c.cut(&[(s - 0.018, 0.0), (s + 0.018, 0.0), (s + 0.018, -0.2), (s - 0.018, -0.2)], 0.0, i.iron);
            }
            let back: Line = l.iter().map(|p| vec2(p.x * 0.90, (p.y + 0.5) * 0.90 - 0.5)).collect();
            c.d.lay(&back, 0.0, i.glow.glow(0.35));
            c.d.lay_open(&l, &[hole], 0.045, i.plank.shade(-0.25).of(Stuff::Strips));
        });
    }

    /// Cloth with a torn end that hangs from a bar; `mark` is glued on it.
    #[allow(clippy::too_many_arguments)]
    pub fn banner(&mut self, x: f32, y: f32, w: f32, h: f32, z: f32, cloth: Paint, mark: Option<Mark>) {
        let i = self.i;
        let mut l = vec![vec2(-w * 0.5, 0.0), vec2(-w * 0.47, -h * 0.5), vec2(-w * 0.52, -h * self.rng.range(0.80, 0.95))];
        let n = 4 + self.rng.below(2);
        for k in 0..n {
            let t = |s: f32| lerp(-w * 0.5, w * 0.5, (k as f32 + s) / n as f32);
            l.push(vec2(t(0.45), -h * self.rng.range(0.86, 1.12)));
            l.push(vec2(t(0.80), -h * self.rng.range(0.62, 0.86)));
        }
        l.extend([vec2(w * 0.50, -h * self.rng.range(0.88, 1.02)), vec2(w * 0.46, -h * 0.45), vec2(w * 0.5, 0.0)]);
        let at = self.rng.range(-0.2, 0.2) * w;
        let hole = poly(&[(at - w * 0.05, -h * 0.72), (at + w * 0.04, -h * 0.60), (at + w * 0.06, -h * 0.74), (at, -h * 0.80)]);
        self.hung(lay(x, y).z(z), h, |c| {
            c.d.lay_open(&l, &[hole], 0.0, Paint { low: shade(cloth.low, -0.28), ..cloth }.of(Stuff::Cloth));
            c.cut(&[(-w * 0.30, -0.01), (-w * 0.16, -0.01), (-w * 0.20, -h * 0.55), (-w * 0.25, -h * 0.55)], 0.012, cloth.shade(-0.18).of(Stuff::Cloth));
            if let Some(m) = mark {
                let k = w * 0.62;
                let m: Line = m.line().into_iter().map(|p| p * k + vec2(0.0, -h * 0.36)).collect();
                c.d.lay(&m, 0.035, i.bone);
            }
        });
        self.beam((x - w * 0.60, y + 0.02), (x + w * 0.60, y + 0.02), 0.06, z + 0.045, i.beam);
    }

    /// A torn flag that flies from a pole to the right.
    pub fn flag(&mut self, x: f32, y: f32, long: f32, h: f32, z: f32, cloth: Paint) {
        let j: [f32; 6] = std::array::from_fn(|_| self.rng.signed() * h * 0.12);
        let l = [
            (0.0, 0.0), (long * 0.30, -h * 0.10 + j[0]), (long * 0.62, h * 0.02 + j[1]), (long, -h * 0.20 + j[2]), (long * 0.80, -h * 0.42), (long * 0.96, -h * 0.66 + j[3]),
            (long * 0.70, -h * 0.70), (long * 0.78, -h * 0.98 + j[4]), (long * 0.42, -h * 0.84), (long * 0.30, -h * 1.06 + j[5]), (0.0, -h * 0.92),
        ];
        let fold = [(long * 0.30, -h * 0.10 + j[0]), (long * 0.46, -h * 0.03), (long * 0.50, -h * 0.80), (long * 0.38, -h * 0.90)];
        let mut part = self.part(|c| {
            c.cut(&l, 0.0, cloth.of(Stuff::Cloth));
            c.cut(&fold, 0.015, cloth.shade(-0.22).of(Stuff::Cloth));
        }).model();
        for c in &mut part.corners {
            c.more[0] = ((c.at[0] / long).clamp(0.0, 1.0) * 255.0) as u8;
        }
        self.d.glue(&part, lay(x, y).z(z));
    }

    pub fn rope(&mut self, a: P, b: P, sag: f32, w: f32, z: f32, paint: Paint) {
        let l: Line = (0..=6).map(|k| k as f32 / 6.0).map(|t| v(a) + (v(b) - v(a)) * t - vec2(0.0, sag * 4.0 * t * (1.0 - t))).collect();
        self.d.lay(&strip(&l, w, w), z, paint);
    }

    /// A chain with links as large as `size`.
    pub fn chain(&mut self, a: P, b: P, sag: f32, size: f32, z: f32) {
        let i = self.i;
        let at = |t: f32| v(a) + (v(b) - v(a)) * t - vec2(0.0, sag * 4.0 * t * (1.0 - t));
        let n = ((v(b) - v(a)).length() * (1.0 + 2.0 * sag * sag) / (size * 0.72)).round().max(2.0) as usize;
        for k in 0..n {
            let (p, q) = (at(k as f32 / n as f32), at((k + 1) as f32 / n as f32));
            let (m, d) = ((p + q) * 0.5, q - p);
            let (s, w) = (size * 0.5, size * 0.30);
            self.d.on(lay(m.x, m.y).turn(d.y.atan2(d.x)), |d| {
                if k % 2 == 0 {
                    d.lay_open(&poly(&[(-s, 0.0), (-s * 0.6, -w), (s * 0.6, -w), (s, 0.0), (s * 0.6, w), (-s * 0.6, w)]), &[poly(&[(-s * 0.55, 0.0), (0.0, -w * 0.45), (s * 0.55, 0.0), (0.0, w * 0.45)])], z, i.iron);
                } else {
                    d.lay(&poly(&[(-s, -w * 0.3), (s, -w * 0.3), (s, w * 0.3), (-s, w * 0.3)]), z + 0.02, i.iron.shade(0.15));
                }
            });
        }
    }

    pub fn barrel(&mut self, x: f32, y: f32, w: f32, h: f32, z: f32) {
        let i = self.i;
        let a = w * 0.5;
        let wood = i.plank.shade(self.rng.range(-0.15, 0.05));
        self.cut(&[(x - a * 0.80, y), (x + a * 0.80, y), (x + a, y + h * 0.32), (x + a, y + h * 0.68), (x + a * 0.80, y + h), (x - a * 0.80, y + h), (x - a, y + h * 0.68), (x - a, y + h * 0.32)], z, wood.shade(-0.30));
        for (k, s) in [-0.66f32, -0.22, 0.22, 0.66].into_iter().enumerate() {
            let (b, w) = (x + s * a * 0.80, a * 0.17);
            let m = x + s * a;
            self.cut(&[(b - w, y + 0.01), (b + w, y + 0.01), (m + w * 1.2, y + h * 0.5), (b + w, y + h - 0.01), (b - w, y + h - 0.01), (m - w * 1.2, y + h * 0.5)], z + 0.022, wood.shade([0.10, 0.02, -0.06, -0.16][k]));
        }
        for k in [0.16, 0.74] {
            let e = a * (0.90 + 0.02);
            self.cut(&[(x - e, y + h * k), (x + e, y + h * k), (x + e * 1.03, y + h * (k + 0.10)), (x - e * 1.03, y + h * (k + 0.10))], z + 0.045, i.iron);
        }
        self.cut(&[(x - a * 0.78, y + h), (x + a * 0.78, y + h), (x + a * 0.60, y + h * 1.07), (x - a * 0.60, y + h * 1.07)], z - 0.01, i.dark.shade(0.12));
        self.drift(&[(x - a * 0.8, y + h), (x + a * 0.8, y + h)], 0.10, z + 0.06);
    }

    pub fn crate_(&mut self, x: f32, y: f32, w: f32, h: f32, z: f32) {
        let i = self.i;
        let a = w * 0.5;
        self.slab(x, y, w, h, z, i.dark);
        let n = (h / 0.17).round().max(2.0) as usize;
        self.boards([y, y + h], n, z + 0.015, i.plank, |_| x - a, |_| x + a);
        let wood = i.plank.shade(-0.18);
        self.beam((x - a * 0.86, y + 0.04), (x + a * 0.86, y + h - 0.04), 0.09, z + 0.045, wood);
        for s in [-1.0f32, 1.0] {
            self.beam((x + s * (a - 0.03), y - 0.01), (x + s * (a - 0.03), y + h + 0.01), 0.09, z + 0.06, wood);
        }
    }

    /// A sack with a tied neck.
    pub fn sack(&mut self, x: f32, y: f32, w: f32, h: f32, z: f32) {
        let i = self.i;
        let a = w * 0.5;
        let cloth = Paint::fade(mix_rgb(i.wall.top, i.straw.top, 0.45), mix_rgb(i.wall.low, i.plank.low, 0.5)).of(Stuff::Cloth);
        let t = self.off(0.12) * w;
        self.cut(&[(x - a, y), (x + a, y), (x + a * 1.06, y + h * 0.30), (x + a * 0.72, y + h * 0.66), (x + a * 0.22 + t, y + h * 0.80), (x + a * 0.44 + t, y + h * 1.02), (x + t, y + h * 0.95), (x - a * 0.40 + t, y + h * 1.04), (x - a * 0.20 + t, y + h * 0.80), (x - a * 0.76, y + h * 0.62), (x - a * 1.06, y + h * 0.26)], z, cloth);
        self.cut(&[(x + a * 0.10 + t, y + h * 0.78), (x + a * 0.40, y + h * 0.10), (x + a * 0.86, y + h * 0.10), (x + a * 0.86, y + h * 0.32)], z + 0.012, cloth.shade(-0.16));
        self.cut(&[(x - a * 0.28 + t, y + h * 0.75), (x + a * 0.28 + t, y + h * 0.75), (x + a * 0.26 + t, y + h * 0.82), (x - a * 0.26 + t, y + h * 0.82)], z + 0.03, i.beam);
    }

    pub fn wheel(&mut self, at: Lay, r: f32) {
        let i = self.i;
        let turn = self.rng.range(0.0, 1.0);
        self.on(at.turn(at.turn + turn), |c| {
            for k in 0..4 {
                let a = Vec2::angled(k as f32 * PI / 4.0) * (r * 0.90);
                c.beam((-a.x, -a.y), (a.x, a.y), r * 0.12, 0.004 * k as f32, i.plank.shade(-0.05));
            }
            c.d.lay_open(&disc(r, 14), &[disc(r * 0.82, 14)], 0.035, i.beam.shade(0.10));
            c.d.lay_open(&disc(r * 1.05, 14), &[disc(r * 0.95, 14)], 0.05, i.iron);
            c.d.lay(&disc(r * 0.24, 8), 0.055, i.beam);
            c.d.lay(&disc(r * 0.11, 6), 0.08, i.iron);
        });
    }

    /// The end of a log that was cut.
    pub fn log(&mut self, x: f32, y: f32, r: f32, z: f32) {
        let i = self.i;
        let (bark, wood) = (i.beam.shade(self.rng.range(0.0, 0.14)), i.straw.shade(self.rng.range(-0.22, 0.0)));
        let (a, b) = (blob(self.rng, r, r, 8, 0.05), blob(self.rng, r * 0.76, r * 0.76, 6, 0.06));
        let turn = self.rng.range(0.0, TAU);
        self.d.on(lay(x, y), |d| {
            d.lay(&a, z, bark);
            d.lay(&b, z + 0.022, wood.of(Stuff::Card));
        });
        self.d.on(lay(x, y).turn(turn), |d| {
            d.lay(&poly(&[(-r * 0.08, -r * 0.06), (r * 0.66, 0.0), (-r * 0.08, r * 0.08)]), z + 0.035, wood.shade(-0.35));
        });
    }

    /// Fire wood, stacked in rows that grow shorter.
    pub fn stack(&mut self, x: f32, y: f32, n: usize, rows: usize, r: f32, z: f32) {
        for k in 0..rows {
            let count = n.saturating_sub(k);
            for m in 0..count {
                let px = x + (m as f32 - (count as f32 - 1.0) * 0.5) * r * 2.02;
                let size = r * self.rng.range(0.92, 1.04);
                self.log(px, y + r + k as f32 * r * 1.76, size, z - 0.012 * k as f32 + 0.006 * (m % 2) as f32);
            }
        }
        let half = (n.saturating_sub(rows) as f32 + 0.8) * r;
        let top = y + r * 2.0 + (rows as f32 - 1.0) * r * 1.76;
        self.drift(&[(x - half - r, top - r), (x - half * 0.6, top), (x + half * 0.6, top), (x + half + r, top - r)], 0.10, z + 0.06);
    }

    /// A fence of split wood between two heights of the ground.
    pub fn fence(&mut self, x: [f32; 2], h: f32, z: f32, paint: Paint) {
        let n = ((x[1] - x[0]) / 0.26).round().max(2.0) as usize;
        for k in [0.30, 0.68] {
            let (a, b) = (self.off(0.05), self.off(0.05));
            self.beam((x[0] - 0.10, h * k + a), (x[1] + 0.10, h * k + b), 0.08, z, paint.shade(-0.12));
        }
        for k in 0..n {
            let at = lerp(x[0], x[1], (k as f32 + 0.5) / n as f32);
            let (w, t, lean) = (0.075 * self.rng.range(0.8, 1.25), h * self.rng.range(0.80, 1.10), self.off(0.06));
            let paint = paint.shade(self.rng.range(-0.12, 0.10)).of(Stuff::Bark);
            self.cut(&[(at - w, -0.5), (at + w, -0.5), (at + w + lean, t - 0.13), (at + lean, t), (at - w + lean, t - 0.13)], z + 0.03, paint);
            if self.i.snow.is_some() {
                self.drift(&[(at - w + lean, t - 0.05), (at + w + lean, t - 0.05)], 0.05, z + 0.045);
            }
        }
    }

    /// A crow that sits at (x, y) and looks to `side`.
    pub fn crow(&mut self, x: f32, y: f32, s: f32, side: f32, z: f32, paint: Paint) {
        let i = self.i;
        self.on(lay(x, y).wide(s * side, s).z(z), |c| {
            for k in [-0.04f32, 0.08] {
                c.cut(&[(k - 0.018, -0.02), (k + 0.018, -0.02), (k + 0.03, 0.16), (k - 0.01, 0.16)], -0.01, paint);
            }
            c.cut(&[(0.64, 0.46), (0.42, 0.56), (0.30, 0.64), (0.16, 0.58), (0.04, 0.44), (-0.26, 0.28), (-0.62, 0.02), (-0.56, -0.06), (-0.66, -0.16), (-0.40, -0.08), (-0.14, 0.08), (0.10, 0.10), (0.28, 0.24), (0.36, 0.42)], 0.0, paint);
            c.cut(&[(0.16, 0.42), (0.20, 0.24), (0.02, 0.12), (-0.20, 0.08), (-0.16, 0.02), (-0.44, -0.04), (-0.30, 0.16)], 0.025, paint.shade(0.10));
            c.cut(&[(0.24, 0.52), (0.33, 0.49), (0.31, 0.54)], 0.02, i.hot.glow(1.0));
        });
    }

    /// A skull with empty eyes; `fire` burns inside.
    pub fn skull(&mut self, at: Lay, fire: bool) {
        let i = self.i;
        let hole = if fire { i.hot } else { i.dark };
        self.on(at, |c| {
            c.cut(&[(-0.17, -0.40), (0.17, -0.40), (0.21, -0.16), (0.39, -0.02), (0.42, 0.24), (0.25, 0.47), (0.0, 0.54), (-0.25, 0.47), (-0.42, 0.24), (-0.39, -0.02), (-0.21, -0.16)], 0.0, i.bone);
            for s in [-1.0f32, 1.0] {
                c.cut(&[(s * 0.07, 0.02), (s * 0.13, -0.08), (s * 0.30, -0.02), (s * 0.31, 0.16), (s * 0.20, 0.19)], 0.02, hole);
                c.cut(&[(s * 0.07 - 0.012, -0.40), (s * 0.07 + 0.012, -0.40), (s * 0.07 + 0.012, -0.24), (s * 0.07 - 0.012, -0.24)], 0.02, i.dark);
                c.cut(&[(s * 0.03, 0.17), (s * 0.34, 0.27), (s * 0.40, 0.18), (s * 0.31, 0.19)], 0.035, i.bone.shade(-0.18));
            }
            c.cut(&[(-0.055, -0.14), (0.055, -0.14), (0.0, 0.0)], 0.02, i.dark);
        });
    }

    /// Antlers that grow to both sides from (0, 0).
    pub fn antlers(&mut self, at: Lay, points: usize) {
        let i = self.i;
        self.on(at, |c| {
            for s in [-1.0f32, 1.0] {
                let way = curve(&[vec2(s * 0.05, 0.0), vec2(s * 0.36, 0.14), vec2(s * 0.58, 0.46), vec2(s * 0.52, 0.86)], 3);
                c.d.lay(&strip(&way, 0.10, 0.02), 0.0, i.bone);
                for k in 0..points {
                    let t = (k as f32 + 1.0) / (points as f32 + 1.0);
                    let p = way[((way.len() - 1) as f32 * t) as usize];
                    let (l, lean) = (0.42 * (1.15 - 0.5 * t), s * lerp(-0.10, 0.22, t));
                    c.cut(&[(p.x - 0.04, p.y), (p.x + 0.04, p.y), (p.x + lean, p.y + l)], 0.012, i.bone.shade(-0.06));
                }
            }
        });
    }
}

/// A line that waves by itself, for hills, water and cloth.
pub fn wavy(x: [f32; 2], y: f32, n: usize, deep: f32, salt: f32) -> Vec<P> {
    (0..=n).map(|k| lerp(x[0], x[1], k as f32 / n as f32)).map(|x| (x, y + deep * noise1(x * 0.9 + salt))).collect()
}
