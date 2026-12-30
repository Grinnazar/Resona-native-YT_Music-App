//! In the court of the owl, seen from its floor. A star floats up between the walls, moths follow
//! it, and more and more windows light up with the music. At the peak the owl takes the star.

use std::f32::consts::{FRAC_PI_2, TAU};

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep, Rng};
use crate::tale::heavens::beasts::{self, Flyer};
use crate::tale::heavens::court::{self, Court as Walls};
use crate::tale::heavens::guests::Moth;
use crate::tale::heavens::pen::{Pen, Tint};
use crate::tale::heavens::press::Plate;
use crate::tale::heavens::spirits::Spirit;
use crate::tale::heavens::walker::{Pose, Walker};
use crate::tale::heavens::World;
use crate::tale::Tick;

const GOLD: [f32; 3] = [1.0, 0.88, 0.58];

/// A leaf on its way down to us: direction from the middle, and how far above us it still is.
#[derive(Clone, Copy)]
struct Falling {
    dir: Vec2,
    z: f32,
    fall: f32,
    turn: f32,
    hue: usize,
}

pub struct Court {
    walls: Walls,
    star: Vec2,
    way: f32,
    owl: Flyer,
    round: f32,
    moths: Vec<Moth>,
    leaves: Vec<Falling>,
    folk: Vec<(Plate, i32, f32)>,
    who: Walker,
    taken: bool,
    since: f32,
    roll: f32,
}

impl Court {
    pub fn new(w: &mut World, _: &Tick) -> Self {
        let mut rng = Rng::new(w.rng.unit(), 0xC0);
        let tone = [court::LIME, court::COPPER, court::FROST][rng.below(3)];
        let mut walls = Walls::new(&mut rng, w.w, tone);
        walls.windows = 0.12;
        let star = vec2(walls.mid.x, 1030.0);
        let moths = (0..24).map(|_| { let off = vec2(rng.signed() * 200.0, rng.unit() * 120.0); Moth::new(&mut rng, star + off) }).collect();
        let owl = Flyer::new(beasts::NIGHT, walls.mid + vec2(walls.hole * 1.3, 0.0), 1.55, true);
        let folk = (0..13).map(|_| (Plate::Folk(2 + rng.below(6) as u8), rng.below(walls.bays as usize) as i32, 1.0 + rng.below(3) as f32)).collect();
        let who = Walker::new(tower(&walls, 2.0), 0.72, if rng.chance(0.5) { 1.0 } else { -1.0 }, w.dress);
        w.dust.motes.clear();
        w.dust.floor = 0.0;
        Self { walls, star, way: 0.0, owl, round: rng.unit() * TAU, moths, leaves: Vec::new(), folk, who, taken: false, since: 0.0, roll: rng.signed() * 0.05 }
    }
}

/// Behind the balustrade of the tower, so many storeys below its edge.
fn tower(c: &Walls, storey: f32) -> Vec2 {
    let d = c.storeys * 1.15;
    let t = (1.0 / (1.0 - (storey - 0.04) / d) - 1.0) / 1.15;
    c.mid + Vec2::angled(c.tower) * c.hole * (1.075 + t)
}

impl Act for Court {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.walls.step(w, dt);
        self.roll += dt * 0.008;
        let goal = 0.15 + 0.55 * smoothstep(0.0, t.chapter().len() * 0.6, t.since());
        ease(&mut self.walls.windows, goal, 2.0, dt);
        // The star rises in a wide spiral.
        self.way = (self.way + dt / (t.chapter().len() * 0.45).max(4.0)).min(1.0);
        let k = smoothstep(0.0, 1.0, self.way);
        let a = 1.6 + self.way * 7.5 + 0.12 * w.t;
        let wide = self.walls.hole * lerp(1.15, 0.30, k);
        let floats = self.walls.mid + vec2(a.cos() * wide, lerp(520.0, 0.0, k) + a.sin() * wide * 0.7);
        let peak = t.to_peak() < 0.0 || t.left() < 6.0;
        self.round += dt * lerp(0.55, 1.15, w.level);
        if !self.taken {
            self.star = floats + vec2(noise1(w.t * 0.8), noise1(w.t * 0.7 + 9.0)) * 26.0;
            let orbit = self.walls.mid + vec2(self.round.cos() / 0.88, self.round.sin()) * self.walls.hole * 1.28;
            let to = if peak { self.star } else { orbit };
            let v = (to - self.owl.at) * if peak { 1.9 } else { 1.4 };
            let v = if v.length() > 560.0 { v.normalized() * 560.0 } else { v };
            self.owl.v += (v - self.owl.v) * (1.0 - (-dt / 0.35).exp());
            self.owl.effort = if peak { 1.0 } else { 0.45 + 0.4 * noise1(w.t * 0.4) };
            if peak && (self.owl.at - self.star).length() < 46.0 {
                self.taken = true;
                w.dust.burst(&mut w.rng, self.star, 70, 420.0, GOLD);
                w.dust.ring(self.star, 700.0, 1.5, GOLD);
                for _ in 0..60 {
                    self.leaves.push(Falling { dir: Vec2::angled(w.rng.unit() * TAU) * w.rng.range(0.5, 1.2), z: w.rng.range(0.8, 1.1), fall: w.rng.range(0.10, 0.26), turn: w.rng.unit() * 6.0, hue: w.rng.below(2) });
                }
                self.who.pose = Pose::Cheer;
            }
        } else {
            // Up and out through the hole: it gets smaller and becomes a sign.
            self.since += dt;
            let a = self.round * 1.6;
            let far = smoothstep(0.0, 4.5, self.since);
            let to = self.walls.mid + vec2(a.cos(), a.sin()) * self.walls.hole * lerp(1.0, 0.15, far);
            let v = (to - self.owl.at) * 2.2;
            self.owl.v += (v - self.owl.v) * (1.0 - (-dt / 0.3).exp());
            self.owl.s = lerp(1.55, 0.35, far);
            self.owl.effort = 1.0;
            self.star = self.owl.at + self.owl.v.normalized() * 10.0 * self.owl.s;
            if self.since > 4.0 {
                w.meet(Spirit::Owl);
            }
        }
        self.owl.step(w, dt);
        for m in &mut self.moths {
            m.step(w, self.star, dt);
        }
        // Leaves fall down on us: from the edge of the hole outwards, and bigger and bigger.
        if w.rng.rate(2.0 + 7.0 * w.level, dt) || t.audio.kick {
            self.leaves.push(Falling { dir: Vec2::angled(w.rng.unit() * TAU) * w.rng.range(0.6, 1.1), z: 1.0, fall: w.rng.range(0.08, 0.20), turn: w.rng.unit() * 6.0, hue: w.rng.below(2) });
        }
        for l in &mut self.leaves {
            l.z -= l.fall * dt * (1.6 - l.z);
            l.turn += dt * (1.0 + 2.0 * noise1(w.t * 0.8 + l.fall * 90.0));
            l.dir += vec2(noise1(w.t * 0.9 + l.fall * 300.0), noise1(w.t + l.fall * 500.0)) * 0.12 * dt;
        }
        let (mid, hole, wide) = (self.walls.mid, self.walls.hole, w.w);
        self.leaves.retain(|l| l.z > 0.12 && (mid.x + l.dir.x * hole / l.z - wide * 0.5).abs() < wide * 0.6);
        self.walls.lights[0] = [self.star.x, self.star.y, 190.0, 0.75 + 0.35 * w.audio.pulse];
        self.who.gaze = Some(self.star);
        self.who.star = 0.0;
        self.who.at = tower(&self.walls, 2.0);
        self.who.step(w, dt);
        if w.rng.rate(10.0 + 24.0 * w.level, dt) {
            let (p, v) = (self.star, vec2(w.rng.signed(), w.rng.signed()) * 60.0);
            w.dust.star(&mut w.rng, p, v, GOLD);
        }
        w.dust.wind = Vec2::ZERO;
        w.dust.whirl = 50.0;
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        // The head leans back and turns a little.
        pen.eye.roll = self.roll * smoothstep(0.0, 3.0, w.t) + 0.012 * noise1(w.t * 0.2);
        pen.eye.zoom = 1.07;
        self.walls.back(pen, w);
        for (plate, i, storey) in &self.folk {
            let a = self.walls.bay(FRAC_PI_2, *i);
            // Only where they do not stand on their heads.
            if a.sin() > 0.25 && (a - self.walls.tower).abs() > 0.3 {
                self.walls.stands(pen, *plate, a, *storey - 0.05, 1.0);
            }
        }
        self.who.draw(pen, w);
        let ink = self.walls.tone.inks[2];
        w.dust.draw(pen, w, false);
        if !self.taken {
            self.shine(pen, w);
        }
        for m in &self.moths {
            m.draw(pen, w, [1.0, 0.90, 0.70], ink);
        }
        if self.taken && self.since > 1.5 {
            self.owl.draw(pen, w);
            self.shine(pen, w);
            self.walls.front(pen);
        } else {
            self.walls.front(pen);
            self.owl.draw(pen, w);
            if self.taken {
                self.shine(pen, w);
            }
        }
        for l in &self.leaves {
            let p = self.walls.mid + l.dir * self.walls.hole / l.z;
            let s = (5.5 / l.z).min(40.0);
            let d = Vec2::angled(l.turn) * s;
            let flat = (l.turn * 2.3).cos().abs();
            let c = self.walls.tone.inks[3 + l.hue];
            pen.leaf(p - d, p + d, s * (0.2 + 0.4 * flat), Tint(c, smoothstep(1.0, 0.94, l.z)), self.walls.tone.inks[5], 0.7);
        }
        w.dust.draw(pen, w, true);
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.star
    }
}

impl Court {
    fn shine(&self, pen: &mut Pen, w: &World) {
        let beat = 1.0 + 0.4 * w.audio.pulse;
        pen.glow(self.star, 150.0 * beat, Tint(GOLD, 0.55));
        pen.glint(self.star, 6.5 * beat, 13.0, 0.1 * w.t, [1.0, 0.95, 0.80]);
    }
}
