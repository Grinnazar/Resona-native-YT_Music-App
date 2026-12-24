//! Body language for humanoid rigs: a pose vocabulary that can be blended, dance moves written in
//! it, and the footwork that keeps soles planted on the rock.

use super::director::{Cues, hash01, smoothstep};
use super::rig::{Affine, Pose, Skeleton, Strand, StrandFeel, V2, v2};
use std::f32::consts::{PI, TAU};

/// A blendable full-body pose. Lengths are fractions of the figure's height, angles are radians.
/// `lean`/`head` are "towards where the figure looks", arms are "raise" amounts.
#[derive(Debug, Clone, Copy, Default)]
pub struct Moves {
    pub hop: f32,
    pub sway: f32,
    pub crouch: f32,
    pub lean: f32,
    pub chest: f32,
    pub head: f32,
    pub jaw: f32,
    pub arm: [[f32; 3]; 2],
    pub foot: [V2; 2],
}

impl Moves {
    pub fn add_scaled(&mut self, o: &Moves, w: f32) {
        self.hop += o.hop * w;
        self.sway += o.sway * w;
        self.crouch += o.crouch * w;
        self.lean += o.lean * w;
        self.chest += o.chest * w;
        self.head += o.head * w;
        self.jaw += o.jaw * w;
        for i in 0..2 {
            for k in 0..3 {
                self.arm[i][k] += o.arm[i][k] * w;
            }
            self.foot[i] = self.foot[i] + o.foot[i] * w;
        }
    }

    pub fn mix(a: &Moves, b: &Moves, t: f32) -> Moves {
        let mut out = Moves::default();
        out.add_scaled(a, 1.0 - t);
        out.add_scaled(b, t);
        out
    }
}

/// 1.0 exactly on the beat, 0.0 between beats.
pub fn on_beat(b: f32) -> f32 {
    (0.5 + 0.5 * (TAU * b).cos()).powf(1.6)
}

/// Airborne arc: pushes off right after the beat and lands on the next one.
pub fn hop_arc(b: f32) -> f32 {
    let t = ((b.rem_euclid(1.0) - 0.12) / 0.76).clamp(0.0, 1.0);
    4.0 * t * (1.0 - t)
}

fn wave(b: f32) -> f32 {
    (TAU * b).sin()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dance {
    Sway,
    FistPump,
    HornsJump,
    Headbang,
    TwoStep,
    Mosh,
}

pub fn dance(kind: Dance, b: f32, seed: f32) -> Moves {
    let hit = on_beat(b);
    let mut m = Moves::default();
    match kind {
        Dance::Sway => {
            let s = wave(b * 0.25 + seed);
            m.sway = 0.022 * s;
            m.lean = 0.05 * s;
            m.head = 0.10 * hit + 0.05 * s;
            m.crouch = 0.010 * hit;
            m.arm = [[-0.35 + 0.10 * s, -0.25, 0.0], [-0.35 - 0.10 * s, -0.25, 0.0]];
        }
        Dance::FistPump => {
            let lead = usize::from(seed > 0.5);
            m.crouch = 0.035 * hit;
            m.lean = 0.10 * hit;
            m.chest = 0.08 * wave(b * 0.5);
            m.head = 0.22 * hit;
            m.arm[lead] = [0.42 - 0.62 * hit, 0.40 - 0.75 * hit, 0.2 * hit];
            m.arm[1 - lead] = [-0.25 + 0.15 * wave(b), -0.2, 0.0];
            m.sway = 0.02 * wave(b * 0.5);
        }
        Dance::HornsJump => {
            let air = hop_arc(b);
            m.hop = 0.13 * air;
            m.crouch = 0.055 * hit;
            m.arm = [[0.20 + 0.25 * air, 0.12 - 0.35 * hit, 0.0], [0.20 + 0.25 * air, 0.12 - 0.35 * hit, 0.0]];
            m.head = -0.12 + 0.25 * hit;
            m.foot = [v2(-0.02 * air, 0.0), v2(0.02 * air, 0.0)];
        }
        Dance::Headbang => {
            m.lean = 0.16 + 0.30 * hit;
            m.chest = 0.10 + 0.24 * hit;
            m.head = -0.30 + 1.0 * hit;
            m.crouch = 0.05 + 0.03 * hit;
            m.arm = [[-0.30 - 0.25 * hit, 0.3 * hit, 0.0], [-0.30 - 0.25 * hit, 0.3 * hit, 0.0]];
        }
        Dance::TwoStep => {
            // Hardcore two-step: knees and opposite elbows drive on every beat.
            let s = wave(b * 0.5);
            m.sway = 0.04 * s;
            m.lean = 0.14;
            m.chest = -0.16 * s;
            m.head = 0.2 * hit;
            m.arm = [[0.55 * s, 0.35 * s, 0.0], [-0.55 * s, -0.35 * s, 0.0]];
            m.foot = [
                v2(0.06 * s, -0.17 * s.max(0.0)),
                v2(-0.06 * s, -0.17 * (-s).max(0.0)),
            ];
            m.crouch = 0.03;
        }
        Dance::Mosh => {
            // Windmilling arms with uneven timing, stomps and shoulder checks.
            let j = b * 1.0 + 0.35 * wave(b * 0.37 + seed);
            m.sway = 0.07 * wave(b * 0.5 + seed);
            m.lean = 0.22 * wave(b * 0.5 + seed + 0.12);
            m.chest = 0.25 * wave(j);
            m.head = 0.30 * wave(j * 0.5 + 0.2) + 0.25 * hit;
            m.crouch = 0.06 * hit;
            m.arm = [
                [0.75 * wave(j), 0.8 * wave(j + 0.18), 0.3 * wave(j * 2.0)],
                [0.75 * wave(j + 0.45), 0.8 * wave(j + 0.63), 0.3 * wave(j * 2.0 + 0.3)],
            ];
            let s = wave(b * 0.5 + 0.25);
            m.foot = [v2(-0.03, -0.09 * s.max(0.0)), v2(0.03, -0.09 * (-s).max(0.0))];
        }
    }
    m
}

/// Procedural stepping: feet stay glued to the ground until the body has drifted too far, then they
/// step over one at a time.
#[derive(Debug, Clone, Default)]
pub struct Footwork {
    at: [f32; 2],
    step: [Option<(f32, f32, f32)>; 2],
    last: usize,
    pub landed: Option<usize>,
}

impl Footwork {
    /// `body` is the horizontal drift (px) the feet should follow. Returns planted offsets.
    pub fn update(&mut self, dt: f32, body: f32, stride: f32, step_secs: f32) -> [V2; 2] {
        self.landed = None;
        if self.step.iter().all(Option::is_none) {
            let next = 1 - self.last;
            let err = body - self.at[next];
            if err.abs() > stride {
                // Overshoot a little so a steady walk needs fewer steps.
                self.step[next] = Some((self.at[next], body + err.signum() * stride * 0.6, 0.0));
                self.last = next;
            } else if (body - self.at[self.last]).abs() > stride {
                self.last = next;
            }
        }
        let mut out = [v2(0.0, 0.0); 2];
        for (i, planted) in out.iter_mut().enumerate() {
            let mut lift = 0.0;
            if let Some((from, to, t)) = self.step[i].as_mut() {
                *t += dt / step_secs;
                let k = smoothstep(0.0, 1.0, *t);
                self.at[i] = *from + (*to - *from) * k;
                lift = (PI * t.min(1.0)).sin() * stride * 0.7;
                if *t >= 1.0 {
                    self.step[i] = None;
                    self.landed = Some(i);
                }
            }
            *planted = v2(self.at[i], -lift);
        }
        out
    }
}

#[derive(Debug, Clone)]
pub struct Arm {
    pub upper: usize,
    pub fore: usize,
    pub hand: Option<usize>,
    /// Rotation direction that lifts this arm.
    pub up: f32,
}

#[derive(Debug, Clone)]
struct Leg {
    thigh: usize,
    shin: usize,
    foot: usize,
}

/// Bone handles of a humanoid rig plus its live physics state.
#[derive(Debug, Clone)]
pub struct Humanoid {
    pub root: usize,
    pub chest: usize,
    neck: Option<usize>,
    pub head: usize,
    jaw: Option<usize>,
    pub arms: [Option<Arm>; 2],
    legs: [Option<Leg>; 2],
    pub strands: Vec<Strand>,
    pub height: f32,
    /// `1.0` looks right, `-1.0` left, `0.0` at the camera.
    pub facing: f32,
    pub ground: V2,
    pub feet: Footwork,
}

impl Humanoid {
    pub fn new(sk: &Skeleton, facing: f32) -> Option<Humanoid> {
        let arm = |s: &str| {
            let upper = sk.bone(&format!("ua{s}"))?;
            let up = if sk.joints[upper].tip.x < sk.joints[upper].pos.x { 1.0 } else { -1.0 };
            Some(Arm { upper, fore: sk.bone(&format!("fa{s}"))?, hand: sk.bone(&format!("ha{s}")), up })
        };
        let leg = |s: &str| {
            Some(Leg {
                thigh: sk.bone(&format!("th{s}"))?,
                shin: sk.bone(&format!("sh{s}"))?,
                foot: sk.bone(&format!("ft{s}"))?,
            })
        };
        let head = sk.bone("head")?;
        let legs = [leg("L"), leg("R")];
        let soles: Vec<V2> = legs.iter().flatten().map(|l| sk.joints[l.foot].tip).collect();
        let ground = soles.iter().fold(v2(0.0, 0.0), |a, &b| a + b) * (1.0 / soles.len().max(1) as f32);
        Some(Humanoid {
            root: sk.bone("root")?,
            chest: sk.bone("chest")?,
            neck: sk.bone("neck"),
            head,
            jaw: sk.bone("jaw"),
            arms: [arm("L"), arm("R")],
            legs,
            strands: ["hA", "hB", "hC", "hF"].iter().filter_map(|p| Strand::find(sk, p)).collect(),
            height: ground.y - sk.joints[head].tip.y,
            facing,
            ground,
            feet: Footwork::default(),
        })
    }

    /// Applies body, head, arms and planted legs. `travel` shifts the figure, `feet` are the ground
    /// offsets from [`Footwork`].
    pub fn pose(&self, sk: &Skeleton, pose: &mut Pose, m: &Moves, travel: V2, feet: [V2; 2]) {
        let h = self.height;
        let fwd = if self.facing == 0.0 { 1.0 } else { self.facing };
        let face_on = self.facing == 0.0;
        let air = v2(0.0, -m.hop * h);
        pose.begin(sk);
        let body = travel + air + v2(m.sway * h, m.crouch * h);
        // Someone facing the camera bangs their head *towards* us: foreshorten instead of rotating.
        let (lean, squash) = if face_on { (m.lean * 0.25, 1.0 - 0.16 * m.lean.abs()) } else { (m.lean, 1.0) };
        pose.turn_with(sk, self.root, fwd * lean * 0.45, body, v2(1.0, 1.0));
        pose.turn_with(sk, self.chest, fwd * (lean * 0.55 + m.chest), v2(0.0, 0.0), v2(1.0, squash));
        if let Some(n) = self.neck {
            pose.turn(sk, n, fwd * m.head * 0.35);
        }
        let head_rot = if self.neck.is_some() { m.head * 0.65 } else { m.head };
        if face_on {
            let nod = m.head.clamp(-0.6, 1.1);
            pose.turn_with(sk, self.head, nod * 0.12, v2(0.0, nod * 0.022 * h), v2(1.0, 1.0 - 0.14 * nod.max(0.0)));
        } else {
            pose.turn(sk, self.head, fwd * head_rot);
        }
        if let Some(j) = self.jaw {
            pose.turn_with(sk, j, -fwd * m.jaw * 0.22, v2(0.0, m.jaw * 0.012 * h), v2(1.0, 1.0));
        }
        for (arm, raise) in self.arms.iter().zip(m.arm) {
            if let Some(a) = arm {
                pose.turn(sk, a.upper, a.up * raise[0]);
                pose.turn(sk, a.fore, a.up * raise[1]);
                if let Some(hand) = a.hand {
                    pose.turn(sk, hand, a.up * raise[2]);
                }
            }
        }
        for (i, leg) in self.legs.iter().enumerate() {
            let Some(l) = leg else { continue };
            let ankle = sk.joint(l.foot);
            let lift = m.foot[i] * h;
            let target = ankle + feet[i] + air + lift;
            pose.reach(sk, l.thigh, l.shin, ankle, target);
            let tip = ((-lift.y - feet[i].y) / h * 2.4).clamp(0.0, 0.5) + 0.35 * (m.hop * 6.0).clamp(0.0, 1.0);
            let toe = if sk.joints[l.foot].tip.x < ankle.x { -1.0 } else { 1.0 };
            pose.set(l.foot, Affine::pivot(ankle, target, toe * tip, v2(1.0, 1.0)));
        }
    }

    pub fn hair(&mut self, sk: &Skeleton, pose: &mut Pose, dt: f32, feel: StrandFeel) {
        for s in &mut self.strands {
            s.step(sk, pose, dt, feel);
        }
    }
}

/// Picks a dance for a block of eight beats so that neighbours rarely do the same thing.
pub fn pick_dance(cues: &Cues, seed: u32, block: i32) -> Dance {
    let r = hash01(seed.wrapping_mul(131).wrapping_add(block as u32));
    if cues.eruption_env > 0.25 {
        return [Dance::HornsJump, Dance::Mosh, Dance::Headbang][(r * 3.0) as usize % 3];
    }
    if cues.energy_slow.max(cues.loud * 0.8) < 0.34 {
        return Dance::Sway;
    }
    if cues.loud > 0.55 {
        [Dance::Headbang, Dance::Mosh, Dance::TwoStep, Dance::HornsJump, Dance::FistPump][(r * 5.0) as usize % 5]
    } else {
        [Dance::FistPump, Dance::Sway, Dance::FistPump, Dance::TwoStep][(r * 4.0) as usize % 4]
    }
}

/// Crossfading dance player for one dancer.
#[derive(Debug, Clone)]
pub struct DanceMixer {
    current: Dance,
    previous: Dance,
    fade: f32,
    block: i32,
}

impl Default for DanceMixer {
    fn default() -> Self {
        Self { current: Dance::Sway, previous: Dance::Sway, fade: 1.0, block: i32::MIN }
    }
}

impl DanceMixer {
    pub fn step(&mut self, cues: &Cues, dt: f32, seed: u32) -> Moves {
        let r = hash01(seed);
        let block = ((cues.beat + r * 8.0) / 8.0).floor() as i32;
        let quiet = cues.energy < 0.3 && self.current != Dance::Sway;
        if block != self.block || cues.eruption_now || quiet {
            self.block = block;
            let next = if quiet { Dance::Sway } else { pick_dance(cues, seed, block) };
            if next != self.current {
                self.previous = self.current;
                self.current = next;
                self.fade = 0.0;
            }
        }
        self.fade = (self.fade + dt / 0.35).min(1.0);
        // Humans are never perfectly on the grid.
        let b = cues.beat + (r - 0.5) * 0.16;
        let half = if cues.bpm > 165.0 { 0.5 } else { 1.0 };
        let a = dance(self.previous, b * half, r);
        let c = dance(self.current, b * half, r);
        let mut m = Moves::mix(&a, &c, smoothstep(0.0, 1.0, self.fade));
        let gusto = 0.72 + 0.34 * cues.energy + 0.25 * cues.eruption_env;
        let base = m;
        m = Moves::default();
        m.add_scaled(&base, gusto);
        m
    }

    pub fn is(&self, d: Dance) -> bool {
        self.current == d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feet_stay_put_for_small_sway_and_step_for_real_moves() {
        let mut f = Footwork::default();
        for i in 0..120 {
            let feet = f.update(1.0 / 60.0, 6.0 * (i as f32 * 0.1).sin(), 20.0, 0.2);
            assert_eq!(feet, [v2(0.0, 0.0); 2]);
        }
        let mut airborne = 0;
        for i in 0..240 {
            let feet = f.update(1.0 / 60.0, i as f32 * 0.5, 20.0, 0.2);
            airborne += usize::from(feet.iter().any(|p| p.y < -1.0));
            assert!(feet.iter().any(|p| p.y == 0.0), "both feet off the ground while walking");
        }
        assert!(airborne > 20);
        assert!((f.at[0] - 120.0).abs() < 45.0 && (f.at[1] - 120.0).abs() < 45.0);
    }

    #[test]
    fn hop_starts_and_lands_on_the_ground() {
        assert_eq!(hop_arc(0.0), 0.0);
        assert_eq!(hop_arc(0.99), 0.0);
        assert!(hop_arc(0.5) > 0.99);
        assert!(on_beat(3.0) > 0.99 && on_beat(3.5) < 0.01);
    }
}
