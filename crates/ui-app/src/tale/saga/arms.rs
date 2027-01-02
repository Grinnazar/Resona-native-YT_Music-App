//! What people hold in their hands. Everything is cut upright: the hand is at the origin, and the
//! weapon points up. The number of a weapon says how good it is, from 0 (found in a ditch) to 3.

use std::sync::Arc;

use egui::{Vec2, vec2};

use super::dress::{Dyes, Motif};
use super::paper::{Desk, Line, Model, Paint, Stuff, curve, disc, hex, lay, poly, shade, star, strip, teeth};
use super::poses::Grip;
use crate::progress_bar::scene::rng::{Rng, lerp, mix_rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Arm {
    None,
    Stick,
    Club,
    Sword(u8),
    Great(u8),
    Axe(u8),
    GreatAxe(u8),
    Dagger(u8),
    Staff(u8),
    Bow(u8),
    Hammer(u8),
    Spear(u8),
    Shield(u8),
    // Tools, and things of everyday life.
    Pick,
    Fork,
    Scythe,
    WoodAxe,
    SmithHammer,
    Torch,
    Lantern,
    Mug,
    Meat,
    Flowers,
    Purse,
    Guitar,
}

pub struct Cut {
    pub model: Arc<Model>,
    pub grip: Grip,
    /// Where the other hand goes, up the shaft.
    pub second: f32,
    /// How far it reaches from the hand.
    pub reach: f32,
    pub string: Option<[Vec2; 2]>,
    /// Where it burns or shines.
    pub fire: Option<Vec2>,
    pub shield: bool,
    /// Hangs from the hand instead of being held.
    pub hangs: bool,
}

fn foil(c: [f32; 3], k: f32) -> Paint {
    Paint { edge: shade(c, 0.66), shine: k, ..Paint::fade(shade(c, 0.02), shade(c, -0.22)) }
}

fn wood(c: [f32; 3]) -> Paint {
    Paint { edge: shade(c, 0.36), ..Paint::new(c) }.of(Stuff::Bark)
}

fn shine(c: [f32; 3]) -> Paint {
    Paint { edge: shade(c, 0.75), ..Paint::new(shade(c, 0.15)) }.glow(0.9)
}

fn rod(d: &mut Desk, from: f32, to: f32, w: f32, z: f32, p: Paint) {
    d.lay(&poly(&[(-w * 0.5, from), (w * 0.5, from), (w * 0.42, to), (-w * 0.42, to)]), z, p);
}

/// Strips of leather around a grip.
fn wrap(d: &mut Desk, from: f32, to: f32, w: f32, z: f32, p: Paint) {
    let n = ((to - from) / 0.045).ceil().max(1.0) as usize;
    for i in 0..n {
        let y = lerp(from, to, (i as f32 + 0.5) / n as f32);
        d.lay(&poly(&[(-w * 0.55, y - 0.024), (w * 0.55, y - 0.012), (w * 0.55, y + 0.020), (-w * 0.55, y + 0.008)]), z, p.shade(if i % 2 == 0 { 0.10 } else { -0.12 }));
    }
}

/// A blade with two sides and a groove, from `y` upwards. `rough` cuts notches and teeth into it.
#[allow(clippy::too_many_arguments)]
fn steel(d: &mut Desk, y: f32, long: f32, w: f32, z: f32, p: Paint, rough: f32, rng: &mut Rng, rune: Option<Paint>) {
    let mut side = |s: f32| -> Line {
        let mut l = poly(&[(0.0, y), (s * w * 0.5, y)]);
        let n = 7;
        for i in 1..n {
            let t = i as f32 / n as f32;
            let half = w * 0.5 * lerp(1.0, 0.78, t);
            l.push(vec2(s * half, y + long * 0.86 * t));
            if rough > 0.0 && rng.chance(rough) {
                l.push(vec2(s * half * 0.66, y + long * 0.86 * (t + 0.02)));
                l.push(vec2(s * half * 1.10, y + long * 0.86 * (t + 0.05)));
            }
        }
        l.push(vec2(s * w * 0.40, y + long * 0.86));
        l.push(vec2(0.0, y + long));
        l
    };
    let (a, b) = (side(-1.0), side(1.0));
    d.lay(&a, z, p.shade(0.14).tilt(-0.5, 0.1));
    d.lay(&b, z + 0.002, p.shade(-0.18).tilt(0.5, 0.0));
    if let Some(r) = rune {
        d.lay(&poly(&[(-w * 0.10, y + long * 0.06), (w * 0.10, y + long * 0.06), (w * 0.05, y + long * 0.66), (0.0, y + long * 0.72), (-w * 0.05, y + long * 0.66)]), z + 0.010, r);
    } else {
        d.lay(&poly(&[(-w * 0.07, y + long * 0.04), (w * 0.07, y + long * 0.04), (0.0, y + long * 0.60)]), z + 0.008, p.shade(-0.35));
    }
}

/// The part between blade and hand, as the motif wants it.
fn guard(d: &mut Desk, y: f32, w: f32, z: f32, m: Motif, dyes: &Dyes, level: u8) {
    let t = foil(dyes.trim, 0.5);
    let half: Vec<(f32, f32)> = match m {
        _ if level == 0 => vec![(0.0, -0.018), (w * 0.8, -0.018), (w * 0.8, 0.018), (0.0, 0.018)],
        Motif::Wing => vec![(0.0, -0.028), (w * 0.7, -0.010), (w * 1.5, 0.085), (w * 1.05, 0.055), (w * 1.15, 0.110), (w * 0.62, 0.060), (0.0, 0.040)],
        Motif::Horn => vec![(0.0, -0.030), (w * 0.9, -0.040), (w * 1.35, 0.030), (w * 1.30, 0.115), (w * 1.05, 0.035), (w * 0.6, 0.015), (0.0, 0.032)],
        Motif::Thorn => vec![(0.0, -0.030), (w * 0.4, -0.022), (w * 0.62, -0.075), (w * 0.72, -0.012), (w * 1.40, -0.028), (w * 0.75, 0.026), (w * 0.55, 0.075), (w * 0.40, 0.030), (0.0, 0.035)],
        Motif::Flame => vec![(0.0, -0.030), (w * 0.8, -0.045), (w * 1.30, 0.010), (w * 0.95, 0.012), (w * 1.05, 0.075), (w * 0.55, 0.028), (0.0, 0.035)],
        Motif::Spike | Motif::Skull => vec![(0.0, -0.030), (w * 0.9, -0.022), (w * 1.35, 0.0), (w * 0.9, 0.024), (0.0, 0.032)],
    };
    let mut l = poly(&half);
    l.extend(half.iter().rev().filter(|p| p.0 > 0.0).map(|p| vec2(-p.0, p.1)));
    d.on(lay(0.0, y).z(z), |d| {
        d.lay(&l, 0.0, t);
        if level >= 2 {
            d.lay(&star(0.030, 0.018, 4), 0.012, shine(dyes.gem));
        }
    });
}

fn haft_wood(dyes: &Dyes, level: u8) -> Paint {
    wood(if level >= 3 { mix_rgb(dyes.leather, [0.06, 0.05, 0.07], 0.6) } else { mix_rgb(dyes.leather, hex(0x7A5638), 0.6) })
}

pub fn cut(a: Arm, dyes: &Dyes, motif: Motif, seed: f32) -> Option<Cut> {
    let mut rng = Rng::new(seed, 0xA415);
    let rng = &mut rng;
    let mut d = Desk::new(0.007);
    let mut c = Cut { model: Arc::default(), grip: Grip::One, second: 0.0, reach: 0.5, string: None, fire: None, shield: false, hangs: false };
    let metal = foil(dyes.metal, 0.7);
    let rust = Paint { edge: hex(0xC9B8A0), ..Paint::fade(hex(0x8A7868), hex(0x6B4A38)) }.of(Stuff::Crumpled);
    let strap = Paint { edge: shade(dyes.leather, 0.3), ..Paint::new(shade(dyes.leather, -0.15)) };
    match a {
        Arm::None => return None,
        Arm::Stick => {
            d.lay(&strip(&poly(&[(0.0, -0.18), (0.01, 0.1), (-0.015, 0.40), (0.02, 0.72)]), 0.050, 0.034), 0.0, wood(hex(0x7A5B3E)));
            d.lay(&poly(&[(0.0, 0.42), (0.09, 0.56), (0.07, 0.58), (-0.01, 0.47)]), -0.006, wood(hex(0x6B4E34)));
            c.reach = 0.72;
        }
        Arm::Club => {
            let l = curve(&poly(&[(-0.022, -0.14), (-0.026, 0.12), (-0.060, 0.34), (-0.085, 0.58), (-0.045, 0.72), (0.045, 0.72), (0.085, 0.58), (0.060, 0.34), (0.026, 0.12), (0.022, -0.14)]), 2);
            d.lay(&l, 0.0, wood(hex(0x6E4F36)));
            for (x, y, a) in [(0.075, 0.60, -1.4f32), (-0.075, 0.52, 1.5), (0.065, 0.44, -1.7), (-0.06, 0.66, 1.1), (0.0, 0.71, 0.0)] {
                d.on(lay(x, y).turn(a).z(0.004), |d| {
                    d.lay(&poly(&[(-0.014, 0.0), (0.014, 0.0), (0.0, 0.075)]), 0.0, metal);
                });
            }
            c.reach = 0.72;
        }
        Arm::Sword(l) => {
            let long = [0.34, 0.64, 0.86, 0.98][usize::from(l.min(3))];
            let w = [0.070, 0.068, 0.078, 0.092][usize::from(l.min(3))];
            rod(&mut d, -0.13, 0.06, 0.034, 0.0, strap);
            wrap(&mut d, -0.12, 0.05, 0.040, 0.006, strap);
            if l == 0 {
                // What is left of it.
                d.lay(&poly(&[(-0.034, 0.07), (0.034, 0.07), (0.034, 0.26), (0.016, 0.31), (0.022, 0.36), (-0.006, 0.33), (-0.034, 0.41)]), 0.004, rust);
            } else {
                steel(&mut d, 0.07, long, w, 0.004, metal, if l == 3 { 0.55 } else { 0.0 }, rng, (l >= 3).then(|| shine(dyes.gem)));
            }
            guard(&mut d, 0.07, 0.105 + 0.02 * f32::from(l), 0.016, motif, dyes, l);
            d.on(lay(0.0, -0.145).z(0.01), |d| {
                d.lay(&star(0.034, 0.024, 4), 0.0, foil(dyes.trim, 0.5));
            });
            c.reach = 0.07 + long;
        }
        Arm::Great(l) => {
            let long = [1.05, 1.18, 1.32, 1.45][usize::from(l.min(3))];
            let w = [0.105, 0.115, 0.140, 0.170][usize::from(l.min(3))];
            rod(&mut d, -0.36, 0.08, 0.040, 0.0, strap);
            wrap(&mut d, -0.34, 0.06, 0.046, 0.006, strap);
            if l == 0 {
                steel(&mut d, 0.10, long * 0.8, w, 0.004, rust, 0.6, rng, None);
            } else {
                steel(&mut d, 0.10, long, w, 0.004, metal, if l >= 2 { 0.5 } else { 0.0 }, rng, (l >= 3).then(|| shine(dyes.gem)));
                if l >= 2 {
                    // Hooks above the guard.
                    for s in [-1.0f32, 1.0] {
                        d.lay(&poly(&[(s * w * 0.42, 0.16), (s * (w * 0.5 + 0.085), 0.235), (s * w * 0.48, 0.25)]), 0.002, metal.shade(-0.08));
                    }
                }
            }
            guard(&mut d, 0.09, 0.15 + 0.02 * f32::from(l), 0.018, motif, dyes, l.max(1));
            d.on(lay(0.0, -0.375).z(0.01), |d| {
                d.lay(&star(0.048, 0.030, 4), 0.0, foil(dyes.trim, 0.5));
            });
            (c.reach, c.second, c.grip) = (0.10 + long, -0.26, Grip::Long);
        }
        Arm::Axe(l) | Arm::GreatAxe(l) => {
            let great = matches!(a, Arm::GreatAxe(_));
            let k = if great { 1.45 } else { 1.0 };
            let (low, high) = if great { (-0.42, 0.98) } else { (-0.16, 0.58) };
            rod(&mut d, low, high, if great { 0.046 } else { 0.036 }, 0.0, haft_wood(dyes, l));
            wrap(&mut d, low + 0.02, low + 0.26, 0.044, 0.006, strap);
            let y = high - 0.13 * k;
            // One bit: with a beard, and with points where it is a good one.
            let bit = |s: f32| -> Line {
                let p: &[(f32, f32)] = match l {
                    0 => &[(0.0, -0.045), (0.09, -0.060), (0.15, -0.110), (0.175, 0.0), (0.15, 0.085), (0.0, 0.055)],
                    1 => &[(0.0, -0.050), (0.08, -0.060), (0.13, -0.165), (0.195, -0.09), (0.215, 0.02), (0.185, 0.125), (0.09, 0.060), (0.0, 0.060)],
                    2 => &[(0.0, -0.055), (0.08, -0.065), (0.115, -0.205), (0.205, -0.115), (0.235, 0.0), (0.205, 0.115), (0.135, 0.205), (0.08, 0.070), (0.0, 0.065)],
                    _ => &[(0.0, -0.060), (0.07, -0.070), (0.080, -0.160), (0.120, -0.120), (0.130, -0.250), (0.225, -0.130), (0.205, -0.055), (0.275, 0.0), (0.205, 0.060), (0.225, 0.140), (0.130, 0.260), (0.120, 0.130), (0.080, 0.170), (0.07, 0.075), (0.0, 0.070)],
                };
                p.iter().map(|q| vec2(q.0 * s * k, q.1 * k)).collect()
            };
            let p = if l == 0 { rust } else { metal };
            d.on(lay(0.0, y).z(0.010), |d| {
                d.lay(&bit(1.0), 0.0, p.shade(0.05).tilt(0.35, 0.1));
                let sharp: Line = bit(1.0).iter().map(|q| if q.x > 0.12 * k { *q } else { vec2(q.x + 0.085 * k, q.y * 0.75) }).collect();
                d.lay(&sharp, 0.007, p.shade(0.32).tilt(0.5, 0.2));
                if l >= 2 || great {
                    d.lay(&bit(-1.0), 0.0, p.shade(-0.12).tilt(-0.35, 0.1));
                } else {
                    d.lay(&poly(&[(0.0, -0.035), (-0.055, -0.028), (-0.115, 0.0), (-0.055, 0.032), (0.0, 0.035)]), 0.0, p.shade(-0.1));
                }
                d.lay(&poly(&[(-0.036, -0.075 * k), (0.036, -0.075 * k), (0.040, 0.08 * k), (-0.040, 0.08 * k)]), 0.016, foil(dyes.trim, 0.45));
                if l >= 2 {
                    d.lay(&star(0.034 * k, 0.020 * k, 4), 0.026, shine(dyes.gem));
                }
                if l >= 1 {
                    d.lay(&poly(&[(-0.026, 0.10 * k), (0.026, 0.10 * k), (0.0, 0.25 * k)]), 0.004, p.shade(0.1));
                }
            });
            c.reach = high;
            if great {
                (c.second, c.grip) = (0.36, Grip::Long);
            }
        }
        Arm::Dagger(l) => {
            let long = 0.26 + 0.055 * f32::from(l);
            rod(&mut d, -0.085, 0.05, 0.030, 0.0, strap);
            wrap(&mut d, -0.08, 0.04, 0.034, 0.005, strap);
            let p = if l == 0 { rust } else { metal };
            // Bent a little, sharp on one side.
            let way = poly(&[(0.0, 0.05), (0.012, 0.05 + long * 0.45), (-0.022, 0.05 + long)]);
            let mut line = strip(&way, 0.062, 0.002);
            if l >= 2 {
                line = poly(&[(-0.030, 0.05), (0.032, 0.05), (0.046, 0.05 + long * 0.30), (0.030, 0.05 + long * 0.36), (0.048, 0.05 + long * 0.55), (0.024, 0.05 + long * 0.60), (0.010, 0.05 + long * 0.85), (-0.032, 0.05 + long), (-0.030, 0.05 + long * 0.5)]);
            }
            d.lay(&line, 0.004, p.shade(0.08).tilt(0.3, 0.1));
            d.lay(&poly(&[(-0.028, 0.055), (0.002, 0.055), (0.006, 0.05 + long * 0.45), (-0.024, 0.05 + long * 0.95), (-0.026, 0.05 + long * 0.5)]), 0.010, if l >= 3 { shine(dyes.gem) } else { p.shade(-0.2) });
            guard(&mut d, 0.045, 0.058, 0.014, motif, dyes, l.min(1));
            c.reach = 0.05 + long;
        }
        Arm::Staff(l) => {
            let top = [0.78, 0.86, 0.90, 0.92][usize::from(l.min(3))];
            let way = if l == 0 { poly(&[(0.02, -0.80), (-0.02, -0.40), (0.012, 0.0), (-0.012, 0.42), (0.03, top)]) } else { poly(&[(0.0, -0.80), (0.0, -0.2), (0.0, 0.3), (0.0, top)]) };
            d.lay(&strip(&way, 0.044, 0.038), 0.0, haft_wood(dyes, l));
            wrap(&mut d, -0.10, 0.10, 0.046, 0.006, strap);
            match l {
                0 => {
                    d.lay(&strip(&poly(&[(0.0, 0.52), (0.10, 0.66), (0.11, 0.80)]), 0.030, 0.012), -0.005, wood(hex(0x6B4E34)));
                    d.lay(&strip(&poly(&[(0.03, 0.76), (-0.05, 0.88), (-0.02, 0.98)]), 0.032, 0.012), 0.005, wood(hex(0x7A5B3E)));
                }
                1 => {
                    // A hook with a shining stone that hangs in it.
                    d.lay(&strip(&curve(&poly(&[(0.0, 0.80), (0.02, 0.98), (0.13, 1.04), (0.19, 0.94), (0.14, 0.86)]), 4), 0.040, 0.016), 0.004, haft_wood(dyes, l));
                    d.on(lay(0.085, 0.925).z(0.012), |d| {
                        d.lay(&star(0.060, 0.036, 4), 0.0, shine(dyes.gem));
                    });
                }
                _ => {
                    // Prongs around a crystal; the best one has claws.
                    let n = if l == 2 { 2 } else { 4 };
                    for i in 0..n {
                        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                        let w = if i < 2 { 1.0 } else { 0.55 };
                        d.lay(&strip(&curve(&poly(&[(0.0, 0.84), (s * 0.105 * w, 0.93), (s * 0.125 * w, 1.06), (s * 0.045 * w, 1.20)]), 4), 0.046, 0.004), if i < 2 { 0.0 } else { 0.022 }, foil(dyes.trim, 0.5).shade(if s > 0.0 { -0.1 } else { 0.1 }));
                    }
                    d.on(lay(0.0, 1.045).z(0.012), |d| {
                        d.lay(&poly(&[(0.0, -0.105), (0.060, -0.015), (0.030, 0.095), (0.0, 0.135), (-0.030, 0.095), (-0.060, -0.015)]), 0.0, shine(dyes.gem));
                        d.lay(&poly(&[(0.0, -0.09), (0.045, -0.01), (0.0, 0.11)]), 0.006, shine(shade(dyes.gem, 0.45)));
                    });
                    d.lay(&poly(&[(-0.045, 0.80), (0.045, 0.80), (0.055, 0.88), (-0.055, 0.88)]), 0.014, foil(dyes.trim, 0.5));
                }
            }
            let y = [0.92, 0.925, 1.045, 1.045][usize::from(l.min(3))];
            (c.reach, c.second, c.grip, c.fire) = (1.05, 0.34, Grip::Staff, (l > 0).then_some(vec2(if l == 1 { 0.085 } else { 0.0 }, y)));
        }
        Arm::Bow(l) => {
            let h = 0.60 + 0.07 * f32::from(l);
            let limb = |s: f32| curve(&poly(&[(0.0, s * 0.05), (0.085, s * h * 0.40), (0.045, s * h * 0.78), (-0.075, s * h * 0.97), (-0.060, s * h * 1.08)]), 4);
            for s in [1.0f32, -1.0] {
                d.lay(&strip(&limb(s), 0.052, 0.012), 0.0, if l >= 3 { foil(dyes.trim, 0.5) } else { haft_wood(dyes, l) });
                if l >= 2 {
                    let p = vec2(0.095, s * h * 0.42);
                    d.on(lay(p.x, p.y).turn(if s > 0.0 { -0.9 } else { -2.24 }).z(-0.004), |d| {
                        d.lay(&poly(&[(-0.03, 0.0), (0.03, 0.0), (0.02, 0.13)]), 0.0, foil(dyes.metal, 0.5));
                    });
                }
            }
            d.lay(&poly(&[(-0.022, -0.075), (0.026, -0.075), (0.032, 0.075), (-0.020, 0.075)]), 0.008, strap);
            if l >= 1 {
                d.on(lay(0.018, 0.10).z(0.012), |d| {
                    d.lay(&star(0.026, 0.015, 4), 0.0, if l >= 2 { shine(dyes.gem) } else { foil(dyes.trim, 0.5) });
                });
            }
            (c.reach, c.grip, c.string) = (0.30, Grip::Bow, Some([vec2(-0.072, h), vec2(-0.072, -h)]));
        }
        Arm::Hammer(l) => {
            let k = 1.0 + 0.14 * f32::from(l);
            rod(&mut d, -0.38, 0.78, 0.044, 0.0, haft_wood(dyes, l));
            wrap(&mut d, -0.36, -0.10, 0.046, 0.006, strap);
            d.on(lay(0.0, 0.74).z(0.010), |d| {
                d.lay(&poly(&[(-0.06, -0.085 * k), (0.115 * k, -0.095 * k), (0.180 * k, -0.115 * k), (0.180 * k, 0.115 * k), (0.115 * k, 0.095 * k), (-0.06, 0.085 * k)]), 0.0, metal.tilt(0.2, 0.2));
                d.lay(&poly(&[(0.125 * k, -0.098 * k), (0.180 * k, -0.115 * k), (0.180 * k, 0.115 * k), (0.125 * k, 0.098 * k)]), 0.008, metal.shade(0.22));
                d.lay(&poly(&[(-0.05, -0.065 * k), (-0.21 * k, 0.0), (-0.05, 0.065 * k)]), 0.0, metal.shade(-0.18));
                d.lay(&poly(&[(-0.030, 0.08 * k), (0.030, 0.08 * k), (0.0, 0.21 * k)]), -0.004, metal);
                if l >= 1 {
                    d.lay(&star(0.050 * k, 0.026 * k, 4), 0.016, if l >= 2 { shine(dyes.gem) } else { foil(dyes.trim, 0.5) });
                }
            });
            (c.reach, c.second, c.grip) = (0.84, 0.32, Grip::Long);
        }
        Arm::Spear(l) => {
            rod(&mut d, -0.85, 0.98, 0.036, 0.0, haft_wood(dyes, l));
            steel(&mut d, 0.96, 0.26 + 0.05 * f32::from(l), 0.085, 0.006, metal, 0.0, rng, None);
            guard(&mut d, 0.96, 0.06 + 0.02 * f32::from(l), 0.014, motif, dyes, l);
            if l >= 1 {
                d.lay(&poly(&[(-0.012, 0.93), (-0.16, 0.88), (-0.09, 0.85), (-0.19, 0.78), (-0.02, 0.82)]), -0.004, Paint::new(dyes.scarf).of(Stuff::Cloth));
            }
            (c.reach, c.second, c.grip) = (1.25, 0.36, Grip::Staff);
        }
        Arm::Shield(l) => {
            let h = [0.28, 0.33, 0.38, 0.42][usize::from(l.min(3))];
            let line: Line = match l {
                0 => disc(h, 9),
                1 => disc(h, 12),
                2 => poly(&[(0.0, -h * 1.25), (h * 0.62, -h * 0.55), (h * 0.80, h * 0.35), (h * 0.72, h * 0.95), (0.0, h * 0.78), (-h * 0.72, h * 0.95), (-h * 0.80, h * 0.35), (-h * 0.62, -h * 0.55)]),
                _ => poly(&[(0.0, -h * 1.35), (h * 0.40, -h * 0.80), (h * 0.62, -h * 0.90), (h * 0.66, -h * 0.35), (h * 0.95, h * 0.05), (h * 0.72, h * 0.30), (h * 0.98, h * 1.10), (h * 0.40, h * 0.72), (0.0, h * 1.0), (-h * 0.40, h * 0.72), (-h * 0.98, h * 1.10), (-h * 0.72, h * 0.30), (-h * 0.95, h * 0.05), (-h * 0.66, -h * 0.35), (-h * 0.62, -h * 0.90), (-h * 0.40, -h * 0.80)]),
            };
            let small = |k: f32| -> Line { line.iter().map(|p| *p * k).collect() };
            if l == 0 {
                d.lay(&line, 0.0, wood(hex(0x7A5A3C)));
                for x in [-0.12f32, 0.0, 0.12] {
                    d.lay(&poly(&[(x - 0.006, -h * 0.85), (x + 0.006, -h * 0.85), (x + 0.006, h * 0.85), (x - 0.006, h * 0.85)]), 0.006, wood(hex(0x3E2A1C)));
                }
                d.lay(&disc(0.07, 7), 0.014, rust);
            } else {
                d.lay(&line, 0.0, foil(dyes.trim, 0.5));
                d.lay(&small(0.86), 0.010, Paint { edge: shade(dyes.cloth, 0.35), ..Paint::fade(shade(dyes.cloth, 0.06), shade(dyes.cloth, -0.16)) });
                let half: Line = small(0.86).into_iter().filter(|p| p.x >= -1e-3).collect();
                if half.len() > 2 {
                    d.lay(&half, 0.016, Paint { edge: shade(dyes.cloth, 0.3), ..Paint::new(shade(dyes.cloth, -0.22)) }.tilt(0.4, 0.0));
                }
                d.lay(&star(h * 0.44, h * 0.17, if motif == Motif::Flame { 8 } else { 4 }), 0.026, metal);
                d.lay(&star(h * 0.17, h * 0.11, 6), 0.038, if l >= 2 { shine(dyes.gem) } else { foil(dyes.trim, 0.6) });
            }
            (c.shield, c.reach) = (true, 0.25);
        }
        Arm::Pick => {
            rod(&mut d, -0.30, 0.62, 0.042, 0.0, haft_wood(dyes, 0));
            let way = curve(&poly(&[(-0.34, 0.46), (-0.17, 0.585), (0.0, 0.62), (0.17, 0.585), (0.34, 0.46)]), 3);
            let n = way.len();
            let mut l: Line = way.iter().enumerate().map(|(i, p)| *p + vec2(0.0, 0.034 * (1.0 - ((i as f32 / (n - 1) as f32) * 2.0 - 1.0).abs()))).collect();
            l.extend(way.iter().rev().enumerate().map(|(i, p)| *p - vec2(0.0, 0.034 * (1.0 - ((i as f32 / (n - 1) as f32) * 2.0 - 1.0).abs()) + 0.001)));
            d.lay(&l, 0.010, metal);
            (c.reach, c.second, c.grip) = (0.68, 0.30, Grip::Long);
        }
        Arm::WoodAxe => {
            rod(&mut d, -0.30, 0.62, 0.042, 0.0, haft_wood(dyes, 0));
            d.lay(&poly(&[(-0.05, 0.47), (0.05, 0.46), (0.155, 0.40), (0.185, 0.52), (0.155, 0.63), (0.05, 0.58), (-0.05, 0.57)]), 0.010, metal);
            d.lay(&poly(&[(0.12, 0.425), (0.155, 0.40), (0.185, 0.52), (0.155, 0.63), (0.12, 0.605), (0.145, 0.515)]), 0.016, metal.shade(0.3));
            (c.reach, c.second, c.grip) = (0.60, 0.28, Grip::Long);
        }
        Arm::SmithHammer => {
            rod(&mut d, -0.10, 0.36, 0.034, 0.0, haft_wood(dyes, 0));
            d.lay(&poly(&[(-0.085, 0.29), (0.095, 0.28), (0.105, 0.41), (-0.085, 0.395), (-0.125, 0.345)]), 0.010, metal.shade(-0.15));
            c.reach = 0.36;
        }
        Arm::Fork => {
            rod(&mut d, -0.75, 0.72, 0.034, 0.0, haft_wood(dyes, 0));
            d.lay(&poly(&[(-0.11, 0.70), (0.11, 0.70), (0.11, 0.74), (-0.11, 0.74)]), 0.006, metal);
            for x in [-0.10f32, 0.0, 0.10] {
                d.lay(&poly(&[(x - 0.014, 0.73), (x + 0.014, 0.73), (x + 0.004, 1.02), (x - 0.004, 1.02)]), 0.006, metal);
            }
            (c.reach, c.second, c.grip) = (1.02, 0.34, Grip::Staff);
        }
        Arm::Scythe => {
            rod(&mut d, -0.75, 0.85, 0.036, 0.0, haft_wood(dyes, 1));
            let way = curve(&poly(&[(-0.02, 0.84), (0.20, 0.90), (0.42, 0.82), (0.62, 0.62)]), 4);
            d.lay(&strip(&way, 0.105, 0.004), 0.008, metal);
            (c.reach, c.second, c.grip) = (0.95, 0.34, Grip::Staff);
        }
        Arm::Torch => {
            rod(&mut d, -0.16, 0.36, 0.042, 0.0, haft_wood(dyes, 0));
            let l = teeth(&poly(&[(-0.044, 0.27), (0.044, 0.27), (0.052, 0.42), (-0.052, 0.42)]), 0.04, 0.014, 0.0, rng);
            d.lay(&l, 0.006, Paint::new(hex(0x3A2A24)).of(Stuff::Cloth));
            (c.reach, c.fire) = (0.45, Some(vec2(0.0, 0.40)));
        }
        Arm::Lantern => {
            d.lay(&strip(&curve(&poly(&[(-0.07, -0.12), (-0.05, -0.02), (0.05, -0.02), (0.07, -0.12)]), 3), 0.012, 0.012), 0.0, metal);
            d.lay(&poly(&[(-0.075, -0.36), (0.075, -0.36), (0.075, -0.13), (-0.075, -0.13)]), 0.0, shine(hex(0xFFB84A)));
            d.lay(&poly(&[(-0.100, -0.135), (0.0, -0.065), (0.100, -0.135), (0.085, -0.155), (-0.085, -0.155)]), 0.010, metal.shade(-0.3));
            d.lay(&poly(&[(-0.090, -0.385), (0.090, -0.385), (0.080, -0.345), (-0.080, -0.345)]), 0.010, metal.shade(-0.3));
            for x in [-0.070f32, -0.006, 0.058] {
                d.lay(&poly(&[(x, -0.36), (x + 0.012, -0.36), (x + 0.012, -0.13), (x, -0.13)]), 0.008, metal.shade(-0.35));
            }
            (c.reach, c.fire, c.hangs) = (0.2, Some(vec2(0.0, -0.25)), true);
        }
        Arm::Mug => {
            d.lay(&poly(&[(-0.02, -0.07), (0.10, -0.07), (0.11, 0.09), (-0.03, 0.09)]), 0.0, wood(hex(0x8A623E)));
            d.lay(&teeth(&poly(&[(-0.035, 0.075), (0.115, 0.075), (0.11, 0.115), (-0.03, 0.115)]), 0.04, 0.018, 0.0, rng), 0.008, Paint::new([0.96, 0.94, 0.88]).of(Stuff::Rough));
            d.lay(&poly(&[(-0.024, -0.03), (0.106, -0.03), (0.107, -0.01), (-0.026, -0.01)]), 0.008, metal);
            c.reach = 0.1;
        }
        Arm::Meat => {
            rod(&mut d, -0.08, 0.14, 0.028, 0.0, Paint::new(hex(0xEFE6D0)));
            d.lay(&curve(&poly(&[(-0.02, 0.06), (-0.085, 0.16), (-0.06, 0.28), (0.02, 0.31), (0.085, 0.22), (0.06, 0.10), (0.02, 0.06)]), 2), 0.008, Paint::fade(hex(0xB5622E), hex(0x7E3A1E)).of(Stuff::Crumpled));
            c.reach = 0.2;
        }
        Arm::Flowers => {
            for i in 0..5 {
                let a = (i as f32 - 2.0) * 0.22;
                d.on(lay(0.0, 0.0).turn(a).z(0.003 * i as f32), |d| {
                    rod(d, -0.10, 0.26, 0.014, 0.0, Paint::new(hex(0x4E7A36)));
                    d.on(lay(0.0, 0.28), |d| {
                        d.lay(&star(0.060, 0.028, 5), 0.004, Paint { edge: [1.0; 3], ..Paint::new([hex(0xE83A4A), hex(0xF5F0E6), hex(0xF2B436)][i % 3]) });
                        d.lay(&disc(0.016, 5), 0.010, Paint::new(hex(0xF7D25A)));
                    });
                });
            }
            c.reach = 0.3;
        }
        Arm::Purse => {
            d.lay(&poly(&[(-0.02, 0.02), (0.02, 0.02), (0.035, -0.045), (0.085, -0.115), (0.060, -0.19), (-0.060, -0.19), (-0.085, -0.115), (-0.035, -0.045)]), 0.0, Paint::fade(shade(dyes.leather, 0.15), dyes.leather));
            d.lay(&star(0.034, 0.024, 6), 0.010, foil(hex(0xF2B93A), 0.7));
            d.on(lay(0.0, -0.115), |_| {});
            (c.reach, c.hangs) = (0.1, true);
        }
        Arm::Guitar => {
            // As sharp as an axe: that is what they call it, after all.
            let p = Paint { edge: shade(dyes.scarf, 0.6), ..Paint::fade(shade(dyes.scarf, 0.05), shade(dyes.scarf, -0.25)) }.foil(0.35);
            d.lay(&poly(&[(0.0, -0.02), (-0.060, 0.10), (-0.045, 0.02), (-0.235, -0.36), (-0.130, -0.30), (0.0, -0.14), (0.130, -0.30), (0.235, -0.36), (0.045, 0.02), (0.060, 0.10)]), 0.0, p);
            d.lay(&poly(&[(0.0, -0.10), (0.012, -0.13), (0.130, -0.29), (0.215, -0.335), (0.045, 0.02)]), 0.007, p.shade(-0.25).tilt(0.4, 0.0));
            d.lay(&poly(&[(-0.024, 0.02), (0.024, 0.02), (0.017, 0.66), (-0.017, 0.66)]), 0.012, wood(hex(0x3A2418)));
            d.lay(&poly(&[(-0.020, 0.65), (0.022, 0.65), (0.075, 0.72), (0.030, 0.75), (0.050, 0.84), (-0.022, 0.74)]), 0.012, p.shade(-0.1));
            for x in [-0.012f32, 0.0, 0.012] {
                d.lay(&poly(&[(x - 0.002, -0.13), (x + 0.002, -0.13), (x + 0.0015, 0.70), (x - 0.0015, 0.70)]), 0.020, Paint::new([0.95, 0.94, 0.9]));
            }
            d.lay(&poly(&[(-0.040, -0.075), (0.040, -0.075), (0.040, -0.045), (-0.040, -0.045)]), 0.016, metal);
            c.reach = 0.3;
        }
    }
    c.model = d.done();
    Some(c)
}

/// The trace of a blow: three streaks with sharp ends, one inside the other. They are bent along the way
/// of the blade, and widest where the blade is now.
pub fn swoosh() -> Arc<Model> {
    let mut d = Desk::new(0.02);
    // Cut in short pieces, because a long triangle cannot be bent.
    d.endless = true;
    let deep = |u: f32| u.max(0.0).powf(1.4) * (1.0 - ((u - 0.84) / 0.16).max(0.0).powi(2));
    // Where a streak begins and ends, where its outer edge lies, and how thick it is.
    for (k, (from, to, out, thick)) in [(0.0f32, 1.0f32, 0.50f32, 0.30f32), (0.16, 0.95, 0.06, 0.15), (0.40, 0.90, -0.24, 0.09)].into_iter().enumerate() {
        let n = if k == 0 { 22 } else { 14 };
        for i in 0..n {
            let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let at = |u: f32| (lerp(from, to, u), (thick * deep(u)).max(0.004));
            let ((x, h), (y, j)) = (at(a), at(b));
            d.lay(&[vec2(x, out - h), vec2(y, out - j), vec2(y, out), vec2(x, out)], 0.0, Paint { edge: [1.0; 3], ..Paint::new([1.0; 3]) }.glow(0.45).of(Stuff::Tissue));
        }
    }
    d.done()
}

/// The string of a bow, bent along three points.
pub fn thread() -> Arc<Model> {
    let mut d = Desk::new(0.002);
    for i in 0..2 {
        let x = i as f32 * 0.5;
        d.lay(&poly(&[(x, -0.5), (x + 0.5, -0.5), (x + 0.5, 0.5), (x, 0.5)]), 0.0, Paint::new([0.93, 0.90, 0.82]));
    }
    d.done()
}

/// An arrow whose notch is at the origin; it points along +x.
pub fn arrow(dyes: &Dyes) -> Arc<Model> {
    let mut d = Desk::new(0.004);
    d.lay(&poly(&[(0.0, -0.009), (0.72, -0.007), (0.72, 0.007), (0.0, 0.009)]), 0.0, wood(hex(0x9A7850)));
    d.lay(&poly(&[(0.70, -0.034), (0.84, 0.0), (0.70, 0.034), (0.73, 0.0)]), 0.004, foil(dyes.metal, 0.7));
    d.lay(&poly(&[(0.02, 0.0), (-0.03, 0.045), (0.10, 0.045), (0.17, 0.0), (0.10, -0.045), (-0.03, -0.045)]), 0.004, Paint { edge: shade(dyes.scarf, 0.5), ..Paint::new(dyes.scarf) });
    d.done()
}
