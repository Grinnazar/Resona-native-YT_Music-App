//! The harpy: a bird of prey as large as a man, with a mask of bone and feathers like knives. It circles,
//! folds its wings and drops on whoever climbs, claws first, and flutters away.

use std::f32::consts::PI;
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::wings::*;
use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rgb, Rng, lerp, mix_rgb, smoothstep};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::film::{Film, Tone};
use crate::tale::saga::paper::{Desk, Line, Model, Paint, poly, shade};
use crate::tale::saga::props::ink;
use crate::tale::saga::puppet::{Body, Cut, Scene};

const BUILD: Build = Build {
    high: 1.16,
    neck: (vec2(0.40, 0.06), 0.46, 4),
    tail: (vec2(-0.46, 0.00), 0.34, 4),
    head: 1.0,
    hinge: vec2(0.10, -0.09),
    eye: vec2(0.20, 0.06),
    mouth: 0.52,
    wing: vec2(0.24, 0.10),
    flank: vec2(-0.36, -0.02),
    wing_bones: [0.64, 0.92],
    fingers: [1.70, 2.00, 2.05, 1.75, 1.40],
    front: None,
    hind: vec2(-0.06, -0.14),
    arm: [0.5, 0.5],
    leg: [0.46, 0.46, 0.34],
    foot: 0.13,
    feet: [0.0, 0.10, 0.0, -0.10],
    step: [0.30, 0.20],
    hang: [Vec2::ZERO, vec2(-0.52, -0.50)],
    raised: [vec2(0.42, -0.86), vec2(0.60, -0.72)],
    how: Manner { quick: 1.9, turns: 3.2, start: 0.12, crouch: 0.14, jump: 3.6, agile: 26.0, beats: 1.9, hit: 0.10, long: [0.7, 0.6, 1.5] },
};

/// Hunched, with its head between its shoulders.
const STAND: Pose = [0.0, 0.92, 0.0, -0.05, 0.55, -1.25, -0.20, 0.04, 0.42, -0.10, -0.30, 0.0, 0.0, 0.0, 1.0, 0.0];
const OPEN: Spread = Spread { arm: 1.90, fore: 0.86, hand: 1.00, fan: 2.10 };
const SHUT: Spread = Spread { arm: 2.95, fore: -0.35, hand: 3.10, fan: 0.34 };
/// Falling out of the sky.
const DIVE: Spread = Spread { arm: 2.65, fore: 0.35, hand: 2.92, fan: 0.30 };

// ============================================================================
// Paper
// ============================================================================

struct Look {
    down: [Paint; 2],
    breast: [Paint; 2],
    wing: [Paint; 3],
    tip: Paint,
    bone: Paint,
    claw: Paint,
    skin: Paint,
    eye: Paint,
}

const BONE: Rgb = [0.91, 0.87, 0.78];

impl Look {
    fn new(hues: &Hues, rng: &mut Rng) -> Self {
        let of = |h: Hue| ink(hues, h).top;
        let front = of(Hue::Front);
        let blood = mix_rgb(of(Hue::Leaf0), [0.55, 0.08, 0.07], 0.55);
        let rim = mix_rgb(shade(front, 0.45), blood, 0.35);
        // Black, with blood or with ash on its wings.
        let coat = shade(front, 0.08);
        let second = if rng.chance(0.6) { mix_rgb(shade(front, 0.16), blood, 0.75) } else { mix_rgb(of(Hue::Stone), BONE, 0.45) };
        let card = |c: Rgb| Paint::new(c).edge(rim);
        Look {
            down: [card(shade(coat, 0.02)), card(shade(coat, 0.12))],
            breast: [card(shade(second, 0.10)), card(shade(second, -0.08))],
            wing: [card(shade(coat, -0.04)), card(second), card(shade(coat, 0.14))],
            tip: card(shade(front, -0.35)),
            bone: Paint::new(BONE).edge([1.0; 3]),
            claw: Paint { shine: 0.45, ..Paint::new(shade(front, -0.10)).edge(mix_rgb(shade(front, 0.5), BONE, 0.5)) },
            skin: Paint::new(mix_rgb(of(Hue::Stone), of(Hue::Fire), 0.25)),
            eye: Paint::new(mix_rgb(of(Hue::Fire), [1.0, 0.35, 0.10], 0.35)).glow(1.0),
        }
    }
}

const BACK: [(f32, f32); 6] = [(-0.56, 0.05), (-0.36, 0.19), (-0.05, 0.25), (0.26, 0.27), (0.46, 0.20), (0.60, 0.02)];
const UNDER: [(f32, f32); 6] = [(-0.56, -0.05), (-0.34, -0.16), (-0.02, -0.26), (0.26, -0.31), (0.46, -0.24), (0.60, -0.02)];

/// A feather like a knife: `at` its root, `way` where its tip is.
fn knife(d: &mut Desk, at: Vec2, way: Vec2, wide: f32, z: f32, paint: Paint) {
    let s = vec2(-way.y, way.x).normalized() * wide;
    d.lay(&[at - s * 0.7, at + way * 0.55 - s, at + way, at + way * 0.25], z, paint.tilt(0.0, -0.35));
    d.lay(&[at + way * 0.25, at + way, at + way * 0.62 + s, at + s * 0.7], z + 0.001, paint.shade(-0.14).tilt(0.0, 0.35));
}

fn trunk(l: &Look, rng: &mut Rng) -> Desk {
    let mut d = Desk::new(0.009);
    let (up, low) = (|x: f32| height(&BACK, x), |x: f32| height(&UNDER, x));
    // Ragged below, as if it had been in many fights.
    for i in 0..9 {
        let x = 0.42 - 0.105 * i as f32;
        knife(&mut d, vec2(x, low(x) * 0.7), vec2(-0.24, -0.20) * rng.range(0.75, 1.25), 0.050, -0.022 + 0.002 * (i % 3) as f32, l.breast[i % 2].shade(-0.15));
        knife(&mut d, vec2(x, up(x) * 0.7), vec2(-0.30, 0.10) * rng.range(0.75, 1.2), 0.045, -0.024 + 0.002 * (i % 3) as f32, l.down[i % 2].shade(-0.10));
    }
    let mut line: Line = UNDER.iter().map(|p| vec2(p.0, p.1)).collect();
    line.extend(BACK.iter().rev().map(|p| vec2(p.0, p.1)));
    d.lay(&line, 0.0, l.down[0].shade(-0.2));
    scales(&mut d, rng, -0.52, 0.52, 7, 5, &|x| [low(x) * 0.98, up(x) * 0.98], l.down, 0.012);
    scales(&mut d, rng, -0.36, 0.56, 6, 3, &|x| [low(x) * 1.04, low(x) * 0.28], l.breast, 0.052);
    d
}

fn neck_half(x: f32) -> f32 {
    lerp(0.21, 0.13, (x / BUILD.neck.1).clamp(0.0, 1.0))
}

fn neck(l: &Look, rng: &mut Rng) -> Strip {
    let mut d = Desk::new(0.008);
    let long = BUILD.neck.1;
    // A collar of knives.
    for i in 0..8 {
        let x = 0.02 + long * 0.95 * i as f32 / 7.0;
        let y = neck_half(x);
        knife(&mut d, vec2(x, y * 0.5), vec2(-0.20, 0.27) * rng.range(0.75, 1.3), 0.042, -0.030 + 0.003 * i as f32, l.down[i % 2]);
        knife(&mut d, vec2(x, -y * 0.5), vec2(-0.22, -0.18) * rng.range(0.7, 1.2), 0.040, -0.030 + 0.003 * i as f32, l.breast[i % 2]);
    }
    band(&mut d, 0.0, long, 8, &|x| [-neck_half(x), neck_half(x)], 0.0, l.down[0].shade(-0.2));
    scales(&mut d, rng, 0.0, long + 0.03, 5, 3, &|x| [-neck_half(x), neck_half(x)], l.down, 0.010);
    Strip::new(d, long)
}

fn tail(l: &Look) -> Strip {
    let mut d = Desk::new(0.008);
    band(&mut d, 0.0, BUILD.tail.1, 6, &|x| [-0.12 + 0.12 * x, 0.12 - 0.12 * x], 0.0, l.down[0].shade(-0.1));
    Strip::new(d, BUILD.tail.1)
}

/// The fan of the tail, it points to the right.
fn fan(l: &Look, rng: &mut Rng) -> Desk {
    let mut d = Desk::new(0.008);
    for (i, a) in [-0.42, 0.40, -0.26, 0.24, -0.10, 0.08].into_iter().enumerate() {
        let long = [0.62, 0.60, 0.78, 0.74, 0.92, 0.86][i] * rng.range(0.9, 1.1);
        knife(&mut d, vec2(-0.22, 0.0), Vec2::angled(a) * long, 0.075, 0.007 * i as f32, if i % 2 == 0 { l.tip.shade(0.10) } else { l.wing[1] });
    }
    d
}

struct Skull {
    head: Desk,
    jaw: Desk,
    eye: Desk,
}

/// A mask of bone over a dark hood. It looks to the right; zero is where the neck ends.
fn skull(l: &Look, rng: &mut Rng) -> Skull {
    let (mut head, mut jaw, mut eye) = (Desk::new(0.008), Desk::new(0.008), Desk::new(0.004));
    // A crown of knives, the longest in the middle.
    for (i, (a, long)) in [(1.85, 0.34), (2.15, 0.46), (2.45, 0.58), (2.75, 0.62), (3.05, 0.52), (3.40, 0.42), (3.75, 0.32)].into_iter().enumerate() {
        knife(&mut head, vec2(0.02, 0.04), Vec2::angled(a) * long * rng.range(0.9, 1.1), 0.050, -0.030 + 0.004 * i as f32, if i % 2 == 0 { l.wing[1] } else { l.down[1] });
    }
    head.lay(&poly(&[(-0.17, -0.10), (-0.02, -0.18), (0.16, -0.15), (0.26, 0.0), (0.20, 0.17), (0.02, 0.21), (-0.15, 0.12)]), 0.0, l.down[0]);
    head.lay(&poly(&[(0.04, -0.04), (0.40, -0.05), (0.60, -0.14), (0.40, -0.12), (0.10, -0.17)]), -0.004, Paint::new([0.34, 0.04, 0.05]));
    // The mask is cut open where the eyes and the nostrils are.
    let mask = poly(&[(-0.05, 0.02), (0.02, -0.08), (0.14, -0.10), (0.24, -0.055), (0.42, -0.06), (0.60, -0.125), (0.715, -0.27), (0.70, -0.10), (0.60, 0.02), (0.42, 0.095), (0.28, 0.15), (0.12, 0.215), (-0.02, 0.17)]);
    let holes = [poly(&[(0.09, 0.035), (0.20, 0.005), (0.31, 0.045), (0.27, 0.10), (0.15, 0.115)]), poly(&[(0.44, 0.015), (0.54, -0.01), (0.50, 0.035)])];
    head.lay(&poly(&[(0.05, 0.0), (0.34, 0.0), (0.56, -0.03), (0.54, 0.05), (0.30, 0.13), (0.08, 0.13)]), 0.008, Paint::new([0.04, 0.03, 0.05]));
    head.lay_open(&mask, &holes, 0.024, l.bone);
    head.lay(&poly(&[(0.30, 0.085), (0.44, 0.045), (0.60, -0.02), (0.70, -0.13), (0.71, -0.25), (0.69, -0.09), (0.59, 0.02), (0.42, 0.09), (0.30, 0.135)]), 0.036, l.bone.shade(0.35).tilt(0.0, 0.5));
    head.lay(&poly(&[(0.05, 0.15), (0.17, 0.125), (0.34, 0.075), (0.30, 0.14), (0.13, 0.21), (0.0, 0.18)]), 0.040, l.bone.shade(-0.06).tilt(-0.1, 0.5));
    // Three cuts, old and dark.
    for (x, y) in [(0.02, 0.10), (0.05, 0.06), (0.36, 0.08)] {
        head.lay(&crack(rng, vec2(x, y), vec2(-0.05, -0.10), 0.016), 0.034, l.bone.shade(-0.60));
    }
    jaw.lay(&poly(&[(-0.07, 0.03), (0.14, 0.025), (0.40, -0.02), (0.55, -0.12), (0.36, -0.10), (0.12, -0.095), (-0.08, -0.06)]), 0.0, l.bone.shade(-0.20).tilt(0.0, -0.3));
    for (x, h) in [(-0.02, 0.20), (0.07, 0.26), (0.16, 0.18)] {
        knife(&mut jaw, vec2(x, -0.05), vec2(-0.10, -h), 0.030, -0.010, l.breast[0]);
    }
    eye.lay(&poly(&[(-0.095, 0.012), (-0.015, -0.026), (0.090, -0.022), (0.010, 0.012)]), 0.0, l.eye);
    Skull { head, jaw, eye }
}

/// A foot that is mostly claws; its pin is at zero, 0.13 above the ground.
fn talons(l: &Look) -> Desk {
    let mut d = Desk::new(0.007);
    d.lay(&spike(&poly(&[(-0.02, 0.0), (-0.15, 0.03), (-0.25, -0.03), (-0.27, -0.13)]), 0.085), -0.012, l.claw);
    for i in 0..3 {
        let (x, z, k) = (0.09 - 0.06 * i as f32, 0.014 * i as f32, 1.0 - 0.06 * i as f32);
        d.lay(&spike(&poly(&[(x + 0.17 * k, 0.03), (x + 0.33 * k, 0.05), (x + 0.45 * k, -0.02), (x + 0.48 * k, -0.13)]), 0.085), z - 0.003, l.claw.shade(0.08 * i as f32));
        d.lay(&poly(&[(x - 0.12, 0.05), (x + 0.10 * k, 0.095), (x + 0.24 * k, 0.065), (x + 0.23 * k, -0.02), (x + 0.10 * k, 0.01), (x - 0.12, -0.05)]), z, l.skin.shade(-0.12 + 0.08 * i as f32).tilt(0.0, 0.3));
    }
    d
}

fn leg(l: &Look, rng: &mut Rng) -> [Arc<Model>; 4] {
    let mut thigh = Desk::new(0.008);
    let half = |x: f32| lerp(0.17, 0.07, (x / 0.46).clamp(0.0, 1.0));
    for i in 0..5 {
        let x = 0.04 + 0.09 * i as f32;
        knife(&mut thigh, vec2(x, -half(x) * 0.6), vec2(0.17, -0.11) * rng.range(0.8, 1.2), 0.035, -0.012, l.breast[i % 2].shade(-0.1));
    }
    thigh.lay(&[vec2(-0.12, -0.12), vec2(0.10, -0.17), vec2(0.48, -0.07), vec2(0.48, 0.07), vec2(0.10, 0.17), vec2(-0.12, 0.12)], 0.0, l.down[0].shade(-0.1));
    scales(&mut thigh, rng, 0.46, -0.10, 5, 3, &|x| [-half(x.max(0.0)), half(x.max(0.0))], l.down, 0.010);
    let bare = |rng: &mut Rng, long: f32, a: f32, b: f32| {
        let mut d = Desk::new(0.007);
        d.lay(&[vec2(-0.05, -a), vec2(long, -b), vec2(long + 0.04, 0.0), vec2(long, b), vec2(-0.05, a)], 0.0, l.skin.shade(-0.3));
        scales(&mut d, rng, long, -0.03, 5, 1, &|_| [-b * 0.95, b * 0.95], [l.skin.shade(-0.05), l.skin.shade(-0.18)], 0.008);
        d
    };
    let shin = bare(rng, 0.46, 0.075, 0.050);
    let mut meta = bare(rng, 0.34, 0.052, 0.050);
    meta.lay(&spike(&poly(&[(0.10, -0.03), (-0.02, -0.10), (-0.14, -0.10)]), 0.07), -0.006, l.claw);
    [thigh.done(), shin.done(), meta.done(), talons(l).done()]
}

/// All feathers of a wing from back to front, with their depth.
fn plumage(l: &Look, rng: &mut Rng) -> Vec<(Quill, f32, Arc<Model>)> {
    let long: Vec<Arc<Model>> = (0..5).map(|i| feather(rng, 1.9, 0.22, 2 + i % 3, l.wing[0].shade(0.06 * (i % 3) as f32), l.tip)).collect();
    let broad: Vec<Arc<Model>> = (0..3).map(|i| feather(rng, 1.3, 0.25, 2, l.wing[0].shade(0.08 * i as f32 - 0.02), l.tip.shade(0.1))).collect();
    let cover: Vec<Arc<Model>> = (0..3).map(|i| feather(rng, 0.9, 0.24, 1, l.wing[1].shade(0.08 * i as f32 - 0.06), l.wing[0].shade(-0.1))).collect();
    let mut out = Vec::new();
    for i in 0..8 {
        // Some are broken.
        let whole = if rng.chance(0.2) { rng.range(0.62, 0.80) } else { rng.range(0.92, 1.05) };
        out.push((Quill { place: i as f32 / 7.0, long: whole }, 0.005 * i as f32, Arc::clone(&long[i % 5])));
    }
    for i in 0..6 {
        out.push((Quill { place: 1.12 + 0.15 * i as f32, long: rng.range(0.80, 1.0) }, 0.005 * (8 + i) as f32, Arc::clone(&broad[i % 3])));
    }
    for i in 0..9 {
        out.push((Quill { place: 0.12 + 0.22 * i as f32, long: rng.range(0.42, 0.56) }, 0.076 + 0.004 * i as f32, Arc::clone(&cover[i % 3])));
    }
    out
}

fn bones(l: &Look, rng: &mut Rng) -> [Arc<Model>; 2] {
    BUILD.wing_bones.map(|long| {
        let mut d = Desk::new(0.008);
        for i in 0..5 {
            let x = long * (0.14 + 0.18 * i as f32);
            knife(&mut d, vec2(x, 0.03), vec2(0.17, 0.10) * rng.range(0.7, 1.2), 0.030, -0.008, l.wing[2]);
        }
        d.lay(&poly(&[(-0.10, -0.04), (0.0, -0.11), (long * 0.6, -0.10), (long + 0.05, -0.04), (long + 0.07, 0.02), (long, 0.07), (0.0, 0.08), (-0.10, 0.04)]), 0.0, l.wing[2].shade(-0.15));
        scales(&mut d, rng, long + 0.03, -0.04, 5, 2, &|_| [-0.10, 0.07], [l.wing[2].shade(0.08), l.wing[2].shade(-0.04)], 0.009);
        Arc::new(unit(d, long))
    })
}

fn kit(hues: &Hues, rng: &mut Rng) -> Kit {
    let l = Look::new(hues, rng);
    let mut b = Body::default();
    b.sheet(TRUNK, 0.0, trunk(&l, rng));
    let s = skull(&l, rng);
    b.sheet(HEAD, 0.085, s.head);
    b.sheet(JAW, 0.070, s.jaw);
    b.sheet(TIP, -0.03, fan(&l, rng));
    for (i, m) in leg(&l, rng).into_iter().enumerate() {
        let z = [0.085, 0.070, 0.060, 0.075][i];
        b.far(LEGS[3] + i, z - 0.20, Arc::clone(&m));
        b.add(LEGS[1] + i, z, m);
    }
    let feathers = plumage(&l, rng);
    let cover = Cover::Feathers(feathers.iter().map(|f| f.0).collect());
    let far = WINGS + cover.parts();
    for (i, (_, z, m)) in feathers.into_iter().enumerate() {
        b.far(far + 2 + i, -0.320 + z, Arc::clone(&m));
        b.add(WINGS + 2 + i, 0.150 + z, m);
    }
    for (i, m) in bones(&l, rng).into_iter().enumerate() {
        b.far(far + i, -0.185, Arc::clone(&m));
        b.add(WINGS + i, 0.285, m);
    }
    let mut eyes = Body::default();
    eyes.sheet(EYE, 0.098, s.eye);
    Kit { body: b, eyes, neck: neck(&l, rng), tail: tail(&l), cover, fire: hues[Hue::Fire] }
}

// ============================================================================
// Movement
// ============================================================================

pub struct Harpy {
    w: Winged,
    /// Its head sits crooked for a while, then the other way: angle and seconds.
    crook: (f32, f32),
}

impl Harpy {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        Self { w: Winged::new(BUILD, kit(hues, rng), STAND, SHUT, size, rng), crook: (0.0, rng.range(0.5, 2.0)) }
    }

    /// How steeply it drops, from 0 to 1.
    fn drops(&self) -> f32 {
        let far = if let Deed::Fly { to, .. } = self.w.deed { (to - self.w.at).length() / self.w.size } else { 0.0 };
        smoothstep(1.6, 4.5, -self.w.vel.y / self.w.size) * smoothstep(1.2, 2.6, far)
    }

    fn aim(&self, s: &Scene<'_>) -> Aim {
        let w = &self.w;
        let (t, time) = (w.since, s.time + w.seed);
        let mut a = w.calm(STAND, SHUT, 0.7, s);
        a.p[NOD] += self.crook.0;
        a.p[HIGH] += 0.3 * w.look.x;
        a.apart = 0.14;
        if w.aloft {
            self.fly(&mut a, s);
        }
        let p = &mut a.p;
        match w.deed {
            Deed::Stand | Deed::Fly { .. } if w.aloft => {}
            Deed::Stand => {}
            Deed::Fly { .. } => {
                (p[LIFT], p[PITCH]) = (-0.26, 0.60);
                a.wing = OPEN;
                (a.quick, a.pull) = (1.8, 2.4);
            }
            Deed::Go { .. } => {
                // It is no good at walking: it nods, and its wings help.
                let k = smoothstep(0.5, 4.0, w.ahead().abs());
                let rock = w.feet.lifted(0) - w.feet.lifted(1);
                p[PITCH] -= 0.25 * k;
                p[NECK] += 0.10 + 0.22 * rock;
                p[HIGH] -= 0.18 * rock;
                p[LIFT] += 0.05 * rock.abs();
                a.wing = SHUT.mix(OPEN, 0.22 + 0.30 * k + 0.10 * rock);
            }
            Deed::WindUp | Deed::Breathe { .. } => {
                let k = smoothstep(0.0, 0.5, t);
                let shiver = tremble(time, 3.0) * 0.05 * k;
                (p[PITCH], p[LEAN]) = (1.12 + shiver, -0.22 * k);
                (p[NECK], p[LOW], p[HIGH]) = (-0.10, 0.30, -1.25 + shiver);
                (p[NOD], p[GAPE]) = (-0.42 + shiver, 0.42);
                p[REAR] = if w.aloft { 1.0 } else { 0.0 };
                if !w.aloft {
                    p[LIFT] = -0.14;
                    a.wing = OPEN;
                    a.pull = 1.8;
                }
                a.apart = 0.40;
                (a.quick, a.tense) = (1.4, 1.3);
            }
            Deed::Blow => {
                // The claws first, the body swings after them.
                let k = smoothstep(0.24, 0.62, t);
                (p[PITCH], p[LEAN], p[LIFT]) = (lerp(1.45, STAND[PITCH], k), lerp(0.62, 0.0, k), lerp(0.18, 0.0, k));
                (p[NECK], p[LOW], p[HIGH]) = (lerp(-0.50, STAND[NECK], k), lerp(-0.1, STAND[LOW], k), lerp(-0.85, STAND[HIGH], k));
                (p[NOD], p[GAPE]) = (lerp(-0.45, STAND[NOD], k), 0.85 * (1.0 - k));
                p[REAR] = 1.0 - k;
                a.wing = OPEN.mix(SHUT, k);
                a.apart = 0.46;
                (a.quick, a.pull, a.tense) = (lerp(4.0, 1.2, k), 2.6, lerp(2.4, 1.0, k));
            }
            Deed::Hurt => {
                let k = 1.0 - smoothstep(0.10, 0.52, t);
                p[PITCH] += (0.75 - 1.1 * w.luck) * k;
                p[HIGH] += (0.9 - 1.6 * w.luck) * k;
                p[NOD] += (0.9 - 0.7 * w.luck) * k;
                (p[GAPE], p[LEAN]) = (0.7 * k, -0.3 * k);
                a.wing = SHUT.mix(OPEN, 0.35 + 0.5 * k);
                a.wing.hand += 0.5 * tremble(time, 8.0) * k;
                (a.quick, a.pull, a.tense) = (1.0 + 2.6 * k, 1.0 + 2.0 * k, 0.8);
            }
            Deed::Roar => {
                if t < 0.22 {
                    (p[LIFT], p[NECK], p[HIGH], p[NOD]) = (-0.20, 0.2, -1.8, -0.6);
                    a.quick = 1.8;
                } else if t < 1.15 {
                    // A shriek that shakes all of it.
                    let shiver = tremble(time, 11.0);
                    (p[PITCH], p[LEAN]) = (0.62, 0.20);
                    (p[NECK], p[LOW], p[HIGH]) = (-0.20, 0.20, -0.50 + 0.05 * shiver);
                    (p[NOD], p[GAPE]) = (0.12 + 0.05 * shiver, 0.95 + 0.06 * shiver);
                    a.wing = OPEN;
                    a.wing.hand += 0.05 * shiver;
                    a.apart = 0.70;
                    (a.quick, a.pull, a.tense) = (2.2, 2.2, 1.7);
                }
            }
            Deed::Fall => {
                // It drops like a stone and lies there like a broken umbrella.
                let down = if w.aloft { 0.0 } else { smoothstep(0.0, 0.35, t) };
                (p[LIFT], p[PITCH]) = (-0.82 * down, lerp(-0.55, 0.05, down));
                (p[NECK], p[LOW], p[HIGH], p[NOD]) = (-0.25, -0.1, 0.0, lerp(0.5, -0.15, down));
                (p[GAPE], p[LID]) = (0.35, 1.0 - smoothstep(0.5, 1.2, t));
                (p[TAIL], p[COIL]) = (0.15, 0.0);
                a.wing = Spread { arm: lerp(2.2, 2.9, down), fore: lerp(1.2, 0.25, down), hand: lerp(2.0, 3.35, down), fan: 1.15 };
                (a.rise, a.twist, a.pull) = (1.0, 0.0, 1.6);
                a.limp = 0.7;
                a.tense = 0.3;
            }
            Deed::Rest => {
                // The head deep in its feathers, the wings around it like a coat.
                (p[LIFT], p[PITCH]) = (-0.22 + 0.02 * w.breath, 0.98);
                (p[NECK], p[LOW], p[HIGH], p[NOD]) = (0.35, 0.9, -2.3, -0.62);
                (p[LID], p[TAIL]) = (0.0, 0.30);
                a.wing = Spread { arm: SHUT.arm - 0.04 * w.breath, ..SHUT };
                a.quick = 0.7;
            }
        }
        a
    }

    fn fly(&self, a: &mut Aim, s: &Scene<'_>) {
        let w = &self.w;
        let (up, climb) = w.hover();
        let st = w.strokes(a, Spread { arm: 2.02, fore: 0.72, hand: 0.98, fan: 2.10 }, Spread { arm: 2.55, fore: 0.50, hand: 2.05, fan: 0.95 }, s);
        let p = &mut a.p;
        p[PITCH] = lerp(0.10, 0.74, up) + climb + 0.10 * st.press;
        (p[NECK], p[LOW]) = (lerp(0.10, 0.10, up), lerp(0.02, 0.35, up));
        p[HIGH] = lerp(-0.20, -1.05, up) + 0.3 * w.look.x;
        p[NOD] = lerp(-0.12, -0.24, up) + 0.2 * w.look.y + self.crook.0 * up;
        (p[TAIL], p[COIL]) = (lerp(0.05, 0.35, up) - climb + 0.12 * st.press, -0.2);
        a.quick = 1.4;
        // Head first and wings shut, and only at the very end the claws.
        let k = self.drops();
        if k > 0.0 {
            let way = (w.vel.y / w.size).atan2(w.ahead().abs().max(0.5));
            p[PITCH] = lerp(p[PITCH], way * 0.85, k);
            (p[NECK], p[LOW], p[HIGH]) = (lerp(p[NECK], 0.05, k), lerp(p[LOW], 0.0, k), lerp(p[HIGH], 0.05, k));
            p[NOD] = lerp(p[NOD], way * 0.75, k);
            p[TAIL] = lerp(p[TAIL], 0.0, k);
            a.wing = a.wing.mix(DIVE, k);
            (a.rise, a.twist, a.pull) = (lerp(a.rise, 0.86, k), lerp(a.twist, 0.0, k), 2.4);
        } else if let Deed::Fly { to, .. } = w.deed {
            // Close to it, it brakes with its claws ahead.
            let near = 1.0 - smoothstep(0.8, 2.4, (to - w.at).length() / w.size);
            p[REAR] = near * smoothstep(2.0, 4.0, w.vel.length() / w.size);
        }
    }
}

impl Beast for Harpy {
    winged!();

    fn size(&self) -> [f32; 2] {
        [0.9 * self.w.size, 2.0 * self.w.size]
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        self.w.begin(s, rng);
        self.crook.1 -= s.dt;
        if self.crook.1 <= 0.0 {
            self.crook = (rng.range(0.10, 0.42) * if rng.chance(0.5) { 1.0 } else { -1.0 }, rng.range(0.4, 2.4));
        }
        if self.drops() > 0.3 {
            // No strokes on the way down; the first one after it starts from above.
            self.w.glide = self.w.glide.max(0.12);
            self.w.beat = 0.0;
        }
        let a = self.aim(s);
        self.w.follow(&a, s, rng);
        if self.w.aloft && self.w.deed == Deed::Hurt {
            self.w.vel.y -= 5.0 * s.dt * PI;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::wings::trial::{self, Stage};
    use super::*;

    fn one(hues: &Hues, rng: &mut Rng) -> Harpy {
        Harpy::new(hues, rng, 1.0)
    }

    #[test]
    fn harpies_can_be_cut_in_every_scheme() {
        trial::paper("harpy", one);
    }

    #[test]
    fn a_harpy_can_do_everything_on_a_steep_road() {
        trial::everything("harpy", one);
    }

    #[test]
    fn talons_stand_still_while_they_carry() {
        trial::steps("harpy", [0.8, 1.6, 3.0], one, |h| &h.w);
    }

    #[test]
    fn its_talons_are_there_when_the_blow_lands() {
        trial::blows("harpy", one, |h| h.w.claw());
    }

    #[test]
    fn a_harpy_comes_down_where_it_shall_and_stays_there() {
        trial::flights("harpy", one);
    }

    #[test]
    fn a_harpy_drops_out_of_the_sky_and_strikes_in_the_air() {
        let mut s = Stage::new(0.0, one);
        s.b.put(vec2(-5.0, s.land.y(-5.0) + 7.0));
        let prey = vec2(3.0, s.land.y(3.0) + 1.3);
        let (mut drop, mut near) = (0.0f32, f32::MAX);
        s.does(Deed::Fly { to: prey, pace: 12.0 }, 1.6, |h, _| {
            drop = drop.max(h.drops());
            near = near.min((h.at() - prey).length());
        });
        assert!(drop > 0.8, "it folds its wings only by {drop}");
        assert!(near < 0.8, "it is {near} m away");
        let mut hits = 0;
        s.does(Deed::Blow, 0.6, |h, _| hits += usize::from(h.landed()));
        assert!(hits == 1 && s.b.w.aloft, "{hits} hits");
        s.does(Deed::Fly { to: vec2(-6.0, prey.y + 6.0), pace: 7.0 }, 2.0, |_, _| {});
        assert!(s.b.at().y > prey.y + 2.0 && s.b.mouth().x < s.b.at().x, "it does not get away: {:?}", s.b.at());
    }
}
