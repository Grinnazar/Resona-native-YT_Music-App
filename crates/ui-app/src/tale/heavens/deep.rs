//! The sky itself: gas in engraved lines, a star chart, and sometimes a black star.

use egui::{vec2, Vec2};

use super::pen::{rgb, Land, Pen, Place};
use super::World;
use crate::progress_bar::scene::rng::{ease, Rgb, Rng};

#[derive(Debug, Clone, Copy)]
pub struct Tone {
    /// Ground, two kinds of gas, gold of the chart.
    pub inks: [Rgb; 4],
}

pub const INDIGO: Tone = Tone { inks: [rgb(0x060a20), rgb(0x3f63d8), rgb(0xe07ab8), rgb(0xf0cc80)] };
pub const TEAL: Tone = Tone { inks: [rgb(0x03121c), rgb(0x1f9c9c), rgb(0xf2a65a), rgb(0xffe2a8)] };
pub const WINE: Tone = Tone { inks: [rgb(0x12060f), rgb(0xb82a4c), rgb(0xffb45e), rgb(0xf5d6a4)] };

#[derive(Debug, Clone, Copy, Default)]
struct Nova {
    at: Vec2,
    r: f32,
    force: f32,
}

pub struct Deep {
    pub tone: Tone,
    pub drift: Vec2,
    /// Which way the sky passes, in units per second.
    pub flow: Vec2,
    pub scale: f32,
    pub pole: Vec2,
    pub chart: f32,
    turn: f32,
    /// Black star: place, size, strength, and how hot its disc is.
    pub hole: Vec2,
    pub size: f32,
    pub pull: f32,
    pub heat: f32,
    spin: f32,
    novae: Vec<Nova>,
    pub milk: [f32; 3],
    seed: f32,
}

impl Deep {
    pub fn new(rng: &mut Rng, w: f32, tone: Tone) -> Self {
        Self {
            tone,
            drift: Vec2::ZERO,
            flow: vec2(6.0, 2.0),
            scale: 1.0,
            pole: vec2(w * rng.range(0.3, 0.7), rng.range(-200.0, 200.0)),
            chart: 0.8,
            turn: rng.unit() * 6.0,
            hole: vec2(w * 0.5, 470.0),
            size: 100.0,
            pull: 0.0,
            heat: 1.0,
            spin: 0.0,
            novae: Vec::new(),
            milk: [rng.signed() * 0.9, rng.range(130.0, 240.0), 1.0],
            seed: rng.unit(),
        }
    }

    pub fn nova(&mut self, at: Vec2, force: f32) {
        if self.novae.len() >= 4 {
            self.novae.remove(0);
        }
        self.novae.push(Nova { at, r: 6.0, force });
    }

    pub fn step(&mut self, w: &World, dt: f32) {
        self.drift += self.flow * dt * (0.5 + 0.9 * w.level);
        self.turn += dt * (0.006 + 0.02 * w.level);
        self.spin += dt * (0.5 + 1.3 * w.level);
        for n in &mut self.novae {
            n.r += dt * (180.0 + 520.0 * n.force.min(1.5));
            ease(&mut n.force, 0.0, 0.9, dt);
        }
        self.novae.retain(|n| n.force > 0.02);
    }

    pub fn draw(&self, pen: &mut Pen) {
        let mut l = Land::new(Place::Deep);
        for (i, c) in self.tone.inks.iter().enumerate() {
            l.color(i + 1, *c, 0.0);
        }
        l.knobs[5] = [self.drift.x, self.drift.y, self.scale, self.seed];
        l.knobs[6] = [self.pole.x, self.pole.y, self.turn, self.chart];
        l.knobs[7] = [self.hole.x, self.hole.y, self.size, self.pull];
        l.knobs[8] = [0.26, self.spin, self.heat, 0.0];
        for (slot, n) in l.knobs[9..13].iter_mut().zip(&self.novae) {
            *slot = [n.at.x, n.at.y, n.r, n.force];
        }
        l.knobs[13] = [self.milk[0], self.milk[1], self.milk[2], 1.0];
        pen.land(l);
    }
}
