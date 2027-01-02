//! His horse: long legs, a mane that burns behind it, an old saddle. It is told where to go like every
//! other beast, and whoever sits on it gets his seat from [`Beast::saddle`](super::Beast::saddle).

use std::f32::consts::TAU;
use std::sync::Arc;

use egui::vec2;

use super::Deed;
use super::gait::{Build, CHEST, EAR, FAR_EAR, Fourfoot, HEAD, JAW, LEGS, NECK, Nature, Now, Pose, RUMP, Strand, Walker, bone, fallen, locks, shaggy};
use crate::progress_bar::scene::rng::{Rng, lerp, mix_rgb, smoothstep};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::paper::{Desk, Line, Paint, Stuff, curve, hex, lay, limb, poly, strip};
use crate::tale::saga::props::ink;

/// 1.55 m high at the withers; somebody sits 1.45 m above the ground.
fn build() -> Build {
    Build {
        waist: vec2(-0.08, 1.20),
        blade: vec2(0.44, 1.32),
        hip: vec2(-0.56, 1.24),
        neck: vec2(0.52, 1.28),
        head: vec2(0.44, 0.58),
        jaw: vec2(0.12, -0.21),
        ears: [vec2(-0.05, 0.095), vec2(0.01, 0.11)],
        fore: [0.34, 0.32, 0.44, 0.31],
        hind: [0.44, 0.48, 0.41],
        sole: 0.17,
        slant: [0.42, 0.02, -0.04],
        home: [0.50, -0.66],
        stride: 1.20,
        trot: 2.7,
        gallop: 5.6,
        beat: [0.45, 0.31, 0.0, 0.13],
        lift: [0.17, 0.44],
        fold: [1.75, 1.15],
        push: 6.5,
        turn: 1.5,
        bounce: 0.62,
        supple: 0.20,
        nod: 0.55,
        lie: [0.56, 0.44],
    }
}

const LEATHER: u32 = 0x5A2E1C;

pub fn horse(hues: &Hues, rng: &mut Rng, size: f32) -> Fourfoot {
    let blend = |a: Hue, b: Hue, k: f32| Paint::new(mix_rgb(ink(hues, a).top, ink(hues, b).top, k));
    let dark = blend(Hue::Front, Hue::Trunk, 0.30);
    let mid = blend(Hue::Front, Hue::Trunk, 0.72).shade(0.05);
    let light = blend(Hue::Trunk, Hue::Stone2, 0.45).shade(0.06);
    let hoof = blend(Hue::Front, Hue::Stone, 0.35);
    // The mane has the colour that shines on the tops of the mountains.
    let mane = blend(Hue::Cap, Hue::Front, 0.10);
    let b = build();
    let body = Walker::bones(&b);
    let walk = Walker::new(b, size, rng);
    let mut w = Fourfoot::new(body, walk, Box::new(Steed), rng);
    trunk(&mut w, [dark, mid, light]);
    tack(&mut w, rng);
    head(&mut w, hues, [dark, mid, light], rng);
    legs(&mut w, [dark, mid, light, hoof], mane, rng);

    // Mane and tail: strips of paper, each one with a will of its own.
    let lock = |rng: &mut Rng, p: Paint| {
        let mut d = Desk::new(0.022);
        for (i, k) in [1.0, 0.55].into_iter().enumerate() {
            let below = poly(&[(0.0, -0.36 * k), (0.3, -0.48 * k), (0.7, -0.46 * k), (0.94, -0.20 * k)]);
            let above = poly(&[(0.94, 0.16 * k), (0.7, 0.42 * k), (0.3, 0.46 * k), (0.0, 0.36 * k)]);
            let mut l = locks(&below, 0.20, 0.22 * k, vec2(0.14, 0.0), rng);
            l.push(vec2(1.08, rng.signed() * 0.2));
            l.extend(locks(&above, 0.20, 0.22 * k, vec2(0.14, 0.0), rng));
            d.lay(&l, 0.016 * i as f32, if i == 0 { p.shade(-0.30) } else { p.shade(0.06) });
        }
        d.done()
    };
    for i in 0..8 {
        let t = i as f32 / 7.0;
        let at = vec2(lerp(-0.13, 0.40, t), lerp(0.21, 0.665, t) + 0.02 * rng.signed());
        let long = lerp(0.50, 0.40, t) * rng.range(0.88, 1.18);
        let p = mane.shade(if i % 2 == 0 { 0.0 } else { -0.16 });
        w.hair.push(Strand::new(lock(rng, p), NECK, at, long, 6, [0.11, 0.15, 0.05], 0.10 + 0.010 * (i % 3) as f32));
    }
    w.hair.push(Strand::new(lock(rng, mane), HEAD, vec2(0.0, 0.10), 0.26, 5, [0.06, 0.09, 0.03], 0.215));
    for i in 0..4 {
        let p = mane.shade([-0.22, 0.0, -0.10, 0.04][i]);
        let long = [1.00, 1.12, 0.92, 0.80][i] * rng.range(0.94, 1.08);
        w.hair.push(Strand::new(lock(rng, p), RUMP, vec2(-0.70, 0.20 - 0.025 * i as f32), long, 8, [0.09, 0.21, 0.07], -0.09 + 0.014 * i as f32));
    }
    w.muzzle = vec2(0.42, -0.42);
    w.seat = Some(vec2(-0.05, 0.28));
    w.room = [1.35, 2.2];
    w.lungs = 0.28;
    w
}

/// Smooth hide, folded like a map: plates of muscle that catch the light in different ways.
fn trunk(w: &mut Fourfoot, [dark, mid, light]: [Paint; 3]) {
    let edge = 0.011;
    let shape = |top: &[(f32, f32)], low: &[(f32, f32)]| -> Line {
        let mut l = curve(&poly(low), 3);
        let mut t = curve(&poly(top), 3);
        t.reverse();
        l.extend(t);
        l
    };
    let mut d = Desk::new(edge);
    let top = [(-0.30, 0.255), (-0.08, 0.235), (0.14, 0.255), (0.34, 0.335), (0.50, 0.365), (0.64, 0.27), (0.73, 0.06)];
    let low = [(-0.30, -0.34), (-0.08, -0.41), (0.14, -0.455), (0.36, -0.465), (0.54, -0.39), (0.68, -0.24), (0.745, -0.04)];
    d.lay(&shape(&top, &low), 0.0, dark.tilt(0.0, -0.1));
    d.lay(&poly(&[(-0.29, -0.28), (-0.05, -0.335), (0.20, -0.36), (0.30, -0.20), (0.26, 0.10), (0.12, 0.225), (-0.10, 0.205), (-0.29, 0.225)]), 0.020, mid.tilt(-0.05, 0.12));
    d.lay(&poly(&[(-0.27, -0.12), (-0.02, -0.18), (0.16, -0.15), (0.20, 0.06), (0.08, 0.20), (-0.10, 0.185), (-0.27, 0.20)]), 0.038, light.tilt(-0.05, 0.36));
    d.lay(&poly(&[(0.50, -0.30), (0.66, -0.18), (0.715, 0.02), (0.62, 0.22), (0.52, 0.10), (0.48, -0.10)]), 0.024, mid.tilt(0.42, 0.10));
    // Ribs that show when it runs.
    for (i, x) in [-0.20, -0.11, -0.02].into_iter().enumerate() {
        let h = 0.05 * i as f32;
        d.lay(&strip(&poly(&[(x + 0.03, 0.06), (x - 0.01, -0.08 - h * 0.4), (x + 0.035, -0.22 - h * 0.6)]), 0.028, 0.012), 0.052, mid.tilt(0.3, 0.0));
    }
    w.body.sheet(CHEST, 0.0, d);

    let mut d = Desk::new(edge);
    let top = [(-0.76, 0.04), (-0.71, 0.20), (-0.56, 0.32), (-0.36, 0.335), (-0.14, 0.27), (0.16, 0.245)];
    let low = [(-0.76, -0.02), (-0.72, -0.20), (-0.56, -0.32), (-0.36, -0.33), (-0.14, -0.35), (0.16, -0.39)];
    d.lay(&shape(&top, &low), 0.0, dark.tilt(0.0, -0.1));
    d.lay(&poly(&[(-0.70, -0.02), (-0.58, -0.22), (-0.34, -0.26), (-0.10, -0.27), (0.06, -0.10), (-0.02, 0.215), (-0.16, 0.235), (-0.36, 0.290), (-0.55, 0.275), (-0.67, 0.16)]), 0.020, mid.tilt(-0.10, 0.12));
    d.lay(&poly(&[(-0.60, 0.05), (-0.42, -0.06), (-0.24, 0.02), (-0.16, 0.19), (-0.36, 0.265), (-0.53, 0.245)]), 0.038, light.tilt(-0.12, 0.42));
    w.body.sheet(RUMP, -0.04, d);

    let mut d = Desk::new(edge);
    let neck = poly(&[
        (-0.20, -0.32), (0.04, -0.36), (0.18, -0.20), (0.27, 0.02), (0.37, 0.22), (0.50, 0.40), (0.545, 0.54), (0.48, 0.67), (0.36, 0.68), (0.20, 0.56), (0.04, 0.38), (-0.14, 0.22), (-0.30, 0.10), (-0.31, -0.10),
    ]);
    d.lay(&neck, 0.0, dark.tilt(0.1, 0.0));
    d.lay(&poly(&[(-0.14, -0.24), (0.04, -0.27), (0.14, -0.12), (0.24, 0.10), (0.34, 0.28), (0.45, 0.44), (0.47, 0.56), (0.38, 0.61), (0.22, 0.48), (0.06, 0.30), (-0.12, 0.15), (-0.22, 0.02)]), 0.020, mid.tilt(-0.10, 0.18));
    d.lay(&poly(&[(-0.05, -0.02), (0.07, 0.02), (0.22, 0.24), (0.37, 0.45), (0.40, 0.555), (0.24, 0.43), (0.08, 0.25), (-0.06, 0.12)]), 0.038, light.tilt(-0.22, 0.36));
    w.body.sheet(NECK, 0.055, d);
}

/// Saddle, blanket, straps.
fn tack(w: &mut Fourfoot, rng: &mut Rng) {
    let red = Paint::new(hex(0xA81C22)).edge(hex(0xEE8F78)).of(Stuff::Cloth);
    let skin = Paint::new(hex(LEATHER));
    let iron = Paint::new(hex(0xB9BCC4)).foil(0.8);
    let mut d = Desk::new(0.010);
    // A ragged blanket with a pale border.
    let hem = |k: f32, rng: &mut Rng| -> Line {
        let mut l = locks(&poly(&[(-0.37 * k, -0.17 * k), (-0.10, -0.23 * k), (0.25 * k, -0.18 * k)]), 0.075, 0.075, vec2(-0.02, 0.0), rng);
        l.extend(poly(&[(0.31 * k, 0.05), (0.31 * k, 0.30), (0.10, 0.262), (-0.12, 0.250), (-0.36 * k, 0.285)]));
        l
    };
    d.lay(&hem(1.0, rng), 0.0, Paint::new(hex(0xE2CDA6)).of(Stuff::Cloth));
    d.lay(&hem(0.90, rng), 0.014, red.tilt(0.0, 0.12));
    for x in [-0.24, -0.08, 0.08] {
        d.lay(&poly(&[(x - 0.035, -0.09), (x, -0.135), (x + 0.035, -0.09), (x, -0.045)]), 0.026, Paint::new(hex(0xE2CDA6)));
    }
    // The girth, the flap and the seat between two high bows.
    d.lay(&poly(&[(-0.02, -0.44), (0.05, -0.445), (0.075, 0.10), (-0.01, 0.10)]), 0.030, skin.shade(-0.30));
    d.lay(&poly(&[(-0.17, 0.06), (-0.10, -0.09), (0.06, -0.12), (0.15, -0.02), (0.18, 0.20), (0.12, 0.30), (-0.20, 0.30)]), 0.044, skin.tilt(0.0, -0.15));
    d.lay(&poly(&[(-0.35, 0.265), (-0.10, 0.225), (0.15, 0.235), (0.265, 0.300), (0.275, 0.44), (0.225, 0.485), (0.185, 0.440), (0.150, 0.330), (0.00, 0.285), (-0.16, 0.300), (-0.270, 0.390), (-0.335, 0.525), (-0.390, 0.505)]), 0.060, skin.shade(0.10).tilt(0.0, 0.35));
    for (x, y) in [(-0.31, 0.33), (-0.22, 0.285), (0.14, 0.27), (0.215, 0.325)] {
        d.lay(&poly(&[(x - 0.013, y), (x, y - 0.013), (x + 0.013, y), (x, y + 0.013)]), 0.072, iron);
    }
    // Stirrup leather and iron.
    d.lay(&poly(&[(0.005, 0.20), (0.050, 0.20), (0.062, -0.26), (0.022, -0.26)]), 0.062, skin.shade(-0.18));
    let ring = poly(&[(-0.035, -0.375), (0.120, -0.375), (0.105, -0.33), (0.070, -0.245), (0.015, -0.245), (-0.020, -0.33)]);
    d.lay_open(&ring, &[poly(&[(0.005, -0.352), (0.082, -0.352), (0.058, -0.275), (0.028, -0.275)])], 0.074, iron);
    // A strap around the chest.
    d.lay(&strip(&poly(&[(0.17, 0.05), (0.42, -0.06), (0.60, -0.06), (0.735, 0.0)]), 0.052, 0.050), 0.050, skin.shade(-0.10));
    d.lay(&poly(&[(0.565, -0.06), (0.595, -0.10), (0.632, -0.055), (0.60, -0.015)]), 0.066, iron);
    // A rolled blanket behind the saddle.
    d.lay(&poly(&[(-0.52, 0.300), (-0.38, 0.265), (-0.345, 0.330), (-0.365, 0.415), (-0.49, 0.435), (-0.545, 0.375)]), 0.054, red.shade(-0.25));
    d.lay(&poly(&[(-0.462, 0.275), (-0.428, 0.268), (-0.415, 0.430), (-0.450, 0.436)]), 0.068, skin);
    w.body.sheet(CHEST, 0.060, d);
}

/// It hangs from the poll, nose down; cut lying flat and then turned.
fn head(w: &mut Fourfoot, hues: &Hues, [dark, mid, light]: [Paint; 3], rng: &mut Rng) {
    let night = Paint::new(hex(0x141014));
    let skin = Paint::new(hex(LEATHER)).shade(-0.15);
    let iron = Paint::new(hex(0xB9BCC4)).foil(0.8);
    let hangs = lay(0.0, 0.0).turn(-0.82);
    let mut d = Desk::new(0.009);
    d.on(hangs, |d| {
        let skull = poly(&[
            (-0.09, -0.12), (0.02, -0.205), (0.15, -0.190), (0.27, -0.130), (0.40, -0.108), (0.52, -0.118), (0.590, -0.090), (0.622, -0.030), (0.610, 0.030), (0.560, 0.062), (0.44, 0.066), (0.30, 0.080), (0.17, 0.108),
            (0.05, 0.128), (-0.06, 0.112), (-0.12, 0.01),
        ]);
        d.lay(&skull, 0.0, mid);
        // Cheek, bridge of the nose, muzzle.
        d.lay(&poly(&[(-0.05, -0.10), (0.03, -0.170), (0.14, -0.155), (0.21, -0.085), (0.19, 0.000), (0.08, 0.030), (-0.04, 0.0)]), 0.016, light.tilt(-0.15, 0.15));
        d.lay(&poly(&[(0.19, 0.020), (0.33, -0.012), (0.47, -0.022), (0.53, 0.020), (0.44, 0.052), (0.30, 0.066), (0.20, 0.080)]), 0.018, light.tilt(0.25, 0.35));
        d.lay(&poly(&[(0.45, -0.096), (0.53, -0.108), (0.585, -0.080), (0.612, -0.028), (0.600, 0.022), (0.555, 0.046), (0.50, 0.020), (0.47, -0.040)]), 0.026, dark.tilt(0.2, 0.0));
        d.lay(&poly(&[(0.545, -0.012), (0.592, -0.022), (0.588, 0.012), (0.556, 0.016)]), 0.040, night);
        d.lay(&poly(&[(0.140, 0.012), (0.232, 0.010), (0.222, 0.070), (0.145, 0.074)]), 0.030, night);
        d.lay(&poly(&[(0.156, 0.026), (0.218, 0.022), (0.200, 0.054)]), 0.040, ink(hues, Hue::Lamp).glow(0.8));
        d.lay(&poly(&[(0.10, 0.070), (0.215, 0.054), (0.250, 0.064), (0.18, 0.106), (0.08, 0.122)]), 0.046, mid.tilt(0.0, 0.4));
        // Bridle.
        d.lay(&strip(&poly(&[(0.045, 0.124), (0.13, -0.02), (0.39, -0.088)]), 0.026, 0.026), 0.054, skin);
        d.lay(&strip(&poly(&[(0.085, 0.124), (0.115, 0.06), (0.095, 0.01)]), 0.024, 0.022), 0.052, skin);
        d.lay(&strip(&poly(&[(0.375, 0.076), (0.355, -0.015), (0.375, -0.115)]), 0.030, 0.030), 0.056, skin);
        d.lay_open(&poly(&[(0.360, -0.128), (0.395, -0.142), (0.428, -0.118), (0.425, -0.080), (0.392, -0.064), (0.362, -0.084)]), &[poly(&[(0.382, -0.116), (0.405, -0.112), (0.402, -0.088), (0.382, -0.092)])], 0.066, iron);
    });
    w.body.sheet(HEAD, 0.115, d);

    let mut d = Desk::new(0.008);
    d.on(lay(0.0, 0.0).turn(-0.82), |d| {
        d.lay(&poly(&[(0.02, -0.02), (0.18, -0.045), (0.31, -0.050), (0.355, -0.010), (0.32, 0.030), (0.10, 0.045)]), 0.0, dark.tilt(0.0, -0.3));
        d.lay(&poly(&[(0.24, 0.0), (0.33, -0.004), (0.33, 0.034), (0.25, 0.036)]), -0.008, Paint::new(hex(0xE9DFC8)));
    });
    w.body.sheet(JAW, 0.095, d);

    let mut d = Desk::new(0.008);
    let tip = 0.19 * rng.range(0.95, 1.05);
    d.lay(&poly(&[(-0.045, -0.03), (0.040, -0.03), (0.036, tip * 0.45), (0.006, tip), (-0.040, tip * 0.50)]), 0.0, dark.tilt(-0.1, 0.1));
    d.lay(&poly(&[(-0.018, -0.01), (0.028, -0.01), (0.022, tip * 0.42), (0.004, tip * 0.76), (-0.018, tip * 0.45)]), 0.012, light.tilt(0.3, 0.0));
    let m = d.done();
    w.body.add(EAR, 0.13, Arc::clone(&m));
    w.body.far(FAR_EAR, 0.085, m);

    // One rein, thrown over its neck.
    let mut d = Desk::new(0.05);
    d.lay(&poly(&[(0.0, -0.5), (0.5, -0.5), (1.0, -0.5), (1.0, 0.5), (0.5, 0.5), (0.0, 0.5)]), 0.0, skin.shade(0.10));
    let bit = hangs.point(vec2(0.395, -0.10));
    let mut rein = Strand::new(d.done(), HEAD, bit, 1.10, 9, [0.030, 0.030, 0.030], 0.175);
    rein.tied = Some((CHEST, vec2(0.25, 0.40)));
    w.hair.push(rein);
}

fn legs(w: &mut Fourfoot, [dark, mid, light, hoof]: [Paint; 4], mane: Paint, rng: &mut Rng) {
    let edge = 0.010;
    let shoulder = {
        let mut d = Desk::new(edge);
        d.lay(&poly(&[(-0.17, 0.06), (-0.14, -0.14), (-0.04, -0.33), (0.10, -0.42), (0.20, -0.34), (0.19, -0.10), (0.12, 0.12), (0.0, 0.20), (-0.12, 0.17)]), 0.0, dark.tilt(-0.1, 0.0));
        d.lay(&poly(&[(-0.10, 0.05), (-0.06, -0.12), (0.04, -0.29), (0.14, -0.26), (0.13, -0.06), (0.05, 0.12), (-0.05, 0.12)]), 0.018, mid.tilt(-0.25, 0.25));
        d.lay(&poly(&[(-0.01, 0.02), (0.02, -0.12), (0.10, -0.20), (0.09, -0.04), (0.04, 0.07)]), 0.034, light.tilt(0.1, 0.35));
        d.done()
    };
    let arm = bone(limb(0.32, 0.31, 0.27, 0.19), dark, mid, 0.0, edge, rng);
    let shin = bone(limb(0.44, 0.205, 0.185, 0.105), dark, mid, 0.0, edge, rng);
    let hand = bone(limb(0.31, 0.115, 0.082, 0.085), dark, mid, 0.0, edge, rng);
    let thigh = bone(limb(0.44, 0.50, 0.46, 0.25), dark, mid, 0.0, edge, rng);
    let shank = bone(limb(0.48, 0.28, 0.215, 0.115), dark, mid, 0.0, edge, rng);
    let foot = bone(limb(0.41, 0.140, 0.090, 0.090), dark, mid, 0.0, edge, rng);
    // Pastern and hoof, with long hair over them.
    let paw = {
        let mut d = Desk::new(0.009);
        d.lay(&poly(&[(-0.050, 0.03), (-0.030, -0.075), (0.090, -0.085), (0.052, 0.03), (0.0, 0.055)]), 0.0, dark);
        d.lay(&poly(&[(-0.034, -0.168), (0.150, -0.168), (0.105, -0.070), (-0.012, -0.066)]), 0.012, hoof.tilt(0.2, 0.2));
        d.lay(&poly(&[(-0.030, -0.170), (0.153, -0.170), (0.146, -0.150), (-0.028, -0.150)]), 0.022, Paint::new(hex(0xA9ADB6)).foil(0.7));
        let tuft = poly(&[(-0.075, 0.02), (-0.060, -0.07), (0.055, -0.085), (0.048, -0.01), (0.0, 0.035)]);
        d.lay(&shaggy(&tuft, 0, 2, 0.040, 0.055, vec2(-0.02, -0.045), rng), 0.026, mane.shade(-0.30));
        d.done()
    };
    let b = &mut w.body;
    b.add(LEGS[0], 0.056, shoulder);
    for (i, (m, z)) in [arm, shin, hand, Arc::clone(&paw)].iter().zip([0.042, 0.030, 0.020, 0.030]).enumerate() {
        b.add(LEGS[0] + 1 + i, z, Arc::clone(m));
        b.far(LEGS[1] + 1 + i, z - 0.19, Arc::clone(m));
    }
    for (i, (m, z)) in [thigh, shank, foot, paw].iter().zip([0.034, 0.020, 0.010, 0.022]).enumerate() {
        b.add(LEGS[2] + i, z, Arc::clone(m));
        b.far(LEGS[3] + i, z - 0.19, Arc::clone(m));
    }
}

struct Steed;

impl Nature for Steed {
    fn lasts(&self) -> [f32; 3] {
        [1.05, 0.80, 2.15]
    }

    fn begin(&mut self, deed: Deed, walk: &mut Walker, rng: &mut Rng) {
        if deed == Deed::Hurt {
            walk.hop(-0.35 * rng.range(0.7, 1.2), 0.26);
        }
    }

    fn pose(&mut self, now: &Now, walk: &Walker) -> Pose {
        let t = now.since;
        let shiver = |n: f32| now.drift(n, 13.0);
        let [a, b, c, e] = now.whim;
        let gait = walk.gait();
        let (k, run) = (smoothstep(0.15, 0.9, gait), walk.run);
        let trot = smoothstep(1.4, 2.0, gait) * (1.0 - run);
        let (look, nose) = if a > 0.6 { (0.10, 0.22) } else if a < -0.65 { (-0.85, -0.22) } else { (-0.12 + 0.10 * b, 0.0 + 0.09 * c) };
        // Sometimes it scrapes the ground with one hoof.
        let bored = e > 0.62 && gait < 0.1;
        let scrape = (now.time * TAU * 0.9).sin();
        let calm = Pose {
            fore: 0.010 * now.breath + 0.010 * now.drift(4.0, 0.4) - 0.05 * run,
            hind: -0.005 * now.breath + 0.018 * now.drift(5.0, 0.3) - 0.05 * run,
            ahead: (0.04 * b + 0.03 * now.drift(6.0, 0.3)) * (1.0 - k),
            neck: lerp(look, lerp(-0.18 + 0.10 * trot, -0.42, run), k) + 0.04 * now.drift(7.0, 0.5),
            head: lerp(nose, lerp(-0.04 - 0.08 * trot, 0.30, run), k) + 0.05 * now.drift(8.0, 0.8),
            jaw: 0.02 + 0.05 * run,
            ears: 0.16 * now.drift(9.0, 1.8) + 0.35 * run + if c > 0.5 { 0.4 } else { 0.0 },
            paws: if bored { [Some(vec2(0.24 + 0.17 * scrape, -1.02 + 0.10 * (now.time * TAU * 0.9).cos().max(0.0))), None, None, None] } else { [None; 4] },
            brisk: lerp(1.3, 2.0, k),
            ..Pose::default()
        };
        // Both forelegs strike at the air, one after the other and never twice the same.
        let paddle = |n: f32| {
            let s = now.time * TAU * 1.7 + n * 2.6 + 1.2 * now.drift(n, 1.1);
            Some(vec2(0.56 + 0.18 * s.sin(), -0.30 + 0.22 * (s + 1.1).sin()))
        };
        match now.deed {
            Deed::Stand | Deed::Go { .. } | Deed::Fly { .. } => calm,
            Deed::WindUp | Deed::Breathe { .. } => {
                let up = smoothstep(0.0, 0.45, t);
                Pose {
                    rear: 0.46 * up + 0.04 * now.drift(1.0, 1.0) + 0.005 * shiver(1.0),
                    hind: -0.13 * up,
                    ahead: -0.06 * up,
                    neck: 0.02 + 0.05 * now.drift(2.0, 1.2),
                    head: -0.22 + 0.06 * now.drift(3.0, 1.4),
                    jaw: 0.16 + 0.04 * shiver(2.0),
                    ears: 1.1,
                    feet: [0.0, 0.18 * up],
                    paws: if t > 0.12 { [Some(vec2(0.42 + 0.05 * now.drift(5.0, 1.6), -0.42 + 0.06 * now.drift(6.0, 1.9))), Some(vec2(0.52 + 0.05 * now.drift(7.0, 1.5), -0.30 + 0.06 * now.drift(8.0, 1.7))), None, None] } else { [None; 4] },
                    brisk: 2.0,
                    ..Pose::default()
                }
            }
            Deed::Blow => {
                if t < 0.13 {
                    Pose { rear: 0.30, ahead: 0.16, neck: -0.18, head: -0.12, jaw: 0.3, ears: 1.2, feet: [0.0, 0.18], paws: [Some(vec2(0.88, -0.48)), Some(vec2(0.92, -0.28)), None, None], brisk: 7.0, ..Pose::default() }
                } else if t < 0.26 {
                    Pose { rear: 0.0, ahead: 0.18, fore: -0.10, neck: -0.42, head: -0.18, jaw: 0.2, ears: 1.2, feet: [0.16, 0.18], paws: [Some(vec2(0.52, -1.10)), Some(vec2(0.62, -1.05)), None, None], brisk: 5.5, ..Pose::default() }
                } else {
                    Pose { fore: -0.08 * (1.0 - smoothstep(0.3, 0.8, t)), neck: -0.12, head: -0.10, jaw: 0.08, ears: 0.8, brisk: 2.6, damp: 0.55, ..Pose::default() }
                }
            }
            Deed::Hurt => {
                if t < 0.20 {
                    Pose { fore: 0.04, hind: -0.16, ahead: -0.14, rear: 0.12, neck: 0.20, head: 0.55, jaw: 0.45, ears: 1.2, brisk: 6.0, ..Pose::default() }
                } else {
                    Pose { fore: -0.06, hind: -0.05, neck: -0.18, head: 0.10, jaw: 0.15, ears: 0.9, brisk: 2.6, damp: 0.5, ..Pose::default() }
                }
            }
            Deed::Roar => {
                let up = smoothstep(0.0, 0.42, t) * (1.0 - smoothstep(1.30, 1.72, t));
                let toss = now.drift(3.0, 2.0);
                Pose {
                    rear: 0.92 * up + 0.05 * now.drift(1.0, 1.1) * up,
                    hind: -0.10 * up - 0.10 * smoothstep(1.4, 1.75, t) * (1.0 - smoothstep(1.75, 2.1, t)),
                    fore: -0.13 * smoothstep(1.5, 1.75, t) * (1.0 - smoothstep(1.8, 2.1, t)),
                    ahead: -0.08 * up,
                    neck: lerp(calm.neck, 0.20 + 0.10 * toss, up),
                    head: lerp(calm.head, 0.42 + 0.22 * toss, up),
                    jaw: 0.42 * up,
                    ears: 0.9 * up,
                    feet: [0.0, 0.26 * up],
                    paws: if t > 0.10 && t < 1.50 { [paddle(0.0), paddle(1.0), None, None] } else { [None; 4] },
                    brisk: 2.3,
                    damp: 0.7,
                    ..calm
                }
            }
            Deed::Rest => {
                // It grazes, and lifts its head now and then.
                let up = a > 0.45;
                let bite = 0.10 * now.drift(1.0, 1.7);
                Pose {
                    fore: -0.05 + 0.010 * now.breath,
                    ahead: 0.05,
                    neck: if up { -0.35 } else { -1.72 + 0.4 * bite },
                    head: if up { 0.05 } else { -0.62 + bite },
                    jaw: 0.05 + 0.10 * now.drift(2.0, 2.4).max(0.0),
                    ears: 0.2 * now.drift(3.0, 1.5),
                    feet: [0.10, 0.0],
                    brisk: 0.95,
                    damp: 0.85,
                    ..Pose::default()
                }
            }
            Deed::Fall => fallen(t, &walk.build),
        }
    }

    fn comb(&mut self, now: &Now, walk: &Walker, hair: &mut [Strand]) {
        let run = (walk.gait() / 2.8).min(1.0);
        let dead = now.deed == Deed::Fall;
        // The first strand is the rein, then come the mane, the forelock and the tail.
        let n = hair.len();
        let flick = (now.drift(12.0, 0.7) - 0.35).max(0.0) * (now.time * TAU * 1.3).sin();
        for (i, h) in hair.iter_mut().enumerate() {
            let own = now.drift(30.0 + i as f32, 0.9);
            (h.rest, h.stiff) = if i == 0 {
                (vec2(-0.96, -0.30), 60.0)
            } else if i < n - 4 {
                (vec2(-0.86, 0.28 + 0.25 * own), if dead { 0.0 } else { 16.0 + 26.0 * run })
            } else {
                (vec2(-0.40 - 0.60 * run + 0.5 * flick, -0.92 + 0.95 * run + 0.15 * own), if dead { 0.0 } else { 26.0 + 22.0 * run })
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Beast;
    use super::super::gait::trial;
    use super::*;

    #[test]
    fn horses_can_be_cut_in_every_scheme() {
        trial::paper("horse", |h, r| trial::sheets(&horse(h, r, 1.0)));
    }

    #[test]
    fn a_horse_can_do_everything_on_a_steep_road() {
        trial::deeds("horse", &mut horse(&trial::hues(), &mut Rng::new(0.2, 1), 1.0));
    }

    #[test]
    fn hooves_stand_still_while_they_carry() {
        trial::steps("horse", || horse(&trial::hues(), &mut Rng::new(0.4, 2), 1.0));
    }

    #[test]
    fn the_saddle_goes_with_every_step() {
        let (land, mut rng) = trial::road(0.0);
        let mut h = horse(&trial::hues(), &mut rng, 1.0);
        h.put(vec2(-20.0, land.y(-20.0)));
        let mut time = 0.0;
        let mut seen = [f32::MAX, f32::MIN];
        for (deed, long) in [(Deed::Stand, 1.0), (Deed::Go { to: 1e4, pace: 10.0 }, 5.0)] {
            h.tell(deed);
            trial::run(&mut h, &land, &mut rng, &mut time, long, |b| {
                let Some((seat, tilt)) = b.saddle() else { panic!("a horse without a saddle") };
                let high = seat.y - land.y(seat.x);
                assert!((1.05..1.95).contains(&high) && tilt.abs() < 0.6, "{high} m, {tilt}");
                seen = [seen[0].min(high), seen[1].max(high)];
            });
        }
        assert!(seen[1] - seen[0] > 0.06, "{seen:?}");
    }
}
