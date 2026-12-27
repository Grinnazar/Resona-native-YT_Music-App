//! People of the night. Everyone has the same bones: a pose only says where hips, hands and feet
//! should go; springs, planted feet and inverse kinematics do the moving, cloth does the rest.

use super::drape::{Drape, Pill};
use super::shapes::{self, ring, Ring, Wrap};
use super::skins::Look;
use super::solid::{v3, Mesh, Painter, Place, Skin, Turn, V3};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep, Spring};

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;

/// Height of the hips when standing, length of the bones; metres for a person of 1.70.
const HIPS: f32 = 0.975;
const THIGH: f32 = 0.43;
const SHIN: f32 = 0.42;
const ANKLE: f32 = 0.105;
const ARM: f32 = 0.27;
const FORE: f32 = 0.25;
const WAIST: f32 = 0.13;
const SHOULDER: V3 = v3(0.140, 0.300, 0.0);
const NECK: f32 = 0.375;
const HEAD: f32 = 0.133;
/// Heads are a little too big, so faces can be read from afar.
const BIG: f32 = 1.12;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pose {
    /// Stands, breathes, moves a little to the music. Walks when it moves.
    Stand,
    /// Holds the lantern up.
    Lift,
    /// On one knee, hand forward.
    Kneel,
    /// Both hands against something.
    Push,
    /// Sits on something this high.
    Sit(f32),
    /// Arms around a partner.
    Waltz,
    /// Arms up on every beat.
    Cheer,
    Wave,
    /// Arm before the face, leans against wind.
    Brace,
    /// Holds a pole and pushes; 0..1 is one push.
    Row(f32),
    /// Head in the hands.
    Weep,
    /// Reaches out.
    Reach,
    /// A long thing held with both hands; 0 = raised over the shoulder, 1 = swung through.
    Swing(f32),
    /// Bows deeply, 0..1.
    Bow(f32),
    /// Sits on a horse.
    Ride,
    /// Plays the fiddle.
    Fiddle,
    /// Hangs in the air with open arms.
    Float,
    /// Has fallen asleep on something this high.
    Doze(f32),
    /// One of the steps of a dance that everybody knows.
    Dance(usize),
}

/// Steps of the dance: left hand and right hand, how deep, leaning forward, to the side, turned.
/// Those that are not in the list are the same to the other side.
const DANCE: [([V3; 2], [f32; 4]); 6] = [
    // Claws to the left; clap above the head; hip; arm to the sky; fist; down with the head.
    ([v3(-0.50, 1.54, 0.24), v3(0.02, 1.52, 0.44)], [0.10, 0.08, -0.12, -0.60]),
    ([v3(-0.05, 1.98, 0.12), v3(0.05, 1.98, 0.12)], [0.0, -0.10, 0.0, 0.0]),
    ([v3(-0.36, 0.98, 0.14), v3(0.32, 1.66, 0.18)], [0.12, 0.0, -0.18, -0.25]),
    ([v3(-0.26, 1.02, 0.10), v3(0.50, 1.94, 0.14)], [0.02, -0.08, 0.10, 0.30]),
    ([v3(-0.22, 1.24, 0.32), v3(0.20, 2.0, 0.18)], [0.04, 0.02, 0.06, -0.20]),
    ([v3(-0.24, 0.76, 0.28), v3(0.24, 0.76, 0.28)], [0.14, 0.56, 0.0, 0.0]),
];

/// Two bars of it: number in the list, and whether it is seen in a mirror.
const BARS: [(usize, bool); 16] = [
    (0, false),
    (0, true),
    (0, false),
    (1, false),
    (2, false),
    (2, true),
    (3, false),
    (3, true),
    (4, false),
    (4, true),
    (4, false),
    (4, true),
    (5, false),
    (1, false),
    (5, false),
    (1, false),
];

/// Where the parts of the body want to be; hands and feet relative to the point below the hips.
#[derive(Debug, Clone, Copy)]
struct Goal {
    sink: f32,
    lean: f32,
    tilt: f32,
    twist: f32,
    hands: [V3; 2],
    feet: Option<[V3; 2]>,
}

#[derive(Debug, Clone, Copy)]
struct Foot {
    at: V3,
    from: V3,
    to: V3,
    /// 1 = stands on the ground.
    k: f32,
    secs: f32,
    yaw: f32,
}

#[derive(Debug, Clone, Copy, Default)]
struct Spring3 {
    x: Spring,
    y: Spring,
    z: Spring,
}

impl Spring3 {
    fn set(&mut self, v: V3) {
        *self = Self { x: Spring { x: v.x, v: 0.0 }, y: Spring { x: v.y, v: 0.0 }, z: Spring { x: v.z, v: 0.0 } };
    }

    fn step(&mut self, to: V3, hz: f32, damping: f32, dt: f32) -> V3 {
        v3(self.x.step(to.x, hz, damping, dt), self.y.step(to.y, hz, damping, dt), self.z.step(to.z, hz, damping, dt))
    }

    fn now(&self) -> V3 {
        v3(self.x.x, self.y.x, self.z.x)
    }
}

/// Finished places of all bones.
#[derive(Debug, Clone, Copy)]
pub struct Bones {
    pub hips: Place,
    pub chest: Place,
    pub head: Place,
    pub upper: [Place; 2],
    pub fore: [Place; 2],
    pub hand: [Place; 2],
    pub thigh: [Place; 2],
    pub shin: [Place; 2],
    pub foot: [Place; 2],
}

/// Bone from `a` down to `b`; its front looks towards `front`.
fn bone(a: V3, b: V3, front: V3, size: f32) -> Place {
    let y = (a - b).unit();
    let z = (front - y * front.dot(y)).unit();
    Place::sized(a, Turn { x: y.cross(z), y, z }, size)
}

/// Two bones from `a` to `t`, bent towards `pole`: the joint and the end that was reached.
pub fn reach(a: V3, t: V3, l1: f32, l2: f32, pole: V3) -> (V3, V3) {
    let d = t - a;
    let far = d.len().clamp((l1 - l2).abs() + 0.01, (l1 + l2) * 0.998);
    let dir = if d.len() > 1e-4 { d.unit() } else { -V3::UP };
    let cos = ((l1 * l1 + far * far - l2 * l2) / (2.0 * l1 * far)).clamp(-1.0, 1.0);
    let side = (pole - dir * pole.dot(dir)).unit();
    (a + dir * (l1 * cos) + side * (l1 * (1.0 - cos * cos).max(0.0).sqrt()), a + dir * far)
}

/// Clothes and body of somebody.
#[derive(Clone, Default)]
pub struct Outfit {
    chest: Mesh,
    hips: Mesh,
    /// One for every expression: calm, blink, sing, smile.
    heads: Vec<Mesh>,
    upper: Mesh,
    fore: Mesh,
    hand: Mesh,
    thigh: Mesh,
    shin: Mesh,
    foot: Mesh,
    /// Cloth on the hips, the chest and the head.
    skirts: Vec<Drape>,
    capes: Vec<Drape>,
    hair: Vec<Drape>,
    /// Things worn that can be won during the night.
    pub extras: Vec<(Extra, Mesh)>,
    legs: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extra {
    /// On the head.
    Rose,
    Crown,
    Hat,
    Horns,
    /// On the back.
    Wings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Girl,
    /// Skeletons for the dance: in a tail coat, in a dress.
    Gent,
    Lady,
    Reaper,
    Ferryman,
    Rider,
    Angel,
    Ghost,
}

pub struct Body {
    pub who: Who,
    pub size: f32,
    /// Point on the ground below the hips.
    pub at: V3,
    pub vel: V3,
    pub yaw: f32,
    pub goal_yaw: f32,
    pub pose: Pose,
    /// Somewhere the hands are held in the world: left, right.
    pub hold: [Option<V3>; 2],
    /// Looks at this point.
    pub gaze: Option<V3>,
    pub smile: f32,
    /// Hums along with the voice in the music.
    pub sings: bool,
    pub outfit: Outfit,
    pub worn: Vec<Extra>,
    /// How high hat (and skull) fly above the neck right now, in metres.
    pub toss: f32,
    pub bones: Bones,
    /// How far the wings are open.
    pub wings: f32,
    /// Keeps the eyes closed.
    pub sleeps: bool,
    /// Made of wood and springs: is moved, but never takes a step.
    pub doll: bool,
    feet: [Foot; 2],
    hips: Spring,
    lean: Spring,
    tilt: Spring,
    twist: Spring,
    look: [Spring; 2],
    hands: [Spring3; 2],
    nod: Spring,
    time: f32,
    blink: f32,
    mouth: f32,
    beat: f32,
    /// Height of the ground (boat, steps).
    pub floor: f32,
    saddle: Option<Turn>,
    phase: f32,
}

impl Body {
    pub fn new(who: Who, at: V3, yaw: f32) -> Self {
        let size = match who {
            Who::Reaper => 1.5,
            Who::Gent => 1.08,
            Who::Angel => 1.12,
            Who::Rider => 1.12,
            Who::Ferryman => 1.06,
            _ => 1.0,
        };
        let none = Place::sized(at, Turn::NONE, size);
        let foot = Foot { at, from: at, to: at, k: 1.0, secs: 0.3, yaw };
        let mut me = Self {
            who,
            size,
            at,
            vel: V3::ZERO,
            yaw,
            goal_yaw: yaw,
            pose: Pose::Stand,
            hold: [None; 2],
            gaze: None,
            smile: 0.0,
            sings: false,
            outfit: outfit(who),
            worn: Vec::new(),
            toss: 0.0,
            bones: Bones { hips: none, chest: none, head: none, upper: [none; 2], fore: [none; 2], hand: [none; 2], thigh: [none; 2], shin: [none; 2], foot: [none; 2] },
            wings: 0.2,
            sleeps: false,
            doll: false,
            feet: [foot; 2],
            hips: Spring { x: HIPS, v: 0.0 },
            lean: Spring::default(),
            tilt: Spring::default(),
            twist: Spring::default(),
            look: [Spring::default(); 2],
            hands: [Spring3::default(); 2],
            nod: Spring::default(),
            time: hash(who as i32 * 7 + (at.x * 90.0) as i32) * 60.0,
            blink: 2.0,
            mouth: 0.0,
            beat: 0.0,
            floor: at.y,
            saddle: None,
            phase: 0.0,
        };
        me.place(at, yaw);
        me
    }

    /// Puts the whole person somewhere else at once.
    pub fn place(&mut self, at: V3, yaw: f32) {
        self.at = at;
        self.floor = at.y;
        self.yaw = yaw;
        self.goal_yaw = yaw;
        self.saddle = None;
        self.vel = V3::ZERO;
        let turn = Turn::yaw(yaw);
        for (i, f) in self.feet.iter_mut().enumerate() {
            let p = at + turn.of(v3([-0.085, 0.085][i] * self.size, 0.0, 0.0));
            *f = Foot { at: p, from: p, to: p, k: 1.0, secs: 0.3, yaw };
        }
        let g = self.goal(0.0);
        self.hips = Spring { x: HIPS - g.sink, v: 0.0 };
        self.lean = Spring { x: g.lean, v: 0.0 };
        self.tilt = Spring { x: g.tilt, v: 0.0 };
        self.twist = Spring { x: g.twist, v: 0.0 };
        for i in 0..2 {
            self.hands[i].set(g.hands[i]);
        }
        self.solve(&g);
        if let Some(q) = self.gaze {
            let (yaw, pitch) = self.toward(q);
            self.look = [Spring { x: yaw, v: 0.0 }, Spring { x: pitch, v: 0.0 }];
            self.solve(&g);
        }
        let b = self.bones;
        for d in &mut self.outfit.skirts {
            d.settle(&b.hips);
        }
        for d in &mut self.outfit.capes {
            d.settle(&b.chest);
        }
        for d in &mut self.outfit.hair {
            d.settle(&b.head);
        }
    }

    /// Sits on something that moves, like a saddle.
    pub fn seat(&mut self, at: V3, turn: Turn) {
        self.saddle = Some(turn);
        self.at = at - turn.of(v3(0.0, HIPS * self.size, 0.0));
        self.floor = self.at.y;
        self.yaw = turn.z.x.atan2(turn.z.z);
        self.goal_yaw = self.yaw;
    }

    pub fn front(&self) -> V3 {
        v3(self.yaw.sin(), 0.0, self.yaw.cos())
    }

    pub fn right(&self) -> V3 {
        v3(self.yaw.cos(), 0.0, -self.yaw.sin())
    }

    /// Palm of a hand: 0 left, 1 right.
    pub fn palm(&self, i: usize) -> V3 {
        self.bones.hand[i].of(v3(0.0, -0.06, 0.0))
    }

    pub fn eyes(&self) -> V3 {
        self.bones.head.of(v3(0.0, 0.0, 0.05))
    }

    /// Walks towards a point; true when it is there.
    pub fn walk_to(&mut self, to: V3, speed: f32, dt: f32) -> bool {
        let d = (to - self.at).flat();
        let far = d.len();
        if far < 0.06 {
            self.vel = self.vel * (-dt / 0.08).exp();
            return true;
        }
        let want = d.unit() * speed.min(far * 2.6);
        self.vel += (want - self.vel) * (1.0 - (-dt / 0.22).exp());
        if far > 0.25 {
            self.goal_yaw = d.x.atan2(d.z);
        }
        false
    }

    /// Is carried along by a dance; the feet find their way by themselves.
    pub fn glide(&mut self, to: V3, dt: f32) {
        if (to - self.at).flat().len() > 1.2 {
            self.place(to, self.goal_yaw);
        }
        self.vel = (to - self.at).flat() * (1.0 / dt.max(1e-3));
        self.at.y = to.y;
        self.floor = to.y;
    }

    pub fn halt(&mut self, dt: f32) {
        self.vel = self.vel * (-dt / 0.14).exp();
    }

    fn goal(&self, speed: f32) -> Goal {
        let t = self.time;
        let br = noise1(t * 0.7) * 0.008;
        let side = noise1(t * 0.4 + 9.0);
        let groove = self.beat;
        // Arms swing against the legs.
        let run = smoothstep(1.7, 3.0, speed);
        let swing = (self.phase * TAU).sin() * smoothstep(0.1, 1.0, speed) * (0.16 + 0.14 * run);
        let hand = |x: f32, y: f32, z: f32| [v3(-x, y, z), v3(x, y, z)];
        let mut g = Goal { sink: 0.012 + 0.016 * groove, lean: 0.03 + 0.05 * speed.min(3.0) + 0.10 * run, tilt: 0.03 * side, twist: 0.10 * swing, hands: hand(0.225, 0.80 + br, 0.05), feet: None };
        g.hands[0].z += swing;
        g.hands[1].z -= swing;
        if run > 0.0 {
            for h in &mut g.hands {
                h.y += 0.20 * run;
                h.z += 0.14 * run;
            }
        }
        match self.pose {
            Pose::Stand => {}
            Pose::Lift => {
                g.hands[1] = v3(0.24, 1.30 + br * 2.0 + 0.03 * groove, 0.34);
                g.lean -= 0.02;
                g.twist += 0.10;
            }
            Pose::Kneel => {
                g.sink = 0.47;
                g.lean = 0.30;
                g.hands = [v3(-0.20, 0.42, 0.20), v3(0.10, 0.42, 0.52)];
                g.feet = Some([v3(-0.10, 0.0, 0.24), v3(0.11, 0.0, -0.34)]);
            }
            Pose::Push => {
                g.lean = 0.26 + 0.04 * groove;
                g.sink = 0.06;
                g.hands = hand(0.16, 1.12, 0.50);
            }
            Pose::Sit(high) => {
                g.sink = HIPS - high - 0.10;
                g.lean = 0.02 + 0.03 * noise1(t * 0.5) + 0.03 * groove;
                g.hands = [v3(-0.13, high + 0.14, 0.26), v3(0.14, high + 0.16, 0.28)];
                g.feet = Some([v3(-0.11, 0.0, 0.40), v3(0.11, 0.0, 0.46)]);
            }
            Pose::Doze(high) => {
                g.sink = HIPS - high - 0.10;
                g.lean = 0.10 + 0.012 * (t * 1.5).sin();
                g.tilt = 0.20;
                g.hands = [v3(-0.05, high + 0.15, 0.20), v3(0.08, high + 0.15, 0.22)];
                g.feet = Some([v3(-0.11, 0.0, 0.42), v3(0.10, 0.0, 0.36)]);
            }
            Pose::Waltz => {
                g.lean = -0.07;
                g.tilt = 0.09 * (self.phase * TAU).sin();
                g.hands = [v3(-0.44, 1.30, 0.26), v3(0.20, 1.18, 0.34)];
            }
            Pose::Cheer => {
                let up = 0.16 * groove;
                g.hands = [v3(-0.30, 1.62 + up, 0.12), v3(0.30, 1.62 + up, 0.12)];
                g.lean = -0.06;
                g.sink = 0.05 * (1.0 - groove);
            }
            Pose::Wave => {
                g.hands[0] = v3(-0.36 - 0.12 * (t * 7.5).sin(), 1.62, 0.12);
                g.tilt = 0.05;
            }
            Pose::Brace => {
                g.lean = 0.34;
                g.sink = 0.10;
                g.hands = [v3(-0.05, 1.46, 0.34), v3(0.30, 0.96, 0.30)];
            }
            Pose::Row(k) => {
                let push = smoothstep(0.0, 0.62, k) * (1.0 - smoothstep(0.62, 1.0, k));
                g.lean = 0.05 + 0.34 * push;
                g.sink = 0.05 + 0.06 * push;
                g.twist = 0.5;
                g.hands = [v3(-0.05, 1.42 - 0.34 * push, 0.36 - 0.10 * push), v3(0.26, 1.02 - 0.26 * push, 0.24)];
                g.feet = Some([v3(-0.12, 0.0, 0.20), v3(0.13, 0.0, -0.20)]);
            }
            Pose::Weep => {
                g.lean = 0.24;
                g.sink = 0.03;
                g.hands = [v3(-0.065, 1.50, 0.26), v3(0.065, 1.50, 0.26)];
            }
            Pose::Reach => {
                g.lean = 0.16;
                g.hands = [v3(-0.18, 1.34, 0.56), v3(0.18, 1.38, 0.58)];
            }
            Pose::Swing(k) => {
                // From above the right shoulder, forward and down to the left.
                let k = k.clamp(0.0, 1.0);
                g.twist = lerp(0.7, -0.7, k);
                g.lean = lerp(-0.16, 0.34, k);
                let bow = (k * PI).sin();
                g.hands = [v3(lerp(0.12, 0.02, k), lerp(1.46, 1.04, k), lerp(0.28, 0.20, k) + 0.06 * bow), v3(lerp(0.36, -0.32, k) + 0.24 * bow, lerp(1.70, 0.80, k), lerp(0.02, 0.50, k) + 0.30 * bow)];
            }
            Pose::Bow(k) => {
                g.lean = 0.9 * k;
                g.sink = 0.05 * k;
                g.hands = [v3(-0.16 + 0.10 * k, 0.86 + 0.12 * k, 0.05 + 0.30 * k), v3(0.24 + 0.24 * k, 0.86, 0.02 + 0.10 * k)];
            }
            Pose::Ride => {
                g.sink = 0.0;
                g.lean = 0.16 + 0.10 * (self.phase * TAU).sin();
                g.hands = [v3(-0.10, 1.02, 0.42), v3(0.12, 1.02, 0.42)];
                g.feet = Some([v3(-0.36, 0.22, 0.14), v3(0.36, 0.22, 0.14)]);
            }
            Pose::Float => {
                let sway = 0.05 * noise1(t * 0.8 + 3.0);
                g.sink = -0.02 + 0.03 * noise1(t * 0.6);
                g.lean = -0.16 + sway;
                g.hands = [v3(-0.52, 1.18 + 0.10 * groove + sway, 0.10), v3(0.52, 1.18 + 0.10 * groove - sway, 0.10)];
                g.feet = Some([v3(-0.06, 0.06, -0.08), v3(0.07, 0.17, -0.22)]);
            }
            Pose::Dance(step) => {
                let (i, mirror) = BARS[step % BARS.len()];
                let ([l, r], [sink, lean, tilt, twist]) = DANCE[i];
                let s = if mirror { -1.0 } else { 1.0 };
                let flip = |v: V3| v3(-v.x, v.y, v.z);
                g.hands = if mirror { [flip(r), flip(l)] } else { [l, r] };
                for h in &mut g.hands {
                    h.y += 0.05 * groove;
                }
                (g.sink, g.lean, g.tilt, g.twist) = (0.02 + sink + 0.05 * groove, lean, tilt * s, twist * s);
            }
            Pose::Fiddle => {
                // Long and short strokes; loud music makes them wilder.
                let bow = (t * 7.0).sin() * (0.5 + 0.5 * noise1(t * 0.9)) + 0.4 * noise1(t * 11.0);
                g.lean = 0.02 + 0.12 * groove + 0.05 * noise1(t * 0.8);
                g.tilt = 0.12 + 0.10 * noise1(t * 0.7 + 12.0);
                g.twist = 0.18 * noise1(t * 0.6 + 50.0);
                g.sink = 0.02 + 0.05 * groove;
                g.hands = [v3(-0.38, 1.33 + 0.04 * groove, 0.42), v3(0.12 + 0.15 * bow, 1.27 - 0.09 * bow, 0.36)];
            }
        }
        g
    }

    pub fn step(&mut self, dt: f32, a: &BarAudio, wind: V3) {
        self.time += dt;
        if a.beat || a.kick {
            self.beat = 1.0;
        }
        self.beat *= (-dt / 0.20).exp();
        self.at += self.vel * dt;
        let turn = (self.goal_yaw - self.yaw + PI).rem_euclid(TAU) - PI;
        self.yaw += turn * (1.0 - (-dt / 0.20).exp());
        let speed = self.vel.flat().len() / self.size;
        let g = self.goal(speed);

        if self.doll {
            let turn = Turn::yaw(self.yaw);
            for (i, f) in self.feet.iter_mut().enumerate() {
                f.at = self.at + turn.of(v3([-0.075, 0.075][i] * self.size, 0.0, 0.0));
                (f.k, f.yaw) = (1.0, self.yaw);
            }
        } else if g.feet.is_none() {
            self.walk(dt, speed);
        }
        let snap = matches!(self.pose, Pose::Dance(_));
        let hz = if snap { 1.6 } else { 1.0 };
        self.hips.step(HIPS - g.sink, 2.6 * hz, 0.8, dt);
        self.lean.step(g.lean, 1.9 * hz, 0.75, dt);
        self.tilt.step(g.tilt, 1.7 * hz, 0.7, dt);
        self.twist.step(g.twist, 2.0 * hz, 0.7, dt);
        for i in 0..2 {
            let fast = if self.hold[i].is_some() || snap { 4.5 } else { 2.6 };
            let to = match self.hold[i] {
                Some(w) => self.saddle.unwrap_or_else(|| Turn::yaw(self.yaw)).back(w - self.at) * (1.0 / self.size),
                None => g.hands[i],
            };
            self.hands[i].step(to, fast, 0.72, dt);
        }
        // Eyes and head: at something, or wherever the thoughts go.
        let (mut yaw, mut pitch) = (0.35 * noise1(self.time * 0.23 + 5.0), 0.10 * noise1(self.time * 0.31 + 70.0));
        if let Some(q) = self.gaze {
            (yaw, pitch) = self.toward(q);
        }
        if matches!(self.pose, Pose::Doze(_)) {
            (yaw, pitch) = (0.25, -0.42);
        }
        self.look[0].step(yaw, 1.3, 0.8, dt);
        self.look[1].step(pitch, 1.3, 0.8, dt);
        self.nod.step(-0.13 * self.beat * (0.3 + a.loud), 3.2, 0.7, dt);
        self.blink -= dt;
        if self.blink < -0.13 {
            self.blink = 1.2 + 4.2 * hash((self.time * 60.0) as i32);
        }
        let voice = if self.sings { smoothstep(0.42, 0.75, a.mid) * (0.6 + 0.4 * noise1(self.time * 6.0)) } else { 0.0 };
        ease(&mut self.mouth, voice, 0.06, dt);
        self.solve(&g);
        self.cloth(dt, wind);
    }

    /// How the head has to turn to look at a point.
    fn toward(&self, q: V3) -> (f32, f32) {
        let d = self.bones.chest.turn.back(q - self.bones.head.at);
        (d.x.atan2(d.z.max(0.05)).clamp(-1.15, 1.15), d.y.atan2((d.x * d.x + d.z * d.z).sqrt()).clamp(-0.6, 0.6))
    }

    /// Plants one foot after the other where the body is going to be.
    fn walk(&mut self, dt: f32, speed: f32) {
        let size = self.size;
        let turn = Turn::yaw(self.yaw);
        let secs = lerp(0.40, 0.20, smoothstep(0.6, 3.4, speed));
        self.phase = (self.phase + dt * speed.max(0.01) * 0.62 / (0.45 + 0.28 * speed)).fract();
        let lead = secs * lerp(0.95, 1.15, smoothstep(0.5, 3.0, speed));
        let mut far = [0.0f32; 2];
        for i in 0..2 {
            let home = self.at + turn.of(v3([-0.075, 0.075][i] * size, 0.0, 0.0));
            let f = &mut self.feet[i];
            if f.k < 1.0 {
                f.k = (f.k + dt / f.secs).min(1.0);
                f.to = home + self.vel * (f.secs * (1.0 - f.k) + lead * 0.5);
                let e = f.k * f.k * (3.0 - 2.0 * f.k);
                f.at = f.from.to(f.to, e);
                f.at.y = self.floor + 4.0 * f.k * (1.0 - f.k) * (0.05 + 0.035 * speed.min(3.4)) * size;
                let d = (self.yaw - f.yaw + PI).rem_euclid(TAU) - PI;
                f.yaw += d * (dt / (f.secs * (1.05 - f.k))).min(1.0);
            } else {
                f.at.y = self.floor;
            }
            let off = home - f.at;
            let bent = ((self.yaw - f.yaw + PI).rem_euclid(TAU) - PI).abs();
            far[i] = off.flat().len() + 0.16 * bent;
        }
        let limit = (0.05 + 0.13 * speed.min(3.6)) * size;
        let i = usize::from(far[1] > far[0]);
        let busy = self.feet[1 - i].k < lerp(0.98, 0.55, smoothstep(1.8, 3.2, speed));
        if far[i] > limit && self.feet[i].k >= 1.0 && !busy {
            let f = &mut self.feet[i];
            f.from = f.at;
            f.k = 0.0;
            f.secs = secs;
            // The swing of the arms follows the feet.
            self.phase = if i == 0 { 0.25 } else { 0.75 };
        }
    }

    fn solve(&mut self, g: &Goal) {
        let s = self.size;
        let turn = self.saddle.unwrap_or_else(|| Turn::yaw(self.yaw));
        let ankle = |p: V3| p + v3(0.0, ANKLE * s, 0.0);
        let sits = g.feet.is_some();
        let feet = match g.feet {
            Some(f) => [self.at + turn.of(f[0] * s), self.at + turn.of(f[1] * s)],
            None => [self.feet[0].at, self.feet[1].at],
        };
        // The hips cannot be higher than the legs are long.
        let mut high = self.hips.x * s;
        if !sits {
            for f in feet {
                let d = (f - self.at).flat().len();
                let l = (THIGH + SHIN) * s * 0.995;
                high = high.min((l * l - d * d).max(0.1).sqrt() + (ANKLE + 0.02) * s + (f.y - self.floor).max(0.0));
            }
        }
        let base = match self.saddle {
            Some(t) => self.at + t.of(v3(0.0, high, 0.0)),
            None => v3(self.at.x, self.floor + high, self.at.z),
        };
        let gait = (self.phase * TAU).sin() * smoothstep(0.2, 1.2, self.vel.len());
        let hips_turn = turn.then(&Turn::yaw(0.12 * gait + 0.35 * self.twist.x)).then(&Turn::pitch(-0.35 * self.lean.x)).then(&Turn::roll(0.35 * self.tilt.x));
        let hips = Place::sized(base, hips_turn, s);
        let chest_turn = turn
            .then(&Turn::yaw(self.twist.x - 0.14 * gait))
            .then(&Turn::pitch(-self.lean.x))
            .then(&Turn::roll(self.tilt.x));
        let chest = Place::sized(hips.of(v3(0.0, WAIST, 0.0)), chest_turn, s);
        let head_turn = chest_turn.then(&Turn::yaw(self.look[0].x)).then(&Turn::pitch(self.look[1].x + self.nod.x + 0.55 * self.lean.x));
        let head = Place::sized(chest.of(v3(0.0, NECK, 0.012)) + head_turn.of(v3(0.0, HEAD * s, 0.012 * s)), head_turn, s * BIG);
        let mut b = Bones { hips, chest, head, ..self.bones };
        for i in 0..2 {
            let side = [-1.0f32, 1.0][i];
            let root = chest.of(v3(SHOULDER.x * side, SHOULDER.y, 0.0));
            let want = self.at + v3(0.0, self.floor - self.at.y, 0.0) + turn.of(self.hands[i].now() * s);
            let pole = turn.of(v3(0.55 * side, -0.75, -0.55));
            let (elbow, wrist) = reach(root, want, ARM * s, FORE * s, pole);
            let front = turn.of(v3(-0.3 * side, 0.2, 1.0));
            b.upper[i] = bone(root, elbow, front, s);
            b.fore[i] = bone(elbow, wrist, front, s);
            let along = (wrist - elbow).unit();
            b.hand[i] = bone(wrist, wrist + along * 0.1 - V3::UP * 0.03, front, s);
            let joint = hips.of(v3(0.080 * side, -0.02, 0.0));
            let foot_yaw = if sits { self.yaw } else { self.feet[i].yaw };
            let toe = v3(foot_yaw.sin(), 0.0, foot_yaw.cos());
            let knee_pole = turn.of(v3(0.12 * side, 0.12, 1.0));
            let (knee, heel) = reach(joint, ankle(feet[i]), THIGH * s, SHIN * s, knee_pole);
            b.thigh[i] = bone(joint, knee, toe, s);
            b.shin[i] = bone(knee, heel, toe, s);
            // The heel lifts first and the toe touches last.
            let f = &self.feet[i];
            let tip = if sits || f.k >= 1.0 { 0.0 } else { lerp(-0.55, 0.35, f.k) * smoothstep(0.1, 0.8, self.vel.len()) };
            let kneels = matches!(self.pose, Pose::Kneel) && i == 1 || matches!(self.pose, Pose::Float);
            let turn = Turn::look(toe, V3::UP).then(&Turn::pitch(if kneels { -1.1 } else { tip }));
            b.foot[i] = Place::sized(heel, turn, s);
        }
        self.bones = b;
    }

    fn cloth(&mut self, dt: f32, wind: V3) {
        let (b, s, t) = (self.bones, self.size, self.time);
        let mut legs: Vec<Pill> = Vec::with_capacity(8);
        for i in 0..2 {
            legs.push((b.thigh[i].at, b.shin[i].at, 0.088 * s));
            legs.push((b.shin[i].at, b.foot[i].at, 0.076 * s));
        }
        legs.push((b.hips.of(v3(-0.03, 0.02, 0.0)), b.hips.of(v3(0.03, 0.02, 0.0)), 0.118 * s));
        // Wind of her own speed; a storm does not tear the clothes off anybody.
        let blow = wind - self.vel * 0.9;
        let blow = blow * (1.0 / (1.0 + (blow.len() / 2.4).powi(2)).sqrt());
        // On a seat the thighs carry the skirt.
        let sits = matches!(self.pose, Pose::Sit(_) | Pose::Doze(_) | Pose::Ride) && self.who == Who::Girl;
        for d in &mut self.outfit.skirts {
            let roof = d.roof;
            if sits {
                d.roof = [0.115, 0.006];
            }
            d.step(dt, &b.hips, blow, &legs, t);
            d.roof = roof;
        }
        legs.push((b.chest.of(v3(0.0, 0.05, 0.0)), b.chest.of(v3(0.0, 0.26, 0.0)), 0.125 * s));
        for d in &mut self.outfit.capes {
            d.step(dt, &b.chest, blow, &legs, t);
        }
        let skull = [
            (b.head.of(v3(0.0, 0.03, -0.01)), b.head.of(v3(0.0, -0.03, 0.0)), 0.099 * s * BIG),
            (b.head.of(v3(0.0, -0.10, -0.01)), b.head.of(v3(0.0, -0.20, -0.02)), 0.062 * s),
            (b.chest.of(v3(-0.11, 0.315, 0.0)), b.chest.of(v3(0.11, 0.315, 0.0)), 0.060 * s),
        ];
        for d in &mut self.outfit.hair {
            d.step(dt, &b.head, blow * 0.7, &skull, t + 20.0);
        }
    }

    pub fn draw(&self, p: &mut Painter, skins: &[Skin]) {
        let (b, o) = (&self.bones, &self.outfit);
        if !p.sees(b.hips.at, 1.4 * self.size) {
            return;
        }
        p.mesh(&o.hips, &b.hips, skins);
        p.mesh(&o.chest, &b.chest, skins);
        let mood = if (self.blink < 0.0 || self.sleeps) && o.heads.len() > 1 {
            1
        } else if self.mouth > 0.35 && o.heads.len() > 2 {
            2
        } else if self.smile > 0.5 && o.heads.len() > 3 {
            3
        } else {
            0
        };
        let mut skull = b.head;
        if self.toss > 0.0 {
            skull.at.y += 0.55 * self.toss;
            skull.turn = skull.turn.then(&Turn::pitch(3.2 * self.toss)).then(&Turn::roll(1.6 * self.toss));
        }
        if let Some(h) = o.heads.get(mood) {
            p.mesh(h, &skull, skins);
        }
        for i in 0..2 {
            p.mesh(&o.upper, &b.upper[i], skins);
            p.mesh(&o.fore, &b.fore[i], skins);
            p.mesh(&o.hand, &b.hand[i], skins);
            if o.legs {
                p.mesh(&o.thigh, &b.thigh[i], skins);
                p.mesh(&o.shin, &b.shin[i], skins);
                p.mesh(&o.foot, &b.foot[i], skins);
            }
        }
        for d in o.skirts.iter().chain(&o.capes).chain(&o.hair) {
            d.draw(p, skins);
        }
        for (kind, mesh) in &o.extras {
            if !self.worn.contains(kind) {
                continue;
            }
            if *kind == Extra::Wings {
                for side in [-1.0f32, 1.0] {
                    p.mirrored = side < 0.0;
                    p.mesh(mesh, &self.wing_place(side), skins);
                    p.mirrored = false;
                }
            } else {
                let mut top = b.head;
                top.at.y += self.toss;
                top.turn = top.turn.then(&Turn::yaw(5.0 * self.toss)).then(&Turn::roll(0.5 * self.toss));
                p.mesh(mesh, &top, skins);
            }
        }
    }

    /// The whole person as one piece of stone, for somebody who stands at the origin.
    pub fn bake(&self) -> Mesh {
        let (b, o) = (&self.bones, &self.outfit);
        let mut m = Mesh::default();
        m.join(&o.hips, &b.hips);
        m.join(&o.chest, &b.chest);
        if let Some(h) = o.heads.first() {
            m.join(h, &b.head);
        }
        for i in 0..2 {
            m.join(&o.upper, &b.upper[i]);
            m.join(&o.fore, &b.fore[i]);
            m.join(&o.hand, &b.hand[i]);
        }
        for d in o.skirts.iter().chain(&o.capes).chain(&o.hair) {
            let cols = if d.closed { d.cols } else { d.cols - 1 };
            let row = |r: usize| d.uv[1] + (d.uv[2] - d.uv[1]) * r as f32 / (d.rows - 1) as f32;
            for r in 0..d.rows - 1 {
                for c in 0..cols {
                    let at = |r: usize, c: usize| d.p[r * d.cols + c % d.cols];
                    let u = |c: usize| d.uv[0] * c as f32 / cols as f32;
                    m.quad([at(r, c + 1), at(r, c), at(r + 1, c), at(r + 1, c + 1)], [[u(c + 1), row(r)], [u(c), row(r)], [u(c), row(r + 1)], [u(c + 1), row(r + 1)]], d.skin);
                }
            }
        }
        if let Some((_, wing)) = o.extras.iter().find(|(k, _)| *k == Extra::Wings && self.worn.contains(k)) {
            for side in [-1.0f32, 1.0] {
                m.join(wing, &self.wing_place(side));
            }
        }
        m
    }

    fn wing_place(&self, side: f32) -> Place {
        let c = self.bones.chest;
        let open = lerp(1.25, 0.25, self.wings);
        let turn = c.turn.then(&Turn::yaw(side * open)).then(&Turn::roll(side * lerp(0.35, -0.25, self.wings)));
        let mut at = Place::sized(c.of(v3(0.045 * side, 0.27, -0.10)), turn, self.size);
        at.size.x *= side;
        at
    }

    /// Fiddle under the chin and the bow in the right hand.
    pub fn draw_fiddle(&self, p: &mut Painter, fiddle: &Mesh, skins: &[Skin]) {
        let chin = self.bones.chest.of(v3(-0.075, 0.335, 0.105));
        let y = (self.palm(0) - chin).unit();
        let out = V3::UP * 0.75 + self.front() * 0.35 + self.right() * 0.55;
        let z = (out - y * out.dot(y)).unit();
        p.mesh(fiddle, &Place::sized(chin, Turn { x: y.cross(z), y, z }, self.size * 1.15), skins);
        let bridge = chin + y * (0.17 * self.size) + z * (0.05 * self.size);
        let hand = self.palm(1);
        let d = (bridge - hand).unit();
        shapes::rod(p, hand - d * 0.05, 0.007, hand + d * 0.66, 0.005, Look::Wood, skins);
    }
}

fn tube(rings: &[[f32; 4]], sides: usize, wrap: Wrap) -> Mesh {
    let mut m = Mesh::default();
    add(&mut m, rings, sides, wrap, 0.0);
    m
}

fn add(m: &mut Mesh, rings: &[[f32; 4]], sides: usize, wrap: Wrap, open: f32) {
    let r: Vec<Ring> = rings.iter().map(|[y, rx, rz, z]| ring(*y, *rx, *rz, *z)).collect();
    m.tube(&r, sides, wrap, open);
}

/// Curtain around a bone: `from` and `to` are angles, 0 is the front, positive to the right and
/// around the back.
fn curtain(cols: usize, rows: usize, from: f32, to: f32, skin: Look, uv: [f32; 3], shape: impl Fn(f32, f32) -> [f32; 4]) -> Drape {
    let closed = (to - from - TAU).abs() < 0.01;
    Drape::new(cols, rows, closed, skin as usize, uv, |a, k| {
        let angle = from + (to - from) * a;
        let [rx, rz, y, z] = shape(a, k);
        v3(angle.sin() * rx, y, angle.cos() * rz + z)
    })
}

const FACES: [Look; 4] = [Look::Face, Look::FaceBlink, Look::FaceSing, Look::FaceSmile];

/// Projects the texture from the front, like a slide; the back gets its edge.
fn project(m: &mut Mesh, half: f32, top: f32, low: f32) {
    for c in &mut m.corners {
        let u = if c.at.z > 0.0 { c.at.x / half * 30.0 } else { 30.0f32.copysign(c.at.x) };
        c.uv = [(32.0 + u).clamp(1.0, 62.9), (1.0 + (top - c.at.y) / (top - low) * 62.0).clamp(0.0, 63.0)];
    }
    m.mend_back(32.0);
}

/// Head with a small nose; the face is in the middle of the texture.
fn head(skin: Look) -> Mesh {
    let w = Wrap::new(skin, 64.0, 1.0, 62.0);
    let mut m = tube(
        &[
            [0.125, 0.012, 0.012, -0.004],
            [0.112, 0.055, 0.060, -0.004],
            [0.075, 0.084, 0.096, -0.002],
            [0.025, 0.091, 0.104, 0.0],
            [-0.020, 0.088, 0.103, 0.002],
            [-0.060, 0.076, 0.095, 0.006],
            [-0.095, 0.054, 0.076, 0.014],
            [-0.120, 0.024, 0.036, 0.034],
        ],
        12,
        w,
    );
    project(&mut m, 0.092, 0.125, -0.120);
    let uv = |x: f32, y: f32| [32.0 + x * 326.0, 1.0 + (0.125 - y) * 253.0];
    let (top, tip, low) = (v3(0.0, 0.012, 0.100), v3(0.0, -0.030, 0.121), v3(0.0, -0.040, 0.100));
    for s in [-1.0f32, 1.0] {
        let wing = v3(0.016 * s, -0.034, 0.099);
        let t = [top, tip, wing];
        let u = [uv(0.0, 0.012), uv(0.0, -0.030), uv(0.016 * s, -0.034)];
        let (t, u) = if s < 0.0 { ([t[0], t[1], t[2]], u) } else { ([t[0], t[2], t[1]], [u[0], u[2], u[1]]) };
        m.tri(t, u, skin as usize);
        let t = [tip, low, wing];
        let u = [uv(0.0, -0.034), uv(0.0, -0.040), uv(0.012 * s, -0.036)];
        let (t, u) = if s < 0.0 { (t, u) } else { ([t[0], t[2], t[1]], [u[0], u[2], u[1]]) };
        m.tri(t, u, skin as usize);
    }
    m
}

fn outfit(who: Who) -> Outfit {
    match who {
        Who::Girl => girl(),
        Who::Gent => bones(true),
        Who::Lady => bones(false),
        Who::Reaper => robe(Look::Robe, Look::RobeHem, true),
        Who::Ferryman => robe(Look::Robe, Look::RobeHem, false),
        Who::Rider => rider(),
        Who::Angel => angel(),
        Who::Ghost => ghost(),
    }
}

fn girl() -> Outfit {
    let coat = |around: f32, from: f32, to: f32| Wrap::new(Look::Coat, around, from, to);
    // Body: striped top, choker with spikes, jacket that is open in front.
    let mut chest = tube(
        &[[0.345, 0.062, 0.050, 0.0], [0.325, 0.120, 0.064, 0.0], [0.280, 0.138, 0.080, 0.004], [0.200, 0.130, 0.100, 0.014], [0.130, 0.116, 0.086, 0.006], [0.050, 0.100, 0.074, 0.0], [-0.050, 0.108, 0.080, 0.0]],
        10,
        Wrap::new(Look::Top, 64.0, 2.0, 60.0),
    );
    add(&mut chest, &[[0.425, 0.041, 0.044, 0.010], [0.340, 0.046, 0.046, 0.002], [0.300, 0.09, 0.07, 0.006]], 8, Wrap::new(Look::Skin, 16.0, 0.0, 14.0), 0.0);
    add(&mut chest, &[[0.400, 0.048, 0.050, 0.008], [0.368, 0.050, 0.051, 0.006]], 8, Wrap::new(Look::Choker, 64.0, 0.0, 7.9), 0.0);
    add(&mut chest, &[[0.350, 0.075, 0.062, -0.004], [0.330, 0.138, 0.076, 0.0], [0.275, 0.152, 0.096, 0.002], [0.190, 0.150, 0.116, 0.008], [0.120, 0.136, 0.104, 0.004], [0.040, 0.122, 0.094, 0.0], [-0.070, 0.140, 0.106, 0.0]], 12, coat(64.0, 0.0, 56.0), 0.62);
    add(&mut chest, &[[0.440, 0.094, 0.078, -0.012], [0.385, 0.086, 0.072, -0.010], [0.335, 0.105, 0.070, -0.004]], 10, coat(64.0, 0.0, 14.0), 0.95);
    let hips = tube(&[[0.110, 0.108, 0.080, 0.0], [0.080, 0.120, 0.088, 0.0], [0.0, 0.134, 0.100, 0.0], [-0.070, 0.128, 0.100, 0.0], [-0.13, 0.06, 0.07, 0.0]], 10, Wrap::new(Look::Skirt, 64.0, 0.0, 40.0));

    let mut heads: Vec<Mesh> = FACES.iter().map(|f| head(*f)).collect();
    // Cap of hair with a parting in the middle; the curtain below it moves.
    let mut cap = Mesh::default();
    let tilt = |a: f32| Turn::pitch(a);
    let rings = [
        Ring { at: v3(0.0, 0.152, -0.012), turn: tilt(0.0), rx: 0.008, rz: 0.010 },
        Ring { at: v3(0.0, 0.146, -0.012), turn: tilt(0.04), rx: 0.044, rz: 0.050 },
        Ring { at: v3(0.0, 0.128, -0.010), turn: tilt(0.10), rx: 0.077, rz: 0.086 },
        Ring { at: v3(0.0, 0.098, -0.008), turn: tilt(0.16), rx: 0.099, rz: 0.108 },
        Ring { at: v3(0.0, 0.070, -0.012), turn: tilt(0.30), rx: 0.106, rz: 0.112 },
    ];
    cap.tube(&rings, 12, Wrap::new(Look::Hair, 64.0, 0.0, 15.0), 0.0);
    // Short hair at the nape, for the moments in which the wind lifts the rest.
    add(&mut cap, &[[0.086, 0.097, 0.110, -0.006], [0.025, 0.097, 0.111, -0.004], [-0.045, 0.090, 0.106, -0.004], [-0.105, 0.066, 0.084, -0.004], [-0.150, 0.050, 0.058, -0.012]], 14, Wrap::new(Look::Hair, 64.0, 14.0, 46.0), 1.35);
    for h in &mut heads {
        h.join(&cap, &Place::new(V3::ZERO, Turn::NONE));
    }
    let bob = Drape::new(19, 5, false, Look::HairTips as usize, [128.0, 10.0, 63.9], |a, k| {
        // Falls from the parting over the temples; longer in front than in the neck.
        let front = (2.0 * (a - 0.5)).abs();
        let open = lerp(0.10, 0.72, k.min(0.5) * 2.0);
        let angle = PI + (2.0 * a - 1.0) * (PI - open * front.powi(6) - 0.10);
        let long = 0.200 + 0.100 * front.powi(3);
        let y0 = 0.084 + 0.026 * front.powi(2);
        let out = 0.105 + 0.030 * (k * 2.6).sin().max(0.0);
        v3(angle.sin() * out, y0 - long * k, angle.cos() * (out + 0.008) - 0.010)
    });
    let bob = bob.with(1.5, 0.60, 1.0).around(0.06, [0.075, 0.026]);

    let skirt = curtain(14, 4, 0.0, TAU, Look::Skirt, [128.0, 2.0, 63.9], |_, k| [0.122 + 0.120 * k.powf(0.8), 0.090 + 0.125 * k.powf(0.8), 0.075 - 0.30 * k, 0.0]);
    let skirt = skirt.with(1.5, 0.85, 0.6).around(0.07, [0.055, 0.022]);
    let tails = curtain(12, 6, 0.80, TAU - 0.80, Look::CoatHem, [96.0, 4.0, 63.9], |_, k| [0.140 + 0.085 * k, 0.108 + 0.10 * k, 0.095 - 0.62 * k, 0.0]);
    let tails = tails.with(0.32, 0.9, 1.1);

    let upper = tube(&[[0.035, 0.018, 0.020, 0.0], [0.018, 0.048, 0.050, 0.0], [-0.03, 0.055, 0.060, 0.0], [-0.14, 0.049, 0.052, 0.0], [-0.285, 0.046, 0.048, 0.0]], 7, coat(32.0, 0.0, 34.0));
    let mut fore = tube(&[[0.025, 0.040, 0.042, 0.0], [-0.12, 0.048, 0.050, 0.0], [-0.205, 0.066, 0.070, 0.0]], 7, coat(32.0, 30.0, 60.0));
    // Striped like her stockings.
    add(&mut fore, &[[-0.10, 0.029, 0.031, 0.0], [-0.243, 0.025, 0.029, 0.0]], 6, Wrap::new(Look::Socks, 32.0, 0.0, 29.9), 0.0);
    let mut hand = tube(&[[0.01, 0.020, 0.024, 0.0], [-0.030, 0.024, 0.036, 0.0], [-0.075, 0.020, 0.034, 0.004], [-0.114, 0.010, 0.026, 0.006]], 8, Wrap::new(Look::Hand, 64.0, 0.0, 31.9));
    let mut thumb = Mesh::default();
    thumb.tube(&[ring(0.0, 0.011, 0.012, 0.0), ring(-0.030, 0.011, 0.011, 0.0), ring(-0.058, 0.005, 0.006, 0.0)], 5, Wrap::new(Look::Skin, 16.0, 0.0, 10.0), 0.0);
    hand.join(&thumb, &Place::new(v3(0.0, -0.030, 0.030), Turn::pitch(-0.45)));

    let thigh = tube(&[[0.03, 0.070, 0.076, 0.0], [-0.08, 0.076, 0.082, 0.0], [-0.25, 0.062, 0.066, 0.002], [-0.44, 0.048, 0.052, 0.004]], 7, Wrap::new(Look::Socks, 32.0, 0.0, 62.0));
    let mut shin = tube(&[[0.02, 0.046, 0.050, 0.004], [-0.10, 0.052, 0.058, -0.008], [-0.22, 0.044, 0.048, -0.004]], 7, Wrap::new(Look::Socks, 32.0, 0.0, 36.0));
    add(&mut shin, &[[-0.165, 0.062, 0.068, -0.004], [-0.185, 0.060, 0.066, -0.004], [-0.31, 0.050, 0.056, 0.0], [-0.43, 0.050, 0.060, 0.004]], 7, Wrap::new(Look::Boots, 32.0, 0.0, 24.0), 0.0);
    let mut foot = Mesh::default();
    foot.block(v3(0.0, -ANKLE, 0.045), v3(0.050, 0.050, 0.118), Look::Coat, 60.0);
    foot.block(v3(0.0, -ANKLE + 0.050, 0.030), v3(0.046, 0.055, 0.095), Look::Boots, 60.0);
    let mut toe = Mesh::default();
    toe.tube(&[ring(0.085, 0.040, 0.030, 0.0), ring(0.06, 0.047, 0.045, 0.0), ring(0.0, 0.047, 0.050, 0.0)], 6, Wrap::new(Look::Boots, 32.0, 14.0, 24.0), 0.0);
    foot.join(&toe, &Place::new(v3(0.0, -ANKLE + 0.045, 0.110), Turn::NONE));

    let mut extras = Vec::new();
    // Rose on the left side of the head.
    let mut rose = Mesh::default();
    for i in 0..7 {
        let a = i as f32 / 7.0 * TAU;
        let c = v3(-0.105, 0.075, 0.035);
        let d = v3(-0.35, a.sin(), a.cos()).unit();
        let (u, v) = (d * 0.030, d.cross(v3(1.0, 0.0, 0.0)).unit() * 0.020);
        rose.sheet([c + u + v, c + u * 1.9 + v3(-0.012, 0.0, 0.0), c + u - v, c], [[2.0, 2.0], [8.0, 0.0], [14.0, 2.0], [8.0, 12.0]], Look::Petal);
    }
    rose.tube(&[ring(0.016, 0.004, 0.004, 0.0), ring(0.004, 0.016, 0.016, 0.0), ring(-0.012, 0.010, 0.010, 0.0)].map(|r| Ring { at: v3(-0.116, 0.075, 0.035) + r.at, ..r }), 5, Wrap::new(Look::Petal, 12.0, 4.0, 12.0), 0.0);
    extras.push((Extra::Rose, rose));
    extras.push((Extra::Crown, crown(0.104)));
    let mut horns = Mesh::default();
    for s in [-1.0f32, 1.0] {
        let r = |x: f32, y: f32, z: f32, k: f32, a: f32| Ring { at: v3(x * s, y, z), turn: Turn::roll(a * s), rx: k, rz: k };
        horns.tube(&[r(0.105, 0.262, 0.03, 0.002, 0.1), r(0.103, 0.215, 0.02, 0.012, 0.25), r(0.080, 0.160, 0.02, 0.021, 0.6), r(0.050, 0.120, 0.02, 0.026, 0.6)], 5, Wrap::new(Look::Boots, 16.0, 0.0, 20.0), 0.0);
    }
    extras.push((Extra::Horns, horns));
    let mut wing = Mesh::default();
    wing.sheet([v3(0.0, 0.16, 0.0), v3(0.62, 0.16, -0.06), v3(0.62, -0.42, -0.10), v3(0.0, -0.42, 0.0)], [[0.0, 0.0], [63.9, 0.0], [63.9, 63.9], [0.0, 63.9]], Look::WingDark);
    extras.push((Extra::Wings, wing));
    Outfit { chest, hips, heads, upper, fore, hand, thigh, shin, foot, skirts: vec![skirt, tails], capes: vec![], hair: vec![bob], extras, legs: true }
}

/// Ring of spikes around a head.
pub(super) fn crown(r: f32) -> Mesh {
    let mut m = tube(&[[0.128, r, r * 1.08, -0.01], [0.092, r * 1.02, r * 1.10, -0.01]], 12, Wrap::new(Look::Gold, 64.0, 0.0, 12.0));
    add(&mut m, &[[0.092, r * 0.98, r * 1.06, -0.01], [0.128, r * 0.96, r * 1.04, -0.01]], 12, Wrap::new(Look::Gold, 64.0, 0.0, 12.0), 0.0);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        let c = v3(a.sin() * r, 0.120, a.cos() * r * 1.08 - 0.01);
        let side = v3(a.cos(), 0.0, -a.sin()) * 0.020;
        let h = if i % 2 == 0 { 0.072 } else { 0.045 };
        m.sheet([c - side, c + V3::UP * h, c + side, c], [[0.0, 12.0], [6.0, 0.0], [12.0, 12.0], [6.0, 12.0]], Look::Gold);
    }
    m
}

/// Ring of roses around a head.
pub(super) fn wreath(r: f32) -> Mesh {
    let mut m = Mesh::default();
    for i in 0..11 {
        let a = i as f32 / 11.0 * TAU;
        let out = v3(a.sin(), 0.25, a.cos() * 1.08).unit();
        let c = v3(a.sin() * r, 0.092 + 0.010 * (i % 2) as f32, a.cos() * r * 1.08);
        let k = if i % 3 == 0 { 0.030 } else { 0.021 };
        let (u, v) = (v3(a.cos(), 0.0, -a.sin()) * k, V3::UP * k);
        let c = c + out * 0.012;
        m.sheet([c - u + v, c + u + v, c + u - v, c - u - v], [[1.0, 1.0], [15.0, 1.0], [15.0, 15.0], [1.0, 15.0]], if i % 3 == 0 { Look::Petal } else { Look::Leaf });
    }
    m
}

pub(super) fn top_hat() -> Mesh {
    let mut hat = tube(&[[0.345, 0.096, 0.104, -0.02], [0.215, 0.080, 0.088, -0.015], [0.125, 0.084, 0.092, -0.01]], 10, Wrap::new(Look::Velvet, 64.0, 0.0, 30.0));
    hat.lid(&ring(0.345, 0.096, 0.104, -0.02), 10, true, Look::Velvet, [20.0, 20.0], 60.0);
    add(&mut hat, &[[0.150, 0.0855, 0.0935, -0.01], [0.128, 0.086, 0.094, -0.01]], 10, Wrap::new(Look::Petal, 16.0, 4.0, 10.0), 0.0);
    hat.lid(&ring(0.124, 0.150, 0.160, -0.01), 12, true, Look::Velvet, [20.0, 20.0], 60.0);
    hat.lid(&ring(0.120, 0.150, 0.160, -0.01), 12, false, Look::Velvet, [20.0, 20.0], 60.0);
    hat
}

/// Skeletons: rib cage with holes between the ribs, thin limbs with thick joints.
fn bones(gent: bool) -> Outfit {
    let b = |around: f32, from: f32, to: f32| Wrap::new(Look::Bone, around, from, to);
    let skull = |skin: Look| {
        let mut m = tube(
            &[[0.130, 0.012, 0.012, -0.012], [0.118, 0.060, 0.068, -0.012], [0.075, 0.090, 0.106, -0.008], [0.020, 0.092, 0.108, 0.0], [-0.030, 0.080, 0.100, 0.006], [-0.070, 0.060, 0.086, 0.010], [-0.110, 0.048, 0.070, 0.016], [-0.125, 0.030, 0.045, 0.024]],
            10,
            Wrap::new(skin, 64.0, 1.0, 62.0),
        );
        project(&mut m, 0.093, 0.130, -0.125);
        m
    };
    let mut chest = tube(&[[0.330, 0.050, 0.040, 0.0], [0.300, 0.110, 0.070, 0.0], [0.220, 0.135, 0.100, 0.0], [0.120, 0.120, 0.092, 0.0], [0.070, 0.085, 0.070, 0.0]], 10, Wrap::new(Look::Ribs, 64.0, 2.0, 50.0));
    chest.tube(
        &[ring(0.300, 0.108, 0.068, 0.0), ring(0.220, 0.132, 0.097, 0.0), ring(0.120, 0.117, 0.089, 0.0)].map(|r| Ring { rx: -r.rx, ..r }),
        10,
        Wrap::new(Look::Ribs, 64.0, 8.0, 44.0),
        0.0,
    );
    // Spine, neck and collar bones.
    add(&mut chest, &[[0.420, 0.020, 0.020, 0.0], [0.30, 0.022, 0.022, -0.02], [0.10, 0.024, 0.024, -0.05], [-0.12, 0.026, 0.026, -0.01]], 5, b(12.0, 0.0, 90.0), 0.0);
    let mut hips = tube(&[[0.06, 0.10, 0.05, 0.0], [0.02, 0.125, 0.075, 0.0], [-0.04, 0.09, 0.07, 0.0], [-0.07, 0.04, 0.04, 0.0]], 8, b(32.0, 0.0, 20.0));
    let limb = |l: f32, r: f32| {
        tube(&[[0.025, 0.012, 0.012, 0.0], [0.005, r * 1.75, r * 1.75, 0.0], [-0.03, r, r, 0.0], [-l * 0.5, r * 0.86, r * 0.86, 0.0], [-l + 0.03, r, r, 0.0], [-l, r * 1.7, r * 1.7, 0.0]], 5, b(12.0, 0.0, 40.0))
    };
    let mut hand = tube(&[[0.0, 0.014, 0.018, 0.0], [-0.04, 0.018, 0.032, 0.0]], 5, b(16.0, 0.0, 8.0));
    for i in 0..4 {
        hand.block(v3(0.0, -0.115 + 0.008 * (i % 2) as f32, -0.026 + 0.017 * i as f32), v3(0.006, 0.078, 0.005), Look::Bone, 60.0);
    }
    let mut foot = Mesh::default();
    foot.block(v3(0.0, -ANKLE, 0.03), v3(0.034, 0.034, 0.10), Look::Bone, 60.0);
    foot.block(v3(0.0, -ANKLE + 0.02, -0.02), v3(0.026, 0.07, 0.03), Look::Bone, 60.0);
    let (mut skirts, mut capes, mut hair) = (vec![], vec![], vec![]);
    let mut heads = vec![skull(Look::Skull)];
    let mut extras = Vec::new();
    let (mut upper, mut fore) = (limb(ARM, 0.017), limb(FORE, 0.015));
    if gent {
        // Tail coat, open in front, and a top hat.
        let coat = |around: f32, from: f32, to: f32| Wrap::new(Look::Velvet, around, from, to);
        add(&mut chest, &[[0.360, 0.066, 0.058, -0.006], [0.325, 0.160, 0.082, 0.0], [0.250, 0.170, 0.110, 0.0], [0.120, 0.145, 0.108, 0.0], [0.0, 0.120, 0.095, 0.0], [-0.08, 0.135, 0.105, 0.0]], 12, coat(64.0, 0.0, 56.0), 0.70);
        upper = tube(&[[0.035, 0.016, 0.018, 0.0], [0.015, 0.046, 0.050, 0.0], [-0.14, 0.043, 0.046, 0.0], [-0.285, 0.040, 0.042, 0.0]], 6, coat(32.0, 0.0, 34.0));
        fore = tube(&[[0.02, 0.038, 0.040, 0.0], [-0.17, 0.040, 0.042, 0.0], [-0.21, 0.046, 0.048, 0.0]], 6, coat(32.0, 30.0, 60.0));
        fore.join(&limb(FORE, 0.015), &Place::new(V3::ZERO, Turn::NONE));
        let t = curtain(8, 6, 1.5, TAU - 1.5, Look::Velvet, [64.0, 4.0, 60.0], |a, k| [0.140 + 0.05 * k, 0.108 + 0.10 * k, 0.09 - 0.72 * k + 0.10 * (2.0 * a - 1.0).abs() * k, 0.0]);
        skirts.push(t.with(0.25, 1.0, 1.0));
        extras.push((Extra::Hat, top_hat()));
    } else {
        // Ball gown and a veil.
        add(&mut chest, &[[0.270, 0.142, 0.104, 0.0], [0.200, 0.144, 0.116, 0.004], [0.100, 0.116, 0.094, 0.0], [0.0, 0.092, 0.076, 0.0], [-0.06, 0.110, 0.086, 0.0]], 12, Wrap::new(Look::Silk, 64.0, 0.0, 50.0), 0.0);
        let gown = curtain(18, 6, 0.0, TAU, Look::SilkHem, [192.0, 2.0, 63.9], |_, k| [0.105 + 0.40 * k.powf(0.75), 0.085 + 0.40 * k.powf(0.75), 0.09 - 0.98 * k, 0.0]);
        skirts.push(gown.with(0.55, 0.6, 0.8).around(0.06, [0.05, 0.04]));
        let veil = curtain(9, 6, 1.2, TAU - 1.2, Look::SilkHem, [96.0, 2.0, 63.9], |_, k| [0.100 + 0.06 * k, 0.112 + 0.10 * k, 0.095 - 0.62 * k, -0.02]);
        hair.push(veil.with(0.2, 0.4, 1.6));
        hips = Mesh::default();
        heads[0].join(&wreath(0.098), &Place::new(v3(0.0, 0.0, -0.01), Turn::NONE));
    }
    extras.push((Extra::Crown, crown(0.106)));
    if capes.is_empty() {
        capes = Vec::new();
    }
    Outfit { chest, hips, heads, upper, fore, hand, thigh: limb(THIGH, 0.022), shin: limb(SHIN, 0.019), foot, skirts, capes, hair, extras, legs: true }
}

fn bone_hand() -> Mesh {
    let mut hand = tube(&[[0.0, 0.016, 0.020, 0.0], [-0.04, 0.020, 0.036, 0.0]], 5, Wrap::new(Look::Bone, 16.0, 0.0, 8.0));
    for i in 0..4 {
        hand.block(v3(0.0, -0.125 + 0.008 * (i % 2) as f32, -0.030 + 0.019 * i as f32), v3(0.007, 0.090, 0.006), Look::Bone, 60.0);
    }
    hand
}

/// Hooded robe: the reaper and the ferryman.
fn robe(skin: Look, hem: Look, reaper: bool) -> Outfit {
    let w = |around: f32, from: f32, to: f32| Wrap::new(skin, around, from, to);
    let chest = tube(&[[0.390, 0.060, 0.056, 0.0], [0.345, 0.150, 0.086, 0.0], [0.270, 0.180, 0.116, 0.0], [0.120, 0.160, 0.124, 0.0], [-0.02, 0.140, 0.116, 0.0], [-0.10, 0.150, 0.124, 0.0]], 12, w(64.0, 0.0, 60.0));
    // Nothing but two lights in the hood.
    let mut h = tube(&[[0.10, 0.03, 0.03, 0.0], [0.07, 0.080, 0.080, 0.0], [0.0, 0.088, 0.090, 0.0], [-0.07, 0.070, 0.080, 0.0], [-0.12, 0.03, 0.04, 0.0]], 10, Wrap::new(if reaper { Look::Skull } else { Look::Void }, 64.0, 2.0, 60.0));
    project(&mut h, 0.090, 0.10, -0.12);
    let tip = if reaper { 0.235 } else { 0.215 };
    let hood = [
        Ring { at: v3(0.0, tip, -0.09), turn: Turn::pitch(0.5), rx: 0.010, rz: 0.012 },
        Ring { at: v3(0.0, 0.170, -0.035), turn: Turn::pitch(0.45), rx: 0.074, rz: 0.100 },
        Ring { at: v3(0.0, 0.110, 0.0), turn: Turn::pitch(0.34), rx: 0.124, rz: 0.146 },
        Ring { at: v3(0.0, 0.0, 0.0), turn: Turn::pitch(0.10), rx: 0.138, rz: 0.156 },
        Ring { at: v3(0.0, -0.10, -0.01), turn: Turn::pitch(0.0), rx: 0.130, rz: 0.140 },
        Ring { at: v3(0.0, -0.18, -0.02), turn: Turn::pitch(0.0), rx: 0.170, rz: 0.126 },
    ];
    let mut cap = Mesh::default();
    // Drawn from the inside too, or one looks through the hood.
    cap.tube(&hood[..3], 12, w(64.0, 0.0, 22.0), 0.001);
    cap.tube(&hood[2..], 12, w(64.0, 22.0, 56.0), 0.74);
    h.join(&cap, &Place::new(V3::ZERO, Turn::NONE));
    let long = if reaper { 1.16 } else { 1.0 };
    let skirt = curtain(18, 7, 0.0, TAU, hem, [160.0, 0.0, 63.9], |_, k| [0.145 + 0.19 * k, 0.118 + 0.19 * k, 0.10 - long * k, 0.0]);
    let skirt = skirt.with(0.22, if reaper { 0.35 } else { 0.8 }, 1.3).around(0.06, [0.05, 0.05]);
    let cape = curtain(12, 7, 1.35, TAU - 1.35, hem, [96.0, 0.0, 63.9], |_, k| [0.175 + 0.16 * k, 0.110 + 0.26 * k, 0.33 - long * 1.05 * k, 0.0]);
    let cape = cape.with(0.12, if reaper { 0.35 } else { 0.8 }, 1.7);
    let upper = tube(&[[0.04, 0.03, 0.03, 0.0], [0.01, 0.066, 0.070, 0.0], [-0.14, 0.066, 0.070, 0.0], [-0.285, 0.070, 0.074, 0.0]], 7, w(48.0, 0.0, 34.0));
    let mut fore = tube(&[[0.03, 0.060, 0.062, 0.0], [-0.10, 0.082, 0.090, 0.0], [-0.225, 0.116, 0.140, -0.02]], 8, w(48.0, 24.0, 62.0));
    add(&mut fore, &[[-0.225, -0.110, 0.132, -0.02], [-0.10, -0.076, 0.084, 0.0]], 8, Wrap::new(Look::Void, 16.0, 40.0, 60.0), 0.0);
    add(&mut fore, &[[-0.05, 0.016, 0.018, 0.0], [-0.255, 0.018, 0.020, 0.0]], 5, Wrap::new(Look::Bone, 12.0, 0.0, 20.0), 0.0);
    Outfit { chest, heads: vec![h], upper, fore, hand: bone_hand(), skirts: vec![skirt], capes: vec![cape], legs: false, ..Default::default() }
}

/// The rider who has lost his head: a high collar, a long cape, boots.
fn rider() -> Outfit {
    let w = |around: f32, from: f32, to: f32| Wrap::new(Look::Velvet, around, from, to);
    let mut chest = tube(&[[0.345, 0.060, 0.056, 0.0], [0.325, 0.150, 0.080, 0.0], [0.270, 0.172, 0.104, 0.0], [0.180, 0.156, 0.120, 0.004], [0.060, 0.126, 0.098, 0.0], [-0.08, 0.140, 0.110, 0.0]], 12, w(64.0, 0.0, 56.0));
    // What is left of the neck glows like coal.
    add(&mut chest, &[[0.420, 0.030, 0.030, 0.0], [0.400, 0.052, 0.050, 0.0], [0.340, 0.056, 0.052, 0.0]], 7, Wrap::new(Look::Ember, 16.0, 0.0, 15.0), 0.0);
    add(&mut chest, &[[0.520, 0.150, 0.120, -0.03], [0.440, 0.120, 0.096, -0.02], [0.335, 0.100, 0.080, -0.006]], 10, Wrap::new(Look::Carpet, 64.0, 0.0, 26.0), 0.85);
    for i in 0..4 {
        chest.block(v3(0.0, 0.05 + 0.065 * i as f32, 0.112 + 0.004 * i as f32), v3(0.012, 0.020, 0.010), Look::Gold, 60.0);
    }
    let hips = tube(&[[0.110, 0.126, 0.098, 0.0], [0.080, 0.134, 0.104, 0.0], [0.0, 0.140, 0.108, 0.0], [-0.10, 0.10, 0.09, 0.0]], 8, w(64.0, 0.0, 30.0));
    let cape = curtain(14, 8, 1.15, TAU - 1.15, Look::Carpet, [64.0, 0.0, 63.9], |_, k| [0.170 + 0.24 * k, 0.110 + 0.30 * k, 0.335 - 1.20 * k, -0.01]);
    let cape = cape.with(0.08, 0.55, 2.4);
    let upper = tube(&[[0.045, 0.02, 0.02, 0.0], [0.02, 0.062, 0.066, 0.0], [-0.14, 0.054, 0.058, 0.0], [-0.285, 0.050, 0.052, 0.0]], 7, w(32.0, 0.0, 34.0));
    let mut fore = tube(&[[0.02, 0.046, 0.048, 0.0], [-0.13, 0.050, 0.052, 0.0], [-0.14, 0.066, 0.070, 0.0], [-0.22, 0.048, 0.052, 0.0]], 7, w(32.0, 30.0, 60.0));
    fore.reach = 0.3;
    let hand = tube(&[[0.01, 0.026, 0.030, 0.0], [-0.050, 0.030, 0.044, 0.0], [-0.115, 0.014, 0.026, 0.008]], 6, Wrap::new(Look::Boots, 16.0, 8.0, 22.0));
    let thigh = tube(&[[0.03, 0.074, 0.080, 0.0], [-0.08, 0.082, 0.090, 0.0], [-0.44, 0.056, 0.060, 0.0]], 7, w(32.0, 0.0, 50.0));
    let shin = tube(&[[0.05, 0.074, 0.080, 0.0], [0.0, 0.064, 0.070, 0.0], [-0.30, 0.052, 0.058, 0.0], [-0.43, 0.050, 0.060, 0.0]], 7, Wrap::new(Look::Boots, 32.0, 6.0, 24.0));
    let mut foot = Mesh::default();
    foot.block(v3(0.0, -ANKLE, 0.045), v3(0.046, 0.10, 0.125), Look::Boots, 60.0);
    Outfit { chest, hips, heads: vec![], upper, fore, hand, thigh, shin, foot, skirts: vec![], capes: vec![cape], hair: vec![], extras: vec![], legs: true }
}

/// Mourning angel of white stone.
fn angel() -> Outfit {
    let w = |around: f32, from: f32, to: f32| Wrap::new(Look::Marble, around, from, to);
    let chest = tube(&[[0.420, 0.044, 0.046, 0.006], [0.345, 0.062, 0.052, 0.0], [0.325, 0.136, 0.072, 0.0], [0.270, 0.150, 0.092, 0.004], [0.200, 0.142, 0.112, 0.014], [0.060, 0.112, 0.086, 0.0], [-0.08, 0.126, 0.098, 0.0]], 10, w(64.0, 0.0, 60.0));
    let mut h = head(Look::MarbleFace);
    add(&mut h, &[[0.150, 0.012, 0.012, -0.014], [0.140, 0.064, 0.070, -0.014], [0.105, 0.100, 0.110, -0.012]], 10, w(64.0, 0.0, 16.0), 0.0);
    add(&mut h, &[[0.105, 0.100, 0.110, -0.012], [0.04, 0.112, 0.122, -0.014], [-0.05, 0.110, 0.118, -0.020], [-0.13, 0.090, 0.094, -0.03]], 12, w(64.0, 14.0, 50.0), 0.80);
    let skirt = curtain(16, 6, 0.0, TAU, Look::Marble, [128.0, 0.0, 63.0], |a, k| {
        let fold = 1.0 + 0.07 * (a * TAU * 8.0).sin() * k;
        [(0.118 + 0.17 * k) * fold, (0.092 + 0.17 * k) * fold, 0.09 - 1.03 * k, 0.0]
    });
    let skirt = skirt.with(60.0, 0.0, 0.0);
    let upper = tube(&[[0.035, 0.018, 0.020, 0.0], [0.018, 0.046, 0.048, 0.0], [-0.14, 0.042, 0.046, 0.0], [-0.285, 0.036, 0.040, 0.0]], 7, w(32.0, 0.0, 34.0));
    let fore = tube(&[[0.02, 0.036, 0.040, 0.0], [-0.25, 0.024, 0.028, 0.0]], 6, w(32.0, 30.0, 60.0));
    let hand = tube(&[[0.01, 0.022, 0.026, 0.0], [-0.040, 0.024, 0.038, 0.0], [-0.115, 0.010, 0.022, 0.008]], 5, w(16.0, 0.0, 14.0));
    let mut wing = Mesh::default();
    wing.sheet([v3(0.0, 0.62, 0.0), v3(1.05, 0.62, -0.10), v3(1.05, -0.62, -0.16), v3(0.0, -0.62, 0.0)], [[0.0, 0.0], [63.9, 0.0], [63.9, 63.9], [0.0, 63.9]], Look::Wing);
    // Heavy curls of stone on both sides of the face.
    let hair = curtain(15, 5, 0.70, TAU - 0.70, Look::Marble, [110.0, 0.0, 52.0], |a, k| {
        let wave = 1.0 + 0.10 * (a * TAU * 5.0 + k * 5.0).sin();
        [(0.104 + 0.045 * k) * wave, (0.112 + 0.045 * k) * wave, 0.090 - 0.40 * k, -0.018]
    });
    let hair = hair.with(60.0, 0.0, 0.0);
    Outfit { chest, heads: vec![h], upper, fore, hand, skirts: vec![skirt], hair: vec![hair], extras: vec![(Extra::Wings, wing)], legs: false, ..Default::default() }
}

/// The lady in white at the organ.
fn ghost() -> Outfit {
    let w = |around: f32, from: f32, to: f32| Wrap::new(Look::Silk, around, from, to);
    let chest = tube(&[[0.420, 0.040, 0.042, 0.006], [0.345, 0.062, 0.052, 0.0], [0.325, 0.130, 0.070, 0.0], [0.270, 0.142, 0.088, 0.004], [0.200, 0.134, 0.108, 0.014], [0.060, 0.104, 0.080, 0.0], [-0.08, 0.120, 0.092, 0.0]], 10, w(64.0, 0.0, 60.0));
    let mut heads: Vec<Mesh> = FACES.iter().map(|f| head(*f)).collect();
    let mut cap = Mesh::default();
    cap.tube(&[ring(0.142, 0.012, 0.012, -0.014), ring(0.134, 0.060, 0.066, -0.014), ring(0.100, 0.098, 0.108, -0.012)], 12, Wrap::new(Look::Silk, 64.0, 0.0, 13.0), 0.0);
    for h in &mut heads {
        h.join(&cap, &Place::new(V3::ZERO, Turn::NONE));
    }
    let long = curtain(15, 8, 0.62, TAU - 0.62, Look::SilkHem, [128.0, 0.0, 63.9], |_, k| [0.104 + 0.05 * k, 0.114 + 0.07 * k, 0.098 - 0.66 * k, -0.012]);
    let long = long.with(0.25, 0.25, 2.0);
    let skirt = curtain(16, 7, 0.0, TAU, Look::SilkHem, [160.0, 0.0, 63.9], |_, k| [0.110 + 0.26 * k, 0.088 + 0.26 * k, 0.09 - 1.02 * k, 0.0]);
    let skirt = skirt.with(0.35, 0.25, 1.6).around(0.05, [0.05, 0.05]);
    let upper = tube(&[[0.035, 0.018, 0.020, 0.0], [0.018, 0.046, 0.048, 0.0], [-0.14, 0.044, 0.048, 0.0], [-0.285, 0.044, 0.048, 0.0]], 7, w(32.0, 0.0, 34.0));
    let mut fore = tube(&[[0.02, 0.040, 0.044, 0.0], [-0.20, 0.080, 0.095, 0.0]], 7, w(32.0, 30.0, 60.0));
    add(&mut fore, &[[-0.08, 0.024, 0.026, 0.0], [-0.255, 0.020, 0.024, 0.0]], 5, Wrap::new(Look::Skin, 16.0, 0.0, 14.0), 0.0);
    let hand = tube(&[[0.01, 0.020, 0.024, 0.0], [-0.030, 0.024, 0.036, 0.0], [-0.110, 0.010, 0.022, 0.008]], 5, Wrap::new(Look::Skin, 16.0, 0.0, 14.0));
    Outfit { chest, heads, upper, fore, hand, skirts: vec![skirt], hair: vec![long], legs: false, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arms_reach_what_is_close_and_stay_whole_otherwise() {
        let a = v3(0.0, 1.0, 0.0);
        let (j, e) = reach(a, v3(0.2, 0.8, 0.2), 0.27, 0.25, v3(0.0, -1.0, -0.4));
        assert!((e - v3(0.2, 0.8, 0.2)).len() < 1e-3);
        assert!(((j - a).len() - 0.27).abs() < 1e-3 && ((e - j).len() - 0.25).abs() < 1e-3);
        let (j, e) = reach(a, v3(3.0, 1.0, 0.0), 0.27, 0.25, v3(0.0, -1.0, 0.0));
        assert!((e - a).len() < 0.521 && (e - j).len() < 0.2501);
    }

    #[test]
    fn feet_stand_still_while_the_body_walks_over_them() {
        let mut b = Body::new(Who::Girl, V3::ZERO, 0.0);
        let a = BarAudio::default();
        let (mut slides, mut steps) = (0, 0);
        for i in 0..600 {
            b.walk_to(v3(0.0, 0.0, 30.0), 1.2, 1.0 / 60.0);
            let old = b.feet;
            b.step(1.0 / 60.0, &a, V3::ZERO);
            for k in 0..2 {
                steps += usize::from(old[k].k >= 1.0 && b.feet[k].k < 1.0);
                if old[k].k >= 1.0 && b.feet[k].k >= 1.0 && (old[k].at - b.feet[k].at).len() > 1e-4 {
                    slides += 1;
                }
            }
            for f in 0..2 {
                assert!((b.feet[f].at - b.at).len() < 1.0, "lost a foot after {i} steps");
            }
        }
        assert_eq!(slides, 0);
        assert!(b.at.z > 9.0 && steps > 12, "{steps} steps, {} m", b.at.z);
    }
}
