//! Willows over still water. The curtains of leaves are printed by `lake.frag`; trunks, bank and
//! people stand between them, and everything has its reflection.

use std::f32::consts::PI;

use egui::{vec2, Vec2};

use super::pen::{bend, rgb, Land, Pen, Place, Tint, KNOBS, TALL};
use super::press::Plate;
use super::World;
use crate::progress_bar::scene::rng::{ease, mix_rgb, noise1, Rgb, Rng, Spring};

#[derive(Debug, Clone, Copy)]
pub struct Tone {
    /// Leaves: light, middle, dark; then the depth of the wood, open water, ink and light.
    pub inks: [Rgb; 7],
    pub stars: f32,
}

pub const EMERALD: Tone = Tone { inks: [rgb(0xc9e83a), rgb(0x3f9a34), rgb(0x0c3a20), rgb(0x04190f), rgb(0x0f9a73), rgb(0x020a07), rgb(0xfffbc0)], stars: 0.7 };
pub const AUTUMN: Tone = Tone { inks: [rgb(0xffc24a), rgb(0xc65a1e), rgb(0x4a1512), rgb(0x160a14), rgb(0x2a6f8c), rgb(0x08050a), rgb(0xfff0b8)], stars: 0.8 };
pub const MOON: Tone = Tone { inks: [rgb(0xc4e4f2), rgb(0x4a7fae), rgb(0x10244c), rgb(0x050a1e), rgb(0x3d6fb0), rgb(0x02040c), rgb(0xffe9b0)], stars: 1.0 };

#[derive(Debug, Clone, Copy)]
struct Ripple {
    at: Vec2,
    r: f32,
    force: f32,
}

/// Somebody who parts the curtain.
#[derive(Debug, Clone, Copy, Default)]
pub struct Push {
    pub at: Vec2,
    pub reach: f32,
    pub force: f32,
}

struct Trunk {
    /// Outlines of trunk and boughs.
    limbs: Vec<Vec<Vec2>>,
    bark: Vec<[Vec2; 3]>,
}

pub struct Lake {
    pub tone: Tone,
    pub line: f32,
    pub aside: f32,
    trunks: Vec<Trunk>,
    pub push: [Push; 4],
    /// Here the curtain in front stays short: aside, how wide, lowest end.
    pub clear: [f32; 3],
    ripples: Vec<Ripple>,
    phase: f32,
    gust: Vec2,
    sway: Spring,
    seed: f32,
}

/// A bough: gets thinner along its way, with an outline that is not quite smooth.
pub fn bough(points: &[Vec2], wide: f32, end: f32, rng: &mut Rng) -> Vec<Vec2> {
    let way = bend(points, false, 5);
    let n = way.len();
    let mut left = Vec::with_capacity(n * 2);
    let mut right = Vec::with_capacity(n);
    for (i, p) in way.iter().enumerate() {
        let d = (way[(i + 1).min(n - 1)] - way[i.saturating_sub(1)]).normalized();
        let k = i as f32 / (n - 1) as f32;
        let half = (wide + (end - wide) * k) * (1.0 + 0.16 * rng.signed());
        left.push(*p + vec2(-d.y, d.x) * half);
        right.push(*p - vec2(-d.y, d.x) * half);
    }
    left.extend(right.into_iter().rev());
    left
}

impl Lake {
    /// `trunks`: where trees stand, and how thick they are.
    pub fn new(rng: &mut Rng, tone: Tone, line: f32, trunks: &[(f32, f32)]) -> Self {
        let trunks = trunks
            .iter()
            .map(|(x, wide)| {
                let foot = line - 6.0;
                let mut limbs = Vec::new();
                let mut bark = Vec::new();
                let stems = 2 + rng.below(2);
                for i in 0..stems {
                    let k = i as f32 - (stems - 1) as f32 * 0.5;
                    let lean = k * rng.range(0.5, 0.9) + rng.signed() * 0.15;
                    let top = vec2(x + lean * 260.0, foot - rng.range(640.0, 800.0));
                    let way = [vec2(x + k * wide * 0.55, foot + 4.0), vec2(x + k * wide * 0.7 + lean * 16.0, foot - 120.0), vec2(x + lean * 90.0, foot - 280.0), top];
                    limbs.push(bough(&way, wide * 0.52, wide * 0.07, rng));
                    for _ in 0..9 {
                        let t = rng.unit();
                        let p = way[0] + (way[2] - way[0]) * t + vec2(rng.signed() * wide * 0.36, 0.0);
                        bark.push([p, p + vec2(rng.signed() * 3.0 + lean * 8.0, -rng.range(14.0, 30.0)), p + vec2(lean * 24.0, -rng.range(38.0, 70.0))]);
                    }
                    for _ in 0..2 + rng.below(2) {
                        // Boughs reach out, sag, and rise again at their ends.
                        let stem = bend(&way, false, 8);
                        let from = stem[(stem.len() as f32 * rng.range(0.38, 0.72)) as usize];
                        let dir = if rng.chance(0.5 + 0.4 * lean.signum()) { 1.0 } else { -1.0 };
                        let len = rng.range(110.0, 260.0);
                        let rise = rng.range(-10.0, 90.0);
                        let bow = [from, from + vec2(dir * len * 0.35, 18.0 - rise * 0.2), from + vec2(dir * len * 0.7, 8.0 - rise * 0.5), from + vec2(dir * len, -rise)];
                        limbs.push(bough(&bow, wide * 0.17, 1.4, rng));
                        let twig = [bow[2], bow[2] + vec2(dir * 22.0, -34.0), bow[2] + vec2(dir * rng.range(18.0, 60.0), -rng.range(60.0, 110.0))];
                        limbs.push(bough(&twig, wide * 0.08, 1.0, rng));
                    }
                }
                Trunk { limbs, bark }
            })
            .collect();
        Self { tone, line, aside: rng.range(0.0, 900.0), trunks, push: [Push::default(); 4], clear: [0.0, 1.0, 0.0], ripples: Vec::new(), phase: rng.unit() * 9.0, gust: vec2(-2000.0, 0.0), sway: Spring::default(), seed: rng.unit() }
    }

    /// A drop, a jump, a step: rings on the water.
    pub fn ripple(&mut self, at: Vec2, force: f32) {
        if self.ripples.len() >= 4 {
            let weak = (0..4).min_by(|a, b| self.ripples[*a].force.total_cmp(&self.ripples[*b].force)).unwrap_or(0);
            self.ripples.remove(weak);
        }
        self.ripples.push(Ripple { at: vec2(at.x, at.y.max(self.line + 8.0)), r: 0.0, force });
    }

    pub fn step(&mut self, w: &mut World, dt: f32) {
        let calm = 7.0 + 15.0 * w.level;
        self.phase += dt * (0.7 + 0.8 * w.level);
        self.sway.step(calm, 0.3, 1.0, dt);
        // A gust runs through the whole wood every now and then, more often in loud parts.
        self.gust.x += dt * 620.0;
        if self.gust.x > w.w + 900.0 && (w.audio.kick && w.rng.chance(0.4) || w.rng.rate(0.08, dt)) {
            self.gust = vec2(-700.0, 60.0 + 110.0 * w.level);
        }
        for r in &mut self.ripples {
            r.r += dt * 120.0;
            ease(&mut r.force, 0.0, 1.5, dt);
        }
        self.ripples.retain(|r| r.force > 0.03);
    }

    fn print(&self, pen: &mut Pen, mode: f32, from: f32, to: f32) {
        let mut u = [[0.0; 4]; KNOBS];
        u[0] = [from, to, mode, self.line];
        for (slot, c) in u[1..8].iter_mut().zip(self.tone.inks) {
            *slot = [c[0], c[1], c[2], 0.0];
        }
        u[8] = [self.sway.x, self.phase, self.gust.x, self.gust.y];
        u[9] = [self.aside, self.seed, 1.0, self.tone.stars];
        for (slot, p) in u[10..14].iter_mut().zip(&self.push) {
            *slot = [p.at.x, p.at.y, p.reach, p.force];
        }
        for (slot, r) in u[14..18].iter_mut().zip(&self.ripples) {
            *slot = [r.at.x, r.at.y, r.r, r.force.min(1.0)];
        }
        u[18] = [self.clear[0], self.clear[1], self.clear[2], 0.0];
        pen.land(Land { place: Place::Lake, knobs: u });
    }

    pub fn back(&self, pen: &mut Pen) {
        self.print(pen, 0.0, 0.0, TALL);
        pen.mirror(self.line, 0.82, 9.0, 0.45, self.tone.inks[3]);
        self.wood(pen, 0.7);
        pen.dry();
        self.wood(pen, 1.0);
    }

    fn wood(&self, pen: &mut Pen, k: f32) {
        let ink = self.tone.inks[5];
        for t in &self.trunks {
            for l in &t.limbs {
                pen.cut(l, Tint(ink, k), Tint(ink, k), 0.8);
            }
            for b in &t.bark {
                pen.stroke(&bend(b, false, 3), Tint(self.tone.inks[1], 0.40 * k), |t| 1.1 * (t * PI).sin());
            }
        }
    }

    pub fn water(&self, pen: &mut Pen) {
        self.print(pen, 2.0, self.line - 1.0, TALL);
    }

    pub fn front(&self, pen: &mut Pen) {
        self.print(pen, 1.0, 0.0, 780.0);
    }

    /// The bank: a low wall of stones from `x0` to `x1`, with grass on it.
    pub fn bank(&self, pen: &mut Pen, x0: f32, x1: f32) {
        let (y, ink) = (self.line, self.tone.inks[5]);
        let edge = |x: f32| 2.5 * noise1(x * 0.03 + self.seed * 40.0);
        let top: Vec<Vec2> = (0..=24).map(|i| x0 + (x1 - x0) * i as f32 / 24.0).map(|x| vec2(x, y - 16.0 + edge(x))).collect();
        let mut shape = top.clone();
        shape.push(vec2(x1 + 7.0, y + 5.0));
        shape.push(vec2(x0 - 7.0, y + 5.0));
        pen.fill(&shape, ink);
        let n = ((x1 - x0) / 11.0) as i32;
        for i in 0..n {
            for row in 0..2 {
                let x = x0 + (i as f32 + 0.5 * row as f32 + 0.3 * noise1(i as f32 * 3.3)) * 11.0;
                let c = mix_rgb(ink, self.tone.inks[1], 0.40 + 0.25 * noise1(i as f32 * 1.9 + row as f32 * 7.0));
                let at = vec2(x, y - 9.0 + row as f32 * 8.0 + edge(x) * 0.6);
                pen.line(at - vec2(3.0, 0.0), 2.2, at + vec2(3.0, 0.0), 2.2, c);
            }
        }
        for (i, p) in top.iter().enumerate() {
            if noise1(i as f32 * 2.7 + self.seed * 9.0) > 0.0 {
                let sway = 0.10 * noise1(self.phase + i as f32);
                pen.print(Plate::Tuft(i as u8), *p + vec2(0.0, 3.0), vec2(sway, -1.0) * (24.0 + 12.0 * noise1(i as f32 * 5.0)), 1.0, [self.tone.inks[0], self.tone.inks[1], ink], 0.5, 1.0);
            }
        }
    }

    /// Somebody or something on the bank, together with the reflection.
    pub fn stands(&self, pen: &mut Pen, plate: Plate, x: f32, high: f32, wide: f32, lit: Rgb) {
        let ink = self.tone.inks[5];
        let inks = [lit, mix_rgb(lit, ink, 0.55), ink];
        let foot = vec2(x, self.line - 14.0);
        pen.mirror(self.line, 0.82, 7.0, 0.45, self.tone.inks[3]);
        pen.print(plate, foot, vec2(0.0, -high), wide, inks, 0.5, 0.9);
        pen.dry();
        pen.print(plate, foot, vec2(0.0, -high), wide, inks, 0.5, 1.0);
    }
}
