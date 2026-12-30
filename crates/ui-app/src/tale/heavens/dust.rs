//! Everything small that flies: sparks, dust, snow, leaves, embers. All of it has weight and air
//! resistance, and can be drawn towards something heavy.

use egui::{vec2, Vec2};

use super::pen::{Pen, Tint};
use super::World;
use crate::progress_bar::scene::rng::{curl, lerp, mix_rgb, scale_rgb, smoothstep, Rgb, Rng};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Bright, leaves a streak behind.
    Spark,
    /// Small star that floats and twinkles.
    Star,
    /// Grain of sand or paper.
    Grain,
    Snow,
    Leaf,
    /// Ring that grows and fades.
    Ring,
    Smoke,
}

#[derive(Debug, Clone, Copy)]
pub struct Mote {
    pub kind: Kind,
    pub p: Vec2,
    pub v: Vec2,
    pub r: f32,
    pub age: f32,
    pub life: f32,
    pub color: Rgb,
    pub turn: f32,
    /// 0 = behind the figures, 1 = in front of them.
    pub front: bool,
}

const MOST: usize = 1400;

#[derive(Default)]
pub struct Dust {
    pub motes: Vec<Mote>,
    /// Steady wind, and how much it whirls.
    pub wind: Vec2,
    pub whirl: f32,
    /// Something heavy: place and pull.
    pub pull: Option<(Vec2, f32)>,
    /// What comes this close to it is gone.
    pub edge: f32,
    /// Sand and leaves stay lying here.
    pub floor: f32,
}

impl Dust {
    pub fn add(&mut self, m: Mote) {
        if self.motes.len() < MOST && m.p.is_finite() && m.v.is_finite() {
            self.motes.push(m);
        }
    }

    /// `n` sparks in all directions.
    pub fn burst(&mut self, rng: &mut Rng, at: Vec2, n: usize, speed: f32, color: Rgb) {
        for _ in 0..n {
            let a = rng.unit() * std::f32::consts::TAU;
            let v = Vec2::angled(a) * speed * rng.unit().sqrt() * rng.range(0.5, 1.3);
            self.add(Mote { kind: Kind::Spark, p: at, v, r: rng.range(0.8, 2.0), age: 0.0, life: rng.range(0.5, 1.7), color, turn: a, front: true });
        }
    }

    pub fn ring(&mut self, at: Vec2, speed: f32, life: f32, color: Rgb) {
        self.add(Mote { kind: Kind::Ring, p: at, v: vec2(speed, 0.0), r: 2.0, age: 0.0, life, color, turn: 0.0, front: false });
    }

    /// A ring that lies on the ground, `flat` times as high as wide.
    pub fn wave(&mut self, at: Vec2, speed: f32, life: f32, color: Rgb, flat: f32) {
        self.add(Mote { kind: Kind::Ring, p: at, v: vec2(speed, 0.0), r: 2.0, age: 0.0, life, color, turn: flat, front: false });
    }

    pub fn star(&mut self, rng: &mut Rng, at: Vec2, v: Vec2, color: Rgb) {
        self.add(Mote { kind: Kind::Star, p: at, v, r: rng.range(0.8, 2.4), age: 0.0, life: rng.range(1.2, 4.0), color, turn: rng.unit() * 1.5, front: rng.chance(0.5) });
    }

    /// Fills the air of the whole picture evenly, `per_sec` new ones each second.
    pub fn weather(&mut self, rng: &mut Rng, kind: Kind, w: f32, per_sec: f32, dt: f32, color: Rgb) {
        let mut n = per_sec * dt;
        while n > 0.0 {
            if rng.chance(n) {
                let p = vec2(rng.range(-120.0, w + 120.0) - self.wind.x * 1.2, rng.range(-60.0, -10.0));
                let near = rng.unit();
                self.add(Mote { kind, p, v: vec2(0.0, 40.0), r: lerp(1.2, 4.2, near * near), age: 0.0, life: 24.0, color, turn: rng.unit() * std::f32::consts::TAU, front: near > 0.6 });
            }
            n -= 1.0;
        }
    }

    pub fn step(&mut self, dt: f32, t: f32) {
        let floor = if self.floor > 0.0 { self.floor } else { f32::MAX };
        let (wind, whirl, pull, edge) = (self.wind, self.whirl, self.pull, self.edge.max(26.0));
        self.motes.retain_mut(|m| {
            m.age += dt;
            // Weight, air resistance, how much of the wind it takes.
            let (g, drag) = match m.kind {
                Kind::Spark => (190.0, 1.4),
                Kind::Star => (-6.0, 1.6),
                Kind::Grain => (240.0, 1.9),
                Kind::Snow => (70.0 + 12.0 * m.r, 1.5),
                Kind::Leaf => (95.0, 1.7),
                Kind::Smoke => (-26.0, 1.8),
                Kind::Ring => {
                    m.r += m.v.x * dt;
                    m.v.x *= (-1.1 * dt).exp();
                    return m.age < m.life;
                }
            };
            let light = match m.kind { Kind::Spark => 0.25, Kind::Grain => 0.5, _ => 1.0 };
            let (cx, cy) = curl(m.p.x * 0.004, m.p.y * 0.004, t * 0.25);
            let air = (wind + vec2(cx, cy) * whirl) * light;
            let mut a = vec2(0.0, g) - (m.v - air) * drag;
            if m.kind == Kind::Leaf {
                // Swings to and fro while it sinks.
                let s = (m.age * 3.1 + m.turn * 7.0).sin();
                a += vec2(s * 150.0, -s.abs() * 55.0);
                m.turn += (0.8 * s + m.v.x * 0.006) * dt;
            }
            if let Some((c, k)) = pull {
                let d = c - m.p;
                let r = d.length().max(24.0);
                // Falls towards it on a curve, faster and faster.
                a += d / r * (k * 260.0 / r).min(2600.0) + vec2(-d.y, d.x) / r * (k * 40.0 / r).min(500.0);
                if r < edge {
                    m.age = m.life;
                }
            }
            m.v += a * dt;
            m.p += m.v * dt;
            if m.p.y > floor && matches!(m.kind, Kind::Grain | Kind::Leaf | Kind::Snow) {
                m.p.y = floor;
                m.v = Vec2::ZERO;
                m.age = m.age.max(m.life - 1.5);
            }
            m.age < m.life && m.p.y < 1100.0 && m.p.is_finite()
        });
    }

    pub fn draw(&self, pen: &mut Pen, w: &World, front: bool) {
        for m in self.motes.iter().filter(|m| m.front == front) {
            let k = smoothstep(0.0, 0.15, m.age) * (1.0 - smoothstep(m.life * 0.55, m.life, m.age));
            match m.kind {
                Kind::Spark => {
                    let back = m.v * 0.045;
                    pen.beam(m.p - back, 0.2, m.p, m.r, Tint(m.color, k));
                    pen.glow(m.p, m.r * 6.0, Tint(m.color, 0.35 * k));
                }
                Kind::Star => {
                    let blink = 0.65 + 0.35 * (m.age * 5.0 + m.turn * 20.0).sin();
                    pen.glint(m.p, m.r * 0.75, 6.0, m.turn, Tint(m.color, k * blink * (0.7 + 0.5 * w.level)));
                }
                Kind::Grain => pen.dot(m.p, m.r, Tint(m.color, k)),
                Kind::Snow => pen.dot(m.p, m.r, Tint(m.color, 0.85 * k)),
                Kind::Leaf => {
                    let flat = (m.age * 2.3 + m.turn * 3.0).cos();
                    let d = Vec2::angled(m.turn) * m.r * 4.2;
                    pen.leaf(m.p - d, m.p + d, m.r * (0.5 + 1.4 * flat.abs()), Tint(mix_rgb(m.color, [1.0; 3], 0.18 * flat.max(0.0)), k), scale_rgb(m.color, 0.45), 0.5);
                }
                Kind::Ring => pen.halo(m.p, m.r, if m.turn > 0.0 { m.turn } else { 1.0 }, 1.1 + 2.0 * (1.0 - m.age / m.life), Tint(m.color, 0.7 * k)),
                Kind::Smoke => pen.dot(m.p, m.r * (1.0 + 2.2 * m.age / m.life), Tint(m.color, 0.20 * k)),
            }
        }
    }
}
