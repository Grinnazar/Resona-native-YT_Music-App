//! In quiet songs the town dreams that it lies at the bottom of the sea. Jellyfish of light rise
//! between the towers, each of them is one note; a shoal turns with the beat, and mantas glide by.
//! The water is full of tiny life that shines when a deep sound runs through it.

use std::f32::consts::TAU;

use super::weather::{blend, hand, tint, Bits, Color, CYAN, PINK, VIOLET};
use super::Act;
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep, Spring};
use crate::tale::neon::film::{Air, Glow, Shot, Sky, GROUPS};
use crate::tale::neon::folk::Ghost;
use crate::tale::neon::model::{Set, Who};
use crate::tale::neon::space::{v3, Eye, Place, Quat, V3};
use crate::tale::neon::{Door, World};
use crate::tale::Tick;

const AQUA: Color = [0.10, 1.0, 0.78];
const FISH: i32 = 210;
/// Specks of plankton in the box around the camera, and how large that is.
const SPECKS: i32 = 640;
const BOX: V3 = V3 { x: 19.0, y: 21.0, z: 17.0 };

struct Jelly {
    ghost: Ghost,
    at: V3,
    size: f32,
    note: usize,
    /// Two colours: when it is silent, and when its note sounds.
    color: [Color; 2],
    power: f32,
    rise: f32,
    lean: f32,
    seed: f32,
}

struct Bubble {
    at: V3,
    r: f32,
    age: f32,
}

/// Pressure that runs through the water as a growing ball.
struct Wave {
    from: V3,
    r: f32,
    power: f32,
}

pub struct Deep {
    jellies: Vec<Jelly>,
    waves: Vec<Wave>,
    mantas: Vec<(Ghost, f32)>,
    bubbles: Vec<Bubble>,
    bits: Bits,
    y: f32,
    z: f32,
    age: f32,
    /// How wide the shoal swims, and how bright its sides flash.
    wide: Spring,
    flash: f32,
    swim: f32,
    side: f32,
}

impl Deep {
    pub fn new(w: &mut World, _t: &Tick) -> Self {
        let side = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        let mut jellies = Vec::new();
        for i in 0..9 {
            let begin = w.rng.range(0.0, 4.0);
            let Some(ghost) = Ghost::new(w, Who::Jelly, begin) else { break };
            let near = i < 3;
            let x = side * if i % 2 == 0 { 1.0 } else { -1.0 } * w.rng.range(2.6, if near { 4.2 } else { 7.0 });
            let at = v3(x, if near { 8.0 + 3.5 * i as f32 } else { w.rng.range(15.0, 38.0) }, w.rng.range(14.0, 33.0));
            let color = [[CYAN, PINK], [VIOLET, [1.0, 0.45, 0.75]], [AQUA, CYAN], [PINK, [1.0, 0.75, 0.45]]][i % 4];
            jellies.push(Jelly { ghost, at, size: if near { w.rng.range(0.75, 1.05) } else { w.rng.range(1.2, 2.3) }, note: i * 5 % 12, color, power: 0.3, rise: 0.2, lean: 0.0, seed: w.rng.range(0.0, 60.0) });
        }
        let mantas = (0..2).filter_map(|i| Some((Ghost::new(w, Who::Manta, i as f32 * 1.7)?, i as f32 * 2.7))).collect();
        Self { jellies, waves: Vec::new(), mantas, bubbles: Vec::new(), bits: Bits::default(), y: 0.0, z: 19.0, age: 0.0, wide: Spring { x: 1.0, v: 0.0 }, flash: 0.0, swim: w.rng.range(0.0, 90.0), side }
    }

    fn eye(&self, w: &World) -> Eye {
        let t = self.age * 0.10 + w.seed * 20.0;
        let at = v3(1.5 * noise1(t), self.y - 6.0, self.z + 0.5 * noise1(t + 7.0));
        let look = at + v3(1.4 * noise1(t + 20.0), 20.0, 2.4 + 1.6 * noise1(t + 40.0));
        let h = hand(w.t, w.seed, 0.05);
        let wide = (1.6 / w.aspect.max(0.5)).clamp(0.8, 1.9);
        Eye { at: at + h, look: look + h, roll: 0.10 * noise1(t + 60.0), open: (1.02 * wide.sqrt() * (1.0 - 0.012 * w.kick)).min(1.5) }
    }

    /// The way of the shoal.
    fn way(&self, s: f32) -> V3 {
        v3(self.side * 5.4 * (0.31 * s).sin(), self.y + 11.0 + 7.0 * (0.23 * s + 0.8).sin(), self.z + 2.0 + 4.6 * (0.37 * s + 1.0).sin())
    }

    fn manta(&self, s: f32) -> V3 {
        v3(self.side * 5.6 * (s * 0.42).sin(), self.y + 13.0 + 9.0 * (s * 0.42).cos(), self.z + 4.5 + 3.2 * (s * 0.55).sin())
    }
}

impl Act for Deep {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, w.audio);
        self.age += dt;
        self.y += dt * (0.55 + 0.55 * w.level);
        self.y = self.y.min(27.0);
        self.z += dt * 0.34;
        for j in &mut self.jellies {
            let note = w.key(j.note);
            // Its note makes it pull its bell together: it glows and rises.
            let goal = 0.20 + 0.25 * w.level + 1.25 * note + 0.55 * w.kick * a.bass;
            let tau = if goal > j.power { 0.05 } else { 0.55 };
            ease(&mut j.power, goal, tau, dt);
            ease(&mut j.rise, 0.12 + 0.95 * note + 0.25 * w.level, 0.35, dt);
            j.ghost.actor.step(dt * (0.45 + 1.5 * j.rise));
            ease(&mut j.lean, 0.35 * noise1(w.t * 0.13 + j.seed), 0.8, dt);
            j.at += v3(0.22 * noise1(w.t * 0.17 + j.seed), 0.18 * noise1(w.t * 0.15 - j.seed), 0.55 * j.rise) * dt;
            if j.at.z > self.z + 12.0 + 0.2 * (j.at.y - self.y) || j.at.y < self.y - 5.0 {
                // The next one comes from below.
                j.at = v3(j.at.x.signum() * w.rng.range(2.6, 7.0), self.y + w.rng.range(12.0, 32.0), self.z - w.rng.range(8.5, 13.0));
            }
        }
        for (g, s) in &mut self.mantas {
            g.actor.step(dt * (0.7 + 0.6 * w.level));
            *s += dt * (0.55 + 0.45 * w.level);
        }
        if a.kick {
            self.wide.v += 3.2 * a.bass.max(0.4);
            let from = v3(self.side * w.rng.range(2.0, 7.0) * if w.rng.chance(0.5) { 1.0 } else { -1.0 }, self.y + w.rng.range(5.0, 18.0), self.z - 9.0);
            self.waves.push(Wave { from, r: 0.5, power: 0.45 + 0.9 * a.bass });
            for _ in 0..5 {
                let r = w.rng.range(0.04, 0.16);
                let at = from + v3(w.rng.signed(), w.rng.signed(), w.rng.signed()) * 0.5;
                self.bubbles.push(Bubble { at, r, age: 0.0 });
            }
        }
        self.wide.step(1.0, 0.7, 0.5, dt);
        self.flash *= (-dt * 2.4).exp();
        if a.snare {
            self.flash = 1.0;
            self.waves.push(Wave { from: self.way(self.swim), r: 0.5, power: 0.30 + 0.35 * a.high });
        }
        for s in &mut self.waves {
            s.r += 15.0 * dt;
            s.power *= (-dt * 1.1).exp();
        }
        self.waves.retain(|s| s.r < 34.0);
        self.swim += dt * (0.9 + 0.9 * w.level);
        for b in &mut self.bubbles {
            b.age += dt;
            b.at += v3(0.5 * (b.age * 5.0 + b.r * 90.0).sin(), 0.0, 1.5 + 6.0 * b.r) * dt;
            b.r += b.r * 0.05 * dt;
        }
        self.bubbles.retain(|b| b.age < 12.0);
        if self.bubbles.len() > 90 {
            self.bubbles.drain(..20);
        }
        if w.rng.rate(16.0, dt) {
            let at = v3(w.rng.range(-6.0, 6.0), self.y + w.rng.range(-3.0, 14.0), self.z + w.rng.range(-5.0, 7.0));
            self.bits.dust(&mut w.rng, at, 0.035, 5.0, [0.10, 0.32, 0.36]);
        }
        self.bits.step(dt, w.t, -99.0);
    }

    fn draw(&mut self, w: &World, shot: &mut Shot) {
        let a = &w.audio;
        shot.eye = self.eye(w);
        shot.stage = w.library.stage(Set::Canyon);
        let calm = 0.30 + 0.35 * w.level;
        let colors: [Color; GROUPS] = [blend(PINK, VIOLET, 0.35), CYAN, AQUA, [0.05, 0.45, 0.60], [0.35, 0.75, 1.0], VIOLET, AQUA, [0.10, 0.52, 0.66]];
        let react = [calm + 0.9 * w.kick * a.bass, calm + 0.5 * a.mid, 0.25, 0.25, 0.30, calm + 0.5 * a.high, 0.35 + 0.4 * w.snare, 0.62 + 0.30 * w.level];
        for g in 0..GROUPS {
            let c = tint(colors[g], react[g]);
            shot.lamps[g] = [c[0], c[1], c[2], react[g]];
        }
        shot.aux = [1.0; 16];
        for (i, a) in shot.aux.iter_mut().enumerate().skip(1) {
            *a = 0.25 + 1.0 * w.band(0.03 + 0.062 * i as f32);
        }
        // Bright above, dark below, and nobody sees far.
        let sea = blend([0.012, 0.085, 0.120], [0.030, 0.105, 0.165], 0.5 + 0.5 * (w.t * 0.11).sin());
        let sea = tint(sea, 0.84 + 0.5 * w.level + 0.42 * w.kick * a.bass);
        shot.fog = [sea[0], sea[1], sea[2], 0.024];
        shot.haze = [sea[0] * -0.62, sea[1] * -0.62, sea[2] * -0.55, 52.0];
        shot.sky = Sky::Night;
        shot.knobs[0] = [sea[0], sea[1], sea[2], 0.4];
        shot.knobs[1] = [sea[0] * 1.6, sea[1] * 1.8, sea[2] * 1.7, 0.0];
        shot.knobs[2] = [sea[0], sea[1], sea[2], 0.5];
        // Windows are lit by the music only; light falls through the waves as a moving net.
        shot.knobs[3] = [0.75, 0.05, 999.0, 2.0];
        shot.ambient = Some([[0.0, 0.02, 0.03, 0.0], [0.03, 0.12, 0.15, 0.0]]);
        shot.rain = 0.0;
        shot.look.exposure = 1.35;
        shot.look.split = 0.35;
        shot.look.bloom = 1.25;

        for i in 0..8 {
            // Shafts of light from the surface.
            let h = |k: i32| hash(i * 17 + k);
            let x = (h(0) - 0.5) * 15.0 + 1.6 * noise1(w.t * 0.12 + h(1) * 40.0);
            let y = shot.eye.at.y + 8.0 + 34.0 * h(2);
            let k = 0.35 + 0.65 * noise1(w.t * 0.21 + h(3) * 70.0).abs() + 0.8 * w.band(0.1 * i as f32);
            shot.glows.push(Glow::line(Air::Cone, v3(x + 7.0, y + 3.0, self.z + 46.0), v3(x, y, self.z - 22.0), 2.0 + 2.4 * h(4), tint([0.18, 0.80, 0.90], 0.050 * k)));
        }
        let mut lamps: Vec<(f32, V3, Color, f32)> = Vec::new();
        for j in &self.jellies {
            let far = (j.at - shot.eye.at).len();
            let color = blend(j.color[0], j.color[1], smoothstep(0.4, 1.3, j.power));
            let turn = Quat::about(v3(1.0, 0.0, 0.0), j.lean) * Quat::about(v3(0.0, 1.0, 0.0), 0.8 * j.lean) * Quat::yaw(j.seed);
            let there = smoothstep(60.0, 42.0, far) * smoothstep(1.4, 3.0, far);
            let light = [color[0], color[1], color[2], 0.42 + 1.25 * j.power];
            j.ghost.draw(shot, Place::new(j.at, turn, j.size), light, there, 0.0, (j.rise - 0.3).max(0.0));
            shot.glows.push(Glow::new(Air::Halo, j.at + v3(0.0, 0.0, 0.35 * j.size), 1.9 * j.size, tint(color, (0.05 + 0.22 * j.power) * there)));
            lamps.push((j.power * j.size / (6.0 + far), j.at, color, (1.0 + 5.0 * j.power) * j.size * j.size * there));
        }
        lamps.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, at, color, power) in lamps.into_iter().take(6) {
            shot.light(at, 11.0, tint(color, power * 3.0));
        }
        for (i, (g, s)) in self.mantas.iter().enumerate() {
            let s = s + i as f32 * 6.4;
            let at = self.manta(s);
            let to = (self.manta(s + 0.08) - at).unit();
            let next = (self.manta(s + 0.5) - self.manta(s + 0.42)).unit();
            // It leans into the curve.
            let bank = (to.x * next.y - to.y * next.x).clamp(-0.4, 0.4) * 2.2;
            let turn = Quat::yaw(to.x.atan2(-to.y)) * Quat::about(v3(1.0, 0.0, 0.0), -to.z.clamp(-0.9, 0.9).asin()) * Quat::about(v3(0.0, 1.0, 0.0), bank);
            let color = blend([0.45, 0.85, 1.0], [0.75, 0.45, 1.0], i as f32);
            let there = smoothstep(1.6, 4.0, (at - shot.eye.at).len());
            let light = [color[0], color[1], color[2], 1.0 + 1.0 * w.kick * a.bass + 0.5 * w.level];
            g.draw(shot, Place::new(at, turn, lerp(1.0, 0.75, i as f32)), light, there, 0.0, w.kick);
            shot.light(at, 9.0, tint(color, 10.0 * there * (0.5 + w.level)));
        }
        let wide = self.wide.x.clamp(0.3, 3.0);
        for i in 0..FISH {
            let h = |k: i32| hash(i * 29 + k);
            let lag = 3.4 * h(0) * h(0).sqrt();
            let at = |s: f32| {
                let a = h(1) * TAU + s * (0.6 + 0.5 * h(2));
                let r = wide * (0.30 + 1.15 * h(3)) * (1.0 - 0.45 * (lag / 3.4 - 0.4).abs());
                self.way(s - lag) + v3(a.cos() * r, 0.7 * a.sin() * r, a.sin() * r * 0.8)
            };
            let p = at(self.swim);
            let way = (p - at(self.swim - 0.05)).unit();
            // When the shoal turns, its sides flash one after the other.
            let shine = 0.55 + 0.45 * w.band(h(4)) + 3.0 * (-((1.0 - self.flash) * 3.4 - lag).powi(2) * 2.4).exp() * smoothstep(0.02, 0.2, self.flash);
            let color = blend([0.45, 0.95, 1.0], [1.0, 0.72, 0.85], h(5));
            shot.glows.push(Glow::line(Air::Spark, p - way * (0.26 + 0.14 * h(6)), p, 0.034 + 0.018 * h(7), tint(color, 0.8 * shine)));
        }
        for i in 0..SPECKS {
            // They hang still in the water and we pass by; whoever is left behind comes again ahead.
            let h = |k: i32| hash(i * 13 + k);
            let eye = shot.eye.at;
            let own = |k: i32| 0.25 * noise1(w.t * 0.3 + h(k) * 90.0);
            let round = |h: f32, eye: f32, size: f32| (h * size - eye).rem_euclid(size) - size * 0.5;
            let p = eye + v3(round(h(0), eye.x, BOX.x) + own(3), round(h(1), eye.y, BOX.y) + BOX.y * 0.5 + 1.0 + own(4), round(h(2), eye.z, BOX.z) + own(5));
            let lit: f32 = self.waves.iter().map(|s| s.power * (-(((p - s.from).len() - s.r) / 1.2).powi(2)).exp()).sum();
            let k = (0.03 + 0.05 * h(6) + 1.5 * lit) * smoothstep(1.2, 3.0, p.y - eye.y) * smoothstep(BOX.y + 1.0, BOX.y - 4.0, p.y - eye.y);
            if k > 0.02 {
                let color = blend([0.25, 1.0, 0.85], [0.45, 0.75, 1.0], h(7));
                shot.glows.push(Glow::new(Air::Halo, p, 0.05 + 0.05 * h(8) + 0.05 * lit.min(1.0), tint(color, k)));
            }
        }
        for b in &self.bubbles {
            let k = smoothstep(0.0, 0.4, b.age) * smoothstep(12.0, 9.0, b.age);
            shot.glows.push(Glow::new(Air::Ring, b.at, b.r, tint([0.45, 0.95, 1.0], 0.42 * k)).extra([0.13, 0.0, 0.0, 0.0]));
            shot.glows.push(Glow::new(Air::Halo, b.at + v3(-0.35 * b.r, 0.0, 0.4 * b.r), b.r * 0.35, tint([0.8, 1.0, 1.0], 0.9 * k)));
        }
        self.bits.draw(shot);
    }

    fn door(&self, w: &World) -> Option<Door> {
        // Into the bell of the nearest jellyfish.
        let eye = self.eye(w).at;
        let j = self.jellies.iter().filter(|j| j.at.y > eye.y + 3.0).min_by(|a, b| (a.at - eye).len().total_cmp(&(b.at - eye).len()))?;
        Some(Door { at: j.at + v3(0.0, 0.0, 0.3 * j.size), face: (eye - j.at).unit(), half: 0.75 * j.size, water: Some(j.color[1]) })
    }
}
