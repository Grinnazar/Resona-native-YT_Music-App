//! Body language of the guitarist: a pose vocabulary that can be blended, and the footwork that
//! keeps soles planted on the rock.

use super::director::smoothstep;
use super::rig::{Affine, Pose, Skeleton, V2, v2};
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

/// Bone handles of a humanoid rig plus its footwork.
#[derive(Debug, Clone)]
pub struct Humanoid {
    pub root: usize,
    pub chest: usize,
    neck: Option<usize>,
    pub head: usize,
    jaw: Option<usize>,
    pub arms: [Option<Arm>; 2],
    legs: [Option<Leg>; 2],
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
