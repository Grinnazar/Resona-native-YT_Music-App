//! Houses that tell something: one that grows step by step, and a home that is there in one scene and
//! burnt down in another. Whoever has seen the first has to know the second at once, therefore both
//! are cut after the same plan.

use egui::{Vec2, vec2};

use super::arms::axe;
use super::camp::plain;
use super::parts::{Cover, Cutter, Mark, P};
use super::village::{Style, gable, roof};
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::air::Hues;
use crate::tale::saga::paper::{Lay, Paint, Stuff, disc, lay, star};
use crate::tale::saga::props::Item;

/// Half the width of the house that is being built, its wall, and its ridge.
const HOUSE: (f32, f32, f32) = (2.30, 2.20, 4.05);

/// A house of 5 x 4 m that is being built, in four steps: posts, beams, walls, finished with a roof.
pub fn house(hues: &Hues, rng: &mut Rng, step: usize) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.016, rng, i);
    let (half, wall, top) = HOUSE;
    let fresh = i.straw.shade(-0.10).of(Stuff::Bark);
    let posts = 5;
    let at = |k: usize| lerp(-half, half, k as f32 / (posts - 1) as f32);
    // Stones that carry everything.
    c.cut(&[(-half - 0.10, -0.4), (half + 0.10, -0.4), (half + 0.05, 0.14), (-half - 0.05, 0.14)], -0.02, i.rock.shade(-0.25));
    c.masonry([-0.12, 0.20], 1, 0.46, 0.02, i.stone, |_| -half - 0.14, |_| half + 0.14);
    if step >= 2 {
        c.cut(&[(-half, 0.1), (half, 0.1), (half, wall), (-half, wall)], -0.06, i.dark);
        // Holes stay where windows and the door will be.
        for (x, y) in [([-half, -1.62], [0.2, wall]), ([-1.62, -0.98], [0.2, 0.90]), ([-1.62, -0.98], [1.72, wall]), ([-0.98, 0.28], [0.2, wall]), ([0.28, 1.24], [2.06, wall]), ([1.24, half], [0.2, wall])] {
            let n = ((y[1] - y[0]) / 0.21).round().max(1.0) as usize;
            c.boards(y, n, 0.0, if step == 2 { fresh } else { i.plank.shade(0.06) }, |_| x[0], |_| x[1]);
        }
    }
    let wood = if step < 3 { fresh } else { i.beam };
    for k in 0..posts {
        let high = if step == 0 { wall * [1.0, 0.86, 1.0, 0.92, 1.0][k] } else { wall };
        let lean = if step == 0 { c.off(0.05) } else { 0.0 };
        c.beam((at(k), -0.1), (at(k) + lean, high), 0.17, 0.10, wood);
        if step == 0 {
            // A tenon at the top, and struts that hold the post until the beams come.
            c.slab(at(k) + lean, high, 0.08, 0.12, 0.09, wood.shade(0.12));
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            c.beam((at(k) + s * 0.62, -0.1), (at(k), high * 0.62), 0.07, 0.07, i.plank);
        }
    }
    if step >= 1 {
        c.beam((-half - 0.12, wall), (half + 0.12, wall), 0.18, 0.14, wood);
        c.beam((-half - 0.05, 0.24), (half + 0.05, 0.24), 0.15, 0.13, wood);
        for (k, s) in [(0usize, 1.0f32), (1, -1.0), (3, 1.0), (4, -1.0)] {
            c.beam((at(k), wall - 0.62), (at(k) + s * 0.58, wall - 0.04), 0.10, 0.08, wood);
        }
    }
    if step == 1 || step == 2 {
        // Rafters: the ribs of a roof.
        c.beam((-1.72, top), (1.72, top), 0.14, 0.02, wood);
        let n = 9;
        for k in 0..n {
            let t = k as f32 / (n - 1) as f32;
            let (a, b) = (lerp(-half - 0.34, half + 0.34, t), lerp(-1.70, 1.70, t));
            // The last ones are not there yet.
            if step == 1 && (k == 6 || k == 7) {
                continue;
            }
            c.beam((a, wall - 0.12), (b, top + 0.10), 0.105, 0.17 + 0.006 * (k % 2) as f32, wood.shade(0.05));
        }
        for t in [0.34f32, 0.68] {
            let e = lerp(half + 0.25, 1.72, t);
            c.beam((-e, lerp(wall, top, t)), (e, lerp(wall, top, t)), 0.07, 0.20, i.plank);
        }
    }
    if step < 3 {
        worksite(&mut c, step);
        return Item::new(c.d, 2.6).sink(0.0).hop(0.0);
    }
    c.window(-1.30, 0.94, 0.56, 0.70, 0.03, 2);
    c.door(0.76, 0.06, 0.92, 1.96, 0.05, true);
    c.chimney(-0.95, [2.6, 4.55], 0.50, -0.14);
    roof(&mut c, Cover::Scales, 0.32, [-half - 0.40, half + 0.40], [-1.75, 1.75], [wall - 0.10, top], 0.18);
    gable(&mut c, Style::Timber, 0.76, wall + 0.06, 0.74, 0.40, 1.30, 0.38);
    c.lantern(1.44, 1.86, 0.52, 0.20);
    // A tree on the ridge says that a house is finished.
    c.spruce(-0.10, top + 0.30, 0.95, 5, 0.46);
    c.hung(lay(-0.10, top + 0.52).z(0.64), 0.6, |c| {
        c.cut(&[(-0.05, 0.0), (0.04, 0.0), (0.12, -0.34), (0.05, -0.30), (0.0, -0.44), (-0.08, -0.28), (-0.15, -0.36)], 0.0, i.cloth[2]);
    });
    c.stack(-2.22, -0.05, 4, 3, 0.12, 0.20);
    c.barrel(1.98, -0.05, 0.50, 0.72, 0.20);
    Item::new(c.d, 2.75).smoke(-0.95, 4.95, 0.6).lamp(0.9, 1.5, 3.6, i.lamp(1.1)).sink(0.0).hop(0.0).bend(0.3)
}

/// What lies around where carpenters work.
fn worksite(c: &mut Cutter, step: usize) {
    let i = c.i;
    let fresh = i.straw.shade(-0.06).of(Stuff::Strips);
    // A heap of planks that grows smaller, a trestle with a saw.
    for k in 0..[5, 4, 2][step] {
        let (a, j) = (c.off(0.03), c.off(0.08));
        c.beam((-1.62 + j, 0.05 + 0.10 * k as f32 - a), (0.02 + j, 0.05 + 0.10 * k as f32 + a), 0.09, 0.26 + 0.012 * k as f32, fresh);
    }
    for x in [1.02f32, 1.72] {
        for s in [-1.0f32, 1.0] {
            c.beam((x + s * 0.22, -0.1), (x - s * 0.05, 0.58), 0.07, 0.26 + 0.01 * s, i.plank);
        }
    }
    c.beam((0.72, 0.60), (2.10, 0.66), 0.15, 0.30, fresh);
    axe(c, lay(0.40, 0.0).turn(-0.20).size(0.80).z(0.30));
    if step >= 1 {
        // The ladder.
        let (a, b): (P, P) = ((-2.30, -0.1), (-1.72, 3.15));
        for s in [0.0f32, 0.36] {
            c.beam((a.0 + s, a.1), (b.0 + s, b.1), 0.075, 0.34, i.plank);
        }
        for k in 0..9 {
            let t = (k as f32 + 0.6) / 9.4;
            let (x, y) = (lerp(a.0, b.0, t), lerp(a.1, b.1, t));
            c.beam((x - 0.03, y), (x + 0.40, y + 0.02), 0.055, 0.36, i.plank.shade(0.10));
        }
        c.hung(lay(0.22, 4.0).z(0.36), 2.4, |c| {
            c.rope((0.0, 0.0), (0.0, -1.9), 0.0, 0.035, 0.0, i.straw);
            c.limb(&[(0.0, -1.88), (0.02, -2.04), (0.12, -2.08), (0.16, -1.96)], 0.05, 0.02, 0.01, i.iron);
        });
    } else {
        // Strings between pegs show where the walls will be.
        for x in [-2.62f32, 2.62] {
            c.beam((x, -0.2), (x, 0.50), 0.07, 0.22, i.plank);
        }
        c.rope((-2.62, 0.42), (2.62, 0.42), 0.05, 0.028, 0.24, i.bone);
    }
}

/// The plan of the home: where walls end, where the door, the big gable and the chimney are.
mod plan {
    pub const LEFT: f32 = -2.30;
    pub const RIGHT: f32 = 2.22;
    pub const WALL: f32 = 2.28;
    pub const TOP: f32 = 4.35;
    pub const DOOR: f32 = 0.80;
    pub const GABLE: f32 = -1.16;
    /// Half its width.
    pub const WIDE: f32 = 1.16;
    pub const PEAK: f32 = 2.35;
    pub const PIPE: f32 = 1.62;
}

/// A home before and after the fire, both 5 m wide with the door at x = 0.8.
pub fn home(hues: &Hues, rng: &mut Rng, burnt: bool) -> Item {
    let i = &plain(hues);
    let mut c = Cutter::new(0.016, rng, i);
    if burnt { ruin(&mut c) } else { whole(&mut c) }
    let half = 2.65;
    if burnt {
        return Item::new(c.d, half)
            .fire(-1.55, 0.18, 0.72)
            .fire(1.90, 0.14, 0.52)
            .fire(-0.20, 0.14, 0.40)
            .fire(plan::GABLE + 0.50, plan::WALL + 0.32, 0.46)
            .smoke(plan::GABLE, 3.6, 0.95)
            .smoke(1.30, 2.2, 0.75)
            .lamp(-0.9, 0.8, 5.4, i.lamp(1.8))
            .sink(0.0)
            .hop(0.0)
            .bend(0.4);
    }
    Item::new(c.d, half).smoke(plan::PIPE, plan::TOP + 1.12, 0.62).lamp(plan::DOOR + 0.62, 1.7, 4.2, i.lamp(1.4)).sink(0.0).hop(0.0).bend(0.35)
}

/// A small wooden sword and a shield with a sun: somebody was still a child here.
fn toys(c: &mut Cutter, at: Lay) {
    let i = c.i;
    c.on(at, |c| {
        c.cut(&[(0.24, 0.0), (0.31, 0.02), (0.10, 0.60), (0.03, 0.56)], 0.0, i.straw.of(Stuff::Bark));
        c.cut(&[(0.02, 0.40), (0.22, 0.48), (0.20, 0.54), (0.0, 0.46)], 0.012, i.plank);
        c.d.on(lay(-0.02, 0.21), |d| {
            d.lay(&disc(0.21, 9), 0.03, i.plank);
            d.lay(&disc(0.165, 9), 0.045, i.cloth[2].of(Stuff::Card));
            d.lay(&star(0.12, 0.06, 7), 0.06, i.bone);
        });
    });
}

fn whole(c: &mut Cutter) {
    use plan::*;
    let i = c.i;
    c.chimney(PIPE, [2.9, TOP + 0.62], 0.56, -0.14);
    // The ground floor: stones, beams, plaster.
    c.cut(&[(LEFT, -0.3), (RIGHT, -0.3), (RIGHT, WALL), (LEFT, WALL)], 0.0, i.wall);
    c.masonry([-0.12, 0.52], 2, 0.42, 0.02, i.stone, |_| LEFT - 0.05, |_| RIGHT + 0.05);
    c.timbers([LEFT, RIGHT], [0.52, WALL - 0.02], 6, 0b111011, 0.03, 0.12);
    c.window(-1.92, 0.98, 0.42, 0.66, 0.07, 0);
    c.window(-1.12, 0.98, 0.42, 0.66, 0.07, 0);
    c.window(1.82, 0.98, 0.44, 0.66, 0.07, 0);
    c.door(DOOR, 0.0, 0.94, 2.06, 0.08, true);
    // A wreath for the visitor.
    let l = star(0.19, 0.13, 11);
    let hole = disc(0.075, 7);
    c.d.on(lay(DOOR, 1.42), |d| {
        d.lay_open(&l, &[hole], 0.16, i.leaf[0]);
        for k in 0..5 {
            let a = Vec2::angled(k as f32 * 1.256) * 0.125;
            d.on(Lay { at: a, ..Lay::default() }, |d| {
                d.lay(&disc(0.030, 5), 0.18, i.leaf[2]);
            });
        }
    });
    roof(c, Cover::Scales, 0.32, [LEFT + 0.1, RIGHT + 0.42], [-1.40, RIGHT - 0.42], [WALL - 0.10, TOP], 0.17);
    // An eye in the roof.
    c.cut(&[(1.10, 2.86), (1.84, 2.86), (1.84, 3.16), (1.47, 3.72), (1.10, 3.16)], 0.36, i.wall);
    c.window(1.47, 2.98, 0.32, 0.24, 0.38, 1);
    c.verge(1.47, 3.10, 0.40, 0.62, 0.45);
    // The upper floor pushes out over the road and carries the big gable.
    let (a, b) = (GABLE - WIDE, GABLE + WIDE);
    let (lo, up) = (WALL - 0.02, WALL + 0.86);
    c.cut(&[(a, lo), (b, lo), (b, up), (a, up)], 0.30, i.wall.shade(0.05));
    for k in 0..7 {
        let x = lerp(a + 0.08, b - 0.08, k as f32 / 6.0);
        c.cut(&[(x - 0.06, lo - 0.22), (x + 0.06, lo - 0.22), (x + 0.075, lo - 0.02), (x - 0.075, lo - 0.02)], 0.27, i.beam.shade(0.10));
    }
    c.timbers([a, b], [lo + 0.05, up], 4, 0b0110, 0.33, 0.12);
    c.window(GABLE, lo + 0.26, 0.74, 0.46, 0.37, 2);
    gable(c, Style::Timber, GABLE, up, WIDE, 0.0, PEAK - 0.62, 0.34);
    c.skull(lay(GABLE, up + PEAK - 1.06).size(0.30).z(0.56), false);
    c.antlers(lay(GABLE, up + PEAK - 0.94).size(0.56).z(0.54), 4);
    // Ivy climbs up the corner: every leaf is a small point.
    let mut l: Vec<P> = vec![];
    for k in 0..13 {
        let y = lerp(0.1, 2.20, k as f32 / 12.0);
        l.push((LEFT + 0.14 + 0.12 * (y * 3.1).sin(), y));
    }
    c.limb(&l, 0.05, 0.02, 0.09, i.beam);
    for (k, p) in l.iter().enumerate() {
        for s in [-1.0f32, 1.0] {
            let (r, t) = (c.rng.range(0.11, 0.19) * (1.0 - 0.03 * k as f32), c.off(0.4));
            c.on(lay(p.0 + s * 0.09, p.1 + 0.03).turn(t + s * -1.1), |c| {
                c.cut(&[(0.0, -r), (r * 0.42, -r * 0.35), (r, -r * 0.30), (r * 0.52, r * 0.30), (0.0, r), (-r * 0.52, r * 0.30), (-r, -r * 0.30), (-r * 0.42, -r * 0.35)], 0.10 + 0.012 * (k % 3) as f32, i.leaf[(k + usize::from(s > 0.0)) % 2]);
            });
        }
    }
    // A porch over the door, a bench, a lantern, wood for the winter.
    for s in [-1.0f32, 1.0] {
        c.beam((DOOR + s * 0.80, -0.1), (DOOR + s * 0.76, 2.26), 0.12, 0.34, i.beam);
        c.beam((DOOR + s * 0.76, 1.80), (DOOR + s * 0.42, 2.20), 0.08, 0.35, i.beam);
    }
    c.cut(&[(DOOR - 0.74, 2.24), (DOOR + 0.74, 2.24), (DOOR, 3.02)], 0.38, i.wall.shade(-0.06));
    c.beam((DOOR - 0.86, 2.24), (DOOR + 0.86, 2.24), 0.13, 0.42, i.beam);
    c.beam((DOOR, 2.28), (DOOR, 2.90), 0.09, 0.41, i.beam);
    c.verge(DOOR, 2.26, 0.74, 0.86, 0.45);
    c.lantern(DOOR - 0.46, 2.16, 0.62, 0.46);
    for x in [-0.42f32, -1.52] {
        c.cut(&[(x - 0.05, -0.1), (x + 0.05, -0.1), (x + 0.07, 0.40), (x - 0.07, 0.40)], 0.30, i.beam);
    }
    c.beam((-1.76, 0.44), (-0.20, 0.44), 0.10, 0.36, i.plank.shade(0.12));
    c.sack(-1.42, 0.48, 0.26, 0.28, 0.35);
    c.cut(&[(-0.68, 0.49), (-0.42, 0.49), (-0.38, 0.60), (-0.46, 0.68), (-0.64, 0.68), (-0.72, 0.60)], 0.34, i.roof2);
    for (k, a) in [-0.5f32, 0.0, 0.5].into_iter().enumerate() {
        c.on(lay(-0.55, 0.66).turn(a), |c| {
            c.cut(&[(-0.012, 0.0), (0.012, 0.0), (0.010, 0.24), (-0.010, 0.24)], 0.33, i.leaf[1]);
            c.d.on(lay(0.0, 0.27), |d| {
                d.lay(&star(0.075, 0.035, 6), 0.35 + 0.01 * k as f32, i.leaf[2]);
            });
        });
    }
    c.stack(2.10, -0.08, 4, 4, 0.125, 0.20);
    c.barrel(-2.42, -0.05, 0.48, 0.74, 0.22);
    toys(c, lay(1.72, -0.02).z(0.44));
    // Washing on a line, and a sign of the trade.
    c.sign(LEFT + 0.12, 2.62, -0.62, 0.42, Mark::Sun);
}

/// A beam that is only coal now, with a long crack in it that still glows.
pub fn singe(c: &mut Cutter, a: P, b: P, w: f32, z: f32) {
    let i = c.i;
    let coal = Paint { edge: i.hot.low, ..i.coal.shade(0.08) };
    c.beam(a, b, w, z, coal);
    let (p, d) = (vec2(a.0, a.1), vec2(b.0 - a.0, b.1 - a.1));
    let side = vec2(-d.y, d.x) * (w * 0.5 / d.length().max(1e-3));
    let n = (d.length() / 0.20).clamp(3.0, 9.0) as usize;
    let (from, to) = (c.rng.range(0.04, 0.40), c.rng.range(0.55, 0.96));
    let (mut up, mut low) = (Vec::new(), Vec::new());
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let m = p + d * lerp(from, to, t) + side * (0.42 * c.rng.signed());
        let open = side * (0.06 + 0.30 * (1.0 - (2.0 * t - 1.0).abs()) * c.rng.unit());
        up.push(m + open);
        low.push(m - open);
    }
    low.reverse();
    up.extend(low);
    c.d.lay(&up, z + 0.018, i.hot);
}

fn ruin(c: &mut Cutter) {
    use plan::*;
    let i = c.i;
    let soot = Paint { edge: i.hot.low, ..Paint::fade(i.coal.shade(0.14).top, i.coal.top) };
    // Stone does not burn: the chimney stands as it always stood.
    c.chimney(PIPE, [0.2, TOP + 0.62], 0.56, -0.14);
    c.cut(&[(PIPE - 0.46, -0.2), (PIPE + 0.46, -0.2), (PIPE + 0.42, 1.05), (PIPE + 0.28, 1.45), (PIPE - 0.28, 1.45), (PIPE - 0.42, 1.05)], -0.08, i.rock.shade(-0.30));
    c.masonry([-0.1, 1.40], 6, 0.32, -0.06, i.stone.shade(-0.18), |_| PIPE - 0.46, |_| PIPE + 0.46);
    c.cut(&[(PIPE - 0.24, 0.1), (PIPE + 0.24, 0.1), (PIPE + 0.22, 0.66), (PIPE, 0.84), (PIPE - 0.22, 0.66)], -0.02, i.dark);
    c.cut(&[(PIPE - 0.20, 0.1), (PIPE + 0.20, 0.1), (PIPE + 0.06, 0.26), (PIPE - 0.04, 0.20), (PIPE - 0.12, 0.32)], 0.0, i.hot);
    // What is left of the wall: high on the left, only stumps on the right.
    let edge: [P; 17] = [
        (LEFT, 2.42), (-2.12, 2.18), (-1.96, 2.30), (-1.70, 1.92), (-1.44, 2.12), (-1.30, 1.70), (-0.98, 1.86), (-0.76, 1.30), (-0.52, 1.44), (-0.30, 0.92), (-0.06, 1.10), (0.18, 0.72), (1.36, 0.60), (1.50, 0.92),
        (1.74, 0.55), (1.98, 0.98), (RIGHT, 0.66),
    ];
    let mut l: Vec<P> = vec![(RIGHT, -0.3), (LEFT, -0.3)];
    l.extend(edge);
    c.cut(&l, 0.0, soot.edge(i.hot.top));
    // Plaster that is still there, with black over it.
    c.cut(&[(LEFT + 0.05, 0.4), (-0.42, 0.4), (-0.56, 0.86), (-0.86, 1.02), (-1.06, 1.34), (-1.42, 1.28), (-1.62, 1.66), (-2.02, 1.80), (LEFT + 0.05, 1.72)], 0.02, i.wall.shade(-0.42));
    c.masonry([-0.12, 0.52], 2, 0.42, 0.035, i.stone.shade(-0.22), |_| LEFT - 0.05, |_| RIGHT + 0.05);
    for x in [-1.92f32, -1.12] {
        // Windows without glass: one looks at the fire behind them.
        c.cut(&[(x - 0.30, 0.90), (x + 0.30, 0.88), (x + 0.28, 1.72), (x - 0.29, 1.70)], 0.045, i.coal);
        c.cut(&[(x - 0.21, 0.98), (x + 0.21, 0.98), (x + 0.20, 1.62), (x - 0.21, 1.60)], 0.06, i.hot.shade(-0.38).glow(0.45));
        singe(c, (x - 0.02, 0.96), (x + 0.03, 1.40), 0.05, 0.075);
        singe(c, (x - 0.24, 1.30), (x + 0.05, 1.24), 0.05, 0.085);
        singe(c, (x - 0.38, 0.90), (x + 0.36, 0.86), 0.09, 0.11);
    }
    // The posts of the ground floor, each burnt to another height.
    for (x, h, t) in [(LEFT, 2.62f32, 0.0f32), (-1.54, 2.46, 0.03), (-0.78, 2.30, -0.05), (-0.02, 1.62, 0.06), (1.48, 1.30, -0.04), (RIGHT, 1.86, 0.10)] {
        singe(c, (x, -0.1), (x + t, h), 0.14, 0.08);
        c.cut(&[(x + t - 0.075, h - 0.06), (x + t + 0.075, h - 0.06), (x + t + 0.05, h + 0.16), (x + t, h + 0.02), (x + t - 0.03, h + 0.22)], 0.09, i.coal);
    }
    // The door hangs in its frame, and the frame still stands.
    c.cut(&[(DOOR - 0.60, 0.0), (DOOR - 0.47, 0.0), (DOOR - 0.47, 1.62), (DOOR, 2.02), (DOOR + 0.47, 1.62), (DOOR + 0.47, 0.0), (DOOR + 0.60, 0.0), (DOOR + 0.60, 1.66), (DOOR, 2.24), (DOOR - 0.60, 1.66)], 0.12, i.coal.shade(0.12));
    c.on(lay(DOOR - 0.45, 0.02).turn(-0.13).z(0.09), |c| {
        c.planks([0.0, 0.90], 4, 0.0, i.plank.shade(-0.55), 0.0, |x| if x > 0.6 { 0.50 } else { 0.0 }, |x| 1.62 + 0.34 * (1.0 - (x - 0.45).abs() / 0.45) - if x < 0.24 { 0.5 } else { 0.0 });
        c.cut(&[(0.02, 0.44), (0.74, 0.43), (0.84, 0.47), (0.74, 0.52), (0.02, 0.51)], 0.03, i.iron);
        c.cut(&[(0.30, 1.32), (0.74, 1.31), (0.84, 1.35), (0.74, 1.40), (0.30, 1.39)], 0.03, i.iron);
    });
    // The upper floor sank on one side; the big gable is only bones now.
    let (a, b) = (GABLE - WIDE, GABLE + WIDE);
    let (lo, up) = (WALL - 0.02, WALL + 0.86);
    // Of its front only a piece is left, with the hole where the window was.
    let front = [
        (a + 0.04, lo), (GABLE + 0.58, lo - 0.22), (GABLE + 0.70, lo + 0.34), (GABLE + 0.46, lo + 0.26), (GABLE + 0.52, up + 0.06), (GABLE + 0.26, up - 0.04), (GABLE + 0.30, up + 0.50), (GABLE + 0.08, up + 0.36),
        (GABLE - 0.02, up + 0.96), (GABLE - 0.22, up + 0.66), (GABLE - 0.40, up + 0.74), (a + 0.40, up + 0.28), (a + 0.04, up + 0.02),
    ];
    c.cut(&front, 0.26, soot.edge(i.hot.top));
    c.cut(&[(a + 0.10, lo + 0.06), (GABLE - 0.40, lo + 0.02), (GABLE - 0.52, lo + 0.40), (GABLE - 0.44, up - 0.02), (GABLE - 0.70, up + 0.12), (a + 0.12, up - 0.06)], 0.275, i.wall.shade(-0.44));
    c.cut(&[(GABLE - 0.38, lo + 0.16), (GABLE + 0.30, lo + 0.10), (GABLE + 0.26, up - 0.12), (GABLE - 0.06, up + 0.04), (GABLE - 0.36, up - 0.08)], 0.285, i.coal);
    c.cut(&[(GABLE - 0.29, lo + 0.24), (GABLE + 0.21, lo + 0.19), (GABLE + 0.18, up - 0.18), (GABLE - 0.05, up - 0.05), (GABLE - 0.27, up - 0.16)], 0.297, i.hot.shade(-0.30).glow(0.55));
    singe(c, (GABLE - 0.05, lo + 0.18), (GABLE - 0.02, up - 0.06), 0.06, 0.312);
    singe(c, (a - 0.05, lo + 0.06), (b + 0.12, lo - 0.34), 0.17, 0.33);
    singe(c, (a + 0.02, lo), (a + 0.05, up + 0.05), 0.14, 0.32);
    singe(c, (b - 0.06, lo - 0.30), (b - 0.16, up - 0.42), 0.13, 0.32);
    singe(c, (a, up), (b - 0.62, up - 0.10), 0.13, 0.35);
    let peak = up + PEAK - 0.62;
    singe(c, (a - 0.34, up - 0.42), (GABLE + 0.16, peak + 0.42), 0.17, 0.42);
    singe(c, (b + 0.10, up - 0.10), (GABLE + 0.42, peak - 0.72), 0.17, 0.40);
    c.cut(&[(GABLE + 0.30, peak - 0.78), (GABLE + 0.52, peak - 0.66), (GABLE + 0.34, peak - 0.36), (GABLE + 0.33, peak - 0.60), (GABLE + 0.20, peak - 0.52)], 0.40, i.coal);
    singe(c, (GABLE - 0.56, up + 0.62), (GABLE + 0.60, up + 0.55), 0.11, 0.37);
    singe(c, (GABLE - 0.02, up), (GABLE + 0.02, up + 0.66), 0.10, 0.36);
    // Scraps of the roof hang on the rafters, with the colour it once had.
    for (x, y, s) in [(GABLE - 0.78f32, up + 0.02f32, 0.0f32), (GABLE - 0.42, up + 0.66, 0.1)] {
        let mut l: Vec<P> = vec![(x - 0.42, y - 0.34 + s), (x - 0.10, y - 0.30)];
        l.extend([(x + 0.02, y - 0.44), (x + 0.12, y - 0.22), (x + 0.24, y - 0.30), (x + 0.30, y + 0.10), (x + 0.10, y + 0.44), (x - 0.06, y + 0.20)]);
        c.cut(&l, 0.33, i.roof.shade(-0.48));
    }
    // Rafters of the long roof: some fell, some still lean on the chimney.
    for (p, q, w) in [((-0.10f32, 2.2f32), (0.92f32, 3.74f32), 0.12), ((0.44, 2.10), (1.42, 3.86), 0.12), ((2.56, 1.70), (1.66, 3.30), 0.13), ((2.60, 0.10), (1.14, 2.30), 0.12)] {
        singe(c, p, q, w, 0.20);
    }
    singe(c, (-0.36, 2.02), (1.96, 2.66), 0.13, 0.24);
    let l = [(0.92, 2.26), (1.62, 2.44), (1.70, 2.22), (1.52, 2.10), (1.44, 2.24), (1.30, 1.98), (1.14, 2.14), (1.02, 2.02)];
    c.cut(&l, 0.25, i.roof.shade(-0.42));
    // Everything else lies in the ash.
    let ash = Paint::fade(i.stone.shade(-0.10).top, i.coal.shade(0.10).top).of(Stuff::Rough);
    for (x, w, h, z) in [(-1.40f32, 1.20f32, 0.36f32, 0.34f32), (0.10, 0.95, 0.24, 0.38), (1.90, 0.80, 0.34, 0.36)] {
        let mut l: Vec<P> = vec![(x - w, -0.2), (x + w, -0.2)];
        for k in 0..9 {
            let t = k as f32 / 8.0;
            l.push((lerp(x + w, x - w, t), h * (t * std::f32::consts::PI).sin().max(0.0) * c.rng.range(0.7, 1.2) + if k % 2 == 0 { 0.03 } else { 0.0 }));
        }
        let k = c.off(0.08);
        c.cut(&l, z, ash.shade(k));
    }
    for (p, q) in [((-2.52f32, 0.02f32), (-1.30f32, 0.52f32)), ((-1.10, 0.05), (-0.20, 0.36)), ((0.98, 0.04), (2.30, 0.30)), ((1.60, 0.56), (2.62, 0.02))] {
        singe(c, p, q, 0.13, 0.42);
    }
    for k in 0..16 {
        let (x, y, s) = (c.rng.range(-2.4, 2.4), c.rng.range(0.0, 0.22), c.rng.range(0.018, 0.042));
        c.cut(&[(x - s, y), (x + s * 0.4, y - s * 0.4), (x + s, y + s * 0.5), (x - s * 0.2, y + s)], 0.45 + 0.004 * (k % 5) as f32, i.hot);
    }
    // The skull of the gable lies where the bench was. The toys nobody took along.
    c.skull(lay(-0.62, 0.22).size(0.30).turn(0.5).z(0.46), false);
    toys(c, lay(1.72, 0.10).turn(-0.12).z(0.47));
}
