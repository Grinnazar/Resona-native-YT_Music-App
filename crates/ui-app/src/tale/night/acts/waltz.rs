//! The ball of the dead: skeletons climb out of their graves and waltz around her in green light.
//! Their king asks her for a dance and gives her his crown.

use super::Act;
use crate::progress_bar::scene::rng::{ease, noise1, smoothstep};
use crate::tale::canvas::{ink, shine};
use crate::tale::night::beasts::Purr;
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{self, take, Take};
use crate::tale::night::figure::{Body, Extra, Pose, Who};
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, Lamp, Painter, Place, Turn, V3};
use crate::tale::night::{Flock, World, GREEN};
use crate::tale::Tick;

const PI: f32 = std::f32::consts::PI;

const TAU: f32 = std::f32::consts::TAU;

struct Pair {
    gent: Body,
    lady: Body,
    /// Way around the ring, 0..1.
    lap: f32,
    ring: f32,
    /// Climbs out of the ground: 0..1.
    up: f32,
    wait: f32,
}

pub struct Waltz {
    mid: V3,
    pairs: Vec<Pair>,
    king: Option<Body>,
    fiddler: Option<Body>,
    /// How the dancers turn; every beat pushes on.
    spin: f32,
    push: f32,
    danced: bool,
    crowned: bool,
    turn: f32,
    /// Hats and skulls in the air: seconds since they were thrown.
    toss: f32,
    tosses: usize,
}

impl Default for Waltz {
    fn default() -> Self {
        Self { mid: V3::ZERO, pairs: Vec::new(), king: None, fiddler: None, spin: 0.0, push: 0.0, danced: false, crowned: false, turn: 0.0, toss: 9.0, tosses: 0 }
    }
}

const ALONE: [Take; 5] = [take(2.6, 3.2, 1.5, 1.2), take(0.4, 4.6, 2.2, 1.1).moves(0.10, 0.0, 0.0), take(1.6, 6.5, 0.6, 1.4).moves(0.08, 0.05, 0.0), take(2.9, 6.8, 3.6, 0.7).moves(0.14, 0.0, 0.0), cam::LOW];
const DANCE: [Take; 5] = [take(1.4, 2.7, 1.45, 1.25).moves(0.35, 0.0, 0.0), take(2.4, 3.6, 0.7, 1.3).moves(-0.28, 0.06, 0.0), take(0.7, 5.6, 2.6, 1.0).moves(0.22, 0.0, 0.0), take(1.8, 7.4, 4.4, 0.6).moves(0.16, 0.0, 0.0), take(2.9, 1.9, 1.6, 1.42).moves(0.3, 0.0, 0.0)];

impl Act for Waltz {
    fn begin(&mut self, w: &mut World, _: &Tick) {
        w.go_home();
        w.turn_to(sky::ABSINTHE, 0.1);
        w.wind = v3(0.3, 0.0, 0.1);
        // The place with the fewest stones around the path becomes the ball room.
        let z = 12.0 + 40.0 * w.rng.unit();
        self.mid = w.set.path.at(z);
        let mid = self.mid;
        // Stones make room; they come back when nobody looks.
        w.make_room(mid, 5.4);
        w.arrive(mid - v3(0.0, 0.0, 0.4), 0.0);
        w.girl.pose = Pose::Lift;
        w.cat.place(mid + v3(-1.0, 0.0, 0.7), 2.4);
        let n = 6 + w.rng.below(2);
        for i in 0..n {
            let lap = i as f32 / n as f32;
            let ring = if i % 2 == 0 { 2.7 } else { 4.1 };
            let at = mid + v3((lap * TAU).sin(), 0.0, (lap * TAU).cos()) * ring;
            let (mut gent, mut lady) = (Body::new(Who::Gent, at, 0.0), Body::new(Who::Lady, at, 0.0));
            gent.pose = Pose::Waltz;
            lady.pose = Pose::Waltz;
            if w.rng.chance(0.75) {
                gent.worn.push(Extra::Hat);
            }
            self.pairs.push(Pair { gent, lady, lap, ring, up: 0.0, wait: 0.3 + 0.42 * i as f32 });
        }
        let mut king = Body::new(Who::Gent, mid + v3(0.5, 0.0, 3.4), PI);
        king.worn.push(Extra::Crown);
        self.king = Some(king);
        let mut f = Body::new(Who::Gent, mid + v3(-4.9, 0.62, 2.4), 1.9);
        f.pose = Pose::Fiddle;
        f.worn.push(Extra::Hat);
        self.fiddler = Some(f);
        w.flock = Flock::Ring(mid + V3::UP * 3.4, 5.4);
        w.cam.cut(ALONE[w.rng.below(3)]);
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let s = t.since();
        if a.beat || a.kick {
            self.push = 1.0;
        }
        self.push *= (-dt / 0.24).exp();
        self.spin += dt * (0.10 + 0.20 * a.loud + 0.75 * self.push);
        let mid = self.mid;
        // Hats and skulls fly up on the drops, and at the big moment in any case.
        self.toss += dt;
        if (a.drop > 0.0 || self.tosses == 0 && t.to_peak() < 0.0) && self.toss > 3.0 && s > 5.0 {
            self.toss = 0.0;
            self.tosses += 1;
            w.gust = 0.8;
        }
        for (i, p) in self.pairs.iter_mut().enumerate() {
            p.wait -= dt;
            if p.wait < 0.0 {
                if p.up == 0.0 {
                    let at = p.gent.at;
                    w.bits.burst(&mut w.rng, Bit::Splinter, at, 2.2, 22, 1.6, |_| ink(88, 72, 62));
                }
                p.up = (p.up + dt / 1.1).min(1.0);
            }
            let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
            let ang = p.lap * TAU + self.spin * 0.62 * dir / (p.ring / 2.7);
            let at = mid + v3(ang.sin(), 0.0, ang.cos()) * p.ring;
            let turn = self.spin * 2.1 * dir + p.lap * 9.0;
            let half = v3(turn.sin(), 0.0, turn.cos()) * 0.27;
            let sink = -1.9 * (1.0 - smoothstep(0.0, 1.0, p.up)) + 0.05 * self.push;
            for (b, side) in [(&mut p.gent, 1.0f32), (&mut p.lady, -1.0)] {
                b.goal_yaw = turn + if side > 0.0 { PI } else { 0.0 };
                b.yaw = b.goal_yaw;
                b.glide(at + half * side + V3::UP * sink, dt);
                b.step(dt, a, V3::ZERO);
                b.toss = toss_height(self.toss - 0.06 * i as f32);
            }
        }
        if let Some(f) = &mut self.fiddler {
            f.step(dt, a, w.wind);
        }
        // The king bows, asks, and they dance.
        let len = t.chapter().len();
        let ask = (len * 0.22).clamp(3.0, 7.0);
        let end = len - 5.2;
        if let Some(k) = &mut self.king {
            k.toss = toss_height(self.toss);
            if s < ask {
                k.walk_to(mid + v3(0.10, 0.0, 0.95), 0.9, dt);
                k.goal_yaw = PI;
                k.pose = if s > ask - 2.0 { Pose::Bow(smoothstep(0.0, 0.5, s - ask + 2.0) * (1.0 - smoothstep(1.4, 2.0, s - ask + 2.0))) } else { Pose::Stand };
                w.girl.gaze = Some(k.eyes());
                w.girl.goal_yaw = 0.0;
                w.girl.pose = if s > ask - 2.0 { Pose::Stand } else { Pose::Lift };
                k.gaze = Some(w.girl.eyes());
            } else if s < end {
                if !self.danced {
                    self.danced = true;
                    self.turn = w.rng.unit() * TAU;
                    w.cam.side = -w.cam.side;
                    w.cam.cut(DANCE[0]);
                }
                let turn = self.spin * 1.7;
                let half = v3(turn.sin(), 0.0, turn.cos()) * 0.29;
                let at = mid + v3(noise1(s * 0.2) * 0.7, 0.0, noise1(s * 0.17 + 20.0) * 0.7);
                let blend = smoothstep(0.0, 1.2, s - ask);
                w.girl.goal_yaw = turn;
                w.girl.yaw += ((turn - w.girl.yaw + PI).rem_euclid(TAU) - PI) * blend * (dt * 9.0).min(1.0);
                k.goal_yaw = turn + PI;
                k.yaw += ((k.goal_yaw - k.yaw + PI).rem_euclid(TAU) - PI) * blend * (dt * 9.0).min(1.0);
                let near = 1.0 - (-dt / 0.10).exp() * (1.0 - 0.5 * blend);
                let (a0, b0) = (w.girl.at.to(at - half, near), k.at.to(at + half, near));
                w.girl.glide(a0, dt);
                k.glide(b0, dt);
                w.girl.pose = Pose::Waltz;
                k.pose = Pose::Waltz;
                w.girl.gaze = Some(k.eyes());
                k.gaze = Some(w.girl.eyes());
                w.girl.smile = 1.0;
                w.girl.hold = [Some(k.palm(1)), None];
            } else {
                // She gets the crown.
                w.girl.hold = [None; 2];
                k.gaze = Some(w.girl.eyes());
                w.girl.gaze = Some(k.eyes());
                k.halt(dt);
                w.girl.halt(dt);
                if !self.crowned {
                    k.pose = Pose::Reach;
                    k.hold = [Some(w.girl.eyes() + V3::UP * 0.16 + w.girl.right() * 0.12), Some(w.girl.eyes() + V3::UP * 0.16 - w.girl.right() * 0.12)];
                    if s > end + 1.3 {
                        self.crowned = true;
                        k.worn.clear();
                        k.hold = [None; 2];
                        w.wear(Extra::Crown);
                        w.flare = 0.8;
                        let at = w.girl.eyes() + V3::UP * 0.2;
                        w.bits.burst(&mut w.rng, Bit::Spark, at, 1.8, 30, 1.2, |_| shine(255, 220, 130));
                    }
                } else {
                    k.pose = Pose::Bow(smoothstep(end + 1.5, end + 2.4, s));
                    w.girl.pose = Pose::Stand;
                }
            }
            k.step(dt, a, w.wind);
        }
        w.cat.mood = Purr::Dance;
        w.cat.yaw += dt * 1.2 * self.push;
        w.cat.gaze = None;
        if self.danced && s < end {
            // The camera has its own way around the couple.
            let at = w.girl.at.to(self.king.as_ref().map_or(w.girl.at, |k| k.at), 0.5);
            w.film_at(t, at, self.turn, &DANCE, 4.2);
        } else {
            w.film(t, &ALONE, 4.2);
        }
        ease(&mut w.lamp, 0.8, 1.0, dt);
        if a.snare && w.rng.chance(0.5) {
            let ang = w.rng.unit() * TAU;
            let at = mid + v3(ang.sin(), 0.02, ang.cos()) * w.rng.range(1.0, 5.0);
            w.bits.burst(&mut w.rng, Bit::Ember, at, 0.9, 6, 2.4, |_| shine(130, 255, 150));
        }
    }

    fn end(&mut self, w: &mut World) {
        w.girl.hold = [None; 2];
        w.girl.smile = 0.0;
        w.girl.pose = Pose::Stand;
        w.lamp = 1.0;
        w.wear(Extra::Crown);
        w.meet(Who::Gent);
        w.meet(Who::Lady);
        w.refill();
        for i in 0..3 {
            let at = self.mid + v3(i as f32 - 1.0, 1.0, 0.5);
            w.free(at, GREEN);
        }
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        // Ghost light from below, in the middle and on the ring.
        let k = 0.45 + 0.55 * self.push * w.loud;
        out.push(Lamp { at: self.mid + V3::UP * 0.25, reach: 6.8, color: [0.30 * k, 1.0 * k, 0.48 * k] });
        for i in 0..3 {
            let a = i as f32 / 3.0 * TAU + w.time * 0.3;
            let l = w.level(i * 5 + 1);
            out.push(Lamp { at: self.mid + v3(a.sin() * 4.6, 0.3, a.cos() * 4.6), reach: 3.6, color: [0.25 * l, 0.9 * l, 0.6 * l] });
        }
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        for q in &self.pairs {
            for b in [&q.gent, &q.lady] {
                // Whoever dances right before the lens becomes a shadow.
                p.solid = smoothstep(1.2, 2.3, p.view(b.bones.chest.at).z).max(0.10);
                b.draw(p, &w.kit.skins);
                p.solid = 1.0;
            }
        }
        if let Some(k) = &self.king {
            k.draw(p, &w.kit.skins);
        }
        if let Some(f) = &self.fiddler {
            f.draw(p, &w.kit.skins);
            p.mesh(&w.kit.tomb, &Place::new(v3(f.at.x, -0.14, f.at.z), Turn::yaw(0.4)), &w.kit.skins);
            f.draw_fiddle(p, &w.kit.fiddle, &w.kit.skins);
        }
    }

    fn shadows(&self, p: &mut Painter, w: &World) {
        for q in &self.pairs {
            if q.up > 0.9 {
                let at = (q.gent.at + q.lady.at) * 0.5;
                w.shadow(p, v3(at.x, 0.0, at.z), 0.62);
            }
        }
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        // Little flames mark the dance floor.
        for i in 0..18 {
            let a = i as f32 / 18.0 * TAU;
            let l = w.level(i);
            let at = self.mid + v3(a.sin() * 5.1, 0.0, a.cos() * 5.1);
            let f = ((w.time * 9.0) as usize + i) % w.kit.flames.len();
            p.tint = [0.42, 1.25, 0.9];
            p.card(&w.kit.flames[f], at, 0.16 + 0.55 * l, i % 2 == 0, false);
            p.tint = [1.0; 3];
            p.halo(at + V3::UP * 0.2, 0.5 + 0.5 * l, shine(90, 240, 130), 0.25 + 0.4 * l);
        }
    }
}

/// How high a thrown hat is after some seconds.
fn toss_height(s: f32) -> f32 {
    let k = s / 1.25;
    if (0.0..1.0).contains(&k) { 4.0 * k * (1.0 - k) * 1.5 } else { 0.0 }
}
