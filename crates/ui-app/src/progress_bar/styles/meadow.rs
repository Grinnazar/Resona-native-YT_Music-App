//! 09 · Folk: guitar strings across an evening meadow. The strings follow the wave equation and are
//! plucked by the music, fireflies find each other and blink together, a campfire marks the place.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::progress_bar::scene::rng::{curl, ease, lerp, mix_rgb, noise1, noise3, scale_rgb, smoothstep, Rgb, Rng};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::stalk::{along, Stalk, Wind, JOINTS};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN};

const STRINGS: usize = 3;
/// Rest height of the strings, deep one first.
const REST: [f32; STRINGS] = [-4.6, -0.6, 3.2];
const GROUND: f32 = -9.0;

#[derive(Clone)]
struct Str {
    y: Vec<f32>,
    v: Vec<f32>,
    energy: f32,
}

enum Growth {
    Tuft,
    Wheat,
    Dandelion { seeds: f32 },
}

struct Plant {
    growth: Growth,
    stalk: Stalk,
    look: f32,
    tint: Rgb,
}

/// Dandelion seed under its parachute.
struct Seed {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    spin: f32,
}

struct Firefly {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    /// Blink clock in turns.
    clock: f32,
    pace: f32,
    look: f32,
}

struct Ember {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
}

pub struct Meadow {
    strings: [Str; STRINGS],
    plants: Vec<Plant>,
    seeds: Vec<Seed>,
    flies: Vec<Firefly>,
    embers: Vec<Ember>,
    wind: Wind,
    fire: f32,
    last_pointer: Option<[f32; 2]>,
    rng: Rng,
}

impl Meadow {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let mut rng = Rng::new(seed, 109);
        let mut plants = Vec::new();
        let mut x = -8.0;
        while x < stage.w + 8.0 {
            let lush = 0.5 + 0.5 * noise1(x * 0.024 + seed * 800.0);
            x += rng.range(3.2, 7.0) * lerp(1.4, 0.8, lush);
            let lean = rng.signed() * 0.22;
            let pick = rng.unit();
            let (growth, length, tint) = if pick < 0.74 {
                (Growth::Tuft, rng.range(8.0, 17.0) * lerp(0.7, 1.2, lush), mix_rgb([0.10, 0.27, 0.27], [0.34, 0.46, 0.22], rng.unit()))
            } else if pick < 0.91 {
                (Growth::Wheat, rng.range(18.0, 31.0), mix_rgb([0.86, 0.60, 0.26], [0.96, 0.78, 0.42], rng.unit()))
            } else {
                (Growth::Dandelion { seeds: 1.0 }, rng.range(20.0, 34.0), [0.92, 0.94, 1.0])
            };
            let root = [x, GROUND - 6.0 - rng.unit() * 6.0];
            plants.push(Plant { growth, stalk: Stalk::new(root, FRAC_PI_2 + lean, length, rng.signed() * 0.45), look: rng.unit(), tint });
        }
        plants.sort_by(|a, b| b.stalk.length.total_cmp(&a.stalk.length));
        let flies = (0..(stage.w / 15.0).clamp(8.0, 84.0) as usize).map(|_| Firefly {
            x: rng.unit() * head.max(30.0), y: rng.range(8.0, stage.up - 8.0), vx: 0.0, vy: 0.0, clock: rng.unit(), pace: rng.range(0.42, 0.66), look: rng.unit(),
        }).collect();
        let still = Str { y: vec![0.0; ROW_LEN], v: vec![0.0; ROW_LEN], energy: 0.0 };
        Self {
            strings: [still.clone(), still.clone(), still], plants, seeds: Vec::new(), flies, embers: Vec::new(), wind: Wind::default(), fire: 0.4, last_pointer: None, rng,
        }
    }

    /// Pulls a string into a corner at `x` and lets go.
    fn pluck(&mut self, string: usize, x: f32, power: f32, w: f32) {
        let s = &mut self.strings[string];
        let c = x / w * ROW_LEN as f32;
        let reach = (30.0 / w * ROW_LEN as f32).max(5.0);
        let sign = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        for (i, y) in s.y.iter_mut().enumerate() {
            let d = 1.0 - (i as f32 - c).abs() / reach;
            if d > 0.0 {
                *y += sign * power * d;
            }
        }
        s.energy = (s.energy + power * 0.35).min(2.0);
    }

    fn vibrate(&mut self, m: &Moment) {
        let a = m.audio;
        let w = m.stage.w;
        let near = |rng: &mut Rng| (m.head - rng.unit().powi(2) * m.head * 0.9).clamp(4.0, w - 4.0);
        let force = 0.35 + 0.65 * a.loud;
        // Long strings are plucked in several places at once.
        let fingers = (m.head / 420.0).ceil().max(1.0);
        for _ in 0..fingers as usize {
            if a.kick || (a.beat && a.bass > 0.5) {
                let x = near(&mut self.rng);
                self.pluck(0, x, 5.4 * force * (0.4 + 0.6 * a.bass), w);
            }
            if a.beat {
                let x = near(&mut self.rng);
                self.pluck(1, x, 4.0 * force, w);
            }
        }
        if a.snare || self.rng.rate((1.2 + 5.0 * a.high * a.loud) * fingers, m.dt) {
            let x = near(&mut self.rng);
            self.pluck(2, x, 3.0 * force * (0.4 + 0.6 * a.high), w);
        }
        if a.drop > 0.0 {
            for k in 0..STRINGS {
                let x = near(&mut self.rng);
                self.pluck(k, x, 5.0, w);
            }
        }
        // Drawing the pointer across a string plucks it.
        let now = m.pointer.map(|p| [p.x, p.y]);
        if let (Some(old), Some(new)) = (self.last_pointer, now) {
            for (k, rest) in REST.into_iter().enumerate() {
                if (old[1] - rest) * (new[1] - rest) < 0.0 {
                    self.pluck(k, new[0], 4.0, w);
                }
            }
        }
        self.last_pointer = now;
        if let Some(x) = m.click {
            (0..STRINGS).for_each(|k| self.pluck(k, x, 4.0, w));
        }

        let dx = w / ROW_LEN as f32;
        for (k, s) in self.strings.iter_mut().enumerate() {
            // A thick string is slower and rings longer.
            let speed = [520.0, 700.0, 900.0][k];
            let steps = (speed * m.dt / dx / 0.85).ceil().max(1.0) as usize;
            let dt = m.dt / steps as f32;
            let k2 = (speed / dx).powi(2) * dt;
            let damp = (-dt * [1.5, 2.0, 2.6][k]).exp();
            // Inner friction: sharp corners die down long before the wide swings do. As part of every
            // step it cannot stir up anything, no matter how long the steps are.
            let rub = 9.0 * dt;
            for _ in 0..steps {
                let mut left = 0.0;
                for i in 0..ROW_LEN {
                    let right = if i + 1 < ROW_LEN { s.y[i + 1] } else { 0.0 };
                    s.v[i] = (s.v[i] + (left + right - 2.0 * s.y[i]) * k2) * damp;
                    left = s.y[i];
                }
                let mut left = 0.0;
                for i in 0..ROW_LEN {
                    let (here, right) = (s.v[i], if i + 1 < ROW_LEN { s.v[i + 1] } else { 0.0 });
                    let v = here + (left + right - 2.0 * here) * rub;
                    left = here;
                    s.v[i] = v;
                    s.y[i] = (s.y[i] + v * dt).clamp(-7.0, 7.0);
                }
            }
            ease(&mut s.energy, 0.0, 0.55, m.dt);
        }
    }

    fn blow(&mut self, m: &Moment) {
        let a = m.audio;
        self.wind.step(m.dt);
        if a.beat || a.kick {
            self.wind.puff(m.head, 0.20 + 0.40 * a.bass * a.loud, &mut self.rng);
        }
        if a.drop > 0.0 {
            self.wind.puff(m.head, 1.4 * a.drop, &mut self.rng);
        }
        for p in &mut self.plants {
            let [x, y] = p.stalk.root;
            let push = self.wind.at(x, y + p.stalk.length * 0.8, m.pointer);
            p.stalk.step(push * 0.95, m.dt);
            if let Growth::Dandelion { seeds } = &mut p.growth {
                let awake = x < m.head;
                // A gust or a beat takes some of the seeds along; later new ones grow.
                let torn = awake && *seeds > 0.12 && (a.drop > 0.0 || push.abs() > 1.0 || (a.beat && self.rng.chance(0.10 + 0.2 * a.loud)));
                if torn {
                    let share = 0.16 + 0.22 * self.rng.unit() + 0.4 * a.drop;
                    let tip = p.stalk.trace(1.0, 0.0).0[JOINTS];
                    for _ in 0..(14.0 * share) as usize + 1 {
                        let r = &mut self.rng;
                        let angle = r.unit() * TAU;
                        self.seeds.push(Seed {
                            x: tip[0] + angle.cos() * 3.4, y: tip[1] + angle.sin() * 3.4, vx: push * 14.0 + r.normal() * 6.0, vy: r.range(4.0, 20.0), age: 0.0, life: r.range(3.5, 7.5), spin: r.signed(),
                        });
                    }
                    *seeds = (*seeds - share).max(0.0);
                }
                *seeds = (*seeds + m.dt * 0.10).min(1.0);
            }
        }
        for s in &mut self.seeds {
            s.age += m.dt;
            let (u, v) = curl(s.x * 0.022, s.y * 0.035, m.time * 0.22);
            let wind = self.wind.at(s.x, s.y, m.pointer);
            let k = 1.0 - (-m.dt * 2.2).exp();
            s.vx += (wind * 26.0 + u * 10.0 + 4.0 - s.vx) * k;
            s.vy += (v * 9.0 + wind.abs() * 5.0 - 2.2 - s.vy) * k;
            s.x += s.vx * m.dt;
            s.y += s.vy * m.dt;
        }
        let up = m.stage.up;
        self.seeds.retain(|s| s.age < s.life && s.y > GROUND - 4.0 && s.y < up + 4.0);
        self.seeds.truncate(220);
    }

    /// Boids: stay together, keep apart, fly the same way. Every blink pulls the neighbours' clocks along.
    fn swarm(&mut self, m: &Moment) {
        let a = m.audio;
        let old: Vec<[f32; 5]> = self.flies.iter().map(|f| [f.x, f.y, f.vx, f.vy, f.clock]).collect();
        let head = m.head.max(24.0);
        let up = m.stage.up;
        for (i, f) in self.flies.iter_mut().enumerate() {
            let (mut n, mut cx, mut cy, mut vx, mut vy, mut ax, mut ay, mut tune) = (0.0f32, 0.0, 0.0, 0.0, 0.0, 0.0f32, 0.0f32, 0.0);
            for (k, o) in old.iter().enumerate() {
                let (dx, dy) = (o[0] - f.x, o[1] - f.y);
                if k == i || dx.abs() > 60.0 {
                    continue;
                }
                let d = (dx * dx + dy * dy).sqrt().max(0.5);
                if d < 60.0 {
                    n += 1.0;
                    (cx, cy, vx, vy) = (cx + dx, cy + dy, vx + o[2], vy + o[3]);
                    tune += ((o[4] - f.clock) * TAU).sin();
                }
                if d < 13.0 {
                    let push = (13.0 - d) * 9.0 / d;
                    (ax, ay) = (ax - dx * push, ay - dy * push);
                }
            }
            if n > 0.0 {
                ax += cx / n * 0.55 + (vx / n - f.vx) * 0.7;
                ay += cy / n * 0.40 + (vy / n - f.vy) * 0.7;
            }
            // Own mind, a comfortable height, and curiosity about a hand.
            let (u, v) = curl(f.x * 0.020 + f.look * 7.0, f.y * 0.03, m.time * 0.32 + f.look * 40.0);
            ax += u * 34.0;
            ay += v * 26.0 + (18.0 + 14.0 * f.look - f.y) * 0.8;
            if let Some(p) = m.pointer {
                let (dx, dy) = (p.x - f.x, p.y + 12.0 - f.y);
                let d = (dx * dx + dy * dy).sqrt();
                if d < 80.0 && p.x < head + 10.0 {
                    let k = if d > 14.0 { 2.6 } else { -3.0 };
                    (ax, ay) = (ax + dx * k, ay + dy * k);
                }
            }
            if f.x > head - 8.0 {
                ax -= (f.x - head + 8.0) * 6.0;
            }
            if f.x < 4.0 {
                ax += (4.0 - f.x) * 6.0;
            }
            f.vx += ax * m.dt;
            f.vy += ay * m.dt;
            let speed = (f.vx * f.vx + f.vy * f.vy).sqrt();
            let top = 17.0 + 20.0 * a.loud;
            if speed > top {
                let k = 1.0 - (1.0 - top / speed) * (m.dt * 6.0).min(1.0);
                (f.vx, f.vy) = (f.vx * k, f.vy * k);
            }
            f.x += f.vx * m.dt;
            f.y = (f.y + f.vy * m.dt).clamp(GROUND + 6.0, up - 5.0);
            f.clock += m.dt * (f.pace * (0.8 + 0.7 * a.mid) + if n > 0.0 { 0.34 * tune / n } else { 0.0 });
            // The beat pushes those that are nearly ready over the edge.
            if a.beat && f.clock.fract() > 0.72 {
                f.clock = f.clock.floor() + 1.0;
            }
        }
    }

    fn burn(&mut self, m: &Moment) {
        let a = m.audio;
        ease(&mut self.fire, 0.35 + 0.65 * a.loud * (0.5 + 0.5 * a.bass) + 0.25 * a.pulse, 0.09, m.dt);
        let mut due = m.dt * (5.0 + 34.0 * a.loud * a.high) + if a.kick { 5.0 } else { 0.0 } + 30.0 * a.drop + self.rng.unit();
        while due >= 1.0 {
            due -= 1.0;
            let r = &mut self.rng;
            self.embers.push(Ember { x: m.head + r.normal() * 3.0, y: 4.0 + r.unit() * 8.0, vx: r.normal() * 9.0, vy: r.range(20.0, 62.0), age: 0.0, life: r.range(0.6, 1.9) });
        }
        for e in &mut self.embers {
            e.age += m.dt;
            let (u, v) = curl(e.x * 0.045, e.y * 0.05 - m.time * 0.5, m.time * 0.5);
            let k = 1.0 - (-m.dt * 2.0).exp();
            e.vx += (u * 16.0 + self.wind.at(e.x, e.y, m.pointer) * 14.0 - e.vx) * k;
            e.vy += (v * 12.0 + 22.0 - e.vy) * k;
            e.x += e.vx * m.dt;
            e.y += e.vy * m.dt;
        }
        self.embers.retain(|e| e.age < e.life);
        self.embers.truncate(300);
    }
}

impl Scene for Meadow {
    fn step(&mut self, m: &Moment) {
        self.vibrate(m);
        self.blow(m);
        self.swarm(m);
        self.burn(m);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let a = m.audio;
        for (k, s) in self.strings.iter().enumerate() {
            for (i, cell) in pic.row_mut(k).iter_mut().enumerate() {
                *cell = [REST[k] + s.y[i], (s.v[i].abs() * 0.0065).min(1.6), s.energy, 0.0];
            }
        }
        pic.knobs[0] = [GROUND, self.fire, 0.0, 0.0];

        // Light of the campfire on whatever stands around it.
        let warm = |x: f32, y: f32| self.fire * (-((x - m.head).powi(2) + (y - 2.0).powi(2)) / 2400.0).exp();
        for p in &self.plants {
            draw_plant(p, m, warm(p.stalk.root[0], 0.0), &mut pic.front);
        }
        for s in &self.seeds {
            let k = smoothstep(0.0, 0.3, s.age) * smoothstep(0.0, 1.2, s.life - s.age);
            let lean = (s.vx * 0.02 + 0.3 * (m.time * 1.3 + s.spin * 9.0).sin()).clamp(-0.9, 0.9);
            let (sin, cos) = lean.sin_cos();
            let light = scale_rgb(mix_rgb([0.86, 0.88, 1.0], [1.0, 0.76, 0.46], warm(s.x, s.y)), k * 0.85);
            let top = [s.x + sin * 2.4, s.y + cos * 2.4];
            pic.front.push(Sprite::along(Shape::Stem, [s.x, s.y], top, 0.20, scale_rgb(light, 0.75), k * 0.8).with(1.0, 0.0));
            for j in 0..5 {
                let f = (j as f32 - 2.0) * 0.42 + lean;
                pic.front.push(Sprite::along(Shape::Stem, top, [top[0] + f.sin() * 2.0, top[1] + f.cos() * 1.5], 0.16, light, k * 0.7).with(0.6, 0.0));
            }
            pic.front.push(Sprite::round(Shape::Ball, s.x, s.y, 0.45, scale_rgb([0.62, 0.45, 0.28], k), k).with(0.6, 0.0));
        }
        for f in &self.flies {
            // A blink rises fast and fades slowly.
            let c = f.clock.fract();
            let blink = smoothstep(0.0, 0.08, c) * (-(c - 0.08).max(0.0) * 5.5).exp();
            let k = 0.10 + 1.15 * blink * (0.55 + 0.45 * a.loud);
            let rgb = mix_rgb([0.80, 1.0, 0.36], [1.0, 0.86, 0.38], f.look);
            pic.front.push(Sprite::glow(f.x, f.y, 4.0 + 4.5 * blink, scale_rgb(rgb, k * 0.85)));
            pic.front.push(Sprite::round(Shape::Ball, f.x, f.y, 0.62, scale_rgb([1.0, 0.98, 0.76], (k * 1.2).min(1.0)), 0.9));
        }
        for e in &self.embers {
            let k = 1.0 - e.age / e.life;
            pic.front.push(Sprite::glow(e.x, e.y, 1.7, scale_rgb([1.0, 0.55 * k + 0.12, 0.10], k * 1.1)));
        }
        // Campfire: logs, a bed of coals and flames that lean with the wind.
        let x = m.head;
        let lean = self.wind.at(x, 10.0, m.pointer) * 4.0;
        pic.front.push(Sprite::glow(x, 2.0, 34.0, scale_rgb([1.0, 0.46, 0.14], 0.42 * self.fire)));
        for (i, (dx, tall, wide)) in [(-4.6f32, 0.62f32, 3.0f32), (4.9, 0.56, 2.9), (-2.0, 0.90, 3.6), (2.3, 0.82, 3.4), (0.1, 1.12, 4.2)].into_iter().enumerate() {
            let phase = i as f32 * 0.37 + 0.13;
            let h = (12.0 + 15.0 * self.fire) * tall * (0.86 + 0.22 * noise3(m.time * 3.2, phase * 40.0, 1.0));
            let base = [x + dx, GROUND + 2.0];
            pic.front.push(Sprite::along(Shape::Flame, base, [base[0] + lean * tall, base[1] + h + 6.0], wide, [1.0, 0.74, 0.40], 0.35).with(phase, 0.0));
        }
        for (dx, tilt) in [(-5.0f32, 0.30f32), (5.0, -0.32), (0.0, 0.04)] {
            let c = [x + dx * 0.35, GROUND + 0.4];
            let (s, co) = tilt.sin_cos();
            pic.front.push(Sprite::along(Shape::Stem, [c[0] - co * 7.0, c[1] - s * 7.0], [c[0] + co * 7.0, c[1] + s * 7.0], 1.35, [0.34 + 0.22 * self.fire, 0.19, 0.12], 1.0).with(0.9, 0.0));
        }
    }
}

fn draw_plant(p: &Plant, m: &Moment, warm: f32, out: &mut Vec<Sprite>) {
    let live = smoothstep(m.head + 10.0, m.head - 24.0, p.stalk.root[0]);
    let (pts, tip) = p.stalk.trace(1.0, 0.0);
    let tone = |c: Rgb, t: f32| {
        // Night blue ahead, evening light behind, fire light close to the flames.
        let night = mix_rgb(scale_rgb(c, 0.20), [0.045, 0.070, 0.115], 0.45);
        let day = mix_rgb(scale_rgb(c, 0.46 + 0.62 * t), [0.46, 0.30, 0.50], 0.10 * t);
        let base = mix_rgb(night, day, live);
        [base[0] + warm * 0.42 * c[0].max(0.2), base[1] + warm * 0.20 * c[1].max(0.2), base[2] + warm * 0.05]
    };
    let [rx, ry] = p.stalk.root;
    match p.growth {
        Growth::Tuft => {
            for k in 0..4 {
                let f = k as f32 - 1.5;
                let len = p.stalk.length * (1.0 - 0.15 * f.abs() - 0.2 * (p.look * 5.0 + f).fract().abs());
                let dir = tip * 0.4 + p.stalk.angle * 0.6 + f * 0.17;
                let root = [rx + f, ry];
                out.push(Sprite::along(Shape::Leaf, root, [root[0] + dir.cos() * len, root[1] + dir.sin() * len], 0.55 + len * 0.035, tone(p.tint, 0.4 + 0.2 * f.abs()), 1.0).with(0.05, f.signum()));
            }
        }
        Growth::Wheat => {
            for i in 0..JOINTS {
                out.push(Sprite::along(Shape::Stem, pts[i], pts[i + 1], 0.40, tone(scale_rgb(p.tint, 0.75), 0.5 + 0.1 * i as f32), 1.0).with(0.92, 0.0));
            }
            for k in 0..9 {
                let t = 0.62 + 0.38 * k as f32 / 8.0;
                let (at, next) = (along(&pts, t), along(&pts, t + 0.06));
                let side = if k % 2 == 0 { 0.52 } else { -0.52 };
                let dir = if t < 0.93 { (next[1] - at[1]).atan2(next[0] - at[0]) } else { tip } + side * (1.0 - 0.5 * (t - 0.62));
                let len = 3.5 - 1.1 * (t - 0.62);
                out.push(Sprite::along(Shape::Leaf, at, [at[0] + dir.cos() * len, at[1] + dir.sin() * len], 0.72, tone(p.tint, 0.95), 1.0).with(0.35, side.signum()));
            }
        }
        Growth::Dandelion { seeds } => {
            for i in 0..JOINTS {
                out.push(Sprite::along(Shape::Stem, pts[i], pts[i + 1], 0.36, tone([0.44, 0.52, 0.34], 0.7), 1.0).with(0.95, 0.0));
            }
            let c = pts[JOINTS];
            let r = 3.7 + 1.0 * p.look;
            out.push(Sprite::glow(c[0], c[1], r * 1.7, scale_rgb(tone([0.72, 0.76, 1.0], 0.5), 0.20 * seeds)));
            let n = 15;
            for k in 0..n {
                // Seeds fly off one by one.
                if (k as f32 * 0.618 + p.look).fract() > seeds {
                    continue;
                }
                let angle = tip + PI * (0.5 + k as f32) / n as f32 * 2.0;
                let depth = 0.72 + 0.28 * (k as f32 * 2.4 + p.look * 9.0).sin();
                let end = [c[0] + angle.cos() * r * depth, c[1] + angle.sin() * r * depth];
                out.push(Sprite::along(Shape::Stem, c, end, 0.15, tone(scale_rgb(p.tint, 0.60), 0.8), 0.55).with(1.0, 0.0));
                out.push(Sprite::round(Shape::Ball, end[0], end[1], 0.60, tone(p.tint, 0.92), 0.8));
            }
            out.push(Sprite::round(Shape::Ball, c[0], c[1], 0.8, tone([0.70, 0.56, 0.36], 0.8), 1.0).with(0.7, 0.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress_bar::audio::Listener;

    /// Whatever the width of the bar and the frame rate, also while time slows down after a pause:
    /// the strings swing in smooth arcs and come to rest.
    #[test]
    fn strings_ring_out_without_jagged_corners() {
        for w in [300.0, 368.0, 478.0, 800.0, 1550.0] {
            for fps in [240.0, 120.0, 60.0, 42.0, 30.0, 20.0] {
                let stage = Stage { w, up: 54.0, down: 26.0 };
                let mut meadow = Meadow::new(stage, w * 0.6, 0.3);
                let (mut listener, mut time) = (Listener::default(), 0.0);
                let mut worst = 0.0f32;
                while time < 6.0 {
                    let playing = time < 2.5;
                    let dt = if time < 4.5 { 1.0 / fps } else { (1.0 / fps) * (1.0 - (time - 4.5) / 1.6) };
                    time += dt;
                    listener.step(dt, false, playing, &Default::default(), &Default::default());
                    meadow.vibrate(&Moment { dt, time, stage, head: w * 0.6, audio: &listener.now, pointer: None, click: None });
                    for s in &meadow.strings {
                        let bends = s.y.windows(3).map(|y| (y[0] - 2.0 * y[1] + y[2]).abs()).sum::<f32>();
                        worst = worst.max(bends / ROW_LEN as f32);
                    }
                }
                let left = meadow.strings.iter().flat_map(|s| &s.y).fold(0.0f32, |m, y| m.max(y.abs()));
                assert!(worst < 0.35 && left < 0.5, "{w} pt at {fps} fps: bends {worst}, still {left}");
            }
        }
    }
}
