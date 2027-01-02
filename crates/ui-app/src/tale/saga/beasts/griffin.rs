//! The griffin: an eagle in front, a lion behind. Somebody can ride it, so the place between its neck and
//! its wings is right in every moment, on the ground and in the air.

use std::f32::consts::PI;
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::wings::*;
use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rgb, Rng, lerp, mix_rgb, noise1, smoothstep};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::film::{Film, Tone};
use crate::tale::saga::paper::{Desk, Line, Model, Paint, Stuff, lay, poly, shade};
use crate::tale::saga::props::ink;
use crate::tale::saga::puppet::{Body, Cut, Scene};

const BUILD: Build = Build {
    high: 1.50,
    neck: (vec2(0.70, 0.18), 1.05, 6),
    tail: (vec2(-1.16, 0.16), 2.1, 9),
    head: 1.0,
    hinge: vec2(0.15, -0.075),
    eye: vec2(0.205, 0.075),
    mouth: 0.40,
    wing: vec2(0.20, 0.26),
    flank: vec2(-0.96, 0.12),
    wing_bones: [0.80, 1.12],
    fingers: [2.25, 2.55, 2.55, 2.25, 1.85],
    front: Some(vec2(0.62, -0.12)),
    hind: vec2(-0.86, 0.0),
    arm: [0.72, 0.68],
    leg: [0.70, 0.66, 0.46],
    foot: 0.13,
    feet: [0.70, -0.78, 0.92, -0.55],
    step: [0.52, 0.30],
    hang: [vec2(0.98, -0.66), vec2(-1.42, -0.78)],
    raised: [vec2(1.22, -0.30), vec2(1.36, -0.02)],
    how: Manner { quick: 1.45, turns: 2.4, start: 0.22, crouch: 0.24, jump: 3.8, agile: 18.0, beats: 1.35, hit: 0.10, long: [0.8, 0.7, 1.9] },
};

/// Where somebody sits: behind the neck, in front of the wings.
const SEAT: Vec2 = vec2(0.40, 0.44);

const STAND: Pose = [0.0, 0.05, 0.0, 0.98, 0.25, -0.72, -0.10, 0.02, 0.95, 0.15, -1.9, 0.0, 0.0, 0.0, 1.0, 0.0];
const OPEN: Spread = Spread { arm: 1.98, fore: 0.92, hand: 1.02, fan: 2.05 };
/// Low along the flanks, so that the legs of a rider stay free.
const SHUT: Spread = Spread { arm: 3.06, fore: 0.20, hand: 2.92, fan: 0.20 };

// ============================================================================
// Paper
// ============================================================================

struct Look {
    fur: Paint,
    mane: Paint,
    /// Feathers of the breast and the head, those of the wings, and their ends.
    pale: [Paint; 2],
    wing: [Paint; 3],
    tip: Paint,
    beak: Paint,
    claw: Paint,
    eye: Paint,
}

const BONE: Rgb = [0.90, 0.86, 0.77];

impl Look {
    fn new(hues: &Hues, rng: &mut Rng) -> Self {
        let of = |h: Hue| ink(hues, h).top;
        let dark = shade(of(Hue::Front), 0.10);
        let fur = mix_rgb(mix_rgb(of(Hue::Road), of(Hue::Trunk), 0.38), [0.62, 0.42, 0.22], 0.25);
        let pale = mix_rgb(of(Hue::Cap), BONE, 0.62);
        // White head and dark wings, or the other way round.
        let white = rng.chance(0.6);
        let (breast, wing) = if white { (pale, mix_rgb(dark, fur, 0.22)) } else { (mix_rgb(dark, fur, 0.35), mix_rgb(pale, fur, 0.30)) };
        let horn = mix_rgb(of(Hue::Fire), [0.80, 0.58, 0.22], 0.55);
        Look {
            fur: Paint::fade(shade(fur, 0.04), shade(fur, -0.20)).of(Stuff::Rough),
            mane: Paint::new(shade(fur, -0.42)),
            pale: [Paint::new(shade(breast, -0.02)), Paint::new(shade(breast, if white { -0.17 } else { 0.12 }))],
            wing: [Paint::new(wing), Paint::new(shade(wing, 0.10)), Paint::new(mix_rgb(shade(wing, 0.05), fur, 0.55))],
            tip: Paint::new(if white { shade(dark, -0.25) } else { shade(wing, -0.55) }),
            beak: Paint { shine: 0.35, ..Paint::fade(horn, shade(horn, -0.30)) },
            claw: Paint { shine: 0.4, ..Paint::new(shade(of(Hue::Front), -0.10)).edge(mix_rgb(shade(of(Hue::Front), 0.4), BONE, 0.4)) },
            eye: Paint::new(mix_rgb(of(Hue::Fire), [1.0, 0.85, 0.35], 0.5)).glow(1.0),
        }
    }
}

const BACK: [(f32, f32); 7] = [(-1.34, 0.08), (-1.10, 0.31), (-0.62, 0.33), (-0.10, 0.27), (0.34, 0.37), (0.76, 0.40), (1.02, 0.18)];
const UNDER: [(f32, f32); 7] = [(-1.34, -0.04), (-1.08, -0.30), (-0.66, -0.20), (-0.20, -0.32), (0.30, -0.50), (0.76, -0.52), (1.02, -0.16)];

fn trunk(l: &Look, rng: &mut Rng) -> Desk {
    let mut d = Desk::new(0.012);
    let (up, low) = (|x: f32| height(&BACK, x), |x: f32| height(&UNDER, x));
    // Shaggy hair under the belly and behind the legs.
    for i in 0..13 {
        let x = -1.18 + 0.155 * i as f32;
        let h = 0.20 * rng.range(0.7, 1.3);
        d.lay(&[vec2(x - 0.10, low(x) + 0.10), vec2(x + 0.10, low(x) + 0.10), vec2(x - 0.07, low(x) - h)], -0.022 - 0.004 * (i % 2) as f32, l.mane.shade(0.12 * (i % 2) as f32));
    }
    let mut line: Line = UNDER.iter().map(|p| vec2(p.0, p.1)).collect();
    line.extend(BACK.iter().rev().map(|p| vec2(p.0, p.1)));
    d.lay(&line, 0.0, l.fur);
    // Muscles and locks of fur.
    scales(&mut d, rng, -1.28, -0.02, 5, 4, &|x| [low(x) * 0.86, up(x) * 0.90], [l.fur.shade(0.06), l.fur.shade(-0.07)], 0.014);
    // Feathers, from the breast to the middle of the back.
    scales(&mut d, rng, -0.22, 1.00, 7, 5, &|x| [low(x) * 1.03, up(x) * 1.02], l.pale, 0.042);
    d
}

/// Half the width of the neck and of the tail.
fn neck_half(x: f32) -> f32 {
    let t = (x / BUILD.neck.1).clamp(0.0, 1.0);
    lerp(0.36, 0.19, t.powf(0.8)) * lerp(0.75, 1.0, smoothstep(0.0, 0.2, t))
}

fn neck(l: &Look, rng: &mut Rng) -> Strip {
    let mut d = Desk::new(0.010);
    let long = BUILD.neck.1;
    // Hackles: long feathers that stand off behind, shorter ones at the throat.
    for i in 0..11 {
        let x = 0.05 + (long - 0.02) * i as f32 / 10.0;
        let h = lerp(0.30, 0.20, i as f32 / 10.0) * rng.range(0.8, 1.25);
        let y = neck_half(x);
        d.lay(&[vec2(x + 0.08, y - 0.10), vec2(x - 0.10, y - 0.08), vec2(x - 0.20 - h * 0.55, y + h * 0.55), vec2(x - 0.05, y + h * 0.22)], -0.030 + 0.003 * i as f32, l.pale[i % 2].shade(-0.05));
        if i % 2 == 0 {
            d.lay(&[vec2(x + 0.08, 0.07 - y), vec2(x - 0.10, 0.06 - y), vec2(x - 0.24, -y - h * 0.30)], -0.026, l.pale[1].shade(-0.12));
        }
    }
    band(&mut d, 0.0, long, 12, &|x| [-neck_half(x), neck_half(x)], 0.0, l.pale[1].shade(-0.10));
    scales(&mut d, rng, 0.02, long + 0.04, 8, 4, &|x| [-neck_half(x) * 0.98, neck_half(x) * 0.98], l.pale, 0.014);
    Strip::new(d, long)
}

fn tail(l: &Look) -> Strip {
    let mut d = Desk::new(0.010);
    let long = BUILD.tail.1;
    let half = |x: f32| lerp(0.095, 0.045, x / long);
    band(&mut d, 0.0, long, 18, &|x| [-half(x), half(x)], 0.0, l.fur);
    band(&mut d, 0.0, long, 18, &|x| [-half(x) * 0.9, 0.0], 0.010, l.fur.shade(0.14));
    Strip::new(d, long)
}

/// The tuft at the end of the tail; it points to the right.
fn tuft(l: &Look, rng: &mut Rng) -> Desk {
    let mut d = Desk::new(0.010);
    for (i, a) in [-0.52, 0.50, -0.30, 0.28, -0.10, 0.08].into_iter().enumerate() {
        let long = [0.40, 0.42, 0.52, 0.54, 0.62, 0.66][i] * rng.range(0.9, 1.1);
        d.on(lay(-0.06, 0.0).turn(a).z(0.010 * i as f32), |d| {
            d.lay(&poly(&[(0.0, -0.045), (long * 0.45, -0.075), (long, 0.02), (long * 0.5, 0.065), (0.0, 0.045)]), 0.0, l.mane.shade(0.10 * (i % 3) as f32).tilt(0.0, 0.3));
        });
    }
    d
}

struct Skull {
    head: Desk,
    behind: Desk,
    jaw: Desk,
    eye: Desk,
}

/// The head looks to the right; zero is where the neck ends.
fn skull(l: &Look, rng: &mut Rng) -> Skull {
    let (mut head, mut behind, mut jaw, mut eye) = (Desk::new(0.008), Desk::new(0.008), Desk::new(0.008), Desk::new(0.004));
    let flesh = Paint::new([0.36, 0.06, 0.05]);
    head.lay(&poly(&[(0.10, -0.02), (0.44, -0.02), (0.56, -0.06), (0.40, -0.10), (0.16, -0.14)]), -0.020, flesh);
    // Tufts like horns, and feathers that sweep back from the face.
    let horn = |d: &mut Desk, z: f32, l: &Look, k: f32| {
        d.lay(&poly(&[(0.10, 0.20), (-0.02, 0.35 * k), (-0.30, 0.56 * k), (-0.20, 0.36 * k), (-0.10, 0.17)]), z, l.tip.shade(0.10).tilt(-0.2, 0.3));
        d.lay(&poly(&[(0.06, 0.20), (-0.04, 0.32 * k), (-0.25, 0.51 * k), (-0.12, 0.28 * k)]), z + 0.008, l.wing[1].shade(0.12).tilt(0.0, 0.5));
    };
    horn(&mut behind, 0.0, l, 0.92);
    for (i, (a, long)) in [(2.55, 0.42), (2.90, 0.50), (3.25, 0.50), (3.62, 0.42)].into_iter().enumerate() {
        let (w, at) = (Vec2::angled(a) * long * rng.range(0.92, 1.08), vec2(0.02, 0.03));
        let s = vec2(-w.y, w.x) * 0.22;
        head.lay(&[at - s * 0.7, at + w * 0.6 - s, at + w, at + w * 0.6 + s, at + s * 0.7], -0.012 + 0.005 * i as f32, l.pale[i % 2].shade(-0.06));
    }
    head.lay(&poly(&[(-0.20, -0.10), (-0.05, -0.20), (0.16, -0.17), (0.31, -0.09), (0.35, 0.06), (0.27, 0.17), (0.10, 0.245), (-0.08, 0.22), (-0.20, 0.10)]), 0.012, l.pale[0]);
    head.lay(&poly(&[(0.28, -0.05), (0.17, -0.155), (-0.04, -0.235), (-0.27, -0.20), (-0.13, -0.13), (-0.33, -0.07), (-0.14, -0.02), (-0.30, 0.07), (-0.02, 0.07), (0.16, 0.02)]), 0.024, l.pale[1].tilt(-0.2, -0.2));
    head.lay(&poly(&[(0.30, -0.03), (0.18, -0.12), (0.02, -0.16), (-0.12, -0.14), (0.0, -0.07), (-0.08, 0.0), (0.10, 0.02)]), 0.034, l.pale[0].shade(0.08).tilt(-0.2, -0.1));
    // The beak: a hook of two folded halves.
    head.lay(&poly(&[(0.22, 0.10), (0.37, 0.125), (0.52, 0.075), (0.62, -0.03), (0.645, -0.21), (0.565, -0.115), (0.45, -0.065), (0.24, -0.065)]), 0.026, l.beak.shade(-0.16).tilt(0.0, -0.3));
    head.lay(&poly(&[(0.22, 0.04), (0.40, 0.055), (0.53, 0.00), (0.605, -0.09), (0.64, -0.20), (0.615, -0.03), (0.52, 0.07), (0.37, 0.12), (0.22, 0.10)]), 0.036, l.beak.shade(0.10).tilt(0.0, 0.5));
    head.lay(&poly(&[(0.33, 0.045), (0.405, 0.03), (0.35, 0.02)]), 0.044, l.claw);
    // The hollow of the eye, under a brow that makes it look down on everybody.
    head.lay(&poly(&[(0.08, 0.10), (0.20, 0.13), (0.33, 0.085), (0.30, 0.035), (0.16, 0.025)]), 0.042, l.tip.shade(-0.3));
    head.lay(&poly(&[(-0.02, 0.17), (0.18, 0.145), (0.38, 0.065), (0.40, 0.105), (0.26, 0.20), (0.08, 0.255), (-0.10, 0.23)]), 0.054, l.pale[0].shade(-0.05).tilt(-0.1, 0.5));
    horn(&mut head, 0.060, l, 1.0);
    jaw.lay(&poly(&[(-0.06, 0.03), (0.18, 0.015), (0.37, 0.00), (0.43, -0.05), (0.33, -0.105), (0.10, -0.115), (-0.08, -0.07)]), 0.0, l.beak.shade(-0.22).tilt(0.0, -0.3));
    jaw.lay(&poly(&[(0.02, 0.005), (0.36, -0.005), (0.41, -0.045), (0.20, -0.045)]), 0.010, l.beak.shade(-0.02).tilt(0.0, 0.3));
    for (x, h) in [(-0.06, 0.16), (0.02, 0.20), (0.10, 0.14)] {
        jaw.lay(&poly(&[(x - 0.05, -0.05), (x + 0.07, -0.07), (x - 0.09, -0.08 - h)]), -0.010, l.pale[1].shade(-0.1));
    }
    eye.lay(&poly(&[(-0.085, 0.010), (-0.015, -0.024), (0.080, -0.020), (0.010, 0.010)]), 0.0, l.eye);
    Skull { head, behind, jaw, eye }
}

/// A part of a leg along x: its outline and rows of fur or feathers that point to its end.
fn shank(rng: &mut Rng, front: &[(f32, f32)], back: &[(f32, f32)], rows: usize, teeth: usize, under: Paint, over: [Paint; 2]) -> Desk {
    let mut d = Desk::new(0.009);
    let mut line: Line = back.iter().map(|p| vec2(p.0, p.1)).collect();
    line.extend(front.iter().rev().map(|p| vec2(p.0, p.1)));
    d.lay(&line, 0.0, under);
    let (a, b) = (front[0].0, front[front.len() - 1].0);
    scales(&mut d, rng, b, a, rows, teeth, &|x| [height(back, x) * 0.92, height(front, x) * 0.92], over, 0.012);
    d
}

/// Toes with long claws: those of an eagle are thin and far apart, those of a lion short and thick.
fn talons(l: &Look, eagle: bool) -> Desk {
    let mut d = Desk::new(0.008);
    let (skin, wide, long) = if eagle { (l.beak, 0.085, 0.30) } else { (l.fur, 0.15, 0.17) };
    d.lay(&spike(&poly(&[(-0.02, 0.0), (-0.14, -0.01), (-0.26, -0.13)]), 0.09), -0.014, l.claw);
    d.lay(&poly(&[(-0.10, -0.06), (-0.08, 0.06), (0.06, 0.09), (0.13, 0.02), (0.10, -0.10), (-0.05, -0.12)]), 0.0, skin.shade(-0.18));
    for i in 0..3 {
        let (x, z) = (0.10 - 0.075 * i as f32, 0.010 + 0.016 * i as f32);
        let p = skin.shade(-0.10 + 0.08 * i as f32);
        let end = x + long;
        d.lay(&spike(&poly(&[(end - 0.06, -0.02), (end + 0.08, 0.0), (end + 0.17, -0.13)]), 0.085), z - 0.004, l.claw.shade(0.06 * i as f32));
        d.lay(&poly(&[(x - 0.10, 0.04), (x + long * 0.40, 0.05 + wide * 0.55), (end - 0.02, 0.035), (end + 0.02, -0.045), (end - 0.08, -0.04), (x + long * 0.35, 0.05 - wide * 0.55), (x - 0.10, -0.06)]), z, p.tilt(0.0, 0.3));
    }
    d
}

fn legs(l: &Look, rng: &mut Rng) -> [Vec<Arc<Model>>; 2] {
    let mut upper = shank(rng, &[(-0.24, 0.10), (-0.10, 0.25), (0.20, 0.24), (0.55, 0.17), (0.80, 0.13)], &[(-0.24, -0.10), (-0.08, -0.27), (0.22, -0.27), (0.56, -0.20), (0.80, -0.14)], 5, 4, l.pale[1].shade(-0.12), l.pale);
    // Feathers hang over the knee, below it there is horn.
    let scute = [l.beak.shade(-0.10), l.beak.shade(-0.24)];
    let lower = shank(rng, &[(-0.02, 0.05), (0.14, 0.095), (0.50, 0.070), (0.70, 0.075)], &[(-0.02, -0.05), (0.14, -0.090), (0.50, -0.070), (0.70, -0.075)], 6, 1, l.beak.shade(-0.4), scute);
    for (i, (y, h)) in [(-0.13, 0.20), (-0.06, 0.32), (0.02, 0.36), (0.09, 0.26)].into_iter().enumerate() {
        upper.lay(&[vec2(0.58, y - 0.055), vec2(0.58, y + 0.055), vec2(0.72 + h * 0.4, y + 0.05), vec2(0.76 + h, y - 0.02), vec2(0.70 + h * 0.4, y - 0.05)], 0.044 + 0.004 * i as f32, l.pale[i % 2].shade(-0.04).tilt(0.0, 0.2));
    }
    let fur = [l.fur.shade(0.05), l.fur.shade(-0.07)];
    let thigh = shank(rng, &[(-0.32, 0.12), (-0.18, 0.40), (0.14, 0.46), (0.46, 0.33), (0.76, 0.16)], &[(-0.32, -0.16), (-0.12, -0.36), (0.20, -0.36), (0.52, -0.25), (0.76, -0.12)], 5, 4, l.fur.shade(-0.18), fur);
    let mut shin = shank(rng, &[(-0.12, 0.13), (0.08, 0.19), (0.36, 0.14), (0.68, 0.10)], &[(-0.12, -0.14), (0.10, -0.20), (0.38, -0.15), (0.68, -0.10)], 5, 3, l.fur.shade(-0.18), fur);
    for (x, h) in [(0.10, 0.15), (0.24, 0.17), (0.38, 0.13)] {
        shin.lay(&poly(&[(x - 0.05, -0.10), (x + 0.10, -0.08), (x + 0.16, -0.12 - h)]), -0.008, l.mane.shade(0.1));
    }
    let meta = shank(rng, &[(-0.09, 0.08), (0.20, 0.10), (0.48, 0.10)], &[(-0.09, -0.11), (0.20, -0.09), (0.48, -0.09)], 3, 2, l.fur.shade(-0.2), fur);
    [vec![upper.done(), lower.done(), talons(l, true).done()], vec![thigh.done(), shin.done(), meta.done(), talons(l, false).done()]]
}

/// All feathers of a wing from back to front, with their depth. The long ones carry, the short ones cover their roots.
fn plumage(l: &Look, rng: &mut Rng) -> Vec<(Quill, f32, Arc<Model>)> {
    let long: Vec<Arc<Model>> = (0..5).map(|i| feather(rng, 2.4, 0.34, 1 + i % 3, l.wing[0].shade(0.05 * (i % 3) as f32), l.tip)).collect();
    let broad: Vec<Arc<Model>> = (0..3).map(|i| feather(rng, 1.7, 0.38, i, l.wing[0].shade(0.06 * i as f32 - 0.03), l.tip.shade(0.08))).collect();
    let cover: Vec<Arc<Model>> = (0..3).map(|i| feather(rng, 1.1, 0.34, 0, l.wing[1].shade(0.07 * i as f32 - 0.05), l.wing[0].shade(-0.15))).collect();
    let small: Vec<Arc<Model>> = (0..3).map(|i| feather(rng, 0.7, 0.30, 0, l.wing[2].shade(0.08 * i as f32 - 0.05), l.wing[1].shade(-0.05))).collect();
    let mut out = Vec::new();
    for i in 0..9 {
        out.push((Quill { place: i as f32 / 8.0, long: rng.range(0.95, 1.03) }, 0.0045 * i as f32, Arc::clone(&long[i % 5])));
    }
    for i in 0..7 {
        out.push((Quill { place: 1.10 + 0.13 * i as f32, long: rng.range(0.90, 1.0) }, 0.0045 * (9 + i) as f32, Arc::clone(&broad[i % 3])));
    }
    for i in 0..10 {
        out.push((Quill { place: 0.10 + 0.20 * i as f32, long: rng.range(0.50, 0.56) }, 0.078 + 0.004 * i as f32, Arc::clone(&cover[i % 3])));
    }
    for i in 0..8 {
        out.push((Quill { place: 0.45 + 0.21 * i as f32, long: rng.range(0.28, 0.33) }, 0.122 + 0.003 * i as f32, Arc::clone(&small[i % 3])));
    }
    out
}

/// Arm and forearm of a wing: small feathers that grow to the tip.
fn bones(l: &Look, rng: &mut Rng) -> [Arc<Model>; 2] {
    BUILD.wing_bones.map(|long| {
        let mut d = Desk::new(0.009);
        d.lay(&poly(&[(-0.14, -0.05), (-0.04, -0.15), (long * 0.6, -0.14), (long + 0.06, -0.06), (long + 0.10, 0.02), (long, 0.09), (0.0, 0.10), (-0.12, 0.06)]), 0.0, l.wing[2].shade(-0.15));
        scales(&mut d, rng, long + 0.04, -0.06, 6, 2, &|_| [-0.13, 0.085], [l.wing[2].shade(0.10), l.wing[2].shade(-0.02)], 0.010);
        Arc::new(unit(d, long))
    })
}

fn kit(hues: &Hues, rng: &mut Rng) -> Kit {
    let l = Look::new(hues, rng);
    let mut b = Body::default();
    b.sheet(TRUNK, 0.0, trunk(&l, rng));
    let s = skull(&l, rng);
    b.sheet(HEAD, 0.080, s.head);
    b.sheet(HEAD, 0.0, s.behind);
    b.sheet(JAW, 0.066, s.jaw);
    b.sheet(TIP, -0.02, tuft(&l, rng));
    for (kind, parts) in legs(&l, rng).into_iter().enumerate() {
        let near: [f32; 4] = if kind == 0 { [0.095, 0.075, 0.085, 0.0] } else { [0.085, 0.070, 0.060, 0.065] };
        for (i, m) in parts.into_iter().enumerate() {
            b.far(LEGS[2 + kind] + i, near[i] - 0.24, Arc::clone(&m));
            b.add(LEGS[kind] + i, near[i], m);
        }
    }
    let feathers = plumage(&l, rng);
    let cover = Cover::Feathers(feathers.iter().map(|f| f.0).collect());
    let far = WINGS + cover.parts();
    for (i, (_, z, m)) in feathers.into_iter().enumerate() {
        b.far(far + 2 + i, -0.338 + z, Arc::clone(&m));
        b.add(WINGS + 2 + i, 0.150 + z, m);
    }
    for (i, m) in bones(&l, rng).into_iter().enumerate() {
        b.far(far + i, -0.178, Arc::clone(&m));
        b.add(WINGS + i, 0.310, m);
    }
    let mut eyes = Body::default();
    eyes.sheet(EYE, 0.142, s.eye);
    Kit { body: b, eyes, neck: neck(&l, rng), tail: tail(&l), cover, fire: hues[Hue::Fire] }
}

// ============================================================================
// Movement
// ============================================================================

pub struct Griffin {
    w: Winged,
    /// Sometimes it shakes its feathers: seconds until then.
    shake: f32,
}

impl Griffin {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        Self { w: Winged::new(BUILD, kit(hues, rng), STAND, SHUT, size, rng), shake: rng.range(2.0, 6.0) }
    }

    fn aim(&self, s: &Scene<'_>) -> Aim {
        let w = &self.w;
        let (t, time) = (w.since, s.time + w.seed);
        let mut a = w.calm(STAND, SHUT, 0.6, s);
        // It looks around like a bird: quickly, and then not at all.
        a.p[HIGH] += 0.22 * w.look.x;
        a.p[NOD] += 0.16 * w.look.y;
        a.apart = 0.16;
        if w.aloft {
            fly(w, &mut a, s);
        }
        let p = &mut a.p;
        match w.deed {
            Deed::Stand | Deed::Fly { .. } if w.aloft => {}
            Deed::Stand => {
                // For a moment all feathers stand off.
                let k = (1.0 - self.shake / 0.7).clamp(0.0, 1.0);
                if k > 0.0 {
                    let shiver = tremble(time, 5.0) * (PI * k).sin();
                    a.wing = SHUT.mix(OPEN, 0.10 * (PI * k).sin());
                    a.wing.hand += 0.16 * shiver;
                    p[HIGH] += 0.30 * shiver;
                    a.pull = 2.0;
                }
            }
            Deed::Fly { .. } => {
                (p[LIFT], p[PITCH], p[NECK], p[NOD]) = (-0.36, 0.14, 0.85, 0.05);
                a.wing = OPEN;
                (a.quick, a.pull) = (1.8, 2.4);
            }
            Deed::Go { .. } => {
                let k = smoothstep(1.0, 7.0, w.ahead().abs());
                // When it runs, front and hind legs carry it in turn.
                let rock = w.feet.lifted(0) + w.feet.lifted(2) - w.feet.lifted(1) - w.feet.lifted(3);
                p[PITCH] += 0.11 * k * rock;
                p[NECK] -= 0.30 * k + 0.05 * rock;
                p[HIGH] += 0.25 * k;
                p[LIFT] -= 0.05 + 0.08 * k;
                p[TAIL] -= 0.65 * k;
                p[COIL] += 0.9 * k;
                a.wing = SHUT.mix(OPEN, 0.16 * k + 0.03 * k * rock);
            }
            // It has no breath of fire.
            Deed::WindUp | Deed::Breathe { .. } => {
                let k = smoothstep(0.0, 0.7, t);
                let shiver = tremble(time, 3.0) * 0.03 * k;
                (p[LIFT], p[PITCH], p[LEAN]) = (0.10, 0.62 + shiver, -0.10 - 0.10 * k);
                (p[NECK], p[LOW], p[HIGH]) = (0.55, 0.45, -1.55 + shiver);
                (p[NOD], p[GAPE]) = (-0.38 + shiver, 0.36);
                (p[REAR], p[CLAW]) = (1.0, 1.0);
                (p[TAIL], p[COIL]) = (0.55, -1.2 + 0.6 * noise1(time * 1.6));
                a.wing = SHUT.mix(OPEN, 0.80);
                a.wing.arm += shiver;
                a.apart = 0.42;
                a.paw.0 += vec2(0.03, 0.03) * tremble(s.time, 2.0);
                (a.quick, a.pull, a.tense) = (1.4, 1.6, 1.3);
            }
            Deed::Blow => {
                (p[LIFT], p[PITCH], p[LEAN]) = (-0.26, -0.14, 0.78);
                (p[NECK], p[LOW], p[HIGH], p[NOD]) = (0.62, -0.30, -0.75, -0.62);
                p[GAPE] = if t < 0.09 { 0.75 } else { 0.0 };
                p[CLAW] = if t < 0.34 { 1.0 } else { 0.0 };
                a.paw = if t < 0.065 { (vec2(2.25, 1.05), 9.0) } else { (vec2(2.10, 0.13), 8.0) };
                a.wing = SHUT.mix(OPEN, 0.62);
                (a.quick, a.pull, a.tense) = (5.0, 3.0, 2.6);
                if t > 0.28 {
                    let k = smoothstep(0.28, 0.75, t);
                    for (i, v) in p.iter_mut().enumerate() {
                        *v = lerp(*v, STAND[i], k);
                    }
                    (a.quick, a.tense) = (lerp(1.7, 1.0, k), lerp(1.8, 1.0, k));
                }
            }
            Deed::Hurt => {
                let k = 1.0 - smoothstep(0.10, 0.62, t);
                p[NECK] += (0.30 + 0.25 * w.luck) * k;
                p[HIGH] += (0.7 - 1.1 * w.luck) * k;
                p[NOD] += (0.8 - 0.4 * w.luck) * k;
                (p[GAPE], p[LID]) = (0.55 * k, 1.0 - 0.8 * k);
                p[LEAN] -= 0.36 * k;
                p[PITCH] += 0.18 * k;
                a.wing = SHUT.mix(OPEN, 0.55 * k);
                (a.quick, a.pull, a.tense) = (1.0 + 2.6 * k, 1.0 + 1.8 * k, 0.8);
            }
            Deed::Roar => {
                if t < 0.30 {
                    (p[LIFT], p[PITCH], p[NECK], p[HIGH], p[NOD]) = (-0.30, -0.06, 1.05, -1.7, -0.55);
                    a.wing = SHUT;
                    (a.quick, a.pull) = (1.8, 2.0);
                } else if t < 1.45 {
                    // Breast out, wings up: nobody touches the one behind it.
                    let shiver = tremble(time, 11.0);
                    (p[LIFT], p[PITCH], p[LEAN]) = (0.06, 0.24, 0.12);
                    (p[NECK], p[LOW], p[HIGH]) = (0.72, 0.05, -0.42 + 0.12 * noise1(time * 1.9));
                    (p[NOD], p[GAPE]) = (0.30 + 0.03 * shiver, 0.74 + 0.05 * shiver);
                    a.wing = OPEN;
                    a.wing.hand += 0.02 * shiver;
                    a.apart = 0.62;
                    (a.quick, a.pull, a.tense) = (2.0, 2.0, 1.6);
                }
            }
            Deed::Fall => {
                let k = smoothstep(0.24, 0.75, t);
                (p[LIFT], p[PITCH], p[LEAN]) = (lerp(-0.55, -1.04, k), lerp(-0.26, -0.03, k), 0.10);
                (p[NECK], p[LOW], p[HIGH]) = if t < 0.45 { (0.95, 0.3, -0.5) } else { (-0.15, -0.10, 0.0) };
                (p[NOD], p[GAPE]) = if t < 0.45 { (0.40, 0.5) } else { (-0.10, 0.12) };
                p[LID] = 1.0 - smoothstep(0.7, 1.4, t);
                (p[TAIL], p[CURL], p[COIL]) = (0.25, 0.0, 0.1);
                a.wing = if t < 0.36 { SHUT.mix(OPEN, 0.7) } else { Spread { arm: 3.05, fore: 0.22, hand: 3.42, fan: 0.85 } };
                a.quick = 1.3;
                a.limp = smoothstep(0.42, 0.62, t);
                a.tense = lerp(0.8, 0.2, a.limp);
            }
            Deed::Rest => {
                // It sits like those on old gates, with the tail around its feet.
                (p[LIFT], p[PITCH], p[LEAN]) = (-0.40 + 0.02 * w.breath, 0.62, 0.0);
                (p[NECK], p[LOW], p[HIGH]) = (0.52, 0.10, -0.95 + 0.30 * w.look.x);
                (p[NOD], p[LID]) = (-0.16 + 0.25 * w.look.y, 0.45);
                (p[TAIL], p[CURL], p[COIL]) = (0.20, -0.75, 0.15 + 0.3 * noise1(time * 0.4));
                p[WRAP] = smoothstep(0.4, 1.0, t);
                a.wing = SHUT;
                a.quick = 0.9;
            }
        }
        a
    }
}

/// In the air: legs tucked in, the back as level as a rider needs it.
fn fly(w: &Winged, a: &mut Aim, s: &Scene<'_>) {
    let (up, climb) = w.hover();
    let st = w.strokes(a, Spread { arm: 2.05, fore: 0.80, hand: 1.06, fan: 2.05 }, Spread { arm: 2.55, fore: 0.62, hand: 2.05, fan: 1.05 }, s);
    let p = &mut a.p;
    p[PITCH] = lerp(0.05, 0.28, up) + climb + 0.04 * st.press;
    (p[NECK], p[LOW]) = (lerp(0.28, 0.66, up), lerp(0.05, 0.25, up));
    p[HIGH] = lerp(-0.34, -0.95, up) + 0.25 * w.look.x;
    p[NOD] = lerp(-0.06, -0.20, up) + 0.2 * w.look.y;
    (p[TAIL], p[CURL]) = (lerp(0.10, 0.45, up) - climb, 0.1);
    p[COIL] = -0.7 + 0.5 * noise1(s.time * 0.8 + w.seed);
    a.quick = 1.3;
}

impl Beast for Griffin {
    winged!();

    fn size(&self) -> [f32; 2] {
        [1.7 * self.w.size, 2.7 * self.w.size]
    }

    fn saddle(&self) -> Option<(Vec2, f32)> {
        let (_, tilt) = self.w.trunk();
        Some((self.w.out(self.w.on(SEAT)), tilt * self.w.side.x.clamp(-1.0, 1.0)))
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        self.w.begin(s, rng);
        self.shake -= s.dt;
        if self.shake <= 0.0 {
            self.shake = rng.range(4.0, 11.0);
        }
        let a = self.aim(s);
        self.w.follow(&a, s, rng);
    }
}

#[cfg(test)]
mod tests {
    use super::super::wings::trial::{self, Stage};
    use super::*;

    fn one(hues: &Hues, rng: &mut Rng) -> Griffin {
        Griffin::new(hues, rng, 1.0)
    }

    #[test]
    fn griffins_can_be_cut_in_every_scheme() {
        trial::paper("griffin", one);
    }

    #[test]
    fn a_griffin_can_do_everything_on_a_steep_road() {
        trial::everything("griffin", one);
    }

    #[test]
    fn claws_and_paws_stand_still_while_they_carry() {
        trial::steps("griffin", [1.5, 4.0, 8.0], one, |g| &g.w);
    }

    #[test]
    fn its_claw_is_there_when_the_blow_lands() {
        trial::blows("griffin", one, |g| g.w.claw());
    }

    #[test]
    fn a_griffin_comes_down_where_it_shall_and_stays_there() {
        trial::flights("griffin", one);
    }

    #[test]
    fn whoever_rides_a_griffin_never_loses_the_saddle() {
        let mut s = Stage::new(0.2, one);
        let up = vec2(16.0, s.land.y(16.0) + 5.0);
        let mut last: Option<(Vec2, f32)> = None;
        for (deed, long) in [(Deed::Stand, 1.0), (Deed::Go { to: 8.0, pace: 7.0 }, 1.6), (Deed::Fly { to: up, pace: 8.0 }, 3.0), (Deed::Stand, 1.0), (Deed::Go { to: 24.0, pace: 5.0 }, 4.0), (Deed::Roar, 2.2)] {
            s.does(deed, long, |g, _| {
                let Some((seat, tilt)) = g.saddle() else { panic!("no saddle during {deed:?}") };
                let high = seat.y - g.at().y;
                assert!((1.1..2.7).contains(&high) && tilt.abs() < 0.9, "{high} m high and tilted by {tilt} during {deed:?}");
                if let Some((old, turned)) = last {
                    assert!((seat - old).length() < 0.24 && (tilt - turned).abs() < 0.08, "it bucks during {deed:?}: {:?}, {}", seat - old, tilt - turned);
                }
                last = Some((seat, tilt));
            });
        }
    }
}
