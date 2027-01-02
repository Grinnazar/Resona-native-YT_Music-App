//! A spider with legs like scythes. Every foot decides for itself when it has to step, but never while
//! the one beside it is in the air. The body only hangs in between. It can also climb on its thread.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::gait::{card, down, heel, locks, rot};
use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rng, Spring, ease, lerp, mix_rgb, noise1, smoothstep};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::film::{Film, Place, Tone, v3};
use crate::tale::saga::land::Land;
use crate::tale::saga::paper::{Desk, Line, Model, Paint, curve, disc, hex, lay, poly};
use crate::tale::saga::props::ink;
use crate::tale::saga::puppet::{Body, Cut, Scene, reach, stand};

const THORAX: usize = 0;
const BELLY: usize = 1;
const FANG: usize = 2;
const FAR_FANG: usize = 3;
const PALP: usize = 4;
const FAR_PALP: usize = 5;
const HEAD: usize = 6;
/// The first of three joints per leg: the four near legs from the front to the back, then the far ones.
const LEGS: usize = 7;

/// How high the middle of its body hangs over the road at size 1, in metres.
const HIGH: f32 = 0.80;
/// Where the legs hang from the body, where their points stand and how long they are.
const ROOT: [(f32, f32); 8] = [(0.20, 0.03), (0.08, 0.0), (-0.05, 0.0), (-0.17, 0.02), (0.23, 0.08), (0.12, 0.07), (-0.01, 0.07), (-0.13, 0.08)];
const HOME: [f32; 8] = [1.34, 0.70, -0.52, -1.24, 1.12, 0.44, -0.82, -1.46];
const LONG: [f32; 4] = [1.0, 0.90, 0.85, 1.02];
const BONES: [f32; 3] = [0.72, 0.66, 0.82];
/// The end of its body, seen from its waist: that is where the thread comes out.
const SPINNERET: Vec2 = vec2(-1.02, -0.02);
/// So long after the word it strikes.
const HIT: f32 = 0.11;

/// Moods: small springs that carry the body.
const TALL: usize = 0;
const PITCH: usize = 1;
const AHEAD: usize = 2;
const SWING: usize = 3;
const BITE: usize = 4;
const FEEL: usize = 5;

/// Front legs reach to the right, the others to the left.
fn side_of(i: usize) -> f32 {
    if i % 4 < 2 { 1.0 } else { -1.0 }
}

/// How it holds itself.
#[derive(Debug, Clone, Copy)]
struct Stance {
    /// Higher, tilted up at the front, further ahead; the abdomen turned, jaws open, feelers raised.
    moods: [f32; 6],
    /// How far apart the feet stand.
    wide: f32,
    /// Legs in the air: where their point is, seen from the body, and how the scythe is turned.
    tips: [Option<(Vec2, f32)>; 8],
    brisk: f32,
    damp: f32,
}

impl Default for Stance {
    fn default() -> Self {
        Self { moods: [0.0; 6], wide: 1.0, tips: [None; 8], brisk: 2.4, damp: 0.7 }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Foot {
    /// Where its point is in the world, and where it left the ground.
    at: Vec2,
    from: Vec2,
    /// How much of its way through the air is done, and how long that takes.
    air: Option<f32>,
    long: f32,
    /// Nobody puts a foot down in exactly the same place twice.
    odd: f32,
    /// How the scythe is turned, seen from the body.
    toe: f32,
    /// Led by its stance, seen from the body.
    free: Option<[Spring; 2]>,
}

impl Foot {
    fn down(&self) -> bool {
        self.air.is_none() && self.free.is_none()
    }
}

/// How it falls: seconds, height of its body over the road, and how fast that changes.
#[derive(Debug, Clone, Copy, Default)]
struct Fall {
    t: f32,
    high: f32,
    pace: f32,
}

pub struct Spider {
    body: Body,
    thread: Arc<Model>,
    at: Vec2,
    z: f32,
    size: f32,
    speed: Vec2,
    push: f32,
    side: Spring,
    goal: f32,
    feet: [Foot; 8],
    moods: [Spring; 6],
    /// How far it is turned over: on the thread, or on its back.
    turn: Spring,
    slope: f32,
    /// Hangs on its thread, how much of the thread is there, and where that ends.
    hangs: bool,
    spun: f32,
    top: Vec2,
    climb: f32,
    fall: Option<Fall>,
    places: Vec<Place>,
    deed: Deed,
    since: f32,
    time: f32,
    landed: bool,
    set: bool,
    breath: f32,
    bored: f32,
    whim: [f32; 3],
    seed: f32,
}

// ============================================================================
// Paper
// ============================================================================

/// Its shell from the darkest to the palest sheet, the blades, and what glows in between.
struct Shell {
    dark: Paint,
    mid: Paint,
    light: Paint,
    blade: Paint,
    glow: Paint,
}

fn shell(hues: &Hues, rng: &mut Rng) -> Shell {
    let (night, wood, stone, fire) = (ink(hues, Hue::Front), ink(hues, Hue::Trunk), ink(hues, Hue::Stone2), ink(hues, Hue::Fire));
    let tone = rng.signed() * 0.04;
    // Its shell has a breath of the fire inside it.
    let warm = mix_rgb(mix_rgb(wood.top, stone.top, 0.5), fire.top, 0.16);
    let cut = |k: f32, up: f32| Paint::new(mix_rgb(night.top, warm, k)).shade(up + tone);
    let bone = hex(0xF0E6CF);
    Shell { dark: cut(0.14, 0.02), mid: cut(0.46, 0.02), light: cut(0.85, 0.10), blade: Paint::new(mix_rgb(stone.top, bone, 0.55)).edge(hex(0xFFF8E6)), glow: ink(hues, Hue::Fire).glow(0.92) }
}

/// Eight legs from four sets of sheets. `s` is 1 for those that reach to the right.
fn leg(shell: &Shell, long: f32, s: f32, rng: &mut Rng) -> [Arc<Model>; 3] {
    let cut = |p: &[(f32, f32)]| -> Line { p.iter().map(|(x, y)| vec2(*x * s, *y)).collect() };
    let mut thorn = || rng.range(0.85, 1.25);
    let (a, b, c, e, f) = (thorn(), thorn(), thorn(), thorn(), thorn());
    let part = |sheets: [(&[(f32, f32)], f32, Paint); 2]| {
        let mut d = Desk::new(0.010);
        d.on(lay(0.0, 0.0).size(long), |d| {
            for (l, z, p) in sheets {
                d.lay(&cut(l), z, p);
            }
        });
        d.done()
    };
    let femur = part([
        (
            &[
                (-0.055, 0.05), (0.05, 0.06), (0.080, -0.09), (0.066, -0.19), (0.150 * a, -0.27), (0.064, -0.30), (0.062, -0.38), (0.135 * b, -0.46), (0.056, -0.49), (0.052, -0.64), (0.0, -0.75), (-0.052, -0.69), (-0.060, -0.35),
                (-0.075, -0.08),
            ],
            0.0,
            shell.dark.tilt(0.25 * s, 0.0),
        ),
        (&[(-0.020, 0.0), (0.045, 0.0), (0.054, -0.15), (0.038, -0.55), (0.006, -0.68), (-0.022, -0.35)], 0.018, shell.mid.tilt(0.35 * s, 0.15)),
    ]);
    let tibia = part([
        (
            &[
                (-0.055, 0.0), (-0.020, 0.07), (0.055 * c, 0.24), (0.070, 0.03), (0.060, -0.10), (0.135 * c, -0.18), (0.054, -0.21), (0.050, -0.32), (0.112 * e, -0.40), (0.046, -0.43), (0.042, -0.58), (0.0, -0.69), (-0.042, -0.62),
                (-0.052, -0.2),
            ],
            0.0,
            shell.mid.tilt(0.2 * s, 0.0),
        ),
        (&[(-0.020, 0.03), (0.034, 0.13), (0.046, 0.0), (0.036, -0.30), (0.024, -0.56), (0.0, -0.62), (-0.016, -0.25)], 0.018, shell.light.tilt(0.35 * s, 0.2)),
    ]);
    let scythe = part([
        (
            &[
                (-0.055, 0.03), (0.0, 0.08), (0.055 * f, 0.20), (0.075, 0.04), (0.118, -0.13), (0.130, -0.32), (0.108, -0.51), (0.062, -0.68), (0.0, -0.82), (0.018, -0.64), (0.038, -0.46), (0.030, -0.27), (-0.012, -0.11), (-0.060, -0.05),
            ],
            0.0,
            shell.blade.tilt(-0.35 * s, 0.05),
        ),
        (&[(-0.035, 0.03), (0.010, 0.09), (0.045 * f, 0.165), (0.064, 0.03), (0.104, -0.14), (0.116, -0.32), (0.094, -0.51), (0.050, -0.67), (0.074, -0.49), (0.082, -0.31), (0.060, -0.13), (0.006, -0.02)], 0.018, shell.dark.tilt(0.3 * s, 0.1)),
    ]);
    [femur, tibia, scythe]
}

/// The abdomen from the waist at (0, 0) to the left: a dark shell, light under it, and plates with
/// gaps on top, so that the light shows as a jagged pattern.
fn belly(shell: &Shell, rng: &mut Rng) -> Arc<Model> {
    let top = curve(&poly(&[(0.05, 0.08), (-0.08, 0.23), (-0.26, 0.39), (-0.50, 0.45), (-0.74, 0.36), (-0.92, 0.16), (-1.00, -0.02)]), 3);
    let low = curve(&poly(&[(0.05, -0.07), (-0.10, -0.20), (-0.30, -0.32), (-0.54, -0.34), (-0.78, -0.26), (-0.94, -0.13), (-1.00, -0.02)]), 3);
    let n = top.len() - 1;
    let on = |l: &[Vec2], t: f32| {
        let s = (t.clamp(0.0, 1.0) * n as f32).min(n as f32 - 1e-3);
        let i = s as usize;
        l[i] + (l[i + 1] - l[i]) * (s - i as f32)
    };
    // `t` runs from the waist to the end, `u` from the back to the underside.
    let at = |t: f32, u: f32| {
        let (a, b) = (on(&top, t), on(&low, t));
        a + (b - a) * u
    };
    let mut d = Desk::new(0.011);
    // A crest of thorns behind the back.
    for i in 0..7 {
        let t = 0.10 + 0.125 * i as f32 + 0.02 * rng.signed();
        let long = 0.20 * rng.range(0.75, 1.25) * (1.0 - 0.5 * (t - 0.45).abs());
        let p = at(t, 0.05);
        d.on(lay(p.x, p.y).turn(0.25 + 1.1 * t), |d| {
            d.lay(&poly(&[(-0.050, -0.04), (0.050, -0.04), (0.030, long * 0.4), (-0.045, long * 1.25), (-0.030, long * 0.4)]), -0.016 - 0.004 * (i % 2) as f32, shell.mid.shade(0.05 * (i % 3) as f32));
        });
    }
    d.lay(&poly(&[(-0.95, 0.04), (-1.10, 0.05), (-1.00, 0.0), (-1.12, -0.05), (-0.98, -0.05), (-1.06, -0.13), (-0.92, -0.09)]), -0.012, shell.light);
    let mut line = locks(&top, 0.085, 0.045, vec2(-0.045, 0.0), rng);
    let mut back = low.clone();
    back.reverse();
    line.extend(locks(&back, 0.075, 0.060, vec2(-0.03, -0.02), rng));
    d.lay(&line, 0.0, shell.dark);

    // The light, narrow in the middle like an hourglass.
    let mut light: Line = Vec::new();
    let half = |t: f32| 0.17 + 0.19 * (1.0 - smoothstep(0.0, 0.30, (t - 0.52).abs())).mul_add(-0.75, 1.0);
    let steps = 14;
    light.extend((0..=steps).map(|i| 0.10 + 0.82 * i as f32 / steps as f32).map(|t| at(t, 0.5 - half(t))));
    light.extend((0..=steps).rev().map(|i| 0.10 + 0.82 * i as f32 / steps as f32).map(|t| at(t, 0.5 + half(t))));
    d.lay(&light, 0.018, shell.glow);

    // Plates like roof tiles, each folded along the middle.
    let ends = [0.0, 0.17, 0.36, 0.555, 0.75, 1.0];
    let jag: Vec<f32> = (0..9).map(|i| if i % 2 == 0 { 0.0 } else { 1.0 } * rng.range(0.7, 1.2)).collect();
    // A plate ends in a row of teeth that point to the end of the body, most of all in the middle.
    let edge = |t: f32, i: usize| t + 0.075 * (1.0 - (i as f32 / 4.0 - 1.0).abs()) + 0.040 * jag[i];
    for k in 0..5 {
        let (a, b) = (ends[k] + if k > 0 { 0.028 } else { 0.0 }, ends[k + 1]);
        for (from, to, tilt) in [(0usize, 4usize, 0.36), (4, 8, -0.30)] {
            let u = |i: usize| 0.035 + 0.93 * i as f32 / 8.0;
            let mut l: Line = (from..=to).map(|i| at(if k == 4 { 0.985 } else { edge(b, i) }, u(i))).collect();
            l.extend((from..=to).rev().map(|i| at(if k == 0 { 0.02 } else { edge(a, i) }, u(i))));
            let tone = if k % 2 == 0 { shell.mid } else { shell.light };
            d.lay(&l, 0.036, tone.shade(rng.signed() * 0.05).tilt(0.12, tilt));
        }
    }
    d.done()
}

fn thorax(shell: &Shell, rng: &mut Rng) -> Arc<Model> {
    let mut d = Desk::new(0.009);
    d.lay(&poly(&[(0.20, 0.14), (0.13, 0.36 * rng.range(0.9, 1.15)), (0.08, 0.18), (0.0, 0.39 * rng.range(0.9, 1.15)), (-0.04, 0.18), (-0.13, 0.32), (-0.16, 0.10)]), -0.016, shell.mid.shade(0.06));
    d.lay(&poly(&[(-0.26, -0.05), (-0.17, -0.15), (0.0, -0.18), (0.16, -0.15), (0.36, -0.12), (0.46, -0.03), (0.40, 0.09), (0.18, 0.20), (0.02, 0.21), (-0.14, 0.16), (-0.26, 0.07)]), 0.0, shell.dark);
    d.lay(&poly(&[(-0.21, -0.03), (-0.03, -0.01), (0.12, -0.04), (0.22, 0.0), (0.16, -0.12), (0.0, -0.150), (-0.13, -0.125)]), 0.020, shell.mid.tilt(0.0, -0.3));
    d.lay(&poly(&[(-0.22, 0.055), (-0.10, 0.020), (0.04, 0.060), (0.15, 0.025), (0.24, 0.12), (0.17, 0.182), (0.02, 0.192), (-0.13, 0.142)]), 0.024, shell.light.tilt(0.0, 0.35));
    d.done()
}

/// The front of its head: a bundle of eyes, two of them larger than the others, under spiked brows.
fn face(shell: &Shell) -> Arc<Model> {
    let mut d = Desk::new(0.009);
    d.lay(&poly(&[(-0.13, 0.10), (-0.10, -0.06), (0.0, -0.13), (0.11, -0.10), (0.165, 0.0), (0.12, 0.12), (0.0, 0.17)]), 0.0, shell.mid.tilt(0.2, -0.1));
    d.lay(&poly(&[(-0.095, 0.075), (-0.075, -0.045), (0.0, -0.095), (0.090, -0.070), (0.135, 0.005), (0.09, 0.095), (-0.01, 0.12)]), 0.014, Paint::new(hex(0x120E12)));
    let fire = Paint { glow: 1.0, ..shell.glow };
    for (x, y, r, a) in [(0.070, -0.006, 0.044, 0.3), (0.006, 0.040, 0.036, 0.9), (0.086, 0.062, 0.024, 0.0), (0.000, -0.044, 0.026, 0.5), (-0.056, 0.004, 0.028, 1.3), (-0.048, 0.072, 0.022, 0.2), (0.050, -0.074, 0.020, 0.7), (0.120, -0.030, 0.016, 1.1), (-0.060, -0.044, 0.014, 0.1)] {
        d.on(lay(x, y).turn(a).wide(1.2, 0.85), |d| {
            d.lay(&disc(r, 5), 0.024, fire);
        });
    }
    d.lay(&poly(&[(-0.16, 0.09), (-0.02, 0.115), (0.215, 0.105), (0.115, 0.155), (0.06, 0.24), (0.02, 0.170), (-0.06, 0.25), (-0.08, 0.155)]), 0.036, shell.light.tilt(0.1, 0.4));
    d.done()
}

fn cut(hues: &Hues, rng: &mut Rng) -> Body {
    let shell = shell(hues, rng);
    let mut b = Body::default();
    b.joint(None, 0.0, 0.0);
    b.joint(Some(THORAX), -0.19, 0.03);
    b.joint(Some(THORAX), 0.38, -0.11);
    b.joint(Some(THORAX), 0.42, -0.09);
    b.joint(Some(THORAX), 0.30, -0.07);
    b.joint(Some(THORAX), 0.34, -0.04);
    b.joint(Some(THORAX), 0.39, 0.0);
    for i in 0..8 {
        let hip = b.joint(Some(THORAX), ROOT[i].0, ROOT[i].1);
        let knee = b.joint(Some(hip), 0.0, -BONES[0] * LONG[i % 4]);
        b.joint(Some(knee), 0.0, -BONES[1] * LONG[i % 4]);
    }
    b.add(BELLY, -0.03, belly(&shell, rng));
    b.add(THORAX, 0.05, thorax(&shell, rng));
    b.add(HEAD, 0.262, face(&shell));
    let fang = {
        let mut d = Desk::new(0.008);
        d.lay(&poly(&[(0.075, -0.06), (0.095, -0.17), (0.020, -0.36), (0.030, -0.20), (-0.020, -0.09)]), 0.0, shell.blade.tilt(0.3, 0.0));
        d.lay(&poly(&[(-0.065, 0.05), (0.060, 0.05), (0.100, -0.06), (0.070, -0.155), (0.010, -0.120), (-0.045, -0.10)]), 0.014, shell.mid.tilt(0.2, 0.2));
        d.done()
    };
    b.far(FAR_FANG, 0.03, Arc::clone(&fang));
    b.add(FANG, 0.232, fang);
    let palp = {
        let mut d = Desk::new(0.008);
        d.lay(&poly(&[(-0.03, 0.04), (0.05, 0.05), (0.15, 0.17), (0.20, 0.13), (0.30, 0.12), (0.37, -0.08), (0.41, -0.32), (0.31, -0.13), (0.25, 0.02), (0.16, 0.06), (0.02, -0.05)]), 0.0, shell.mid.tilt(0.1, 0.2));
        d.done()
    };
    b.far(FAR_PALP, 0.0, Arc::clone(&palp));
    b.add(PALP, 0.135, palp);
    for (i, long) in LONG.into_iter().enumerate() {
        // The first and the last leg lie in front of those in the middle.
        let near = [0.20, 0.17, 0.155, 0.185][i];
        for (k, m) in leg(&shell, long, side_of(i), rng).into_iter().enumerate() {
            let z = 0.024 * k as f32;
            b.add(LEGS + i * 3 + k, near + z, Arc::clone(&m));
            b.far(LEGS + (i + 4) * 3 + k, z - near - 0.06, m);
        }
    }
    b
}

// ============================================================================
// Movement
// ============================================================================

impl Spider {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        let mut d = Desk::new(0.12);
        d.lay(&poly(&[(0.0, -0.5), (1.0, -0.5), (1.0, 0.5), (0.0, 0.5)]), 0.0, Paint::new(hex(0xEDE6DA)).glow(0.25));
        Self {
            body: cut(hues, rng),
            thread: d.done(),
            at: Vec2::ZERO,
            z: 0.0,
            size,
            speed: Vec2::ZERO,
            push: 0.0,
            side: Spring { x: 1.0, v: 0.0 },
            goal: 1.0,
            feet: Default::default(),
            moods: Default::default(),
            turn: Spring::default(),
            slope: 0.0,
            hangs: false,
            spun: 0.0,
            top: Vec2::ZERO,
            climb: rng.unit() * TAU,
            fall: None,
            places: Vec::new(),
            deed: Deed::Stand,
            since: 0.0,
            time: 0.0,
            landed: false,
            set: false,
            breath: rng.unit() * TAU,
            bored: 1.0,
            whim: [0.0; 3],
            seed: rng.range(0.0, 900.0),
        }
    }

    fn card(&self) -> f32 {
        card(self.side.x)
    }

    /// A small restlessness that never repeats, from -1 to 1.
    fn drift(&self, n: f32, pace: f32) -> f32 {
        noise1(self.time * pace + self.seed + n * 41.3)
    }

    /// Where the middle of its body is, and how far it is turned.
    fn centre(&self) -> Vec2 {
        self.at + vec2(self.moods[AHEAD].x * self.card(), HIGH + self.moods[TALL].x) * self.size
    }

    fn roll(&self) -> f32 {
        self.slope + self.moods[PITCH].x + self.turn.x
    }

    fn local(&self, p: Vec2) -> Vec2 {
        let d = p - self.centre();
        rot(vec2(d.x / (self.card() * self.size), d.y / self.size), -self.roll())
    }

    fn world(&self, p: Vec2) -> Vec2 {
        let d = rot(p, self.roll());
        self.centre() + vec2(d.x * self.card(), d.y) * self.size
    }

    /// Where a foot stands when nothing happens.
    fn home(&self, i: usize, wide: f32) -> f32 {
        self.at.x + self.card() * self.size * (HOME[i] * wide + self.feet[i].odd)
    }

    fn stance(&self) -> Stance {
        let t = self.since;
        let shiver = |n: f32| self.drift(n, 16.0);
        let breath = self.breath.sin();
        let [a, b, _] = self.whim;
        let feel = 0.35 * self.drift(1.0, 1.7) + 0.25 * self.drift(2.0, 4.3);
        let calm = Stance { moods: [0.02 * breath + 0.05 * a + 0.03 * self.drift(3.0, 0.5), 0.05 * b + 0.04 * self.drift(4.0, 0.7), 0.05 * self.drift(5.0, 0.4), 0.05 * breath + 0.06 * self.drift(6.0, 0.6), 0.12 + 0.12 * self.drift(7.0, 1.1), feel], brisk: 1.7, ..Stance::default() };
        if self.hangs {
            return self.dangling(calm);
        }
        match self.deed {
            Deed::Stand => calm,
            Deed::Go { .. } | Deed::Fly { .. } => Stance { moods: [-0.05, -0.02 + 0.03 * self.drift(4.0, 1.3), 0.0, 0.10, 0.2, feel + 0.2], brisk: 2.6, ..calm },
            Deed::WindUp => {
                let up = smoothstep(0.0, 0.35, t);
                let mut s = Stance { moods: [0.16 * up + 0.01 * shiver(1.0), 0.40 * up + 0.015 * shiver(2.0), -0.24 * up, -0.22, 0.55 + 0.12 * shiver(3.0), 0.7 + 0.2 * shiver(4.0)], brisk: 2.8, ..calm };
                s.tips[0] = Some((vec2(1.02 + 0.03 * shiver(5.0), 0.60 + 0.05 * self.drift(6.0, 2.0) + 0.02 * shiver(7.0)), 0.95));
                s.tips[4] = Some((vec2(0.84 + 0.03 * shiver(8.0), 0.86 + 0.06 * self.drift(9.0, 1.7)), 0.75));
                s
            }
            Deed::Blow => {
                let mut s = Stance { moods: [-0.10, -0.10, 0.42, 0.10, 0.9, 0.2], brisk: 8.5, ..calm };
                if t < 0.28 {
                    s.tips[0] = Some((vec2(1.55, -0.56), 0.42));
                    s.tips[4] = Some((vec2(1.32, -0.62), 0.30));
                } else if t < 0.52 {
                    // It drags its prey towards the fangs.
                    let k = smoothstep(0.28, 0.50, t);
                    s.moods = [-0.12, -0.22, lerp(0.36, 0.05, k), 0.05, 0.2 + 0.8 * (1.0 - k), 0.0];
                    s.tips[0] = Some((vec2(lerp(1.45, 0.86, k), -0.62), lerp(0.42, -0.15, k)));
                    s.tips[4] = Some((vec2(lerp(1.25, 0.66, k), -0.66), lerp(0.30, -0.25, k)));
                    s.brisk = 5.0;
                } else {
                    s = Stance { brisk: 2.4, ..calm };
                }
                s
            }
            Deed::Hurt => {
                if t < 0.20 {
                    let mut s = Stance { moods: [-0.20, 0.30, -0.24, -0.45, 1.0, 0.9], brisk: 7.0, ..calm };
                    s.tips[0] = Some((vec2(0.78, 0.36), 0.35));
                    s.tips[4] = Some((vec2(0.62, 0.52), 0.15));
                    s
                } else {
                    Stance { moods: [-0.24, -0.06, -0.10, -0.10, 0.5, -0.2], wide: 0.94, brisk: 2.6, damp: 0.5, ..calm }
                }
            }
            Deed::Roar => {
                // It drums with both front legs, one after the other.
                let up = smoothstep(0.0, 0.25, t) * (1.0 - smoothstep(1.25, 1.55, t));
                let drum = |n: f32| (t * TAU * 3.6 + n + 0.8 * self.drift(n, 1.5)).sin();
                let mut s = Stance { moods: [0.20 * up + 0.02 * shiver(1.0), 0.46 * up, -0.16 * up, -0.35 + 0.16 * shiver(2.0), 1.0, 0.8 + 0.3 * shiver(3.0)], brisk: 3.6, ..calm };
                if t < 1.35 {
                    s.tips[0] = Some((vec2(1.08, 0.50 + 0.30 * drum(0.0)), 0.90 + 0.25 * drum(0.6)));
                    s.tips[4] = Some((vec2(0.92, 0.72 + 0.30 * drum(PI)), 0.75 + 0.25 * drum(PI + 0.6)));
                }
                s
            }
            Deed::Rest => Stance { moods: [-0.40 + 0.012 * breath, 0.02, 0.0, -0.10 + 0.03 * breath, 0.05, 0.3 * feel - 0.4], wide: 0.86, brisk: 1.4, damp: 0.85, ..calm },
            Deed::Breathe { .. } => {
                // The abdomen comes through under the body and aims.
                let up = smoothstep(0.0, 0.35, t);
                let mut s = Stance { moods: [0.46 * up + 0.01 * shiver(1.0), 0.78 * up, -0.20 * up, 1.50 * up + 0.05 * shiver(2.0), 0.7, 0.8], brisk: 3.0, ..calm };
                s.tips[0] = Some((vec2(1.05, 0.30 + 0.05 * self.drift(3.0, 2.0)), 0.80));
                s.tips[4] = Some((vec2(0.90, 0.62 + 0.05 * self.drift(4.0, 2.0)), 0.70));
                s
            }
            Deed::Fall => {
                // On its back the legs close like a fist; they twitch for a while.
                let shut = smoothstep(0.20, 0.75, t);
                let mut s = Stance { moods: [0.0, 0.0, 0.0, 0.10 * shut, 0.6, 0.4], brisk: 3.0, damp: 0.6, ..calm };
                for (i, tip) in s.tips.iter_mut().enumerate() {
                    let (way, n) = (side_of(i), i as f32);
                    let twitch = 0.20 * self.drift(20.0 + n, 7.0) * (-(t - 0.7).max(0.0) * 1.1).exp();
                    let k = LONG[i % 4] * lerp(1.0, 0.86, (n * 0.37).fract());
                    let shape = [(1.30, -0.42), (0.85, -0.60), (-0.80, -0.60), (-1.30, -0.42)][i % 4];
                    let open = vec2(shape.0, shape.1);
                    let closed = vec2(way * (0.20 + 0.10 * (n * 0.61).fract()), -0.66) * k;
                    *tip = Some((open + (closed - open) * shut + vec2(twitch * way, twitch), lerp(0.1, -0.95, shut) * way + twitch));
                }
                s
            }
        }
    }

    /// On the thread: head first when it goes down, hand over hand when it climbs.
    fn dangling(&self, calm: Stance) -> Stance {
        let t = self.since;
        let mut s = Stance { moods: [0.0, 0.10 * self.drift(1.0, 0.7), 0.0, 0.10 * self.drift(2.0, 0.6), 0.25, calm.moods[FEEL]], brisk: 2.4, damp: 0.6, ..calm };
        let pull = self.climb.sin();
        let climbs = self.turn.x > 0.0;
        for (i, tip) in s.tips.iter_mut().enumerate() {
            let n = i as f32;
            let far = if i < 4 { 1.0 } else { -1.0 };
            let step = (self.climb + if i % 2 == 0 { 0.0 } else { PI } + if i < 4 { 0.0 } else { PI }).sin();
            let loose = vec2(0.07 * self.drift(30.0 + n, 0.8), 0.08 * self.drift(40.0 + n, 0.7));
            let holds = if climbs { i % 4 == 0 } else { i % 4 == 3 };
            *tip = Some(if holds {
                // These hold the thread.
                (vec2(side_of(i) * (1.12 + 0.17 * pull * far), 0.10 * far), side_of(i) * far * 1.35)
            } else {
                let p = [(1.12, 0.72), (0.60, 1.06), (-0.42, 1.08), (-1.04, 0.80)][i % 4];
                (vec2(p.0 + 0.10 * step, p.1 * far * (0.94 + 0.06 * step)) + loose, side_of(i) * if far > 0.0 { 2.05 } else { 1.05 })
            });
        }
        match self.deed {
            Deed::WindUp | Deed::Breathe { .. } => {
                let sh = |n: f32| 0.03 * self.drift(n, 16.0);
                s.moods[BITE] = 0.9;
                s.moods[SWING] = -0.35;
                s.tips[0] = Some((vec2(0.80 + sh(1.0), 1.00 + sh(2.0)), 1.7));
                s.tips[4] = Some((vec2(0.80 + sh(3.0), -1.00 + sh(4.0)), 1.4));
            }
            Deed::Blow if t < 0.30 => {
                s.moods[BITE] = 1.0;
                s.moods[AHEAD] = 0.40;
                s.tips[0] = Some((vec2(1.60, 0.30), 1.3));
                s.tips[4] = Some((vec2(1.60, -0.20), 1.7));
                s.brisk = 8.0;
            }
            Deed::Hurt if t < 0.25 => {
                s.moods = [0.0, 0.5, -0.2, -0.5, 1.0, 0.8];
                s.brisk = 6.0;
            }
            Deed::Rest => {
                for (i, tip) in s.tips.iter_mut().enumerate() {
                    let far = if i < 4 { 1.0 } else { -1.0 };
                    if let Some((p, _)) = tip {
                        *p = vec2(p.x * 0.72, p.y.abs().max(0.2) * 0.62 * far);
                    }
                }
            }
            _ => {}
        }
        s
    }

    /// The body goes where it was told to, the feet have to look after themselves.
    fn travel(&mut self, dt: f32, land: &Land) {
        let floor = land.y(self.at.x);
        let old = self.card();
        self.side.step(if self.fall.is_none() { self.goal } else { self.side.x }, 2.3, 0.9, dt);
        let k = self.card() / old;
        for f in &mut self.feet {
            f.at.x = self.at.x + (f.at.x - self.at.x) * k;
            f.from.x = self.at.x + (f.from.x - self.at.x) * k;
        }
        let (size, high) = (self.size, self.centre().y - floor);
        if let Some(fall) = &mut self.fall {
            if fall.t == 0.0 {
                (fall.high, fall.pace) = (high, self.speed.y.min(0.0));
            }
            fall.t += dt;
            // Lying on its back it needs more room than on its feet.
            let over = (1.0 - (self.turn.x + self.slope).cos()) * 0.5;
            let low = lerp(0.30, 0.45, over) * size;
            fall.pace -= 9.81 * smoothstep(0.0, 0.10, fall.t) * dt;
            fall.high += fall.pace * dt;
            if fall.high < low {
                fall.high = low;
                fall.pace = if fall.pace < -0.7 { (-0.38 * fall.pace).max(1.7 * size.sqrt() * f32::from(u8::from(fall.t < 0.5))) } else { 0.0 };
            }
            self.speed.x *= (-dt * 2.5).exp();
            self.at.x += self.speed.x * dt;
            self.at.y = land.y(self.at.x) + (fall.high - HIGH * size).max(0.0);
            self.moods[TALL] = Spring { x: (fall.high / size - HIGH).min(0.0), v: 0.0 };
            self.turn.step(if fall.t < 0.16 { 0.25 } else { 2.80 }, 1.25, 0.55, dt);
            ease(&mut self.spun, 0.0, 0.12, dt);
            return;
        }
        let before = self.speed;
        if let Deed::Fly { to, .. } = self.deed {
            if !self.hangs && to.y > floor + 0.35 * self.size {
                self.hangs = true;
                self.top.x = self.at.x;
            }
        }
        if self.hangs {
            self.hang(dt, floor);
        } else {
            self.run(dt, land);
        }
        ease(&mut self.spun, f32::from(u8::from(self.hangs)), if self.hangs { 0.10 } else { 0.25 }, dt);
        ease(&mut self.push, (self.speed.x - before.x) / dt.max(1e-4), 0.08, dt);
        let slope = if self.hangs { 0.0 } else { land.tilt(self.at.x).atan() * self.card() };
        ease(&mut self.slope, slope, 0.12, dt);
    }

    fn hang(&mut self, dt: f32, floor: f32) {
        let want = match self.deed {
            Deed::Fly { to, pace } => {
                let d = to - self.at;
                let v = d.normalized() * pace.min(d.length() * 3.0);
                // Climbing goes in pulls, letting itself down goes smoothly.
                v * if v.y > 0.1 { 1.0 + 0.5 * (self.climb * 2.0).sin() } else { 1.0 }
            }
            // Down to the road again.
            Deed::Go { .. } => vec2(0.0, -5.5 * self.size.sqrt()),
            _ => Vec2::ZERO,
        };
        self.speed += (want - self.speed) * (1.0 - (-dt * 6.0).exp());
        self.at += self.speed * dt;
        self.climb = (self.climb + dt * (2.6 * self.speed.length() / self.size + 0.5)).rem_euclid(TAU * 32.0);
        // The thread hangs from somewhere above and follows slowly, so that it swings.
        ease(&mut self.top.x, self.at.x, 0.9, dt);
        self.top.y = self.at.y + 14.0 * self.size.max(1.0);
        let head = if self.speed.y > 0.25 { 1.0 } else if self.speed.y < -0.25 || self.turn.x == 0.0 { -1.0 } else { self.turn.x.signum() };
        let lean = (self.top.x - self.at.x).atan2(self.top.y - self.at.y) * self.card().signum();
        self.turn.step(head * FRAC_PI_2 - lean + 0.10 * self.drift(50.0, 0.45), 1.5, 0.62, dt);
        if self.at.y <= floor + 0.02 && self.speed.y < 0.0 {
            self.hangs = false;
            self.moods[TALL].v += 0.45 * self.speed.y / self.size;
            self.speed.y = 0.0;
        }
    }

    fn run(&mut self, dt: f32, land: &Land) {
        let goal = match self.deed {
            Deed::Go { to, pace } => Some((to, pace)),
            Deed::Fly { to, pace } => Some((to.x, pace)),
            _ => None,
        };
        let mut want = 0.0;
        let brake = 16.0 * self.size.sqrt();
        if let Some((to, pace)) = goal {
            let d = to - self.at.x;
            if d.abs() > 0.03 {
                // Never quite even: spiders go in small bursts.
                want = d.signum() * (pace * (1.0 + 0.16 * self.drift(60.0, 1.9))).min((1.6 * brake * d.abs()).sqrt());
            }
        }
        if self.deed == Deed::Hurt && self.since < 0.16 {
            want = -2.6 * self.size.sqrt() * self.side.x.signum();
        }
        self.speed.x += (want - self.speed.x).clamp(-brake * dt, brake * dt);
        self.speed.y = 0.0;
        self.at.x += self.speed.x * dt;
        self.at.y += (land.y(self.at.x) - self.at.y) * (1.0 - (-dt * 16.0).exp());
        self.turn.step(0.0, 1.8, 0.7, dt);
    }

    fn walk(&mut self, dt: f32, land: &Land, s: &Stance, rng: &mut Rng) {
        let (size, v) = (self.size, self.speed.x);
        // How far a foot goes along with the ground, and how far ahead of its place it comes down.
        let stride = 0.66 * size * (1.0 - 0.4 * self.slope.abs().min(1.0));
        let ahead = (v.abs() * 0.22).min(stride * 0.5) * self.card().abs();
        let slack = ahead + 0.10 * size;
        let quick = (0.40 * stride / v.abs().max(0.1)).clamp(0.085, 0.20) * size.sqrt();
        for i in 0..8 {
            if let Some((tip, toe)) = s.tips[i] {
                self.lead(i, dt, land, tip, toe, s);
                continue;
            }
            if self.feet[i].free.take().is_some() {
                self.lift(i, quick * 1.4);
            }
            let home = self.home(i, s.wide);
            let f = self.feet[i];
            let way = side_of(i);
            let mut toe = way * 0.14 + 0.40 * ((f.at.x - home) / (self.card() * size)).clamp(-1.0, 1.0);
            if let Some(a) = f.air {
                let a = a + dt / f.long.max(0.03);
                let to = home + v * (1.0 - a).max(0.0) * f.long + ahead * v.signum();
                let end = vec2(to, land.y(to));
                let foot = &mut self.feet[i];
                if a >= 1.0 {
                    *foot = Foot { at: end, air: None, ..*foot };
                    // The body feels every foot that hits the ground.
                    self.moods[TALL].v -= 0.10;
                    self.moods[PITCH].v += 0.12 * way;
                } else {
                    let far = ((end.x - f.from.x).abs() / stride).min(1.0);
                    // Out in a bow, then the point stabs down.
                    let x = lerp(f.from.x, end.x, 1.0 - (1.0 - a).powf(1.8));
                    let y = lerp(f.from.y, end.y, a) + (0.10 + 0.24 * far) * size * (PI * a.powf(1.35)).sin();
                    (foot.at, foot.air) = (vec2(x, y.max(land.y(x))), Some(a));
                    toe += way * 0.55 * (PI * a).sin();
                }
            }
            let roll = self.roll();
            ease(&mut self.feet[i].toe, toe - roll, 0.04, dt);
        }
        // Whoever is furthest from its place goes first.
        for _ in 0..3 {
            let up = |i: usize| self.feet[i].air.is_some();
            let mut best = (1.0, None);
            for i in (0..8).filter(|i| self.feet[*i].down()) {
                let off = self.feet[i].at.x - self.home(i, s.wide);
                let late = (off + ahead * 0.0).abs() / slack * if off * v < 0.0 || v.abs() < 0.2 { 1.0 } else { 0.55 };
                let side = i & 4;
                let beside = [(i + 3) % 4, (i + 1) % 4].into_iter().filter(|n| n.abs_diff(i % 4) == 1).any(|n| up(side + n)) || up(i ^ 4);
                let stretched = (self.local(self.feet[i].at) - vec2(ROOT[i].0, ROOT[i].1)).length() > 0.93 * LONG[i % 4] * BONES.iter().sum::<f32>();
                let may = !beside && (0..8).filter(|n| up(*n)).count() < 4 || late > 1.9 || stretched;
                if may && (late > best.0 || stretched) {
                    best = (late.max(best.0), Some(i));
                }
            }
            let Some(i) = best.1 else { break };
            self.feet[i].odd = rng.signed() * 0.07;
            self.lift(i, quick * rng.range(0.9, 1.15));
        }
    }

    fn lift(&mut self, i: usize, long: f32) {
        let f = &mut self.feet[i];
        (f.from, f.air, f.long) = (f.at, Some(0.0), long);
    }

    /// A leg that threatens, strikes or holds the thread.
    fn lead(&mut self, i: usize, dt: f32, land: &Land, tip: Vec2, toe: f32, s: &Stance) {
        let now = self.local(self.feet[i].at);
        let mut free = self.feet[i].free.unwrap_or([Spring { x: now.x, v: 0.0 }, Spring { x: now.y, v: 0.0 }]);
        // No two legs are equally quick.
        let hz = s.brisk * lerp(1.0, 1.35, (i as f32 * 0.618).fract());
        let p = vec2(free[0].step(tip.x, hz, 0.62, dt), free[1].step(tip.y, hz, 0.62, dt));
        let mut at = self.world(p);
        let floor = land.y(at.x);
        if at.y < floor {
            at.y = floor;
            let q = self.local(at);
            free = [Spring { x: q.x, v: free[0].v * 0.5 }, Spring { x: q.y, v: 0.0 }];
        }
        let f = &mut self.feet[i];
        (f.at, f.free, f.air) = (at, Some(free), None);
        ease(&mut f.toe, toe, 0.30 / hz, dt);
    }

    fn sway(&mut self, dt: f32, s: &Stance) {
        let mut want = s.moods;
        if self.fall.is_none() && !self.hangs {
            let up = |i: usize| f32::from(u8::from(self.feet[i].air.is_some()));
            let (front, back) = (up(0) + up(1) + up(4) + up(5), up(2) + up(3) + up(6) + up(7));
            // Where a leg is missing the body sinks, and it leans to where most of the feet are.
            want[TALL] -= 0.022 * (front + back);
            want[PITCH] -= 0.030 * (front - back);
            let c = self.card() * self.size;
            let lean: f32 = (0..8).filter(|i| self.feet[*i].down()).map(|i| (self.feet[i].at.x - self.home(i, s.wide)) / c).sum::<f32>() / 8.0;
            want[AHEAD] += 0.30 * lean.clamp(-0.4, 0.4);
            let push = self.push * self.side.x.signum() / 9.81;
            want[PITCH] += 0.10 * push.clamp(-1.5, 1.5);
            // The abdomen is heavy, it stays behind.
            self.moods[SWING].v -= 1.6 * push.clamp(-2.0, 2.0) * dt + 0.5 * self.moods[TALL].v * dt;
        }
        for (i, (m, w)) in self.moods.iter_mut().zip(want).enumerate() {
            let hz = s.brisk * [1.0, 1.0, 1.0, 0.85, 1.8, 1.6][i];
            if i != TALL || self.fall.is_none() {
                m.step(w, hz, s.damp * [1.0, 1.0, 1.0, 0.55, 0.9, 0.7][i], dt);
            }
        }
    }

    fn compose(&mut self) {
        let mut t = [0.0; LEGS + 24];
        t[BELLY] = self.moods[SWING].x;
        let (bite, feel) = (self.moods[BITE].x, self.moods[FEEL].x);
        t[FANG] = bite * 0.75;
        t[FAR_FANG] = bite * 0.55 - 0.05;
        t[PALP] = feel;
        t[HEAD] = 0.10 * feel - 0.06 * bite;
        t[FAR_PALP] = feel * 0.6 + 0.25 * self.drift(70.0, 2.3);
        // On the thread it is seen from above: the far legs are on the other side of the body.
        let split = smoothstep(0.35, 1.25, self.turn.x.abs()) * f32::from(u8::from(self.fall.is_none()));
        for i in 0..8 {
            let long = LONG[i % 4];
            let (from, foot) = (vec2(ROOT[i].0, ROOT[i].1), self.local(self.feet[i].at));
            let [a, b, c] = BONES.map(|v| v * long);
            let toe = heel(from, foot, c, a + b, self.feet[i].toe);
            let ankle = foot - down(toe) * c;
            let bend = -side_of(i);
            let [up, low] = reach(from, ankle, a, b, bend);
            let flip = if i < 4 { 0.0 } else { split };
            let other = reach(from, ankle, a, b, -bend);
            let (up, low) = (lerp(up, other[0], flip), lerp(low, other[1], flip));
            let j = LEGS + i * 3;
            (t[j], t[j + 1], t[j + 2]) = (up, low, toe - up - low);
        }
        let c = self.centre();
        self.places = self.body.places(&stand(v3(c.x, c.y, self.z), self.side.x, self.size, self.roll()), &t);
    }

    /// A point of one of its joints in the world.
    fn point(&self, joint: usize, p: Vec2) -> Vec2 {
        self.places.get(joint).map_or(self.at, |m| {
            let q = m.point(v3(p.x, p.y, 0.0));
            vec2(q.x, q.y)
        })
    }
}

impl Beast for Spider {
    fn at(&self) -> Vec2 {
        self.at
    }

    fn put(&mut self, at: Vec2) {
        self.at = at;
        self.set = false;
    }

    fn face(&mut self, side: f32) {
        if side != 0.0 {
            self.goal = side.signum();
        }
    }

    fn depth(&mut self, z: f32) {
        self.z = z;
    }

    fn size(&self) -> [f32; 2] {
        [1.45 * self.size, 1.5 * self.size]
    }

    fn tell(&mut self, deed: Deed) {
        let same = std::mem::discriminant(&deed) == std::mem::discriminant(&self.deed);
        self.deed = deed;
        if !same || deed == Deed::Hurt && self.since > 0.15 {
            self.since = 0.0;
            self.fall = (deed == Deed::Fall).then(Fall::default);
        }
    }

    fn deed(&self) -> Deed {
        self.deed
    }

    fn landed(&self) -> bool {
        self.landed
    }

    fn mouth(&self) -> Vec2 {
        // Webs come from the other end.
        if matches!(self.deed, Deed::Breathe { .. }) && !self.hangs { self.point(BELLY, SPINNERET) } else { self.point(FANG, vec2(0.02, -0.30)) }
    }

    fn breath(&self) -> f32 {
        if matches!(self.deed, Deed::Breathe { .. }) { smoothstep(0.35, 0.65, self.since) } else { 0.0 }
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        if s.dt <= 0.0 {
            return;
        }
        if !self.set {
            // All feet on the ground.
            self.set = true;
            self.speed = Vec2::ZERO;
            self.hangs = self.at.y > s.land.y(self.at.x) + 0.4 * self.size;
            self.top.x = self.at.x;
            for i in 0..8 {
                let x = self.home(i, 1.0);
                self.feet[i] = Foot { at: vec2(x, s.land.y(x)), toe: side_of(i) * 0.14, ..Foot::default() };
            }
        }
        let before = self.since;
        self.since += s.dt;
        self.time = s.time;
        let end = match self.deed {
            Deed::Blow => 0.95,
            Deed::Hurt => 0.70,
            Deed::Roar => 1.65,
            _ => f32::MAX,
        };
        if self.since > end {
            self.tell(Deed::Stand);
        }
        self.landed = self.deed == Deed::Blow && before < HIT && self.since >= HIT;
        self.breath = (self.breath + s.dt * (2.2 + 0.9 * self.speed.length().min(6.0))).rem_euclid(TAU);
        self.bored -= s.dt;
        if self.bored < 0.0 {
            self.bored = rng.range(0.5, 2.6);
            self.whim = std::array::from_fn(|_| rng.signed());
            // Standing still it feels the ground with one foot.
            let i = rng.below(8);
            if matches!(self.deed, Deed::Stand | Deed::Rest | Deed::WindUp) && self.feet.iter().all(Foot::down) {
                self.feet[i].odd = rng.signed() * 0.10;
                self.lift(i, rng.range(0.16, 0.34));
            }
        }
        let n = (s.dt / 0.0105).ceil().clamp(1.0, 24.0);
        for _ in 0..n as usize {
            let h = s.dt / n;
            let stance = self.stance();
            self.travel(h, s.land);
            self.walk(h, s.land, &stance, rng);
            self.sway(h, &stance);
        }
        self.compose();
    }

    fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>) {
        self.body.draw(film, &self.places, tone, cut);
        if self.spun > 0.02 && cut.is_none() {
            let from = self.point(BELLY, SPINNERET);
            let to = from + (vec2(self.top.x, self.top.y) - from) * self.spun;
            let wide = 0.045 * self.size.max(0.7);
            let points = [0.0, 0.5, 1.0].map(|k| [lerp(from.x, to.x, k), lerp(from.y, to.y, k), self.z - 0.06 * self.size, wide]);
            film.chain(&self.thread, &points, 0.0, tone);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::gait::trial;
    use super::*;

    #[test]
    fn spiders_can_be_cut_in_every_scheme() {
        trial::paper("spider", |h, r| Spider::new(h, r, 1.0).body.sheets.iter().map(|s| (s.z, Arc::clone(&s.model))).collect());
    }

    #[test]
    fn a_spider_can_do_everything_on_a_steep_road() {
        trial::deeds("spider", &mut Spider::new(&trial::hues(), &mut Rng::new(0.2, 1), 1.0));
    }

    #[test]
    fn scythes_stand_still_while_they_carry() {
        for (slope, pace) in [(0.0, 0.8), (0.0, 2.5), (0.0, 6.0), (0.35, 2.0)] {
            let (land, mut rng) = trial::road(slope);
            let mut s = Spider::new(&trial::hues(), &mut rng, 1.0);
            s.put(vec2(-20.0, land.y(-20.0)));
            s.tell(Deed::Go { to: 1e4, pace });
            let mut time = 0.0;
            for i in 0..240 {
                let old = s.feet;
                trial::run(&mut s, &land, &mut rng, &mut time, 0.025, |_| {});
                let least = if pace > 5.0 { 1 } else { 2 };
                assert!(s.feet.iter().filter(|f| f.down()).count() >= least, "it flies at {pace} m/s");
                for n in (0..8).filter(|n| i > 0 && old[*n].down() && s.feet[*n].down()) {
                    let foot = s.feet[n].at;
                    assert!((foot - old[n].at).length() < 1e-3, "foot {n} slides at {pace} m/s");
                    let point = s.point(LEGS + n * 3 + 2, vec2(0.0, -BONES[2] * LONG[n % 4]));
                    assert!((point - foot).length() < 0.06, "leg {n} ends {} m beside its foot at {pace} m/s", (point - foot).length());
                }
            }
            assert!(s.at.x + 20.0 > pace * 3.4, "{} m at {pace} m/s", s.at.x + 20.0);
        }
    }

    #[test]
    fn a_spider_comes_down_its_thread_and_walks_on() {
        let (land, mut rng) = trial::road(0.0);
        let mut s = Spider::new(&trial::hues(), &mut rng, 1.0);
        s.put(vec2(0.0, land.y(0.0) + 6.0));
        s.tell(Deed::Fly { to: vec2(0.0, land.y(0.0) + 2.0), pace: 2.5 });
        let mut time = 0.0;
        trial::run(&mut s, &land, &mut rng, &mut time, 3.0, |_| {});
        assert!(s.hangs && s.turn.x < -1.0 && (s.at.y - land.y(0.0) - 2.0).abs() < 0.4, "{:?}", s.at);
        s.tell(Deed::Go { to: 3.0, pace: 2.0 });
        trial::run(&mut s, &land, &mut rng, &mut time, 4.0, |_| {});
        assert!(!s.hangs && s.turn.x.abs() < 0.2 && (s.at - vec2(3.0, land.y(3.0))).length() < 0.4, "{:?}", s.at);
    }

    #[test]
    fn webs_come_from_the_other_end() {
        let (land, mut rng) = trial::road(0.0);
        let mut s = Spider::new(&trial::hues(), &mut rng, 1.0);
        s.put(vec2(0.0, land.y(0.0)));
        s.tell(Deed::Breathe { at: vec2(4.0, 1.0) });
        let mut time = 0.0;
        trial::run(&mut s, &land, &mut rng, &mut time, 1.2, |_| {});
        // In front of its body, and over the ground.
        let from = s.mouth();
        assert!(s.breath() > 0.99 && from.x > 0.0 && from.y > land.y(from.x) + 0.05, "{from:?}");
    }
}
