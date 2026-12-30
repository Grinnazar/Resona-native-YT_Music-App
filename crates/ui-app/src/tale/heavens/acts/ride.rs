//! Night ride on the star horse. Its hooves strike sparks, it leaps with the drums, and at the peak
//! it leaves the ground and gallops on along five shining lines that swing like the music.

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, hash, lerp, mix_rgb, noise1, smoothstep, Rng};
use crate::tale::heavens::beasts::{self, Runner};
use crate::tale::heavens::dust::{Kind as Dusty, Mote};
use crate::tale::heavens::guests::Meteor;
use crate::tale::heavens::hills::{self, Hills, Whirl};
use crate::tale::heavens::pen::{Pen, Tint};
use crate::tale::heavens::press::Plate;
use crate::tale::heavens::spirits::{self, Spirit};
use crate::tale::heavens::walker::{Pose, Walker};
use crate::tale::heavens::World;
use crate::tale::Tick;

const STAGE: usize = 3;
const GOLD: [f32; 3] = [1.0, 0.86, 0.55];

pub struct Ride {
    land: Hills,
    horse: Runner,
    who: Walker,
    side: f32,
    row: f32,
    /// Height above the ground, speed upwards, and how long the leap takes.
    air: Option<[f32; 4]>,
    /// 0 on the ground, 1 high in the sky.
    rise: f32,
    up: bool,
    trail: Vec<(Vec2, f32)>,
    comets: Vec<Meteor>,
    speed: f32,
}

impl Ride {
    pub fn new(w: &mut World, _: &Tick) -> Self {
        let mut rng = Rng::new(w.rng.unit(), 0x41DE);
        let tone = [hills::MIDNIGHT, hills::VERMILION, hills::EMBER, hills::MIDNIGHT][rng.below(4)];
        let mut land = Hills::new(&mut rng, w.w, tone, 5, 390.0, 910.0);
        land.plant(&mut rng, 0.8, if tone.share > 0.7 { 0.9 } else { 0.15 });
        land.lit = 0.5;
        for _ in 0..4 {
            let i = 1 + rng.below(3);
            let r = land.hills[i].low * 1.3;
            land.whirls.push(Whirl { hill: i, x: land.aside + rng.range(0.0, 6.0) * w.w / r, z: land.depth(r), size: rng.range(0.6, 1.3), spin: 0.0 });
        }
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let row = land.hills[STAGE].low * 1.35;
        let x = w.w * 0.5 - side * w.w * 0.16;
        let at = vec2(x, land.crest(STAGE, x) + row - land.hills[STAGE].low);
        let horse = Runner::new(beasts::HORSE, beasts::NIGHT, at - vec2(side * w.w * 0.5, 0.0), 1.45, side);
        let mut who = Walker::new(at, 1.15, side, w.dress);
        who.pose = Pose::Ride;
        who.floor = Some(3000.0);
        w.dust.motes.clear();
        Self { land, horse, who, side, row, air: None, rise: 0.0, up: false, trail: Vec::new(), comets: Vec::new(), speed: 560.0 }
    }

    /// The five lines under the hooves; `n` counts from the middle.
    fn staff(&self, w: &World, x: f32, n: f32) -> f32 {
        let u = (x / w.w).clamp(0.0, 1.0);
        let i = (u * (w.audio.wave.len() - 1) as f32) as usize;
        let swing = noise1(x * 0.0022 + self.side * w.t * 0.9) * 46.0 + noise1(x * 0.006 + self.side * w.t * 1.7) * 12.0;
        620.0 + swing + n * 15.0 + w.audio.wave[i] * 10.0 * w.level
    }
}

impl Act for Ride {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.land.step(dt);
        ease(&mut self.speed, 480.0 + 330.0 * w.level, 0.8, dt);
        self.land.aside += self.side * self.speed / self.row * dt;
        for q in &mut self.land.whirls {
            // Whirls that are behind us come again in front.
            let far = (q.x - self.land.aside) * self.side;
            if far * 60.0 < -w.w * 1.2 {
                q.x += self.side * (w.w * 2.6 / 90.0) * (0.8 + 0.5 * w.rng.unit());
            }
        }
        if !self.up && (t.to_peak() < 0.3 || t.left() < t.chapter().len() * 0.42) && (t.audio.beat || t.to_peak() < -0.5) {
            self.up = true;
            let (x, r) = (self.land.ground(STAGE, self.horse.at).0, self.row);
            self.land.shake(x, r, 1.4);
            let at = self.horse.at;
            w.dust.burst(&mut w.rng, at, 80, 480.0, GOLD);
            w.dust.ring(at, 700.0, 1.4, GOLD);
        }
        ease(&mut self.rise, f32::from(u8::from(self.up)), 1.7, dt);

        let x = self.horse.at.x + ((w.w * 0.5 - self.side * w.w * (0.13 + 0.05 * noise1(w.t * 0.3))) - self.horse.at.x) * dt * 1.1;
        let soil = |x: f32| self.land.crest(STAGE, x) + self.row - self.land.hills[STAGE].low;
        let sky = |x: f32| self.staff(w, x, 0.0);
        let ground = |x: f32| lerp(soil(x) + self.rise * 520.0, sky(x), smoothstep(0.15, 0.7, self.rise));
        let floor = ground(x);
        let slope = -(ground(x + 60.0 * self.side) - ground(x - 60.0 * self.side)) / 120.0;
        let was = self.air;
        if let Some([h, v, age, long]) = &mut self.air {
            *v -= 1000.0 * dt;
            *h += *v * dt;
            *age += dt;
            self.horse.leap = (*age / *long).clamp(0.02, 0.98);
            if *h <= 0.0 {
                self.air = None;
                self.horse.leap = 0.0;
            }
        } else if t.audio.kick && w.rng.chance(0.22 + 0.3 * w.level) || t.audio.drop > 0.0 {
            let v = 330.0 + 170.0 * w.rng.unit();
            self.air = Some([0.1, v, 0.0, 2.0 * v / 1000.0]);
        }
        let high = self.air.map_or(0.0, |a| a[0].max(0.0));
        self.horse.at = vec2(x, floor - high);
        self.horse.speed = self.speed * self.side;
        let tip = self.air.map_or(slope, |a| slope + a[1] * 0.0007);
        ease(&mut self.horse.slope, tip.clamp(-0.45, 0.45), 0.09, dt);
        self.horse.step(w, dt);
        if was.is_some() && self.air.is_none() {
            // Lands on all fours.
            if self.rise < 0.3 {
                let (x, _) = self.land.ground(STAGE, self.horse.at);
                self.land.shake(x, self.row, 0.8);
            }
            let at = self.horse.at;
            w.dust.burst(&mut w.rng, at, 26, 300.0, GOLD);
        }
        let (seat, _) = self.horse.saddle();
        self.who.at = seat;
        self.who.face = self.side;
        self.who.wind = -self.side * self.speed * 0.8;
        self.who.pose = if self.up && self.rise < 0.6 { Pose::Cheer } else { Pose::Ride };
        if self.who.pose == Pose::Cheer {
            self.who.at = seat - vec2(0.0, -33.0 * self.who.s);
        }
        self.who.step(w, dt);
        // Sparks from the hooves, dust behind them.
        if self.air.is_none() && w.rng.rate(26.0, dt) {
            let p = self.horse.at + vec2(w.rng.signed() * 60.0, -2.0);
            let back = vec2(-self.side * w.rng.range(120.0, 420.0), -w.rng.range(30.0, 210.0));
            let kind = if self.rise < 0.3 && w.rng.chance(0.5) { Dusty::Grain } else { Dusty::Spark };
            let color = if kind == Dusty::Grain { self.land.tone.ink[0] } else { GOLD };
            w.dust.add(Mote { kind, p, v: back, r: w.rng.range(0.8, 2.2), age: 0.0, life: w.rng.range(0.4, 1.0), color, turn: 0.0, front: w.rng.chance(0.5) });
        }
        // A ribbon of light stays behind in the air.
        let from = self.who.lamp();
        self.trail.insert(0, (from, 0.0));
        for p in &mut self.trail {
            p.0.x -= self.side * self.speed * dt;
            p.1 += dt;
        }
        self.trail.retain(|p| p.1 < 1.5);
        if t.audio.beat && self.comets.len() < 6 {
            let v = vec2(-self.side * w.rng.range(500.0, 900.0), w.rng.range(60.0, 220.0));
            let p = vec2(if self.side > 0.0 { w.w + 160.0 } else { -160.0 }, w.rng.range(-40.0, 260.0));
            self.comets.push(Meteor { p, v, r: w.rng.range(1.4, 3.6), floor: 9e3, hill: 0, color: GOLD });
        }
        for c in &mut self.comets {
            c.p += c.v * dt;
        }
        let wide = w.w;
        self.comets.retain(|c| c.p.x > -400.0 && c.p.x < wide + 400.0);
        if t.left() < 3.5 {
            w.meet(Spirit::Horse);
        }
        w.dust.wind = vec2(-self.side * self.speed * 0.5, 0.0);
        w.dust.whirl = 40.0;
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        self.land.sunk = self.rise * 560.0;
        self.land.sky(pen, w);
        let c = self.land.tone.light;
        spirits::signs(pen, w, c, 0.9);
        self.comets.iter().for_each(|c| c.draw(pen, w));
        // The land sinks away when they rise.
        let eye = pen.eye;
        pen.eye.at.y -= self.land.sunk;
        if self.rise < 0.97 {
            self.land.draw(pen, w, |_, _| {});
        }
        pen.eye = eye;
        let k = smoothstep(0.10, 0.75, self.rise);
        if k > 0.0 {
            for n in -2..=2 {
                let line: Vec<Vec2> = (0..=56).map(|i| { let x = w.w * i as f32 / 56.0; vec2(x, self.staff(w, x, n as f32)) }).collect();
                for p in line.windows(2) {
                    let u = p[0].x / w.w;
                    let ear = w.band(u);
                    pen.beam(p[0], 1.0 + 1.6 * ear, p[1], 1.0 + 1.6 * ear, Tint(c, k * (0.35 + 0.6 * ear)));
                }
            }
            // Notes on the lines pass by.
            for i in 0..9 {
                let gap = w.w / 7.0;
                let x = (i as f32 * gap - self.side * self.land.aside * self.row * self.side).rem_euclid(9.0 * gap) - gap;
                let n = (noise1(i as f32 * 3.7) * 2.6).round();
                let p = vec2(x, self.staff(w, x, n));
                let ear = w.band(i as f32 / 9.0);
                pen.line(p + vec2(8.0, 0.0), 1.2, p + vec2(8.0, -52.0), 1.2, Tint(c, k));
                pen.line(p - vec2(5.0, -2.0), 6.0 + 2.0 * ear, p + vec2(4.0, -2.0), 6.0 + 2.0 * ear, Tint(c, k));
                pen.glow(p, 46.0 * (0.4 + ear), Tint(c, 0.6 * k));
            }
        }
        for (i, p) in self.trail.windows(2).enumerate() {
            let k = 1.0 - p[0].1 / 1.5;
            let wave = vec2(0.0, 6.0 * noise1(w.t * 3.0 - i as f32 * 0.12) * (1.0 - k));
            for (j, c) in [GOLD, [0.98, 0.46, 0.42], [0.42, 0.55, 1.0]].into_iter().enumerate() {
                let off = vec2(0.0, (j as f32 - 1.0) * 7.0) + wave;
                pen.beam(p[0].0 + off, 2.6 * k, p[1].0 + off, 2.6 * k, Tint(c, 0.55 * k));
            }
        }
        self.clouds(pen, w, 0);
        w.dust.draw(pen, w, false);
        self.horse.draw(pen, w);
        self.who.draw(pen, w);
        self.clouds(pen, w, 1);
        w.dust.draw(pen, w, true);
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.horse.at - vec2(0.0, 90.0)
    }
}

impl Ride {
    /// A sea of clouds under the hooves, in layers that pass at their own speed.
    fn clouds(&self, pen: &mut Pen, w: &World, front: i32) {
        let k = smoothstep(0.35, 1.0, self.rise);
        if k <= 0.0 {
            return;
        }
        let t = &self.land.tone;
        for layer in (front * 2)..(2 + front) {
            let near = layer as f32 / 2.0;
            for i in 0..9 {
                let n = layer * 100 + i;
                let h = |k: i32| hash(n * 71 + k + (self.land.seed * 6e3) as i32);
                let size = lerp(120.0, 300.0, near) * (0.75 + 0.5 * h(1));
                let span = w.w + size * 4.4;
                let x = (h(2) * span + i as f32 * span / 9.0 - self.land.aside * self.row * lerp(0.16, 0.95, near)).rem_euclid(span) - size * 2.2;
                let y = lerp(840.0, 1075.0, near) + 40.0 * h(3) + (1.0 - k) * 420.0 + 7.0 * noise1(w.t * 0.4 + n as f32);
                let ear = w.band(h(4));
                let far = 1.0 - near;
                let lit = mix_rgb(mix_rgb(t.light, t.haze, 0.25 + 0.5 * far), [1.0; 3], 0.25 * ear);
                let dark = mix_rgb(t.sky[1], t.sky[0], 0.25 + 0.4 * near);
                pen.print(Plate::Cloud((h(5) * 8.0) as u8), vec2(x, y), vec2(0.0, -size * (1.0 + 0.10 * ear)), if h(6) < 0.5 { -1.45 } else { 1.45 }, [lit, dark, dark], 0.40 + 0.16 * ear, 1.0);
            }
        }
    }
}
