//! A poor village in the mountains: crooked houses under heavy roofs, a church like a stack of tents, a
//! mill, a tower somebody still watches from. The story starts here.

use std::sync::Arc;

use egui::{Vec2, vec2};

use super::arms::axe;
use super::camp::{stall_of, well_of};
use super::parts::{Cover, Cutter, Inks, Mark, P, bent};
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Desk, Lay, Model, Paint, Stuff, disc, lay, shade, teeth};
use crate::tale::saga::props::{Item, Kit};

/// What a village is built of. A whole village agrees on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Timber,
    Stone,
    /// Wooden huts on posts, because of the snow and the floods.
    Stilts,
}

pub fn kit(i: &Inks, rng: &mut Rng) -> Kit {
    let style = [Style::Timber, Style::Stone, Style::Stilts][rng.below(3)];
    Kit {
        near: [
            cottage(rng, i, style).often(1.2),
            cottage(rng, i, style).often(1.2),
            tall(rng, i, style, 2).often(1.2),
            tall(rng, i, style, 3).often(0.9),
            corner(rng, i, style).often(1.4),
            church(rng, i).often(0.7).gap(2.2),
            mill(rng, i, style).often(0.9).gap(2.4),
            watchtower(rng, i).often(0.7).gap(1.6),
            village_tree(rng, i).often(0.9),
            stall_of(rng, i).often(0.6),
            well_of(rng, i).often(0.5).gap(1.6),
        ]
        .map(Arc::new)
        .into(),
        side: [wood_pile(rng, i), goods(rng, i), hand_cart(rng, i).often(0.7), old_fence(rng, i).often(1.4), old_fence(rng, i).often(1.2)].map(|p| Arc::new(p.gap(2.4))).into(),
        hill: [hamlet(rng, i, 3).often(1.2), hamlet(rng, i, 2), far_church(rng, i).often(0.4), palisade(rng, i).often(0.6), firs(rng, i).often(1.6)].map(Arc::new).into(),
        front: [front_fence(rng, i), front_goods(rng, i)].map(Arc::new).into(),
        above: vec![Arc::new(charms(rng, i))],
        ..Kit::default()
    }
}

/// Lets a finished house lean over and its ridge sink in, as if it was very old.
pub fn settle(d: Desk, rng: &mut Rng, half: f32, h: f32, lean: f32, sag: f32) -> Desk {
    let wave = rng.range(0.0, 6.0);
    let edge = d.edge;
    let m = bent(d, (0.0, 0.0), |p| {
        let k = (p.y / h).max(0.0);
        let mid = (1.0 - (p.x / half) * (p.x / half)).max(0.0);
        p + vec2(lean * k * k + 0.05 * k.min(1.0) * ((p.y * 1.3 + wave).sin()), -sag * k * k * mid)
    });
    let mut out = Desk::new(edge);
    out.glue(&m, Lay::default());
    out
}

/// One floor: its wall, windows and maybe a door in the field `door`.
#[allow(clippy::too_many_arguments)]
fn floor(c: &mut Cutter, style: Style, ground: bool, x: [f32; 2], y: [f32; 2], z: f32, bays: usize, door: Option<usize>) {
    let i = c.i;
    let h = y[1] - y[0];
    let stone = ground && style == Style::Stone;
    let foot = if ground && style != Style::Stilts { -0.7 } else { y[0] };
    let base = if stone { i.rock.shade(-0.18) } else if style == Style::Stilts { i.dark } else { i.wall };
    c.cut(&[(x[0], foot), (x[1], foot), (x[1], y[1]), (x[0], y[1])], z, base);
    let mut open = 0u32;
    for k in 0..bays {
        if door == Some(k) || c.rng.chance(0.80) {
            open |= 1 << k;
        }
    }
    if stone {
        c.masonry([-0.2, y[1]], if x[1] - x[0] > 3.0 { 5 } else { 6 }, if x[1] - x[0] > 3.0 { 0.60 } else { 0.46 }, z + 0.015, i.stone, |_| x[0] - 0.03, |_| x[1] + 0.03);
    } else if style == Style::Stilts {
        c.boards([y[0], y[1]], (h / 0.23) as usize, z + 0.01, i.plank, |_| x[0] - 0.05, |_| x[1] + 0.05);
        for e in x {
            c.beam((e, y[0] - 0.05), (e, y[1]), 0.15, z + 0.085, i.beam);
        }
    } else {
        if ground {
            c.masonry([-0.3, 0.42], 2, if x[1] - x[0] > 3.0 { 0.55 } else { 0.40 }, z + 0.02, i.stone, |_| x[0] - 0.05, |_| x[1] + 0.05);
        }
        c.timbers(x, [if ground { 0.42 } else { y[0] + 0.05 }, y[1] - 0.04], bays, open, z + 0.03, 0.12);
    }
    let bay = (x[1] - x[0]) / bays as f32;
    let kind = c.rng.below(3);
    for k in 0..bays {
        let at = x[0] + bay * (k as f32 + 0.5);
        if door == Some(k) {
            c.door(at, y[0], (bay * 0.78).min(0.98), (h * 0.90).min(2.02), z + 0.075, style != Style::Stilts);
        } else if open >> k & 1 == 1 {
            let w = (bay * 0.46).min(0.62);
            let foot = y[0] + h * if ground { 0.44 } else { 0.30 };
            c.window(at, foot, w, h * 0.34, z + 0.075, if bay < 0.95 && kind == 2 { 0 } else { kind });
            if c.rng.chance(0.16) {
                // Whoever lived here has gone; somebody has nailed boards over it.
                for (m, t) in [0.02f32, 0.20].into_iter().enumerate() {
                    let j = c.off(0.10);
                    c.beam((at - w * 0.78, foot + t * h + j), (at + w * 0.80, foot + t * h - j), 0.12, z + 0.175 + 0.014 * m as f32, i.plank);
                }
            }
        }
    }
    if ground && style != Style::Stilts && c.rng.chance(0.55) {
        // A wall that would not stand without help.
        let s = if c.rng.chance(0.5) { 0 } else { 1 };
        let (e, out) = (x[s], if s == 0 { -1.0 } else { 1.0 });
        c.beam((e + out * 0.62, -0.3), (e - out * 0.02, y[1] - 0.30), 0.13, z + 0.12, i.beam);
        c.beam((e + out * 0.36, -0.3), (e, y[0] + h * 0.42), 0.11, z + 0.105, i.beam.shade(-0.10));
    }
}

/// A roof whose long side looks to the road: shingles, boards at both ends, a ridge that ends in horns.
pub fn roof(c: &mut Cutter, cover: Cover, size: f32, low: [f32; 2], high: [f32; 2], y: [f32; 2], z: f32) {
    let i = c.i;
    // Its foot swings out, so that the rain drips far away from the wall.
    let part = move |h: f32| {
        let t = (h - y[0]) / (y[1] - y[0]);
        if t > 0.0 { t.powf(0.78) } else { t }
    };
    let left = move |h: f32| lerp(low[0], high[0], part(h));
    let right = move |h: f32| lerp(low[1], high[1], part(h));
    c.cut(&[(low[0] + 0.05, y[0] - 0.10), (low[1] - 0.05, y[0] - 0.10), (low[1] - 0.15, y[0] + 0.3), (low[0] + 0.15, y[0] + 0.3)], z - 0.03, i.dark);
    c.cover(cover, y, size, z, i.roof, left, right);
    // Somebody has mended it.
    for _ in 0..2 {
        let h = lerp(y[0], y[1], c.rng.range(0.2, 0.8));
        let x = lerp(left(h) + 0.4, right(h) - 0.4, c.rng.unit());
        let (w, t) = (c.rng.range(0.14, 0.26), c.off(0.05));
        c.cut(&[(x - w, h + t), (x + w, h - t), (x + w * 0.9, h + 0.24), (x - w, h + 0.26 + t)], z + 0.025 * ((h - y[0]) / 0.30).ceil() + 0.03, i.plank.shade(-0.05).tilt(0.0, 0.25));
    }
    let top = z + 0.024 * ((y[1] - y[0]) / 0.30) + 0.04;
    for (s, e) in [(-1.0f32, 0usize), (1.0, 1)] {
        let x = |h: f32| if e == 0 { left(h) } else { right(h) };
        let m = lerp(y[0], y[1], 0.45);
        c.limb(&[(x(y[0]) + s * 0.06, y[0] - 0.16), (x(m), m), (x(y[1]) + s * 0.02, y[1] + 0.02), (high[e] + s * 0.16, y[1] + 0.40)], 0.17, 0.03, top, i.plank.shade(0.05));
    }
    c.beam((high[0] - 0.05, y[1] + 0.02), (high[1] + 0.05, y[1] + 0.02), 0.13, top + 0.02, i.beam);
    let n = ((high[1] - high[0]) / 0.50).round().max(2.0) as usize;
    for k in 1..n {
        let (x, h, t) = (lerp(high[0], high[1], k as f32 / n as f32), c.rng.range(0.20, 0.40), c.off(0.06));
        c.cut(&[(x - 0.06, y[1]), (x + 0.06, y[1]), (x + t, y[1] + h)], top + 0.01, i.beam);
    }
    c.drift(&[(high[0] - 0.05, y[1] + 0.06), (high[1] + 0.05, y[1] + 0.06)], 0.20, top + 0.05);
    if i.snow.is_some() {
        // What did not slide down yet.
        for k in 0..2 {
            let h = lerp(y[0], y[1], 0.14 + 0.34 * k as f32);
            let (a, b) = (left(h), right(h));
            let from = lerp(a, b, c.rng.range(0.02, 0.45));
            let to = (from + (b - a) * c.rng.range(0.3, 0.5)).min(b - 0.05);
            c.drift(&[(from, h), (to, h + 0.03)], 0.17, top - 0.05);
        }
        c.icicles((low[0], y[0] - 0.02), (low[1], y[0] - 0.02), 0.26, z + 0.035);
    }
    if i.season == Season::Autumn {
        c.leaves(((low[0] + low[1]) * 0.5, lerp(y[0], y[1], 0.4)), (high[1] - high[0]) * 0.5, (y[1] - y[0]) * 0.34, 9, top - 0.02);
    }
}

/// A steep gable that looks to the road, with a window; `wall` high under the roof.
#[allow(clippy::too_many_arguments)]
pub fn gable(c: &mut Cutter, style: Style, x: f32, y: f32, half: f32, wall: f32, up: f32, z: f32) {
    let i = c.i;
    let top = y + wall + up;
    let paint = if style == Style::Stilts { i.dark } else { i.wall.shade(0.04) };
    c.cut(&[(x - half, y), (x + half, y), (x + half, y + wall), (x, top), (x - half, y + wall)], z, paint);
    let under = move |px: f32| y + wall + up * (1.0 - (px - x).abs() / half).max(0.0) - 0.04;
    if style == Style::Stilts {
        c.planks([x - half + 0.02, x + half - 0.02], (half * 7.0) as usize, z + 0.012, i.plank, 0.0, |_| y, under);
    } else {
        let w = 0.11;
        c.beam((x - half, y), (x + half, y), w * 1.2, z + 0.05, i.beam);
        if wall > 0.3 {
            for s in [-1.0f32, 1.0] {
                c.beam((x + s * (half - 0.04), y), (x + s * (half - 0.04), y + wall), w, z + 0.04, i.beam);
            }
            c.beam((x - half, y + wall), (x + half, y + wall), w, z + 0.05, i.beam);
        }
        let h = y + wall + up * 0.46;
        c.beam((x - half * 0.54, h), (x + half * 0.54, h), w, z + 0.045, i.beam);
        c.beam((x, h), (x, top - 0.1), w * 0.9, z + 0.035, i.beam);
        for s in [-1.0f32, 1.0] {
            c.beam((x + s * half * 0.88, y + wall + 0.02), (x + s * half * 0.42, h), w * 0.85, z + 0.032, i.beam);
        }
    }
    let w = (half * 0.52).min(0.52);
    c.window(x, y + wall * 0.42 + up * 0.10, w, up * 0.18 + wall * 0.38, z + 0.06, 1);
    c.verge(x, y + wall, half, up, z + 0.13);
}

/// Posts under a hut, with a ladder and what is kept there.
fn stilts(c: &mut Cutter, half: f32, raise: f32, ladder: f32) {
    let i = c.i;
    c.cut(&[(-half + 0.1, -0.2), (half - 0.1, -0.2), (half - 0.1, raise), (-half + 0.1, raise)], -0.22, i.dark);
    let n = 4;
    let at = |k: usize| lerp(-half + 0.08, half - 0.08, k as f32 / n as f32);
    for k in 0..n {
        c.beam((at(k), 0.0), (at(k + 1), raise), 0.09, -0.08, i.beam.shade(-0.1));
        if k % 2 == 0 {
            c.beam((at(k + 1), 0.0), (at(k), raise), 0.09, -0.065, i.beam.shade(-0.1));
        }
    }
    for k in 0..=n {
        let j = c.off(0.06);
        c.beam((at(k) + j, -0.6), (at(k), raise + 0.02), 0.17, 0.0, i.beam);
    }
    c.barrel(at(3) - 0.3, -0.1, 0.52, 0.72, -0.04);
    c.beam((-half - 0.22, raise - 0.02), (half + 0.22, raise - 0.02), 0.19, 0.12, i.beam);
    // The ladder leans on the floor.
    for s in [-0.24f32, 0.24] {
        c.beam((ladder + s - 0.10, -0.3), (ladder + s, raise + 0.1), 0.07, 0.20, i.plank);
    }
    for k in 0..4 {
        let h = lerp(0.05, raise - 0.10, k as f32 / 3.0);
        c.beam((ladder - 0.34, h), (ladder + 0.26, h), 0.065, 0.225, i.plank.shade(0.10));
    }
}

/// What hangs and leans at a wall, so that no two houses are alike.
fn dress(c: &mut Cutter, x: &[f32], y: f32, z: f32) {
    let i = c.i;
    for (k, &at) in x.iter().enumerate() {
        let s = if k == 0 { -1.0 } else { 1.0 };
        match c.rng.below(5) {
            0 => c.stack(at + s * 0.1, y - 0.05, 3, 2, 0.16, z),
            1 => c.barrel(at, y - 0.05, 0.50, 0.72, z),
            2 => {
                c.crate_(at, y - 0.05, 0.56, 0.46, z);
                c.sack(at + 0.05, y + 0.40, 0.36, 0.40, z + 0.02);
            }
            3 => c.antlers(lay(at - s * 0.1, y + 1.15).size(0.42).z(z), 3),
            _ => {
                // Tools that wait for spring.
                c.beam((at - 0.1, y), (at + 0.12, y + 1.55), 0.05, z, i.plank);
                c.cut(&[(at + 0.02, y + 1.44), (at + 0.36, y + 1.52), (at + 0.40, y + 1.40), (at + 0.10, y + 1.34)], z + 0.02, i.iron);
            }
        }
    }
}

/// A low house under a large roof with one gable that looks to the road.
pub fn cottage(rng: &mut Rng, i: &Inks, style: Style) -> Item {
    let (half, raise) = (rng.range(1.75, 2.15), if style == Style::Stilts { rng.range(0.85, 1.15) } else { 0.0 });
    let cover = [Cover::Scales, Cover::Slates, Cover::Straw][rng.below(3)];
    let (eaves, up) = (raise + 2.12, rng.range(2.0, 2.5));
    let top = eaves + up;
    let mut c = Cutter::new(0.018, rng, i);
    let pipe = half * c.rng.range(0.42, 0.62);
    c.chimney(pipe, [eaves + 0.6, top + 0.42], 0.52, -0.10);
    let door = c.rng.below(2);
    if style == Style::Stilts {
        stilts(&mut c, half, raise, lerp(-half, half, (door as f32 + 0.5) / 4.0));
    }
    floor(&mut c, style, true, [-half, half], [raise, eaves], 0.0, 4, Some(door));
    roof(&mut c, cover, 0.33, [-half - 0.42, half + 0.42], [-half + 0.30, half - 0.30], [eaves - 0.12, top], 0.17);
    // The gable sits over the door or on the other side of the roof.
    let at = if c.rng.chance(0.5) { -half * 0.42 } else { half * 0.30 };
    let wide = c.rng.range(0.66, 0.84);
    let wall = c.rng.range(0.55, 0.85);
    gable(&mut c, style, at, eaves + 0.05, wide, wall, wide * 2.15, 0.36);
    let x = lerp(-half, half, (door as f32 + 1.08) / 4.0);
    c.lantern(x, raise + 1.98, 0.52, 0.20);
    if style != Style::Stilts {
        dress(&mut c, &[-half + 0.1, half - 0.15], 0.0, 0.18);
    }
    let lean = c.off(0.46);
    let sag = c.rng.range(0.20, 0.44);
    let d = c.d;
    let d = settle(d, rng, half + 0.5, top, lean, sag);
    let glow = i.lamp(1.1);
    Item::new(d, half + 0.35).smoke(pipe + lean, top + 0.80, 0.62).lamp(x, raise + 1.5, 3.4, glow).sink(0.10).hop(0.5).bend(0.4).gap(0.9)
}

/// A narrow house whose floors grow wider towards the top.
fn tall(rng: &mut Rng, i: &Inks, style: Style, floors: usize) -> Item {
    let style = if style == Style::Stilts { Style::Timber } else { style };
    let mut c = Cutter::new(0.018, rng, i);
    let mut half = if floors > 2 { c.rng.range(1.0, 1.12) } else { c.rng.range(1.15, 1.40) };
    let (mut y, mut z) = (0.0, 0.0);
    let pipe = -half * 0.75;
    let up = (half + 0.2 * floors as f32) * c.rng.range(1.70, 2.0);
    let wall: f32 = 2.2 + 1.5 * (floors as f32 - 1.0);
    c.chimney(pipe, [wall, wall + up * 0.86], 0.48, -0.10);
    for f in 0..floors {
        let h = if f == 0 { 2.2 } else { 1.5 };
        floor(&mut c, style, f == 0, [-half, half], [y, y + h], z, if f == 0 { 2 } else { 3 }, (f == 0).then_some(0));
        y += h;
        // The ends of the beams that carry the next floor.
        let next = half + 0.20;
        for k in 0..5 {
            let x = lerp(-next + 0.1, next - 0.1, k as f32 / 4.0);
            c.cut(&[(x - 0.06, y - 0.20), (x + 0.06, y - 0.20), (x + 0.07, y - 0.04), (x - 0.07, y - 0.04)], z + 0.17, i.beam.shade(0.06));
        }
        half = next;
        z += 0.16;
        c.beam((-half - 0.05, y), (half + 0.05, y), 0.15, z + 0.04, i.beam);
    }
    gable(&mut c, style, 0.0, y, half, 0.0, up, z);
    let mark = Mark::SIGNS[c.rng.below(6)];
    c.sign(half - 0.18, 2.62, 1.0, z - 0.06, mark);
    c.lantern(-0.02, 1.95, 0.50, 0.20);
    // A higher one has the sign at its other side.
    dress(&mut c, if floors > 2 { &[-1.0] } else { &[-1.2, 1.15] }, 0.0, 0.19);
    if c.rng.chance(0.6) {
        let cloth = i.cloth[c.rng.below(3)];
        c.banner(half * 0.45, y - 0.05, 0.42, 1.25, z + 0.10, cloth, Some(Mark::Claw));
    }
    let (lean, d) = (c.off(0.80), c.d);
    let top = y + up;
    let d = settle(d, rng, half + 0.5, top, lean, 0.0);
    Item::new(d, half + 0.35).smoke(pipe + lean * 0.8, wall + up * 0.86 + 0.35, 0.55).lamp(0.0, 1.6, 3.2, i.lamp(1.0)).sink(0.10).hop(0.5).bend(0.4).gap(0.8)
}

/// A house that stands across, folded along its corner: a gable and a long side with a roof.
fn corner(rng: &mut Rng, i: &Inks, style: Style) -> Item {
    let raise = if style == Style::Stilts { 0.35 } else { 0.0 };
    let mut c = Cutter::new(0.018, rng, i);
    let (half, long) = (c.rng.range(1.05, 1.25), c.rng.range(3.1, 3.7));
    let (eaves, up) = (raise + 2.35, c.rng.range(2.1, 2.5));
    let top = eaves + up;
    let x = -1.05;
    let cover = if c.rng.chance(0.5) { Cover::Scales } else { Cover::Slates };
    c.chimney(x + 1.3, [eaves + 0.8, top + 0.35], 0.50, -0.12);
    // The long side is cut straight and then turned away.
    let away = move |p: Vec2, shift: f32| vec2(x + half + p.x * 0.66 - shift, 2.7 + (p.y - 2.7) * (1.0 - 0.050 * p.x));
    let wall = c.part(|c| {
        floor(c, style, true, [0.0, long], [raise, eaves], 0.0, if style == Style::Stone { 2 } else { 3 }, None);
        if raise > 0.0 {
            for k in 0..4 {
                c.beam((long * k as f32 / 3.0, -0.6), (long * k as f32 / 3.0, raise), 0.18, 0.05, i.beam);
            }
        }
    });
    let wall = bent(wall, (0.42, 0.0), |p| away(p, 0.0));
    c.d.glue(&wall, lay(0.0, 0.0).z(-0.02));
    let cap = c.part(|c| roof(c, cover, 0.50, [-0.1, long + 0.25], [-0.1, long + 0.05], [eaves - 0.18, top], 0.0));
    let cap = bent(cap, (0.26, 0.1), |p| away(p, half * ((p.y - eaves) / up)));
    c.d.glue(&cap, lay(0.0, 0.0).z(0.17));
    floor(&mut c, style, true, [x - half, x + half], [raise, eaves], 0.12, 2, Some(1));
    if raise > 0.0 {
        for s in [-1.0f32, 0.0, 1.0] {
            c.beam((x + s * (half - 0.1), -0.6), (x + s * (half - 0.1), raise), 0.18, 0.14, i.beam);
        }
        c.slab(x + half * 0.5, -0.4, 1.1, 0.60, 0.26, i.plank);
    }
    gable(&mut c, style, x, eaves, half, 0.0, up, 0.30);
    c.skull(lay(x, top - 0.62).size(0.36).z(0.46), true);
    c.antlers(lay(x, top - 0.46).size(0.62).z(0.44), 2);
    c.lantern(x + 0.02, raise + 1.95, 0.50, 0.32);
    dress(&mut c, &[x + half + long * 0.45], 0.0, 0.30);
    let (lean, d) = (c.off(0.46), c.d);
    let d = settle(d, rng, 2.8, top, lean, 0.16);
    Item::new(d, 2.35).smoke(x + 1.3 + lean, top + 0.75, 0.6).lamp(x, raise + 1.6, 3.4, i.lamp(1.1)).sink(0.10).hop(0.5).gap(0.9)
}

/// The head of a dragon that looks away from a roof, to keep others away.
pub fn dragon_head(c: &mut Cutter, at: Lay, paint: Paint) {
    let i = c.i;
    c.on(at, |c| {
        c.cut(&[(-0.10, -0.10), (0.10, -0.06), (0.22, 0.16), (0.20, 0.38), (0.62, 0.30), (0.52, 0.46), (0.72, 0.50), (0.44, 0.66), (0.20, 0.66), (0.02, 0.86), (0.03, 0.60), (-0.16, 0.60), (-0.04, 0.42), (-0.18, 0.10)], 0.0, paint);
        c.cut(&[(0.24, 0.53), (0.36, 0.52), (0.30, 0.58)], 0.02, i.hot);
    });
}

/// Wooden towers of roofs, one on top of the other, with dragons on every corner.
fn church(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let wood = i.beam.shade(0.10);
    // The spire and its turret stand furthest back.
    c.slab(0.0, 5.2, 0.62, 0.95, -0.20, i.beam);
    c.window(0.0, 5.58, 0.24, 0.24, -0.18, 1);
    for (s, t) in [(-1.0f32, 0.05), (1.0, -0.16)] {
        c.cut(&[(0.0, 5.92), (s * 0.50, 5.86), (s * 0.20, 6.50), (0.0, 7.55)], -0.10, i.roof.shade(t).tilt(s * 0.4, 0.2));
    }
    for k in 0..4 {
        let (y, w) = (6.02 + 0.32 * k as f32, 0.40 - 0.085 * k as f32);
        c.cut(&[(-w, y - 0.03), (-w * 0.5, y - 0.12), (0.0, y - 0.03), (w * 0.5, y - 0.12), (w, y - 0.03), (w * 0.72, y + 0.12), (-w * 0.72, y + 0.12)], -0.07 + 0.012 * k as f32, i.roof2.shade(0.08 * (k % 2) as f32));
    }
    c.cut(&[(-0.03, 7.45), (0.03, 7.45), (0.05, 7.72), (0.20, 7.78), (0.04, 7.85), (0.0, 8.15), (-0.04, 7.85), (-0.20, 7.78), (-0.05, 7.72)], -0.04, i.iron);
    // Three floors, from the top to the ground: half width and height of the wall, foot and top of the roof.
    let floors = [(0.72, 4.05, 4.70, 1.08, 5.45, 0.36, -0.14), (1.28, 2.55, 3.20, 1.72, 4.22, 0.76, -0.06), (1.95, -0.6, 1.72, 2.42, 2.78, 1.30, 0.06)];
    for (k, (half, foot, eaves, out, top, inner, z)) in floors.into_iter().enumerate() {
        c.cut(&[(-half, foot), (half, foot), (half, eaves), (-half, eaves)], z, i.dark);
        c.planks([-half, half], (half * 4.4) as usize, z + 0.012, i.plank.shade(-0.10), 0.0, |_| foot, |_| eaves);
        let n = [2, 3, 5][k];
        for m in 0..=n {
            let x = lerp(-half, half, m as f32 / n as f32);
            c.beam((x, foot.max(-0.5)), (x, eaves), 0.10, z + 0.045, wood);
        }
        for m in 0..n {
            let x = lerp(-half, half, (m as f32 + 0.5) / n as f32);
            if k == 2 && m == 2 {
                continue;
            }
            let (y, h) = if k == 2 { (0.62, 0.52) } else { (eaves - 0.46, 0.18) };
            c.window(x, y, [0.30, 0.26, 0.31][k], h, z + 0.04, 1);
        }
        let side = move |s: f32| move |h: f32| s * lerp(out, inner, ((h - eaves + 0.1) / (top - eaves + 0.1)).max(0.0).powf(0.8));
        c.cover(Cover::Scales, [eaves - 0.10, top], [0.27, 0.32, 0.40][k], z + 0.10, i.roof, side(-1.0), side(1.0));
        for s in [-1.0f32, 1.0] {
            c.limb(&[(s * (out + 0.05), eaves - 0.16), (s * lerp(out, inner, 0.55), lerp(eaves, top, 0.42)), (s * inner, top + 0.04)], 0.13, 0.08, z + 0.22, wood);
            dragon_head(&mut c, lay(s * (out + 0.02), eaves - 0.16).wide(s * 0.52, 0.52).z(z + 0.24), wood);
            c.drift(&[(s * out, eaves - 0.02), (s * lerp(out, inner, 0.55), lerp(eaves, top, 0.42) + 0.05), (s * inner, top + 0.05)], 0.12, z + 0.26);
        }
        c.icicles((-out, eaves - 0.10), (out, eaves - 0.10), 0.18, z + 0.13);
    }
    // The way in, under gables of its own.
    c.door(0.0, 0.0, 0.92, 1.72, 0.14, true);
    for (y, half, up, z) in [(1.62, 0.78, 1.30, 0.30), (3.22, 0.52, 0.92, 0.18)] {
        c.cut(&[(-half, y), (half, y), (0.0, y + up)], z, i.plank.shade(-0.25));
        c.window(0.0, y + up * 0.16, half * 0.40, up * 0.18, z + 0.02, 1);
        c.verge(0.0, y, half, up, z + 0.06);
    }
    for s in [-0.72f32, 0.72] {
        c.lantern(s, 1.60, 0.46, 0.24);
    }
    let d = settle(c.d, rng, 2.6, 7.6, 0.12, 0.0);
    Item::new(d, 2.3).lamp(0.0, 1.4, 3.6, i.lamp(1.2)).sink(0.10).hop(0.5)
}

/// Four wings of thin bars with torn cloth, around (0, 0).
fn sails(rng: &mut Rng, i: &Inks, r: f32) -> Arc<Model> {
    let mut c = Cutter::new(0.014, rng, i);
    for k in 0..4 {
        let torn = c.rng.range(0.30, 0.85);
        c.on(lay(0.0, 0.0).turn(k as f32 * std::f32::consts::FRAC_PI_2), |c| {
            let (a, b, w) = (r * 0.22, r, r * 0.20);
            let e = lerp(a, b, torn);
            c.cut(&[(0.04, a), (w, a + 0.03), (w * 0.97, e - 0.16), (w * 0.62, e - 0.02), (w * 0.52, e - 0.26), (w * 0.24, e + 0.10), (0.04, e - 0.10)], -0.02, i.wall.shade(0.10).of(Stuff::Cloth));
            for m in 0..8 {
                let y = lerp(a, b - 0.03, m as f32 / 7.0);
                c.beam((-w * 0.22, y), (w, y), 0.032, 0.0, i.plank);
            }
            c.beam((w, a), (w, b), 0.036, 0.014, i.plank);
            c.beam((w * 0.5, a), (w * 0.5, b), 0.030, 0.010, i.plank);
            c.beam((0.0, 0.0), (0.0, b + 0.06), 0.095, 0.028, i.beam);
        });
    }
    let hub = disc(r * 0.075, 8);
    c.d.lay(&hub, 0.06, i.iron);
    c.d.done()
}

/// A mill that still turns although there is little to grind.
pub fn mill(rng: &mut Rng, i: &Inks, style: Style) -> Item {
    let r = rng.range(2.45, 2.75);
    let wings = sails(rng, i, r);
    let mut c = Cutter::new(0.018, rng, i);
    let (h, foot, head) = (4.15, 1.42, 0.92);
    let half = move |y: f32| lerp(foot, head, (y / h).clamp(-0.1, 1.0));
    // Three sides of a tower with many.
    for (a, b, t) in [(-1.0f32, -0.38f32, -0.55f32), (-0.38, 0.38, 0.0), (0.38, 1.0, 0.55)] {
        let (l, r) = (move |y: f32| half(y) * a, move |y: f32| half(y) * b);
        let part = c.part(|c| {
            c.cut(&[(l(-0.6), -0.6), (r(-0.6), -0.6), (r(h), h), (l(h), h)], 0.0, i.dark);
            if style == Style::Stone {
                c.masonry([-0.2, 2.3], 7, 0.36, 0.015, i.stone, l, r);
                c.boards([2.35, h], 8, 0.01, i.plank, l, r);
            } else {
                c.masonry([-0.2, 0.7], 3, 0.36, 0.015, i.stone, l, r);
                c.boards([0.75, h], 14, 0.004, i.plank, l, r);
            }
        });
        let part = bent(part, (t, 0.05), |p| p);
        c.d.glue(&part, Lay::default());
    }
    for a in [-0.38f32, 0.38] {
        c.beam((half(0.0) * a, -0.2), (half(h) * a, h), 0.10, 0.13, i.beam);
    }
    c.door(0.0, 0.0, 0.80, 1.80, 0.14, true);
    c.window(-0.02, 2.55, 0.36, 0.42, 0.14, 1);
    c.lantern(0.52, 1.80, 0.46, 0.24);
    // The gallery, from which the cloth is set.
    c.beam((-half(2.1) - 0.35, 2.12), (half(2.1) + 0.35, 2.12), 0.13, 0.24, i.beam);
    for k in 0..7 {
        let x = lerp(-half(2.1) - 0.28, half(2.1) + 0.28, k as f32 / 6.0);
        c.beam((x, 2.12), (x, 2.55), 0.055, 0.26, i.plank);
    }
    c.beam((-half(2.1) - 0.35, 2.54), (half(2.1) + 0.35, 2.54), 0.06, 0.28, i.plank);
    c.drift(&[(-half(2.1) - 0.35, 2.17), (half(2.1) + 0.35, 2.17)], 0.09, 0.30);
    let (y0, y1) = (h - 0.12, h + 1.65);
    let side = move |s: f32| move |y: f32| s * lerp(1.22, 0.05, ((y - y0) / (y1 - y0)).max(0.0).powf(0.72));
    c.cover(Cover::Scales, [y0, y1], 0.26, 0.16, i.roof, side(-1.0), side(1.0));
    c.cut(&[(-0.03, y1 - 0.1), (0.03, y1 - 0.1), (0.05, y1 + 0.25), (0.34, y1 + 0.34), (0.02, y1 + 0.44), (0.0, y1 + 0.62), (-0.03, y1 + 0.4)], 0.30, i.iron);
    c.drift(&[(-0.5, h + 0.75), (0.0, y1), (0.5, h + 0.75)], 0.12, 0.34);
    c.icicles((-1.18, y0), (1.18, y0), 0.2, 0.20);
    c.beam((-0.16, h + 0.32), (0.16, h + 0.32), 0.30, 0.40, i.beam);
    c.sack(-1.35, -0.05, 0.50, 0.62, 0.20);
    c.sack(-0.98, -0.05, 0.42, 0.50, 0.24);
    let pace = if c.rng.chance(0.5) { 0.34 } else { -0.34 };
    Item::new(c.d, 1.9).turning(wings, 0.0, h + 0.32, 0.50, pace).lamp(0.4, 1.4, 3.0, i.lamp(1.0)).sink(0.10).hop(0.4)
}

/// Four crooked legs, a platform with pointed stakes and a fire that is never allowed to go out.
pub fn watchtower(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let (h, foot, head) = (4.1, 1.10, 0.82);
    let x = move |s: f32, y: f32| s * lerp(foot, head, y / h);
    for (z, k) in [(-0.16, 0.86), (0.04, 1.0)] {
        for n in 0..3 {
            let (a, b) = (h * n as f32 / 3.0 + 0.05, h * (n as f32 + 1.0) / 3.0 - 0.02);
            let paint = i.beam.shade(if z < 0.0 { -0.25 } else { 0.02 });
            c.beam((x(-k, a), a), (x(k, b), b), 0.10, z, paint);
            c.beam((x(k, a), a), (x(-k, b), b), 0.10, z + 0.015, paint);
            c.beam((x(-k, b) - 0.08, b), (x(k, b) + 0.08, b), 0.11, z + 0.03, paint);
        }
        for s in [-k, k] {
            c.beam((x(s, -0.6), -0.6), (x(s, h), h), 0.17, z + 0.045, i.beam.shade(if z < 0.0 { -0.2 } else { 0.08 }));
        }
    }
    for s in [-0.20f32, 0.20] {
        c.beam((s - 0.05, -0.3), (s + 0.02, h), 0.06, 0.13, i.plank);
    }
    for k in 0..11 {
        let y = 0.2 + 0.36 * k as f32;
        c.beam((-0.30, y), (0.27, y), 0.055, 0.15, i.plank.shade(0.08));
    }
    // The room at the top.
    c.cut(&[(-1.0, h), (1.0, h), (0.95, h + 1.85), (-0.95, h + 1.85)], -0.14, i.dark);
    c.cut(&[(-0.62, h + 0.55), (0.62, h + 0.55), (0.40, h + 1.5), (-0.40, h + 1.5)], -0.12, i.glow.glow(0.45));
    for s in [-1.0f32, 1.0] {
        c.beam((s * 0.98, h - 0.05), (s * 0.92, h + 1.9), 0.13, 0.06, i.beam);
    }
    c.beam((-1.28, h), (1.28, h), 0.18, 0.12, i.beam);
    c.planks([-1.22, 1.22], 9, 0.14, i.plank, 0.20, |_| h - 0.16, |_| h + 0.66);
    c.beam((-1.26, h + 0.34), (1.26, h + 0.34), 0.08, 0.18, i.beam);
    let (y0, y1) = (h + 1.72, h + 3.1);
    let side = move |s: f32| move |y: f32| s * lerp(1.45, 0.04, ((y - y0) / (y1 - y0)).max(0.0).powf(0.80));
    c.cover(Cover::Slates, [y0, y1], 0.27, 0.08, i.roof, side(-1.0), side(1.0));
    c.beam((0.0, y1 - 0.2), (0.0, y1 + 0.85), 0.05, 0.10, i.iron);
    let cloth = i.cloth[2];
    c.flag(0.02, y1 + 0.80, 0.95, 0.50, 0.12, cloth);
    c.drift(&[(-1.3, y0 + 0.12), (0.0, y1), (1.3, y0 + 0.12)], 0.12, 0.26);
    c.icicles((-1.4, y0), (1.4, y0), 0.2, 0.12);
    c.skull(lay(0.0, h + 0.36).size(0.44).z(0.22), false);
    c.sack(0.85, -0.05, 0.46, 0.55, 0.12);
    c.stack(-0.95, -0.05, 4, 2, 0.12, 0.12);
    let d = settle(c.d, rng, 1.6, h + 3.0, 0.18, 0.0);
    Item::new(d, 1.45).fire(0.08, h + 0.62, 0.62).lamp(0.0, h + 1.0, 4.2, i.lamp(1.6)).sink(0.12).hop(0.5).bend(0.5)
}

/// An old tree in the middle of the houses, with lanterns in its branches.
fn village_tree(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    let (h, lean) = (c.rng.range(3.9, 4.8), c.off(0.9));
    let tips = c.tree(h, lean, h * 0.085, i.beam);
    if i.season != Season::Winter {
        c.foliage(&tips, h * 0.098, 0.12);
    }
    for k in 0..3 {
        let (x, y) = tips[(3 + k * 5) % tips.len()];
        let long = c.rng.range(0.4, 0.8);
        c.rope((x * 0.9, y), (x * 0.9, y - long), 0.0, 0.03, 0.18, i.beam);
        c.lantern(x * 0.9, y - long, 0.55, 0.20);
    }
    let at = tips[3 % tips.len()];
    Item::new(c.d, h * 0.36).lamp(at.0 * 0.9, at.1 - 0.9, 3.4, i.lamp(1.1)).sink(0.1).bend(0.3).gap(0.7)
}

// ---------------------------------------------------------------- beside the road

fn wood_pile(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.stack(-0.35, -0.05, 5, 3, 0.145, 0.0);
    for s in [-1.16f32, 0.46] {
        c.beam((s, -0.4), (s + 0.03, 0.86), 0.09, 0.05, i.beam);
    }
    // The block and the axe that was left in it.
    c.cut(&[(0.72, -0.3), (1.30, -0.3), (1.24, 0.06), (1.22, 0.36), (0.80, 0.36), (0.78, 0.05)], 0.04, i.beam.shade(0.08));
    c.cut(&[(0.80, 0.34), (1.22, 0.34), (1.14, 0.44), (0.88, 0.44)], 0.02, i.straw.shade(-0.1).of(Stuff::Card));
    axe(&mut c, lay(1.02, 0.40).turn(0.62).size(0.80).z(0.10));
    c.drift(&[(0.84, 0.42), (1.0, 0.43)], 0.05, 0.08);
    Item::new(c.d, 1.3).sink(0.04).hop(0.6)
}

fn goods(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.barrel(-0.62, -0.05, 0.60, 0.86, 0.0);
    c.crate_(0.06, -0.05, 0.66, 0.52, 0.04);
    c.barrel(0.72, -0.05, 0.50, 0.70, -0.02);
    c.sack(0.10, 0.44, 0.44, 0.46, 0.05);
    c.sack(-0.22, -0.05, 0.36, 0.40, 0.14);
    if i.season == Season::Autumn {
        c.leaves((0.0, 0.0), 0.9, 0.06, 7, 0.16);
    }
    Item::new(c.d, 1.0).sink(0.04).hop(0.8)
}

fn hand_cart(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    c.beam((-0.95, 0.40), (1.35, 0.60), 0.07, 0.10, i.beam);
    // Hay with a fork in it.
    let hay = [(-0.80, 0.55), (0.72, 0.62), (0.80, 0.80), (0.52, 0.96), (0.20, 1.06), (-0.24, 1.02), (-0.60, 0.88), (-0.86, 0.72)];
    let l: Vec<Vec2> = hay.iter().map(|p| vec2(p.0, p.1)).collect();
    let l = teeth(&l, 0.13, 0.09, 0.03, c.rng);
    c.d.lay(&l, 0.0, i.straw);
    c.boards([0.42, 0.78], 2, 0.04, i.plank, |_| -0.86, |_| 0.78);
    for x in [-0.80f32, 0.0, 0.72] {
        c.beam((x, 0.38), (x, 0.86), 0.07, 0.08, i.beam);
    }
    c.wheel(lay(-0.12, 0.34).z(0.13), 0.40);
    c.beam((1.05, -0.2), (1.02, 0.58), 0.06, 0.08, i.beam);
    c.drift(&[(-0.6, 0.96), (0.0, 1.12), (0.6, 0.98)], 0.09, 0.03);
    Item::new(c.d, 1.25).sink(0.04).hop(0.7)
}

fn old_fence(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.014, rng, i);
    let (half, h) = (c.rng.range(0.9, 1.35), c.rng.range(0.72, 0.92));
    c.fence([-half, half], h, 0.0, i.plank);
    if c.rng.chance(0.6) {
        c.beam((half + 0.05, -0.4), (half + 0.08, 1.12), 0.11, 0.05, i.beam);
        c.lantern(half - 0.06, 1.02, 0.50, 0.10);
        c.beam((half - 0.10, 1.05), (half + 0.16, 1.07), 0.05, 0.08, i.iron);
    } else {
        c.crow(-half * 0.4, 0.74, 0.34, 1.0, 0.07, i.front);
    }
    Item::new(c.d, half + 0.1).sink(0.04).hop(0.6).gap(1.4)
}

// ---------------------------------------------------------------- on the hills

/// A house of a few sheets, for the hills.
pub fn far_house(c: &mut Cutter, x: f32, y: f32, half: f32, wall: f32, up: f32, z: f32) {
    let i = c.i;
    c.cut(&[(x - half, y - 0.5), (x + half, y - 0.5), (x + half, y + wall), (x - half, y + wall)], z, i.wall.shade(-0.08));
    let (e, r) = (half + 0.16, half * 0.52);
    if c.rng.chance(0.5) {
        c.cut(&[(x - e, y + wall - 0.08), (x + e, y + wall - 0.08), (x, y + wall + up)], z + 0.04, i.roof.tilt(0.0, 0.3));
        c.cut(&[(x, y + wall + 0.02), (x + e * 0.78, y + wall + 0.02), (x, y + wall + up * 0.90)], z + 0.055, i.roof2);
    } else {
        c.cut(&[(x - e, y + wall - 0.08), (x + e, y + wall - 0.08), (x + r + 0.06, y + wall + up), (x - r - 0.06, y + wall + up)], z + 0.04, i.roof.tilt(0.0, 0.3));
        c.slab(x + r * 0.5, y + wall + up * 0.4, 0.18, up * 0.9, z - 0.02, i.rock);
    }
    for s in [-0.45f32, 0.35] {
        if c.rng.chance(0.8) {
            c.slab(x + s * half, y + wall * 0.34, half * 0.32, wall * 0.36, z + 0.03, i.glow);
        }
    }
    if let Some(snow) = i.snow {
        c.cut(&[(x - e * 0.56, y + wall + up * 0.48), (x - e * 0.2, y + wall + up * 0.40), (x + e * 0.1, y + wall + up * 0.52), (x + e * 0.52, y + wall + up * 0.46), (x + r * 0.2, y + wall + up * 1.03), (x - r * 0.2, y + wall + up * 1.03)], z + 0.08, snow);
    }
}

pub fn hamlet(rng: &mut Rng, i: &Inks, n: usize) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    for k in 0..n {
        let x = (k as f32 - (n as f32 - 1.0) * 0.5) * 1.35 + c.off(0.12);
        let (half, wall, up) = (c.rng.range(0.52, 0.72), c.rng.range(0.7, 1.25), c.rng.range(0.9, 1.4));
        far_house(&mut c, x, 0.0, half, wall, up, 0.05 * (k % 2) as f32);
    }
    Item::new(c.d, n as f32 * 0.68).gap(1.2).sink(0.1)
}

fn far_church(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    let wood = i.beam.shade(0.08);
    c.slab(0.0, -0.4, 1.9, 1.3, 0.0, wood);
    for (k, (y, up, a, b)) in [(0.80, 0.8, 1.25, 0.72), (1.9, 0.75, 0.86, 0.42), (2.95, 1.75, 0.50, 0.0)].into_iter().enumerate() {
        c.slab(0.0, y + up - 0.05, b * 1.7, 0.50, 0.012 * k as f32, wood);
        c.cut(&[(-a - 0.10, y + 0.06), (-a * 0.8, y - 0.06), (a * 0.8, y - 0.06), (a + 0.10, y + 0.06), (b * 0.9 + 0.02, y + up), (-b * 0.9 - 0.02, y + up)], 0.05 + 0.02 * k as f32, i.roof.shade(-0.06 * (k % 2) as f32).tilt(0.0, 0.25));
        if let Some(snow) = i.snow {
            c.cut(&[(-a * 0.7, y + up * 0.35), (a * 0.6, y + up * 0.30), (b * 0.8 + 0.02, y + up * 1.02), (-b * 0.8 - 0.02, y + up * 1.02)], 0.10 + 0.02 * k as f32, snow);
        }
    }
    for x in [-0.55f32, 0.0, 0.55] {
        c.slab(x, 0.18, 0.20, 0.42, 0.03, i.glow);
    }
    Item::new(c.d, 1.3).gap(2.0).sink(0.1)
}

fn palisade(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    let mut l = vec![(-1.5, -0.5), (1.5, -0.5)];
    for k in (0..9).rev() {
        let x = -1.5 + 3.0 * k as f32 / 9.0;
        let y = c.rng.range(0.75, 1.0);
        l.extend([(x + 0.30, y - 0.16), (x + 0.17, y), (x + 0.03, y - 0.16)]);
    }
    c.cut(&l, 0.0, i.beam.shade(0.12));
    c.slab(-0.7, 0.5, 0.80, 1.25, -0.04, i.beam);
    c.slab(-0.7, 1.05, 0.40, 0.34, -0.02, i.glow);
    c.cut(&[(-1.25, 1.62), (-0.15, 1.62), (-0.7, 2.5)], 0.02, i.roof);
    Item::new(c.d, 1.5).gap(1.0).sink(0.1)
}

/// Two or three spruces for the hills.
pub fn firs(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.022, rng, i);
    for (k, x) in [-0.62f32, 0.55].into_iter().enumerate() {
        let h = c.rng.range(1.6, 2.7);
        c.spruce(x, 0.0, h, 4, 0.05 * k as f32);
    }
    Item::new(c.d, 1.0).gap(0.5).sink(0.1)
}

// ---------------------------------------------------------------- in front of everything

/// Dark ground that comes up from below, for what stands in front of the road: a flat hill, a few tufts of
/// grass on it, a second one before it.
pub fn mound(c: &mut Cutter, half: f32) {
    let salt = c.rng.range(0.0, 90.0);
    for (k, (w, y, h)) in [(1.55f32, 0.02f32, 0.26f32), (1.20, -0.34, 0.20)].into_iter().enumerate() {
        let mut l: Vec<P> = vec![(half * (w + 1.5), -3.4), (-half * (w + 1.5), -3.4)];
        l.reverse();
        for n in (0..=12).rev() {
            let t = n as f32 / 12.0;
            let x = lerp(-half, half, t) * w;
            let arch = 1.0 - (2.0 * t - 1.0).powi(4);
            let ground = y - 1.15 * (1.0 - arch) + 0.07 * (x * 2.3 + salt).sin();
            l.push((x, ground));
            if n % 4 == 1 + k {
                // A tuft: three blades of different length.
                for (dx, up) in [(-0.05f32, 0.55f32), (-0.10, 1.0), (-0.21, 0.45)] {
                    l.push((x + dx, ground + h * up * c.rng.range(0.8, 1.3)));
                    l.push((x + dx - 0.035, ground + 0.03));
                }
            }
        }
        c.cut(&l, 0.10 * k as f32, Paint { edge: shade(c.i.front.top, 0.10), ..c.i.front.shade(0.04 * k as f32) });
    }
}

fn front_fence(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.7);
    let mut l = vec![];
    for k in 0..6 {
        l.push((-1.2 + 0.46 * k as f32, c.rng.range(0.55, 0.80), c.off(0.09)));
    }
    c.beam((-1.45, 0.22), (1.40, 0.32), 0.09, -0.06, i.front);
    for (x, h, t) in l {
        c.cut(&[(x - 0.09, -0.5), (x + 0.09, -0.5), (x + 0.09 + t, h - 0.14), (x + t, h), (x - 0.09 + t, h - 0.14)], -0.03, i.front.shade(0.05));
    }
    c.crow(0.42, 0.62, 0.36, -1.0, 0.0, i.front.shade(0.03));
    Item::new(c.d, 1.8).gap(9.0).sink(0.0).hop(0.0)
}

fn front_goods(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.018, rng, i);
    mound(&mut c, 1.5);
    let p = i.front;
    c.cut(&[(-0.95, -0.4), (-0.35, -0.4), (-0.27, 0.18), (-0.35, 0.62), (-0.95, 0.62), (-1.03, 0.18)], -0.05, p.shade(0.05));
    for y in [0.02, 0.44] {
        c.slab(-0.65, y, 0.76, 0.09, -0.02, p.shade(0.14));
    }
    c.d.lay_open(&disc(0.48, 12).into_iter().map(|q| q + vec2(0.42, 0.30)).collect::<Vec<_>>(), &[disc(0.36, 10).into_iter().map(|q| q + vec2(0.42, 0.30)).collect()], -0.02, p.shade(0.08));
    for k in 0..3 {
        let a = Vec2::angled(k as f32 * 1.05 + 0.3) * 0.40;
        c.beam((0.42 - a.x, 0.30 - a.y), (0.42 + a.x, 0.30 + a.y), 0.07, -0.05, p.shade(0.04));
    }
    Item::new(c.d, 1.5).gap(9.0).sink(0.0).hop(0.0)
}

/// A rope across the road with everything that is meant to keep bad spirits away: rags, bones and a light.
fn charms(rng: &mut Rng, i: &Inks) -> Item {
    let mut c = Cutter::new(0.016, rng, i);
    let (a, b): (P, P) = ((-3.4, 3.4), (3.4, 3.1));
    let at = |t: f32| (lerp(a.0, b.0, t), lerp(a.1, b.1, t) - 8.4 * t * (1.0 - t));
    c.rope(a, b, 2.1, 0.075, 0.0, i.front);
    let light = 3 + c.rng.below(4);
    for k in 1..10 {
        let (x, y) = at(k as f32 / 10.0);
        if k == light {
            c.hung(lay(x, y).z(0.03), 1.0, |c| {
                c.beam((0.0, 0.04), (0.0, -0.26), 0.04, 0.0, i.front);
                c.lantern(0.0, -0.22, 0.88, 0.01);
            });
        } else if k % 5 == 1 {
            // The skull of a goat with its horns.
            let t = c.off(0.2);
            c.hung(lay(x, y).turn(t).z(0.03), 1.0, |c| {
                c.beam((0.0, 0.04), (0.0, -0.30), 0.035, 0.0, i.front);
                c.antlers(lay(0.0, -0.40).size(0.50), 1);
                c.skull(lay(0.0, -0.56).wide(0.36, 0.50).z(0.02), false);
            });
        } else {
            let (long, w) = (c.rng.range(0.55, 1.35), c.rng.range(0.10, 0.17));
            let j: [f32; 3] = std::array::from_fn(|_| c.rng.signed() * 0.07);
            let cloth = i.cloth[k % 3].shade(-0.36);
            c.hung(lay(x, y).z(0.02), long, |c| {
                c.cut(&[(-w, 0.05), (w, 0.03), (w * 0.9 + j[0], -long * 0.42), (w * 0.4 + j[1], -long * 0.98), (w * 0.1 + j[0], -long * 0.66), (-w * 0.6 + j[2], -long * 0.84), (-w * 0.8 + j[0], -long * 0.38)], 0.0, cloth);
                c.cut(&[(-w * 1.2, 0.07), (w * 1.2, 0.06), (w * 0.8, -0.10), (-w * 0.8, -0.09)], 0.014, cloth.shade(-0.2));
            });
        }
    }
    let (x, y) = at(light as f32 / 10.0);
    Item::new(c.d, 3.1).gap(16.0).lamp(x, y - 0.6, 3.4, i.lamp(0.9)).bend(0.38).hop(0.0).sink(0.0)
}
