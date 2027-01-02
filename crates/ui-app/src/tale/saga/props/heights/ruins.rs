//! What is left of a kingdom on the way up: arches inside arches, columns, knights of stone, banners,
//! and fire that somebody still looks after.

use std::f32::consts::PI;
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::cave::rubble;
use super::shapes::*;
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Desk, Lay, Line, Paint, Stuff, curve, disc, inset, lay, poly, slab, strip};
use crate::tale::saga::props::{Item, Kit};

pub fn kit(season: Season, hues: &Hues, rng: &mut Rng) -> Kit {
    let k = Inks::new(hues);
    // Snow or moss lies on everything that is flat.
    let top = if season == Season::Winter { k.snow } else { k.moss };
    let fire = hues[Hue::Fire].map(|v| v * 2.4);
    let mut kit = Kit::default();
    kit.wall[1] = (0..3).map(|i| Arc::new(arcade(&k, top, i, rng))).collect();
    kit.near = vec![
        vault(&k, top, false, rng).often(1.2),
        vault(&k, top, true, rng).often(0.8),
        colonnade(&k, top, rng).often(1.1),
        stairs(&k, top, rng).often(0.8),
        guard(&k, top, rng).often(0.9),
        guard(&k, top, rng).often(0.5),
        standard(&k, rng).often(0.9),
        beacon(&k, top, rng).lamp(0.0, 2.9, 6.5, fire).often(0.9).gap(2.5),
        rose(&k, top, rng).often(0.7),
    ]
    .into_iter()
    .map(Arc::new)
    .collect();
    kit.side = vec![drum(&k, top, rng).gap(2.5), fallen(&k, top, rng).gap(3.0), helm(&k, top, rng).gap(4.0), swords(&k, rng).gap(4.0), bowl(&k, rng).gap(5.0).often(0.6)].into_iter().map(Arc::new).collect();
    kit.hill = (0..4).map(|i| Arc::new(far(&k, top, i, rng))).collect();
    kit.front = (0..3).map(|i| Arc::new(balusters(&k, i, rng).gap(5.0))).collect();
    kit.above = vec![Arc::new(censer(&k, rng).gap(9.0)), Arc::new(torn_flag(&k, rng).gap(9.0)), Arc::new(chains(&k, rng).gap(8.0))];
    kit
}

/// Snow or moss along an upper edge that runs from the left to the right; it hangs over in tongues.
pub fn drift(d: &mut Desk, l: &[Vec2], deep: f32, z: f32, paint: Paint, rng: &mut Rng) {
    let mut out: Line = l.iter().map(|p| *p + vec2(0.0, deep * rng.range(0.22, 0.45))).collect();
    let low = cracked(l, deep * 0.9, deep * 0.4, rng);
    out.extend(low.iter().rev().enumerate().map(|(i, p)| *p - vec2(0.0, deep * if i % 2 == 0 { rng.range(0.1, 0.35) } else { rng.range(0.5, 1.0) })));
    d.lay(&out, z, paint);
}

/// The way of a stone arch in steps of one stone each, from the right foot to the left one.
fn stones(w: f32, spring: f32, rise: f32, sharp: bool) -> Line {
    let feet = (spring / 0.40).round().max(1.0) as usize;
    let l = arch(w, spring, rise, 14, sharp);
    let mut out: Line = (0..feet).map(|i| vec2(w * 0.5, spring * i as f32 / feet as f32)).collect();
    out.extend(&l[1..l.len() - 1]);
    out.extend((0..feet).rev().map(|i| vec2(-w * 0.5, spring * i as f32 / feet as f32)));
    out
}

/// A ring of stones from the place `a` to `b` on its way: 0 is the right foot, 1 the left one.
#[allow(clippy::too_many_arguments)]
fn ring(d: &mut Desk, w: f32, spring: f32, rise: f32, thick: f32, part: [f32; 2], z: f32, paint: Paint, rng: &mut Rng) {
    let (outer, inner) = (stones(w, spring, rise, true), stones(w - thick * 2.0, spring, rise - thick * 1.15, true));
    let last = outer.len() - 1;
    let (i, j) = ((part[0] * last as f32) as usize, (part[1] * last as f32).ceil() as usize);
    if j <= i + 1 || j > last {
        return;
    }
    let mut l: Line = outer[i..=j].to_vec();
    // Where it broke off the stones stick out unevenly.
    if j < last {
        l.push(outer[j] + (inner[j] - outer[j]) * 0.35 + (outer[j] - outer[j - 1]) * rng.range(0.2, 0.7));
        l.push(outer[j] + (inner[j] - outer[j]) * 0.60 - (outer[j] - outer[j - 1]) * rng.range(0.0, 0.4));
    }
    l.extend(inner[i..=j].iter().rev());
    if i > 0 {
        l.push(outer[i] + (inner[i] - outer[i]) * 0.55 + (outer[i] - outer[i + 1]) * rng.range(0.2, 0.7));
    }
    d.lay(&l, z, paint.shade(-0.22));
    let gap = d.edge * 0.9;
    for n in i..j {
        if rng.chance(0.10) {
            continue;
        }
        let quad = [inner[n], outer[n], outer[n + 1], inner[n + 1]];
        let mid = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25;
        let c = quad.map(|p| p + (mid - p).normalized() * gap);
        block(d, c, z + d.thick * 1.1, paint, rng);
    }
}

/// Arches that stand one inside the other, as in the gate of an old city; some are broken.
fn vault(k: &Inks, top: Paint, ruined: bool, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.022);
    let (w, spring, rise) = (rng.range(4.4, 5.0), rng.range(2.4, 3.0), rng.range(2.6, 3.1));
    footing(&mut d, w + 0.4, k.rock.shade(-0.30), rng);
    let n = 4;
    for i in (0..n).rev() {
        let f = i as f32;
        let way = match (ruined, i) {
            (true, 0) => [0.62, 1.0],
            (true, 1) => [0.40, 1.0],
            (false, 0) => [0.0, 0.47],
            _ => [0.0, 1.0],
        };
        let z = 0.17 * (n - 1 - i) as f32;
        let paint = k.rock.shade([0.06, -0.10, -0.26, -0.42][i]);
        ring(&mut d, w - 0.84 * f, spring - 0.10 * f, rise - 0.40 * f, 0.46, way, z, paint, rng);
        if ruined && i < 2 {
            // The stump of the other side.
            ring(&mut d, w - 0.84 * f, spring - 0.10 * f, rise - 0.40 * f, 0.46, [0.0, 0.16 + 0.06 * f], z, paint, rng);
        }
    }
    // The keystone carries a skull with horns.
    let y = spring + rise;
    if !ruined {
        d.on(lay(0.0, y - 0.95).z(0.44), |d| {
            for s in [-1.0, 1.0] {
                horn(d, &[vec2(s * 0.13, 0.42), vec2(s * 0.48, 0.50), vec2(s * 0.62, 0.92)], 0.15, -0.03, k.bone.shade(-0.3));
            }
            skull(d, lay(0.0, 0.0).size(0.62), k.bone.shade(-0.12), k.black);
        });
    }
    let l: Line = (0..5).map(|i| {
        let x = lerp(-w * 0.34, if ruined { -w * 0.05 } else { w * 0.10 }, i as f32 / 4.0);
        let u = (x.abs() / (w * 0.5) + 1.0) * 0.5;
        vec2(x, spring + rise * ((1.0 - u * u) / 0.75).max(0.0).sqrt() - if ruined { 0.0 } else { 0.38 })
    }).collect();
    drift(&mut d, &l, 0.26, 0.60, top, rng);
    for s in [-1.0, 1.0] {
        d.on(lay(s * (w * 0.5 - 0.30), -0.5).z(0.62), |d| ledge(d, 1.05, 0.85, 0.0, k.rock.shade(0.02), rng));
    }
    rubble(&mut d, w * 0.9, 0.22, 6, 0.66, k.dark, rng);
    Item::new(d, w * 0.54).gap(1.2)
}

/// A shaft with grooves; a broken one ends in splinters.
fn shaft(d: &mut Desk, k: &Inks, place: Lay, w: f32, h: f32, whole: bool, rng: &mut Rng) {
    d.on(place, |d| {
        let (a, z) = (w * 0.5, d.thick);
        let mut l = poly(&[(-a, 0.0), (a, 0.0), (a * 0.88, h)]);
        if !whole {
            l.extend(fangs(vec2(a * 0.88, h), vec2(-a * 0.88, h - w * rng.range(0.1, 0.6)), 3, w * 0.8, rng).into_iter().skip(1));
        } else {
            l.push(vec2(-a * 0.88, h));
        }
        d.lay(&l, 0.0, k.rock.shade(-0.02));
        let inner = inset(&l, d.edge);
        for (x, wide, shade) in [(-0.66f32, 0.30, 0.13), (-0.14, 0.26, 0.02), (0.30, 0.22, -0.20), (0.66, 0.26, -0.32)] {
            let groove = part(&part(&inner, vec2(a * x, 0.0), vec2(1.0, 0.0)), vec2(a * (x + wide), 0.0), vec2(-1.0, 0.0));
            d.lay(&groove, z, k.rock.shade(shade).tilt(x * 0.8, 0.0));
        }
        for i in 0..((h / 1.1) as usize) {
            let y = 1.0 + 1.1 * i as f32 + 0.1 * rng.signed();
            if y < h - 0.3 {
                d.lay(&poly(&[(-a * 0.99, y), (a * 0.99, y - 0.02), (a * 0.98, y + 0.03), (-a * 0.98, y + 0.05)]), z * 2.0, k.dark.shade(-0.25));
            }
        }
        for (y, s) in [(-0.10, 1.55), (0.14, 1.28)] {
            d.lay(&poly(&[(-a * s, y), (a * s, y), (a * s * 0.94, y + 0.24), (-a * s * 0.94, y + 0.24)]), z * 3.0, k.rock.shade(if s > 1.4 { -0.10 } else { 0.08 }));
        }
        if whole {
            // A capital with thorns instead of leaves.
            d.lay(&poly(&[(-a * 0.92, h - 0.34), (a * 0.92, h - 0.34), (a * 1.5, h + 0.02), (-a * 1.5, h + 0.02)]), z * 3.0, k.rock.shade(-0.12));
            for x in [-0.9, -0.3, 0.3, 0.9] {
                d.lay(&poly(&[(a * (x - 0.26), h - 0.36), (a * (x + 0.26), h - 0.36), (a * (x * 1.5 + 0.1), h + 0.0), (a * x * 1.62, h - 0.08)]), z * 4.0, k.rock.shade(0.12 - 0.12 * x));
            }
            d.lay(&poly(&[(-a * 1.62, h), (a * 1.62, h), (a * 1.62, h + 0.16), (-a * 1.62, h + 0.16)]), z * 5.0, k.rock.shade(0.10));
        }
    });
}

fn colonnade(k: &Inks, top: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.02);
    let h = rng.range(3.7, 4.4);
    footing(&mut d, 4.8, k.rock.shade(-0.30), rng);
    shaft(&mut d, k, lay(-1.55, 0.0), 0.62, h, true, rng);
    shaft(&mut d, k, lay(0.15, 0.0).z(0.03), 0.62, h, true, rng);
    let low = h * rng.range(0.40, 0.65);
    shaft(&mut d, k, lay(1.85, 0.0).z(0.05), 0.62, low, false, rng);
    // The lintel ends in the air.
    let l = broken(&poly(&[(-2.25, h + 0.16), (0.70, h + 0.16), (1.12, h + 0.42), (0.78, h + 0.80), (-2.25, h + 0.80)]), 0.8, 0.05, rng);
    d.lay(&l, 0.10, k.rock.shade(-0.18));
    let z = 0.10 + d.thick;
    blocks(&mut d, &l, 0.29, z, k.rock.shade(0.02), 0.94, rng);
    for i in 0..4 {
        let x = -1.95 + 0.72 * i as f32;
        d.lay(&poly(&[(x - 0.10, h + 0.80), (x + 0.10, h + 0.80), (x + 0.05, h + 1.05), (x, h + 1.32), (x - 0.05, h + 1.05)]), 0.08, k.rock.shade(-0.06 * (i % 2) as f32));
    }
    drift(&mut d, &poly(&[(-2.28, h + 0.80), (-1.4, h + 0.82), (-0.4, h + 0.79), (0.6, h + 0.82)]), 0.20, 0.20, top, rng);
    let stem = |s: f32, long: f32, rng: &mut Rng| -> Line { (0..=5).map(|j| vec2(s + 0.10 * rng.signed(), h + 0.75 - long * j as f32 / 5.0)).collect() };
    for (x, long) in [(-0.9, 1.5), (-0.62, 0.9), (0.55, 1.1)] {
        d.lay(&strip(&stem(x, long, rng), 0.07, 0.015), 0.24, k.moss.shade(-0.3));
    }
    rubble(&mut d, 4.4, 0.26, 7, 0.16, k.dark, rng);
    Item::new(d, 2.45).gap(1.4)
}

/// Stairs that lead nowhere, with the frame of a door at their end.
fn stairs(k: &Inks, top: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.02);
    let n = 8;
    let (sx, sy) = (0.46, 0.34);
    let mut l = vec![vec2(-2.2, -1.8), vec2(2.35, -1.8)];
    l.extend(cracked(&[vec2(2.35, -1.8), vec2(2.15, 0.9), vec2(2.42, 2.0), vec2(2.1, n as f32 * sy)], 0.4, 0.10, rng).into_iter().skip(1));
    for i in (0..n).rev() {
        l.push(vec2(-2.0 + sx * i as f32, sy * (i + 1) as f32));
        l.push(vec2(-2.0 + sx * i as f32, sy * i as f32));
    }
    // The arch under the steps.
    let hole: Line = arch(1.5, 0.35, 0.95, 10, true).iter().map(|p| *p + vec2(1.05, -0.4)).collect();
    d.lay(&arch(1.9, 0.6, 1.0, 10, true).iter().map(|p| *p + vec2(1.05, -0.4)).collect::<Line>(), -0.06, k.black.shade(-0.1));
    d.lay_open(&l, &[hole], 0.0, k.rock.shade(-0.22));
    let thick = d.thick;
    let body: Line = l.iter().map(|p| vec2(p.x, p.y - 0.10)).collect();
    for r in 0..8 {
        for i in 0..11 {
            let (x, y) = (-2.0 + 0.42 * i as f32 + 0.2 * (r % 2) as f32, -0.1 + 0.33 * r as f32);
            let c = [vec2(x + 0.02, y + 0.02), vec2(x + 0.40, y + 0.02), vec2(x + 0.40, y + 0.31), vec2(x + 0.02, y + 0.31)];
            let free = c.iter().all(|p| holds(&body, *p) && !(p.x > 0.18 && p.x < 1.92 && p.y < 0.95));
            if free && rng.chance(0.8) {
                block(&mut d, c, thick * 1.1, k.rock.shade(-0.06), rng);
            }
        }
    }
    for i in 0..n {
        let (x, y) = (-2.0 + sx * i as f32, sy * (i + 1) as f32);
        d.lay(&poly(&[(x - 0.07, y - 0.10), (x + sx + 0.03, y - 0.10), (x + sx + 0.03, y + 0.02), (x - 0.07, y + 0.02)]), d.thick * 3.0, k.rock.shade(if i % 2 == 0 { 0.14 } else { 0.05 }).tilt(0.0, 0.5));
        if i % 3 != 1 {
            drift(&mut d, &poly(&[(x - 0.02, y + 0.02), (x + sx * 0.5, y + 0.03), (x + sx - 0.04, y + 0.02)]), 0.09, thick * 4.2, top, rng);
        }
    }
    let y = n as f32 * sy;
    d.on(lay(1.55, y - 0.02).z(-0.03), |d| {
        ring(d, 1.35, 1.25, 0.95, 0.24, [0.0, if rng.chance(0.5) { 1.0 } else { 0.72 }], 0.0, k.rock.shade(-0.04), rng);
    });
    Item::new(d, 2.4).gap(1.5)
}

/// A knight of stone who leans on his sword, one unit high.
pub fn knight(d: &mut Desk, place: Lay, stone: Paint, steel: Paint, slit: Paint) {
    d.on(place, |d| {
        let z = d.thick;
        for s in [-1.0, 1.0] {
            d.lay(&poly(&[(s * 0.05, 0.905), (s * 0.16, 0.915), (s * 0.225, 1.00), (s * 0.18, 1.11), (s * 0.165, 1.01), (s * 0.12, 0.96), (s * 0.05, 0.96)]), 0.0, stone.shade(-0.18));
        }
        d.lay(&poly(&[(-0.26, 0.0), (0.26, 0.0), (0.22, 0.30), (0.17, 0.60), (0.20, 0.74), (0.09, 0.81), (-0.09, 0.81), (-0.20, 0.74), (-0.17, 0.60), (-0.22, 0.30)]), 0.0, stone.shade(-0.22));
        // The cloak falls in sharp folds.
        for (i, (a, b)) in [(-0.25, -0.17), (-0.15, -0.06), (0.05, 0.13), (0.16, 0.25)].into_iter().enumerate() {
            d.lay(&poly(&[(a, 0.0), (b, 0.0), ((a + b) * 0.32, 0.52)]), z, stone.shade([0.10, -0.04, -0.12, -0.30][i]).tilt([-0.5, -0.2, 0.2, 0.5][i], 0.0));
        }
        d.lay(&poly(&[(-0.12, 0.50), (0.0, 0.44), (0.12, 0.50), (0.16, 0.74), (0.0, 0.79), (-0.16, 0.74)]), z * 2.0, stone.shade(0.06).tilt(-0.3, 0.2));
        d.lay(&poly(&[(0.01, 0.455), (0.115, 0.505), (0.15, 0.735), (0.01, 0.775)]), z * 3.0, stone.shade(-0.24).tilt(0.5, 0.0));
        sword(d, lay(0.0, -0.01).z(z * 4.0), 0.60, steel, stone.shade(0.12));
        for s in [-1.0f32, 1.0] {
            let k = if s > 0.0 { -0.20 } else { 0.10 };
            d.lay(&poly(&[(s * 0.25, 0.70), (s * 0.26, 0.58), (s * 0.055, 0.50), (s * 0.02, 0.555), (s * 0.15, 0.61), (s * 0.15, 0.70)]), z * 7.0, stone.shade(k - 0.05));
            d.lay(&poly(&[(s * 0.08, 0.79), (s * 0.19, 0.83), (s * 0.34, 0.81), (s * 0.27, 0.72), (s * 0.29, 0.63), (s * 0.14, 0.67)]), z * 8.0, stone.shade(k + 0.06).tilt(s * 0.4, 0.2));
        }
        let helm = poly(&[(-0.072, 0.765), (0.0, 0.735), (0.072, 0.765), (0.085, 0.90), (0.05, 0.98), (0.0, 1.03), (-0.05, 0.98), (-0.085, 0.90)]);
        d.lay(&helm, z * 9.0, stone.shade(0.14).tilt(-0.3, 0.2));
        d.lay(&part(&inset(&helm, d.edge), vec2(0.004, 0.0), vec2(1.0, 0.0)), z * 10.0, stone.shade(-0.18).tilt(0.5, 0.1));
        d.lay(&poly(&[(-0.062, 0.895), (0.0, 0.875), (0.062, 0.895), (0.058, 0.912), (0.0, 0.900), (-0.058, 0.912)]), z * 11.0, slit);
        d.lay(&poly(&[(-0.007, 0.775), (0.007, 0.775), (0.007, 0.86), (-0.007, 0.86)]), z * 11.0, slit);
    });
}

fn guard(k: &Inks, top: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let h = rng.range(3.2, 3.7);
    footing(&mut d, 2.8, k.rock.shade(-0.30), rng);
    d.on(lay(0.0, -0.6), |d| ledge(d, 2.3, 1.05, 0.0, k.rock.shade(-0.16), rng));
    d.on(lay(0.0, 0.35).z(0.10), |d| ledge(d, 1.85, 0.42, 0.0, k.rock.shade(0.04), rng));
    let awake = if rng.chance(0.4) { k.ember.glow(1.0) } else { k.black };
    knight(&mut d, lay(0.0, 0.76).size(h).z(0.16), k.rock, k.dark.shade(0.12), awake);
    drift(&mut d, &poly(&[(-0.95, 0.77), (-0.4, 0.78), (0.3, 0.76), (0.95, 0.77)]), 0.13, 0.34, top, rng);
    for s in [-1.0, 1.0] {
        let (x, y) = (s * 0.26 * h, 0.76 + 0.815 * h);
        drift(&mut d, &poly(&[(x - 0.20, y - 0.03), (x, y + 0.03), (x + 0.18, y - 0.03)]), 0.10, 0.45, top, rng);
    }
    // Time has cracked him.
    vein(&mut d, vec2(0.35, 2.4), vec2(-0.15, 1.3), 0.022, 0.46, k.black, k.black.shade(-0.3), rng);
    rubble(&mut d, 2.8, 0.2, 5, 0.20, k.dark, rng);
    Item::new(d, 1.35).gap(1.6)
}

/// A banner between two poles: whose sign it was nobody knows any more.
fn standard(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.016);
    let h = rng.range(4.2, 5.0);
    footing(&mut d, 2.0, k.rock.shade(-0.30), rng);
    beam(&mut d, vec2(-0.05, -0.6), vec2(0.0, h), 0.15, 0.0, k.wood, rng);
    beam(&mut d, vec2(-1.0, h - 0.42), vec2(1.0, h - 0.36), 0.12, 0.05, k.wood.shade(0.05), rng);
    for s in [-1.0, 1.0] {
        d.lay(&poly(&[(s * 0.95, h - 0.50), (s * 1.12, h - 0.44), (s * 1.34, h - 0.36), (s * 1.10, h - 0.28), (s * 0.95, h - 0.28)]), 0.07, k.iron);
        d.lay(&strip(&[vec2(s * 0.92, h - 0.40), vec2(0.0, h - 0.02)], 0.03, 0.03), 0.03, k.wood.shade(0.3));
    }
    sword(&mut d, lay(0.0, h + 0.62).turn(PI).z(0.06), 0.95, k.steel, k.iron);
    d.sway = Some((h * 0.1, h * 1.1));
    banner(&mut d, lay(0.0, h - 0.42).z(0.10), 1.7, h * 0.62, k.cloth, Some(k.lining.shade(0.2)), rng);
    d.sway = None;
    shield(&mut d, lay(0.42, 0.42).turn(0.2).size(0.48).z(0.20), k.cloth.shade(-0.2), k.iron, rng);
    skull(&mut d, lay(-0.5, -0.03).turn(0.2).size(0.36).z(0.18), k.bone, k.black);
    rubble(&mut d, 1.8, 0.2, 5, 0.14, k.dark, rng);
    Item::new(d, 1.1).gap(1.8).bend(0.45)
}

/// Fire on a column.
fn beacon(k: &Inks, top: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    footing(&mut d, 2.1, k.rock.shade(-0.30), rng);
    shaft(&mut d, k, lay(0.0, 0.0), 0.66, 2.05, true, rng);
    dish(&mut d, k, lay(0.0, 2.2).size(1.25).z(0.14), rng);
    chain(&mut d, vec2(-0.50, 2.35), vec2(-0.62, 1.05), 0.13, 0.2, k.iron);
    chain(&mut d, vec2(0.52, 2.35), vec2(0.56, 1.35), 0.13, 0.2, k.iron);
    drift(&mut d, &poly(&[(-0.52, 0.14), (0.0, 0.15), (0.5, 0.13)]), 0.10, 0.20, top, rng);
    rubble(&mut d, 1.9, 0.24, 5, 0.16, k.dark, rng);
    Item::new(d, 0.95).fire(-0.02, 2.62, 1.0)
}

/// An iron bowl with thorns, one unit wide; what burns in it lies at y = 0.34.
fn dish(d: &mut Desk, k: &Inks, place: Lay, rng: &mut Rng) {
    d.on(place, |d| {
        let z = d.thick;
        for i in 0..5 {
            let x = -0.34 + 0.17 * i as f32;
            d.lay(&poly(&[(x - 0.09, 0.22), (x + 0.10, 0.22), (x + 0.08 * rng.signed(), 0.42 + 0.08 * rng.unit())]), -z * (1 + i % 2) as f32, if i % 2 == 0 { k.ember } else { k.black.shade(0.1) });
        }
        d.lay(&poly(&[(-0.16, 0.0), (0.16, 0.0), (0.40, 0.14), (0.52, 0.34), (-0.52, 0.34), (-0.40, 0.14)]), z, k.iron.shade(-0.05));
        d.lay(&poly(&[(0.05, 0.02), (0.15, 0.02), (0.38, 0.14), (0.48, 0.32), (0.16, 0.32)]), z * 2.0, k.iron.shade(-0.35).tilt(0.5, -0.2));
        d.lay(&poly(&[(-0.56, 0.29), (0.56, 0.29), (0.54, 0.37), (-0.54, 0.37)]), z * 3.0, k.iron.shade(0.18));
        for x in [-0.55f32, -0.28, 0.0, 0.28, 0.55] {
            d.lay(&poly(&[(x - 0.045, 0.34), (x + 0.045, 0.34), (x * 1.18, 0.52)]), z * 4.0, k.iron.shade(0.08));
            d.lay(&poly(&[(x * 0.9 - 0.03, 0.27), (x * 0.9 + 0.03, 0.27), (x * 0.8, 0.12)]), z * 4.0, k.iron.shade(0.25));
        }
    });
}

/// The wall of a church with its round window; the light comes through its last panes.
fn rose(k: &Inks, top: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.022);
    let (r, y) = (1.02, 3.35);
    let edge = [vec2(2.0, -1.7), vec2(1.95, 1.3), vec2(1.72, 2.5), vec2(1.85, 3.9), vec2(1.15, 4.5), vec2(0.75, 5.3), vec2(0.05, 5.05), vec2(-0.5, 5.75), vec2(-1.2, 4.95), vec2(-1.7, 4.2), vec2(-1.78, 2.0), vec2(-2.0, -1.7)];
    let l = cracked(&edge, 0.5, 0.10, rng);
    let round = |r: f32| -> Line { disc(r, 20).iter().map(|p| *p + vec2(0.0, y)).collect() };
    let door: Line = arch(1.25, 1.1, 0.85, 10, true).iter().map(|p| *p + vec2(0.0, -0.5)).collect();
    d.lay_open(&l, &[round(r), door.clone()], 0.0, k.rock.shade(-0.22));
    let thick = d.thick;
    let free = |c: &[Vec2; 4]| c.iter().all(|p| holds(&l, *p) && (*p - vec2(0.0, y)).length() > r + 0.30 && !(p.x.abs() < 0.86 && p.y < 1.75));
    for row in 0..17 {
        for i in 0..9 {
            let (x, y) = (-2.0 + 0.52 * i as f32 + 0.26 * (row % 2) as f32, -0.2 + 0.34 * row as f32);
            let c = [vec2(x + 0.02, y + 0.02), vec2(x + 0.50, y + 0.02), vec2(x + 0.50, y + 0.32), vec2(x + 0.02, y + 0.32)];
            if free(&c) && rng.chance(0.72) {
                block(&mut d, c, thick * 1.1, k.rock.shade(-0.04), rng);
            }
        }
    }
    for (out, inn, z, shade) in [(1.28, 1.0, 3.0, 0.10), (1.06, 0.90, 1.5, -0.16)] {
        d.lay_open(&round(out), &[round(inn)], d.thick * z, k.rock.shade(shade));
    }
    d.on(lay(0.0, y).z(-0.02), |d| {
        for i in 0..8 {
            let (a, b) = (i as f32 / 8.0 * 2.0 * PI, (i as f32 + 1.0) / 8.0 * 2.0 * PI);
            if rng.chance(0.62) {
                let g = [k.gem, k.ember, k.fire][i % 3];
                d.lay(&[Vec2::angled(a + 0.05) * 0.32, Vec2::angled(a + 0.05) * 0.95, Vec2::angled((a + b) * 0.5) * 0.99, Vec2::angled(b - 0.05) * 0.95, Vec2::angled(b - 0.05) * 0.32], -0.03, g.glow(0.6));
            }
            d.lay(&strip(&[Vec2::angled(a) * 0.2, Vec2::angled(a) * 1.0], 0.10, 0.07), 0.02, k.rock.shade(-0.10));
        }
        let star: Line = (0..16).map(|i| Vec2::angled(i as f32 / 16.0 * 2.0 * PI) * if i % 2 == 0 { 0.40 } else { 0.22 }).collect();
        d.lay(&star, 0.05, k.rock.shade(0.10));
        d.lay(&disc(0.12, 7), 0.09, k.ember);
    });
    let outer: Line = arch(1.62, 1.12, 1.05, 10, true).iter().map(|p| *p + vec2(0.0, -0.5)).collect();
    d.lay(&between(&outer, &door), d.thick * 2.5, k.rock.shade(0.08));
    drift(&mut d, &poly(&[(-1.2, 4.98), (-0.85, 5.38), (-0.5, 5.72)]), 0.18, 0.12, top, rng);
    drift(&mut d, &poly(&[(0.75, 5.25), (1.15, 4.48), (1.8, 3.9)]), 0.16, 0.12, top, rng);
    rubble(&mut d, 1.8, 0.24, 4, 0.14, k.dark, rng);
    Item::new(d, 2.05).gap(1.4)
}

/// A row of arches further back: one could have walked in its shade.
fn arcade(k: &Inks, top: Paint, i: usize, rng: &mut Rng) -> Item {
    let half = 3.7;
    let mut d = Desk::new(0.03);
    let high = [5.6, 4.7, 5.2][i];
    let gap = [1usize, 2, 0][i];
    // The upper edge from the right to the left, with a piece missing.
    let mut edge = vec![vec2(half, -4.0)];
    for j in 0..=9 {
        let x = lerp(half, -half, j as f32 / 9.0);
        let lost = if gap > 0 && (j == 3 + gap || j == 4 + gap) { 1.4 } else { 0.0 };
        edge.push(vec2(x, high - lost + 0.35 * rng.signed()));
        if j < 9 {
            edge.push(vec2(x - 0.38, high - lost - rng.range(0.0, 0.5)));
        }
    }
    edge.push(vec2(-half, -4.0));
    let hole = |x: f32, grow: f32| -> Line { arch(2.35 + grow, 2.0, 1.55 + grow * 0.6, 10, true).iter().map(|p| *p + vec2(x, -0.6)).collect() };
    let holes = [hole(-1.8, 0.0), hole(1.8, 0.0)];
    for x in [-1.8, 1.8] {
        d.lay(&between(&hole(x, 0.5), &hole(x, -0.45)), -0.16, k.rock.shade(-0.40));
        d.lay(&between(&hole(x, 0.5), &hole(x, -0.85)), -0.32, k.rock.shade(-0.52));
    }
    d.lay_open(&edge, &holes, 0.0, k.rock.shade(-0.24));
    let thick = d.thick;
    let solid = |p: Vec2| holds(&edge, p) && !holes.iter().any(|h| holds(h, p));
    for row in 0..12 {
        for j in 0..11 {
            let (x, y) = (-half + 0.70 * j as f32 + 0.35 * (row % 2) as f32, 0.1 + 0.46 * row as f32);
            let c = [vec2(x + 0.03, y + 0.03), vec2(x + 0.67, y + 0.03), vec2(x + 0.67, y + 0.43), vec2(x + 0.03, y + 0.43)];
            if c.iter().all(|p| solid(*p)) && rng.chance(0.55) {
                block(&mut d, c, thick * 1.1, k.rock.shade(-0.12), rng);
            }
        }
    }
    for x in [-3.55, 0.0, 3.55] {
        shaft(&mut d, k, lay(x, 0.0).z(0.10), 0.52, 2.0, true, rng);
    }
    let up: Line = edge[2..edge.len() - 1].iter().rev().step_by(2).copied().collect();
    let up: Line = up.into_iter().take_while(|p| p.x < 0.0).collect();
    if up.len() > 1 {
        drift(&mut d, &up, 0.22, 0.08, top, rng);
    }
    Item::new(d, half - 0.15)
}

fn drum(k: &Inks, top: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012);
    let h = rng.range(0.55, 0.85);
    shaft(&mut d, k, lay(0.0, -0.08), 0.5, h, false, rng);
    drift(&mut d, &poly(&[(-0.38, 0.08), (0.0, 0.10), (0.38, 0.07)]), 0.08, 0.10, top, rng);
    rubble(&mut d, 1.2, 0.11, 4, 0.08, k.dark, rng);
    Item::new(d, 0.55)
}

fn fallen(k: &Inks, top: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.013);
    for (i, (x, y, a, w, h)) in [(-0.45, -0.05, 0.12, 0.66, 0.40), (0.40, -0.08, -0.18, 0.72, 0.44), (0.0, 0.30, 0.35, 0.58, 0.36)].into_iter().enumerate() {
        d.on(lay(x, y).turn(a).z(0.07 * i as f32), |d| {
            let l = broken(&slab(w, h), 0.2, 0.02, rng);
            rock(d, &l, 0.0, k.rock.shade(-0.06 * i as f32), 2, rng);
            d.lay(&poly(&[(-w * 0.34, h * 0.68), (w * 0.34, h * 0.68), (w * 0.34, h * 0.80), (-w * 0.34, h * 0.80)]), d.thick * 3.6, k.dark.shade(-0.2));
        });
    }
    drift(&mut d, &poly(&[(-0.30, 0.66), (0.0, 0.70), (0.25, 0.60)]), 0.09, 0.24, top, rng);
    Item::new(d, 0.8).sink(0.12)
}

/// The head of a statue looks out of the ground.
fn helm(k: &Inks, top: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012);
    d.on(lay(0.0, -0.16).turn(0.24 * rng.signed()), |d| {
        for s in [-1.0, 1.0] {
            horn(d, &[vec2(s * 0.24, 0.62), vec2(s * 0.50, 0.66), vec2(s * 0.62, 0.86), vec2(s * 0.56, 1.10)], 0.15, 0.0, k.rock.shade(-0.2));
        }
        let l = poly(&[(-0.34, 0.0), (0.0, -0.10), (0.34, 0.0), (0.40, 0.56), (0.24, 0.90), (0.0, 1.04), (-0.24, 0.90), (-0.40, 0.56)]);
        d.lay(&l, 0.03, k.rock.shade(0.05).tilt(-0.3, 0.2));
        d.lay(&part(&inset(&l, 0.014), vec2(0.02, 0.0), vec2(1.0, 0.0)), 0.055, k.rock.shade(-0.22).tilt(0.5, 0.0));
        d.lay(&poly(&[(-0.30, 0.56), (0.0, 0.46), (0.30, 0.56), (0.28, 0.65), (0.0, 0.58), (-0.28, 0.65)]), 0.08, k.black);
        for x in [-0.12, 0.0, 0.12] {
            d.lay(&poly(&[(x - 0.02, 0.08), (x + 0.02, 0.08), (x + 0.02, 0.36), (x - 0.02, 0.36)]), 0.08, k.black);
        }
        drift(d, &poly(&[(-0.24, 0.90), (0.0, 1.03), (0.24, 0.90)]), 0.12, 0.09, top, rng);
    });
    rubble(&mut d, 1.2, 0.12, 4, 0.10, k.dark, rng);
    Item::new(d, 0.62)
}

fn swords(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010);
    for (i, (x, a)) in [(-0.30, 0.20), (0.05, -0.06), (0.36, -0.30)].into_iter().enumerate() {
        sword(&mut d, lay(x, -0.22 - 0.05 * i as f32).turn(a + 0.08 * rng.signed()).z(0.05 * i as f32), rng.range(1.05, 1.3), k.steel.shade(-0.12), k.iron);
    }
    shield(&mut d, lay(0.05, 0.20).size(0.30).z(0.16), k.cloth, k.iron, rng);
    Item::new(d, 0.6)
}

fn bowl(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010);
    d.on(lay(0.0, -0.05), |d| ledge(d, 0.62, 0.34, 0.0, k.rock.shade(-0.1), rng));
    dish(&mut d, k, lay(0.0, 0.26).size(0.72).z(0.08), rng);
    Item::new(d, 0.42).fire(0.0, 0.50, 0.5)
}

/// Silhouettes on the hills: a tower, an arch, columns, a knight.
fn far(k: &Inks, top: Paint, i: usize, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.028);
    let stone = k.rock.shade(-0.22);
    match i {
        0 => {
            let l = poly(&[(-0.70, -CREST), (0.70, -CREST), (0.55, 2.2), (0.72, 2.3), (0.72, 2.8), (0.40, 2.75), (0.30, 3.3), (0.05, 2.9), (-0.20, 3.05), (-0.42, 2.4), (-0.70, 2.6), (-0.55, 2.0)]);
            crag(&mut d, &l, stone, rng);
            for y in [0.8, 1.6] {
                d.lay(&poly(&[(-0.10, y), (0.10, y), (0.10, y + 0.35), (0.0, y + 0.48), (-0.10, y + 0.35)]), 0.09, k.black);
            }
            Item::new(d, 0.8).gap(1.5)
        }
        1 => {
            let l = between(&arch(2.2, CREST + 1.3, 1.2, 8, true), &arch(1.5, CREST + 1.2, 0.85, 8, true));
            d.on(lay(0.0, -CREST), |d| {
                d.lay(&l, 0.0, stone);
            });
            drift(&mut d, &poly(&[(-0.6, 2.18), (0.0, 2.52), (0.6, 2.18)]), 0.16, 0.05, top, rng);
            Item::new(d, 1.2).gap(1.4)
        }
        2 => {
            for (x, h) in [(-0.8, 2.2), (0.0, 1.5), (0.8, 2.4)] {
                let h = h * rng.range(0.85, 1.1);
                d.lay(&poly(&[(x - 0.17, -CREST), (x + 0.17, -CREST), (x + 0.14, h), (x + 0.02, h - 0.2), (x - 0.13, h + 0.15)]), 0.0, stone);
                d.lay(&poly(&[(x + 0.02, -CREST), (x + 0.14, -CREST), (x + 0.12, h - 0.1), (x + 0.02, h - 0.24)]), 0.04, stone.shade(-0.3));
            }
            Item::new(d, 1.1).gap(1.2)
        }
        _ => {
            let right = [(0.70, -CREST), (0.55, 0.3), (0.40, 0.35), (0.46, 1.6), (0.60, 1.9), (0.22, 2.1), (0.20, 2.5), (0.32, 2.85), (0.08, 2.65)];
            let left = right.iter().rev().map(|p| vec2(-p.0, p.1));
            let l: Line = right.iter().map(|p| vec2(p.0, p.1)).chain([vec2(0.0, 2.72)]).chain(left).collect();
            crag(&mut d, &l, stone, rng);
            Item::new(d, 0.7).gap(2.0).often(0.7)
        }
    }
}

/// What is left of a stone railing; its foot is far below the picture.
fn balusters(k: &Inks, i: usize, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let dark = k.black.shade(0.03);
    // The wall under it broke off on one side.
    let foot = poly(&[(1.95, -3.0), (1.60, -1.35), (1.20, -1.15), (0.95, -0.58), (0.15, -0.52), (-1.70, -0.55), (-1.85, -3.0)]);
    d.lay(&broken(&foot, 0.5, 0.05, rng), 0.0, dark);
    // The posts stand close together, and the rail still lies on most of them.
    let last = [4, 6, 3][i % 3];
    for j in 0..7 {
        let h = if j <= last { 0.98 } else { rng.range(0.25, 0.70) };
        d.on(lay(-1.52 + 0.36 * j as f32, -0.62).z(-0.04), |d| {
            d.lay(&poly(&[(-0.13, -0.1), (0.13, -0.1), (0.07, 0.20), (0.15, 0.46), (0.06, h), (-0.05, h + 0.06), (-0.15, 0.46), (-0.07, 0.20)]), 0.0, dark.shade(0.06));
        });
    }
    let end = -1.30 + 0.36 * last as f32;
    d.lay(&broken(&poly(&[(-1.70, 0.30), (end, 0.32), (end + 0.24, 0.40), (end - 0.02, 0.54), (-1.70, 0.50)]), 0.4, 0.03, rng), 0.02, dark.shade(0.08));
    Item::new(d, 1.75)
}

// ============================================================================
// From above
// ============================================================================

/// A vessel with incense on chains; somebody lit it not long ago.
fn censer(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012);
    let (iron, low) = (k.black.shade(0.10), -rng.range(1.5, 2.0));
    chain(&mut d, vec2(0.0, 3.0), vec2(0.0, low + 0.85), 0.28, 0.0, iron);
    d.on(lay(0.0, low), |d| {
        for s in [-1.0, 1.0] {
            chain(d, vec2(0.0, 0.88), vec2(s * 0.30, 0.30), 0.10, 0.02, iron);
        }
        d.lay(&poly(&[(-0.26, 0.12), (0.26, 0.12), (0.22, 0.34), (-0.22, 0.34)]), 0.03, k.ember.glow(0.9));
        d.lay(&poly(&[(0.0, -0.36), (0.12, -0.12), (0.34, 0.05), (0.32, 0.16), (-0.32, 0.16), (-0.34, 0.05), (-0.12, -0.12)]), 0.06, iron);
        d.lay(&poly(&[(-0.32, 0.30), (0.32, 0.30), (0.12, 0.48), (0.0, 0.70), (-0.12, 0.48)]), 0.06, iron.shade(0.05));
        for x in [-0.20, -0.07, 0.07, 0.20] {
            d.lay(&strip(&[vec2(x, 0.12), vec2(x, 0.34)], 0.04, 0.04), 0.08, iron);
        }
    });
    Item::new(d, 0.4)
}

fn torn_flag(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014);
    let dark = k.cloth.shade(-0.55);
    d.lay(&poly(&[(-0.62, 0.4), (0.62, 0.4), (0.66, 3.2), (-0.66, 3.2)]), 0.0, dark);
    banner(&mut d, lay(0.0, 0.6).z(0.03), 1.3, rng.range(2.2, 2.9), dark.shade(0.08), None, rng);
    Item::new(d, 0.7).bend(0.3)
}

fn chains(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.011);
    for (i, x) in [-0.35f32, 0.0, 0.42].into_iter().enumerate() {
        let low = -rng.range(0.2, 2.2);
        chain(&mut d, vec2(x, 3.0), vec2(x + 0.05, low), 0.42 - 0.04 * i as f32, 0.05 * i as f32, k.black.shade(0.10));
        let way = curve(&[vec2(x + 0.05, low), vec2(x + 0.02, low - 0.16), vec2(x + 0.13, low - 0.26), vec2(x + 0.22, low - 0.14)], 3);
        d.lay(&strip(&way, 0.07, 0.02), 0.05 * i as f32 + 0.03, k.black.shade(0.14));
    }
    Item::new(d, 0.6)
}

/// A bowl of fire on a stand, 1.5 m tall.
pub fn brazier(hues: &Hues, rng: &mut Rng) -> Item {
    let k = Inks::new(hues);
    let mut d = Desk::new(0.010);
    // Three legs that end in claws.
    for (s, z) in [(-1.0f32, 0.04), (1.0, 0.04), (0.12, 0.0)] {
        let way = curve(&[vec2(s * 0.10, 1.02), vec2(s * 0.05, 0.62), vec2(s * 0.24, 0.22), vec2(s * 0.42, 0.0)], 4);
        d.lay(&strip(&way, 0.075, 0.055), z, k.iron.shade(if s < 0.0 { 0.08 } else { -0.18 }));
        d.lay(&poly(&[(s * 0.36, 0.10), (s * 0.46, 0.08), (s * 0.58, -0.04), (s * 0.44, 0.0), (s * 0.40, -0.05)]), z + 0.02, k.iron.shade(0.1));
    }
    d.lay(&poly(&[(-0.23, 0.32), (0.23, 0.32), (0.20, 0.38), (-0.20, 0.38)]), 0.06, k.iron.shade(0.05));
    skull(&mut d, lay(0.0, 0.50).size(0.30).z(0.09), k.bone, k.black);
    dish(&mut d, &k, lay(0.0, 0.92).size(0.98).z(0.08), rng);
    for s in [-1.0, 1.0] {
        chain(&mut d, vec2(s * 0.40, 1.08), vec2(s * 0.24, 0.40), 0.075, 0.13, k.iron.shade(0.1));
    }
    Item::new(d, 0.55).fire(0.0, 1.24, 0.72).lamp(0.0, 1.5, 5.0, hues[Hue::Fire].map(|v| v * 2.4))
}

/// The seat of whoever ruled here, 1.8 m wide and 2.8 m high: swords of those who lost, horns and skulls.
/// The seat lies at y = 0.85.
pub fn throne(hues: &Hues, rng: &mut Rng) -> Item {
    let k = Inks::new(hues);
    let mut d = Desk::new(0.012);
    // A fan of blades behind the back.
    for i in 0..13 {
        let t = i as f32 / 12.0 * 2.0 - 1.0;
        let long = 2.05 - 0.75 * t.abs() + 0.10 * if i % 2 == 0 { 1.0 } else { -1.0 };
        let place = lay(t * 0.26, 0.86 + long * (t * 0.62).cos() - 0.10).turn(PI - t * 0.62);
        let z = 0.05 * ((i * 5) % 3) as f32;
        let place = Lay { at: vec2(t * 0.26, 0.82) + Vec2::angled(PI * 0.5 - t * 0.62) * long, z, ..place };
        sword(&mut d, place, long, k.steel.shade(-0.10 - 0.14 * ((i * 5) % 3) as f32), k.iron);
    }
    let back = broken(&poly(&[(-0.52, 0.5), (0.52, 0.5), (0.60, 1.55), (0.34, 1.92), (0.0, 2.12), (-0.34, 1.92), (-0.60, 1.55)]), 0.35, 0.02, rng);
    rock(&mut d, &back, 0.18, k.dark.shade(-0.12), 1, rng);
    d.lay(&poly(&[(-0.38, 0.6), (0.38, 0.6), (0.42, 1.45), (0.22, 1.72), (0.0, 1.86), (-0.22, 1.72), (-0.42, 1.45)]), 0.25, k.cloth.shade(-0.08));
    for (x, s) in [(-0.22, 0.0), (0.05, -0.25), (0.26, -0.35)] {
        d.lay(&poly(&[(x - 0.04, 0.6), (x + 0.06, 0.6), (x * 0.7, 1.7)]), 0.27, k.cloth.shade(s - 0.12).tilt(x, 0.0));
    }
    d.on(lay(0.0, 1.95).z(0.29), |d| {
        for s in [-1.0, 1.0] {
            horn(d, &[vec2(s * 0.12, 0.26), vec2(s * 0.42, 0.24), vec2(s * 0.66, 0.44), vec2(s * 0.62, 0.78)], 0.15, 0.0, k.bone.shade(-0.18));
        }
        skull(d, lay(0.0, 0.0).size(0.46).z(0.05), k.bone, k.ember.glow(0.9));
    });
    // Arms of stone that end in skulls.
    for s in [-1.0f32, 1.0] {
        let l = poly(&[(s * 0.50, -0.05), (s * 0.88, -0.05), (s * 0.84, 0.50), (s * 0.90, 0.98), (s * 0.86, 1.14), (s * 0.52, 1.14), (s * 0.50, 0.8)]);
        rock(&mut d, &l, 0.40, k.dark.shade(if s < 0.0 { 0.06 } else { -0.10 }), 1, rng);
        skull(&mut d, lay(s * 0.69, 0.80).size(0.36).z(0.50), k.bone.shade(-0.06), k.black);
        for y in [0.16, 0.34, 0.52] {
            d.lay(&poly(&[(s * 0.56, y), (s * 0.80, y), (s * 0.69, y + 0.14)]), 0.49, k.iron.shade(0.12));
        }
    }
    d.lay(&poly(&[(-0.52, 0.0), (0.52, 0.0), (0.52, 0.72), (-0.52, 0.72)]), 0.34, k.dark.shade(-0.28));
    for x in [-0.34, -0.12, 0.10, 0.32] {
        sword(&mut d, lay(x + 0.01, 0.02).z(0.36), 0.80, k.steel.shade(-0.25), k.iron.shade(-0.1));
    }
    let fur = fangs(vec2(-0.56, 0.74), vec2(0.56, 0.74), 7, 0.24, rng);
    let mut seat = fur;
    seat.extend(poly(&[(0.54, 0.90), (-0.54, 0.90)]));
    d.lay(&seat, 0.46, k.wood.shade(0.12).of(Stuff::Rough));
    for (i, (w, y)) in [(2.0, -0.16), (1.72, 0.0)].into_iter().enumerate() {
        d.on(lay(0.0, y).z(0.54 - 0.06 * i as f32), |d| ledge(d, w, 0.17, 0.0, k.rock.shade(-0.05 + 0.1 * i as f32), rng));
    }
    Item::new(d, 1.0).hop(0.4)
}
