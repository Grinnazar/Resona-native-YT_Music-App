//! The cast: turns music cues into posed characters and the physical events they cause
//! (dust, lava splashes, dragon fire). The guitarist, the golem and the dragon live here; the
//! singer, the drummer and the pit have their own modules.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use super::director::{Cues, DragonAct, STRIKES, hash01, smoothstep};
use super::drummer::Drummer;
use super::hair::{HairFeel, HairMesh, HairParts, Mane, RIBBON_BONE};
use super::moves::{Humanoid, Moves, hop_arc, on_beat};
use super::pit::Pit;
use super::rig::{Affine, MAX_BONES, Pose, Skeleton, StrandFeel, V2, v2};
use super::singer::Singer;

/// Where a sprite sits in the back-to-front order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    FarSky,
    Sky,
    Lake,
    Ground,
    Front,
}

#[derive(Debug, Clone)]
pub struct SpriteDraw {
    pub layer: Layer,
    pub first_index: i32,
    pub index_count: i32,
    pub bones: [[f32; 4]; MAX_BONES * 2],
    pub bone_count: usize,
    /// Colour multiplier and opacity.
    pub tint: [f32; 4],
    /// Rim light, lava heat boost, haze, waterline (canvas y, or a huge value).
    pub look: [f32; 4],
    /// `-1.0` when mirrored, so rim light stays on the correct side.
    pub mirror: f32,
    /// Ground contact for the soft shadow: centre and half width.
    pub shadow: Option<(V2, f32)>,
    pub hair: Option<HairParts>,
}

impl SpriteDraw {
    /// Hangs simulated hair between the parts of this figure.
    pub(super) fn wear(&mut self, sk: &Skeleton, mane: &Mane, mesh: &mut HairMesh) {
        let split = sk.hair_index.unwrap_or(self.first_index + self.index_count);
        self.hair = Some(mane.weave(split, mesh));
        // Ribbons come in stage coordinates already.
        let b = RIBBON_BONE as usize;
        self.bones[b * 2] = [1.0, 0.0, 0.0, 0.0];
        self.bones[b * 2 + 1] = [0.0, 1.0, 0.0, 0.0];
        self.bone_count = MAX_BONES;
    }
}

#[derive(Debug, Clone, Copy)]
pub enum StageEvent {
    Dust { at: V2, power: f32 },
    LavaSplash { at: V2, power: f32 },
    LavaThrow { at: V2, vel: V2, size: f32 },
    Shake(f32),
}

#[derive(Debug, Clone, Copy)]
pub struct FireBreath {
    pub at: V2,
    pub angle: f32,
    pub power: f32,
    pub scale: f32,
    pub far: bool,
}

/// Where the guitar is, for everything that comes out of it.
#[derive(Debug, Clone, Copy)]
pub struct Guitar {
    /// The visible strings: below and above the fretting hand.
    pub strings: [(V2, V2); 2],
    pub headstock: V2,
    /// Where the pick hits the strings.
    pub pick: V2,
}

/// The microphone and what goes into it.
#[derive(Debug, Clone, Copy)]
pub struct Mic {
    pub at: V2,
    /// Direction the voice goes.
    pub aim: f32,
    pub voice: f32,
    /// The scream of the eruption, `0.0..=1.0`.
    pub scream: f32,
}

#[derive(Default)]
pub struct CastFrame {
    pub sprites: Vec<SpriteDraw>,
    pub events: Vec<StageEvent>,
    pub fire: Option<FireBreath>,
    /// Waist of the golem while it stands in the lava, with how far it is out.
    pub golem_waist: Option<(V2, f32)>,
    pub cable: Vec<V2>,
    /// Voice travelling down the cable, evenly spaced from the microphone to the amplifier.
    pub cable_glow: Vec<f32>,
    pub guitar: Option<Guitar>,
    pub mic: Option<Mic>,
    pub hair: HairMesh,
}

pub(super) const NO_CLIP: f32 = 1.0e6;
pub(super) const HAIR: StrandFeel = StrandFeel { stiff_root: 230.0, stiff_tip: 85.0, damping: 5.0, force: v2(-60.0, 90.0), max_bend: 0.42 };

pub(super) fn chase(cur: &mut f32, target: f32, dt: f32, tau: f32) {
    *cur += (1.0 - (-dt / tau).exp()) * (target - *cur);
}

pub(super) fn sprite(sk: &Skeleton, pose: &Pose, place: &Affine, layer: Layer) -> SpriteDraw {
    let mut bones = [[0.0; 4]; MAX_BONES * 2];
    pose.emit(sk, place, &mut bones);
    SpriteDraw {
        layer,
        first_index: sk.first_index,
        index_count: sk.index_count,
        bones,
        bone_count: sk.joints.len().min(MAX_BONES),
        tint: [1.0; 4],
        look: [0.5, 0.0, 0.0, NO_CLIP],
        mirror: if place.a * place.d < 0.0 { -1.0 } else { 1.0 },
        shadow: None,
        hair: None,
    }
}

/// Random strolling inside a range: picks a new spot every few bars.
#[derive(Default)]
pub(super) struct Stroll {
    x: f32,
    goal: f32,
    block: i32,
}

impl Stroll {
    pub fn step(&mut self, cues: &Cues, dt: f32, seed: u32, range: (f32, f32), beats: f32) -> f32 {
        let block = (cues.beat / beats).floor() as i32;
        if block != self.block {
            self.block = block;
            let r = hash01(seed.wrapping_add(block as u32).wrapping_mul(97));
            self.goal = range.0 + (range.1 - range.0) * r;
        }
        let speed = 26.0 + 60.0 * cues.energy;
        let d = self.goal - self.x;
        self.x += d.clamp(-speed * dt, speed * dt);
        self.x
    }
}

/// Smoothly weighted set of looping animations; exactly one is the target at a time.
pub(super) struct Repertoire<const N: usize> {
    pub w: [f32; N],
    pub block: i32,
    pub current: usize,
}

impl<const N: usize> Repertoire<N> {
    pub fn new() -> Self {
        let mut w = [0.0; N];
        w[0] = 1.0;
        Self { w, block: i32::MIN, current: 0 }
    }

    pub fn step(&mut self, dt: f32, tau: f32) {
        for (i, w) in self.w.iter_mut().enumerate() {
            chase(w, if i == self.current { 1.0 } else { 0.0 }, dt, tau);
        }
        let sum: f32 = self.w.iter().sum();
        self.w.iter_mut().for_each(|w| *w /= sum.max(1e-3));
    }
}

// ───────────────────────────── guitarist ─────────────────────────────

struct Guitarist {
    sk: Skeleton,
    body: Humanoid,
    pose: Pose,
    guitar: usize,
    /// The whole forearm of the hand on the neck: painted for when the guitar does not hide it.
    forearm: usize,
    folded: bool,
    set: Repertoire<5>,
    stroll: Stroll,
    strum: f32,
    tilt: f32,
    /// How far he is into raising the guitar for the lightning.
    calling: f32,
    mane: Mane,
}

impl Guitarist {
    const GROOVE: usize = 0;
    const STALK: usize = 1;
    const POWER: usize = 2;
    const BANG: usize = 3;
    const KICK: usize = 4;

    fn step(&mut self, cues: &Cues, dt: f32, seed: u32, out: &mut CastFrame) {
        let b = cues.beat;
        let erupting = cues.eruption_env > 0.12;
        let block = (b / 8.0).floor() as i32;
        if block != self.set.block || cues.eruption_now {
            self.set.block = block;
            let r = hash01(seed ^ (block as u32).wrapping_mul(613));
            self.set.current = if cues.energy_slow < 0.3 {
                Self::GROOVE
            } else if cues.loud > 0.5 {
                [Self::BANG, Self::POWER, Self::KICK, Self::STALK, Self::POWER][(r * 5.0) as usize % 5]
            } else {
                [Self::GROOVE, Self::STALK, Self::POWER][(r * 3.0) as usize % 3]
            };
        }
        // Neck to the sky: he is about to call the lightning.
        let calling = cues.eruption.map_or(0.0, |t| {
            STRIKES.iter().map(|s| smoothstep(s - 0.75, s - 0.12, t) * (1.0 - smoothstep(s + 0.75, s + 1.25, t))).fold(0.0, f32::max)
        });
        if erupting {
            self.set.current = if calling > 0.0 { Self::POWER } else { Self::BANG };
        }
        self.set.step(dt, 0.22);
        chase(&mut self.calling, calling, dt, 0.07);

        let hit = on_beat(b);
        let w2 = (TAU * b * 0.5).sin();
        let w4 = (TAU * b * 0.25).sin();
        let g = 0.65 + 0.45 * cues.energy;
        // Each entry: body language + how far the neck of the guitar goes up.
        let groove = Moves {
            sway: 0.020 * w2 * g, crouch: 0.018 * hit, lean: 0.05 * w4 + 0.04 * hit,
            chest: 0.035 * w2, head: 0.16 * hit * g + 0.05 * w4, ..Default::default()
        };
        let stalk = Moves {
            sway: 0.012 * w2, crouch: 0.045 + 0.020 * hit, lean: 0.16 + 0.05 * w2,
            chest: 0.06 * w2, head: -0.12 + 0.26 * hit, ..Default::default()
        };
        let lean_back = 0.5 + 0.5 * w4;
        let power = Moves {
            sway: -0.045 - 0.02 * w4, crouch: 0.065, lean: -0.24 - 0.12 * lean_back,
            chest: -0.05, head: -0.30 - 0.16 * lean_back + 0.10 * hit, ..Default::default()
        };
        // Eruption headbang: whole torso folds, the hair does the rest.
        let e = 1.0 + 0.35 * cues.eruption_env;
        let bang = Moves {
            sway: 0.03 * w4, crouch: 0.055 + 0.035 * hit, lean: (0.02 + 0.44 * hit) * e,
            chest: (0.02 + 0.16 * hit) * e, head: (-0.62 + 1.35 * hit) * e.min(1.2), ..Default::default()
        };
        let bar = b.rem_euclid(4.0);
        let leap = if bar < 1.0 { hop_arc(bar) } else { 0.0 };
        let mut kick = Moves {
            hop: 0.17 * leap, crouch: 0.05 * hit, lean: -0.10 * leap + 0.10 * hit, chest: 0.05 * w2,
            head: 0.35 * hit - 0.3 * leap, ..Default::default()
        };
        kick.foot = [v2(-0.05 * leap, -0.06 * leap), v2(0.16 * leap, -0.10 * leap)];
        if self.set.w[Self::KICK] < 0.5 {
            kick.hop = 0.0;
            kick.foot = Default::default();
        }

        let mut m = Moves::default();
        for (mv, w) in [groove, stalk, power, bang, kick].iter().zip(self.set.w) {
            m.add_scaled(mv, w);
        }
        let range = if erupting { (-10.0, 25.0) } else { (-42.0, 62.0) };
        let x = self.stroll.step(cues, dt, seed ^ 0x51, range, 8.0);
        let hurry = 0.30 - 0.10 * cues.energy;
        let feet = self.body.feet.update(dt, x, 24.0, hurry);
        if self.body.feet.landed.is_some() && cues.energy > 0.3 {
            out.events.push(StageEvent::Dust { at: self.body.ground + v2(x, 0.0), power: 0.25 });
        }
        self.body.pose(&self.sk, &mut self.pose, &m, v2(x, 0.0), feet);

        // Guitar: neck up for power stances, bounces with the riff.
        let tilt = -0.03 * w2 * g - 0.05 * hit
            + self.set.w[Self::POWER] * (-0.26 - 0.10 * lean_back)
            + self.set.w[Self::BANG] * (-0.10 - 0.10 * hit)
            + self.set.w[Self::KICK] * (-0.12 - 0.22 * leap)
            + self.set.w[Self::STALK] * 0.07 * w4
            - 0.24 * self.calling
            - 0.10 * cues.omen;
        chase(&mut self.tilt, tilt, dt, 0.06);
        // Held out in front of him while he points it at the sky.
        self.pose.turn_with(&self.sk, self.guitar, self.tilt, v2(26.0, -10.0) * self.calling, v2(1.0, 1.0));
        let gm = self.pose.at(&self.sk, self.guitar);
        // Fretting arm follows the neck, strumming hand sweeps across the strings.
        if let Some(arm) = &self.body.arms[1] {
            let wrist = self.sk.joints[arm.fore].tip;
            let sleeve = (self.sk.joint(self.forearm), self.sk.joints[self.forearm].tip);
            let none = v2(0.0, 0.0);
            let elbow = self.pose.point(&self.sk, arm.upper, self.sk.joint(arm.fore));
            let hand = gm.apply(wrist + v2(-4.0, -4.0));
            self.folded = (hand - elbow).len() > if self.folded { 39.0 } else { 41.5 };
            if self.folded {
                // The elbow stays down and the forearm stands up behind the neck.
                self.pose.set(arm.fore, Affine::pivot(self.sk.joint(arm.fore), elbow, 0.0, none));
                self.pose.set(self.forearm, Affine::span(sleeve, (elbow, hand)));
            } else {
                self.pose.reach(&self.sk, arm.upper, arm.fore, wrist, gm.apply(wrist));
                self.pose.set(self.forearm, Affine::pivot(sleeve.0, gm.apply(wrist), 0.0, none));
            }
        }
        let rate = if cues.loud > 0.5 { 2.0 } else { 1.0 };
        let playing = smoothstep(0.02, 0.25, cues.energy);
        let sweep = (TAU * b * rate).sin() * playing + 0.8 * cues.kick * playing;
        chase(&mut self.strum, sweep, dt, 0.02);
        if let Some(arm) = self.body.arms[0].clone() {
            let hand = arm.hand.unwrap_or(arm.fore);
            let wrist = self.sk.joint(hand);
            let across = v2(0.70, 0.72) * (11.0 * self.strum) + v2(0.7, -0.7) * (3.0 * self.strum);
            let target = gm.apply(wrist + across);
            self.pose.reach(&self.sk, arm.upper, arm.fore, wrist, target);
            self.pose.set(hand, Affine::pivot(wrist, target, gm.rotation() + 0.16 * self.strum, v2(1.0, 1.0)));
        }
        let g = |x: f32, y: f32| gm.apply(v2(x, y));
        out.guitar = Some(Guitar {
            strings: [(g(328.0, 991.0), g(410.0, 907.0)), (g(432.0, 885.0), g(456.0, 861.0))],
            headstock: g(488.0, 842.0),
            pick: g(322.0, 1002.0),
        });
        // The wind blows his mane away from the volcano; loose and heavy while he headbangs.
        let bang = self.set.w[Self::BANG];
        // In calm parts the storm rests too and the mane hangs down.
        let calm = 1.0 - smoothstep(0.15, 0.60, cues.energy_slow);
        let feel = HairFeel {
            flow: v2(-1.30, 0.75 + 0.20 * bang),
            push: v2(-120.0, -40.0) * (0.4 + 0.6 * cues.energy) + v2(500.0, 2_100.0) * calm,
            gusts: 420.0 + 500.0 * cues.energy,
            stiffness: 1.0 - 0.45 * bang - 0.30 * calm,
        };
        self.mane.step(&self.pose.at(&self.sk, self.mane.bone()), dt, feel);

        let mut s = sprite(&self.sk, &self.pose, &Affine::IDENTITY, Layer::Front);
        s.shadow = Some((self.body.ground + v2(x, 6.0), 190.0));
        s.look[0] = 0.75;
        s.wear(&self.sk, &self.mane, &mut out.hair);
        out.sprites.push(s);
    }
}

// ───────────────────────────── lava golem ─────────────────────────────

struct Golem {
    sk: Skeleton,
    pose: Pose,
    /// Own beat counter: the same rage loop just runs faster during an eruption.
    clock: f32,
    x: f32,
    threw: i32,
    /// Fragments released in the current throw.
    released: u32,
}

/// Fragments of lava in one throw.
const THROWN_BLOBS: u32 = 27;

impl Golem {
    const WAIST: V2 = v2(1792.0, 1000.0);

    fn step(&mut self, cues: &Cues, dt: f32, out: &mut CastFrame) {
        let Some(t) = cues.golem else {
            self.clock = 0.0;
            self.threw = -1;
            return;
        };
        let speed = 1.0 + 0.7 * cues.eruption_env;
        self.clock += dt * cues.bpm / 60.0 * speed;
        let b = self.clock;
        let sk = &self.sk;
        let id = |n: &str| sk.bone(n).unwrap_or(0);

        // Rise with a little overshoot, sink without.
        let up = smoothstep(0.0, 0.95, t);
        let pop = (t * 5.0).sin() * (-t * 2.4).exp() * smoothstep(0.7, 1.0, t);
        let down = cues.golem_leave.map_or(0.0, |l| smoothstep(0.0, 1.5, l));
        let height = up + 0.10 * pop - down;
        let sink = 385.0 * (1.0 - height);

        // Roar first, then loop: smash, throw left, shake fists, throw right, roar again.
        let beat8 = (b - 6.0).rem_euclid(16.0);
        let roaring = b < 6.0 || beat8 >= 12.0;
        let roar = if b < 6.0 { smoothstep(0.8, 1.6, b) } else { smoothstep(12.0, 12.8, beat8) * (1.0 - smoothstep(15.2, 16.0, beat8)) };
        let shiver = ((b * TAU * 3.1).sin() + (b * TAU * 4.7).sin()) * 0.5;
        let w = (TAU * b * 0.5).sin();
        let mut chest = 0.05 * w;
        let mut shift = v2(12.0 * w, 5.0 * on_beat(b));
        let mut arm = [[0.10 + 0.10 * w, 0.15 * w, 0.1 * w], [0.10 - 0.10 * w, -0.15 * w, -0.1 * w]];
        let (mut head, mut jaw) = (0.10 * w, 0.35 + 0.35 * on_beat(b));
        if !roaring {
            if beat8 < 4.0 {
                // Double-fist smash into the lava every two beats.
                let s = (beat8 * 0.5).fract();
                let lift = smoothstep(0.0, 0.45, s) * (1.0 - smoothstep(0.52, 0.70, s));
                let slam = smoothstep(0.52, 0.68, s) * (1.0 - smoothstep(0.85, 1.0, s));
                arm = [[0.35 * lift - 1.15 * slam, 0.25 * lift - 1.0 * slam, 0.2 * slam]; 2];
                shift.y += -18.0 * lift + 26.0 * slam;
                jaw = 0.2 + 0.8 * slam;
                let n = (beat8 * 0.5).floor() as i32;
                if slam > 0.8 && self.threw != n && height > 0.8 {
                    self.threw = n;
                    for dx in [-120.0, 130.0] {
                        out.events.push(StageEvent::LavaSplash { at: Self::WAIST + v2(self.x + dx, 6.0), power: 1.0 });
                    }
                    out.events.push(StageEvent::Shake(0.5));
                }
            } else if !(6.0..8.0).contains(&beat8) {
                // Scoop up lava and hurl it.
                let left = beat8 < 6.0;
                let s = if left { (beat8 - 4.0) * 0.5 } else { ((beat8 - 8.0) * 0.5).fract() };
                let left = left || beat8 >= 10.0;
                let scoop = smoothstep(0.0, 0.32, s) * (1.0 - smoothstep(0.40, 0.62, s));
                let fling = smoothstep(0.42, 0.62, s) * (1.0 - smoothstep(0.75, 1.0, s));
                let i = usize::from(!left);
                arm[i] = [-1.2 * scoop + 0.45 * fling, -0.9 * scoop + 0.55 * fling, 0.3 * fling];
                arm[1 - i] = [0.25 * fling - 0.2 * scoop, 0.2 * w, 0.0];
                let dir = if left { -1.0 } else { 1.0 };
                chest += dir * (0.16 * scoop - 0.18 * fling);
                shift.x += dir * (16.0 * scoop - 14.0 * fling);
                let n = 10 + (beat8 * 0.5).floor() as i32;
                if s > 0.55 && height > 0.8 {
                    if self.threw != n {
                        self.threw = n;
                        self.released = 0;
                    }
                    // The handful leaves as a short stream, not as one lump.
                    let due = (THROWN_BLOBS as f32 * ((s - 0.55) / 0.16).min(1.0)).ceil() as u32;
                    let hand = v2(if left { 1668.0 } else { 1955.0 } + self.x, 690.0);
                    for k in self.released..due {
                        let r = |q: u32| hash01((n as u32 * 7_919) ^ ((b / 16.0) as u32 * 104_729) ^ (k * 77 + q));
                        out.events.push(StageEvent::LavaThrow {
                            at: hand + v2(90.0 * (r(1) - 0.5), 90.0 * (r(2) - 0.5)),
                            vel: v2(-dir * (430.0 * r(3) - 130.0) + 90.0 * (r(4) - 0.5), -360.0 - 620.0 * r(5)),
                            size: 7.0 + 15.0 * r(6) * r(6),
                        });
                    }
                    self.released = due.max(self.released);
                }
            } else {
                // Shaking both fists, one after the other: properly irritated.
                let q = (TAU * b * 2.0).sin();
                arm = [[0.22 * q, 0.40 * q, 0.2 * q], [-0.22 * q, -0.40 * q, -0.2 * q]];
                head = 0.16 * q;
                jaw = 0.6 + 0.4 * q.abs();
            }
        }
        let wild = |cur: f32, to: f32| cur + (to - cur) * roar;
        for (i, a) in arm.iter_mut().enumerate() {
            let k = if i == 0 { 1.0 } else { -1.0 };
            a[0] = wild(a[0], -0.22 + 0.03 * shiver * k);
            a[1] = wild(a[1], 0.18 + 0.08 * shiver);
            a[2] = wild(a[2], -0.10 + 0.10 * shiver * k);
        }
        chest = wild(chest, -0.05 + 0.02 * shiver);
        jaw = wild(jaw, 1.25 + 0.15 * shiver);
        head = wild(head, -0.05 + 0.05 * shiver);
        chase(&mut self.x, 46.0 * (b * 0.31).sin() * (1.0 - roar), dt, 0.5);

        self.pose.begin(sk);
        let grow = 1.0 + 0.05 * roar;
        self.pose.turn_with(sk, id("root"), 0.4 * chest, v2(self.x, sink) + shift, v2(grow, grow));
        self.pose.turn(sk, id("chest"), 0.6 * chest);
        // Looking up at the sky: the head tips back, so it shortens and slides up.
        self.pose.turn_with(sk, id("neck"), head * 0.4, v2(0.0, -5.0 * roar), v2(1.0, 1.0));
        self.pose.turn_with(sk, id("head"), head * 0.6 - 0.16 * roar, v2(-3.0 * roar, -9.0 * roar), v2(1.0 + 0.04 * roar, 1.0 - 0.10 * roar));
        self.pose.turn_with(sk, id("jaw"), 0.0, v2(0.0, 9.0 * jaw), v2(1.0, 1.0));
        for (side, k, a) in [("L", 1.0, arm[0]), ("R", -1.0, arm[1])] {
            self.pose.turn(sk, id(&format!("ua{side}")), k * a[0]);
            self.pose.turn(sk, id(&format!("fa{side}")), k * a[1]);
            self.pose.turn(sk, id(&format!("ha{side}")), k * a[2]);
        }
        let mut s = sprite(sk, &self.pose, &Affine::IDENTITY, Layer::Lake);
        let heat = 0.30 + 0.40 * roar + 0.28 * cues.kick + 0.10 * cues.eruption_env + 0.8 * (1.0 - up);
        s.look = [0.25, heat, 0.04, Self::WAIST.y + 2.0];
        out.sprites.push(s);
        out.golem_waist = Some((Self::WAIST + v2(self.x, 0.0), height.clamp(0.0, 1.0)));
        if t < 0.9 || cues.golem_leave.is_some_and(|l| l < 1.0) {
            out.events.push(StageEvent::LavaSplash { at: Self::WAIST + v2(self.x, 4.0), power: 0.5 });
        }
        if t < dt * 1.5 {
            out.events.push(StageEvent::Shake(0.6));
        }
        if roar > 0.6 {
            out.events.push(StageEvent::Shake(0.16));
        }
    }
}

// ───────────────────────────── dragon ─────────────────────────────

struct Dragon {
    sk: Skeleton,
    pose: Pose,
    flap: f32,
}

impl Dragon {
    /// Body centre in the painting.
    const HEART: V2 = v2(560.0, 580.0);
    const MOUTH: V2 = v2(724.0, 588.0);

    /// Position, heading (rotation), scale, facing, flap rate, fire power, behind the volcano plume.
    fn flight(act: DragonAct, t: f32) -> (V2, f32, f32, f32, f32, f32, bool) {
        match act {
            DragonAct::FlyBy => {
                let come = smoothstep(0.0, 2.6, t);
                let go = smoothstep(6.6, 9.5, t);
                let bob = (t * 2.1).sin();
                let x = -420.0 + 900.0 * come + 60.0 * (t * 0.7).sin() * come + 2500.0 * go * go;
                let y = 380.0 + 170.0 * come * (1.0 - 0.35 * (t * 0.9).cos().abs()) + 16.0 * bob - 620.0 * go;
                let rot = 0.12 * (1.0 - come) + 0.07 * smoothstep(2.8, 3.4, t) * (1.0 - go) - 0.34 * go + 0.03 * bob;
                let fire = smoothstep(3.0, 3.35, t) * (1.0 - smoothstep(5.7, 6.1, t));
                let flap = 1.0 + 0.5 * go + 0.25 * (1.0 - come);
                (v2(x, y), rot, 0.80 + 0.20 * come - 0.25 * go, 1.0, flap, fire, false)
            }
            DragonAct::CraterLoop => {
                // Charges in from the far left, then rings the erupting crater twice.
                let come = smoothstep(0.0, 1.8, t);
                let a = 0.95 * (t - 1.8).max(0.0) - 0.5 * PI - 0.9;
                let ring = v2(1860.0 + 460.0 * a.cos(), 420.0 + 105.0 * a.sin() - 40.0 * (t * 0.6).sin());
                let start = v2(300.0, 500.0);
                let away = smoothstep(8.2, 9.5, t);
                let p = start.lerp(ring, come) + v2(-900.0 * away, -520.0 * away);
                // Moving left on the near side of the ring, right on the far side.
                let vx = if t < 1.8 { 1.0 } else { -a.sin() };
                let face = if vx >= 0.0 { 1.0 } else { -1.0 };
                let near = a.sin();
                let scale = 0.62 + 0.13 * near * come;
                let fire = smoothstep(2.0, 2.3, t) * (1.0 - smoothstep(7.4, 7.9, t));
                (p, -0.10 + 0.12 * (t * 1.7).sin(), scale, face, 1.45, fire, t > 1.8 && near < 0.0)
            }
        }
    }

    fn step(&mut self, cues: &Cues, dt: f32, out: &mut CastFrame) {
        let Some((act, t)) = cues.dragon else { return };
        let (at, rot, scale, face, rate, fire, far) = Self::flight(act, t);
        self.flap += dt * rate * 0.95;
        let ph = self.flap;
        let sk = &self.sk;
        let id = |n: &str| sk.bone(n).unwrap_or(0);
        let beat = |lag: f32| {
            // Fast powerful downstroke, slower recovery.
            let p = (ph - lag).rem_euclid(1.0);
            let q = if p < 0.42 { p / 0.42 * 0.5 } else { 0.5 + (p - 0.42) / 0.58 * 0.5 };
            (TAU * q).cos()
        };
        let lift = beat(0.32);
        self.pose.begin(sk);
        self.pose.turn_with(sk, id("root"), 0.03 * lift, v2(0.0, 16.0 * lift), v2(1.0, 1.0));
        self.pose.turn(sk, id("chest"), -0.03 * lift - 0.05 * fire);
        let roar = fire * (1.0 + 0.25 * (t * 23.0).sin());
        self.pose.turn(sk, id("neck"), 0.05 * (t * 1.9).sin() - 0.10 * smoothstep(2.3, 2.9, t) * (1.0 - fire) + 0.08 * fire);
        self.pose.turn(sk, id("head"), 0.06 * (t * 2.3).sin() + 0.05 * roar - 0.03 * lift);
        self.pose.turn(sk, id("jaw"), -0.42 * (1.0 - fire) + 0.10 * roar);
        for (i, n) in ["t0", "t1", "t2", "t3", "t4", "t5"].iter().enumerate() {
            let k = i as f32;
            self.pose.turn(sk, id(n), (0.05 + 0.022 * k) * (t * 2.6 - k * 0.75).sin());
        }
        for (n, a, l) in [("hl1", 0.10, 0.0), ("hl1b", 0.16, 0.4), ("hl2", 0.12, 0.9), ("hl2b", 0.0, 0.0), ("fl1", 0.12, 1.3), ("fl1b", 0.18, 1.8), ("fl2", 0.10, 2.2), ("fl2b", 0.16, 2.8)] {
            if let Some(b) = sk.bone(n) {
                self.pose.turn(sk, b, a * (t * 2.2 - l).sin() + 0.05 * lift);
            }
        }
        // Wings: seen from the side a flap is mostly foreshortening. Each segment gets its own scale
        // with a lag towards the tips, which reads as a flexing membrane.
        let chest = self.pose.at(sk, id("chest"));
        for (bones, gain) in [
            (&[("w0", 0.0), ("w1", 0.03), ("wf1", 0.08), ("wf2", 0.09), ("wf3", 0.10), ("wf4", 0.11), ("wf1t", 0.16), ("wf2t", 0.17), ("wf3t", 0.17), ("wf4t", 0.17)][..], 1.0),
            (&[("x0", 0.05), ("x1", 0.09), ("x1t", 0.15)][..], 0.9),
        ] {
            let hinge = sk.joint(id(bones[0].0));
            for &(n, lag) in bones {
                let up = beat(lag);
                let sy = 0.30 + 0.72 * up * gain;
                let sx = 1.0 - 0.10 * (1.0 - up.abs());
                let m = Affine::pivot(hinge, hinge, 0.10 * up - 0.05, v2(sx, sy));
                self.pose.set(id(n), chest.then_inner(&m));
            }
        }
        let place = Affine::pivot(Self::HEART, at, rot * face, v2(scale * face, scale));
        let mut s = sprite(sk, &self.pose, &place, if far { Layer::FarSky } else { Layer::Sky });
        let haze = if act == DragonAct::CraterLoop { 0.16 } else { 0.05 };
        s.look = [0.55 + 0.5 * cues.eruption_env, 0.25 * fire, haze, NO_CLIP];
        out.sprites.push(s);
        if fire > 0.02 {
            let head = place.then_inner(&self.pose.at(sk, id("head")));
            let aim = 0.62 + 0.10 * (t * 1.4).sin();
            let aim = if act == DragonAct::CraterLoop { aim - 0.35 } else { aim };
            let dir = if face > 0.0 { aim + rot } else { PI - aim - rot };
            out.fire = Some(FireBreath { at: head.apply(Self::MOUTH), angle: dir, power: fire, scale, far });
        }
    }
}

// ───────────────────────────── ensemble ─────────────────────────────

pub struct Cast {
    guitarist: Guitarist,
    singer: Singer,
    drummer: Drummer,
    pit: Pit,
    golem: Golem,
    dragon: Dragon,
    seed: u32,
}

impl Cast {
    pub fn new(rigs: &HashMap<String, Skeleton>, seed: u32) -> Result<Cast, String> {
        let get = |n: &str| rigs.get(n).cloned().ok_or_else(|| format!("rig {n} is missing"));
        let man_sk = get("man")?;
        let man = Humanoid::new(&man_sk, 1.0).ok_or("rig man is not a humanoid")?;
        Ok(Cast {
            guitarist: Guitarist {
                guitar: man_sk.bone("guitar").ok_or("man has no guitar")?,
                forearm: man_sk.bone("foR").ok_or("man has no forearm")?,
                folded: false,
                mane: Mane::new(&man_sk).ok_or("man has no hair")?,
                sk: man_sk, body: man, pose: Pose::default(), set: Repertoire::new(),
                stroll: Stroll::default(), strum: 0.0, tilt: 0.0, calling: 0.0,
            },
            singer: Singer::new(get("singer")?, seed).ok_or("rig singer lacks bones")?,
            drummer: Drummer::new(get("drummer")?, seed).ok_or("rig drummer lacks bones")?,
            pit: Pit::new(get, seed)?,
            golem: Golem { sk: get("golem")?, pose: Pose::default(), clock: 0.0, x: 0.0, threw: -1, released: 0 },
            dragon: Dragon { sk: get("dragon")?, pose: Pose::default(), flap: 0.0 },
            seed,
        })
    }

    pub fn step(&mut self, cues: &Cues, dt: f32, out: &mut CastFrame) {
        out.sprites.clear();
        out.events.clear();
        out.cable.clear();
        out.cable_glow.clear();
        out.hair.clear();
        out.guitar = None;
        out.mic = None;
        out.fire = None;
        out.golem_waist = None;
        self.dragon.step(cues, dt, out);
        self.golem.step(cues, dt, out);
        self.drummer.step(cues, dt, out);
        self.pit.step(cues, dt, out);
        self.guitarist.step(cues, dt, self.seed, out);
        self.singer.step(cues, dt, out);
        // Painter's order inside a layer: whoever stands lower on the screen is closer.
        out.sprites.sort_by(|a, b| {
            let y = |s: &SpriteDraw| s.shadow.map_or(0.0, |(p, _)| p.y);
            a.layer.cmp(&b.layer).then(y(a).total_cmp(&y(b)))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cues(t: f32, energy: f32) -> Cues {
        Cues { energy, energy_slow: energy, loud: smoothstep(0.48, 0.74, energy), beat: t * 2.3, bpm: 138.0, mid: 0.5, ..Default::default() }
    }

    /// Runs the whole cast through quiet, loud and eruption and checks that nothing explodes.
    #[test]
    fn whole_show_stays_finite_and_on_stage() {
        let rigs = super::super::assets::skeletons().unwrap();
        for seed in [1, 77, 4242] {
            let mut cast = Cast::new(&rigs, seed).unwrap();
            let mut frame = CastFrame::default();
            for i in 0..60 * 40 {
                let t = i as f32 / 60.0;
                let mut c = cues(t, if t < 8.0 { 0.15 } else { 0.95 });
                c.kick_now = i % 26 == 0;
                if t > 12.0 && t < 23.0 {
                    c.eruption = Some(t - 12.0);
                    c.eruption_env = 1.0;
                    c.eruption_now = i == 60 * 12 + 1;
                    c.dragon = (t > 13.0 && t < 22.0).then_some((DragonAct::CraterLoop, t - 13.0));
                } else if t > 26.0 {
                    c.dragon = (t < 35.0).then_some((DragonAct::FlyBy, t - 26.0));
                }
                c.golem = (t > 10.0).then_some(t - 10.0);
                cast.step(&c, 1.0 / 60.0, &mut frame);
                assert!(frame.sprites.len() >= 11);
                for s in &frame.sprites {
                    assert!(s.bones.iter().flatten().all(|v| v.is_finite() && v.abs() < 9_000.0), "t={t}");
                }
                assert!(frame.cable.iter().all(|p| p.y < 1_400.0 && p.y > 300.0), "cable flew off at {t}");
            }
        }
    }

    #[test]
    fn left_island_is_a_drummer_and_right_island_a_pit() {
        let rigs = super::super::assets::skeletons().unwrap();
        let mut cast = Cast::new(&rigs, 3).unwrap();
        let mut frame = CastFrame::default();
        cast.step(&cues(1.0, 0.5), 1.0 / 60.0, &mut frame);
        let xs: Vec<f32> = frame.sprites.iter().filter(|s| s.layer == Layer::Ground).map(|s| s.shadow.unwrap().0.x).collect();
        assert_eq!(xs.iter().filter(|x| **x < 1280.0).count(), 1);
        assert_eq!(xs.iter().filter(|x| **x > 1280.0).count(), 8);
    }
}
