//! Midnight in the clock tower. The clock has stood still for a hundred years. She pulls the
//! lever, one wheel after the other remembers what it is for, and exactly at the biggest moment
//! both hands point up: every stroke of the bells lights a number, and the figures come out for
//! their dance. One of them looks just like her.

use super::Act;
use crate::progress_bar::scene::rng::{ease, noise1, smoothstep, Spring};
use crate::tale::canvas::{ink, shine, Grain};
use crate::tale::night::beasts::Crow;
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{take, Take};
use crate::tale::night::figure::{Body, Extra, Pose, Who};
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, Lamp, Painter, Place, Turn, V3};
use crate::tale::night::works::{State, Works, DIAL, DISC, FALL, LEVER, WALK, WALK_Z};
use crate::tale::night::yard::{Candles, Set};
use crate::tale::night::{held, Flock, World, GOLD};
use crate::tale::Tick;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;
/// How far out the pendulum is held as long as nothing moves.
const HELD: f32 = -0.60;

/// Wheels that hang together. Every beat pushes them on by a tooth, and they rattle a little.
#[derive(Default, Clone, Copy)]
struct Train {
    on: bool,
    goal: f32,
    turn: Spring,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Shot {
    /// The whole dial, right from the middle.
    #[default]
    Hero,
    /// Behind her, on the way to the lever.
    Enter,
    /// Around her.
    Her,
    /// Close to the wheels.
    Wheels,
    /// Down from the beams onto the light on the floor.
    Down,
    /// Swings with her.
    Ride,
    /// Up to the bells.
    Bells,
    /// The figures.
    Dolls,
}

#[derive(Default)]
pub struct Clock {
    works: Option<Works>,
    now: State,
    trains: [Train; 4],
    minutes: Spring,
    /// Seconds since she pulled the lever, how long the hands had to go from then on.
    go: Option<f32>,
    way: f32,
    at_lever: f32,
    /// Pendulum: angle, speed, and the angle that was drawn with her on it.
    swing: f32,
    speed: f32,
    rides: bool,
    bells: [Spring; 3],
    /// Seconds since midnight, number of strokes so far, seconds since the last one.
    twelve: Option<f32>,
    struck: usize,
    rest: f32,
    flash: [f32; 12],
    dolls: Vec<Body>,
    /// Which way they go, how far they have come, and a jerk on every beat.
    dir: f32,
    rail: Spring,
    rail_goal: f32,
    jerk: f32,
    turned: f32,
    shot: Shot,
    next: Option<Shot>,
    side: f32,
    moon: [f32; 2],
    off: bool,
}

const HER: [Take; 4] = [take(PI - 0.5, 2.9, 1.4, 1.2).moves(0.05, 0.0, 0.0), take(PI + 0.8, 3.6, 0.6, 1.4).moves(-0.05, 0.03, 0.0), take(0.5, 3.9, 1.9, 1.6).moves(0.04, 0.0, 0.0), take(PI * 0.6, 3.2, 2.1, 1.1).moves(0.06, 0.0, 0.0)];

/// Room between two figures.
const GAP: f32 = 1.75;

impl Clock {
    /// Where a figure stands on its rail.
    fn doll_at(&self, i: usize) -> V3 {
        v3(self.dir * (-7.3 + self.rail.x - GAP * i as f32), WALK + 0.13, WALK_Z)
    }

    fn strike(&mut self, w: &mut World, a_bass: f32) {
        let k = self.struck;
        self.struck += 1;
        self.rest = 0.0;
        self.flash[k] = 1.0;
        let i = k % 3;
        self.bells[i].v += if self.bells[i].v >= 0.0 { 2.6 } else { -2.6 };
        w.cam.shake = w.cam.shake.max(0.30 + 0.2 * a_bass);
        let at = Works::bell_at(i) - V3::UP * 1.2;
        w.bits.burst(&mut w.rng, Bit::Puff, at, 1.0, 5, 2.0, |_| ink(122, 116, 130));
        for _ in 0..7 {
            let at = v3(w.rng.signed() * 6.5, 10.0, w.rng.range(1.0, 7.0));
            w.bits.add(&mut w.rng, Bit::Splinter, at, V3::ZERO, 2.2, ink(128, 118, 122));
        }
        // Sparks jump off the number.
        let ang = (k + 1) as f32 / 12.0 * TAU;
        let at = DIAL + v3(ang.sin(), ang.cos(), 0.0) * 3.4 - v3(0.0, 0.0, 0.3);
        w.bits.burst(&mut w.rng, Bit::Ember, at, 1.8, 16, 1.6, |r| if r > 0.5 { shine(255, 214, 130) } else { shine(255, 150, 80) });
        if self.struck == 12 {
            self.flash = [1.0; 12];
            w.white = 0.35;
            w.flare = 1.0;
            w.cam.shake = 1.0;
            for b in &mut self.bells {
                b.v += 3.0 * if b.v >= 0.0 { 1.0 } else { -1.0 };
            }
            w.bat_cloud(v3(0.0, 9.0, 3.0), 16);
        }
    }

    /// The next picture, never the same twice in a row.
    fn pick(&mut self, w: &mut World) {
        let late = self.twelve.unwrap_or(-1.0);
        let list: &[Shot] = if late < 0.0 {
            if self.rides { &[Shot::Ride, Shot::Hero, Shot::Wheels, Shot::Down] } else { &[Shot::Hero, Shot::Wheels, Shot::Down, Shot::Her] }
        } else if self.off {
            &[Shot::Her, Shot::Dolls, Shot::Hero]
        } else if self.struck < 12 {
            &[Shot::Hero, Shot::Ride, Shot::Down, Shot::Bells]
        } else {
            &[Shot::Ride, Shot::Dolls, Shot::Hero, Shot::Down, Shot::Dolls]
        };
        let old = self.shot;
        for _ in 0..6 {
            self.shot = list[w.rng.below(list.len())];
            if self.shot != old {
                break;
            }
        }
        if let Some(shot) = self.next.take() {
            self.shot = shot;
        }
        self.cut(w);
    }

    fn cut(&mut self, w: &mut World) {
        self.side = -self.side;
        w.cam.side = self.side;
        w.cam.cut(HER[0]);
        if self.shot == Shot::Her {
            let (at, yaw) = (w.girl.at, w.girl.yaw);
            let World { cam, rng, .. } = w;
            cam.next(rng, &HER, at, yaw, Works::clear);
        }
    }

    fn film(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        let age = w.cam.age;
        let s = self.side;
        match self.shot {
            Shot::Her => {
                let (at, yaw) = (w.girl.at, w.girl.yaw);
                w.cam.follow(dt, at, yaw);
            }
            Shot::Enter => {
                // Her on the left, the sleeping moon above her, the dial right ahead.
                w.cam.side = 0.0;
                let at = w.girl.at;
                w.cam.track(dt, at + v3(1.02, 1.50 + 0.05 * age, -3.25 + 0.06 * age), at + v3(1.75, 2.65, 6.0), 1.0, 0.28);
            }
            Shot::Hero => {
                let eye = v3(0.30 * s * (0.5 - 0.12 * age), 1.70 + 0.03 * age, -0.80 + 0.07 * age);
                let to = v3(0.0, eye.y + (DIAL.z - eye.z) * 0.255, DIAL.z);
                w.cam.side = 0.0;
                w.cam.track(dt, eye, to, 1.0, 0.34);
            }
            Shot::Wheels => {
                let eye = v3(1.7 * s, 2.0 + 0.10 * age, 2.4 + 0.12 * age);
                let to = v3(5.3 * s, if s > 0.0 { 4.2 } else { 4.9 }, 7.95);
                w.cam.track(dt, eye, to, 1.12, 0.34);
            }
            Shot::Down => {
                let eye = v3(0.0, 9.45 - 0.10 * age, 2.3);
                let r = s * (0.20 - 0.07 * age);
                w.cam.side = 0.0;
                w.cam.track(dt, eye, eye + v3(r.sin(), -9.4, r.cos()), 0.92, 0.34);
            }
            Shot::Ride => {
                let (mid, up) = Works::disc_at(self.now.swing);
                let far = if s > 0.0 { 3.5 } else { 4.6 };
                let to = mid + up * (DISC + 0.45);
                w.cam.track(dt, to + v3(-0.5 * s, 0.35 - 0.06 * age, -far), to, 1.05, 0.09);
            }
            Shot::Bells => {
                w.cam.side = 0.0;
                let eye = v3(-0.7 * s, 4.6 + 0.16 * age, -3.6);
                w.cam.track(dt, eye, v3(0.15, 7.75, 1.2), 1.0, 0.34);
            }
            Shot::Dolls => {
                w.cam.side = 0.0;
                let eye = v3(s * (0.9 - 0.15 * age), 1.95, 1.55);
                w.cam.track(dt, eye, v3(0.0, 2.62, WALK_Z), 1.0, 0.34);
            }
        }
    }
}

impl Act for Clock {
    fn begin(&mut self, w: &mut World, _: &Tick) {
        w.enter(Set::empty());
        w.turn_to(sky::CLOCK, 0.1);
        w.wind = v3(0.25, 0.0, -0.2);
        self.moon = w.sky.moon;
        w.sky.moon = [0.10 * w.rng.signed(), (1.0 / FALL).atan()];
        let works = Works::new(&w.kit.skins);
        self.swing = HELD;
        self.minutes = Spring { x: -15.0, v: 0.0 };
        self.dir = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        self.side = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        self.trains = std::array::from_fn(|i| Train { on: false, goal: 0.37 * i as f32, turn: Spring { x: 0.37 * i as f32, v: 0.0 } });
        w.arrive(v3(-1.0, 0.0, -0.7), 0.0);
        for (i, x) in [-5.5f32, -4.3, -3.1, 3.1, 4.3, 5.5].into_iter().enumerate() {
            w.set.candles.push(Candles { at: v3(x + 0.12 * w.rng.signed(), WALK, WALK_Z - 0.40), burn: 0.0, lit: false, look: (i as f32 * 0.37).fract() });
        }
        for at in [v3(-1.9, 0.0, 4.4), v3(2.3, 0.0, 4.9), v3(-5.6, 0.0, 3.6), v3(5.6, 0.0, 3.9), v3(1.9, 0.0, 0.3), v3(-2.6, 0.0, -0.6)] {
            let look = w.rng.unit();
            w.set.candles.push(Candles { at, burn: 0.0, lit: false, look });
        }
        for (i, x) in [-5.9f32, -3.1, -1.6, 2.2, 3.4, 6.0].into_iter().enumerate() {
            let at = v3(x, if i % 2 == 0 { 7.15 } else { 10.75 }, if i % 2 == 0 { 7.9 } else { 5.05 });
            let look = w.rng.unit();
            w.crows.push(Crow::new(at, look));
        }
        // The king, his bride, an angel, Death, and somebody she knows.
        let mut order = [Who::Gent, Who::Lady, Who::Angel, Who::Reaper];
        for i in (1..order.len()).rev() {
            order.swap(i, w.rng.below(i + 1));
        }
        for (i, who) in order.into_iter().chain([Who::Girl]).enumerate() {
            let mut b = Body::new(who, self.doll_at(i), PI);
            b.doll = true;
            match who {
                Who::Gent => b.worn.push(Extra::Crown),
                Who::Angel => b.worn.push(Extra::Wings),
                Who::Reaper => b.size = 1.18,
                Who::Girl => {
                    b.worn = w.girl.worn.clone();
                    b.pose = Pose::Lift;
                }
                _ => {}
            }
            let at = b.at;
            b.place(at, PI);
            self.dolls.push(b);
        }
        self.works = Some(works);
        self.shot = Shot::Enter;
        w.cam.side = self.side;
        self.cut(w);
    }

    fn welcome(&self) -> bool {
        false
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let hit = a.beat || a.kick;
        let left = t.to_peak();
        self.rest += dt;
        self.jerk *= (-dt / 0.16).exp();
        if hit {
            self.jerk = 1.0;
        }
        // What was drawn with her last time is where the pendulum still is.
        self.now.swing = self.swing;

        // The lever.
        let pulled = match &mut self.go {
            None => {
                let there = w.girl.walk_to(LEVER + v3(0.62, 0.0, -0.25), 1.7, dt);
                w.girl.gaze = Some(if there { LEVER + V3::UP } else { DIAL });
                w.heel(dt);
                if there {
                    self.at_lever += dt;
                    w.girl.goal_yaw = -1.25;
                    w.girl.hold[0] = Some(LEVER + v3(-0.55 + 1.1 * self.now.lever, 1.05, 0.0).unit() * 1.2);
                }
                let ready = self.at_lever > 0.5 || t.since() > 3.6;
                let now = ready && (hit || self.at_lever > 1.3) || left < 1.2;
                if now {
                    self.go = Some(0.0);
                    self.way = left.max(0.3);
                }
                now
            }
            Some(g) => {
                *g += dt;
                false
            }
        };
        if pulled {
            w.cam.shake = 0.6;
            w.gust = 0.8;
            for c in &mut w.crows {
                let seat = c.at;
                c.startle(&mut w.rng, Some(seat));
            }
            // The first wheels wake up; when we see her again she stands on the walk.
            self.shot = Shot::Wheels;
            self.next = Some(Shot::Hero);
            self.side = -1.0;
            self.cut(w);
        }
        let g = self.go.unwrap_or(0.0);
        let runs = self.go.is_some();
        ease(&mut self.now.lever, f32::from(u8::from(runs)), 0.12, dt);

        // Wheels: train after train wakes up on a beat.
        let wild = self.twelve.map_or(0.0, |s| smoothstep(0.0, 0.4, s));
        for (i, r) in self.trains.iter_mut().enumerate() {
            let due = [0.0f32, 0.35, 0.8, 1.3][i];
            if runs && !r.on && (g > due && hit || g > due + 0.8) {
                r.on = true;
                let at = [v3(5.6, 4.0, 7.6), v3(-5.4, 5.2, 7.6), v3(3.5, 1.2, 2.6), v3(-4.6, 1.3, 1.6)][i];
                w.bits.burst(&mut w.rng, Bit::Splinter, at, 2.6, 16, 1.6, |_| ink(120, 112, 118));
                w.bits.burst(&mut w.rng, Bit::Puff, at, 1.6, 10, 1.6, |_| ink(120, 114, 126));
                w.bits.burst(&mut w.rng, Bit::Spark, at, 3.4, 18, 0.9, |_| shine(255, 206, 120));
            }
            if r.on {
                let way = [1.0f32, -1.0, 1.0, -1.0][i];
                let tooth = TAU / [17.0f32, 15.0, 13.0, 17.0][i];
                if hit {
                    r.goal += way * tooth * (1.0 + wild);
                }
                r.goal += way * dt * (0.05 + 0.22 * a.loud) * (1.0 + 1.6 * wild);
            }
            self.now.trains[i] = r.turn.step(r.goal, 3.6, 0.30, dt);
        }
        if let (Some(works), true) = (&self.works, hit && runs && a.loud > 0.35) {
            // Iron on iron.
            let i = [1usize, 2, 3, 5, 6, 7][w.rng.below(6)];
            if let Ok(j) = works.wheels[i].by {
                let (p, q) = (&works.wheels[j], &works.wheels[i]);
                let at = p.at.to(q.at, p.n as f32 / (p.n + q.n) as f32) - v3(0.0, 0.0, 0.15);
                w.bits.burst(&mut w.rng, Bit::Spark, at, 2.6, 9, 0.7, |r| if r > 0.5 { shine(255, 224, 150) } else { shine(255, 160, 80) });
            }
        }

        // The hands: a quarter of an hour in the time that is left until the big moment.
        if runs && (hit || left < 0.05) {
            self.minutes.v += 0.6;
        }
        let goal = match self.twelve {
            None if runs => -15.0 * (left / self.way).clamp(0.0, 1.0),
            None => -15.0,
            Some(s) => 0.9 * (s - 7.0).max(0.0),
        };
        // It goes in little jumps, like every big clock.
        let goal = if self.twelve.is_none() && left > 0.4 { (goal * 2.0).floor() * 0.5 } else { goal };
        self.now.minutes = self.minutes.step(goal, 4.2, 0.34, dt);
        self.now.sunk = smoothstep(0.0, 1.0, g / 26.0);

        // The pendulum obeys gravity; the works give back what the air takes.
        if runs {
            const PULL: f32 = 12.5 / 8.2;
            let wide = 0.44 + 0.16 * a.loud + 0.08 * wild;
            let have = 0.5 * self.speed * self.speed + PULL * (1.0 - self.swing.cos());
            let want = PULL * (1.0 - wide.cos());
            let push = self.speed.signum() * (want - have) * 1.4 + if hit { 0.35 * self.speed.signum() * a.bass } else { 0.0 };
            self.speed += (-PULL * self.swing.sin() + push) * dt;
            self.swing += self.speed * dt;
        }

        // Midnight.
        if self.twelve.is_none() && runs && left < 0.02 {
            self.twelve = Some(0.0);
            self.rest = 9.0;
            w.white = 0.75;
            w.flare = 1.4;
            w.gust = 1.0;
            w.cam.shake = 1.0;
            w.glow_up = 1.0;
            w.turn_to(sky::TWELVE, 1.6);
            for c in &mut w.crows {
                let seat = c.at;
                c.startle(&mut w.rng, Some(seat));
            }
            if self.shot != Shot::Hero {
                self.shot = Shot::Hero;
                self.cut(w);
            }
        }
        if let Some(s) = &mut self.twelve {
            *s += dt;
        }
        if self.twelve.is_some() && self.struck < 12 && (hit && self.rest > 0.30 || self.rest > 1.1) {
            self.strike(w, a.bass);
        }
        for (i, b) in self.bells.iter_mut().enumerate() {
            if hit && self.struck == 12 {
                b.v += 0.55 * a.bass * if b.v >= 0.0 { 1.0 } else { -1.0 };
            }
            b.step(0.0, [0.52, 0.44, 0.60][i], 0.045, dt);
            b.x = b.x.clamp(-1.1, 1.1);
            self.now.bells[i] = b.x;
        }
        for i in 0..12 {
            self.flash[i] *= (-dt / 0.45).exp();
            let to = if i < self.struck { 0.78 + 0.45 * w.level(i * 2 + 1) + 1.1 * self.flash[i] } else { 0.05 };
            ease(&mut self.now.digits[i], to, 0.05, dt);
        }
        let glass = if self.twelve.is_some() { 0.74 + 0.16 * a.pulse + 0.35 * self.flash.iter().fold(0.0f32, |m, v| m.max(*v)) } else if runs { 0.56 + 0.10 * a.pulse } else { 0.40 };
        ease(&mut self.now.glass, glass, 0.08, dt);

        for (i, c) in w.set.candles.iter_mut().enumerate() {
            c.lit |= runs && g > 0.4 + 0.16 * i as f32;
        }
        // Dust in the light.
        if w.rng.rate(11.0, dt) {
            let z = w.rng.range(0.0, 7.0);
            let at = v3(w.rng.signed() * 5.0, w.rng.range(0.3, 7.0), z);
            w.bits.add(&mut w.rng, Bit::Mote, at, V3::ZERO, 4.0, shine(140, 154, 170));
        }

        // She waits on the walk, and then she takes the way through the air.
        let end = t.left();
        if runs && !self.rides && !self.off {
            w.girl.hold = [None; 2];
            if g > 0.5 && w.girl.at.y < 0.5 {
                w.girl.place(v3(-4.9, WALK, WALK_Z - 0.05), 1.2);
            }
            if w.girl.at.y > 0.5 {
                let there = w.girl.walk_to(v3(-3.1, WALK, WALK_Z - 0.05), 0.9, dt);
                w.girl.pose = if there { Pose::Lift } else { Pose::Stand };
                if there {
                    w.girl.goal_yaw = -0.35;
                }
                w.girl.gaze = Some(DIAL + v3(0.0, 1.5, 0.0));
            } else {
                w.girl.gaze = Some(DIAL);
            }
            let ripe = g > 2.4 && (left < 4.5 || g > 6.0);
            if ripe && end > 8.0 && (w.cam.age > 1.6 && hit || left < 1.0) {
                self.rides = true;
                w.girl.pose = Pose::Sit(0.45);
                self.shot = Shot::Ride;
                self.cut(w);
            }
        }
        if self.rides {
            if end < 5.4 && self.twelve.is_some() {
                // The last beats belong to her and her double.
                self.rides = false;
                self.off = true;
                w.girl.place(v3(self.dir * 3.5, WALK, WALK_Z - 0.05), PI);
                self.shot = Shot::Dolls;
                self.cut(w);
            } else {
                let (mid, up) = Works::disc_at(self.swing);
                let turn = Turn::roll(-self.swing).then(&Turn::yaw(PI));
                // On the edge of the disc, one hand on the rod.
                let seat = mid + up * (DISC + 0.02) + turn.x * 0.17 + turn.z * 0.03;
                w.girl.pose = Pose::Sit(0.45);
                w.girl.seat(seat + turn.of(v3(0.0, 0.975 - 0.55, 0.0)), turn);
                w.girl.hold = [None, None];
                let grip = mid + up * (DISC + 0.72) + turn.z * 0.04;
                w.girl.hold[0] = Some(grip);
                w.girl.gaze = Some(v3(self.speed * 6.0, 2.5, 0.0));
                w.girl.smile = 1.0;
            }
        }
        if self.off {
            w.girl.hold = [None; 2];
            w.girl.pose = Pose::Lift;
            let me = self.dolls.last().map_or(DIAL, |d| d.eyes());
            w.girl.gaze = Some(me);
            let d = me - w.girl.at;
            // Turned to her double, but the lens still sees her face.
            let yaw = d.x.atan2(d.z);
            w.girl.goal_yaw = yaw + (PI * d.x.signum() - yaw) * 0.30;
        }

        // The cat hunts the shadow of the pendulum over the floor.
        if runs {
            let (mid, _) = Works::disc_at(self.swing);
            let spot = v3(mid.x * 0.92, 0.0, mid.z - mid.y * FALL);
            let near = (w.cat.at - spot).flat().len();
            if hit && near < 1.6 && near > 0.4 && !w.cat.leaps() && w.rng.chance(0.4) {
                w.cat.leap_to(spot + v3(self.speed * 0.8, 0.0, 0.0));
            } else {
                w.cat.walk_to(spot, 3.4, dt);
            }
            w.cat.gaze = Some(spot);
        }

        // Souls ride on the big wheel like on a fair.
        if let Some(works) = &self.works {
            let i = if self.side > 0.0 { 0 } else { 4 };
            let wheel = &works.wheels[i];
            w.flock = if runs { Flock::Wheel(wheel.at - v3(0.0, 0.0, 0.35), wheel.n as f32 * 0.1 + 0.12, works.angle(i, &self.now)) } else { Flock::Train };
        }

        self.step_dolls(w, t, hit);

        // Light on the floor with all its shadows.
        let mut more: Vec<(V3, V3, f32)> = Vec::new();
        for (at, up) in self.dolls.iter().filter(|d| d.at.x.abs() < 6.4).map(|d| (d.at, d.size)).chain([(w.girl.bones.foot[0].at, 1.0)]) {
            more.push((at, at + V3::UP * (1.25 * up), 0.20));
            more.push((at + V3::UP * (1.5 * up), at + V3::UP * (1.6 * up), 0.13));
        }
        if self.rides {
            let b = &w.girl.bones;
            more.push((b.hips.at, b.chest.of(v3(0.0, 0.3, 0.0)), 0.17));
            more.push((b.head.at, b.head.at, 0.15));
        }
        if let Some(works) = &mut self.works {
            works.cast(&self.now, &more);
        }

        // Pictures.
        let calm = if self.next.is_some() { 1.7 } else if self.struck < 12 && self.twelve.is_some() { 3.0 } else { 3.6 };
        if w.cam.due(a, calm) && self.go.is_some() {
            self.pick(w);
        }
        self.film(w, t);
    }

    fn end(&mut self, w: &mut World) {
        w.sky.moon = self.moon;
        w.clock = 1.0;
        w.hours = (self.now.minutes / 60.0).max(0.0);
        w.girl.hold = [None; 2];
        w.girl.pose = Pose::Stand;
        w.girl.smile = 0.0;
        w.girl.gaze = None;
        let at = w.girl.at.flat();
        w.girl.place(at, 0.0);
        w.cat.gaze = None;
        w.flock = Flock::Train;
        for i in 0..3 {
            w.free(at + v3(i as f32 - 1.0, 1.2, 0.5), GOLD);
        }
        w.go_home();
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        let k = self.now.glass;
        let hot = self.now.digits.iter().sum::<f32>() / 12.0;
        for x in [-2.6f32, 2.6] {
            out.push(Lamp { at: v3(x, 5.0, 7.0), reach: 8.6, color: [(0.70 + 0.5 * hot) * k, 0.78 * k, 0.96 * k] });
        }
        // The bells catch the light of every stroke.
        let flash = self.flash.iter().fold(0.0f32, |m, v| m.max(*v));
        out.push(Lamp { at: v3(0.2, 7.0, -1.2), reach: 6.8, color: [0.95, 0.72, 0.42].map(|v: f32| v * (0.30 + 0.9 * flash + 0.4 * hot)) });
        // An old lamp at the beams above the door.
        out.push(Lamp { at: v3(0.4, 5.6, -0.6), reach: 9.5, color: [0.62, 0.42, 0.28].map(|v: f32| v * (0.72 + 0.35 * w.level(4) + 0.4 * hot)) });
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        let Some(works) = &self.works else { return };
        let skins = &w.kit.skins;
        works.draw(p, skins, &self.now, &|i| w.level(i), w.time);
        for (i, b) in self.dolls.iter().enumerate() {
            if self.doll_at(i).x.abs() > 6.7 {
                continue;
            }
            p.mesh(&works.stand, &Place::new(b.at - V3::UP * 0.13, Turn::yaw(b.yaw)), skins);
            p.tint = [1.30, 1.22, 1.14];
            b.draw(p, skins);
            if b.who == Who::Reaper {
                let lead = b.front() * 0.4 - b.right();
                p.mesh(&w.kit.scythe, &held(b.palm(0), b.palm(1), lead, b.size), skins);
            }
            p.tint = [1.0; 3];
            if b.who == Who::Girl {
                p.glow = 0.7 + 0.5 * w.pulse;
                w.draw_lantern(p, b.palm(1) - V3::UP * 0.16);
                p.glow = 1.0;
            }
        }
    }

    fn ground(&self, p: &mut Painter, _: &World) {
        let Some(works) = &self.works else { return };
        let g = Grain::get();
        let k = 3.4 * self.now.glass;
        p.ground(30.0, |x, z| {
            // Old boards along the room, some darker than others.
            let id = (x * 3.2 + 40.0).floor();
            let end = z * 0.5 + 0.37 * id;
            let edge = (x * 3.2 + 40.0).fract() < 0.07 || end.rem_euclid(1.0) < 0.012;
            let fine = g.at((x * 40.0) as i32 + 300, (z * 9.0) as i32 + 70);
            let v = if edge { 0.05 } else { 0.20 + 0.10 * (id * 0.618 + end.floor() * 0.37).rem_euclid(1.0) + 0.16 * fine };
            let l = works.on_floor(x, z);
            Some([v * 1.02 * (1.0 + k * l[0]), v * 0.90 * (1.0 + k * l[1]), v * 0.82 * (1.0 + 1.1 * k * l[2])])
        });
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        let k = self.now.glass;
        // Beams through the panes, down into the room.
        for i in 0..5 {
            let x = (i as f32 - 2.0) * 1.55;
            let y = DIAL.y + [0.4f32, 1.9, 2.6, 1.7, 0.2][i];
            let l = 0.05 + 0.10 * w.level(i * 3 + 2) * k;
            p.shaft(v3(x, y, DIAL.z - 0.4), 0.62, v3(x * 0.96, y - 5.6, DIAL.z - 0.4 - 5.6 * FALL), 0.80, shine(150, 176, 200), l);
        }
        // Rings of light run over the glass after every stroke.
        for (i, f) in self.flash.iter().enumerate() {
            if *f > 0.03 {
                let a = (i + 1) as f32 / 12.0 * TAU;
                let at = DIAL + v3(a.sin(), a.cos(), 0.0) * 3.4 - v3(0.0, 0.0, 0.25);
                p.halo(at, 0.9 + 2.2 * (1.0 - f), shine(255, 190, 100), 0.95 * f);
            }
        }
        for i in 0..self.struck {
            let a = (i + 1) as f32 / 12.0 * TAU;
            let at = DIAL + v3(a.sin(), a.cos(), 0.0) * 3.4 - v3(0.0, 0.0, 0.25);
            p.halo(at, 0.75, shine(255, 160, 80), 0.16 + 0.26 * w.level(i * 2 + 1));
        }
    }
}

impl Clock {
    fn step_dolls(&mut self, w: &mut World, t: &Tick, hit: bool) {
        let (dt, a) = (t.dt, t.audio);
        // Her double stops right beside her when everything is over.
        let last = self.dolls.len().saturating_sub(1) as f32;
        let goal = 7.3 + GAP * last + 2.0;
        if self.twelve.is_some_and(|s| s > 0.5) && hit {
            let time = (t.left() - 4.6).max(0.5);
            self.rail_goal = (self.rail_goal + ((goal - self.rail_goal) / time * 0.5).clamp(0.0, 1.0)).min(goal);
            self.turned += 1.0;
        }
        self.rail.step(self.rail_goal, 2.6, 0.42, dt);
        let (jerk, turned) = (self.jerk, self.turned);
        let here = (w.girl.eyes(), self.off);
        for i in 0..self.dolls.len() {
            let at = self.doll_at(i);
            let b = &mut self.dolls[i];
            // Two of them turn on the beat, all others nod, swing or spread their wings.
            let spin = turned * PI * 0.25;
            let k = 1.0 - (1.0 - jerk).powi(2);
            match b.who {
                Who::Lady => b.goal_yaw = PI + spin,
                Who::Gent => {
                    b.goal_yaw = PI - 0.35 * self.dir;
                    b.pose = if (turned as i32 / 2) % 2 == 0 { Pose::Bow(0.7 * k) } else { Pose::Wave };
                }
                Who::Angel => {
                    b.goal_yaw = PI;
                    b.pose = Pose::Float;
                    b.wings = 0.35 + 0.6 * k;
                }
                Who::Reaper => {
                    b.goal_yaw = PI + 0.25 * self.dir;
                    b.pose = Pose::Swing(if turned as i32 % 2 == 0 { 0.15 + 0.7 * k } else { 0.85 - 0.7 * k });
                }
                _ => {
                    b.pose = Pose::Lift;
                    if here.1 {
                        let d = here.0 - b.at;
                        b.goal_yaw = d.x.atan2(d.z);
                        b.gaze = Some(here.0);
                        b.smile = 1.0;
                    } else {
                        b.goal_yaw = PI - 0.5 * self.dir;
                    }
                }
            }
            b.at = at;
            b.floor = at.y;
            if at.x.abs() < 8.5 {
                b.step(dt, a, v3(0.15 * noise1(w.time), 0.0, 0.0));
            }
        }
    }
}
