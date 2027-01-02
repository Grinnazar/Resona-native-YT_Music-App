//! What beasts with wings have in common: skin that stretches between bones, wings that fold like a
//! fan, necks and tails that follow the body like a whip, and feet that stand still while they carry.
//! [`Winged`] puts all of that together; the dragon, the griffin and the others give it paper and manners.
//!
//! Everything here lives in the beast's own space: x points to where it looks, y up, its feet are at zero.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::Deed;
use crate::progress_bar::scene::rng::{Rgb, Rng, Spring, ease, lerp, noise1, smoothstep};
use crate::tale::saga::film::{Air as Lit, Film, Glow, Place, Quat, Tone, v3};
use crate::tale::saga::paper::{Desk, Line, Model, Paint, cross, lay};
use crate::tale::saga::puppet::{Body, Cut, Scene, reach, stand};

// ============================================================================
// Places
// ============================================================================

/// At a pin, turned by `a`.
pub fn pin(at: Vec2, a: f32) -> Place {
    Place::new(v3(at.x, at.y, 0.0), Quat::about(v3(0.0, 0.0, 1.0), a), 1.0)
}

/// From its two sides. They never become nothing, because the light has to know where a sheet faces.
fn flat(x: Vec2, y: Vec2, at: Vec2) -> Place {
    let some = |v: Vec2, other: Vec2| if v.length_sq() < 1e-6 { other * 1e-3 } else { v };
    let (x, y) = (some(x, vec2(1.0, 0.0)), some(y, vec2(0.0, 1.0)));
    Place([[x.x, y.x, 0.0, at.x], [x.y, y.y, 0.0, at.y], [0.0, 0.0, 1.0, 0.0]])
}

/// For a sheet cut from x = 0 to 1: from `a` to `b`. A bone that points to the viewer looks shorter, never thinner.
pub fn bone(a: Vec2, b: Vec2) -> Place {
    let d = b - a;
    flat(d, vec2(-d.y, d.x) / d.length().max(1e-4), a)
}

/// Skin between three points: what was at `from` when it was cut is at `to` now.
pub fn skin(from: &[Vec2; 3], to: &[Vec2; 3]) -> Place {
    let (a, b, c, d) = (from[1] - from[0], from[2] - from[0], to[1] - to[0], to[2] - to[0]);
    let k = cross(a, b);
    let k = if k.abs() < 1e-4 { 1e-4 } else { k };
    let (x, y) = ((c * b.y - d * a.y) / k, (d * a.x - c * b.x) / k);
    flat(x, y, to[0] - x * from[0].x - y * from[0].y)
}

/// A finished sheet that was cut `long` metres long, now 1 long, for [`bone`] and [`Strip`].
pub fn unit(desk: Desk, long: f32) -> Model {
    let mut m = desk.model();
    for c in &mut m.corners {
        c.at[0] /= long;
    }
    m
}

// ============================================================================
// Necks and tails
// ============================================================================

/// How a [`Whip`] wants to lie, and how hard it tries.
pub struct Hold<'a> {
    /// Direction of its first link.
    pub base: f32,
    /// How far every link is turned against the one before it.
    pub bend: &'a dyn Fn(usize) -> f32,
    /// Strength of its muscles at the root and at the tip, in swings per second.
    pub hz: [f32; 2],
    pub damping: f32,
    /// Weight, and what it feels when its root is torn along.
    pub push: Vec2,
    /// How far a joint can be forced away from where it wants to be.
    pub give: f32,
    /// No part of it is faster than this, in metres per second.
    pub fast: f32,
    /// Height of the ground under a point; it falls on that.
    pub floor: Option<&'a dyn Fn(f32) -> f32>,
}

/// A row of points, each on a spring at the one before it: what the body does runs through it to the tip.
pub struct Whip {
    /// Seen from its root.
    pub p: Vec<Vec2>,
    v: Vec<Vec2>,
    pub link: f32,
    /// Half its width at the root and at the tip: that far it stays above the ground.
    pub half: [f32; 2],
}

impl Whip {
    /// It begins where it wants to lie: `way` is the direction of its first link, `bend` as in [`Hold`].
    pub fn new(links: usize, long: f32, half: [f32; 2], way: f32, bend: &dyn Fn(usize) -> f32) -> Self {
        let link = long / links as f32;
        let (mut p, mut way) = (vec![Vec2::ZERO], way);
        for i in 1..=links {
            way += bend(i);
            p.push(p[i - 1] + Vec2::angled(way) * link);
        }
        Self { p, v: vec![Vec2::ZERO; links + 1], link, half }
    }

    pub fn tip(&self) -> Vec2 {
        self.p[self.p.len() - 1]
    }

    /// Direction of its end.
    pub fn end(&self) -> f32 {
        let n = self.p.len();
        (self.p[n - 1] - self.p[n - 2]).angle()
    }

    /// A blow: the tip feels it most.
    pub fn kick(&mut self, by: Vec2) {
        let n = self.v.len() as f32;
        for (i, v) in self.v.iter_mut().enumerate() {
            *v += by * (i as f32 / n);
        }
    }

    pub fn step(&mut self, dt: f32, hold: &Hold<'_>) {
        if dt <= 0.0 {
            return;
        }
        let steps = (dt * 120.0).ceil().clamp(1.0, 12.0);
        let h = dt / steps;
        let n = self.p.len();
        // The harder it is held, the harder its joints are.
        let yields = (-h * (1.2 * hold.hz[0] * hold.hz[0]).max(26.0)).exp();
        for _ in 0..steps as usize {
            let mut way = hold.base;
            for i in 1..n {
                let t = i as f32 / (n - 1) as f32;
                let wish = Vec2::angled(way + (hold.bend)(i));
                let goal = self.p[i - 1] + wish * self.link;
                let w = TAU * lerp(hold.hz[0], hold.hz[1], t);
                // The same implicit spring as [`Spring`], in both directions at once.
                let (f, k) = (1.0 + 2.0 * h * hold.damping * w, h * w * w);
                let old = self.p[i];
                let mut x = (old * f + (self.v[i] + hold.push * h) * h + goal * (h * k)) / (f + h * k);
                let d = x - self.p[i - 1];
                let off = cross(wish, d).atan2(wish.dot(d));
                // Too far: it is pushed back, but not at once, because everything beyond it is heavy too.
                let over = off.abs() - hold.give;
                let d = if over > 0.0 { Vec2::angled(wish.angle() + (hold.give + over * yields).copysign(off)) } else { d / d.length().max(1e-4) };
                x = self.p[i - 1] + d * self.link;
                let went = x - old;
                if went.length() > hold.fast * h {
                    // Without this the end of a falling neck would crack like a whip.
                    x = self.p[i - 1] + (old + short(went, hold.fast * h) - self.p[i - 1]).normalized() * self.link;
                }
                let mut v = short((x - old) / h, hold.fast);
                if let Some(floor) = hold.floor {
                    let low = floor(x.x) + lerp(self.half[0], self.half[1], t);
                    if x.y < low {
                        x.y = low;
                        v = vec2(v.x * 0.6, v.y.abs() * 0.22);
                    }
                }
                self.v[i] = v;
                self.p[i] = x;
                way = (x - self.p[i - 1]).angle();
            }
        }
    }
}

/// Everything that is glued to a neck or a tail; it bends with it.
pub struct Strip {
    /// For a beast that looks to the right, and the same upside down for the other side.
    model: [Arc<Model>; 2],
    long: f32,
}

impl Strip {
    /// It lies straight on the desk, from x = 0 to `long`.
    pub fn new(desk: Desk, long: f32) -> Self {
        let m = unit(desk, long);
        let mut other = Desk::new(0.0);
        other.glue(&m, lay(0.0, 0.0).wide(-1.0, 1.0).turn(PI));
        Self { model: [Arc::new(m), other.done()], long }
    }

    /// `points` in the space of `root`, from depth `z[0]` to `z[1]`.
    pub fn draw(&self, film: &mut Film, root: &Place, points: &[Vec2], z: [f32; 2], tone: &Tone, cut: Option<&Cut>) {
        self.part(film, &rows(root, points, z), false, area(root), tone, cut);
    }

    /// Folded once, as paper can be: from `fold` on (0 is its root, 1 its tip) the strip comes back in front
    /// of itself, along `back`, at the depth `front`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_folded(&self, film: &mut Film, root: &Place, points: &[Vec2], back: &[Vec2], fold: f32, z: [f32; 2], front: f32, tone: &Tone, cut: Option<&Cut>) {
        let n = points.len();
        let way = fold.clamp(0.0, 1.0) * (n - 1) as f32;
        let k = (way as usize).min(n - 2);
        let mut first = rows(root, points, z);
        let mut second = rows(root, back, [front, front]);
        // What belongs to the other half is gathered in the fold and has no width.
        let between = |r: &[[f32; 4]]| -> [f32; 4] { std::array::from_fn(|x| lerp(r[k][x], r[k + 1][x], way - k as f32)) };
        let (a, b) = (between(&first), between(&second));
        first[k + 1] = a;
        second[k] = b;
        for r in &mut first[(k + 2).min(n)..] {
            *r = [a[0], a[1], a[2], 0.0];
        }
        for r in &mut second[..k] {
            *r = [b[0], b[1], b[2], 0.0];
        }
        self.part(film, &first, false, area(root), tone, cut);
        self.part(film, &second, true, area(root), tone, cut);
    }

    fn part(&self, film: &mut Film, rows: &[[f32; 4]], over: bool, area: f32, tone: &Tone, cut: Option<&Cut>) {
        let n = rows.len();
        let model = &self.model[usize::from((area < 0.0) != over)];
        let Some(c) = cut else {
            self.lay(film, model, rows, area, tone);
            return;
        };
        for side in [1.0f32, -1.0] {
            let over = |r: &[f32; 4]| (vec2(r[0], r[1]) - c.at).dot(c.across) * side;
            let half = c.half(side);
            // Everything beyond the cut is gathered in it and has no width.
            let part: Vec<[f32; 4]> = (0..n)
                .filter_map(|i| {
                    let near = (0..n).filter(|j| over(&rows[*j]) >= 0.0).min_by_key(|j| j.abs_diff(i))?;
                    let mut q = rows[near];
                    if near != i {
                        let next = rows[if i > near { near + 1 } else { near - 1 }];
                        let (a, b) = (over(&q), over(&next));
                        let k = (a / (a - b).max(1e-4)).clamp(0.0, 1.0);
                        q = std::array::from_fn(|x| lerp(q[x], next[x], k));
                        q[3] = 0.0;
                    }
                    Some(half.point(v3(q[0], q[1], q[2])).with(q[3]))
                })
                .collect();
            self.lay(film, model, &part, area, tone);
        }
    }

    fn lay(&self, film: &mut Film, model: &Arc<Model>, rows: &[[f32; 4]], area: f32, tone: &Tone) {
        let at = film.pieces.len();
        film.chain(model, rows, 0.0, tone);
        // The third number is its length: with that the fibres are as fine as in every other sheet.
        let row = film.pieces.get(at).map(|p| p.row + 2);
        if let Some(how) = row.and_then(|r| film.rows.get_mut(r)) {
            how[2] = self.long * area.abs().sqrt();
        }
    }
}

/// How large a square of one metre is at this place; below zero when it looks to the other side.
fn area(root: &Place) -> f32 {
    let m = root.0;
    m[0][0] * m[1][1] - m[0][1] * m[1][0]
}

/// Points of a strip on the stage, and how wide it is there: while it turns around like a card, what stands
/// upright gets narrower and what lies does not.
fn rows(root: &Place, points: &[Vec2], z: [f32; 2]) -> Vec<[f32; 4]> {
    let (m, n) = (root.0, points.len());
    (0..n)
        .map(|i| {
            let d = (points[(i + 1).min(n - 1)] - points[i.saturating_sub(1)]).normalized();
            let way = vec2(m[0][0] * d.x + m[0][1] * d.y, m[1][0] * d.x + m[1][1] * d.y);
            root.point(v3(points[i].x, points[i].y, lerp(z[0], z[1], i as f32 / (n - 1).max(1) as f32))).with(area(root).abs() / way.length().max(1e-3))
        })
        .collect()
}

// ============================================================================
// Wings
// ============================================================================

/// Where the bones of a wing point, in its own plane: from straight ahead against the clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spread {
    pub arm: f32,
    pub fore: f32,
    /// The first finger, and from there to the last one.
    pub hand: f32,
    pub fan: f32,
}

impl Spread {
    pub fn mix(self, o: Spread, k: f32) -> Spread {
        Spread { arm: lerp(self.arm, o.arm, k), fore: lerp(self.fore, o.fore, k), hand: lerp(self.hand, o.hand, k), fan: lerp(self.fan, o.fan, k) }
    }
}

pub const FINGERS: usize = 5;

/// Where the joints of a wing are seen.
#[derive(Debug, Clone, Copy)]
pub struct Joints {
    pub shoulder: Vec2,
    pub elbow: Vec2,
    pub wrist: Vec2,
    pub tips: [Vec2; FINGERS],
}

/// A wing beats towards the viewer and away from him. On flat paper that is a wing that gets shorter,
/// turns over and gets longer again below the body.
pub struct Wing {
    /// Length of the arm, the forearm and the fingers.
    pub bones: [f32; 2],
    pub fingers: [f32; FINGERS],
    now: [Spring; 4],
    /// How far arm, forearm, first and last finger are raised: 1 upright, 0 level, -1 hanging down.
    rise: [Spring; 4],
    twist: Spring,
}

impl Wing {
    pub fn new(bones: [f32; 2], fingers: [f32; FINGERS], start: Spread) -> Self {
        let at = |x: f32| Spring { x, v: 0.0 };
        Self { bones, fingers, now: [at(start.arm), at(start.fore), at(start.hand), at(start.fan)], rise: [at(1.0); 4], twist: at(0.0) }
    }

    /// `quick`: how hard it pulls. The arm goes first, the tip follows late.
    pub fn step(&mut self, dt: f32, to: Spread, rise: f32, twist: f32, quick: f32) {
        for (i, goal) in [to.arm, to.fore, to.hand, to.fan].into_iter().enumerate() {
            self.now[i].step(goal, quick * [1.0, 0.92, 0.80, 0.72][i], 0.62, dt);
        }
        let mut goal = rise;
        for (i, r) in self.rise.iter_mut().enumerate() {
            goal = r.step(goal, [7.0, 4.6, 3.6, 3.0][i] * (0.45 + 0.35 * quick).min(1.6), 0.74, dt);
        }
        self.twist.step(twist, 3.0, 0.9, dt);
    }

    /// Something shakes it.
    pub fn kick(&mut self, by: f32) {
        self.now[2].v += by;
        self.now[3].v += by * 0.8;
    }

    pub fn joints(&self, shoulder: Vec2) -> Joints {
        let [arm, fore, hand, fan] = self.now.map(|s| s.x);
        let seen = |a: f32, long: f32, k: f32| vec2(a.cos() * long, a.sin() * long * k.clamp(-1.0, 1.0) + a.cos() * long * self.twist.x);
        let elbow = shoulder + seen(arm, self.bones[0], self.rise[0].x);
        let wrist = elbow + seen(fore, self.bones[1], self.rise[1].x);
        let tips = std::array::from_fn(|i| {
            let t = i as f32 / (FINGERS - 1) as f32;
            wrist + seen(hand + fan.max(0.05) * t, self.fingers[i], lerp(self.rise[2].x, self.rise[3].x, t))
        });
        Joints { shoulder, elbow, wrist, tips }
    }

    /// Joints of a wing that is held exactly like this: for cutting its skin.
    pub fn held(bones: [f32; 2], fingers: [f32; FINGERS], s: Spread) -> Joints {
        Self::new(bones, fingers, s).joints(Vec2::ZERO)
    }
}

/// Where a wing is in its stroke: how high, how far folded, and how hard it presses on the air.
/// Down is fast and stretched, up is slow and folded.
#[derive(Debug, Clone, Copy)]
pub struct Stroke {
    pub rise: f32,
    pub fold: f32,
    pub press: f32,
}

pub fn stroke(beat: f32) -> Stroke {
    const DOWN: f32 = 0.40;
    let t = beat.rem_euclid(1.0);
    if t < DOWN {
        let k = t / DOWN;
        Stroke { rise: (PI * k).cos(), fold: 0.12 * (1.0 - k), press: (PI * k).sin() }
    } else {
        let k = (t - DOWN) / (1.0 - DOWN);
        Stroke { rise: -(PI * k).cos(), fold: (PI * k.powf(0.8)).sin().max(0.0) + 0.12 * k, press: -0.42 * (PI * k).sin() }
    }
}

// ============================================================================
// Feet
// ============================================================================

struct Foot {
    /// Where it stands when nothing happens, and when it is its turn to be lifted.
    rest: f32,
    turn: f32,
    at: Vec2,
    from: Vec2,
    /// Its way through the air; 1 when it stands.
    way: f32,
    long: f32,
}

/// Feet that stand still on the ground until the body has gone too far ahead of them.
pub struct Feet {
    list: Vec<Foot>,
    clock: f32,
    /// How far a foot goes ahead of its place and stays behind it, and how high it is lifted.
    reach: f32,
    lift: f32,
}

impl Feet {
    /// Of every foot: its place, and its turn from 0 to 1.
    pub fn new(places: &[(f32, f32)], reach: f32, lift: f32) -> Self {
        Self { list: places.iter().map(|(rest, turn)| Foot { rest: *rest, turn: *turn, at: vec2(*rest, 0.0), from: Vec2::ZERO, way: 1.0, long: 0.4 }).collect(), clock: 0.0, reach, lift }
    }

    pub fn at(&self, i: usize) -> Vec2 {
        self.list[i].at
    }

    /// 0 while it stands, up to 1 when it is highest in the air.
    pub fn lifted(&self, i: usize) -> f32 {
        (PI * self.list[i].way.clamp(0.0, 1.0)).sin().max(0.0)
    }

    /// All of them under the body again: after a flight.
    pub fn gather(&mut self, ground: &dyn Fn(f32) -> f32) {
        for f in &mut self.list {
            (f.at, f.way) = (vec2(f.rest, ground(f.rest)), 1.0);
        }
    }

    /// `pace`: how fast the body goes ahead. Returns how many feet came down in this moment.
    pub fn step(&mut self, dt: f32, pace: f32, ground: &dyn Fn(f32) -> f32) -> usize {
        let go = pace.abs();
        let goes = go > self.reach * 0.3;
        let quick = smoothstep(self.reach * 1.5, self.reach * 7.0, go);
        let duty = lerp(0.72, 0.44, quick);
        let reach = self.reach * lerp(0.72, 1.2, quick);
        let stride = 2.0 * reach / duty;
        self.clock += go * dt / stride;
        let mut busy = self.list.iter().any(|f| f.way < 1.0);
        let mut down = 0;
        for f in &mut self.list {
            let off = f.at.x - f.rest;
            if off.abs() > self.reach * 4.0 {
                f.at.x = f.rest;
                f.way = 1.0;
            }
            if f.way >= 1.0 {
                f.at.x -= pace * dt;
                f.at.y = ground(f.at.x);
                let phase = (self.clock + f.turn).fract();
                let now = if goes { phase > duty && off * pace.signum() < reach * 0.35 || off * pace.signum() < -reach * 1.5 } else { !busy && off.abs() > self.reach * 0.30 };
                if now {
                    (f.from, f.way, busy) = (f.at, 0.0, true);
                    f.long = if goes { ((1.0 - phase).max(0.10) * stride / go).clamp(0.14, 0.62) } else { 0.46 };
                }
            } else {
                f.way = (f.way + dt / f.long).min(1.0);
                f.from.x -= pace * dt;
                // It aims at a place on the ground, not at one that moves along with the body.
                let to = f.rest + if goes { pace.signum() * reach } else { 0.0 } + pace * (1.0 - f.way) * f.long;
                let k = smoothstep(0.0, 1.0, f.way);
                f.at.x = lerp(f.from.x, to, k);
                f.at.y = lerp(ground(f.from.x), ground(to), k) + self.lift * (PI * f.way.powf(0.8)).sin().max(0.0);
                if f.way >= 1.0 {
                    f.at.y = ground(f.at.x);
                    down += 1;
                }
            }
        }
        down
    }
}

// ============================================================================
// Small moves that are never the same twice
// ============================================================================

/// Breathing: every breath has its own length and depth.
pub struct Lung {
    way: f32,
    long: f32,
    deep: f32,
}

impl Lung {
    pub fn new(rng: &mut Rng) -> Self {
        Self { way: rng.unit(), long: 3.0, deep: 1.0 }
    }

    /// `long`: seconds for one breath. Returns how full it is, from 0 to about 1.
    pub fn step(&mut self, rng: &mut Rng, dt: f32, long: f32) -> f32 {
        self.way += dt / (self.long * long);
        if self.way >= 1.0 {
            self.way = 0.0;
            (self.long, self.deep) = (rng.range(0.8, 1.3), rng.range(0.7, 1.1));
        }
        // In quickly, a moment of rest, out slowly.
        let t = self.way;
        self.deep * if t < 0.36 { smoothstep(0.0, 0.36, t) } else { 1.0 - smoothstep(0.42, 0.96, t) }
    }
}

/// Looks at something, stays there, and looks somewhere else.
pub struct Gaze {
    goal: Vec2,
    now: [Spring; 2],
    left: f32,
    blink: f32,
}

impl Gaze {
    pub fn new(rng: &mut Rng) -> Self {
        Self { goal: Vec2::ZERO, now: [Spring::default(); 2], left: rng.range(0.4, 1.6), blink: 0.0 }
    }

    /// Two numbers from about -1 to 1. `quick`: how fast it turns its head.
    pub fn step(&mut self, rng: &mut Rng, dt: f32, quick: f32) -> Vec2 {
        self.left -= dt;
        self.blink = (self.blink - dt * 7.0).max(0.0);
        if self.left <= 0.0 {
            self.left = rng.range(0.7, 3.2);
            self.goal = vec2(rng.signed(), rng.signed());
            if rng.chance(0.6) {
                self.blink = 1.0;
            }
        }
        vec2(self.now[0].step(self.goal.x, 1.3 * quick, 0.8, dt), self.now[1].step(self.goal.y, 1.7 * quick, 0.75, dt))
    }

    /// How far the eye is open.
    pub fn eye(&self) -> f32 {
        1.0 - (PI * self.blink).sin().max(0.0)
    }
}

/// Trembles, faster than anybody can follow.
pub fn tremble(time: f32, seed: f32) -> f32 {
    noise1(time * 23.0 + seed) * 0.65 + noise1(time * 41.0 + seed * 1.7) * 0.35
}

// ============================================================================
// Cutting
// ============================================================================

/// Height at `x` of a line that is given by a few points from left to right.
pub fn height(line: &[(f32, f32)], x: f32) -> f32 {
    let i = line.iter().position(|p| p.0 > x).unwrap_or(line.len() - 1).max(1);
    let (a, b) = (line[i - 1], line[i]);
    lerp(a.1, b.1, ((x - a.0) / (b.0 - a.0).max(1e-4)).clamp(0.0, 1.0))
}

/// Glues a long strip on in short pieces, because only those can bend. `span` says where it is, from below to above.
pub fn band(d: &mut Desk, from: f32, to: f32, pieces: usize, span: &dyn Fn(f32) -> [f32; 2], z: f32, paint: Paint) {
    d.endless = true;
    let step = (to - from) / pieces as f32;
    for i in 0..pieces {
        let (a, b) = (from + step * i as f32, from + step * (i + 1) as f32);
        let ([al, ah], [bl, bh]) = (span(a), span(b));
        d.lay(&[vec2(a, al), vec2(b, bl), vec2(b, bh), vec2(a, ah)], z, paint);
    }
    d.endless = false;
}

/// A horn, a claw or a thorn along a line: `wide` at its root, a point at its end.
pub fn spike(way: &[Vec2], wide: f32) -> Line {
    let n = way.len();
    let side = |i: usize| {
        let d = (way[(i + 1).min(n - 1)] - way[i.saturating_sub(1)]).normalized();
        vec2(-d.y, d.x) * (wide * 0.5 * (1.0 - (i as f32 / (n - 1) as f32).powf(1.4)))
    };
    let mut out: Line = (0..n).map(|i| way[i] - side(i)).collect();
    out.extend((0..n - 1).rev().map(|i| way[i] + side(i)));
    out
}

/// A crack or a vein that zigzags from `from` along `way`.
pub fn crack(rng: &mut Rng, from: Vec2, way: Vec2, wide: f32) -> Line {
    let n = 5;
    let side = vec2(-way.y, way.x);
    let line: Line = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            from + way * t + side * if i == 0 { 0.0 } else { (if i % 2 == 0 { 1.0 } else { -1.0 }) * rng.range(0.05, 0.17) }
        })
        .collect();
    spike(&line, wide)
}

/// Across a strip or a body, from below to above.
pub type Span<'a> = &'a dyn Fn(f32) -> [f32; 2];

/// Scales row by row. They point to where `from` is, and every row lies on the one before it. `teeth` 1 makes plates of them.
#[allow(clippy::too_many_arguments)]
pub fn scales(d: &mut Desk, rng: &mut Rng, from: f32, to: f32, rows: usize, teeth: usize, span: Span<'_>, paint: [Paint; 2], z: f32) {
    let step = (to - from) / rows as f32;
    for k in 0..rows {
        let x = from + step * (k as f32 + 0.5);
        let [lo, hi] = span(x);
        if hi - lo < 0.05 {
            continue;
        }
        // No row reaches over the end of the body.
        let top = if (x + step * 1.3 - to) * step > 0.0 { to } else { x + step * 1.3 };
        let [tl, th] = span(top);
        let mut line = vec![vec2(top, tl), vec2(top, th)];
        let deep = step * if teeth == 1 { 0.45 } else { 1.05 };
        let mut at = |s: f32, out: f32| line.push(vec2(x - deep * out * rng.range(0.92, 1.08), lerp(hi, lo, s / teeth as f32)));
        if teeth == 1 {
            for (s, out) in [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)] {
                at(s, out);
            }
        } else if k % 2 == 0 {
            for t in 0..teeth {
                for (s, out) in [(0.0, 0.0), (0.16, 0.58), (0.5, 1.0), (0.84, 0.58)] {
                    at(t as f32 + s, out);
                }
            }
            at(teeth as f32, 0.0);
        } else {
            // Like bricks: a scale lies over the gap of the row before.
            at(0.0, 0.9);
            for t in 0..teeth {
                for (s, out) in [(0.34, 0.58), (0.5, 0.0), (0.66, 0.58), (1.0, 1.0)] {
                    at(t as f32 + s, out);
                }
            }
        }
        let p = paint[k % 2].shade(0.035 * rng.signed());
        d.lay(&line, z + 0.0052 * k as f32, p.tilt(-0.16 * step.signum(), 0.16 + 0.10 * rng.signed()));
    }
}

// ============================================================================
// Feathers
// ============================================================================

/// Where a feather sits on a wing, and how long it is.
#[derive(Debug, Clone, Copy)]
pub struct Quill {
    /// From 0, the foremost one, to 1 they all grow from the hand; from there to 2 along the forearm to the elbow.
    pub place: f32,
    /// Compared with the longest ones there.
    pub long: f32,
}

impl Quill {
    /// Its root and its tip.
    fn ends(&self, j: &Joints, flank: Vec2) -> [Vec2; 2] {
        let hand = j.tips[0] - j.wrist;
        if self.place <= 1.0 {
            let x = self.place.max(0.0) * (FINGERS - 1) as f32;
            let i = (x as usize).min(FINGERS - 2);
            let way = j.tips[i] + (j.tips[i + 1] - j.tips[i]) * (x - i as f32) - j.wrist;
            let root = j.wrist + hand * (0.11 * (1.0 - self.place));
            return [root, root + way * self.long];
        }
        let k = (self.place - 1.0).min(1.0);
        let root = j.wrist + (j.elbow - j.wrist) * k;
        // The innermost ones lie against the body, but they still point backwards.
        let inner = 0.75 * k;
        [root, root + ((j.tips[FINGERS - 1] - j.wrist) * (1.0 - inner) + (flank - j.elbow) * inner) * self.long]
    }
}

/// A feather from x = 0 to 1, cut like the blade of a knife: two halves folded along the quill. `ragged` counts the nicks.
pub fn feather(rng: &mut Rng, long: f32, wide: f32, ragged: usize, paint: Paint, tip: Paint) -> Arc<Model> {
    let mut d = Desk::new(0.008);
    let half = |x: f32| wide * smoothstep(0.0, 0.16, x) * (1.0 - smoothstep(0.62, 1.0, x)).max(0.0).powf(0.7);
    for (side, part) in [(-1.0f32, 0.62), (1.0, 0.38)] {
        let mut line = vec![vec2(0.0, 0.0), vec2(long, 0.0)];
        let nicks: Vec<f32> = (0..ragged).map(|i| 0.88 - (i as f32 + rng.range(0.2, 0.8)) * 0.60 / ragged as f32).collect();
        for i in 0..7 {
            let x = 0.93 - 0.145 * i as f32;
            line.push(vec2(x * long, side * part * half(x)));
            // A nick runs towards the root, as the barbs do.
            for n in nicks.iter().filter(|n| side < 0.0 && **n < x && **n >= x - 0.145) {
                let w = side * part;
                line.extend([vec2(n * long, w * half(*n)), vec2((n - 0.075) * long, w * half(*n) * rng.range(0.25, 0.5)), vec2((n - 0.022) * long, w * half(n - 0.022))]);
            }
        }
        line.dedup_by(|a, b| (*a - *b).length() < 1e-4);
        d.lay(&line, 0.0, paint.shade(if side < 0.0 { 0.0 } else { -0.12 }).tilt(0.0, 0.30 * side));
        // The end is darker, and it is a sheet of its own.
        let end = [vec2(0.66 * long, 0.0), vec2(1.01 * long, 0.0), vec2(0.92 * long, side * part * half(0.90)), vec2(0.80 * long, side * part * half(0.80) * 1.02), vec2(0.71 * long, side * part * half(0.72) * 0.7)];
        d.lay(&end, 0.006, tip.shade(if side < 0.0 { 0.0 } else { -0.12 }).tilt(0.0, 0.30 * side));
    }
    d.lay(&[vec2(-0.02 * long, -0.016), vec2(0.55 * long, -0.009), vec2(0.96 * long, 0.0), vec2(0.55 * long, 0.009), vec2(-0.02 * long, 0.016)], 0.012, paint.shade(0.30));
    Arc::new(unit(d, long))
}

// ============================================================================
// The puppet
// ============================================================================

// Where its sheets are pinned.
pub const TRUNK: usize = 0;
pub const HEAD: usize = 1;
pub const JAW: usize = 2;
pub const EYE: usize = 3;
pub const TIP: usize = 4;
pub const CHEEK: usize = 5;
/// Upper part, lower part, foot and toes of each leg: near front, near hind, far front, far hind.
pub const LEGS: [usize; 4] = [6, 10, 14, 18];
/// From here on the parts of the near wing, then those of the far one.
pub const WINGS: usize = 22;

/// The dragon is this high in the middle; everything that is not a measure of its own is compared with that.
const MODEL: f32 = 2.45;

/// How a kind moves.
#[derive(Debug, Clone, Copy)]
pub struct Manner {
    /// Compared with the dragon: light things are quick.
    pub quick: f32,
    /// How fast it turns around, in swings per second, and seconds until it goes at its full pace.
    pub turns: f32,
    pub start: f32,
    /// Seconds it crouches before it jumps, and how fast it leaves the ground then.
    pub crouch: f32,
    pub jump: f32,
    /// How hard it can change its way in the air.
    pub agile: f32,
    /// Strokes of its wings per second while it hovers.
    pub beats: f32,
    /// Seconds until a blow reaches whoever stands there: a long neck has a long way.
    pub hit: f32,
    /// Seconds for a blow, for a hit it got, and for a roar.
    pub long: [f32; 3],
}

/// Its measures in metres. Points are seen from the middle of the trunk, those of the head from the end of the neck.
#[derive(Debug, Clone, Copy)]
pub struct Build {
    /// The middle of its trunk above the ground.
    pub high: f32,
    /// Where neck and tail begin, how long they are, and of how many links.
    pub neck: (Vec2, f32, usize),
    pub tail: (Vec2, f32, usize),
    /// How large the head is, compared with how it was cut.
    pub head: f32,
    pub hinge: Vec2,
    pub eye: Vec2,
    /// From the hinge to the front of the mouth.
    pub mouth: f32,
    pub wing: Vec2,
    /// Where the skin or the last feathers of the wings meet the body.
    pub flank: Vec2,
    pub wing_bones: [f32; 2],
    pub fingers: [f32; FINGERS],
    /// Shoulder, for those with front legs, and hip.
    pub front: Option<Vec2>,
    pub hind: Vec2,
    pub arm: [f32; 2],
    pub leg: [f32; 3],
    /// Height of the pin of a foot, and where the feet stand: near front, near hind, far front, far hind.
    pub foot: f32,
    pub feet: [f32; 4],
    /// How far a step goes and how high it is.
    pub step: [f32; 2],
    /// Where front and hind feet hang in the air, and the front ones when it rears up: near, far.
    pub hang: [Vec2; 2],
    pub raised: [Vec2; 2],
    pub how: Manner,
}

/// What covers a wing.
pub enum Cover {
    /// Skin between fingers: the triangles it was cut as.
    Skin(Vec<[Vec2; 3]>),
    Feathers(Vec<Quill>),
}

/// Pieces of skin on a wing, and its bones with two claws.
pub const WEBS: usize = 8;
const BONES: usize = 4 + FINGERS;

impl Cover {
    /// How many sheets a wing has.
    pub fn parts(&self) -> usize {
        match self {
            Cover::Skin(_) => WEBS + BONES,
            Cover::Feathers(q) => 2 + q.len(),
        }
    }

    fn places(&self, j: &Joints, flank: Vec2, out: &mut [Place]) {
        match self {
            Cover::Skin(from) => {
                for ((to, _), (from, place)) in webs(j, flank).iter().zip(from.iter().zip(&mut *out)) {
                    *place = skin(from, to);
                }
                let out = &mut out[WEBS..];
                (out[0], out[1]) = (bone(j.shoulder, j.elbow), bone(j.elbow, j.wrist));
                for (place, tip) in out[2..].iter_mut().zip(&j.tips) {
                    *place = bone(j.wrist, *tip);
                }
                let fore = j.wrist - j.elbow;
                out[BONES - 2] = pin(j.wrist, fore.angle() - 0.5);
                out[BONES - 1] = pin(j.elbow, ((j.elbow - j.shoulder).normalized() - fore.normalized()).angle());
            }
            Cover::Feathers(list) => {
                (out[0], out[1]) = (bone(j.shoulder, j.elbow), bone(j.elbow, j.wrist));
                for (place, q) in out[2..].iter_mut().zip(list) {
                    let [root, tip] = q.ends(j, flank);
                    *place = bone(root, tip);
                }
            }
        }
    }
}

/// Which joints every piece of skin hangs on, and whether its outer edge is free.
pub fn webs(j: &Joints, flank: Vec2) -> [([Vec2; 3], bool); WEBS] {
    let t = j.tips;
    [
        ([j.wrist, t[0], t[1]], true),
        ([j.wrist, t[1], t[2]], true),
        ([j.wrist, t[2], t[3]], true),
        ([j.wrist, t[3], t[4]], true),
        ([j.wrist, t[4], j.elbow], false),
        ([j.elbow, t[4], flank], true),
        ([j.shoulder, j.elbow, flank], false),
        ([j.elbow, j.wrist, j.shoulder], true),
    ]
}

/// Everything that was cut for one of them.
pub struct Kit {
    pub body: Body,
    pub eyes: Body,
    pub neck: Strip,
    pub tail: Strip,
    pub cover: Cover,
    /// Light from its inside.
    pub fire: Rgb,
}

/// Numbers of a pose; angles in the beast's own space, against the clock.
const PARTS: usize = 16;
/// Height, tilt and place of the trunk, compared with standing still.
pub const LIFT: usize = 0;
pub const PITCH: usize = 1;
pub const LEAN: usize = 2;
/// Where the neck begins to point, and how far it bends in its lower and in its upper half.
pub const NECK: usize = 3;
pub const LOW: usize = 4;
pub const HIGH: usize = 5;
/// The head against the horizon, and how far the jaws are open.
pub const NOD: usize = 6;
pub const GAPE: usize = 7;
/// The same three for the tail.
pub const TAIL: usize = 8;
pub const CURL: usize = 9;
pub const COIL: usize = 10;
/// How hot it is inside.
pub const HEAT: usize = 11;
/// Both front feet are in the air; the near one strikes.
pub const REAR: usize = 12;
pub const CLAW: usize = 13;
/// How far the eyes are open.
pub const LID: usize = 14;
/// How far the tail is laid around the body.
pub const WRAP: usize = 15;

pub type Pose = [f32; PARTS];

/// Swings per second: the trunk is heavy, the jaws are not.
const HZ: Pose = [1.5, 1.1, 1.2, 1.3, 1.2, 1.4, 1.9, 3.2, 0.7, 0.7, 0.8, 0.9, 1.7, 2.6, 5.0, 0.55];
/// How far in front the tail lies when it is laid around the body.
const FRONT_TAIL: f32 = 0.215;

/// What everything is moving to.
pub struct Aim {
    pub p: Pose,
    /// 1 is its normal pace.
    pub quick: f32,
    /// How hard the neck is held.
    pub tense: f32,
    pub wing: Spread,
    pub pull: f32,
    pub rise: f32,
    pub twist: f32,
    /// How much of its weight neck and tail feel.
    pub limp: f32,
    /// How far the far wing is turned ahead of the near one.
    pub apart: f32,
    /// Where the near front foot is while it strikes, and how fast it gets there.
    pub paw: (Vec2, f32),
}

/// Where all sheets are right now, in the beast's own space.
struct Frame {
    places: Vec<Place>,
    neck: Vec<Vec2>,
    tail: Vec<Vec2>,
    /// The part of the tail that lies in front of the body, and where it is folded for that.
    round: Option<(Vec<Vec2>, f32)>,
    mouth: Vec2,
    chest: Vec2,
}

/// A trunk with a neck, a tail, two or four legs and two wings. It knows how to stand, go, jump, fly and
/// land; what it does with all that is decided by each kind, which gives it an [`Aim`] in every step.
pub struct Winged {
    pub b: Build,
    kit: Kit,
    pub size: f32,
    pub z: f32,
    pub at: Vec2,
    pub vel: Vec2,
    pub goal: f32,
    pub side: Spring,
    /// It was put somewhere and has not moved since, or nobody has seen it move at all.
    placed: bool,
    unseen: bool,
    pub deed: Deed,
    fresh: bool,
    pub since: f32,
    pub landed: bool,
    /// A number of its own for every deed.
    pub luck: f32,
    /// True in the step in which it came down from the air.
    pub touched: bool,
    /// 0 stops it, although it was told to go.
    pub free: f32,
    pub pose: [Spring; PARTS],
    head: Spring,
    /// How much of a bend belongs to every link of the neck: of the lower one and of the upper one.
    share: Vec<[f32; 2]>,
    pub neck: Whip,
    tail: Whip,
    pub wings: [Wing; 2],
    pub feet: Feet,
    paw: [Spring; 2],
    dangle: [Spring; 2],
    pub bob: Spring,
    slope: f32,
    /// How steep the road is under it, not rounded off.
    road: f32,
    /// Where the neck begins and how fast that moves: the neck feels every jolt.
    root: Vec2,
    pace: Vec2,
    jolt: Vec2,
    pub aloft: bool,
    air: f32,
    pub beat: f32,
    tempo: f32,
    pub glide: f32,
    lung: Lung,
    pub breath: f32,
    gaze: Gaze,
    pub look: Vec2,
    pub flame: f32,
    life: f32,
    pub peek: f32,
    pulse: f32,
    pub seed: f32,
}

pub fn spin(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    vec2(v.x * c - v.y * s, v.x * s + v.y * c)
}

fn short(v: Vec2, most: f32) -> Vec2 {
    let l = v.length();
    if l > most { v * (most / l) } else { v }
}

/// How a bend of the neck is shared between its links.
fn shares(links: usize) -> Vec<[f32; 2]> {
    let bump = |i: usize, mid: f32, wide: f32| if i < 2 { 0.0 } else { (1.0 - ((i - 1) as f32 / (links - 1).max(1) as f32 - mid).abs() / wide).max(0.0) };
    let sum = |mid: f32, wide: f32| (0..=links).map(|i| bump(i, mid, wide)).sum::<f32>().max(1e-3);
    let (low, high) = (sum(0.25, 0.45), sum(0.78, 0.55));
    (0..=links).map(|i| [bump(i, 0.25, 0.45) / low, bump(i, 0.78, 0.55) / high]).collect()
}

/// How far link `i` of a neck is turned against the one before it.
fn neck_bend(share: &[[f32; 2]], pose: &Pose, i: usize) -> f32 {
    share[i][0] * pose[LOW] + share[i][1] * pose[HIGH]
}

/// The same for a tail; its root is stiff.
fn tail_bend(links: usize, pose: &Pose, i: usize) -> f32 {
    let n = links as f32 - 1.0;
    let t = (i as f32 - 1.5) / n;
    if i < 2 { 0.0 } else { (pose[CURL] * (1.0 - t) + pose[COIL] * t) * 2.0 / n }
}

impl Winged {
    /// `pose` and `wing`: how it stands when nothing happens.
    pub fn new(b: Build, kit: Kit, pose: Pose, wing: Spread, size: f32, rng: &mut Rng) -> Self {
        let start = |x: f32| Spring { x, v: 0.0 };
        let turns = if b.front.is_some() { vec![0.75, 0.0, 0.25, 0.5] } else { vec![0.0, 0.5] };
        let feet: Vec<(f32, f32)> = (if b.front.is_some() { b.feet.to_vec() } else { vec![b.feet[1], b.feet[3]] }).into_iter().zip(turns).collect();
        let k = b.high / MODEL;
        let share = shares(b.neck.2);
        let neck = Whip::new(b.neck.2, b.neck.1, [0.55 * k, 0.30 * k * b.head], pose[PITCH] + pose[NECK], &|i| neck_bend(&share, &pose, i));
        let tail = Whip::new(b.tail.2, b.tail.1, [0.40 * k, 0.07 * k], PI + pose[PITCH] + pose[TAIL], &|i| tail_bend(b.tail.2, &pose, i));
        Self {
            b,
            kit,
            size,
            z: 0.0,
            at: Vec2::ZERO,
            vel: Vec2::ZERO,
            goal: 1.0,
            side: start(1.0),
            placed: true,
            unseen: true,
            deed: Deed::Stand,
            fresh: true,
            since: 0.0,
            landed: false,
            luck: 0.5,
            touched: false,
            free: 1.0,
            pose: pose.map(start),
            head: start(pose[NOD]),
            share,
            neck,
            tail,
            wings: [Wing::new(b.wing_bones, b.fingers, wing), Wing::new(b.wing_bones, b.fingers, wing)],
            feet: Feet::new(&feet, b.step[0], b.step[1]),
            paw: [start(1.6 * k), start(1.0 * k)],
            dangle: [Spring::default(); 2],
            bob: Spring::default(),
            slope: 0.0,
            road: 0.0,
            root: Vec2::ZERO,
            pace: Vec2::ZERO,
            jolt: Vec2::ZERO,
            aloft: false,
            air: 0.0,
            beat: 0.0,
            tempo: 1.0,
            glide: 0.0,
            lung: Lung::new(rng),
            breath: 0.0,
            gaze: Gaze::new(rng),
            look: Vec2::ZERO,
            flame: 0.0,
            life: 1.0,
            peek: 0.0,
            pulse: 0.0,
            seed: rng.range(0.0, 90.0),
        }
    }

    pub fn tell(&mut self, mut deed: Deed) {
        if let Deed::Fly { to, pace } = deed {
            let way = to - self.at;
            if !self.aloft && !self.placed && way.length() < 0.5 * self.size {
                // It is there already.
                deed = Deed::Stand;
            } else if pace > 3.0 && way.x.abs() > 4.0 * self.size {
                // Nothing flies backwards for long.
                self.face(way.x);
            }
        }
        // The same again is no new beginning, except for a blow.
        let same = std::mem::discriminant(&self.deed) == std::mem::discriminant(&deed) && !matches!(deed, Deed::Blow | Deed::Hurt | Deed::Roar);
        self.deed = deed;
        if !same {
            (self.since, self.fresh) = (0.0, true);
        }
    }

    pub fn put(&mut self, at: Vec2) {
        self.at = at;
        self.root = Vec2::ZERO;
        self.placed = true;
    }

    pub fn face(&mut self, side: f32) {
        self.goal = if side < 0.0 { -1.0 } else { 1.0 };
        if self.unseen {
            self.side = Spring { x: self.goal, v: 0.0 };
        }
    }

    fn p(&self, i: usize) -> f32 {
        self.pose[i].x
    }

    /// Its size compared with the dragon's.
    fn k(&self) -> f32 {
        self.b.high / MODEL
    }

    /// How fast it goes ahead, in its own metres.
    pub fn ahead(&self) -> f32 {
        self.vel.x * self.goal / self.size
    }

    /// The middle of the trunk and its tilt.
    pub fn trunk(&self) -> (Vec2, f32) {
        (vec2(self.p(LEAN), self.b.high + self.p(LIFT) + self.bob.x + 0.05 * self.k() * self.breath), self.p(PITCH) + self.slope)
    }

    /// A point of the trunk in the beast's own space.
    pub fn on(&self, p: Vec2) -> Vec2 {
        let (mid, tilt) = self.trunk();
        mid + spin(p, tilt)
    }

    /// From its own space to the stage.
    pub fn out(&self, p: Vec2) -> Vec2 {
        self.at + vec2(p.x * self.side.x.clamp(-1.0, 1.0), p.y) * self.size
    }

    /// Where the neck ends.
    pub fn nape(&self) -> Vec2 {
        self.on(self.b.neck.0) + self.neck.tip()
    }

    pub fn mouth(&self) -> Vec2 {
        self.out(self.frame().mouth)
    }

    /// Where the foot is that strikes.
    #[cfg(test)]
    pub fn claw(&self) -> Vec2 {
        self.out(self.foot(usize::from(self.b.front.is_none())).0)
    }

    /// Where a foot is and how it is turned: on the ground, hanging in the air, or raised to strike.
    fn foot(&self, leg: usize) -> (Vec2, f32) {
        let (front, near, k) = (leg.is_multiple_of(2), leg < 2, self.k());
        let i = if self.b.front.is_some() { leg } else { leg / 2 };
        let mut at = self.feet.at(i) + vec2(0.0, self.b.foot);
        let mut turn = self.slope - 0.75 * self.feet.lifted(i);
        let own = if near { 0.0 } else { 0.22 };
        let sway = vec2(self.dangle[0].x, self.dangle[1].x) + vec2(1.0, 0.6) * (0.07 * k * noise1((self.since + self.seed) * 0.8 + leg as f32 * 7.0));
        let hang = self.on(self.b.hang[usize::from(!front)] + vec2(own, -own * 0.4) * k) + sway;
        at += (hang - at) * self.air;
        turn = lerp(turn, -0.95 + 0.25 * own + sway.x * 0.4 / k, self.air);
        // Those with two legs strike with these.
        if front || self.b.front.is_none() {
            let up = self.on(self.b.raised[usize::from(!near)]) + sway * 0.5;
            let rear = self.p(REAR).clamp(0.0, 1.0);
            at += (up - at) * rear;
            turn = lerp(turn, -0.45 + own, rear);
            if front && near {
                let claw = self.p(CLAW).clamp(0.0, 1.0);
                at += (vec2(self.paw[0].x, self.paw[1].x) - at) * claw;
                turn = lerp(turn, ((self.paw[1].x - self.b.foot) / k).clamp(0.0, 1.0) * if self.deed == Deed::Blow { -0.75 } else { 0.7 }, claw);
            }
        }
        (at, turn)
    }

    fn legs(&self, places: &mut [Place]) {
        let (b, k) = (&self.b, self.k());
        for (leg, slot) in LEGS.into_iter().enumerate() {
            let own = if leg < 2 { Vec2::ZERO } else { vec2(0.16, 0.05) * k };
            if leg.is_multiple_of(2) {
                let Some(shoulder) = b.front else { continue };
                let (foot, turn) = self.foot(leg);
                let end = bones_to(&mut places[slot..], self.on(shoulder + own), foot, b.arm, 1.0);
                places[slot + 2] = pin(end, turn);
            } else {
                // A hind leg has one more bone: from the toes up to the heel.
                let (from, (foot, turn)) = (self.on(b.hind + own), self.foot(leg));
                let heel = 2.06 + 0.34 * ((foot.x - from.x) / k + 0.2).clamp(-1.2, 1.2) + 0.5 * self.air;
                let end = bones_to(&mut places[slot..], from, foot + Vec2::angled(heel) * b.leg[2], [b.leg[0], b.leg[1]], -1.0);
                places[slot + 2] = pin(end, heel + PI);
                places[slot + 3] = pin(end - Vec2::angled(heel) * b.leg[2], turn);
            }
        }
    }

    fn frame(&self) -> Frame {
        let (b, k) = (&self.b, self.k());
        let (mid, tilt) = self.trunk();
        let parts = self.kit.cover.parts();
        let mut places = vec![Place::default(); WINGS + 2 * parts];
        let swell = v3(1.0 + 0.010 * self.breath, 1.0 + 0.030 * self.breath, 1.0);
        places[TRUNK] = pin(mid, tilt) * Place::stretched(v3(0.0, 0.0, 0.0), Quat::default(), swell);
        self.legs(&mut places);
        for (i, w) in self.wings.iter().enumerate() {
            let own = if i == 0 { Vec2::ZERO } else { vec2(0.34, 0.05) * k };
            let slot = WINGS + i * parts;
            self.kit.cover.places(&w.joints(self.on(b.wing + own)), self.on(b.flank + own), &mut places[slot..slot + parts]);
        }
        let on = |root: Vec2, whip: &Whip| -> Vec<Vec2> {
            let at = self.on(root);
            whip.p.iter().map(|p| at + *p).collect()
        };
        let (neck, tail) = (on(b.neck.0, &self.neck), on(b.tail.0, &self.tail));
        let last = tail.len() - 1;
        places[TIP] = pin(tail[last], self.tail.end());
        // The tail can lie around the body: folded behind the hips, and back in front of the feet.
        let wrap = self.p(WRAP);
        let round = (wrap > 0.004).then(|| {
            let fold = lerp(1.0, 0.25, wrap.min(1.0));
            let way = fold * last as f32;
            let i = (way as usize).min(last - 1);
            let at = lerp(tail[i].x, tail[i + 1].x, way - i as f32);
            let back: Vec<Vec2> = tail.iter().map(|p| vec2(2.0 * at - p.x, p.y + 2.0 * (at - p.x) * self.road)).collect();
            // Its end turns over like a card, as soon as the fold has passed it.
            let card = 1.0 - 2.0 * smoothstep(0.0, 0.14, wrap);
            let mirror = Place::stretched(v3(back[last].x, back[last].y, FRONT_TAIL), Quat::default(), v3(card, 1.0, 1.0));
            places[TIP] = mirror * pin(Vec2::ZERO, self.tail.end());
            (back, fold)
        });
        let gape = self.p(GAPE).max(0.0);
        let nod = self.head.x + 0.26 * gape;
        let turned = |at: Vec2, a: f32| Place::new(v3(at.x, at.y, 0.0), Quat::about(v3(0.0, 0.0, 1.0), a), b.head);
        let of = |place: &Place, p: Vec2| {
            let q = place.point(v3(p.x, p.y, 0.0));
            vec2(q.x, q.y)
        };
        let head = turned(neck[neck.len() - 1] - Vec2::angled(self.neck.end()) * (0.06 * k), nod);
        let hinge = of(&head, b.hinge);
        let jaw = turned(hinge, nod - gape);
        (places[HEAD], places[JAW]) = (head, jaw);
        let lid = (self.p(LID) * self.gaze.eye() + self.peek).clamp(0.04, 1.15);
        places[EYE] = turned(of(&head, b.eye), nod + 0.12) * Place::stretched(v3(0.0, 0.0, 0.0), Quat::default(), v3(1.0, lid, 1.0));
        // Skin in the corner of the mouth.
        places[CHEEK] = skin(&[Vec2::ZERO, vec2(0.42, 0.10), vec2(0.42, -0.10)], &[hinge, of(&head, vec2(0.50, -0.08)), of(&jaw, vec2(0.42, -0.02))]);
        let mouth = of(&turned(hinge, nod - gape * 0.5), vec2(b.mouth, 0.0));
        Frame { places, neck, tail, round, mouth, chest: self.on(b.neck.0 + vec2(0.28, -0.20) * k) }
    }

    /// Time goes on: comes before the choice of a pose. True when something new begins.
    pub fn begin(&mut self, s: &Scene<'_>, rng: &mut Rng) -> bool {
        let (dt, k, how) = (s.dt.max(1e-4), self.k(), self.b.how);
        self.unseen = false;
        let fresh = std::mem::take(&mut self.fresh);
        if fresh {
            self.luck = rng.unit();
            if self.deed == Deed::Hurt {
                self.neck.kick(vec2(rng.range(-13.0, -8.0), rng.range(-3.0, 9.0)) * k);
                self.pose[LEAN].v -= 2.6 * k;
                self.pose[LIFT].v -= 1.2 * k;
                self.bob.v -= 1.5 * k;
                self.wings[0].kick(-2.5);
                self.wings[1].kick(-1.6);
            }
        }
        let before = self.since;
        self.since += dt;
        self.landed = self.deed == Deed::Blow && before < how.hit && self.since >= how.hit;
        let [blow, hurt, roar] = how.long;
        let long = match self.deed {
            Deed::Blow => blow,
            Deed::Hurt => hurt,
            Deed::Roar => roar,
            _ => f32::MAX,
        };
        if self.since > long {
            self.tell(Deed::Stand);
        }
        self.side.step(self.goal, how.turns / self.size.max(0.3).sqrt(), 0.85, dt);
        self.touched = false;
        self.travel(s, rng);
        let (asleep, dead) = (self.deed == Deed::Rest, self.deed == Deed::Fall);
        let breath = match self.deed {
            Deed::Rest => 4.6,
            Deed::Go { .. } | Deed::Fly { .. } => 1.8,
            Deed::WindUp | Deed::Roar | Deed::Hurt => 1.3,
            _ => 3.0,
        };
        let full = self.lung.step(rng, dt, breath / how.quick.sqrt());
        ease(&mut self.life, if dead && self.since > 0.9 { 0.0 } else { 1.0 }, 0.7, dt);
        self.breath = full * self.life * if asleep { 1.7 } else { 1.0 };
        let look = self.gaze.step(rng, dt, how.quick);
        self.look = if asleep || dead { self.look * (1.0 - dt) } else { look };
        self.pulse = s.audio.pulse;
        if asleep && s.audio.beat && self.since > 1.2 {
            self.peek = 0.42;
        }
        self.peek = (self.peek - dt * 0.75).max(0.0);
        fresh
    }

    /// Goes, flies, falls and lands.
    fn travel(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        let (dt, size, k, how) = (s.dt, self.size, self.k(), self.b.how);
        let height = self.at.y - s.land.y(self.at.x);
        let near = 0.5 * self.b.high * size;
        if std::mem::take(&mut self.placed) {
            // Somebody who puts it high up wants to see it fly, and it has done so for a while.
            self.aloft = height > near;
            self.air = f32::from(u8::from(self.aloft));
            self.vel = match self.deed {
                Deed::Fly { to, pace } if self.aloft => (to - self.at).normalized() * pace,
                _ => Vec2::ZERO,
            };
        }
        if self.aloft {
            // When it touches the ground now, it stays there.
            let mut lands = true;
            let want = match self.deed {
                Deed::Fly { to, pace } => {
                    let ground = s.land.y(to.x);
                    let mut way = vec2(to.x, to.y.max(ground)) - self.at;
                    let (far, side) = (way.length(), way.x.abs());
                    let sits = to.y < ground + 0.4 * size;
                    lands = sits && side < 0.8 * size;
                    if sits {
                        // It comes from above, never along the ground.
                        way.y += (0.3 * side).min(2.0 * size);
                    }
                    let v = way / way.length().max(0.05) * pace.min(far * 1.7);
                    if lands { vec2(v.x, v.y.min(-1.8 * size)) } else { v }
                }
                Deed::Go { to, pace } => vec2((to - self.at.x).clamp(-1.0, 1.0) * pace, -2.8 * size),
                Deed::Rest => vec2(0.0, -2.4 * size),
                // So close to the ground nobody hovers for long.
                _ if height < near => vec2(0.0, -2.2 * size),
                _ => Vec2::ZERO,
            };
            if self.deed == Deed::Fall {
                self.vel += vec2(-self.vel.x * 0.8, -13.0) * dt;
            } else {
                self.vel += short((want - self.vel) * (how.agile * 0.2), how.agile) * dt;
            }
            self.at += self.vel * dt;
            let low = s.land.y(self.at.x) - self.at.y;
            // What is far above its feet is a wall beside it, not the ground.
            if low > 0.0 && low < 2.0 * size {
                self.at.y += low.min(9.0 * dt);
                if lands {
                    (self.aloft, self.touched) = (false, true);
                    self.pose[LIFT].v += ((self.vel.y / size).clamp(-7.0, 0.0) - 1.6) * k;
                    self.pose[PITCH].v -= 0.5;
                    self.feet.gather(&self.ground(s));
                    if matches!(self.deed, Deed::Fly { .. }) {
                        self.tell(Deed::Stand);
                    }
                }
                self.vel.y = self.vel.y.max(0.0);
            }
        } else {
            let want = match self.deed {
                Deed::Go { to, pace } => ((to - self.at.x) * 1.5).clamp(-pace, pace) * self.free,
                _ => 0.0,
            };
            ease(&mut self.vel.x, want, how.start, dt);
            self.at.x += self.vel.x * dt;
            let low = s.land.y(self.at.x);
            self.at.y = if (self.at.y - low).abs() < 0.02 { low } else { low + (self.at.y - low) * (-dt * 12.0).exp() };
            // It gathers its strength before it jumps.
            if matches!(self.deed, Deed::Fly { .. }) && self.since > how.crouch {
                self.aloft = true;
                self.vel.y = how.jump * size.sqrt();
                self.pose[LIFT].v += 2.5 * k;
                (self.beat, self.glide) = (0.02, 0.0);
            }
        }
        ease(&mut self.air, f32::from(u8::from(self.aloft)), if self.aloft { 0.30 / how.quick } else { 0.07 }, dt);
        if self.aloft {
            let fast = (self.vel.x.abs() / size - 3.5).max(0.0);
            self.glide = (self.glide - dt).max(0.0);
            if self.glide <= 0.0 {
                let climb = (self.vel.y / size).clamp(-1.0, 3.0);
                self.beat += dt * self.tempo * how.beats * (1.0 + 0.12 * climb + 0.14 * s.audio.loud) / size.max(0.2).sqrt();
            }
            if self.beat >= 1.0 {
                self.beat = 0.0;
                self.tempo = rng.range(0.88, 1.14);
                if fast > 0.5 && self.vel.y < 0.6 && rng.chance(0.6) {
                    self.glide = rng.range(0.5, 1.3);
                }
            }
        }
    }

    /// Height of the road under a point, in its own space.
    fn ground<'a>(&self, s: &'a Scene<'_>) -> impl Fn(f32) -> f32 + use<'a> {
        let (at, k, land) = (self.at, self.size, s.land);
        let side = self.goal;
        move |x| (land.y(at.x + x * k * side) - at.y) / k
    }

    /// Standing and breathing, never quite still: every other pose starts with this. `sway`: how much neck and tail move by themselves.
    pub fn calm(&self, pose: Pose, wing: Spread, sway: f32, s: &Scene<'_>) -> Aim {
        let time = s.time * self.b.how.quick.sqrt() + self.seed;
        let mut a = Aim { p: pose, quick: 1.0, tense: 1.0, wing, pull: 1.0, rise: 1.0, twist: 0.0, limp: 0.0, apart: 0.24, paw: (self.on(vec2(1.62, 1.22) * self.k()), 2.2) };
        a.p[NECK] += sway * 0.10 * noise1(time * 0.33) + 0.05 * self.breath;
        a.p[LOW] += sway * 0.16 * noise1(time * 0.41 + 20.0);
        a.p[HIGH] += sway * 0.26 * noise1(time * 0.37 + 40.0) + 0.16 * self.look.x;
        a.p[NOD] += 0.15 * self.look.y;
        a.p[TAIL] += 0.10 * noise1(time * 0.29 + 60.0);
        a.p[COIL] += 0.45 * noise1(time * 0.36 + 80.0);
        a.p[LEAN] += 0.07 * self.k() * noise1(time * 0.23 + 90.0);
        a.wing.arm += 0.05 * noise1(time * 0.4 + 5.0) - 0.05 * self.breath;
        a.wing.hand += 0.07 * noise1(time * 0.5 + 9.0) - 0.05 * self.breath;
        a.wing.fan += 0.05 * self.breath;
        a
    }

    /// How far it hovers, from 0 when it is fast to 1, and how much it climbs.
    pub fn hover(&self) -> (f32, f32) {
        (1.0 - smoothstep(0.6, 6.0, self.ahead()), (self.vel.y / self.size).clamp(-4.0, 4.0) * 0.045)
    }

    /// The wings beat, between stretched and folded, or they carry it without a move.
    pub fn strokes(&self, a: &mut Aim, open: Spread, shut: Spread, s: &Scene<'_>) -> Stroke {
        let st = stroke(self.beat);
        if self.glide > 0.0 {
            a.wing = open;
            a.rise = 0.52 + 0.08 * noise1(s.time * 1.3 + self.seed);
            (a.twist, a.pull) = (0.10, 2.0);
        } else {
            a.wing = open.mix(shut, st.fold.min(1.0) * 0.85);
            a.rise = 0.10 + 0.88 * st.rise;
            a.twist = -0.20 * st.press.max(0.0) - 0.50 * st.press.min(0.0);
            a.pull = 4.2;
        }
        st
    }

    /// Breath of fire, or of whatever it has, starts and stops.
    pub fn blaze(&mut self, on: bool, dt: f32) {
        ease(&mut self.flame, f32::from(u8::from(on)), if on { 0.22 } else { 0.10 }, dt);
    }

    /// Everything moves towards the pose, each part as quickly as its weight allows.
    pub fn follow(&mut self, a: &Aim, s: &Scene<'_>, rng: &mut Rng) {
        let (dt, k, quick) = (s.dt.max(1e-4), self.k(), self.b.how.quick);
        for (i, spring) in self.pose.iter_mut().enumerate() {
            let hz = HZ[i] * quick * if matches!(i, HEAT | TAIL | CURL | COIL | WRAP) { a.quick.min(1.8) } else { a.quick };
            spring.step(a.p[i], hz.min(14.0), if i == LIFT { 0.48 } else { 0.78 }, dt);
        }
        self.paw[0].step(a.paw.0.x, a.paw.1, 0.8, dt);
        self.paw[1].step(a.paw.0.y, a.paw.1, 0.8, dt);
        if self.aloft && self.glide <= 0.0 {
            self.bob.v += stroke(self.beat).press * 7.5 * k * dt;
        }
        self.bob.step(0.0, 0.85 * quick, 0.5, dt);
        for (i, w) in self.wings.iter_mut().enumerate() {
            // The far wing is a little ahead, so that both are seen.
            let far = i as f32;
            let mut to = a.wing;
            let lean = 0.55 * self.pose[PITCH].x;
            to.arm += lean - a.apart * far;
            to.fore += lean - 0.85 * a.apart * far;
            to.hand += lean - 1.05 * a.apart * far + 0.03 * noise1(s.time * 0.9 + 31.0 * far + self.seed);
            w.step(dt, to, a.rise - 0.05 * far, a.twist, a.pull * quick * (1.0 - 0.06 * far));
        }

        let ground = self.ground(s);
        let base = 0.45 * self.b.high;
        self.road = (ground(base) - ground(-base)) / (2.0 * base);
        ease(&mut self.slope, if self.aloft { 0.0 } else { self.road.atan() * 0.85 }, 0.25, dt);
        if !self.aloft {
            let pace = self.ahead();
            let down = self.feet.step(dt, pace, &ground);
            // Every step can be felt.
            let hard = down as f32 * (0.35 + 0.12 * (pace / k).abs().min(5.0));
            self.pose[LIFT].v -= hard * k;
            self.pose[PITCH].v += hard * 0.16 * rng.signed();
        }
        let swing = short(vec2(-self.vel.x * self.goal, -self.vel.y * 0.5) / self.size, 6.0) * (0.13 * k);
        self.dangle[0].step(swing.x, 0.9 * quick, 0.28, dt);
        self.dangle[1].step(swing.y - self.bob.v * 0.05, 1.1 * quick, 0.30, dt);
        self.whip(a, s, &ground, dt);
        // Even the lightest head needs a moment to turn.
        self.head.step(a.p[NOD] * 0.9 + self.pose[NOD].x * 0.1, (2.3 * quick * a.quick.max(0.8)).min(7.5), 0.72, dt);
    }

    /// Neck and tail: what tears at their roots runs through them to the tip.
    fn whip(&mut self, a: &Aim, s: &Scene<'_>, ground: &dyn Fn(f32) -> f32, dt: f32) {
        let quick = self.b.how.quick;
        let root = vec2(self.at.x * self.goal, self.at.y) / self.size + self.on(self.b.neck.0);
        let pace = (root - self.root) / dt;
        self.root = root;
        // It was put somewhere else: that is no jolt.
        let far = pace.length() > 30.0;
        let jolt = if far { Vec2::ZERO } else { short((pace - self.pace) / dt, 32.0) };
        self.pace = if far { Vec2::ZERO } else { pace };
        self.jolt += (jolt - self.jolt) * (1.0 - (-dt / 0.045).exp());
        let time = s.time * quick.sqrt() + self.seed;
        let sway = if self.deed == Deed::Fall { 0.0 } else { 0.045 };
        let (_, tilt) = self.trunk();
        let (aloft, own) = (self.aloft, self.pose.map(|p| p.x));

        let share = &self.share;
        let bend = |i: usize| neck_bend(share, &own, i) + sway * noise1(time * 0.8 - i as f32 * 0.32);
        let on = self.on(self.b.neck.0);
        let floor = |x: f32| ground(on.x + x) - on.y;
        let push = self.jolt * -0.55 + vec2(0.0, -15.0 * a.limp);
        // A blow has a tenth of a second for its whole way; for everything else such a head is too heavy.
        let fast = if self.deed == Deed::Blow { 55.0 } else { lerp(26.0, 16.0, a.limp) };
        let hold = Hold { base: tilt + own[NECK], bend: &bend, hz: [4.6 * a.tense * quick, 3.2 * a.tense * quick], damping: 0.72, push, give: 0.34 / a.tense.max(1.0), fast, floor: if aloft { None } else { Some(&floor) } };
        self.neck.step(dt, &hold);

        let links = self.b.tail.2;
        let bend = |i: usize| tail_bend(links, &own, i) + if i < 2 { 0.0 } else { sway * 1.3 * noise1(time * 0.7 - i as f32 * 0.28 + 50.0) };
        let on = self.on(self.b.tail.0);
        let floor = |x: f32| ground(on.x + x) - on.y;
        // In the air it trails behind.
        let drag = if aloft { vec2(-self.vel.x * self.goal, -self.vel.y) / self.size * 1.6 } else { Vec2::ZERO };
        let push = self.jolt * -0.6 + drag + vec2(0.0, -11.0 * a.limp);
        let hold = Hold { base: PI + tilt + own[TAIL], bend: &bend, hz: [2.7 * quick, 1.3 * quick], damping: 0.62, push, give: 0.26 + 0.2 * a.limp, fast: 32.0, floor: if aloft { None } else { Some(&floor) } };
        self.tail.step(dt, &hold);
    }

    pub fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>) {
        let mut root = stand(v3(self.at.x, self.at.y, self.z), self.side.x, self.size, 0.0);
        // Small ones are cut from the same card as large ones: their layers are not closer together.
        root.0[2][2] = self.size.clamp(0.60, 1.0);
        let (f, size) = (self.frame(), self.size);
        let places: Vec<Place> = f.places.iter().map(|p| root * *p).collect();
        let heat = self.p(HEAT).clamp(0.0, 1.2);
        let hot = self.life * (0.22 + 0.16 * self.breath + 0.35 * self.pulse + 1.5 * heat + 0.25 * self.flame);
        let glowing = Tone { glow: tone.glow * hot, seed: self.seed.fract(), bend: 0.30 * size, ..*tone };
        let kit = &self.kit;
        match &f.round {
            Some((back, fold)) => kit.tail.draw_folded(film, &root, &f.tail, back, *fold, [-0.045, -0.02], FRONT_TAIL, &glowing, cut),
            None => kit.tail.draw(film, &root, &f.tail, [-0.045, -0.02], &glowing, cut),
        }
        kit.neck.draw(film, &root, &f.neck, [0.015, 0.030], &glowing, cut);
        kit.body.draw(film, &places, &glowing, cut);
        kit.eyes.draw(film, &places, &Tone { glow: tone.glow * (0.75 + 0.5 * self.pulse + 0.5 * heat) * self.life.max(0.05), ..*tone }, cut);
        if heat > 0.04 && cut.is_none() {
            let (chest, mouth, k) = (self.out(f.chest), self.out(f.mouth), size * self.k());
            let open = self.p(GAPE).clamp(0.0, 1.0) * heat * self.life;
            film.light(v3(mouth.x, mouth.y, self.z + 0.9), 4.2 * k, kit.fire.map(|c| c * 1.5 * open));
            film.light(v3(chest.x, chest.y, self.z + 0.9), 3.4 * k, kit.fire.map(|c| c * 0.8 * heat * self.life));
            film.glows.push(Glow::new(Lit::Halo, v3(mouth.x, mouth.y, self.z + 0.3), 1.5 * k, kit.fire.map(|c| c * 0.35 * open)));
        }
    }
}

/// Two bones from a joint to where they shall end. Returns where they do.
fn bones_to(places: &mut [Place], from: Vec2, to: Vec2, long: [f32; 2], bend: f32) -> Vec2 {
    let [a, b] = reach(from, to, long[0], long[1], bend);
    let (upper, lower) = (a - FRAC_PI_2, a + b - FRAC_PI_2);
    let knee = from + Vec2::angled(upper) * long[0];
    (places[0], places[1]) = (pin(from, upper), pin(knee, lower));
    knee + Vec2::angled(lower) * long[1]
}

/// What all of them answer in the same way, because [`Winged`] in their field `w` knows it.
macro_rules! winged {
    () => {
        fn at(&self) -> Vec2 {
            self.w.at
        }

        fn put(&mut self, at: Vec2) {
            self.w.put(at);
        }

        fn face(&mut self, side: f32) {
            self.w.face(side);
        }

        fn depth(&mut self, z: f32) {
            self.w.z = z;
        }

        fn tell(&mut self, deed: Deed) {
            self.w.tell(deed);
        }

        fn deed(&self) -> Deed {
            self.w.deed
        }

        fn landed(&self) -> bool {
            self.w.landed
        }

        fn mouth(&self) -> Vec2 {
            self.w.mouth()
        }

        fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>) {
            self.w.draw(film, tone, cut);
        }
    };
}
pub(super) use winged;

/// What the tests of all of them share.
#[cfg(test)]
pub(super) mod trial {
    use super::super::Beast;
    use super::*;
    use crate::progress_bar::audio::BarAudio;
    use crate::tale::saga::air::{Hues, Scheme};
    use crate::tale::saga::film::{Eye, V3, Way};
    use crate::tale::saga::land::{Country, Land, Season, Site};

    const SCHEMES: [Scheme; 9] = [Scheme::Ember, Scheme::Blood, Scheme::Violet, Scheme::Rust, Scheme::Frost, Scheme::Gilded, Scheme::Wild, Scheme::Moss, Scheme::Bone];
    const DT: f32 = 1.0 / 60.0;

    /// A road, a clock, and one of them.
    pub struct Stage<B> {
        pub b: B,
        pub land: Land,
        rng: Rng,
        time: f32,
    }

    impl<B: Beast> Stage<B> {
        pub fn new(slope: f32, make: impl Fn(&Hues, &mut Rng) -> B) -> Self {
            let mut rng = Rng::new(0.37, 5);
            let mut land = Land::new(&mut rng, Country { site: Site::Field, season: Season::Summer, scheme: Scheme::Rust, slope }, -40.0);
            land.cut(&mut rng, 90.0);
            let mut b = make(&Scheme::Rust.hues(), &mut rng);
            b.put(vec2(0.0, land.y(0.0)));
            Self { b, land, rng, time: 0.0 }
        }

        /// For so many seconds; `look` sees every step.
        pub fn run(&mut self, long: f32, mut look: impl FnMut(&B, &Land)) {
            for _ in 0..(long / DT).round() as usize {
                self.time += DT;
                self.b.step(&Scene { dt: DT, time: self.time, audio: &BarAudio::default(), land: &self.land, wind: 0.5 }, &mut self.rng);
                look(&self.b, &self.land);
            }
        }

        pub fn does(&mut self, deed: Deed, long: f32, look: impl FnMut(&B, &Land)) {
            self.b.tell(deed);
            self.run(long, look);
        }
    }

    fn film(b: &dyn Beast, cut: Option<&Cut>) -> Film {
        let at = b.at();
        let eye = Eye { at: v3(at.x, at.y + 3.0, 16.0), look: v3(at.x, at.y + 3.0, 0.0), roll: 0.0, open: 0.6 };
        let mut film = Film { aspect: 1.8, eye, ..Film::default() };
        b.draw(&mut film, &Tone::default(), cut);
        film
    }

    /// How far behind and in front of its place all its corners are.
    fn depth(film: &Film) -> [f32; 2] {
        let mut out = [f32::MAX, f32::MIN];
        for p in &film.pieces {
            let rows = &film.rows[p.row..];
            for c in &p.model.corners {
                let [x, y, z] = c.at;
                let at = match p.way {
                    Way::Chain => rows[3 + (x.clamp(0.0, 1.0) * (rows[2][0] - 1.0)) as usize][2] + z,
                    _ => rows[4][0] * x + rows[4][1] * y + rows[4][2] * z + rows[4][3],
                };
                out = [out[0].min(at), out[1].max(at)];
            }
        }
        out
    }

    /// Cuts one for every scheme. Its paper is whole, there is not too much of it, and all of it stays near the plane it walks in.
    pub fn paper<B: Beast>(name: &str, make: impl Fn(&Hues, &mut Rng) -> B) {
        for (i, scheme) in SCHEMES.into_iter().enumerate() {
            let b = make(&scheme.hues(), &mut Rng::new(0.11 * i as f32, 3));
            let film = film(&b, None);
            let mut models: Vec<&Arc<Model>> = Vec::new();
            for p in &film.pieces {
                if !models.iter().any(|m| Arc::ptr_eq(m, &p.model)) {
                    models.push(&p.model);
                }
            }
            for m in &models {
                assert!(m.corners.len() <= 12_000, "{name}, {scheme:?}: {} corners in one part", m.corners.len());
                assert!(!m.triangles.is_empty() && m.triangles.iter().all(|t| (*t as usize) < m.corners.len()), "{name}, {scheme:?}");
                assert!(m.corners.iter().all(|c| c.at.iter().all(|v| v.is_finite())), "{name}, {scheme:?}");
            }
            let all: usize = models.iter().map(|m| m.corners.len()).sum();
            assert!((3_000..60_000).contains(&all), "{name}, {scheme:?}: {all} corners");
            let [back, front] = depth(&film);
            assert!(back > -0.352 && front < 0.352, "{name}, {scheme:?}: from {back} to {front}");
        }
    }

    /// Does everything it can on a steep road, to both sides: nothing jumps, a blow lands once and at the
    /// right moment, and all that is drawn has a place, also when it is cut in two.
    pub fn everything<B: Beast>(name: &str, make: impl Fn(&Hues, &mut Rng) -> B) {
        let mut s = Stage::new(0.45, make);
        let tall = s.b.size()[1];
        for side in [1.0, -1.0] {
            let x = s.b.at().x;
            s.b.face(side);
            s.does(Deed::Stand, 1.0, |_, _| {});
            let high = vec2(x + 6.0 * side, s.land.y(x + 6.0 * side) + 4.0);
            let far = vec2(x + 12.0 * side, s.land.y(x + 12.0 * side));
            for (deed, long) in [
                (Deed::Go { to: x + 2.0 * side, pace: 1.5 }, 1.2),
                (Deed::Go { to: x + 6.0 * side, pace: 6.0 }, 1.2),
                (Deed::WindUp, 0.8),
                (Deed::Blow, 1.6),
                (Deed::WindUp, 0.8),
                (Deed::Blow, 1.6),
                (Deed::Hurt, 0.4),
                (Deed::Roar, 2.8),
                (Deed::Breathe { at: vec2(x + 10.0 * side, s.land.y(x)) }, 2.0),
                (Deed::Rest, 2.6),
                (Deed::Fly { to: high, pace: 5.0 }, 2.6),
                (Deed::WindUp, 0.6),
                (Deed::Blow, 0.7),
                (Deed::Breathe { at: far }, 1.2),
                (Deed::Hurt, 0.5),
                (Deed::Fly { to: far, pace: 9.0 }, 4.0),
                (Deed::Fall, 2.5),
            ] {
                let (mut t, mut hits, mut last) = (0.0, Vec::new(), (s.b.at(), s.b.mouth()));
                s.does(deed, long, |b, _| {
                    t += DT;
                    if b.landed() {
                        hits.push(t);
                    }
                    let now = (b.at(), b.mouth());
                    let (way, head) = ((now.0 - last.0).length(), (now.1 - last.1).length());
                    assert!(way < 0.30, "{name} jumps {way} m during {deed:?}");
                    // Only a blow is that fast: it has a tenth of a second for its whole way.
                    let most = if deed == Deed::Blow { 0.19 } else { 0.12 } * tall;
                    assert!(head < 0.08 + most, "{name}: its head jumps {head} m during {deed:?}");
                    assert!((now.1 - now.0).length() < 1.6 * tall, "{name} has lost its head during {deed:?}: {:?}", now.1 - now.0);
                    assert!((0.0..=1.0).contains(&b.breath()), "{name}: {} during {deed:?}", b.breath());
                    last = now;
                });
                let right = if deed == Deed::Blow { hits.len() == 1 && (hits[0] - 0.11).abs() < 0.03 } else { hits.is_empty() };
                assert!(right, "{name} hits at {hits:?} during {deed:?}");
                let blow = Cut { at: s.b.at() + vec2(0.0, 0.45 * tall), across: vec2(0.6 * side, 0.8), since: 0.2, push: vec2(side, 0.2) };
                for cut in [None, Some(&blow)] {
                    let f = film(&s.b, cut);
                    assert!(!f.pieces.is_empty() && f.rows.iter().flatten().all(|v| v.is_finite()), "{name} during {deed:?}");
                    let lights = f.glows.iter().flat_map(|g| g.color.into_iter().chain(g.a)).chain(f.lights.iter().flat_map(|l| l.color.into_iter().chain([l.reach])));
                    assert!(lights.into_iter().all(f32::is_finite), "{name}: a light during {deed:?}");
                }
            }
            assert_eq!(s.b.deed(), Deed::Fall, "{name} got up again");
        }
    }

    /// At several paces, on even and on steep ground: a foot that carries does not move, and the leg that was drawn ends there.
    pub fn steps<B: Beast>(name: &str, paces: [f32; 3], make: impl Fn(&Hues, &mut Rng) -> B, own: impl Fn(&B) -> &Winged) {
        for (slope, pace) in [(0.0, paces[0]), (0.0, paces[1]), (0.0, paces[2]), (0.35, paces[0])] {
            let mut s = Stage::new(slope, &make);
            let mut old = [None; 4];
            let (mut off, mut lifted) = (0.0f32, 0);
            s.does(Deed::Go { to: 80.0, pace }, 5.0, |b, _| {
                let w = own(b);
                let places = w.frame().places;
                for leg in (0..4usize).filter(|l| w.b.front.is_some() || !l.is_multiple_of(2)) {
                    let foot = &w.feet.list[if w.b.front.is_some() { leg } else { leg / 2 }];
                    let now = (foot.way >= 1.0).then(|| w.out(foot.at));
                    lifted += usize::from(now.is_none());
                    if let (Some(a), Some(b)) = (old[leg], now) {
                        let slid = (b - a).length();
                        assert!(slid < 2e-3, "{name}: foot {leg} slides {slid} m at {pace} m/s");
                        let end = places[LEGS[leg] + if leg.is_multiple_of(2) { 2 } else { 3 }].point(V3::default());
                        off = off.max((w.out(vec2(end.x, end.y - w.b.foot)) - b).length() / w.size);
                    }
                    old[leg] = now;
                }
            });
            assert!(off < 0.10, "{name}: a leg ends {off} m beside its foot at {pace} m/s");
            assert!(lifted > 60, "{name} does not lift its feet at {pace} m/s");
        }
    }

    /// Strikes again and again. `part` is what it strikes with: that has arrived when the blow lands.
    pub fn blows<B: Beast>(name: &str, make: impl Fn(&Hues, &mut Rng) -> B, part: impl Fn(&B) -> Vec2) {
        let mut s = Stage::new(0.0, make);
        for _ in 0..12 {
            s.does(Deed::WindUp, 0.9, |_, _| {});
            let (from, mut hit) = (part(&s.b) - s.b.at(), Vec2::ZERO);
            s.does(Deed::Blow, 0.25, |b, _| {
                if b.landed() {
                    hit = part(b) - b.at();
                }
            });
            let to = part(&s.b) - s.b.at();
            let (way, rest) = ((to - from).length(), (to - hit).length());
            assert!(way > 0.3 * s.b.size()[1], "{name} strikes only {way} m far");
            assert!(rest < 0.25 * way, "{name}: {rest} of {way} m are left when its blow lands");
            s.does(Deed::Stand, 0.9, |_, _| {});
        }
    }

    /// Hangs in the air when it was put there, comes down where it was told to, stays there, and looks where it flies.
    pub fn flights<B: Beast>(name: &str, make: impl Fn(&Hues, &mut Rng) -> B) {
        let mut s = Stage::new(0.1, make);
        let high = vec2(0.0, s.land.y(0.0) + 8.0);
        s.b.put(high);
        s.does(Deed::Stand, 2.0, |b, _| assert!((b.at() - high).length() < 0.5, "{name} does not stay up there: {:?}", b.at()));
        let to = vec2(-9.0, s.land.y(-9.0));
        s.does(Deed::Fly { to, pace: 9.0 }, 4.5, |_, _| {});
        let at = s.b.at();
        assert!(s.b.deed() == Deed::Stand && (at.x - to.x).abs() < 1.2, "{name} is at {at:?}, not at {to:?}: {:?}", s.b.deed());
        s.does(Deed::Fly { to: s.b.at(), pace: 9.0 }, 2.0, |b, land| assert!((b.at().y - land.y(b.at().x)).abs() < 0.03, "{name} hops"));
        s.b.face(-1.0);
        s.does(Deed::Fly { to: to + vec2(24.0, 12.0), pace: 10.0 }, 2.5, |_, _| {});
        assert!(s.b.at().x > to.x + 3.0 && s.b.mouth().x > s.b.at().x, "{name} flies backwards");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_follows_its_three_corners() {
        let from = [vec2(0.0, 0.0), vec2(1.2, 0.3), vec2(-0.2, 0.9)];
        for to in [[vec2(3.0, 1.0), vec2(3.5, 2.0), vec2(2.0, 1.5)], [vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(2.0, 2.0)]] {
            let place = skin(&from, &to);
            for (a, b) in from.iter().zip(&to) {
                let p = place.point(v3(a.x, a.y, 0.0));
                assert!((vec2(p.x, p.y) - *b).length() < 1e-3, "{a:?} is at {p:?}, not at {b:?}");
            }
        }
    }

    #[test]
    fn a_whip_keeps_its_length_and_stays_above_the_ground() {
        let bend = |_: usize| 0.12;
        let mut w = Whip::new(9, 3.6, [0.5, 0.2], 0.4, &bend);
        let floor = |_: f32| -0.6;
        for i in 0..240 {
            let push = if i == 60 { vec2(-300.0, 90.0) } else { vec2(0.0, -12.0) };
            w.step(1.0 / 60.0, &Hold { base: 0.4 - 0.01 * i as f32, bend: &bend, hz: [4.0, 2.0], damping: 0.7, push, give: 0.4, fast: 40.0, floor: Some(&floor) });
            for p in w.p.windows(2) {
                let long = (p[1] - p[0]).length();
                assert!(long.is_finite() && long < 0.8, "a link is {long} m long");
            }
            assert!(w.p.iter().skip(1).all(|p| p.y > -0.61), "it is under the ground");
        }
        assert!(w.tip().length() > 2.0, "it has shrunk: {:?}", w.tip());
    }

    #[test]
    fn a_stroke_goes_down_fast_and_comes_up_folded() {
        let list: Vec<Stroke> = (0..200).map(|i| stroke(i as f32 / 200.0)).collect();
        let down = list.windows(2).filter(|s| s[1].rise < s[0].rise).count();
        assert!((60..95).contains(&down), "{down} of 200 moments go down");
        let fold = |up: bool| list.windows(2).filter(|s| (s[1].rise > s[0].rise) == up).map(|s| s[1].fold).fold(0.0, f32::max);
        assert!(fold(true) > 0.8 && fold(false) < 0.2, "{} {}", fold(true), fold(false));
    }
}
