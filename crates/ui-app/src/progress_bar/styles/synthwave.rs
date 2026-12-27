//! 08 · Synthwave: a laser that carries the real waveform, a sun that travels with the playhead and
//! mountains the song itself leaves behind.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::progress_bar::scene::rng::{ease, lerp, noise1, scale_rgb, smoothstep, Rgb, Rng, Spring};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::stalk::{along, Stalk, Wind, JOINTS};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN};

/// Horizon.
const GROUND: f32 = -4.0;
/// How fast the signal runs along the beam, in points per second.
const SPEED: f32 = 430.0;

struct Palm {
    trunk: Stalk,
    look: f32,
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

struct Comet {
    x: f32,
    y: f32,
    age: f32,
    v: [f32; 2],
}

pub struct Synthwave {
    /// The waveform on its way from the playhead to the left.
    beam: Vec<f32>,
    phase: f32,
    owed: f32,
    /// Loudness, bass and brightness of every part of the song heard so far.
    ridge: Vec<[f32; 2]>,
    heard: Vec<bool>,
    drive: f32,
    sun: Spring,
    palms: Vec<Palm>,
    wind: Wind,
    sparks: Vec<Spark>,
    comets: Vec<Comet>,
    stars: Vec<[f32; 3]>,
    rng: Rng,
}

impl Synthwave {
    pub fn new(stage: Stage, _head: f32, seed: f32) -> Self {
        let mut rng = Rng::new(seed, 98);
        // Until a part of the song has been heard, its mountains are only guessed.
        let step = stage.w / ROW_LEN as f32;
        let ridge = (0..ROW_LEN).map(|i| {
            let x = i as f32 * step;
            [0.40 + 0.25 * noise1(x * 0.018 + seed * 700.0), 0.45 + 0.25 * noise1(x * 0.013 + seed * 300.0)]
        }).collect();
        let mut palms = Vec::new();
        let mut x = rng.range(8.0, 40.0);
        while x < stage.w - 6.0 {
            let lean = rng.signed() * 0.30;
            for _ in 0..1 + usize::from(rng.chance(0.35)) {
                let trunk = Stalk::new([x + rng.signed() * 5.0, GROUND], FRAC_PI_2 + lean, rng.range(14.0, 26.0), -lean * 1.8);
                palms.push(Palm { trunk, look: rng.unit() });
            }
            x += rng.range(38.0, 110.0);
        }
        let stars = (0..(stage.w / 9.0) as usize).map(|_| [rng.unit() * stage.w, rng.range(16.0, stage.up - 6.0), rng.unit()]).collect();
        Self {
            beam: vec![0.0; ROW_LEN], phase: 0.0, owed: 0.0, ridge, heard: vec![false; ROW_LEN], drive: 0.0, sun: Spring::default(), palms, wind: Wind::default(),
            sparks: Vec::new(), comets: Vec::new(), stars, rng,
        }
    }

    /// Feeds the oscilloscope sweep into the beam at the playhead and moves everything on.
    fn signal(&mut self, m: &Moment) {
        let step = m.stage.w / ROW_LEN as f32;
        self.owed += SPEED * m.dt / step;
        let shift = self.owed as usize;
        self.owed -= shift as f32;
        let head = ((m.head / step) as usize).min(ROW_LEN - 1);
        if shift > 0 {
            self.beam.rotate_left(shift.min(ROW_LEN - 1));
            let wave = &m.audio.wave;
            let from = head.saturating_sub(shift);
            self.beam[head + 1..].fill(0.0);
            for cell in &mut self.beam[from..=head] {
                // The sweep is read on and on, as long a piece as the beam needs.
                self.phase += 0.34 * step;
                let f = self.phase.rem_euclid(wave.len() as f32);
                let (i, t) = (f as usize % wave.len(), f.fract());
                let v = lerp(wave[i], wave[(i + 1) % wave.len()], t);
                *cell = v * (0.10 + 0.90 * m.audio.rms);
            }
        }
        // High tones die out on the way, the slow swing remains.
        let blur = (m.dt * 1.8).min(0.3);
        let mut left = self.beam[0];
        for i in 0..ROW_LEN {
            let right = self.beam[(i + 1).min(ROW_LEN - 1)];
            let here = self.beam[i];
            self.beam[i] = here + ((left + right) * 0.5 - here) * blur;
            left = here;
        }
    }

    fn remember(&mut self, m: &Moment) {
        let a = m.audio;
        let i = ((m.head / m.stage.w * ROW_LEN as f32) as usize).min(ROW_LEN - 1);
        let level = [0.12 + 0.88 * a.loud * (0.35 + 0.65 * a.rms), 0.15 + 0.85 * (0.5 * a.bass + 0.5 * a.mid)];
        for (k, v) in level.into_iter().enumerate() {
            if self.heard[i] {
                ease(&mut self.ridge[i][k], v, 0.8, m.dt);
            } else {
                ease(&mut self.ridge[i][k], v, 0.25, m.dt);
            }
        }
        self.heard[i] = true;
    }

    fn ridge_at(&self, x: f32, w: f32) -> [f32; 2] {
        let f = (x / w * ROW_LEN as f32 - 0.5).clamp(0.0, ROW_LEN as f32 - 1.001);
        let (a, b) = (self.ridge[f as usize], self.ridge[f as usize + 1]);
        [lerp(a[0], b[0], f.fract()), lerp(a[1], b[1], f.fract())]
    }
}

impl Scene for Synthwave {
    fn step(&mut self, m: &Moment) {
        let a = m.audio;
        self.signal(m);
        if a.rms > 0.02 {
            self.remember(m);
        }
        self.drive += m.dt * (0.35 + 0.9 * a.loud + 0.9 * a.pulse * a.bass);
        self.sun.step(a.bass * 0.7 + a.pulse * 0.3, 3.0, 0.35, m.dt);
        self.wind.step(m.dt);
        if a.beat {
            self.wind.puff(m.head, 0.25 + 0.4 * a.bass, &mut self.rng);
        }
        for p in &mut self.palms {
            let [x, _] = p.trunk.root;
            let push = self.wind.at(x, 14.0, m.pointer);
            p.trunk.step(push * 0.45, m.dt);
        }
        // Where the beam ends in the playhead, metal burns.
        let mut due = m.dt * (14.0 + 90.0 * a.loud * a.high) + self.rng.unit();
        if a.kick {
            due += 8.0;
        }
        if a.drop > 0.0 {
            due += 50.0;
        }
        while due >= 1.0 {
            due -= 1.0;
            let r = &mut self.rng;
            let angle = PI + r.normal() * 0.75;
            let v = r.range(30.0, 170.0) * (0.6 + 0.6 * a.loud);
            let rgb = if r.chance(0.5) { [1.0, 0.36, 0.78] } else { [0.36, 0.90, 1.0] };
            self.sparks.push(Spark { x: m.head - 3.5, y: r.signed() * 1.5, vx: angle.cos() * v, vy: angle.sin() * v + 26.0, age: 0.0, life: r.range(0.2, 0.75), rgb });
        }
        for s in &mut self.sparks {
            s.age += m.dt;
            s.vy -= 190.0 * m.dt;
            s.x += s.vx * m.dt;
            s.y += s.vy * m.dt;
            if s.y < GROUND && s.vy < 0.0 {
                s.y = GROUND;
                s.vy *= -0.5;
            }
        }
        self.sparks.retain(|s| s.age < s.life);
        if a.drop > 0.0 || self.rng.rate(0.05 + 0.10 * a.loud, m.dt) {
            let r = &mut self.rng;
            self.comets.push(Comet { x: r.unit() * m.stage.w, y: m.stage.up - 5.0, age: 0.0, v: [-r.range(90.0, 170.0), -r.range(18.0, 46.0)] });
        }
        for c in &mut self.comets {
            c.age += m.dt;
            c.x += c.v[0] * m.dt;
            c.y += c.v[1] * m.dt;
        }
        self.comets.retain(|c| c.age < 0.7);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let a = m.audio;
        let w = m.stage.w;
        let step = w / ROW_LEN as f32;
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            let x = (i as f32 + 0.5) * step;
            let away = (m.head - x).max(0.0);
            // Both ends of the beam are held in place.
            let hold = smoothstep(0.0, 16.0, x) * smoothstep(0.0, 11.0, away);
            let swing = (3.0 + 17.0 * a.rms) * (0.55 + 0.45 * (-away / 320.0).exp()) * hold;
            *cell = [self.beam[i] * swing, self.beam[(i + ROW_LEN - 9) % ROW_LEN] * -swing * 0.72, 0.0, 0.0];
        }
        for (i, cell) in pic.row_mut(1).iter_mut().enumerate() {
            let x = (i as f32 + 0.5) * step;
            let [near, far] = self.ridge_at(x, w);
            let alive = 0.90 + 0.22 * a.band(0.5 + 0.5 * noise1(x * 0.017));
            // Peaks get their jagged look here, their size from the song.
            let peak = |s: f32, seed: f32| 0.55 + 0.45 * (1.0 - noise1(x * s + seed).abs() * 1.7).max(0.0) + 0.16 * noise1(x * s * 3.7 + seed);
            *cell = [near * alive * 27.0 * peak(0.060, 3.0), far * 34.0 * peak(0.041, 90.0), 0.0, 0.0];
        }
        pic.knobs[0] = [GROUND, self.drive, self.sun.x, 0.0];

        for &[x, y, look] in &self.stars {
            let twinkle = 0.35 + 0.65 * noise1(m.time * (0.7 + look) + look * 90.0).abs();
            pic.back.push(Sprite::glow(x, y, 1.5 + 1.1 * look, scale_rgb([0.86, 0.78, 1.0], twinkle * (0.35 + 0.5 * a.high))));
        }
        for c in &self.comets {
            let k = (c.age / 0.7 * PI).sin();
            pic.back.push(Sprite::along(Shape::Streak, [c.x - c.v[0] * 0.16, c.y - c.v[1] * 0.16], [c.x, c.y], 0.75, scale_rgb([0.80, 0.90, 1.0], k), 0.0));
        }
        for p in &self.palms {
            let live = smoothstep(m.head + 6.0, m.head - 10.0, p.trunk.root[0]);
            let (pts, tip) = p.trunk.trace(1.0, 0.0);
            let dark = [lerp(0.055, 0.075, live), 0.030, lerp(0.095, 0.120, live)];
            let rim = scale_rgb([1.0, 0.30, 0.66], live * (0.16 + 0.34 * a.pulse));
            for i in 0..JOINTS {
                pic.front.push(Sprite::along(Shape::Stem, pts[i], pts[i + 1], 0.85 - 0.08 * i as f32, [dark[0] + rim[0] * 0.6, dark[1] + rim[1] * 0.6, dark[2] + rim[2] * 0.6], 1.0).with(0.92, 0.0));
            }
            let top = along(&pts, 1.0);
            let size = p.trunk.length * 0.40;
            for k in 0..7 {
                // Fronds rise from the crown and bow down at their ends.
                let f = (k as f32 - 3.0) / 3.0;
                let dir = tip - f * 1.75 + (p.look - 0.5) * 0.3;
                let mid = [top[0] + dir.cos() * size * 0.55, top[1] + dir.sin() * size * 0.55];
                let droop = dir - f.signum() * (0.65 + 0.35 * p.look) * f.abs().max(0.15);
                let end = [mid[0] + droop.cos() * size * 0.62, mid[1] + droop.sin() * size * 0.62 - size * 0.12];
                let c = [dark[0] + rim[0] * (0.4 + 0.6 * dir.sin().max(0.0)), dark[1] + rim[1] * 0.8, dark[2] + rim[2]];
                pic.front.push(Sprite::along(Shape::Leaf, top, mid, size * 0.13, c, 1.0).with(0.6, 0.0));
                pic.front.push(Sprite::along(Shape::Leaf, [lerp(top[0], mid[0], 0.6), lerp(top[1], mid[1], 0.6)], end, size * 0.12, c, 1.0).with(0.1, 0.0));
            }
        }
        for s in &self.sparks {
            let k = 1.0 - s.age / s.life;
            pic.front.push(Sprite::along(Shape::Streak, [s.x - s.vx * 0.024, s.y - s.vy * 0.024], [s.x, s.y], 0.45 + 0.3 * k, scale_rgb(s.rgb, k), 0.0));
        }
        pic.front.push(Sprite::glow(m.head - 3.0, 0.0, 12.0 + 6.0 * a.pulse, scale_rgb([1.0, 0.62, 0.86], 0.55 + 0.5 * a.pulse)));
    }
}
