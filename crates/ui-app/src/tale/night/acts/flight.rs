//! A raven as big as a ship comes out of the moon and takes her along: over a sea of fog, past
//! graves that fly, under a bridge without ends, beside a whale that is only bones, and between
//! two giants who have waited for them.

use std::collections::VecDeque;

use super::Act;
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep};
use crate::tale::canvas::{ink, shine, Grain};
use crate::tale::night::beasts::Purr;
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{take, Cam};
use crate::tale::night::figure::Pose;
use crate::tale::night::leviathan::{Whale, LEAP};
use crate::tale::night::raven::{foam, Heights, Mate, Raven, PANES};
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, Eye, Lamp, Painter, Place, Turn, V3};
use crate::tale::night::yard::{Set, EMBER, WAX};
use crate::tale::night::{Flock, World};
use crate::tale::script::Mood;
use crate::tale::Tick;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;

/// Height of the flight above the fog.
const HIGH: f32 = 9.0;
/// Seconds until it has reached her.
const SWOOP: f32 = 2.7;
/// Where new things appear, and where they are forgotten.
const AHEAD: f32 = 125.0;
const PASSED: f32 = -26.0;
/// Half the width of the graves that fly.
const ISLES: [f32; 4] = [2.7, 3.4, 2.3, 3.0];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Sight {
    Crag(usize),
    Isle(usize),
    /// Tops of trees.
    Grove(usize),
    Bridge,
    Castle,
    /// One of the two giants; they stand left and right of the way.
    Giant(f32),
}

impl Sight {
    fn common(self) -> bool {
        matches!(self, Sight::Crag(_) | Sight::Isle(_) | Sight::Grove(_))
    }
}

struct Spot {
    what: Sight,
    at: V3,
    yaw: f32,
    size: f32,
    look: f32,
}

/// A cloud that stands out of the fog, or drifts above it.
struct Puff {
    at: V3,
    size: f32,
    kind: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Shot {
    #[default]
    Moon,
    Chase,
    Wide,
    Side,
    /// From below: the bird against the sky, from behind or from the front.
    Under,
    Below,
    Top,
    /// The head of the raven, and she behind it.
    Face,
    /// She alone, over her shoulder, and she with the cat.
    Her,
    Shoulder,
    Both,
    /// Back to the giants they have just passed.
    Gate,
    /// In front of the disc of the moon.
    Disc,
    /// Back to somebody who swims behind them.
    Escort,
}

#[derive(Default)]
pub struct Flight {
    raven: Option<Raven>,
    pack: Vec<Raven>,
    land: Option<Heights>,
    spots: Vec<Spot>,
    puffs: Vec<Puff>,
    /// Way behind them in metres, and their speed.
    way: f32,
    speed: f32,
    flies: bool,
    /// Seconds since they passed between the giants.
    past: Option<f32>,
    storm: bool,
    beats: usize,
    /// Everything that has wings circles before the moon.
    turn: f32,
    ring: f32,
    dive: f32,
    /// The moon of the graveyard, and the side on which the one up here stands.
    moon: [f32; 2],
    lit: f32,
    /// Place of the camera while the raven comes, and the way from there to the moon.
    from: V3,
    ray: V3,
    shot: Shot,
    side: f32,
    whale: Option<Whale>,
    /// Seconds until it comes.
    song: f32,
    tips: VecDeque<[V3; 2]>,
    /// 1 = a black shape before the light.
    shade: f32,
    /// Seconds since the last lightning.
    quiet: f32,
}

impl Flight {
    fn fill(&mut self, w: &mut World, z: f32) {
        let r = &mut w.rng;
        // More of them stand where the view is free.
        let side = if r.chance(0.62) { self.lit } else { -self.lit };
        let pick = r.unit();
        let near = r.unit() * r.unit();
        let (what, at, size) = if pick < 0.46 {
            let (i, size) = (r.below(4), r.range(0.85, 1.5));
            (Sight::Isle(i), v3(side * (6.6 + ISLES[i] * size + 14.0 * near), r.range(3.0, 14.5), z), size)
        } else if pick < 0.76 {
            let size = r.range(0.85, 1.25);
            (Sight::Crag(r.below(4)), v3(side * (8.5 + 4.0 * size + 24.0 * near), 0.0, z), size)
        } else {
            (Sight::Grove(r.below(4)), v3(side * r.range(3.0, 24.0), -4.2, z), r.range(0.9, 1.3))
        };
        let look = r.unit();
        let yaw = match what {
            Sight::Isle(_) => -side * r.range(0.1, 0.8),
            Sight::Crag(3) => r.signed() * 0.3,
            _ => r.range(0.0, TAU),
        };
        self.spots.push(Spot { what, at, yaw, size, look });
    }

    /// Something big gets its place; the small things nearby are taken away.
    fn build(&mut self, spot: Spot) {
        let at = spot.at;
        let wide = if spot.what == Sight::Bridge { 26.0 } else { 9.0 };
        self.spots.retain(|s| !s.what.common() || (s.at.z - at.z).abs() > 8.0 || (s.at.x - at.x).abs() > wide);
        self.spots.push(spot);
    }

    fn puff(w: &mut World, z: f32) -> Puff {
        let r = &mut w.rng;
        let side = if r.chance(0.5) { 1.0 } else { -1.0 };
        let kind = r.below(8);
        if r.chance(0.72) {
            Puff { at: v3(side * r.range(2.0, 40.0), r.range(-1.8, -0.6), z), size: r.range(3.4, 7.6), kind }
        } else {
            Puff { at: v3(side * r.range(11.0, 46.0), r.range(9.0, 21.0), z), size: r.range(2.6, 6.0), kind }
        }
    }

    fn take_off(&mut self, w: &mut World, t: &Tick) {
        self.flies = true;
        w.enter(Set::empty());
        w.turn_to(if self.storm { sky::STORM } else { sky::ABOVE }, 0.05);
        w.rain = if self.storm { 0.75 } else { 0.0 };
        w.dark = 1.0;
        w.white = 0.0;
        w.sky.moon = [0.60 * self.lit, 0.30];
        w.sky.high = true;
        let mut raven = Raven::new(v3(0.0, HIGH, 0.0), 1.0, 0.0);
        raven.effort = 1.0;
        self.raven = Some(raven);
        let n = 4 + w.rng.below(4);
        self.pack = (0..n)
            .map(|i| {
                let mut r = Raven::new(V3::ZERO, 0.42 + 0.12 * hash(i as i32 * 7 + 3), hash(i as i32 * 5 + 1));
                r.at = self.post(i, w.time);
                r
            })
            .collect();
        self.speed = self.cruise(t.audio.loud);
        for i in 0..21 {
            self.fill(w, 4.0 + 5.8 * i as f32);
        }
        self.puffs = (0..34).map(|i| Self::puff(w, 6.0 + 3.6 * i as f32)).collect();
        // The giants stand where they will be at the biggest moment.
        let left = t.to_peak();
        if left > 1.0 {
            for s in [-1.0f32, 1.0] {
                self.build(Spot { what: Sight::Giant(s), at: v3(11.5 * s, -5.0, left * self.speed), yaw: 0.0, size: 10.0, look: 0.5 });
            }
        }
        if left > 6.5 {
            self.build(Spot { what: Sight::Bridge, at: v3(0.0, 0.0, 3.1 * self.speed), yaw: 0.0, size: 1.0, look: 0.3 });
        }
        self.song = if left > 11.5 { 4.6 } else { 90.0 };
        let z = 36.0 + self.speed * if left > 11.5 { 9.0 } else { 4.5 };
        self.build(Spot { what: Sight::Castle, at: v3(27.0 * self.lit, -3.0, z), yaw: self.lit * 0.45, size: 1.15, look: 0.5 });
        w.flock = Flock::Wake(v3(0.0, HIGH, 0.0));
        for (i, s) in w.souls.iter_mut().enumerate() {
            s.at = v3(0.0, HIGH, -3.0 - i as f32);
            s.vel = V3::ZERO;
        }
        self.cut(w, Shot::Wide);
        w.cam.hold = if left > 6.5 { 3.5 } else { 0.0 };
    }

    fn cruise(&self, loud: f32) -> f32 {
        9.0 + 7.0 * loud
    }

    /// Place of the others: a wedge that breathes.
    fn post(&self, i: usize, time: f32) -> V3 {
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        let row = (i / 2 + 1) as f32;
        let k = i as f32;
        let own = v3(noise1(time * 0.35 + k * 9.0), noise1(time * 0.4 + k * 17.0), noise1(time * 0.3 + k * 31.0));
        v3(side * (4.4 + 2.9 * row), HIGH + 0.9 * row - 0.4, 2.4 - 3.0 * row) + own * 0.9
    }

    fn cut(&mut self, w: &mut World, shot: Shot) {
        self.shot = shot;
        if shot == Shot::Disc {
            // From so far away everything that comes along would hide them.
            let l = self.lit;
            self.spots.retain(|s| !s.what.common() || !(-16.0..6.5).contains(&(s.at.x * l)) || s.at.z > 105.0);
        }
        // Whoever looks ahead has the moon in the free part of the picture.
        self.side = match shot {
            Shot::Chase | Shot::Wide | Shot::Under | Shot::Shoulder => -self.lit,
            Shot::Side | Shot::Disc | Shot::Escort => self.lit,
            _ => -self.side,
        };
        w.cam.side = self.side;
        w.cam.cut(take(0.0, 5.0, 1.0, 1.0));
    }

    fn pick(&mut self, w: &mut World) {
        const CALM: [Shot; 14] = [
            Shot::Side,
            Shot::Face,
            Shot::Chase,
            Shot::Her,
            Shot::Under,
            Shot::Shoulder,
            Shot::Wide,
            Shot::Both,
            Shot::Below,
            Shot::Side,
            Shot::Top,
            Shot::Chase,
            Shot::Shoulder,
            Shot::Both,
        ];
        let old = self.shot;
        let mut shot = old;
        for _ in 0..8 {
            shot = CALM[w.rng.below(CALM.len())];
            if shot != old {
                break;
            }
        }
        self.cut(w, shot);
    }

    fn film(&mut self, w: &mut World, dt: f32) {
        let Some(r) = &self.raven else { return };
        let (age, s, l) = (w.cam.age, self.side, self.lit);
        let at = r.at;
        let head = r.of(v3(0.0, 1.16, 0.42)) - at;
        let (eye, to, zoom) = match self.shot {
            Shot::Moon => return,
            Shot::Chase => (v3(2.1 * l, 1.9 - 0.05 * age, -6.9 + 0.10 * age), v3(0.0, 0.55, 1.0), 0.95),
            Shot::Wide => (v3(3.1 * l, 2.4, -10.8 + 0.2 * age), v3(0.0, 0.4, 1.0), 1.0),
            Shot::Side => (v3(-4.9 * l, 1.0 + 0.05 * age, -0.6 + 0.30 * age), v3(0.0, 0.62, 0.5), 1.0),
            Shot::Under => (v3(1.5 * l, -2.9, -4.9 + 0.1 * age), v3(0.0, 0.4, 0.6), 0.95),
            Shot::Below => (v3(-1.9 * s, -2.4 + 0.08 * age, 4.6 - 0.2 * age), v3(0.0, 0.2, 0.2), 0.95),
            Shot::Top => (v3(0.8 * s, 8.8 - 0.1 * age, -3.0 + 0.2 * age), v3(0.0, 0.0, 0.7), 1.0),
            Shot::Face => (v3(-1.5 * s, 1.15, 5.1 - 0.10 * age), v3(0.0, 0.75, 0.6), 1.05),
            Shot::Her => (head + v3(-1.15 * s, 0.12, 1.95 - 0.04 * age), head - V3::UP * 0.12, 1.05),
            Shot::Shoulder => (head + v3(0.95 * l, 0.46, -1.95 + 0.05 * age), head + v3(0.0, -0.20, 1.2), 1.0),
            Shot::Both => (v3(-3.0 * s, 1.30, 2.0 - 0.12 * age), v3(0.0, 1.0, 0.95), 1.05),
            Shot::Gate => {
                let a = (0.30 + 0.13 * age) * s;
                (v3(6.4 * a.sin(), 1.0 - 0.15 * age, 6.4 * a.cos()), v3(0.0, 0.6, 0.0), 0.95)
            }
            Shot::Disc => (-Self::to_moon(w) * (15.0 - 0.3 * age), v3(0.0, 0.2, 0.0), 1.0),
            Shot::Escort => (v3(2.2 * s, 1.4, 5.8 - 0.1 * age), v3(0.0, 0.8, 0.0), 0.95),
        };
        w.cam.track(dt, at + eye, at + to, zoom, 0.24);
    }

    fn to_moon(w: &World) -> V3 {
        let [yaw, up] = w.sky.moon;
        v3(yaw.sin() * up.cos(), up.sin(), yaw.cos() * up.cos())
    }
}

impl Act for Flight {
    fn begin(&mut self, w: &mut World, t: &Tick) {
        self.storm = t.chapter().mood == Mood::Wild;
        self.moon = w.sky.moon;
        self.lit = self.moon[0].signum();
        self.side = -self.lit;
        w.turn_to(sky::SILVER, 0.1);
        let z = w.rng.range(18.0, 30.0);
        let at = w.set.path.at(z);
        w.arrive(at, 0.0);
        w.make_room(at, 2.2);
        // It comes straight out of the moon, and nothing stands in the way.
        let yaw = self.moon[0];
        for k in 1..5 {
            w.make_room(at + v3(yaw.sin(), 0.0, yaw.cos()) * (5.0 * k as f32), 2.6 + 0.5 * k as f32);
        }
        w.girl.place(at, yaw * 0.6);
        w.cam.side = self.side;
        let mut shot = take(0.0, 3.3, 1.05, 1.75).lens(1.05).moves(0.0, 0.0, 0.0);
        shot.turn = w.moonward(yaw * 0.6, w.cam.side, 1.05);
        let (eye, to) = Cam::spot(&shot, 0.0, at, yaw * 0.6);
        self.from = eye;
        self.ray = w.sky.seen_moon(&Eye::aim(eye, to, shot.zoom, self.side));
        w.cam.cut(shot);
        self.shot = Shot::Moon;
        let mut raven = Raven::new(self.from + self.ray * 30.0, 1.0, 0.0);
        raven.yaw = yaw + PI;
        raven.effort = 1.0;
        self.raven = Some(raven);
        self.shade = 1.0;
        self.land = Some(Heights::new(&mut w.rng, &w.kit));
        let World { sky, rng, .. } = w;
        sky.climb(rng);
    }

    fn welcome(&self) -> bool {
        false
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let hit = a.beat || a.kick;
        if hit {
            self.beats += 1;
        }
        let since = t.since();
        if !self.flies {
            let Some(r) = &mut self.raven else { return };
            // Out of the moon, down to her, and over her.
            let k = (since / SWOOP).min(1.1);
            // At first it flies across the disc, where one can see how big it is.
            let near = smoothstep(0.50, 1.0, k);
            let girl = w.girl.at;
            let yaw = self.moon[0];
            let across = v3(yaw.cos(), 0.0, -yaw.sin()) * (self.lit * 9.5 * smoothstep(0.52, 0.0, k));
            let far = self.from + self.ray * (24.0 * (1.0 - smoothstep(0.36, 1.0, k))) + across;
            r.at = far.to(girl + V3::UP * 2.7, near);
            let turned = smoothstep(0.26, 0.60, k);
            r.yaw = yaw - self.lit * (PI * 0.5 + PI * 0.5 * turned);
            r.roll = -self.lit * (0.35 + 0.65 * (PI * turned).sin()) * (1.0 - smoothstep(0.5, 0.7, k));
            r.pitch = lerp(0.05, 0.55, smoothstep(0.62, 0.98, k));
            r.brakes = smoothstep(0.55, 0.9, k);
            r.effort = 1.0;
            r.step(dt, a);
            self.shade = 1.0 - near;
            let up = r.at;
            w.girl.gaze = Some(up);
            w.girl.pose = if k > 0.72 {
                Pose::Reach
            } else if k > 0.3 {
                Pose::Lift
            } else {
                Pose::Stand
            };
            w.cat.mood = if k > 0.35 { Purr::Hiss } else { Purr::Sit };
            w.cat.gaze = Some(up);
            w.gust = w.gust.max(0.9 * near);
            w.wind = (Self::to_moon(w).flat() * -1.0).unit() * (0.8 + 3.0 * near);
            if near > 0.1 && w.rng.rate(60.0 * near, dt) {
                let p = girl + v3(w.rng.signed() * 3.0, 0.1, w.rng.signed() * 3.0);
                let vel = v3(w.rng.signed(), w.rng.range(0.6, 2.0), w.rng.signed());
                w.bits.add(&mut w.rng, Bit::Leaf, p, vel, 1.8, ink(112, 74, 70));
            }
            w.dark = w.dark.max(smoothstep(0.94, 1.0, k));
            w.cam.shake = w.cam.shake.max(0.5 * near);
            let yaw = w.girl.yaw;
            w.cam.follow(dt, girl, yaw);
            if k >= 1.0 {
                self.take_off(w, t);
                self.film(w, dt);
            }
            return;
        }

        let left = t.to_peak();
        // Time holds its breath when they come through the gate; then they are faster than before.
        let rush = self.past.map_or(1.0, |p| lerp(0.40, 1.0, smoothstep(1.0, 2.2, p)) * (1.0 + 0.5 * smoothstep(10.0, 4.0, p)));
        let cruise = self.cruise(a.loud) * rush;
        ease(&mut self.speed, cruise, if self.past.is_some_and(|p| p < 0.3) { 0.05 } else { 0.6 }, dt);
        let on = self.speed * dt;
        self.way += on;
        w.wind = v3(0.0, 0.1, -self.speed * 0.45);

        // The great moment: between the giants, and out into the light.
        if self.past.is_none() && left < 0.02 {
            self.past = Some(0.0);
            w.white = 0.9;
            w.flare = 1.2;
            w.gust = 1.0;
            w.cam.shake = 1.0;
            w.cam.hold = 0.0;
            w.turn_to(sky::GLORY, 0.5);
            w.rain = 0.0;
            w.sky.moon = [0.60 * self.lit, 0.33];
            for _ in 0..90 {
                let at = v3(w.rng.signed() * 8.0, HIGH + w.rng.signed() * 5.0, w.rng.range(-8.0, 6.0));
                let vel = v3(w.rng.signed(), w.rng.signed(), -1.0);
                let hue = if w.rng.chance(0.45) { ink(236, 228, 240) } else { ink(40, 38, 58) };
                w.bits.add(&mut w.rng, Bit::Feather, at, vel, 5.0, hue);
            }
            self.cut(w, Shot::Gate);
        }
        if let Some(p) = &mut self.past {
            *p += dt;
        }

        // The land comes closer and goes by.
        for s in &mut self.spots {
            s.at.z -= on;
            if matches!(s.what, Sight::Giant(_)) && self.past.is_none() && left > 0.05 {
                // They are there exactly in time.
                s.at.z += (left * self.speed - s.at.z) * (dt * 1.5).min(1.0);
            }
        }
        self.spots.retain(|s| s.at.z > if s.what.common() { PASSED } else { PASSED - 26.0 });
        while self.spots.iter().filter(|s| s.what.common()).count() < 21 {
            let last = self.spots.iter().filter(|s| s.what.common()).fold(20.0f32, |m, s| m.max(s.at.z));
            let z = (last + w.rng.range(3.0, 8.0)).min(AHEAD + 24.0);
            self.fill(w, z);
        }
        for i in 0..self.puffs.len() {
            self.puffs[i].at.z -= on;
            if self.puffs[i].at.z < -14.0 {
                let z = AHEAD - w.rng.range(0.0, 12.0);
                self.puffs[i] = Self::puff(w, z);
            }
        }

        // The raven and those who follow it.
        let end = smoothstep(2.2, 0.2, t.left());
        let wild = self.past.map_or(0.0, |p| smoothstep(9.0, 3.0, p));
        let Some(r) = &mut self.raven else { return };
        let mut bank = noise1(w.time * 0.33) + 0.5 * noise1(w.time * 0.9 + 30.0);
        if self.whale.is_some() {
            bank -= 0.4 * self.lit;
        }
        let first = self.past.is_some_and(|p| p < 1.8);
        ease(&mut self.dive, f32::from(u8::from(first)), 0.5, dt);
        r.effort = (0.18 + 0.75 * a.loud + 0.3 * wild - 0.5 * end).clamp(0.05, 1.0);
        let push = r.step(dt, a);
        r.at = v3(1.2 * noise1(w.time * 0.21 + 7.0), HIGH + 0.7 * noise1(w.time * 0.27) + 2.0 * self.dive - 3.0 * end, 0.0);
        r.yaw = 0.12 * bank;
        r.roll = 0.34 * bank;
        r.pitch = 0.07 * noise1(w.time * 0.5 + 60.0) + 0.24 * self.dive - 0.2 * end;
        if push {
            w.gust = w.gust.max(0.6);
            w.cam.shake = w.cam.shake.max(0.12 * a.bass);
        }
        if w.rng.rate(1.2 + 2.0 * a.loud, dt) {
            let at = r.of(v3(w.rng.signed() * 3.0, 0.2, -0.6));
            w.bits.add(&mut w.rng, Bit::Feather, at, v3(0.0, 0.2, -3.0), 3.0, ink(44, 42, 64));
        }
        for q in &mut self.tips {
            for p in q {
                p.z -= on;
            }
        }
        self.tips.push_front(r.tips());
        self.tips.truncate(34);
        ease(&mut self.shade, f32::from(u8::from(self.shot == Shot::Disc)) * 0.8, 0.1, dt);

        let seat = r.of(v3(0.0, 0.40, 0.42));
        let turn = r.turn();
        let (neck, head, tail) = (r.of(v3(-0.13, 0.56, 1.02)), r.of(v3(0.0, 0.66, 1.56)), r.of(v3(0.0, 0.36, -0.55)));
        let (yaw, at) = (r.yaw, r.at);
        w.girl.pose = Pose::Ride;
        w.girl.seat(seat, turn);
        let song = self.whale.as_ref().map(Whale::chest);
        let cheer = self.past.is_some_and(|p| p < 5.0) || song.is_none() && (self.beats / 8) % 4 == 3;
        w.girl.hold = if cheer {
            [-0.42f32, 0.42].map(|x| Some(seat + turn.of(v3(x, 1.02 + 0.10 * w.pulse, 0.10))))
        } else {
            let lift = if song.is_some() { 0.5 } else { 0.0 };
            [Some(neck), Some(seat + turn.of(v3(0.36, 0.36 + lift, 0.42 - 0.3 * lift)))]
        };
        w.girl.smile = f32::from(u8::from(cheer || song.is_some()));
        let ahead = seat + turn.of(v3(9.0 * noise1(w.time * 0.2 + 50.0), 1.0, 12.0));
        w.girl.gaze = Some(match song {
            Some(at) => at,
            None if self.shot == Shot::Her && (w.time * 0.3).fract() > 0.45 => w.cam.at,
            None => ahead,
        });
        w.cat.place(head, yaw);
        w.cat.mood = Purr::Sit;
        w.cat.gaze = song;
        if let Some(p) = &mut w.pal {
            p.carry(tail, yaw);
        }
        w.flock = Flock::Wake(at);

        let goal: Vec<V3> = (0..self.pack.len()).map(|i| self.post(i, w.time)).collect();
        for (i, (b, goal)) in self.pack.iter_mut().zip(goal).enumerate() {
            let old = b.at;
            let k = 1.0 - (-dt / 0.6).exp();
            b.at += (goal + V3::UP * (0.5 * w.bands[i * 5 % 32]) - b.at) * k;
            let side = (b.at.x - old.x) / dt.max(1e-3);
            ease(&mut b.roll, (side * 0.35).clamp(-0.6, 0.6), 0.3, dt);
            b.effort = (0.35 + 0.9 * a.bands[i * 5 % 32]).min(1.0);
            b.step(dt, a);
        }

        // Something very old comes up to listen.
        self.song -= dt;
        if self.past.is_some_and(|p| p > 8.4) && self.song > 50.0 && t.left() > LEAP + 1.4 {
            self.song = 0.0;
        }
        if self.song < 0.0 && self.whale.is_none() {
            self.song = 1e6;
            self.whale = Some(Whale::new(v3(17.5 * self.lit, 0.0, -27.0), self.speed + 5.0));
            self.cut(w, Shot::Escort);
            w.cam.hold = LEAP + 0.2;
        }
        if self.whale.as_mut().is_some_and(|b| !b.step(dt, on, a.bass)) {
            self.whale = None;
        }

        // Bats out of the castle, lightning in a storm.
        if hit && w.bats.len() < 30 {
            if let Some(c) = self.spots.iter().find(|s| s.what == Sight::Castle && s.at.z < 60.0 && s.at.z > 4.0) {
                let at = c.at + V3::UP * 15.0;
                w.bat_cloud(at, 4);
            }
        }
        for b in &mut w.bats {
            b.at.z -= on * 0.7;
        }
        self.quiet += dt;
        if self.storm && self.past.is_none() && self.quiet > 1.1 && (a.drop > 0.0 || hit && a.bass > 0.55 && w.rng.chance(0.4)) {
            self.quiet = 0.0;
            w.lightning();
        }
        ease(&mut self.ring, f32::from(u8::from(self.past.is_some_and(|p| p > 1.4))), 1.2, dt);
        self.turn += dt * (0.25 + 0.5 * a.loud) + if hit { 0.05 } else { 0.0 };

        // Pictures. While the giants come closer the view is free to the front.
        let soon = self.past.is_none() && left < 3.4;
        let p = self.past.unwrap_or(99.0);
        if soon {
            if self.shot != Shot::Wide {
                self.cut(w, Shot::Wide);
            }
        } else if self.shot == Shot::Gate && p > 3.1 {
            self.cut(w, Shot::Disc);
            w.cam.hold = 4.4;
        } else if self.shot != Shot::Gate && w.cam.due(a, 3.3) {
            self.pick(w);
        }
        self.film(w, dt);
    }

    fn end(&mut self, w: &mut World) {
        w.sky.moon = self.moon;
        w.sky.high = false;
        w.rain = 0.0;
        w.wind = v3(0.8, 0.0, 0.2);
        w.girl.hold = [None; 2];
        w.girl.pose = Pose::Stand;
        w.girl.smile = 0.0;
        w.girl.gaze = None;
        w.cat.gaze = None;
        w.cat.mood = Purr::Walk;
        w.bats.clear();
        w.flock = Flock::Train;
        w.refill();
        w.go_home();
        let at = w.set.path.at(40.0);
        w.arrive(at, 0.0);
        w.perch = Some(Mate::new(at));
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        if !self.flies {
            return;
        }
        if let Some(b) = &self.whale {
            out.push(b.lamp());
        }
        let mut near: Vec<(f32, Lamp)> = Vec::new();
        for s in &self.spots {
            let l = w.level((s.look * 31.0) as usize);
            let far = s.at.z.abs() + s.at.x.abs();
            match s.what {
                Sight::Isle(_) => near.push((far, Lamp { at: self.post_of(s, w), reach: 6.5 * s.size, color: WAX.map(|v| v * (0.55 + 0.8 * l)) })),
                Sight::Bridge => near.push((far * 0.4, Lamp { at: s.at + v3(0.0, 14.8, 0.0), reach: 13.0, color: WAX.map(|v| v * (0.7 + 0.9 * w.pulse)) })),
                Sight::Castle => near.push((far * 0.6, Lamp { at: s.at + v3(-s.at.x.signum() * 6.0, 11.0, -5.0), reach: 20.0, color: [0.95 * (0.4 + l), 0.50 * (0.4 + l), 0.60 * (0.4 + l)] })),
                Sight::Giant(side) => {
                    let k = if self.past.is_some() { 1.1 } else { 0.35 + 0.5 * w.pulse };
                    let z = if self.past.is_some() { 7.0 } else { -7.0 };
                    near.push((far * 0.5, Lamp { at: s.at + v3(-side * 8.0, 17.0, z), reach: 21.0, color: [0.75 * k, 0.80 * k, 1.0 * k] }));
                }
                _ => {}
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.extend(near.into_iter().take(6).map(|n| n.1));
        if let Some(r) = &self.raven {
            // The fog itself throws the moonlight back up.
            out.push(Lamp { at: r.at + v3(0.0, -3.5, 1.0), reach: 9.0, color: [0.26, 0.30, 0.42] });
        }
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        let Some(r) = &self.raven else { return };
        let kit = &w.kit;
        let skins = &kit.skins;
        let k = lerp(1.45, 0.42, self.shade);
        p.tint = [k, k * 0.97, k * 1.04];
        r.draw(p, kit, 0.9 + 0.6 * w.pulse);
        for b in &self.pack {
            b.draw(p, kit, 0.9);
        }
        p.tint = [1.0; 3];
        if !self.flies {
            return;
        }
        let Some(land) = &self.land else { return };
        let far = p.air.far;
        if let Some(b) = &self.whale {
            p.tint = [1.25, 1.25, 1.3];
            p.fogged(far * 1.3);
            b.draw(p, kit, w.time);
            p.fogged(far);
            p.tint = [1.0; 3];
        }
        for s in &self.spots {
            let l = w.level((s.look * 31.0) as usize);
            let at = Place::sized(s.at, Turn::yaw(s.yaw), s.size);
            match s.what {
                Sight::Crag(i) => {
                    p.glow = 0.35 + 0.95 * l;
                    p.mesh(&land.crags[i], &at, skins);
                    p.glow = 1.0;
                }
                Sight::Isle(i) => {
                    // They hang in the air and nod.
                    let turn = at.turn.then(&Turn::roll(0.05 * noise1(w.time * 0.3 + s.look * 50.0)));
                    p.glow = 0.55 + 0.75 * l;
                    p.mesh(&land.isles[i], &Place { at: at.at + V3::UP * self.nod(s, w), turn, ..at }, skins);
                    p.glow = 1.0;
                }
                Sight::Grove(i) => p.mesh(&kit.trees[i].mesh, &at, skins),
                Sight::Bridge => {
                    p.fogged(far * 1.3);
                    p.glow = 0.6 + 0.8 * w.pulse;
                    p.mesh(&land.bridge, &at, skins);
                    p.glow = 1.0;
                    p.fogged(far);
                }
                Sight::Castle => {
                    p.fogged(far * 1.8);
                    p.mesh(&land.castle, &at, skins);
                    for (i, m) in land.panes.iter().enumerate() {
                        p.glow = 0.12 + 1.25 * w.bands[(i * 2 + 1) % 32];
                        p.mesh(m, &at, skins);
                    }
                    p.glow = 1.0;
                    p.fogged(far);
                }
                Sight::Giant(side) => {
                    p.fogged(far * 1.8);
                    let awake = self.past.is_some();
                    // They look at those who come, and then after them.
                    let yaw = if awake { PI - side * 0.35 } else { side * 0.45 };
                    p.mesh(&kit.angels[usize::from(awake)], &Place { turn: Turn::yaw(yaw), ..at }, skins);
                    p.fogged(far);
                }
            }
        }
        // Clouds.
        let (f, c) = (p.air.fog, w.look.cloud);
        p.tint = std::array::from_fn(|i| f[i] * 0.95 + c[i] * 0.70);
        for q in &self.puffs {
            let z = p.view(q.at).z;
            let k = smoothstep(3.0, 11.0, z) * if q.at.y > 5.0 { 0.62 } else { 1.0 };
            if k > 0.03 {
                p.card_with(&kit.clouds[q.kind % 4], q.at, q.size, q.kind > 3, false, k);
            }
        }
        if let Some(b) = &self.whale {
            for (at, old) in b.splashes() {
                let k = smoothstep(2.0, 0.5, old);
                for i in 0..5 {
                    let a = i as f32 * 1.3;
                    let q = at + v3(a.sin(), 0.0, a.cos()) * (0.8 + 2.4 * old) - V3::UP * 1.2;
                    p.card_with(&kit.clouds[i % 4], q, 1.6 + 2.4 * old, i > 2, false, k);
                }
            }
        }
        p.tint = [1.0; 3];
        // Everything that has wings flies in a circle before the moon, and then in a heart.
        if self.ring > 0.02 {
            let mid = p.eye.at + w.sky.seen_moon(&p.eye) * 58.0;
            let (side, up) = (p.turn.x, p.turn.y);
            let heart = 0.5 - 0.5 * (((self.beats as f32 + 6.0) / 24.0).fract() * TAU).cos();
            let heart = smoothstep(0.35, 0.65, heart);
            p.fogged(400.0);
            for i in 0..44 {
                let a = i as f32 / 44.0 * TAU + self.turn;
                let (hs, hc) = a.sin_cos();
                let round = [hs, hc].map(|v| v * (23.0 + 1.8 * w.level(i) + 1.4 * w.pulse));
                let love = [16.0 * hs.powi(3), 13.0 * hc - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos() + 2.0].map(|v| v * (1.40 + 0.08 * w.pulse));
                let k = [lerp(round[0], love[0], heart), lerp(round[1], love[1], heart)];
                let k_i = i as f32;
                let own = v3(noise1(w.time * 0.7 + k_i * 5.0), noise1(w.time * 0.8 + k_i * 11.0), 0.0) * 0.9;
                let q = mid + side * ((k[0] + own.x) * self.ring) + up * ((k[1] + own.y) * self.ring);
                let f = 2 + ((w.time * 9.0 + k_i * 1.7) as usize & 1);
                p.card(&kit.crows[f], q, 2.0 + 0.8 * hash(i as i32), hc > 0.0, true);
            }
            p.fogged(far);
        }
    }

    fn ground(&self, p: &mut Painter, w: &World) {
        let g = Grain::get();
        let way = self.way;
        let f = p.air.fog;
        let [yaw, _] = w.sky.moon;
        let (sin, cos) = yaw.sin_cos();
        let disc = w.look.disc;
        let eye = p.eye.at;
        let beat = 0.10 * w.pulse;
        // The top of the fog is as bright as the fog itself, or one would see where it ends.
        let calm = p.air.calm;
        let base: [f32; 3] = std::array::from_fn(|i| f[i] / (calm[i] + 0.35 * p.air.moon[i]).max(0.05));
        p.ground(260.0, |x, z| {
            let (h, d) = foam(|a, b| g.at(a, b), x, z + way, [sin, cos]);
            // A road of light below the moon.
            let (dx, dz) = (x - eye.x, z - eye.z);
            let on = dx * sin + dz * cos;
            let off = (dx * cos - dz * sin).abs() / (3.0 + 0.34 * on.max(0.0));
            let road = (1.0 - off).max(0.0) * on.clamp(0.0, 20.0) / 20.0;
            let k = 0.60 + 0.62 * h + d.clamp(-0.40, 0.50) * (0.62 + 0.7 * road) + beat * h;
            let glint = road * (0.10 + 0.26 * h + 0.30 * d.max(0.0));
            Some(std::array::from_fn(|i| base[i] * k + disc[i] * glint))
        });
    }

    fn shadows(&self, p: &mut Painter, _: &World) {
        if let Some(r) = &self.raven {
            if self.flies {
                let flat = r.at.flat() - v3(p.air.moon_from.x, 0.0, p.air.moon_from.z) * 3.0;
                p.stain(flat, 3.4, 1.0, 0.34);
                p.stain(flat, 0.7, 2.3, 0.34);
            } else {
                let k = smoothstep(16.0, 3.0, (r.at - p.eye.at).len());
                p.stain(r.at.flat(), 3.8, 1.8, 0.5 * k);
            }
        }
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        let hue = if self.storm { shine(255, 120, 90) } else { shine(190, 240, 255) };
        if let Some(r) = &self.raven {
            for e in r.eyes() {
                p.halo(e, 0.17, hue, 0.40 + 0.3 * w.pulse);
            }
        }
        if !self.flies {
            return;
        }
        for e in self.pack.iter().flat_map(Raven::eyes) {
            p.halo(e, 0.12, hue, 0.4);
        }
        // Air that shines behind the ends of the wings.
        let pale = if self.past.is_some() { shine(255, 226, 210) } else { shine(170, 205, 255) };
        for (i, q) in self.tips.iter().enumerate().skip(1) {
            let k = 1.0 - i as f32 / 34.0;
            for a in q {
                p.dot(*a, pale, 0.42 * k * k, true);
            }
        }
        if let Some(b) = &self.whale {
            b.shine(p, &w.kit, w.time);
        }
        for s in &self.spots {
            let l = w.level((s.look * 31.0) as usize);
            match s.what {
                Sight::Isle(i) => {
                    let r = ISLES[i] * s.size;
                    p.halo(self.post_of(s, w), (0.9 + 0.8 * l) * s.size, EMBER, 0.42 + 0.35 * l);
                    for k in 0..3 {
                        let a = k as f32 * 2.1 + i as f32;
                        let q = v3(a.sin() * r * 0.55, (-3.2 - 0.8 * k as f32) * s.size, a.cos() * r * 0.55);
                        p.halo(s.at + Turn::yaw(s.yaw).of(q) + V3::UP * self.nod(s, w), 0.6 + 0.5 * l, EMBER, 0.32 + 0.3 * l);
                    }
                }
                Sight::Bridge => {
                    p.halo(s.at + v3(0.0, 14.9, 0.0), 2.0 + 0.9 * w.pulse, EMBER, 0.5 + 0.3 * w.pulse);
                    for x in [-9.0f32, 0.0, 9.0] {
                        p.halo(s.at + v3(x, 23.6, -1.3), 1.2, EMBER, 0.42 + 0.3 * w.pulse);
                    }
                }
                Sight::Castle => {
                    for i in 0..3 {
                        let l = w.bands[(i * 9 + 3) % PANES];
                        p.halo(s.at + v3(0.0, 9.0 + 4.0 * i as f32, 0.0) * s.size, 6.0, shine(255, 140, 170), 0.10 + 0.30 * l);
                    }
                }
                Sight::Giant(side) => {
                    let k = if self.past.is_some() { 1.0 } else { 0.25 + 0.3 * w.pulse };
                    p.halo(s.at + v3(-side * 0.8, 2.25 * s.size, -1.2), 2.6 + 3.0 * k, shine(200, 226, 255), 0.4 * k);
                }
                _ => {}
            }
        }
    }
}

impl Flight {
    fn nod(&self, s: &Spot, w: &World) -> f32 {
        0.35 * noise1(w.time * 0.4 + s.look * 90.0) + 0.25 * w.level((s.look * 31.0) as usize)
    }

    /// The lamp on one of the graves that fly.
    fn post_of(&self, s: &Spot, w: &World) -> V3 {
        let Sight::Isle(i) = s.what else { return s.at };
        let r = ISLES[i] * s.size;
        let x = if i % 2 == 0 { 0.66 } else { -0.70 };
        s.at + Turn::yaw(s.yaw).of(v3(x * r, 2.62 * s.size, -0.1 * r)) + V3::UP * self.nod(s, w)
    }
}
