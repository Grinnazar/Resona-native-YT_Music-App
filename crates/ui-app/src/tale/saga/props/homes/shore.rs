//! The end of the land: rows of cut waves, cliffs with a lighthouse, and what fishermen need.

use std::sync::Arc;

use egui::vec2;

use super::parts::{Cutter, Inks, Mark, P};
use super::travel::wreck_of;
use super::village::{Style, cottage, dragon_head, far_house, firs, hamlet, mound};
use crate::progress_bar::scene::rng::{Rng, lerp, mix_rgb};
use crate::tale::saga::paper::{Lay, Line, Paint, Stuff, curve, disc, hex, lay, poly, star, strip};
use crate::tale::saga::props::{Item, Kit};

pub fn kit(i: &Inks, rng: &mut Rng) -> Kit {
    Kit {
        near: [
            pier(rng, i).often(1.2),
            cottage(rng, i, Style::Stilts).often(0.9),
            nets(rng, i).often(1.2),
            fish_rack(rng, i).often(1.0),
            rocks(rng, i).often(1.3),
            beacon(rng, i).often(0.7).gap(1.6),
            boats_ashore(rng, i).often(0.9),
            reeds(rng, i).often(1.3),
            wreck_of(rng, i).often(0.3),
        ]
        .map(Arc::new)
        .into(),
        side: [low_reeds(rng, i).often(1.6), anchor(rng, i).often(0.8), catch(rng, i), stranded(rng, i).often(0.7), pebbles(rng, i).often(1.2)].map(Arc::new).into(),
        hill: [firs(rng, i), hamlet(rng, i, 2).often(0.6), far_rocks(rng, i)].map(Arc::new).into(),
        front: [front_reeds(rng, i), front_post(rng, i)].map(Arc::new).into(),
        wall: [
            [sea(rng, i, 0).often(1.4), sea(rng, i, 0), stacks(rng, i).often(0.8), ship(rng, i, 0).often(0.5)].map(Arc::new).into(),
            [sea(rng, i, 1).often(1.4), sea(rng, i, 1), lighthouse(rng, i).often(0.8), ship(rng, i, 1).often(0.6)].map(Arc::new).into(),
            [sea(rng, i, 2).often(1.4), sea(rng, i, 2), paper_boats(rng, i).often(1.0), reef(rng, i).often(0.7)].map(Arc::new).into(),
        ],
        above: vec![Arc::new(gulls(rng, i))],
        ..Kit::default()
    }
}

// ---------------------------------------------------------------- the sea

/// Half the width of one piece of the sea.
const WIDE: f32 = 4.2;

/// How high the water of every row stands and how high its waves are; the last row is the nearest one.
const ROWS: [(f32, f32); 3] = [(2.60, 0.24), (1.80, 0.36), (0.98, 0.50)];

/// Three sheets of waves behind each other. `z`: where the first of them stands.
fn water(c: &mut Cutter, row: usize, z: f32) {
    let i = c.i;
    let (top, h) = ROWS[row];
    let far = [0.26, 0.06, -0.12][row];
    for k in 0..3 {
        let n = (WIDE * 2.0 / (h * 2.3 + 0.35)).round() as usize;
        let w = WIDE * 2.0 / n as f32;
        let (shift, y) = (c.rng.range(0.0, 0.5) * w, top - (0.30 + h * 0.42) * k as f32);
        let p = i.water.shade(far + [0.06, -0.10, 0.0][k] - 0.05 * k as f32);
        let mut l: Vec<P> = vec![(-WIDE, -4.0), (-WIDE, y - 1.5), (-WIDE + 0.14, y - 0.9), (-WIDE + 0.10, y - 0.5)];
        let mut caps = Vec::new();
        for m in 0..=n {
            let x = -WIDE + w * m as f32 - shift;
            let up = h * c.rng.range(0.70, 1.20);
            // The back of the wave rises slowly, its crest falls over to the right.
            let q = |u: f32, v: f32| -> P { ((x + w * u).clamp(-WIDE + 0.32, WIDE - 0.32), y + up * v) };
            l.extend([q(0.02, 0.0), q(0.34, 0.26), q(0.62, 0.70), q(0.78, 1.0), q(1.02, 0.86), q(0.90, 0.66), q(0.88, 0.32)]);
            if x + w * 0.3 > -WIDE && x + w < WIDE {
                caps.push(vec![q(0.44, 0.44), q(0.62, 0.74), q(0.78, 1.05), q(1.03, 0.88), q(0.88, 0.80), q(0.80, 0.62), q(0.72, 0.72), q(0.62, 0.48)]);
            }
        }
        l.extend([(WIDE - 0.10, y - 0.5), (WIDE - 0.14, y - 0.9), (WIDE, y - 1.5), (WIDE, -4.0)]);
        let at = z + 0.14 * k as f32;
        c.cut(&l, at, p);
        for (m, cap) in caps.iter().enumerate() {
            if k < 2 || m % 2 == 0 {
                c.cut(cap, at + 0.025, i.foam.shade(-0.05 * k as f32));
            }
        }
        // Long light folds in the side of the water.
        for _ in 0..3 {
            let (x, s, d) = (c.rng.signed() * WIDE * 0.7, c.rng.range(0.6, 1.3), y - h * c.rng.range(0.25, 0.7));
            c.cut(&[(x - s, d), (x - s * 0.2, d + 0.07), (x + s, d + 0.01), (x + s * 0.1, d - 0.03)], at + 0.02, p.shade(0.14));
        }
    }
}

/// A row of the sea is moved up and down as a whole.
fn afloat(c: Cutter, row: usize) -> Item {
    Item::new(c.d, WIDE).bob([0.06, 0.09, 0.13][row]).sink(0.0).hop(0.0).bend(0.0)
}

fn sea(rng: &mut Rng, i: &Inks, row: usize) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    water(&mut c, row, 0.0);
    afloat(c, row)
}

/// Rocks that the sea has left standing, one of them with a gate through it.
fn stacks(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.020, rng, i);
    let base = ROWS[0].0 - 0.6;
    crag(&mut c, -1.9, base, 0.95, 3.4, -0.30);
    crag(&mut c, 0.35, base, 0.62, 2.2, -0.22);
    crag(&mut c, 2.2, base, 0.80, 2.7, -0.28);
    c.cut(&[(-1.1, base + 1.75), (-0.9, base + 2.45), (-0.2, base + 2.30), (0.42, base + 1.95), (0.30, base + 1.35), (-0.25, base + 1.62), (-0.80, base + 1.45)], -0.26, i.rock);
    water(&mut c, 0, 0.0);
    for (x, y) in [(-1.35f32, base + 3.5), (0.9, base + 3.2), (1.7, base + 3.9)] {
        gull(&mut c, lay(x, y).size(0.62).z(-0.05), 0.4);
    }
    afloat(c, 0)
}

/// A pointed rock of folded sheets.
fn crag(c: &mut Cutter, x: f32, y: f32, w: f32, h: f32, z: f32) {
    let i = c.i;
    let j: [f32; 6] = std::array::from_fn(|_| c.rng.signed() * 0.10);
    let (p, dim) = (i.stone.shade(-0.04), i.rock.shade(-0.14));
    let tip = (x + w * j[0] * 3.0, y + h);
    c.cut(&[(x - w * 1.15, y - 0.6), (x + w * 1.15, y - 0.6), (x + w * 0.92, y + h * 0.26), (x + w * 0.98, y + h * 0.38), (x + w * (0.56 + j[1]), y + h * 0.66), (x + w * 0.52, y + h * 0.80), tip, (x - w * 0.36, y + h * (0.84 + j[2] * 0.4)), (x - w * 0.52, y + h * 0.62), (x - w * (0.86 + j[3]), y + h * 0.44), (x - w * 0.88, y + h * 0.20)], z, p);
    c.cut(&[(x + w * 0.05, y - 0.6), (x + w * 1.10, y - 0.6), (x + w * 0.90, y + h * 0.26), (x + w * 0.95, y + h * 0.37), (x + w * (0.52 + j[1]), y + h * 0.64), (x + w * 0.48, y + h * 0.78), (tip.0, tip.1 - 0.02), (x + w * 0.06, y + h * 0.60), (x + w * 0.24, y + h * 0.34)], z + 0.03, dim.tilt(0.45, 0.05));
    c.cut(&[(x - w * 0.95, y - 0.4), (x - w * 0.30, y - 0.4), (x - w * 0.44, y + h * 0.24), (x - w * 0.24, y + h * 0.46), (x - w * 0.50, y + h * 0.56), (x - w * 0.76, y + h * 0.34)], z + 0.045, p.shade(0.14).tilt(-0.4, 0.05));
    c.drift(&[(x - w * 0.34, y + h * 0.84), tip, (x + w * 0.50, y + h * 0.80)], h * 0.045, z + 0.06);
}

/// The lighthouse on its cliff, red and white, the light that brings everybody home.
fn lighthouse(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.020, rng, i);
    let base = ROWS[1].0 - 1.0;
    let top = base + c.rng.range(2.3, 2.7);
    // The cliff: long folds from its edge down to the water.
    let edge: Vec<P> = [(-3.7f32, -2.6f32), (-3.3, -1.3), (-2.7, -1.1), (-2.3, -0.35), (-1.6, -0.18), (-0.9, 0.0), (0.1, 0.05), (0.9, -0.05), (1.5, -0.22), (2.0, -0.90), (2.6, -1.05), (3.1, -2.0), (3.7, -2.5)].iter().map(|p| (p.0, top + p.1 + c.rng.signed() * 0.07)).collect();
    let mut l: Vec<P> = edge.iter().rev().copied().collect();
    l.extend([(-3.9, -1.0), (3.9, -1.0)]);
    c.cut(&l, -0.70, i.rock.shade(-0.18));
    // Gold on one side, dark on the other, as if the sun had only reached half of it.
    let folds = edge.len() - 1;
    let fold = |k: usize| {
        let light = k % 2 == 0;
        let tint = [i.leaf[2], i.leaf[1], i.roof][k * 3 / folds];
        let rock = if light { i.stone.shade(0.12) } else { i.rock.shade(-0.04) };
        Paint::fade(mix_rgb(rock.top, tint.top, 0.55), mix_rgb(rock.low, tint.low, 0.40)).of(Stuff::Crumpled).shade(if light { 0.06 } else { -0.16 }).tilt(if light { -0.45 } else { 0.45 }, 0.0)
    };
    for (k, e) in edge.windows(2).enumerate() {
        let (a, b) = (e[0], e[1]);
        let (j, d) = (c.rng.signed() * 0.22, c.rng.range(0.25, 0.85));
        let p = fold(k);
        // Every fold breaks off somewhere and goes on a little further in front.
        let y = lerp(base, a.1.min(b.1), d * 0.6);
        c.cut(&[(a.0 - 0.03, a.1), (b.0 + 0.03, b.1), (b.0 + j * 0.4, y + 0.1), (b.0 + 0.14 + j * 0.3, -0.8), (a.0 - 0.10 + j, -0.8), (a.0 + j * 0.5, y)], -0.66 + 0.03 * (k % 3) as f32, p);
        if k % 3 == 1 {
            c.cut(&[(a.0 + 0.05, y), (b.0 + 0.16, y + 0.14), (b.0 + 0.30, y - 0.5), (b.0 + 0.10, -0.8), (a.0 + 0.10, -0.8)], -0.56, p.shade(0.14).tilt(-0.2, 0.1));
        }
    }
    let grass: Vec<P> = edge[3..9].iter().map(|p| (p.0, p.1 - 0.02)).collect();
    c.heap(&grass, 0.20, -0.54, i.turf);
    c.drift(&grass, 0.18, -0.50);
    // The tower.
    let (x, y, h) = (-0.35f32, top - 0.05, 2.9f32);
    let (red, white) = (Paint::new(mix_rgb(hex(0xB5281F), i.roof.top, 0.18)), Paint::fade([0.97, 0.94, 0.88], [0.86, 0.82, 0.76]));
    let half = |t: f32| lerp(0.56, 0.36, t);
    for k in 0..5 {
        let (a, b) = (k as f32 / 5.0, (k as f32 + 1.0) / 5.0);
        let p = if k % 2 == 0 { white } else { red };
        let (lo, up) = (y + h * a, y + h * b);
        c.cut(&[(x - half(a), lo), (x + 0.06, lo - 0.02), (x + 0.04, up - 0.02), (x - half(b), up)], -0.44 + 0.006 * k as f32, p.tilt(-0.4, 0.0));
        c.cut(&[(x + 0.06, lo - 0.02), (x + half(a), lo), (x + half(b), up), (x + 0.04, up - 0.02)], -0.43 + 0.006 * k as f32, p.shade(-0.26).tilt(0.45, 0.0));
    }
    for (dy, dx) in [(0.70f32, -0.12f32), (1.50, 0.10), (2.24, -0.06)] {
        c.cut(&[(x + dx - 0.08, y + dy), (x + dx + 0.08, y + dy), (x + dx + 0.08, y + dy + 0.24), (x + dx, y + dy + 0.36), (x + dx - 0.08, y + dy + 0.24)], -0.38, i.glow);
    }
    let t = y + h;
    c.cut(&[(x - 0.62, t - 0.04), (x + 0.62, t - 0.04), (x + 0.54, t + 0.10), (x - 0.54, t + 0.10)], -0.36, i.iron);
    for k in 0..7 {
        let px = x - 0.54 + 0.18 * k as f32;
        c.cut(&[(px - 0.022, t + 0.08), (px + 0.022, t + 0.08), (px + 0.022, t + 0.38), (px, t + 0.46), (px - 0.022, t + 0.38)], -0.33, i.iron);
    }
    // Rays of paper to both sides, then the lamp room and its pointed hat.
    for s in [-1.0f32, 1.0] {
        c.cut(&[(x + s * 0.24, t + 0.52), (x + s * 3.1, t + 0.98), (x + s * 3.3, t + 0.50), (x + s * 2.9, t + 0.12), (x + s * 0.24, t + 0.40)], -0.48, Paint { edge: i.glow.top, ..i.glow }.glow(0.42));
    }
    c.cut(&[(x - 0.30, t + 0.08), (x + 0.30, t + 0.08), (x + 0.27, t + 0.78), (x - 0.27, t + 0.78)], -0.42, i.glow.glow(1.0));
    for dx in [-0.27f32, -0.09, 0.09, 0.27] {
        c.slab(x + dx, t + 0.08, 0.045, 0.72, -0.40, i.iron);
    }
    c.cut(&[(x - 0.46, t + 0.74), (x + 0.46, t + 0.74), (x + 0.12, t + 1.12), (x + 0.03, t + 1.62), (x - 0.03, t + 1.62), (x - 0.12, t + 1.12)], -0.37, red.shade(-0.10));
    c.cut(&[(x + 0.02, t + 0.74), (x + 0.46, t + 0.74), (x + 0.12, t + 1.12), (x + 0.03, t + 1.62)], -0.355, red.shade(-0.34).tilt(0.45, 0.2));
    c.cut(&[(x - 0.20, y - 0.02), (x + 0.10, y - 0.02), (x + 0.10, y + 0.42), (x - 0.05, y + 0.56), (x - 0.20, y + 0.42)], -0.37, i.beam);
    // The keeper's house. Its walls reach down behind a ledge, so that it does not hang in front of the cliff.
    let foot = top - 0.12;
    c.on(lay(1.05, foot).z(-0.46), |c| far_house(c, 0.0, 0.0, 0.52, 0.70, 0.95, 0.0));
    c.cut(&[(0.38, foot - 0.04), (1.10, foot + 0.02), (1.02, -0.8), (0.26, -0.8)], -0.435, fold(6));
    c.cut(&[(1.10, foot + 0.02), (1.76, foot - 0.08), (1.98, -0.8), (1.02, -0.8)], -0.430, fold(9));
    let ledge = [(0.40, foot - 0.02), (1.10, foot + 0.02), (1.74, foot - 0.06)];
    c.heap(&ledge, 0.15, -0.42, i.turf);
    c.drift(&ledge, 0.14, -0.41);
    c.fence_on(&[(-1.55, top - 0.20), (-0.98, top - 0.05)]);
    water(&mut c, 1, 0.0);
    Item::new(c.d, WIDE).lamp(x, t + 0.45, 6.5, i.lamp(1.6)).sink(0.0).hop(0.0).bend(0.0)
}

impl Cutter<'_> {
    /// A few posts along an edge, too far away for more.
    fn fence_on(&mut self, way: &[P]) {
        let i = self.i;
        for w in way.windows(2) {
            for k in 0..4 {
                let t = k as f32 / 3.0;
                let (x, y) = (lerp(w[0].0, w[1].0, t), lerp(w[0].1, w[1].1, t));
                self.cut(&[(x - 0.03, y - 0.1), (x + 0.03, y - 0.1), (x + 0.03, y + 0.30), (x, y + 0.36), (x - 0.03, y + 0.30)], -0.45, i.beam);
            }
            self.beam((w[0].0, w[0].1 + 0.20), (w[1].0, w[1].1 + 0.20), 0.05, -0.47, i.beam);
        }
    }
}

/// A ship with a striped sail that passes behind a wave.
fn ship(rng: &mut Rng, i: &Inks, row: usize) -> Item {
    let mut c = Cutter::new(0.020, rng, i);
    let k = [0.86f32, 1.10][row.min(1)];
    let (t, x) = (c.off(0.07), c.off(1.2));
    c.on(lay(x, ROWS[row].0 - 0.12).turn(t).size(k).z(-0.40), |c| {
        c.limb(&[(0.0, 0.2), (0.03, 2.0), (0.0, 3.7)], 0.15, 0.09, 0.0, i.beam);
        c.beam((-1.28, 3.18), (1.28, 3.26), 0.10, 0.10, i.beam.shade(0.08));
        // The sail: strips that swell in the wind.
        let n = 6;
        for m in 0..n {
            let (a, b) = (lerp(-1.18, 1.18, m as f32 / n as f32), lerp(-1.18, 1.18, (m as f32 + 1.0) / n as f32));
            let low = |x: f32| 1.02 + 0.22 * (x / 1.18).powi(2);
            let p = if m % 2 == 0 { i.cloth[0] } else { i.wall.shade(0.14).of(Stuff::Cloth) };
            c.cut(&[(a, 3.18), (b + 0.01, 3.20), (b * 1.16, 2.2), (b * 1.06, low(b)), (a * 1.06, low(a)), (a * 1.16, 2.2)], 0.05 + 0.006 * (m % 2) as f32, p.tilt(0.5 * (m as f32 / (n as f32 - 1.0) - 0.5), 0.1));
        }
        let mark: Vec<P> = [Mark::Sun, Mark::Claw, Mark::Skull][c.rng.below(3)].line().into_iter().map(|q| (q.x * 0.95, q.y * 0.95 + 2.22)).collect();
        c.cut(&mark, 0.09, i.gold);
        // The hull with both ends drawn up high.
        c.cut(&[(-1.95, 1.30), (-1.82, 0.62), (-1.20, -0.10), (-0.40, -0.40), (0.60, -0.40), (1.30, -0.10), (1.86, 0.62), (2.02, 1.34), (1.62, 0.72), (0.90, 0.46), (0.0, 0.40), (-0.90, 0.46), (-1.58, 0.72)], 0.12, i.beam);
        for m in 0..2 {
            let y = 0.24 - 0.22 * m as f32;
            c.limb(&[(-1.66, y + 0.36), (-0.9, y + 0.04), (0.0, y), (0.9, y + 0.04), (1.66, y + 0.36)], 0.11, 0.11, 0.14 + 0.012 * m as f32, i.plank.shade(-0.10 * m as f32));
        }
        for m in 0..5 {
            let px = -0.96 + 0.48 * m as f32;
            c.shield(lay(px, 0.44 + 0.05 * px * px).size(0.42).z(0.18), 0, i.cloth[m % 3]);
        }
        dragon_head(c, lay(2.02, 1.26).size(0.72).z(0.15), i.beam.shade(0.12));
        c.flag(0.0, 3.86, 0.85, 0.40, 0.03, i.cloth[2]);
        for s in [-1.0f32, 1.0] {
            c.rope((0.0, 3.55), (s * 1.62, 0.70), 0.06, 0.035, -0.02, i.straw.shade(-0.3));
        }
    });
    water(&mut c, row, 0.0);
    afloat(c, row)
}

/// A folded paper boat, 2 m long, its water line at y = 0.
fn paper_boat(c: &mut Cutter, at: Lay, paint: Paint, stripe: Paint) {
    c.on(at, |c| {
        c.cut(&[(-0.36, 0.20), (0.0, 0.16), (0.0, 1.06)], 0.0, paint.shade(-0.04).tilt(-0.4, 0.1));
        c.cut(&[(0.0, 0.16), (0.36, 0.20), (0.0, 1.06)], 0.004, paint.shade(-0.28).tilt(0.45, 0.1));
        c.cut(&[(-1.0, 0.56), (-0.54, -0.22), (0.02, -0.26), (0.02, 0.24)], 0.05, paint.shade(0.05).tilt(-0.25, -0.1));
        c.cut(&[(0.02, -0.26), (0.54, -0.22), (1.0, 0.56), (0.02, 0.24)], 0.054, paint.shade(-0.14).tilt(0.35, -0.1));
        c.cut(&[(-0.90, 0.44), (-0.84, 0.33), (0.02, 0.05), (0.84, 0.33), (0.90, 0.44), (0.02, 0.15)], 0.075, stripe);
    });
}

/// Boats of paper: here even the fishermen use what the world is made of.
fn paper_boats(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let y = ROWS[2].0;
    for (k, (x, s)) in [(-1.9f32, 0.96f32), (1.55, 1.18)].into_iter().enumerate() {
        let (x, t) = (x + c.off(0.5), c.off(0.16));
        let paint = if k == 0 { i.bone.of(Stuff::Card) } else { i.cloth[2].of(Stuff::Card).shade(0.10) };
        paper_boat(&mut c, lay(x, y + 0.10).turn(t).size(s).z(-0.14), paint, if k == 0 { i.cloth[0] } else { i.bone });
        c.lantern(x + s * 0.74, y + 0.10 + s * 0.98, 0.50, -0.05);
        c.limb(&[(x + s * 0.62, y + 0.2), (x + s * 0.66, y + 0.10 + s * 0.8), (x + s * 0.74, y + 0.12 + s * 0.98)], 0.05, 0.04, -0.07, i.beam);
    }
    water(&mut c, 2, 0.0);
    afloat(c, 2)
}

/// Rocks just below the water. They were too high for one ship.
fn reef(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let y = ROWS[2].0 - 0.4;
    crag(&mut c, 1.55, y, 0.62, 1.75, -0.24);
    crag(&mut c, 2.55, y, 0.46, 1.15, -0.20);
    crag(&mut c, -2.35, y, 0.52, 1.30, -0.22);
    c.on(lay(-0.55, y).turn(0.42).z(-0.18), |c| {
        c.limb(&[(0.0, -0.8), (0.04, 1.4), (0.0, 3.1)], 0.20, 0.12, 0.0, i.beam);
        c.beam((-0.95, 2.35), (0.90, 2.50), 0.11, 0.03, i.beam.shade(0.08));
        c.cut(&[(-0.86, 2.36), (0.62, 2.48), (0.70, 1.9), (0.42, 1.5), (0.30, 1.86), (0.05, 1.12), (-0.20, 1.62), (-0.46, 1.02), (-0.60, 1.66), (-0.90, 1.5)], 0.02, i.cloth[0].shade(-0.10));
        c.cut(&[(-0.14, 2.92), (0.14, 2.92), (0.22, 3.26), (-0.22, 3.26)], 0.04, i.plank);
    });
    c.rope((-1.75, y + 2.7), (1.45, y + 1.5), 0.30, 0.045, -0.12, i.straw.shade(-0.25));
    c.crow(1.62, y + 1.72, 0.44, -1.0, -0.12, i.front);
    water(&mut c, 2, 0.0);
    afloat(c, 2)
}

/// Seen from below, wings spread, 2 m wide. `lift` says how high it holds them.
fn gull(c: &mut Cutter, at: Lay, lift: f32) {
    let p = c.i.bone.of(Stuff::Card);
    c.on(at, |c| {
        for s in [-1.0f32, 1.0] {
            c.cut(&[(s * 0.02, 0.10), (s * 0.44, 0.16 + lift), (s * 1.06, -0.06 + lift * 0.8), (s * 0.62, -0.02 + lift * 0.7), (s * 0.40, -0.10 + lift * 0.4), (s * 0.02, -0.14)], 0.0, p.shade(if s < 0.0 { 0.02 } else { -0.18 }).tilt(-s * 0.3, 0.2));
            c.cut(&[(s * 0.74, 0.05 + lift * 0.9), (s * 1.06, -0.06 + lift * 0.8), (s * 0.66, -0.01 + lift * 0.7)], 0.015, c.i.iron);
        }
        c.cut(&[(-0.07, -0.22), (0.0, -0.40), (0.07, -0.22), (0.09, 0.06), (0.0, 0.30), (-0.09, 0.06)], 0.025, p.shade(0.05));
        c.cut(&[(-0.035, 0.22), (0.035, 0.22), (0.0, 0.38)], 0.035, c.i.hot.glow(0.1));
    });
}

// ---------------------------------------------------------------- on the beach

/// What the sea has washed up: sand with stones and weed.
fn sand(c: &mut Cutter, x: f32, half: f32, h: f32, z: f32) {
    let i = c.i;
    let p = Paint::fade(i.straw.shade(-0.04).top, i.plank.top).of(Stuff::Rough);
    let mut l: Vec<P> = vec![(x - half, -0.5), (x + half, -0.5)];
    for k in 0..=8 {
        let t = k as f32 / 8.0;
        l.push((lerp(x + half, x - half, t), -0.06 + h * (1.0 - (2.0 * t - 1.0).powi(2)) * c.rng.range(0.72, 1.15)));
    }
    c.cut(&l, z, p);
    for k in 0..(half * 3.0) as usize {
        let (at, s) = (x + c.off(half * 0.8), c.rng.range(0.05, 0.11));
        c.cut(&[(at - s, 0.0), (at + s, 0.0), (at + s * 0.7, s * 0.9), (at - s * 0.2, s * 1.2), (at - s * 0.9, s * 0.6)], z + 0.03 + 0.008 * (k % 3) as f32, i.stone.shade(-0.10 + 0.08 * (k % 3) as f32));
    }
    c.drift(&[(x - half * 0.8, h * 0.5), (x + half * 0.8, h * 0.5)], h * 0.5, z + 0.06);
}

/// A net that was cut from one sheet, with holes like diamonds.
fn net(c: &mut Cutter, w: f32, h: f32, z: f32, paint: Paint) {
    let (nx, ny) = ((w / 0.30).round() as usize, (h / 0.30).round() as usize);
    let (sx, sy) = (w / nx as f32, h / ny as f32);
    let sag = |x: f32| -0.34 * h * (1.0 - (2.0 * x / w).powi(2));
    let mut outline: Line = (0..=nx).map(|k| -w * 0.5 + sx * k as f32).map(|x| vec2(x, sag(x) * 0.30)).collect();
    for k in (0..=nx).rev() {
        let x = -w * 0.5 + sx * k as f32;
        outline.push(vec2(x, -h + sag(x) + c.rng.signed() * 0.05));
    }
    outline.reverse();
    let mut holes = Vec::new();
    for m in 0..ny {
        for k in 0..nx {
            let x = -w * 0.5 + sx * (k as f32 + 0.5);
            let y = sag(x) * lerp(0.30, 1.0, (m as f32 + 0.5) / ny as f32) - sy * (m as f32 + 0.5);
            // Some threads are torn: two holes become one.
            let s = if c.rng.chance(0.10) { 0.47 } else { 0.40 };
            holes.push(vec![vec2(x - sx * s, y), vec2(x, y - sy * s), vec2(x + sx * s, y), vec2(x, y + sy * s)]);
        }
    }
    c.d.lay_open(&outline, &holes, z, paint);
}

/// Nets that dry between poles.
fn nets(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let (w, h) = (c.rng.range(2.7, 3.3), c.rng.range(2.2, 2.7));
    for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let t = c.off(0.18);
        c.limb(&[(s * (w * 0.5 + 0.10), -0.5), (s * (w * 0.5 + 0.02), h * 0.5), (s * w * 0.5 + t, h + 0.55)], 0.15, 0.07, 0.10 + 0.01 * k as f32, i.beam);
        c.beam((s * (w * 0.5 + 0.75), -0.1), (s * w * 0.5, h * 0.72), 0.08, 0.02, i.beam);
    }
    c.beam((-w * 0.5 - 0.2, h + 0.10), (w * 0.5 + 0.2, h + 0.02), 0.10, 0.13, i.plank);
    c.on(lay(0.0, h + 0.05).z(0.04), |c| net(c, w * 0.96, h * 0.66, 0.0, i.straw.of(Stuff::Cloth).shade(-0.16)));
    for k in 0..6 {
        // Floats along the lower edge, and two fish somebody forgot.
        let x = lerp(-w * 0.42, w * 0.42, k as f32 / 5.0);
        let y = h + 0.05 - h * 0.66 * (1.0 + 0.34 * (1.0 - (2.0 * x / w).powi(2)));
        let l: Line = disc(0.10, 6).into_iter().map(|p| p + vec2(x, y)).collect();
        c.d.lay(&l, 0.09, i.cloth[k % 2 * 2].of(Stuff::Card));
    }
    for (x, y, a) in [(-0.55f32, h * 0.62, 0.5f32), (0.62, h * 0.50, -0.7)] {
        fish(&mut c, lay(x, y).turn(a).size(0.62).z(0.09));
    }
    c.barrel(-w * 0.5 + 0.30, -0.08, 0.60, 0.78, 0.20);
    c.crow(w * 0.18, h + 0.10, 0.48, 1.0, 0.16, i.front);
    sand(&mut c, 0.1, w * 0.62, 0.24, 0.30);
    Item::new(c.d, w * 0.5 + 0.55).bend(0.18).hop(0.4)
}

fn fish(c: &mut Cutter, at: Lay) {
    let i = c.i;
    c.on(at, |c| {
        let l = Mark::Fish.line();
        c.d.lay(&l, 0.0, i.steel.of(Stuff::Card));
        c.cut(&[(-0.52, 0.0), (-0.20, 0.17), (0.08, 0.19), (0.24, 0.05), (0.0, 0.03)], 0.016, i.water.shade(-0.18));
        c.cut(&[(-0.40, 0.03), (-0.34, 0.09), (-0.30, 0.03)], 0.028, i.dark);
    });
}

/// Fish that hang in the wind until they are as hard as wood.
fn fish_rack(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let (w, h) = (c.rng.range(1.35, 1.7), c.rng.range(2.4, 2.8));
    for s in [-1.0f32, 1.0] {
        c.beam((s * w - 0.45, -0.3), (s * w + 0.10, h + 0.35), 0.12, 0.0, i.beam);
        c.beam((s * w + 0.45, -0.3), (s * w - 0.10, h + 0.35), 0.12, 0.03, i.beam.shade(0.08));
    }
    for (m, y) in [h, h * 0.56].into_iter().enumerate() {
        let z = 0.06 + 0.10 * m as f32;
        c.beam((-w - 0.25, y), (w + 0.25, y + 0.04), 0.10, z, i.plank);
        let n = 5;
        for k in 0..n {
            let (x, s) = (lerp(-w * 0.78, w * 0.78, k as f32 / (n as f32 - 1.0)), c.rng.range(0.82, 1.05));
            if c.rng.chance(0.12) {
                continue;
            }
            c.hung(lay(x, y).z(z + 0.03), 1.1, |c| {
                c.beam((0.0, 0.05), (0.0, -0.16), 0.03, 0.0, i.straw);
                fish(c, lay(0.0, -0.16 - 0.50 * s).turn(1.57).size(s).z(0.01));
            });
        }
    }
    c.crate_(-w * 0.55, -0.05, 0.80, 0.50, 0.24);
    c.on(lay(w * 0.62, 0.0).z(0.24), |c| c.barrel(0.0, -0.06, 0.56, 0.74, 0.0));
    sand(&mut c, 0.0, w + 0.5, 0.20, 0.32);
    Item::new(c.d, w + 0.45).bend(0.40).hop(0.4)
}

/// A landing stage with a crane; it has carried better boats.
fn pier(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    let half = c.rng.range(2.0, 2.4);
    let deck = 1.05;
    for k in 0..5 {
        let x = lerp(-half + 0.1, half - 0.1, k as f32 / 4.0);
        let (t, up) = (c.off(0.06), if k == 0 || k == 4 { 0.62 } else { 0.0 });
        c.limb(&[(x - t, -0.5), (x + t, deck * 0.5), (x, deck + up)], 0.20, 0.16, 0.02, i.beam.shade(-0.08));
        if k < 4 {
            let b = lerp(-half + 0.1, half - 0.1, (k as f32 + 1.0) / 4.0);
            c.beam((x, 0.12), (b, deck - 0.16), 0.09, -0.03, i.beam.shade(-0.18));
        }
    }
    c.beam((-half - 0.15, deck), (half + 0.15, deck + 0.03), 0.16, 0.08, i.beam.shade(0.06));
    let n = 13;
    for k in 0..n {
        // Its boards, seen from the end; one or two are gone.
        if k == 8 || c.rng.chance(0.06) {
            continue;
        }
        let x = lerp(-half - 0.05, half + 0.05, (k as f32 + 0.5) / n as f32);
        let (a, t) = (half / n as f32 * 0.90, c.rng.range(-0.16, 0.10));
        let y = deck + 0.08 + c.off(0.025);
        c.cut(&[(x - a, y - 0.02), (x + a, y), (x + a, y + 0.14), (x - a, y + 0.12)], 0.12 + 0.006 * (k % 2) as f32, i.plank.shade(t));
    }
    // The crane with a net full of fish.
    c.limb(&[(-half * 0.45, deck), (-half * 0.47, deck + 1.4), (-half * 0.45, deck + 2.7)], 0.22, 0.15, 0.06, i.beam);
    c.beam((-half * 0.45 - 0.55, deck + 2.36), (half * 0.42, deck + 3.02), 0.15, 0.09, i.beam.shade(0.08));
    c.beam((-half * 0.45, deck + 1.45), (half * 0.10, deck + 2.62), 0.11, 0.04, i.beam);
    c.wheel(lay(-half * 0.45, deck + 0.78).z(0.12), 0.30);
    c.rope((-half * 0.40, deck + 1.0), (half * 0.38, deck + 2.94), -0.10, 0.035, 0.11, i.straw.shade(-0.2));
    c.hung(lay(half * 0.40, deck + 2.95).z(0.12), 1.7, |c| {
        c.beam((0.0, 0.02), (0.0, -0.72), 0.04, 0.0, i.straw.shade(-0.2));
        for (x, y, a) in [(-0.10f32, -1.12f32, 1.2f32), (0.12, -1.20, 1.9), (0.02, -1.38, 0.3)] {
            fish(c, lay(x, y).turn(a).size(0.52).z(0.01));
        }
        c.on(lay(0.0, -0.70).z(0.05), |c| {
            c.d.lay_open(
                &poly(&[(0.0, 0.0), (0.34, -0.42), (0.30, -0.86), (0.0, -1.04), (-0.30, -0.86), (-0.34, -0.42)]),
                &[(0.0f32, -0.28f32), (-0.16, -0.50), (0.16, -0.50), (0.0, -0.70), (-0.17, -0.82), (0.17, -0.82)].map(|(x, y)| poly(&[(x - 0.10, y), (x, y - 0.11), (x + 0.10, y), (x, y + 0.11)])),
                0.0,
                i.straw.of(Stuff::Cloth).shade(-0.2),
            );
        });
    });
    // A lantern at its end, a rope around the post, barrels.
    c.limb(&[(half - 0.1, deck + 0.5), (half - 0.06, deck + 1.6), (half - 0.34, deck + 1.86)], 0.10, 0.06, 0.10, i.beam);
    c.lantern(half - 0.34, deck + 1.86, 0.72, 0.13);
    for (k, y) in [0.24f32, 0.33, 0.42].into_iter().enumerate() {
        c.beam((half - 0.25, deck + y), (half + 0.05, deck + y + 0.03), 0.07, 0.14 + 0.008 * k as f32, i.straw);
    }
    c.barrel(half * 0.52, deck + 0.18, 0.52, 0.66, 0.14);
    c.crate_(half * 0.14, deck + 0.18, 0.56, 0.44, 0.13);
    c.on(lay(-half * 0.98, 0.10).turn(0.12).z(0.20), |c| paper_boat(c, lay(0.0, 0.1).size(0.86), i.bone.of(Stuff::Card), i.cloth[0]));
    c.drift(&[(-half, deck + 0.22), (half, deck + 0.24)], 0.09, 0.20);
    c.icicles((-half, deck - 0.06), (half, deck - 0.04), 0.30, 0.13);
    sand(&mut c, 0.2, half + 0.2, 0.22, 0.30);
    Item::new(c.d, half + 0.35).lamp(half - 0.34, deck + 1.4, 3.2, i.lamp(1.1)).bend(0.35).hop(0.4)
}

/// Rocks on the beach with birds on them.
fn rocks(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let h = c.rng.range(2.5, 3.6);
    crag(&mut c, -0.35, 0.0, 1.05, h, 0.0);
    crag(&mut c, 0.95, 0.0, 0.72, h * 0.62, 0.08);
    crag(&mut c, -1.35, 0.0, 0.60, h * 0.44, 0.14);
    for (x, y, s) in [(0.98f32, h * 0.62, -1.0f32), (-1.30, h * 0.44, 1.0)] {
        c.crow(x, y - 0.03, 0.50, s, 0.20, i.bone.of(Stuff::Card));
    }
    // Weed that the last flood hung there.
    for (x, y) in [(-0.90f32, h * 0.30), (0.42, h * 0.24), (1.30, h * 0.16)] {
        let j = c.off(0.06);
        c.cut(&[(x - 0.22, y), (x + 0.24, y + 0.05), (x + 0.20 + j, y - 0.30), (x + 0.10, y - 0.16), (x + 0.02 + j, y - 0.44), (x - 0.06, y - 0.18), (x - 0.16 + j, y - 0.34)], 0.22, i.leaf[1].shade(-0.1));
    }
    sand(&mut c, 0.0, 1.9, 0.22, 0.26);
    Item::new(c.d, 1.75).hop(0.3)
}

/// A basket of fire on three legs, for ships that come late.
fn beacon(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let h = c.rng.range(3.0, 3.6);
    for (k, (a, b)) in [(-1.05f32, -0.20f32), (1.05, 0.20), (0.15, 0.02)].into_iter().enumerate() {
        c.beam((a, -0.3), (b, h), 0.17, [0.04, 0.07, 0.0][k], i.beam.shade([0.04, -0.06, -0.20][k]));
    }
    for y in [0.30f32, 0.62] {
        let w = lerp(1.0, 0.24, y);
        c.beam((-w, h * y), (w, h * y + 0.05), 0.11, 0.10, i.beam);
    }
    for k in 0..7 {
        // A ladder at one leg.
        let t = 0.06 + 0.13 * k as f32;
        let x = lerp(-1.05, -0.20, t) - 0.06;
        c.beam((x - 0.22, h * t), (x + 0.14, h * t + 0.02), 0.06, 0.12, i.plank);
    }
    c.cut(&[(-0.42, h + 0.42), (0.42, h + 0.42), (0.22, h - 0.04), (-0.22, h - 0.04)], 0.10, i.hot.shade(-0.2));
    for k in 0..5 {
        let x = -0.42 + 0.21 * k as f32;
        c.cut(&[(x * 0.55 - 0.03, h - 0.08), (x * 0.55 + 0.03, h - 0.08), (x + 0.035, h + 0.46), (x * 1.16, h + 0.68), (x - 0.035, h + 0.46)], 0.14, i.iron);
    }
    for (y, w) in [(h - 0.04, 0.30f32), (h + 0.30, 0.46)] {
        c.cut(&[(-w, y), (w, y), (w, y + 0.09), (-w, y + 0.09)], 0.16, i.iron);
    }
    c.stack(0.55, 0.0, 3, 2, 0.15, 0.14);
    c.boulder(-0.62, -0.1, 0.36, 0.44, 0.12, i.stone);
    sand(&mut c, 0.0, 1.45, 0.20, 0.24);
    Item::new(c.d, 1.35).fire(0.0, h + 0.40, 0.95).smoke(0.0, h + 1.5, 0.6).lamp(0.0, h + 0.6, 5.0, i.lamp(1.8)).hop(0.4)
}

/// Pulled up for the night: one boat on its side, one upside down.
fn boats_ashore(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    c.on(lay(-0.35, 0.62).turn(0.20).z(0.0), |c| {
        // It leans towards us, so that one looks into it.
        c.cut(&[(-1.95, 0.55), (-1.5, -0.20), (-0.5, -0.62), (0.7, -0.62), (1.5, -0.12), (2.05, 0.78), (1.1, 0.72), (-0.9, 0.60)], 0.0, i.beam);
        c.cut(&[(-1.80, 0.50), (-0.9, 0.16), (0.2, 0.08), (1.2, 0.26), (1.94, 0.74), (1.0, 0.70), (-0.9, 0.58)], 0.03, i.dark.shade(0.10));
        for x in [-0.95f32, 0.05, 0.95] {
            c.beam((x - 0.10, 0.12), (x + 0.02, 0.62), 0.12, 0.05, i.plank);
        }
        for k in 0..3 {
            let d = 0.20 * k as f32;
            c.limb(&[(-1.80 + d * 0.6, 0.40 - d), (-0.9, 0.06 - d), (0.2, -0.04 - d), (1.2, 0.16 - d), (1.86 - d * 0.4, 0.60 - d)], 0.17, 0.15, 0.07 + 0.014 * k as f32, if k == 0 { i.cloth[0].of(Stuff::Card) } else { i.plank.shade(-0.06 * k as f32) });
        }
    });
    c.on(lay(1.70, 0.0).z(0.16), |c| {
        // The other one shows its keel.
        c.cut(&[(-1.15, -0.1), (1.20, -0.1), (0.98, 0.34), (0.40, 0.70), (-0.30, 0.74), (-0.88, 0.42)], 0.0, i.plank.shade(-0.14));
        for k in 0..3 {
            let y = 0.04 + 0.20 * k as f32;
            let w = 1.04 - 0.22 * k as f32;
            c.limb(&[(-w, y), (0.0, y + 0.12), (w, y)], 0.10, 0.10, 0.03 + 0.012 * k as f32, i.plank.shade(0.04 - 0.05 * k as f32));
        }
        c.limb(&[(-0.95, 0.36), (-0.3, 0.76), (0.42, 0.74), (1.05, 0.30)], 0.09, 0.07, 0.08, i.beam);
    });
    for (x, t) in [(-1.55f32, 0.30f32), (-1.25, 0.18)] {
        c.on(lay(x, -0.1).turn(t).z(0.12), |c| {
            c.beam((0.0, 0.0), (0.0, 1.75), 0.055, 0.0, i.plank.shade(0.10));
            c.cut(&[(-0.10, 1.70), (0.10, 1.70), (0.12, 2.22), (0.0, 2.34), (-0.12, 2.22)], 0.012, i.plank);
        });
    }
    anchor_at(&mut c, lay(0.72, 0.52).turn(-0.55).size(0.95).z(0.28));
    c.rope((0.95, 0.20), (2.6, 0.02), 0.03, 0.06, 0.30, i.straw);
    c.crow(1.62, 0.72, 0.46, -1.0, 0.22, i.bone.of(Stuff::Card));
    sand(&mut c, 0.3, 2.4, 0.20, 0.32);
    c.drift(&[(0.8, 0.40), (1.6, 0.76), (2.5, 0.36)], 0.10, 0.28);
    Item::new(c.d, 2.45).hop(0.4)
}

/// An anchor whose middle is at (0, 0), 1.1 m long.
fn anchor_at(c: &mut Cutter, at: Lay) {
    let i = c.i;
    c.on(at, |c| {
        c.ring(0.0, 0.52, 0.13, 0.0, i.iron);
        c.cut(&[(-0.05, 0.44), (0.05, 0.44), (0.07, -0.44), (-0.07, -0.44)], 0.02, i.iron);
        c.cut(&[(-0.34, 0.24), (0.34, 0.24), (0.32, 0.35), (-0.32, 0.35)], 0.035, i.beam);
        c.cut(&[(-0.52, -0.02), (-0.60, -0.20), (-0.42, -0.42), (0.0, -0.60), (0.42, -0.42), (0.60, -0.20), (0.52, -0.02), (0.36, -0.12), (0.44, -0.18), (0.32, -0.32), (0.0, -0.46), (-0.32, -0.32), (-0.44, -0.18), (-0.36, -0.12)], 0.03, i.iron);
    });
}

/// Reeds that whisper. In winter they are all that is left standing.
fn reed(c: &mut Cutter, x: [f32; 2], h: f32, z: f32, paint: Paint, heads: bool) {
    let i = c.i;
    let n = ((x[1] - x[0]) / 0.17).round().max(2.0) as usize;
    for k in 0..n {
        let at = lerp(x[0], x[1], (k as f32 + 0.5) / n as f32);
        let (up, t) = (h * c.rng.range(0.55, 1.0), c.rng.signed() * 0.22);
        let p = paint.shade(c.rng.range(-0.18, 0.12));
        c.cut(&[(at - 0.055, -0.4), (at + 0.055, -0.4), (at + t * 0.4 + 0.045, up * 0.55), (at + t, up), (at + t * 0.3 - 0.045, up * 0.60)], z + 0.012 * (k % 3) as f32, p);
        if heads && k % 3 == 1 {
            let (y, t) = (up * 0.98, t * 0.3);
            c.cut(&[(at - 0.018, -0.2), (at + 0.018, -0.2), (at + t + 0.018, y), (at + t - 0.018, y)], z + 0.05, p.shade(-0.2));
            c.cut(&[(at + t - 0.055, y - 0.06), (at + t + 0.055, y - 0.06), (at + t + 0.050, y + 0.30), (at + t, y + 0.42), (at + t - 0.050, y + 0.30)], z + 0.06, i.beam.shade(0.04));
        }
    }
}

fn reeds(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.d.sway = Some((0.2, 2.2));
    let half = c.rng.range(1.2, 1.7);
    let p = if i.snow.is_some() { i.straw.shade(-0.2) } else { i.turf.shade(0.06) };
    reed(&mut c, [-half, half], 1.70, 0.0, p.shade(-0.16), true);
    reed(&mut c, [-half * 0.9, half * 0.8], 1.15, 0.10, p, true);
    c.d.sway = None;
    sand(&mut c, 0.0, half + 0.1, 0.16, 0.20);
    Item::new(c.d, half + 0.1).bend(0.5).gap(0.6).hop(0.3)
}

fn low_reeds(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.d.sway = Some((0.1, 1.2));
    let half = c.rng.range(0.6, 0.95);
    let p = if i.snow.is_some() { i.straw.shade(-0.2) } else { i.turf.shade(0.10) };
    reed(&mut c, [-half, half], 0.78, 0.0, p, true);
    Item::new(c.d, half).bend(0.45).gap(0.8).hop(0.3)
}

fn anchor(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let t = c.rng.range(0.35, 0.75);
    anchor_at(&mut c, lay(0.0, 0.42).turn(t).size(1.12).z(0.04));
    c.chain((-0.32, 0.90), (-0.98, 0.04), 0.06, 0.17, 0.02);
    sand(&mut c, 0.0, 1.0, 0.18, 0.12);
    Item::new(c.d, 0.95).gap(2.4).hop(0.5)
}

/// A barrel with a tail in it, and a net beside it.
fn catch(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    fish(&mut c, lay(-0.40, 0.84).turn(-1.35).size(0.62).z(0.0));
    fish(&mut c, lay(-0.20, 0.78).turn(-1.85).size(0.54).z(-0.02));
    c.barrel(-0.32, -0.08, 0.60, 0.74, 0.04);
    c.on(lay(0.42, 0.56).z(0.10), |c| net(c, 0.94, 0.42, 0.0, i.straw.of(Stuff::Cloth).shade(-0.12)));
    for (x, y) in [(0.10f32, 0.12f32), (0.42, 0.06), (0.74, 0.14)] {
        let l: Line = disc(0.10, 6).into_iter().map(|p| p + vec2(x, y)).collect();
        c.d.lay(&l, 0.14, i.cloth[0].of(Stuff::Card));
    }
    sand(&mut c, 0.1, 0.95, 0.14, 0.17);
    Item::new(c.d, 0.95).gap(2.0).hop(0.5)
}

/// A small paper boat that the last wave put down here.
fn stranded(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let t = c.rng.range(0.10, 0.30);
    let paint = if c.rng.chance(0.5) { i.bone.of(Stuff::Card) } else { i.cloth[2].of(Stuff::Card) };
    paper_boat(&mut c, lay(0.0, 0.18).turn(t).size(0.78), paint, i.cloth[0]);
    sand(&mut c, 0.05, 0.95, 0.18, 0.10);
    Item::new(c.d, 0.9).gap(2.4).hop(0.7)
}

fn pebbles(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.boulder(-0.36, -0.1, 0.36, 0.56, 0.0, i.stone);
    c.boulder(0.30, -0.1, 0.42, 0.40, 0.06, i.stone.shade(-0.14));
    // A star that lives in the sea.
    let l: Line = star(0.17, 0.065, 5).into_iter().map(|p| p + vec2(0.34, 0.16)).collect();
    c.d.lay(&l, 0.12, i.cloth[0].of(Stuff::Rough));
    sand(&mut c, 0.0, 0.90, 0.12, 0.14);
    Item::new(c.d, 0.85).gap(1.4).hop(0.4)
}

fn far_rocks(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    crag(&mut c, -0.35, 0.0, 0.62, 1.9, 0.0);
    crag(&mut c, 0.62, 0.0, 0.46, 1.2, 0.05);
    Item::new(c.d, 1.1).gap(1.2).sink(0.1)
}

// ---------------------------------------------------------------- in front of everything

fn front_reeds(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.4);
    for k in 0..8 {
        let (x, up, t) = (-1.2 + 0.34 * k as f32, c.rng.range(0.42, 0.80), c.rng.signed() * 0.16);
        c.cut(&[(x - 0.07, -0.6), (x + 0.07, -0.6), (x + t * 0.4 + 0.05, up * 0.55), (x + t, up), (x + t * 0.3 - 0.05, up * 0.55)], -0.05 + 0.01 * (k % 3) as f32, i.front.shade(0.03 * (k % 2) as f32));
    }
    Item::new(c.d, 1.5).gap(6.5).sink(0.0).hop(0.0).bend(0.35)
}

fn front_post(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.4);
    let p = i.front.shade(0.03);
    c.cut(&[(-0.50, -0.6), (-0.18, -0.6), (-0.20, 0.52), (-0.28, 0.64), (-0.42, 0.62), (-0.52, 0.48)], -0.05, p);
    c.cut(&[(0.52, -0.6), (0.78, -0.6), (0.82, 0.28), (0.70, 0.40), (0.56, 0.36)], -0.05, p);
    for y in [0.16f32, 0.26, 0.36] {
        c.cut(&[(-0.58, y), (-0.12, y + 0.03), (-0.12, y + 0.10), (-0.58, y + 0.07)], -0.02, p.shade(0.09));
    }
    let way = curve(&[vec2(-0.16, 0.24), vec2(0.20, -0.02), vec2(0.56, 0.18)], 4);
    c.d.lay(&strip(&way, 0.09, 0.09), -0.02, p.shade(0.09));
    Item::new(c.d, 1.4).gap(8.0).sink(0.0).hop(0.0)
}

/// Gulls on strings, as in every theatre.
fn gulls(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    for (x, y, s) in [(-1.55f32, 0.30f32, 0.62f32), (0.25, -0.30, 0.84), (1.75, 0.72, 0.52)] {
        let (long, lift, t) = (2.9 - y, c.rng.range(0.10, 0.46), c.rng.signed() * 0.24);
        c.hung(lay(x, 2.9).z(0.0), long, |c| {
            c.cut(&[(-0.011, 0.0), (0.011, 0.0), (0.011, -long), (-0.011, -long)], 0.0, i.front);
            gull(c, lay(0.0, -long).size(s).turn(t).z(0.01), lift);
        });
    }
    Item::new(c.d, 2.6).gap(13.0).sink(0.0).hop(0.0).bend(0.22)
}
