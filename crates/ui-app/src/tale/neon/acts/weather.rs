//! What is in the air of the quarter: rain, steam, light around lamps, sparks and moths.

use std::f32::consts::TAU;

use crate::progress_bar::scene::rng::{curl, hash, noise1, Rng};
use crate::tale::neon::film::{Air, Glow, Shot, GROUPS};
use crate::tale::neon::space::{v3, V3};
use crate::tale::neon::World;

pub type Color = [f32; 3];

pub fn tint(c: Color, k: f32) -> Color {
    [c[0] * k, c[1] * k, c[2] * k]
}

pub fn blend(a: Color, b: Color, k: f32) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

pub const PINK: Color = [1.0, 0.13, 0.58];
pub const CYAN: Color = [0.07, 0.72, 1.0];
pub const VIOLET: Color = [0.46, 0.2, 1.0];
pub const ORANGE: Color = [1.0, 0.34, 0.08];
pub const GOLD: Color = [1.0, 0.7, 0.28];

/// Rain around the camera; every drop falls where it is, also when the camera moves.
pub fn rain(shot: &mut Shot, w: &World, amount: f32, color: Color, wind: f32) {
    let eye = shot.eye;
    let [_, _, ahead] = eye.axes();
    let (wide, high) = (9.0, 7.0);
    let mid = eye.at + v3(ahead.x, ahead.y, 0.0).unit() * 4.2;
    for i in 0..(300.0 * amount.clamp(0.0, 1.0)) as i32 {
        let h = |k: i32| hash(i * 7 + k);
        let fast = 7.5 + 2.5 * h(0);
        let wrap = |v: f32, mid: f32| (v - mid + wide * 0.5).rem_euclid(wide) - wide * 0.5 + mid;
        // On the ground it ends there; high above it falls past us.
        let fall = h(3) * high - w.t * fast;
        let z = match shot.mirror {
            Some(floor) => floor + fall.rem_euclid(high),
            None => (fall - eye.at.z + high * 0.5).rem_euclid(high) + eye.at.z - high * 0.5,
        };
        let p = v3(wrap(h(1) * wide * 3.0 + z * wind, mid.x), wrap(h(2) * wide * 3.0, mid.y), z);
        let far = (p - eye.at).len();
        if far < 0.7 {
            continue;
        }
        let k = 0.16 * (1.0 - (far / 9.0).min(1.0)) * (0.4 + 0.6 * h(5)) + 0.02;
        let tail = v3(wind * 0.055, 0.0, -0.055) * fast;
        shot.glows.push(Glow::line(Air::Rain, p, p + tail, 0.004 + 0.0011 * far, tint(color, k)));
    }
}

/// Soft light around the lamps of the place, as bright as they are.
pub fn halos(shot: &mut Shot, k: f32) {
    let Some(stage) = shot.stage.clone() else { return };
    for l in stage.lamps.iter().take(70) {
        let lamp = shot.lamps[l.group.min(GROUPS - 1)];
        let level = lamp[3] * if l.aux > 0 { shot.aux[l.aux & 15] } else { 1.0 };
        if level < 0.02 || l.flux < 0.15 {
            continue;
        }
        let size = v3(l.half[0], l.half[1], l.half[2]);
        let r = 0.35 + 0.55 * l.flux.powf(0.3) + l.wide * 0.9;
        let bright = k * level * (0.035 + 0.05 * (l.flux / (l.flux + 6.0)));
        let at = V3::from(l.at) + V3::from(l.face) * 0.08;
        shot.glows.push(Glow::line(Air::Halo, at - size * 0.8, at + size * 0.8, r, tint(l.rgb, bright)));
    }
}

/// Something small that flies, glows and falls.
#[derive(Clone, Copy)]
struct Bit {
    at: V3,
    way: V3,
    age: f32,
    life: f32,
    size: f32,
    color: Color,
    kind: Way,
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Fall,
    Rise,
    Drift,
}

/// Sparks, steam and dust that live for a moment.
#[derive(Default)]
pub struct Bits(Vec<Bit>);

const MOST: usize = 500;

impl Bits {
    pub fn sparks(&mut self, rng: &mut Rng, at: V3, n: usize, force: f32, color: Color) {
        for _ in 0..n {
            let a = rng.range(0.0, TAU);
            let up = rng.range(-0.2, 1.0);
            let way = v3(a.cos(), a.sin(), up) * (force * rng.range(0.3, 1.0));
            self.push(Bit { at, way, age: 0.0, life: rng.range(0.3, 1.1), size: rng.range(0.006, 0.014), color, kind: Way::Fall });
        }
    }

    pub fn steam(&mut self, rng: &mut Rng, at: V3, size: f32, color: Color) {
        let way = v3(rng.signed() * 0.12, rng.signed() * 0.12, rng.range(0.5, 0.9) * size.sqrt());
        self.push(Bit { at, way, age: 0.0, life: rng.range(1.8, 3.2), size: size * rng.range(0.7, 1.2), color, kind: Way::Rise });
    }

    pub fn dust(&mut self, rng: &mut Rng, at: V3, size: f32, life: f32, color: Color) {
        let way = v3(rng.signed(), rng.signed(), rng.signed()) * 0.1;
        self.push(Bit { at, way, age: 0.0, life, size, color, kind: Way::Drift });
    }

    fn push(&mut self, b: Bit) {
        if self.0.len() < MOST {
            self.0.push(b);
        }
    }

    pub fn step(&mut self, dt: f32, t: f32, floor: f32) {
        for b in &mut self.0 {
            b.age += dt;
            match b.kind {
                Way::Fall => {
                    b.way.z -= 6.5 * dt;
                    b.way = b.way * (1.0 - 0.8 * dt);
                    if b.at.z < floor + 0.01 && b.way.z < 0.0 {
                        b.way = v3(b.way.x * 0.6, b.way.y * 0.6, -b.way.z * 0.35);
                    }
                }
                Way::Rise => {
                    b.way = b.way * (1.0 - 0.35 * dt);
                    b.size += b.size * 0.55 * dt;
                    b.way.x += 0.12 * dt;
                }
                Way::Drift => {
                    let (x, z) = curl(b.at.x * 0.6, b.at.z * 0.6, t * 0.2 + b.size * 90.0);
                    b.way += (v3(x, 0.0, z) * 0.5 - b.way) * (1.5 * dt);
                }
            }
            b.at += b.way * dt;
        }
        self.0.retain(|b| b.age < b.life);
    }

    pub fn draw(&self, shot: &mut Shot) {
        for (i, b) in self.0.iter().enumerate() {
            let k = b.age / b.life;
            let fade = (k * 8.0).min(1.0) * (1.0 - k);
            shot.glows.push(match b.kind {
                Way::Fall => Glow::line(Air::Spark, b.at, b.at + b.way * 0.035, b.size, tint(b.color, fade * 3.0)),
                Way::Rise => {
                    let seed = hash(i as i32 / 3 + (b.life * 1000.0) as i32);
                    Glow::new(Air::Steam, b.at, b.size, tint(b.color, fade)).cover(fade * 0.5).extra([b.life * 7.0, seed, 0.0, 0.0])
                }
                Way::Drift => Glow::new(Air::Halo, b.at, b.size, tint(b.color, fade * 2.0)),
            });
        }
    }
}

/// Moths around a lamp.
pub fn moths(shot: &mut Shot, t: f32, lamp: V3, n: i32, color: Color) {
    for i in 0..n {
        let s = i as f32 * 17.3;
        let r = 0.16 + 0.35 * noise1(t * 0.9 + s).abs();
        let a = t * (2.2 + hash(i) * 2.0) + s + 2.0 * noise1(t * 0.7 - s);
        let p = lamp + v3(a.cos() * r, a.sin() * r, 0.25 * noise1(t * 1.7 + s * 2.0) - 0.12);
        let flap = 0.5 + 0.5 * (t * 60.0 + s).sin().abs();
        shot.glows.push(Glow::new(Air::Halo, p, 0.018, tint(color, 1.6 * flap)));
    }
}

/// The picture trembles a little, as if somebody held the camera.
pub fn hand(t: f32, seed: f32, k: f32) -> V3 {
    let n = |s: f32| noise1(t * 0.33 + seed * 50.0 + s) + 0.35 * noise1(t * 0.9 - seed * 20.0 + s);
    v3(n(0.0), n(40.0), n(80.0)) * k
}
