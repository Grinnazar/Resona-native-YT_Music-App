//! The camera: shots that follow somebody, cuts on the beat, and a hand that is never quite still.
//! Cover and controls hide the middle of the picture, so whoever matters stands in its left or
//! right third.

use super::solid::{sway, v3, Eye, Turn, V3};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{ease, Rng, Spring};

/// Where the camera stands, seen from the one it films.
#[derive(Debug, Clone, Copy)]
pub struct Take {
    /// 0 = behind, half a turn = in front of the subject.
    pub turn: f32,
    pub far: f32,
    /// Height of the camera and of the point it looks at.
    pub high: f32,
    pub aim: f32,
    pub zoom: f32,
    /// Slow movement: around the subject, up, and closer (per second).
    pub drift: f32,
    pub rise: f32,
    pub push: f32,
}

/// The usual lens.
pub const WIDE: f32 = 1.2;

pub const fn take(turn: f32, far: f32, high: f32, aim: f32) -> Take {
    Take { turn, far, high, aim, zoom: WIDE, drift: 0.05, rise: 0.0, push: 0.0 }
}

impl Take {
    pub const fn lens(self, zoom: f32) -> Self {
        Self { zoom, ..self }
    }

    pub const fn moves(self, drift: f32, rise: f32, push: f32) -> Self {
        Self { drift, rise, push, ..self }
    }
}

const PI: f32 = std::f32::consts::PI;

/// Shots that suit everybody.
pub const BEHIND: Take = take(0.14, 3.2, 1.75, 1.40);
pub const OVER: Take = take(-0.24, 4.6, 3.1, 1.1).moves(0.04, 0.10, 0.0);
pub const FACE: Take = take(PI - 0.45, 2.7, 1.35, 1.15);
pub const CLOSE: Take = take(PI - 0.5, 1.45, 1.52, 1.42).moves(0.07, 0.0, 0.02);
pub const SIDE: Take = take(PI * 0.5, 3.4, 1.15, 1.05);
pub const LOW: Take = take(PI - 0.7, 2.5, 0.35, 1.25).moves(0.06, 0.03, 0.0);
pub const HIGH: Take = take(PI - 0.3, 5.5, 4.2, 0.6).moves(0.09, 0.0, 0.0);

pub struct Cam {
    pub at: V3,
    pub to: V3,
    pub zoom: f32,
    pub side: f32,
    /// Seconds since the last cut.
    pub age: f32,
    /// Number of cuts so far.
    pub count: usize,
    pub now: Take,
    /// Something is worth a longer look: seconds without a cut.
    pub hold: f32,
    /// How far the subject will have walked by the middle of the next shot.
    pub ahead: V3,
    pick: (f32, f32),
    fresh: bool,
    kick: Spring,
    pub shake: f32,
    time: f32,
    seed: f32,
}

impl Cam {
    pub fn new(seed: f32) -> Self {
        Self { at: v3(0.0, 1.6, -8.0), to: v3(0.0, 1.5, 0.0), zoom: 1.2, side: -1.0, age: 0.0, count: 0, now: BEHIND, hold: 0.0, ahead: V3::ZERO, pick: (0.0, 0.0), fresh: true, kick: Spring::default(), shake: 0.0, time: 0.0, seed }
    }

    /// The next shot starts without a movement from the old one.
    pub fn cut(&mut self, t: Take) {
        self.now = t;
        self.age = 0.0;
        self.count += 1;
        self.fresh = true;
    }

    /// Has the camera arrived where the last cut sent it?
    pub fn stands(&self) -> bool {
        !self.fresh
    }

    /// Is it time for another picture? Waits for a beat, but not forever.
    pub fn due(&self, a: &BarAudio, least: f32) -> bool {
        self.hold <= 0.0 && (self.age > least && (a.beat || a.drop > 0.0) || self.age > least * 1.7)
    }

    /// Takes the next shot from a list, on the other side of the picture. `free` tells whether a
    /// place has a clear view of the subject.
    pub fn next(&mut self, rng: &mut Rng, list: &[Take], at: V3, yaw: f32, free: impl Fn(V3, V3) -> bool) {
        let (n, first, flips) = (list.len(), rng.below(list.len()), rng.below(1 << 12));
        let mut best: Option<(u8, Take, (f32, f32))> = None;
        // Every shot from both sides, in a new order each time.
        for i in 0..2 * n {
            let which = (first + i) % n;
            let mut t = list[which];
            let pick = (t.far, t.high);
            if (flips >> (which % 12) & 1 == 1) != (i >= n) {
                t.turn = -t.turn;
                t.drift = -t.drift;
            }
            t.far *= rng.range(0.92, 1.12);
            let (eye, to) = Self::spot(&t, 0.0, at, yaw);
            let (later, there) = Self::spot(&t, 2.5, at + self.ahead, yaw);
            // The same shot twice in a row is dull, but still better than one of a wall.
            let new = n == 1 || (pick.0 - self.pick.0).abs() > 0.01 || (pick.1 - self.pick.1).abs() > 0.01;
            let rank = 4 * u8::from(free(eye, to)) + 2 * u8::from(free(later, there)) + u8::from(new);
            if best.is_none_or(|(b, ..)| rank > b) {
                best = Some((rank, t, pick));
            }
            if rank == 7 {
                break;
            }
        }
        if let Some((_, t, pick)) = best {
            self.pick = pick;
            self.side = -self.side;
            self.cut(t);
        }
    }

    /// Places of camera and target for a shot that has been running for `age` seconds.
    pub fn spot(t: &Take, age: f32, at: V3, yaw: f32) -> (V3, V3) {
        let far = (t.far - t.push * age).max(t.far * 0.6);
        let turn = Turn::yaw(yaw + t.turn + t.drift * age);
        (at + turn.of(v3(0.0, 0.0, -far)) + V3::UP * (t.high + t.rise * age).min(9.0), at + V3::UP * t.aim)
    }

    /// Follows a subject that stands at `at` and looks along `yaw`.
    pub fn follow(&mut self, dt: f32, at: V3, yaw: f32) {
        let (eye, to) = Self::spot(&self.now, self.age, at, yaw);
        self.track(dt, eye, to, self.now.zoom, 0.34);
    }

    /// Both people are in the picture: `a` in the left third, `b` in the right one. `front` picks
    /// the side of the line between them, `shift` and `h` measure the picture.
    #[allow(clippy::too_many_arguments)]
    pub fn pair(&mut self, dt: f32, a: V3, b: V3, high: f32, aim: f32, zoom: f32, front: f32, shift: f32, h: f32) {
        let d = (b - a).flat();
        let mid = (a + b) * 0.5;
        let far = (d.len() * h * zoom / (2.0 * shift)).max(1.6);
        // `a` is on the left when the camera looks along this direction.
        let along = v3(-d.z, 0.0, d.x).unit() * front.signum();
        let eye = mid - along * far + V3::UP * high;
        let to = mid + V3::UP * aim;
        self.side += (0.0 - self.side) * (1.0 - (-dt / 0.3).exp()) * f32::from(u8::from(!self.fresh));
        if self.fresh {
            self.side = 0.0;
        }
        self.track(dt, eye, to, zoom, 0.34);
    }

    /// One stands `d` metres in front of the lens in one third of the picture, the other further
    /// away in the opposite third, at which the camera looks. Heights are those of the points it
    /// sees; `side` is the third of the far one.
    #[allow(clippy::too_many_arguments)]
    pub fn across(&mut self, dt: f32, near: V3, far: V3, d: f32, high: f32, zoom: f32, side: f32, shift: f32, h: f32) {
        let split = (2.0 * shift / (h * zoom)).atan() * side;
        let mut eye = near;
        // Where it stands depends on where it looks, and the other way round.
        let mut yaw = (far.x - near.x).atan2(far.z - near.z);
        for _ in 0..5 {
            let a = yaw - split;
            eye = v3(near.x - a.sin() * d, high, near.z - a.cos() * d);
            yaw = (far.x - eye.x).atan2(far.z - eye.z);
        }
        self.side = side;
        self.track(dt, eye, far, zoom, 0.34);
    }

    /// Moves smoothly towards a place, or jumps there right after a cut.
    pub fn track(&mut self, dt: f32, eye: V3, to: V3, zoom: f32, tau: f32) {
        let eye = v3(eye.x, eye.y.max(0.16), eye.z);
        if self.fresh {
            self.fresh = false;
            self.at = eye;
            self.to = to;
            self.zoom = zoom;
            return;
        }
        let k = 1.0 - (-dt / tau).exp();
        self.at += (eye - self.at) * k;
        self.to += (to - self.to) * (1.0 - (-dt / (tau * 0.6)).exp());
        ease(&mut self.zoom, zoom, tau, dt);
    }

    pub fn step(&mut self, dt: f32, a: &BarAudio) {
        self.time += dt;
        self.age += dt;
        self.hold -= dt;
        if a.kick {
            self.kick.v += 0.45 * a.bass;
        }
        self.kick.step(0.0, 3.4, 0.45, dt);
        self.shake *= (-dt / 0.20).exp();
    }

    pub fn eye(&self) -> Eye {
        let s = sway(self.time, self.seed);
        let far = (self.to - self.at).len().min(8.0);
        let quake = sway(self.time * 40.0, self.seed + 0.3) * self.shake;
        let at = self.at + v3(s.x, s.y * 0.6, 0.0) * (0.022 * far) + quake * 0.10;
        let to = self.to + v3(s.z, s.x * 0.5, 0.0) * (0.014 * far) + quake * 0.16;
        Eye::aim(v3(at.x, at.y.max(0.12), at.z), to, self.zoom * (1.0 + 0.035 * self.kick.x), self.side)
    }
}
