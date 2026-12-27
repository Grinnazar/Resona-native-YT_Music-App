//! Animals and ghosts of the graveyard: the cat, crows, bats, freed souls and the black horse.

use super::drape::Drape;
use super::figure::reach;
use super::shapes::{ring, rod, Ring, Wrap};
use super::skins::Look;
use super::solid::{v3, Mesh, Painter, Place, Skin, Turn, V3};
use super::yard::Kit;
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{curl, ease, hash, lerp, noise1, smoothstep, Rng, Spring};
use crate::tale::canvas::{shine, Ink};

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;

/// Rope of points in space, the first one is held: tails, chains, ropes.
#[derive(Debug, Clone)]
pub struct Rope {
    pub p: Vec<V3>,
    old: Vec<V3>,
    pub link: f32,
}

impl Rope {
    pub fn new(n: usize, link: f32, at: V3) -> Self {
        let p: Vec<V3> = (0..n).map(|i| at - V3::UP * (link * i as f32)).collect();
        Self { old: p.clone(), p, link }
    }

    /// `rest` is where every point would like to be, `stiff` how much.
    pub fn step(&mut self, dt: f32, at: V3, pull: V3, stiff: f32, rest: impl Fn(usize) -> V3) {
        if (self.p[0] - at).len() > 1.2 {
            let by = at - self.p[0];
            for q in self.p.iter_mut().chain(&mut self.old) {
                *q += by;
            }
        }
        let steps = (dt / 0.0125).ceil().clamp(1.0, 4.0);
        let h = dt / steps;
        let from = self.p[0];
        let keep = (-3.0 * h).exp();
        for s in 1..=steps as usize {
            self.p[0] = from.to(at, s as f32 / steps);
            for i in 1..self.p.len() {
                let v = (self.p[i] - self.old[i]) * keep;
                self.old[i] = self.p[i];
                let a = pull + (rest(i) - self.p[i]) * stiff;
                self.p[i] += v + a * (h * h);
            }
            for _ in 0..5 {
                for i in 1..self.p.len() {
                    let d = self.p[i] - self.p[i - 1];
                    let l = d.len().max(1e-5);
                    let fix = d * ((l - self.link) / l);
                    if i == 1 {
                        self.p[i] -= fix;
                    } else {
                        self.p[i - 1] += fix * 0.5;
                        self.p[i] -= fix * 0.5;
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Purr {
    Sit,
    Walk,
    /// Curled up.
    Sleep,
    /// Arched back, thick tail.
    Hiss,
    /// Hops on the beat.
    Dance,
    /// Lies and lets its tail hang.
    Rest,
}

/// The black cat.
pub struct Cat {
    pub at: V3,
    pub yaw: f32,
    pub mood: Purr,
    pub gaze: Option<V3>,
    pub hat: bool,
    /// Black cats are hard to see at night.
    pub glow: f32,
    speed: f32,
    phase: f32,
    time: f32,
    sit: Spring,
    arch: Spring,
    head: [Spring; 2],
    hop: f32,
    tail: Rope,
    leap: Option<(V3, V3, f32, f32)>,
    face: Mesh,
    cap: Mesh,
    size: f32,
}

impl Cat {
    pub fn new(at: V3, yaw: f32) -> Self {
        let mut face = Mesh::default();
        let r = |y: f32, rx: f32, rz: f32, z: f32| ring(y, rx, rz, z);
        face.tube(&[r(0.060, 0.018, 0.018, -0.004), r(0.046, 0.044, 0.042, -0.002), r(0.012, 0.060, 0.056, 0.004), r(-0.018, 0.054, 0.056, 0.012), r(-0.044, 0.028, 0.034, 0.022)], 8, Wrap::new(Look::CatFace, 64.0, 0.0, 30.0), 0.0);
        for c in &mut face.corners {
            let u = if c.at.z > 0.0 { c.at.x / 0.060 * 15.0 } else { 15.0f32.copysign(c.at.x) };
            c.uv = [32.0 + u, ((0.060 - c.at.y) / 0.104 * 30.0).clamp(0.0, 31.0)];
        }
        face.mend_back(32.0);
        for s in [-1.0f32, 1.0] {
            let c = v3(0.036 * s, 0.044, 0.0);
            let (a, b, tip) = (c + v3(-0.020, 0.0, 0.006), c + v3(0.020, -0.004, 0.006), c + v3(0.014 * s, 0.060, 0.004));
            let back = c + v3(0.0, 0.0, -0.018);
            for t in [[a, tip, b], [b, tip, back], [back, tip, a]] {
                face.tri([t[0], t[2], t[1]], [[2.0, 2.0], [8.0, 2.0], [5.0, 8.0]], Look::CatFur as usize);
                face.tri(t, [[2.0, 2.0], [5.0, 8.0], [8.0, 2.0]], Look::CatFur as usize);
            }
        }
        let mut cap = Mesh::default();
        let tilt = Turn::pitch(0.1).then(&Turn::roll(0.16));
        let q = |y: f32, k: f32, x: f32| Ring { at: v3(x, y, 0.0), turn: tilt, rx: k, rz: k };
        cap.tube(&[q(0.178, 0.003, 0.036), q(0.120, 0.022, 0.016), q(0.058, 0.044, 0.0)], 7, Wrap::new(Look::Velvet, 48.0, 0.0, 30.0), 0.0);
        cap.tube(&[q(0.074, 0.0400, 0.0), q(0.060, 0.0450, 0.0)], 7, Wrap::new(Look::Petal, 16.0, 4.0, 10.0), 0.0);
        cap.lid(&q(0.058, 0.086, 0.0), 10, true, Look::Velvet, [20.0, 20.0], 90.0);
        cap.lid(&q(0.056, 0.086, 0.0), 10, false, Look::Velvet, [20.0, 20.0], 90.0);
        Self {
            at,
            yaw,
            mood: Purr::Sit,
            gaze: None,
            hat: false,
            glow: 1.35,
            speed: 0.0,
            phase: 0.0,
            time: 0.0,
            sit: Spring { x: 1.0, v: 0.0 },
            arch: Spring::default(),
            head: [Spring::default(); 2],
            hop: 0.0,
            tail: Rope::new(9, 0.046, at + v3(0.0, 0.2, 0.0)),
            leap: None,
            face,
            cap,
            size: 1.35,
        }
    }

    pub fn place(&mut self, at: V3, yaw: f32) {
        self.at = at;
        self.yaw = yaw;
        self.leap = None;
        self.speed = 0.0;
    }

    pub fn leaps(&self) -> bool {
        self.leap.is_some()
    }

    /// Jumps in an arc.
    pub fn leap_to(&mut self, to: V3) {
        if self.leap.is_none() && (to - self.at).len() > 0.05 {
            let secs = 0.32 + 0.16 * (to - self.at).len();
            self.leap = Some((self.at, to, 0.0, secs));
            let d = to - self.at;
            if d.flat().len() > 0.1 {
                self.yaw = d.x.atan2(d.z);
            }
        }
    }

    pub fn walk_to(&mut self, to: V3, speed: f32, dt: f32) -> bool {
        if self.leap.is_some() {
            return false;
        }
        let d = (to - self.at).flat();
        let far = d.len();
        if far < 0.12 {
            ease(&mut self.speed, 0.0, 0.08, dt);
            if self.mood == Purr::Walk {
                self.mood = Purr::Sit;
            }
            return true;
        }
        let want = d.x.atan2(d.z);
        let turn = (want - self.yaw + PI).rem_euclid(TAU) - PI;
        self.yaw += turn * (1.0 - (-dt / 0.12).exp());
        ease(&mut self.speed, speed.min(far * 3.0), 0.15, dt);
        self.mood = Purr::Walk;
        self.at += v3(self.yaw.sin(), 0.0, self.yaw.cos()) * (self.speed * dt);
        false
    }

    pub fn step(&mut self, dt: f32, a: &BarAudio) {
        self.time += dt;
        if let Some((from, to, k, secs)) = &mut self.leap {
            *k += dt / *secs;
            let e = k.min(1.0);
            let high = 0.22 + 0.25 * (*to - *from).len() + (to.y - from.y).max(0.0) * 0.35;
            self.at = from.to(*to, e) + v3(0.0, 4.0 * e * (1.0 - e) * high, 0.0);
            if *k >= 1.0 {
                self.at = *to;
                self.leap = None;
                self.mood = Purr::Sit;
            }
        }
        if a.beat && self.mood == Purr::Dance {
            self.hop = 1.0;
        }
        self.hop = (self.hop - dt * 3.4).max(0.0);
        let sits = matches!(self.mood, Purr::Sit | Purr::Dance) && self.leap.is_none();
        self.sit.step(f32::from(u8::from(sits)), 2.4, 0.8, dt);
        self.arch.step(f32::from(u8::from(self.mood == Purr::Hiss)), 3.4, 0.6, dt);
        if self.mood == Purr::Walk || self.leap.is_some() {
            self.phase = (self.phase + dt * (0.9 + self.speed * 1.5)).fract();
        }
        let (mut yaw, mut pitch) = (0.7 * noise1(self.time * 0.4), 0.2 * noise1(self.time * 0.5 + 30.0));
        if let Some(q) = self.gaze {
            let d = Turn::yaw(self.yaw).back(q - self.skull());
            yaw = d.x.atan2(d.z).clamp(-1.4, 1.4);
            pitch = d.y.atan2((d.x * d.x + d.z * d.z).sqrt()).clamp(-0.7, 0.8);
        }
        self.head[0].step(yaw, 2.2, 0.8, dt);
        self.head[1].step(pitch - 0.12 * a.pulse, 2.2, 0.8, dt);
        let s = self.size;
        let turn = Turn::yaw(self.yaw);
        let root = self.tail_root();
        let (t, sit, arch) = (self.time, self.sit.x, self.arch.x);
        let beat = a.pulse;
        let flat = self.mood == Purr::Sleep;
        self.tail.link = 0.046 * s;
        self.tail.step(dt, root, V3::UP * -2.0, 60.0, |i| {
            let k = i as f32 / 8.0;
            let wag = (0.5 + 0.5 * k) * (0.10 * noise1(t * 1.3 + 9.0 - k) + 0.07 * beat * noise1(t * 0.9)) * s * 1.6;
            let up = lerp(lerp(0.30 * k, 0.05 - 0.16 * k, sit), 0.40 * k, arch);
            let back = lerp(-0.18 * k * (1.4 - k), -0.10 * k, sit);
            let q = if flat { v3(0.16 * (k * 2.8).sin(), -0.03, 0.10 * k + 0.05) } else { v3(wag, up, back + if sit > 0.5 { 0.10 * k * k } else { 0.0 }) };
            root + turn.of(q * s)
        });
        for q in &mut self.tail.p {
            q.y = q.y.max(self.at.y - if self.mood == Purr::Rest { 0.4 } else { -0.012 });
        }
    }

    fn body(&self) -> [V3; 3] {
        // Hips, shoulders, head in its own space.
        let (sit, arch, hop) = (self.sit.x, self.arch.x, self.hop);
        let bounce = 0.05 * (hop * PI).sin();
        let step = if self.mood == Purr::Walk { 0.006 * (self.phase * TAU * 2.0).sin() } else { 0.0 };
        if matches!(self.mood, Purr::Sleep | Purr::Rest) {
            return [v3(0.0, 0.062, -0.10), v3(0.02, 0.062, 0.08), v3(0.05, if self.mood == Purr::Rest { 0.12 } else { 0.065 }, 0.17)];
        }
        [
            v3(0.0, lerp(0.190, 0.075, sit) + 0.05 * arch + bounce + step, lerp(-0.115, -0.060, sit) + 0.03 * arch),
            v3(0.0, lerp(0.185, 0.190, sit) + 0.03 * arch + bounce - step, lerp(0.105, 0.045, sit) - 0.03 * arch),
            v3(0.0, lerp(0.262, 0.302, sit) + bounce, lerp(0.185, 0.085, sit)),
        ]
    }

    fn put(&self, v: V3) -> V3 {
        self.at + Turn::yaw(self.yaw).of(v * self.size)
    }

    pub fn skull(&self) -> V3 {
        self.put(self.body()[2])
    }

    fn tail_root(&self) -> V3 {
        let b = self.body()[0];
        self.put(b + v3(0.0, 0.01, -0.055))
    }

    pub fn draw(&self, p: &mut Painter, skins: &[Skin]) {
        if !p.sees(self.at, 0.7) {
            return;
        }
        let s = self.size;
        let turn = Turn::yaw(self.yaw);
        let [hips, chest, skull] = self.body();
        let arch = self.arch.x;
        // Trunk as a bent tube.
        let mid = (hips + chest) * 0.5 + v3(0.0, 0.010 + 0.07 * arch, 0.0);
        let along = |a: V3, b: V3| {
            let y = (a - b).unit();
            Turn::look((V3::UP - y * y.y + v3(0.0, 0.0, 0.02)).unit(), y)
        };
        let mut m = Mesh::default();
        let tip = chest + (chest - mid).unit() * 0.052;
        let end = hips + (hips - mid).unit() * 0.062;
        let fat = 1.0 + 0.20 * arch;
        let r = |at: V3, t: Turn, k: f32| Ring { at, turn: t, rx: k * fat, rz: k * 1.08 * fat };
        m.tube(
            &[r(tip, along(tip, chest), 0.016), r(chest, along(chest, mid), 0.052), r(mid, along(chest, hips), 0.050), r(hips, along(mid, hips), 0.058), r(end, along(hips, end), 0.018)],
            7,
            Wrap::new(Look::CatFur, 32.0, 0.0, 30.0),
            0.0,
        );
        let tint = p.tint;
        p.tint = tint.map(|v| v * self.glow);
        p.mesh(&m, &Place::sized(self.at, turn, s), skins);
        let q = |v: V3| self.at + turn.of(v * s);
        let head_turn = turn.then(&Turn::yaw(self.head[0].x)).then(&Turn::pitch(self.head[1].x));
        rod(p, q(chest + v3(0.0, 0.02, 0.01)), 0.040 * s, q(skull + v3(0.0, -0.02, -0.02)), 0.034 * s, Look::CatFur, skins);
        let place = Place::sized(q(skull), head_turn, s);
        p.mesh(&self.face, &place, skins);
        if self.hat {
            p.mesh(&self.cap, &place, skins);
        }
        // Legs: they walk crosswise.
        if !matches!(self.mood, Purr::Sleep | Purr::Rest) {
            let air = self.leap.is_some();
            for i in 0..4 {
                let (front, side) = (i < 2, if i % 2 == 0 { -1.0f32 } else { 1.0 });
                let root = if front { chest + v3(0.030 * side, -0.02, 0.012) } else { hips + v3(0.036 * side, -0.01, 0.0) };
                let ph = (self.phase + if (i == 0) || (i == 3) { 0.0 } else { 0.5 }).fract();
                let (mut dz, mut up) = (0.0, 0.0);
                if self.mood == Purr::Walk {
                    dz = 0.055 * (ph * TAU).cos();
                    up = 0.030 * (ph * TAU).sin().max(0.0);
                }
                if air {
                    dz = if front { 0.07 } else { -0.07 };
                    up = 0.07;
                }
                let sit = self.sit.x;
                let toe = if front { v3(root.x, 0.012 + up, root.z + dz + 0.012 * sit) } else { v3(root.x + 0.018 * side * sit, 0.012 + up, root.z + dz + 0.095 * sit) };
                let toe = toe + v3(0.0, 0.05 * (self.hop * PI).sin(), 0.0);
                let (knee, foot) = reach(root, toe, 0.105, 0.100, v3(0.0, 0.0, if front { -1.0 } else { 1.0 }));
                rod(p, q(root), if front { 0.022 } else { 0.034 } * s, q(knee), 0.016 * s, Look::CatFur, skins);
                rod(p, q(knee), 0.016 * s, q(foot), 0.013 * s, Look::CatFur, skins);
            }
        }
        for (i, w) in self.tail.p.windows(2).enumerate() {
            let k = 1.0 - i as f32 / 10.0;
            let fat = (0.017 + 0.020 * arch) * s;
            rod(p, w[0], fat * k.max(0.55), w[1], fat * (k - 0.1).max(0.5), Look::CatFur, skins);
        }
        p.tint = tint;
    }

    /// The little hat, wherever it is right now.
    pub fn draw_cap(&self, p: &mut Painter, at: &Place, skins: &[Skin]) {
        p.mesh(&self.cap, at, skins);
    }
}

/// A crow: sits, hops, flies up and finds a new place.
pub struct Crow {
    pub at: V3,
    pub vel: V3,
    pub flies: bool,
    flap: f32,
    pub look: f32,
    /// Where it wants to land; without it leaves.
    pub seat: Option<V3>,
    pub wait: f32,
}

impl Crow {
    pub fn new(at: V3, look: f32) -> Self {
        Self { at, vel: V3::ZERO, flies: false, flap: 0.0, look, seat: Some(at), wait: 0.0 }
    }

    /// Flies up because something frightened it.
    pub fn startle(&mut self, rng: &mut Rng, seat: Option<V3>) {
        if !self.flies {
            self.flies = true;
            self.vel = v3(rng.signed() * 2.4, rng.range(2.0, 3.4), rng.signed() * 1.6);
            self.wait = rng.range(1.6, 3.4);
        }
        self.seat = seat;
    }

    /// False when it is gone.
    pub fn step(&mut self, dt: f32, time: f32) -> bool {
        if !self.flies {
            return true;
        }
        self.wait -= dt;
        let (u, v) = curl(self.at.x * 0.13 + self.look * 7.0, self.at.y * 0.2, time * 0.3);
        let mut want = v3(u * 2.0 + 2.6 * (self.look - 0.5).signum(), 0.6 + v * 0.8, -0.4 + u);
        if self.wait < 0.0 {
            if let Some(s) = self.seat {
                let d = s - self.at;
                let far = d.len();
                want = d.unit() * (far * 1.6).clamp(0.5, 5.0) + v3(0.0, (far * 0.12).min(0.7), 0.0);
                if far < 0.12 {
                    self.at = s;
                    self.flies = false;
                    self.vel = V3::ZERO;
                    return true;
                }
            }
        }
        self.vel += (want - self.vel) * (1.0 - (-dt / 0.35).exp());
        self.at += self.vel * dt;
        self.flap += dt * (9.0 + 3.0 * self.vel.y.max(0.0));
        self.at.y < 16.0
    }

    pub fn draw(&self, p: &mut Painter, kit: &Kit, time: f32) {
        // Right before the lens it would only be a few black blocks.
        if p.view(self.at).z < 1.5 {
            return;
        }
        let right = p.turn.x.dot(self.vel) > 0.0;
        if self.flies {
            let f = [2, 3][(self.flap as usize) & 1];
            p.card(&kit.crows[f], self.at - V3::UP * 0.18, 0.40, right, true);
        } else {
            let hop = noise1(time * 1.1 + self.look * 60.0);
            let f = usize::from(hop > 0.55);
            p.card(&kit.crows[f], self.at - V3::UP * 0.02, 0.34, hash((time * 0.35 + self.look * 9.0) as i32) > 0.5, true);
        }
    }
}

pub struct Bat {
    pub at: V3,
    vel: V3,
    flap: f32,
    age: f32,
    life: f32,
}

impl Bat {
    pub fn new(at: V3, vel: V3, rng: &mut Rng) -> Self {
        Self { at, vel, flap: rng.unit() * 3.0, age: 0.0, life: rng.range(4.0, 8.0) }
    }

    pub fn step(&mut self, dt: f32, time: f32) -> bool {
        self.age += dt;
        let (u, v) = curl(self.at.x * 0.16 + self.flap * 0.02, self.at.y * 0.22, time * 0.6);
        let want = v3(self.vel.x.signum() * 2.4 + u * 2.6, v * 2.0 + (4.6 - self.at.y) * 0.35, self.vel.z * 0.6 + u);
        self.vel += (want - self.vel) * (1.0 - (-dt / 0.4).exp());
        self.at += self.vel * dt;
        self.flap += dt * 12.0;
        self.age < self.life
    }

    pub fn draw(&self, p: &mut Painter, kit: &Kit) {
        let f = [0, 1, 2, 1][(self.flap as usize) & 3];
        p.card(&kit.bats[f], self.at, 0.26, false, true);
    }
}

pub const SOUL: Ink = shine(120, 226, 232);

/// A freed soul. It follows its neighbour in the train like a fish in a shoal.
pub struct Soul {
    pub at: V3,
    pub vel: V3,
    pub look: f32,
    /// 0..1 while it appears.
    pub age: f32,
    /// Colour of its light.
    pub hue: Ink,
    pub joy: f32,
}

impl Soul {
    pub fn new(at: V3, look: f32, hue: Ink) -> Self {
        Self { at, vel: v3(0.0, 0.6, 0.0), look, age: 0.0, hue, joy: 0.0 }
    }

    pub fn step(&mut self, dt: f32, time: f32, goal: V3, a: &BarAudio) {
        self.age += dt;
        if a.beat {
            self.joy = 1.0;
        }
        self.joy *= (-dt / 0.25).exp();
        let t = time * 0.6 + self.look * 60.0;
        let wob = v3(noise1(t) * 0.5, noise1(t + 40.0) * 0.28 + 0.12 * self.joy * a.loud, noise1(t + 80.0) * 0.4);
        let d = goal + wob - self.at;
        let want = d * 1.5;
        let k = want.len();
        let want = if k > 4.5 { want * (4.5 / k) } else { want };
        self.vel += (want - self.vel) * (1.0 - (-dt / 0.45).exp());
        self.at += self.vel * dt;
    }

    pub fn draw(&self, p: &mut Painter, kit: &Kit, time: f32, level: f32) {
        let f = ((time * 5.0 + self.look * 30.0) as usize) % kit.souls.len();
        let size = (0.34 + 0.12 * self.look) * (0.6 + 0.4 * smoothstep(0.0, 0.8, self.age)) * (1.0 + 0.16 * self.joy);
        let tint = p.tint;
        let h = self.hue;
        // The picture is painted in the blue of most souls.
        p.tint = [0.35 + 0.65 * f32::from(h[0]) / 120.0, 0.35 + 0.65 * f32::from(h[1]) / 226.0, 0.35 + 0.65 * f32::from(h[2]) / 232.0];
        p.card_with(&kit.souls[f], self.at - V3::UP * (size * 0.8), size, p.turn.x.dot(self.vel) < 0.0, false, smoothstep(0.0, 0.5, self.age) * (0.72 + 0.28 * level) * smoothstep(1.0, 2.0, p.view(self.at).z));
        p.tint = tint;
    }

    pub fn shine(&self, p: &mut Painter, level: f32) {
        p.halo(self.at, 0.42 + 0.22 * level + 0.2 * self.joy, self.hue, (0.30 + 0.35 * level) * smoothstep(0.0, 0.5, self.age));
    }
}

/// The black horse of the rider.
pub struct Horse {
    pub at: V3,
    pub yaw: f32,
    pub speed: f32,
    /// Rears up, 0..1.
    pub rear: Spring,
    pub rears: bool,
    pub phase: f32,
    mane: Drape,
    tail: Drape,
    body: Mesh,
    neck: Mesh,
    head: Mesh,
    nod: Spring,
}

impl Horse {
    pub fn new(at: V3, yaw: f32) -> Self {
        let along = |z: f32, y: f32, rx: f32, ry: f32| Ring { at: v3(0.0, y, z), turn: Turn { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, 1.0), z: v3(0.0, -1.0, 0.0) }, rx, rz: ry };
        let mut body = Mesh::default();
        body.tube(
            &[along(0.66, 1.18, 0.06, 0.10), along(0.55, 1.20, 0.19, 0.25), along(0.30, 1.18, 0.25, 0.31), along(-0.05, 1.15, 0.27, 0.31), along(-0.42, 1.18, 0.27, 0.30), along(-0.62, 1.22, 0.20, 0.23), along(-0.72, 1.24, 0.06, 0.09)],
            10,
            Wrap::new(Look::HorseFur, 64.0, 0.0, 63.0),
            0.0,
        );
        // Saddle cloth.
        body.tube(&[along(0.18, 1.18, 0.275, 0.325), along(-0.28, 1.18, 0.285, 0.325)], 10, Wrap::new(Look::Carpet, 64.0, 0.0, 31.0), 0.0);
        let mut neck = Mesh::default();
        neck.tube(&[ring(0.62, 0.075, 0.13, 0.02), ring(0.30, 0.10, 0.18, 0.0), ring(-0.10, 0.15, 0.26, -0.06)], 8, Wrap::new(Look::HorseFur, 48.0, 0.0, 40.0), 0.0);
        let mut head = Mesh::default();
        head.tube(&[along(0.40, -0.10, 0.045, 0.050), along(0.34, -0.09, 0.068, 0.080), along(0.18, -0.045, 0.074, 0.090), along(0.02, 0.0, 0.092, 0.125), along(-0.10, 0.02, 0.070, 0.09)], 8, Wrap::new(Look::HorseFur, 32.0, 0.0, 40.0), 0.0);
        for s in [-1.0f32, 1.0] {
            let e = v3(0.082 * s, 0.040, 0.075);
            let n = v3(0.010 * s, 0.0, 0.0);
            let q = [e + n + v3(0.0, 0.024, -0.030), e + n + v3(0.0, 0.018, 0.034), e + n + v3(0.0, -0.018, 0.030), e + n + v3(0.0, -0.016, -0.026)];
            let q = if s > 0.0 { q } else { [q[1], q[0], q[3], q[2]] };
            head.quad(q, [[4.0, 4.0]; 4], Look::Rage as usize);
            let c = v3(0.045 * s, 0.13, -0.04);
            head.sheet([c + v3(-0.025, 0.0, 0.0), c + v3(0.0, 0.13, 0.01), c + v3(0.025, 0.0, 0.0), c], [[0.0, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]], Look::HorseFur);
        }
        let mane = Drape::new(9, 5, false, Look::Mane as usize, [64.0, 0.0, 63.9], |a, k| v3(0.10 * k, 0.66 - 0.72 * a - 0.10 * k, -0.115 - 0.10 * a - 0.26 * k)).with(0.12, 0.35, 2.0);
        let tail = Drape::new(5, 8, false, Look::Mane as usize, [40.0, 0.0, 63.9], |a, k| v3((a - 0.5) * (0.06 + 0.16 * k), 1.30 - 0.80 * k, -0.70 - 0.22 * k)).with(0.10, 0.5, 2.0);
        Self { at, yaw, speed: 0.0, rear: Spring::default(), rears: false, phase: 0.0, mane, tail, body, neck, head, nod: Spring::default() }
    }

    fn base(&self) -> Place {
        // Turns around the hind legs when it rears.
        let k = self.rear.x;
        let turn = Turn::yaw(self.yaw).then(&Turn::pitch(0.85 * k + 0.05 * (self.phase * TAU).sin() * smoothstep(0.5, 4.0, self.speed)));
        let pivot = v3(0.0, 1.0, -0.55);
        let lift = 0.09 * (self.phase * TAU + 1.0).sin().abs() * smoothstep(1.0, 5.0, self.speed);
        Place::new(self.at + Turn::yaw(self.yaw).of(pivot) - turn.of(pivot) + V3::UP * lift, turn)
    }

    /// Where the rider sits.
    pub fn saddle(&self) -> (V3, Turn) {
        let b = self.base();
        (b.of(v3(0.0, 1.46, -0.02)), b.turn)
    }

    fn skull(&self) -> (Place, Place) {
        let b = self.base();
        let neck = b.turn.then(&Turn::pitch(-0.62 + 0.12 * self.nod.x + 0.25 * self.rear.x));
        let n = Place::new(b.of(v3(0.0, 1.28, 0.50)), neck);
        let head = b.turn.then(&Turn::pitch(-0.55 + 0.20 * self.nod.x + 0.35 * self.rear.x));
        (n, Place::new(n.of(v3(0.0, 0.62, 0.05)), head))
    }

    pub fn step(&mut self, dt: f32, wind: V3) {
        self.phase = (self.phase + dt * (0.35 + 0.42 * self.speed.min(6.0)) * f32::from(u8::from(self.speed > 0.1))).fract();
        self.rear.step(f32::from(u8::from(self.rears)), 1.1, 0.6, dt);
        self.nod.step((self.phase * TAU).sin() * smoothstep(0.3, 4.0, self.speed), 3.0, 0.6, dt);
        let blow = wind - v3(self.yaw.sin(), 0.0, self.yaw.cos()) * (self.speed * 1.6);
        let (neck, _) = self.skull();
        self.mane.step(dt, &neck, blow, &[(neck.of(v3(0.0, 0.6, 0.0)), neck.of(v3(0.0, 0.0, -0.02)), 0.12)], self.phase * 3.0);
        let b = self.base();
        self.tail.step(dt, &b, blow, &[(b.of(v3(0.0, 1.2, -0.3)), b.of(v3(0.0, 1.2, -0.5)), 0.22)], self.phase * 2.0 + 9.0);
    }

    pub fn draw(&self, p: &mut Painter, skins: &[Skin]) {
        let b = self.base();
        if !p.sees(b.of(v3(0.0, 1.2, 0.0)), 1.9) {
            return;
        }
        p.mesh(&self.body, &b, skins);
        let (n, h) = self.skull();
        p.mesh(&self.neck, &n, skins);
        p.mesh(&self.head, &h, skins);
        let gallop = smoothstep(1.5, 4.0, self.speed);
        let going = smoothstep(0.1, 0.8, self.speed);
        for i in 0..4 {
            let (front, side) = (i < 2, if i % 2 == 0 { -1.0f32 } else { 1.0 });
            let root = v3(0.15 * side, if front { 1.08 } else { 1.12 }, if front { 0.42 } else { -0.48 });
            // Walk: one after the other; gallop: front pair, then hind pair.
            let ph = lerp([0.0, 0.5, 0.75, 0.25][i], [0.0, 0.12, 0.50, 0.62][i], gallop);
            let ph = (self.phase + ph) * TAU;
            let swing = going * lerp(0.26, 0.52, gallop);
            let mut toe = v3(root.x * 0.9, 0.06 + going * lerp(0.12, 0.30, gallop) * ph.sin().max(0.0), root.z + swing * ph.cos());
            if front && self.rear.x > 0.02 {
                let k = self.rear.x.clamp(0.0, 1.2);
                let paw = 0.16 * (self.phase * TAU * 2.0 + side).sin();
                toe = toe.to(v3(root.x, 0.62 + paw, root.z + 0.42), k);
            }
            let r = b.of(root);
            let t = if !front && self.rear.x > 0.02 { self.at + Turn::yaw(self.yaw).of(toe) } else { b.of(toe) };
            let pole = b.turn.of(v3(0.0, 0.0, if front { 1.0 } else { -1.0 }));
            let (knee, hoof) = reach(r, t, 0.56, 0.54, pole);
            rod(p, r, if front { 0.105 } else { 0.14 }, knee, 0.058, Look::HorseFur, skins);
            rod(p, knee, 0.055, hoof, 0.038, Look::HorseFur, skins);
            rod(p, hoof + (knee - hoof).unit() * 0.09, 0.048, hoof - (knee - hoof).unit() * 0.03, 0.070, Look::Iron, skins);
        }
        self.mane.draw(p, skins);
        self.tail.draw(p, skins);
    }

    pub fn nostrils(&self) -> V3 {
        self.skull().1.of(v3(0.0, -0.10, 0.44))
    }

    pub fn eyes(&self) -> [V3; 2] {
        let h = self.skull().1;
        [h.of(v3(-0.09, 0.04, 0.08)), h.of(v3(0.09, 0.04, 0.08))]
    }
}
