//! Water: a river cut into rows of waves, the canyon it made, its falls, and what people built beside it.

use std::f32::consts::{PI, TAU};

use egui::{Vec2, vec2};

use super::rocks::den;
use super::shapes::{Rock, Tray, cover, crooked, fine, pillar, rock, rope, sliver, sunk, thorny};
use super::trees::far_spruce;
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::air::Hues;
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Desk, Line, Paint, Stuff, blob, curve, disc, hang, lay, moved, poly, shade, slab, strip};
use crate::tale::saga::props::Item;

/// Foam where water lands: three torn sheets full of bumps, one in front of the other, flatter below. No bump is
/// higher than the foam allows, so still water gets a narrow fringe and a fall a whole cloud.
pub fn foam(d: &mut Desk, t: &Tray, at: Vec2, w: f32, h: f32, z: f32, rng: &mut Rng) {
    for (i, k) in [1.0f32, 0.80, 0.56].into_iter().enumerate() {
        let bumps = ((w * 5.0) as usize).clamp(10, 17) - 2 * i;
        let on = |a: f32| {
            let (s, c) = (a * TAU).sin_cos();
            vec2(c * w * 0.47 * k, if s > 0.0 { s } else { s * 0.55 } * h * 0.42 * k)
        };
        let marks: Vec<f32> = (0..bumps).map(|j| (j as f32 + 0.30 * rng.signed()) / bumps as f32).collect();
        let mut line = Line::new();
        for j in 0..bumps {
            let (p, q) = (on(marks[j]), on(if j + 1 < bumps { marks[j + 1] } else { marks[0] + 1.0 }));
            let way = q - p;
            let high = (way.length() * 0.5).min(h * 0.26) * rng.range(0.70, 1.15);
            let out = vec2(way.y, -way.x).normalized() * high;
            line.extend([p, p + way * 0.15 + out * 0.72, p + way * 0.48 + out, p + way * 0.84 + out * 0.68]);
        }
        let by = at + vec2(w * 0.10 * rng.signed() * i as f32, -h * 0.09 * i as f32);
        d.lay(&moved(&line, by), z + 0.055 * i as f32, t.foam.shade(-0.10 * (2 - i) as f32).of(Stuff::Rough));
    }
}

/// Tongues of water that shoot up where a fall lands: a crown with sharp points, `half` to both sides and up to `high`.
fn splash(half: f32, high: f32, rng: &mut Rng) -> Line {
    let n = 9;
    let mut out = vec![vec2(half, -0.12), vec2(-half, -0.12)];
    for i in 0..n {
        let k = lerp(-1.0, 1.0, (i as f32 + 0.5) / n as f32);
        let tall = high * (1.0 - 0.55 * k * k) * if i % 2 == 0 { rng.range(0.80, 1.0) } else { rng.range(0.48, 0.70) };
        out.extend([vec2(half * k * 1.22, tall), vec2(half * (k + 1.0 / n as f32), high * rng.range(0.14, 0.26))]);
    }
    out
}

/// Water that falls from `from` to `to` (x, y and half its width): strands that flow side by side, light and dark.
pub fn strands(d: &mut Desk, t: &Tray, from: [f32; 3], to: [f32; 3], z: f32, count: usize, rng: &mut Rng) {
    let n = 9;
    let (s1, s2) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
    let long = (from[1] - to[1]).abs().max(0.1);
    let turns = (long * 1.1).clamp(2.0, 7.0);
    let at = |f: f32, k: f32| {
        // It shoots over the edge first and widens on its way down; neighbours sway together.
        let wide = lerp(from[2], to[2], f.max(0.0).powf(0.7));
        let sway = 0.13 * (f * turns + s1 + k * 1.4).sin() + 0.06 * (f * turns * 2.3 + s2 - k * 2.0).sin();
        vec2(lerp(from[0], to[0], f) + wide * (k + sway * f.max(0.0).sqrt()), lerp(from[1], to[1], f))
    };
    let mut back: Line = (0..=n).map(|i| at(i as f32 / n as f32, -1.06)).collect();
    back.extend((0..=n).rev().map(|i| at(i as f32 / n as f32, 1.06)));
    d.lay(&back, z, Paint { low: t.water[1].low, ..t.water[2] });
    for i in 0..count {
        let k = (i as f32 * 0.618 + 0.21).fract() * 1.76 - 0.88;
        let (a, b) = (if i % 3 == 0 { 0.0 } else { rng.range(0.0, 0.30) }, if i % 3 == 2 { rng.range(0.55, 0.85) } else { 1.0 });
        let half = 1.0 / count as f32 * rng.range(0.55, 1.25);
        // Thin where it begins, thick in the middle, torn where it ends.
        let wide = |f: f32| half * (0.30 + (f * PI).sin().max(0.0).sqrt()) * if b < 1.0 && f > 0.99 { 0.05 } else { 1.0 };
        let side = |s: f32| -> Line { (0..=n).map(|j| j as f32 / n as f32).map(|f| at(lerp(a, b, f), k + s * wide(f))).collect() };
        let mut line = side(-1.0);
        line.extend(side(1.0).into_iter().rev());
        let p = [t.foam, t.water[0].shade(0.18), t.water[1], t.foam.shade(-0.07), t.water[2].shade(0.12)][i % 5];
        d.lay(&line, z + 0.03 + 0.024 * (i % 5) as f32, Paint { low: shade(p.low, 0.25), ..p }.tilt(-0.35 * k, 0.1));
    }
}

/// Crests from the right end to the left one: round valleys, and tips that lean over. Also returns the tips.
fn crests(half: f32, y: f32, high: f32, step: f32, rng: &mut Rng) -> (Line, Vec<(Vec2, f32, f32)>) {
    let n = (2.0 * half / step).round().max(2.0) as usize;
    let s = 2.0 * half / n as f32;
    let (mut line, mut tips) = (Line::new(), Vec::new());
    for i in 0..n {
        let x = half - s * i as f32;
        let h = high * rng.range(0.50, 1.15);
        for (a, b) in [(0.0, 0.0), (0.26, 0.05), (0.50, 0.34), (0.66, 0.78), (0.82, 1.0), (0.79, 0.62), (0.87, 0.22)] {
            line.push(vec2(x - s * a, y + h * b));
        }
        tips.push((vec2(x - s * 0.82, y + h), s, h));
    }
    line.push(vec2(-half, y));
    (line, tips)
}

/// A curl of foam.
fn curl(r: f32) -> Line {
    let n = 15;
    let way: Line = (0..=n)
        .map(|i| {
            let f = i as f32 / n as f32;
            Vec2::angled(PI * 0.9 - f * TAU * 1.45) * (r * lerp(1.0, 0.16, f))
        })
        .collect();
    strip(&way, r * 0.16, r * 0.24)
}

/// A stretch of river: rows of waves like the scenery of an old theatre, the last one is the nearest and lowest.
/// Both ends go down like the back of a wave and reach behind the next stretch, so no cut shows between them.
pub fn waves(t: &Tray, half: f32, high: f32, stones: bool, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.024);
    let rows = 5;
    for i in 0..rows {
        let f = i as f32 / (rows - 1) as f32;
        let (y, z) = (lerp(high, -0.10, f), -0.95 + 0.36 * i as f32);
        let (crest, tips) = crests(half, y, lerp(0.30, 0.42, f), lerp(1.0, 1.7, f), rng);
        let mut line = vec![vec2(half + 0.66, -2.6), vec2(half + 0.50, y - 0.95), vec2(half + 0.22, y - 0.30)];
        line.extend(crest);
        line.extend([vec2(-half - 0.26, y - 0.26), vec2(-half - 0.48, y - 0.90), vec2(-half - 0.66, -2.6)]);
        let p = [t.water[0], t.water[1], t.water[2], t.water[1].shade(-0.10), t.water[2].shade(-0.14)][i];
        d.lay(&line, z, Paint { edge: t.foam.top, low: shade(p.low, -0.30), ..p });
        for (j, (tip, s, h)) in tips.iter().enumerate() {
            if (j + i) % 2 == 0 {
                // Foam on the side of the wave that breaks.
                let at = |x: f32, y: f32| *tip + vec2(s * x, h * y);
                d.lay(&[at(-0.012, 0.03), at(0.03, -0.38), at(0.10, -0.22), at(0.13, -0.60), at(0.20, -0.36), at(0.30, -0.80), at(0.32, -0.46), at(0.16, -0.10)], z + 0.03, t.foam);
            } else if rng.chance(0.6) {
                let r = s * rng.range(0.15, 0.22);
                let at = *tip + vec2(s * 0.40, -h * 0.75 - r * 0.5);
                d.on(lay(at.x, at.y).z(z + 0.03), |d| {
                    d.lay(&curl(r), 0.0, if i % 2 == 0 { t.foam } else { t.water[0].shade(0.25) });
                });
            }
        }
        if stones && (i == 1 || i == 3) {
            for _ in 0..2 {
                let x = half * rng.range(-0.8, 0.8);
                let s = Rock { w: rng.range(0.8, 1.4), h: rng.range(0.7, 1.2), blunt: 0.35, lean: 0.6 * rng.signed(), foot: 0.7 };
                d.on(lay(x, y).z(z + 0.08), |d| rock(d, s, &t.strata[2], Some(t.cap()), rng));
                let l: Line = (0..9).map(|j| vec2(x + s.w * lerp(0.75, -0.75, j as f32 / 8.0), y + if j % 2 == 0 { 0.02 } else { 0.24 * rng.range(0.6, 1.2) })).collect();
                d.lay(&hang(l, y - 0.4), z + 0.24, t.foam);
            }
        }
    }
    Item::new(d, half).bob(0.07).hop(0.0).often(if stones { 0.6 } else { 1.0 })
}

/// What a stretch of canyon has.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Gorge {
    Plain,
    Fall,
    Den,
}

/// The wall of a canyon: sheet after sheet with soft edges, washed out by the water, each one nearer and
/// darker than the one behind it. At both ends they go down in tight folds behind the next stretch.
pub fn canyon(t: &Tray, half: f32, high: f32, what: Gorge, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.034);
    // Narrow and wide steps in turn: no rock wears away evenly.
    let steps: Vec<f32> = (0..11).map(|_| rng.range(0.45, 1.6)).collect();
    let all: f32 = steps.iter().sum();
    let mut levels = vec![1.0f32];
    for s in &steps {
        levels.push(levels[levels.len() - 1] - 0.82 * s / all);
    }
    // Points of the edge at the top, and of the way down at each end.
    let (n, side) = (22usize, 6usize);
    let (s1, s2, s3) = (rng.range(0.0, TAU), rng.range(0.0, TAU), rng.range(0.0, TAU));
    let gap = half * rng.range(-0.25, 0.25);
    let shift = rng.range(0.26, 0.40) * if rng.chance(0.5) { 1.0 } else { -1.0 };
    let ends = [rng.range(0.80, 0.90), rng.range(0.80, 0.90)];
    let mut lines: Vec<Line> = Vec::new();
    for (i, level) in levels.iter().enumerate() {
        let f = i as f32;
        let top = |u: f32| {
            let calm = 1.0 - u.powi(4);
            let wild = (u * 2.6 + s1 + f * shift).sin() * 0.60 + (u * 5.7 + s2 - f * shift * 1.7).sin() * 0.34 + (u * 11.0 + s3 + f * 1.3).sin() * 0.10;
            let x = u * half * (ends[usize::from(u > 0.0)] + 0.012 * f) + 0.30 * calm * (u * 7.0 + s3 + f * 0.6).sin();
            // The water has cut a way down through all sheets but the first.
            let cut = if what == Gorge::Fall && i > 0 { (-((x - gap) / (half * (0.11 + 0.014 * f))).powi(4)).exp() } else { 0.0 };
            vec2(x, high * level * (1.0 - 0.92 * cut) + high * 0.130 * calm * wild * (1.0 - 0.045 * f) * (1.0 - cut))
        };
        let down = |s: f32| -> Line {
            let (edge, foot) = (top(s), s * half * (1.04 + 0.012 * f));
            (0..side)
                .map(|k| {
                    let v = k as f32 / side as f32;
                    let x = lerp(foot, edge.x, v.powf(2.2)) + s * 0.20 * (v * 8.0 + s1 + 0.5 * f).sin() * (v * PI).sin();
                    vec2(x, lerp(-0.7, edge.y, 1.0 - (1.0 - v).powf(1.5)))
                })
                .collect()
        };
        let mut line = down(1.0);
        line.extend((0..=n).map(|j| top(lerp(1.0, -1.0, j as f32 / n as f32))));
        line.extend(down(-1.0).into_iter().rev());
        lines.push(line);
    }
    let deep = |i: usize| -1.70 + 0.21 * i as f32;
    // Where the edge of a sheet is above the place `x`.
    let edge = |i: usize, x: f32| {
        let l = &lines[i][side..=side + n];
        let k = l.windows(2).position(|p| p[1].x <= x).unwrap_or(n - 1);
        let (a, b) = (l[k], l[k + 1]);
        vec2(x, lerp(a.y, b.y, ((x - a.x) / (b.x - a.x).min(-1e-3)).clamp(0.0, 1.0)))
    };
    for (i, line) in lines.iter().enumerate() {
        let z = deep(i);
        // From the light on the rim down into the dark.
        let k = i as f32 / (lines.len() - 1) as f32;
        let p = if k < 0.45 { t.stone[0].shade(lerp(0.46, 0.0, k / 0.45)) } else if k < 0.85 { t.stone[1].shade(lerp(0.0, -0.46, (k - 0.45) / 0.4)) } else { t.water[2].shade(-0.30) };
        d.lay(&hang(line.clone(), -2.4), z, sunk(p.shade(if i % 2 == 0 { 0.05 } else { -0.05 }), 0.30));
        if t.winter && i % 3 == 0 && i < 9 {
            let mut top: Line = line[side..=side + n].iter().step_by(2).copied().collect();
            top.reverse();
            let (a, b) = (rng.below(3), 8 + rng.below(4));
            cover(&mut d, &top[a..b.min(top.len())], 0.22, z + 0.04, t.snow, rng);
        }
        // Trees on the rims, behind the sheet, so it hides their feet.
        if matches!(i, 1 | 4) {
            for k in 0..2 {
                let at = line[side + 2 + k * 10 + rng.below(8)];
                if what == Gorge::Fall && (at.x - gap).abs() < half * 0.3 {
                    continue;
                }
                let h = rng.range(0.9, 1.7);
                let tree = far_spruce(t, h, h * 0.40, rng);
                d.glue(&tree.model, lay(at.x, at.y - 0.18).z(z - 0.08));
            }
        }
        // Cracks run down from the edge.
        for _ in 0..if i < 9 && what != Gorge::Fall { 1 + i % 2 } else { 0 } {
            let at = edge(i, half * rng.range(-0.75, 0.75));
            let l = sliver(at + vec2(0.0, 0.01), at - vec2(0.22 * rng.signed(), rng.range(0.35, 1.0)), rng.range(0.06, 0.11), 0.10, rng);
            d.lay(&l, z + 0.035, p.shade(-0.36));
        }
        // Wind and water have hollowed out long, low caves below some of the edges.
        if what != Gorge::Fall && matches!(i, 2 | 5 | 7) {
            let mid = half * rng.range(-0.55, 0.55);
            let w = rng.range(0.55, 1.35);
            let h = ((edge(i, mid).y - edge(i + 1, mid).y) * 0.66).clamp(0.14, 0.60);
            for (k, p) in [(1.0f32, t.stone[2].shade(-0.42)), (0.72, t.hole)] {
                let on = |u: f32, up: f32| {
                    let x = mid + u * w * (0.3 + 0.7 * k);
                    vec2(x, edge(i + 1, x).y + up)
                };
                let mut l: Line = (0..=8).map(|j| lerp(1.0, -1.0, j as f32 / 8.0)).map(|u| on(u, h * k * ((1.0 - u * u).max(0.0).sqrt() * rng.range(0.70, 1.10) - 0.12))).collect();
                l.extend((0..=3).map(|j| on(lerp(-1.0, 1.0, j as f32 / 3.0), -0.20)));
                d.lay(&l, z + 0.12 - 0.08 * k, p);
            }
        }
    }
    match what {
        Gorge::Plain => {}
        Gorge::Fall => {
            strands(&mut d, t, [gap, high * 0.98, half * 0.07], [gap, high * 0.12, half * 0.13], -1.64, 9, rng);
            foam(&mut d, t, vec2(gap, high * 0.15), half * 0.34, high * 0.09, 0.66, rng);
        }
        Gorge::Den => {
            let at = vec2(gap, high * 0.42);
            // On the nearest sheet that is still behind it.
            let last = (0..lines.len()).rev().find(|i| edge(*i, gap).y > at.y - half * 0.05).unwrap_or(0);
            den(&mut d, t, at, half * 0.34, deep(last) + 0.04, rng);
        }
    }
    Item::new(d, half).hop(0.0).often(match what {
        Gorge::Plain => 1.0,
        Gorge::Fall => 0.7,
        Gorge::Den => 0.3,
    })
}

/// Rocks in the water with foam around their feet.
pub fn river_stones(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    for (i, (x, h, w)) in [(-0.55f32, 1.5f32, 1.5f32), (0.75, 1.05, 1.4), (0.10, 0.72, 1.1)].into_iter().enumerate() {
        let s = Rock::new(w * rng.range(0.9, 1.1), h * rng.range(0.9, 1.15), 0.42, 0.7 * rng.signed());
        d.on(lay(x, 0.0).z(0.14 * i as f32), |d| rock(d, s, &t.strata[1 + i % 2], Some(t.cap()), rng));
    }
    foam(&mut d, t, vec2(-0.1, 0.02), 2.9, 0.42, 0.44, rng);
    Item::new(d, 1.4).gap(1.4)
}

/// Reeds: blades like swords and dark heads on long stalks.
pub fn reeds(d: &mut Desk, h: f32, w: f32, count: usize, papers: [Paint; 3], rng: &mut Rng) {
    d.sway = Some((0.0, h));
    for i in 0..count {
        let k = (i as f32 * 0.618).fract() * 2.0 - 1.0;
        let (x, tall) = (k * w * 0.5, h * rng.range(0.55, 1.0));
        let lean = (k * 0.30 + 0.14 * rng.signed()) * tall;
        let z = 0.03 * (i % 6) as f32;
        if i % 4 == 1 {
            let top = vec2(x + lean * 0.4, tall);
            d.lay(&strip(&[vec2(x, -0.1), vec2(x + lean * 0.12, tall * 0.55), top], h * 0.020, h * 0.012), z, papers[1]);
            let (a, b) = (h * 0.026, h * 0.17);
            d.lay(&poly(&[(top.x, top.y + b * 0.75), (top.x - a * 0.5, top.y + b * 0.38), (top.x - a, top.y + b * 0.22), (top.x - a, top.y - b * 0.72), (top.x, top.y - b), (top.x + a, top.y - b * 0.72), (top.x + a, top.y + b * 0.22), (top.x + a * 0.5, top.y + b * 0.38)]), z + 0.02, papers[2]);
        } else {
            // Every second blade is broken.
            let mut way = vec![vec2(x, -0.1), vec2(x + lean * 0.25, tall * 0.45), vec2(x + lean * 0.8, tall * 0.85)];
            way.push(if i % 5 == 3 { vec2(x + lean * 1.6 + h * 0.10 * k.signum(), tall * 0.62) } else { vec2(x + lean * 1.25, tall) });
            d.lay(&strip(&way, h * 0.052, h * 0.006), z, sunk(papers[i % 2], 0.30).tilt(0.35 * k, 0.0));
        }
    }
    d.sway = None;
}

/// A jetty nobody has repaired for years, and the boat that sank beside it.
pub fn jetty(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014);
    let deck = 0.82;
    for (i, (x, h)) in [(-2.1f32, 1.55f32), (-1.0, 1.10), (0.1, 1.62), (1.15, 0.95)].into_iter().enumerate() {
        for (z, s) in [(-0.30f32, -0.22f32), (0.22, 0.0)] {
            let lean = 0.10 * rng.signed() + 0.05 * i as f32;
            let l = strip(&[vec2(x + s, -0.5), vec2(x + s + lean * 0.5, h * 0.5), vec2(x + s + lean, h * rng.range(0.92, 1.05))], 0.19, 0.15);
            d.lay(&l, z, sunk(t.wood[if s < 0.0 { 2 } else { 1 }], 0.4).of(Stuff::Bark));
            d.lay(&poly(&[(x + s + lean - 0.09, h * 0.94), (x + s + lean + 0.08, h * 0.90), (x + s + lean + 0.06, h * 1.02), (x + s + lean - 0.05, h * 1.05)]), z + 0.02, t.cap());
        }
    }
    let mut x = -2.5;
    let mut i = 0;
    while x < 1.3 && i < 14 {
        let w = rng.range(0.26, 0.36);
        let drop = if x > 0.3 { (x - 0.3) * 0.42 } else { 0.0 };
        let l = poly(&[(0.0, 0.0), (w * 0.94, 0.01), (w * 0.94, 0.09), (0.0, 0.10)]);
        // One board is missing, one hangs down.
        if i != 5 {
            d.on(lay(x, deck - drop).turn(if i == 8 { -1.05 } else { 0.05 * rng.signed() - drop * 0.3 }).z(0.26 + 0.015 * (i % 2) as f32), |d| {
                d.lay(&l, 0.0, t.wood[i % 2].shade(0.08 * rng.signed()).of(Stuff::Strips));
            });
        }
        d.floor(&[vec2(x, deck + 0.10 - drop), vec2(x + w * 0.9, deck + 0.10 - drop)], -0.32, 0.26, t.wood[0].shade(0.10 * rng.signed()).of(Stuff::Strips));
        x += w;
        i += 1;
    }
    d.lay(&poly(&[(-2.5, deck - 0.14), (0.7, deck - 0.12), (0.7, deck - 0.02), (-2.5, deck - 0.03)]), 0.235, t.wood[2].of(Stuff::Strips));
    rope(&mut d, vec2(-2.05, 1.45), vec2(0.12, 1.50), 0.34, 0.060, 0.34, t.rope);
    // The boat lies on its side, half of it under water.
    d.on(lay(1.75, 0.18).turn(-0.30).z(0.46), |d| {
        let hull = poly(&[(-1.25, 0.62), (-0.95, 0.12), (-0.45, -0.22), (0.45, -0.24), (0.98, 0.08), (1.35, 0.72), (0.80, 0.42), (0.05, 0.34), (-0.70, 0.40)]);
        d.lay(&hull, 0.0, sunk(t.wood[0], 0.35).of(Stuff::Strips));
        d.lay(&poly(&[(-1.22, 0.60), (-0.70, 0.40), (0.05, 0.34), (0.80, 0.42), (1.33, 0.71), (0.84, 0.32), (0.05, 0.22), (-0.74, 0.29)]), 0.03, t.wood[1].shade(0.16));
        for (y, k) in [(0.10f32, 0.92f32), (-0.03, 0.74)] {
            d.lay(&poly(&[(-0.98 * k, y + 0.12), (0.0, y - 0.03), (0.98 * k, y + 0.10), (0.96 * k, y + 0.07), (0.0, y - 0.07), (-0.96 * k, y + 0.09)]), 0.03, t.wood[2]);
        }
        d.lay(&poly(&[(0.12, 0.10), (0.38, 0.18), (0.55, 0.02), (0.36, -0.10), (0.20, -0.02)]), 0.035, t.hole);
    });
    foam(&mut d, t, vec2(1.8, -0.06), 2.6, 0.34, 0.62, rng);
    Item::new(d, 2.7).gap(1.6).often(0.6)
}

/// The wheel itself, 1.55 m in radius, around the middle.
fn wheel(t: &Tray) -> Desk {
    let mut d = Desk::new(0.016);
    let r = 1.55;
    let ring = |a: f32, b: f32, z: f32, p: Paint, d: &mut Desk| {
        d.lay_open(&disc(a, 18), &[disc(b, 18)], z, p.of(Stuff::Bark));
    };
    ring(r * 0.90, r * 0.77, -0.12, t.wood[2], &mut d);
    for i in 0..12 {
        d.on(lay(0.0, 0.0).turn(i as f32 / 12.0 * TAU), |d| {
            d.lay(&poly(&[(r * 0.70, -0.10), (r * 1.00, -0.13), (r * 1.03, 0.05), (r * 0.72, 0.06)]), -0.04 + 0.015 * (i % 2) as f32, t.wood[if i % 3 == 0 { 0 } else { 1 }].shade(0.10).of(Stuff::Strips));
        });
    }
    for i in 0..4 {
        d.on(lay(0.0, 0.0).turn(i as f32 / 8.0 * TAU + 0.2), |d| {
            d.lay(&poly(&[(-r * 0.84, -0.06), (r * 0.84, -0.05), (r * 0.84, 0.06), (-r * 0.84, 0.05)]), 0.01 + 0.012 * i as f32, t.wood[i % 2].of(Stuff::Strips));
        });
    }
    ring(r * 0.86, r * 0.72, 0.075, t.wood[1], &mut d);
    d.lay(&disc(0.24, 8), 0.095, t.wood[2]);
    d.lay(&disc(0.11, 6), 0.115, t.iron.shade(0.2));
    d
}

/// A mill that has lost its miller; the wheel still turns.
pub fn water_mill(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    // The house: a foot of stone, a crooked wall of boards, a roof with holes.
    d.on(lay(-1.55, 0.0).z(-0.30), |d| {
        d.lay(&poly(&[(-1.25, -0.2), (1.35, -0.2), (1.28, 1.35), (-1.18, 1.35)]), 0.0, sunk(t.stone[2], 0.35).of(Stuff::Crumpled));
        for i in 0..16 {
            let (row, col) = (i / 4, i % 4);
            let (x, y) = (lerp(-0.92, 0.95, col as f32 / 3.0) + if row % 2 == 0 { 0.14 } else { -0.10 }, 0.16 + 0.33 * row as f32);
            let l = blob(rng, 0.29, 0.145, 6, 0.14);
            d.on(lay(x, y).z(0.035 + 0.01 * (i % 2) as f32), |d| {
                d.lay(&l, 0.0, t.stone[i % 2].shade(0.12 * rng.signed()).of(Stuff::Crumpled));
            });
        }
        d.lay(&poly(&[(-1.10, 1.30), (1.18, 1.30), (1.10, 2.75), (0.05, 4.05), (-1.06, 2.70)]), 0.01, t.wood[2].shade(-0.10).of(Stuff::Bark));
        for i in 0..8 {
            let x = lerp(-0.96, 0.98, i as f32 / 7.0);
            let top = 2.70 + 1.12 * (1.0 - x.abs()) + 0.05 * rng.signed();
            let low = if i == 5 { 1.9 } else { 1.30 + 0.06 * rng.signed() };
            d.lay(&poly(&[(x - 0.12, low), (x + 0.12, low + 0.03), (x + 0.115, top - 0.10), (x - 0.115, top)]), 0.03 + 0.012 * (i % 2) as f32, sunk(t.wood[i % 2], 0.2).shade(0.10 * rng.signed()).of(Stuff::Bark));
        }
        d.lay(&poly(&[(-0.34, 1.86), (0.12, 1.86), (0.14, 2.52), (-0.10, 2.70), (-0.34, 2.50)]), 0.075, t.ember.glow(0.7));
        d.lay(&poly(&[(-0.14, 1.84), (-0.08, 1.84), (-0.07, 2.66), (-0.13, 2.66)]), 0.09, t.wood[2]);
        d.lay(&poly(&[(-0.36, 2.18), (0.14, 2.20), (0.14, 2.26), (-0.36, 2.24)]), 0.095, t.wood[2]);
        for s in [-1.0f32, 1.0] {
            for row in 0..5 {
                let f = row as f32 / 5.0;
                let (a, b) = (vec2(s * lerp(1.52, 0.10, f), lerp(2.38, 4.10, f)), vec2(s * lerp(1.52, 0.10, f + 0.27), lerp(2.38, 4.10, f + 0.27)));
                let n = vec2(s * 0.10, 0.07);
                let mut l = vec![a - n * 0.4, b - n * 0.4, b + n * 0.8, a + n * 1.2];
                if row == 2 && s > 0.0 {
                    l[0] = a + (b - a) * 0.35;
                }
                d.lay(&l, 0.14 - 0.012 * row as f32, t.cloth.of(Stuff::Bark).shade(-0.34 + 0.09 * (row % 2) as f32 - if s > 0.0 { 0.14 } else { 0.0 }));
            }
        }
        if t.winter {
            cover(d, &[vec2(-1.5, 2.55), vec2(-0.8, 3.38), vec2(-0.05, 4.24), vec2(0.8, 3.36), vec2(1.5, 2.55)], 0.34, 0.17, t.snow, rng);
        }
    });
    // Water runs through a trough onto the wheel.
    d.lay(&poly(&[(-0.60, 3.42), (1.20, 3.24), (1.20, 3.40), (-0.60, 3.60)]), 0.10, t.wood[1].of(Stuff::Strips));
    d.lay(&poly(&[(-0.60, 3.60), (1.24, 3.40), (1.36, 3.30), (1.30, 3.44), (0.4, 3.56), (-0.60, 3.68)]), 0.08, t.foam);
    strands(&mut d, t, [1.26, 3.40, 0.10], [1.70, 0.05, 0.24], 0.02, 5, rng);
    for x in [0.55f32, 1.02] {
        d.lay(&strip(&[vec2(x + 0.10, -0.3), vec2(x, 3.30)], 0.12, 0.10), -0.02, t.wood[2].of(Stuff::Bark));
    }
    d.lay(&slab(0.20, 1.75), 0.10, t.wood[2].of(Stuff::Bark));
    foam(&mut d, t, vec2(0.55, 0.02), 3.1, 0.46, 0.66, rng);
    Item::new(d, 2.9).gap(1.8).often(0.45).turning(wheel(t).done(), 0.25, 1.62, 0.40, -0.55)
}

/// Wood that the river has washed up, white as bones.
pub fn driftwood(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010);
    for i in 0..5 {
        let (x, a) = (lerp(-0.7, 0.5, i as f32 / 4.0), rng.range(0.15, 0.70) * if i % 2 == 0 { 1.0 } else { -1.0 });
        let v = Vec2::angled(a) * rng.range(0.7, 1.1) * if a > 0.0 { 1.0 } else { -1.0 };
        let v = vec2(v.x, v.y.abs());
        let from = vec2(x, -0.05);
        let way = [from, from + v * 0.45 + vec2(0.0, 0.10), from + v];
        let l = thorny(&way, 0.13, 0.025, 0.12, rng);
        d.lay(&l, 0.05 * i as f32, sunk(t.bone, 0.30).shade(-0.14 * (i % 3) as f32).of(Stuff::Bark));
    }
    if t.winter {
        cover(&mut d, &[vec2(-0.6, 0.20), vec2(0.0, 0.34), vec2(0.6, 0.22)], 0.14, 0.28, t.snow, rng);
    }
    Item::new(d, 0.9).gap(1.6)
}

/// A waterfall behind the road, 7 m wide and 12 m high: it falls over three steps between torn rock, foam at its foot.
pub fn waterfall(hues: &Hues, rng: &mut Rng) -> Item {
    let t = Tray::new(hues, Season::Summer, false);
    let mut d = Desk::new(0.032);
    let mut line = crooked(vec2(-3.4, -0.6), vec2(-3.0, 11.6), 9, 0.14, rng);
    // Broken peaks above the edge over which it falls.
    line.extend([(-2.75f32, 12.7f32), (-2.2, 11.9), (-1.75, 13.0), (-1.15, 12.1), (-0.85, 12.4), (-0.5, 11.9), (0.6, 11.9), (0.95, 12.6), (1.35, 12.0), (1.9, 13.3), (2.35, 12.2), (2.7, 12.6)].map(|(x, y)| vec2(x, y + 0.25 * rng.signed())));
    line.extend(crooked(vec2(3.0, 11.8), vec2(3.4, -0.6), 9, 0.14, rng));
    d.lay(&line, -0.86, sunk(t.strata[1][2], 0.40).shade(-0.06).of(Stuff::Crumpled));
    for (x, w, h) in [(-2.45f32, 1.7f32, 13.9f32), (-1.25, 1.2, 12.9), (1.35, 1.5, 13.4), (2.55, 1.6, 14.4)] {
        let s = Rock { w, h: h + 0.4 * rng.signed(), blunt: 0.55, lean: -0.4 * x.signum(), foot: 0.4 };
        d.on(lay(x, 0.0).z(-0.80), |d| pillar(d, s, &t.strata[1], Some(t.moss), rng));
    }
    // Each step: where it begins and ends, how wide it is, how near.
    let steps = [([0.35f32, 11.9f32, 0.50f32], [0.20f32, 8.10f32, 0.66f32], -0.52f32), ([0.0, 8.05, 0.80], [-0.25, 4.45, 1.02], -0.16), ([-0.15, 4.40, 1.30], [0.0, 0.05, 1.80], 0.24)];
    for (i, (from, to, z)) in steps.into_iter().enumerate() {
        strands(&mut d, &t, from, to, z, 8 + i, rng);
        // It lands in front of the next step, so nobody sees where that one begins.
        let near = steps.get(i + 1).map_or(z, |s| s.2);
        let at = vec2(to[0], to[1] + 0.02);
        d.lay(&moved(&splash(to[2] * 1.30, 0.80 + 0.12 * i as f32, rng), at), near + 0.15, t.foam.shade(-0.16).of(Stuff::Rough));
        foam(&mut d, &t, at, to[2] * 2.8, [0.60, 0.72, 1.25][i], near + 0.20, rng);
    }
    // Rock on both sides comes nearer from step to step.
    for (x, w, h, z, tone) in [(-2.20f32, 2.1f32, 11.4f32, -0.44f32, 1usize), (2.35, 2.0, 11.8, -0.44, 1), (-2.45, 2.0, 8.6, -0.06, 0), (2.30, 2.3, 8.2, -0.06, 2), (-2.70, 1.6, 5.2, 0.34, 2), (2.75, 1.6, 4.7, 0.34, 1)] {
        let s = Rock { w, h, blunt: 0.62, lean: -0.5 * x.signum(), foot: 0.6 };
        d.on(lay(x, 0.0).z(z), |d| pillar(d, s, &t.strata[tone], Some(t.moss), rng));
    }
    for (x, y, h, z) in [(-2.9f32, 8.4f32, 1.9f32, -0.12f32), (2.7, 8.0, 1.7, -0.12), (-2.9, 5.0, 1.5, 0.28), (3.0, 4.5, 1.8, 0.28)] {
        let tree = far_spruce(&t, h, h * 0.42, rng);
        d.glue(&tree.model, lay(x, y).z(z));
    }
    for (x, w, h) in [(-2.95f32, 1.5f32, 2.6f32), (2.85, 1.4, 2.2), (-1.75, 1.0, 0.8), (1.9, 1.1, 0.9), (0.55, 0.7, 0.55)] {
        d.on(lay(x, -0.1).z(0.66), |d| rock(d, Rock::new(w, h, 0.4, 0.3), &t.strata[2], Some(t.moss), rng));
    }
    foam(&mut d, &t, vec2(0.0, 0.10), 5.4, 1.15, 0.86, rng);
    // Drops that jump off.
    for i in 0..6 {
        let at = vec2(rng.range(-1.9, 1.9), [0.7, 1.1, 4.9][i % 3] + rng.range(0.0, 0.5));
        let l = blob(rng, 0.055, 0.075, 5, 0.3);
        fine(&mut d, 0.010, |d| {
            d.lay(&moved(&l, at), 1.02, t.foam);
        });
    }
    let mist = sliver(vec2(-2.4, 0.30), vec2(2.4, 0.42), 0.5, 0.2, rng);
    d.lay(&mist, 0.80, t.foam.shade(-0.22).of(Stuff::Rough));
    let pool = curve(&[vec2(3.5, -0.55), vec2(3.0, 0.06), vec2(2.0, 0.22), vec2(0.6, 0.10), vec2(-1.0, 0.24), vec2(-2.4, 0.10), vec2(-3.1, 0.14), vec2(-3.5, -0.50)], 3);
    d.lay(&hang(pool, -0.7), 1.06, Paint { edge: t.foam.top, ..t.water[1] });
    Item::new(d, 3.5).sink(0.0).hop(0.0)
}
