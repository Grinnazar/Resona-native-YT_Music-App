//! Somebody on two legs: the hero, and everybody he meets. Feet that carry stay where they are on the
//! road, a blow waits for its moment, cloth flies behind.

use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::arms::Arm;
use super::dress::{self, Dress, Suit, at};
use super::film::{Film, Place, Quat, Tone, v3};
use super::paper::Model;
use super::poses::{self, Blow, Grip, HIP, Pose, SHIN, THIGH, Work, ankle, blow};
use super::puppet::{Cut, Scene, Tail, reach, stand};
use crate::progress_bar::scene::rng::{Rng, Spring, ease, hash, lerp, noise1, smoothstep};

/// Poses somebody keeps until told otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Still {
    Kneel,
    Sit,
    /// Sits on the ground with crossed legs.
    Rest,
    Cheer,
    Give,
    Shrug,
    /// Head and arms hang down.
    Hang,
    /// Holds something over his head.
    Lift,
    /// Looks into the distance.
    Gaze,
    Block,
    Down,
    Prone,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Act {
    /// Goes where he was told to go, or stands.
    Free,
    /// The same, but ready for a fight.
    Guard,
    /// Holds a blow back until [`Person::strike`].
    Ready(Blow),
    Strike(Blow),
    Keep(Still),
    Hurt,
    /// Thrown through the air, lands on his back. Metres per second, sideways and up.
    Fling { by: f32, up: f32 },
    /// Falls on his knees and then on his face.
    Drop,
    GetUp,
    /// Rolls on the ground.
    Roll { pace: f32 },
    /// Jumps to a place on the road, this high.
    Leap { to: f32, high: f32 },
    /// Jumps high and comes down with his weapon at this place and height after this time.
    Dive { to: f32, top: f32, long: f32 },
    /// Something he does again and again, in the beat.
    Work(Work),
    Eat,
    /// Up a wall to this height, metres per second.
    Climb { to: f32, pace: f32 },
    /// Throws his head around to the music.
    Bang,
    Wave,
    /// Sits on something that carries him, see [`Person::carry`].
    Ride,
}

/// Length of [`Person::twirl`] in seconds.
const TWIRL: f32 = 0.42;

struct Mark {
    base: Vec2,
    tip: Vec2,
    age: f32,
}

pub struct Person {
    pub dress: Dress,
    suit: Suit,
    pub size: f32,
    pub at: Vec2,
    /// How far in front of the middle of the road.
    pub z: f32,
    /// Metres per second, to the right.
    pub speed: f32,
    goal: Option<(f32, f32)>,
    pub facing: f32,
    side: Spring,
    phase: f32,
    act: Act,
    pub since: f32,
    before: Pose,
    fade: f32,
    pose: Pose,
    places: Vec<Place>,
    tails: Vec<Tail>,
    flaps: [Spring; 2],
    nod: Spring,
    pads: [f32; 2],
    landed: bool,
    marks: VecDeque<Mark>,
    /// Weapon in his hand, or on his back.
    pub armed: bool,
    /// Something in the other hand that he always shows, such as a torch.
    lamp: bool,
    pub look: Option<Vec2>,
    /// Out of breath.
    pub tired: f32,
    /// White flash after a hit.
    pub flash: f32,
    /// 1 stands upright, 0 lies folded on the ground like a card.
    pub fold: Spring,
    pub up: bool,
    /// Turns around once like a card on a thread: seconds that are left of it.
    twirl: f32,
    /// Strikes while he runs, without stopping for it.
    pub drive: bool,
    /// Falls into a gorge: his way in metres per second.
    pub drop: Option<Vec2>,
    /// Height above the road, and how fast it changes.
    pub air: f32,
    fall: f32,
    tilt: f32,
    from: f32,
    swing: f32,
    beat: f32,
    time: f32,
    seed: f32,
    /// How he runs when he is not in a hurry: a little different for everybody.
    own: f32,
}

fn dir(a: f32) -> Vec2 {
    vec2(a.sin(), -a.cos())
}

fn turn(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    vec2(v.x * c - v.y * s, v.x * s + v.y * c)
}

/// The shorter way from one angle to another.
fn swing_to(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a + PI).rem_euclid(2.0 * PI) * k - PI * k
}

impl Person {
    pub fn new(dress: Dress, size: f32, at: Vec2) -> Self {
        let suit = dress.cut();
        let seed = dress.seed * 97.0;
        let mut p = Self {
            size,
            at,
            z: 0.0,
            speed: 0.0,
            goal: None,
            facing: 1.0,
            side: Spring { x: 1.0, v: 0.0 },
            phase: hash((seed * 131.0) as i32).fract(),
            act: Act::Free,
            since: 0.0,
            before: poses::EASE,
            fade: 0.0,
            pose: poses::EASE,
            places: Vec::new(),
            tails: Vec::new(),
            flaps: [Spring::default(); 2],
            nod: Spring::default(),
            pads: [0.0; 2],
            landed: false,
            marks: VecDeque::new(),
            armed: false,
            lamp: false,
            look: None,
            tired: 0.0,
            flash: 0.0,
            fold: Spring { x: 1.0, v: 0.0 },
            up: true,
            twirl: 0.0,
            drive: false,
            drop: None,
            air: 0.0,
            fall: 0.0,
            tilt: 0.0,
            from: at.x,
            swing: 9.0,
            beat: 0.0,
            time: hash((seed * 57.0) as i32) * 40.0,
            seed,
            own: hash((seed * 313.0) as i32),
            suit,
            dress,
        };
        p.settle();
        p.hang();
        p
    }

    /// What does not change until he wears something else.
    fn settle(&mut self) {
        self.lamp = matches!(self.dress.off, Arm::Torch | Arm::Lantern | Arm::Mug | Arm::Meat | Arm::Flowers | Arm::Purse);
        self.places = self.suit.body.places(&self.root(), &[0.0; at::ALL]);
    }

    fn hang(&mut self) {
        let size = self.size;
        let places = &self.places;
        self.tails = self
            .suit
            .flying
            .iter()
            .map(|f| {
                let p = places[f.joint].point(v3(f.at.x, f.at.y, 0.0));
                let mut t = Tail::new(Arc::clone(&f.model), vec2(p.x, p.y), f.long * size, f.points, f.wide, f.z);
                t.pull.gravity = -8.0 - 7.0 * f.heavy;
                t.pull.drag = 4.6 / f.heavy.max(0.4);
                t.pull.flutter = 0.55;
                t
            })
            .collect();
    }

    /// Changes his clothes.
    pub fn wear(&mut self, dress: Dress) {
        let old: Vec<Tail> = std::mem::take(&mut self.tails);
        self.suit = dress.cut();
        self.dress = dress;
        self.settle();
        self.pose_now(None);
        self.hang();
        // Cloth he wore before keeps flying the way it did.
        for (new, old) in self.tails.iter_mut().zip(old) {
            if new.chain.p.len() == old.chain.p.len() {
                new.chain = old.chain;
            }
        }
    }

    pub fn grip(&self) -> Grip {
        self.suit.grip
    }

    pub fn doing(&self) -> Act {
        self.act
    }

    /// Something is still going on that should not be interrupted.
    pub fn busy(&self) -> bool {
        match self.act {
            Act::Strike(b) => self.since < blow(b, false).end,
            Act::Hurt => self.since < 0.40,
            Act::Fling { .. } | Act::Roll { .. } | Act::Leap { .. } | Act::Dive { .. } | Act::GetUp => true,
            Act::Climb { to, .. } => self.at.y < to,
            _ => false,
        }
    }

    pub fn act(&mut self, act: Act) {
        if act == self.act && matches!(act, Act::Free | Act::Guard | Act::Keep(_) | Act::Work(_) | Act::Eat | Act::Bang | Act::Ride | Act::Wave) {
            return;
        }
        self.fade = match act {
            Act::Strike(_) => 0.02,
            Act::Hurt | Act::Fling { .. } => 0.06,
            Act::Leap { .. } | Act::Roll { .. } | Act::Dive { .. } => 0.09,
            Act::Ready(_) => 0.16,
            Act::Keep(_) | Act::Eat => 0.42,
            _ => 0.22,
        };
        self.before = self.pose;
        self.act = act;
        self.since = 0.0;
        match act {
            Act::Fling { up, .. } => self.fall = up,
            Act::Leap { .. } | Act::Dive { .. } => self.from = self.at.x,
            Act::Work(_) => self.swing = 0.45,
            _ => {}
        }
    }

    /// Runs to a place on the road. Whatever he was doing ends.
    pub fn go(&mut self, to: f32, pace: f32) {
        self.goal = Some((to, pace));
        if !matches!(self.act, Act::Free | Act::Guard) {
            self.act(Act::Free);
        }
    }

    pub fn halt(&mut self) {
        self.goal = None;
    }

    /// Shows himself from all sides, for example in new clothes.
    pub fn twirl(&mut self) {
        self.twirl = TWIRL;
    }

    /// How far his weapon reaches.
    pub fn reach(&self) -> f32 {
        self.size * if self.armed { 0.75 + 0.62 * self.suit.reach } else { 0.95 }
    }

    /// Lets the blow go that he held back.
    pub fn strike(&mut self) {
        if let Act::Ready(b) = self.act {
            self.act(Act::Strike(b));
        }
    }

    /// True in the one step in which a blow, a hammer or an arrow hits or leaves.
    pub fn landed(&self) -> bool {
        self.landed
    }

    /// Climbs faster or slower than before.
    pub fn climb_at(&mut self, pace: f32) {
        if let Act::Climb { to, .. } = self.act {
            self.act = Act::Climb { to, pace };
        }
    }

    /// Something else carries him: he sits at this place, tilted like it.
    pub fn carry(&mut self, seat: Vec2, tilt: f32) {
        self.at = seat - vec2(0.0, (HIP - 0.06) * self.size);
        self.tilt = tilt;
    }

    fn root(&self) -> Place {
        let p = stand(v3(self.at.x, self.at.y + self.air, self.z), self.side.x, self.size, 0.0);
        if self.fold.x > 0.999 {
            return p;
        }
        // Folded down to the front, as in a pop-up book.
        let q = Quat::about(v3(1.0, 0.0, 0.0), (1.0 - self.fold.x.max(0.0)) * -1.5);
        let y = v3(self.at.x, self.at.y + self.air, self.z);
        Place::new(y, q, 1.0) * Place::new(v3(-y.x, -y.y, -y.z), Quat::default(), 1.0) * p
    }

    fn point(&self, joint: usize, p: Vec2) -> Vec2 {
        let q = self.places[joint].point(v3(p.x, p.y, 0.0));
        vec2(q.x, q.y)
    }

    pub fn hand(&self) -> Vec2 {
        self.point(at::HAND, vec2(0.0, -0.06))
    }

    pub fn other_hand(&self) -> Vec2 {
        self.point(at::FAR_HAND, vec2(0.0, -0.06))
    }

    pub fn tip(&self) -> Vec2 {
        self.point(at::WEAPON, vec2(0.0, self.suit.reach))
    }

    pub fn head(&self) -> Vec2 {
        self.point(at::HEAD, vec2(0.03, 0.20))
    }

    pub fn heart(&self) -> Vec2 {
        self.point(at::CHEST, vec2(0.02, 0.28))
    }

    /// The end of a staff, or a torch, if he holds something that shines.
    pub fn flame(&self) -> Option<Vec2> {
        if let (Some(p), true) = (self.suit.fire[1], self.lamp || self.armed) {
            return Some(self.point(at::OFF, p));
        }
        self.suit.fire[0].filter(|_| self.shows_weapon()).map(|p| self.point(at::WEAPON, p))
    }

    pub fn torch(&self) -> Option<Vec2> {
        let burns = self.dress.off == Arm::Torch;
        if burns { self.suit.fire[1].map(|p| self.point(at::OFF, p)) } else if self.dress.weapon == Arm::Torch { self.suit.fire[0].map(|p| self.point(at::WEAPON, p)) } else { None }
    }

    fn shows_weapon(&self) -> bool {
        // A staff helps him walk, and tools are there to be used.
        self.armed || self.grip() == Grip::Staff || matches!(self.act, Act::Work(_)) || matches!(self.dress.weapon, Arm::Pick | Arm::WoodAxe | Arm::SmithHammer | Arm::Mug | Arm::Meat | Arm::Flowers | Arm::Torch | Arm::Stick | Arm::Guitar | Arm::Purse)
    }

    pub fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        let dt = s.dt;
        self.time += dt;
        self.since += dt;
        self.landed = false;
        self.fold.step(f32::from(u8::from(self.up)), 1.5, 0.42, dt);
        ease(&mut self.flash, 0.0, 0.07, dt);
        self.walk(s);
        let last = self.since - dt;
        let crossed = |t: f32| last < t && self.since >= t;
        let mut next = None;
        match self.act {
            Act::Strike(b) => {
                let m = blow(b, false);
                self.landed = crossed(m.hit);
                // The body goes along with the blow.
                let t = self.since / m.end;
                if t < 1.0 {
                    let push = (PI * (t * 1.3).min(1.0)).sin() * m.dash * 2.0 / m.end;
                    self.at.x += push * self.facing * dt * self.size;
                    if m.leap > 0.0 {
                        let u = ((self.since - 0.08) / (m.hit - 0.08)).clamp(0.0, 1.0);
                        self.air = 4.0 * m.leap * u * (1.0 - u);
                    }
                    if b == Blow::Spin {
                        // Once around, like a card on a thread.
                        let u = smoothstep(0.02, 0.34, self.since);
                        self.side = Spring { x: self.facing * (u * 2.0 * PI).cos(), v: 0.0 };
                    }
                } else {
                    self.air = 0.0;
                    next = Some(Act::Guard);
                }
            }
            Act::Hurt if self.since > 0.42 => next = Some(Act::Guard),
            Act::Fling { by, .. } => {
                self.fall -= 13.0 * dt;
                self.air += self.fall * dt;
                if self.air <= 0.0 {
                    self.air = 0.0;
                    if self.fall < -2.2 {
                        self.fall *= -0.28;
                    } else {
                        self.fall = 0.0;
                        next = Some(Act::Keep(Still::Down));
                    }
                }
                self.at.x += by * dt * if self.air > 0.0 { 1.0 } else { 0.4 };
            }
            Act::Roll { pace } => {
                self.at.x += pace * dt;
                if self.since > 0.62 {
                    next = Some(Act::Guard);
                }
            }
            Act::Leap { to, high } => {
                let long = self.leap_time(high);
                let u = (self.since / long).min(1.0);
                self.at.x = lerp(self.from, to, u);
                self.air = 4.0 * high * u * (1.0 - u);
                if u >= 1.0 {
                    self.air = 0.0;
                    self.landed = true;
                    next = Some(if self.armed { Act::Guard } else { Act::Free });
                }
            }
            Act::Dive { to, top, long } => {
                if self.since < long {
                    let u = self.since / long;
                    self.at.x = lerp(self.from, to, u);
                    // Up fast, then down onto it.
                    let high = top + 1.5;
                    self.air = 4.0 * high * u * (1.0 - u) + top * u * u;
                } else {
                    if crossed(long) {
                        self.landed = true;
                        self.fall = 0.0;
                    }
                    self.fall -= 11.0 * dt;
                    self.air += self.fall * dt;
                    self.at.x -= self.facing * 1.6 * dt;
                    if self.air <= 0.0 {
                        self.air = 0.0;
                        next = Some(Act::Guard);
                    }
                }
            }
            Act::GetUp if self.since > 0.75 => next = Some(Act::Guard),
            Act::Climb { to, pace } => {
                let k = 0.55 + 0.9 * (self.phase * 2.0 * PI * 2.0).sin().abs();
                self.at.y = (self.at.y + pace * k * dt).min(to);
                self.phase += pace * k * dt / 1.05;
            }
            Act::Work(_) => self.swing(s, rng),
            _ => {}
        }
        if let Some(v) = &mut self.drop {
            v.y -= 14.0 * dt;
            self.at += *v * dt;
        } else if !matches!(self.act, Act::Climb { .. } | Act::Ride) {
            // On the road; a jump keeps its own height above it.
            let y = s.land.y(self.at.x);
            let k = if self.air > 0.0 { 1.0 - (-dt * 5.0).exp() } else { 1.0 - (-dt * 26.0).exp() };
            self.at.y += (y - self.at.y) * k;
            self.tilt = 0.0;
        }
        if let Some(a) = next {
            self.act(a);
        }
        if self.twirl > 0.0 {
            self.twirl -= dt;
            let u = (1.0 - self.twirl / TWIRL).clamp(0.0, 1.0);
            self.side = Spring { x: self.facing * (u * u * (3.0 - 2.0 * u) * 2.0 * PI).cos(), v: 0.0 };
        } else if !matches!(self.act, Act::Strike(Blow::Spin)) {
            self.side.step(self.facing, 2.8, 0.8, dt);
        }
        ease(&mut self.beat, s.audio.pulse, 0.05, dt);
        self.pose_now(Some(s));
        self.cloth(s);
        self.leave_marks(dt);
    }

    /// Seconds a jump of this height takes.
    fn leap_time(&self, high: f32) -> f32 {
        2.0 * (2.0 * high.max(0.05) / 17.0).sqrt()
    }

    /// Raises an arm or a hammer slowly, and brings it down with the beat.
    fn swing(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        let before = self.swing;
        self.swing += s.dt;
        self.landed = before < 0.085 && self.swing >= 0.085;
        if self.swing > 0.34 && s.audio.kick || self.swing > 1.05 + 0.3 * rng.unit() {
            self.swing = 0.0;
        }
    }

    fn walk(&mut self, s: &Scene<'_>) {
        let dt = s.dt;
        let free = matches!(self.act, Act::Free | Act::Guard);
        let mut want = 0.0;
        if let (Some((to, pace)), true) = (self.goal, free) {
            let left = to - self.at.x;
            // Slows down in time.
            want = pace.min((2.0 * 7.0 * left.abs()).sqrt().max(0.5)) * left.signum();
            if left.abs() < 0.06 + 0.02 * self.speed.abs() {
                self.goal = None;
                want = 0.0;
            } else if self.act == Act::Free || left.abs() > 2.5 {
                self.facing = left.signum();
            }
        }
        let grip = if want == 0.0 { 11.0 } else { 9.0 };
        self.speed += (want - self.speed).clamp(-grip * dt, grip * dt);
        if !free {
            let grip = if self.drive && matches!(self.act, Act::Strike(_)) { 0.8 } else { 14.0 };
            self.speed *= (-dt * grip).exp();
        }
        self.at.x += self.speed * dt;
        let v = self.speed.abs() / self.size;
        if v > 0.12 {
            let g = poses::gait(v);
            let turns = v / g.long;
            // A step wants to come down with the kick drum: it goes a little faster or slower for that.
            if s.audio.kick {
                let off = (self.phase * 2.0 + 0.5).rem_euclid(1.0) - 0.5;
                self.nod.v += -off * 0.55;
            }
            self.nod.v *= (-dt * 6.0).exp();
            let way = self.speed.signum() * self.facing;
            self.phase = (self.phase + way * dt * turns * (1.0 + self.nod.v.clamp(-0.16, 0.16))).rem_euclid(1.0);
        }
        ease(&mut self.tired, smoothstep(3.0, 6.5, v), 2.5, dt);
    }

    /// The pose this act wants right now.
    fn wanted(&self, s: Option<&Scene<'_>>) -> Pose {
        let grip = if self.armed { self.grip() } else { Grip::Fists };
        let long = self.armed && grip == Grip::Long;
        let t = self.since;
        let v = self.speed.abs() / self.size;
        let slope = s.map_or(0.0, |s| s.land.tilt(self.at.x)) * self.facing;
        let steps = || self.walking(v, slope);
        match self.act {
            Act::Free | Act::Guard => {
                let still = if self.act == Act::Guard { poses::guard(grip) } else { self.waiting() };
                let k = smoothstep(0.12, 1.1, v);
                let mut p = if k < 0.01 { still } else { still.mix(&steps(), k) };
                if k > 0.01 && self.act == Act::Guard {
                    // Weapons up while he moves around somebody.
                    let g = poses::guard(grip);
                    let up = 1.0 - smoothstep(3.2, 5.0, v);
                    (p.near, p.far, p.both) = (p.mix(&g, up).near, p.mix(&g, up).far, lerp(p.both, g.both, up));
                }
                if k < 0.99 {
                    poses::breathe(&mut p, self.time, self.tired);
                }
                p
            }
            Act::Ready(b) => {
                let mut p = blow(b, long).ready;
                // Every muscle is tight.
                p.chest += 0.012 * noise1(self.time * 23.0);
                p.near[0] += 0.03 * noise1(self.time * 19.0 + 4.0) + 0.05 * self.beat;
                p.hip[1] -= 0.02 * self.beat;
                p
            }
            Act::Strike(b) => {
                let m = blow(b, long);
                let mut p = poses::play(&m.ready, m.keys, t);
                p.both = m.ready.both;
                p
            }
            Act::Keep(k) => {
                let mut p = match k {
                    Still::Kneel => poses::KNEEL,
                    Still::Sit => poses::SIT,
                    Still::Rest => poses::REST,
                    Still::Cheer => poses::CHEER,
                    Still::Give => poses::GIVE,
                    Still::Shrug => poses::SHRUG,
                    Still::Hang => poses::HANG,
                    Still::Lift => poses::LIFT,
                    Still::Gaze => poses::GAZE,
                    Still::Block => poses::BLOCK,
                    Still::Down => poses::DOWN,
                    Still::Prone => poses::PRONE,
                };
                poses::breathe(&mut p, self.time, self.tired);
                if k == Still::Cheer {
                    // Jumps a little with the beat.
                    p.hip[1] += 0.05 * self.beat - 0.03;
                    p.near[0] += 0.14 * self.beat;
                    p.far[1] -= 0.25 * self.beat;
                    p.chest += 0.05 * self.beat;
                }
                p
            }
            Act::Hurt => poses::HURT.mix(&poses::guard(grip), smoothstep(0.12, 0.42, t)),
            Act::Fling { .. } => {
                let mut p = poses::HURT.mix(&poses::DOWN, smoothstep(0.0, 0.45, t));
                p.near[0] += 0.6 * (t * 9.0).sin() * (1.0 - smoothstep(0.3, 0.7, t));
                p.feet[0][1] += 0.30 * (1.0 - smoothstep(0.35, 0.65, t));
                p
            }
            Act::Drop => {
                let knees = poses::KNEEL.mix(&poses::HANG, 0.25);
                let knees = Pose { feet: poses::KNEEL.feet, hip: poses::KNEEL.hip, ..knees };
                if t < 0.34 { poses::HURT.mix(&knees, smoothstep(0.0, 0.34, t)) } else { knees.mix(&poses::PRONE, smoothstep(0.62, 1.0, t).powi(2)) }
            }
            Act::GetUp => poses::DOWN.mix(&poses::KNEEL, smoothstep(0.0, 0.42, t)).mix(&poses::guard(grip), smoothstep(0.38, 0.75, t)),
            Act::Roll { pace } => {
                let u = (t / 0.62).min(1.0);
                let way = pace.signum() * self.facing;
                let mut p = poses::LAND.mix(&poses::TUCK, smoothstep(0.0, 0.22, u)).mix(&poses::LAND, smoothstep(0.80, 1.0, u));
                p.roll = -way * 2.0 * PI * smoothstep(0.04, 0.92, u);
                p.hip[1] = lerp(p.hip[1], -0.58, (PI * u).sin().max(0.0).sqrt());
                p
            }
            Act::Leap { high, .. } => {
                let u = (t / self.leap_time(high)).min(1.0);
                let tall = smoothstep(0.7, 1.6, high);
                let mid = poses::LEAP.mix(&poses::TUCK, tall * 0.55);
                let mid = Pose { roll: 0.0, chest: poses::LEAP.chest, head: poses::LEAP.head, ..mid };
                let p = mid.mix(&poses::FALLING, smoothstep(0.50, 0.85, u));
                if u > 0.86 { p.mix(&poses::LAND, smoothstep(0.86, 1.0, u)) } else { p }
            }
            Act::Dive { long: secs, .. } => {
                let u = (t / secs).min(1.0);
                let m = blow(Blow::Smash, long);
                let up = poses::LEAP.mix(&m.keys[1].2, smoothstep(0.15, 0.55, u));
                let down = m.keys[2].2;
                let mut p = if t < secs { up.mix(&down, smoothstep(0.90, 1.0, u)) } else { down.mix(&poses::FALLING, smoothstep(0.12, 0.40, t - secs)) };
                p.hip[1] = p.hip[1].max(-0.12);
                p.both = m.ready.both;
                p
            }
            Act::Work(w) => {
                let [up, down] = poses::work(w);
                let x = self.swing;
                let mut p = if x < 0.085 {
                    let k = x / 0.085;
                    up.mix(&down, k * k)
                } else if x < 0.17 {
                    down
                } else {
                    down.mix(&up, smoothstep(0.17, 0.62, x))
                };
                poses::breathe(&mut p, self.time, 0.6);
                p
            }
            Act::Eat => {
                let mut p = poses::SIT;
                let c = (self.time * 0.42 + self.own).fract();
                let k = smoothstep(0.05, 0.22, c) - smoothstep(0.45, 0.62, c);
                p.near = [lerp(0.45, 0.95, k), lerp(0.95, 2.15, k), lerp(-0.3, 0.7, k)];
                p.head += 0.16 * k + 0.05 * k * (self.time * 13.0).sin();
                poses::breathe(&mut p, self.time, 0.1);
                p
            }
            Act::Climb { .. } => poses::climb(self.phase),
            Act::Bang => {
                let mut p = poses::guard(Grip::Fists);
                let b = self.beat;
                p.chest = lerp(0.12, -0.52, b);
                p.head = lerp(0.30, -0.62, b);
                p.hip[1] = -0.06 - 0.10 * b;
                p.near = [lerp(2.6, 2.1, b), lerp(0.5, 0.8, b), -0.2];
                p.far = [lerp(-0.2, -0.6, b), 1.5, 0.0];
                p
            }
            Act::Wave => {
                let mut p = poses::EASE;
                p.near = [2.55, 0.35 + 0.42 * (self.time * 9.0).sin(), -0.3];
                p.chest = 0.05;
                poses::breathe(&mut p, self.time, self.tired);
                p
            }
            Act::Ride => {
                let mut p = poses::RIDE;
                p.chest += 0.05 * noise1(self.time * 1.3) - 0.10 * self.beat;
                p.tip = self.tilt;
                p.chest -= self.tilt * 0.6;
                if self.armed {
                    p.near = [2.2, 0.55, -0.4];
                }
                p
            }
        }
    }

    /// How he waits depends on who he is.
    fn waiting(&self) -> Pose {
        let mut p = poses::EASE;
        if self.shows_weapon() && self.grip() == Grip::Staff {
            // The staff stands on the ground beside him.
            p.near = [0.42, 0.62, 0.52];
        }
        let lean = 0.06 * (self.own - 0.5);
        p.tip += lean;
        p.feet[0][0] -= 0.08 * self.own;
        // Shifts his weight now and then.
        let shift = noise1(self.time * 0.13 + self.seed);
        p.hip[0] += 0.03 * shift;
        p
    }

    fn walking(&self, v: f32, slope: f32) -> Pose {
        let held = self.shows_weapon() && self.dress.weapon != Arm::None && self.dress.weapon != Arm::Guitar;
        let mut p = poses::steps(self.phase, v, slope, [if held { 0.55 } else { 1.0 }, if self.lamp { 0.15 } else { 1.0 }]);
        let run = smoothstep(2.1, 3.6, v);
        let s = (self.phase * 2.0 * PI).cos();
        if held {
            match self.grip() {
                Grip::Staff => {
                    // Carried level in one hand while running, a walking stick otherwise.
                    let level = -FRAC_PI_2 + 0.30;
                    p.near = [lerp(0.42 + 0.22 * s, 0.05 - 0.45 * s, run), lerp(0.62 - 0.18 * s, 0.95 - 0.15 * s, run), 0.0];
                    let arm = p.tip + p.chest + p.near[0] + p.near[1];
                    p.near[2] = lerp(FRAC_PI_2 - arm - 0.10 * s, level + FRAC_PI_2 - arm + 0.10 * s, run);
                }
                Grip::Long => {
                    // Over the shoulder, the blade behind him.
                    p.near = [0.55 - 0.12 * s, 1.95, 0.75 + 0.05 * s];
                    p.both = 0.0;
                }
                _ => {
                    // The blade trails behind.
                    p.near[2] = lerp(-0.6, -2.05, run) + 0.15 * s;
                    p.near[1] = lerp(p.near[1], 0.75 - 0.2 * s, 0.8);
                    if self.grip() == Grip::Two {
                        p.far[2] = lerp(-0.6, -2.05, run) - 0.15 * s;
                        p.far[1] = lerp(p.far[1], 0.75 + 0.2 * s, 0.8);
                    }
                }
            }
        }
        if self.lamp {
            // Light goes in front of him.
            p.far = [1.02 + 0.06 * s, 0.85, 0.05 - 0.05 * s];
        }
        p
    }

    /// Works out where every joint is.
    fn pose_now(&mut self, s: Option<&Scene<'_>>) {
        let want = self.wanted(s);
        let k = if self.fade > 0.0 { (self.since / self.fade).clamp(0.0, 1.0) } else { 1.0 };
        let mut p = if k < 1.0 { self.before.mix(&want, k * k * (3.0 - 2.0 * k)) } else { want };
        self.pose = p;
        if let (Some(to), true) = (self.look, p.roll.abs() < 0.3) {
            let v = to - self.head();
            let up = v.y.atan2((v.x * self.facing).max(0.4)).clamp(-0.55, 0.75);
            p.head = lerp(p.head, up - p.tip - p.chest, 0.75);
        }
        if self.lamp && p.roll.abs() < 0.3 && !matches!(self.act, Act::Free | Act::Climb { .. }) {
            p.far = [lerp(p.far[0], 1.15, 0.7), lerp(p.far[1], 0.95, 0.7), 0.0];
        }
        let hang = p.roll.abs().min(1.0);
        let slope = |x: f32| s.map_or(0.0, |s| s.land.y(self.at.x + x * self.facing * self.size) - self.at.y) / self.size;
        let grounded = self.air <= 0.0 && self.drop.is_none() && !matches!(self.act, Act::Climb { .. } | Act::Ride);
        let lie = p.tip + p.roll;
        let mut hip = vec2(p.hip[0], HIP + p.hip[1]);
        // Where the ankles want to be.
        let mut feet = [Vec2::ZERO; 2];
        let mut soles = [0.0f32; 2];
        for i in 0..2 {
            let [x, y, a] = p.feet[i];
            let (up, tilt) = if grounded && hang < 0.5 { (slope(x), (slope(x + 0.12) - slope(x - 0.08)) / 0.20) } else { (0.0, 0.0) };
            let near = 1.0 - smoothstep(0.0, 0.25, y);
            soles[i] = a + tilt.atan() * near + p.roll * hang;
            let on = ankle(x, y + up, a + tilt.atan() * near);
            let turned = hip + turn(on - vec2(0.0, HIP), p.roll);
            feet[i] = on + (turned - on) * smoothstep(0.0, 0.6, hang);
        }
        // Legs are only so long: the body comes down before a foot leaves the ground.
        let pins = [dress::PIN, dress::FAR_PIN];
        if hang < 0.3 {
            for i in 0..2 {
                if p.feet[i][1] < 0.04 {
                    let pin = turn(pins[i], lie);
                    let dx = feet[i].x - hip.x - pin.x;
                    let most = feet[i].y + ((THIGH + SHIN) * 0.995).powi(2).mul_add(1.0, -dx * dx).max(0.05).sqrt() - pin.y;
                    hip.y = hip.y.min(most);
                }
            }
        }
        let mut turns = [0.0f32; at::ALL];
        turns[at::HIP] = lie;
        turns[at::CHEST] = p.chest;
        turns[at::HEAD] = p.head;
        for (i, [thigh, shin, foot]) in [[at::THIGH, at::SHIN, at::FOOT], [at::FAR_THIGH, at::FAR_SHIN, at::FAR_FOOT]].into_iter().enumerate() {
            let from = hip + turn(pins[i], lie);
            let [a, b] = reach(from, feet[i], THIGH, SHIN, -1.0);
            turns[thigh] = a - lie;
            turns[shin] = b;
            turns[foot] = soles[i] - a - b;
        }
        let shown = self.shows_weapon();
        (turns[at::ARM], turns[at::FORE], turns[at::WEAPON]) = (p.near[0], p.near[1], p.near[2] - FRAC_PI_2);
        (turns[at::FAR_ARM], turns[at::FAR_FORE], turns[at::OFF]) = (p.far[0], p.far[1], p.far[2] - FRAC_PI_2);
        if p.both > 0.01 && shown && self.suit.second != 0.0 {
            // The other hand takes hold of the same shaft.
            let elbow = dress::SHOULDER + dir(p.near[0]) * dress::UPPER;
            let a = p.near[0] + p.near[1];
            let grip = elbow + dir(a) * (dress::FORE + 0.045);
            let hold = grip + turn(vec2(0.0, self.suit.second), a + p.near[2] - FRAC_PI_2);
            let [x, y] = reach(dress::FAR_SHOULDER, hold, dress::UPPER, dress::FORE + 0.045, 1.0);
            turns[at::FAR_ARM] = swing_to(p.far[0], x, p.both);
            turns[at::FAR_FORE] = swing_to(p.far[1], y, p.both);
        }
        if matches!(self.dress.off, Arm::Lantern | Arm::Purse) {
            // It hangs straight down.
            turns[at::OFF] = -(lie + p.chest + turns[at::FAR_ARM] + turns[at::FAR_FORE]) + 0.10 * noise1(self.time * 2.0);
        }
        if matches!(self.dress.weapon, Arm::Lantern | Arm::Purse) {
            turns[at::WEAPON] = -(lie + p.chest + turns[at::ARM] + turns[at::FORE]) + 0.10 * noise1(self.time * 2.0);
        }
        for (i, (pad, arm)) in [(at::PAD, at::ARM), (at::FAR_PAD, at::FAR_ARM)].into_iter().enumerate() {
            self.pads[i] = (turns[arm] * 0.45).clamp(-0.45, 1.15);
            turns[pad] = self.pads[i];
        }
        let (a, b) = (turns[at::THIGH], turns[at::FAR_THIGH]);
        let dt = s.map_or(0.0, |s| s.dt);
        let blown = 0.05 * self.speed.abs().min(8.0);
        if dt > 0.0 {
            let lift = 0.12 * noise1(self.time * 3.7 + self.seed);
            self.flaps[0].step((a.max(b).max(0.0) * 0.80 + lift * 0.3).min(1.15), 4.5, 0.55, dt);
            self.flaps[1].step(a.min(b).min(0.0) * 0.75 - blown + lift * 0.4, 3.6, 0.45, dt);
        }
        turns[at::FLAP] = self.flaps[0].x;
        turns[at::BACK_FLAP] = self.flaps[1].x;
        for i in 0..at::GORES {
            // From the leg that is behind to the one in front.
            let k = i as f32 / (at::GORES - 1) as f32;
            let wave = 0.05 * noise1(self.time * 2.9 - k * 3.0 + self.seed) * (0.5 + 0.2 * self.speed.abs().min(6.0));
            turns[at::GORE + i] = lerp(self.flaps[1].x * 1.05 - 0.04, self.flaps[0].x * 0.72 + 0.03, k) + wave;
        }
        turns[at::SLING] = 2.70;
        turns[at::BACK] = 0.10;
        turns[at::BELT] = 2.05 + 0.10 * (self.phase * 2.0 * PI).sin() * smoothstep(0.3, 2.0, self.speed.abs());
        let shift = hip - vec2(0.0, HIP);
        let root = self.root() * Place::new(v3(shift.x, shift.y, 0.0), Quat::default(), 1.0);
        self.places = self.suit.body.places(&root, &turns);
    }

    fn cloth(&mut self, s: &Scene<'_>) {
        let wind = vec2(-4.0 * s.wind - 1.6 * s.audio.bass, 0.7 * s.wind);
        for (t, f) in self.tails.iter_mut().zip(&self.suit.flying) {
            let p = self.places[f.joint].point(v3(f.at.x, f.at.y, 0.0));
            t.step(s.dt, vec2(p.x, p.y), wind / f.heavy.max(0.4), self.time + self.seed);
        }
    }

    /// The way of the blade through the air.
    fn leave_marks(&mut self, dt: f32) {
        for m in &mut self.marks {
            m.age += dt;
        }
        while self.marks.front().is_some_and(|m| m.age > 0.16) {
            self.marks.pop_front();
        }
        if let Act::Dive { long, .. } = self.act {
            if self.armed && self.since > long * 0.86 && self.since < long + 0.06 {
                let long = self.suit.reach;
                let (base, tip) = (self.point(at::WEAPON, vec2(0.0, long * 0.25)), self.point(at::WEAPON, vec2(0.0, long * 1.04)));
                self.marks.push_back(Mark { base, tip, age: 0.0 });
            }
        }
        let Act::Strike(b) = self.act else { return };
        let cuts = !matches!(b, Blow::Cast | Blow::Shoot | Blow::Throw | Blow::Punch | Blow::Hook | Blow::Kick | Blow::Ground);
        if self.armed && cuts && self.since < blow(b, false).hit + 0.10 {
            let (joint, long) = if b == Blow::Left { (at::OFF, self.suit.off_reach) } else { (at::WEAPON, self.suit.reach) };
            let (base, tip) = (self.point(joint, vec2(0.0, long * 0.25)), self.point(joint, vec2(0.0, long * 1.04)));
            self.marks.push_back(Mark { base, tip, age: 0.0 });
        }
    }

    pub fn draw(&self, film: &mut Film, tone: &Tone, swoosh: &Arc<Model>, cut: Option<&Cut>) {
        if self.fold.x < 0.02 {
            return;
        }
        let tone = Tone { flash: tone.flash.max(self.flash), seed: (self.seed * 0.17).fract(), fibre: 0.9, glow: tone.glow * (0.8 + 0.6 * self.beat), ..*tone };
        let shown = self.shows_weapon();
        self.suit.body.draw_if(film, &self.places, &tone, cut, |j| match j {
            at::WEAPON => shown,
            at::OFF => self.armed || self.lamp,
            at::SLING | at::BELT => !shown,
            at::BACK => !self.armed,
            _ => true,
        });
        if cut.is_none() {
            let fold = self.fold.x.clamp(0.0, 1.0);
            if fold > 0.9 {
                for t in &self.tails {
                    t.draw(film, self.z, self.size, &tone);
                }
            }
            film.rim = None;
            self.string(film, &tone);
            self.arc(film, swoosh);
        }
    }

    /// The string of a bow, and the arrow on it.
    fn string(&self, film: &mut Film, tone: &Tone) {
        let (Some([a, b]), true) = (self.suit.string, self.armed) else { return };
        let (a, b) = (self.point(at::OFF, a), self.point(at::OFF, b));
        let drawn = matches!(self.act, Act::Ready(Blow::Shoot)) && self.since > 0.12;
        let mid = if drawn { self.hand() } else { (a + b) * 0.5 };
        let line = |p: Vec2| [p.x, p.y, self.z - 0.10, 0.012 * self.size];
        film.chain(&self.suit.thread, &[line(a), line(mid), line(b)], 0.0, tone);
        if drawn {
            let to = self.point(at::OFF, vec2(0.10, 0.0));
            let d = (to - mid).normalized();
            film.put(&self.suit.arrow, &Place::new(v3(mid.x, mid.y, self.z - 0.08), Quat::about(v3(0.0, 0.0, 1.0), d.y.atan2(d.x)), self.size), tone);
        }
    }

    /// A thin crescent along the way of the blade's tip.
    fn arc(&self, film: &mut Film, swoosh: &Arc<Model>) {
        if self.marks.len() < 2 {
            return;
        }
        let k = self.marks.back().map_or(0.0, |m| 1.0 - m.age / 0.16).clamp(0.0, 1.0);
        let stab = matches!(self.act, Act::Strike(Blow::Thrust | Blow::Left));
        let mut way: Vec<(Vec2, Vec2)> = Vec::with_capacity(self.marks.len() * 4);
        let mut long = 0.0f32;
        for (a, b) in self.marks.iter().zip(self.marks.iter().skip(1)) {
            // A blade turns: between two moments its tip goes around a bend, not straight ahead.
            let (u, v) = (a.tip - a.base, b.tip - b.base);
            long = long.max(v.length());
            for j in 0..4 {
                let t = j as f32 / 4.0;
                let out = Vec2::angled(swing_to(u.angle(), v.angle(), t));
                way.push((a.base + (b.base - a.base) * t + out * lerp(u.length(), v.length(), t), out));
            }
        }
        if let Some(m) = self.marks.back() {
            way.push((m.tip, (m.tip - m.base).normalized()));
        }
        // Its bright edge is on the outside, whichever way round the blow went.
        let side: f32 = way.windows(2).map(|w| (w[1].0 - w[0].0).x * w[0].1.y - (w[1].0 - w[0].0).y * w[0].1.x).sum();
        let wide = if stab { 0.16 * self.size } else { long * 0.44 } * k.sqrt();
        let points: Vec<[f32; 4]> = way
            .iter()
            .map(|(tip, out)| {
                let mid = if stab { *tip } else { *tip - *out * (wide * 0.5) };
                [mid.x, mid.y, self.z + 0.26, if side < 0.0 { -wide } else { wide }]
            })
            .collect();
        let c = self.suit.gem;
        let tint = [lerp(1.0, c[0], 0.5), lerp(0.97, c[1], 0.5), lerp(0.92, c[2], 0.5)];
        film.chain(swoosh, &points, 0.0, &Tone { tint, glow: 0.9 * k + 0.1, ..Tone::default() });
    }
}
