//! The old tale of the koi that swims up the great water and becomes a dragon. It leaves the wave
//! as a golden fish, grows in the air, coils around the ship and brings the pearl it was chasing.

use egui::{vec2, Vec2};

use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep};
use crate::tale::canvas::{ink, shine, Canvas, Ink};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::life::draw_fish;
use crate::tale::voyage::World;
use crate::tale::Tick;

const PAPER: Ink = ink(248, 245, 232);
const SHADE: Ink = ink(178, 206, 216);
const LINE: Ink = ink(18, 34, 70);
const BACK: [Ink; 3] = [ink(24, 50, 98), ink(38, 84, 138), ink(84, 140, 180)];
const RED: Ink = ink(214, 74, 52);
const GOLD: Ink = ink(236, 176, 72);
pub const GOLDEN: [Ink; 3] = [ink(255, 244, 190), ink(250, 190, 70), ink(214, 116, 44)];

/// Length of the grown dragon and its thickest radius, in pixels.
const LONG: f32 = 236.0;
const THICK: f32 = 6.6;
const GRAVITY: f32 = 150.0;

/// One pixel of the way it flew.
#[derive(Debug, Clone, Copy)]
struct Step {
    p: Vec2,
    /// Which way its back points: 0 and PI are the two sides of the way, between them it shows us its back.
    roll: f32,
    /// In front of the ship.
    near: bool,
}

#[derive(Debug, Clone)]
pub struct Dragon {
    /// Newest first.
    way: Vec<Step>,
    pub p: Vec2,
    v: Vec2,
    roll: f32,
    age: f32,
    /// Seconds since it stopped being a fish.
    since: Option<f32>,
    grown: f32,
    voices: [f32; 32],
    jaw: f32,
    /// The pearl it chases, until the ship has it.
    pearl: Option<Vec2>,
    pub leaving: bool,
}

impl Dragon {
    /// A golden koi leaps up from `p`.
    pub fn new(p: Vec2, v: Vec2) -> Self {
        Self {
            way: vec![Step { p, roll: 0.0, near: false }],
            p,
            v,
            roll: 0.0,
            age: 0.0,
            since: None,
            grown: 0.0,
            voices: [0.0; 32],
            jaw: 0.0,
            pearl: None,
            leaving: false,
        }
    }

    pub fn grown_up(&self) -> f32 {
        self.since.unwrap_or(0.0)
    }

    /// The pearl is given away: where it was.
    pub fn give(&mut self) -> Option<Vec2> {
        self.pearl.take()
    }

    pub fn gone(&self) -> bool {
        self.leaving && self.way.last().is_some_and(|s| s.p.y < -12.0) && self.p.y < -40.0
    }

    /// A big loop over the whole picture: high over the cover, low where the sides are free.
    fn goal(&self, w: &World) -> Vec2 {
        if self.leaving {
            return vec2(self.p.x + 40.0, -420.0);
        }
        let a = 1.02 + 0.66 * self.since.unwrap_or(0.0);
        let mid = w.sea.horizon * 0.62;
        vec2(w.w * 0.5 + (w.w * 0.5 - 30.0) * a.sin(), mid - w.h * 0.17 * (2.0 * a + 0.9).sin())
    }

    pub fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        for (v, band) in self.voices.iter_mut().zip(a.bands) {
            let tau = if band > *v { 0.04 } else { 0.24 };
            ease(v, band, tau, dt);
        }
        ease(&mut self.jaw, if a.drop > 0.0 { 1.6 } else { 0.15 + 0.75 * a.pulse * a.loud }, 0.09, dt);
        if let Some(s) = &mut self.since {
            *s += dt;
            self.grown = smoothstep(0.0, 1.7, *s);
            let goal = self.goal(w);
            let far = goal - self.p;
            let want = far * 1.9;
            let speed = want.length().max(1.0);
            let most = 128.0 + 40.0 * a.loud;
            let want = want * (speed.clamp(70.0, most) / speed);
            self.v += (want - self.v) * (2.6 * dt).min(1.0);
        } else {
            // Still a fish: flies like one.
            self.v.y += GRAVITY * dt;
            if self.v.y > -16.0 {
                self.since = Some(0.0);
                self.pearl = Some(self.p);
                w.shake = w.shake.max(4.0);
                w.sky.flash = w.sky.flash.max(0.5);
                w.bits.burst(&mut w.rng, Bit::Drop, self.p, 110.0, 70, 1.6, |r| if r > 0.4 { PAPER } else { SHADE });
                w.bits.burst(&mut w.rng, Bit::Mote, self.p, 60.0, 30, 2.0, |_| shine(255, 226, 130));
            }
        }
        self.p += self.v * dt;
        let d = self.v.normalized();
        let want = (-d.x * 1.7).clamp(-1.0, 1.0).acos();
        ease(&mut self.roll, want, 0.16, dt);
        while (self.p - self.way[0].p).length() >= 1.0 {
            let p = self.way[0].p + (self.p - self.way[0].p).normalized();
            // Goes behind the ship to the left and comes back in front of it.
            self.way.insert(0, Step { p, roll: self.roll, near: d.x > 0.0 });
            self.way.truncate(LONG as usize + 24);
        }
        if let Some(p) = &mut self.pearl {
            // Always just out of reach.
            let to = self.p + d * (34.0 + 9.0 * (self.age * 2.3).sin()) + vec2(-d.y, d.x) * 7.0 * (self.age * 3.1).sin();
            *p += (to - *p) * (7.0 * dt).min(1.0);
            let p = *p;
            w.glow(p, 20.0 + 8.0 * a.pulse, shine(120, 232, 200), 0.75);
            w.glow(p, 7.0, shine(255, 255, 255), 0.9);
            if w.rng.rate(26.0, dt) {
                let v = vec2(w.rng.signed() * 12.0, w.rng.signed() * 12.0);
                w.bits.add(Bit::Mote, p, v, 0.8, 1.0, shine(150, 244, 214));
            }
        }
        if self.grown > 0.2 {
            // Foam comes off its mane like off a crest.
            if w.rng.rate(16.0 + 60.0 * a.pulse, dt) {
                let (p, d) = self.spine(w.rng.range(0.0, 0.9) * self.length());
                w.bits.add(Bit::Drop, p, vec2(-d.x * 20.0 + w.rng.signed() * 16.0, w.rng.signed() * 14.0), 1.6, 1.0, PAPER);
            }
            if a.drop > 0.0 {
                let mouth = self.p + d * 22.0;
                for _ in 0..34 {
                    let v = d * w.rng.range(60.0, 170.0) + vec2(w.rng.signed() * 26.0, w.rng.signed() * 26.0);
                    w.bits.add(Bit::Drop, mouth, v, 1.8, 1.0, PAPER);
                }
            }
        }
    }

    fn length(&self) -> f32 {
        lerp(16.0, LONG, self.grown).min(self.way.len() as f32 - 8.0).max(4.0)
    }

    /// Place `s` pixels behind the nose and the direction there; the body swims like an eel.
    fn spine(&self, s: f32) -> (Vec2, Vec2) {
        let last = self.way.len() - 1;
        let i = (s as usize).min(last);
        let d = self.way[i.saturating_sub(5)].p - self.way[(i + 6).min(last)].p;
        let d = if d.length_sq() > 0.01 { d.normalized() } else { self.v.normalized() };
        let beat = (self.age * 5.2 - s * 0.075).sin() * 5.4 * self.grown * smoothstep(10.0, 90.0, s);
        (self.way[i].p + vec2(-d.y, d.x) * beat, d)
    }

    fn radius(&self, t: f32) -> f32 {
        let full = THICK * (0.72 + 0.28 * smoothstep(0.0, 0.22, t)) * (1.0 - 0.86 * smoothstep(0.42, 1.0, t));
        lerp(2.0, full, self.grown).max(1.0)
    }

    pub fn draw(&self, c: &mut Canvas, near: bool) {
        let last = self.way.len() - 1;
        if self.grown < 0.30 {
            // The fish it still is, or still looks like.
            if !near {
                let d = if self.v.length_sq() > 1.0 { self.v.normalized() } else { vec2(-1.0, 0.0) };
                draw_fish(c, self.p, d, 21.0, 9.5, GOLDEN, (self.age * 17.0).sin(), 0.5);
            }
            if self.grown <= 0.0 {
                return;
            }
        }
        let long = self.length();
        let here = |s: f32| self.way[(s as usize).min(last)];
        // Tail: a flame of foam.
        if here(long).near == near {
            let (p, d) = self.spine(long);
            for f in 0..5 {
                let a = (f as f32 - 2.0) * 0.42 + 0.22 * (self.age * 6.0 + f as f32).sin();
                let q = -d;
                let q = vec2(q.x * a.cos() - q.y * a.sin(), q.x * a.sin() + q.y * a.cos());
                let l = (13.0 - 2.4 * (f as f32 - 2.0).abs()) * self.grown;
                c.limb(p, 2.8, p + q * l, 1.2, |_, _| LINE);
                c.limb(p, 1.9, p + q * (l - 1.0), 0.6, |_, _| if f % 2 == 0 { PAPER } else { SHADE });
            }
        }
        // The body, row by row from the tail to the neck.
        let legs = [0.60 * long, 0.24 * long];
        let steps = (long * 1.15) as i32;
        for i in (0..=steps).rev() {
            let s = i as f32 / steps as f32 * long;
            let at = here(s);
            if at.near != near {
                continue;
            }
            let t = s / long;
            let (p, d) = self.spine(s);
            let n = vec2(-d.y, d.x);
            let r = self.radius(t);
            let (sin, cos) = at.roll.sin_cos();
            // Fins along its back, one for every voice of the music.
            let voice = self.voices[((t * 31.0) as usize).min(31)];
            if s > 10.0 && t < 0.95 {
                let phase = (s / 7.0).fract();
                let high = (2.4 + 8.5 * voice) * (1.0 - phase) * self.grown * (1.0 - 0.5 * t) * cos.abs().max(0.25);
                let root = p + n * (cos * r);
                let out = n * cos.signum();
                c.line(root, root + out * (high + 1.0) - d * phase * 3.0, LINE);
                if high > 1.4 {
                    c.line(root, root + out * (high - 0.4) - d * phase * 3.0, if voice > 0.62 { PAPER } else { RED });
                }
            }
            for leg in legs {
                if (s - leg).abs() < long / steps as f32 * 0.5 {
                    self.draw_leg(c, p, d, n * -cos, leg, 1.0);
                }
            }
            let rows = ((r + 1.0) * 4.0).ceil() as i32;
            for j in 0..=rows {
                let off = (j as f32 / rows as f32 * 2.0 - 1.0) * (r + 1.0);
                let q = p + n * off;
                let (x, y) = (q.x.floor() as i32, q.y.floor() as i32);
                if off.abs() > r {
                    c.put(x, y, LINE);
                    continue;
                }
                let v = off / r;
                // How much of its back we see here: 1 = the ridge, -1 = the middle of the belly.
                let b = v * cos + (1.0 - v * v).max(0.0).sqrt() * sin * 0.9;
                let col = if b < -0.34 {
                    if (s / 3.4).fract() < 0.30 { SHADE } else { PAPER }
                } else {
                    // Scales: arcs that overlap.
                    let row = (b * 2.4).floor();
                    let cell = (s / 5.0 + row * 0.5).fract() - 0.5;
                    let edge = (b * 2.4).fract() + cell.abs() * 1.2;
                    let lit = 0.4 * v.signum() * n.y.signum() + voice;
                    if edge > 0.92 { BACK[0] } else if edge < 0.42 && lit > 0.1 { BACK[2] } else { BACK[1] }
                };
                c.put(x, y, col);
            }
        }
        if here(0.0).near == near {
            self.draw_head(c);
        }
        if let Some(p) = self.pearl.filter(|_| near == (self.v.x > 0.0)) {
            c.disc(p, 3.6, shine(96, 214, 190));
            c.disc(p, 2.6, shine(206, 255, 240));
            c.put(p.x as i32 - 1, p.y as i32 - 1, shine(255, 255, 255));
        }
    }

    fn draw_leg(&self, c: &mut Canvas, p: Vec2, d: Vec2, down: Vec2, seed: f32, size: f32) {
        let down = if down.length() < 0.35 { vec2(0.0, 0.5) } else { down };
        let k = self.grown * size;
        let swing = (self.age * 3.4 + seed).sin();
        let knee = p + down * 11.0 * k + d * (3.0 + 5.0 * swing) * k;
        let foot = knee + down * 5.0 * k - d * (7.0 - 4.0 * swing) * k;
        for (grow, ink) in [(1.0, LINE), (0.0, BACK[1])] {
            c.limb(p, 3.2 * k + grow, knee, 2.0 * k + grow, |_, _| ink);
            c.limb(knee, 2.0 * k + grow, foot, 1.3 * k + grow, |_, _| ink);
        }
        for f in 0..4 {
            let a = (f as f32 - 1.5) * 0.62;
            let q = down.normalized() * a.cos() + d * a.sin();
            c.limb(foot, 1.5 * k, foot + q * 5.6 * k, 0.6, |_, _| LINE);
            c.line(foot, foot + q * 5.0 * k, PAPER);
        }
        // A tuft at the elbow.
        for f in 0..3 {
            let q = knee - d * (5.0 + 2.0 * f as f32) * k - down * (f as f32 * 2.0 - 1.0) * k;
            c.line(knee, q, if f == 1 { SHADE } else { PAPER });
        }
    }

    fn draw_head(&self, c: &mut Canvas) {
        let k = lerp(0.3, 1.0, self.grown);
        let (p, d) = self.spine(3.0);
        let cos = self.roll.cos();
        let tall = if cos.abs() < 0.55 { 0.55 * if self.v.x > 0.0 { -1.0 } else { 1.0 } } else { cos };
        let up = vec2(-d.y, d.x) * tall;
        let at = |x: f32, y: f32| p + d * (x * k) + up * (y * k);
        let time = self.age;
        let jaw = self.jaw.min(1.5) * 5.0;
        // Mane: locks of foam that stream back.
        for i in 0..9 {
            let y = 7.5 - 1.9 * i as f32;
            let long = 21.0 - 1.4 * (i as f32 - 3.5).abs() + 8.0 * self.voices[2 + i * 3];
            let mut a = at(1.0 - 0.3 * (y - 2.0).abs(), y);
            for j in 1..=6 {
                let t = j as f32 / 6.0;
                let wave = 3.2 * t * (time * 7.0 - t * 4.2 + i as f32 * 0.8).sin();
                let b = at(1.0 - long * t, y * (1.0 + 0.35 * t) + wave);
                let r = (2.5 * (1.0 - t) + 0.7) * k;
                c.limb(a, r + 0.9, b, r + 0.6, |_, _| LINE);
                a = b;
            }
            let mut a = at(1.0 - 0.3 * (y - 2.0).abs(), y);
            for j in 1..=6 {
                let t = j as f32 / 6.0;
                let wave = 3.2 * t * (time * 7.0 - t * 4.2 + i as f32 * 0.8).sin();
                let b = at(1.0 - long * t, y * (1.0 + 0.35 * t) + wave);
                c.limb(a, (2.5 * (1.0 - t) + 0.7) * k, b, 0.7, |_, _| if i % 3 == 1 { SHADE } else { PAPER });
                a = b;
            }
        }
        // Antlers.
        for (off, ink) in [(1.6, ink(170, 112, 44)), (0.0, GOLD)] {
            let (a, b, e) = (at(4.0 + off, 5.5), at(-4.0 + off, 12.5), at(-11.0 + off, 14.0));
            let (f, g) = (at(-2.0 + off, 10.8), at(1.0 + off, 16.0));
            for (grow, ink) in [(0.9, LINE), (0.0, ink)] {
                c.limb(a, 1.5 * k + grow, b, 1.2 * k + grow, |_, _| ink);
                c.limb(b, 1.2 * k + grow, e, 0.6 + grow, |_, _| ink);
                c.limb(f, 1.0 * k + grow, g, 0.6 + grow, |_, _| ink);
            }
        }
        // Skull, snout and jaw: first all outlines, then the skin.
        let parts = [
            (at(7.0, -3.4), 3.0, at(18.0, -4.0 - jaw), 1.9, PAPER),
            (at(1.0, 0.4), 6.4, at(9.0, 1.0), 5.6, BACK[1]),
            (at(9.0, 0.6), 4.7, at(20.0, 0.8), 3.3, BACK[1]),
            (at(19.0, 2.2), 2.6, at(21.5, 2.6), 2.4, BACK[2]),
            (at(6.0, 5.4), 2.2, at(12.0, 5.0), 2.0, BACK[2]),
        ];
        if jaw > 1.0 {
            c.shape(&[at(8.0, -1.0), at(21.0, -1.5), at(18.0, -4.0 - jaw), at(7.0, -4.0)], ink(120, 28, 40));
            c.limb(at(9.0, -3.0), 1.3 * k, at(19.0, -2.6 - jaw * 0.55), 0.9, |_, _| RED);
        }
        for (a, ra, b, rb, _) in parts {
            c.limb(a, (ra * k).max(0.8) + 1.0, b, (rb * k).max(0.8) + 1.0, |_, _| LINE);
        }
        if jaw > 1.0 {
            c.shape(&[at(9.0, -2.0), at(20.0, -2.0), at(17.0, -3.0 - jaw), at(8.0, -4.0)], ink(120, 28, 40));
            c.limb(at(9.0, -3.0), 1.2 * k, at(18.0, -2.8 - jaw * 0.55), 0.8, |_, _| RED);
        }
        for (a, ra, b, rb, col) in parts {
            c.limb(a, (ra * k).max(0.8), b, (rb * k).max(0.8), |_, _| col);
        }
        // Lip and teeth.
        c.line(at(9.0, -2.4), at(22.0, -1.2), PAPER);
        for i in 0..5 {
            let x = 11.0 + 2.4 * i as f32;
            c.line(at(x, -2.2), at(x + 0.3, -4.0), PAPER);
            if jaw > 2.0 {
                c.line(at(x - 1.5, -3.4 - jaw * (x - 7.0) / 11.0), at(x - 1.2, -1.8 - jaw * (x - 7.0) / 11.0), PAPER);
            }
        }
        // Beard, then the whiskers that never lie still.
        for i in 0..4 {
            let a = at(9.0 + 2.2 * i as f32, -5.4 - jaw * 0.3 * i as f32);
            let b = at(3.0 + 1.6 * i as f32, -12.0 - jaw * 0.3 * i as f32 + 1.5 * (time * 6.0 + i as f32).sin());
            c.limb(a, 1.6 * k, b, 0.9, |_, _| LINE);
            c.line(a, b, PAPER);
        }
        for side in [0.0f32, 1.0] {
            let mut a = at(21.0, 0.5);
            for j in 1..=14 {
                let t = j as f32 / 14.0;
                let b = at(21.0 + 12.0 * (t * 2.4).sin() - 30.0 * t * t, (side * 2.0 - 1.0) * 12.0 * t + 4.0 * t * (time * 5.0 - t * 5.0 + side * 2.0).sin());
                c.line(a, b, RED);
                a = b;
            }
        }
        // Brow and eye.
        let e = at(11.0, 3.0);
        c.disc(e, 2.3 * k, LINE);
        c.disc(e, 1.7 * k, shine(255, 226, 110));
        c.put(at(11.8, 3.0).x as i32, at(11.8, 3.0).y as i32, LINE);
        c.limb(at(7.0, 6.0), 1.0, at(14.0, 4.6), 0.8, |_, _| LINE);
        let n = at(22.0, 3.0);
        c.put(n.x as i32, n.y as i32, LINE);
    }
}

/// Koi of the great wave: white and red, some with gold.
pub fn koi(kind: i32) -> [Ink; 3] {
    [
        [PAPER, ink(232, 94, 58), ink(180, 52, 44)],
        [PAPER, ink(240, 236, 224), ink(222, 96, 62)],
        [ink(255, 226, 176), ink(242, 150, 62), ink(196, 88, 44)],
        [ink(206, 216, 226), ink(72, 84, 112), ink(214, 74, 52)],
    ][(hash(kind) * 3.99) as usize]
}

/// How it wags its tail while it climbs.
pub fn wag(time: f32, seed: i32) -> f32 {
    (time * 11.0 + hash(seed) * 6.0).sin() + 0.2 * noise1(time * 3.0 + seed as f32)
}
