//! A road of stars between walls of loudspeakers. The cones really move, sound rolls over the road
//! as rings, and when it gets loud the picture itself begins to melt.

use std::f32::consts::{FRAC_PI_2, PI};

use super::weather::{blend, hand, tint, Bits, Color, CYAN, PINK, VIOLET};
use super::Act;
use crate::progress_bar::scene::rng::{ease, hash, smoothstep, Spring};
use crate::tale::neon::film::{Air, Block, Glow, Shot, Sky, Stuff, RINGS};
use crate::tale::neon::folk::{self, around, Cat};
use crate::tale::neon::space::{v3, Eye, Place, Quat, V3};
use crate::tale::neon::{Door, World};
use crate::tale::Tick;

/// Distance from one tower of loudspeakers to the next.
const STEP: f32 = 5.6;
const ROWS: i32 = 9;

struct Ring {
    at: V3,
    r: f32,
    power: f32,
    color: Color,
}

pub struct Speakers {
    y: f32,
    speed: f32,
    /// Position of the large and the small cones.
    low: Spring,
    high: Spring,
    rings: Vec<Ring>,
    ground: [[f32; 4]; RINGS],
    next: usize,
    bits: Bits,
    melt: f32,
    side: f32,
    cat: Option<Cat>,
}

impl Speakers {
    pub fn new(w: &mut World, _t: &Tick) -> Self {
        Self {
            y: 0.0,
            speed: 1.0,
            low: Spring::default(),
            high: Spring::default(),
            rings: Vec::new(),
            ground: [[0.0; 4]; RINGS],
            next: 0,
            bits: Bits::default(),
            melt: 0.0,
            side: if w.rng.chance(0.5) { 1.0 } else { -1.0 },
            cat: Cat::new(w, "walk", v3(-0.9, 3.2, 0.0), PI),
        }
    }
}

impl Act for Speakers {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, w.audio);
        ease(&mut self.speed, 0.5 + 0.45 * w.level + 0.25 * w.heat, 0.9, dt);
        self.y += self.speed * dt;
        self.low.step(a.bass * 0.7 + 1.1 * w.kick, 6.0, 0.35, dt);
        self.high.step(a.mid * 0.6 + 0.9 * w.snare, 9.0, 0.4, dt);
        if a.kick || a.snare {
            let row = (self.y / STEP) as i32 + 1 + w.rng.below(3) as i32;
            for s in [-1.0, 1.0] {
                let color = if s < 0.0 { PINK } else { CYAN };
                self.rings.push(Ring { at: v3(s * 5.2, row as f32 * STEP, 1.8), r: 0.9, power: 0.4 + 0.6 * a.bass, color });
            }
        }
        if a.kick {
            self.ground[self.next % RINGS] = [0.0, self.y + 6.0 + (self.next % 3) as f32 * 3.0, 0.2, 0.18 + 0.2 * a.bass];
            self.next += 1;
        }
        for r in &mut self.ground {
            r[2] += 5.0 * dt;
            r[3] *= (-1.3 * dt).exp();
        }
        for r in &mut self.rings {
            r.r += 5.5 * dt;
            r.power *= (-2.4 * dt).exp();
            // Sound leaves the wall and crosses the road.
            r.at.x -= r.at.x.signum() * 2.6 * dt;
        }
        self.rings.retain(|r| r.power > 0.03);
        ease(&mut self.melt, smoothstep(0.35, 0.95, w.level) * (0.35 + 0.65 * w.heat) + 0.8 * a.flash, 0.18, dt);
        if a.drop > 0.0 {
            for i in 0..6 {
                let s = if i % 2 == 0 { -1.0 } else { 1.0 };
                self.bits.sparks(&mut w.rng, v3(s * 4.6, self.y + 5.0 + i as f32 * 2.4, 3.0), 22, 5.0, if s < 0.0 { PINK } else { CYAN });
            }
        }
        if w.rng.rate(10.0 + 30.0 * w.level, dt) {
            let at = v3(w.rng.range(-3.6, 3.6), self.y + w.rng.range(2.0, 24.0), w.rng.range(0.1, 5.0));
            let c = blend(VIOLET, CYAN, w.rng.unit());
            self.bits.dust(&mut w.rng, at, 0.03, 3.5, c);
        }
        self.bits.step(dt, w.t, 0.0);
        if let Some(cat) = &mut self.cat {
            // It strolls ahead, as fast as we go, and looks back now and then.
            let pace = (self.speed / cat.actor.speed().max(0.1)).clamp(0.6, 2.5);
            cat.at.y += cat.actor.speed() * pace * dt;
            let gap = cat.at.y - self.y;
            cat.at.y += (3.4 - gap) * 0.5 * dt;
            cat.at.x = -0.9 * self.side + 0.35 * (w.t * 0.21).sin();
            cat.target = ((w.t * 0.13 + w.seed * 9.0).fract() < 0.3).then(|| v3(cat.at.x - 3.0 * self.side, cat.at.y - 0.8, 1.6));
            cat.step(w, dt * pace);
        }
    }

    fn draw(&mut self, w: &World, shot: &mut Shot) {
        let a = &w.audio;
        let h = hand(w.t, w.seed, 0.12);
        let at = v3(0.9 * self.side * (w.t * 0.11).sin(), self.y, 1.25 - 0.05 * w.kick) + h;
        shot.eye = Eye { at, look: v3(0.0, self.y + 16.0, 3.0) + h * -2.0, roll: 0.03 * (w.t * 0.17).sin(), open: 1.02 - 0.02 * w.kick };
        shot.sky = Sky::Stars;
        let low = blend([0.26, 0.05, 0.36], [0.55, 0.06, 0.40], w.level);
        shot.knobs[0] = [low[0], low[1], low[2], 0.0];
        shot.knobs[1] = [0.012, 0.012, 0.05, 1.0 + 1.6 * a.high];
        let fog = blend([0.05, 0.015, 0.10], [0.16, 0.02, 0.16], w.level);
        shot.fog = [fog[0], fog[1], fog[2], 0.020];
        shot.mirror = Some(0.0);
        shot.wet = 1.0;
        shot.rings = self.ground;
        shot.lamps[6] = [0.16, 0.03, 0.17, 1.0];
        shot.lamps[7] = [0.05, 0.06, 0.20, 1.0];
        shot.look.melt = self.melt;
        shot.look.split = 0.4 + 0.5 * self.melt;
        shot.look.glitch = 0.55 * a.flash;
        shot.look.exposure = 1.15;

        // The road: black glass full of stars.
        let road = Block::new(Stuff::Tile, v3(0.0, self.y + 24.0, -0.05), v3(60.0, 40.0, 0.05), Quat::default());
        shot.blocks.push(road.color([0.004, 0.004, 0.010], 0.2).glow([0.0; 3], 0.0));
        for i in 0..150 {
            let k = hash(i * 3);
            let y = self.y - 1.0 + (hash(i * 3 + 1) * 34.0 - self.y).rem_euclid(34.0);
            let x = (hash(i * 3 + 2) - 0.5) * 7.0;
            let near = w.band(k) * 1.2;
            let glow = (0.12 + near) * (0.6 + 0.4 * (w.t * (2.0 + 3.0 * k) + k * 40.0).sin());
            shot.glows.push(Glow::new(Air::Star, v3(x, y, 0.03 + 0.25 * near * k), 0.06 + 0.13 * k * (0.5 + near), tint(blend([0.75, 0.85, 1.0], if x < 0.0 { PINK } else { CYAN }, k * 0.7), glow)).extra([k, 0.0, 0.0, 0.0]));
        }
        let first = (self.y / STEP) as i32 - 1;
        for row in first..first + ROWS {
            for (s, side) in [(0, -1.0f32), (1, 1.0)] {
                let id = row * 13 + s;
                let h = hash(id);
                let color = if side < 0.0 { PINK } else { CYAN };
                let other = if side < 0.0 { VIOLET } else { PINK };
                let y = row as f32 * STEP;
                // Turned a little towards whoever comes along.
                let turn = side * (0.46 - FRAC_PI_2);
                let q = Quat::yaw(turn);
                let face = q.turn(v3(0.0, -1.0, 0.0));
                let at = v3(side * (6.0 + 0.5 * h), y, 0.0);
                let size = 0.92 + 0.22 * h;
                let (deep, bright) = (self.low.x.clamp(-0.4, 1.5), self.high.x.clamp(-0.4, 1.5));
                let power = 0.5 + 2.2 * deep.max(0.0);
                let light = around(if side < 0.0 { tint(VIOLET, 0.12) } else { tint(CYAN, 0.10 + 0.5 * deep.max(0.0)) }, if side < 0.0 { tint(PINK, 0.12 + 0.6 * deep.max(0.0)) } else { tint(VIOLET, 0.12) }, tint(VIOLET, 0.10), tint(other, 0.14));
                if row < first + ROWS - 1 {
                    folk::speaker(shot, w, Place::new(at, q, size), [0.34 * deep, 0.24 * bright, 0.09 * bright], [color[0], color[1], color[2], power], &light);
                }
                for (z, r) in [(1.72, 1.4), (4.42, 1.1)] {
                    if deep > 0.35 && row < first + 5 {
                        shot.glows.push(Glow::new(Air::Halo, at + face * (1.6 * size) + v3(0.0, 0.0, z * size), r * 1.5, tint(color, 0.09 * deep)));
                    }
                }
                // Lamps at the edge count along with the music.
                let right = q.turn(v3(1.0, 0.0, 0.0));
                let level = w.band(0.1 + 0.8 * hash(id + 77));
                let edge = at + (right * -side * 1.62 + face * 1.23 + v3(0.0, 0.0, 3.9)) * size;
                shot.blocks.push(Block::new(Stuff::Ladder, edge, v3(0.05, 0.03, 3.5 * size), q).color([0.01; 3], 0.4).glow(tint(color, 0.9), level).pic([28.0, 1.0, 0.9, 0.8]));
            }
        }
        for r in &self.rings {
            shot.glows.push(Glow::new(Air::Ring, r.at, r.r, tint(r.color, 0.9 * r.power)).extra([0.05, 0.0, 0.0, 0.0]));
        }
        shot.light(v3(-3.4, self.y + 5.0, 2.0), 9.0, tint(PINK, 1.2 + 7.0 * self.low.x.max(0.0)));
        shot.light(v3(3.4, self.y + 7.0, 2.0), 9.0, tint(CYAN, 1.2 + 7.0 * self.low.x.max(0.0)));
        shot.light(v3(0.0, self.y + 16.0, 5.0), 14.0, tint(VIOLET, 2.0 + 8.0 * self.high.x.max(0.0)));
        // At the end of the road the sound itself is waiting.
        let end = v3(0.0, self.y + 46.0, 7.4);
        shot.clear.push(Block::new(Stuff::Wave, end, v3(9.0, 0.0, 9.0), Quat::default()).color([0.0; 3], -1.0).glow(blend(PINK, CYAN, 0.5 + 0.5 * (w.t * 0.3).sin()), 1.6 + 1.6 * a.pulse).pic([2.0, 0.0, 0.0, 0.0]));
        shot.glows.push(Glow::new(Air::Halo, end, 15.0, tint(VIOLET, 0.10 + 0.30 * w.level)));
        self.bits.draw(shot);
        if let Some(cat) = &self.cat {
            let k = 0.25 + 0.9 * self.low.x.max(0.0);
            cat.draw(w, shot, &around(tint(PINK, 0.8 * k), tint(CYAN, 0.8 * k), tint(VIOLET, 0.35), tint(VIOLET, 0.2)), 0.0);
        }
    }

    fn door(&self, _w: &World) -> Option<Door> {
        Some(Door { at: v3(0.0, self.y + 30.0, 5.0), face: v3(0.0, -1.0, 0.0), half: 1.8, water: None })
    }
}
