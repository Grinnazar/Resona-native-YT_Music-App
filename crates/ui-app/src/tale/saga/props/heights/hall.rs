//! What may wait at the end: the door of the last riddle, the tower, gold, and a bell.

use std::f32::consts::{PI, TAU};

use egui::{Vec2, vec2};

use super::cave::{beast_skull, rubble};
use super::ruins::knight;
use super::shapes::*;
use crate::progress_bar::scene::rng::{Rng, lerp, mix_rgb};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::paper::{Desk, Lay, Line, Paint, Stuff, curve, disc, hang, lay, poly, slab, strip, teeth};
use crate::tale::saga::props::{Item, ink};
use crate::tale::saga::puppet::Body;

/// Radius of the outer edge and the hole of the three rings of the gate.
const RINGS: [[f32; 2]; 3] = [[1.90, 1.375], [1.345, 0.82], [0.79, 0.0]];

/// How far the eye on the gate reaches from its middle in the direction `a`: a lens with sharp corners.
fn lens(a: f32) -> f32 {
    let (s, c) = (a.sin().abs(), a.cos().abs());
    // Two arcs that meet at x = 1.66 and are 0.76 high.
    let (wide, high) = (1.66f32, 0.76f32);
    let r = (wide * wide + high * high) / (2.0 * high);
    let below = r - high;
    -below * s + (r * r - below * below * c * c).max(0.0).sqrt()
}

/// Flames around the eye, longer at the top; none is like the other.
fn flames(a: f32) -> f32 {
    let n = 22.0;
    let t = a.rem_euclid(TAU) / TAU * n;
    let i = t.floor();
    let long = 0.34 + 0.30 * crate::progress_bar::scene::rng::hash(i as i32 * 7 + 3) + 0.10 * (a.sin().max(0.0));
    let up = 1.0 - ((t.fract() - 0.42) / 0.58).abs().min(1.0);
    1.16 + long * up.powf(1.25)
}

/// The part of a shape around the middle that lies on a ring. `far` is its reach in every direction.
fn on_ring(far: &dyn Fn(f32) -> f32, [out, hole]: [f32; 2], from: f32, to: f32, n: usize) -> Line {
    let (mut outer, mut inner) = (Line::new(), Line::new());
    for i in 0..=n {
        let a = lerp(from, to, i as f32 / n as f32);
        let r = far(a).min(out);
        if r > hole + 0.004 {
            outer.push(Vec2::angled(a) * r);
            inner.push(Vec2::angled(a) * hole);
        }
    }
    between(&outer, &inner)
}

/// The door of the last riddle: 5 m wide and 5 m high. Joint 0 is the frame; 1, 2 and 3 are rings of
/// stone, one inside the other, their middle at y = 2.6: when all of them stand at 0 the picture on them is
/// whole: a dragon's eye in flames, and a sword that goes through all of it. Joint 4 is the light behind
/// them; it is shown when the door opens: it lies at z = -0.1 and shines through the slits.
pub fn gate(hues: &Hues, rng: &mut Rng) -> Body {
    let k = Inks::new(hues);
    let mut b = Body::default();
    b.joint(None, 0.0, 0.0);
    gate_frame(&mut b, &k, rng);
    for ring in 0..3 {
        let j = b.joint(Some(0), 0.0, 2.6);
        b.sheet(j, 0.02 + 0.085 * ring as f32, gate_ring(&k, ring));
    }
    let j = b.joint(Some(0), 0.0, 2.6);
    let mut d = Desk::new(0.02);
    d.lay(&disc(1.92, 28), 0.0, k.ember.glow(0.9));
    let rays = |a: f32, b: f32, n: usize| -> Line { (0..n * 2).map(|i| Vec2::angled((i as f32 + 0.5) / n as f32 * PI) * if i % 2 == 0 { a } else { b }).collect() };
    d.lay(&rays(1.86, 1.05, 15), 0.02, k.fire);
    d.lay(&rays(1.40, 0.72, 12), 0.04, k.core);
    d.lay(&rays(0.95, 0.52, 9), 0.06, k.core.shade(0.5));
    b.sheet(j, -0.10, d);
    b
}

fn gate_ring(k: &Inks, ring: usize) -> Desk {
    let mut d = Desk::new(0.013);
    let [out, hole] = RINGS[ring];
    let z = d.thick;
    let stone = k.rock.shade([-0.10, 0.04, -0.12][ring]);
    if ring == 2 {
        // The pupil is a real slit: behind it is the light.
        let slit = |w: f32, h: f32| -> Line { (0..16).map(|i| { let a = i as f32 / 16.0 * TAU; vec2(a.cos() * w * (1.0 - a.sin().abs().powf(1.6)).max(0.05), a.sin() * h) }).collect() };
        d.lay_open(&disc(out, 40), &[slit(0.20, 0.66)], 0.0, k.black.shade(0.04));
        let iris = on_ring(&|a| lens(a) * 0.965, [out - 0.02, 0.0], 0.0, TAU * 39.0 / 40.0, 39);
        let iris: Line = iris[..40.min(iris.len())].to_vec();
        d.lay_open(&iris, &[slit(0.23, 0.70)], z, k.ember.glow(0.30));
        for i in 0..20 {
            let a = (i as f32 + 0.5) / 20.0 * TAU;
            let (near, far) = (0.30 + 0.05 * (i % 2) as f32, (lens(a) * 0.90).min(out - 0.05) * if i % 2 == 0 { 1.0 } else { 0.86 });
            if a.cos().abs() > 0.24 {
                let side = Vec2::angled(a + PI * 0.5);
                d.lay(&[Vec2::angled(a) * near, Vec2::angled(a) * far - side * 0.045, Vec2::angled(a) * (far * 0.97), Vec2::angled(a) * far + side * 0.045], z * 2.0, if i % 2 == 0 { k.fire.glow(0.45) } else { k.ember.shade(-0.45).glow(0.15) });
            }
        }
    } else {
        // Light falls through slits between the flames.
        let n = [22, 11][ring];
        let mut open = vec![disc(hole, 30)];
        for i in 0..n {
            let a = (i as f32 + 0.96) / n as f32 * TAU;
            let r = [1.66, 1.255][ring];
            let far = [0.13, 0.055][ring];
            if (a.sin() * r).abs() > 0.42 && a.cos().abs() > 0.10 {
                let (v, s) = (Vec2::angled(a), Vec2::angled(a + PI * 0.5));
                open.push(vec![v * (r - far), v * r + s * 0.032, v * (r + far), v * r - s * 0.032]);
            }
        }
        d.lay_open(&disc(out, 40), &open, 0.0, stone);
        // A rim on both sides, in stones.
        let count = [20, 14][ring];
        for i in 0..count {
            let (a, b) = ((i as f32 + 0.07) / count as f32 * TAU, (i as f32 + 0.93) / count as f32 * TAU);
            let (r, w) = (out - 0.012, 0.075);
            d.lay(&[Vec2::angled(a) * (r - w), Vec2::angled(b) * (r - w), Vec2::angled(b) * r, Vec2::angled(a) * r], z, stone.shade(if i % 2 == 0 { 0.10 } else { -0.10 }));
        }
        let reach = [RINGS[ring][0] - 0.10, RINGS[ring][1] + 0.004];
        // The flames go around, but not where the slits are: they are cut in tongues.
        let tongues = 22;
        for i in 0..tongues {
            let (a, b) = ((i as f32 + 0.02) / tongues as f32 * TAU, (i as f32 + 0.90) / tongues as f32 * TAU);
            let mut l: Line = (0..5).map(|j| lerp(a, b, j as f32 / 4.0)).map(|a| Vec2::angled(a) * flames(a).clamp(reach[1] + 0.004, reach[0])).collect();
            // On the outer ring only the tips are left of them.
            if l.iter().any(|p| p.length() > reach[1] + 0.03) {
                l.extend([Vec2::angled(b) * reach[1], Vec2::angled(a) * reach[1]]);
                d.lay(&l, z * 1.1, k.gold.shade(if i % 2 == 0 { 0.0 } else { -0.22 }).tilt((a + b).cos() * 0.3, 0.2));
            }
        }
        for side in [0.0, PI] {
            for (grow, z, paint) in [(1.10, z * 2.2, k.black), (0.985, z * 3.3, k.ember.glow(0.30))] {
                let l = on_ring(&|a| lens(a) * grow, [out - 0.004, hole + 0.004], side - 1.3, side + 1.3, 16);
                if l.len() > 3 {
                    d.lay(&l, z, paint);
                }
            }
            for i in 0..7 {
                let a = side + (i as f32 - 3.0) * 0.115;
                let (near, far) = (hole + 0.03, (lens(a) * 0.93).min(out - 0.02));
                if far > near + 0.08 {
                    let s = Vec2::angled(a + PI * 0.5) * 0.035;
                    d.lay(&[Vec2::angled(a) * near - s * 0.7, Vec2::angled(a) * far, Vec2::angled(a) * near + s * 0.7], z * 4.4, if i % 2 == 0 { k.fire.glow(0.45) } else { k.ember.shade(-0.45).glow(0.15) });
                }
            }
        }
    }
    // The sword: every ring carries its own pieces of it.
    let (tip, blade, grip) = (-1.84, 0.98, 1.60);
    let shapes = [
        (poly(&[(0.0, tip), (0.105, tip + 0.34), (0.125, blade), (-0.125, blade), (-0.105, tip + 0.34)]), 5.0, k.steel.tilt(-0.3, 0.1)),
        (poly(&[(0.0, tip + 0.03), (0.095, tip + 0.34), (0.112, blade), (0.0, blade)]), 6.0, k.steel.shade(-0.38).tilt(0.5, 0.0)),
        (poly(&[(-0.075, blade), (0.075, blade), (0.06, grip), (-0.06, grip)]), 6.0, k.wood.shade(-0.25)),
        (poly(&[(-0.50, blade - 0.17), (-0.16, blade - 0.02), (0.16, blade - 0.02), (0.50, blade - 0.17), (0.36, blade + 0.10), (-0.36, blade + 0.10)]), 7.0, k.iron.shade(0.18)),
        (poly(&[(0.0, grip - 0.08), (0.13, grip + 0.07), (0.0, 1.84), (-0.13, grip + 0.07)]), 7.0, k.iron.shade(0.28)),
    ];
    for (l, up, paint) in shapes {
        // What lies between two heights belongs to this ring: one piece in the middle, two on the others.
        let strip_of = |low: f32, high: f32| part(&part(&l, vec2(0.0, low), vec2(0.0, 1.0)), vec2(0.0, high), vec2(0.0, -1.0));
        let (near, far) = (hole + 0.006, out - 0.01);
        let cut = if ring == 2 { vec![strip_of(-far, far)] } else { vec![strip_of(near, far), strip_of(-far, -near)] };
        for c in cut {
            if c.len() > 2 && bounds(&c).1.y - bounds(&c).0.y > 0.01 {
                d.lay(&c, z * up, paint);
            }
        }
    }
    d
}

/// Everything around the rings: arches of stone, two knights, wings of blades, a skull with horns.
fn gate_frame(b: &mut Body, k: &Inks, rng: &mut Rng) {
    let mid = vec2(0.0, 2.6);
    let round = |r: f32| -> Line { disc(r, 30).iter().map(|p| *p + mid).collect() };
    let mut d = Desk::new(0.02);
    d.lay(&disc(2.0, 24).iter().map(|p| *p + mid).collect::<Line>(), 0.0, k.black.shade(-0.45));
    b.sheet(0, -0.20, d);

    let mut d = Desk::new(0.022);
    let side = |s: f32| -> Line { poly(&[(s * 2.42, 0.0), (s * 2.36, 1.1), (s * 2.46, 2.2), (s * 2.38, 3.3), (s * 2.18, 3.75), (s * 2.0, 4.15), (s * 1.55, 4.42), (s * 1.05, 4.72), (s * 0.45, 4.86)]) };
    let mut wall = cracked(&side(1.0), 0.4, 0.05, rng);
    let left: Line = side(-1.0).into_iter().rev().collect();
    wall.extend(cracked(&left, 0.4, 0.05, rng));
    // Wings of blades stand behind the wall.
    for s in [-1.0f32, 1.0] {
        for i in 0..6 {
            let a = PI * 0.5 - s * (0.30 + 0.17 * i as f32);
            let long = [1.15, 1.22, 1.16, 1.02, 0.86, 0.70][i];
            let at = vec2(s * (1.05 + 0.10 * i as f32), 3.85 - 0.12 * i as f32);
            let place = Lay { at, turn: a - PI * 0.5, z: -0.14 + 0.03 * (i % 3) as f32, ..Lay::default() };
            d.on(place, |d| {
                let l = poly(&[(-0.10, 0.0), (0.10, 0.0), (0.13, long * 0.45), (0.0, long), (-0.09, long * 0.5)]);
                d.lay(&l, 0.0, k.steel.shade(-0.22 - 0.10 * (i % 2) as f32));
                d.lay(&part(&l, vec2(0.01, 0.0), vec2(1.0, 0.0)), 0.02, k.steel.shade(-0.55).tilt(0.5, 0.0));
            });
        }
    }
    d.lay_open(&wall, &[round(1.945)], 0.0, k.rock.shade(-0.34));
    for row in 0..12 {
        for i in 0..12 {
            let (x, y) = (-2.5 + 0.44 * i as f32 + 0.22 * (row % 2) as f32, 0.02 + 0.39 * row as f32);
            let c = [vec2(x + 0.015, y + 0.015), vec2(x + 0.425, y + 0.015), vec2(x + 0.425, y + 0.375), vec2(x + 0.015, y + 0.375)];
            if c.iter().all(|p| holds(&wall, *p) && (*p - mid).length() > 2.26) && rng.chance(0.52) {
                block(&mut d, c, 0.03, k.rock.shade(-0.16), rng);
            }
        }
    }
    // Two circles of wedges, the front one with thorns.
    let n = 26;
    for i in 0..n {
        let (a, e) = ((i as f32 + 0.04) / n as f32 * TAU, (i as f32 + 0.96) / n as f32 * TAU);
        let far = if i % 2 == 0 { 2.31 } else { 2.24 };
        let c = [Vec2::angled(a) * 1.99, Vec2::angled(e) * 1.99, Vec2::angled(e) * far, Vec2::angled(a) * far].map(|p| p + mid);
        d.lay(&c, 0.10 + 0.03 * (i % 2) as f32, k.rock.shade(if i % 2 == 0 { 0.08 } else { -0.10 } - 0.06 * rng.unit()).tilt((a + e).cos() * 0.3, (a * 0.5 + e * 0.5).sin() * 0.3));
        if i % 2 == 0 {
            let v = Vec2::angled((a + e) * 0.5);
            let s = vec2(-v.y, v.x) * 0.055;
            d.lay(&[mid + v * 2.06 - s, mid + v * 2.06 + s, mid + v * 2.27], 0.17, k.iron.shade(0.15));
        }
    }
    d.lay_open(&round(2.05), &[round(1.925)], 0.18, k.iron.shade(0.05));
    d.lay_open(&round(2.005), &[round(1.955)], 0.20, k.gold.shade(-0.1));
    b.sheet(0, 0.0, d);

    let mut d = Desk::new(0.014);
    d.on(lay(0.0, 4.40), |d| {
        let l = broken(&poly(&[(-0.62, 0.02), (-0.30, -0.16), (0.30, -0.16), (0.62, 0.02), (0.50, 0.30), (0.0, 0.46), (-0.50, 0.30)]), 0.3, 0.03, rng);
        rock(d, &l, 0.0, k.rock.shade(-0.05), 1, rng);
        for s in [-1.0, 1.0] {
            horn(d, &[vec2(s * 0.12, 0.24), vec2(s * 0.52, 0.16), vec2(s * 0.86, 0.28), vec2(s * 0.95, 0.62)], 0.17, 0.08, k.bone.shade(-0.16));
        }
        skull(d, lay(0.0, -0.14).size(0.58).z(0.14), k.bone, k.ember.glow(0.9));
    });
    for s in [-1.0, 1.0] {
        d.on(lay(s * 1.98, 0.30).wide(s, 1.0), |d| {
            d.on(lay(0.0, -0.32), |d| ledge(d, 1.0, 0.46, 0.0, k.rock.shade(0.02), rng));
            knight(d, lay(0.0, 0.10).size(1.72).z(0.09), k.rock.shade(0.08), k.steel, k.ember.glow(1.0));
        });
        chain(&mut d, vec2(s * 1.62, 4.28), vec2(s * 2.12, 2.35), 0.32, 0.12, k.iron.shade(0.1));
        lantern(&mut d, lay(s * 2.14, 2.38).size(0.72).z(0.13), k.iron, k.fire);
    }
    for (i, (w, y, h)) in [(3.0f32, 0.22, 0.20), (3.9, 0.10, 0.18), (4.9, -0.06, 0.20)].into_iter().enumerate() {
        let l = broken(&slab(w, h), w / 8.0, 0.018, rng);
        d.on(lay(0.0, y).z(0.20 + 0.09 * i as f32), |d| rock(d, &l, 0.0, k.rock.shade(0.10 - 0.09 * i as f32), 1, rng));
    }
    b.sheet(0, 0.24, d);
}

/// A curved roof, `w` wide and `h` high, its corners turned up like horns; `ridge` is half its flat top.
fn roof(d: &mut Desk, w: f32, h: f32, ridge: f32, tile: Paint, trim: Paint) {
    let (a, z) = (w * 0.5, d.thick);
    let upper = |s: f32| h * (1.0 - s).max(0.0).powf(1.55) + 0.30 * h.min(0.7) * s.powi(6);
    let eave = |s: f32| -0.13 * h.min(0.7) + 0.34 * h.min(0.7) * s.powi(4);
    let at = |s: f32| ridge + (a - ridge) * s;
    let n = 9;
    let mut l: Line = (0..=n).map(|i| { let s = i as f32 / n as f32; vec2(at(s), upper(s)) }).rev().collect();
    l.extend((0..=n).map(|i| { let s = i as f32 / n as f32; vec2(-at(s), upper(s)) }));
    let low = |x: f32| eave((x.abs() / a).min(1.0));
    let under: Line = (0..=18).map(|i| { let x = lerp(-a, a, i as f32 / 18.0); vec2(x, low(x)) }).collect();
    l.extend(&under);
    d.lay(&l, 0.0, tile.shade(-0.35));
    // Rows of tiles run down from the ridge.
    let m = ((w / 0.27) as usize).clamp(8, 24);
    for i in 0..m {
        let (x0, x1) = (lerp(-a, a, (i as f32 + 0.10) / m as f32), lerp(-a, a, (i as f32 + 0.90) / m as f32));
        let top = |x: f32| {
            let s = ((x.abs() / a) * 1.0).min(1.0);
            // Up along a line that bends to the ridge.
            let q = s * 0.62;
            vec2(x.signum() * (ridge * (x.abs() / a) + (a - ridge) * q * 0.62), h * (1.0 - q * 0.62).powf(1.55) * 0.985)
        };
        let (t0, t1) = (top(x0), top(x1));
        let half = |t: Vec2, x: f32| vec2(lerp(t.x, x, 0.62), lerp(t.y, low(x), 0.62) - 0.055 * h);
        let quad = [vec2(x0, low(x0) + 0.01), vec2(x1, low(x1) + 0.01), half(t1, x1), t1, t0, half(t0, x0)];
        d.lay(&quad, z * (1.0 + 0.5 * (i % 2) as f32), tile.shade(if i % 2 == 0 { 0.10 } else { -0.12 }).tilt(-0.25 + 0.5 * i as f32 / m as f32, 0.25));
    }
    let edge = strip(&under, 0.085, 0.085);
    d.lay(&edge, z * 3.0, trim);
    for i in (0..m).step_by(2) {
        let x = lerp(-a, a, (i as f32 + 1.0) / m as f32);
        d.lay(&poly(&[(x - 0.05, low(x) - 0.02), (x + 0.05, low(x) - 0.02), (x, low(x) - 0.15)]), z * 3.6, trim.shade(-0.2));
    }
    for s in [-1.0, 1.0] {
        let p = vec2(s * a, eave(1.0) + 0.02);
        horn(d, &[p - vec2(s * 0.30, 0.10), p, p + vec2(s * 0.18, 0.10), p + vec2(s * 0.16, 0.34)], 0.14, z * 4.0, trim);
        d.lay(&strip(&[vec2(s * ridge, h * 0.96), vec2(s * (ridge + (a - ridge) * 0.42), upper(0.42) + 0.02), vec2(s * at(0.97), upper(0.97) + 0.03)], 0.10, 0.09), z * 3.2, trim.shade(0.06));
    }
    d.lay(&poly(&[(-ridge - 0.10, h - 0.05), (ridge + 0.10, h - 0.05), (ridge + 0.17, h + 0.09), (-ridge - 0.17, h + 0.09)]), z * 4.0, trim);
}

/// A tower with several roofs, 7 m wide and 9 m high, as in the first picture of the user.
pub fn temple(hues: &Hues, rng: &mut Rng) -> Item {
    let k = Inks::new(hues);
    let mut d = Desk::new(0.018);
    let (red, deep) = (ink(hues, Hue::Leaf0), ink(hues, Hue::Leaf1).shade(-0.38));
    let trim = Paint::new(mix_rgb(red.top, k.fire.top, 0.35)).shade(0.10);
    // From the top downwards, so that every roof covers the storey below it.
    let mut y = 1.75;
    for (i, (w, h, wide, high)) in [(4.7, 0.98, 6.7, 0.86), (3.6, 0.80, 5.2, 0.76), (2.55, 0.70, 3.95, 0.70), (1.55, 0.62, 2.75, 1.18)].into_iter().enumerate() {
        let a = w * 0.5;
        let z = 0.16 * (3 - i) as f32;
        d.on(lay(0.0, y).z(z), |d| {
            let t = d.thick;
            d.lay(&poly(&[(-a, -0.12), (a, -0.12), (a, h + 0.12), (-a, h + 0.12)]), 0.0, deep);
            let n = [7, 5, 4, 3][i];
            for c in 0..n {
                let (x0, x1) = (lerp(-a, a, c as f32 / n as f32) + 0.12, lerp(-a, a, (c + 1) as f32 / n as f32) - 0.12);
                if c % 2 == 0 || rng.chance(0.35) {
                    d.lay(&poly(&[(x0, 0.16), (x1, 0.16), (x1, h * 0.72), ((x0 + x1) * 0.5, h * 0.84), (x0, h * 0.72)]), t, k.fire.glow(0.75));
                    for q in 1..3 {
                        let x = lerp(x0, x1, q as f32 / 3.0);
                        d.lay(&poly(&[(x - 0.016, 0.16), (x + 0.016, 0.16), (x + 0.016, h * 0.80), (x - 0.016, h * 0.80)]), t * 2.0, deep);
                    }
                    d.lay(&poly(&[(x0, h * 0.44), (x1, h * 0.44), (x1, h * 0.49), (x0, h * 0.49)]), t * 2.4, deep);
                } else {
                    d.lay(&poly(&[(x0, 0.16), (x1, 0.16), (x1, h * 0.72), ((x0 + x1) * 0.5, h * 0.84), (x0, h * 0.72)]), t, k.black.shade(-0.1));
                }
            }
            for c in 0..=n {
                let x = lerp(-a + 0.05, a - 0.05, c as f32 / n as f32);
                d.lay(&poly(&[(x - 0.075, -0.12), (x + 0.075, -0.12), (x + 0.065, h), (x - 0.065, h)]), t * 3.0, red.shade(if c * 2 < n { 0.06 } else { -0.10 }));
                // Brackets carry the roof.
                d.lay(&poly(&[(x - 0.07, h - 0.24), (x + 0.07, h - 0.24), (x + 0.22, h + 0.05), (x - 0.22, h + 0.05)]), t * 3.8, trim.shade(-0.30));
            }
            // A gallery with a rail runs around it.
            let g = a + 0.24;
            for c in 0..=(n * 2) {
                let x = lerp(-g, g, c as f32 / (n * 2) as f32);
                d.lay(&poly(&[(x - 0.024, -0.08), (x + 0.024, -0.08), (x + 0.024, 0.24), (x - 0.024, 0.24)]), t * 5.0, red.shade(-0.12));
            }
            d.lay(&poly(&[(-g - 0.05, 0.22), (g + 0.05, 0.22), (g + 0.05, 0.29), (-g - 0.05, 0.29)]), t * 6.0, trim);
            d.lay(&poly(&[(-g - 0.05, -0.12), (g + 0.05, -0.12), (g + 0.05, -0.03), (-g - 0.05, -0.03)]), t * 6.0, trim.shade(-0.15));
            d.on(lay(0.0, h + 0.05).z(t * 7.0), |d| roof(d, wide, high, a * 0.50 * if i == 3 { 0.16 } else { 1.0 }, red, trim));
        });
        y += h + high * 0.80;
    }
    d.lay(&poly(&[(-0.09, y - 0.1), (0.09, y - 0.1), (0.05, y + 0.45), (0.0, 9.0), (-0.05, y + 0.45)]), 0.10, k.iron.shade(0.1));
    for (s, w) in [(0.10, 0.26), (0.30, 0.20), (0.48, 0.14)] {
        d.lay(&poly(&[(-w, y + s), (0.0, y + s - 0.07), (w, y + s), (0.0, y + s + 0.10)]), 0.13, k.gold);
    }
    // The rock and the walls it stands on, with a gate of arches inside arches.
    let crag = broken(&poly(&[(-3.5, -0.8), (3.5, -0.8), (3.3, 0.5), (3.02, 1.30), (2.85, 1.72), (-2.85, 1.72), (-3.05, 1.25), (-3.35, 0.4)]), 0.5, 0.06, rng);
    let z = 0.72;
    let door = |w: f32, h: f32| arch(w, h * 0.55, h * 0.45, 14, false);
    d.lay_open(&crag, &[door(2.10, 1.62).into_iter().map(|p| p - vec2(0.0, 0.3)).collect()], z, k.rock.shade(-0.18));
    let free: Line = crag.clone();
    for row in 0..4 {
        for i in 0..12 {
            let (x, y) = (-3.45 + 0.60 * i as f32 + 0.30 * (row % 2) as f32, 0.02 + 0.41 * row as f32);
            let c = [vec2(x + 0.02, y + 0.02), vec2(x + 0.58, y + 0.02), vec2(x + 0.58, y + 0.39), vec2(x + 0.02, y + 0.39)];
            if c.iter().all(|p| holds(&free, *p) && p.x.abs() > 1.36) && rng.chance(0.85) {
                block(&mut d, c, z + 0.03, k.rock.shade(-0.04), rng);
            }
        }
    }
    for (i, (w, h, paint)) in [(1.35, 1.12, red.shade(-0.62)), (1.66, 1.38, red.shade(-0.42)), (2.0, 1.62, red.shade(-0.18)), (2.42, 1.90, red.shade(0.02))].into_iter().enumerate() {
        let l = between(&door(w + 0.10, h + 0.05), &door(w - 0.36, h - 0.22));
        d.lay(&l, z - 0.30 + 0.12 * i as f32, paint);
    }
    d.lay(&door(1.1, 0.95), z - 0.36, k.fire.glow(0.85));
    d.lay(&door(0.55, 0.72), z - 0.33, k.core);
    for (i, w) in [1.7, 2.1, 2.5].into_iter().enumerate() {
        d.on(lay(0.0, 0.16 - 0.13 * i as f32).z(z + 0.12 + 0.07 * i as f32), |d| {
            d.lay(&poly(&[(-w * 0.5, -0.2), (w * 0.5, -0.2), (w * 0.5, 0.0), (-w * 0.5, 0.0)]), 0.0, k.rock.shade(0.10 - 0.08 * i as f32));
        });
    }
    d.lay(&poly(&[(-2.95, 1.66), (2.95, 1.66), (3.02, 1.80), (-3.02, 1.80)]), z + 0.10, trim.shade(-0.1));
    for s in [-1.0, 1.0] {
        let l = needle(0.9, 1.5, s * 0.1, 0.8, rng);
        d.on(lay(s * 3.0, 0.0).z(z + 0.10), |d| rock(d, &l, 0.0, k.dark, 2, rng));
        lantern(&mut d, lay(s * 1.52, 1.42).size(0.85).z(z + 0.16), k.iron, k.fire);
    }
    Item::new(d, 3.4).gap(1.5).hop(0.25).lamp(0.0, 1.0, 5.0, hues[Hue::Fire].map(|v| v * 1.8))
}

fn coin(d: &mut Desk, at: Vec2, r: f32, turn: f32, flat: f32, z: f32, gold: Paint) {
    d.on(lay(at.x, at.y).turn(turn).z(z), |d| {
        let l: Line = disc(r, 7).iter().map(|p| vec2(p.x, p.y * flat)).collect();
        d.lay(&l, 0.0, gold);
        let inner: Line = disc(r * 0.62, 5).iter().map(|p| vec2(p.x, p.y * flat)).collect();
        d.lay(&inner, d.thick * 0.8, gold.shade(-0.25));
    });
}

/// A crown with thorns, one unit wide.
fn crown(d: &mut Desk, place: Lay, k: &Inks) {
    d.on(place, |d| {
        let z = d.thick;
        d.lay(&poly(&[(-0.46, 0.0), (0.46, 0.0), (0.52, 0.24), (0.36, 0.22), (0.24, 0.30), (0.0, 0.20), (-0.24, 0.30), (-0.36, 0.22), (-0.52, 0.24)]), 0.0, k.gold.shade(-0.45));
        d.lay(&poly(&[(-0.44, -0.05), (0.44, -0.05), (0.60, 0.62), (0.36, 0.24), (0.26, 0.76), (0.10, 0.26), (0.0, 0.92), (-0.10, 0.26), (-0.26, 0.76), (-0.36, 0.24), (-0.60, 0.62)]), z, k.gold);
        d.lay(&poly(&[(-0.45, -0.08), (0.45, -0.08), (0.47, 0.08), (-0.47, 0.08)]), z * 2.0, k.gold.shade(0.2));
        for (x, g) in [(-0.27, k.gem), (0.0, k.ember.glow(0.8)), (0.27, k.gem)] {
            d.lay(&poly(&[(x - 0.07, 0.0), (x, -0.06), (x + 0.07, 0.0), (x, 0.07)]), z * 3.0, g);
        }
    });
}

/// A cup, one unit high.
fn cup(d: &mut Desk, place: Lay, k: &Inks) {
    d.on(place, |d| {
        let z = d.thick;
        d.lay(&poly(&[(-0.26, 0.0), (0.26, 0.0), (0.07, 0.12), (0.06, 0.40), (0.30, 0.58), (0.36, 1.0), (-0.36, 1.0), (-0.30, 0.58), (-0.06, 0.40), (-0.07, 0.12)]), 0.0, k.gold.tilt(-0.3, 0.1));
        d.lay(&poly(&[(0.03, 0.10), (0.04, 0.40), (0.26, 0.60), (0.32, 0.97), (0.12, 0.97)]), z, k.gold.shade(-0.38).tilt(0.5, 0.0));
        d.lay(&poly(&[(-0.38, 0.90), (0.38, 0.90), (0.39, 1.02), (-0.39, 1.02)]), z * 2.0, k.gold.shade(0.22));
        d.lay(&poly(&[(-0.08, 0.72), (0.0, 0.62), (0.08, 0.72), (0.0, 0.84)]), z * 2.0, k.ember.glow(0.7));
    });
}

/// Gold, crowns, cups and swords in a heap 5 m wide and 1.8 m high.
pub fn hoard(hues: &Hues, rng: &mut Rng) -> Item {
    let k = Inks::new(hues);
    let mut d = Desk::new(0.014);
    let heaps = [(0.2f32, 2.45f32, 1.30f32), (-0.75, 1.75, 1.00), (0.95, 1.60, 0.82), (-0.15, 2.0, 0.55), (0.35, 2.35, 0.28)];
    // Every heap is brighter than the one behind it; in between it is dark, that is where the treasures stand.
    let tones = [-0.62, -0.46, -0.34, -0.20, -0.06];
    let blades = [(-0.95, 1.00, 0.35, 0usize), (0.25, 1.30, -0.10, 0), (1.30, 0.80, -0.50, 0), (-1.80, 0.50, 0.55, 1), (1.95, 0.42, -0.72, 2)];
    for (n, (x, w, h)) in heaps.into_iter().enumerate() {
        let z = 0.17 * n as f32;
        for (bx, y, a, _) in blades.iter().filter(|b| b.3 == n) {
            sword(&mut d, Lay { at: vec2(*bx, *y - 0.55), turn: *a, z: z - 0.05, ..Lay::default() }, 1.30, k.steel, k.gold.shade(-0.1));
        }
        match n {
            1 => crown(&mut d, lay(-0.80, 0.92).turn(0.12).size(0.86).z(z - 0.08), &k),
            2 => {
                cup(&mut d, lay(0.98, 0.62).turn(-0.18).size(0.86).z(z - 0.08), &k);
                shield(&mut d, lay(1.75, 0.60).size(0.50).z(z - 0.10), k.cloth, k.iron, rng);
            }
            3 => {
                skull(&mut d, lay(0.05, 0.40).turn(0.10).size(0.66).z(z - 0.08), k.bone, k.black);
                crown(&mut d, lay(-0.01, 1.00).turn(0.10).size(0.52).z(z - 0.02), &k);
                cup(&mut d, lay(-1.50, 0.26).turn(0.42).size(0.66).z(z - 0.08), &k);
            }
            _ => {}
        }
        let crest: Line = (0..=16).map(|i| {
            let t = i as f32 / 16.0;
            vec2(x + lerp(w, -w, t), h * (t * PI).sin().max(0.0).powf(0.75) * rng.range(0.90, 1.06))
        }).collect();
        let gold = k.gold.shade(tones[n]);
        d.lay(&teeth(&hang(crest.clone(), -0.4), 0.17, 0.040, 0.03, rng), z, Paint { low: gold.shade(-0.45).low, ..gold });
        // Coins lie along the edge like scales, some of them stand.
        for (i, p) in crest.iter().enumerate().filter(|(i, p)| p.y > 0.05 && (n > 1 || i % 2 == 0)) {
            coin(&mut d, *p + vec2(0.04 * rng.signed(), -0.02), rng.range(0.080, 0.120), rng.signed() * 0.8, rng.range(0.35, 1.0), z + 0.025 + 0.012 * (i % 2) as f32, gold.shade(rng.range(0.05, 0.40)));
        }
        for _ in 0..6 {
            let t = rng.range(0.15, 0.85);
            let y = h * (t * PI).sin().max(0.0).powf(0.75) * rng.range(0.20, 0.75);
            coin(&mut d, vec2(x + lerp(-w, w, t), y), rng.range(0.07, 0.11), rng.signed(), rng.range(0.3, 1.0), z + 0.03, gold.shade(rng.range(0.15, 0.50)));
        }
        let (gx, g) = (x + rng.signed() * w * 0.5, if n % 2 == 0 { k.gem } else { k.ember.glow(0.5) });
        d.on(lay(gx, h * 0.42).turn(rng.signed()).z(z + 0.05), |d| {
            d.lay(&poly(&[(-0.13, 0.0), (0.0, -0.13), (0.13, 0.0), (0.08, 0.09), (-0.08, 0.09)]), 0.0, g);
            d.lay(&poly(&[(-0.06, 0.02), (0.0, -0.09), (0.06, 0.02), (0.0, 0.06)]), 0.02, g.shade(0.35));
        });
    }
    chain(&mut d, vec2(-1.1, 0.52), vec2(-0.35, 0.14), 0.10, 0.75, k.gold.shade(0.1));
    chain(&mut d, vec2(0.9, 0.46), vec2(1.55, 0.08), 0.10, 0.75, k.gold.shade(0.1));
    Item::new(d, 2.5).lamp(0.0, 2.3, 5.0, hues[Hue::Fire].map(|v| v * 0.8)).hop(0.4)
}

/// A huge bell between two carved posts, 4 m wide and 4.5 m high. Joint 0 is the frame, joint 1 the bell,
/// which swings around its upper end, joint 2 the beam on ropes that strikes it: it hits the bell when it
/// is turned by about 0.2.
pub fn bell(hues: &Hues, rng: &mut Rng) -> Body {
    let k = Inks::new(hues);
    let mut b = Body::default();
    b.joint(None, 0.0, 0.0);
    b.joint(Some(0), 0.0, 3.6);
    b.joint(Some(0), -1.6, 3.6);
    let wood = Paint::new(mix_rgb(k.wood.top, ink(hues, Hue::Leaf0).top, 0.22)).of(Stuff::Bark);
    let mut d = Desk::new(0.016);
    for s in [-1.0f32, 1.0] {
        beam(&mut d, vec2(s * 1.84, -0.4), vec2(s * 1.68, 4.05), 0.38, 0.0, wood.shade(if s < 0.0 { 0.02 } else { -0.12 }), rng);
        // Carved: a row of teeth, iron, and a slit that looks at everybody.
        for i in 0..5 {
            let y = 0.85 + 0.36 * i as f32;
            let x = s * (1.84 - 0.036 * y);
            d.lay(&poly(&[(x - 0.14, y), (x + 0.14, y), (x, y + 0.24)]), 0.05, wood.shade(-0.38));
            d.lay(&poly(&[(x - 0.06, y + 0.03), (x + 0.06, y + 0.03), (x, y + 0.15)]), 0.07, k.ember.shade(-0.1).glow(0.25));
        }
        for y in [0.55, 2.85] {
            let x = s * (1.84 - 0.036 * y);
            d.lay(&poly(&[(x - 0.24, y - 0.08), (x + 0.24, y - 0.08), (x + 0.23, y + 0.09), (x - 0.23, y + 0.09)]), 0.06, k.iron);
            nails(&mut d, &[(x - 0.14, y), (x, y), (x + 0.14, y)], 0.032, 0.09, k.iron);
        }
        beam(&mut d, vec2(s * 1.66, 2.75), vec2(s * 1.05, 3.72), 0.17, 0.03, wood.shade(-0.2), rng);
        d.on(lay(s * 1.86, -0.25).z(0.10), |d| ledge(d, 0.95, 0.62, 0.0, k.rock.shade(-0.05), rng));
        rubble_foot(&mut d, &k, s * 1.86, rng);
    }
    beam(&mut d, vec2(-1.75, 3.30), vec2(1.75, 3.30), 0.20, -0.04, wood.shade(-0.25), rng);
    // The upper beam is bent like a horn, and a head looks out of each of its ends.
    let bow = curve(&poly(&[(-2.02, 4.10), (-1.2, 3.92), (0.0, 3.86), (1.2, 3.92), (2.02, 4.10)]), 4);
    d.lay(&strip(&bow, 0.40, 0.40), 0.10, wood.shade(0.06));
    let up: Line = bow.iter().map(|p| *p + vec2(0.0, 0.24)).collect();
    d.lay(&strip(&up, 0.13, 0.13), 0.13, k.iron.shade(0.05));
    for i in 0..9 {
        let p = bow[(i * (bow.len() - 1)) / 8];
        d.lay(&poly(&[(p.x - 0.12, p.y - 0.13), (p.x + 0.12, p.y - 0.13), (p.x, p.y + 0.12)]), 0.13, wood.shade(-0.35));
    }
    let mut carved = k;
    carved.bone = wood.shade(0.10).of(Stuff::Card);
    for s in [-1.0, 1.0] {
        d.on(lay(s * 1.42, 3.80).wide(s, 1.0).z(0.18), |d| beast_skull(d, lay(0.0, 0.0).size(0.56), &carved, k.ember));
    }
    d.lay(&strip(&[vec2(0.0, 3.95), vec2(0.0, 3.52)], 0.24, 0.24), 0.17, k.iron);
    b.sheet(0, 0.0, d);

    let mut d = Desk::new(0.015);
    let bronze = Paint::new(mix_rgb(k.gold.top, [0.42, 0.27, 0.14], 0.55)).foil(0.6);
    d.lay(&strip(&curve(&poly(&[(-0.16, -0.18), (-0.15, 0.02), (0.0, 0.10), (0.15, 0.02), (0.16, -0.18)]), 3), 0.10, 0.10), 0.0, k.iron.shade(0.1));
    let side = [(0.20, -0.14), (0.47, -0.24), (0.58, -0.48), (0.63, -0.95), (0.69, -1.40), (0.80, -1.70), (0.92, -1.94)];
    let body: Line = side.iter().rev().map(|p| vec2(p.0, p.1)).chain(side.iter().map(|p| vec2(-p.0, p.1))).collect();
    d.lay(&poly(&[(-0.90, -1.92), (-0.5, -2.02), (0.0, -2.05), (0.5, -2.02), (0.90, -1.92), (0.0, -1.80)]), -0.03, k.black);
    d.lay(&body, 0.02, bronze.tilt(-0.35, 0.1));
    for (x0, x1, shade, tilt) in [(-0.62f32, -0.30f32, 0.16, -0.3), (0.12, 0.42, -0.20, 0.3), (0.42, 1.0, -0.42, 0.6)] {
        let l = |x: f32, y: f32| x * (0.62 + 0.38 * ((-y - 0.2) / 1.7).clamp(0.0, 1.0));
        let strip_: Line = [(-0.30, 0), (-1.0, 0), (-1.90, 0), (-1.90, 1), (-1.0, 1), (-0.30, 1)].iter().map(|(y, s)| vec2(l(if *s == 0 { x0 } else { x1.min(0.88) }, *y), *y)).collect();
        d.lay(&strip_, 0.045, bronze.shade(shade).tilt(tilt, 0.0));
    }
    let across = |y: f32| {
        let i = side.iter().position(|p| p.1 <= y).unwrap_or(side.len() - 1).max(1);
        let (a, b) = (side[i - 1], side[i]);
        lerp(a.0, b.0, ((y - a.1) / (b.1 - a.1)).clamp(0.0, 1.0))
    };
    for (y, h) in [(-0.34f32, 0.07f32), (-0.86, 0.08), (-1.46, 0.08), (-1.84, 0.11)] {
        let (a, c) = (across(y) + 0.02, across(y - h) + 0.02);
        d.lay(&poly(&[(-c, y - h), (0.0, y - h - 0.03), (c, y - h), (a, y), (0.0, y - 0.03), (-a, y)]), 0.07, bronze.shade(0.24));
    }
    for i in 0..5 {
        let x = lerp(-0.42, 0.42, i as f32 / 4.0);
        for y in [-0.52, -0.70] {
            d.lay(&poly(&[(x - 0.05, y), (x, y - 0.06), (x + 0.05, y), (x, y + 0.06)]), 0.08, bronze.shade(0.30 - 0.12 * i as f32));
        }
    }
    // The sign on it: horns and a slit.
    for s in [-1.0, 1.0] {
        horn(&mut d, &[vec2(s * 0.07, -1.30), vec2(s * 0.30, -1.32), vec2(s * 0.42, -1.12), vec2(s * 0.34, -0.98)], 0.10, 0.08, bronze.shade(0.30));
    }
    d.lay(&poly(&[(0.0, -1.42), (0.08, -1.20), (0.0, -0.98), (-0.08, -1.20)]), 0.08, k.ember.glow(0.5));
    let crack = cracked(&poly(&[(0.52, -1.98), (0.44, -1.72), (0.52, -1.52), (0.42, -1.32)]), 0.14, 0.03, rng);
    d.lay(&strip(&crack, 0.06, 0.012), 0.11, k.black);
    b.sheet(1, 0.20, d);

    let mut d = Desk::new(0.012);
    for x in [-0.42, 0.34] {
        d.lay(&rope(vec2(x * 0.35, 0.0), vec2(x, -1.40), 0.0, 0.05), 0.0, k.wood.shade(0.35).of(Stuff::Strips));
        d.lay(&poly(&[(x - 0.06, -1.70), (x + 0.06, -1.70), (x + 0.06, -1.33), (x - 0.06, -1.33)]), 0.07, k.wood.shade(0.30).of(Stuff::Strips));
    }
    beam(&mut d, vec2(-0.62, -1.52), vec2(0.50, -1.52), 0.28, 0.03, wood.shade(0.12), rng);
    d.lay(&poly(&[(0.40, -1.68), (0.60, -1.66), (0.66, -1.52), (0.60, -1.38), (0.40, -1.36)]), 0.06, k.iron.shade(0.12));
    for x in [-0.20, 0.12] {
        d.lay(&poly(&[(x - 0.045, -1.68), (x + 0.045, -1.68), (x + 0.045, -1.36), (x - 0.045, -1.36)]), 0.06, k.iron);
    }
    b.sheet(2, 0.30, d);
    b
}

fn rubble_foot(d: &mut Desk, k: &Inks, x: f32, rng: &mut Rng) {
    d.on(lay(x, 0.0), |d| rubble(d, 1.1, 0.12, 4, 0.20, k.dark, rng));
}
