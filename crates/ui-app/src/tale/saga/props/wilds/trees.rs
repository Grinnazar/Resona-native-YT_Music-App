//! Everything that grows out in the wild: from giants that leave the picture at the top to ferns and mushrooms.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use egui::{Vec2, vec2};

use super::shapes::{Growth, Limb, Tray, band, cover, crooked, fine, fringe, grow, icicles, leaflet, limbs, rag, sliver, stag, sunk, thorny};
use crate::progress_bar::scene::rng::{Rng, lerp, noise1};
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Desk, Line, Paint, Stuff, blob, curve, lay, moved, poly, star, strip, teeth};
use crate::tale::saga::props::Item;

/// One bough of a spruce that points to the right: a long blade that hangs down, with needles on its lower side.
fn bough(long: f32, deep: f32, droop: f32, needles: usize, rng: &mut Rng) -> Line {
    let up = |t: f32| vec2(long * t, deep * (0.55 * (1.0 - t) + 0.50 * (t.max(0.0) * PI).sin()) - droop * t.max(0.0).powf(1.35));
    let mut out: Line = [-0.06, 0.30, 0.66].iter().map(|t| up(*t)).collect();
    out.push(vec2(long * 1.04, -droop * 0.98));
    for k in 0..needles {
        let t = 1.0 - (k as f32 + 0.62) / needles as f32;
        let thick = deep * lerp(1.15, 0.30, t);
        out.push(up(t) + vec2(long * 0.055, -thick * rng.range(0.85, 1.35)));
        out.push(up(t - 0.26 / needles as f32) - vec2(0.0, thick * 0.42));
    }
    out.push(vec2(-long * 0.06, -deep * 0.55));
    out
}

/// A spruce, `h` high and `wide` metres wide: boughs on both sides, the upper ones on top of the lower ones.
/// `laden` puts so much snow on it that only the tips of the needles show.
pub fn spruce(t: &Tray, h: f32, wide: f32, laden: bool, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.016).sway(h * 0.1, h);
    let lean = rng.signed() * h * 0.015;
    let trunk = strip(&[vec2(0.0, -0.2), vec2(lean, h * 0.4), vec2(-lean, h * 0.95)], h * 0.044, h * 0.010);
    d.lay(&trunk, 0.0, sunk(t.wood[1], 0.35).of(Stuff::Bark));
    let n = ((h * 1.35) as usize).clamp(6, 10);
    for i in 0..n {
        let k = i as f32 / n as f32;
        let (y, deep) = (h * lerp(0.17, 0.89, k), h * lerp(0.105, 0.072, k));
        let reach = wide * 0.5 * lerp(1.0, 0.20, k.powf(0.9));
        for s in [-1.0f32, 1.0] {
            let long = reach * rng.range(0.76, 1.18);
            let droop = long * rng.range(0.30, 0.60) + deep * 0.25;
            let z = 0.05 + 0.05 * i as f32 + if s > 0.0 { 0.022 } else { 0.0 };
            d.on(lay(0.0, y + rng.signed() * h * 0.012).wide(s, 1.0).z(z), |d| {
                let l = bough(long, deep, droop, 6, rng);
                d.lay(&l, 0.0, t.needle[0].shade(0.05 * (i % 3) as f32 - 0.06));
                if laden || t.winter {
                    let (k, thick) = if laden { (0.94, 0.95) } else { (0.80, 0.55) };
                    let l = bough(long * k, deep * thick, droop * k * 0.94, 3, rng);
                    d.lay(&moved(&l, vec2(0.0, deep * 0.16)), 0.022, t.snow.shade(if s > 0.0 { -0.10 } else { 0.0 }).of(Stuff::Rough).tilt(-0.15 * s, 0.2));
                } else {
                    let l = bough(long * 0.74, deep * 0.62, droop * 0.60, 4, rng);
                    d.lay(&l, 0.022, t.needle[1].shade(if s > 0.0 { -0.10 } else { 0.06 }).tilt(-0.2 * s, 0.2));
                }
            });
        }
    }
    let tip = poly(&[(-h * 0.020, h * 0.86), (h * 0.020, h * 0.86), (h * 0.010, h * 0.94), (0.0, h * 1.02), (-h * 0.010, h * 0.94)]);
    d.lay(&tip, 0.08 + 0.05 * n as f32, if t.winter { t.snow } else { t.needle[1] });
    Item::new(d, wide * 0.42).gap(0.7).bend(0.22)
}

/// A spruce for the hills, cut with few points: a jagged shape, its lit side, a little snow.
pub fn far_spruce(t: &Tray, h: f32, wide: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.022).sway(h * 0.1, h);
    let n = 5;
    d.lay(&poly(&[(-h * 0.022, -0.2), (h * 0.022, -0.2), (h * 0.018, h * 0.3), (-h * 0.018, h * 0.3)]), -0.02, t.wood[2]);
    let mut side = |s: f32, k: f32| -> Line {
        (0..n)
            .flat_map(|i| {
                let f = i as f32 / n as f32;
                let (long, y) = (wide * 0.5 * k * lerp(1.0, 0.24, f) * rng.range(0.80, 1.15), h * lerp(0.17, 0.86, f));
                [vec2(s * long, y - long * 0.42), vec2(s * long * 0.40, y + h * 0.055)]
            })
            .collect()
    };
    let mut line = side(1.0, 1.0);
    line.push(vec2(0.0, h));
    line.extend(side(-1.0, 1.0).into_iter().rev());
    let mut lit = side(-1.0, 0.86);
    lit.push(vec2(-0.01, h * 0.97));
    lit.push(vec2(0.03 * h, h * 0.55));
    lit.push(vec2(0.0, h * 0.10));
    let (a, b) = if t.winter { (t.needle[0], t.snow) } else { (t.needle[0].shade(-0.04), t.needle[1]) };
    d.lay(&line, 0.0, a);
    d.lay(&lit, 0.03, b.tilt(-0.25, 0.1));
    Item::new(d, wide * 0.42).gap(0.5).bend(0.18)
}

/// A bare tree full of thorns, its branches as crooked as fingers.
pub fn thorn_tree(t: &Tray, h: f32, rags: bool, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014).sway(h * 0.25, h);
    let g = Growth { wild: 0.50, fork: 0.90, lift: 0.05, thorn: h * 0.036 };
    let mut all = Vec::new();
    grow(&mut all, vec2(0.0, -0.15), FRAC_PI_2 + 0.16 * rng.signed(), h * 0.40, h * 0.085, 3, 0, &g, rng);
    // One dead arm low on the trunk.
    let low = all[0].way[2];
    let s = if rng.chance(0.5) { 0.35 } else { PI - 0.35 };
    grow(&mut all, low, s, h * 0.26, h * 0.036, 1, 1, &g, rng);
    let wood = [t.wood[1], t.wood[2], t.wood[2].shade(-0.25)];
    limbs(&mut d, &all, 0.20, &g, &wood, t.winter.then_some(t.snow), rng);
    claws(&mut d, t, h * 0.05, h * 0.16, 0.24, rng);
    if rags {
        for l in all.iter().filter(|l| l.level == 2).take(2) {
            let at = l.way[2];
            d.on(lay(at.x, at.y).z(0.26), |d| rag(d, h * 0.07, h * rng.range(0.14, 0.22), 0.0, t.cloth, rng));
        }
    }
    Item::new(d, h * 0.30).gap(0.9).bend(0.14)
}

/// Roots that grip the ground around a trunk of `half` metres half width. They come out of its bark as thin as
/// blades, are thickest at the knee and end in a point.
fn claws(d: &mut Desk, t: &Tray, half: f32, reach: f32, z: f32, rng: &mut Rng) {
    for (i, (k, far)) in [(-1.0f32, 1.0f32), (0.95, 1.05), (-0.66, 0.60), (0.62, 0.52), (-0.24, 0.42), (0.26, 0.50)].into_iter().enumerate() {
        let long = reach * far * rng.range(0.8, 1.25);
        let high = half * rng.range(2.6, 4.4);
        let way = curve(&[vec2(k * half * 0.60, high), vec2(k * half * 0.84, high * 0.45), vec2(k * (half + long * 0.34), half * 0.62), vec2(k * (half + long * 0.74), half * 0.16), vec2(k * (half + long), -0.10)], 2);
        let wide = |f: f32| half * (0.05 + 0.74 * (PI * f.max(0.0).powf(0.85)).sin().max(0.0).powf(0.8));
        let deep = z + 0.028 * i as f32;
        d.lay(&band(&way, wide), deep, sunk(t.wood[[1, 0, 2, 1, 0, 2][i]], 0.25).of(Stuff::Bark).tilt(0.25 * k, 0.1));
        if half < 0.35 {
            continue;
        }
        // On a large one: its shady side, and something that lies on its back.
        let low: Line = way[2..].iter().map(|p| *p + vec2(half * 0.03, -half * 0.10)).collect();
        d.lay(&band(&low, |f| wide(0.25 + 0.75 * f) * 0.40), deep + 0.016, t.wood[2].shade(-0.12).of(Stuff::Bark).tilt(0.4, -0.2));
        if i < 3 {
            let mut top: Line = way[4..8].iter().map(|p| *p + vec2(0.0, half * 0.24)).collect();
            if k < 0.0 {
                top.reverse();
            }
            cover(d, &top, half * 0.24, deep + 0.034, t.cap(), rng);
        }
    }
}

/// A pad of leaves, flat below: three sheets with pointed leaves around them and holes that show what is behind.
fn pad(d: &mut Desk, w: f32, h: f32, leaf: f32, papers: &[Paint; 3], rng: &mut Rng) {
    for (i, k) in [1.0f32, 0.80, 0.54].into_iter().enumerate() {
        let n = 8;
        let from = rng.range(0.0, 0.7);
        let line: Line = (0..n)
            .map(|j| {
                let (s, c) = (from + j as f32 / n as f32 * TAU).sin_cos();
                vec2(c * w * 0.5 * rng.range(0.84, 1.16), if s > 0.0 { s } else { s * 0.45 } * h * 0.5 * rng.range(0.80, 1.25)) * k
            })
            .collect();
        let line = moved(&teeth(&line, leaf, leaf * 0.95, leaf * 0.45, rng), vec2(-w * 0.05, h * 0.10) * i as f32);
        let holes: Vec<Line> = (0..usize::from(i < 2))
            .map(|j| {
                let at = vec2(w * k * (0.24 * if (i + j) % 2 == 0 { 1.0 } else { -1.0 } + 0.06 * rng.signed()), h * 0.06 * rng.signed());
                let (a, b) = (leaf * rng.range(0.45, 0.80), leaf * rng.range(0.22, 0.40));
                vec![at + vec2(-a, 0.0), at + vec2(0.0, -b), at + vec2(a, b * 0.5), at + vec2(0.0, b)]
            })
            .collect();
        d.lay_open(&line, &holes, 0.040 * i as f32, papers[i].tilt(-0.10 * i as f32, 0.12 * i as f32));
    }
}

/// An old tree with a wide crown: blossoms in spring, red and gold in autumn, bare with snow in winter.
pub fn broad(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.016).sway(h * 0.3, h);
    let g = Growth { wild: 0.34, fork: 0.72, lift: 0.02, thorn: if t.winter { h * 0.02 } else { 0.0 } };
    let trunk = [vec2(0.0, -0.15), vec2(h * 0.03 * rng.signed(), h * 0.16), vec2(h * 0.05 * rng.signed(), h * 0.38)];
    let top = trunk[2];
    let mut all = Vec::new();
    for (i, a) in [2.75f32, 2.15, 1.55, 1.0, 0.42].into_iter().enumerate() {
        let from = top - vec2(0.0, h * 0.05 * (i % 2) as f32);
        grow(&mut all, from, a + 0.15 * rng.signed(), h * rng.range(0.26, 0.34), h * 0.045, if t.winter { 2 } else { 1 }, 1, &g, rng);
    }
    limbs(&mut d, &all, 0.12, &g, &t.wood, t.winter.then_some(t.snow), rng);
    let line = thorny(&trunk, h * 0.125, h * 0.080, 0.0, rng);
    d.lay(&line, 0.14, sunk(t.wood[1], 0.25).of(Stuff::Bark));
    for i in 0..6 {
        let x = h * 0.045 * (i as f32 / 5.0 * 2.0 - 1.0);
        let l = sliver(vec2(x * 1.15, h * rng.range(-0.01, 0.06)), vec2(x * 0.75 + top.x * 0.8, h * rng.range(0.24, 0.40)), h * 0.022, h * 0.012, rng);
        d.lay(&l, 0.17 + 0.012 * (i % 3) as f32, t.wood[if i % 2 == 0 { 0 } else { 2 }].of(Stuff::Bark));
    }
    claws(&mut d, t, h * 0.055, h * 0.11, 0.20, rng);
    if !t.winter {
        crown(&mut d, t, h, &all, rng);
    }
    Item::new(d, h * 0.36).gap(0.8).bend(0.20)
}

/// Leaves at the ends of the branches.
fn crown(d: &mut Desk, t: &Tray, h: f32, all: &[Limb], rng: &mut Rng) {
    // Three branches belong together: a pad for each of the five large ones, and one more for those in the middle.
    let ends = all.iter().enumerate().filter(|(i, _)| i % 3 == 0 || i % 3 == 1 && (2..13).contains(i));
    for (i, at) in ends.filter_map(|(_, l)| l.way.last()).enumerate() {
        let (w, z) = (h * rng.range(0.28, 0.40), 0.22 + 0.055 * (i % 5) as f32);
        d.on(lay(at.x, at.y).z(z), |d| {
            pad(d, w, w * rng.range(0.42, 0.56), h * 0.052, &t.leaf, rng);
            match t.season {
                Season::Spring => {
                    // One open blossom, and petals that have come off.
                    for k in 0..3 {
                        let p = vec2(rng.signed() * w * 0.38, rng.signed() * w * 0.14 - if k == 2 { h * 0.12 } else { 0.0 });
                        let s = h * 0.013;
                        d.on(lay(p.x, p.y).turn(rng.unit() * TAU).z(0.10), |d| {
                            fine(d, 0.006, |d| {
                                let l = if k == 0 { star(h * 0.020, h * 0.008, 5) } else { poly(&[(-s, 0.0), (0.0, -s * 0.6), (s, 0.0), (0.0, s * 0.7)]) };
                                d.lay(&l, 0.0, t.leaf[2].shade(0.45));
                            });
                        });
                    }
                }
                Season::Autumn => {
                    // The first leaves are falling.
                    for k in 0..2 {
                        let p = vec2(rng.signed() * w * 0.5, -h * rng.range(0.10, 0.34));
                        let s = h * 0.016;
                        d.on(lay(p.x, p.y).turn(rng.unit() * TAU).z(0.10), |d| {
                            d.lay(&poly(&[(-s, 0.0), (-s * 0.2, -s * 0.6), (s * 1.3, 0.0), (0.0, s * 0.7)]), 0.0, t.leaf[1 + k]);
                        });
                    }
                }
                _ => {}
            }
        });
    }
}

/// Two or three birches from one root: white, with black scars.
pub fn birch(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012).sway(h * 0.2, h);
    let white = Paint { low: t.bone.shade(-0.24).low, ..t.bone.shade(0.35) };
    let g = Growth { wild: 0.30, fork: 0.6, lift: -0.16, thorn: 0.0 };
    for (i, lean) in [-0.13f32, 0.17, 0.03].into_iter().enumerate() {
        let (h, z) = (h * [0.86, 0.74, 1.0][i] * rng.range(0.94, 1.04), 0.16 * i as f32);
        let foot = 0.16 * (i as f32 - 1.0);
        let way = [vec2(foot, -0.15), vec2(foot + lean * h * 0.18, h * 0.3), vec2(foot + lean * h * 0.62, h * 0.66), vec2(foot + lean * h * 1.05, h)];
        let at = |f: f32| {
            let k = (f * 3.0).clamp(0.0, 2.999);
            way[k as usize] + (way[k as usize + 1] - way[k as usize]) * k.fract()
        };
        let mut twigs = Vec::new();
        for j in 0..6 {
            let f = 0.42 + 0.11 * j as f32;
            let a = if j % 2 == 0 { 0.5 } else { PI - 0.5 } + 0.25 * rng.signed();
            grow(&mut twigs, at(f), a, h * lerp(0.20, 0.10, f), h * 0.011, usize::from(t.winter), 1, &g, rng);
        }
        limbs(&mut d, &twigs, z, &g, &[t.wood[2], t.wood[2], t.wood[2]], None, rng);
        let line = thorny(&way, h * 0.036, h * 0.010, 0.0, rng);
        d.lay(&line, z + 0.02, white.of(Stuff::Card));
        d.lay(&strip(&[way[0] + vec2(h * 0.010, 0.0), way[1] + vec2(h * 0.008, 0.0), way[2] + vec2(h * 0.005, 0.0)], h * 0.013, h * 0.006), z + 0.032, white.shade(-0.24).tilt(0.4, 0.0));
        for j in 0..9 {
            let p = at(0.04 + 0.09 * j as f32 + 0.03 * rng.signed());
            let (s, w) = (if rng.chance(0.5) { 1.0 } else { -1.0 }, h * 0.016 * (1.0 - 0.07 * j as f32));
            let scar = [p + vec2(-s * w, -0.02), p + vec2(s * w * 0.55, -h * 0.004), p + vec2(s * w * 0.1, h * 0.003), p + vec2(-s * w, h * 0.007)];
            fine(&mut d, 0.004, |d| {
                d.lay(&scar, z + 0.045, t.wood[2].shade(-0.35));
            });
        }
        if t.winter {
            continue;
        }
        // Leaves on two twigs of three.
        for (j, l) in twigs.iter().enumerate().filter(|(j, _)| j % 3 != 1) {
            let p = l.way[3];
            let w = h * rng.range(0.12, 0.17);
            d.on(lay(p.x, p.y).z(z + 0.05 + 0.03 * (j % 3) as f32), |d| pad(d, w, w * 0.75, h * 0.031, &t.leaf, rng));
        }
    }
    Item::new(d, h * 0.20).gap(0.9).bend(0.26)
}

/// A trunk so high that it leaves the picture. With `eyes` somebody lives in it.
pub fn giant(t: &Tray, eyes: bool, rng: &mut Rng) -> Item {
    let (h, w) = (11.8, rng.range(1.25, 1.80));
    let mut d = Desk::new(0.020).sway(h * 0.5, h * 1.6);
    let left = crooked(vec2(-w * 0.72, -0.2), vec2(-w * 0.50, 1.7), 3, 0.06, rng);
    let mut line = left;
    line.extend(crooked(vec2(-w * 0.46, 2.2), vec2(-w * 0.36, h), 6, 0.09, rng));
    line.extend(crooked(vec2(w * 0.38, h), vec2(w * 0.47, 2.0), 6, 0.09, rng));
    line.extend(crooked(vec2(w * 0.52, 1.5), vec2(w * 0.76, -0.2), 3, 0.06, rng));
    d.lay(&line, 0.0, sunk(t.wood[1], 0.30).of(Stuff::Bark));
    // Bark in long strips, folded away from the light on the right.
    for i in 0..16 {
        let k = (i as f32 * 0.618).fract() * 2.0 - 1.0;
        let y = (i as f32 / 16.0) * 8.6 + rng.range(-0.4, 0.4);
        let long = rng.range(1.8, 3.8);
        let x = |y: f32| k * w * lerp(0.44, 0.33, y / h);
        let l = sliver(vec2(x(y), y.max(0.05)), vec2(x(y + long) + 0.05 * rng.signed(), y + long), w * rng.range(0.10, 0.20), 0.10, rng);
        let p = if k < -0.25 { t.wood[0] } else if k < 0.30 { t.wood[if i % 2 == 0 { 0 } else { 2 }] } else { t.wood[2] };
        d.lay(&l, 0.035 + 0.014 * (i % 5) as f32, p.shade(0.07 * rng.signed()).of(Stuff::Bark).tilt(k * 0.55, 0.0));
    }
    // A hole where a branch broke off, its bark curled around it.
    let at = vec2(w * rng.range(-0.12, 0.12), rng.range(2.6, 3.6));
    for (i, k) in [1.0f32, 0.76, 0.52].into_iter().enumerate() {
        let l: Line = [(0.05f32, 1.0f32), (0.52, 0.52), (0.60, 0.06), (0.40, -0.50), (0.02, -1.05), (-0.46, -0.44), (-0.58, 0.10), (-0.34, 0.62)].iter().map(|(x, y)| at + vec2(x * w * 0.30, y * 0.62) * (k * rng.range(0.90, 1.10))).collect();
        d.lay(&l, 0.115 + 0.022 * i as f32, if i == 2 { t.hole } else { t.wood[2 - i * 2].of(Stuff::Bark) });
    }
    if eyes {
        for s in [-1.0f32, 1.0] {
            let p = at + vec2(s * w * 0.052, 0.02);
            fine(&mut d, 0.004, |d| {
                d.lay(&[p + vec2(-s * 0.030, -0.030), p + vec2(s * 0.045, 0.030), p + vec2(-s * 0.012, 0.018)], 0.185, t.ember);
            });
        }
    }
    let g = Growth { wild: 0.30, fork: 0.7, lift: 0.05, thorn: 0.10 };
    for (i, (s, y)) in [(1.0f32, 4.6), (-1.0, 5.7), (1.0, 7.0)].into_iter().enumerate() {
        let mut all = Vec::new();
        let y = y + 0.4 * rng.signed();
        let out = rng.range(1.3, 2.3);
        grow(&mut all, vec2(s * w * 0.30, y), if s > 0.0 { 0.22 } else { PI - 0.22 }, out, 0.19, 1, 1, &g, rng);
        limbs(&mut d, &all, 0.02, &g, &t.wood, t.winter.then_some(t.snow), rng);
        if t.winter {
            continue;
        }
        for (j, l) in all.iter().enumerate().filter(|(j, _)| *j != 1) {
            let p = l.way[4];
            let w = rng.range(1.3, 2.1);
            d.on(lay(p.x, p.y).z(0.10 + 0.05 * (i + j) as f32), |d| pad(d, w, w * 0.30, 0.25, &[t.needle[0], t.needle[1], t.leaf[1]], rng));
        }
    }
    // Fungus like shelves, and roots like claws.
    let s = if rng.chance(0.5) { 1.0 } else { -1.0 };
    for i in 0..4 {
        let (y, r) = (1.15 + 0.30 * i as f32, 0.24 - 0.035 * i as f32);
        d.lay(&poly(&[(s * w * 0.30, y), (s * (w * 0.46 + r * 0.8), y - 0.02), (s * (w * 0.46 + r * 1.3), y + 0.04), (s * (w * 0.46 + r * 0.6), y + 0.12), (s * w * 0.34, y + 0.15)]), 0.13, t.bone.shade(-0.12 * i as f32).tilt(0.0, 0.4));
    }
    claws(&mut d, t, w * 0.52, 0.95, 0.16, rng);
    Item::new(d, w * 0.85).gap(2.4).bend(0.16).hop(0.4)
}

/// A trunk on the ground, `long` metres long and `r` thick; its right end is broken into splinters.
pub fn trunk_down(d: &mut Desk, t: &Tray, long: f32, r: f32, rng: &mut Rng) {
    let half = long * 0.5;
    let mut line = crooked(vec2(half * 0.70, 0.0), vec2(-half * 0.96, -0.02), 5, r * 0.05, rng);
    line.push(vec2(-half, r * 0.5));
    line.extend(crooked(vec2(-half * 0.95, r * 0.98), vec2(half * 0.62, r * 0.90), 5, r * 0.06, rng));
    // Teeth of torn wood.
    for (x, y) in [(0.98, 0.84), (0.72, 0.70), (0.90, 0.60), (0.70, 0.48), (1.0, 0.36), (0.74, 0.24), (0.86, 0.10)] {
        line.push(vec2(half * (x + 0.05 * rng.signed()), r * y));
    }
    d.lay(&line, 0.0, sunk(t.wood[1], 0.42).of(Stuff::Bark));
    // The wood inside is lighter than the bark.
    let mut torn = vec![vec2(half * 0.44, r * 0.10), vec2(half * 0.52, r * 0.84)];
    for (x, y) in [(0.88, 0.76), (0.62, 0.64), (0.80, 0.55), (0.60, 0.44), (0.90, 0.33), (0.64, 0.22)] {
        torn.push(vec2(half * (x + 0.04 * rng.signed()), r * y));
    }
    d.lay(&torn, 0.035, t.rope.shade(-0.06).of(Stuff::Bark));
    let count = (long * 3.2) as usize + 3;
    for i in 0..count {
        let k = (i as f32 * 0.618).fract();
        let x = lerp(-0.94, 0.36, i as f32 / count as f32) * half;
        let l = sliver(vec2(x, r * lerp(0.12, 0.90, k)), vec2((x + rng.range(0.5, 1.1)).min(half * 0.66), r * lerp(0.12, 0.90, k) + 0.04 * rng.signed()), r * rng.range(0.13, 0.22), r * 0.06, rng);
        d.lay(&l, 0.035 + 0.014 * (i % 4) as f32, t.wood[if k > 0.5 { 0 } else { 2 }].shade(0.08 * rng.signed()).of(Stuff::Strips).tilt(0.0, (k - 0.5) * 1.1));
    }
    for (x, tall, lean) in [(-0.35f32, 0.55f32, -0.25f32), (0.18, 0.38, 0.30)] {
        let (x, tall) = (half * x, r * tall);
        let w = r * 0.13;
        d.lay(&poly(&[(x - w, r * 0.72), (x + w, r * 0.72), (x + w * 0.8 + lean * tall, r * 0.9 + tall * 0.8), (x + lean * tall, r * 0.9 + tall * 0.55), (x - w * 0.5 + lean * tall, r * 0.9 + tall)]), 0.05, sunk(t.wood[0], 0.25).of(Stuff::Bark));
    }
    let top: Line = (0..=6).map(|i| vec2(lerp(-0.92, 0.42, i as f32 / 6.0) * half, r * (0.95 + 0.03 * rng.signed()))).collect();
    cover(d, &top, r * 0.34, 0.10, t.cap(), rng);
}

/// The rings of a sawn trunk, seen from the side: an ellipse at (x, y).
pub fn rings(d: &mut Desk, t: &Tray, x: f32, y: f32, rx: f32, ry: f32, z: f32) {
    for (i, k) in [1.0f32, 0.78, 0.54, 0.26].into_iter().enumerate() {
        let l: Line = (0..12).map(|j| Vec2::angled(j as f32 / 12.0 * TAU)).map(|v| vec2(x + v.x * rx * k, y + v.y * ry * k)).collect();
        d.lay(&l, z + 0.012 * i as f32, if i == 0 { t.wood[2] } else { t.rope.shade(if i % 2 == 0 { -0.24 } else { 0.0 }) });
    }
}

/// A fallen giant with its roots in the air.
pub fn fallen(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let (long, r) = (rng.range(4.4, 5.4), rng.range(0.85, 1.05));
    trunk_down(&mut d, t, long, r, rng);
    let mid = vec2(-long * 0.5 + 0.10, r * 0.56);
    // Earth still sticks to the roots, broken off all around.
    for (i, k) in [1.0f32, 0.70].into_iter().enumerate() {
        let clod: Line = (0..15)
            .map(|j| Vec2::angled(j as f32 / 15.0 * TAU) * (r * k * if j % 2 == 0 { rng.range(0.70, 0.92) } else { rng.range(0.46, 0.62) }))
            .map(|v| mid + vec2(v.x * 0.80, v.y.max(-0.62 * r)))
            .collect();
        d.lay(&clod, 0.10 + 0.05 * i as f32, sunk(t.wood[2], 0.2).shade(0.12 * i as f32 - 0.06).of(Stuff::Crumpled));
    }
    for i in 0..11 {
        let a = lerp(0.95, 5.2, i as f32 / 10.0) + 0.12 * rng.signed();
        let v = Vec2::angled(a);
        let from = mid + v * (r * 0.12);
        let out = r * rng.range(0.80, 1.35);
        let way = [from, from + v * (out * 0.5) + vec2(-0.05, 0.10 * rng.signed()), from + v * out + vec2(0.0, 0.16 * rng.signed())];
        if way[2].y < -0.1 {
            continue;
        }
        let l = thorny(&way, 0.20, 0.03, 0.12, rng);
        d.lay(&l, 0.19 + 0.018 * (i % 4) as f32, t.wood[[0, 1, 0, 2][i % 4]].shade(0.06).of(Stuff::Bark));
    }
    for (x, y, s) in [(-0.16f32, 0.20f32, 0.12f32), (0.12, -0.16, 0.10), (0.04, 0.34, 0.08)] {
        let l = blob(rng, s, s * 0.8, 6, 0.18);
        d.lay(&moved(&l, mid + vec2(x, y) * r), 0.27, t.stone[0].of(Stuff::Crumpled));
    }
    if !t.winter {
        d.on(lay(long * 0.10, r * 0.96).z(0.14), |d| toadstools(d, t, 3, 0.42, rng));
    }
    Item::new(d, long * 0.5 + 0.5).gap(1.2).often(0.5)
}

/// A frond along `way`: narrow leaves in pairs that point towards its tip, the longest ones in its lower half.
fn frond(way: &[Vec2], leaf: f32) -> Line {
    let n = way.len() - 1;
    let (mut out, mut back) = (Line::new(), Line::new());
    for i in 0..n {
        let d = way[i + 1] - way[i];
        let side = vec2(-d.y, d.x).normalized();
        let f = i as f32 / n as f32;
        let long = leaf * (0.50 + 2.0 * f).min(1.15 - 0.95 * f);
        for (list, s) in [(&mut out, -1.0f32), (&mut back, 1.0)] {
            list.push(way[i] + d * 0.08 + side * (s * leaf * 0.055));
            list.push(way[i] + d * 1.10 + side * (s * long));
            list.push(way[i] + d * 0.64 + side * (s * leaf * 0.065));
        }
    }
    out.push(way[n]);
    back.reverse();
    out.extend(back);
    out
}

/// A fern, `size` metres high, its fronds in a fan.
pub fn fern(d: &mut Desk, size: f32, fronds: usize, papers: [Paint; 2], rng: &mut Rng) {
    d.sway = Some((0.0, size));
    for i in 0..fronds {
        // From the outside to the middle, so the high ones lie on top.
        let k = (i / 2 + 1) as f32 / (fronds as f32 * 0.5 + 0.5);
        let s = if i % 2 == 0 { -1.0 } else { 1.0 };
        let a = FRAC_PI_2 + s * lerp(1.05, 0.08, k) + 0.10 * rng.signed();
        let long = size * lerp(1.25, 1.05, k) * rng.range(0.92, 1.12);
        // Small fans have shorter leaves, so they get along with fewer pairs.
        let n = if fronds > 4 { 7 } else { 5 };
        // Each one rises and then bows down under its own weight.
        let way: Line = (0..=n)
            .map(|j| {
                let f = j as f32 / n as f32;
                Vec2::angled(a) * (long * f) + vec2(s * long * 0.16 * f * f, -long * 0.40 * f * f * (0.35 + a.cos().abs())) + vec2(s * 0.03, -0.05)
            })
            .collect();
        let l = frond(&way, size * 0.23);
        fine(d, 0.007, |d| {
            d.lay(&l, 0.035 * i as f32, sunk(papers[i % 2], 0.40).shade(0.05 * (i % 3) as f32).tilt(0.25 * s, 0.1));
        });
    }
    d.sway = None;
}

/// Toadstools with pointed hats and torn brims.
pub fn toadstools(d: &mut Desk, t: &Tray, count: usize, size: f32, rng: &mut Rng) {
    for i in 0..count {
        let k = [1.0, 0.68, 0.50, 0.80, 0.42][i % 5] * rng.range(0.88, 1.12) * size;
        let x = [0.0, -0.52, 0.50, 0.92, -0.86][i % 5] * size + 0.05 * rng.signed();
        let lean = 0.16 * rng.signed() * k;
        let (w, y, high) = (k * 0.42, k * 0.62, k * 0.50);
        let z = 0.06 * ((i * 2) % 5) as f32;
        fine(d, 0.010, |d| {
            d.lay(&strip(&[vec2(x, -0.05), vec2(x - lean * 0.4, y * 0.5), vec2(x + lean, y * 1.08)], k * 0.10, k * 0.065), z, t.bone.shade(-0.16));
            // Gills that shine a little.
            let mut gills = vec![vec2(x + lean + w * 0.80, y + high * 0.06), vec2(x + lean - w * 0.80, y + high * 0.06)];
            gills.extend((0..7).map(|j| vec2(x + lean + w * lerp(-0.72, 0.72, j as f32 / 6.0), y - if j % 2 == 0 { k * 0.11 } else { k * 0.03 })));
            d.lay(&gills, z + 0.016, t.ember.glow(0.22).shade(-0.12));
            let mut hat = vec![vec2(x + lean + w, y - k * 0.03), vec2(x + lean + w * 0.62, y + high * 0.34), vec2(x + lean + w * 0.18, y + high * 0.76), vec2(x + lean * 1.8 - w * 0.06, y + high), vec2(x + lean - w * 0.26, y + high * 0.66), vec2(x + lean - w * 0.70, y + high * 0.30), vec2(x + lean - w, y - k * 0.03)];
            hat.extend((0..6).map(|j| vec2(x + lean + w * lerp(-0.78, 0.78, j as f32 / 5.0), y + if j % 2 == 0 { k * 0.07 } else { -k * rng.range(0.02, 0.06) })));
            d.lay(&hat, z + 0.036, sunk(t.leaf[1], 0.18));
            for (a, b) in [(-0.30f32, 0.34f32), (0.16, 0.46), (-0.02, 0.68)] {
                let (px, py, s) = (x + lean + a * w, y + b * high, k * 0.045);
                d.lay(&poly(&[(px - s, py), (px, py - s * 0.6), (px + s, py + s * 0.2), (px, py + s * 0.8)]), z + 0.050, t.bone);
            }
        });
    }
}

/// Snow or moss on something that bends over like an arc.
fn capped(d: &mut Desk, t: &Tray, way: &[Vec2], z: f32, rng: &mut Rng) {
    let mut top: Line = way.iter().map(|p| *p + vec2(0.0, 0.05)).collect();
    if top[0].x > top[top.len() - 1].x {
        top.reverse();
    }
    cover(d, &top, 0.12, z, t.cap(), rng);
}

/// Brambles, `h` metres high: long canes that rise from one root and bow down again with all their thorns.
pub fn brambles(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012).sway(0.0, h * 1.3);
    for (i, (out, high)) in [(-1.05f32, 0.55f32), (1.10, 0.60), (-0.66, 0.86), (0.72, 0.80), (0.34, 1.0)].into_iter().enumerate() {
        let (out, high) = (out * h * rng.range(0.85, 1.08), high * h * rng.range(0.86, 0.98));
        let way = curve(&[vec2(-out * 0.08, -0.08), vec2(out * 0.14, high * 0.64), vec2(out * 0.52, high), vec2(out, high * 0.58)], 2);
        let z = 0.045 * i as f32;
        d.lay(&thorny(&way, h * 0.090, h * 0.020, h * 0.13, rng), z, sunk(t.wood[i % 3], 0.30).of(Stuff::Bark));
        if t.winter {
            capped(&mut d, t, &way[2..6], z + 0.02, rng);
        } else {
            d.on(lay(way[4].x, way[4].y).turn(rng.signed() - 0.6 * out.signum()).size(h * 0.095).z(z + 0.02), |d| leaflet(d, t.leaf[1 + i % 2]));
        }
    }
    Item::new(d, h * 0.9).gap(1.4).bend(0.10)
}

/// Roots that come out of the ground and go back in, like the fingers of something that lies below.
pub fn roots(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012);
    for i in 0..4 {
        let x = lerp(-0.75, 0.45, i as f32 / 3.0) + 0.08 * rng.signed();
        let (out, high) = (rng.range(0.55, 0.95) * if rng.chance(0.5) { 1.0 } else { -1.0 }, rng.range(0.38, 0.95));
        let way = curve(&[vec2(x, -0.12), vec2(x + out * 0.12, high * 0.70), vec2(x + out * 0.48, high), vec2(x + out * 0.86, high * 0.52), vec2(x + out, -0.12)], 2);
        let l = thorny(&way, 0.17, 0.08, 0.10, rng);
        d.lay(&l, 0.055 * i as f32, sunk(t.wood[i % 3], 0.35).of(Stuff::Bark));
        if t.winter || i % 2 == 0 {
            capped(&mut d, t, &way[2..6], 0.055 * i as f32 + 0.02, rng);
        }
    }
    Item::new(d, 0.9).gap(1.6).often(0.8)
}

/// What is left of a tree that somebody felled: rings, splinters, moss.
pub fn stump(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012);
    let (w, h) = (rng.range(0.42, 0.55), rng.range(0.50, 0.70));
    let l = poly(&[(-w * 1.5, -0.08), (-w * 0.95, 0.12), (-w * 0.80, h * 0.8), (-w * 0.62, h * 0.96), (-w * 0.30, h * 1.32), (-w * 0.18, h * 1.02), (w * 0.10, h * 1.12), (w * 0.24, h * 1.55), (w * 0.44, h * 1.05), (w * 0.82, h * 0.84), (w * 0.95, 0.14), (w * 1.55, -0.08)]);
    d.lay(&l, 0.0, sunk(t.wood[1], 0.35).of(Stuff::Bark));
    for i in 0..9 {
        let x = lerp(-0.80, 0.80, i as f32 / 8.0) * w;
        let l = sliver(vec2(x * 1.25, 0.0), vec2(x, h * rng.range(0.72, 1.0)), w * 0.20, 0.03, rng);
        d.lay(&l, 0.03 + 0.012 * (i % 3) as f32, t.wood[(i + 1) % 3].of(Stuff::Bark).tilt(x, 0.0));
    }
    rings(&mut d, t, 0.0, h * 0.90, w * 0.80, h * 0.20, 0.07);
    let top = [vec2(-w * 0.8, h * 0.86), vec2(-w * 0.2, h * 0.80), vec2(w * 0.2, h * 0.80)];
    if t.winter {
        cover(&mut d, &[vec2(-w * 0.9, h * 0.98), vec2(0.0, h * 1.05), vec2(w * 0.9, h * 0.98)], 0.20, 0.13, t.snow, rng);
    } else {
        cover(&mut d, &top, 0.16, 0.13, t.moss, rng);
        d.on(lay(w * 0.9, 0.0).z(0.12), |d| toadstools(d, t, 2, 0.34, rng));
    }
    Item::new(d, w * 1.5).gap(1.6).often(0.7)
}

/// The skull of a stag on a stake, a warning to everybody who comes this way.
pub fn warning(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012);
    let l = strip(&[vec2(0.03, -0.15), vec2(-0.02, h * 0.5), vec2(0.0, h * 1.02)], 0.10, 0.07);
    d.lay(&l, 0.0, sunk(t.wood[1], 0.3).of(Stuff::Bark));
    d.on(lay(-0.02, h * 0.80).z(0.03), |d| rag(d, 0.26, h * 0.42, 0.0, t.cloth, rng));
    for y in [0.72, 0.77, 0.82] {
        d.lay(&poly(&[(-0.075, h * y), (0.075, h * y + 0.02), (0.075, h * y + 0.05), (-0.075, h * y + 0.03)]), 0.06, t.rope);
    }
    d.on(lay(0.0, h * 0.86).turn(0.10 * rng.signed()).size(0.80).z(0.09), |d| stag(d, t, rng));
    if t.winter {
        cover(&mut d, &[vec2(-0.10, h * 0.86 + 0.43), vec2(0.0, h * 0.86 + 0.45), vec2(0.10, h * 0.86 + 0.43)], 0.09, 0.14, t.snow, rng);
    }
    Item::new(d, 0.5).gap(3.0).often(0.5)
}

/// A pine that a lifetime of wind has bent over.
pub fn bent_pine(t: &Tray, h: f32, rich: bool, rng: &mut Rng) -> Item {
    let mut d = Desk::new(if rich { 0.016 } else { 0.022 }).sway(h * 0.2, h);
    let way = [vec2(-h * 0.10, -0.15), vec2(-h * 0.06, h * 0.26), vec2(h * 0.05, h * 0.52), vec2(h * 0.26, h * 0.74), vec2(h * 0.56, h * 0.88)];
    let line = thorny(&curve(&way, if rich { 2 } else { 1 }), h * 0.075, h * 0.020, if rich { h * 0.03 } else { 0.0 }, rng);
    d.lay(&line, 0.05, sunk(t.wood[1], 0.25).of(Stuff::Bark));
    if rich {
        claws(&mut d, t, h * 0.040, h * 0.12, 0.08, rng);
    }
    let arms = [(way[2], 0.42, 0.30), (way[3], 0.50, 0.36), (way[4], 0.44, 0.10), (way[1], 0.22, 0.30)];
    for (i, (from, long, up)) in arms.into_iter().enumerate().take(if rich { 4 } else { 3 }) {
        let to = from + vec2(h * long * rng.range(0.85, 1.1), h * 0.10 * up);
        d.lay(&strip(&[from, from + (to - from) * 0.5 + vec2(0.0, h * 0.02), to], h * 0.022, h * 0.008), 0.03, t.wood[2].of(Stuff::Bark));
        // Needles stream away from the wind like flags.
        for (k, size) in [1.0f32, 0.72, 0.46].into_iter().enumerate().take(if rich { 3 } else { 2 }) {
            let (w, deep) = (h * long * 1.15 * size, h * 0.105 * size);
            let base = poly(&[(-w * 0.46, -deep * 0.1), (-w * 0.1, -deep * 0.5), (w * 0.34, -deep * 0.55), (w * 0.62, -deep * 0.05), (w * 0.30, deep * 0.45), (-w * 0.12, deep * 0.8), (-w * 0.40, deep * 0.4)]);
            let l = if rich { teeth(&base, h * 0.034, h * 0.034, h * 0.05, rng) } else { teeth(&base, h * 0.12, h * 0.05, h * 0.05, rng) };
            let at = from + (to - from) * 0.62 + vec2(-w * 0.05, h * (0.03 + 0.022 * k as f32));
            d.on(lay(at.x, at.y).turn(0.10 * up).z(0.09 + 0.05 * i as f32 + 0.025 * k as f32), |d| {
                d.lay(&l, 0.0, if k == 2 && t.winter { t.snow.of(Stuff::Rough) } else if k == 0 { t.needle[0] } else { t.needle[1].shade(0.08 * (k as f32 - 1.0)) });
            });
        }
    }
    Item::new(d, h * 0.42).gap(1.6).bend(0.30)
}

/// A willow that lets its branches hang into the water.
pub fn willow(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.015).sway(0.0, h);
    let way = [vec2(0.0, -0.2), vec2(-h * 0.05, h * 0.20), vec2(h * 0.03, h * 0.42), vec2(h * 0.01, h * 0.60), vec2(h * 0.03, h * 0.86)];
    // The crown sits on limbs that fork behind the curtains.
    for (from, x, y) in [(0.42f32, -0.25f32, 0.82f32), (0.46, 0.23, 0.80)] {
        let (a, b) = (vec2(h * 0.02, h * from), vec2(h * x, h * y));
        let l = thorny(&[a, a + (b - a) * 0.5 + vec2(h * x * 0.22, -h * 0.02), b], h * 0.088, h * 0.026, 0.0, rng);
        d.lay(&l, 0.085, sunk(t.wood[1], 0.2).shade(-0.08).of(Stuff::Bark));
    }
    let line = thorny(&way, h * 0.16, h * 0.020, 0.0, rng);
    d.lay(&line, 0.10, sunk(t.wood[1], 0.3).of(Stuff::Bark));
    for i in 0..7 {
        let x = h * 0.055 * (i as f32 / 3.0 - 1.0);
        let l = sliver(vec2(x * 1.2, h * rng.range(0.0, 0.08)), vec2(x * 0.7, h * rng.range(0.40, 0.66)), h * 0.028, h * 0.02, rng);
        d.lay(&l, 0.13 + 0.012 * (i % 3) as f32, t.wood[if i % 2 == 0 { 0 } else { 2 }].of(Stuff::Bark));
    }
    claws(&mut d, t, h * 0.07, h * 0.14, 0.18, rng);
    // Curtains of long leaves, one in front of the other.
    let tint = if t.winter { [t.wood[2], t.wood[1], t.wood[0]] } else { [t.leaf[0].shade(-0.22), t.leaf[0].shade(0.04), t.leaf[1]] };
    for (i, (x, w, top, long)) in [(0.0f32, 0.92f32, 0.90f32, 0.74f32), (-0.27, 0.46, 0.83, 0.74), (0.28, 0.46, 0.80, 0.74), (0.02, 0.66, 0.95, 0.56), (-0.16, 0.46, 0.93, 0.44), (0.20, 0.42, 0.89, 0.42), (0.0, 0.34, 0.99, 0.30)].into_iter().enumerate() {
        let (x, w, top, long) = (x * h, w * h, top * h, long * h);
        let n = (w / (h * 0.026)) as usize;
        let mut line: Line = [(0.5, -0.30), (0.45, -0.14), (0.34, -0.03), (0.20, 0.035), (0.08, 0.030), (-0.06, 0.075), (-0.22, 0.030), (-0.35, -0.02), (-0.46, -0.13), (-0.5, -0.30)].iter().map(|(a, b)| vec2(x + a * w, top + b * h * 0.42)).collect();
        let salt = rng.range(0.0, 99.0);
        for j in 0..n {
            let f = (j as f32 + 0.5) / n as f32;
            let px = x + (f - 0.5) * w;
            // Strands hang in locks: some are long, some let the light through.
            let lock = 0.62 + 0.34 * noise1(salt + j as f32 * 0.42);
            let deep = long * (1.0 - (2.0 * f - 1.0).abs().powi(3) * 0.42) * lock * rng.range(0.82, 1.12);
            let step = w / n as f32;
            line.push(vec2(px - step * 0.16, top - deep * 0.60));
            line.push(vec2(px + step * 0.20 * rng.signed(), (top - deep).max(0.10)));
            line.push(vec2(px + step * 0.44, top - deep * rng.range(0.36, 0.58)));
        }
        let z = [-0.10, 0.03, 0.07, 0.24, 0.30, 0.34, 0.40][i];
        d.lay(&line, z, sunk(tint[[0, 1, 0, 1, 2, 1, 2][i]], 0.34).tilt([-0.1, -0.3, 0.3, 0.0, -0.3, 0.3, -0.1][i], 0.1));
    }
    if t.winter {
        cover(&mut d, &[vec2(-h * 0.42, h * 0.80), vec2(-h * 0.2, h * 0.93), vec2(0.05, h * 0.99), vec2(h * 0.24, h * 0.92), vec2(h * 0.44, h * 0.78)], h * 0.09, 0.38, t.snow, rng);
    }
    Item::new(d, h * 0.44).gap(1.0).bend(0.30)
}

/// What hangs down into the picture from above.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hanging {
    /// Bare and full of thorns, with beards of lichen.
    Thorns,
    /// Heavy boughs of a spruce.
    Needles,
    /// Leaves in pads.
    Leaves,
    /// A frozen branch with a row of icicles.
    Ice,
    /// Roots that come out of the rock.
    Roots,
}

/// A branch from above: its lowest tip is about 1.5 m below y = 0, its beginning is out of the picture.
pub fn hanging(t: &Tray, kind: Hanging, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014);
    let wood = [t.dark.shade(0.10), t.dark.shade(0.03), t.dark];
    let g = Growth { wild: 0.38, fork: 0.72, lift: -0.10, thorn: if matches!(kind, Hanging::Thorns | Hanging::Roots) { 0.15 } else { 0.0 } };
    let s = if rng.chance(0.5) { 1.0f32 } else { -1.0 };
    let mut all = Vec::new();
    if kind == Hanging::Roots {
        for i in 0..5 {
            let x = lerp(-1.1, 1.1, i as f32 / 4.0);
            // They come from far above the picture.
            let top = vec2(x + 0.5 * rng.signed(), 7.0);
            let mid = vec2(x, 2.8);
            let bend = |f: f32, rng: &mut Rng| top + (mid - top) * f + vec2(0.16 * rng.signed(), 0.0);
            let way = [top, bend(0.3, rng), bend(0.65, rng), mid - vec2(0.0, 0.05)];
            d.lay(&strip(&way, 0.20, 0.13), 0.10, wood[1].of(Stuff::Bark));
            grow(&mut all, mid, -FRAC_PI_2 + 0.2 * rng.signed(), rng.range(1.7, 3.0), 0.14, usize::from(i != 2), 1, &g, rng);
        }
    } else {
        let more = if kind == Hanging::Thorns { 3 } else { 2 };
        let from = vec2(-s * 1.5, 2.9);
        // The tree it belongs to stands outside the picture.
        let way = [vec2(-s * 4.4, 7.4), vec2(-s * 3.5, 6.1), vec2(-s * 2.4, 4.3), from + vec2(s * 0.06, -0.07)];
        d.lay(&strip(&way, 0.32, 0.19), 0.10, wood[1].of(Stuff::Bark));
        grow(&mut all, from, if s > 0.0 { -0.85 } else { PI + 0.85 }, 2.6, 0.20, more, 0, &g, rng);
        // Most of the thinnest twigs broke off long ago.
        let mut n = 0;
        all.retain(|l| {
            n += usize::from(l.level == 3);
            l.level < 3 || n % 4 == 0
        });
    }
    limbs(&mut d, &all, 0.12, &g, &wood, None, rng);
    match kind {
        Hanging::Thorns => {
            // Beards of lichen.
            for l in all.iter().filter(|l| l.level == 1) {
                let (p, long) = (l.way[2], rng.range(0.45, 0.85));
                fringe(&mut d, p - vec2(0.14, 0.0), p + vec2(0.14, 0.0), long, 0.16, t.moss.shade(-0.38), rng);
            }
        }
        Hanging::Needles => {
            for (i, l) in all.iter().enumerate() {
                for (j, p) in [l.way[4], l.way[2]].into_iter().enumerate().take(if l.level < 2 { 2 } else { 1 }) {
                    let long = rng.range(0.75, 1.15) / (1.0 + 0.22 * l.level as f32);
                    let line = bough(long, 0.24, long * 0.55, 4, rng);
                    d.on(lay(p.x, p.y).wide(if (i + j) % 2 == 0 { 1.0 } else { -1.0 }, 1.0).z(0.15 + 0.02 * ((i + j) % 4) as f32), |d| {
                        d.lay(&line, 0.0, if (i + j) % 3 == 0 { t.dark.shade(0.12) } else { t.dark.shade(0.04) });
                    });
                }
            }
        }
        Hanging::Leaves => {
            // Long leaves to the left and to the right in turn, all of them hang down.
            let papers = [t.dark.shade(0.06), t.dark, t.leaf[0].shade(-0.36)];
            for (i, l) in all.iter().enumerate().filter(|(_, l)| l.level > 0) {
                for (j, p) in l.way.iter().enumerate().skip(1) {
                    let s = if (i + j) % 2 == 0 { 1.0 } else { -1.0 };
                    d.on(lay(p.x, p.y).turn(-FRAC_PI_2 + s * rng.range(0.10, 0.85)).size(rng.range(0.55, 0.90)).z(0.15 + 0.03 * ((i + j) % 4) as f32), |d| {
                        d.lay(&poly(&[(0.0, 0.0), (0.22, -0.13), (0.55, -0.16), (1.0, 0.0), (0.60, 0.15), (0.26, 0.12)]), 0.0, papers[(i + 2 * j) % 3]);
                    });
                }
            }
        }
        Hanging::Ice => {
            for l in all.iter().filter(|l| l.level < 2) {
                let mut top = [l.way[1], l.way[2], l.way[3]];
                if top[0].x > top[2].x {
                    top.reverse();
                }
                cover(&mut d, &top.map(|p| p + vec2(0.0, l.wide * 0.3)), 0.16, 0.18, t.snow, rng);
                if l.level == 0 || top[2].x - top[0].x > 0.5 {
                    icicles(&mut d, &top, 0.90, 0.15, t, rng);
                }
            }
        }
        Hanging::Roots => {}
    }
    Item::new(d, 1.4).gap(7.0).bend(0.0)
}
