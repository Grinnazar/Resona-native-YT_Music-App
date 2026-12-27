//! Small things in the air: embers, leaves, petals, feathers, dust, rain.

use super::solid::{v3, Painter, V3};
use crate::progress_bar::scene::rng::{curl, hash, noise1, Rng};
use crate::tale::canvas::{ink, mix_ink, Ink};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Glows, rises, dies.
    Ember,
    /// Glows and drifts slowly.
    Mote,
    /// Falls and tumbles, lies on the ground for a while.
    Leaf,
    Petal,
    Feather,
    /// Flies in an arc.
    Spark,
    Splinter,
    /// Dust and smoke.
    Puff,
}

#[derive(Debug, Clone, Copy)]
pub struct Bit {
    pub kind: Kind,
    pub at: V3,
    pub vel: V3,
    pub age: f32,
    pub life: f32,
    pub hue: Ink,
    look: f32,
}

#[derive(Default)]
pub struct Bits {
    pub list: Vec<Bit>,
}

const MOST: usize = 900;

impl Bits {
    pub fn add(&mut self, rng: &mut Rng, kind: Kind, at: V3, vel: V3, life: f32, hue: Ink) {
        if self.list.len() < MOST {
            self.list.push(Bit { kind, at, vel, age: 0.0, life, hue, look: rng.unit() });
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn burst(&mut self, rng: &mut Rng, kind: Kind, at: V3, force: f32, n: usize, life: f32, hue: impl Fn(f32) -> Ink) {
        for _ in 0..n {
            let d = v3(rng.normal(), rng.normal() + 0.5, rng.normal()).unit() * (force * rng.range(0.3, 1.0));
            let (l, h) = (life * rng.range(0.5, 1.2), hue(rng.unit()));
            self.add(rng, kind, at, d, l, h);
        }
    }

    pub fn step(&mut self, dt: f32, wind: V3, time: f32) {
        for b in &mut self.list {
            b.age += dt;
            let (u, v) = curl(b.at.x * 0.5 + b.look * 3.0, b.at.y * 0.5, time * 0.35 + b.at.z * 0.2);
            let (want, grip, fall) = match b.kind {
                Kind::Ember => (v3(u * 0.5, 0.8 + v * 0.4, 0.0) + wind * 0.3, 1.6, 0.0),
                Kind::Mote => (v3(u * 0.22, 0.05 + v * 0.18, u * 0.1) + wind * 0.12, 1.2, 0.0),
                Kind::Leaf => (v3(u * 1.2, -0.75 + v * 0.7, v * 0.6) + wind * 0.8, 2.0, 0.0),
                Kind::Petal => (v3(u * 0.9, -0.42 + v * 0.5, v * 0.5) + wind * 0.6, 2.2, 0.0),
                Kind::Feather => (v3(u * 0.8 + 0.5 * (time * 2.0 + b.look * 9.0).sin(), -0.30 + v * 0.2, u * 0.3) + wind * 0.4, 2.6, 0.0),
                Kind::Spark => (V3::ZERO, 0.7, 7.0),
                Kind::Splinter => (V3::ZERO, 0.4, 9.8),
                Kind::Puff => (v3(u * 0.3, 0.25, v * 0.2) + wind * 0.4, 1.8, 0.0),
            };
            b.vel += (want - b.vel) * (1.0 - (-grip * dt).exp());
            b.vel.y -= fall * dt;
            b.at += b.vel * dt;
            if b.at.y < 0.01 && matches!(b.kind, Kind::Leaf | Kind::Petal | Kind::Feather | Kind::Splinter | Kind::Spark) {
                b.at.y = 0.01;
                b.vel = b.vel * (-9.0 * dt).exp();
                b.vel.y = b.vel.y.max(0.0);
            }
        }
        self.list.retain(|b| b.age < b.life);
    }

    pub fn draw(&self, p: &mut Painter, time: f32) {
        for b in &self.list {
            let k = b.age / b.life;
            let fade = (1.0 - k).min(1.0);
            match b.kind {
                Kind::Ember | Kind::Mote | Kind::Spark => {
                    let twinkle = 0.65 + 0.35 * noise1(time * 7.0 + b.look * 90.0);
                    p.dot(b.at, b.hue, fade.powf(0.6) * twinkle * 1.3, true);
                }
                Kind::Puff => {
                    let r = 0.05 + 0.22 * k;
                    for i in 0..5 {
                        let a = b.look * 6.0 + i as f32 * 1.26;
                        p.dot(b.at + v3(a.cos() * r, a.sin() * r * 0.7, 0.0), b.hue, 0.55 * fade, false);
                    }
                }
                _ => {
                    // Shows its light or dark side while it tumbles.
                    let turn = (time * (3.0 + 4.0 * b.look) + b.look * 40.0).sin();
                    let side = p.turn.x * (0.022 * turn);
                    let hue = if turn > 0.0 { b.hue } else { mix_ink(b.hue, ink(20, 14, 30), 0.35) };
                    p.dot(b.at, hue, fade.min(1.0 - k * k), false);
                    p.dot(b.at + side, hue, fade.min(1.0 - k * k), false);
                }
            }
        }
    }
}

/// Rain around the camera.
pub fn rain(p: &mut Painter, force: f32, wind: V3, time: f32) {
    let n = (420.0 * force) as i32;
    let eye = p.eye.at;
    let top = eye.y.max(1.5) + 3.5;
    let ahead = p.turn.z;
    let col = p.air.fog.map(|v| ((v * 1.5 + 0.12).min(1.0) * 255.0) as u8);
    for i in 0..n {
        let (a, b, c) = (hash(i * 3), hash(i * 3 + 1), hash(i * 3 + 2));
        let fall = 9.0 + 3.0 * c;
        let y = top - (b * 6.5 + time * fall).rem_euclid(6.5);
        let k = (top - y) / fall;
        let off = v3((a - 0.5) * 14.0, 0.0, (c - 0.5) * 12.0);
        // Drops stand still in the world while the camera moves through them.
        let base = eye + ahead * 5.0;
        let wrap = |v: f32, m: f32, w: f32| m + (v - m + w * 0.5).rem_euclid(w) - w * 0.5;
        let at = v3(wrap(off.x + wind.x * k, base.x, 14.0), y, wrap(off.z, base.z, 12.0));
        let dir = v3(wind.x * 0.034, -0.30, wind.z * 0.034);
        p.thread(at, at + dir, [col[0], col[1], col[2], 255]);
    }
}
