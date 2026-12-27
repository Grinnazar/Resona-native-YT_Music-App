//! She goes from grave to grave and lights candles. Whoever gets a light may leave: a soul rises
//! and comes along. At the big moment a wave of fire runs through the whole graveyard.

use super::Act;
use crate::progress_bar::scene::rng::noise1;
use crate::tale::canvas::{ink, Ink};
use crate::tale::night::beasts::{Crow, Purr};
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{self, take, Take};
use crate::tale::night::figure::Pose;
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, Painter, Place, Turn, V3};
use crate::tale::night::yard::What;
use crate::tale::night::{World, BLUE, GOLD, ROSE};
use crate::tale::Tick;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Deed {
    /// On the way to this group of candles.
    Go(usize),
    /// Kneels in front of it, seconds left.
    Light(usize, f32),
    /// Greets the soul.
    Greet(f32),
    Stroll,
}

/// Somebody waves out of a fresh grave.
struct Hand {
    at: V3,
    up: f32,
    look: f32,
}

pub struct Candles {
    deed: Deed,
    done: Vec<usize>,
    wave: bool,
    /// Seconds left of the view over the whole graveyard.
    wide: f32,
    freed: usize,
    hands: Vec<Hand>,
}

impl Default for Candles {
    fn default() -> Self {
        Self { deed: Deed::Stroll, done: Vec::new(), wave: false, wide: 0.0, freed: 0, hands: Vec::new() }
    }
}

const WALK: [Take; 6] = [cam::BEHIND, cam::OVER, cam::FACE, cam::SIDE, cam::LOW, cam::HIGH];
const KNEEL: [Take; 4] = [take(2.5, 1.9, 0.75, 0.72).moves(0.08, 0.0, 0.03), take(1.7, 2.3, 0.5, 0.75), take(0.9, 2.4, 1.3, 0.7), take(-2.8, 3.4, 1.9, 0.6).moves(0.05, -0.1, 0.1)];

const HUES: [Ink; 3] = [BLUE, ROSE, GOLD];

impl Candles {
    /// The next dark candles a few steps ahead.
    fn pick(&self, w: &World) -> Option<usize> {
        let here = w.girl.at;
        w.set
            .candles
            .iter()
            .enumerate()
            .filter(|(i, c)| !c.lit && !self.done.contains(i) && c.at.y < 0.2 && c.at.z > here.z - 0.5 && (c.at.x - w.set.path.x(c.at.z)).abs() < 4.2)
            .min_by(|a, b| (a.1.at - here).len().total_cmp(&(b.1.at - here).len()))
            .map(|(i, _)| i)
    }

    fn soul(&mut self, w: &mut World, at: V3) {
        self.freed += 1;
        let hue = HUES[w.rng.below(3)];
        w.free(at, hue);
    }
}

impl Act for Candles {
    fn begin(&mut self, w: &mut World, _: &Tick) {
        w.go_home();
        w.turn_to(if w.wave.is_some() { sky::VIGIL } else { sky::TEAL }, 0.1);
        w.wind = v3(0.35, 0.0, 0.05);
        // Somewhere she has not been yet.
        let from = 8.0 + 30.0 * w.rng.unit();
        let at = w.set.path.at(from);
        let yaw = w.set.path.yaw(from);
        w.arrive(at, yaw);
        w.cat.mood = Purr::Walk;
        let spots: Vec<V3> = w.set.things.iter().filter(|g| g.what == What::Mound && g.at.z > from - 6.0).map(|g| g.at).collect();
        for s in spots.into_iter().take(9) {
            if w.rng.chance(0.6) {
                self.hands.push(Hand { at: s, up: 0.0, look: w.rng.unit() });
            }
        }
        let stones: Vec<V3> = w
            .set
            .things
            .iter()
            .filter(|g| matches!(g.what, What::Celtic) && (g.at - at).len() < 16.0)
            .map(|g| g.at + V3::UP * (2.10 * g.size))
            .collect();
        for s in stones {
            if w.rng.chance(0.4) {
                let look = w.rng.unit();
                w.crows.push(Crow::new(s, look));
            }
        }
        w.cam.cut(WALK[w.rng.below(3)]);
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let ground = |at: V3| v3(at.x, 0.0, at.z);
        match self.deed {
            Deed::Stroll => {
                w.girl.pose = Pose::Lift;
                w.girl.gaze = None;
                self.deed = self.pick(w).map_or(Deed::Stroll, Deed::Go);
                if self.deed == Deed::Stroll {
                    let z = (w.girl.at.z + 2.0).min(60.0);
                    let to = w.set.path.at(z);
                    w.girl.walk_to(to, 0.9, dt);
                }
                w.film(t, &WALK, 5.0);
            }
            Deed::Go(i) => {
                let c = w.set.candles[i].at;
                // Stops right in front of it, on the side of the path.
                let side = (w.set.path.at(c.z) - c).flat().unit();
                let to = ground(c) + side * 0.62;
                w.girl.pose = if (to - w.girl.at).len() > 2.2 { Pose::Lift } else { Pose::Stand };
                w.girl.gaze = Some(c + V3::UP * 0.2);
                if w.girl.walk_to(to, 1.15, dt) || (to - w.girl.at).flat().len() < 0.12 {
                    self.deed = Deed::Light(i, 1.5);
                    if w.cam.hold <= 0.0 {
                        let mut k = KNEEL[w.rng.below(KNEEL.len())];
                        if w.rng.chance(0.5) {
                            k.turn = -k.turn;
                        }
                        w.cam.side = -w.cam.side;
                        w.cam.cut(k);
                    }
                } else {
                    w.film(t, &WALK, 5.0);
                }
            }
            Deed::Light(i, left) => {
                let c = w.set.candles[i].at;
                w.girl.halt(dt);
                let d = c - w.girl.at;
                w.girl.goal_yaw = d.x.atan2(d.z);
                w.girl.pose = Pose::Kneel;
                w.girl.gaze = Some(c + V3::UP * 0.2);
                w.girl.hold[0] = (left < 1.2).then(|| c + v3(0.0, 0.40, 0.0) - d.flat().unit() * 0.08);
                let left = left - dt;
                self.deed = Deed::Light(i, left);
                // Not her own direction: she still turns around.
                let (at, yaw) = (w.girl.at, w.girl.goal_yaw);
                w.cam.follow(dt, at, yaw);
                // It catches on the beat.
                if left < 0.6 && (a.beat || left < 0.0) {
                    w.set.candles[i].lit = true;
                    self.done.push(i);
                    w.flare = w.flare.max(0.25);
                    w.bits.burst(&mut w.rng, Bit::Ember, c + V3::UP * 0.35, 0.7, 16, 2.2, |_| ink(255, 170, 90));
                    self.soul(w, c + V3::UP * 0.5);
                    // Its neighbours catch fire too.
                    for (k, q) in w.set.candles.iter_mut().enumerate() {
                        if (q.at - c).len() < 3.4 {
                            q.lit = true;
                            self.done.push(k);
                        }
                    }
                    self.deed = Deed::Greet(1.7);
                }
            }
            Deed::Greet(left) => {
                w.girl.hold[0] = None;
                w.girl.pose = Pose::Kneel;
                w.girl.gaze = w.souls.last().map(|s| s.at);
                w.girl.halt(dt);
                self.deed = if left <= 0.0 { Deed::Stroll } else { Deed::Greet(left - dt) };
                if self.wave && left < 4.6 {
                    w.girl.pose = Pose::Cheer;
                }
                if left <= 0.0 && w.cam.age > 1.5 && w.cam.hold <= 0.0 {
                    // She stands up and goes on: a wider picture.
                    let (at, yaw) = (w.girl.at, w.girl.yaw);
                    w.shoot(&WALK, at, yaw);
                }
                if self.wide <= 0.0 {
                    let (at, yaw) = (w.girl.at, w.girl.yaw);
                    w.cam.follow(dt, at, yaw);
                }
            }
        }
        w.heel(dt);
        if self.wide > 0.0 {
            self.wide -= dt;
            let at = w.girl.at;
            w.cam.follow(dt, at, 0.0);
        }
        // Everything burns: a ring of fire runs from her through the graveyard.
        if !self.wave && t.to_peak() < 0.0 {
            self.wave = true;
            w.wave = Some((w.girl.at, 0.0));
            w.flare = 1.0;
            w.gust = 0.8;
            w.cam.side = -w.cam.side;
            w.turn_to(sky::VIGIL, 3.0);
            // From above, along the path to the church.
            w.cam.side = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
            w.cam.cut(take(0.10 * w.cam.side, 4.6, 3.0, 1.2).lens(0.95).moves(0.0, 0.50, -0.42));
            self.wide = 5.6;
            self.deed = Deed::Greet(5.6);
            let mut crows = std::mem::take(&mut w.crows);
            for c in &mut crows {
                let seat = c.seat;
                c.startle(&mut w.rng, seat);
            }
            w.crows = crows;
        }
        if let (true, Some((mid, r))) = (self.wave, w.wave) {
            let mut lit = Vec::new();
            for c in &mut w.set.candles {
                if !c.lit && (c.at - mid).len() < r {
                    c.lit = true;
                    lit.push(c.at);
                }
            }
            for at in lit {
                w.bits.burst(&mut w.rng, Bit::Ember, at + V3::UP * 0.3, 0.6, 5, 1.8, |_| ink(255, 170, 90));
                if self.freed < 7 && w.rng.chance(0.16) {
                    self.soul(w, at + V3::UP * 0.5);
                }
            }
        }
        for h in &mut self.hands {
            // Hands dance in the air as long as the music plays for them.
            let near = (h.at - w.girl.at).len() < 9.0;
            let up = f32::from(u8::from(near)) * (0.35 + 0.65 * a.band(h.look));
            h.up += (up - h.up) * (1.0 - (-dt / 0.14).exp());
        }
    }

    fn end(&mut self, w: &mut World) {
        w.girl.hold = [None; 2];
        let z = w.girl.at.z;
        for c in &mut w.set.candles {
            if (c.at.z - z).abs() < 26.0 {
                c.lit = true;
            }
        }
        while self.freed < 3 {
            let at = w.girl.at + V3::UP;
            self.soul(w, at);
        }
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        for h in &self.hands {
            if h.up > 0.04 {
                let sway = 0.5 * noise1(w.time * 2.4 + h.look * 50.0) + 0.35 * (w.time * 5.0 + h.look * 9.0).sin() * h.up;
                let turn = Turn::yaw(h.look * 6.0).then(&Turn::roll(0.6 * sway)).then(&Turn::pitch(0.3 * sway));
                p.mesh(&w.kit.arm, &Place::sized(h.at + V3::UP * (0.62 * h.up - 0.50), turn, 1.25), &w.kit.skins);
            }
        }
    }
}
