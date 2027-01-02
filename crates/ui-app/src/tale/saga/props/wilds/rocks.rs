//! Rock and ice: towering cliffs, needles, boulders, and the avalanche that hunts him.

use std::f32::consts::TAU;

use egui::{Vec2, vec2};

use super::finds::{ladder, twigs};
use super::shapes::{Rock, Tray, cover, crooked, fine, icicles, pillar, rock, rope, skull, sliver, stag, sunk};
use super::trees::{Hanging, bent_pine, far_spruce, toadstools};
use super::water::strands;
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::saga::air::Hues;
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Desk, Line, Paint, Stuff, blob, curve, lay, poly, strip};
use crate::tale::saga::props::Item;

/// What makes one stretch of cliff different from the next.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dress {
    Bare,
    Pines,
    Fall,
    Ladder,
    Nest,
    /// A hole in the rock, and something looks out of it.
    Den,
}

/// A stretch of cliff, `half` metres to both sides and `high` metres high: three ranks of torn pillars, each nearer
/// and lower than the one behind it. It goes far down, because the road next to it may be steep.
pub fn cliff(t: &Tray, half: f32, high: f32, row: usize, dress: Dress, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.030);
    let mut tops: Vec<(Vec2, f32, f32)> = Vec::new();
    let steep = rng.signed();
    for (rank, (count, k)) in [(4usize, 1.0f32), (4, 0.70), (3, 0.40)].into_iter().enumerate() {
        for i in 0..count {
            let f = (i as f32 + 0.5) / count as f32;
            let w = 2.0 * half / count as f32 * rng.range(1.15, 1.45);
            let x = lerp(-half, half, f) + 0.10 * w * rng.signed();
            let h = high * k * (rng.range(0.78, 1.02) + 0.16 * steep * (f - 0.5));
            let z = -0.90 + 0.62 * rank as f32 + 0.20 * (i % 2) as f32;
            let tone = &t.strata[(rank + row).min(3)];
            let s = Rock { w, h, blunt: rng.range(0.30, 0.80), lean: rng.signed(), foot: 4.2 };
            let top = (t.winter || rng.chance(0.40)).then(|| t.cap());
            // Pleats everywhere, and between them a few blunt blocks.
            d.on(lay(x, 0.0).z(z), |d| if (i + rank) % 4 == 3 { rock(d, s, tone, top, rng) } else { pillar(d, s, tone, top, rng) });
            tops.push((vec2(x, h), w, z));
        }
    }
    let on = |rank: usize, i: usize| tops[[0, 4, 8][rank] + i];
    match dress {
        Dress::Bare => {}
        Dress::Pines => {
            for (rank, i, h) in [(1usize, 1usize, 1.6f32), (1, 3, 1.2), (2, 0, 1.5)] {
                let (p, w, z) = on(rank, i);
                let tree = if i == 3 { bent_pine(t, h, false, rng) } else { far_spruce(t, h, h * 0.44, rng) };
                d.glue(&tree.model, lay(p.x - w * 0.08, p.y - 0.25).z(z - 0.12));
            }
        }
        Dress::Fall => {
            let (p, _, z) = on(1, 1);
            let x = p.x + half * 0.22;
            strands(&mut d, t, [x, high * 0.86, 0.34], [x + 0.10, 0.1, 0.62], z - 0.16, 7, rng);
        }
        Dress::Ladder => {
            let (p, _, z) = on(1, 2);
            ladder(&mut d, t, vec2(p.x, p.y + 0.05), vec2(p.x + 0.12, -0.3), z + 0.32, rng);
        }
        Dress::Nest => {
            let (p, w, z) = on(1, 1);
            d.on(lay(p.x, p.y - 0.10).z(z + 0.12), |d| {
                twigs(d, t, w * 0.42, 0.42, 16, rng);
                d.on(lay(w * 0.22, 0.42).turn(-0.4).z(0.16), |d| skull(d, t));
            });
            for i in 0..4 {
                let at = vec2(p.x + w * rng.range(-0.4, 0.4), p.y - 0.12);
                bone(&mut d, t, at, at - vec2(0.16 * rng.signed(), rng.range(0.4, 0.8)), z + 0.20 + 0.01 * i as f32, rng);
            }
        }
        Dress::Den => {
            let (p, w, z) = on(1, 2);
            den(&mut d, t, vec2(p.x - w * 0.05, p.y * 0.62), w * 0.62, z + 0.16, rng);
        }
    }
    let often = match dress {
        Dress::Bare => 1.2,
        Dress::Pines => 1.0,
        Dress::Fall => 0.7,
        Dress::Ladder | Dress::Den => 0.35,
        Dress::Nest => 0.45,
    };
    Item::new(d, half).often(often).sink(0.3).hop(0.0)
}

/// A long bone from `a` to `b`.
fn bone(d: &mut Desk, t: &Tray, a: Vec2, b: Vec2, z: f32, rng: &mut Rng) {
    let dir = (b - a).normalized();
    let side = vec2(-dir.y, dir.x) * 0.032;
    let mut line = vec![a - side * 1.7, a - dir * 0.05 - side * 0.4, a + side * 1.6, a + dir * 0.09 + side * 0.7];
    line.extend([b - dir * 0.09 + side * 0.7, b + side * 1.6, b + dir * 0.05 + side * 0.3, b - side * 1.7, b - dir * 0.09 - side * 0.7, a + dir * 0.09 - side * 0.7]);
    fine(d, 0.008, |d| {
        d.lay(&line, z, t.bone.shade(-0.12 * rng.unit()));
    });
}

/// A cave like a mouth: flat below, a broken roof with teeth of stone, cut through three sheets. Two slits shine in it.
pub fn den(d: &mut Desk, t: &Tray, at: Vec2, w: f32, z: f32, rng: &mut Rng) {
    let lean = 0.16 * rng.signed();
    for (i, k) in [1.0f32, 0.82, 0.64].into_iter().enumerate() {
        let n = 10;
        let mut line = vec![at + vec2(-w * 0.52 * k, -w * 0.20), at + vec2(w * 0.54 * k, -w * 0.20)];
        for j in 0..=n {
            let u = lerp(1.0, -1.0, j as f32 / n as f32);
            // The roof is highest beside the middle; every second point hangs down.
            let roof = (1.0 - (u - lean) * (u - lean) * 0.80).max(0.0).sqrt() * if j % 2 == 1 && i > 0 { rng.range(0.52, 0.76) } else { rng.range(0.88, 1.10) };
            line.push(at + vec2(u * w * 0.50 * k, w * (0.46 * k * roof - 0.16)));
        }
        d.lay(&line, z + 0.03 * i as f32, if i == 2 { t.hole } else { t.strata[3][2].shade(-0.20 * (i + 1) as f32).of(Stuff::Crumpled) });
    }
    for s in [-1.0f32, 1.0] {
        let p = at + vec2(s * w * 0.075 + lean * w * 0.2, -w * 0.02);
        fine(d, 0.005, |d| {
            d.lay(&[p + vec2(-s * 0.045, -0.040), p + vec2(s * 0.075, 0.040), p + vec2(-s * 0.02, 0.022)], z + 0.09, t.ember);
        });
    }
}

/// Sharp needles of rock, the tallest `h` metres high.
pub fn needles(t: &Tray, h: f32, tone: usize, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.022);
    let w = h * 0.24;
    for (i, (x, k, lean)) in [(-0.55f32, 0.62f32, 0.10f32), (0.60, 0.70, -0.08), (0.05, 1.0, 0.03), (-1.05, 0.34, 0.20), (0.98, 0.40, -0.18), (0.34, 0.48, -0.06), (-0.22, 0.36, 0.08)].into_iter().enumerate() {
        let high = h * k * rng.range(0.88, 1.08);
        let s = Rock { w: w * lerp(0.72, 1.0, k) * rng.range(0.85, 1.15), h: high, blunt: 0.10, lean: 0.5 * rng.signed(), foot: 0.35 };
        d.on(lay(x * w, 0.0).turn(lean + 0.04 * rng.signed()).z(0.16 * i as f32), |d| rock(d, s, &t.strata[(tone + i % 2).min(3)], (i % 2 == 0).then(|| t.cap()), rng));
    }
    Item::new(d, w * 1.25).gap(1.8)
}

/// Boulders that lie on each other, the largest `h` metres high.
pub fn boulders(t: &Tray, h: f32, count: usize, rng: &mut Rng) -> Item {
    let mut d = Desk::new((0.014 + h * 0.006).min(0.022));
    let lie = [(0.0f32, 1.0f32, 1.35f32), (-0.95, 0.62, 1.0), (0.92, 0.72, 0.95), (0.30, 0.46, 0.80), (-0.42, 0.36, 0.70), (1.35, 0.30, 0.52)];
    for (i, (x, k, w)) in lie.into_iter().enumerate().take(count) {
        let s = Rock::new(h * w * rng.range(0.88, 1.12), h * k * rng.range(0.88, 1.10), rng.range(0.36, 0.62), 0.8 * rng.signed());
        d.on(lay(x * h, 0.0).turn(0.08 * rng.signed()).z(0.15 * i as f32), |d| rock(d, s, &t.strata[1 + i % 2], (i != 1).then(|| t.cap()), rng));
    }
    Item::new(d, h * if count > 3 { 1.3 } else { 0.9 }).gap(1.4)
}

/// A stone that was put up long before anybody lived here. No signs on it, but somebody still brings bones and candles.
pub fn menhir(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let w = h * 0.40;
    let s = Rock { w, h, blunt: 0.50, lean: 0.35, foot: 0.3 };
    d.on(lay(0.0, 0.0).turn(-0.07), |d| {
        rock(d, s, &t.stone, Some(t.cap()), rng);
        // The frost has split it, and a rope holds it together.
        d.lay(&poly(&[(w * 0.10, h * 0.97), (w * 0.03, h * 0.82), (w * 0.12, h * 0.70), (w * 0.01, h * 0.52), (w * 0.04, h * 0.68), (-w * 0.06, h * 0.80), (w * 0.02, h * 0.95)]), 0.105, t.stone[2].shade(-0.50));
        for y in [0.42f32, 0.455] {
            rope(d, vec2(-w * 0.47, h * (y + 0.015)), vec2(w * 0.48, h * (y - 0.01)), 0.05, 0.062, 0.115 + 0.4 * (y - 0.42), t.rope);
        }
        for (i, x) in [-0.32f32, -0.12, 0.10, 0.31].into_iter().enumerate() {
            let at = vec2(x * w, h * (0.41 - 0.02 * (1.0 - x.abs())));
            bone(d, t, at, at - vec2(0.05 * rng.signed(), rng.range(0.28, 0.46)), 0.150 + 0.012 * (i % 2) as f32, rng);
        }
    });
    for (i, x) in [-0.80f32, -0.52, 0.62, 0.95, 0.10].into_iter().enumerate() {
        let s = Rock::new(w * 0.36, h * rng.range(0.09, 0.15), 0.6, 0.3 * rng.signed());
        d.on(lay(x * w, 0.0).z(0.16 + 0.03 * i as f32), |d| rock(d, s, &t.strata[2], None, rng));
    }
    for (x, high) in [(-0.34f32, 0.20f32), (-0.22, 0.13), (0.36, 0.17)] {
        let x = x * w;
        fine(&mut d, 0.007, |d| {
            d.lay(&poly(&[(x - 0.035, -0.02), (x + 0.035, -0.02), (x + 0.030, high), (x - 0.028, high + 0.02)]), 0.32, t.bone);
            d.lay(&poly(&[(x - 0.026, high + 0.02), (x + 0.024, high + 0.03), (x + 0.004, high + 0.15)]), 0.335, t.ember);
        });
    }
    Item::new(d, w * 0.9).gap(3.0).often(0.35).lamp(0.0, 0.35, 2.6, t.warm.map(|c| c * 1.1))
}

/// Flat stones that travellers put on top of each other; a stick with a rag stands in it.
pub fn cairn(t: &Tray, h: f32, rag: bool, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014);
    if rag {
        let l = strip(&[vec2(0.02, h * 0.4), vec2(0.05, h * 1.0), vec2(0.02, h * 1.62)], h * 0.040, h * 0.022);
        d.lay(&l, -0.03, t.wood[1].of(Stuff::Bark));
        d.on(lay(h * 0.14, h * 1.55).z(-0.01), |d| super::shapes::rag(d, h * 0.26, h * 0.42, 0.0, t.cloth, rng));
    }
    let n = 8;
    let mut y = -0.06;
    for i in 0..n {
        let k = i as f32 / n as f32;
        let (w, thick) = (h * lerp(0.98, 0.24, k) * rng.range(0.86, 1.12), h * lerp(0.17, 0.10, k) * rng.range(0.85, 1.15));
        let x = h * 0.05 * rng.signed();
        let l = poly(&[(-0.42 * w, 0.0), (0.38 * w, thick * 0.06), (0.52 * w, thick * 0.45), (0.40 * w, thick * 1.02), (-0.10 * w, thick * 1.10), (-0.44 * w, thick * 0.92), (-0.52 * w, thick * 0.40)]);
        let p = t.stone[if i % 2 == 0 { 1 } else { 0 }].shade(0.10 * rng.signed());
        d.on(lay(x, y).turn(0.07 * rng.signed()).z(0.02 + 0.035 * (i % 3) as f32), |d| {
            d.lay(&l, 0.0, sunk(p, 0.25).of(Stuff::Crumpled));
            d.lay(&poly(&[(0.05 * w, thick * 0.10), (0.36 * w, thick * 0.12), (0.47 * w, thick * 0.45), (0.36 * w, thick * 0.92), (0.12 * w, thick * 0.98)]), 0.022, t.stone[2].shade(0.08).of(Stuff::Crumpled).tilt(0.45, 0.0));
        });
        if t.winter || i == n - 1 || i == 2 {
            cover(&mut d, &[vec2(x - 0.40 * w, y + thick * 0.95), vec2(x, y + thick * 1.10), vec2(x + 0.36 * w, y + thick * 1.0)], thick * 0.55, 0.12, t.cap(), rng);
        }
        y += thick * 0.96;
    }
    Item::new(d, h * 0.62).gap(2.0).often(0.7)
}

/// Splinters of rock beside the road.
pub fn shards(t: &Tray, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012);
    for (i, (x, k, a)) in [(-0.55f32, 0.62f32, 0.42f32), (0.52, 0.72, -0.36), (0.0, 1.0, 0.05), (-0.95, 0.34, 0.65), (0.95, 0.38, -0.60)].into_iter().enumerate() {
        let s = Rock::new(h * 0.34, h * k * rng.range(0.85, 1.12), 0.12, 0.6 * rng.signed());
        d.on(lay(x * h * 0.7, 0.0).turn(a * 0.8).z(0.05 * i as f32), |d| rock(d, s, &t.strata[1 + i % 3], (t.winter && i == 2).then_some(t.snow), rng));
    }
    Item::new(d, h * 0.8).gap(1.4)
}

/// Bones that lie beside the road: ribs, a skull, a sword that did not help.
pub fn bones(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010);
    let s = Rock::new(0.9, 0.34, 0.6, 0.0);
    d.on(lay(0.20, 0.0), |d| rock(d, s, &t.strata[2], Some(t.cap()), rng));
    for i in 0..5 {
        let (x, k) = (-0.50 + 0.15 * i as f32, 1.0 - 0.13 * (i as f32 - 1.5).abs());
        let way = [vec2(x, -0.05), vec2(x - 0.10, 0.30 * k), vec2(x + 0.02, 0.56 * k), vec2(x + 0.20, 0.62 * k)];
        d.lay(&strip(&way, 0.055, 0.018), 0.10 + 0.022 * i as f32, sunk(t.bone, 0.25).shade(-0.08 * (i % 2) as f32));
    }
    d.lay(&strip(&[vec2(-0.72, 0.03), vec2(-0.30, 0.09), vec2(0.18, 0.04)], 0.10, 0.06), 0.22, t.bone.shade(-0.14));
    d.on(lay(0.46, 0.20).turn(-0.35).z(0.24), |d| skull(d, t));
    d.on(lay(-0.62, -0.05).turn(0.38).z(0.06), |d| sword(d, t, 1.05));
    bone(&mut d, t, vec2(0.05, 0.02), vec2(0.36, 0.10), 0.26, rng);
    Item::new(d, 0.85).gap(2.6).often(0.5)
}

/// A sword that stands with its point in y = 0, `h` high.
pub fn sword(d: &mut Desk, t: &Tray, h: f32) {
    let w = 0.030;
    fine(d, 0.007, |d| {
        d.lay(&poly(&[(-w, 0.0), (0.0, -0.06), (0.0, h * 0.74), (-w, h * 0.74)]), 0.0, t.iron.shade(0.62).tilt(-0.4, 0.0));
        d.lay(&poly(&[(0.0, -0.06), (w, 0.02), (w, h * 0.30), (w * 0.4, h * 0.33), (w, h * 0.37), (w, h * 0.74), (0.0, h * 0.74)]), 0.002, t.iron.shade(0.28).tilt(0.5, 0.0));
        d.lay(&poly(&[(-0.14, h * 0.755), (-0.11, h * 0.72), (0.11, h * 0.72), (0.14, h * 0.755), (0.05, h * 0.77), (-0.05, h * 0.77)]), 0.016, t.iron.shade(0.10));
        d.lay(&poly(&[(-0.020, h * 0.76), (0.020, h * 0.76), (0.018, h * 0.93), (-0.018, h * 0.93)]), 0.012, t.wood[1].shade(-0.1));
        d.lay(&poly(&[(-0.034, h * 0.94), (0.0, h * 0.91), (0.034, h * 0.94), (0.0, h)]), 0.020, t.iron.shade(0.30));
    });
}

/// Needles of ice with light in them, the tallest `h` metres high.
pub fn crystals(d: &mut Desk, t: &Tray, h: f32, count: usize, rng: &mut Rng) {
    let w = h * 0.17;
    let lie = [(0.0f32, 1.0f32, 0.02f32), (-0.85, 0.72, 0.20), (0.90, 0.78, -0.18), (-1.60, 0.42, 0.42), (1.65, 0.46, -0.40), (0.42, 0.52, -0.06), (-0.40, 0.44, 0.10)];
    for (i, (x, k, a)) in lie.into_iter().enumerate().take(count) {
        // The first one keeps the height that was asked for.
        let high = h * k * if i == 0 { rng.range(0.98, 1.04) } else { rng.range(0.88, 1.10) };
        let w = w * lerp(0.7, 1.0, k);
        d.on(lay(x * w * 1.05, -0.12).turn(a + 0.05 * rng.signed()).z(0.10 * ((i * 3) % 7) as f32), |d| {
            let (l, r, m) = (w * rng.range(0.40, 0.52), w * rng.range(0.40, 0.52), w * 0.12 * rng.signed());
            let (s1, s2) = (high * rng.range(0.70, 0.82), high * rng.range(0.62, 0.78));
            let outline = [vec2(-l * 0.72, 0.0), vec2(r * 0.72, 0.0), vec2(r, s2 * 0.55), vec2(r * 0.86, s2), vec2(m, high), vec2(-l * 0.84, s1), vec2(-l, s1 * 0.45)];
            d.lay(&outline, 0.0, Paint { low: t.ice[2].top, ..t.ice[1] }.glow(0.10).foil(0.35));
            d.lay(&[vec2(m * 0.4, 0.02), vec2(r * 0.68, 0.02), vec2(r * 0.92, s2 * 0.55), vec2(r * 0.80, s2 * 0.98), vec2(m, high * 0.98)], 0.022, Paint { low: t.ice[2].low, ..t.ice[2].shade(0.12) }.glow(0.06).foil(0.4).tilt(0.5, 0.0));
            d.lay(&[vec2(-l * 0.62, high * 0.08), vec2(m * 0.3 - w * 0.10, high * 0.05), vec2(m - w * 0.05, high * 0.88), vec2(-l * 0.74, s1 * 0.95), vec2(-l * 0.86, s1 * 0.46)], 0.022, Paint { low: t.ice[1].top, ..t.ice[0] }.glow(0.16).foil(0.35).tilt(-0.35, 0.1));
            // The light inside.
            let core = sliver(vec2(-w * 0.08, high * 0.10), vec2(m * 0.7 - w * 0.06, high * 0.80), w * 0.17, w * 0.05, rng);
            d.lay(&core, 0.040, t.snow.glow(0.55));
        });
    }
}

// ============================================================================
// Pieces of the story
// ============================================================================

/// A boulder that can roll: round, 1 m in radius, its middle at y = 0. Nothing on it says where up is.
pub fn boulder(hues: &Hues, rng: &mut Rng) -> Item {
    let t = Tray::new(hues, Season::Summer, false);
    let mut d = Desk::new(0.024);
    let n = 11;
    let ring = |r: f32, by: f32, n: usize, wild: f32, rng: &mut Rng| -> Line { (0..n).map(|i| Vec2::angled((i as f32 + by) / n as f32 * TAU) * (r * (1.0 + wild * rng.signed()))).collect() };
    let outer = ring(0.97, 0.0, n, 0.045, rng);
    d.lay(&outer, 0.0, t.stone[2].shade(-0.25).of(Stuff::Crumpled));
    // Facets all around: every one of them is folded away from the middle, so light runs over them while it rolls.
    let inner = ring(0.56, 0.35, n, 0.16, rng);
    for i in 0..n {
        let j = (i + 1) % n;
        let way = (outer[i] + outer[j]).normalized();
        let q = |p: Vec2| p - way * 0.028;
        let p = t.stone[[0, 1, 1, 2, 0, 1, 2, 1, 0, 2, 1][i % 11]].shade(0.07 * rng.signed());
        d.lay(&[q(outer[i]), q(outer[j]), inner[j], inner[i]], 0.05 + 0.02 * (i % 2) as f32, p.of(Stuff::Crumpled).tilt(way.x * 0.62, way.y * 0.62));
    }
    let core: Line = inner.iter().step_by(2).map(|p| *p * 1.02).collect();
    d.lay(&core, 0.11, t.stone[0].shade(0.05).of(Stuff::Crumpled));
    let half = [core[0], core[1], core[2], core[3], Vec2::ZERO];
    d.lay(&half.map(|p| p * 0.96), 0.14, t.stone[1].shade(0.12).of(Stuff::Crumpled).tilt(0.2, 0.25));
    for i in 0..3 {
        // Cracks from the rim to the middle, and moss that was torn while rolling.
        let v = Vec2::angled(i as f32 * 2.2 + 0.5);
        let side = vec2(-v.y, v.x);
        d.lay(&[v * 0.93, v * 0.62 + side * 0.09, v * 0.44 - side * 0.02, v * 0.24 + side * 0.05, v * 0.46 - side * 0.07, v * 0.64 + side * 0.03], 0.155, t.stone[2].shade(-0.50));
        let v = Vec2::angled(i as f32 * 2.2 + 1.7);
        let l = blob(rng, 0.17, 0.12, 9, 0.35);
        d.on(lay(v.x * 0.68, v.y * 0.68).turn(i as f32).z(0.13), |d| {
            d.lay(&l, 0.0, t.moss.of(Stuff::Rough));
        });
    }
    Item::new(d, 1.0).sink(0.0)
}

/// A wall he can climb, 6 m wide and 9 m high, with a flat top. All of it lies between z = 0 and 0.6; ledges for
/// hands and feet go up around x = 0, one every 0.6 m, to the left and to the right in turn.
pub fn crag(hues: &Hues, rng: &mut Rng, winter: bool) -> Item {
    let t = Tray::new(hues, if winter { Season::Winter } else { Season::Summer }, winter);
    let mut d = Desk::new(0.028);
    let mut line = crooked(vec2(-3.0, -0.8), vec2(-2.92, 9.0), 9, 0.10, rng);
    line.extend(crooked(vec2(2.92, 9.0), vec2(3.0, -0.8), 9, 0.10, rng));
    d.lay(&line, 0.0, sunk(t.stone[2], 0.40).of(Stuff::Crumpled));
    for (i, (x, w, h, z, tone)) in [(-1.95f32, 2.1f32, 8.35f32, 0.06f32, 1usize), (2.05, 2.0, 8.50, 0.06, 2), (-0.55, 1.9, 8.62, 0.10, 1), (0.85, 1.8, 8.42, 0.14, 2), (-2.35, 1.5, 5.4, 0.22, 2), (2.40, 1.4, 4.3, 0.22, 3), (-2.55, 1.2, 2.6, 0.32, 3), (1.95, 1.2, 2.1, 0.32, 2)].into_iter().enumerate() {
        let s = Rock { w, h, blunt: 0.72, lean: rng.signed(), foot: 0.8 };
        d.on(lay(x, 0.0).z(z), |d| pillar(d, s, &t.strata[tone], (i > 3).then_some(t.cap()), rng));
    }
    // The stone on top is one flat block: he stands on it.
    let mut line = vec![vec2(-3.0, 9.0), vec2(-3.02, 8.72)];
    line.extend(crooked(vec2(-2.7, 8.52), vec2(2.7, 8.48), 11, 0.13, rng));
    line.extend([vec2(3.02, 8.74), vec2(3.0, 9.0)]);
    d.lay(&line, 0.32, t.stone[0].of(Stuff::Crumpled));
    let top: Line = (0..=8).map(|i| vec2(lerp(-3.0, 3.0, i as f32 / 8.0), 8.95)).collect();
    cover(&mut d, &top, 0.32, 0.36, t.cap(), rng);
    for i in 0..14 {
        let y = 0.55 + 0.60 * i as f32;
        let s = if i % 2 == 0 { -1.0 } else { 1.0 };
        let (x, w) = (s * 0.36 + 0.08 * rng.signed(), rng.range(0.62, 0.88));
        d.on(lay(x, y).turn(0.05 * rng.signed()).z(0.40), |d| {
            // Shade under the ledge, the ledge, and its bright upper side.
            d.lay(&poly(&[(-w * 0.46, 0.0), (w * 0.50, 0.0), (w * 0.34, -0.17), (w * 0.06, -0.31), (-w * 0.30, -0.20)]), 0.0, t.stone[2].shade(-0.42));
            d.lay(&poly(&[(-w * 0.54, 0.02), (w * 0.54, 0.03), (w * 0.44, -0.10), (w * 0.10, -0.19), (-w * 0.40, -0.11)]), 0.07, sunk(t.stone[1], 0.35).shade(0.05).of(Stuff::Crumpled));
            d.lay(&poly(&[(-w * 0.50, 0.045), (w * 0.46, 0.055), (w * 0.52, 0.0), (-w * 0.52, -0.012)]), 0.10, t.stone[0].shade(0.28).tilt(0.0, 0.5));
        });
        // A crack leads on to the next one.
        let at = vec2(x - s * 0.16, y + 0.08);
        d.lay(&[at, at + vec2(-s * 0.13, 0.17), at + vec2(-s * 0.10, 0.30), at + vec2(-s * 0.27, 0.46), at + vec2(-s * 0.17, 0.29), at + vec2(-s * 0.20, 0.17)], 0.38, t.stone[2].shade(-0.55));
    }
    for (x, y, h) in [(-2.45f32, 5.2f32, 1.5f32), (2.42, 4.1, 1.2)] {
        let tree = bent_pine(&t, h, false, rng);
        d.glue(&tree.model, lay(x, y).wide(x.signum(), 1.0).z(0.30));
    }
    // Others have tried before him.
    rope(&mut d, vec2(1.42, 8.60), vec2(1.55, 5.10), 0.0, 0.075, 0.46, t.rope);
    d.on(lay(1.55, 4.98).turn(0.3).z(0.47), |d| skull(d, &t));
    d.on(lay(-1.62, -0.05).z(0.44), |d| {
        d.on(lay(0.0, 0.22).turn(0.5), |d| skull(d, &t));
        bone(d, &t, vec2(0.16, 0.06), vec2(0.58, 0.14), 0.02, rng);
    });
    Item::new(d, 3.0).sink(0.0).hop(0.0)
}

/// A bundle of spikes that shoots out of the ground, 1.6 m wide and 1.8 m high: rock or ice.
pub fn spikes(hues: &Hues, rng: &mut Rng, ice: bool) -> Item {
    let t = Tray::new(hues, Season::Summer, ice);
    let mut d = Desk::new(0.014);
    if ice {
        d.on(lay(0.0, 0.0), |d| crystals(d, &t, 1.86, 7, rng));
    } else {
        for (i, (x, k, a)) in [(0.02f32, 1.0f32, 0.03f32), (-0.24, 0.80, 0.26), (0.26, 0.86, -0.24), (-0.42, 0.52, 0.52), (0.46, 0.56, -0.50), (0.10, 0.50, -0.10), (-0.12, 0.42, 0.14)].into_iter().enumerate() {
            let s = Rock { w: 0.36 * lerp(0.75, 1.0, k), h: 1.92 * k * rng.range(0.94, 1.04), blunt: 0.08, lean: 0.5 * rng.signed(), foot: 0.25 };
            d.on(lay(x, -0.04).turn(a).z(0.055 * ((i * 3) % 7) as f32), |d| rock(d, s, &t.strata[1 + i % 3], None, rng));
        }
    }
    // The ground it broke through.
    for i in 0..8 {
        let x = lerp(-0.74, 0.74, i as f32 / 7.0);
        let (w, h) = (rng.range(0.16, 0.26), rng.range(0.16, 0.38));
        let l = poly(&[(-w * 0.5, -0.12), (w * 0.5, -0.12), (w * 0.34, h * 0.5), (w * 0.06, h), (-w * 0.38, h * 0.62)]);
        let p = if ice { t.snow.shade(-0.12 * (i % 2) as f32) } else { t.strata[3][i % 2] };
        d.on(lay(x, 0.0).turn(-x * 0.9).z(0.42 + 0.02 * (i % 3) as f32), |d| {
            d.lay(&l, 0.0, sunk(p, 0.2).of(if ice { Stuff::Rough } else { Stuff::Crumpled }).tilt(x * 0.5, 0.1));
        });
    }
    Item::new(d, 0.8).sink(0.05).hop(0.0)
}

/// A talon of snow that leans to the right: up its back, over the top, down its hook and back under it. 1 wide, 1 high.
const TALON: [(f32, f32); 13] = [(0.0, 0.0), (0.09, 0.27), (0.22, 0.56), (0.40, 0.82), (0.62, 0.97), (0.86, 1.0), (1.08, 0.88), (1.24, 0.60), (1.05, 0.72), (0.87, 0.70), (0.76, 0.53), (0.74, 0.30), (0.84, 0.08)];
/// The same from broken rock.
const SHARD: [(f32, f32); 13] = [(0.0, 0.0), (0.12, 0.34), (0.20, 0.40), (0.44, 0.74), (0.58, 0.80), (0.92, 1.0), (1.02, 0.93), (1.26, 0.76), (1.02, 0.70), (0.96, 0.52), (0.80, 0.48), (0.78, 0.22), (0.88, 0.06)];

/// How the talons of one sheet stand: from `back` to `front`, `h` high at the front and lower at the back.
struct Talons {
    back: f32,
    /// How far its slope runs out behind it.
    tail: f32,
    front: f32,
    h: f32,
    count: usize,
    rocky: bool,
}

impl Talons {
    /// Where a talon begins, how wide and how high it is. Every one of them is larger than the one behind it.
    fn place(&self, i: usize) -> (Vec2, f32, f32) {
        let all = self.front - self.back;
        // The hook of the first one hangs over everything else.
        let wide = all / (self.count as f32 * 1.30);
        let k = (i + 1) as f32 / self.count as f32;
        let top = self.h * lerp(0.50, 1.0, k.powf(1.2));
        let w = wide * lerp(0.86, 1.18, k);
        (vec2(self.front - 1.24 * w - (self.count - 1 - i) as f32 * wide * 1.30, top * 0.50), w, top * 0.50)
    }

    /// The whole sheet: talons with fingers on their hooks, a hollow under the last one and teeth along the ground.
    fn cut(&self, rng: &mut Rng) -> Line {
        let slope = |f: f32, y: f32| vec2(self.back - 0.2 - self.tail * f, self.h * y);
        let mut out = vec![vec2(self.back - 0.6 - self.tail, -1.6), slope(1.0, 0.03), slope(0.74, 0.12), slope(0.66, 0.08), slope(0.34, 0.24), slope(0.26, 0.19), slope(0.0, 0.32)];
        for i in 0..self.count {
            let (at, w, high) = self.place(i);
            let (kx, ky) = (rng.range(0.92, 1.06), rng.range(0.84, 1.08));
            let on = |x: f32, y: f32| at + vec2(x * w * kx, y * high * ky);
            for (j, (x, y)) in if self.rocky { SHARD } else { TALON }.into_iter().enumerate() {
                if at.x + x * w * kx <= self.back - 0.15 {
                    continue;
                }
                out.push(on(x, y));
                // Fingers grow where the hook comes down.
                if (5..=8).contains(&j) && !self.rocky {
                    let long = [0.13, 0.17, 0.0, 0.15][j - 5] * rng.range(0.8, 1.25);
                    let a = [-0.65f32, -1.05, 0.0, -1.50][j - 5];
                    if long > 0.0 {
                        let (nx, ny) = [(1.08, 0.88), (1.24, 0.60), (0.0, 0.0), (0.87, 0.70)][j - 5];
                        let (mx, my) = (lerp(x, nx, 0.42), lerp(y, ny, 0.42));
                        out.extend([on(mx, my), on(mx + long * (a + 0.35).cos(), my + long * 1.5 * (a + 0.25).sin()), on(lerp(x, nx, 0.70), lerp(y, ny, 0.70) - 0.02)]);
                    }
                }
            }
        }
        // Down through the hollow to the ground, and teeth that shoot ahead.
        let (at, w, high) = self.place(self.count - 1);
        let foot = at.x + 0.72 * w;
        out.extend([vec2(foot, high * 0.80), vec2(foot + 0.10 * w, high * 0.52)]);
        for (x, y, long) in [(0.16f32, 0.40f32, 0.34f32), (0.26, 0.24, 0.40), (0.38, 0.10, 0.46)] {
            let p = vec2(foot + x * w, y * high);
            let long = long * w * rng.range(0.85, 1.2);
            out.extend([p, p + vec2(long, long * (0.10 + 0.55 * y)), p + vec2(0.05 * w, -0.07 * high)]);
        }
        out.extend([vec2(foot + 0.62 * w, -0.15), vec2(foot + 0.40 * w, -1.6)]);
        out
    }
}

/// One of the four sheets: `h` high, its front reaches to `x`. `deep` counts from the last sheet in the
/// back (0) to the first one in front (3).
fn surge(t: &Tray, h: f32, x: f32, deep: usize, rocky: bool, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.030);
    let stuff = if rocky { Stuff::Crumpled } else { Stuff::Rough };
    // Dark at the back, bright in front: so every talon stands out from the one behind it.
    let papers = if rocky { [t.strata[3][2].shade(-0.45), t.strata[2][2], t.strata[1][1], t.strata[3][1]] } else { [t.ice[2].shade(-0.42), t.ice[1].shade(-0.10), t.snow, t.ice[0]] };
    let (back, far) = (-4.5, -1.5 + 0.45 * deep as f32);
    // Never the same number twice in a row, else the talons would stand in columns.
    let counts = [[2usize, 3, 2, 0], [3, 2, 4, 0], [4, 3, 5, 0], [4, 6, 5, 8]][deep];
    // The sheet in front has a fourth, low row: near the ground nothing else covers it.
    for (k, paper) in papers.into_iter().enumerate().filter(|(k, _)| counts[*k] > 0) {
        let (kf, count) = (k as f32, counts[k]);
        let row = Talons { back, tail: 0.8 + 0.45 * kf, front: x - 0.10 * h * kf, h: h * [1.0, 0.87, 0.74, 0.44][k] * rng.range(0.96, 1.03), count, rocky };
        let z = far + 0.13 * kf;
        d.lay(&row.cut(rng), z, sunk(paper, if k < 2 { 0.40 } else { 0.34 }).of(stuff));
        // Folds that follow the back of every talon into its hook.
        for i in 0..count {
            let (at, w, high) = row.place(i);
            for (inner, wide, light) in [(0.80f32, 0.075f32, -0.20f32), (0.58, 0.050, 0.12)] {
                let mid = vec2(0.66, 0.34);
                let way: Line = TALON[1..7].iter().map(|(x, y)| mid + (vec2(*x, *y) - mid) * inner).map(|p| at + vec2(p.x * w, p.y * high)).collect();
                if way[0].x < back {
                    continue;
                }
                let mut line = strip(&way, wide * w * 0.15, wide * w);
                line.insert(way.len(), way[way.len() - 1] + vec2(wide * w * 0.9, -wide * w * 2.4));
                d.lay(&line, z + 0.045, paper.shade(light).of(stuff));
            }
        }
    }
    // What it took along: trees, blocks and stones.
    let small = h.min(4.4);
    let front = x - 0.35 * h;
    for i in 0..9 {
        let f = (i as f32 * 0.618 + 0.1).fract();
        let at = vec2(lerp(back + 0.8, front, f), h * lerp(0.34, 0.66, f) * rng.range(0.75, 1.15));
        // Odd steps in depth: so no side of it ever lies in the same plane as a sheet.
        let (turn, z) = (rng.range(-1.4, 1.4), far + 0.334 + 0.023 * (i % 5) as f32);
        if i % 3 == 1 {
            let tall = small * rng.range(0.34, 0.50);
            let tree = far_spruce(t, tall, tall * 0.40, rng);
            d.glue(&tree.model, lay(at.x, at.y).turn(turn - 0.4).z(z));
        } else if !rocky && i % 3 == 0 {
            // A plate of ice that broke off: its side in the shade, and its torn upper face.
            let size = small * rng.range(0.20, 0.34);
            d.on(lay(at.x, at.y).turn(turn * 0.7).size(size).z(z), |d| {
                d.lay(&poly(&[(-0.86, -0.06), (-0.44, 0.24), (0.10, 0.20), (0.50, 0.28), (1.02, 0.02), (0.66, -0.12), (0.58, -0.34), (0.22, -0.24), (-0.10, -0.44), (-0.40, -0.26), (-0.72, -0.30)]), 0.0, sunk(t.ice[2], 0.2).foil(0.3));
                d.lay(&poly(&[(-0.80, -0.05), (-0.42, 0.20), (0.10, 0.16), (0.50, 0.23), (0.95, 0.02), (0.46, -0.06), (0.16, -0.02), (-0.22, -0.12)]), 0.03, t.ice[0].foil(0.35).tilt(-0.1, 0.5));
                d.lay(&poly(&[(-0.10, -0.12), (0.12, -0.06), (0.16, -0.22), (-0.08, -0.38)]), 0.03, t.ice[1].foil(0.35).tilt(0.4, 0.0));
            });
        } else {
            let size = small * if rocky { rng.range(0.15, 0.27) } else { rng.range(0.09, 0.15) };
            let s = Rock { w: size * 1.15, h: size, blunt: 0.45, lean: 0.6 * rng.signed(), foot: size * 0.35 };
            d.on(lay(at.x, at.y).turn(turn).z(z), |d| rock(d, s, &t.strata[1 + i % 2], (!rocky).then_some(t.snow), rng));
        }
    }
    // Splinters fly ahead of it.
    for i in 0..10 {
        let s = small * rng.range(0.03, 0.08);
        let at = vec2(x + h * rng.range(-0.20, 0.10), h * lerp(0.80, 0.08, i as f32 / 9.0));
        let v = Vec2::angled(-0.4 + 0.9 * rng.signed()) * s;
        let side = vec2(-v.y, v.x) * 0.40;
        d.lay(&[at - v, at + side * 1.1, at + v * 1.5, at - side], far + 0.32, papers[1 + i % 2].of(stuff).tilt(0.3 * rng.signed(), 0.2));
    }
    Item::new(d, 4.5).sink(0.0).hop(0.0)
}

/// The front of an avalanche that hunts him from left to right: four sheets, the first one lies furthest
/// back and is the highest (7 m high, 9 m wide), the last one is the lowest and furthest to the right. Each
/// is moved by itself. Snow or rocks. The way they lie behind each other is already in them (z from -1.5 to 0.4).
/// Behind them, on the left, a low slope runs out for another 2 m, so no cut shows in a wide picture.
pub fn slide(hues: &Hues, rng: &mut Rng, rocky: bool) -> [Item; 4] {
    let t = Tray::new(hues, if rocky { Season::Autumn } else { Season::Winter }, !rocky);
    let mut cut = |h: f32, x: f32, deep: usize| surge(&t, h, x, deep, rocky, rng);
    [cut(7.0, 2.6, 0), cut(5.2, 3.3, 1), cut(3.5, 3.9, 2), cut(2.0, 4.5, 3)]
}

/// Things that stick out of the ice: the ribs of something large.
pub fn ribs(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    for i in 0..6 {
        let k = i as f32 / 5.0;
        let (x, h) = (lerp(-1.75, 1.35, k), lerp(1.5, 2.5, (k * 2.6).sin().max(0.0)) * rng.range(0.92, 1.08));
        for (side, z) in [(1.0f32, -0.22f32), (-1.0, 0.0)] {
            let lean = 0.55 * side;
            let way = [vec2(x + lean * 0.2, -0.2), vec2(x - lean * 0.62, h * 0.42), vec2(x - lean * 0.40, h * 0.80), vec2(x + lean * 0.35, h * rng.range(0.94, 1.02))];
            let l = strip(&curve(&way, 3), 0.20, 0.035);
            d.lay(&l, z + 0.035 * i as f32, sunk(t.bone, 0.30).shade(if side > 0.0 { -0.34 } else { -0.04 }));
            if side < 0.0 {
                let l = strip(&[way[0] + vec2(0.05, 0.3), way[1] + vec2(0.06, 0.0), way[2] + vec2(0.04, 0.0)], 0.05, 0.02);
                d.lay(&l, z + 0.035 * i as f32 + 0.02, t.bone.shade(-0.38).tilt(0.5, 0.0));
            }
        }
    }
    // The skull of the beast looks at the road.
    d.on(lay(2.05, 0.20).turn(-0.55).size(1.55).z(0.28), |d| stag(d, t, rng));
    d.on(lay(-0.75, 0.0).z(0.24), |d| crystals(d, t, 0.95, 5, rng));
    drift_onto(&mut d, t, 2.9, 0.42, 0.62, rng);
    Item::new(d, 2.4).gap(1.8).often(0.6)
}

/// Snow that the wind has blown against something: two torn sheets, `w` wide.
pub fn drift_onto(d: &mut Desk, t: &Tray, w: f32, h: f32, z: f32, rng: &mut Rng) {
    for (i, k) in [1.0f32, 0.66].into_iter().enumerate() {
        let shift = 0.10 * w * rng.signed() * i as f32;
        let line = poly(&[(w * 0.62 * k, -0.35), (w * 0.5 * k, 0.02), (w * 0.26 * k, h * 0.55 * k), (w * 0.02 * k, h * 0.72 * k), (-w * 0.16 * k, h * k), (-w * 0.32 * k, h * 0.66 * k), (-w * 0.52 * k, 0.04), (-w * 0.62 * k, -0.35)]);
        let line: Line = line.iter().map(|p| *p + vec2(shift, 0.0)).collect();
        d.tear(&line, z + 0.07 * i as f32, sunk(t.snow, 0.16).shade(-0.10 * (1 - i) as f32).of(Stuff::Rough), rng, (w * 0.026).clamp(0.050, 0.085));
    }
}

/// A drift of snow with torn edges and whatever froze in it.
pub fn drift(t: &Tray, w: f32, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.014);
    d.on(lay(w * 0.16, 0.0).z(0.02), |d| crystals(d, t, h * 1.15, 3, rng));
    for i in 0..3 {
        let x = w * rng.range(-0.42, 0.05);
        let l = strip(&[vec2(x, 0.0), vec2(x + 0.03, h * 0.8), vec2(x + 0.12 * rng.signed(), h * rng.range(1.2, 1.6))], 0.030, 0.008);
        d.lay(&l, 0.01 * i as f32, t.wood[2].of(Stuff::Bark));
    }
    drift_onto(&mut d, t, w, h, 0.36, rng);
    Item::new(d, w * 0.5).gap(1.2)
}

/// Dark rock in front of everything: it goes down so far that nobody sees where it ends.
pub fn front_rocks(t: &Tray, ice: bool, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.016);
    for (i, (shift, k)) in [(0.0f32, 1.0f32), (0.34, 0.62)].into_iter().enumerate() {
        let peaks = if ice { [(-0.92f32, 0.34f32), (-0.44, 0.60), (0.02, 0.86), (0.40, 0.50), (0.86, 0.28)] } else { [(-0.96, 0.16), (-0.52, 0.46), (-0.06, 0.84), (0.44, 0.52), (0.92, 0.12)] };
        let dark = t.dark.shade(0.05 + 0.05 * i as f32);
        let far = 1.0 - 0.10 * i as f32;
        let mut line = vec![vec2(-3.3 * far, -2.8), vec2(-2.35 * far, -1.55), vec2(-1.78 * far, -1.12), vec2(-1.32, -0.50)];
        let mut shades = Vec::new();
        for (j, (x, y)) in peaks.into_iter().enumerate() {
            let tip = vec2((x + 0.06 * rng.signed()) * k + shift, y * k * rng.range(0.80, 1.0) - 0.10 * i as f32);
            let low = vec2(tip.x + 0.24 * k + 0.03 * rng.signed(), tip.y - rng.range(0.22, 0.40) * k - if j == 4 { 0.3 } else { 0.0 });
            // The side of a peak in the light is longer than the one in the shade.
            line.extend([tip + vec2(-0.15 * k, -0.26 * k), tip + vec2(-0.08 * k, -0.08 * k), tip, tip + vec2(0.05 * k, -0.12 * k), low]);
            shades.push([tip + vec2(-0.01, -0.03), tip + vec2(0.035 * k, -0.13 * k), low + vec2(-0.03, -0.02), low + vec2(-0.02, -0.55), tip + vec2(-0.06 * k, -0.48 * k)]);
        }
        line.extend([vec2(1.36, -0.55), vec2(1.85 * far, -1.04), vec2(2.5 * far, -1.62), vec2(3.3 * far, -2.8)]);
        d.lay(&line, 0.12 * i as f32, dark.of(Stuff::Crumpled));
        for s in shades {
            d.lay(&s, 0.12 * i as f32 + 0.03, t.dark.shade(-0.38).of(Stuff::Crumpled).tilt(0.5, 0.0));
        }
    }
    Item::new(d, 1.2).gap(5.5).hop(0.0)
}

/// Rows of icicles or roots from the rock above.
pub fn overhang(t: &Tray, rng: &mut Rng) -> Item {
    let kind = if t.winter { Hanging::Ice } else { Hanging::Roots };
    super::trees::hanging(t, kind, rng)
}

/// Toadstools or shards of ice, whatever grows here.
pub fn sprouts(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.012);
    if t.winter {
        crystals(&mut d, t, rng.range(0.7, 1.0), 5, rng);
        drift_onto(&mut d, t, 1.5, 0.20, 0.72, rng);
        let s = rng.range(0.7, 0.8);
        return Item::new(d, s).gap(1.6);
    }
    toadstools(&mut d, t, 5, 0.66, rng);
    Item::new(d, 0.7).gap(1.6)
}

/// Icicles along a ledge of rock that sticks out of the ground, leaning like a wave.
pub fn frozen_wave(t: &Tray, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let h = rng.range(2.6, 3.4);
    for (i, k) in [1.0f32, 0.82, 0.62].into_iter().enumerate() {
        let h = h * k;
        let mut line = vec![vec2(-1.7 * k, -0.3), vec2(-1.45 * k, h * 0.30), vec2(-0.95 * k, h * 0.72), vec2(-0.1, h * 0.98), vec2(0.70 * k, h), vec2(1.45 * k, h * 0.86), vec2(1.95 * k, h * 0.62)];
        line.extend([vec2(1.30 * k, h * 0.72), vec2(0.72 * k, h * 0.68), vec2(0.36 * k, h * 0.50), vec2(0.30 * k, h * 0.22), vec2(0.62 * k, -0.3)]);
        let p = [t.ice[2], t.ice[1], t.ice[0]][i];
        d.lay(&line, 0.10 * i as f32, sunk(p, 0.2).foil(0.35).glow(0.05 * (i + 1) as f32));
        icicles(&mut d, &[vec2(0.40 * k, h * 0.62), vec2(0.9 * k, h * 0.72), vec2(1.80 * k, h * 0.68)], h * 0.42, 0.10 * i as f32 + 0.03, t, rng);
        let top = [vec2(-0.95 * k, h * 0.74), vec2(-0.1, h * 0.99), vec2(0.70 * k, h * 1.01), vec2(1.45 * k, h * 0.88)];
        cover(&mut d, &top, 0.26 * k, 0.10 * i as f32 + 0.05, t.snow, rng);
    }
    drift_onto(&mut d, t, 3.2, 0.40, 0.40, rng);
    Item::new(d, 1.6).gap(1.6).often(0.6)
}
