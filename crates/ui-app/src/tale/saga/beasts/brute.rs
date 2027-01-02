//! What golems, yetis and trolls have in common: two legs that carry a lot, two long arms, and weight.
//!
//! A [`Pose`] says how a giant wants to hold itself. Every part runs after it on a spring of its own, so
//! one pose flows into the next. A blow is hurled instead: the hips go first, the hands come last.
//! Its feet stand on the road at places of their own until they are lifted.
//!
//! What hangs down ([`Fringe`]), crumbles ([`Crumbs`]) and breaks ([`Slabs`]) is here as well.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::Deed;
use crate::progress_bar::scene::rng::{Rgb, Rng, Spring, ease, lerp, mix_rgb, noise1, smoothstep};
use crate::tale::saga::air::{Hue, Hues, screen};
use crate::tale::saga::film::{Film, Place, Quat, Shape, Tone, V3, v3};
use crate::tale::saga::land::Land;
use crate::tale::saga::paper::{Desk, Line, Model, Paint, Stuff, inset, poly};
use crate::tale::saga::props::ink;
use crate::tale::saga::puppet::{Body, Cut, Scene, Tail, reach, stand};

// The joints of a giant. An arm goes on with forearm and hand, a leg with shin and foot.
pub const HIPS: usize = 0;
pub const BELLY: usize = 1;
pub const CHEST: usize = 2;
pub const HEAD: usize = 3;
pub const JAW: usize = 4;
pub const ARM: [usize; 2] = [5, 8];
pub const LEG: [usize; 2] = [11, 14];
/// The first joint that a giant can add for itself.
pub const MORE: usize = 17;

/// Seconds from the order to strike until it lands.
pub const HIT: f32 = 0.13;

/// How far apart two hands are on the same handle.
const HANDS: f32 = 0.20;

/// Lengths of its bones for size 1, and where they hang.
#[derive(Debug, Clone, Copy)]
pub struct Bones {
    /// Height of the hips when it stands, and from there to the joint of the chest.
    pub hip: f32,
    pub belly: f32,
    /// Seen from the joint of the chest.
    pub shoulder: Vec2,
    pub neck: Vec2,
    /// Seen from the neck.
    pub jaw: Vec2,
    pub arm: [f32; 2],
    pub leg: [f32; 2],
    /// Height of the ankle, and from there forward to the ball of the foot.
    pub sole: f32,
    pub ball: f32,
    /// How far apart the feet are.
    pub apart: f32,
}

/// Where a hand is, seen from its shoulder.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arm {
    /// 0 hangs down, 1.6 points ahead, 3.1 points up.
    pub way: f32,
    /// How far it is stretched, up to 1.
    pub long: f32,
    /// How far the hand is bent, seen from the forearm.
    pub hand: f32,
}

pub const fn arm(way: f32, long: f32, hand: f32) -> Arm {
    Arm { way, long, hand }
}

/// How a giant holds itself, in metres and radians for size 1. Forward is positive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// How far the hips are from where they are when it stands upright.
    pub hip: Vec2,
    /// How far the belly leans, and the chest on top of it.
    pub belly: f32,
    pub chest: f32,
    /// 0 looks ahead, no matter how the chest leans; positive looks down.
    pub head: f32,
    /// How wide the mouth is open.
    pub jaw: f32,
    /// The near arm and the far one.
    pub arms: [Arm; 2],
}

const PARTS: usize = 12;
/// How late every part of a blow gets fast: hips first, hands last.
const LATE: [f32; PARTS] = [1.4, 1.6, 1.7, 2.1, 2.4, 1.3, 2.5, 1.7, 2.8, 2.7, 1.7, 2.8];

impl Pose {
    fn list(&self) -> [f32; PARTS] {
        let [n, f] = self.arms;
        [self.hip.x, self.hip.y, self.belly, self.chest, self.head, self.jaw, n.way, n.long, n.hand, f.way, f.long, f.hand]
    }

    /// Something between this pose and another one.
    pub fn mix(&self, o: &Pose, k: f32) -> Pose {
        let (a, b) = (self.list(), o.list());
        let m: [f32; PARTS] = std::array::from_fn(|i| lerp(a[i], b[i], k));
        Pose { hip: vec2(m[0], m[1]), belly: m[2], chest: m[3], head: m[4], jaw: m[5], arms: [arm(m[6], m[7], m[8]), arm(m[9], m[10], m[11])] }
    }
}

/// How it gets to a pose.
#[derive(Debug, Clone, Copy)]
pub enum Urge {
    /// On springs: how fast trunk and arms are, and how little they swing on.
    Flow(f32, f32, f32),
    /// Everything arrives in the moment the blow lands, faster and faster.
    Hurl,
}

/// A foot on the road or in the air.
#[derive(Debug, Clone, Copy)]
pub struct Foot {
    pub x: f32,
    from: f32,
    /// Share of its step that is done; 1 stands.
    pub air: f32,
    stood: f32,
    heel: f32,
}

/// Two feet that take turns. A foot stays where it is until the body has left it behind.
#[derive(Debug, Clone, Copy)]
pub struct Gait {
    pub feet: [Foot; 2],
    /// How far in front of the body each of them stands.
    pub home: [f32; 2],
    /// Which foot came down in this step.
    pub hit: [bool; 2],
}

impl Gait {
    pub fn new(home: [f32; 2]) -> Self {
        Self { feet: home.map(|x| Foot { x, from: x, air: 1.0, stood: 1.0, heel: 0.0 }), home, hit: [false; 2] }
    }

    fn place(&mut self, x: f32, side: f32, size: f32) {
        for (f, home) in self.feet.iter_mut().zip(self.home) {
            *f = Foot { x: x + home * side * size, from: x, air: 1.0, stood: 1.0, heel: 0.0 };
        }
    }

    /// `x` and `v`: where the body is and how fast it goes.
    pub fn step(&mut self, dt: f32, x: f32, v: f32, side: f32, size: f32) {
        let fast = (v.abs() / 6.0).min(1.0);
        // Seconds in the air and on the ground: a walk has both feet down for a moment, a run none.
        let air = lerp(0.46, 0.29, fast) * size.max(0.2).sqrt();
        let duty = lerp(0.64, 0.42, ((v.abs() - 1.0) / 5.0).clamp(0.0, 1.0));
        let stands = air * duty / (1.0 - duty);
        let half = (v.abs() * stands * 0.5).max(0.24 * size) * v.signum() * smoothstep(0.05, 0.4, v.abs());
        let pause = (stands - air) * 0.5;
        self.hit = [false; 2];
        for i in 0..2 {
            let home = x + self.home[i] * side * size;
            let other = self.feet[1 - i];
            let f = &mut self.feet[i];
            if f.air < 1.0 {
                f.air = (f.air + dt / air).min(1.0);
                let goal = home + v * air * (1.0 - f.air) + half;
                f.x = lerp(f.from, goal, smoothstep(0.0, 1.0, f.air));
                if f.air >= 1.0 {
                    f.stood = 0.0;
                    self.hit[i] = true;
                }
            } else {
                f.stood += dt;
                let late = home - f.x;
                let due = if v.abs() > 0.3 { late * v.signum() > half.abs() } else { late.abs() > 0.20 * size };
                let since = if other.air < 1.0 { (other.air - 1.0) * air } else { other.stood };
                if due && since >= pause {
                    f.air = 0.0;
                    f.from = f.x;
                }
            }
        }
    }

    /// How far the far foot is ahead of the near one, for arms that swing against the legs.
    fn stride(&self, side: f32, size: f32) -> f32 {
        ((self.feet[1].x - self.feet[0].x) * side / size - (self.home[1] - self.home[0])).clamp(-1.6, 1.6)
    }
}

/// Everything but the looks of a two-legged giant.
pub struct Brute {
    pub body: Body,
    pub bones: Bones,
    pub at: Vec2,
    pub z: f32,
    pub size: f32,
    pub side: Spring,
    goal: f32,
    pub deed: Deed,
    /// Seconds since it was told so.
    pub since: f32,
    pub time: f32,
    pub seed: f32,
    pub speed: f32,
    /// It cannot walk now, whatever it was told.
    pub busy: bool,
    limbs: [Spring; PARTS],
    pub gait: Gait,
    /// The whole body gives way when something heavy comes down.
    pub sag: Spring,
    /// Tips the whole giant over around its heels, like a tree.
    pub tip: f32,
    pub lift: f32,
    /// Which way the thing in its far hand points, if it has a joint for one.
    pub tool: f32,
    /// How firmly the near hand holds that thing as well, from 0 to 1.
    pub helps: f32,
    /// Where a hand is held, in the world.
    pub holds: [Option<Vec2>; 2],
    shoulders: [Vec2; 2],
    /// How far every joint is turned, and how far that is from upright.
    pub turns: Vec<f32>,
    pub angles: Vec<f32>,
    pub places: Vec<Place>,
    pub landed: bool,
    breath: f32,
    fresh: bool,
}

fn spin(p: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    vec2(p.x * c - p.y * s, p.x * s + p.y * c)
}

/// Moves on towards `goal` so that it arrives when the blow lands, `late` says how late it gets fast.
pub fn hurl(l: &mut Spring, goal: f32, since: f32, dt: f32, late: f32) {
    // What is left of the way before and after this step.
    let left = |t: f32| 1.0 - (t / HIT).clamp(0.0, 1.0).powf(late);
    let x = goal + (l.x - goal) * (left(since) / left(since - dt).max(1e-3)).min(1.0);
    *l = Spring { x, v: ((x - l.x) / dt.max(1e-4)).clamp(-30.0, 30.0) };
}

/// The smaller of two numbers, without a corner where they meet.
fn less(a: f32, b: f32, soft: f32) -> f32 {
    0.5 * (a + b - ((a - b) * (a - b) + soft * soft).sqrt())
}

impl Brute {
    pub fn new(bones: Bones, size: f32, pose: &Pose, rng: &mut Rng) -> Self {
        let mut body = Body::default();
        let b = &bones;
        body.joint(None, 0.0, 0.0);
        body.joint(Some(HIPS), 0.0, 0.0);
        body.joint(Some(BELLY), 0.0, b.belly);
        body.joint(Some(CHEST), b.neck.x, b.neck.y);
        body.joint(Some(HEAD), b.jaw.x, b.jaw.y);
        for a in ARM {
            body.joint(Some(CHEST), b.shoulder.x, b.shoulder.y);
            body.joint(Some(a), 0.0, -b.arm[0]);
            body.joint(Some(a + 1), 0.0, -b.arm[1]);
        }
        for l in LEG {
            body.joint(Some(HIPS), 0.0, 0.0);
            body.joint(Some(l), 0.0, -b.leg[0]);
            body.joint(Some(l + 1), 0.0, -b.leg[1]);
        }
        let limbs = pose.list().map(|x| Spring { x, v: 0.0 });
        let mut gait = Gait::new([b.apart, -b.apart]);
        gait.place(0.0, 1.0, size);
        Self {
            body,
            bones,
            at: Vec2::ZERO,
            z: 0.0,
            size,
            side: Spring { x: 1.0, v: 0.0 },
            goal: 1.0,
            deed: Deed::Stand,
            since: 0.0,
            time: 0.0,
            seed: rng.range(0.0, 99.0),
            speed: 0.0,
            busy: false,
            limbs,
            gait,
            sag: Spring::default(),
            tip: 0.0,
            lift: 0.0,
            tool: 0.0,
            helps: 0.0,
            holds: [None; 2],
            shoulders: [vec2(0.0, b.hip + b.belly + b.shoulder.y); 2],
            turns: vec![0.0; MORE],
            angles: vec![0.0; MORE],
            places: Vec::new(),
            landed: false,
            breath: rng.range(0.0, TAU),
            fresh: true,
        }
    }

    pub fn put(&mut self, at: Vec2) {
        self.at = at;
        self.speed = 0.0;
        self.holds = [None; 2];
        self.gait.place(at.x, self.goal, self.size);
    }

    pub fn face(&mut self, side: f32) {
        self.goal = if side < 0.0 { -1.0 } else { 1.0 };
        if self.fresh {
            self.side = Spring { x: self.goal, v: 0.0 };
            self.gait.place(self.at.x, self.goal, self.size);
        }
    }

    /// Whether nobody has seen it move yet: then it may begin in any pose.
    pub fn fresh(&self) -> bool {
        self.fresh
    }

    pub fn tell(&mut self, deed: Deed) {
        let again = std::mem::discriminant(&deed) == std::mem::discriminant(&self.deed) && !matches!(deed, Deed::Blow | Deed::Hurt | Deed::Roar);
        self.deed = deed;
        if !again {
            self.since = 0.0;
        }
    }

    /// The clock goes on. `ends`: how long a blow, a flinch and a roar take before it stands again.
    pub fn tick(&mut self, dt: f32, ends: [f32; 3]) {
        let before = self.since;
        self.since += dt;
        self.time += dt;
        self.landed = self.deed == Deed::Blow && before < HIT && self.since >= HIT;
        let end = match self.deed {
            Deed::Blow => ends[0],
            Deed::Hurt => ends[1],
            Deed::Roar => ends[2],
            _ => f32::MAX,
        };
        if self.since > end {
            self.deed = Deed::Stand;
            self.since = 0.0;
        }
        self.breath += dt * TAU * (0.27 + 0.07 * noise1(self.time * 0.4 + self.seed) + 0.05 * self.speed.abs().min(6.0));
    }

    /// Breathing, small moves that never come twice, and arms that swing against the legs.
    pub fn alive(&self, mut p: Pose) -> Pose {
        let n = |pace: f32, salt: f32| noise1(self.time * pace + self.seed + salt);
        let air = self.breath.sin();
        let still = 1.0 - smoothstep(0.2, 1.5, self.speed.abs());
        p.hip += vec2(0.07 * n(0.23, 10.0) * still, -0.018 * air - 0.03 * (n(0.31, 20.0) + 1.0) * still);
        p.belly += 0.03 * n(0.27, 30.0);
        p.chest += -0.045 * air + 0.03 * n(0.35, 40.0);
        p.head += 0.13 * n(0.47, 50.0) * still + 0.05 * air;
        let go = self.speed * self.goal;
        let stride = self.gait.stride(self.side.x, self.size) * (1.0 - still);
        p.belly += (0.035 * go).clamp(-0.12, 0.20);
        p.chest += (0.020 * go).clamp(-0.05, 0.12);
        for (i, a) in p.arms.iter_mut().enumerate() {
            let s = if i == NEAR { 1.0 } else { -1.0 };
            a.way += 0.46 * stride * s + 0.05 * n(0.39, 60.0 + 9.0 * i as f32);
            a.long = (a.long - 0.02 * go.abs() - 0.10 * (stride * s).max(0.0)).max(0.4);
            a.hand += 0.10 * n(0.52, 80.0 + 9.0 * i as f32) - 0.15 * stride * s;
        }
        p
    }

    /// The way and the stretch an arm needs to get its hand to a place in the world.
    pub fn toward(&self, i: usize, p: Vec2, hand: f32) -> Arm {
        let d = self.here(p) - self.shoulders[i];
        arm(d.x.atan2(-d.y), (d.length() / (self.bones.arm[0] + self.bones.arm[1])).min(1.0), hand)
    }

    /// A place in the world, as the giant sees it: metres ahead of its feet and above the road, for size 1.
    pub fn here(&self, p: Vec2) -> Vec2 {
        let c = self.side.x.clamp(-1.0, 1.0);
        vec2((p.x - self.at.x) * c, p.y - self.at.y) / self.size
    }

    /// The other way round.
    pub fn there(&self, p: Vec2) -> Vec2 {
        let c = self.side.x.clamp(-1.0, 1.0);
        self.at + vec2(p.x * c, p.y) * self.size
    }

    /// A point of a joint in the world.
    pub fn point(&self, joint: usize, x: f32, y: f32) -> Vec2 {
        self.places.get(joint).map_or(self.at, |p| {
            let q = p.point(v3(x, y, 0.0));
            vec2(q.x, q.y)
        })
    }

    pub fn way(&self) -> f32 {
        self.goal
    }

    /// Everything moves on towards `want`. With `pinned` the feet stay where they are.
    pub fn step(&mut self, s: &Scene<'_>, want: &Pose, urge: Urge) {
        let dt = s.dt;
        self.walk(dt);
        self.at.y = s.land.y(self.at.x);
        self.side.step(self.goal, 1.7, 0.85, dt);
        let goals = want.list();
        for (i, (l, goal)) in self.limbs.iter_mut().zip(goals).enumerate() {
            match urge {
                Urge::Flow(trunk, arms, calm) => {
                    let hz = if i < 4 { trunk } else if i < 6 { trunk * 1.5 } else { arms };
                    l.step(goal, hz, calm, dt);
                }
                Urge::Hurl => hurl(l, goal, self.since, dt, LATE[i]),
            }
        }
        for h in self.gait.hit {
            if h {
                self.sag.v -= 0.55 + 0.14 * self.speed.abs();
                self.limbs[3].v += 0.5;
                self.limbs[4].v += 0.7;
            }
        }
        self.sag.step(0.0, 2.1, 0.42, dt);
        self.solve(s.land, dt);
        self.fresh = false;
    }

    /// Slow to get going, and it needs a while to stop.
    fn walk(&mut self, dt: f32) {
        let want = match self.deed {
            Deed::Go { to, pace } | Deed::Fly { to: Vec2 { x: to, .. }, pace } if !self.busy => {
                let d = to - self.at.x;
                d.signum() * pace.min((5.0 * d.abs()).sqrt()) * smoothstep(0.0, 0.12, d.abs())
            }
            _ => 0.0,
        };
        let slow = if want.abs() > self.speed.abs() { 0.42 } else { 0.16 };
        ease(&mut self.speed, want, slow, dt);
        self.at.x += self.speed * dt;
        self.gait.step(dt, self.at.x, self.speed, self.side.x, self.size);
    }

    fn solve(&mut self, land: &Land, dt: f32) {
        let b = self.bones;
        let l: [f32; PARTS] = self.limbs.map(|s| s.x);
        let (belly, chest, head) = (-l[2], -l[2] - l[3], -l[4]);
        let hips = 0.35 * belly;
        let stride = self.gait.stride(self.side.x, self.size);
        let c = self.side.x.clamp(-1.0, 1.0);
        let slope = land.tilt(self.at.x).atan() * c;
        let mut hip = vec2(l[0], b.hip + l[1] + self.sag.x);
        // The legs: where the ankles are, and how high the hips can be above them.
        let legs = [vec2(-0.05 * stride, 0.0), vec2(0.05 * stride, 0.0)];
        let long = b.leg[0] + b.leg[1];
        let mut ankles = [(Vec2::ZERO, 0.0); 2];
        for (i, out) in ankles.iter_mut().enumerate() {
            let foot = self.gait.feet[i];
            let ground = self.here(vec2(foot.x, land.y(foot.x)));
            let late = (hip.x + legs[i].x - ground.x) / long;
            let up = foot.air.clamp(0.0, 1.0);
            let heel = if up < 1.0 { lerp(1.0, -0.32, smoothstep(0.0, 0.75, up)) } else { 0.75 * smoothstep(0.24, 0.72, late) };
            let f = &mut self.gait.feet[i];
            ease(&mut f.heel, heel, if up < 1.0 { 0.06 } else { 0.035 }, dt);
            // It rolls over its ball, and comes down hard.
            let turn = slope - f.heel.max(0.0);
            let lift = (0.17 + 0.05 * self.speed.abs().min(6.0)) * 6.75 * up * up * (1.0 - up);
            let ball = ground + spin(vec2(b.ball, 0.0), slope);
            let ankle = ball + spin(vec2(-b.ball, b.sole), turn) + vec2(0.0, lift);
            *out = (ankle, slope - f.heel);
            let free = (PI * up).sin().max(0.0) * 0.7;
            let dx = ankle.x - hip.x - legs[i].x;
            let top = ankle.y + ((long * 0.985).powi(2) - dx * dx).max(0.05).sqrt() + free;
            hip.y = less(hip.y, top, 0.07);
        }
        let chest_at = hip + spin(vec2(0.0, b.belly), belly);
        let air = 0.025 * self.breath.sin();
        let mut set = |joint: usize, up: f32, angle: f32| {
            self.turns[joint] = angle - up;
            self.angles[joint] = angle;
        };
        set(HIPS, 0.0, hips);
        set(BELLY, hips, belly);
        set(CHEST, belly, chest);
        set(HEAD, chest, head);
        set(JAW, head, head - l[5]);
        for i in 0..2 {
            let from = hip + spin(legs[i], hips);
            let [thigh, shin] = reach(from, ankles[i].0, b.leg[0], b.leg[1], -1.0);
            set(LEG[i], hips, thigh);
            set(LEG[i] + 1, thigh, thigh + shin);
            set(LEG[i] + 2, thigh + shin, ankles[i].1);
            self.body.joints[LEG[i]].at = legs[i];
        }
        // The far arm first: the near hand may have to follow what it holds.
        let mut grip = None;
        for i in [FAR, NEAR] {
            let twist = if i == NEAR { 0.09 } else { -0.09 } * stride;
            let on = b.shoulder + vec2(twist, air);
            self.body.joints[ARM[i]].at = on;
            let from = chest_at + spin(on, chest);
            self.shoulders[i] = from;
            let k = 6 + 3 * i;
            let long = b.arm[0] + b.arm[1];
            let to = match self.holds[i] {
                // The hand is held: its springs go on from there as soon as it is free again.
                Some(p) => {
                    let p = self.here(p);
                    let d = p - from;
                    let way = d.x.atan2(-d.y);
                    let way = way + TAU * ((self.limbs[k].x - way) / TAU).round();
                    self.limbs[k] = Spring { x: way, v: 0.0 };
                    self.limbs[k + 1] = Spring { x: (d.length() / long).min(1.0), v: 0.0 };
                    p
                }
                None => from + vec2(l[k].sin(), -l[k].cos()) * (l[k + 1].clamp(0.05, 1.0) * long),
            };
            let to = grip.map_or(to, |g: Vec2| to + (g - to) * self.helps);
            let [upper, fore] = reach(from, to, b.arm[0], b.arm[1], 1.0);
            self.turns[ARM[i]] = upper - chest;
            self.angles[ARM[i]] = upper;
            self.turns[ARM[i] + 1] = fore;
            self.angles[ARM[i] + 1] = upper + fore;
            self.turns[ARM[i] + 2] = l[k + 2];
            self.angles[ARM[i] + 2] = upper + fore + l[k + 2];
            if let Some(tool) = self.body.joints.get(MORE).filter(|_| i == FAR) {
                let wrist = from + spin(vec2(0.0, -b.arm[0]), upper) + spin(vec2(0.0, -b.arm[1]), upper + fore);
                grip = Some(wrist + spin(tool.at, self.angles[ARM[FAR] + 2]) + spin(vec2(0.0, HANDS), self.tool));
            }
        }
        if let Some(t) = self.turns.get_mut(MORE) {
            *t = self.tool - self.angles[ARM[FAR] + 2];
        }
        let root = stand(v3(self.at.x, self.at.y + self.lift * self.size, self.z), self.side.x, self.size, self.tip) * Place::new(v3(hip.x, hip.y, 0.0), Quat::default(), 1.0);
        self.places = self.body.places(&root, &self.turns);
    }
}

pub const NEAR: usize = 0;
pub const FAR: usize = 1;

// ============================================================================
// What hangs down
// ============================================================================

struct Strip {
    joint: usize,
    at: Vec2,
    way: Vec2,
    light: f32,
    tail: Tail,
}

/// Strips that hang from the joints and come along late: fur, hide, chains.
#[derive(Default)]
pub struct Fringe {
    strips: Vec<Strip>,
}

/// Where a strip is fixed, which way it wants to stand off (0 down, 1.6 ahead), and how stiff it is.
#[derive(Clone, Copy)]
pub struct Hang {
    pub joint: usize,
    pub at: Vec2,
    pub way: f32,
    pub stiff: f32,
    pub long: f32,
    pub wide: [f32; 3],
    pub z: f32,
    pub light: f32,
}

impl Fringe {
    pub fn add(&mut self, model: Arc<Model>, size: f32, h: Hang) {
        let mut tail = Tail::new(model, Vec2::ZERO, h.long * size, 4, h.wide, h.z);
        tail.pull.stiff = h.stiff;
        tail.pull.drag = 3.4;
        self.strips.push(Strip { joint: h.joint, at: h.at, way: vec2(h.way.sin(), -h.way.cos()), light: h.light, tail });
    }

    /// Takes everything along when the giant is put somewhere else.
    pub fn shift(&mut self, by: Vec2) {
        for t in &mut self.strips {
            t.tail.chain.shift(by);
        }
    }

    pub fn step(&mut self, s: &Scene<'_>, places: &[Place], blow: Vec2) {
        for (i, t) in self.strips.iter_mut().enumerate() {
            let Some(p) = places.get(t.joint) else { continue };
            let (a, b) = (p.point(v3(t.at.x, t.at.y, 0.0)), p.point(v3(t.at.x + t.way.x, t.at.y + t.way.y, 0.0)));
            t.tail.pull.rest = vec2(b.x - a.x, b.y - a.y).normalized();
            let wind = vec2(-1.6 * s.wind, 0.0) + blow;
            // No two strips feel the same gust.
            t.tail.step(s.dt, vec2(a.x, a.y), wind, s.time + i as f32 * 3.71);
        }
    }

    pub fn draw(&self, film: &mut Film, z: f32, size: f32, tone: &Tone, cut: Option<&Cut>) {
        for t in &self.strips {
            let tone = Tone { tint: tone.tint.map(|c| c * t.light), ..*tone };
            let root = t.tail.chain.p[0];
            let half = cut.map(|c| c.half(if c.across.dot(root - c.at) >= 0.0 { 1.0 } else { -1.0 }));
            let n = t.tail.chain.p.len();
            let [a, b, c] = t.tail.wide;
            let points: Vec<[f32; 4]> = (0..n)
                .map(|i| {
                    let on = i as f32 / (n - 1) as f32;
                    let wide = if on < 0.5 { lerp(a, b, on * 2.0) } else { lerp(b, c, on * 2.0 - 1.0) };
                    let p = t.tail.chain.p[i];
                    let p = v3(p.x, p.y, z + t.tail.z * size);
                    half.map_or(p, |h| h.point(p)).with(wide * size)
                })
                .collect();
            film.chain(&t.tail.model, &points, 0.0, &tone);
        }
    }
}

/// A torn strip from x = 0 to 1 that ends in points, with a lighter one on top of it.
pub fn shred(rng: &mut Rng, dark: Paint, light: Paint) -> Arc<Model> {
    let mut d = Desk::new(0.07);
    d.thick = 0.010;
    let mut side = |w: f32, end: f32| -> Line {
        let up: Line = [0.0, 0.18, 0.38, 0.58, 0.76, 0.90].iter().map(|x| vec2(x * end, w * (0.5 - 0.10 * x + 0.07 * rng.signed()))).collect();
        let low: Line = [0.0, 0.20, 0.40, 0.60, 0.74, 0.86].iter().map(|x| vec2(x * end, -w * (0.5 - 0.10 * x + 0.07 * rng.signed()))).collect();
        // Three points at its end, none as long as the others.
        let mut l = low;
        l.extend([vec2(end * rng.range(0.93, 1.0), -w * 0.30), vec2(end * 0.80, -w * 0.13), vec2(end * rng.range(0.97, 1.04), w * 0.04), vec2(end * 0.78, w * 0.20), vec2(end * rng.range(0.90, 0.98), w * 0.36)]);
        l.extend(up.into_iter().rev());
        l
    };
    let (under, over) = (side(1.0, 1.0), side(0.62, 0.74));
    d.lay(&under, 0.0, dark);
    d.lay(&over, 0.022, light);
    d.done()
}

// ============================================================================
// What breaks
// ============================================================================

/// A piece in the air or on the road: chips, tufts, splinters.
struct Crumb {
    at: V3,
    v: V3,
    size: f32,
    turn: [f32; 2],
    spin: [f32; 2],
    seed: f32,
    color: Rgb,
    light: f32,
    shape: Shape,
    life: f32,
}

#[derive(Default)]
pub struct Crumbs {
    list: Vec<Crumb>,
}

/// A handful of crumbs: how many, how large, where they fly and how wildly.
#[derive(Clone, Copy)]
pub struct Burst {
    pub many: usize,
    pub size: f32,
    pub way: Vec2,
    pub wild: f32,
    pub colors: [Rgb; 2],
    pub light: f32,
    pub shape: Shape,
}

impl Crumbs {
    pub fn throw(&mut self, rng: &mut Rng, at: Vec2, z: f32, b: Burst) {
        for _ in 0..b.many.min(110usize.saturating_sub(self.list.len())) {
            let a = Vec2::angled(rng.range(0.0, TAU)) * (b.wild * rng.unit().sqrt());
            self.list.push(Crumb {
                at: v3(at.x + 0.12 * rng.signed(), at.y + 0.05, z + 0.25 * rng.signed()),
                v: v3(b.way.x + a.x, b.way.y + a.y, 0.35 * rng.signed()),
                size: b.size * rng.range(0.45, 1.35),
                turn: [rng.range(0.0, TAU), rng.range(0.0, TAU)],
                spin: [9.0 * rng.signed(), 11.0 * rng.signed()],
                seed: rng.unit(),
                color: mix_rgb(b.colors[0], b.colors[1], rng.unit()),
                light: b.light,
                shape: b.shape,
                life: rng.range(0.9, 2.0),
            });
        }
    }

    pub fn step(&mut self, dt: f32, land: &Land) {
        for c in &mut self.list {
            c.life -= dt;
            // Thin shreds sail, thick crumbs fall.
            let thin = matches!(c.shape, Shape::Feather | Shape::Flake | Shape::Dot);
            let slow = (-dt * if thin { 3.2 } else { 0.5 }).exp();
            c.v = v3(c.v.x * slow, c.v.y * slow - if thin { 2.4 } else { 12.0 } * dt, c.v.z * slow);
            c.at += c.v * dt;
            let ground = land.y(c.at.x) + c.size * 0.25;
            if c.at.y < ground {
                c.at.y = ground;
                c.v = v3(c.v.x * 0.45, if c.v.y < -1.6 { -0.3 * c.v.y } else { 0.0 }, c.v.z * 0.4);
                c.spin = c.spin.map(|s| s * 0.4);
            }
            for (t, s) in c.turn.iter_mut().zip(c.spin) {
                *t += s * dt;
            }
        }
        self.list.retain(|c| c.life > 0.0);
    }

    pub fn draw(&self, film: &mut Film) {
        for c in &self.list {
            film.bit(c.shape, c.at, c.size * (c.life * 4.0).min(1.0), c.turn, c.seed, c.color, c.light * (c.life * 1.5).min(1.0));
        }
    }
}

struct Slab {
    at: Vec2,
    z: f32,
    lean: f32,
    size: f32,
    cut: usize,
    flip: f32,
    up: Spring,
    stay: f32,
}

/// Sheets of broken earth that stand up around a hole or a hard hit, and sink back after a while.
pub struct Slabs {
    cuts: Vec<Arc<Model>>,
    list: Vec<Slab>,
}

/// Height of a slab of size 1.
const SLAB: f32 = 0.85;

impl Slabs {
    pub fn new(hues: &Hues, rng: &mut Rng) -> Self {
        let (road, earth, deep) = (ink(hues, Hue::Road), ink(hues, Hue::Earth0), ink(hues, Hue::Earth1));
        let cuts = (0..4)
            .map(|i| {
                let mut d = Desk::new(0.016);
                let k = [1.0, 0.8, 1.15, 0.7][i];
                let top = [(0.40, 0.46), (0.22, 0.72), (0.04, SLAB), (-0.10, 0.60), (-0.26, 0.70), (-0.38, 0.34)].map(|(x, y): (f32, f32)| vec2(x * k + 0.05 * rng.signed(), y + 0.05 * rng.signed()));
                let mut l = poly(&[(-0.44 * k, -0.6), (0.46 * k, -0.6), (0.48 * k, 0.12)]);
                l.extend(top);
                l.push(vec2(-0.50 * k, 0.06));
                d.lay(&l, 0.0, Paint { low: deep.top, ..earth.shade(-0.22) }.of(Stuff::Crumpled));
                // Two halves of a fold, and the road that was on top of it.
                let mid = [vec2(0.02 * k, -0.6), vec2(0.06 * k, 0.2), top[2]];
                let mut left: Line = mid.to_vec();
                left.extend([top[3], top[4], top[5], vec2(-0.44 * k, -0.6)]);
                d.lay(&inset(&left, 0.03), 0.03, earth.shade(0.05).of(Stuff::Crumpled).tilt(-0.5, 0.1));
                let mut right: Line = vec![vec2(0.44 * k, -0.6), vec2(0.46 * k, 0.12), top[0], top[1], top[2]];
                right.extend([mid[1], mid[0]]);
                d.lay(&inset(&right, 0.03), 0.045, earth.shade(-0.12).of(Stuff::Crumpled).tilt(0.5, -0.1));
                let mut cap: Line = vec![top[0], top[1], top[2], top[3], top[4], top[5]];
                cap.extend(top.iter().rev().enumerate().map(|(i, p)| *p - vec2(0.0, if i % 2 == 0 { 0.20 } else { 0.10 })));
                d.lay(&cap, 0.075, road.of(Stuff::Strips));
                d.done()
            })
            .collect();
        Self { cuts, list: Vec::new() }
    }

    /// `many` slabs around `x` that stand for `stay` seconds; every other one is in front of `z`.
    #[allow(clippy::too_many_arguments)]
    pub fn raise(&mut self, rng: &mut Rng, land: &Land, x: f32, z: f32, wide: f32, many: usize, size: f32, stay: f32) {
        for i in 0..many.min(60usize.saturating_sub(self.list.len())) {
            let on = (i as f32 + 0.5 + 0.3 * rng.signed()) / many as f32 * 2.0 - 1.0;
            let front = i % 2 == 0;
            let at = x + on * wide;
            self.list.push(Slab {
                at: vec2(at, land.y(at)),
                z: z + if front { rng.range(0.20, 0.25) } else { rng.range(-0.34, -0.24) },
                lean: -on * rng.range(0.35, 0.75),
                size: size * rng.range(0.75, 1.2) * if front { 0.72 } else { 1.0 },
                cut: rng.below(self.cuts.len()),
                flip: if rng.chance(0.5) { -1.0 } else { 1.0 },
                up: Spring { x: 0.0, v: rng.range(4.0, 12.0) },
                stay: stay * rng.range(0.8, 1.25),
            });
        }
    }

    /// Those around `x` that stand for longer may go now.
    pub fn drop_near(&mut self, rng: &mut Rng, x: f32, wide: f32) {
        for s in self.list.iter_mut().filter(|s| (s.at.x - x).abs() < wide) {
            s.stay = s.stay.min(rng.range(0.0, 0.5));
        }
    }

    /// None of it is where the beast has been put now.
    pub fn clear(&mut self) {
        self.list.clear();
    }

    pub fn step(&mut self, dt: f32) {
        for s in &mut self.list {
            s.stay -= dt;
            if s.stay > 0.0 {
                s.up.step(1.0, 3.6, 0.38, dt);
            } else {
                s.up.step(-0.08, 1.1, 0.9, dt);
            }
        }
        self.list.retain(|s| s.stay > 0.0 || s.up.x > 0.01);
    }

    pub fn draw(&self, film: &mut Film) {
        for s in &self.list {
            let up = s.up.x.max(0.0);
            let place = stand(v3(s.at.x, s.at.y - (1.0 - up) * SLAB * 1.1 * s.size, s.z), s.flip, s.size, s.lean * up * s.flip);
            film.put(&self.cuts[s.cut], &place, &Tone { seed: (s.at.x * 0.37).fract().abs(), ..Tone::default() });
        }
    }
}

/// Colours of the road and the earth, for crumbs.
pub fn soil(hues: &Hues) -> [Rgb; 2] {
    [screen(hues[Hue::Road]), screen(hues[Hue::Earth0])]
}

// ============================================================================
// Rock
// ============================================================================

/// A cut edge that does not catch the eye.
pub fn quiet(p: Paint) -> Paint {
    p.edge(mix_rgb(p.top, [0.98, 0.95, 0.90], 0.13))
}

/// Skin, fur and stone need to stand out: darker than their colour in a light country, lighter in a dark one.
pub fn against(hues: &Hues, c: Rgb) -> Rgb {
    let sky = screen(hues[Hue::Sky1]).iter().sum::<f32>() / 3.0;
    if sky > 0.42 { mix_rgb(c, screen(hues[Hue::Front]), 0.38) } else { mix_rgb(c, [1.0, 0.98, 0.95], 0.13) }
}

/// A crumpled boulder: a dark sheet, and on it facets that fold away from a flat middle. `line` runs
/// around it, `flat` is the share of the middle.
pub fn boulder(d: &mut Desk, rng: &mut Rng, line: &[Vec2], paint: Paint, flat: f32) {
    let n = line.len();
    if n < 4 {
        return;
    }
    let mid = line.iter().fold(Vec2::ZERO, |a, p| a + *p) / n as f32;
    let wide = line.iter().map(|p| (*p - mid).length()).fold(0.0, f32::max);
    d.lay(line, 0.0, paint.shade(-0.36));
    let ring: Line = line.iter().map(|p| mid + (*p - mid) * (flat + 0.12 * rng.signed()) + vec2(-0.05, 0.07) * wide).collect();
    let mut i = 0;
    while i < n {
        let many = if rng.chance(0.45) && i + 2 <= n { 2 } else { 1 };
        let mut l: Line = (i..=i + many).map(|k| line[k % n]).collect();
        l.extend((i..=i + many).rev().map(|k| ring[k % n]));
        let out = (l.iter().fold(Vec2::ZERO, |a, p| a + *p) / l.len() as f32 - mid).normalized();
        let to_light = out.dot(vec2(-0.45, 0.85));
        d.lay(&inset(&l, 0.008), 0.020 + 0.012 * (i % 2) as f32, quiet(paint.shade(0.17 * to_light + 0.07 * rng.signed() - 0.06)).tilt(out.x * 0.85, out.y * 0.85));
        i += many;
    }
    // The middle has a fold as well.
    let from = rng.below(n);
    for (half, s) in [(0, 1.0), (n / 2, -1.0)] {
        let count = if half == 0 { n / 2 } else { n - n / 2 };
        let l: Line = (0..=count).map(|k| ring[(from + half + k) % n]).collect();
        let way = (ring[(from + n / 2) % n] - ring[from]).normalized();
        d.lay(&inset(&l, 0.008), 0.040 + 0.008 * s, quiet(paint.shade(0.06 + 0.05 * s * rng.unit())).tilt(way.y * 0.28 * s, -way.x * 0.28 * s));
    }
}
