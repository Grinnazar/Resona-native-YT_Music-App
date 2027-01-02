//! A worm that lives under the road, thick as a barrel and longer than a house: rings of plates, spikes,
//! and a mouth of four jaws.
//!
//! Its rings always lie on a line. While it stands in its hole, the line is a rod of many springs, each on
//! top of the last, so that every move runs up through it like a wave. When it goes somewhere, its head
//! draws the line and the whole body slides after it, over the road and into the earth. When it dies, the
//! rings are beads on a heavy rope.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::brute::{Burst, Crumbs, Fringe, HIT, Hang, Slabs, against, hurl, quiet, shred, soil};
use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rgb, Rng, Spring, ease, lerp, mix_rgb, noise1, smoothstep};
use crate::tale::saga::air::{Hue, Hues, screen};
use crate::tale::saga::film::{Air, Film, Glow, Place, Quat, Shape, Tone, v3};
use crate::tale::saga::land::Land;
use crate::tale::saga::paper::{Desk, Line, Model, Paint, Stuff, lay, poly};
use crate::tale::saga::props::ink;
use crate::tale::saga::puppet::{Body, Cut, Scene, stand};

/// Rings from the neck to the tail, how far apart they are, and how long all of it is: enough for the way
/// over the road and down again while its tail is still in the hole.
const RINGS: usize = 32;
const LINK: f32 = 0.30;
const LONG: f32 = RINGS as f32 * LINK;
/// Springs from the hole upwards.
const RAIL: usize = 18;
/// How far it stands out of the earth, and how deep its head is when nobody shall see it.
const TALL: f32 = 4.6;
const DEEP: f32 = -1.3;
/// Distance between two points of its way.
const STEP: f32 = 0.10;
/// Its blow hits the road this far in front of the hole.
const REACH: f32 = 1.75;
/// Closer than this it goes back into its hole first; farther away it dives over.
const DIVE: f32 = 5.0;
/// So much deeper it goes before it comes up again: then nothing of its tail is left above the road.
const AWAY: f32 = 2.2;
/// Whoever has to strike does it before the last bit of the body has come out.
const HASTE: f32 = 1.2;

/// The parts of its head, and the first ring after them.
const HEAD: usize = 0;
const JAWS: [usize; 2] = [1, 2];
const BACK: usize = 3;
const FRONT: usize = 4;
const RING: usize = 5;

/// How it holds itself.
#[derive(Debug, Clone, Copy)]
struct Pose {
    /// Angles of its body on the way from the earth to the neck: 0 is up, 1.6 is ahead.
    bend: [f32; 4],
    /// How much of it is out of the earth.
    out: f32,
    /// How wide its jaws are open, and how far it nods.
    jaw: f32,
    nod: f32,
}

const STAND: Pose = Pose { bend: [-0.05, -0.38, 0.10, 1.80], out: TALL, jaw: 0.12, nod: 0.0 };
/// Into the road with its teeth, and how it tears itself loose again.
const BITE: Pose = Pose { bend: [-0.12, 0.04, 2.26, 2.90], out: 4.7, jaw: 1.0, nod: 0.0 };
const TEAR: Pose = Pose { bend: [0.10, -0.30, 0.95, 2.45], out: 4.0, jaw: 0.25, nod: 0.15 };
/// Up, before it dives.
const REAR: Pose = Pose { bend: [0.02, -0.28, -0.22, 1.25], out: 4.75, jaw: 0.45, nod: -0.15 };
const HIDE: Pose = Pose { bend: [0.0, -0.05, 0.05, 0.60], out: DEEP - 0.25, jaw: 0.0, nod: 0.0 };

impl Pose {
    fn mix(&self, o: &Pose, k: f32) -> Pose {
        Pose { bend: std::array::from_fn(|i| lerp(self.bend[i], o.bend[i], k)), out: lerp(self.out, o.out, k), jaw: lerp(self.jaw, o.jaw, k), nod: lerp(self.nod, o.nod, k) }
    }
}

/// How it gets there.
#[derive(Debug, Clone, Copy)]
enum Urge {
    /// On springs: how fast they are.
    Flow(f32),
    /// Everything arrives when the blow lands: the neck last and fastest.
    Hurl,
}

/// A smooth way through four angles, `u` from 0 to 1.
fn curve(k: &[f32; 4], u: f32) -> f32 {
    let x = u.clamp(0.0, 1.0) * 3.0;
    let i = (x as usize).min(2);
    let f = x - i as f32;
    let (a, b, c, d) = (k[i.saturating_sub(1)], k[i], k[i + 1], k[(i + 2).min(3)]);
    0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f)
}

/// How wide a ring is: thickest where it stands in the road, narrower to the neck and to the tail.
fn wide(ring: usize) -> f32 {
    let i = ring as f32;
    lerp(0.70, 1.10, smoothstep(-2.0, 13.0, i)) * (1.0 - 0.80 * smoothstep(16.0, RINGS as f32, i))
}

/// A point of its line, and which way it looks there: 1 to the right, -1 to the left.
#[derive(Debug, Clone, Copy, Default)]
struct Bead {
    at: Vec2,
    side: f32,
}

/// The way of its head, from where its tail was. All lengths are for a worm of size 1.
struct Trail {
    line: Vec<Bead>,
    /// How far along the line the head is, and how fast.
    on: f32,
    v: f32,
    /// The old hole, on the road and on the line.
    from: f32,
    hole: f32,
    /// Where it is under the road, and where it turns up again.
    down: f32,
    up: f32,
    /// Height from which it came down.
    high: f32,
    to: f32,
    /// How fast it is under the road.
    run: f32,
    hides: bool,
    /// Where the road broke last.
    broke: f32,
}

impl Trail {
    fn bead(&self, on: f32) -> Bead {
        let last = self.line.len() - 1;
        let x = (on / STEP).clamp(0.0, last as f32);
        let i = (x as usize).min(last.saturating_sub(1));
        let (a, b, k) = (self.line[i], self.line[(i + 1).min(last)], x - i as f32);
        Bead { at: a.at + (b.at - a.at) * k, side: lerp(a.side, b.side, k) }
    }

    fn end(&self) -> f32 {
        (self.line.len() - 1) as f32 * STEP
    }
}

/// A ring of the dead worm.
#[derive(Debug, Clone, Copy)]
struct Knot {
    at: Vec2,
    v: Vec2,
}

enum Lies {
    /// In its hole, on its springs.
    Stands,
    Goes(Trail),
    Limp(Vec<Knot>),
}

pub struct Worm {
    rings: Vec<Body>,
    head: Body,
    crack: Arc<Model>,
    at: Vec2,
    z: f32,
    size: f32,
    side: Spring,
    goal: f32,
    deed: Deed,
    since: f32,
    time: f32,
    seed: f32,
    fresh: bool,
    landed: bool,
    lies: Lies,
    /// Its pose is heavy and slow, and the body runs after it from the hole upwards.
    pose: [Spring; 4],
    bend: [Spring; RAIL],
    rail: [Vec2; RAIL + 1],
    out: Spring,
    jaw: Spring,
    nod: Spring,
    /// How long it has been getting ready to dive.
    gather: f32,
    places: Vec<Place>,
    /// Rings that are too deep in the earth to be seen.
    under: [bool; RINGS],
    /// The next mouthful on its way up, from 0 to 1, and how strongly it spits.
    gulp: f32,
    spit: f32,
    life: f32,
    /// How wide the crack in the road is open, where it is, and how the road is tilted there.
    gap: f32,
    pit: Vec2,
    slope: f32,
    /// Seconds until it snaps at the air.
    snap: f32,
    rags: Fringe,
    slabs: Slabs,
    crumbs: Crumbs,
    chips: [Rgb; 2],
    soil: [Rgb; 2],
    fire: Rgb,
}

struct Hide {
    plate: Paint,
    belly: Paint,
    bone: Paint,
    flesh: Paint,
    fire: Paint,
    iron: Paint,
}

impl Hide {
    /// A spike from the origin to `tip`, folded along its middle.
    fn spike(&self, d: &mut Desk, tip: Vec2, thick: f32, z: f32) {
        let out = tip.normalized().rot90() * thick * 0.5;
        let up = if out.y > 0.0 { 1.0 } else { -1.0 };
        d.lay(&[out * up, tip, -out * up * 0.1], z + 0.006, self.bone.shade(-0.06).tilt(-0.2, 0.6));
        d.lay(&[out * up * 0.1, tip, -out * up], z, self.bone.shade(-0.42).tilt(0.0, -0.5));
    }

    /// One ring, a metre wide: four folded plates that end in points, and spikes on its back.
    fn ring(&self, rng: &mut Rng, back: f32) -> Desk {
        let mut d = Desk::new(0.011);
        // The skin between the rings is lit from inside. One sees it where the body bends.
        d.lay(&poly(&[(-0.43, -0.38), (0.43, -0.38), (0.43, 0.24), (-0.43, 0.24)]), -0.034, self.fire.of(Stuff::Tissue).glow(0.42));
        d.on(lay(-0.45, 0.0).z(-0.020), |d| self.spike(d, vec2(-back, -0.13 - 0.05 * rng.unit()), 0.27, 0.0));
        d.on(lay(0.46, -0.03).z(-0.020), |d| self.spike(d, vec2(rng.range(0.11, 0.17), -0.13), 0.13, 0.0));
        let x = [-0.50, -0.26, 0.0, 0.26, 0.50];
        let low = [-0.12, -0.195, -0.22, -0.195, -0.12];
        let top = [0.11, 0.165, 0.18, 0.165, 0.11];
        let mut tips = [Vec2::ZERO; 4];
        for (i, t) in tips.iter_mut().enumerate() {
            *t = vec2((x[i] + x[i + 1]) * 0.5 + 0.03 * rng.signed(), (low[i] + low[i + 1]) * 0.5 - rng.range(0.085, 0.14));
        }
        // A dark sheet below, so that every plate has a deep line around it.
        let mut under: Line = (0..5).rev().map(|i| vec2(x[i] * 1.03, top[i] + 0.012)).collect();
        for i in 0..4 {
            under.extend([vec2(x[i] * 1.03, low[i] - 0.015), tips[i] - vec2(0.0, 0.035)]);
        }
        under.push(vec2(x[4] * 1.03, low[4] - 0.015));
        d.lay(&under, 0.0, self.plate.shade(-0.55));
        for i in 0..4 {
            let paint = if i > 1 { self.belly } else { self.plate }.shade(0.05 * rng.signed() + if i % 2 == 0 { 0.03 } else { -0.03 });
            let fold = [-0.95, -0.36, 0.36, 0.95][i];
            let z = if i == 1 || i == 2 { 0.030 } else { 0.016 };
            let (a, b) = (vec2(x[i] + 0.006, low[i]), vec2(x[i + 1] - 0.006, low[i + 1]));
            d.lay(&[vec2(b.x, top[i + 1]), vec2(a.x, top[i]), a, tips[i], b], z, quiet(paint).tilt(fold, 0.12));
            // Its worn rim, and a keel down to the point.
            let up = vec2(0.0, 0.055);
            d.lay(&[a, tips[i], b, b + up, tips[i] + up * 1.5, a + up], z + 0.016, paint.shade(0.20).tilt(fold * 0.6, -0.35));
            let mid = vec2(tips[i].x, 0.10);
            d.lay(&[mid + vec2(-0.022, 0.0), tips[i] + vec2(0.0, 0.07), mid + vec2(0.024, 0.02)], z + 0.028, quiet(paint.shade(0.12)).tilt(-fold, 0.3));
        }
        for _ in 0..3 {
            let (at, r) = (vec2(rng.range(-0.38, 0.38), rng.range(-0.09, 0.03)), rng.range(0.018, 0.034));
            d.lay(&[at + vec2(-r, 0.0), at + vec2(0.0, -r), at + vec2(r * 1.2, 0.0), at + vec2(0.0, r)], 0.052, self.bone.shade(-0.30));
        }
        d
    }

    /// What somebody left in its back.
    fn sword(&self, d: &mut Desk) {
        d.on(lay(-0.30, 0.02).turn(0.92).z(-0.012), |d| {
            d.lay(&poly(&[(-0.035, 0.0), (0.035, 0.0), (0.035, 0.52), (-0.035, 0.52)]), 0.0, self.iron.shade(0.30).foil(0.6));
            d.lay(&poly(&[(-0.14, 0.50), (0.14, 0.50), (0.16, 0.56), (-0.16, 0.56)]), 0.012, self.iron.foil(0.5));
            d.lay(&poly(&[(-0.022, 0.55), (0.022, 0.55), (0.026, 0.72), (-0.026, 0.72)]), 0.008, self.flesh.shade(-0.3).of(Stuff::Strips));
            d.lay(&poly(&[(-0.04, 0.71), (0.0, 0.69), (0.04, 0.71), (0.0, 0.78)]), 0.014, self.iron.shade(0.2).foil(0.5));
        });
    }

    fn spear(&self, d: &mut Desk) {
        for (x, a, l) in [(-0.34, 1.15, 0.74), (-0.20, 0.62, 0.46)] {
            d.on(lay(x, 0.0).turn(a).z(-0.012), |d| {
                d.lay(&poly(&[(-0.018, 0.0), (0.018, 0.0), (0.020, l), (0.004, l - 0.05), (-0.016, l + 0.04)]), 0.0, self.belly.shade(0.18).of(Stuff::Bark));
                d.lay(&poly(&[(0.018, l * 0.45), (0.16, l * 0.36), (0.10, l * 0.55), (0.18, l * 0.68), (0.018, l * 0.72)]), 0.010, Paint::new([0.66, 0.12, 0.10]).of(Stuff::Cloth));
            });
        }
    }

    /// The collar of its head with long spikes, and the throat in the middle.
    fn collar(&self, rng: &mut Rng) -> Desk {
        let mut d = Desk::new(0.011);
        for (x, y, tx, ty) in [(-0.34, 0.02, -0.44, -0.10), (-0.30, -0.12, -0.38, -0.34), (-0.16, -0.18, -0.16, -0.40), (0.34, 0.02, 0.30, -0.08), (0.30, -0.12, 0.26, -0.27), (0.16, -0.18, 0.10, -0.32)] {
            d.on(lay(x, y).z(-0.030), |d| self.spike(d, vec2(tx + 0.03 * rng.signed(), ty + 0.03 * rng.signed()), 0.19, 0.0));
        }
        d.lay(&poly(&[(-0.42, -0.14), (-0.24, -0.26), (0.24, -0.26), (0.42, -0.14), (0.44, 0.10), (0.26, 0.26), (-0.26, 0.26), (-0.44, 0.10)]), -0.012, self.plate.shade(-0.45));
        d.lay(&poly(&[(-0.30, 0.0), (-0.16, -0.06), (0.16, -0.06), (0.30, 0.0), (0.27, 0.24), (0.0, 0.38), (-0.27, 0.24)]), 0.004, self.flesh.shade(-0.50));
        d.lay(&poly(&[(-0.20, 0.04), (0.0, -0.02), (0.20, 0.04), (0.17, 0.22), (0.0, 0.32), (-0.17, 0.22)]), 0.016, self.fire.of(Stuff::Tissue).glow(1.0));
        d
    }

    /// The mask over the roots of its jaws, with four slits that glow.
    fn mask(&self, eye: Rgb) -> Desk {
        let mut d = Desk::new(0.011);
        for s in [-1.0f32, 1.0] {
            let paint = if s > 0.0 { self.belly } else { self.plate };
            let half = [(0.0, -0.36), (0.20, -0.25), (0.40, -0.08), (0.36, 0.09), (0.16, 0.15), (0.0, 0.10)];
            let half: Line = half.iter().map(|(x, y)| vec2(x * s, *y)).collect();
            d.lay(&half, 0.0, paint.shade(-0.42));
            let top = [(0.012, -0.32), (0.18, -0.22), (0.34, -0.09), (0.18, -0.10), (0.012, -0.16)];
            d.lay(&top.iter().map(|(x, y)| vec2(x * s, *y)).collect::<Line>(), 0.018, quiet(paint.shade(0.05)).tilt(0.5 * s, -0.4));
            let brow = [(0.012, -0.06), (0.14, 0.02), (0.36, 0.03), (0.33, 0.085), (0.16, 0.135), (0.012, 0.085)];
            d.lay(&brow.iter().map(|(x, y)| vec2(x * s, *y)).collect::<Line>(), 0.026, quiet(paint.shade(0.12)).tilt(0.5 * s, 0.5));
            for (x, w) in [(0.13, 0.085), (0.27, 0.060)] {
                let slit = [(x - w * 0.5, -0.075), (x + w * 0.1, -0.095), (x + w * 0.6, -0.045), (x - w * 0.1, -0.048)];
                d.lay(&slit.iter().map(|(x, y)| vec2(x * s, *y)).collect::<Line>(), 0.034, Paint { edge: eye, ..Paint::new(eye) }.glow(1.0).of(Stuff::Tissue));
            }
        }
        d
    }

    /// A jaw at its side. It points up, its teeth look to the left and its hinge is at the origin.
    fn jaw(&self, rng: &mut Rng) -> Desk {
        let mut d = Desk::new(0.011);
        for (y, l) in [(0.14, 0.13), (0.26, 0.17), (0.38, 0.20), (0.50, 0.18), (0.61, 0.14)] {
            let l = l * rng.range(0.9, 1.15);
            d.lay(&[vec2(0.02, y - 0.055), vec2(0.03, y + 0.055), vec2(-l, y + 0.05)], 0.004 + 0.008 * ((y * 10.0) as i32 % 2) as f32, self.bone.tilt(-0.2, 0.3));
        }
        d.on(lay(0.17, 0.10).z(-0.014), |d| self.spike(d, vec2(0.25, -0.12), 0.15, 0.0));
        d.on(lay(0.19, 0.34).z(-0.014), |d| self.spike(d, vec2(0.20, 0.0), 0.12, 0.0));
        d.lay(&poly(&[(-0.06, -0.10), (0.13, -0.08), (0.24, 0.14), (0.22, 0.44), (0.10, 0.72), (-0.13, 0.94), (-0.03, 0.66), (0.01, 0.40), (-0.02, 0.16)]), 0.0, self.flesh.shade(-0.30));
        // Three scales, one over the other, and a hook of bone.
        for (i, l) in [
            [(0.03, 0.46), (0.21, 0.40), (0.17, 0.60), (0.08, 0.74), (0.01, 0.66)],
            [(0.02, 0.22), (0.24, 0.16), (0.23, 0.42), (0.12, 0.52), (0.03, 0.46)],
            [(-0.05, -0.08), (0.13, -0.07), (0.25, 0.16), (0.14, 0.28), (0.00, 0.24)],
        ].iter().enumerate() {
            let paint = self.plate.shade(0.03 + 0.04 * i as f32);
            d.lay(&poly(l), 0.022 + 0.014 * i as f32, quiet(paint).tilt(0.55, 0.2));
            let rim = poly(&[l[1], l[2], l[3], (l[3].0 - 0.012, l[3].1 - 0.055), (l[2].0 - 0.045, l[2].1 - 0.03), (l[1].0 - 0.045, l[1].1 + 0.02)]);
            d.lay(&rim, 0.036 + 0.014 * i as f32, paint.shade(0.20).tilt(0.8, 0.1));
        }
        d.lay(&poly(&[(0.02, 0.68), (0.09, 0.70), (0.03, 0.84), (-0.15, 0.99), (-0.05, 0.80)]), 0.040, self.bone.tilt(0.3, 0.3));
        d
    }

    /// The jaw behind, seen from inside: flesh and three rows of teeth.
    fn back(&self, rng: &mut Rng) -> Desk {
        let mut d = Desk::new(0.011);
        d.lay(&poly(&[(-0.25, 0.0), (0.25, 0.0), (0.33, 0.30), (0.22, 0.60), (0.0, 0.92), (-0.22, 0.60), (-0.33, 0.30)]), 0.0, self.plate.shade(-0.35));
        d.lay(&poly(&[(-0.21, 0.02), (0.21, 0.02), (0.28, 0.30), (0.18, 0.56), (0.0, 0.82), (-0.18, 0.56), (-0.28, 0.30)]), 0.014, Paint::fade(self.flesh.top, self.flesh.shade(-0.55).top));
        for (row, (y, w, n)) in [(0.60, 0.13, 3), (0.42, 0.21, 4), (0.24, 0.24, 5)].into_iter().enumerate() {
            for i in 0..n {
                let x = ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * w;
                let (h, t) = (rng.range(0.12, 0.17), w / n as f32 * 0.72);
                let y = y - 0.05 * (x / w) * (x / w);
                d.lay(&[vec2(x - t, y), vec2(x + t, y), vec2(x * 0.72, y - h)], 0.028 + 0.012 * row as f32, self.bone.shade(-0.04 * row as f32).tilt(0.1, -0.3));
            }
        }
        d
    }

    /// The jaw in front, seen from outside. It folds down to the viewer.
    fn front(&self, rng: &mut Rng) -> Desk {
        let mut d = Desk::new(0.011);
        for (x, y, tx) in [(-0.17, 0.46, -0.30), (0.17, 0.46, 0.30), (-0.22, 0.28, -0.37), (0.22, 0.28, 0.37), (-0.09, 0.62, -0.17), (0.09, 0.62, 0.17)] {
            let r = 0.045 * rng.range(0.9, 1.15);
            d.lay(&[vec2(x, y - r), vec2(x, y + r), vec2(tx, y + 0.07)], -0.006, self.bone);
        }
        for s in [-1.0f32, 1.0] {
            let paint = if s > 0.0 { self.belly } else { self.plate };
            let put = |l: &[(f32, f32)]| -> Line { l.iter().map(|(x, y)| vec2(x * s, *y)).collect() };
            d.lay(&put(&[(0.0, -0.05), (0.24, -0.02), (0.27, 0.24), (0.15, 0.54), (0.0, 0.80)]), 0.0, paint.shade(-0.40));
            d.lay(&put(&[(0.012, 0.36), (0.18, 0.30), (0.14, 0.52), (0.012, 0.74)]), 0.014, quiet(paint.shade(0.02)).tilt(0.45 * s, 0.35));
            d.lay(&put(&[(0.012, 0.0), (0.22, 0.0), (0.25, 0.23), (0.14, 0.42), (0.012, 0.36)]), 0.028, quiet(paint.shade(0.09)).tilt(0.45 * s, 0.1));
            d.lay(&put(&[(0.012, 0.36), (0.14, 0.42), (0.25, 0.23), (0.21, 0.20), (0.12, 0.35), (0.012, 0.29)]), 0.042, paint.shade(0.26).tilt(0.5 * s, 0.4));
        }
        d
    }

    /// A crack in the road, as one sees it from above.
    fn crack(&self, rng: &mut Rng) -> Desk {
        let mut d = Desk::new(0.010);
        let mut star = |x: f32, y: f32, dent: f32| -> Line {
            (0..20).map(|i| { let r = if i % 2 == 0 { rng.range(0.72, 1.15) } else { dent * rng.range(0.8, 1.2) }; Vec2::angled(i as f32 / 20.0 * TAU) * r }).map(|p| vec2(p.x * x, p.y * y)).collect()
        };
        let (wide, deep) = (star(1.15, 0.30, 0.46), star(0.72, 0.17, 0.50));
        d.lay(&wide, 0.0, self.flesh.shade(-0.90).edge(mix_rgb(self.belly.top, [0.05, 0.03, 0.04], 0.4)));
        d.lay(&deep, 0.006, self.fire.shade(-0.55).edge(self.fire.shade(-0.6).top).glow(0.25));
        d
    }
}

impl Worm {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        let fire = screen(hues[Hue::Fire]);
        let skin = against(hues, mix_rgb(screen(hues[Hue::Stone2]), [0.40, 0.10, 0.13], 0.52));
        let h = Hide {
            plate: Paint { edge: mix_rgb(skin, [1.0, 0.95, 0.88], 0.46), ..Paint::fade(mix_rgb(skin, [1.0, 0.95, 0.88], 0.05), mix_rgb(skin, [0.05, 0.03, 0.05], 0.24)) }.of(Stuff::Crumpled),
            belly: Paint::new(mix_rgb(skin, screen(hues[Hue::Earth0]), 0.42)).shade(0.12).of(Stuff::Crumpled),
            bone: Paint::fade([0.94, 0.89, 0.77], [0.74, 0.62, 0.48]),
            flesh: Paint::new([0.52, 0.10, 0.11]).of(Stuff::Crumpled),
            fire: Paint::new(mix_rgb(fire, [0.80, 0.16, 0.08], 0.35)),
            iron: ink(hues, Hue::Stone).shade(-0.35),
        };
        // Four kinds of rings take turns. Two more carry something of their own, and each of these is there once.
        let mut rings: Vec<Desk> = [0.50, 0.34, 0.60, 0.42, 0.55, 0.46].iter().map(|back| h.ring(rng, *back)).collect();
        h.sword(&mut rings[4]);
        h.spear(&mut rings[5]);
        let single = |d: Desk| {
            let mut b = Body::default();
            b.joint(None, 0.0, 0.0);
            b.sheet(0, 0.0, d);
            b
        };
        let mut head = Body::default();
        for _ in 0..RING {
            head.joint(None, 0.0, 0.0);
        }
        head.sheet(HEAD, 0.060, h.collar(rng));
        head.sheet(BACK, 0.052, h.back(rng));
        for j in JAWS {
            head.sheet(j, 0.102, h.jaw(rng));
        }
        head.sheet(FRONT, 0.165, h.front(rng));
        head.sheet(HEAD, 0.200, h.mask(mix_rgb(fire, [1.0, 0.9, 0.5], 0.40)));
        let mut rags = Fringe::default();
        let skins: Vec<Arc<Model>> = (0..3).map(|i| shred(rng, h.flesh.shade(-0.55), h.plate.shade(-0.10 + 0.08 * i as f32))).collect();
        // Feelers around its mouth, and skin that comes off its belly.
        for (i, (joint, x, y, way, long, wide, z)) in [
            (HEAD, 0.36, -0.02, 1.9, 0.66, 0.085, 0.020),
            (HEAD, 0.30, -0.14, 1.3, 0.90, 0.100, 0.014),
            (HEAD, -0.26, -0.12, -1.3, 0.74, 0.090, 0.016),
            (RING + 2, 0.40, 0.06, 0.9, 0.52, 0.16, -0.050),
            (RING + 5, 0.40, 0.06, 0.8, 0.66, 0.19, -0.060),
            (RING + 9, 0.40, 0.06, 0.7, 0.58, 0.18, -0.070),
        ].into_iter().enumerate() {
            rags.add(Arc::clone(&skins[i % 3]), size, Hang { joint, at: vec2(x, y), way, stiff: if joint == HEAD { 14.0 } else { 3.0 }, long, wide: [wide, wide, wide * 0.6], z, light: 1.0 });
        }
        Self {
            rings: rings.into_iter().map(single).collect(),
            head,
            crack: h.crack(rng).done(),
            at: Vec2::ZERO,
            z: 0.0,
            size,
            side: Spring { x: 1.0, v: 0.0 },
            goal: 1.0,
            deed: Deed::Stand,
            since: 0.0,
            time: 0.0,
            seed: rng.range(0.0, 99.0),
            fresh: true,
            landed: false,
            lies: Lies::Stands,
            pose: STAND.bend.map(|x| Spring { x, v: 0.0 }),
            bend: std::array::from_fn(|j| Spring { x: curve(&STAND.bend, (j as f32 + 0.5) * LINK / TALL), v: 0.0 }),
            rail: [Vec2::ZERO; RAIL + 1],
            out: Spring { x: TALL, v: 0.0 },
            jaw: Spring { x: STAND.jaw, v: 0.0 },
            nod: Spring::default(),
            gather: 0.0,
            places: Vec::new(),
            under: [false; RINGS],
            gulp: 0.0,
            spit: 0.0,
            life: 1.0,
            gap: 1.0,
            pit: Vec2::ZERO,
            slope: 0.0,
            snap: rng.range(2.0, 5.0),
            rags,
            slabs: Slabs::new(hues, rng),
            crumbs: Crumbs::default(),
            chips: [h.plate.top, h.belly.top],
            soil: soil(hues),
            fire: hues[Hue::Fire],
        }
    }

    /// The point of its line that is `back` metres behind its head.
    fn bead(&self, back: f32) -> Bead {
        match &self.lies {
            Lies::Goes(t) => t.bead(t.on - back),
            Lies::Limp(knots) => {
                let x = (back / LINK).clamp(0.0, (knots.len() - 1) as f32);
                let i = (x as usize).min(knots.len().saturating_sub(2));
                let (a, b) = (knots[i].at, knots[(i + 1).min(knots.len() - 1)].at);
                Bead { at: a + (b - a) * (x - i as f32), side: self.side.x }
            }
            Lies::Stands => {
                let s = self.out.x - back;
                let p = if s <= 0.0 {
                    vec2(0.0, s)
                } else {
                    let i = ((s / LINK) as usize).min(RAIL - 1);
                    self.rail[i] + (self.rail[i + 1] - self.rail[i]) * (s / LINK - i as f32)
                };
                let c = self.side.x.clamp(-1.0, 1.0);
                Bead { at: self.at + vec2(p.x * c, p.y) * self.size, side: c }
            }
        }
    }

    /// Which way its body points `back` metres behind the head, as the worm sees it.
    fn lean(&self, back: f32) -> f32 {
        let (a, b, m) = (self.bead((back - LINK * 0.9).max(0.0)), self.bead(back + LINK * 0.9), self.bead(back));
        let c = if m.side.abs() < 0.06 { 0.06f32.copysign(m.side) } else { m.side };
        let d = a.at - b.at;
        if d.length() < 1e-4 { 0.0 } else { (d.x / c).atan2(d.y) }
    }

    /// Draws the way of its head to `to`: over and into the road, along under it, and out again.
    fn plan(&self, land: &Land, rng: &mut Rng, to: f32, pace: f32, hides: bool) -> Trail {
        let k = self.size;
        let ground = |x: f32| land.y(x);
        let behind = (LONG / STEP) as usize;
        // It starts with everything the body lies on now.
        let mut line: Vec<Bead> = (0..=behind).map(|i| self.bead((behind - i) as f32 * STEP)).collect();
        let first = line[behind].at;
        let mut p = first;
        let d = p - line[behind.saturating_sub(3)].at;
        if p.y > ground(p.x) - 0.2 * k {
            let way = if to < p.x { -1.0 } else { 1.0 };
            let mut a = (d.x * way).atan2(d.y);
            for _ in 0..160 {
                if a < 2.86 {
                    a += STEP / 1.10;
                }
                p += vec2(a.sin() * way, a.cos()) * (STEP * k);
                line.push(Bead { at: p, side: way });
                if p.y < ground(p.x) - 1.1 * k {
                    break;
                }
            }
        }
        let length = |l: &Vec<Bead>| (l.len() - 1) as f32 * STEP;
        let down = length(&line);
        let way = if to < p.x { -1.0 } else { 1.0 };
        let (from, salt) = (p.x, rng.range(0.0, 900.0));
        let many = ((to - from).abs() / (STEP * k) * 2.4) as usize + 8;
        for _ in 0..many.min(4000) {
            let left = (to - p.x) * way;
            if left < STEP * k {
                break;
            }
            // Its back comes out of the road here and there, never twice at the same distance.
            let open = smoothstep(0.5, 1.7, (p.x - from).abs() / k) * smoothstep(1.0, 2.3, left / k);
            let hump = smoothstep(-0.05, 0.60, noise1(p.x * 0.55 / k + salt));
            let goal = ground(p.x) + k * lerp(-1.25, -0.46 + 1.05 * hump, open);
            p += vec2(way, ((goal - p.y) / (0.34 * k)).clamp(-1.7, 1.7)).normalized() * (STEP * k);
            line.push(Bead { at: p, side: way });
        }
        for _ in 0..(AWAY / STEP) as usize {
            p.y -= STEP * k;
            line.push(Bead { at: p, side: way });
        }
        let up = length(&line);
        if hides {
            for _ in 0..behind {
                p.y -= STEP * k;
                line.push(Bead { at: p, side: way });
            }
        } else {
            let high = ground(to) - p.y;
            let many = (high / (STEP * k)).ceil().max(1.0) as usize;
            line.extend((1..=many).map(|i| Bead { at: vec2(to, p.y + high * i as f32 / many as f32), side: self.goal }));
            // The last part is the way it stands.
            p = vec2(to, ground(to));
            let many = (TALL / STEP).round() as usize;
            for i in 0..many {
                let a = curve(&STAND.bend, (i as f32 + 0.5) / many as f32);
                p += vec2(a.sin() * self.goal, a.cos()) * (STEP * k);
                line.push(Bead { at: p, side: self.goal });
            }
        }
        // The dive and coming out again take their time, the rest has to be so much faster.
        let far = (to - self.at.x).abs();
        let run = (far / (far / pace.max(0.5) - 1.2).max(0.2) / k).clamp(4.0, 12.0);
        let (hole, old) = match &self.lies {
            Lies::Goes(t) => (t.hole - (t.on - LONG), t.from),
            _ => (LONG - self.out.x, self.at.x),
        };
        let v = if let Lies::Goes(t) = &self.lies { t.v } else { 0.0 };
        Trail { line, on: LONG, v, from: old, hole, down, up, high: first.y, to, run, hides, broke: first.x }
    }

    /// The road breaks open and all of it comes out at once.
    fn bursts(&mut self, rng: &mut Rng, land: &Land, x: f32) {
        let k = self.size;
        let at = vec2(x, land.y(x));
        (self.pit, self.slope) = (at, land.tilt(x).atan());
        self.slabs.raise(rng, land, x, self.z, 1.0 * k, 11, 0.86 * k, 1e6);
        for (many, size, up, wild) in [(34, 0.10, 6.0, 4.2), (16, 0.17, 4.6, 3.0)] {
            self.crumbs.throw(rng, at, self.z + 0.1, Burst { many, size: size * k, way: vec2(0.0, up), wild, colors: self.soil, light: 0.0, shape: Shape::Shred });
        }
    }

    /// What it wants to look like, and how it gets there.
    fn wants(&self, s: &Scene<'_>) -> (Pose, Urge) {
        let t = self.since;
        let n = |pace: f32, salt: f32| noise1(self.time * pace + self.seed + salt);
        let shiver = |k: f32, salt: f32| k * noise1(self.time * 13.0 + salt);
        let mut calm = STAND;
        calm.bend[0] += 0.16 * n(0.37, 13.0);
        calm.bend[1] += 0.42 * n(0.33, 17.0);
        calm.bend[2] += 0.46 * n(0.41, 23.0);
        calm.bend[3] += 0.40 * n(0.47, 11.0);
        calm.out += 0.34 * n(0.31, 5.0);
        calm.jaw += 0.12 * n(0.57, 31.0).max(0.0) + if self.snap < 0.16 { 0.55 } else { 0.0 };
        calm.nod += 0.22 * n(0.63, 41.0);
        match self.deed {
            Deed::WindUp if t < 0.20 => (Pose { bend: [0.12, -0.05, 0.55, 2.10], out: 4.15, jaw: 0.05, nod: 0.10 }, Urge::Flow(2.3)),
            Deed::WindUp => {
                // Back like a bow; the longer it waits the more it trembles.
                let k = smoothstep(0.35, 1.1, t);
                let p = Pose { bend: [-0.30 + shiver(0.03 * k, 1.0), -1.06 + shiver(0.04 * k, 2.0), -0.36, 1.72 + shiver(0.08 * k, 3.0)], out: 4.45, jaw: 0.40 + 0.30 * k + shiver(0.10 * k, 4.0), nod: -0.12 };
                (p, Urge::Flow(1.45))
            }
            Deed::Blow if t < 0.60 => {
                let x = self.at.x + self.goal * REACH * self.size;
                let steep = ((s.land.y(x) - self.at.y) / (REACH * self.size)).atan();
                let mut p = BITE;
                p.bend = p.bend.map(|b| b - steep);
                if t < HIT {
                    return (p, Urge::Hurl);
                }
                // It shakes what it has got between its teeth.
                p.jaw = 0.18;
                p.nod = 0.22 * (t * 26.0).sin() * smoothstep(0.62, 0.30, t);
                p.bend[1] += 0.10;
                p.out += 0.10;
                (p, Urge::Flow(2.6))
            }
            Deed::Blow => (TEAR.mix(&calm, smoothstep(0.95, 1.55, t)), Urge::Flow(1.05)),
            Deed::Hurt if t < 0.18 => (Pose { bend: [-0.14, -0.55, -0.85, -0.35], out: 4.35, jaw: 0.95, nod: -0.45 }, Urge::Flow(4.2)),
            Deed::Hurt => (Pose { bend: [0.06, -0.42, 0.70, 2.35], out: 3.95, jaw: 0.35 + shiver(0.15, 1.0), nod: 0.25 }, Urge::Flow(1.5)),
            Deed::Roar if t < 0.32 => (Pose { bend: [0.15, -0.55, 0.60, 2.45], out: 3.70, jaw: 0.0, nod: 0.25 }, Urge::Flow(2.3)),
            Deed::Roar => {
                let p = Pose { bend: [0.02 + shiver(0.03, 1.0), -0.20 + shiver(0.06, 2.0), -0.10 + shiver(0.10, 3.0), 0.95 + shiver(0.16, 4.0)], out: 5.0, jaw: 1.12 + shiver(0.14, 5.0), nod: -0.20 + shiver(0.14, 6.0) };
                (p, Urge::Flow(2.4))
            }
            Deed::Breathe { at } => {
                let d = at - self.bead(0.0).at;
                let aim = (d.x * self.goal).atan2(d.y).clamp(0.8, 2.6);
                // It pulls back for every mouthful and pushes it out.
                let back = smoothstep(0.10, 0.60, self.gulp) - 1.6 * self.spit;
                let p = Pose { bend: [-0.12, -0.52 - 0.16 * back, 0.05 - 0.22 * back, aim], out: 4.3 - 0.15 * back, jaw: lerp(0.22, 0.95, smoothstep(0.50, 0.66, self.gulp)), nod: 0.06 * n(0.7, 3.0) };
                (p, Urge::Flow(2.6))
            }
            Deed::Rest => (HIDE, Urge::Flow(1.0)),
            Deed::Fall => (Pose { bend: [0.0, -0.24, -0.45 + shiver(0.2, 1.0), 0.10 + shiver(0.4, 2.0)], out: 4.85, jaw: 1.1, nod: -0.3 + shiver(0.4, 3.0) }, Urge::Flow(2.6)),
            _ => (calm, Urge::Flow(1.2)),
        }
    }

    /// In its hole: the pose is slow and heavy, and the wave runs up from the earth to the head.
    fn stands(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        let (dt, k) = (s.dt, self.size);
        self.at.y = s.land.y(self.at.x);
        let (mut want, mut urge) = self.wants(s);
        let mut faces = self.goal;
        let to = match self.deed {
            Deed::Go { to, pace } | Deed::Fly { to: Vec2 { x: to, .. }, pace } if (to - self.at.x).abs() > 0.25 * k => Some((to, pace)),
            _ => None,
        };
        let mut starts = None;
        self.gather = if to.is_some() { self.gather + dt } else { 0.0 };
        if let Some((to, pace)) = to {
            if self.out.x < -0.95 {
                starts = Some((to, pace));
            } else if (to - self.at.x).abs() > DIVE * k && self.out.x > 3.4 {
                // Up and around to where it wants to go, then over.
                faces = if to < self.at.x { -1.0 } else { 1.0 };
                (want, urge) = (REAR, Urge::Flow(1.9));
                if self.gather > 0.34 && (self.side.x - faces).abs() < 0.10 {
                    starts = Some((to, pace));
                }
            } else {
                (want, urge) = (HIDE, Urge::Flow(1.35));
            }
        }
        if let Some((to, pace)) = starts {
            self.lies = Lies::Goes(self.plan(s.land, rng, to, pace, false));
            return;
        }
        self.side.step(faces, 1.9, 0.85, dt);
        let was = self.out.x;
        match urge {
            Urge::Flow(hz) => {
                for (p, goal) in self.pose.iter_mut().zip(want.bend) {
                    p.step(goal, hz, 0.78, dt);
                }
                // Out of the earth it shoots, back it has to pull itself.
                let (hz, calm) = if want.out < 0.0 { (1.15, 1.0) } else if was < 1.5 { (1.5, 0.5) } else { (hz, 0.62) };
                self.out.step(want.out, hz, calm, dt);
            }
            Urge::Hurl => {
                self.pose = want.bend.map(|x| Spring { x, v: 0.0 });
                hurl(&mut self.out, want.out, self.since, dt, 2.2);
            }
        }
        if was < 0.1 && self.out.x >= 0.1 {
            self.bursts(rng, s.land, self.at.x);
        } else if was >= -0.4 && self.out.x < -0.4 {
            self.slabs.drop_near(rng, self.at.x, 1.6 * k);
        }
        self.jaw.step(want.jaw, 4.2, 0.5, dt);
        self.nod.step(want.nod, 3.4, 0.55, dt);
        let bend = self.pose.map(|p| p.x);
        // A short piece of it comes out straight.
        let short = smoothstep(0.7, 3.0, self.out.x);
        let restless = short * if matches!(self.deed, Deed::Blow | Deed::WindUp) { 0.3 } else { 1.0 };
        let (mut low, mut asked) = (0.0, 0.0);
        for (j, b) in self.bend.iter_mut().enumerate() {
            let u = ((j as f32 + 0.5) * LINK / self.out.x.max(1.0)).min(1.0);
            let wave = 0.62 * noise1(self.time * 0.80 - j as f32 * 0.15 + self.seed) * u * restless;
            let goal = curve(&bend, u) * short + wave;
            match urge {
                Urge::Flow(_) => {
                    b.step(lerp(goal, low + goal - asked, 0.86), 5.2, 0.72, dt);
                }
                Urge::Hurl => hurl(b, goal, self.since, dt, lerp(1.3, 2.7, u)),
            }
            (low, asked) = (b.x, goal);
        }
        let mut p = Vec2::ZERO;
        for (j, b) in self.bend.iter().enumerate() {
            self.rail[j] = p;
            p += vec2(b.x.sin(), b.x.cos()) * LINK;
        }
        self.rail[RAIL] = p;
        (self.pit, self.slope) = (self.at, s.land.tilt(self.at.x).atan());
        if self.deed == Deed::Fall && self.since > 0.42 && self.out.x > 1.0 {
            self.lies = self.limp();
        }
    }

    /// It lets go of all its springs: from now on its rings only fall.
    fn limp(&self) -> Lies {
        let many = ((self.out.x / LINK).ceil() as usize + 2).min(RINGS);
        let way = self.goal * self.size;
        let knots = (0..many)
            .map(|i| {
                let at = self.bead(i as f32 * LINK).at;
                let high = 1.0 - i as f32 / many as f32;
                // Away from the one who did it.
                Knot { at, v: vec2(-2.3 * way, 0.4) * high }
            })
            .collect();
        Lies::Limp(knots)
    }

    /// The dead body: it topples, hits the road ring by ring and stays there.
    fn drops(&mut self, knots: &mut [Knot], s: &Scene<'_>, rng: &mut Rng) {
        const PARTS: usize = 4;
        let (k, h) = (self.size, s.dt / PARTS as f32);
        let n = knots.len();
        if h < 1e-5 {
            return;
        }
        let link = LINK * k;
        let mut hard: f32 = 0.0;
        let mut hits = None;
        for _ in 0..PARTS {
            let before: Vec<Knot> = knots.to_vec();
            for p in knots.iter_mut().take(n.saturating_sub(2)) {
                p.v.y -= 11.5 * h;
                p.at += p.v * h;
            }
            for _ in 0..12 {
                for i in (0..n - 1).rev() {
                    // Its rings keep their distance, and it is as stiff as a tree: it only bends in a wide bow.
                    for (j, least) in [(i + 1, link), (i + 2, link * 1.965), (i + 4, link * 3.66)] {
                        if j >= n {
                            continue;
                        }
                        let d = knots[i].at - knots[j].at;
                        let l = d.length().max(1e-4);
                        if j > i + 1 && l >= least {
                            continue;
                        }
                        let fixed = j + 2 >= n;
                        let by = d / l * (least - l);
                        if i + 2 < n {
                            knots[i].at += by * if fixed { 1.0 } else { 0.5 };
                        }
                        if !fixed {
                            knots[j].at -= by * 0.5;
                        }
                    }
                }
            }
            for (i, p) in knots.iter_mut().enumerate().take(n.saturating_sub(2)) {
                p.v = (p.at - before[i].at) * (0.9985 / h);
                let floor = s.land.y(p.at.x) + 0.40 * wide(i) * k * smoothstep(0.0, 3.0, (n - 2 - i) as f32);
                if p.at.y < floor {
                    if -p.v.y > hard {
                        (hard, hits) = (-p.v.y, Some(p.at.x));
                    }
                    p.at.y = floor;
                    p.v = vec2(p.v.x * 0.55, (-p.v.y * 0.16).max(0.0));
                }
            }
        }
        if let Some(x) = hits.filter(|_| hard > 2.0) {
            let at = vec2(x, s.land.y(x));
            self.crumbs.throw(rng, at, self.z + 0.2, Burst { many: (hard * 1.6) as usize, size: 0.09 * k, way: vec2(0.0, 0.5 * hard), wild: 0.6 * hard, colors: self.soil, light: 0.0, shape: Shape::Shred });
            if hard > 5.0 {
                self.slabs.raise(rng, s.land, x, self.z, 0.7 * k, 4, 0.5 * k, 0.5);
            }
        }
        // The last breath leaves it, and its jaws twitch once more.
        ease(&mut self.life, 0.0, 0.8, s.dt);
        let twitch = 0.35 * smoothstep(0.55, 0.9, noise1(self.time * 2.3 + self.seed)) * self.life;
        self.jaw.step(0.30 + twitch, 2.6, 0.5, s.dt);
        self.nod.step(0.10, 1.4, 0.5, s.dt);
    }

    /// Its head goes along the way and the body slides after it.
    fn goes(&mut self, mut t: Trail, s: &Scene<'_>, rng: &mut Rng) {
        let (dt, k) = (s.dt, self.size);
        let head = t.bead(t.on).at;
        if t.on >= t.down && t.on < t.up && head.y < s.land.y(head.x) - 0.36 * k {
            // Something else to do, or somewhere else to go: it cannot turn back before its head is under the road.
            let hides = self.deed == Deed::Rest;
            let new = match self.deed {
                Deed::Go { to, pace } | Deed::Fly { to: Vec2 { x: to, .. }, pace } if (to - t.to).abs() > 0.5 * k => Some((to, pace)),
                Deed::Go { .. } | Deed::Fly { .. } => None,
                _ if (t.to - head.x).abs() > 2.4 * k || hides != t.hides => Some((head.x + (t.to - head.x).signum() * 1.5 * k, 6.0)),
                _ => None,
            };
            if let Some((to, pace)) = new {
                self.lies = Lies::Goes(t);
                t = self.plan(s.land, rng, to, pace, hides);
            }
        }
        let end = t.end();
        let left = end - t.on;
        // Slowly over the top and then faster and faster; along under the road; and out.
        let (want, slow) = if t.on < t.down {
            (2.4 + (20.0 * (t.high - head.y).max(0.0) / k).sqrt(), 0.10)
        } else if t.on < t.up || t.hides {
            (t.run, 0.14)
        } else {
            ((19.0 * left.max(0.0)).sqrt() + 0.30, 0.045)
        };
        ease(&mut t.v, want, slow, dt);
        let was = t.on;
        t.on = (t.on + t.v * dt).min(end);
        let now = t.bead(t.on).at;
        let above = |p: Vec2| p.y - s.land.y(p.x);
        if t.on < t.down + 0.2 && above(head) >= 0.0 && above(now) < 0.0 {
            // In it goes.
            self.slabs.raise(rng, s.land, now.x, self.z, 0.85 * k, 8, 0.74 * k, 1.3);
            self.crumbs.throw(rng, vec2(now.x, s.land.y(now.x)), self.z + 0.1, Burst { many: 30, size: 0.10 * k, way: vec2(0.0, 4.2), wild: 3.4, colors: self.soil, light: 0.0, shape: Shape::Shred });
        } else if t.on >= t.up && above(head) < 0.0 && above(now) >= 0.0 {
            self.bursts(rng, s.land, t.to);
        }
        if t.on >= t.down && t.on < t.up && (now.x - t.broke).abs() > 0.40 * k {
            // A bow of broken earth runs along above it.
            t.broke = now.x;
            let near = smoothstep(-1.4, -0.3, above(now) / k);
            self.slabs.raise(rng, s.land, now.x, self.z, 0.30 * k, 2, lerp(0.36, 0.62, near) * k, 0.25 + 4.2 / t.v.max(2.0));
            self.crumbs.throw(rng, vec2(now.x, s.land.y(now.x)), self.z + 0.2, Burst { many: 4, size: 0.08 * k, way: vec2(0.0, 2.6), wild: 2.0, colors: self.soil, light: 0.0, shape: Shape::Shred });
        }
        if was - LONG < t.hole && t.on - LONG >= t.hole && (t.to - t.from).abs() > 1.6 * k {
            // Its tail has left the old hole.
            self.slabs.drop_near(rng, t.from, 1.6 * k);
        }
        ease(&mut self.at.x, if t.on < t.up { now.x } else { t.to }, 0.09, dt);
        self.at.y = s.land.y(self.at.x);
        let open = if t.on < t.down { 0.55 } else if t.on < t.up { 0.0 } else { 1.05 * smoothstep(0.4, 2.2, left) + STAND.jaw };
        self.jaw.step(open, 4.0, 0.6, dt);
        self.nod.step(0.0, 3.0, 0.7, dt);
        let inside = end - t.on;
        let hasty = !t.hides && !matches!(self.deed, Deed::Go { .. } | Deed::Fly { .. } | Deed::Stand | Deed::Rest);
        if inside > if hasty { HASTE } else { 1e-3 } {
            self.lies = Lies::Goes(t);
            return;
        }
        // It is there: its springs take over exactly the way it lies.
        self.at = vec2(t.to, s.land.y(t.to));
        self.side = Spring { x: t.line.last().map_or(self.goal, |b| b.side), v: 0.0 };
        let p = if t.hides { HIDE } else { STAND };
        self.pose = p.bend.map(|x| Spring { x, v: 0.0 });
        self.out = Spring { x: p.out - inside, v: if hasty { t.v } else { 0.0 } };
        for (j, b) in self.bend.iter_mut().enumerate() {
            let x = if t.hides { 0.0 } else { curve(&p.bend, (j as f32 + 0.5) * LINK / TALL) };
            *b = Spring { x, v: 0.0 };
        }
        self.lies = Lies::Stands;
        self.stands(s, rng);
    }

    /// The clock of its deeds stands still while it is on its way to a place where it can do them.
    fn tick(&mut self, dt: f32) {
        self.time += dt;
        let ready = match (&self.lies, self.deed) {
            (_, Deed::Go { .. } | Deed::Fly { .. } | Deed::Rest | Deed::Stand) => true,
            (Lies::Goes(_), _) => false,
            _ => self.out.x > 3.2,
        };
        self.landed = false;
        if ready {
            let before = self.since;
            self.since += dt;
            self.landed = self.deed == Deed::Blow && before < HIT && self.since >= HIT;
            let end = match self.deed {
                Deed::Blow => 2.1,
                Deed::Hurt => 1.1,
                Deed::Roar => 1.8,
                _ => f32::MAX,
            };
            if self.since > end {
                self.deed = Deed::Stand;
                self.since = 0.0;
            }
        }
        self.snap = if self.snap < 0.0 { 2.0 + 4.0 * (noise1(self.time * 7.7) + 1.0) } else { self.snap - dt };
        // Mouthful after mouthful, none as long as the last one.
        if matches!(self.deed, Deed::Breathe { .. }) && ready {
            self.gulp += dt / (0.86 + 0.22 * noise1(self.time * 0.9 + self.seed));
            if self.gulp > 1.0 {
                self.gulp -= 1.0;
            }
        } else {
            self.gulp = 0.0;
        }
        let goal = smoothstep(0.58, 0.64, self.gulp) * smoothstep(0.98, 0.86, self.gulp);
        ease(&mut self.spit, goal, 0.03, dt);
    }

    /// The first moment: it is still in its hole, and unless it rests there it breaks out right away.
    fn begin(&mut self, land: &Land) {
        self.fresh = false;
        self.at.y = land.y(self.at.x);
        self.out = Spring { x: HIDE.out, v: 0.0 };
        self.bend = [Spring::default(); RAIL];
        self.pose = HIDE.bend.map(|x| Spring { x, v: 0.0 });
    }

    /// Where every ring and every jaw is now.
    fn settle(&mut self, land: &Land) {
        let k = self.size;
        let last = if let Lies::Limp(knots) = &self.lies { (knots.len() - 2) as f32 * LINK } else { LONG };
        let head = self.bead(0.0);
        let root = stand(v3(head.at.x, head.at.y, self.z), head.side, k, -(self.lean(0.10) + self.nod.x));
        let open = self.jaw.x.clamp(-0.06, 1.25);
        let turned = |x: f32, a: f32, flip: f32| {
            let (s, c) = a.sin_cos();
            root * Place([[c * flip, -s, 0.0, x], [s * flip, c, 0.0, 0.07], [0.0, 0.0, 1.0, 0.0]])
        };
        // The one in front folds down to the viewer, so one looks into the throat; the one behind does the same the other way.
        let fold = |a: f32, y: f32, lift: f32| root * Place([[1.0, 0.0, 0.0, 0.0], [0.0, a.cos(), 0.0, y], [0.0, lift * a.sin(), 1.0, 0.0]]);
        let mut places = vec![root, turned(-0.27, 0.98 * open, -1.0), turned(0.27, -0.98 * open, 1.0), fold(0.55 * open, 0.08, -0.10), fold(1.12 * open, 0.04, 0.14)];
        let bulge = 15.0 * (1.0 - self.gulp / 0.6);
        for i in 0..RINGS {
            let back = 0.12 + i as f32 * LINK;
            let b = self.bead(back);
            self.under[i] = b.at.y < land.y(b.at.x) - 1.2 * k || back > last;
            // It breathes, and what it spits has to go all the way up first.
            let air = 1.0 + 0.022 * (self.time * 1.7 - i as f32 * 0.55).sin() * self.life + if self.gulp > 0.0 && self.gulp < 0.62 { 0.26 * (-((i as f32 - bulge) / 1.5).powi(2)).exp() } else { 0.0 };
            let place = stand(v3(b.at.x, b.at.y, self.z - 0.003 * i as f32), b.side, k, -self.lean(back));
            places.push(place * Place([[wide(i) * air, 0.0, 0.0, 0.0], [0.0, lerp(0.92, 1.06, smoothstep(0.0, 9.0, i as f32)), 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]));
        }
        self.places = places;
    }
}

impl Beast for Worm {
    fn at(&self) -> Vec2 {
        self.at
    }

    fn put(&mut self, at: Vec2) {
        self.rags.shift(at - self.at);
        self.slabs.clear();
        self.at = at;
        self.lies = Lies::Stands;
        self.fresh = true;
    }

    fn face(&mut self, side: f32) {
        self.goal = if side < 0.0 { -1.0 } else { 1.0 };
        if self.fresh {
            self.side = Spring { x: self.goal, v: 0.0 };
        }
    }

    fn depth(&mut self, z: f32) {
        self.z = z;
    }

    fn size(&self) -> [f32; 2] {
        [0.9 * self.size, 4.0 * self.size]
    }

    fn tell(&mut self, deed: Deed) {
        let again = std::mem::discriminant(&deed) == std::mem::discriminant(&self.deed) && !matches!(deed, Deed::Blow | Deed::Hurt | Deed::Roar);
        self.deed = deed;
        if !again {
            self.since = 0.0;
        }
        if deed != Deed::Fall {
            self.life = 1.0;
        }
    }

    fn deed(&self) -> Deed {
        self.deed
    }

    fn landed(&self) -> bool {
        self.landed
    }

    fn mouth(&self) -> Vec2 {
        self.places.first().map_or(self.at, |p| {
            let q = p.point(v3(0.0, 0.42, 0.0));
            vec2(q.x, q.y)
        })
    }

    fn breath(&self) -> f32 {
        self.spit
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        let (dt, k) = (s.dt, self.size);
        if self.fresh {
            self.begin(s.land);
        }
        self.tick(dt);
        match std::mem::replace(&mut self.lies, Lies::Stands) {
            Lies::Stands => self.stands(s, rng),
            Lies::Goes(t) => self.goes(t, s, rng),
            Lies::Limp(mut knots) if self.deed == Deed::Fall => {
                self.drops(&mut knots, s, rng);
                self.lies = Lies::Limp(knots);
            }
            Lies::Limp(knots) => {
                // Up again: its springs begin with the way it lies.
                self.lies = Lies::Limp(knots);
                let long = self.out.x;
                let angles: [f32; RAIL] = std::array::from_fn(|j| self.lean((long - (j as f32 + 0.5) * LINK).max(0.0)));
                self.lies = Lies::Stands;
                self.bend = angles.map(|x| Spring { x, v: 0.0 });
                self.pose = std::array::from_fn(|i| Spring { x: angles[(i * 5).min(RAIL - 1)], v: 0.0 });
                self.stands(s, rng);
            }
        }
        self.settle(s.land);
        let way = self.goal;
        if self.landed {
            let x = self.at.x + way * REACH * k;
            let at = vec2(x, s.land.y(x));
            self.jaw.v -= 14.0;
            self.slabs.raise(rng, s.land, x, self.z, 0.9 * k, 8, 0.72 * k, 0.75);
            self.crumbs.throw(rng, at, self.z + 0.15, Burst { many: 34, size: 0.09 * k, way: vec2(0.7 * way, 4.0), wild: 4.2, colors: self.soil, light: 0.0, shape: Shape::Shred });
        }
        if self.deed == Deed::Hurt && self.since > 0.0 && self.since <= dt * 1.5 {
            for (j, b) in self.bend.iter_mut().enumerate() {
                b.v -= 7.0 * (j as f32 / RAIL as f32);
            }
            let at = self.bead(1.4).at;
            self.crumbs.throw(rng, at, self.z + 0.2, Burst { many: 18, size: 0.09 * k, way: vec2(-1.4 * way, 1.8), wild: 3.4, colors: self.chips, light: 0.0, shape: Shape::Shred });
        }
        // Only the earth moves now and then while it waits.
        let waits = matches!(self.lies, Lies::Stands) && self.out.x < 0.0;
        if waits && rng.chance(dt * 1.1) {
            let x = self.at.x + 0.7 * k * rng.signed();
            self.crumbs.throw(rng, vec2(x, s.land.y(x)), self.z + 0.1, Burst { many: 2, size: 0.05 * k, way: vec2(0.0, 1.3), wild: 0.5, colors: self.soil, light: 0.0, shape: Shape::Shred });
        }
        let gap = if matches!(self.lies, Lies::Goes(_)) && (self.at.x - self.pit.x).abs() > k { 0.0 } else { 1.0 };
        ease(&mut self.gap, gap, 0.16, dt);
        self.rags.step(s, &self.places, Vec2::ZERO);
        self.slabs.step(dt);
        self.crumbs.step(dt, s.land);
    }

    fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>) {
        let warm = self.life * (0.55 + 0.9 * self.spit);
        self.head.draw(film, &self.places[..self.places.len().min(RING)], &Tone { glow: tone.glow * (0.4 + warm).min(1.6), ..*tone }, cut);
        let bulge = 15.0 * (1.0 - self.gulp / 0.6);
        for (i, p) in self.places.iter().enumerate().skip(RING) {
            let ring = i - RING;
            if self.under[ring] {
                continue;
            }
            let kind = match ring { 5 => 4, 9 => 5, r => (r * 3 + r / 4) % 4 };
            let hot = if self.gulp > 0.0 && self.gulp < 0.62 { 1.6 * (-((ring as f32 - bulge) / 1.6).powi(2)).exp() } else { 0.0 };
            self.rings[kind].draw(film, std::slice::from_ref(p), &Tone { glow: tone.glow * (0.7 * self.life + 0.1 + hot), seed: tone.seed + 0.13 * ring as f32, ..*tone }, cut);
        }
        if self.gap > 0.02 {
            let road = Place::new(v3(self.pit.x, self.pit.y + 0.014, self.z), Quat::about(v3(0.0, 0.0, 1.0), self.slope), self.size * self.gap);
            film.put_light(&self.crack, &(road * Place::new(v3(0.0, 0.0, 0.0), Quat::about(v3(1.0, 0.0, 0.0), -FRAC_PI_2), 1.0)), &Tone::default());
        }
        let m = self.mouth();
        let light = self.life * (0.10 + 0.22 * self.jaw.x.clamp(0.0, 1.0) + 0.55 * self.spit);
        if cut.is_none() && m.y > self.at.y {
            film.glows.push(Glow::new(Air::Halo, v3(m.x, m.y, self.z + 0.3), (0.55 + 0.35 * self.spit) * self.size, self.fire.map(|c| c * light)));
            film.light(v3(m.x, m.y, self.z + 0.7), (1.6 + 2.0 * self.spit) * self.size, self.fire.map(|c| c * light * 1.4));
        }
        self.rags.draw(film, self.z, self.size, tone, cut);
        self.slabs.draw(film);
        self.crumbs.draw(film);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tale::saga::air::Scheme;

    #[test]
    fn every_worm_can_be_cut_and_stays_inside_its_budget() {
        for (i, s) in [Scheme::Ember, Scheme::Blood, Scheme::Violet, Scheme::Rust, Scheme::Frost, Scheme::Gilded, Scheme::Wild, Scheme::Moss, Scheme::Bone].into_iter().enumerate() {
            let w = Worm::new(&s.hues(), &mut Rng::new(0.1 * i as f32, 3), 1.0);
            let sheets: Vec<_> = w.rings.iter().chain([&w.head]).flat_map(|b| &b.sheets).collect();
            let corners: usize = sheets.iter().map(|s| s.model.corners.len()).sum();
            assert!(corners < 12_000, "{s:?}: {corners}");
            assert!(sheets.iter().all(|s| s.model.corners.iter().all(|c| c.at.iter().all(|v| v.is_finite()))));
        }
    }

    #[test]
    fn a_pose_goes_smoothly_through_its_four_angles() {
        for (i, a) in STAND.bend.iter().enumerate() {
            assert!((curve(&STAND.bend, i as f32 / 3.0) - a).abs() < 1e-4);
        }
    }
}
