//! 07 · Hip-hop: hydraulics. Chrome pistons ride a wave that every 808 sends down the line and toss
//! their caps into the air; a gold chain hangs below and swings along.

use std::collections::VecDeque;

use audio_engine::SPECTRUM_BANDS;

use crate::progress_bar::scene::rng::{ease, lerp, mix_rgb, noise1, noise3, scale_rgb, smoothstep, Rgb, Rng, Spring};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN};

/// Top of the housing the pistons slide in.
const SLEEVE: f32 = 5.5;
/// Where the chain is hooked in.
const HOOKS: f32 = -8.5;
const LINK: f32 = 3.0;
/// Speed at which the music rolls down the line of pistons, in points per second.
const SOUND: f32 = 620.0;
/// Spectra that are kept for that.
const ECHO: usize = 150;
const GOLD: Rgb = [1.0, 0.74, 0.28];
const RED: Rgb = [1.0, 0.13, 0.20];

struct Piston {
    x: f32,
    h: f32,
    v: f32,
    /// Which part of the spectrum pumps it.
    tone: f32,
    cap: Cap,
}

/// Loose plate on top of a piston. Only gravity holds it down.
struct Cap {
    y: f32,
    v: f32,
    tilt: f32,
    spin: f32,
    /// Light plates fly higher.
    light: f32,
}

#[derive(Clone, Copy)]
struct Bead {
    p: [f32; 2],
    old: [f32; 2],
    /// Hooked into the rail.
    fixed: bool,
}

struct Steam {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    look: f32,
}

struct Shock {
    x: f32,
    age: f32,
    power: f32,
}

struct Sparkle {
    bead: usize,
    age: f32,
}

pub struct Rap {
    pistons: Vec<Piston>,
    gap: f32,
    /// Spectra of the last moments, newest first. Sound needs time to get down the line.
    echo: VecDeque<[f32; SPECTRUM_BANDS]>,
    chain: Vec<Bead>,
    /// The rail hops on its left and right suspension.
    hop: [Spring; 2],
    side: usize,
    steam: Vec<Steam>,
    shocks: Vec<Shock>,
    sparkles: Vec<Sparkle>,
    under: f32,
    rng: Rng,
}

impl Rap {
    pub fn new(stage: Stage, _head: f32, seed: f32) -> Self {
        let mut rng = Rng::new(seed, 87);
        let count = (stage.w / 8.6).round().max(4.0) as usize;
        let gap = stage.w / count as f32;
        let pistons = (0..count).map(|i| {
            let h = SLEEVE + 3.0;
            let x = (i as f32 + 0.5) * gap;
            // Neighbours belong together, but no stretch of the line repeats another one.
            let tone = (0.36 + 0.62 * noise1(x * 0.0105 + seed * 400.0) + 0.10 * rng.signed()).clamp(0.0, 0.96);
            Piston { x, h, v: 0.0, tone, cap: Cap { y: h, v: 0.0, tilt: 0.0, spin: 0.0, light: rng.range(0.86, 1.24) } }
        }).collect();
        // The chain is hooked in at uneven distances, so every loop hangs differently.
        let mut chain = Vec::new();
        let mut x = -3.0;
        let mut next_hook = x;
        while x < stage.w + 3.0 {
            let fixed = x >= next_hook;
            if fixed {
                next_hook = x + rng.range(24.0, 40.0);
            }
            let p = [x, HOOKS - if fixed { 0.0 } else { 6.0 }];
            chain.push(Bead { p, old: p, fixed });
            x += LINK / rng.range(1.22, 1.42);
        }
        if let Some(last) = chain.last_mut() {
            last.fixed = true;
            last.p[1] = HOOKS;
        }
        let mut me = Self { pistons, gap, echo: VecDeque::new(), chain, hop: [Spring::default(); 2], side: 0, steam: Vec::new(), shocks: Vec::new(), sparkles: Vec::new(), under: 0.2, rng };
        (0..90).for_each(|_| me.swing(1.0 / 60.0, 0.0, stage.w, None));
        me
    }

    fn rail(&self, x: f32, w: f32) -> f32 {
        lerp(self.hop[0].x, self.hop[1].x, (x / w).clamp(0.0, 1.0))
    }

    fn hear(&mut self, m: &Moment) {
        let a = m.audio;
        let hit = if a.drop > 0.0 { 1.0 + 0.6 * a.drop } else if a.kick { 0.35 + 0.75 * a.bass * (0.35 + 0.65 * a.loud) } else { 0.0 };
        if hit > 0.0 {
            // The hit starts somewhere left of the playhead and rolls off to both sides.
            let mut spots = vec![m.head];
            for _ in 0..(m.head / 420.0).ceil() as usize {
                spots.push(self.rng.unit() * m.head);
            }
            for x in &spots {
                for p in &mut self.pistons {
                    let d = (p.x - x) / 24.0;
                    p.v += 165.0 * hit * (-d * d).exp() * if p.x > m.head { 0.45 } else { 1.0 };
                }
                self.shocks.push(Shock { x: *x, age: 0.0, power: hit });
            }
            // The jolt whips every loop of the chain its own way.
            let turn = self.rng.unit() * 90.0;
            for b in self.chain.iter_mut().filter(|b| !b.fixed && b.p[0] < m.head) {
                let whip = noise1(b.p[0] * 0.045 + turn);
                b.old[0] -= whip * 1.05 * hit;
                b.old[1] -= (0.45 + 0.65 * noise1(b.p[0] * 0.03 - turn)) * hit;
            }
            // Lowrider: one side jumps, then the other.
            self.hop[self.side].v += 46.0 * hit.min(1.2);
            self.side = 1 - self.side;
            for _ in 0..(3.0 * hit * (m.head / 300.0).clamp(0.5, 4.0)) as usize {
                let x = self.rng.unit() * m.head;
                for side in [-1.0f32, 1.0] {
                    let r = &mut self.rng;
                    self.steam.push(Steam { x, y: SLEEVE - 1.0, vx: side * r.range(14.0, 46.0) * hit, vy: r.range(6.0, 22.0), age: 0.0, life: r.range(0.5, 1.2), look: r.unit() });
                }
            }
        }
        if a.snare || self.rng.rate(1.5 + 9.0 * a.high * a.loud, m.dt) {
            for _ in 0..if a.snare { 4 } else { 1 } {
                self.sparkles.push(Sparkle { bead: self.rng.below(self.chain.len()), age: 0.0 });
            }
        }
    }

    fn pump(&mut self, m: &Moment) {
        let a = m.audio;
        let n = self.pistons.len();
        self.echo.push_front(a.bands);
        self.echo.truncate(ECHO);
        let steps = 3;
        let dt = m.dt / steps as f32;
        let stiff = 2.6e5 / (self.gap * self.gap); // speed of the wave squared, per piston
        for _ in 0..steps {
            let mut left = self.pistons[0].h;
            for i in 0..n {
                let right = self.pistons[(i + 1).min(n - 1)].h;
                let p = &mut self.pistons[i];
                let late = ((p.x - m.head).abs() / (SOUND * m.dt.max(0.004))) as usize;
                let bands = &self.echo[late.min(self.echo.len() - 1)];
                let f = p.tone * (SPECTRUM_BANDS - 1) as f32;
                let level = lerp(bands[f as usize], bands[f as usize + 1], f.fract());
                let live = if p.x < m.head { 1.0 } else { 0.30 };
                let target = SLEEVE + 2.0 + (4.0 + 25.0 * level.powf(1.35)) * live * (0.18 + 0.82 * a.loud);
                let here = p.h;
                let mut force = (target - here) * 230.0 - p.v * 11.0 + (left + right - 2.0 * here) * stiff * 0.016;
                if let Some(q) = m.pointer {
                    // A hand pushes them down.
                    let d = (p.x - q.x) / 13.0;
                    force -= 5200.0 * (-d * d).exp() * smoothstep(-2.0, 6.0, p.h - SLEEVE);
                }
                p.v += force * dt;
                left = here;
                p.h = here + p.v * dt;
                if p.h < SLEEVE + 0.8 {
                    p.h = SLEEVE + 0.8;
                    p.v = p.v.abs() * 0.25;
                }
                let top = m.stage.up - 13.0;
                if p.h > top {
                    p.h = top;
                    p.v = -p.v.abs() * 0.3;
                }
                let c = &mut p.cap;
                c.v -= 520.0 * dt;
                c.y += c.v * dt;
                c.tilt += c.spin * dt;
                if c.y <= p.h {
                    c.y = p.h;
                    // A fast piston throws the plate off, a falling plate bounces and settles flat.
                    let bounce = if c.v < -60.0 { -c.v * 0.30 } else { 0.0 };
                    if p.v > 40.0 && c.v < p.v * 0.9 {
                        c.spin = noise1(p.x * 3.1 + m.time * 7.0) * 5.0;
                    }
                    c.v = (p.v * c.light).max(bounce);
                    c.tilt *= 0.72;
                    c.spin *= 0.6;
                }
            }
        }
    }

    /// Verlet rope: remembers where every link was, then pulls neighbours back to their distance.
    fn swing(&mut self, dt: f32, time: f32, w: f32, pointer: Option<crate::progress_bar::scene::Pointer>) {
        let (l, r) = (self.hop[0].x, self.hop[1].x);
        let damp = (-dt * 0.8).exp();
        for b in &mut self.chain {
            if b.fixed {
                b.p[1] = HOOKS + lerp(l, r, (b.p[0] / w).clamp(0.0, 1.0));
                b.old = b.p;
                continue;
            }
            let v = [(b.p[0] - b.old[0]) * damp, (b.p[1] - b.old[1]) * damp];
            b.old = b.p;
            let sway = noise3(b.p[0] * 0.02, time * 0.6, 4.0) * 110.0;
            let hand = pointer.map_or([0.0; 2], |q| {
                let d = ((b.p[0] - q.x).powi(2) + (b.p[1] - q.y).powi(2)).sqrt() / 16.0;
                let k = (1.0 - d).max(0.0) * 6.0;
                [q.vx * k, q.vy * k]
            });
            b.p[0] += v[0] + (sway + hand[0]) * dt * dt;
            b.p[1] += v[1] + (-620.0 + hand[1]) * dt * dt;
        }
        for _ in 0..14 {
            for i in 1..self.chain.len() {
                let (a, b) = (self.chain[i - 1], self.chain[i]);
                let (dx, dy) = (b.p[0] - a.p[0], b.p[1] - a.p[1]);
                let d = (dx * dx + dy * dy).sqrt().max(1e-3);
                let pull = (d - LINK) / d;
                let (ka, kb) = match (a.fixed, b.fixed) {
                    (true, true) => (0.0, 0.0),
                    (true, false) => (0.0, 1.0),
                    (false, true) => (1.0, 0.0),
                    _ => (0.5, 0.5),
                };
                let (px, py) = (dx * pull, dy * pull);
                let a = &mut self.chain[i - 1].p;
                *a = [a[0] + px * ka, a[1] + py * ka];
                let b = &mut self.chain[i].p;
                *b = [b[0] - px * kb, b[1] - py * kb];
            }
        }
    }
}

impl Scene for Rap {
    fn step(&mut self, m: &Moment) {
        self.hear(m);
        for h in &mut self.hop {
            h.step(0.0, 3.1, 0.22, m.dt);
            h.x = h.x.clamp(-3.0, 4.0);
        }
        self.pump(m);
        self.swing(m.dt.min(0.034), m.time, m.stage.w, m.pointer);
        ease(&mut self.under, 0.14 + 0.86 * m.audio.bass * (0.3 + 0.7 * m.audio.loud), 0.05, m.dt);
        for s in &mut self.steam {
            s.age += m.dt;
            let k = (-m.dt * 3.2).exp();
            s.vx *= k;
            s.vy = s.vy * k + 14.0 * m.dt;
            s.x += s.vx * m.dt;
            s.y += s.vy * m.dt;
        }
        self.steam.retain(|s| s.age < s.life);
        self.steam.truncate(160);
        self.shocks.iter_mut().for_each(|s| s.age += m.dt);
        self.shocks.retain(|s| s.age < 0.55);
        self.sparkles.iter_mut().for_each(|s| s.age += m.dt);
        self.sparkles.retain(|s| s.age < 0.45);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let w = m.stage.w;
        let half = self.gap * 0.5;
        for s in &self.steam {
            let k = s.age / s.life;
            let a = 0.20 * smoothstep(0.0, 0.15, k) * (1.0 - k);
            pic.back.push(Sprite::round(Shape::Puff, s.x, s.y, 3.5 + 7.0 * k, scale_rgb([0.72, 0.76, 0.80], a), a).with(s.look, k * 0.6));
        }
        for p in &self.pistons {
            let live = smoothstep(m.head + 2.0, m.head - 2.0, p.x);
            let y0 = self.rail(p.x, w);
            let steel = mix_rgb([0.17, 0.19, 0.22], [0.66, 0.70, 0.78], live);
            let (low, high) = (SLEEVE - 1.0 + y0, p.h + y0);
            pic.back.push(Sprite::along(Shape::Stem, [p.x, low], [p.x, high], half * 0.36, steel, 1.0).with(1.0, 0.0));
            // Ring where the rod comes out of its sleeve.
            pic.back.push(Sprite::along(Shape::Block, [p.x - half * 0.66, low + 1.4], [p.x + half * 0.66, low + 1.4], 1.0, scale_rgb(steel, 0.62), 1.0).with(0.5, 0.5));
            let lifted = smoothstep(1.0, 9.0, p.h - SLEEVE);
            let head = mix_rgb(scale_rgb(RED, 0.30), mix_rgb(RED, [1.0, 0.42, 0.16], lifted * 0.7), live * (0.45 + 0.55 * lifted));
            let slab = |y: f32, tilt: f32, wide: f32, thick: f32, rgb: Rgb, shine: f32| {
                let (s, c) = tilt.sin_cos();
                Sprite::along(Shape::Block, [p.x - c * wide, y - s * wide], [p.x + c * wide, y + s * wide], thick, rgb, 1.0).with(0.35, shine)
            };
            pic.back.push(slab(high + 0.4, 0.0, half * 0.78, 1.5, scale_rgb(steel, 0.80), 0.7 * (0.2 + 0.8 * live)));
            let c = &p.cap;
            pic.front.push(slab(c.y + y0 + 3.2, c.tilt * 0.35, half * 0.80, 0.95, head, 0.55 * live));
            if live > 0.5 && lifted > 0.05 {
                pic.front.push(Sprite::glow(p.x, c.y + y0 + 3.2, 7.5, scale_rgb(RED, 0.30 * lifted)));
            }
        }
        for s in &self.shocks {
            let k = s.age / 0.55;
            let r = 6.0 + 62.0 * k.powf(0.6) * s.power.min(1.3);
            let c = scale_rgb([1.0, 0.30, 0.30], (1.0 - k) * (1.0 - k) * 0.38 * s.power.min(1.2));
            pic.front.push(Sprite { axis: [r, 0.0], width: r * 0.24, ..Sprite::round(Shape::Ring, s.x, SLEEVE, r, c, 0.0) }.with(0.16, 0.0));
        }
        // Chain links lie flat and stand up in turn.
        for i in 1..self.chain.len() {
            let (a, b) = (self.chain[i - 1].p, self.chain[i].p);
            let live = smoothstep(m.head + 3.0, m.head - 3.0, a[0]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let gold = mix_rgb([0.24, 0.22, 0.21], GOLD, live);
            // Metal flashes where it faces the light.
            let facing = 0.62 + 0.55 * ((dy * 1.7 - dx * 0.4).sin() * 0.5 + 0.5) + 0.35 * live * m.audio.pulse;
            let reach = 0.80;
            let from = [a[0] - dx * (reach - 0.5), a[1] - dy * (reach - 0.5)];
            let to = [b[0] + dx * (reach - 0.5), b[1] + dy * (reach - 0.5)];
            if i % 2 == 0 {
                pic.front.push(Sprite::along(Shape::Ring, from, to, 1.75, scale_rgb(gold, facing), 1.0).with(0.52, 0.0));
            } else {
                pic.front.push(Sprite::along(Shape::Stem, a, b, 0.62, scale_rgb(gold, facing * 1.15), 1.0).with(1.0, 0.0));
            }
        }
        for b in self.chain.iter().filter(|b| b.fixed) {
            let live = smoothstep(m.head + 3.0, m.head - 3.0, b.p[0]);
            pic.front.push(Sprite::round(Shape::Ball, b.p[0], b.p[1], 1.5, mix_rgb([0.22, 0.22, 0.24], [0.86, 0.88, 0.94], live), 1.0).with(1.0, 0.0));
        }
        for s in &self.sparkles {
            let p = self.chain[s.bead].p;
            if p[0] < m.head {
                let k = (s.age / 0.45 * std::f32::consts::PI).sin();
                pic.front.push(Sprite::round(Shape::Star, p[0], p[1], 1.5 + 1.8 * k, scale_rgb([1.0, 0.95, 0.80], k), 0.0).with(3.2, 0.0));
            }
        }
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            let x = (i as f32 + 0.5) / ROW_LEN as f32 * w;
            let glow: f32 = self.shocks.iter().map(|s| {
                let d = ((x - s.x).abs() - s.age * 260.0) / 26.0;
                s.power * (-d * d).exp() * (1.0 - s.age / 0.55)
            }).sum();
            *cell = [self.rail(x, w), glow, 0.0, 0.0];
        }
        pic.knobs[0] = [SLEEVE, HOOKS, self.under, self.gap];
    }
}
