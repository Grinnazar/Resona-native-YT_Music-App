//! A bear as heavy as a cart. It walks on its whole soles, rises on its hind legs before it strikes,
//! and then everything it weighs comes down with its paw.

use std::sync::Arc;

use egui::vec2;

use super::Deed;
use super::gait::{Build, CHEST, EAR, FAR_EAR, Fourfoot, HEAD, JAW, LEGS, NECK, Nature, Now, Pose, RUMP, Walker, bone, coat, fallen, shaggy};
use crate::progress_bar::scene::rng::{Rng, lerp, mix_rgb, smoothstep};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::paper::{Desk, Paint, hex, limb, poly};
use crate::tale::saga::props::ink;

/// 1.6 m high at the shoulder.
fn build() -> Build {
    Build {
        waist: vec2(-0.10, 1.16),
        blade: vec2(0.50, 1.26),
        hip: vec2(-0.62, 1.10),
        neck: vec2(0.66, 1.22),
        head: vec2(0.36, 0.0),
        jaw: vec2(0.10, -0.115),
        ears: [vec2(-0.05, 0.165), vec2(0.05, 0.185)],
        fore: [0.32, 0.42, 0.44, 0.18],
        hind: [0.50, 0.50, 0.24],
        sole: 0.075,
        slant: [0.20, 0.42, 0.95],
        home: [0.52, -0.56],
        stride: 0.98,
        trot: 2.5,
        gallop: 4.8,
        beat: [0.46, 0.60, 0.0, 0.15],
        lift: [0.15, 0.30],
        fold: [1.0, 0.45],
        push: 5.5,
        turn: 1.45,
        bounce: 0.66,
        supple: 0.40,
        nod: 0.55,
        lie: [0.62, 0.50],
    }
}

pub fn bear(hues: &Hues, rng: &mut Rng, size: f32) -> Fourfoot {
    let blend = |a: Hue, b: Hue, k: f32| Paint::new(mix_rgb(ink(hues, a).top, ink(hues, b).top, k));
    let tone = rng.signed() * 0.03;
    let dark = blend(Hue::Front, Hue::Trunk, 0.62).shade(tone);
    let mid = blend(Hue::Trunk, Hue::Stone2, 0.38).shade(0.03 + tone);
    let light = blend(Hue::Trunk, Hue::Stone, 0.62).shade(0.05 + tone);
    let pale = blend(Hue::Trunk, Hue::Stone, 0.92).shade(0.20 + tone);
    let claw = Paint::new(hex(0xE6DAC0));
    let night = Paint::new(hex(0x141012));

    let b = build();
    let body = Walker::bones(&b);
    let walk = Walker::new(b, size * rng.range(0.96, 1.05), rng);
    let mut w = Fourfoot::new(body, walk, Box::new(Bruin), rng);
    let (edge, hair) = (0.012, 0.15);
    let up = |p: Paint| p.tilt(-0.12, 0.32);

    let mut d = Desk::new(edge);
    let top = poly(&[(-0.34, 0.31), (-0.12, 0.32), (0.13, 0.36), (0.36, 0.44), (0.56, 0.47), (0.76, 0.36), (0.92, 0.12)]);
    let low = poly(&[(-0.34, -0.44), (-0.12, -0.52), (0.13, -0.55), (0.36, -0.56), (0.58, -0.50), (0.80, -0.34), (0.94, -0.10)]);
    coat(&mut d, &top, &low, &[(1.0, dark.tilt(0.0, -0.25)), (0.82, mid), (0.64, dark.shade(0.06)), (0.46, up(light)), (0.29, up(mid)), (0.14, up(light))], 0.026, hair, rng);
    w.body.sheet(CHEST, 0.0, d);

    let mut d = Desk::new(edge);
    let top = poly(&[(-0.88, -0.08), (-0.80, 0.14), (-0.62, 0.28), (-0.38, 0.33), (-0.12, 0.33), (0.16, 0.34)]);
    let low = poly(&[(-0.88, -0.14), (-0.82, -0.36), (-0.62, -0.48), (-0.38, -0.50), (-0.12, -0.50), (0.16, -0.50)]);
    coat(&mut d, &top, &low, &[(1.0, dark.tilt(0.0, -0.25)), (0.78, mid), (0.56, dark.shade(0.06)), (0.36, up(light)), (0.18, up(mid))], 0.026, hair, rng);
    // A tail that hardly deserves the name.
    d.lay(&shaggy(&poly(&[(-0.95, -0.12), (-0.86, -0.16), (-0.82, 0.04), (-0.90, 0.02)]), 0, 1, 0.05, 0.06, vec2(-0.03, -0.03), rng), 0.02, dark);
    w.body.sheet(RUMP, -0.05, d);

    let mut d = Desk::new(edge);
    let top = poly(&[(-0.42, 0.36), (-0.20, 0.39), (0.04, 0.32), (0.24, 0.24), (0.40, 0.17)]);
    let low = poly(&[(-0.24, -0.50), (-0.02, -0.48), (0.18, -0.37), (0.34, -0.23), (0.44, -0.10)]);
    coat(&mut d, &top, &low, &[(1.0, mid.tilt(0.0, -0.2)), (0.80, light), (0.60, mid), (0.40, up(light)), (0.20, up(mid))], 0.024, hair, rng);
    w.body.sheet(NECK, 0.15, d);

    head(&mut w, hues, [dark, mid, light, pale, night, claw], rng);

    let comb = vec2(-0.40, -0.60) * hair;
    let shoulder = {
        let mut d = Desk::new(edge);
        let l = poly(&[(-0.25, 0.02), (-0.20, -0.22), (-0.06, -0.42), (0.14, -0.44), (0.25, -0.26), (0.22, 0.04), (0.08, 0.18), (-0.12, 0.17)]);
        d.lay(&shaggy(&l, 0, 4, hair * 0.6, hair * 0.75, comb, rng), 0.0, mid.tilt(-0.1, 0.0));
        let l = poly(&[(-0.18, 0.04), (-0.13, -0.15), (0.0, -0.28), (0.15, -0.20), (0.16, 0.02), (0.04, 0.11)]);
        d.lay(&shaggy(&l, 0, 3, hair * 0.6, hair * 0.7, comb, rng), 0.022, light.tilt(-0.1, 0.25));
        d.done()
    };
    let paw = {
        let mut d = Desk::new(0.010);
        for i in 0..5 {
            let x = 0.03 + 0.042 * i as f32;
            d.lay(&poly(&[(x - 0.03, -0.012), (x + 0.012, 0.0), (x + 0.060, -0.030), (x + 0.078, -0.078), (x + 0.036, -0.052), (x - 0.01, -0.052)]), 0.026 - 0.002 * i as f32, claw);
        }
        d.lay(&poly(&[(-0.14, -0.068), (0.18, -0.070), (0.215, -0.030), (0.16, 0.050), (0.05, 0.100), (-0.08, 0.10), (-0.15, 0.02)]), 0.0, dark);
        d.lay(&shaggy(&poly(&[(-0.10, -0.035), (0.14, -0.032), (0.12, 0.038), (0.03, 0.075), (-0.07, 0.07)]), 0, 1, 0.045, 0.03, vec2(0.01, -0.01), rng), 0.018, light.tilt(0.1, 0.3));
        d.done()
    };
    let arm = bone(limb(0.42, 0.42, 0.38, 0.27), dark, mid, hair * 0.9, edge, rng);
    let shin = bone(limb(0.44, 0.29, 0.28, 0.215), dark, mid, hair * 0.8, edge, rng);
    let hand = bone(limb(0.18, 0.21, 0.20, 0.19), dark, mid, 0.0, edge, rng);
    let thigh = bone(limb(0.50, 0.62, 0.56, 0.34), dark, mid, hair, edge, rng);
    let shank = bone(limb(0.50, 0.36, 0.31, 0.21), dark, mid, hair * 0.8, edge, rng);
    let foot = bone(limb(0.24, 0.20, 0.18, 0.17), dark, mid, 0.0, edge, rng);
    let b = &mut w.body;
    b.add(LEGS[0], 0.105, shoulder);
    for (i, (m, z)) in [arm, shin, hand, Arc::clone(&paw)].iter().zip([0.090, 0.072, 0.062, 0.078]).enumerate() {
        b.add(LEGS[0] + 1 + i, z, Arc::clone(m));
        b.far(LEGS[1] + 1 + i, z - 0.24, Arc::clone(m));
    }
    for (i, (m, z)) in [thigh, shank, foot, paw].iter().zip([0.080, 0.060, 0.050, 0.064]).enumerate() {
        b.add(LEGS[2] + i, z, Arc::clone(m));
        b.far(LEGS[3] + i, z - 0.24, Arc::clone(m));
    }
    w.muzzle = vec2(0.46, -0.12);
    w.room = [1.45, 1.75];
    w.lungs = 0.24;
    w
}

/// `inks`: dark, middle, light and pale fur, black, and bone.
fn head(w: &mut Fourfoot, hues: &Hues, inks: [Paint; 6], rng: &mut Rng) {
    let [dark, mid, light, pale, night, tooth] = inks;
    let mut d = Desk::new(0.010);
    let comb = vec2(-0.09, -0.04);
    let ruff = poly(&[(-0.24, 0.06), (-0.22, -0.14), (-0.08, -0.26), (0.09, -0.24), (0.17, -0.10), (0.08, 0.14), (-0.12, 0.19)]);
    d.lay(&shaggy(&ruff, 0, 4, 0.07, 0.11, comb, rng), -0.016, mid);
    for (x, long) in [(0.16, 0.035), (0.21, 0.030), (0.26, 0.035), (0.31, 0.030)] {
        d.lay(&poly(&[(x - 0.022, -0.135), (x + 0.022, -0.135), (x + 0.004, -0.150 - long)]), -0.008, tooth);
    }
    d.lay(&poly(&[(0.375, -0.13), (0.425, -0.125), (0.405, -0.235)]), -0.006, tooth);
    let skull = poly(&[
        (-0.14, -0.18), (0.02, -0.175), (0.16, -0.160), (0.30, -0.152), (0.42, -0.146), (0.475, -0.105), (0.490, -0.035), (0.460, 0.015), (0.37, 0.040), (0.275, 0.070), (0.215, 0.125), (0.13, 0.190),
        (0.02, 0.215), (-0.10, 0.185), (-0.18, 0.06), (-0.18, -0.08),
    ]);
    d.lay(&skull, 0.0, mid);
    d.lay(&poly(&[(0.20, -0.145), (0.41, -0.135), (0.450, -0.095), (0.455, -0.030), (0.37, 0.010), (0.27, 0.030), (0.20, -0.02), (0.17, -0.09)]), 0.016, pale.tilt(0.1, 0.05));
    let cheek = poly(&[(-0.17, 0.02), (-0.13, -0.10), (0.0, -0.155), (0.12, -0.11), (0.15, -0.01), (0.06, 0.08), (-0.08, 0.10)]);
    d.lay(&shaggy(&cheek, 0, 3, 0.055, 0.075, comb * 0.7, rng), 0.028, light.tilt(-0.1, 0.05));
    d.lay(&poly(&[(0.165, 0.030), (0.262, 0.022), (0.255, 0.078), (0.175, 0.085)]), 0.034, night);
    d.lay(&poly(&[(0.185, 0.042), (0.250, 0.034), (0.225, 0.064)]), 0.042, ink(hues, Hue::Fire).glow(1.0));
    // The brow hangs over the eyes, the bridge of the nose is dished.
    let brow = poly(&[(0.04, 0.09), (0.165, 0.092), (0.265, 0.048), (0.37, 0.018), (0.455, -0.008), (0.462, 0.018), (0.372, 0.046), (0.280, 0.078), (0.220, 0.132), (0.134, 0.198), (0.02, 0.224), (-0.10, 0.192), (-0.14, 0.12)]);
    d.lay(&brow, 0.052, light.tilt(0.1, 0.35));
    d.lay(&poly(&[(0.415, -0.060), (0.485, -0.066), (0.502, -0.020), (0.472, 0.026), (0.418, 0.006)]), 0.062, night);
    // An old scar across the cheek.
    d.lay(&poly(&[(0.06, 0.06), (0.10, 0.02), (0.15, -0.08), (0.13, -0.07), (0.085, 0.01)]), 0.040, Paint::new(hex(0xC98A78)));
    w.body.sheet(HEAD, 0.275, d);

    let mut d = Desk::new(0.009);
    d.lay(&poly(&[(0.0, -0.02), (0.29, -0.02), (0.26, 0.07), (0.06, 0.09)]), -0.030, Paint::new(hex(0x7A1218)));
    for x in [0.08, 0.13, 0.18, 0.23] {
        d.lay(&poly(&[(x - 0.022, -0.004), (x + 0.022, -0.004), (x, 0.036)]), -0.012, tooth);
    }
    d.lay(&poly(&[(0.270, -0.006), (0.316, -0.002), (0.302, 0.092)]), -0.010, tooth);
    let jaw = poly(&[(-0.06, 0.0), (0.04, -0.085), (0.18, -0.090), (0.295, -0.062), (0.330, -0.012), (0.22, 0.0), (0.06, 0.012), (-0.03, 0.03)]);
    d.lay(&shaggy(&jaw, 0, 2, 0.05, 0.05, vec2(-0.03, -0.02), rng), 0.0, mid.tilt(0.0, -0.25));
    w.body.sheet(JAW, 0.26, d);

    let mut d = Desk::new(0.009);
    d.lay(&poly(&[(-0.075, -0.05), (0.075, -0.05), (0.080, 0.04), (0.030, 0.105), (-0.035, 0.110), (-0.080, 0.05)]), 0.0, dark);
    d.lay(&poly(&[(-0.035, -0.03), (0.045, -0.03), (0.045, 0.03), (0.010, 0.070), (-0.038, 0.045)]), 0.016, pale.shade(-0.2));
    let m = d.done();
    w.body.add(EAR, 0.30, Arc::clone(&m));
    w.body.far(FAR_EAR, 0.24, m);
}

struct Bruin;

/// How far it leans back when it stands on its hind legs.
const RISE: f32 = 0.98;

impl Nature for Bruin {
    fn lasts(&self) -> [f32; 3] {
        [1.45, 0.85, 1.9]
    }

    fn begin(&mut self, deed: Deed, walk: &mut Walker, rng: &mut Rng) {
        if deed == Deed::Hurt {
            walk.hop(-0.20 * rng.range(0.7, 1.2), 0.26);
        }
    }

    fn pose(&mut self, now: &Now, walk: &Walker) -> Pose {
        let t = now.since;
        let shiver = |n: f32| now.drift(n, 15.0);
        let [a, b, c, e] = now.whim;
        // It swings its head from side to side, sniffs at the ground, or puts its nose into the wind.
        let (look, nose) = if a > 0.6 { (0.34, 0.30) } else if a < -0.5 { (-0.62, -0.30) } else { (-0.14 + 0.12 * b, -0.10 + 0.12 * c) };
        let gait = walk.gait();
        let (k, run) = (smoothstep(0.15, 0.9, gait), walk.run);
        let calm = Pose {
            fore: 0.018 * now.breath + 0.015 * now.drift(4.0, 0.35) - 0.05 * run,
            hind: -0.008 * now.breath + 0.015 * now.drift(5.0, 0.3) - 0.03 * run,
            ahead: (0.05 * b + 0.03 * now.drift(6.0, 0.3)) * (1.0 - k),
            arch: 0.02 * now.breath,
            neck: lerp(look, lerp(-0.20, -0.34, run), k) + 0.05 * now.drift(7.0, 0.5),
            head: lerp(nose, lerp(-0.12, -0.02, run), k) + 0.05 * now.drift(8.0, 0.7),
            jaw: 0.05 + 0.03 * now.breath + 0.16 * run,
            ears: 0.10 * now.drift(9.0, 1.6) + if e > 0.4 { 0.3 } else { 0.0 },
            brisk: lerp(1.2, 2.0, k),
            ..Pose::default()
        };
        match now.deed {
            Deed::Stand | Deed::Go { .. } | Deed::Fly { .. } => calm,
            Deed::WindUp | Deed::Breathe { .. } => {
                let up = smoothstep(0.0, 0.62, t);
                let sway = now.drift(1.0, 0.9);
                Pose {
                    rear: RISE * up + 0.05 * sway + 0.006 * shiver(1.0),
                    hind: -0.10 * (1.0 - up) + 0.02,
                    ahead: -0.04 * up,
                    arch: -0.10 * up + 0.02 * now.breath,
                    neck: lerp(-0.20, 0.66, up) + 0.05 * now.drift(2.0, 1.2),
                    head: lerp(-0.10, 0.20, up) + 0.07 * now.drift(3.0, 1.0) + 0.02 * shiver(2.0),
                    jaw: 0.75 * up + 0.07 * shiver(3.0),
                    ears: 0.8,
                    feet: [0.0, 0.26 * up],
                    paws: if t > 0.10 { [Some(vec2(0.50 + 0.05 * sway, 0.52 + 0.06 * now.drift(4.0, 1.3))), Some(vec2(0.66, 0.02 + 0.10 * now.drift(5.0, 1.1))), None, None] } else { [None; 4] },
                    brisk: 1.75,
                    damp: 0.72,
                    ..Pose::default()
                }
            }
            Deed::Blow => {
                // The near paw comes from above and pulls the whole body down after it.
                let paw = |x: f32, y: f32| Some(vec2(x, y));
                if t < 0.13 {
                    Pose { rear: 0.74, ahead: 0.16, hind: 0.02, arch: 0.05, neck: 0.10, head: -0.10, jaw: 0.9, ears: 0.9, feet: [0.0, 0.26], paws: [paw(1.02, 0.02), paw(0.45, -0.30), None, None], brisk: 6.5, ..Pose::default() }
                } else if t < 0.30 {
                    Pose { rear: 0.22, ahead: 0.22, hind: -0.08, fore: -0.10, neck: -0.42, head: -0.30, jaw: 0.7, ears: 0.9, feet: [0.10, 0.26], paws: [paw(0.55, -0.98), paw(0.30, -1.05), None, None], brisk: 4.8, ..Pose::default() }
                } else {
                    let back = smoothstep(0.45, 1.3, t);
                    Pose { fore: -0.16 * (1.0 - back), hind: 0.02, ahead: 0.10 * (1.0 - back), neck: -0.40 + 0.20 * back, head: -0.12, jaw: 0.45 * (1.0 - back), ears: 0.6, brisk: 2.4, damp: 0.6, ..Pose::default() }
                }
            }
            Deed::Hurt => {
                if t < 0.20 {
                    Pose { fore: -0.12, hind: -0.05, ahead: -0.16, arch: -0.30, neck: 0.26, head: 0.55, jaw: 0.8, ears: 0.9, brisk: 6.0, ..Pose::default() }
                } else {
                    Pose { fore: -0.10, hind: -0.04, ahead: -0.05, neck: -0.36, head: -0.22, jaw: 0.35, ears: 0.8, brisk: 2.4, damp: 0.5, ..Pose::default() }
                }
            }
            Deed::Roar => {
                let on = smoothstep(0.0, 0.28, t) * (1.0 - smoothstep(1.5, 1.9, t));
                Pose {
                    fore: 0.06 * on + 0.008 * shiver(1.0) * on,
                    hind: -0.08 * on,
                    ahead: 0.06 * on,
                    neck: lerp(calm.neck, 0.16 + 0.10 * now.drift(1.0, 2.2), on),
                    head: lerp(calm.head, 0.30 + 0.14 * now.drift(2.0, 2.6), on),
                    jaw: 0.95 * smoothstep(0.15, 0.34, t) * on + 0.05 * shiver(3.0) * on,
                    ears: 0.9 * on,
                    feet: [0.08 * on, 0.0],
                    brisk: 2.6,
                    damp: 0.6,
                    ..calm
                }
            }
            Deed::Rest => Pose {
                fore: -0.64 + 0.022 * now.breath,
                hind: -0.56 + 0.012 * now.breath,
                neck: if a > 0.55 { -0.20 } else { -0.62 } + 0.02 * now.breath,
                head: if a > 0.55 { 0.06 } else { 0.10 },
                ears: 0.2 + if e > 0.6 { 0.5 } else { 0.0 },
                heel: 1.0,
                feet: [0.42, 0.30],
                brisk: 0.95,
                damp: 0.9,
                ..Pose::default()
            },
            Deed::Fall => fallen(t, &walk.build),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Beast;
    use super::super::gait::trial;
    use super::*;

    #[test]
    fn bears_can_be_cut_in_every_scheme() {
        trial::paper("bear", |h, r| trial::sheets(&bear(h, r, 1.0)));
    }

    #[test]
    fn a_bear_can_do_everything_on_a_steep_road() {
        trial::deeds("bear", &mut bear(&trial::hues(), &mut Rng::new(0.2, 1), 1.0));
    }

    #[test]
    fn soles_stand_still_while_they_carry() {
        trial::steps("bear", || bear(&trial::hues(), &mut Rng::new(0.4, 2), 1.0));
    }

    #[test]
    fn a_bear_rises_far_above_a_man_before_it_strikes() {
        let (land, mut rng) = trial::road(0.0);
        let mut b = bear(&trial::hues(), &mut rng, 1.0);
        b.put(vec2(0.0, land.y(0.0)));
        b.tell(Deed::WindUp);
        let mut time = 0.0;
        trial::run(&mut b, &land, &mut rng, &mut time, 1.2, |_| {});
        assert!(b.mouth().y - land.y(0.0) > 2.3, "{}", b.mouth().y - land.y(0.0));
    }
}
