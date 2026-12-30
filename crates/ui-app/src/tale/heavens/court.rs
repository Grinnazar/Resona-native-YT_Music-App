//! A round court in ruins, seen from its floor, with trees that have grown through it. The walls
//! are printed by `court.frag`; branches, people and everything that flies are drawn here.

use std::f32::consts::TAU;

use egui::{vec2, Vec2};

use super::lake::bough;
use super::pen::{rgb, Land, Pen, Place};
use super::press::Plate;
use super::World;
use crate::progress_bar::scene::rng::{ease, noise1, Rgb, Rng};

#[derive(Debug, Clone, Copy)]
pub struct Tone {
    /// Wall in the light and in the shade, ink; leaves light, middle, dark; sky, lamps.
    pub inks: [Rgb; 8],
}

pub const LIME: Tone = Tone { inks: [rgb(0xb9bcc0), rgb(0x4c5056), rgb(0x0a0b0e), rgb(0xd3e23c), rgb(0x7f8f1c), rgb(0x23290c), rgb(0x161a2c), rgb(0xffd98a)] };
pub const COPPER: Tone = Tone { inks: [rgb(0xc9b8a6), rgb(0x574a4c), rgb(0x0d080a), rgb(0xff9a3c), rgb(0xb0431f), rgb(0x3a1210), rgb(0x161b34), rgb(0xffe0a0)] };
pub const FROST: Tone = Tone { inks: [rgb(0xb4c2d6), rgb(0x3d4a66), rgb(0x05070f), rgb(0xe3ecff), rgb(0x7f9bd0), rgb(0x1d2a52), rgb(0x0b1030), rgb(0xffcf80)] };

struct Bough {
    line: Vec<Vec2>,
    /// 0 = big, more = thinner.
    rank: usize,
}

pub struct Court {
    pub tone: Tone,
    /// Middle of the hole, its radius.
    pub mid: Vec2,
    pub hole: f32,
    pub storeys: f32,
    pub bays: f32,
    pub turn: f32,
    /// Direction of the tower.
    pub tower: f32,
    pub leaves: f32,
    /// Share of the windows with a lamp.
    pub windows: f32,
    /// Lights: place, reach, strength.
    pub lights: [[f32; 4]; 4],
    boughs: Vec<Bough>,
    wind: f32,
    shake: [f32; 2],
    seed: f32,
}

impl Court {
    pub fn new(rng: &mut Rng, w: f32, tone: Tone) -> Self {
        let mid = vec2(w * 0.5 + rng.signed() * w * 0.07, 335.0);
        let hole = (w * 0.25).clamp(210.0, 370.0);
        let mut boughs = Vec::new();
        // Trees that stand somewhere below us and reach up into the light.
        let trees = [(0.0, 1.0), (1.0, 0.72)];
        for (i, (_, size)) in trees.into_iter().enumerate() {
            let side = if i == 0 { -1.0 } else { 1.0 };
            let from = vec2(mid.x + side * w * rng.range(0.36, 0.46), 1040.0);
            let to = mid + vec2(side * hole * rng.range(0.55, 0.8), hole * rng.range(0.0, 0.35));
            let hip = from + (to - from) * 0.5 + vec2(side * 30.0, 0.0);
            let trunk = [from, hip, to];
            boughs.push(Bough { line: bough(&trunk, 46.0 * size, 15.0 * size, rng), rank: 0 });
            fork(&mut boughs, rng, to, (to - hip).normalized(), 15.0 * size, 190.0 * size, 1, mid, hole);
            let elbow = from + (to - from) * 0.62;
            fork(&mut boughs, rng, elbow, vec2(-side, -0.7).normalized(), 12.0 * size, 150.0 * size, 1, mid, hole);
        }
        Self {
            tone,
            mid,
            hole,
            storeys: 6.0,
            bays: (13.0 + rng.below(4) as f32) * 2.0,
            turn: rng.unit() * TAU,
            tower: std::f32::consts::FRAC_PI_2 + rng.signed() * 0.35,
            leaves: 1.0,
            windows: 0.45,
            lights: [[0.0; 4]; 4],
            boughs,
            wind: rng.unit() * 9.0,
            shake: [9.0, 0.0],
            seed: rng.unit(),
        }
    }

    pub fn step(&mut self, w: &World, dt: f32) {
        self.wind += dt * (0.25 + 0.6 * w.level);
        self.shake[0] += dt * 3.2;
        ease(&mut self.shake[1], 0.0, 0.8, dt);
        if w.audio.kick {
            self.shake = [0.0, 0.35 + 0.65 * w.level];
        }
    }

    fn print(&self, pen: &mut Pen, mode: f32) {
        let mut l = Land::new(Place::Court);
        l.knobs[0][2] = mode;
        l.knobs[1] = [self.mid.x, self.mid.y, self.hole, self.storeys];
        l.knobs[2] = [self.bays, self.turn, self.tower, 1.0];
        let t = &self.tone.inks;
        for (i, c) in [(3, t[0]), (4, t[1]), (5, t[2]), (6, t[3]), (7, t[4]), (8, t[5]), (9, t[6])] {
            l.color(i, c, 1.0);
        }
        l.color(10, t[7], self.windows);
        l.knobs[11] = [self.leaves, self.wind, self.seed, 1.0];
        l.knobs[12..16].copy_from_slice(&self.lights);
        l.knobs[16] = [self.shake[0], self.shake[1], 0.0, 0.0];
        pen.land(l);
    }

    /// Place on the wall: angle, and storeys below the edge (with fractions). Also how big things
    /// are there.
    pub fn wall(&self, angle: f32, storey: f32) -> (Vec2, f32) {
        let k = 1.0 / (1.0 - (storey / self.storeys).min(0.93));
        let r = self.hole * k;
        (self.mid + vec2(angle.cos() / 0.88, angle.sin()) * r, self.hole * k * k / self.storeys)
    }

    /// Middle angle of the `i`-th bay, counted from the direction `near`.
    pub fn bay(&self, near: f32, i: i32) -> f32 {
        let step = TAU / self.bays;
        (((near + self.turn) / step).floor() + i as f32 + 0.5) * step - self.turn
    }

    pub fn back(&self, pen: &mut Pen, w: &World) {
        self.print(pen, 0.0);
        let ink = self.tone.inks[2];
        for (i, b) in self.boughs.iter().enumerate() {
            // Thin wood moves more.
            let far = b.rank as f32 * (1.0 + 1.5 * w.level);
            let by = vec2(noise1(self.wind * 0.9 + i as f32 * 0.31), noise1(self.wind * 0.8 + 50.0 + i as f32 * 0.27)) * far;
            let line: Vec<Vec2> = b.line.iter().map(|p| *p + by).collect();
            pen.cut(&line, ink, ink, 0.6);
        }
    }

    pub fn front(&self, pen: &mut Pen) {
        self.print(pen, 1.0);
    }

    /// Somebody on a balcony, upright as seen from below.
    pub fn stands(&self, pen: &mut Pen, plate: Plate, angle: f32, storey: f32, alpha: f32) {
        let (p, size) = self.wall(angle, storey);
        let up = (self.mid - p).normalized();
        let ink = self.tone.inks[2];
        pen.print(plate, p, up * size * 0.36, 1.0, [self.tone.inks[7], self.tone.inks[1], ink], 0.5, alpha);
    }
}

#[allow(clippy::too_many_arguments)]
fn fork(out: &mut Vec<Bough>, rng: &mut Rng, from: Vec2, dir: Vec2, wide: f32, len: f32, rank: usize, mid: Vec2, hole: f32) {
    if rank > 4 || len < 18.0 {
        return;
    }
    for i in 0..2 + rng.below(2) {
        let a = dir.angle() + (i as f32 - 0.7) * rng.range(0.45, 0.8) + rng.signed() * 0.2;
        let mut d = Vec2::angled(a);
        // Wood grows towards the light, but not across the whole hole.
        let to_mid = (mid - from).normalized();
        d = (d + to_mid * if (from - mid).length() > hole * 0.75 { 0.35 } else { -0.3 }).normalized();
        let side = vec2(-d.y, d.x) * rng.signed() * len * 0.16;
        let end = from + d * len * rng.range(0.75, 1.1);
        let way = [from, from + (end - from) * 0.5 + side, end];
        out.push(Bough { line: bough(&way, wide * 0.72, wide * 0.36, rng), rank });
        fork(out, rng, end, (end - way[1]).normalized(), wide * 0.42, len * 0.68, rank + 1, mid, hole);
    }
}
