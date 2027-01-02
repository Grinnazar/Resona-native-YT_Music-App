//! Where the dead lie: stones that lean, iron with points, a house for a whole family, knights of stone.

use std::sync::Arc;

use egui::vec2;

use super::battle::skulls;
use super::fields::far_black_tree;
use super::parts::{Cutter, Inks, Mark, P};
use super::village::{firs, mound, settle};
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::paper::{Lay, Paint, Stuff, curve, lay, strip};
use crate::tale::saga::props::{Item, Kit};

pub fn kit(i: &Inks, rng: &mut Rng) -> Kit {
    Kit {
        near: [
            old_stones(rng, i).often(1.9),
            old_stones(rng, i).often(1.5),
            mausoleum(rng, i).often(0.7).gap(1.8),
            stone_knight(rng, i).often(0.7).gap(1.5),
            winged_one(rng, i).often(0.7).gap(1.5),
            gate(rng, i).often(0.8).gap(1.2),
            tree_with_lanterns(rng, i).often(1.0).gap(1.2),
            open_grave(rng, i).often(0.8),
            gibbet(rng, i).often(0.6).gap(1.5),
        ]
        .map(Arc::new)
        .into(),
        side: [small_stones(rng, i).often(1.6), iron_piece(rng, i).often(1.3), candles(rng, i).often(1.0), lantern_pole(rng, i).often(0.8), skulls(rng, i).often(0.5)].map(Arc::new).into(),
        hill: [far_stones(rng, i).often(1.8), far_stones(rng, i).often(1.2), far_crypt(rng, i).often(0.6), far_black_tree(rng, i).often(1.1), firs(rng, i).often(0.9)].map(Arc::new).into(),
        front: [front_iron(rng, i), front_stone(rng, i)].map(Arc::new).into(),
        above: vec![Arc::new(bough_with_lantern(rng, i))],
        ..Kit::default()
    }
}

/// Moss, grass and what autumn or winter lays on it.
fn moss(c: &mut Cutter, x: f32, half: f32, h: f32, z: f32) {
    let i = c.i;
    c.heap(&[(x - half, 0.0), (x - half * 0.3, h * 0.30), (x + half * 0.4, h * 0.22), (x + half, 0.0)], h * 0.55, z, i.turf.shade(-0.12));
    let mut l: Vec<P> = vec![(x - half * 0.94, -0.4), (x + half * 0.94, -0.4)];
    let n = (half * 8.0).round().max(4.0) as usize;
    for k in 0..n {
        let t = 1.0 - 2.0 * (k as f32 + 0.5) / n as f32;
        let up = h * (1.0 - 0.7 * t * t) * c.rng.range(0.4, 1.15);
        l.push((x + (t + 0.6 / n as f32) * half, up * 0.24));
        l.push((x + t * half, up));
    }
    c.cut(&l, z + 0.05, i.turf.shade(0.05));
    if i.season == crate::tale::saga::land::Season::Autumn {
        c.leaves((x, h * 0.35), half * 0.8, h * 0.3, 6, z + 0.07);
    }
    c.drift(&[(x - half * 0.8, h * 0.12), (x + half * 0.8, h * 0.12)], h * 0.40, z + 0.10);
}

/// One stone, `w` wide and `h` high. 0 pointed, 1 with shoulders, 2 a cross in a ring, 3 broken off.
fn stone(c: &mut Cutter, at: Lay, w: f32, h: f32, kind: usize, mark: Option<Mark>) {
    let i = c.i;
    let a = w * 0.5;
    let t = c.rng.range(-0.12, 0.10);
    let (p, dark) = (i.stone.shade(t), i.rock.shade(-0.12));
    c.on(at, |c| {
        let outline = |k: f32| -> Vec<P> {
            let b = a * k;
            match kind {
                0 => vec![(-b, -0.3), (b, -0.3), (b, h * 0.60), (b * 0.62, h * 0.85), (0.0, h * lerp(0.94, 1.0, k)), (-b * 0.62, h * 0.85), (-b, h * 0.60)],
                1 => vec![(-b, -0.3), (b, -0.3), (b, h * 0.66), (b * 0.70, h * 0.68), (b * 0.62, h * 0.84), (b * 0.24, h * 0.88), (0.0, h * lerp(0.94, 1.0, k)), (-b * 0.24, h * 0.88), (-b * 0.62, h * 0.84), (-b * 0.70, h * 0.68), (-b, h * 0.66)],
                2 => vec![(-b * 0.52, -0.3), (b * 0.52, -0.3), (b * 0.30, h * 0.56), (b, h * 0.52), (b * 0.90, h * 0.70), (b, h * 0.82), (b * 0.30, h * 0.78), (b * 0.40, h), (0.0, h * 0.95), (-b * 0.40, h), (-b * 0.30, h * 0.78), (-b, h * 0.82), (-b * 0.90, h * 0.70), (-b, h * 0.52), (-b * 0.30, h * 0.56)],
                _ => vec![(-b, -0.3), (b, -0.3), (b, h * 0.44), (b * 0.46, h * 0.62), (b * 0.20, h * 0.52), (-b * 0.22, h * 0.80), (-b * 0.56, h * 0.74), (-b, h * 0.92)],
            }
        };
        if kind == 2 {
            c.ring(0.0, h * 0.67, a * 0.98, 0.0, dark);
        }
        // The thickness of the stone, then its face, then the hollow that the mason has cut.
        let back: Vec<P> = outline(1.0).iter().map(|q| (q.0 + w * 0.09, q.1 - 0.03)).collect();
        c.cut(&back, 0.0, dark.tilt(0.5, 0.0));
        c.cut(&outline(1.0), 0.03, p);
        if kind != 2 {
            let hollow: Vec<P> = outline(0.74).iter().map(|q| (q.0, q.1.max(h * 0.12) * 0.94)).collect();
            c.cut(&hollow, 0.05, p.shade(-0.20));
        }
        if let Some(m) = mark {
            let k = w * 0.52;
            let l: Vec<P> = m.line().into_iter().map(|q| (q.x * k, q.y * k + h * 0.54)).collect();
            c.cut(&l, 0.072, p.shade(0.22));
        }
        // A crack from the edge.
        let (x, y) = (a * 0.96, h * c.rng.range(0.30, 0.42));
        c.cut(&[(x, y), (x * 0.55, y + h * 0.05), (x * 0.34, y - h * 0.07), (-x * 0.05, y + h * 0.02), (x * 0.30, y - h * 0.12), (x * 0.60, y - h * 0.01)], 0.066, dark.shade(-0.35));
        let top = outline(1.0);
        match kind {
            0 | 1 => c.drift(&[(-a * 0.62, h * 0.85), (0.0, h), (a * 0.62, h * 0.85)], 0.08, 0.08),
            2 => c.drift(&[(-a, h * 0.82), (a, h * 0.82)], 0.07, 0.08),
            _ => c.drift(&[top[7], top[5]], 0.08, 0.08),
        }
    });
}

fn old_stones(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let first = c.rng.below(4);
    let marks = [Some(Mark::Sword), Some(Mark::Skull), None, Some(Mark::Sun), Some(Mark::Hammer)];
    for (k, (x, w, h, t)) in [(-1.05f32, 0.92f32, 1.75f32, 0.16f32), (0.15, 1.04, 2.45, -0.07), (1.28, 0.90, 1.55, -0.24), (-0.48, 0.70, 1.10, 0.22), (0.82, 0.62, 0.95, -0.12)].into_iter().enumerate() {
        let (h, t, kind) = (h * c.rng.range(0.86, 1.14), t + c.rng.signed() * 0.08, (k + first) % 4);
        let mark = if kind < 2 { marks[(k + first) % 5] } else { None };
        stone(&mut c, lay(x, 0.0).turn(t).z(if k < 3 { 0.03 * k as f32 } else { 0.20 + 0.03 * k as f32 }), w, h, kind, mark);
    }
    let kind = c.rng.below(3);
    match kind {
        0 => c.crow(0.20, 2.30, 0.46, 1.0, 0.14, i.front),
        1 => c.sword(lay(-0.12, -0.1).turn(-0.22).size(1.45).z(0.36), i.cloth[0]),
        _ => c.lantern(1.14, 1.62, 0.58, 0.16),
    }
    moss(&mut c, 0.0, 1.75, 0.42, 0.42);
    Item::new(c.d, 1.8).lamp(1.14, 1.2, if kind == 2 { 2.4 } else { 0.01 }, i.lamp(0.9)).gap(0.7).bend(0.12).hop(0.3)
}

/// A house for the dead of one family. Somebody has lit the bowls again.
fn mausoleum(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let (half, wall) = (1.72f32, 2.55f32);
    let up = c.rng.range(1.15, 1.5);
    let (pale, dim) = (i.wall.of(Stuff::Crumpled), i.rock.shade(-0.18));
    c.cut(&[(-half, 0.3), (half, 0.3), (half, wall), (-half, wall)], 0.0, dim.shade(-0.20));
    c.masonry([0.42, wall], 7, 0.52, 0.03, i.stone.shade(-0.18), |_| -half, |_| half);
    // The way in: light behind iron bars.
    let door: Vec<P> = vec![(-0.52, 0.40), (0.52, 0.40), (0.52, 1.62), (0.30, 1.98), (0.0, 2.24), (-0.30, 1.98), (-0.52, 1.62)];
    let rim: Vec<P> = door.iter().map(|p| (p.0 * 1.30, 0.40 + (p.1 - 0.40) * 1.10)).collect();
    c.cut(&rim, 0.07, pale.shade(-0.04));
    c.cut(&door, 0.09, i.glow.shade(-0.16).glow(0.62));
    for k in 0..5 {
        let x = -0.36 + 0.18 * k as f32;
        c.cut(&[(x - 0.032, 0.40), (x + 0.032, 0.40), (x + 0.032, 1.98 - x.abs() * 0.9), (x, 2.16 - x.abs() * 0.9), (x - 0.032, 1.98 - x.abs() * 0.9)], 0.11, i.iron);
    }
    for y in [0.72f32, 1.46] {
        c.slab(0.0, y, 1.02, 0.075, 0.125, i.iron);
    }
    c.chain((-0.30, 1.34), (0.32, 1.10), 0.12, 0.15, 0.14);
    // Columns that carry the roof.
    for (k, x) in [-1.46f32, -0.92, 0.92, 1.46].into_iter().enumerate() {
        let t = if k % 2 == 0 { 0.04 } else { -0.06 };
        c.cut(&[(x - 0.18, 0.42), (x, 0.42), (x, wall - 0.18), (x - 0.145, wall - 0.18)], 0.17, pale.shade(0.10 + t).tilt(-0.4, 0.0));
        c.cut(&[(x, 0.42), (x + 0.18, 0.42), (x + 0.145, wall - 0.18), (x, wall - 0.18)], 0.174, pale.shade(-0.18 + t).tilt(0.45, 0.0));
        c.cut(&[(x - 0.25, 0.38), (x + 0.25, 0.38), (x + 0.19, 0.56), (x - 0.19, 0.56)], 0.20, pale);
        c.cut(&[(x - 0.17, wall - 0.30), (x + 0.17, wall - 0.30), (x + 0.26, wall - 0.06), (x - 0.26, wall - 0.06)], 0.20, pale.shade(0.08));
    }
    // The gable: beam, dark field with a skull, slanting stones with thorns.
    c.cut(&[(-half - 0.24, wall - 0.08), (half + 0.24, wall - 0.08), (half + 0.30, wall + 0.22), (-half - 0.30, wall + 0.22)], 0.24, pale);
    c.cut(&[(-half - 0.05, wall + 0.20), (half + 0.05, wall + 0.20), (0.0, wall + up)], 0.20, dim);
    for s in [-1.0f32, 1.0] {
        let (a, b): (P, P) = ((s * (half + 0.40), wall + 0.18), (0.0, wall + up + 0.24));
        c.cut(&[a, (s * (half + 0.02), wall + 0.18), (0.0, wall + up - 0.10), b], 0.27, pale.shade(if s < 0.0 { 0.06 } else { -0.16 }).tilt(s * 0.35, 0.2));
        for t in [0.18f32, 0.42, 0.66] {
            let (x, y) = (lerp(a.0, b.0, t), lerp(a.1, b.1, t));
            c.cut(&[(x - s * 0.12, y + 0.02), (x + s * 0.10, y - 0.06), (x + s * 0.08, y + 0.34)], 0.26, pale.shade(-0.10));
        }
        c.cut(&[(s * (half + 0.44), wall + 0.16), (s * (half + 0.12), wall + 0.18), (s * (half + 0.20), wall + 0.46), (s * (half + 0.34), wall + 0.92)], 0.30, pale.shade(0.05));
    }
    c.cut(&[(-0.20, wall + up + 0.05), (0.20, wall + up + 0.05), (0.09, wall + up + 0.42), (0.26, wall + up + 0.50), (0.07, wall + up + 0.60), (0.0, wall + up + 1.05), (-0.07, wall + up + 0.60), (-0.26, wall + up + 0.50), (-0.09, wall + up + 0.42)], 0.31, i.iron);
    c.skull(lay(0.0, wall + 0.58).size(0.72).z(0.29), true);
    for s in [-1.0f32, 1.0] {
        let way = curve(&[vec2(s * 0.30, wall + 0.50), vec2(s * 0.62, wall + 0.62), vec2(s * 0.98, wall + 0.34)], 3);
        c.d.lay(&strip(&way, 0.24, 0.03), 0.285, pale.shade(-0.10));
    }
    // Steps, wide and worn.
    for (k, (w, y)) in [(half + 0.34, 0.26f32), (half + 0.56, 0.08), (half + 0.80, -0.10)].into_iter().enumerate() {
        c.cut(&[(-w, y - 0.12), (w, y - 0.12), (w - 0.04, y + 0.12), (w * 0.3, y + 0.10), (w * 0.24, y + 0.15), (-w + 0.04, y + 0.14)], 0.32 + 0.05 * k as f32, i.stone.shade(0.06 - 0.10 * k as f32));
    }
    for s in [-1.0f32, 1.0] {
        c.cut(&[(s * 1.86 - 0.10, 0.10), (s * 1.86 + 0.10, 0.10), (s * 1.86 + 0.07, 0.74), (s * 1.86 - 0.07, 0.74)], 0.44, i.iron);
        c.cut(&[(s * 1.86 - 0.12, 0.70), (s * 1.86 + 0.12, 0.70), (s * 1.86 + 0.30, 0.98), (s * 1.86 - 0.30, 0.98)], 0.46, i.iron.shade(0.08));
    }
    c.leaves((-1.35, 2.2), 0.5, 0.42, 12, 0.34);
    c.leaves((1.40, 0.9), 0.38, 0.55, 10, 0.34);
    c.drift(&[(-half - 0.36, wall + 0.24), (0.0, wall + up + 0.28), (half + 0.36, wall + 0.24)], 0.15, 0.33);
    c.drift(&[(-half - 0.3, 0.40), (half + 0.3, 0.40)], 0.10, 0.40);
    let d = c.d;
    let lean = rng.signed() * 0.16;
    let d = settle(d, rng, 2.4, wall + up, lean, 0.05);
    let mut c = Cutter { d, rng, i };
    moss(&mut c, -1.9, 0.75, 0.34, 0.50);
    moss(&mut c, 1.85, 0.80, 0.28, 0.50);
    Item::new(c.d, 2.45).fire(-1.86, 0.98, 0.52).fire(1.86, 0.98, 0.52).lamp(0.0, 1.3, 4.2, i.lamp(1.3)).sink(0.12).hop(0.3)
}

/// What a figure of stone stands on.
fn pedestal(c: &mut Cutter, half: f32, h: f32, z: f32) {
    let i = c.i;
    let p = i.stone;
    c.cut(&[(-half * 0.86, -0.3), (half * 0.86, -0.3), (half * 0.80, h), (-half * 0.80, h)], z, i.rock.shade(-0.16));
    c.masonry([0.10, h - 0.10], ((h / 0.34).round() as usize).max(1), 0.42, z + 0.03, p, |_| -half * 0.82, |_| half * 0.82);
    c.cut(&[(-half, h - 0.12), (half, h - 0.10), (half * 0.88, h + 0.10), (-half * 0.88, h + 0.10)], z + 0.08, p.shade(0.10));
    c.cut(&[(-half * 1.06, -0.3), (half * 1.06, -0.3), (half * 0.98, 0.18), (-half * 0.98, 0.16)], z + 0.08, p.shade(-0.08));
}

/// He guards this place. Nobody remembers against whom.
fn stone_knight(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let foot = 0.92;
    pedestal(&mut c, 0.96, foot, 0.0);
    let (p, dim) = (i.wall.of(Stuff::Crumpled).shade(-0.06), i.stone.shade(-0.22));
    let k = c.rng.range(0.94, 1.08);
    let t = c.off(0.04);
    c.on(lay(0.0, foot).turn(t).wide(1.0, k).z(0.0), |c| {
        // The cloak behind him, torn at its end.
        c.cut(&[(-0.86, 0.0), (-0.60, 0.16), (-0.42, 0.0), (0.38, 0.0), (0.62, 0.20), (0.90, 0.02), (0.84, 1.2), (0.66, 2.15), (0.30, 2.62), (-0.30, 2.62), (-0.66, 2.15), (-0.80, 1.2)], 0.0, dim.shade(-0.14));
        // Robe in long folds.
        for (m, (a, b, u, w)) in [(-0.62f32, -0.18f32, -0.40f32, -0.12f32), (-0.24, 0.10, -0.16, 0.06), (0.04, 0.40, 0.02, 0.20), (0.30, 0.68, 0.14, 0.42)].into_iter().enumerate() {
            c.cut(&[(a, 0.0), (b, 0.02), (w, 2.0), (u, 2.0)], 0.05 + 0.014 * m as f32, p.shade([0.06, -0.10, 0.02, -0.22][m]).tilt([-0.4, 0.25, -0.2, 0.45][m], 0.0));
        }
        // Breastplate, shoulders with spikes, arms that meet on the grip.
        c.cut(&[(-0.44, 1.42), (0.0, 1.22), (0.44, 1.42), (0.52, 2.10), (0.24, 2.36), (-0.24, 2.36), (-0.52, 2.10)], 0.13, p.shade(0.06));
        c.cut(&[(0.0, 1.22), (0.44, 1.42), (0.52, 2.10), (0.24, 2.36), (0.0, 2.36)], 0.14, p.shade(-0.18).tilt(0.45, 0.1));
        for s in [-1.0f32, 1.0] {
            c.limb(&[(s * 0.62, 2.10), (s * 0.66, 1.66), (s * 0.36, 1.46), (s * 0.05, 1.58)], 0.28, 0.17, 0.17, p.shade(if s < 0.0 { 0.0 } else { -0.16 }));
            c.cut(&[(s * 0.30, 2.42), (s * 0.70, 2.40), (s * 0.86, 2.08), (s * 0.78, 1.90), (s * 0.42, 2.06)], 0.20, p.shade(if s < 0.0 { 0.14 } else { -0.10 }));
            c.cut(&[(s * 0.52, 2.38), (s * 0.70, 2.36), (s * 0.84, 2.78)], 0.185, p.shade(-0.06));
            c.cut(&[(s * 0.70, 2.24), (s * 0.82, 2.12), (s * 1.08, 2.42)], 0.185, p.shade(-0.12));
        }
        // The hood; there is no face in it, only two slits that glow.
        c.cut(&[(-0.40, 2.26), (0.0, 2.14), (0.40, 2.26), (0.38, 2.72), (0.20, 3.06), (0.02, 3.34), (-0.20, 3.04), (-0.38, 2.72)], 0.22, p.shade(0.10));
        c.cut(&[(0.02, 2.16), (0.40, 2.26), (0.38, 2.72), (0.20, 3.06), (0.02, 3.34)], 0.235, p.shade(-0.14).tilt(0.45, 0.1));
        c.cut(&[(-0.21, 2.36), (0.0, 2.26), (0.21, 2.36), (0.20, 2.70), (0.0, 2.94), (-0.20, 2.70)], 0.25, i.dark);
        for s in [-1.0f32, 1.0] {
            c.cut(&[(s * 0.035, 2.60), (s * 0.15, 2.67), (s * 0.13, 2.60)], 0.265, i.hot.glow(1.0));
        }
        c.sword(lay(0.0, -0.02).size(1.86).z(0.26), i.cloth[0]);
        for s in [-1.0f32, 1.0] {
            c.cut(&[(s * 0.13, 1.50), (-s * 0.06, 1.46), (-s * 0.07, 1.60), (s * 0.02, 1.68), (s * 0.15, 1.62)], 0.31, p.shade(0.12 - 0.12 * s));
        }
        c.drift(&[(-0.80, 2.18), (-0.34, 2.46)], 0.10, 0.30);
        c.drift(&[(0.34, 2.46), (0.80, 2.18)], 0.10, 0.30);
        c.drift(&[(-0.22, 3.04), (0.02, 3.32), (0.22, 3.04)], 0.09, 0.29);
    });
    c.leaves((0.62, 0.7), 0.34, 0.5, 10, 0.20);
    if c.rng.chance(0.6) {
        c.crow(-0.70, foot + 2.42 * k, 0.44, -1.0, 0.24, i.front);
    }
    moss(&mut c, 0.0, 1.15, 0.36, 0.22);
    Item::new(c.d, 1.2).lamp(0.0, foot + 2.5, 1.5, i.lamp(0.8)).sink(0.12).hop(0.3)
}

/// A woman of stone with wings; the light in her hands is real.
fn winged_one(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let foot = 0.78;
    pedestal(&mut c, 0.88, foot, 0.0);
    let p = i.wall.of(Stuff::Crumpled);
    let broken = c.rng.below(3);
    c.on(lay(0.0, foot).z(0.0), |c| {
        for s in [-1.0f32, 1.0] {
            // Long feathers, the lowest ones in front.
            for k in 0..7 {
                if broken == 0 && s > 0.0 && k < 2 {
                    continue;
                }
                let t = k as f32 / 6.0;
                let (a, long) = (lerp(1.22, -0.72, t), lerp(2.35, 1.25, t) * c.rng.range(0.92, 1.06));
                let (x, y) = (s * lerp(0.62, 0.30, t), lerp(2.18, 1.66, t));
                let dir = vec2(a.cos() * s, a.sin());
                let n = vec2(-dir.y, dir.x);
                let q = |f: f32, w: f32| -> P { (x + dir.x * long * f + n.x * w, y + dir.y * long * f + n.y * w) };
                let w = 0.19;
                c.cut(&[q(-0.12, -w * 0.6), q(0.55, -w), q(0.86, -w * 0.8), q(1.0, 0.02 * s), q(0.80, w), q(0.40, w), q(-0.12, w * 0.6)], 0.02 + 0.018 * k as f32, p.shade(-0.24 + 0.05 * k as f32 - if s > 0.0 { 0.08 } else { 0.0 }));
            }
            c.limb(&[(s * 0.16, 1.70), (s * 0.46, 2.26), (s * 0.92, 2.42), (s * 1.02, 2.72)], 0.30, 0.05, 0.16, p.shade(if s < 0.0 { 0.04 } else { -0.12 }));
        }
        c.cut(&[(-0.62, 0.0), (-0.30, 0.08), (-0.06, 0.0), (0.24, 0.08), (0.66, 0.0), (0.36, 1.30), (0.34, 1.98), (-0.34, 1.98), (-0.36, 1.30)], 0.18, p.shade(-0.08));
        for (m, (a, b, u, w)) in [(-0.46f32, -0.20f32, -0.24f32, -0.10f32), (-0.02, 0.18, 0.0, 0.08), (0.34, 0.58, 0.14, 0.28)].into_iter().enumerate() {
            c.cut(&[(a, 0.02), (b, 0.03), (w, 1.50), (u, 1.52)], 0.20 + 0.01 * m as f32, p.shade([0.10, -0.24, -0.30][m]).tilt([-0.35, 0.3, 0.45][m], 0.0));
        }
        // Bowed head under a veil.
        c.cut(&[(-0.42, 1.60), (0.44, 1.58), (0.36, 2.18), (0.22, 2.56), (-0.04, 2.70), (-0.28, 2.50), (-0.36, 2.10)], 0.24, p.shade(0.10));
        c.cut(&[(-0.20, 2.02), (0.06, 1.90), (0.20, 2.10), (0.14, 2.42), (-0.06, 2.50), (-0.20, 2.34)], 0.26, i.rock.shade(-0.30));
        c.cut(&[(0.06, 1.62), (0.44, 1.58), (0.36, 2.18), (0.22, 2.56), (-0.04, 2.70), (0.16, 2.30)], 0.275, p.shade(-0.20).tilt(0.4, 0.0));
        for s in [-1.0f32, 1.0] {
            c.limb(&[(s * 0.34, 1.72), (s * 0.42, 1.30), (s * 0.10, 1.16)], 0.22, 0.12, 0.29, p.shade(if s < 0.0 { 0.04 } else { -0.12 }));
        }
        c.lantern(0.0, 1.26, 0.86, 0.32);
        c.drift(&[(-0.26, 2.52), (0.0, 2.72), (0.22, 2.56)], 0.08, 0.34);
        c.drift(&[(-1.0, 2.62), (-0.44, 2.36)], 0.10, 0.34);
    });
    if broken == 0 {
        // Her feathers lie on the ground.
        c.cut(&[(0.62, 0.02), (1.30, 0.10), (1.72, 0.32), (1.24, 0.38), (0.66, 0.26)], 0.16, p.shade(-0.14));
    }
    moss(&mut c, 0.0, 1.25, 0.34, 0.24);
    Item::new(c.d, 1.55).lamp(0.0, foot + 0.9, 3.2, i.lamp(1.2)).sink(0.12).hop(0.3)
}

/// Bars with points.
fn iron(c: &mut Cutter, x: [f32; 2], h: f32, z: f32, paint: Paint) {
    let n = ((x[1] - x[0]) / 0.24).round().max(2.0) as usize;
    for y in [0.22, 0.76] {
        c.cut(&[(x[0] - 0.03, h * y), (x[1] + 0.03, h * y), (x[1] + 0.03, h * y + 0.065), (x[0] - 0.03, h * y + 0.065)], z, paint);
    }
    for k in 0..n {
        let at = lerp(x[0], x[1], (k as f32 + 0.5) / n as f32);
        let (w, up, t) = (0.030, h * if k % 2 == 0 { 1.0 } else { 0.90 }, if c.rng.chance(0.14) { c.rng.signed() * 0.16 } else { 0.0 });
        c.cut(&[(at - w, -0.3), (at + w, -0.3), (at + w + t * 0.6, up - 0.22), (at + 0.085 + t, up - 0.16), (at + t * 1.4, up + 0.08), (at - 0.085 + t, up - 0.16), (at - w + t * 0.6, up - 0.22)], z + 0.02 + 0.004 * (k % 3) as f32, paint);
    }
}

/// The way in. One wing hangs from its last hinge.
fn gate(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    let p = i.iron;
    iron(&mut c, [-2.5, -1.50], 1.62, 0.0, p);
    iron(&mut c, [1.50, 2.5], 1.62, 0.0, p);
    let swing = c.rng.range(0.10, 0.20);
    c.on(lay(-0.98, 0.0).wide(0.94, 1.0).z(0.04), |c| {
        iron(c, [0.0, 0.92], 2.05, 0.0, p);
        c.beam((0.02, 0.44), (0.90, 1.54), 0.06, 0.035, p);
    });
    c.on(lay(0.98, 0.0).turn(-swing).wide(0.70, 1.0).z(0.10), |c| {
        iron(c, [-0.92, 0.0], 2.05, 0.0, p.shade(0.08));
        c.beam((-0.02, 0.44), (-0.90, 1.54), 0.06, 0.035, p);
    });
    for s in [-1.0f32, 1.0] {
        let x = s * 1.24;
        let h = 2.62;
        c.cut(&[(x - 0.30, -0.4), (x + 0.30, -0.4), (x + 0.26, h), (x - 0.26, h)], 0.14, i.rock.shade(-0.24));
        c.masonry([-0.1, h], 9, 0.34, 0.17, i.stone.shade(if s < 0.0 { 0.05 } else { -0.08 }), |_| x - 0.29, |_| x + 0.29);
        c.cut(&[(x - 0.42, h - 0.04), (x + 0.42, h - 0.04), (x + 0.36, h + 0.16), (x - 0.36, h + 0.16)], 0.22, i.wall);
        c.cut(&[(x - 0.30, h + 0.14), (x + 0.30, h + 0.14), (x + 0.10, h + 0.54), (x, h + 0.92), (x - 0.10, h + 0.54)], 0.20, i.stone);
        c.skull(lay(x, h - 0.40).size(0.42).z(0.24), s < 0.0);
        c.drift(&[(x - 0.36, h + 0.16), (x, h + 0.60), (x + 0.36, h + 0.16)], 0.10, 0.25);
    }
    // An arch of iron between the pillars, thorns on it, a lantern below.
    let way = curve(&[vec2(-1.05, 2.56), vec2(-0.55, 3.16), vec2(0.0, 3.42), vec2(0.55, 3.16), vec2(1.05, 2.56)], 3);
    c.d.lay(&strip(&way, 0.10, 0.10), 0.12, p);
    for (k, v) in way.iter().enumerate().skip(1).step_by(2) {
        c.cut(&[(v.x - 0.07, v.y), (v.x + 0.07, v.y), (v.x * 1.16, v.y + if k == way.len() / 2 { 0.62 } else { 0.32 })], 0.11, p);
    }
    c.lantern(0.0, 3.40, 0.86, 0.16);
    c.crow(1.24, 3.42, 0.46, -1.0, 0.24, i.front);
    moss(&mut c, -1.3, 0.85, 0.36, 0.26);
    moss(&mut c, 1.4, 0.85, 0.32, 0.26);
    Item::new(c.d, 2.6).lamp(0.0, 2.95, 3.2, i.lamp(1.1)).sink(0.1).hop(0.2)
}

/// For every one who is missed somebody hangs a light into this tree.
fn tree_with_lanterns(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let (h, lean) = (c.rng.range(4.6, 5.8), c.off(1.0));
    let tips = c.tree(h, lean, h * 0.11, i.beam.shade(-0.12));
    let mut hung = 0;
    let mut light = (0.0, 2.0);
    for (k, (x, y)) in tips.iter().enumerate() {
        if k % 4 != 1 || *y < 1.9 || hung > 3 {
            continue;
        }
        let size = c.rng.range(0.62, 0.86);
        c.hung(lay(*x * 0.92, *y).z(0.14), 0.9, |c| {
            c.beam((0.0, 0.03), (0.0, -0.34), 0.03, 0.0, i.iron);
            c.lantern(0.0, -0.32, size, 0.01);
        });
        if hung == 1 {
            light = (*x * 0.92, *y - 0.6);
        }
        hung += 1;
    }
    let (x, y) = tips[0];
    c.crow(x, y - 0.10, 0.46, 1.0, 0.14, i.front);
    stone(&mut c, lay(0.92, 0.0).turn(-0.16).z(0.16), 0.66, 1.05, 0, Some(Mark::Skull));
    moss(&mut c, 0.1, 1.35, 0.36, 0.28);
    Item::new(c.d, h * 0.30).lamp(light.0, light.1, 4.0, i.lamp(1.2)).bend(0.22).sink(0.1).hop(0.4)
}

/// It is ready. For whom?
fn open_grave(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    stone(&mut c, lay(-0.62, 0.0).turn(0.05).z(0.0), 1.06, 2.05, 1, None);
    let earth = i.plank.of(Stuff::Crumpled).shade(-0.30);
    c.cut(&[(0.10, -0.2), (2.0, -0.2), (1.80, 0.24), (1.46, 0.62), (1.12, 0.92), (0.82, 0.74), (0.50, 0.56), (0.24, 0.22)], 0.10, earth);
    c.cut(&[(0.70, -0.1), (2.0, -0.2), (1.78, 0.20), (1.44, 0.52), (1.14, 0.80), (1.04, 0.40)], 0.13, earth.shade(-0.24).tilt(0.4, 0.0));
    for k in 0..6 {
        let (x, y) = (0.45 + 0.24 * k as f32, c.rng.range(0.08, 0.42));
        c.boulder(x, y, 0.09, 0.12, 0.15, i.stone);
    }
    // The shovel still stands in the heap.
    c.on(lay(1.06, 0.62).turn(-0.20).z(0.17), |c| {
        c.beam((0.0, 0.0), (0.0, 1.22), 0.065, 0.0, i.plank.shade(0.10));
        c.beam((-0.15, 1.22), (0.15, 1.24), 0.075, 0.012, i.plank);
        c.cut(&[(-0.17, 0.12), (0.17, 0.12), (0.15, -0.22), (0.0, -0.36), (-0.15, -0.22)], 0.02, i.iron);
    });
    // The hole, and the box that waits beside it.
    c.cut(&[(-1.50, -0.30), (0.42, -0.30), (0.30, 0.14), (-0.10, 0.10), (-0.60, 0.16), (-1.36, 0.12)], 0.19, i.dark.shade(-0.2));
    c.on(lay(-1.46, 0.02).turn(-0.12).z(0.15), |c| {
        c.cut(&[(-0.24, 0.0), (0.24, 0.0), (0.38, 1.30), (0.20, 1.78), (-0.20, 1.78), (-0.38, 1.30)], 0.0, i.beam);
        c.cut(&[(-0.18, 0.06), (0.18, 0.06), (0.30, 1.28), (0.15, 1.70), (-0.15, 1.70), (-0.30, 1.28)], 0.02, i.plank);
        c.cut(&[(-0.045, 0.20), (0.045, 0.20), (0.045, 1.04), (0.20, 1.06), (0.20, 1.16), (0.045, 1.16), (0.045, 1.50), (-0.045, 1.50), (-0.045, 1.16), (-0.20, 1.16), (-0.20, 1.06), (-0.045, 1.04)], 0.04, i.iron);
    });
    c.lantern(0.42, 0.98, 0.76, 0.22);
    c.beam((0.42, -0.2), (0.40, 1.04), 0.06, 0.20, i.beam);
    moss(&mut c, -0.6, 1.25, 0.26, 0.24);
    Item::new(c.d, 1.9).lamp(0.42, 0.7, 2.8, i.lamp(1.2)).gap(1.2).hop(0.3)
}

/// The law of this land, as a warning at the road.
fn gibbet(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let h = c.rng.range(4.1, 4.8);
    c.limb(&[(-0.62, -0.5), (-0.58, h * 0.5), (-0.66, h + 0.12)], 0.30, 0.19, 0.0, i.beam);
    c.beam((-0.86, h - 0.16), (1.30, h - 0.04), 0.19, 0.03, i.beam.shade(0.08));
    c.beam((-0.60, h - 1.05), (0.42, h - 0.14), 0.13, -0.02, i.beam.shade(-0.08));
    c.beam((-1.0, -0.1), (-0.60, 0.95), 0.13, 0.035, i.beam);
    c.beam((-0.20, -0.1), (-0.60, 0.95), 0.13, 0.04, i.beam);
    c.chain((0.92, h - 0.12), (0.92, h - 0.86), 0.0, 0.17, 0.05);
    let bars = i.iron;
    c.hung(lay(0.92, h - 0.80).z(0.04), 2.3, |c| {
        // Bones inside, bars around them.
        c.skull(lay(0.04, -0.62).size(0.50).turn(0.24).z(0.05), true);
        c.beam((0.0, -0.86), (-0.02, -1.55), 0.07, 0.04, i.bone);
        for k in 0..4 {
            let y = -0.98 - 0.13 * k as f32;
            c.limb(&[(-0.24 + 0.03 * k as f32, y - 0.08), (0.0, y), (0.24 - 0.03 * k as f32, y - 0.08)], 0.055, 0.045, 0.055, i.bone.shade(-0.08));
        }
        for x in [-1.0f32, -0.52, 0.0, 0.52, 1.0] {
            c.limb(&[(0.0, 0.0), (x * 0.36, -0.30), (x * 0.44, -0.80), (x * 0.42, -1.72), (x * 0.24, -1.98), (0.0, -2.10)], 0.055, 0.050, 0.09 + 0.004 * (x + 1.0), bars);
        }
        for (y, w) in [(-0.36f32, 0.40f32), (-1.0, 0.46), (-1.66, 0.45)] {
            c.cut(&[(-w, y), (0.0, y - 0.06), (w, y), (w, y + 0.085), (0.0, y + 0.03), (-w, y + 0.085)], 0.115, bars);
        }
        c.cut(&[(-0.09, -2.05), (0.09, -2.05), (0.0, -2.46)], 0.10, bars);
    });
    c.crow(-0.10, h + 0.05, 0.50, 1.0, 0.07, i.front);
    c.skull(lay(-0.60, 1.86).size(0.50).z(0.09), false);
    c.drift(&[(-0.8, h + 0.02), (1.28, h + 0.06)], 0.09, 0.08);
    moss(&mut c, -0.6, 0.95, 0.36, 0.14);
    Item::new(c.d, 1.45).lamp(0.92, h - 1.5, 1.8, i.lamp(0.7)).bend(0.35).hop(0.4)
}

// ---------------------------------------------------------------- beside the road

fn small_stones(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let first = c.rng.below(4);
    for (k, (x, w, h, t)) in [(-0.46f32, 0.58f32, 0.94f32, 0.14f32), (0.32, 0.50, 0.74, -0.20)].into_iter().enumerate() {
        stone(&mut c, lay(x, 0.0).turn(t).z(0.06 * k as f32), w, h, (k + first) % 4, None);
    }
    moss(&mut c, 0.0, 0.85, 0.24, 0.16);
    Item::new(c.d, 0.85).gap(1.3).hop(0.5)
}

fn iron_piece(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let t = c.off(0.07);
    c.on(lay(0.0, 0.0).turn(t), |c| iron(c, [-1.05, 1.05], 0.98, 0.0, i.iron));
    moss(&mut c, 0.0, 1.05, 0.20, 0.07);
    Item::new(c.d, 1.1).gap(0.8).hop(0.4)
}

fn candles(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.boulder(0.0, -0.12, 0.66, 0.40, 0.0, i.stone);
    c.skull(lay(0.02, 0.42).size(0.42).turn(-0.12).z(0.07), true);
    for (x, h) in [(-0.44f32, 0.34f32), (-0.30, 0.20), (0.36, 0.28), (0.50, 0.44), (0.14, 0.14)] {
        let y = 0.14;
        c.cut(&[(x - 0.055, y), (x + 0.055, y), (x + 0.050, y + h), (x + 0.01, y + h - 0.04), (x - 0.050, y + h + 0.02)], 0.11, i.bone);
        c.cut(&[(x - 0.040, y + h), (x + 0.040, y + h), (x + 0.012, y + h + 0.17)], 0.125, i.hot.glow(1.0));
    }
    moss(&mut c, 0.0, 0.80, 0.16, 0.14);
    Item::new(c.d, 0.8).lamp(0.0, 0.5, 2.0, i.lamp(1.0)).gap(2.0).hop(0.5)
}

fn lantern_pole(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let t = c.off(0.10);
    c.on(lay(0.0, 0.0).turn(t), |c| {
        c.limb(&[(0.0, -0.4), (0.04, 0.6), (-0.03, 1.14)], 0.11, 0.07, 0.0, i.beam);
        c.limb(&[(-0.03, 1.10), (0.22, 1.18), (0.42, 1.02)], 0.06, 0.045, 0.02, i.iron);
        c.lantern(0.42, 1.04, 0.62, 0.03);
    });
    stone(&mut c, lay(-0.46, 0.0).turn(0.2).z(0.05), 0.42, 0.58, 0, None);
    moss(&mut c, 0.0, 0.60, 0.20, 0.13);
    Item::new(c.d, 0.7).lamp(0.42, 0.75, 2.4, i.lamp(1.1)).gap(2.0).hop(0.5)
}

// ---------------------------------------------------------------- far away

fn far_stones(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    let first = c.rng.below(3);
    for k in 0..5 {
        let (x, h, w, t) = (-1.15 + 0.56 * k as f32, c.rng.range(0.62, 1.25), 0.19, c.rng.signed() * 0.18);
        let p = i.stone.shade(c.rng.range(-0.16, 0.12));
        c.on(lay(x, 0.0).turn(t).z(0.02 * (k % 2) as f32), |c| match (k + first) % 3 {
            0 => c.cut(&[(-w, -0.4), (w, -0.4), (w, h * 0.62), (0.0, h), (-w, h * 0.62)], 0.0, p),
            1 => c.cut(&[(-0.07, -0.4), (0.07, -0.4), (0.07, h * 0.60), (0.24, h * 0.60), (0.24, h * 0.76), (0.07, h * 0.76), (0.07, h), (-0.07, h), (-0.07, h * 0.76), (-0.24, h * 0.76), (-0.24, h * 0.60), (-0.07, h * 0.60)], 0.0, p),
            _ => c.cut(&[(-w, -0.4), (w, -0.4), (w, h * 0.55), (0.02, h * 0.72), (-w, h * 0.95)], 0.0, p),
        });
    }
    Item::new(c.d, 1.35).gap(0.7).sink(0.05)
}

fn far_crypt(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    let p = i.stone;
    c.cut(&[(-0.82, -0.4), (0.82, -0.4), (0.82, 1.02), (-0.82, 1.02)], 0.0, i.rock.shade(-0.2));
    for x in [-0.66f32, -0.36, 0.36, 0.66] {
        c.slab(x, -0.2, 0.15, 1.24, 0.03, p.shade(0.08));
    }
    c.cut(&[(-0.20, -0.1), (0.20, -0.1), (0.20, 0.55), (0.0, 0.86), (-0.20, 0.55)], 0.03, i.glow);
    c.cut(&[(-1.02, 1.0), (1.02, 1.0), (0.94, 1.18), (0.10, 1.80), (0.0, 2.34), (-0.10, 1.80), (-0.94, 1.18)], 0.06, p);
    c.cut(&[(-0.54, 1.18), (0.54, 1.18), (0.0, 1.58)], 0.08, i.rock.shade(-0.25));
    Item::new(c.d, 1.05).gap(2.4).sink(0.1)
}

// ---------------------------------------------------------------- in front of everything

fn front_iron(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.7);
    let p = i.front.shade(0.02);
    c.beam((-1.62, 0.28), (1.62, 0.22), 0.08, -0.06, p);
    for k in 0..7 {
        let (x, h, t) = (-1.38 + 0.46 * k as f32, if k % 2 == 0 { 0.86 } else { 0.70 }, c.rng.signed() * 0.06);
        c.cut(&[(x - 0.042, -0.6), (x + 0.042, -0.6), (x + 0.042 + t, h - 0.26), (x + 0.11 + t, h - 0.20), (x + t, h), (x - 0.11 + t, h - 0.20), (x - 0.042 + t, h - 0.26)], -0.04, p);
    }
    Item::new(c.d, 1.8).gap(6.0).sink(0.0).hop(0.0)
}

fn front_stone(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.4);
    let p = i.front.shade(0.03);
    c.on(lay(-0.30, 0.0).turn(0.14).z(-0.05), |c| {
        c.cut(&[(-0.36, -0.6), (0.36, -0.6), (0.36, 0.30), (0.20, 0.50), (0.0, 0.60), (-0.20, 0.50), (-0.36, 0.30)], 0.0, p);
    });
    c.on(lay(0.62, -0.1).turn(-0.20).z(-0.04), |c| {
        c.cut(&[(-0.10, -0.6), (0.10, -0.6), (0.09, 0.34), (0.30, 0.34), (0.30, 0.50), (0.09, 0.50), (0.10, 0.74), (-0.10, 0.74), (-0.09, 0.50), (-0.30, 0.50), (-0.30, 0.34), (-0.09, 0.34)], 0.0, p.shade(0.04));
    });
    c.crow(-0.36, 0.52, 0.40, 1.0, -0.02, p);
    Item::new(c.d, 1.4).gap(8.0).sink(0.0).hop(0.0)
}

fn bough_with_lantern(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let side = if c.rng.chance(0.5) { 1.0 } else { -1.0 };
    c.bough(side, i.front.shade(0.03));
    let x = -0.92 * side;
    c.hung(lay(x, 0.44).z(0.03), 1.2, |c| {
        c.beam((0.0, 0.03), (0.0, -0.36), 0.035, 0.0, i.front);
        c.lantern(0.0, -0.32, 1.05, 0.01);
    });
    c.crow(0.55 * side, 1.32, 0.56, -side, 0.03, i.front.shade(0.02));
    Item::new(c.d, 2.6).gap(16.0).lamp(x, -0.3, 3.0, i.lamp(0.9)).sink(0.0).hop(0.0).bend(0.25)
}
