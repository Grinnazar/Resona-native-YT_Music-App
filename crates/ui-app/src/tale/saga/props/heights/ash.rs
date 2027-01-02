//! The country of the volcano: black needles with burning cracks, rivers and falls of lava, dead trees.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::cave::{beast_skull, rubble, skeleton};
use super::shapes::*;
use crate::progress_bar::scene::rng::{Rng, lerp, mix_rgb, noise1};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::paper::{Desk, Line, Paint, Stuff, blob, curve, hang, lay, poly, strip};
use crate::tale::saga::props::{Item, Kit};

pub fn kit(hues: &Hues, rng: &mut Rng) -> Kit {
    let k = Inks::new(hues);
    let glow = hues[Hue::Fire].map(|v| v * 2.2);
    let mut kit = Kit::default();
    for i in 0..3 {
        kit.wall[1].push(Arc::new(falls(&k, i, rng)));
        let river = river(&k, i, rng);
        kit.wall[2].push(Arc::new(if i < 2 { river.lamp(0.0, 2.8, 7.0, glow.map(|v| v * 0.4)) } else { river }));
    }
    kit.near = vec![
        burning(&k, 2.4, 4.8, rng).often(1.3),
        burning(&k, 1.8, 3.4, rng),
        vent(&k, rng).lamp(0.0, 1.9, 4.5, glow).often(0.9).gap(2.0),
        charred(&k, 4.6, rng).often(1.1),
        charred(&k, 3.6, rng).often(0.7),
        blades(&k, 1.7, 2.7, rng),
        egg(&k, rng).often(0.8),
        organ(&k, rng).often(0.9),
        dragon(&k, rng).often(0.5),
        pyre(&k, rng).often(0.5),
    ]
    .into_iter()
    .map(Arc::new)
    .collect();
    kit.side = vec![blades(&k, 0.6, 0.8, rng).gap(2.4), coal(&k, rng).gap(2.0).often(1.4), stump(&k, rng).gap(3.0), burnt_bones(&k, rng).gap(4.0), puddle(&k, rng).gap(3.0)].into_iter().map(Arc::new).collect();
    kit.hill = (0..4).map(|i| Arc::new(far(&k, i, rng))).collect();
    kit.front = (0..3).map(|i| Arc::new(claws(&k, i, 0.0, rng).gap(5.0))).collect();
    kit
}

/// Lava along a line, `a` wide at its start and `b` at its end: a dark red skin, fire on it, and a bright
/// heart in the middle.
pub fn lava(d: &mut Desk, k: &Inks, way: &[Vec2], a: f32, b: f32, z: f32, rng: &mut Rng) {
    // Not too bright: light that is too strong turns white, and lava has to stay red.
    let papers = [(1.0f32, k.ember.shade(-0.18).glow(0.16)), (0.62, k.fire.shade(-0.10).glow(0.34)), (0.26, k.core.glow(0.42))];
    for (i, (part, paint)) in papers.into_iter().enumerate() {
        let shift = a.max(b) * 0.09 * rng.signed();
        let l: Line = way.iter().map(|p| *p + vec2(shift, 0.0)).collect();
        d.lay(&ribbon(&l, 0.30, rng, |t| lerp(a, b, t) * part), z + d.thick * 1.2 * i as f32, paint);
    }
}

/// Black cliffs with a broken edge; lava falls out of their notches.
fn falls(k: &Inks, i: usize, rng: &mut Rng) -> Item {
    let (half, wide) = (4.0, 4.15);
    let mut d = Desk::new(0.03);
    let high = [4.8, 5.6, 3.7][i];
    let notch = rng.signed() * 1.2;
    let other = notch - 2.4 * notch.signum();
    for n in 0..3 {
        let f = n as f32;
        let crest: Line = (0..=13)
            .map(|j| {
                let x = lerp(wide, -wide, j as f32 / 13.0);
                let dip = (-(x - notch).powi(2)).exp() * 1.1 + (-(x - other).powi(2) * 2.0).exp() * 0.6;
                let y = high * (1.0 - 0.26 * f) + 0.9 * noise1(x * 0.8 + i as f32 * 31.0 + f * 7.0) + if j % 2 == 0 { 0.45 } else { -0.35 };
                vec2(x + 0.18 * rng.signed(), (y - dip).max(0.7))
            })
            .collect();
        let l = hang(cracked(&stepped(crest, rng), 0.5, 0.12, rng), -5.0);
        let paint = k.black.shade([0.20, 0.11, 0.03][n]);
        pleats(&mut d, &l, 0.24 * f, paint, k.dark.shade(-0.35), 9, 0.10 * rng.signed(), rng);
    }
    // They run over all three steps down to the river, in long streams that get wider.
    let streams = [(notch, high - 1.0, 0.24, 1.05), (other, high * 0.70, 0.12, 0.46), (notch + 0.75 * notch.signum(), high * 0.42, 0.07, 0.30)];
    for (n, (x, top, a, b)) in streams.into_iter().enumerate().take([3, 2, 0][i]) {
        let (salt, drift) = (rng.range(0.0, 900.0), 0.5 * rng.signed());
        let way: Line = (0..=6)
            .map(|s| {
                let t = s as f32 / 6.0;
                vec2(x + drift * t + 0.42 * noise1(t * 3.4 + salt) * t.sqrt(), lerp(top, -1.0, t))
            })
            .collect();
        lava(&mut d, k, &curve(&way, 3), a, b, 0.62 + 0.03 * n as f32, rng);
        // It comes out between two rocks that lean on each other.
        let s = 0.55 + 1.5 * a;
        for (side, tall) in [(1.0f32, 1.9f32), (-1.0, 1.6)] {
            let l = needle(0.62 * s, tall * s, -side * 0.62 * s, 0.35, rng);
            d.on(lay(x + side * 0.52 * s, top - 1.25 * s).z(0.80 + 0.05 * side), |d| rock(d, &l, 0.0, k.black.shade(0.12 + 0.05 * side), 1, rng));
        }
    }
    for _ in 0..3 {
        let (x, y) = (rng.signed() * half * 0.8, rng.range(1.4, high * 0.55));
        vein(&mut d, vec2(x, y + 0.9), vec2(x + 0.5 * rng.signed(), y - 1.3), 0.075, 0.62, k.ember.shade(-0.3).glow(0.3), k.fire.glow(0.5), rng);
    }
    Item::new(d, half)
}

/// A river of lava between black banks; plates of cold crust swim on it.
fn river(k: &Inks, i: usize, rng: &mut Rng) -> Item {
    let (half, wide) = (4.0, 4.15);
    let mut d = Desk::new(0.028);
    let bank = |y: f32, wild: f32, rng: &mut Rng| -> Line {
        let l: Line = (0..=12).map(|j| vec2(lerp(wide, -wide, j as f32 / 12.0), y + wild * rng.signed() + if j % 2 == 0 { wild } else { -wild * 0.6 })).collect();
        hang(cracked(&stepped(l, rng), 0.4, 0.06, rng), -5.0)
    };
    let l = bank(1.70 + 0.25 * i as f32, 0.40, rng);
    pleats(&mut d, &l, 0.0, k.black.shade(0.12), k.dark.shade(-0.3), 8, 0.0, rng);
    let flow = [(1.10, k.ember.shade(-0.30).glow(0.12)), (0.88, k.ember.shade(-0.08).glow(0.18)), (0.66, k.fire.shade(-0.16).glow(0.26)), (0.46, k.fire.glow(0.34)), (0.26, k.core.glow(0.38))];
    for (n, (y, paint)) in flow.into_iter().enumerate() {
        let salt = rng.range(0.0, 500.0);
        let l: Line = (0..=24)
            .map(|j| {
                let x = lerp(wide, -wide, j as f32 / 24.0);
                // Waves like scales: slowly up and suddenly down.
                let wave = (x * 1.3 + salt).rem_euclid(1.0);
                vec2(x, y + 0.13 * noise1(x * 0.9 + salt) + 0.09 * wave)
            })
            .collect();
        let z = 0.12 + 0.08 * n as f32;
        d.lay(&hang(stepped(l, rng), -5.0), z, paint);
        for _ in 0..2 {
            let (x, w) = (rng.signed() * half * 0.85, rng.range(0.25, 0.70));
            let l = broken(&poly(&[(-w, 0.0), (-w * 0.3, -0.07), (w * 0.8, -0.05), (w, 0.03), (w * 0.4, 0.10), (-w * 0.6, 0.09)]), 0.3, 0.03, rng);
            d.on(lay(x, y - 0.10).z(z + 0.045), |d| { d.lay(&l, 0.0, k.black.shade(0.06)); });
        }
    }
    let l = bank(0.20, 0.16, rng);
    pleats(&mut d, &l, 0.56, k.black.shade(0.05), k.dark.shade(-0.4), 7, 0.0, rng);
    Item::new(d, half)
}

/// Needles that are still hot inside.
fn burning(k: &Inks, w: f32, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.02);
    let tips = needles(&mut d, w, h, 6, k.black.shade(0.10), 1.0, rng);
    for (i, (tip, wide)) in tips.iter().enumerate().take(4) {
        let z = 0.11 * i as f32 + d.thick * 3.4;
        let top = vec2(tip.x * 0.92, tip.y * rng.range(0.60, 0.82));
        vein(&mut d, top, vec2(tip.x * 0.7 + 0.1 * rng.signed(), -0.1), wide * 0.10, z, k.ember.shade(-0.25).glow(0.35), k.fire.glow(0.65), rng);
    }
    rubble(&mut d, w * 1.1, 0.22, 5, 0.72, k.black.shade(0.07), rng);
    Item::new(d, w * 0.62)
}

/// A small mountain that smokes; fire stands in its mouth.
fn vent(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.02);
    let (w, h) = (rng.range(1.5, 1.8), rng.range(1.5, 1.9));
    // The far rim, the glow in the hole, then the near side with what ran over it.
    d.lay(&poly(&[(-0.42, h - 0.4), (0.44, h - 0.4), (0.38, h + 0.06), (0.16, h + 0.16), (-0.08, h + 0.05), (-0.36, h + 0.14)]), 0.0, k.black.shade(0.02));
    d.lay(&poly(&[(-0.36, h - 0.5), (0.36, h - 0.5), (0.31, h - 0.02), (0.0, h + 0.03), (-0.31, h)]), 0.05, k.core);
    for n in 0..3 {
        let s = 1.0 - 0.24 * n as f32;
        let side = |x: f32| -> Line { vec![vec2(x * w * s, -0.8), vec2(x * w * 0.68 * s, h * 0.30), vec2(x * w * 0.38 * s, h * 0.72 * s), vec2(x * 0.40 * s, h * s)] };
        let mut l = cracked(&side(1.0), 0.32, 0.06, rng);
        let left: Line = side(-1.0).into_iter().rev().collect();
        l.extend(cracked(&[vec2(0.40 * s, h * s), vec2(0.12, h * s - 0.16), vec2(-0.14, h * s - 0.03), vec2(-0.40 * s, h * s)], 0.3, 0.02, rng).into_iter().skip(1));
        l.extend(cracked(&left, 0.32, 0.06, rng).into_iter().skip(1));
        pleats(&mut d, &l, 0.10 + 0.13 * n as f32, k.black.shade(0.16 - 0.05 * n as f32), k.dark.shade(-0.3), 6, 0.0, rng);
    }
    for (x, y, long) in [(-0.05, h * 0.97, h * 0.95), (0.24, h * 0.90, h * 0.55), (-0.27, h * 0.88, h * 0.62)] {
        let way: Line = (0..=6).map(|j| {
            let t = j as f32 / 6.0;
            vec2(x * (1.0 + 1.5 * t) + 0.07 * rng.signed(), y - long * t)
        }).collect();
        lava(&mut d, k, &way, 0.13, 0.05 + 0.12 * (long / h), 0.52, rng);
    }
    Item::new(d, w * 0.95).smoke(0.0, h + 0.05, 0.8)
}

/// A tree after the fire: its ends still glow.
fn charred(k: &Inks, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.016);
    let bark = k.black.shade(0.10).of(Stuff::Bark);
    let lean = 0.12 * h * rng.signed();
    let trunk = curve(&[vec2(0.0, -0.6), vec2(-lean * 0.3, h * 0.30), vec2(lean * 0.4, h * 0.62), vec2(lean, h)], 4);
    for i in 0..7 {
        let t = 0.36 + 0.09 * i as f32;
        let p = trunk[((trunk.len() - 1) as f32 * t) as usize];
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let long = h * rng.range(0.20, 0.36) * (1.25 - t);
        let mut way = vec![p];
        let mut a = if side > 0.0 { rng.range(0.15, 0.6) } else { PI - rng.range(0.15, 0.6) };
        for _ in 0..4 {
            let last = way[way.len() - 1];
            way.push(last + Vec2::angled(a) * (long * 0.27));
            a += side * rng.range(-0.15, 0.65);
        }
        let z = 0.03 + 0.035 * (i % 3) as f32;
        d.lay(&strip(&way, h * 0.030 * (1.35 - t), h * 0.007), z, bark.shade(-0.05 * (i % 3) as f32));
        let fork = way[2];
        d.lay(&strip(&[fork, fork + vec2(side * long * 0.18, long * 0.30)], h * 0.013, h * 0.004), z, bark);
        // Embers sit at the broken end.
        let end = way[4];
        d.lay(&strip(&[way[3] + (end - way[3]) * 0.55, end + (end - way[3]) * 0.12], h * 0.010, h * 0.006), z + d.thick, k.fire);
    }
    let line = strip(&trunk, h * 0.105, h * 0.030);
    let line = broken(&line, h * 0.10, h * 0.008, rng);
    rock(&mut d, &line, 0.13, bark, 1, rng);
    let z = 0.13 + d.thick * 3.0;
    vein(&mut d, vec2(trunk[2].x + 0.02, h * 0.14), vec2(trunk[7].x, h * 0.52), h * 0.011, z, k.ember, k.fire, rng);
    let r = h * 0.05;
    rubble(&mut d, h * 0.30, r, 4, 0.20, k.black.shade(0.07), rng);
    Item::new(d, h * 0.22)
}

/// Obsidian: glass that broke into blades.
fn blades(k: &Inks, w: f32, h: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010 + 0.003 * h);
    let glass = Paint { edge: mix_rgb(k.black.edge, [0.85, 0.88, 0.95], 0.45), ..k.black.shade(0.05) }.foil(0.9);
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let (tall, wide) = (h * lerp(1.0, 0.36, t) * rng.range(0.9, 1.05), h * rng.range(0.10, 0.17));
        d.on(lay(side * t * w * 0.42, -0.1).turn(-side * t * rng.range(0.55, 0.9)).z(i as f32 * d.thick * 2.6), |d| {
            let tip = wide * rng.signed();
            let l = poly(&[(-wide * 0.45, 0.0), (wide * 0.5, 0.0), (wide * 0.72, tall * 0.35), (tip, tall), (-wide * 0.62, tall * 0.5)]);
            d.lay(&l, 0.0, glass.tilt(-0.35, 0.1));
            d.lay(&part(&l, vec2(wide * 0.12, 0.0), vec2(1.0, 0.04)), d.thick, glass.shade(-0.35).tilt(0.5, 0.1));
            d.lay(&poly(&[(-wide * 0.36, tall * 0.18), (-wide * 0.10, tall * 0.30), (-wide * 0.30, tall * 0.55)]), d.thick, glass.shade(0.28).tilt(-0.2, 0.5));
        });
    }
    rubble(&mut d, w * 1.1, h * 0.07, 5, 0.1, k.black.shade(0.08), rng);
    Item::new(d, w * 0.7)
}

/// A boulder that cracked open; it is not cold yet.
fn egg(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let l = broken(&poly(&[(-1.0, -0.4), (0.95, -0.4), (1.10, 0.45), (0.80, 1.15), (0.25, 1.62), (-0.35, 1.50), (-0.92, 1.0), (-1.12, 0.3)]), 0.3, 0.05, rng);
    d.lay(&l, 0.0, k.ember.shade(-0.1).glow(0.3));
    d.lay(&grow(&l, 0.88), 0.03, k.fire.glow(0.5));
    d.lay(&grow(&l, 0.45), 0.05, k.core.glow(0.6));
    // Its shell: five shards of very different size, torn where they broke, with gaps between them.
    let cut = [0.15f32, 1.05, 2.65, 3.55, 4.95].map(|a| a + 0.2 * rng.signed());
    for i in 0..5 {
        let next = if i == 4 { cut[0] + TAU } else { cut[i + 1] };
        let (a, b) = (Vec2::angled(cut[i] + PI * 0.5), Vec2::angled(next - PI * 0.5));
        let out = Vec2::angled((cut[i] + next) * 0.5);
        let mid = vec2(0.12, 0.42) + out * rng.range(0.10, 0.20);
        let one = fray(&part(&l, mid, a), mid, a, 0.30, 0.07, rng);
        let shard = fray(&part(&one, mid, b), mid, b, 0.30, 0.07, rng);
        rock(&mut d, &shard, 0.10 + 0.03 * (i % 2) as f32, k.black.shade(0.12 - 0.05 * (i % 3) as f32), 1, rng);
    }
    rubble(&mut d, 2.4, 0.18, 6, 0.20, k.black.shade(0.08), rng);
    Item::new(d, 1.25)
}

fn grow(l: &[Vec2], by: f32) -> Line {
    let (lo, hi) = bounds(l);
    let mid = (lo + hi) * 0.5;
    l.iter().map(|p| mid + (*p - mid) * by).collect()
}

/// Columns of basalt like the pipes of an organ, with fire between them.
fn organ(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.018);
    let n = 9;
    d.lay(&poly(&[(-1.3, -0.5), (1.3, -0.5), (1.1, 1.5), (0.3, 2.3), (-0.7, 1.9), (-1.2, 1.0)]), -0.04, k.fire);
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let (x, w) = (lerp(-1.35, 1.35, t), rng.range(0.30, 0.36));
        let h = (1.0 + 2.5 * (t * PI * 0.92 + 0.15).sin().max(0.0)) * rng.range(0.78, 1.08);
        d.on(lay(x, 0.0).z(0.05 * ((i * 2) % 5) as f32), |d| {
            let a = w * 0.5;
            d.lay(&poly(&[(-a, -0.8), (a, -0.8), (a, h - 0.05), (a * 0.4, h + 0.03), (-a * 0.5, h + 0.05), (-a, h - 0.03)]), 0.0, k.black.shade(0.10));
            d.lay(&poly(&[(-a * 0.95, -0.8), (-a * 0.42, -0.8), (-a * 0.42, h - 0.09), (-a * 0.95, h - 0.05)]), d.thick, k.black.shade(0.22).tilt(-0.5, 0.0));
            d.lay(&poly(&[(a * 0.42, -0.8), (a * 0.95, -0.8), (a * 0.95, h - 0.07), (a * 0.42, h - 0.10)]), d.thick, k.black.shade(-0.1).tilt(0.5, 0.0));
            d.lay(&poly(&[(-a, h - 0.03), (-a * 0.42, h - 0.10), (a * 0.42, h - 0.11), (a, h - 0.05), (a * 0.4, h + 0.05), (-a * 0.5, h + 0.07)]), d.thick * 2.0, k.dark.shade(0.02).tilt(0.0, 0.7));
            // Rings: it broke while it cooled.
            for j in 0..2 {
                let y = h * (0.3 + 0.33 * j as f32) + 0.1 * rng.signed();
                d.lay(&poly(&[(-a, y), (a, y - 0.03), (a, y + 0.02), (-a, y + 0.05)]), d.thick * 2.0, k.black.shade(-0.25));
            }
        });
    }
    let way: Line = (0..=5).map(|j| vec2(0.52 + 0.05 * rng.signed(), 2.2 - 0.46 * j as f32)).collect();
    lava(&mut d, k, &way, 0.12, 0.24, 0.32, rng);
    rubble(&mut d, 3.2, 0.2, 7, 0.34, k.black.shade(0.07), rng);
    Item::new(d, 1.7)
}

/// Not even he could live here.
fn dragon(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.02);
    let mut soot = *k;
    soot.bone = k.black.shade(0.20).of(Stuff::Card);
    footing(&mut d, 5.0, k.black.shade(0.04), rng);
    for i in 0..5 {
        let t = i as f32 / 4.0;
        let (x, h) = (-2.0 + 1.9 * t, 2.3 * (0.72 + 0.35 * t) * rng.range(0.9, 1.05));
        horn(&mut d, &[vec2(x, -0.5), vec2(x - 0.40, h * 0.45), vec2(x + 0.05, h * 0.92), vec2(x + 0.70, h)], 0.20, 0.06 * (i % 3) as f32, soot.bone.shade(-0.12 * (i % 3) as f32));
    }
    beast_skull(&mut d, lay(1.0, -0.1).size(1.75).z(0.24), &soot, k.ember);
    rubble(&mut d, 4.6, 0.22, 8, 0.2, k.black.shade(0.07), rng);
    Item::new(d, 2.4)
}

/// A stake with chains, and the one who was tied to it. It still burns.
fn pyre(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.015);
    beam(&mut d, vec2(0.0, -0.6), vec2(0.06, 3.3), 0.28, 0.0, k.black.shade(0.14), rng);
    beam(&mut d, vec2(-0.75, 2.62), vec2(0.80, 2.74), 0.20, 0.06, k.black.shade(0.16), rng);
    for i in 0..7 {
        let x = lerp(-0.95, 0.95, i as f32 / 6.0);
        beam(&mut d, vec2(x * 1.1, -0.25), vec2(-x * 0.35, rng.range(0.45, 0.85)), 0.13, 0.08 + 0.03 * (i % 3) as f32, k.black.shade(0.08 + 0.03 * (i % 3) as f32), rng);
    }
    let mut soot = *k;
    soot.bone = k.bone.shade(-0.35);
    skeleton(&mut d, &soot, lay(-0.03, 0.75).size(1.05).z(0.16), rng);
    chain(&mut d, vec2(-0.62, 2.60), vec2(-0.30, 1.30), 0.12, 0.14, k.iron);
    chain(&mut d, vec2(0.68, 2.64), vec2(0.36, 1.26), 0.12, 0.14, k.iron);
    for x in [-0.6, -0.15, 0.35, 0.7] {
        d.lay(&poly(&[(x - 0.10, -0.1), (x + 0.10, -0.1), (x + 0.04, 0.16), (x - 0.02, 0.30), (x - 0.07, 0.12)]), 0.20, k.ember);
    }
    Item::new(d, 1.1).fire(-0.42, 0.18, 0.55).fire(0.40, 0.14, 0.70)
}

fn coal(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.011);
    for (i, (x, s)) in [(-0.28, 0.34), (0.26, 0.42), (0.02, 0.24)].into_iter().enumerate() {
        let l = broken(&blob(rng, s, s * 0.85, 7, 0.14), 0.16, 0.02, rng);
        d.on(lay(x, s * 0.45).z(0.09 * i as f32), |d| {
            rock(d, &l, 0.0, k.black.shade(0.12), 2, rng);
            vein(d, vec2(-s * 0.55, s * 0.40), vec2(s * 0.35, -s * 0.5), s * 0.075, d.thick * 4.0, k.ember, k.fire, rng);
        });
    }
    Item::new(d, 0.65)
}

fn stump(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.011);
    let mut l = poly(&[(-0.38, -0.2), (0.40, -0.2), (0.25, 0.14), (0.21, 0.5)]);
    l.extend(fangs(vec2(0.21, 0.5), vec2(-0.20, 0.55), 4, 0.42, rng).into_iter().skip(1));
    l.push(vec2(-0.23, 0.12));
    rock(&mut d, &l, 0.0, k.black.shade(0.12).of(Stuff::Bark), 2, rng);
    vein(&mut d, vec2(0.02, 0.55), vec2(-0.06, 0.0), 0.028, 0.07, k.ember, k.fire, rng);
    Item::new(d, 0.42)
}

/// A helmet, a hand that still wants to hold something, and a broken blade.
fn burnt_bones(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.010);
    let soot = k.bone.shade(-0.42);
    sword(&mut d, lay(0.42, -0.35).turn(0.25), 1.15, k.steel.shade(-0.4), k.iron);
    for i in 0..4 {
        let x = -0.42 + 0.11 * i as f32;
        d.lay(&strip(&[vec2(-0.26 + 0.02 * i as f32, 0.12), vec2(x, 0.42 + 0.03 * (i % 2) as f32), vec2(x + 0.05, 0.60)], 0.055, 0.02), 0.03, soot.shade(0.1));
    }
    bone(&mut d, lay(-0.20, -0.02).turn(1.35).size(0.42).z(0.05), soot);
    let helm = poly(&[(0.0, 0.02), (0.40, 0.02), (0.42, 0.22), (0.28, 0.42), (0.10, 0.40), (-0.02, 0.24)]);
    rock(&mut d, &helm, 0.08, k.iron, 1, rng);
    d.lay(&poly(&[(0.05, 0.20), (0.36, 0.17), (0.36, 0.23), (0.05, 0.26)]), 0.14, k.ember);
    horn(&mut d, &[vec2(0.05, 0.34), vec2(-0.08, 0.44), vec2(-0.12, 0.62)], 0.08, 0.13, soot.shade(0.15));
    Item::new(d, 0.6)
}

/// Lava that found a way through the ground.
fn puddle(k: &Inks, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.011);
    let l = broken(&poly(&[(-0.85, -0.2), (0.85, -0.2), (0.70, 0.16), (0.20, 0.30), (-0.35, 0.27), (-0.75, 0.12)]), 0.18, 0.03, rng);
    rock(&mut d, &l, 0.0, k.black.shade(0.11), 1, rng);
    for (s, y, paint) in [(1.0, 0.04, k.ember), (0.72, 0.05, k.fire), (0.38, 0.06, k.core)] {
        let l = blob(rng, 0.52 * s, 0.10 * s, 10, 0.14);
        d.on(lay(0.02, y).z(0.06 + 0.03 * (1.0 - s)), |d| {
            d.lay(&l, 0.0, paint);
        });
    }
    let l = needle(0.24, 0.62, 0.05, 0.1, rng);
    d.on(lay(-0.52, 0.0).z(0.12), |d| rock(d, &l, 0.0, k.black.shade(0.15), 1, rng));
    Item::new(d, 0.85)
}

/// Shapes on the crest of a hill: needles, a burnt tree, a cone with lava.
fn far(k: &Inks, i: usize, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.028);
    match i {
        0 | 1 => {
            for j in 0..2 + i {
                let (w, h) = (rng.range(0.45, 0.8), rng.range(1.5, 3.0));
                let l = needle(w, h, 0.2 * rng.signed(), CREST, rng);
                d.on(lay((j as f32 - 0.7) * 0.7, 0.0).z(0.05 * j as f32), |d| crag(d, &l, k.black.shade(0.12), rng));
            }
            Item::new(d, 1.1).gap(1.2)
        }
        2 => {
            let bark = k.black.shade(0.08);
            d.lay(&poly(&[(-0.20, -1.8), (0.20, -1.8), (0.05, 1.2), (0.10, 2.1), (0.0, 2.3), (-0.05, 1.2)]), 0.0, bark);
            for (x, y, a, b) in [(0.02, 0.9, 0.7, 0.5), (0.0, 1.2, -0.75, 0.55), (0.03, 1.5, 0.45, 0.6), (0.02, 1.7, -0.4, 0.5)] {
                d.lay(&strip(&[vec2(x, y), vec2(x + a * 0.6, y + b * 0.4), vec2(x + a, y + b)], 0.08, 0.015), 0.04, bark);
            }
            Item::new(d, 0.8).gap(1.0).often(0.8)
        }
        _ => {
            let l = poly(&[(-1.9, -CREST), (1.9, -CREST), (1.2, -0.2), (0.62, 0.8), (0.30, 1.55), (0.10, 1.38), (-0.12, 1.50), (-0.32, 1.45), (-0.66, 0.7), (-1.2, -0.25)]);
            crag(&mut d, &l, k.black.shade(0.12), rng);
            d.lay(&strip(&[vec2(0.0, 1.42), vec2(0.07, 0.9), vec2(-0.08, 0.5), vec2(0.05, -0.1)], 0.15, 0.24), 0.08, k.ember);
            d.lay(&strip(&[vec2(0.0, 1.40), vec2(0.07, 0.9), vec2(-0.08, 0.5), vec2(0.05, -0.1)], 0.07, 0.10), 0.11, k.core);
            Item::new(d, 1.3).gap(2.5).often(0.6)
        }
    }
}

/// Lets a crest that runs from right to left end in steps on both sides. A straight edge would show where
/// the next piece has not come up yet.
fn stepped(crest: Line, rng: &mut Rng) -> Line {
    let mut end = |p: Vec2, way: f32| {
        [(0.18, 0.66), (0.50, 0.58), (0.62, 0.26), (0.95, 0.20), (1.10, -0.35)].map(|(x, y)| vec2(p.x + way * x * rng.range(0.8, 1.2), p.y * y))
    };
    let (Some(first), Some(last)) = (crest.first().copied(), crest.last().copied()) else { return crest };
    let mut out: Line = end(first, 1.0).into_iter().rev().collect();
    let left = end(last, -1.0);
    out.extend(crest);
    out.extend(left);
    out
}
