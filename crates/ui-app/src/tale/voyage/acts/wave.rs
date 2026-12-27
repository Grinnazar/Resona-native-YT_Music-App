//! A wave as high as a temple, with claws of foam. The ship goes up and over it in the best moment
//! of the song; then its sisters come, with koi in their crests, and from the last one a dragon
//! rises. In the colours of the old woodblock prints.

use egui::{vec2, Vec2};

use super::dragon::{koi, wag, Dragon, GOLDEN};
use super::{Act, Layer, Prize, FOAM};
use crate::progress_bar::scene::rng::{hash, lerp, noise1, smoothstep, Rng};
use crate::tale::canvas::{bayer, ink, Canvas, Grain, Ink};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::folk::{Pose, Purr};
use crate::tale::voyage::life::draw_fish;
use crate::tale::voyage::look::Look;
use crate::tale::voyage::sea::{Hump, Weather};
use crate::tale::voyage::World;
use crate::tale::Tick;

/// Paper, indigo and Prussian blue.
const PRINT: Look = Look {
    sky: [[0.50, 0.52, 0.52], [0.70, 0.67, 0.60], [0.86, 0.80, 0.68], [0.95, 0.88, 0.74]],
    orb: [0.90, 0.34, 0.24],
    halo: [0.40, 0.16, 0.08],
    clouds: [[0.93, 0.88, 0.78], [0.78, 0.74, 0.68], [0.60, 0.60, 0.60], [0.44, 0.47, 0.52]],
    sea: [[0.06, 0.11, 0.25], [0.09, 0.19, 0.38], [0.15, 0.31, 0.52], [0.40, 0.58, 0.70], [0.74, 0.83, 0.82], [0.97, 0.96, 0.90]],
    haze: [0.88, 0.81, 0.68],
    tint: [0.98, 0.94, 0.88],
    rim: [0.20, 0.14, 0.08],
    stars: 0.0,
    puffs: 0.35,
    lid: 0.42,
    mist: 0.12,
    orb_at: [0.83, 0.62],
    orb_r: 12.0,
    dark: 0.15,
};

const PAPER: Ink = ink(248, 245, 232);
const SHADE: Ink = ink(178, 206, 216);
const LINE: Ink = ink(18, 34, 70);
const BLUES: [Ink; 4] = [ink(20, 42, 88), ink(34, 74, 128), ink(76, 128, 172), ink(154, 192, 206)];

/// Seconds from the horizon of our picture to the ship.
const ROLL: f32 = 4.6;
/// Seconds until the sea is free for the next wave, and how long the dragon needs at least.
const CALM: f32 = 3.5;
const DANCE: f32 = 6.0;

/// A fish that jumps out of the crest.
struct Koi {
    p: Vec2,
    v: Vec2,
    kind: i32,
}

pub struct GreatWave {
    age: f32,
    /// Time since the giant wave set off.
    roll: Option<f32>,
    broke: bool,
    after: f32,
    /// Waves that came before this one, and how high this one is.
    sisters: i32,
    tall: f32,
    /// No other wave comes after this one: it brings the dragon.
    last: bool,
    fish: Vec<Koi>,
    dragon: Option<Dragon>,
    small: f32,
    prize: Prize,
    leaving: bool,
    hump: Hump,
    seed: i32,
}

impl Default for GreatWave {
    fn default() -> Self {
        Self { age: 0.0, roll: None, broke: false, after: 0.0, sisters: 0, tall: 1.0, last: false, fish: Vec::new(), dragon: None, small: 0.0, prize: Prize::default(), leaving: false, hump: Hump::default(), seed: 1 }
    }
}

/// A hand of foam: fingers that curl down like claws.
#[allow(clippy::too_many_arguments)]
fn claw(c: &mut Canvas, p: Vec2, dir: f32, size: f32, seed: i32, time: f32, ink: Ink, grow: f32) {
    for f in 0..3 {
        let r = hash(seed * 7 + f);
        let mut a = dir + (f as f32 - 1.0) * 0.62 + 0.35 * (r - 0.5) + 0.10 * (time * 3.0 + r * 9.0).sin();
        let mut q = p;
        let len = size * (0.24 + 0.12 * r);
        for k in 0..4 {
            let w = (size * 0.145 * (1.0 - k as f32 / 4.4) + 0.35) + grow;
            let next = q + vec2(a.cos(), a.sin()) * len;
            c.limb(q, w, next, (w * 0.78).max(0.5), |_, _| ink);
            q = next;
            // Always bends down and forward.
            a -= 0.42 + 0.2 * r;
        }
    }
}

impl GreatWave {
    /// Not enough time for this wave, another one and the dragon.
    fn no_other(t: &Tick) -> bool {
        t.left() < 2.0 * ROLL + CALM + DANCE + 1.0
    }

    /// Fish jump out of the crest over the ship, and the golden one flies on.
    fn koi(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let foam = PAPER;
        let running = !self.leaving && self.roll.is_some_and(|s| s < ROLL + 0.5);
        if running && self.hump.high > w.h * 0.17 && self.hump.x < w.w && (a.kick || w.rng.rate(if self.sisters > 0 { 2.6 } else { 0.9 }, dt)) {
            let x = (self.hump.x + w.rng.range(-20.0, 30.0)).min(w.w - 2.0);
            let v = vec2(-w.rng.range(36.0, 104.0), -w.rng.range(40.0, 96.0));
            let p = vec2(x, w.sea.y(x) - 2.0);
            self.fish.push(Koi { p, v, kind: (w.rng.unit() * 900.0) as i32 });
            w.bits.splash(&mut w.rng, p, 4.0, 60.0, 10, foam);
        }
        // The golden one: off the last crest, or straight out of the sea when no wave is left.
        if self.dragon.is_none() && self.last && !self.leaving {
            let crest = running && self.hump.x < w.right() + 14.0;
            if crest || self.broke && self.after > 1.6 {
                let x = if crest { self.hump.x } else { w.right() + 10.0 };
                let p = vec2(x, w.sea.y(x) - 3.0);
                let high = (p.y - w.h * 0.17).max(16.0);
                self.dragon = Some(Dragon::new(p, vec2(-14.0, -(2.0 * 150.0 * high).sqrt())));
                w.bits.splash(&mut w.rng, p, 10.0, 130.0, 44, foam);
                w.sea.push(x, 14.0, 70.0);
            }
        }
        if let Some(d) = &mut self.dragon {
            d.step(w, t);
            // When it passes the ship, the pearl goes over.
            let near = (d.p.x - w.ship.at.x).abs() < 34.0 && d.grown_up() > 2.0;
            if !self.prize.sent() && (near && (a.kick || a.beat) || d.grown_up() > 6.5) {
                if let Some(p) = d.give() {
                    self.prize.send(FOAM, p, 2.0, 24.0);
                    w.ship.koi = true;
                }
            }
        }
        let (sea, bits, rng) = (&mut w.sea, &mut w.bits, &mut w.rng);
        self.fish.retain_mut(|f| {
            f.v.y += 150.0 * dt;
            f.p += f.v * dt;
            let y = sea.y(f.p.x.max(0.0));
            if f.v.y > 0.0 && f.p.y > y + 3.0 {
                bits.splash(rng, vec2(f.p.x, y), 4.0, 70.0, 12, foam);
                sea.dent(f.p.x, 5.0, 50.0);
                return false;
            }
            f.p.x > -30.0
        });
    }

    fn set(&mut self, w: &mut World, dt: f32) {
        let Some(s) = &mut self.roll else { return };
        *s += dt;
        let s = *s;
        let ship = w.ship.at.x + 8.0;
        let start = w.w + 150.0;
        let k = s / ROLL;
        let x = if k < 1.0 { lerp(start, ship, k.powf(0.88)) } else { ship - (s - ROLL) * 74.0 };
        // It towers up on the right and has lost some of its height when it reaches us.
        let grow = smoothstep(0.0, 0.42, k);
        let top = w.h * self.tall;
        let high = if k < 1.0 { lerp(top * 0.47, top * 0.27, smoothstep(0.45, 1.0, k)) * grow } else { top * 0.27 * (1.0 - 0.28 * (s - ROLL)).max(0.0) };
        self.hump = Hump { x, high, front: 34.0 + high * 0.55, back: 120.0 + high * 1.3 };
        w.sea.hump = self.hump;
    }

    fn draw_wave(&self, c: &mut Canvas, w: &World) {
        let h = self.hump;
        if h.high < 6.0 {
            return;
        }
        let g = Grain::get();
        let t = self.age;
        let line = w.sea.line;
        // Stripes that run up the face, as if the wave drinks the sea.
        for x in ((h.x - h.front) as i32).max(0)..((h.x + h.back) as i32).min(c.w) {
            let top = w.sea.y(x as f32);
            let up = h.at(x as f32);
            if up < 2.0 {
                continue;
            }
            // Hollow in front: the stripes lean into the curl.
            let away = x as f32 - h.x;
            let wide = 3.4 + 0.045 * up;
            for y in top.max(0.0) as i32..(line + 22.0) as i32 {
                let d = y as f32 - top;
                let flow = if away < 0.0 { -away * 0.22 * smoothstep(0.0, 24.0, -away) } else { -away * 0.06 };
                let wob = 2.6 * (g.at(x * 2 + (t * 26.0) as i32, y * 2) - 0.5);
                let q = (d + flow + wob) / wide - t * 1.2;
                let n = q.floor() as i32;
                let part = q - q.floor();
                let pick = [0, 2, 0, 1, 3, 1][n.rem_euclid(6) as usize];
                let fade = smoothstep(up * 0.55 + 8.0, up + 24.0, d);
                if fade > bayer(x, y) {
                    continue;
                }
                c.put(x, y, if part < 0.16 && pick != 0 { BLUES[0] } else { BLUES[pick] });
            }
            for d in 0..2 {
                c.put(x, top as i32 + d, if d == 0 { PAPER } else { SHADE });
            }
        }
        // The lip rolls over to the left.
        let k = h.high / (w.h * 0.45);
        let r = 26.0 * k.sqrt();
        let crest = vec2(h.x, w.sea.y(h.x.clamp(0.0, w.w)));
        let hub = crest + vec2(-r * 0.75, r * 0.62);
        let mut rim = Vec::new();
        for i in 0..=14 {
            let a = -0.55 - i as f32 / 14.0 * 2.75;
            let fat = r * (1.0 + 0.10 * noise1(i as f32 * 1.7 + t * 2.0));
            rim.push(hub + vec2(a.cos() * fat * 1.12, a.sin() * fat));
        }
        let mut shape = rim.clone();
        for i in (0..=14).rev() {
            let a = -0.45 - i as f32 / 14.0 * 2.55;
            shape.push(hub + vec2(a.cos() * r * 0.78 + r * 0.16, a.sin() * r * 0.62 + r * 0.18));
        }
        c.poly(&shape, |x, y| {
            let d = (vec2(x as f32, y as f32) - hub).length() / r;
            let n = (d * 9.0 - t * 1.2 + 2.0 * g.at(x * 3, y * 3)).floor() as i32;
            Some(BLUES[[0, 1, 0, 2][n.rem_euclid(4) as usize]])
        });
        // Claws along the lip and back over the crest: outline first, then foam.
        let mut hands: Vec<(Vec2, f32, f32, i32)> = Vec::new();
        for (i, p) in rim.iter().enumerate().skip(1) {
            let a = -0.55 - i as f32 / 14.0 * 2.75;
            hands.push((*p, a - 0.35, (7.0 + 9.0 * (i as f32 / 14.0)) * k.sqrt().max(0.45), i as i32));
        }
        for i in 0..11 {
            let x = h.x + 7.0 + i as f32 * 8.0;
            if x < w.w + 8.0 {
                let y = w.sea.y(x.clamp(0.0, w.w));
                hands.push((vec2(x, y), -2.0, (7.5 - 0.45 * i as f32) * k.sqrt().max(0.45), 40 + i));
            }
        }
        for (pass, ink, grow) in [(0, LINE, 1.0), (1, SHADE, 0.45), (2, PAPER, 0.0)] {
            for (p, a, size, seed) in &hands {
                let off = if pass == 1 { vec2(1.0, 1.0) } else { Vec2::ZERO };
                c.disc(*p + off, size * 0.30 + grow, ink);
                claw(c, *p + off, *a, *size, seed + self.seed, t, ink, grow);
            }
        }
        // Koi climb the face as if it were the great waterfall.
        for i in 0..5 {
            let f = (hash(i * 7 + self.seed) + t * (0.16 + 0.05 * hash(i))).fract();
            let x = h.x - h.front * (0.62 - 0.40 * f) + 13.0 * (hash(i * 3 + self.seed) - 0.5) + 2.0 * (t * 3.0 + i as f32).sin();
            let y = lerp(line + 4.0, w.sea.y(x.clamp(0.0, w.w)) + 9.0, f);
            if h.high > 52.0 && y > w.sea.y(x.clamp(0.0, w.w)) + 5.0 {
                draw_fish(c, vec2(x, y), vec2(0.35, -1.0), 15.0, 6.6, koi(i + self.seed), wag(t, i), 0.3);
            }
        }
        // Drops like snow in front of it.
        for i in 0..70 {
            let (a, b) = (hash(i * 5 + self.seed), hash(i * 5 + 1));
            let fall = (b + t * (0.5 + 0.4 * a)).fract();
            let p = rim[14] + vec2((a - 0.72) * r * 3.2 - 12.0 * fall, (fall - 0.35) * r * 3.0);
            if p.y < w.sea.y(p.x.clamp(0.0, w.w)) {
                c.put(p.x as i32, p.y as i32, PAPER);
                if a > 0.7 {
                    c.put(p.x as i32 + 1, p.y as i32, PAPER);
                    c.put(p.x as i32, p.y as i32 + 1, SHADE);
                }
            }
        }
    }

    /// Far away a mountain with snow on it keeps calm.
    fn draw_mountain(&self, c: &mut Canvas, w: &World) {
        let mid = w.right() - w.w * 0.075;
        let base = w.sea.horizon + 2.0;
        let high = w.h * 0.145;
        let seen = (self.age * 0.4).min(1.0) * if self.leaving { 0.0 } else { 1.0 };
        for x in (mid - high * 2.4) as i32..=(mid + high * 2.4) as i32 {
            let u = ((x as f32 - mid) / (high * 2.4)).abs();
            let top = high * (1.0 - u.powf(0.62)).clamp(0.0, 0.93) * 1.08;
            for d in 0..top as i32 {
                let y = base as i32 - d;
                if bayer(x, y) > seen {
                    continue;
                }
                let snow = d as f32 > high * (0.52 + 0.12 * noise1(x as f32 * 0.42) + 0.05 * hash(x));
                let lit = x as f32 > mid + 2.0 * noise1(d as f32 * 0.4);
                c.put(x, y, match (snow, lit) {
                    (true, true) => PAPER,
                    (true, false) => ink(204, 214, 216),
                    (false, true) => ink(116, 134, 156),
                    (false, false) => ink(82, 100, 130),
                });
            }
        }
    }
}

impl Act for GreatWave {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        w.turn_to(PRINT, 5.0);
        w.want = Weather { swell: 0.34, chop: 0.75, front: 0.9, mirror: 0.05, horizon: 0.46, line: 0.66, ..Default::default() };
        w.scenery(&[]);
        w.deep.height = 0.0;
        w.pace = 26.0;
        w.wind = 120.0;
        w.rain = 0.0;
        w.snow = 0.0;
        w.ship.furl = 0.0;
        w.goal = -33.0;
        for s in &mut w.shoals {
            s.leaving = true;
        }
        self.seed = (w.rng.unit() * 900.0) as i32;
        w.cat_to(34.0, 27.5);
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        // Smaller sisters announce it.
        if self.roll.is_none() {
            w.want.swell = 0.30 + 0.35 * a.loud;
            if a.drop > 0.0 || a.kick && w.rng.chance(0.12) {
                self.small = 1.0;
            }
            if self.small > 0.0 {
                self.small -= 0.27 * dt;
                let k = 1.0 - self.small;
                w.sea.hump = Hump { x: lerp(w.w + 60.0, -90.0, k), high: 24.0 * (k * std::f32::consts::PI).sin().max(0.0), front: 40.0, back: 76.0 };
            }
            if t.to_peak() < ROLL && self.age > 1.0 || t.left() < ROLL + 7.0 {
                self.roll = Some(0.0);
                self.small = 0.0;
                self.last = Self::no_other(t);
                w.cat_to(-3.0, 70.0);
            }
        } else if self.broke && self.after > CALM && self.dragon.is_none() && !self.last {
            // Her sister follows, on a beat.
            if a.drop > 0.0 || a.kick && a.bass > 0.4 || self.after > CALM + 1.6 {
                self.sisters += 1;
                self.tall = [1.0, 0.78, 1.04, 0.86][self.sisters as usize % 4];
                self.seed += 77;
                self.roll = Some(0.0);
                self.broke = false;
                self.last = Self::no_other(t);
                w.cat_to(-3.0, 70.0);
            }
        }
        self.set(w, dt);
        let mut rng = Rng::new(self.age.fract(), 0x11);
        if let Some(s) = self.roll {
            // Spray blown off the crest.
            if self.hump.high > 20.0 {
                for _ in 0..3 {
                    let p = vec2(self.hump.x + rng.range(-24.0, 40.0), w.sea.y(self.hump.x.clamp(0.0, w.w)) - rng.range(0.0, 16.0));
                    if p.x < w.w {
                        w.bits.add(Bit::Drop, p, vec2(-rng.range(20.0, 80.0), -rng.range(0.0, 46.0)), 2.0, 1.0 + f32::from(u8::from(rng.chance(0.3))), PAPER);
                    }
                }
                w.shake = w.shake.max(0.55 + 1.4 * smoothstep(0.2, 1.0, s / ROLL) * a.bass);
            }
            if !self.broke && s >= ROLL {
                self.broke = true;
                self.after = 0.0;
                w.shake = 8.0;
                w.sky.flash = 0.45;
                for i in 0..9 {
                    let x = w.ship.at.x - 60.0 + 17.0 * i as f32;
                    let y = w.sea.y(x.max(0.0));
                    w.bits.splash(&mut w.rng, vec2(x, y - 6.0), 14.0, 190.0, 30, PAPER);
                }
                w.sea.dent(w.ship.at.x, 40.0, 200.0);
            }
        }
        self.koi(w, t);
        if self.broke {
            self.after += dt;
            w.want.swell = 0.22;
            if self.after > 2.6 && self.after - dt <= 2.6 {
                w.cat_to(34.0, 27.5);
            }
            // Runs out over the deck.
            if self.after < 2.5 && w.rng.rate(70.0, dt) {
                let p = w.ship.place(w.rng.range(-40.0, 40.0), 20.0);
                w.bits.add(Bit::Drop, p, vec2(-w.rng.range(0.0, 50.0), -20.0), 2.0, 1.0, PAPER);
            }
        }
        self.prize.step(w, dt);
        if w.on_post() {
            w.captain.face = 1.0;
            w.captain.pose = match self.roll {
                Some(s) if s < ROLL + 0.6 => if s < 1.6 { Pose::Point } else { Pose::Brace },
                Some(_) if self.dragon.as_ref().is_some_and(|d| (d.grown_up() * 0.5).fract() > 0.6) => Pose::Point,
                Some(_) => Pose::Cheer,
                None => Pose::Steer(w.wheel.x),
            };
        }
        if !w.cat_busy() {
            w.cat.mood = if self.after > 2.0 { Purr::Sit } else { Purr::Scared };
            if let Some(d) = &self.dragon {
                w.cat.eye_on = vec2(d.p.x - w.ship.at.x, w.ship.at.y - d.p.y);
            }
        }
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if !self.leaving {
            self.leaving = true;
            self.prize.settle(w, FOAM);
            w.ship.koi = true;
            w.cat.mood = Purr::Sit;
            if self.roll.is_none() {
                w.sea.hump = Hump::default();
            }
        }
        self.age += t.dt;
        self.last = false;
        self.koi(w, t);
        if let Some(d) = &mut self.dragon {
            d.leaving = true;
            d.give();
            if d.gone() {
                self.dragon = None;
            }
        }
        if self.roll.is_some() {
            self.set(w, t.dt);
            if self.hump.high < 1.0 || self.hump.x < -160.0 {
                w.sea.hump = Hump::default();
                self.roll = None;
            }
        }
        self.roll.is_none() && self.dragon.is_none()
    }

    fn draw(&self, c: &mut Canvas, _scrap: &mut Canvas, w: &World, at: Layer) {
        match at {
            Layer::Sky => self.draw_mountain(c, w),
            Layer::Back => {
                self.draw_wave(c, w);
                if let Some(d) = &self.dragon {
                    d.draw(c, false);
                }
            }
            Layer::Front => {
                for f in &self.fish {
                    draw_fish(c, f.p, f.v, if f.kind < 0 { 21.0 } else { 16.0 }, 7.4, if f.kind < 0 { GOLDEN } else { koi(f.kind) }, wag(self.age, f.kind), 0.4);
                }
                if let Some(d) = &self.dragon {
                    d.draw(c, true);
                }
                if self.after <= 0.0 || self.after >= 2.0 {
                    return;
                }
                // Foam everywhere for a moment.
                for i in 0..160 {
                    let p = vec2(hash(i * 3) * w.w * 0.5, w.sea.y(hash(i * 3) * w.w * 0.5) - hash(i * 3 + 1) * 30.0 * (1.0 - self.after / 2.0) + 4.0);
                    c.put(p.x as i32, p.y as i32, if i % 3 == 0 { SHADE } else { PAPER });
                }
            }
            _ => {}
        }
    }
}
