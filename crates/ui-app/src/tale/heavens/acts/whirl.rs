//! The land is a record. It turns under the wanderer, who has to walk to stay in place, a ray of the
//! sun reads its grooves, and everybody who was met on the way dances around the tree in the middle.
//! At the peak somebody scratches it.

use std::f32::consts::{FRAC_PI_2, TAU};

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, mix_rgb, noise1, smoothstep, Rng};
use crate::tale::heavens::beasts::{self, Fish, Flyer, Runner, Swimmer};
use crate::tale::heavens::hills::{self, Hill, Hills, Tone, Whirl as Rings, SLANT};
use crate::tale::heavens::party::Party;
use crate::tale::heavens::pen::{Pen, Tint};
use crate::tale::heavens::press::Plate;
use crate::tale::heavens::spirits::{self, Spirit};
use crate::tale::heavens::tree::Tree;
use crate::tale::heavens::walker::Pose;
use crate::tale::heavens::World;
use crate::tale::Tick;

const RECORD: usize = 2;
const GOLD: [f32; 3] = [1.0, 0.88, 0.58];
/// How far below the eye the middle of the record is.
const MIDDLE: f32 = 325.0;
const POSTS: usize = 32;

enum Who {
    Beast(Box<Runner>),
    Folk(u8),
}

struct Dancer {
    who: Who,
    /// Way from the middle and angle, height above the ground and speed upwards.
    rho: f32,
    phi: f32,
    high: f32,
    v: f32,
    /// How well it can jump, and how far behind the beat it is.
    legs: f32,
    late: f32,
    wait: Option<f32>,
}

pub struct Whirl {
    land: Hills,
    tree: Tree,
    leaf: [[f32; 3]; 2],
    us: Party,
    side: f32,
    dancers: Vec<Dancer>,
    owl: Option<Flyer>,
    fish: Vec<Swimmer>,
    angle: f32,
    omega: f32,
    grown: f32,
    /// How much of the record has been read.
    read: f32,
    /// Seconds since the scratch.
    scratch: Option<f32>,
    turn: usize,
}

impl Whirl {
    pub fn new(w: &mut World, t: &Tick) -> Self {
        let mut rng = Rng::new(w.rng.unit(), 0x3EC0);
        let tone = [hills::VERMILION, hills::EMBER, hills::MIDNIGHT][rng.below(3)];
        let tone = Tone { share: tone.share * 0.86, ..tone };
        let mut land = Hills::new(&mut rng, w.w, tone, 3, 330.0, 400.0);
        land.plant(&mut rng, 0.9, 0.2);
        land.rows.retain(|r| r.hill == 0);
        land.hills[1] = Hill { base: 362.0, low: 56.0, ..land.hills[1] };
        land.hills[RECORD] = Hill { base: 392.0, low: 82.0, swing: [9.0, 4.0], ..land.hills[RECORD] };
        land.dense = 9.0;
        land.lit = 0.5;
        land.sun = [w.w * rng.range(0.25, 0.75), 150.0, 22.0, 0.8];
        land.whirls.push(Rings { hill: RECORD, x: land.aside, z: land.depth(MIDDLE), size: 2.3, spin: 0.0 });
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let foot = land.spot(RECORD, land.aside, MIDDLE);
        let tree = Tree::new(&mut rng, foot, 470.0);
        let (y, x) = (place(&land, 1.62, -FRAC_PI_2).0.y, w.w * 0.5 - side * 40.0);
        let us = Party::new(w, vec2(x, y), 1.4, side);

        let has = |s: Spirit| w.met.iter().any(|m| m.who == s);
        let mut list: Vec<Who> = Vec::new();
        for (spirit, build) in [(Spirit::Deer, beasts::DEER), (Spirit::Horse, beasts::HORSE)] {
            if has(spirit) {
                for _ in 0..2 {
                    list.push(Who::Beast(Box::new(Runner::new(build, beasts::NIGHT, foot, 1.0, 1.0))));
                }
            }
        }
        while list.len() < 11 {
            let i = rng.below(list.len() + 1);
            list.insert(i, Who::Folk([2, 3, 4, 6, 7, 7][rng.below(6)]));
        }
        let n = list.len() as f32;
        let dancers = list
            .into_iter()
            .enumerate()
            .map(|(i, who)| {
                let legs = match who { Who::Beast(_) => 1.2, Who::Folk(_) => rng.range(0.7, 1.1) };
                Dancer { who, rho: rng.range(1.0, 1.28), phi: (i as f32 + 0.3 * rng.signed()) / n * TAU, high: 0.0, v: 0.0, legs, late: 0.09 * rng.unit(), wait: None }
            })
            .collect();
        let owl = has(Spirit::Owl).then(|| Flyer::new(beasts::NIGHT, foot - vec2(300.0, 420.0), 0.9, false));
        let mut fish = Vec::new();
        if has(Spirit::Whale) {
            fish.push(Swimmer::new(Fish::Whale, beasts::NIGHT, foot + vec2(-380.0, -330.0), 0.42, 0.0));
        }
        if has(Spirit::Koi) {
            fish.extend((0..2).map(|i| Swimmer::new(Fish::Koi, beasts::SEA, foot + vec2(-300.0 + 120.0 * i as f32, -190.0), 1.35, 0.0)));
        }
        if has(Spirit::Dragon) {
            fish.push(Swimmer::new(Fish::Dragon, beasts::FLAME, foot + vec2(-420.0, -250.0), 0.6, 0.0));
        }
        w.dust.motes.clear();
        w.dust.floor = 0.0;
        let leaf = if tone.share < 0.4 { [[0.98, 0.80, 0.44], [0.62, 0.50, 0.95]] } else { [[0.98, 0.93, 0.86], [0.92, 0.36, 0.26]] };
        let scratch = (t.to_peak() < -3.0).then_some(9.0);
        Self { land, tree, leaf, us, side, dancers, owl, fish, angle: rng.unit() * TAU, omega: 0.0, grown: 0.45, read: 0.0, scratch, turn: 0 }
    }

    /// The place on the record that the sun is reading.
    fn needle(&self, t: f32) -> (Vec2, f32) {
        place(&self.land, lerp(1.75, 0.45, t) + 0.03 * noise1(self.angle * 2.0), -0.45 * self.side - FRAC_PI_2 + self.side * 1.35)
    }

    fn hop(&mut self, force: f32) {
        for d in &mut self.dancers {
            if d.high <= 0.0 && d.wait.is_none() {
                d.wait = Some(d.late);
                d.legs = d.legs.max(0.5);
                d.v = 215.0 * force * d.legs;
            }
        }
    }
}

/// A place on the record by way from the middle and angle; and how far below the eye it is.
fn place(land: &Hills, rho: f32, phi: f32) -> (Vec2, f32) {
    let r = MIDDLE * (-rho * phi.sin() / SLANT).exp();
    (land.spot(RECORD, land.aside + rho * phi.cos(), r), r)
}

impl Act for Whirl {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.land.step(dt);
        // Turns with the music; the scratch pulls it to and fro.
        let mut want = (0.42 + 0.38 * w.level) * self.side;
        let mut quick = 0.5;
        if self.scratch.is_none() && t.to_peak() <= 0.0 {
            self.scratch = Some(0.0);
        }
        if let Some(s) = &mut self.scratch {
            *s += dt;
            let marks = [0.0, 0.24, 0.46, 0.78, 1.02, 1.45];
            if *s < 2.0 {
                let i = marks.iter().filter(|m| **m <= *s).count();
                want = [-3.6, 4.2, -4.6, 3.4, -3.0, 5.0][(i - 1).min(5)] * self.side;
                quick = 0.045;
                if self.turn < i {
                    self.turn = i;
                    let at = self.tree.foot;
                    self.land.shake(self.land.aside, MIDDLE, 1.5);
                    w.dust.wave(at, 760.0, 1.1, GOLD, 0.34);
                    w.dust.burst(&mut w.rng, at - vec2(0.0, 60.0), 40, 520.0, GOLD);
                    self.hop(1.7);
                }
            } else {
                want *= 1.45;
            }
        }
        ease(&mut self.omega, want, quick, dt);
        self.angle += self.omega * dt;
        self.land.whirls[0].spin = self.angle;
        let home = if self.scratch.is_some() { 1.0 } else { 0.78 };
        ease(&mut self.grown, home, 2.5, dt);
        self.read = (t.since() / t.chapter().len()).clamp(0.0, 1.0);

        if t.audio.beat {
            self.hop(0.75 + 0.6 * w.level);
            self.land.shake(self.land.aside, MIDDLE, 0.18 + 0.35 * w.level);
        }
        for d in &mut self.dancers {
            if let Some(s) = &mut d.wait {
                *s -= dt;
                if *s <= 0.0 {
                    d.wait = None;
                    d.high = 0.1;
                }
            }
            if d.high > 0.0 {
                d.v -= 900.0 * dt;
                d.high += d.v * dt;
                if d.high <= 0.0 {
                    d.high = 0.0;
                }
            }
            // Everybody also takes a few steps of their own.
            let own = 0.20 * self.side;
            d.phi = (d.phi - (self.omega + own) * dt).rem_euclid(TAU);
            let (at, r) = place(&self.land, d.rho, d.phi);
            let far = r / MIDDLE;
            let way = (self.omega + own) * d.phi.sin();
            if let Who::Beast(b) = &mut d.who {
                b.s = 0.95 * far;
                b.at = at - vec2(0.0, d.high * far);
                let face = if way.abs() > 0.08 { way.signum() } else { b.face };
                b.face = face;
                b.speed = face * (own.abs() * d.rho * r * 1.4 + 40.0 * self.omega.abs());
                b.leap = if d.high > 6.0 { (0.5 - d.v / 700.0).clamp(0.05, 0.95) } else { 0.0 };
                b.gaze = Some(self.tree.top());
                b.step(w, dt);
            }
        }

        // Walks against the turning ground.
        let r = MIDDLE * (1.62 / SLANT).exp();
        let speed = (self.omega * 1.62 * r).clamp(-420.0, 420.0);
        let y = place(&self.land, 1.62, -FRAC_PI_2).0.y;
        self.us.who.gaze = Some(self.tree.top());
        self.us.who.pose = if self.scratch.is_some_and(|s| s > 2.0 && s < 6.0) { Pose::Cheer } else { Pose::Up };
        let speed = if self.us.who.pose == Pose::Cheer { 0.0 } else { speed };
        self.us.step(w, dt, speed, speed, |x| vec2(x, y));

        let top = self.tree.top();
        let mid = self.tree.foot - vec2(0.0, 250.0);
        if let Some(o) = &mut self.owl {
            let a = w.t * 0.55 * self.side;
            let to = top + vec2(a.cos() * 330.0, a.sin() * 70.0 - 70.0);
            let v = ((to - o.at) * 1.8).clamp(Vec2::splat(-420.0), Vec2::splat(420.0));
            o.v += (v - o.v) * (1.0 - (-dt / 0.4).exp());
            o.effort = 0.5 + 0.4 * noise1(w.t * 0.5);
            o.step(w, dt);
        }
        let n = self.fish.len() as f32;
        for (i, f) in self.fish.iter_mut().enumerate() {
            let a = self.side * (w.t * (0.34 + 0.10 * w.level) + i as f32 / n * TAU);
            let to = mid + vec2(a.cos() * (410.0 + 40.0 * i as f32), a.sin() * 120.0 - 40.0 * i as f32 + 60.0);
            f.steer(to, 1.7, dt);
            let far = (to - f.head()).length();
            ease(&mut f.speed, (far * 1.1).clamp(60.0, 340.0), 0.5, dt);
            f.step(w, dt);
        }
        if w.rng.rate(9.0 + 22.0 * w.level, dt) {
            let p = self.tree.twig(&mut w.rng);
            let v = vec2(w.rng.signed() * 20.0, 10.0);
            w.dust.star(&mut w.rng, p, v, GOLD);
        }
        if t.audio.kick {
            let (p, _) = self.needle(self.read);
            w.dust.burst(&mut w.rng, p, 9, 190.0, GOLD);
        }
        w.dust.wind = vec2(-self.omega * 60.0, 0.0);
        w.dust.whirl = 70.0;
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        self.land.sky(pen, w);
        spirits::signs(pen, w, self.land.tone.light, 0.9);
        for i in 0..2 {
            self.land.hill(pen, i);
            self.land.trees(pen, w, i);
        }
        self.land.hill(pen, RECORD);
        w.dust.draw(pen, w, false);
        self.label(pen, w);

        // Everything on the record from far to near.
        enum Item {
            Post(usize),
            Dancer(usize),
            Tree,
        }
        let mut list = vec![(MIDDLE, Item::Tree)];
        for i in 0..POSTS {
            list.push((place(&self.land, 2.05, self.post(i)).1, Item::Post(i)));
        }
        for (i, d) in self.dancers.iter().enumerate() {
            list.push((place(&self.land, d.rho, d.phi).1, Item::Dancer(i)));
        }
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        let tone = self.land.tone;
        let folk = [mix_rgb(tone.paper[0], [1.0; 3], 0.4), tone.ink[0], tone.tree[2]];
        for (r, item) in list {
            match item {
                Item::Tree => {
                    self.fish.iter().filter(|f| f.angle.cos() * self.side < 0.0).for_each(|f| f.draw(pen, w));
                    self.tree.draw(pen, w, self.grown, tone.tree[2], mix_rgb(tone.light, tone.ink[0], 0.35), self.leaf);
                    self.fish.iter().filter(|f| f.angle.cos() * self.side >= 0.0).for_each(|f| f.draw(pen, w));
                }
                Item::Post(i) => self.light(pen, w, i, r),
                Item::Dancer(i) => {
                    let d = &self.dancers[i];
                    match &d.who {
                        Who::Beast(b) => b.draw(pen, w),
                        Who::Folk(n) => {
                            let (at, _) = place(&self.land, d.rho, d.phi);
                            let k = r / MIDDLE;
                            let tip = 0.16 * noise1(w.t * 1.3 + d.phi) + 0.0011 * d.v * if d.high > 0.0 { 1.0 } else { 0.0 };
                            let face = if (self.omega * d.phi.sin()) < 0.0 { -1.0 } else { 1.0 };
                            pen.print(Plate::Folk(*n), at - vec2(0.0, d.high * k), vec2(tip, -1.0) * 92.0 * k, face, folk, 0.5, 1.0);
                        }
                    }
                }
            }
        }
        if let Some(o) = &self.owl {
            o.draw(pen, w);
        }
        self.us.draw(pen, w);
        w.dust.draw(pen, w, true);
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.tree.foot
    }
}

impl Whirl {
    fn post(&self, i: usize) -> f32 {
        (i as f32 / POSTS as f32 * TAU - self.angle).rem_euclid(TAU)
    }

    /// Round equalizer: a stack of lights for every band.
    fn light(&self, pen: &mut Pen, w: &World, i: usize, r: f32) {
        let (at, _) = place(&self.land, 2.05, self.post(i));
        let ear = w.band(i.min(POSTS - i) as f32 / (POSTS / 2) as f32);
        let k = (r / MIDDLE).powf(0.75);
        let tone = &self.land.tone;
        let c = mix_rgb(tone.light, tone.ink[0], 0.10);
        let n = 14;
        for j in 0..n {
            let on = smoothstep(0.0, 1.0, ear * 1.25 * n as f32 - j as f32 + 0.4);
            let y = (6.0 + 10.0 * j as f32) * k;
            let half = (10.0 - 0.5 * j as f32) * k;
            let p = at - vec2(0.0, y);
            if on > 0.02 {
                pen.line(p - vec2(half, 0.0), 3.6 * k, p + vec2(half, 0.0), 3.6 * k, Tint(tone.tree[2], on));
                pen.line(p - vec2(half, 0.0), 2.5 * k, p + vec2(half, 0.0), 2.5 * k, Tint(mix_rgb(c, [1.0, 0.45, 0.25], j as f32 / n as f32), on));
            } else {
                pen.dot(p, 0.9 * k, Tint(tone.tree[2], 0.6));
            }
        }
    }

    /// The label in the middle and the ray that reads the grooves.
    fn label(&self, pen: &mut Pen, w: &World) {
        let tone = &self.land.tone;
        for (rho, wide) in [(0.62f32, 2.4f32), (0.56, 0.9)] {
            let line: Vec<Vec2> = (0..=64).map(|i| place(&self.land, rho, i as f32 / 64.0 * TAU).0).collect();
            pen.stroke(&line, tone.tree[2], |_| wide);
        }
        for i in 0..24 {
            // Marks like the letters of a label; they show how it turns.
            let a = i as f32 / 24.0 * TAU - self.angle;
            let (p, r) = place(&self.land, 0.47, a);
            let (q, _) = place(&self.land, 0.47 - if i % 6 == 0 { 0.14 } else { 0.05 }, a);
            pen.line(p, 0.0055 * r, q, 0.0045 * r, tone.tree[2]);
        }
        let (p, _) = self.needle(self.read);
        let sun = vec2(self.land.sun[0], self.land.sun[1]);
        let beat = 0.6 + 0.6 * w.audio.pulse;
        for i in 0..3 {
            pen.beam(sun, 1.0 + 2.0 * i as f32, p, 0.6 + 2.2 * i as f32, Tint(tone.light, (0.42 - 0.12 * i as f32) * beat));
        }
        pen.glow(p, 90.0 * beat, Tint(GOLD, 0.6));
        pen.glint(p, 4.0 * beat, 11.0, 0.0, [1.0, 0.96, 0.85]);
    }
}
