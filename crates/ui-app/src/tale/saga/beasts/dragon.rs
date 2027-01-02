//! The dragon: the last fight of many songs. Its neck and its tail are whips that follow the body, its
//! wings fold like fans, and its feet stand still until it takes a step. There are three breeds: a black one
//! that burns inside, a pale one of bone and ice, and a red one in armour.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::wings::*;
use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rgb, Rng, lerp, mix_rgb, noise1, smoothstep};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::film::{Film, Tone};
use crate::tale::saga::paper::{Desk, Line, Model, Paint, Stuff, curve, disc, lay, moved, poly, shade};
use crate::tale::saga::props::ink;
use crate::tale::saga::puppet::{Body, Cut, Scene};

/// Measures of a grown dragon.
const LARGE: Build = Build {
    high: 2.45,
    neck: (vec2(1.02, 0.10), 3.7, 9),
    tail: (vec2(-1.72, 0.14), 5.3, 11),
    head: 1.0,
    hinge: vec2(0.10, -0.10),
    eye: vec2(0.66, 0.20),
    mouth: 1.22,
    wing: vec2(0.62, 0.46),
    flank: vec2(-1.05, 0.05),
    wing_bones: [1.45, 2.15],
    fingers: [3.15, 3.65, 3.75, 3.35, 2.75],
    front: Some(vec2(1.00, -0.22)),
    hind: vec2(-1.30, -0.04),
    arm: [1.08, 1.12],
    leg: [1.18, 1.10, 0.72],
    foot: 0.24,
    feet: [1.02, -1.12, 1.42, -0.74],
    step: [0.78, 0.46],
    hang: [vec2(1.02, -1.72), vec2(-1.62, -1.62)],
    raised: [vec2(2.05, -0.62), vec2(2.30, -0.10)],
    how: Manner { quick: 1.0, turns: 1.7, start: 0.32, crouch: 0.36, jump: 3.4, agile: 13.0, beats: 0.84, hit: 0.115, long: [1.0, 0.9, 2.5] },
};

pub(super) const OPEN: Spread = Spread { arm: 1.98, fore: 1.02, hand: 1.18, fan: 2.35 };
pub(super) const HALF: Spread = Spread { arm: 2.58, fore: 0.92, hand: 3.05, fan: 0.62 };
pub(super) const SHUT: Spread = Spread { arm: 2.78, fore: 0.62, hand: 3.22, fan: 0.40 };

// ============================================================================
// Paper
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Breed {
    /// Black, with cracks that burn.
    Cinder,
    /// Bone and ice.
    Rime,
    /// Red, in armour.
    Mail,
}

impl Breed {
    pub(super) fn any(rng: &mut Rng) -> Self {
        [Breed::Cinder, Breed::Rime, Breed::Mail][rng.below(3)]
    }
}

/// How a small one is cut differently from a large one. Everything is 1 for a grown dragon.
#[derive(Debug, Clone, Copy)]
pub(super) struct Shape {
    /// Length and height of the trunk.
    pub trunk: Vec2,
    /// How thick neck, tail and legs are, and how large the feet.
    pub thick: f32,
    pub paw: f32,
    /// How many scales there are on a metre.
    pub fine: f32,
    /// How thick the card is.
    pub edge: f32,
    pub eye: f32,
    pub crest: f32,
}

const GROWN: Shape = Shape { trunk: vec2(1.0, 1.0), thick: 1.0, paw: 1.0, fine: 1.0, edge: 1.0, eye: 1.0, crest: 1.0 };

/// What a breed is cut from.
pub(super) struct Look {
    breed: Breed,
    b: Build,
    shape: Shape,
    hide: Paint,
    scale: [Paint; 2],
    belly: Paint,
    plate: Paint,
    horn: Paint,
    blade: Paint,
    web: Paint,
    vein: Paint,
    hot: Paint,
    eye: Paint,
}

const BONE: Rgb = [0.90, 0.86, 0.77];
const BLOOD: Rgb = [0.66, 0.07, 0.06];

/// Smooth metal: foil would look like something from the kitchen.
fn steel(c: Rgb, shine: f32) -> Paint {
    Paint { shine, ..Paint::new(c) }.edge(shade(c, 0.62))
}

/// The colour of this land that is closest to blood; where there is none, blood itself.
fn red(hues: &Hues) -> Rgb {
    let red = |c: &Rgb| c[0] - 0.55 * (c[1] + c[2]);
    let best = [Hue::Leaf0, Hue::Leaf2, Hue::Sky3, Hue::Cap, Hue::Goal].map(|h| ink(hues, h).top).into_iter().max_by(|a, b| red(a).total_cmp(&red(b))).unwrap_or(BLOOD);
    mix_rgb(best, BLOOD, lerp(0.92, 0.42, smoothstep(0.05, 0.45, red(&best))))
}

impl Look {
    pub(super) fn new(breed: Breed, hues: &Hues, b: Build, shape: Shape) -> Self {
        let of = |h: Hue| ink(hues, h).top;
        let (front, fire, water) = (of(Hue::Front), of(Hue::Fire), of(Hue::Water));
        let hot = Paint::new(mix_rgb(fire, [1.0, 0.45, 0.10], 0.25)).edge(mix_rgb(fire, [1.0; 3], 0.5)).glow(0.9);
        match breed {
            Breed::Cinder => {
                let rim = mix_rgb(shade(front, 0.42), fire, 0.22);
                Look {
                    breed,
                    b,
                    shape,
                    hide: Paint::new(shade(front, 0.03)).edge(rim).of(Stuff::Crumpled),
                    scale: [Paint::new(shade(front, 0.10)).edge(rim), Paint::new(shade(front, 0.17)).edge(rim)],
                    belly: Paint::new(mix_rgb(shade(front, 0.20), of(Hue::Trunk), 0.55)),
                    plate: Paint::new(shade(front, 0.22)).edge(shade(front, 0.55)),
                    horn: Paint::fade(shade(front, 0.16), mix_rgb(shade(front, 0.35), BONE, 0.45)).edge(BONE).of(Stuff::Bark),
                    blade: Paint::new(shade(front, 0.12)).edge(rim),
                    web: Paint::fade(mix_rgb(shade(front, 0.10), mix_rgb(fire, BLOOD, 0.6), 0.55), shade(front, 0.08)).edge(rim).of(Stuff::Tissue),
                    vein: hot,
                    hot,
                    eye: Paint::new(mix_rgb(fire, [1.0, 0.9, 0.5], 0.4)).glow(1.0),
                }
            }
            Breed::Rime => {
                let ice = mix_rgb(water, [0.86, 0.95, 1.0], 0.55);
                Look {
                    breed,
                    b,
                    shape,
                    hide: Paint::new(mix_rgb(shade(water, -0.45), BONE, 0.22)).of(Stuff::Crumpled),
                    scale: [Paint::new(shade(BONE, -0.20)), Paint::new(shade(BONE, -0.06))],
                    belly: Paint::new(mix_rgb(ice, BONE, 0.35)),
                    plate: Paint::new(BONE).edge([1.0; 3]),
                    horn: Paint::fade(mix_rgb(ice, [1.0; 3], 0.4), shade(BONE, -0.10)).edge([1.0; 3]).of(Stuff::Bark),
                    blade: Paint::fade(mix_rgb(ice, [1.0; 3], 0.35), shade(ice, -0.30)).edge([1.0; 3]).glow(0.10).of(Stuff::Tissue),
                    web: Paint::fade(mix_rgb(ice, BONE, 0.30), shade(water, -0.38)).edge([0.96, 0.98, 1.0]).of(Stuff::Tissue),
                    vein: Paint::new(ice).edge([1.0; 3]).glow(0.55),
                    hot,
                    eye: Paint::new(mix_rgb(ice, [0.6, 0.95, 1.0], 0.5)).glow(1.0),
                }
            }
            Breed::Mail => {
                let blood = red(hues);
                let iron = mix_rgb(of(Hue::Stone), [0.40, 0.43, 0.50], 0.80);
                Look {
                    breed,
                    b,
                    shape,
                    hide: Paint::new(shade(blood, -0.42)).of(Stuff::Crumpled),
                    scale: [Paint::new(shade(blood, -0.22)), Paint::new(shade(blood, -0.05))],
                    belly: steel(shade(iron, -0.45), 0.25),
                    plate: steel(shade(iron, -0.10), 0.55),
                    horn: Paint::fade(shade(BONE, -0.05), shade(BONE, -0.45)).edge([0.98, 0.95, 0.88]).of(Stuff::Bark),
                    blade: steel(shade(iron, 0.10), 0.8),
                    web: Paint::fade(shade(blood, -0.10), shade(blood, -0.50)).edge(shade(blood, 0.35)).of(Stuff::Cloth),
                    vein: steel(mix_rgb([0.80, 0.56, 0.20], fire, 0.3), 0.7),
                    hot,
                    eye: Paint::new(mix_rgb(fire, [1.0, 0.85, 0.3], 0.5)).glow(1.0),
                }
            }
        }
    }

    fn desk(&self, edge: f32) -> Desk {
        Desk::new(edge * self.shape.edge)
    }

    /// Small ones have not been torn that often: too many lines on them are only noise.
    fn cracks(&self, n: usize) -> usize {
        if self.shape.fine < 1.0 { n / 3 } else { n }
    }

    /// How many rows there are, when a grown dragon has `n` of them on `long` metres and this one is `own` metres long.
    fn rows(&self, n: usize, own: f32, long: f32) -> usize {
        ((n as f32 * self.shape.fine * own / long).round() as usize).clamp(3, n)
    }
}

/// Plates along the lower side with gaps between them, through which it glows.
fn belly(d: &mut Desk, l: &Look, from: f32, to: f32, count: usize, span: Span<'_>, z: f32) {
    let step = (to - from) / count as f32;
    band(d, from, to, count, &|x| [span(x)[0] + 0.03, span(x)[1] - 0.03], z, l.hot);
    for k in 0..count {
        let (a, b) = (from + step * (k as f32 + 0.07), from + step * (k as f32 + 0.93));
        let ([al, ah], [bl, bh]) = (span(a), span(b));
        let mid = (a + b) * 0.5;
        let line = [vec2(a, al - 0.01), vec2(mid, span(mid)[0] - 0.05), vec2(b, bl - 0.01), vec2(b + step * 0.10, (bl + bh) * 0.5), vec2(b, bh), vec2(a, ah), vec2(a + step * 0.10, (al + ah) * 0.5)];
        d.lay(&line, z + 0.03 + 0.003 * (k % 2) as f32, l.belly.shade(if k % 2 == 0 { 0.0 } else { 0.07 }).tilt(0.0, -0.25));
    }
}

/// Blades along an edge: `on` says where it is, `high` how tall they are there; `lean` is where they point.
#[allow(clippy::too_many_arguments)]
fn crest(d: &mut Desk, l: &Look, rng: &mut Rng, from: f32, to: f32, count: usize, on: &dyn Fn(f32) -> f32, high: &dyn Fn(f32) -> f32, lean: f32, z: f32) {
    let step = (to - from) / count as f32;
    for i in 0..count {
        let x = from + step * (i as f32 + 0.5);
        let small = i % 2 == 1;
        let h = high(x) * l.shape.crest * if small { 0.62 } else { 1.0 } * rng.range(0.86, 1.14);
        let w = step.abs() * if small { 0.42 } else { 0.62 };
        let (y, z) = (on(x) - 0.08, z - if small { 0.02 } else { 0.0 });
        let b = l.blade.shade(if small { -0.10 } else { 0.0 });
        let mut two = |left: &[(f32, f32)], right: &[(f32, f32)]| {
            d.on(lay(x, y).z(z), |d| {
                d.lay(&poly(left), 0.0, b.tilt(-0.45, 0.15));
                d.lay(&poly(right), 0.0, b.shade(-0.16).tilt(0.45, 0.0));
            });
        };
        match l.breed {
            Breed::Cinder => {
                let tip = (lean * h * 0.85, h);
                two(&[(-w, 0.0), (0.05 * w, 0.0), (lean * h * 0.28, h * 0.52), tip, (lean * h * 0.18 - w * 0.55, h * 0.46)], &[(0.05 * w, 0.0), (w, 0.0), (lean * h * 0.36 + w * 0.45, h * 0.44), tip, (lean * h * 0.28, h * 0.52)]);
            }
            Breed::Rime => {
                let a = lean * rng.range(0.1, 0.9);
                let tip = (a * h, h * 1.12);
                two(&[(-w * 0.55, 0.0), (0.0, 0.0), (a * h * 0.75 + w * 0.1, h * 0.78), tip, (a * h * 0.6 - w * 0.5, h * 0.66)], &[(0.0, 0.0), (w * 0.5, 0.0), (a * h * 0.7 + w * 0.45, h * 0.70), tip, (a * h * 0.75 + w * 0.1, h * 0.78)]);
            }
            Breed::Mail => {
                let a = lean * 0.35;
                let tip = (a * h, h * 0.98);
                two(&[(-w * 0.62, 0.0), (0.0, 0.0), (a * h * 0.8, h * 0.8), tip, (a * h * 0.78 - w * 0.5, h * 0.74)], &[(0.0, 0.0), (w * 0.62, 0.0), (a * h * 0.78 + w * 0.5, h * 0.74), tip, (a * h * 0.8, h * 0.8)]);
            }
        }
    }
}

/// Half the width of the neck; its root is narrow, because it disappears between the shoulders.
fn neck_half(l: &Look, x: f32) -> f32 {
    let t = (x / l.b.neck.1).clamp(0.0, 1.0);
    l.shape.thick * lerp(0.62, 0.25, t.powf(0.72)) * lerp(0.62, 1.0, smoothstep(0.0, 0.15, t))
}

fn tail_half(l: &Look, x: f32) -> f32 {
    let t = (x / l.b.tail.1).clamp(0.0, 1.0);
    l.shape.thick * (0.05 + 0.42 * (1.0 - t).powf(0.9)) * lerp(0.60, 1.0, smoothstep(0.0, 0.11, t))
}

fn neck(l: &Look, rng: &mut Rng) -> Strip {
    let mut d = l.desk(0.012);
    let long = l.b.neck.1;
    let half = |x: f32| neck_half(l, x);
    let rows = |n: usize| l.rows(n, long, 3.7);
    crest(&mut d, l, rng, 0.04 * long, 0.96 * long, rows(11), &half, &|x| lerp(0.78, 0.42, x / long), -1.0, -0.03);
    band(&mut d, 0.0, long, 18, &|x| [-half(x), half(x)], 0.0, l.hide);
    belly(&mut d, l, 0.03 * long, 0.985 * long, rows(13), &|x| [-half(x) - 0.02, -half(x) * 0.36], 0.012);
    let up = |x: f32| [-half(x) * 0.40, half(x) * 0.98];
    match l.breed {
        Breed::Cinder => scales(&mut d, rng, 0.05, long, rows(17), 4, &up, l.scale, 0.03),
        Breed::Rime => scales(&mut d, rng, 0.05, long, rows(12), 2, &up, l.scale, 0.03),
        Breed::Mail => {
            scales(&mut d, rng, 0.05, long, rows(9), 1, &|x| [-half(x) * 0.42, half(x) * 1.04], [l.plate, l.scale[1]], 0.03);
            let at: Vec<Vec2> = (0..5).map(|i| long * (0.113 + 0.213 * i as f32)).flat_map(|x| [vec2(x, half(x) * 0.80), vec2(x, -half(x) * 0.20)]).collect();
            rivets(&mut d, l, &at, 0.085);
        }
    }
    if l.breed == Breed::Cinder {
        for i in 0..l.cracks(5) {
            let x = long * (0.135 + 0.184 * i as f32) + 0.1 * rng.signed();
            let (from, way) = (vec2(x, half(x) * rng.range(-0.1, 0.5)), vec2(0.135 * long * rng.range(0.7, 1.2), 0.26 * rng.signed()));
            d.lay(&crack(rng, from, way, 0.07), 0.115, l.vein);
        }
    }
    Strip::new(d, long)
}

fn rivets(d: &mut Desk, l: &Look, at: &[Vec2], z: f32) {
    for p in at {
        d.lay(&moved(&disc(0.035, 6), *p), z, l.vein);
    }
}

fn tail(l: &Look, rng: &mut Rng) -> Strip {
    let mut d = l.desk(0.012);
    let long = l.b.tail.1;
    let half = |x: f32| tail_half(l, x);
    let rows = |n: usize| l.rows(n, long, 5.3);
    crest(&mut d, l, rng, 0.05, 0.95 * long, rows(15), &half, &|x| lerp(0.62, 0.20, x / long), 1.0, -0.03);
    // Its back is on the right side of its way, so everything is cut upside down and turned over at the end.
    band(&mut d, 0.0, long, 20, &|x| [-half(x), half(x)], 0.0, l.hide);
    belly(&mut d, l, 0.02 * long, 0.72 * long, rows(11), &|x| [-half(x) - 0.01, -half(x) * 0.42], 0.010);
    // The scales point to the tip, so the rows begin there.
    let (count, teeth) = if l.breed == Breed::Rime { (14, 2) } else { (20, 3) };
    scales(&mut d, rng, long, 0.0, rows(count), teeth, &|x| [-half(x) * 0.44, half(x) * 0.97], l.scale, 0.026);
    let mut over = l.desk(0.012);
    over.glue(&d.model(), lay(0.0, 0.0).wide(-1.0, 1.0).turn(PI));
    Strip::new(over, long)
}

/// The end of the tail; its root is at zero, it points to the right.
fn tip(l: &Look, rng: &mut Rng) -> Desk {
    let mut d = l.desk(0.012);
    let b = l.blade;
    match l.breed {
        Breed::Cinder => {
            d.lay(&poly(&[(-0.12, -0.07), (0.28, -0.16), (0.58, -0.46), (1.02, -0.58), (1.62, -0.34), (1.18, -0.30), (0.88, -0.12), (1.30, 0.16), (0.62, 0.10), (0.30, 0.44), (0.10, 0.10), (-0.12, 0.08)]), 0.0, b);
            d.lay(&poly(&[(0.30, -0.12), (0.60, -0.38), (1.02, -0.50), (1.50, -0.34), (1.10, -0.36), (0.78, -0.16)]), 0.03, b.shade(0.14).tilt(0.0, 0.4));
            d.lay(&crack(rng, vec2(0.05, 0.0), vec2(0.62, -0.18), 0.06), 0.045, l.vein);
        }
        Breed::Rime => {
            for (i, (a, long)) in [(-0.75, 0.62), (0.62, 0.70), (-0.38, 0.95), (0.28, 1.05), (-0.04, 1.35)].into_iter().enumerate() {
                let (w, k) = (0.13, long * rng.range(0.9, 1.1));
                d.on(lay(0.0, 0.0).turn(a).z(0.02 * i as f32), |d| {
                    d.lay(&poly(&[(-0.05, 0.0), (k * 0.72, 0.0), (k, 0.02), (k * 0.70, w), (0.10, w * 0.7)]), 0.0, b.tilt(0.0, 0.45));
                    d.lay(&poly(&[(-0.05, 0.0), (0.10, -w * 0.7), (k * 0.74, -w), (k, 0.02), (k * 0.72, 0.0)]), 0.0, b.shade(-0.15).tilt(0.0, -0.4));
                });
            }
        }
        Breed::Mail => {
            d.lay(&poly(&[(0.10, 0.0), (0.22, -0.52), (0.52, -0.66), (0.92, -0.58), (0.72, -0.30), (0.74, 0.0)]), 0.0, b.shade(-0.10).tilt(0.0, -0.4));
            d.lay(&poly(&[(0.16, 0.05), (0.30, 0.46), (0.42, 0.10)]), 0.0, b.shade(-0.2));
            d.lay(&poly(&[(-0.10, 0.0), (0.95, 0.0), (1.55, 0.0), (0.98, 0.13), (0.80, 0.07), (-0.10, 0.08)]), 0.02, b.tilt(0.0, 0.5));
            d.lay(&poly(&[(-0.10, -0.08), (0.80, -0.07), (0.98, -0.13), (1.55, 0.0), (0.95, 0.0), (-0.10, 0.0)]), 0.02, b.shade(-0.2).tilt(0.0, -0.5));
            rivets(&mut d, l, &[vec2(0.30, -0.03), vec2(0.52, -0.03)], 0.04);
        }
    }
    d
}

const BACK: [(f32, f32); 7] = [(-2.10, 0.26), (-1.55, 0.56), (-0.95, 0.50), (-0.25, 0.44), (0.50, 0.62), (1.10, 0.62), (1.62, 0.34)];
const UNDER: [(f32, f32); 7] = [(-2.10, 0.00), (-1.62, -0.34), (-1.05, -0.28), (-0.45, -0.46), (0.30, -0.78), (1.00, -0.86), (1.62, -0.40)];

fn trunk(l: &Look, rng: &mut Rng) -> Desk {
    let mut d = l.desk(0.016);
    let (up, low) = (|x: f32| height(&BACK, x), |x: f32| height(&UNDER, x));
    crest(&mut d, l, rng, -1.95, 1.0, l.rows(9, 1.0, 1.0), &up, &|x| 0.50 + 0.34 * smoothstep(-2.0, 0.4, x), -0.75, -0.05);
    let mut line: Line = UNDER.iter().map(|p| vec2(p.0, p.1)).collect();
    line.push(vec2(1.80, 0.0));
    line.extend(BACK.iter().rev().map(|p| vec2(p.0, p.1)));
    d.lay(&line, 0.0, l.hide);
    belly(&mut d, l, -1.35, 1.58, l.rows(10, 1.0, 1.0), &|x| [low(x) - 0.03, low(x) + 0.30], 0.012);
    let side = |x: f32| [low(x) + 0.26, up(x) * 0.97];
    match l.breed {
        Breed::Rime => {
            scales(&mut d, rng, -2.05, 1.4, l.rows(11, 1.0, 1.0), 3, &|x| [lerp(low(x), up(x), 0.55), up(x) * 0.97], l.scale, 0.03);
            // Ribs over the dark inside.
            for i in 0..7 {
                let x = -0.85 + 0.31 * i as f32;
                let (a, b) = (lerp(low(x), up(x), 0.66), low(x + 0.12) + 0.16);
                let way = curve(&[vec2(x, a), vec2(x - 0.16, lerp(a, b, 0.4)), vec2(x - 0.10, lerp(a, b, 0.75)), vec2(x + 0.10, b)], 3);
                d.lay(&spike(&way, 0.17), 0.055 + 0.004 * i as f32, l.plate.tilt(-0.3, 0.1));
            }
        }
        _ => scales(&mut d, rng, -2.05, 1.5, l.rows(12, 1.0, 1.0), l.rows(6, 1.0, 1.0), &side, l.scale, 0.03),
    }
    if l.breed == Breed::Cinder {
        for (x, y, dx, dy) in [(-0.3, -0.1, 0.7, 0.28), (-1.2, 0.1, 0.8, 0.1), (0.2, 0.3, 0.75, -0.42), (-0.7, 0.28, 0.5, -0.45)].into_iter().take(l.cracks(4)) {
            d.lay(&crack(rng, vec2(x, y), vec2(dx, dy), 0.10), 0.095, l.vein);
        }
    }
    if l.breed == Breed::Mail {
        // A saddle cloth of steel over the back.
        for i in 0..4 {
            let (a, b) = (-0.95 + 0.42 * i as f32, -0.48 + 0.42 * i as f32);
            let line = [vec2(b, up(b) + 0.03), vec2(a, up(a) + 0.03), vec2(a - 0.02, 0.02), vec2((a + b) * 0.5, -0.12), vec2(b, 0.02)];
            d.lay(&line, 0.090 + 0.006 * i as f32, l.plate.shade(-0.14 - 0.08 * (i % 2) as f32).tilt(-0.15, 0.05));
            rivets(&mut d, l, &[vec2(a + 0.10, 0.08), vec2(b - 0.10, 0.08)], 0.12);
        }
    }
    d
}

/// Skin over a bone that lies along x, with scales that point to its end.
fn shank(l: &Look, rng: &mut Rng, front: &[(f32, f32)], back: &[(f32, f32)], rows: usize, teeth: usize) -> Desk {
    let mut d = l.desk(0.012);
    let mut line: Line = back.iter().map(|p| vec2(p.0, p.1)).collect();
    line.extend(front.iter().rev().map(|p| vec2(p.0, p.1)));
    d.lay(&line, 0.0, l.hide);
    let (a, b) = (front[0].0.max(back[0].0), front[front.len() - 1].0.min(back[back.len() - 1].0));
    scales(&mut d, rng, b, a, l.rows(rows, 1.0, 1.0), teeth, &|x| [height(back, x) * 0.86, height(front, x) * 0.86], l.scale, 0.018);
    d
}

fn claw(d: &mut Desk, l: &Look, x: f32, y: f32, k: f32, z: f32) {
    d.on(lay(x, y).size(k).z(z), |d| {
        d.lay(&poly(&[(-0.02, 0.10), (0.20, 0.09), (0.44, -0.08), (0.52, -0.27), (0.30, -0.13), (0.0, -0.08)]), 0.0, l.horn);
        d.lay(&poly(&[(0.0, 0.07), (0.20, 0.06), (0.42, -0.08), (0.48, -0.20), (0.24, -0.02)]), 0.012, l.horn.shade(0.25).tilt(0.0, 0.5));
    });
}

/// A foot with three claws in front and one behind. Its joint is at zero, 0.24 above the ground.
fn paw(l: &Look, k: f32) -> Desk {
    let mut d = l.desk(0.010);
    d.on(lay(0.0, 0.0).size(k), |d| {
        d.lay(&spike(&poly(&[(-0.08, -0.06), (-0.30, -0.08), (-0.46, -0.25)]), 0.17), -0.020, l.horn);
        d.lay(&poly(&[(-0.20, 0.04), (-0.26, -0.15), (-0.15, -0.25), (0.14, -0.25), (0.22, -0.10), (0.13, 0.11), (-0.06, 0.15)]), 0.0, l.scale[0].shade(-0.12));
        for (i, (x, up)) in [(0.24, 0.01), (0.06, 0.06), (-0.12, 0.02)].into_iter().enumerate() {
            // Knuckles are the highest point, and only the claws touch the ground.
            let z = 0.012 + 0.024 * i as f32;
            let p = l.scale[i % 2].shade(-0.08 + 0.06 * i as f32);
            d.lay(&spike(&poly(&[(x + 0.24, -0.08), (x + 0.46, -0.05), (x + 0.62, -0.25)]), 0.17), z - 0.006, l.horn);
            d.lay(&poly(&[(x - 0.24, 0.02), (x - 0.03, 0.15 + up), (x + 0.16, 0.13 + up), (x + 0.35, -0.02), (x + 0.37, -0.15), (x + 0.25, -0.18), (x + 0.15, -0.05), (x, -0.03), (x - 0.18, -0.14)]), z, p.tilt(0.1, 0.1));
            d.lay(&poly(&[(x - 0.05, 0.12 + up), (x + 0.15, 0.115 + up), (x + 0.33, -0.03), (x + 0.21, -0.01), (x + 0.08, 0.05 + up)]), z + 0.009, l.plate.shade(-0.06).tilt(0.0, 0.5));
        }
    });
    d
}

/// All parts of a front leg and of a hind leg.
fn legs(l: &Look, rng: &mut Rng) -> [Vec<Arc<Model>>; 2] {
    let mail = l.breed == Breed::Mail;
    let guard = |d: &mut Desk, line: &[(f32, f32)], z: f32| {
        d.lay(&poly(line), z, l.plate.tilt(0.1, 0.3));
    };
    let mut upper = shank(l, rng, &[(-0.40, 0.10), (-0.26, 0.38), (0.15, 0.46), (0.60, 0.31), (1.08, 0.17), (1.22, 0.02)], &[(-0.40, -0.10), (-0.24, -0.36), (0.12, -0.42), (0.60, -0.29), (1.08, -0.18), (1.22, -0.02)], 7, 4);
    if mail {
        guard(&mut upper, &[(-0.46, -0.20), (0.02, -0.52), (0.26, -0.30), (0.34, 0.10), (0.20, 0.52), (-0.24, 0.50)], 0.07);
        guard(&mut upper, &[(-0.50, -0.14), (-0.14, -0.46), (0.02, -0.24), (0.08, 0.10), (-0.02, 0.48), (-0.32, 0.46)], 0.10);
        rivets(&mut upper, l, &[vec2(0.18, -0.20), vec2(0.20, 0.28), vec2(-0.06, -0.18), vec2(-0.08, 0.30)], 0.12);
    } else {
        // Thorns on the shoulder.
        for (x, y, a) in [(-0.24, 0.10, 2.5), (-0.06, -0.20, 3.3), (0.10, 0.22, 2.2)] {
            let way = Vec2::angled(a) * 0.52;
            upper.lay(&spike(&[vec2(x, y), vec2(x, y) + way * 0.6, vec2(x, y) + way + vec2(-0.02, -0.10)], 0.20), 0.055, l.horn);
        }
    }
    let mut lower = shank(l, rng, &[(-0.16, 0.12), (0.05, 0.23), (0.45, 0.20), (1.00, 0.14), (1.16, 0.05)], &[(-0.16, -0.12), (0.12, -0.24), (0.60, -0.17), (1.05, -0.13), (1.16, -0.05)], 7, 3);
    lower.lay(&spike(&[vec2(0.10, -0.12), vec2(-0.12, -0.32), vec2(-0.42, -0.42)], 0.24), -0.01, l.horn);
    let mut thigh = shank(l, rng, &[(-0.44, 0.10), (-0.30, 0.44), (0.10, 0.58), (0.60, 0.48), (1.10, 0.24), (1.30, 0.05)], &[(-0.44, -0.16), (-0.20, -0.48), (0.30, -0.52), (0.80, -0.35), (1.22, -0.17), (1.30, -0.04)], 9, 5);
    let mut shin = shank(l, rng, &[(-0.16, 0.10), (0.08, 0.25), (0.50, 0.18), (1.02, 0.11), (1.14, 0.04)], &[(-0.16, -0.10), (0.08, -0.24), (0.40, -0.26), (0.85, -0.13), (1.14, -0.06)], 7, 3);
    if mail {
        guard(&mut lower, &[(0.14, 0.27), (0.98, 0.18), (0.94, -0.02), (0.16, -0.08)], 0.05);
        guard(&mut shin, &[(0.10, 0.28), (0.98, 0.16), (0.96, -0.02), (0.12, -0.08)], 0.05);
        guard(&mut thigh, &[(0.92, 0.34), (1.30, 0.14), (1.28, -0.12), (0.98, -0.18), (0.84, 0.06)], 0.07);
        guard(&mut thigh, &[(-0.40, 0.30), (0.26, 0.60), (0.40, 0.22), (0.14, -0.10), (-0.34, -0.16)], 0.07);
        rivets(&mut thigh, l, &[vec2(1.08, 0.10), vec2(0.22, 0.36), vec2(-0.20, 0.10)], 0.085);
    } else {
        thigh.lay(&spike(&[vec2(1.02, 0.16), vec2(1.34, 0.30), vec2(1.62, 0.22)], 0.26), 0.05, l.horn);
    }
    if l.breed == Breed::Cinder && l.cracks(1) > 0 {
        thigh.lay(&crack(rng, vec2(0.0, 0.16), vec2(0.8, -0.14), 0.09), 0.07, l.vein);
        upper.lay(&crack(rng, vec2(0.3, 0.05), vec2(0.6, 0.04), 0.07), 0.065, l.vein);
    }
    let mut meta = shank(l, rng, &[(-0.14, 0.08), (0.08, 0.15), (0.60, 0.11), (0.80, 0.08)], &[(-0.14, -0.10), (0.10, -0.14), (0.60, -0.11), (0.80, -0.08)], 5, 2);
    meta.lay(&spike(&[vec2(0.06, -0.06), vec2(-0.12, -0.20), vec2(-0.38, -0.20)], 0.18), -0.01, l.horn);
    // The patterns are those of a grown one; the bones of a small one are shorter.
    let fit = |d: Desk, own: f32, long: f32| {
        let mut out = l.desk(0.012);
        out.glue(&d.model(), lay(0.0, 0.0).wide(own / long, l.shape.thick));
        out.done()
    };
    let (arm, leg) = (l.b.arm, l.b.leg);
    [
        vec![fit(upper, arm[0], LARGE.arm[0]), fit(lower, arm[1], LARGE.arm[1]), paw(l, l.shape.paw).done()],
        vec![fit(thigh, leg[0], LARGE.leg[0]), fit(shin, leg[1], LARGE.leg[1]), fit(meta, leg[2], LARGE.leg[2]), paw(l, 1.06 * l.shape.paw).done()],
    ]
}

/// A piece of the skin of a wing: the triangle it spans in the open wing and what was cut for it.
struct Web {
    from: [Vec2; 3],
    model: Arc<Model>,
}

/// `a` is where the bones meet, `b` and `c` are their ends. A `free` edge from `b` to `c` is torn.
fn web(l: &Look, rng: &mut Rng, [a, b, c]: [Vec2; 3], free: bool) -> Web {
    // It is cut with its free edge upwards, because the wind moves the upper end of a sheet.
    let up = ((b - a) + (c - a)).angle();
    let turn = |p: Vec2| Vec2::angled((p - a).angle() - up + FRAC_PI_2) * (p - a).length();
    let (b, c) = (turn(b), turn(c));
    let from = [Vec2::ZERO, b, c];
    let long = (b.length() + c.length()) * 0.5;
    let mut d = l.desk(0.014).sway(long * 0.45, long * 1.05);
    let deep = if free { long * rng.range(0.13, 0.17) } else { 0.0 };
    let n = 12;
    let edge: Line = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let bow = (PI * t).sin().max(0.0).powf(0.62) * deep;
            let cut = match l.breed {
                // Teeth like on a banner.
                Breed::Mail => if i % 3 == 1 { -0.11 * long } else { 0.0 },
                Breed::Cinder => rng.signed() * 0.05 + if i > 1 && i < n - 1 && rng.chance(0.20) { rng.range(0.10, 0.34) * long * 0.6 } else { 0.0 },
                Breed::Rime => rng.signed() * 0.08 + if i > 1 && i < n - 1 && i % 2 == 0 { rng.range(0.06, 0.40) * long * 0.7 } else { 0.0 },
            };
            let p = b + (c - b) * t;
            if free && i > 0 && i < n { p - p.normalized() * (bow + cut).max(-0.02) } else { p }
        })
        .collect();
    let mid = n / 2;
    let halves = [(&edge[..=mid], -0.34, 0.0), (&edge[mid..], 0.34, -0.13)];
    for (part, tilt, dark) in halves {
        let mut line = vec![Vec2::ZERO];
        line.extend(part);
        let paint = l.web.shade(dark).tilt(tilt, 0.1);
        // Old holes near the edge.
        let hole = |rng: &mut Rng| -> Line {
            let at = part[part.len() / 2] * rng.range(0.50, 0.74);
            let r = long * rng.range(0.035, 0.065);
            (0..7).map(|i| at + Vec2::angled(i as f32 / 7.0 * 6.283) * r * rng.range(0.6, 1.3) * if i % 2 == 0 { 1.0 } else { 0.7 }).collect()
        };
        let holes = if free && long > 1.8 && rng.chance(match l.breed { Breed::Rime => 0.9, Breed::Cinder => 0.45, Breed::Mail => 0.0 }) { vec![hole(rng)] } else { Vec::new() };
        d.lay_open(&line, &holes, 0.0, paint);
    }
    if free && long > 1.2 {
        let (inner, outer) = (0.10 * long, 1.0);
        match l.breed {
            Breed::Cinder => {
                // The edge smoulders like paper that was too close to the fire.
                let mut rim: Line = edge.iter().map(|p| *p * (1.0 + 0.045 / p.length().max(0.5) * 1.6)).collect();
                rim.extend(edge.iter().rev().map(|p| *p * 0.90));
                d.lay(&rim, -0.010, l.vein);
                for k in [0.32, 0.68].into_iter().take(l.cracks(2)) {
                    let p = b + (c - b) * k;
                    d.lay(&crack(rng, p.normalized() * inner, p * 0.62 * outer, 0.055), 0.010, l.vein);
                }
            }
            Breed::Rime => {
                for k in [0.25, 0.5, 0.75] {
                    let p = b + (c - b) * k;
                    d.lay(&spike(&[p * 0.06, p * 0.34, p * rng.range(0.5, 0.66)], 0.05), 0.010, l.vein.shade(0.1));
                }
            }
            Breed::Mail => {
                // A hem with gold.
                let mut hem: Line = edge.iter().map(|p| *p * 0.90).collect();
                hem.extend(edge.iter().rev().map(|p| *p * 0.86));
                d.lay(&hem, 0.010, l.vein);
            }
        }
    }
    Web { from, model: d.done() }
}

/// The bones of a wing, each 1 long: arm, forearm, fingers, and two claws.
fn bones(l: &Look, rng: &mut Rng) -> Vec<Arc<Model>> {
    let skin = l.scale[0];
    let mut out = Vec::new();
    let thick = l.shape.thick;
    for (i, w) in [0.20 * thick, 0.15 * thick].into_iter().enumerate() {
        let long = l.b.wing_bones[i];
        let mut d = l.desk(0.012);
        d.lay(&poly(&[(-0.12, -w), (0.10, -w * 1.15), (long * 0.5, -w * 0.70), (long - 0.05, -w * 0.85), (long + 0.10, 0.0), (long - 0.05, w * 0.85), (long * 0.5, w * 0.62), (0.10, w * 1.05), (-0.12, w * 0.9)]), 0.0, l.hide.shade(0.06));
        let (paint, teeth) = if l.breed == Breed::Mail { ([l.plate, l.plate.shade(-0.12)], 1) } else { (l.scale, 2) };
        scales(&mut d, rng, long, 0.0, l.rows(8, 1.0, 1.0), teeth, &|x| [-w * lerp(0.95, 0.65, x / long), w * lerp(0.95, 0.65, x / long)], paint, 0.014);
        if i == 0 {
            // The shoulder: a plate over the joint.
            d.lay(&poly(&[(-0.26, -0.02), (-0.16, -0.24), (0.08, -0.29), (0.30, -0.15), (0.42, 0.02), (0.26, 0.20), (0.02, 0.29), (-0.18, 0.21)]), 0.062, l.plate.shade(-0.16).tilt(-0.2, 0.2));
            d.lay(&poly(&[(-0.14, 0.0), (-0.06, -0.15), (0.12, -0.17), (0.26, 0.0), (0.12, 0.14), (-0.06, 0.15)]), 0.078, l.plate.tilt(-0.2, 0.35));
        }
        out.push(Arc::new(unit(d, long)));
    }
    for long in l.b.fingers {
        let mut d = l.desk(0.010);
        let w = 0.078 * thick;
        d.lay(&poly(&[(-0.06, -w), (0.14, -w * 1.5), (long * 0.38, -w * 0.72), (long * 0.43, -w * 1.25), (long * 0.48, -w * 0.62), (long * 0.90, -w * 0.38), (long + 0.16, w * 0.2), (long * 0.92, w * 0.50), (long * 0.48, w * 0.70), (long * 0.43, w * 1.3), (long * 0.38, w * 0.8), (0.14, w * 1.5), (-0.06, w)]), 0.0, skin.shade(0.05));
        d.lay(&poly(&[(0.05, 0.0), (long * 0.40, 0.0), (long * 0.92, 0.0), (long * 0.48, w * 0.55), (long * 0.38, w * 0.62), (0.14, w * 1.2)]), 0.010, skin.shade(0.16).tilt(0.0, 0.5));
        d.lay(&poly(&[(long - 0.05, -w * 0.5), (long + 0.10, -w * 0.3), (long + 0.30, w * 0.9), (long + 0.04, w * 0.6)]), 0.012, l.horn);
        out.push(Arc::new(unit(d, long)));
    }
    let mut thumb = l.desk(0.010);
    claw(&mut thumb, l, 0.0, 0.05, 1.25, 0.0);
    claw(&mut thumb, l, -0.12, 0.0, 0.8, -0.02);
    let mut spur = l.desk(0.010);
    spur.lay(&spike(&[vec2(-0.10, 0.0), vec2(0.20, 0.03), vec2(0.52, -0.06)], 0.24), 0.0, l.horn);
    out.extend([thumb.done(), spur.done()]);
    out
}

/// Teeth along a line of points, alternately long and short.
fn fangs(d: &mut Desk, along: &[(f32, f32)], count: usize, long: f32, down: f32, paint: Paint, z: f32) {
    let (a, b) = (along[0].0, along[along.len() - 1].0);
    for i in 0..count {
        let x = lerp(a, b, (i as f32 + 0.5) / count as f32);
        let (y, w) = (height(along, x), (b - a) / count as f32 * 0.44);
        let h = long * [1.0, 0.55, 0.8, 0.5][i % 4] * lerp(0.75, 1.25, i as f32 / count as f32);
        d.lay(&poly(&[(x - w, y - down * 0.03), (x + w, y - down * 0.03), (x - 0.02, y + down * h)]), z, paint.tilt(-0.3, 0.0));
    }
}

fn horn(d: &mut Desk, l: &Look, way: &[(f32, f32)], wide: f32, z: f32, rings: usize) {
    let line = curve(&poly(way), 3);
    d.lay(&spike(&line, wide), z, l.horn);
    // A second sheet on its upper side, and rings where it grew.
    let upper: Line = line.iter().map(|p| *p + vec2(0.0, wide * 0.10)).collect();
    d.lay(&spike(&upper, wide * 0.45), z + 0.014, l.horn.shade(0.22).tilt(0.0, 0.5));
    let n = line.len();
    for i in 0..rings {
        let k = 1 + i * (n - 3) / rings.max(1);
        let (p, way) = (line[k], (line[k + 1] - line[k]).normalized());
        let w = wide * 0.5 * (1.0 - (k as f32 / (n - 1) as f32).powf(1.4)) * 1.25;
        d.on(lay(p.x, p.y).turn(way.angle()).z(z + 0.022), |d| {
            d.lay(&poly(&[(-0.025, -w), (0.03, -w * 0.9), (0.03, w * 0.9), (-0.025, w)]), 0.0, l.horn.shade(-0.28));
        });
    }
}

struct Skull {
    head: Desk,
    /// Horns on the far side.
    behind: Desk,
    jaw: Desk,
    eye: Desk,
}

/// The head looks to the right; zero is where the neck ends. The jaw hangs on its hinge.
fn skull(l: &Look, rng: &mut Rng) -> Skull {
    let (mut head, mut behind, mut jaw, mut eye) = (l.desk(0.011), l.desk(0.011), l.desk(0.011), l.desk(0.006));
    let tooth = Paint::new(shade(BONE, 0.10)).edge([1.0; 3]);
    let flesh = Paint::new([0.32, 0.05, 0.05]);
    // The mouth, behind both rows of teeth: it burns before the fire comes.
    head.lay(&poly(&[(0.02, -0.02), (0.70, 0.00), (1.10, -0.02), (0.70, -0.16), (0.36, -0.34), (0.08, -0.34)]), -0.030, l.hot);
    jaw.lay(&poly(&[(0.12, 0.02), (0.62, 0.07), (0.96, 0.10), (1.20, 0.22), (1.10, 0.08), (1.26, 0.07), (0.90, 0.0), (0.2, -0.05)]), 0.004, flesh.shade(0.12));
    eye.on(lay(0.0, 0.0).size(l.shape.eye), |d| {
        d.lay(&poly(&[(-0.18, -0.045), (-0.02, -0.055), (0.15, 0.035), (-0.02, 0.040)]), 0.0, l.eye);
        d.lay(&poly(&[(-0.015, -0.050), (0.02, -0.035), (0.015, 0.035), (-0.02, 0.038)]), 0.006, Paint::new([0.05, 0.02, 0.02]));
    });
    match l.breed {
        Breed::Cinder => {
            head.lay(&poly(&[(-0.20, -0.10), (0.15, -0.17), (0.55, -0.10), (1.00, -0.06), (1.36, -0.09), (1.58, -0.24), (1.62, -0.02), (1.48, 0.14), (1.24, 0.15), (0.95, 0.22), (0.72, 0.37), (0.42, 0.47), (0.08, 0.44), (-0.22, 0.28)]), 0.0, l.hide);
            fangs(&mut head, &[(0.46, -0.10), (1.00, -0.06), (1.34, -0.09)], 8, 0.21, -1.0, tooth, -0.010);
            head.lay(&poly(&[(-0.14, -0.06), (0.18, -0.15), (0.52, -0.05), (0.48, 0.12), (0.22, 0.24), (-0.10, 0.16)]), 0.016, l.scale[0].tilt(-0.2, -0.1));
            head.lay(&poly(&[(0.34, -0.03), (0.66, 0.06), (1.20, 0.02), (1.54, -0.03), (1.57, -0.20), (1.37, -0.08), (1.00, -0.045), (0.56, -0.085)]), 0.022, l.scale[0].shade(-0.03).tilt(0.1, -0.35));
            head.lay(&poly(&[(0.60, 0.20), (0.92, 0.10), (1.20, 0.05), (1.52, 0.01), (1.58, 0.02), (1.47, 0.125), (1.23, 0.135), (0.94, 0.20), (0.70, 0.33)]), 0.030, l.scale[1].shade(0.05).tilt(0.0, 0.55));
            head.lay(&poly(&[(1.36, 0.07), (1.50, 0.075), (1.42, 0.02)]), 0.040, l.vein);
            head.lay(&poly(&[(0.40, 0.20), (0.56, 0.09), (0.84, 0.17), (0.64, 0.28)]), 0.036, l.hide.shade(-0.5));
            // The brow, with thorns.
            head.lay(&poly(&[(0.10, 0.30), (0.44, 0.27), (0.70, 0.245), (1.02, 0.13), (0.92, 0.28), (0.80, 0.30), (0.78, 0.42), (0.62, 0.40), (0.56, 0.54), (0.40, 0.48), (0.28, 0.62), (0.08, 0.48)]), 0.050, l.plate.tilt(-0.1, 0.5));
            for (x, y, a, long) in [(-0.06, -0.04, 3.32, 0.52), (-0.02, 0.06, 3.02, 0.62), (0.10, -0.12, 3.62, 0.40)] {
                let w = Vec2::angled(a) * long;
                head.lay(&spike(&[vec2(x, y), vec2(x, y) + w * 0.55 + vec2(0.0, -0.03), vec2(x, y) + w], 0.15), 0.012, l.horn);
            }
            horn(&mut head, l, &[(0.20, 0.38), (-0.12, 0.60), (-0.52, 0.70), (-0.95, 0.82), (-1.34, 1.16)], 0.25, 0.058, 5);
            horn(&mut head, l, &[(0.02, 0.22), (-0.28, 0.32), (-0.62, 0.32), (-0.96, 0.46)], 0.16, 0.044, 3);
            horn(&mut behind, l, &[(0.34, 0.42), (0.06, 0.70), (-0.30, 0.86), (-0.66, 1.02), (-0.98, 1.38)], 0.22, 0.0, 5);
            head.lay(&crack(rng, vec2(0.02, 0.10), vec2(0.42, -0.10), 0.05), 0.034, l.vein);
            jaw.lay(&poly(&[(-0.18, 0.06), (0.30, 0.03), (0.80, 0.00), (1.14, 0.01), (1.32, 0.12), (1.38, -0.02), (1.22, -0.13), (0.80, -0.19), (0.36, -0.26), (-0.04, -0.23), (-0.22, -0.08)]), 0.0, l.hide);
            jaw.lay(&poly(&[(0.02, -0.10), (0.80, -0.09), (1.24, -0.04), (1.22, -0.12), (0.80, -0.18), (0.36, -0.25), (-0.02, -0.21)]), 0.018, l.scale[1].tilt(0.0, -0.4));
            fangs(&mut jaw, &[(0.42, 0.02), (0.80, 0.00), (1.22, 0.05)], 7, 0.17, 1.0, tooth, 0.008);
            for (x, y, dx, dy) in [(0.98, -0.12, -0.16, -0.34), (0.70, -0.17, -0.22, -0.42), (0.38, -0.22, -0.28, -0.34)] {
                jaw.lay(&spike(&[vec2(x, y), vec2(x + dx * 0.4, y + dy * 0.55), vec2(x + dx, y + dy)], 0.13), -0.012, l.horn);
            }
        }
        Breed::Rime => {
            let line = poly(&[(-0.18, -0.10), (0.10, -0.17), (0.34, -0.10), (0.50, 0.00), (0.70, -0.09), (1.10, -0.08), (1.48, -0.14), (1.70, -0.14), (1.74, 0.02), (1.60, 0.11), (1.30, 0.13), (1.02, 0.18), (0.84, 0.27), (0.66, 0.40), (0.38, 0.49), (0.06, 0.47), (-0.22, 0.30)]);
            let holes = [poly(&[(0.42, 0.14), (0.58, 0.06), (0.84, 0.15), (0.72, 0.28), (0.50, 0.30)]), poly(&[(1.32, 0.00), (1.54, -0.02), (1.56, 0.05), (1.40, 0.085)])];
            head.lay(&poly(&[(0.30, 0.02), (0.95, 0.02), (1.60, -0.05), (1.58, 0.09), (0.90, 0.20), (0.60, 0.36), (0.32, 0.36)]), -0.012, Paint::new([0.05, 0.05, 0.08]));
            fangs(&mut head, &[(0.62, -0.06), (1.10, -0.07), (1.62, -0.13)], 10, 0.22, -1.0, tooth, -0.008);
            head.lay_open(&line, &holes, 0.012, l.plate);
            head.lay(&poly(&[(0.86, 0.24), (1.04, 0.16), (1.32, 0.115), (1.60, 0.10), (1.72, 0.02), (1.30, 0.085), (1.02, 0.12), (0.88, 0.17)]), 0.026, l.plate.shade(0.3).tilt(0.0, 0.5));
            head.lay(&poly(&[(0.08, -0.02), (0.44, 0.05), (0.90, 0.02), (1.20, -0.03), (0.86, -0.045), (0.46, -0.02), (0.12, -0.11)]), 0.034, l.plate.shade(-0.10).tilt(0.0, 0.35));
            head.lay(&poly(&[(0.30, 0.30), (0.70, 0.27), (1.00, 0.18), (0.86, 0.36), (0.62, 0.50), (0.30, 0.56), (0.02, 0.50)]), 0.044, l.plate.shade(0.12).tilt(-0.1, 0.5));
            for (x, y, dx, dy) in [(0.12, 0.30, 0.22, -0.26), (1.10, 0.10, 0.10, -0.13), (-0.04, 0.12, 0.26, -0.04)] {
                head.lay(&crack(rng, vec2(x, y), vec2(dx, dy), 0.035), 0.050, l.plate.shade(-0.65));
            }
            let antler = |d: &mut Desk, l: &Look, z: f32| {
                horn(d, l, &[(0.12, 0.42), (-0.16, 0.80), (-0.56, 1.10), (-1.06, 1.26), (-1.46, 1.62)], 0.20, z, 4);
                for (i, tine) in [[(-0.10, 0.72), (0.04, 1.02), (0.02, 1.42)], [(-0.50, 1.04), (-0.44, 1.36), (-0.60, 1.74)], [(-0.92, 1.20), (-1.18, 1.24), (-1.52, 1.18)], [(0.06, 0.50), (0.34, 0.72), (0.74, 1.00)]].into_iter().enumerate() {
                    d.lay(&spike(&poly(&tine), 0.13), z - 0.006 + 0.003 * i as f32, l.horn.shade(-0.06));
                }
            };
            antler(&mut head, l, 0.058);
            behind.on(lay(0.20, 0.06).size(0.94), |d| antler(d, l, 0.0));
            // A collar of ice where the neck begins.
            for (a, long) in [(2.62, 0.72), (3.05, 0.92), (3.42, 0.66)] {
                let w = Vec2::angled(a);
                let s = vec2(-w.y, w.x) * 0.10;
                let at = vec2(0.02, 0.10);
                head.lay(&[at - s, at + s, at + w * long * 0.7 + s, at + w * long, at + w * long * 0.66 - s], 0.008, l.blade.tilt(-0.2, 0.3));
            }
            jaw.lay(&poly(&[(-0.16, 0.10), (0.04, 0.12), (0.20, 0.00), (0.80, -0.02), (1.30, 0.00), (1.48, 0.10), (1.54, -0.03), (1.34, -0.11), (0.80, -0.14), (0.30, -0.19), (0.0, -0.18), (-0.18, -0.06)]), 0.0, l.plate.shade(-0.12));
            jaw.lay(&poly(&[(0.10, -0.10), (0.80, -0.07), (1.40, -0.02), (1.34, -0.10), (0.80, -0.13), (0.30, -0.18)]), 0.014, l.plate.shade(-0.30).tilt(0.0, -0.3));
            fangs(&mut jaw, &[(0.42, 0.00), (0.80, -0.02), (1.40, 0.04)], 9, 0.19, 1.0, tooth, 0.008);
            // Icicles instead of a beard.
            for i in 0..7 {
                let (x, h) = (0.24 + 0.17 * i as f32, [0.24, 0.42, 0.30, 0.56, 0.34, 0.44, 0.22][i] * rng.range(0.85, 1.15));
                jaw.lay(&poly(&[(x - 0.055, -0.12), (x + 0.055, -0.12), (x + 0.02, -0.12 - h)]), -0.012 - 0.004 * (i % 2) as f32, l.blade.tilt(-0.3, 0.0));
            }
        }
        Breed::Mail => {
            let iron = l.plate;
            head.lay(&poly(&[(-0.24, -0.12), (0.30, -0.20), (0.70, -0.12), (1.20, -0.12), (1.40, -0.22), (1.54, -0.10), (1.50, 0.08), (1.32, 0.22), (1.02, 0.32), (0.78, 0.42), (0.46, 0.54), (0.10, 0.54), (-0.24, 0.36)]), 0.0, l.hide);
            fangs(&mut head, &[(0.46, -0.14), (1.24, -0.12)], 6, 0.18, -1.0, tooth, -0.010);
            // The visor: two plates with a slit between them for the eyes.
            head.lay(&poly(&[(0.30, -0.06), (0.86, 0.02), (1.30, -0.04), (1.62, -0.12), (1.46, -0.28), (1.22, -0.15), (0.70, -0.15), (0.32, -0.23)]), 0.024, iron.shade(-0.25).tilt(0.1, -0.4));
            for x in [0.84, 0.98, 1.12] {
                head.lay(&poly(&[(x, -0.115), (x + 0.045, -0.115), (x + 0.085, -0.02), (x + 0.04, -0.01)]), 0.036, l.hide.shade(-0.6));
            }
            head.lay(&poly(&[(0.40, 0.02), (0.96, 0.05), (0.96, 0.16), (0.40, 0.28)]), 0.014, l.hide.shade(-0.7));
            head.lay(&poly(&[(0.72, 0.25), (0.90, 0.13), (1.30, 0.03), (1.64, -0.08), (1.56, 0.12), (1.35, 0.25), (1.02, 0.35), (0.76, 0.45), (0.56, 0.42)]), 0.040, iron.shade(0.10).tilt(0.0, 0.5));
            head.lay(&poly(&[(-0.28, 0.40), (-0.22, -0.10), (0.16, -0.24), (0.40, -0.10), (0.46, 0.06), (0.36, 0.22), (0.62, 0.30), (0.80, 0.42), (0.46, 0.60), (0.10, 0.62)]), 0.048, iron.tilt(-0.25, 0.25));
            head.lay(&poly(&[(-0.20, 0.36), (-0.14, -0.02), (0.14, -0.14), (0.26, 0.02), (0.18, 0.28), (0.02, 0.46)]), 0.060, iron.shade(-0.14).tilt(-0.35, 0.0));
            rivets(&mut head, l, &[vec2(-0.12, 0.30), vec2(-0.08, 0.02), vec2(0.12, -0.07), vec2(0.18, 0.10), vec2(0.52, 0.44), vec2(0.30, 0.50), vec2(1.12, 0.22), vec2(1.32, 0.15)], 0.072);
            // A blade on the nose, and horns like a bull.
            head.lay(&poly(&[(1.08, 0.30), (1.42, 0.16), (1.54, 0.46), (1.72, 0.86), (1.36, 0.60)]), 0.030, l.blade.tilt(-0.4, 0.1));
            horn(&mut head, l, &[(0.24, 0.46), (-0.10, 0.66), (-0.22, 0.98), (-0.04, 1.34), (0.38, 1.62)], 0.27, 0.074, 5);
            horn(&mut behind, l, &[(0.44, 0.46), (0.20, 0.72), (0.16, 1.02), (0.36, 1.32), (0.78, 1.52)], 0.23, 0.0, 5);
            // A plume of blades from the back of the helmet.
            for (i, (a, long)) in [(1.95, 0.62), (2.28, 0.90), (2.60, 1.10), (2.92, 1.12), (3.24, 0.94), (3.54, 0.66)].into_iter().enumerate() {
                let (w, at) = (Vec2::angled(a), vec2(-0.02, 0.22));
                let s = vec2(-w.y, w.x) * 0.13;
                head.lay(&[at - s * 0.6, at + w * long * 0.62 - s, at + w * long, at + w * long * 0.62 + s, at + s * 0.6], -0.030 + 0.007 * i as f32, l.scale[i % 2].shade(0.10).tilt(-0.2, 0.3));
            }
            jaw.lay(&poly(&[(-0.20, 0.08), (0.40, 0.02), (1.00, 0.00), (1.28, 0.05), (1.38, -0.10), (1.18, -0.23), (0.70, -0.28), (0.20, -0.30), (-0.18, -0.18)]), 0.0, l.hide);
            jaw.lay(&poly(&[(-0.10, -0.04), (0.60, -0.08), (1.26, -0.06), (1.36, -0.11), (1.18, -0.24), (0.70, -0.29), (0.20, -0.31), (-0.16, -0.19)]), 0.018, iron.shade(-0.12).tilt(0.0, -0.4));
            fangs(&mut jaw, &[(0.40, 0.02), (1.00, 0.0), (1.24, 0.05)], 6, 0.17, 1.0, tooth, 0.008);
            rivets(&mut jaw, l, &[vec2(0.12, -0.18), vec2(0.60, -0.19), vec2(1.02, -0.16)], 0.030);
            for x in [0.40, 0.76] {
                jaw.lay(&poly(&[(x - 0.09, -0.26), (x + 0.09, -0.26), (x - 0.10, -0.56)]), -0.012, l.blade.shade(-0.1));
            }
        }
    }
    Skull { head, behind, jaw, eye }
}

/// Cuts and glues everything.
pub(super) fn kit(l: &Look, hues: &Hues, rng: &mut Rng) -> Kit {
    let mut b = Body::default();
    let mut whole = l.desk(0.016);
    whole.glue(&trunk(l, rng).model(), lay(0.0, 0.0).wide(l.shape.trunk.x, l.shape.trunk.y));
    b.sheet(TRUNK, 0.0, whole);
    let s = skull(l, rng);
    b.sheet(HEAD, 0.105, s.head);
    b.sheet(HEAD, 0.0, s.behind);
    b.sheet(JAW, 0.085, s.jaw);
    let mut end = l.desk(0.012);
    end.glue(&tip(l, rng).model(), lay(0.0, 0.0).size(l.shape.thick * l.shape.paw));
    b.sheet(TIP, -0.02, end);
    let mut c = l.desk(0.010);
    c.lay(&poly(&[(0.0, 0.0), (0.42, 0.10), (0.30, 0.0), (0.42, -0.10)]), 0.0, l.hide.shade(-0.1));
    b.sheet(CHEEK, 0.10, c);
    for (kind, parts) in legs(l, rng).into_iter().enumerate() {
        let near: [f32; 4] = if kind == 0 { [0.15, 0.13, 0.14, 0.0] } else { [0.14, 0.12, 0.10, 0.11] };
        for (i, m) in parts.into_iter().enumerate() {
            b.far(LEGS[2 + kind] + i, near[i] - 0.34, Arc::clone(&m));
            b.add(LEGS[kind] + i, near[i], m);
        }
    }
    let far = WINGS + Cover::Skin(Vec::new()).parts();
    let open = Wing::held(l.b.wing_bones, l.b.fingers, OPEN);
    let mut from = Vec::new();
    for (i, (tri, free)) in webs(&open, l.b.flank - l.b.wing).into_iter().enumerate() {
        let w = web(l, rng, tri, free);
        from.push(w.from);
        b.far(far + i, -0.318 + 0.004 * i as f32, Arc::clone(&w.model));
        b.add(WINGS + i, 0.235 + 0.004 * i as f32, w.model);
    }
    for (i, m) in bones(l, rng).into_iter().enumerate() {
        // The arm lies on the fingers, and they on the skin.
        let z = if i < 2 { 0.020 } else { 0.012 };
        b.far(far + WEBS + i, -0.301 + z, Arc::clone(&m));
        b.add(WINGS + WEBS + i, 0.252 + z, m);
    }
    let mut eyes = Body::default();
    eyes.sheet(EYE, 0.175, s.eye);
    Kit { body: b, eyes, neck: neck(l, rng), tail: tail(l, rng), cover: Cover::Skin(from), fire: hues[Hue::Fire] }
}

// ============================================================================
// Movement
// ============================================================================

pub(super) const STAND: Pose = [0.0, 0.05, 0.0, 0.70, 0.62, -1.28, -0.16, 0.05, 0.55, -0.30, -0.62, 0.0, 0.0, 0.0, 1.0, 0.0];

pub struct Dragon {
    w: Winged,
    /// This blow comes from a claw, not from the jaws.
    claws: bool,
}

impl Dragon {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        let kit = kit(&Look::new(Breed::any(rng), hues, LARGE, GROWN), hues, rng);
        Self { w: Winged::new(LARGE, kit, STAND, HALF, size, rng), claws: false }
    }
}

/// The pose for this moment of what it does. A small one does the same, and more.
pub(super) fn aim(w: &Winged, claws: bool, s: &Scene<'_>) -> Aim {
    let t = w.since;
    let time = s.time + w.seed;
    // Like a snake: never quite still.
    let mut a = w.calm(STAND, HALF, 1.0, s);
    if w.aloft {
        fly(w, &mut a, s);
    }
    let p = &mut a.p;
    match w.deed {
        Deed::Stand | Deed::Fly { .. } if w.aloft => {}
        Deed::Stand => {}
        Deed::Fly { .. } => {
            // Down, with the wings up: the first stroke needs all the way.
            (p[LIFT], p[PITCH], p[HIGH], p[NOD]) = (-0.62, 0.16, -1.5, 0.10);
            a.wing = HALF.mix(OPEN, 0.75);
            (a.quick, a.pull) = (1.9, 2.3);
        }
        Deed::Go { .. } => {
            let k = (w.vel.x.abs() / w.size / 6.0).min(1.0);
            p[NECK] -= 0.10 + 0.24 * k;
            p[LOW] -= 0.10 + 0.25 * k;
            p[HIGH] += 0.15 + 0.35 * k;
            p[LIFT] -= 0.06 + 0.10 * k;
            p[TAIL] -= 0.25 * k;
            a.wing = HALF.mix(SHUT, 0.4 * k);
        }
        Deed::WindUp => {
            let k = smoothstep(0.0, 0.9, t);
            let shiver = tremble(time, 3.0) * 0.035 * k;
            p[HEAT] = 1.0;
            if claws {
                (p[LIFT], p[PITCH], p[LEAN]) = (0.22, 0.42 + shiver, 0.25 + 0.5 * k);
                (p[NECK], p[LOW], p[HIGH], p[NOD], p[GAPE]) = (0.62, 0.55, -1.75, -0.42 + shiver, 0.42);
                (p[REAR], p[CLAW]) = (0.8, 1.0);
                a.paw.0 += vec2(0.05, 0.05) * tremble(s.time, 2.0);
            } else {
                (p[LIFT], p[PITCH], p[LEAN]) = (-0.34, 0.12, -0.60 - 0.12 * k);
                (p[NECK], p[LOW], p[HIGH], p[NOD], p[GAPE]) = (1.18 + shiver, 1.05 + 0.15 * k, -2.35 + shiver * 2.0, -0.30 + shiver, 0.20 + 0.10 * k);
            }
            p[COIL] = -1.3 + 0.5 * noise1(time * 1.1);
            a.wing = HALF.mix(OPEN, 0.42 + 0.10 * k);
            a.wing.arm += shiver;
            (a.quick, a.tense) = (1.25, 1.3);
        }
        Deed::Blow => {
            if claws {
                (p[LIFT], p[PITCH], p[LEAN]) = (-0.30, -0.10, 1.25);
                (p[NECK], p[LOW], p[HIGH], p[NOD], p[GAPE]) = (0.75, 0.35, -1.25, -0.40, 0.75);
                p[CLAW] = if t < 0.42 { 1.0 } else { 0.0 };
                // Raised high, it comes down in an arc.
                a.paw = if t < 0.07 { (vec2(4.5, 1.7), 8.0) } else { (vec2(3.9, 0.24), 7.0) };
            } else {
                (p[LIFT], p[PITCH], p[LEAN]) = (-0.32, -0.06, 0.72);
                (p[NECK], p[LOW], p[HIGH], p[NOD]) = (0.78, -0.62, -1.02, -0.62);
                p[GAPE] = if t < w.b.how.hit - 0.015 { 1.0 } else { 0.02 };
                a.tense = 3.2;
            }
            p[HEAT] = 0.35;
            a.wing = HALF.mix(OPEN, 0.55);
            (a.quick, a.pull) = (6.5, 2.6);
            if t > 0.34 {
                // The long way back.
                let k = smoothstep(0.34, 0.95, t);
                for (i, v) in p.iter_mut().enumerate() {
                    *v = lerp(*v, STAND[i], k);
                }
                a.quick = lerp(1.8, 1.0, k);
                a.tense = lerp(2.0, 1.0, k);
            }
        }
        Deed::Hurt => {
            let k = 1.0 - smoothstep(0.12, 0.80, t);
            p[NECK] += (0.35 + 0.25 * w.luck) * k;
            p[LOW] += 0.55 * k;
            p[HIGH] += (0.9 - 1.3 * w.luck) * k;
            p[NOD] += (0.95 - 0.5 * w.luck) * k;
            p[GAPE] = 0.75 * k;
            p[LEAN] -= 0.55 * k;
            p[PITCH] += 0.16 * k;
            p[LID] = 1.0 - 0.8 * k;
            a.wing = HALF.mix(OPEN, 0.6 * k);
            (a.quick, a.pull, a.tense) = (1.0 + 3.0 * k, 1.0 + 1.6 * k, 0.75);
        }
        Deed::Roar => {
            if t < 0.40 {
                // First it makes itself small.
                (p[LIFT], p[PITCH], p[LEAN]) = (-0.62, -0.10, -0.25);
                (p[NECK], p[LOW], p[HIGH], p[NOD], p[GAPE]) = (0.85, 0.75, -2.5, -0.75, 0.0);
                a.wing = Spread { arm: 2.85, fore: 0.75, hand: 3.45, fan: 0.30 };
                (a.quick, a.pull) = (2.0, 2.0);
            } else if t < 1.95 {
                let shiver = tremble(time, 11.0);
                (p[LIFT], p[PITCH], p[LEAN]) = (0.42, 0.50 + 0.03 * noise1(time * 2.0), 0.05);
                (p[NECK], p[LOW], p[HIGH]) = (0.92, 0.18 + 0.10 * noise1(time * 1.3), -0.95 + 0.14 * noise1(time * 1.7 + 3.0));
                (p[NOD], p[GAPE]) = (0.52 + 0.025 * shiver, 1.02 + 0.05 * shiver);
                (p[TAIL], p[CURL], p[COIL]) = (0.55, -0.7, -1.5);
                (p[REAR], p[HEAT]) = (1.0, 0.85);
                a.wing = OPEN;
                a.apart = 0.80;
                a.wing.hand += 0.02 * shiver;
                a.wing.fan += 0.05 * noise1(time * 3.0);
                (a.quick, a.pull, a.tense) = (2.1, 2.2, 1.5);
            } else {
                p[HEAT] = 0.3;
                a.wing = HALF.mix(OPEN, 0.35);
                a.quick = 1.5;
            }
        }
        Deed::Fall => {
            // The front legs give way, then the rest; the neck comes last, with its whole weight.
            let k = smoothstep(0.30, 0.95, t);
            (p[LIFT], p[PITCH], p[LEAN]) = (lerp(-0.85, -1.62, k), lerp(-0.20, -0.02, k), 0.15);
            (p[NECK], p[LOW], p[HIGH]) = if t < 0.55 { (0.95, 0.5, -0.7) } else { (-0.12, -0.10, -0.15) };
            p[NOD] = if t < 0.55 { 0.45 } else { -0.06 };
            p[GAPE] = if t < 1.0 { 0.55 } else { 0.16 };
            p[LID] = 1.0 - smoothstep(0.8, 1.7, t);
            (p[TAIL], p[CURL], p[COIL]) = (0.25, 0.0, 0.05);
            let hang = Spread { arm: 2.95, fore: 0.30, hand: 3.42, fan: 0.95 };
            a.wing = if t < 0.45 { HALF.mix(OPEN, 0.7) } else { hang };
            (a.quick, a.pull) = (1.35, 1.0);
            a.limp = smoothstep(0.50, 0.70, t);
            a.tense = lerp(0.8, 0.16, a.limp);
        }
        Deed::Rest => {
            (p[LIFT], p[PITCH], p[LEAN]) = (-1.58 + 0.05 * w.breath, 0.02, 0.0);
            (p[NECK], p[LOW], p[HIGH], p[NOD]) = (1.05, -0.35, -2.75, -0.10);
            p[GAPE] = 0.0;
            (p[TAIL], p[CURL], p[COIL]) = (0.70, -0.75, 0.30 + 0.25 * noise1(time * 0.25));
            p[WRAP] = smoothstep(0.7, 1.6, t);
            p[LID] = 0.0;
            a.wing = Spread { arm: 2.95 - 0.04 * w.breath, fore: 0.42 + 0.05 * w.breath, hand: 3.18, fan: 0.55 };
            a.quick = 0.75;
            a.limp = 0.35;
        }
        Deed::Breathe { at } => {
            let k = w.flame;
            let force = tremble(time, 7.0) * 0.045 * k;
            let from = w.out(w.nape());
            let way = vec2((at.x - from.x) * w.goal, at.y - from.y);
            let down = way.y.atan2(way.x.max(0.6)).clamp(-1.25, 0.9);
            if t < 0.32 {
                // It draws breath.
                (p[NECK], p[LOW], p[HIGH], p[GAPE]) = (1.12, 0.95, -2.3, 0.25);
                p[LEAN] = -0.4;
            } else {
                (p[NECK], p[LOW], p[HIGH]) = (0.80 + 0.10 * k + force, 0.30 + 0.12 * k, -1.30 + 0.45 * down.clamp(-0.8, 0.3) + force * 2.0);
                p[GAPE] = 0.72 + 0.12 * k + force;
                p[LEAN] = 0.30 - 0.32 * k + force;
            }
            // The middle between both jaws points there.
            p[NOD] = down + 0.24 * p[GAPE] + force;
            p[LIFT] = if w.aloft { 0.0 } else { -0.22 };
            p[HEAT] = 1.0;
            if !w.aloft {
                a.wing = HALF.mix(OPEN, 0.62 + 0.06 * noise1(time * 1.4));
            }
            (a.quick, a.tense) = (2.2, 1.7);
        }
    }
    // The poses are those of a grown one.
    let k = w.b.high / LARGE.high;
    (a.p[LIFT], a.p[LEAN]) = (a.p[LIFT] * k, a.p[LEAN] * k);
    a
}

/// Strokes of the wings, and what the body does in the air.
fn fly(w: &Winged, a: &mut Aim, s: &Scene<'_>) {
    // Upright while it hovers, flat when it is fast.
    let (up, climb) = w.hover();
    let st = w.strokes(a, Spread { arm: 2.10, fore: 0.86, hand: 1.22, fan: 2.30 }, Spread { arm: 2.50, fore: 0.72, hand: 2.15, fan: 1.25 }, s);
    let p = &mut a.p;
    p[PITCH] = lerp(0.06, 0.44, up) + climb + 0.05 * st.press;
    p[NECK] = lerp(0.36, 0.52, up) + 0.06 * noise1(s.time * 0.5 + w.seed);
    p[LOW] = lerp(0.05, 0.48, up);
    p[HIGH] = lerp(-0.50, -1.50, up) + 0.15 * w.look.x;
    p[NOD] = lerp(-0.04, -0.26, up) + 0.12 * w.look.y;
    p[TAIL] = lerp(0.06, 0.30, up) - climb;
    p[CURL] = lerp(-0.05, -0.30, up);
    p[COIL] = -0.35 + 0.4 * noise1(s.time * 0.6 + w.seed);
    a.quick = 1.3;
}

impl Beast for Dragon {
    winged!();

    fn size(&self) -> [f32; 2] {
        [4.6 * self.w.size, 5.6 * self.w.size]
    }

    fn breath(&self) -> f32 {
        self.w.flame
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        if self.w.begin(s, rng) && self.w.deed == Deed::WindUp {
            self.claws = !self.w.aloft && rng.chance(0.45);
        }
        self.w.blaze(matches!(self.w.deed, Deed::Breathe { .. }) && self.w.since > 0.42, s.dt);
        let a = aim(&self.w, self.claws, s);
        self.w.follow(&a, s, rng);
    }
}

#[cfg(test)]
mod tests {
    use super::super::wings::trial::{self, Stage};
    use super::*;

    fn one(hues: &Hues, rng: &mut Rng) -> Dragon {
        Dragon::new(hues, rng, 1.0)
    }

    #[test]
    fn dragons_can_be_cut_in_every_scheme() {
        trial::paper("dragon", one);
    }

    #[test]
    fn a_dragon_can_do_everything_on_a_steep_road() {
        trial::everything("dragon", one);
    }

    #[test]
    fn paws_stand_still_while_they_carry() {
        trial::steps("dragon", [1.5, 3.0, 6.0], one, |d| &d.w);
    }

    #[test]
    fn a_dragon_comes_down_where_it_shall_and_stays_there() {
        trial::flights("dragon", one);
    }

    #[test]
    fn there_are_three_breeds() {
        let mut rng = Rng::new(0.5, 9);
        let seen: Vec<Breed> = (0..60).map(|_| Breed::any(&mut rng)).collect();
        for b in [Breed::Cinder, Breed::Rime, Breed::Mail] {
            assert!(seen.iter().filter(|s| **s == b).count() > 5, "{b:?} is too rare");
        }
    }

    #[test]
    fn fire_comes_from_open_jaws_that_aim_at_somebody() {
        let mut s = Stage::new(0.0, one);
        let at = vec2(7.0, s.land.y(7.0) + 1.0);
        s.does(Deed::Breathe { at }, 0.4, |d, _| assert!(d.breath() < 0.1, "it has drawn no breath"));
        s.run(2.0, |_, _| {});
        assert!(s.b.breath() > 0.9 && s.b.w.pose[GAPE].x > 0.6, "{} {}", s.b.breath(), s.b.w.pose[GAPE].x);
        let (mouth, nape) = (s.b.mouth(), s.b.w.out(s.b.w.nape()));
        let off = (at - mouth).angle() - (mouth - nape).angle();
        assert!(off.abs() < 0.25, "it looks {off} beside");
        s.does(Deed::Stand, 0.8, |_, _| {});
        assert!(s.b.breath() < 0.03, "it never stops");
    }

    #[test]
    fn jaws_and_claws_are_there_when_the_blow_lands() {
        trial::blows("dragon", one, |d| if d.claws { d.w.claw() } else { d.mouth() });
    }

    #[test]
    fn a_dragon_that_fell_lies_on_the_ground() {
        let mut s = Stage::new(0.0, one);
        s.does(Deed::Fall, 3.0, |_, _| {});
        let (mouth, at) = (s.b.mouth(), s.b.at());
        assert!((-0.3..1.2).contains(&(mouth.y - at.y)), "its head is {} m high", mouth.y - at.y);
    }
}
