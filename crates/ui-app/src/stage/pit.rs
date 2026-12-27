//! The pit: eight fans from hell who dance on their own, jump together, run circles, crash into each
//! other and carry somebody across their hands.

use std::f32::consts::{PI, TAU};

use super::actors::{CastFrame, HAIR, Layer, NO_CLIP, StageEvent, chase, sprite};
use super::director::{Cues, hash01, smoothstep};
use super::moves::{hop_arc, on_beat};
use super::puppet::{Act, Arm, Puppet, arm, wave};
use super::rig::{Affine, Skeleton, StrandFeel, V2, v2};

const CENTER: V2 = v2(2006.0, 1170.0);
const RADIUS: V2 = v2(168.0, 38.0);
/// Where the rock ends and the lava begins on the left, from the back to the front.
const SHORE: [V2; 6] = [v2(1914.0, 1090.0), v2(1856.0, 1130.0), v2(1788.0, 1170.0), v2(1756.0, 1204.0), v2(1802.0, 1234.0), v2(1810.0, 1260.0)];
/// Half a running stride plus a boot, and a bit of respect for the heat.
const STANCE: f32 = 78.0;

/// The closest place to stand with both feet on solid ground.
fn on_rock(p: V2) -> V2 {
    let y = p.y.clamp(CENTER.y - 48.0, CENTER.y + 48.0);
    let i = SHORE.windows(2).position(|w| y < w[1].y).unwrap_or(SHORE.len() - 2);
    let (a, b) = (SHORE[i], SHORE[i + 1]);
    let edge = a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y)).clamp(0.0, 1.0);
    v2(p.x.max(edge + STANCE), y)
}
/// Beats one plan lasts.
const BLOCK: f32 = 8.0;

/// What the whole pit is up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Plan {
    /// Everybody does their own thing.
    Mingle,
    /// Jumping on the beat, as a wave running around the ring.
    Pogo,
    /// Headbanging shoulder to shoulder.
    Row,
    /// Running in circles.
    Circle,
    /// Two halves back off, then run into each other.
    Wall,
    /// One is carried over the others' hands.
    Surf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Move {
    Sway,
    Nod,
    Fist,
    Horns,
    Clap,
    AirGuitar,
    TwoStep,
    Bang,
    Pogo,
    Shove,
    Hold,
    Float,
}

fn blend(a: Arm, b: Arm, t: f32) -> Arm {
    arm(a.raise + (b.raise - a.raise) * t, a.bend + (b.bend - a.bend) * t)
}

fn perform(kind: Move, b: f32, seed: f32) -> Act {
    let hit = on_beat(b);
    let (w1, w2, w4) = (wave(b), wave(b * 0.5), wave(b * 0.25 + seed));
    let lead = usize::from(seed > 0.5);
    let two = |lead_arm: Arm, other: Arm| if lead == 0 { [lead_arm, other] } else { [other, lead_arm] };
    match kind {
        Move::Sway => Act {
            sway: 0.024 * w4, crouch: 0.010 * hit, lean: 0.05 * w4, chest: 0.04 * w4, head: 0.08 * hit + 0.06 * w4,
            arms: [arm(0.30 + 0.10 * w4, 0.55), arm(0.30 - 0.10 * w4, 0.55)], ..Default::default()
        },
        // Arms crossed, nodding along: hard to impress.
        Move::Nod => Act {
            sway: 0.010 * w4, crouch: 0.008 * hit, lean: -0.04, head: -0.06 + 0.24 * hit,
            arms: [arm(0.34, -1.72), arm(0.30, -1.92)], ..Default::default()
        },
        Move::Fist => Act {
            hop: 0.012 * hop_arc(b), sway: 0.014 * w2, crouch: 0.016 + 0.026 * hit, lean: 0.04 + 0.06 * hit, chest: 0.05 * w2, head: -0.06 + 0.22 * hit,
            arms: two(arm(2.00 + 0.65 * hit, 1.05 - 0.90 * hit), arm(0.38 + 0.08 * w2, 0.80)), ..Default::default()
        },
        Move::Horns => Act {
            hop: 0.030 * hop_arc(b), sway: 0.012 * w2, crouch: 0.012 + 0.030 * hit, lean: -0.08 + 0.08 * hit, head: -0.12 + 0.22 * hit,
            arms: [arm(2.35 + 0.18 * hit, 0.55 - 0.30 * hit), arm(2.35 + 0.18 * hit, 0.55 - 0.30 * hit)], ..Default::default()
        },
        // Overhead clap on every second beat.
        Move::Clap => {
            let c = on_beat(b * 0.5 + 0.5);
            let a = blend(arm(2.30, 0.10), arm(2.72, 0.72), c);
            Act { sway: 0.020 * w2, crouch: 0.010 + 0.018 * hit, lean: -0.03, head: -0.10 + 0.12 * hit, arms: [a, a], ..Default::default() }
        }
        Move::AirGuitar => {
            let strum = wave(b * 2.0);
            Act {
                sway: 0.012 * w4, crouch: 0.050 + 0.018 * hit, lean: -0.12 + 0.16 * hit, chest: 0.05 * w2, head: -0.20 + 0.55 * hit,
                arms: [arm(1.25 + 0.10 * w2, 0.55 + 0.16 * w1), arm(0.62 + 0.05 * strum, -1.42 + 0.32 * strum)],
                feet: [v2(-0.040, 0.0), v2(0.030, -0.045 * (1.0 - hit))], ..Default::default()
            }
        }
        Move::TwoStep => Act {
            sway: 0.030 * w2, crouch: 0.026, lean: 0.10, chest: -0.12 * w2, head: 0.12 * hit,
            arms: [arm(0.62 + 0.75 * w2, 1.35), arm(0.62 - 0.75 * w2, 1.35)],
            feet: [v2(0.05 * w2, -0.15 * w2.max(0.0)), v2(-0.05 * w2, -0.15 * (-w2).max(0.0))], ..Default::default()
        },
        Move::Bang => Act {
            sway: 0.014 * w4, crouch: 0.045 + 0.034 * hit, lean: 0.14 + 0.52 * hit, chest: 0.05 + 0.16 * hit, head: -0.40 + 1.20 * hit,
            arms: [arm(0.62 - 0.10 * hit, -0.55 - 0.15 * hit), arm(0.62 - 0.10 * hit, -0.55 - 0.15 * hit)],
            feet: [v2(-0.030, 0.0), v2(0.030, 0.0)], ..Default::default()
        },
        Move::Pogo => {
            let air = hop_arc(b);
            Act {
                hop: 0.135 * air, crouch: 0.052 * hit, lean: 0.06 * hit - 0.05 * air, head: -0.12 + 0.28 * hit,
                arms: two(arm(2.65 + 0.20 * air, 0.45 - 0.30 * air), arm(1.35 + 0.55 * air, 0.95)),
                feet: [v2(0.020, -0.010) * air, v2(-0.010, -0.045) * air], ..Default::default()
            }
        }
        // Shoulder first, elbows out.
        Move::Shove => {
            let j = b + 0.30 * wave(b * 0.37 + seed);
            Act {
                hop: 0.045 * hop_arc(b), sway: 0.055 * wave(b * 0.5 + seed), crouch: 0.045 * hit, lean: 0.18 * wave(b * 0.5 + seed + 0.12), chest: 0.20 * wave(j), head: 0.22 * wave(j * 0.5 + 0.2) + 0.2 * hit,
                arms: [arm(1.15 + 0.60 * wave(j), 1.20 + 0.50 * wave(j + 0.18)), arm(1.15 + 0.60 * wave(j + 0.45), 1.20 + 0.50 * wave(j + 0.63))],
                feet: [v2(-0.02, -0.07 * w2.max(0.0)), v2(0.02, -0.07 * (-w2).max(0.0))], ..Default::default()
            }
        }
        // Holding somebody up.
        Move::Hold => Act {
            sway: 0.010 * w2, crouch: 0.020 + 0.012 * hit, head: -0.20,
            arms: [arm(2.62 + 0.10 * w1, 0.22 - 0.12 * w1), arm(2.62 - 0.10 * w1, 0.22 + 0.12 * w1)], ..Default::default()
        },
        // Being held up.
        Move::Float => Act {
            chest: 0.06 * w1, head: -0.25 + 0.10 * w2,
            arms: [arm(2.20 + 0.25 * w1, 0.45), arm(2.35 - 0.25 * w1, 0.40)],
            feet: [v2(0.05, -0.06 - 0.05 * w1), v2(-0.03, -0.06 + 0.05 * w1)], ..Default::default()
        },
    }
}

struct Fan {
    puppet: Puppet,
    hands: [[Option<usize>; 2]; 2],
    seed: u32,
    /// Place in the ring, in turns.
    slot: f32,
    tint: [f32; 3],
    /// Position on the rock, and how fast it moves.
    at: V2,
    vel: V2,
    /// 1 looks left (as painted), -1 right. Flips through zero like a paper figure.
    face: f32,
    look: f32,
    /// Side being turned to, and how long ago `look` asked for the other one.
    side: f32,
    doubt: f32,
    strides: f32,
    running: f32,
    now: Move,
    /// The pose shown last, and the one the current move is blended in from.
    shown: Act,
    from: Act,
    fade: f32,
    /// What they do when left alone, and since which block.
    solo: Move,
    block: i32,
    airborne: bool,
    /// Beats this one is behind the band.
    lag: f32,
}

impl Fan {
    fn dance(&mut self, next: Move) {
        if next != self.now {
            self.from = self.shown;
            self.now = next;
            self.fade = 0.0;
        }
    }

    /// Runs or walks towards `goal`, never faster than `top` px/s.
    fn travel(&mut self, goal: V2, top: f32, dt: f32) {
        let d = goal - self.at;
        // The rock is seen at a flat angle: moving up or down the screen covers more ground.
        let far = v2(d.x, d.y * 2.6).len();
        let want = if far > 5.0 { d * ((far * 5.0).min(top) / far) } else { v2(0.0, 0.0) };
        let k = 1.0 - (-dt / 0.09f32).exp();
        self.vel = self.vel + (want - self.vel) * k;
        self.at = on_rock(self.at + self.vel * dt);
        let speed = v2(self.vel.x, self.vel.y * 2.6).len();
        self.strides += speed * dt / (STRIDE / 0.45 * self.puppet.height);
        chase(&mut self.running, smoothstep(14.0, 60.0, speed), dt, 0.07);
        if speed > 40.0 && self.vel.x.abs() > 14.0 {
            self.look = -self.vel.x.signum();
        }
    }
}

/// How fast a figure turns around; from one side to the other is 2.
const TURN: f32 = 10.0;

/// Length of a stride as a fraction of the height.
const STRIDE: f32 = 0.42;

/// Beats a ride over the hands lasts, and where it ends.
const RIDE: f32 = 8.55;

fn across(from: V2) -> V2 {
    on_rock(v2(2.0 * CENTER.x - from.x, from.y))
}

struct Surfer {
    who: usize,
    /// Beat the ride began.
    since: f32,
}

pub struct Pit {
    fans: Vec<Fan>,
    plan: Plan,
    block: i32,
    since: f32,
    /// Turns the ring has made.
    spin: f32,
    surfer: Option<Surfer>,
    crashed: bool,
    seed: u32,
}

impl Pit {
    pub fn new(rig: impl Fn(&str) -> Result<Skeleton, String>, seed: u32) -> Result<Pit, String> {
        // Counter-clockwise from the right end; the ones with their backs to us stand in front.
        let ring: [(&str, [f32; 3]); 8] = [
            ("demon", [1.0, 1.0, 1.0]),
            ("punk", [1.0, 1.0, 1.0]),
            ("mane", [1.0, 1.0, 1.0]),
            ("bones", [1.0, 1.0, 1.0]),
            ("viking", [1.0, 1.0, 1.0]),
            ("punk", [0.80, 0.86, 1.06]),
            ("bones", [0.92, 0.90, 0.82]),
            ("viking", [0.84, 0.80, 0.86]),
        ];
        let mut fans = Vec::new();
        for (i, (name, tint)) in ring.into_iter().enumerate() {
            let sk = rig(name)?;
            let hands = ["L", "R"].map(|s| [sk.bone(&format!("hh{s}")), sk.bone(&format!("hf{s}"))]);
            let puppet = Puppet::new(sk, if name == "mane" { 0.95 } else { 0.55 }).ok_or_else(|| format!("rig {name} is not a person"))?;
            let own = seed.wrapping_add(i as u32 * 7_717);
            let slot = (i as f32 + (hash01(own ^ 911) - 0.5) * 0.30) / 8.0;
            let mut fan = Fan {
                puppet, hands, tint, slot, seed: own,
                at: CENTER, vel: v2(0.0, 0.0), face: 1.0, look: 1.0, side: 1.0, doubt: 0.0, strides: 0.0, running: 0.0,
                now: Move::Sway, shown: Act::default(), from: Act::default(), fade: 1.0, solo: Move::Sway, block: i32::MIN, airborne: false, lag: 0.0,
            };
            fan.at = on_rock(Self::ring(slot));
            fan.look = if fan.at.x < CENTER.x { -1.0 } else { 1.0 };
            (fan.face, fan.side) = (fan.look, fan.look);
            fans.push(fan);
        }
        Ok(Pit { fans, plan: Plan::Mingle, block: i32::MIN, since: 0.0, spin: 0.0, surfer: None, crashed: false, seed })
    }

    fn ring(turn: f32) -> V2 {
        CENTER + v2(RADIUS.x * (TAU * turn).cos(), RADIUS.y * (TAU * turn).sin())
    }

    fn choose(&self, cues: &Cues, block: i32) -> Plan {
        if cues.eruption_env > 0.15 {
            return Plan::Circle;
        }
        let r = hash01(self.seed ^ (block as u32).wrapping_mul(1_931) ^ 0x51);
        let menu: &[Plan] = if cues.energy_slow.max(cues.energy * 0.85) < 0.34 {
            &[Plan::Mingle]
        } else if cues.loud > 0.5 {
            &[Plan::Pogo, Plan::Circle, Plan::Wall, Plan::Surf, Plan::Row, Plan::Mingle]
        } else {
            &[Plan::Mingle, Plan::Pogo, Plan::Mingle, Plan::Surf]
        };
        let i = (r * menu.len() as f32) as usize % menu.len();
        // Nobody wants the same thing twice in a row, except standing around.
        if menu[i] == self.plan && self.plan != Plan::Mingle { menu[(i + 1) % menu.len()] } else { menu[i] }
    }

    fn solo(cues: &Cues, seed: u32, block: i32) -> Move {
        let r = hash01(seed.wrapping_mul(131).wrapping_add(block as u32));
        let menu: &[Move] = if cues.energy_slow.max(cues.loud * 0.8) < 0.30 {
            &[Move::Sway, Move::Nod, Move::Sway, Move::Clap]
        } else if cues.loud > 0.5 {
            &[Move::Horns, Move::Bang, Move::AirGuitar, Move::Fist, Move::TwoStep, Move::Shove]
        } else {
            &[Move::Fist, Move::Clap, Move::AirGuitar, Move::Nod, Move::TwoStep, Move::Horns]
        };
        menu[(r * menu.len() as f32) as usize % menu.len()]
    }

    fn begin(&mut self, plan: Plan, beat: f32) {
        // Whoever is up there gets to finish the ride.
        if self.surfer.is_none() && plan == Plan::Surf {
            // Somebody from the edge, so the ride goes all the way across.
            let edge = |i: &usize| (self.fans[*i].at.x - CENTER.x).abs();
            let who = (0..self.fans.len()).max_by(|a, b| edge(a).total_cmp(&edge(b))).unwrap_or(0);
            self.surfer = Some(Surfer { who, since: beat });
        }
        self.plan = plan;
        self.since = beat;
        self.crashed = false;
    }

    pub fn step(&mut self, cues: &Cues, dt: f32, out: &mut CastFrame) {
        let b = cues.beat;
        let block = (b / BLOCK).floor() as i32;
        let hush = cues.energy < 0.24 && self.plan != Plan::Mingle;
        if block != self.block || cues.eruption_now || hush {
            let plan = if hush { Plan::Mingle } else { self.choose(cues, block) };
            self.begin(plan, if hush || cues.eruption_now { b } else { block as f32 * BLOCK });
            self.block = block;
        }
        let into = b - self.since;
        let per_beat = 60.0 / cues.bpm.max(60.0);
        if self.plan == Plan::Circle {
            // Everybody first bolts, then the ring turns.
            self.spin += dt * (0.20 + 0.10 * cues.eruption_env) * smoothstep(0.0, 2.0, into);
        }
        let mut surfing = self.surfer.as_ref().map(|s| (s.who, b - s.since));
        if let Some((who, t)) = surfing.filter(|(_, t)| !(0.0..RIDE).contains(t)) {
            (self.surfer, surfing) = (None, None);
            if t >= RIDE {
                let f = &mut self.fans[who];
                f.at = across(f.at);
                out.events.push(StageEvent::Dust { at: f.at, power: 0.8 });
            }
        }

        // Wall of death: back off, glare, charge, collide.
        let charge = smoothstep(4.0, 4.2, into);
        if self.plan == Plan::Wall && into > 5.0 && !self.crashed {
            self.crashed = true;
            out.events.push(StageEvent::Shake(0.30));
            for i in 0..5 {
                out.events.push(StageEvent::Dust { at: CENTER + v2((i as f32 - 2.0) * 34.0, (i % 2) as f32 * 14.0), power: 1.0 });
            }
        }

        let n = self.fans.len() as f32;
        for (i, f) in self.fans.iter_mut().enumerate() {
            let r = hash01(f.seed);
            let turn = f.slot + self.spin;
            let home = Self::ring(turn);
            let left = i as f32 >= n * 0.25 && (i as f32) < n * 0.75;
            let side = if left { -1.0 } else { 1.0 };
            let inward = if f.at.x < CENTER.x - 6.0 { -1.0 } else if f.at.x > CENTER.x + 6.0 { 1.0 } else { f.look };
            // Nobody is perfectly on the grid, and a jumping crowd ripples around the ring.
            let lag = if self.plan == Plan::Pogo { 0.22 * (turn * TAU).sin() } else { (r - 0.5) * 0.14 };
            chase(&mut f.lag, lag, dt, 0.3);
            let own = b - f.lag;
            let ride = surfing.filter(|(who, _)| *who == i).map(|(_, t)| t);
            let (goal, top, step) = match self.plan {
                Plan::Mingle => {
                    let solo_block = ((b + r * BLOCK) / BLOCK).floor() as i32;
                    if solo_block != f.block {
                        f.block = solo_block;
                        f.solo = Self::solo(cues, f.seed, solo_block);
                    }
                    f.look = inward;
                    (home, 90.0, f.solo)
                }
                Plan::Pogo => {
                    f.look = inward;
                    (home, 120.0, Move::Pogo)
                }
                Plan::Row => {
                    // Two rows, everybody looking at the singer's side.
                    let col = (i / 2) as f32 - 1.5;
                    let row = (i % 2) as f32;
                    f.look = 1.0;
                    (CENTER + v2(col * 88.0 + row * 40.0 + 4.0, -22.0 + 44.0 * row), 190.0, Move::Bang)
                }
                Plan::Circle => {
                    (Self::ring(turn + 0.05), 520.0, if into < 1.0 { Move::Pogo } else { Move::Shove })
                }
                Plan::Wall => {
                    let depth = ((i * 5) % 8) as f32 / 7.0 - 0.5;
                    let far = CENTER + v2(side * (132.0 + 40.0 * r), depth * 66.0);
                    let close = CENTER + v2(side * (22.0 + 62.0 * r), depth * 62.0);
                    let clash = into > 5.0;
                    if into < 4.0 && f.running < 0.3 || clash {
                        f.look = side;
                    }
                    let step = if clash { Move::Shove } else if into > 2.0 { Move::Fist } else { Move::Nod };
                    (far.lerp(close, charge), if charge > 0.0 { 460.0 } else { 170.0 }, step)
                }
                Plan::Surf => {
                    f.look = inward;
                    (Self::ring(turn).lerp(CENTER + v2(home.x - CENTER.x, 0.0), 0.35), 110.0, Move::Hold)
                }
            };
            // Hands go up for the surfer whatever the plan is, but only near them.
            let step = if surfing.is_some_and(|(who, t)| who != i && t < 8.2 && self.plan != Plan::Circle) { Move::Hold } else { step };
            let goal = on_rock(goal);
            f.dance(if ride.is_some() { Move::Float } else { step });
            if ride.is_some() {
                f.look = f.side;
                chase(&mut f.running, 0.0, dt, 0.10);
                f.vel = v2(0.0, 0.0);
            } else {
                f.travel(goal, top, dt);
            }
            // Everybody has their own reaction time: a pit turning around as one would be a row of
            // paper edges for a moment.
            f.doubt = if f.look == f.side { 0.0 } else { f.doubt + dt };
            if f.doubt > 0.45 * hash01(f.seed ^ 0x3F) * (1.0 - 0.6 * f.running) {
                f.side = f.look;
            }
            f.face += (f.side - f.face).clamp(-TURN * dt, TURN * dt);

            f.fade = (f.fade + dt / 0.28).min(1.0);
            let half = if cues.bpm > 165.0 { 0.5 } else { 1.0 };
            f.shown = Act::mix(&f.from, &perform(f.now, own * half, r), smoothstep(0.0, 1.0, f.fade));
            let mut act = f.shown;
            let gusto = 0.70 + 0.32 * cues.energy + 0.22 * cues.eruption_env;
            act.hop *= gusto;
            act.head *= gusto;
            act.lean *= gusto;
            act.sway *= gusto;
            if f.running > 0.01 {
                // Running: legs cycle with the distance covered, arms pump against them.
                let p = f.strides;
                let run = Act {
                    hop: 0.016 + 0.016 * wave(p * 2.0), crouch: 0.030, lean: 0.24, chest: 0.10 * wave(p), head: -0.10,
                    arms: [arm(0.45 + 0.85 * wave(p + 0.1), 1.35), arm(0.45 - 0.85 * wave(p + 0.1), 1.35)],
                    feet: f.puppet.run_cycle(p, STRIDE), ..Default::default()
                };
                act = Act::mix(&act, &run, f.running);
            }
            act.jaw = match f.now {
                Move::Nod | Move::Sway => 0.1,
                _ => 0.35 + 0.65 * on_beat(own * half) * cues.energy,
            };

            f.puppet.apply(&act, v2(0.0, 0.0), Default::default());
            let horns = matches!(f.now, Move::Horns | Move::Clap | Move::Hold | Move::Float) || f.now == Move::Pogo && r > 0.4;
            for (side, bones) in f.hands.iter().enumerate() {
                f.puppet.show(bones, usize::from(!horns), side, 0.0);
            }
            let hair = StrandFeel { force: v2(-0.35 * f.vel.x * f.face, 200.0), max_bend: 0.55, ..HAIR };
            f.puppet.swing_hair(dt, hair);

            let depth = ((f.at.y - CENTER.y) / RADIUS.y).clamp(-1.3, 1.3);
            let scale = 0.94 + 0.10 * depth;
            let flip = if f.face.abs() < 0.10 { 0.10 * f.side } else { f.face };
            let mut at = f.at;
            let mut place = Affine::pivot(f.puppet.ground, at, 0.0, v2(flip * scale, scale));
            let mut shadow = 58.0 * scale * (1.0 - 1.8 * act.hop);
            if let Some(t) = ride {
                // Up onto the hands, across the pit on a bumpy ride, and back on both feet.
                let up = smoothstep(0.0, 1.3, t) * (1.0 - smoothstep(7.2, 8.5, t));
                let way = smoothstep(0.2, 7.6, t);
                at = f.at.lerp(across(f.at), way);
                let hip = f.puppet.sk.joint(f.puppet.root);
                let stand = f.puppet.ground.y - hip.y;
                let carried = 1.10 * f.puppet.height + 7.0 * wave(b) + 5.0 * wave(b * 0.63);
                let arc = 40.0 * (PI * up).sin();
                let lift = stand + (carried - stand) * up + arc;
                let roll = (0.5 * PI * up + 0.10 * wave(b * 0.5) * up) * f.side;
                let off = (hip.x - f.puppet.ground.x) * flip * (1.0 - up);
                place = Affine::pivot(hip, at + v2(off, -lift) * scale, roll, v2(flip * scale, scale));
                shadow *= 1.0 - 0.6 * up;
                // Drawn between the back and the front row.
                at.y = at.y + (CENTER.y + 2.0 - at.y) * up;
            }
            let mut s = sprite(&f.puppet.sk, &f.puppet.pose, &place, Layer::Ground);
            let far = 0.5 - 0.5 * depth.clamp(-1.0, 1.0);
            s.look = [0.60, 0.0, 0.02 + 0.15 * far, NO_CLIP];
            s.tint = [f.tint[0] * (1.0 - 0.10 * far), f.tint[1] * (1.0 - 0.14 * far), f.tint[2] * (1.0 - 0.10 * far), 1.0];
            s.shadow = Some((at + v2(0.0, 4.0), shadow));
            out.sprites.push(s);

            let airborne = act.hop > 0.035;
            let landed = f.airborne && !airborne && ride.is_none();
            f.airborne = airborne;
            let kicked_up = f.running > 0.6 && hash01(f.seed ^ (f.strides * 2.0) as u32) < 0.7 && (f.strides * 2.0).fract() < dt / per_beat * 2.0;
            if landed || kicked_up {
                // Sixteen running boots would hide everybody in a cloud.
                out.events.push(StageEvent::Dust { at: f.at, power: if landed { 0.32 } else { 0.10 } });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody burns their boots, wherever a dance takes them.
    #[test]
    fn no_foot_ever_touches_the_lava() {
        let rigs = super::super::assets::skeletons().unwrap();
        let maps = super::super::assets::decode_art().unwrap().maps;
        let lava = |p: V2| maps.rgba[((p.y as i32 / 2 * maps.width + p.x as i32 / 2) * 4) as usize] > 40;
        assert!(lava(v2(1700.0, 1180.0)) && !lava(CENTER), "the lava map moved");
        let mut closest = f32::MAX;
        for seed in 1..5 {
            let mut pit = Pit::new(|n| rigs.get(n).cloned().ok_or_else(|| n.to_owned()), seed).unwrap();
            let mut frame = CastFrame::default();
            for i in 0..60 * 100 {
                let t = i as f32 / 60.0;
                let erupting = (40.0..51.0).contains(&t);
                let energy = if t < 70.0 { 0.95 } else { 0.45 };
                let cues = Cues {
                    energy, energy_slow: energy, loud: smoothstep(0.48, 0.74, energy), beat: t * 2.6, bpm: 156.0,
                    eruption: erupting.then_some(t - 40.0), eruption_env: if erupting { 1.0 } else { 0.0 }, eruption_now: i == 2_400, ..Default::default()
                };
                frame.sprites.clear();
                pit.step(&cues, 1.0 / 60.0, &mut frame);
                for (f, drawn) in pit.fans.iter().zip(&frame.sprites) {
                    for side in ["L", "R"] {
                        let b = f.puppet.sk.bone(&format!("ft{side}")).unwrap();
                        let (x, y, q) = (drawn.bones[b * 2], drawn.bones[b * 2 + 1], f.puppet.sk.joints[b].tip);
                        let foot = v2(x[0] * q.x + x[1] * q.y + x[2], y[0] * q.x + y[1] * q.y + y[2]);
                        if f.now == Move::Float && foot.y < f.at.y - 70.0 {
                            continue; // carried by the others
                        }
                        // Straight down to the rock, also while the foot is in the air.
                        let foot = v2(foot.x, foot.y.max(f.at.y));
                        assert!(!lava(foot), "{:?} steps into the lava at {foot:?} during {:?}, {t} s", f.now, pit.plan);
                        let gap = (0..60).find(|d| lava(foot - v2(*d as f32, 0.0))).unwrap_or(60);
                        closest = closest.min(gap as f32);
                    }
                }
            }
        }
        assert!(closest >= 8.0, "somebody's toes were {closest} px from the lava");
    }

    #[test]
    fn everybody_stays_on_the_rock_and_on_their_feet() {
        let rigs = super::super::assets::skeletons().unwrap();
        let mut seen = Vec::new();
        for seed in 1..6 {
            let mut pit = Pit::new(|n| rigs.get(n).cloned().ok_or_else(|| n.to_owned()), seed).unwrap();
            let mut heads = [None; 8];
            for i in 0..60 * 90 {
                let energy = if (i / 1200) % 2 == 0 { 0.95 } else { 0.45 };
                let cues = Cues { energy, energy_slow: energy, loud: smoothstep(0.48, 0.74, energy), beat: i as f32 / 60.0 * 2.3, bpm: 138.0, ..Default::default() };
                let mut frame = CastFrame::default();
                pit.step(&cues, 1.0 / 60.0, &mut frame);
                assert_eq!(frame.sprites.len(), 8);
                if !seen.contains(&pit.plan) {
                    seen.push(pit.plan);
                }
                for ((old, f), drawn) in heads.iter_mut().zip(&pit.fans).zip(&frame.sprites) {
                    let p = &f.puppet;
                    let (x, y) = (drawn.bones[p.head * 2], drawn.bones[p.head * 2 + 1]);
                    let top = p.sk.joints[p.head].tip;
                    let head = v2(x[0] * top.x + x[1] * top.y + x[2], y[0] * top.x + y[1] * top.y + y[2]);
                    if let Some(old) = old.replace(head) {
                        assert!((head - old).len() < 24.0, "{:?} pops by {} px during {:?}", f.now, (head - old).len(), pit.plan);
                    }
                    let d = f.at - CENTER;
                    assert!(d.x.abs() < 200.0 && d.y.abs() < 50.0, "{:?} pushed somebody to {d:?}", pit.plan);
                    assert!(f.vel.len() < 700.0);
                }
            }
        }
        assert_eq!(seen.len(), 6, "only saw {seen:?}");
    }
}
