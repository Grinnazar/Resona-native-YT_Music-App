//! What the story itself puts into the mountain: the way in and out, ore, a cart on rails, crystals.

use std::f32::consts::PI;

use egui::{Vec2, vec2};

use super::cave::{jewels, rubble};
use super::shapes::*;
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::air::Hues;
use crate::tale::saga::paper::{Desk, Lay, Line, Paint, Stuff, blob, curve, disc, lay, poly, strip};
use crate::tale::saga::props::Item;
use crate::tale::saga::puppet::Body;

/// Where the road goes into the mountain (`out`: and comes out again): a rocky slope 9 m wide that
/// rises from the road on the left to 12 m on the right, with an opening 4.4 m high at its right edge
/// (for `out` the other way round). It stands in front of the road, so he disappears behind its rim.
/// Its sheets lie between z = 0 and 0.85.
pub fn mouth(hues: &Hues, rng: &mut Rng, out: bool) -> Item {
    let k = Inks::new(hues);
    let mut d = Desk::new(0.03);
    let side = if out { -1.0 } else { 1.0 };
    let slope = [(-4.5, -1.2), (-4.45, 0.0), (-4.05, 1.0), (-3.85, 2.1), (-3.0, 3.0), (-2.8, 4.2), (-1.9, 5.0), (-1.65, 6.3), (-0.7, 7.2), (-0.35, 8.7), (0.9, 9.6), (1.4, 10.9), (2.7, 11.6), (3.3, 12.6), (4.5, 13.0)];
    let rim = [(-2.35, -1.2), (-2.2, 0.3), (-1.9, 1.2), (-1.35, 2.2), (-0.55, 3.0), (0.4, 3.6), (1.4, 3.95), (2.5, 4.25), (3.6, 4.15), (4.5, 4.4)];
    d.on(Lay::default().wide(side, 1.0), |d| {
        for n in 0..5 {
            // Every sheet in front of another one shows less of the slope and has the larger hole.
            let f = n as f32;
            let z = 0.13 * f;
            let up = |p: &(f32, f32)| vec2(p.0 + (0.10 + 0.05 * p.1.clamp(0.0, 9.0)) * f, p.1).min(vec2(4.5, 99.0));
            let hole = |p: &(f32, f32)| {
                let t = ((4.5 - p.0) / 6.0).clamp(0.0, 1.0);
                vec2(p.0 - 0.25 * f * t, p.1 + f * 0.24 * (1.0 - t * 0.7) * (0.3 + 0.7 * (t * 6.0).min(1.0)))
            };
            let outer: Line = slope.iter().map(up).collect();
            let inner: Line = rim.iter().map(hole).collect();
            let l = between(&cracked(&inner, 0.42, 0.10, rng), &cracked(&outer, 0.55, 0.16, rng));
            let paint = [k.dark.shade(-0.50), k.dark.shade(-0.28), k.dark.shade(-0.06), k.rock.shade(-0.14), k.rock.shade(0.02)][n];
            // Stone teeth around the hole.
            if n < 4 {
                for i in 0..5 {
                    let p = inner[(4 + i).min(inner.len() - 2)];
                    let h = rng.range(0.35, 1.0) * if n == 0 { 1.0 } else { 0.7 };
                    let l = needle(h * 0.34, h, 0.1 * rng.signed(), 0.5, rng);
                    d.on(lay(p.x + 0.45 * rng.signed(), p.y + 0.12).turn(PI + 0.25 * rng.signed()).z(z - 0.05), |d| rock(d, &l, 0.0, paint.shade(0.05), 1, rng));
                }
            }
            pleats(d, &l, z, paint, k.moss.shade(-0.25).of(Stuff::Crumpled), 6 + n, -0.42, rng);
        }
        // The mountain has seen him. On the way out it looks the other way.
        if !out {
            fine(d, 0.014, |d| eye(d, &k, lay(1.75, 5.65).turn(0.30).size(1.15).z(0.63), rng));
        }
        // Two who were here before him.
        for (x, h, a) in [(-3.72, 1.35, 0.10), (-3.05, 1.0, -0.16)] {
            fine(d, 0.014, |d| {
                d.on(lay(x, -0.25).turn(a).z(0.65), |d| {
                    d.lay(&poly(&[(-0.045, 0.0), (0.045, 0.0), (0.03, h), (0.0, h + 0.34), (-0.03, h)]), 0.0, k.wood);
                    skull(d, lay(0.0, h - 0.06).turn(-a).size(0.36).z(0.03), k.bone, k.black);
                    d.lay(&strip(&[vec2(-0.10, h * 0.62), vec2(0.10, h * 0.68)], 0.06, 0.06), 0.03, k.cloth);
                    d.lay(&poly(&[(0.04, h * 0.66), (0.30, h * 0.40), (0.20, h * 0.38), (0.24, h * 0.20), (0.05, h * 0.5)]), 0.02, k.cloth.shade(-0.1));
                });
            });
        }
        fine(d, 0.012, |d| cluster(d, lay(-2.55, -0.1).turn(-0.25).z(0.63), 0.7, 1.0, 5, k.gem, rng));
        rubble(d, 2.4, 0.2, 5, 0.0, k.dark, rng);
    });
    Item::new(d, 4.5).sink(0.0).lamp(-2.2 * side, 1.0, 4.5, k.gem_light())
}

/// A slit that glows between heavy lids of stone, two units wide.
fn eye(d: &mut Desk, k: &Inks, place: Lay, rng: &mut Rng) {
    d.on(place, |d| {
        let z = d.thick;
        let l = broken(&poly(&[(-1.0, -0.16), (-0.35, -0.34), (0.45, -0.26), (1.05, 0.16), (0.40, 0.30), (-0.40, 0.18)]), 0.4, 0.06, rng);
        d.lay(&l, 0.0, k.black.shade(-0.4));
        d.lay(&poly(&[(-0.78, -0.12), (-0.25, -0.22), (0.35, -0.14), (0.78, 0.10), (0.30, 0.13), (-0.30, 0.04)]), z, k.ember);
        d.lay(&poly(&[(-0.50, -0.09), (-0.10, -0.15), (0.30, -0.07), (0.52, 0.05), (0.18, 0.07), (-0.18, 0.0)]), z * 2.0, k.fire);
        d.lay(&poly(&[(0.02, -0.20), (0.11, -0.04), (0.06, 0.12), (-0.03, -0.04)]), z * 3.0, k.black);
        let lid = broken(&poly(&[(-1.30, -0.02), (-0.95, -0.10), (-0.30, 0.10), (0.40, 0.20), (1.05, 0.12), (1.45, 0.42), (0.55, 0.62), (-0.45, 0.42)]), 0.4, 0.05, rng);
        rock(d, &lid, z * 4.0, k.rock.shade(0.10), 2, rng);
        let low = broken(&poly(&[(-1.10, -0.18), (-0.45, -0.58), (0.50, -0.50), (1.10, 0.02), (0.45, -0.20), (-0.30, -0.28)]), 0.4, 0.04, rng);
        rock(d, &low, z * 4.0, k.rock.shade(-0.12), 1, rng);
    });
}

/// A rough stone that sits in the rock, with one bright side.
fn set_in(d: &mut Desk, at: Vec2, s: f32, turn: f32, z: f32, gem: Paint) {
    let step = d.thick * 0.7;
    d.on(lay(at.x, at.y).turn(turn).z(z), |d| {
        d.lay(&poly(&[(-0.5 * s, 0.0), (-0.1 * s, -0.42 * s), (0.5 * s, -0.05 * s), (0.15 * s, 0.48 * s)]), 0.0, gem.shade(-0.20).glow(0.30));
        d.lay(&poly(&[(-0.34 * s, 0.03 * s), (-0.05 * s, -0.26 * s), (0.12 * s, 0.34 * s)]), step, gem.shade(0.24).glow(0.55));
    });
}

/// A rock with a vein of ore, 1.6 m wide and 1.3 m high, in four steps: whole, cracked, half gone, a heap of rubble.
pub fn ore(hues: &Hues, rng: &mut Rng, step: usize) -> Item {
    let k = Inks::new(hues);
    let mut d = Desk::new(0.012);
    // Its own numbers: every step has to show the same rock.
    let same = &mut Rng::new(0.43, 0x0E);
    let whole = broken(&poly(&[(-0.80, -0.12), (0.78, -0.12), (0.80, 0.34), (0.63, 0.80), (0.34, 1.00), (0.12, 1.30), (-0.20, 1.12), (-0.50, 1.05), (-0.70, 0.62), (-0.82, 0.28)]), 0.24, 0.035, same);
    let stone = k.rock;
    if step < 3 {
        let gone = step == 2;
        let l = if gone { fray(&part(&whole, vec2(-0.02, 0.55), vec2(-0.94, -0.34)), vec2(-0.02, 0.55), vec2(-0.94, -0.34), 0.2, -0.10, same) } else { whole.clone() };
        if gone {
            // The heart of the rock lies open.
            cluster(&mut d, lay(0.16, 0.10).turn(-0.42), 0.6, 0.72, 6, k.gem, same);
        }
        rock(&mut d, &l, 0.10, stone, 3, same);
        let z = 0.10 + d.thick * 5.0;
        if gone {
            seam(&mut d, &k, vec2(-0.66, 0.16), vec2(-0.14, 0.60), 0.17, z, same);
        } else {
            seam(&mut d, &k, vec2(-0.68, 0.14), vec2(0.40, 0.86), 0.19, z, same);
            seam(&mut d, &k, vec2(0.02, 0.02), vec2(0.70, 0.40), 0.13, z, same);
            cluster(&mut d, lay(0.50, 0.80).turn(-0.6).z(0.06), 0.3, 0.36, 3, k.gem, same);
        }
        if step == 1 {
            // It gives way: black cracks, wider at the top.
            for (a, b, w) in [(vec2(0.14, 1.34), vec2(-0.06, 0.12), 0.13), (vec2(0.06, 0.70), vec2(0.62, 0.52), 0.07), (vec2(0.02, 0.62), vec2(-0.52, 0.72), 0.06)] {
                let way = cracked(&[a, b], 0.18, 0.06, same);
                d.lay(&strip(&way, w, w * 0.25), z + 0.08, k.black.shade(-0.2));
            }
        }
    }
    let left = [0, 4, 8, 16][step.min(3)];
    for i in 0..left {
        let t = i as f32 / left as f32;
        let x = lerp(-0.72, 0.72, (t * 7.3).fract()) + 0.05 * rng.signed();
        let high = if step == 3 { 0.30 * (1.0 - (x / 0.8).abs()) * (1.0 - t) } else { 0.0 };
        let s = rng.range(0.10, 0.21) * if step == 3 { 1.15 } else { 0.8 };
        let l = blob(rng, s * 1.15, s * 0.8, 6, 0.22);
        d.on(lay(x, high + s * 0.35).turn(rng.signed()).z(0.24 + 0.028 * i as f32), |d| rock(d, &l, 0.0, stone.shade(0.05 - 0.10 * (i % 3) as f32), 1, rng));
        if i % 3 == 0 {
            crystal(&mut d, lay(x + 0.08, high + 0.02).turn(rng.signed() * 1.3).z(0.27 + 0.028 * i as f32), 0.08, rng.range(0.16, 0.28), k.gem);
        }
    }
    Item::new(d, 0.8).hop(0.6)
}

/// A cart for ore, 1.7 m long. Joint 0 is the box, whose y = 0 is the rail; joints 1 and 2 are the wheels.
/// Its front side lies at z = 0.12 and its back at z = -0.24: somebody can stand between them.
pub fn cart(hues: &Hues, rng: &mut Rng) -> Body {
    let k = Inks::new(hues);
    let mut b = Body::default();
    b.joint(None, 0.0, 0.0);
    b.joint(Some(0), -0.5, 0.22);
    b.joint(Some(0), 0.5, 0.22);
    let mut d = Desk::new(0.010);
    d.lay(&poly(&[(-0.60, 0.34), (0.60, 0.34), (0.84, 1.03), (-0.84, 1.03)]), 0.0, k.wood.shade(-0.4).of(Stuff::Strips));
    for i in 0..7 {
        let x = lerp(-0.60, 0.60, i as f32 / 6.0);
        let l = blob(rng, 0.20, 0.17, 7, 0.2);
        d.on(lay(x, 0.98 + 0.08 * (1.0 - (x / 0.6).abs()) + 0.05 * (i % 2) as f32).z(0.02 + 0.02 * (i % 3) as f32), |d| rock(d, &l, 0.0, k.dark.shade(0.04), 1, rng));
        if i % 2 == 1 {
            crystal(&mut d, lay(x, 0.98).turn(rng.signed() * 0.7).z(0.03), 0.11, rng.range(0.26, 0.36), k.gem);
        }
    }
    b.sheet(0, -0.24, d);
    let mut d = Desk::new(0.010);
    // Three boards, held by iron.
    for i in 0..3 {
        let (y0, y1) = (0.30 + 0.235 * i as f32, 0.30 + 0.235 * (i + 1) as f32 - 0.02);
        let at = |y: f32| 0.60 + (y - 0.30) / 0.70 * 0.25;
        let l = broken(&poly(&[(-at(y0), y0), (at(y0), y0), (at(y1), y1), (-at(y1), y1)]), 0.4, 0.008, rng);
        d.lay(&l, 0.0, k.wood.shade([0.0, -0.13, 0.09][i]).of(Stuff::Strips));
    }
    for (x, w) in [(-0.60, 0.10), (0.0, 0.10), (0.60, 0.10)] {
        let lean = x * 0.36;
        d.lay(&poly(&[(x - w * 0.5, 0.26), (x + w * 0.5, 0.26), (x + lean + w * 0.5, 1.0), (x + lean - w * 0.5, 1.0)]), 0.025, k.iron);
        nails(&mut d, &[(x + lean * 0.12, 0.36), (x + lean * 0.5, 0.63), (x + lean * 0.88, 0.90)], 0.026, 0.045, k.iron.shade(0.15));
    }
    d.lay(&poly(&[(-0.86, 0.95), (0.86, 0.95), (0.88, 1.04), (-0.88, 1.04)]), 0.05, k.iron.shade(0.14));
    d.lay(&poly(&[(-0.80, 0.22), (0.80, 0.22), (0.83, 0.33), (-0.83, 0.33)]), 0.05, k.iron.shade(-0.1));
    d.lay(&poly(&[(0.42, 0.40), (0.0, 0.56), (-0.42, 0.40), (-0.26, 0.62), (-0.36, 0.86), (0.0, 0.72), (0.36, 0.86), (0.26, 0.62)]), 0.07, k.iron.shade(0.25));
    for s in [-1.0, 1.0] {
        d.lay(&poly(&[(s * 0.80, 0.20), (s * 0.95, 0.17), (s * 0.95, 0.40), (s * 0.80, 0.36)]), 0.03, k.iron);
    }
    d.lay(&strip(&curve(&[vec2(0.86, 0.92), vec2(1.02, 1.02), vec2(1.10, 0.94)], 3), 0.03, 0.02), 0.05, k.iron);
    lantern(&mut d, lay(1.09, 0.95).size(0.46).z(0.05), k.iron, k.fire);
    b.sheet(0, 0.12, d);
    for i in 1..3 {
        let mut d = Desk::new(0.008);
        let rim = disc(0.22, 16);
        d.lay_open(&rim, &[disc(0.155, 12)], 0.0, k.iron.shade(0.05));
        for j in 0..3 {
            let v = Vec2::angled(j as f32 / 3.0 * PI + 0.3);
            d.lay(&strip(&[v * -0.17, v * 0.17], 0.045, 0.045), 0.012 * (j + 1) as f32, k.iron.shade(0.12));
        }
        d.lay(&disc(0.060, 6), 0.05, k.steel);
        b.sheet(i, 0.20, d);
    }
    b
}

/// 4 m of rails around x = 0, flat on the road: the front one at z = 0.2, the other at z = -0.6.
pub fn rails(hues: &Hues, rng: &mut Rng) -> Item {
    let k = Inks::new(hues);
    let mut d = Desk::new(0.006);
    for i in 0..7 {
        let (x, w) = (-1.714 + i as f32 * 0.5714 + 0.03 * rng.signed(), rng.range(0.09, 0.12));
        let (far, near) = (-0.86 + 0.06 * rng.signed(), 0.40 + 0.04 * rng.signed());
        let wood = k.wood.shade(rng.range(-0.25, 0.05)).of(Stuff::Strips);
        d.floor(&poly(&[(x - w, 0.035), (x + w, 0.035)]), far, near, wood);
        d.lay(&poly(&[(x - w, -0.03), (x + w, -0.03), (x + w, 0.035), (x - w, 0.035)]), near, wood.shade(-0.3));
    }
    for z in [-0.6, 0.2] {
        d.floor(&poly(&[(-2.02, 0.10), (2.02, 0.10)]), z - 0.035, z + 0.035, k.steel);
        d.lay(&poly(&[(-2.02, 0.03), (2.02, 0.03), (2.02, 0.10), (-2.02, 0.10)]), z + 0.035, k.iron.shade(0.1));
        for x in [-1.43, -0.29, 0.86] {
            d.lay(&poly(&[(x - 0.05, 0.035), (x + 0.05, 0.035), (x + 0.03, 0.085), (x - 0.03, 0.085)]), z + 0.06, k.iron.shade(0.35));
        }
    }
    Item::new(d, 2.0).gap(0.0).sink(0.0).hop(0.0)
}

/// A cluster of large crystals that glow, 1.6 m wide and 2 m high.
pub fn crystals(hues: &Hues, rng: &mut Rng) -> Item {
    let k = Inks::new(hues);
    jewels(&k, rng, 1.35, 2.0).lamp(0.0, 0.9, 5.5, k.gem_light())
}

/// A crack that is full of crystals, from `from` to `to`; `w` is its width in the middle.
fn seam(d: &mut Desk, k: &Inks, from: Vec2, to: Vec2, w: f32, z: f32, rng: &mut Rng) {
    let long = (to - from).length();
    let n = (long / (w * 0.62)).round().clamp(4.0, 16.0) as usize;
    let side = vec2(from.y - to.y, to.x - from.x) / long.max(1e-3);
    let belly = |t: f32| w * (0.35 + 0.75 * (t * PI).sin().max(0.0).sqrt());
    let way: Line = (0..=n).map(|i| from + (to - from) * (i as f32 / n as f32) + side * (w * 0.45 * rng.signed())).collect();
    d.lay(&ribbon(&way, 0.30, rng, |t| belly(t) * 1.45), z, k.black.shade(-0.15));
    d.lay(&ribbon(&way, 0.30, rng, |t| belly(t) * 0.95), z + d.thick * 0.8, k.gem.shade(-0.50).glow(0.25));
    for (i, p) in way.iter().enumerate() {
        let s = belly(i as f32 / n as f32) * rng.range(0.75, 1.15);
        set_in(d, *p + side * (s * 0.35 * rng.signed()), s, 3.0 * rng.signed(), z + d.thick * (1.6 + 0.9 * (i % 2) as f32), k.gem.shade(rng.range(-0.25, 0.10)));
    }
}
