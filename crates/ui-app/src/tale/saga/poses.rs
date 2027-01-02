//! How people hold themselves: single poses, the moves that lead from one to the next, and steps.
//!
//! Angles: an arm or a leg that hangs straight down is at 0 and swings forward with a positive angle;
//! back and head lean back with a positive one. A weapon points where the forearm would point if it
//! was turned by 90 degrees, plus the wrist. Lengths are metres for somebody who is 2 m tall.

use std::f32::consts::{PI, TAU};

use egui::{Vec2, vec2};

use crate::progress_bar::scene::rng::{lerp, noise1, smoothstep};

/// Height of the hip joint and of the ankle.
pub const HIP: f32 = 0.98;
pub const ANKLE: f32 = 0.08;
pub const THIGH: f32 = 0.46;
pub const SHIN: f32 = 0.44;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// How far the hip is away from where it is when he stands straight.
    pub hip: [f32; 2],
    /// Pelvis, back and head.
    pub tip: f32,
    pub chest: f32,
    pub head: f32,
    /// Upper arm, forearm and wrist, on the side of the viewer and on the other one.
    pub near: [f32; 3],
    pub far: [f32; 3],
    /// Where the feet stand and how they are tilted, on both sides.
    pub feet: [[f32; 3]; 2],
    /// Turns all of him around his hip: rolling, falling, lying.
    pub roll: f32,
    /// How firmly the other hand holds the weapon as well.
    pub both: f32,
}

const fn pose(hip: [f32; 2], back: [f32; 3], near: [f32; 3], far: [f32; 3], feet: [[f32; 3]; 2]) -> Pose {
    Pose { hip, tip: back[0], chest: back[1], head: back[2], near, far, feet, roll: 0.0, both: 0.0 }
}

impl Pose {
    pub fn mix(&self, o: &Pose, k: f32) -> Pose {
        let m = |a: f32, b: f32| lerp(a, b, k);
        let m3 = |a: [f32; 3], b: [f32; 3]| [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])];
        Pose {
            hip: [m(self.hip[0], o.hip[0]), m(self.hip[1], o.hip[1])],
            tip: m(self.tip, o.tip),
            chest: m(self.chest, o.chest),
            head: m(self.head, o.head),
            near: m3(self.near, o.near),
            far: m3(self.far, o.far),
            feet: [m3(self.feet[0], o.feet[0]), m3(self.feet[1], o.feet[1])],
            roll: m(self.roll, o.roll),
            both: m(self.both, o.both),
        }
    }

    const fn both(mut self, k: f32) -> Self {
        self.both = k;
        self
    }

    const fn roll(mut self, a: f32) -> Self {
        self.roll = a;
        self
    }
}

const FLAT: [[f32; 3]; 2] = [[-0.12, 0.0, 0.0], [0.13, 0.0, 0.0]];

/// Stands and waits.
pub const EASE: Pose = pose([0.0, -0.015], [0.0, -0.02, 0.0], [-0.10, 0.30, -0.35], [0.14, 0.34, 0.0], FLAT);
/// Knows that it starts any moment.
pub const GUARD: Pose = pose([-0.02, -0.11], [-0.05, -0.12, 0.08], [-0.32, 1.72, -0.35], [0.62, 1.30, 0.0], [[-0.32, 0.0, 0.0], [0.30, 0.0, 0.0]]);
/// The same with a long weapon in both hands.
pub const GUARD_LONG: Pose = pose([-0.03, -0.12], [-0.04, -0.06, 0.05], [-0.10, 1.45, 0.30], [0.8, 0.9, 0.0], [[-0.36, 0.0, 0.0], [0.34, 0.0, 0.0]]).both(1.0);
const GUARD_FIST: Pose = pose([-0.02, -0.13], [-0.06, -0.20, 0.10], [0.20, 2.40, 0.0], [0.72, 1.98, 0.0], [[-0.32, 0.0, 0.0], [0.30, 0.0, 0.0]]);
const GUARD_BOW: Pose = pose([-0.02, -0.08], [0.0, -0.06, 0.05], [0.25, 1.1, 0.0], [0.75, 0.55, 0.35], [[-0.32, 0.0, 0.0], [0.30, 0.0, 0.0]]);
const GUARD_STAFF: Pose = pose([-0.02, -0.08], [-0.02, -0.06, 0.05], [0.42, 0.95, 0.12], [0.55, 1.5, 0.0], [[-0.30, 0.0, 0.0], [0.28, 0.0, 0.0]]);

/// How one gets from a pose to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum By {
    /// Starts and ends softly.
    Soft,
    /// Gets faster and faster: a blow.
    Hit,
    /// Starts fast and runs out.
    Out,
}

pub type Key = (f32, By, Pose);

/// The pose at a time of a move.
pub fn play(from: &Pose, keys: &[Key], t: f32) -> Pose {
    let (mut before, mut t0) = (*from, 0.0);
    for (t1, by, to) in keys {
        if t < *t1 {
            let k = ((t - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
            let k = match by {
                By::Soft => k * k * (3.0 - 2.0 * k),
                By::Hit => k * k * (0.35 + 0.65 * k),
                By::Out => 1.0 - (1.0 - k).powi(3),
            };
            return before.mix(to, k);
        }
        (before, t0) = (*to, *t1);
    }
    before
}

/// Ways to strike. All but a few are held ready until somebody says when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blow {
    /// From above, over the head.
    Over,
    /// From the ground upwards.
    Rise,
    Thrust,
    /// Turns around once with the blade held out.
    Spin,
    /// Jumps and comes down with everything he has.
    Smash,
    /// With the other hand.
    Left,
    Punch,
    Hook,
    Kick,
    Throw,
    /// Throws fire or ice from the open hand.
    Cast,
    /// Drives a staff into the ground.
    Ground,
    /// Lets go of an arrow.
    Shoot,
}

/// A blow: the pose before it, what follows, when it hits, how far it carries him, and when it is over.
pub struct Move {
    pub ready: Pose,
    pub keys: &'static [Key],
    pub hit: f32,
    pub dash: f32,
    pub end: f32,
    /// How high he jumps.
    pub leap: f32,
}

macro_rules! keys {
    ($($t:expr, $by:ident, $p:expr);+ $(;)?) => {{
        const K: &[Key] = &[$(($t, By::$by, $p)),+];
        K
    }};
}

const LUNGE: [[f32; 3]; 2] = [[-0.52, 0.0, -0.45], [0.46, 0.0, 0.0]];
const BACK: [[f32; 3]; 2] = [[-0.40, 0.0, 0.0], [0.26, 0.05, 0.18]];

/// What the blow looks like. `long`: with both hands on the weapon.
pub fn blow(b: Blow, long: bool) -> Move {
    let mut m = match b {
        Blow::Over => Move {
            ready: pose([-0.12, -0.09], [0.06, 0.22, -0.18], [2.70, 1.15, 0.05], [1.25, 0.55, 0.0], BACK),
            keys: keys![
                0.085, Hit, pose([0.17, -0.18], [-0.14, -0.40, 0.25], [1.62, 0.18, -0.95], [-0.35, 0.60, 0.0], LUNGE);
                0.165, Out, pose([0.21, -0.23], [-0.16, -0.52, 0.32], [0.72, 0.22, -1.10], [-0.75, 0.55, 0.0], LUNGE);
                0.34, Out, pose([0.20, -0.22], [-0.15, -0.48, 0.34], [0.55, 0.30, -1.05], [-0.65, 0.65, 0.0], LUNGE);
            ],
            hit: 0.085,
            dash: 0.42,
            end: 0.46,
            leap: 0.0,
        },
        Blow::Rise => Move {
            ready: pose([-0.10, -0.24], [-0.12, -0.24, 0.30], [-1.05, 0.30, -1.55], [1.05, 0.75, 0.0], [[-0.44, 0.0, 0.0], [0.30, 0.0, 0.0]]),
            keys: keys![
                0.09, Hit, pose([0.14, -0.12], [0.02, 0.02, 0.05], [1.15, 0.12, -1.05], [-0.10, 0.75, 0.0], LUNGE);
                0.17, Out, pose([0.20, -0.02], [0.10, 0.26, 0.08], [2.55, 0.28, -0.40], [-0.60, 0.65, 0.0], [[-0.50, 0.0, -0.75], [0.42, 0.0, 0.0]]);
                0.34, Out, pose([0.18, -0.03], [0.08, 0.22, 0.05], [2.70, 0.45, -0.20], [-0.45, 0.80, 0.0], [[-0.50, 0.0, -0.65], [0.42, 0.0, 0.0]]);
            ],
            hit: 0.09,
            dash: 0.40,
            end: 0.45,
            leap: 0.0,
        },
        Blow::Thrust => Move {
            ready: pose([-0.18, -0.16], [0.02, 0.10, -0.05], [-0.95, 1.95, -1.05], [1.35, 0.40, 0.0], [[-0.42, 0.0, 0.0], [0.24, 0.0, 0.0]]),
            keys: keys![
                0.075, Hit, pose([0.30, -0.26], [-0.16, -0.24, 0.30], [1.70, 0.12, -1.48], [-0.80, 0.45, 0.0], [[-0.62, 0.0, -0.60], [0.56, 0.0, 0.0]]);
                0.22, Out, pose([0.33, -0.28], [-0.17, -0.27, 0.32], [1.72, 0.08, -1.46], [-0.90, 0.40, 0.0], [[-0.62, 0.0, -0.62], [0.56, 0.0, 0.0]]);
            ],
            hit: 0.075,
            dash: 0.55,
            end: 0.36,
            leap: 0.0,
        },
        Blow::Spin => Move {
            ready: pose([-0.04, -0.20], [-0.05, 0.05, 0.05], [-1.15, 0.35, -1.35], [1.25, 0.65, 0.0], [[-0.36, 0.0, 0.0], [0.28, 0.0, 0.0]]),
            keys: keys![
                0.12, Hit, pose([0.0, -0.22], [-0.06, -0.12, 0.10], [1.30, 0.10, -1.35], [-1.10, 0.30, 0.0], [[-0.26, 0.0, -0.4], [0.30, 0.0, 0.0]]);
                0.40, Out, pose([0.08, -0.20], [-0.08, -0.18, 0.12], [1.55, 0.10, -1.35], [-1.20, 0.30, 0.0], [[-0.42, 0.0, -0.3], [0.36, 0.0, 0.0]]);
            ],
            hit: 0.30,
            dash: 0.30,
            end: 0.55,
            leap: 0.0,
        },
        Blow::Smash => Move {
            ready: pose([-0.04, -0.34], [-0.10, -0.42, 0.40], [-0.60, 0.55, -1.0], [-0.45, 0.75, 0.0], [[-0.26, 0.0, 0.0], [0.24, 0.0, 0.0]]),
            keys: keys![
                0.10, Out, pose([0.02, 0.03], [0.05, 0.22, 0.10], [2.60, 0.60, 0.00], [2.20, 0.70, 0.0], [[-0.30, 0.0, -1.0], [0.10, 0.02, -0.7]]);
                0.26, Out, pose([0.02, -0.02], [0.12, 0.34, -0.10], [2.85, 0.95, 0.25], [2.40, 0.80, 0.0], [[-0.42, 0.40, -1.2], [0.28, 0.42, -0.4]]);
                0.40, Hit, pose([0.12, -0.40], [-0.22, -0.55, 0.45], [1.10, 0.18, -1.05], [0.20, 0.60, 0.0], [[-0.40, 0.0, -0.5], [0.40, 0.0, 0.0]]);
                0.62, Out, pose([0.12, -0.44], [-0.24, -0.60, 0.50], [0.85, 0.22, -1.05], [-0.10, 0.60, 0.0], [[-0.40, 0.0, -0.5], [0.40, 0.0, 0.0]]);
            ],
            hit: 0.40,
            dash: 1.7,
            end: 0.78,
            leap: 1.15,
        },
        Blow::Left => Move {
            ready: pose([-0.10, -0.15], [0.02, -0.06, 0.05], [0.85, 1.35, -0.7], [-0.75, 1.95, -1.15], [[-0.38, 0.0, 0.0], [0.26, 0.0, 0.0]]),
            keys: keys![
                0.07, Hit, pose([0.24, -0.21], [-0.12, -0.28, 0.28], [-0.55, 1.35, -0.6], [1.72, 0.10, -1.45], LUNGE);
                0.20, Out, pose([0.26, -0.22], [-0.13, -0.30, 0.30], [-0.65, 1.30, -0.6], [1.70, 0.12, -1.45], LUNGE);
            ],
            hit: 0.07,
            dash: 0.36,
            end: 0.32,
            leap: 0.0,
        },
        Blow::Punch => Move {
            ready: pose([-0.12, -0.14], [0.02, 0.08, 0.0], [-0.85, 2.25, 0.0], [1.05, 1.45, 0.0], [[-0.38, 0.0, 0.0], [0.24, 0.0, 0.0]]),
            keys: keys![
                0.07, Hit, pose([0.24, -0.18], [-0.14, -0.30, 0.28], [1.80, 0.06, 0.0], [0.25, 2.10, 0.0], LUNGE);
                0.20, Out, pose([0.26, -0.19], [-0.15, -0.33, 0.30], [1.78, 0.10, 0.0], [0.20, 2.15, 0.0], LUNGE);
            ],
            hit: 0.07,
            dash: 0.40,
            end: 0.32,
            leap: 0.0,
        },
        Blow::Hook => Move {
            ready: pose([-0.08, -0.26], [-0.10, -0.22, 0.25], [0.65, 1.95, 0.0], [-0.55, 0.75, 0.0], [[-0.34, 0.0, 0.0], [0.28, 0.0, 0.0]]),
            keys: keys![
                0.08, Hit, pose([0.16, -0.02], [0.08, 0.18, 0.18], [0.10, 1.95, 0.0], [2.15, 0.95, 0.0], [[-0.44, 0.0, -0.7], [0.36, 0.0, 0.0]]);
                0.22, Out, pose([0.17, 0.0], [0.10, 0.24, 0.22], [0.0, 1.85, 0.0], [2.45, 0.85, 0.0], [[-0.44, 0.0, -0.8], [0.36, 0.0, 0.0]]);
            ],
            hit: 0.08,
            dash: 0.30,
            end: 0.36,
            leap: 0.0,
        },
        Blow::Kick => Move {
            ready: pose([-0.04, -0.08], [0.05, 0.10, 0.0], [0.65, 1.55, 0.0], [0.95, 1.35, 0.0], [[-0.05, 0.42, -0.5], [0.05, 0.0, 0.0]]),
            keys: keys![
                0.08, Hit, pose([0.05, -0.05], [0.22, 0.42, -0.15], [-0.75, 0.85, 0.0], [0.35, 1.25, 0.0], [[0.84, 0.95, 0.70], [0.0, 0.0, 0.0]]);
                0.20, Out, pose([0.05, -0.05], [0.24, 0.45, -0.18], [-0.85, 0.80, 0.0], [0.30, 1.20, 0.0], [[0.84, 0.92, 0.70], [0.0, 0.0, 0.0]]);
                0.34, Soft, pose([0.02, -0.10], [0.05, 0.05, 0.0], [0.45, 1.55, 0.0], [0.90, 1.35, 0.0], [[0.24, 0.25, 0.2], [0.0, 0.0, 0.0]]);
            ],
            hit: 0.08,
            dash: 0.25,
            end: 0.42,
            leap: 0.0,
        },
        Blow::Throw => Move {
            ready: pose([-0.14, -0.10], [0.06, 0.20, -0.12], [2.35, 1.35, -0.2], [1.45, 0.25, 0.0], BACK),
            keys: keys![
                0.07, Hit, pose([0.18, -0.14], [-0.12, -0.30, 0.22], [1.75, 0.08, -1.3], [-0.45, 0.65, 0.0], LUNGE);
                0.24, Out, pose([0.21, -0.17], [-0.15, -0.42, 0.30], [0.75, 0.20, -1.2], [-0.70, 0.60, 0.0], LUNGE);
            ],
            hit: 0.06,
            dash: 0.25,
            end: 0.36,
            leap: 0.0,
        },
        Blow::Cast => Move {
            ready: pose([-0.12, -0.12], [0.04, 0.14, -0.05], [2.15, 0.55, -0.95], [-0.55, 1.95, 0.0], BACK),
            keys: keys![
                0.09, Hit, pose([0.20, -0.16], [-0.12, -0.26, 0.24], [-0.45, 0.55, -0.35], [1.80, 0.03, 0.0], LUNGE);
                0.42, Out, pose([0.16, -0.16], [-0.10, -0.20, 0.20], [-0.55, 0.60, -0.35], [1.75, 0.05, 0.0], LUNGE);
            ],
            hit: 0.09,
            dash: 0.18,
            end: 0.56,
            leap: 0.0,
        },
        Blow::Ground => Move {
            ready: pose([0.0, 0.02], [0.05, 0.18, 0.22], [2.45, 0.35, -1.15], [2.25, 0.55, 0.0], [[-0.22, 0.0, -0.4], [0.18, 0.0, -0.3]]),
            keys: keys![
                0.10, Hit, pose([0.04, -0.36], [-0.12, -0.30, 0.15], [1.02, 0.85, -0.18], [1.20, 0.75, 0.0], [[-0.36, 0.0, -0.4], [0.34, 0.0, 0.0]]);
                0.50, Out, pose([0.04, -0.34], [-0.12, -0.26, 0.05], [1.02, 0.85, -0.18], [1.20, 0.75, 0.0], [[-0.36, 0.0, -0.4], [0.34, 0.0, 0.0]]);
            ],
            hit: 0.10,
            dash: 0.0,
            end: 0.66,
            leap: 0.0,
        },
        Blow::Shoot => Move {
            ready: pose([-0.03, -0.08], [0.0, 0.02, 0.05], [-1.38, 2.72, 0.0], [1.58, 0.02, 0.0], [[-0.32, 0.0, 0.0], [0.28, 0.0, 0.0]]),
            keys: keys![
                0.04, Out, pose([-0.05, -0.08], [0.02, 0.05, 0.05], [-1.62, 2.25, 0.0], [1.60, 0.02, 0.0], [[-0.32, 0.0, 0.0], [0.28, 0.0, 0.0]]);
                0.26, Out, pose([-0.05, -0.08], [0.02, 0.06, 0.05], [-1.80, 1.90, 0.0], [1.56, 0.04, 0.12], [[-0.32, 0.0, 0.0], [0.28, 0.0, 0.0]]);
            ],
            hit: 0.02,
            dash: 0.0,
            end: 0.40,
            leap: 0.0,
        },
    };
    if long {
        m.ready.both = 1.0;
    }
    m
}

/// What somebody holds changes how he waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Grip {
    #[default]
    Fists,
    One,
    /// Both hands on one weapon.
    Long,
    /// One in each hand.
    Two,
    Staff,
    Bow,
}

pub fn guard(g: Grip) -> Pose {
    match g {
        Grip::Fists => GUARD_FIST,
        Grip::One => GUARD,
        Grip::Two => Pose { near: [-0.45, 1.85, -0.75], far: [0.78, 1.30, -0.45], ..GUARD },
        Grip::Long => GUARD_LONG,
        Grip::Staff => GUARD_STAFF,
        Grip::Bow => GUARD_BOW,
    }
}

// Single poses that are held for a while.

pub const BLOCK: Pose = pose([-0.10, -0.20], [0.02, -0.06, 0.12], [0.65, 1.95, 0.75], [1.45, 0.75, 0.0], [[-0.42, 0.0, 0.0], [0.28, 0.0, 0.0]]);
pub const HURT: Pose = pose([-0.16, -0.07], [0.12, 0.36, 0.42], [0.95, 0.55, -0.4], [1.15, 0.45, 0.0], [[-0.40, 0.0, 0.0], [0.24, 0.09, 0.30]]);
pub const DOWN: Pose = pose([0.0, -0.84], [0.0, 0.02, 0.05], [-0.35, 0.25, -1.4], [0.55, 0.45, 0.0], [[-0.10, 0.06, 0.0], [0.16, 0.24, 0.0]]).roll(PI * 0.5);
pub const PRONE: Pose = pose([0.0, -0.82], [0.0, 0.05, 0.25], [2.4, 0.5, -1.4], [2.1, 0.9, 0.0], [[-0.05, 0.02, -0.9], [0.12, 0.20, -0.9]]).roll(-PI * 0.5);
pub const KNEEL: Pose = pose([0.0, -0.45], [-0.04, -0.16, -0.30], [0.35, 0.95, -0.25], [0.55, 0.75, 0.0], [[-0.47, 0.0, -1.25], [0.28, 0.0, 0.0]]);
/// On a log or a stone, 0.42 m high.
pub const SIT: Pose = pose([-0.12, -0.49], [0.02, -0.22, 0.02], [0.45, 0.95, -0.3], [0.55, 0.85, 0.0], [[0.34, 0.0, 0.0], [0.48, 0.0, 0.0]]);
pub const REST: Pose = pose([0.0, -0.80], [0.05, 0.02, 0.0], [0.50, 0.85, 0.0], [0.62, 0.72, 0.0], [[0.30, 0.0, 0.15], [0.16, 0.0, 0.10]]);
pub const CHEER: Pose = pose([0.0, 0.0], [0.04, 0.16, 0.22], [2.90, 0.10, -0.15], [-0.35, 1.95, 0.0], [[-0.22, 0.0, 0.0], [0.24, 0.0, 0.0]]);
pub const GIVE: Pose = pose([0.03, -0.03], [-0.02, -0.10, -0.05], [1.05, 0.55, -0.8], [0.10, 0.45, 0.0], [[-0.20, 0.0, 0.0], [0.20, 0.0, 0.0]]);
pub const SHRUG: Pose = pose([0.0, -0.05], [0.02, -0.16, -0.45], [0.25, 0.75, -0.4], [0.40, 0.75, 0.0], FLAT);
pub const HANG: Pose = pose([0.0, -0.05], [0.02, -0.28, -0.50], [0.05, 0.12, -1.3], [0.12, 0.10, 0.0], FLAT);
pub const LIFT: Pose = pose([0.0, -0.06], [0.02, 0.04, 0.10], [2.85, 0.35, -1.6], [2.70, 0.50, 0.0], [[-0.20, 0.0, 0.0], [0.20, 0.0, 0.0]]);
/// On the back of something: his feet hang beside it.
pub const RIDE: Pose = pose([0.0, 0.0], [0.0, -0.18, 0.10], [0.75, 0.75, -0.5], [0.85, 0.55, 0.0], [[0.26, 0.36, 0.25], [0.28, 0.36, 0.25]]);
pub const TUCK: Pose = pose([0.0, -0.10], [-0.25, -0.75, -0.55], [0.95, 1.55, -0.4], [1.05, 1.45, 0.0], [[0.18, 0.62, -0.5], [0.26, 0.66, -0.4]]);
pub const LEAP: Pose = pose([0.0, 0.02], [-0.08, -0.16, 0.10], [-0.55, 0.85, -0.3], [2.10, 0.55, 0.0], [[-0.46, 0.34, -1.0], [0.40, 0.34, -0.1]]);
pub const FALLING: Pose = pose([0.0, 0.0], [0.0, 0.10, 0.18], [2.35, 0.45, -0.5], [2.20, 0.65, 0.0], [[-0.26, 0.24, -0.7], [0.24, 0.32, -0.3]]);
pub const LAND: Pose = pose([0.0, -0.36], [-0.12, -0.38, 0.35], [-0.45, 0.65, -0.4], [0.95, 0.65, 0.0], [[-0.26, 0.0, -0.3], [0.24, 0.0, 0.0]]);
pub const GAZE: Pose = pose([0.0, 0.0], [0.02, 0.10, 0.20], [-0.14, 0.20, -0.45], [0.10, 0.20, 0.0], [[-0.17, 0.0, 0.0], [0.17, 0.0, 0.0]]);

/// Two poses that something repeated goes back and forth between: raised, and where it hits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    /// A hammer on an anvil in front of him.
    Forge,
    /// A pickaxe into rock.
    Mine,
    /// An axe into a trunk.
    Chop,
    /// Nails into a wall.
    Build,
    /// Hits the strings.
    Strum,
}

pub fn work(w: Work) -> [Pose; 2] {
    match w {
        Work::Forge => [
            pose([-0.03, -0.07], [0.02, 0.06, -0.20], [2.35, 1.15, -0.1], [0.85, 0.35, 0.0], [[-0.26, 0.0, 0.0], [0.26, 0.0, 0.0]]),
            pose([0.05, -0.15], [-0.10, -0.30, -0.02], [1.05, 0.50, -0.95], [1.05, 0.25, 0.0], [[-0.26, 0.0, 0.0], [0.26, 0.0, 0.0]]),
        ],
        Work::Mine => [
            pose([-0.10, -0.06], [0.06, 0.20, -0.12], [2.65, 0.95, 0.10], [2.2, 0.8, 0.0], [[-0.36, 0.0, 0.0], [0.26, 0.0, 0.0]]).both(1.0),
            pose([0.12, -0.24], [-0.14, -0.40, 0.18], [1.48, 0.18, -0.85], [1.2, 0.4, 0.0], [[-0.40, 0.0, -0.3], [0.36, 0.0, 0.0]]).both(1.0),
        ],
        Work::Chop => [
            pose([-0.10, -0.10], [0.05, 0.14, -0.05], [2.35, 1.05, -0.10], [2.0, 0.8, 0.0], [[-0.36, 0.0, 0.0], [0.28, 0.0, 0.0]]).both(1.0),
            pose([0.10, -0.28], [-0.14, -0.32, 0.12], [1.02, 0.22, -1.05], [0.9, 0.4, 0.0], [[-0.40, 0.0, -0.3], [0.36, 0.0, 0.0]]).both(1.0),
        ],
        Work::Build => [
            pose([0.0, -0.03], [0.02, 0.04, 0.12], [1.95, 1.65, -0.1], [2.05, 0.35, 0.0], [[-0.18, 0.0, 0.0], [0.20, 0.0, 0.0]]),
            pose([0.03, -0.03], [-0.02, -0.06, 0.12], [1.95, 0.55, -0.75], [2.05, 0.35, 0.0], [[-0.18, 0.0, 0.0], [0.20, 0.0, 0.0]]),
        ],
        Work::Strum => [
            pose([0.0, -0.08], [0.06, 0.14, 0.15], [-0.05, 1.45, 0.0], [0.85, 1.25, 0.0], [[-0.38, 0.0, 0.0], [0.38, 0.0, 0.0]]),
            pose([0.0, -0.12], [0.02, -0.05, -0.35], [-0.15, 1.05, 0.0], [0.80, 1.20, 0.0], [[-0.38, 0.0, 0.0], [0.38, 0.0, 0.0]]),
        ],
    }
}

/// Where the ankle is when the foot stands at `x`, `y` and is tilted by `a`: it turns around its toes or its heel.
pub fn ankle(x: f32, y: f32, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    if a < 0.0 {
        vec2(x + 0.17 - 0.17 * c - ANKLE * s, y - 0.17 * s + ANKLE * c)
    } else {
        vec2(x - 0.08 + 0.08 * c - ANKLE * s, y + 0.08 * s + ANKLE * c)
    }
}

/// How somebody walks at some speed.
#[derive(Debug, Clone, Copy)]
pub struct Gait {
    /// Metres per full cycle, that is two steps.
    pub long: f32,
    /// Part of the cycle in which a foot carries.
    pub hold: f32,
    /// Where a foot lands in front of the hip.
    pub front: f32,
    /// 0 walks, 1 runs, more is a sprint.
    pub run: f32,
}

pub fn gait(speed: f32) -> Gait {
    let v = speed.abs();
    let run = smoothstep(2.1, 3.6, v) + 0.5 * smoothstep(4.8, 7.5, v);
    // Steps get longer and faster with the pace.
    let turns = lerp(0.62 + 0.24 * v.min(2.5), 1.38 + 0.085 * v, smoothstep(2.1, 3.6, v));
    let long = (v / turns).max(0.35);
    let hold = lerp(0.60, lerp(0.36, 0.26, smoothstep(3.6, 7.5, v)), smoothstep(2.1, 3.6, v));
    let on = long * hold;
    Gait { long, hold, front: on * lerp(0.50, 0.42, smoothstep(2.1, 4.0, v)), run }
}

fn through(keys: &[[f32; 3]; 5], t: f32) -> [f32; 3] {
    let s = (t * 4.0).clamp(0.0, 3.999);
    let i = s as usize;
    let k = s - i as f32;
    let at = |i: i32, j: usize| keys[i.clamp(0, 4) as usize][j];
    std::array::from_fn(|j| {
        let (a, b, c, d) = (at(i as i32 - 1, j), at(i as i32, j), at(i as i32 + 1, j), at(i as i32 + 2, j));
        0.5 * (2.0 * b + (c - a) * k + (2.0 * a - 5.0 * b + 4.0 * c - d) * k * k + (3.0 * b - a - 3.0 * c + d) * k * k * k)
    })
}

/// A foot at `p` (0 to 1) of its cycle: it stands and moves back with the ground, then it swings forward.
fn foot(p: f32, g: &Gait) -> [f32; 3] {
    let on = g.long * g.hold;
    let run = g.run.min(1.0);
    let back = g.front - on;
    if p < g.hold {
        let t = p / g.hold;
        let heel = lerp(0.34, 0.10, run) * (1.0 - smoothstep(0.0, 0.22, t));
        let toe = lerp(0.72, 1.02, run) * smoothstep(0.58, 1.0, t).powi(2);
        return [g.front - on * t, 0.0, heel - toe];
    }
    let t = (p - g.hold) / (1.0 - g.hold);
    let wild = lerp(0.8, 1.15, (g.run - 0.5).clamp(0.0, 1.0));
    let walk = [[back, 0.0, -0.72], [back + on * 0.20, 0.13, -0.72], [back + on * 0.52, 0.11, -0.22], [g.front - on * 0.16, 0.07, 0.22], [g.front, 0.0, 0.34]];
    let runs = [[back, 0.0, -1.02], [back + 0.02, 0.42 * wild, -1.45], [lerp(back, g.front, 0.45), 0.55 * wild, -1.05], [g.front + 0.10, 0.30 * wild, -0.10], [g.front, 0.0, 0.10]];
    let (a, b) = (through(&walk, t), through(&runs, t));
    std::array::from_fn(|i| lerp(a[i], b[i], run))
}

/// The pose at `phase` (0 to 1) of a cycle. `arms`: how freely they swing.
pub fn steps(phase: f32, speed: f32, slope: f32, arms: [f32; 2]) -> Pose {
    let g = gait(speed);
    let run = g.run.min(1.0);
    let p = phase.rem_euclid(1.0);
    let q = (p + 0.5).rem_euclid(1.0);
    let turn = p * TAU;
    // The body is lowest in the middle of a step when he runs, and highest there when he walks.
    let mid = (2.0 * TAU * (p - g.hold * 0.5)).cos();
    let hip = lerp(-0.035 + 0.022 * mid, -0.075 - 0.050 * mid - 0.03 * (g.run - 1.0).max(0.0), run);
    let lean = lerp(-0.05, -0.17, run) - 0.16 * (g.run - 1.0).max(0.0) - 0.22 * slope * (0.4 + run);
    let swing = |phase: f32, k: f32| {
        let s = (phase * TAU).cos();
        let up = lerp(0.10 - 0.42 * s, 0.05 - 0.95 * s, run) * k + (1.0 - k) * 0.1;
        let bend = lerp(0.28 - 0.12 * s, 1.55 - 0.32 * s, run);
        [up - lean, bend, -0.5]
    };
    Pose {
        hip: [0.02 * run, hip],
        tip: lean * 0.45,
        chest: lean * 0.75 + 0.035 * (2.0 * turn + 0.6).sin() * run,
        head: -lean * 0.85 - 0.03 * (2.0 * turn).sin() * run,
        near: swing(p, arms[0]),
        far: swing(q, arms[1]),
        feet: [foot(p, &g), foot(q, &g)],
        roll: 0.0,
        both: 0.0,
    }
}

/// Up a wall in front of him, `p` from 0 to 1 is one pull with each hand.
pub fn climb(p: f32) -> Pose {
    let a = (p * TAU).sin();
    let pull = |s: f32| {
        // Reaches up quickly, then pulls down slowly.
        let k = 0.5 + 0.5 * s;
        [lerp(1.75, 2.85, k), lerp(1.35, 0.25, k), -0.4]
    };
    let step = |s: f32, x: f32| {
        let k = 0.5 + 0.5 * s;
        [x + 0.05 * k, lerp(0.02, 0.46, k), lerp(-0.45, 0.15, k)]
    };
    Pose { hip: [-0.02, -0.06 + 0.03 * (2.0 * p * TAU).cos()], tip: 0.02, chest: 0.02 + 0.06 * a, head: 0.30, near: pull(a), far: pull(-a), feet: [step(-a, 0.20), step(a, 0.26)], roll: 0.0, both: 0.0 }
}

/// Nobody ever stands completely still.
pub fn breathe(p: &mut Pose, time: f32, tired: f32) {
    let t = time * lerp(1.5, 3.4, tired);
    let b = t.sin() * lerp(0.6, 1.5, tired);
    p.chest += 0.014 * b + 0.012 * noise1(time * 0.31);
    p.hip[1] += 0.006 * (b - 0.8);
    p.hip[0] += 0.012 * noise1(time * 0.23 + 9.0);
    p.head += -0.012 * b + 0.05 * noise1(time * 0.37 + 30.0);
    p.near[0] += 0.02 * b + 0.03 * noise1(time * 0.41 + 5.0);
    p.near[1] += 0.03 * noise1(time * 0.53 + 15.0);
    p.far[0] += 0.02 * b + 0.03 * noise1(time * 0.36 + 77.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_foot_that_carries_goes_exactly_as_fast_as_the_ground() {
        for v in [1.0f32, 1.8, 3.0, 5.0, 7.5] {
            let g = gait(v);
            let turns = v / g.long;
            for i in 0..20 {
                let p = i as f32 / 20.0 * g.hold * 0.98;
                let dt = 0.002;
                let (a, b) = (foot(p, &g), foot(p + turns * dt, &g));
                if p + turns * dt < g.hold {
                    assert!(((a[0] - b[0]) / dt - v).abs() < 0.05 * v, "{v}: {} at {p}", (a[0] - b[0]) / dt);
                }
            }
        }
    }

    #[test]
    fn steps_never_jump() {
        for v in [0.6f32, 1.8, 2.6, 4.0, 7.5] {
            let mut last = steps(0.0, v, 0.1, [1.0; 2]);
            for i in 1..=400 {
                let now = steps(i as f32 / 200.0, v, 0.1, [1.0; 2]);
                for (a, b) in now.feet.iter().flatten().zip(last.feet.iter().flatten()) {
                    assert!((a - b).abs() < 0.10, "{v} at {i}: {a} {b}");
                }
                assert!((now.near[0] - last.near[0]).abs() < 0.06);
                last = now;
            }
        }
    }

    #[test]
    fn a_tilted_foot_still_touches_the_ground() {
        for a in [-1.0f32, -0.4, 0.0, 0.3] {
            let at = ankle(0.0, 0.0, a);
            let low = [(0.17, -ANKLE), (-0.08, -ANKLE)].map(|(x, y): (f32, f32)| at.y + x * a.sin() + y * a.cos());
            assert!(low[0].min(low[1]).abs() < 1e-4, "{a}: {low:?}");
        }
    }
}
