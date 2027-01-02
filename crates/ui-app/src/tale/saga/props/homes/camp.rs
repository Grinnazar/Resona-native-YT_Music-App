//! Single things that a story needs: what one meets at a camp, at a market and on the road.

use egui::vec2;

use super::parts::{Cover, Cutter, Inks, Mark, P};
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::air::Hues;
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Line, Paint, Stuff, disc, lay, poly, star, teeth};
use crate::tale::saga::props::Item;
use crate::tale::saga::puppet::Body;

/// A set piece does not know in which season it is needed.
pub fn plain(hues: &Hues) -> Inks {
    Inks::new(hues, Season::Summer)
}

/// A stall on a market: striped cloth over goods that few can pay for.
pub fn stall_of(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.cut(&[(-1.05, 0.0), (1.05, 0.0), (1.0, 1.85), (-1.0, 1.85)], -0.30, i.dark);
    c.boards([0.95, 1.10], 1, -0.24, i.plank, |_| -1.0, |_| 1.0);
    for (k, x) in [-0.82f32, -0.52, -0.24, 0.10, 0.44, 0.76].into_iter().enumerate() {
        // Bottles and pots on the shelf at the back.
        let (w, h) = (c.rng.range(0.07, 0.11), c.rng.range(0.16, 0.30));
        let p = [i.roof, i.glow.glow(0.30), i.bone, i.roof2, i.gold, i.steel][k];
        c.cut(&[(x - w, 1.10), (x + w, 1.10), (x + w * 1.1, 1.10 + h * 0.6), (x + w * 0.4, 1.10 + h * 0.75), (x + w * 0.45, 1.10 + h * 1.1), (x - w * 0.45, 1.10 + h * 1.1), (x - w * 0.4, 1.10 + h * 0.75), (x - w * 1.1, 1.10 + h * 0.6)], -0.21, p);
    }
    for s in [-1.0f32, 1.0] {
        c.beam((s * 1.10, -0.4), (s * 1.06, 2.05), 0.09, -0.05, i.beam);
    }
    // The table with a cloth over it.
    c.planks([-1.08, 1.08], 9, -0.06, i.plank.shade(-0.12), 0.0, |_| -0.1, |_| 0.72);
    c.beam((-1.18, 0.76), (1.18, 0.76), 0.10, 0.03, i.beam.shade(0.10));
    let cloth = i.cloth[1];
    let mut l: Vec<P> = vec![(-0.50, 0.80), (0.42, 0.80)];
    for k in 0..5 {
        let x = 0.42 - 0.92 * k as f32 / 5.0;
        l.extend([(x + 0.02, 0.30 + c.off(0.05)), (x - 0.10, 0.16 + c.off(0.05))]);
    }
    c.cut(&l, 0.06, cloth);
    let sun = c.rng.range(0.13, 0.17);
    c.d.on(lay(-0.02, 0.52), |d| {
        d.lay(&star(sun, sun * 0.5, 8), 0.085, i.gold);
    });
    // Apples, bread and a fish.
    for k in 0..7 {
        let at = lay(-0.92 + 0.13 * (k % 4) as f32 + 0.06 * (k / 4) as f32, 0.87 + 0.10 * (k / 4) as f32);
        let p = i.leaf[(k * 2) % 3].of(Stuff::Card);
        c.d.on(at, |d| {
            d.lay(&disc(0.075, 7), 0.01 + 0.012 * (k % 3) as f32, p);
        });
    }
    c.cut(&[(-1.0, 0.78), (-0.38, 0.78), (-0.44, 0.90), (-0.94, 0.90)], 0.05, i.straw.shade(-0.2));
    c.cut(&[(-0.20, 0.80), (0.22, 0.80), (0.26, 0.92), (0.12, 1.02), (-0.10, 1.02), (-0.24, 0.92)], 0.02, i.straw);
    for x in [-0.10f32, 0.02, 0.14] {
        c.cut(&[(x - 0.03, 0.88), (x + 0.02, 0.86), (x + 0.05, 1.0), (x, 1.01)], 0.035, i.straw.shade(-0.35));
    }
    c.d.on(lay(0.72, 0.90).size(0.55), |d| {
        d.lay(&Mark::Fish.line(), 0.02, i.steel);
    });
    // Things that hang from the pole in front.
    for (k, x) in [-0.62f32, 0.66].into_iter().enumerate() {
        c.hung(lay(x, 1.80).z(0.0), 0.6, |c| {
            c.rope((0.0, 0.0), (0.0, -0.16), 0.0, 0.025, 0.0, i.beam);
            if k == 0 {
                for m in 0..3 {
                    let y = -0.16 - 0.10 * m as f32;
                    c.cut(&[(-0.10, y), (0.0, y - 0.05), (0.10, y), (0.05, y - 0.13), (-0.05, y - 0.13)], 0.012 * m as f32, i.leaf[2].of(Stuff::Card));
                }
            } else {
                c.cut(&[(-0.05, -0.14), (0.05, -0.14), (0.12, -0.36), (0.05, -0.52), (-0.06, -0.52), (-0.12, -0.34)], 0.0, i.roof2.shade(-0.1));
                c.cut(&[(-0.02, -0.50), (0.03, -0.50), (0.04, -0.64), (-0.03, -0.64)], -0.01, i.bone);
            }
        });
    }
    c.lantern(0.06, 1.82, 0.50, 0.0);
    // The roof: strips of cloth, every second one pale, with points at the front.
    let n = 9;
    for k in 0..n {
        let t = |s: f32| (k as f32 + s) / n as f32;
        let (a, b) = (lerp(-1.32, 1.32, t(0.0)), lerp(-1.32, 1.32, t(1.0)));
        let (e, f) = (lerp(-0.98, 0.98, t(0.0)), lerp(-0.98, 0.98, t(1.0)));
        let p = if k % 2 == 0 { i.cloth[0] } else { i.wall.shade(0.20).of(Stuff::Cloth) };
        c.cut(&[(a, 1.78), (b, 1.78), (f, 2.30), (e, 2.30)], 0.05, p.tilt(0.0, 0.35));
        let tip = 1.56 + c.off(0.04);
        c.cut(&[(a, 1.80), (a + 0.01, 1.68), ((a + b) * 0.5, tip), (b - 0.01, 1.68), (b, 1.80)], 0.09, p.shade(-0.10));
    }
    c.beam((-1.40, 1.80), (1.40, 1.80), 0.05, 0.12, i.beam);
    c.beam((-1.04, 2.31), (1.04, 2.31), 0.06, 0.08, i.beam);
    c.drift(&[(-1.0, 2.32), (1.0, 2.32)], 0.13, 0.11);
    c.drift(&[(-1.3, 1.83), (1.3, 1.83)], 0.10, 0.14);
    c.crate_(1.12, -0.1, 0.44, 0.40, 0.10);
    c.sack(-1.18, -0.1, 0.40, 0.46, 0.12);
    Item::new(c.d, 1.4).lamp(0.06, 1.4, 3.0, i.lamp(0.9)).sink(0.05).hop(0.6).bend(0.3)
}

/// A well under a little roof, with a bucket on a rope.
pub fn well_of(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.cut(&[(-0.60, 0.66), (0.60, 0.66), (0.48, 0.84), (-0.48, 0.84)], -0.10, i.dark);
    for s in [-1.0f32, 1.0] {
        c.beam((s * 0.52, 0.3), (s * 0.50, 1.72), 0.11, -0.04, i.beam);
        c.beam((s * 0.50, 1.32), (s * 0.20, 1.66), 0.07, -0.02, i.beam);
    }
    c.beam((-0.62, 1.30), (0.62, 1.30), 0.13, -0.01, i.plank);
    for k in 0..5 {
        let x = -0.14 + 0.07 * k as f32;
        c.cut(&[(x - 0.02, 1.23), (x + 0.03, 1.22), (x + 0.04, 1.38), (x - 0.01, 1.38)], 0.015, i.straw);
    }
    c.cut(&[(0.62, 1.27), (0.80, 1.27), (0.80, 1.08), (0.95, 1.08), (0.95, 1.14), (0.86, 1.14), (0.86, 1.33), (0.62, 1.33)], 0.02, i.iron);
    c.hung(lay(0.0, 1.24).z(0.0), 0.6, |c| {
        c.rope((0.0, 0.0), (0.0, -0.20), 0.0, 0.03, 0.0, i.straw);
        c.ring(0.0, -0.20, 0.14, 0.0, i.iron);
        c.cut(&[(-0.13, -0.24), (0.13, -0.24), (0.10, -0.50), (-0.10, -0.50)], 0.02, i.plank);
        for y in [-0.30f32, -0.44] {
            c.slab(0.0, y - 0.02, 0.25, 0.04, 0.035, i.iron);
        }
    });
    c.cut(&[(-0.66, -0.5), (0.66, -0.5), (0.62, 0.66), (-0.62, 0.66)], 0.0, i.rock.shade(-0.30));
    c.masonry([-0.3, 0.62], 4, 0.33, 0.02, i.stone, |_| -0.66, |_| 0.66);
    c.masonry([0.58, 0.76], 1, 0.36, 0.07, i.stone.shade(0.14), |_| -0.74, |_| 0.74);
    let side = |s: f32| move |y: f32| s * lerp(0.98, 0.10, ((y - 1.62) / 0.74).max(0.0).powf(0.85));
    c.cover(Cover::Scales, [1.62, 2.36], 0.22, 0.03, i.roof, side(-1.0), side(1.0));
    for s in [-1.0f32, 1.0] {
        c.limb(&[(s * 1.04, 1.52), (s * 0.55, 1.98), (-s * 0.10, 2.52)], 0.09, 0.03, if s < 0.0 { 0.13 } else { 0.145 }, i.plank);
    }
    c.drift(&[(-0.8, 1.84), (0.0, 2.40), (0.8, 1.84)], 0.12, 0.16);
    c.icicles((-0.95, 1.60), (0.95, 1.60), 0.18, 0.05);
    c.drift(&[(-0.74, 0.76), (0.74, 0.76)], 0.10, 0.11);
    if i.snow.is_none() {
        // Moss on the side that never sees the sun.
        for x in [-0.44f32, 0.10, 0.52] {
            let w = c.rng.range(0.12, 0.20);
            c.heap(&[(x - w, 0.74), (x + w, 0.75)], 0.055, 0.11, i.leaf[1]);
        }
    }
    Item::new(c.d, 0.95).sink(0.05).hop(0.6).bend(0.3)
}

/// Logs and stones around a fire at x = 0.
pub fn campfire(hues: &Hues, rng: &mut Rng) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.012, rng, i);
    let stone = |c: &mut Cutter, x: f32, w: f32, h: f32, z: f32| {
        let (a, b, t) = (c.off(0.03), c.off(0.03), c.rng.range(-0.16, 0.12));
        c.cut(&[(x - w, -0.08), (x + w, -0.08), (x + w * 0.92, h * 0.55 + a), (x + w * 0.35, h), (x - w * 0.55, h * 0.92 + b), (x - w, h * 0.45)], z, i.stone.shade(t));
        c.cut(&[(x + w * 0.10, -0.06), (x + w * 0.96, -0.06), (x + w * 0.88, h * 0.50 + a), (x + w * 0.34, h * 0.92)], z + 0.02, i.stone.shade(t - 0.20).tilt(0.4, 0.0));
    };
    for (k, x) in [-0.46f32, -0.22, 0.04, 0.28, 0.50].into_iter().enumerate() {
        stone(&mut c, x, 0.13, 0.20 + 0.03 * (k % 2) as f32, -0.26 + 0.015 * k as f32);
    }
    // Logs that lean on each other, black where they burn.
    c.cut(&[(-0.40, 0.0), (0.40, 0.0), (0.26, 0.12), (0.08, 0.08), (-0.04, 0.16), (-0.18, 0.08), (-0.32, 0.13)], -0.16, i.hot);
    for (k, (a, b)) in [((-0.62f32, 0.02f32), (0.16f32, 0.44f32)), ((0.60, 0.0), (-0.14, 0.46)), ((-0.34, -0.02), (0.10, 0.52)), ((0.30, -0.02), (-0.06, 0.50))].into_iter().enumerate() {
        let z = -0.12 + 0.05 * k as f32;
        c.beam(a, b, 0.115, z, i.beam.shade(0.10));
        let m = (lerp(a.0, b.0, 0.55), lerp(a.1, b.1, 0.55));
        c.beam(m, b, 0.12, z + 0.014, i.coal);
        let e = (lerp(a.0, b.0, 0.62), lerp(a.1, b.1, 0.62));
        c.cut(&[(e.0 - 0.03, e.1 - 0.02), (e.0 + 0.02, e.1), (lerp(e.0, b.0, 0.6), lerp(e.1, b.1, 0.6) + 0.01), (e.0, e.1 + 0.03)], z + 0.028, i.hot);
        c.log(a.0, a.1 + 0.02, 0.065, z + 0.02);
    }
    for (k, x) in [-0.60f32, -0.36, -0.10, 0.16, 0.40, 0.62].into_iter().enumerate() {
        stone(&mut c, x, 0.14, [0.20, 0.15, 0.17, 0.14, 0.18, 0.19][k], 0.16 + 0.015 * (k % 3) as f32);
    }
    // Somebody's supper.
    c.beam((0.86, -0.1), (0.42, 0.66), 0.035, 0.10, i.plank);
    c.cut(&[(0.56, 0.36), (0.66, 0.42), (0.58, 0.56), (0.46, 0.62), (0.42, 0.52)], 0.125, i.roof2.of(Stuff::Crumpled));
    Item::new(c.d, 0.85).fire(0.0, 0.12, 0.72).lamp(0.0, 0.7, 4.6, i.lamp(1.8)).sink(0.0).hop(0.0)
}

/// A tent of patched canvas, with a light inside.
pub fn tent(hues: &Hues, rng: &mut Rng) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.014, rng, i);
    let cloth = i.cloth[0];
    let top = 1.72;
    for s in [-1.0f32, 1.0] {
        c.beam((s * 0.16, top + 0.30), (-s * 0.10, top - 0.26), 0.055, -0.14, i.beam);
        c.rope((s * 0.05, top + 0.02), (s * 1.62, 0.10), 0.05, 0.025, -0.05, i.straw);
        c.beam((s * 1.58, -0.12), (s * 1.70, 0.22), 0.06, -0.03, i.beam);
    }
    // The dark inside with a lantern in it.
    c.cut(&[(-0.62, -0.05), (0.62, -0.05), (0.0, top - 0.10)], -0.12, i.dark);
    c.cut(&[(-0.34, 0.0), (0.34, 0.0), (0.16, 0.66), (0.0, 0.92), (-0.16, 0.66)], -0.10, i.glow.shade(-0.30).glow(0.35));
    c.lantern(0.02, 0.92, 0.52, -0.06);
    for (s, t) in [(-1.0f32, 0.04), (1.0, -0.18)] {
        let p = cloth.shade(t).tilt(s * 0.45, 0.25);
        c.cut(&[(0.0, top), (s * 0.30, top - 0.56), (s * 1.30, 0.06), (s * 1.22, -0.05), (s * 0.98, 0.02), (s * 0.80, -0.05), (s * 0.46, 0.0), (s * 0.40, 0.42), (s * 0.12, 1.10)], 0.0, p);
        // The flap that was tied back.
        c.cut(&[(s * 0.10, 1.16), (s * 0.40, 0.44), (s * 0.44, 0.02), (s * 0.70, 0.04), (s * 0.60, 0.44), (s * 0.46, 0.62)], 0.05, i.cloth[1].shade(0.10).tilt(-s * 0.4, 0.1));
        // Seams, and patches of everything that was left over.
        c.cut(&[(s * 0.05, top - 0.12), (s * 0.075, top - 0.10), (s * 0.94, 0.08), (s * 0.90, 0.06)], 0.018, p.shade(-0.30));
        for k in 0..2 {
            let (x, y, w, a) = (s * c.rng.range(0.55, 0.92), c.rng.range(0.22, 0.60), c.rng.range(0.09, 0.15), c.off(0.5));
            let patch = [i.plank, i.cloth[2], i.wall][(k + usize::from(s > 0.0)) % 3];
            c.on(lay(x, y).turn(a).z(0.03), |c| {
                c.cut(&[(-w, -w * 0.8), (w, -w), (w * 0.9, w * 0.9), (-w * 1.1, w * 0.8)], 0.0, patch.of(Stuff::Cloth));
                for m in [-0.7f32, 0.0, 0.7] {
                    c.slab(m * w, w * 0.72, 0.018, 0.06, 0.012, i.dark);
                }
            });
        }
    }
    let fur = teeth(&poly(&[(-0.50, -0.06), (0.62, -0.06), (0.56, 0.08), (-0.40, 0.10)]), 0.09, 0.05, 0.02, c.rng);
    c.d.lay(&fur, 0.08, i.plank.of(Stuff::Rough));
    c.shield(lay(-1.02, 0.34).size(0.62).turn(0.16).z(0.10), 0, i.cloth[2]);
    c.lance(lay(1.16, 0.0).turn(0.13).z(0.07), 1.62, false);
    Item::new(c.d, 1.7).lamp(0.0, 0.6, 2.8, i.lamp(0.9)).sink(0.0).hop(0.0)
}

/// A post with arrows, without letters.
pub fn signpost(hues: &Hues, rng: &mut Rng) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.012, rng, i);
    c.limb(&[(0.03, -0.3), (-0.02, 0.6), (0.03, 1.2), (0.0, 1.80)], 0.17, 0.13, 0.0, i.beam);
    c.cut(&[(-0.10, 1.74), (0.10, 1.74), (0.02, 1.98)], 0.02, i.iron);
    for (k, (y, s, a, mark)) in [(1.42f32, 1.0f32, 0.05f32, Mark::Sword), (1.06, -1.0, 0.07, Mark::Skull), (0.74, 1.0, -0.12, Mark::Claw)].into_iter().enumerate() {
        let long = 0.62 - 0.06 * k as f32;
        let hole: Line = mark.line().into_iter().map(|p| if mark == Mark::Sword { vec2(p.y, p.x) } else { p }).map(|p| p * 0.21 + vec2(0.20, 0.0)).collect();
        let board = i.plank.shade([0.06, -0.10, 0.0][k]).of(Stuff::Strips);
        c.on(lay(0.0, y).wide(s, 1.0).turn(a * s).z(0.035 + 0.02 * k as f32), |c| {
            let l = poly(&[(-0.24, -0.13), (-0.17, -0.02), (-0.26, 0.12), (long - 0.14, 0.14), (long + 0.08, 0.0), (long - 0.12, -0.14)]);
            c.cut(&[(0.0, -0.10), (0.40, -0.10), (0.40, 0.10), (0.0, 0.10)], 0.0, i.glow.glow(0.25));
            c.d.lay_open(&l, &[hole], 0.03, board);
            c.cut(&[(-0.10, -0.012), (-0.03, -0.03), (0.0, 0.0), (-0.03, 0.03), (-0.10, 0.012)], 0.045, i.iron);
        });
    }
    c.rope((-0.09, 0.42), (0.10, 0.46), 0.02, 0.05, 0.03, i.straw);
    c.rope((-0.09, 0.36), (0.10, 0.39), 0.02, 0.05, 0.035, i.straw);
    for (x, w, h) in [(-0.22f32, 0.15f32, 0.20f32), (0.20, 0.18, 0.16), (0.0, 0.14, 0.12)] {
        let j = c.off(0.03);
        c.cut(&[(x - w, -0.1), (x + w, -0.1), (x + w * 0.7, h * 0.7 + j), (x, h), (x - w * 0.8, h * 0.6)], 0.07, i.stone);
    }
    c.crow(-0.04, 1.93, 0.34, -1.0, 0.03, i.front);
    Item::new(c.d, 0.75).sink(0.0).hop(0.0)
}

/// A tree to be felled: the stump, 0.45 m high, and everything above the cut, whose y = 0 is the cut.
pub fn timber(hues: &Hues, rng: &mut Rng) -> [Item; 2] {
    let i = &plain(hues);
    let pale = i.straw.shade(0.10).of(Stuff::Card);
    let bark = i.beam.shade(0.08);
    let mut c = Cutter::new(0.014, rng, i);
    c.cut(&[(-0.62, -0.14), (-0.34, -0.02), (-0.10, -0.12), (0.14, -0.03), (0.36, -0.12), (0.66, -0.12), (0.40, 0.10), (0.29, 0.40), (-0.27, 0.42), (-0.33, 0.12)], 0.0, bark);
    for (x, w, t) in [(-0.17f32, 0.055f32, -0.22f32), (0.02, 0.045, -0.14), (0.18, 0.05, -0.28)] {
        c.cut(&[(x - w * 1.6, 0.0), (x + w, 0.02), (x + w * 0.5, 0.40), (x - w * 0.6, 0.40)], 0.022, bark.shade(t));
    }
    c.cut(&[(-0.28, 0.38), (0.30, 0.37), (0.24, 0.47), (0.10, 0.44), (0.02, 0.53), (-0.08, 0.45), (-0.22, 0.49)], 0.03, pale);
    c.cut(&[(-0.17, 0.405), (0.19, 0.40), (0.12, 0.435), (-0.10, 0.44)], 0.045, pale.shade(-0.22));
    for k in 0..7 {
        // Chips all around.
        let (x, s, a) = (c.off(0.72), c.rng.range(0.03, 0.06), c.off(1.5));
        c.on(lay(x, 0.03).turn(a), |c| c.cut(&[(-s, 0.0), (s * 0.6, -s * 0.4), (s, s * 0.3), (-s * 0.4, s * 0.4)], 0.05 + 0.01 * (k % 3) as f32, pale));
    }
    let stump = Item::new(c.d, 0.55).sink(0.0).hop(0.0);

    let h = 5.6;
    let mut c = Cutter::new(0.016, c.rng, i);
    c.d.sway = Some((1.0, h));
    c.cut(&[(-0.26, 0.0), (-0.10, 0.09), (0.0, 0.02), (0.12, 0.11), (0.27, 0.0), (0.24, 0.9), (0.05, h * 0.95), (-0.04, h * 0.95), (-0.23, 0.9)], 0.0, bark);
    c.cut(&[(-0.24, 0.01), (-0.10, 0.09), (0.0, 0.02), (0.12, 0.11), (0.25, 0.01), (0.20, 0.16), (-0.18, 0.15)], 0.015, pale);
    c.cut(&[(0.06, 0.14), (0.22, 0.16), (0.20, 0.9), (0.04, h * 0.7)], 0.02, bark.shade(-0.28));
    // Broken twigs below the first boughs.
    for (y, s) in [(0.62f32, 1.0f32), (0.90, -1.0)] {
        c.cut(&[(s * 0.16, y - 0.05), (s * 0.16, y + 0.05), (s * 0.52, y + 0.16)], -0.02, bark);
    }
    let n = 9;
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        let (w, y, tall) = (lerp(1.30, 0.22, t.powf(0.85)) * c.rng.range(0.92, 1.08), lerp(1.12, h - 0.62, t), lerp(0.95, 0.70, t));
        let (lean, paint) = (c.off(0.05), i.fir.shade(if k % 2 == 0 { -0.14 } else { 0.02 }));
        c.on(lay(0.0, y).turn(lean).z(0.05 + 0.045 * k as f32), |c| {
            for (m, (q, p)) in [(1.0f32, paint), (0.64, paint.shade(0.14))].into_iter().enumerate() {
                let w = w * q;
                // Boughs hang down to both sides and end in points.
                let mut l: Vec<P> = vec![(0.0, tall * q)];
                for s in [-1.0f32, 1.0] {
                    let mut side: Vec<P> = vec![(s * w * 0.30, tall * 0.42 * q), (s * w * 0.26, tall * 0.30 * q), (s * w * 0.62, tall * 0.02), (s * w * 0.56, -tall * 0.04)];
                    side.extend([(s * w, -tall * 0.36 * q + c.off(0.03)), (s * w * 0.74, -tall * 0.30 * q), (s * w * 0.66, -tall * 0.50 * q), (s * w * 0.44, -tall * 0.26 * q), (s * w * 0.32, -tall * 0.44 * q), (s * w * 0.14, -tall * 0.18 * q)]);
                    if s < 0.0 {
                        l.extend(side);
                    } else {
                        side.reverse();
                        l.extend(side);
                    }
                }
                c.cut(&l, 0.024 * m as f32, p);
            }
        });
    }
    let tree = Item::new(c.d, 1.3).sink(0.0).hop(0.0).bend(0.25);
    [stump, tree]
}

/// A grave with something personal on it, at most 1.3 m tall.
pub fn grave(hues: &Hues, rng: &mut Rng) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.012, rng, i);
    let kind = c.rng.below(3);
    let cloth = i.cloth[0];
    match kind {
        0 => {
            // A sword with a helmet on it and a scarf around it.
            c.sword(lay(-0.06, -0.12).turn(-0.06).size(1.20).z(-0.04), i.cloth[1]);
            c.helmet(lay(0.0, 0.86).size(0.38).turn(-0.12).z(0.0), 0);
            c.hung(lay(0.02, 0.84).z(0.05), 0.6, |c| {
                c.cut(&[(-0.12, 0.05), (0.10, 0.06), (0.16, -0.10), (0.30, -0.34), (0.20, -0.36), (0.18, -0.52), (0.08, -0.34), (0.02, -0.08), (-0.10, -0.04)], 0.0, cloth);
            });
        }
        1 => {
            // A stone with a sun, and a necklace over its shoulder.
            c.cut(&[(-0.36, -0.1), (0.34, -0.1), (0.40, 0.62), (0.26, 0.96), (0.02, 1.08), (-0.24, 0.98), (-0.40, 0.66)], -0.04, i.stone.shade(-0.10));
            c.cut(&[(-0.27, 0.0), (0.26, 0.0), (0.30, 0.60), (0.18, 0.86), (0.0, 0.95), (-0.18, 0.88), (-0.30, 0.62)], -0.015, i.stone.shade(0.10));
            c.d.on(lay(0.0, 0.62), |d| {
                d.lay(&star(0.20, 0.10, 8), 0.01, i.stone.shade(-0.30));
            });
            c.cut(&[(0.10, 0.90), (0.20, 0.80), (0.12, 0.60), (0.22, 0.44), (0.30, 0.50), (0.27, 0.42), (0.18, 0.32), (0.06, 0.50)], 0.0, i.stone.shade(-0.38));
            c.rope((-0.34, 0.78), (0.12, 0.98), 0.16, 0.035, 0.03, i.gold);
            c.cut(&[(-0.12, 0.66), (-0.04, 0.72), (0.02, 0.62), (-0.06, 0.52)], 0.05, i.hot.glow(0.6));
        }
        _ => {
            // Two boards, and the bow of somebody who will not need it any more.
            c.cut(&[(-0.09, -0.1), (0.09, -0.1), (0.08, 1.06), (0.0, 1.18), (-0.09, 1.06)], -0.04, i.plank);
            c.cut(&[(-0.38, 0.68), (0.38, 0.74), (0.37, 0.90), (-0.36, 0.84)], -0.01, i.plank.shade(0.12));
            for a in [(-0.09f32, 0.70f32, 0.10f32, 0.90f32), (0.09, 0.72, -0.08, 0.88)] {
                c.beam((a.0, a.1), (a.2, a.3), 0.035, 0.015, i.straw);
            }
            c.limb(&[(-0.34, 0.02), (-0.50, 0.36), (-0.42, 0.72), (-0.12, 1.04)], 0.055, 0.02, 0.03, i.beam.shade(0.15));
            c.rope((-0.34, 0.03), (-0.12, 1.03), 0.0, 0.014, 0.025, i.bone);
            c.arrow(lay(0.26, 0.02).turn(-0.24).size(0.80).z(0.03), cloth);
        }
    }
    // Earth and stones over the dead, flowers and a light that somebody has lit.
    let l: Vec<P> = vec![(-0.86, -0.1), (0.86, -0.1), (0.74, 0.05), (0.52, 0.12), (0.30, 0.21), (0.04, 0.20), (-0.22, 0.25), (-0.48, 0.14), (-0.70, 0.07)];
    c.cut(&l, 0.06, i.plank.of(Stuff::Crumpled).shade(-0.10));
    for k in 0..8 {
        let (x, w, h) = (lerp(-0.68, 0.68, k as f32 / 7.0), c.rng.range(0.08, 0.13), c.rng.range(0.09, 0.17));
        let t = c.rng.range(-0.14, 0.12);
        c.cut(&[(x - w, -0.08), (x + w, -0.08), (x + w * 0.8, h * 0.7), (x + w * 0.1, h), (x - w * 0.8, h * 0.6)], 0.09 + 0.012 * (k % 2) as f32, i.stone.shade(t));
    }
    for (k, x) in [-0.50f32, -0.40, -0.30].into_iter().enumerate() {
        let a = 0.3 - 0.3 * k as f32;
        c.on(lay(x, 0.08).turn(a).z(0.13 + 0.012 * k as f32), |c| {
            c.cut(&[(-0.010, 0.0), (0.010, 0.0), (0.008, 0.22), (-0.008, 0.22)], 0.0, i.leaf[1]);
            c.d.on(lay(0.0, 0.24), |d| {
                d.lay(&star(0.065, 0.030, 6), 0.012, i.leaf[2]);
            });
        });
    }
    c.cut(&[(0.44, 0.04), (0.56, 0.04), (0.55, 0.22), (0.45, 0.22)], 0.13, i.bone);
    c.cut(&[(0.47, 0.22), (0.53, 0.22), (0.50, 0.36)], 0.14, i.hot.glow(1.0));
    Item::new(c.d, 0.9).lamp(0.5, 0.4, 1.8, i.lamp(0.8)).sink(0.0).hop(0.0).bend(0.3)
}

/// A cage of wood and iron, 1.8 m wide and 2.3 m high; somebody stands inside: its bars lie at z = 0.5, its back at z = -0.5.
pub fn cage(hues: &Hues, rng: &mut Rng) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.012, rng, i);
    let iron = i.iron;
    // The far side, darker.
    for k in 0..5 {
        let x = lerp(-0.72, 0.72, k as f32 / 4.0);
        c.cut(&[(x - 0.022, 0.1), (x + 0.022, 0.1), (x + 0.022, 2.0), (x - 0.022, 2.0)], -0.50, iron.shade(-0.40));
    }
    for y in [0.10f32, 1.96] {
        c.beam((-0.84, y), (0.84, y), 0.13, -0.48, i.beam.shade(-0.25));
    }
    for s in [-1.0f32, 1.0] {
        c.beam((s * 0.80, 0.0), (s * 0.80, 2.05), 0.12, -0.47, i.beam.shade(-0.25));
    }
    // Floor and roof lie flat; straw covers the boards.
    let plank = i.plank.shade(-0.15).of(Stuff::Strips);
    c.d.floor(&[vec2(-0.86, 0.14), vec2(0.86, 0.14)], -0.5, 0.5, plank);
    c.d.floor(&[vec2(-0.90, 2.12), vec2(0.90, 2.12)], -0.52, 0.52, plank);
    let hay = teeth(&poly(&[(-0.74, 0.08), (0.70, 0.08), (0.56, 0.17), (-0.50, 0.18)]), 0.10, 0.07, 0.04, c.rng);
    c.d.lay(&hay, 0.36, i.straw);
    // The front: posts, bars, a door with a lock.
    for k in 0..6 {
        let x = lerp(-0.62, 0.62, k as f32 / 5.0);
        c.cut(&[(x - 0.020, 0.1), (x + 0.020, 0.1), (x + 0.020, 2.06), (x - 0.020, 2.06)], 0.48, iron);
    }
    for y in [0.92f32, 1.62] {
        c.cut(&[(-0.82, y), (0.82, y + 0.01), (0.82, y + 0.075), (-0.82, y + 0.065)], 0.505, iron.shade(0.10));
        for k in 0..6 {
            let x = lerp(-0.62, 0.62, k as f32 / 5.0);
            c.cut(&[(x - 0.035, y + 0.035), (x, y), (x + 0.035, y + 0.035), (x, y + 0.075)], 0.52, i.steel);
        }
    }
    for s in [-1.0f32, 1.0] {
        c.beam((s * 0.82, -0.05), (s * 0.82, 2.16), 0.16, 0.50, i.beam);
        for y in [0.14f32, 1.02, 1.90] {
            c.cut(&[(s * 0.73, y), (s * 0.91, y), (s * 0.91, y + 0.08), (s * 0.73, y + 0.08)], 0.525, iron.shade(0.14));
        }
        // Thorns of iron so that nobody climbs on it.
        c.cut(&[(s * 0.74, 2.20), (s * 0.90, 2.20), (s * 0.98, 2.46)], 0.49, iron);
    }
    c.beam((-0.92, 0.08), (0.92, 0.08), 0.20, 0.53, i.beam);
    c.beam((-0.94, 2.14), (0.94, 2.14), 0.18, 0.53, i.beam);
    for k in 0..5 {
        let x = lerp(-0.54, 0.54, k as f32 / 4.0);
        c.cut(&[(x - 0.05, 2.20), (x + 0.05, 2.20), (x, 2.40)], 0.51, iron);
    }
    c.cut(&[(0.24, 0.94), (0.46, 0.94), (0.48, 1.14), (0.22, 1.14)], 0.545, i.gold.shade(-0.25));
    c.cut(&[(0.335, 0.99), (0.365, 0.99), (0.375, 1.09), (0.325, 1.09)], 0.56, i.dark);
    c.ring(0.35, 1.17, 0.085, 0.535, i.steel);
    c.chain((-0.78, 2.02), (0.20, 1.12), 0.12, 0.13, 0.55);
    c.skull(lay(0.0, 2.24).size(0.26).z(0.56), false);
    Item::new(c.d, 0.98).sink(0.0).hop(0.0)
}

/// A cauldron over a fire, 1.1 m wide and 1.2 m high.
pub fn cauldron(hues: &Hues, rng: &mut Rng) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.012, rng, i);
    let brew = Paint { low: i.roof.shade(-0.10).top, ..Paint::new(i.roof.shade(0.38).top) }.of(Stuff::Tissue).glow(0.75);
    // What boils in it.
    c.cut(&[(-0.40, 0.96), (0.40, 0.96), (0.38, 1.05), (0.24, 1.02), (0.16, 1.12), (0.02, 1.05), (-0.12, 1.15), (-0.22, 1.04), (-0.36, 1.08)], -0.06, brew);
    for (x, y, r) in [(-0.20f32, 1.12f32, 0.055f32), (0.10, 1.10, 0.070), (0.27, 1.06, 0.045)] {
        c.d.on(lay(x, y), |d| {
            d.lay(&disc(r, 7), -0.03, brew.shade(0.25));
        });
    }
    c.beam((0.16, 0.92), (0.46, 1.34), 0.045, -0.04, i.plank);
    for s in [-1.0f32, 1.0] {
        c.limb(&[(s * 0.30, 0.36), (s * 0.40, 0.14), (s * 0.48, -0.06)], 0.10, 0.05, -0.02, i.iron.shade(-0.10));
    }
    c.cut(&[(-0.42, 0.98), (-0.54, 0.74), (-0.52, 0.50), (-0.34, 0.28), (0.0, 0.20), (0.34, 0.28), (0.52, 0.50), (0.54, 0.74), (0.42, 0.98)], 0.0, i.iron);
    c.cut(&[(0.06, 0.24), (0.32, 0.31), (0.48, 0.52), (0.50, 0.74), (0.40, 0.92), (0.20, 0.92), (0.26, 0.60)], 0.02, i.iron.shade(-0.30).tilt(0.45, -0.1));
    c.cut(&[(-0.52, 0.94), (0.52, 0.94), (0.48, 1.04), (-0.48, 1.04)], 0.035, i.iron.shade(0.22));
    for k in 0..5 {
        c.d.on(lay(lerp(-0.40, 0.40, k as f32 / 4.0), 0.86), |d| {
            d.lay(&disc(0.032, 5), 0.04, i.steel);
        });
    }
    c.skull(lay(-0.05, 0.62).size(0.30).z(0.045), true);
    for s in [-1.0f32, 1.0] {
        c.ring(s * 0.55, 0.80, 0.085, 0.03, i.iron.shade(0.15));
    }
    for (x, a) in [(-0.36f32, 0.24f32), (0.0, -0.06), (0.36, -0.26)] {
        c.on(lay(x, 0.04).turn(a), |c| c.beam((-0.26, 0.0), (0.26, 0.0), 0.10, 0.06, i.coal));
    }
    for (k, x) in [-0.56f32, -0.30, 0.28, 0.56].into_iter().enumerate() {
        let (w, h) = (0.13, [0.17, 0.12, 0.13, 0.18][k]);
        c.cut(&[(x - w, -0.08), (x + w, -0.08), (x + w * 0.8, h * 0.7), (x, h), (x - w * 0.8, h * 0.6)], 0.09, i.stone.shade(-0.08 * (k % 2) as f32));
    }
    Item::new(c.d, 0.65).fire(0.0, 0.05, 0.42).smoke(0.0, 1.2, 0.30).lamp(0.0, 0.9, 2.8, i.lamp(0.9)).sink(0.0).hop(0.0)
}

/// A chest, 0.9 m wide. Joint 0 is the box, joint 1 the lid; a positive turn opens it.
pub fn chest(hues: &Hues, rng: &mut Rng) -> Body {
    let i = &plain(hues);
    let mut b = Body::default();
    b.joint(None, 0.0, 0.0);
    b.joint(Some(0), -0.45, 0.45);
    // The gold lies behind the lid: one sees it only when that goes up.
    let mut c = Cutter::new(0.008, rng, i);
    c.cut(&[(-0.42, 0.10), (0.42, 0.10), (0.42, 0.52), (-0.42, 0.52)], -0.10, i.dark);
    let mut l: Vec<P> = vec![(-0.40, 0.30), (0.40, 0.30)];
    for k in 0..11 {
        let t = k as f32 / 10.0;
        l.push((lerp(0.40, -0.40, t), 0.47 + 0.13 * (t * std::f32::consts::PI).sin().max(0.0) + if k % 2 == 0 { 0.02 } else { -0.015 }));
    }
    c.cut(&l, -0.08, i.glow.glow(0.75));
    for k in 0..15 {
        let (x, r) = (c.rng.range(-0.34, 0.34), c.rng.range(0.032, 0.046));
        let y = 0.47 + 0.10 * (1.0 - (x / 0.40) * (x / 0.40)) * c.rng.unit();
        let paint = if k % 3 == 0 { i.gold.glow(0.55) } else { i.gold.shade(0.15).glow(0.30) };
        c.d.on(lay(x, y).wide(1.0, if k % 2 == 0 { 0.62 } else { 1.0 }), |d| {
            d.lay(&disc(r, 8), -0.068 + 0.0035 * k as f32, paint);
        });
    }
    // A crown and a red stone on top of it.
    c.cut(&[(0.06, 0.52), (0.28, 0.50), (0.31, 0.63), (0.25, 0.57), (0.20, 0.66), (0.155, 0.575), (0.10, 0.67), (0.085, 0.585), (0.03, 0.64)], -0.012, i.gold.glow(0.45));
    c.cut(&[(-0.22, 0.52), (-0.15, 0.49), (-0.09, 0.54), (-0.13, 0.61), (-0.20, 0.61)], -0.014, i.hot);
    b.sheet(0, -0.02, c.d);
    // The box.
    let mut c = Cutter::new(0.010, c.rng, i);
    c.cut(&[(-0.45, 0.0), (0.45, 0.0), (0.44, 0.45), (-0.44, 0.45)], 0.0, i.dark);
    c.boards([0.02, 0.45], 3, 0.012, i.plank, |_| -0.45, |_| 0.45);
    bands(&mut c, 0.0, 0.45);
    for x in [-0.36f32, 0.36] {
        c.cut(&[(x - 0.08, -0.04), (x + 0.08, -0.04), (x + 0.05, 0.06), (x - 0.05, 0.06)], 0.05, i.beam);
    }
    c.cut(&[(-0.10, 0.20), (0.10, 0.20), (0.12, 0.44), (0.0, 0.48), (-0.12, 0.44)], 0.055, i.gold.shade(-0.10));
    c.cut(&[(-0.022, 0.25), (0.022, 0.25), (0.012, 0.32), (0.030, 0.36), (0.0, 0.39), (-0.030, 0.36), (-0.012, 0.32)], 0.07, i.dark);
    b.sheet(0, 0.03, c.d);
    // The lid, seen from its hinge.
    let mut c = Cutter::new(0.010, c.rng, i);
    c.cut(&[(-0.02, 0.0), (0.92, 0.0), (0.90, 0.13), (0.78, 0.24), (0.45, 0.28), (0.12, 0.24), (0.0, 0.13)], 0.0, i.dark);
    let arch = |x: f32| 0.26 - 0.13 * ((x - 0.45) / 0.45).abs().powi(3);
    for k in 0..2 {
        let (y, p) = (0.012 + 0.125 * k as f32, i.plank.shade(0.06 - 0.10 * k as f32).of(Stuff::Strips));
        let mut l: Vec<P> = vec![(0.0, y), (0.90, y)];
        for m in 0..5 {
            let x = lerp(0.89, 0.01, m as f32 / 4.0);
            l.push((x, (y + 0.115).min(arch(x))));
        }
        c.cut(&l, 0.014 + 0.004 * k as f32, p);
    }
    c.on(lay(0.45, 0.0), |c| bands(c, 0.0, 0.25));
    c.skull(lay(0.45, 0.15).size(0.17).z(0.05), false);
    b.sheet(1, 0.045, c.d);
    b
}

/// Iron around a chest, with nails, from height `a` to `b`.
fn bands(c: &mut Cutter, a: f32, b: f32) {
    let i = c.i;
    for x in [-0.385f32, -0.20, 0.20, 0.385] {
        let w = if x.abs() > 0.3 { 0.05 } else { 0.034 };
        let top = if b < 0.3 && x.abs() > 0.3 { b - 0.07 } else { b };
        c.cut(&[(x - w, a), (x + w, a), (x + w, top), (x - w, top)], 0.035, i.iron.shade(0.10));
        for t in [0.18f32, 0.80] {
            let y = lerp(a, top, t);
            c.cut(&[(x - 0.016, y), (x, y - 0.016), (x + 0.016, y), (x, y + 0.016)], 0.047, i.steel);
        }
    }
}
