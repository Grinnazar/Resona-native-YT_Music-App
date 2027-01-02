//! A field where two armies met: arms in the ground, machines that came too late, the bones of a giant.

use std::sync::Arc;

use egui::vec2;

use super::arms::axe;
use super::fields::far_black_tree;
use super::parts::{Cutter, Inks, Mark, P};
use super::village::{mound, settle};
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::paper::{Paint, Stuff, curve, disc, lay, strip};
use crate::tale::saga::props::{Item, Kit};

pub fn kit(i: &Inks, rng: &mut Rng) -> Kit {
    Kit {
        near: [
            standards(rng, i).often(1.5),
            ribs(rng, i).often(0.8).gap(1.5),
            siege_tower(rng, i).often(0.7).gap(1.8),
            catapult(rng, i).often(0.8).gap(1.5),
            heap_of_arms(rng, i).often(1.2),
            barricade(rng, i).often(1.3),
            giants_skull(rng, i).often(0.6).gap(1.8),
            tree_of_shields(rng, i).often(0.9),
        ]
        .map(Arc::new)
        .into(),
        side: [arrows(rng, i).often(1.6), last_sword(rng, i).often(1.2), broken_wheel(rng, i).often(0.9), war_horn(rng, i).often(0.7), skulls(rng, i).often(0.7)].map(Arc::new).into(),
        hill: [far_lances(rng, i).often(1.1), far_tower(rng, i).often(0.6), far_ribs(rng, i).often(0.6), far_black_tree(rng, i).often(1.0)].map(Arc::new).into(),
        front: [front_lances(rng, i), front_shield(rng, i)].map(Arc::new).into(),
        above: vec![Arc::new(bough_with_rags(rng, i))],
        ..Kit::default()
    }
}

/// Grass and earth that grow up around everything that stays lying.
fn grown_in(c: &mut Cutter, x: f32, half: f32, h: f32, z: f32) {
    let i = c.i;
    for (k, (p, up)) in [(i.turf.shade(-0.20), 1.0f32), (i.turf.shade(0.02), 0.62)].into_iter().enumerate() {
        let w = half * (1.0 - 0.10 * k as f32);
        let mut l: Vec<P> = vec![(x - w, -0.45), (x + w, -0.45)];
        let n = (w * 7.0).round().max(5.0) as usize;
        for m in 0..n {
            let t = 1.0 - 2.0 * (m as f32 + 0.5) / n as f32;
            let top = h * up * (1.0 - t * t * 0.75) * c.rng.range(0.55, 1.25);
            l.push((x + (t + 0.7 / n as f32) * w, top * 0.30));
            l.push((x + t * w + c.rng.signed() * 0.05, top));
        }
        c.cut(&l, z + 0.05 * k as f32, p);
    }
    c.drift(&[(x - half * 0.8, h * 0.22), (x + half * 0.8, h * 0.20)], h * 0.32, z + 0.10);
}

/// Standards of both sides. The wind does not care which one won.
fn standards(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let first = c.rng.below(3);
    for (k, (x, h, t)) in [(-0.95f32, 3.4f32, 0.20f32), (0.92, 2.9, -0.26), (0.0, 4.5, -0.05)].into_iter().enumerate() {
        let (h, t) = (h * c.rng.range(0.92, 1.10), t + c.rng.signed() * 0.06);
        let cloth = i.cloth[(k + first) % 3];
        c.on(lay(x, 0.0).turn(t).z(0.20 * k as f32), |c| {
            c.lance(lay(0.0, 0.0).wide(1.5, 1.0), h, false);
            if k == 2 {
                // The largest one hangs from a bar under the skull of a beast.
                let mark = Some([Mark::Claw, Mark::Sun, Mark::Skull][first]);
                c.banner(0.0, h - 0.62, 1.10, 2.05, 0.05, cloth, mark);
                c.skull(lay(0.0, h - 0.30).size(0.46).z(0.13), false);
                c.antlers(lay(0.0, h - 0.14).size(0.62).z(0.11), 2);
            } else {
                c.flag(0.04, h - 0.42, 1.25, 0.92, 0.04, cloth);
                c.cut(&[(0.05, h - 0.42), (0.38, h - 0.50), (0.34, h - 1.12), (0.05, h - 1.20)], 0.07, cloth.shade(-0.24).of(Stuff::Cloth));
            }
        });
    }
    c.shield(lay(-0.52, 0.42).size(0.92).turn(0.24).z(0.50), 1, i.cloth[first]);
    c.helmet(lay(0.62, -0.02).size(0.46).turn(-0.3).z(0.52), 1);
    for (x, a) in [(-1.35f32, 0.35f32), (0.28, -0.24), (1.30, -0.42)] {
        c.arrow(lay(x, 0.05).turn(a).size(0.95).z(0.48), i.bone);
    }
    grown_in(&mut c, 0.0, 1.5, 0.34, 0.54);
    Item::new(c.d, 1.5).bend(0.45).hop(0.4)
}

/// Older than the battle. Both armies fought around them as if they were trees.
fn ribs(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.020, rng, i);
    let far = Paint::fade(i.bone.shade(-0.30).top, i.rock.top);
    let near = Paint::fade(i.bone.top, i.bone.shade(-0.24).low);
    for (row, paint) in [far, near].into_iter().enumerate() {
        for k in 0..6 {
            let x = -1.20 + 0.66 * k as f32 + if row == 0 { 0.34 } else { 0.0 };
            let mut h = [2.7, 3.9, 4.7, 4.4, 3.4, 2.2][k] * c.rng.range(0.93, 1.05);
            if row == 1 && k == 3 {
                h *= 0.55;
            }
            let way = curve(&[vec2(x + 0.20, -0.5), vec2(x - 0.34, h * 0.36), vec2(x - 0.18, h * 0.76), vec2(x + 0.60, h)], 3);
            let z = 0.14 * row as f32 + 0.025 * (k % 3) as f32;
            c.d.lay(&strip(&way, 0.34, if row == 1 && k == 3 { 0.16 } else { 0.02 }), z, paint);
            // The inner side lies in the shade.
            let inner: Vec<_> = way.iter().map(|p| *p + vec2(0.075, -0.03)).collect();
            c.d.lay(&strip(&inner[..inner.len() - 1], 0.11, 0.02), z + 0.012, paint.shade(-0.30));
        }
    }
    for k in 0..9 {
        // The spine.
        let (x, h) = (-1.75 + 0.47 * k as f32, c.rng.range(0.42, 0.62));
        c.cut(&[(x - 0.21, -0.1), (x + 0.21, -0.1), (x + 0.17, h * 0.5), (x + 0.05, h * 0.55), (x + 0.10, h * 1.2), (x - 0.06, h * 0.60), (x - 0.19, h * 0.45)], 0.24 + 0.015 * (k % 2) as f32, near.shade(-0.06));
    }
    c.skull(lay(-2.10, 0.62).size(1.55).turn(0.26).z(0.30), false);
    // What is left of a tent somebody had put up between them.
    let cloth = i.cloth[0].shade(-0.12);
    let (long, j) = (c.rng.range(1.3, 1.8), c.rng.signed() * 0.12);
    c.hung(lay(0.10, 3.60).z(0.24), long, |c| {
        c.cut(&[(-0.55, 0.14), (0.62, 0.0), (0.66, -long * 0.5), (0.50, -long * 0.86), (0.36, -long * 0.6), (0.12, -long + j), (-0.12, -long * 0.66), (-0.36, -long * 0.82), (-0.42, -long * 0.4)], 0.0, cloth);
    });
    for (x, y, a) in [(-1.72f32, 1.10f32, -0.5f32), (-2.42, 1.18, 0.34), (0.62, 0.30, -0.35)] {
        c.arrow(lay(x, y).turn(a).size(0.86).z(0.36), i.cloth[2]);
    }
    grown_in(&mut c, 0.0, 2.55, 0.42, 0.40);
    Item::new(c.d, 2.7).bend(0.12).sink(0.15).hop(0.3)
}

/// It never reached the wall.
fn siege_tower(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let (a, b, h) = (1.32f32, 0.98f32, 5.2f32);
    let at = |s: f32, y: f32| s * lerp(a, b, (y / h).clamp(0.0, 1.0));
    c.cut(&[(-a, 0.2), (a, 0.2), (at(1.0, h), h + 0.05), (0.52, h - 0.62), (0.20, h - 0.05), (-0.22, h - 0.80), (-0.52, h - 0.2), (at(-1.0, h), h - 0.30)], 0.0, i.dark);
    for k in 0..17 {
        // Boards; the enemy has shot some of them away.
        if k % 4 != 1 && c.rng.chance(0.16) {
            continue;
        }
        let (lo, up) = (0.30 + 0.285 * k as f32, 0.30 + 0.285 * (k as f32 + 0.92));
        let short = if c.rng.chance(0.28) { c.rng.range(0.3, 0.8) } else { 0.0 };
        let (l, r) = if k % 2 == 0 { (at(-1.0, lo) + short, at(1.0, lo)) } else { (at(-1.0, lo), at(1.0, lo) - short) };
        let t = c.rng.range(-0.20, 0.08);
        c.cut(&[(l, lo), (r - 0.04, lo + 0.02), (r, (lo + up) * 0.5), (r - 0.07, up), (l + 0.05, up - 0.02), (l - 0.02, (lo + up) * 0.5)], 0.03 + 0.008 * (k % 3) as f32, i.plank.shade(t).of(Stuff::Strips));
    }
    for (x, y) in [(-0.36f32, 2.05f32), (0.40, 3.35)] {
        // Slits for the archers, a light still burns behind one of them.
        c.slab(x, y, 0.20, 0.52, 0.065, if y < 3.0 { i.glow } else { i.dark });
    }
    for s in [-1.0f32, 1.0] {
        c.beam((at(s, 0.0), 0.0), (at(s, h), h + if s > 0.0 { 0.42 } else { -0.1 }), 0.20, 0.10, i.beam);
    }
    for (k, y) in [0.45f32, 1.65, 2.95, 4.20].into_iter().enumerate() {
        c.beam((at(-1.0, y) - 0.14, y), (at(1.0, y) + 0.14, y + 0.05), 0.17, 0.12, i.beam.shade(0.06));
        if k < 3 {
            let (s, up) = (if k % 2 == 0 { 1.0 } else { -1.0 }, y + 1.2);
            c.beam((at(-s, y), y), (at(s, up), up), 0.12, 0.085, i.beam.shade(-0.06));
        }
    }
    // Wet hides against fire arrows.
    c.banner(-0.42, 4.24, 0.98, 1.05, 0.16, i.cloth[1].shade(-0.22), None);
    c.banner(0.48, 2.98, 0.90, 1.12, 0.17, i.cloth[0].shade(-0.20), Some(Mark::Claw));
    // The bridge at the top broke off and hangs from one chain.
    c.on(lay(at(1.0, 4.1), 4.1).turn(-1.02).z(0.14), |c| {
        c.boards([-0.10, 0.14], 1, 0.0, i.plank.shade(0.06), |_| 0.0, |_| 1.45);
        for x in [0.25f32, 0.70, 1.15] {
            c.beam((x, -0.16), (x + 0.02, 0.22), 0.10, 0.03, i.beam);
        }
        c.cut(&[(1.38, -0.10), (1.78, -0.04), (1.50, 0.02), (1.70, 0.12), (1.38, 0.14)], 0.012, i.plank);
    });
    c.chain((at(1.0, 5.2), 5.2), (1.62, 3.12), 0.10, 0.17, 0.20);
    c.flag(at(-1.0, h) + 0.02, h + 0.72, 0.95, 0.55, 0.12, i.cloth[2]);
    c.beam((at(-1.0, h), h - 0.4), (at(-1.0, h) + 0.02, h + 0.80), 0.08, 0.10, i.beam);
    let d = c.d;
    let (lean, sag) = (rng.range(0.40, 0.62) * if rng.chance(0.5) { 1.0 } else { -1.0 }, 0.03);
    let d = settle(d, rng, 1.6, h, lean, sag);
    let mut c = Cutter { d, rng, i };
    c.wheel(lay(-0.92, 0.42).z(0.24), 0.62);
    c.wheel(lay(0.98, 0.30).z(0.24).turn(0.3), 0.62);
    for _ in 0..9 {
        let (x, y, k) = (c.rng.signed() * 0.95, c.rng.range(0.9, 4.6), c.rng.range(0.3, 1.1));
        let s = if c.rng.chance(0.5) { 1.0 } else { -1.0 };
        let cloth = i.bone;
        c.arrow(lay(x, y).turn(s * k).size(0.78).z(0.20), cloth);
    }
    grown_in(&mut c, 0.0, 1.8, 0.40, 0.34);
    Item::new(c.d, 1.95).smoke(0.1, h - 0.2, 0.75).lamp(-0.3, 2.3, 2.8, i.lamp(0.9)).sink(0.12).hop(0.3).bend(0.2)
}

/// It threw stones as large as sheep; one still lies in its sling.
fn catapult(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let wood = i.beam;
    for (z, t) in [(0.0f32, -0.14f32), (0.30, 0.06)] {
        c.beam((-1.95, 0.44), (1.80, 0.38), 0.22, z, wood.shade(t));
        c.beam((-0.92, 0.42), (0.06, 2.66), 0.20, z + 0.02, wood.shade(t));
        c.beam((1.02, 0.40), (0.10, 2.66), 0.20, z + 0.035, wood.shade(t));
        c.beam((-0.52, 1.30), (0.68, 1.26), 0.13, z + 0.05, wood.shade(t));
    }
    // The long arm, wrapped with rope where it once cracked.
    let k = c.rng.range(0.94, 1.05);
    let (p, q): (P, P) = ((-1.22, 1.30), (2.22 * k, 4.55 * k));
    c.limb(&[p, (0.08, 2.50), (1.2, 3.62), q], 0.27, 0.10, 0.17, i.plank);
    let at = |t: f32| (lerp(0.08, q.0, t), lerp(2.52, q.1, t));
    for t in [0.10f32, 0.18, 0.26, 0.62, 0.70] {
        let (x, y) = at(t);
        c.beam((x - 0.13, y + 0.12), (x + 0.10, y - 0.14), 0.075, 0.20, i.straw.shade(-0.12));
    }
    c.d.lay(&disc(0.17, 8).into_iter().map(|v| v + vec2(0.08, 2.52)).collect::<Vec<_>>(), 0.40, i.iron);
    // The weight: a box of stones between iron bands.
    c.on(lay(-1.24, 1.38).turn(0.10).z(0.20), |c| {
        c.cut(&[(-0.06, 0.02), (0.06, 0.02), (0.36, -0.36), (-0.36, -0.36)], 0.0, i.iron);
        c.slab(0.0, -1.02, 0.98, 0.70, 0.02, i.dark);
        c.boards([-1.02, -0.32], 4, 0.035, i.plank.shade(-0.10), |_| -0.49, |_| 0.49);
        for x in [-0.36f32, 0.36] {
            c.slab(x, -1.05, 0.10, 0.76, 0.08, i.iron);
        }
        c.boulder(-0.12, -0.36, 0.30, 0.26, 0.01, i.stone);
    });
    let long = 1.55;
    c.hung(lay(q.0 - 0.02, q.1 - 0.02).z(0.15), long, |c| {
        for s in [-1.0f32, 1.0] {
            c.beam((0.0, 0.0), (s * 0.24, -1.08), 0.035, 0.0, i.straw.shade(-0.25));
        }
        c.cut(&[(-0.24, -1.02), (-0.10, -0.88), (0.12, -0.90), (0.26, -1.04), (0.22, -1.30), (0.02, -1.44), (-0.20, -1.32)], 0.02, i.stone);
        c.cut(&[(-0.30, -1.04), (-0.18, -1.12), (0.0, -1.20), (0.18, -1.12), (0.30, -1.04), (0.20, -1.42), (0.0, -1.55), (-0.20, -1.42)], 0.045, i.cloth[1].shade(-0.2));
    });
    c.wheel(lay(-1.42, 0.40).z(0.38), 0.52);
    c.wheel(lay(1.36, 0.36).z(0.38), 0.52);
    c.boulder(2.20, -0.1, 0.34, 0.56, 0.10, i.stone);
    c.boulder(1.86, -0.1, 0.30, 0.42, 0.20, i.stone.shade(-0.14));
    c.boulder(2.08, 0.36, 0.24, 0.36, 0.05, i.stone.shade(0.08));
    c.shield(lay(-0.30, 0.50).size(0.96).turn(0.16).z(0.46), 0, i.cloth[2]);
    c.arrow(lay(-1.55, 0.75).turn(0.6).size(0.8).z(0.42), i.bone);
    c.arrow(lay(0.62, 1.35).turn(-0.7).size(0.8).z(0.40), i.bone);
    grown_in(&mut c, 0.0, 2.1, 0.30, 0.50);
    c.drift(&[(-0.7, 1.02), (0.08, 2.78), (0.8, 1.06)], 0.10, 0.42);
    Item::new(c.d, 2.4).bend(0.25).hop(0.3)
}

/// Somebody gathered everything and then left without it.
fn heap_of_arms(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    for (k, (x, t, h)) in [(-0.62f32, 0.42f32, 2.5f32), (0.70, -0.40, 2.7), (-0.22, 0.10, 3.1), (0.34, -0.16, 2.3)].into_iter().enumerate() {
        let (t, h) = (t + c.rng.signed() * 0.08, h * c.rng.range(0.9, 1.1));
        c.lance(lay(x, 0.0).turn(t).wide(1.4, 1.0).z(0.03 * k as f32), h, k == 3);
    }
    c.flag(-0.52, 2.74, 0.95, 0.72, 0.05, i.cloth[1]);
    let earth = i.plank.of(Stuff::Crumpled).shade(-0.34);
    c.cut(&[(-1.55, -0.3), (1.55, -0.3), (1.10, 0.30), (0.62, 0.72), (0.10, 0.98), (-0.42, 0.80), (-1.02, 0.42)], 0.14, earth);
    let first = c.rng.below(3);
    for (k, (x, y, s, t)) in [(-0.78f32, 0.52f32, 0.98f32, 0.30f32), (0.72, 0.62, 1.04, -0.24), (0.0, 1.06, 1.00, 0.06), (1.22, 0.22, 0.66, -0.7), (-1.22, 0.20, 0.62, 0.9)].into_iter().enumerate() {
        c.shield(lay(x, y).size(s).turn(t).z(0.18 + 0.05 * (k % 3) as f32), (k + first) % 3, i.cloth[(k + first) % 3]);
    }
    for (x, y, t) in [(-0.34f32, 0.30f32, 0.52f32), (0.42, 0.28, -0.62), (0.96, 0.08, 0.34)] {
        c.sword(lay(x, y).turn(t).size(1.45).z(0.33), i.cloth[0]);
    }
    c.helmet(lay(0.02, 0.10).size(0.62).turn(0.08).z(0.42), first);
    c.skull(lay(-0.55, 0.16).size(0.42).turn(0.4).z(0.44), false);
    axe(&mut c, lay(0.62, 0.02).turn(-0.9).size(1.0).z(0.41));
    c.crow(0.08, 1.52, 0.46, -1.0, 0.36, i.front);
    grown_in(&mut c, 0.0, 1.55, 0.26, 0.48);
    c.drift(&[(-1.1, 0.40), (-0.4, 0.86), (0.2, 1.02), (1.0, 0.44)], 0.12, 0.30);
    Item::new(c.d, 1.65).bend(0.25).hop(0.4)
}

/// Sharp stakes against horses.
fn barricade(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    let half = c.rng.range(1.5, 1.9);
    c.beam((-half - 0.25, 0.86), (half + 0.25, 0.92), 0.22, 0.14, i.beam);
    let n = 5;
    for k in 0..n {
        let x = lerp(-half, half, k as f32 / (n as f32 - 1.0)) + c.rng.signed() * 0.08;
        for (m, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let (h, w) = (c.rng.range(1.7, 2.35), 0.085);
            let lean = s * c.rng.range(0.46, 0.66);
            let t = c.rng.range(-0.16, 0.12);
            c.cut(&[(x - lean - w, -0.3), (x - lean + w, -0.3), (x + lean + w, h - 0.42), (x + lean * 1.24, h), (x + lean - w, h - 0.36)], if m == 0 { 0.04 } else { 0.22 } + 0.012 * (k % 2) as f32, i.plank.shade(t).of(Stuff::Bark));
            c.cut(&[(x + lean - w * 1.1, h - 0.38), (x + lean + w * 1.1, h - 0.44), (x + lean * 1.24, h)], if m == 0 { 0.055 } else { 0.24 } + 0.012 * (k % 2) as f32, i.straw.of(Stuff::Bark).shade(-0.10));
        }
        c.beam((x - 0.13, 0.74), (x + 0.13, 1.04), 0.09, 0.27, i.straw.shade(-0.20));
    }
    c.shield(lay(-half * 0.52, 1.18).size(0.98).turn(0.5).z(0.30), 2, i.cloth[0]);
    c.helmet(lay(half * 0.56, 1.66).size(0.50).turn(-0.4).z(0.30), 2);
    let (long, j) = (c.rng.range(0.8, 1.15), c.rng.signed() * 0.1);
    c.hung(lay(0.12, 1.02).z(0.30), long, |c| {
        c.cut(&[(-0.36, 0.06), (0.34, 0.03), (0.38, -long * 0.6), (0.20, -long * 0.9), (0.10, -long * 0.6), (-0.08 + j, -long), (-0.18, -long * 0.62), (-0.36, -long * 0.8)], 0.0, i.cloth[1]);
    });
    for (x, a) in [(-0.95f32, 0.5f32), (0.52, -0.35), (1.32, 0.2)] {
        c.arrow(lay(x, 0.02).turn(a).size(0.9).z(0.33), i.bone);
    }
    grown_in(&mut c, 0.0, half + 0.35, 0.32, 0.36);
    c.drift(&[(-half - 0.2, 0.97), (half + 0.2, 1.02)], 0.10, 0.28);
    Item::new(c.d, half + 0.55).bend(0.2).gap(0.8).hop(0.4)
}

/// Somebody lives in it: there is a light behind one eye.
fn giants_skull(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.020, rng, i);
    let t = c.rng.signed() * 0.10;
    c.on(lay(0.0, 0.95).turn(t), |c| {
        for s in [-1.0f32, 1.0] {
            let way = curve(&[vec2(s * 0.95, 0.75), vec2(s * 1.75, 0.80), vec2(s * 2.10, 1.60), vec2(s * 1.62, 2.55)], 3);
            c.d.lay(&strip(&way, 0.62, 0.02), -0.05, i.bone.shade(-0.20));
            for k in 1..5 {
                let p = way[k * 2 % way.len()];
                c.cut(&[(p.x - 0.22, p.y - 0.04), (p.x + 0.22, p.y + 0.02), (p.x + 0.20, p.y + 0.10), (p.x - 0.20, p.y + 0.05)], -0.03, i.iron);
            }
        }
        c.skull(lay(0.0, 0.0).size(2.75).z(0.0), false);
        // The eyes are caves: a dark one, and one with a fire in it.
        c.cut(&[(0.24, 0.02), (0.40, -0.14), (0.74, -0.02), (0.76, 0.34), (0.50, 0.42)], 0.05, i.glow.glow(0.55));
        c.cut(&[(0.30, -0.02), (0.44, -0.12), (0.70, -0.02), (0.60, 0.08), (0.52, 0.02), (0.44, 0.16), (0.36, 0.04)], 0.07, i.hot);
        // An iron cap with a nose guard, and a blow that went through it.
        c.cut(&[(-1.20, 0.56), (-0.40, 0.70), (0.0, 0.52), (0.40, 0.70), (1.20, 0.56), (0.98, 1.16), (0.46, 1.56), (0.12, 1.24), (0.04, 1.62), (-0.40, 1.58), (-0.96, 1.20)], 0.09, i.iron);
        c.cut(&[(0.06, 0.62), (0.40, 0.72), (1.16, 0.58), (0.94, 1.12), (0.48, 1.46), (0.16, 1.12)], 0.115, i.iron.shade(-0.26).tilt(0.4, 0.1));
        c.cut(&[(-1.24, 0.50), (-0.38, 0.66), (0.0, 0.48), (0.38, 0.66), (1.24, 0.50), (1.22, 0.66), (0.40, 0.84), (0.0, 0.66), (-0.40, 0.84), (-1.22, 0.66)], 0.14, i.gold.shade(-0.18));
        c.cut(&[(-0.13, 0.72), (0.13, 0.72), (0.09, -0.02), (0.0, -0.22), (-0.09, -0.02)], 0.16, i.gold.shade(-0.30));
    });
    c.sword(lay(-0.62, 0.86).turn(0.62).size(2.3).z(0.20), i.cloth[0]);
    for (x, y, a) in [(0.92f32, 1.62f32, -0.6f32), (0.42, 2.18, -0.2), (-1.05, 0.52, 0.8)] {
        c.arrow(lay(x, y).turn(a).size(0.95).z(0.20), i.cloth[2]);
    }
    c.crow(-0.35, 2.48, 0.52, 1.0, 0.18, i.front);
    grown_in(&mut c, 0.0, 1.75, 0.46, 0.24);
    c.drift(&[(-0.9, 2.12), (-0.2, 2.50), (0.4, 2.46)], 0.12, 0.17);
    Item::new(c.d, 2.0).lamp(0.45, 1.1, 3.0, i.lamp(1.0)).smoke(0.3, 2.4, 0.35).sink(0.15).hop(0.3)
}

/// For every shield one who did not come home.
fn tree_of_shields(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let (h, lean) = (c.rng.range(4.4, 5.6), c.off(0.9));
    let tips = c.tree(h, lean, h * 0.10, i.beam.shade(-0.10));
    let mut hung = 0;
    for (k, (x, y)) in tips.iter().enumerate() {
        if k % 3 != 1 || *y < 1.7 || hung > 4 {
            continue;
        }
        let (long, cloth) = (0.9, i.cloth[hung % 3]);
        c.hung(lay(*x * 0.86, *y).z(0.12 + 0.02 * hung as f32), long, |c| {
            c.beam((0.0, 0.04), (0.0, -0.46), 0.03, 0.0, i.straw.shade(-0.3));
            c.shield(lay(0.0, -0.78).size(0.70).z(0.02), hung % 3, cloth);
        });
        hung += 1;
    }
    let top = tips[0];
    c.crow(top.0 * 0.92, top.1 * 0.86, 0.46, 1.0, 0.14, i.front);
    c.lance(lay(-0.62, 0.0).turn(-0.20).wide(1.3, 1.0).z(0.16), 2.3, false);
    c.lance(lay(0.66, 0.0).turn(0.24).wide(1.3, 1.0).z(0.16), 2.0, true);
    c.helmet(lay(0.34, -0.03).size(0.48).turn(0.2).z(0.20), 1);
    grown_in(&mut c, 0.0, 1.1, 0.34, 0.22);
    Item::new(c.d, h * 0.30).bend(0.30).hop(0.4).sink(0.1)
}

// ---------------------------------------------------------------- beside the road

fn arrows(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.shield(lay(0.10, 0.22).size(0.82).turn(0.8).z(0.0), 2, i.cloth[0]);
    for k in 0..7 {
        // They all came from the same side.
        let (x, a, s) = (-0.78 + 0.26 * k as f32 + c.rng.signed() * 0.08, -0.34 + c.rng.signed() * 0.16, c.rng.range(0.86, 1.10));
        c.arrow(lay(x, 0.04).turn(a).wide(s * 1.5, s).z(0.06 + 0.02 * (k % 3) as f32), if k % 3 == 0 { i.cloth[1] } else { i.bone });
    }
    grown_in(&mut c, 0.0, 0.95, 0.20, 0.13);
    Item::new(c.d, 1.0).gap(1.2).bend(0.25).hop(0.5)
}

fn last_sword(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let t = c.off(0.16);
    c.sword(lay(0.0, -0.18).turn(t).size(1.18).z(0.0), i.cloth[0]);
    let (x, y) = (-t.sin() * 0.70, 0.52);
    c.hung(lay(x, y + 0.22).z(0.04), 0.6, |c| {
        c.cut(&[(-0.10, 0.06), (0.10, 0.05), (0.26, -0.22), (0.44, -0.34), (0.30, -0.42), (0.34, -0.60), (0.12, -0.42), (0.02, -0.10)], 0.0, i.cloth[2]);
    });
    c.helmet(lay(0.46, -0.04).size(0.46).turn(-0.36).z(0.06), 1);
    c.shield(lay(-0.48, 0.30).size(0.72).turn(0.42).z(0.05), 1, i.cloth[1]);
    grown_in(&mut c, 0.0, 0.85, 0.20, 0.12);
    Item::new(c.d, 0.95).gap(1.8).bend(0.3).hop(0.5)
}

fn broken_wheel(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.wheel(lay(-0.18, 0.44).z(0.0), 0.56);
    c.lance(lay(0.52, 0.0).turn(0.30).wide(1.3, 1.0).z(0.10), 1.05, true);
    c.beam((-0.95, 0.06), (0.80, 0.26), 0.12, 0.11, i.plank);
    c.skull(lay(0.58, 0.12).size(0.34).turn(-0.3).z(0.15), false);
    grown_in(&mut c, 0.0, 1.0, 0.20, 0.16);
    Item::new(c.d, 1.05).gap(2.0).hop(0.5)
}

/// It called them all together. Nobody blows it any more.
fn war_horn(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let way = curve(&[vec2(-1.02, 0.66), vec2(-0.62, 0.22), vec2(0.12, 0.16), vec2(0.72, 0.62)], 4);
    c.d.lay(&strip(&way, 0.09, 0.42), 0.0, i.bone.shade(-0.08));
    let low: Vec<_> = way.iter().map(|p| *p + vec2(0.03, -0.06)).collect();
    c.d.lay(&strip(&low, 0.03, 0.15), 0.015, i.bone.shade(-0.34));
    c.cut(&[(0.50, 0.80), (0.96, 0.44), (1.02, 0.56), (0.60, 0.94)], 0.03, i.gold);
    for (x, y, s) in [(-0.72f32, 0.30f32, 0.12f32), (-0.10, 0.14, 0.17), (0.30, 0.28, 0.21)] {
        c.beam((x - 0.03, y - s), (x + 0.02, y + s), 0.09, 0.035, i.gold);
    }
    c.rope((-0.70, 0.34), (0.34, 0.34), 0.34, 0.05, 0.05, i.cloth[0]);
    c.arrow(lay(0.86, 0.02).turn(-0.26).wide(1.4, 1.0).z(0.05), i.cloth[2]);
    grown_in(&mut c, 0.0, 1.0, 0.18, 0.08);
    Item::new(c.d, 1.1).gap(2.6).hop(0.5)
}

pub fn skulls(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    for (k, (x, y, s, t)) in [(-0.40f32, 0.20f32, 0.50f32, 0.24f32), (0.36, 0.19, 0.48, -0.30), (-0.02, 0.58, 0.52, 0.06), (0.80, 0.12, 0.38, 0.5)].into_iter().enumerate() {
        c.skull(lay(x, y).size(s).turn(t).z(0.04 * (k % 3) as f32), k == 2);
    }
    c.crow(0.02, 0.82, 0.34, 1.0, 0.10, i.front);
    grown_in(&mut c, 0.1, 0.90, 0.18, 0.14);
    c.drift(&[(-0.6, 0.42), (0.0, 0.84), (0.5, 0.42)], 0.07, 0.13);
    Item::new(c.d, 0.95).lamp(0.0, 0.6, 1.6, i.lamp(0.7)).gap(2.4).hop(0.5)
}

// ---------------------------------------------------------------- far away

fn far_lances(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    for k in 0..6 {
        let (x, h, t) = (-1.1 + 0.44 * k as f32, c.rng.range(1.1, 2.1), c.rng.signed() * 0.30);
        let w = 0.045;
        c.cut(&[(x - w, -0.4), (x + w, -0.4), (x + t + w, h - 0.2), (x + t + 0.09, h - 0.12), (x + t, h + 0.14), (x + t - 0.09, h - 0.12), (x + t - w, h - 0.2)], 0.01 * k as f32, i.beam);
        if k % 2 == 0 {
            c.flag(x + t * 0.9, h - 0.22, 0.75, 0.46, 0.05, i.cloth[k / 2]);
        }
    }
    Item::new(c.d, 1.3).gap(1.8).bend(0.3).sink(0.05)
}

fn far_tower(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    let t = c.off(0.18);
    c.on(lay(0.0, 0.0).turn(t), |c| {
        c.cut(&[(-0.62, -0.2), (0.62, -0.2), (0.44, 2.3), (0.20, 1.96), (0.04, 2.42), (-0.20, 2.02), (-0.46, 2.36)], 0.0, i.plank.shade(-0.15));
        for y in [0.1f32, 0.75, 1.4] {
            c.beam((-0.70, y), (0.70, y + 0.02), 0.11, 0.03, i.beam);
        }
        c.beam((-0.56, 0.1), (0.50, 1.4), 0.09, 0.02, i.beam);
        c.slab(-0.05, 0.92, 0.16, 0.30, 0.02, i.glow);
        c.beam((0.44, 1.75), (1.05, 1.12), 0.10, 0.04, i.plank);
        c.flag(-0.42, 2.72, 0.60, 0.34, 0.04, i.cloth[0]);
        c.beam((-0.44, 2.1), (-0.44, 2.76), 0.06, 0.03, i.beam);
    });
    Item::new(c.d, 0.95).gap(2.2).bend(0.2).sink(0.1)
}

fn far_ribs(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    for k in 0..5 {
        let (x, h) = (-0.95 + 0.48 * k as f32, [1.2, 1.8, 2.0, 1.7, 1.0][k] * c.rng.range(0.9, 1.1));
        c.limb(&[(x + 0.10, -0.3), (x - 0.14, h * 0.4), (x - 0.06, h * 0.76), (x + 0.26, h)], 0.17, 0.02, 0.02 * (k % 2) as f32, i.bone.shade(-0.14));
    }
    Item::new(c.d, 1.2).gap(1.6).sink(0.1)
}

// ---------------------------------------------------------------- in front of everything

fn front_lances(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.6);
    let p = i.front.shade(0.03);
    for (x, t, h) in [(-0.95f32, 0.34f32, 0.78f32), (-0.40, -0.16, 0.86), (0.62, 0.30, 0.72)] {
        let w = 0.055;
        c.on(lay(x, 0.0).turn(-t).z(-0.05), |c| c.cut(&[(-w, -0.7), (w, -0.7), (w, h - 0.16), (0.12, h - 0.06), (0.0, h + 0.08), (-0.12, h - 0.06), (-w, h - 0.16)], 0.0, p));
    }
    c.cut(&[(0.20, -0.1), (0.98, -0.14), (1.04, 0.28), (0.76, 0.46), (0.52, 0.30), (0.30, 0.42), (0.14, 0.18)], -0.02, p.shade(0.05));
    Item::new(c.d, 1.6).gap(7.0).sink(0.0).hop(0.0)
}

fn front_shield(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.4);
    let p = i.front.shade(0.04);
    c.cut(&[(-0.62, -0.2), (-0.10, -0.34), (0.40, -0.1), (0.36, 0.34), (0.02, 0.58), (-0.46, 0.50), (-0.74, 0.16)], -0.05, p);
    for (x, y, t) in [(-0.22f32, 0.26f32, 0.30f32), (0.12, 0.30, 0.10), (0.62, -0.1, -0.30)] {
        c.on(lay(x, y).turn(t).z(-0.02), |c| c.cut(&[(-0.028, 0.0), (0.028, 0.0), (0.028, 0.34), (0.10, 0.42), (0.10, 0.58), (0.0, 0.50), (-0.10, 0.58), (-0.10, 0.42), (-0.028, 0.34)], 0.0, p.shade(0.06)));
    }
    Item::new(c.d, 1.4).gap(8.0).sink(0.0).hop(0.0)
}

/// A dead branch from which strips of a banner hang.
fn bough_with_rags(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let side = if c.rng.chance(0.5) { 1.0 } else { -1.0 };
    let tips = c.bough(side, i.front.shade(0.03));
    for (k, (x, y)) in tips.iter().enumerate().filter(|(k, _)| k % 4 == 1) {
        let (long, j) = (c.rng.range(0.6, 1.3), c.rng.signed() * 0.08);
        let cloth = i.cloth[k % 3].shade(-0.40);
        c.hung(lay(*x, *y).z(0.03), long, |c| {
            c.cut(&[(-0.10, 0.05), (0.12, 0.03), (0.15 + j, -long * 0.5), (0.06, -long), (0.0, -long * 0.72), (-0.09, -long * 0.88), (-0.05 + j, -long * 0.4)], 0.0, cloth);
        });
    }
    c.crow(-0.5 * side, 0.66, 0.56, side, 0.03, i.front.shade(0.02));
    Item::new(c.d, 2.6).gap(16.0).sink(0.0).hop(0.0).bend(0.30)
}
