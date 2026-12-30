//! The printing press: engraves trees, clouds, houses, boats and people once, when the story begins.
//! A plate has no colours, only lines, light and shade; every world prints it with its own inks.

use egui::{vec2, Vec2};

use crate::progress_bar::scene::rng::{hash, lerp, smoothstep, Rng};
use crate::tale::canvas::Grain;

pub const SIDE: usize = 2048;
const CELL: usize = 256;

/// What has been engraved, and which version of it. Any number is fine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plate {
    /// Umbrella tree with a pale crown of dots.
    Dome(u8),
    /// Thorn tree: only dots and branches.
    Thorn(u8),
    /// Giant tree of the forest wall, painted in clouds of leaves.
    Giant(u8),
    Cloud(u8),
    House(u8),
    Boat(u8),
    /// Twig full of leaves, each with its own light.
    Clump(u8),
    /// Hanging braid of leaves; its ends fit together.
    Braid(u8),
    /// People: 0-1 sit, 2-4 stand, 5 reads, 6 a couple, 7 waves.
    Folk(u8),
    Bench,
    Bike,
    Tuft(u8),
}

impl Plate {
    /// Column and row of the cell, and how many cells it is wide.
    fn slot(self) -> (usize, usize, f32) {
        let k = |n: u8, m: u8| usize::from(n % m);
        match self {
            Plate::Dome(n) => (k(n, 6), 0, 1.0),
            Plate::Tuft(n) => (6 + k(n, 2), 0, 1.0),
            Plate::Thorn(n) => (k(n, 4), 1, 1.0),
            Plate::Clump(n) => (4 + k(n, 4), 1, 1.0),
            Plate::Giant(n) => (k(n, 6), 2, 1.0),
            Plate::Bike => (6, 2, 1.0),
            Plate::Bench => (7, 2, 1.0),
            Plate::Cloud(n) => (k(n, 8) % 4 * 2, 3 + k(n, 8) / 4, 2.0),
            Plate::Boat(n) => (k(n, 2) * 2, 5, 2.0),
            Plate::Braid(n) => (4 + k(n, 4), 5, 0.5),
            Plate::Folk(n) => (k(n, 8), 6, 1.0),
            Plate::House(n) => (k(n, 8), 7, 1.0),
        }
    }

    pub fn aspect(self) -> f32 {
        self.slot().2
    }

    /// Place on the sheet of plates: corner and size, 0 to 1.
    pub fn rect(self) -> [f32; 4] {
        let (x, y, w) = self.slot();
        let cell = CELL as f32 / SIDE as f32;
        // A hair smaller, so that nothing of the neighbour shines through.
        let e = 1.0 / SIDE as f32;
        [x as f32 * cell + e, y as f32 * cell + e, w * cell - 2.0 * e, cell - 2.0 * e]
    }
}

/// All plates side by side: line, light, nothing, coverage (premultiplied).
#[derive(Debug, Default)]
pub struct Press {
    pub px: Vec<[u8; 4]>,
}

/// One plate while it is being engraved.
struct Block {
    w: i32,
    h: i32,
    /// Line, light, coverage.
    px: Vec<[f32; 3]>,
}

impl Block {
    fn new(w: i32) -> Self {
        Self { w, h: CELL as i32, px: vec![[0.0; 3]; (w * CELL as i32) as usize] }
    }

    #[inline]
    fn over(&mut self, x: i32, y: i32, line: f32, light: f32, a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.0 {
            return;
        }
        let p = &mut self.px[(y * self.w + x) as usize];
        let a = a.min(1.0);
        let all = a + p[2] * (1.0 - a);
        for (v, new) in p.iter_mut().zip([line, light]) {
            *v = (new * a + *v * (all - a)) / all.max(1e-4);
        }
        p[2] = all;
    }

    /// What reaches over the side fades out instead of being cut off.
    fn trim(&mut self) {
        for (i, p) in self.px.iter_mut().enumerate() {
            let (x, y) = (i as i32 % self.w, i as i32 / self.w);
            p[2] *= (x.min(self.w - 1 - x).min(y) as f32 / 7.0).min(1.0);
        }
    }

    fn cover(&self, x: i32, y: i32) -> f32 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { 0.0 } else { self.px[(y * self.w + x) as usize][2] }
    }

    /// Visits the pixels around a box.
    fn each(&self, lo: Vec2, hi: Vec2) -> impl Iterator<Item = (i32, i32, Vec2)> + use<> {
        let (x0, x1) = ((lo.x.floor() as i32).max(0), (hi.x.ceil() as i32).min(self.w - 1));
        let (y0, y1) = ((lo.y.floor() as i32).max(0), (hi.y.ceil() as i32).min(self.h - 1));
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| (x, y, vec2(x as f32 + 0.5, y as f32 + 0.5))))
    }

    fn limb(&mut self, a: Vec2, ra: f32, b: Vec2, rb: f32, line: f32, light: f32) {
        let r = vec2(1.0, 1.0) * (ra.max(rb) + 1.0);
        let d = b - a;
        let len = d.length_sq().max(1e-4);
        for (x, y, p) in self.each(a.min(b) - r, a.max(b) + r) {
            let t = ((p - a).dot(d) / len).clamp(0.0, 1.0);
            let off = (p - a - d * t).length() - (ra + (rb - ra) * t);
            self.over(x, y, line, light, 0.5 - off);
        }
    }

    fn line(&mut self, a: Vec2, b: Vec2, half: f32) {
        // Thinner than a pixel means paler.
        let r = half.max(0.5);
        let d = b - a;
        let len = d.length_sq().max(1e-4);
        for (x, y, p) in self.each(a.min(b) - vec2(2.0, 2.0) - vec2(r, r), a.max(b) + vec2(2.0, 2.0) + vec2(r, r)) {
            let t = ((p - a).dot(d) / len).clamp(0.0, 1.0);
            let off = (p - a - d * t).length() - r;
            self.over(x, y, 1.0, 0.0, (0.5 - off).min(1.0) * (half / r));
        }
    }

    fn dot(&mut self, at: Vec2, r: f32, line: f32, light: f32) {
        self.limb(at, r, at, r, line, light);
    }

    fn poly(&mut self, points: &[Vec2], line: f32, light: impl Fn(Vec2) -> f32) {
        let lo = points.iter().fold(vec2(f32::MAX, f32::MAX), |a, b| a.min(*b));
        let hi = points.iter().fold(vec2(f32::MIN, f32::MIN), |a, b| a.max(*b));
        let inside = |p: Vec2| {
            let mut odd = false;
            for (i, a) in points.iter().enumerate() {
                let b = points[(i + 1) % points.len()];
                if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) {
                    odd = !odd;
                }
            }
            odd
        };
        for (x, y, p) in self.each(lo, hi) {
            let n = [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)].iter().filter(|o| inside(p + vec2(o.0, o.1))).count();
            if n > 0 {
                self.over(x, y, line, light(p), n as f32 * 0.25);
            }
        }
    }

    fn outline(&mut self, points: &[Vec2], half: f32) {
        for (i, a) in points.iter().enumerate() {
            self.line(*a, points[(i + 1) % points.len()], half);
        }
    }
}

/// Grows branches; the ends of the last ones are returned.
#[allow(clippy::too_many_arguments)]
fn grow(b: &mut Block, rng: &mut Rng, from: Vec2, angle: f32, len: f32, wide: f32, left: usize, spread: f32, ends: &mut Vec<Vec2>) {
    // A branch is never straight.
    let (mut p, mut a) = (from, angle);
    for i in 0..3 {
        a += rng.signed() * 0.16;
        let q = p + vec2(a.sin(), -a.cos()) * (len / 3.0);
        let k = i as f32 / 3.0;
        b.limb(p, wide * (1.0 - 0.3 * k), q, wide * (0.9 - 0.3 * k), 1.0, 0.0);
        p = q;
    }
    if left == 0 {
        ends.push(p);
        return;
    }
    let arms = 2 + usize::from(rng.chance(0.35));
    for i in 0..arms {
        let side = if arms == 1 { 0.0 } else { i as f32 / (arms - 1) as f32 * 2.0 - 1.0 };
        let turn = side * spread * rng.range(0.7, 1.2) + rng.signed() * 0.12;
        let len = len * rng.range(0.66, 0.86);
        grow(b, rng, p, a + turn, len, (wide * 0.64).max(0.45), left - 1, spread * 0.92, ends);
    }
}

/// A lump of leaves: middle and radii.
type Lump = (Vec2, Vec2);

/// How deep a point is inside the nearest lump, and how close it is to the seam with the next one.
fn deep(lumps: &[Lump], p: Vec2) -> (f32, f32) {
    let (mut best, mut next) = (f32::MIN, f32::MIN);
    for (c, r) in lumps {
        let d = 1.0 - ((p - *c) / *r).length_sq();
        if d > best {
            next = best;
            best = d;
        } else if d > next {
            next = d;
        }
    }
    (best, best - next)
}

fn dome(n: u8, rng: &mut Rng) -> Block {
    let mut b = Block::new(256);
    let foot = vec2(128.0 + rng.signed() * 5.0, 254.0);
    let (high, wide) = (rng.range(70.0, 98.0), rng.range(92.0, 116.0));
    let mut lumps: Vec<Lump> = vec![(vec2(128.0, high + 14.0), vec2(wide * 0.88, 52.0))];
    for i in 0..9 {
        let u = (i as f32 + 0.5) / 9.0 * 2.0 - 1.0 + rng.signed() * 0.08;
        let y = high + 24.0 - 58.0 * (1.0 - u * u).max(0.0).sqrt() + rng.signed() * 6.0;
        lumps.push((vec2(128.0 + u * wide * 0.80, y + 12.0), vec2(rng.range(24.0, 36.0), rng.range(20.0, 30.0))));
    }
    let under = high + 58.0;
    let trunks = if n % 3 == 2 { 2 } else { 1 };
    for i in 0..trunks {
        let lean = if trunks == 2 { i as f32 * 0.44 - 0.22 } else { rng.signed() * 0.07 };
        grow(&mut b, rng, foot, lean, (foot.y - under) * 0.60, 3.3 - trunks as f32 * 0.5, 4, 0.40, &mut Vec::new());
    }
    for (x, y, p) in b.each(vec2(0.0, 0.0), vec2(256.0, under + 24.0)) {
        let (d, seam) = deep(&lumps, p);
        // No twig may look out above the crown.
        if d < 0.04 && p.y < under - 6.0 {
            b.px[(y * b.w + x) as usize][2] = 0.0;
        }
        // Ragged below, where the twigs come out.
        let a = smoothstep(0.0, 0.10, d) * smoothstep(under + 12.0, under - 12.0, p.y + 14.0 * hash(x / 3 * 71 + y / 2 * 131));
        let light = 0.96 - 0.30 * smoothstep(high - 20.0, under, p.y) - 0.22 * smoothstep(0.16, 0.0, seam);
        b.over(x, y, 0.0, light, a);
    }
    for _ in 0..7600 {
        let p = vec2(rng.range(4.0, 252.0), rng.range(6.0, under + 14.0));
        let (d, seam) = deep(&lumps, p);
        if d < 0.02 {
            continue;
        }
        let low = smoothstep(high - 30.0, under + 6.0, p.y);
        let dense = 0.10 + 0.50 * low * low + 0.45 * smoothstep(0.14, 0.0, seam) + 0.45 * smoothstep(0.16, 0.02, d) + 0.12 * smoothstep(90.0, 200.0, p.x);
        if rng.chance(dense * 0.8) {
            let r = rng.range(0.40, 0.85);
            b.dot(p, r, 1.0, 0.0);
        }
    }
    b
}

fn thorn(_: u8, rng: &mut Rng) -> Block {
    let mut b = Block::new(256);
    let mut ends = Vec::new();
    let foot = vec2(128.0 + rng.signed() * 10.0, 254.0);
    for i in 0..3 {
        let lean = (i as f32 - 1.0) * 0.34 + rng.signed() * 0.12;
        grow(&mut b, rng, foot + vec2((i as f32 - 1.0) * 3.0, 0.0), lean, 62.0, 3.6, 4, 0.50, &mut ends);
    }
    let top = ends.iter().fold(254.0f32, |t, e| t.min(e.y));
    for _ in 0..2600 {
        let e = ends[rng.below(ends.len())];
        let p = e + vec2(rng.normal() * 17.0, rng.normal() * 9.0 - 3.0);
        let edge = 1.0 - smoothstep(0.80, 1.0, ((p.x - 128.0) / 124.0).abs());
        if p.y > top - 26.0 && rng.chance(edge) {
            let r = rng.range(0.7, 2.1);
            b.limb(p, r, p + vec2(rng.signed() * 2.5, rng.signed() * 1.4), r * 0.7, 1.0, 0.0);
        }
    }
    b
}

/// Painted ball of leaves or vapour, lit from the upper left.
fn puff(b: &mut Block, c: Vec2, r: f32, dark: f32, bright: f32, rough: f32, salt: i32) {
    let grain = Grain::get();
    for (x, y, p) in b.each(c - vec2(r, r) * 1.15, c + vec2(r, r) * 1.15) {
        let q = (p - c) / r;
        let bump = grain.at(x * 5 + salt * 37, y * 5 + salt * 91) - 0.5;
        let d = q.length() + bump * rough;
        if d >= 1.0 {
            continue;
        }
        let z = (1.0 - d * d).sqrt();
        let l = (-0.55 * q.x - 0.66 * q.y + 0.50 * z) + (grain.at(x * 9 + salt * 13, y * 13 + salt * 7) - 0.5) * 0.9 * rough.max(0.25);
        // Brush strokes: few tones with rough borders.
        let l = ((l * 0.5 + 0.5).clamp(0.0, 1.0) * 6.0 + grain.at(x * 17, y * 3 + salt) - 0.5).round() / 6.0;
        b.over(x, y, 0.0, dark + (bright - dark) * l.clamp(0.0, 1.0), (1.0 - d) * r * 0.8);
    }
}

fn giant(_: u8, rng: &mut Rng) -> Block {
    let mut b = Block::new(256);
    for i in 0..5 {
        let x = 128.0 + (i as f32 - 2.0) * 17.0 + rng.signed() * 6.0;
        b.limb(vec2(x, 256.0), 9.0, vec2(x + rng.signed() * 14.0, 130.0), 5.0, 0.25, 0.10);
        for k in 0..7 {
            let y = 250.0 - k as f32 * 17.0;
            b.line(vec2(x - 6.0 + rng.signed() * 3.0, y), vec2(x - 5.0 + rng.signed() * 4.0, y - 22.0), 0.8);
        }
    }
    let mut balls: Vec<(Vec2, f32)> = (0..46)
        .map(|_| {
            let (a, d) = (rng.unit() * std::f32::consts::TAU, rng.unit().sqrt());
            (vec2(128.0 + a.cos() * d * 80.0, 112.0 + a.sin() * d * 70.0), rng.range(19.0, 34.0))
        })
        .collect();
    balls.sort_by(|a, b| (a.0.y - a.1 * 0.5).total_cmp(&(b.0.y - b.1 * 0.5)));
    for (i, (c, r)) in balls.iter().enumerate() {
        let salt = i as i32 + 3;
        let deep = smoothstep(20.0, 200.0, c.y);
        // Every ball stands in its own shadow.
        puff(&mut b, *c + vec2(2.5, 4.0), r * 1.06, 0.0, 0.12, 0.5, salt);
        puff(&mut b, *c, *r, 0.06, 0.92 - 0.32 * deep, 0.55, salt * 3);
        for _ in 0..5 {
            let at = *c + vec2(-0.30 + rng.signed() * 0.5, -0.34 + rng.signed() * 0.4) * *r;
            puff(&mut b, at, r * rng.range(0.22, 0.40), 0.30, 1.0 - 0.28 * deep, 0.7, salt * 7);
        }
    }
    b
}

fn cloud(n: u8, rng: &mut Rng) -> Block {
    let mut b = Block::new(512);
    let base = 224.0;
    let half = rng.range(150.0, 226.0);
    let peak = rng.signed() * 0.45;
    let tall = rng.range(120.0, 176.0) * if n % 4 == 3 { 0.6 } else { 1.0 };
    let mut balls: Vec<(Vec2, f32)> = Vec::new();
    for _ in 0..58 {
        let u = rng.signed();
        let bell = (1.0 - (u - peak).abs() / 1.25).max(0.0).powf(1.5) * (1.0 - u.powi(6));
        let r = rng.range(15.0, 40.0) * (0.65 + 0.5 * bell);
        let y = base - r * 0.55 - rng.unit().powf(0.8) * (tall * bell - r).max(0.0);
        balls.push((vec2(256.0 + u * half, y.max(r + 6.0)), r));
    }
    balls.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    for (i, (c, r)) in balls.iter().enumerate() {
        let salt = i as i32 * 5 + i32::from(n) * 77;
        let low = smoothstep(base - tall, base, c.y);
        puff(&mut b, *c + vec2(2.0, 3.0), *r, 0.10, 0.62 - 0.2 * low, 0.30, salt);
        puff(&mut b, *c, r * 0.95, 0.26 - 0.14 * low, 1.0 - 0.16 * low, 0.34, salt + 1);
        for _ in 0..3 {
            let at = *c + vec2(-0.32 + rng.signed() * 0.5, -0.36 + rng.signed() * 0.4) * *r;
            puff(&mut b, at, r * rng.range(0.24, 0.42), 0.55 - 0.2 * low, 1.0, 0.4, salt + 2);
        }
    }
    // Flat below, with a dark lip.
    for (x, y, p) in b.each(vec2(0.0, base - 16.0), vec2(512.0, 256.0)) {
        let edge = base + 3.0 * (Grain::get().at(x * 2 + i32::from(n) * 50, 9) - 0.5);
        let i = (y * b.w + x) as usize;
        b.px[i][2] *= smoothstep(edge + 1.0, edge - 1.0, p.y);
        b.px[i][1] *= 1.0 - 0.85 * smoothstep(edge - 13.0, edge, p.y);
    }
    b
}

fn house(n: u8, rng: &mut Rng) -> Block {
    let mut b = Block::new(256);
    let floors = 2 + usize::from(n % 3);
    let bays = 3 + rng.below(4);
    let half = 32.0 + bays as f32 * 12.0;
    let (low, step) = (252.0, 38.0);
    let top = low - floors as f32 * step - 10.0;
    let wall = [vec2(128.0 - half, top), vec2(128.0 + half, top), vec2(128.0 + half, low), vec2(128.0 - half, low)];
    b.poly(&wall, 0.0, |p| 0.94 - 0.22 * smoothstep(128.0 - half, 128.0 + half, p.x) - 0.10 * smoothstep(top, low, p.y));
    let ridge = top - rng.range(26.0, 46.0);
    let inset = rng.range(14.0, half * 0.5);
    let roof = [vec2(120.0 - half, top + 2.0), vec2(128.0 - half + inset, ridge), vec2(128.0 + half - inset, ridge), vec2(136.0 + half, top + 2.0)];
    b.poly(&roof, 0.0, |_| 0.0);
    for i in 0..9 {
        // Rows of tiles.
        let k = i as f32 / 9.0;
        let (y, w) = (ridge + (top - ridge) * k, half - inset + (inset + 8.0) * k);
        b.line(vec2(128.0 - w, y), vec2(128.0 + w, y), 0.35);
    }
    for i in 0..1 + rng.below(3) {
        let x = 128.0 - half * 0.5 + i as f32 * half * 0.5;
        b.poly(&[vec2(x, ridge - 16.0), vec2(x + 9.0, ridge - 16.0), vec2(x + 9.0, ridge + 12.0), vec2(x, ridge + 12.0)], 0.0, |_| 0.85);
        b.outline(&[vec2(x, ridge - 16.0), vec2(x + 9.0, ridge - 16.0), vec2(x + 9.0, ridge + 6.0), vec2(x, ridge + 6.0)], 0.6);
    }
    b.outline(&roof, 0.8);
    b.outline(&wall, 0.8);
    for f in 0..floors {
        let y = top + 10.0 + f as f32 * step;
        b.line(vec2(128.0 - half, y + step - 3.0), vec2(128.0 + half, y + step - 3.0), 0.5);
        for i in 0..bays {
            let x = 128.0 - half + (i as f32 + 0.5) * 2.0 * half / bays as f32;
            let door = f + 1 == floors && i == bays / 2;
            let (w, h) = if door { (7.0, 31.0) } else { (5.0, 21.0) };
            let win = [vec2(x - w, y + 4.0), vec2(x + w, y + 4.0), vec2(x + w, y + 4.0 + h), vec2(x - w, y + 4.0 + h)];
            b.poly(&win, 1.0, |_| 0.0);
            b.line(vec2(x - w - 2.0, y + 2.0), vec2(x + w + 2.0, y + 2.0), 0.7);
        }
    }
    b
}

/// People as they look from far away: black, with a bit of light on one side.
fn person(b: &mut Block, at: Vec2, s: f32, sits: bool, hat: bool, dress: bool, arm: f32) {
    let q = |x: f32, y: f32| at + vec2(x, -y) * s;
    let hip = if sits { 20.0 } else { 34.0 };
    if sits {
        b.limb(q(0.0, hip), 6.5 * s, q(17.0, hip - 1.0), 5.0 * s, 1.0, 0.0);
        b.limb(q(17.0, hip - 1.0), 4.4 * s, q(18.0, 1.0), 3.2 * s, 1.0, 0.0);
    } else if dress {
        b.poly(&[q(-6.0, 44.0), q(6.0, 44.0), q(13.0, 2.0), q(-13.0, 2.0)], 0.0, |p| if p.x < at.x + 2.0 { 0.95 } else { 0.55 });
        b.outline(&[q(-6.0, 44.0), q(6.0, 44.0), q(13.0, 2.0), q(-13.0, 2.0)], 1.0);
    } else {
        b.limb(q(-2.0, hip), 5.5 * s, q(-5.0, 1.0), 3.0 * s, 1.0, 0.0);
        b.limb(q(2.0, hip), 5.5 * s, q(6.0, 1.0), 3.0 * s, 1.0, 0.0);
    }
    b.limb(q(0.0, hip), 8.0 * s, q(0.5, hip + 26.0), 9.0 * s, 1.0, 0.0);
    b.limb(q(-1.0, hip + 27.0), 4.0 * s, q(1.0, hip + 36.0), 3.6 * s, 1.0, 0.0);
    b.dot(q(1.5, hip + 41.0), 6.6 * s, 1.0, 0.0);
    if hat {
        b.limb(q(-9.0, hip + 45.0), 1.6 * s, q(12.0, hip + 45.0), 1.6 * s, 1.0, 0.0);
        b.limb(q(1.5, hip + 48.0), 5.6 * s, q(1.5, hip + 53.0), 5.0 * s, 1.0, 0.0);
    }
    let hand = vec2(arm.sin(), -arm.cos()) * 24.0 * s;
    b.limb(q(4.0, hip + 24.0), 3.6 * s, q(4.0, hip + 24.0) + hand * 0.55, 3.2 * s, 1.0, 0.0);
    b.limb(q(4.0, hip + 24.0) + hand * 0.55, 3.2 * s, q(4.0, hip + 24.0) + hand + vec2(4.0, -3.0) * s, 2.4 * s, 1.0, 0.0);
}

fn boat(n: u8, rng: &mut Rng) -> Block {
    let mut b = Block::new(512);
    let keel = |u: f32| vec2(256.0 + u * 226.0, 214.0 - 46.0 * u.abs().powf(2.6) - 16.0 * u.max(0.0).powi(6));
    let mut hull: Vec<Vec2> = (0..=24).map(|i| keel(i as f32 / 12.0 - 1.0)).collect();
    hull.extend((0..=24).rev().map(|i| { let u = i as f32 / 12.0 - 1.0; keel(u * 0.985) + vec2(0.0, 25.0 * (1.0 - u * u).max(0.0).sqrt()) }));
    b.poly(&hull, 1.0, |_| 0.0);
    for i in 0..14 {
        let u = i as f32 / 7.0 - 1.0;
        let v = u + 1.0 / 7.0;
        b.limb(keel(u * 0.9) + vec2(0.0, 7.0), 1.0, keel(v * 0.9) + vec2(0.0, 7.0), 1.0, 0.0, 0.8);
    }
    // The iron at the bow.
    let bow = keel(1.0);
    b.limb(bow, 4.0, bow + vec2(10.0, -30.0), 5.5, 1.0, 0.0);
    for i in 0..5 {
        b.limb(bow + vec2(4.0, -i as f32 * 6.0), 1.4, bow + vec2(17.0, -i as f32 * 6.0 - 2.0), 1.4, 1.0, 0.0);
    }
    person(&mut b, vec2(96.0, 194.0), 1.25, false, true, false, 1.2);
    b.limb(vec2(128.0, 118.0), 2.2, vec2(30.0, 244.0), 2.8, 1.0, 0.0);
    for i in 0..1 + usize::from(n) + rng.below(2) {
        person(&mut b, vec2(214.0 + i as f32 * 52.0, 208.0), 1.0, true, rng.chance(0.4), false, 2.3);
    }
    if n % 2 == 1 {
        let c = vec2(290.0, 196.0);
        b.limb(c + vec2(-62.0, -6.0), 1.6, c + vec2(-62.0, -86.0), 1.6, 1.0, 0.0);
        b.limb(c + vec2(62.0, -6.0), 1.6, c + vec2(62.0, -86.0), 1.6, 1.0, 0.0);
        b.poly(&[c + vec2(-74.0, -82.0), c + vec2(0.0, -108.0), c + vec2(74.0, -82.0)], 0.0, |p| if (p.x / 14.0).floor() as i32 % 2 == 0 { 0.95 } else { 0.3 });
        b.outline(&[c + vec2(-74.0, -82.0), c + vec2(0.0, -108.0), c + vec2(74.0, -82.0)], 1.1);
    }
    b
}

/// A leaf with straight sides, as if cut out of paper.
fn cut_leaf(b: &mut Block, at: Vec2, angle: f32, len: f32, wide: f32, light: f32) {
    let (s, c) = angle.sin_cos();
    let q = |u: f32, v: f32| at + vec2(c * u * len - s * v * wide, s * u * len + c * v * wide);
    let edge = [q(0.0, 0.0), q(0.22, 0.42), q(0.60, 0.46), q(1.0, 0.0), q(0.62, -0.44), q(0.24, -0.46)];
    b.poly(&edge, 0.0, |p| { let d = p - at; if d.y * c - d.x * s > 0.0 { light } else { (light - 0.20).max(0.0) } });
    b.outline(&edge, 0.9);
    b.line(q(0.0, 0.0), q(0.9, 0.0), 0.45);
}

fn clump(_: u8, rng: &mut Rng) -> Block {
    let mut b = Block::new(256);
    let mut ends = Vec::new();
    for i in 0..3 {
        grow(&mut b, rng, vec2(128.0, 252.0), (i as f32 - 1.0) * 0.5, 74.0, 3.0, 3, 0.5, &mut ends);
    }
    let mut leaves: Vec<(Vec2, f32)> = Vec::new();
    while leaves.len() < 150 {
        let p = ends[rng.below(ends.len())] + vec2(rng.normal() * 24.0, rng.normal() * 22.0);
        if (p - vec2(128.0, 112.0)).length() < 100.0 {
            leaves.push((p, rng.unit()));
        }
    }
    leaves.sort_by(|a, b| b.0.y.total_cmp(&a.0.y));
    for (p, k) in leaves {
        let out = (p - vec2(128.0, 150.0)).angle() + rng.signed() * 0.9;
        let light = (0.98 - p.y / 256.0 * 0.75 + (k - 0.5) * 0.45).clamp(0.05, 1.0);
        cut_leaf(&mut b, p, out, rng.range(17.0, 27.0), rng.range(14.0, 21.0), light);
    }
    b
}

fn braid(_: u8, rng: &mut Rng) -> Block {
    let mut b = Block::new(128);
    let looks: Vec<(f32, f32, f32)> = (0..16).map(|_| (rng.signed(), rng.unit(), rng.signed())).collect();
    for i in -3..18i32 {
        let (turn, light, dy) = looks[i.rem_euclid(16) as usize];
        let y = i as f32 * 16.0 + dy * 3.0;
        for side in [-1.0f32, 1.0] {
            let from = vec2(64.0, y + side * 4.0);
            let to = from + vec2(side * (34.0 + 9.0 * turn), 44.0 + 7.0 * dy);
            let mid = from + (to - from) * 0.42 + vec2(side * 7.0, -5.0);
            let low = from + (to - from) * 0.45 + vec2(-side * 4.0, 6.0);
            let lit = if side < 0.0 { 0.72 + 0.28 * light } else { 0.42 + 0.34 * light };
            b.poly(&[from, mid, to, low], 0.0, |p| lit - 0.24 * smoothstep(from.y, to.y, p.y));
            b.line(from, mid, 0.7);
            b.line(mid, to, 0.6);
            b.line(low, to, 1.0);
            b.line(from, low, 1.0);
        }
        b.line(vec2(64.0, y), vec2(64.0, y + 17.0), 1.4);
    }
    b
}

fn folk(n: u8, _: &mut Rng) -> Block {
    let mut b = Block::new(256);
    let foot = vec2(116.0, 252.0);
    match n {
        0 => person(&mut b, foot, 2.5, true, true, false, 2.2),
        1 => person(&mut b, foot, 2.2, true, false, false, 2.0),
        2 => person(&mut b, foot, 2.5, false, true, false, 2.9),
        3 => person(&mut b, foot, 2.3, false, false, true, 2.7),
        4 => {
            person(&mut b, foot, 2.0, false, false, false, 2.8);
            person(&mut b, foot + vec2(58.0, 0.0), 1.3, false, false, true, -0.6);
        }
        5 => {
            person(&mut b, foot, 2.5, false, false, false, 1.9);
            let book = [vec2(166.0, 128.0), vec2(186.0, 118.0), vec2(192.0, 136.0), vec2(172.0, 146.0)];
            b.poly(&book, 0.0, |_| 1.0);
            b.outline(&book, 1.2);
        }
        6 => {
            person(&mut b, foot - vec2(26.0, 0.0), 2.3, false, true, false, 1.6);
            person(&mut b, foot + vec2(44.0, 0.0), 2.1, false, false, true, -1.5);
        }
        _ => person(&mut b, foot, 2.4, false, false, false, 0.3),
    }
    b
}

fn bike() -> Block {
    let mut b = Block::new(256);
    let (back, front) = (vec2(70.0, 200.0), vec2(186.0, 200.0));
    for hub in [back, front] {
        for i in 0..40 {
            let at = |k: i32| hub + Vec2::angled(k as f32 / 40.0 * std::f32::consts::TAU) * 46.0;
            b.line(at(i), at(i + 1), 2.6);
            if i % 4 == 0 {
                b.line(hub, at(i), 0.5);
            }
        }
    }
    let (seat, crank, bars) = (vec2(104.0, 132.0), vec2(122.0, 198.0), vec2(170.0, 122.0));
    for (p, q) in [(back, seat), (seat, crank), (back, crank), (crank, vec2(166.0, 140.0)), (seat, vec2(166.0, 140.0)), (bars, front), (seat, vec2(100.0, 120.0)), (bars, vec2(152.0, 112.0))] {
        b.line(p, q, 2.4);
    }
    b.limb(vec2(88.0, 118.0), 4.0, vec2(114.0, 118.0), 3.0, 1.0, 0.0);
    b
}

fn bench() -> Block {
    let mut b = Block::new(256);
    for (y, r) in [(196.0, 5.0), (168.0, 4.0), (156.0, 4.0)] {
        b.limb(vec2(12.0, y), r, vec2(244.0, y), r, 1.0, 0.0);
    }
    for x in [32.0, 128.0, 224.0] {
        b.limb(vec2(x, 196.0), 4.0, vec2(x - 5.0, 252.0), 3.4, 1.0, 0.0);
        b.limb(vec2(x + 4.0, 196.0), 3.4, vec2(x + 6.0, 148.0), 3.0, 1.0, 0.0);
    }
    b
}

fn tuft(_: u8, rng: &mut Rng) -> Block {
    let mut b = Block::new(256);
    for _ in 0..46 {
        let x = 128.0 + rng.normal() * 34.0;
        let lean = (x - 128.0) / 70.0 + rng.signed() * 0.35;
        let len = rng.range(70.0, 210.0) * (1.0 - ((x - 128.0) / 130.0).abs()).max(0.2);
        let mut p = vec2(x, 254.0);
        for i in 0..6 {
            let k = i as f32 / 6.0;
            let q = p + vec2(lean * (0.3 + k * 1.2), -1.0).normalized() * len / 6.0;
            b.limb(p, 2.4 * (1.0 - k), q, 2.4 * (0.84 - k).max(0.1), if k < 0.35 { 1.0 } else { 0.35 }, 0.4 + 0.6 * k);
            p = q;
        }
    }
    b
}

impl Press {
    pub fn new(seed: f32) -> Self {
        let mut out = Self { px: vec![[0; 4]; SIDE * SIDE] };
        type Namer = fn(u8) -> Plate;
        type Engraver = fn(u8, &mut Rng) -> Block;
        let jobs: [(u8, Namer, Engraver); 12] = [
            (6, Plate::Dome, dome),
            (4, Plate::Thorn, thorn),
            (6, Plate::Giant, giant),
            (8, Plate::Cloud, cloud),
            (8, Plate::House, house),
            (2, Plate::Boat, boat),
            (4, Plate::Clump, clump),
            (4, Plate::Braid, braid),
            (8, Plate::Folk, folk),
            (2, Plate::Tuft, tuft),
            (1, |_| Plate::Bike, |_, _| bike()),
            (1, |_| Plate::Bench, |_, _| bench()),
        ];
        // A few hands work side by side, so the story begins at once.
        let list: Vec<(Plate, u8, Engraver)> = jobs.iter().flat_map(|(n, plate, make)| (0..*n).map(move |i| (plate(i), i, *make))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let hands = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4));
        let done: Vec<(Plate, Block)> = std::thread::scope(|s| {
            let work = || {
                let mut mine = Vec::new();
                while let Some((plate, n, make)) = list.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let mut rng = Rng::new(seed, 0x9E55 + plate.slot().0 as u32 * 31 + plate.slot().1 as u32 * 977);
                    let mut block = make(*n, &mut rng);
                    if !matches!(plate, Plate::Braid(_)) {
                        block.trim();
                    }
                    mine.push((*plate, block));
                }
                mine
            };
            let hands: Vec<_> = (0..hands).map(|_| s.spawn(work)).collect();
            hands.into_iter().filter_map(|h| h.join().ok()).flatten().collect()
        });
        for (plate, block) in done {
            out.place(plate, &block);
        }
        out
    }

    fn place(&mut self, plate: Plate, b: &Block) {
        let (cx, cy, _) = plate.slot();
        for y in 0..b.h {
            for x in 0..b.w {
                let a = b.cover(x, y).clamp(0.0, 1.0);
                let p = b.px[(y * b.w + x) as usize];
                let q = |v: f32| (v.clamp(0.0, 1.0) * a * 255.0 + 0.5) as u8;
                self.px[(cy * CELL + y as usize) * SIDE + cx * CELL + x as usize] = [q(p[0]), q(p[1]), 0, (a * 255.0 + 0.5) as u8];
            }
        }
    }
}

/// Noise for the shaders, 256 pixels square and without a seam: soft clouds, the number of the
/// leaf we are on, the way to its middle and to its edge.
pub fn noise() -> Vec<[f32; 4]> {
    const N: i32 = 256;
    const CELLS: i32 = 20;
    let step = N as f32 / CELLS as f32;
    let middle = |cx: i32, cy: i32| {
        let i = cx.rem_euclid(CELLS) + cy.rem_euclid(CELLS) * CELLS;
        (vec2((cx as f32 + 0.12 + 0.76 * hash(i * 2 + 5)) * step, (cy as f32 + 0.12 + 0.76 * hash(i * 2 + 9001)) * step), hash(i + 777))
    };
    // One layer of clouds; finer steps than a byte has, because lines are drawn along its heights.
    let layer = |p: Vec2, cells: i32, salt: i32| {
        let q = p * (cells as f32 / N as f32);
        let (ix, iy) = (q.x.floor(), q.y.floor());
        let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let (tx, ty) = (s(q.x - ix), s(q.y - iy));
        let at = |dx: i32, dy: i32| hash((ix as i32 + dx).rem_euclid(cells) + (iy as i32 + dy).rem_euclid(cells) * 311 + salt * 7919);
        lerp(lerp(at(0, 0), at(1, 0), tx), lerp(at(0, 1), at(1, 1), tx), ty)
    };
    let mut out: Vec<[f32; 4]> = (0..N * N)
        .map(|i| {
            let (x, y) = (i % N, i / N);
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
            let (cx, cy) = ((p.x / step) as i32, (p.y / step) as i32);
            let (mut best, mut next, mut id) = (f32::MAX, f32::MAX, 0.0);
            for dy in -2..=2 {
                for dx in -2..=2 {
                    let (m, look) = middle(cx + dx, cy + dy);
                    let d = (m - p).length();
                    if d < best {
                        (next, best, id) = (best, d, look);
                    } else if d < next {
                        next = d;
                    }
                }
            }
            let c = layer(p, 8, 1) * 0.50 + layer(p, 16, 2) * 0.27 + layer(p, 32, 3) * 0.15 + layer(p, 64, 4) * 0.08;
            [c, id, (best / step).min(1.0), ((next - best) / step).min(1.0)]
        })
        .collect();
    let (lo, hi) = out.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
    for p in &mut out {
        p[0] = (p[0] - lo) / (hi - lo);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plate_is_engraved_in_a_place_of_its_own() {
        let press = Press::new(0.4);
        let mut plates = vec![Plate::Bench, Plate::Bike];
        for n in 0..8 {
            plates.extend([Plate::Cloud(n), Plate::House(n), Plate::Folk(n)]);
        }
        for n in 0..6 {
            plates.extend([Plate::Dome(n), Plate::Giant(n)]);
        }
        for n in 0..4 {
            plates.extend([Plate::Thorn(n), Plate::Clump(n), Plate::Braid(n)]);
        }
        plates.extend([Plate::Boat(0), Plate::Boat(1), Plate::Tuft(0), Plate::Tuft(1)]);
        let mut seen = std::collections::HashSet::new();
        for p in plates {
            assert!(seen.insert((p.slot().0, p.slot().1)), "{p:?} covers another one");
            let [u, v, w, h] = p.rect();
            assert!(u >= 0.0 && v >= 0.0 && u + w <= 1.0 && v + h <= 1.0, "{p:?}");
            let at = |k: f32| (k * SIDE as f32) as usize;
            let ink = (at(v)..at(v + h)).flat_map(|y| (at(u)..at(u + w)).map(move |x| (x, y))).filter(|(x, y)| press.px[y * SIDE + x][3] > 128).count();
            assert!(ink > 1500, "{p:?}: {ink}");
        }
        assert!(press.px.iter().all(|p| p[0] <= p[3] && p[1] <= p[3]));
    }

    #[test]
    fn leaves_in_the_noise_have_edges_and_no_seam() {
        let n = noise();
        let edge = n.iter().filter(|p| p[3] < 0.05).count();
        assert!((3000..14_000).contains(&edge), "{edge}");
        for y in 0..256 {
            let (a, b) = (n[y * 256], n[y * 256 + 255]);
            assert!((a[2] - b[2]).abs() < 0.16 && (a[0] - b[0]).abs() < 0.10);
        }
    }

    /// Writes all plates into a picture: `PLATES=out.png cargo test -p ui-app plates_to_look_at`.
    #[test]
    #[ignore = "only for looking at them"]
    fn plates_to_look_at() {
        let Ok(out) = std::env::var("PLATES") else { return };
        let press = Press::new(0.4);
        let px: Vec<u8> = press
            .px
            .iter()
            .flat_map(|p| {
                let a = u32::from(p[3]);
                let v = |lit: u32, dark: u32, bg: u32| ((u32::from(p[1]) * lit + (a - u32::from(p[1]).min(a)) * dark) * (255 - (u32::from(p[0]) * 255 / a.max(1)).min(255)) / 255 / 255 + bg * (255 - a) / 255).min(255) as u8;
                [v(236, 120, 214), v(214, 60, 196), v(170, 50, 170), 255]
            })
            .collect();
        image::save_buffer(out, &px, SIDE as u32, SIDE as u32, image::ColorType::Rgba8).unwrap();
    }
}
