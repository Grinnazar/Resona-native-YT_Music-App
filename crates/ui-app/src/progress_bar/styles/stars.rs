//! 10 · Cinematic: every song has its own constellation. Light runs along its lines, dust circles the
//! playhead under real gravity, and slivers of prism glass turn in the nebula.

use std::f32::consts::{PI, TAU};

use crate::progress_bar::scene::rng::{curl, hsv, lerp, mix_rgb, noise1, noise3, scale_rgb, smoothstep, Rgb, Rng, Spring};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN};

struct Star {
    x: f32,
    y: f32,
    size: f32,
    rgb: Rgb,
    /// 0 waits in the dark, 1 shines.
    lit: Spring,
    look: f32,
}

/// Line between two stars.
struct Link {
    a: usize,
    b: usize,
}

/// Dust in orbit, relative to the playhead. `z` points at the viewer.
struct Orbiter {
    p: [f32; 3],
    v: [f32; 3],
    size: f32,
    look: f32,
}

struct Dust {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    size: f32,
    rgb: Rgb,
}

struct Shard {
    x: f32,
    y: f32,
    size: f32,
    turn: f32,
    spin: f32,
    look: f32,
    flash: f32,
}

/// Light that runs along the constellation, away from the playhead.
struct Runner {
    x: f32,
    v: f32,
    power: f32,
}

struct Nova {
    x: f32,
    y: f32,
    age: f32,
    power: f32,
    rgb: Rgb,
}

struct Meteor {
    p: [f32; 2],
    v: [f32; 2],
    age: f32,
    life: f32,
}

pub struct Stars {
    stars: Vec<Star>,
    links: Vec<Link>,
    /// Faint stars without a name.
    field: Vec<[f32; 4]>,
    orbit: Vec<Orbiter>,
    dust: Vec<Dust>,
    shards: Vec<Shard>,
    runners: Vec<Runner>,
    novas: Vec<Nova>,
    meteors: Vec<Meteor>,
    last_head: f32,
    drift: f32,
    rng: Rng,
}

/// Pull of the playhead.
const MASS: f32 = 26_000.0;

fn star_tone(t: f32) -> Rgb {
    match t {
        t if t < 0.45 => [0.72, 0.84, 1.0],
        t if t < 0.75 => [1.0, 0.98, 0.94],
        t if t < 0.90 => [1.0, 0.82, 0.56],
        _ => [1.0, 0.62, 0.72],
    }
}

impl Stars {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let mut rng = Rng::new(seed, 120);
        let (mut stars, mut links) = (Vec::new(), Vec::new());
        let (mut x, mut y, mut before) = (rng.range(0.0, 5.0), 0.0f32, None);
        while x < stage.w {
            let star = |x: f32, y: f32, size: f32, rng: &mut Rng| Star {
                x, y, size, rgb: star_tone(rng.unit()), lit: Spring { x: if x < head { 1.0 } else { 0.0 }, v: 0.0 }, look: rng.unit(),
            };
            let size = rng.range(1.0, 2.5);
            stars.push(star(x, y, size, &mut rng));
            let here = stars.len() - 1;
            if let Some(before) = before {
                links.push(Link { a: before, b: here });
            }
            before = Some(here);
            // Side arms make a figure out of the line.
            if rng.chance(0.42) && x > 8.0 && x < stage.w - 8.0 {
                let up = if y > 0.0 { -1.0 } else { 1.0 };
                let (mut ax, mut ay, mut from) = (x, y, here);
                for _ in 0..1 + rng.below(3) {
                    ax += rng.range(-13.0, 16.0);
                    ay = (ay + up * rng.range(6.0, 14.0)).clamp(-stage.down + 6.0, stage.up - 14.0);
                    let size = rng.range(0.7, 1.6);
                    stars.push(star(ax, ay, size, &mut rng));
                    links.push(Link { a: from, b: stars.len() - 1 });
                    from = stars.len() - 1;
                }
            }
            x += rng.range(13.0, 32.0);
            y = (y * 0.45 + rng.normal() * 9.5).clamp(-15.0, 19.0);
        }
        let field = (0..(stage.w * 0.42) as usize).map(|_| [rng.range(-12.0, stage.w + 12.0), rng.range(-stage.down + 3.0, stage.up - 4.0), rng.unit(), rng.unit()]).collect();
        let orbit = (0..64).map(|_| Self::orbiter(&mut rng)).collect();
        let shards = (0..(stage.w / 46.0).ceil() as usize).map(|i| Shard {
            x: (i as f32 + rng.unit()) * 46.0, y: rng.range(-15.0, 34.0), size: rng.range(3.0, 7.5), turn: rng.unit() * TAU, spin: rng.signed() * 0.5, look: rng.unit(), flash: 0.0,
        }).collect();
        Self {
            stars, links, field, orbit, dust: Vec::new(), shards, runners: Vec::new(), novas: Vec::new(), meteors: Vec::new(), last_head: head, drift: rng.unit() * 50.0, rng,
        }
    }

    /// Starts a grain on a nearly round orbit in a tilted disc.
    fn orbiter(rng: &mut Rng) -> Orbiter {
        let r = rng.range(9.0, 30.0);
        let angle = rng.unit() * TAU;
        let (s, c) = angle.sin_cos();
        let speed = (MASS / r).sqrt() * rng.range(0.86, 1.08);
        let tilt = 0.30 + rng.normal() * 0.05;
        Orbiter {
            p: [c * r, s * r * tilt + rng.normal() * 0.6, s * r],
            v: [-s * speed, c * speed * tilt, c * speed],
            size: rng.range(0.35, 0.95),
            look: rng.unit(),
        }
    }

    fn hear(&mut self, m: &Moment) {
        let a = m.audio;
        if a.beat || a.kick {
            self.runners.push(Runner { x: m.head, v: -self.rng.range(190.0, 320.0), power: 0.45 + 0.65 * a.bass * a.loud });
            // Every beat breathes out and in again.
            for o in &mut self.orbit {
                let k = 1.0 + (0.10 + 0.16 * a.bass * a.loud) * (0.4 + 0.6 * o.look);
                o.v = o.v.map(|v| v * k);
            }
        }
        if a.snare && self.rng.chance(0.35) || self.rng.rate(0.10, m.dt) {
            let r = &mut self.rng;
            let left = if r.chance(0.7) { -1.0 } else { 1.0 };
            self.meteors.push(Meteor { p: [r.unit() * m.stage.w, m.stage.up - r.range(2.0, 14.0)], v: [left * r.range(120.0, 240.0), -r.range(30.0, 90.0)], age: 0.0, life: r.range(0.35, 0.8) });
        }
        if a.drop > 0.0 || m.click.is_some() {
            let at = m.click.unwrap_or_else(|| self.rng.unit() * m.head);
            if let Some(s) = self.stars.iter().min_by(|a, b| (a.x - at).abs().total_cmp(&(b.x - at).abs())) {
                let nova = Nova { x: s.x, y: s.y, age: 0.0, power: 0.8 + 0.5 * a.drop, rgb: s.rgb };
                for _ in 0..70 {
                    let r = &mut self.rng;
                    let (sin, cos) = (r.unit() * TAU).sin_cos();
                    let v = r.range(20.0, 130.0);
                    let rgb = mix_rgb(nova.rgb, hsv(r.unit(), 0.6, 1.0), 0.4);
                    self.dust.push(Dust { x: nova.x, y: nova.y, vx: cos * v, vy: sin * v, age: 0.0, life: r.range(0.7, 2.2), size: r.range(0.4, 1.1), rgb });
                }
                self.novas.push(nova);
            }
        }
    }

    fn gravitate(&mut self, m: &Moment) {
        // The disc has inertia: a jump of the playhead tears it off and it falls back into place.
        let jump = m.head - self.last_head;
        self.last_head = m.head;
        let heavy = MASS * (1.0 + 0.9 * m.audio.bass + 0.8 * m.audio.pulse);
        let steps = 2;
        let dt = m.dt / steps as f32;
        for o in &mut self.orbit {
            o.p[0] -= jump.clamp(-60.0, 60.0);
            for _ in 0..steps {
                let r2 = o.p[0] * o.p[0] + o.p[1] * o.p[1] + o.p[2] * o.p[2] + 26.0;
                let pull = heavy / (r2 * r2.sqrt());
                for k in 0..3 {
                    o.v[k] -= o.p[k] * pull * dt;
                }
                if let Some(q) = m.pointer {
                    // A second mass.
                    let (dx, dy) = (q.x - m.head - o.p[0], q.y - o.p[1]);
                    let d2 = dx * dx + dy * dy + 60.0;
                    let k = 11_000.0 / (d2 * d2.sqrt()) * dt;
                    (o.v[0], o.v[1]) = (o.v[0] + dx * k, o.v[1] + dy * k);
                }
                for k in 0..3 {
                    o.p[k] += o.v[k] * dt;
                }
            }
            // Friction in the disc: orbits slowly become round and flat again.
            let r = (o.p[0].powi(2) + o.p[1].powi(2) + o.p[2].powi(2)).sqrt();
            let speed = (o.v[0].powi(2) + o.v[1].powi(2) + o.v[2].powi(2)).sqrt();
            let round = (heavy / r.max(3.0)).sqrt();
            let k = 1.0 + (round / speed.max(1.0) - 1.0) * (m.dt * 0.55).min(1.0);
            o.v = o.v.map(|v| v * k);
            o.v[1] += (o.p[2] * 0.30 - o.p[1]) * 3.0 * m.dt;
            if r > 85.0 || r < 2.5 {
                *o = Self::orbiter(&mut self.rng);
            }
        }
    }

    fn drift_on(&mut self, m: &Moment) {
        let a = m.audio;
        self.drift += m.dt * (0.12 + 0.35 * a.loud);
        let mut due = m.dt * (12.0 + 46.0 * a.loud) + self.rng.unit();
        while due >= 1.0 {
            due -= 1.0;
            let r = &mut self.rng;
            let rgb = mix_rgb([0.66, 0.74, 1.0], [1.0, 0.76, 0.90], r.unit());
            self.dust.push(Dust {
                x: m.head - r.unit() * 5.0, y: r.normal() * 3.0, vx: -r.range(26.0, 90.0) * (0.6 + 0.8 * a.rms), vy: r.normal() * 7.0, age: 0.0, life: r.range(0.9, 3.0), size: r.range(0.3, 0.9), rgb,
            });
        }
        for d in &mut self.dust {
            d.age += m.dt;
            let (u, v) = curl(d.x * 0.020, d.y * 0.030, m.time * 0.15);
            let k = 1.0 - (-m.dt * 1.1).exp();
            d.vx += (u * 9.0 - 5.0 - d.vx) * k;
            d.vy += (v * 9.0 - d.vy) * k;
            for n in &self.novas {
                // The shock wave sweeps the dust along.
                let (dx, dy) = (d.x - n.x, d.y - n.y);
                let r = (dx * dx + dy * dy).sqrt().max(1.0);
                let hit = (-((r - n.age * 130.0) / 9.0).powi(2)).exp() * 900.0 * n.power * m.dt * (1.0 - n.age).max(0.0);
                (d.vx, d.vy) = (d.vx + dx / r * hit, d.vy + dy / r * hit);
            }
            d.x += d.vx * m.dt;
            d.y += d.vy * m.dt;
        }
        self.dust.retain(|d| d.age < d.life);
        if self.dust.len() > 700 {
            self.dust.drain(..self.dust.len() - 700);
        }
    }

    fn light_at(&self, x: f32) -> f32 {
        self.runners.iter().map(|r| {
            let d = (x - r.x) / 15.0;
            r.power * (-d * d).exp()
        }).sum()
    }
}

impl Scene for Stars {
    fn step(&mut self, m: &Moment) {
        self.hear(m);
        self.gravitate(m);
        self.drift_on(m);
        for s in &mut self.stars {
            // Stars catch fire with a flash when the playhead gets there.
            s.lit.step(if s.x <= m.head + 0.5 { 1.0 } else { 0.0 }, 1.5, 0.32, m.dt);
        }
        for r in &mut self.runners {
            r.x += r.v * m.dt;
            r.power *= (-m.dt / 1.6).exp();
        }
        self.runners.retain(|r| r.x > -40.0 && r.power > 0.03);
        self.novas.iter_mut().for_each(|n| n.age += m.dt);
        self.novas.retain(|n| n.age < 1.1);
        for t in &mut self.meteors {
            t.age += m.dt;
            t.p = [t.p[0] + t.v[0] * m.dt, t.p[1] + t.v[1] * m.dt];
        }
        self.meteors.retain(|t| t.age < t.life);
        let glow: Vec<f32> = self.shards.iter().map(|s| self.light_at(s.x)).collect();
        for (s, glow) in self.shards.iter_mut().zip(glow) {
            s.turn += s.spin * (0.6 + 1.6 * m.audio.loud) * m.dt;
            s.flash = s.flash.max(glow * 1.2) * (-m.dt / 0.35).exp();
            if let Some(p) = m.pointer {
                let d = ((s.x - p.x).powi(2) + (s.y - p.y).powi(2)).sqrt();
                if d < 26.0 {
                    s.spin = (s.spin + p.vx * 0.012 * m.dt * (1.0 - d / 26.0) * 60.0).clamp(-7.0, 7.0);
                }
            }
            s.spin += (s.spin.signum() * 0.35 - s.spin) * (m.dt * 0.5).min(1.0);
        }
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let a = m.audio;
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            let x = (i as f32 + 0.5) / ROW_LEN as f32 * m.stage.w;
            let nova: f32 = self.novas.iter().map(|n| n.power * (-((x - n.x) / 38.0).powi(2)).exp() * (-n.age * 4.0).exp()).sum();
            *cell = [self.light_at(x), nova, 0.0, 0.0];
        }
        pic.knobs[0] = [self.drift, 0.0, 0.0, 0.0];

        for &[x, y, look, tone] in &self.field {
            let live = 0.40 + 0.60 * smoothstep(m.head + 20.0, m.head - 20.0, x);
            let twinkle = 0.55 + 0.45 * noise1(m.time * (0.5 + 1.4 * look) + look * 300.0);
            let k = (0.12 + 0.62 * look * look) * twinkle * live * (0.7 + 0.6 * a.high);
            pic.front.push(Sprite::glow(x, y, 0.9 + 1.0 * look, scale_rgb(star_tone(tone), k)));
        }
        for s in &self.shards {
            let live = smoothstep(m.head + 14.0, m.head - 14.0, s.x);
            let y = s.y + 2.5 * noise1(m.time * 0.13 + s.look * 60.0);
            // Turning slowly: seen from the edge it becomes a sliver.
            let face = 0.35 + 0.65 * (s.turn * 0.7 + s.look * 6.0).cos().abs();
            let (sin, cos) = s.turn.sin_cos();
            let k = 0.16 + live * (0.34 + 0.30 * a.loud + 0.9 * s.flash);
            pic.front.push(Sprite {
                axis: [cos * s.size, sin * s.size], width: s.size * face, ..Sprite::round(Shape::Shard, s.x, y, s.size, scale_rgb([0.72, 0.80, 1.0], k), (0.5 * k).min(0.6))
            }.with(s.look, s.look + s.turn * 0.16));
            if s.flash > 0.08 && live > 0.5 {
                // The glass splits the passing light into its colours.
                for i in 0..5 {
                    let f = i as f32 / 4.0;
                    let angle = -0.35 - 0.42 * f + 0.4 * (s.look - 0.5);
                    let reach = 17.0 + 9.0 * s.look;
                    let to = [s.x + angle.cos() * reach, y + angle.sin() * reach];
                    pic.front.push(Sprite::along(Shape::Beam, [s.x, y], to, 1.15, scale_rgb(hsv(0.98 - 0.78 * f, 0.85, 1.0), s.flash.min(1.2) * 0.30), 0.0).with(1.0, 0.0));
                }
            }
        }
        for l in &self.links {
            let (a_star, b_star) = (&self.stars[l.a], &self.stars[l.b]);
            let live = a_star.lit.x.min(b_star.lit.x).clamp(0.0, 1.0);
            let (dx, dy) = (b_star.x - a_star.x, b_star.y - a_star.y);
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let gap = 3.4 / len;
            let at = |t: f32| [a_star.x + dx * t, a_star.y + dy * t];
            let n = (len / 9.0).ceil().max(1.0) as usize;
            for i in 0..n {
                let (t0, t1) = (lerp(gap, 1.0 - gap, i as f32 / n as f32), lerp(gap, 1.0 - gap, (i + 1) as f32 / n as f32));
                let shine = |t: f32| 0.13 + live * (0.24 + 0.22 * a.loud + 1.5 * self.light_at(at(t)[0]));
                pic.front.push(Sprite::along(Shape::Beam, at(t0), at(t1), 0.46, [0.66, 0.78, 1.0], 0.0).with(shine(t0), shine(t1)));
            }
        }
        for s in &self.stars {
            let lit = s.lit.x.max(0.0);
            let run = self.light_at(s.x) * lit;
            let twinkle = 0.85 + 0.30 * noise1(m.time * 2.2 + s.look * 200.0) * (0.4 + a.high);
            let k = (0.16 + 0.80 * lit * twinkle + 0.8 * run).min(2.2);
            let r = s.size * (0.75 + 0.45 * lit.min(1.6) + 0.45 * run.min(1.0));
            pic.front.push(Sprite::glow(s.x, s.y, r * 4.6, scale_rgb(s.rgb, 0.26 * k)));
            pic.front.push(Sprite::round(Shape::Star, s.x, s.y, r * 1.55, scale_rgb(s.rgb, k), 0.0).with(0.6 + 2.6 * lit.min(1.3) * (0.4 + 0.6 * s.look), 0.0));
        }
        for o in &self.orbit {
            // Closer grains are brighter; those behind the playhead get lost in its light.
            let near = 0.62 + 0.38 * (o.p[2] / 26.0).clamp(-1.0, 1.0);
            let hot = smoothstep(26.0, 7.0, (o.p[0].powi(2) + o.p[2].powi(2)).sqrt());
            let rgb = mix_rgb([0.62, 0.62, 1.0], [1.0, 0.90, 0.78], hot);
            let k = near * (0.55 + 0.6 * a.loud);
            let tail = 0.020;
            let (x, y) = (m.head + o.p[0], o.p[1]);
            pic.front.push(Sprite::along(Shape::Streak, [x - o.v[0] * tail, y - o.v[1] * tail], [x, y], o.size * (0.6 + 0.4 * near), scale_rgb(rgb, k * 0.85), 0.0));
        }
        for d in &self.dust {
            let k = d.age / d.life;
            let glow = smoothstep(0.0, 0.06, k) * (1.0 - k) * (0.75 + 0.25 * noise3(d.age * 6.0, d.life * 50.0, 1.0));
            pic.front.push(Sprite::glow(d.x, d.y, d.size * 2.7, scale_rgb(d.rgb, glow * 0.9)));
        }
        for t in &self.meteors {
            let k = (t.age / t.life * PI).sin();
            pic.front.push(Sprite::along(Shape::Streak, [t.p[0] - t.v[0] * 0.15, t.p[1] - t.v[1] * 0.15], t.p, 0.85, scale_rgb([0.86, 0.93, 1.0], k * 1.2), 0.0));
        }
        for n in &self.novas {
            let k = n.age / 1.1;
            let fade = (1.0 - k) * (1.0 - k);
            for (speed, hue) in [(1.0f32, n.rgb), (0.72, [0.72, 0.52, 1.0])] {
                let r = 4.0 + 78.0 * speed * k.powf(0.62);
                pic.front.push(Sprite::round(Shape::Ring, n.x, n.y, r, scale_rgb(hue, fade * n.power * 0.55), 0.0).with(1.1 / r, 0.0));
            }
            pic.front.push(Sprite::glow(n.x, n.y, 34.0 * n.power, scale_rgb(n.rgb, fade * fade * 1.5)));
            pic.front.push(Sprite::round(Shape::Star, n.x, n.y, 7.0 * n.power, scale_rgb([1.0, 0.97, 0.92], (-n.age * 5.0).exp() * 2.0), 0.0).with(4.0, 0.0));
        }
        pic.front.push(Sprite::glow(m.head, 0.0, 15.0 + 7.0 * a.pulse, scale_rgb([0.86, 0.80, 1.0], 0.55 + 0.45 * a.pulse)));
    }
}
