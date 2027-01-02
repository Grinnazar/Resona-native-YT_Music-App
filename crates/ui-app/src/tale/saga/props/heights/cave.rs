//! Inside the mountain: caves with crystals, mines with lanterns.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::shapes::*;
use crate::progress_bar::scene::rng::{Rng, lerp, mix_rgb};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::paper::{Desk, Lay, Line, Paint, Stuff, blob, curve, disc, hang, lay, poly, strip};
use crate::tale::saga::props::{Item, Kit};

pub fn kit(hues: &Hues, rng: &mut Rng) -> Kit {
    let k = Inks::new(hues);
    let mine = rng.chance(0.5);
    let (glow, fire) = (k.gem_light(), hues[Hue::Fire].map(|v| v * 2.6));
    let mut kit = Kit::default();
    for i in 0..3 {
        kit.wall[0].push(Arc::new(chamber(&k, rng, mine, i)));
        kit.wall[1].push(Arc::new(gallery(&k, rng, mine, i)));
        kit.wall[2].push(Arc::new(pillars(&k, rng, i)));
    }
    // Bones and crystals in the roof are finds, bare rock is the rule.
    for (i, often) in [0.4, 0.7, 0.7, 1.4].into_iter().enumerate() {
        kit.roof.push(Arc::new(ceiling(&k, rng, mine, i).often(often)));
    }
    let mut near = vec![
        jewels(&k, rng, 1.5, 2.3).lamp(0.0, 1.0, 6.5, glow).often(1.3).gap(2.2),
        stalagmites(&k, rng).often(0.9),
        spider(&k, rng).often(0.6),
        dead(&k, rng).often(0.6),
    ];
    if mine {
        near.extend([
            support(&k, rng, fire).often(1.5),
            support(&k, rng, fire).often(1.0),
            ladder(&k, rng).often(0.7),
            winch(&k, rng).often(0.6),
            heap(&k, rng).often(0.8),
        ]);
    } else {
        near.extend([
            column(&k, rng).often(1.3),
            column(&k, rng).often(0.8),
            mushrooms(&k, rng, 5, 2.6).lamp(0.0, 1.3, 5.0, glow.map(|v| v * 0.7)).often(1.0),
            carcass(&k, rng).often(0.7),
            jewels(&k, rng, 2.2, 3.2).often(0.6),
        ]);
    }
    kit.near = near.into_iter().map(Arc::new).collect();
    let mut side = vec![jewels(&k, rng, 0.6, 0.75).gap(3.0), spikes(&k, rng, 1.1, 0.9).gap(2.0).often(1.4), bones(&k, rng).gap(4.0), mushrooms(&k, rng, 3, 0.8).gap(3.0)];
    if mine {
        side.extend([chest(&k, rng).gap(4.0), sleepers(&k, rng).gap(3.0)]);
    }
    kit.side = side.into_iter().map(Arc::new).collect();
    // The cave is closed by its walls, but whoever cuts hills for it finds something to put on them.
    kit.hill = (0..3)
        .map(|_| {
            let mut d = Desk::new(0.03);
            let (w, h) = (rng.range(0.5, 0.9), rng.range(1.4, 2.6));
            let l = needle(w, h, 0.15 * rng.signed(), CREST, rng);
            crag(&mut d, &l, k.dark, rng);
            Arc::new(Item::new(d, w * 0.6).gap(0.8))
        })
        .collect();
    kit.front = (0..3).map(|i| Arc::new(claws(&k, i, 0.0, rng).gap(6.0))).collect();
    kit.above = vec![Arc::new(icicles(&k, rng).gap(5.0)), Arc::new(hook(&k, rng).gap(7.0)), Arc::new(roots(&k, rng).gap(7.0)), Arc::new(gibbet(&k, rng).gap(9.0).often(0.5))];
    kit
}

// ============================================================================
// Walls and roof
// ============================================================================

/// An opening in a sheet of rock: round in the corners, broken all around. `grow` makes it wider.
fn opening(at: Vec2, half: Vec2, grow: f32, rng: &mut Rng) -> Line {
    let n = 18;
    (0..n)
        .map(|i| {
            let (s, c) = ((i as f32 + 0.3 * rng.signed()) / n as f32 * TAU).sin_cos();
            let k = (c.abs().powf(2.8) + s.abs().powf(2.8)).max(1e-3).powf(-1.0 / 2.8);
            let r = 1.0 + 0.05 * rng.signed() + if i % 2 == 0 { 0.055 } else { -0.055 };
            at + vec2(c * (half.x + grow), s * (half.y + grow)) * (k * r)
        })
        .collect()
}

/// A sheet of the wall; its sides are torn, so that nobody sees where the next one begins.
fn sheet(half: f32, rng: &mut Rng) -> Line {
    broken(&poly(&[(half, -5.0), (half, 11.0), (-half, 11.0), (-half, -5.0)]), 1.1, 0.42, rng)
}

/// The furthest wall is closed: hollows lie one inside the other, and light stands in the last one.
fn chamber(k: &Inks, rng: &mut Rng, mine: bool, i: usize) -> Item {
    let half = 4.6;
    let mut d = Desk::new(0.035);
    let mist = mix_rgb(k.rock.top, k.gem.top, 0.55);
    let (at, size) = (vec2(rng.signed() * 0.5, 2.3), vec2(rng.range(2.3, 2.8), rng.range(1.6, 2.0)));
    let far = mix_rgb(k.dark.top, mist, 0.42);
    d.lay(&sheet(half + 0.3, rng), 0.0, Paint::new(far).of(Stuff::Crumpled).glow(0.16));
    // Every step into the mist is brighter; far stones stand dark in front of it.
    for (n, (s, bright)) in [(0.92f32, 0.72f32), (0.58, 1.0)].into_iter().enumerate() {
        let l = opening(at - vec2(0.0, 0.30), size * s, 0.0, rng);
        d.lay(&l, 0.045 * (n + 1) as f32, Paint::new(mix_rgb(k.dark.top, mist, bright)).of(Stuff::Tissue).glow(0.22 + 0.12 * n as f32));
    }
    for (n, deep) in [0.55f32, 0.30].into_iter().enumerate() {
        let (z, paint) = (0.14 + 0.06 * n as f32, Paint::new(mix_rgb(k.dark.top, mist, deep)).of(Stuff::Crumpled).glow(0.12));
        let (wide, low) = (size.x + 0.8, at.y - size.y + 0.30 - 0.25 * n as f32);
        let mut stand = fangs(vec2(at.x + wide, low), vec2(at.x - wide, low), 7, 1.25 - 0.35 * n as f32, rng);
        stand.extend([vec2(at.x - wide, -5.0), vec2(at.x + wide, -5.0)]);
        d.lay(&stand, z, paint);
        let high = at.y + size.y - 0.15 + 0.2 * n as f32;
        let mut teeth = fangs(vec2(at.x - wide, high), vec2(at.x + wide, high), 8, 1.0 - 0.3 * n as f32, rng);
        teeth.extend([vec2(at.x + wide, 7.0), vec2(at.x - wide, 7.0)]);
        d.lay(&teeth, z, paint);
    }
    // Something to discover, far away.
    match (i, mine) {
        (0, _) => fall(&mut d, k, at.x + rng.signed() * 0.6, rng),
        (1, true) => tunnels(&mut d, k, at, rng),
        _ => {
            for s in [-1.0, 0.9] {
                cluster(&mut d, lay(at.x + s * 1.1, 0.2).z(0.16), 1.0, rng.range(1.5, 2.4), 4, k.gem.shade(-0.15).glow(0.5), rng);
            }
        }
    }
    let tones = [mix_rgb(k.rock.top, mist, 0.30), mix_rgb(k.rock.top, k.dark.top, 0.4), k.dark.top];
    for (n, c) in tones.into_iter().enumerate() {
        let z = 0.36 + 0.15 * n as f32;
        // Stone hangs from the edge above and grows from the one below.
        for _ in 0..4 {
            let (x, h) = (at.x + rng.signed() * size.x * 0.85, rng.range(0.7, 1.7));
            let up = rng.chance(0.4);
            let l = needle(h * 0.26, h, 0.0, 0.6, rng);
            let place = if up { lay(x, at.y - size.y - 0.35 * n as f32) } else { lay(x, at.y + size.y + 0.30 * n as f32).turn(PI) };
            d.on(place.z(z - 0.05), |d| { d.lay(&l, 0.0, Paint::new(c).of(Stuff::Crumpled).shade(-0.05).glow(0.14 - 0.04 * n as f32)); });
        }
        let hole = opening(at, size, 0.34 * n as f32, rng);
        d.lay_open(&sheet(half, rng), &[hole], z, Paint::new(c).of(Stuff::Crumpled).glow(0.16 - 0.05 * n as f32));
    }
    Item::new(d, half - 0.5)
}

/// A thin waterfall that comes out of the dark, in strips.
fn fall(d: &mut Desk, k: &Inks, x: f32, rng: &mut Rng) {
    let pale = mix_rgb(k.gem.top, [1.0; 3], 0.45);
    for i in 0..5 {
        let (dx, w) = ((i as f32 - 2.0) * 0.12, rng.range(0.09, 0.18));
        let l: Line = (0..=7).map(|j| vec2(x + dx * (1.0 + 0.14 * j as f32) + 0.05 * rng.signed(), 5.4 - j as f32 * 0.75)).collect();
        let tone = mix_rgb(k.gem.top, pale, 0.45 * (i % 3) as f32);
        d.lay(&ribbon(&l, 0.2, rng, |t| w * (1.0 + t)), 0.21 + 0.03 * (i % 3) as f32, Paint { low: pale, ..Paint::new(tone) }.glow(0.35).of(Stuff::Bark));
    }
    for (i, wide) in [0.30, 0.38, 0.34, 0.24].into_iter().enumerate() {
        let l = blob(rng, wide, 0.16, 9, 0.22);
        d.on(lay(x + (i as f32 - 1.5) * 0.3, 0.45 + 0.05 * i as f32).z(0.30 + 0.015 * i as f32), |d| {
            d.lay(&l, 0.0, Paint::new(pale).glow(0.3).of(Stuff::Rough));
        });
    }
}

/// Doors of tunnels, one above the other, with a light in each.
fn tunnels(d: &mut Desk, k: &Inks, at: Vec2, rng: &mut Rng) {
    for (x, y, s) in [(-1.3, -1.6, 1.0f32), (0.5, -1.7, 1.25), (1.5, -0.1, 0.8), (-0.5, 0.2, 0.75)] {
        d.on(lay(at.x + x, at.y + y).size(s).z(0.22), |d| {
            d.lay(&arch(1.0, 0.7, 0.45, 8, true), 0.0, k.wood.shade(-0.1).glow(0.1));
            d.lay(&arch(0.72, 0.66, 0.34, 8, true), 0.03, k.black.shade(-0.3));
            d.lay(&arch(0.34 + 0.1 * rng.unit(), 0.3, 0.26, 6, true), 0.06, k.fire.glow(0.6));
        });
    }
    beam(d, vec2(at.x - 2.6, at.y + 0.12), vec2(at.x + 2.6, at.y + 0.02), 0.13, 0.30, k.wood, rng);
    for x in [-2.0, -0.9, 0.1, 1.0, 2.2] {
        beam(d, vec2(at.x + x, at.y - 2.2), vec2(at.x + x, at.y + 0.6), 0.09, 0.27, k.wood.shade(-0.2), rng);
    }
}

/// The wall in the middle: two windows at different heights, with galleries of wood in a mine.
fn gallery(k: &Inks, rng: &mut Rng, mine: bool, i: usize) -> Item {
    let half = 4.8;
    let mut d = Desk::new(0.032);
    let low = if i == 1 { 1.0 } else { -1.0 };
    let holes = [(vec2(low * 1.9, 1.6), vec2(1.55, rng.range(1.5, 1.9))), (vec2(-low * 1.9, 2.5), vec2(1.45, rng.range(1.1, 1.6)))];
    let tones = [k.dark.shade(0.02).glow(0.06), k.dark.shade(-0.18).glow(0.05), k.dark.shade(-0.34).glow(0.05)];
    for (n, paint) in tones.into_iter().enumerate() {
        let z = 0.17 * n as f32;
        for (at, size) in &holes {
            for s in [-0.6, 0.1, 0.7] {
                let h = rng.range(0.4, 1.1);
                let l = needle(h * 0.3, h, 0.0, 0.7, rng);
                d.on(lay(at.x + s * size.x, at.y + size.y + 0.32 * n as f32).turn(PI).z(z - 0.06), |d| { d.lay(&l, 0.0, paint.shade(0.05)); });
            }
        }
        let cut: Vec<Line> = holes.iter().map(|(at, size)| opening(*at, *size, 0.32 * n as f32, rng)).collect();
        d.lay_open(&sheet(half, rng), &cut, z, paint);
    }
    // Ribs of rock between the windows.
    for (x, h) in [(-0.1, 4.6), (low * 3.9, 3.8), (-low * 3.8, 3.2)] {
        let l = needle(0.9, h * rng.range(0.85, 1.1), 0.25 * rng.signed(), 3.0, rng);
        d.on(lay(x, 0.0).z(0.42), |d| rock(d, &l, 0.0, k.dark.shade(-0.24).glow(0.04), 2, rng));
    }
    if mine {
        let (at, size) = holes[1];
        let y = at.y - size.y + 0.1;
        beam(&mut d, vec2(at.x - 2.2, y), vec2(at.x + 2.2, y + 0.06), 0.2, 0.50, k.wood, rng);
        for x in [-1.5, -0.5, 0.5, 1.5] {
            beam(&mut d, vec2(at.x + x, y), vec2(at.x + x, y + 0.75), 0.08, 0.44, k.wood.shade(-0.15), rng);
        }
        beam(&mut d, vec2(at.x - 1.9, y + 0.72), vec2(at.x + 1.9, y + 0.78), 0.08, 0.50, k.wood, rng);
        rungs(&mut d, k, vec2(at.x - 0.9 * low, -0.6), vec2(at.x - 0.6 * low, y + 0.9), 0.5, 0.56, rng);
        lantern(&mut d, lay(at.x + 1.3 * low, at.y + size.y + 0.1).size(1.1).z(0.5), k.iron, k.fire);
    } else if i == 0 {
        cluster(&mut d, lay(-low * 1.9, holes[1].0.y - holes[1].1.y - 0.2).z(0.42), 1.0, 1.2, 5, k.gem.shade(-0.1).glow(0.4), rng);
    }
    Item::new(d, half - 0.6)
}

/// The nearest wall: arches between heavy pillars, dark, so that everything behind them seems to shine.
fn pillars(k: &Inks, rng: &mut Rng, i: usize) -> Item {
    let half = 4.6;
    let mut d = Desk::new(0.03);
    let (at, size) = (vec2(rng.signed() * 0.3, 1.2), vec2(rng.range(2.5, 2.9), rng.range(2.5, 3.0)));
    let tones = [k.dark.shade(-0.30), k.dark.shade(-0.46), k.dark.shade(-0.58)];
    for (n, paint) in tones.into_iter().enumerate() {
        let z = 0.14 * n as f32;
        for _ in 0..3 {
            let (x, h) = (at.x + rng.signed() * size.x * 0.8, rng.range(0.4, 1.0));
            let l = needle(h * 0.28, h, 0.0, 0.8, rng);
            d.on(lay(x, at.y + size.y + 0.30 * n as f32 - 0.1).turn(PI).z(z - 0.05), |d| { d.lay(&l, 0.0, paint.shade(0.05)); });
        }
        d.lay_open(&sheet(half, rng), &[opening(at, size, 0.30 * n as f32, rng)], z, paint.glow(0.05));
    }
    for s in [-1.0, 1.0] {
        for (x, w, h) in [(3.9, 1.1, 5.4), (3.35, 0.7, 2.6)] {
            let l = needle(w, h * rng.range(0.85, 1.15), -s * 0.3 * rng.unit(), 4.0, rng);
            d.on(lay(s * x, 0.0).z(0.36 + 0.12 * (4.0 - x)), |d| rock(d, &l, 0.0, k.dark.shade(-0.40).glow(0.04), 2, rng));
        }
    }
    if i == 1 {
        cluster(&mut d, lay(-3.3, 0.9).turn(-0.3).z(0.62), 0.8, 1.0, 5, k.gem, rng);
    }
    Item::new(d, half - 0.6)
}

/// The roof hangs down in broken slabs, the lowest one far behind the others. Their sides lean, so that
/// no straight seam shows where the next piece begins.
fn ceiling(k: &Inks, rng: &mut Rng, mine: bool, i: usize) -> Item {
    let half = 2.4;
    let mut d = Desk::new(0.03);
    let ground = mix_rgb(k.dark.top, k.black.top, 0.45);
    let tone = |n: usize| Paint::new(mix_rgb(k.black.top, ground, 0.30 + 0.32 * n as f32)).of(Stuff::Crumpled);
    for (n, (y, deep)) in [(0.06, 0.80), (0.75, 0.75), (1.55, 0.65), (2.35, 0.55)].into_iter().enumerate() {
        // One side of every slab hangs lower than the other, and it breaks somewhere in between.
        let end = |s: f32, rng: &mut Rng| vec2(s * (half + rng.range(0.0, 0.3)), y + rng.range(0.0, 0.75));
        let (a, b) = (end(-1.0, rng), end(1.0, rng));
        let mid = vec2(rng.signed() * 1.2, y + 0.05);
        let mut l = fangs(a, mid, 3, deep, rng);
        l.extend(fangs(mid, b, 3, deep, rng).into_iter().skip(1));
        let mut side = |s: f32, y: f32| vec2(s * (half + rng.range(-0.25, 0.7)), y);
        let rest = [b, side(1.0, y + 1.1), side(1.0, y + 2.3), side(1.0, 8.6), side(-1.0, 8.6), side(-1.0, y + 2.4), side(-1.0, y + 1.0), a];
        l.extend(cracked(&rest, 0.9, 0.10, rng).into_iter().skip(1));
        l.pop();
        // Great teeth hang between the slabs.
        for _ in 0..[1, 2, 1, 0][n] {
            let h = rng.range(1.0, 1.9);
            let tooth = needle(h * rng.range(0.24, 0.34), h, 0.12 * rng.signed(), 0.8, rng);
            d.on(lay(rng.signed() * 1.9, y + h * rng.range(0.55, 0.8)).turn(PI).z(0.12 * n as f32 - 0.055), |d| { d.lay(&tooth, 0.0, tone(n).shade(-0.12)); });
        }
        d.lay(&l, 0.12 * n as f32, tone(n).tilt(0.0, -0.12 + 0.1 * (n % 2) as f32));
    }
    let z = 0.50;
    match (i, mine) {
        // A beast from an older time, pressed into the stone.
        (0, _) => {
            ribs(&mut d, lay(-0.6, 2.05).turn(1.35).size(1.3).z(z), 6, k.bone.shade(-0.25));
            skull(&mut d, lay(1.0, 1.7).turn(-0.5).size(0.62).z(z), k.bone.shade(-0.2), k.black);
        }
        (1, true) => {
            beam(&mut d, vec2(-half, 0.95), vec2(half, 1.1), 0.26, z, k.wood.shade(-0.1), rng);
            nails(&mut d, &[(-1.6, 1.0), (0.0, 1.03), (1.6, 1.07)], 0.05, z + 0.06, k.iron);
            chain(&mut d, vec2(0.7, 1.0), vec2(0.75, -0.6), 0.17, z, k.iron);
        }
        (1, false) | (2, _) => {
            // They grow out from behind the slab above them.
            let (x, lean) = (rng.signed(), 0.25 * rng.signed());
            fine(&mut d, 0.010, |d| cluster(d, lay(x, 2.75).turn(PI + lean).z(0.255), 0.9, 2.1, 4, k.gem, rng));
        }
        _ => {
            for _ in 0..3 {
                let (x, y) = (rng.signed() * 1.6, rng.range(1.4, 2.6));
                let l = broken(&blob(rng, 0.5, 0.3, 6, 0.2), 0.3, 0.05, rng);
                d.on(lay(x, y).z(z), |d| rock(d, &l, 0.0, Paint::new(ground).of(Stuff::Crumpled).shade(0.08), 1, rng));
            }
        }
    }
    Item::new(d, half - 0.3)
}

// ============================================================================
// Beside the road
// ============================================================================

/// A few stones that everything grows out of.
pub fn rubble(d: &mut Desk, w: f32, h: f32, n: usize, z: f32, paint: Paint, rng: &mut Rng) {
    for i in 0..n {
        let x = w * ((i as f32 + 0.5) / n as f32 - 0.5) + 0.08 * w * rng.signed();
        let s = h * rng.range(0.55, 1.1);
        let (wide, points) = (s * rng.range(0.7, 1.1), 6 + rng.below(3));
        let l = blob(rng, wide, s * 0.7, points, 0.18);
        let z = z + d.thick * 4.0 * (i % 3) as f32;
        d.on(lay(x, s * 0.25).z(z), |d| rock(d, &l, 0.0, paint.shade(0.05 - 0.09 * (i % 3) as f32), 2, rng));
    }
}

pub fn jewels(k: &Inks, rng: &mut Rng, w: f32, h: f32) -> Item {
    let mut d = Desk::new(0.012 + 0.004 * h.min(2.0));
    let z = d.thick;
    // Small ones need fewer pieces to look rich.
    let many = if h > 1.0 { [7, 4, 3, 4] } else { [5, 3, 2, 2] };
    rubble(&mut d, w * 1.1, h * 0.13, many[3], 0.0, k.dark, rng);
    cluster(&mut d, lay(0.0, 0.0).z(z * 2.0), w, h, many[0], k.gem, rng);
    cluster(&mut d, lay(w * 0.42, 0.0).turn(-0.35).z(z * 16.0), w * 0.5, h * 0.42, many[1], k.gem.shade(-0.2), rng);
    cluster(&mut d, lay(-w * 0.44, 0.0).turn(0.35).z(z * 14.0), w * 0.5, h * 0.36, many[2], k.gem.shade(0.15), rng);
    rubble(&mut d, w * 1.2, h * 0.09, many[3] + 1, z * 22.0, k.dark.shade(-0.2), rng);
    Item::new(d, w * 0.75).hop(1.4)
}

fn stalagmites(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.02);
    needles(&mut d, 2.6, 2.35, 7, k.rock.shade(-0.08), 1.0, rng);
    rubble(&mut d, 2.6, 0.24, 5, 0.75, k.dark, rng);
    Item::new(d, 1.5)
}

fn spikes(k: &Inks, rng: &mut Rng, w: f32, h: f32) -> Item {
    let mut d = Desk::new(0.012);
    needles(&mut d, w, h, 5, k.dark.shade(0.06), 0.4, rng);
    rubble(&mut d, w, 0.1, 3, 0.5, k.dark.shade(-0.15), rng);
    Item::new(d, w * 0.6)
}

/// Stone from above has met stone from below.
fn column(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.022);
    let (w, waist) = (rng.range(0.85, 1.1), rng.range(1.9, 2.6));
    for (n, s) in [1.0f32, 0.74, 0.48].into_iter().enumerate() {
        let mut side = |f: f32| -> Line {
            (0..=11)
                .map(|i| {
                    let y = -1.0 + i as f32 * 0.68;
                    let wide = 0.30 + 0.16 * ((y - waist).abs() / 1.3).powf(1.7);
                    let step = if i % 2 == 0 { 1.10 } else { 0.88 };
                    vec2(f * w * s * wide * step * rng.range(0.92, 1.08) + 0.12 * n as f32, y)
                })
                .collect()
        };
        let (right, left) = (side(1.0), side(-1.0));
        let l = between(&right, &left);
        let paint = [k.rock.shade(-0.18), k.rock.shade(0.0), k.rock.shade(0.12)][n];
        rock(&mut d, &l, 0.13 * n as f32, paint, 1, rng);
    }
    for s in [-1.0, 1.0] {
        let h = rng.range(0.8, 1.7);
        let l = needle(h * 0.34, h, 0.0, 0.8, rng);
        d.on(lay(s * w * 1.05, 0.0).z(0.30), |d| rock(d, &l, 0.0, k.dark, 2, rng));
    }
    if rng.chance(0.6) {
        cluster(&mut d, lay(w * 0.35, waist * 0.8).turn(-0.7).z(0.5), 0.5, 0.65, 4, k.gem, rng);
    }
    rubble(&mut d, w * 2.4, 0.2, 5, 0.5, k.dark, rng);
    Item::new(d, w * 1.3)
}

/// Mushrooms like torn umbrellas: thorns hang from their edge, and it glows under them.
fn mushrooms(k: &Inks, rng: &mut Rng, n: usize, h: f32) -> Item {
    let mut d = Desk::new(0.009 + 0.004 * h);
    let skin = mix_rgb(k.gem.top, k.dark.top, 0.55);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let (x, tall) = (side * t * h * 0.62, h * lerp(1.0, 0.34, t) * rng.range(0.9, 1.05));
        let (lean, w) = (side * t * tall * 0.25 + 0.08 * tall * rng.signed(), tall * rng.range(0.50, 0.66));
        let deep = d.thick * 4.0 * i as f32;
        d.on(lay(x, 0.0).z(deep), |d| {
            let z = d.thick;
            let stem = curve(&[vec2(0.0, -0.3), vec2(lean * 0.1, tall * 0.35), vec2(lean, tall * 0.86)], 4);
            d.lay(&strip(&stem, tall * 0.11, tall * 0.055), 0.0, Paint { low: k.dark.low, ..Paint::new(mix_rgb(k.bone.top, k.gem.top, 0.35)) }.of(Stuff::Bark).glow(0.10));
            d.on(lay(lean, tall * 0.82).turn(-0.25 * side * t).size(w), |d| {
                d.lay(&poly(&[(-0.40, 0.0), (0.0, -0.13), (0.40, 0.0), (0.0, 0.08)]), z * 0.5, k.gem.shade(0.25).glow(0.9));
                let mut l = fangs(vec2(-0.5, -0.02), vec2(0.5, -0.02), 6, 0.20, rng);
                l.extend(poly(&[(0.40, 0.14), (0.20, 0.25), (0.04, 0.46), (-0.10, 0.30), (-0.38, 0.16)]));
                d.lay(&l, z * 2.0, Paint::new(skin).of(Stuff::Crumpled).tilt(-0.2, 0.2).glow(0.08));
                d.lay(&poly(&[(0.44, 0.02), (0.38, 0.13), (0.19, 0.24), (0.04, 0.43), (0.10, 0.10)]), z * 3.2, Paint::new(skin).shade(-0.3).tilt(0.5, 0.0).glow(0.05));
                for (x, y, s) in [(-0.26, 0.10, 1.0), (-0.08, 0.20, 0.8), (0.12, 0.06, 0.9), (0.27, 0.11, 0.6)] {
                    d.lay(&poly(&[(x - 0.05 * s, y), (x, y - 0.03 * s), (x + 0.05 * s, y + 0.01), (x, y + 0.05 * s)]), z * 4.4, k.gem.shade(0.3).glow(0.8));
                }
            });
        });
    }
    let size = h * 0.09;
    rubble(&mut d, h * 0.9, size, 4, 0.1, k.dark, rng);
    Item::new(d, h * 0.5).hop(1.6)
}

/// A web between two needles, and those who live in it.
fn spider(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    for (x, h, w) in [(-1.35, 3.3, 0.95), (1.4, 2.5, 0.85)] {
        let l = needle(w, h * rng.range(0.92, 1.08), 0.25 * f32::signum(x), 1.0, rng);
        d.on(lay(x, 0.0), |d| rock(d, &l, 0.0, k.rock.shade(-0.15), 3, rng));
    }
    let thread = Paint::new(mix_rgb([0.93, 0.93, 0.95], k.rock.top, 0.2)).glow(0.12).of(Stuff::Tissue);
    web(&mut d, vec2(-1.15, 2.75), 2.3, [-1.45, -0.18], 0.10, thread, rng);
    web(&mut d, vec2(1.35, 0.5), 1.3, [2.0, 3.0], 0.12, thread, rng);
    // Somebody was wrapped up here.
    let bag = broken(&poly(&[(-0.20, -0.62), (0.0, -0.78), (0.20, -0.60), (0.25, -0.2), (0.12, 0.12), (-0.10, 0.14), (-0.24, -0.15)]), 0.2, 0.02, rng);
    d.on(lay(-0.15, 1.75).turn(0.12).z(0.20), |d| {
        rock(d, &bag, 0.0, thread.shade(-0.12).of(Stuff::Rough), 2, rng);
        skull(d, lay(0.0, -0.18).size(0.27).z(0.09), k.bone, k.black);
        for y in [-0.55, -0.40, -0.26] {
            d.lay(&strip(&[vec2(-0.22, y), vec2(0.22, y + 0.10)], 0.035, 0.035), 0.12, thread);
        }
    });
    // Eight eyes that wait.
    d.on(lay(0.95, 1.28).z(0.24), |d| {
        for (i, a) in [-0.5f32, 0.1, 0.7, 1.3].into_iter().enumerate() {
            for s in [-1.0, 1.0] {
                let r = 0.62 - 0.05 * i as f32;
                let l = [vec2(s * 0.06, 0.05), vec2(s * r * 0.55, a * 0.28 + 0.30), vec2(s * r, a * 0.45 - 0.12)];
                d.lay(&strip(&l, 0.055, 0.018), 0.0, k.black.shade(0.08));
            }
        }
        d.lay(&poly(&[(-0.17, 0.02), (0.0, -0.10), (0.17, 0.02), (0.20, 0.26), (0.0, 0.44), (-0.20, 0.26)]), 0.03, k.black.shade(0.04));
        d.lay(&poly(&[(-0.10, -0.08), (0.10, -0.08), (0.12, 0.08), (0.0, 0.14), (-0.12, 0.08)]), 0.06, k.black.shade(0.14));
        for (x, y) in [(-0.06, 0.02), (0.06, 0.02), (-0.025, -0.02), (0.025, -0.02)] {
            d.lay(&poly(&[(x - 0.022, y - 0.01), (x + 0.022, y - 0.01), (x, y + 0.03)]), 0.09, k.ember.glow(1.0));
        }
    });
    rubble(&mut d, 3.4, 0.2, 6, 0.2, k.dark, rng);
    Item::new(d, 1.9)
}

/// He sat down here a long time ago.
fn dead(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012);
    let l = needle(1.5, 2.3, 0.2, 0.8, rng);
    rock(&mut d, &l, 0.0, k.rock.shade(-0.12), 3, rng);
    skeleton(&mut d, k, lay(0.05, 0.0).size(1.12).z(0.16), rng);
    sword(&mut d, lay(0.95, -0.12).turn(-0.20).z(0.24), 1.35, k.steel, k.iron);
    chain(&mut d, vec2(-0.25, 1.9), vec2(-0.45, 1.0), 0.11, 0.30, k.iron);
    rubble(&mut d, 2.2, 0.13, 5, 0.30, k.dark, rng);
    Item::new(d, 1.1)
}

/// Somebody who leans on something, about one unit high: skull, ribs, arms and stretched legs.
pub fn skeleton(d: &mut Desk, k: &Inks, place: Lay, rng: &mut Rng) {
    d.on(place, |d| {
        let z = d.thick;
        for (x, y, a, s) in [(0.22, 0.12, -0.25, 0.46), (0.52, 0.04, 0.12, 0.42), (0.16, 0.06, -0.10, 0.46), (0.56, 0.03, -0.06, 0.40)] {
            bone(d, lay(x, y).turn(a).size(s).z(z * 2.0), k.bone.shade(-0.12));
        }
        d.lay(&poly(&[(-0.15, 0.0), (0.13, 0.0), (0.19, 0.15), (0.06, 0.20), (-0.08, 0.20), (-0.20, 0.14)]), z * 3.0, k.bone.shade(-0.2));
        ribs(d, lay(-0.02, 0.16).turn(0.06 * rng.signed()).size(0.50).z(z), 5, k.bone);
        for (x, y, a, s) in [(-0.27, 0.46, 1.25, 0.32), (-0.27, 0.19, 1.9, 0.30), (0.22, 0.46, 1.9, 0.32), (0.31, 0.22, 0.9, 0.28)] {
            bone(d, lay(x, y).turn(a).size(s).z(z * 5.0), k.bone.shade(0.02));
        }
        skull(d, lay(0.03, 0.66).turn(-0.22 + 0.2 * rng.signed()).size(0.29).z(z * 6.0), k.bone, k.black);
    });
}

/// Ribs and the skull of something huge.
fn carcass(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.02);
    let pale = k.bone.shade(-0.08);
    for i in 0..6 {
        let t = i as f32 / 5.0;
        let (x, h) = (-1.5 + 2.5 * t, 2.5 * (1.0 - 0.45 * (t - 0.35).abs()) * rng.range(0.92, 1.05));
        horn(&mut d, &[vec2(x, -0.5), vec2(x - 0.42, h * 0.45), vec2(x + 0.10, h * 0.92), vec2(x + 0.75, h)], 0.20, 0.06 * (i % 3) as f32, pale.shade(-0.14 * (i % 3) as f32));
    }
    beast_skull(&mut d, lay(1.75, -0.05).size(1.25).z(0.24), k, k.gem);
    rubble(&mut d, 4.2, 0.2, 7, 0.22, k.dark, rng);
    Item::new(d, 2.2)
}

/// The skull of a dragon from the side: it looks to the right and lies on its jaw; 1.5 units long.
pub fn beast_skull(d: &mut Desk, place: Lay, k: &Inks, eye: Paint) {
    d.on(place, |d| {
        let z = d.thick;
        for (a, h) in [(0.0f32, 1.0f32), (-0.10, 0.74)] {
            horn(d, &[vec2(-0.42, 0.55 + a), vec2(-0.72, 0.78 + a), vec2(-0.95 * h, 0.80 + a), vec2(-1.25 * h, 1.14 * h)], 0.17, z, k.bone.shade(-0.28));
        }
        // The lower jaw first, then the head on top of it.
        d.lay(&poly(&[(-0.48, 0.10), (-0.20, 0.0), (0.72, 0.02), (0.90, 0.16), (0.78, 0.17), (0.72, 0.10), (0.62, 0.19), (0.54, 0.10), (0.44, 0.20), (0.36, 0.10), (0.26, 0.20), (0.14, 0.12), (-0.18, 0.18), (-0.38, 0.34)]), z * 2.0, k.bone.shade(-0.2));
        // Along the teeth from the back to the nose, then over the brow back to the neck.
        let teeth = [(-0.52, 0.36), (-0.30, 0.22), (-0.06, 0.30), (0.10, 0.26), (0.17, 0.13), (0.24, 0.27), (0.36, 0.28), (0.43, 0.15), (0.50, 0.28), (0.62, 0.28), (0.68, 0.16), (0.74, 0.28), (0.88, 0.25), (0.98, 0.10)];
        let brow = [(1.02, 0.36), (0.92, 0.50), (0.60, 0.56), (0.34, 0.66), (0.20, 0.82), (0.02, 0.74), (-0.20, 0.88), (-0.34, 0.70), (-0.56, 0.62)];
        let head = poly(&[&teeth[..], &brow[..]].concat());
        d.lay(&head, z * 3.0, k.bone);
        d.lay(&part(&head, vec2(0.0, 0.47), vec2(-0.05, -1.0)), z * 4.0, k.bone.shade(-0.15).tilt(0.1, -0.5));
        d.lay(&poly(&[(-0.14, 0.50), (0.02, 0.42), (0.24, 0.50), (0.14, 0.64), (-0.04, 0.66)]), z * 5.0, k.black);
        d.lay(&poly(&[(-0.02, 0.50), (0.16, 0.53), (0.05, 0.59)]), z * 6.0, eye.glow(0.9));
        d.lay(&poly(&[(0.74, 0.40), (0.88, 0.36), (0.86, 0.45)]), z * 5.0, k.black);
        d.lay(&poly(&[(-0.44, 0.42), (-0.28, 0.36), (-0.22, 0.52), (-0.38, 0.58)]), z * 5.0, k.black.shade(0.1));
    });
}

// ============================================================================
// What miners left
// ============================================================================

/// Two posts and a lintel under the rock, with a lantern.
fn support(k: &Inks, rng: &mut Rng, light: [f32; 3]) -> Item {
    let mut d = Desk::new(0.016);
    let w = rng.range(1.45, 1.8);
    let wood = k.wood;
    // Boards that hold back the loose stone.
    for i in 0..7 {
        let (x, wide) = (lerp(-w * 0.92, w * 0.92, i as f32 / 6.0) + 0.05 * rng.signed(), rng.range(0.36, 0.46));
        beam(&mut d, vec2(x, 3.35), vec2(x + 0.06 * rng.signed(), 6.4), wide, 0.0, wood.shade(-0.36 - 0.06 * (i % 2) as f32), rng);
    }
    for s in [-1.0, 1.0] {
        beam(&mut d, vec2(s * (w + 0.14), -0.9), vec2(s * w, 6.4), 0.32, 0.07, wood.shade(-0.06), rng);
        beam(&mut d, vec2(s * w, 2.35), vec2(s * (w - 0.95), 3.42), 0.17, 0.12, wood.shade(-0.16), rng);
        d.lay(&poly(&[(s * (w - 0.30), 0.55), (s * (w + 0.42), 0.48), (s * (w + 0.42), 0.66), (s * (w - 0.30), 0.74)]), 0.13, k.iron);
        nails(&mut d, &[(s * (w - 0.08), 0.63), (s * (w + 0.22), 0.59)], 0.035, 0.16, k.iron);
    }
    let sag = 0.05 * rng.signed();
    beam(&mut d, vec2(-w - 0.55, 3.45 - sag), vec2(w + 0.55, 3.45 + sag), 0.36, 0.17, wood.shade(0.04), rng);
    for s in [-1.0, 1.0] {
        nails(&mut d, &[(s * w - 0.09, 3.52), (s * w + 0.09, 3.40)], 0.042, 0.22, k.iron);
    }
    let x = w * 0.45 * rng.signed();
    chain(&mut d, vec2(x, 3.3), vec2(x, 2.95), 0.09, 0.24, k.iron);
    lantern(&mut d, lay(x, 2.96).size(0.95).z(0.24), k.iron, k.fire);
    if rng.chance(0.5) {
        web(&mut d, vec2(w * 0.92, 3.28), 0.95, [-PI, -PI * 0.52], 0.20, k.bone.glow(0.08).of(Stuff::Tissue), rng);
    }
    pick(&mut d, lay(-w * 0.82, 0.0).turn(-0.20).z(0.22), 1.25, k);
    rubble(&mut d, w * 2.3, 0.15, 6, 0.18, k.dark, rng);
    Item::new(d, w + 0.4).gap(2.4).lamp(x, 2.65, 6.5, light)
}

/// A pickaxe that stands on its shaft.
fn pick(d: &mut Desk, place: Lay, long: f32, k: &Inks) {
    d.on(place, |d| {
        d.lay(&poly(&[(-0.035, 0.0), (0.035, 0.0), (0.03, long), (-0.03, long)]), 0.0, k.wood.shade(0.18));
        d.lay(&poly(&[(-0.42, long - 0.20), (-0.18, long - 0.06), (0.18, long - 0.06), (0.42, long - 0.20), (0.20, long + 0.05), (-0.20, long + 0.05)]), d.thick * 1.4, k.steel.shade(-0.15));
    });
}

fn rungs(d: &mut Desk, k: &Inks, a: Vec2, b: Vec2, w: f32, z: f32, rng: &mut Rng) {
    let way = (b - a).normalized();
    let side = vec2(way.y, -way.x) * (w * 0.5);
    let n = ((b - a).length() / 0.42) as usize;
    for i in 1..n {
        let p = a + (b - a) * (i as f32 / n as f32);
        // One of them broke under somebody.
        if i == n / 2 + 1 {
            beam(d, p - side * 1.1, p - side * 0.2 - vec2(0.0, 0.12), 0.07, z, k.wood.shade(0.1), rng);
        } else {
            beam(d, p - side * 1.15, p + side * 1.15 + vec2(0.0, 0.03 * rng.signed()), 0.075, z, k.wood.shade(0.1), rng);
        }
    }
    for s in [-1.0, 1.0] {
        beam(d, a + side * s, b + side * s, 0.10, z + d.thick * 2.0, k.wood, rng);
    }
}

fn ladder(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.015);
    let l = needle(1.9, 4.4, 0.2, 1.0, rng);
    rock(&mut d, &l, 0.0, k.rock.shade(-0.2), 3, rng);
    rungs(&mut d, k, vec2(-0.45, -0.5), vec2(0.25, 6.3), 0.62, 0.16, rng);
    d.lay(&rope(vec2(0.95, 6.3), vec2(0.95, 1.5), 0.0, 0.045), 0.18, k.wood.shade(0.3).of(Stuff::Strips));
    d.on(lay(0.95, 0.95).z(0.20), |d| {
        let z = d.thick;
        d.lay(&poly(&[(-0.24, 0.0), (0.24, 0.0), (0.31, 0.48), (-0.31, 0.48)]), 0.0, k.wood.shade(-0.05));
        d.lay(&poly(&[(-0.27, 0.10), (0.27, 0.10), (0.28, 0.17), (-0.28, 0.17)]), z, k.iron);
        d.lay(&poly(&[(-0.31, 0.36), (0.31, 0.36), (0.32, 0.43), (-0.32, 0.43)]), z, k.iron);
        d.lay(&strip(&[vec2(-0.29, 0.46), vec2(0.0, 0.66), vec2(0.29, 0.46)], 0.035, 0.035), z, k.iron);
        for (x, s) in [(-0.13, 1.0), (0.12, 0.8)] {
            crystal(d, lay(x, 0.40).turn(-x).z(-0.02), 0.13 * s, 0.34 * s, k.gem);
        }
    });
    rubble(&mut d, 2.4, 0.2, 5, 0.24, k.dark, rng);
    Item::new(d, 1.3)
}

/// A wheel that still turns, although nobody is left who pulls the rope.
fn winch(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.016);
    for s in [-1.0, 1.0] {
        beam(&mut d, vec2(s * 1.35, -0.8), vec2(s * 0.16, 3.0), 0.24, 0.0, k.wood.shade(-0.18), rng);
    }
    beam(&mut d, vec2(-0.95, 0.95), vec2(0.95, 0.95), 0.16, 0.05, k.wood.shade(-0.05), rng);
    d.lay(&rope(vec2(1.02, 2.4), vec2(1.02, -0.4), 0.0, 0.05), 0.05, k.wood.shade(0.3).of(Stuff::Strips));
    rubble(&mut d, 3.0, 0.24, 6, 0.10, k.dark, rng);
    let mut w = Desk::new(0.016);
    let rim: Line = (0..20).map(|i| Vec2::angled(i as f32 / 20.0 * TAU) * if i % 2 == 0 { 1.10 } else { 1.04 }).collect();
    w.lay_open(&rim, &[disc(0.86, 16)], 0.0, k.wood);
    for i in 0..4 {
        let v = Vec2::angled(i as f32 / 4.0 * PI);
        beam(&mut w, v * -0.98, v * 0.98, 0.11, 0.03 + 0.02 * (i % 2) as f32, k.wood.shade(0.06), rng);
    }
    for i in 0..10 {
        let v = Vec2::angled((i as f32 + 0.5) / 10.0 * TAU);
        beam(&mut w, v * 0.98, v * 1.26, 0.09, -0.03, k.wood.shade(-0.1), rng);
    }
    w.lay(&disc(0.22, 8), 0.10, k.iron);
    w.lay(&disc(0.09, 6), 0.13, k.iron.shade(0.3));
    Item::new(d, 1.5).turning(w.done(), 0.0, 2.45, 0.14, 0.45)
}

/// What they dug out and never took away.
fn heap(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.016);
    for (n, (w, h)) in [(2.7f32, 1.5f32), (2.3, 1.0), (1.7, 0.55)].into_iter().enumerate() {
        let l: Line = (0..=10).map(|i| {
            let t = i as f32 / 10.0;
            vec2(lerp(w * 0.5, -w * 0.5, t), h * (t * PI).sin().max(0.0).powf(0.8) * rng.range(0.82, 1.1))
        }).collect();
        let l = hang(cracked(&l, 0.16, 0.06, rng), -0.7);
        rock(&mut d, &l, 0.16 * n as f32, k.dark.shade(0.02 - 0.12 * n as f32), 2, rng);
    }
    for i in 0..7 {
        let (x, y) = (rng.signed() * 1.0, 0.18 + 0.12 * (i % 4) as f32);
        crystal(&mut d, lay(x, y).turn(rng.signed() * 1.2).z(0.20 + 0.16 * (i % 2) as f32), 0.13, rng.range(0.24, 0.42), k.gem.shade(rng.range(-0.2, 0.2)));
    }
    pick(&mut d, lay(0.75, 0.35).turn(-0.42).z(0.36), 1.35, k);
    pick(&mut d, lay(-0.55, 0.5).turn(0.30).z(0.12), 1.4, k);
    Item::new(d, 1.5)
}

/// A box of ore that nobody came back for.
fn chest(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.011);
    for i in 0..3 {
        let l = blob(rng, 0.17, 0.14, 6, 0.2);
        d.on(lay(-0.22 + 0.22 * i as f32, 0.60 + 0.04 * (i % 2) as f32), |d| rock(d, &l, 0.0, k.dark, 1, rng));
    }
    crystal(&mut d, lay(0.12, 0.52).turn(-0.3), 0.12, 0.36, k.gem);
    for i in 0..3 {
        beam(&mut d, vec2(-0.42, 0.10 + 0.20 * i as f32), vec2(0.42, 0.10 + 0.20 * i as f32), 0.185, 0.06, k.wood.shade(-0.08 * (i % 2) as f32), rng);
    }
    for x in [-0.36, 0.36] {
        beam(&mut d, vec2(x, -0.08), vec2(x, 0.62), 0.11, 0.10, k.wood.shade(0.08), rng);
    }
    beam(&mut d, vec2(-0.32, 0.06), vec2(0.32, 0.54), 0.09, 0.13, k.wood.shade(0.02), rng);
    nails(&mut d, &[(-0.36, 0.1), (-0.36, 0.5), (0.36, 0.1), (0.36, 0.5)], 0.022, 0.14, k.iron);
    Item::new(d, 0.55)
}

/// Rails that lead into a wall, and a lamp somebody dropped.
fn sleepers(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010);
    for (x, a) in [(-0.7, 1.35), (-0.1, 1.75), (0.55, 1.42)] {
        let v = Vec2::angled(a);
        beam(&mut d, vec2(x, -0.2), vec2(x, -0.2) + v * 0.95, 0.15, 0.0, k.wood.shade(-0.1), rng);
    }
    d.lay(&strip(&[vec2(-1.0, 0.30), vec2(0.2, 0.42), vec2(0.95, 0.72)], 0.07, 0.07), 0.05, k.iron.shade(0.1));
    d.lay(&strip(&[vec2(-1.0, 0.36), vec2(0.2, 0.48), vec2(0.95, 0.78)], 0.03, 0.03), 0.07, k.steel);
    rubble(&mut d, 1.9, 0.13, 5, 0.09, k.dark, rng);
    Item::new(d, 1.0)
}

fn bones(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.009);
    for i in 0..6 {
        bone(&mut d, lay(rng.signed() * 0.34, 0.08 + 0.05 * i as f32).turn(rng.signed() * 0.6).size(rng.range(0.42, 0.62)).z(0.03 * i as f32), k.bone.shade(-0.06 * (i % 3) as f32));
    }
    for (x, y, s) in [(-0.22, 0.02, 0.33), (0.26, 0.04, 0.28), (0.02, 0.30, 0.31)] {
        skull(&mut d, lay(x, y).turn(rng.signed() * 0.3).size(s).z(0.20 + y * 0.1), k.bone, k.black);
    }
    Item::new(d, 0.6)
}

// ============================================================================
// Hanging in front of everything
// ============================================================================

/// Teeth that grow down from above.
fn icicles(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.022);
    for i in 0..5 {
        let h = [4.6, 3.9, 4.2, 3.5, 3.7][i] * rng.range(0.92, 1.04);
        let l = needle(h * 0.17, h, 0.1 * rng.signed(), 0.3, rng);
        d.on(lay([0.0, -0.55, 0.5, -0.95, 0.95][i], 3.0).turn(PI).z(0.07 * i as f32), |d| rock(d, &l, 0.0, k.black.shade(0.10 - 0.03 * i as f32), 1, rng));
    }
    Item::new(d, 1.3)
}

fn hook(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012);
    let low = -rng.range(1.2, 1.9);
    let iron = k.black.shade(0.12);
    chain(&mut d, vec2(0.0, 3.0), vec2(0.0, low), 0.30, 0.0, iron);
    let way = curve(&[vec2(0.0, low + 0.05), vec2(0.02, low - 0.2), vec2(0.17, low - 0.36), vec2(0.30, low - 0.20), vec2(0.25, low - 0.06)], 3);
    d.lay(&strip(&way, 0.09, 0.03), 0.04, iron);
    let x = rng.range(0.4, 0.8);
    chain(&mut d, vec2(x, 3.0), vec2(x, low * 0.3), 0.26, 0.05, iron);
    Item::new(d, 0.7)
}

fn roots(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014);
    for i in 0..6 {
        let (x, long) = ((i as f32 - 2.5) * 0.28, rng.range(3.4, 5.1));
        let l: Line = (0..=5).map(|j| {
            let t = j as f32 / 5.0;
            vec2(x * (1.0 + t) + 0.22 * rng.signed() * t, 3.0 - long * t)
        }).collect();
        d.lay(&strip(&curve(&l, 2), 0.20, 0.015), 0.04 * i as f32, k.black.shade(0.04 * (i % 3) as f32).of(Stuff::Bark));
        let p = l[3];
        d.lay(&strip(&[p, p + vec2(0.35 * rng.signed(), -0.55)], 0.07, 0.01), 0.04 * i as f32, k.black.of(Stuff::Bark));
    }
    Item::new(d, 1.2)
}

/// A cage of iron on a chain. Nobody let him out.
fn gibbet(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.013);
    let (iron, low) = (k.black.shade(0.10), -2.2);
    chain(&mut d, vec2(0.0, 3.0), vec2(0.0, low + 1.62), 0.30, 0.0, iron);
    // It has hung there for so long that it hangs askew.
    d.on(lay(0.0, low).turn(0.10 * rng.signed()), |d| {
        ribs(d, lay(0.0, 0.42).size(0.55).z(0.0), 4, k.bone.shade(-0.45));
        skull(d, lay(0.05, 0.92).turn(-0.3).size(0.30).z(0.05), k.bone.shade(-0.4), k.black);
        for x in [-0.42, -0.21, 0.0, 0.21, 0.42] {
            let l = curve(&[vec2(x * 0.5, 0.0), vec2(x, 0.35), vec2(x, 0.95), vec2(x * 0.15, 1.55)], 3);
            d.lay(&strip(&l, 0.05, 0.05), 0.12, iron);
        }
        for (y, w) in [(0.30, 0.95), (0.98, 0.92)] {
            d.lay(&poly(&[(-w * 0.5, y), (0.0, y - 0.05), (w * 0.5, y), (w * 0.5, y + 0.07), (0.0, y + 0.02), (-w * 0.5, y + 0.07)]), 0.15, iron.shade(0.06));
        }
        d.lay(&poly(&[(-0.24, -0.05), (0.24, -0.05), (0.20, 0.05), (-0.20, 0.05)]), 0.15, iron);
    });
    Item::new(d, 0.6)
}
