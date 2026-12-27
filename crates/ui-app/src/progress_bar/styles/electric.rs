//! 04 · Electronic: high voltage. Arcs climb between the posts until they tear off and strike again,
//! bolts branch out on every kick, and lightning roots run through the glass below the rail.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::progress_bar::scene::rng::{ease, lerp, noise3, scale_rgb, smoothstep, Rgb, Rng};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN};

/// Upper edge of the glass block below the rail.
const GLASS: f32 = -4.0;
const STRANDS: usize = 3;
const ORANGE: Rgb = [1.0, 0.46, 0.13];
const ICE: Rgb = [0.50, 0.78, 1.0];

/// One arc between two posts.
#[derive(Clone, Copy)]
struct Strand {
    height: f32,
    speed: f32,
    limit: f32,
    flash: f32,
    look: f32,
}

struct Span {
    from: f32,
    to: f32,
    strands: [Strand; STRANDS],
}

#[derive(Clone, Copy)]
struct Twig {
    a: [f32; 2],
    b: [f32; 2],
    /// Way the current has to run from the start.
    far: f32,
    width: f32,
}

/// Lightning grown into the glass below a post.
struct Root {
    x: f32,
    twigs: Vec<Twig>,
    pulses: Vec<(f32, f32)>, // age, power
}

struct Bolt {
    twigs: Vec<Twig>,
    age: f32,
    again: [f32; 2],
    power: f32,
}

struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    rgb: Rgb,
}

/// Orange data on its way through the circuit.
struct Packet {
    track: usize,
    x: f32,
    v: f32,
    size: usize,
    look: f32,
}

pub struct Electric {
    spans: Vec<Span>,
    roots: Vec<Root>,
    /// Circuit tracks as points from left to right.
    tracks: Vec<Vec<[f32; 2]>>,
    pads: Vec<[f32; 2]>,
    packets: Vec<Packet>,
    bolts: Vec<Bolt>,
    sparks: Vec<Spark>,
    lines: Vec<[[f32; 2]; ROW_LEN]>,
    rng: Rng,
}

impl Strand {
    fn new(rng: &mut Rng, k: usize) -> Self {
        let mut s = Self { height: 0.0, speed: 0.0, limit: 1.0, flash: 0.0, look: 0.0 };
        s.renew(rng, k);
        s.height = rng.unit() * s.limit;
        s
    }

    fn renew(&mut self, rng: &mut Rng, k: usize) {
        self.height = 0.0;
        self.look = rng.unit() * 900.0;
        // The first strand stays close to the rail, the others climb.
        (self.limit, self.speed) = if k == 0 { (5.5, rng.range(1.5, 5.0)) } else { (rng.range(13.0, 40.0), rng.range(9.0, 24.0)) };
    }
}

/// Grows a branching discharge from `from` in the direction `angle`.
fn branch(rng: &mut Rng, from: [f32; 2], angle: f32, length: f32, width: f32, wild: f32, aim: Option<[f32; 2]>) -> Vec<Twig> {
    let mut twigs = Vec::new();
    let mut open = vec![(from, angle, length, width, 0.0f32, 0)];
    while let Some((mut at, heading, length, width, start, depth)) = open.pop() {
        let mut gone = 0.0;
        let mut drift = 0.0;
        while gone < length && twigs.len() < 90 {
            let step = rng.range(2.2, 5.6);
            let straight = match aim.filter(|_| depth == 0) {
                Some(t) => (t[1] - at[1]).atan2(t[0] - at[0]),
                None => heading,
            };
            drift = drift * 0.55 + rng.normal() * wild;
            let a = straight + drift;
            let to = [at[0] + a.cos() * step, at[1] + a.sin() * step];
            let left = 1.0 - gone / length;
            twigs.push(Twig { a: at, b: to, far: start + gone, width: width * (0.35 + 0.65 * left) });
            gone += step;
            at = to;
            if depth < 3 && rng.chance(0.24) {
                let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
                open.push((at, a + side * rng.range(0.35, 1.0), length * left * rng.range(0.35, 0.75), width * 0.58, start + gone, depth + 1));
            }
        }
    }
    twigs
}

/// A thick root straight down to `floor` that sends fine ones out to both sides.
fn taproot(rng: &mut Rng, x: f32, floor: f32) -> Vec<Twig> {
    let mut twigs = Vec::new();
    let length = (GLASS - floor) * rng.range(0.72, 1.0);
    let (mut at, mut angle, mut gone) = ([x, GLASS], -FRAC_PI_2, 0.0);
    let mut side = if rng.chance(0.5) { 1.0 } else { -1.0 };
    while gone < length {
        let step = rng.range(1.5, 2.8);
        angle = lerp(angle, -FRAC_PI_2, 0.35) + rng.normal() * 0.24;
        let to = [at[0] + angle.cos() * step, (at[1] + angle.sin() * step).max(floor)];
        let left = 1.0 - gone / length;
        twigs.push(Twig { a: at, b: to, far: gone, width: 0.22 + 0.78 * left });
        gone += step;
        at = to;
        if rng.chance(0.9) {
            side = if rng.chance(0.85) { -side } else { side };
            let reach = rng.range(6.0, 23.0) * (0.45 + 0.55 * left);
            let lean = side * rng.range(0.62, 1.30);
            rootlet(rng, &mut twigs, at, lean, reach, 0.16 + 0.34 * left, gone, floor, true);
        }
    }
    twigs
}

/// A fine root that leaves `at` by `lean` from straight down and slowly turns that way.
#[allow(clippy::too_many_arguments)]
fn rootlet(rng: &mut Rng, twigs: &mut Vec<Twig>, mut at: [f32; 2], mut lean: f32, length: f32, width: f32, far: f32, floor: f32, splits: bool) {
    let mut gone = 0.0;
    while gone < length && at[1] > floor {
        let step = rng.range(1.8, 3.8);
        lean = lean * 0.95 + rng.normal() * 0.20;
        let to = [at[0] + lean.sin() * step, at[1] - lean.cos() * step];
        let left = 1.0 - gone / length;
        if to[1] < floor || to[1] > GLASS - 0.5 {
            break;
        }
        twigs.push(Twig { a: at, b: to, far: far + gone, width: width * (0.30 + 0.70 * left) });
        gone += step;
        at = to;
        if splits && rng.chance(0.30) {
            let turn = rng.signed().signum() * rng.range(0.35, 0.8);
            rootlet(rng, twigs, at, lean + turn, length * left * 0.6, width * 0.55, far + gone, floor, false);
        }
    }
}

impl Electric {
    pub fn new(stage: Stage, _head: f32, seed: f32) -> Self {
        let mut rng = Rng::new(seed, 43);
        let mut posts = vec![0.0];
        while *posts.last().expect("starts with one") < stage.w - 30.0 {
            let next = posts.last().expect("starts with one") + rng.range(34.0, 78.0);
            posts.push(next.min(stage.w));
        }
        let spans = posts.windows(2).map(|p| Span { from: p[0], to: p[1], strands: std::array::from_fn(|k| Strand::new(&mut rng, k)) }).collect();
        let roots = posts.iter().map(|&x| {
            let mut twigs = taproot(&mut rng, x, 3.5 - stage.down);
            // The glass ends at both sides as well.
            twigs.retain(|t| t.b[0] > -3.0 && t.b[0] < stage.w + 3.0);
            Root { x, twigs, pulses: Vec::new() }
        }).collect();

        let mut pads = Vec::new();
        let tracks = [-7.5f32, -12.0, -16.5, -20.5].iter().map(|&level| {
            let (mut x, mut y) = (rng.range(-3.0, 12.0), level);
            let mut track = vec![[x, y]];
            while x < stage.w + 2.0 {
                x += rng.range(9.0, 52.0);
                track.push([x, y]);
                if rng.chance(0.3) {
                    pads.push([x, y]);
                }
                let to = (level + rng.signed() * 2.6).clamp(-stage.down + 4.0, GLASS - 2.0);
                x += (to - y).abs();
                y = to;
                track.push([x, y]);
            }
            track
        }).collect();
        Self {
            spans, roots, tracks, pads, packets: Vec::new(), bolts: Vec::new(), sparks: Vec::new(),
            lines: vec![[[0.0; 2]; ROW_LEN]; STRANDS], rng,
        }
    }

    fn sparkle(&mut self, x: f32, y: f32, n: usize, power: f32, rgb: Rgb) {
        for _ in 0..n {
            let a = self.rng.range(0.15, PI - 0.15);
            let v = self.rng.range(35.0, 150.0) * power;
            let life = self.rng.range(0.25, 0.9);
            self.sparks.push(Spark { x, y, vx: a.cos() * v, vy: a.sin() * v, age: 0.0, life, rgb });
        }
    }

    fn strike(&mut self, from: [f32; 2], angle: f32, length: f32, power: f32, aim: Option<[f32; 2]>) {
        if self.bolts.len() > 26 {
            return;
        }
        let twigs = branch(&mut self.rng, from, angle, length, 0.75 + 0.55 * power, 0.42, aim);
        let first = self.rng.range(0.04, 0.10);
        self.bolts.push(Bolt { twigs, age: 0.0, again: [first, first + self.rng.range(0.03, 0.12)], power });
    }

    fn hear(&mut self, m: &Moment) {
        let a = m.audio;
        let density = (m.head / 350.0).clamp(0.3, 4.4);
        if a.kick || (a.beat && a.bass > 0.55) {
            let force = 0.35 + 0.65 * a.bass * (0.3 + 0.7 * a.loud);
            for _ in 0..(1.6 * density * force).ceil() as usize {
                let near = self.rng.unit() * m.head;
                let x = self.post_near(near, m.head);
                let (angle, length) = (FRAC_PI_2 + self.rng.signed() * 0.8, self.rng.range(20.0, 46.0) * (0.45 + 0.7 * force));
                self.strike([x, 2.0], angle, length, force, None);
                self.sparkle(x, 3.0, 4 + (8.0 * force) as usize, 0.6 + 0.5 * force, ORANGE);
            }
            // The charge runs from the playhead back through the roots.
            for r in &mut self.roots {
                if r.x < m.head {
                    r.pulses.push((-(m.head - r.x) / 950.0, force));
                }
            }
        } else if a.snare {
            let x = self.rng.unit() * m.head;
            self.sparkle(x, 2.0, 7, 0.8, [0.75, 0.90, 1.0]);
        }
        if a.drop > 0.0 {
            let n = 2 + (2.0 * density) as usize;
            for i in 0..n {
                let near = self.rng.unit() * m.head;
                let x = if i == 0 { m.head } else { self.post_near(near, m.head) };
                let from = [x + self.rng.signed() * 34.0, m.stage.up + 4.0];
                self.strike(from, -FRAC_PI_2, 72.0, 1.0 + 0.4 * a.drop, Some([x, 3.0]));
                self.sparkle(x, 4.0, 22, 1.25, ORANGE);
            }
            for r in self.roots.iter_mut().filter(|r| r.x < m.head) {
                r.pulses.push((0.0, 1.6));
            }
        }
        if let Some(x) = m.click {
            self.strike([x, m.stage.up + 4.0], -FRAC_PI_2, 70.0, 1.1, Some([x, 2.0]));
            self.sparkle(x, 4.0, 18, 1.1, ORANGE);
        } else if let Some(p) = m.pointer.filter(|p| p.x < m.head && p.y > 3.0) {
            // Like a plasma globe: the current likes a hand.
            if self.rng.rate(5.0, m.dt) {
                let x = self.post_near(p.x, m.head);
                self.strike([x, 1.0], 0.9, 60.0, 0.45, Some([p.x, p.y]));
            }
        }
    }

    /// The post closest to `x` that already carries current.
    fn post_near(&self, x: f32, head: f32) -> f32 {
        self.roots.iter().map(|r| r.x).filter(|r| *r <= head).min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs())).unwrap_or(0.0)
    }

    fn climb(&mut self, m: &Moment) {
        let a = m.audio;
        let heat = 0.30 + 1.15 * a.loud * (0.4 + 0.6 * a.mid) + 0.8 * a.flash;
        let mut torn = Vec::new();
        for s in &mut self.spans {
            if s.from > m.head {
                continue;
            }
            for (k, st) in s.strands.iter_mut().enumerate() {
                st.height += st.speed * heat * m.dt;
                st.flash *= (-m.dt / 0.13).exp();
                // Sometimes an arc gives up early, on a beat most of all.
                let early = k > 0 && st.height > 8.0 && (a.beat && self.rng.chance(0.25));
                if st.height > st.limit || early {
                    if k > 0 {
                        torn.push((s.from, s.to.min(m.head), st.height, st.look));
                    }
                    st.renew(&mut self.rng, k);
                    st.flash = 1.0;
                }
            }
        }
        for (from, to, height, look) in torn {
            // The broken arc floats off and dies while the new one already burns below.
            let n = ((to - from) / 5.0).ceil().max(2.0) as usize;
            let point = |i: usize| {
                let x = lerp(from, to, i as f32 / n as f32);
                [x, height * arch(i as f32 / n as f32) + crackle(x, m.time, look) * 2.0]
            };
            if to - from > 8.0 && self.bolts.len() < 30 {
                let twigs = (0..n).map(|i| Twig { a: point(i), b: point(i + 1), far: 0.0, width: 0.55 }).collect();
                self.bolts.push(Bolt { twigs, age: 0.03, again: [9.0; 2], power: 0.42 });
            }
            let x = if self.rng.chance(0.5) { from } else { to };
            self.sparkle(x, 2.0, 3 + (6.0 * a.loud) as usize, 0.55, ORANGE);
            if let Some(r) = self.roots.iter_mut().find(|r| r.x == from) {
                r.pulses.push((0.0, 0.5));
            }
        }
    }

    /// Writes the course of all arcs as (height, brightness) along the bar.
    fn trace(&mut self, m: &Moment) {
        let a = m.audio;
        let nervous = 0.45 + 0.75 * a.high + 0.55 * a.loud;
        let mut span = 0;
        for i in 0..ROW_LEN {
            let x = (i as f32 + 0.5) / ROW_LEN as f32 * m.stage.w;
            while span + 1 < self.spans.len() && self.spans[span].to < x {
                span += 1;
            }
            let s = &self.spans[span];
            let end = s.to.min(m.head.max(s.from + 1.0));
            let t = ((x - s.from) / (end - s.from)).clamp(0.0, 1.0);
            for (k, st) in s.strands.iter().enumerate() {
                let bow = arch(t);
                let shake = crackle(x, m.time, st.look) * (1.6 + 0.085 * st.height) * nervous * bow.sqrt();
                let mut y = st.height * bow + shake;
                if let Some(p) = m.pointer {
                    let d = (x - p.x) / 15.0;
                    y += (p.y.clamp(-3.0, 40.0) - y) * 0.75 * (-d * d).exp() * bow.sqrt();
                }
                let fade = if k == 0 { 1.0 } else { 0.35 + 0.65 * smoothstep(st.limit, st.limit * 0.45, st.height) };
                let power = [0.55 + 0.55 * a.bass, 0.22 + 0.80 * a.loud, 0.10 + 0.90 * a.mid * a.loud][k];
                let flicker = 0.82 + 0.18 * noise3(m.time * 31.0, st.look, k as f32);
                self.lines[k][i] = [y, (power * fade + 0.9 * st.flash) * flicker];
            }
        }
    }

    fn track_y(&self, track: usize, x: f32) -> f32 {
        let t = &self.tracks[track];
        let i = t.partition_point(|p| p[0] < x).clamp(1, t.len() - 1);
        let (a, b) = (t[i - 1], t[i]);
        lerp(a[1], b[1], ((x - a[0]) / (b[0] - a[0]).max(0.01)).clamp(0.0, 1.0))
    }

    fn compute(&mut self, m: &Moment) {
        let busy = 1.2 + 9.0 * m.audio.high * (0.3 + 0.7 * m.audio.loud);
        if self.rng.rate(busy * (m.stage.w / 350.0), m.dt) && self.packets.len() < 220 {
            let r = &mut self.rng;
            self.packets.push(Packet { track: r.below(4), x: r.range(-4.0, m.stage.w * 0.95), v: r.range(45.0, 150.0), size: 2 + r.below(5), look: r.unit() });
        }
        for p in &mut self.packets {
            p.x += p.v * (0.6 + 0.8 * m.audio.loud) * m.dt;
            p.look -= m.dt * 0.55;
        }
        let w = m.stage.w;
        self.packets.retain(|p| p.x < w && p.look > -0.6);
    }
}

/// Shape of an arc between two posts: steep at the ends, broad on top.
fn arch(t: f32) -> f32 {
    (4.0 * t * (1.0 - t)).max(0.0).powf(0.62)
}

/// Jagged noise that jumps to a new shape many times a second, like a spark does.
fn crackle(x: f32, time: f32, look: f32) -> f32 {
    let f = time * 19.0 + look;
    let shape = |n: f32| noise3(x * 0.115, n * 7.31, look) * 0.75 + noise3(x * 0.37, n * 3.17, look + 5.0) * 0.55 + noise3(x * 0.95, n * 5.7, 2.0) * 0.28;
    lerp(shape(f.floor()), shape(f.floor() + 1.0), smoothstep(0.55, 1.0, f.fract()))
}

impl Scene for Electric {
    fn step(&mut self, m: &Moment) {
        self.hear(m);
        self.climb(m);
        self.trace(m);
        self.compute(m);
        for b in &mut self.bolts {
            b.age += m.dt;
        }
        self.bolts.retain(|b| b.age < 0.42);
        for r in &mut self.roots {
            r.pulses.iter_mut().for_each(|p| p.0 += m.dt);
            r.pulses.retain(|p| p.0 < 0.8);
            if r.pulses.len() > 8 {
                r.pulses.remove(0);
            }
        }
        for s in &mut self.sparks {
            s.age += m.dt;
            s.vy -= 260.0 * m.dt;
            s.x += s.vx * m.dt;
            s.y += s.vy * m.dt;
            if s.y < GLASS + 1.0 && s.vy < 0.0 {
                s.y = GLASS + 1.0;
                s.vy *= -0.46;
                s.vx *= 0.72;
            }
            ease(&mut s.vx, 0.0, 1.4, m.dt);
        }
        self.sparks.retain(|s| s.age < s.life);
        if self.sparks.len() > 700 {
            self.sparks.drain(..self.sparks.len() - 700);
        }
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let a = m.audio;
        for (k, line) in self.lines.iter().enumerate() {
            for (cell, [y, b]) in pic.row_mut(k).iter_mut().zip(line) {
                *cell = [*y, *b, 0.0, 0.0];
            }
        }
        pic.knobs[0] = [GLASS, 0.0, 0.0, 0.0];

        // Circuit: asleep ahead of the playhead, under power behind it.
        for track in &self.tracks {
            for p in track.windows(2) {
                let live = smoothstep(m.head + 12.0, m.head - 12.0, p[0][0]);
                let c = scale_rgb([0.16, 0.42, 0.55], 0.34 + 0.36 * live * (0.5 + a.loud));
                pic.front.push(Sprite::along(Shape::Stem, p[0], p[1], 0.30, c, 0.35).with(1.0, 0.0));
            }
        }
        for p in &self.pads {
            let live = smoothstep(m.head + 12.0, m.head - 12.0, p[0]);
            pic.front.push(Sprite::round(Shape::Ring, p[0], p[1], 1.5, scale_rgb([0.22, 0.52, 0.64], 0.40 + 0.5 * live), 0.4).with(0.42, 0.0));
        }
        for p in &self.packets {
            let shine = smoothstep(-0.6, -0.2, p.look);
            for i in 0..p.size {
                let x = p.x - i as f32 * 2.3;
                let y = self.track_y(p.track, x);
                let k = shine * (1.0 - i as f32 / (p.size as f32 + 1.0)) * if (i * 7 + p.size) % 3 == 1 { 0.45 } else { 1.0 };
                pic.front.push(Sprite::along(Shape::Beam, [x - 0.7, y], [x + 0.7, y], 0.75, ORANGE, 0.0).with(1.35 * k, 1.35 * k));
            }
        }

        for r in &self.roots {
            let live = smoothstep(m.head + 3.0, m.head - 10.0, r.x);
            let base = 0.07 + live * (0.20 + 0.40 * a.loud);
            for t in &r.twigs {
                let run: f32 = r.pulses.iter().map(|(age, power)| {
                    let d = (t.far - age * 95.0) / 6.5;
                    power * (-d * d).exp() * (1.0 - 0.9 * (age / 0.8).clamp(0.0, 1.0))
                }).sum();
                // The trunk carries most of the current: white hot there, faint blue at the tips.
                let k = (base * 0.55 + 1.15 * run.min(1.3) * live) * (0.20 + 0.80 * t.width);
                let hot = run.min(1.0) * t.width;
                let c = [lerp(0.38, 0.88, hot) * k, lerp(0.68, 0.96, hot) * k, k];
                pic.front.push(Sprite::along(Shape::Arc, t.a, t.b, 1.1 + 2.3 * t.width + 1.4 * hot, c, 0.0).with(0.05 + 0.13 * t.width, 0.0));
            }
        }
        for r in &self.roots {
            // Posts: a ceramic foot with a metal ball that glows when an arc sits on it.
            let live = smoothstep(m.head + 2.0, m.head - 4.0, r.x);
            pic.front.push(Sprite::along(Shape::Stem, [r.x, GLASS], [r.x, -0.2], 1.15, [0.20, 0.25, 0.32], 1.0).with(0.75, 0.0));
            pic.front.push(Sprite::round(Shape::Ball, r.x, 0.6, 1.9, scale_rgb([0.62, 0.74, 0.86], 0.45 + 0.75 * live), 1.0).with(1.0, 0.0));
            pic.front.push(Sprite::glow(r.x, 0.6, 9.0, scale_rgb(ICE, live * (0.20 + 0.55 * a.pulse))));
        }
        for b in &self.bolts {
            let hit = |at: f32, tau: f32| if b.age >= at { (-(b.age - at) / tau).exp() } else { 0.0 };
            let k = b.power * (hit(0.0, 0.055) + 0.75 * hit(b.again[0], 0.05) + 0.55 * hit(b.again[1], 0.06));
            let after = b.power * 0.55 * (1.0 - b.age / 0.42).max(0.0).powf(1.5);
            // Hot air carries the dying channel upwards.
            let rise = 26.0 * b.age;
            for t in &b.twigs {
                let w = 1.6 + 2.6 * t.width;
                let (from, to) = ([t.a[0], t.a[1] + rise * b.age], [t.b[0], t.b[1] + rise * b.age]);
                if k > 0.03 {
                    let thin = 0.55 + 0.45 * t.width;
                    pic.front.push(Sprite::along(Shape::Arc, from, to, w, [0.55 * k * thin, 0.80 * k * thin, k * thin], 0.0).with(0.13, 0.0));
                } else {
                    pic.front.push(Sprite::along(Shape::Arc, from, to, w, scale_rgb([0.50, 0.30, 1.0], after), 0.0).with(0.0, 0.0));
                }
            }
        }
        for s in &self.sparks {
            let k = 1.0 - s.age / s.life;
            let tail = 0.022;
            pic.front.push(Sprite::along(Shape::Streak, [s.x - s.vx * tail, s.y - s.vy * tail], [s.x, s.y], 0.55 + 0.25 * k, scale_rgb(s.rgb, k * 1.1), 0.0));
        }
        // Target marks around the playhead; a drop knocks them out of place.
        let (rx, ry) = (8.5 + 2.5 * a.pulse, 13.0 + 1.5 * a.pulse);
        for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let jolt = a.flash * noise3(m.time * 40.0, sx, sy) * 5.0;
            let c = [m.head + sx * rx + jolt, sy * ry];
            let k = scale_rgb(ORANGE, 0.55 + 0.45 * a.pulse);
            pic.front.push(Sprite::along(Shape::Beam, c, [c[0] - sx * 3.0, c[1]], 0.42, k, 0.0).with(1.0, 1.0));
            pic.front.push(Sprite::along(Shape::Beam, c, [c[0], c[1] - sy * 3.0], 0.42, k, 0.0).with(1.0, 1.0));
        }
    }
}
