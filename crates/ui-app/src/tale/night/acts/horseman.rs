//! The rider without a head hunts her down an endless avenue and throws burning pumpkins, until
//! she stops running and lifts her light. After that she rides herself, with ghosts at her side.

use super::Act;
use crate::progress_bar::scene::rng::{ease, noise1, smoothstep, Rng};
use crate::tale::canvas::{ink, shine};
use crate::tale::night::beasts::{Horse, Purr};
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{take, Cam, Take};
use crate::tale::night::figure::{Body, Extra, Pose, Who};
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, Lamp, Painter, Place, Turn, V3};
use crate::tale::night::yard::{Set, Thing, What, MOOR};
use crate::tale::night::{Flock, World, GOLD};
use crate::tale::Tick;

const PI: f32 = std::f32::consts::PI;

struct Ball {
    at: V3,
    vel: V3,
    spin: f32,
}

/// Where a pumpkin burst: burns on for a while.
struct Fire {
    at: V3,
    age: f32,
    look: f32,
}

#[derive(Default)]
pub struct Horseman {
    horse: Option<Horse>,
    rider: Option<Body>,
    /// Distance between the two.
    gap: f32,
    balls: Vec<Ball>,
    fires: Vec<Fire>,
    /// Seconds since the last throw, and the arm that swings.
    since: f32,
    windup: f32,
    lane: f32,
    /// She has stopped running, this long ago.
    stand: Option<f32>,
    /// From which side both are seen; height of the camera and of what it looks at.
    front: f32,
    both: bool,
    view: (f32, f32),
    /// How much of the rider is left.
    there: f32,
    /// He takes a pumpkin for his head and greets instead of falling apart.
    friend: bool,
    /// The pumpkin that rolls to her feet: place and turn.
    roll: Option<(V3, f32)>,
    freed: bool,
    /// Seconds since she sits on the horse, and those who ride with her.
    ride: Option<f32>,
    ghosts: Vec<Ghost>,
    /// Trees that have fallen across the road.
    logs: Vec<f32>,
    /// Where the moon was before, and on which side of the road it hangs now.
    moon: [f32; 2],
    light: f32,
    shot: usize,
}

struct Ghost {
    horse: Horse,
    rider: Body,
    place: V3,
}

/// Shots of the ride, and where the moon hangs in them: 0 = behind her, 1 = in the free third.
const RIDE: [(Take, f32); 7] = [
    (take(PI * 0.5, 4.3, 1.0, 1.6).lens(1.0).moves(0.03, 0.0, 0.0), 0.92),
    (take(PI * 0.53, 4.9, 0.40, 2.05).lens(1.1).moves(0.0, 0.0, 0.0), 0.05),
    (take(PI - 0.34, 4.9, 0.6, 1.85).lens(1.1).moves(0.05, 0.0, 0.0), 0.12),
    (take(0.24, 5.0, 2.9, 1.7).lens(1.05).moves(0.04, 0.0, 0.0), 0.95),
    (take(PI - 0.62, 4.6, 2.3, 2.25).lens(1.75).moves(0.06, 0.0, 0.0), 0.90),
    (take(PI * 0.62, 8.6, 1.4, 2.0).lens(1.25).moves(0.03, 0.0, 0.3), 0.95),
    (take(0.16, 3.9, 1.0, 1.9).lens(1.0).moves(0.05, 0.0, 0.0), 1.0),
];

/// How far `z` is behind the nearest copy of `l` on the road that repeats itself.
fn past(z: f32, l: f32) -> f32 {
    (z - l + 0.5 * MOOR).rem_euclid(MOOR) - 0.5 * MOOR
}

/// Height above the road at `z`, and how far the horse has turned up (or down) in its jump.
fn jump(logs: &[f32], z: f32) -> (f32, f32) {
    const HALF: f32 = 3.1;
    logs.iter().map(|l| past(z, *l) / HALF).find(|d| d.abs() < 1.0).map_or((0.0, 0.0), |d| (1.30 * (1.0 - d * d), -0.42 * d))
}

/// She looks ahead along z; he comes from behind.
const HUNT: [Take; 7] = [
    take(PI - 0.16, 3.6, 1.35, 1.35).moves(0.02, 0.0, 0.0),
    take(PI + 0.34, 4.6, 0.55, 1.35).moves(-0.03, 0.03, 0.0),
    take(PI - 0.42, 5.8, 2.3, 1.2).moves(0.03, 0.0, 0.12),
    take(0.26, 4.4, 1.9, 1.3).moves(0.02, 0.0, 0.0),
    take(PI * 0.62, 5.6, 1.0, 1.2).moves(0.06, 0.0, 0.0),
    take(PI - 0.10, 8.0, 4.4, 0.9).moves(0.02, 0.0, 0.2),
    take(PI + 0.22, 2.4, 1.6, 1.42).moves(0.0, 0.0, 0.0),
];
/// Around the rider.
const BEAST: [Take; 4] = [
    take(PI * 0.70, 5.2, 0.7, 1.65).moves(0.05, 0.02, 0.0),
    take(PI * 0.55, 6.0, 1.3, 1.55).moves(0.06, 0.0, 0.0),
    take(PI * 0.62, 4.4, 1.7, 1.75).moves(-0.04, 0.0, 0.0),
    take(0.42, 6.0, 2.9, 1.5).moves(0.04, 0.0, 0.0),
];
const AFTER: [Take; 4] = [take(PI - 0.5, 3.0, 1.2, 1.15).moves(0.05, 0.0, 0.0), take(0.16, 4.2, 2.0, 1.3), take(PI * 0.5, 4.0, 1.0, 1.1).moves(0.05, 0.0, 0.0), take(PI - 0.3, 5.4, 3.0, 0.8).moves(0.05, 0.0, 0.0)];

impl Act for Horseman {
    fn begin(&mut self, w: &mut World, _: &Tick) {
        let mut rng = Rng::new(w.rng.unit(), 0x4025);
        w.enter(Set::avenue(&mut rng));
        w.turn_to(sky::TEMPEST, 0.1);
        w.wind = v3(1.6, 0.0, 0.4);
        w.rain = 0.8;
        w.posts_from = -900.0;
        w.posts = 1.0e6;
        w.posts_now = 1.0e6;
        self.friend = w.rng.chance(0.4);
        self.there = 1.0;
        self.gap = 12.0;
        self.since = 1.0;
        w.arrive(V3::ZERO, 0.0);
        w.girl.sings = false;
        let horse = Horse::new(v3(0.3, 0.0, -self.gap), 0.0);
        self.rider = Some(Body::new(Who::Rider, horse.at, 0.0));
        self.horse = Some(horse);
        w.cat.mood = Purr::Walk;
        w.cam.side = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
        w.cam.cut(take(PI - 0.22 * w.cam.side, 5.2, 1.5, 1.5).moves(0.0, 0.0, 0.25));
        w.lightning();
    }

    fn welcome(&self) -> bool {
        false
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        if self.ride.is_some() {
            self.gallop(w, t);
            return;
        }
        if w.pumpkin && self.roll.is_none() && self.stand.is_some_and(|s| s > 4.9) && t.left() > 5.0 {
            self.mount(w, t);
            self.gallop(w, t);
            return;
        }
        let (Some(horse), Some(rider)) = (&mut self.horse, &mut self.rider) else { return };
        self.since += dt;
        for f in &mut self.fires {
            f.age += dt;
        }
        self.fires.retain(|f| f.age < 9.0);
        // Lightning comes with the drops, and now and then with a snare.
        if a.drop > 0.0 || a.snare && w.rng.chance(0.10 + 0.10 * a.heat) && w.sky.bolt.is_none() {
            w.lightning();
        }

        if self.stand.is_none() && t.to_peak() < 0.15 {
            self.stand = Some(0.0);
            self.gap = self.gap.clamp(3.9, 4.6);
            horse.rears = true;
            w.lightning();
            w.white = 0.7;
            w.flare = 1.4;
            w.cam.shake = 1.0;
            w.cam.side = -w.cam.side;
            // Both of them, from below.
            self.front = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
            w.cam.cut(BEAST[0]);
            // Nobody sees in the flash how the trees between them and the lens disappear.
            let mid = w.girl.at.z - 0.5 * self.gap;
            let front = self.front;
            w.set.things.retain(|g| matches!(g.what, What::Tuft(_)) || !(g.at.x * -front > 0.5 && g.at.x.abs() < 9.0 && (g.at.z - mid).abs() < 6.0));
        }
        match &mut self.stand {
            None => {
                // The loud parts bring him closer.
                let want = 8.4 - 3.4 * a.loud * smoothstep(0.0, 9.0, t.since()) - 1.2 * a.heat;
                ease(&mut self.gap, want, 1.6, dt);
                let speed = 3.15 + 0.35 * a.pulse;
                // She dodges what comes flying.
                if let Some(b) = self.balls.iter().find(|b| b.at.z < w.girl.at.z + 1.0) {
                    let side = if b.at.x > w.girl.at.x { -1.0 } else { 1.0 };
                    ease(&mut self.lane, 0.75 * side, 0.35, dt);
                } else {
                    ease(&mut self.lane, 0.35 * noise1(w.time * 0.5), 0.8, dt);
                }
                let to = v3(self.lane, 0.0, w.girl.at.z + 3.0);
                w.girl.walk_to(to, speed, dt);
                w.girl.pose = Pose::Stand;
                let back = noise1(w.time * 0.55) > 0.15;
                w.girl.gaze = back.then_some(rider.bones.chest.at);
                let to = w.girl.at + v3(-0.75 * w.cam.side, 0.0, 1.5 + 0.5 * noise1(w.time * 0.4));
                w.cat.walk_to(to, 4.4, dt);
                // The rider throws.
                let due = a.drop > 0.0 || self.since > 2.6 - 1.4 * a.heat && (a.snare || a.beat);
                if due && self.windup <= 0.0 && t.since() > 2.2 && self.balls.len() < 3 {
                    self.windup = 0.42;
                }
                if self.windup > 0.0 {
                    let old = self.windup;
                    self.windup -= dt;
                    if old > 0.14 && self.windup <= 0.14 {
                        self.since = 0.0;
                        let from = rider.palm(0);
                        // It lands beside her, a little ahead.
                        let to = w.girl.at + v3(w.rng.signed() * 1.3, 0.0, 2.2 + 1.6 * w.rng.unit());
                        let secs = 0.95;
                        let vel = (to - from) * (1.0 / secs) + V3::UP * (0.5 * 9.8 * secs);
                        self.balls.push(Ball { at: from, vel, spin: w.rng.unit() * 6.0 });
                    }
                }
            }
            Some(s) => {
                *s += dt;
                let s = *s;
                w.girl.halt(dt);
                w.girl.gaze = Some(rider.bones.chest.at);
                ease(&mut w.rain, 0.0, 2.5, dt);
                if s < 3.6 {
                    w.girl.goal_yaw = PI;
                    w.girl.pose = Pose::Lift;
                    w.flare = w.flare.max(0.75 * smoothstep(3.4, 0.4, s) + 0.25 * a.pulse);
                    w.cat.mood = Purr::Hiss;
                    let d = horse.at - w.cat.at;
                    w.cat.yaw = d.x.atan2(d.z);
                    w.cat.gaze = Some(rider.bones.chest.at);
                } else {
                    w.cat.mood = if w.cat.mood == Purr::Hiss { Purr::Sit } else { w.cat.mood };
                    w.cat.gaze = None;
                }
                if s > 2.0 {
                    horse.rears = false;
                }
                if self.friend {
                    // He puts the pumpkin where his head should be, and greets.
                    if s > 2.0 && self.roll.is_none() && !w.pumpkin {
                        self.roll = Some((rider.palm(1), 0.0));
                        w.turn_to(sky::VIGIL, 4.0);
                    }
                } else if s > 1.5 {
                    if self.there > 0.99 {
                        let at = rider.bones.chest.at;
                        w.bat_cloud(at, 34);
                        w.gust = 1.0;
                        w.turn_to(sky::VIGIL, 5.0);
                        self.roll = Some((rider.palm(0), 0.0));
                        w.bits.burst(&mut w.rng, Bit::Ember, at, 3.0, 60, 2.2, |_| shine(255, 130, 60));
                    }
                    self.there = (self.there - dt * 0.8).max(0.0);
                }
                // The pumpkin falls and rolls to her feet.
                if let Some((at, turn)) = &mut self.roll {
                    let to = w.girl.at + w.girl.front() * 0.55;
                    let d = (to - *at).flat();
                    let step = d.unit() * (d.len() * 2.4 + 0.2).min(3.6) * dt;
                    *at += step;
                    at.y = (at.y - 4.0 * dt).max(0.13);
                    *turn += step.len() / 0.15;
                    if d.len() < 0.12 && !w.pumpkin {
                        w.girl.pose = Pose::Kneel;
                        w.girl.hold[0] = Some(*at);
                        self.since += dt;
                        if s > 4.2 {
                            w.pumpkin = true;
                            w.flare = 0.7;
                            w.girl.hold[0] = None;
                            let at = *at;
                            w.bits.burst(&mut w.rng, Bit::Spark, at + V3::UP * 0.3, 1.6, 26, 1.2, |_| shine(255, 190, 90));
                            self.roll = None;
                            for i in 0..3 {
                                w.free(horse.at + v3(i as f32 * 0.5 - 0.5, 1.4, 0.0), GOLD);
                            }
                            self.freed = true;
                        }
                    }
                }
                if w.pumpkin && s > 4.2 {
                    if w.posts_from > -800.0 {
                        w.posts_from = -900.0;
                    }
                    w.girl.gaze = None;
                    w.girl.pose = if s < 6.4 { Pose::Lift } else { Pose::Stand };
                    if s > 6.2 {
                        let to = w.girl.at + v3(-0.2 * w.girl.at.x, 0.0, 3.0);
                        w.girl.walk_to(to, 1.05, dt);
                        w.cat.mood = if w.cat.mood == Purr::Sit { Purr::Walk } else { w.cat.mood };
                        w.heel(dt);
                    }
                }
            }
        }
        if w.girl.sings != self.stand.is_some() {
            w.girl.sings = self.stand.is_some();
        }

        // Horse and rider.
        horse.speed = if self.stand.is_none() { 5.6 } else { (horse.speed - dt * 9.0).max(0.0) };
        if self.stand.is_none() {
            horse.at = v3(0.55 * noise1(w.time * 0.35 + 9.0), 0.0, w.girl.at.z - self.gap);
        } else if self.friend && self.stand.is_some_and(|s| s > 6.8) {
            // Rides off into the fog.
            horse.speed = 2.0;
            horse.yaw += (PI - horse.yaw) * (1.0 - (-dt / 0.7).exp());
            horse.at += v3(horse.yaw.sin(), 0.0, horse.yaw.cos()) * (2.6 * dt);
        }
        w.posts_from = if self.stand.is_none() { horse.at.z + 1.5 } else { w.posts_from };
        horse.step(dt, w.wind);
        let (at, turn) = horse.saddle();
        rider.seat(at, turn);
        rider.pose = Pose::Ride;
        let up = rider.bones.chest.of(v3(-0.42, 0.62, -0.15));
        let ahead = rider.bones.chest.of(v3(-0.30, 0.30, 0.62));
        rider.hold[0] = if self.windup > 0.14 {
            Some(rider.bones.chest.of(v3(-0.36, 0.70, -0.42)))
        } else if self.windup > 0.0 || self.since < 0.25 && self.stand.is_none() {
            Some(ahead)
        } else {
            Some(up)
        };
        let hail = self.friend && self.stand.is_some_and(|s| s > 2.6);
        if hail {
            rider.hold[0] = Some(rider.bones.chest.of(v3(-0.30, 0.55 + 0.10 * (w.time * 4.0).sin(), 0.18)));
        }
        let wind = w.wind - v3(0.0, 0.0, horse.speed * 0.9);
        rider.step(dt, a, wind);
        if horse.speed > 1.0 && w.rng.rate(18.0, dt) {
            // Sparks under the hooves.
            let at = horse.at + v3(w.rng.signed() * 0.3, 0.04, w.rng.signed() * 0.7);
            let vel = v3(w.rng.signed(), 1.0 + w.rng.unit(), -1.5);
            w.bits.add(&mut w.rng, Bit::Spark, at, vel, 0.5, shine(255, 180, 90));
        }
        if w.rng.rate(9.0, dt) {
            let n = horse.nostrils();
            w.bits.add(&mut w.rng, Bit::Puff, n, v3(0.0, 0.1, 0.8), 0.7, ink(150, 162, 172));
        }

        // What flies, and where it falls.
        let mut hits = Vec::new();
        for b in &mut self.balls {
            b.vel.y -= 9.8 * dt;
            b.at += b.vel * dt;
            b.spin += dt * 9.0;
            if w.rng.rate(50.0, dt) {
                let at = b.at + v3(w.rng.signed(), w.rng.signed(), w.rng.signed()) * 0.1;
                w.bits.add(&mut w.rng, Bit::Ember, at, b.vel * 0.15, 0.7, shine(255, 160, 60));
            }
            if b.at.y < 0.12 {
                hits.push(v3(b.at.x, 0.0, b.at.z));
            }
        }
        self.balls.retain(|b| b.at.y >= 0.12);
        for at in hits {
            w.cam.shake = w.cam.shake.max(0.8);
            w.flare = w.flare.max(0.35);
            let look = w.rng.unit();
            self.fires.push(Fire { at, age: 0.0, look });
            let up = at + V3::UP * 0.2;
            w.bits.burst(&mut w.rng, Bit::Spark, up, 5.0, 46, 0.9, |r| if r > 0.5 { shine(255, 210, 110) } else { shine(255, 120, 50) });
            w.bits.burst(&mut w.rng, Bit::Splinter, up, 3.4, 22, 1.8, |r| if r > 0.4 { ink(214, 102, 40) } else { ink(120, 60, 36) });
            w.bits.burst(&mut w.rng, Bit::Puff, up, 1.0, 10, 1.4, |_| ink(70, 62, 66));
        }

        // Pictures: mostly she with him behind her, sometimes the beast itself.
        match self.stand {
            Some(s) if s < 5.4 => {
                let (at, to) = (w.girl.at, horse.at);
                let (a, b) = if self.front > 0.0 { (at, to) } else { (to, at) };
                let (shift, h) = (w.shift, w.h);
                w.cam.pair(dt, a, b, 0.55 + 0.05 * s, 1.45 - 0.09 * (s - 2.0).max(0.0), 1.12, self.front, shift, h);
            }
            Some(_) => {
                if w.cam.side.abs() < 0.9 {
                    w.cam.side = if w.cam.side < 0.0 { -1.0 } else { 1.0 };
                    w.cam.cut(AFTER[0]);
                }
                w.film(t, &AFTER, 4.6);
            }
            None => {
                if w.cam.due(a, 3.0) {
                    self.both = !self.both && w.rng.chance(0.42);
                    if self.both {
                        self.front = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
                        w.cam.cut(BEAST[1]);
                        self.view = (w.rng.range(0.5, 1.9), w.rng.range(1.2, 1.5));
                    } else if w.cam.side.abs() < 0.9 {
                        w.cam.side = 1.0;
                    }
                }
                if self.both {
                    // Side by side with them, both in the picture.
                    let (at, to) = (w.girl.at, horse.at);
                    let (l, r) = if self.front > 0.0 { (at, to) } else { (to, at) };
                    let (shift, h) = (w.shift, w.h);
                    w.cam.pair(dt, l, r, self.view.0, self.view.1, 1.2, self.front, shift, h);
                } else {
                    let on_beast = w.cam.count % 3 == 2;
                    let (at, list): (V3, &[Take]) = if on_beast { (horse.at, &BEAST) } else { (w.girl.at, &HUNT) };
                    w.film_at(t, at, 0.0, list, 3.0);
                }
            }
        }
    }

    fn end(&mut self, w: &mut World) {
        if self.ride.is_some() {
            w.sky.moon = self.moon;
            w.girl.pose = Pose::Stand;
            w.girl.smile = 0.0;
            w.girl.gaze = None;
            w.cat.gaze = None;
            w.flock = Flock::Train;
            w.bats.clear();
        }
        w.rain = 0.0;
        w.posts_from = -900.0;
        w.pumpkin = true;
        if self.friend {
            w.meet(Who::Rider);
        }
        w.girl.hold = [None; 2];
        w.girl.sings = true;
        if !self.freed {
            for _ in 0..3 {
                let at = w.girl.at + V3::UP;
                w.free(at, GOLD);
            }
        }
        w.go_home();
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        let fire = |k: f32| [1.5 * k, 0.72 * k, 0.24 * k];
        if self.ride.is_some() {
            if let Some(h) = &self.horse {
                out.push(Lamp { at: h.at + v3(0.0, 2.2, 1.6), reach: 6.5, color: fire(0.55 + 0.45 * w.pulse) });
                out.push(Lamp { at: h.at + v3(-self.light * 2.6, 1.9, 1.0), reach: 6.0, color: [0.95, 0.74, 0.80] });
            }
            return;
        }
        for b in &self.balls {
            out.push(Lamp { at: b.at, reach: 4.0, color: fire(0.9) });
        }
        for f in self.fires.iter().rev().take(3) {
            let k = (1.6 * (-f.age / 0.25).exp() + 0.55 * smoothstep(9.0, 5.0, f.age)) * (0.8 + 0.2 * noise1(w.time * 9.0 + f.look * 60.0));
            out.push(Lamp { at: f.at + V3::UP * 0.4, reach: 3.2 + 3.0 * (-f.age / 0.3).exp(), color: fire(k) });
        }
        if let (Some(r), true) = (&self.rider, self.there > 0.4) {
            out.push(Lamp { at: r.palm(0), reach: 3.4, color: fire(0.45 + 0.4 * w.pulse) });
        }
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        let skins = &w.kit.skins;
        let head = |p: &mut Painter, at: V3, turn: Turn, size: f32, glow: f32| {
            p.glow = glow;
            p.mesh(&w.pumpkin_mesh, &Place::sized(at, turn, size), skins);
            p.glow = 1.0;
        };
        if let (Some(horse), Some(rider)) = (&self.horse, &self.rider) {
            p.tint = if self.ride.is_some() { [2.0, 1.85, 2.1] } else { [1.9, 1.85, 1.95] };
            horse.draw(p, skins);
            if self.there > 0.02 {
                p.solid = self.there;
                rider.draw(p, skins);
                p.solid = 1.0;
            }
            // Those who ride along are made of light and air.
            for (i, g) in self.ghosts.iter().enumerate() {
                p.solid = 0.70 * smoothstep(0.0, 0.8, self.ride.unwrap_or(0.0) - 0.25 * i as f32);
                if p.solid > 0.05 {
                    p.tint = [1.5, 3.6, 4.0];
                    g.horse.draw(p, skins);
                    p.tint = [0.7, 1.35, 1.45];
                    g.rider.draw(p, skins);
                }
            }
            p.solid = 1.0;
            p.tint = [1.0; 3];
            let glow = 0.75 + 0.45 * w.pulse;
            let hail = self.friend && self.stand.is_some_and(|s| s > 2.6);
            if hail {
                let c = rider.bones.chest;
                head(p, c.of(v3(0.0, 0.52, 0.02)), c.turn.then(&Turn::roll(0.12 * (w.time * 4.0).sin())), 1.35, glow);
            } else if self.there > 0.9 && self.windup <= 0.14 && self.since > 0.25 && self.roll.is_none() {
                head(p, rider.palm(0) - V3::UP * 0.08, Turn::yaw(rider.yaw), 1.15, glow);
            } else if self.windup > 0.14 {
                head(p, rider.palm(0), Turn::yaw(rider.yaw), 1.15, 1.3);
            }
        }
        for b in &self.balls {
            head(p, b.at, Turn::pitch(b.spin).then(&Turn::roll(b.spin * 0.6)), 1.15, 1.3);
        }
        if let Some((at, turn)) = self.roll {
            if !w.pumpkin {
                head(p, at, Turn::pitch(-turn), 1.1, 0.9 + 0.4 * w.pulse);
            }
        }
        for f in &self.fires {
            // Little fires around the place where it burst.
            let k = smoothstep(9.0, 5.0, f.age) * smoothstep(0.0, 0.15, f.age);
            for i in 0..6 {
                let a = i as f32 * 1.05 + f.look * 6.0;
                let r = 0.16 + 0.34 * (f.look * 13.0 + i as f32 * 0.618).fract();
                let n = ((w.time * 9.0 + i as f32 * 1.7 + f.look * 9.0) as usize) % w.kit.flames.len();
                let tall = (0.16 + 0.24 * (f.look * 7.0 + i as f32 * 0.37).fract()) * k * (0.8 + 0.5 * w.level(i));
                p.card(&w.kit.flames[n], f.at + v3(a.sin() * r, 0.0, a.cos() * r), tall, i % 2 == 0, false);
            }
        }
    }

    fn shadows(&self, p: &mut Painter, w: &World) {
        if let Some(h) = &self.horse {
            w.shadow(p, h.at.flat(), 0.9);
        }
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        let hot = shine(255, 140, 50);
        for b in &self.balls {
            p.halo(b.at, 1.1, hot, 0.75);
        }
        for f in &self.fires {
            let k = smoothstep(9.0, 4.0, f.age);
            p.halo(f.at + V3::UP * 0.25, 0.9 + 2.4 * (-f.age / 0.22).exp(), hot, 0.45 * k + (-f.age / 0.2).exp());
        }
        if let (Some(h), Some(r)) = (&self.horse, &self.rider) {
            // Its eyes are no longer red when she is its friend.
            let hue = if w.pumpkin { shine(255, 206, 110) } else { shine(255, 60, 44) };
            for e in h.eyes() {
                p.halo(e, 0.13 + 0.06 * w.pulse, hue, 0.7);
            }
            if self.there > 0.5 && self.ride.is_none() {
                p.halo(r.palm(0), 0.8 + 0.3 * w.pulse, hot, 0.5);
            }
        }
        for g in &self.ghosts {
            for e in g.horse.eyes() {
                p.halo(e, 0.16 + 0.06 * w.pulse, shine(120, 240, 255), 0.7);
            }
            p.halo(g.horse.at + V3::UP * 1.3, 1.7, shine(60, 190, 220), 0.16 + 0.14 * w.pulse);
        }
    }
}

impl Horseman {
    /// She takes the reins; the dead of the forest want to ride with her.
    fn mount(&mut self, w: &mut World, t: &Tick) {
        self.ride = Some(0.0);
        let z = w.girl.at.z;
        if let Some(h) = &mut self.horse {
            *h = Horse::new(v3(0.0, 0.0, z), 0.0);
            h.speed = 6.0;
        }
        self.balls.clear();
        self.fires.clear();
        self.roll = None;
        self.moon = w.sky.moon;
        self.light = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        let mut rng = Rng::new(w.rng.unit(), 0x7A11);
        w.enter(Set::moor(&mut rng, self.light));
        w.turn_to(sky::HUNT, 0.1);
        w.rain = 0.0;
        w.posts_from = -900.0;
        w.white = 0.5;
        w.flare = 0.8;
        w.gust = 1.0;
        w.cam.shake = 0.7;
        w.wind = v3(0.0, 0.1, -6.0);
        // The first tree lies there after about three seconds, the next one later.
        self.logs = [2.9f32, 6.4].iter().filter(|s| **s < t.left() - 1.2).map(|s| z + 9.2 * s).collect();
        for (i, l) in self.logs.iter().enumerate() {
            // The crown lies on the moor.
            let side = -self.light;
            // Nothing else stands close to it.
            w.set.things.retain(|g| past(g.at.z, *l).abs() > 1.8 || g.at.x.abs() > 4.0);
            let turn = Turn::yaw(0.15 * side).then(&Turn::roll(-side * PI * 0.5));
            w.set.things.push(Thing { what: What::Tree(i % 4), at: v3(3.6 * side, 0.34, *l), turn, size: 1.05, look: 0.4 });
        }
        for i in 0..4 {
            let who = if i % 2 == 0 { Who::Gent } else { Who::Lady };
            let place = v3(3.0 * self.light, 0.0, 0.0);
            let mut horse = Horse::new(place + V3 { x: 0.0, y: 0.0, z }, 0.0);
            horse.phase = 0.23 * i as f32;
            let mut rider = Body::new(who, horse.at, 0.0);
            if who == Who::Gent {
                rider.worn.push(if i == 0 { Extra::Hat } else { Extra::Horns });
            }
            self.ghosts.push(Ghost { horse, rider, place });
        }
        self.shot = 2;
        self.look(w, Some(3));
    }

    /// Another picture. Behind a cut everybody may change places: the ghosts ride where there is
    /// room for them, and the moon hangs where it looks best.
    fn look(&mut self, w: &mut World, which: Option<usize>) {
        let Some(horse) = &self.horse else { return };
        let old = self.shot;
        self.shot = which.unwrap_or_else(|| (old + 1 + w.rng.below(RIDE.len() - 1)) % RIDE.len());
        let (mut shot, moon) = RIDE[self.shot];
        shot.turn *= self.light;
        shot.drift *= self.light;
        // The free third is always the one on the side of the moor.
        w.cam.side = if shot.turn.abs() < 1.0 { -self.light } else { self.light };
        let at = horse.at.flat();
        let (eye, to) = Cam::spot(&shot, 0.0, at, 0.0);
        let free = w.free_side(eye, to, w.cam.side, shot.zoom);
        w.sky.moon = [shot.turn + (free - shot.turn) * moon, 0.25];
        for (g, (turn, far)) in self.ghosts.iter_mut().zip([(0.07f32, 0.0f32), (-0.12, 2.4), (0.15, 4.6), (-0.03, 7.4)]) {
            let a = free + turn;
            let mut to = eye.flat() + v3(a.sin(), 0.0, a.cos()) * (1.35 * shot.far + 1.5 + far) - at;
            to.x = self.light * (to.x * self.light).max(1.9);
            g.place = to;
        }
        w.cam.cut(shot);
    }

    fn gallop(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let (Some(horse), Some(rider), Some(s)) = (&mut self.horse, &mut self.rider, &mut self.ride) else { return };
        *s += dt;
        let s = *s;
        let hit = a.beat || a.kick;
        let (high, up) = jump(&self.logs, horse.at.z);
        // Time is slower as long as nobody touches the ground.
        let end = smoothstep(1.8, 0.2, t.left());
        let pace = (8.4 + 1.8 * a.loud) * (1.0 - 0.55 * smoothstep(0.1, 0.9, high)) * (1.0 - 0.5 * end) * smoothstep(-0.6, 0.5, s);
        let z = horse.at.z + pace * dt;
        let was = horse.at.y;
        horse.at = v3(0.35 * noise1(w.time * 0.4), high, z);
        horse.speed = if high > 0.05 { 1.4 } else { 5.8 };
        horse.step(dt, w.wind * 0.3);
        if high > 0.0 {
            horse.rear.x = up;
        }
        if was > 0.05 && high <= 0.05 || hit && high <= 0.0 && w.rng.chance(0.5) {
            // Hooves hit the road.
            let at = horse.at.flat() + v3(0.0, 0.05, 0.3);
            let n = if was > 0.05 { 34 } else { 8 };
            w.bits.burst(&mut w.rng, Bit::Spark, at, 3.4, n, 0.7, |_| shine(255, 190, 100));
            if was > 0.05 {
                w.cam.shake = 0.8;
                w.bits.burst(&mut w.rng, Bit::Puff, at, 1.6, 12, 1.2, |_| ink(120, 80, 76));
            }
        }
        if w.rng.rate(26.0, dt) {
            let at = v3(w.rng.signed() * 2.4, 0.1 + 2.0 * w.rng.unit(), z + 4.0 + 5.0 * w.rng.unit());
            let vel = v3(w.rng.signed(), 0.6 + w.rng.unit(), -2.0);
            let hue = if w.rng.chance(0.5) { ink(196, 96, 44) } else { ink(140, 58, 46) };
            w.bits.add(&mut w.rng, Bit::Leaf, at, vel, 2.6, hue);
        }
        if hit && w.bats.len() < 26 {
            let side = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
            w.bat_cloud(v3(2.6 * side, 2.6, z + 7.0), 3);
        }
        if a.drop > 0.0 && w.sky.bolt.is_none() {
            w.lightning();
        }
        let (seat, turn) = horse.saddle();
        let neck = turn.of(v3(-0.10, 0.12, 0.56)) + seat;

        // With the pumpkin on his neck he still likes to steer.
        let mine = if self.friend { seat + turn.of(v3(0.0, 0.05, -0.36)) } else { seat };
        rider.seat(seat, turn);
        rider.pose = Pose::Ride;
        let wave = 0.10 * (w.time * 9.0).sin();
        rider.hold = [Some(if hit || w.pulse > 0.35 { rider.bones.chest.of(v3(-0.34, 0.62 + wave, 0.12)) } else { neck }), None];
        rider.step(dt, a, w.wind);
        w.girl.pose = Pose::Ride;
        w.girl.seat(mine, turn);
        w.girl.smile = 1.0;
        w.girl.sings = true;
        let light = mine + turn.of(v3(0.40, 0.98 + 0.10 * w.pulse, 0.16));
        w.girl.hold = [Some(if self.friend { rider.bones.chest.of(v3(-0.12, 0.10, 0.10)) } else { neck }), Some(light)];
        w.girl.gaze = Some(if (w.time * 0.31).fract() > 0.6 { w.cam.at } else { v3(2.0 * noise1(w.time * 0.3), 2.4, z + 9.0) });
        w.cat.place(seat + turn.of(v3(0.0, -0.05, if self.friend { -0.74 } else { -0.50 })), 0.0);
        w.cat.mood = Purr::Sit;
        if let Some(p) = &mut w.pal {
            p.carry(neck + turn.of(v3(0.10, 0.12, 0.10)), 0.0);
        }
        w.flock = Flock::Wake(seat + V3::UP * 0.5);

        for (i, g) in self.ghosts.iter_mut().enumerate() {
            let k = i as f32;
            let own = v3(0.25 * noise1(w.time * 0.5 + k * 9.0), 0.0, 0.7 * noise1(w.time * 0.33 + k * 17.0) + 0.5 * w.level(i * 6 + 1));
            let to = v3(g.place.x, 0.0, z + g.place.z) + own;
            let (high, up) = jump(&self.logs, to.z);
            g.horse.at = to + V3::UP * high;
            g.horse.speed = if high > 0.05 { 1.4 } else { 5.8 };
            g.horse.step(dt, w.wind * 0.3);
            if high > 0.0 {
                g.horse.rear.x = up;
            }
            let (seat, turn) = g.horse.saddle();
            g.rider.seat(seat, turn);
            g.rider.pose = Pose::Ride;
            let cheer = 0.62 + 0.22 * (-w.time * 2.0 + k).sin().abs() * w.pulse;
            g.rider.hold = [Some(g.rider.bones.chest.of(v3(-0.34, cheer, 0.10))), None];
            g.rider.step(dt, a, w.wind);
        }

        // Pictures: everybody wants to see the jump from the side.
        let soon = self.logs.iter().any(|l| (-9.0..-3.2).contains(&past(z, *l)));
        if soon && !matches!(self.shot, 0 | 1) {
            let i = w.rng.below(2);
            self.look(w, Some(i));
            w.cam.hold = 1.9;
        } else if w.cam.due(a, 2.3) {
            self.look(w, None);
        }
        // The camera rides along, or it would never catch up.
        w.cam.at.z += pace * dt;
        w.cam.to.z += pace * dt;
        w.cam.follow(dt, v3(0.0, 0.55 * high, z), 0.0);
    }
}
