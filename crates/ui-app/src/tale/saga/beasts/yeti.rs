//! A yeti: long torn strips of fur in many layers, horns, and arms that carry it like a pair of front legs.
//! It walks on its knuckles, throws itself forward to claw, and beats its chest when it is angry.

use std::f32::consts::PI;
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::brute::{ARM, BELLY, Bones, Brute, Burst, CHEST, Crumbs, FAR, Fringe, Gait, HEAD, HIPS, HIT, Hang, JAW, LEG, NEAR, Pose, Urge, against, arm, quiet, shred, soil};
use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rgb, Rng, lerp, mix_rgb, noise1, smoothstep};
use crate::tale::saga::air::{Hue, Hues, screen};
use crate::tale::saga::film::{Air, Film, Glow, Shape, Tone, v3};
use crate::tale::saga::paper::{Desk, Line, Model, Paint, Stuff, curve, limb, poly, strip, teeth};
use crate::tale::saga::puppet::{Cut, Scene};

const BONES: Bones = Bones {
    hip: 1.24,
    belly: 0.56,
    shoulder: vec2(0.08, 0.74),
    neck: vec2(0.44, 0.84),
    jaw: vec2(0.10, -0.06),
    arm: [0.98, 1.00],
    leg: [0.58, 0.56],
    sole: 0.16,
    ball: 0.28,
    apart: 0.34,
};

const STAND: Pose = Pose { hip: vec2(-0.16, -0.20), belly: 0.32, chest: 0.36, head: 0.06, jaw: 0.10, arms: [arm(0.25, 0.86, 0.9), arm(0.10, 0.86, 0.9)] };
/// Height of a wrist when the hand lies on the ground, and how the hand is turned then.
const WRIST: f32 = 0.17;
const FLAT: f32 = 1.32;

pub struct Yeti {
    b: Brute,
    fur: Fringe,
    /// Its hands take steps as well, the far one together with the near foot.
    paws: Gait,
    /// How far each hand is on its way to the ground, and where it came from.
    grip: [f32; 2],
    from: [Vec2; 2],
    crumbs: Crumbs,
    tufts: [Rgb; 2],
    soil: [Rgb; 2],
    eye: Rgb,
    beats: i32,
    thud: bool,
}

/// A row of long torn strips that hang from the way between two points, like shingles.
fn row(rng: &mut Rng, a: Vec2, b: Vec2, bow: f32, long: f32, wide: f32, lean: f32) -> Line {
    let n = ((b - a).length() / wide).round().max(2.0) as usize;
    let on = |t: f32| a + (b - a) * t + vec2(0.0, bow * 4.0 * t * (1.0 - t));
    let mut l: Line = (0..=5).map(|i| on(1.0 - i as f32 / 5.0) + vec2(0.0, 0.05)).collect();
    let thin = 0.10 / n as f32;
    for i in 0..n {
        let (s, e) = (i as f32 / n as f32, (i as f32 + 1.0) / n as f32);
        let k = long * rng.range(0.55, 1.25);
        l.push(on(s + thin) + vec2(lean * k * 0.4, -k * 0.55));
        l.push(on(lerp(s, e, rng.range(0.30, 0.75))) + vec2(lean * k, -k));
        l.push(on(e - thin) + vec2(lean * k * 0.45, -k * rng.range(0.50, 0.75)));
        if i + 1 < n {
            l.push(on(e) + vec2(0.0, -long * rng.range(0.05, 0.28)));
        }
    }
    l
}

struct Coat {
    fur: Rgb,
    deep: Rgb,
    skin: Paint,
    bone: Paint,
    horn: Paint,
}

impl Coat {
    /// `k` from 0, the dark strips at the bottom, to 1, the bright ones on top.
    fn hair(&self, k: f32) -> Paint {
        let top = mix_rgb(self.deep, self.fur, lerp(0.30, 1.0, k));
        Paint { top, low: mix_rgb(self.deep, self.fur, lerp(0.06, 0.60, k)), edge: mix_rgb(top, [1.0; 3], 0.45), ..Paint::new(top) }.of(Stuff::Bark)
    }

    fn trunk(&self, rng: &mut Rng, which: usize) -> Desk {
        let mut d = Desk::new(0.013);
        // Rows from the bottom to the top: from, to, bow, length, depth.
        let (line, rows): (Line, &[(Vec2, Vec2, f32, f32)]) = match which {
            CHEST => (
                poly(&[(-0.52, -0.34), (0.30, -0.36), (0.56, -0.02), (0.64, 0.45), (0.54, 0.86), (0.24, 1.14), (-0.20, 1.26), (-0.58, 1.10), (-0.82, 0.66), (-0.80, 0.16)]),
                &[
                    (vec2(-0.80, 0.02), vec2(0.50, -0.10), 0.10, 0.44),
                    (vec2(-0.88, 0.32), vec2(0.62, 0.20), 0.14, 0.46),
                    (vec2(-0.88, 0.62), vec2(0.68, 0.50), 0.18, 0.46),
                    (vec2(-0.78, 0.90), vec2(0.64, 0.80), 0.20, 0.44),
                    (vec2(-0.56, 1.12), vec2(0.42, 1.04), 0.16, 0.40),
                ],
            ),
            BELLY => (poly(&[(-0.52, -0.16), (0.30, -0.18), (0.46, 0.12), (0.46, 0.55), (-0.60, 0.60), (-0.66, 0.2)]), &[(vec2(-0.64, 0.12), vec2(0.44, 0.06), 0.06, 0.40), (vec2(-0.68, 0.40), vec2(0.50, 0.34), 0.08, 0.42)]),
            _ => (poly(&[(-0.56, -0.22), (0.24, -0.26), (0.38, 0.05), (0.26, 0.30), (-0.42, 0.34), (-0.66, 0.08)]), &[(vec2(-0.62, 0.02), vec2(0.34, -0.06), 0.06, 0.36), (vec2(-0.60, 0.24), vec2(0.34, 0.16), 0.08, 0.36)]),
        };
        d.lay(&teeth(&line, 0.13, 0.10, 0.02, rng), 0.0, self.hair(0.0).shade(-0.12));
        let n = rows.len();
        for (i, (a, b, bow, long)) in rows.iter().enumerate() {
            let l = row(rng, *a, *b, *bow, *long, 0.15, -0.22);
            let k = (i as f32 + 1.0) / n as f32;
            d.lay(&l, 0.022 + 0.016 * i as f32, self.hair(k * if which == CHEST { 1.0 } else { 0.72 }));
        }
        d
    }

    /// An arm or a leg in fur that hangs along it.
    fn shaggy(&self, rng: &mut Rng, long: f32, a: f32, belly: f32, b: f32, rows: usize) -> Arc<Model> {
        let mut d = Desk::new(0.012);
        d.lay(&teeth(&limb(long, a, belly, b), 0.12, 0.07, 0.05, rng), 0.0, self.hair(0.10));
        for i in 0..rows {
            let t = 1.0 - (i as f32 + 0.4) / rows as f32;
            let w = lerp(belly * 0.56, a * 0.56, (1.0 - t * 1.6).max(0.0)).max(b * 0.6);
            let y = -long * t + 0.10;
            let l = row(rng, vec2(-w, y), vec2(w * 0.86, y + 0.02), 0.05, long * 0.36, 0.13, -0.16);
            d.lay(&l, 0.018 + 0.013 * i as f32, self.hair(lerp(0.35, 0.95, i as f32 / (rows - 1).max(1) as f32)));
        }
        d.done()
    }

    fn hand(&self, rng: &mut Rng) -> Arc<Model> {
        let mut d = Desk::new(0.010);
        for i in 0..4 {
            // A finger bends forward, and a long claw sits at its end.
            let x = -0.13 + 0.085 * i as f32;
            let reach = 0.30 + 0.05 * [0.4, 1.0, 0.9, 0.2][i] + 0.02 * rng.signed();
            let way = [vec2(x, -0.12), vec2(x + 0.01, -0.12 - reach * 0.45), vec2(x + 0.07, -0.12 - reach * 0.85)];
            let z = 0.018 + 0.014 * (i % 2) as f32;
            d.lay(&strip(&way, 0.105, 0.075), z, self.skin.shade(0.04 * i as f32));
            let c = way[2];
            d.lay(&poly(&[(c.x - 0.045, c.y + 0.04), (c.x + 0.045, c.y + 0.05), (c.x + 0.10, c.y - 0.07), (c.x + 0.20, c.y - 0.17), (c.x + 0.04, c.y - 0.12)]), z + 0.010, self.bone);
        }
        d.lay(&poly(&[(-0.13, 0.08), (-0.19, -0.08), (-0.13, -0.20), (0.05, -0.23), (0.17, -0.18), (0.19, -0.04), (0.12, 0.08)]), 0.045, self.skin.shade(0.06).of(Stuff::Crumpled));
        d.done()
    }

    fn foot(&self) -> Arc<Model> {
        let mut d = Desk::new(0.010);
        for i in 0..3 {
            let x = 0.24 + 0.09 * i as f32;
            let y = -0.10 - 0.012 * i as f32;
            d.lay(&poly(&[(x - 0.05, y - 0.05), (x + 0.15, y - 0.055), (x + 0.05, y + 0.05), (x - 0.04, y + 0.06)]), 0.012 * i as f32, self.bone);
        }
        d.lay(&poly(&[(-0.24, -0.16), (0.36, -0.16), (0.44, -0.09), (0.26, 0.02), (0.08, 0.10), (-0.16, 0.10), (-0.26, -0.02)]), 0.036, self.skin.shade(0.02).of(Stuff::Crumpled));
        d.done()
    }

    fn head(&self, rng: &mut Rng, eye: Rgb) -> Desk {
        let mut d = Desk::new(0.011);
        let skull = poly(&[(-0.32, -0.24), (-0.06, -0.28), (0.22, -0.10), (0.36, 0.12), (0.28, 0.38), (0.04, 0.50), (-0.28, 0.40), (-0.44, 0.10)]);
        d.lay(&teeth(&skull, 0.12, 0.13, -0.05, rng), 0.0, self.hair(0.35));
        // The face: brow, nose and upper lip of dark leather, folded along the cheek.
        let skin = self.skin.of(Stuff::Crumpled);
        d.lay(&poly(&[(0.00, -0.18), (0.42, -0.15), (0.60, -0.04), (0.60, 0.08), (0.47, 0.14), (0.44, 0.26), (0.20, 0.34), (0.02, 0.18)]), 0.030, skin.shade(-0.10));
        d.lay(&poly(&[(0.10, -0.10), (0.42, -0.12), (0.57, -0.04), (0.56, 0.06), (0.36, 0.02), (0.16, 0.10)]), 0.046, skin.shade(0.10).tilt(0.2, 0.5));
        d.lay(&poly(&[(0.50, 0.06), (0.62, 0.02), (0.60, 0.10), (0.50, 0.15)]), 0.062, skin.shade(-0.35));
        for (x, h) in [(0.52, 0.15), (0.40, 0.08), (0.31, 0.09), (0.21, 0.07)] {
            d.lay(&poly(&[(x - 0.035, -0.10), (x + 0.035, -0.10), (x + 0.01, -0.12 - h)]), 0.060, self.bone);
        }
        d.lay(&poly(&[(0.16, 0.12), (0.30, 0.04), (0.45, 0.07), (0.42, 0.13), (0.28, 0.17)]), 0.060, skin.shade(-0.55));
        d.lay(&poly(&[(0.21, 0.125), (0.31, 0.065), (0.43, 0.082), (0.40, 0.125), (0.30, 0.145)]), 0.072, Paint { edge: eye, ..Paint::new(eye) }.glow(1.0).of(Stuff::Tissue));
        // Fur hangs over the brow.
        let l = row(rng, vec2(-0.26, 0.34), vec2(0.48, 0.20), 0.10, 0.22, 0.12, 0.10);
        d.lay(&l, 0.088, self.hair(0.85));
        let l = row(rng, vec2(-0.40, 0.14), vec2(0.10, 0.10), 0.05, 0.34, 0.12, -0.25);
        d.lay(&l, 0.075, self.hair(0.65));
        let l = row(rng, vec2(-0.30, 0.42), vec2(0.30, 0.34), 0.10, 0.24, 0.13, -0.20);
        d.lay(&l, 0.100, self.hair(1.0));
        d
    }

    fn horn(&self, dark: f32) -> Arc<Model> {
        let mut d = Desk::new(0.011);
        let way = curve(&[vec2(0.02, 0.34), vec2(-0.22, 0.48), vec2(-0.40, 0.76), vec2(-0.32, 1.08), vec2(-0.02, 1.24), vec2(0.26, 1.18)], 3);
        d.lay(&strip(&way, 0.24, 0.015), 0.0, self.horn.shade(dark));
        // Ridges across it.
        for i in 0..7 {
            let k = 1 + i * 2;
            let (p, q) = (way[k], way[k + 1]);
            let w = lerp(0.24, 0.015, k as f32 / 15.0) * 0.56;
            let along = (q - p).normalized();
            let side = vec2(-along.y, along.x) * w;
            d.lay(&[p - side, p - side * 0.9 + along * 0.05, p + side * 0.9 + along * 0.065, p + side], 0.018, self.horn.shade(dark + 0.16));
        }
        d.done()
    }
}

impl Yeti {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        let lamp = screen(hues[Hue::Lamp]);
        let eye = { let f = screen(hues[Hue::Fire]); if f[1] > 0.8 { [1.0, 0.7, 0.2] } else { f } };
        let c = Coat {
            fur: mix_rgb(lamp, screen(hues[Hue::Stone]), 0.06),
            deep: mix_rgb(screen(hues[Hue::Stone2]), screen(hues[Hue::Front]), 0.30),
            skin: quiet(Paint::new(mix_rgb(against(hues, screen(hues[Hue::Stone2])), [0.10, 0.09, 0.12], 0.55))),
            bone: Paint::new([0.93, 0.89, 0.78]),
            horn: Paint::new(mix_rgb(screen(hues[Hue::Front]), [0.42, 0.36, 0.30], 0.42)).of(Stuff::Strips),
        };
        let mut b = Brute::new(BONES, size, &STAND, rng);
        let body = &mut b.body;
        // From the back to the front.
        let (upper, fore, thigh, shin) = (c.shaggy(rng, 0.98, 0.50, 0.46, 0.34, 4), c.shaggy(rng, 0.98, 0.36, 0.42, 0.32, 4), c.shaggy(rng, 0.58, 0.50, 0.44, 0.34, 3), c.shaggy(rng, 0.56, 0.36, 0.38, 0.30, 3));
        let (hand, foot) = (c.hand(rng), c.foot());
        for (side, z) in [(FAR, [-0.30, -0.24, -0.27, -0.19, -0.16, -0.21]), (NEAR, [0.17, 0.23, 0.20, 0.06, 0.03, 0.01])] {
            let parts = [(ARM[side], z[0], &upper), (ARM[side] + 1, z[1], &fore), (ARM[side] + 2, z[2], &hand), (LEG[side], z[3], &thigh), (LEG[side] + 1, z[4], &shin), (LEG[side] + 2, z[5], &foot)];
            for (joint, z, m) in parts {
                if side == FAR { body.far(joint, z, Arc::clone(m)) } else { body.add(joint, z, Arc::clone(m)) }
            }
        }
        body.sheet(HIPS, -0.12, c.trunk(rng, HIPS));
        body.sheet(BELLY, -0.09, c.trunk(rng, BELLY));
        body.sheet(CHEST, -0.05, c.trunk(rng, CHEST));
        body.far(HEAD, -0.02, c.horn(-0.25));
        body.sheet(HEAD, 0.07, c.head(rng, eye));
        body.add(HEAD, 0.155, c.horn(0.0));
        let mut d = Desk::new(0.010);
        d.lay(&poly(&[(-0.16, 0.06), (-0.02, -0.14), (0.34, -0.16), (0.50, -0.06), (0.47, 0.02), (0.10, 0.03)]), 0.0, c.skin.shade(-0.02).of(Stuff::Crumpled));
        for (x, h) in [(0.43, 0.17), (0.30, 0.08), (0.20, 0.07)] {
            d.lay(&poly(&[(x - 0.04, 0.0), (x + 0.04, -0.01), (x + 0.015, h)]), 0.012, c.bone);
        }
        let l = row(rng, vec2(-0.16, 0.0), vec2(0.42, -0.10), 0.0, 0.28, 0.10, -0.12);
        d.lay(&l, 0.024, c.hair(0.8));
        body.sheet(JAW, 0.045, d);
        // Strips that swing.
        let mut fur = Fringe::default();
        let cuts: Vec<Arc<Model>> = (0..5).map(|i| shred(rng, quiet(c.hair(0.25 + 0.1 * i as f32)), c.hair(0.55 + 0.1 * i as f32))).collect();
        let hangs: [(usize, f32, f32, f32, f32, f32, f32, f32); 25] = [
            // Joint, x, y, way, how stiff, how long, depth, brightness.
            (ARM[NEAR] + 1, -0.12, -0.10, -0.55, 20.0, 0.62, 0.225, 1.0),
            (ARM[NEAR] + 1, -0.15, -0.34, -0.50, 20.0, 0.66, 0.215, 1.0),
            (ARM[NEAR] + 1, -0.13, -0.60, -0.45, 20.0, 0.56, 0.225, 1.0),
            (ARM[NEAR], -0.20, -0.34, -0.45, 20.0, 0.60, 0.165, 1.0),
            (ARM[NEAR], -0.16, -0.66, -0.40, 20.0, 0.60, 0.160, 1.0),
            (ARM[FAR] + 1, -0.12, -0.20, -0.55, 20.0, 0.62, -0.245, 0.62),
            (ARM[FAR] + 1, -0.13, -0.50, -0.45, 20.0, 0.60, -0.250, 0.62),
            (CHEST, -0.52, 1.10, -1.45, 34.0, 0.60, -0.060, 0.95),
            (CHEST, -0.74, 0.84, -1.10, 30.0, 0.66, -0.065, 0.90),
            (CHEST, -0.82, 0.54, -0.85, 28.0, 0.70, -0.060, 0.86),
            (CHEST, -0.80, 0.22, -0.60, 24.0, 0.66, -0.065, 0.82),
            (CHEST, 0.46, 0.00, 0.10, 14.0, 0.52, 0.045, 0.92),
            (BELLY, -0.62, 0.20, -0.50, 20.0, 0.60, -0.095, 0.80),
            (BELLY, 0.26, -0.02, 0.05, 12.0, 0.56, 0.000, 0.86),
            (BELLY, -0.06, -0.04, 0.00, 12.0, 0.60, 0.005, 0.82),
            (HIPS, -0.58, 0.10, -0.55, 18.0, 0.62, -0.125, 0.76),
            (LEG[NEAR], -0.16, -0.24, -0.30, 14.0, 0.50, 0.055, 0.86),
            (LEG[FAR], -0.16, -0.24, -0.30, 14.0, 0.50, -0.195, 0.60),
            (HEAD, -0.30, 0.38, -1.75, 34.0, 0.62, 0.060, 1.0),
            (HEAD, -0.42, 0.16, -1.40, 30.0, 0.66, 0.064, 0.95),
            (HEAD, -0.36, -0.10, -1.00, 26.0, 0.62, 0.060, 0.90),
            (JAW, 0.34, -0.12, 0.05, 10.0, 0.50, 0.078, 1.0),
            (JAW, 0.20, -0.14, 0.00, 10.0, 0.62, 0.086, 1.0),
            (JAW, 0.04, -0.12, -0.15, 10.0, 0.54, 0.078, 0.95),
            (CHEST, 0.20, 0.30, 0.0, 14.0, 0.60, 0.040, 0.95),
        ];
        for (i, (joint, x, y, way, stiff, long, z, light)) in hangs.into_iter().enumerate() {
            let k = rng.range(0.85, 1.15);
            fur.add(Arc::clone(&cuts[i % cuts.len()]), size, Hang { joint, at: vec2(x, y), way, stiff, long: long * k, wide: [0.17, 0.19, 0.10], z, light });
        }
        Self { b, fur, paws: Gait::new([0.62, 0.92]), grip: [1.0; 2], from: [Vec2::ZERO; 2], crumbs: Crumbs::default(), tufts: [c.fur, c.deep], soil: soil(hues), eye: hues[Hue::Fire], beats: 0, thud: false }
    }

    /// Whether a hand carries weight now.
    fn carries(&self, i: usize) -> bool {
        let t = self.b.since;
        match self.b.deed {
            Deed::Stand | Deed::Go { .. } | Deed::Fly { .. } | Deed::Rest | Deed::Breathe { .. } => true,
            Deed::WindUp => i == FAR,
            Deed::Blow => t > if i == NEAR { HIT + 0.17 } else { HIT + 0.10 },
            Deed::Hurt => t > 0.42,
            Deed::Roar => t < 0.08 || t > 1.45,
            Deed::Fall => false,
        }
    }

    fn pose(&self, s: &Scene<'_>) -> (Pose, Urge) {
        let b = &self.b;
        let t = b.since;
        let mut calm = b.alive(STAND);
        // A hand on the ground lies flat, whatever the arm does.
        let flat = |i: usize| FLAT - b.angles[ARM[i] + 1];
        for i in 0..2 {
            calm.arms[i].hand = flat(i);
        }
        let shiver = |k: f32, salt: f32| k * noise1(b.time * 12.0 + salt);
        match b.deed {
            Deed::WindUp => {
                if t < 0.20 {
                    return (Pose { hip: vec2(-0.05, -0.46), belly: 0.52, chest: 0.42, head: 0.05, jaw: 0.2, ..calm }, Urge::Flow(2.8, 2.6, 0.8));
                }
                let k = smoothstep(0.3, 0.9, t);
                let p = Pose {
                    hip: vec2(-0.52 + shiver(0.02 * k, 1.0), -0.30 + shiver(0.015 * k, 2.0)),
                    belly: 0.06 + shiver(0.02 * k, 3.0),
                    chest: 0.06 + shiver(0.03 * k, 4.0),
                    head: 0.02 + shiver(0.03 * k, 5.0),
                    jaw: 0.55 + shiver(0.10 * k, 6.0),
                    arms: [arm(4.05 + shiver(0.05 * k, 7.0), 0.74, 0.55), arm(0.7, 0.9, flat(FAR))],
                };
                (p, Urge::Flow(1.7, 1.8, 0.75))
            }
            Deed::Blow => {
                let claw = b.there(vec2(2.02, 0.0));
                let near = b.toward(NEAR, vec2(claw.x, s.land.y(claw.x) + 1.15 * b.size), 0.5);
                let far = Pose { hip: vec2(0.80, -0.36), belly: 0.56, chest: 0.48, head: -0.02, jaw: 1.0, arms: [near, arm(-0.85, 0.80, 0.4)] };
                if t < HIT {
                    (far, Urge::Hurl)
                } else if t < 0.55 {
                    // The claws go on through him and into the ground.
                    (Pose { hip: vec2(0.82, -0.42), belly: 0.60, chest: 0.50, head: 0.05, jaw: 0.7, arms: [arm(0.35, 0.95, -0.2), arm(0.5, 0.9, flat(FAR))] }, Urge::Flow(2.8, 5.0, 0.6))
                } else {
                    (calm, Urge::Flow(1.0, 1.0, 0.8))
                }
            }
            Deed::Hurt if t < 0.16 => (Pose { hip: vec2(-0.48, 0.0), belly: -0.16, chest: -0.12, head: -0.75, jaw: 0.9, arms: [arm(1.9, 0.74, 0.2), arm(1.45, 0.80, 0.2)] }, Urge::Flow(5.5, 4.5, 0.65)),
            Deed::Hurt if t < 0.42 => (Pose { hip: vec2(-0.46, -0.16), belly: 0.10, chest: 0.16, head: -0.25, jaw: 0.6, arms: [arm(1.3, 0.70, 0.2), arm(1.1, 0.75, 0.2)] }, Urge::Flow(1.8, 1.8, 0.6)),
            Deed::Roar if t < 1.45 => {
                // Fists drum on the chest, one after the other, never quite as fast. They stay low: its mouth is the threat.
                let (out, hit) = (vec2(1.24, -0.10), vec2(0.58, -0.12));
                let mut p = Pose { hip: vec2(-0.02, 0.05), belly: -0.15, chest: -0.20 + shiver(0.03, 1.0), head: -0.56 + shiver(0.10, 2.0), jaw: 1.05 + shiver(0.12, 3.0), arms: STAND.arms };
                for i in 0..2 {
                    let k = self.drum(i).powf(1.6);
                    let q = out + (hit - out) * k;
                    // The palms fold onto the fur when they hit.
                    let palm = lerp(2.5, 3.75, k) - b.angles[ARM[i] + 1];
                    p.arms[i] = b.toward(i, b.point(CHEST, q.x, q.y + if i == NEAR { -0.05 } else { 0.10 }), palm);
                }
                (p, if t < 0.3 { Urge::Flow(2.8, 3.2, 0.75) } else { Urge::Flow(3.0, 9.0, 0.8) })
            }
            Deed::Breathe { at } => {
                if t < 0.40 {
                    // A deep breath first.
                    return (Pose { hip: vec2(-0.34, -0.10), belly: 0.02, chest: 0.0, head: -0.50, jaw: 0.25, ..calm }, Urge::Flow(2.0, 2.0, 0.8));
                }
                let d = b.here(at) - b.here(self.mouth());
                let down = (-d.y).atan2(d.x.max(0.2)).clamp(-0.7, 0.9);
                (Pose { hip: vec2(0.18 + shiver(0.02, 1.0), -0.34 + shiver(0.02, 2.0)), belly: 0.50 + shiver(0.03, 3.0), chest: 0.42 + shiver(0.04, 4.0), head: down + shiver(0.06, 5.0), jaw: 1.05 + shiver(0.10, 6.0), ..calm }, Urge::Flow(2.6, 2.4, 0.6))
            }
            Deed::Rest => {
                let mut p = b.alive(Pose { hip: vec2(-0.30, -0.80), belly: 0.62, chest: 0.52, head: 0.62, jaw: 0.0, arms: STAND.arms });
                for i in 0..2 {
                    p.arms[i].hand = flat(i);
                }
                (p, Urge::Flow(0.9, 0.9, 0.9))
            }
            Deed::Fall if t < 0.50 => (Pose { hip: vec2(-0.10, -0.62), belly: 0.02, chest: -0.05, head: -0.55, jaw: 0.9, arms: [arm(-0.25, 0.85, 0.2), arm(0.35, 0.82, 0.2)] }, Urge::Flow(2.0, 1.5, 0.75)),
            Deed::Fall => (Pose { hip: vec2(0.52, -0.92), belly: 0.98, chest: 0.52, head: 0.55, jaw: 0.35, arms: [arm(1.32, 0.90, 0.35), arm(1.44, 0.98, 0.25)] }, Urge::Flow(1.7, 1.7, 0.62)),
            _ => (calm, Urge::Flow(1.5, 1.4, 0.65)),
        }
    }

    /// How close a fist is to the chest while it drums: 1 hits it.
    fn drum(&self, i: usize) -> f32 {
        let beat = self.beat() + if i == NEAR { 0.0 } else { 0.5 };
        0.5 + 0.5 * (beat * 2.0 * PI).cos()
    }

    fn beat(&self) -> f32 {
        let t = (self.b.since - 0.30).max(0.0);
        2.5 * t + 0.10 * noise1(self.b.time * 1.7)
    }

    /// Hands walk on the ground, or let go of it.
    fn walk_on_hands(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        let (at, v, side, size) = (self.b.at.x, self.b.speed, self.b.side.x, self.b.size);
        self.paws.step(s.dt, at, v, side, size);
        for i in 0..2 {
            // The gait counts the far hand first.
            let paw = self.paws.feet[1 - i];
            if !self.carries(i) {
                self.grip[i] = 0.0;
                self.b.holds[i] = None;
                continue;
            }
            if self.grip[i] == 0.0 {
                self.from[i] = self.b.point(ARM[i] + 2, 0.0, 0.0);
            }
            let before = self.grip[i];
            self.grip[i] = (before + s.dt / 0.30).min(1.0);
            let up = 6.75 * paw.air * paw.air * (1.0 - paw.air) * (0.18 + 0.03 * v.abs()) * size;
            let goal = vec2(paw.x, s.land.y(paw.x) + WRIST * size + up);
            let k = self.grip[i] * self.grip[i];
            self.b.holds[i] = Some(self.from[i] + (goal - self.from[i]) * k);
            let falls = before < 1.0 && self.grip[i] >= 1.0;
            if falls || self.paws.hit[1 - i] {
                let k = if falls { 1.3 } else { 0.5 + 0.08 * v.abs() };
                self.b.sag.v -= 0.4 * k;
                self.crumbs.throw(rng, vec2(paw.x, goal.y - WRIST * size), self.b.z + 0.25, Burst { many: (6.0 * k) as usize, size: 0.06 * size, way: vec2(0.3 * v.signum(), 1.3 * k), wild: 1.5 * k, colors: self.soil, light: 0.0, shape: Shape::Shred });
            }
        }
    }
}

impl Beast for Yeti {
    fn at(&self) -> Vec2 {
        self.b.at
    }

    fn put(&mut self, at: Vec2) {
        let by = at - self.b.at;
        self.b.put(at);
        for f in &mut self.paws.feet {
            f.x += by.x;
        }
        self.from = self.from.map(|p| p + by);
        self.fur.shift(by);
    }

    fn face(&mut self, side: f32) {
        self.b.face(side);
    }

    fn depth(&mut self, z: f32) {
        self.b.z = z;
    }

    fn size(&self) -> [f32; 2] {
        [1.2 * self.b.size, 3.4 * self.b.size]
    }

    fn tell(&mut self, deed: Deed) {
        self.b.tell(deed);
        self.thud = false;
    }

    fn deed(&self) -> Deed {
        self.b.deed
    }

    fn landed(&self) -> bool {
        self.b.landed
    }

    fn mouth(&self) -> Vec2 {
        self.b.point(HEAD, 0.56, -0.10)
    }

    fn breath(&self) -> f32 {
        match self.b.deed {
            Deed::Breathe { .. } => smoothstep(0.42, 0.62, self.b.since) * (0.88 + 0.12 * noise1(self.b.time * 8.0)),
            _ => 0.0,
        }
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        let (dt, size) = (s.dt, self.b.size);
        self.b.tick(dt, [1.5, 0.95, 1.7]);
        let t = self.b.since;
        // A long step forward catches the leap, a hit throws it one back.
        let home = match self.b.deed {
            Deed::Blow if t < 0.95 => [1.02, -0.42],
            Deed::WindUp => [0.20, -0.50],
            Deed::Hurt => [0.05, -0.66],
            _ => [BONES.apart, -BONES.apart],
        };
        self.b.gait.home = home;
        self.walk_on_hands(s, rng);
        let (pose, urge) = self.pose(s);
        self.b.step(s, &pose, urge);
        let way = self.b.way();
        let tuft = |many: usize, way: Vec2, wild: f32| Burst { many, size: 0.10 * size, way, wild, colors: self.tufts, light: 0.0, shape: Shape::Feather };
        if self.b.landed {
            let at = self.b.point(ARM[NEAR] + 2, 0.1, -0.4);
            self.crumbs.throw(rng, at, self.b.z + 0.2, tuft(8, vec2(3.0 * way, -1.0), 2.5));
        }
        if self.b.deed == Deed::Hurt && t <= dt * 1.5 {
            let at = self.b.point(CHEST, 0.5, 0.5);
            self.crumbs.throw(rng, at, self.b.z + 0.2, tuft(18, vec2(-2.0 * way, 1.6), 3.4));
        }
        if self.b.deed == Deed::Roar && t > 0.3 && t < 1.45 {
            let beats = (self.beat() * 2.0) as i32;
            if beats != self.beats {
                self.beats = beats;
                self.b.sag.v -= 0.5;
                let at = self.b.point(CHEST, 0.5, 0.35);
                self.crumbs.throw(rng, at, self.b.z + 0.2, tuft(3, vec2(1.0 * way, 0.8), 1.6));
            }
        }
        if self.b.deed == Deed::Fall && !self.thud && t > 0.86 {
            self.thud = true;
            self.b.sag.v -= 1.2;
            for x in [0.3, 1.0, 1.7, 2.3] {
                let p = self.b.there(vec2(x, 0.0));
                let at = vec2(p.x, s.land.y(p.x));
                self.crumbs.throw(rng, at, self.b.z + 0.2, Burst { many: 6, size: 0.07 * size, way: vec2(0.0, 1.8), wild: 2.0, colors: self.soil, light: 0.0, shape: Shape::Shred });
                self.crumbs.throw(rng, at, self.b.z + 0.1, tuft(3, vec2(0.0, 1.6), 1.6));
            }
        }
        for i in 0..2 {
            if self.b.gait.hit[i] {
                let x = self.b.gait.feet[i].x;
                let k = 0.6 + 0.12 * self.b.speed.abs();
                self.crumbs.throw(rng, vec2(x, s.land.y(x)), self.b.z + 0.2, Burst { many: (6.0 * k) as usize, size: 0.06 * size, way: vec2(0.0, 1.2 * k), wild: 1.5 * k, colors: self.soil, light: 0.0, shape: Shape::Shred });
            }
        }
        let breath = self.breath();
        if breath > 0.2 && rng.rate(34.0 * breath, dt) {
            // A little of the cold comes out by itself.
            let a = self.mouth();
            let d = if let Deed::Breathe { at } = self.b.deed { (at - a).normalized() } else { vec2(way, 0.0) };
            self.crumbs.throw(rng, a, self.b.z + 0.1, Burst { many: 1, size: 0.13 * size, way: d * 9.0, wild: 1.6, colors: [[0.95, 0.98, 1.0], [0.78, 0.90, 1.0]], light: 0.25, shape: Shape::Flake });
        }
        self.fur.step(s, &self.b.places, vec2(-0.9 * self.b.speed, 0.0));
        self.crumbs.step(dt, s.land);
    }

    fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>) {
        self.b.body.draw(film, &self.b.places, tone, cut);
        self.fur.draw(film, self.b.z, self.b.size, tone, cut);
        if cut.is_none() && !matches!(self.b.deed, Deed::Rest | Deed::Fall) {
            let e = self.b.point(HEAD, 0.34, 0.10);
            film.glows.push(Glow::new(Air::Halo, v3(e.x, e.y, self.b.z + 0.3), 0.30 * self.b.size, self.eye.map(|c| c * 0.30)));
        }
        self.crumbs.draw(film);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tale::saga::air::Scheme;

    #[test]
    fn every_yeti_can_be_cut_and_stays_inside_its_budget() {
        for (i, s) in [Scheme::Ember, Scheme::Blood, Scheme::Violet, Scheme::Rust, Scheme::Frost, Scheme::Gilded, Scheme::Wild, Scheme::Moss, Scheme::Bone].into_iter().enumerate() {
            let y = Yeti::new(&s.hues(), &mut Rng::new(0.1 * i as f32, 3), 1.0);
            let corners: usize = y.b.body.sheets.iter().map(|s| s.model.corners.len()).sum();
            assert!(corners < 12_000, "{s:?}: {corners}");
            assert!(y.b.body.sheets.iter().all(|s| s.model.corners.iter().all(|c| c.at.iter().all(|v| v.is_finite()))));
        }
    }
}
