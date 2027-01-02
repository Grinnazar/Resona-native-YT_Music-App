//! The star carrier: a wanderer gallops on the star horse along five shining lines. Where they have
//! been, a printed night comes through: snow, golden dunes, a pink evening and a red land. The star
//! animals of the story stand above as signs and light up one after the other.

use std::f32::consts::TAU;

use super::parade::{land, Parade, Row, LANDS};
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, scale_rgb, smoothstep, Rgb, Rng, Spring};
use crate::progress_bar::scene::sheet::{Sheet, Stand};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN, SIDE};
use crate::tale::heavens::spirits::Spirit;

/// The upper one of the five lines, and how far they are apart.
const LINE: f32 = -6.0;
const STEP: f32 = 2.7;
/// Trees and houses, what is in front of them, and somebody now and then.
const ROWS: [Row; 3] = [
    Row { names: ["snow", "dome", "house", "thorn"], gap: (17.0, 40.0) },
    Row { names: ["snow", "dome", "cloud", "thorn"], gap: (46.0, 96.0) },
    Row { names: ["deer", "fox", "puff", "fox"], gap: (110.0, 240.0) },
];
const GOLD: Rgb = [1.0, 0.86, 0.55];
/// Lights of the four worlds.
const LIGHT: [Rgb; LANDS] = [[1.0, 0.96, 0.85], [1.0, 0.89, 0.63], [1.0, 0.84, 0.58], [1.0, 0.70, 0.42]];
const SIGNS: [Spirit; 8] = [Spirit::Fox, Spirit::Deer, Spirit::Koi, Spirit::Horse, Spirit::Owl, Spirit::Whale, Spirit::Dragon, Spirit::Hunter];

struct Note {
    x: f32,
    /// Which of the lines it sits on, from the middle.
    line: f32,
    look: f32,
}

struct Spark {
    at: [f32; 2],
    v: [f32; 2],
    age: f32,
    life: f32,
    size: f32,
    heavy: f32,
}

struct Comet {
    at: [f32; 2],
    v: [f32; 2],
    size: f32,
}

struct Crane {
    at: [f32; 2],
    speed: f32,
    flap: f32,
}

pub struct Stars {
    way: Parade,
    walked: f32,
    speed: f32,
    run: f32,
    /// Height above the lines and the speed upwards while the horse leaps.
    air: Option<[f32; 2]>,
    tilt: Spring,
    /// Points the lantern has passed, with their age.
    trail: Vec<([f32; 2], f32)>,
    notes: Vec<Note>,
    sparks: Vec<Spark>,
    comets: Vec<Comet>,
    cranes: Vec<Crane>,
    /// The dragon that comes with a drop.
    wyrm: Option<f32>,
    /// How brightly each sign shines.
    signs: [f32; SIGNS.len()],
    ring: f32,
    last_head: f32,
    sheet: &'static Sheet,
    rng: Rng,
}

impl Stars {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let sheet = Sheet::stars();
        let mut rng = Rng::new(seed, 10);
        let way = Parade::new(sheet, &ROWS, 0.75, &mut rng, stage.w, head);
        let mut notes = Vec::new();
        let mut x = -SIDE;
        while x < stage.w + SIDE {
            notes.push(Note { x, line: (rng.signed() * 2.4).round(), look: rng.unit() });
            x += rng.range(22.0, 58.0);
        }
        Self {
            way,
            walked: 0.0,
            speed: 0.0,
            run: 0.0,
            air: None,
            tilt: Spring::default(),
            trail: Vec::new(),
            notes,
            sparks: Vec::new(),
            comets: Vec::new(),
            cranes: Vec::new(),
            wyrm: None,
            signs: std::array::from_fn(|i| if sign_at(i, stage.w) < head { 1.0 } else { 0.0 }),
            ring: 0.0,
            last_head: head,
            sheet,
            rng,
        }
    }

    /// How far the lines swing at `x`.
    fn swing(m: &Moment, x: f32) -> f32 {
        let u = (x / m.stage.w).clamp(0.0, 1.0);
        let wave = m.audio.wave[(u * (m.audio.wave.len() - 1) as f32) as usize];
        2.4 * noise1(x * 0.011 + m.time * 0.8) + 0.9 * noise1(x * 0.035 + m.time * 1.7) + 1.5 * wave * m.audio.loud
    }

    fn spray(&mut self, at: [f32; 2], count: usize, force: f32) {
        for _ in 0..count {
            let r = &mut self.rng;
            let angle = r.range(0.15, 3.0);
            let v = force * r.range(0.25, 1.0);
            self.sparks.push(Spark { at, v: [angle.cos() * v, angle.sin() * v], age: 0.0, life: r.range(0.35, 1.0), size: r.range(0.5, 1.2), heavy: 130.0 });
        }
    }

    fn ride(&mut self, m: &Moment) {
        let a = m.audio;
        let pace = if a.loud < 0.02 { 0.0 } else { 18.0 + 40.0 * a.loud * (0.6 + 0.4 * a.heat) };
        ease(&mut self.speed, pace, 0.3, m.dt);
        let way = self.speed * m.dt;
        self.walked += way;
        if self.air.is_none() {
            self.run += way / 36.0;
        }
        if (m.head - self.last_head).abs() > 30.0 {
            self.trail.clear();
            self.ring = 1.0;
        }
        self.last_head = m.head;
        self.ring *= (-m.dt / 0.5).exp();

        if let Some([h, v]) = &mut self.air {
            *v -= 300.0 * m.dt;
            *h += *v * m.dt;
            if *h <= 0.0 {
                self.air = None;
                let y = LINE + Self::swing(m, m.head);
                self.spray([m.head, y], 10, 70.0);
            }
        } else if self.speed > 8.0 && (a.drop > 0.0 || (a.kick && self.rng.chance(0.10 + 0.25 * a.loud))) {
            self.air = Some([0.1, self.rng.range(62.0, 92.0)]);
        }
        let ahead = (Self::swing(m, m.head + 14.0) - Self::swing(m, m.head - 14.0)) / 28.0;
        let lean = self.air.map_or(ahead, |[_, v]| ahead + v * 0.0034);
        self.tilt.step(lean.clamp(-0.4, 0.4), 3.0, 0.7, m.dt);
        if self.air.is_none() && self.speed > 8.0 && self.rng.rate(0.35 * self.speed, m.dt) {
            let r = &mut self.rng;
            let at = [m.head + r.signed() * 16.0, LINE + Self::swing(m, m.head)];
            let v = [-r.range(14.0, 46.0), r.range(6.0, 40.0)];
            self.sparks.push(Spark { at, v, age: 0.0, life: r.range(0.25, 0.7), size: r.range(0.35, 0.8), heavy: 110.0 });
        }

        let lamp = self.lamp(m);
        for p in &mut self.trail {
            p.0[0] -= (self.speed + 26.0) * m.dt;
            p.1 += m.dt;
        }
        self.trail.retain(|p| p.1 < 1.5);
        if self.trail.first().is_none_or(|p| lamp[0] - p.0[0] > 2.2) {
            self.trail.insert(0, (lamp, 0.0));
        }
    }

    /// Hooves of the horse.
    fn seat(&self, m: &Moment) -> f32 {
        LINE + Self::swing(m, m.head) + self.air.map_or(0.0, |a| a[0]) - 0.6
    }

    fn lamp(&self, m: &Moment) -> [f32; 2] {
        let (sin, cos) = self.tilt.x.sin_cos();
        let (x, y) = (7.0, 34.0);
        [m.head + x * cos - y * sin, self.seat(m) + x * sin + y * cos]
    }

    fn sky(&mut self, m: &Moment) {
        let (a, w, dt) = (m.audio, m.stage.w, m.dt);
        for n in &mut self.notes {
            n.x -= self.speed * dt;
            if n.x < -SIDE - 6.0 {
                n.x += w + 2.0 * SIDE + 12.0;
                n.line = (self.rng.signed() * 2.4).round();
            }
        }
        for s in &mut self.sparks {
            s.age += dt;
            s.v[1] -= s.heavy * dt;
            s.at[0] += s.v[0] * dt;
            s.at[1] += s.v[1] * dt;
        }
        self.sparks.retain(|s| s.age < s.life);
        if (a.beat || a.drop > 0.0) && self.comets.len() < 7 {
            for _ in 0..if a.drop > 0.0 { 6 } else { usize::from(self.rng.chance(0.3 + 0.5 * a.loud)) } {
                let r = &mut self.rng;
                let at = [r.range(0.15, 1.1) * w, m.stage.up + r.range(0.0, 20.0)];
                self.comets.push(Comet { at, v: [-r.range(120.0, 230.0), -r.range(34.0, 80.0)], size: r.range(0.6, 1.2) });
            }
        }
        for c in &mut self.comets {
            c.at[0] += c.v[0] * dt;
            c.at[1] += c.v[1] * dt;
        }
        self.comets.retain(|c| c.at[1] > -4.0 && c.at[0] > -40.0);
        if self.cranes.is_empty() && m.head > 90.0 && self.rng.rate(0.05, dt) {
            let y = self.rng.range(24.0, 34.0);
            for i in 0..3 + self.rng.below(3) as i32 {
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let back = ((i + 1) / 2) as f32;
                self.cranes.push(Crane { at: [-20.0 - 15.0 * back, y - side * 5.0 * back], speed: 30.0, flap: self.rng.unit() });
            }
        }
        for c in &mut self.cranes {
            c.at[0] += c.speed * dt;
            c.flap += dt * 1.4;
        }
        let end = m.head - 6.0;
        self.cranes.retain(|c| c.at[0] < end);
        if a.drop > 0.35 && self.wyrm.is_none() {
            self.wyrm = Some(-60.0);
        }
        if let Some(x) = &mut self.wyrm {
            *x += (w / 3.6 + 70.0) * dt;
            let at = [*x - 30.0, 20.0 + 8.0 * noise1(*x * 0.05)];
            self.sparks.push(Spark { at, v: [-20.0, 0.0], age: 0.0, life: 0.8, size: 0.8, heavy: 24.0 });
            if *x > w + 70.0 {
                self.wyrm = None;
            }
        }
        for (i, k) in self.signs.iter_mut().enumerate() {
            let on = sign_at(i, w) < m.head;
            if on && *k < 0.05 {
                // For a moment it is much brighter.
                *k = 2.2;
            }
            ease(k, if on { 1.0 } else { 0.0 }, 0.6, dt);
        }
    }
}

/// Where the `i`-th sign stands.
fn sign_at(i: usize, w: f32) -> f32 {
    (i as f32 + 0.5 + 0.24 * (hash(i as i32 * 31 + 5) - 0.5)) / SIGNS.len() as f32 * w
}

impl Scene for Stars {
    fn step(&mut self, m: &Moment) {
        self.ride(m);
        let awake = self.way.step(self.speed * m.dt * 0.8, m, &mut self.rng);
        for (x, _) in awake.into_iter().take(8) {
            self.spray([x, LINE + 3.0], 3, 40.0);
        }
        self.sky(m);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let (a, w) = (m.audio, m.stage.w);
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            let u = (i as f32 + 0.5) / ROW_LEN as f32;
            *cell = [Self::swing(m, u * w), a.band(u), 0.0, 0.0];
        }
        pic.knobs[0] = [LINE, self.walked, self.ring, STEP];
        pic.knobs[1] = [m.head + 4.0, 15.0, 0.0, 0.0];

        let out = &mut pic.front;
        let star = |out: &mut Vec<Sprite>, x: f32, y: f32, size: f32, c: Rgb| out.push(Sprite::round(Shape::Star, x, y, size, c, 0.0).with(2.2, 0.0));

        // The signs: faint ahead, bright where the song has been. There is no room for all of them in
        // a short bar.
        let every = if w < 420.0 { 2 } else { 1 };
        for (i, who) in SIGNS.into_iter().enumerate().step_by(every) {
            let (points, links) = who.chart();
            let (x, y, size) = (sign_at(i, w), 32.0 + 4.0 * noise1(i as f32 * 3.3 + m.time * 0.1), 10.0);
            let k = 0.16 + 0.62 * self.signs[i];
            let c = LIGHT[land(x, w)];
            let at = |p: (f32, f32)| [x + p.0 * size * 1.15, y + p.1 * size];
            for &(p, q) in links {
                out.push(Sprite::along(Shape::Beam, at(points[p]), at(points[q]), 0.8, scale_rgb(c, 0.75 * k), 0.0).with(0.9, 0.9));
            }
            for (n, &p) in points.iter().enumerate() {
                let ear = a.band(hash(n as i32 * 7 + i as i32 * 41));
                let [px, py] = at(p);
                star(out, px, py, (0.8 + 0.8 * ear) * (0.8 + 0.4 * hash(n as i32)), scale_rgb(c, k * (0.7 + 0.8 * ear)));
            }
        }

        for c in &self.comets {
            let k = 0.055;
            out.push(Sprite::along(Shape::Streak, [c.at[0] - c.v[0] * k * 3.0, c.at[1] - c.v[1] * k * 3.0], c.at, c.size, scale_rgb(GOLD, 0.8), 0.0));
        }
        for (i, name) in ["balloon0", "balloon1", "balloon2"].into_iter().enumerate() {
            // They hang above the pink evening.
            let x = w * (0.545 + 0.085 * i as f32) + 6.0 * noise1(m.time * 0.1 + i as f32 * 9.0);
            let k = smoothstep(m.head - 4.0, m.head - 40.0, x);
            let y = 12.0 + 6.0 * noise1(m.time * 0.23 + i as f32 * 4.0) - 26.0 * (1.0 - k) + [4.0, -5.0, 1.0][i];
            if k > 0.01 {
                out.push(self.sheet.get(name).sprite(x, y, Stand { size: 0.8 - 0.14 * i as f32, tint: [k; 3], solid: k, turn: 0.06 * noise1(m.time * 0.5 + i as f32), ..Stand::default() }));
            }
        }
        for t in (0..ROWS.len()).flat_map(|n| self.way.things.iter().filter(move |t| t.row == n)) {
            let k = t.up.x.min(1.0);
            if k < 0.02 {
                continue;
            }
            let front = t.row > 0;
            // Every one listens to its own part of the music and stretches when it sounds.
            let ear = a.band(t.look);
            let y = LINE + if front { -0.5 } else { 4.5 } + 1.8 * noise1(t.look * 40.0);
            let size = if front { 1.0 } else { 0.70 } * (0.85 + 0.3 * hash((t.look * 9e3) as i32)) * if t.land == 2 { 0.85 } else { 1.0 };
            let up = (0.55 + 0.45 * t.up.x) * (1.0 + 0.10 * ear);
            let tone = if front { 1.0 } else { 0.78 } * k * (0.86 + 0.24 * ear);
            out.push(t.cut.sprite(t.x, y, Stand { size, up, turn: t.turn.x * 0.6, flip: t.look * 7.0 % 1.0 > 0.5 && t.row < 2, tint: [tone; 3], solid: k }));
        }
        // The whale keeps to the evening sky.
        let (from, to) = (0.50 * w, (0.74 * w).min(m.head - 34.0));
        if to > from {
            let k = smoothstep(0.0, 40.0, to - from);
            let x = lerp(from, to, 0.5 + 0.45 * (m.time * 0.05).sin());
            let cut = self.sheet.get(&format!("whale{}", (m.time * 2.2) as usize % 8));
            let left = (m.time * 0.05).cos() < 0.0;
            out.push(cut.sprite(x, 27.0 + 3.0 * (m.time * 0.6).sin(), Stand { size: 0.72, flip: left, tint: [k; 3], solid: k, turn: 0.10 * (m.time * 0.6).cos(), ..Stand::default() }));
        }
        for c in &self.cranes {
            let k = smoothstep(m.head - 6.0, m.head - 40.0, c.at[0]);
            out.push(self.sheet.get(&format!("crane{}", (c.flap * 6.0) as usize % 6)).sprite(c.at[0], c.at[1], Stand { size: 0.9, tint: [k; 3], solid: k, ..Stand::default() }));
        }

        for n in &self.notes {
            let y = LINE - 2.0 * STEP + n.line * STEP + Self::swing(m, n.x);
            let played = smoothstep(m.head + 4.0, m.head - 8.0, n.x);
            let ear = a.band(n.look);
            let c = scale_rgb(LIGHT[land(n.x, w)], lerp(0.30, 0.92, played) * (0.9 + 0.3 * ear));
            let up = if n.line > 0.0 { -1.0 } else { 1.0 };
            if played > 0.1 {
                out.push(Sprite::glow(n.x, y, 6.0 + 7.0 * ear, scale_rgb(c, 0.45 * played * (0.3 + ear))));
            }
            out.push(Sprite::along(Shape::Stem, [n.x + 1.5 * up, y], [n.x + 1.5 * up, y + 8.5 * up], 0.32, c, 1.0).with(1.0, 0.0));
            out.push(Sprite::along(Shape::Ball, [n.x - 1.9, y - 0.6], [n.x + 1.9, y + 0.6], 1.35 + 0.35 * ear, c, 1.0));
        }

        if let Some(x) = self.wyrm {
            let y = 24.0 + 6.0 * (x * 0.021).sin();
            out.push(Sprite::glow(x + 14.0, y, 50.0, [0.24, 0.08, 0.03]));
            out.push(self.sheet.get(&format!("wyrm{}", (m.time * 9.0) as usize % 8)).sprite(x, y, Stand { size: 0.95, turn: 0.12 * (x * 0.021).cos(), ..Stand::default() }));
        }

        // A ribbon of light stays behind in the air.
        for (i, p) in self.trail.windows(2).enumerate() {
            let k = 1.0 - p[0].1 / 1.5;
            let wave = 2.0 * noise1(m.time * 3.0 - i as f32 * 0.14) * (1.0 - k);
            for (j, c) in [GOLD, [0.98, 0.46, 0.42], [0.42, 0.55, 1.0]].into_iter().enumerate() {
                let off = (1.0 - j as f32) * 1.9 + wave;
                let at = |q: [f32; 2]| [q[0], q[1] + off];
                out.push(Sprite::along(Shape::Beam, at(p[1].0), at(p[0].0), 0.75 * k + 0.25, scale_rgb(c, 0.62 * k), 0.0).with(1.0, 1.0));
            }
        }
        for s in &self.sparks {
            let k = 1.0 - s.age / s.life;
            star(out, s.at[0], s.at[1], s.size * (0.5 + 0.7 * k), scale_rgb(GOLD, k));
        }
        let frame = if self.air.is_some() { 3 } else { (self.run * 10.0) as usize % 10 };
        let y = self.seat(m);
        out.push(self.sheet.get(&format!("ride{frame}")).sprite(m.head, y, Stand { size: 0.94, turn: self.tilt.x, ..Stand::default() }));
        let lamp = self.lamp(m);
        let shine = 0.55 + 0.35 * a.pulse;
        out.push(Sprite::glow(lamp[0], lamp[1], 15.0 + 7.0 * a.pulse, scale_rgb(GOLD, shine)));
        out.push(Sprite::round(Shape::Star, lamp[0], lamp[1], 1.5, scale_rgb(GOLD, 0.9 + 0.5 * a.pulse), 0.0).with(3.0 + 2.0 * (m.time * 0.7 * TAU).sin() * a.high, 0.0));
    }
}
