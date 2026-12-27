//! The end of the night. Everybody she met comes to say goodbye, the souls fly up into the first
//! light, one with every beat, and then the story has one of three endings.

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep};
use crate::tale::canvas::{ink, shine};
use crate::tale::night::beasts::{Crow, Purr, Soul};
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{take, Take};
use crate::tale::night::figure::{Body, Extra, Pose, Who};
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, Lamp, Painter, Place, Turn, V3};
use crate::tale::night::yard::{Thing, What};
use crate::tale::night::{Flock, World, EMBER, ROSE};
use crate::tale::Tick;

const PI: f32 = std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum End {
    /// She falls asleep on a bench, the cat beside her.
    #[default]
    Bench,
    /// The gate closes behind her and she walks into the sun.
    Gate,
    /// One of the graves is her own.
    Stone,
}

struct Guest {
    body: Body,
    pose: Pose,
    /// Comes at and leaves at, as parts of the chapter.
    from: f32,
    to: f32,
}

#[derive(Default)]
pub struct Dawn {
    mid: V3,
    end: End,
    /// Direction of the sunrise.
    sun: f32,
    moon: [f32; 2],
    rising: Vec<(Soul, f32)>,
    guests: Vec<Guest>,
    /// Bench or stone, and the lantern that stays behind.
    seat: V3,
    left: Option<V3>,
    light: f32,
    beat: f32,
    done: bool,
}

const NEAR: [Take; 4] = [take(PI - 0.45, 3.0, 1.35, 1.2).moves(0.04, 0.0, 0.0), take(PI * 0.55, 3.8, 1.1, 1.15).moves(0.05, 0.0, 0.0), take(0.5, 4.4, 1.7, 1.2).moves(0.03, 0.0, 0.0), take(PI - 0.7, 4.6, 0.6, 1.3).moves(0.04, 0.02, 0.0)];
const WIDE: [Take; 3] = [take(PI - 0.5, 6.4, 2.6, 1.1).moves(0.05, 0.0, 0.0), take(0.6, 7.2, 3.2, 1.0).moves(0.05, 0.0, 0.0), take(PI * 0.6, 6.8, 1.2, 1.4).moves(0.05, 0.02, 0.0)];

impl Dawn {
    /// A shot from behind her that has the sun in the free third.
    fn sunward(&self, w: &World, far: f32, high: f32, aim: f32) -> Take {
        let side = w.cam.side.signum();
        take(w.moonward(w.girl.yaw, side, 1.2), far, high, aim).moves(0.0, 0.0, 0.04)
    }
}

impl Act for Dawn {
    fn begin(&mut self, w: &mut World, _: &Tick) {
        w.go_home();
        w.refill();
        w.turn_to(sky::EARLY, 0.1);
        w.wind = v3(0.5, 0.0, 0.1);
        self.moon = w.sky.moon;
        self.end = [End::Bench, End::Gate, End::Stone][w.rng.below(3)];
        let swing = 0.42 * if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        let gate = self.end == End::Gate;
        self.sun = if gate { PI + 0.8 * swing } else { swing };
        let z = if gate { -3.4 } else { 36.0 + 12.0 * w.rng.unit() };
        self.mid = if gate { v3(0.0, 0.0, z) } else { w.set.path.at(z) };
        if gate {
            w.arrive(v3(0.0, 0.0, 3.6), PI);
        } else {
            w.make_room(self.mid, 4.4);
            let from = w.set.path.at(z - 5.0);
            w.arrive(from, 0.0);
        }
        let to = Turn::yaw(self.sun);
        self.seat = match self.end {
            End::Gate => self.mid,
            End::Bench => {
                let at = self.mid + to.of(v3(-1.3 * swing.signum(), 0.0, 0.3));
                w.set.things.push(Thing { what: What::Bench, at, turn: Turn::yaw(self.sun + PI), size: 1.0, look: 0.5 });
                at
            }
            End::Stone => {
                let at = self.mid + to.of(v3(-1.2 * swing.signum(), 0.0, 1.2));
                w.set.things.push(Thing { what: What::Stone(0), at, turn: Turn::yaw(self.sun + 0.12), size: 1.1, look: 0.5 });
                at
            }
        };
        // The friends of this night stand in a half circle; the way to the sun stays free.
        let met = w.met.clone();
        for (i, who) in met.iter().enumerate() {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let row = (i / 2) as f32;
            let tall = *who == Who::Reaper;
            let at = if gate {
                v3(side * (1.0 + 1.15 * row), 0.0, 2.6 + 0.8 * row + if tall { 1.6 } else { 0.0 })
            } else {
                let a = side * (0.62 + 0.36 * row);
                self.mid + to.of(v3(a.sin(), 0.0, a.cos())) * (4.6 + 0.3 * row + if tall { 2.0 } else { 0.0 })
            };
            let look = if gate { PI } else { let d = self.seat - at; d.x.atan2(d.z) };
            let mut body = Body::new(*who, at, look);
            if tall {
                body.size = 2.5;
                body.place(at, look);
            }
            match who {
                Who::Gent => body.worn.push(Extra::Crown),
                Who::Angel => {
                    body.worn.push(Extra::Wings);
                    body.wings = 1.0;
                }
                _ => {}
            }
            let pose = match who {
                Who::Gent => Pose::Bow(1.0),
                Who::Lady | Who::Reaper | Who::Ghost => Pose::Wave,
                Who::Ferryman => Pose::Lift,
                Who::Rider => Pose::Wave,
                _ => Pose::Cheer,
            };
            let k = i as f32 / met.len() as f32;
            w.crowd.push((at, body.size));
            self.guests.push(Guest { body, pose, from: 0.06 + 0.08 * k, to: 0.56 + 0.20 * k });
        }
        w.flock = Flock::Train;
        w.cam.side = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
        w.cam.cut(take(if gate { PI - 0.2 } else { 0.16 }, 4.2, 1.8, 1.4));
    }

    fn welcome(&self) -> bool {
        false
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        // The moon goes down, then the sun comes up somewhere else: at the big moment.
        let ch = t.chapter();
        let (now, peak) = (t.since() / ch.len(), ((ch.peak - ch.from) / ch.len()).clamp(0.25, 0.8));
        let k = if now < peak { 0.53 * (now / peak).max(0.0) } else { (0.53 + 0.47 * (now - peak) / (1.0 - peak)).min(1.2) };
        const NIGHT: f32 = 0.20;
        if k < NIGHT {
            w.sky.moon = [self.moon[0], lerp(self.moon[1], -0.30, smoothstep(0.0, NIGHT, k))];
        } else {
            if w.sky.sun < 1.0 {
                w.sky.sun = 1.0;
                w.turn_to(sky::DAWN, (t.chapter().len() * 0.42).max(4.0));
            }
            w.sky.moon = [self.sun, lerp(-0.13, 0.19, smoothstep(NIGHT, 0.95, k))];
        }
        ease(&mut self.light, smoothstep(NIGHT + 0.10, 0.75, k), 0.3, dt);
        w.sky.lanterns *= (-dt * 0.35 * self.light).exp();
        // Lamps and candles are not needed any more.
        w.posts_from = lerp(-25.0, 95.0, smoothstep(0.30, 0.62, k));
        for c in &mut w.set.candles {
            c.lit &= k < 0.42 + 0.4 * c.look;
        }

        // The souls fly home on the beats.
        self.beat += dt;
        let due = k > 0.16 && !w.souls.is_empty();
        let rate = (0.70 - k).max(0.05) * t.chapter().len() / w.souls.len().max(1) as f32;
        if due && (a.beat && self.beat > rate * 0.45 || self.beat > rate.clamp(0.12, 1.6)) {
            self.beat = 0.0;
            let i = w.rng.below(w.souls.len());
            let s = w.souls.remove(i);
            let (at, hue) = (s.at, s.hue);
            w.bits.burst(&mut w.rng, Bit::Mote, at, 1.6, 12, 1.8, |_| hue);
            self.rising.push((s, 0.0));
        }
        if w.girl_here {
            w.flock = Flock::Ring(w.girl.at + V3::UP * 2.1, 1.7);
        }
        for (s, age) in &mut self.rising {
            *age += dt;
            let turn = *age * 2.0 + s.look * 9.0;
            let up = 1.2 + 2.6 * smoothstep(0.0, 2.5, *age);
            let goal = s.at + v3(turn.sin() * 0.7, up, turn.cos() * 0.7);
            s.step(dt, w.time, goal, a);
            s.at.y += up * dt * 0.8;
            if w.rng.rate(26.0, dt) {
                let (at, hue) = (s.at, s.hue);
                w.bits.add(&mut w.rng, Bit::Mote, at, V3::UP * -0.3, 1.5, hue);
            }
        }
        self.rising.retain(|r| r.0.at.y < 16.0);

        for g in &mut self.guests {
            g.body.gaze = Some(w.girl.eyes());
            g.body.pose = if k > g.from + 0.10 { g.pose } else { Pose::Stand };
            g.body.step(dt, a, w.wind);
            if k > g.to && k < g.to + 0.12 && w.rng.rate(30.0, dt) {
                let at = g.body.at + v3(w.rng.signed() * 0.4, 1.6 * w.rng.unit() * g.body.size, w.rng.signed() * 0.4);
                w.bits.add(&mut w.rng, Bit::Mote, at, V3::UP * 0.6, 2.2, shine(255, 214, 140));
            }
        }
        if w.rng.rate(2.2, dt) {
            let at = w.girl.at + v3(w.rng.signed() * 5.0, w.rng.range(1.0, 4.0), w.rng.signed() * 5.0);
            w.bits.add(&mut w.rng, Bit::Petal, at, V3::ZERO, 8.0, ink(244, 150, 176));
        }
        if k > 0.3 && w.crows.len() < 9 && w.rng.rate(0.9, dt) {
            // The first birds.
            let from = w.girl.at + Turn::yaw(self.sun).of(v3(w.rng.signed() * 12.0, 3.0 + 3.0 * w.rng.unit(), 16.0));
            let look = w.rng.unit();
            let mut c = Crow::new(from, look);
            let World { rng, .. } = w;
            c.startle(rng, None);
            w.crows.push(c);
        }

        match self.end {
            End::Bench => self.bench(w, t, k),
            End::Gate => self.gate(w, t, k),
            End::Stone => self.stone(w, t, k),
        }
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        if let Some(at) = self.left {
            let k = 0.8 + 0.3 * w.pulse;
            out.push(Lamp { at: at + V3::UP * 0.25, reach: 3.4, color: [1.0 * k, 0.56 * k, 0.3 * k] });
        }
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        let skins = &w.kit.skins;
        for g in &self.guests {
            // Whoever would fill the whole picture steps aside.
            let near = (g.body.at - p.eye.at).flat().len() / g.body.size;
            let here = self.here(g, w) * smoothstep(0.7, 1.3, near);
            if here < 0.02 {
                continue;
            }
            p.solid = here;
            p.tint = [1.3, 1.25, 1.3];
            g.body.draw(p, skins);
            if g.body.who == Who::Rider {
                let c = g.body.bones.chest;
                p.mesh(&w.pumpkin_mesh, &Place::sized(c.of(v3(0.0, 0.52, 0.02)), c.turn.then(&Turn::roll(0.12 * (w.time * 3.0).sin())), 1.35), skins);
            }
            p.tint = [1.0; 3];
            p.solid = 1.0;
        }
        if let Some(at) = self.left {
            p.glow = 0.8 + 0.4 * w.pulse;
            if w.pumpkin {
                p.mesh(&w.pumpkin_mesh, &Place::sized(at + V3::UP * 0.11, Turn::yaw(self.sun + PI), 0.85), skins);
            } else {
                p.mesh(&w.lantern, &Place::sized(at + V3::UP * 0.29, Turn::NONE, 1.12), skins);
            }
            p.glow = 1.0;
        }
    }

    fn shadows(&self, p: &mut Painter, w: &World) {
        for g in &self.guests {
            if self.here(g, w) > 0.5 {
                w.shadow(p, g.body.at, 0.34 * g.body.size);
            }
        }
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        for (i, (s, age)) in self.rising.iter().enumerate() {
            s.draw(p, &w.kit, w.time, w.level(i));
            s.shine(p, w.level(i));
            // A thread of light behind it.
            p.shaft(s.at, 0.10, s.at - V3::UP * (1.8 * smoothstep(0.0, 1.0, *age)), 0.03, s.hue, 0.8);
        }
        if let Some(at) = self.left {
            p.halo(at + V3::UP * 0.18, 0.9 + 0.3 * w.pulse, EMBER, 0.5);
        }
        if self.light > 0.02 {
            // Rays between the trees.
            let up = w.sky.moon[1];
            for i in 0..6 {
                let yaw = self.sun + 0.045 * (i as f32 - 2.5) * (1.0 + 0.3 * noise1(w.time * 0.1 + i as f32));
                let from = p.eye.at + v3(yaw.sin() * up.cos(), up.sin(), yaw.cos() * up.cos()) * 34.0;
                let a = self.sun + 0.5 * (i as f32 - 2.5) + 0.12 * noise1(w.time * 0.13 + i as f32 * 7.0);
                let to = p.eye.at.flat() + v3(a.sin(), 0.0, a.cos()) * 3.0 - V3::UP * 1.5;
                let k = self.light * (0.13 + 0.10 * noise1(w.time * 0.3 + i as f32 * 3.0) + 0.10 * w.pulse);
                p.shaft(from, 1.2, to, 1.1, shine(255, 206, 140), k.max(0.0));
            }
        }
    }
}

impl Dawn {
    /// How much of a guest can be seen.
    fn here(&self, g: &Guest, w: &World) -> f32 {
        // The chapter's time is not known here; the height of the light tells it well enough.
        let k = w.dawn;
        smoothstep(g.from, g.from + 0.08, k) * (1.0 - smoothstep(g.to, g.to + 0.12, k))
    }

    fn bench(&mut self, w: &mut World, t: &Tick, k: f32) {
        let (dt, a) = (t.dt, t.audio);
        w.dawn = k;
        let to = Turn::yaw(self.sun);
        let seat = self.seat + to.of(v3(-0.18, 0.0, 0.06));
        let there = (w.girl.at - seat).flat().len() < 0.10;
        if !there && k < 0.45 {
            let way = (seat - w.girl.at).flat().len();
            // Around the bench to its front.
            let front = seat + to.of(v3(0.0, 0.0, 0.75));
            let round = (w.girl.at - self.seat).flat().dot(to.of(v3(0.0, 0.0, 1.0))) < 0.25 && way > 0.4;
            let side = seat + to.of(v3(1.25, 0.0, 0.5));
            let goal = if round { side } else if (w.girl.at - front).flat().len() > 0.25 && !self.done { front } else { self.done = true; seat };
            w.girl.walk_to(goal, 1.45, dt);
            w.heel(dt);
        } else {
            w.girl.at = seat;
            w.girl.vel = V3::ZERO;
            w.girl.goal_yaw = self.sun;
            let sleeps = k > 0.72;
            w.girl.pose = if sleeps { Pose::Doze(0.48) } else { Pose::Sit(0.48) };
            w.girl.sleeps = sleeps;
            w.girl.smile = if k > 0.5 { 1.0 } else { 0.0 };
            w.girl.sings = !sleeps;
            let spot = self.seat + to.of(v3(0.38, 0.48, 0.02));
            if (w.cat.at - spot).len() > 0.2 && !w.cat.leaps() && w.cat.at.y < 0.2 {
                if (w.cat.at - spot).flat().len() > 1.4 {
                    w.cat.walk_to(spot.flat() + to.of(v3(0.0, 0.0, 0.9)), 2.2, dt);
                } else {
                    w.cat.leap_to(spot);
                }
            } else if !w.cat.leaps() && w.cat.at.y > 0.2 {
                w.cat.yaw += ((self.sun - w.cat.yaw + PI).rem_euclid(2.0 * PI) - PI) * (dt * 2.0).min(1.0);
                w.cat.mood = if k > 0.62 { Purr::Sleep } else { Purr::Sit };
            }
            if k > 0.80 {
                w.lamp = (w.lamp - dt * 0.5).max(0.0);
            }
        }
        if w.cam.due(a, 4.2) {
            let near = w.rng.chance(0.4);
            if k > 0.30 && !near || k > 0.78 {
                w.cam.side = -w.cam.side;
                let cut = self.sunward(w, 4.4, 1.25, 1.35);
                w.cam.cut(cut);
            } else {
                let (at, yaw) = (w.girl.at, w.girl.yaw);
                w.shoot(shots(k), at, yaw);
            }
        }
        let (at, yaw) = (w.girl.at, if there { self.sun } else { w.girl.yaw });
        w.cam.follow(dt, at, yaw);
    }

    fn gate(&mut self, w: &mut World, t: &Tick, k: f32) {
        let (dt, a) = (t.dt, t.audio);
        w.dawn = k;
        if k < 0.60 {
            if w.girl.walk_to(self.mid, 1.3, dt) {
                w.girl.goal_yaw = 0.0;
                w.girl.pose = if k > 0.32 { Pose::Wave } else { Pose::Stand };
                w.girl.smile = 1.0;
                w.cat.mood = Purr::Sit;
                w.cat.yaw = 0.0;
            } else {
                w.heel(dt);
            }
            if k > 0.46 {
                w.gate_open = 0.0;
            }
        } else {
            // Down the road and into the light.
            w.girl.pose = Pose::Stand;
            w.girl.smile = 0.0;
            let to = w.girl.at + v3(self.sun.sin(), 0.0, self.sun.cos()) * 2.0;
            let to = v3(to.x * 0.9, 0.0, to.z);
            w.girl.walk_to(to, 1.05, dt);
            w.cat.mood = if w.cat.mood == Purr::Sit { Purr::Walk } else { w.cat.mood };
            w.heel(dt);
        }
        if k > 0.60 && !self.done {
            self.done = true;
            w.cam.side = -w.cam.side;
            let yaw = w.girl.yaw;
            let cut = take(w.moonward(yaw, w.cam.side.signum(), 1.2), 3.2, 1.35, 1.45).moves(0.0, 0.05, -0.10);
            w.cam.cut(cut);
        } else if k < 0.60 {
            w.film(t, &[NEAR[0], NEAR[1], take(0.5, 4.2, 1.5, 1.5).moves(0.03, 0.0, 0.0), take(PI - 0.3, 4.6, 2.0, 1.3).moves(0.03, 0.0, 0.0)], 4.0);
            return;
        } else if w.cam.due(a, 6.0) && k < 0.9 {
            w.cam.side = -w.cam.side;
            let cut = self.sunward(w, 5.2, 1.0, 1.5);
            w.cam.cut(cut);
        }
        // She walks away from the camera slowly.
        let at = w.girl.at;
        let yaw = self.sun;
        w.cam.now.turn = w.moonward(yaw, w.cam.side.signum(), 1.2);
        w.cam.follow(dt, at, yaw);
    }

    fn stone(&mut self, w: &mut World, t: &Tick, k: f32) {
        let (dt, a) = (t.dt, t.audio);
        w.dawn = k;
        let to = Turn::yaw(self.sun);
        let stand = self.seat - to.of(v3(0.10, 0.0, 0.95));
        if k < 0.34 {
            if !w.girl.walk_to(stand, 1.35, dt) {
                w.heel(dt);
            } else {
                w.girl.goal_yaw = self.sun;
                w.girl.gaze = Some(self.seat + V3::UP * 0.7);
            }
        } else if k < 0.56 {
            w.girl.walk_to(stand, 1.6, dt);
            w.girl.goal_yaw = self.sun;
            w.girl.gaze = Some(self.seat + V3::UP * 0.6);
            w.girl.pose = Pose::Kneel;
            w.girl.hold[0] = (k > 0.40).then(|| self.seat + V3::UP * 0.62 - to.of(v3(0.05, 0.0, 0.12)));
        } else {
            // She puts the light down and looks up.
            if self.left.is_none() {
                self.left = Some(self.seat - to.of(v3(-0.42, 0.0, 0.42)));
                w.lamp = 0.0;
            }
            w.girl.hold = [None; 2];
            w.girl.gaze = None;
            w.girl.smile = 1.0;
            w.girl.pose = if k > 0.64 { Pose::Float } else { Pose::Stand };
            let up = 1.3 * smoothstep(0.64, 0.86, k).powi(2);
            w.girl.at.y = up;
            w.girl.floor = up;
            w.girl_solid = 1.0 - smoothstep(0.70, 0.84, k);
            if w.girl_solid > 0.02 && k > 0.66 && w.rng.rate(46.0, dt) {
                let at = w.girl.at + v3(w.rng.signed() * 0.3, 0.2 + 1.5 * w.rng.unit(), w.rng.signed() * 0.3);
                w.bits.add(&mut w.rng, Bit::Mote, at, V3::UP * 0.8, 2.6, shine(255, 200, 214));
            }
            if w.girl_solid < 0.05 && !self.done {
                self.done = true;
                w.girl_here = false;
                let at = w.girl.at + V3::UP * 1.2;
                self.rising.push((Soul::new(at, 0.5, ROSE), 0.0));
                w.cat.gaze = None;
            }
            // The cat stays with the light.
            let place = self.left.unwrap_or(self.seat) - to.of(v3(-0.45, 0.0, 0.14));
            if k > 0.66 {
                if w.cat.walk_to(place, 0.8, dt) {
                    w.cat.mood = if k > 0.76 { Purr::Sleep } else { Purr::Sit };
                    w.cat.yaw += (self.sun + 0.5 - w.cat.yaw) * (dt * 2.0).min(1.0);
                }
            } else {
                w.cat.mood = Purr::Sit;
                w.cat.gaze = Some(w.girl.eyes());
            }
        }
        if w.cam.due(a, 4.2) || k > 0.62 && !self.done && w.cam.now.far < 4.0 {
            if k > 0.55 || k > 0.3 && w.rng.chance(0.4) {
                w.cam.side = -w.cam.side;
                let cut = self.sunward(w, 4.6, 1.2, 1.35);
                w.cam.cut(cut);
            } else {
                let (at, yaw) = (w.girl.at, w.girl.yaw);
                w.shoot(shots(k), at, yaw);
            }
        }
        let at = if w.girl_here { w.girl.at.flat() } else { self.seat - to.of(v3(0.0, 0.0, 0.5)) };
        let yaw = if k > 0.3 { self.sun } else { w.girl.yaw };
        w.cam.follow(dt, at, yaw);
    }
}

/// Close pictures and wide ones take turns.
fn shots(k: f32) -> &'static [Take] {
    if (k * 9.0) as i32 % 2 == 0 { &NEAR } else { &WIDE }
}
