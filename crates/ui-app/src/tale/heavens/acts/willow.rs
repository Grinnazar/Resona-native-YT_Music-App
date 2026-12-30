//! Under the willows. The wanderer rests on a bank, koi circle in the light of the lantern and jump
//! with the music, cranes part the curtain of leaves.

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, noise1, smoothstep, Rng};
use crate::tale::heavens::beasts::{self, Fish, Flyer, Swimmer};
use crate::tale::heavens::dust::Kind as Dusty;
use crate::tale::heavens::lake::{self, Lake, Push};
use crate::tale::heavens::party::Party;
use crate::tale::heavens::pen::{Pen, Tint};
use crate::tale::heavens::press::Plate;
use crate::tale::heavens::spirits::Spirit;
use crate::tale::heavens::walker::Pose;
use crate::tale::heavens::World;
use crate::tale::Tick;

const GOLD: [f32; 3] = [1.0, 0.93, 0.62];

struct Koi {
    fish: Swimmer,
    /// Where it swims to, and its way through the air.
    goal: Vec2,
    air: Option<Vec2>,
}

pub struct Willow {
    lake: Lake,
    us: Party,
    koi: Vec<Koi>,
    cranes: Vec<Flyer>,
    side: f32,
    /// Middle and half length of the bank.
    bank: [f32; 2],
    /// Who sits and stands there: what, how far aside, how high, which way.
    folk: Vec<(Plate, f32, f32, f32)>,
    flies: Vec<Vec2>,
    wait: f32,
    last: bool,
    seed: f32,
}

impl Willow {
    pub fn new(w: &mut World, _: &Tick) -> Self {
        let mut rng = Rng::new(w.rng.unit(), 0x3177);
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let tone = [lake::EMERALD, lake::AUTUMN, lake::MOON, lake::EMERALD][rng.below(4)];
        let line = 668.0;
        let mid = w.side(-side);
        let half = (w.w * 0.23).clamp(210.0, 420.0);
        let lake = Lake::new(&mut rng, tone, line, &[(mid + side * half * 0.20, 60.0), (w.side(side) + side * 40.0, 36.0)]);
        let us = Party::new(w, vec2(mid - side * (half + 60.0), line - 14.0), 1.15, side);
        let folk = vec![
            (Plate::Bench, -half * 0.62, 58.0, 1.4),
            (Plate::Folk(rng.below(2) as u8), -half * 0.55, 74.0, side),
            (Plate::Folk(2 + rng.below(3) as u8), -half * 0.36, 84.0, side),
            (Plate::Bike, -half * 0.12, 48.0, 1.0),
            (Plate::Folk(5 + rng.below(3) as u8), -half * 0.86, 84.0, side),
        ];
        let koi = (0..5)
            .map(|i| {
                let at = vec2(w.w * rng.range(0.1, 0.9), rng.range(760.0, 960.0));
                let mut fish = Swimmer::new(Fish::Koi, beasts::SEA, at, rng.range(1.5, 2.3), rng.unit() * 6.0);
                if i % 2 == 1 {
                    fish.patch = [0.98, 0.72, 0.20];
                }
                Koi { fish, goal: at, air: None }
            })
            .collect();
        w.dust.motes.clear();
        let flies = (0..26).map(|_| vec2(rng.unit() * w.w, rng.range(330.0, 720.0))).collect();
        Self { lake, us, koi, cranes: Vec::new(), side, bank: [mid, half], folk, flies, wait: 5.0, last: false, seed: rng.unit() }
    }

    fn splash(lake: &mut Lake, w: &mut World, at: Vec2, force: f32) {
        lake.ripple(at, force);
        let c = lake.tone.inks[6];
        w.dust.burst(&mut w.rng, at, (26.0 * force) as usize, 300.0 * force, c);
    }
}

impl Act for Willow {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.lake.step(w, dt);
        w.dust.wind = vec2(30.0 + 60.0 * w.level, 0.0);
        w.dust.whirl = 70.0;
        w.dust.pull = None;
        // The wanderer comes along the bank, sits down at its end and looks into the water.
        let end = self.bank[0] + self.side * self.bank[1] * 0.74;
        let left = (end - self.us.who.at.x) * self.side;
        let speed = 62.0 * smoothstep(0.0, 40.0, left);
        let line = self.lake.line - 14.0;
        self.us.who.pose = if left > 6.0 { Pose::Up } else if t.left() < 5.0 { Pose::Reach } else { Pose::Sit };
        let near = self.koi.iter().map(|k| k.fish.head()).min_by(|a, b| (*a - self.us.who.at).length().total_cmp(&(*b - self.us.who.at).length()));
        self.us.who.gaze = if left < 6.0 { near } else { None };
        self.us.step(w, dt, if speed > 6.0 { speed * self.side } else { 0.0 }, 0.0, |x| vec2(x, line));

        let lamp = self.us.who.lamp();
        self.lake.clear = [self.us.who.at.x, 190.0, 330.0];
        let jump = t.audio.drop > 0.0 || t.audio.kick && w.rng.chance(0.06 + 0.24 * w.level) || (t.to_peak().abs() < 0.05);
        let flying = self.koi.iter().filter(|k| k.air.is_some()).count();
        let pick = w.rng.below(self.koi.len());
        for (i, k) in self.koi.iter_mut().enumerate() {
            let head = k.fish.head();
            if let Some(mut v) = k.air {
                v.y += 620.0 * dt;
                k.air = Some(v);
                k.fish.angle = v.angle();
                k.fish.speed = v.length();
                k.fish.step(w, dt);
                if head.y > self.lake.line + 60.0 && v.y > 0.0 {
                    k.air = None;
                    k.fish.angle = if v.x > 0.0 { 0.5 } else { 2.6 };
                    Self::splash(&mut self.lake, w, head, 1.0);
                }
                continue;
            }
            if (k.goal - head).length() < 60.0 || w.rng.rate(0.15, dt) {
                // Around the light of the lantern, or anywhere.
                let about = if w.rng.chance(0.6) { vec2(lamp.x + self.side * 60.0, 800.0) } else { vec2(w.w * w.rng.unit(), 850.0) };
                k.goal = about + vec2(w.rng.signed() * 260.0, w.rng.signed() * 90.0);
                k.goal.y = k.goal.y.clamp(self.lake.line + 70.0, 960.0);
            }
            k.fish.steer(k.goal, 1.5, dt);
            let quick = 46.0 + 90.0 * w.level;
            ease(&mut k.fish.speed, quick, 0.6, dt);
            k.fish.step(w, dt);
            if jump && i == pick && flying < 2 && head.y > self.lake.line + 50.0 && head.x > 80.0 && head.x < w.w - 80.0 {
                let dir = if (head.x - lamp.x).abs() < 330.0 { (head.x - lamp.x).signum() } else if head.x < w.w * 0.5 { 1.0 } else { -1.0 };
                let up = (2.0 * 620.0 * (head.y - self.lake.line + 130.0 + 150.0 * w.rng.unit())).sqrt();
                k.air = Some(vec2(dir * w.rng.range(120.0, 230.0), -up));
                Self::splash(&mut self.lake, w, head, 0.8);
            }
        }
        if t.left() < 4.0 && !self.last {
            // The last one jumps so high that it stays up there.
            self.last = true;
            w.meet(Spirit::Koi);
        }

        self.wait -= dt;
        if self.wait < 0.0 && self.cranes.is_empty() {
            self.wait = w.rng.range(9.0, 15.0);
            let from = if w.rng.chance(0.5) { -1.0f32 } else { 1.0 };
            let y = w.rng.range(400.0, 540.0);
            for i in 0..2 + w.rng.below(2) {
                let i = i as f32;
                let mut c = Flyer::new(beasts::Skin { fill: [0.93, 0.95, 0.98], pale: [0.62, 0.70, 0.86], line: self.lake.tone.inks[5], lw: 1.3 }, vec2(w.w * (0.5 - from * 0.5) - from * (120.0 + 150.0 * i), y - 34.0 * i), 1.35 - 0.12 * i, false);
                c.v = vec2(from * 235.0, 0.0);
                self.cranes.push(c);
            }
        }
        let w_w = w.w;
        for (i, c) in self.cranes.iter_mut().enumerate() {
            c.v.y = 34.0 * noise1(w.t * 0.5 + i as f32 * 4.0);
            c.effort = 0.55 + 0.45 * noise1(w.t * 0.4 + i as f32 * 2.0).max(-0.8);
            c.step(w, dt);
        }
        self.cranes.retain(|c| c.v.x > 0.0 && c.at.x < w_w + 200.0 || c.v.x < 0.0 && c.at.x > -200.0);
        for i in 0..4 {
            self.lake.push[i] = match i {
                0 => Push { at: self.us.who.at - vec2(0.0, 60.0), reach: 95.0, force: 0.9 },
                _ => self.cranes.get(i - 1).map_or(Push::default(), |c| Push { at: c.at, reach: 110.0, force: 0.9 }),
            };
        }
        if t.audio.beat {
            // Drops from the leaves.
            let p = vec2(w.rng.unit() * w.w, w.rng.range(self.lake.line + 30.0, 960.0));
            self.lake.ripple(p, 0.35 + 0.4 * w.level);
        }
        for (i, f) in self.flies.iter_mut().enumerate() {
            let n = i as f32 * 3.7 + self.seed * 50.0;
            *f += vec2(noise1(w.t * 0.5 + n), noise1(w.t * 0.45 + n + 90.0)) * 46.0 * dt;
            f.x = f.x.rem_euclid(w.w);
            f.y = f.y.clamp(300.0, 740.0);
        }
        if w.rng.rate(1.2 + 5.0 * w.level, dt) {
            let p = vec2(w.rng.unit() * w.w, 300.0);
            let c = self.lake.tone.inks[usize::from(w.rng.chance(0.5))];
            w.dust.floor = 0.0;
            w.dust.add(crate::tale::heavens::dust::Mote { kind: Dusty::Leaf, p, v: vec2(0.0, 20.0), r: w.rng.range(1.6, 2.8), age: 0.0, life: 7.0, color: c, turn: w.rng.unit() * 6.0, front: true });
        }
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        self.lake.back(pen);
        let ink = self.lake.tone.inks[3];
        for c in &self.cranes {
            pen.mirror(self.lake.line, 0.82, 0.0, 0.55, ink);
            c.draw(pen, w);
            pen.dry();
            c.draw(pen, w);
        }
        // Koi below the surface: the water takes their colours.
        for k in self.koi.iter().filter(|k| k.air.is_none()) {
            pen.veil = 0.86;
            k.fish.draw(pen, w);
            pen.veil = 1.0;
        }
        let [mid, half] = self.bank;
        let far = w.side(self.side) + self.side * 40.0;
        self.lake.bank(pen, far - 78.0, far + 78.0);
        self.lake.bank(pen, mid - half, mid + half);
        for (plate, x, high, wide) in &self.folk {
            self.lake.stands(pen, *plate, mid + x * self.side, *high, *wide, self.lake.tone.inks[0]);
        }
        pen.mirror(self.lake.line, 0.82, 0.0, 0.40, ink);
        self.us.draw(pen, w);
        pen.dry();
        self.us.draw(pen, w);
        let lamp = self.us.who.lamp();
        pen.glow(vec2(lamp.x, self.lake.line + 70.0), 210.0 * (1.0 + 0.2 * w.audio.pulse), Tint(GOLD, 0.30));
        self.lake.water(pen);
        for k in self.koi.iter().filter(|k| k.air.is_some()) {
            let trail = k.fish.head();
            pen.glow(trail, 90.0, Tint(GOLD, 0.35));
            k.fish.draw(pen, w);
        }
        w.dust.draw(pen, w, false);
        self.lake.front(pen);
        for (i, f) in self.flies.iter().enumerate() {
            let ear = w.band(i as f32 / self.flies.len() as f32);
            let k = (0.25 + 0.75 * noise1(w.t * 0.9 + i as f32 * 5.0).max(0.0)) * (0.5 + 0.5 * ear);
            pen.glow(*f, 30.0, Tint(GOLD, 0.40 * k));
            pen.glint(*f, 1.4 + 1.6 * ear, 5.0, 0.4, Tint(GOLD, k));
        }
        w.dust.draw(pen, w, true);
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.us.who.lamp()
    }
}
