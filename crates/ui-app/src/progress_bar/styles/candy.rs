//! 13 · Pop: a wobbling jelly bar. Gumballs use it as a trampoline, soap bubbles bump into each other
//! and pop, and a drop throws confetti.

use std::f32::consts::{PI, TAU};

use crate::progress_bar::scene::rng::{curl, ease, hsv, lerp, noise1, noise3, scale_rgb, smoothstep, Rgb, Rng};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN};

/// The jelly at rest reaches from `-HALF` to `HALF`.
const HALF: f32 = 8.0;
const NODES: usize = ROW_LEN;

struct Gum {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
    /// Flattened by an impact, springs back.
    squash: f32,
    squash_v: f32,
    roll: f32,
    rgb: Rgb,
}

struct Bubble {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
    grown: f32,
    look: f32,
    wobble: f32,
    wobble_v: f32,
    life: f32,
}

/// What is left of a bubble.
struct Pop {
    x: f32,
    y: f32,
    r: f32,
    age: f32,
}

struct Drip {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    rgb: Rgb,
}

struct Confetti {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    turn: f32,
    spin: f32,
    flip: f32,
    flip_v: f32,
    age: f32,
    life: f32,
    rgb: Rgb,
    star: bool,
}

pub struct Candy {
    /// Upper side, lower side and sideways shift of the jelly, each with its speed.
    top: Vec<[f32; 2]>,
    low: Vec<[f32; 2]>,
    shear: Vec<[f32; 2]>,
    gums: Vec<Gum>,
    bubbles: Vec<Bubble>,
    pops: Vec<Pop>,
    drips: Vec<Drip>,
    confetti: Vec<Confetti>,
    last_head: f32,
    rng: Rng,
}

const SWEETS: [Rgb; 6] = [[1.0, 0.30, 0.56], [1.0, 0.62, 0.26], [1.0, 0.86, 0.30], [0.36, 0.90, 0.62], [0.32, 0.72, 1.0], [0.72, 0.48, 1.0]];

impl Candy {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let mut rng = Rng::new(seed, 131);
        let shift = rng.below(6);
        let gums = (0..(stage.w / 42.0).clamp(3.0, 34.0) as usize).map(|i| Gum {
            x: rng.unit() * head.max(20.0), y: rng.range(16.0, 34.0), vx: 0.0, vy: 0.0, r: rng.range(2.8, 5.4), squash: 0.0, squash_v: 0.0, roll: rng.unit() * TAU, rgb: SWEETS[(i + shift) % 6],
        }).collect();
        Self {
            top: vec![[0.0; 2]; NODES], low: vec![[0.0; 2]; NODES], shear: vec![[0.0; 2]; NODES], gums, bubbles: Vec::new(), pops: Vec::new(), drips: Vec::new(), confetti: Vec::new(), last_head: head, rng,
        }
    }

    /// Pushes one side of the jelly around `x`.
    fn poke(side: &mut [[f32; 2]], x: f32, w: f32, reach: f32, speed: f32) {
        let step = w / NODES as f32;
        let (from, to) = (((x - reach * 2.2) / step).max(0.0) as usize, (((x + reach * 2.2) / step).max(0.0) as usize).min(NODES));
        for (i, n) in side.iter_mut().enumerate().take(to).skip(from) {
            let d = ((i as f32 + 0.5) * step - x) / reach;
            n[1] += speed * (-d * d).exp();
        }
    }

    fn hear(&mut self, m: &Moment) {
        let a = m.audio;
        let w = m.stage.w;
        let hit = if a.drop > 0.0 { 1.0 + 0.7 * a.drop } else if a.kick { 0.45 + 0.65 * a.bass * (0.3 + 0.7 * a.loud) } else if a.beat { 0.40 } else { 0.0 };
        if hit > 0.0 {
            for _ in 0..(m.head / 170.0).ceil() as usize {
                let x = self.rng.unit() * m.head;
                let reach = self.rng.range(14.0, 30.0);
                Self::poke(&mut self.top, x, w, reach, 150.0 * hit);
                Self::poke(&mut self.low, x, w, reach, -95.0 * hit);
                let side = self.rng.signed();
                Self::poke(&mut self.shear, x, w, reach, side * 170.0 * hit);
            }
        }
        if a.drop > 0.0 || m.click.is_some() {
            let n = if a.drop > 0.0 { (34.0 * (m.head / 300.0).clamp(0.6, 4.0)) as usize } else { 18 };
            for _ in 0..n {
                let r = &mut self.rng;
                let x = match m.click {
                    Some(c) => c + r.normal() * 4.0,
                    None => r.unit() * m.head,
                };
                self.confetti.push(Confetti {
                    x, y: HALF + 2.0, vx: r.normal() * 46.0, vy: r.range(60.0, 210.0), turn: r.unit() * TAU, spin: r.signed() * 9.0, flip: r.unit() * TAU, flip_v: r.range(6.0, 17.0), age: 0.0, life: r.range(1.8, 4.0),
                    rgb: SWEETS[r.below(6)], star: r.chance(0.22),
                });
            }
        }
        let density = (m.head / 350.0).clamp(0.2, 4.4);
        if self.bubbles.len() < (34.0 * density) as usize && (a.snare || self.rng.rate((2.2 + 7.5 * a.loud * (0.4 + a.mid)) * density, m.dt)) {
            let r = &mut self.rng;
            let x = r.unit() * m.head;
            let size = 1.6 + 5.2 * r.unit().powi(2) + 0.8 * a.mid;
            self.bubbles.push(Bubble { x, y: HALF - 1.0, vx: r.normal() * 5.0, vy: r.range(8.0, 22.0), r: size, grown: 0.1, look: r.unit(), wobble: 0.3, wobble_v: 0.0, life: r.range(2.5, 7.0) });
        }
    }

    /// Two skins and the shift between them: every node hangs on springs to its rest place and to its neighbours.
    fn wobble(&mut self, m: &Moment) {
        let w = m.stage.w;
        let step = w / NODES as f32;
        let gate = ((m.head / step) as usize).clamp(1, NODES - 1);
        // Moving the playhead squeezes or stretches the jelly.
        let jump = (m.head - self.last_head).clamp(-30.0, 30.0);
        self.last_head = m.head;
        if jump.abs() > 0.4 {
            Self::poke(&mut self.top, m.head - 6.0, w, 16.0, -jump * 7.0);
            Self::poke(&mut self.low, m.head - 6.0, w, 16.0, jump * 7.0);
            Self::poke(&mut self.shear, m.head - 6.0, w, 26.0, jump * 16.0);
        }
        if let Some(p) = m.pointer.filter(|p| p.x < m.head && p.y.abs() < 24.0) {
            // A finger dents it.
            let press = (1.0 - ((p.y - HALF) / 16.0).abs()).max(0.0);
            Self::poke(&mut self.top, p.x, w, 9.0, -1500.0 * press * m.dt);
            Self::poke(&mut self.shear, p.x, w, 15.0, p.vx * 2.0 * m.dt * 10.0);
        }
        for (side, stiff, speed, damp) in [(&mut self.top, 300.0, 150.0f32, 3.0), (&mut self.low, 380.0, 170.0, 3.6), (&mut self.shear, 240.0, 210.0, 2.8)] {
            let steps = (speed * m.dt / step / 0.8).ceil().clamp(1.0, 14.0) as usize;
            let dt = m.dt / steps as f32;
            let link = (speed / step).powi(2);
            for _ in 0..steps {
                let mut left = side[0][0];
                for i in 0..=gate {
                    let right = if i < gate { side[i + 1][0] } else { side[i][0] };
                    let [y, v] = side[i];
                    // Gets stiffer the further it is stretched.
                    let hold = stiff * (1.0 + 0.030 * y * y);
                    side[i][1] = v + ((left + right - 2.0 * y) * link - y * hold - v * damp) * dt;
                    left = y;
                }
                for n in &mut side[..=gate] {
                    n[0] = (n[0] + n[1] * dt).clamp(-6.5, 15.0);
                }
            }
            side[gate + 1..].fill([0.0; 2]);
        }
    }

    fn surface(&self, x: f32, w: f32) -> [f32; 2] {
        let f = (x / w * NODES as f32 - 0.5).clamp(0.0, NODES as f32 - 1.001);
        let (a, b) = (self.top[f as usize], self.top[f as usize + 1]);
        [HALF + lerp(a[0], b[0], f.fract()), lerp(a[1], b[1], f.fract())]
    }

    fn bounce(&mut self, m: &Moment) {
        let w = m.stage.w;
        let (lo, hi) = (4.0, (m.head - 7.0).max(5.0));
        for i in 0..self.gums.len() {
            let g = &self.gums[i];
            let [y, v] = self.surface(g.x, w);
            let slope = (self.surface(g.x + 3.0, w)[0] - self.surface(g.x - 3.0, w)[0]) / 6.0;
            let g = &mut self.gums[i];
            g.vy -= 330.0 * m.dt;
            let deep = y - (g.y - g.r);
            if deep > 0.0 {
                // The jelly takes the blow and throws it back.
                let fall = g.vy - v;
                g.vy += (deep * 520.0 - fall * 5.0) * m.dt;
                g.vx -= slope * 210.0 * m.dt;
                g.vx *= (-m.dt * 0.9).exp();
                g.squash_v += fall.min(0.0) * -0.030;
                let (x, push) = (g.x, -(deep * 60.0 * g.r / 4.0 + (-fall).max(0.0) * 1.6) * m.dt * 9.0);
                Self::poke(&mut self.top, x, w, 7.0 + self.gums[i].r, push);
            }
            let g = &mut self.gums[i];
            if let Some(p) = m.pointer {
                let (dx, dy) = (g.x - p.x, g.y - p.y);
                let d = (dx * dx + dy * dy).sqrt().max(0.5);
                if d < 15.0 {
                    let k = (15.0 - d) / d * 26.0;
                    (g.vx, g.vy) = (g.vx + dx * k * m.dt * 6.0, g.vy + dy * k * m.dt * 6.0);
                }
            }
            g.x += g.vx * m.dt;
            g.y += g.vy * m.dt;
            g.roll -= g.vx * m.dt / g.r;
            g.squash_v += (-g.squash * 900.0 - g.squash_v * 13.0) * m.dt;
            g.squash = (g.squash + g.squash_v * m.dt).clamp(-0.35, 0.45);
            if g.x < lo {
                g.x = lo;
                g.vx = g.vx.abs() * 0.7;
            }
            if g.x > hi {
                g.x = if g.x > hi + 40.0 { hi - self.rng.unit() * hi * 0.6 } else { hi };
                g.vx = -g.vx.abs() * 0.7;
            }
            let ceiling = m.stage.up - g.r - 3.0;
            if g.y > ceiling {
                g.y = ceiling;
                g.vy = -g.vy.abs() * 0.4;
            }
            if g.y < -20.0 {
                (g.y, g.vy) = (30.0, 0.0);
            }
        }
        // Gumballs are hard and knock into each other.
        for i in 0..self.gums.len() {
            for k in i + 1..self.gums.len() {
                let (dx, dy) = (self.gums[k].x - self.gums[i].x, self.gums[k].y - self.gums[i].y);
                let reach = self.gums[i].r + self.gums[k].r;
                let d2 = dx * dx + dy * dy;
                if d2 < reach * reach && d2 > 1e-4 {
                    let d = d2.sqrt();
                    let (nx, ny, deep) = (dx / d, dy / d, (reach - d) * 0.5);
                    let speed = (self.gums[k].vx - self.gums[i].vx) * nx + (self.gums[k].vy - self.gums[i].vy) * ny;
                    let hit = if speed < 0.0 { -speed * 0.85 } else { 0.0 };
                    let g = &mut self.gums[i];
                    (g.x, g.y, g.vx, g.vy) = (g.x - nx * deep, g.y - ny * deep, g.vx - nx * hit, g.vy - ny * hit);
                    let g = &mut self.gums[k];
                    (g.x, g.y, g.vx, g.vy) = (g.x + nx * deep, g.y + ny * deep, g.vx + nx * hit, g.vy + ny * hit);
                }
            }
        }
    }

    fn float(&mut self, m: &Moment) {
        let a = m.audio;
        let w = m.stage.w;
        for i in 0..self.bubbles.len() {
            let b = &mut self.bubbles[i];
            ease(&mut b.grown, 1.0, 0.28, m.dt);
            b.life -= m.dt;
            let (u, v) = curl(b.x * 0.022, b.y * 0.03, m.time * 0.3);
            let k = 1.0 - (-m.dt * 1.7).exp();
            b.vx += (u * 13.0 - b.vx) * k;
            b.vy += (v * 9.0 + 7.0 + 15.0 / b.r - b.vy) * k;
            b.wobble_v += (-b.wobble * 420.0 - b.wobble_v * 5.0) * m.dt;
            b.wobble = (b.wobble + b.wobble_v * m.dt).clamp(-0.4, 0.4);
            if a.kick {
                b.wobble_v += 5.0 * a.bass;
            }
            b.x += b.vx * m.dt;
            b.y += b.vy * m.dt;
        }
        for i in 0..self.bubbles.len() {
            for k in i + 1..self.bubbles.len() {
                let (p, q) = (&self.bubbles[i], &self.bubbles[k]);
                let (dx, dy) = (q.x - p.x, q.y - p.y);
                let reach = p.r * p.grown + q.r * q.grown;
                let d2 = dx * dx + dy * dy;
                if d2 < reach * reach && d2 > 1e-4 {
                    let d = d2.sqrt();
                    let push = (reach - d) * 22.0 * m.dt / d;
                    let soft = (reach - d) * 1.3;
                    let b = &mut self.bubbles[i];
                    (b.vx, b.vy, b.wobble_v) = (b.vx - dx * push * 6.0, b.vy - dy * push * 6.0, b.wobble_v + soft);
                    let b = &mut self.bubbles[k];
                    (b.vx, b.vy, b.wobble_v) = (b.vx + dx * push * 6.0, b.vy + dy * push * 6.0, b.wobble_v - soft);
                }
            }
        }
        let up = m.stage.up;
        let mut i = 0;
        while i < self.bubbles.len() {
            let b = &self.bubbles[i];
            let touched = m.pointer.is_some_and(|p| (p.x - b.x).powi(2) + (p.y - b.y).powi(2) < (b.r + 3.0).powi(2));
            let burst = b.life < 0.0 || b.y > up - b.r - 1.0 || touched || (a.drop > 0.0 && self.rng.chance(0.5)) || (a.snare && b.life < 1.6 && self.rng.chance(0.4));
            if burst {
                let b = self.bubbles.swap_remove(i);
                self.pops.push(Pop { x: b.x, y: b.y, r: b.r * b.grown, age: 0.0 });
                for _ in 0..4 + b.r as usize {
                    let (s, c) = (self.rng.unit() * TAU).sin_cos();
                    let v = self.rng.range(18.0, 52.0);
                    self.drips.push(Drip { x: b.x + c * b.r, y: b.y + s * b.r, vx: c * v, vy: s * v + 8.0, age: 0.0, rgb: hsv(b.look + 0.2 * s, 0.35, 1.0) });
                }
            } else {
                i += 1;
            }
        }
        self.pops.iter_mut().for_each(|p| p.age += m.dt);
        self.pops.retain(|p| p.age < 0.22);
        for d in &mut self.drips {
            d.age += m.dt;
            d.vy -= 150.0 * m.dt;
            d.x += d.vx * m.dt;
            d.y += d.vy * m.dt;
        }
        self.drips.retain(|d| d.age < 0.6);

        let mut touched = Vec::new();
        let ground: Vec<f32> = self.confetti.iter().map(|c| self.surface(c.x, w)[0] + 0.8).collect();
        for (c, ground) in self.confetti.iter_mut().zip(ground) {
            c.age += m.dt;
            // Paper falls flat side down and slides about.
            let flat = c.flip.cos().abs();
            let drag = 1.2 + 3.6 * flat;
            let k = (-m.dt * drag).exp();
            c.vx = c.vx * k + noise3(c.x * 0.05, c.y * 0.05, m.time * 0.8 + c.life) * 90.0 * m.dt;
            c.vy = c.vy * k - 150.0 * m.dt;
            c.turn += c.spin * m.dt;
            c.flip += c.flip_v * m.dt;
            c.x += c.vx * m.dt;
            c.y += c.vy * m.dt;
            if c.y < ground && c.x > 0.0 && c.x < m.head {
                // It rides on the jelly for a moment and melts.
                if c.vy < -8.0 {
                    touched.push(c.x);
                }
                c.y = ground;
                c.life = c.life.min(c.age + 0.9);
                (c.vx, c.vy, c.flip_v, c.spin) = (c.vx * 0.5, c.vy.abs() * 0.4, c.flip_v * 0.6, c.spin * 0.6);
            }
        }
        for x in touched {
            Self::poke(&mut self.top, x, w, 4.0, -7.0);
        }
        self.confetti.retain(|c| c.age < c.life && c.y > -30.0);
        self.confetti.truncate(260);
    }
}

impl Scene for Candy {
    fn step(&mut self, m: &Moment) {
        self.hear(m);
        self.wobble(m);
        self.bounce(m);
        self.float(m);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            *cell = [HALF + self.top[i][0], -HALF + self.low[i][0], self.shear[i][0], (self.top[i][1] * 0.012).clamp(-1.0, 1.0)];
        }
        // Shadows of the gumballs on the jelly.
        let row = pic.row_mut(1);
        for g in &self.gums {
            let above = (g.y - g.r - HALF).max(0.0);
            let (c, reach) = (g.x / m.stage.w * ROW_LEN as f32, (g.r + above * 0.2) / m.stage.w * ROW_LEN as f32 * 1.4 + 0.5);
            for (i, cell) in row.iter_mut().enumerate() {
                let d = (i as f32 + 0.5 - c) / reach;
                if d.abs() < 1.0 {
                    cell[0] = (cell[0] + (1.0 - d * d) * 0.55 * (-above * 0.10).exp()).min(1.0);
                }
            }
        }
        pic.knobs[0] = [HALF, 0.0, 0.0, 0.0];

        for g in &self.gums {
            let (wide, high) = (g.r * (1.0 + g.squash * 0.55), g.r * (1.0 - g.squash * 0.62));
            pic.front.push(Sprite { axis: [wide, 0.0], width: high, ..Sprite::round(Shape::Ball, g.x, g.y, g.r, g.rgb, 1.0) }.with(1.0, 0.0));
            // A white swirl shows how it rolls.
            for k in 0..3 {
                let t = g.roll + k as f32 * 0.5;
                let (s, c) = t.sin_cos();
                let front = 0.5 + 0.5 * (t * 0.5 + g.roll).cos();
                pic.front.push(Sprite::round(Shape::Ball, g.x + c * wide * 0.52, g.y + s * high * 0.52, g.r * 0.17 * (0.6 + 0.6 * front), [1.0, 0.98, 0.98], 0.75 * front));
            }
            pic.front.push(Sprite { axis: [g.r * 0.30, g.r * 0.16], width: g.r * 0.15, ..Sprite::round(Shape::Ball, g.x - wide * 0.34, g.y + high * 0.48, 1.0, [1.0, 1.0, 1.0], 0.85) });
        }
        for b in &self.bubbles {
            let r = b.r * b.grown;
            let (wide, high) = (r * (1.0 + b.wobble * 0.35), r * (1.0 - b.wobble * 0.35));
            pic.front.push(Sprite { axis: [wide, 0.0], width: high, ..Sprite::round(Shape::Bubble, b.x, b.y, r, [0.92, 0.94, 1.0], 0.55) }.with(b.look, 0.0));
        }
        for p in &self.pops {
            let k = p.age / 0.22;
            // The skin tears and flies apart as tiny pastel drops around a thin flash.
            let tint = [0.75 + 0.25 * (p.x * 0.9).sin(), 0.70 + 0.20 * (p.x * 1.7 + 2.0).sin(), 1.0];
            pic.front.push(Sprite::round(Shape::Ring, p.x, p.y, p.r * (1.0 + 0.45 * k), scale_rgb(tint, (1.0 - k).powi(3) * 0.75), 0.0).with(0.07, 0.0));
            for i in 0..9 {
                let turn = i as f32 * 0.698 + p.x;
                let far = p.r * (1.0 + (0.8 + 0.5 * (turn * 3.0).sin()) * k);
                pic.front.push(Sprite::round(Shape::Ball, p.x + turn.cos() * far, p.y + turn.sin() * far - 5.0 * k * k, 0.55 * (1.0 - k) + 0.12, scale_rgb(tint, 1.0 - k), 0.6 * (1.0 - k)));
            }
        }
        for d in &self.drips {
            let k = 1.0 - d.age / 0.6;
            pic.front.push(Sprite::round(Shape::Ball, d.x, d.y, 0.75 * k + 0.15, d.rgb, k).with(0.6, 0.0));
        }
        for c in &self.confetti {
            let k = smoothstep(0.0, 0.5, c.life - c.age);
            let (s, co) = c.turn.sin_cos();
            let flat = c.flip.cos();
            let rgb = scale_rgb(c.rgb, 0.70 + 0.40 * flat.abs());
            if c.star {
                pic.front.push(Sprite::round(Shape::Star, c.x, c.y, 2.0, scale_rgb([1.0, 0.92, 0.66], k * (0.5 + 0.7 * (c.flip * 0.7 + PI).sin().abs())), 0.0).with(1.6, 0.0));
            } else {
                pic.front.push(Sprite::along(Shape::Block, [c.x - co * 1.9, c.y - s * 1.9], [c.x + co * 1.9, c.y + s * 1.9], (1.35 * flat.abs()).max(0.25), rgb, k).with(0.15, 0.25 * flat.abs()));
            }
        }
        let sparkle = noise1(m.time * 1.7);
        pic.front.push(Sprite::glow(m.head, 0.0, 14.0 + 4.0 * m.audio.pulse, scale_rgb([1.0, 0.56, 0.82], 0.36 + 0.1 * sparkle + 0.4 * m.audio.pulse)));
    }
}
