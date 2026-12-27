//! The crypt under the church: walls of bones, ledges full of skulls that can sing, and a small
//! one that goes along with the girl for the rest of the night.

use super::nave::panel;
use super::shapes::{bar, ring, rod, Wrap};
use super::skins::Look;
use super::solid::{v3, Lamp, Mesh, Painter, Place, Skin, Turn, V3};
use super::yard::{Kit, EMBER, WAX};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{ease, Spring};
use crate::tale::canvas::shine;

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;

/// Middle of the round end of the crypt.
pub const MID: V3 = v3(0.0, 0.0, 2.0);
/// Ledges of the choir: radius, height, size of the skulls, and how many stand there.
pub const TIERS: [(f32, f32, f32, usize); 3] = [(3.30, 0.72, 2.9, 10), (3.74, 1.64, 2.55, 11), (4.16, 2.50, 2.25, 11)];
/// Half an angle of the ledges, and the walls.
const WIDE: f32 = 1.80;
pub const WALL: f32 = 4.85;
const SPRING: f32 = 3.9;
const RISE: f32 = 2.3;
pub const DOOR: f32 = -8.6;
/// Where the master and the singer stand.
pub const DESK: V3 = v3(-1.55, 0.42, 2.9);
pub const PLACE: V3 = v3(1.55, 0.24, 2.6);
/// Rings with candles that hang from the vault.
pub const RINGS: [V3; 2] = [v3(-2.15, 3.75, 2.9), v3(2.15, 3.75, 2.9)];

/// Place of one of the 32 singers: on its ledge, and the direction it looks at.
pub fn seat(i: usize) -> (V3, f32, f32) {
    let mut i = i;
    let mut tier = 0;
    while i >= TIERS[tier].3 {
        i -= TIERS[tier].3;
        tier += 1;
    }
    let (r, high, size, n) = TIERS[tier];
    // The deepest voices stand outside, left and right in turns.
    let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
    let step = 2.0 * (WIDE - 0.10) / (n - 1) as f32;
    let a = if n % 2 == 1 && i == n - 1 { 0.0 } else { side * (WIDE - 0.10 - step * (i / 2) as f32) };
    let at = MID + v3(a.sin() * r, high + 0.125 * size, a.cos() * r);
    (at, a + PI, size)
}

/// Texture from the front, as on the heads of the skeletons.
fn project(m: &mut Mesh, off: V3) {
    for c in &mut m.corners {
        let at = c.at + off;
        let u = if at.z > 0.0 { at.x / 0.093 * 30.0 } else { 30.0f32.copysign(at.x) };
        c.uv = [(32.0 + u).clamp(1.0, 62.9), (1.0 + (0.130 - at.y) / 0.255 * 62.0).clamp(0.0, 63.0)];
    }
    m.mend_back(32.0);
}

/// A skull that can open its mouth. Real size; the origin is in the middle of the head.
pub struct Skull {
    top: Mesh,
    jaw: Mesh,
    throat: Mesh,
}

const HINGE: V3 = v3(0.0, -0.030, -0.015);

impl Skull {
    pub fn new() -> Self {
        let r = |y: f32, rx: f32, rz: f32, z: f32| ring(y, rx, rz, z);
        let wrap = Wrap::new(Look::Skull, 64.0, 1.0, 52.0);
        let mut top = Mesh::default();
        let last = r(-0.080, 0.054, 0.080, 0.016);
        top.tube(&[r(0.130, 0.012, 0.012, -0.012), r(0.116, 0.062, 0.070, -0.012), r(0.072, 0.091, 0.107, -0.008), r(0.018, 0.092, 0.108, 0.0), r(-0.034, 0.079, 0.099, 0.006), r(-0.062, 0.060, 0.088, 0.012), last], 9, wrap, 0.0);
        project(&mut top, V3::ZERO);
        top.lid(&last, 9, false, Look::CatFur, [8.0, 8.0], 60.0);
        let mut jaw = Mesh::default();
        let high = r(-0.082 - HINGE.y, 0.052, 0.076, 0.016 - HINGE.z);
        jaw.tube(&[high, r(-0.106 - HINGE.y, 0.049, 0.072, 0.018 - HINGE.z), r(-0.126 - HINGE.y, 0.032, 0.050, 0.024 - HINGE.z)], 9, wrap, 0.0);
        project(&mut jaw, HINGE);
        jaw.lid(&high, 9, true, Look::Petal, [8.0, 8.0], 40.0);
        for s in [-1.0f32, 1.0] {
            let (a, b) = (v3(0.074 * s, 0.012, 0.0), v3(0.052 * s, -0.060, 0.030));
            let q = v3(0.0, 0.0, 0.030);
            jaw.sheet([a, a + q, b + q, b], [[0.0, 0.0], [8.0, 0.0], [8.0, 14.0], [0.0, 14.0]], Look::Bone);
        }
        let mut throat = Mesh::default();
        let z = 0.040;
        throat.quad([v3(0.042, -0.070, z), v3(-0.042, -0.070, z), v3(-0.042, -0.165, z), v3(0.042, -0.165, z)], [[0.0, 0.0], [15.0, 0.0], [15.0, 15.0], [0.0, 15.0]], Look::Ember as usize);
        Self { top, jaw, throat }
    }

    /// `open` is the angle of the jaw, `eyes` and `voice` the light in its eyes and in its mouth.
    pub fn draw(&self, p: &mut Painter, at: &Place, open: f32, eyes: f32, voice: f32, skins: &[Skin]) {
        let old = p.glow;
        p.glow = eyes;
        p.mesh(&self.top, at, skins);
        let hinge = Place { at: at.of(HINGE), turn: at.turn.then(&Turn::pitch(-open)), size: at.size };
        p.mesh(&self.jaw, &hinge, skins);
        if open > 0.07 {
            p.glow = voice;
            p.mesh(&self.throat, at, skins);
        }
        p.glow = old;
    }

    /// Everything in one piece, for the ones that sleep for ever.
    fn bake(&self, m: &mut Mesh, at: &Place) {
        m.join(&self.top, at);
        m.join(&self.jaw, &Place { at: at.of(HINGE), ..*at });
    }
}

/// The room, and what hangs in it.
pub struct Vault {
    room: Mesh,
    round: Mesh,
    hoop: Mesh,
    note: Mesh,
}

impl Vault {
    pub fn new(skull: &Skull) -> Self {
        let mut room = Mesh::default();
        let mut round = Mesh::default();
        let on = |a: f32, r: f32, y: f32| MID + v3(a.sin() * r, y, a.cos() * r);
        let steps = 20;
        let k = 36.0;
        for i in 0..steps {
            let (a, b) = (-WIDE + 2.0 * WIDE * i as f32 / steps as f32, -WIDE + 2.0 * WIDE * (i + 1) as f32 / steps as f32);
            // Seen from the middle: `a` is on the left.
            let mut face = |r0: f32, y0: f32, r1: f32, y1: f32, look: Look, k: f32| {
                let l = (r0 + r1) * 0.5 * (b - a) * k;
                let h = (r1 - r0).hypot(y1 - y0) * k;
                let off = i as f32 * l;
                round.quad([on(a, r1, y1), on(b, r1, y1), on(b, r0, y0), on(a, r0, y0)], [[off, 0.0], [off + l, 0.0], [off + l, h], [off, h]], look as usize);
            };
            let mut low = 0.0;
            for (t, (r, high, _, _)) in TIERS.into_iter().enumerate() {
                let front = r - 0.36;
                face(front, low, front, high - 0.07, Look::Bones, k);
                face(front, high - 0.07, front - 0.05, high, Look::Stone, 30.0);
                let next = TIERS.get(t + 1).map_or(WALL, |n| n.0 - 0.36);
                face(front - 0.05, high, next, high, Look::Stone, 24.0);
                low = high;
            }
            face(WALL, low, WALL, SPRING, Look::Bones, k);
            // Half a dome, darker towards its top.
            for j in 0..4 {
                let (p, q) = (j as f32 / 4.0 * PI * 0.5, (j + 1) as f32 / 4.0 * PI * 0.5);
                face(WALL * p.cos(), SPRING + RISE * p.sin(), (WALL * q.cos()).max(0.05), SPRING + RISE * q.sin(), Look::Brick, 20.0);
            }
        }
        for s in [-1.0f32, 1.0] {
            // The ledges end at a wall of stone.
            let a = WIDE * s;
            let mut low = 0.0;
            for (r, high, _, _) in TIERS {
                let front = r - 0.41;
                let q = [on(a, front, high), on(a, WALL, high), on(a, WALL, low), on(a, front, low)];
                let l = (WALL - front) * 24.0;
                let (l, h) = (l * 1.5, (high - low) * 36.0);
                room.sheet(q, [[0.0, 0.0], [l, 0.0], [l, h], [0.0, h]], Look::Bones);
                low = high;
            }
            // A pillar in front of it, with the oldest skull of all.
            let c = |y: f32, r: f32| ring(y, r, r, 0.0);
            let mut col = Mesh::default();
            col.tube(&[c(2.62, 0.40), c(2.44, 0.36), c(2.34, 0.25), c(0.40, 0.25), c(0.28, 0.38), c(0.0, 0.42)], 8, Wrap::new(Look::Bones, 112.0, 0.0, 96.0), 0.0);
            col.lid(&c(2.62, 0.40), 8, true, Look::Hewn, [30.0, 30.0], 40.0);
            for k in 0..3 {
                let at = on(a + 0.02 * s, TIERS[0].0 - 0.50 + 0.86 * k as f32, 0.0);
                room.join(&col, &Place::sized(at, Turn::NONE, 1.0 + 0.16 * k as f32));
                skull.bake(&mut room, &Place::sized(at + V3::UP * (2.62 * (1.0 + 0.16 * k as f32) + 0.32), Turn::yaw(a + PI + 0.55 * s), 2.6));
            }
            let long = MID.z - DOOR;
            panel(&mut room, v3(WALL * s, SPRING, if s > 0.0 { MID.z } else { DOOR }), v3(0.0, 0.0, long) * -s, v3(0.0, -SPRING, 0.0), [6, 3], Look::Bones, k);
            // Pillars of bones, and arches of bones between them.
            for z in [-6.4f32, -3.4, -0.4] {
                let c = |y: f32, r: f32| ring(y, r, r, 0.0);
                let mut col = Mesh::default();
                col.tube(&[c(SPRING, 0.46), c(SPRING - 0.18, 0.42), c(SPRING - 0.30, 0.30), c(0.42, 0.30), c(0.30, 0.42), c(0.0, 0.46)], 8, Wrap::new(Look::Bones, 128.0, 0.0, 140.0), 0.0);
                room.join(&col, &Place::new(v3((WALL - 0.22) * s, 0.0, z), Turn::NONE));
                skull.bake(&mut room, &Place::sized(v3((WALL - 0.60) * s, SPRING - 0.42, z), Turn::yaw(-s * PI * 0.5), 1.9));
            }
        }
        // Barrel vault over the way in.
        for i in 0..8 {
            let (a, b) = (i as f32 / 8.0 * PI, (i + 1) as f32 / 8.0 * PI);
            let q = |a: f32, z: f32| v3(-a.cos() * WALL, SPRING + a.sin() * RISE, z);
            for j in 0..3 {
                let long = (MID.z - DOOR) / 3.0;
                let (z0, z1) = (DOOR + long * j as f32, DOOR + long * (j + 1) as f32);
                room.quad([q(a, z1), q(b, z1), q(b, z0), q(a, z0)], [[0.0, 0.0], [40.0, 0.0], [40.0, 70.0], [0.0, 70.0]], Look::Brick as usize);
            }
        }
        for z in [-6.4f32, -3.4, -0.4, MID.z + 0.05] {
            let pts: Vec<V3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * PI; v3(-a.cos() * (WALL - 0.08), SPRING + a.sin() * (RISE - 0.06), z) }).collect();
            bar(&mut room, &pts, 0.13, Look::Bones);
        }
        for i in 1..6 {
            let a = -PI * 0.5 + PI * i as f32 / 6.0;
            let pts: Vec<V3> = (0..=5).map(|j| { let q = j as f32 / 5.0 * PI * 0.5; on(a, (WALL - 0.08) * q.cos(), SPRING + (RISE - 0.06) * q.sin()) }).collect();
            bar(&mut round, &pts, 0.09, Look::Bone);
        }
        // Stairs up to the night.
        panel(&mut room, v3(WALL, SPRING + RISE, DOOR), v3(-2.0 * WALL, 0.0, 0.0), v3(0.0, -SPRING - RISE, 0.0), [5, 4], Look::Brick, 20.0);
        for i in 0..6 {
            room.block(v3(0.0, 0.0, DOOR + 0.18 + 0.32 * i as f32), v3(1.25, 1.44 - 0.24 * i as f32, 0.18), Look::Stone, 24.0);
        }
        room.quad([v3(0.95, 3.9, DOOR + 0.04), v3(-0.95, 3.9, DOOR + 0.04), v3(-0.95, 1.3, DOOR + 0.04), v3(0.95, 1.3, DOOR + 0.04)], [[0.0, 0.0], [64.0, 0.0], [64.0, 95.9], [0.0, 95.9]], Look::Portal as usize);
        // Steps for the master and for the one who sings.
        room.block(v3(DESK.x, 0.0, DESK.z), v3(0.62, DESK.y - 0.05, 0.56), Look::Knots, 40.0);
        room.block(v3(DESK.x, DESK.y - 0.05, DESK.z), v3(0.68, 0.05, 0.62), Look::Hewn, 40.0);
        room.block(v3(PLACE.x, 0.0, PLACE.z), v3(0.54, PLACE.y - 0.04, 0.50), Look::Knots, 40.0);
        room.block(v3(PLACE.x, PLACE.y - 0.04, PLACE.z), v3(0.58, 0.04, 0.54), Look::Velvet, 40.0);
        // Small ones sleep between the singers.
        let mut n = 0;
        for (t, (r, high, _, many)) in TIERS.into_iter().enumerate() {
            let step = 2.0 * (WIDE - 0.10) / (many - 1) as f32;
            for i in 0..many - 1 {
                n += 1;
                if n % 3 == 1 {
                    continue;
                }
                let a = -WIDE + 0.10 + step * (i as f32 + 0.5);
                let size = 1.05 + 0.25 * ((n * 7 % 5) as f32 / 5.0);
                let turn = Turn::yaw(a + PI + 0.5 * ((n * 3 % 7) as f32 / 3.0 - 1.0)).then(&Turn::roll(0.3 * ((n * 5 % 4) as f32 / 3.0 - 0.5)));
                skull.bake(&mut round, &Place::sized(on(a, r - 0.08, high + 0.115 * size), turn, size));
                if n % 2 == 0 && t < 2 {
                    // One on top of the other.
                    skull.bake(&mut round, &Place::sized(on(a + 0.02, r + 0.02, high + 0.335 * size), Turn::yaw(a + PI - 0.3), size * 0.92));
                }
            }
        }

        let mut hoop = Mesh::default();
        let at = |a: f32, r: f32, y: f32| v3(a.sin() * r, y, a.cos() * r);
        let pts: Vec<V3> = (0..=12).map(|i| at(i as f32 / 12.0 * TAU, 0.62, 0.0)).collect();
        bar(&mut hoop, &pts, 0.040, Look::Bone);
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU;
            // Thigh bones hold the ring, a skull looks out of every joint.
            bar(&mut hoop, &[at(a, 0.62, 0.0), at(a, 0.05, 0.62)], 0.030, Look::Bone);
            skull.bake(&mut hoop, &Place::sized(at(a, 0.68, 0.04), Turn::yaw(a), 0.95));
        }
        bar(&mut hoop, &[v3(0.0, 2.4, 0.0), v3(0.0, 0.60, 0.0)], 0.018, Look::Iron);
        skull.bake(&mut hoop, &Place::sized(v3(0.0, 0.56, 0.0), Turn::NONE, 1.2));

        let mut note = Mesh::default();
        let c = |y: f32, r: f32| ring(y, r, r, 0.0);
        note.tube(&[c(1.06, 0.02), c(0.10, 0.025), c(0.0, 0.17)], 6, Wrap::new(Look::Iron, 24.0, 0.0, 50.0), 0.0);
        note.sheet([v3(-0.24, 1.36, 0.10), v3(0.24, 1.36, 0.10), v3(0.24, 1.03, -0.06), v3(-0.24, 1.03, -0.06)], [[0.0, 0.0], [15.0, 0.0], [15.0, 15.0], [0.0, 15.0]], Look::Iron);
        Self { room, round, hoop, note }
    }

    /// Middle of a chandelier that hangs `a` to the side.
    pub fn ring_at(i: usize, a: f32) -> V3 {
        let top = RINGS[i] + V3::UP * 2.4;
        top + v3(a.sin(), -a.cos(), 0.0) * 2.4
    }

    pub fn draw(&self, p: &mut Painter, skins: &[Skin], swing: [f32; 2]) {
        let home = Place::new(V3::ZERO, Turn::NONE);
        let old = p.glow;
        // Those who sleep for ever keep their eyes shut.
        p.glow = 0.10;
        p.mesh(&self.room, &home, skins);
        p.mesh(&self.round, &home, skins);
        for (i, a) in swing.into_iter().enumerate() {
            p.mesh(&self.hoop, &Place::new(Self::ring_at(i, a), Turn::roll(-a)), skins);
        }
        p.glow = old;
        p.mesh(&self.note, &Place::new(DESK + v3(0.25, 0.0, 0.42), Turn::yaw(0.25)), skins);
    }

    /// Is there room for a camera, and nothing big before it?
    pub fn clear(eye: V3, _to: V3) -> bool {
        let inside = eye.x.abs() < WALL - 0.75 && eye.z > DOOR + 2.4 && eye.y > 0.3 && eye.y < 5.0;
        let d = (eye - MID).flat();
        let free = eye.z < MID.z - 0.6 || d.len() < if eye.y > 1.9 { 3.1 } else { 2.75 };
        inside && free && [DESK, PLACE].iter().all(|q| (*q - eye).flat().len() > 0.9)
    }
}

/// A small skull with a candle on its head.
pub struct Pal {
    pub at: V3,
    pub yaw: f32,
    vel: V3,
    down: bool,
    squash: Spring,
    jaw: Spring,
    rest: f32,
    time: f32,
    /// Sits on something that moves.
    seat: Option<V3>,
}

impl Pal {
    pub const SIZE: f32 = 1.35;

    pub fn new(at: V3, yaw: f32) -> Self {
        Self { at, yaw, vel: V3::ZERO, down: true, squash: Spring::default(), jaw: Spring::default(), rest: 0.0, time: 0.0, seat: None }
    }

    pub fn place(&mut self, at: V3, yaw: f32) {
        *self = Self { time: self.time, ..Self::new(at, yaw) };
    }

    /// It is taken along until the next step.
    pub fn carry(&mut self, seat: V3, yaw: f32) {
        self.seat = Some(seat);
        self.at.x = seat.x;
        self.at.z = seat.z;
        if self.down {
            self.at.y = seat.y;
        }
        self.yaw = yaw;
    }

    /// Hops to `goal` on every beat and looks at `eyes` when it is there. True when it lands.
    pub fn step(&mut self, dt: f32, a: &BarAudio, goal: V3, eyes: V3) -> bool {
        self.time += dt;
        self.rest += dt;
        self.squash.step(0.0, 5.0, 0.35, dt);
        self.squash.x = self.squash.x.clamp(-0.3, 0.3);
        self.jaw.step(if self.down { 0.05 + 0.30 * a.high * a.pulse } else { 0.34 }, 6.0, 0.4, dt);
        let goal = self.seat.take().unwrap_or(goal);
        let way = (goal - self.at).flat();
        let far = way.len();
        let look = if far > 0.55 { way } else { (eyes - self.at).flat() };
        let turn = (look.x.atan2(look.z) - self.yaw + PI).rem_euclid(TAU) - PI;
        self.yaw += turn * (1.0 - (-dt / 0.13).exp());
        if self.down {
            let hit = (a.beat || a.kick) && self.rest > 0.10;
            if hit || self.rest > if far > 0.55 { 0.42 } else { 1.5 } {
                let up = 1.35 + 0.55 * far.min(2.0) + 0.5 * a.bass;
                // In the air as long as gravity allows.
                let air = 2.0 * up / 9.0;
                self.vel = way.unit() * if far > 0.55 { far.min(1.9) / air } else { 0.0 } + V3::UP * up;
                self.down = false;
                self.squash.v += 2.4;
            }
            self.at.y += (goal.y - self.at.y).clamp(-2.0 * dt, 2.0 * dt);
            return false;
        }
        self.vel.y -= 9.0 * dt;
        self.at += self.vel * dt;
        if self.vel.y < 0.0 && self.at.y <= goal.y {
            self.at.y = goal.y;
            self.down = true;
            self.rest = 0.0;
            self.squash.v -= 3.2;
            self.jaw.v -= 2.0;
            return true;
        }
        false
    }

    fn body(&self) -> Place {
        let k = self.squash.x;
        let lean = if self.down { 0.0 } else { (0.10 * self.vel.y).clamp(-0.25, 0.25) };
        let turn = Turn::yaw(self.yaw).then(&Turn::pitch(lean));
        let mut at = Place::sized(self.at + V3::UP * (0.126 * Self::SIZE * (1.0 + k)), turn, Self::SIZE);
        at.size.y *= 1.0 + k;
        at.size.x *= 1.0 - 0.5 * k;
        at.size.z *= 1.0 - 0.5 * k;
        at
    }

    /// Tip of its candle.
    pub fn wick(&self) -> V3 {
        self.body().of(v3(0.0, 0.205, -0.01))
    }

    pub fn lamp(&self, level: f32) -> Lamp {
        Lamp { at: self.wick() + V3::UP * 0.05, reach: 2.6 + level, color: WAX.map(|v| v * (0.55 + 0.5 * level)) }
    }

    pub fn draw(&self, p: &mut Painter, kit: &Kit, level: f32) {
        if !p.sees(self.at, 0.6) {
            return;
        }
        let at = self.body();
        kit.skull.draw(p, &at, self.jaw.x.max(0.0), 0.75 + 0.6 * level, 0.6 + 0.6 * level, &kit.skins);
        rod(p, self.wick(), 0.022, at.of(v3(0.0, 0.118, -0.01)), 0.034, Look::Bone, &kit.skins);
        let f = ((self.time * 9.0) as usize) % kit.flames.len();
        p.card(&kit.flames[f], self.wick() - V3::UP * 0.01, 0.13 + 0.12 * level, false, false);
    }

    pub fn shine(&self, p: &mut Painter, level: f32) {
        p.halo(self.wick() + V3::UP * 0.06, 0.45 + 0.3 * level, EMBER, 0.36 + 0.3 * level);
        p.halo(self.wick() + V3::UP * 0.05, 0.12, shine(255, 240, 200), 0.6);
    }
}

/// Brightness of a mouth that sings.
pub fn voice(level: f32, dt: f32, now: &mut f32) {
    ease(now, level, if level > *now { 0.02 } else { 0.10 }, dt);
}
