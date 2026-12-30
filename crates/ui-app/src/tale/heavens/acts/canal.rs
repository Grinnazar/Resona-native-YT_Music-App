//! Along the canal in the evening. The wanderer rows a boat, balloons rise behind the wood, and a
//! whale swims between the clouds and blows stars on the beat.

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, mix_rgb, noise1, Rng, Spring};
use crate::tale::heavens::beasts::{self, Fish, Flyer, Runner, Swimmer};
use crate::tale::heavens::canal::{self, Canal as Land};
use crate::tale::heavens::guests;
use crate::tale::heavens::pen::{bend, Pen, Tint};
use crate::tale::heavens::spirits::{self, Spirit};
use crate::tale::heavens::walker::{Pose, Walker};
use crate::tale::heavens::World;
use crate::tale::Tick;

const GOLD: [f32; 3] = [1.0, 0.90, 0.66];
/// Size of the boat and of those who sit in it.
const SIZE: f32 = 0.82;

pub struct Canal {
    land: Land,
    whale: Swimmer,
    goal: Vec2,
    dive: f32,
    who: Walker,
    fox: Runner,
    bob: Spring,
    stroke: f32,
    /// Balloons: place, size, colours.
    balloons: Vec<(Vec2, f32, usize)>,
    cranes: Vec<Flyer>,
    wait: f32,
}

impl Canal {
    pub fn new(w: &mut World, _: &Tick) -> Self {
        let mut rng = Rng::new(w.rng.unit(), 0xCA7A);
        let tone = [canal::SUNSET, canal::DAWN, canal::DUSK][rng.below(3)];
        let land = Land::new(&mut rng, w.w, tone);
        let mut whale = Swimmer::new(Fish::Whale, beasts::NIGHT, vec2(-120.0, 330.0), 0.75, -0.1);
        whale.speed = 90.0;
        let boat = vec2(land.eye.x + 8.0, 876.0);
        let mut who = Walker::new(boat, 1.25 * SIZE, 1.0, w.dress);
        who.floor = Some(2000.0);
        let mut fox = Runner::new(beasts::FOX, beasts::ROSE, boat, 1.15 * SIZE, 1.0);
        fox.sit = 1.0;
        let balloons = (0..3).map(|i| (vec2(land.eye.x + rng.range(-0.25, 0.35) * w.w, rng.range(330.0, 560.0)), 0.35 + 0.28 * i as f32, rng.below(3))).collect();
        w.dust.motes.clear();
        Self { land, whale, goal: vec2(w.w * 0.4, 260.0), dive: 0.0, who, fox, bob: Spring::default(), stroke: 0.0, balloons, cranes: Vec::new(), wait: 3.0 }
    }

    /// Middle of the boat.
    fn boat(&self) -> Vec2 {
        vec2(self.land.eye.x + 8.0, 876.0 + self.bob.x)
    }
}

impl Act for Canal {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.land.step(w, dt);
        // The boat dips with every pull of the oar and with the bass.
        self.stroke += dt * (0.9 + 0.5 * w.level);
        if t.audio.kick {
            self.bob.v += 26.0 + 40.0 * w.level;
        }
        self.bob.step(2.0 * noise1(w.t * 0.8), 0.9, 0.35, dt);
        let tilt = 0.02 * (self.stroke * 2.0).sin() + self.bob.v * 0.0004;
        let mid = self.boat();
        let at = |x: f32, y: f32| mid + vec2(x * tilt.cos() - y * tilt.sin(), x * tilt.sin() + y * tilt.cos()) * SIZE;
        self.who.at = at(-118.0, -14.0);
        self.who.pose = if t.to_peak().abs() < 2.0 { Pose::Lift } else { Pose::Up };
        self.who.gaze = Some(self.whale.head());
        self.who.wind = -70.0;
        self.who.step(w, dt);
        self.fox.at = at(96.0, -6.0);
        self.fox.gaze = Some(self.whale.head());
        self.fox.wind = -60.0;
        self.fox.step(w, dt);

        // The whale: long bows between the clouds, then a leap over the whole sky.
        let head = self.whale.head();
        let leap = t.to_peak() < 1.5 && t.left() > 3.0 && self.dive < 1.0;
        if leap {
            self.dive = (self.dive + dt / 6.0).min(1.0);
            let k = self.dive;
            self.goal = if k < 0.30 { vec2(w.w * 0.22, 60.0) } else { vec2(w.w * lerp(0.35, 0.62, k), lerp(120.0, 330.0, k * k)) };
        } else if (self.goal - head).length() < 130.0 || w.rng.rate(0.06, dt) {
            self.goal = vec2(w.w * w.rng.range(0.06, 0.62), w.rng.range(120.0, 390.0));
        }
        // Never below the horizon: there it would swim over the houses.
        let deep = (head.y - 380.0).max(0.0) * 0.02;
        if deep > 0.0 && self.goal.y > 250.0 {
            self.goal.y = 180.0;
        }
        self.whale.steer(self.goal, if leap { 1.0 } else { 0.42 } + deep, dt);
        let quick = if leap { 210.0 } else { 74.0 + 70.0 * w.level };
        ease(&mut self.whale.speed, quick, 0.8, dt);
        ease(&mut self.whale.s, 1.15, 6.0, dt);
        self.whale.step(w, dt);
        let hole = self.whale.blowhole();
        if t.audio.kick {
            for _ in 0..(10.0 + 26.0 * w.level) as usize {
                let v = vec2(w.rng.signed() * 70.0, -w.rng.range(120.0, 330.0));
                w.dust.add(crate::tale::heavens::dust::Mote { kind: crate::tale::heavens::dust::Kind::Spark, p: hole, v, r: w.rng.range(0.8, 2.0), age: 0.0, life: w.rng.range(0.7, 1.7), color: GOLD, turn: 0.0, front: false });
            }
        }
        if w.rng.rate(9.0, dt) {
            let p = self.whale.p[w.rng.below(self.whale.p.len())] + vec2(w.rng.signed(), w.rng.signed()) * 60.0;
            w.dust.star(&mut w.rng, p, vec2(0.0, 5.0), GOLD);
        }
        if t.left() < 4.0 {
            w.meet(Spirit::Whale);
        }
        for (i, b) in self.balloons.iter_mut().enumerate() {
            b.0.y -= (5.0 + 5.0 * b.1 + 9.0 * w.audio.pulse) * dt;
            b.0.x += 7.0 * noise1(w.t * 0.1 + i as f32 * 9.0) * dt;
            if b.0.y < -70.0 {
                b.0 = vec2(self.land.eye.x + w.rng.range(-0.3, 0.3) * w.w, 560.0);
            }
        }
        self.wait -= dt;
        if self.wait < 0.0 && self.cranes.is_empty() {
            self.wait = w.rng.range(8.0, 14.0);
            for i in 0..6 {
                // In a wedge.
                let (i, row) = (i as f32, ((i + 1) / 2) as f32);
                let s = if i as i32 % 2 == 0 { 1.0 } else { -1.0 };
                let mut c = Flyer::new(beasts::Skin { fill: [0.96, 0.96, 0.98], pale: [0.70, 0.66, 0.78], line: self.land.tone.land[7], lw: 0.8 }, vec2(-60.0 - row * 62.0, 420.0 + s * row * 26.0), 0.52, false);
                c.v = vec2(150.0, -14.0);
                self.cranes.push(c);
            }
        }
        let lead = noise1(w.t * 0.6) * 12.0;
        for c in &mut self.cranes {
            c.v.y = -14.0 + lead;
            c.effort = 0.7;
            c.step(w, dt);
        }
        let wide = w.w;
        self.cranes.retain(|c| c.at.x < wide + 80.0);
        w.dust.wind = vec2(-20.0, 0.0);
        w.dust.whirl = 40.0;
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        self.land.ground(pen, w);
        spirits::signs(pen, w, self.land.tone.land[8], self.land.tone.stars.min(1.0));
        let t = self.land.tone;
        let paints = [[[0.93, 0.30, 0.20], [1.0, 0.92, 0.76]], [[0.16, 0.36, 0.62], [0.98, 0.78, 0.34]], [[0.20, 0.55, 0.50], [0.97, 0.90, 0.80]]];
        type Bunch<'a> = Vec<&'a (Vec2, f32, usize)>;
        let (near, far): (Bunch, Bunch) = self.balloons.iter().partition(|b| b.1 > 0.6);
        for b in far {
            guests::balloon(pen, w, b.0, b.1, paints[b.2], t.land[7], t.land[1], 0.35);
        }
        self.land.clouds(pen, w);
        w.dust.draw(pen, w, false);
        self.whale.draw(pen, w);
        for b in near {
            guests::balloon(pen, w, b.0, b.1, paints[b.2], t.land[7], t.land[1], 0.10);
        }
        self.cranes.iter().for_each(|c| c.draw(pen, w));
        self.land.things(pen, w, |_, _, _| {});
        self.gondola(pen, w);
        w.dust.draw(pen, w, true);
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.whale.head()
    }
}

impl Canal {
    fn gondola(&self, pen: &mut Pen, w: &World) {
        let mid = self.boat();
        let t = &self.land.tone;
        let tilt = 0.02 * (self.stroke * 2.0).sin() + self.bob.v * 0.0004;
        let at = |x: f32, y: f32| mid + vec2(x * tilt.cos() - y * tilt.sin(), x * tilt.sin() + y * tilt.cos()) * SIZE;
        // Wake and reflection: a few long lines that drift behind.
        for i in 0..9 {
            let f = i as f32;
            let y = (22.0 + 7.5 * f) * SIZE;
            let half = 150.0 - 8.0 * f + 20.0 * noise1(w.t * 1.3 + f * 3.0);
            let x = 12.0 * noise1(w.t * 0.9 + f * 5.0);
            pen.line(mid + vec2(x - half, y), 0.4, mid + vec2(x + half * 0.8, y), 1.8 - 0.12 * f, Tint(t.land[7], 0.55 - 0.05 * f));
        }
        let lamp = self.who.lamp();
        pen.glow(vec2(lamp.x, mid.y + 40.0), 120.0, Tint(GOLD, 0.30));
        self.who.draw(pen, w);
        self.fox.draw(pen, w);
        let keel = |u: f32| vec2(u * 205.0, -4.0 - 40.0 * u.abs().powf(2.7) - 26.0 * u.max(0.0).powi(7));
        let mut hull: Vec<Vec2> = (0..=20).map(|i| keel(i as f32 / 10.0 - 1.0)).collect();
        hull.extend((0..=20).rev().map(|i| { let u = i as f32 / 10.0 - 1.0; keel(u * 0.97) + vec2(0.0, 27.0 * (1.0 - u * u).max(0.0).sqrt() + 1.0) }));
        let hull: Vec<Vec2> = hull.iter().map(|p| at(p.x, p.y)).collect();
        let dark = mix_rgb(t.land[7], [0.05, 0.05, 0.10], 0.5);
        pen.cut(&hull, dark, t.house[0], 1.3);
        let rail: Vec<Vec2> = (0..=20).map(|i| { let p = keel(i as f32 / 10.0 - 1.0) * 0.985 + vec2(0.0, 7.0); at(p.x, p.y) }).collect();
        pen.stroke(&rail, t.house[1], |_| 2.2);
        for i in 1..12 {
            let p = keel(i as f32 / 6.0 - 1.0) * 0.98 + vec2(0.0, 13.0);
            pen.glint(at(p.x, p.y), 0.9 + 1.7 * w.band(i as f32 / 12.0), 5.0, 0.0, GOLD);
        }
        // The iron at the bow, with its teeth.
        let bow = keel(1.0);
        let iron = bend(&[at(bow.x - 6.0, bow.y + 4.0), at(bow.x + 7.0, bow.y - 14.0), at(bow.x + 5.0, bow.y - 34.0), at(bow.x + 16.0, bow.y - 44.0)], false, 5);
        pen.stroke(&iron, t.house[0], |t| 5.4 - 2.0 * t);
        for i in 0..5 {
            pen.line(at(bow.x + 5.0, bow.y - 8.0 - 6.0 * i as f32), 1.3, at(bow.x + 17.0, bow.y - 9.0 - 6.0 * i as f32), 1.3, t.house[0]);
        }
        // The oar: dips in, pushes, comes back above the water.
        let a = self.stroke * 2.0;
        let grip = self.who.hand(1);
        let blade = mid + vec2(-150.0 - 60.0 * a.cos(), 38.0 - 20.0 * a.sin().max(0.0)) * SIZE;
        pen.line(grip, 2.4, blade, 2.8, t.land[7]);
        pen.line(grip, 1.5, blade, 1.9, [0.72, 0.52, 0.34]);
        let d = (blade - grip).normalized();
        pen.leaf(blade - d * 6.0, blade + d * 40.0, 7.0, [0.72, 0.52, 0.34], [0.45, 0.30, 0.20], 0.9);
    }
}
