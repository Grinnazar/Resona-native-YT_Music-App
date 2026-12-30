//! Home. The wanderer plants the star, and a tree of light grows out of it. Everybody who was met on
//! the way comes back, and when the tree is in full bloom it becomes day.

use std::f32::consts::TAU;

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep, Rng};
use crate::tale::heavens::beasts::{self, Fish, Flyer, Runner, Swimmer};
use crate::tale::heavens::dust::Kind as Dusty;
use crate::tale::heavens::hills::{self, Hills, Tone, Whirl};
use crate::tale::heavens::party::Party;
use crate::tale::heavens::pen::{Pen, Tint};
use crate::tale::heavens::spirits::{self, Spirit};
use crate::tale::heavens::tree::Tree;
use crate::tale::heavens::walker::Pose;
use crate::tale::heavens::World;
use crate::tale::Tick;

const STAGE: usize = 3;
const GOLD: [f32; 3] = [1.0, 0.88, 0.58];

/// Somebody who comes to the tree: when, where to, and how far below the eye.
struct Guest {
    who: Runner,
    when: f32,
    to: f32,
    row: f32,
    /// Lies down there, or keeps standing and grazes.
    rests: bool,
}

pub struct Planting {
    land: Hills,
    tones: [Tone; 2],
    us: Party,
    side: f32,
    row: f32,
    tree: Tree,
    seed: Vec2,
    /// Seconds since the star is in the ground.
    planted: Option<f32>,
    /// Seconds of the planting itself.
    act: Option<f32>,
    star: Vec2,
    grown: f32,
    bloom: Option<f32>,
    dawn: f32,
    guests: Vec<Guest>,
    owl: Option<Flyer>,
    fish: Vec<Swimmer>,
    aurora: f32,
    glow: f32,
}

impl Planting {
    pub fn new(w: &mut World, t: &Tick) -> Self {
        let mut rng = Rng::new(w.rng.unit(), 0x7EE5);
        let tones = if rng.chance(0.6) { [hills::MIDNIGHT, hills::VERMILION] } else { [Tone { sky: [[0.02, 0.03, 0.10], [0.16, 0.24, 0.42]], ..hills::SNOW }, hills::VERMILION] };
        let mut land = Hills::new(&mut rng, w.w, tones[0], 5, 400.0, 925.0);
        land.plant(&mut rng, 0.75, 0.0);
        land.rows.retain(|r| r.hill < 2);
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let row = land.hills[STAGE].low * 1.30;
        let spot = |x: f32| vec2(x, land.crest(STAGE, x) + row - land.hills[STAGE].low);
        let seed = spot(w.w * 0.5 + side * w.w * 0.14);
        let (x, r) = land.ground(STAGE, seed);
        let mid = land.depth(r);
        let us = Party::new(w, spot(w.w * 0.5 - side * w.w * 0.42), 1.35, side);
        land.whirls.push(Whirl { hill: STAGE, x, z: mid, size: 0.0, spin: 0.0 });
        let tree = Tree::new(&mut rng, seed, 640.0);

        let has = |s: Spirit| w.met.iter().any(|m| m.who == s);
        let mut guests = Vec::new();
        let mut when = 1.5;
        for (spirit, build, s, off, back) in [(Spirit::Deer, beasts::DEER, 1.45, 245.0, 0.94), (Spirit::Horse, beasts::HORSE, 1.40, 440.0, 0.90), (Spirit::Deer, beasts::DEER, 1.05, 360.0, 1.04)] {
            if has(spirit) {
                let to = seed.x + side * off;
                let mut who = Runner::new(build, beasts::NIGHT, vec2(w.w * 0.5 + side * (w.w * 0.5 + 160.0), seed.y), s, -side);
                if s < 1.2 {
                    who.build.horns = 0.0;
                }
                guests.push(Guest { who, when, to, row: row * back, rests: rng.chance(0.4) });
                when += 1.7;
            }
        }
        let owl = has(Spirit::Owl).then(|| Flyer::new(beasts::NIGHT, vec2(w.w * 0.5 - side * w.w * 0.6, 150.0), 1.0, false));
        let mut fish = Vec::new();
        if has(Spirit::Koi) {
            fish.extend((0..3).map(|i| Swimmer::new(Fish::Koi, beasts::SEA, vec2(-90.0 - 70.0 * i as f32, 560.0), 1.3, 0.0)));
        }
        if has(Spirit::Whale) {
            fish.push(Swimmer::new(Fish::Whale, beasts::NIGHT, vec2(-300.0, 240.0), 0.62, 0.0));
        }
        if has(Spirit::Dragon) {
            fish.push(Swimmer::new(Fish::Dragon, beasts::FLAME, vec2(w.w + 300.0, 200.0), 0.72, 3.1));
        }
        w.dust.motes.clear();
        w.dust.floor = 0.0;
        w.dust.pull = None;
        // Whoever comes in late finds the tree in bloom.
        let late = t.since() > 0.5 * t.chapter().len() && t.to_peak() < -2.0;
        let mut me = Self { land, tones, us, side, row, tree, seed, planted: None, act: None, star: seed, grown: 0.0, bloom: None, dawn: 0.0, guests, owl, fish, aurora: 0.0, glow: 0.0 };
        if late {
            (me.planted, me.act, me.grown, me.bloom, me.glow) = (Some(20.0), Some(9.0), 1.0, Some(9.0), 1.0);
            me.us.who.star = 0.0;
            let x = me.seat();
            me.us.who.place(vec2(x, me.seed.y));
        }
        me
    }

    /// Where the wanderer sits down to look at it.
    fn seat(&self) -> f32 {
        self.seed.x - self.side * 215.0
    }
}

impl Act for Planting {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.land.step(dt);
        ease(&mut self.aurora, 1.0 - self.dawn, 3.0, dt);
        self.land.tone = self.tones[0].mix(&self.tones[1], self.dawn);
        self.land.lit = (0.25 + 0.6 * self.glow).min(0.8);
        let horizon = self.land.hills[0].base;
        self.land.sun = [self.seed.x - self.side * w.w * 0.30, lerp(horizon + 90.0, horizon * 0.50, self.dawn), 26.0, 0.25 + 0.75 * self.dawn];

        let (land, row, side) = (&self.land, self.row, self.side);
        let ground = |x: f32| vec2(x, land.crest(STAGE, x) + row - land.hills[STAGE].low);
        // Walk there, kneel, plant it, step back, sit down.
        let near = self.seed.x - side * 46.0;
        let x = self.us.who.at.x;
        let mut speed = 0.0;
        let who = &mut self.us.who;
        match self.act {
            None => {
                let way = (near - x) * side;
                let time = (t.chapter().len() * 0.13).clamp(1.6, 3.6);
                speed = (way / time * 1.4).clamp(80.0, 330.0) * side;
                who.pose = Pose::Up;
                who.gaze = None;
                if way < 6.0 {
                    speed = 0.0;
                    self.act = Some(0.0);
                }
            }
            Some(s) => {
                let s = s + dt;
                self.act = Some(s);
                let lamp = who.lamp();
                if s < 1.8 {
                    who.pose = Pose::Kneel;
                    who.gaze = Some(self.seed);
                    let k = smoothstep(0.8, 1.7, s);
                    if s > 0.8 {
                        who.star = 0.0;
                    }
                    self.star = lamp + (self.seed - lamp) * k - vec2(0.0, 46.0 * (k * std::f32::consts::PI).sin());
                } else {
                    if self.planted.is_none() {
                        self.planted = Some(0.0);
                        w.dust.burst(&mut w.rng, self.seed, 90, 430.0, GOLD);
                        w.dust.wave(self.seed, 700.0, 2.0, GOLD, 0.24);
                    }
                    let way = (self.seat() - x).abs();
                    if s > 3.0 && way > 8.0 && self.bloom.is_none_or(|b| b > 0.0) {
                        self.us.who.pose = Pose::Up;
                        speed = -side * (way * 1.2).clamp(24.0, 90.0);
                    } else if s > 3.0 {
                        self.us.who.face = side;
                        self.us.who.pose = if self.bloom.is_some_and(|b| b < 3.2) { Pose::Cheer } else { Pose::Sit };
                    }
                    self.us.who.gaze = Some(self.tree.top());
                }
            }
        }
        self.us.who.wind = -side * 40.0;
        self.us.step(w, dt, speed, 0.0, ground);

        if let Some(p) = &mut self.planted {
            if *p < 0.02 {
                let (x, r) = self.land.ground(STAGE, self.seed);
                self.land.shake(x, r, 1.5);
            }
            *p += dt;
            let whole = (t.to_peak() + *p).max(3.0);
            let want = if self.bloom.is_some() { 1.0 } else { 0.10 + 0.66 * smoothstep(0.0, 1.0, *p / whole) };
            ease(&mut self.grown, want, 0.8, dt);
            ease(&mut self.glow, 1.0, 2.0, dt);
            self.land.whirls[0].size += (2.1 - self.land.whirls[0].size) * dt * 0.8;
            self.land.whirls[0].spin += dt * (0.1 + 0.5 * w.level);
            if self.bloom.is_none() && *p > 1.5 && t.to_peak() <= 0.0 {
                self.bloom = Some(0.0);
                let top = self.tree.top();
                w.dust.burst(&mut w.rng, top, 260, 820.0, GOLD);
                w.dust.ring(top, 1300.0, 2.2, GOLD);
                let (x, r) = self.land.ground(STAGE, self.seed);
                self.land.shake(x, r, 1.7);
            }
            for g in &mut self.guests {
                g.when -= dt;
                let b = &mut g.who;
                let left = (g.to - b.at.x) * b.face;
                let (wait, hill) = (g.when > 0.0, &self.land.hills[STAGE]);
                let go = if wait { 0.0 } else { 175.0 * smoothstep(0.0, 130.0, left) };
                ease(&mut b.speed, b.face * go, 0.3, dt);
                let x = b.at.x + b.speed * dt;
                b.at = vec2(x, self.land.crest(STAGE, x) + g.row - hill.low);
                let there = !wait && left < 25.0;
                b.gaze = Some(self.seed - vec2(0.0, 330.0));
                b.sit = f32::from(u8::from(there && g.rests));
                let bows = there && !g.rests && noise1(w.t * 0.16 + g.row) > 0.12;
                b.bow += (f32::from(u8::from(bows)) * 0.9 - b.bow) * dt * 1.5;
                b.step(w, dt);
            }
        }
        if let Some(b) = &mut self.bloom {
            *b += dt;
            let rest = (t.left() + *b).max(6.0);
            let to = smoothstep(0.0, 1.0, *b / (rest * 0.75)) * 0.92;
            ease(&mut self.dawn, to, 1.0, dt);
        }
        if t.audio.beat && self.planted.is_some() {
            let (x, r) = self.land.ground(STAGE, self.seed);
            self.land.shake(x, r, 0.12 + 0.35 * w.level);
        }
        self.sky(w, dt);
        let leaves = self.grown * (3.0 + 20.0 * w.level);
        if self.planted.is_some() && w.rng.rate(leaves, dt) {
            let p = self.tree.twig(&mut w.rng);
            if p.y > self.seed.y - 640.0 * self.grown {
                let v = vec2(w.rng.signed() * 26.0, 6.0);
                w.dust.star(&mut w.rng, p, v, GOLD);
            }
        }
        if self.bloom.is_some() {
            w.dust.weather(&mut w.rng, Dusty::Leaf, w.w, 7.0, dt, [0.98, 0.80, 0.50]);
        }
        w.dust.wind = vec2(26.0, 0.0);
        w.dust.whirl = 60.0;
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        self.land.sky(pen, w);
        super::snow::aurora(pen, w, self.aurora * 0.8, 370.0, self.side);
        spirits::signs(pen, w, self.land.tone.light, 1.0 - 0.5 * self.dawn);
        self.fish.iter().filter(|f| f.kind != Fish::Koi).for_each(|f| f.draw(pen, w));
        let Self { land, us, tree, guests, fish, owl, .. } = self;
        let (grown, glow, seed, bloom) = (self.grown, self.glow, self.seed, self.bloom);
        let (star, act) = (self.star, self.act);
        land.draw(pen, w, |pen, i| {
            if i != STAGE {
                return;
            }
            w.dust.draw(pen, w, false);
            guests.iter().filter(|g| g.row < 0.97 * self.row).for_each(|g| g.who.draw(pen, w));
            // Light on the ground, and out of the heart of the tree.
            let beat = 1.0 + 0.3 * w.audio.pulse;
            pen.glow(seed - vec2(0.0, 20.0), 260.0 * glow * beat, Tint(GOLD, 0.55 * glow));
            if grown > 0.0 {
                let top = tree.top();
                pen.glow(top + vec2(0.0, 60.0), 520.0 * grown, Tint(GOLD, 0.26 * grown * beat));
                let behind = |f: &&Swimmer| f.kind == Fish::Koi && f.angle.sin() < 0.0;
                fish.iter().filter(behind).for_each(|f| f.draw(pen, w));
                tree.draw(pen, w, grown, [0.10, 0.07, 0.16], [1.0, 0.86, 0.56], [[1.0, 0.86, 0.46], [0.98, 0.52, 0.44]]);
                fish.iter().filter(|f| f.kind == Fish::Koi && f.angle.sin() >= 0.0).for_each(|f| f.draw(pen, w));
                pen.glint(seed - vec2(0.0, 8.0), 4.0 * beat, 12.0, 0.0, [1.0, 0.95, 0.8]);
            }
            if let Some(o) = owl {
                o.draw(pen, w);
            }
            us.draw(pen, w);
            guests.iter().filter(|g| g.row >= 0.97 * self.row).for_each(|g| g.who.draw(pen, w));
            if act.is_some_and(|s| s > 0.8 && s < 1.85) {
                pen.glow(star, 150.0, Tint(GOLD, 0.6));
                pen.glint(star, 5.5, 14.0, 0.0, [1.0, 0.95, 0.8]);
            }
        });
        w.dust.draw(pen, w, true);
        if let Some(b) = bloom.filter(|b| *b < 4.0) {
            let k = (-b * 2.4).exp();
            pen.glow(self.tree.top(), w.w * 0.8, Tint([1.0, 0.94, 0.80], 0.75 * k));
        }
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.seed
    }
}

impl Planting {
    /// Those who come through the air.
    fn sky(&mut self, w: &World, dt: f32) {
        let top = self.tree.top();
        let here = self.planted.map_or(0.0, |p| smoothstep(1.0, 6.0, p));
        if let Some(o) = &mut self.owl {
            let a = w.t * 0.5 * self.side;
            let to = if here > 0.0 { top + vec2(a.cos() * 340.0, a.sin() * 80.0 - 90.0) } else { o.at };
            let v = ((to - o.at) * 1.5).clamp(Vec2::splat(-400.0), Vec2::splat(400.0));
            o.v += (v - o.v) * (1.0 - (-dt / 0.45).exp());
            o.effort = 0.5 + 0.4 * noise1(w.t * 0.5);
            o.step(w, dt);
        }
        for (i, f) in self.fish.iter_mut().enumerate() {
            if here <= 0.0 {
                continue;
            }
            let i = i as f32;
            let (to, rate, speed) = match f.kind {
                // Around the trunk, in and out of the crown.
                Fish::Koi => { let a = w.t * 0.8 + i * TAU / 3.0; (self.seed + vec2(a.cos() * 235.0, -260.0 - 70.0 * i + a.sin() * 80.0), 2.6, 150.0 + 90.0 * w.level) }
                Fish::Whale => { let a = w.t * 0.13; (vec2(w.w * (0.5 + 0.40 * a.sin()), 190.0 + 70.0 * (a * 2.0).cos()), 0.35, 62.0 + 40.0 * w.level) }
                Fish::Dragon => { let a = -w.t * 0.36; (vec2(w.w * (0.5 + 0.44 * a.cos()), 230.0 + 120.0 * (a * 2.0).sin()), 1.3, 215.0 + 90.0 * w.level) }
            };
            f.steer(to, rate, dt);
            ease(&mut f.speed, speed, 0.7, dt);
            f.step(w, dt);
        }
    }
}
