//! A koi of light, as a neon sign draws it from above. Its glass lies on the way it has swum, so it
//! bends in every curve; a leap takes it through the air, and there it shows its side.

use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

use crate::progress_bar::scene::rng::{ease, smoothstep};
use crate::tale::neon::film::{Air, Glow, Shot};
use crate::tale::neon::signs::Sign;
use crate::tale::neon::space::{v3, V3};

/// Its way is remembered as points this far apart, and so many of them.
const STEP: f32 = 0.03;
const POINTS: usize = 48;
/// The drawing looks to the upper left: how steep, and how far its nose is from the middle.
const SLANT: f32 = 0.54;
const NOSE: f32 = 0.88;
/// Slower than on earth, so one can see it fly.
const FALL: f32 = 5.6;

pub struct Koi {
    /// Its nose.
    pub at: V3,
    /// Where it swims to, as an angle.
    pub way: f32,
    turn: f32,
    pub speed: f32,
    beat: f32,
    /// Metres per second upwards, while it is in the air.
    fly: Option<f32>,
    roll: f32,
    trail: VecDeque<(V3, f32)>,
    /// Metres per metre of the drawing.
    size: f32,
    /// How high the water stands.
    water: f32,
}

impl Koi {
    pub fn new(at: V3, way: f32, size: f32) -> Self {
        let back = v3(way.cos(), way.sin(), 0.0) * -STEP;
        let trail = (0..POINTS).map(|i| (at + back * i as f32, 0.0)).collect();
        Self { at, way, turn: 0.0, speed: 0.4, beat: way.abs() * 3.0, fly: None, roll: 0.0, trail, size, water: at.z }
    }

    pub fn flies(&self) -> bool {
        self.fly.is_some()
    }

    /// Jumps out of the water, about `high` metres, with `pace` metres per second ahead.
    pub fn leap(&mut self, high: f32, pace: f32) {
        self.fly = Some((2.0 * FALL * high).sqrt());
        self.speed = pace;
    }

    /// Swims towards `goal` with `pace` metres per second. Gives the place where it breaks through
    /// the water.
    pub fn step(&mut self, goal: V3, pace: f32, water: f32, dt: f32) -> Option<V3> {
        let tau = if pace > self.speed { 0.14 } else { 0.8 };
        let mut splash = None;
        self.water = water;
        if let Some(up) = &mut self.fly {
            *up -= FALL * dt;
            self.at.z += *up * dt;
            ease(&mut self.roll, 1.2, 0.16, dt);
            if self.at.z <= water && *up < 0.0 {
                self.at.z = water;
                self.fly = None;
                splash = Some(self.at);
            }
        } else {
            self.at.z = water;
            ease(&mut self.speed, pace, tau, dt);
            ease(&mut self.roll, 0.0, 0.3, dt);
            let to = goal - self.at;
            let off = (to.y.atan2(to.x) - self.way + PI).rem_euclid(TAU) - PI;
            ease(&mut self.turn, (2.4 * off).clamp(-1.0, 1.0) * (1.1 + 1.0 * self.speed), 0.22, dt);
            self.way += self.turn * dt;
        }
        self.beat += dt * (1.6 + 4.2 * self.speed);
        self.at += v3(self.way.cos(), self.way.sin(), 0.0) * (self.speed * dt);
        for _ in 0..8 {
            let last = self.trail.front().map_or(self.at, |p| p.0);
            let d = self.at - last;
            if d.len() < STEP {
                break;
            }
            self.trail.push_front((last + d.unit() * STEP, self.roll));
            self.trail.truncate(POINTS);
        }
        splash
    }

    /// A point of its way: so many metres behind the nose, or before it. Place, direction and roll.
    fn spine(&self, back: f32) -> (V3, V3, f32) {
        let ahead = v3(self.way.cos(), self.way.sin(), 0.0);
        let point = |i: usize| self.trail.get(i.min(self.trail.len().saturating_sub(1))).copied().unwrap_or((self.at, self.roll));
        let first = (self.at - point(0).0).len();
        let dir = |i: usize| {
            let d = point(i.saturating_sub(2)).0 - point(i + 3).0;
            if d.len() > 1e-4 { d.unit() } else { ahead }
        };
        if back <= first {
            let d = dir(0);
            return (point(0).0 + d * (first - back), d, self.roll);
        }
        let k = (back - first) / STEP;
        let i = k as usize;
        let ((a, r), (b, s)) = (point(i), point(i + 1));
        let k = k.fract();
        (a.lerp(b, k), dir(i).lerp(dir(i + 1), k).unit(), r + (s - r) * k)
    }

    /// The middle of its body.
    pub fn middle(&self) -> V3 {
        self.spine(0.8 * self.size).0
    }

    pub fn draw(&self, shot: &mut Shot, sign: &Sign, color: [f32; 3], power: f32) {
        let n = self.beat as usize;
        let drawn = sign.bent(n, n + 1, smoothstep(0.0, 1.0, self.beat.fract()));
        let (s, c) = SLANT.sin_cos();
        let glass: Vec<V3> = drawn
            .iter()
            .map(|p| {
                let (x, y) = (p[0] - 0.5 * sign.size[0], p[1] - 0.5 * sign.size[1]);
                let (at, ahead, roll) = self.spine((NOSE + x * c - y * s) * self.size);
                let left = v3(-ahead.y, ahead.x, 0.0).unit();
                let side = left * roll.cos() + ahead.cross(left) * roll.sin();
                at + side * ((-x * s - y * c) * self.size)
            })
            .collect();
        // Shining water is no black wall: a little shadow under it keeps its lines readable.
        for k in [0.35, 0.8, 1.25] {
            let p = self.spine(k * self.size).0;
            let low = (1.0 - 1.6 * (p.z - self.water)).clamp(0.0, 1.0);
            shot.glows.push(Glow::new(Air::Shade, v3(p.x, p.y, self.water - 0.004), 0.42 * self.size, [0.0; 3]).cover(0.42 * low));
        }
        // The outline has the colour of the fish, fins and spots keep their own.
        sign.glass(shot, |i| glass[i], 1.5 * self.size, power, 1.0, 2, |n, own| if n < 3 { color } else { own });
    }
}
