//! A bat. It never flies straight: every few beats it changes its mind. The wings are fans of
//! separate sheets, one for each finger; they open on the way down and close on the way up.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::gait::{card, down, locks, rot};
use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rng, Spring, ease, lerp, mix_rgb, noise1, smoothstep};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::film::{Film, Place, Tone, v3};
use crate::tale::saga::land::Land;
use crate::tale::saga::paper::{Desk, Line, Model, Paint, hex, poly};
use crate::tale::saga::props::ink;
use crate::tale::saga::puppet::{Body, Cut, Scene, stand};

const TRUNK: usize = 0;
const HEAD: usize = 1;
const JAW: usize = 2;
const FEET: usize = 3;
/// Joints of the wing in front, then of the other one: arm, forearm, the skin behind it, three fingers.
const WINGS: [usize; 2] = [4, 10];
const PARTS: usize = 6;

/// Lengths of arm, forearm and fingers at a wingspan of 0.9 m.
const ARM: f32 = 0.11;
const FORE: f32 = 0.15;
const FINGERS: [f32; 3] = [0.205, 0.195, 0.165];
/// How the wing in front is turned when it is open, and when it is folded: arm, forearm, fingers.
const OPEN: [f32; 5] = [2.10, 1.35, 1.78, 1.18, 0.58];
const SHUT: [f32; 5] = [0.42, 2.92, 0.16, 0.08, 0.02];
/// How high the middle of its body is over the point where it is said to be, and how high that lies
/// over the road at least.
const HIGH: f32 = 0.20;
const LOW: f32 = 0.85;
/// So long after the word it strikes.
const HIT: f32 = 0.11;

pub struct Bat {
    body: Body,
    at: Vec2,
    speed: Vec2,
    push: Vec2,
    /// The place it flutters around.
    spot: Vec2,
    z: f32,
    size: f32,
    side: Spring,
    goal: f32,
    /// The way it wants to fly right now, off the straight one, and when it changes its mind.
    whim: Vec2,
    bored: f32,
    /// Wing beats, how strong they are, and how far the wings are folded.
    beat: f32,
    power: f32,
    fold: Spring,
    /// Leans into its curves, tumbles, hangs upside down.
    roll: Spring,
    /// The leap of a bite, seen from where it flies.
    dash: [Spring; 2],
    look: Spring,
    bite: Spring,
    /// Fallen: seconds, and how far that has carried it.
    fall: Option<f32>,
    places: Vec<Place>,
    deed: Deed,
    since: f32,
    time: f32,
    landed: bool,
    set: bool,
    seed: f32,
}

// ============================================================================
// Paper
// ============================================================================

/// One wing; `s` is 1 for the one that is spread to the right. The skin lies on the side of a bone that
/// is the lower one when the wing is open.
fn wing(hues: &Hues, s: f32, rng: &mut Rng) -> [Arc<Model>; PARTS] {
    let (night, fire, stone) = (ink(hues, Hue::Front), ink(hues, Hue::Fire), ink(hues, Hue::Stone2));
    let far = if s > 0.0 { 0.0 } else { -0.10 };
    // Light comes through the skin a little.
    let skin = Paint::new(mix_rgb(mix_rgb(night.top, stone.top, 0.30), fire.top, 0.34)).shade(far).glow(0.10);
    let bone = Paint::new(mix_rgb(night.top, stone.top, 0.85)).shade(0.12 + far);
    let claw = Paint::new(hex(0xE9DFC8));
    let cut = |p: &[(f32, f32)]| -> Line { p.iter().map(|(x, y)| vec2(*x * s, *y)).collect() };

    let arm = {
        let mut d = Desk::new(0.004);
        d.lay(&cut(&[(-0.014, 0.012), (0.014, 0.012), (0.013, -ARM * 0.6), (0.011, -ARM - 0.012), (-0.010, -ARM - 0.010), (-0.013, -ARM * 0.4)]), 0.0, bone);
        d.done()
    };
    let fore = {
        let mut d = Desk::new(0.004);
        d.lay(&cut(&[(-0.010, 0.012), (0.010, 0.014), (0.009, -FORE * 0.6), (0.012, -FORE), (0.0, -FORE - 0.014), (-0.008, -FORE)]), 0.0, bone);
        // The thumb is a hook.
        d.lay(&cut(&[(0.004, -FORE + 0.012), (0.030, -FORE + 0.018), (0.050, -FORE - 0.004), (0.048, -FORE - 0.034), (0.034, -FORE - 0.010), (0.008, -FORE - 0.012)]), 0.007, claw);
        d.done()
    };
    let web = {
        let mut d = Desk::new(0.004);
        d.lay(
            &cut(&[(0.004, 0.006), (0.004, -FORE), (-0.060, -FORE - 0.014), (-0.158, -FORE - 0.002), (-0.128, -0.106), (-0.150, -0.050), (-0.182, -0.048), (-0.170, 0.012), (-0.240, 0.062), (-0.150, 0.090), (-0.075, 0.084)]),
            0.0,
            skin.shade(-0.12).tilt(0.0, -0.2),
        );
        d.done()
    };
    let finger = |k: usize, long: f32, next: f32, gap: f32, rng: &mut Rng| {
        let mut d = Desk::new(0.004);
        // The skin reaches to the tip of the next finger, cut out in a bow in between.
        let end = down(-gap) * next;
        let tip = vec2(0.0, -long);
        let mid = (tip + end) * 0.5;
        let bow = mid * 0.74;
        let nick = rng.range(0.90, 1.0);
        let l: Line = [vec2(0.005, 0.008), vec2(0.005, -long * 0.6), tip + vec2(0.003, -0.012), tip + (bow - tip) * 0.45, bow * nick, end + (bow - end) * 0.42, end, end * 0.5].into_iter().map(|p| vec2(p.x * s, p.y)).collect();
        d.lay(&l, 0.0, skin.shade(0.07 * k as f32).tilt(0.18 * s * (k as f32 - 1.0), 0.12));
        d.lay(&cut(&[(-0.006, 0.006), (0.008, 0.008), (0.007, -long * 0.55), (0.001, -long - 0.018), (-0.005, -long * 0.5)]), 0.007, bone);
        d.done()
    };
    let fingers = [finger(2, FINGERS[0], FINGERS[1], 0.60, rng), finger(1, FINGERS[1], FINGERS[2], 0.60, rng), finger(0, FINGERS[2], 0.155, 0.78, rng)];
    let [a, b, c] = fingers;
    [arm, fore, web, a, b, c]
}

fn cut(hues: &Hues, rng: &mut Rng) -> Body {
    let (night, stone, fire) = (ink(hues, Hue::Front), ink(hues, Hue::Stone2), ink(hues, Hue::Fire));
    let fur = |k: f32, up: f32| Paint::new(mix_rgb(night.top, stone.top, k)).shade(up);
    let mut b = Body::default();
    b.joint(None, 0.0, 0.0);
    b.joint(Some(TRUNK), 0.005, 0.095);
    b.joint(Some(HEAD), 0.028, -0.012);
    b.joint(Some(TRUNK), 0.0, -0.125);
    for (w, s) in WINGS.into_iter().zip([1.0f32, -1.0]) {
        let arm = b.joint(Some(TRUNK), 0.040 * s, 0.035);
        let fore = b.joint(Some(arm), 0.0, -ARM);
        b.joint(Some(fore), 0.0, 0.0);
        for _ in 0..3 {
            b.joint(Some(fore), 0.0, -FORE);
        }
        // From the front to the back: bones, fingers one over the other like a fan, the skin.
        for ((k, m), z) in wing(hues, s, rng).into_iter().enumerate().zip([0.0, 0.004, -0.050, -0.014, -0.026, -0.038]) {
            b.add(w + k, -0.030 + z, m);
        }
    }
    // Fur in three rows.
    let mut d = Desk::new(0.005);
    let trunk = poly(&[(-0.050, 0.085), (-0.066, 0.02), (-0.050, -0.07), (-0.014, -0.150), (0.014, -0.150), (0.050, -0.07), (0.066, 0.02), (0.050, 0.085)]);
    let row = |k: f32, from: f32, rng: &mut Rng| -> Line {
        let l: Line = trunk.iter().map(|p| vec2(p.x * k, p.y * k + from)).collect();
        let mut out = locks(&l, 0.030, 0.026, vec2(0.0, -0.022), rng);
        out.extend([vec2(0.03 * k, 0.105), vec2(-0.03 * k, 0.105)]);
        out
    };
    d.lay(&row(1.0, 0.0, rng), 0.0, fur(0.18, 0.02));
    d.lay(&row(0.78, 0.020, rng), 0.012, fur(0.45, 0.0));
    d.lay(&row(0.52, 0.045, rng), 0.024, fur(0.80, 0.10).tilt(0.0, 0.2));
    b.sheet(TRUNK, 0.0, d);

    let mut d = Desk::new(0.004);
    let claw = Paint::new(hex(0xE9DFC8));
    for x in [-0.024f32, 0.024] {
        d.lay(&poly(&[(x - 0.010, 0.02), (x + 0.010, 0.02), (x + 0.012, -0.030), (x + 0.026, -0.052), (x + 0.006, -0.044), (x, -0.062), (x - 0.006, -0.044), (x - 0.022, -0.054), (x - 0.010, -0.030)]), 0.0, claw.shade(-0.25));
    }
    b.sheet(FEET, -0.010, d);

    // The head looks a little to the side; the ears are half as long as the body.
    let mut d = Desk::new(0.004);
    for (x, a, k) in [(-0.034f32, 0.32f32, 0.94), (0.030, -0.20, 1.0)] {
        let ear = |p: &[(f32, f32)]| -> Line { p.iter().map(|(u, v)| vec2(x, 0.030) + rot(vec2(*u, *v) * k, a)).collect() };
        d.lay(&ear(&[(-0.030, 0.0), (0.028, 0.0), (0.036, 0.055), (0.012, 0.135), (-0.010, 0.088), (-0.034, 0.050)]), -0.008, fur(0.22, 0.04));
        d.lay(&ear(&[(-0.012, 0.008), (0.018, 0.008), (0.022, 0.050), (0.009, 0.100), (-0.004, 0.060)]), 0.0, Paint::new(mix_rgb(night.top, fire.top, 0.45)));
    }
    let skull = poly(&[(-0.052, 0.035), (-0.058, -0.005), (-0.034, -0.040), (0.010, -0.034), (0.052, -0.030), (0.078, -0.010), (0.070, 0.012), (0.046, 0.030), (0.020, 0.058), (-0.020, 0.062)]);
    d.lay(&locks(&skull, 0.026, 0.012, vec2(-0.008, -0.004), rng), 0.008, fur(0.30, 0.04));
    d.lay(&poly(&[(0.004, -0.026), (0.050, -0.024), (0.074, -0.008), (0.066, 0.010), (0.082, 0.034), (0.052, 0.022), (0.026, 0.012)]), 0.018, fur(0.85, 0.08).tilt(0.2, 0.1));
    let eye = fire.glow(1.0);
    d.lay(&poly(&[(-0.012, 0.012), (0.030, 0.004), (0.022, 0.026), (0.000, 0.030)]), 0.024, eye);
    d.lay(&poly(&[(-0.044, 0.014), (-0.024, 0.012), (-0.026, 0.028), (-0.040, 0.030)]), 0.020, eye);
    d.lay(&poly(&[(-0.050, 0.030), (-0.018, 0.026), (0.036, 0.010), (0.030, 0.034), (-0.004, 0.048), (-0.038, 0.050)]), 0.030, fur(0.12, 0.02).tilt(0.1, 0.4));
    d.lay(&poly(&[(0.024, -0.026), (0.036, -0.026), (0.031, -0.052)]), 0.014, claw);
    d.lay(&poly(&[(0.052, -0.022), (0.064, -0.018), (0.060, -0.044)]), 0.014, claw);
    b.sheet(HEAD, 0.050, d);
    let mut d = Desk::new(0.004);
    d.lay(&poly(&[(-0.040, 0.004), (0.0, -0.034), (0.030, -0.030), (0.042, -0.014), (0.020, -0.012), (-0.010, 0.004)]), 0.0, fur(0.45, 0.0));
    d.lay(&poly(&[(-0.020, 0.004), (0.030, -0.012), (0.034, -0.004), (0.0, 0.010)]), -0.006, Paint::new(hex(0x8E1A1E)));
    b.sheet(JAW, 0.046, d);
    b
}

// ============================================================================
// Movement
// ============================================================================

impl Bat {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        Self {
            body: cut(hues, rng),
            at: Vec2::ZERO,
            speed: Vec2::ZERO,
            push: Vec2::ZERO,
            spot: Vec2::ZERO,
            z: 0.0,
            size: size * rng.range(0.92, 1.10),
            side: Spring { x: 1.0, v: 0.0 },
            goal: 1.0,
            whim: Vec2::ZERO,
            bored: 0.0,
            beat: rng.unit() * TAU,
            power: 1.0,
            fold: Spring::default(),
            roll: Spring::default(),
            dash: Default::default(),
            look: Spring::default(),
            bite: Spring::default(),
            fall: None,
            places: Vec::new(),
            deed: Deed::Stand,
            since: 0.0,
            time: 0.0,
            landed: false,
            set: false,
            seed: rng.range(0.0, 900.0),
        }
    }

    /// A small restlessness that never repeats, from -1 to 1.
    fn drift(&self, n: f32, pace: f32) -> f32 {
        noise1(self.time * pace + self.seed + n * 41.3)
    }

    /// Hanging, its claws are here: at the upper end of its height.
    fn perch(&self) -> Vec2 {
        self.at + vec2(0.0, self.size()[1])
    }

    fn fly(&mut self, dt: f32, land: &Land, rng: &mut Rng) {
        let size = self.size;
        let floor = land.y(self.at.x) + LOW * size;
        let (to, pace) = match self.deed {
            Deed::Fly { to, pace } => (to, pace),
            Deed::Go { to, pace } => (vec2(to, land.y(self.at.x) + (LOW + 0.55) * size), pace),
            // It stays around the place where it was; from the road it comes up first.
            _ => (vec2(self.spot.x, self.spot.y.max(floor + 0.35 * size)), 2.6 * size.sqrt()),
        };
        if matches!(self.deed, Deed::Fly { .. } | Deed::Go { .. }) {
            self.spot = to;
        }
        let d = to - self.at;
        let far = d.length();
        self.bored -= dt;
        if self.bored < 0.0 {
            // Never the same way for longer than a few beats.
            self.bored = rng.range(0.12, 0.55);
            self.whim = Vec2::angled(rng.unit() * TAU) * rng.range(0.35, 1.0);
        }
        let calm = match self.deed {
            Deed::WindUp | Deed::Breathe { .. } | Deed::Blow => 0.18,
            Deed::Roar => 0.35,
            _ => 1.0,
        };
        let ahead = d * (1.0 / far.max(1e-3));
        let own = pace * smoothstep(0.0, 1.1 * size, far);
        let stray = (0.55 * pace.min(4.0) + 0.5) * calm;
        let mut want = ahead * own + self.whim * stray + vec2(self.drift(1.0, 1.1), self.drift(2.0, 1.4)) * (0.5 * stray);
        if far > 2.0 * size {
            // Whims must not hold it up.
            want += ahead * (own - want.dot(ahead)).max(0.0);
        }
        if self.at.y < floor {
            want.y = want.y.max((floor - self.at.y) * 5.0);
        }
        let push = (want - self.speed) * 7.0;
        ease(&mut self.push.x, push.x, 0.06, dt);
        ease(&mut self.push.y, push.y, 0.06, dt);
        self.speed += push * dt;
        // Every beat throws it up, in between it drops.
        let lift = -(self.beat.cos()) * self.power * (1.0 - self.fold.x.clamp(0.0, 1.0));
        self.at += (self.speed + vec2(0.0, 0.55 * lift * size)) * dt;
    }

    fn step_by(&mut self, dt: f32, land: &Land, rng: &mut Rng) {
        let (t, size) = (self.since, self.size);
        let (side, turned) = (self.side.x.signum(), card(self.side.x));
        self.side.step(if self.fall.is_none() { self.goal } else { self.side.x }, 3.2, 0.85, dt);
        let hangs = self.deed == Deed::Rest;
        // What it does with body, head and wings: lean, look, bite, fold, dash.
        let along = self.speed.x * turned.signum();
        let shiver = |n: f32| self.drift(n, 19.0);
        let (mut roll, mut look, mut bite, mut fold, mut dash, mut hz) = (-0.10 * along - 0.018 * self.push.x * turned.signum(), 0.10 + 0.25 * self.drift(3.0, 1.6), 0.12 + 0.10 * self.drift(4.0, 2.4), 0.0, Vec2::ZERO, 2.4);
        match self.deed {
            Deed::WindUp | Deed::Breathe { .. } => {
                (roll, look, bite, dash) = (0.38 + 0.05 * shiver(5.0), -0.20 + 0.06 * shiver(6.0), 0.75 + 0.15 * shiver(7.0), vec2(-0.16, 0.22 + 0.03 * shiver(8.0)));
            }
            Deed::Blow => {
                (roll, look, hz) = (-0.75, 0.45, 7.5);
                (bite, fold) = (if t < 0.12 { 1.1 } else { 0.0 }, if t < 0.20 { 0.45 } else { 0.0 });
                dash = if t < 0.24 { vec2(0.95, -0.42) } else { Vec2::ZERO };
                if t > 0.24 {
                    (roll, look, hz) = (0.25, 0.0, 2.6);
                }
            }
            Deed::Hurt => {
                (look, bite, fold, hz) = (0.5, 0.9, if t < 0.22 { 0.75 } else { 0.0 }, 5.0);
                dash = if t < 0.25 { vec2(-0.35, -0.30) } else { Vec2::ZERO };
            }
            Deed::Roar => (roll, look, bite) = (0.30, -0.25 + 0.10 * shiver(5.0), 1.05 + 0.15 * shiver(7.0)),
            Deed::Rest => {
                // Upside down it swings a little and looks around.
                (roll, look, bite, fold, hz) = (PI + 0.06 * self.drift(5.0, 0.5), 0.30 * self.drift(6.0, 0.4), 0.0, 1.0 - 0.05 * self.drift(7.0, 0.9).max(0.0), 1.5);
            }
            _ => {}
        }
        if let Some(fall) = &mut self.fall {
            *fall += dt;
            let t = *fall;
            // It comes down like a leaf, hits the road and lies flat with one wing open.
            let floor = land.y(self.at.x) - (HIGH - 0.085) * size;
            self.speed.x += (0.9 * (t * 7.0).sin() * f32::from(u8::from(self.at.y > floor + 0.02)) - self.speed.x) * (1.0 - (-dt * 4.0).exp());
            self.speed.y -= (9.81 + self.speed.y.min(0.0) * 1.1) * dt;
            self.at += self.speed * dt;
            let lies = self.at.y <= floor;
            if lies {
                self.at.y = floor;
                self.speed.y = if self.speed.y < -0.8 { -0.32 * self.speed.y } else { 0.0 };
                self.speed.x *= (-dt * 9.0).exp();
            }
            (look, bite, dash, hz) = (-0.5, 0.5, Vec2::ZERO, 2.2);
            if lies || self.speed.y.abs() < 0.3 {
                (roll, fold) = (-1.45, 0.45);
            } else {
                (roll, fold) = (self.roll.x - 2.0, 0.65 + 0.2 * (t * 23.0).sin());
            }
            self.power *= (-dt * 5.0).exp();
        } else if hangs {
            // The nearest way to its perch: it lets the place come to it.
            self.speed *= (-dt * 5.0).exp();
            self.at += self.speed * dt;
            self.at.y = self.at.y.max(land.y(self.at.x) + 0.3 * size);
            self.spot = self.at;
            ease(&mut self.power, 0.0, 0.12, dt);
        } else {
            self.fly(dt, land, rng);
            // Going down it glides now and then.
            let glides = self.speed.y < -0.6 && self.drift(9.0, 1.3) > 0.05;
            ease(&mut self.power, if glides { 0.15 } else { 1.0 }, 0.08, dt);
        }
        // Climbing needs quick beats, and nobody beats like a clock.
        let hurry = 1.0 + 0.10 * self.push.y.clamp(-4.0, 6.0) + 0.16 * self.drift(10.0, 2.7) + if matches!(self.deed, Deed::WindUp) { 0.45 } else { 0.0 };
        self.beat = (self.beat + dt * TAU * 5.6 / size.sqrt() * hurry.max(0.45)).rem_euclid(TAU * 64.0);
        // A hit makes it tumble once around itself.
        let damp = if self.fall.is_some() { 0.45 } else { 0.7 };
        self.roll.step(roll, if hangs { 1.3 } else { hz }, damp, dt);
        self.look.step(look, hz * 1.5, 0.6, dt);
        self.bite.step(bite, hz * 2.0, 0.8, dt);
        self.fold.step(fold, if hangs { 2.0 } else { hz * 1.5 }, 0.8, dt);
        self.dash[0].step(dash.x, hz, 0.75, dt);
        self.dash[1].step(dash.y, hz, 0.75, dt);
        // While it looks the other way the leap turns with it.
        if side != self.side.x.signum() {
            self.dash[0].x = -self.dash[0].x;
        }
    }

    fn compose(&mut self) {
        let mut t = [0.0; WINGS[1] + PARTS];
        let (fold, beat, power) = (self.fold.x.clamp(0.0, 1.0), self.beat, self.power);
        t[HEAD] = self.look.x;
        t[JAW] = -self.bite.x.clamp(-0.05, 1.3) * 0.85;
        t[FEET] = 0.25 * self.drift(12.0, 2.2) * (1.0 - fold);
        // Arm first, then the hand, then the fingers: a wave runs through the wing. On the way up it closes.
        let up = smoothstep(-0.2, 0.9, beat.cos()) * power;
        let wave = |late: f32| (beat - late).sin() * power;
        let swing = [0.62 * wave(0.0) + 0.12, 0.80 * wave(0.55) + 0.05, 0.62 * wave(1.15), 0.52 * wave(1.25), 0.36 * wave(1.35)];
        let droop = [0.0, 0.0, -0.95, -0.55, -0.20];
        for (k, (first, s)) in WINGS.into_iter().zip([1.0f32, -1.0]).enumerate() {
            // The two wings are never quite the same.
            let own = 0.05 * self.drift(20.0 + k as f32, 3.1);
            let shut = if self.fall.is_some() && k == 1 { (fold - 0.35).max(0.0) } else { fold };
            let turn = |i: usize| lerp(OPEN[i] + swing[i] + own + droop[i] * up * 0.62, SHUT[i], shut) * s;
            let (arm, fore) = (turn(0), turn(1));
            t[first] = arm;
            t[first + 1] = fore - arm;
            for f in 0..3 {
                t[first + 3 + f] = turn(2 + f) - fore;
            }
        }
        let c = self.centre();
        self.places = self.body.places(&stand(v3(c.x, c.y, self.z), self.side.x, self.size, self.roll.x), &t);
        // The skin behind the forearm is hinged at the bone: when the wing closes it turns over to the
        // body, and the whole wing comes in front of it like a cloak.
        for first in WINGS {
            let half = 1.0 - 1.45 * smoothstep(0.25, 1.0, fold);
            let k = if half.abs() < 0.05 { 0.05f32.copysign(half) } else { half };
            for p in &mut self.places[first..first + PARTS] {
                p.0[2][3] += 0.105 * smoothstep(0.55, 1.0, fold) * self.size;
            }
            for r in &mut self.places[first + 2].0 {
                r[0] *= k;
            }
        }
    }

    /// Where the middle of its body is.
    fn centre(&self) -> Vec2 {
        let dash = vec2(self.dash[0].x * card(self.side.x), self.dash[1].x) * self.size;
        let flies = self.at + vec2(0.0, HIGH * self.size) + dash;
        // Hanging, it is held at its claws.
        let hangs = self.perch() + rot(vec2(0.0, 0.175 * self.size), self.roll.x * card(self.side.x).signum());
        let k = if self.fall.is_none() { smoothstep(0.2, 0.95, self.fold.x) * f32::from(u8::from(self.deed == Deed::Rest)) } else { 0.0 };
        flies + (hangs - flies) * k
    }
}

impl Beast for Bat {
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
        [0.30 * self.size, 0.42 * self.size]
    }

    fn tell(&mut self, deed: Deed) {
        let same = std::mem::discriminant(&deed) == std::mem::discriminant(&self.deed);
        self.deed = deed;
        if !same || deed == Deed::Hurt && self.since > 0.15 {
            self.since = 0.0;
            self.fall = (deed == Deed::Fall).then_some(0.0);
            if deed == Deed::Hurt {
                self.roll.v += 17.0;
            }
        }
    }

    fn deed(&self) -> Deed {
        self.deed
    }

    fn landed(&self) -> bool {
        self.landed
    }

    fn mouth(&self) -> Vec2 {
        self.places.get(HEAD).map_or(self.at, |m| {
            let p = m.point(v3(0.07, -0.03, 0.0));
            vec2(p.x, p.y)
        })
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        if s.dt <= 0.0 {
            return;
        }
        if !self.set {
            self.set = true;
            (self.spot, self.speed) = (self.at, Vec2::ZERO);
        }
        let before = self.since;
        self.since += s.dt;
        self.time = s.time;
        let end = match self.deed {
            Deed::Blow => 0.70,
            Deed::Hurt => 0.65,
            Deed::Roar => 1.1,
            _ => f32::MAX,
        };
        if self.since > end {
            self.tell(Deed::Stand);
        }
        self.landed = self.deed == Deed::Blow && before < HIT && self.since >= HIT;
        let n = (s.dt / 0.0105).ceil().clamp(1.0, 24.0);
        for _ in 0..n as usize {
            self.step_by(s.dt / n, s.land, rng);
        }
        self.compose();
    }

    fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>) {
        self.body.draw(film, &self.places, tone, cut);
    }
}

#[cfg(test)]
mod tests {
    use super::super::gait::trial;
    use super::*;

    #[test]
    fn bats_can_be_cut_in_every_scheme() {
        trial::paper("bat", |h, r| Bat::new(h, r, 1.0).body.sheets.iter().map(|s| (s.z, Arc::clone(&s.model))).collect());
    }

    #[test]
    fn a_bat_can_do_everything_on_a_steep_road() {
        trial::deeds("bat", &mut Bat::new(&trial::hues(), &mut Rng::new(0.2, 1), 1.0));
    }

    #[test]
    fn a_bat_arrives_although_it_never_flies_straight() {
        let (land, mut rng) = trial::road(0.0);
        let mut b = Bat::new(&trial::hues(), &mut rng, 1.0);
        b.put(vec2(0.0, land.y(0.0) + 2.0));
        let to = vec2(9.0, land.y(9.0) + 3.0);
        b.tell(Deed::Fly { to, pace: 5.0 });
        let (mut time, mut way, mut last) = (0.0, 0.0, b.at());
        trial::run(&mut b, &land, &mut rng, &mut time, 3.5, |b| {
            way += (b.at() - last).length();
            last = b.at();
        });
        assert!((b.at() - to).length() < 1.6, "{:?}", b.at());
        assert!(way > 10.0, "{way} m");
    }

    #[test]
    fn a_bat_rests_with_its_head_down() {
        let (land, mut rng) = trial::road(0.0);
        let mut b = Bat::new(&trial::hues(), &mut rng, 1.0);
        b.put(vec2(0.0, land.y(0.0) + 3.0));
        b.tell(Deed::Rest);
        let mut time = 0.0;
        trial::run(&mut b, &land, &mut rng, &mut time, 2.5, |_| {});
        assert!(b.mouth().y < b.perch().y - 0.2, "{:?} under {:?}", b.mouth(), b.perch());
        assert!(b.fold.x > 0.85, "{}", b.fold.x);
    }
}
