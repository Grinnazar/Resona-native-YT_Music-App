//! The beginning: she comes up the road out of the fog. The gate has not been opened for a very
//! long time; it gives way at the first big moment of the song.

use super::Act;
use crate::tale::night::beasts::{Crow, Purr};
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{self, take, Take};
use crate::tale::night::figure::Pose;
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, V3};
use crate::tale::night::yard::What;
use crate::tale::night::{World, BLUE};
use crate::tale::canvas::ink;
use crate::tale::Tick;

#[derive(Default)]
pub struct Gate {
    /// Second of the chapter in which the gate gives way.
    when: f32,
    open: bool,
    /// How far the beats have pushed it already.
    push: f32,
    freed: bool,
}

const ROAD: [Take; 5] = [cam::BEHIND, cam::FACE, cam::LOW, take(0.25, 5.2, 0.8, 2.0).moves(0.03, 0.04, 0.0), take(2.3, 4.0, 1.7, 1.2)];
const DOOR: [Take; 4] = [take(2.75, 2.9, 1.5, 1.35), take(0.30, 3.0, 1.35, 1.7), take(1.35, 2.4, 1.1, 1.35), take(1.12, 1.7, 1.62, 1.42)];

impl Act for Gate {
    fn begin(&mut self, w: &mut World, t: &Tick) {
        let ch = t.chapter();
        self.when = (ch.peak - ch.from).clamp(5.5, (ch.len() - 5.0).max(5.6));
        w.turn_to(sky::TEAL, 0.1);
        w.wind = v3(0.7, 0.0, 0.1);
        let start = v3(w.rng.signed() * 0.4, 0.0, -2.3 - 1.05 * (self.when - 3.4).min(9.0));
        w.arrive(start, 0.0);
        w.cat.place(v3(0.75 * if w.rng.chance(0.5) { 1.0 } else { -1.0 }, 0.0, -1.5), std::f32::consts::PI);
        w.cat.mood = Purr::Sit;
        w.cat.gaze = Some(start + V3::UP * 1.2);
        // Crows on pillars, arch and stones.
        let mut seats = vec![v3(-2.0, 3.98, 0.0), v3(2.0, 3.98, 0.0), v3(-0.7, 4.28, 0.0), v3(0.9, 4.20, 0.0)];
        seats.extend((0..6).map(|i| v3([-3.6, -4.9, 3.9, 5.2, -6.4, 6.9][i], 1.66, 0.0)));
        for s in seats {
            if w.rng.chance(0.62) {
                let look = w.rng.unit();
                w.crows.push(Crow::new(s, look));
            }
        }
        w.cam.side = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
        let first = [take(0.16, 5.4, 2.4, 1.7).moves(0.02, -0.05, 0.14), cam::LOW, take(-0.2, 6.0, 0.7, 2.1).moves(0.02, 0.05, 0.1)][w.rng.below(3)];
        w.cam.cut(first);
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let s = t.since();
        let door = v3(0.0, 0.0, -0.62);
        if w.rng.rate(1.6, dt) {
            let at = w.girl.at + v3(w.rng.signed() * 5.0, w.rng.range(1.5, 4.5), w.rng.range(-1.0, 6.0));
            w.bits.add(&mut w.rng, Bit::Leaf, at, V3::ZERO, 7.0, ink(120, 78, 60));
        }
        if !self.open {
            let there = w.girl.walk_to(door, 1.12, dt);
            w.girl.goal_yaw = 0.0;
            if !there {
                w.girl.pose = if s > 2.0 && w.girl.at.z > -2.6 { Pose::Lift } else { Pose::Stand };
                w.girl.gaze = Some(if w.girl.at.z > -5.0 { w.cat.skull() } else { v3(0.0, 2.6, 0.0) });
                w.film(t, &ROAD, 4.2);
            } else {
                w.girl.pose = Pose::Push;
                w.girl.gaze = None;
                if a.beat || a.kick {
                    // Rust: every beat moves it a little.
                    self.push = (self.push + 0.045).min(0.30);
                    w.cam.shake = w.cam.shake.max(0.12);
                    for x in [-1.5f32, 1.5] {
                        w.bits.burst(&mut w.rng, Bit::Splinter, v3(x, 2.2, 0.0), 0.9, 3, 1.6, |_| ink(150, 84, 58));
                    }
                }
                w.gate_open = self.push;
                w.film(t, &DOOR, 3.0);
            }
            if s >= self.when {
                self.open = true;
                w.gate_open = 1.9;
                w.flare = 1.0;
                w.gust = 1.0;
                w.cam.shake = 0.9;
                w.posts = 200.0;
                w.windows = w.windows.max(1.0);
                w.glow_up = 1.0;
                let z = w.set.church.map_or(60.0, |c| c.z);
                w.bat_cloud(v3(0.0, 4.4, 1.0), 10);
                w.bat_cloud(v3(0.0, 9.0, z - 30.0), 14);
                let World { crows, rng, .. } = w;
                for c in crows.iter_mut() {
                    c.startle(rng, None);
                }
                w.cat.leap_to(v3(0.4, 0.0, 1.6));
                w.cat.gaze = None;
                w.bits.burst(&mut w.rng, Bit::Leaf, v3(0.0, 1.5, 0.0), 4.0, 40, 6.0, |r| if r > 0.5 { ink(134, 84, 58) } else { ink(88, 62, 56) });
                w.cam.side = -w.cam.side;
                w.cam.cut(take(0.08, 4.4, 1.5, 2.0).lens(1.05).moves(0.02, 0.40, -0.35));
            }
            return;
        }
        // Inside: the lamps go on one after the other, all the way to the church.
        let since = s - self.when;
        w.girl.pose = if since < 2.2 { Pose::Lift } else { Pose::Stand };
        w.girl.gaze = (since < 3.0).then(|| v3(0.0, 5.0, 40.0));
        if since > 1.3 {
            let z = (w.girl.at.z + 2.5).min(16.0);
            let to = w.set.path.at(z);
            w.girl.walk_to(to, 1.15, dt);
            w.heel(dt);
        } else {
            w.girl.halt(dt);
        }
        if since > 5.5 {
            w.film(t, &[cam::BEHIND, cam::OVER, cam::FACE, cam::SIDE], 5.0);
        } else {
            let (at, yaw) = (w.girl.at, w.girl.yaw);
            w.cam.follow(dt, at, yaw);
        }
        if !self.freed && since > 3.6 {
            // The first soul comes to her by itself.
            self.freed = true;
            let grave = w.set.things.iter().filter(|g| matches!(g.what, What::Stone(_) | What::Cross) && g.at.z > w.girl.at.z).min_by(|a, b| (a.at - w.girl.at).len().total_cmp(&(b.at - w.girl.at).len())).map_or(w.girl.at, |g| g.at);
            w.free(grave + V3::UP * 0.6, BLUE);
        }
    }

    fn end(&mut self, w: &mut World) {
        w.gate_open = 1.9;
        w.posts = 200.0;
        if !self.freed {
            let at = w.girl.at;
            w.free(at + V3::UP, BLUE);
        }
    }
}
