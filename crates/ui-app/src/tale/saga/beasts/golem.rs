//! Rocks that got up. Nobody notices the heap beside the road until it pulls itself together, one rock
//! after the other. Nothing holds them but the glow in between, so they rattle, and fall apart in the end.

use std::f32::consts::{PI, TAU};

use egui::{Vec2, vec2};

use super::brute::{ARM, Arm, BELLY, Bones, Brute, Burst, CHEST, Crumbs, FAR, HEAD, HIPS, HIT, JAW, LEG, NEAR, Pose, Slabs, Urge, against, arm, boulder, soil};
use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rgb, Rng, Spring, lerp, mix_rgb, noise1, smoothstep};
use crate::tale::saga::air::{Hue, Hues, screen};
use crate::tale::saga::film::{Air, Film, Glow, Place, Quat, Shape, Tone, v3};
use crate::tale::saga::land::Land;
use crate::tale::saga::paper::{Desk, Line, Paint, Stuff, poly, star, strip};
use crate::tale::saga::props::ink;
use crate::tale::saga::puppet::{Body, Cut, Scene, stand};

const BONES: Bones = Bones {
    hip: 1.36,
    belly: 0.66,
    shoulder: vec2(-0.04, 0.98),
    neck: vec2(0.64, 0.86),
    jaw: vec2(0.0, -0.12),
    arm: [1.0, 0.98],
    leg: [0.60, 0.56],
    sole: 0.24,
    ball: 0.34,
    apart: 0.30,
};

/// Joint, middle and corners of a rock, its depth, and when it jumps to its place.
type Cutting = (usize, (f32, f32), &'static [(f32, f32)], f32, f32);

const THIGH: &[(f32, f32)] = &[(-0.35, 0.21), (-0.38, -0.08), (-0.21, -0.28), (0.16, -0.30), (0.42, -0.06), (0.36, 0.21), (0.02, 0.31)];
const SHIN: &[(f32, f32)] = &[(-0.31, 0.20), (-0.39, -0.10), (-0.28, -0.24), (0.25, -0.25), (0.36, 0.00), (0.28, 0.22), (-0.02, 0.27)];
const FOOT: &[(f32, f32)] = &[(-0.40, -0.14), (0.50, -0.14), (0.58, 0.0), (0.32, 0.15), (-0.06, 0.20), (-0.36, 0.10)];
const SHOULDER: &[(f32, f32)] = &[(-0.63, -0.09), (-0.39, -0.46), (0.07, -0.58), (0.51, -0.37), (0.65, 0.07), (0.46, 0.39), (0.12, 0.67), (-0.12, 0.49), (-0.49, 0.53)];
const UPPER: &[(f32, f32)] = &[(-0.33, 0.25), (-0.40, -0.06), (-0.27, -0.33), (0.12, -0.36), (0.40, -0.15), (0.37, 0.21), (0.05, 0.34)];
const FORE: &[(f32, f32)] = &[(-0.33, 0.36), (-0.53, 0.02), (-0.55, -0.32), (-0.10, -0.45), (0.48, -0.38), (0.59, -0.04), (0.42, 0.32), (0.05, 0.43)];
const FIST: &[(f32, f32)] = &[(-0.46, 0.22), (-0.55, -0.12), (-0.34, -0.39), (0.12, -0.44), (0.51, -0.29), (0.60, 0.07), (0.32, 0.29), (-0.15, 0.33)];

const ROCKS: [Cutting; 21] = [
    (LEG[FAR] + 2, (0.10, -0.10), FOOT, -0.09, 0.40),
    (LEG[NEAR] + 2, (0.10, -0.10), FOOT, 0.15, 0.46),
    (LEG[FAR] + 1, (0.0, -0.28), SHIN, -0.12, 0.54),
    (LEG[NEAR] + 1, (0.0, -0.28), SHIN, 0.12, 0.60),
    (LEG[FAR], (0.02, -0.30), THIGH, -0.15, 0.68),
    (LEG[NEAR], (0.02, -0.30), THIGH, 0.09, 0.74),
    (HIPS, (0.0, 0.0), &[(-0.52, 0.02), (-0.38, -0.20), (-0.06, -0.27), (0.28, -0.24), (0.50, -0.04), (0.42, 0.14), (0.10, 0.20), (-0.32, 0.19)], 0.0, 0.86),
    (BELLY, (0.20, 0.42), &[(-0.52, -0.14), (-0.10, -0.23), (0.36, -0.18), (0.54, 0.03), (0.40, 0.21), (-0.04, 0.24), (-0.50, 0.16)], 0.03, 0.96),
    (BELLY, (-0.44, 0.42), &[(-0.26, -0.22), (0.14, -0.24), (0.22, 0.0), (0.16, 0.24), (-0.18, 0.27), (-0.37, 0.04)], -0.06, 1.02),
    (CHEST, (0.12, 0.56), &[(-0.80, -0.26), (-0.46, -0.52), (0.10, -0.57), (0.60, -0.42), (0.84, -0.06), (0.74, 0.32), (0.40, 0.55), (-0.12, 0.60), (-0.64, 0.38), (-0.88, 0.06)], 0.06, 1.12),
    (CHEST, (-0.44, 1.14), &[(-0.72, -0.36), (-0.16, -0.46), (0.46, -0.40), (0.80, -0.10), (0.62, 0.22), (0.44, 0.60), (0.24, 0.26), (0.02, 0.86), (-0.18, 0.34), (-0.52, 0.66), (-0.56, 0.22), (-0.98, 0.30), (-0.82, -0.06)], -0.04, 1.24),
    (CHEST, (-0.04, 0.98), SHOULDER, -0.21, 1.32),
    (CHEST, (-0.04, 0.98), SHOULDER, 0.20, 1.40),
    (ARM[FAR], (0.0, -0.58), UPPER, -0.18, 1.44),
    (ARM[NEAR], (0.0, -0.58), UPPER, 0.16, 1.50),
    (ARM[FAR] + 1, (0.0, -0.50), FORE, -0.16, 1.54),
    (ARM[NEAR] + 1, (0.0, -0.50), FORE, 0.21, 1.60),
    (ARM[FAR] + 2, (0.03, -0.27), FIST, -0.13, 1.64),
    (ARM[NEAR] + 2, (0.03, -0.27), FIST, 0.25, 1.72),
    (JAW, (0.16, -0.16), &[(-0.42, 0.10), (-0.30, -0.14), (0.04, -0.26), (0.40, -0.18), (0.56, 0.06), (0.50, 0.24), (0.42, 0.05), (0.30, 0.17), (0.20, 0.03), (0.06, 0.10)], 0.09, 1.90),
    (HEAD, (0.12, 0.16), &[(-0.50, -0.12), (-0.20, -0.24), (0.22, -0.22), (0.54, -0.20), (0.62, 0.0), (0.50, 0.17), (0.40, 0.46), (0.14, 0.28), (-0.12, 0.52), (-0.28, 0.22), (-0.58, 0.30)], 0.12, 1.98),
];
const BROW: usize = 20;
const KNOBS: [usize; 2] = [12, 11];
/// How long a rock flies, and when the last one has arrived.
const FLIGHT: f32 = 0.40;
const RISEN: f32 = 2.45;

/// Fires between the rocks: joint, middle, size, depth, and the rock that has to be there.
const FIRES: [(usize, (f32, f32), (f32, f32), f32, usize); 15] = [
    (HIPS, (0.04, 0.22), (0.44, 0.17), -0.03, 7),
    (BELLY, (0.10, 0.64), (0.58, 0.16), -0.02, 9),
    (BELLY, (-0.20, 0.42), (0.10, 0.22), -0.02, 8),
    (CHEST, (0.02, 0.98), (0.80, 0.24), -0.01, 10),
    (CHEST, (0.60, 0.86), (0.28, 0.24), 0.02, 19),
    (LEG[NEAR], (0.0, 0.0), (0.24, 0.14), 0.06, 5),
    (LEG[NEAR] + 1, (0.0, 0.0), (0.25, 0.13), 0.08, 5),
    (LEG[NEAR] + 2, (0.0, 0.05), (0.24, 0.12), 0.10, 3),
    (ARM[NEAR], (0.0, -0.18), (0.27, 0.18), 0.13, 14),
    (ARM[NEAR] + 1, (0.0, 0.0), (0.28, 0.17), 0.14, 16),
    (ARM[NEAR] + 2, (0.0, 0.02), (0.35, 0.15), 0.18, 18),
    (ARM[FAR] + 1, (0.0, 0.0), (0.28, 0.17), -0.20, 15),
    (ARM[FAR] + 2, (0.0, 0.02), (0.35, 0.15), -0.19, 17),
    (LEG[FAR] + 1, (0.0, 0.0), (0.25, 0.13), -0.17, 4),
    (LEG[FAR] + 2, (0.0, 0.05), (0.24, 0.12), -0.14, 2),
];

const STAND: Pose = Pose { hip: vec2(0.0, -0.10), belly: 0.10, chest: 0.20, head: 0.05, jaw: 0.0, arms: [arm(-0.02, 0.91, 0.10), arm(0.60, 0.88, 0.10)] };

/// What grows on the rocks.
#[derive(Clone, Copy, PartialEq)]
enum Coat {
    Moss,
    Ice,
    Lava,
}

struct Rock {
    joint: usize,
    mid: Vec2,
    hull: Line,
    wide: f32,
    when: f32,
    /// Its middle in the world, how far it is turned as the giant sees it, and which side of it shows.
    at: Vec2,
    deep: f32,
    turn: f32,
    side: f32,
    v: Vec2,
    spin: f32,
    /// Where it lay when the heap woke up.
    from: (Vec2, f32, f32),
    home: bool,
    /// How far it has jumped out of its place.
    shake: [Spring; 3],
}

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Whole,
    /// Lies around.
    Loose,
    /// Seconds since it woke up.
    Rising(f32),
}

pub struct Golem {
    b: Brute,
    rocks: Vec<Rock>,
    stones: Body,
    fires: Body,
    form: Form,
    heat: Spring,
    slabs: Slabs,
    crumbs: Crumbs,
    chips: [Rgb; 2],
    soil: [Rgb; 2],
    hot: Rgb,
    /// Where its wrists are when the fists lie on the ground in front of it.
    hits: [Vec2; 2],
    /// How hard the hardest rock came down in this step.
    thud: f32,
}

impl Golem {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        let coat = coat(hues, rng);
        let (light, dark) = (ink(hues, Hue::Stone), Paint::new(against(hues, screen(hues[Hue::Stone2]))));
        let fire = screen(hues[Hue::Fire]);
        let water = screen(hues[Hue::Water]);
        let (glow, core) = if coat == Coat::Ice { (mix_rgb(water, [0.35, 0.85, 1.0], 0.45), [0.55, 0.92, 1.0]) } else { (mix_rgb(fire, [1.0, 0.25, 0.05], 0.30), fire) };
        let mut stones = Body::default();
        let mut rocks = Vec::new();
        for (i, (joint, mid, corners, z, when)) in ROCKS.into_iter().enumerate() {
            let line: Line = poly(corners).iter().map(|p| *p * rng.range(0.95, 1.06) + vec2(rng.signed(), rng.signed()) * 0.018).collect();
            let far = z < -0.07;
            let c = Paint { top: mix_rgb(light.top, dark.top, rng.range(0.45, 0.85)), low: dark.top, edge: mix_rgb(light.top, [1.0, 0.98, 0.94], 0.30), ..light }.of(Stuff::Crumpled);
            let mut d = Desk::new(0.013);
            boulder(&mut d, rng, &line, c, 0.52);
            dress(&mut d, rng, i, &line, coat, hues, glow);
            let own = stones.joint(None, 0.0, 0.0);
            let model = d.done();
            if far { stones.far(own, z, model) } else { stones.add(own, z, model) }
            let wide = line.iter().map(|p| p.length()).fold(0.0, f32::max);
            rocks.push(Rock { joint, mid: vec2(mid.0, mid.1), hull: line, wide, when: when + 0.03 * rng.signed(), at: Vec2::ZERO, deep: 0.0, turn: 0.0, side: 1.0, v: Vec2::ZERO, spin: 0.0, from: (Vec2::ZERO, 0.0, 1.0), home: true, shake: [Spring::default(); 3] });
        }
        let mut fires = Body::default();
        for (_, _, (rx, ry), z, _) in FIRES {
            let mut d = Desk::new(0.012);
            let l: Line = star(1.0, 0.70, 7).iter().map(|p| vec2(p.x * rx, p.y * ry) * rng.range(0.85, 1.15)).collect();
            d.lay(&l, 0.0, Paint { edge: core, ..Paint::fade(core, glow) }.glow(0.55).of(Stuff::Tissue));
            let own = fires.joint(None, 0.0, 0.0);
            fires.sheet(own, z, d);
        }
        // Its only eye lies in front of the socket.
        let mut d = Desk::new(0.012);
        d.lay(&poly(&[(0.04, 0.10), (0.20, -0.01), (0.47, -0.03), (0.43, 0.07), (0.24, 0.14)]), 0.0, Paint { edge: glow, ..Paint::fade(core, glow) }.glow(1.0).of(Stuff::Tissue));
        d.lay(&poly(&[(0.24, 0.10), (0.28, 0.0), (0.33, 0.01), (0.31, 0.11)]), 0.012, Paint::new([1.0, 1.0, 0.95]).glow(1.0));
        let own = fires.joint(None, 0.0, 0.0);
        fires.sheet(own, 0.205, d);
        let stone = [light.top, dark.top];
        Self { b: Brute::new(BONES, size, &STAND, rng), rocks, stones, fires, form: Form::Whole, heat: Spring { x: 0.8, v: 0.0 }, slabs: Slabs::new(hues, rng), crumbs: Crumbs::default(), chips: stone, soil: soil(hues), hot: hues[if coat == Coat::Ice { Hue::Water } else { Hue::Fire }], hits: [Vec2::ZERO; 2], thud: 0.0 }
    }

    fn down(&self) -> bool {
        matches!(self.b.deed, Deed::Rest | Deed::Fall)
    }

    /// What it wants to look like, and how it gets there.
    fn pose(&self) -> (Pose, Urge) {
        let t = self.b.since;
        let calm = self.b.alive(STAND);
        let shiver = |k: f32, salt: f32| k * noise1(self.b.time * 11.0 + salt);
        if let Form::Rising(t) = self.form {
            // It kneels until its back is there, and pushes itself up with the last rocks.
            let up = smoothstep(1.35, 2.25, t);
            let low = Pose { hip: vec2(0.10, -0.62), belly: 0.55, chest: 0.55, head: 0.75, jaw: 0.0, arms: [arm(0.10, 0.80, 0.0), arm(0.25, 0.78, 0.0)] };
            let proud = Pose { hip: vec2(-0.12, 0.02), belly: -0.12, chest: -0.20, head: -0.35, jaw: 0.45, arms: [arm(-0.55, 0.92, 0.3), arm(0.95, 0.92, 0.3)] };
            let p = low.mix(&STAND, up).mix(&proud, smoothstep(1.75, 2.1, t) * (1.0 - smoothstep(2.25, 2.45, t)));
            return (p, Urge::Flow(1.9, 1.8, 0.6));
        }
        match self.b.deed {
            Deed::WindUp | Deed::Breathe { .. } => {
                if t < 0.24 {
                    // Down first: there is a lot to lift.
                    return (Pose { hip: vec2(-0.02, -0.42), belly: 0.42, chest: 0.40, head: 0.1, jaw: 0.0, arms: [arm(-0.55, 0.86, 0.2), arm(-0.35, 0.86, 0.2)] }, Urge::Flow(2.6, 2.4, 0.8));
                }
                let k = smoothstep(0.3, 1.0, t);
                let p = Pose {
                    hip: vec2(-0.30 + shiver(0.02 * k, 1.0), -0.02 + shiver(0.015 * k, 2.0)),
                    belly: -0.26 + shiver(0.02 * k, 3.0),
                    chest: -0.40 + shiver(0.03 * k, 4.0),
                    head: -0.05,
                    jaw: 0.35,
                    arms: [arm(3.42 + shiver(0.05 * k, 5.0), 0.82, 0.35), arm(3.24 + shiver(0.05 * k, 6.0), 0.86, 0.30)],
                };
                (p, Urge::Flow(1.35, 1.45, 0.72))
            }
            Deed::Blow => {
                let arms: [Arm; 2] = std::array::from_fn(|i| self.b.toward(i, self.hits[i], -0.2));
                let low = Pose { hip: vec2(0.50, -0.40), belly: 0.62, chest: 0.50, head: 0.10, jaw: 0.6, arms };
                if t < HIT {
                    (low, Urge::Hurl)
                } else if t < 0.62 {
                    // Everything that is not on the ground yet goes on.
                    (Pose { hip: vec2(0.46, -0.50), belly: 0.68, chest: 0.56, head: 0.30, ..low }, Urge::Flow(3.0, 3.0, 0.5))
                } else {
                    (calm, Urge::Flow(0.85, 0.80, 0.8))
                }
            }
            Deed::Hurt if t < 0.17 => (Pose { hip: vec2(-0.42, -0.12), belly: -0.34, chest: -0.42, head: -0.65, jaw: 0.6, arms: [arm(1.25, 0.80, -0.5), arm(1.0, 0.85, -0.4)] }, Urge::Flow(5.0, 4.0, 0.7)),
            Deed::Hurt => (Pose { hip: vec2(-0.14, -0.24), belly: 0.34, chest: 0.30, head: 0.35, ..calm }, Urge::Flow(1.4, 1.2, 0.55)),
            Deed::Roar if t < 0.34 => (Pose { hip: vec2(-0.05, -0.36), belly: 0.40, chest: 0.52, head: 0.6, jaw: 0.0, arms: [arm(0.75, 0.62, 0.6), arm(0.95, 0.60, 0.6)] }, Urge::Flow(2.4, 2.4, 0.8)),
            Deed::Roar if t < 1.35 => {
                let p = Pose {
                    hip: vec2(0.12, -0.10 + shiver(0.02, 1.0)),
                    belly: -0.10 + shiver(0.03, 2.0),
                    chest: -0.34 + shiver(0.04, 3.0),
                    head: -0.35 + shiver(0.07, 4.0),
                    jaw: 0.85 + shiver(0.10, 5.0),
                    arms: [arm(-0.95 + shiver(0.07, 6.0), 0.95, 0.3), arm(1.75 + shiver(0.07, 7.0), 0.95, 0.3)],
                };
                (p, Urge::Flow(3.4, 2.8, 0.5))
            }
            Deed::Rest | Deed::Fall => (Pose { hip: vec2(-0.05, -0.55), belly: 0.35, chest: 0.45, head: 0.8, jaw: 0.3, arms: [arm(0.1, 0.95, 0.0), arm(0.3, 0.95, 0.0)] }, Urge::Flow(1.6, 1.4, 0.7)),
            _ => (calm, Urge::Flow(1.25, 1.05, 0.62)),
        }
    }

    /// Where a rock belongs right now: its middle, its depth and how far it is turned.
    fn seat(&self, i: usize) -> (Vec2, f32, f32) {
        let r = &self.rocks[i];
        let Some(place) = self.b.places.get(r.joint) else { return (self.b.at, 0.0, 0.0) };
        let [x, y, a] = r.shake.map(|s| s.x);
        let p = place.point(v3(r.mid.x + x, r.mid.y + y, 0.0));
        // Shoulders roll along with their arms.
        let roll = KNOBS.iter().position(|k| *k == i).map_or(0.0, |k| 0.32 * self.b.angles[ARM[k]]);
        (vec2(p.x, p.y), p.z - self.b.z, self.b.angles[r.joint] + a + roll)
    }

    /// All rocks jump out of their places a little, those close to `from` most.
    fn rattle(&mut self, rng: &mut Rng, power: f32, from: Vec2) {
        for r in &mut self.rocks {
            let d = r.at - from;
            let k = power / (1.0 + 0.5 * d.length() / self.b.size);
            let way = (d.normalized() + vec2(0.4 * rng.signed(), 0.4 * rng.signed())) * (k * rng.range(0.5, 1.2));
            let side = if self.b.side.x < 0.0 { -1.0 } else { 1.0 };
            r.shake[0].v += way.x * side;
            r.shake[1].v += way.y;
            r.shake[2].v += 1.6 * k * rng.signed();
        }
    }

    /// The glow is gone and nothing holds them any more.
    fn crumble(&mut self, rng: &mut Rng, wild: f32) {
        self.form = Form::Loose;
        self.b.holds = [None; 2];
        let side = if self.b.side.x < 0.0 { -1.0 } else { 1.0 };
        for r in &mut self.rocks {
            r.home = false;
            r.side = side;
            let out = (r.at.x - self.b.at.x) / self.b.size;
            r.v = vec2(out * (0.4 + 0.9 * wild) + 0.5 * wild * rng.signed(), wild * rng.range(-0.4, 1.4)) * self.b.size.sqrt();
            r.spin = (1.0 + 2.4 * wild) * rng.signed();
        }
    }

    /// Loose rocks fall, roll over their corners and push each other away.
    fn tumble(&mut self, dt: f32, land: &Land) {
        let size = self.b.size;
        let steps = (dt / 0.009).ceil().max(1.0);
        let h = dt / steps;
        let mut thud = 0.0f32;
        for _ in 0..steps as usize {
            for r in &mut self.rocks {
                r.v.y -= 14.0 * h;
                r.at += r.v * h;
                r.turn += r.spin * h;
                let (s, c) = r.turn.sin_cos();
                let mut deep = (0.0f32, Vec2::ZERO);
                for p in &r.hull {
                    let q = vec2((p.x * c - p.y * s) * r.side, p.x * s + p.y * c) * size;
                    let under = land.y(r.at.x + q.x) - r.at.y - q.y;
                    if under > deep.0 {
                        deep = (under, q);
                    }
                }
                if deep.0 > 0.0 {
                    let q = deep.1;
                    r.at.y += deep.0 * 0.7;
                    // Seen by the world a mirrored rock turns the other way.
                    let w = r.spin * r.side;
                    let heavy = (0.42 * r.wide * size).powi(2).max(1e-3);
                    let (down, along) = (r.v.y + w * q.x, r.v.x - w * q.y);
                    if down < 0.0 {
                        thud = thud.max(-down * r.wide);
                        let bounce = if down < -2.2 { 1.22 } else { 1.0 };
                        let j = -bounce * down / (1.0 + q.x * q.x / heavy);
                        let k = (-along / (1.0 + q.y * q.y / heavy)).clamp(-0.65 * j, 0.65 * j);
                        r.v += vec2(k, j);
                        r.spin += (q.x * j - q.y * k) / heavy * r.side;
                    }
                    r.spin *= (-3.0 * h).exp();
                    r.v.x *= (-2.0 * h).exp();
                }
                r.spin = r.spin.clamp(-14.0, 14.0);
            }
            for i in 1..self.rocks.len() {
                let (before, rest) = self.rocks.split_at_mut(i);
                let b = &mut rest[0];
                for a in before {
                    let d = b.at - a.at;
                    let near = 0.60 * (a.wide + b.wide) * size - d.length();
                    if near > 0.0 {
                        let n = if d.length() > 1e-3 { d.normalized() } else { vec2(0.0, 1.0) };
                        let (ma, mb) = (a.wide * a.wide, b.wide * b.wide);
                        let share = ma / (ma + mb);
                        let by = near.min(0.02 * size);
                        b.at += n * (by * share);
                        a.at -= n * (by * (1.0 - share));
                        let meet = (b.v - a.v).dot(n);
                        if meet < 0.0 {
                            b.v -= n * (meet * share);
                            a.v += n * (meet * (1.0 - share));
                        }
                    }
                }
            }
        }
        self.thud = thud;
    }
}

impl Golem {
    /// The heap wakes up: rocks slide together, jump and lock, from the feet to the head.
    fn rise(&mut self, t: f32, s: &Scene<'_>, rng: &mut Rng) {
        for i in 0..self.rocks.len() {
            let (at, deep, turn) = self.seat(i);
            let c = self.b.side.x;
            let size = self.b.size;
            let r = &mut self.rocks[i];
            if r.home {
                (r.at, r.deep, r.turn, r.side) = (at, deep, turn, c);
                continue;
            }
            let k = ((t - r.when) / FLIGHT).clamp(0.0, 1.0);
            // It trembles first, more and more.
            let nerve = smoothstep(0.0, r.when.max(0.3), t) * (1.0 - k);
            let shiver = vec2(noise1(s.time * 13.0 + i as f32 * 7.7), noise1(s.time * 15.0 + i as f32 * 5.1).abs() * 1.6) * (0.035 * nerve * size);
            let (from, lay, side) = r.from;
            // Along the ground at first, then up, faster and faster as if a magnet pulled it.
            let (x, y) = (k.powf(1.5), k.powf(2.3));
            let hop = (PI * k).sin() * (0.10 + 0.35 * (at.y - from.y).max(0.0) / size) * (1.0 - k) * size;
            r.at = vec2(lerp(from.x, at.x, x), lerp(from.y, at.y, y) + hop) + shiver;
            let way = (turn - lay + PI).rem_euclid(TAU) - PI;
            r.turn = lay + way * y + 0.05 * nerve * noise1(s.time * 11.0 + i as f32 * 3.3);
            r.side = lerp(side, c, x);
            r.deep = deep * x;
            if k >= 1.0 {
                r.home = true;
                let hit = (at - from).normalized();
                let heavy = r.wide;
                r.shake = [Spring { x: 0.0, v: hit.x * c * 1.3 }, Spring { x: 0.0, v: hit.y * 1.5 }, Spring { x: 0.0, v: 1.6 * rng.signed() }];
                self.b.sag.v -= 1.1 * heavy;
                self.heat.v += 2.5;
                self.crumbs.throw(rng, at, self.b.z + 0.1, Burst { many: 4, size: 0.055 * size, way: vec2(0.0, 0.9), wild: 2.2, colors: self.chips, light: 0.0, shape: Shape::Shred });
                self.rattle(rng, 0.35 * heavy, at);
            }
        }
    }

    /// The heap as it lies there before anybody has seen it.
    fn heap(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        self.b.step(s, &STAND, Urge::Flow(1.0, 1.0, 1.0));
        for i in 0..self.rocks.len() {
            (self.rocks[i].at, self.rocks[i].deep, self.rocks[i].turn) = self.seat(i);
        }
        self.crumble(rng, 0.0);
        for _ in 0..200 {
            self.tumble(1.0 / 60.0, s.land);
        }
        self.heat = Spring::default();
    }

    fn eye(&self) -> Vec2 {
        self.b.point(HEAD, 0.44, 0.17)
    }
}

impl Beast for Golem {
    fn at(&self) -> Vec2 {
        self.b.at
    }

    fn put(&mut self, at: Vec2) {
        let by = at - self.b.at;
        for r in &mut self.rocks {
            r.at += by;
            r.from.0 += by;
        }
        self.b.put(at);
    }

    fn face(&mut self, side: f32) {
        self.b.face(side);
    }

    fn depth(&mut self, z: f32) {
        self.b.z = z;
    }

    fn size(&self) -> [f32; 2] {
        [1.3 * self.b.size, 4.0 * self.b.size]
    }

    fn tell(&mut self, deed: Deed) {
        self.b.tell(deed);
    }

    fn deed(&self) -> Deed {
        self.b.deed
    }

    fn landed(&self) -> bool {
        self.b.landed
    }

    fn mouth(&self) -> Vec2 {
        self.b.point(JAW, 0.40, 0.05)
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        let dt = s.dt;
        let size = self.b.size;
        if self.b.fresh() && self.down() {
            self.heap(s, rng);
        }
        self.b.tick(dt, [1.9, 1.1, 1.75]);
        match self.form {
            Form::Whole if self.down() && self.b.since > 0.42 => self.crumble(rng, if self.b.deed == Deed::Fall { 1.0 } else { 0.25 }),
            Form::Rising(_) if self.down() => self.crumble(rng, 0.4),
            Form::Loose if !self.down() => {
                self.form = Form::Rising(0.0);
                for r in &mut self.rocks {
                    r.from = (r.at, r.turn, r.side);
                    r.home = false;
                }
            }
            Form::Rising(t) if t >= RISEN => self.form = Form::Whole,
            _ => {}
        }
        if let Form::Rising(t) = &mut self.form {
            // Whatever it was told has to wait until it has got a body.
            *t += dt;
            self.b.since = 0.0;
            self.b.landed = false;
        }
        self.b.busy = self.form != Form::Whole;
        for (i, (x, up)) in [(2.02, 0.60), (1.74, 0.58)].into_iter().enumerate() {
            let p = self.b.there(vec2(x, 0.0));
            self.hits[i] = vec2(p.x, s.land.y(p.x) + up * size);
        }
        let (pose, urge) = self.pose();
        self.b.step(s, &pose, urge);
        let wait = self.b.deed == Deed::Blow && self.b.since > HIT;
        if self.b.landed {
            self.b.holds = [Some(self.hits[NEAR]), Some(self.hits[FAR])];
            let at = (self.hits[NEAR] + self.hits[FAR]) * 0.5 - vec2(0.0, 0.5 * size);
            self.b.sag.v -= 1.6;
            self.rattle(rng, 2.4, at);
            self.heat = Spring { x: 2.4, v: 0.0 };
            self.slabs.raise(rng, s.land, at.x, self.b.z, 1.15 * size, 9, 0.75 * size, 0.55);
            self.crumbs.throw(rng, at, self.b.z + 0.15, Burst { many: 26, size: 0.085 * size, way: vec2(0.5 * self.b.way(), 3.6), wild: 4.2, colors: self.soil, light: 0.0, shape: Shape::Shred });
            self.crumbs.throw(rng, at, self.b.z + 0.15, Burst { many: 12, size: 0.10 * size, way: vec2(0.0, 2.4), wild: 3.4, colors: self.chips, light: 0.0, shape: Shape::Shred });
        } else if !wait || self.b.since > 0.62 {
            // One fist comes out of the ground, then the other one.
            self.b.holds[NEAR] = None;
            if !wait || self.b.since > 0.80 {
                self.b.holds[FAR] = None;
            }
        }
        if self.b.deed == Deed::Hurt && self.b.since <= dt * 1.5 {
            let at = self.b.point(CHEST, 0.6, 0.6);
            self.rattle(rng, 3.0, at);
            self.heat.x = 1.9;
            self.crumbs.throw(rng, at, self.b.z + 0.2, Burst { many: 16, size: 0.075 * size, way: vec2(1.6 * self.b.way(), 1.5), wild: 3.4, colors: self.chips, light: 0.0, shape: Shape::Shred });
        }
        for i in 0..2 {
            if self.b.gait.hit[i] {
                let x = self.b.gait.feet[i].x;
                let at = vec2(x, s.land.y(x));
                let k = (0.4 + 0.2 * self.b.speed.abs()).min(1.3);
                self.rattle(rng, 0.55 * k, at);
                self.crumbs.throw(rng, at, self.b.z + 0.2, Burst { many: (7.0 * k) as usize, size: 0.06 * size, way: vec2(0.0, 1.3 * k), wild: 1.6 * k, colors: self.soil, light: 0.0, shape: Shape::Shred });
            }
        }
        if self.b.deed == Deed::Roar && self.b.since > 0.36 && self.b.since < 1.3 && rng.rate(16.0, dt) {
            let at = self.b.point(CHEST, 0.2 + rng.signed(), 0.6 + 0.6 * rng.signed());
            self.rattle(rng, 0.9, at);
        }
        for r in &mut self.rocks {
            for (i, x) in r.shake.iter_mut().enumerate() {
                x.step(0.0, 4.2 + i as f32 * 0.5, 0.30, dt);
            }
        }
        match self.form {
            Form::Whole => {
                for i in 0..self.rocks.len() {
                    let (at, deep, turn) = self.seat(i);
                    let r = &mut self.rocks[i];
                    // Nothing really touches: every rock floats a little for itself.
                    let float = vec2(noise1(s.time * 0.9 + i as f32 * 3.7), noise1(s.time * 1.1 + i as f32 * 5.9)) * (0.014 * size);
                    r.v = (at + float - r.at) / dt.max(1e-3);
                    (r.at, r.deep, r.turn, r.side, r.home) = (at + float, deep, turn, self.b.side.x, true);
                }
            }
            Form::Loose => {
                self.tumble(dt, s.land);
                if self.thud > 2.0 {
                    let x = self.b.at.x + 0.9 * size * rng.signed();
                    self.crumbs.throw(rng, vec2(x, s.land.y(x)), self.b.z + 0.2, Burst { many: 5, size: 0.07 * size, way: vec2(0.0, 1.6), wild: 2.0, colors: self.soil, light: 0.0, shape: Shape::Shred });
                }
            }
            Form::Rising(t) => self.rise(t, s, rng),
        }
        let a = s.audio;
        let goal = match (self.form, self.b.deed) {
            (Form::Loose, _) => 0.0,
            (Form::Rising(t), _) => 0.25 + 0.5 * smoothstep(0.2, 2.0, t),
            // The glow goes out before the rocks fall.
            (_, Deed::Rest | Deed::Fall) => 0.5 * (1.0 - smoothstep(0.0, 0.32, self.b.since)) * (0.6 + 0.6 * noise1(s.time * 23.0)).max(0.0),
            (_, Deed::WindUp | Deed::Breathe { .. }) => 1.35 + 0.25 * noise1(s.time * 9.0),
            (_, Deed::Roar) => 1.7 + 0.4 * noise1(s.time * 12.0),
            _ => 0.72 + 0.10 * noise1(s.time * 1.3) + 0.45 * a.bass * a.loud + 0.30 * a.pulse,
        };
        self.heat.step(goal, 2.6, 0.7, dt);
        self.slabs.step(dt);
        self.crumbs.step(dt, s.land);
    }

    fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>) {
        let b = &self.b;
        let heat = self.heat.x.clamp(0.0, 3.0);
        let places: Vec<Place> = self.rocks.iter().map(|r| stand(v3(r.at.x, r.at.y, b.z + r.deep), r.side, b.size, r.turn)).collect();
        self.stones.draw(film, &places, tone, cut);
        if heat > 0.03 && self.form != Form::Loose {
            let sparks: Vec<Place> = FIRES
                .iter()
                .map(|f| (f.0, f.1, f.4))
                .chain([(HEAD, (0.12, 0.14), BROW)])
                .map(|(joint, (x, y), rock)| {
                    let on = if self.rocks[rock].home { heat.min(1.0).sqrt() } else { 0.0 };
                    let flick = 1.0 + 0.10 * noise1(film.time * 7.0 + rock as f32 * 9.1);
                    b.places.get(joint).map_or(Place::default(), |p| *p * Place::new(v3(x, y, 0.0), Quat::default(), (on * if rock == BROW { 1.0 } else { flick }).max(0.001)))
                })
                .collect();
            self.fires.draw(film, &sparks, &Tone { glow: tone.glow * heat, ..*tone }, cut);
            if self.rocks[BROW].home && cut.is_none() {
                let e = self.eye();
                film.glows.push(Glow::new(Air::Halo, v3(e.x, e.y, b.z + 0.32), 0.55 * b.size, self.hot.map(|c| c * 0.42 * heat)));
            }
            let c = b.point(CHEST, 0.1, 0.4);
            film.light(v3(c.x, c.y, b.z + 0.9), 3.6 * b.size, self.hot.map(|c| c * 0.55 * heat));
        }
        if let Form::Rising(t) = self.form {
            // Something wakes up below the stones.
            let k = smoothstep(0.0, 0.5, t) * (1.0 - smoothstep(1.2, 2.0, t)) * (0.8 + 0.3 * noise1(film.time * 17.0));
            let at = v3(b.at.x, b.at.y + 0.35 * b.size, b.z + 0.3);
            film.glows.push(Glow::new(Air::Halo, at, 1.9 * b.size, self.hot.map(|c| c * 0.5 * k)));
            film.light(at, 4.0 * b.size, self.hot.map(|c| c * 1.8 * k));
        }
        self.slabs.draw(film);
        self.crumbs.draw(film);
    }
}

/// Moss where it is green, ice where it is white, fire in the cracks where it is dark.
fn coat(hues: &Hues, rng: &mut Rng) -> Coat {
    let light = |h: Hue| screen(hues[h]).iter().sum::<f32>() / 3.0;
    let turf = screen(hues[Hue::Turf]);
    if light(Hue::Turf) > 0.78 && turf[2] > turf[0] {
        Coat::Ice
    } else if light(Hue::Sky1) < 0.42 || rng.chance(0.2) {
        Coat::Lava
    } else {
        Coat::Moss
    }
}

/// What lies on a rock and hangs from it.
fn dress(d: &mut Desk, rng: &mut Rng, i: usize, line: &[Vec2], coat: Coat, hues: &Hues, glow: Rgb) {
    let (mut lo, mut hi) = (vec2(f32::MAX, f32::MAX), vec2(f32::MIN, f32::MIN));
    for p in line {
        (lo, hi) = (lo.min(*p), hi.max(*p));
    }
    let big = matches!(i, 8..=12 | 15 | 16 | 20);
    if i == BROW {
        // The socket of the eye, and the rock above it.
        d.lay(&poly(&[(-0.02, 0.14), (0.14, -0.08), (0.50, -0.12), (0.52, 0.08), (0.30, 0.20)]), 0.055, ink(hues, Hue::Front).of(Stuff::Crumpled));
        d.lay(&poly(&[(-0.10, 0.22), (0.10, 0.12), (0.34, 0.06), (0.60, 0.03), (0.50, 0.17), (0.28, 0.27), (0.06, 0.33)]), 0.10, ink(hues, Hue::Stone).shade(0.10).of(Stuff::Crumpled).tilt(-0.1, 0.5));
    }
    if matches!(i, 17 | 18) {
        // Knuckles.
        for k in 0..4 {
            let x = -0.27 + 0.20 * k as f32;
            let l: Line = poly(&[(x - 0.09, -0.10), (x - 0.10, -0.32), (x + 0.02, -0.40), (x + 0.10, -0.30), (x + 0.09, -0.08)]);
            d.lay(&l, 0.062 + 0.006 * (k % 2) as f32, ink(hues, Hue::Stone).shade(-0.12 + 0.07 * rng.unit()).of(Stuff::Crumpled).tilt(0.12 * (k as f32 - 1.5), -0.15));
        }
    }
    // The upper edge of the rock from left to right.
    let mut top: Line = line.iter().filter(|p| p.y > lerp(lo.y, hi.y, 0.52)).copied().collect();
    top.sort_by(|a, b| a.x.total_cmp(&b.x));
    let along = |x: f32| -> f32 {
        let i = top.iter().position(|p| p.x >= x).unwrap_or(top.len() - 1).max(1);
        let (a, b) = (top[i - 1], top[i]);
        lerp(a.y, b.y, ((x - a.x) / (b.x - a.x).max(1e-3)).clamp(0.0, 1.0))
    };
    let cover = |d: &mut Desk, rng: &mut Rng, deep: f32, share: f32, z: f32, paint: Paint| {
        let (a, b) = (top[0], top[top.len() - 1]);
        let (from, to) = (lerp((a.x + b.x) * 0.5, a.x, share), lerp((a.x + b.x) * 0.5, b.x, share));
        let mut l: Line = vec![vec2(from, along(from) + 0.01)];
        l.extend(top.iter().filter(|p| p.x > from + 0.02 && p.x < to - 0.02).map(|p| *p + vec2(0.0, 0.05)));
        l.push(vec2(to, along(to) + 0.01));
        let n = (((to - from) / 0.085) as usize).max(3);
        for k in 0..n {
            let x = lerp(to, from, (k as f32 + 0.5) / n as f32);
            let hang = deep * if k % 2 == 0 { rng.range(0.75, 1.5) } else { rng.range(0.25, 0.5) };
            l.push(vec2(x, along(x) - hang * ((k as f32 + 0.8) / n as f32 * PI).sin().max(0.25)));
        }
        d.lay(&l, z, paint);
    };
    if top.len() < 2 {
        return;
    }
    match coat {
        Coat::Moss if big || rng.chance(0.35) => {
            let moss = ink(hues, Hue::Turf).of(Stuff::Rough);
            cover(d, rng, 0.24, 1.0, 0.062, moss.shade(-0.30));
            cover(d, rng, 0.14, 0.80, 0.085, moss.shade(0.06));
        }
        Coat::Ice => {
            if big {
                cover(d, rng, 0.17, 1.0, 0.062, ink(hues, Hue::Cap).of(Stuff::Rough));
            }
            let ice = Paint { edge: [1.0; 3], ..Paint::fade(mix_rgb(screen(hues[Hue::Water]), [1.0; 3], 0.55), [0.93, 0.98, 1.0]) }.glow(0.10);
            let n = if big { 5 } else { 2 };
            for k in 0..n {
                let x = lerp(lo.x, hi.x, (k as f32 + 0.5 + 0.3 * rng.signed()) / n as f32);
                let y = line.iter().filter(|p| (p.x - x).abs() < 0.35).map(|p| p.y).fold(0.0, f32::min) + 0.07;
                let (w, h) = (rng.range(0.035, 0.06), rng.range(0.14, 0.34));
                d.lay(&poly(&[(x - w, y + 0.03), (x + 0.2 * w, y - h), (x + w, y + 0.04)]), 0.05 + 0.008 * (k % 2) as f32, ice);
            }
        }
        Coat::Lava => {
            // Cracks from the edge to the middle.
            for _ in 0..if big { 2 } else { usize::from(rng.chance(0.6)) } {
                let a = line[rng.below(line.len())] * 0.92;
                let end = a * -0.12 + vec2(rng.signed(), rng.signed()) * 0.12;
                let side = vec2(a.y, -a.x).normalized() * 0.09;
                let l = strip(&[a, a + (end - a) * 0.33 + side, a + (end - a) * 0.66 - side * 0.8, end], 0.085, 0.012);
                d.lay(&l, 0.060, Paint::fade(mix_rgb(glow, [1.0, 0.95, 0.7], 0.4), glow).glow(0.9).of(Stuff::Tissue));
            }
        }
        Coat::Moss => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tale::saga::air::Scheme;

    #[test]
    fn every_golem_can_be_cut_and_stays_inside_its_budget() {
        for (i, s) in [Scheme::Ember, Scheme::Blood, Scheme::Violet, Scheme::Rust, Scheme::Frost, Scheme::Gilded, Scheme::Wild, Scheme::Moss, Scheme::Bone].into_iter().enumerate() {
            let g = Golem::new(&s.hues(), &mut Rng::new(0.1 * i as f32, 3), 1.0);
            let corners: usize = g.stones.sheets.iter().chain(&g.fires.sheets).map(|s| s.model.corners.len()).sum();
            assert!(corners < 12_000, "{s:?}: {corners}");
            assert!(g.stones.sheets.iter().all(|s| s.model.corners.iter().all(|c| c.at.iter().all(|v| v.is_finite()))));
        }
    }
}
