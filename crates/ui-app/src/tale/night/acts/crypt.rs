//! The choir under the church. It has been without a first voice for a hundred years: the master
//! conducts, but nobody makes a sound. Then the girl takes the empty place and sings one note,
//! and it runs over the walls until every skull sings along.

use std::collections::VecDeque;

use super::Act;
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{ease, noise1, smoothstep, Spring};
use crate::tale::canvas::{dim, ink, shine, Grain};
use crate::tale::night::beasts::Purr;
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{take, Take};
use crate::tale::night::figure::{Body, Extra, Pose, Who};
use crate::tale::night::ossuary::{seat, voice, Pal, Vault, DESK, MID, PLACE, TIERS};
use crate::tale::night::shapes::rod;
use crate::tale::night::skins::Look as Tex;
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, Lamp, Painter, Place, Turn, V3};
use crate::tale::night::yard::{Candles, Set, WAX};
use crate::tale::night::{Flock, World};
use crate::tale::Tick;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;

/// One skull of the choir. Every one listens to a frequency of its own.
struct Singer {
    at: V3,
    yaw: f32,
    size: f32,
    /// 0 = still asleep.
    awake: f32,
    called: bool,
    jaw: Spring,
    hop: Spring,
    voice: f32,
    cap: Option<usize>,
    /// Turns its head after her.
    look: f32,
}

/// A note one can see.
struct Note {
    at: V3,
    vel: V3,
    age: f32,
    look: usize,
    seed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Shot {
    #[default]
    Enter,
    Hall,
    /// Skulls from wall to wall.
    Wall,
    Master,
    Her,
    /// Both of them, seen from the choir.
    Faces,
    Roof,
    Small,
}

#[derive(Default)]
pub struct Crypt {
    vault: Option<Vault>,
    choir: Vec<Singer>,
    master: Option<Body>,
    /// Number of beats, seconds since the last one, and which way the choir sways.
    beats: usize,
    rest: f32,
    sway: Spring,
    /// Way of the baton through the air.
    trail: VecDeque<V3>,
    baton: V3,
    /// Seconds since he has seen her, and since she sang.
    met: Option<f32>,
    sung: Option<f32>,
    wave: f32,
    fire: f32,
    swing: [Spring; 2],
    notes: Vec<Note>,
    bow: f32,
    /// The small one is still on its ledge.
    small: bool,
    shot: Shot,
    side: f32,
}

const HER: [Take; 4] = [take(PI - 0.5, 2.5, 1.35, 1.2), take(PI + 0.55, 1.75, 1.5, 1.38).moves(0.06, 0.0, 0.0), take(PI - 0.25, 3.3, 0.5, 1.5).moves(-0.04, 0.05, 0.0), take(PI + 0.9, 3.0, 2.3, 1.2)];
const HIM: [Take; 3] = [take(PI - 0.6, 2.2, 1.5, 1.45), take(PI + 0.45, 1.75, 1.75, 1.55).moves(0.06, 0.0, 0.0), take(0.55, 2.9, 2.0, 1.5).moves(-0.05, 0.0, 0.0)];

/// Where the small one listens to her.
const SMALL: V3 = v3(-0.85, 0.0, 1.05);

/// Where it waits until it dares.
fn ledge() -> V3 {
    let a = 0.98f32;
    MID + v3(a.sin() * (TIERS[0].0 - 0.18), TIERS[0].1, a.cos() * (TIERS[0].0 - 0.18))
}

impl Crypt {
    fn cut(&mut self, w: &mut World) {
        self.side = -self.side;
        w.cam.side = self.side;
        w.cam.cut(HER[0]);
        let (list, at, yaw): (&[Take], V3, f32) = match self.shot {
            Shot::Her => (&HER, w.girl.at, PI),
            Shot::Master => (&HIM, DESK, self.master.as_ref().map_or(0.0, |m| m.yaw)),
            _ => return,
        };
        let World { cam, rng, .. } = w;
        cam.next(rng, list, at, yaw, Vault::clear);
    }

    fn pick(&mut self, w: &mut World) {
        let list: &[Shot] = match self.sung {
            None if self.met.is_none() => &[Shot::Enter],
            None => &[Shot::Hall, Shot::Master, Shot::Wall, Shot::Her],
            Some(_) if w.pal.is_some() => &[Shot::Wall, Shot::Hall, Shot::Faces, Shot::Small, Shot::Her, Shot::Roof, Shot::Master, Shot::Wall],
            Some(_) => &[Shot::Wall, Shot::Hall, Shot::Faces, Shot::Her, Shot::Roof, Shot::Master, Shot::Wall],
        };
        let old = self.shot;
        for _ in 0..6 {
            self.shot = list[w.rng.below(list.len())];
            if self.shot != old {
                break;
            }
        }
        self.cut(w);
    }

    fn film(&mut self, w: &mut World, dt: f32) {
        let (age, s) = (w.cam.age, self.side);
        if !matches!(self.shot, Shot::Her | Shot::Master) {
            w.cam.side = 0.0;
        }
        match self.shot {
            Shot::Enter => {
                let at = w.girl.at.flat();
                w.cam.track(dt, at + v3(1.0, 1.42 + 0.04 * age, -3.1 + 0.05 * age), at + v3(1.6, 2.15, 6.0), 1.0, 0.28);
            }
            Shot::Hall => w.cam.track(dt, v3(0.35 * s * (0.6 - 0.12 * age), 1.60 + 0.03 * age, -1.0 + 0.07 * age), v3(0.0, 1.95, 4.0), 1.0, 0.34),
            Shot::Wall => {
                let a = s * (0.95 - 0.07 * age);
                w.cam.track(dt, MID + v3(-a.sin() * 0.7, 1.95, -a.cos() * 0.7), MID + v3(a.sin() * 3.7, 1.72, a.cos() * 3.7), 1.08, 0.34);
            }
            Shot::Faces => w.cam.track(dt, v3(-0.2 * s, 2.35 + 0.05 * age, 5.05), v3(0.12 * s, 1.15, 0.6), 0.84, 0.34),
            Shot::Roof => w.cam.track(dt, v3(0.7 * s * (1.0 - 0.1 * age), 5.0 - 0.08 * age, -0.9), v3(0.0, 0.5, 3.3), 0.92, 0.34),
            Shot::Her => {
                let at = w.girl.at;
                w.cam.follow(dt, at, PI);
            }
            Shot::Master => w.cam.follow(dt, DESK, 0.0),
            Shot::Small => {
                // Down on the floor where it lives: it on the left, she on the right.
                let x = SMALL.x + 1.15;
                w.cam.track(dt, v3(x, 0.46 + 0.02 * age, SMALL.z - 1.62 + 0.03 * age), v3(x, 0.84, 4.0), 1.0, 0.34);
            }
        }
    }

    /// Moves his arms: down, in, out, up, wider when the music is loud.
    fn conduct(&mut self, w: &World, a: &BarAudio, dt: f32) {
        let Some(m) = &mut self.master else { return };
        let turn = Turn::yaw(m.yaw);
        let wide = 0.45 + 0.75 * a.loud;
        let four = [v3(0.20, 0.96, 0.46), v3(0.02, 1.20, 0.48), v3(0.56, 1.24, 0.34), v3(0.28, 1.66, 0.24)];
        let q = four[self.beats % 4];
        let mid = v3(0.26, 1.24, 0.42);
        let q = mid + (q - mid) * wide + v3(0.0, 0.05 * noise1(w.time * 2.0), 0.0);
        m.hold[1] = Some(m.at + turn.of(q * m.size));
        // The other hand calls the side of the choir whose turn it is, or beats along.
        let bar = self.beats / 4;
        let left = if bar % 3 == 2 { v3(-0.62, 1.42 + 0.10 * noise1(w.time * 1.1), 0.42) } else { v3(-q.x, q.y, q.z) };
        m.hold[0] = Some(m.at + turn.of(left * m.size));
        m.goal_yaw = 0.75 * noise1(w.time * 0.23) + if bar % 3 == 2 { -0.4 } else { 0.15 };
        m.gaze = if bar % 4 == 3 { Some(w.girl.eyes()) } else { None };
        if a.drop > 0.0 {
            m.toss = m.toss.max(0.22);
        }
        ease(&mut m.toss, 0.0, 0.12, dt);
    }
}

impl Act for Crypt {
    fn begin(&mut self, w: &mut World, _: &Tick) {
        w.enter(Set::empty());
        w.turn_to(sky::CRYPT, 0.1);
        w.wind = v3(0.1, 0.0, 0.1);
        self.vault = Some(Vault::new(&w.kit.skull));
        self.small = w.pal.is_none();
        self.side = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        w.arrive(v3(-0.2, 0.0, -4.5), 0.0);
        self.choir = (0..32)
            .map(|i| {
                let (at, yaw, size) = seat(i);
                let cap = w.rng.chance(0.24).then(|| w.rng.below(3));
                Singer { at, yaw, size, awake: 0.0, called: false, jaw: Spring::default(), hop: Spring::default(), voice: 0.0, cap, look: 0.0 }
            })
            .collect();
        for (t, (r, high, _, n)) in TIERS.into_iter().enumerate() {
            for i in 0..n - 1 {
                if w.rng.chance(0.55) {
                    let a = -1.70 + 3.40 * (i as f32 + 0.5 + 0.2 * w.rng.signed()) / (n - 1) as f32;
                    let look = w.rng.unit();
                    let k = r - if t == 2 { 0.10 } else { 0.24 };
                    w.set.candles.push(Candles { at: MID + v3(a.sin() * k, high, a.cos() * k), burn: 0.0, lit: false, look });
                }
            }
        }
        for at in [v3(-1.2, 0.0, -3.4), v3(1.2, 0.0, -3.4), v3(-1.2, 0.0, -0.4), v3(1.2, 0.0, -0.4), v3(-2.5, 0.0, 1.4), v3(2.5, 0.0, 1.4)] {
            let look = w.rng.unit();
            w.set.candles.push(Candles { at, burn: 0.0, lit: false, look });
        }
        let mut m = Body::new(Who::Gent, DESK, 0.0);
        match w.rng.below(4) {
            0 => m.worn.push(Extra::Crown),
            1 => {}
            _ => m.worn.push(Extra::Hat),
        }
        self.master = Some(m);
        self.baton = DESK + V3::UP * 1.5;
        w.cam.cut(HER[0]);
        w.cam.side = 0.0;
    }

    fn welcome(&self) -> bool {
        false
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.rest += dt;
        let hit = (a.beat || a.kick) && self.rest > 0.20;
        if hit {
            self.beats += 1;
            self.rest = 0.0;
        }
        self.sway.step(if self.beats.is_multiple_of(2) { 1.0 } else { -1.0 }, 1.5, 0.75, dt);
        let left = t.left();
        ease(&mut self.bow, f32::from(u8::from(left < 2.2)), 0.22, dt);

        // She comes down the way between the pillars and takes the empty place.
        let to = PLACE - w.girl.at;
        let far = to.flat().len();
        let inside = w.girl.at.z >= -0.3;
        let there = w.girl.walk_to(if inside { PLACE } else { v3(0.5, 0.0, 0.4) }, if inside { 1.35 } else { 1.55 }, dt) && inside;
        w.girl.at.y = PLACE.y * smoothstep(0.85, 0.50, far);
        w.girl.floor = w.girl.at.y;
        w.girl.pose = Pose::Stand;
        w.girl.gaze = Some(DESK + V3::UP * 1.7);
        if there {
            w.girl.goal_yaw = PI + 0.12;
        }
        w.heel(dt);
        if self.met.is_none() && far < 4.4 {
            self.met = Some(0.0);
        }
        if let Some(m) = &mut self.met {
            *m += dt;
        }
        let met = self.met.unwrap_or(-1.0);

        // One note.
        let ripe = there && met > 2.0;
        if self.sung.is_none() && (ripe && (t.to_peak() < 0.05 || t.since() > 0.62 * (t.since() + left)) && (hit || self.rest > 0.8) || left < 6.0) {
            self.sung = Some(0.0);
            w.flare = 1.3;
            w.white = 0.30;
            w.gust = 0.8;
            w.cam.shake = 0.5;
            w.turn_to(sky::CHOIR, 2.0);
            self.shot = Shot::Hall;
            self.cut(w);
        }
        if let Some(s) = &mut self.sung {
            *s += dt;
            let s = *s;
            self.wave += dt * (2.2 + 3.2 * s.min(2.0));
            if s < 2.6 {
                w.girl.pose = Pose::Cheer;
                w.girl.gaze = Some(v3(0.0, 4.0, -3.0));
            } else if (self.beats / 8) % 3 == 1 {
                w.girl.pose = Pose::Lift;
            }
            ease(&mut self.fire, 1.0, 0.7, dt);
        }

        // The master.
        if let Some(m) = &mut self.master {
            m.hold = [None; 2];
            m.pose = Pose::Stand;
            if met < 0.0 {
                // Tries it again, but nothing comes.
                m.goal_yaw = 0.25 * noise1(w.time * 0.5);
                m.pose = if (w.time * 0.35).fract() > 0.62 { Pose::Weep } else { Pose::Stand };
            } else if met < 2.0 {
                let d = (w.girl.at - m.at).flat();
                m.goal_yaw = d.x.atan2(d.z);
                m.gaze = Some(w.girl.eyes());
                m.pose = Pose::Bow(smoothstep(0.25, 0.7, met) * smoothstep(1.7, 1.2, met));
            }
        }
        if met >= 2.0 {
            self.conduct(w, a, dt);
        }
        if self.bow > 0.05 {
            if let Some(m) = &mut self.master {
                m.hold = [None; 2];
                m.goal_yaw = PI * 0.5;
                m.pose = Pose::Bow(self.bow);
            }
            w.girl.pose = Pose::Bow(self.bow * 0.8);
            w.girl.goal_yaw = -PI * 0.5 - 0.4;
        }
        if let Some(m) = &mut self.master {
            m.step(dt, a, w.wind);
            let hand = m.palm(1);
            let way = ((hand - m.bones.fore[1].at).unit() + V3::UP * 0.45 + m.front() * 0.35).unit();
            self.baton = hand + way * 0.46;
            self.trail.push_front(self.baton);
            self.trail.truncate(20);
        }

        // The choir.
        let from = w.girl.at.flat();
        let mut out: Vec<(V3, V3)> = Vec::new();
        for (i, s) in self.choir.iter_mut().enumerate() {
            let near = self.sung.is_some() && (s.at - from).len() < self.wave;
            if near && !s.called {
                s.called = true;
                s.jaw.v += 9.0;
                s.hop.v += 1.6;
                let at = s.at + V3::UP * (0.12 * s.size);
                w.bits.burst(&mut w.rng, Bit::Puff, at, 0.9, 4, 1.4, |_| ink(150, 140, 136));
                w.bits.burst(&mut w.rng, Bit::Ember, at, 1.2, 6, 1.4, |r| if r > 0.5 { shine(255, 206, 130) } else { shine(150, 240, 226) });
            }
            ease(&mut s.awake, f32::from(u8::from(s.called)), 0.22, dt);
            // Until then all of them only watch her.
            let d = w.girl.at - s.at;
            let to = (d.x.atan2(d.z) - s.yaw + PI).rem_euclid(TAU) - PI;
            ease(&mut s.look, if s.called { 0.0 } else { to.clamp(-0.75, 0.75) }, if s.called { 0.15 } else { 0.45 }, dt);
            let l = a.bands[i];
            // A few try, long before; it is only a rattle.
            let try_it = if s.called { 1.0 } else if i % 5 == self.beats % 5 && met > 2.0 { 0.35 } else { 0.0 };
            let open = (1.25 * l).min(1.2).powf(1.3) * 0.66 * try_it * (1.0 - self.bow);
            s.jaw.step(open, 7.0, 0.55, dt);
            s.jaw.x = s.jaw.x.clamp(0.0, 0.75);
            voice(l * s.awake, dt, &mut s.voice);
            let tier = usize::from(i >= TIERS[0].3) + usize::from(i >= TIERS[0].3 + TIERS[1].3);
            if hit && (self.beats + tier).is_multiple_of(2) {
                s.hop.v += s.awake * (0.7 + 1.1 * a.bass);
            }
            s.hop.step(0.0, 2.6, 0.40, dt);
            if s.called && l > 0.50 && w.rng.rate(0.55 * l, dt) && self.notes.len() < 46 {
                let front = v3(s.yaw.sin(), 0.0, s.yaw.cos());
                out.push((s.at + front * (0.12 * s.size) - V3::UP * (0.08 * s.size), front));
            }
        }
        if self.sung.is_some() && w.rng.rate(0.6 + 1.6 * a.mid, dt) {
            let e = w.girl.eyes();
            let f = w.girl.front();
            out.push((e + f * 0.15 - V3::UP * 0.08, f));
        }
        for (at, front) in out {
            let r = &mut w.rng;
            let vel = front * r.range(0.5, 1.1) + v3(r.signed() * 0.3, r.range(0.5, 1.0), r.signed() * 0.3);
            self.notes.push(Note { at, vel, age: 0.0, look: r.below(6), seed: r.unit() * 90.0 });
        }
        for n in &mut self.notes {
            // All of them join a stream that winds up into the dome.
            n.age += dt;
            let d = (n.at - MID).flat();
            let r = d.len().max(0.1);
            let out = d * (1.0 / r);
            let round = v3(out.z, 0.0, -out.x);
            let wide = 2.5 + 0.5 * noise1(n.seed);
            let to = round * 1.7 + out * (1.2 * (wide - r)) + V3::UP * (0.55 + 0.4 * noise1(n.age * 1.3 + n.seed));
            n.vel += (to - n.vel) * (1.0 - (-dt / 0.55).exp());
            n.at += n.vel * dt;
        }
        self.notes.retain(|n| n.age < 5.0 && n.at.y < 5.6);

        for c in &mut w.set.candles {
            let near = (c.at - from).len();
            c.lit |= self.sung.is_some() && near < self.wave || c.at.y < 0.1 && c.at.z < w.girl.at.z + 1.0 && c.at.z < 0.5;
        }
        for (i, h) in self.swing.iter_mut().enumerate() {
            if hit {
                h.v += [0.24, -0.20][i] * a.bass * (0.3 + 0.7 * self.fire) * if h.v >= 0.0 { 1.0 } else { -1.0 };
            }
            h.step(0.0, 0.32, 0.05, dt);
            h.x = h.x.clamp(-0.42, 0.42);
        }
        if a.drop > 0.0 || hit && a.bass > 0.75 && w.rng.chance(0.4) {
            for _ in 0..6 {
                let at = v3(w.rng.signed() * 3.6, 5.4, w.rng.range(0.0, 5.0));
                w.bits.add(&mut w.rng, Bit::Splinter, at, V3::ZERO, 2.0, ink(150, 138, 126));
            }
        }

        // The smallest of all takes heart, climbs down and never leaves her again.
        if self.small && self.sung.is_some_and(|s| s > 3.6) && left > 5.0 && hit {
            self.small = false;
            w.pal = Some(Pal::new(ledge(), PI + 0.98));
            w.pal_to = Some(SMALL);
            self.shot = Shot::Small;
            self.cut(w);
        }
        if self.sung.is_some_and(|s| s > 1.0) {
            w.flock = Flock::Ring(v3(0.0, 3.5, 2.6), 1.7);
        }
        if let Some(p) = &w.pal {
            let at = p.at;
            w.cat.gaze = Some(at + V3::UP * 0.2);
        }

        // Pictures.
        if self.shot == Shot::Enter {
            if met > 0.9 && (hit || met > 1.6) {
                self.shot = Shot::Hall;
                self.cut(w);
            }
        } else if w.cam.due(a, 3.3) {
            self.pick(w);
        }
        self.film(w, dt);
    }

    fn end(&mut self, w: &mut World) {
        if w.pal.is_none() {
            let at = w.girl.at.flat();
            w.pal = Some(Pal::new(at, 0.0));
        }
        w.girl.pose = Pose::Stand;
        w.girl.gaze = None;
        let at = w.girl.at.flat();
        w.girl.place(at, 0.0);
        w.cat.gaze = None;
        w.cat.mood = Purr::Walk;
        w.flock = Flock::Train;
        w.go_home();
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        let sum = |i: usize| (0..6).map(|k| w.level(i + k * 2)).sum::<f32>() / 6.0;
        for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let hot = self.fire * (0.20 + 0.72 * sum(i));
            let cold = 0.42 * (1.0 - self.fire);
            out.push(Lamp { at: MID + v3(2.0 * s, 2.5, 0.9), reach: 6.0, color: [1.05 * hot + 0.45 * cold, 0.66 * hot + 0.66 * cold, 0.46 * hot + 0.95 * cold] });
        }
        for i in 0..2 {
            let l = self.fire * (0.32 + 0.4 * w.level(i * 5 + 2));
            out.push(Lamp { at: Vault::ring_at(i, self.swing[i].x) + V3::UP * 0.3, reach: 5.5, color: WAX.map(|v| v * l) });
        }
        // The night looks in through the door.
        out.push(Lamp { at: v3(0.0, 2.9, -6.9), reach: 6.5, color: [0.34, 0.50, 0.72] });
        out.push(Lamp { at: DESK + v3(0.25, 1.55, 0.30), reach: 2.8, color: WAX.map(|v| v * 0.8) });
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        let Some(v) = &self.vault else { return };
        let kit = &w.kit;
        let skins = &kit.skins;
        v.draw(p, skins, [self.swing[0].x, self.swing[1].x]);
        for (i, s) in self.choir.iter().enumerate() {
            if !p.sees(s.at, 0.2 * s.size) {
                continue;
            }
            let tier = usize::from(i >= TIERS[0].3) + usize::from(i >= TIERS[0].3 + TIERS[1].3);
            let roll = 0.13 * s.awake * self.sway.x * if tier % 2 == 0 { 1.0 } else { -1.0 } * (1.0 - self.bow);
            let up = s.hop.x.max(0.0) * 0.6;
            let turn = Turn::yaw(s.yaw + s.look).then(&Turn::roll(roll)).then(&Turn::pitch(0.42 * s.jaw.x - 0.60 * self.bow));
            let at = Place::sized(s.at + V3::UP * (up + 0.02 * s.size * s.jaw.x), turn, s.size);
            kit.skull.draw(p, &at, s.jaw.x, 0.24 + s.awake * (0.36 + 0.8 * s.voice), 0.25 + 1.15 * s.voice, skins);
            if let Some(c) = s.cap {
                p.mesh(&kit.caps[c], &Place { at: at.of(v3(0.0, 0.03 + 0.3 * up, 0.0)), ..at }, skins);
            }
        }
        if self.small {
            Pal::new(ledge(), PI + 0.98).draw(p, kit, 0.3 * self.fire + 0.1);
        }
        if let Some(m) = &self.master {
            p.tint = [1.25; 3];
            m.draw(p, skins);
            p.tint = [1.0; 3];
            rod(p, self.baton, 0.006, m.palm(1), 0.012, Tex::Skull, skins);
        }
        // Light on his desk.
        let desk = Candles { at: DESK + v3(0.25, 1.36, 0.50), burn: 1.0, lit: true, look: 0.4 };
        kit.draw_candles(p, &desk, w.level(9), w.time, 0.1);
        for i in 0..2 {
            let mid = Vault::ring_at(i, self.swing[i].x);
            for k in 0..6 {
                let a = (k as f32 + 0.5) / 6.0 * TAU;
                let c = Candles { at: mid + v3(a.sin() * 0.62, 0.04, a.cos() * 0.62), burn: self.fire, lit: true, look: (k as f32 * 0.37 + i as f32 * 0.21).fract() };
                kit.draw_candles(p, &c, w.level(k + 3 * i), w.time, self.swing[i].v);
            }
        }
        for n in &self.notes {
            let grow = smoothstep(0.0, 0.25, n.age) * smoothstep(5.0, 4.2, n.age) * smoothstep(1.5, 2.6, p.view(n.at).z);
            if grow > 0.2 {
                p.card(&kit.notes[n.look], n.at, 0.27 * grow, false, false);
            }
        }
    }

    fn ground(&self, p: &mut Painter, w: &World) {
        let g = Grain::get();
        let from = w.girl.at.flat();
        let (wave, on) = (self.wave, self.sung.is_some_and(|s| s < 3.0));
        let beat = 0.5 * w.pulse * self.fire;
        p.ground(26.0, |x, z| {
            let fine = g.at((x * 60.0) as i32 + 900, (z * 60.0) as i32 + 900);
            let (dx, dz) = (x - MID.x, z - MID.z);
            let r = dx.hypot(dz);
            let mut c = if r < 1.9 {
                // A star of two stones, turned towards the choir.
                let ang = (dx.atan2(dz) / TAU * 8.0).rem_euclid(1.0) - 0.5;
                let tip = 1.75 * (1.0 - 1.55 * ang.abs());
                let edge = r > 1.78 || (r - tip).abs() < 0.03;
                if edge { [0.09, 0.08, 0.09] } else if r < tip { if ang > 0.0 { [0.66, 0.56, 0.46] } else { [0.44, 0.34, 0.32] } } else { [0.20, 0.17, 0.20] }
            } else {
                let row = (z * 1.1 + 40.0).floor();
                let shift = if row as i32 % 2 == 0 { 0.0 } else { 0.5 };
                let (u, v) = ((x * 0.9 + 40.0 + shift).fract(), (z * 1.1 + 40.0).fract());
                let id = ((x * 0.9 + 40.0 + shift).floor() * 0.618 + row * 0.37).rem_euclid(1.0);
                if u < 0.03 || v < 0.035 { [0.06, 0.055, 0.06] } else { [0.24 + 0.10 * id, 0.21 + 0.09 * id, 0.21 + 0.07 * id] }
            };
            if x.abs() < 0.74 && z < 0.1 {
                let d = (x.abs() + ((z.rem_euclid(0.7)) - 0.35).abs()) % 0.35;
                c = if x.abs() > 0.66 { [0.60, 0.44, 0.24] } else if d < 0.045 { [0.56, 0.22, 0.32] } else { [0.36, 0.09, 0.17] };
            }
            let mut k = 0.80 + 0.45 * fine;
            if r < 1.9 {
                k *= 1.0 + beat;
            }
            if on {
                // Her note runs over the floor.
                let d = ((x - from.x).hypot(z - from.z) - wave).abs();
                k *= 1.0 + 2.6 * (1.0 - d / 0.45).max(0.0);
            }
            Some(c.map(|v| v * k))
        });
    }

    fn shadows(&self, p: &mut Painter, w: &World) {
        if let Some(pal) = &w.pal {
            p.stain(pal.at.flat(), 0.16, 0.14, 0.45);
        }
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        for s in &self.choir {
            if s.voice > 0.12 {
                let front = v3(s.yaw.sin(), 0.0, s.yaw.cos());
                let at = s.at + front * (0.12 * s.size) - V3::UP * (0.10 * s.size);
                p.halo(at, 0.20 * s.size * (0.5 + s.voice), shine(255, 160, 90), 0.62 * s.voice);
            }
        }
        // The tip of the baton draws into the air.
        for (i, q) in self.trail.iter().zip(self.trail.iter().skip(1)).enumerate() {
            let k = 1.0 - i as f32 / 20.0;
            let far = (*q.0 - *q.1).len();
            let n = (far / 0.03) as usize + 1;
            for j in 0..n.min(12) {
                p.dot(q.0.to(*q.1, j as f32 / n as f32), dim(shine(255, 214, 140), k), 0.8 * k, true);
            }
        }
        p.halo(self.baton, 0.16, shine(255, 226, 160), 0.5);
        // A window in the dome that nobody ever saw lets the moon fall on her.
        let k = self.fire * (0.13 + 0.10 * w.pulse);
        p.shaft(v3(0.5, 6.2, 1.2), 0.20, PLACE, 0.75, shine(190, 214, 255), k);
        for i in 0..2 {
            p.halo(Vault::ring_at(i, self.swing[i].x) + V3::UP * 0.25, 1.5, shine(255, 180, 110), self.fire * (0.20 + 0.22 * w.level(i * 5 + 2)));
        }
        if self.small {
            Pal::new(ledge(), PI + 0.98).shine(p, 0.2);
        }
        if let Some(s) = self.sung {
            if s < 1.6 {
                let at = w.girl.eyes();
                p.halo(at, 0.6 + 3.2 * s, shine(255, 224, 170), 0.8 * (1.0 - s / 1.6));
            }
        }
    }
}
