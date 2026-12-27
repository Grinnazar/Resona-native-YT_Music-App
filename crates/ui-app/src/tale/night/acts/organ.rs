//! The organ of the dead: a lady in white has played it for a hundred years without anybody
//! listening. Tonight the pews are full, and at the biggest moment the vault opens to the sky.

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep, Spring};
use crate::tale::canvas::{ink, shine, Grain, Ink};
use crate::tale::night::beasts::{Purr, Soul};
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{take, Take};
use crate::tale::night::figure::{Body, Pose, Who};
use crate::tale::night::nave::{self, Nave, Sway, BAY, BAYS, CHOIR, HIGH, LANCETS, ORGAN, PIPES, ROSE};
use crate::tale::night::sky;
use crate::tale::night::skins::Look as Tex;
use crate::tale::night::solid::{v3, Lamp, Painter, Place, Turn, V3};
use crate::tale::night::yard::{Candles, Set, WAX};
use crate::tale::night::{Flock, World, BLUE, GOLD, ROSE as PINK};
use crate::tale::Tick;

const PI: f32 = std::f32::consts::PI;

#[derive(Default)]
pub struct Organ {
    nave: Option<Nave>,
    sway: Sway,
    lady: Option<Body>,
    /// Those who sat here before anybody came, and their seats.
    crowd: Vec<(Soul, V3)>,
    /// Every beat pushes the rose window on.
    push: f32,
    /// How close the big moment is, 0..1.
    build: f32,
    /// Seconds since the vault opened.
    open: Option<f32>,
    /// How much of the lady is still here.
    there: f32,
    on_keys: bool,
    moon: [f32; 2],
    scene: usize,
}

/// She walks up to the choir.
const WALK: [Take; 5] = [
    take(0.05, 3.7, 1.8, 2.0).moves(0.0, 0.0, 0.0),
    take(PI - 0.20, 4.2, 0.8, 1.5).moves(0.02, 0.0, 0.0),
    take(0.22, 5.2, 5.6, 1.0).moves(0.02, 0.0, 0.0),
    take(PI + 0.12, 5.8, 2.6, 1.6).moves(-0.02, 0.0, 0.0),
    take(0.42, 4.2, 0.5, 2.0).moves(0.0, 0.05, 0.0),
];
/// The lady and her hands.
const HANDS: [Take; 4] = [
    take(0.62, 2.5, 2.1, 1.05).moves(0.04, 0.0, 0.0),
    take(PI * 0.5 + 0.35, 2.1, 1.35, 1.15).moves(0.05, 0.0, 0.0),
    take(PI - 0.72, 1.45, 1.50, 1.30).moves(0.03, 0.0, 0.0),
    take(0.30, 3.8, 0.9, 1.7).moves(0.03, 0.05, 0.0),
];
/// The pipes from below and from far.
const PIPED: [Take; 4] = [
    take(0.10, 5.2, 0.9, 3.4).moves(0.03, 0.0, 0.0),
    take(0.34, 6.6, 2.0, 3.0).moves(-0.04, 0.0, 0.15),
    take(0.0, 9.6, 2.7, 2.9).moves(0.0, 0.0, 0.25),
    take(0.52, 4.2, 5.2, 3.0).moves(-0.05, 0.0, 0.0),
];
/// Everybody rises.
const RISE: [Take; 4] = [
    take(0.0, 8.6, 1.0, 4.9).moves(0.0, 0.03, 0.1),
    take(0.22, 6.4, 0.7, 5.2).moves(-0.04, 0.0, 0.0),
    take(0.40, 7.4, 4.4, 3.6).moves(-0.05, 0.02, 0.0),
    take(0.06, 11.0, 3.4, 4.6).moves(0.0, 0.0, 0.3),
];

/// Colours of the pipes from the deepest to the highest.
fn hue(i: usize) -> Ink {
    let t = i as f32 / (PIPES - 1) as f32;
    let stops = [[255.0, 96.0, 150.0], [255.0, 176.0, 110.0], [250.0, 236.0, 170.0], [130.0, 226.0, 226.0], [176.0, 140.0, 250.0]];
    let k = t * 3.999;
    let (a, b, f) = (stops[k as usize], stops[k as usize + 1], k.fract());
    let c = |j: usize| (a[j] + (b[j] - a[j]) * f) as u8;
    shine(c(0), c(1), c(2))
}

impl Act for Organ {
    fn begin(&mut self, w: &mut World, _: &Tick) {
        w.enter(Set::nave());
        w.turn_to(sky::NAVE, 0.1);
        w.wind = v3(0.15, 0.0, 0.1);
        self.moon = w.sky.moon;
        w.sky.moon = [0.16 * w.rng.signed(), 0.62];
        self.nave = Some(Nave::new());
        self.sway.pipes = vec![Spring::default(); PIPES];
        self.there = 1.0;
        self.sway.glass = [[1.0; 3], [0.78, 0.96, 1.28], [1.22, 0.98, 0.72], [1.10, 0.80, 1.22]][w.rng.below(4)];
        w.arrive(v3(0.0, 0.0, 0.7), 0.0);
        w.flock = Flock::Seats(17.75);
        w.set.candles = Nave::stands().map(|q| Candles { at: q + V3::UP * 1.24, burn: 0.0, lit: false, look: w.rng.unit() }).collect();
        for (i, q) in Nave::pews().enumerate() {
            for x in [-0.36f32, 0.36] {
                // The souls she brought take the first rows.
                let row = i / 2;
                if w.rng.chance(if row < 7 { 0.78 } else { 0.35 }) {
                    let (look, pick) = (w.rng.unit(), w.rng.unit());
                    let hue = if pick < 0.5 { BLUE } else if pick < 0.8 { PINK } else { GOLD };
                    let seat = q + v3(x, 1.06, 0.0);
                    self.crowd.push((Soul::new(seat, look, hue), seat));
                }
            }
        }
        let mut lady = Body::new(Who::Ghost, v3(0.0, HIGH, ORGAN - 1.64), 0.0);
        lady.pose = Pose::Sit(0.46);
        self.lady = Some(lady);
        w.cam.side = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
        w.cam.cut(WALK[0]);
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let Some(lady) = &mut self.lady else { return };
        if a.beat || a.kick {
            self.push = 1.0;
        }
        self.push *= (-dt / 0.22).exp();
        let left = t.to_peak();
        self.build = smoothstep(0.0, 1.0, t.since() / (t.since() + left.max(0.0)).max(0.1));
        let glory = self.open.map_or(0.0, |s| smoothstep(6.5, 1.0, s));
        let s = &mut self.sway;
        s.time = w.time;
        s.rose += dt * (0.04 + self.push * (0.25 + 0.9 * self.build) + 0.8 * glory);
        for (i, h) in s.pipes.iter_mut().enumerate() {
            let to = a.bands[i] * (0.55 + 0.95 * self.build) + 0.5 * glory * noise1(w.time * 3.0 + i as f32 * 0.4);
            h.step(to, 4.6, 0.38, dt);
        }
        for (i, h) in s.swing.iter_mut().enumerate() {
            if a.kick || a.beat {
                h.v += [0.22, -0.17][i] * a.bass * (0.4 + 0.8 * self.build) * if h.v >= 0.0 { 1.0 } else { -1.0 };
            }
            h.step(0.0, 0.25, 0.05, dt);
            h.x = h.x.clamp(-0.5, 0.5);
        }
        ease(&mut s.shine, 0.10 + 0.55 * self.build * (0.4 + a.pulse) + 1.0 * glory, 0.08, dt);
        ease(&mut s.stars, 0.25 + 1.1 * a.high, 0.10, dt);

        // Candles light up beside her on the way.
        let z = w.girl.at.z;
        for c in &mut w.set.candles {
            c.lit |= c.at.z < z + 1.6 || self.build > 0.8;
        }
        // Dust falls from the vault when the bass hits.
        if (a.kick || a.drop > 0.0) && self.build > 0.45 && self.open.is_none() {
            for _ in 0..5 {
                let at = v3(w.rng.signed() * 3.0, 8.6, z + w.rng.range(-2.0, 7.0));
                w.bits.add(&mut w.rng, Bit::Splinter, at, V3::ZERO, 2.4, ink(150, 142, 170));
                w.bits.add(&mut w.rng, Bit::Puff, at, V3::ZERO, 1.6, ink(110, 98, 130));
            }
            w.cam.shake = w.cam.shake.max(0.25 * self.build);
        }
        // Sparks out of the pipes that sound loudest.
        if w.rng.rate(4.0 + 26.0 * self.build * a.loud, dt) {
            let i = w.rng.below(PIPES);
            if a.bands[i] > 0.45 {
                let (foot, tall, _) = nave::pipe(i);
                let at = foot + V3::UP * (tall + s.pipes[i].x);
                let vel = v3(w.rng.signed() * 0.3, 0.8 + a.bands[i], -0.2);
                w.bits.add(&mut w.rng, Bit::Ember, at, vel, 1.8, hue(i));
            }
        }

        // The lady plays; loud chords throw her hands up.
        let hands = |x: f32, k: f32, seed: f32, row: f32| {
            let along = x + 0.24 * noise1(w.time * 1.5 + seed) + 0.06 * noise1(w.time * 7.0 + seed);
            v3(along, HIGH + 0.94 + 0.05 * noise1(w.time * 11.0 + seed) + 0.10 * (k - 0.4), ORGAN - 1.06 + row)
        };
        let throw = 0.34 * self.push * smoothstep(0.55, 0.9, a.bass) * smoothstep(0.3, 0.8, self.build);
        let play = [hands(-0.30, a.bass, 0.0, 0.0) + V3::UP * throw, hands(0.30, a.mid, 40.0, 0.12) + V3::UP * throw];

        if self.open.is_none() && left < 0.02 {
            self.open = Some(0.0);
            w.white = 0.8;
            w.flare = 1.2;
            w.cam.shake = 1.0;
            w.gust = 1.0;
            w.glow_up = 1.0;
            w.window(20.0);
            w.turn_to(sky::HEAVEN, 1.8);
            for (i, h) in s.pipes.iter_mut().enumerate() {
                h.v += 7.0;
                let (foot, tall, _) = nave::pipe(i);
                let at = foot + V3::UP * tall;
                w.bits.burst(&mut w.rng, Bit::Spark, at, 5.0, 9, 1.8, |_| hue(i));
            }
            w.cam.cut(RISE[0]);
            w.cam.side = -w.cam.side;
            self.scene = 9;
        }

        // The girl: up the aisle, up the steps, beside the organ.
        let goal = v3(-1.62, 0.0, ORGAN - 2.0);
        w.girl.pose = Pose::Stand;
        if self.open.is_none() {
            let way = CHOIR - 0.7 - z;
            if way > 0.1 {
                let time = (0.52 * (t.since() + left) - t.since()).max(0.8);
                w.girl.walk_to(v3(0.05 * noise1(w.time * 0.4), 0.0, CHOIR - 0.4), (way / time).clamp(0.75, 1.9), dt);
                w.girl.gaze = Some(ROSE);
                w.cat.mood = Purr::Walk;
                w.heel(dt);
            } else if !w.girl.walk_to(goal, 1.0, dt) {
                w.heel(dt);
            } else {
                w.girl.goal_yaw = 0.55;
                w.girl.gaze = Some(lady.bones.head.at);
                w.girl.pose = if self.build > 0.82 { Pose::Lift } else { Pose::Stand };
                if self.build > 0.70 && !self.on_keys && !w.cat.leaps() {
                    // The cat wants to play, too.
                    self.on_keys = true;
                    w.cat.leap_to(v3(0.52, HIGH + 1.02, ORGAN - 0.86));
                } else if !self.on_keys {
                    w.cat.mood = Purr::Sit;
                }
            }
        }
        let stage = |z: f32| HIGH * smoothstep(CHOIR - 0.1, CHOIR + 0.9, z);
        w.girl.at.y = stage(w.girl.at.z);
        w.girl.floor = w.girl.at.y;
        w.floor = w.girl.at.y;
        if self.on_keys {
            w.cat.mood = if self.open.is_some_and(|s| s < 6.0) { Purr::Dance } else { Purr::Sit };
            w.cat.yaw += (PI + 0.5 - w.cat.yaw) * (dt * 3.0).min(1.0);
        } else {
            w.cat.at.y = stage(w.cat.at.z);
        }

        lady.gaze = None;
        match &mut self.open {
            None => {
                lady.hold = play.map(Some);
                if self.scene == 2 {
                    lady.gaze = (noise1(w.time * 0.5) > 0.2).then(|| w.girl.eyes());
                }
            }
            Some(o) => {
                *o += dt;
                let o = *o;
                ease(&mut s.open, 1.0, 1.1, dt);
                // Fireworks out of the pipes while the glory lasts.
                if o < 6.0 && w.rng.rate(30.0 + 40.0 * a.loud, dt) {
                    let i = w.rng.below(PIPES);
                    let (foot, tall, _) = nave::pipe(i);
                    let vel = v3(w.rng.signed() * 0.9, 5.0 + 3.0 * w.rng.unit(), -0.6 + 0.5 * w.rng.signed());
                    w.bits.add(&mut w.rng, Bit::Spark, foot + V3::UP * (tall + s.pipes[i].x), vel, 1.7, hue(i));
                }
                w.flock = Flock::Spiral(v3(0.0, 1.0, 19.4), 2.5, 13.0);
                w.girl.gaze = None;
                if o < 5.0 {
                    lady.hold = play.map(|p| Some(p + V3::UP * 0.05));
                    w.girl.pose = Pose::Cheer;
                    w.girl.goal_yaw = PI - 0.4;
                } else {
                    // She is free. A bow, and up through the open roof.
                    lady.hold = [None; 2];
                    let up = smoothstep(7.4, 11.5, o);
                    lady.pose = if o < 7.4 { Pose::Bow(smoothstep(5.8, 6.4, o) * smoothstep(7.4, 6.9, o)) } else { Pose::Float };
                    lady.smile = 1.0;
                    lady.goal_yaw = PI + 0.5;
                    lady.at = v3(0.55 * smoothstep(5.0, 5.8, o), HIGH + 7.0 * up * up, ORGAN - 1.9 - 0.5 * smoothstep(5.0, 5.8, o));
                    lady.floor = lady.at.y;
                    self.there = 1.0 - smoothstep(8.6, 11.0, o);
                    w.girl.gaze = Some(lady.bones.head.at);
                }
                if o > 8.0 {
                    // Now it is her organ.
                    let seat = v3(0.0, 0.0, ORGAN - 1.64);
                    if w.girl.walk_to(seat, 0.9, dt) {
                        w.girl.goal_yaw = 0.0;
                        w.girl.pose = Pose::Sit(0.46);
                        w.girl.hold = play.map(Some);
                        w.girl.gaze = None;
                    }
                }
            }
        }
        lady.step(dt, a, w.wind + v3(0.3 * self.push, 0.5 * self.build, -0.3 * self.push));

        for (i, (c, seat)) in self.crowd.iter_mut().enumerate() {
            let goal = if self.open.is_some() {
                let k = (i as f32 * 0.137 + w.time * 0.09).fract();
                let ang = k * 11.0 - w.time * 0.8;
                v3(ang.sin() * 2.5, 0.8 + 13.0 * k, 19.2 + ang.cos() * 2.2)
            } else {
                // Every second one jumps on the beat.
                *seat + V3::UP * (0.16 * self.push * f32::from(u8::from(i % 2 == 0)) + 0.06 * (w.time * 1.3 + i as f32).sin())
            };
            c.step(dt, w.time, goal, a);
        }

        // Pictures.
        let playing = w.girl.pose == Pose::Sit(0.46);
        if w.cam.due(a, if self.open.is_some() { 3.2 } else { 3.6 }) {
            let near = w.girl.at.z > CHOIR - 6.0;
            self.scene = if self.open.is_some() && !playing {
                9
            } else if self.scene != 0 && !playing && (!near || w.rng.chance(0.3)) {
                0
            } else {
                1 + w.rng.below(2)
            };
        }
        let organ = v3(0.0, 0.0, ORGAN - 0.6);
        match self.scene {
            0 => {
                let at = w.girl.at.flat();
                w.film_at(t, at, 0.0, &WALK, 3.6);
            }
            1 => w.film_at(t, organ, 0.0, &PIPED, 3.6),
            2 => {
                let at = v3(0.0, HIGH, ORGAN - 1.6);
                w.film_at(t, at, 0.0, &HANDS, 3.6);
            }
            _ => w.film_at(t, organ - v3(0.0, 0.0, 1.6), 0.0, &RISE, 3.2),
        }
    }

    fn end(&mut self, w: &mut World) {
        w.window(20.0);
        w.meet(Who::Ghost);
        w.sky.moon = self.moon;
        w.girl.hold = [None; 2];
        w.girl.pose = Pose::Stand;
        w.girl.at.y = 0.0;
        w.girl.floor = 0.0;
        w.girl.gaze = None;
        w.cat.at.y = 0.0;
        w.cat.mood = Purr::Walk;
        w.flock = Flock::Train;
        w.go_home();
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        let s = &self.sway;
        let k = 0.30 + 0.45 * w.pulse * self.build + 1.0 * s.shine * s.open;
        out.push(Lamp { at: v3(0.0, 4.6, ORGAN - 3.2), reach: 11.0, color: [1.0 * k, 0.62 * k, 0.95 * k] });
        for i in 0..2 {
            let l = 0.45 + 0.6 * w.level(i * 5 + 2);
            out.push(Lamp { at: Nave::crown_at(i, s) + V3::UP * 0.2, reach: 8.0, color: WAX.map(|v| v * l) });
        }
        // Coloured light through the windows next to whatever the camera looks at.
        let near = ((w.cam.to.z / BAY).floor().max(0.0) as usize).min(BAYS - 1);
        for (n, side) in [(near, -1.0f32), (near, 1.0), ((near + 1).min(BAYS - 1), -1.0), ((near + 1).min(BAYS - 1), 1.0)] {
            let l = 0.18 + 0.9 * w.level(n * 2 + 1) + 0.5 * s.open;
            let c = [[1.0, 0.45, 0.72], [0.55, 0.72, 1.0]][usize::from(side > 0.0)];
            out.push(Lamp { at: v3(4.7 * side, 2.5, (n as f32 + 0.5) * BAY), reach: 4.8, color: c.map(|v| v * l) });
        }
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        let Some(n) = &self.nave else { return };
        let skins = &w.kit.skins;
        n.draw(p, skins, &self.sway, &|i| w.level(i));
        if let Some(l) = &self.lady {
            if self.there > 0.02 {
                p.solid = 0.85 * self.there;
                p.tint = [1.5, 1.45, 1.6];
                l.draw(p, skins);
                p.tint = [1.0; 3];
                p.solid = 1.0;
            }
        }
        // Angels of stone between the windows.
        for i in 1..BAYS {
            for side in [-1.0f32, 1.0] {
                let at = Place::sized(v3(5.05 * side, 0.0, i as f32 * BAY), Turn::yaw(side * PI * 0.5), 0.92);
                p.mesh(&w.kit.angels[(i + usize::from(side > 0.0)) % 2], &at, skins);
            }
        }
        for (i, h) in self.sway.pipes.iter().enumerate() {
            // Little flames in the pipes.
            let (foot, tall, r) = nave::pipe(i);
            let l = w.level(i);
            if l > 0.30 {
                let f = ((w.time * 10.0 + i as f32 * 1.7) as usize) % w.kit.flames.len();
                let c = hue(i);
                p.tint = [f32::from(c[0]) / 230.0, f32::from(c[1]) / 230.0, f32::from(c[2]) / 230.0];
                p.card(&w.kit.flames[f], foot + v3(0.0, tall + h.x - 0.04, 0.0), 0.12 + 5.0 * r * (l - 0.3), i % 2 == 0, false);
                p.tint = [1.0; 3];
            }
        }
        for i in 0..2 {
            let mid = Nave::crown_at(i, &self.sway);
            for k in 0..7 {
                let a = k as f32 / 7.0 * std::f32::consts::TAU + 0.3;
                let c = Candles { at: mid + v3(a.sin() * 0.95, 0.02, a.cos() * 0.95), burn: 1.0, lit: true, look: (k as f32 * 0.37 + i as f32 * 0.21).fract() };
                w.kit.draw_candles(p, &c, w.level(k + 3), w.time, self.sway.swing[i].v);
            }
        }
    }

    fn surface(&self, p: &mut Painter, w: &World) {
        let g = Grain::get();
        let glass = &w.kit.skins[Tex::Lancet as usize];
        let light: Vec<f32> = (0..BAYS).map(|i| 0.12 + 1.0 * w.level(i * 2 + 1)).collect();
        let glow = self.sway.glass;
        p.mirror(true, |x, z| {
            let fine = g.at((x * 70.0) as i32, (z * 70.0) as i32) - 0.5;
            if x.abs() < 0.92 && z > -0.3 {
                // The carpet.
                let (u, v) = (x.abs(), z.rem_euclid(0.8) - 0.4);
                let d = (u + v.abs()) % 0.4;
                let c = if u > 0.80 { [0.62, 0.46, 0.26] } else if d < 0.055 { [0.62, 0.24, 0.36] } else { [0.44, 0.10, 0.20] };
                let k = 0.92 + 0.5 * fine;
                return (0.0, 0.03, c.map(|v| v * k));
            }
            let (i, j) = ((x * 1.25 + 40.0).floor() as i32, (z * 1.25).floor() as i32);
            let (gx, gz) = ((x * 1.25 + 40.0).fract(), (z * 1.25).rem_euclid(1.0));
            let edge = gx.min(gz) < 0.035;
            let white = (i + j) & 1 == 0;
            let mut own = if edge { [0.07; 3] } else if white { [0.50 + 0.12 * fine, 0.48 + 0.12 * fine, 0.54 + 0.12 * fine] } else { [0.10, 0.085, 0.13] };
            // The windows lie on the floor in all their colours.
            let far = (x.abs() - 2.5) / 2.75;
            if (0.0..1.0).contains(&far) && z > 0.0 {
                let bay = ((z / BAY) as usize).min(BAYS - 1);
                let across = (z - (bay as f32 + 0.5) * BAY).abs();
                let across = (across - LANCETS[1]) / 1.24 + 0.5;
                if (0.0..1.0).contains(&across) {
                    let t = glass.px[((far * 63.0) as i32 * glass.w + (across * 31.9) as i32) as usize];
                    if t[3] != 0 {
                        for (k, v) in own.iter_mut().enumerate() {
                            *v = (*v + 0.12) * (1.0 + 4.6 * light[bay] * glow[k] * f32::from(t[k]) / 255.0);
                        }
                    }
                }
            }
            (0.0, if edge { 0.05 } else if white { 0.26 } else { 0.40 }, own)
        });
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        let s = &self.sway;
        // Rays from the rose window over the organ into the nave.
        let k = (0.07 + 0.24 * s.shine + 0.22 * s.shine * s.open) * (0.8 + 0.4 * w.pulse);
        for (i, c) in [shine(255, 140, 190), shine(255, 196, 140), shine(160, 200, 255)].into_iter().enumerate() {
            let x = (i as f32 - 1.0) * 2.0 + 0.7 * (s.rose * 0.7 + i as f32).sin();
            p.shaft(ROSE - v3(0.0, 0.0, 0.3), 0.7, v3(x, -2.0, 12.0 - 2.0 * i as f32), 1.7, c, k);
        }
        p.halo(ROSE - v3(0.0, 0.0, 0.4), 3.0, shine(255, 150, 200), 0.18 + 0.5 * s.shine);
        for (i, h) in s.pipes.iter().enumerate() {
            let (foot, tall, r) = nave::pipe(i);
            let l = w.level(i);
            p.halo(foot + V3::UP * (tall + h.x + 0.05), 0.12 + (0.55 + 4.0 * r) * l * lerp(0.5, 1.0, self.build), hue(i), (l - 0.15).max(0.0) * 0.42);
        }
        for i in 0..2 {
            p.halo(Nave::crown_at(i, s) + V3::UP * 0.25, 2.0, shine(255, 180, 110), 0.22 + 0.25 * w.level(i * 5 + 2));
        }
        for (i, (c, _)) in self.crowd.iter().enumerate() {
            c.draw(p, &w.kit, w.time, w.level(i));
            c.shine(p, 0.6 * w.level(i));
        }
        if let (Some(l), true) = (&self.lady, self.there > 0.1) {
            p.halo(l.bones.chest.at, 1.3, shine(220, 200, 255), 0.22 * self.there + 0.15 * w.pulse);
        }
    }
}
