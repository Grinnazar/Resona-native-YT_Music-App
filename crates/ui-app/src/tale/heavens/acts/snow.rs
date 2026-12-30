//! Snow in the blue hour. A star deer walks ahead, lights hang in its antlers, and where it has
//! been the trees begin to shine. In the end it leaps into the sky and stays there.

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, mix_rgb, noise1, smoothstep, Rng};
use crate::tale::heavens::beasts::{self, Runner};
use crate::tale::heavens::dust::Kind as Dusty;
use crate::tale::heavens::hills::{self, Hills, Whirl};
use crate::tale::heavens::party::Party;
use crate::tale::heavens::pen::{Pen, Tint};
use crate::tale::heavens::spirits::{self, Spirit};
use crate::tale::heavens::World;
use crate::tale::Tick;

const STAGE: usize = 3;
const WARM: [f32; 3] = [1.0, 0.88, 0.62];

pub struct Snow {
    land: Hills,
    us: Party,
    deer: Runner,
    herd: Vec<(Runner, f32)>,
    row: f32,
    side: f32,
    /// Deer: seconds of its leap, and its speed.
    leap: Option<(f32, Vec2)>,
    gone: bool,
    flow: f32,
    aurora: f32,
}

impl Snow {
    pub fn new(w: &mut World, _: &Tick) -> Self {
        let mut rng = Rng::new(w.rng.unit(), 0x5709);
        let tone = if rng.chance(0.65) { hills::SNOW } else { hills::MIDNIGHT };
        let mut land = Hills::new(&mut rng, w.w, tone, 5, 350.0, 905.0);
        land.plant(&mut rng, 1.05, 0.0);
        land.haze = 0.75;
        for _ in 0..3 {
            let i = 1 + rng.below(3);
            let r = land.hills[i].low * 1.3;
            land.whirls.push(Whirl { hill: i, x: land.aside + rng.range(-0.2, 1.1) * w.w / r, z: land.depth(r), size: rng.range(0.6, 1.2), spin: rng.unit() * 6.0 });
        }
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let row = land.hills[STAGE].low * 1.35;
        let ground = |x: f32| vec2(x, land.crest(STAGE, x) + row - land.hills[STAGE].low);
        let us = Party::new(w, ground(w.side(-side) - side * 90.0), 1.45, side);
        let deer = Runner::new(beasts::DEER, beasts::NIGHT, ground(w.side(side)), 1.65, side);
        let herd = (0..4)
            .map(|i| {
                let x = w.w * rng.range(0.1, 0.9);
                let mut d = Runner::new(beasts::Build { horns: if i % 2 == 0 { 0.8 } else { 0.0 }, ..beasts::DEER }, beasts::NIGHT, vec2(x, 400.0), 0.36, if rng.chance(0.5) { 1.0 } else { -1.0 });
                d.skin.lw = 0.8;
                (d, rng.range(4.0, 40.0))
            })
            .collect();
        w.dust.motes.clear();
        Self { land, us, deer, herd, row, side, leap: None, gone: false, flow: 0.0, aurora: 0.0 }
    }
}

impl Act for Snow {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.land.step(dt);
        self.land.lit = (self.land.lit + dt * 0.10).min(0.75);
        ease(&mut self.aurora, 1.0, 5.0, dt);
        let near_end = t.left() < 4.6;
        // Everybody walks; the deer stops now and then and looks back.
        let waits = noise1(w.t * 0.13 + 7.0) > 0.35 && !near_end;
        let speed = if near_end { 0.0 } else { 74.0 };
        ease(&mut self.flow, self.side * speed, 1.0, dt);
        self.land.aside += self.flow / self.row * dt;
        let (land, row) = (&self.land, self.row);
        let ground = |x: f32| vec2(x, land.crest(STAGE, x) + row - land.hills[STAGE].low);
        self.us.who.gaze = Some(self.deer.head());
        self.us.step(w, dt, self.side * speed, self.flow, ground);

        match &mut self.leap {
            None => {
                let home = w.side(self.side) + 70.0 * noise1(w.t * 0.21);
                let want = if near_end { 0.0 } else if waits { 12.0 } else { speed * self.side + (home - self.deer.at.x) * 0.5 };
                ease(&mut self.deer.speed, want, 0.7, dt);
                self.deer.face = if waits && self.deer.speed.abs() < 20.0 { -self.side } else { self.side };
                self.deer.bow = lerp(self.deer.bow, if waits { 0.35 } else { 0.0 }, dt * 1.2);
                let x = self.deer.at.x + (self.deer.speed - self.flow) * dt;
                self.deer.at = ground(x);
                self.deer.slope = -(ground(x + 40.0 * self.side).y - ground(x - 40.0 * self.side).y) / 80.0;
                if near_end && t.audio.beat || t.left() < 3.4 {
                    self.leap = Some((0.0, vec2(self.side * 210.0, -560.0)));
                    self.land.shake(self.land.ground(STAGE, self.deer.at).0, self.row, 1.2);
                    let at = self.deer.at;
                    w.dust.burst(&mut w.rng, at, 50, 330.0, WARM);
                    self.us.who.pose = crate::tale::heavens::walker::Pose::Lift;
                }
            }
            Some((s, v)) => {
                *s += dt;
                // It does not come down again: with every moment the sky pulls more.
                v.y += (260.0 - 330.0 * *s) * dt;
                self.deer.at += *v * dt;
                self.deer.face = self.side;
                self.deer.leap = (*s * 0.42).clamp(0.02, 0.98);
                let k = lerp(1.65, 0.6, smoothstep(0.3, 2.6, *s));
                self.deer.s = k;
                let at = self.deer.at - vec2(0.0, 80.0 * k);
                for _ in 0..2 {
                    let v = vec2(w.rng.signed() * 30.0, 30.0);
                    let p = at + vec2(w.rng.signed() * 70.0, w.rng.signed() * 50.0) * k;
                    w.dust.star(&mut w.rng, p, v, WARM);
                }
                if *s > 1.8 && !self.gone {
                    self.gone = true;
                    w.meet(Spirit::Deer);
                }
            }
        }
        self.deer.step(w, dt);
        for (d, wait) in &mut self.herd {
            // A small herd far away grazes and walks a few steps.
            *wait -= dt;
            if *wait < -3.0 {
                *wait = w.rng.range(5.0, 16.0);
            }
            let walks = *wait < 0.0;
            d.speed = if walks { d.face * 16.0 } else { 0.0 };
            d.bow = lerp(d.bow, if walks { 0.0 } else { 0.95 }, dt);
            let r = self.land.hills[1].low * 1.25;
            let x = d.at.x + (d.speed - self.flow * r / self.row) * dt;
            let x = if x < -60.0 { w.w + 50.0 } else if x > w.w + 60.0 { -50.0 } else { x };
            d.at = vec2(x, self.land.crest(1, x) + r - self.land.hills[1].low);
            d.step(w, dt);
        }
        if t.audio.kick && self.leap.is_none() {
            let (x, _) = self.land.ground(STAGE, self.deer.at);
            self.land.shake(x, self.row, 0.22 + 0.5 * w.level);
        }
        w.dust.wind = vec2(-self.side * (40.0 + 130.0 * w.level) - self.flow * 0.4, 0.0);
        w.dust.whirl = 90.0;
        w.dust.weather(&mut w.rng, Dusty::Snow, w.w, 34.0 + 70.0 * w.level, dt, [0.96, 0.98, 1.0]);
        for tip in self.deer.tines() {
            if w.rng.rate(0.4 + 2.0 * w.level, dt) {
                w.dust.star(&mut w.rng, tip, vec2(0.0, -14.0), WARM);
            }
        }
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        self.land.sky(pen, w);
        aurora(pen, w, self.aurora, 330.0, self.side);
        spirits::signs(pen, w, self.land.tone.light, 0.9);
        let sky = self.leap.is_some_and(|l| l.0 > 0.7);
        if sky {
            pen.veil = 1.0 - smoothstep(1.6, 2.8, self.leap.map_or(0.0, |l| l.0));
            self.deer.draw(pen, w);
            pen.veil = 1.0;
        }
        let Self { land, us, deer, herd, .. } = self;
        land.draw(pen, w, |pen, i| {
            if i == 1 {
                herd.iter().for_each(|d| d.0.draw(pen, w));
            }
            if i == STAGE {
                w.dust.draw(pen, w, false);
                if !sky {
                    deer.draw(pen, w);
                }
                for (n, tip) in deer.tines().into_iter().enumerate().filter(|_| !sky) {
                    // Each tine carries a light, and each light one band.
                    let ear = w.band((n % 9) as f32 / 9.0);
                    pen.dot(tip, 1.9 + 2.2 * ear, [0.05, 0.07, 0.20]);
                    pen.dot(tip, 1.2 + 2.0 * ear, mix_rgb([0.95, 0.62, 0.25], WARM, ear));
                    if n % 3 == 0 {
                        pen.glint(tip, 1.0 + 1.6 * ear, 7.0, 0.2, Tint(WARM, 0.8 * ear));
                    }
                }
                us.draw(pen, w);
            }
        });
        w.dust.draw(pen, w, true);
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.deer.at
    }
}

/// Curtains of light over the hills: from left to right they show the music from deep to bright.
pub fn aurora(pen: &mut Pen, w: &World, k: f32, low: f32, side: f32) {
    let n = (w.w / 13.0) as usize;
    // Foot, height, colour and strength of every fold.
    let folds: Vec<(Vec2, f32, [f32; 3], f32)> = (0..=n)
        .map(|i| {
            let u = i as f32 / n as f32;
            let ear = w.band(if side > 0.0 { u } else { 1.0 - u });
            let fold = noise1(u * 5.0 + w.t * 0.10) + 0.5 * noise1(u * 13.0 - w.t * 0.16);
            let x = (u * 1.06 - 0.03) * w.w + 30.0 * noise1(u * 9.0 + w.t * 0.12);
            let high = (90.0 + 210.0 * ear) * (0.75 + 0.4 * noise1(u * 21.0 + w.t * 0.3));
            let ray = 0.75 + 0.25 * noise1(u * 150.0 + w.t * 0.9);
            let c = [0.25 + 0.5 * u, 0.95 - 0.45 * u, 0.70 + 0.25 * u];
            (vec2(x, low * (0.72 + 0.16 * fold)), high, c, (k * (0.10 + 0.42 * ear) * ray * (0.6 + 0.5 * fold)).clamp(0.0, 0.8))
        })
        .collect();
    for q in folds.windows(2) {
        // It begins sharply below and fades upwards.
        let steps = [(-0.05, 0.0), (0.02, 1.0), (0.30, 0.55), (0.62, 0.18), (1.0, 0.0)];
        for s in steps.windows(2) {
            let at = |f: &(Vec2, f32, [f32; 3], f32), t: f32| f.0 + vec2(0.10, -1.0) * f.1 * t;
            let points = [at(&q[0], s[0].0), at(&q[1], s[0].0), at(&q[1], s[1].0), at(&q[0], s[1].0)];
            pen.fill_with(&points, |p| {
                let i = points.iter().position(|o| *o == p).unwrap_or(0);
                let f = &q[usize::from(i == 1 || i == 2)];
                Tint(f.2, f.3 * s[usize::from(i > 1)].1)
            });
        }
    }
}
