//! Cuts that come up again and again out in the wild: broken rock, thorny wood, snow that lies on
//! things, bones, ropes and chains.

use std::f32::consts::PI;

use egui::{Vec2, vec2};

use crate::progress_bar::scene::rng::{Rgb, Rng, lerp, mix_rgb, noise1};
use crate::tale::saga::air::{Hue, Hues, screen};
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Desk, Line, Paint, Stuff, curve, lay, poly, shade, strip};

/// All the papers one country is cut from.
pub struct Tray {
    pub season: Season,
    /// Snow lies on everything.
    pub winter: bool,
    /// Needles in the shade and in the light.
    pub needle: [Paint; 2],
    /// Leaves or blossoms, from the back to the front.
    pub leaf: [Paint; 3],
    /// Wood in the light, in between and in the shade.
    pub wood: [Paint; 3],
    /// Rock in the light, in between and in the shade.
    pub stone: [Paint; 3],
    /// The same for four kinds of rock, from the pale one far away to the dark one in front.
    pub strata: [[Paint; 3]; 4],
    pub moss: Paint,
    pub snow: Paint,
    /// Water from the light one to the deep one, and the white on top of it.
    pub water: [Paint; 3],
    pub foam: Paint,
    pub ice: [Paint; 3],
    pub bone: Paint,
    pub iron: Paint,
    pub rope: Paint,
    pub cloth: Paint,
    /// Shapes in front of everything.
    pub dark: Paint,
    /// Warm light, as light and as paper.
    pub warm: Rgb,
    pub ember: Paint,
    /// Holes in things: nothing can be seen in there.
    pub hole: Paint,
}

impl Tray {
    pub fn new(hues: &Hues, season: Season, snowy: bool) -> Self {
        let c = |h: Hue| screen(hues[h]);
        let m = |a: Rgb, b: Rgb, k: f32| Paint::new(mix_rgb(a, b, k));
        let p = |h: Hue| Paint::new(c(h));
        let (fire, lamp, water) = (c(Hue::Fire), c(Hue::Lamp), c(Hue::Water));
        let white = [0.97, 0.98, 1.0];
        let leaf = match season {
            Season::Spring => [m(c(Hue::Leaf1), c(Hue::Trunk), 0.30), m(c(Hue::Leaf0), lamp, 0.42), m(c(Hue::Leaf2), lamp, 0.72)],
            Season::Autumn => [m(fire, [0.42, 0.05, 0.07], 0.70), m(fire, [0.78, 0.15, 0.06], 0.55), m(fire, lamp, 0.10)],
            _ => {
                let [a, b, l] = if season == Season::Summer { hues.summer() } else { [Hue::Leaf0, Hue::Leaf1, Hue::Leaf2].map(c) };
                [Paint::new(b).shade(-0.16), Paint::new(a), m(a, l, 0.55)]
            }
        };
        let trunk = c(Hue::Trunk);
        let (stone, stone2) = (c(Hue::Stone), c(Hue::Stone2));
        let kind = |a: Rgb, b: Rgb| [Paint::new(shade(a, 0.15)), m(a, b, 0.5), Paint::new(shade(b, -0.24))];
        let ice = mix_rgb(water, white, 0.52);
        Self {
            season,
            winter: snowy || season == Season::Winter,
            needle: [p(Hue::Pine1), p(Hue::Pine0).shade(0.05)],
            leaf,
            wood: [m(trunk, c(Hue::Road), 0.34), m(trunk, c(Hue::Road), 0.10), Paint::new(shade(trunk, -0.30))],
            stone: kind(stone, stone2),
            strata: [
                kind(mix_rgb(stone, c(Hue::Hill0), 0.55), mix_rgb(stone2, c(Hue::Hill1), 0.40)),
                kind(stone, stone2),
                kind(mix_rgb(stone2, c(Hue::Hill1), 0.45), mix_rgb(stone2, c(Hue::Hill2), 0.55)),
                kind(mix_rgb(stone2, c(Hue::Pine0), 0.45), mix_rgb(stone2, c(Hue::Pine1), 0.62)),
            ],
            moss: m(c(Hue::Turf), c(Hue::Leaf0), 0.5),
            snow: Paint::new(white),
            water: [m(water, white, 0.36), Paint::new(water), Paint::new(shade(water, -0.34))],
            foam: m(water, white, 0.90),
            ice: [m(ice, white, 0.55), Paint::new(ice), m(water, c(Hue::Front), 0.18)],
            bone: m([0.91, 0.87, 0.77], c(Hue::Haze), 0.12),
            iron: m([0.15, 0.15, 0.18], c(Hue::Front), 0.30).foil(0.5),
            rope: m([0.74, 0.62, 0.44], c(Hue::Road), 0.35),
            cloth: p(Hue::Leaf2).of(Stuff::Cloth),
            dark: p(Hue::Front),
            warm: hues[Hue::Lamp],
            ember: Paint::new(mix_rgb(fire, lamp, 0.35)).glow(0.95).of(Stuff::Tissue),
            hole: Paint::new(shade(c(Hue::Front), -0.55)),
        }
    }

    /// What lies on top of things here: snow in winter, else moss.
    pub fn cap(&self) -> Paint {
        if self.winter { self.snow } else { self.moss }
    }
}

/// Darker towards the ground, as everything is that stands in a wood or a gorge.
pub fn sunk(p: Paint, k: f32) -> Paint {
    Paint { low: shade(p.low, -k), ..p }
}

/// Cuts something fine: with a narrower edge than the rest of the desk.
pub fn fine<R>(d: &mut Desk, edge: f32, f: impl FnOnce(&mut Desk) -> R) -> R {
    let old = (d.edge, d.thick);
    (d.edge, d.thick) = (edge, edge * 1.6);
    let r = f(d);
    (d.edge, d.thick) = old;
    r
}

/// From `a` to `b` like the edge of broken rock: long and short steps, none of them straight. Both ends stay.
pub fn crooked(a: Vec2, b: Vec2, steps: usize, wild: f32, rng: &mut Rng) -> Line {
    let d = b - a;
    let side = vec2(-d.y, d.x).normalized();
    let parts: Vec<f32> = (0..steps.max(1)).map(|_| rng.range(0.35, 1.65)).collect();
    let all: f32 = parts.iter().sum();
    let mut out = vec![a];
    let mut at = 0.0;
    for (i, p) in parts.iter().take(steps.saturating_sub(1)).enumerate() {
        at += p / all;
        let way = if i % 2 == 0 { 1.0 } else { -1.0 };
        out.push(a + d * at + side * (wild * way * rng.range(0.10, 1.0)));
    }
    out.push(b);
    out
}

/// A shape with a point at both ends: bark, strands of water, twigs, blades.
pub fn sliver(from: Vec2, to: Vec2, wide: f32, wave: f32, rng: &mut Rng) -> Line {
    let n = 5;
    let d = to - from;
    let side = vec2(-d.y, d.x).normalized();
    let salt = rng.range(0.0, 900.0);
    let at = |i: usize, s: f32| {
        let t = i as f32 / n as f32;
        let belly = (t * PI).sin().max(0.0).powf(0.6);
        from + d * t + side * (belly * (s * wide * 0.5 + wave * noise1(salt + t * 3.0)))
    };
    let mut out: Line = (0..=n).map(|i| at(i, 1.0)).collect();
    out.extend((1..n).rev().map(|i| at(i, -1.0)));
    out
}

/// A single pointed leaf, about 2 long; to be made smaller and turned.
pub fn leaflet(d: &mut Desk, p: Paint) {
    d.lay(&poly(&[(-1.0, 0.0), (0.0, -0.50), (1.5, 0.0), (0.0, 0.55)]), 0.0, p);
}

/// Snow or moss on an edge: it follows `top` from left to right and hangs down in teeth, `deep` at most.
pub fn cover(d: &mut Desk, top: &[Vec2], deep: f32, z: f32, p: Paint, rng: &mut Rng) {
    let n = top.len();
    if n < 2 {
        return;
    }
    let mut line: Line = (0..n).map(|i| top[i] + vec2(0.0, if i == 0 || i == n - 1 { 0.0 } else { deep * rng.range(0.16, 0.36) })).collect();
    for i in (0..n - 1).rev() {
        let (a, b) = (top[i], top[i + 1]);
        let count = (((b - a).length() / (deep * 0.85).max(0.02)).round() as usize).clamp(1, 6);
        for k in (0..count).rev() {
            let at = |t: f32| a + (b - a) * ((k as f32 + t) / count as f32);
            line.push(at(0.72) - vec2(0.0, deep * rng.range(0.12, 0.32)));
            line.push(at(0.32) - vec2(0.0, deep * rng.range(0.50, 1.15)));
        }
    }
    d.lay(&line, z, p.of(Stuff::Rough));
}

/// How a rock is cut.
#[derive(Clone, Copy)]
pub struct Rock {
    pub w: f32,
    pub h: f32,
    /// 0 is a needle, 1 a block.
    pub blunt: f32,
    /// Where its top is: -1 left, 1 right.
    pub lean: f32,
    /// How far it goes down below y = 0.
    pub foot: f32,
}

impl Rock {
    pub fn new(w: f32, h: f32, blunt: f32, lean: f32) -> Self {
        Self { w, h, blunt, lean, foot: 0.12 * h.min(2.5) + 0.05 }
    }
}

/// A broken rock: its body, the side in the shade, two plates in the light, a crack, and snow or moss on top.
pub fn rock(d: &mut Desk, r: Rock, stone: &[Paint; 3], top: Option<Paint>, rng: &mut Rng) {
    let (half, blunt, foot) = (r.w * 0.5, r.blunt.max(0.08), -r.foot);
    let mid = r.lean * half * (1.0 - blunt);
    let tall = r.h + r.foot;
    let steps = 3 + (tall * 0.55).min(4.0) as usize;
    let rough = (r.w * 0.075).min(0.16);
    let mut shoulder = |s: f32| vec2(mid + s * half * blunt * rng.range(0.7, 1.0), r.h * rng.range(0.82, 0.95));
    let (a, b) = (shoulder(-1.0), shoulder(1.0));
    let peak = vec2(lerp(a.x, b.x, rng.range(0.22, 0.70)), r.h);
    let left = crooked(vec2(-half, foot), a, steps, rough, rng);
    let right = crooked(b, vec2(half, foot), steps, rough, rng);
    let mut line = left.clone();
    line.push(peak);
    line.extend(&right);
    let gap = d.edge * 2.4;
    d.lay(&line, 0.0, sunk(stone[1], 0.34).of(Stuff::Crumpled));
    // Light and shade meet along a ridge that runs from the top to the foot.
    let m = steps + 1;
    let end = vec2(half * rng.range(-0.15, 0.40), foot);
    let ridge: Line = (0..=m)
        .map(|i| {
            let t = i as f32 / m as f32;
            let zig = if i % 2 == 0 { 1.0 } else { -1.0 } * (t * 2.0).min(1.0) * rng.range(0.3, 1.1);
            peak + (end - peak) * t + vec2(rough * 1.1 * if i == m { 0.0 } else { zig }, 0.0)
        })
        .collect();
    let e = d.edge * 1.5;
    let mut dark = ridge.clone();
    dark.extend(right.iter().rev().map(|q| *q - vec2(e, e)));
    d.lay(&dark, gap, sunk(stone[2], 0.36).of(Stuff::Crumpled).tilt(0.50, -0.12));
    // Plates that broke along the ridge, so their edges fit both sides.
    let (l, q) = (left.len() - 1, ridge.len() - 1);
    for (from, to, light) in [(0.52, 1.0, 0.0), (0.06, 0.44, -0.12)] {
        let on = |f: f32, n: usize| ((f * n as f32).round() as usize).min(n);
        let mut plate: Line = left[on(from, l)..=on(to, l)].iter().map(|v| *v + vec2(e * 1.2, -e * 0.4)).collect();
        plate.extend(ridge[on(1.0 - to, q)..=on(1.0 - from, q)].iter().map(|v| *v - vec2(e * 1.6, 0.0)));
        d.lay(&plate, gap * 1.6, sunk(stone[0], 0.22).shade(light + 0.05 * rng.signed()).of(Stuff::Crumpled).tilt(-0.28, 0.16));
    }
    if r.h > 0.7 {
        let at = ridge[1 + rng.below(q.max(2) - 1)] - vec2(half * 0.10, 0.0);
        let to = at + vec2(-half * rng.range(0.15, 0.55), -tall * rng.range(0.10, 0.22));
        let crack = [at, between(at, to, 0.45) + vec2(-half * 0.10, 0.0), to, between(at, to, 0.55) + vec2(half * 0.05, -0.02)];
        d.lay(&crack, gap * 2.2, stone[2].shade(-0.45));
    }
    if let Some(p) = top {
        let mut edge: Line = left[l - 1..].to_vec();
        edge.push(peak);
        edge.extend(&right[..2]);
        // It never lies on both sides in the same way.
        match rng.below(3) {
            0 => edge.truncate(4),
            1 => edge.drain(..1).for_each(drop),
            _ => {}
        }
        // Only where something can lie: not down the steep sides.
        for v in &mut edge {
            v.y = v.y.max(r.h * 0.70);
        }
        cover(d, &edge, (r.h * 0.15).min(r.w * 0.26).min(0.36) * rng.range(0.7, 1.1), gap * 2.8, p, rng);
    }
}

/// A tower of rock in pleats, like folded card: they run from its broken crown down to its foot, light and dark in turn.
pub fn pillar(d: &mut Desk, r: Rock, stone: &[Paint; 3], top: Option<Paint>, rng: &mut Rng) {
    let half = r.w * 0.5;
    let n = 4 + rng.below(2);
    let steps = 4 + (r.h * 0.22).min(3.0) as usize;
    let high = ((r.lean * 0.5 + 0.5) * n as f32).round().clamp(0.0, n as f32) as usize;
    let crown: Line = (0..=n)
        .map(|i| {
            let far = (i as f32 - high as f32).abs() / n as f32;
            let notch = if i % 2 == high % 2 { 0.0 } else { (r.h * 0.10).min(r.w * 0.30) * rng.range(0.4, 1.0) };
            let x = lerp(-half * 0.88, half * 0.88, i as f32 / n as f32) + if i == 0 || i == n { 0.0 } else { half * 0.13 * rng.signed() };
            vec2(x, r.h - (1.0 - r.blunt) * far * r.h.min(r.w * 1.8) - notch)
        })
        .collect();
    let lines: Vec<Line> = (0..=n)
        .map(|i| {
            let foot = vec2(lerp(-half * 1.06, half * 1.06, i as f32 / n as f32) + half * 0.10 * rng.signed(), -r.foot);
            crooked(crown[i], foot, steps, (r.w * 0.045).min(0.11), rng)
        })
        .collect();
    let mut outline: Line = lines[0].iter().rev().copied().collect();
    outline.extend(&crown[1..n]);
    outline.extend(&lines[n]);
    d.lay(&outline, 0.0, sunk(stone[1], 0.42).shade(-0.12).of(Stuff::Crumpled));
    let gap = d.edge * 2.0;
    let e = d.edge * 1.2;
    for i in 0..n {
        let light = i % 2 == 0;
        // Some pleats broke off below the crown, some end above the ground, and long ones are broken across:
        // without that they would look like boards.
        let end = steps - usize::from(rng.chance(0.4));
        let mut marks = vec![0, end];
        if r.h > r.w * 3.4 {
            let first = 1 + rng.below(2);
            marks = vec![0, first, (end - 1 - rng.below(2)).max(first), end];
            marks.dedup();
        }
        for (k, m) in marks.windows(2).enumerate() {
            let mut part: Line = lines[i][m[0]..=m[1]].iter().map(|p| *p + vec2(e, 0.0)).collect();
            part.extend(lines[i + 1][m[0]..=m[1]].iter().rev().map(|p| *p - vec2(e, 0.0)));
            let last = part.len() - 1;
            let drop = if k > 0 { r.w * 0.05 + e } else if rng.chance(0.45) { r.h * rng.range(0.03, 0.16) } else { e };
            let wild = if k > 0 { r.w * 0.13 } else { 0.0 };
            part[0].y -= drop + wild * rng.unit();
            part[last].y -= drop * rng.range(0.4, 1.0) + wild * rng.unit();
            let below = part[1].y.max(part[last - 1].y) + 0.02;
            (part[0].y, part[last].y) = (part[0].y.max(below), part[last].y.max(below));
            let p = if light { stone[0] } else { stone[2] };
            let z = gap * if light { 2.2 } else { 1.0 } + e * 0.4 * (k % 2) as f32;
            d.lay(&part, z, sunk(p, 0.40).shade(0.09 * rng.signed()).of(Stuff::Crumpled).tilt(if light { -0.34 } else { 0.52 }, 0.16 * rng.signed()));
        }
    }
    if let Some(p) = top {
        let from = rng.below(n - 1);
        cover(d, &crown[from..from + 3], (r.w * 0.18).min(0.32), gap * 3.4, p, rng);
    }
}

/// A band along `way` that is `wide(f)` metres wide, where `f` goes from 0 at its start to 1 at its end.
pub fn band(way: &[Vec2], wide: impl Fn(f32) -> f32) -> Line {
    let n = way.len();
    let side = |s: f32| -> Line {
        (0..n)
            .map(|i| {
                let d = (way[(i + 1).min(n - 1)] - way[i.saturating_sub(1)]).normalized();
                way[i] + vec2(-d.y, d.x) * (s * 0.5 * wide(i as f32 / (n - 1).max(1) as f32))
            })
            .collect()
    };
    let mut out = side(-1.0);
    out.extend(side(1.0).into_iter().rev());
    out
}

/// The place between two others: 0 is `a`, 1 is `b`.
fn between(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    a + (b - a) * t
}

/// A crooked branch, `wide` where it begins and `end` where it stops, with thorns as long as `thorn`.
pub fn thorny(way: &[Vec2], wide: f32, end: f32, thorn: f32, rng: &mut Rng) -> Line {
    let n = way.len();
    let side = |i: usize| {
        let d = (way[(i + 1).min(n - 1)] - way[i.saturating_sub(1)]).normalized();
        vec2(-d.y, d.x)
    };
    let at = |i: usize, s: f32| way[i] + side(i) * (s * 0.5 * lerp(wide, end, i as f32 / (n - 1).max(1) as f32));
    let mut half = |s: f32| {
        let mut out = Line::new();
        for i in 0..n {
            let p = at(i, s);
            out.push(p);
            if thorn > 0.0 && i + 1 < n && rng.chance(0.62) {
                let d = at(i + 1, s) - p;
                let (long, dir) = (d.length(), d.normalized());
                let t = rng.range(0.20, 0.60) * long;
                let foot = (thorn * 0.42).min(long * 0.35);
                out.push(p + dir * t);
                out.push(p + dir * (t + foot * 1.3) + side(i) * (s * thorn * rng.range(0.55, 1.2)));
                out.push(p + dir * (t + foot));
            }
        }
        out
    };
    let mut out = half(-1.0);
    let mut back = half(1.0);
    back.reverse();
    out.extend(back);
    out
}

/// A branch on its way: where it goes, how thick it begins and how often it was forked before.
pub struct Limb {
    pub way: Line,
    pub wide: f32,
    pub level: usize,
}

/// How a tree grows.
#[derive(Clone, Copy)]
pub struct Growth {
    /// How crooked it is, and how much a branch turns away from the one it comes from.
    pub wild: f32,
    pub fork: f32,
    /// Pulls every branch up (or down) a little.
    pub lift: f32,
    pub thorn: f32,
}

/// A branch of `long` metres from `at` in the direction `angle`, and everything that forks off it `more` times.
#[allow(clippy::too_many_arguments)]
pub fn grow(out: &mut Vec<Limb>, at: Vec2, angle: f32, long: f32, wide: f32, more: usize, level: usize, g: &Growth, rng: &mut Rng) {
    let n = 4;
    let (mut p, mut a) = (at, angle);
    let mut way = vec![p];
    for i in 0..n {
        let turn = if (i + level) % 2 == 0 { 1.0 } else { -1.0 };
        a += turn * g.wild * rng.range(0.3, 1.0) + g.lift * a.cos();
        p += Vec2::angled(a) * (long / n as f32 * rng.range(0.8, 1.2));
        way.push(p);
    }
    let ends = (way[n], way[n - 1], way[2]);
    out.push(Limb { way, wide, level });
    if more == 0 {
        return;
    }
    for (k, from) in [ends.0, ends.1, ends.2].into_iter().enumerate().take(if level == 0 { 3 } else { 2 }) {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let turn = side * g.fork * rng.range(0.6, 1.25);
        grow(out, from, a + turn, long * rng.range(0.55, 0.78), wide * 0.58, more - 1, level + 1, g, rng);
    }
}

/// Glues branches down, thin ones behind thick ones.
pub fn limbs(d: &mut Desk, all: &[Limb], z: f32, g: &Growth, wood: &[Paint; 3], snow: Option<Paint>, rng: &mut Rng) {
    for l in all {
        let deep = z - 0.05 * l.level as f32;
        let p = if l.level == 0 { wood[1] } else if l.level % 2 == 0 { wood[1].shade(-0.10) } else { wood[2] };
        fine(d, (l.wide * 0.16).clamp(0.004, 0.018), |d| {
            // Thin twigs get along with every second point.
            let way: Line = l.way.iter().copied().step_by(if l.level > 1 { 2 } else { 1 }).collect();
            let line = thorny(&way, l.wide, l.wide * 0.34, g.thorn * (l.wide * 3.0).clamp(0.45, 1.0), rng);
            d.lay(&line, deep, p.of(Stuff::Bark));
            // Snow stays only where a branch lies flat enough, and is not too thin.
            if let Some(s) = snow {
                let (a, b) = (l.way[0], l.way[l.way.len() - 1]);
                if (b - a).x.abs() > (b - a).y.abs() * 0.75 && l.wide > 0.095 {
                    let mut top: Line = way.iter().map(|q| *q + vec2(0.0, l.wide * 0.30)).collect();
                    if top[0].x > top[top.len() - 1].x {
                        top.reverse();
                    }
                    cover(d, &top, (l.wide * 0.9).clamp(0.05, 0.16), deep + 0.025, s, rng);
                }
            }
        });
    }
}

/// A rope that hangs through by `sag`, twisted from two colours.
pub fn rope(d: &mut Desk, a: Vec2, b: Vec2, sag: f32, wide: f32, z: f32, p: Paint) {
    let n = 9;
    let way: Line = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            a + (b - a) * t - vec2(0.0, sag * 4.0 * t * (1.0 - t))
        })
        .collect();
    fine(d, wide * 0.22, |d| {
        d.lay(&strip(&way, wide, wide), z, p.shade(-0.28).of(Stuff::Strips));
        // The turns of the rope: short pieces that lie across it.
        let turns = (((b - a).length() / (wide * 2.6)) as usize).clamp(2, 14);
        for i in 0..turns {
            let t = (i as f32 + 0.5) / turns as f32;
            let k = (t * n as f32).min(n as f32 - 0.01);
            let (c, e) = (way[k as usize], way[k as usize + 1]);
            let (at, dir) = (c + (e - c) * k.fract(), (e - c).normalized());
            let (u, v) = (dir * (wide * 0.95), vec2(-dir.y, dir.x) * (wide * 0.62));
            d.lay(&[at - u - v * 0.9, at - u * 0.1 - v, at + u + v * 0.9, at + u * 0.1 + v], z + 0.012, p);
        }
    });
}

/// An iron chain that hangs straight down from (x, y). Returns where its last link ends.
pub fn chain(d: &mut Desk, x: f32, y: f32, links: usize, size: f32, z: f32, iron: Paint) -> f32 {
    let ring = |k: f32| -> Line { [(0.0, 1.0), (-0.62, 0.62), (-0.62, -0.62), (0.0, -1.0), (0.62, -0.62), (0.62, 0.62)].iter().map(|(a, b)| vec2(a * k, b * (k + 0.12) * 0.98) * size).collect() };
    fine(d, size * 0.13, |d| {
        for i in 0..links {
            let at = y - size * (1.0 + 1.45 * i as f32);
            d.on(lay(x, at).z(z), |d| {
                if i % 2 == 0 {
                    d.lay_open(&ring(1.0), &[ring(0.48)], 0.0, iron.shade(0.16));
                } else {
                    d.lay(&poly(&[(-size * 0.24, -size), (size * 0.24, -size), (size * 0.24, size), (-size * 0.24, size)]), 0.015, iron);
                }
            });
        }
    });
    y - size * (1.45 * links as f32 + 0.6)
}

/// The skull of a man, 0.34 m high, its middle at y = 0.
pub fn skull(d: &mut Desk, t: &Tray) {
    let b = t.bone;
    fine(d, 0.010, |d| {
        d.lay(&poly(&[(-0.058, -0.17), (0.052, -0.17), (0.066, -0.10), (0.098, -0.045), (0.092, -0.012), (0.132, 0.035), (0.130, 0.105), (0.075, 0.165), (0.0, 0.182), (-0.080, 0.160), (-0.130, 0.095), (-0.128, 0.030), (-0.092, -0.014), (-0.100, -0.050), (-0.068, -0.10)]), 0.0, sunk(b, 0.24));
        // The temple in the shade, so it is a thing with a side and not a face.
        d.lay(&poly(&[(0.075, -0.030), (0.092, -0.010), (0.128, 0.036), (0.126, 0.102), (0.074, 0.160), (0.060, 0.090), (0.104, 0.050)]), 0.011, b.shade(-0.26).tilt(0.4, 0.0));
        for s in [-1.0, 1.0] {
            d.lay(&poly(&[(s * 0.020, 0.006), (s * 0.024, 0.044), (s * 0.066, 0.052), (s * 0.096, 0.030), (s * 0.088, -0.012), (s * 0.050, -0.026)]), 0.022, t.hole);
        }
        d.lay(&poly(&[(0.002, -0.022), (0.022, -0.068), (0.004, -0.060), (-0.018, -0.070)]), 0.022, t.hole);
        d.lay(&poly(&[(-0.060, -0.104), (0.058, -0.100), (0.050, -0.116), (-0.052, -0.120)]), 0.022, t.hole);
        for x in [-0.034, -0.002, 0.028] {
            d.lay(&poly(&[(x - 0.004, -0.158), (x + 0.004, -0.158), (x + 0.004, -0.094), (x - 0.004, -0.094)]), 0.030, t.hole);
        }
        d.lay(&poly(&[(-0.045, 0.172), (-0.060, 0.122), (-0.040, 0.108), (-0.056, 0.070), (-0.028, 0.110), (-0.046, 0.124)]), 0.012, b.shade(-0.45));
    });
}

/// The skull of a stag with its antlers, seen from the front: the skull is 0.55 m high, everything 1.5 m.
pub fn stag(d: &mut Desk, t: &Tray, rng: &mut Rng) {
    let b = t.bone;
    fine(d, 0.010, |d| {
        for s in [-1.0f32, 1.0] {
            let beam = curve(&[vec2(s * 0.06, 0.50), vec2(s * 0.20, 0.60), vec2(s * 0.46, 0.80), vec2(s * 0.56, 1.12), vec2(s * 0.44, 1.46)], 3);
            d.lay(&strip(&beam, 0.075, 0.016), -0.02, sunk(b, 0.12).shade(-0.16));
            for (i, long) in [(2usize, 0.24), (5, 0.30), (7, 0.36), (9, 0.30), (11, 0.20)] {
                let at = beam[i.min(beam.len() - 1)];
                let to = at + vec2(s * rng.range(-0.02, 0.10) - s * 0.08 * (i as f32 - 5.0) / 6.0, long * rng.range(0.85, 1.15));
                let bow = between(at, to, 0.5) + vec2(s * 0.045, 0.0);
                d.lay(&strip(&[at, bow, to], 0.044, 0.008), -0.012, b.shade(-0.06));
            }
        }
        let half = [(0.085, 0.53), (0.135, 0.44), (0.165, 0.36), (0.110, 0.28), (0.088, 0.14), (0.062, 0.02), (0.028, -0.03)];
        let mut line: Line = half.iter().rev().map(|(x, y)| vec2(*x, *y)).collect();
        line.extend(half.iter().map(|(x, y)| vec2(-*x, *y)));
        d.lay(&line, 0.0, sunk(b, 0.20));
        d.lay(&poly(&[(0.0, 0.50), (0.05, 0.42), (0.030, 0.20), (0.0, 0.02), (-0.030, 0.20), (-0.05, 0.42)]), 0.012, b.shade(0.25).tilt(-0.2, 0.2));
        for s in [-1.0, 1.0] {
            d.lay(&poly(&[(s * 0.058, 0.335), (s * 0.070, 0.385), (s * 0.128, 0.395), (s * 0.138, 0.345), (s * 0.090, 0.305)]), 0.022, t.hole);
            d.lay(&poly(&[(s * 0.008, 0.16), (s * 0.030, 0.12), (s * 0.024, 0.02), (s * 0.006, 0.05)]), 0.022, t.hole);
        }
    });
}

/// A torn piece of cloth, tied up at (0, 0): it hangs down `h` metres and is `w` wide. Its lower edge runs at a
/// slant and ends in pointed tongues.
pub fn rag(d: &mut Desk, w: f32, h: f32, z: f32, p: Paint, rng: &mut Rng) {
    let slant = rng.range(0.25, 0.55) * if rng.chance(0.5) { 1.0 } else { -1.0 };
    let long = |f: f32| h * (0.80 + slant * (f - 0.5));
    let mut line = vec![vec2(-w * 0.22, h * 0.02), vec2(-w * 0.44, -h * 0.13), vec2(-w * 0.52, -h * 0.34)];
    for (i, k) in [1.0f32, 0.70, 1.12, 0.62, 0.94].into_iter().enumerate() {
        let f = (i as f32 + rng.range(0.40, 0.70)) / 5.0;
        line.push(vec2((f - 0.5) * w, -long(f) * k * rng.range(0.90, 1.08)));
        let f = (i as f32 + 1.0) / 5.0;
        line.push(vec2((f - 0.5) * w, -long(f) * rng.range(0.40, 0.58)));
    }
    line.extend([vec2(w * 0.45, -h * 0.10), vec2(w * 0.20, h * 0.02)]);
    d.lay(&line, z, sunk(p, 0.32).of(Stuff::Cloth));
    // Folds run out from where it is tied.
    d.lay(&poly(&[(w * 0.03, 0.0), (w * 0.15, -h * 0.01), (w * 0.36, -h * 0.34), (w * 0.17, -h * 0.60)]), z + 0.014, p.shade(0.16).of(Stuff::Cloth).tilt(-0.3, 0.0));
    d.lay(&poly(&[(-w * 0.16, 0.0), (-w * 0.05, 0.0), (-w * 0.20, -h * 0.52), (-w * 0.33, -h * 0.26)]), z + 0.014, p.shade(-0.26).of(Stuff::Cloth).tilt(0.4, 0.0));
}

/// Moss or lichen that hangs down from `a` to `b` in narrow tongues, the longest ones in the middle.
pub fn fringe(d: &mut Desk, a: Vec2, b: Vec2, long: f32, z: f32, p: Paint, rng: &mut Rng) {
    let n = (((b - a).length() / (long * 0.20).max(0.05)) as usize).clamp(3, 10);
    let mut line = vec![b + vec2(0.0, 0.05), a + vec2(0.0, 0.06)];
    for i in 0..n {
        let at = |k: f32| (i as f32 + k) / n as f32;
        let deep = long * (0.25 + 0.75 * (at(0.5) * PI).sin().max(0.0).sqrt()) * rng.range(0.45, 1.05);
        for (k, much) in [(0.20f32, 0.55f32), (0.52, 1.0), (0.94, rng.range(0.18, 0.42))] {
            line.push(a + (b - a) * at(k) - vec2(0.0, deep * much));
        }
    }
    d.lay(&line, z, p.of(Stuff::Rough));
}

/// A row of icicles that hangs from an edge of points from left to right.
pub fn icicles(d: &mut Desk, top: &[Vec2], long: f32, z: f32, t: &Tray, rng: &mut Rng) {
    let (Some(a), Some(b)) = (top.first().copied(), top.last().copied()) else { return };
    let count = (((b - a).length() / (long * 0.34).max(0.05)) as usize).clamp(2, 9);
    let mut line = vec![b + vec2(0.0, 0.05), a + vec2(0.0, 0.05), a];
    let mut core = Vec::new();
    for i in 0..count {
        let at = |k: f32| a + (b - a) * ((i as f32 + k) / count as f32);
        let deep = long * rng.range(0.35, 1.05);
        line.push(at(0.10) - vec2(0.0, deep * 0.14));
        line.push(at(0.34) - vec2(0.0, deep * 0.62));
        line.push(at(0.48) - vec2(0.0, deep));
        line.push(at(0.66) - vec2(0.0, deep * 0.48));
        line.push(at(0.95) - vec2(0.0, deep * 0.10));
        core.push((at(0.42) - vec2(0.0, deep * 0.05), at(0.48) - vec2(0.0, deep * 0.80)));
    }
    line.push(b);
    d.lay(&line, z, Paint { top: t.ice[1].top, low: t.ice[0].top, ..t.ice[0] }.glow(0.10).foil(0.35));
    for (a, b) in core {
        let w = long * 0.032;
        d.lay(&[a - vec2(w, 0.0), a + vec2(w * 0.6, w), between(a, b, 0.55) + vec2(w * 0.6, 0.0), b], z + 0.015, t.snow.glow(0.12));
    }
}
