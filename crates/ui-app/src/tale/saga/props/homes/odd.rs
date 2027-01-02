//! Rare things: the hut of somebody who prefers to live alone, an arch for a wedding, and the wall of
//! amplifiers that should not exist in this time.

use std::f32::consts::PI;

use egui::vec2;

use super::camp::plain;
use super::parts::{Cover, Cutter, Inks, P, bent};
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::air::Hues;
use crate::tale::saga::paper::{Desk, Line, Paint, Stuff, disc, lay, star};
use crate::tale::saga::props::Item;

/// The crooked hut of a witch or a hermit, 4 m wide and up to 5 m high, with bones, herbs and lanterns.
pub fn hut(hues: &Hues, rng: &mut Rng) -> Item {
    hut_of(rng, &plain(hues))
}

pub fn hut_of(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    let raise = 0.72;
    // It stands on roots like on the legs of a bird.
    for (k, (x, foot)) in [(-1.0f32, -1.42f32), (-0.52, -0.40), (0.44, 0.24), (0.96, 1.46), (0.0, -0.10)].into_iter().enumerate() {
        let knee = (lerp(x, foot, 0.5) + if k % 2 == 0 { 0.12 } else { -0.10 }, raise * 0.42);
        c.limb(&[(x, raise + 0.25), knee, (foot, -0.05), (foot + (foot - x) * 0.35, -0.22)], 0.24, 0.05, -0.10 + 0.025 * k as f32, i.beam.shade(-0.06 * (k % 2) as f32));
        for s in [-1.0f32, 1.0] {
            c.cut(&[(foot - 0.06, 0.12), (foot + 0.06, 0.10), (foot + s * 0.24, -0.14)], -0.085 + 0.025 * k as f32, i.beam);
        }
    }
    // The room: wider at the top than at the bottom.
    let half = |y: f32| lerp(1.12, 1.44, ((y - raise) / 1.6).clamp(0.0, 1.0));
    c.cut(&[(-half(raise), raise), (half(raise), raise), (half(2.32), 2.32), (-half(2.32), 2.32)], 0.0, i.dark);
    c.planks([-1.24, 1.24], 11, 0.012, i.plank.shade(-0.16), 0.0, |_| raise, |_| 2.30);
    c.beam((-1.34, raise + 0.02), (1.34, raise), 0.17, 0.06, i.beam);
    for s in [-1.0f32, 1.0] {
        c.beam((s * 1.10, raise), (s * 1.38, 2.34), 0.15, 0.07, i.beam);
    }
    // A door like a coffin, and windows like eyes.
    c.cut(&[(-0.98, raise + 0.02), (-0.34, raise + 0.02), (-0.22, 1.60), (-0.44, 2.18), (-0.86, 2.18), (-1.08, 1.60)], 0.05, i.beam.shade(0.10));
    c.cut(&[(-0.90, raise + 0.06), (-0.42, raise + 0.06), (-0.32, 1.60), (-0.49, 2.08), (-0.81, 2.08), (-0.98, 1.60)], 0.075, i.roof2.shade(-0.22).of(Stuff::Bark));
    c.skull(lay(-0.65, 1.68).size(0.26).z(0.11), true);
    c.ring(-0.46, 1.32, 0.05, 0.10, i.gold);
    for k in 0..3 {
        let (y, w) = (0.0 + 0.24 * k as f32, 0.40 - 0.03 * k as f32);
        c.cut(&[(-0.66 - w, y - 0.05), (-0.66 + w, y - 0.03), (-0.66 + w * 0.95, y + 0.08), (-0.66 - w * 0.96, y + 0.06)], 0.24 - 0.05 * k as f32, i.stone.shade(0.04 * k as f32));
    }
    c.on(lay(0.62, 1.26).turn(0.10), |c| c.window(0.0, 0.0, 0.52, 0.46, 0.05, 1));
    // The roof is far too large and ends in a bent tip.
    let (y0, y1) = (2.10f32, 4.55f32);
    let part = |y: f32| ((y - y0) / (y1 - y0)).clamp(0.0, 1.0);
    let left = move |y: f32| lerp(-2.02, -0.10, part(y).powf(0.62));
    let right = move |y: f32| lerp(2.02, 0.12, part(y).powf(0.62));
    c.cut(&[(-1.9, y0 - 0.06), (1.9, y0 - 0.06), (1.7, y0 + 0.3), (-1.7, y0 + 0.3)], 0.10, i.dark);
    let kind = if c.rng.chance(0.5) { Cover::Straw } else { Cover::Scales };
    c.cover(kind, [y0, y1], 0.27, 0.13, i.roof, left, right);
    for (s, f) in [(-1.0f32, &left as &dyn Fn(f32) -> f32), (1.0, &right)] {
        c.limb(&[(f(y0) + s * 0.08, y0 - 0.20), (f(2.7), 2.7), (f(3.5), 3.5), (f(y1) + s * 0.02, y1 + 0.05), (s * 0.28, y1 + 0.42)], 0.15, 0.03, if s < 0.0 { 0.36 } else { 0.375 }, i.beam.shade(0.10));
    }
    // An eye in the roof that sees who comes.
    c.cut(&[(-0.52, 2.86), (-0.10, 3.20), (0.42, 3.12), (0.66, 2.80), (0.16, 2.62), (-0.26, 2.66)], 0.36, i.beam);
    c.cut(&[(-0.36, 2.86), (-0.06, 3.09), (0.36, 3.02), (0.50, 2.82), (0.14, 2.71), (-0.18, 2.74)], 0.385, i.glow.glow(0.9));
    c.cut(&[(0.04, 2.70), (0.14, 2.70), (0.17, 2.88), (0.10, 3.07), (0.02, 2.90)], 0.40, i.dark);
    // A pipe with bends in it.
    c.limb(&[(0.92, 2.9), (1.02, 3.6), (1.38, 3.88), (1.34, 4.40)], 0.24, 0.20, 0.10, i.iron);
    for (x, y) in [(0.99f32, 3.40f32), (1.36, 4.02)] {
        c.slab(x, y, 0.30, 0.07, 0.13, i.iron.shade(0.2));
    }
    c.cut(&[(1.06, 4.38), (1.62, 4.38), (1.34, 4.64)], 0.14, i.iron.shade(0.1));
    // Bones, herbs and lanterns hang under the eaves.
    for k in 0..7 {
        let x = lerp(-1.72, 1.72, k as f32 / 6.0);
        let long = c.rng.range(0.25, 0.50);
        c.hung(lay(x, y0 - 0.02).z(0.20), 0.9, |c| {
            c.rope((0.0, 0.0), (0.0, -long * 0.6), 0.0, 0.02, 0.0, i.straw);
            match k % 4 {
                0 => {
                    for m in 0..4 {
                        let a = (m as f32 - 1.5) * 0.32;
                        c.on(lay(0.0, -long * 0.55).turn(a), |c| c.cut(&[(-0.02, 0.0), (0.02, 0.0), (0.05, -0.24), (0.0, -0.34), (-0.05, -0.24)], 0.01 * m as f32, i.leaf[m % 3]));
                    }
                }
                1 => c.skull(lay(0.0, -long * 0.6 - 0.12).size(0.22), false),
                2 => {
                    for (m, h) in [0.0f32, 0.12, 0.24].into_iter().enumerate() {
                        c.cut(&[(-0.10 + 0.02 * m as f32, -long * 0.6 - h), (0.10 - 0.02 * m as f32, -long * 0.6 - h - 0.03), (0.11 - 0.02 * m as f32, -long * 0.6 - h - 0.07), (-0.09 + 0.02 * m as f32, -long * 0.6 - h - 0.05)], 0.01 * m as f32, i.bone);
                    }
                }
                _ => c.lantern(0.0, -long * 0.6, 0.44, 0.0),
            }
        });
    }
    c.antlers(lay(0.10, 3.42).size(0.72).z(0.40), 4);
    c.skull(lay(0.10, 3.36).size(0.34).z(0.43), true);
    c.crow(-1.10, 3.34, 0.44, -1.0, 0.40, i.front);
    c.drift(&[(left(2.5), 2.52), (left(3.4), 3.44), (0.0, y1 + 0.02), (right(3.4), 3.44), (right(2.5), 2.52)], 0.15, 0.42);
    c.icicles((-1.95, y0), (1.95, y0), 0.24, 0.17);
    let half = 2.0;
    let m = bent(c.d, (0.0, 0.0), |p| {
        let k = ((p.y - 0.5) / 4.5).max(0.0);
        // The higher, the more it leans; the tip bends back.
        p + vec2(0.62 * k * k - 0.95 * (k - 0.72).max(0.0) * k, 0.10 * (p.x * 1.4).sin() * k.min(1.0))
    });
    let mut d = Desk::new(0.016);
    d.glue(&m, lay(0.0, 0.0));
    // Warnings on stakes on both sides of the door.
    let mut c = Cutter { d, rng, i };
    for (x, a) in [(-1.86f32, 0.10f32), (1.72, -0.12)] {
        c.beam((x, -0.4), (x - a, 1.12), 0.075, 0.24, i.beam);
        c.skull(lay(x - a, 1.30).size(0.40).turn(a).z(0.27), true);
        c.rope((x - a - 0.10, 0.98), (x - a + 0.10, 1.0), 0.03, 0.05, 0.28, i.cloth[0]);
    }
    for k in 0..5 {
        // Mushrooms.
        let (x, h) = (lerp(0.55, 1.50, k as f32 / 4.0) + c.off(0.05), c.rng.range(0.12, 0.26));
        c.cut(&[(x - 0.025, -0.1), (x + 0.025, -0.1), (x + 0.018, h), (x - 0.018, h)], 0.26, i.bone);
        c.cut(&[(x - 0.11, h - 0.05), (x, h - 0.01), (x + 0.11, h - 0.04), (x + 0.04, h + 0.07), (x + 0.015, h + 0.21), (x - 0.04, h + 0.06)], 0.275 + 0.01 * (k % 2) as f32, i.leaf[2].of(Stuff::Card).glow(0.25));
    }
    Item::new(c.d, half + 0.1).smoke(1.62, 4.75, 0.55).lamp(0.4, 1.5, 3.8, i.lamp(1.2)).sink(0.0).hop(0.0).bend(0.45).gap(1.4)
}

/// An arch of flowers and ribbons with two bells, 3 m wide and 3.4 m high.
pub fn wedding(hues: &Hues, rng: &mut Rng) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.012, rng, i);
    // Two trunks that were bent towards each other, and twigs wound around them.
    let way = |t: f32| -> P {
        let a = PI * (1.0 - t);
        (1.34 * a.cos().signum() * a.cos().abs().powf(0.72), 3.12 * a.sin().max(0.0).powf(0.52))
    };
    let all: Vec<P> = (0..=16).map(|k| way(k as f32 / 16.0)).collect();
    c.limb(&all, 0.15, 0.15, 0.0, i.bone.of(Stuff::Bark).shade(-0.10));
    for (off, z) in [(0.07f32, 0.03f32), (-0.07, 0.045)] {
        let l: Vec<P> = all.iter().enumerate().map(|(k, p)| (p.0 * (1.0 + off * if k % 2 == 0 { 0.6 } else { -0.6 }), p.1 * (1.0 + off * 0.35) + if k % 2 == 0 { off } else { -off })).collect();
        c.limb(&l, 0.05, 0.05, z, i.beam);
    }
    // Leaves behind, flowers in front, the closest together at the top.
    // The sides are steep, therefore more of the steps belong to them.
    let along = |k: usize, n: usize| -> f32 {
        let u = 2.0 * (k as f32 + 0.5) / n as f32 - 1.0;
        0.5 + 0.5 * u.signum() * (1.0 - (1.0 - u.abs()).powf(1.8))
    };
    for k in 0..52 {
        let p = way(along(k, 52));
        let (dx, dy, a, s) = (c.off(0.17), c.off(0.15), c.rng.range(0.0, 6.0), c.rng.range(0.15, 0.26));
        let paint = i.leaf[k % 2].shade(-0.10);
        c.on(lay(p.0 + dx, p.1 + dy).turn(a), |c| c.cut(&[(-s, 0.0), (-s * 0.2, -s * 0.42), (s, 0.0), (-s * 0.2, s * 0.42)], 0.06 + 0.012 * (k % 4) as f32, paint));
    }
    for k in 0..31 {
        let t = along(k, 31);
        let p = way(t);
        let (dx, dy, a) = (c.off(0.12), c.off(0.10), c.rng.range(0.0, 6.0));
        let s = c.rng.range(0.10, 0.17) * if (0.35..0.65).contains(&t) { 1.25 } else { 1.0 };
        let paint = [i.leaf[2], i.bone, i.roof.shade(0.25)][k % 3].of(Stuff::Card);
        c.d.on(lay(p.0 + dx, p.1 + dy).turn(a), |d| {
            let z = 0.12 + 0.012 * (k % 4) as f32;
            d.lay(&star(s, s * 0.52, 6), z, paint);
            d.on(lay(0.0, 0.0).turn(0.5), |d| {
                d.lay(&star(s * 0.62, s * 0.30, 5), z + 0.024, paint.shade(-0.18));
            });
            d.lay(&disc(s * 0.20, 5), z + 0.04, i.gold);
        });
    }
    // Ribbons at both sides and between the bells.
    for (x, y, long, k) in [(-1.40f32, 2.20f32, 1.35f32, 0usize), (-1.24, 2.42, 1.05, 1), (1.40, 2.20, 1.30, 1), (1.24, 2.42, 1.10, 0), (-0.42, 2.92, 0.62, 1), (0.42, 2.92, 0.66, 0)] {
        let paint = if k == 0 { i.cloth[0] } else { i.bone.of(Stuff::Cloth) };
        let j = c.off(0.06);
        c.hung(lay(x, y).z(0.20), long, |c| {
            c.cut(&[(-0.055, 0.0), (0.055, 0.0), (0.10 + j, -long * 0.34), (0.02, -long * 0.66), (0.09, -long), (0.02 + j, -long * 0.90), (-0.05, -long * 0.98), (-0.08, -long * 0.64), (0.0, -long * 0.34)], 0.0, paint);
        });
    }
    for s in [-1.0f32, 1.0] {
        c.hung(lay(s * 0.20, 2.98).turn(s * 0.24).z(0.24), 0.9, |c| {
            c.cut(&[(-0.018, 0.0), (0.018, 0.0), (0.018, -0.16), (-0.018, -0.16)], 0.0, i.gold);
            c.cut(&[(-0.05, -0.74), (0.05, -0.74), (0.03, -0.58), (-0.03, -0.58)], -0.01, i.iron);
            c.cut(&[(-0.26, -0.64), (0.0, -0.60), (0.0, -0.12), (-0.09, -0.15), (-0.14, -0.32), (-0.18, -0.50)], 0.012, i.gold.shade(0.12).tilt(-0.4, 0.1));
            c.cut(&[(0.0, -0.60), (0.26, -0.64), (0.18, -0.50), (0.14, -0.32), (0.09, -0.15), (0.0, -0.12)], 0.016, i.gold.shade(-0.22).tilt(0.4, 0.1));
            c.cut(&[(-0.21, -0.55), (0.21, -0.55), (0.195, -0.50), (-0.195, -0.50)], 0.030, i.gold.shade(-0.45));
        });
    }
    // Stones and candles at the feet.
    for s in [-1.0f32, 1.0] {
        for (k, (x, w, h)) in [(1.34f32, 0.24f32, 0.24f32), (1.10, 0.14, 0.15), (1.54, 0.13, 0.13)].into_iter().enumerate() {
            c.cut(&[(s * (x - w), -0.1), (s * (x + w), -0.1), (s * (x + w * 0.8), h * 0.7), (s * x, h), (s * (x - w * 0.8), h * 0.6)], 0.10 + 0.02 * k as f32, i.stone.shade(0.06 - 0.08 * k as f32));
        }
        for (x, h) in [(1.18f32, 0.30f32), (1.02, 0.22), (1.50, 0.26)] {
            c.slab(s * x, 0.0, 0.075, h, 0.17, i.bone);
            c.cut(&[(s * x - 0.03, h), (s * x + 0.03, h), (s * x, h + 0.14)], 0.18, i.hot.glow(1.0));
        }
    }
    Item::new(c.d, 1.6).lamp(0.0, 2.2, 3.6, i.lamp(0.9)).sink(0.0).hop(0.0).bend(0.3)
}

/// One loudspeaker: a ring, a cone that goes inwards, a cap.
fn speaker(c: &mut Cutter, x: f32, y: f32, r: f32, z: f32) {
    let i = c.i;
    let cone = Paint { edge: i.coal.shade(0.35).top, ..i.coal };
    c.d.on(lay(x, y), |d| {
        d.lay_open(&disc(r, 12), &[disc(r * 0.84, 12)], z + 0.03, i.iron.shade(0.22));
        d.lay(&disc(r * 0.90, 10), z - 0.01, cone.shade(0.10));
        d.lay(&disc(r * 0.60, 8), z + 0.002, cone.shade(0.02).tilt(0.2, 0.3));
        d.lay(&disc(r * 0.27, 6), z + 0.02, i.steel.shade(-0.30));
    });
}

/// A wall of guitar amplifiers, 5 m wide and 4 m high, with round speakers and horns on top. No letters on it.
pub fn amps(hues: &Hues, rng: &mut Rng) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.014, rng, i);
    let skin = Paint::fade(i.coal.shade(0.12).top, i.coal.top).of(Stuff::Crumpled);
    let (w, h) = (1.60f32, 1.34f32);
    for row in 0..2 {
        for col in 0..3 {
            let (jx, lean) = (c.off(0.03), c.off(0.012));
            let (x, y) = ((col as f32 - 1.0) * 1.66 + jx, row as f32 * 1.40);
            let z = -0.05 * ((row + col) % 2) as f32;
            c.on(lay(x, y).turn(lean).z(z), |c| {
                c.slab(0.0, 0.0, w, h, 0.0, skin);
                c.slab(0.0, 0.10, w - 0.18, h - 0.20, 0.025, i.roof2.shade(-0.42).of(Stuff::Cloth));
                c.d.lay_open(&[(-0.76, 0.05), (0.76, 0.05), (0.76, 1.29), (-0.76, 1.29)].map(|p| vec2(p.0, p.1)), &[[(-0.70, 0.11), (0.70, 0.11), (0.70, 1.23), (-0.70, 1.23)].map(|p| vec2(p.0, p.1)).to_vec()], 0.05, i.gold.shade(-0.30));
                for (sx, sy) in [(-0.35f32, 0.38f32), (0.35, 0.38), (-0.35, 0.97), (0.35, 0.97)] {
                    speaker(c, sx, sy, 0.27, 0.05);
                }
                // Steel on the corners.
                for (sx, sy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let (px, py) = (sx * w * 0.5, sy * h);
                    let up = if sy > 0.5 { -1.0 } else { 1.0 };
                    c.cut(&[(px + sx * 0.012, py - up * 0.012), (px - sx * 0.20, py - up * 0.012), (px + sx * 0.012, py + up * 0.20)], 0.07, i.steel);
                }
            });
        }
    }
    // The heads: knobs, and tubes that glow behind bars.
    for col in 0..3 {
        let (x, y) = ((col as f32 - 1.0) * 1.66, 2.80);
        let lean = c.off(0.015);
        c.on(lay(x, y).turn(lean), |c| {
            c.slab(0.0, 0.0, 1.50, 0.62, -0.03, skin);
            c.slab(0.0, 0.06, 1.36, 0.17, 0.0, i.gold.shade(-0.12));
            for k in 0..7 {
                let kx = lerp(-0.58, 0.44, k as f32 / 6.0);
                let a = c.rng.range(0.0, 6.0);
                c.d.on(lay(kx, 0.145).turn(a), |d| {
                    d.lay(&disc(0.052, 7), 0.02, i.coal);
                    d.lay(&[vec2(0.0, -0.010), vec2(0.050, 0.0), vec2(0.0, 0.010)], 0.035, i.bone);
                });
            }
            c.cut(&[(0.57, 0.11), (0.64, 0.11), (0.64, 0.18), (0.57, 0.18)], 0.02, i.hot.glow(1.0));
            c.slab(0.0, 0.28, 1.36, 0.28, -0.01, i.dark);
            for k in 0..5 {
                let tx = lerp(-0.52, 0.52, k as f32 / 4.0);
                c.cut(&[(tx - 0.06, 0.29), (tx + 0.06, 0.29), (tx + 0.06, 0.46), (tx, 0.53), (tx - 0.06, 0.46)], 0.004, i.glow.glow(0.65));
                c.cut(&[(tx - 0.02, 0.31), (tx + 0.02, 0.31), (tx + 0.015, 0.44), (tx - 0.015, 0.44)], 0.016, i.hot.glow(1.0));
            }
            for k in 0..12 {
                let bx = lerp(-0.64, 0.64, k as f32 / 11.0);
                c.slab(bx, 0.27, 0.022, 0.30, 0.03, i.iron.shade(0.1));
            }
            for s in [-1.0f32, 1.0] {
                c.cut(&[(s * 0.76, 0.63), (s * 0.60, 0.63), (s * 0.76, 0.47)], 0.03, i.steel);
            }
        });
    }
    // Horns and a skull rule over all of it.
    for s in [-1.0f32, 1.0] {
        c.limb(&[(s * 0.20, 3.60), (s * 0.70, 3.66), (s * 1.12, 3.92), (s * 1.26, 4.34), (s * 1.10, 4.72)], 0.34, 0.01, 0.02, i.bone);
        for k in 0..4 {
            let t = k as f32 / 4.0;
            let (x, y) = (lerp(0.34, 1.0, t), lerp(3.60, 3.86, t * t));
            c.cut(&[(s * x, y - 0.15), (s * (x + 0.05), y - 0.14), (s * (x + 0.02), y + 0.15), (s * (x - 0.03), y + 0.15)], 0.045, i.bone.shade(-0.28));
        }
        for k in 0..4 {
            let x = s * lerp(1.45, 2.38, k as f32 / 3.0);
            c.cut(&[(x - 0.07, 3.41), (x + 0.07, 3.41), (x, 3.74)], 0.0, i.iron.shade(0.15));
        }
    }
    c.skull(lay(0.0, 3.66).size(0.78).z(0.06), true);
    // Cables and chains.
    for (a, b, sag) in [((-1.9f32, 2.86f32), (-0.4f32, 2.60f32), 0.22f32), ((0.3, 2.84), (1.8, 2.64), 0.26), ((-1.0, 1.44), (0.9, 1.30), 0.20)] {
        c.rope(a, b, sag, 0.04, 0.12, i.coal.shade(0.10));
    }
    c.chain((-2.46, 3.42), (-0.70, 3.44), 0.16, 0.17, 0.10);
    c.chain((0.70, 3.44), (2.46, 3.42), 0.16, 0.17, 0.10);
    // What was put on the ground in front: two small ones that look up.
    for s in [-1.0f32, 1.0] {
        c.on(lay(s * 1.62, -0.02).turn(s * 0.05).z(0.16), |c| {
            c.cut(&[(-0.50, 0.0), (0.50, 0.0), (0.42, 0.56), (-0.42, 0.56)], 0.0, skin.shade(0.06).tilt(0.0, 0.4));
            c.cut(&[(-0.42, 0.06), (0.42, 0.06), (0.35, 0.50), (-0.35, 0.50)], 0.022, i.dark);
            speaker(c, 0.0, 0.28, 0.20, 0.04);
        });
    }
    let l: Line = vec![vec2(-2.52, -0.1), vec2(2.52, -0.1), vec2(2.52, 0.03), vec2(-2.52, 0.03)];
    c.d.lay(&l, 0.10, i.beam);
    Item::new(c.d, 2.55).lamp(0.0, 3.2, 5.0, i.lamp(1.2)).sink(0.0).hop(0.35)
}
