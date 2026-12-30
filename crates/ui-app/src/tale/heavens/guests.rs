//! Small things that pass by: meteors, lightning, moths, balloons, spiral galaxies.

use std::f32::consts::{PI, TAU};

use egui::{vec2, Vec2};

use super::pen::{Pen, Tint};
use super::World;
use crate::progress_bar::scene::rng::{hash, lerp, mix_rgb, noise1, scale_rgb, smoothstep, Rgb, Rng};

#[derive(Debug, Clone, Copy)]
pub struct Meteor {
    pub p: Vec2,
    pub v: Vec2,
    pub r: f32,
    /// Hits the ground at this height.
    pub floor: f32,
    /// Which hill that is.
    pub hill: usize,
    pub color: Rgb,
}

impl Meteor {
    pub fn draw(&self, pen: &mut Pen, w: &World) {
        let d = self.v.normalized();
        let side = vec2(-d.y, d.x);
        let long = 150.0 + self.v.length() * 0.22;
        for i in 0..5 {
            let f = i as f32 - 2.0;
            let wob = noise1(w.t * 9.0 + f * 7.0 + self.p.x * 0.01) * self.r;
            let from = self.p - d * long * (1.0 - 0.17 * f.abs()) + side * (f * self.r * 1.3 + wob);
            pen.beam(from, 0.3, self.p + side * f * self.r * 0.35, self.r * 0.55, Tint(self.color, 0.55 - 0.12 * f.abs()));
        }
        pen.glow(self.p, self.r * 13.0, Tint(self.color, 0.65));
        pen.glint(self.p, self.r * 1.1, 7.0, 0.2, [1.0, 0.95, 0.82]);
    }
}

/// A flash that found its way down; `age` in seconds.
#[derive(Debug, Clone)]
pub struct Bolt {
    way: Vec<Vec2>,
    arms: Vec<Vec<Vec2>>,
    pub age: f32,
}

impl Bolt {
    pub fn new(rng: &mut Rng, from: Vec2, to: Vec2) -> Self {
        let mut run = |a: Vec2, b: Vec2, n: usize, wild: f32| -> Vec<Vec2> {
            let side = vec2(-(b - a).y, (b - a).x).normalized();
            let mut off = 0.0;
            (0..=n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    off += rng.signed() * wild;
                    a + (b - a) * t + side * off * (t * PI).sin()
                })
                .collect()
        };
        let way = run(from, to, 16, 30.0);
        let arms = (0..5).map(|i| { let a = way[3 + i * 2]; let d = vec2(if i % 2 == 0 { 1.0 } else { -1.0 } * 90.0, 110.0); run(a, a + d, 6, 16.0) }).collect();
        Self { way, arms, age: 0.0 }
    }

    /// How brightly it lights up a cloud at this place.
    pub fn light(&self, x: f32) -> f32 {
        let d = (x - self.way[0].x) / 190.0;
        (-d * d).exp() * (-self.age * 5.0).exp()
    }

    pub fn draw(&self, pen: &mut Pen, c: Rgb) {
        // It flickers twice and is gone.
        let k = (-self.age * 7.0).exp() * (0.65 + 0.35 * (self.age * 70.0).cos());
        pen.stroke(&self.way, Tint(c, k), |t| 4.6 * (1.0 - 0.6 * t));
        for p in self.way.windows(2) {
            pen.beam(p[0], 9.0, p[1], 9.0, Tint(c, 0.25 * k));
        }
        for a in &self.arms {
            pen.stroke(a, Tint(c, 0.8 * k), |t| 2.2 * (1.0 - t));
        }
    }
}

/// Moths around a light: they fall towards it, miss it, and come back.
#[derive(Debug, Clone, Copy)]
pub struct Moth {
    pub p: Vec2,
    pub v: Vec2,
    pub s: f32,
    seed: f32,
}

impl Moth {
    pub fn new(rng: &mut Rng, at: Vec2) -> Self {
        Self { p: at, v: vec2(rng.signed(), rng.signed()) * 90.0, s: rng.range(0.7, 1.5), seed: rng.unit() * 100.0 }
    }

    pub fn step(&mut self, w: &World, light: Vec2, dt: f32) {
        let d = light - self.p;
        let r = d.length().max(30.0);
        let flit = vec2(noise1(w.t * 2.1 + self.seed), noise1(w.t * 2.3 + self.seed + 50.0));
        let a = d / r * (170.0 + 130.0 * w.level) * (r / 130.0).min(2.0) + vec2(-d.y, d.x) / r * 70.0 + flit * 420.0 - self.v * 0.9;
        self.v += a * dt;
        self.p += self.v * dt;
    }

    pub fn draw(&self, pen: &mut Pen, w: &World, c: Rgb, ink: Rgb) {
        let d = self.v.normalized();
        let side = vec2(-d.y, d.x);
        let open = 0.25 + 0.75 * (w.t * 17.0 + self.seed).sin().abs();
        for s in [-1.0f32, 1.0] {
            let up = (side * s * open + d * 0.55).normalized();
            let low = (side * s * open - d * 0.75).normalized();
            pen.leaf(self.p, self.p + low * 11.0 * self.s, 4.6 * self.s * (0.3 + 0.7 * open), scale_rgb(c, 0.8), scale_rgb(c, 0.6), 0.4);
            pen.leaf(self.p, self.p + up * 16.0 * self.s, 6.0 * self.s * (0.3 + 0.7 * open), c, scale_rgb(c, 0.7), 0.5);
        }
        pen.line(self.p + d * 5.0 * self.s, 1.4 * self.s, self.p - d * 6.0 * self.s, 0.7 * self.s, ink);
        for s in [-1.0, 1.0] {
            pen.line(self.p + d * 5.0 * self.s, 0.3, self.p + d * 10.0 * self.s + side * s * 4.0 * self.s, 0.3, ink);
        }
    }
}

/// Hot-air balloon with stripes; the flame burns on the beat.
#[allow(clippy::too_many_arguments)]
pub fn balloon(pen: &mut Pen, w: &World, at: Vec2, s: f32, colors: [Rgb; 2], ink: Rgb, haze: Rgb, far: f32) {
    let c = |c: Rgb| mix_rgb(c, haze, far);
    let r = 34.0 * s;
    let tilt = 0.06 * noise1(w.t * 0.5 + at.x * 0.01);
    let q = |x: f32, y: f32| at + vec2(x + y * tilt, y) * s;
    let edge = |a: f32| { let y = -a.cos(); let wide = a.sin() * if y > 0.0 { 1.0 - 0.42 * y * y } else { 1.0 }; vec2(wide, y * if y > 0.0 { 1.25 } else { 1.0 }) };
    let n = 6;
    for i in 0..n {
        let (u0, u1) = (i as f32 / n as f32 * 2.0 - 1.0, (i + 1) as f32 / n as f32 * 2.0 - 1.0);
        let (u0, u1) = ((u0 * PI * 0.5).sin(), (u1 * PI * 0.5).sin());
        let mut shape: Vec<Vec2> = (0..=12).map(|k| { let e = edge(k as f32 / 12.0 * PI * 0.97); at + vec2(e.x * u0 + e.y * 0.0, e.y) * r }).collect();
        shape.extend((0..=12).rev().map(|k| { let e = edge(k as f32 / 12.0 * PI * 0.97); at + vec2(e.x * u1, e.y) * r }));
        let lit = 1.0 - 0.45 * smoothstep(-0.4, 1.0, u0);
        pen.fill(&shape, scale_rgb(c(colors[i % 2]), lit));
    }
    let round: Vec<Vec2> = (0..=24).map(|k| { let a = k as f32 / 24.0 * TAU; let e = edge(if a > PI { TAU - a } else { a }); at + vec2(if a > PI { -e.x } else { e.x }, e.y) * r }).collect();
    pen.stroke(&round, c(ink), |_| 0.9 * s.max(0.5));
    let burn = w.audio.pulse;
    pen.glow(q(0.0, 44.0), 40.0 * s * (0.4 + burn), Tint([1.0, 0.7, 0.3], 0.7 * burn));
    for x in [-7.0, 7.0] {
        pen.line(q(x, 40.0), 0.6 * s, q(x * 0.8, 58.0), 0.6 * s, c(ink));
    }
    pen.cut(&[q(-6.5, 58.0), q(6.5, 58.0), q(5.0, 68.0), q(-5.0, 68.0)], c([0.55, 0.34, 0.20]), c(ink), 0.8 * s);
}

/// A spiral galaxy: `age` lets its arms wind up, `size` in units.
pub fn galaxy(pen: &mut Pen, w: &World, at: Vec2, size: f32, age: f32, k: f32, colors: [Rgb; 2]) {
    // Gas of the arms.
    for i in 0..66 {
        let r = 0.16 + 0.84 * (i / 3) as f32 / 22.0;
        let a = (i % 3) as f32 / 3.0 * TAU + 3.4 * r + age * 0.55 / (0.22 + r);
        let p = vec2(a.cos(), a.sin() * 0.42) * r * size;
        let p = at + vec2(p.x * 0.96 - p.y * 0.28, p.x * 0.28 + p.y * 0.96);
        let ear = w.band(r);
        pen.glow(p, size * (0.16 + 0.10 * r), Tint(mix_rgb(colors[0], colors[1], (r * 1.4).min(1.0)), k * (0.26 + 0.34 * ear) * (1.0 - 0.55 * r) * smoothstep(0.10, 0.45, r)));
    }
    let n = 1100;
    for i in 0..n {
        let h = |j: i32| hash(i * 131 + j * 17);
        let r = h(0).powf(0.78);
        let arm = (i % 3) as f32 / 3.0 * TAU;
        // The inside turns faster: this is what winds up the arms.
        let a = arm + 3.4 * r + (h(1) + h(5) - 1.0) * (0.95 - 0.35 * r) + age * 0.55 / (0.22 + r);
        let p = vec2(a.cos(), a.sin() * 0.42) * r * size;
        let p = at + vec2(p.x * 0.96 - p.y * 0.28, p.x * 0.28 + p.y * 0.96);
        let ear = w.band(r);
        let c = mix_rgb(colors[0], colors[1], r);
        let a = k * (0.35 + 0.65 * ear) * (1.0 - 0.4 * r);
        if h(2) < 0.09 {
            pen.glint(p, 1.0 + 2.0 * ear, 6.0, h(3), Tint(c, a));
        } else {
            pen.dot(p, lerp(0.8, 2.5, h(4) * h(4)) * (0.8 + 0.6 * ear), Tint(mix_rgb(c, [1.0; 3], 0.4), a));
        }
    }
    pen.glow(at, size * 0.40, Tint(colors[0], 0.55 * k));
    pen.glow(at, size * 0.09, Tint([1.0, 0.97, 0.88], 0.8 * k));
}
