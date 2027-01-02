//! What carries people over land and water, and what is left of it when something went wrong.

use egui::vec2;

use super::camp::plain;
use super::parts::{Cutter, Inks, P};
use super::village::dragon_head;
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::air::Hues;
use crate::tale::saga::paper::{Line, Paint, Stuff, disc, lay, strip};
use crate::tale::saga::props::Item;

/// A merchant's wagon with a canvas roof, 3.6 m wide. A broken one leans on a wheel that lies beside it.
pub fn wagon(hues: &Hues, rng: &mut Rng, broken: bool) -> Item {
    wagon_of(rng, &plain(hues), broken)
}

pub fn wagon_of(rng: &mut Rng, i: &Inks, broken: bool) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let cloth = Paint::fade(i.wall.shade(0.22).top, i.wall.shade(-0.06).low).of(Stuff::Cloth);
    let dirt = if broken { -0.22 } else { 0.0 };
    // The axle breaks on the right: everything slides down there.
    let (turn, drop) = if broken { (-0.17, -0.12) } else { (0.0, 0.0) };
    c.on(lay(0.0, drop).turn(turn), |c| {
        let (y0, y1) = (1.24f32, 2.42f32);
        let arch = |x: f32| y0 + (y1 - y0) * (1.0 - (x / 1.62).powi(4)).max(0.0).powf(0.45);
        // Hoops, and the dark under the canvas.
        c.cut(&[(-1.44, y0 - 0.1), (1.44, y0 - 0.1), (1.40, 1.96), (1.0, 2.26), (-1.0, 2.26), (-1.40, 1.96)], -0.16, i.dark);
        for k in 0..5 {
            let x = lerp(-1.40, 1.40, k as f32 / 4.0);
            c.limb(&[(x, y0 - 0.1), (x * 1.02, lerp(y0, arch(x), 0.6)), (x * 0.97, arch(x) + 0.02)], 0.07, 0.05, -0.12, i.beam);
        }
        // Five lengths of canvas, each sagging between two hoops.
        for k in 0..5 {
            if broken && k == 3 {
                // Something tore it open.
                c.cut(&[(0.36, y0 - 0.12), (0.62, y0 - 0.12), (0.52, 1.46), (0.66, 1.62), (0.44, 1.80), (0.56, 2.02), (0.34, arch(0.35) + 0.03)], -0.02, cloth.shade(dirt - 0.06));
                c.cut(&[(0.96, y0 - 0.12), (0.78, y0 - 0.1), (0.88, 1.40), (0.72, 1.70), (0.90, 1.86), (0.78, arch(0.78)), (0.98, arch(0.98) + 0.03)], -0.02, cloth.shade(dirt - 0.12));
                continue;
            }
            let t = |s: f32| lerp(-1.60, 1.60, (k as f32 + s) / 5.0);
            let (a, m, b) = (t(0.0), t(0.5), t(1.0));
            let j = c.off(0.03);
            let l = [(a + 0.02, y0 - 0.12), (m, y0 - 0.20 + j), (b - 0.02, y0 - 0.12), (b, lerp(y0, arch(b), 0.55)), (b * 0.98, arch(b * 0.96) + 0.05), (m, arch(m) - 0.03), (a * 0.98, arch(a * 0.96) + 0.05), (a, lerp(y0, arch(a), 0.55))];
            c.cut(&l, 0.012 * (k % 2) as f32, cloth.shade(dirt + if k % 2 == 0 { 0.02 } else { -0.10 }).tilt(if k % 2 == 0 { -0.25 } else { 0.25 }, 0.15));
            if k < 4 {
                c.limb(&[(b, y0 - 0.10), (b, lerp(y0, arch(b), 0.55)), (b * 0.97, arch(b * 0.95) + 0.05)], 0.035, 0.03, 0.035, i.straw.shade(-0.25));
            }
        }
        let (w, h) = (0.17, 0.15);
        c.on(lay(-0.98, 1.68).turn(0.2).z(0.045), |c| {
            c.cut(&[(-w, -h), (w, -h * 1.1), (w * 0.9, h), (-w, h * 0.9)], 0.0, i.cloth[0]);
            for x in [-0.12f32, 0.0, 0.12] {
                c.slab(x, h * 0.72, 0.02, 0.07, 0.012, i.dark);
            }
        });
        // The box with a stripe of colour and iron at the corners.
        c.cut(&[(-1.56, 0.62), (1.56, 0.62), (1.66, 1.18), (-1.66, 1.18)], 0.03, i.dark);
        c.boards([0.62, 1.18], 3, 0.045, i.plank, |y| -1.56 - (y - 0.62) * 0.18, |y| 1.56 + (y - 0.62) * 0.18);
        c.cut(&[(-1.70, 1.14), (1.70, 1.14), (1.72, 1.25), (-1.72, 1.25)], 0.09, i.beam);
        c.cut(&[(-1.58, 0.84), (1.58, 0.84), (1.60, 0.94), (-1.60, 0.94)], 0.075, i.cloth[0].of(Stuff::Card));
        for x in [-1.52f32, -0.76, 0.0, 0.76, 1.52] {
            c.beam((x, 0.58), (x * 1.05, 1.20), 0.09, 0.085, i.beam);
            for y in [0.70f32, 1.06] {
                c.cut(&[(x - 0.03, y), (x, y - 0.03), (x + 0.03, y), (x, y + 0.03)], 0.10, i.steel);
            }
        }
        c.beam((-1.60, 0.56), (1.60, 0.56), 0.12, 0.05, i.beam.shade(-0.1));
        // What a merchant hangs at the outside.
        c.hung(lay(-1.42, 1.18).z(0.13), 0.7, |c| c.barrel(0.0, -0.46, 0.26, 0.36, 0.0));
        c.hung(lay(0.38, 1.16).z(0.12), 0.7, |c| {
            c.cut(&[(-0.018, 0.0), (0.018, 0.0), (0.018, -0.22), (-0.018, -0.22)], 0.0, i.iron);
            c.d.lay(&disc(0.13, 9).into_iter().map(|p| p + vec2(0.0, -0.34)).collect::<Line>(), 0.012, i.iron);
            c.d.lay(&disc(0.085, 8).into_iter().map(|p| p + vec2(0.0, -0.34)).collect::<Line>(), 0.024, i.iron.shade(0.2));
        });
        c.lantern(-1.72, 1.74, 0.56, 0.10);
        c.beam((-1.62, 1.72), (-1.80, 1.75), 0.045, 0.09, i.iron);
        // The shaft for an ox that is not there any more.
        c.limb(&[(1.50, 0.58), (2.0, 0.44), (2.34, 0.18)], 0.09, 0.07, 0.10, i.beam);
        c.beam((2.26, 0.02), (2.30, 0.42), 0.06, 0.12, i.beam);
    });
    if broken {
        c.wheel(lay(-0.98, 0.52).z(0.14), 0.54);
        // The other wheel lies flat, with two spokes gone, and the load is all over the road.
        c.on(lay(1.46, 0.16).wide(1.0, 0.36).turn(0.06).z(0.34), |c| c.wheel(lay(0.0, 0.0), 0.56));
        c.barrel(0.62, -0.06, 0.44, 0.54, 0.24);
        c.on(lay(0.02, 0.18).turn(1.45).z(0.28), |c| c.sack(0.0, -0.20, 0.36, 0.42, 0.0));
        c.crate_(-0.34, -0.06, 0.42, 0.34, 0.20);
        for (x, y, a) in [(-0.30f32, 0.98f32, 0.9f32), (0.92, 1.0, 1.1), (-1.02, 1.55, 0.7), (1.86, 0.05, 0.35)] {
            c.arrow(lay(x, y).turn(-a).size(0.72).z(0.16), i.cloth[2]);
        }
        for k in 0..5 {
            let (x, r) = (c.rng.range(-0.1, 1.2), 0.055);
            c.d.on(lay(x, 0.03), |d| {
                d.lay(&disc(r, 7), 0.40 + 0.01 * k as f32, i.leaf[(k * 2) % 3].of(Stuff::Card));
            });
        }
        return Item::new(c.d, 2.1).smoke(0.6, 1.9, 0.4).lamp(-1.6, 1.4, 2.2, i.lamp(0.6)).sink(0.0).hop(0.0).bend(0.3);
    }
    c.wheel(lay(-0.98, 0.52).z(0.14), 0.54);
    c.wheel(lay(1.02, 0.52).z(0.14), 0.54);
    c.sack(-0.02, -0.05, 0.40, 0.46, 0.20);
    c.crate_(0.36, -0.05, 0.40, 0.32, 0.24);
    Item::new(c.d, 1.95).lamp(-1.7, 1.4, 3.0, i.lamp(1.0)).sink(0.0).hop(0.0).bend(0.3)
}

/// A small boat for two, 3.4 m long, its bow to the right. y = 0 is the water: the hull reaches 0.3 m below
/// it. Whoever sits in it is behind the front side (z = 0.3) and in front of the back side (z = -0.3).
pub fn boat(hues: &Hues, rng: &mut Rng) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.012, rng, i);
    // How high the side of the boat is, and how deep it goes, along its way.
    let rim = |x: f32| 0.30 + 0.10 * (x / 1.7).powi(2) + if x > 0.7 { 0.46 * ((x - 0.7) / 1.0).powi(2) } else { 0.0 };
    let keel = |x: f32| -0.30 + if x > 0.6 { 0.62 * ((x - 0.6) / 1.1).powi(2) } else { 0.0 } + if x < -1.1 { 0.42 * ((-1.1 - x) / 0.6).powi(2) } else { 0.0 };
    let side = |lift: f32| -> Vec<P> {
        let mut l: Vec<P> = (0..=9).map(|k| lerp(-1.66, 1.70, k as f32 / 9.0)).map(|x| (x, keel(x) + lift * 0.4)).collect();
        l.extend((0..=9).map(|k| lerp(1.76, -1.70, k as f32 / 9.0)).map(|x| (x, rim(x) + lift)));
        l
    };
    c.cut(&side(0.07), -0.30, i.beam.shade(-0.18));
    c.cut(&(0..=6).map(|k| lerp(-1.6, 1.6, k as f32 / 6.0)).map(|x| (x, rim(x) + 0.02)).chain((0..=6).map(|k| lerp(1.6, -1.6, k as f32 / 6.0)).map(|x| (x, rim(x) + 0.10))).collect::<Vec<_>>(), -0.275, i.plank);
    for x in [-1.05f32, -0.35, 0.35, 1.0] {
        c.beam((x, 0.0), (x + 0.03, rim(x) + 0.08), 0.06, -0.26, i.beam);
    }
    // Two seats that reach from side to side.
    for x in [-0.86f32, 0.52] {
        c.d.floor(&[vec2(x - 0.17, 0.24), vec2(x + 0.17, 0.24)], -0.28, 0.28, i.plank.shade(0.05).of(Stuff::Strips));
    }
    c.cut(&side(0.0), 0.30, i.beam.shade(-0.06));
    // Planks along the hull, one lying over the next.
    for k in 0..4 {
        let t = |s: f32| (k as f32 + s) / 4.0;
        let l: Line = (0..=9)
            .map(|m| {
                let x = lerp(-1.60 + 0.03 * k as f32, 1.62 + 0.03 * k as f32, m as f32 / 9.0);
                vec2(x, lerp(keel(x), rim(x), t(0.5)))
            })
            .collect();
        let shade = c.rng.range(-0.10, 0.06);
        c.d.lay(&strip(&l, 0.13, 0.10), 0.315 + 0.012 * k as f32, i.plank.shade(shade).of(Stuff::Strips));
    }
    let l: Line = (0..=9).map(|k| lerp(-1.72, 1.80, k as f32 / 9.0)).map(|x| vec2(x, rim(x))).collect();
    c.d.lay(&strip(&l, 0.085, 0.085), 0.375, i.cloth[0].of(Stuff::Card));
    c.limb(&[(1.10, -0.12), (1.52, 0.22), (1.76, 0.70), (1.86, 1.05)], 0.09, 0.06, 0.38, i.beam);
    dragon_head(&mut c, lay(1.86, 0.98).size(0.50).z(0.39), i.beam.shade(0.10));
    c.limb(&[(-1.62, 0.10), (-1.80, 0.52), (-1.98, 0.86)], 0.09, 0.03, 0.38, i.beam);
    // Oars, a lantern at the stern, a net.
    for (a, b) in [((-0.42f32, 0.52f32), (-1.32f32, -0.34f32)), ((0.36, 0.56), (-0.42, -0.36))] {
        c.beam(a, b, 0.045, 0.41, i.plank.shade(0.14));
        let d = (vec2(b.0, b.1) - vec2(a.0, a.1)).normalized();
        let n = vec2(-d.y, d.x) * 0.075;
        let (p, q) = (vec2(b.0, b.1) - d * 0.26, vec2(b.0, b.1) + d * 0.10);
        c.d.lay(&[p, p + n + d * 0.08, q + n * 0.8, q - n * 0.8, p - n + d * 0.08], 0.42, i.plank);
    }
    c.lantern(-1.99, 0.90, 0.52, 0.40);
    c.shield(lay(-0.10, 0.30).size(0.36).z(0.40), 0, i.cloth[2]);
    c.shield(lay(0.82, 0.38).size(0.36).z(0.40), 0, i.cloth[0]);
    Item::new(c.d, 2.1).lamp(-1.95, 0.7, 3.2, i.lamp(1.1)).sink(0.0).hop(0.0).gap(1.0)
}

/// Half a ship on the beach, 9 m wide and up to 7 m high.
pub fn wreck(hues: &Hues, rng: &mut Rng) -> Item {
    wreck_of(rng, &plain(hues))
}

pub fn wreck_of(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    // Its left end is the prow with the dragon, on the right only ribs are left.
    let low = |x: f32| -0.45 + if x < -1.6 { 0.30 * (-1.6 - x).powf(1.9) } else { 0.0 };
    let rim = |x: f32| 1.72 + 0.05 * x + if x < -1.2 { 0.34 * (-1.2 - x).powf(1.75) } else { 0.0 };
    let mut hull: Vec<P> = (0..=9).map(|k| lerp(-3.72, 1.7, k as f32 / 9.0)).map(|x| (x, low(x))).collect();
    // The end that broke off.
    hull.extend([(2.30, -0.2), (1.92, 0.12), (2.42, 0.42), (1.70, 0.60), (2.08, 0.98), (1.42, 1.06), (1.62, 1.52)]);
    hull.extend((0..=7).map(|k| lerp(1.2, -3.86, k as f32 / 7.0)).map(|x| (x, rim(x))));
    c.cut(&hull, 0.0, i.dark);
    // Ribs, first those behind the planks, then those that stand alone.
    for (k, x) in [1.30f32, 1.95, 2.58, 3.20, 3.78, 4.28].into_iter().enumerate() {
        let h = [2.30, 2.75, 2.10, 2.45, 1.70, 1.15][k] * c.rng.range(0.92, 1.08);
        c.limb(&[(x - 0.10, -0.5), (x + 0.16, h * 0.34), (x + 0.12, h * 0.74), (x - 0.20, h)], 0.30, 0.03, 0.03 + 0.016 * k as f32, i.beam.shade(0.10 - 0.04 * (k % 2) as f32));
    }
    c.limb(&[(-1.0, -0.50), (2.4, -0.42), (4.45, -0.10), (4.62, 0.10)], 0.26, 0.08, 0.13, i.beam);
    let rows = 7;
    for k in 0..rows {
        let t = (k as f32 + 0.5) / rows as f32;
        let end = [1.55, 2.35, 1.75, 2.05, 1.20, 1.66, 0.96][k];
        let l: Line = (0..=9)
            .map(|m| {
                let x = lerp(-3.74, end, m as f32 / 9.0);
                vec2(x, lerp(low(x), rim(x), t))
            })
            .collect();
        let shade = c.rng.range(-0.18, 0.06);
        c.d.lay(&strip(&l, 0.20, 0.31), 0.035 + 0.016 * k as f32, i.plank.shade(shade).of(Stuff::Strips));
    }
    // Two holes, through which one looks into the dark.
    for (x, y, s) in [(-0.62f32, 0.62f32, 0.46f32), (0.74, 0.98, 0.34)] {
        c.cut(&[(x - s, y - s * 0.2), (x - s * 0.3, y - s * 0.1), (x - s * 0.1, y - s * 0.6), (x + s * 0.3, y - s * 0.2), (x + s, y - s * 0.3), (x + s * 0.6, y + s * 0.2), (x + s * 0.8, y + s * 0.6), (x, y + s * 0.4), (x - s * 0.7, y + s * 0.5)], 0.155, i.dark);
    }
    let l: Line = (0..=8).map(|k| lerp(-3.86, 1.0, k as f32 / 8.0)).map(|x| vec2(x, rim(x) + 0.02)).collect();
    c.d.lay(&strip(&l, 0.17, 0.15), 0.18, i.beam.shade(0.12));
    // The prow: a neck with a mane of thorns, and a head that still wants to frighten.
    c.limb(&[(-3.10, 0.35), (-3.72, 1.50), (-4.02, 2.75), (-3.86, 3.72), (-4.02, 4.10)], 0.42, 0.26, 0.17, i.beam.shade(0.05));
    c.limb(&[(-3.20, 0.62), (-3.66, 1.60), (-3.90, 2.75), (-3.76, 3.62)], 0.10, 0.07, 0.19, i.gold.shade(-0.35));
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let (x, y) = (lerp(-3.50, -3.66, t), lerp(1.75, 3.86, t));
        c.cut(&[(x - 0.10, y - 0.12), (x + 0.30, y + 0.10), (x - 0.12, y + 0.14)], 0.16, i.beam.shade(0.14));
    }
    dragon_head(&mut c, lay(-3.98, 3.92).wide(-1.10, 1.10).z(0.21), i.beam.shade(0.12));
    // Shields that nobody took along.
    for (k, x) in [-2.62f32, -1.92, -1.22, -0.50].into_iter().enumerate() {
        c.shield(lay(x, rim(x) - 0.10).size(0.62).turn(c_turn(k)).z(0.215), if k == 2 { 2 } else { 0 }, i.cloth[k % 3]);
    }
    // The mast leans; what is left of the sail moves in the wind.
    c.limb(&[(-0.10, 0.9), (0.46, 3.4), (1.16, 6.65)], 0.24, 0.12, -0.05, i.beam);
    let (a, b): (P, P) = ((-1.30, 5.72), (3.02, 4.72));
    c.beam(a, b, 0.13, -0.01, i.beam.shade(0.08));
    let along = |t: f32| (lerp(a.0, b.0, t), lerp(a.1, b.1, t));
    for k in 0..7 {
        let (p, q) = (along(0.05 + 0.128 * k as f32), along(0.05 + 0.128 * (k as f32 + 1.0)));
        let long = [1.9, 2.5, 1.2, 2.2, 0.7, 1.7, 0.9][k] * c.rng.range(0.85, 1.12);
        let w = q.0 - p.0;
        let paint = if k % 2 == 0 { i.cloth[0] } else { i.wall.shade(0.12).of(Stuff::Cloth) };
        let (j, s) = (c.off(0.10), (q.1 - p.1) / w);
        c.hung(lay(p.0, p.1).z(-0.03 + 0.012 * (k % 2) as f32), long, |c| {
            c.cut(&[(0.0, 0.0), (w * 1.02, s * w), (w * 0.94, -long * 0.55), (w * 1.04, -long * 0.86 + j), (w * 0.62, -long * 0.74), (w * 0.48, -long), (w * 0.24, -long * 0.80), (-w * 0.06, -long * 0.92 - j), (w * 0.05, -long * 0.4)], 0.0, paint.shade(-0.10));
        });
    }
    for (p, q, sag) in [((1.14f32, 6.55f32), (-3.80f32, 3.62f32), 0.35f32), ((1.14, 6.50), (3.20, 2.0), 0.20), ((-1.26, 5.70), (-2.30, 2.25), 0.12), ((2.98, 4.72), (1.96, 2.2), 0.25)] {
        c.rope(p, q, sag, 0.035, -0.07, i.straw.shade(-0.30));
    }
    c.flag(1.18, 6.62, 1.0, 0.50, -0.02, i.cloth[2]);
    // Sand that has begun to swallow it, and everything the sea did not want.
    let sand = Paint::fade(i.straw.shade(-0.05).top, i.plank.top).of(Stuff::Rough);
    for (x, w, h, z) in [(-2.3f32, 2.2f32, 0.42f32, 0.30f32), (0.9, 2.0, 0.34, 0.34), (3.5, 1.25, 0.30, 0.28)] {
        let mut l: Vec<P> = vec![(x - w, -0.6), (x + w, -0.6)];
        for k in 0..9 {
            let t = k as f32 / 8.0;
            l.push((lerp(x + w, x - w, t), -0.12 + h * (t * std::f32::consts::PI).sin().max(0.0) * c.rng.range(0.75, 1.15)));
        }
        c.cut(&l, z, sand);
    }
    c.barrel(1.74, -0.06, 0.52, 0.66, 0.26);
    c.on(lay(-0.32, 0.20).turn(1.35).z(0.36), |c| c.barrel(0.0, -0.3, 0.46, 0.62, 0.0));
    c.skull(lay(2.86, 0.20).size(0.34).turn(-0.35).z(0.36), false);
    for x in [-3.0f32, -1.1, 0.4, 2.2] {
        let (h, j) = (c.rng.range(0.5, 0.9), c.off(0.1));
        c.cut(&[(x - 0.10, rim(-0.2) * 0.62), (x + 0.12, rim(-0.2) * 0.64), (x + 0.05 + j, 1.05 - h * 0.6), (x + 0.10, 0.95 - h), (x - 0.04 + j, 1.0 - h * 0.8)], 0.20, i.leaf[1]);
    }
    c.crow(2.60, 1.86, 0.46, 1.0, 0.12, i.front);
    c.drift(&[(-3.5, rim(-3.5) + 0.05), (-1.6, rim(-1.6) + 0.05), (0.9, rim(0.9) + 0.05)], 0.16, 0.24);
    Item::new(c.d, 4.6).sink(0.0).hop(0.0).bend(0.45).gap(2.0)
}

/// Every shield hangs a little differently.
fn c_turn(k: usize) -> f32 {
    [0.10, -0.16, 0.34, -0.06][k % 4]
}
