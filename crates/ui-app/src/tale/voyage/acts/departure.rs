//! The island gives the ship its flame, the sails fall, and home gets smaller and smaller.

use egui::{vec2, Vec2};

use super::{Act, Layer};
use crate::progress_bar::scene::rng::{hash, noise1};
use crate::tale::canvas::{ink, mix_ink, shine, Canvas, Ink};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::deep::Region;
use crate::tale::voyage::folk::{Cat, Person, Pose, Prop, Purr, Who, GINGER};
use crate::tale::voyage::land::{light, Land, Shape};
use crate::tale::voyage::life::Gull;
use crate::tale::voyage::look;
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::{Flight, World};
use crate::tale::Tick;

#[derive(Default)]
pub struct Departure {
    age: f32,
    /// When the flame was handed over.
    lit: Option<f32>,
    flame: Option<Flight>,
    folk: Vec<(f32, Person)>,
    /// Right end of the pier in the world.
    pier: f32,
    /// The cat nearly misses the ship.
    late: Option<(Cat, f32)>,
    gone: bool,
}

const PLANK: f32 = 9.0;

impl Departure {
    fn torch(&self, w: &World) -> Option<Vec2> {
        let (x, p) = self.folk.iter().find(|(_, p)| p.prop == Prop::Torch)?;
        let foot = vec2(w.sea.column(*x, 1.0), w.sea.line - PLANK);
        Some(p.hand(foot, vec2(0.0, -1.0)) + vec2(0.0, -7.0))
    }
}

impl Act for Departure {
    fn begin(&mut self, w: &mut World, t: &Tick) {
        let day = w.rng.below(4);
        w.turn_to([look::DAWN, look::DAY, look::GOLD, look::DUSK][day], 1.0);
        w.want = Weather { swell: 0.05, chop: 0.28, front: 0.0, mirror: 0.75, horizon: 0.46, line: 0.64, ..Default::default() };
        w.deep.region = Region::Reef;
        w.deep.enter(Region::Reef, &w.sea, w.w);
        w.deep.height = 1.0;
        let here = w.ship.at.x;
        let size = w.w * w.rng.range(0.66, 0.80);
        let home = Land::new(Shape::Palms, w.sea.travel + (w.w * 0.24 - w.w * 0.5) / 0.80, 0.80, size, &mut w.rng);
        w.land.push(home);
        for (scale, at, size, shape) in [(0.22, 0.86, 70.0, Shape::Palms), (0.12, 0.62, 90.0, Shape::Coast), (0.30, 1.10, 60.0, Shape::Stack)] {
            let world = w.sea.travel + (w.w * at - w.w * 0.5) / scale;
            let l = Land::new(shape, world, scale, size, &mut w.rng);
            w.land.push(l);
        }
        for _ in 0..3 {
            w.add_shoal(9);
        }
        for i in 0..3 {
            let mut g = Gull::new(vec2(here + 40.0 * i as f32, 40.0), 0.2 + 0.3 * i as f32);
            g.goal = vec2(here - 20.0 + 50.0 * i as f32, w.h * 0.2);
            w.gulls.push(g);
        }
        w.cat.at = vec2(34.0, 27.0);
        w.pace = 0.0;
        w.speed = 0.0;
        w.wind = 34.0;
        self.pier = w.sea.world(here + 122.0, 1.0);
        let elder = self.pier - 46.0;
        let mut p = Person::new(Who::Keeper, 0.8);
        p.prop = Prop::Torch;
        p.pose = Pose::Wave;
        self.folk.push((elder, p));
        let who = [Who::Islander, Who::Girl, Who::Islander, Who::Girl, Who::Sailor];
        for (i, who) in who.iter().enumerate() {
            let mut p = Person::new(*who, 0.13 + 0.17 * i as f32);
            p.pose = if i % 2 == 0 { Pose::Wave } else { Pose::Dance };
            let x = [-31.0, -17.0, -62.0, -6.0, -80.0][i];
            self.folk.push((self.pier + x - 3.0 * w.rng.unit(), p));
        }
        if t.pos > 9.0 || t.since() > 9.0 {
            // Joined later: already on the way.
            self.lit = Some(-20.0);
            w.ship.flame = 1.0;
            w.ship.furl = 0.0;
            w.pace = 24.0;
            w.speed = 24.0;
            w.sea.travel += 24.0 * (t.since() - 7.0).clamp(0.0, 14.0);
        } else {
            w.ship.flame = 0.0;
            w.ship.furl = 1.0;
            w.goal = -10.0;
            w.post = -10.0;
            w.cat.at = vec2(0.0, -400.0);
            self.late = Some((Cat::new(Vec2::ZERO, GINGER), self.pier - 10.0));
        }
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        self.age += t.dt;
        let a = t.audio;
        for (_, p) in &mut self.folk {
            p.step(t.dt, a, 0.0);
        }
        if self.lit.is_none() {
            w.captain.pose = Pose::Wave;
            w.captain.face = -1.0;
            let ready = self.age > 2.4 && (a.drop > 0.0 || a.beat && self.age > 3.2) || self.age > 5.0;
            if ready && self.flame.is_none() {
                if let Some(from) = self.torch(w) {
                    self.flame = Some(Flight { from, to: w.ship.lamp_at() + vec2(0.0, 3.0), k: 0.0, secs: 1.0, color: shine(255, 170, 70), high: 34.0 });
                }
            }
            if let Some(f) = &mut self.flame {
                f.to = w.ship.lamp_at() + vec2(0.0, 3.0);
                if f.step(t.dt, w) {
                    let at = f.to;
                    self.flame = None;
                    self.lit = Some(self.age);
                    w.ship.flame = 1.0;
                    w.bits.burst(&mut w.rng, Bit::Spark, at, 70.0, 26, 0.9, |r| if r > 0.5 { shine(255, 220, 130) } else { shine(255, 140, 60) });
                    for (_, p) in &mut self.folk {
                        p.pose = if p.prop == Prop::Torch { Pose::Wave } else { Pose::Cheer };
                    }
                }
            }
            if let Some(p) = self.torch(w) {
                w.glow(p, 16.0, shine(255, 150, 60), 0.55);
            }
        }
        if let Some(lit) = self.lit {
            let since = self.age - lit;
            if since > 0.8 {
                w.goal = -33.0;
            }
            if w.on_post() {
                w.captain.face = 1.0;
                w.captain.pose = Pose::Steer(w.wheel.x);
            }
            if since > 1.4 {
                w.ship.furl = 0.0;
                w.wind = 80.0;
            }
            if since > 2.4 {
                w.pace = 25.0;
            }
            if let Some(p) = self.torch(w) {
                w.glow(p, 14.0, shine(255, 150, 60), 0.45);
            }
            // The deeper the water, the lower the sea floor.
            if since > 9.0 {
                w.deep.height = (w.deep.height - 0.05 * t.dt).max(0.55);
            }
            if since > 7.0 {
                for (_, p) in &mut self.folk {
                    p.pose = Pose::Wave;
                }
            }
        }
        if let Some((cat, at)) = &mut self.late {
            // It comes running along the pier and jumps at the very last moment.
            let run = self.lit.is_some_and(|l| self.age - l > 1.9);
            let end = w.sea.world(w.ship.at.x - 52.0, 1.0);
            let end = end.max(self.pier - 146.0);
            cat.vel = vec2(if run { -66.0 } else { 0.0 }, 0.0);
            cat.mood = if run { Purr::Walk } else { Purr::Sit };
            cat.step(t.dt, a);
            if run {
                *at = (*at - 66.0 * t.dt).max(end);
            }
            if *at <= end + 0.5 {
                let foot = vec2(w.sea.column(*at, 1.0), w.sea.line - PLANK);
                let d = foot - w.ship.at;
                w.cat.at = vec2(d.x, -d.y);
                w.cat_to(-22.0, 32.0);
                self.late = None;
            }
        }
        if w.rng.rate(0.25, t.dt) && self.late.is_none() && !w.cat_busy() {
            let spot = [vec2(34.0, 28.0), vec2(-22.0, 32.0), vec2(4.0, 16.0), vec2(-3.0, 70.0)][w.rng.below(4)];
            w.cat_to(spot.x, spot.y);
        }
        self.gone = w.sea.column(self.pier, 1.0) < -20.0;
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        for (_, p) in &mut self.folk {
            p.step(t.dt, t.audio, 0.0);
        }
        for g in &mut w.gulls {
            g.leaving = true;
        }
        self.gone = w.sea.column(self.pier, 1.0) < -20.0;
        self.gone
    }

    fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World, at: Layer) {
        if at != Layer::Back || self.gone {
            return;
        }
        // Pier with everyone on it, drawn into one small picture and lit together.
        let right = w.sea.column(self.pier, 1.0);
        let wide = 190;
        scrap.resize(wide, 56);
        scrap.clear();
        let deck = 44;
        for x in 0..wide {
            let board = (x / 5) % 2 == 0;
            scrap.put(x, deck, ink(214, 160, 104));
            scrap.put(x, deck + 1, if board { ink(168, 114, 74) } else { ink(146, 96, 64) });
            scrap.put(x, deck + 2, ink(98, 64, 52));
            if x % 21 < 3 {
                for y in deck + 3..56 {
                    scrap.put(x, y, if x % 21 == 0 { ink(86, 58, 50) } else { ink(128, 86, 62) });
                }
            }
            if x % 42 == 20 {
                scrap.rect(x, deck - 7, 2, 7, ink(120, 82, 60));
            }
        }
        for i in 0..4 {
            // Barrels and crates.
            let x = 12 + i * 37 + (hash(i * 5) * 9.0) as i32;
            if i % 2 == 0 {
                scrap.rect(x, deck - 7, 6, 7, ink(172, 116, 70));
                scrap.rect(x, deck - 5, 6, 1, ink(92, 70, 66));
                scrap.rect(x, deck - 2, 6, 1, ink(92, 70, 66));
            } else {
                scrap.rect(x, deck - 6, 7, 6, ink(196, 146, 92));
                scrap.line(vec2(x as f32, deck as f32 - 6.0), vec2(x as f32 + 6.0, deck as f32 - 1.0), ink(130, 88, 62));
            }
        }
        let left = right - wide as f32 + 4.0;
        for (x, p) in &self.folk {
            let px = w.sea.column(*x, 1.0) - left;
            p.draw(scrap, vec2(px, deck as f32), vec2(0.0, -1.0), vec2(w.wind * 0.4, 0.0));
            if p.prop == Prop::Torch {
                let hand = p.hand(vec2(px, deck as f32), vec2(0.0, -1.0)) + vec2(0.0, -7.0);
                draw_flame(scrap, hand, 1.0, w.time, shine(255, 190, 90));
            }
        }
        if let Some((cat, x)) = &self.late {
            cat.draw(scrap, vec2(w.sea.column(*x, 1.0) - left, deck as f32), vec2(0.0, -1.0), 1.0);
        }
        let y = (w.sea.line - PLANK) as i32 - deck;
        let l = light(&w.look, 1.0);
        c.paste_with(scrap, left as i32, y, &l, |x, y, i| {
            let d = y as f32 - w.sea.y(x as f32);
            Some(if d > 0.0 { mix_ink(i, w.water(), 0.55) } else { i })
        });
    }
}

/// Small fire that licks upwards.
pub fn draw_flame(c: &mut Canvas, at: Vec2, size: f32, time: f32, color: Ink) {
    for dy in 0..(8.0 * size) as i32 {
        let t = dy as f32 / (8.0 * size);
        let half = 2.4 * size * (1.0 - t) * (0.7 + 0.6 * (1.0 - t));
        let x = at.x + 1.6 * size * t * noise1(time * 7.0 + t * 2.0);
        for dx in -(half as i32)..=half as i32 {
            let core = (dx as f32).abs() < half * 0.5 && t < 0.6;
            c.put(x as i32 + dx, at.y as i32 - dy, if core { shine(255, 246, 206) } else { color });
        }
    }
}
