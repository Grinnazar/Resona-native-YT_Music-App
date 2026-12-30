//! The star tree: grows from a planted star, and every leaf is a light that hears one tone.

use egui::{vec2, Vec2};

use super::pen::{Pen, Tint};
use super::World;
use crate::progress_bar::scene::rng::{hash, lerp, mix_rgb, noise1, smoothstep, Rgb, Rng};

struct Twig {
    a: Vec2,
    b: Vec2,
    ra: f32,
    rb: f32,
    /// When it begins and when it is done, 0 to 1.
    from: f32,
    to: f32,
}

struct Light {
    at: Vec2,
    dir: Vec2,
    when: f32,
    ear: f32,
    r: f32,
}

pub struct Tree {
    twigs: Vec<Twig>,
    lights: Vec<Light>,
    pub foot: Vec2,
    high: f32,
}

impl Tree {
    /// A tree of about this height, standing at the origin of its own measure.
    pub fn new(rng: &mut Rng, foot: Vec2, high: f32) -> Self {
        let mut t = Self { twigs: Vec::new(), lights: Vec::new(), foot, high };
        let lean = 0.05 * rng.signed();
        t.grow(rng, Vec2::ZERO, lean, high * 0.30, high * 0.034, 0.0, 0);
        // The big limbs last: they are to cover the thin ones.
        t.twigs.sort_by(|a, b| a.ra.total_cmp(&b.ra));
        t
    }

    #[allow(clippy::too_many_arguments)]
    fn grow(&mut self, rng: &mut Rng, from: Vec2, angle: f32, len: f32, wide: f32, start: f32, rank: usize) {
        let (mut p, mut a, mut t, mut r) = (from, angle, start, wide);
        let steps = 4;
        for _ in 0..steps {
            a += rng.signed() * 0.17 - a * 0.06;
            let q = p + vec2(a.sin(), -a.cos()) * (len / steps as f32);
            let took = 0.030 + 0.012 * rng.unit();
            let thin = r * 0.90;
            self.twigs.push(Twig { a: p, b: q, ra: r, rb: thin, from: t, to: t + took });
            if rank >= 3 {
                for s in [-1.0f32, 1.0] {
                    let d = vec2((a + s * rng.range(0.6, 1.3)).sin(), -(a + s * rng.range(0.6, 1.3)).cos());
                    self.lights.push(Light { at: q, dir: d, when: t + took + 0.05 * rng.unit(), ear: rng.unit(), r: rng.range(0.7, 1.3) });
                }
            }
            (p, t, r) = (q, t + took, thin);
        }
        if rank == 5 {
            return;
        }
        let arms = 2 + usize::from(rank < 2 || rng.chance(0.3));
        for i in 0..arms {
            let s = i as f32 / (arms - 1) as f32 * 2.0 - 1.0;
            let turn = s * lerp(0.62, 0.48, rank as f32 / 5.0) + rng.signed() * 0.16;
            let len = len * rng.range(0.66, 0.84);
            let late = t + 0.02 * rng.unit();
            self.grow(rng, p, a + turn, len, r * 0.66, late, rank + 1);
        }
    }

    fn sway(&self, w: &World, p: Vec2) -> Vec2 {
        let k = (-p.y / self.high).clamp(0.0, 1.2);
        let wind = noise1(w.t * 0.45 + p.x * 0.002) * 9.0 + noise1(w.t * 1.3 + p.x * 0.01) * 4.0;
        self.foot + p + vec2(wind * k * k * (0.7 + 1.2 * w.level), 0.0)
    }

    /// Top of the crown.
    pub fn top(&self) -> Vec2 {
        self.foot - vec2(0.0, self.high * 0.72)
    }

    /// `grown` goes from 0 (a seed) to 1 (everything).
    pub fn draw(&self, pen: &mut Pen, w: &World, grown: f32, bark: Rgb, edge: Rgb, leaf: [Rgb; 2]) {
        let last = self.twigs.iter().fold(0.1f32, |m, t| m.max(t.to));
        let now = grown * (last + 0.12);
        let thick = lerp(0.35, 1.0, smoothstep(0.0, 0.8, grown));
        let part = |t: &Twig| ((now - t.from) / (t.to - t.from)).clamp(0.0, 1.0);
        self.roots(pen, thick * smoothstep(0.0, 0.15, grown), bark, edge);
        for pass in 0..2 {
            for t in &self.twigs {
                let k = part(t);
                if k <= 0.0 {
                    continue;
                }
                let (a, b) = (self.sway(w, t.a), self.sway(w, t.a + (t.b - t.a) * k));
                let (ra, rb) = (t.ra * thick, lerp(t.ra, t.rb, k) * thick);
                if pass == 0 {
                    pen.line(a, ra + 1.5, b, rb + 1.5, edge);
                } else {
                    pen.line(a, ra, b, rb, bark);
                    if t.ra > 5.0 {
                        // Grooves of the bark, with light in them.
                        let side = (b - a).normalized();
                        let n = vec2(-side.y, side.x);
                        for i in 0..3 {
                            let off = n * ra * (hash(i * 31 + t.from.to_bits() as i32) * 1.5 - 0.75);
                            pen.line(a + off, 0.9, b + off * 0.9, 0.5, Tint(edge, 0.25 + 0.6 * w.band(i as f32 * 0.12)));
                        }
                    }
                }
            }
        }
        for (i, l) in self.lights.iter().enumerate() {
            let k = smoothstep(0.0, 0.07, now - l.when);
            if k <= 0.0 {
                continue;
            }
            let ear = w.band(l.ear);
            let at = self.sway(w, l.at);
            let c = mix_rgb(leaf[0], leaf[1], hash(i as i32 * 7 + 3));
            let flap = 0.25 * noise1(w.t * 1.4 + i as f32 * 0.7);
            let d = vec2(l.dir.x + flap, l.dir.y + 0.2).normalized() * (12.0 + 6.0 * ear) * l.r * k;
            pen.leaf(at, at + d, 4.4 * l.r * k, mix_rgb(c, [1.0, 0.97, 0.88], 0.55 * ear), mix_rgb(c, bark, 0.45), 0.4);
            if i % 5 == 0 {
                pen.glint(at + d, (1.0 + 1.9 * ear) * k, 7.0, 0.3, Tint([1.0, 0.95, 0.78], k * (0.35 + 0.65 * ear)));
            }
        }
    }

    /// Roots that run into the ground.
    fn roots(&self, pen: &mut Pen, thick: f32, bark: Rgb, edge: Rgb) {
        let r = self.high * 0.034;
        for pass in 0..2 {
            for i in 0..7 {
                let u = i as f32 / 6.0 * 2.0 - 1.0;
                let h = hash(i * 37 + self.high as i32);
                let far = r * (1.6 + 2.6 * h) * thick;
                let end = self.foot + vec2(u * far, r * (0.55 + 0.75 * (1.0 - u.abs())) * thick);
                let knee = self.foot + vec2(u * far * 0.42, -r * 0.25 * thick);
                let top = self.foot + vec2(u * r * 0.55 * thick, -r * 1.5 * thick);
                let (c, more) = if pass == 0 { (edge, 1.5) } else { (bark, 0.0) };
                pen.line(top, r * 0.52 * thick + more, knee, r * 0.36 * thick + more, c);
                pen.line(knee, r * 0.36 * thick + more, end, r * 0.05 + more * 0.6, c);
            }
        }
    }

    /// Any place in the crown, for lights that fall out of it.
    pub fn twig(&self, rng: &mut Rng) -> Vec2 {
        self.foot + self.lights.get(rng.below(self.lights.len())).map_or(Vec2::ZERO, |l| l.at)
    }
}
