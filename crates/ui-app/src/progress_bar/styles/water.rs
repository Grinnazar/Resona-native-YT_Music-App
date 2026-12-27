//! 05 · Lo-Fi: a pond in the rain. Real water behind the playhead, koi below, paper lanterns on top.

use std::f32::consts::{PI, TAU};

use crate::progress_bar::scene::liquid::{follow_line, Jet, Liquid, Nature};
use crate::progress_bar::scene::rng::{ease, lerp, mix_rgb, noise1, scale_rgb, smoothstep, Rgb, Rng, Spring};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Field, Moment, Picture, Scene, Stage, ROW_LEN};

const NATURE: Nature = Nature { level: 4.5, floor: 13.0, gravity: 560.0, liveliness: 0.975, thickness: 0.0, outside_life: 1.0, fresh: 0.30 };
/// Columns of the surface line.
const COLUMNS: usize = 192;
const SPINE: usize = 10;

/// An upward shove from the bottom, like a loudspeaker under the pond.
struct Thump {
    x: f32,
    width: f32,
    power: f32,
    age: f32,
}

struct Rain {
    x: f32,
    y: f32,
    vy: f32,
}

/// Small drops and ripples that are only for show.
struct Spray {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    size: f32,
    ripple: bool,
}

struct Koi {
    spine: [[f32; 2]; SPINE],
    angle: f32,
    speed: f32,
    phase: f32,
    goal: [f32; 2],
    patience: f32,
    size: f32,
    markings: u32,
    warm: f32,
}

struct Lantern {
    x: f32,
    v: f32,
    height: Spring,
    tilt: f32,
    age: f32,
    flicker: f32,
}

pub struct Water {
    liquid: Liquid,
    field: Field,
    surface: Vec<f32>,
    line: Vec<f32>,
    thumps: Vec<Thump>,
    jets: Vec<Jet>,
    rain: Vec<Rain>,
    spray: Vec<Spray>,
    koi: Vec<Koi>,
    lanterns: Vec<Lantern>,
    rng: Rng,
}

impl Water {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let mut me = Self {
            liquid: Liquid::new(stage, NATURE, head, seed),
            field: Field::default(),
            surface: vec![NATURE.level; COLUMNS],
            line: vec![NATURE.level; COLUMNS],
            thumps: Vec::new(),
            jets: Vec::new(),
            rain: Vec::new(),
            spray: Vec::new(),
            koi: Vec::new(),
            lanterns: Vec::new(),
            rng: Rng::new(seed, 5),
        };
        me.populate(head, true);
        me
    }

    /// Height of the calm surface line at `x`.
    fn line_at(&self, x: f32, w: f32) -> f32 {
        let f = (x / w * COLUMNS as f32 - 0.5).clamp(0.0, COLUMNS as f32 - 1.001);
        let i = f as usize;
        lerp(self.line[i], self.line[i + 1], f - i as f32)
    }

    /// As the pond grows with the song, more fish and lanterns move in.
    fn populate(&mut self, gate: f32, at_once: bool) {
        let fish = ((gate - 34.0) / 105.0).ceil().clamp(0.0, 9.0) as usize;
        while self.koi.len() < fish {
            let r = &mut self.rng;
            let x = if at_once { r.range(16.0, gate - 14.0) } else { 6.0 };
            let y = r.range(-9.0, -3.0);
            let angle = if r.chance(0.5) { 0.0 } else { PI };
            self.koi.push(Koi {
                spine: std::array::from_fn(|i| [x - angle.cos() * i as f32 * 2.0, y]),
                angle,
                speed: 12.0,
                phase: r.unit() * TAU,
                goal: [r.range(12.0, gate - 10.0), y],
                patience: 0.0,
                size: r.range(1.05, 1.4),
                markings: (r.unit() * 65_536.0) as u32,
                warm: r.unit(),
            });
        }
        self.koi.truncate(fish.max(1));
        let lanterns = ((gate - 60.0) / 150.0).ceil().clamp(0.0, 8.0) as usize;
        while self.lanterns.len() < lanterns {
            let r = &mut self.rng;
            let slot = self.lanterns.len() as f32 + r.range(0.25, 0.75);
            let x = if at_once { slot / lanterns as f32 * gate } else { gate - 20.0 };
            self.lanterns.push(Lantern {
                x,
                v: 0.0,
                height: Spring { x: NATURE.level, v: 0.0 },
                tilt: 0.0,
                age: if at_once { 9.0 } else { 0.0 },
                flicker: r.unit() * 100.0,
            });
        }
        self.lanterns.truncate(lanterns);
    }

    /// Water over a loudspeaker: it bulges, and thin squirts jump out of it.
    fn thump(&mut self, x: f32, width: f32, power: f32) {
        self.thumps.push(Thump { x, width, power, age: 0.0 });
        for _ in 0..(1.0 + width * 0.09 + power) as usize {
            let off = self.rng.signed() * 0.8;
            self.squirt(x + off * width, off * 0.42, power);
        }
    }

    fn squirt(&mut self, x: f32, angle: f32, power: f32) {
        let r = &mut self.rng;
        self.jets.push(Jet {
            x: x.clamp(4.0, (self.liquid.gate - 4.0).max(4.0)),
            angle: angle + r.signed() * 0.14,
            speed: r.range(95.0, 180.0) * (0.5 + 0.5 * power),
            time: r.range(0.025, 0.07),
            age: 0.0,
            girth: 1.35,
        });
    }

    fn hear(&mut self, m: &Moment) {
        let a = m.audio;
        let gate = self.liquid.gate;
        let density = (gate / 350.0).clamp(0.6, 5.0);
        if a.kick || (a.beat && a.bass > 0.55) {
            for _ in 0..(density * 1.6).ceil() as usize {
                let (x, w) = (self.rng.unit() * gate, self.rng.range(9.0, 26.0));
                let power = (0.35 + 0.65 * a.bass) * self.rng.range(0.55, 1.0);
                self.thump(x, w, power);
            }
        }
        if a.drop > 0.0 {
            for _ in 0..(density * 3.0) as usize + 1 {
                let (x, w) = (self.rng.unit() * gate, self.rng.range(12.0, 30.0));
                self.thump(x, w, 0.9 + 0.7 * a.drop);
            }
            for k in &mut self.koi {
                k.speed += 55.0 * a.drop;
            }
        }
        // Bright sounds make the surface dance in small places.
        if a.snare || self.rng.rate(density * 5.0 * a.high * a.loud, m.dt) {
            for _ in 0..if a.snare { (density * 1.5).ceil() as usize } else { 1 } {
                let x = self.rng.unit() * gate;
                let lean = self.rng.signed() * 0.3;
                self.squirt(x, lean, 0.15 + 0.35 * a.high);
            }
        }
        for t in &mut self.thumps {
            t.age += m.dt;
        }
        self.thumps.retain(|t| t.age < 0.09);
        let columns = COLUMNS as f32 / m.stage.w;
        let line = &self.line;
        self.liquid.spout(&mut self.jets, m.dt, |x| line[((x * columns) as usize).min(COLUMNS - 1)], 0.35);
    }

    fn move_water(&mut self, m: &Moment) {
        let w = m.stage.w;
        // The bottom hums with the spectrum: deep tones on the left, bright ones near the playhead.
        const N: usize = 96;
        let hum: [f32; N] = std::array::from_fn(|i| {
            let t = i as f32 / (N - 1) as f32;
            let x = t * w;
            let level = m.audio.band(0.05 + 0.75 * t * (w / self.liquid.gate.max(1.0)).min(4.0));
            let tremble = noise1(x * 0.06 + m.time * 2.3) * noise1(x * 0.021 - m.time * 1.1 + 40.0);
            let shove: f32 = self.thumps.iter().map(|k| {
                let q = (x - k.x) / k.width;
                k.power * (-q * q).exp() * (k.age / 0.09 * PI).sin()
            }).sum();
            level * tremble * 400.0 + shove * 1_000.0
        });
        self.liquid.step(m, |x| {
            let f = (x / w * (N - 1) as f32).clamp(0.0, N as f32 - 1.001);
            let i = f as usize;
            lerp(hum[i], hum[i + 1], f - i as f32)
        });
        // Fast water turns white and calms down again.
        for b in &mut self.liquid.beads {
            let speed = (b.vx * b.vx + b.vy * b.vy).sqrt();
            let airy = if b.y > NATURE.level + 4.0 { 0.35 } else { 0.0 };
            let target = smoothstep(70.0, 210.0, speed) + airy;
            let tau = if target > b.charge { 0.08 } else { 0.7 };
            ease(&mut b.charge, target.min(1.0), tau, m.dt);
        }
        self.liquid.splat(&mut self.field, m.stage);
        self.liquid.surface(&self.field, &mut self.surface);
        follow_line(&mut self.line, &self.surface, m.dt);
    }

    fn fall(&mut self, m: &Moment) {
        let w = m.stage.w;
        let storm = 7.0 + 34.0 * m.audio.high * m.audio.loud + if m.audio.snare { 90.0 } else { 0.0 };
        let per_sec = storm * w / 350.0;
        let mut due = per_sec * m.dt + self.rng.unit();
        while due >= 1.0 {
            due -= 1.0;
            let x = self.rng.range(-4.0, w + 4.0);
            self.rain.push(Rain { x, y: m.stage.up + 4.0, vy: -self.rng.range(210.0, 290.0) });
        }
        let gate = self.liquid.gate;
        let mut i = 0;
        while i < self.rain.len() {
            let r = &mut self.rain[i];
            r.y += r.vy * m.dt;
            r.x -= 16.0 * m.dt;
            let (x, y) = (r.x, r.y);
            let ground = if x < gate { self.line_at(x, w).max(-NATURE.floor) } else { -NATURE.floor };
            if y > ground {
                i += 1;
                continue;
            }
            self.rain.swap_remove(i);
            let wet = x > 0.0 && x < gate;
            if wet {
                self.liquid.kick(x, ground - 1.5, 4.6, 0.0, -95.0);
                self.spray.push(Spray { x, y: ground, vx: 0.0, vy: 0.0, age: 0.0, life: 0.55, size: 7.0, ripple: true });
            }
            for _ in 0..if wet { 2 } else { 3 } {
                let r = &mut self.rng;
                self.spray.push(Spray {
                    x, y: ground + 0.5, vx: r.signed() * 34.0, vy: r.range(30.0, 82.0),
                    age: 0.0, life: r.range(0.25, 0.5), size: r.range(0.5, 1.0), ripple: false,
                });
            }
        }
        for s in &mut self.spray {
            s.age += m.dt;
            if !s.ripple {
                s.vy -= 420.0 * m.dt;
                s.x += s.vx * m.dt;
                s.y += s.vy * m.dt;
            }
        }
        self.spray.retain(|s| s.age < s.life && s.y > -NATURE.floor - 2.0);
    }

    fn swim(&mut self, m: &Moment) {
        let gate = self.liquid.gate;
        let w = m.stage.w;
        let call = m.click.or(m.pointer.map(|p| p.x)).filter(|x| *x < gate);
        for k in 0..self.koi.len() {
            let room = [10.0, (gate - 9.0).max(11.0)];
            let head = self.koi[k].spine[0];
            let ceiling = self.line_at(head[0], w) - 4.2;
            let rng = &mut self.rng;
            let fish = &mut self.koi[k];
            fish.patience -= m.dt;
            let near = (fish.goal[0] - head[0]).abs() < 7.0;
            if let Some(x) = call.filter(|x| (x - head[0]).abs() < 130.0) {
                // Koi expect food when somebody comes to the pond.
                fish.goal = [x + rng.signed() * 9.0, rng.range(-7.0, -2.0)];
                fish.patience = 0.6;
                let hurry: f32 = if m.click.is_some() { 85.0 } else { 34.0 };
                fish.speed = fish.speed.max(hurry * ((x - head[0]).abs() / 40.0).min(1.0));
            } else if near || fish.patience <= 0.0 {
                fish.goal = [rng.range(room[0], room[1]), rng.range(-9.5, -2.5)];
                fish.patience = rng.range(3.0, 8.0);
                if rng.chance(0.3) {
                    fish.speed += 26.0;
                }
            }
            let to = [fish.goal[0] - head[0], (fish.goal[1].min(ceiling) - head[1]) * 1.6];
            let turn = (to[1].atan2(to[0]) - fish.angle + PI).rem_euclid(TAU) - PI;
            fish.angle += turn.clamp(-1.0, 1.0) * (2.6 + fish.speed * 0.06) * m.dt;
            // Keeps the nose out of the glass and the air.
            fish.angle -= fish.angle.sin() * if head[1] > ceiling || head[1] < -10.5 { 5.0 * m.dt } else { 0.0 };
            ease(&mut fish.speed, 11.0 + 9.0 * m.audio.mid, 0.8, m.dt);
            fish.phase += (3.5 + fish.speed * 0.30) * m.dt;
            let sway = fish.angle + fish.phase.sin() * (0.20 + 0.004 * fish.speed);
            let head = &mut fish.spine[0];
            head[0] = (head[0] + sway.cos() * fish.speed * m.dt).clamp(room[0] - 4.0, room[1] + 3.0);
            head[1] = (head[1] + sway.sin() * fish.speed * m.dt).clamp(-10.8, ceiling.max(-10.0));
            for i in 1..SPINE {
                let [px, py] = fish.spine[i - 1];
                let [x, y] = fish.spine[i];
                let (dx, dy) = (x - px, y - py);
                let len = (dx * dx + dy * dy).sqrt().max(1e-3);
                let seg = 2.05 * fish.size / len;
                fish.spine[i] = [px + dx * seg, py + dy * seg];
            }
        }
    }

    fn float(&mut self, m: &Moment) {
        let (gate, w) = (self.liquid.gate, m.stage.w);
        let breeze = 5.0 * noise1(m.time * 0.13 + 3.0);
        for k in 0..self.lanterns.len() {
            let x = self.lanterns[k].x;
            let (left, right) = (self.line_at(x - 5.0, w), self.line_at(x + 5.0, w));
            let slope = (right - left) / 10.0;
            // Lanterns keep a polite distance from each other.
            let crowd: f32 = self.lanterns.iter().enumerate().filter(|(j, _)| *j != k)
                .map(|(_, o)| { let d = x - o.x; if d.abs() < 46.0 { d.signum() * (46.0 - d.abs()) * 0.9 } else { 0.0 } }).sum();
            let l = &mut self.lanterns[k];
            l.age += m.dt;
            l.v += (breeze - slope * 160.0 + crowd - l.v * 1.4) * m.dt;
            if let Some(p) = m.pointer {
                let d = x - p.x;
                if d.abs() < 22.0 {
                    l.v += d.signum() * 90.0 * (1.0 - d.abs() / 22.0) * m.dt;
                }
            }
            l.x += l.v * m.dt;
            let bounds = (12.0, (gate - 14.0).max(13.0));
            if l.x < bounds.0 || l.x > bounds.1 {
                l.v *= -0.4;
                l.x = l.x.clamp(bounds.0, bounds.1);
            }
            l.height.step((left + right) * 0.5, 2.6, 0.35, m.dt);
            ease(&mut l.tilt, (slope.atan() * 0.6).clamp(-0.4, 0.4), 0.12, m.dt);
        }
    }

    /// Fish are drawn over the water and tinted by its depth, which keeps them readable.
    fn draw_koi(&self, w: f32, pic: &mut Picture) {
        const GIRTH: [f32; SPINE] = [1.35, 2.15, 2.5, 2.5, 2.25, 1.85, 1.45, 1.05, 0.75, 0.55];
        for k in &self.koi {
            let depth = (self.line_at(k.spine[2][0], w) - k.spine[2][1]).clamp(0.0, 14.0);
            let sunk = |c: Rgb| mix_rgb(c, [0.05, 0.42, 0.46], 0.16 + 0.030 * depth);
            let cream = sunk([1.0, 0.97, 0.90]);
            let koi = sunk([1.0, lerp(0.34, 0.60, k.warm), lerp(0.06, 0.18, k.warm)]);
            let silk = sunk([1.0, 0.84, 0.72]);
            let fin = |from: [f32; 2], angle: f32, len: f32, width: f32| {
                let to = [from[0] + angle.cos() * len, from[1] + angle.sin() * len];
                Sprite::along(Shape::Petal, from, to, width, scale_rgb(silk, 0.8), 0.6)
            };
            let dir = |i: usize| {
                let ([ax, ay], [bx, by]) = (k.spine[i - 1], k.spine[i]);
                (by - ay).atan2(bx - ax)
            };
            // Tail and side fins trail behind the body's swing.
            let tail = k.spine[SPINE - 1];
            let swing = (k.phase - SPINE as f32 * 0.62).sin() * 0.45;
            for spread in [-0.34, 0.34] {
                pic.front.push(fin(tail, dir(SPINE - 1) + swing + spread, 6.6 * k.size, 1.5 * k.size));
            }
            let flap = (k.phase * 0.7).sin() * 0.3;
            for side in [-1.0, 1.0] {
                pic.front.push(fin(k.spine[2], dir(3) + side * (0.85 + flap * side), 4.6 * k.size, 1.25 * k.size));
            }
            for i in 1..SPINE {
                let marked = k.markings >> i & 1 == 1 || i == 1 + (k.markings >> 12) as usize % 3;
                let (a, b) = (GIRTH[i - 1] * k.size, GIRTH[i] * k.size);
                let rgb = if marked { koi } else { cream };
                pic.front.push(Sprite::along(Shape::Stem, k.spine[i - 1], k.spine[i], a, rgb, 1.0).with(b / a, 0.0));
            }
        }
    }
}

impl Scene for Water {
    fn step(&mut self, m: &Moment) {
        self.hear(m);
        self.move_water(m);
        self.populate(self.liquid.gate, false);
        self.fall(m);
        self.swim(m);
        self.float(m);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        std::mem::swap(&mut self.field, &mut pic.field);
        let w = m.stage.w;
        self.draw_koi(w, pic);

        // Sunken light: every piece of the surface bends its light sideways, bright lines appear
        // where several pieces send it to the same spot.
        let mut light = [0.0f32; ROW_LEN];
        let step = w / ROW_LEN as f32;
        for i in 0..ROW_LEN {
            let x = (i as f32 + 0.5) * step;
            let slope = (self.line_at(x + 3.0, w) - self.line_at(x - 3.0, w)) / 6.0;
            let lands = (x - slope * 15.0) / step - 0.5;
            if lands >= 0.0 && lands < ROW_LEN as f32 - 1.0 {
                let j = lands as usize;
                let f = lands - j as f32;
                light[j] += 1.0 - f;
                light[j + 1] += f;
            }
        }
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            let x = (i as f32 + 0.5) * step;
            let near = |d: usize| light[(i + d).min(ROW_LEN - 1)] + light[i.saturating_sub(d)];
            *cell = [self.line_at(x, w), 0.4 * light[i] + 0.2 * near(1) + 0.1 * near(2), 0.0, 0.0];
        }
        for (cell, l) in pic.row_mut(1).iter_mut().zip(&self.lanterns) {
            let glow = smoothstep(0.0, 1.2, l.age) * (0.86 + 0.14 * noise1(m.time * 7.0 + l.flicker));
            *cell = [l.x, l.height.x, glow, 0.0];
        }
        pic.knobs[0] = [NATURE.floor, self.lanterns.len() as f32, 0.0, 0.0];

        for r in &self.rain {
            pic.back.push(Sprite::along(Shape::Stem, [r.x + 1.1, r.y + 14.0], [r.x, r.y], 0.42, [0.20, 0.32, 0.38], 0.0).with(1.0, 0.0));
        }
        for s in &self.spray {
            let k = s.age / s.life;
            if s.ripple {
                let grow = 2.0 + s.size * k;
                let mut ring = Sprite::round(Shape::Ring, s.x, self.line_at(s.x, w) + 0.3, 0.9 + 0.22 * grow, [0.5 * (1.0 - k), 0.72 * (1.0 - k), 0.72 * (1.0 - k)], 0.0);
                ring.axis = [grow, 0.0];
                pic.front.push(ring.with(0.35, 0.0));
            } else {
                pic.front.push(Sprite::round(Shape::Ball, s.x, s.y, s.size, [0.66, 0.95, 0.96], 0.85 * (1.0 - k * k)).with(0.6, 0.0));
            }
        }
        for l in &self.lanterns {
            let on = smoothstep(0.0, 1.2, l.age);
            let glow = on * (0.86 + 0.14 * noise1(m.time * 7.0 + l.flicker));
            let (s, c) = l.tilt.sin_cos();
            let at = |x: f32, y: f32| [l.x + x * c - y * s, l.height.x + x * s + y * c];
            let [gx, gy] = at(0.0, 7.0);
            pic.front.push(Sprite::glow(gx, gy, 30.0, [0.58 * glow, 0.29 * glow, 0.09 * glow]));
            pic.front.push(Sprite::along(Shape::Block, at(-6.0, 0.6), at(6.0, 0.6), 1.2, [0.34 * on, 0.19 * on, 0.12 * on], on).with(0.9, 0.1));
            // Paper around a flame: brightest in the middle, ribs in front.
            let paper = [1.0 * glow, 0.62 * glow, 0.25 * glow];
            pic.front.push(Sprite::along(Shape::Block, at(0.0, 1.8), at(0.0, 12.4), 4.4, paper, on).with(0.5, 0.0));
            let [fx, fy] = at(0.0, 5.6);
            pic.front.push(Sprite::glow(fx, fy, 6.0, [0.50 * glow, 0.46 * glow, 0.30 * glow]));
            for y in [4.6, 7.4, 10.0] {
                pic.front.push(Sprite::along(Shape::Stem, at(-4.1, y), at(4.1, y), 0.28, [0.62, 0.30, 0.10], 0.55 * on).with(1.0, 0.0));
            }
            pic.front.push(Sprite::along(Shape::Block, at(-2.6, 12.4), at(2.6, 12.4), 0.8, [0.42 * on, 0.18 * on, 0.10 * on], on).with(0.9, 0.0));
        }
    }
}
