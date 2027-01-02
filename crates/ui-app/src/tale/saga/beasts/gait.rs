//! Walking on four legs. An animal is only told where to go and how fast. When a foot leaves the
//! ground and where it comes down, how the body rises and falls and how the head nods: all of that
//! follows from its measures, its pace and the weight on its legs. A foot that carries never moves.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rng, Spring, ease, lerp, noise1, smoothstep};
use crate::tale::saga::film::{Film, Place, Quat, Tone, v3};
use crate::tale::saga::land::Land;
use crate::tale::saga::paper::{Desk, Line, Model, Paint, curve};
use crate::tale::saga::puppet::{Body, Cut, Scene, Tail, reach, stand};

const G: f32 = 9.81;

/// Joints that every four-legged animal has, in the order of its [`Body`].
pub const CHEST: usize = 0;
pub const RUMP: usize = 1;
pub const NECK: usize = 2;
pub const HEAD: usize = 3;
pub const JAW: usize = 4;
pub const EAR: usize = 5;
pub const FAR_EAR: usize = 6;
/// Where each leg begins. Forelegs (near, far) have a shoulder blade, two arms, a hand and a paw, hind
/// legs (near, far) a thigh, a shank, a foot and a paw.
pub const LEGS: [usize; 4] = [7, 12, 17, 21];

/// When the feet come down in a walk, as parts of one step: a hind foot, then the forefoot before it.
const WALK: [f32; 4] = [0.25, 0.75, 0.0, 0.5];

/// Measures of an animal that is one size large, in metres. It looks to the right, and x = 0 is the
/// middle between its feet.
#[derive(Debug, Clone)]
pub struct Build {
    /// Where the back bends, where the shoulder blades hang, and the hips.
    pub waist: Vec2,
    pub blade: Vec2,
    pub hip: Vec2,
    pub neck: Vec2,
    /// Seen from the joint before it: the head from the neck, jaw and ears from the head.
    pub head: Vec2,
    pub jaw: Vec2,
    pub ears: [Vec2; 2],
    /// Lengths of the bones, from the body to the paw.
    pub fore: [f32; 4],
    pub hind: [f32; 3],
    /// How high the last joint is above the ground.
    pub sole: f32,
    /// How shoulder blade, hand and foot stand when it does nothing.
    pub slant: [f32; 3],
    /// Where fore and hind feet stand.
    pub home: [f32; 2],
    /// How far a foot stays on the ground while the body goes over it.
    pub stride: f32,
    /// From these paces on it trots and gallops, in metres per second.
    pub trot: f32,
    pub gallop: f32,
    /// When the feet come down in a gallop, as parts of one step.
    pub beat: [f32; 4],
    /// How high the feet are lifted in a walk and in a gallop, and how far fore and hind legs fold.
    pub lift: [f32; 2],
    pub fold: [f32; 2],
    /// How fast it gets faster, and how quickly it turns around.
    pub push: f32,
    pub turn: f32,
    /// How far the body follows the push of the legs, how far the back bends in a gallop, how the head nods.
    pub bounce: f32,
    pub supple: f32,
    pub nod: f32,
    /// Heights of shoulder blade and hip when it lies on the ground.
    pub lie: [f32; 2],
}

/// How an animal holds itself. All zero is how it was cut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// Shoulders and hips higher or lower, the whole body further ahead of its feet.
    pub fore: f32,
    pub hind: f32,
    pub ahead: f32,
    /// Stands up on its hind legs, as an angle.
    pub rear: f32,
    /// The back: positive is hollow, negative arched.
    pub arch: f32,
    /// Neck and head as angles in the world, how far the mouth is open, ears laid back.
    pub neck: f32,
    pub head: f32,
    pub jaw: f32,
    pub ears: f32,
    /// Heels on the ground, as when it sits.
    pub heel: f32,
    /// Fore and hind feet stand further ahead.
    pub feet: [f32; 2],
    /// Feet in the air: where they are, seen from shoulder blade or hip.
    pub paws: [Option<Vec2>; 4],
    /// How quickly it gets into this pose, and how much it swings then.
    pub brisk: f32,
    pub damp: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self { fore: 0.0, hind: 0.0, ahead: 0.0, rear: 0.0, arch: 0.0, neck: 0.0, head: 0.0, jaw: 0.0, ears: 0.0, heel: 0.0, feet: [0.0; 2], paws: [None; 4], brisk: 2.2, damp: 0.75 }
    }
}

const MOODS: usize = 10;

impl Pose {
    fn list(&self) -> [f32; MOODS] {
        [self.fore, self.hind, self.ahead, self.rear, self.arch, self.neck, self.head, self.jaw, self.ears, self.heel]
    }
}

/// A foot, and how it gets from one place to the next.
#[derive(Debug, Clone, Copy, Default)]
struct Leg {
    /// Where it is in the world.
    foot: Vec2,
    /// Where it left the ground, and how much of its way through the air is done.
    from: Vec2,
    air: Option<f32>,
    /// 0 when it comes down, 1 when it does so again.
    phase: f32,
    /// How the last bone and the sole are turned.
    toe: f32,
    sole: f32,
    /// Nobody puts a foot down in exactly the same place twice.
    odd: f32,
    /// Led by the pose and not by the ground, seen from the body.
    free: Option<[Spring; 2]>,
}

impl Leg {
    fn down(&self) -> bool {
        self.air.is_none() && self.free.is_none()
    }
}

/// A jump from one place to another.
#[derive(Debug, Clone, Copy)]
struct Hop {
    from: f32,
    by: f32,
    long: f32,
    t: f32,
    done: [bool; 4],
}

/// The moving body of an animal.
pub struct Walker {
    pub build: Build,
    pub size: f32,
    pub at: Vec2,
    pub z: f32,
    /// Metres per second along the road, and how that changes.
    pub speed: f32,
    push: f32,
    side: Spring,
    goal: f32,
    legs: [Leg; 4],
    clock: f32,
    gallops: bool,
    /// How much it gallops, smoothly.
    pub run: f32,
    /// How far the weight has thrown shoulders and hips up or down, and how much of it the legs there
    /// have carried lately, compared with what they should.
    ends: [Spring; 2],
    load: [f32; 2],
    ground: [f32; 2],
    /// How far both ends give in so that no leg is torn, and how steep the road is.
    sag: [f32; 2],
    steep: f32,
    moods: [Spring; MOODS],
    hop: Option<Hop>,
    /// Falls since that many seconds.
    fall: Option<f32>,
    tip: Spring,
    /// Where the legs hang, seen from the ground under the body.
    pivots: [Vec2; 4],
    root: Place,
    turns: [f32; 25],
    set: bool,
}

/// The way a bone points that is turned by `a`: straight down when it is zero.
pub fn down(a: f32) -> Vec2 {
    vec2(a.sin(), -a.cos())
}

/// Turns the last bone of a leg so that the ones above it, `others` long, need not be stretched out:
/// that is how a heel comes off the ground. It begins to help a little before that, or the knee would
/// snap. `from`: where they hang, `last`: length of the last bone.
pub fn heel(from: Vec2, foot: Vec2, last: f32, others: f32, toe: f32) -> f32 {
    let (soft, now) = (0.17 * others, (foot - down(toe) * last - from).length());
    let free = 0.98 * others - soft;
    if now <= free {
        return toe;
    }
    let want = free + soft * (1.0 - (-(now - free) / soft).exp());
    let d = foot - from;
    let (far, way) = (d.length().max(1e-4), d.x.atan2(-d.y));
    let open = ((last * last + far * far - want * want) / (2.0 * last * far)).clamp(-1.0, 1.0).acos();
    let off = (toe - way + PI).rem_euclid(TAU) - PI;
    way + open.min(off.abs()) * off.signum()
}

/// How wide a card is seen that turns around, as in [`stand`].
pub fn card(side: f32) -> f32 {
    let c = side.clamp(-1.0, 1.0);
    if c.abs() < 0.06 { 0.06f32.copysign(c) } else { c }
}

/// `v` turned by an angle.
pub fn rot(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    vec2(v.x * c - v.y * s, v.x * s + v.y * c)
}

impl Walker {
    pub fn new(build: Build, size: f32, rng: &mut Rng) -> Self {
        let pivots = [build.blade, build.blade, build.hip, build.hip];
        Self {
            size,
            at: Vec2::ZERO,
            z: 0.0,
            speed: 0.0,
            push: 0.0,
            side: Spring { x: 1.0, v: 0.0 },
            goal: 1.0,
            legs: Default::default(),
            clock: rng.unit(),
            gallops: false,
            run: 0.0,
            ends: Default::default(),
            load: [1.0; 2],
            ground: [0.0; 2],
            sag: [0.0; 2],
            steep: 0.0,
            moods: Default::default(),
            hop: None,
            fall: None,
            tip: Spring::default(),
            pivots,
            root: Place::default(),
            turns: [0.0; 25],
            set: false,
            build,
        }
    }

    /// A body without paper: all the joints that [`Walker`] turns.
    pub fn bones(b: &Build) -> Body {
        let mut body = Body::default();
        body.joint(None, 0.0, 0.0);
        body.joint(Some(CHEST), 0.0, 0.0);
        let neck = b.neck - b.waist;
        body.joint(Some(CHEST), neck.x, neck.y);
        body.joint(Some(NECK), b.head.x, b.head.y);
        body.joint(Some(HEAD), b.jaw.x, b.jaw.y);
        for e in b.ears {
            body.joint(Some(HEAD), e.x, e.y);
        }
        for i in 0..4 {
            let (up, at, long): (usize, Vec2, &[f32]) = if i < 2 { (CHEST, b.blade - b.waist, &b.fore) } else { (RUMP, b.hip - b.waist, &b.hind) };
            let mut last = body.joint(Some(up), at.x, at.y);
            for l in long {
                last = body.joint(Some(last), 0.0, -l);
            }
        }
        body
    }

    fn card(&self) -> f32 {
        card(self.side.x)
    }

    fn local(&self, p: Vec2) -> Vec2 {
        vec2((p.x - self.at.x) / (self.card() * self.size), (p.y - self.at.y) / self.size)
    }

    fn world(&self, p: Vec2) -> Vec2 {
        self.at + vec2(p.x * self.card(), p.y) * self.size
    }

    /// Height of the last joint of a foot that stands here.
    fn floor(&self, land: &Land, x: f32) -> f32 {
        land.y(x) + 0.012 + self.build.sole * self.size
    }

    pub fn face(&mut self, side: f32) {
        if side != 0.0 {
            self.goal = side.signum();
        }
    }

    /// Jumps, `by` metres along the way it looks, in `long` seconds.
    pub fn hop(&mut self, by: f32, long: f32) {
        let by = by * self.size * self.side.x.signum();
        self.hop = Some(Hop { from: self.at.x, by, long: long.max(0.05), t: 0.0, done: [false; 4] });
    }

    pub fn hops(&self) -> bool {
        self.hop.is_some()
    }

    /// The legs give way, or it gets up again.
    pub fn fall(&mut self, falls: bool) {
        if falls && self.fall.is_none() {
            // Nobody straightens up first: it drops from where it is.
            for e in 0..2 {
                self.ends[e].x += self.moods[e].x - self.sag[e];
                (self.moods[e], self.sag[e]) = (Spring::default(), 0.0);
            }
        }
        self.fall = if falls { self.fall.or(Some(0.0)) } else { None };
    }

    /// Pace compared with its legs: 0 stands, 1 walks, 2 trots, 3 gallops.
    pub fn gait(&self) -> f32 {
        let v = self.speed.abs() / self.size.sqrt();
        let b = &self.build;
        if v < b.trot { v / b.trot.max(0.1) * 1.5 } else { 1.5 + 1.5 * ((v - b.trot) / (b.gallop - b.trot).max(0.1)).min(1.0) }
    }

    /// How hard it speeds up or brakes, seen from itself.
    pub fn effort(&self) -> f32 {
        self.push * self.side.x.signum()
    }

    pub fn places(&self, body: &Body) -> Vec<Place> {
        body.places(&self.root, &self.turns)
    }

    /// How far the trunk is tilted, the same way as in [`stand`].
    pub fn tilt(&self) -> f32 {
        self.turns[CHEST]
    }

    /// Puts it somewhere else, all feet on the ground.
    pub fn put(&mut self, at: Vec2) {
        self.at = at;
        self.set = false;
    }

    /// `go`: where to and how fast.
    pub fn step(&mut self, dt: f32, land: &Land, go: Option<(f32, f32)>, pose: &Pose, rng: &mut Rng) {
        if !self.set {
            self.set = true;
            self.at.y = land.y(self.at.x);
            self.speed = 0.0;
            self.hop = None;
            for i in 0..4 {
                let odd = rng.signed() * 0.05;
                let x = self.at.x + self.card() * self.size * (self.home(i, pose) + odd);
                let y = self.floor(land, x);
                self.legs[i] = Leg { foot: vec2(x, y), odd, ..Leg::default() };
            }
            self.ready();
        }
        let n = (dt / 0.0105).ceil().clamp(1.0, 24.0);
        for _ in 0..n as usize {
            let h = dt / n;
            self.turn_around(h);
            self.travel(h, land, go);
            self.walk(h, land, pose, rng);
            self.weigh(h);
            self.hold(h, pose);
            self.compose(h, land);
        }
    }

    /// Whoever stands begins with one hind foot and the forefoot across from it, never with all four
    /// at once. Nobody in a pack is as quick as the next one.
    fn ready(&mut self) {
        let first = if self.legs[2].odd > self.legs[3].odd { 2 } else { 3 };
        self.clock = WALK[first] + 0.645 - 3.0 * self.legs[0].odd.abs();
        for (l, beat) in self.legs.iter_mut().zip(WALK) {
            l.phase = (self.clock - beat).rem_euclid(1.0).min(0.645);
        }
    }

    fn home(&self, i: usize, pose: &Pose) -> f32 {
        // Near and far feet never stand exactly side by side.
        let apart = [0.05, -0.06, -0.06, 0.07][i] * self.build.hip.y;
        self.build.home[i / 2] + pose.feet[i / 2] + apart
    }

    fn turn_around(&mut self, dt: f32) {
        let old = self.card();
        // Nobody turns around at full speed: it brakes first.
        let slow = self.speed.abs() < 1.1 * self.size.sqrt() || self.speed * self.goal > 0.0;
        let goal = if slow || self.side.x.abs() < 0.9 { self.goal } else { self.side.x.signum() };
        if self.fall.is_none() {
            self.side.step(goal, self.build.turn, 0.9, dt);
        }
        let k = self.card() / old;
        if k != 1.0 {
            for l in &mut self.legs {
                l.foot.x = self.at.x + (l.foot.x - self.at.x) * k;
                l.from.x = self.at.x + (l.from.x - self.at.x) * k;
            }
        }
    }

    fn travel(&mut self, dt: f32, land: &Land, go: Option<(f32, f32)>) {
        let b = &self.build;
        let (push, brake) = (b.push * self.size.sqrt(), b.push * 1.5 * self.size.sqrt());
        let old = self.speed;
        if let Some(h) = &mut self.hop {
            h.t += dt;
            let u = (h.t / h.long).min(1.0);
            let x = h.from + h.by * (1.0 - (1.0 - u).powf(1.9));
            self.at.x = x;
            self.speed = 0.0;
            if h.t >= h.long && self.legs.iter().all(Leg::down) {
                self.hop = None;
            }
        } else {
            let mut want = 0.0;
            if let Some((to, pace)) = go {
                let d = to - self.at.x;
                let back = d * self.goal < 0.0;
                let pace = if back { pace.min(1.5 * (b.hip.y * self.size).sqrt()) } else { pace };
                want = d.signum() * pace.min((2.0 * brake * 0.8 * d.abs()).sqrt());
                if d.abs() < 0.03 {
                    want = 0.0;
                }
            }
            if self.side.x.abs() < 0.85 || self.side.x * self.goal < 0.0 || self.fall.is_some() {
                want = 0.0;
            }
            let more = if want.abs() > self.speed.abs() && want * self.speed >= 0.0 { push } else { brake };
            self.speed += (want - self.speed).clamp(-more * dt, more * dt);
            self.at.x += self.speed * dt * ((self.side.x.abs() - 0.15) * 2.0).clamp(0.0, 1.0);
        }
        self.at.y = land.y(self.at.x);
        ease(&mut self.push, (self.speed - old) / dt.max(1e-4), 0.07, dt);
    }

    /// How far a foot goes along with the ground, how long a whole step is, and the share of it that a foot carries.
    fn paces(&self) -> [f32; 3] {
        let tall = self.build.hip.y * self.size;
        // The faster, the longer the steps, for a mouse as for an elephant (Alexander 1989).
        let long = 2.3 * tall * (self.speed * self.speed / (G * tall)).max(1e-4).powf(0.3);
        // On a steep road everybody takes shorter steps.
        let stride = self.build.stride * self.size * (1.0 - 0.65 * self.steep);
        // Walking, a foot carries for more than half of the time. Who cannot stretch so far steps more often.
        let long = long.min(stride / lerp(0.62, 0.17, self.trots()));
        [stride, long, (stride / long).clamp(0.17, 0.66)]
    }

    /// 0 walks, one foot after the other, 1 trots, two feet at a time.
    fn trots(&self) -> f32 {
        smoothstep(self.build.trot * 0.82, self.build.trot * 1.12, self.speed.abs() / self.size.sqrt())
    }

    fn walk(&mut self, dt: f32, land: &Land, pose: &Pose, rng: &mut Rng) {
        let tall = self.build.hip.y * self.size;
        let v = self.speed.abs();
        ease(&mut self.steep, land.tilt(self.at.x).abs().min(0.7), 0.15, dt);
        let [stride, long, carry] = self.paces();
        let own = v / self.size.sqrt();
        self.gallops = own > self.build.gallop * if self.gallops { 0.88 } else { 1.04 };
        ease(&mut self.run, f32::from(u8::from(self.gallops)), 0.16, dt);
        let trot = self.trots();
        let beat = if self.gallops { self.build.beat } else { [WALK[0] + 0.25 * trot, WALK[1] + 0.25 * trot, WALK[2], WALK[3]] };

        let quick = 1.15 / tall.sqrt();
        let place = |s: &Self, i: usize| s.at.x + s.card() * s.size * (s.home(i, pose) + s.legs[i].odd);
        let slack = 0.085 * tall;
        // Seen from the edge, a card takes only small steps.
        let turned = self.card().abs();
        let settled = v < 0.05 && (0..4).all(|i| self.legs[i].down() && (self.legs[i].foot.x - place(self, i)).abs() < slack);
        let rate = if settled { 0.0 } else if v < 0.05 { quick } else { (v / long).max(0.55 * quick) };
        self.clock = (self.clock + rate * dt).rem_euclid(1.0);
        if settled {
            self.ready();
        }

        for i in 0..4 {
            let home = place(self, i);
            if let Some(want) = pose.paws[i] {
                self.lead(i, dt, land, want, pose);
                continue;
            }
            if self.legs[i].free.take().is_some() {
                self.lift(i);
            }
            if self.hop.is_some_and(|h| !h.done[i]) {
                self.leap(i, land, pose);
                continue;
            }
            let leg = self.legs[i];
            let mine = leg.air.map_or(leg.phase, |a| carry + (1.0 - carry) * a);
            // A leg that is late hurries. One that is early waits: walking on the ground, else in the air.
            let late = (self.clock - beat[i] - mine + 0.5).rem_euclid(1.0) - 0.5;
            // Half of the time on the ground the foot is ahead of the body.
            let lead = if rate > 0.0 { turned * (self.speed * carry / rate * 0.5).clamp(-stride * 0.5, stride * 0.5) } else { 0.0 };
            if let Some(a) = leg.air {
                let pace = (rate * (1.0 + (2.6 * late).clamp(lerp(-0.2, -0.45, trot), 0.9))).max(quick * if v < 0.3 { 0.9 } else { 0.4 });
                let a = a + pace * dt / (1.0 - carry);
                let left = (1.0 - a).max(0.0) * (1.0 - carry) / pace;
                self.swing(i, a, home + turned * self.speed * left + lead, land, rng);
            } else {
                let behind = (home - leg.foot.x) * self.speed.signum();
                let out = (home + lead - leg.foot.x).abs();
                let mut phase = leg.phase + rate * (1.0 + (2.6 * late).clamp(-0.25 * (1.0 - trot), 0.9)) * dt;
                if phase >= 1.0 {
                    // A foot that stands well may leave out a step, any other waits for its turn.
                    phase = if out > slack { 0.999 } else { phase - 1.0 };
                }
                self.legs[i].phase = phase;
                // Walking, one foot carries at each end. Only who trots or gallops flies.
                let others = (0..4).filter(|n| *n != i && self.legs[*n].down()).count();
                let free = trot > 0.5 || others > 1 && self.legs[i ^ 1].down();
                let torn = behind > 0.0 && (self.local(leg.foot) - self.pivots[i]).length() > 0.98 * self.reach_of(i);
                if v > 0.2 && torn || free && (v > 0.2 && behind > (1.24 * lead.abs()).max(slack) || phase >= carry && out > slack) {
                    self.lift(i);
                }
            }
        }
        self.toes(dt, land);
    }

    /// How far a leg reaches when it is nearly straight.
    fn reach_of(&self, i: usize) -> f32 {
        0.985 * if i < 2 { self.build.fore.iter().sum::<f32>() } else { self.build.hind.iter().sum() }
    }

    fn lift(&mut self, i: usize) {
        let l = &mut self.legs[i];
        l.from = l.foot;
        l.air = Some(0.0);
    }

    /// Through the air to `to`. `a` goes from 0 to 1.
    fn swing(&mut self, i: usize, a: f32, to: f32, land: &Land, rng: &mut Rng) {
        let end = vec2(to, self.floor(land, to));
        if a >= 1.0 {
            let odd = rng.signed() * 0.045;
            let l = &mut self.legs[i];
            *l = Leg { foot: end, air: None, phase: 0.0, odd, ..*l };
            return;
        }
        let from = self.legs[i].from;
        let e = a * a * (3.0 - 2.0 * a);
        let far = ((end.x - from.x).abs() / (self.build.stride * self.size)).min(1.0);
        let high = lerp(self.build.lift[0], self.build.lift[1], self.run) * self.size * (0.35 + 0.65 * far);
        let x = lerp(from.x, end.x, e);
        let y = lerp(from.y, end.y, e) + high * (PI * a.powf(0.85)).sin();
        // No knee folds up completely, however low the body is.
        let top = self.world(self.pivots[i]).y - 0.52 * self.reach_of(i) * self.size;
        let l = &mut self.legs[i];
        l.air = Some(a);
        l.foot = vec2(x, y.min(top).max(land.y(x) + self.build.sole * self.size));
    }

    /// A foot during a jump: those in front of the way leave first and land first.
    fn leap(&mut self, i: usize, land: &Land, pose: &Pose) {
        let Some(mut hop) = self.hop else { return };
        let first = (i < 2) == (hop.by * self.side.x >= 0.0);
        let (up, to) = if first { (0.0, 0.80) } else { (0.26, 1.0) };
        let u = hop.t / hop.long;
        if u < up {
            return;
        }
        if self.legs[i].down() {
            self.lift(i);
        }
        let a = ((u - up) / (to - up)).min(1.0);
        let x = hop.from + hop.by + self.card() * self.size * self.home(i, pose);
        let end = vec2(x, self.floor(land, x));
        let from = self.legs[i].from;
        // Whoever goes first stretches ahead, the others trail behind.
        let e = if first { 1.0 - (1.0 - a).powf(2.0) } else { a.powf(1.5) };
        let y = lerp(from.y, end.y, e) + self.build.lift[1] * self.size * 0.8 * (PI * a).sin();
        let l = &mut self.legs[i];
        l.foot = vec2(lerp(from.x, end.x, e), y);
        l.air = Some(a);
        if a >= 1.0 {
            *l = Leg { foot: end, air: None, phase: 0.1, odd: 0.0, ..*l };
            hop.done[i] = true;
            self.hop = Some(hop);
        }
    }

    /// A foot that hits, paddles or lies there: it follows the pose and has weight.
    fn lead(&mut self, i: usize, dt: f32, land: &Land, want: Vec2, pose: &Pose) {
        let now = self.local(self.legs[i].foot);
        let goal = self.pivots[i] + want;
        let mut s = self.legs[i].free.unwrap_or([Spring { x: now.x, v: 0.0 }, Spring { x: now.y, v: 0.0 }]);
        let hz = pose.brisk.max(1.5) * 1.25;
        let p = vec2(s[0].step(goal.x, hz, 0.70, dt), s[1].step(goal.y, hz, 0.70, dt));
        let mut foot = self.world(p);
        let low = land.y(foot.x) + self.build.sole * self.size;
        if foot.y < low {
            foot.y = low;
            s[1] = Spring { x: self.local(foot).y, v: 0.0 };
        }
        let l = &mut self.legs[i];
        (l.foot, l.free, l.air) = (foot, Some(s), None);
    }

    /// How the last bones are turned: they roll over the ground, fold in the air and stretch before they land.
    fn toes(&mut self, dt: f32, land: &Land) {
        let slope = land.tilt(self.at.x).atan() * self.card().signum();
        let b = self.build.clone();
        for i in 0..4 {
            let (fore, l) = (i < 2, self.legs[i]);
            let foot = self.local(l.foot);
            let d = foot - self.pivots[i];
            let way = d.x.atan2(-d.y);
            let rest = b.slant[if fore { 1 } else { 2 }];
            let (toe, sole) = if let Some(a) = l.air {
                let fold = b.fold[usize::from(!fore)] * lerp(0.62, 1.0, self.run);
                let bend = (PI * (a * 1.18).min(1.0)).sin();
                let out = smoothstep(0.62, 0.95, a);
                (rest * (1.0 - out) - fold * bend + 0.32 * out + way * 0.35, slope - 0.95 * bend * (1.0 - out) + 0.22 * out)
            } else if l.free.is_some() {
                (way - if fore { 0.35 } else { 0.2 }, way - 0.9)
            } else {
                // The heel comes up when the body has passed the foot.
                (rest + if fore { 0.75 } else { 1.05 } * way, slope)
            };
            let toe = if fore { toe } else { lerp(toe, 1.42, self.moods[9].x.clamp(0.0, 1.0)) };
            let quick = if l.down() { 0.035 } else { 0.045 };
            let l = &mut self.legs[i];
            ease(&mut l.toe, toe, quick, dt);
            ease(&mut l.sole, sole, quick, dt);
        }
    }

    /// The legs push the body up, its weight pulls it down. When none carries, it flies.
    fn weigh(&mut self, dt: f32) {
        if let Some(t) = &mut self.fall {
            *t += dt;
            let t = *t;
            for (i, e) in self.ends.iter_mut().enumerate() {
                let floor = [self.build.blade.y, self.build.hip.y][i] - self.build.lie[i];
                // The legs hold for a moment before they give way, the hind ones longer.
                let weak = smoothstep(0.0, 0.16, t - 0.10 * i as f32);
                e.v -= G * 1.15 * weak * dt;
                e.x += e.v * dt;
                if e.x < -floor {
                    e.x = -floor;
                    e.v = if e.v < -0.5 { -0.30 * e.v } else { 0.0 };
                }
            }
            let down = smoothstep(0.25, 0.7, t);
            self.tip.step(0.42 * down, 2.4, 0.45, dt);
            return;
        }
        self.tip.step(0.0, 2.0, 0.9, dt);
        let v = self.speed.abs();
        let tall = self.build.hip.y * self.size;
        let carry = self.paces()[2];
        // Who walks vaults over stiff legs, who runs falls into them like into springs.
        let stiff = 0.48 * (1.0 - smoothstep(0.35, 0.9, v * v / (G * tall)));
        let mean = 4.0 / PI * carry * (1.0 - stiff / 3.0);
        let moves = smoothstep(0.15, 0.9, v / tall.sqrt()) * f32::from(u8::from(self.hop.is_none()));
        let trot = self.trots();
        for e in 0..2 {
            let push: f32 = self.legs[e * 2..e * 2 + 2]
                .iter()
                .filter(|l| l.down() && l.phase < carry)
                .map(|l| {
                    let u = l.phase / carry;
                    (PI * u).sin() * (1.0 + stiff * (TAU * u).cos())
                })
                .sum();
            // While one leg waits for its turn the others carry less: what counts is the change.
            let load = &mut self.load[e];
            ease(load, lerp(1.0, push / mean, moves), 0.5, dt);
            *load = load.clamp(0.6, 1.5);
            let own = G * (push / (mean * *load) - 1.0) * moves * self.build.bounce / self.size;
            let s = &mut self.ends[e];
            // Too weak to spoil the flight, strong enough to come back to the right height.
            let w = TAU * lerp(2.2, lerp(1.25, 0.75, trot), moves);
            let a = own - w * w * s.x - 2.0 * lerp(0.6, 0.35, moves) * w * s.v;
            s.v += a * dt;
            let x = s.x + s.v * dt;
            s.x = x.clamp(-0.16 * self.build.hip.y, 0.24 * self.build.hip.y);
            if s.x != x {
                s.v = 0.0;
            }
            if e == 0 {
                // The head is heavy: it stays behind when the shoulders are thrown up.
                self.moods[5].v -= own * self.build.nod * dt;
                self.moods[6].v -= own * self.build.nod * 0.45 * dt;
            }
        }
    }

    fn hold(&mut self, dt: f32, pose: &Pose) {
        let mut want = pose.list();
        // Feet far apart stretch the back, feet that meet under the belly arch it.
        let c = self.card() * self.size;
        let off = |i: usize| (self.legs[i].foot.x - self.at.x) / c - self.home(i, pose);
        let apart = (off(0) + off(1) - off(2) - off(3)) * 0.5;
        want[4] += (apart * self.build.supple * self.run).clamp(-0.6, 0.45);
        // Who speeds up sinks down at the back, who brakes at the front.
        let effort = (self.effort() / G).clamp(-1.0, 1.0);
        want[0] += (0.10 * effort - 0.05 * effort.abs()) * self.build.hip.y;
        want[1] += (-0.09 * effort - 0.03 * effort.abs()) * self.build.hip.y;
        want[2] -= 0.09 * effort * self.build.hip.y;
        for w in &mut want[..2] {
            *w -= 0.17 * self.steep * self.build.hip.y;
        }
        for (i, (s, w)) in self.moods.iter_mut().zip(want).enumerate() {
            // Mouth and ears are light, the trunk is heavy.
            let hz = pose.brisk * [1.0, 1.0, 0.9, 0.9, 1.6, 1.15, 1.35, 2.2, 1.8, 1.0][i];
            s.step(w, hz, pose.damp * [1.0, 1.0, 1.0, 1.0, 1.0, 0.72, 0.66, 0.9, 0.55, 1.0][i], dt);
        }
    }

    fn compose(&mut self, dt: f32, land: &Land) {
        let b = self.build.clone();
        let m = self.moods.map(|s| s.x);
        let c = self.card();
        let k = 1.0 - (-dt / 0.05f32).exp();
        for (i, x) in [b.blade.x, b.hip.x].into_iter().enumerate() {
            let y = (land.y(self.at.x + c * self.size * (x + m[2])) - self.at.y) / self.size;
            self.ground[i] += (y - self.ground[i]) * k;
        }
        for e in 0..2 {
            // A leg that carries is never longer than its bones: the body comes down to it.
            let need = (e * 2..e * 2 + 2)
                .filter(|i| self.legs[*i].down() && self.fall.is_none())
                .map(|i| (self.local(self.legs[i].foot) - self.pivots[i]).length() - self.reach_of(i))
                .fold(0.0, f32::max);
            self.sag[e] = (self.sag[e] + need * (dt * 70.0).min(1.0)) * (-dt * 7.0).exp();
        }
        let (fore, hind) = (self.ground[0] + self.ends[0].x + m[0] - self.sag[0], self.ground[1] + self.ends[1].x + m[1] - self.sag[1]);
        let (long, front, back) = (b.blade.x - b.hip.x, b.blade.x - b.waist.x, b.waist.x - b.hip.x);
        let pitch = ((fore - hind) / long).clamp(-0.97, 0.97).asin() + m[3];
        let (chest, rump) = (pitch + m[4] * back / long, pitch - m[4] * front / long);
        let hip = vec2(b.hip.x + m[2], b.hip.y + hind);
        let waist = hip + rot(b.waist - b.hip, rump);
        let blade = waist + rot(b.blade - b.waist, chest);
        self.pivots = [blade, blade, hip, hip];

        let mut t = [0.0; 25];
        t[CHEST] = chest;
        t[RUMP] = rump - chest;
        t[NECK] = m[5] - chest;
        t[HEAD] = m[6] - m[5];
        t[JAW] = -m[7].max(-0.04);
        t[EAR] = m[8];
        t[FAR_EAR] = m[8] * 0.85 + 0.12 * self.moods[6].v.clamp(-2.0, 2.0);
        for i in 0..4 {
            let (j, l) = (LEGS[i], &self.legs[i]);
            let foot = self.local(l.foot);
            if i < 2 {
                let d = foot - blade;
                let way = d.x.atan2(-d.y);
                let slant = chest * 0.45 + b.slant[0] + 0.42 * way.clamp(-1.5, 2.2);
                let shoulder = blade + down(slant) * b.fore[0];
                let toe = heel(shoulder, foot, b.fore[3], b.fore[1] + b.fore[2], l.toe);
                let ankle = foot - down(toe) * b.fore[3];
                let [up, low] = reach(shoulder, ankle, b.fore[1], b.fore[2], 1.0);
                t[j] = slant - chest;
                t[j + 1] = up - slant;
                t[j + 2] = low;
                t[j + 3] = toe - up - low;
                t[j + 4] = l.sole - toe;
            } else {
                let toe = heel(hip, foot, b.hind[2], b.hind[0] + b.hind[1], l.toe);
                let ankle = foot - down(toe) * b.hind[2];
                let [up, low] = reach(hip, ankle, b.hind[0], b.hind[1], -1.0);
                t[j] = up - rump;
                t[j + 1] = low;
                t[j + 2] = toe - up - low;
                t[j + 3] = l.sole - toe;
            }
        }
        self.turns = t;
        let at = self.world(waist);
        // Who has fallen leans back a little, like a card that nobody holds.
        let lean = Place::new(v3(0.0, -waist.y, 0.0), Quat::about(v3(1.0, 0.0, 0.0), -self.tip.x), 1.0) * Place::new(v3(0.0, waist.y, 0.0), Quat::default(), 1.0);
        self.root = stand(v3(at.x, at.y, self.z), self.side.x, self.size, 0.0) * lean;
    }
}

// ============================================================================
// The whole animal
// ============================================================================

/// What a kind has to know to choose its pose.
pub struct Now {
    pub deed: Deed,
    /// Seconds since it was told to do that, and since the story began.
    pub since: f32,
    pub time: f32,
    /// In and out, from -1 to 1.
    pub breath: f32,
    /// Something it has in mind right now, another one every few seconds; all from -1 to 1.
    pub whim: [f32; 4],
    pub seed: f32,
}

impl Now {
    /// A small restlessness that never repeats, from -1 to 1. `n`: which one, `pace`: how often per second.
    pub fn drift(&self, n: f32, pace: f32) -> f32 {
        noise1(self.time * pace + self.seed + n * 37.7)
    }
}

/// What makes a kind its own.
pub trait Nature {
    /// How it holds itself right now.
    fn pose(&mut self, now: &Now, walk: &Walker) -> Pose;
    /// Something new begins.
    fn begin(&mut self, _deed: Deed, _walk: &mut Walker, _rng: &mut Rng) {}
    /// Something happens in the middle of a deed, for example the way back after a blow.
    fn act(&mut self, _now: &Now, _walk: &mut Walker) {}
    /// Seconds that a blow, a hit and a roar last.
    fn lasts(&self) -> [f32; 3];
    /// Where the hair wants to be: a direction seen from its joint, and how strongly.
    fn comb(&mut self, _now: &Now, _walk: &Walker, _hair: &mut [Strand]) {}
}

/// Lies on its side with all legs stretched out.
pub fn fallen(t: f32, b: &Build) -> Pose {
    let soft = smoothstep(0.1, 0.5, t);
    let (a, h) = (b.fore.iter().sum::<f32>(), b.hind.iter().sum::<f32>());
    // As far below the body as when it stood: the feet slide away over the ground and never leave it.
    let (low, back) = (b.sole - b.blade.y, b.sole - b.hip.y);
    Pose {
        ahead: 0.12 * b.hip.y * soft,
        neck: -0.30 - 1.10 * soft,
        head: 0.25 - 0.40 * soft,
        jaw: 0.45,
        ears: 0.6,
        arch: 0.10,
        paws: [vec2(a * 0.62, low), vec2(a * 0.40, low), vec2(-h * 0.50, back), vec2(-h * 0.20, back)].map(|p| Some(p).filter(|_| t > 0.07)),
        brisk: 2.3,
        damp: 0.42,
        ..Pose::default()
    }
}

/// Hair, a tail or a piece of cloth that hangs from a joint.
pub struct Strand {
    pub tail: Tail,
    pub joint: usize,
    /// Its root, seen from the joint.
    pub at: Vec2,
    pub rest: Vec2,
    pub stiff: f32,
    /// Its end is tied to this joint, such as a rein: then it hangs in a bow between the two.
    pub tied: Option<(usize, Vec2)>,
    bow: [Spring; 2],
}

impl Strand {
    pub fn new(model: Arc<Model>, joint: usize, at: Vec2, long: f32, points: usize, wide: [f32; 3], z: f32) -> Self {
        Self { tail: Tail::new(model, Vec2::ZERO, long, points, wide, z), joint, at, rest: vec2(-1.0, 0.0), stiff: 0.0, tied: None, bow: Default::default() }
    }

    pub fn step(&mut self, dt: f32, places: &[Place], wind: f32, time: f32) {
        let Some(p) = places.get(self.joint) else { return };
        let root = p.point(v3(self.at.x, self.at.y, 0.0));
        let root = vec2(root.x, root.y);
        if let Some((joint, at)) = self.tied {
            let end = places.get(joint).map_or(v3(root.x, root.y, 0.0), |p| p.point(v3(at.x, at.y, 0.0)));
            self.hang(dt, root, vec2(end.x, end.y), wind);
            return;
        }
        let m = p.0;
        let way = vec2(m[0][0] * self.rest.x + m[0][1] * self.rest.y, m[1][0] * self.rest.x + m[1][1] * self.rest.y);
        self.tail.pull.rest = way.normalized();
        self.tail.pull.stiff = self.stiff;
        self.tail.step(dt, root, vec2(-wind * 1.6, 0.25), time);
    }

    /// Between two ends: what is too long sags, and it swings after every step.
    fn hang(&mut self, dt: f32, from: Vec2, to: Vec2, wind: f32) {
        let p = &mut self.tail.chain.p;
        let last = p.len() - 1;
        let long = self.tail.chain.link * last as f32;
        let sag = (0.375 * long * (long - (to - from).length())).max(0.0).sqrt();
        let moved = (from + to) * 0.5 - (p[0] + p[last]) * 0.5;
        for (s, (goal, by)) in self.bow.iter_mut().zip([(-0.10 * wind * sag, moved.x), (-sag, moved.y)]) {
            // The middle is lazy: it stays where it was when the ends move away.
            s.x = (s.x - 0.35 * by).clamp(-long * 0.6, long * 0.6);
            s.step(goal, 2.2, 0.35, dt);
        }
        let bow = vec2(self.bow[0].x, self.bow[1].x);
        for (i, p) in p.iter_mut().enumerate() {
            let t = i as f32 / last as f32;
            *p = from + (to - from) * t + bow * (4.0 * t * (1.0 - t));
        }
    }

    /// The hair goes along with the half it hangs from.
    pub fn draw(&self, film: &mut Film, z: f32, size: f32, tone: &Tone, cut: Option<&Cut>) {
        let p = &self.tail.chain.p;
        let half = cut.map(|c| c.half(if (p[0] - c.at).dot(c.across) > 0.0 { 1.0 } else { -1.0 }));
        let (n, w) = ((p.len() - 1).max(1) as f32, self.tail.wide);
        let points: Vec<[f32; 4]> = p
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let t = i as f32 / n;
                let q = v3(p.x, p.y, z + self.tail.z * size);
                let q = half.map_or(q, |h| h.point(q));
                [q.x, q.y, q.z, size * if t < 0.5 { lerp(w[0], w[1], t * 2.0) } else { lerp(w[1], w[2], t * 2.0 - 1.0) }]
            })
            .collect();
        film.chain(&self.tail.model, &points, 0.0, tone);
    }
}

/// A four-legged animal: its paper, its walk and its nature.
pub struct Fourfoot {
    pub body: Body,
    pub walk: Walker,
    pub nature: Box<dyn Nature + Send>,
    pub hair: Vec<Strand>,
    /// Half its width and its height at size 1, and where its mouth and somebody on its back are.
    pub room: [f32; 2],
    pub muzzle: Vec2,
    pub seat: Option<Vec2>,
    /// Breaths per second when it rests.
    pub lungs: f32,
    pub tint: [f32; 3],
    places: Vec<Place>,
    deed: Deed,
    since: f32,
    fresh: bool,
    landed: bool,
    breath: f32,
    tired: f32,
    whim: [f32; 4],
    bored: f32,
    /// How much its eyes shine.
    awake: f32,
    seed: f32,
}

/// So long after the word it strikes.
const HIT: f32 = 0.11;

impl Fourfoot {
    pub fn new(body: Body, walk: Walker, nature: Box<dyn Nature + Send>, rng: &mut Rng) -> Self {
        Self {
            body,
            walk,
            nature,
            hair: Vec::new(),
            room: [0.9, 1.1],
            muzzle: vec2(0.3, 0.0),
            seat: None,
            lungs: 0.35,
            tint: [1.0; 3],
            places: Vec::new(),
            deed: Deed::Stand,
            since: 0.0,
            fresh: false,
            landed: false,
            breath: rng.unit() * 6.0,
            tired: 0.0,
            whim: [0.0; 4],
            bored: 0.5,
            awake: 1.0,
            seed: rng.range(0.0, 900.0),
        }
    }
}

impl Beast for Fourfoot {
    fn at(&self) -> Vec2 {
        self.walk.at
    }

    fn put(&mut self, at: Vec2) {
        self.walk.put(at);
    }

    fn face(&mut self, side: f32) {
        self.walk.face(side);
    }

    fn depth(&mut self, z: f32) {
        self.walk.z = z;
    }

    fn size(&self) -> [f32; 2] {
        self.room.map(|v| v * self.walk.size)
    }

    fn tell(&mut self, deed: Deed) {
        // Told the same again it goes on with it, only a new hit hurts anew.
        let same = std::mem::discriminant(&deed) == std::mem::discriminant(&self.deed);
        self.deed = deed;
        if !same || deed == Deed::Hurt && self.since > 0.15 {
            self.since = 0.0;
            self.fresh = true;
        }
    }

    fn deed(&self) -> Deed {
        self.deed
    }

    fn landed(&self) -> bool {
        self.landed
    }

    fn mouth(&self) -> Vec2 {
        let Some(p) = self.places.get(HEAD) else { return self.walk.at + vec2(0.0, self.size()[1] * 0.8) };
        let m = p.point(v3(self.muzzle.x, self.muzzle.y, 0.0));
        vec2(m.x, m.y)
    }

    fn saddle(&self) -> Option<(Vec2, f32)> {
        let (seat, p) = (self.seat?, self.places.get(CHEST)?);
        let s = p.point(v3(seat.x, seat.y, 0.0));
        Some((vec2(s.x, s.y), self.walk.tilt()))
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        if s.dt <= 0.0 {
            return;
        }
        let before = self.since;
        self.since += s.dt;
        let last = self.nature.lasts();
        let end = match self.deed {
            Deed::Blow => last[0],
            Deed::Hurt => last[1],
            Deed::Roar => last[2],
            _ => f32::MAX,
        };
        if self.since > end && !self.walk.hops() {
            self.tell(Deed::Stand);
        }
        self.landed = self.deed == Deed::Blow && before < HIT && self.since >= HIT;
        if self.fresh {
            self.fresh = false;
            self.walk.fall(self.deed == Deed::Fall);
            self.nature.begin(self.deed, &mut self.walk, rng);
        }
        // Whoever has run is out of breath.
        let pace = self.walk.gait();
        ease(&mut self.tired, (pace * 0.33).min(1.0), if pace > 1.0 { 2.5 } else { 6.0 }, s.dt);
        let still = f32::from(u8::from(self.deed != Deed::Fall));
        ease(&mut self.awake, still, 0.55, s.dt);
        self.breath = (self.breath + s.dt * TAU * self.lungs * (1.0 + 3.2 * self.tired + 0.35 * noise1(s.time * 0.4 + self.seed)) * still).rem_euclid(TAU * 64.0);
        self.bored -= s.dt;
        if self.bored < 0.0 {
            self.bored = rng.range(0.9, 3.6);
            self.whim = std::array::from_fn(|_| rng.signed());
        }
        let go = match self.deed {
            Deed::Go { to, pace } => Some((to, pace)),
            Deed::Fly { to, pace } => Some((to.x, pace)),
            _ => None,
        };
        let now = Now { deed: self.deed, since: self.since, time: s.time, breath: self.breath.sin() * (1.0 + 0.8 * self.tired), whim: self.whim, seed: self.seed };
        self.nature.act(&now, &mut self.walk);
        let pose = self.nature.pose(&now, &self.walk);
        self.walk.step(s.dt, s.land, go, &pose, rng);
        self.places = self.walk.places(&self.body);
        self.nature.comb(&now, &self.walk, &mut self.hair);
        for h in &mut self.hair {
            h.step(s.dt, &self.places, s.wind, s.time);
        }
    }

    fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>) {
        let t = self.tint;
        let tone = Tone { tint: [tone.tint[0] * t[0], tone.tint[1] * t[1], tone.tint[2] * t[2]], seed: tone.seed + (self.seed * 0.013).fract(), glow: tone.glow * self.awake, ..*tone };
        self.body.draw(film, &self.places, &tone, cut);
        for h in &self.hair {
            h.draw(film, self.walk.z, self.walk.size, &tone, cut);
        }
    }
}

// ============================================================================
// Fur and bones
// ============================================================================

/// Hair along a line with two ends, on its right side: one sharp lock after the other, `size` apart and
/// `deep` long, all of them combed to `comb`.
pub fn locks(l: &[Vec2], size: f32, deep: f32, comb: Vec2, rng: &mut Rng) -> Line {
    let long: f32 = l.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let at = |mut s: f32| {
        for w in l.windows(2) {
            let k = (w[1] - w[0]).length();
            if s <= k {
                return w[0] + (w[1] - w[0]) * (s / k.max(1e-5));
            }
            s -= k;
        }
        l[l.len() - 1]
    };
    let n = (long / size).round().clamp(1.0, 120.0) as usize;
    let mut marks: Vec<f32> = (0..=n).map(|i| i as f32 / n as f32 * long).collect();
    for m in marks.iter_mut().take(n).skip(1) {
        *m += rng.signed() * size * 0.28;
    }
    let mut out = Line::with_capacity(n * 3 + 1);
    for w in marks.windows(2) {
        let (a, b) = (at(w[0]), at(w[1]));
        let way = (b - a).normalized();
        let side = vec2(way.y, -way.x);
        let tip = (a + b) * 0.5 + side * (deep * rng.range(0.55, 1.25)) + comb * rng.range(0.7, 1.3);
        // Bent like a claw: its belly is on the side it is combed to.
        out.push(a);
        if comb.x * way.x + comb.y * way.y >= 0.0 {
            out.extend([a + (tip - a) * 0.52 + side * (deep * 0.16), tip]);
        } else {
            out.extend([tip, b + (tip - b) * 0.52 + side * (deep * 0.16)]);
        }
    }
    out.push(l[l.len() - 1]);
    out
}

/// Rows of fur that lie on each other. `top` and `low` are the back and the belly, both from the left to
/// the right and with as many points. Every row reaches from the back down to its share of the way.
pub fn coat(d: &mut Desk, top: &[Vec2], low: &[Vec2], rows: &[(f32, Paint)], step: f32, hair: f32, rng: &mut Rng) {
    let (top, low) = (curve(top, 3), curve(low, 3));
    for (i, (share, paint)) in rows.iter().enumerate() {
        let edge: Line = top.iter().zip(&low).map(|(t, l)| *t + (*l - *t) * *share).collect();
        let mut line = locks(&edge, hair * 0.62, hair, vec2(-hair * 0.75, 0.0), rng);
        let back: Line = top.iter().rev().map(|p| *p - vec2(0.0, 0.10 * hair * i as f32)).collect();
        line.extend(locks(&back, hair * 0.8, hair * 0.42, vec2(-hair * 0.7, 0.0), rng));
        d.lay(&line, step * i as f32, *paint);
    }
}

/// A closed sheet that runs against the clock; its edge is fur from point `from` to point `to`.
pub fn shaggy(l: &[Vec2], from: usize, to: usize, size: f32, deep: f32, comb: Vec2, rng: &mut Rng) -> Line {
    let mut out: Line = l[..from].to_vec();
    out.extend(locks(&l[from..=to], size, deep, comb, rng));
    out.extend_from_slice(&l[to + 1..]);
    out
}

/// One part of a leg, cut like [`limb`](crate::tale::saga::paper::limb). With fur it gets rows of locks
/// that hang over each other, without it a smaller sheet on top where the light falls.
pub fn bone(mut l: Line, base: Paint, top: Paint, fur: f32, edge: f32, rng: &mut Rng) -> Arc<Model> {
    // Now it runs down at the back and up again at the front.
    l.reverse();
    let mut d = Desk::new(edge);
    if fur <= 0.0 || l.len() < 9 {
        d.lay(&l, 0.0, base.tilt(-0.12, -0.06));
        let wide = l.iter().map(|p| p.x.abs()).fold(0.0, f32::max);
        let inner: Line = l.iter().map(|p| vec2(p.x * 0.60 + wide * 0.16, p.y * 0.87)).collect();
        d.lay(&inner, edge * 1.9, top.tilt(0.20, 0.20));
        return d.done();
    }
    let comb = vec2(-0.20, -0.75) * fur;
    d.lay(&shaggy(&l, 0, 2, fur * 0.85, fur * 0.75, comb, rng), 0.0, base.tilt(-0.12, -0.06));
    // Where its back and its front are at a height.
    let across = |line: &[Vec2], y: f32| {
        let w = line.windows(2).find(|w| w[1].y <= y).unwrap_or(&line[line.len() - 2..]);
        lerp(w[0].x, w[1].x, ((w[0].y - y) / (w[0].y - w[1].y).max(1e-4)).clamp(0.0, 1.0))
    };
    let (back, front) = ([l[8], l[0], l[1], l[2]], [l[6], l[5], l[4]]);
    let (long, wide) = (-l[3].y, (l[5].x - l[1].x).max(1e-3));
    let rows = if wide > 0.16 { 5 } else { 3 };
    let hems: Line = (0..rows).map(|i| lerp(0.88, 0.05, (i as f32 + rng.signed() * 0.10) / (rows - 1) as f32)).map(|k| vec2(k, -long * k)).collect();
    for (i, low) in hems.iter().map(|h| h.y).enumerate() {
        let slim = 0.94 - 0.03 * i as f32;
        let (a, b) = (vec2(across(&back, low) * slim, low), vec2(across(&front, low) * slim, low * 0.92));
        // The hem sags in the middle and is made of locks.
        let hem = [a, vec2((a.x + b.x) * 0.5, low - 0.10 * wide), b];
        let mut row = locks(&hem, fur * 0.62, fur * 0.55, comb * 0.75, rng);
        if let Some(next) = hems.get(i + 1) {
            // Its upper edge is hidden under the next row.
            let top = (next.y + 0.16 * long).min(l[8].y * 0.8);
            for y in [lerp(low, top, 0.5), top] {
                row.push(vec2(across(&front, y) * slim, y));
            }
            for y in [top, lerp(low, top, 0.5)] {
                row.push(vec2(across(&back, y) * slim, y));
            }
        } else {
            row.extend(locks(&[l[6] * slim, l[7] * slim, l[8] * slim, l[0] * slim], fur * 0.60, fur * 0.40, vec2(-0.55, 0.10) * fur, rng));
        }
        let paint = if i % 2 == 0 { top.shade(0.02 * i as f32) } else { base.shade(0.05 + 0.02 * i as f32) };
        d.lay(&row, edge * (1.7 + 1.5 * i as f32), paint.tilt(0.12 - 0.06 * i as f32, 0.08 + 0.07 * i as f32));
    }
    d.done()
}

// ============================================================================
// What every beast has to stand
// ============================================================================

/// Trials for the tests of all kinds.
#[cfg(test)]
pub mod trial {
    use super::*;
    use crate::tale::saga::air::{Hues, Scheme};
    use crate::tale::saga::land::{Country, Season, Site};

    const SCHEMES: [Scheme; 9] = [Scheme::Ember, Scheme::Blood, Scheme::Violet, Scheme::Rust, Scheme::Frost, Scheme::Gilded, Scheme::Wild, Scheme::Moss, Scheme::Bone];
    const DT: f32 = 1.0 / 60.0;

    pub fn hues() -> Hues {
        Scheme::Rust.hues()
    }

    pub fn road(slope: f32) -> (Land, Rng) {
        let mut rng = Rng::new(0.37, 5);
        let mut land = Land::new(&mut rng, Country { site: Site::Field, season: Season::Summer, scheme: Scheme::Rust, slope }, -40.0);
        land.cut(&mut rng, 90.0);
        (land, rng)
    }

    /// `long` seconds; `look` sees every step.
    pub fn run(b: &mut dyn Beast, land: &Land, rng: &mut Rng, time: &mut f32, long: f32, mut look: impl FnMut(&dyn Beast)) {
        for _ in 0..(long / DT) as usize {
            *time += DT;
            b.step(&Scene { dt: DT, time: *time, audio: &crate::progress_bar::audio::BarAudio::default(), land, wind: 0.5 }, rng);
            look(b);
        }
    }

    /// Cuts one for every scheme. Its paper is whole, there is not too much of it, and all of it stays
    /// near the plane the beast walks in.
    pub fn paper(name: &str, cut: impl Fn(&Hues, &mut Rng) -> Vec<(f32, Arc<Model>)>) {
        for (i, scheme) in SCHEMES.into_iter().enumerate() {
            let sheets = cut(&scheme.hues(), &mut Rng::new(0.1 * i as f32, 3));
            let all: usize = sheets.iter().map(|(_, m)| m.corners.len()).sum();
            assert!((300..30_000).contains(&all), "{name}, {scheme:?}: {all} corners");
            for (z, m) in &sheets {
                assert!(!m.triangles.is_empty() && m.corners.len() <= 6000, "{name}, {scheme:?}: {} corners in one part", m.corners.len());
                assert!(m.triangles.iter().all(|t| (*t as usize) < m.corners.len()), "{name}, {scheme:?}");
                for c in &m.corners {
                    assert!(c.at.iter().all(|v| v.is_finite()) && (z + c.at[2]).abs() <= 0.36, "{name}, {scheme:?}: {:?} at {z}", c.at);
                }
            }
        }
    }

    /// All paper of a four-legged animal.
    pub fn sheets(f: &Fourfoot) -> Vec<(f32, Arc<Model>)> {
        let hair = f.hair.iter().map(|h| (h.tail.z, Arc::clone(&h.tail.model)));
        f.body.sheets.iter().map(|s| (s.z, Arc::clone(&s.model))).chain(hair).collect()
    }

    /// Does everything it can on a steep road: it never jumps from one place to another, every blow
    /// lands once, and all that is drawn has a place.
    pub fn deeds(name: &str, b: &mut dyn Beast) {
        let (land, mut rng) = road(0.3);
        let mut time = 0.0;
        b.put(vec2(0.0, land.y(0.0)));
        let far = vec2(14.0, land.y(14.0) + 3.0);
        for (deed, long) in [
            (Deed::Stand, 0.6),
            (Deed::Go { to: 3.0, pace: 2.0 }, 1.2),
            (Deed::Go { to: 12.0, pace: 8.0 }, 1.4),
            (Deed::WindUp, 0.8),
            (Deed::Blow, 1.6),
            (Deed::Hurt, 0.9),
            (Deed::Roar, 2.3),
            (Deed::Rest, 1.6),
            (Deed::Fly { to: far, pace: 4.0 }, 1.6),
            (Deed::Breathe { at: vec2(18.0, 1.0) }, 1.0),
            (Deed::Fall, 2.2),
        ] {
            for side in [1.0, -1.0] {
                if deed == Deed::Fall && side < 0.0 {
                    break;
                }
                b.face(side);
                b.tell(Deed::Stand);
                b.tell(deed);
                let (mut hits, mut last) = (0, b.at());
                run(b, &land, &mut rng, &mut time, long, |b| {
                    hits += usize::from(b.landed());
                    let (at, mouth) = (b.at(), b.mouth());
                    assert!((at - last).length() < 0.35, "{name} jumps from {last:?} to {at:?} during {deed:?}");
                    assert!((mouth - at).length() < 4.0, "{name} has lost its head during {deed:?}: {mouth:?}");
                    assert!((0.0..=1.0).contains(&b.breath()));
                    last = at;
                });
                assert_eq!(hits, usize::from(deed == Deed::Blow), "{name}: hits during {deed:?}");
                let mut film = Film::default();
                b.draw(&mut film, &Tone::default(), None);
                b.draw(&mut film, &Tone::default(), Some(&Cut { at: b.at(), across: vec2(0.6, 0.8), since: 0.2, push: vec2(1.0, 0.0) }));
                assert!(film.rows.iter().flatten().all(|v| v.is_finite()), "{name} during {deed:?}");
            }
        }
        assert_eq!(b.deed(), Deed::Fall, "{name} got up again");
    }

    /// From a slow walk to a gallop, on even and on steep ground: a foot that carries does not move,
    /// and the leg that was drawn ends at that foot.
    pub fn steps(name: &str, cut: impl Fn() -> Fourfoot) {
        for (slope, pace) in [(0.0, 0.7), (0.0, 1.5), (0.0, 3.2), (0.0, 9.0), (0.35, 2.0)] {
            let (land, mut rng) = road(slope);
            let mut a = cut();
            let from = -20.0;
            a.put(vec2(from, land.y(from)));
            a.tell(Deed::Go { to: 1e4, pace });
            let (mut time, mut air, mut least, mut beside) = (0.0, 0, 4, 0.0_f32);
            for i in 0..300 {
                let old = a.walk.legs;
                run(&mut a, &land, &mut rng, &mut time, DT * 1.5, |_| {});
                let down = |l: &[Leg; 4], n: usize| l[n].down();
                let carry = (0..4).filter(|n| down(&a.walk.legs, *n)).count();
                air += usize::from(carry == 0);
                if i > 60 {
                    least = least.min(carry);
                }
                for n in (0..4).filter(|n| i > 0 && down(&old, *n) && down(&a.walk.legs, *n) && a.walk.legs[*n].phase > old[*n].phase) {
                    let foot = a.walk.legs[n].foot;
                    assert!((foot - old[n].foot).length() < 1e-3, "{name}: foot {n} slides at {pace} m/s");
                    let paw = a.places[LEGS[n] + if n < 2 { 4 } else { 3 }].point(v3(0.0, 0.0, 0.0));
                    if i > 60 {
                        beside = beside.max((vec2(paw.x, paw.y) - foot).length() / a.walk.size);
                    }
                }
            }
            let way = a.at().x - from;
            assert!(way > pace * 3.6 && way < pace * 5.2, "{name} went {way} m at {pace} m/s");
            assert!(beside < 0.05, "{name}: a leg ends {beside} m beside its foot at {pace} m/s");
            let gait = a.walk.gait();
            // On steep ground one of them may have to reach further.
            assert!(gait > 1.2 || least > usize::from(slope < 0.2), "{name}: only {least} feet carry at {pace} m/s");
            assert!(gait < 2.9 || air > 5, "{name}: {air} moments in the air at {pace} m/s");
        }
    }
}
