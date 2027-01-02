//! Wolves that hunt, and the shaggy dog that goes along with him to the end. Both have the same bones;
//! their paper and their manners are different.

use std::f32::consts::TAU;
use std::sync::Arc;

use egui::vec2;

use super::Deed;
use super::gait::{Build, CHEST, EAR, FAR_EAR, Fourfoot, HEAD, JAW, LEGS, NECK, Nature, Now, Pose, RUMP, Strand, Walker, bone, coat, fallen, locks, shaggy};
use crate::progress_bar::scene::rng::{Rng, lerp, mix_rgb, smoothstep};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::paper::{Desk, Line, Model, Paint, Stuff, hex, limb, poly};
use crate::tale::saga::props::ink;

/// A wolf is 1 m high at the shoulder.
fn build(rng: &mut Rng) -> Build {
    Build {
        waist: vec2(-0.06, 0.80),
        blade: vec2(0.25, 0.86),
        hip: vec2(-0.36, 0.79),
        neck: vec2(0.33, 0.84),
        head: vec2(0.18, 0.19),
        jaw: vec2(0.045, -0.055),
        ears: [vec2(-0.03, 0.115), vec2(0.035, 0.12)],
        fore: [0.20, 0.26, 0.29, 0.165],
        hind: [0.32, 0.345, 0.225],
        sole: 0.04,
        slant: [0.22, 0.10, 0.04],
        home: [0.27, -0.38],
        stride: 0.70,
        trot: 1.9,
        gallop: 4.3,
        beat: [0.50, 0.60, 0.0, 0.10],
        lift: [0.11, 0.24],
        fold: [1.35, 0.85],
        push: 9.0,
        turn: 2.0,
        bounce: rng.range(0.70, 0.85),
        supple: 0.62,
        nod: 0.9,
        lie: [0.41, 0.30],
    }
}

/// Four kinds of paper, from the darkest to the palest.
struct Hide {
    dark: Paint,
    mid: Paint,
    light: Paint,
    pale: Paint,
}

const BONE: u32 = 0xEFE6D2;

fn blend(a: Paint, b: Paint, k: f32) -> Paint {
    Paint::new(mix_rgb(a.top, b.top, k))
}

fn grey_hide(hues: &Hues, rng: &mut Rng) -> Hide {
    let (night, stone) = (ink(hues, Hue::Front), ink(hues, Hue::Stone2));
    let tone = rng.signed() * 0.07;
    let cut = |k: f32, up: f32| blend(night, stone, k).shade(up + tone);
    Hide { dark: cut(0.16, 0.02), mid: cut(0.48, 0.0), light: cut(0.85, 0.08), pale: cut(1.0, 0.42) }
}

fn dog_hide(hues: &Hues) -> Hide {
    let (wood, stone) = (ink(hues, Hue::Trunk), ink(hues, Hue::Stone));
    let straw = Paint::new(mix_rgb(stone.top, hex(0xC9B28C), 0.45));
    Hide { dark: blend(wood, straw, 0.22), mid: blend(wood, straw, 0.55), light: blend(wood, straw, 0.88), pale: straw.shade(0.36) }
}

/// Paper of the trunk, the neck and the tail; `hair` is how long the fur is.
fn trunk(fox: &mut Fourfoot, hide: &Hide, hair: f32, rng: &mut Rng) {
    let up = |p: Paint| p.tilt(-0.10, 0.34);
    let under = |p: Paint| p.tilt(0.05, -0.22);
    let mut d = Desk::new(0.009);
    let top = poly(&[(-0.20, 0.10), (-0.05, 0.125), (0.10, 0.16), (0.26, 0.19), (0.40, 0.17), (0.51, 0.05)]);
    let low = poly(&[(-0.20, -0.20), (-0.05, -0.25), (0.10, -0.33), (0.26, -0.37), (0.40, -0.31), (0.52, -0.13)]);
    coat(&mut d, &top, &low, &[(1.0, under(hide.dark)), (0.76, hide.mid), (0.50, up(hide.light)), (0.27, up(hide.dark))], 0.022, hair, rng);
    fox.body.sheet(CHEST, 0.0, d);

    let mut d = Desk::new(0.009);
    let top = poly(&[(-0.49, -0.03), (-0.43, 0.085), (-0.32, 0.14), (-0.16, 0.15), (0.0, 0.14), (0.13, 0.13)]);
    let low = poly(&[(-0.49, -0.06), (-0.42, -0.18), (-0.30, -0.24), (-0.16, -0.22), (0.0, -0.22), (0.13, -0.24)]);
    coat(&mut d, &top, &low, &[(1.0, under(hide.dark)), (0.72, hide.mid), (0.42, up(hide.dark))], 0.022, hair, rng);
    fox.body.sheet(RUMP, -0.035, d);

    let mut d = Desk::new(0.009);
    let top = poly(&[(-0.30, 0.06), (-0.17, 0.17), (-0.03, 0.26), (0.09, 0.31), (0.18, 0.30)]);
    let low = poly(&[(-0.12, -0.34), (0.03, -0.32), (0.14, -0.20), (0.21, -0.05), (0.25, 0.09)]);
    let long = hair * 1.35;
    coat(&mut d, &top, &low, &[(1.0, under(hide.mid)), (0.78, hide.light), (0.54, up(hide.mid)), (0.30, up(hide.dark))], 0.02, long, rng);
    fox.body.sheet(NECK, 0.105, d);
}

/// Bushy, combed to its end. It goes from x = 0 to 1 and is one unit wide.
fn brush(hide: &Hide, rng: &mut Rng) -> Arc<Model> {
    let mut d = Desk::new(0.03);
    for (i, (w, p)) in [(0.40, hide.dark), (0.24, hide.mid)].into_iter().enumerate() {
        let below = poly(&[(0.0, -w * 0.7), (0.35, -w), (0.72, -w), (0.96, -w * 0.5)]);
        let above = poly(&[(0.96, w * 0.5), (0.72, w), (0.35, w), (0.0, w * 0.7)]);
        let mut l = locks(&below, 0.085, 0.24, vec2(0.10, 0.0), rng);
        l.push(vec2(1.06, 0.0));
        l.extend(locks(&above, 0.085, 0.24, vec2(0.10, 0.0), rng));
        d.lay(&l, 0.02 * i as f32, p);
    }
    d.done()
}

/// The four legs; those on the far side are cut from the same sheets.
fn legs(fox: &mut Fourfoot, hide: &Hide, hair: f32, rng: &mut Rng) {
    let comb = vec2(-0.45, -0.60) * hair;
    let shoulder = {
        let mut d = Desk::new(0.008);
        let l = poly(&[(-0.13, 0.02), (-0.10, -0.12), (-0.02, -0.25), (0.08, -0.27), (0.14, -0.16), (0.12, 0.0), (0.05, 0.08), (-0.06, 0.09)]);
        d.lay(&shaggy(&l, 0, 4, hair * 0.6, hair * 0.8, comb, rng), 0.0, hide.mid.tilt(-0.1, 0.05));
        let l = poly(&[(-0.09, 0.02), (-0.06, -0.10), (0.02, -0.19), (0.09, -0.12), (0.08, 0.01), (0.02, 0.05)]);
        d.lay(&shaggy(&l, 0, 3, hair * 0.6, hair * 0.7, comb, rng), 0.016, hide.light.tilt(-0.1, 0.30));
        d.done()
    };
    let arm = bone(limb(0.25, 0.18, 0.155, 0.105), hide.mid, hide.light, hair * 0.75, 0.008, rng);
    let shin = bone(limb(0.28, 0.108, 0.100, 0.074), hide.mid, hide.light, hair * 0.55, 0.008, rng);
    let hand = bone(limb(0.16, 0.080, 0.074, 0.070), hide.mid, hide.pale, 0.0, 0.007, rng);
    let thigh = bone(limb(0.32, 0.29, 0.27, 0.15), hide.mid, hide.light, hair * 1.0, 0.008, rng);
    let shank = bone(limb(0.34, 0.155, 0.125, 0.076), hide.mid, hide.light, hair * 0.75, 0.008, rng);
    let foot = bone(limb(0.22, 0.086, 0.068, 0.066), hide.mid, hide.pale, hair * 0.25, 0.007, rng);
    let paw = {
        let mut d = Desk::new(0.007);
        let claw = Paint::new(hex(0x1B1718));
        for x in [0.05, 0.09, 0.128] {
            d.lay(&poly(&[(x - 0.022, -0.010), (x + 0.014, -0.006), (x + 0.050, -0.044), (x - 0.008, -0.036)]), 0.018, claw);
        }
        d.lay(&poly(&[(-0.055, -0.037), (0.120, -0.039), (0.145, -0.016), (0.112, 0.020), (0.045, 0.044), (-0.035, 0.046), (-0.064, 0.0)]), 0.0, hide.mid);
        d.lay(&poly(&[(-0.02, -0.020), (0.100, -0.022), (0.092, 0.010), (0.035, 0.028), (-0.02, 0.028)]), 0.012, hide.pale.tilt(0.1, 0.3));
        d.done()
    };
    let b = &mut fox.body;
    let fore = [arm, shin, hand, Arc::clone(&paw)];
    let hind = [thigh, shank, foot, paw];
    b.add(LEGS[0], 0.075, shoulder);
    for (i, (m, z)) in fore.iter().zip([0.066, 0.056, 0.05, 0.058]).enumerate() {
        b.add(LEGS[0] + 1 + i, z, Arc::clone(m));
        b.far(LEGS[1] + 1 + i, z - 0.165, Arc::clone(m));
    }
    for (i, (m, z)) in hind.iter().zip([0.045, 0.036, 0.03, 0.04]).enumerate() {
        b.add(LEGS[2] + i, z, Arc::clone(m));
        b.far(LEGS[3] + i, z - 0.15, Arc::clone(m));
    }
}

/// A row of small teeth from `a` to `b`, `deep` long; negative points down.
fn fangs(a: egui::Vec2, b: egui::Vec2, n: usize, deep: f32) -> Line {
    let mut l = vec![a];
    for i in 0..n {
        let (s, e) = ((i as f32 + 0.5) / n as f32, (i as f32 + 1.0) / n as f32);
        l.push(a + (b - a) * s + vec2(0.004, deep * if i % 2 == 0 { 1.0 } else { 0.62 }));
        l.push(a + (b - a) * e);
    }
    l.push((a + b) * 0.5 - vec2(0.0, deep.signum() * 0.012));
    l
}

fn wolf_head(fox: &mut Fourfoot, hues: &Hues, hide: &Hide, hair: f32, rng: &mut Rng) {
    let bone = Paint::new(hex(BONE));
    let night = Paint::new(hex(0x141114));
    let comb = vec2(-0.75, -0.35) * hair;
    let mut d = Desk::new(0.007);
    // Long fur on the cheeks, then the skull with the upper jaw.
    let ruff = poly(&[(-0.16, 0.06), (-0.14, -0.07), (-0.06, -0.135), (0.035, -0.115), (0.07, -0.03), (0.02, 0.10), (-0.08, 0.13)]);
    d.lay(&shaggy(&ruff, 0, 4, 0.042, hair * 0.95, comb, rng), -0.012, hide.light);
    d.lay(&fangs(vec2(0.09, -0.050), vec2(0.262, -0.044), 6, -0.034), -0.006, bone);
    d.lay(&poly(&[(0.268, -0.046), (0.303, -0.040), (0.290, -0.122)]), -0.004, bone);
    let skull = poly(&[
        (-0.09, -0.075), (0.04, -0.072), (0.13, -0.064), (0.22, -0.055), (0.300, -0.050), (0.345, -0.030), (0.360, 0.000), (0.350, 0.030), (0.290, 0.050), (0.215, 0.064), (0.172, 0.090), (0.130, 0.132),
        (0.055, 0.160), (-0.030, 0.157), (-0.095, 0.107), (-0.125, 0.02),
    ]);
    d.lay(&skull, 0.0, hide.mid.tilt(0.05, 0.0));
    d.lay(&poly(&[(0.075, -0.058), (0.20, -0.046), (0.305, -0.038), (0.322, -0.012), (0.255, 0.010), (0.185, 0.006), (0.115, -0.018)]), 0.012, hide.pale.tilt(0.12, -0.12));
    let scruff = poly(&[(-0.12, 0.05), (-0.09, -0.03), (0.0, -0.06), (0.07, -0.02), (0.075, 0.045), (0.02, 0.095), (-0.06, 0.12)]);
    d.lay(&shaggy(&scruff, 0, 3, 0.034, hair * 0.65, comb * 0.7, rng), 0.022, hide.light.tilt(-0.1, 0.1));
    // The eye is a slit under a heavy brow.
    d.lay(&poly(&[(0.070, 0.044), (0.160, 0.040), (0.152, 0.084), (0.075, 0.088)]), 0.030, night);
    d.lay(&poly(&[(0.084, 0.052), (0.150, 0.046), (0.124, 0.075)]), 0.036, ink(hues, Hue::Fire).glow(1.0));
    d.lay(
        &poly(&[
            (0.02, 0.092), (0.090, 0.086), (0.160, 0.058), (0.225, 0.040), (0.318, 0.018), (0.345, 0.034), (0.290, 0.055), (0.217, 0.069), (0.175, 0.096), (0.132, 0.138), (0.055, 0.166), (-0.030, 0.163), (-0.085, 0.120),
        ]),
        0.044,
        hide.dark.tilt(0.1, 0.35),
    );
    d.lay(&poly(&[(0.316, 0.000), (0.356, -0.014), (0.374, 0.012), (0.356, 0.040), (0.316, 0.032)]), 0.050, night);
    fox.body.sheet(HEAD, 0.20, d);

    let mut d = Desk::new(0.006);
    d.lay(&poly(&[(0.0, -0.01), (0.22, -0.01), (0.19, 0.050), (0.06, 0.064)]), -0.022, Paint::new(hex(0x7E1218)));
    d.lay(&fangs(vec2(0.21, 0.0), vec2(0.06, 0.006), 5, 0.028), -0.008, bone);
    d.lay(&poly(&[(0.218, -0.004), (0.248, 0.0), (0.241, 0.064)]), -0.006, bone);
    d.lay(&poly(&[(-0.04, 0.0), (0.04, -0.060), (0.15, -0.062), (0.236, -0.040), (0.258, -0.004), (0.18, 0.0), (0.06, 0.010), (-0.02, 0.03)]), 0.0, hide.mid.tilt(0.0, -0.2));
    fox.body.sheet(JAW, 0.19, d);
    ear(fox, hide, 1.0, rng);
}

/// Ears like blades; `long` stretches them.
fn ear(fox: &mut Fourfoot, hide: &Hide, long: f32, rng: &mut Rng) {
    let mut d = Desk::new(0.006);
    let tip = 0.215 * long * rng.range(0.92, 1.08);
    d.lay(&poly(&[(-0.05, -0.03), (0.05, -0.03), (0.035, tip * 0.45), (-0.03, tip), (-0.058, tip * 0.45)]), 0.0, hide.dark.tilt(-0.2, 0.1));
    d.lay(&poly(&[(-0.022, -0.01), (0.034, -0.012), (0.022, tip * 0.40), (-0.022, tip * 0.80)]), 0.012, hide.light.tilt(0.3, 0.0));
    let m = d.done();
    fox.body.add(EAR, 0.215, Arc::clone(&m));
    fox.body.far(FAR_EAR, 0.17, m);
}

pub fn wolf(hues: &Hues, rng: &mut Rng, size: f32) -> Fourfoot {
    let hide = grey_hide(hues, rng);
    let hair = rng.range(0.075, 0.105);
    let build = build(rng);
    let body = Walker::bones(&build);
    let walk = Walker::new(build, size * rng.range(0.93, 1.09), rng);
    let mut w = Fourfoot::new(body, walk, Box::new(Hunter::default()), rng);
    legs(&mut w, &hide, hair, rng);
    trunk(&mut w, &hide, hair, rng);
    wolf_head(&mut w, hues, &hide, hair, rng);
    let tail = brush(&hide, rng);
    w.hair.push(Strand::new(tail, RUMP, vec2(-0.45, 0.02), 0.56, 7, [0.10, 0.20, 0.07], -0.055));
    w.muzzle = vec2(0.33, -0.05);
    w.room = [0.95, 1.12];
    w
}

#[derive(Default)]
struct Hunter {
    back: bool,
}

/// How far a wolf leaps when it bites.
const LEAP: f32 = 1.15;

/// The muzzle lies on the ground. The neck turns no further than it must, or its scruff stands up.
fn lies(t: f32, walk: &Walker) -> Pose {
    let soft = smoothstep(0.1, 0.5, t);
    Pose { fore: -0.05 * soft, neck: -0.30 - 0.75 * soft, head: 0.05 - 0.65 * soft, jaw: 0.24, ..fallen(t, &walk.build) }
}

/// How wolf and dog hold themselves while they go somewhere: the faster, the longer and lower.
fn travelling(now: &Now, walk: &Walker, calm: Pose) -> Pose {
    let gait = walk.gait();
    let (k, run) = (smoothstep(0.15, 0.9, gait), walk.run);
    let mix = |a: f32, b: f32| lerp(a, b, k);
    Pose {
        fore: mix(calm.fore, -0.02 - 0.055 * run),
        hind: mix(calm.hind, -0.02 - 0.035 * run),
        neck: mix(calm.neck, lerp(-0.34, -0.66, run) + 0.05 * now.drift(1.0, 0.8)),
        head: mix(calm.head, lerp(-0.10, -0.02, run) + 0.06 * now.drift(2.0, 1.1)),
        jaw: mix(calm.jaw, 0.05 + 0.20 * run + 0.05 * now.breath * run),
        ears: mix(calm.ears, 0.10 + 0.50 * run + 0.10 * now.drift(3.0, 1.6)),
        feet: [0.0, 0.0],
        brisk: 2.4,
        ..calm
    }
}

impl Nature for Hunter {
    fn lasts(&self) -> [f32; 3] {
        [1.05, 0.75, 1.7]
    }

    fn begin(&mut self, deed: Deed, walk: &mut Walker, rng: &mut Rng) {
        match deed {
            Deed::Blow => {
                self.back = false;
                walk.hop(LEAP, 0.24);
            }
            Deed::Hurt => walk.hop(-0.30 * rng.range(0.8, 1.2), 0.20),
            _ => {}
        }
    }

    fn act(&mut self, now: &Now, walk: &mut Walker) {
        if now.deed == Deed::Blow && !self.back && now.since > 0.50 {
            self.back = true;
            walk.hop(-LEAP, 0.36);
        }
    }

    fn pose(&mut self, now: &Now, walk: &Walker) -> Pose {
        let t = now.since;
        let shiver = |n: f32| now.drift(n, 17.0);
        // It sniffs, it listens, it stares: something else every few seconds.
        let [a, b, c, e] = now.whim;
        let (look, nose) = if a > 0.55 { (0.22, 0.10) } else if a < -0.55 { (-1.05, -0.35) } else { (-0.28 + 0.12 * b, -0.06 + 0.10 * c) };
        let calm = Pose {
            fore: 0.007 * now.breath + 0.012 * now.drift(4.0, 0.5),
            hind: -0.004 * now.breath + 0.012 * now.drift(5.0, 0.4),
            ahead: 0.035 * b + 0.015 * now.drift(6.0, 0.35),
            arch: 0.020 * now.breath,
            neck: look + 0.04 * now.drift(7.0, 0.6) + 0.012 * now.breath,
            head: nose + 0.05 * now.drift(8.0, 0.9),
            jaw: 0.05 + 0.03 * now.breath,
            ears: if e > 0.3 { 0.45 } else { 0.0 } + 0.12 * now.drift(9.0, 2.0),
            brisk: 1.5,
            ..Pose::default()
        };
        match now.deed {
            Deed::Stand | Deed::Go { .. } | Deed::Fly { .. } => travelling(now, walk, calm),
            Deed::WindUp | Deed::Breathe { .. } => {
                let deep = smoothstep(0.0, 0.45, t);
                Pose {
                    fore: -0.20 * deep + 0.007 * shiver(1.0) - 0.02 * now.breath,
                    hind: -0.07 * deep + 0.006 * shiver(2.0),
                    ahead: -0.13 * deep + 0.02 * now.drift(3.0, 1.2),
                    arch: -0.20 + 0.02 * shiver(5.0),
                    neck: -0.72 + 0.025 * shiver(3.0) + 0.05 * now.drift(4.0, 1.4),
                    head: 0.10 + 0.03 * shiver(4.0) + 0.05 * now.drift(5.0, 1.1),
                    jaw: 0.30 + 0.06 * shiver(6.0) + 0.10 * now.drift(6.0, 2.2),
                    ears: 1.0,
                    feet: [0.10, -0.05],
                    brisk: 2.9,
                    damp: 0.7,
                    ..Pose::default()
                }
            }
            Deed::Blow => {
                if t < 0.12 {
                    Pose { fore: 0.16, hind: 0.02, ahead: 0.16, rear: 0.12, arch: 0.30, neck: -0.70, head: 0.22, jaw: 1.10, ears: 1.0, brisk: 8.5, ..Pose::default() }
                } else if t < 0.27 {
                    Pose { fore: -0.12, hind: 0.03, ahead: 0.14, neck: -0.98, head: -0.28, jaw: 0.02, ears: 1.0, brisk: 7.5, ..Pose::default() }
                } else if t < 0.52 {
                    // It tears at what it has got hold of.
                    let tug = ((t - 0.27) * TAU * 4.4).sin();
                    Pose { fore: -0.10 + 0.03 * tug, hind: -0.05, ahead: -0.04 - 0.05 * tug, neck: -0.80 + 0.16 * tug, head: -0.10 + 0.30 * tug, jaw: 0.04, ears: 1.0, brisk: 5.0, ..Pose::default() }
                } else {
                    let k = smoothstep(0.80, 1.0, t);
                    Pose { fore: lerp(0.05, -0.08, k), hind: lerp(-0.05, -0.02, k), neck: -0.55, head: 0.0, jaw: 0.22, ears: 0.8, arch: -0.10, brisk: 4.0, ..Pose::default() }
                }
            }
            Deed::Hurt => {
                if t < 0.17 {
                    Pose { fore: -0.09, hind: -0.05, ahead: -0.10, arch: -0.40, neck: 0.30, head: 0.75, jaw: 0.70, ears: 1.1, brisk: 7.5, ..Pose::default() }
                } else {
                    Pose { fore: -0.10, hind: -0.05, ahead: -0.06, arch: -0.18, neck: -0.55, head: -0.25, jaw: 0.18, ears: 0.9, brisk: 3.0, damp: 0.5, ..Pose::default() }
                }
            }
            Deed::Roar => {
                let up = smoothstep(0.0, 0.3, t) * (1.0 - smoothstep(1.4, 1.7, t));
                Pose {
                    fore: 0.03 * up,
                    hind: -0.05 * up,
                    ahead: -0.05 * up,
                    neck: lerp(calm.neck, 0.42 + 0.03 * now.drift(1.0, 3.0), up),
                    head: lerp(calm.head, 0.95 + 0.05 * now.drift(2.0, 2.6), up),
                    jaw: 0.42 * smoothstep(0.18, 0.4, t) * up + 0.03 * shiver(3.0),
                    ears: 0.9 * up,
                    brisk: 2.6,
                    ..calm
                }
            }
            Deed::Rest => Pose {
                fore: -0.43 + 0.010 * now.breath,
                hind: -0.43 + 0.006 * now.breath,
                ahead: 0.0,
                neck: if a > 0.4 { -0.45 } else { -1.10 } + 0.015 * now.breath,
                head: if a > 0.4 { 0.05 + 0.1 * b } else { 0.02 },
                ears: 0.25 + if e > 0.5 { 0.5 } else { 0.0 },
                heel: 1.0,
                feet: [0.30, 0.20],
                brisk: 1.2,
                damp: 0.85,
                ..Pose::default()
            },
            Deed::Fall => lies(t, walk),
        }
    }

    fn comb(&mut self, now: &Now, walk: &Walker, hair: &mut [Strand]) {
        let Some(tail) = hair.first_mut() else { return };
        let k = (walk.gait() / 2.6).min(1.0);
        let (x, y, stiff) = match now.deed {
            Deed::WindUp | Deed::Breathe { .. } => (-1.0, -0.12, 170.0),
            Deed::Blow => (-1.0, 0.25, 120.0),
            Deed::Hurt => (-0.15, -1.0, 120.0),
            Deed::Fall => (-0.9, -0.3, 0.0),
            Deed::Rest => (-0.8, -0.5, 30.0),
            _ => (-0.55 - 0.45 * k, -0.85 + 0.75 * k + 0.12 * now.drift(11.0, 0.8), 55.0 + 40.0 * k),
        };
        tail.rest = vec2(x, y);
        tail.stiff = stiff;
    }
}

// ============================================================================
// The dog
// ============================================================================

fn dog_head(dog: &mut Fourfoot, hues: &Hues, hide: &Hide, hair: f32, rng: &mut Rng) {
    let night = Paint::new(hex(0x171314));
    let mut d = Desk::new(0.007);
    let ruff = poly(&[(-0.15, 0.04), (-0.11, -0.09), (-0.03, -0.13), (0.06, -0.10), (0.09, -0.02), (0.02, 0.09), (-0.08, 0.11)]);
    d.lay(&shaggy(&ruff, 0, 4, 0.045, hair, vec2(-0.7, -0.4) * hair, rng), -0.012, hide.mid);
    d.lay(&poly(&[(0.318, -0.028), (0.342, -0.024), (0.332, -0.066)]), -0.004, Paint::new(hex(BONE)));
    let skull = poly(&[
        (-0.10, -0.07), (0.05, -0.060), (0.16, -0.050), (0.29, -0.044), (0.40, -0.036), (0.425, -0.010), (0.42, 0.026), (0.38, 0.044), (0.29, 0.052), (0.20, 0.062), (0.16, 0.095), (0.09, 0.130),
        (0.0, 0.140), (-0.08, 0.105), (-0.12, 0.03),
    ]);
    d.lay(&skull, 0.0, hide.mid);
    // A moustache of coarse hair along the whole muzzle.
    let lip = poly(&[(0.10, -0.020), (0.22, -0.030), (0.33, -0.026), (0.405, -0.012), (0.36, 0.026), (0.22, 0.034), (0.12, 0.024)]);
    d.lay(&shaggy(&lip, 0, 3, 0.030, 0.030, vec2(-0.075, -0.018), rng), 0.014, hide.light.shade(0.10).tilt(0.1, 0.0));
    d.lay(&poly(&[(0.090, 0.046), (0.160, 0.050), (0.150, 0.084), (0.092, 0.080)]), 0.016, night);
    d.lay(&poly(&[(0.104, 0.054), (0.150, 0.054), (0.134, 0.074)]), 0.022, ink(hues, Hue::Fire).glow(0.7));
    // Brows that hang over the eyes.
    let brow = poly(&[(0.05, 0.100), (0.12, 0.094), (0.20, 0.070), (0.215, 0.080), (0.16, 0.112), (0.09, 0.146), (0.0, 0.154), (-0.05, 0.12)]);
    d.lay(&shaggy(&brow, 0, 2, 0.036, 0.024, vec2(0.022, 0.0), rng), 0.032, hide.light.tilt(0.1, 0.35));
    d.lay(&poly(&[(0.385, -0.004), (0.425, -0.012), (0.435, 0.020), (0.408, 0.044), (0.378, 0.034)]), 0.040, night);
    dog.body.sheet(HEAD, 0.20, d);

    let mut d = Desk::new(0.006);
    d.lay(&poly(&[(0.02, -0.01), (0.27, -0.012), (0.31, 0.010), (0.24, 0.040), (0.06, 0.052)]), -0.022, Paint::new(hex(0xB4433F)));
    let beard = poly(&[(-0.03, -0.01), (0.07, -0.045), (0.19, -0.050), (0.300, -0.030), (0.315, 0.002), (0.20, 0.004), (0.06, 0.012), (-0.02, 0.03)]);
    d.lay(&shaggy(&beard, 0, 3, 0.040, 0.070, vec2(-0.050, -0.02), rng), 0.0, hide.light.tilt(0.0, -0.1));
    dog.body.sheet(JAW, 0.19, d);

    // One ear is whole and hangs over, the other one was torn in some fight.
    let mut d = Desk::new(0.006);
    d.lay(&poly(&[(-0.045, -0.02), (0.045, -0.02), (0.05, 0.05), (0.01, 0.10), (-0.05, 0.085)]), 0.0, hide.dark);
    d.lay(&shaggy(&poly(&[(-0.150, -0.045), (-0.075, -0.030), (-0.01, 0.055), (0.012, 0.098), (-0.045, 0.092), (-0.10, 0.045)]), 0, 1, 0.03, 0.03, vec2(-0.01, -0.02), rng), 0.016, hide.dark.shade(0.08).tilt(-0.2, 0.3));
    dog.body.far(FAR_EAR, 0.17, d.done());
    let mut d = Desk::new(0.006);
    d.lay(&poly(&[(-0.05, -0.03), (0.05, -0.03), (0.045, 0.060), (0.018, 0.078), (0.030, 0.112), (-0.006, 0.090), (-0.020, 0.150), (-0.036, 0.098), (-0.058, 0.108), (-0.062, 0.04)]), 0.0, hide.dark.tilt(-0.2, 0.1));
    d.lay(&poly(&[(-0.024, -0.01), (0.030, -0.012), (0.024, 0.050), (-0.020, 0.080)]), 0.012, hide.light.tilt(0.3, 0.0));
    dog.body.add(EAR, 0.215, d.done());
}

/// A red rag around its neck: a band with a knot, a torn corner that hangs down and two ends that fly.
fn kerchief(dog: &mut Fourfoot, rng: &mut Rng) {
    let red = Paint::new(hex(0xC01F24)).edge(hex(0xF08A78)).of(Stuff::Cloth);
    let mut d = Desk::new(0.007);
    d.lay(&poly(&[(-0.215, 0.12), (-0.165, 0.01), (-0.06, -0.10), (0.06, -0.16), (0.155, -0.165), (0.180, -0.085), (0.09, -0.055), (-0.02, 0.01), (-0.115, 0.10), (-0.160, 0.185)]), 0.0, red.tilt(0.0, 0.25));
    d.lay(&poly(&[(-0.135, 0.03), (-0.03, -0.075), (0.09, -0.125), (0.10, -0.105), (-0.01, -0.045), (-0.11, 0.06)]), 0.016, red.shade(-0.35));
    d.lay(&poly(&[(-0.225, 0.10), (-0.175, 0.075), (-0.135, 0.125), (-0.155, 0.185), (-0.215, 0.175)]), 0.022, red.shade(0.12));
    dog.body.sheet(NECK, 0.182, d);
    let mut d = Desk::new(0.03);
    let l = poly(&[(0.0, -0.5), (0.30, -0.46), (0.48, -0.26), (0.62, -0.32), (0.86, -0.10), (1.04, 0.02), (0.80, 0.16), (0.66, 0.36), (0.52, 0.22), (0.30, 0.44), (0.0, 0.5)]);
    d.lay(&l, 0.0, red.shade(-0.10));
    d.lay(&poly(&[(0.04, -0.34), (0.34, -0.26), (0.56, -0.10), (0.80, 0.0), (0.50, 0.12), (0.30, 0.26), (0.04, 0.32)]), 0.012, red.shade(0.06));
    dog.hair.push(Strand::new(d.done(), NECK, vec2(0.06, -0.10), 0.29, 5, [0.25, 0.20, 0.10], 0.186));
    for (k, long) in [(0.8, 0.24), (1.0, 0.32)] {
        let mut d = Desk::new(0.03);
        let n = rng.range(0.10, 0.25);
        d.lay(&poly(&[(0.0, -0.3), (0.5, -0.45), (0.95, -0.5), (0.86, -0.1), (1.02, n), (0.9, 0.5), (0.4, 0.42), (0.0, 0.3)]), 0.0, red.shade(0.06 - 0.16 * k));
        dog.hair.push(Strand::new(d.done(), NECK, vec2(-0.18, 0.12), long, 6, [0.05, 0.10, 0.13], 0.20 + 0.012 * k));
    }
}

pub fn dog(hues: &Hues, rng: &mut Rng, size: f32) -> Fourfoot {
    let hide = dog_hide(hues);
    let hair = 0.10;
    let build = Build { lift: [0.12, 0.25], supple: 0.60, ..build(rng) };
    let body = Walker::bones(&build);
    let walk = Walker::new(build, size * 0.85, rng);
    let mut w = Fourfoot::new(body, walk, Box::new(Friend), rng);
    legs(&mut w, &hide, hair, rng);
    trunk(&mut w, &hide, hair, rng);
    dog_head(&mut w, hues, &hide, hair, rng);
    let tail = brush(&hide, rng);
    w.hair.push(Strand::new(tail, RUMP, vec2(-0.45, 0.03), 0.60, 8, [0.08, 0.15, 0.06], -0.055));
    kerchief(&mut w, rng);
    w.muzzle = vec2(0.38, -0.03);
    w.room = [0.95, 1.15];
    w.lungs = 0.5;
    w
}

struct Friend;

impl Nature for Friend {
    fn lasts(&self) -> [f32; 3] {
        [0.95, 0.75, 1.35]
    }

    fn begin(&mut self, deed: Deed, walk: &mut Walker, rng: &mut Rng) {
        match deed {
            Deed::Blow => walk.hop(0.75, 0.24),
            Deed::Hurt => walk.hop(-0.28 * rng.range(0.8, 1.2), 0.20),
            _ => {}
        }
    }

    fn act(&mut self, now: &Now, walk: &mut Walker) {
        // Back to where it came from: a dog lets go sooner than a wolf.
        if now.deed == Deed::Blow && now.since > 0.42 && now.since < 0.46 && !walk.hops() {
            walk.hop(-0.75, 0.32);
        }
    }

    fn pose(&mut self, now: &Now, walk: &Walker) -> Pose {
        let t = now.since;
        let [a, b, c, e] = now.whim;
        let look = if a > 0.45 { 0.34 } else if a < -0.7 { -1.0 } else { 0.05 + 0.15 * b };
        let calm = Pose {
            fore: 0.008 * now.breath + 0.01 * now.drift(4.0, 0.6),
            hind: -0.004 * now.breath + 0.012 * now.drift(5.0, 0.5),
            ahead: 0.03 * b + 0.015 * now.drift(6.0, 0.4),
            arch: 0.02 * now.breath,
            neck: look + 0.05 * now.drift(7.0, 0.7),
            head: if a > 0.45 { 0.28 } else { 0.0 } + 0.14 * c + 0.05 * now.drift(8.0, 1.0),
            jaw: 0.16 + 0.07 * now.breath,
            ears: if e > 0.3 { -0.15 } else { 0.10 } + 0.15 * now.drift(9.0, 2.0),
            brisk: 1.8,
            ..Pose::default()
        };
        match now.deed {
            Deed::Stand | Deed::Go { .. } | Deed::Fly { .. } => {
                let p = travelling(now, walk, calm);
                let k = smoothstep(0.15, 0.9, walk.gait()) * (1.0 - walk.run);
                Pose { neck: p.neck + 0.26 * k, ..p }
            }
            Deed::WindUp | Deed::Breathe { .. } => Pose {
                fore: -0.16 + 0.006 * now.drift(1.0, 16.0),
                hind: -0.02,
                ahead: -0.09,
                arch: -0.14,
                neck: -0.55 + 0.04 * now.drift(2.0, 1.4),
                head: 0.06 + 0.03 * now.drift(3.0, 15.0),
                jaw: 0.22 + 0.06 * now.drift(4.0, 12.0),
                ears: 0.8,
                feet: [0.10, -0.03],
                brisk: 2.9,
                ..Pose::default()
            },
            Deed::Blow => {
                if t < 0.12 {
                    Pose { fore: 0.13, ahead: 0.14, rear: 0.10, arch: 0.25, neck: -0.60, head: 0.20, jaw: 1.0, ears: 0.9, brisk: 8.0, ..Pose::default() }
                } else if t < 0.44 {
                    let tug = ((t - 0.2) * TAU * 4.0).sin();
                    Pose { fore: -0.10, ahead: 0.02 - 0.04 * tug, neck: -0.85 + 0.10 * tug, head: -0.15 + 0.25 * tug, jaw: 0.03, ears: 0.9, brisk: 6.0, ..Pose::default() }
                } else {
                    Pose { neck: -0.30, head: 0.05, jaw: 0.25, ears: 0.5, brisk: 3.5, ..Pose::default() }
                }
            }
            Deed::Hurt => {
                if t < 0.17 {
                    Pose { fore: -0.09, hind: -0.07, ahead: -0.10, arch: -0.40, neck: 0.35, head: 0.70, jaw: 0.70, ears: 1.1, brisk: 7.5, ..Pose::default() }
                } else {
                    Pose { fore: -0.10, hind: -0.08, arch: -0.20, neck: -0.45, head: -0.30, jaw: 0.10, ears: 1.0, brisk: 3.0, damp: 0.5, ..Pose::default() }
                }
            }
            Deed::Roar => {
                // Three barks, never quite in time, and each one goes through the whole body.
                let odd = |n: f32| 0.05 * now.drift(n, 0.01);
                let bark = [0.05, 0.40 + odd(1.0), 0.78 + odd(2.0)].into_iter().map(|b| if t > b { (-(t - b) * 10.0).exp() * smoothstep(0.0, 0.03, t - b) } else { 0.0 }).fold(0.0, f32::max);
                Pose {
                    fore: 0.01 + 0.09 * bark,
                    hind: -0.03 - 0.03 * bark,
                    ahead: 0.06 * bark - 0.02,
                    neck: 0.12 + 0.16 * bark,
                    head: 0.10 + 0.34 * bark,
                    jaw: 0.08 + 0.95 * bark,
                    ears: 0.25 * bark,
                    feet: [0.04, 0.0],
                    brisk: 6.0,
                    damp: 0.6,
                    ..Pose::default()
                }
            }
            Deed::Rest => Pose {
                // It sits and looks up at him.
                fore: 0.01 + 0.008 * now.breath,
                hind: -0.45,
                ahead: 0.24,
                arch: -0.10 + 0.015 * now.breath,
                neck: 0.62 + 0.10 * b + 0.04 * now.drift(1.0, 0.7),
                head: if a > -0.3 { 0.42 } else { -0.05 } + 0.12 * c,
                jaw: 0.20 + 0.08 * now.breath,
                ears: 0.05 + 0.15 * now.drift(2.0, 1.5),
                heel: 1.0,
                feet: [0.02, 0.30],
                brisk: 1.7,
                damp: 0.85,
                ..Pose::default()
            },
            Deed::Fall => lies(t, walk),
        }
    }

    fn comb(&mut self, now: &Now, walk: &Walker, hair: &mut [Strand]) {
        let gait = walk.gait();
        let k = (gait / 2.6).min(1.0);
        // It wags when it stands with him, faster when the music is loud.
        let glad = match now.deed {
            Deed::Stand | Deed::Rest | Deed::Roar => 1.0,
            Deed::Go { .. } => 0.35 * (1.0 - walk.run),
            _ => 0.0,
        } * (0.55 + 0.45 * now.whim[3].abs());
        let beat = (now.time * TAU * 3.4 + 3.0 * now.drift(20.0, 0.8)).sin();
        let up = match now.deed {
            Deed::Hurt | Deed::Fall => -1.3,
            Deed::WindUp | Deed::Blow => 0.15,
            Deed::Rest => 0.10,
            _ => lerp(0.75, 0.25, k),
        } + 0.75 * glad * beat;
        for (i, h) in hair.iter_mut().enumerate() {
            if i == 0 {
                h.rest = vec2(-up.cos(), up.sin());
                h.stiff = if now.deed == Deed::Fall { 0.0 } else { 150.0 };
            } else if i == 1 {
                h.stiff = 0.0;
            } else {
                h.rest = vec2(-0.7, -0.7);
                h.stiff = 14.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Beast;
    use super::super::gait::trial;
    use super::*;

    #[test]
    fn wolves_and_dogs_can_be_cut_in_every_scheme() {
        trial::paper("wolf", |h, r| trial::sheets(&wolf(h, r, 1.0)));
        trial::paper("dog", |h, r| trial::sheets(&dog(h, r, 1.0)));
    }

    #[test]
    fn a_wolf_can_do_everything_on_a_steep_road() {
        trial::deeds("wolf", &mut wolf(&trial::hues(), &mut Rng::new(0.2, 1), 1.0));
    }

    #[test]
    fn a_dog_can_do_everything_on_a_steep_road() {
        trial::deeds("dog", &mut dog(&trial::hues(), &mut Rng::new(0.2, 1), 1.0));
    }

    #[test]
    fn paws_stand_still_while_they_carry() {
        trial::steps("wolf", || wolf(&trial::hues(), &mut Rng::new(0.4, 2), 1.0));
    }

    #[test]
    fn no_two_wolves_of_a_pack_are_alike() {
        let mut rng = Rng::new(0.6, 1);
        let pack: Vec<Fourfoot> = (0..5).map(|_| wolf(&trial::hues(), &mut rng, 1.0)).collect();
        for (i, a) in pack.iter().enumerate() {
            for b in &pack[i + 1..] {
                assert!((a.size()[1] - b.size()[1]).abs() > 1e-4);
            }
        }
    }

    #[test]
    fn a_dog_looks_up_when_it_sits() {
        let (land, mut rng) = trial::road(0.0);
        let mut d = dog(&trial::hues(), &mut rng, 1.0);
        d.put(vec2(0.0, land.y(0.0)));
        d.tell(Deed::Rest);
        let mut time = 0.0;
        trial::run(&mut d, &land, &mut rng, &mut time, 3.0, |_| {});
        // The muzzle is higher than its shoulders, and the shoulders are higher than its hips.
        assert!(d.mouth().y - land.y(0.0) > 0.85, "{}", d.mouth().y);
        assert!(d.walk.tilt() > 0.4, "{}", d.walk.tilt());
    }
}
