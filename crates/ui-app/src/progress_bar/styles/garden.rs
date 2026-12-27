//! 01 · Calm: a garden that really grows. Every plant is a springy stalk in moving air; the music
//! opens the blossoms and sends gusts through the leaves.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::progress_bar::scene::rng::{curl, ease, lerp, mix_rgb, noise1, scale_rgb, smoothstep, Rgb, Rng, Spring};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::stalk::{along, Stalk, Wind, JOINTS};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage};

/// Top of the moss.
const GROUND: f32 = -2.0;
const BLOSSOMS: [Rgb; 6] = [
    [0.80, 0.66, 1.00], // lilac
    [1.00, 0.97, 0.92], // white
    [1.00, 0.70, 0.62], // peach
    [0.56, 0.74, 1.00], // sky
    [1.00, 0.84, 0.46], // butter
    [1.00, 0.60, 0.80], // rose
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Grass,
    Fern,
    Daisy,
    Tulip,
    Lavender,
    Mushroom,
    Ivy,
}

struct Plant {
    kind: Kind,
    stalk: Stalk,
    /// 0 is a bud in the ground, 1 fully grown.
    grown: Spring,
    /// How far the blossom has opened.
    open: Spring,
    /// Random but constant.
    look: f32,
    tint: Rgb,
    front: bool,
}

struct Pollen {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    size: f32,
    rgb: Rgb,
}

struct Dew {
    x: f32,
    y: f32,
    vy: f32,
}

/// Ring on the stream where a drop fell in.
struct Ripple {
    x: f32,
    age: f32,
}

struct Butterfly {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    /// Plant it is heading for or sitting on.
    goal: usize,
    sits: f32,
    wing: f32,
    look: f32,
    rgb: Rgb,
}

pub struct Garden {
    plants: Vec<Plant>,
    flowers: Vec<usize>,
    pollen: Vec<Pollen>,
    dew: Vec<Dew>,
    ripples: Vec<Ripple>,
    butterflies: Vec<Butterfly>,
    wind: Wind,
    shimmer: f32,
    rng: Rng,
}

impl Garden {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let mut rng = Rng::new(seed, 21);
        let mut plants = Vec::new();
        let mut x = -5.0;
        while x < stage.w + 4.0 {
            // Lush places and clearings.
            let lush = 0.5 + 0.5 * noise1(x * 0.021 + seed * 900.0);
            x += rng.range(2.6, 6.4) * lerp(1.35, 0.8, lush);
            plants.push(Self::sprout(x, lush, &mut rng));
        }
        // Small ones in front, so nothing tall hides them.
        plants.sort_by(|a, b| a.front.cmp(&b.front).then(b.stalk.length.total_cmp(&a.stalk.length)));
        for p in &mut plants {
            p.grown.x = Self::growth(p, head);
        }
        let flowers: Vec<usize> = (0..plants.len()).filter(|&i| matches!(plants[i].kind, Kind::Daisy | Kind::Tulip | Kind::Lavender)).collect();
        let butterflies = (0..(stage.w / 300.0).ceil() as usize).map(|i| {
            let x = rng.unit() * head.max(20.0);
            Butterfly {
                x, y: rng.range(18.0, 40.0), vx: 0.0, vy: 0.0, goal: usize::MAX, sits: 0.0, wing: rng.unit() * TAU, look: rng.unit(),
                rgb: if i % 2 == 0 { [0.62, 0.80, 1.0] } else { [1.0, 0.78, 0.42] },
            }
        }).collect();
        Self { plants, flowers, pollen: Vec::new(), dew: Vec::new(), ripples: Vec::new(), butterflies, wind: Wind::default(), shimmer: 0.0, rng }
    }

    fn sprout(x: f32, lush: f32, rng: &mut Rng) -> Plant {
        let pick = rng.unit();
        let look = rng.unit();
        let kind = match pick {
            p if p < 0.36 => Kind::Grass,
            p if p < 0.50 => Kind::Fern,
            p if p < 0.62 => Kind::Daisy,
            p if p < 0.71 => Kind::Tulip,
            p if p < 0.81 => Kind::Lavender,
            p if p < 0.89 => Kind::Mushroom,
            _ => Kind::Ivy,
        };
        let front = matches!(kind, Kind::Mushroom | Kind::Ivy) || rng.chance(0.42);
        let tall = lerp(0.72, 1.18, lush) * if front { 0.62 } else { 1.0 };
        let lean = rng.signed() * 0.24;
        let (length, curve, angle) = match kind {
            Kind::Grass => (rng.range(9.0, 21.0) * tall, rng.signed() * 0.8, FRAC_PI_2 + lean),
            Kind::Fern => (rng.range(19.0, 34.0) * tall, if lean > 0.0 { 1.1 } else { -1.1 } * rng.range(0.7, 1.2), FRAC_PI_2 + lean * 0.8),
            Kind::Daisy => (rng.range(16.0, 38.0) * tall, rng.signed() * 0.55, FRAC_PI_2 + lean * 0.6),
            Kind::Tulip => (rng.range(14.0, 27.0) * tall, rng.signed() * 0.30, FRAC_PI_2 + lean * 0.5),
            Kind::Lavender => (rng.range(18.0, 34.0) * tall, rng.signed() * 0.45, FRAC_PI_2 + lean),
            Kind::Mushroom => (rng.range(4.0, 8.5), rng.signed() * 0.4, FRAC_PI_2 + lean * 0.7),
            Kind::Ivy => (rng.range(11.0, 23.0), rng.signed() * 0.7, -FRAC_PI_2 + lean * 1.4),
        };
        let green = mix_rgb([0.12, 0.36, 0.22], [0.42, 0.66, 0.26], rng.unit());
        let tint = match kind {
            Kind::Daisy | Kind::Tulip => BLOSSOMS[rng.below(BLOSSOMS.len())],
            Kind::Lavender => mix_rgb([0.56, 0.42, 1.0], [0.86, 0.52, 0.98], rng.unit()),
            Kind::Mushroom => mix_rgb([0.20, 0.86, 0.78], [0.42, 0.66, 1.0], rng.unit()),
            _ => green,
        };
        let root = [x, if kind == Kind::Ivy { GROUND - 5.0 } else { GROUND - rng.unit() * if front { 5.0 } else { 1.5 } }];
        Plant { kind, stalk: Stalk::new(root, angle, length, curve), grown: Spring::default(), open: Spring::default(), look, tint, front }
    }

    /// Plants need a while after the playhead has woken them up.
    fn growth(p: &Plant, head: f32) -> f32 {
        smoothstep(-1.0, 22.0 + 34.0 * p.look, head - p.stalk.root[0])
    }

    fn hear(&mut self, m: &Moment) {
        let a = m.audio;
        if a.kick || a.beat {
            self.wind.puff(m.head - self.rng.unit() * m.head * 0.6, 0.35 + 0.55 * a.bass * a.loud, &mut self.rng);
        }
        if a.drop > 0.0 {
            self.wind.puff(m.head, 1.5 * a.drop, &mut self.rng);
        }
        // A beat shakes pollen out of a few blossoms and dew off the leaves.
        let shaken = if a.drop > 0.0 { 14 } else if a.beat || a.snare { 2 + (3.0 * a.mid * a.loud) as usize } else { usize::from(self.rng.rate(1.2 + 3.0 * a.high, m.dt)) };
        for _ in 0..shaken {
            let Some(&i) = self.flowers.get(self.rng.below(self.flowers.len())) else { break };
            let p = &self.plants[i];
            if p.grown.x < 0.7 {
                continue;
            }
            let (points, _) = p.stalk.trace(p.grown.x, 0.0);
            let [x, y] = points[JOINTS];
            let rgb = mix_rgb([1.0, 0.90, 0.58], p.tint, 0.35);
            for _ in 0..3 + self.rng.below(4) {
                let r = &mut self.rng;
                self.pollen.push(Pollen {
                    x: x + r.normal() * 1.5, y: y + r.normal() * 1.5, vx: r.normal() * 9.0, vy: r.range(2.0, 18.0), age: 0.0, life: r.range(1.6, 4.6), size: r.range(0.35, 0.85), rgb,
                });
            }
        }
        if (a.kick || self.rng.rate(0.8, m.dt)) && self.dew.len() < 40 {
            let i = self.rng.below(self.plants.len());
            let p = &self.plants[i];
            if p.grown.x > 0.8 && p.kind != Kind::Ivy && p.kind != Kind::Mushroom {
                let (points, _) = p.stalk.trace(p.grown.x, 0.0);
                let [x, y] = along(&points, 0.55 + 0.4 * p.look);
                self.dew.push(Dew { x, y, vy: 0.0 });
            }
        }
    }

    fn fly(&mut self, m: &Moment) {
        let head = m.head;
        for b in &mut self.butterflies {
            let fits = |p: &Plant| p.grown.x > 0.85 && p.stalk.root[0] < head && p.kind != Kind::Lavender && !p.front;
            if b.goal >= self.plants.len() || !fits(&self.plants[b.goal]) {
                b.sits = 0.0;
                // The nearest of a few random flowers, so it wanders instead of crossing the whole bar.
                b.goal = (0..5).filter_map(|_| self.flowers.get(self.rng.below(self.flowers.len())).copied())
                    .filter(|&i| fits(&self.plants[i]))
                    .min_by(|&i, &k| (self.plants[i].stalk.root[0] - b.x).abs().total_cmp(&(self.plants[k].stalk.root[0] - b.x).abs()))
                    .unwrap_or(usize::MAX);
            }
            let (mut tx, mut ty) = (head * 0.8, 34.0);
            if let Some(p) = self.plants.get(b.goal) {
                [tx, ty] = p.stalk.trace(p.grown.x, 0.0).0[JOINTS];
                ty += 1.8;
            }
            if b.sits > 0.0 {
                b.sits -= m.dt;
                (b.x, b.y) = (tx, ty);
                b.wing += m.dt * 2.6;
                let scared = m.audio.drop > 0.0 || m.pointer.is_some_and(|p| (p.x - b.x).abs() < 14.0);
                if b.sits <= 0.0 || scared {
                    b.sits = 0.0;
                    b.goal = usize::MAX;
                    b.vy = 46.0;
                    b.vx = self.rng.signed() * 40.0;
                }
                continue;
            }
            let (dx, dy) = (tx - b.x, ty - b.y);
            let d = (dx * dx + dy * dy).sqrt().max(0.1);
            if d < 2.2 && b.goal < self.plants.len() {
                b.sits = self.rng.range(2.5, 8.0);
                continue;
            }
            // Fluttery flight: a slow pull towards the goal and a lot of indecision.
            let speed = 13.0 + d.min(40.0) * 0.55;
            let (u, v) = curl(b.x * 0.05 + b.look * 90.0, b.y * 0.05, m.time * 0.9);
            let shy = (d / 14.0).min(1.0);
            b.vx += ((dx / d * speed + u * 26.0 * shy) - b.vx) * (m.dt * 3.2).min(1.0);
            b.vy += ((dy / d * speed + v * 24.0 * shy + 6.0 * b.wing.sin() * shy) - b.vy) * (m.dt * 3.8).min(1.0);
            b.x += b.vx * m.dt;
            b.y = (b.y + b.vy * m.dt).clamp(GROUND + 5.0, m.stage.up - 8.0);
            b.wing += m.dt * (46.0 + 12.0 * m.audio.high);
        }
    }

    fn drift(&mut self, m: &Moment) {
        for p in &mut self.pollen {
            p.age += m.dt;
            let (u, v) = curl(p.x * 0.026, p.y * 0.035, m.time * 0.25);
            let wind = self.wind.at(p.x, p.y, m.pointer);
            let k = 1.0 - (-m.dt * 1.5).exp();
            p.vx += (u * 9.0 + wind * 20.0 - p.vx) * k;
            p.vy += (v * 8.0 + 3.0 - p.vy) * k;
            p.x += p.vx * m.dt;
            p.y += p.vy * m.dt;
        }
        let top = m.stage.up;
        self.pollen.retain(|p| p.age < p.life && p.y < top);
        if self.pollen.len() > 700 {
            self.pollen.drain(..self.pollen.len() - 700);
        }
        for d in &mut self.dew {
            d.vy -= 190.0 * m.dt;
            d.y += d.vy * m.dt;
            if d.y < GROUND - 1.5 {
                self.ripples.push(Ripple { x: d.x, age: 0.0 });
            }
        }
        self.dew.retain(|d| d.y >= GROUND - 1.5);
        self.ripples.iter_mut().for_each(|r| r.age += m.dt);
        self.ripples.retain(|r| r.age < 0.9);
    }
}

impl Scene for Garden {
    fn step(&mut self, m: &Moment) {
        self.wind.step(m.dt);
        self.hear(m);
        ease(&mut self.shimmer, 0.25 + 0.75 * m.audio.loud, 0.4, m.dt);
        let a = m.audio;
        for p in &mut self.plants {
            let [x, y] = p.stalk.root;
            let target = Self::growth(p, m.head);
            // Growing takes its time, wilting is quick.
            let hz = if target > p.grown.x { 0.30 + 0.35 * p.look } else { 0.9 };
            p.grown.step(target, hz, 0.62, m.dt);
            let sway = if p.kind == Kind::Mushroom { 0.25 } else { 0.85 };
            let push = self.wind.at(x, y + p.stalk.length * 0.7 * p.grown.x * p.stalk.angle.signum(), m.pointer);
            p.stalk.step(push * sway, m.dt);
            // Every blossom listens to its own part of the spectrum.
            let heard = a.band(0.15 + 0.75 * p.look);
            let wide = p.grown.x * (0.22 + 0.60 * a.loud + 0.45 * heard).min(1.0);
            p.open.step(wide, 1.3 + 0.8 * p.look, 0.45, m.dt);
            if let Some(click) = m.click.filter(|c| (c - x).abs() < 24.0) {
                p.open.v += 4.0 * (1.0 - (click - x).abs() / 24.0);
            }
        }
        self.fly(m);
        self.drift(m);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        for p in &self.plants {
            let layer = if p.front { &mut pic.front } else { &mut pic.back };
            draw_plant(p, layer);
        }
        for r in &self.ripples {
            let k = r.age / 0.9;
            let c = scale_rgb([0.75, 1.0, 0.86], (1.0 - k) * 0.8);
            pic.front.push(Sprite { axis: [1.0 + 7.0 * k, 0.0], width: 0.5 + 1.4 * k, ..Sprite::round(Shape::Ring, r.x, GROUND - 3.2, 1.0, c, 0.0) }.with(0.30, 0.0));
        }
        for d in &self.dew {
            pic.front.push(Sprite::round(Shape::Drop, d.x, d.y, 0.95, [0.55, 0.85, 0.90], 0.75).with(0.9, 0.0));
        }
        for p in &self.pollen {
            let k = p.age / p.life;
            let glow = smoothstep(0.0, 0.12, k) * (1.0 - k) * (0.75 + 0.25 * noise1(p.age * 5.0 + p.life * 77.0));
            pic.front.push(Sprite::glow(p.x, p.y, p.size * 3.6, scale_rgb(p.rgb, glow * 0.75)));
            pic.front.push(Sprite::round(Shape::Ball, p.x, p.y, p.size * 0.6, scale_rgb([1.0, 0.97, 0.80], glow), glow * 0.6));
        }
        for b in &self.butterflies {
            draw_butterfly(b, pic);
        }
        // Dew on the moss glitters where the light happens to hit it.
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            let x = (i as f32 + 0.5) / 256.0 * m.stage.w;
            let ripple: f32 = self.ripples.iter().map(|r| {
                let d = (x - r.x).abs() - r.age * 16.0;
                (-d * d * 0.25).exp() * (1.0 - r.age / 0.9)
            }).sum();
            *cell = [self.wind.at(x, 0.0, None), ripple, m.audio.band(i as f32 / 255.0), 0.0];
        }
        pic.knobs[0] = [GROUND, self.shimmer, 0.0, 0.0];
    }
}

/// Light falls in from the upper left and gets lost towards the ground.
fn shade(rgb: Rgb, front: bool, t: f32) -> Rgb {
    let k = if front { 0.62 + 0.50 * t } else { 0.34 + 0.52 * t };
    let c = scale_rgb(rgb, k);
    if front { c } else { mix_rgb(c, [0.10, 0.24, 0.26], 0.22) }
}

fn draw_plant(p: &Plant, out: &mut Vec<Sprite>) {
    let grown = p.grown.x.clamp(0.0, 1.15);
    let [rx, ry] = p.stalk.root;
    if grown < 0.02 {
        // Still asleep: a bud in the moss.
        if p.kind != Kind::Ivy && p.look > 0.35 {
            out.push(Sprite::along(Shape::Leaf, [rx, ry - 0.5], [rx + p.stalk.curve, ry + 1.6 + 2.0 * p.look], 0.7, [0.16, 0.27, 0.21], 0.9));
        }
        return;
    }
    let curl = if p.kind == Kind::Fern { p.stalk.curve.signum() * 2.4 * (1.0 - grown.min(1.0)).powf(0.7) } else { 0.0 };
    let (pts, tip) = p.stalk.trace(grown, curl);
    let green = if matches!(p.kind, Kind::Grass | Kind::Fern | Kind::Ivy) { p.tint } else { mix_rgb([0.20, 0.44, 0.22], [0.36, 0.58, 0.28], p.look) };
    let stem = |out: &mut Vec<Sprite>, w: f32| {
        for i in 0..JOINTS {
            let t = i as f32 / JOINTS as f32;
            out.push(Sprite::along(Shape::Stem, pts[i], pts[i + 1], w * (1.0 - 0.55 * t), shade(green, p.front, t), 1.0).with(0.88, 0.0));
        }
    };
    let leaf = |out: &mut Vec<Sprite>, t: f32, side: f32, len: f32, wide: f32, heart: f32| {
        let at = along(&pts, t);
        let next = along(&pts, t + 0.08);
        let dir = (next[1] - at[1]).atan2(next[0] - at[0]) + side;
        let end = [at[0] + dir.cos() * len, at[1] + dir.sin() * len];
        // The half that faces the light is brighter.
        let light = if dir.cos() > 0.0 { 1.0 } else { -1.0 };
        out.push(Sprite::along(Shape::Leaf, at, end, wide, shade(green, p.front, 0.35 + 0.65 * t), 1.0).with(heart, light));
    };
    match p.kind {
        Kind::Grass => {
            for k in 0..4 {
                let f = k as f32 - 1.5;
                let len = p.stalk.length * grown * (1.0 - 0.16 * f.abs() - 0.18 * ((p.look * 7.0 + f).fract()).abs());
                let dir = tip * 0.35 + p.stalk.angle * 0.65 + f * 0.19;
                let root = [rx + f * 0.9, ry];
                out.push(Sprite::along(Shape::Leaf, root, [root[0] + dir.cos() * len, root[1] + dir.sin() * len], 0.62 + len * 0.030, shade(green, p.front, 0.45 + 0.18 * f.abs()), 1.0).with(0.10, f.signum()));
            }
        }
        Kind::Fern => {
            let len = p.stalk.length * grown;
            for k in 0..9 {
                let t = 0.16 + 0.82 * k as f32 / 8.0;
                let l = len * 0.36 * (PI * (0.16 + 0.80 * t)).sin().max(0.08);
                for side in [1.0f32, -1.0] {
                    leaf(out, t, side * lerp(1.25, 0.65, t), l, 0.5 + l * 0.13, 0.15);
                }
            }
            stem(out, 0.62);
        }
        Kind::Ivy => {
            stem(out, 0.5);
            for k in 0..5 {
                let t = 0.12 + 0.86 * k as f32 / 4.0;
                let side = if (k + (p.look * 2.0) as usize).is_multiple_of(2) { 0.9 } else { -0.9 };
                leaf(out, t, side, (2.4 + 2.2 * p.look) * grown * (1.0 - 0.35 * t), 1.25 * grown * (1.0 - 0.3 * t), 0.95);
            }
        }
        Kind::Mushroom => {
            let glow = p.open.x.clamp(0.0, 1.2);
            let top = pts[JOINTS];
            let r = (2.3 + 2.3 * p.look) * grown;
            out.push(Sprite::along(Shape::Stem, [rx, ry], top, 0.55 + 0.25 * r, [0.74, 0.80, 0.78], 1.0).with(0.72, 0.0));
            out.push(Sprite::glow(top[0], top[1], r * 3.6, scale_rgb(p.tint, 0.16 + 0.60 * glow)));
            let across = [r * 1.12 * (tip - FRAC_PI_2).cos(), r * 1.12 * (tip - FRAC_PI_2).sin()];
            let cap = |dy: f32, wide: f32, high: f32, rgb: Rgb, p0: f32| Sprite {
                axis: [across[0] * wide, across[1] * wide], width: r * high, ..Sprite::round(Shape::Ball, top[0], top[1] + dy, r, rgb, 1.0)
            }.with(p0, 0.0);
            out.push(cap(0.0, 0.92, 0.36, scale_rgb(p.tint, 0.30 + 0.75 * glow), 0.0));
            out.push(cap(r * 0.30, 1.0, 0.62, mix_rgb(scale_rgb(p.tint, 0.36), p.tint, 0.25 + 0.6 * glow), 0.85));
            for k in 0..3 {
                let f = k as f32 - 1.0;
                out.push(Sprite::round(Shape::Ball, top[0] + f * r * 0.52, top[1] + r * (0.55 - 0.22 * f * f), r * (0.11 + 0.05 * p.look), [0.92, 1.0, 0.98], 1.0));
            }
        }
        Kind::Lavender => {
            stem(out, 0.42);
            for k in 0..13 {
                let t = 0.46 + 0.54 * k as f32 / 12.0;
                let at = along(&pts, t);
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let r = (1.35 - 0.75 * (t - 0.46)) * (0.45 + 0.55 * p.open.x.clamp(0.0, 1.2)) * grown;
                let c = mix_rgb(scale_rgb(p.tint, 0.55), p.tint, 0.3 + 0.7 * p.open.x.clamp(0.0, 1.0));
                out.push(Sprite::round(Shape::Ball, at[0] + side * r * 0.72, at[1], r, shade(c, p.front, 1.1), 1.0).with(0.8, 0.0));
            }
        }
        Kind::Daisy | Kind::Tulip => {
            stem(out, 0.52);
            leaf(out, 0.18, 0.75, p.stalk.length * 0.30 * grown, 1.0 + p.stalk.length * 0.030, 0.25);
            leaf(out, 0.32, -0.80, p.stalk.length * 0.24 * grown, 0.9 + p.stalk.length * 0.025, 0.25);
            blossom(p, pts[JOINTS], tip, grown, out);
        }
    }
}

fn blossom(p: &Plant, at: [f32; 2], tip: f32, grown: f32, out: &mut Vec<Sprite>) {
    let open = p.open.x.clamp(0.0, 1.15);
    let bloom = smoothstep(0.45, 0.95, grown);
    let r = if p.kind == Kind::Tulip { 4.6 + 2.0 * p.look } else { 3.9 + 2.9 * p.look } * bloom * if p.front { 0.86 } else { 1.0 };
    if r < 0.3 {
        return;
    }
    let (up, side) = ([tip.cos(), tip.sin()], [tip.sin(), -tip.cos()]);
    out.push(Sprite::glow(at[0], at[1], r * 2.4, scale_rgb(p.tint, 0.07 + 0.24 * open)));
    let petal = |out: &mut Vec<Sprite>, a: f32, len: f32, wide: f32, c: Rgb| {
        // Closed petals point along the stalk, open ones spread into a tilted circle.
        let (s, h) = (a.cos(), 0.30 + 0.52 * a.sin());
        let closed = [up[0] + side[0] * s * 0.28, up[1] + side[1] * s * 0.28];
        let spread = [side[0] * s + up[0] * h, side[1] * s + up[1] * h];
        let dir = [lerp(closed[0], spread[0], open), lerp(closed[1], spread[1], open)];
        out.push(Sprite::along(Shape::Petal, at, [at[0] + dir[0] * len, at[1] + dir[1] * len], wide, c, 1.0).with(0.4, 0.0));
    };
    let lit = scale_rgb(p.tint, if p.front { 0.95 } else { 0.80 });
    if p.kind == Kind::Tulip {
        for (a, k) in [(2.5, 0.70), (0.64, 0.74), (3.0, 0.92), (0.14, 0.92), (1.57, 1.0)] {
            petal(out, a, r * 1.25 * (0.9 + 0.1 * k), r * 0.40, scale_rgb(lit, k));
        }
        return;
    }
    let n = 7 + (p.look * 4.0) as usize;
    let turn = p.look * 9.0;
    for back in [true, false] {
        for k in 0..n {
            let a = turn + k as f32 / n as f32 * TAU;
            if (a.sin() > 0.0) == back {
                petal(out, a, r, r * 0.30, scale_rgb(lit, if back { 0.80 } else { 1.0 }));
            }
        }
        if back {
            let c = [at[0] + up[0] * r * 0.18, at[1] + up[1] * r * 0.18];
            out.push(Sprite::round(Shape::Ball, c[0], c[1], r * 0.27, [1.0, 0.76, 0.26], 1.0).with(0.7, 0.0));
        }
    }
}

fn draw_butterfly(b: &Butterfly, pic: &mut Picture) {
    let flap = b.wing.sin(); // -1 wings down, 1 folded above the body
    let lean = (b.vx * 0.012).clamp(-0.5, 0.5) * f32::from(u8::from(b.sits <= 0.0));
    let size = 3.3 + 0.9 * b.look;
    for (side, dark) in [(-1.0f32, 0.72), (1.0, 1.0)] {
        for (a, len, wide) in [(0.85f32, 1.0, 0.44), (-0.25, 0.70, 0.40)] {
            let open = 0.30 + 0.70 * (0.5 - 0.5 * flap);
            let dir = [side * a.cos() * open, a.sin() + 0.35 * flap];
            let turned = [dir[0] * lean.cos() + dir[1] * lean.sin(), dir[1] * lean.cos() - dir[0] * lean.sin()];
            pic.front.push(Sprite::along(Shape::Petal, [b.x, b.y], [b.x + turned[0] * size * len, b.y + turned[1] * size * len], size * wide * (0.45 + 0.55 * open), scale_rgb(b.rgb, dark), 1.0).with(0.0, 0.0));
        }
    }
    pic.front.push(Sprite::along(Shape::Stem, [b.x - lean, b.y - 1.5], [b.x + lean, b.y + 1.5], 0.42, [0.20, 0.16, 0.18], 1.0).with(0.7, 0.0));
}
