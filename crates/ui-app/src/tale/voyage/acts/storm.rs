//! Waves like mountains, lightning on the big hits, and a lamp that must not go out. The old man
//! of the storm sits in the clouds and has his fun with us.

use egui::{vec2, Vec2};

use super::giant::{Flyers, Giant};
use super::{Act, Layer, Prize, BLUE};
use crate::progress_bar::scene::rng::{ease, hash, noise1, smoothstep};
use crate::tale::canvas::{bayer, mix_ink, shine, tone, Canvas};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::folk::{self, Pose, Purr};
use crate::tale::voyage::look;
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::World;
use crate::tale::Tick;

/// A waterspout that wanders over the sea.
struct Spout {
    world: f32,
    scale: f32,
    size: f32,
    seed: f32,
}

#[derive(Default)]
pub struct Storm {
    age: f32,
    rest: f32,
    spouts: Vec<Spout>,
    /// Blue fire on the masts after the lightning hit.
    elmo: f32,
    struck: bool,
    /// Seconds since he has blown.
    calm: f32,
    prize: Prize,
    leaving: bool,
    giant: Option<Giant>,
    flyers: Flyers,
    /// Seconds since he began to draw breath.
    puff: Option<f32>,
    /// The hat in the air: from where, how far, and whether it comes home.
    hat: Option<(Vec2, f32, bool)>,
    stolen: bool,
}

/// Seconds he draws breath and blows.
const IN: f32 = 1.5;
const OUT: f32 = 2.2;

impl Storm {
    /// Where the picture of the giant stands.
    fn seat(&self, w: &World) -> Vec2 {
        vec2(w.right() - 80.0 + 3.0 * noise1(self.age * 0.21), w.h * w.sea.now.horizon - 102.0 + 2.5 * noise1(self.age * 0.33 + 9.0))
    }

    fn head(w: &World) -> Vec2 {
        w.ship.place(w.post, crate::tale::voyage::ship::Ship::deck(w.post) + 14.5)
    }

    /// The giant wakes up, steals the hat, blows, laughs, and falls asleep again.
    fn play(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let seat = self.seat(w);
        let left = t.to_peak();
        let end = t.left() < 5.0;
        let Some(g) = &mut self.giant else { return };
        ease(&mut g.seen, f32::from(u8::from((self.age > 2.0 || left < 4.0) && !self.leaving && t.left() > 1.2)), if self.leaving { 0.6 } else { 1.3 }, dt);
        let up = g.seen > 0.7 && !end;
        ease(&mut g.awake, f32::from(u8::from(up)), if up { 0.35 } else { 0.7 }, dt);
        ease(&mut g.angry, if up && left > -2.0 { 1.0 } else { 0.0 }, 0.8, dt);
        // He draws breath so that he blows on the best moment, and later whenever the music does.
        if self.puff.is_none() && up {
            let first = !self.struck && left < IN + 0.1;
            let more = self.struck && self.rest > 1.0 && t.left() > 8.0 && self.calm > 5.0 && (a.drop > 0.0 || a.kick && w.rng.chance(0.35));
            if first || more {
                self.puff = Some(0.0);
                if first && !self.stolen {
                    self.stolen = true;
                    self.hat = Some((Self::head(w), -0.25, false));
                }
            }
        }
        self.calm += dt;
        let mut pull = 0.0;
        g.breath = match &mut self.puff {
            None => 0.0,
            Some(p) => {
                *p += dt;
                self.calm = 0.0;
                let q = *p;
                if q > IN + OUT {
                    self.puff = None;
                }
                pull = if q < IN { 13.0 * smoothstep(0.2, IN, q) } else { -17.0 };
                if q < IN { -smoothstep(0.0, 0.5, q) } else { smoothstep(IN + OUT, IN + OUT - 0.5, q) }
            }
        };
        if g.breath > 0.3 {
            w.wind = 330.0;
            w.shake = w.shake.max(0.7 * g.breath);
        } else if g.breath < -0.3 {
            w.wind = 30.0;
        }
        ease(&mut w.lean_in, pull, if pull < 0.0 { 0.35 } else { 0.7 }, dt);
        let happy = self.struck && up && g.breath == 0.0 && self.calm > 0.6 && self.calm < 3.4;
        ease(&mut g.fun, f32::from(u8::from(happy)), 0.25, dt);
        let bass = a.bass;
        let ship = w.ship.place(0.0, 30.0) - Giant::eyes(seat);
        g.step(dt, bass, ship);
        // The hat.
        if end && g.hat && self.hat.is_none() {
            g.hat = false;
            self.hat = Some((Giant::crown(seat) - vec2(14.0, 2.0), 0.0, true));
        }
        if let Some((_, k, home)) = &mut self.hat {
            let was = *k;
            *k += dt / if *home { 2.4 } else { 1.05 };
            if was < 0.0 && *k >= 0.0 {
                w.captain.bare = true;
            }
            if *k >= 1.0 {
                if *home {
                    w.captain.bare = false;
                } else {
                    g.hat = true;
                }
                self.hat = None;
            }
        }
        self.flyers.step(dt, &mut w.rng, w.w, w.sea.horizon, w.wind / 200.0, g.seen > 0.8 && !end);
    }
}

impl Act for Storm {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        w.turn_to(look::STORM, 5.0);
        w.want = Weather { swell: 1.0, chop: 1.0, front: 1.0, mirror: 0.0, horizon: 0.42, line: 0.63, ..Default::default() };
        w.pace = 34.0;
        w.wind = 190.0;
        w.rain = 1.0;
        w.ship.furl = 0.0;
        w.goal = -33.0;
        w.deep.height = 0.0;
        for s in &mut w.shoals {
            s.leaving = true;
        }
        for g in &mut w.gulls {
            g.leaving = true;
        }
        for i in 0..1 + w.rng.below(2) {
            let scale = 0.30 + 0.22 * i as f32 + 0.05 * w.rng.unit();
            let at = w.right() + 30.0 * i as f32 + w.rng.range(20.0, 90.0);
            self.spouts.push(Spout { world: w.sea.world(at, scale), scale, size: 0.0, seed: w.rng.unit() });
        }
        w.cat_to(-3.0, 70.0);
        self.giant = Some(Giant::new());
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        self.rest += dt;
        if w.on_post() {
            w.captain.face = 1.0;
            let hard = w.ship.tilt.abs() > 0.30 || (self.age * 0.23).sin() > 0.55;
            w.captain.pose = if hard { Pose::Brace } else { Pose::Steer(w.wheel.x) };
        }
        if !w.cat_busy() {
            w.cat.mood = Purr::Scared;
        }
        // The wind plays with the flame.
        ease(&mut w.ship.flame, 0.42 + 0.34 * noise1(self.age * 2.3) + 0.3 * a.pulse, 0.12, dt);
        w.want.swell = 0.80 + 0.28 * a.loud;
        w.wind = 150.0 + 90.0 * a.loud;
        self.play(w, t);
        let strike = a.drop > 0.0 || a.kick && self.rest > 2.4 && a.loud > 0.5 && w.rng.chance(0.4);
        let peak = !self.struck && t.to_peak() < 0.0 && self.age > 3.0;
        if peak {
            // This one hits the mast.
            self.struck = true;
            self.rest = 0.0;
            if let Some(g) = &mut self.giant {
                g.spark = 1.6;
            }
            let top = w.ship.place(-3.0, 95.0);
            w.sky.lightning(top.x, top.y, 1.2);
            w.shake = 5.0;
            self.elmo = 1.0;
            w.ship.tears.push((2, 0.62, 0.40, 0.15));
            w.bits.burst(&mut w.rng, Bit::Spark, top, 120.0, 60, 1.2, |r| if r > 0.4 { shine(190, 226, 255) } else { shine(255, 240, 180) });
            self.prize.send(BLUE, top, 2.6, 22.0);
        } else if strike {
            self.rest = 0.0;
            if let Some(g) = &mut self.giant {
                g.spark = 1.0;
            }
            let side = if w.rng.chance(0.65) { w.right() } else { w.left() };
            let x = side + w.rng.signed() * w.w * 0.16;
            let ground = w.sea.horizon + 6.0;
            w.sky.lightning(x, ground, 0.55 + 0.45 * a.drop.max(a.bass));
            w.shake = w.shake.max(2.2);
        }
        self.prize.step(w, dt);
        if self.elmo > 0.01 {
            self.elmo *= (-dt / 4.5).exp();
            for (u, v) in [(-3.0, 95.0), (24.0, 71.0), (64.0, 37.0), (-18.0, 61.0), (16.0, 80.0)] {
                if w.rng.rate(26.0 * self.elmo, dt) {
                    let p = w.ship.place(u, v);
                    let vel = vec2(w.rng.signed() * 22.0, -w.rng.range(4.0, 34.0));
                    w.bits.add(Bit::Spark, p, vel, 0.5, 1.0, shine(150, 210, 255));
                }
                let p = w.ship.place(u, v);
                w.glow(p, 9.0, shine(120, 190, 255), self.elmo * (0.6 + 0.4 * noise1(self.age * 14.0 + u)));
            }
        }
        // Spray torn off the crests by the wind.
        if w.rng.rate(46.0, dt) {
            let x = w.rng.range(0.0, w.w);
            let foam = tone(w.look.sea[5]);
            if w.sea.slope(x, 6.0).abs() > 0.2 {
                let v = vec2(-w.rng.range(20.0, 60.0), -w.rng.range(10.0, 50.0));
                w.bits.add(Bit::Drop, vec2(x, w.sea.y(x) - 1.0), v, 1.5, 1.0, foam);
            }
        }
        for s in &mut self.spouts {
            let want = if t.left() < 3.0 { 0.0 } else { 0.7 + 0.5 * a.bass };
            ease(&mut s.size, want, 1.4, dt);
        }
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if !self.leaving {
            self.leaving = true;
            w.rain = 0.0;
            if !w.cat_busy() {
                w.cat.mood = Purr::Sit;
            }
            w.cat_to(4.0, 16.0);
            w.ship.flame = 1.0;
            self.prize.settle(w, BLUE);
            w.captain.bare = false;
            self.hat = None;
        }
        w.lean_in *= (-t.dt / 0.8).exp();
        if let Some(g) = &mut self.giant {
            ease(&mut g.seen, 0.0, 0.5, t.dt);
            ease(&mut g.awake, 0.0, 0.3, t.dt);
            g.breath = 0.0;
            g.step(t.dt, 0.0, vec2(-1.0, 0.0));
        }
        self.flyers.step(t.dt, &mut w.rng, w.w, w.sea.horizon, 1.0, false);
        for s in &mut self.spouts {
            ease(&mut s.size, 0.0, 1.0, t.dt);
        }
        self.age += t.dt;
        self.age > 1.0 && self.giant.as_ref().is_none_or(|g| g.seen < 0.02) && self.spouts.iter().all(|s| s.size < 0.03)
    }

    fn draw(&self, c: &mut Canvas, _scrap: &mut Canvas, w: &World, at: Layer) {
        if let Some(g) = &self.giant {
            let seat = self.seat(w);
            match at {
                Layer::Sky => g.draw(c, &w.look, seat, w.sky.flash + 0.4 * g.spark),
                Layer::Back => {
                    self.flyers.draw(c, &w.look);
                    g.draw_wind(c, seat, (w.wind / 330.0).min(1.0));
                }
                Layer::Over => {
                    if let Some((from, k, home)) = self.hat.filter(|h| h.1 >= 0.0) {
                        let to = if home { Self::head(w) } else { Giant::crown(seat) - vec2(14.0, 2.0) };
                        let e = k * k * (3.0 - 2.0 * k);
                        let p = from + (to - from) * e - vec2(0.0, 34.0 * (k * std::f32::consts::PI).sin());
                        folk::draw_hat(c, p, if home { 0.5 * (k * 11.0).sin() } else { k * 15.0 }, 1.0);
                    }
                }
                _ => {}
            }
        }
        let Layer::Far(far, near) = at else { return };
        for s in self.spouts.iter().filter(|s| s.scale > far && s.scale <= near && s.size > 0.02) {
            let x = w.sea.column(s.world, s.scale) + 26.0 * noise1(self.age * 0.16 + s.seed * 30.0);
            let y = w.sea.row(s.scale) + 2.0;
            let (light, dark) = (tone(w.look.clouds[1]), tone(w.look.clouds[2]));
            let foam = tone(w.look.sea[4]);
            for row in 0..y as i32 {
                let up = 1.0 - row as f32 / y;
                let half = (3.0 + 34.0 * up.powf(2.4)) * s.size * (0.6 + s.scale);
                let mid = x + 13.0 * noise1(up * 2.2 + self.age * 0.5 + s.seed * 9.0) * (0.3 + up);
                for px in (mid - half) as i32..=(mid + half) as i32 {
                    let u = (px as f32 - mid) / half.max(0.5);
                    // Bands of water winding up the funnel.
                    let wind = ((u.asin().abs() * 1.3 + up * 21.0 - self.age * 5.0) * 1.4).sin();
                    let v = 0.55 + 0.45 * u + 0.35 * wind;
                    if (1.0 - u * u) * (0.7 + 0.3 * smoothstep(0.0, 0.2, up)) > bayer(px, row) * 0.62 {
                        c.mix(px, row, if v > 0.62 { light } else { dark }, 0.82);
                    }
                }
            }
            for i in 0..26 {
                let a = hash(i * 3) * std::f32::consts::TAU + self.age * (4.0 + 3.0 * hash(i));
                let r = 13.0 * s.size * (0.5 + hash(i * 7));
                let p = vec2(x + a.cos() * r, y - 2.0 - 5.0 * hash(i * 5) * (0.5 + 0.5 * a.sin()));
                c.mix(p.x as i32, p.y as i32, foam, 0.8);
                c.mix(p.x as i32 + 1, p.y as i32, mix_ink(foam, dark, 0.4), 0.6);
            }
        }
    }
}
