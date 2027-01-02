//! The last metres: rocks that all point at the sky, flags in the wind, cairns, the ribs of a dragon;
//! and what is left of those who came this far.

use std::f32::consts::PI;
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::cave::{beast_skull, rubble, skeleton};
use super::shapes::*;
use crate::progress_bar::scene::rng::{Rng, lerp, mix_rgb};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Desk, Lay, Line, Paint, Stuff, blob, curve, lay, poly, strip, teeth};
use crate::tale::saga::props::{Item, Kit, ink};

pub fn kit(season: Season, hues: &Hues, rng: &mut Rng) -> Kit {
    let k = Inks::new(hues);
    // The same that lies on the mountains far away: snow, ash or light.
    let cap = if season == Season::Winter { k.snow } else { ink(hues, Hue::Cap).of(Stuff::Rough) };
    let cloths = [Hue::Leaf0, Hue::Leaf2, Hue::Cloud, Hue::Fire, Hue::Leaf1].map(|h| ink(hues, h).of(Stuff::Cloth));
    let mut kit = Kit::default();
    kit.near = vec![
        spires(&k, cap, 2.5, 2.9, rng).often(2.0),
        spires(&k, cap, 1.8, 2.2, rng).often(1.4),
        spires(&k, cap, 3.0, 2.5, rng).often(1.4),
        prayers(&k, &cloths, rng).often(1.2),
        cairn(&k, cap, 1.7, true, rng).often(0.9),
        bones(&k, rng).often(0.6),
        pole(&k, &cloths, rng).often(0.9),
        slab_of_old(&k, cap, rng).often(0.7),
        watcher(&k, cap, rng).often(0.5),
    ]
    .into_iter()
    .map(Arc::new)
    .collect();
    kit.side = vec![shards(&k, cap, rng).gap(1.6).often(1.5), cairn(&k, cap, 0.75, false, rng).gap(3.0), broken_blade(&k, rng).gap(4.0), skulls(&k, rng).gap(4.0), shards(&k, cap, rng).gap(2.2)].into_iter().map(Arc::new).collect();
    kit.hill = (0..4).map(|i| Arc::new(far(&k, cap, &cloths, i, rng))).collect();
    kit.front = (0..3).map(|i| Arc::new(claws(&k, i, 0.3, rng).gap(6.0))).collect();
    kit
}

/// Rock that is darker than the hills behind it, so that it stands out in front of all that sky.
fn shadow(k: &Inks, deep: f32) -> Paint {
    Paint::new(mix_rgb(k.rock.top, k.black.top, deep)).of(Stuff::Crumpled)
}

/// Rocks like a bundle of spears; what lies on them points with them.
fn spires(k: &Inks, cap: Paint, w: f32, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.019);
    let near = shadow(k, 0.42);
    for i in 0..6 {
        let t = i as f32 / 6.0;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let x = side * t * w * 0.5 * rng.range(0.75, 1.0);
        let tall = h * lerp(1.0, 0.24, t) * rng.range(0.9, 1.0);
        // All of them lean into the wind.
        let (wide, lean) = (tall * if i < 2 { rng.range(0.38, 0.48) } else { rng.range(0.27, 0.36) }, tall * rng.range(0.12, 0.24));
        let l = needle(wide, tall, lean, 1.0, rng);
        d.on(lay(x - lean * 0.4, 0.0).z(0.11 * i as f32), |d| {
            rock(d, &l, 0.0, near.shade(0.08 - 0.12 * (i % 3) as f32), 2, rng);
            if i < 4 {
                settle(d, &l, tall * rng.range(0.16, 0.34), d.thick * 3.8, cap.shade(-0.06 * (i % 2) as f32), rng);
            }
        });
    }
    rubble(&mut d, w * 1.05, 0.2, 5, 0.70, k.dark, rng);
    Item::new(d, w * 0.58)
}

/// Small torn flags on a rope from `a` to `b`.
fn flags(d: &mut Desk, k: &Inks, cloths: &[Paint; 5], a: Vec2, b: Vec2, sag: f32, n: usize, size: f32, z: f32, rng: &mut Rng) {
    d.lay(&rope(a, b, sag, 0.035), z, k.wood.shade(0.35).of(Stuff::Strips));
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let p = a + (b - a) * t - vec2(0.0, sag * 4.0 * t * (1.0 - t));
        let (w, h) = (size * rng.range(0.38, 0.46), size * rng.range(0.75, 1.15));
        let paint = cloths[i % 5];
        d.on(lay(p.x, p.y).turn(0.18 + 0.16 * rng.signed()).z(z + d.thick * (1.0 + (i % 2) as f32 * 0.8)), |d| {
            let l = poly(&[(-w, 0.0), (-w * 0.95, -h * rng.range(0.6, 0.8)), (-w * 0.45, -h * 0.72), (-w * 0.25, -h), (w * 0.15, -h * 0.66), (w * 0.6, -h * rng.range(0.8, 1.0)), (w * 0.98, -h * 0.55), (w, 0.0)]);
            d.lay(&l, 0.0, paint);
            d.lay(&part(&l, vec2(w * 0.15, 0.0), vec2(1.0, 0.25)), d.thick, paint.shade(-0.2).tilt(0.5, 0.0));
        });
    }
}

/// Prayers of those who came before him, between two poles.
fn prayers(k: &Inks, cloths: &[Paint; 5], rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014);
    let (l, r) = (vec2(-2.3, rng.range(2.4, 2.8)), vec2(2.3, rng.range(2.1, 2.8)));
    beam(&mut d, vec2(l.x + 0.12, -1.4), l + vec2(0.0, 0.15), 0.13, 0.0, k.wood, rng);
    beam(&mut d, vec2(r.x - 0.12, -1.4), r + vec2(0.0, 0.15), 0.13, 0.0, k.wood.shade(-0.1), rng);
    d.sway = Some((-0.5, 3.2));
    flags(&mut d, k, cloths, l, r, 0.42, 9, 0.54, 0.06, rng);
    flags(&mut d, k, cloths, l - vec2(0.0, 0.25), vec2(0.9, 0.20), 0.22, 6, 0.46, 0.14, rng);
    d.sway = None;
    Item::new(d, 2.5).bend(0.5)
}

fn rubble_at(d: &mut Desk, k: &Inks, x: f32, s: f32, rng: &mut Rng) {
    d.on(lay(x, 0.0), |d| rubble(d, s * 3.2, s, 4, 0.10, k.dark.shade(0.05), rng));
}

/// Stones that hands have put on each other, and a sword that nobody will need again.
fn cairn(k: &Inks, cap: Paint, h: f32, armed: bool, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010 + 0.005 * h);
    let n = 7;
    if armed {
        footing(&mut d, h * 1.5, shadow(k, 0.34), rng);
        sword(&mut d, lay(0.05, h * 0.62).turn(-0.10), 1.35, k.steel, k.iron);
    }
    let mut y = -0.10 * h;
    let mut last = Line::new();
    for i in 0..n {
        let t = i as f32 / n as f32;
        let (w, high) = (h * lerp(0.62, 0.17, t) * rng.range(0.88, 1.12), h * rng.range(0.15, 0.20));
        // The lowest stone stands deep in the ground.
        let root = if i == 0 { h * 0.4 } else { 0.0 };
        let l = broken(&poly(&[(-w * 0.94, -root), (w * 0.90, 0.02 * h - root), (w, high * 0.5), (w * 0.7, high * 1.02), (-w * 0.65, high), (-w, high * 0.55)]), h * 0.24, h * 0.014, rng);
        d.on(lay(0.04 * h * rng.signed(), y).turn(0.09 * rng.signed()).z(0.05 + 0.028 * ((i * 2) % 5) as f32), |d| rock(d, &l, 0.0, shadow(k, 0.30).shade(0.10 - 0.13 * (i % 3) as f32), 1, rng));
        y += high * 0.90;
        last = l.iter().map(|p| *p + vec2(0.0, y - high * 0.90)).collect();
    }
    settle(&mut d, &last, h * 0.08, 0.26, cap, rng);
    if armed {
        d.lay(&poly(&[(0.17, h * 0.62 + 1.05), (0.62, h * 0.62 + 0.92), (0.50, h * 0.62 + 0.84), (0.72, h * 0.62 + 0.66), (0.42, h * 0.62 + 0.70), (0.18, h * 0.62 + 0.92)]), 0.05, k.cloth);
    }
    let s = h * 0.09;
    rubble(&mut d, h * 1.5, s, 5, 0.20, k.dark, rng);
    Item::new(d, h * 0.66)
}

/// It wanted to get up there as well.
fn bones(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.022);
    footing(&mut d, 5.4, shadow(k, 0.34), rng);
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let (x, h) = (lerp(-2.4, 1.6, t), 2.85 * (0.42 + 0.58 * (t * PI * 0.85 + 0.25).sin().max(0.0)));
        let pale = k.bone.shade(-0.10 * (i % 3) as f32);
        let way = [vec2(x, -0.1), vec2(x - 0.55, h * 0.42), vec2(x - 0.15, h * 0.88), vec2(x + 0.78, h)];
        horn(&mut d, &way, 0.27, 0.07 * (i % 3) as f32, pale);
    }
    // Its spine lies along the ground.
    for i in 0..9 {
        let x = lerp(-2.7, 2.2, i as f32 / 8.0);
        d.lay(&poly(&[(x - 0.20, -0.1), (x + 0.20, -0.1), (x + 0.24, 0.14), (x + 0.07, 0.20), (x + 0.02, 0.48), (x - 0.08, 0.20), (x - 0.22, 0.16)]), 0.26 + 0.03 * (i % 2) as f32, k.bone.shade(-0.12 - 0.08 * (i % 2) as f32));
    }
    rubble(&mut d, 4.6, 0.2, 6, 0.34, k.dark, rng);
    Item::new(d, 2.5)
}

fn pole(k: &Inks, cloths: &[Paint; 5], rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.015);
    let h = rng.range(2.6, 2.95);
    beam(&mut d, vec2(0.08, -0.8), vec2(-0.05, h), 0.14, 0.0, k.wood, rng);
    d.lay(&poly(&[(-0.12, h - 0.03), (0.02, h - 0.03), (0.06, h + 0.10), (-0.05, h + 0.34), (-0.16, h + 0.10)]), 0.03, k.steel);
    d.sway = Some((0.6, 3.0));
    // One long flag that the wind has eaten.
    let l = poly(&[(-0.02, h - 0.10), (0.62, h - 0.02), (1.15, h - 0.24), (1.72, h - 0.14), (1.38, h - 0.36), (1.62, h - 0.52), (1.10, h - 0.55), (1.32, h - 0.82), (0.78, h - 0.78), (0.62, h - 1.10), (0.40, h - 0.86), (0.02, h - 0.98)]);
    d.lay(&l, 0.05, k.cloth);
    for (x, w) in [(0.30f32, 0.22), (0.92, 0.24)] {
        d.lay(&part(&part(&l, vec2(x, 0.0), vec2(1.0, 0.1)), vec2(x + w, 0.0), vec2(-1.0, 0.1)), 0.05 + d.thick, k.cloth.shade(-0.24).tilt(0.5, 0.0));
    }
    flags(&mut d, k, cloths, vec2(-0.05, h - 1.05), vec2(-1.55, 0.15), 0.16, 6, 0.30, 0.09, rng);
    d.sway = None;
    skull(&mut d, lay(0.02, 1.15).turn(0.1).size(0.32).z(0.10), k.bone, k.black);
    rubble_at(&mut d, k, 0.06, 0.28, rng);
    Item::new(d, 1.3).bend(0.6)
}

/// A stone somebody put up here when the mountain was young; it is still warm inside.
fn slab_of_old(k: &Inks, cap: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let l = broken(&poly(&[(-0.62, -0.8), (0.62, -0.8), (0.55, 1.3), (0.74, 2.15), (0.40, 2.65), (0.10, 2.30), (-0.25, 2.92), (-0.60, 2.2), (-0.52, 1.0)]), 0.4, 0.04, rng);
    rock(&mut d, &l, 0.0, shadow(k, 0.36), 2, rng);
    settle(&mut d, &l, 0.42, 0.10, cap, rng);
    footing(&mut d, 2.0, shadow(k, 0.34), rng);
    // A slit like an eye, and blades around it.
    d.on(lay(0.0, 1.55).z(0.12), |d| {
        for i in 0..8 {
            let a = i as f32 / 8.0 * 2.0 * PI + 0.39;
            d.on(Lay { at: Vec2::angled(a) * 0.17, turn: a - PI * 0.5, ..Lay::default() }, |d| {
                d.lay(&poly(&[(-0.045, 0.0), (0.045, 0.0), (0.0, 0.26)]), 0.0, k.dark.shade(-0.35));
            });
        }
        d.lay(&poly(&[(0.0, -0.17), (0.075, 0.0), (0.0, 0.17), (-0.075, 0.0)]), 0.02, k.gem);
    });
    vein(&mut d, vec2(0.02, 1.15), vec2(-0.08, 0.1), 0.026, 0.12, k.gem.shade(-0.45), k.gem, rng);
    let s = needle(0.5, 1.1, 0.12, 0.6, rng);
    d.on(lay(0.66, 0.0).z(0.14), |d| rock(d, &s, 0.0, k.dark, 2, rng));
    rubble(&mut d, 1.9, 0.2, 5, 0.20, k.dark, rng);
    Item::new(d, 1.0)
}

/// The skull of a dragon on a rock: it still looks where the road goes.
fn watcher(k: &Inks, cap: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let l = broken(&poly(&[(-1.3, -0.8), (1.4, -0.8), (1.15, 0.5), (0.6, 0.86), (-0.5, 0.80), (-1.1, 0.4)]), 0.4, 0.06, rng);
    rock(&mut d, &l, 0.0, shadow(k, 0.36), 3, rng);
    settle(&mut d, &l, 0.34, 0.10, cap, rng);
    beast_skull(&mut d, lay(-0.05, 0.70).size(1.25).z(0.14), k, k.gem);
    Item::new(d, 1.45)
}

fn shards(k: &Inks, cap: Paint, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.011);
    for i in 0..4 {
        let h = [0.95, 0.66, 0.5, 0.36][i] * rng.range(0.85, 1.1);
        let l = needle(h * 0.36, h, h * 0.2, 0.3, rng);
        d.on(lay([0.0, 0.36, -0.34, 0.12][i], 0.0).z(0.07 * i as f32), |d| {
            rock(d, &l, 0.0, shadow(k, 0.30).shade(0.04 - 0.09 * (i % 3) as f32), 2, rng);
            if i < 2 {
                settle(d, &l, h * 0.26, d.thick * 3.8, cap, rng);
            }
        });
    }
    Item::new(d, 0.55)
}

fn broken_blade(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010);
    shield(&mut d, lay(-0.22, 0.24).turn(0.3 * rng.signed()).size(0.42), k.cloth, k.iron, rng);
    sword(&mut d, lay(0.28, -0.42).turn(-0.22).z(0.12), 1.35, k.steel, k.iron);
    d.lay(&poly(&[(0.30, 0.02), (0.72, 0.06), (0.98, 0.0), (0.70, -0.03)]), 0.14, k.steel.shade(-0.2));
    Item::new(d, 0.7)
}

fn skulls(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.009);
    for (i, (x, y)) in [(-0.30, 0.0), (0.02, 0.0), (0.33, 0.0), (-0.14, 0.26), (0.18, 0.26), (0.02, 0.52)].into_iter().enumerate() {
        skull(&mut d, lay(x, y).turn(0.25 * rng.signed()).size(rng.range(0.30, 0.35)).z(0.05 * (i % 3) as f32), k.bone.shade(-0.07 * (i % 3) as f32), k.black);
    }
    horn(&mut d, &[vec2(0.02, 0.82), vec2(0.22, 0.90), vec2(0.30, 1.12)], 0.07, 0.0, k.bone.shade(-0.3));
    horn(&mut d, &[vec2(0.02, 0.82), vec2(-0.18, 0.90), vec2(-0.26, 1.12)], 0.07, 0.0, k.bone.shade(-0.25));
    Item::new(d, 0.55)
}

/// On the crests: spears of rock, a pole with flags, a rib. Few of them, the sky needs its room.
fn far(k: &Inks, cap: Paint, cloths: &[Paint; 5], i: usize, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.026);
    match i {
        0 | 1 => {
            for j in 0..2 {
                let (w, h) = (rng.range(0.7, 1.0), rng.range(2.0, 3.2) * [1.0, 0.6][j]);
                let l = needle(w, h, h * 0.18, CREST, rng);
                let x = [-0.3, 0.45][j];
                d.on(lay(x, 0.0).z(0.05 * j as f32), |d| crag(d, &l, shadow(k, 0.20).shade(-0.10 * j as f32), rng));
                if j == 0 {
                    d.on(lay(x, 0.0), |d| settle(d, &l, h * 0.26, 0.10, cap, rng));
                }
            }
            Item::new(d, 0.9).gap(7.0)
        }
        2 => {
            d.lay(&strip(&[vec2(0.04, -1.5), vec2(-0.05, 2.0)], 0.09, 0.07), 0.0, k.wood);
            for j in 0..4 {
                let p = vec2(0.25 + 0.36 * j as f32, 1.75 - 0.40 * j as f32);
                d.lay(&poly(&[(p.x - 0.15, p.y + 0.12), (p.x - 0.12, p.y - 0.30), (p.x + 0.02, p.y - 0.18), (p.x + 0.13, p.y - 0.36), (p.x + 0.16, p.y - 0.04)]), 0.04, cloths[j]);
            }
            Item::new(d, 1.0).gap(9.0).often(0.25)
        }
        _ => {
            for j in 0..3 {
                let x = 0.55 * j as f32 - 0.55;
                d.lay(&strip(&curve(&[vec2(x + 0.3, -CREST), vec2(x + 0.12, -1.5), vec2(x, -0.3), vec2(x - 0.32, 0.9), vec2(x + 0.35, 1.9)], 3), 0.42, 0.02), 0.04 * j as f32, k.bone.shade(-0.1 * j as f32));
            }
            Item::new(d, 0.9).gap(9.0).often(0.2)
        }
    }
}

/// A sword in a stone: the stone, 1.2 m wide and 0.7 m high; the sword is not part of it. Its slit is
/// at x = 0, y = 0.62; a blade at z = 0 stands between the front and the back of the stone.
pub fn stone(hues: &Hues, rng: &mut Rng) -> Item {
    let k = Inks::new(hues);
    let mut d = Desk::new(0.012);
    let back = broken(&poly(&[(-0.55, -0.1), (0.52, -0.1), (0.48, 0.38), (0.22, 0.70), (-0.12, 0.72), (-0.42, 0.52)]), 0.2, 0.02, rng);
    rock(&mut d, &back, -0.12, k.rock.shade(-0.22), 1, rng);
    // Light comes out of the crack.
    d.lay(&poly(&[(-0.16, 0.30), (0.16, 0.30), (0.12, 0.655), (0.0, 0.69), (-0.12, 0.66)]), -0.05, k.fire.glow(0.7));
    let front = broken(&poly(&[(-0.62, -0.12), (0.60, -0.12), (0.58, 0.24), (0.36, 0.52), (0.13, 0.64), (0.05, 0.55), (-0.05, 0.54), (-0.14, 0.63), (-0.38, 0.55), (-0.60, 0.28)]), 0.2, 0.018, rng);
    rock(&mut d, &front, 0.09, k.rock, 3, rng);
    vein(&mut d, vec2(0.0, 0.56), vec2(-0.20, 0.02), 0.026, 0.16, k.ember.shade(-0.2), k.fire, rng);
    vein(&mut d, vec2(0.02, 0.55), vec2(0.30, 0.10), 0.022, 0.16, k.ember.shade(-0.2), k.fire, rng);
    for (x, w) in [(-0.40, 0.22), (0.36, 0.20)] {
        let l = blob(rng, w, 0.07, 8, 0.2);
        d.on(lay(x, 0.44 - 0.2 * w).turn(if x < 0.0 { 0.7 } else { -0.8 }).z(0.17), |d| {
            d.lay(&l, 0.0, k.moss);
        });
    }
    rubble(&mut d, 1.3, 0.09, 5, 0.17, k.dark, rng);
    Item::new(d, 0.62).hop(0.3)
}

/// One old tree with red leaves on a rock, 5 m high.
pub fn old_tree(hues: &Hues, rng: &mut Rng) -> Item {
    let k = Inks::new(hues);
    let mut d = Desk::new(0.018);
    let red = Paint::new(k.ember.top);
    let bark = Paint::new(mix_rgb(k.wood.top, k.black.top, 0.45)).of(Stuff::Bark);
    // The rock it holds on to.
    let l = broken(&poly(&[(-1.5, -0.8), (1.6, -0.8), (1.35, 0.35), (0.80, 0.80), (0.20, 0.98), (-0.55, 0.86), (-1.15, 0.45)]), 0.4, 0.07, rng);
    rock(&mut d, &l, 0.0, k.rock, 3, rng);
    for (n, way) in [[(-0.05, 1.3), (-0.5, 0.95), (-0.95, 0.45), (-1.30, -0.3)], [(0.05, 1.3), (0.12, 0.8), (-0.10, 0.3), (0.05, -0.4)], [(0.12, 1.3), (0.6, 0.95), (0.90, 0.40), (1.35, -0.2)]].into_iter().enumerate() {
        d.lay(&strip(&curve(&poly(&way), 3), 0.30, 0.04), 0.13 + 0.03 * n as f32, bark.shade(0.08 * n as f32 - 0.05));
    }
    // A trunk that turned around itself.
    let trunk = curve(&poly(&[(0.05, 0.9), (0.38, 1.6), (-0.10, 2.35), (0.30, 3.05), (0.62, 3.7)]), 5);
    d.lay(&broken(&strip(&trunk, 0.62, 0.22), 0.3, 0.025, rng), 0.24, bark);
    for (by, w, shade) in [(-0.12, 0.16, 0.16), (0.10, 0.14, -0.28)] {
        let l: Line = trunk.iter().enumerate().map(|(i, p)| *p + vec2(by * (1.0 - 0.5 * i as f32 / trunk.len() as f32) * if (i / 5) % 2 == 0 { 1.0 } else { -0.4 }, 0.0)).collect();
        d.lay(&strip(&l, w, w * 0.4), 0.27, bark.shade(shade));
    }
    let mut pads: Vec<(Vec2, f32)> = Vec::new();
    for (from, a, b, w, s) in [
        (0.48f32, (-0.75f32, 2.75f32), (-1.75f32, 2.85f32), 0.20f32, 0.95f32),
        (0.62, (0.85, 2.95), (1.70, 2.70), 0.17, 0.85),
        (0.78, (-0.30, 3.45), (-1.05, 3.95), 0.16, 0.90),
        (0.94, (0.95, 3.85), (1.55, 3.85), 0.13, 0.80),
        (0.97, (0.45, 4.05), (0.25, 4.45), 0.12, 0.95),
    ] {
        let p = trunk[((trunk.len() - 1) as f32 * from) as usize];
        let way = curve(&[p, vec2(a.0, a.1), vec2(b.0, b.1)], 4);
        d.lay(&strip(&way, w, 0.03), 0.20, bark.shade(-0.1));
        for j in [3usize, 5, 6] {
            let q = way[j.min(way.len() - 1)];
            let to = q + vec2(0.35 * rng.signed(), rng.range(0.25, 0.50));
            d.lay(&strip(&[q, (q + to) * 0.5 + vec2(0.06 * rng.signed(), 0.0), to], 0.055, 0.012), 0.21, bark);
        }
        pads.push((vec2(b.0, b.1 + 0.05), s));
    }
    pads.push((vec2(-0.55, 3.15), 0.6));
    pads.push((vec2(0.85, 3.3), 0.62));
    d.sway = Some((1.6, 5.2));
    for (i, (p, s)) in pads.into_iter().enumerate() {
        // Leaves in flat clouds with sharp edges, as wind cuts them.
        for n in 0..3 {
            let f = 1.0 - 0.25 * n as f32;
            let (w, h) = (0.78 * s * f, 0.30 * s * f);
            let salt = rng.signed() * 0.10;
            let base = poly(&[(-w, -h * 0.35), (-w * 0.45, -h * 0.62), (w * 0.15, -h * 0.50), (w * 0.70, -h * 0.66), (w * 1.02, -h * 0.20), (w * 0.66, h * 0.55), (w * 0.12, h * 1.0), (-w * 0.40, h * 0.80), (-w * 0.82, h * 0.35)]);
            let l = teeth(&base, 0.115, 0.085, 0.03, rng);
            let paint = red.shade([-0.38, -0.08, 0.10][n]).of(Stuff::Card);
            d.on(lay(p.x + salt * n as f32, p.y + 0.09 * n as f32 * s).z(0.30 + 0.05 * n as f32 + 0.16 * (i % 3) as f32), |d| {
                d.lay(&l, 0.0, paint);
            });
        }
        for _ in 0..3 {
            let at = p + vec2(rng.signed() * 0.7 * s, -rng.range(0.25, 0.55) * s);
            d.on(lay(at.x, at.y).turn(rng.signed()).z(0.36 + 0.16 * (i % 3) as f32), |d| {
                d.lay(&poly(&[(-0.055, 0.0), (0.0, -0.035), (0.075, 0.0), (0.0, 0.035)]), 0.0, red.shade(0.05));
            });
        }
    }
    // Wishes, tied to a branch.
    for (x, y, long) in [(-1.25, 2.70, 0.62), (-1.05, 2.72, 0.44), (1.30, 2.72, 0.55)] {
        d.lay(&poly(&[(x - 0.045, y), (x - 0.055, y - long), (x, y - long * 0.86), (x + 0.05, y - long * 1.04), (x + 0.045, y)]), 0.40, k.bone.of(Stuff::Cloth));
    }
    d.sway = None;
    for (x, y) in [(-0.75, 0.42), (0.55, 0.30), (1.15, 0.05), (-0.2, 0.05), (0.95, 0.52)] {
        d.on(lay(x, y).turn(rng.signed()).z(0.30), |d| {
            d.lay(&poly(&[(-0.08, 0.0), (0.0, -0.04), (0.10, 0.0), (0.0, 0.05)]), 0.0, red);
        });
    }
    Item::new(d, 2.0).bend(0.40).gap(1.5)
}

/// What is left of others who came here: bones, shields, a flag. 3 m wide.
pub fn remains(hues: &Hues, rng: &mut Rng) -> Item {
    let k = Inks::new(hues);
    let mut d = Desk::new(0.011);
    let l = broken(&poly(&[(-0.62, -0.3), (0.72, -0.3), (0.62, 0.62), (0.22, 1.22), (-0.16, 1.30), (-0.52, 0.72)]), 0.25, 0.04, rng);
    d.on(lay(-0.30, 0.0), |d| rock(d, &l, 0.0, k.rock.shade(-0.08), 3, rng));
    beam(&mut d, vec2(0.62, -0.3), vec2(0.88, 2.15), 0.065, 0.02, k.wood, rng);
    d.lay(&poly(&[(0.83, 2.10), (0.94, 2.10), (0.97, 2.22), (0.91, 2.48), (0.82, 2.24)]), 0.04, k.steel);
    d.sway = Some((0.6, 2.4));
    let flag = poly(&[(0.86, 2.02), (1.18, 1.98), (1.42, 1.80), (1.30, 1.66), (1.50, 1.46), (1.22, 1.44), (1.30, 1.16), (1.02, 1.30), (0.80, 1.36)]);
    d.lay(&flag, 0.05, k.cloth);
    d.lay(&part(&part(&flag, vec2(1.02, 0.0), vec2(1.0, 0.15)), vec2(1.20, 0.0), vec2(-1.0, 0.1)), 0.07, k.cloth.shade(-0.25).tilt(0.5, 0.0));
    d.sway = None;
    skeleton(&mut d, &k, lay(-0.30, -0.02).size(0.98).z(0.12), rng);
    // His helmet has not helped him.
    d.on(lay(-0.28, 0.80).turn(-0.18).z(0.24), |d| {
        d.lay(&poly(&[(-0.16, 0.0), (0.16, 0.0), (0.15, 0.12), (0.0, 0.24), (-0.15, 0.12)]), 0.0, k.iron.shade(0.1));
        for s in [-1.0, 1.0] {
            horn(d, &[vec2(s * 0.13, 0.05), vec2(s * 0.28, 0.08), vec2(s * 0.32, 0.26)], 0.065, 0.01, k.bone.shade(-0.2));
        }
    });
    shield(&mut d, lay(0.36, 0.26).turn(-0.3).size(0.36).z(0.22), k.cloth.shade(-0.1), k.iron, rng);
    shield(&mut d, lay(-1.18, 0.16).turn(0.6).size(0.31).z(0.14), k.lining, k.iron, rng);
    ribs(&mut d, lay(1.10, -0.06).turn(-1.25).size(0.52).z(0.16), 5, k.bone.shade(-0.08));
    skull(&mut d, lay(1.42, -0.03).turn(-0.4).size(0.27).z(0.24), k.bone, k.black);
    sword(&mut d, lay(-0.92, -0.35).turn(0.16).z(0.20), 1.30, k.steel, k.iron);
    for (x, y, a, s) in [(-1.35, 0.03, 0.2, 0.42), (0.70, 0.02, -0.15, 0.46), (0.92, 0.06, 0.5, 0.36)] {
        bone(&mut d, lay(x, y).turn(a).size(s).z(0.28), k.bone.shade(-0.1));
    }
    for (x, y, a) in [(-0.62, 0.95, 0.9), (0.15, 0.75, -0.7)] {
        // Arrows that stayed.
        d.on(lay(x, y).turn(a).z(0.27), |d| {
            d.lay(&strip(&[vec2(0.0, 0.0), vec2(0.0, 0.55)], 0.022, 0.022), 0.0, k.wood.shade(0.2));
            d.lay(&poly(&[(-0.045, 0.42), (0.0, 0.38), (0.045, 0.42), (0.05, 0.60), (0.0, 0.54), (-0.05, 0.60)]), 0.01, k.cloth);
        });
    }
    rubble(&mut d, 2.8, 0.09, 7, 0.26, k.dark, rng);
    Item::new(d, 1.55)
}
