//! Animals of the sea: shoals, dolphins, jellyfish, gulls and the great whale.

use egui::{vec2, Vec2};

use super::look::Look;
use super::sea::Sea;
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep, Rng};
use crate::tale::canvas::{dim, ink, mix_ink, shine, tone, Canvas, Ink};

/// Colour of something under water: the deeper, the more it takes on the colour of the sea.
pub fn sunk(c: Ink, look: &Look, depth: f32) -> Ink {
    if c[3] == crate::tale::canvas::GLOWING {
        return c;
    }
    let t = (0.26 + depth * 0.0052).min(0.88);
    let lit = [f32::from(c[0]) * look.tint[0] / 255.0, f32::from(c[1]) * look.tint[1] / 255.0, f32::from(c[2]) * look.tint[2] / 255.0];
    mix_ink(tone(lit), tone(look.sea[if depth < 40.0 { 2 } else { 1 }]), t)
}

/// Kinds of small fish: light, body, fin; length in pixels.
pub const FISH: [([Ink; 3], f32); 6] = [
    ([ink(255, 224, 190), ink(255, 150, 84), ink(220, 96, 66)], 7.0),
    ([ink(236, 248, 252), ink(120, 190, 220), ink(70, 130, 180)], 6.0),
    ([ink(255, 246, 180), ink(255, 206, 74), ink(214, 140, 44)], 6.0),
    ([ink(255, 214, 232), ink(236, 108, 156), ink(168, 60, 120)], 7.0),
    ([ink(210, 255, 220), ink(92, 206, 140), ink(46, 138, 110)], 6.0),
    ([ink(226, 216, 255), ink(140, 116, 220), ink(88, 70, 168)], 8.0),
];

/// Side view of a fish of any size. `bend` moves the tail, `open` the mouth.
#[allow(clippy::too_many_arguments)]
pub fn draw_fish(c: &mut Canvas, p: Vec2, dir: Vec2, len: f32, tall: f32, col: [Ink; 3], bend: f32, open: f32) {
    let d = if dir.length_sq() > 0.01 { dir.normalized() } else { vec2(1.0, 0.0) };
    let n = vec2(-d.y, d.x) * if d.x >= 0.0 { 1.0 } else { -1.0 };
    if len < 5.0 {
        c.line(p - d * len * 0.5, p + d * len * 0.5, col[1]);
        return;
    }
    // Tail, fins, then the body on top.
    let root = p - d * len * 0.40;
    let tail = root - d * len * 0.26 + n * bend * len * 0.14;
    c.shape(&[root, tail - n * tall * 0.62, tail + d * len * 0.07, tail + n * tall * 0.62], col[2]);
    c.shape(&[p - n * tall * 0.4 + d * len * 0.12, p - n * tall * 0.86 - d * len * 0.12, p - n * tall * 0.3 - d * len * 0.22], col[2]);
    let n1 = len.ceil() as i32 * 2;
    for i in 0..=n1 {
        let t = i as f32 / n1 as f32;
        let x = 0.5 - t;
        let half = tall * 0.5 * (1.0 - (2.0 * t - 0.72).powi(2) / if t < 0.36 { 0.52 } else { 1.66 }).max(0.0).sqrt();
        let sway = n * bend * len * 0.05 * smoothstep(0.4, 1.0, t);
        let q = p + d * (x * len * 0.92) + sway;
        c.walk(q - n * half, q + n * half, |c, x, y| {
            let v = (vec2(x as f32 + 0.5, y as f32 + 0.5) - q).dot(n) / half.max(0.5);
            c.put(x, y, if v > 0.32 { col[0] } else if v < -0.55 { col[2] } else { col[1] });
        });
    }
    let eye = p + d * len * 0.30 - n * tall * 0.10;
    c.put(eye.x as i32, eye.y as i32, ink(20, 20, 32));
    if len > 14.0 {
        c.put(eye.x as i32, eye.y as i32 - 1, ink(255, 255, 255));
        c.put(eye.x as i32 + 1, eye.y as i32, ink(20, 20, 32));
    }
    if open > 0.1 {
        let m = p + d * len * 0.46;
        c.shape(&[m - d * len * 0.12, m + d * len * 0.05 - n * tall * 0.24 * open, m + d * len * 0.05 + n * tall * 0.24 * open], ink(52, 22, 40));
    }
}

#[derive(Debug, Clone)]
struct Swimmer {
    p: Vec2,
    v: Vec2,
    phase: f32,
}

/// A shoal that keeps together, wanders and darts away from loud beats.
#[derive(Debug, Clone)]
pub struct Shoal {
    fish: Vec<Swimmer>,
    kind: usize,
    pub goal: Vec2,
    size: f32,
    time: f32,
    pub leaving: bool,
}

impl Shoal {
    pub fn new(rng: &mut Rng, count: usize, at: Vec2) -> Self {
        let kind = rng.below(FISH.len());
        Self {
            fish: (0..count)
                .map(|_| Swimmer { p: at + vec2(rng.normal() * 16.0, rng.normal() * 8.0), v: vec2(rng.signed() * 10.0, 0.0), phase: rng.range(0.0, 9.0) })
                .collect(),
            kind,
            goal: at,
            size: rng.range(0.85, 1.35),
            time: rng.range(0.0, 50.0),
            leaving: false,
        }
    }

    pub fn gone(&self) -> bool {
        self.leaving && self.fish.iter().all(|f| f.p.x < -20.0)
    }

    pub fn center(&self) -> Vec2 {
        self.fish.iter().fold(Vec2::ZERO, |a, f| a + f.p) / self.fish.len().max(1) as f32
    }

    pub fn step(&mut self, dt: f32, rng: &mut Rng, sea: &Sea, a: &BarAudio, drift: f32, h: f32) {
        self.time += dt;
        let t = self.time;
        let mid = self.center();
        let goal = if self.leaving { vec2(-80.0, self.goal.y) } else { self.goal + vec2(46.0 * noise1(t * 0.13), 16.0 * noise1(t * 0.17 + 30.0)) };
        let scare = a.kick && a.bass > 0.4;
        for i in 0..self.fish.len() {
            let (p, v) = (self.fish[i].p, self.fish[i].v);
            let mut f = (goal - p) * 0.55 + (mid - p) * 0.25;
            for (j, o) in self.fish.iter().enumerate() {
                let d = p - o.p;
                let l = d.length_sq();
                if i != j && l < 90.0 {
                    f += d * (9.0 / (l + 2.0)) * 5.0 + (o.v - v) * 0.10;
                }
            }
            f += vec2(noise1(t * 0.9 + i as f32 * 5.3), 0.6 * noise1(t * 0.8 + i as f32 * 7.1 + 20.0)) * 22.0;
            let top = sea.y(p.x) + 7.0;
            if p.y < top {
                f.y += (top - p.y) * 9.0;
            }
            if p.y > h - 5.0 {
                f.y -= (p.y - h + 5.0) * 9.0;
            }
            let s = &mut self.fish[i];
            if scare {
                s.v += (p - mid).normalized() * rng.range(8.0, 26.0) + vec2(rng.signed() * 10.0, 0.0);
            }
            s.v += f * dt;
            s.v.y *= (-dt).exp();
            let speed = s.v.length();
            let most = 34.0 + 30.0 * a.loud;
            if speed > most {
                s.v *= lerp(1.0, most / speed, (6.0 * dt).min(1.0));
            }
            s.p += (s.v - vec2(drift, 0.0)) * dt;
            s.phase += dt * (6.0 + speed * 0.35);
        }
    }

    pub fn draw(&self, c: &mut Canvas, sea: &Sea, look: &Look) {
        let (col, len) = FISH[self.kind];
        for f in &self.fish {
            if f.p.x < -12.0 || f.p.x > c.w as f32 + 12.0 {
                continue;
            }
            let depth = f.p.y - sea.y(f.p.x);
            let col = col.map(|i| sunk(i, look, depth.max(0.0)));
            let d = vec2(f.v.x, f.v.y * 0.5);
            draw_fish(c, f.p, d, len * self.size, len * self.size * 0.55, col, f.phase.sin(), 0.0);
        }
    }
}

/// Something heavy and smooth that jumps out of the water in an arc.
#[derive(Debug, Clone)]
pub struct Dolphin {
    pub p: Vec2,
    pub v: Vec2,
    pub dir: f32,
    phase: f32,
    wet: bool,
    pub splash: Option<(Vec2, f32)>,
    /// Column it accompanies.
    pub beside: f32,
    pub leaving: bool,
    pub color: [Ink; 3],
}

impl Dolphin {
    pub fn new(p: Vec2, beside: f32) -> Self {
        Self { p, v: Vec2::ZERO, dir: 1.0, phase: hash(p.x as i32) * 6.0, wet: true, splash: None, beside, leaving: false, color: [ink(214, 232, 240), ink(104, 144, 178), ink(58, 90, 132)] }
    }

    pub fn is_wet(&self) -> bool {
        self.wet
    }

    pub fn leap(&mut self, force: f32) {
        if self.wet {
            self.v.y = -force;
            self.v.x += 16.0 * self.dir;
        }
    }

    pub fn step(&mut self, dt: f32, sea: &Sea, time: f32) {
        self.splash = None;
        let y = sea.y(self.p.x);
        let wet = self.p.y > y;
        if wet != self.wet {
            self.splash = Some((vec2(self.p.x, y), self.v.y.abs()));
            self.wet = wet;
        }
        self.phase += dt * 7.0;
        if wet {
            let goal = if self.leaving { 900.0 } else { self.beside + 26.0 * noise1(time * 0.23 + self.beside) };
            self.v.x += ((goal - self.p.x).clamp(-40.0, 40.0) * 1.2 - self.v.x * 1.3) * dt;
            let deep = y + 15.0 + 7.0 * noise1(time * 0.4 + self.beside * 0.1);
            self.v.y += ((deep - self.p.y) * 7.0 - self.v.y * 1.9) * dt;
        } else {
            self.v.y += 190.0 * dt;
        }
        self.p += self.v * dt;
    }

    pub fn draw(&self, c: &mut Canvas, sea: &Sea, look: &Look) {
        let d = vec2((26.0 + self.v.x.abs() * 0.3) * self.dir, self.v.y * if self.wet { 0.35 } else { 0.75 }).normalized();
        let n = vec2(-d.y, d.x) * self.dir;
        let col = self.color;
        let shade = |i: Ink, y: f32, x: f32| {
            let depth = y - sea.y(x);
            if depth > 0.0 { sunk(i, look, depth + 14.0) } else { tone([f32::from(i[0]) / 255.0 * look.tint[0], f32::from(i[1]) / 255.0 * look.tint[1], f32::from(i[2]) / 255.0 * look.tint[2]]) }
        };
        let flex = self.phase.sin() * if self.wet { 1.6 } else { 0.4 } - if self.wet { 0.0 } else { self.v.y * 0.012 };
        // Spine from the nose to the tail with a thickness for every place.
        let body = [(11.5, 0.6), (9.2, 1.0), (7.6, 2.0), (4.5, 3.1), (0.5, 3.4), (-4.0, 2.7), (-8.0, 1.6), (-11.0, 0.9)];
        let at = |x: f32, r: f32| self.p + d * x + n * (flex * (x / 11.0).powi(2) * if x < 0.0 { 1.4 } else { 0.5 }) + n * r;
        let tail = at(-12.0, 0.0);
        let mut put = |p: Vec2, q: Vec2, r: f32, s: f32, i: Ink| c.limb(p, r, q, s, |t, _| shade(i, p.y + (q.y - p.y) * t, p.x));
        put(tail, tail - d * 3.4 - n * 2.6, 1.0, 0.5, col[2]);
        put(tail, tail - d * 3.4 + n * 2.2, 1.0, 0.5, col[2]);
        put(at(1.0, -2.6), at(-3.2, -6.2), 1.5, 0.4, col[2]);
        for w in body.windows(2) {
            let (a, b) = (at(w[0].0, 0.0), at(w[1].0, 0.0));
            c.limb(a, w[0].1, b, w[1].1, |t, side| {
                let side = side * self.dir;
                let y = a.y + (b.y - a.y) * t;
                shade(if side < -0.25 { col[0] } else if side > 0.35 { col[2] } else { col[1] }, y, a.x)
            });
        }
        let mut put = |p: Vec2, q: Vec2, r: f32, s: f32, i: Ink| c.limb(p, r, q, s, |t, _| shade(i, p.y + (q.y - p.y) * t, p.x));
        put(at(3.4, 2.0), at(0.6, 5.8), 1.1, 0.5, col[2]);
        let eye = at(7.0, -0.6);
        c.put(eye.x as i32, eye.y as i32, ink(18, 20, 34));
    }
}

#[derive(Debug, Clone)]
pub struct Gull {
    pub p: Vec2,
    pub v: Vec2,
    pub flap: f32,
    pub goal: Vec2,
    pub leaving: bool,
    seed: f32,
}

impl Gull {
    pub fn new(p: Vec2, seed: f32) -> Self {
        Self { p, v: vec2(8.0, 0.0), flap: seed * 9.0, goal: p, leaving: false, seed }
    }

    pub fn step(&mut self, dt: f32, time: f32, a: &BarAudio) {
        let s = self.seed * 40.0;
        let goal = if self.leaving { vec2(-60.0, -30.0) } else { self.goal + vec2(44.0 * noise1(time * 0.21 + s), 17.0 * noise1(time * 0.27 + s + 9.0)) };
        self.v += ((goal - self.p) * 0.7 - self.v * 0.8) * dt;
        let climb = (-self.v.y * 0.05).clamp(0.0, 1.0);
        self.flap += dt * (3.0 + 9.0 * climb + 7.0 * a.pulse * (0.5 + self.seed));
        self.p += self.v * dt;
    }

    pub fn draw(&self, c: &mut Canvas, tint: [f32; 3], size: f32) {
        let k = |i: Ink| tone(std::array::from_fn(|j| f32::from(i[j]) / 255.0 * tint[j]));
        let (white, grey, dark) = (k(ink(250, 250, 250)), k(ink(176, 190, 206)), k(ink(70, 76, 96)));
        let f = self.flap.sin();
        let dir = if self.v.x >= 0.0 { 1.0 } else { -1.0 };
        let p = self.p;
        for side in [-1.0f32, 1.0] {
            let elbow = p + vec2(side * 3.4 * size - dir * 0.6, -2.6 * f * size);
            let tip = elbow + vec2(side * 3.8 * size - dir * 1.6, (1.0 - 1.6 * (self.flap - 0.7).sin()) * 1.6 * size);
            c.line(p, elbow, if side > 0.0 { white } else { grey });
            c.line(elbow, tip, grey);
            c.put(tip.x as i32, tip.y as i32, dark);
        }
        c.line(p - vec2(2.0 * dir, 0.0), p + vec2(2.0 * dir, 0.0), white);
        c.put((p.x + 3.0 * dir) as i32, p.y as i32, k(ink(255, 180, 80)));
    }
}

/// Bell and tentacles; opens and closes with its own voice of the spectrum.
#[derive(Debug, Clone)]
pub struct Jelly {
    pub p: Vec2,
    pub v: Vec2,
    pub r: f32,
    pub color: Ink,
    pub voice: usize,
    squeeze: f32,
    light: f32,
    threads: Vec<crate::tale::cloth::Chain>,
    time: f32,
    pub goal_y: f32,
    /// Leaves the water and swims on through the air.
    pub free: bool,
}

impl Jelly {
    pub fn new(rng: &mut Rng, p: Vec2, r: f32) -> Self {
        let hues = [shine(96, 236, 255), shine(255, 120, 214), shine(160, 140, 255), shine(120, 255, 190), shine(255, 176, 120)];
        let n = 3 + (r / 4.0) as usize;
        Self {
            p,
            v: Vec2::ZERO,
            r,
            color: hues[rng.below(hues.len())],
            voice: rng.below(32),
            squeeze: 0.0,
            light: 0.0,
            threads: (0..n).map(|_| crate::tale::cloth::Chain::new(8, r * rng.range(0.18, 0.34), p, vec2(0.0, 1.0))).collect(),
            time: rng.range(0.0, 60.0),
            goal_y: p.y,
            free: false,
        }
    }

    pub fn step(&mut self, dt: f32, a: &BarAudio, sea: &Sea, drift: f32) {
        self.time += dt;
        let voice = a.bands[self.voice];
        let tau = if voice > self.light { 0.05 } else { 0.4 };
        ease(&mut self.light, voice, tau, dt);
        let was = self.squeeze;
        let beat = if a.beat { 1.0 } else { 0.0 };
        self.squeeze = (self.squeeze * (-dt / 0.35).exp()).max(beat * (0.5 + 0.5 * voice));
        if self.squeeze > was + 0.2 {
            // Water pressed out of the bell pushes the animal up.
            self.v.y -= (12.0 + 10.0 * voice) * ((self.p.y - self.goal_y) * 0.06 + 0.8).clamp(0.1, 1.8);
        }
        self.v.y += (5.0 - self.v.y * 1.2) * dt;
        self.v.x += (7.0 * noise1(self.time * 0.2) - self.v.x) * 0.6 * dt;
        let top = sea.y(self.p.x) + self.r + 3.0;
        if self.p.y < top && !self.free {
            self.v.y += (top - self.p.y) * 8.0 * dt;
        }
        self.p += (self.v - vec2(drift, 0.0)) * dt;
        let n = self.threads.len();
        let wide = self.r * (0.78 - 0.22 * self.squeeze);
        for (i, th) in self.threads.iter_mut().enumerate() {
            let x = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let pull = crate::tale::cloth::Pull { gravity: 26.0, drag: 4.5, wind: vec2(16.0 * noise1(self.time * 0.8 + i as f32 * 2.0), 0.0), ..Default::default() };
            th.step(dt, self.p + vec2(x * wide, self.r * 0.24), &pull, self.time);
        }
    }

    pub fn draw(&self, c: &mut Canvas, look: &Look) {
        if self.p.x < -40.0 || self.p.x > c.w as f32 + 40.0 {
            return;
        }
        let glow = 0.35 + 0.75 * self.light;
        let deep = tone(look.sea[1]);
        let body = mix_ink(deep, self.color, 0.55 + 0.35 * self.light);
        let rim = mix_ink(self.color, shine(255, 255, 255), 0.45);
        c.glow(self.p, self.r * 3.0, self.color, 0.36 * glow);
        for th in &self.threads {
            for (i, w) in th.p.windows(2).enumerate() {
                let k = 0.62 - 0.07 * i as f32;
                c.walk(w[0], w[1], |c, x, y| c.mix(x, y, self.color, k * glow.min(1.0)));
            }
        }
        let (rx, ry) = (self.r * (1.0 - 0.20 * self.squeeze), self.r * (0.78 + 0.22 * self.squeeze));
        c.oval(self.p, rx, ry, |u, v| {
            if v > 0.30 + 0.10 * (u * 9.0).cos() {
                return None;
            }
            let edge = u * u + v * v;
            Some(if edge > 0.78 || v > 0.14 { rim } else if (u * 0.9).abs() < 0.22 + 0.12 * v && v > -0.55 { mix_ink(rim, body, 0.35) } else { body })
        });
        c.add(self.p.x as i32 - (rx * 0.4) as i32, self.p.y as i32 - (ry * 0.5) as i32, shine(255, 255, 255), 0.8);
    }
}

/// The great whale: a spine of circles; the whole animal bends along its path.
#[derive(Debug, Clone)]
pub struct Whale {
    /// Path of the nose, newest first; the body follows it.
    path: Vec<Vec2>,
    pub p: Vec2,
    pub v: Vec2,
    pub size: f32,
    pub color: [Ink; 3],
    /// Points of light on its skin.
    pub stars: f32,
    pub jaw: f32,
    /// Which side its back is on: -1 when it swims to the right, 1 to the left.
    pub back: f32,
    time: f32,
}

impl Whale {
    pub fn new(p: Vec2, v: Vec2, size: f32) -> Self {
        let back = v.normalized() * -1.0;
        Self {
            path: (0..160).map(|i| p + back * i as f32).collect(),
            p,
            v,
            size,
            color: [ink(150, 178, 204), ink(66, 92, 136), ink(38, 54, 94)],
            stars: 0.0,
            jaw: 0.0,
            back: if v.x >= 0.0 { -1.0 } else { 1.0 },
            time: 0.0,
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        self.p += self.v * dt;
        while (self.p - self.path[0]).length() >= 1.0 {
            let next = self.path[0] + (self.p - self.path[0]).normalized();
            self.path.insert(0, next);
            self.path.truncate(190);
        }
    }

    /// Puts the whole body on an arc: nose at `p`, looking along `angle`, bent by `bend` over its length.
    pub fn pose(&mut self, p: Vec2, angle: f32, bend: f32) {
        self.p = p;
        let n = self.length();
        self.path.clear();
        let (mut q, mut a) = (p, angle);
        for _ in 0..190 {
            self.path.push(q);
            q -= vec2(a.cos(), a.sin());
            a -= bend / n;
        }
    }

    /// The beat of the tail without moving on.
    pub fn idle(&mut self, dt: f32) {
        self.time += dt;
    }

    pub fn length(&self) -> f32 {
        150.0 * self.size
    }

    /// Point of the body `t` (0 = nose, 1 = tail) and the direction it faces.
    pub fn spine(&self, t: f32) -> (Vec2, Vec2) {
        let i = ((t * self.length()) as usize).min(self.path.len() - 6);
        let p = self.path[i];
        let d = (self.path[i.saturating_sub(4)] - self.path[i + 5]).normalized();
        let beat = (self.time * 2.4 - t * 3.0).sin() * 5.0 * self.size * smoothstep(0.45, 1.0, t);
        (p + vec2(-d.y, d.x) * beat, d)
    }

    pub fn draw(&self, c: &mut Canvas, paint: &mut dyn FnMut(Ink, i32, i32) -> Option<Ink>) {
        let k = self.size;
        let thick = |t: f32| {
            let a = smoothstep(-0.02, 0.24, t).powf(0.8);
            let b = 1.0 - smoothstep(0.34, 0.97, t);
            (a * b * 25.0 + 2.6 * (1.0 - t)).max(1.6) * k
        };
        let (tail, td) = self.spine(0.985);
        let tn = vec2(-td.y, td.x);
        let mut blob = |c: &mut Canvas, a: Vec2, ra: f32, b: Vec2, rb: f32, col: Ink| {
            let r = ra.max(rb) + 1.0;
            for y in (a.y.min(b.y) - r) as i32..=(a.y.max(b.y) + r) as i32 {
                for x in (a.x.min(b.x) - r) as i32..=(a.x.max(b.x) + r) as i32 {
                    if x < 0 || y < 0 || x >= c.w || y >= c.h {
                        continue;
                    }
                    let q = vec2(x as f32 + 0.5, y as f32 + 0.5) - a;
                    let d = b - a;
                    let t = (q.dot(d) / d.length_sq().max(0.01)).clamp(0.0, 1.0);
                    if (q - d * t).length() < ra + (rb - ra) * t {
                        if let Some(i) = paint(col, x, y) {
                            c.put(x, y, i);
                        }
                    }
                }
            }
        };
        // Flukes.
        for s in [-1.0f32, 1.0] {
            let flat = 0.55 + 0.45 * (self.time * 2.4).cos().abs();
            blob(c, tail, 3.2 * k, tail - td * 13.0 * k + tn * s * 17.0 * k * flat, 1.4 * k, self.color[2]);
        }
        let up = self.back;
        let steps = (self.length() * 0.9) as i32;
        for i in (0..=steps).rev() {
            let t = i as f32 / steps as f32;
            let (p, d) = self.spine(t);
            let n = vec2(-d.y, d.x) * up;
            let r = thick(t);
            let open = self.jaw * (1.0 - smoothstep(0.0, 0.26, t)) * 9.0 * k;
            let rows = (2.0 * r).ceil() as i32 * 2;
            for j in 0..=rows {
                // From the back (-1) to the belly (1).
                let v = j as f32 / rows as f32 * 2.0 - 1.0;
                let drop = if v > 0.25 { open } else { 0.0 };
                if open > 1.5 && (0.10..0.25).contains(&v) {
                    continue;
                }
                let q = p - n * (v * r + drop);
                let (x, y) = (q.x.floor() as i32, q.y.floor() as i32);
                let groove = v > 0.30 && t < 0.46 && ((v * r / k * 0.8) as i32) % 2 == 0;
                let mottle = hash((t * 60.0) as i32 * 31 + (v * 9.0) as i32);
                let col = if v > 0.22 + 0.06 * (t * 30.0).sin() {
                    if groove { self.color[1] } else { self.color[0] }
                } else if v < -0.62 || mottle > 0.90 {
                    self.color[1]
                } else if mottle < 0.10 && t > 0.1 {
                    dim(self.color[1], 1.15)
                } else if v < -0.1 {
                    self.color[1]
                } else {
                    self.color[2]
                };
                if let Some(i) = paint(col, x, y) {
                    c.put(x, y, i);
                }
            }
        }
        // Eye, mouth line and flipper.
        let (e, d) = self.spine(0.17);
        let n = vec2(-d.y, d.x) * up;
        let eye = e - n * (thick(0.17) * 0.12);
        if self.jaw < 0.2 {
            let (a, _) = self.spine(0.02);
            let mut last = a;
            for i in 1..9 {
                let (q, _) = self.spine(0.02 + 0.017 * i as f32);
                let q = q - n * (thick(0.02 + 0.017 * i as f32) * 0.24);
                c.walk(last, q, |c, x, y| {
                    if let Some(i) = paint(ink(24, 34, 64), x, y) {
                        c.put(x, y, i);
                    }
                });
                last = q;
            }
        }
        for (dx, dy, col) in [(0, 0, ink(16, 18, 34)), (1, 0, ink(16, 18, 34)), (0, -1, ink(238, 246, 255))] {
            if let Some(i) = paint(col, eye.x as i32 + dx, eye.y as i32 + dy) {
                c.put(eye.x as i32 + dx, eye.y as i32 + dy, i);
            }
        }
        let (f, fd) = self.spine(0.30);
        let fnn = vec2(-fd.y, fd.x) * up;
        let swing = 0.5 + 0.35 * (self.time * 1.8).sin();
        let root = f - fnn * thick(0.30) * 0.45;
        c.limb(root, 5.0 * k, root - fd * 20.0 * k * swing - fnn * 21.0 * k, 1.6 * k, |_, s| if s > 0.3 { self.color[2] } else { self.color[1] });
        if self.stars > 0.02 {
            for i in 0..70 {
                let (t, v) = (0.04 + 0.85 * hash(i * 5 + 1), hash(i * 5 + 2) * 1.5 - 1.0);
                let (p, d) = self.spine(t);
                let q = p - vec2(-d.y, d.x) * up * (v * thick(t) * 0.9);
                let blink = 0.55 + 0.45 * noise1(self.time * 2.0 + i as f32 * 7.0);
                c.add(q.x as i32, q.y as i32, shine(150, 240, 255), self.stars * blink);
                if i % 6 == 0 {
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        c.add(q.x as i32 + dx, q.y as i32 + dy, shine(120, 220, 255), self.stars * blink * 0.4);
                    }
                }
            }
        }
    }
}
