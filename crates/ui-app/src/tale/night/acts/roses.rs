//! The path through the thorns. Eyes open in the dark and follow her; roses open where she walks.
//! At the big moment the whole forest blooms, and whoever sat behind the eyes was only curious.

use super::Act;
use crate::progress_bar::scene::rng::{ease, noise1, smoothstep, Rng};
use crate::tale::canvas::{ink, shine, Ink};
use crate::tale::night::beasts::Purr;
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{self, take, Take};
use crate::tale::night::figure::{Extra, Pose};
use crate::tale::night::shapes;
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, Lamp, Mesh, Painter, Place, Turn, V3};
use crate::tale::night::yard::Set;
use crate::tale::night::{World, ROSE};
use crate::tale::Tick;

struct Arch {
    at: V3,
    turn: Turn,
    kind: usize,
    /// How far its roses are open, 0..1.
    open: f32,
    wakes: bool,
}

/// Somebody who watches.
struct Eyes {
    at: V3,
    look: f32,
    size: f32,
    open: f32,
    /// Flies as a light since this long.
    free: f32,
}

#[derive(Default)]
pub struct Roses {
    briars: Vec<(Mesh, Vec<V3>)>,
    arches: Vec<Arch>,
    eyes: Vec<Eyes>,
    /// Wave of blossoms: middle and radius.
    wave: Option<(V3, f32)>,
    /// Roses along the path: place, look, how far open.
    bushes: Vec<(V3, f32, f32)>,
    picks: f32,
    freed: usize,
    hunt: f32,
}

const WALK: [Take; 7] = [
    cam::BEHIND,
    take(-0.20, 4.2, 2.3, 1.2).moves(0.03, 0.05, 0.0),
    cam::FACE,
    take(2.75, 3.6, 0.55, 1.25).moves(0.05, 0.02, 0.0),
    take(0.35, 3.0, 0.7, 1.4).moves(0.04, 0.03, 0.0),
    take(2.95, 5.2, 2.2, 1.0).moves(0.04, 0.0, 0.0),
    cam::CLOSE,
];

const REDS: [Ink; 3] = [ink(240, 84, 140), ink(206, 50, 104), ink(255, 160, 196)];

impl Act for Roses {
    fn begin(&mut self, w: &mut World, _: &Tick) {
        let mut rng = Rng::new(w.rng.unit(), 0x2053);
        w.enter(Set::forest(&mut rng));
        w.turn_to(sky::ROSES, 0.1);
        w.wind = v3(0.25, 0.0, -0.15);
        for i in 0..3 {
            self.briars.push(shapes::briar(&mut rng, 1.75 + 0.15 * i as f32, 2.75 + 0.2 * i as f32));
        }
        let mut z = 3.0;
        while z < 74.0 {
            let turn = Turn::yaw(w.set.path.yaw(z) + 0.15 * rng.signed());
            self.arches.push(Arch { at: w.set.path.at(z), turn, kind: rng.below(3), open: 0.0, wakes: false });
            z += rng.range(3.6, 6.2);
        }
        for i in 0..150 {
            let z = -4.0 + 78.0 * (i as f32 + rng.unit()) / 150.0;
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let at = w.set.path.at(z) + v3(side * rng.range(1.05, 2.7), rng.range(0.10, 0.75), 0.0);
            self.bushes.push((at, rng.unit(), 0.0));
        }
        let trees: Vec<V3> = w.set.things.iter().filter(|g| g.what.bulk().1 > 8.0).map(|g| g.at).collect();
        for at in trees {
            for _ in 0..2 {
                if rng.chance(0.55) {
                    let toward = (w.set.path.at(at.z) - at).flat().unit();
                    let at = at + toward * rng.range(0.4, 0.9) + v3(0.0, rng.range(0.5, 4.2), rng.signed() * 0.8);
                    self.eyes.push(Eyes { at, look: rng.unit(), size: rng.range(0.13, 0.26), open: 0.0, free: 0.0 });
                }
            }
        }
        w.arrive(w.set.path.at(0.0), w.set.path.yaw(0.0));
        w.cat.mood = Purr::Walk;
        w.cam.side = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
        w.cam.cut([take(0.10, 4.6, 2.2, 1.3).moves(0.02, -0.08, 0.10), take(2.9, 4.4, 1.2, 1.2).moves(0.03, 0.0, 0.12)][w.rng.below(2)]);
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let here = w.girl.at;
        let blooms = self.wave.is_some();
        // She walks, looks back at what is watching her, and stops once to pick a rose.
        let mut goes = true;
        if self.picks > 0.0 {
            self.picks += dt;
            let k = self.picks;
            if k < 3.4 {
                goes = false;
                w.girl.halt(dt);
                w.girl.pose = Pose::Stand;
                let bud = w.girl.eyes() + w.girl.front() * 0.34 + V3::UP * 0.12 - w.girl.right() * 0.08;
                let hair = w.girl.bones.head.of(v3(-0.13, 0.08, 0.06));
                w.girl.gaze = Some(bud);
                w.girl.smile = 1.0;
                w.girl.hold[0] = Some(if k < 1.4 { bud } else { bud.to(hair, smoothstep(1.4, 2.2, k)) });
                if k > 2.4 && !w.girl.worn.contains(&Extra::Rose) {
                    w.wear(Extra::Rose);
                    w.flare = 0.5;
                    w.bits.burst(&mut w.rng, Bit::Petal, hair, 0.9, 14, 4.0, |r| REDS[(r * 2.99) as usize]);
                }
            } else {
                w.girl.hold[0] = None;
                w.girl.smile = 0.0;
            }
        }
        if goes {
            let z = (here.z + 2.0).min(72.0);
            let to = w.set.path.at(z);
            w.girl.walk_to(to, 0.95 + 0.25 * a.loud, dt);
            w.girl.pose = if noise1(w.time * 0.10) > -0.25 { Pose::Lift } else { Pose::Stand };
            let watcher = self.eyes.iter().filter(|e| e.open > 0.5 && (e.at - here).flat().dot(w.girl.front()) > 0.5).min_by(|a, b| (a.at - here).len().total_cmp(&(b.at - here).len()));
            w.girl.gaze = watcher.filter(|_| noise1(w.time * 0.23 + 7.0) > -0.1).map(|e| e.at);
        }
        w.heel(dt);
        w.film(t, &WALK, 4.8);

        // The big moment.
        if !blooms && t.to_peak() < 0.0 {
            self.wave = Some((here, 0.0));
            w.gust = 1.0;
            w.flare = 0.8;
            w.wind = v3(1.3, 0.35, -0.5);
            self.picks = 0.01;
            w.cam.side = -w.cam.side;
            w.cam.cut(take(2.85, 3.0, 1.1, 1.35).lens(1.05).moves(0.10, 0.10, -0.22));
            for i in 0..3 {
                self.freed += 1;
                let at = here + v3(i as f32 - 1.0, 0.4, 0.8);
                w.free(at, ROSE);
            }
        }
        if let Some((mid, r)) = &mut self.wave {
            *r += dt * 9.0;
            let (mid, r) = (*mid, *r);
            if w.rng.rate(46.0 * smoothstep(9.0, 2.0, -t.to_peak()) + 7.0, dt) {
                let at = here + v3(w.rng.signed() * 5.0, w.rng.range(0.2, 4.0), w.rng.range(-3.0, 6.0));
                let hue = REDS[w.rng.below(3)];
                w.bits.add(&mut w.rng, Bit::Petal, at, V3::ZERO, 6.0, hue);
            }
            for e in &mut self.eyes {
                if e.free == 0.0 && (e.at - mid).len() < r {
                    e.free = 0.001;
                }
            }
            for q in &mut self.arches {
                q.wakes |= (q.at - mid).len() < r;
            }
            for b in &mut self.bushes {
                if (b.0 - mid).len() < r {
                    b.2 = (b.2 + dt * 0.9).min(1.0);
                }
            }
        } else if w.rng.rate(0.8 + 2.0 * a.high, dt) {
            let at = here + v3(w.rng.signed() * 4.0, w.rng.range(2.0, 4.0), w.rng.range(0.0, 5.0));
            let hue = REDS[w.rng.below(3)];
            w.bits.add(&mut w.rng, Bit::Petal, at, V3::ZERO, 7.0, hue);
        }
        // Arches wake when she comes near, a little more with every beat.
        for q in &mut self.arches {
            let near = (q.at - here).len();
            if near < 4.2 {
                q.wakes = true;
            }
            if q.wakes {
                let push = if a.beat || a.kick { 0.16 } else { 0.0 };
                q.open = (q.open + dt * 0.10 + push).min(1.0);
            }
        }
        for b in &mut self.bushes {
            if (b.0 - here).flat().len() < 1.9 {
                b.2 = (b.2 + dt * 0.8).min(1.0);
            }
        }
        // Eyes: more of them with every loud minute, they blink and open wide on the beat.
        for e in &mut self.eyes {
            if e.free > 0.0 {
                e.free += dt;
                if e.free < 0.05 + dt {
                    let hue = shine(250, 230, 150);
                    w.bits.burst(&mut w.rng, Bit::Mote, e.at, 0.6, 5, 5.0, |_| hue);
                }
                let (u, v) = (noise1(e.free * 0.9 + e.look * 70.0), noise1(e.free * 0.8 + e.look * 30.0 + 50.0));
                e.at += v3(u * 0.9, 0.35 + 0.4 * v, v * 0.7) * dt;
                continue;
            }
            let d = (e.at - here).len();
            let dares = e.look < 0.35 + 0.6 * a.loud && d < 13.0 && d > 1.8;
            let blink = (w.time * 0.21 + e.look * 17.0).fract() > 0.035;
            let want = if dares && blink { 0.55 + 0.45 * w.pulse.max(w.gust) } else { 0.0 };
            let tau = if want > e.open { 0.09 } else { 0.05 };
            ease(&mut e.open, want, tau, dt);
        }
        // The cat has seen a firefly.
        if blooms {
            self.hunt += dt;
            if self.hunt > 1.2 && !w.cat.leaps() && (a.beat || self.hunt > 2.4) {
                self.hunt = 0.0;
                let to = w.cat.at + v3(w.rng.signed() * 0.9, 0.0, 0.5 + 0.8 * w.rng.unit());
                let to = v3(to.x.clamp(w.set.path.x(to.z) - 0.9, w.set.path.x(to.z) + 0.9), 0.0, to.z);
                if (to - w.girl.at).len() > 0.5 {
                    w.cat.leap_to(to);
                }
            }
        }
        ease(&mut w.wind.y, 0.0, 3.0, dt);
        ease(&mut w.wind.x, 0.3, 4.0, dt);
    }

    fn end(&mut self, w: &mut World) {
        w.girl.hold = [None; 2];
        w.girl.smile = 0.0;
        w.wear(Extra::Rose);
        while self.freed < 3 {
            self.freed += 1;
            let at = w.girl.at + V3::UP;
            w.free(at, ROSE);
        }
        w.go_home();
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        // Roses that are open shine a little.
        for q in self.arches.iter().filter(|q| q.open > 0.3 && (q.at - w.cam.to).len() < 9.0).take(3) {
            out.push(Lamp { at: q.at + V3::UP * 2.1, reach: 3.4, color: [0.85, 0.24, 0.46].map(|v| v * q.open * (0.35 + 0.5 * w.pulse)) });
        }
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        for (i, q) in self.arches.iter().enumerate() {
            if !p.sees(q.at + V3::UP * 1.4, 2.2) {
                continue;
            }
            let (mesh, buds) = &self.briars[q.kind];
            let breath = 0.012 * noise1(w.time * 0.8 + i as f32 * 3.0) + 0.02 * w.gust;
            let place = Place::new(q.at, q.turn);
            let near = p.near;
            p.near = 0.9;
            p.mesh_with(mesh, &place, &w.kit.skins, |v| v3(v.x + breath * v.y, v.y, v.z + 0.6 * breath * v.y));
            p.near = near;
            for (k, b) in buds.iter().enumerate() {
                // They do not all open at once.
                let look = (k as f32 * 0.618 + 0.3 * i as f32).fract();
                let open = smoothstep(0.6 * look, 0.6 * look + 0.4, q.open);
                let f = (open * 3.2) as usize;
                let size = (0.10 + 0.17 * open) * (1.0 + 0.16 * w.level(k + i) * open);
                p.card(&w.kit.blossoms[f.min(3)], place.of(*b) - V3::UP * (size * 0.5), size, k % 2 == 0, true);
            }
        }
        for (at, look, open) in &self.bushes {
            let f = (open * 3.2) as usize;
            let size = 0.09 + 0.15 * open * (0.7 + 0.6 * look);
            p.thread(v3(at.x + 0.10 * (look - 0.5), 0.0, at.z), *at, ink(44, 66, 52));
            p.card(&w.kit.blossoms[f.min(3)], *at - V3::UP * (size * 0.5), size, *look > 0.5, true);
        }
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        for e in &self.eyes {
            if e.free > 0.0 {
                // Two fireflies.
                let k = smoothstep(14.0, 8.0, e.free) * (0.6 + 0.4 * noise1(e.free * 5.0 + e.look * 40.0));
                for s in [-1.0f32, 1.0] {
                    let off = v3((e.free * 1.7 + s).sin(), (e.free * 2.1 + s * 2.0).cos(), 0.3 * s) * (0.12 * e.free.min(3.0) * s + 0.05);
                    p.halo(e.at + off, 0.22, shine(255, 226, 130), k * 0.9);
                    p.dot(e.at + off, shine(255, 250, 200), k, true);
                }
            } else if e.open > 0.12 {
                let v = p.view(e.at);
                let to = w.girl.at - e.at;
                let f = if e.open < 0.45 {
                    1
                } else {
                    let x = p.turn.x.dot(to);
                    if x < -0.8 { 2 } else if x > 0.8 { 4 } else { 3 }
                };
                if v.z > 1.2 {
                    p.card(&w.kit.eyes[f], e.at, e.size * (0.8 + 0.3 * e.open), false, false);
                }
            }
        }
        for q in &self.arches {
            if q.open > 0.35 {
                p.halo(q.at + V3::UP * 2.4, 1.5 + 0.6 * w.pulse, shine(255, 96, 150), 0.20 * q.open * (0.5 + w.loud));
            }
        }
    }
}
