//! A black sun drinks the light of the sky. Behind the hills the hunter rises, a giant made of stars.
//! The wanderer lends the star as the tip of an arrow; the bow is drawn while the music climbs, and
//! at the peak the arrow flies.

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, mix_rgb, noise1, smoothstep, Rng};
use crate::tale::heavens::beasts;
use crate::tale::heavens::dust::{Kind as Dusty, Mote};
use crate::tale::heavens::guests::Meteor;
use crate::tale::heavens::hills::{self, Hills, Tone, Whirl};
use crate::tale::heavens::party::Party;
use crate::tale::heavens::pen::{Pen, Tint};
use crate::tale::heavens::spirits::{self, Spirit};
use crate::tale::heavens::titan::Titan;
use crate::tale::heavens::walker::Pose;
use crate::tale::heavens::World;
use crate::tale::Tick;

const STAGE: usize = 3;
const GOLD: [f32; 3] = [1.0, 0.88, 0.58];
/// Seconds before the peak in which the star flies up to the arrow, and how long it flies.
const LEND: f32 = 5.2;
const FLIGHT: f32 = 1.3;

struct Splinter {
    p: Vec2,
    v: Vec2,
    half: f32,
    turn: f32,
    spin: f32,
    look: f32,
}

pub struct Hunter {
    land: Hills,
    tones: [Tone; 2],
    us: Party,
    side: f32,
    row: f32,
    titan: Titan,
    foot: f32,
    /// The black sun: place, size, and if it is still there.
    sun: Vec2,
    dark: f32,
    /// Where the star is while nobody holds it.
    star: Option<Vec2>,
    from: Vec2,
    lent: f32,
    /// Seconds since the shot.
    shot: Option<f32>,
    hit: bool,
    splinters: Vec<Splinter>,
    rain: Vec<Meteor>,
    light: f32,
    back: f32,
}

impl Hunter {
    pub fn new(w: &mut World, t: &Tick) -> Self {
        let mut rng = Rng::new(w.rng.unit(), 0x0A10);
        let tones = if rng.chance(0.5) { [hills::EMBER, hills::VERMILION] } else { [Tone { sky: [[0.02, 0.02, 0.05], [0.13, 0.07, 0.22]], ..hills::MIDNIGHT }, hills::SNOW] };
        let mut land = Hills::new(&mut rng, w.w, tones[0], 5, 430.0, 915.0);
        land.plant(&mut rng, 0.8, 0.3);
        land.whirls.push(Whirl { hill: 2, x: land.aside + rng.signed() * 2.0, z: land.depth(land.hills[2].low * 1.3), size: 0.9, spin: 0.0 });
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let row = land.hills[STAGE].low * 1.35;
        let x = w.w * 0.5 - side * w.w * 0.05;
        let at = vec2(x, land.crest(STAGE, x) + row - land.hills[STAGE].low);
        let us = Party::new(w, at, 1.3, side);
        // The giant stands on one side and aims at the other.
        let titan = Titan::new(beasts::NIGHT, vec2(Self::place(w, side), 1180.0), 1.62, side);
        let sun = vec2(w.side(side) + side * 60.0, 205.0);
        w.dust.motes.clear();
        w.dust.floor = 0.0;
        let over = t.to_peak() < -1.0;
        let mut me = Self {
            land,
            tones,
            us,
            side,
            row,
            titan,
            foot: 1180.0,
            sun,
            dark: 0.3,
            star: None,
            from: Vec2::ZERO,
            lent: 0.0,
            shot: over.then_some(20.0),
            hit: over,
            splinters: Vec::new(),
            rain: Vec::new(),
            light: f32::from(u8::from(over)),
            back: f32::from(u8::from(over)),
        };
        if over {
            me.dark = 0.0;
            me.titan.arrow = false;
        }
        me
    }

    /// Where the giant stands. In a narrow window it may stand behind the cover, but not outside.
    fn place(w: &World, side: f32) -> f32 {
        (w.side(-side) - side * 20.0).clamp(140.0_f32.min(w.w * 0.5), (w.w - 140.0).max(w.w * 0.5))
    }

    fn radius(&self) -> f32 {
        122.0 * self.dark
    }
}

impl Act for Hunter {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.land.step(dt);
        let left = t.to_peak();
        self.land.tone = self.tones[0].mix(&self.tones[1], 0.85 * self.light);
        self.land.lit = 0.3 + 0.7 * self.light;
        self.land.sun = [self.sun.x, self.sun.y, lerp(self.radius().max(8.0), 20.0, self.light), lerp(0.30, 1.0, self.light)];

        // The giant comes up with heavy steps and goes at the end.
        let leaves = self.shot.is_some_and(|s| s > 5.5);
        let goal = if leaves { 1260.0 } else { 530.0 };
        let was = self.foot;
        ease(&mut self.foot, goal, if leaves { 2.2 } else { 1.25 }, dt);
        if (was - self.foot) / dt > 60.0 && t.audio.kick || t.audio.kick && self.shot.is_none() {
            let (x, r) = self.land.ground(1, vec2(self.titan.at.x, 520.0));
            self.land.shake(x, r, 0.5 + 0.6 * w.level);
        }
        self.titan.at = vec2(Self::place(w, self.side), self.foot + 5.0 * noise1(w.t * 0.5));
        let shoulder = self.titan.at - vec2(0.0, 128.0 * self.titan.s);
        let d = self.sun - shoulder;
        let aim = (-d.y).atan2(d.x * self.side);
        self.titan.aim += ((if self.shot.is_some_and(|s| s > 1.6) { 0.1 } else { aim }) - self.titan.aim) * dt * 2.0;

        match self.shot {
            None => {
                ease(&mut self.dark, smoothstep(14.0, 0.0, left) * 0.65 + 0.35 + 0.05 * w.audio.pulse, 0.5, dt);
                self.titan.want_ready = if left < LEND + 1.6 { 1.0 } else { 0.0 };
                self.us.who.gaze = Some(self.titan.head());
                self.titan.arrow = self.lent >= 1.0;
                if left < LEND {
                    if self.lent == 0.0 {
                        self.from = self.us.who.lamp();
                        w.dust.burst(&mut w.rng, self.from, 30, 260.0, GOLD);
                    }
                    self.lent = (self.lent + dt / FLIGHT).min(1.0);
                    let tip = self.titan.tip().0;
                    let k = smoothstep(0.0, 1.0, self.lent);
                    let bow = vec2(-self.side * 120.0, -170.0) * (k * std::f32::consts::PI).sin();
                    let p = self.from + (tip - self.from) * k + bow;
                    self.star = (self.lent < 1.0).then_some(p);
                    self.us.who.star = 0.0;
                    if self.lent < 1.0 {
                        w.dust.star(&mut w.rng, p, Vec2::ZERO, GOLD);
                    }
                }
                self.us.who.pose = if left < LEND + 1.4 { Pose::Lift } else { Pose::Up };
                // The bow trembles more, the longer it is held.
                let pull = smoothstep(LEND - FLIGHT, 0.6, left);
                self.titan.draw = pull + 0.012 * pull * (w.t * 47.0).sin();
                if left <= 0.0 && (t.audio.beat || t.audio.kick || left < -0.35) {
                    let (tip, _) = self.titan.tip();
                    self.from = tip;
                    self.star = Some(tip);
                    self.titan.loose();
                    self.lent = 1.0;
                    self.us.who.star = 0.0;
                    self.shot = Some(0.0);
                    let (x, r) = self.land.ground(1, vec2(self.titan.at.x, 520.0));
                    self.land.shake(x, r, 1.4);
                }
            }
            Some(s) => {
                let s = s + dt;
                self.shot = Some(s);
                let fly = 0.42;
                if s < fly {
                    let old = self.star.unwrap_or(self.from);
                    let p = self.from + (self.sun - self.from) * (s / fly);
                    for i in 0..8 {
                        let q = old + (p - old) * (i as f32 / 8.0);
                        let v = vec2(w.rng.signed(), w.rng.signed()) * 60.0;
                        w.dust.add(Mote { kind: Dusty::Spark, p: q, v, r: w.rng.range(1.0, 2.6), age: 0.0, life: w.rng.range(0.4, 1.2), color: GOLD, turn: 0.0, front: false });
                    }
                    self.star = Some(p);
                } else if !self.hit {
                    self.hit = true;
                    self.burst(w);
                } else {
                    self.after(w, s, dt);
                }
            }
        }
        self.titan.step(w, dt);
        for p in &mut self.splinters {
            p.v.y += 210.0 * dt;
            p.v *= 1.0 - 0.25 * dt;
            p.p += p.v * dt;
            p.turn += p.spin * dt;
        }
        self.splinters.retain(|p| p.p.y < 1100.0);

        let (land, row) = (&self.land, self.row);
        let ground = |x: f32| vec2(x, land.crest(STAGE, x) + row - land.hills[STAGE].low);
        self.us.who.wind = -self.side * 90.0;
        self.us.step(w, dt, 0.0, 0.0, ground);
        if self.hit {
            w.dust.pull = None;
            w.dust.wind = vec2(20.0, 0.0);
        } else {
            // Light runs out of the land into the black sun.
            w.dust.pull = Some((self.sun, 260.0 * self.dark));
            w.dust.edge = self.radius() * 0.95;
            w.dust.wind = Vec2::ZERO;
            if w.rng.rate(30.0 + 60.0 * w.level, dt) {
                let p = vec2(w.rng.unit() * w.w, w.rng.range(380.0, 940.0));
                let v = vec2(w.rng.signed() * 20.0, -50.0);
                let c = mix_rgb(GOLD, self.land.tone.ink[0], w.rng.unit());
                w.dust.star(&mut w.rng, p, v, c);
            }
        }
        w.dust.whirl = 40.0;
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        self.land.sky(pen, w);
        spirits::signs(pen, w, self.land.tone.light, 0.35 + 0.55 * self.light);
        if self.dark > 0.01 {
            self.eclipse(pen, w);
        }
        self.rain.iter().for_each(|m| m.draw(pen, w));
        self.land.hill(pen, 0);
        self.land.trees(pen, w, 0);
        // In the end the giant goes down behind the hills, and only its stars remain.
        if self.foot < 1200.0 {
            self.titan.draw(pen, w);
        }
        let Self { land, us, .. } = self;
        for i in 1..land.hills.len() {
            land.hill(pen, i);
            land.trees(pen, w, i);
            if i == STAGE {
                w.dust.draw(pen, w, false);
                us.draw(pen, w);
            }
        }
        for p in &self.splinters {
            let d = Vec2::angled(p.turn) * p.half * 1.5;
            pen.shard(p.p - d, p.p + d, p.half, p.look, p.turn, [0.85, 0.80, 1.0]);
        }
        if let Some(p) = self.star {
            let beat = 1.0 + 0.35 * w.audio.pulse;
            pen.glow(p, 150.0 * beat, Tint(GOLD, 0.65));
            pen.glint(p, 6.0 * beat, 14.0, 0.0, [1.0, 0.95, 0.8]);
        }
        w.dust.draw(pen, w, true);
        if let Some(s) = self.shot {
            // The flash itself, gone in a moment.
            let k = smoothstep(0.42, 0.46, s) * (-(s - 0.42).max(0.0) * 2.6).exp();
            if k > 0.01 && s < 6.0 {
                pen.glow(self.sun, w.w * 0.95, Tint([1.0, 0.94, 0.82], 0.95 * k));
                pen.glint(self.sun, 60.0 * k, 15.0, 0.4, Tint([1.0, 0.97, 0.9], k));
            }
        }
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.sun
    }
}

impl Hunter {
    fn burst(&mut self, w: &mut World) {
        let at = self.sun;
        let r = self.radius();
        self.dark = 0.0;
        self.star = None;
        w.dust.burst(&mut w.rng, at, 260, 980.0, GOLD);
        w.dust.ring(at, 1500.0, 2.4, GOLD);
        w.dust.ring(at, 900.0, 2.0, [0.8, 0.85, 1.0]);
        for _ in 0..46 {
            let a = w.rng.unit() * std::f32::consts::TAU;
            let d = Vec2::angled(a);
            let k = w.rng.unit().sqrt();
            self.splinters.push(Splinter { p: at + d * r * k, v: d * w.rng.range(120.0, 620.0) - vec2(0.0, 90.0), half: w.rng.range(5.0, 24.0), turn: a, spin: w.rng.signed() * 5.0, look: w.rng.unit() });
        }
        for i in 1..5 {
            let x = w.w * w.rng.unit();
            let i = i.min(3);
            let (x, r) = self.land.ground(i, vec2(x, self.land.crest(i, x) + 20.0));
            self.land.shake(x, r, 1.6);
        }
    }

    fn after(&mut self, w: &mut World, s: f32, dt: f32) {
        ease(&mut self.light, 1.0, 1.5, dt);
        self.titan.want_ready = 0.0;
        self.us.who.pose = if s < 3.4 { Pose::Cheer } else { Pose::Lift };
        self.us.who.gaze = self.star.or(Some(self.sun));
        // It rains stars, and one of them finds its way back into the lantern.
        if s < 9.0 && w.rng.rate(5.0 + 8.0 * w.level, dt) {
            let v = vec2(w.rng.signed() * 260.0, w.rng.range(220.0, 420.0));
            let p = vec2(w.w * w.rng.unit(), -60.0);
            self.rain.push(Meteor { p, v, r: w.rng.range(1.2, 3.4), floor: 0.0, hill: 0, color: GOLD });
        }
        for m in &mut self.rain {
            m.p += m.v * dt;
        }
        self.rain.retain(|m| m.p.y < 700.0);
        if self.back < 1.0 {
            self.back = (self.back + dt / 3.6).min(1.0);
            let k = smoothstep(0.0, 1.0, self.back);
            let lamp = self.us.who.lamp();
            let swing = vec2((self.back * 9.0).sin() * 90.0 * (1.0 - k), 0.0);
            let p = self.sun + (lamp - self.sun) * k + swing;
            self.star = Some(p);
            if w.rng.rate(40.0, dt) {
                w.dust.star(&mut w.rng, p, vec2(0.0, 10.0), GOLD);
            }
            if self.back >= 1.0 {
                self.star = None;
                self.us.who.star = 1.0;
                w.dust.burst(&mut w.rng, lamp, 40, 260.0, GOLD);
            }
        }
        if s > 5.8 {
            w.meet(Spirit::Hunter);
        }
        if w.rng.rate(12.0, dt) {
            let p = vec2(w.rng.unit() * w.w, w.rng.range(60.0, 700.0));
            w.dust.star(&mut w.rng, p, vec2(0.0, 18.0), GOLD);
        }
    }

    /// The black sun with its corona: every ray is one band.
    fn eclipse(&self, pen: &mut Pen, w: &World) {
        let r = self.radius();
        let c = self.land.tone.light;
        pen.glow(self.sun, r * 3.4, Tint(c, 0.45));
        let n = 96;
        for i in 0..n {
            let u = i as f32 / n as f32;
            let a = u * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2 + 0.05 * w.t;
            let ear = w.band((u * 2.0 - 1.0).abs());
            let d = Vec2::angled(a);
            let bent = Vec2::angled(a + 0.10 * noise1(u * 20.0 + w.t * 0.7));
            let long = r * (0.10 + 0.95 * ear + 0.10 * noise1(u * 31.0 + w.t));
            pen.beam(self.sun + d * r * 0.98, 2.0, self.sun + bent * (r + long.max(2.0)), 0.3, Tint(c, 0.55 + 0.4 * ear));
        }
        pen.dot(self.sun, r, [0.01, 0.005, 0.02]);
        pen.halo(self.sun, r, 1.0, 1.3 + 1.5 * w.audio.pulse, Tint([1.0, 0.95, 0.85], 0.9));
        // Lines like those of an engraving let it look round.
        for i in 1..7 {
            let y = i as f32 / 7.0;
            pen.ring(self.sun, r * (1.0 - 0.13 * i as f32), 1.0, 0.7, 0.45 + 0.05 * i as f32, Tint(mix_rgb(c, [0.2, 0.1, 0.3], 0.5), 0.35 * (1.0 - y)));
        }
    }
}
