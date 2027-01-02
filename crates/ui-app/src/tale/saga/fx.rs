//! Fire, smoke and everything else that only lives for a moment, all of it cut from paper as well.

use std::sync::Arc;

use egui::vec2;

use super::air::{Hue, Hues};
use super::film::{Film, Glow, Place, Quat, Tone, V3, v3};
use super::film::Air as Lit;
use super::paper::{Desk, Line, Model, Paint, Stuff, curve, disc, poly, scallops};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{Rng, lerp, noise1};

/// Sheets for effects, cut once.
pub struct Cuts {
    flames: Vec<Arc<Model>>,
    puffs: Vec<Arc<Model>>,
}

/// A tongue of fire, 1 m high, its foot at y = 0.
fn flame(rng: &mut Rng, wide: f32) -> Arc<Model> {
    let mut d = Desk::new(0.02).sway(0.05, 1.0);
    let lean = rng.signed() * 0.12;
    let half = |s: f32, rng: &mut Rng| -> Line {
        curve(&[vec2(0.0, 0.0), vec2(s * wide * 0.8, 0.10), vec2(s * wide * rng.range(0.85, 1.05), 0.32), vec2(s * wide * rng.range(0.40, 0.62), 0.58), vec2(s * wide * rng.range(0.10, 0.30) + lean, 0.80), vec2(lean * 1.6, 1.0)], 3)
    };
    let mut line = half(1.0, rng);
    let mut back = half(-1.0, rng);
    back.reverse();
    line.extend(back.into_iter().skip(1));
    line.pop();
    // Small tongues on the side.
    d.lay(&line, 0.0, Paint { edge: [1.0; 3], ..Paint::new([1.0; 3]) }.glow(1.0).of(Stuff::Tissue));
    let (x, y, s) = (wide * rng.range(0.5, 0.8), rng.range(0.25, 0.45), if rng.chance(0.5) { 1.0 } else { -1.0 });
    d.lay(&poly(&[(s * x * 0.4, y - 0.15), (s * x * 1.3, y), (s * x * 1.25, y + 0.34), (s * x * 0.8, y + 0.12)]), 0.01, Paint::new([1.0; 3]).glow(1.0).of(Stuff::Tissue));
    d.done()
}

impl Cuts {
    pub fn new(rng: &mut Rng) -> Self {
        let flames = (0..5).map(|i| flame(rng, 0.24 + 0.03 * i as f32)).collect();
        let puffs = (0..4)
            .map(|_| {
                let mut d = Desk::new(0.02);
                for (i, k) in [1.0, 0.66, 0.36].into_iter().enumerate() {
                    let base = disc(0.40 * k, 12);
                    let l = scallops(&base, 7 - i, 0.75, rng);
                    let v = lerp(0.62, 0.86, i as f32 * 0.5);
                    d.lay(&super::paper::moved(&l, vec2(rng.signed(), rng.signed()) * (0.10 * (1.0 - k))), 0.05 * i as f32, Paint { edge: [1.0; 3], ..Paint::new([v; 3]) }.of(Stuff::Rough));
                }
                d.done()
            })
            .collect();
        Self { flames, puffs }
    }

    /// A fire `high` metres high at `at`: it leaps with the bass.
    pub fn fire(&self, film: &mut Film, hues: &Hues, at: V3, high: f32, seed: f32, audio: &BarAudio) {
        let hot = hues[Hue::Fire];
        let time = film.time;
        for i in 0..5 {
            let s = seed * 31.0 + i as f32 * 7.3;
            let leap = 0.78 + 0.22 * noise1(time * (5.0 + i as f32) + s) + 0.30 * audio.bass + 0.22 * audio.pulse;
            let k = [1.0, 0.82, 0.74, 0.60, 0.42][i];
            let x = [0.0, -0.17, 0.18, 0.05, 0.0][i] * high;
            // From red outside to nearly white inside.
            let tint = match i {
                0 => [hot[0] * 0.95, hot[1] * 0.32, hot[2] * 0.25],
                1 | 2 => [hot[0], hot[1] * 0.62, hot[2] * 0.4],
                3 => hot,
                _ => [1.0, 0.90, 0.55],
            };
            let place = Place::stretched(v3(at.x + x, at.y, at.z + 0.03 * i as f32), Quat::about(v3(0.0, 0.0, 1.0), 0.16 * noise1(time * 3.1 + s)), v3(high * k * 1.15, high * k * leap, 1.0));
            film.put_light(&self.flames[(i + (seed * 5.0) as usize) % 5], &place, &Tone { tint, glow: 1.15 + 0.5 * audio.pulse, bend: 0.35 * high, seed: s.fract().abs(), ..Tone::default() });
        }
        film.glows.push(Glow::new(Lit::Halo, v3(at.x, at.y + high * 0.45, at.z + 0.1), high * (2.0 + 0.6 * audio.bass), [hot[0] * 0.30, hot[1] * 0.24, hot[2] * 0.16]));
    }

    /// Smoke that rises in puffs of paper.
    pub fn smoke(&self, film: &mut Film, hues: &Hues, at: V3, much: f32, seed: f32) {
        let c = hues[Hue::Cloud2];
        for i in 0..5 {
            let t = (film.time * 0.16 + i as f32 / 5.0 + seed).fract();
            let grow = (t * 5.0).min(1.0) * (1.0 - ((t - 0.72) / 0.28).max(0.0));
            if grow < 0.02 {
                continue;
            }
            let n = ((film.time * 0.16 + i as f32 / 5.0 + seed).floor() * 5.0) + i as f32;
            let drift = 1.5 * t * t + 0.35 * noise1(n * 1.7 + t * 2.0);
            let place = Place::new(v3(at.x - drift * much, at.y + t * 3.4 * much, at.z - 0.1 * i as f32), Quat::about(v3(0.0, 0.0, 1.0), noise1(n) + t), grow * (0.55 + 1.3 * t) * much);
            film.put(&self.puffs[i % 4], &place, &Tone { seed: (n * 0.13).fract().abs(), ..Tone::tint(c.map(|v| v * (1.15 - 0.45 * t))) });
        }
    }

    /// A ball of fire with a tail, on its way in the direction `a`.
    pub fn ball(&self, film: &mut Film, hues: &Hues, at: V3, a: f32, size: f32, age: f32, audio: &BarAudio) {
        let hot = hues[Hue::Fire];
        let grow = (age * 9.0).min(1.0);
        for i in 0..4 {
            let s = i as f32 * 3.7;
            let k = [1.0, 0.80, 0.60, 0.40][i];
            let tint = match i {
                0 => [hot[0] * 0.95, hot[1] * 0.32, hot[2] * 0.25],
                1 => [hot[0], hot[1] * 0.62, hot[2] * 0.4],
                2 => hot,
                _ => [1.0, 0.92, 0.62],
            };
            let wag = 0.25 * noise1(film.time * 9.0 + s);
            // The foot of the flame is its head: it flies in front.
            let q = Quat::about(v3(0.0, 0.0, 1.0), a + std::f32::consts::FRAC_PI_2 + wag * 0.5);
            let p = v3(at.x + a.cos() * size * 0.3 * k, at.y + a.sin() * size * 0.3 * k, at.z + 0.03 * i as f32);
            let place = Place::stretched(p, q, v3(size * k * 1.9, size * k * (1.7 + 0.5 * wag) * grow, 1.0));
            film.put_light(&self.flames[(i + (film.time * 14.0) as usize) % 5], &place, &Tone { tint, glow: 1.5 + 0.6 * audio.pulse, ..Tone::default() });
        }
        film.glows.push(Glow::new(Lit::Halo, at, size * 3.6, [hot[0] * 0.42, hot[1] * 0.30, hot[2] * 0.18]));
        film.light(at, 5.0, hot.map(|v| v * 2.2));
    }

    /// Breath of a beast from its mouth to a point: fire, or cold with `ice`. `force` from 0 to 1.
    pub fn breath(&self, film: &mut Film, hues: &Hues, from: V3, to: V3, force: f32, ice: bool) {
        if force < 0.03 {
            return;
        }
        let hot = if ice { [0.30, 0.72, 1.0] } else { hues[Hue::Fire] };
        let way = to - from;
        let long = way.len().max(0.1);
        let a = way.y.atan2(way.x);
        let n = 15;
        for i in 0..n {
            // Every tongue runs from the mouth to the end and begins again.
            let t = (film.time * 2.4 + i as f32 / n as f32).fract();
            if t > force * 1.15 {
                continue;
            }
            let s = i as f32 * 5.3 + (film.time * 2.4 + i as f32 / n as f32).floor();
            let wide = (0.35 + 1.55 * t) * (0.75 + 0.25 * noise1(s));
            let off = wide * 0.34 * noise1(s * 1.7);
            let p = from + way * t + v3(-a.sin() * off, a.cos() * off, 0.05 + 0.02 * (i % 5) as f32);
            let k = (i % 4) as f32 / 3.0;
            let tint = if ice { [lerp(0.35, 0.90, k), lerp(0.62, 0.97, k), 1.0] } else { [1.0, lerp(hot[1] * 0.35, 0.86, k), lerp(hot[2] * 0.25, 0.42, k)] };
            let q = Quat::about(v3(0.0, 0.0, 1.0), a - std::f32::consts::FRAC_PI_2 + 0.35 * noise1(s + film.time * 5.0));
            let fade = 1.0 - ((t - 0.80) / 0.20).max(0.0);
            film.put_light(&self.flames[i % 5], &Place::stretched(p, q, v3(wide * 1.5 * fade, (long * 0.30 + wide) * fade, 1.0)), &Tone { tint, glow: 1.35, ..Tone::default() });
        }
        for t in [0.25f32, 0.65, 1.0] {
            let p = from + way * (t * force);
            film.glows.push(Glow::new(Lit::Halo, p, 1.6 + 2.0 * t, hot.map(|v| v * 0.30 * force)));
        }
        film.light(from + way * (0.7 * force) + v3(0.0, 0.4, 1.0), 8.0, hot.map(|v| v * 3.4 * force));
    }
}
