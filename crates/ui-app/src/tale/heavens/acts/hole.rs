//! At the edge of a black star. Stones, dust and small worlds fall into it on long curves, and the
//! planet of the wanderer comes closer and closer. At the peak the star goes in, and what was black
//! opens up into a galaxy.

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, hash, lerp, mix_rgb, noise1, smoothstep, Rgb, Rng};
use crate::tale::heavens::beasts::{self, Fish, Swimmer};
use crate::tale::heavens::deep::{self, Deep};
use crate::tale::heavens::dust::{Kind as Dusty, Mote};
use crate::tale::heavens::guests::galaxy;
use crate::tale::heavens::party::Party;
use crate::tale::heavens::pen::{bend, Pen, Tint};
use crate::tale::heavens::press::Plate;
use crate::tale::heavens::spirits::{self, Spirit};
use crate::tale::heavens::walker::Pose;
use crate::tale::heavens::World;
use crate::tale::Tick;

const GOLD: Rgb = [1.0, 0.88, 0.58];
/// Radius of the small planet.
const HOME: f32 = 250.0;
const THROW: f32 = 1.5;

struct Rock {
    p: Vec2,
    v: Vec2,
    r: f32,
    turn: f32,
    spin: f32,
    id: i32,
}

pub struct Hole {
    sky: Deep,
    us: Party,
    side: f32,
    home: Vec2,
    rocks: Vec<Rock>,
    star: Option<Vec2>,
    from: Vec2,
    /// Seconds since it opened up, and the age of the galaxy.
    open: Option<f32>,
    size: f32,
    back: f32,
    whale: Option<Swimmer>,
    colors: [Rgb; 2],
    count: i32,
}

impl Hole {
    pub fn new(w: &mut World, t: &Tick) -> Self {
        let mut rng = Rng::new(w.rng.unit(), 0xB1AC);
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let tone = [deep::INDIGO, deep::TEAL, deep::WINE][rng.below(3)];
        let mut sky = Deep::new(&mut rng, w.w, tone);
        sky.hole = vec2(w.w * 0.5 + side * w.w * 0.17, 385.0);
        sky.flow = vec2(-side * 14.0, 3.0);
        sky.size = 60.0;
        sky.chart = 0.6;
        let home = vec2(w.side(-side) + side * 10.0, 1035.0);
        let us = Party::new(w, home - vec2(0.0, HOME), 1.2, side);
        let whale = w.met.iter().any(|m| m.who == Spirit::Whale).then(|| {
            let mut a = Swimmer::new(Fish::Whale, beasts::NIGHT, vec2(w.w * 0.5 - side * w.w * 0.7, 250.0), 0.6, if side > 0.0 { 0.0 } else { std::f32::consts::PI });
            a.speed = 70.0;
            a
        });
        w.dust.motes.clear();
        w.dust.floor = 0.0;
        let over = t.to_peak() < -1.0;
        let colors = [mix_rgb(tone.inks[3], [1.0; 3], 0.3), mix_rgb(tone.inks[1], tone.inks[2], 0.5)];
        let mut me = Self { sky, us, side, home, rocks: Vec::new(), star: None, from: Vec2::ZERO, open: over.then_some(20.0), size: if over { 1.0 } else { 0.0 }, back: f32::from(u8::from(over)), whale, colors, count: 0 };
        for _ in 0..if over { 6 } else { 16 } {
            let a = rng.unit() * std::f32::consts::TAU;
            let far = rng.range(260.0, 760.0);
            me.rock(&mut rng, a, far);
        }
        me
    }

    fn rock(&mut self, rng: &mut Rng, a: f32, far: f32) {
        let d = Vec2::angled(a);
        let p = self.sky.hole + vec2(d.x * 1.25, d.y * 0.8) * far;
        // Nearly fast enough to stay in orbit.
        let v = vec2(-d.y, d.x) * (PULL / far).sqrt() * rng.range(0.72, 0.98);
        self.count += 1;
        let r = 5.0 + 30.0 * rng.unit().powi(4);
        self.rocks.push(Rock { p, v, r, turn: a, spin: rng.signed() * 1.6, id: self.count });
    }

    /// Ground of the small planet.
    fn ground(home: Vec2, x: f32) -> Vec2 {
        let d = (x - home.x).clamp(-HOME * 0.95, HOME * 0.95);
        vec2(x, home.y - (HOME * HOME - d * d).sqrt())
    }
}

/// Weight of the black star.
const PULL: f32 = 5.2e6;

impl Act for Hole {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        let left = t.to_peak();
        self.sky.step(w, dt);
        let hole = self.sky.hole;
        ease(&mut self.sky.heat, 0.7 + 1.0 * w.level + 0.5 * w.audio.pulse, 0.1, dt);

        // The planet is drawn nearer, slowly at first.
        let near = if self.open.is_some() { 0.0 } else { smoothstep(12.0, 0.0, left) };
        let rest = vec2(w.side(-self.side) + self.side * 10.0, 1035.0);
        let to = rest + (hole - rest) * 0.10 * near + vec2(noise1(w.t * 0.3), noise1(w.t * 0.27 + 5.0)) * 9.0 + vec2(w.rng.signed(), w.rng.signed()) * 5.0 * near * near;
        self.home += (to - self.home) * (1.0 - (-dt / 0.5).exp());
        let lift = if self.open.is_some() { 0.0 } else { near };

        match self.open {
            None => {
                ease(&mut self.sky.pull, 1.0, 1.4, dt);
                ease(&mut self.sky.size, lerp(74.0, 150.0, smoothstep(10.0, 0.0, left)) * (1.0 + 0.05 * w.audio.pulse), 0.3, dt);
                w.dust.pull = Some((hole, 420.0 + 500.0 * near));
                w.dust.edge = self.sky.size * 0.95;
                self.us.who.gaze = Some(hole);
                self.us.who.pose = if left < THROW + 1.6 { Pose::Reach } else if left < 6.0 { Pose::Lift } else { Pose::Up };
                if left < THROW {
                    if self.star.is_none() {
                        self.from = self.us.who.lamp();
                        self.us.who.star = 0.0;
                        w.dust.burst(&mut w.rng, self.from, 30, 260.0, GOLD);
                    }
                    // Once around the black star, then in.
                    let k = smoothstep(THROW, 0.0, left);
                    let d = self.from - hole;
                    let a = d.angle() + k * k * 5.6 * self.side;
                    let r = d.length() * (1.0 - k).powf(0.8);
                    let p = hole + Vec2::angled(a) * r;
                    self.star = Some(p);
                    w.dust.star(&mut w.rng, p, Vec2::ZERO, GOLD);
                }
                if left <= 0.0 {
                    self.burst(w);
                }
            }
            Some(s) => {
                let s = s + dt;
                self.open = Some(s);
                ease(&mut self.sky.pull, 0.0, 0.18, dt);
                ease(&mut self.size, 1.0, 1.6, dt);
                w.dust.pull = None;
                self.us.who.gaze = Some(self.star.unwrap_or(hole));
                self.us.who.pose = if s < 3.6 { Pose::Cheer } else if s < 9.0 { Pose::Lift } else { Pose::Up };
                if self.back < 1.0 && s > 2.0 {
                    self.back = (self.back + dt / 3.4).min(1.0);
                    let k = smoothstep(0.0, 1.0, self.back);
                    let lamp = self.us.who.lamp();
                    let p = hole + (lamp - hole) * k + vec2(0.0, -150.0 * (k * std::f32::consts::PI).sin());
                    self.star = Some(p);
                    w.dust.star(&mut w.rng, p, Vec2::ZERO, GOLD);
                    if self.back >= 1.0 {
                        self.star = None;
                        self.us.who.star = 1.0;
                        w.dust.burst(&mut w.rng, lamp, 40, 260.0, GOLD);
                    }
                }
            }
        }
        let home = self.home;
        self.us.who.wind = self.side * (40.0 + 420.0 * lift);
        self.us.fox.wind = self.side * (40.0 + 300.0 * lift);
        self.us.fetch = Some(home.x - self.side * 82.0);
        self.us.who.at.x += (home.x + self.side * 30.0 - self.us.who.at.x) * dt * 4.0;
        self.us.step(w, dt, 0.0, 0.0, |x| Self::ground(home, x));

        self.stones(w, t);
        if t.audio.snare && w.rng.chance(0.45) {
            let p = vec2(w.rng.unit() * w.w, w.rng.unit() * 700.0);
            self.sky.nova(p, 0.4 + 0.5 * w.level);
        }
        if let Some(f) = &mut self.whale {
            let a = w.t * 0.16 * self.side + 2.0;
            let wide = if self.open.is_some() { 1.0 } else { 1.25 };
            let to = hole + vec2(a.cos() * w.w * 0.36 * wide, a.sin() * 270.0);
            f.steer(to, 0.8, dt);
            ease(&mut f.speed, 80.0 + 70.0 * w.level, 0.8, dt);
            f.step(w, dt);
        }
        // Everything loose streams towards it.
        if self.open.is_none() && w.rng.rate(60.0 + 110.0 * w.level, dt) {
            let a = w.rng.unit() * std::f32::consts::TAU;
            let p = hole + vec2(a.cos() * w.w * 0.6, a.sin() * 620.0);
            let v = vec2(-a.sin(), a.cos()) * 210.0;
            let c = if w.rng.chance(0.5) { GOLD } else { self.colors[1] };
            w.dust.add(Mote { kind: Dusty::Star, p, v, r: w.rng.range(0.8, 2.2), age: 0.0, life: 6.0, color: c, turn: w.rng.unit(), front: false });
        }
        w.dust.wind = Vec2::ZERO;
        w.dust.whirl = 20.0;
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        self.sky.draw(pen);
        spirits::signs(pen, w, self.colors[0], 0.8);
        if self.open.is_some() {
            galaxy(pen, w, self.sky.hole, 520.0 * self.size, w.t, self.size, self.colors);
        }
        if let Some(f) = &self.whale {
            f.draw(pen, w);
        }
        w.dust.draw(pen, w, false);
        for r in &self.rocks {
            self.stone(pen, w, r);
        }
        self.planet(pen, w);
        self.us.draw(pen, w);
        if let Some(p) = self.star {
            let beat = 1.0 + 0.35 * w.audio.pulse;
            pen.glow(p, 150.0 * beat, Tint(GOLD, 0.65));
            pen.glint(p, 6.0 * beat, 14.0, 0.0, [1.0, 0.95, 0.8]);
        }
        w.dust.draw(pen, w, true);
        if let Some(s) = self.open.filter(|s| *s < 5.0) {
            let k = (-s * 2.2).exp();
            pen.glow(self.sky.hole, w.w * 0.95, Tint([1.0, 0.95, 0.86], k));
            pen.glint(self.sky.hole, 70.0 * k, 14.0, 0.5, Tint([1.0, 0.97, 0.9], k));
        }
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.sky.hole
    }
}

impl Hole {
    fn burst(&mut self, w: &mut World) {
        let at = self.sky.hole;
        self.open = Some(0.0);
        self.star = None;
        self.sky.nova(at, 2.4);
        w.dust.pull = None;
        w.dust.burst(&mut w.rng, at, 300, 1000.0, self.colors[0]);
        w.dust.ring(at, 1600.0, 2.4, GOLD);
        w.dust.ring(at, 1000.0, 2.0, self.colors[1]);
        for r in &mut self.rocks {
            let d = r.p - at;
            r.v += d.normalized() * (150000.0 / d.length().max(160.0)).min(700.0);
        }
        for m in &mut w.dust.motes {
            let d = m.p - at;
            m.v += d.normalized() * 380.0;
        }
    }

    fn stones(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        let hole = self.sky.hole;
        let pull = if self.open.is_some() { 0.16 } else { 1.0 };
        let edge = self.sky.size * 0.95 * self.sky.pull;
        let mut eaten = 0;
        for r in &mut self.rocks {
            let d = hole - r.p;
            let far = d.length().max(30.0);
            r.v += d / far * (PULL * pull / (far * far)).min(3800.0) * dt;
            // The gas around it slows them down.
            r.v *= 1.0 - (30.0 / far + 0.02) * dt * pull;
            r.p += r.v * dt;
            r.turn += r.spin * dt;
        }
        let wide = w.w;
        self.rocks.retain(|r| {
            let far = (r.p - hole).length();
            if far < edge && edge > 20.0 {
                eaten += 1;
                return false;
            }
            r.p.x > -500.0 && r.p.x < wide + 500.0 && r.p.y > -600.0 && r.p.y < 1500.0
        });
        if eaten > 0 {
            self.sky.heat += 1.2;
        }
        let most = if self.open.is_some() { 10 } else { 22 };
        if self.rocks.len() < most && (t.audio.kick || w.rng.rate(1.2, dt)) {
            let a = w.rng.unit() * std::f32::consts::TAU;
            let far = w.rng.range(640.0, 900.0);
            let mut rng = Rng::new(w.rng.unit(), 3);
            self.rock(&mut rng, a, far);
        }
    }

    fn stone(&self, pen: &mut Pen, w: &World, r: &Rock) {
        let h = |k: i32| hash(r.id * 57 + k);
        let d = self.sky.hole - r.p;
        let far = d.length();
        let dir = d / far.max(1.0);
        // Light comes from the ring; what comes too near is pulled long.
        let long = if self.open.is_some() { 1.0 } else { 1.0 + 1.6 * smoothstep(3.2, 1.2, far / self.sky.size.max(1.0)) };
        let side = vec2(-dir.y, dir.x);
        let shape = |p: Vec2| r.p + dir * p.dot(dir) * long + side * p.dot(side) / long.sqrt();
        let lit = mix_rgb(self.sky.tone.inks[3], [0.55, 0.50, 0.56], 0.55);
        let dark = mix_rgb(self.sky.tone.inks[0], [0.05, 0.04, 0.08], 0.5);
        if r.r > 21.0 {
            // A small world with a ring.
            let c = mix_rgb(self.sky.tone.inks[1 + (h(1) * 2.0) as usize], lit, 0.35);
            let tilt = 0.25 + 0.3 * h(2);
            let ring = |from: f32, to: f32, pen: &mut Pen| {
                for q in 0..2 {
                    let rr = r.r * (1.55 + 0.28 * q as f32);
                    let line: Vec<Vec2> = (0..=20).map(|i| { let a = lerp(from, to, i as f32 / 20.0); r.p + vec2(a.cos() * rr * 0.95 - a.sin() * rr * tilt * 0.3, a.sin() * rr * tilt + a.cos() * rr * 0.3) }).collect();
                    pen.stroke(&line, Tint(lit, 0.9), |_| 1.5 - 0.6 * q as f32);
                }
            };
            ring(std::f32::consts::PI, std::f32::consts::TAU, pen);
            pen.orb(r.p, r.r * (1.0 + 0.10 * w.band(h(3))), c, dark, dir.angle(), 9.0);
            ring(0.0, std::f32::consts::PI, pen);
            return;
        }
        let n = 9;
        let points: Vec<Vec2> = (0..n).map(|i| { let a = i as f32 / n as f32 * std::f32::consts::TAU + r.turn; shape(Vec2::angled(a) * r.r * (0.72 + 0.45 * h(10 + i))) }).collect();
        let at = r.p;
        pen.cut_with(&points, |p| Tint(mix_rgb(dark, lit, smoothstep(-0.7, 0.8, (p - at).dot(dir) / r.r)), 1.0), Tint(dark, 1.0), 0.8);
        if r.r > 13.0 {
            for i in 0..2 {
                let a = r.turn + 2.6 * i as f32 + h(20 + i) * 1.5;
                let c = shape(Vec2::angled(a) * r.r * (0.25 + 0.2 * h(23 + i)));
                pen.ring(c, r.r * 0.16, 0.7, 0.7, 0.2, Tint(dark, 0.9));
            }
        }
    }

    /// A planet so small that one can walk around it: trees, a house, and grass.
    fn planet(&self, pen: &mut Pen, w: &World) {
        let c = self.home;
        let inks = &self.sky.tone.inks;
        let lit = mix_rgb(inks[3], [0.98, 0.95, 0.88], 0.5);
        let dark = mix_rgb(inks[0], [0.02, 0.02, 0.05], 0.4);
        let sun = (self.sky.hole - c).angle();
        let up = |a: f32| Vec2::angled(a - std::f32::consts::FRAC_PI_2);
        let tree = [mix_rgb(inks[2], lit, 0.45), mix_rgb(inks[2], dark, 0.45), mix_rgb(lit, inks[2], 0.25)];
        let lean = if self.open.is_some() { 0.0 } else { 0.22 * self.side * smoothstep(12.0, 0.0, 12.0 - self.sky.size * 0.08) };
        for (i, (a, s)) in [(-1.12f32, 0.80f32), (-0.80, 0.62), (0.62, 0.70), (0.95, 0.95), (1.28, 0.6), (-1.42, 0.7)].into_iter().enumerate() {
            let a = a * self.side;
            let ear = w.band(i as f32 / 6.0);
            let d = up(a);
            let bow = up(a + lean + 0.03 * noise1(w.t * 0.8 + i as f32));
            let kind = if i % 3 == 1 { Plate::Thorn(i as u8 % 4) } else { Plate::Dome(i as u8) };
            pen.print(kind, c + d * (HOME - 4.0), bow * 92.0 * s * (1.0 + 0.10 * ear), 1.0, [mix_rgb(tree[0], GOLD, 0.6 * ear), tree[1], tree[2]], 0.5 + 0.1 * ear, 1.0);
        }
        let d = up(0.34 * self.side);
        pen.print(Plate::House(3), c + d * (HOME - 5.0), d * 62.0, 1.0, [lit, mix_rgb(inks[2], dark, 0.2), mix_rgb(dark, GOLD, w.band(0.3))], 0.5, 1.0);
        pen.glow(c, HOME * 1.35, Tint(inks[1], 0.18));
        pen.orb(c, HOME, mix_rgb(lit, inks[1], 0.35), mix_rgb(dark, inks[1], 0.22), sun, 26.0);
        // Craters, in the light from above.
        for i in 0..9 {
            let q = |k: i32| hash(i * 91 + k + 5);
            let (a, far) = ((q(1) - 0.5) * 2.6, 0.30 + 0.58 * q(2));
            let p = c + up(a) * HOME * far;
            let r = (9.0 + 20.0 * q(3)) * (1.05 - 0.45 * far);
            let flat = (1.0 - far * far).sqrt().max(0.3);
            pen.ring(p, r, flat, 1.1, 0.05, Tint(dark, 0.75));
            pen.ring(p + vec2(0.0, -r * 0.16), r * 0.72, flat, 1.8, 0.35, Tint(dark, 0.45));
        }
        // Grass along the edge.
        for i in 0..90 {
            let u = i as f32 / 89.0 * 2.0 - 1.0;
            let a = u * 1.5;
            let h = 5.0 + 7.0 * hash(i * 13);
            let bow = 0.5 * noise1(w.t * 1.2 + u * 9.0) + lean * 2.0;
            let p = c + up(a) * (HOME - 1.5);
            pen.line(p, 1.5, p + up(a + bow) * h, 0.3, tree[1]);
        }
        let rim = bend(&[-1.5f32, -0.75, 0.0, 0.75, 1.5].map(|a| c + up(a) * HOME), false, 10);
        pen.stroke(&rim, mix_rgb(lit, inks[2], 0.2), |_| 1.5);
    }
}
