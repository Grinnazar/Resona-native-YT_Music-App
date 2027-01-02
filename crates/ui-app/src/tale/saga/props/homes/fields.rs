//! Fields before the harvest, and what is left when a war came through: burnt houses and black trees.

use std::sync::Arc;

use super::arms::axe;
use super::parts::{Cutter, Inks, P};
use super::stead::singe;
use super::village::{Style, firs, gable, mill, mound, settle};
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Paint, Stuff, blob, lay, poly, star, teeth};
use crate::tale::saga::props::{Item, Kit};

pub fn field(i: &Inks, rng: &mut Rng) -> Kit {
    Kit {
        near: [
            wheat_wall(rng, i).often(2.0),
            wheat_wall(rng, i).often(1.4),
            sheaves(rng, i).often(1.3),
            scarecrow(rng, i).often(1.0).gap(1.6),
            lonely_tree(rng, i).often(1.1).gap(1.4),
            barn(rng, i).often(0.7).gap(1.4),
            mill(rng, i, Style::Timber).often(0.4).gap(2.6),
            crow_poles(rng, i).often(0.8),
        ]
        .map(Arc::new)
        .into(),
        side: [wheat_tuft(rng, i).often(2.2), plough(rng, i).often(0.7), sheaf_and_scythe(rng, i), field_stone(rng, i).often(0.8), wheat_tuft(rng, i).often(1.6)].map(Arc::new).into(),
        hill: [far_sheaves(rng, i).often(1.4), far_mill(rng, i).often(0.35), far_tree(rng, i).often(1.2), firs(rng, i).often(0.8), far_wheat(rng, i).often(1.6)].map(Arc::new).into(),
        front: [front_wheat(rng, i), front_pole(rng, i)].map(Arc::new).into(),
        above: vec![Arc::new(leafy_bough(rng, i))],
        ..Kit::default()
    }
}

/// Wheat, or what winter leaves of it.
fn ripe(i: &Inks) -> Paint {
    match i.season {
        Season::Spring => i.turf.shade(0.16),
        Season::Winter => i.straw.shade(-0.18),
        _ => i.straw,
    }
}

fn wheat_wall(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    c.d.sway = Some((0.1, 1.8));
    let half = c.rng.range(2.1, 2.9);
    let h = c.rng.range(1.35, 1.80);
    let p = ripe(i);
    for (k, (w, up, t)) in [(1.0f32, 1.0f32, -0.26f32), (1.06, 0.82, -0.08), (0.94, 0.62, 0.08), (1.0, 0.44, 0.20)].into_iter().enumerate() {
        c.wheat([-half * w, half * w], h * up, 0.19, 0.11 * k as f32, p.shade(t));
    }
    if i.season == Season::Winter {
        c.drift(&[(-half, 0.16), (half, 0.2)], 0.16, 0.44);
    } else {
        for _ in 0..3 {
            // Poppies between the ears.
            let (x, y) = (c.off(half * 0.8), h * c.rng.range(0.42, 0.72));
            let l = star(0.10, 0.05, 5);
            c.d.on(lay(x, y), |d| {
                d.lay(&l, 0.40, i.leaf[0]);
            });
        }
    }
    Item::new(c.d, half).gap(0.4).bend(0.45).sink(0.15)
}

/// Stalks bound in the middle: a sharp waist, a crown of ears.
fn sheaf(c: &mut Cutter, x: f32, h: f32, z: f32) {
    let i = c.i;
    let w = h * 0.24;
    let straw = i.straw;
    let mut l: Vec<P> = vec![(x - w * 1.2, -0.1), (x - w * 0.5, 0.0), (x, -0.12), (x + w * 0.6, 0.0), (x + w * 1.2, -0.1), (x + w * 0.42, h * 0.52)];
    let n = 7;
    for k in 0..n {
        let t = 1.0 - 2.0 * (k as f32 + 0.5) / n as f32;
        let up = h * (1.0 - 0.16 * t * t) * c.rng.range(0.92, 1.06);
        l.push((x + t * w * 1.05 + w * 0.10, up - h * 0.13));
        l.push((x + t * w * 1.28, up));
        l.push((x + t * w * 1.0 - w * 0.12, up - h * 0.15));
        l.push((x + (t - 1.0 / n as f32) * w * 0.86, h * 0.72));
    }
    l.push((x - w * 0.42, h * 0.52));
    c.cut(&l, z, straw.of(Stuff::Bark));
    let inner: Vec<P> = l.iter().map(|p| (x + (p.0 - x) * 0.62, p.1 * 0.90 + 0.02)).collect();
    c.cut(&inner, z + 0.035, straw.shade(0.16).of(Stuff::Bark));
    c.cut(&[(x + w * 0.12, 0.02), (x + w * 0.82, 0.0), (x + w * 0.34, h * 0.50), (x + w * 0.08, h * 0.50)], z + 0.055, straw.shade(-0.26).of(Stuff::Bark));
    c.cut(&[(x - w * 0.50, h * 0.46), (x + w * 0.50, h * 0.48), (x + w * 0.52, h * 0.58), (x - w * 0.52, h * 0.56)], z + 0.08, i.beam);
    c.cut(&[(x + w * 0.10, h * 0.50), (x + w * 0.62, h * 0.30), (x + w * 0.42, h * 0.52)], z + 0.09, i.beam);
    c.drift(&[(x - w * 1.3, h * 0.84), (x, h * 0.98), (x + w * 1.3, h * 0.84)], 0.09, z + 0.10);
}

fn sheaves(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    for (k, (x, h)) in [(-0.62f32, 1.62f32), (0.60, 1.50), (0.0, 1.95), (-1.22, 1.20), (1.20, 1.28)].into_iter().enumerate() {
        let h = h * c.rng.range(0.90, 1.08);
        sheaf(&mut c, x, h, [0.0, 0.05, 0.15, 0.22, 0.26][k]);
    }
    c.crow(0.02, 1.86, 0.44, 1.0, 0.30, i.front);
    Item::new(c.d, 1.65).gap(0.9)
}

/// Somebody was put up to frighten the birds. It frightens everybody else.
fn scarecrow(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    let lean = c.off(0.12);
    let coat = i.cloth[1].shade(-0.12);
    c.on(lay(0.0, 0.0).turn(lean), |c| {
        c.beam((0.0, -0.5), (0.02, 2.75), 0.12, 0.0, i.beam);
        c.beam((-1.10, 1.86), (1.12, 2.02), 0.10, 0.02, i.beam);
        // The coat ends in rags, with holes in it.
        let mut l: Vec<P> = vec![(-0.30, 2.14), (-1.00, 1.96), (-1.06, 1.60), (-0.92, 1.72), (-0.84, 1.46), (-0.70, 1.70), (-0.40, 1.62)];
        for k in 0..6 {
            let x = lerp(-0.52, 0.52, k as f32 / 5.0);
            l.extend([(x - 0.06, 0.52 + c.rng.range(0.0, 0.34)), (x + 0.05, 0.92 + c.rng.range(0.0, 0.14))]);
        }
        l.extend([(0.40, 1.64), (0.72, 1.82), (0.88, 1.50), (0.96, 1.84), (1.08, 1.70), (1.02, 2.10), (0.30, 2.18)]);
        c.d.lay_open(&poly(&l), &[poly(&[(-0.24, 0.98), (-0.12, 1.06), (-0.16, 1.24), (-0.28, 1.14)])], 0.05, coat);
        c.cut(&[(0.02, 2.16), (0.34, 2.14), (0.34, 1.6), (0.46, 0.92), (0.24, 1.06), (0.10, 0.86)], 0.07, coat.shade(-0.26).tilt(0.4, 0.0));
        c.cut(&[(-0.36, 1.40), (0.38, 1.44), (0.37, 1.53), (-0.35, 1.49)], 0.09, i.straw);
        for (x, y) in [(-0.05f32, 1.88f32), (-0.06, 1.68), (-0.08, 1.22)] {
            c.cut(&[(x - 0.035, y), (x, y - 0.035), (x + 0.035, y), (x, y + 0.035)], 0.10, i.bone);
        }
        // Hands of straw.
        for s in [-1.0f32, 1.0] {
            for k in 0..4 {
                let a = -0.5 + 0.34 * k as f32;
                c.on(lay(s * 1.04, 1.92 + s * 0.07).turn(s * a), |c| c.cut(&[(0.0, -0.025), (s * 0.34, 0.0), (0.0, 0.025)], 0.03 + 0.008 * k as f32, i.straw));
            }
        }
        // A head of sackcloth that glows inside, under a broken hat.
        c.cut(&[(-0.20, 2.16), (0.0, 2.08), (0.20, 2.18), (0.27, 2.44), (0.18, 2.70), (-0.18, 2.70), (-0.27, 2.42)], 0.10, i.straw.shade(-0.06).of(Stuff::Cloth));
        for s in [-1.0f32, 1.0] {
            c.cut(&[(s * 0.05, 2.42), (s * 0.19, 2.52), (s * 0.17, 2.42)], 0.125, i.hot.glow(1.0));
        }
        // No mouth: only the seam with which the sack was closed, from the hat to the neck.
        c.beam((0.05, 2.66), (-0.05, 2.11), 0.030, 0.12, i.beam);
        for y in [2.18f32, 2.27, 2.36] {
            c.beam((-0.13, y - 0.02), (0.08, y + 0.02), 0.028, 0.135, i.beam);
        }
        c.cut(&[(-0.50, 2.60), (-0.10, 2.68), (0.46, 2.56), (0.24, 2.74), (0.16, 3.08), (0.32, 3.26), (0.02, 3.18), (-0.16, 2.80)], 0.15, i.beam.shade(0.06).of(Stuff::Crumpled));
        c.cut(&[(-0.15, 2.74), (0.22, 2.72), (0.20, 2.81), (-0.14, 2.83)], 0.17, i.cloth[2]);
        c.drift(&[(-0.44, 2.66), (0.40, 2.62)], 0.08, 0.19);
    });
    c.crow(0.84, 2.02, 0.48, 1.0, 0.12, i.front);
    c.wheat([-0.8, 0.8], 0.62, 0.20, 0.16, ripe(i).shade(0.05));
    Item::new(c.d, 1.15).lamp(0.0, 2.3, 1.6, i.lamp(0.6)).bend(0.3)
}

fn lonely_tree(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let (h, lean) = (c.rng.range(4.0, 5.2), c.rng.range(0.7, 1.5));
    let tips = c.tree(h, lean, h * 0.095, i.beam);
    if i.season != Season::Winter {
        c.foliage(&tips, h * 0.095, 0.12);
    }
    let t = tips[2 % tips.len()];
    c.crow(t.0, t.1, 0.44, -1.0, 0.36, i.front);
    Item::new(c.d, h * 0.36).sink(0.1).bend(0.3)
}

/// A barn with a wide door: hay inside, a lamp, and a skull that keeps thieves away.
fn barn(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let (half, wall) = (1.72, 1.95);
    let up = c.rng.range(2.3, 2.8);
    c.cut(&[(-half, -0.6), (half, -0.6), (half, wall), (-half, wall)], 0.0, i.dark);
    c.planks([-half, half], 13, 0.012, i.plank.shade(-0.08), 0.0, |_| -0.4, |_| wall);
    gable(&mut c, Style::Stilts, 0.0, wall - 0.05, half, 0.0, up, 0.04);
    c.beam((-half - 0.05, wall), (half + 0.05, wall), 0.16, 0.12, i.beam);
    // The door stands open: hay and lamplight.
    c.cut(&[(-0.86, -0.2), (0.86, -0.2), (0.86, 1.66), (-0.86, 1.66)], 0.06, i.glow.shade(-0.35).glow(0.35));
    let hay = teeth(&poly(&[(-0.84, -0.2), (0.84, -0.2), (0.84, 0.52), (0.42, 0.90), (-0.10, 0.74), (-0.52, 1.02), (-0.84, 0.70)]), 0.14, 0.08, 0.02, c.rng);
    c.d.lay(&hay, 0.08, i.straw.shade(-0.10));
    c.lantern(0.10, 1.66, 0.62, 0.12);
    for s in [-1.0f32, 1.0] {
        let (a, b) = (s * 0.88, s * 1.62);
        c.planks([a.min(b), a.max(b)], 3, 0.13, i.plank.shade(0.06), 0.0, |_| -0.1, |_| 1.72);
        c.beam((a, 0.05), (b, 1.60), 0.10, 0.17, i.beam);
        c.beam((a, 1.60), (b, 0.05), 0.10, 0.185, i.beam);
        c.beam((s * 0.88, -0.2), (s * 0.88, 1.76), 0.13, 0.15, i.beam);
    }
    c.beam((-1.0, 1.74), (1.0, 1.74), 0.15, 0.20, i.beam);
    c.skull(lay(0.0, wall + 0.34).size(0.46).z(0.24), false);
    c.antlers(lay(0.0, wall + 0.52).size(0.70).z(0.22), 3);
    sheaf(&mut c, half + 0.12, 1.25, 0.22);
    let (lean, h) = (c.off(0.24), wall + up);
    let d = settle(c.d, rng, 2.2, h, lean, 0.0);
    Item::new(d, 2.05).lamp(0.0, 1.1, 3.4, i.lamp(1.1)).sink(0.12).hop(0.5)
}

fn crow_poles(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    for (k, x) in [-1.0f32, -0.15, 0.85].into_iter().enumerate() {
        let (h, t) = (c.rng.range(1.7, 2.9), c.off(0.24));
        c.limb(&[(x, -0.5), (x + t * 0.3 + 0.05, h * 0.5), (x + t, h)], 0.13, 0.07, 0.05 * k as f32, i.beam);
        c.cut(&[(x + t * 0.7 - 0.02, h * 0.72), (x + t * 0.7 + 0.03, h * 0.66), (x + t * 0.7 + 0.42, h * 0.84)], 0.05 * k as f32 - 0.01, i.beam);
        if k == 1 {
            c.skull(lay(x + t, h + 0.05).size(0.46).z(0.12), false);
        } else {
            c.crow(x + t, h - 0.02, 0.52, if k == 0 { 1.0 } else { -1.0 }, 0.05 * k as f32 + 0.03, i.front);
        }
        if k < 2 {
            c.rope((x + t, h * 0.92), (x + 0.9, 1.6), 0.18, 0.03, 0.0, i.straw.shade(-0.3));
        }
    }
    c.wheat([-1.4, 1.4], 0.70, 0.22, 0.18, ripe(i).shade(-0.05));
    Item::new(c.d, 1.4).bend(0.2)
}

fn wheat_tuft(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.d.sway = Some((0.05, 1.1));
    let half = c.rng.range(0.7, 1.15);
    let h = c.rng.range(0.70, 0.98);
    c.wheat([-half, half], h, 0.17, 0.0, ripe(i).shade(-0.12));
    c.wheat([-half * 0.94, half * 0.9], h * 0.68, 0.17, 0.09, ripe(i).shade(0.14));
    Item::new(c.d, half).gap(0.7).bend(0.4).sink(0.06)
}

/// It lies where the horse was unhitched.
fn plough(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.limb(&[(-1.15, 0.66), (-0.40, 0.44), (0.35, 0.46), (1.10, 0.62)], 0.13, 0.09, 0.0, i.beam);
    for s in [0.0f32, 0.16] {
        c.limb(&[(0.62 - s, 0.40), (1.04 - s, 0.72), (1.34 - s, 1.02), (1.52 - s, 1.02)], 0.075, 0.06, 0.03 + s * 0.2, i.plank);
    }
    c.cut(&[(-0.18, 0.44), (0.22, 0.46), (0.36, 0.20), (0.10, -0.10), (-0.58, -0.14), (-0.26, 0.10)], 0.05, i.iron);
    c.cut(&[(-0.06, 0.40), (0.18, 0.40), (0.26, 0.18), (0.04, -0.02), (-0.16, 0.12)], 0.07, i.steel);
    c.beam((-0.66, 0.50), (-0.60, -0.06), 0.06, 0.04, i.iron);
    c.wheel(lay(-0.98, 0.30).z(0.06), 0.34);
    c.heap(&[(-1.3, 0.0), (0.0, 0.05), (1.0, 0.0)], 0.12, 0.13, i.plank.of(Stuff::Crumpled).shade(-0.25));
    c.drift(&[(-0.9, 0.62), (0.2, 0.52), (0.9, 0.62)], 0.08, 0.10);
    Item::new(c.d, 1.35).gap(2.2).hop(0.5)
}

fn sheaf_and_scythe(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    sheaf(&mut c, -0.18, 1.06, 0.0);
    c.limb(&[(0.74, -0.1), (0.48, 0.52), (0.36, 1.10)], 0.055, 0.045, 0.13, i.plank);
    c.cut(&[(0.36, 1.08), (0.30, 1.14), (-0.12, 1.14), (-0.62, 0.92), (-0.16, 1.02), (0.30, 1.02)], 0.15, i.steel);
    c.cut(&[(0.52, 0.56), (0.70, 0.62), (0.68, 0.67), (0.50, 0.62)], 0.15, i.beam);
    Item::new(c.d, 0.75).gap(1.8).hop(0.6)
}

/// A stone at the edge of a field, and an axe somebody forgot.
fn field_stone(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.boulder(-0.30, -0.1, 0.40, 0.92, 0.0, i.stone);
    c.boulder(0.36, -0.1, 0.42, 0.48, 0.06, i.stone.shade(-0.12));
    axe(&mut c, lay(0.40, 0.34).turn(-0.5).size(0.72).z(0.12));
    if i.snow.is_none() {
        c.heap(&[(-0.62, 0.50), (-0.34, 0.80)], 0.07, 0.07, i.leaf[1]);
    }
    Item::new(c.d, 0.8).gap(2.4).hop(0.4)
}

fn far_sheaves(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    for (k, x) in [-1.0f32, -0.2, 0.7].into_iter().enumerate() {
        let h = c.rng.range(0.75, 1.05);
        c.cut(&[(x - 0.24, -0.3), (x + 0.24, -0.3), (x + 0.08, h * 0.52), (x + 0.24, h * 0.86), (x + 0.13, h * 0.80), (x + 0.10, h * 1.02), (x, h * 0.86), (x - 0.08, h * 1.08), (x - 0.13, h * 0.82), (x - 0.25, h * 0.92), (x - 0.08, h * 0.52)], 0.04 * (k % 2) as f32, i.straw);
        c.slab(x, h * 0.47, 0.20, 0.10, 0.05 + 0.04 * (k % 2) as f32, i.beam);
    }
    Item::new(c.d, 1.2).gap(1.0).sink(0.1)
}

fn far_wheat(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    c.wheat([-1.3, 1.3], 0.62, 0.30, 0.0, ripe(i).shade(-0.05));
    c.wheat([-1.2, 1.25], 0.40, 0.34, 0.05, ripe(i).shade(0.12));
    Item::new(c.d, 1.3).gap(0.6).sink(0.05)
}

fn far_mill(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    c.cut(&[(-0.62, -0.5), (0.0, -0.5), (0.0, 1.8), (-0.40, 1.8)], 0.0, i.plank);
    c.cut(&[(0.0, -0.5), (0.62, -0.5), (0.40, 1.8), (0.0, 1.8)], 0.004, i.plank.shade(-0.28).tilt(0.4, 0.0));
    c.cut(&[(-0.58, 1.72), (0.58, 1.72), (0.0, 2.62)], 0.04, i.roof);
    c.slab(-0.05, 0.72, 0.24, 0.34, 0.03, i.glow);
    let turn = c.rng.range(0.1, 1.4);
    c.on(lay(0.0, 1.86).turn(turn).z(0.08), |c| {
        for k in 0..4 {
            c.on(lay(0.0, 0.0).turn(k as f32 * std::f32::consts::FRAC_PI_2), |c| {
                c.cut(&[(-0.04, 0.0), (0.04, 0.0), (0.04, 0.36), (0.26, 0.40), (0.24, 1.22), (-0.04, 1.26)], 0.01 * k as f32, i.wall);
            });
        }
    });
    Item::new(c.d, 1.2).gap(2.4).sink(0.1)
}

fn far_tree(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    let h = c.rng.range(1.5, 2.1);
    let bark = i.beam;
    c.limb(&[(0.0, -0.4), (0.06, h * 0.4), (0.0, h * 0.9)], 0.16, 0.03, 0.0, bark);
    for (y, x) in [(0.42f32, 0.62f32), (0.50, -0.58), (0.66, 0.40)] {
        c.cut(&[(0.0, h * y - 0.05), (0.02, h * y + 0.06), (x * h * 0.5, h * (y + 0.30))], -0.01, bark);
    }
    if i.season != Season::Winter {
        for (k, (x, y, r)) in [(-0.40f32, 0.86f32, 0.42f32), (0.40, 0.82, 0.40), (0.02, 1.10, 0.48)].into_iter().enumerate() {
            let l = teeth(&blob(c.rng, r * h * 0.52, r * h * 0.40, 6, 0.14), 0.24, 0.09, 0.0, c.rng);
            c.d.on(lay(x * h * 0.5, y * h * 0.86), |d| {
                d.lay(&l, 0.03 + 0.03 * k as f32, i.leaf[k]);
            });
        }
    }
    Item::new(c.d, 0.75).gap(1.4).sink(0.1)
}

fn front_wheat(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.5);
    c.d.sway = Some((0.0, 1.0));
    c.wheat([-1.3, 1.3], 0.78, 0.30, -0.05, i.front.shade(0.03));
    Item::new(c.d, 1.6).gap(7.0).sink(0.0).hop(0.0).bend(0.4)
}

fn front_pole(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.3);
    c.beam((-0.32, -0.5), (-0.20, 0.50), 0.13, -0.05, i.front);
    c.beam((0.52, -0.5), (0.44, 0.34), 0.12, -0.05, i.front);
    c.beam((-0.9, 0.10), (0.95, 0.20), 0.09, -0.03, i.front.shade(0.05));
    c.crow(-0.20, 0.46, 0.60, 1.0, -0.02, i.front.shade(0.03));
    Item::new(c.d, 1.3).gap(9.0).sink(0.0).hop(0.0)
}

/// A branch that hangs into the picture.
pub fn leafy_bough(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let side = if c.rng.chance(0.5) { 1.0 } else { -1.0 };
    let tips = c.bough(side, i.front.shade(0.04));
    if i.season != Season::Winter {
        for (k, (x, y)) in tips.iter().enumerate() {
            for m in 0..2 {
                let (s, a, dx) = (c.rng.range(0.13, 0.24), c.rng.range(-2.4, -0.7), c.off(0.12));
                let paint = i.leaf[(k + m) % 3].shade(-0.34);
                c.on(lay(x + dx, *y).turn(a).z(0.03 + 0.012 * m as f32), |c| c.cut(&[(0.0, 0.0), (s * 0.5, -s * 0.36), (s * 1.5, 0.0), (s * 0.5, s * 0.36)], 0.0, paint));
            }
        }
    }
    Item::new(c.d, 2.6).gap(15.0).sink(0.0).hop(0.0).bend(0.2)
}

// ---------------------------------------------------------------- after the fire

pub fn burnt(i: &Inks, rng: &mut Rng) -> Kit {
    Kit {
        near: [
            bones_of_a_house(rng, i).often(1.4),
            broken_wall(rng, i).often(1.3),
            lone_chimney(rng, i).often(1.0),
            black_tree(rng, i).often(1.6).gap(0.9),
            black_tree(rng, i).often(1.2).gap(0.9),
            fallen_tower(rng, i).often(0.6).gap(1.6),
            smoking_heap(rng, i).often(1.0),
        ]
        .map(Arc::new)
        .into(),
        side: [ash_heap(rng, i).often(1.4), black_fence(rng, i).often(1.4), lost_wheel(rng, i), last_stand(rng, i).often(0.8)].map(Arc::new).into(),
        hill: [far_ruin(rng, i).often(1.2), far_ruin(rng, i).often(1.0), far_black_tree(rng, i).often(2.0), far_black_firs(rng, i).often(1.2)].map(Arc::new).into(),
        front: [front_beams(rng, i), front_snag(rng, i)].map(Arc::new).into(),
        above: vec![Arc::new(black_bough(rng, i))],
        ..Kit::default()
    }
}

/// Everything that burnt has this colour, and a thin red line where it was cut.
fn soot(i: &Inks) -> Paint {
    Paint { edge: i.hot.low, ..Paint::fade(i.coal.shade(0.16).top, i.coal.top) }.of(Stuff::Bark)
}

/// A gable without walls; the sky looks through.
fn bones_of_a_house(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let (half, wall, peak) = (1.62, c.rng.range(1.8, 2.2), c.rng.range(4.0, 4.7));
    // The back of the house, torn to pieces by the heat.
    c.cut(&[(-half, -0.4), (half, -0.4), (half - 0.05, 0.92), (1.18, 1.24), (0.92, 0.80), (0.58, 1.66), (0.30, 1.30), (-0.05, 2.04), (-0.34, 1.52), (-0.72, 2.46), (-0.98, 1.92), (-1.30, 2.30), (-half, 1.78)], -0.14, soot(i));
    c.masonry([-0.2, 0.56], 2, 0.42, -0.10, i.stone.shade(-0.34), |_| -half, |_| half);
    c.cut(&[(-0.92, 0.70), (-0.38, 0.70), (-0.40, 1.42), (-0.90, 1.44)], -0.10, i.hot.shade(-0.30).glow(0.55));
    singe(&mut c, (-0.66, 0.66), (-0.62, 1.46), 0.06, -0.08);
    for (x, h) in [(-half, wall + 0.2), (-0.52, wall + 0.5), (0.60, wall), (half, wall - 0.5)] {
        singe(&mut c, (x, -0.4), (x + 0.02, h), 0.17, 0.0);
    }
    singe(&mut c, (-half - 0.15, wall), (0.95, wall - 0.08), 0.16, 0.04);
    singe(&mut c, (0.70, wall - 0.10), (half + 0.20, wall - 0.85), 0.15, 0.03);
    singe(&mut c, (-half - 0.42, wall - 0.42), (0.16, peak), 0.18, 0.09);
    singe(&mut c, (half + 0.10, wall - 0.05), (0.42, peak - 1.15), 0.18, 0.07);
    singe(&mut c, (-0.98, lerp(wall, peak, 0.42)), (0.72, lerp(wall, peak, 0.40)), 0.12, 0.05);
    for t in [0.24f32, 0.62] {
        // Rafters behind each other, each a little shorter.
        singe(&mut c, (-half - 0.30 + t * 0.5, wall - 0.3), (0.10 + t, peak - 0.5 - t), 0.11, -0.05 - 0.04 * t);
    }
    let l = [(-1.62f32, 2.02f32), (-1.36, 1.74), (-1.22, 1.98), (-1.08, 1.80), (-0.86, 2.60), (-0.98, 2.98), (-1.20, 2.62)];
    c.cut(&l, 0.06, i.roof.shade(-0.55));
    ashes(&mut c, 0.0, half + 0.25, 0.34, 0.14);
    singe(&mut c, (0.2, 0.02), (1.95, 0.62), 0.15, 0.18);
    singe(&mut c, (-1.9, 0.10), (-0.6, 0.36), 0.14, 0.19);
    c.drift(&[(-1.7, 0.40), (-0.5, 0.46)], 0.10, 0.24);
    let lean = c.off(0.30);
    let d = settle(c.d, rng, 2.2, peak, lean, 0.0);
    Item::new(d, 1.95).fire(-0.10, 0.20, 0.74).fire(1.10, 0.14, 0.42).smoke(0.35, 2.3, 0.95).lamp(0.0, 0.8, 4.4, i.lamp(1.6)).sink(0.12).hop(0.4).gap(1.2)
}

/// Ash with sparks in it, `half` to both sides.
fn ashes(c: &mut Cutter, x: f32, half: f32, h: f32, z: f32) {
    let i = c.i;
    let ash = Paint::fade(i.stone.shade(-0.18).top, i.coal.shade(0.10).top).of(Stuff::Rough);
    let mut l: Vec<P> = vec![(x - half, -0.4), (x + half, -0.4)];
    for k in 0..=9 {
        let t = k as f32 / 9.0;
        l.push((lerp(x + half, x - half, t), h * (t * std::f32::consts::PI).sin().max(0.0) * c.rng.range(0.7, 1.25) + if k % 2 == 0 { 0.04 } else { -0.02 }));
    }
    c.cut(&l, z, ash);
    for k in 0..(half * 5.0) as usize {
        let (px, s) = (x + c.off(half * 0.85), c.rng.range(0.025, 0.055));
        let y = h * c.rng.range(0.05, 0.75);
        c.cut(&[(px - s, y), (px + s * 0.4, y - s * 0.5), (px + s, y + s * 0.4), (px - s * 0.2, y + s)], z + 0.02 + 0.006 * (k % 4) as f32, i.hot);
    }
}

fn broken_wall(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let half = c.rng.range(1.5, 1.95);
    let salt = c.rng.range(0.0, 50.0);
    // High on one side; it falls away in steps, as walls do.
    let top = move |x: f32| {
        let t = ((x + half) / (2.0 * half)).clamp(0.0, 1.0);
        (2.7 * (1.0 - t).powf(0.75) + 0.42 + 0.26 * ((x * 5.0 + salt).sin())).max(0.35)
    };
    let mut l: Vec<P> = vec![(-half, -0.5), (half, -0.5)];
    for k in 0..=11 {
        let x = lerp(half, -half, k as f32 / 11.0);
        l.push((x, top(x) + 0.04));
        l.push((x - half * 0.09, top(x) - 0.10));
    }
    c.cut(&l, 0.0, soot(i));
    for r in 0..9 {
        let y = [0.33 * r as f32 - 0.2, 0.33 * r as f32 + 0.13];
        // As far as the wall is still high enough.
        let mut end = -half;
        while end < half && top(end) > y[1] - 0.02 {
            end += 0.08;
        }
        if end > -half + 0.4 {
            c.masonry(y, 1, 0.46, 0.025, i.stone.shade(-0.30 + 0.03 * r as f32), move |_| -half - 0.03, move |_| end);
        }
    }
    // A window that glows from behind.
    let x = -half * 0.42;
    c.cut(&[(x - 0.40, 0.92), (x + 0.40, 0.92), (x + 0.40, 1.62), (x, 2.16), (x - 0.40, 1.62)], 0.07, i.rock.shade(-0.40));
    c.cut(&[(x - 0.28, 1.0), (x + 0.28, 1.0), (x + 0.28, 1.58), (x, 1.98), (x - 0.28, 1.58)], 0.09, i.hot.shade(-0.18).glow(0.70));
    singe(&mut c, (x - 0.02, 0.96), (x + 0.03, 1.92), 0.06, 0.11);
    singe(&mut c, (x - 0.30, 1.42), (x + 0.10, 1.34), 0.06, 0.12);
    singe(&mut c, (-half + 0.3, 2.3), (half * 0.72, 0.10), 0.16, 0.14);
    ashes(&mut c, 0.2, half + 0.2, 0.30, 0.18);
    c.drift(&[(-half, top(-half) + 0.05), (-half * 0.4, top(-half * 0.4) + 0.05)], 0.12, 0.10);
    Item::new(c.d, half + 0.15).fire(half * 0.45, 0.16, 0.52).smoke(x, 2.4, 0.7).lamp(x, 1.2, 3.8, i.lamp(1.3)).sink(0.12).hop(0.4)
}

fn lone_chimney(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let h = c.rng.range(3.4, 4.4);
    c.chimney(0.0, [1.3, h], 0.66, 0.0);
    c.cut(&[(-0.92, -0.5), (0.92, -0.5), (0.86, 1.16), (0.42, 1.62), (-0.42, 1.62), (-0.86, 1.16)], 0.02, i.rock.shade(-0.36));
    c.masonry([-0.2, 1.52], 6, 0.40, 0.045, i.stone.shade(-0.20), |_| -0.92, |_| 0.92);
    c.cut(&[(-0.46, -0.1), (0.46, -0.1), (0.46, 0.66), (0.0, 1.02), (-0.46, 0.66)], 0.10, i.dark);
    c.cut(&[(-0.38, -0.1), (0.38, -0.1), (0.24, 0.26), (0.08, 0.16), (-0.06, 0.40), (-0.20, 0.18)], 0.12, i.hot);
    c.arch((0.0, 0.62), 0.50, 0.17, 7, [0.0, std::f32::consts::PI], 0.13, i.stone.shade(-0.06));
    // The kettle still hangs there.
    c.chain((0.0, 0.98), (0.0, 0.62), 0.0, 0.11, 0.14);
    c.cut(&[(-0.17, 0.60), (-0.14, 0.38), (0.14, 0.38), (0.17, 0.60)], 0.16, i.iron);
    singe(&mut c, (-1.55, 0.0), (-0.42, 2.0), 0.15, 0.16);
    singe(&mut c, (0.52, 1.9), (1.75, 0.05), 0.15, 0.17);
    ashes(&mut c, 0.0, 1.55, 0.26, 0.20);
    Item::new(c.d, 1.55).smoke(0.0, h + 0.4, 0.85).fire(-0.95, 0.14, 0.40).lamp(0.0, 0.6, 3.6, i.lamp(1.3)).sink(0.12).hop(0.4)
}

fn black_tree(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let (h, lean) = (c.rng.range(3.6, 5.4), c.off(1.0));
    let tips = c.tree(h, lean, h * 0.10, soot(i));
    // It still glows at some ends and in the cracks of the trunk.
    for (k, (x, y)) in tips.iter().enumerate() {
        if k % 3 == 1 {
            let s = 0.075;
            c.cut(&[(x - s, *y), (x + s * 0.2, y - s * 0.8), (x + s, y + s * 0.3), (*x, y + s * 1.4)], 0.09, i.hot.glow(0.9));
        }
    }
    for k in 0..4 {
        let t = 0.10 + 0.13 * k as f32;
        let (x, y, w) = (lean * t * t + c.off(0.05), h * t, h * 0.014);
        c.cut(&[(x - w, y), (x + w * 0.6, y + w * 2.6), (x + w * 0.2, y + w * 7.0), (x - w * 0.7, y + w * 3.2)], 0.11, i.hot);
    }
    let end = tips[4 % tips.len()];
    Item::new(c.d, h * 0.30).smoke(end.0, end.1, 0.42).sink(0.1).hop(0.4).bend(0.10)
}

/// A watchtower that broke in the middle.
fn fallen_tower(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    for s in [-1.0f32, 1.0] {
        singe(&mut c, (s * 1.02, -0.5), (s * 0.80, if s < 0.0 { 3.5 } else { 2.5 }), 0.19, 0.05);
        singe(&mut c, (s * 0.84, -0.3), (s * 0.68, if s < 0.0 { 2.4 } else { 3.1 }), 0.14, -0.10);
    }
    for (y, k) in [(0.1f32, 1.0f32), (1.2, -1.0)] {
        singe(&mut c, (-1.0 * k, y), (0.88 * k, y + 1.05), 0.12, 0.0);
        singe(&mut c, (1.0 * k, y), (-0.88 * k, y + 1.05), 0.12, 0.02);
        singe(&mut c, (-1.05, y + 1.08), (1.02, y + 1.02), 0.12, 0.08);
    }
    // The room at the top hangs over, and its roof has slipped.
    c.on(lay(-0.42, 3.35).turn(0.42).z(0.10), |c| {
        c.cut(&[(-1.0, 0.0), (1.05, 0.0), (0.98, 1.0), (0.64, 0.72), (0.42, 1.36), (0.10, 0.90), (-0.30, 1.50), (-0.52, 1.10), (-0.96, 1.42)], 0.0, soot(i));
        c.cut(&[(-0.60, 0.30), (0.34, 0.30), (0.20, 0.74), (-0.10, 0.62), (-0.40, 0.92)], 0.02, i.hot.shade(-0.22).glow(0.60));
        c.planks([-1.1, 0.7], 6, 0.04, i.plank.shade(-0.60), 0.18, |_| -0.14, |_| 0.44);
        singe(c, (-1.25, 0.0), (1.25, 0.02), 0.17, 0.07);
        singe(c, (-0.98, 0.0), (-0.92, 1.70), 0.13, 0.06);
        singe(c, (-1.35, 1.42), (0.12, 2.42), 0.14, 0.09);
        c.cut(&[(-1.20, 1.36), (-0.86, 1.20), (-0.70, 1.52), (-0.42, 1.48), (0.02, 2.22), (-0.10, 2.40)], 0.07, i.roof.shade(-0.52));
    });
    singe(&mut c, (0.70, 0.05), (2.02, 1.70), 0.15, 0.12);
    ashes(&mut c, 0.1, 1.7, 0.30, 0.16);
    c.skull(lay(1.28, 0.26).size(0.34).turn(-0.3).z(0.24), false);
    Item::new(c.d, 1.8).fire(-0.95, 3.75, 0.55).fire(0.40, 0.18, 0.46).smoke(-1.2, 4.7, 0.95).lamp(-0.6, 3.2, 4.4, i.lamp(1.3)).sink(0.12).hop(0.4)
}

fn smoking_heap(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    ashes(&mut c, 0.0, 1.5, 0.72, 0.0);
    for (k, (a, b)) in [((-1.62f32, 0.05f32), (0.62f32, 1.46f32)), ((1.60, 0.02), (-0.52, 1.72)), ((-0.92, -0.1), (-0.10, 1.96)), ((-0.30, -0.1), (1.42, 0.98)), ((0.56, -0.1), (0.24, 1.36))].into_iter().enumerate() {
        singe(&mut c, a, b, 0.17, 0.05 + 0.045 * k as f32);
    }
    c.on(lay(-0.98, 0.42).turn(0.5).z(0.28), |c| c.wheel(lay(0.0, 0.0), 0.44));
    c.cut(&[(0.72, 0.0), (1.22, -0.05), (1.34, 0.66), (1.12, 0.86), (0.98, 0.62), (0.80, 0.74)], 0.27, i.iron.shade(-0.2));
    ashes(&mut c, 0.2, 1.3, 0.24, 0.31);
    Item::new(c.d, 1.6).fire(0.15, 0.62, 0.95).fire(-0.62, 0.30, 0.46).smoke(0.1, 1.7, 1.15).lamp(0.1, 1.2, 4.8, i.lamp(1.9)).sink(0.1).hop(0.5)
}

fn ash_heap(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    ashes(&mut c, 0.0, 0.85, 0.42, 0.0);
    singe(&mut c, (-0.72, 0.05), (0.30, 0.66), 0.10, 0.05);
    singe(&mut c, (0.70, 0.02), (-0.12, 0.52), 0.10, 0.08);
    Item::new(c.d, 0.85).gap(1.8).fire(0.05, 0.30, 0.34).lamp(0.0, 0.4, 2.0, i.lamp(0.9)).hop(0.5)
}

fn black_fence(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let half = 1.1;
    singe(&mut c, (-half, 0.30), (half * 0.9, 0.20), 0.08, 0.0);
    singe(&mut c, (-half, 0.62), (0.10, 0.70), 0.08, 0.0);
    for k in 0..7 {
        let x = lerp(-half, half, k as f32 / 6.0);
        let (h, t) = (c.rng.range(0.34, 0.98), c.off(0.12));
        c.cut(&[(x - 0.07, -0.4), (x + 0.07, -0.4), (x + 0.07 + t, h - 0.10), (x + 0.02 + t, h - 0.22), (x + t - 0.02, h), (x - 0.07 + t, h - 0.16)], 0.03, soot(i));
        if k % 3 == 1 {
            c.cut(&[(x + t - 0.03, h - 0.02), (x + t + 0.03, h - 0.08), (x + t, h + 0.06)], 0.045, i.hot);
        }
    }
    c.heap(&[(-half, 0.0), (half, 0.0)], 0.10, 0.06, i.stone.shade(-0.35).of(Stuff::Rough));
    Item::new(c.d, half + 0.1).gap(1.6).hop(0.5)
}

fn lost_wheel(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.wheel(lay(-0.20, 0.42).turn(0.3).z(0.0), 0.52);
    singe(&mut c, (-0.95, 0.02), (0.85, 0.42), 0.12, 0.10);
    c.barrel(0.72, -0.08, 0.46, 0.58, 0.02);
    ashes(&mut c, 0.0, 1.0, 0.18, 0.13);
    Item::new(c.d, 1.05).gap(2.0).hop(0.5)
}

/// Somebody defended his door until the end.
fn last_stand(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.sword(lay(-0.12, -0.12).turn(0.12).size(1.22).z(0.0), i.cloth[0]);
    c.shield(lay(0.40, 0.32).size(0.72).turn(-0.35).z(0.06), 2, i.cloth[0]);
    c.helmet(lay(-0.60, -0.04).size(0.38).turn(0.3).z(0.08), 2);
    for (x, a) in [(0.62f32, -0.5f32), (0.22, 0.3), (-0.36, 0.5)] {
        c.arrow(lay(x, 0.05).turn(a).size(0.72).z(0.11), i.cloth[2]);
    }
    ashes(&mut c, 0.0, 0.95, 0.16, 0.13);
    Item::new(c.d, 0.95).gap(2.4).hop(0.5)
}

fn far_ruin(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    let p = soot(i);
    let j: [f32; 4] = std::array::from_fn(|_| c.rng.range(0.0, 0.35));
    c.cut(&[(-0.95, -0.4), (0.95, -0.4), (0.95, 0.42 + j[0]), (0.66, 0.30), (0.42, 0.90 + j[1]), (0.12, 0.58), (-0.22, 1.42 + j[2]), (-0.42, 1.02), (-0.70, 1.86 + j[3]), (-0.95, 1.10)], 0.0, p);
    for (x, y) in [(-0.62f32, 0.36f32), (0.05, 0.16)] {
        c.cut(&[(x - 0.13, y), (x + 0.13, y), (x + 0.12, y + 0.36), (x, y + 0.48), (x - 0.13, y + 0.34)], 0.03, i.hot.glow(0.7));
    }
    c.cut(&[(-1.18, 0.62), (-1.06, 0.56), (0.02, 1.98), (-0.05, 2.12)], 0.05, p);
    c.cut(&[(1.06, 0.16), (1.18, 0.24), (0.34, 1.36), (0.24, 1.28)], 0.04, p);
    c.slab(0.62, 0.3, 0.26, 1.35, -0.03, i.rock.shade(-0.3));
    Item::new(c.d, 1.15).gap(1.2).sink(0.1)
}

pub fn far_black_tree(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    let p = i.coal.shade(0.10);
    let h = c.rng.range(1.6, 2.6);
    let t = c.off(0.25);
    c.limb(&[(0.0, -0.4), (0.05, h * 0.4), (t, h)], 0.17, 0.01, 0.0, p);
    for (k, y) in [0.30f32, 0.42, 0.56, 0.68, 0.80].into_iter().enumerate() {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let l = h * (0.42 - 0.28 * y);
        let x = t * y * y;
        c.cut(&[(x, h * y - 0.04), (x, h * y + 0.05), (x + s * l * 0.6, h * y + l * 0.42), (x + s * l, h * y + l * 0.9), (x + s * l * 0.55, h * y + l * 0.30)], 0.01 * k as f32 - 0.02, p);
    }
    Item::new(c.d, 0.6).gap(0.7).sink(0.1)
}

/// Spruces without needles.
fn far_black_firs(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    let p = i.coal.shade(0.08);
    for x in [-0.55f32, 0.12, 0.70] {
        let h = c.rng.range(1.3, 2.3);
        let mut l: Vec<P> = vec![(x - 0.05, -0.4), (x + 0.05, -0.4)];
        for k in 0..4 {
            let (y, w) = (h * (0.30 + 0.17 * k as f32), h * (0.17 - 0.034 * k as f32));
            l.extend([(x + 0.03, y), (x + w, y - 0.08), (x + 0.03, y + 0.06)]);
        }
        l.push((x, h));
        for k in (0..4).rev() {
            let (y, w) = (h * (0.36 + 0.16 * k as f32), h * (0.17 - 0.034 * k as f32));
            l.extend([(x - 0.03, y + 0.06), (x - w, y - 0.08), (x - 0.03, y)]);
        }
        c.cut(&l, 0.0, p);
    }
    Item::new(c.d, 0.95).gap(0.8).sink(0.1)
}

fn front_beams(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.6);
    let p = i.front.shade(0.02);
    for (a, b) in [((-1.15f32, -0.3f32), (0.05f32, 0.82f32)), ((-0.35, -0.4), (0.92, 0.56)), ((1.25, -0.3), (0.42, 0.74))] {
        c.beam(a, b, 0.15, -0.05, p);
    }
    for (x, y) in [(-0.42f32, 0.36f32), (0.30, 0.12), (0.86, 0.22)] {
        c.cut(&[(x - 0.05, y), (x + 0.02, y - 0.03), (x + 0.07, y + 0.05), (x, y + 0.06)], -0.02, i.hot);
    }
    Item::new(c.d, 1.6).gap(8.0).sink(0.0).hop(0.0)
}

fn front_snag(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.3);
    let p = i.front.shade(0.02);
    c.limb(&[(-0.35, -0.6), (-0.22, 0.2), (0.08, 0.86)], 0.26, 0.02, -0.05, p);
    for (y, x, up) in [(0.06f32, 0.70f32, 0.42f32), (0.24, -0.92, 0.34), (0.42, 0.52, 0.34)] {
        c.cut(&[(-0.20, y - 0.06), (-0.14, y + 0.06), (x * 0.6, y + up * 0.5), (x, y + up)], -0.06, p);
    }
    c.crow(0.52, 0.60, 0.42, -1.0, -0.02, p);
    Item::new(c.d, 1.3).gap(9.0).sink(0.0).hop(0.0)
}

/// A bare branch in front of everything, with sparks at its ends.
fn black_bough(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let side = if c.rng.chance(0.5) { 1.0 } else { -1.0 };
    let tips = c.bough(side, i.front.shade(0.03));
    for (x, y) in tips.iter().step_by(4) {
        c.cut(&[(x - 0.05, *y), (*x, y - 0.06), (x + 0.05, y + 0.02), (*x, y + 0.08)], 0.02, i.hot);
    }
    Item::new(c.d, 2.6).gap(16.0).sink(0.0).hop(0.0).bend(0.1)
}
