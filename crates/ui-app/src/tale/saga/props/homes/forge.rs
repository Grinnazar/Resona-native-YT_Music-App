//! Where the hero gets better gear. One sees it for a long time and from close by, therefore these are
//! the richest pieces of all: four workshops that have nothing in common but the fire.

use egui::vec2;

use super::arms::trophy;
use super::camp::plain;
use super::parts::{Cover, Cutter, Mark, P, wavy};
use super::village::{Style, dragon_head, gable, roof};
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::air::Hues;
use crate::tale::saga::paper::{Lay, Line, Paint, Stuff, disc, lay, star};
use crate::tale::saga::props::Item;

/// Where the fire burns.
const FIRE: P = (-1.9, 0.95);

/// Stands alone; its top is flat, 0.72 m high and about 0.5 m wide around x = 0.
pub fn anvil(hues: &Hues, rng: &mut Rng) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.010, rng, i);
    // A stump with roots, held together by iron.
    c.cut(&[(-0.46, -0.10), (-0.20, -0.04), (0.0, -0.10), (0.22, -0.04), (0.48, -0.10), (0.36, 0.06), (0.31, 0.38), (-0.30, 0.38), (-0.35, 0.06)], -0.06, i.beam.shade(0.08));
    for (x, w) in [(-0.21f32, 0.07), (-0.05, 0.06), (0.13, 0.08)] {
        c.cut(&[(x - w * 1.2, -0.05), (x + w, -0.05), (x + w * 0.8, 0.35), (x - w * 0.9, 0.35)], -0.035, i.beam.shade(0.18));
    }
    c.cut(&[(-0.31, 0.36), (0.32, 0.36), (0.25, 0.43), (-0.25, 0.43)], -0.05, i.straw.shade(-0.12).of(Stuff::Card));
    c.cut(&[(-0.345, 0.10), (0.35, 0.10), (0.338, 0.18), (-0.335, 0.18)], -0.01, i.iron);
    for x in [-0.24f32, 0.0, 0.24] {
        c.slab(x, 0.118, 0.04, 0.04, 0.005, i.steel);
    }
    // The iron itself: horn, heel, waist and feet.
    let body = i.iron.shade(0.06);
    c.cut(&[(-0.25, 0.38), (0.25, 0.38), (0.20, 0.46), (0.10, 0.50), (0.12, 0.56), (0.26, 0.60), (-0.24, 0.60), (-0.10, 0.55), (-0.08, 0.50), (-0.20, 0.46)], 0.0, body.shade(-0.18));
    c.cut(&[(-0.66, 0.675), (-0.46, 0.60), (-0.26, 0.565), (0.38, 0.565), (0.38, 0.72), (-0.27, 0.72), (-0.30, 0.70), (-0.46, 0.70)], 0.03, body);
    c.cut(&[(-0.27, 0.672), (0.38, 0.672), (0.38, 0.72), (-0.27, 0.72)], 0.05, i.steel);
    c.cut(&[(-0.66, 0.675), (-0.46, 0.665), (-0.30, 0.672), (-0.30, 0.70), (-0.46, 0.70)], 0.045, i.steel.shade(-0.15));
    c.slab(0.30, 0.675, 0.045, 0.030, 0.06, i.dark);
    c.cut(&[(-0.05, 0.42), (0.06, 0.41), (0.04, 0.46), (0.07, 0.54), (-0.05, 0.54), (-0.03, 0.47)], 0.02, body.shade(0.10));
    // Tongs lean at it, and what fell off glows on the ground.
    c.tongs(lay(0.44, 0.50).turn(0.16).size(0.56).z(0.06));
    c.hammer(lay(-0.50, 0.44).turn(-0.20).size(0.50).z(0.05));
    for k in 0..6 {
        let (x, s) = (c.rng.range(-0.5, 0.55), c.rng.range(0.012, 0.024));
        c.cut(&[(x - s, 0.01), (x + s, 0.0), (x + s * 0.3, s * 2.0)], 0.08 + 0.01 * k as f32, i.hot);
    }
    Item::new(c.d, 0.55).sink(0.0).hop(0.0)
}

/// The workshop around it, all of it behind z = 0 and at most 6 m wide: 0 a wooden smithy, 1 a rich one of
/// stone, 2 a cart of a smith who travels, 3 a glowing one inside a rock. The fire burns at x = -1.9, y = 0.95.
pub fn forge(hues: &Hues, rng: &mut Rng, kind: usize) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.014, rng, i);
    let (smoke, much): (P, f32) = match kind {
        0 => wooden(&mut c),
        1 => rich(&mut c),
        2 => travelling(&mut c),
        _ => inside_a_rock(&mut c),
    };
    let item = Item::new(c.d, 3.0).fire(FIRE.0, FIRE.1, 0.62).lamp(FIRE.0 + 0.5, FIRE.1 + 0.6, 6.5, i.lamp(2.2)).sink(0.0).hop(0.0).bend(0.25);
    if much > 0.0 { item.smoke(smoke.0, smoke.1, much) } else { item.fire(1.92, 0.42, 0.34) }
}

/// Coal with embers in it, at most `half` to both sides of the fire.
fn embers(c: &mut Cutter, half: f32, y: f32, z: f32) {
    let i = c.i;
    let jag = |c: &mut Cutter, half: f32, high: f32| -> Vec<P> {
        let mut l: Vec<P> = vec![(FIRE.0 - half, y - 0.10), (FIRE.0 + half, y - 0.10)];
        for k in 0..9 {
            let t = k as f32 / 8.0;
            let arch = (t * std::f32::consts::PI).sin().max(0.0);
            l.push((lerp(FIRE.0 + half, FIRE.0 - half, t), y + high * arch * c.rng.range(0.5, 1.2) + if k % 2 == 0 { 0.03 } else { -0.03 }));
        }
        l
    };
    let l = jag(c, half, 0.20);
    c.cut(&l, z, i.hot);
    for k in 0..9 {
        let (x, s, a) = (FIRE.0 + c.off(half * 0.9), c.rng.range(0.05, 0.10), c.off(1.0));
        let hot = k % 3 == 0;
        c.on(lay(x, y + 0.02).turn(a).z(z + 0.02 + 0.008 * k as f32), |c| {
            c.cut(&[(-s, -s * 0.7), (s * 0.9, -s), (s, s * 0.6), (-s * 0.4, s * 0.9)], 0.0, if hot { i.hot } else { i.coal });
        });
    }
}

/// A leather bellows on a frame that blows to the left, 1 m long.
fn bellows(c: &mut Cutter, at: Lay) {
    let i = c.i;
    c.on(at, |c| {
        for x in [-0.12f32, 0.42] {
            c.beam((x, -0.62), (x + 0.02, 0.05), 0.07, -0.05, i.beam);
        }
        c.cut(&[(-0.62, -0.05), (-0.18, -0.09), (-0.18, 0.09), (-0.62, 0.05)], 0.0, i.iron);
        // Folds of leather between two boards.
        let leather = Paint::fade(i.roof2.top, i.beam.low).of(Stuff::Crumpled);
        let mut l: Vec<P> = vec![(-0.22, -0.06), (0.10, -0.20), (0.50, -0.26)];
        for k in 0..5 {
            let y = lerp(-0.26, 0.38, (k as f32 + 0.5) / 5.0);
            l.extend([(0.62, y - 0.03), (0.52, y + 0.05)]);
        }
        l.extend([(0.10, 0.28), (-0.22, 0.06)]);
        c.cut(&l, 0.02, leather);
        for k in 0..3 {
            let t = (k as f32 + 1.0) / 4.0;
            c.cut(&[(-0.18, lerp(-0.05, 0.05, t) - 0.008), (0.56, lerp(-0.24, 0.36, t) - 0.02), (0.56, lerp(-0.24, 0.36, t) + 0.02), (-0.18, lerp(-0.05, 0.05, t) + 0.008)], 0.034, leather.shade(-0.30));
        }
        c.beam((-0.24, 0.07), (0.62, 0.42), 0.07, 0.05, i.plank);
        c.beam((-0.24, -0.07), (0.62, -0.28), 0.07, 0.05, i.plank);
        c.limb(&[(0.52, 0.40), (0.86, 0.62), (0.94, 0.98)], 0.06, 0.05, 0.03, i.beam);
    });
}

/// A hearth of rough stones with a hood that leads into a chimney.
fn hearth(c: &mut Cutter, y: [f32; 2], z: f32) {
    let i = c.i;
    let x = FIRE.0;
    // Soot and hot bricks behind the fire.
    c.cut(&[(x - 0.72, 0.7), (x + 0.72, 0.7), (x + 0.66, 2.2), (x - 0.66, 2.2)], z - 0.18, i.dark);
    c.cut(&[(x - 0.50, 0.8), (x + 0.50, 0.8), (x + 0.36, 1.36), (x + 0.12, 1.26), (x, 1.66), (x - 0.18, 1.30), (x - 0.38, 1.48)], z - 0.15, i.hot.shade(-0.35).glow(0.35));
    c.cut(&[(x - 0.80, -0.2), (x + 0.80, -0.2), (x + 0.76, 0.84), (x - 0.76, 0.84)], z, i.rock.shade(-0.35));
    c.masonry([-0.05, 0.80], 4, 0.34, z + 0.02, i.stone, |_| x - 0.80, |_| x + 0.80);
    c.masonry([0.78, 0.93], 1, 0.44, z + 0.07, i.stone.shade(0.12), |_| x - 0.90, |_| x + 0.90);
    embers(c, 0.60, 0.94, z + 0.05);
    // The place where the coal lies.
    c.arch((x, 0.05), 0.24, 0.13, 5, [0.0, std::f32::consts::PI], z + 0.06, i.stone.shade(0.10));
    c.cut(&[(x - 0.23, -0.1), (x + 0.23, -0.1), (x + 0.23, 0.10), (x + 0.12, 0.26), (x - 0.12, 0.26), (x - 0.23, 0.10)], z + 0.055, i.dark);
    c.cut(&[(x - 0.18, 0.0), (x + 0.16, 0.0), (x + 0.06, 0.10), (x - 0.04, 0.06), (x - 0.10, 0.12)], z + 0.065, i.hot.glow(0.6));
    for s in [-1.0f32, 1.0] {
        c.beam((x + s * 0.76, 0.9), (x + s * 0.76, y[0]), 0.13, z + 0.02, i.beam);
    }
    let (a, b) = (0.86, 0.32);
    let half = move |h: f32| lerp(a, b, ((h - y[0] - 0.1) / 0.95).clamp(0.0, 1.0).powf(0.7));
    c.cut(&[(x - a, y[0]), (x + a, y[0]), (x + b, y[0] + 1.05), (x + b, y[1]), (x - b, y[1]), (x - b, y[0] + 1.05)], z + 0.03, i.rock.shade(-0.30));
    let rows = ((y[1] - y[0]) / 0.24) as usize;
    c.masonry([y[0] + 0.08, y[1]], rows, 0.33, z + 0.045, i.stone, move |h| x - half(h), move |h| x + half(h));
    c.beam((x - a - 0.12, y[0] + 0.02), (x + a + 0.12, y[0] + 0.02), 0.17, z + 0.10, i.beam);
}

/// Tools on a rail, from `x[0]` to `x[1]`.
fn tool_rail(c: &mut Cutter, x: [f32; 2], y: f32, z: f32) {
    let i = c.i;
    c.beam((x[0] - 0.1, y), (x[1] + 0.1, y), 0.075, z, i.beam.shade(0.12));
    let n = ((x[1] - x[0]) / 0.30).round().max(2.0) as usize;
    let first = c.rng.below(5);
    for k in 0..n {
        let at = lerp(x[0], x[1], (k as f32 + 0.5) / n as f32);
        let l = lay(at, y).turn(c.off(0.05)).z(z + 0.03);
        c.cut(&[(at - 0.012, y - 0.05), (at + 0.012, y - 0.05), (at + 0.012, y + 0.05), (at - 0.012, y + 0.05)], z + 0.06, i.steel);
        match (k + first) % 5 {
            0 => c.hammer(l.size(0.62)),
            1 => c.tongs(l.size(0.78)),
            2 => {
                // A saw with teeth on one side.
                let mut p: Vec<P> = vec![(-0.06, -0.10), (-0.05, -0.80), (0.0, -0.84)];
                for m in 0..7 {
                    let h = lerp(-0.80, -0.20, m as f32 / 6.0);
                    p.extend([(0.085, h), (0.045, h + 0.06)]);
                }
                p.push((0.06, -0.10));
                c.on(l, |c| {
                    c.cut(&p, 0.0, i.steel);
                    c.cut(&[(-0.08, -0.16), (0.09, -0.16), (0.06, 0.03), (-0.05, 0.03)], 0.02, i.plank);
                });
            }
            3 => {
                c.horseshoe(lay(at, y - 0.18).size(0.30).z(z + 0.03));
                c.horseshoe(lay(at + 0.02, y - 0.46).size(0.27).z(z + 0.045));
            }
            _ => c.sword(lay(at, y - 0.98).size(0.95).z(z + 0.03), i.cloth[1]),
        }
    }
}

/// A round stone that sharpens blades.
fn grindstone(c: &mut Cutter, at: Lay) {
    let i = c.i;
    c.on(at, |c| {
        for s in [-1.0f32, 1.0] {
            c.beam((s * 0.46, -0.05), (s * 0.10, 0.62), 0.09, 0.0, i.beam);
        }
        c.beam((-0.40, 0.18), (0.40, 0.18), 0.07, 0.01, i.beam);
        c.d.lay(&disc(0.40, 14).into_iter().map(|p| p + vec2(0.0, 0.66)).collect::<Line>(), 0.05, i.stone.shade(0.12));
        c.d.lay(&disc(0.27, 12).into_iter().map(|p| p + vec2(0.0, 0.66)).collect::<Line>(), 0.07, i.stone.shade(-0.10));
        c.d.lay(&star(0.12, 0.07, 6).into_iter().map(|p| p + vec2(0.0, 0.66)).collect::<Line>(), 0.09, i.iron);
        c.cut(&[(0.0, 0.63), (0.26, 0.60), (0.26, 0.44), (0.40, 0.44), (0.40, 0.50), (0.32, 0.50), (0.32, 0.66), (0.0, 0.69)], 0.11, i.iron.shade(0.15));
    });
}

/// 0: open to the road, of wood, black with soot; everything has its nail.
fn wooden(c: &mut Cutter) -> (P, f32) {
    let i = c.i;
    // The wall at the back.
    c.cut(&[(-2.95, -0.2), (2.95, -0.2), (2.95, 3.3), (-2.95, 3.3)], -1.32, i.dark);
    c.planks([-2.92, 2.92], 19, -1.30, i.plank.shade(-0.26), 0.0, |_| -0.2, |_| 3.25);
    for y in [1.18, 2.56] {
        c.beam((-2.95, y), (2.95, y), 0.15, -1.24, i.beam);
    }
    // A small window high up, and the light of a lamp under it.
    c.window(0.12, 2.72, 0.86, 0.36, -1.24, 0);
    tool_rail(c, [0.62, 2.72], 2.44, -1.18);
    c.shield(lay(-0.62, 1.96).size(0.70).z(-1.16), 0, i.cloth[0]);
    c.antlers(lay(-0.62, 2.40).size(0.52).z(-1.16), 3);
    // A bench with work that is not finished.
    for x in [1.32f32, 2.72] {
        c.beam((x, -0.1), (x, 0.82), 0.12, -0.92, i.beam);
    }
    c.cut(&[(1.20, 0.10), (2.84, 0.10), (2.84, 0.80), (1.20, 0.80)], -0.98, i.dark);
    c.beam((1.12, 0.86), (2.92, 0.86), 0.12, -0.80, i.plank.shade(0.05));
    c.helmet(lay(1.52, 0.92).size(0.36).z(-0.78), 2);
    c.cut(&[(1.84, 0.93), (2.30, 0.93), (2.44, 1.04), (1.80, 1.02)], -0.78, i.steel);
    c.cut(&[(2.44, 0.92), (2.74, 0.92), (2.70, 1.10), (2.60, 1.10), (2.60, 1.24), (2.50, 1.24), (2.50, 1.10), (2.46, 1.10)], -0.77, i.iron);
    hearth(c, [1.86, 5.2], -0.72);
    bellows(c, lay(-0.62, 0.86).size(0.86).z(-0.52));
    // Swords in a barrel, water in another one.
    for (k, a) in [-0.24f32, 0.02, 0.26].into_iter().enumerate() {
        c.sword(lay(2.16 - a * 0.2, 1.42).turn(std::f32::consts::PI + a).size(1.0).z(-0.58 + 0.02 * k as f32), i.cloth[k]);
    }
    c.barrel(2.16, -0.1, 0.62, 0.78, -0.46);
    grindstone(c, lay(1.38, -0.05).size(0.86).z(-0.40));
    c.stack(-2.62, -0.1, 3, 2, 0.13, -0.40);
    // The front: posts, a beam, and a heavy roof.
    for s in [-1.0f32, 1.0] {
        c.beam((s * 2.80, -0.4), (s * 2.76, 3.05), 0.22, -0.26, i.beam);
        c.beam((s * 2.76, 2.22), (s * 2.06, 2.96), 0.13, -0.24, i.beam);
        c.lantern(s * 2.44, 2.44, 0.62, -0.17);
    }
    c.beam((-2.98, 3.02), (2.98, 3.02), 0.20, -0.21, i.beam.shade(0.08));
    roof(c, Cover::Slates, 0.32, [-2.86, 2.86], [-2.10, 2.10], [3.05, 4.86], -0.60);
    gable(c, Style::Stilts, 1.02, 3.12, 0.74, 0.35, 1.44, -0.38);
    c.skull(lay(-0.36, 3.05).size(0.46).z(-0.10), true);
    c.antlers(lay(-0.36, 3.24).size(0.80).z(-0.12), 4);
    c.sign(1.92, 2.90, 0.6, -0.12, Mark::Hammer);
    for x in [-1.24f32, -1.06, -0.86] {
        let y = 2.84 + c.off(0.03);
        c.horseshoe(lay(x, y).size(0.20).z(-0.10));
    }
    ((FIRE.0, 5.35), 0.9)
}

/// 1: a hall of stone whose chimney is a dragon; its mouth is the hearth.
fn rich(c: &mut Cutter) -> (P, f32) {
    let i = c.i;
    c.cut(&[(-3.0, -0.2), (3.0, -0.2), (3.0, 4.35), (-3.0, 4.35)], -1.34, i.rock.shade(-0.36));
    c.masonry([-0.1, 4.3], 11, 0.60, -1.32, i.stone.shade(-0.12), |_| -2.96, |_| 2.96);
    // Battlements, every one with a point of iron.
    for k in 0..6 {
        let x = lerp(-2.62, 2.62, k as f32 / 5.0);
        c.cut(&[(x - 0.32, 4.28), (x + 0.32, 4.28), (x + 0.30, 4.82), (x, 5.0), (x - 0.30, 4.82)], -1.26, i.stone.shade(-0.04));
        c.cut(&[(x - 0.035, 4.94), (x + 0.035, 4.94), (x, 5.36)], -1.24, i.iron);
    }
    c.masonry([4.20, 4.36], 1, 0.70, -1.22, i.stone.shade(0.14), |_| -3.0, |_| 3.0);
    // Two pointed arches: a window behind the smith, a room for armour beside it.
    for (x, half, top, glow) in [(0.20f32, 0.78f32, 2.25f32, true), (2.12, 0.62, 1.92, false)] {
        let tip = top + half * 1.25;
        let inner: Vec<P> = vec![(x - half, 0.0), (x + half, 0.0), (x + half, top), (x + half * 0.62, top + half * 0.74), (x, tip), (x - half * 0.62, top + half * 0.74), (x - half, top)];
        c.cut(&inner, -1.24, i.dark);
        if glow {
            // Light falls through a tall window with a sun.
            for (a, b) in [(-0.62f32, -0.22f32), (-0.18, 0.18), (0.22, 0.62)] {
                let h = |t: f32| top + 0.05 + (1.0 - t.abs() / 0.80) * half * 0.86;
                c.cut(&[(x + a, 1.30), (x + b, 1.30), (x + b, h(b)), (x + a, h(a))], -1.21, i.glow.glow(0.50));
            }
            c.d.on(lay(x, top + 0.18), |d| {
                d.lay(&star(0.34, 0.20, 10), -1.18, i.gold);
                d.lay(&disc(0.13, 8), -1.16, i.hot);
            });
            c.masonry([-0.05, 1.20], 4, 0.44, -1.22, i.stone.shade(-0.16), |_| x - half, |_| x + half);
            c.beam((x - half, 1.26), (x + half, 1.26), 0.14, -1.17, i.stone.shade(0.10));
        }
        for s in [-1.0f32, 1.0] {
            // The stones of the arch, on both sides up to the point.
            let n = 4;
            for k in 0..n {
                let at = |t: f32| {
                    let t = t / n as f32;
                    vec2(x + s * half * (1.0 - t.powf(1.7)), lerp(top, tip, t.powf(0.72)))
                };
                let (p, q) = (at(k as f32 + 0.05), at(k as f32 + 0.95));
                let side = vec2(q.y - p.y, -(q.x - p.x)).normalized() * s * 0.22;
                c.d.lay(&[p, p + side, q + side, q], -1.17 + 0.01 * (k % 2) as f32, i.stone.shade(0.10 - 0.10 * (k % 2) as f32));
            }
            // Columns.
            let at = x + s * (half + 0.10);
            c.cut(&[(at - 0.11, 0.0), (at + 0.11, 0.0), (at + 0.095, top), (at - 0.095, top)], -1.14, i.stone.shade(0.02));
            c.cut(&[(at - 0.02, 0.2), (at + 0.10, 0.2), (at + 0.085, top - 0.1), (at - 0.01, top - 0.1)], -1.12, i.stone.shade(-0.22).tilt(0.4, 0.0));
            c.cut(&[(at - 0.13, top - 0.08), (at + 0.13, top - 0.08), (at + 0.20, top + 0.12), (at - 0.20, top + 0.12)], -1.09, i.stone.shade(0.20));
            c.cut(&[(at - 0.20, -0.1), (at + 0.20, -0.1), (at + 0.14, 0.24), (at - 0.14, 0.24)], -1.09, i.stone.shade(0.12));
        }
        c.cut(&[(x - 0.12, tip - 0.02), (x + 0.12, tip - 0.02), (x + 0.17, tip + 0.34), (x, tip + 0.44), (x - 0.17, tip + 0.34)], -1.13, i.stone.shade(0.22));
    }
    c.armour(lay(2.12, 0.05).size(1.55).z(-1.05), i.cloth[0]);
    c.helmet(lay(2.12, 1.62).size(0.40).z(-0.98), 1);
    // Trophies and banners under the battlements.
    trophy(c, lay(1.22, 3.84).size(0.64).z(-1.08), 1, i.cloth[0]);
    for (x, m) in [(0.20f32, Mark::Sun), (2.24, Mark::Claw)] {
        c.banner(x, 4.12, 0.62, 0.92, -1.06, i.cloth[1], Some(m));
    }
    dragon(c);
    // A chest-high shelf of blades in front of the pillar, and a basin of water.
    c.cut(&[(1.24, -0.1), (2.92, -0.1), (2.82, 0.52), (1.34, 0.52)], -0.66, i.stone.shade(-0.10));
    c.cut(&[(1.16, 0.46), (3.0, 0.46), (2.96, 0.64), (1.20, 0.64)], -0.60, i.stone.shade(0.16));
    c.cut(&[(1.42, 0.14), (2.06, 0.14), (2.02, 0.40), (1.46, 0.40)], -0.62, i.stone.shade(-0.30));
    c.cut(&[(2.16, 0.14), (2.74, 0.14), (2.70, 0.40), (2.20, 0.40)], -0.62, i.stone.shade(-0.30));
    for (k, x) in [1.46f32, 1.72, 1.98].into_iter().enumerate() {
        c.sword(lay(x, 0.60).turn(-0.10 + 0.05 * k as f32).size(0.92).z(-0.72 + 0.02 * k as f32), i.cloth[k]);
    }
    c.shield(lay(2.56, 0.96).size(0.70).turn(-0.12).z(-0.55), 0, i.cloth[2]);
    // Light from a ring of candles.
    c.chain((0.96, 4.3), (0.96, 3.20), 0.0, 0.15, -0.62);
    c.cut(&[(0.44, 3.02), (0.60, 2.92), (1.32, 2.92), (1.48, 3.02), (1.32, 3.06), (0.60, 3.06)], -0.62, i.iron);
    for s in [-1.0f32, 1.0] {
        c.beam((0.96, 3.24), (0.96 + s * 0.44, 3.02), 0.035, -0.64, i.iron);
    }
    for x in [0.50f32, 0.73, 0.96, 1.19, 1.42] {
        c.slab(x, 3.04, 0.07, 0.17, -0.60, i.bone);
        c.cut(&[(x - 0.032, 3.23), (x + 0.032, 3.23), (x, 3.38)], -0.58, i.hot.glow(1.0));
    }
    ((FIRE.0, 5.75), 1.0)
}

/// The dragon looks at the smith: a lower jaw full of coal, an upper one with fangs, horns, a neck of scales.
fn dragon(c: &mut Cutter) {
    let i = c.i;
    let x = FIRE.0;
    let (body, dark) = (i.rock.shade(-0.05), i.rock.shade(-0.34));
    let z = -0.78;
    let neck = |s: f32| move |y: f32| x + s * lerp(0.98, 0.34, ((y - 2.2) / 3.3).clamp(0.0, 1.0).powf(0.6));
    c.cut(&[(neck(-1.0)(2.2), 2.2), (neck(1.0)(2.2), 2.2), (neck(1.0)(3.4), 3.4), (x + 0.36, 5.55), (x - 0.36, 5.55), (neck(-1.0)(3.4), 3.4)], z - 0.20, dark);
    c.cover(Cover::Scales, [2.35, 5.50], 0.27, z - 0.18, body.shade(-0.10), neck(-1.0), neck(1.0));
    // Spines on both sides of the neck.
    for k in 0..6 {
        let y = 2.9 + 0.42 * k as f32;
        for s in [-1.0f32, 1.0] {
            let e = neck(s)(y);
            c.cut(&[(e - s * 0.06, y - 0.14), (e + s * 0.24, y + 0.16), (e - s * 0.04, y + 0.12)], z - 0.21, i.bone.shade(-0.22));
        }
    }
    // The throat: hot and dark.
    c.cut(&[(x - 0.92, 0.7), (x + 0.92, 0.7), (x + 0.90, 2.1), (x - 0.90, 2.1)], z - 0.16, i.dark);
    c.cut(&[(x - 0.62, 0.8), (x + 0.62, 0.8), (x + 0.46, 1.46), (x + 0.20, 1.30), (x, 1.80), (x - 0.22, 1.34), (x - 0.44, 1.58)], z - 0.13, i.hot.glow(0.42).shade(-0.25));
    // The lower jaw is a bowl.
    c.cut(&[(x - 1.05, 0.98), (x - 0.98, 0.42), (x - 0.62, -0.1), (x + 0.62, -0.1), (x + 0.98, 0.42), (x + 1.05, 0.98), (x + 0.82, 0.86), (x - 0.82, 0.86)], z + 0.06, body);
    c.cut(&[(x - 0.70, 0.62), (x - 0.40, 0.08), (x + 0.40, 0.08), (x + 0.70, 0.62), (x + 0.30, 0.44), (x - 0.30, 0.44)], z + 0.10, body.shade(0.14).tilt(0.0, -0.3));
    embers(c, 0.74, 0.93, z + 0.04);
    for (k, at) in [-0.88f32, -0.62, -0.34, 0.34, 0.62, 0.88].into_iter().enumerate() {
        let h = [0.40, 0.24, 0.18, 0.18, 0.24, 0.40][k];
        c.cut(&[(x + at - 0.085, 0.80), (x + at + 0.085, 0.80), (x + at * 1.03, 0.86 + h)], z + 0.085, i.bone);
    }
    // The upper jaw with the snout.
    for s in [-1.0f32, 1.0] {
        c.limb(&[(x + s * 0.62, 2.30), (x + s * 1.02, 2.62), (x + s * 1.06, 3.06), (x + s * 0.86, 3.50)], 0.34, 0.02, z - 0.02, i.bone.shade(-0.10));
        c.cut(&[(x + s * 0.86, 1.70), (x + s * 1.10, 1.52), (x + s * 1.06, 2.02), (x + s * 0.84, 2.24)], z + 0.02, body.shade(-0.16));
        c.cut(&[(x, 1.86), (x + s * 0.52, 1.72), (x + s * 1.00, 1.60), (x + s * 0.98, 2.04), (x + s * 0.72, 2.38), (x + s * 0.24, 2.52), (x, 2.46)], z + 0.06, body.shade(if s < 0.0 { 0.08 } else { -0.12 }).tilt(s * 0.4, 0.2));
        // Brow and eye.
        c.cut(&[(x + s * 0.30, 2.02), (x + s * 0.44, 1.97), (x + s * 0.74, 2.12), (x + s * 0.60, 2.14)], z + 0.09, i.hot.glow(1.0));
        c.cut(&[(x + s * 0.20, 2.10), (x + s * 0.50, 2.09), (x + s * 0.92, 2.34), (x + s * 0.60, 2.36), (x + s * 0.28, 2.26)], z + 0.13, body.shade(0.18).tilt(s * 0.2, 0.5));
        c.cut(&[(x, 1.66), (x + s * 0.36, 1.70), (x + s * 0.44, 1.86), (x + s * 0.22, 2.16), (x, 2.30)], z + 0.14, body.shade(if s < 0.0 { 0.20 } else { 0.0 }).tilt(s * 0.5, 0.1));
        c.cut(&[(x + s * 0.14, 1.78), (x + s * 0.28, 1.80), (x + s * 0.24, 1.90)], z + 0.17, i.dark);
    }
    for (k, at) in [-0.90f32, -0.64, -0.42, -0.18, 0.18, 0.42, 0.64, 0.90].into_iter().enumerate() {
        let h = [0.26, 0.22, 0.46, 0.18, 0.18, 0.46, 0.22, 0.26][k];
        let y = if at.abs() < 0.3 { 1.72 } else { 1.76 - at.abs() * 0.12 };
        c.cut(&[(x + at - 0.075, y), (x + at + 0.075, y), (x + at * 0.97, y - h)], z + 0.12, i.bone);
    }
    for k in 0..4 {
        let (y, w) = (2.42 + 0.16 * k as f32, 0.15 - 0.02 * k as f32);
        c.cut(&[(x - w, y), (x + w, y), (x, y + 0.30)], z + 0.10 - 0.02 * k as f32, i.bone.shade(-0.12));
    }
}

/// 2: everything on one wagon: its tail is the hearth, its side opens as a shop.
fn travelling(c: &mut Cutter) -> (P, f32) {
    let i = c.i;
    let (l, r) = (-1.28f32, 2.62f32);
    // The box, built like a small house on wheels.
    c.cut(&[(l, 0.72), (r, 0.72), (r + 0.10, 2.62), (l - 0.10, 2.62)], -0.86, i.dark);
    c.boards([0.72, 1.30], 3, -0.84, i.plank, move |_| l - 0.02, move |_| r + 0.02);
    for x in [l, -0.72, 2.05, r] {
        c.beam((x, 0.68), (x + 0.02, 2.66), 0.12, -0.76, i.beam);
    }
    c.planks([l + 0.05, -0.74], 3, -0.80, i.plank.shade(-0.08), 0.0, |_| 1.30, |_| 2.6);
    c.planks([2.08, r], 3, -0.80, i.plank.shade(-0.08), 0.0, |_| 1.30, |_| 2.6);
    // The open side: tools in the lamplight.
    c.cut(&[(-0.64, 1.34), (1.98, 1.34), (1.98, 2.56), (-0.64, 2.56)], -0.83, i.glow.shade(-0.45).glow(0.20));
    tool_rail(c, [-0.52, 1.90], 2.42, -0.80);
    c.beam((-0.76, 1.32), (2.12, 1.32), 0.10, -0.66, i.plank.shade(0.12));
    c.helmet(lay(1.42, 1.37).size(0.34).z(-0.68), 0);
    c.helmet(lay(1.80, 1.37).size(0.30).z(-0.67), 1);
    c.cut(&[(-0.52, 1.37), (0.16, 1.37), (0.30, 1.45), (0.10, 1.50), (-0.52, 1.47)], -0.68, i.steel);
    // A flap of cloth holds off the rain.
    let n = 8;
    for k in 0..n {
        let t = |s: f32| lerp(-0.92, 2.28, (k as f32 + s) / n as f32);
        let p = if k % 2 == 0 { i.cloth[0] } else { i.wall.shade(0.10).of(Stuff::Cloth) };
        let tip = 2.12 + c.off(0.05);
        c.cut(&[(t(0.0), 2.34), ((t(0.0) + t(1.0)) * 0.5, tip), (t(1.0), 2.34), (t(0.98) - 0.02, 2.74), (t(0.02) + 0.02, 2.74)], -0.44, p.tilt(0.0, 0.35));
    }
    c.beam((-0.94, 2.74), (2.30, 2.74), 0.08, -0.41, i.beam);
    for x in [-0.86f32, 2.22] {
        c.beam((x * 0.98, 1.36), (x, 2.36), 0.05, -0.46, i.beam);
    }
    // A round roof with boards, patches and what does not fit inside.
    let (y0, y1) = (2.62f32, 3.42f32);
    let arch = |x: f32| {
        let t = ((x - 0.67) / 2.30).clamp(-1.0, 1.0);
        y0 + (y1 - y0) * (1.0 - t * t).max(0.0).sqrt()
    };
    let mut line: Vec<P> = vec![(-1.62, y0 - 0.06), (2.96, y0 - 0.06)];
    line.extend((0..=12).map(|k| lerp(2.96, -1.62, k as f32 / 12.0)).map(|x| (x, arch(x))));
    c.cut(&line, -0.72, i.roof2.shade(-0.25));
    for k in 0..9 {
        let t = |s: f32| lerp(-1.56, 2.90, (k as f32 + s) / 9.0);
        let (a, b) = (t(0.04), t(0.96));
        c.cut(&[(a, y0 - 0.12), (b, y0 - 0.12), (b, arch(b) + 0.03), (a, arch(a) + 0.03)], -0.69 + 0.008 * (k % 2) as f32, i.roof.shade(if k % 2 == 0 { -0.12 } else { 0.05 }).of(Stuff::Bark));
    }
    c.limb(&[(-1.70, y0 - 0.02), (-0.60, arch(-0.60) + 0.06), (0.67, y1 + 0.07), (1.94, arch(1.94) + 0.06), (3.0, y0 - 0.02)], 0.10, 0.10, -0.62, i.beam);
    c.crate_(0.10, y1 - 0.02, 0.62, 0.36, -0.78);
    c.sack(0.68, y1, 0.50, 0.52, -0.77);
    c.lance(lay(1.30, 3.2).turn(-1.36).z(-0.74), 1.5, false);
    c.rope((-0.40, y1 + 0.02), (1.30, y1 + 0.06), -0.18, 0.04, -0.70, i.straw);
    // The hearth on the tail: an iron bowl with a pipe that has seen many bends.
    let x = FIRE.0;
    c.cut(&[(x - 0.88, 0.50), (l + 0.2, 0.50), (l + 0.2, 0.66), (x - 0.88, 0.66)], -0.72, i.beam);
    c.cut(&[(x - 0.66, 0.98), (x - 0.46, 0.58), (x + 0.46, 0.58), (x + 0.66, 0.98)], -0.56, i.iron);
    c.cut(&[(x - 0.76, 0.90), (x + 0.76, 0.90), (x + 0.72, 1.00), (x - 0.72, 1.00)], -0.50, i.iron.shade(0.18));
    for s in [-0.44f32, -0.15, 0.15, 0.44] {
        c.d.on(lay(x + s, 0.80), |d| {
            d.lay(&disc(0.045, 6), -0.53, i.steel);
        });
    }
    embers(c, 0.52, 0.98, -0.58);
    c.cut(&[(x - 0.72, 1.74), (x + 0.72, 1.74), (x + 0.20, 2.34), (x - 0.20, 2.34)], -0.62, i.iron);
    c.cut(&[(x - 0.80, 1.68), (x + 0.80, 1.68), (x + 0.76, 1.80), (x - 0.76, 1.80)], -0.57, i.iron.shade(0.20));
    c.limb(&[(x, 2.26), (x + 0.02, 2.82), (x - 0.20, 3.16), (x - 0.16, 3.86)], 0.30, 0.26, -0.66, i.iron);
    for (y, dx) in [(2.42, 0.0), (2.86, 0.0), (3.40, -0.18)] {
        c.slab(x + dx, y, 0.36, 0.08, -0.62, i.iron.shade(0.22));
    }
    c.cut(&[(x - 0.48, 3.84), (x + 0.16, 3.84), (x - 0.16, 4.12)], -0.60, i.iron.shade(0.10));
    for s in [-0.66f32, 0.66] {
        c.beam((x + s, 0.94), (x + s, 1.74), 0.05, -0.60, i.iron);
    }
    // Wheels, steps, and everything that hangs at the outside.
    c.beam((-2.6, 0.62), (3.0, 0.62), 0.13, -0.60, i.beam);
    c.wheel(lay(-0.92, 0.58).z(-0.52), 0.60);
    c.wheel(lay(2.16, 0.58).z(-0.52), 0.60);
    c.shield(lay(0.30, 0.98).size(0.52).z(-0.60), 1, i.cloth[2]);
    c.shield(lay(0.92, 0.98).size(0.50).z(-0.60), 0, i.cloth[0]);
    c.shield(lay(1.50, 1.00).size(0.50).z(-0.60), 2, i.cloth[1]);
    for (k, at) in [2.30f32, 2.52, 2.76].into_iter().enumerate() {
        c.hung(lay(at, 2.52).z(-0.58), 0.8, |c| {
            c.rope((0.0, 0.0), (0.0, -0.22), 0.0, 0.025, 0.0, i.beam);
            match k {
                0 => c.cut(&[(-0.13, -0.22), (0.13, -0.22), (0.10, -0.44), (-0.10, -0.44)], 0.01, i.iron),
                1 => c.horseshoe(lay(0.0, -0.32).size(0.26)),
                _ => c.cut(&[(-0.02, -0.20), (0.02, -0.20), (0.03, -0.50), (0.12, -0.60), (0.0, -0.76), (-0.12, -0.60), (-0.03, -0.50)], 0.01, i.steel),
            }
        });
    }
    c.lantern(-0.98, 2.40, 0.62, -0.50);
    c.beam((2.88, 0.6), (2.94, 4.1), 0.07, -0.70, i.beam);
    c.banner(2.62, 4.02, 0.56, 1.10, -0.66, i.cloth[0], Some(Mark::Hammer));
    c.skull(lay(l - 0.02, 2.62).size(0.40).z(-0.52), true);
    c.antlers(lay(l - 0.02, 2.80).size(0.60).z(-0.54), 3);
    c.sack(1.14, -0.08, 0.46, 0.46, -0.44);
    c.crate_(1.62, -0.08, 0.52, 0.40, -0.48);
    ((x - 0.16, 4.2), 0.75)
}

/// A ring of rock, `half` wide and `top` high, with an opening that is smaller by `rim`.
fn rock_ring(c: &mut Cutter, half: f32, top: f32, rim: f32, z: f32, paint: Paint) {
    let n = 13;
    let mut out: Vec<P> = Vec::new();
    let mut hole: Vec<P> = Vec::new();
    for k in 0..=n {
        let a = std::f32::consts::PI * k as f32 / n as f32;
        let (s, co) = a.sin_cos();
        let shape = |hx: f32, hy: f32| (hx * co.signum() * co.abs().powf(0.62), hy * s.max(0.0).powf(0.60));
        let j = if k % 2 == 0 { 1.0 } else { 0.0 };
        let (wx, wy) = shape(half - 0.24 * j * c.rng.range(0.4, 1.0), top - 0.34 * (1.0 - j) * c.rng.range(0.4, 1.0));
        out.push((wx, wy - 0.2));
        let (wx, wy) = shape(half - rim - 0.12 * c.rng.unit(), top - rim - 0.42 * j * c.rng.range(0.3, 1.0));
        hole.push((wx, wy - 0.2));
    }
    // It is open at the bottom, therefore one line instead of a hole.
    hole.reverse();
    out.extend(hole);
    c.cut(&out, z, paint);
}

/// The mountain bleeds behind the last wall: falls of fire between teeth of rock, and a lake under them.
fn lava(c: &mut Cutter) {
    let i = c.i;
    let (hot, bright) = (i.hot.shade(-0.55).glow(0.30), i.glow.glow(0.80));
    c.cut(&[(-1.25, 0.2), (1.65, 0.2), (1.62, 2.4), (0.9, 3.2), (-0.5, 3.2), (-1.25, 2.2)], -1.36, hot);
    for (k, (x, w, top)) in [(-0.74f32, 0.15f32, 2.5f32), (-0.22, 0.26, 3.1), (0.52, 0.19, 2.8), (1.08, 0.24, 2.9)].into_iter().enumerate() {
        let j: [f32; 4] = std::array::from_fn(|_| c.rng.signed() * 0.06);
        let fall = |k: f32| -> Vec<P> {
            let w = w * k;
            vec![(x - w * 1.5, 0.3), (x + w * 1.5, 0.3), (x + w + j[0], 1.0), (x + w * 0.8 + j[1], 1.8), (x + w * 0.9 + j[2], top), (x - w * 0.7 + j[2], top), (x - w * 0.9 + j[1], 1.8), (x - w + j[3], 1.0)]
        };
        let z = -1.345 + 0.012 * k as f32;
        c.cut(&fall(1.0), z, i.hot.glow(0.75));
        c.cut(&fall(0.45), z + 0.006, bright);
    }
    let rock = i.rock.shade(-0.40);
    for (k, (x, w, h, side)) in [(-1.12f32, 0.42f32, 2.1f32, 1.0f32), (-0.50, 0.17, 1.0, 1.0), (0.16, 0.24, 1.55, -1.0), (0.80, 0.15, 0.85, 1.0), (1.50, 0.40, 1.9, -1.0)].into_iter().enumerate() {
        c.cut(&[(x - w, 0.2), (x + w, 0.2), (x + w * 0.6, h * 0.45), (x + w * 0.35 * side, h), (x - w * 0.5, h * 0.55)], -1.29 + 0.012 * k as f32, rock.shade(0.06 * (k % 2) as f32));
        c.cut(&[(x - w * 0.9, 3.6), (x + w * 0.9, 3.6), (x + w * 0.3, 2.9), (x + w * 0.1, 3.5 - h * 0.62), (x - w * 0.4, 2.8)], -1.29 + 0.012 * k as f32, rock);
    }
    // The lake: a bright shore, waves, and the stones that keep it back.
    for (k, (y, p)) in [(0.56f32, i.hot.glow(0.70)), (0.44, bright), (0.32, i.hot.glow(0.85))].into_iter().enumerate() {
        let mut l: Vec<P> = vec![(-1.35, 0.1), (1.70, 0.1)];
        for m in 0..=8 {
            l.push((lerp(1.70, -1.35, m as f32 / 8.0), y + if m % 2 == 0 { 0.05 } else { -0.02 } + c.off(0.02)));
        }
        c.cut(&l, -1.225 + 0.006 * k as f32, p);
    }
    c.masonry([-0.16, 0.26], 2, 0.46, -1.195, i.rock.shade(-0.20), |_| -1.5, |_| 1.9);
}

/// 3: inside a rock. Nobody knows who hung up the chains.
fn inside_a_rock(c: &mut Cutter) -> (P, f32) {
    let i = c.i;
    let rock = i.rock;
    c.cut(&[(-2.5, -0.2), (2.5, -0.2), (2.4, 3.2), (1.2, 4.1), (-1.0, 4.2), (-2.4, 3.3)], -1.38, i.dark);
    lava(c);
    for (k, (half, top, rim)) in [(2.30, 3.75, 0.86), (2.60, 4.20, 0.66), (2.84, 4.62, 0.52), (2.98, 5.05, 0.40)].into_iter().enumerate() {
        rock_ring(c, half, top, rim, -1.20 + 0.29 * k as f32, rock.shade([-0.42, -0.26, -0.10, 0.06][k]).tilt([0.2, -0.2, 0.15, -0.1][k], 0.1));
    }
    // Facets and cracks on the outer rings, some of them hot.
    for (x, y, a, s) in [(-2.72f32, 1.2f32, 1.45f32, 0.62f32), (-2.50, 3.0, 1.0, 0.70), (2.70, 1.9, 1.62, 0.70), (2.36, 3.5, 2.2, 0.62), (-1.3, 4.45, 0.35, 0.60), (0.9, 4.60, -0.2, 0.70)] {
        c.on(lay(x, y).turn(a).size(s).z(-0.30), |c| {
            c.cut(&[(-0.62, -0.05), (-0.20, -0.22), (0.30, -0.16), (0.62, 0.06), (0.10, 0.18), (-0.30, 0.16)], 0.0, rock.shade(0.16).tilt(0.3, 0.3));
            c.cut(&[(-0.52, 0.02), (-0.10, -0.05), (0.02, 0.03), (0.40, -0.01), (0.04, 0.08), (-0.10, 0.02)], 0.02, i.hot.glow(0.8));
        });
    }
    // Stalactites of the second ring.
    for (k, x) in [-1.62f32, -0.72, 0.34, 1.28, 1.76].into_iter().enumerate() {
        let (w, h) = (c.rng.range(0.13, 0.20), c.rng.range(0.6, 1.1));
        c.cut(&[(x - w, 4.0), (x + w, 4.0), (x + w * 0.3, 3.6 - h * 0.5), (x, 3.62 - h), (x - w * 0.4, 3.6 - h * 0.4)], -0.72 + 0.02 * k as f32, rock.shade(-0.16 + 0.05 * k as f32));
    }
    // The hearth: a bowl of rock over a stream of fire.
    let x = FIRE.0;
    c.cut(&[(x - 0.85, -0.2), (x + 0.90, -0.2), (x + 0.62, 0.30), (x + 0.92, 0.96), (x + 0.50, 0.84), (x - 0.42, 0.86), (x - 0.92, 1.02), (x - 0.60, 0.34)], -0.50, rock.shade(0.02));
    for (s, t) in [(-1.0f32, 0.16), (1.0, -0.14)] {
        c.cut(&[(x + s * 0.10, -0.1), (x + s * 0.60, -0.1), (x + s * 0.44, 0.34), (x + s * 0.74, 0.86), (x + s * 0.20, 0.80)], -0.46, rock.shade(t).tilt(s * 0.4, 0.1));
    }
    c.cut(&[(x - 0.05, -0.1), (x + 0.16, -0.1), (x + 0.08, 0.26), (x + 0.20, 0.50), (x + 0.06, 0.88), (x - 0.10, 0.88), (x - 0.02, 0.52), (x - 0.14, 0.28)], -0.42, i.hot);
    embers(c, 0.66, 0.94, -0.44);
    for (dx, h) in [(-0.86f32, 1.02f32), (-0.62, 0.50), (0.66, 0.46), (0.88, 0.86)] {
        c.cut(&[(x + dx - 0.12, 0.72), (x + dx + 0.12, 0.72), (x + dx * 1.06, 0.80 + h)], -0.47, rock.shade(0.12));
    }
    // A stream of fire runs over the ground to the other side.
    let mut l: Vec<P> = wavy([-1.7, 2.6], 0.10, 14, 0.05, 3.0);
    l.extend(wavy([-1.7, 2.6], -0.02, 14, 0.03, 9.0).into_iter().rev());
    c.cut(&l, -0.62, i.hot);
    // A ladle on chains pours iron into a form.
    c.chain((1.52, 4.2), (1.60, 2.42), 0.0, 0.19, -0.40);
    c.chain((2.34, 4.0), (2.24, 2.42), 0.0, 0.19, -0.40);
    c.on(lay(1.92, 2.05).turn(0.16).z(-0.40), |c| {
        c.cut(&[(-0.46, 0.34), (-0.40, -0.12), (-0.20, -0.32), (0.20, -0.32), (0.40, -0.12), (0.46, 0.34)], 0.0, i.iron);
        c.cut(&[(-0.60, 0.42), (-0.46, 0.24), (0.52, 0.24), (0.50, 0.38)], 0.03, i.iron.shade(0.20));
        c.cut(&[(-0.44, 0.37), (0.44, 0.37), (0.30, 0.47), (-0.10, 0.43), (-0.34, 0.49)], -0.02, i.hot);
        c.cut(&[(-0.40, -0.02), (0.40, -0.02), (0.38, 0.06), (-0.38, 0.06)], 0.04, i.iron.shade(0.25));
    });
    c.cut(&[(1.28, 2.38), (1.44, 2.30), (1.50, 1.5), (1.62, 0.44), (1.34, 0.44), (1.36, 1.5)], -0.36, i.hot.glow(1.0));
    c.cut(&[(1.34, 2.30), (1.42, 2.26), (1.45, 1.4), (1.52, 0.46), (1.43, 0.46), (1.40, 1.4)], -0.35, i.glow.glow(1.0));
    c.cut(&[(1.08, -0.1), (2.56, -0.1), (2.44, 0.42), (1.20, 0.42)], -0.44, rock.shade(-0.06));
    c.cut(&[(1.22, 0.36), (2.42, 0.36), (2.30, 0.46), (1.34, 0.46)], -0.40, i.hot);
    c.cut(&[(1.60, 0.02), (2.08, 0.02), (2.02, 0.28), (1.66, 0.28)], -0.38, i.iron);
    // The great hammer that needs no hand, and hooks.
    c.chain((-0.72, 4.6), (-0.72, 3.62), 0.0, 0.20, -0.52);
    c.chain((0.72, 4.6), (0.72, 3.62), 0.0, 0.20, -0.52);
    c.cut(&[(-0.95, 3.02), (0.95, 3.02), (1.06, 3.14), (1.06, 3.52), (0.95, 3.64), (-0.95, 3.64), (-1.06, 3.52), (-1.06, 3.14)], -0.50, i.iron);
    c.cut(&[(-0.95, 3.02), (0.95, 3.02), (0.92, 3.14), (-0.92, 3.14)], -0.47, i.hot.glow(0.45));
    for s in [-0.80f32, 0.0, 0.80] {
        c.cut(&[(s - 0.10, 3.20), (s + 0.10, 3.20), (s + 0.10, 3.60), (s - 0.10, 3.60)], -0.46, i.iron.shade(0.18));
    }
    c.skull(lay(-0.40, 3.38).size(0.36).z(-0.44), true);
    c.skull(lay(0.40, 3.38).size(0.36).z(-0.44), true);
    c.chain((-2.62, 4.0), (-1.0, 4.35), 0.30, 0.20, -0.22);
    c.chain((1.0, 4.45), (2.70, 3.6), 0.26, 0.20, -0.22);
    c.chain((-1.16, 4.2), (-1.16, 2.86), 0.0, 0.15, -0.60);
    c.limb(&[(-1.16, 2.86), (-1.16, 2.62), (-1.02, 2.50), (-0.92, 2.64)], 0.07, 0.02, -0.58, i.iron);
    // Blades that somebody gave back to the mountain.
    for (k, (x, a, s)) in [(1.10f32, 0.10f32, 1.0f32), (-0.92, -0.14, 0.92), (2.52, -0.20, 1.05)].into_iter().enumerate() {
        c.sword(lay(x, 0.02).turn(a).size(s).z(-0.32 + 0.02 * k as f32), i.cloth[k]);
    }
    for (x, y, s) in [(-2.78f32, 0.16f32, 0.36f32), (-2.60, 0.42, 0.30), (2.44, 0.10, 0.32)] {
        let a = c.off(0.4);
        c.skull(lay(x, y).size(s).turn(a).z(-0.24), false);
    }
    dragon_head(c, lay(2.28, 4.62).wide(0.9, 0.9).z(-0.16), rock.shade(0.12));
    dragon_head(c, lay(-2.28, 4.62).wide(-0.9, 0.9).z(-0.16), rock.shade(0.12));
    ((0.0, 0.0), 0.0)
}
