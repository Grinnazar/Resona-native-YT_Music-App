//! People made of cut-out parts, and the vocabulary their choreography is written in.
//!
//! Arms are described by absolute angles (how high is the upper arm, how far is the elbow bent), so a
//! gesture means the same on every figure, whatever pose it was painted in.

use std::f32::consts::{PI, TAU};

use super::moves::Footwork;
use super::rig::{Affine, Pose, Skeleton, Strand, StrandFeel, V2, v2};

/// `raise`: 0 hangs down, π/2 points sideways, π straight up. `bend`: how far the forearm folds
/// further up from there (negative folds it across the body). `wrist` adds to that.
#[derive(Debug, Clone, Copy, Default)]
pub struct Arm {
    pub raise: f32,
    pub bend: f32,
    pub wrist: f32,
}

pub const fn arm(raise: f32, bend: f32) -> Arm {
    Arm { raise, bend, wrist: 0.0 }
}

/// A full-body pose that can be blended. Shifts are fractions of the figure's height, angles are
/// radians; `lean`, `chest` and `head` are positive towards where the figure looks.
#[derive(Debug, Clone, Copy, Default)]
pub struct Act {
    pub hop: f32,
    pub sway: f32,
    pub crouch: f32,
    pub lean: f32,
    pub chest: f32,
    pub head: f32,
    pub jaw: f32,
    /// Left and right on the screen.
    pub arms: [Arm; 2],
    pub feet: [V2; 2],
}

impl Act {
    pub fn add_scaled(&mut self, o: &Act, w: f32) {
        self.hop += o.hop * w;
        self.sway += o.sway * w;
        self.crouch += o.crouch * w;
        self.lean += o.lean * w;
        self.chest += o.chest * w;
        self.head += o.head * w;
        self.jaw += o.jaw * w;
        for i in 0..2 {
            self.arms[i].raise += o.arms[i].raise * w;
            self.arms[i].bend += o.arms[i].bend * w;
            self.arms[i].wrist += o.arms[i].wrist * w;
            self.feet[i] = self.feet[i] + o.feet[i] * w;
        }
    }

    pub fn mix(a: &Act, b: &Act, t: f32) -> Act {
        let mut out = Act::default();
        out.add_scaled(a, 1.0 - t);
        out.add_scaled(b, t);
        out
    }
}

/// -1..1 once per beat.
pub fn wave(b: f32) -> f32 {
    (TAU * b).sin()
}

#[derive(Debug, Clone, Copy)]
pub struct ArmBones {
    pub upper: usize,
    pub fore: usize,
    /// -1 for the arm on the left of the screen, +1 on the right.
    side: f32,
    /// The angles the arm was painted with.
    raise: f32,
    bend: f32,
}

#[derive(Debug, Clone, Copy)]
struct Leg {
    thigh: usize,
    shin: usize,
    foot: usize,
}

/// A swinging bit of costume: a damped pendulum pushed around by the bone it hangs from.
#[derive(Debug, Clone)]
pub struct Dangle {
    bone: usize,
    angle: f32,
    speed: f32,
    limit: f32,
    last: Option<(V2, V2)>,
}

impl Dangle {
    pub fn find(sk: &Skeleton, name: &str, limit: f32) -> Option<Dangle> {
        sk.bone(name).map(|bone| Dangle { bone, angle: 0.0, speed: 0.0, limit, last: None })
    }

    pub fn step(&mut self, sk: &Skeleton, pose: &mut Pose, dt: f32) {
        let Some(parent) = sk.joints[self.bone].parent else { return };
        let holder = pose.at(sk, parent);
        let at = holder.apply(sk.joint(self.bone));
        let (old, old_vel) = self.last.unwrap_or((at, v2(0.0, 0.0)));
        let vel = (at - old) * (1.0 / dt.max(1e-3));
        let push = (vel - old_vel) * (1.0 / dt.max(1e-3));
        self.last = Some((at, vel));
        // The angle is measured against gravity, so a tilting body leaves the cloth hanging.
        let pull = -120.0 * (self.angle + 0.6 * holder.rotation()) + (push.x * 0.010).clamp(-30.0, 30.0) - 9.0 * self.speed;
        self.speed += pull * dt;
        self.angle = (self.angle + self.speed * dt).clamp(-self.limit, self.limit);
        pose.turn(sk, self.bone, self.angle);
    }
}

pub struct Puppet {
    pub sk: Skeleton,
    pub pose: Pose,
    pub root: usize,
    pub chest: usize,
    pub head: usize,
    spine: Option<usize>,
    neck: Option<usize>,
    jaw: Option<usize>,
    pub arms: [ArmBones; 2],
    legs: Vec<Leg>,
    pub hair: Vec<Strand>,
    pub dangles: Vec<Dangle>,
    pub feet: Footwork,
    pub height: f32,
    pub ground: V2,
    /// How much of a forward bow happens towards the viewer instead of sideways, `0.0..=1.0`.
    pub frontal: f32,
}

impl Puppet {
    /// All figures are painted looking to the left.
    const FWD: f32 = -1.0;

    pub fn new(sk: Skeleton, frontal: f32) -> Option<Puppet> {
        let arm = |s: &str, side: f32| {
            let (upper, fore) = (sk.bone(&format!("ua{s}"))?, sk.bone(&format!("fa{s}"))?);
            let angle = |b: usize| {
                let d = sk.joints[b].tip - sk.joints[b].pos;
                (d.x * side).atan2(d.y)
            };
            let raise = angle(upper);
            Some(ArmBones { upper, fore, side, raise, bend: angle(fore) - raise })
        };
        let arms = [arm("L", -1.0)?, arm("R", 1.0)?];
        let legs: Vec<Leg> = ["L", "R"]
            .iter()
            .filter_map(|s| Some(Leg { thigh: sk.bone(&format!("th{s}"))?, shin: sk.bone(&format!("sh{s}"))?, foot: sk.bone(&format!("ft{s}"))? }))
            .collect();
        let (root, chest, head) = (sk.bone("root")?, sk.bone("chest")?, sk.bone("head")?);
        let ground = match legs[..] {
            [a, b] => (sk.joints[a.foot].tip + sk.joints[b.foot].tip) * 0.5,
            _ => sk.joint(sk.bone("world")?),
        };
        Some(Puppet {
            root, chest, head, arms, legs, ground, frontal,
            spine: sk.bone("spine"),
            neck: sk.bone("neck"),
            jaw: sk.bone("jaw"),
            hair: ["hA", "hB", "hC", "hF"].iter().filter_map(|p| Strand::find(&sk, p)).collect(),
            dangles: Vec::new(),
            feet: Footwork::default(),
            height: ground.y - sk.joints[head].tip.y,
            pose: Pose::default(),
            sk,
        })
    }

    pub fn arm_length(&self, i: usize) -> f32 {
        let a = &self.arms[i];
        let len = |b: usize| (self.sk.joints[b].tip - self.sk.joints[b].pos).len();
        len(a.upper) + len(a.fore)
    }

    /// Poses body, head, arms and legs. `travel` shifts the whole figure, `planted` are the ground
    /// offsets of the feet.
    pub fn apply(&mut self, m: &Act, travel: V2, planted: [V2; 2]) {
        let (sk, pose, h) = (&self.sk, &mut self.pose, self.height);
        let still = v2(0.0, 0.0);
        let one = v2(1.0, 1.0);
        let air = v2(0.0, -m.hop * h);
        pose.begin(sk);
        // Towards the viewer means shorter and lower, not tilted.
        let (side, front) = (1.0 - 0.65 * self.frontal, self.frontal * m.lean.max(0.0));
        let lean = Self::FWD * m.lean * side;
        pose.turn_with(sk, self.root, lean * 0.40, travel + air + v2(m.sway * h, m.crouch * h), one);
        let chest = lean * 0.60 + Self::FWD * m.chest * side;
        let squash = v2(1.0, 1.0 - 0.26 * front.min(1.0));
        if let Some(s) = self.spine {
            pose.turn(sk, s, chest * 0.5);
            pose.turn_with(sk, self.chest, chest * 0.5, still, squash);
        } else {
            pose.turn_with(sk, self.chest, chest, still, squash);
        }
        let nod = Self::FWD * m.head * (1.0 - 0.45 * self.frontal);
        if let Some(n) = self.neck {
            pose.turn(sk, n, nod * 0.35);
        }
        let dip = self.frontal * m.head;
        pose.turn_with(sk, self.head, nod * 0.65, v2(0.0, 0.030 * h * dip.max(-0.4)), v2(1.0, 1.0 - 0.16 * dip.clamp(-0.3, 1.0)));
        if let Some(j) = self.jaw {
            pose.turn_with(sk, j, -Self::FWD * m.jaw * 0.10, v2(0.0, m.jaw * 0.014 * h), one);
        }
        for (a, want) in self.arms.iter().zip(&m.arms) {
            pose.turn(sk, a.upper, -a.side * (want.raise - a.raise));
            pose.turn(sk, a.fore, -a.side * (want.bend - a.bend));
        }
        for (i, l) in self.legs.iter().enumerate() {
            let ankle = sk.joint(l.foot);
            let lift = m.feet[i] * h;
            let target = ankle + planted[i] + air + lift;
            pose.reach(sk, l.thigh, l.shin, ankle, target);
            let off = ((-lift.y - planted[i].y) / h * 2.4).clamp(0.0, 0.5) + 0.35 * (m.hop * 6.0).clamp(0.0, 1.0);
            let toe = (sk.joints[l.foot].tip.x - ankle.x).signum();
            pose.set(l.foot, Affine::pivot(ankle, target, toe * off, one));
        }
    }

    /// Rests hand `i` just above the knee on its side, as far as `weight` says.
    pub fn lean_on_knee(&mut self, i: usize, weight: f32) {
        let (a, Some(leg)) = (self.arms[i], self.legs.get(i)) else { return };
        if weight < 0.01 {
            return;
        }
        let (sk, pose) = (&self.sk, &mut self.pose);
        let wrist = sk.joints[a.fore].tip;
        let (hip, knee) = (sk.joint(leg.thigh), sk.joint(leg.shin));
        let thigh = pose.point(sk, leg.thigh, hip.lerp(knee, 0.72)) + v2(-a.side * 6.0, -16.0);
        let free = pose.point(sk, a.fore, wrist);
        pose.reach(sk, a.upper, a.fore, wrist, free.lerp(thigh, weight));
    }

    /// Turns a hand variant into the visible one; the others shrink to nothing.
    pub fn show(&mut self, bones: &[Option<usize>], visible: usize, side: usize, wrist: f32) {
        for (i, b) in bones.iter().enumerate() {
            let Some(b) = *b else { continue };
            let k = if i == visible { 1.0 } else { 0.001 };
            self.pose.turn_with(&self.sk, b, -self.arms[side].side * wrist, v2(0.0, 0.0), v2(k, k));
        }
    }

    pub fn swing_hair(&mut self, dt: f32, feel: StrandFeel) {
        for s in &mut self.hair {
            s.step(&self.sk, &mut self.pose, dt, feel);
        }
        self.swing_dangles(dt);
    }

    pub fn swing_dangles(&mut self, dt: f32) {
        for d in &mut self.dangles {
            d.step(&self.sk, &mut self.pose, dt);
        }
    }

    /// Offsets that put both feet into a running cycle while the figure moves by itself.
    /// `phase` counts strides, `stride` is their length as a fraction of the height.
    pub fn run_cycle(&self, phase: f32, stride: f32) -> [V2; 2] {
        let mut out = [v2(0.0, 0.0); 2];
        for (i, l) in self.legs.iter().enumerate() {
            let p = (phase + 0.5 * i as f32).rem_euclid(1.0);
            // Under the hips instead of the wide painted stance.
            let narrow = (self.ground.x - self.sk.joint(l.foot).x) * 0.72 / self.height;
            let (x, y) = if p < 0.45 {
                (0.5 - p / 0.45, 0.0)
            } else {
                let q = (p - 0.45) / 0.55;
                (-0.5 + q, -0.20 * (PI * q).sin())
            };
            // Forward is to the left.
            out[i] = v2(narrow - x * stride, y);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fan() -> Puppet {
        Puppet::new(super::super::assets::skeletons().unwrap()["viking"].clone(), 0.5).unwrap()
    }

    #[test]
    fn arm_angles_mean_what_they_say() {
        let mut p = fan();
        for (raise, bend, want) in [(0.0, 0.0, v2(0.0, 1.0)), (PI / 2.0, 0.0, v2(1.0, 0.0)), (PI, 0.0, v2(0.0, -1.0)), (PI / 2.0, PI / 2.0, v2(0.0, -1.0))] {
            p.apply(&Act { arms: [arm(raise, bend); 2], ..Default::default() }, v2(0.0, 0.0), Default::default());
            for a in p.arms {
                let (j, tip) = (p.sk.joint(a.fore), p.sk.joints[a.fore].tip);
                let d = p.pose.point(&p.sk, a.fore, tip) - p.pose.point(&p.sk, a.fore, j);
                let d = d * (1.0 / d.len());
                assert!((d - v2(want.x * a.side, want.y)).len() < 0.02, "raise {raise} bend {bend}: {d:?}");
            }
        }
    }

    #[test]
    fn runners_do_not_slide() {
        let p = fan();
        // While a foot is on the ground it moves back exactly as fast as the body moves forward.
        let (stride, dp) = (0.5, 0.01);
        let (a, b) = (p.run_cycle(0.10, stride), p.run_cycle(0.10 + dp, stride));
        assert_eq!((a[0].y, b[0].y), (0.0, 0.0));
        assert!(((b[0].x - a[0].x) - stride * dp / 0.45).abs() < 1e-5);
        assert!(p.run_cycle(0.7, stride)[0].y < -0.1);
    }
}
