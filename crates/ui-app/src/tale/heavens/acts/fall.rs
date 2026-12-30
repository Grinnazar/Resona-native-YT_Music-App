//! A star falls on the hills at dusk. The land rings like a bell, and the wanderer finds the star,
//! takes it into the lantern and walks on.

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, smoothstep, Rng};
use crate::tale::heavens::beasts::{self, Runner};
use crate::tale::heavens::dust::{Kind as Dusty, Mote};
use crate::tale::heavens::hills::{self, Hills, Whirl};
use crate::tale::heavens::pen::{Pen, Tint};
use crate::tale::heavens::spirits::{self, Spirit};
use crate::tale::heavens::walker::{Pose, Walker};
use crate::tale::heavens::World;
use crate::tale::Tick;

/// The hill on which everything happens.
const STAGE: usize = 3;
const GOLD: [f32; 3] = [1.0, 0.88, 0.58];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Scene {
    /// The star still stands in the sky; seconds until it lets go.
    Hangs(f32),
    /// On its way down, 0 to 1.
    Falls(f32),
    /// Lies in its crater, seconds since.
    Lies(f32),
    /// Is being picked up.
    Taken(f32),
    Goes(f32),
}

pub struct Fall {
    land: Hills,
    who: Walker,
    scene: Scene,
    from: Vec2,
    /// Where it hits the ground, `X` and `R`.
    crater: Vec2,
    star: Vec2,
    glow: f32,
    ground: f32,
    /// The fox jumps out of the crater: itself, seconds, height and speed upwards.
    fox: Option<(Box<Runner>, f32, Vec2)>,
}

impl Fall {
    pub fn new(w: &mut World, t: &Tick) -> Self {
        let mut rng = Rng::new(w.seed, 0xFA11);
        let tone = [hills::VERMILION, hills::MIDNIGHT, hills::VERMILION][rng.below(3)];
        let mut land = Hills::new(&mut rng, w.w, tone, 5, 330.0, 900.0);
        land.plant(&mut rng, 0.95, 0.08);
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let hit = w.side(side);
        let r = land.hills[STAGE].low * 1.32;
        let crater = vec2((hit - land.vx) / r + land.aside, r);
        land.whirls.push(Whirl { hill: STAGE, x: crater.x, z: land.depth(r), size: 0.0, spin: 0.0 });
        for _ in 0..2 {
            let i = rng.below(3) + 1;
            let r = land.hills[i].low * 1.3;
            land.whirls.push(Whirl { hill: i, x: land.aside + rng.signed() * w.w * 0.45 / r, z: land.depth(r), size: rng.range(0.5, 1.1), spin: rng.unit() * 6.0 });
        }
        let from = vec2(w.w * 0.5 - side * w.w * rng.range(0.20, 0.36), rng.range(90.0, 170.0));
        land.sun = [from.x, from.y, 9.0, 0.55];
        let mut who = Walker::new(vec2(w.side(-side), 700.0), 1.45, side, w.dress);
        who.star = 0.0;
        let fall = (t.left() * 0.15).clamp(1.2, 4.5);
        Self { land, who, scene: Scene::Hangs(fall), from, crater, star: from, glow: 0.0, ground: 0.0, fox: None }
    }

    fn hit(&self) -> Vec2 {
        self.land.spot(STAGE, self.crater.x, self.crater.y)
    }

    fn feet(&self, x: f32) -> Vec2 {
        vec2(x, self.land.crest(STAGE, x) + self.crater.y - self.land.hills[STAGE].low)
    }
}

impl Act for Fall {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.land.step(dt);
        self.land.lit = (self.land.lit + dt * 0.4 * self.glow).min(0.7);
        let hit = self.hit();
        let mut speed = 0.0;
        let face = (hit.x - self.who.at.x).signum();
        match &mut self.scene {
            Scene::Hangs(left) => {
                *left -= dt;
                // It trembles before it lets go, and it lets go on a beat.
                let shy = smoothstep(2.0, 0.0, *left);
                self.star = self.from + vec2(w.rng.signed(), w.rng.signed()) * 3.0 * shy;
                self.who.gaze = Some(self.star);
                speed = 62.0;
                if *left < 0.0 && (t.audio.beat || *left < -1.2) {
                    self.scene = Scene::Falls(0.0);
                }
            }
            Scene::Falls(k) => {
                *k += dt / 1.55;
                let q = k.min(1.0).powf(1.7);
                let old = self.star;
                self.star = self.from + (hit - self.from) * vec2(q, q * (0.55 + 0.45 * q));
                let v = (self.star - old) / dt;
                self.land.sun[0] = self.star.x;
                self.land.sun[1] = self.star.y;
                self.who.gaze = Some(self.star);
                for _ in 0..4 {
                    let back = w.rng.unit();
                    let m = Mote { kind: Dusty::Spark, p: old + (self.star - old) * back, v: v * -0.05 + vec2(w.rng.signed(), w.rng.signed()) * 50.0, r: w.rng.range(0.8, 2.2), age: 0.0, life: w.rng.range(0.5, 1.6), color: GOLD, turn: 0.0, front: false };
                    w.dust.add(m);
                }
                if *k >= 1.0 {
                    self.scene = Scene::Lies(0.0);
                    self.land.shake(self.crater.x, self.crater.y, 1.6);
                    w.dust.burst(&mut w.rng, hit, 70, 460.0, GOLD);
                    w.dust.wave(hit, 620.0, 1.6, GOLD, 0.26);
                    let ink = self.land.tone.ink[0];
                    for _ in 0..90 {
                        let a = -w.rng.unit() * std::f32::consts::PI;
                        let v = Vec2::angled(a) * w.rng.range(60.0, 420.0);
                        let m = Mote { kind: Dusty::Grain, p: hit, v, r: w.rng.range(0.8, 2.6), age: 0.0, life: w.rng.range(1.0, 2.6), color: ink, turn: 0.0, front: true };
                        w.dust.add(m);
                    }
                }
            }
            Scene::Lies(s) => {
                *s += dt;
                self.star = hit - vec2(0.0, 7.0);
                self.who.gaze = Some(self.star);
                if *s > 0.9 {
                    let way = (hit.x - self.who.at.x).abs();
                    // Runs the first part, then comes closer carefully.
                    let left = (t.left() * 0.26).max(1.6);
                    speed = (way / left * 1.6).clamp(80.0, 330.0) * smoothstep(38.0, 110.0, way).max(0.25);
                    if way < 40.0 {
                        speed = 0.0;
                        self.who.pose = Pose::Kneel;
                        self.scene = Scene::Taken(0.0);
                    }
                }
            }
            Scene::Taken(s) => {
                *s += dt;
                let lamp = self.who.lamp();
                let k = smoothstep(1.0, 2.2, *s);
                self.star = hit - vec2(0.0, 7.0) + (lamp - hit + vec2(0.0, 7.0)) * k - vec2(0.0, 60.0 * (k * std::f32::consts::PI).sin());
                self.who.gaze = Some(self.star);
                if *s > 2.2 {
                    self.who.star = 1.0;
                    self.who.pose = Pose::Lift;
                    self.land.shake(self.crater.x, self.crater.y, 0.9);
                    w.dust.burst(&mut w.rng, lamp, 36, 240.0, GOLD);
                    self.scene = Scene::Goes(0.0);
                    let s = self.who.s * 0.95;
                    let mut fox = Box::new(Runner::new(beasts::FOX, beasts::ROSE, hit, s, -self.who.face));
                    fox.leap = 0.02;
                    self.fox = Some((fox, 0.0, vec2(0.1, 430.0)));
                    w.dust.burst(&mut w.rng, hit, 60, 380.0, GOLD);
                    w.dust.wave(hit, 520.0, 1.4, GOLD, 0.26);
                }
            }
            Scene::Goes(s) => {
                *s += dt;
                self.star = self.who.lamp();
                self.who.gaze = self.fox.as_ref().filter(|_| *s < 3.0).map(|f| f.0.head());
                if *s > 2.8 {
                    self.who.pose = Pose::Up;
                    speed = 66.0;
                }
            }
        }
        if matches!(self.scene, Scene::Lies(_) | Scene::Taken(_) | Scene::Goes(_)) {
            ease(&mut self.glow, 1.0, 0.8, dt);
            if t.audio.kick {
                self.land.shake(self.crater.x, self.crater.y, 0.30 + 0.4 * w.level);
            }
            self.land.whirls[0].size += (1.7 - self.land.whirls[0].size) * dt * 1.3;
        }
        // The ground stays, the figure moves; at the end the land comes along.
        let walks = matches!(self.scene, Scene::Goes(_));
        let dir = if walks { self.who.face } else { face };
        self.who.face = dir;
        ease(&mut self.ground, if walks { speed } else { 0.0 }, 0.6, dt);
        self.land.aside += dir * self.ground / self.crater.y * dt;
        let x = self.who.at.x + dir * (speed - self.ground) * dt;
        self.who.speed = speed * dir;
        let feet = self.feet(x);
        self.who.slope = -(self.feet(x + dir * 10.0).y - feet.y) / 10.0;
        self.who.at = feet;
        self.who.wind = 60.0 * w.dust.wind.x.signum();
        self.who.step(w, dt);
        self.follow(w, dt);
        w.dust.wind = vec2(30.0, 0.0);
        w.dust.whirl = 60.0;
        if w.rng.rate(5.0 + 20.0 * w.level, dt) {
            let p = vec2(w.rng.unit() * w.w, lerp(200.0, 800.0, w.rng.unit()));
            let v = vec2(w.rng.signed() * 20.0, -20.0);
            w.dust.star(&mut w.rng, p, v, GOLD);
        }
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        self.land.sky(pen, w);
        spirits::signs(pen, w, self.land.tone.light, 0.9);
        let flies = matches!(self.scene, Scene::Hangs(_) | Scene::Falls(_));
        if flies {
            self.star(pen, w);
        }
        let Self { land, who, fox, .. } = self;
        land.draw(pen, w, |pen, i| {
            if i == STAGE {
                w.dust.draw(pen, w, false);
                if let Some((f, ..)) = fox {
                    f.draw(pen, w);
                }
                who.draw(pen, w);
            }
        });
        if !flies && !matches!(self.scene, Scene::Goes(_)) {
            self.star(pen, w);
        }
        w.dust.draw(pen, w, true);
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.star
    }
}

impl Fall {
    /// The fox was asleep in the star. It jumps out, lands, and stays at the heels of the wanderer.
    fn follow(&mut self, w: &mut World, dt: f32) {
        let (goal, flow, row, low) = (self.who.at.x - self.who.face * 105.0 * self.who.s, self.who.face * self.ground, self.crater.y, self.land.hills[STAGE].low);
        let Some((fox, s, jump)) = &mut self.fox else { return };
        *s += dt;
        let floor = |x: f32| self.land.crest(STAGE, x) + row - low;
        if jump.x > 0.0 {
            jump.y -= 780.0 * dt;
            jump.x = (jump.x + jump.y * dt).max(0.0);
            fox.leap = (*s / 1.1).clamp(0.02, 0.98);
            fox.speed = fox.face * 150.0;
            if jump.x == 0.0 {
                fox.leap = 0.0;
                w.meet(Spirit::Fox);
            }
        } else {
            // First it looks at who woke it, then it comes along.
            let off = goal - fox.at.x;
            let want = if *s < 2.2 { 0.0 } else { self.who.speed + (off * 1.8).clamp(-420.0, 420.0) * smoothstep(4.0, 30.0, off.abs()) };
            ease(&mut fox.speed, want, 0.2, dt);
            fox.sit = f32::from(u8::from(fox.speed.abs() < 9.0));
            fox.face = if fox.speed.abs() > 14.0 { fox.speed.signum() } else { (self.who.at.x - fox.at.x).signum() };
        }
        let x = fox.at.x + (fox.speed - flow) * dt;
        fox.at = vec2(x, floor(x) - jump.x);
        fox.slope = -(floor(x + 14.0 * fox.face) - floor(x - 14.0 * fox.face)) / 28.0;
        fox.gaze = Some(self.who.lamp());
        fox.step(w, dt);
        if jump.x > 0.0 {
            let p = fox.at - vec2(0.0, 30.0);
            w.dust.star(&mut w.rng, p, Vec2::ZERO, GOLD);
        }
    }

    fn star(&self, pen: &mut Pen, w: &World) {
        let beat = 1.0 + 0.35 * w.audio.pulse;
        pen.glow(self.star, 130.0 * beat, Tint(GOLD, 0.6));
        pen.glint(self.star, 5.5 * beat, 14.0, 0.0, [1.0, 0.95, 0.8]);
        pen.glint(self.star, 3.0 * beat, 12.0, 0.785, Tint(GOLD, 0.7));
    }
}
