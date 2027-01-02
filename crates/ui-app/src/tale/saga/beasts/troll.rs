//! A hunched troll with a nose like a blade and a tree full of nails over its shoulder. It swings that
//! with both hands and all its weight. It can also sit down, bored, elbow on its knee, and bargain.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::brute::{ARM, BELLY, Bones, Brute, Burst, CHEST, Crumbs, FAR, Fringe, HEAD, HIPS, HIT, Hang, JAW, LEG, MORE, NEAR, Pose, Slabs, Urge, against, arm, boulder, hurl, quiet, shred, soil};
use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rgb, Rng, Spring, lerp, mix_rgb, noise1, smoothstep};
use crate::tale::saga::air::{Hue, Hues, screen};
use crate::tale::saga::film::{Air, Film, Glow, Shape, Tone, v3};
use crate::tale::saga::paper::{Desk, Line, Model, Paint, Stuff, blob, disc, lay, limb, moved, poly, strip, teeth};
use crate::tale::saga::props::ink;
use crate::tale::saga::puppet::{Cut, Scene};

const BONES: Bones = Bones {
    hip: 1.32,
    belly: 0.64,
    shoulder: vec2(-0.02, 0.82),
    neck: vec2(0.46, 0.80),
    jaw: vec2(0.19, -0.09),
    arm: [0.95, 0.92],
    leg: [0.62, 0.58],
    sole: 0.16,
    ball: 0.32,
    apart: 0.36,
};

/// The club: a joint of its own at the far hand, and how long it is from there on.
const CLUB: usize = MORE;
const LONG: f32 = 1.86;
/// It lies on the shoulder and sticks out over its back.
const CARRY: f32 = -2.80;

/// Where its feet are when it sits: close, so that the knees come up to its elbow.
const SEAT: [f32; 2] = [0.56, 0.34];

const STAND: Pose = Pose { hip: vec2(-0.08, -0.12), belly: 0.24, chest: 0.36, head: -0.02, jaw: 0.10, arms: [arm(0.05, 0.92, 0.15), arm(0.80, 0.42, 0.2)] };

pub struct Troll {
    b: Brute,
    rags: Fringe,
    /// Which way the club points: 0 hangs down, minus 1.6 back, minus 3.1 up.
    club: Spring,
    /// How far the near hand has come to help with the club.
    grip: f32,
    fall: Spring,
    slabs: Slabs,
    crumbs: Crumbs,
    wood: [Rgb; 2],
    skin: [Rgb; 2],
    soil: [Rgb; 2],
    eye: Rgb,
    thud: bool,
}

struct Hide {
    skin: Paint,
    belly: Paint,
    moss: Paint,
    bone: Paint,
    iron: Paint,
    wood: Paint,
}

impl Hide {
    fn warts(&self, d: &mut Desk, rng: &mut Rng, at: &[(f32, f32)], z: f32) {
        for (x, y) in at {
            let r = rng.range(0.035, 0.065);
            let l = moved(&blob(rng, r, r * 0.85, 6, 0.18), vec2(*x, *y));
            d.lay(&l, z, self.skin.shade(0.22).tilt(-0.2, 0.3));
        }
    }

    fn flesh(&self, rng: &mut Rng, line: &[Vec2], light: f32) -> Desk {
        let mut d = Desk::new(0.013);
        boulder(&mut d, rng, line, self.skin.shade(light), 0.66);
        d
    }

    fn chest(&self, rng: &mut Rng) -> Desk {
        let line = poly(&[(-0.62, -0.18), (-0.10, -0.32), (0.36, -0.24), (0.60, 0.10), (0.62, 0.52), (0.44, 0.88), (0.10, 1.16), (-0.34, 1.32), (-0.74, 1.14), (-0.96, 0.72), (-0.88, 0.22)]);
        let mut d = self.flesh(rng, &line, 0.0);
        // Ribs under the skin of the breast.
        for i in 0..3 {
            let y = 0.02 + 0.19 * i as f32;
            d.lay(&poly(&[(0.12, y), (0.36, y - 0.09), (0.58, y - 0.02), (0.60, y + 0.08), (0.36, y + 0.03), (0.14, y + 0.09)]), 0.066 + 0.006 * i as f32, quiet(self.belly.shade(0.02 * i as f32)).tilt(0.25, 0.35));
        }
        // A meadow on its back.
        let back = [vec2(-0.99, 0.60), vec2(-0.98, 0.86), vec2(-0.78, 1.20), vec2(-0.36, 1.40), vec2(0.06, 1.25), vec2(0.26, 1.06), vec2(-0.04, 0.98), vec2(-0.34, 1.06), vec2(-0.62, 0.92), vec2(-0.78, 0.64)];
        d.lay(&teeth(&back, 0.10, 0.09, 0.03, rng), 0.066, self.moss.shade(-0.28));
        let top = [vec2(-0.92, 0.84), vec2(-0.74, 1.16), vec2(-0.36, 1.34), vec2(-0.02, 1.22), vec2(-0.34, 1.18), vec2(-0.62, 1.04)];
        d.lay(&teeth(&top, 0.09, 0.08, 0.02, rng), 0.090, self.moss.shade(0.04));
        // Arrows of those who tried it before.
        for (x, y, a, l) in [(-0.62, 1.12, 0.55, 0.62), (-0.36, 1.26, 0.18, 0.54), (-0.86, 0.80, 0.95, 0.50)] {
            d.on(lay(x, y).turn(a + 0.12 * rng.signed()).z(-0.014), |d| {
                d.lay(&poly(&[(-0.020, -0.1), (0.020, -0.1), (0.020, l), (-0.020, l)]), 0.0, self.wood.shade(0.16));
                d.lay(&poly(&[(0.0, l - 0.20), (0.07, l - 0.12), (0.07, l + 0.06), (0.0, l), (-0.07, l + 0.06), (-0.07, l - 0.12)]), 0.012, Paint::new([0.72, 0.12, 0.10]).tilt(0.2, 0.0));
            });
        }
        self.warts(&mut d, rng, &[(-0.52, 0.50), (-0.40, 0.38), (-0.58, 0.28), (0.02, 0.70), (-0.12, 0.84)], 0.075);
        d
    }

    fn paunch(&self, rng: &mut Rng) -> Desk {
        let line = poly(&[(-0.56, -0.10), (-0.20, -0.24), (0.34, -0.22), (0.62, 0.00), (0.72, 0.28), (0.58, 0.56), (0.16, 0.74), (-0.46, 0.72), (-0.70, 0.34)]);
        let mut d = self.flesh(rng, &line, -0.05);
        // The belly hangs over the belt in two folds.
        d.lay(&poly(&[(-0.04, -0.10), (0.34, -0.17), (0.60, 0.02), (0.68, 0.28), (0.55, 0.50), (0.24, 0.56), (0.02, 0.30)]), 0.062, quiet(self.belly).tilt(0.25, -0.25));
        d.lay(&poly(&[(0.14, 0.18), (0.40, 0.10), (0.63, 0.20), (0.62, 0.36), (0.50, 0.48), (0.26, 0.50)]), 0.080, quiet(self.belly.shade(0.08)).tilt(0.10, 0.35));
        d.lay(&poly(&[(0.40, 0.18), (0.46, 0.14), (0.49, 0.20), (0.44, 0.23)]), 0.094, self.skin.shade(-0.5));
        d
    }

    fn hips(&self, rng: &mut Rng) -> Desk {
        let mut d = self.flesh(rng, &poly(&[(-0.50, -0.20), (0.0, -0.34), (0.40, -0.22), (0.48, 0.08), (0.30, 0.26), (-0.36, 0.28), (-0.60, 0.06)]), -0.12);
        // A rope with what is left of others.
        let rope = strip(&[vec2(-0.60, 0.10), vec2(-0.20, -0.02), vec2(0.20, -0.04), vec2(0.54, 0.06)], 0.13, 0.13);
        d.lay(&rope, 0.075, self.wood.shade(0.12).of(Stuff::Strips));
        for i in 0..6 {
            let x = -0.50 + 0.18 * i as f32;
            d.lay(&poly(&[(x - 0.03, -0.05), (x + 0.02, -0.07), (x + 0.07, 0.09), (x + 0.02, 0.10)]), 0.088, self.wood.shade(-0.18));
        }
        d.on(lay(0.24, -0.16).size(0.95).z(0.10), |d| {
            d.lay(&poly(&[(-0.10, -0.02), (-0.06, -0.10), (0.06, -0.10), (0.10, -0.02), (0.14, 0.07), (0.07, 0.16), (-0.07, 0.16), (-0.14, 0.07)]), 0.0, self.bone);
            d.lay(&poly(&[(-0.09, 0.02), (-0.03, 0.0), (-0.02, 0.06), (-0.08, 0.08)]), 0.010, self.bone.shade(-0.88));
            d.lay(&poly(&[(0.09, 0.02), (0.03, 0.0), (0.02, 0.06), (0.08, 0.08)]), 0.010, self.bone.shade(-0.88));
            d.lay(&poly(&[(-0.02, -0.04), (0.02, -0.04), (0.0, 0.01)]), 0.010, self.bone.shade(-0.88));
        });
        d
    }

    fn hand(&self, rng: &mut Rng, fist: bool) -> Arc<Model> {
        let mut d = Desk::new(0.011);
        for i in 0..4 {
            let x = -0.13 + 0.09 * i as f32;
            let l = if fist { [vec2(x, -0.12), vec2(x + 0.04, -0.27), vec2(x + 0.05, -0.31)] } else { [vec2(x, -0.12), vec2(x + 0.02, -0.28), vec2(x + 0.08, -0.40 - 0.02 * (i % 3) as f32)] };
            let z = 0.016 + 0.014 * (i % 2) as f32;
            d.lay(&strip(&l, 0.115, 0.095), z, quiet(self.skin.shade(0.04 + 0.04 * i as f32)).tilt(0.1, -0.2));
            let c = l[2];
            d.lay(&poly(&[(c.x - 0.04, c.y + 0.03), (c.x + 0.045, c.y + 0.03), (c.x + 0.05, c.y - 0.06), (c.x + 0.01, c.y - 0.09)]), z + 0.010, self.bone.shade(-0.35));
        }
        let palm = poly(&[(-0.15, 0.10), (-0.22, -0.06), (-0.16, -0.20), (0.06, -0.24), (0.20, -0.17), (0.23, -0.02), (0.13, 0.10)]);
        boulder(&mut d, rng, &palm, self.skin.shade(0.04), 0.62);
        d.done()
    }

    fn head(&self, rng: &mut Rng, eye: Rgb) -> Desk {
        let mut d = Desk::new(0.012);
        // The ear is torn, with a ring in it.
        d.lay(&poly(&[(-0.10, 0.06), (-0.30, 0.02), (-0.62, 0.20), (-0.48, 0.19), (-0.58, 0.34), (-0.36, 0.28), (-0.08, 0.26)]), -0.016, self.skin.shade(-0.10));
        let skull = poly(&[(-0.34, -0.22), (0.02, -0.24), (0.34, -0.16), (0.46, 0.02), (0.44, 0.22), (0.24, 0.38), (-0.06, 0.44), (-0.32, 0.30), (-0.42, 0.04)]);
        boulder(&mut d, rng, &skull, self.skin, 0.60);
        d.lay(&poly(&[(-0.02, 0.02), (-0.22, 0.02), (-0.50, 0.17), (-0.34, 0.19), (-0.06, 0.19)]), 0.064, quiet(self.belly.shade(-0.10)).tilt(-0.3, 0.2));
        // Upper lip and teeth.
        d.lay(&poly(&[(0.02, -0.18), (0.44, -0.20), (0.52, -0.08), (0.36, 0.02), (0.08, -0.02)]), 0.062, quiet(self.skin.shade(-0.14)).tilt(0.1, -0.4));
        // Its eye lies deep below the brow.
        d.lay(&poly(&[(0.14, 0.10), (0.26, 0.01), (0.42, 0.04), (0.40, 0.16), (0.24, 0.19)]), 0.070, self.skin.shade(-0.72));
        d.lay(&poly(&[(0.20, 0.095), (0.28, 0.045), (0.39, 0.065), (0.36, 0.105), (0.27, 0.115)]), 0.082, Paint { edge: eye, ..Paint::new(eye) }.glow(1.0).of(Stuff::Tissue));
        d.lay(&poly(&[(0.02, 0.20), (0.16, 0.12), (0.44, 0.09), (0.54, 0.13), (0.42, 0.27), (0.14, 0.34)]), 0.100, quiet(self.skin.shade(0.10)).tilt(0.0, 0.6));
        // The nose is a folded blade.
        let tip = vec2(1.06, -0.20);
        d.lay(&[vec2(0.34, 0.20), vec2(0.36, -0.12), vec2(0.62, -0.16), tip, vec2(0.80, 0.08)], 0.098, self.skin.shade(-0.24));
        d.lay(&[vec2(0.36, 0.19), vec2(0.42, 0.02), vec2(0.70, -0.04), tip, vec2(0.79, 0.07)], 0.116, quiet(self.skin.shade(0.20)).tilt(-0.1, 0.65));
        d.lay(&[vec2(0.44, -0.09), vec2(0.58, -0.13), vec2(0.64, -0.08), vec2(0.52, -0.03)], 0.116, self.skin.shade(-0.65));
        self.warts(&mut d, rng, &[(0.74, 0.03), (0.02, -0.06), (-0.12, 0.30), (-0.20, -0.08)], 0.128);
        d
    }

    fn jaw(&self) -> Desk {
        let mut d = Desk::new(0.012);
        d.lay(&poly(&[(-0.26, 0.10), (-0.14, -0.18), (0.24, -0.28), (0.50, -0.14), (0.54, 0.0), (0.40, 0.03), (0.02, 0.05)]), 0.0, self.skin.shade(-0.16).of(Stuff::Crumpled));
        d.lay(&poly(&[(-0.10, -0.10), (0.24, -0.22), (0.46, -0.11), (0.48, -0.03), (0.10, -0.02)]), 0.020, quiet(self.skin.shade(0.04)).tilt(0.15, -0.45));
        // The large ones stand in front of its lip and even of its nose.
        for (x, h, lean, z) in [(0.02, 0.09, 0.0, 0.046), (0.12, 0.08, 0.0, 0.052), (0.24, 0.24, 0.03, 0.096), (0.42, 0.40, 0.07, 0.150)] {
            let w = 0.034 + 0.10 * h;
            d.lay(&poly(&[(x - w, -0.03), (x + w, -0.03), (x + w * 0.8 + lean, h * 0.5), (x + lean * 0.4, h), (x - w * 0.5 + lean * 0.4, h * 0.45)]), z, self.bone);
        }
        d
    }

    /// A tree with nails. Its grip is at the origin and it hangs down.
    fn club(&self, rng: &mut Rng) -> Desk {
        let mut d = Desk::new(0.014);
        let w = |y: f32| lerp(0.075, 0.27, (y / LONG).clamp(0.0, 1.0).powf(1.25));
        let side = |s: f32, rng: &mut Rng| -> Line {
            (0..=9).map(|i| { let y = -0.30 + (LONG + 0.30) * i as f32 / 9.0; vec2(s * (w(y) + 0.035 * rng.signed() * smoothstep(0.2, 0.8, y)), -y) }).collect()
        };
        // Nails that stick out on both sides, behind the wood.
        for i in 0..5 {
            let y = LONG - 0.10 - 0.17 * i as f32;
            for s in [1.0f32, -1.0] {
                let l = rng.range(0.20, 0.32);
                let x = s * w(y) * 0.8;
                let up = 0.05 * rng.signed();
                d.lay(&[vec2(x, -y - 0.045), vec2(x, -y + 0.045), vec2(x + s * l, -y + up)], -0.012 - 0.008 * (i % 2) as f32, self.iron.shade(0.10));
            }
        }
        let mut line = side(-1.0, rng);
        line.push(vec2(-0.12, -LONG - 0.09));
        line.push(vec2(0.10, -LONG - 0.05));
        let mut back = side(1.0, rng);
        back.reverse();
        line.extend(back);
        d.lay(&line, 0.0, self.wood.of(Stuff::Bark));
        // Bark that comes off in long pieces.
        for i in 0..4 {
            let (a, x) = (rng.range(0.45, 0.80), -0.14 + 0.10 * i as f32);
            let b = a + rng.range(0.4, 0.8);
            let k = |y: f32| w(y) / 0.27;
            d.lay(&poly(&[(x * k(a), -a), (x * k(b) - 0.04, -b.min(LONG)), (x * k(b) + 0.05, -(b + 0.05).min(LONG)), (x * k(a) + 0.05, -a - 0.10)]), 0.020 + 0.008 * (i % 2) as f32, quiet(self.wood.shade(if i % 2 == 0 { 0.16 } else { -0.20 })).of(Stuff::Bark).tilt(0.3 - 0.2 * i as f32, 0.0));
        }
        // Stubs of branches.
        d.lay(&poly(&[(0.12, -0.84), (0.34, -0.70), (0.36, -0.78), (0.16, -0.98)]), 0.012, self.wood.shade(0.08).of(Stuff::Bark));
        d.lay(&poly(&[(-0.10, -0.62), (-0.26, -0.46), (-0.29, -0.54), (-0.13, -0.74)]), 0.012, self.wood.shade(-0.06).of(Stuff::Bark));
        for y in [0.92f32, 1.42] {
            let k = w(y) + 0.035;
            d.lay(&poly(&[(-k, -y - 0.055), (k, -y - 0.055), (k, -y + 0.055), (-k, -y + 0.055)]), 0.048, self.iron.foil(0.5));
            for x in [-0.6, 0.0, 0.6] {
                d.lay(&moved(&disc(0.026, 6), vec2(x * k, -y)), 0.062, self.iron.shade(0.45));
            }
        }
        for (x, y) in [(-0.12, 1.16), (0.08, 1.24), (0.14, 1.60), (-0.06, 1.62), (-0.02, 1.08)] {
            d.lay(&moved(&disc(0.036, 7), vec2(x, -y)), 0.040, self.iron.shade(0.35).tilt(-0.2, 0.3));
        }
        // Rope around the grip.
        for i in 0..4 {
            let y = -0.16 + 0.10 * i as f32;
            d.lay(&poly(&[(-0.09, -y - 0.045), (0.09, -y - 0.015), (0.09, -y + 0.045), (-0.09, -y + 0.015)]), 0.022 + 0.006 * (i % 2) as f32, self.bone.shade(-0.45).of(Stuff::Strips));
        }
        d
    }

    fn chain(&self) -> Arc<Model> {
        let mut d = Desk::new(0.03);
        d.thick = 0.012;
        for i in 0..5 {
            let x = (i as f32 + 0.5) / 5.0;
            let ring = |a: f32, b: f32| -> Line { (0..8).map(|k| { let v = Vec2::angled(k as f32 / 8.0 * TAU); vec2(x + v.x * a, v.y * b) }).collect() };
            if i % 2 == 0 {
                d.lay_open(&ring(0.135, 0.5), &[ring(0.065, 0.22)], 0.006, self.iron.foil(0.5));
            } else {
                d.lay(&poly(&[(x - 0.13, -0.16), (x + 0.13, -0.16), (x + 0.13, 0.16), (x - 0.13, 0.16)]), 0.018, self.iron.shade(0.12).foil(0.5));
            }
        }
        d.done()
    }
}

impl Troll {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        let skin = mix_rgb(screen(hues[Hue::Stone2]), screen(hues[Hue::Leaf1]), 0.42);
        let skin = against(hues, skin);
        let h = Hide {
            skin: Paint { edge: mix_rgb(skin, [1.0, 0.97, 0.90], 0.42), ..Paint::fade(skin, mix_rgb(skin, [0.04, 0.03, 0.05], 0.22)) }.of(Stuff::Crumpled),
            belly: Paint::new(mix_rgb(skin, screen(hues[Hue::Stone]), 0.55)).shade(0.10).of(Stuff::Crumpled),
            moss: ink(hues, Hue::Turf).of(Stuff::Rough),
            bone: Paint::new([0.92, 0.87, 0.74]),
            iron: Paint::new([0.27, 0.26, 0.29]),
            wood: ink(hues, Hue::Trunk).shade(0.05),
        };
        let mut b = Brute::new(BONES, size, &STAND, rng);
        b.body.joint(Some(ARM[FAR] + 2), 0.0, -0.14);
        b.turns.push(0.0);
        b.angles.push(0.0);
        let upper = h.flesh(rng, &limb(0.93, 0.44, 0.44, 0.30), 0.02).done();
        let fore = {
            let mut d = h.flesh(rng, &limb(0.92, 0.32, 0.42, 0.28), 0.05);
            // A shackle it has torn off a wall.
            d.lay(&poly(&[(-0.21, -0.86), (0.20, -0.86), (0.21, -0.70), (-0.22, -0.70)]), 0.062, h.iron.foil(0.55));
            for x in [-0.12, 0.10] {
                d.lay(&moved(&disc(0.028, 6), vec2(x, -0.78)), 0.076, h.iron.shade(0.5));
            }
            h.warts(&mut d, rng, &[(-0.10, -0.30), (0.02, -0.42), (-0.13, -0.50)], 0.062);
            d.done()
        };
        let far_fore = h.flesh(rng, &limb(0.92, 0.32, 0.42, 0.28), 0.05).done();
        let thigh = h.flesh(rng, &limb(0.62, 0.50, 0.48, 0.34), -0.02).done();
        let shin = {
            let mut d = h.flesh(rng, &limb(0.58, 0.34, 0.38, 0.28), 0.03);
            d.lay(&poly(&[(-0.17, -0.30), (0.18, -0.24), (0.19, -0.17), (-0.18, -0.22)]), 0.062, h.wood.shade(0.20).of(Stuff::Cloth));
            d.lay(&poly(&[(-0.18, -0.42), (0.17, -0.34), (0.18, -0.26), (-0.18, -0.33)]), 0.070, h.wood.shade(0.08).of(Stuff::Cloth));
            d.done()
        };
        let foot = {
            let mut d = Desk::new(0.012);
            for i in 0..3 {
                let x = 0.30 + 0.10 * i as f32;
                d.lay(&poly(&[(x - 0.07, -0.16), (x + 0.12, -0.16), (x + 0.09, -0.07), (x - 0.05, -0.04)]), 0.012 * i as f32, h.bone.shade(-0.35));
            }
            boulder(&mut d, rng, &poly(&[(-0.28, -0.16), (0.40, -0.16), (0.46, -0.07), (0.24, 0.05), (0.10, 0.14), (-0.18, 0.13), (-0.31, -0.02)]), h.skin.shade(-0.05), 0.55);
            d.done()
        };
        let (open, fist) = (h.hand(rng, false), h.hand(rng, true));
        for (side, z) in [(FAR, [-0.27, -0.25, -0.17, -0.20, -0.17, -0.22]), (NEAR, [0.15, 0.20, 0.22, 0.02, 0.05, 0.03])] {
            let parts = [(ARM[side], z[0], &upper), (ARM[side] + 1, z[1], if side == FAR { &far_fore } else { &fore }), (ARM[side] + 2, z[2], if side == FAR { &fist } else { &open }), (LEG[side], z[3], &thigh), (LEG[side] + 1, z[4], &shin), (LEG[side] + 2, z[5], &foot)];
            for (joint, z, m) in parts {
                if side == FAR { b.body.far(joint, z, Arc::clone(m)) } else { b.body.add(joint, z, Arc::clone(m)) }
            }
        }
        b.body.sheet(CLUB, -0.235, h.club(rng));
        b.body.sheet(HIPS, -0.12, h.hips(rng));
        b.body.sheet(BELLY, -0.08, h.paunch(rng));
        b.body.sheet(CHEST, -0.05, h.chest(rng));
        let fire = screen(hues[Hue::Fire]);
        b.body.sheet(JAW, 0.055, h.jaw());
        b.body.sheet(HEAD, 0.075, h.head(rng, mix_rgb(fire, [1.0, 0.9, 0.5], 0.35)));
        let mut rags = Fringe::default();
        let hide = Paint::new(mix_rgb(h.wood.top, screen(hues[Hue::Earth0]), 0.5)).of(Stuff::Cloth);
        let hair = quiet(h.moss.shade(-0.34)).of(Stuff::Bark);
        let cloth: Vec<Arc<Model>> = (0..3).map(|i| shred(rng, hide.shade(-0.30 + 0.08 * i as f32), hide.shade(0.02 + 0.08 * i as f32))).collect();
        let locks: Vec<Arc<Model>> = (0..3).map(|i| shred(rng, hair, hair.shade(0.16 + 0.05 * i as f32))).collect();
        for (i, (x, y, long, z)) in [(-0.44, -0.02, 0.62, 0.010), (-0.22, -0.08, 0.74, 0.024), (0.02, -0.10, 0.80, 0.014), (0.26, -0.06, 0.70, 0.026), (0.44, 0.0, 0.56, 0.008)].into_iter().enumerate() {
            rags.add(Arc::clone(&cloth[i % 3]), size, Hang { joint: HIPS, at: vec2(x, y), way: 0.02 + 0.10 * x, stiff: 5.0, long, wide: [0.27, 0.32, 0.22], z: z - 0.045, light: 0.95 });
        }
        for (i, (joint, x, y, way, long, z)) in [
            (HEAD, -0.10, 0.40, -1.75, 0.56, 0.060),
            (HEAD, -0.28, 0.30, -1.45, 0.66, 0.066),
            (HEAD, -0.38, 0.10, -1.10, 0.62, 0.060),
            (CHEST, -0.60, 1.16, -1.50, 0.50, -0.055),
            (CHEST, -0.92, 0.78, -1.05, 0.58, -0.060),
            (CHEST, -0.90, 0.40, -0.70, 0.54, -0.055),
            (JAW, 0.12, -0.20, 0.0, 0.46, 0.050),
            (JAW, 0.28, -0.24, 0.1, 0.38, 0.056),
        ].into_iter().enumerate() {
            rags.add(Arc::clone(&locks[i % 3]), size, Hang { joint, at: vec2(x, y), way, stiff: 26.0, long, wide: [0.14, 0.15, 0.07], z, light: 1.0 });
        }
        rags.add(h.chain(), size, Hang { joint: ARM[NEAR] + 1, at: vec2(-0.16, -0.80), way: 0.0, stiff: 0.0, long: 0.62, wide: [0.13, 0.13, 0.13], z: 0.275, light: 1.0 });
        Self {
            b,
            rags,
            club: Spring { x: CARRY, v: 0.0 },
            grip: 0.0,
            fall: Spring::default(),
            slabs: Slabs::new(hues, rng),
            crumbs: Crumbs::default(),
            wood: [h.wood.top, mix_rgb(h.wood.top, [0.95, 0.85, 0.65], 0.45)],
            skin: [h.moss.top, h.skin.top],
            soil: soil(hues),
            eye: hues[Hue::Fire],
            thud: false,
        }
    }

    /// Where the far hand is when the club lies on the ground in front of it.
    fn low(&self, s: &Scene<'_>) -> Vec2 {
        let p = self.b.there(vec2(0.86, 0.0));
        vec2(p.x, s.land.y(p.x) + 0.92 * self.b.size)
    }

    /// The angle at which the club touches the ground, seen from a hand that is `high` above it.
    fn rests(high: f32) -> f32 {
        ((high - 0.24) / LONG).clamp(-1.0, 1.0).acos()
    }

    /// What it wants to look like, how it gets there, and which way the club shall point.
    fn pose(&self, s: &Scene<'_>) -> (Pose, Urge, f32) {
        let b = &self.b;
        let t = b.since;
        let mut calm = b.alive(STAND);
        // The arm with the club swings less.
        calm.arms[FAR].way = lerp(calm.arms[FAR].way, STAND.arms[FAR].way, 0.75);
        calm.arms[FAR].long = STAND.arms[FAR].long;
        let carry = CARRY + 0.05 * noise1(b.time * 0.7) + 0.35 * b.sag.x;
        let shiver = |k: f32, salt: f32| k * noise1(b.time * 11.0 + salt);
        let on_club = |hand: f32| b.toward(NEAR, b.point(CLUB, 0.0, 0.20), hand);
        match b.deed {
            Deed::WindUp => {
                if t < 0.26 {
                    // It takes the club with both hands and goes down with it.
                    let p = Pose { hip: vec2(0.06, -0.36), belly: 0.44, chest: 0.46, head: -0.10, jaw: 0.1, arms: [on_club(0.0), arm(0.62, 0.62, 0.1)] };
                    return (p, Urge::Flow(2.4, 2.3, 0.8), CARRY - 0.25);
                }
                let k = smoothstep(0.35, 1.0, t);
                let p = Pose {
                    hip: vec2(-0.42 + shiver(0.02 * k, 1.0), -0.14 + shiver(0.015 * k, 2.0)),
                    belly: -0.20 + shiver(0.02 * k, 3.0),
                    chest: -0.32 + shiver(0.03 * k, 4.0),
                    head: 0.02,
                    jaw: 0.45 + shiver(0.08 * k, 5.0),
                    arms: [on_club(0.1), arm(3.62 + shiver(0.05 * k, 6.0), 0.80, 0.2)],
                };
                (p, Urge::Flow(1.35, 1.5, 0.74), -1.36 + shiver(0.05 * k, 7.0))
            }
            Deed::Blow => {
                let hand = self.low(s);
                let far = b.toward(FAR, hand, 0.0);
                let p = Pose { hip: vec2(0.58, -0.40), belly: 0.64, chest: 0.50, head: -0.05, jaw: 0.8, arms: [on_club(0.0), far] };
                let club = Self::rests(0.92) - TAU;
                if t < HIT {
                    (p, Urge::Hurl, club)
                } else if t < 0.62 {
                    (Pose { hip: vec2(0.56, -0.52), belly: 0.72, chest: 0.58, head: 0.10, ..p }, Urge::Flow(3.0, 3.0, 0.5), club)
                } else {
                    // Out of the earth and back over the shoulder: that takes a while.
                    let up = Pose { hip: vec2(-0.20, -0.26), belly: 0.10, chest: 0.12, head: 0.02, jaw: 0.3, arms: [on_club(0.0), arm(1.30, 0.70, 0.2)] };
                    let k = smoothstep(0.95, 1.5, t);
                    (up.mix(&calm, k), Urge::Flow(1.0, 1.1, 0.8), lerp(-3.7, carry, k))
                }
            }
            Deed::Hurt if t < 0.17 => (Pose { hip: vec2(-0.42, -0.08), belly: -0.30, chest: -0.32, head: -0.70, jaw: 0.9, arms: [arm(1.55, 0.80, -0.4), arm(1.9, 0.75, -0.3)] }, Urge::Flow(5.0, 4.2, 0.65), CARRY - 0.9),
            Deed::Hurt => (Pose { hip: vec2(-0.20, -0.26), belly: 0.40, chest: 0.36, head: 0.30, jaw: 0.5, arms: [b.toward(NEAR, b.point(BELLY, 0.50, 0.30), 0.6), arm(0.7, 0.6, 0.0)] }, Urge::Flow(1.5, 1.8, 0.6), carry),
            Deed::Roar if t < 0.30 => (Pose { hip: vec2(-0.02, -0.38), belly: 0.44, chest: 0.48, head: 0.55, jaw: 0.0, arms: [arm(0.5, 0.60, 0.5), arm(0.8, 0.50, 0.2)] }, Urge::Flow(2.6, 2.6, 0.8), CARRY - 0.3),
            Deed::Roar if t < 1.35 => {
                let p = Pose {
                    hip: vec2(0.06, 0.0 + shiver(0.02, 1.0)),
                    belly: -0.14 + shiver(0.03, 2.0),
                    chest: -0.20 + shiver(0.04, 3.0),
                    head: -0.48 + shiver(0.10, 4.0),
                    jaw: 1.0 + shiver(0.12, 5.0),
                    arms: [arm(-0.62 + shiver(0.06, 6.0), 0.72, 1.0), arm(2.72 + shiver(0.10, 7.0), 0.96, 0.0)],
                };
                (p, Urge::Flow(3.0, 2.6, 0.55), -3.02 + shiver(0.16, 8.0))
            }
            Deed::Breathe { .. } => {
                // It thinks. That itches: it scratches for a moment, stops, and goes on somewhere else.
                let itch = smoothstep(-0.35, 0.05, noise1(b.time * 1.1 + 3.0));
                let place = b.point(HEAD, -0.14 + 0.14 * noise1(b.time * 0.45), 0.52);
                let rub = vec2((b.time * 27.0 + 2.0 * noise1(b.time * 2.0)).sin(), (b.time * 27.0 + 1.2).cos() * 0.5) * (0.075 * itch * b.size);
                let mut p = calm;
                p.head = -0.20 + 0.16 * noise1(b.time * 0.6 + 8.0) + 0.05 * itch;
                p.chest += 0.10;
                p.jaw = 0.18 + 0.14 * noise1(b.time * 0.8);
                p.arms[NEAR] = b.toward(NEAR, place + rub, 1.2);
                (p, Urge::Flow(1.5, if t < 0.5 { 2.0 } else { 7.0 }, 0.8), carry)
            }
            Deed::Rest => {
                let base = Pose { hip: vec2(-0.12, -0.88), belly: 0.10, chest: 0.36, head: 0.06, jaw: 0.04, arms: [STAND.arms[NEAR], arm(0.36, 0.45, 0.3)] };
                let mut p = b.alive(base);
                // A sigh now and then lifts the whole back.
                let sigh = smoothstep(0.35, 0.9, noise1(b.time * 0.33 + 5.0));
                p.chest -= 0.14 * sigh;
                p.hip.x = base.hip.x;
                p.head = base.head + 0.10 * noise1(b.time * 0.31 + 2.0) - 0.10 * sigh;
                p.arms[FAR] = base.arms[FAR];
                p.arms[NEAR] = b.toward(NEAR, b.point(JAW, 0.22, -0.42), 0.75);
                (p, Urge::Flow(1.3, if t < 1.0 { 1.6 } else { 4.5 }, 0.8), -3.02)
            }
            Deed::Fall => {
                let k = self.fall.x;
                let wild = (t * 8.0).sin() * (1.0 - smoothstep(0.7, 1.1, t));
                let p = Pose { hip: vec2(-0.10, -0.06), belly: -0.16, chest: -0.14 + 0.25 * k, head: -0.55 + 0.5 * smoothstep(1.2, 1.6, k), jaw: 0.7, arms: [arm(1.9 + 0.7 * wild + 0.9 * k, 0.92, 0.0), arm(2.6 - 0.5 * wild + 0.5 * k, 0.95, 0.0)] };
                (p, Urge::Flow(2.0, 2.2, 0.6), -3.3)
            }
            _ => (calm, Urge::Flow(1.3, 1.25, 0.65), carry),
        }
    }

    fn two_hands(&self) -> bool {
        match self.b.deed {
            Deed::WindUp => self.b.since > 0.05,
            Deed::Blow => self.b.since < 1.05,
            _ => false,
        }
    }
}

impl Beast for Troll {
    fn at(&self) -> Vec2 {
        self.b.at
    }

    fn put(&mut self, at: Vec2) {
        self.rags.shift(at - self.b.at);
        self.b.put(at);
    }

    fn face(&mut self, side: f32) {
        self.b.face(side);
    }

    fn depth(&mut self, z: f32) {
        self.b.z = z;
    }

    fn size(&self) -> [f32; 2] {
        [1.2 * self.b.size, 3.6 * self.b.size]
    }

    fn tell(&mut self, deed: Deed) {
        self.b.tell(deed);
        if deed != Deed::Fall {
            self.thud = false;
        }
    }

    fn deed(&self) -> Deed {
        self.b.deed
    }

    fn landed(&self) -> bool {
        self.b.landed
    }

    fn mouth(&self) -> Vec2 {
        self.b.point(JAW, 0.50, 0.02)
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        let (dt, size) = (s.dt, self.b.size);
        let sits = self.b.deed == Deed::Rest;
        if self.b.fresh() && sits {
            // It sat there long before anybody came.
            self.b.gait.home = SEAT;
            for _ in 0..150 {
                let (pose, _, club) = self.pose(s);
                self.club.x = club;
                self.b.tool = club;
                self.b.step(&Scene { dt: 1.0 / 60.0, ..*s }, &pose, Urge::Flow(3.0, 3.0, 1.0));
            }
        }
        self.b.tick(dt, [2.0, 1.0, 1.75]);
        let t = self.b.since;
        self.b.gait.home = match self.b.deed {
            Deed::Rest => SEAT,
            Deed::Blow if t < 1.2 => [0.78, -0.42],
            Deed::WindUp => [0.26, -0.46],
            Deed::Hurt => [0.10, -0.62],
            _ => [BONES.apart, -BONES.apart],
        };
        let (pose, urge, club) = self.pose(s);
        match urge {
            Urge::Hurl => hurl(&mut self.club, club, t, dt, 3.4),
            Urge::Flow(..) => {
                let hz = match self.b.deed { Deed::Blow if t < 0.62 => 6.0, Deed::Blow => 1.1, Deed::WindUp => 1.5, Deed::Roar | Deed::Hurt => 2.0, _ => 1.4 };
                self.club.step(club, hz, 0.62, dt);
            }
        }
        // Nothing goes through the road.
        let hand = self.b.here(self.b.point(ARM[FAR] + 2, 0.0, -0.14));
        let edge = Self::rests(hand.y);
        let turn = (self.club.x + PI).rem_euclid(TAU) - PI;
        if turn.abs() < edge && self.b.tip < 0.3 {
            self.club.x += (edge - turn.abs()) * turn.signum();
            self.club.v = 0.0;
        }
        // It falls like a tree: slowly, then all at once, and jumps once more.
        if self.b.deed == Deed::Fall {
            if t > 0.22 && self.fall.x < 1.52 {
                self.fall.v += (1.1 + 9.0 * self.fall.x.sin()) * dt;
            }
            self.fall.x += self.fall.v * dt;
            if self.fall.x >= 1.52 {
                self.fall.x = 1.52;
                let hard = self.fall.v;
                self.fall.v = if hard > 0.9 { -0.16 * hard } else { 0.0 };
                if !self.thud {
                    self.thud = true;
                    self.b.sag.v -= 0.8;
                    for i in 0..5 {
                        let p = self.b.there(vec2(-0.6 - 0.75 * i as f32, 0.0));
                        let at = vec2(p.x, s.land.y(p.x));
                        self.crumbs.throw(rng, at, self.b.z + 0.2, Burst { many: 7, size: 0.08 * size, way: vec2(0.0, 2.0), wild: 2.4, colors: self.soil, light: 0.0, shape: Shape::Shred });
                    }
                    let p = self.b.there(vec2(-2.4, 0.0));
                    self.slabs.raise(rng, s.land, p.x, self.b.z, 1.5 * size, 6, 0.55 * size, 0.5);
                }
            }
        } else {
            self.fall.step(0.0, 0.9, 1.0, dt);
        }
        self.b.tip = self.fall.x;
        self.b.lift = 0.50 * self.fall.x.sin();
        self.b.tool = self.club.x;
        // The near hand helps when it gets heavy.
        self.grip = (self.grip + if self.two_hands() { dt } else { -dt } / 0.24).clamp(0.0, 1.0);
        self.b.helps = smoothstep(0.0, 1.0, self.grip);
        if self.b.landed {
            self.b.holds[FAR] = Some(self.low(s));
        } else if self.b.deed != Deed::Blow || t > 0.62 {
            self.b.holds[FAR] = None;
        }
        self.b.busy = sits || self.fall.x > 0.05;
        self.b.step(s, &pose, urge);
        let way = self.b.way();
        if self.b.landed {
            let p = self.b.there(vec2(2.15, 0.0));
            let at = vec2(p.x, s.land.y(p.x));
            self.b.sag.v -= 1.4;
            self.slabs.raise(rng, s.land, at.x, self.b.z, 0.95 * size, 7, 0.70 * size, 0.55);
            self.crumbs.throw(rng, at, self.b.z + 0.15, Burst { many: 22, size: 0.08 * size, way: vec2(0.8 * way, 3.4), wild: 4.0, colors: self.soil, light: 0.0, shape: Shape::Shred });
            self.crumbs.throw(rng, at, self.b.z + 0.15, Burst { many: 10, size: 0.09 * size, way: vec2(0.4 * way, 2.8), wild: 3.6, colors: self.wood, light: 0.0, shape: Shape::Shred });
        }
        if self.b.deed == Deed::Hurt && t <= dt * 1.5 {
            let at = self.b.point(CHEST, 0.5, 0.4);
            self.crumbs.throw(rng, at, self.b.z + 0.2, Burst { many: 14, size: 0.07 * size, way: vec2(-1.2 * way, 1.6), wild: 3.2, colors: self.skin, light: 0.0, shape: Shape::Shred });
        }
        for i in 0..2 {
            if self.b.gait.hit[i] {
                let x = self.b.gait.feet[i].x;
                let k = 0.8 + 0.12 * self.b.speed.abs();
                self.club.v += 1.2 * k;
                self.crumbs.throw(rng, vec2(x, s.land.y(x)), self.b.z + 0.2, Burst { many: (6.0 * k) as usize, size: 0.06 * size, way: vec2(0.0, 1.2 * k), wild: 1.6 * k, colors: self.soil, light: 0.0, shape: Shape::Shred });
            }
        }
        self.rags.step(s, &self.b.places, vec2(-0.8 * self.b.speed, 0.0));
        self.slabs.step(dt);
        self.crumbs.step(dt, s.land);
    }

    fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>) {
        self.b.body.draw(film, &self.b.places, tone, cut);
        self.rags.draw(film, self.b.z, self.b.size, tone, cut);
        if cut.is_none() && self.b.deed != Deed::Fall {
            let e = self.b.point(HEAD, 0.30, 0.08);
            film.glows.push(Glow::new(Air::Halo, v3(e.x, e.y, self.b.z + 0.3), 0.26 * self.b.size, self.eye.map(|c| c * 0.26)));
        }
        self.slabs.draw(film);
        self.crumbs.draw(film);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tale::saga::air::Scheme;

    #[test]
    fn every_troll_can_be_cut_and_stays_inside_its_budget() {
        for (i, s) in [Scheme::Ember, Scheme::Blood, Scheme::Violet, Scheme::Rust, Scheme::Frost, Scheme::Gilded, Scheme::Wild, Scheme::Moss, Scheme::Bone].into_iter().enumerate() {
            let t = Troll::new(&s.hues(), &mut Rng::new(0.1 * i as f32, 3), 1.0);
            let corners: usize = t.b.body.sheets.iter().map(|s| s.model.corners.len()).sum();
            assert!(corners < 12_000, "{s:?}: {corners}");
            assert!(t.b.body.sheets.iter().all(|s| s.model.corners.iter().all(|c| c.at.iter().all(|v| v.is_finite()))));
        }
    }
}
