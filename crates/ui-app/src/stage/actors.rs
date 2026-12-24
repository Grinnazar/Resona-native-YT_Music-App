//! The cast: turns music cues into posed characters and the physical events they cause
//! (dust, lava splashes, dragon fire).

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use super::director::{Cues, DragonAct, hash01, smoothstep};
use super::moves::{DanceMixer, Dance, Humanoid, Moves, hop_arc, on_beat};
use super::rig::{Affine, MAX_BONES, Pose, Skeleton, StrandFeel, V2, v2};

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
    /// Colour multiplier and opacity.
    pub tint: [f32; 4],
    /// Rim light, lava heat boost, haze, waterline (canvas y, or a huge value).
    pub look: [f32; 4],
    /// `-1.0` when mirrored, so rim light stays on the correct side.
    pub mirror: f32,
    /// Ground contact for the soft shadow: centre and half width.
    pub shadow: Option<(V2, f32)>,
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

#[derive(Default)]
pub struct CastFrame {
    pub sprites: Vec<SpriteDraw>,
    pub events: Vec<StageEvent>,
    pub fire: Option<FireBreath>,
    /// Waist of the golem while it stands in the lava, with how far it is out.
    pub golem_waist: Option<(V2, f32)>,
    pub cable: Vec<V2>,
}

const NO_CLIP: f32 = 1.0e6;
const HAIR: StrandFeel = StrandFeel { stiff_root: 230.0, stiff_tip: 85.0, damping: 5.0, force: v2(-60.0, 90.0), max_bend: 0.42 };

fn chase(cur: &mut f32, target: f32, dt: f32, tau: f32) {
    *cur += (1.0 - (-dt / tau).exp()) * (target - *cur);
}

fn sprite(sk: &Skeleton, pose: &Pose, place: &Affine, layer: Layer) -> SpriteDraw {
    let mut bones = [[0.0; 4]; MAX_BONES * 2];
    pose.emit(sk, place, &mut bones);
    SpriteDraw {
        layer,
        first_index: sk.first_index,
        index_count: sk.index_count,
        bones,
        tint: [1.0; 4],
        look: [0.5, 0.0, 0.0, NO_CLIP],
        mirror: if place.a * place.d < 0.0 { -1.0 } else { 1.0 },
        shadow: None,
    }
}

/// Random strolling inside a range: picks a new spot every few bars.
#[derive(Default)]
struct Stroll {
    x: f32,
    goal: f32,
    block: i32,
}

impl Stroll {
    fn step(&mut self, cues: &Cues, dt: f32, seed: u32, range: (f32, f32), beats: f32) -> f32 {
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
struct Repertoire<const N: usize> {
    w: [f32; N],
    block: i32,
    current: usize,
}

impl<const N: usize> Repertoire<N> {
    fn new() -> Self {
        let mut w = [0.0; N];
        w[0] = 1.0;
        Self { w, block: i32::MIN, current: 0 }
    }

    fn step(&mut self, dt: f32, tau: f32) {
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
    set: Repertoire<5>,
    stroll: Stroll,
    strum: f32,
    tilt: f32,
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
        if erupting {
            self.set.current = Self::BANG;
        }
        self.set.step(dt, 0.22);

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
            + self.set.w[Self::STALK] * 0.07 * w4;
        chase(&mut self.tilt, tilt, dt, 0.06);
        self.pose.turn(&self.sk, self.guitar, self.tilt);
        let gm = self.pose.at(&self.sk, self.guitar);
        // Fretting arm follows the neck, strumming hand sweeps across the strings.
        if let Some(arm) = &self.body.arms[1] {
            let wrist = self.sk.joints[arm.fore].tip;
            self.pose.reach(&self.sk, arm.upper, arm.fore, wrist, gm.apply(wrist));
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
        let feel = StrandFeel { force: v2(-160.0, 60.0 + 260.0 * self.set.w[Self::BANG]), stiff_tip: 60.0, ..HAIR };
        self.body.hair(&self.sk, &mut self.pose, dt, feel);

        let mut s = sprite(&self.sk, &self.pose, &Affine::IDENTITY, Layer::Front);
        s.shadow = Some((self.body.ground + v2(x, 6.0), 190.0));
        s.look[0] = 0.75;
        out.sprites.push(s);
    }
}

// ───────────────────────────── singer ─────────────────────────────

struct Singer {
    sk: Skeleton,
    body: Humanoid,
    pose: Pose,
    set: Repertoire<4>,
    stroll: Stroll,
    voice: f32,
    cable: Vec<(V2, V2)>,
}

impl Singer {
    const SING: usize = 0;
    const SCREAM: usize = 1;
    const FIST: usize = 2;
    const BANG: usize = 3;
    /// Where the cable leaves the microphone in the painting.
    const PLUG: V2 = v2(2222.0, 932.0);
    const CABLE_END: V2 = v2(2585.0, 1302.0);

    fn step(&mut self, cues: &Cues, dt: f32, seed: u32, out: &mut CastFrame) {
        let b = cues.beat;
        let erupting = cues.eruption_env > 0.12;
        let block = (b / 8.0).floor() as i32;
        if block != self.set.block || cues.eruption_now {
            self.set.block = block;
            let r = hash01(seed ^ (block as u32).wrapping_mul(389) ^ 0x77);
            self.set.current = if cues.energy_slow < 0.3 {
                Self::SING
            } else if cues.loud > 0.5 {
                [Self::SCREAM, Self::FIST, Self::BANG, Self::SCREAM, Self::SING][(r * 5.0) as usize % 5]
            } else {
                [Self::SING, Self::FIST, Self::SING][(r * 3.0) as usize % 3]
            };
        }
        if erupting {
            let t = cues.eruption.unwrap_or(0.0);
            self.set.current = if t < 2.4 { Self::SCREAM } else { Self::BANG };
        }
        self.set.step(dt, 0.24);

        let hit = on_beat(b);
        let w2 = (TAU * b * 0.5).sin();
        let w4 = (TAU * b * 0.25 + 0.6).sin();
        let shake = (TAU * b * 4.0).sin() * 0.5 + (TAU * b * 5.7).sin() * 0.5;
        // Phrases: roughly three beats of voice, one beat of breath, opened further by the mids.
        let phrase = smoothstep(0.0, 0.10, (b * 0.25).fract()) * (1.0 - smoothstep(0.74, 0.84, (b * 0.25).fract()));
        let syllable = 0.55 + 0.45 * (TAU * b * 1.0 + 0.9).sin().abs();
        let voice = phrase * syllable * (0.35 + 0.65 * cues.mid.max(cues.energy)) * smoothstep(0.03, 0.2, cues.energy);
        chase(&mut self.voice, voice.max(self.set.w[Self::SCREAM] * phrase), dt, 0.05);

        // Free arm is index 1 (painted out to the side), the microphone hand is solved by IK.
        let sing = Moves {
            sway: 0.022 * w2, crouch: 0.014 * hit, lean: 0.05 * w4, chest: 0.05 * w2,
            head: 0.05 * hit - 0.06 * w4,
            arm: [[0.0; 3], [0.18 + 0.22 * w4, 0.20 + 0.25 * w2, 0.2 * w2]], ..Default::default()
        };
        let scream = Moves {
            sway: 0.05 + 0.008 * shake, crouch: 0.085 + 0.015 * hit, lean: 0.34 + 0.04 * hit, chest: 0.12 + 0.012 * shake,
            head: 0.10 + 0.05 * hit + 0.02 * shake,
            arm: [[0.0; 3], [0.55 + 0.12 * hit + 0.05 * shake, 0.35 + 0.08 * shake, 0.25]], ..Default::default()
        };
        let fist = Moves {
            sway: 0.015 * w2, crouch: 0.025 * hit, lean: -0.10 + 0.05 * hit, chest: -0.04,
            head: -0.10 + 0.14 * hit,
            arm: [[0.0; 3], [1.75 - 0.30 * hit, 0.45 - 0.55 * hit, -0.15 * hit]], ..Default::default()
        };
        let bang = Moves {
            sway: 0.02 * w4, crouch: 0.05 + 0.03 * hit, lean: 0.06 + 0.40 * hit, chest: 0.02 + 0.14 * hit,
            head: -0.50 + 1.15 * hit,
            arm: [[0.0; 3], [0.30 - 0.35 * hit, 0.35 * hit, 0.0]], ..Default::default()
        };
        let mut m = Moves::default();
        for (mv, w) in [sing, scream, fist, bang].iter().zip(self.set.w) {
            m.add_scaled(mv, w);
        }
        m.jaw = (self.voice - 0.45) * 1.5;
        let x = self.stroll.step(cues, dt, seed ^ 0xA3, (-52.0, 34.0), 8.0);
        let feet = self.body.feet.update(dt, x, 22.0, 0.30 - 0.10 * cues.energy);
        if self.body.feet.landed.is_some() && cues.energy > 0.3 {
            out.events.push(StageEvent::Dust { at: self.body.ground + v2(x, 0.0), power: 0.25 });
        }
        self.body.pose(&self.sk, &mut self.pose, &m, v2(x, 0.0), feet);

        // Mic stays at the mouth while singing and drops in front of the chest during headbangs.
        if let Some(arm) = self.body.arms[0].clone() {
            let hand = arm.hand.unwrap_or(arm.fore);
            let wrist = self.sk.joint(hand);
            let head = self.pose.at(&self.sk, self.body.head);
            let chest = self.pose.at(&self.sk, self.body.chest);
            let down = self.set.w[Self::BANG];
            let at_mouth = head.apply(wrist + v2(0.0, -1.0));
            let low = chest.apply(wrist + v2(-6.0, 52.0));
            let target = at_mouth.lerp(low, down);
            self.pose.reach(&self.sk, arm.upper, arm.fore, wrist, target);
            let rot = head.rotation() * (1.0 - down) + (chest.rotation() - 0.25) * down;
            self.pose.set(hand, Affine::pivot(wrist, target, rot, v2(1.0, 1.0)));
            let plug = self.pose.point(&self.sk, hand, Self::PLUG);
            self.step_cable(plug, dt);
        }
        let feel = StrandFeel { force: v2(150.0, 80.0 + 200.0 * self.set.w[Self::BANG]), ..HAIR };
        self.body.hair(&self.sk, &mut self.pose, dt, feel);

        // Two rounds of corner cutting turn the rope nodes into a smooth curve.
        let mut line: Vec<V2> = self.cable.iter().map(|p| p.0).collect();
        for _ in 0..2 {
            let ends = (line[0], line[line.len() - 1]);
            line = std::iter::once(ends.0)
                .chain(line.windows(2).flat_map(|w| [w[0].lerp(w[1], 0.25), w[0].lerp(w[1], 0.75)]))
                .chain(std::iter::once(ends.1))
                .collect();
        }
        out.cable = line;
        let mut s = sprite(&self.sk, &self.pose, &Affine::IDENTITY, Layer::Front);
        s.shadow = Some((self.body.ground + v2(x, 6.0), 170.0));
        s.look[0] = 0.75;
        out.sprites.push(s);
    }

    /// Verlet rope with a floor.
    fn step_cable(&mut self, plug: V2, dt: f32) {
        const N: usize = 22;
        const SEG: f32 = 33.0;
        if self.cable.is_empty() {
            self.cable = (0..N)
                .map(|i| {
                    let t = i as f32 / (N - 1) as f32;
                    let mut p = plug.lerp(Self::CABLE_END, t);
                    p.y = (p.y + 340.0 * (PI * t).sin()).min(1290.0);
                    (p, p)
                })
                .collect();
        }
        let steps = (dt / 0.012).ceil().clamp(1.0, 6.0) as usize;
        let h = dt / steps as f32;
        for _ in 0..steps {
            for (p, q) in &mut self.cable {
                let vel = (*p - *q) * (1.0 - 1.6 * h);
                *q = *p;
                *p = *p + vel + v2(0.0, 1500.0 * h * h);
            }
            for _ in 0..10 {
                self.cable[0].0 = plug;
                self.cable[N - 1].0 = Self::CABLE_END;
                for i in 0..N - 1 {
                    let d = self.cable[i + 1].0 - self.cable[i].0;
                    let fix = d * (0.5 * (1.0 - SEG / d.len().max(1e-3)));
                    self.cable[i].0 = self.cable[i].0 + fix;
                    self.cable[i + 1].0 = self.cable[i + 1].0 - fix;
                }
                // Rubber resists bending, which irons out kinks.
                for i in 1..N - 1 {
                    let mid = (self.cable[i - 1].0 + self.cable[i + 1].0) * 0.5;
                    self.cable[i].0 = self.cable[i].0.lerp(mid, 0.10);
                }
                for (i, (p, q)) in self.cable.iter_mut().enumerate() {
                    let floor = 1262.0 + 30.0 * i as f32 / N as f32;
                    if p.y > floor {
                        p.y = floor;
                        // Friction: a cable on rock doesn't slide much.
                        q.x += (p.x - q.x) * 0.4;
                    }
                }
            }
        }
    }
}

// ───────────────────────────── the pair ─────────────────────────────

struct Partner {
    sk: Skeleton,
    body: Humanoid,
    pose: Pose,
    home: f32,
}

/// Two people, one routine: rock step, twirl, swinging each other around, banging heads together.
struct Pair {
    her: Partner,
    him: Partner,
    /// Half turns around each other, and the target.
    turn: f32,
    turn_goal: f32,
    step_block: i32,
    twirl: f32,
    together: f32,
}

impl Pair {
    const CENTER: V2 = v2(676.0, 1204.0);
    const HANDS: V2 = v2(689.0, 1021.0);

    fn step(&mut self, cues: &Cues, dt: f32, out: &mut CastFrame) {
        let b = cues.beat;
        let lively = smoothstep(0.25, 0.55, cues.energy_slow.max(cues.energy * 0.8));
        let wild = cues.eruption_env;
        let phrase = b.rem_euclid(16.0);
        let beat_no = b.floor() as i32;
        if beat_no != self.step_block {
            self.step_block = beat_no;
            let n = beat_no.rem_euclid(16);
            let swing = wild > 0.2 && beat_no % 2 == 0 || lively > 0.5 && matches!(n, 8 | 10);
            if swing {
                self.turn_goal += 1.0;
            }
            if lively > 0.5 && (n == 4 || (wild > 0.2 && n == 12)) {
                self.twirl = 1.0;
            }
        }
        let spin_speed = cues.bpm / 60.0 / 1.4;
        self.turn = (self.turn + dt * spin_speed).min(self.turn_goal);
        self.twirl = (self.twirl - dt * cues.bpm / 60.0 / 1.5).max(0.0);
        let turning = smoothstep(0.0, 0.1, self.turn_goal - self.turn);
        let bang = if (12.0..16.0).contains(&phrase) || (wild > 0.2 && phrase < 4.0) { lively } else { 0.0 };
        chase(&mut self.together, bang, dt, 0.2);

        // Eased half turn: cos goes 1 → -1 as they swing past each other.
        let done = self.turn.floor();
        let theta = PI * (done + smoothstep(0.0, 1.0, self.turn - done));
        let hit = on_beat(b);
        let w1 = (TAU * b).sin();
        let w2 = (TAU * b * 0.5).sin();
        let rock = lively * (1.0 - self.together);

        // Joined hands trace a circle in the rock step and pump when they bang heads.
        let grip = v2(12.0 * w2 * rock, 9.0 * w1 * rock - 14.0 * hit * self.together - 16.0 * turning);
        let free = 1.0 - smoothstep(0.0, 0.15, self.twirl) * smoothstep(0.0, 0.25, 1.0 - (self.twirl - 0.75).max(0.0) * 4.0);
        let hop = (0.045 * hop_arc(b) * lively + 0.07 * hop_arc(b) * wild) * (1.0 - self.together * 0.7);

        for (who, side) in [(&mut self.her, -1.0f32), (&mut self.him, 1.0)] {
            let her = side < 0.0;
            // Counter-moving rock step: together on one, apart on two.
            let step_in = -side * w2 * 0.045 * rock;
            let twirl_now = if her { self.twirl } else { 0.0 };
            let m = Moves {
                hop,
                // They lean back before banging heads, or they would crack their skulls.
                sway: step_in + side * (0.055 + 0.03 * hit) * self.together + 0.015 * (TAU * b * 0.25).sin() * (1.0 - lively),
                crouch: 0.03 * hit * (0.4 + 0.6 * lively) + 0.03 * self.together,
                lean: -0.10 * turning - 0.05 * rock * w2 + self.together * (0.02 + 0.17 * hit),
                chest: 0.07 * w2 * rock * side,
                head: 0.14 * hit * (1.0 - self.together) + self.together * (-0.28 + 0.88 * hit),
                jaw: 0.0,
                arm: if her {
                    [
                        [0.15 * w1 * lively - 0.55 * (1.0 - lively) - 0.4 * self.together * hit, 0.25 * hit * lively - 0.3 * (1.0 - lively), 0.0],
                        [0.9 * (1.0 - free), 0.5 * (1.0 - free), 0.0],
                    ]
                } else {
                    [
                        [0.3 * (1.0 - free), 0.3 * hit * (1.0 - free), 0.0],
                        [0.12 - 0.35 * hit * lively - 0.7 * (1.0 - lively), 0.3 * w1 * lively, 0.0],
                    ]
                },
                foot: [
                    v2(0.0, -0.045 * lively * w2.max(0.0)),
                    v2(0.0, -0.045 * lively * (-w2).max(0.0)),
                ],
            };
            who.body.pose(&who.sk, &mut who.pose, &m, v2(0.0, 0.0), Default::default());

            // Whichever arm is on the partner's side holds on.
            let joined = if her { 1 } else { 0 };
            if let Some(arm) = who.body.arms[joined].clone() {
                let hand = arm.hand.unwrap_or(arm.fore);
                let wrist = who.sk.joint(hand);
                let palm = who.sk.joints[hand].tip;
                let loose = who.pose.point(&who.sk, hand, wrist);
                let held = Self::HANDS + grip + v2(0.0, -hop * who.body.height) + (wrist - palm);
                who.pose.reach(&who.sk, arm.upper, arm.fore, wrist, loose.lerp(held, free));
            }
            let hair = StrandFeel { force: v2(side * 80.0 - 260.0 * turning * side, 120.0 + 200.0 * self.together), ..HAIR };
            who.body.hair(&who.sk, &mut who.pose, dt, hair);

            let cos = theta.cos();
            let flat = |c: f32| c.signum() * c.abs().max(0.5);
            // A twirl is a full extra turn on the spot.
            let twirl_cos = (TAU * smoothstep(0.0, 1.0, twirl_now)).cos();
            let sx = flat(cos) * flat(twirl_cos);
            let depth = theta.sin() * side * 13.0;
            let scale = 1.0 + depth * 0.004;
            let x = Self::CENTER.x + (who.home - Self::HANDS.x) * cos;
            let place = Affine::pivot(v2(who.home, Self::CENTER.y), v2(x, Self::CENTER.y + depth), 0.0, v2(sx * scale, scale));
            let mut s = sprite(&who.sk, &who.pose, &place, Layer::Ground);
            s.look = [0.65, 0.0, 0.0, NO_CLIP];
            s.shadow = Some((v2(x, Self::CENTER.y + depth + 6.0), 74.0));
            out.sprites.push(s);
            if cues.kick_now && lively > 0.4 || turning > 0.5 && hash01((b * 97.0) as u32) < 0.3 {
                out.events.push(StageEvent::Dust { at: v2(x, Self::CENTER.y + depth), power: 0.35 + 0.5 * wild });
            }
        }
    }
}

// ───────────────────────────── circle crowd ─────────────────────────────

struct Dancer {
    sk: Skeleton,
    body: Humanoid,
    pose: Pose,
    mix: DanceMixer,
    seed: u32,
    mirror: f32,
    slot: f32,
    was_air: bool,
}

struct Circle {
    dancers: Vec<Dancer>,
    spin: f32,
}

impl Circle {
    const CENTER: V2 = v2(1968.0, 1166.0);
    const RADIUS: V2 = v2(196.0, 44.0);

    fn step(&mut self, cues: &Cues, dt: f32, out: &mut CastFrame) {
        // The ring slowly rotates like a circle pit; people only travel while they are in the air
        // or stepping, so nobody slides.
        let pit = 0.10 * cues.loud + 0.35 * cues.eruption_env;
        self.spin += dt * pit;
        let n = self.dancers.len() as f32;
        for d in &mut self.dancers {
            let m = d.mix.step(cues, dt, d.seed);
            let a = TAU * (d.slot / n) + self.spin;
            let place_at = Self::CENTER + v2(Self::RADIUS.x * a.cos(), Self::RADIUS.y * a.sin());
            let depth = a.sin();
            d.body.pose(&d.sk, &mut d.pose, &m, v2(0.0, 0.0), Default::default());
            let hair = StrandFeel { force: v2(0.0, 220.0), ..HAIR };
            d.body.hair(&d.sk, &mut d.pose, dt, hair);
            let scale = 0.93 + 0.13 * depth;
            let place = Affine::pivot(d.body.ground, place_at, 0.0, v2(d.mirror * scale, scale));
            let mut s = sprite(&d.sk, &d.pose, &place, Layer::Ground);
            let far = 0.5 - 0.5 * depth;
            s.look = [0.60, 0.0, 0.02 + 0.17 * far, NO_CLIP];
            s.tint = [1.0 - 0.10 * far, 1.0 - 0.14 * far, 1.0 - 0.10 * far, 1.0];
            s.shadow = Some((place_at + v2(0.0, 4.0), 58.0 * scale * (1.0 - 1.8 * m.hop)));
            out.sprites.push(s);

            let air = m.hop > 0.03;
            let stomp = d.was_air && !air || cues.kick_now && !d.mix.is(Dance::Sway) && hash01(d.seed ^ (cues.beat * 4.0) as u32) < 0.4;
            d.was_air = air;
            if stomp {
                out.events.push(StageEvent::Dust { at: place_at, power: 0.45 + 0.5 * cues.eruption_env });
            }
        }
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
}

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
                if s > 0.55 && self.threw != n && height > 0.8 {
                    self.threw = n;
                    let hand = v2(if left { 1668.0 } else { 1955.0 } + self.x, 690.0);
                    for k in 0..9 {
                        let r = |q: u32| hash01((b * 100.0) as u32 ^ (k * 77 + q));
                        out.events.push(StageEvent::LavaThrow {
                            at: hand + v2(64.0 * (r(1) - 0.5), 70.0 * (r(2) - 0.5)),
                            vel: v2(-dir * (430.0 * r(3) - 130.0) + 90.0 * (r(4) - 0.5), -360.0 - 620.0 * r(5)),
                            size: 7.0 + 15.0 * r(6) * r(6),
                        });
                    }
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
    pair: Pair,
    circle: Circle,
    golem: Golem,
    dragon: Dragon,
    seed: u32,
}

impl Cast {
    pub fn new(rigs: &HashMap<String, Skeleton>, seed: u32) -> Result<Cast, String> {
        let get = |n: &str| rigs.get(n).cloned().ok_or_else(|| format!("rig {n} is missing"));
        let human = |n: &str, facing: f32| -> Result<(Skeleton, Humanoid), String> {
            let sk = get(n)?;
            let body = Humanoid::new(&sk, facing).ok_or_else(|| format!("rig {n} is not a humanoid"))?;
            Ok((sk, body))
        };
        let partner = |n: &str, facing: f32| -> Result<Partner, String> {
            let (sk, body) = human(n, facing)?;
            let home = body.ground.x;
            Ok(Partner { sk, body, pose: Pose::default(), home })
        };
        // Everyone in the ring looks roughly towards its middle; neighbours never share a sprite.
        let ring: [(&str, f32, f32); 10] = [
            ("r4", -1.0, 1.0), ("r3", 0.0, 1.0), ("r6", -1.0, 1.0), ("r1", 0.0, 1.0), ("r2", 1.0, 1.0),
            ("r7", 0.0, 1.0), ("r6", -1.0, -1.0), ("r3", 0.0, -1.0), ("r4", -1.0, -1.0), ("r1", 0.0, -1.0),
        ];
        let mut dancers = Vec::new();
        for (i, (n, facing, mirror)) in ring.into_iter().enumerate() {
            let (sk, body) = human(n, facing)?;
            let jitter = (hash01(seed ^ (i as u32 * 911)) - 0.5) * 0.35;
            dancers.push(Dancer {
                sk, body, mirror, pose: Pose::default(), mix: DanceMixer::default(),
                seed: seed.wrapping_add(i as u32 * 7717), slot: i as f32 + jitter, was_air: false,
            });
        }
        let (man_sk, man) = human("man", 1.0)?;
        let (woman_sk, woman) = human("woman", -1.0)?;
        Ok(Cast {
            guitarist: Guitarist {
                guitar: man_sk.bone("guitar").ok_or("man has no guitar")?,
                sk: man_sk, body: man, pose: Pose::default(), set: Repertoire::new(),
                stroll: Stroll::default(), strum: 0.0, tilt: 0.0,
            },
            singer: Singer {
                sk: woman_sk, body: woman, pose: Pose::default(), set: Repertoire::new(),
                stroll: Stroll::default(), voice: 0.0, cable: Vec::new(),
            },
            pair: Pair {
                her: partner("pw", 1.0)?, him: partner("pm", -1.0)?,
                turn: 0.0, turn_goal: 0.0, step_block: 0, twirl: 0.0, together: 0.0,
            },
            circle: Circle { dancers, spin: 0.0 },
            golem: Golem { sk: get("golem")?, pose: Pose::default(), clock: 0.0, x: 0.0, threw: -1 },
            dragon: Dragon { sk: get("dragon")?, pose: Pose::default(), flap: 0.0 },
            seed,
        })
    }

    pub fn step(&mut self, cues: &Cues, dt: f32, out: &mut CastFrame) {
        out.sprites.clear();
        out.events.clear();
        out.cable.clear();
        out.fire = None;
        out.golem_waist = None;
        self.dragon.step(cues, dt, out);
        self.golem.step(cues, dt, out);
        self.pair.step(cues, dt, out);
        self.circle.step(cues, dt, out);
        self.guitarist.step(cues, dt, self.seed, out);
        self.singer.step(cues, dt, self.seed, out);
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
                assert!(frame.sprites.len() >= 14);
                for s in &frame.sprites {
                    assert!(s.bones.iter().flatten().all(|v| v.is_finite() && v.abs() < 9_000.0), "t={t}");
                }
                assert!(frame.cable.iter().all(|p| p.y < 1_400.0 && p.y > 300.0), "cable flew off at {t}");
            }
        }
    }

    #[test]
    fn left_island_is_a_pair_and_right_island_a_circle() {
        let rigs = super::super::assets::skeletons().unwrap();
        let mut cast = Cast::new(&rigs, 3).unwrap();
        let mut frame = CastFrame::default();
        cast.step(&cues(1.0, 0.5), 1.0 / 60.0, &mut frame);
        let xs: Vec<f32> = frame.sprites.iter().filter(|s| s.layer == Layer::Ground).map(|s| s.shadow.unwrap().0.x).collect();
        assert_eq!(xs.iter().filter(|x| **x < 1280.0).count(), 2);
        assert_eq!(xs.iter().filter(|x| **x > 1280.0).count(), 10);
    }
}
