//! What people and beasts have left out here: bridges, towers, palisades, nests, and somebody in the ice.

use std::f32::consts::{PI, TAU};

use egui::{Vec2, vec2};

use super::rocks::{drift_onto, sword};
use super::shapes::{Growth, Rock, Tray, chain, cover, crooked, fine, fringe, grow, icicles, leaflet, limbs, rag, rock, rope, skull, sliver, stag, sunk};
use super::trees::{rings, toadstools, trunk_down};
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::air::Hues;
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Desk, Line, Paint, Stuff, blob, lay, poly, shade, strip};
use crate::tale::saga::props::Item;

/// Blocks of stone in rows on a wall between `low` and `high`; only those whose middle is `inside`, and some are missing.
#[allow(clippy::too_many_arguments)]
fn masonry(d: &mut Desk, papers: &[Paint; 3], low: Vec2, high: Vec2, size: Vec2, z: f32, inside: impl Fn(Vec2) -> bool, rng: &mut Rng) {
    let rows = ((high.y - low.y) / size.y).round().clamp(1.0, 24.0) as usize;
    let cols = ((high.x - low.x) / size.x).round().clamp(1.0, 24.0) as usize;
    let (w, h) = ((high.x - low.x) / cols as f32, (high.y - low.y) / rows as f32);
    for i in 0..rows * cols {
        let (row, col) = (i / cols, i % cols);
        let at = low + vec2(w * (col as f32 + if row % 2 == 0 { 0.32 } else { 0.68 }), h * (row as f32 + 0.5));
        if !inside(at) || rng.chance(0.16) {
            continue;
        }
        let (a, b) = (w * 0.5 * rng.range(0.78, 0.94), h * 0.5 * rng.range(0.76, 0.92));
        let c = |x: f32, y: f32, rng: &mut Rng| at + vec2(a * x + w * 0.05 * rng.signed(), b * y + h * 0.07 * rng.signed());
        let l = [c(-1.0, -1.0, rng), c(0.9, -1.0, rng), c(1.0, 0.2, rng), c(0.86, 1.0, rng), c(-0.94, 0.94, rng)];
        d.lay(&l, z + 0.014 * (i % 3) as f32, papers[[0, 1, 0, 1, 2][rng.below(5)]].shade(0.10 * rng.signed()).of(Stuff::Crumpled).tilt(0.15 * rng.signed(), 0.15 * rng.signed()));
    }
}

/// A ladder of ropes from `top` to `low`; not every rung is still there.
pub fn ladder(d: &mut Desk, t: &Tray, top: Vec2, low: Vec2, z: f32, rng: &mut Rng) {
    let half = vec2(0.24, 0.0);
    for s in [-1.0f32, 1.0] {
        d.lay(&strip(&[top + half * s, top + (low - top) * 0.5 + half * (s * 1.1) + vec2(0.06, 0.0), low + half * s], 0.055, 0.050), z, t.rope);
    }
    let count = ((top.y - low.y) / 0.42).clamp(2.0, 16.0) as usize;
    for i in 0..count {
        let f = (i as f32 + 0.4) / count as f32;
        let at = top + (low - top) * f + vec2(0.06 * (f * PI).sin(), 0.0);
        let turn = if i % 5 == 3 { 0.75 } else { 0.10 * rng.signed() };
        d.on(lay(at.x - 0.02, at.y).turn(turn).z(z + 0.02), |d| {
            d.lay(&poly(&[(-0.34, -0.028), (0.34, -0.034), (0.36, 0.030), (-0.32, 0.034)]), 0.0, t.wood[0].of(Stuff::Strips));
        });
    }
}

/// Crossed twigs in the shape of a bowl, `half` metres to both sides.
pub fn twigs(d: &mut Desk, t: &Tray, half: f32, h: f32, count: usize, rng: &mut Rng) {
    for i in 0..count {
        let u = (i as f32 * 0.618).fract() * 2.0 - 1.0;
        let level = rng.unit();
        // The bowl is wide at the top, and twigs go along its rim.
        let at = vec2(u * half * lerp(0.62, 0.92, level), h * lerp(0.10, 0.72, level) + h * 0.22 * u * u);
        let a = 0.55 * u + 0.60 * rng.signed();
        let long = half * rng.range(0.42, 0.85);
        let v = Vec2::angled(a) * long * 0.5;
        let l = sliver(at - v, at + v, (half * 0.085).clamp(0.030, 0.085), half * 0.06, rng);
        d.lay(&l, 0.012 * (i % 11) as f32, [t.wood[0], t.wood[2], t.rope.shade(-0.30), t.wood[1]][i % 4].shade(0.10 * rng.signed()).of(Stuff::Bark));
    }
}

/// A thicket of thorns that nobody gets through, `h` metres high.
pub fn thorn_bush(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012).sway(h * 0.2, h * 1.2);
    let g = Growth { wild: 0.55, fork: 0.85, lift: -0.10, thorn: h * 0.12 };
    let mut all = Vec::new();
    for a in [2.75f32, 2.25, 1.60, 1.05, 0.45] {
        grow(&mut all, vec2(0.10 * h * a.cos(), -0.08), a + 0.15 * rng.signed(), h * rng.range(0.55, 0.78), h * 0.066, 1, 0, &g, rng);
    }
    // It never grows higher than it was meant to be.
    let top = all.iter().flat_map(|l| &l.way).fold(h, |a, p| a.max(p.y));
    for p in all.iter_mut().flat_map(|l| &mut l.way) {
        p.y *= h / top;
    }
    limbs(&mut d, &all, 0.16, &g, &[t.wood[0], t.wood[1], t.wood[2]], t.winter.then_some(t.snow), rng);
    if !t.winter {
        // A few leaves that did not fall.
        for (i, l) in all.iter().enumerate().filter(|(_, l)| l.level == 1) {
            d.on(lay(l.way[4].x, l.way[4].y).turn(i as f32 * 1.3).size(h * rng.range(0.045, 0.075)).z(0.20), |d| leaflet(d, t.leaf[1 + i % 2]));
        }
    }
    Item::new(d, h * 0.62).gap(1.4).bend(0.10)
}

/// Dry grass with blades like knives.
pub fn tussock(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010);
    let p = if t.winter { [t.rope, t.snow.shade(-0.12), t.wood[2]] } else { [t.moss, t.rope.shade(-0.10), t.wood[2]] };
    super::water::reeds(&mut d, h, h * 0.75, 13, p, rng);
    Item::new(d, h * 0.55).gap(1.2).bend(0.14)
}

/// A watchtower that was stormed long ago. Somebody still lights the fire on it.
pub fn tower(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.024);
    let edge = [(-1.35f32, -0.3f32), (1.42, -0.3), (1.22, 1.6), (1.14, 3.1), (0.86, 3.35), (0.92, 3.90), (0.40, 4.10), (0.34, 4.62), (-0.10, 4.55), (-0.22, 5.30), (-0.62, 5.42), (-0.66, 5.95), (-1.16, 6.0), (-1.18, 3.0)];
    // The inside of the far wall shows above the broken edge.
    d.lay(&poly(&[(-1.05, 2.0), (1.10, 2.0), (1.06, 4.4), (0.80, 4.9), (0.66, 4.6), (0.30, 5.3), (-0.3, 5.7), (-1.05, 5.8)]), -0.32, t.stone[2].shade(-0.45).of(Stuff::Crumpled));
    d.lay(&poly(&edge), 0.0, sunk(t.stone[2], 0.35).of(Stuff::Crumpled));
    let right = |y: f32| if y < 3.2 { lerp(1.36, 1.10, y / 3.2) } else { lerp(0.98, -0.62, ((y - 3.2) / 2.7).clamp(0.0, 1.0)) };
    masonry(&mut d, &t.stone, vec2(-1.26, 0.0), vec2(1.30, 5.9), vec2(0.52, 0.36), 0.035, |p| p.x > -1.02 && p.x < right(p.y) - 0.20, rng);
    // Shade on the side that turns away from the light.
    d.lay(&poly(&[(1.36, -0.2), (1.18, 1.6), (1.10, 3.0), (0.84, 3.2), (0.66, 2.4), (0.72, 1.2), (0.92, -0.2)]), 0.085, sunk(t.stone[2], 0.4).shade(-0.20).of(Stuff::Crumpled).tilt(0.5, 0.0));
    // A slit with light behind it, and the door that did not hold.
    d.lay(&poly(&[(-0.42, 2.25), (-0.10, 2.25), (-0.12, 3.30), (-0.26, 3.55), (-0.42, 3.30)]), 0.10, t.stone[0].shade(0.05));
    d.lay(&poly(&[(-0.34, 2.33), (-0.18, 2.33), (-0.19, 3.25), (-0.26, 3.40), (-0.34, 3.25)]), 0.125, t.ember.glow(0.8));
    d.lay(&poly(&[(-0.62, -0.1), (0.30, -0.1), (0.30, 1.15), (0.10, 1.55), (-0.16, 1.68), (-0.42, 1.55), (-0.62, 1.15)]), 0.10, t.stone[0].shade(-0.05).of(Stuff::Crumpled));
    d.lay(&poly(&[(-0.50, -0.1), (0.18, -0.1), (0.18, 1.12), (0.02, 1.42), (-0.16, 1.52), (-0.34, 1.42), (-0.50, 1.12)]), 0.125, t.hole);
    for (x, h, a) in [(-0.40f32, 1.02f32, 0.05f32), (-0.18, 0.66, -0.10), (0.03, 1.10, -0.16)] {
        d.on(lay(x, -0.05).turn(a).z(0.145), |d| {
            d.lay(&poly(&[(-0.09, 0.0), (0.09, 0.0), (0.08, h * 0.8), (0.02, h), (-0.03, h * 0.76), (-0.08, h * 0.92)]), 0.0, t.wood[0].shade(-0.12).of(Stuff::Bark));
        });
    }
    // Beams of the floors that burnt.
    for (x, y, long, a) in [(0.70f32, 3.55f32, 1.25f32, 0.12f32), (-0.10, 4.72, 1.05, 0.30), (-1.10, 4.30, -0.85, -0.10)] {
        d.on(lay(x, y).turn(a).z(0.06), |d| {
            d.lay(&poly(&[(0.0, -0.09), (long * 0.82, -0.08), (long, -0.02), (long * 0.86, 0.02), (long * 0.96, 0.08), (0.0, 0.09)]), 0.0, t.wood[1].of(Stuff::Strips));
        });
    }
    d.on(lay(1.45, 3.62).z(0.09), |d| rag(d, 0.55, 1.75, 0.0, t.cloth, rng));
    // The fire basket on the highest corner.
    d.lay(&poly(&[(-1.16, 6.0), (-0.66, 5.95), (-0.60, 6.20), (-0.44, 6.50), (-1.36, 6.52), (-1.22, 6.22)]), 0.05, t.iron);
    for x in [-1.24f32, -1.02, -0.80, -0.58] {
        d.lay(&poly(&[(x - 0.035, 6.18), (x + 0.035, 6.18), (x + 0.05, 6.62), (x - 0.02, 6.74), (x - 0.05, 6.60)]), 0.075, t.iron.shade(0.14));
    }
    let cap = [vec2(0.34, 4.62), vec2(0.62, 4.02), vec2(0.92, 3.90)];
    cover(&mut d, &cap, 0.26, 0.11, t.cap(), rng);
    cover(&mut d, &[vec2(-0.66, 5.40), vec2(-0.40, 5.42), vec2(-0.20, 5.30)], 0.24, 0.11, t.cap(), rng);
    for (i, x) in [1.25f32, 0.80, -1.45].into_iter().enumerate() {
        d.on(lay(x, 0.0).z(0.20 + 0.03 * i as f32), |d| rock(d, Rock::new(0.75, 0.55, 0.6, 0.0), &t.stone, Some(t.cap()), rng));
    }
    Item::new(d, 1.6).gap(3.4).often(0.32).hop(0.3).fire(-0.90, 6.40, 0.85).lamp(-0.9, 6.6, 6.0, t.warm.map(|c| c * 2.2))
}

/// A wall of sharpened poles, put up by people who do not want visitors.
pub fn palisade(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014);
    let n = 12;
    let half = 2.5;
    let mut heads = Vec::new();
    for i in 0..n {
        let x = lerp(-half, half, (i as f32 + 0.5) / n as f32) + 0.04 * rng.signed();
        let (w, h) = (0.17, rng.range(1.95, 2.80));
        let broken = i == 8;
        let h = if broken { 1.25 } else { h };
        let a = 0.05 * rng.signed();
        d.on(lay(x, -0.15).turn(a).z(0.02 + 0.035 * (i % 3) as f32), |d| {
            let tip = if broken { vec![vec2(w, h * 0.86), vec2(w * 0.4, h * 1.02), vec2(w * 0.1, h * 0.80), vec2(-w * 0.5, h * 0.98), vec2(-w, h * 0.78)] } else { vec![vec2(w, h - 0.42), vec2(0.0, h), vec2(-w, h - 0.40)] };
            let mut l = vec![vec2(-w * 1.05, 0.0), vec2(w * 1.05, 0.0)];
            l.extend(tip);
            d.lay(&l, 0.0, sunk(t.wood[1], 0.40).of(Stuff::Bark).tilt(-0.2, 0.0));
            if !broken {
                d.lay(&poly(&[(w * 0.10, 0.0), (w * 0.98, 0.0), (w * 0.93, h - 0.44), (0.01, h - 0.05)]), 0.018, sunk(t.wood[2], 0.35).of(Stuff::Bark).tilt(0.55, 0.0));
                // The fresh cut of the axe.
                d.lay(&poly(&[(-w * 0.94, h - 0.41), (0.0, h - 0.50), (0.0, h - 0.02)]), 0.022, t.rope.shade(-0.04).tilt(-0.35, 0.2));
                heads.push((x - a * h, h - 0.18));
            }
        });
    }
    for (y, a) in [(0.72f32, 0.02f32), (1.45, -0.025)] {
        d.on(lay(0.0, y).turn(a).z(0.14), |d| {
            d.lay(&poly(&[(-half - 0.15, -0.09), (half + 0.05, -0.07), (half + 0.18, 0.02), (half, 0.08), (-half - 0.05, 0.09)]), 0.0, t.wood[0].shade(-0.05).of(Stuff::Strips));
            for i in 0..5 {
                let x = lerp(-half + 0.3, half - 0.4, i as f32 / 4.0);
                for k in [-0.055f32, 0.0, 0.055] {
                    d.lay(&poly(&[(x + k - 0.05, -0.13), (x + k - 0.01, -0.13), (x + k + 0.05, 0.13), (x + k + 0.01, 0.13)]), 0.02, t.rope);
                }
            }
        });
    }
    // Spears lean out against whoever comes.
    for (i, x) in [-1.9f32, -0.5, 1.1, 2.2].into_iter().enumerate() {
        d.on(lay(x, -0.1).turn(if i % 2 == 0 { 0.52 } else { -0.48 }).z(0.24 + 0.03 * i as f32), |d| {
            d.lay(&poly(&[(-0.055, 0.0), (0.055, 0.0), (0.045, 1.10), (0.0, 1.45), (-0.045, 1.10)]), 0.0, sunk(t.wood[0], 0.4).of(Stuff::Bark));
        });
    }
    for &(x, y) in [heads.get(2), heads.get(7)].into_iter().flatten() {
        d.on(lay(x, y).turn(0.12 * rng.signed()).z(0.17), |d| skull(d, t));
    }
    d.on(lay(0.72, 1.42).z(0.19), |d| rag(d, 0.80, 1.05, 0.0, t.cloth, rng));
    if t.winter {
        cover(&mut d, &[vec2(-half, 1.56), vec2(-1.0, 1.54), vec2(0.2, 1.52)], 0.14, 0.20, t.snow, rng);
    }
    Item::new(d, half).gap(2.0).often(0.5)
}

/// Half signpost, half gallows: blank boards on one side, chains with a lantern of iron on the other.
pub fn gallows(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014);
    let h = 3.7;
    d.lay(&strip(&[vec2(0.05, -0.2), vec2(-0.06, h * 0.45), vec2(0.0, h)], 0.26, 0.19), 0.0, sunk(t.wood[1], 0.35).of(Stuff::Bark));
    for i in 0..5 {
        let l = sliver(vec2(-0.05 + 0.04 * (i % 3) as f32, 0.2 + 0.6 * i as f32), vec2(-0.06 + 0.04 * (i % 3) as f32, 1.0 + 0.62 * i as f32), 0.05, 0.02, rng);
        d.lay(&l, 0.022, t.wood[if i % 2 == 0 { 0 } else { 2 }].of(Stuff::Bark));
    }
    d.lay(&poly(&[(-0.28, h - 0.34), (1.62, h - 0.22), (1.80, h - 0.12), (1.60, h - 0.03), (-0.34, h - 0.13)]), 0.05, t.wood[0].of(Stuff::Strips));
    d.lay(&poly(&[(0.06, h - 1.10), (0.20, h - 1.12), (1.02, h - 0.26), (0.86, h - 0.24)]), 0.03, t.wood[2].of(Stuff::Strips));
    for k in 0..3 {
        d.lay(&poly(&[(-0.15, h - 0.42 + 0.10 * k as f32), (0.13, h - 0.36 + 0.10 * k as f32), (0.13, h - 0.31 + 0.10 * k as f32), (-0.15, h - 0.37 + 0.10 * k as f32)]), 0.075, t.rope);
    }
    // Two boards that point both ways. Whatever was written on them has been scratched out.
    for (y, s, a) in [(2.42f32, -1.0f32, 0.06f32), (1.95, 1.0, -0.12)] {
        d.on(lay(0.0, y).turn(a).wide(s, 1.0).z(0.06), |d| {
            d.lay(&poly(&[(-0.24, -0.17), (0.86, -0.16), (1.18, 0.02), (0.88, 0.19), (0.40, 0.17), (0.34, 0.10), (0.26, 0.18), (-0.22, 0.17)]), 0.0, sunk(t.wood[0], 0.2).shade(0.10).of(Stuff::Strips));
            for k in 0..3 {
                let x = 0.18 + 0.16 * k as f32;
                fine(d, 0.004, |d| {
                    d.lay(&poly(&[(x, -0.10), (x + 0.025, -0.11), (x + 0.12, 0.09), (x + 0.085, 0.11)]), 0.014, t.hole);
                });
            }
            for x in [-0.12f32, 0.10] {
                d.lay(&poly(&[(x - 0.022, -0.02), (x, -0.04), (x + 0.022, -0.02), (x, 0.02)]), 0.02, t.iron.shade(0.3));
            }
        });
    }
    let y = chain(&mut d, 1.36, h - 0.22, 7, 0.085, 0.07, t.iron);
    // A cage of iron with something in it that still glows.
    d.on(lay(1.36, y - 0.66).z(0.06), |d| {
        d.lay(&poly(&[(-0.20, 0.02), (0.20, 0.02), (0.24, 0.45), (-0.24, 0.45)]), 0.0, t.ember.glow(0.75));
        d.lay(&poly(&[(-0.30, 0.44), (0.30, 0.44), (0.10, 0.66), (0.0, 0.74), (-0.10, 0.66)]), 0.03, t.iron.shade(0.08));
        d.lay(&poly(&[(-0.26, 0.05), (0.26, 0.05), (0.14, -0.08), (0.0, -0.20), (-0.14, -0.08)]), 0.03, t.iron.shade(0.08));
        for x in [-0.22f32, -0.08, 0.08, 0.22] {
            d.lay(&poly(&[(x * 0.9 - 0.018, 0.02), (x * 0.9 + 0.018, 0.02), (x * 1.12 + 0.018, 0.46), (x * 1.12 - 0.018, 0.46)]), 0.025, t.iron.shade(0.16));
        }
    });
    chain(&mut d, 0.62, h - 0.28, 5, 0.075, 0.07, t.iron);
    d.on(lay(-0.36, 0.0).z(0.08), |d| rock(d, Rock::new(0.7, 0.5, 0.5, 0.2), &t.strata[2], Some(t.cap()), rng));
    d.on(lay(0.40, 0.0).z(0.12), |d| rock(d, Rock::new(0.6, 0.34, 0.6, 0.0), &t.strata[1], None, rng));
    if t.winter {
        cover(&mut d, &[vec2(-0.34, h - 0.12), vec2(0.6, h - 0.07), vec2(1.6, h - 0.03)], 0.18, 0.09, t.snow, rng);
    }
    Item::new(d, 1.2).gap(3.0).often(0.45).lamp(1.36, y - 0.4, 3.6, t.warm.map(|c| c * 1.6))
}

/// Columns of a temple nobody remembers: one stands, one is broken, one lies in pieces.
pub fn columns(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let pale = [t.stone[0].shade(0.24), t.stone[0], t.stone[1].shade(-0.05)];
    let mut shaft = |d: &mut Desk, x: f32, h: f32, z: f32, whole: bool| {
        let w = 0.42;
        d.on(lay(x, 0.0).z(z), |d| {
            d.lay(&poly(&[(-w * 1.6, -0.15), (w * 1.6, -0.15), (w * 1.5, 0.16), (-w * 1.5, 0.16)]), 0.05, sunk(pale[1], 0.3).of(Stuff::Crumpled));
            d.lay(&poly(&[(-w * 1.25, 0.16), (w * 1.25, 0.16), (w * 1.1, 0.36), (-w * 1.1, 0.36)]), 0.07, pale[0].of(Stuff::Crumpled));
            // A break runs at a slant through the whole shaft.
            let end = |u: f32| if whole { h } else { h - 0.32 * (u + 1.0) };
            let mut l = vec![vec2(-w, 0.30), vec2(w, 0.30), vec2(w * 0.88, end(0.88))];
            if !whole {
                l.extend([vec2(w * 0.46, end(0.46) + 0.13), vec2(w * 0.24, end(0.24) - 0.04), vec2(-w * 0.12, end(-0.12) + 0.12), vec2(-w * 0.40, end(-0.40) + 0.01)]);
            }
            l.push(vec2(-w * 0.88, end(-0.88) + if whole { 0.0 } else { 0.10 }));
            d.lay(&l, 0.0, sunk(pale[2], 0.35).of(Stuff::Crumpled));
            for i in 0..5 {
                let u = lerp(-0.80, 0.80, i as f32 / 4.0);
                let top = |k: f32| end(u + k) - if whole { 0.0 } else { [0.02, 0.10, 0.04, 0.12, 0.06][i] };
                let (a, b) = (u * w, u * w * 0.88);
                d.lay(&poly(&[(a - w * 0.11, 0.38), (a + w * 0.11, 0.38), (b + w * 0.10, top(0.2) - 0.03), (b - w * 0.10, top(-0.2) - 0.07 * rng.unit())]), 0.028, sunk(pale[if i < 3 { 0 } else { 1 }], 0.25).tilt(u * 0.6, 0.0));
            }
            if whole {
                d.lay(&poly(&[(-w * 1.0, h - 0.04), (w * 0.98, h - 0.04), (w * 1.55, h + 0.28), (-w * 1.55, h + 0.28)]), 0.04, pale[1].of(Stuff::Crumpled));
                d.lay(&poly(&[(-w * 1.75, h + 0.26), (w * 1.75, h + 0.26), (w * 1.70, h + 0.40), (w * 1.05, h + 0.47), (w * 0.7, h + 0.62), (-w * 0.4, h + 0.55), (-w * 1.70, h + 0.62)]), 0.07, pale[0].of(Stuff::Crumpled));
            }
        });
    };
    shaft(&mut d, -0.95, 3.15, 0.0, true);
    shaft(&mut d, 0.55, 1.85, 0.12, false);
    // Drums of the third one.
    for (i, (x, y, a, r)) in [(1.55f32, 0.36f32, 0.25f32, 0.42f32), (2.25, 0.32, -0.55, 0.38), (-0.18, 0.26, 0.9, 0.32)].into_iter().enumerate() {
        d.on(lay(x, y).turn(a).z(0.24 + 0.04 * i as f32), |d| {
            d.lay(&poly(&[(-0.34, -r), (0.30, -r), (0.38, -r * 0.4), (0.30, r), (-0.34, r)]), 0.0, sunk(pale[1], 0.3).of(Stuff::Crumpled));
            for k in 0..3 {
                let y = lerp(-0.62, 0.62, k as f32 / 2.0) * r;
                d.lay(&poly(&[(-0.30, y - r * 0.18), (0.27, y - r * 0.18), (0.27, y + r * 0.16), (-0.30, y + r * 0.14)]), 0.025, pale[if k == 0 { 2 } else { 0 }].tilt(0.0, y));
            }
        });
    }
    cover(&mut d, &[vec2(-1.68, 3.76), vec2(-1.1, 3.71), vec2(-0.66, 3.76), vec2(-0.24, 3.56)], 0.30, 0.11, t.cap(), rng);
    cover(&mut d, &[vec2(1.2, 0.76), vec2(1.55, 0.80), vec2(1.85, 0.70)], 0.18, 0.40, t.cap(), rng);
    if !t.winter {
        fringe(&mut d, vec2(-1.62, 3.44), vec2(-0.92, 3.46), 1.7, 0.115, t.moss.shade(-0.26), rng);
        fringe(&mut d, vec2(-1.56, 3.52), vec2(-1.10, 3.52), 0.95, 0.135, t.moss, rng);
    }
    Item::new(d, 2.0).gap(2.4).often(0.45)
}

/// Poles with flags that froze while the wind blew into them.
pub fn frozen_flags(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014);
    for (i, (x, h, a)) in [(-0.75f32, 3.3f32, 0.10f32), (0.45, 2.6, -0.14), (1.15, 1.7, -0.34)].into_iter().enumerate() {
        d.on(lay(x, -0.15).turn(a).z(0.10 * i as f32), |d| {
            d.lay(&strip(&[vec2(0.0, 0.0), vec2(0.02, h * 0.5), vec2(0.0, h)], 0.095, 0.060), 0.0, sunk(t.wood[1], 0.3).of(Stuff::Bark));
            d.lay(&poly(&[(-0.06, h - 0.04), (0.06, h - 0.04), (0.035, h + 0.12), (0.0, h + 0.34), (-0.035, h + 0.12)]), 0.02, t.iron.shade(0.35));
            if i == 2 {
                return;
            }
            // Stiff as a board and torn into three long tongues that point away from the wind.
            let (w, y, k) = (1.75 - 0.35 * i as f32, h - 0.10, 0.86 - 0.12 * i as f32);
            let at = |x: f32, y_: f32| (x * w, y + y_ * k);
            d.lay(&poly(&[at(0.0, 0.0), at(0.22, 0.10), at(0.46, -0.04), at(0.72, 0.09), at(1.0, -0.06), at(0.70, -0.20), at(0.93, -0.44), at(0.60, -0.45), at(0.76, -0.92), at(0.44, -0.70), at(0.24, -0.88), at(0.0, -0.78)]), 0.03, sunk(t.cloth, 0.30));
            // Where it bends away from the light.
            d.lay(&poly(&[at(0.22, 0.07), at(0.44, -0.06), at(0.42, -0.68), at(0.25, -0.84)]), 0.050, t.cloth.shade(-0.24).tilt(0.5, 0.0));
            d.lay(&poly(&[at(0.62, 0.02), at(0.95, -0.07), at(0.68, -0.18), at(0.88, -0.41), at(0.60, -0.40)]), 0.050, t.cloth.shade(0.12).tilt(-0.4, 0.1));
            icicles(d, &[vec2(0.04, y - k * 0.76), vec2(w * 0.24, y - k * 0.85), vec2(w * 0.44, y - k * 0.68)], 0.46, 0.064, t, rng);
            cover(d, &[vec2(0.0, y), vec2(w * 0.22, y + 0.10 * k), vec2(w * 0.46, y - 0.03 * k), vec2(w * 0.72, y + 0.08 * k), vec2(w * 0.96, y - 0.05 * k)], 0.13, 0.080, t.snow, rng);
        });
    }
    // A shield leans against the pole.
    d.on(lay(-0.32, 0.28).turn(0.30).z(0.26), |d| {
        d.lay(&poly(&[(-0.34, 0.42), (0.0, 0.52), (0.34, 0.42), (0.30, 0.0), (0.0, -0.46), (-0.30, 0.0)]), 0.0, t.wood[1].of(Stuff::Bark));
        d.lay(&poly(&[(0.0, 0.47), (0.29, 0.38), (0.25, 0.0), (0.0, -0.38)]), 0.018, t.cloth.shade(-0.12).tilt(0.4, 0.0));
        d.lay(&poly(&[(-0.09, 0.08), (0.0, -0.02), (0.09, 0.08), (0.0, 0.20)]), 0.036, t.iron.shade(0.35));
    });
    drift_onto(&mut d, t, 2.6, 0.44, 0.34, rng);
    Item::new(d, 1.35).gap(2.0).often(0.6)
}

/// A hut under so much snow that only its gable looks out. There is light in it.
pub fn hut(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let (half, top) = (2.15f32, 3.35f32);
    d.lay(&poly(&[(0.62, 2.0), (1.12, 1.6), (1.12, 3.72), (0.62, 3.75)]), -0.20, sunk(t.stone[1], 0.3).of(Stuff::Crumpled));
    masonry(&mut d, &t.stone, vec2(0.62, 2.2), vec2(1.12, 3.65), vec2(0.27, 0.22), -0.17, |_| true, rng);
    d.lay(&poly(&[(-half, -0.2), (half, -0.2), (0.0, top)]), -0.02, t.wood[2].shade(-0.12).of(Stuff::Bark));
    for i in 0..11 {
        let x = lerp(-0.86, 0.86, i as f32 / 10.0) * half;
        let high = (top - 0.28) * (1.0 - x.abs() / half);
        if high < 0.25 {
            continue;
        }
        d.lay(&poly(&[(x - 0.155, -0.1), (x + 0.150, -0.1), (x + 0.145, high - 0.14 * f32::from(u8::from(x > 0.0))), (x - 0.145, high - 0.14 * f32::from(u8::from(x < 0.0)))]), 0.012 * (i % 3) as f32, sunk(t.wood[i % 2], 0.25).shade(0.08 * rng.signed()).of(Stuff::Bark));
    }
    // Window and door, both warm.
    d.lay(&poly(&[(-0.36, 1.42), (0.36, 1.42), (0.36, 1.98), (0.0, 2.36), (-0.36, 1.98)]), 0.050, t.wood[2].shade(-0.2));
    d.lay(&poly(&[(-0.28, 1.50), (0.28, 1.50), (0.28, 1.94), (0.0, 2.24), (-0.28, 1.94)]), 0.068, t.ember);
    d.lay(&poly(&[(-0.032, 1.46), (0.032, 1.46), (0.032, 2.28), (-0.032, 2.28)]), 0.084, t.wood[2]);
    d.lay(&poly(&[(-0.32, 1.74), (0.32, 1.74), (0.32, 1.81), (-0.32, 1.81)]), 0.090, t.wood[2]);
    d.lay(&poly(&[(-0.40, -0.1), (0.40, -0.1), (0.40, 1.06), (0.0, 1.28), (-0.40, 1.06)]), 0.050, t.wood[0].shade(0.05).of(Stuff::Bark));
    for y in [0.42f32, 0.86] {
        d.lay(&poly(&[(-0.38, y), (0.26, y - 0.02), (0.34, y + 0.04), (0.26, y + 0.09), (-0.38, y + 0.08)]), 0.070, t.iron);
    }
    // The boards of the gable cross at the top and end in horns.
    for s in [-1.0f32, 1.0] {
        let l = poly(&[(s * (half + 0.34), -0.42), (s * (half + 0.06), -0.42), (-s * 0.16, top + 0.10), (-s * 0.42, top + 0.42), (-s * 0.36, top + 0.86), (-s * 0.18, top + 0.60), (s * 0.02, top + 0.38)]);
        d.lay(&l, 0.11 + if s > 0.0 { 0.03 } else { 0.0 }, t.wood[1].shade(if s > 0.0 { -0.12 } else { 0.10 }).of(Stuff::Bark));
        // Snow as thick as a mattress on both sides.
        let top_: Line = (0..=5).map(|i| i as f32 / 5.0).map(|f| vec2(s * lerp(half + 0.52, 0.12, f), lerp(-0.10, top + 0.42, f))).collect();
        let top_: Line = if s > 0.0 { top_.into_iter().rev().collect() } else { top_ };
        cover(&mut d, &top_, 0.62, 0.17 + if s > 0.0 { 0.02 } else { 0.0 }, t.snow.shade(if s > 0.0 { -0.12 } else { 0.0 }), rng);
    }
    icicles(&mut d, &[vec2(-1.25, 1.18), vec2(-0.72, 1.98)], 0.42, 0.20, t, rng);
    icicles(&mut d, &[vec2(0.72, 1.98), vec2(1.25, 1.18)], 0.42, 0.20, t, rng);
    d.on(lay(0.0, 2.52).size(0.62).z(0.13), |d| stag(d, t, rng));
    drift_onto(&mut d, t, 5.4, 0.92, 0.26, rng);
    drift_onto(&mut d, t, 2.6, 0.55, 0.42, rng);
    Item::new(d, 2.5).gap(3.0).often(0.32).hop(0.3).smoke(0.87, 3.75, 0.55).lamp(0.0, 1.7, 4.2, t.warm.map(|c| c * 2.0))
}

// ============================================================================
// Pieces of the story
// ============================================================================

/// One part of a hanging bridge, 1 m wide around x = 0: boards at y = 0 (z from -1.2 to 0.4) and a rope 0.9 m above
/// each of their ends. All ropes leave at x = -0.5 and 0.5 at the same height, so the next part goes on with them.
pub fn plank(hues: &Hues, rng: &mut Rng) -> Item {
    let t = Tray::new(hues, Season::Summer, false);
    let mut d = Desk::new(0.010);
    let (back, front) = (-1.20f32, 0.40f32);
    for i in 0..3 {
        let x = -0.345 + 0.345 * i as f32;
        let w = rng.range(0.135, 0.155);
        let (a, b) = (0.012 * rng.signed(), 0.10 * rng.signed());
        let near = front + 0.05 + b * 0.5;
        let p = t.wood[i % 2].shade(0.16 + 0.10 * rng.signed());
        // One board in seven is broken off.
        let far = if rng.chance(0.14) { -0.55 } else { back - 0.05 + b };
        d.floor(&[vec2(x - w, a), vec2(x + w, -a)], far, near, Paint { low: shade(p.low, -0.25), ..p }.of(Stuff::Strips));
        d.lay(&[vec2(x - w, a - 0.075), vec2(x + w, -a - 0.075), vec2(x + w, -a), vec2(x - w, a)], near, t.wood[1].shade(0.05 * rng.signed()).of(Stuff::Bark));
        for k in [-0.5f32, 0.5] {
            fine(&mut d, 0.004, |d| {
                d.lay(&poly(&[(x + k * w - 0.018, -0.050), (x + k * w + 0.018, -0.050), (x + k * w, -0.018)]), near + 0.008, t.iron.shade(0.3));
            });
        }
    }
    for (z, p) in [(back - 0.02, t.rope.shade(-0.24)), (front + 0.08, t.rope)] {
        // Under the boards, and for the hands.
        rope(&mut d, vec2(-0.515, -0.105), vec2(0.515, -0.105), 0.0, 0.085, z, p.shade(-0.18));
        rope(&mut d, vec2(-0.515, 0.90), vec2(0.515, 0.90), 0.012, 0.092, z, p);
        for s in [-1.0f32, 1.0] {
            d.lay(&strip(&[vec2(s * 0.50, 0.88), vec2(s * 0.27, 0.42), vec2(0.0, -0.10)], 0.042, 0.042), z - 0.015, p.shade(-0.16));
        }
        d.lay(&poly(&[(-0.05, -0.15), (0.04, -0.16), (0.06, -0.07), (0.0, -0.03), (-0.06, -0.08)]), z + 0.02, p.shade(0.10));
    }
    Item::new(d, 0.5).sink(0.0).hop(0.0)
}

/// The posts at the end of such a bridge, 1.8 m tall, in front of it and behind it; ropes are tied to them 0.9 m above the ground.
pub fn posts(hues: &Hues, rng: &mut Rng) -> Item {
    let t = Tray::new(hues, Season::Summer, false);
    let mut d = Desk::new(0.012);
    for (z, k, lean) in [(-1.22f32, 0.94f32, 0.05f32), (0.48, 1.0, -0.04)] {
        let far = z < 0.0;
        let h = 1.8 * k;
        let wood = if far { [t.wood[1], t.wood[2], t.wood[2].shade(-0.2)] } else { t.wood };
        d.on(lay(0.0, 0.0).turn(lean).z(z), |d| {
            d.lay(&poly(&[(-0.15, -0.5), (0.15, -0.5), (0.13, h - 0.34), (0.02, h), (-0.13, h - 0.28)]), 0.0, sunk(wood[1], 0.3).of(Stuff::Bark));
            d.lay(&poly(&[(0.02, -0.5), (0.145, -0.5), (0.122, h - 0.36), (0.02, h - 0.05)]), 0.018, sunk(wood[2], 0.3).of(Stuff::Bark).tilt(0.5, 0.0));
            d.lay(&poly(&[(-0.125, h - 0.29), (0.015, h - 0.42), (0.015, h - 0.03)]), 0.022, t.rope.shade(if far { -0.3 } else { -0.05 }));
            for i in 0..5 {
                let y = 0.78 + 0.055 * i as f32;
                d.lay(&poly(&[(-0.165, y - 0.02), (0.165, y + 0.012), (0.165, y + 0.058), (-0.165, y + 0.026)]), 0.035 + 0.006 * (i % 2) as f32, t.rope.shade(if far { -0.28 } else { 0.05 * (i % 2) as f32 }));
            }
        });
        let s = Rock::new(0.62, 0.40, 0.55, 0.3);
        d.on(lay(-0.16, -0.06).z(z + 0.06), |d| rock(d, s, &t.strata[2], Some(t.moss), rng));
        d.on(lay(0.22, -0.06).z(z + 0.10), |d| rock(d, Rock::new(0.42, 0.26, 0.6, -0.2), &t.strata[1], None, rng));
    }
    // Whoever put it up left a sign: the skull hangs on a cord at one side, a rag at the other.
    d.lay(&strip(&[vec2(0.02, 1.48), vec2(0.13, 1.42), vec2(0.17, 1.20)], 0.030, 0.026), 0.53, t.rope.shade(-0.2));
    d.on(lay(0.18, 1.10).turn(-0.22).size(0.62).z(0.55), |d| skull(d, &t));
    d.on(lay(-0.09, 1.44).turn(-0.14).z(0.53), |d| rag(d, 0.17, 0.52, 0.0, t.cloth, rng));
    Item::new(d, 0.35).sink(0.0).hop(0.0)
}

/// A bridge of stone with one arch, 11 m wide. Its road is flat: y = 0, z from -1.5 to 0.6. Everything else lies
/// below it, down to -5 m; the low wall in front of it reaches 0.35 m above the road and has gaps.
pub fn arch(hues: &Hues, rng: &mut Rng) -> Item {
    let t = Tray::new(hues, Season::Summer, false);
    let mut d = Desk::new(0.026);
    let (rx, top, foot) = (3.75f32, -0.95f32, -5.0f32);
    let bow = |k: f32, a: f32| vec2(-a.cos() * rx * k, foot + a.sin() * (top - foot) * lerp(1.0, k, 0.8));
    let face = |k: f32| -> Line {
        let mut l = vec![vec2(-5.5, foot), bow(k, 0.0)];
        l.extend((1..16).map(|i| bow(k, i as f32 / 16.0 * PI)));
        l.extend([bow(k, PI), vec2(5.5, foot), vec2(5.5, 0.0), vec2(-5.5, 0.0)]);
        l
    };
    // Far side, and the inside of the arch in steps.
    d.lay(&face(0.88), -1.50, t.stone[2].shade(-0.45).of(Stuff::Crumpled));
    d.lay(&face(0.93), -0.55, t.stone[2].shade(-0.30).of(Stuff::Crumpled));
    d.lay(&face(1.0), 0.55, sunk(t.stone[2], 0.30).of(Stuff::Crumpled));
    // The road: worn slabs.
    d.floor(&poly(&[(-5.5, 0.0), (5.5, 0.0)]), -1.5, 0.62, t.stone[2].shade(-0.1).of(Stuff::Crumpled));
    for i in 0..18 {
        let x = lerp(-5.45, 5.45, i as f32 / 18.0);
        for (a, b) in [(-1.42, -0.78), (-0.72, -0.10), (-0.04, 0.54)] {
            let by = 0.09 * rng.signed();
            d.floor(&poly(&[(x + 0.03 + by, 0.012), (x + 0.57 + by, 0.012)]), a, b, t.stone[rng.below(2)].shade(0.10 * rng.signed()).of(Stuff::Crumpled));
        }
    }
    let inside = |p: Vec2| (p.x / (rx * 1.14)).powi(2) + ((p.y - foot) / ((top - foot) * 1.15)).powi(2) > 1.0 && p.y < -0.30;
    masonry(&mut d, &t.stone, vec2(-5.45, foot), vec2(5.45, -0.12), vec2(0.62, 0.40), 0.60, inside, rng);
    // The stones of the arch, each cut like a wedge.
    let n = 17;
    for i in 0..n {
        let (a, b) = ((i as f32 + 0.06) / n as f32 * PI, (i as f32 + 0.94) / n as f32 * PI);
        let out = if i % 2 == 0 { 1.15 } else { 1.10 };
        let l = [bow(1.0, a), bow(1.0, b), bow(out, b), bow(out, a)];
        d.lay(&l, 0.68 + 0.02 * (i % 2) as f32, t.stone[if i < 6 { 0 } else { i % 2 }].shade(0.14 - 0.02 * i as f32 + 0.05 * rng.signed()).of(Stuff::Crumpled));
    }
    // The skull of a stag guards the middle of it.
    d.on(lay(0.0, top - 0.10).size(0.82).z(0.76), |d| stag(d, &t, rng));
    // A ledge, and the wall in front: some of its stones lie in the river now.
    d.lay(&poly(&[(-5.5, -0.22), (5.5, -0.22), (5.5, -0.02), (-5.5, -0.02)]), 0.72, t.stone[1].shade(0.10).of(Stuff::Crumpled).tilt(0.0, 0.3));
    let mut x = -5.45;
    let mut i = 0;
    while x < 5.2 && i < 24 {
        let w = rng.range(0.46, 0.74).min(5.5 - x);
        let gone = i % 6 == 4;
        let h = if gone { rng.range(0.05, 0.12) } else { rng.range(0.28, 0.35) };
        d.lay(&[vec2(x, -0.04), vec2(x + w * 0.95, -0.04), vec2(x + w * 0.93, h * 0.96), vec2(x + w * 0.42, h), vec2(x + 0.02, h * rng.range(0.80, 1.0))], 0.70 + 0.025 * (i % 2) as f32, sunk(t.stone[i % 2], 0.2).shade(0.12 * rng.signed()).of(Stuff::Crumpled));
        if i % 4 == 1 {
            cover(&mut d, &[vec2(x, h * 0.90), vec2(x + w * 0.42, h * 0.93), vec2(x + w * 0.94, h * 0.90)], 0.15, 0.76, t.moss, rng);
        }
        x += w;
        i += 1;
    }
    // Moss hangs down, and the feet of the bridge break the water.
    for (i, (x, w)) in [(-5.3f32, 1.5f32), (-3.4, 0.9), (-1.9, 0.7), (1.0, 0.8), (2.5, 1.2), (4.3, 1.0)].into_iter().enumerate() {
        let (a, w) = (x + 0.2 * rng.signed(), w * rng.range(0.85, 1.15));
        let long = w * rng.range(0.75, 1.15);
        fringe(&mut d, vec2(a, -0.10), vec2(a + w, -0.10), long, 0.79, t.moss.shade(-0.30), rng);
        fringe(&mut d, vec2(a + w * 0.12, -0.06), vec2(a + w * 0.80, -0.06), long * 0.62, 0.81, t.moss.shade(-0.10 * (i % 2) as f32), rng);
    }
    for s in [-1.0f32, 1.0] {
        for (i, (x, w, h)) in [(4.70f32, 1.5f32, 2.3f32), (4.05, 1.05, 1.35), (5.02, 0.9, 0.95)].into_iter().enumerate() {
            d.on(lay(s * x, foot).z(0.82 + 0.13 * i as f32), |d| rock(d, Rock { w, h: h * rng.range(0.85, 1.15), blunt: 0.36, lean: -0.5 * s, foot: 0.0 }, &t.strata[1 + i % 2], Some(t.moss), rng));
        }
    }
    Item::new(d, 5.5).sink(0.0).hop(0.0)
}

/// The nest of a large bird, 2 m wide, with eggs and bones: whoever stands in it hides behind its front.
pub fn nest(hues: &Hues, rng: &mut Rng) -> Item {
    let t = Tray::new(hues, Season::Summer, false);
    let mut d = Desk::new(0.010);
    d.lay(&poly(&[(-0.92, 0.42), (-0.70, 0.06), (0.0, -0.05), (0.72, 0.06), (0.95, 0.44), (0.4, 0.52), (-0.4, 0.50)]), -0.02, t.hole);
    twigs(&mut d, &t, 1.0, 0.62, 18, rng);
    for (i, (x, a, k)) in [(-0.36f32, 0.24f32, 0.92f32), (0.34, -0.20, 1.0), (0.0, 0.03, 1.12)].into_iter().enumerate() {
        d.on(lay(x, 0.40).turn(a).size(k).z(0.16 + 0.05 * i as f32), |d| {
            d.lay(&poly(&[(-0.13, -0.24), (0.13, -0.24), (0.205, -0.08), (0.185, 0.11), (0.09, 0.27), (0.0, 0.32), (-0.10, 0.26), (-0.19, 0.10), (-0.205, -0.08)]), 0.0, sunk(t.bone, 0.24).shade(0.18));
            d.lay(&poly(&[(0.03, -0.22), (0.12, -0.22), (0.19, -0.07), (0.17, 0.10), (0.08, 0.25), (0.02, 0.28), (0.09, 0.05)]), 0.014, t.bone.shade(-0.22).tilt(0.5, 0.0));
            for (x, y, s) in [(-0.08f32, 0.10f32, 0.035f32), (0.02, -0.02, 0.028), (-0.11, -0.08, 0.026), (0.05, 0.17, 0.024)] {
                d.lay(&poly(&[(x - s, y), (x, y - s * 0.7), (x + s * 1.2, y), (x, y + s)]), 0.028, t.wood[1]);
            }
        });
    }
    d.on(lay(0.0, -0.03).z(0.34), |d| twigs(d, &t, 1.0, 0.50, 22, rng));
    for (x, y, a, k) in [(-0.62f32, 0.24f32, 0.35f32, 1.0f32), (0.66, 0.16, -0.5, 0.9)] {
        d.on(lay(x, y).turn(a).size(k).z(0.50), |d| {
            if x < 0.0 {
                skull(d, &t);
            } else {
                d.lay(&poly(&[(-0.30, -0.05), (-0.24, 0.0), (-0.30, 0.05), (-0.20, 0.035), (0.20, 0.03), (0.30, 0.06), (0.25, 0.0), (0.30, -0.05), (0.20, -0.03), (-0.20, -0.035)]), 0.0, t.bone);
            }
        });
    }
    // Feathers as long as an arm.
    for (x, a) in [(-0.15f32, 0.5f32), (0.42, -0.3), (0.80, -0.75)] {
        d.on(lay(x, 0.20).turn(a).z(0.52), |d| {
            d.lay(&poly(&[(0.0, -0.10), (0.055, 0.12), (0.050, 0.34), (0.018, 0.36), (0.035, 0.44), (0.0, 0.62), (-0.045, 0.40), (-0.020, 0.32), (-0.052, 0.14)]), 0.0, t.dark.shade(0.10));
            d.lay(&poly(&[(-0.006, -0.14), (0.006, -0.14), (0.003, 0.52), (-0.003, 0.52)]), 0.012, t.bone);
        });
    }
    Item::new(d, 1.0).sink(0.08).hop(0.0)
}

/// Somebody who froze long ago, inside a block of ice 1.4 m wide and 2.3 m high. His sword sticks out of it at the top on the right.
pub fn frozen(hues: &Hues, rng: &mut Rng) -> Item {
    let t = Tray::new(hues, Season::Winter, true);
    let mut d = Desk::new(0.016);
    let shape = |k: f32, rng: &mut Rng| -> Line {
        poly(&[(-0.70, -0.10), (0.70, -0.10), (0.68, 0.62), (0.60, 1.20), (0.62, 1.70), (0.36, 2.10), (0.10, 2.20), (-0.14, 2.32), (-0.46, 2.04), (-0.60, 1.52), (-0.58, 0.90), (-0.69, 0.45)]).iter().map(|p| vec2(p.x * k, 1.05 + (p.y - 1.05) * k) + vec2(rng.signed(), rng.signed()) * 0.018).collect()
    };
    let l = shape(1.0, rng);
    d.lay(&l, 0.0, Paint { low: t.ice[2].shade(-0.25).low, ..t.ice[2] }.foil(0.3).glow(0.05));
    // The one inside: dark, with a cloak, one arm raised to the last blow.
    let far = |p: Paint| Paint { edge: t.ice[1].top, ..p };
    d.lay(&poly(&[(-0.40, 0.02), (0.36, 0.02), (0.30, 0.85), (0.24, 1.42), (0.06, 1.56), (-0.20, 1.52), (-0.34, 1.20), (-0.36, 0.6)]), 0.03, far(t.cloth.shade(-0.50)).of(Stuff::Cloth));
    for s in [-1.0f32, 1.0] {
        d.lay(&poly(&[(s * 0.04, 0.78), (s * 0.20, 0.80), (s * 0.19, 0.42), (s * 0.23, 0.02), (s * 0.05, 0.02), (s * 0.07, 0.40)]), 0.05, far(t.iron.shade(0.10)));
    }
    d.lay(&poly(&[(-0.23, 0.76), (0.21, 0.76), (0.27, 1.34), (0.12, 1.46), (-0.14, 1.46), (-0.28, 1.34)]), 0.07, far(t.iron.shade(0.24)));
    d.lay(&poly(&[(-0.26, 0.86), (0.24, 0.90), (0.25, 0.97), (-0.27, 0.94)]), 0.085, t.rope.shade(-0.3));
    d.lay(&poly(&[(-0.28, 1.36), (-0.12, 1.30), (-0.20, 1.02), (-0.30, 0.74), (-0.42, 0.76), (-0.40, 1.08)]), 0.09, far(t.iron.shade(0.14)));
    d.lay(&poly(&[(0.12, 1.28), (0.27, 1.38), (0.44, 1.62), (0.40, 1.74), (0.28, 1.72), (0.10, 1.46)]), 0.09, far(t.iron.shade(0.14)));
    d.on(lay(-0.02, 1.66).size(0.98).z(0.085), |d| skull(d, &t));
    d.lay(&poly(&[(-0.17, 1.70), (0.13, 1.70), (0.15, 1.84), (0.06, 1.97), (-0.02, 2.04), (-0.10, 1.97), (-0.19, 1.84)]), 0.115, far(t.iron.shade(0.20)));
    d.lay(&poly(&[(-0.045, 1.72), (0.005, 1.72), (0.0, 1.60), (-0.02, 1.54), (-0.04, 1.60)]), 0.13, t.iron.shade(0.34));
    // The sword goes from his hand through the ice into the open air.
    d.on(lay(0.36, 1.68).turn(-0.42 + PI).z(0.12), |d| {
        d.on(lay(0.0, -1.08), |d| sword(d, &t, 1.22));
    });
    // The ice in front of him: a frame with a jagged window, plates, and lines of light across.
    let outer = shape(0.97, rng);
    let window = poly(&[(-0.36, 0.30), (-0.05, 0.18), (0.30, 0.34), (0.40, 0.90), (0.34, 1.40), (0.40, 1.76), (0.10, 2.00), (-0.18, 1.98), (-0.36, 1.66), (-0.32, 1.16), (-0.42, 0.74)]);
    d.lay_open(&outer, &[window], 0.17, Paint { low: t.ice[1].top, ..t.ice[0] }.foil(0.35).glow(0.10));
    for l in [[(-0.66f32, 0.46f32), (-0.44, 0.40), (-0.40, 0.95), (-0.56, 1.45)], [(0.42, 0.10), (0.66, 0.05), (0.62, 0.85), (0.44, 0.72)], [(-0.42, 2.02), (-0.20, 2.02), (-0.36, 1.66), (-0.54, 1.62)], [(0.42, 1.36), (0.58, 1.30), (0.58, 1.66), (0.42, 1.84)]] {
        d.lay(&poly(&l), 0.20, t.snow.shade(-0.06).foil(0.4).glow(0.14).tilt(0.35 * l[0].0.signum(), 0.1));
    }
    for (a, b, w) in [((-0.40f32, 0.62f32), (0.34f32, 1.16f32), 0.050f32), ((-0.34, 1.42), (0.10, 0.96), 0.036), ((0.36, 0.42), (-0.10, 0.80), 0.032), ((0.06, 1.98), (0.38, 1.50), 0.030)] {
        let l = sliver(vec2(a.0, a.1), vec2(b.0, b.1), w, 0.02, rng);
        d.lay(&l, 0.185, t.snow.glow(0.22));
    }
    icicles(&mut d, &[vec2(-0.58, 1.44), vec2(-0.30, 1.56)], 0.34, 0.215, &t, rng);
    cover(&mut d, &[vec2(-0.50, 2.02), vec2(-0.16, 2.31), vec2(0.10, 2.19), vec2(0.38, 2.08)], 0.20, 0.235, t.snow, rng);
    drift_onto(&mut d, &t, 1.75, 0.30, 0.26, rng);
    Item::new(d, 0.8).sink(0.05).hop(0.0)
}

/// A fallen tree across the road, 2.4 m wide and 0.8 m high: he jumps over it.
pub fn log(hues: &Hues, rng: &mut Rng) -> Item {
    let t = Tray::new(hues, Season::Summer, false);
    let mut d = Desk::new(0.012);
    trunk_down(&mut d, &t, 2.35, 0.54, rng);
    rings(&mut d, &t, -1.06, 0.27, 0.13, 0.27, 0.12);
    d.on(lay(-0.55, 0.46).z(0.16), |d| toadstools(d, &t, 3, 0.30, rng));
    for (x, a) in [(0.32f32, -0.5f32), (-0.10, 0.4)] {
        let l = sliver(vec2(x, 0.05), vec2(x + a * 0.4, -0.10), 0.12, 0.02, rng);
        d.lay(&l, 0.14, t.moss.of(Stuff::Rough));
    }
    d.on(lay(1.02, 0.0).turn(0.1).z(0.14), |d| rock(d, Rock::new(0.36, 0.24, 0.6, 0.0), &t.strata[2], Some(t.moss), rng));
    Item::new(d, 1.2).sink(0.04).hop(0.0)
}

/// Dark splinters and grass in front of everything, rooted below the picture.
pub fn front_grass(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010);
    let dark = [t.dark, t.dark.shade(0.08), t.dark.shade(-0.2)];
    let mut mound = vec![vec2(3.2, -2.8), vec2(2.3, -1.72)];
    mound.extend(crooked(vec2(1.5, -0.95), vec2(0.4, -0.38), 4, 0.08, rng));
    mound.extend(crooked(vec2(-0.3, -0.34), vec2(-1.5, -0.95), 4, 0.08, rng));
    mound.extend([vec2(-2.35, -1.66), vec2(-3.2, -2.8)]);
    d.lay(&mound, 0.14, dark[2].of(Stuff::Crumpled));
    d.on(lay(0.0, -0.35), |d| super::water::reeds(d, h + 0.35, 1.7, 13, dark, rng));
    Item::new(d, 1.1).gap(5.0).bend(0.12).hop(0.0)
}

/// Small stones for the hills.
pub fn far_stones(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.022);
    let l = blob(rng, h * 0.9, h * 0.55, 7, 0.18);
    d.lay(&l, 0.0, sunk(t.stone[1], 0.3).of(Stuff::Crumpled));
    let l: Line = l.iter().map(|p| *p * 0.66 + vec2(-h * 0.14, h * 0.12)).collect();
    d.lay(&l, 0.03, t.cap().of(if t.winter { Stuff::Rough } else { Stuff::Crumpled }).shade(-0.05));
    let l: Line = (0..5).map(|i| Vec2::angled(i as f32 / 5.0 * TAU) * h * rng.range(0.26, 0.40) + vec2(h * 0.85, -h * 0.12)).collect();
    d.lay(&l, 0.05, t.stone[2].of(Stuff::Crumpled));
    Item::new(d, h).gap(2.2).sink(0.0)
}
