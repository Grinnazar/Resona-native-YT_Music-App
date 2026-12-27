//! Small things that fly, float and glow: spray, foam, smoke, sparks, coins, notes, snow.

use egui::{vec2, Vec2};

use super::sea::Sea;
use crate::progress_bar::scene::rng::{hash, noise1, Rng};
use crate::tale::canvas::{grain, ink, mix_ink, shine, Canvas, Ink};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Water in the air: falls back and makes a tiny dent.
    Drop,
    /// Foam that floats on the surface.
    Foam,
    /// Glowing: sparks of fire or magic. Sparks fall, motes hover.
    Spark,
    Mote,
    Smoke,
    Bubble,
    Splinter,
    Coin,
    Note,
    Snow,
    Confetti,
    Petal,
}

#[derive(Debug, Clone, Copy)]
pub struct Bit {
    pub kind: Kind,
    pub p: Vec2,
    pub v: Vec2,
    pub age: f32,
    pub life: f32,
    pub size: f32,
    pub color: Ink,
    pub seed: f32,
}

#[derive(Default)]
pub struct Bits {
    pub list: Vec<Bit>,
}

const MOST: usize = 1400;

impl Bits {
    pub fn add(&mut self, kind: Kind, p: Vec2, v: Vec2, life: f32, size: f32, color: Ink) {
        if self.list.len() < MOST {
            let seed = hash(self.list.len() as i32 * 7 + (p.x * 13.0) as i32 + (v.y * 31.0) as i32);
            self.list.push(Bit { kind, p, v, age: 0.0, life, size, color, seed });
        }
    }

    /// Water thrown up from the surface.
    pub fn splash(&mut self, rng: &mut Rng, at: Vec2, wide: f32, force: f32, count: usize, color: Ink) {
        for _ in 0..count {
            let off = rng.signed();
            let up = rng.unit().powf(0.6) * force * (1.15 - 0.6 * off.abs());
            self.add(Kind::Drop, at + vec2(off * wide, 0.0), vec2(off * force * 0.42 + rng.signed() * 9.0, -up), 3.0, if rng.chance(0.3) { 2.0 } else { 1.0 }, color);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn burst(&mut self, rng: &mut Rng, kind: Kind, at: Vec2, force: f32, count: usize, life: f32, color: impl Fn(f32) -> Ink) {
        for _ in 0..count {
            let a = rng.range(0.0, std::f32::consts::TAU);
            let v = rng.unit().sqrt() * force;
            let c = color(rng.unit());
            self.add(kind, at, vec2(a.cos(), a.sin()) * v, life * rng.range(0.5, 1.2), 1.0, c);
        }
    }

    pub fn step(&mut self, dt: f32, sea: &Sea, wind: f32, speed: f32, time: f32) {
        let (w, h) = (sea.surface.len() as f32, sea.line * 2.5);
        for b in &mut self.list {
            b.age += dt;
            let s = b.seed * 60.0;
            match b.kind {
                Kind::Drop => {
                    b.v.y += 260.0 * dt;
                    b.v.x -= (speed * 0.4 + wind * 0.1) * dt;
                    if b.v.y > 0.0 && b.p.y > sea.y(b.p.x) {
                        b.life = 0.0;
                    }
                }
                Kind::Foam => {
                    b.p.x -= speed * dt;
                    b.p.y = sea.y(b.p.x);
                    b.v = Vec2::ZERO;
                }
                Kind::Spark => {
                    b.v.y += 90.0 * dt;
                    b.v *= (-1.2 * dt).exp();
                }
                Kind::Mote => {
                    let want = vec2(8.0 * noise1(time * 0.6 + s), 8.0 * noise1(time * 0.5 + s + 40.0));
                    b.v += (want - b.v) * (1.4 * dt);
                }
                Kind::Smoke => {
                    b.v += (vec2(-wind * 0.22 - speed * 0.3, -9.0) - b.v) * (1.5 * dt);
                    b.size += 7.0 * dt * (1.0 - b.age / b.life).max(0.0);
                }
                Kind::Bubble => {
                    b.v.y += (-26.0 - b.v.y) * (2.0 * dt);
                    b.v.x += (6.0 * noise1(time * 2.0 + s) - speed * 0.6 - b.v.x) * (3.0 * dt);
                    if b.p.y < sea.y(b.p.x) + 1.0 {
                        b.life = 0.0;
                    }
                }
                Kind::Splinter => {
                    b.v.y += 210.0 * dt;
                    let y = sea.y(b.p.x);
                    if b.p.y > y {
                        // Wood floats.
                        b.v.y += (y - b.p.y) * 60.0 * dt - b.v.y * 6.0 * dt;
                        b.v.x += (-speed - b.v.x) * 3.0 * dt;
                        b.v.y -= 210.0 * dt;
                    }
                }
                Kind::Coin => {
                    b.v.y += 200.0 * dt;
                }
                Kind::Note => {
                    b.v += (vec2(-6.0 + 10.0 * (time * 3.0 + s).sin(), -15.0) - b.v) * (2.0 * dt);
                }
                Kind::Snow | Kind::Confetti | Kind::Petal => {
                    let fall = if b.kind == Kind::Snow { 17.0 } else { 24.0 };
                    let want = vec2(-wind * 0.4 - speed * 0.5 + 14.0 * noise1(time * 1.3 + s), fall + 9.0 * noise1(time * 1.7 + s + 9.0));
                    b.v += (want - b.v) * (1.8 * dt);
                    if b.p.y > sea.y(b.p.x) {
                        b.life = b.life.min(b.age + 0.2);
                    }
                }
            }
            b.p += b.v * dt;
        }
        self.list.retain(|b| b.age < b.life && b.p.x > -60.0 && b.p.x < w + 90.0 && b.p.y > -90.0 && b.p.y < h);
    }

    pub fn draw(&self, c: &mut Canvas, sea: &Sea, tint: [f32; 3], time: f32) {
        let lit = |i: Ink| -> Ink { std::array::from_fn(|k| if k == 3 { 255 } else { (f32::from(i[k]) * tint[k]).min(255.0) as u8 }) };
        for b in &self.list {
            let (x, y) = (b.p.x.floor() as i32, b.p.y.floor() as i32);
            let left = 1.0 - b.age / b.life;
            match b.kind {
                Kind::Drop => {
                    let col = lit(b.color);
                    c.put(x, y, col);
                    if b.size > 1.5 {
                        c.put(x + 1, y, col);
                        c.put(x, y - 1, col);
                    }
                }
                Kind::Foam => {
                    let n = (b.size * left).ceil() as i32;
                    for i in 0..n {
                        let px = x + i;
                        c.put(px, sea.y(px as f32) as i32, lit(b.color));
                    }
                }
                Kind::Spark => {
                    let a = left.min(1.0);
                    let hot = mix_ink(b.color, shine(255, 255, 255), ((left - 0.72) * 2.6).max(0.0));
                    c.mix(x, y, hot, (0.35 + a).min(1.0));
                    if b.size > 1.5 && left > 0.35 {
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            c.mix(x + dx, y + dy, b.color, 0.75 * (left - 0.35));
                        }
                    }
                    let back = b.p - b.v * 0.03;
                    c.mix(back.x as i32, back.y as i32, b.color, 0.7 * a);
                    let back = b.p - b.v * 0.06;
                    c.mix(back.x as i32, back.y as i32, b.color, 0.35 * a);
                }
                Kind::Mote => {
                    let a = (left * 3.0).min(1.0) * (b.age * 3.0).min(1.0) * (0.65 + 0.35 * noise1(time * 4.0 + b.seed * 90.0));
                    c.add(x, y, b.color, a);
                    if b.size > 1.0 {
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            c.add(x + dx, y + dy, b.color, a * 0.4);
                        }
                    }
                }
                Kind::Smoke => {
                    let r = b.size.max(1.0);
                    // Solid while it is young, then it crumbles from the edge and the middle.
                    let gone = (1.0 - left).powf(1.3);
                    let (light, dark) = (mix_ink(b.color, ink(255, 240, 220), 0.22), mix_ink(b.color, ink(26, 24, 38), 0.42));
                    let n = r.ceil() as i32;
                    let (sx, sy) = ((b.seed * 200.0) as i32, (b.seed * 71.0) as i32);
                    for dy in -n..=n {
                        for dx in -n..=n {
                            let (u, v) = (dx as f32 / r, dy as f32 / r);
                            let d = u * u + v * v;
                            if d > 1.0 {
                                continue;
                            }
                            let g = grain(dx * 5 + sx, dy * 5 + sy);
                            if g < gone * 0.95 - 0.10 + 0.30 * d * d {
                                continue;
                            }
                            let l = u * 0.5 - v * 0.8 + (g - 0.5) * 0.9;
                            let i = if l > 0.42 { light } else if l > -0.18 { b.color } else { dark };
                            c.mix(x + dx, y + dy, lit(i), 0.94);
                        }
                    }
                }
                Kind::Bubble => {
                    if b.size < 1.5 {
                        c.add(x, y, ink(170, 220, 230), 0.5);
                    } else {
                        let r = b.size as i32;
                        for (dx, dy) in [(r, 0), (-r, 0), (0, r), (0, -r), (r - 1, r - 1), (1 - r, r - 1), (1 - r, 1 - r), (r - 1, 1 - r)] {
                            c.add(x + dx, y + dy, ink(150, 210, 225), 0.45);
                        }
                        c.add(x + r / 2, y - r / 2, ink(255, 255, 255), 0.6);
                    }
                }
                Kind::Splinter => {
                    let a = b.seed * 6.0 + b.age * 9.0 * (b.seed - 0.5);
                    let d = vec2(a.cos(), a.sin()) * b.size;
                    c.line(b.p - d, b.p + d, lit(b.color));
                }
                Kind::Coin => draw_coin(c, x, y, b.age * 9.0 + b.seed * 6.0),
                Kind::Note => {
                    let a = (left * 2.0).min(1.0);
                    let col = b.color;
                    let mut dot = |dx: i32, dy: i32| c.mix(x + dx, y + dy, col, a);
                    for dy in -5..1 {
                        dot(1, dy);
                    }
                    for (dx, dy) in [(0, 0), (-1, 0), (0, 1), (-1, 1), (2, -5), (3, -4)] {
                        dot(dx, dy);
                    }
                    if b.seed > 0.5 {
                        for (dx, dy) in [(4, -4), (4, -3), (4, -2), (4, -1), (3, -1), (3, 0), (4, 0), (2, -4)] {
                            dot(dx, dy);
                        }
                    }
                }
                Kind::Snow => {
                    c.add(x, y, ink(225, 240, 250), 0.75 * left.min(0.4) * 2.5);
                    if b.size > 1.5 {
                        c.add(x + 1, y, ink(225, 240, 250), 0.5);
                    }
                }
                Kind::Confetti => {
                    let flat = (b.age * 7.0 + b.seed * 9.0).sin();
                    c.put(x, y, lit(if flat > 0.0 { b.color } else { mix_ink(b.color, ink(0, 0, 0), 0.35) }));
                    if flat.abs() > 0.5 {
                        c.put(x + 1, y, lit(b.color));
                    }
                }
                Kind::Petal => {
                    let turn = (b.age * 3.0 + b.seed * 9.0).sin();
                    c.put(x, y, lit(b.color));
                    c.put(x + if turn > 0.0 { 1 } else { -1 }, y + i32::from(turn.abs() < 0.5), lit(mix_ink(b.color, ink(255, 255, 255), 0.3)));
                }
            }
        }
    }
}

/// The coin of the progress bar, a little bigger; it spins.
pub fn draw_coin(c: &mut Canvas, x: i32, y: i32, turn: f32) {
    let wide = [3i32, 2, 1, 2][(turn.rem_euclid(4.0)) as usize & 3];
    for dy in -3i32..=3 {
        let half = if dy.abs() == 3 { wide - 1 } else { wide };
        for dx in -half..=half {
            let edge = dx.abs() == half || dy.abs() == 3;
            let col = if dx < 0 && dy < 1 && !edge { shine(255, 246, 196) } else if edge && dx > 0 { shine(202, 128, 38) } else { shine(255, 204, 70) };
            c.put(x + dx, y + dy, col);
        }
    }
}

/// Rain or driving snow over the whole picture. `slant` is how far it drifts per pixel of fall.
pub fn draw_rain(c: &mut Canvas, sea: &Sea, amount: f32, slant: f32, time: f32, color: Ink) {
    let n = (amount * c.w as f32 * 0.62) as i32;
    let (w, h) = (c.w as f32, c.h as f32);
    for i in 0..n {
        let (a, b, d) = (hash(i * 3 + 1), hash(i * 3 + 2), hash(i * 3 + 3));
        let near = d * d;
        let speed = 270.0 + 230.0 * near;
        let fall = (b * (h + 40.0) + time * speed).rem_euclid(h + 40.0) - 20.0;
        let lap = ((b * (h + 40.0) + time * speed) / (h + 40.0)).floor();
        let x = ((a + lap * 0.377) * (w + h * slant.abs()) + fall * -slant).rem_euclid(w + 60.0) - 30.0;
        let len = 5.0 + 9.0 * near;
        let ground = sea.y(x) + 26.0 * near;
        if fall > ground {
            if fall < ground + 12.0 && near > 0.25 {
                c.mix(x as i32 - 1, ground as i32 - 1, color, 0.55);
                c.mix(x as i32 + 1, ground as i32 - 1, color, 0.55);
            }
            continue;
        }
        let k = 0.18 + 0.34 * near;
        c.walk(vec2(x, fall), vec2(x + slant * len, fall - len), |c, x, y| c.mix(x, y, color, k));
    }
}

/// Snow in three depths; the closest flakes are two pixels big.
pub fn draw_snow(c: &mut Canvas, amount: f32, wind: f32, time: f32, travel: f32) {
    let (w, h) = (c.w as f32 + 20.0, c.h as f32 + 10.0);
    for i in 0..(amount * w * 0.75) as i32 {
        let (a, b, d) = (hash(i * 3 + 1), hash(i * 3 + 2), hash(i * 3 + 3));
        let near = d * d;
        let fall = b * h + time * (13.0 + 30.0 * near);
        let sway = 6.0 * noise1(time * 0.7 + i as f32 * 3.1);
        let x = (a * w + sway - (travel + time * (7.0 + wind * 0.16)) * (0.25 + 0.9 * near)).rem_euclid(w) - 10.0;
        let y = fall.rem_euclid(h) - 5.0;
        let (x, y) = (x as i32, y as i32);
        c.mix(x, y, ink(255, 255, 255), 0.45 + 0.55 * near);
        if near > 0.55 {
            c.mix(x + 1, y, ink(255, 255, 255), 0.9);
            c.mix(x, y + 1, ink(236, 246, 255), 0.9);
            c.mix(x + 1, y + 1, ink(214, 232, 250), 0.8);
        }
    }
}
