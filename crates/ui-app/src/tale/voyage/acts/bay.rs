//! Sun, rock arches and a pack of dolphins that collects every coin it can reach.

use egui::{vec2, Vec2};

use super::{Act, Layer, Prize, ORANGE};
use crate::progress_bar::scene::rng::{ease, noise1};
use crate::tale::canvas::{shine, tone, Canvas, Ink};
use crate::tale::voyage::bits::{draw_coin, Kind as Bit};
use crate::tale::voyage::deep::Region;
use crate::tale::voyage::folk::{Pose, Purr};
use crate::tale::voyage::land::Shape;
use crate::tale::voyage::life::{Dolphin, Gull};
use crate::tale::voyage::look;
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::World;
use crate::tale::Tick;

struct Coin {
    /// Place in the world and height above the water.
    world: f32,
    high: f32,
    voice: usize,
    lift: f32,
    seed: f32,
    big: bool,
}

#[derive(Default)]
pub struct Bay {
    age: f32,
    pack: Vec<Dolphin>,
    coins: Vec<Coin>,
    ahead: f32,
    turn: usize,
    count: usize,
    prize: Prize,
    leaving: bool,
    /// Seven stripes over the bay after the big moment.
    rainbow: f32,
}

const SUN: Ink = shine(255, 226, 120);
const STRIPES: [Ink; 7] =
    [shine(255, 92, 92), shine(255, 164, 78), shine(255, 232, 98), shine(118, 224, 116), shine(92, 196, 250), shine(108, 122, 246), shine(190, 112, 236)];

impl Bay {
    fn arc(&mut self, w: &mut World) {
        let n = 5 + w.rng.below(4);
        let top = w.rng.range(22.0, 46.0);
        for i in 0..n {
            let k = i as f32 / (n - 1) as f32;
            let high = 13.0 + top * 4.0 * k * (1.0 - k);
            let world = w.sea.world(w.w + 14.0 + 13.0 * i as f32, 1.0);
            self.coins.push(Coin { world, high, voice: (i * 4 + 2).min(31), lift: 0.0, seed: w.rng.unit(), big: false });
        }
        self.ahead = 13.0 * n as f32 + w.rng.range(24.0, 90.0);
    }

    fn splash(d: &Dolphin, w: &mut World, foam: Ink) {
        if let Some((at, v)) = d.splash {
            w.bits.splash(&mut w.rng, at, 5.0, 22.0 + v * 0.5, 14, foam);
            w.sea.push(at.x, 6.0, if d.v.y > 0.0 { -60.0 } else { 40.0 });
        }
    }
}

impl Act for Bay {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        let day = w.rng.below(3);
        w.turn_to([look::DAY, look::GOLD, look::DAWN][day], 6.0);
        w.want = Weather { swell: 0.09, chop: 0.38, front: 0.0, mirror: 0.55, horizon: 0.44, line: 0.60, ..Default::default() };
        w.deep.enter(Region::Reef, &w.sea, w.w);
        w.deep.height = 1.0;
        let far = [Shape::Volcano, Shape::Coast][w.rng.below(2)];
        w.scenery(&[(Shape::Arch, 0.92, 0.50, 104.0), (Shape::Stack, 0.06, 0.34, 66.0), (Shape::Palms, 0.72, 0.24, 84.0), (far, 0.24, 0.14, 100.0), (Shape::Stack, 1.12, 0.40, 72.0)]);
        w.pace = 44.0;
        w.wind = 84.0;
        w.rain = 0.0;
        w.snow = 0.0;
        w.ship.furl = 0.0;
        w.goal = -33.0;
        for i in 0..6 {
            let beside = if i < 2 { w.left() + 34.0 + 30.0 * i as f32 } else { w.right() - 54.0 + 26.0 * (i - 2) as f32 };
            let y = w.sea.line + 40.0;
            let mut d = Dolphin::new(vec2(w.w + 40.0 + 34.0 * i as f32, y), beside);
            if i % 3 == 1 {
                d.color = [tone([0.94, 0.86, 0.90]), tone([0.62, 0.52, 0.66]), tone([0.40, 0.34, 0.50])];
            }
            self.pack.push(d);
        }
        for i in 0..4 {
            let mut g = Gull::new(vec2(w.w + 20.0 * i as f32, 30.0), 0.17 + 0.21 * i as f32);
            g.goal = vec2(if i % 2 == 0 { w.left() } else { w.right() } + 30.0 * w.rng.signed(), w.h * w.rng.range(0.10, 0.26));
            w.gulls.push(g);
        }
        for _ in 0..2 {
            w.add_shoal(9);
        }
        w.cat_to(36.0, 27.5);
        self.ahead = 10.0;
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        w.pace = 34.0 + 26.0 * a.loud;
        self.ahead -= w.speed * dt;
        if self.ahead < 0.0 && t.left() > 4.0 {
            self.arc(w);
        }
        // One leaps on the bass drum, one on the snare, all of them when it drops.
        let n = self.pack.len();
        if a.drop > 0.0 {
            for (i, d) in self.pack.iter_mut().enumerate() {
                d.leap(118.0 + 9.0 * i as f32);
            }
        } else if (a.kick || a.snare) && n > 0 {
            for _ in 0..n {
                self.turn += 1;
                let d = &mut self.pack[self.turn % n];
                if d.is_wet() {
                    d.leap(if a.kick { 104.0 + 26.0 * w.rng.unit() } else { 84.0 + 20.0 * w.rng.unit() });
                    break;
                }
            }
        }
        let foam = tone(w.look.sea[5]);
        for d in &mut self.pack {
            d.step(dt, &w.sea, w.time);
            Self::splash(d, w, foam);
            if d.splash.is_some() || !d.is_wet() && w.rng.rate(16.0, dt) {
                w.bits.add(Bit::Drop, d.p, vec2(w.rng.signed() * 14.0, -6.0), 1.2, 1.0, foam);
            }
        }
        let bow = w.ship.place(40.0, 18.0);
        let mut got: Vec<(Vec2, bool)> = Vec::new();
        let (sea, pack) = (&w.sea, &self.pack);
        self.coins.retain_mut(|c| {
            let level = a.bands[c.voice];
            let tau = if level > c.lift { 0.05 } else { 0.3 };
            ease(&mut c.lift, level, tau, dt);
            let x = sea.column(c.world, 1.0);
            let p = vec2(x, sea.y(x.clamp(0.0, w.w)) - c.high - 9.0 * c.lift);
            let reach = if c.big { 17.0 } else { 10.0 };
            let hit = (p - bow).length() < 15.0 || pack.iter().any(|d| (d.p - p).length() < reach);
            if hit {
                got.push((p, c.big));
            }
            !hit && x > -20.0
        });
        for (p, big) in got {
            self.count += 1;
            w.bits.burst(&mut w.rng, Bit::Spark, p, if big { 90.0 } else { 34.0 }, if big { 40 } else { 7 }, 0.7, |r| if r > 0.5 { SUN } else { shine(255, 180, 70) });
            w.bits.add(Bit::Coin, p, vec2(0.0, -58.0), 0.7, 1.0, SUN);
            if big {
                self.prize.send(ORANGE, p, 1.8, 30.0);
                w.sky.flash = 0.3;
            }
        }
        // The big one comes at the best moment.
        if (t.to_peak() < 0.6 || t.left() < 9.0) && !self.prize.sent() && self.coins.iter().all(|c| !c.big) && self.age > 4.0 {
            let world = w.sea.world(w.right() - 10.0, 1.0);
            self.coins.push(Coin { world, high: 47.0, voice: 3, lift: 0.0, seed: 0.0, big: true });
            for d in &mut self.pack {
                d.leap(134.0);
            }
        }
        if self.prize.step(w, dt) {
            self.rainbow = self.rainbow.max(0.01);
        }
        if self.rainbow > 0.0 {
            self.rainbow = (self.rainbow + 0.35 * dt).min(1.0);
        }
        if w.on_post() {
            w.captain.face = 1.0;
            w.captain.pose = if a.drop > 0.0 || (self.age * 0.31).sin() > 0.6 { Pose::Wave } else { Pose::Steer(w.wheel.x) };
        }
        if !w.cat_busy() {
            w.cat.mood = if self.rainbow > 0.0 { Purr::Dance } else { Purr::Sit };
            if let Some(d) = self.pack.first() {
                w.cat.eye_on = vec2(d.p.x - w.ship.at.x, w.ship.at.y - d.p.y);
            }
        }
        if w.shoals.len() < 2 {
            w.add_shoal(9);
        }
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if !self.leaving {
            self.leaving = true;
            self.prize.settle(w, ORANGE);
            w.cat.mood = Purr::Sit;
            for d in &mut self.pack {
                d.leaving = true;
            }
            for g in &mut w.gulls {
                g.leaving = true;
            }
        }
        let foam = tone(w.look.sea[5]);
        self.rainbow = (self.rainbow - 0.3 * t.dt).max(0.0);
        for d in &mut self.pack {
            d.step(t.dt, &w.sea, w.time);
            Self::splash(d, w, foam);
        }
        self.coins.retain(|c| w.sea.column(c.world, 1.0) > -20.0);
        let edge = w.w + 30.0;
        self.pack.retain(|d| d.p.x < edge);
        self.pack.is_empty() && self.coins.is_empty() && self.rainbow <= 0.0
    }

    fn draw(&self, c: &mut Canvas, _scrap: &mut Canvas, w: &World, at: Layer) {
        match at {
            Layer::Sky if self.rainbow > 0.0 => {
                let mid = vec2(w.w * 0.56, w.sea.horizon + w.h * 0.16);
                let r = w.w * 0.46;
                for y in 0..w.sea.horizon as i32 {
                    for x in 0..c.w {
                        let d = vec2(x as f32, (y as f32 - mid.y) * 1.15 + mid.y) - mid;
                        let k = (r - d.length()) / 2.6;
                        if (0.0..7.0).contains(&k) {
                            // It grows along the arc, from its left foot to the right one.
                            let way = d.y.atan2(d.x) / std::f32::consts::PI + 1.0;
                            let here = ((self.rainbow * 1.2 - way) * 5.0).clamp(0.0, 1.0);
                            c.mix(x, y, STRIPES[k as usize], 0.34 * here);
                        }
                    }
                }
            }
            Layer::Under => {
                for d in self.pack.iter().filter(|d| d.is_wet()) {
                    d.draw(c, &w.sea, &w.look);
                }
            }
            Layer::Front => {
                for k in &self.coins {
                    let x = w.sea.column(k.world, 1.0);
                    let p = vec2(x, w.sea.y(x.clamp(0.0, w.w)) - k.high - 9.0 * k.lift);
                    let turn = self.age * 3.2 + k.world * 0.05 + k.seed;
                    if k.big {
                        c.glow(p, 30.0, shine(255, 190, 80), 0.5 + 0.2 * noise1(self.age * 5.0));
                        let half = 9.0 * (turn * 0.6).cos().abs().max(0.15);
                        c.oval(p, half, 9.0, |u, v| Some(if u * u + v * v > 0.72 { shine(226, 134, 40) } else if u + v < -0.3 { shine(255, 250, 200) } else { SUN }));
                    } else {
                        draw_coin(c, p.x as i32, p.y as i32, turn);
                    }
                }
                for d in self.pack.iter().filter(|d| !d.is_wet()) {
                    d.draw(c, &w.sea, &w.look);
                }
            }
            _ => {}
        }
    }
}
