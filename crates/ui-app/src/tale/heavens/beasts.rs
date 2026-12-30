//! The star animals. Their bodies are pieces of night sky with a drawn edge; the stars in them stay
//! where they belong while the body moves. Feet stand where they step, tails and manes hang.

use std::f32::consts::{PI, TAU};

use egui::{vec2, Vec2};

use super::pen::{bend, rgb, Pen, Tint};
use super::walker::joint;
use super::World;
use crate::progress_bar::scene::rng::{hash, lerp, mix_rgb, noise1, smoothstep, Rgb, Spring};
use crate::tale::cloth::{Chain, Pull};

/// Piece of a body: from, half width there, to, half width there.
pub type Limb = (Vec2, f32, Vec2, f32);

#[derive(Debug, Clone, Copy)]
pub struct Skin {
    pub fill: Rgb,
    /// Lighter side, for bellies, manes and fins.
    pub pale: Rgb,
    pub line: Rgb,
    pub lw: f32,
}

pub const NIGHT: Skin = Skin { fill: rgb(0x0e1436), pale: rgb(0x33479c), line: rgb(0xffe6b0), lw: 1.7 };
pub const ROSE: Skin = Skin { fill: rgb(0x2a0c2c), pale: rgb(0xa23a6a), line: rgb(0xffd2b0), lw: 1.7 };
pub const SEA: Skin = Skin { fill: rgb(0x0a2c40), pale: rgb(0x1f7f8a), line: rgb(0xd8fff0), lw: 1.7 };
pub const FLAME: Skin = Skin { fill: rgb(0x2b0a0a), pale: rgb(0xc8411c), line: rgb(0xffd27a), lw: 1.7 };

/// Prints limbs as one body with one edge around all of them.
pub fn flesh(pen: &mut Pen, skin: &Skin, fill: Rgb, limbs: &[Limb]) {
    for (a, ra, b, rb) in limbs {
        pen.line(*a, ra + skin.lw, *b, rb + skin.lw, skin.line);
    }
    for (a, ra, b, rb) in limbs {
        pen.line(*a, *ra, *b, *rb, fill);
    }
}

/// Stars inside a body; each listens to its own band.
pub fn specks(pen: &mut Pen, w: &World, skin: &Skin, limbs: &[Limb], n: usize, salt: i32, r: f32) {
    if limbs.is_empty() {
        return;
    }
    for i in 0..n as i32 {
        let h = |k: i32| hash((i + salt).wrapping_mul(389).wrapping_add(k * 53));
        let (a, ra, b, rb) = limbs[(h(0) * limbs.len() as f32) as usize % limbs.len()];
        let (t, d) = (h(1), b - a);
        let side = vec2(-d.y, d.x) / d.length().max(1e-3);
        let at = a + d * t + side * (h(2) * 2.0 - 1.0) * 0.75 * lerp(ra, rb, t);
        let ear = w.band(h(3));
        let k = 0.35 + 0.65 * ear;
        if h(4) < 0.22 {
            pen.glint(at, r * (0.9 + 0.7 * ear), 6.0, h(5), Tint(skin.line, k));
        } else {
            pen.dot(at, r * (0.45 + 0.7 * h(6)), Tint([1.0, 0.97, 0.90], k));
        }
    }
}

/// Lines between the stars of a sign, with a light that runs along them.
pub fn sign(pen: &mut Pen, w: &World, points: &[Vec2], links: &[(usize, usize)], c: Rgb, k: f32, r: f32) {
    for (i, (a, b)) in links.iter().enumerate() {
        let (a, b) = (points[*a], points[*b]);
        let gap = (b - a).normalized() * r * 3.0;
        pen.beam(a + gap, 0.7, b - gap, 0.7, Tint(c, 0.45 * k));
        let run = (w.t * 0.35 + i as f32 * 0.27).fract();
        let at = a + (b - a) * run;
        pen.glow(at, r * 5.0, Tint(c, k * (run * PI).sin() * (0.15 + 0.8 * w.level)));
    }
    for (i, p) in points.iter().enumerate() {
        let ear = w.band(i as f32 / points.len() as f32);
        pen.glint(*p, r * (0.8 + 0.8 * ear), 7.0, 0.15, Tint(c, k * (0.6 + 0.4 * ear)));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tail {
    Brush,
    Stub,
    Hair,
}

/// Measures of a four-legged animal, for a size of 1.
#[derive(Debug, Clone, Copy)]
pub struct Build {
    pub leg: f32,
    pub long: f32,
    pub chest: f32,
    pub loin: f32,
    pub neck: f32,
    pub rise: f32,
    pub head: f32,
    pub skull: f32,
    pub bone: f32,
    pub ear: f32,
    pub tail: Tail,
    pub horns: f32,
    pub mane: bool,
}

pub const FOX: Build = Build { leg: 30.0, long: 44.0, chest: 9.0, loin: 7.5, neck: 15.0, rise: 0.75, head: 15.0, skull: 7.4, bone: 2.0, ear: 13.0, tail: Tail::Brush, horns: 0.0, mane: false };
pub const DEER: Build = Build { leg: 70.0, long: 66.0, chest: 17.0, loin: 14.0, neck: 42.0, rise: 1.02, head: 22.0, skull: 7.6, bone: 2.5, ear: 14.0, tail: Tail::Stub, horns: 1.0, mane: false };
pub const HORSE: Build = Build { leg: 74.0, long: 80.0, chest: 20.0, loin: 18.0, neck: 46.0, rise: 0.82, head: 33.0, skull: 10.0, bone: 3.6, ear: 11.0, tail: Tail::Hair, horns: 0.0, mane: true };

pub struct Runner {
    pub build: Build,
    pub skin: Skin,
    pub at: Vec2,
    pub s: f32,
    pub face: f32,
    /// Units per second over the ground.
    pub speed: f32,
    pub slope: f32,
    pub wind: f32,
    /// 0 = stands, 1 = sits.
    pub sit: f32,
    /// 0..1 while it is in the air.
    pub leap: f32,
    /// Lowers the head, for drinking and bowing.
    pub bow: f32,
    pub gaze: Option<Vec2>,
    phase: f32,
    rest: Spring,
    nod: Spring,
    turn: Spring,
    tuck: Spring,
    tail: Vec<Chain>,
    mane: Vec<Chain>,
    last: Vec2,
    push: Vec2,
    salt: i32,
}

struct Bones {
    hip: Vec2,
    mid: Vec2,
    chest: Vec2,
    neck: [Vec2; 2],
    muzzle: Vec2,
    look: Vec2,
}

impl Runner {
    pub fn new(build: Build, skin: Skin, at: Vec2, s: f32, face: f32) -> Self {
        let chain = |n: usize, link: f32| Chain::new(n, link * s, at - vec2(0.0, build.leg * s), vec2(-face * 0.8, 0.4));
        let tail = match build.tail {
            Tail::Brush => vec![chain(9, 6.2)],
            Tail::Stub => vec![chain(3, 4.5)],
            Tail::Hair => (0..6).map(|i| chain(9, 7.6 + 0.5 * i as f32)).collect(),
        };
        let mane = if build.mane { (0..9).map(|i| chain(5, 6.0 - 0.18 * i as f32)).collect() } else { Vec::new() };
        Self {
            build,
            skin,
            at,
            s,
            face,
            speed: 0.0,
            slope: 0.0,
            wind: 0.0,
            sit: 0.0,
            leap: 0.0,
            bow: 0.0,
            gaze: None,
            phase: 0.0,
            rest: Spring::default(),
            nod: Spring::default(),
            turn: Spring { x: face, v: 0.0 },
            tuck: Spring::default(),
            tail,
            mane,
            last: at,
            push: Vec2::ZERO,
            salt: (at.x * 7.0) as i32,
        }
    }

    fn out(&self, p: Vec2) -> Vec2 {
        self.at + vec2(self.turn.x * p.x, -p.y) * self.s
    }

    /// How fast it is for its size: 0 stands, 1 gallops.
    fn pace(&self) -> f32 {
        (self.speed.abs() / (self.s * self.build.leg * 7.0)).min(1.4)
    }

    fn beat(&self) -> f32 {
        let v = self.speed.abs() / self.s.max(0.01);
        let duty = self.duty();
        // Steps get quicker with speed, but a leg can only reach so far.
        (1.0 + 1.5 * self.pace()).max(v * duty / (1.7 * self.build.leg))
    }

    fn duty(&self) -> f32 {
        lerp(0.64, 0.30, smoothstep(0.25, 0.95, self.pace()))
    }

    fn bones(&self) -> Bones {
        let b = &self.build;
        let run = smoothstep(0.45, 1.0, self.pace());
        let cyc = self.phase * TAU;
        let sit = self.rest.x;
        let bob = b.leg * (0.02 * (cyc * 2.0).cos() * smoothstep(0.02, 0.2, self.pace()) * (1.0 - run) + 0.07 * run * (cyc + 0.8).sin());
        let pitch = 0.13 * run * (cyc - 0.6).sin() + self.slope;
        // The back bends and stretches at a gallop.
        let stretch = 1.0 + 0.07 * run * (cyc + 1.9).sin();
        let half = b.long * 0.5 * stretch;
        let up = b.leg * 0.97 + bob;
        let mut hip = vec2(-half, up - pitch * half);
        let mut chest = vec2(half, up * 0.97 + pitch * half);
        hip.y = lerp(hip.y, b.leg * 0.30, sit);
        hip.x = lerp(hip.x, -half * 0.55, sit);
        chest.y = lerp(chest.y, b.leg * 1.02, sit);
        chest.x = lerp(chest.x, half * 0.45, sit);
        let mid = (hip + chest) * 0.5 + vec2(0.0, b.chest * (0.10 - 0.10 * run * (cyc + 1.9).sin()));
        let rise = b.rise + self.nod.x - 0.38 * run + 0.10 * (cyc - 0.9).sin() * run + 0.25 * sit;
        let root = chest + vec2(b.chest * 0.25, b.chest * 0.35);
        let dir = vec2(rise.cos(), rise.sin());
        let top = root + dir * b.neck;
        let look = (rise * 0.40 - 0.52 - 0.35 * self.bow + 0.12 * run).clamp(-1.5, 0.5);
        let look = vec2(look.cos(), look.sin());
        Bones { hip, mid, chest, neck: [root, top], muzzle: top + look * b.head, look }
    }

    /// Joints of one leg: 0 and 1 hind, 2 and 3 front.
    fn leg(&self, i: usize, bones: &Bones) -> [Vec2; 4] {
        let b = &self.build;
        let run = smoothstep(0.35, 0.95, self.pace());
        let walk = [0.0, 0.5, 0.25, 0.75][i];
        let gallop = [0.0, 0.12, 0.46, 0.60][i];
        let t = (self.phase + lerp(walk, gallop, run)).rem_euclid(1.0);
        let duty = self.duty();
        let v = self.speed.abs() / self.s.max(0.01);
        let reach = (v * duty / self.beat() * 0.5).min(b.leg);
        let hind = i < 2;
        let root = if hind { bones.hip - vec2(b.loin * 0.1, b.loin * 0.25) } else { bones.chest - vec2(b.chest * 0.1, b.chest * 0.30) };
        let home = if hind { -b.long * 0.5 - 2.0 } else { b.long * 0.5 };
        let away = if i.is_multiple_of(2) { 2.5 } else { -2.5 };
        let (mut foot, lift) = if t < duty {
            (vec2(lerp(reach, -reach, t / duty), 0.0), 0.0)
        } else {
            let k = (t - duty) / (1.0 - duty);
            let up = (k * PI).sin();
            (vec2(lerp(-reach, reach, smoothstep(0.0, 1.0, k)), up * b.leg * lerp(0.10, 0.34, run) * smoothstep(0.0, 0.1, self.pace())), up)
        };
        foot.x += home + away;
        foot.y += self.slope * foot.x;
        // In the air: front legs folded, hind legs stretched out, then the other way round.
        let air = self.tuck.x;
        if air > 0.01 {
            let k = self.leap;
            let fly = if hind { vec2(home - b.leg * lerp(0.75, -0.15, k), b.leg * lerp(0.25, 0.42, k)) } else { vec2(home + b.leg * lerp(0.35, 0.80, k), b.leg * lerp(0.60, 0.22, k)) };
            foot += (fly - foot) * air;
        }
        let sit = self.rest.x;
        if sit > 0.01 {
            let rest = if hind { vec2(-b.long * 0.12 + away, 0.0) } else { vec2(b.long * 0.30 + away, 0.0) };
            foot += (rest - foot) * sit;
        }
        let cannon = b.leg * 0.30;
        let fold = lift * lerp(0.35, 0.9, run) + air * 0.6;
        let tilt = if hind { 0.30 + 0.5 * fold } else { -0.06 + 1.1 * fold };
        let ankle = foot + vec2(-tilt.sin(), tilt.cos()) * cannon;
        let rest = b.leg * 0.97 - cannon;
        let (l1, l2) = (rest * 0.55, rest * 0.56);
        let knee = joint(root, ankle, l1, l2, if hind { 1.0 } else { -1.0 });
        [root, knee, ankle, foot]
    }

    pub fn head(&self) -> Vec2 {
        self.out(self.bones().neck[1])
    }

    /// Where a rider sits, and how the back is tilted.
    pub fn saddle(&self) -> (Vec2, f32) {
        let b = self.bones();
        (self.out(b.mid + vec2(3.0, self.build.chest * 0.75)), (b.chest.y - b.hip.y) / (b.chest.x - b.hip.x))
    }

    /// Tips of the antlers, for lights.
    pub fn tines(&self) -> Vec<Vec2> {
        self.antlers().into_iter().map(|l| l[1]).collect()
    }

    fn antlers(&self) -> Vec<[Vec2; 2]> {
        let size = self.build.horns;
        let mut out = Vec::new();
        if size <= 0.01 {
            return out;
        }
        let b = self.bones();
        let back = vec2(-b.look.y, b.look.x);
        for (side, k) in [(0.0, 1.0), (1.0, 0.86)] {
            let root = b.neck[1] + back * 6.0 - b.look * (1.0 + 4.0 * side);
            let mut p = root;
            let mut a = 1.78 + 0.62 * side;
            for i in 0..5 {
                let q = p + vec2(a.cos(), a.sin()) * (20.0 - 1.4 * i as f32) * size * k;
                out.push([p, q]);
                if i < 4 {
                    let len = (20.0 - 2.4 * i as f32) * size * k;
                    let t = a - 1.05 + 0.1 * i as f32;
                    out.push([q, q + vec2(t.cos(), t.sin()) * len]);
                }
                p = q;
                a -= 0.24;
            }
        }
        out.iter().map(|l| l.map(|p| self.out(p))).collect()
    }

    pub fn step(&mut self, w: &World, dt: f32) {
        self.phase = (self.phase + self.beat() * dt * smoothstep(0.0, 0.03, self.pace())).rem_euclid(1.0);
        self.rest.step(self.sit, 1.0, 0.85, dt);
        self.turn.step(self.face, 1.8, 0.9, dt);
        self.tuck.step(if self.leap > 0.0 && self.leap < 1.0 { 1.0 } else { 0.0 }, 2.2, 0.9, dt);
        let head = self.head();
        let nod = self.gaze.map_or(0.05 * noise1(w.t * 0.5 + self.salt as f32), |g| {
            let d = g - head;
            ((-d.y).atan2(d.x * self.face.signum()).clamp(-1.0, 1.0)) * 0.45
        });
        self.nod.step(nod - 1.35 * self.bow, 0.9, 0.9, dt);
        let moved = (self.at - self.last) / dt.max(1e-3);
        self.last = self.at;
        self.push += (moved - self.push) * (1.0 - (-dt / 0.12).exp());
        let air = self.wind - self.push.x.clamp(-1200.0, 1200.0) - self.speed;
        let b = self.bones();
        let (k, face) = (self.s, self.turn.x);
        let stub = self.build.tail == Tail::Stub;
        let root = self.out(b.hip + vec2(-self.build.loin * 0.85, self.build.loin * 0.45));
        let n = self.tail.len();
        for (i, c) in self.tail.iter_mut().enumerate() {
            let wag = noise1(w.t * 1.6 + i as f32 * 0.2) * 0.5;
            let pull = Pull {
                gravity: if stub { 40.0 } else { 210.0 } * k,
                wind: vec2(air * 1.5, -0.25 * air.abs() - 20.0 * k),
                flutter: 0.6,
                drag: 2.6,
                rest: vec2(-face * 0.9, if self.build.tail == Tail::Brush { 0.1 + 0.5 * wag } else { 0.35 + 0.1 * i as f32 }).normalized(),
                stiff: if self.build.tail == Tail::Brush { 34.0 } else { 16.0 },
            };
            c.step(dt, root + vec2(0.0, (i as f32 - n as f32 * 0.5) * 1.3 * k), &pull, w.t + i as f32 * 0.4);
        }
        let (from, to) = (self.out(b.neck[0] + vec2(-9.0, 9.0)), self.out(b.neck[1] + vec2(-3.0, 8.0)));
        let n = self.mane.len();
        for (i, c) in self.mane.iter_mut().enumerate() {
            let t = (i as f32 + 0.5) / n as f32;
            let pull = Pull { gravity: 150.0 * k, wind: vec2(air * 1.9, -0.3 * air.abs()), flutter: 0.9, drag: 2.4, rest: vec2(-face * 0.8, -0.3), stiff: 26.0 };
            c.step(dt, from + (to - from) * t, &pull, w.t * 1.1 + i as f32 * 0.23);
        }
    }

    pub fn draw(&self, pen: &mut Pen, w: &World) {
        let (b, k, skin) = (&self.build, self.s, &self.skin);
        let bones = self.bones();
        let q = |p: Vec2| self.out(p);
        let far = mix_rgb(skin.fill, skin.pale, 0.22);
        let legs: Vec<[Vec2; 4]> = (0..4).map(|i| self.leg(i, &bones)).collect();
        let limb = |i: usize| -> Vec<Limb> {
            let l = legs[i].map(q);
            let hind = i < 2;
            let top = if hind { b.loin * 0.72 } else { b.chest * 0.50 };
            let r = [top, b.bone * 1.65, b.bone * 1.05, b.bone * 1.0].map(|v| v * k);
            let toe = l[3] + vec2(self.turn.x * b.bone * 1.5, -b.bone * 0.5) * k;
            vec![(l[0], r[0], l[1], r[1]), (l[1], r[1], l[2], r[2]), (l[2], r[2], l[3] - vec2(0.0, b.bone * k), r[3]), (l[3] - vec2(0.0, b.bone * k), r[3], toe, r[3] * 0.8)]
        };
        for i in [1, 3] {
            flesh(pen, skin, far, &limb(i));
        }
        self.tail(pen, w);
        let trunk = [
            (q(bones.hip), b.loin * k, q(bones.mid), (b.loin + b.chest) * 0.47 * k),
            (q(bones.mid), (b.loin + b.chest) * 0.47 * k, q(bones.chest), b.chest * k),
        ];
        let thick = if b.mane { 0.62 } else { 0.58 };
        let neck = [(q(bones.neck[0] - vec2(b.chest * 0.2, b.chest * 0.2)), b.chest * thick * k, q(bones.neck[1]), b.skull * 0.86 * k)];
        let snout = if b.tail == Tail::Brush { 0.26 } else { 0.50 };
        let head = [(q(bones.neck[1]), b.skull * k, q(bones.neck[1] + bones.look * b.head * 0.45), b.skull * 0.74 * k), (q(bones.neck[1] + bones.look * b.head * 0.45), b.skull * 0.74 * k, q(bones.muzzle), b.skull * snout * k)];
        let mut all: Vec<Limb> = trunk.into_iter().chain(neck).chain(head).collect();
        // Ears belong to the head: the far one first.
        let back = vec2(-bones.look.y, bones.look.x);
        for (dx, c) in [(2.5, far), (-1.5, skin.fill)] {
            let root = bones.neck[1] + back * b.skull * 0.6 + bones.look * (dx - b.skull * 0.35);
            let flick = 0.25 * noise1(w.t * 1.1 + dx * 9.0 + self.salt as f32).max(0.0) + 0.4 * smoothstep(0.4, 1.0, self.pace());
            let tip = root + (back - bones.look * (0.35 + flick)).normalized() * b.ear;
            flesh(pen, skin, c, &[(q(root), b.ear * 0.30 * k, q(tip), 0.5 * k)]);
        }
        let near: Vec<Limb> = limb(0).into_iter().chain(limb(2)).collect();
        all.extend_from_slice(&near[..1]);
        all.extend_from_slice(&near[4..5]);
        flesh(pen, skin, skin.fill, &all);
        flesh(pen, skin, skin.fill, &near[1..4]);
        flesh(pen, skin, skin.fill, &near[5..]);
        // The upper legs melt into the body again.
        for l in [&near[0], &near[4]] {
            pen.line(l.0, l.1, l.2, l.3, skin.fill);
        }
        // Pale throat and belly.
        pen.stroke(&bend(&[q(bones.muzzle - vec2(0.0, b.skull * 0.1)), q(bones.neck[1] - back * b.skull * 0.5), q(bones.neck[0] + vec2(b.chest * 0.45, -b.chest * 0.3))], false, 5), Tint(skin.pale, 0.75), |t| (1.0 + 3.4 * t) * k * b.skull * 0.12);
        // Engraved shading along the back.
        for i in 0..9 {
            let t = 0.08 + 0.10 * i as f32;
            let at = bones.hip + (bones.chest - bones.hip) * t;
            let r = lerp(b.loin, b.chest, t);
            pen.stroke(&bend(&[q(at + vec2(-r * 0.15, r * 0.80)), q(at + vec2(r * 0.12, r * 0.25)), q(at + vec2(-r * 0.05, -r * 0.35))], false, 3), Tint(skin.pale, 0.55), |t| 0.9 * k * (1.0 - t));
        }
        specks(pen, w, skin, &all, 16, self.salt, 1.5 * k.max(0.5));
        for l in self.antlers() {
            pen.line(l[0], 1.5 * k + skin.lw * 0.6, l[1], 0.8 * k + skin.lw * 0.6, skin.line);
            pen.line(l[0], 1.2 * k, l[1], 0.5 * k, skin.fill);
        }
        self.hair(pen);
        let eye = q(bones.neck[1] + bones.look * b.skull * 0.55 + back * b.skull * 0.22);
        let shut = noise1(w.t * 0.9 + self.salt as f32 * 0.7) > 0.86;
        pen.dot(eye, if shut { 0.5 } else { 1.5 } * k.max(0.45), [1.0, 0.95, 0.75]);
        pen.dot(q(bones.muzzle + bones.look * b.skull * 0.3), 1.6 * k, skin.line);
    }

    fn tail(&self, pen: &mut Pen, w: &World) {
        let (k, skin) = (self.s, &self.skin);
        match self.build.tail {
            Tail::Brush => {
                let p = &self.tail[0].p;
                let n = p.len() - 1;
                let r = |i: usize| (1.6 + 8.2 * (i as f32 / n as f32 * PI * 0.93).sin().powf(1.3)) * k;
                let limbs: Vec<Limb> = (0..n).map(|i| (p[i], r(i), p[i + 1], r(i + 1))).collect();
                flesh(pen, skin, skin.fill, &limbs);
                for l in &limbs[n - 2..] {
                    pen.line(l.0, l.1 * 0.94, l.2, l.3 * 0.94, skin.pale);
                }
                specks(pen, w, skin, &limbs, 7, self.salt + 90, 1.3 * k);
            }
            Tail::Stub => {
                let p = &self.tail[0].p;
                flesh(pen, skin, skin.pale, &[(p[0], 3.6 * k, p[2], 1.4 * k)]);
            }
            Tail::Hair => {
                for (i, c) in self.tail.iter().enumerate() {
                    pen.stroke(&c.p, skin.line, |t| (3.4 * (1.0 - t).powf(0.7) + 0.2) * k + skin.lw * 0.5);
                    pen.stroke(&c.p, if i % 2 == 0 { skin.fill } else { mix_rgb(skin.fill, skin.pale, 0.55) }, |t| 3.4 * (1.0 - t).powf(0.7) * k);
                }
            }
        }
    }

    fn hair(&self, pen: &mut Pen) {
        let (k, skin) = (self.s, &self.skin);
        for (i, c) in self.mane.iter().enumerate() {
            pen.stroke(&c.p, skin.line, |t| (3.8 * (1.0 - t).powf(0.7) + 0.2) * k + skin.lw * 0.5);
            pen.stroke(&c.p, if i % 2 == 0 { mix_rgb(skin.fill, skin.pale, 0.35) } else { skin.pale }, |t| 3.8 * (1.0 - t).powf(0.7) * k);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fish {
    Whale,
    Koi,
    Dragon,
}

/// Everything that moves like a wave: a head that knows where to go, and a body that follows.
pub struct Swimmer {
    pub kind: Fish,
    pub skin: Skin,
    /// Head first.
    pub p: Vec<Vec2>,
    pub s: f32,
    /// Direction and speed of the head.
    pub angle: f32,
    pub speed: f32,
    /// Opens its mouth.
    pub gape: f32,
    /// Colour of the patches of a koi.
    pub patch: Rgb,
    phase: f32,
    fins: Vec<Chain>,
    salt: i32,
}

impl Swimmer {
    pub fn new(kind: Fish, skin: Skin, at: Vec2, s: f32, angle: f32) -> Self {
        let (n, link) = kind.spine();
        let dir = Vec2::angled(angle);
        let p: Vec<Vec2> = (0..n).map(|i| at - dir * link * s * i as f32).collect();
        let fins = match kind {
            Fish::Koi => (0..5).map(|_| Chain::new(7, 7.0 * s, p[n - 1], -dir)).collect(),
            Fish::Dragon => (0..12).map(|i| Chain::new(if i < 2 { 12 } else { 6 }, 7.0 * s, at, -dir)).collect(),
            Fish::Whale => Vec::new(),
        };
        Self { kind, skin, p, s, angle, speed: 0.0, gape: 0.0, patch: [0.95, 0.32, 0.14], phase: 0.0, fins, salt: (at.y * 3.0) as i32 }
    }

    pub fn head(&self) -> Vec2 {
        self.p[0]
    }

    /// Turns towards a place, at most this fast, and swims on.
    pub fn steer(&mut self, to: Vec2, rate: f32, dt: f32) {
        let want = (to - self.p[0]).angle();
        let turn = (want - self.angle + PI).rem_euclid(TAU) - PI;
        self.angle += turn.clamp(-rate * dt, rate * dt);
    }

    pub fn step(&mut self, w: &World, dt: f32) {
        let link = self.kind.spine().1 * self.s;
        self.phase += dt * match self.kind {
            Fish::Whale => 1.1 + 0.9 * w.level,
            Fish::Koi => 4.5 + self.speed / (14.0 * self.s),
            Fish::Dragon => 2.4 + 2.0 * w.level,
        };
        let sway = match self.kind {
            Fish::Whale => 0.10,
            Fish::Koi => 0.42,
            Fish::Dragon => 0.55,
        };
        let a = self.angle + sway * self.phase.sin();
        self.p[0] += Vec2::angled(a) * self.speed * dt;
        for i in 1..self.p.len() {
            let d = self.p[i] - self.p[i - 1];
            let mut dir = d.normalized();
            if i > 1 {
                // The back only bends so far.
                let before = (self.p[i - 1] - self.p[i - 2]).normalized();
                let stiff = if self.kind == Fish::Whale { 0.45 } else { 0.10 };
                dir = (dir + before * stiff).normalized();
            }
            self.p[i] = self.p[i - 1] + dir * link;
        }
        let n = self.p.len();
        let along = Vec2::angled(self.angle);
        let k = self.s;
        match self.kind {
            Fish::Koi => {
                let back = (self.p[n - 1] - self.p[n - 2]).normalized();
                let side = vec2(-back.y, back.x);
                for (i, f) in self.fins.iter_mut().enumerate() {
                    let spread = i as f32 * 0.5 - 1.0;
                    let pull = Pull { gravity: 0.0, wind: back * (90.0 * k + self.speed) + side * spread * 80.0 * k, flutter: 0.6, drag: 3.2, rest: (back + side * spread * 0.8).normalized(), stiff: 30.0 };
                    f.step(dt, self.p[n - 1], &pull, w.t + i as f32);
                }
            }
            Fish::Dragon => {
                let side = vec2(-along.y, along.x) * if along.x < 0.0 { -1.0 } else { 1.0 };
                for (i, f) in self.fins.iter_mut().enumerate() {
                    let whisker = i < 2;
                    let (root, rest) = if whisker {
                        (self.p[0] + along * 20.0 * k + side * 4.0 * k, side * (0.8 - 1.4 * i as f32) - along * 0.5)
                    } else {
                        let t = (i - 2) as f32 / 9.0;
                        (self.p[1 + (t * 2.0) as usize] - side * (10.0 - 14.0 * t) * k - along * (8.0 * t) * k, -along - side * (0.9 - 1.1 * t))
                    };
                    let pull = Pull { gravity: 20.0 * k, wind: -along * (self.speed * 1.6 + 60.0 * k), flutter: 1.0, drag: 2.6, rest: rest.normalized(), stiff: if whisker { 14.0 } else { 40.0 } };
                    f.step(dt, root, &pull, w.t * 1.2 + i as f32 * 0.6);
                }
            }
            Fish::Whale => {}
        }
    }

    /// Half width of the body at a part of its length.
    fn round(&self, t: f32) -> f32 {
        self.s * match self.kind {
            // Blunt in front, long and thin behind.
            Fish::Whale => 46.0 * (smoothstep(-0.10, 0.20, t) * 0.55 + 0.45 * (t * PI).sin().max(0.0)) * (1.0 - smoothstep(0.35, 1.0, t)).powf(0.85) + 4.0,
            Fish::Koi => 13.0 * (0.62 + 0.38 * (t * 4.2).sin()) * (1.0 - t * t * 0.86) + 0.6,
            Fish::Dragon => 15.0 * (0.70 + 0.30 * smoothstep(0.0, 0.22, t)) * (1.0 - smoothstep(0.45, 1.0, t) * 0.93),
        }
    }

    fn side(&self, i: usize) -> Vec2 {
        let n = self.p.len();
        let d = (self.p[i.saturating_sub(1)] - self.p[(i + 1).min(n - 1)]).normalized();
        vec2(-d.y, d.x)
    }

    /// Up, seen from the animal, so that it never swims on its back.
    fn upright(&self) -> f32 {
        if self.angle.cos() < 0.0 { 1.0 } else { -1.0 }
    }

    pub fn draw(&self, pen: &mut Pen, w: &World) {
        let n = self.p.len();
        let k = self.s;
        let skin = &self.skin;
        let limbs: Vec<Limb> = (0..n - 1).map(|i| (self.p[i], self.round(i as f32 / (n - 1) as f32), self.p[i + 1], self.round((i + 1) as f32 / (n - 1) as f32))).collect();
        let up = self.upright();
        let along = (self.p[0] - self.p[1]).normalized();
        match self.kind {
            Fish::Koi => {
                // Flowing tail, fins at the side, body with patches.
                for (i, f) in self.fins.iter().enumerate() {
                    pen.stroke(&f.p, Tint(skin.line, 0.9), |t| (3.6 * (0.5 + t) * (1.3 - t) + 0.8) * k);
                    pen.stroke(&f.p, if i % 2 == 0 { skin.pale } else { self.patch }, |t| 3.4 * (0.5 + t) * (1.25 - t) * k);
                }
                for s in [-1.0f32, 1.0] {
                    let i = 3;
                    let out = self.side(i) * s;
                    let root = self.p[i] + out * self.round(0.2) * 0.8;
                    let flap = 0.5 + 0.35 * (self.phase * 0.7).sin();
                    for j in 0..4 {
                        let d = (out * (1.0 - 0.18 * j as f32) - along * (flap + 0.28 * j as f32)).normalized();
                        pen.leaf(root, root + d * (19.0 - 2.0 * j as f32) * k, 3.4 * k, skin.pale, skin.fill, 0.6 * k);
                    }
                }
                flesh(pen, skin, mix_rgb(skin.pale, [1.0, 0.98, 0.94], 0.75), &limbs);
                for i in 0..n - 2 {
                    let h = hash(self.salt * 31 + i as i32 / 2);
                    if h < 0.52 {
                        let off = self.side(i) * (hash(self.salt + i as i32 * 7) - 0.5) * self.round(i as f32 / n as f32) * 0.7;
                        let r = self.round(i as f32 / n as f32) * 0.62;
                        pen.line(self.p[i] + off, r, self.p[i + 1] + off, r * 0.9, self.patch);
                    }
                }
                // Scales: small bows across the back.
                for i in 2..n - 2 {
                    let (r, s) = (self.round(i as f32 / n as f32) * 0.7, self.side(i));
                    let d = (self.p[i - 1] - self.p[i + 1]).normalized();
                    pen.stroke(&[self.p[i] + s * r, self.p[i] - d * 3.0 * k, self.p[i] - s * r], Tint(skin.fill, 0.35), |_| 0.45 * k);
                }
                let s = self.side(0);
                for e in [-1.0f32, 1.0] {
                    pen.dot(self.p[0] + s * e * 5.5 * k + along * 3.0 * k, 1.3 * k, skin.fill);
                }
            }
            Fish::Whale => {
                let tail = self.p[n - 1];
                let back = (self.p[n - 1] - self.p[n - 3]).normalized();
                let beat = 0.35 * (self.phase - 2.2).sin();
                for s in [-1.0f32, 1.0] {
                    let out = (vec2(-back.y, back.x) * s + back * (0.55 + beat * s)).normalized();
                    let tip = tail + out * 62.0 * k;
                    let fluke = bend(&[tail - back * 8.0 * k, tail + out * 30.0 * k - back * 6.0 * k, tip, tail + out * 34.0 * k + back * 13.0 * k, tail + back * 9.0 * k], true, 4);
                    pen.cut(&fluke, skin.fill, skin.line, skin.lw);
                }
                self.fin(pen, n / 3 + 1, -up, 0.5, mix_rgb(skin.fill, skin.pale, 0.25));
                flesh(pen, skin, skin.fill, &limbs);
                // Pale throat with its grooves.
                for j in 0..7 {
                    let t = 0.20 + 0.11 * j as f32;
                    let way: Vec<Vec2> = (0..9).map(|i| self.p[i] - self.side(i) * up * self.round(i as f32 / (n - 1) as f32) * (t + 0.02 * i as f32).min(0.96)).collect();
                    pen.stroke(&way, Tint(skin.pale, 0.85), |q| (2.2 - 1.6 * q) * k);
                }
                // Lines of the engraver around the back.
                for i in 2..n - 1 {
                    let (r, s) = (self.round(i as f32 / (n - 1) as f32), self.side(i) * up);
                    let d = (self.p[i - 1] - self.p[(i + 1).min(n - 1)]).normalized();
                    let ear = w.band(i as f32 / n as f32);
                    pen.stroke(&bend(&[self.p[i] + s * r * 0.95, self.p[i] + s * r * 0.55 + d * 5.0 * k, self.p[i] + s * r * 0.05 + d * 6.0 * k], false, 4), Tint(mix_rgb(skin.pale, skin.line, ear), 0.35 + 0.6 * ear), |q| 1.3 * k * (1.0 - q));
                }
                specks(pen, w, skin, &limbs, 34, self.salt, 2.2 * k);
                let bend_at = |i: usize, f: f32| self.p[i] - self.side(i) * up * self.round(i as f32 / (n - 1) as f32) * f;
                pen.stroke(&bend(&[self.p[0] + along * self.round(0.0) * 0.96, bend_at(1, 0.10), bend_at(3, 0.16)], false, 6), skin.line, |q| 1.6 * k * (1.0 - 0.5 * q));
                let eye = bend_at(3, 0.02);
                pen.dot(eye, 3.4 * k, skin.line);
                pen.dot(eye, 2.0 * k, skin.fill);
                self.fin(pen, n / 3, -up, 0.62, skin.fill);
                let hump = n * 2 / 3;
                let top = self.p[hump] + self.side(hump) * up * self.round(hump as f32 / (n - 1) as f32) * 0.9;
                let d = (self.p[hump - 1] - self.p[hump + 1]).normalized();
                pen.cut(&bend(&[top + d * 13.0 * k, top + self.side(hump) * up * 11.0 * k - d * 5.0 * k, top - d * 9.0 * k], true, 4), skin.fill, skin.line, skin.lw);
            }
            Fish::Dragon => self.dragon(pen, w, &limbs, up),
        }
    }

    /// A long fin that rows; `s` is the side, `long` its size.
    fn fin(&self, pen: &mut Pen, i: usize, s: f32, long: f32, c: Rgb) {
        let n = self.p.len();
        let k = self.s * long;
        let out = -self.side(i) * -s;
        let d = (self.p[i - 1] - self.p[i + 1]).normalized();
        let root = self.p[i] + out * self.round(i as f32 / (n - 1) as f32) * 0.55;
        let row = 0.55 + 0.5 * (self.phase * 0.9 + 0.8).sin();
        let tip = root + (out * (0.9 - 0.3 * row) - d * (0.35 + row)).normalized() * 104.0 * k;
        let mid = (root + tip) * 0.5 + out * 9.0 * k;
        let shape = bend(&[root + d * 13.0 * k, mid + d * 15.0 * k, tip, mid - d * 13.0 * k, root - d * 15.0 * k], true, 5);
        pen.cut(&shape, c, self.skin.line, self.skin.lw);
        for j in 0..4 {
            let t = 0.2 + 0.2 * j as f32;
            let from = root + d * (9.0 - 18.0 * t) * k;
            pen.line(from, 0.9 * self.s, from + (tip - from) * 0.8, 0.2, Tint(self.skin.pale, 0.9));
        }
    }

    fn dragon(&self, pen: &mut Pen, w: &World, limbs: &[Limb], up: f32) {
        let n = self.p.len();
        let (k, skin) = (self.s, &self.skin);
        let along = Vec2::angled(self.angle);
        let top = vec2(-along.y, along.x) * up;
        // Crest of flames along the back; each flame is one band of the music.
        for i in (1..n - 2).rev() {
            let t = i as f32 / (n - 1) as f32;
            let s = self.side(i) * up;
            let d = (self.p[i - 1] - self.p[i + 1]).normalized();
            let ear = w.band(t);
            let root = self.p[i] + s * self.round(t) * 0.8;
            let tip = root + (s * 0.8 - d * 0.9).normalized() * (9.0 + 20.0 * ear) * k * (1.1 - 0.7 * t);
            pen.leaf(root + d * 3.0 * k, tip, 3.6 * k * (1.1 - 0.6 * t), mix_rgb(skin.pale, skin.line, ear * 0.7), skin.pale, 0.7 * k);
        }
        // Legs row through the air.
        for (i, ph) in [(n / 4, 0.0f32), (n / 4 + 1, 1.7), (n * 3 / 5, 3.0), (n * 3 / 5 + 1, 4.6)] {
            let out = -self.side(i) * up;
            let d = (self.p[i - 1] - self.p[i + 1]).normalized();
            let swing = (self.phase * 0.8 + ph).sin();
            let root = self.p[i] + out * self.round(i as f32 / n as f32) * 0.5;
            let foot = root + (out * 0.9 + d * 0.8 * swing).normalized() * 34.0 * k;
            let knee = joint(root, foot, 21.0 * k, 21.0 * k, up);
            flesh(pen, skin, skin.fill, &[(root, 6.5 * k, knee, 4.0 * k), (knee, 4.0 * k, foot, 2.6 * k)]);
            for c in -1..=1 {
                let claw = (foot - knee).normalized();
                let q = vec2(-claw.y, claw.x) * c as f32 * 0.7;
                pen.line(foot, 1.7 * k, foot + (claw + q).normalized() * 10.0 * k, 0.4, skin.line);
            }
        }
        flesh(pen, skin, skin.fill, limbs);
        // Belly plates and scales.
        for i in 1..n - 2 {
            let t = i as f32 / (n - 1) as f32;
            let (r, s) = (self.round(t), self.side(i) * up);
            let d = (self.p[i - 1] - self.p[i + 1]).normalized();
            for h in [0.0, 0.5] {
                let at = self.p[i] + (self.p[i + 1] - self.p[i]) * h;
                pen.stroke(&[at - s * r * 0.20 + d * 2.0 * k, at - s * r * 0.60, at - s * r * 0.95 + d * 1.0 * k], Tint(skin.pale, 0.95), |_| 1.3 * k);
                pen.stroke(&[at + s * r * 0.80, at + s * r * 0.45 - d * 3.4 * k, at + s * r * 0.10], Tint(skin.line, 0.42 + 0.5 * w.band(t)), |_| 0.6 * k);
            }
        }
        specks(pen, w, skin, &limbs[..n - 5], 26, self.salt, 1.5 * k);
        // Mane, then the head over it.
        for (i, f) in self.fins.iter().enumerate().skip(2) {
            pen.stroke(&f.p, skin.line, |t| (3.6 * (1.0 - t) + 0.3) * k + skin.lw * 0.5);
            pen.stroke(&f.p, if i % 2 == 0 { skin.pale } else { mix_rgb(skin.pale, skin.line, 0.35) }, |t| 3.6 * (1.0 - t) * k);
        }
        let at = |x: f32, y: f32| self.p[0] + along * x * k + top * y * k;
        for s in [0.0f32, 1.0] {
            // Horns.
            let way = bend(&[at(-4.0 - 4.0 * s, 9.0), at(-20.0, 20.0 + 4.0 * s), at(-40.0, 22.0 + 7.0 * s), at(-54.0, 33.0 + 6.0 * s)], false, 5);
            pen.stroke(&way, skin.fill, |t| (3.4 - 2.6 * t) * k + skin.lw * 0.7);
            pen.stroke(&way, skin.line, |t| (3.0 - 2.4 * t) * k);
        }
        let open = 0.10 + 0.55 * self.gape;
        let jaw = |x: f32, y: f32| { let (s, c) = open.sin_cos(); at(4.0 + x * c + y * s, -5.0 - x * s + y * c) };
        pen.cut(&bend(&[jaw(-6.0, 3.0), jaw(16.0, 1.0), jaw(33.0, 2.5), jaw(30.0, -3.5), jaw(12.0, -6.0), jaw(-6.0, -4.0)], true, 4), mix_rgb(skin.fill, skin.pale, 0.35), skin.line, skin.lw);
        if self.gape > 0.05 {
            for i in 0..4 {
                pen.line(jaw(12.0 + 6.0 * i as f32, 2.0), 1.1 * k, jaw(13.0 + 6.0 * i as f32, 7.0), 0.3, skin.line);
            }
        }
        let skull = bend(&[at(-14.0, -7.0), at(-15.0, 8.0), at(-2.0, 14.0), at(10.0, 12.0), at(22.0, 6.0), at(35.0, 8.5), at(41.0, 3.0), at(37.0, -3.5), at(20.0, -4.0), at(2.0, -6.0)], true, 4);
        pen.cut(&skull, skin.fill, skin.line, skin.lw);
        pen.stroke(&bend(&[at(4.0, 13.0), at(14.0, 12.0), at(22.0, 7.5)], false, 4), skin.line, |t| (2.4 - 1.4 * t) * k);
        pen.glow(at(12.0, 6.0), 14.0 * k, Tint(skin.line, 0.5 + 0.4 * w.audio.pulse));
        pen.dot(at(12.0, 6.0), 2.6 * k, [1.0, 0.97, 0.85]);
        pen.line(at(12.6, 7.8), 0.6 * k, at(12.6, 4.2), 0.6 * k, skin.fill);
        pen.dot(at(37.5, 4.0), 1.2 * k, skin.line);
        for f in &self.fins[..2] {
            pen.stroke(&f.p, skin.line, |t| (1.5 - 1.1 * t) * k);
        }
    }

    /// Where a spout comes out of a whale.
    pub fn blowhole(&self) -> Vec2 {
        self.p[2] + self.side(2) * self.upright() * self.round(0.1)
    }
}

impl Fish {
    /// Points of the spine, and their distance.
    fn spine(self) -> (usize, f32) {
        match self {
            Fish::Whale => (22, 18.0),
            Fish::Koi => (12, 6.0),
            Fish::Dragon => (44, 12.0),
        }
    }
}

/// A big bird; side view in the air, or seen from below.
pub struct Flyer {
    pub skin: Skin,
    pub at: Vec2,
    pub s: f32,
    pub v: Vec2,
    /// Seen from below, as in the court.
    pub under: bool,
    /// 0 glides, 1 beats its wings.
    pub effort: f32,
    phase: f32,
    lean: Spring,
    salt: i32,
}

impl Flyer {
    pub fn new(skin: Skin, at: Vec2, s: f32, under: bool) -> Self {
        Self { skin, at, s, v: vec2(1.0, 0.0), under, effort: 1.0, phase: 0.0, lean: Spring::default(), salt: (at.x * 3.0) as i32 }
    }

    pub fn step(&mut self, w: &World, dt: f32) {
        let old = self.v.angle();
        self.at += self.v * dt;
        // The wing beat is quick downwards and slow upwards.
        let down = (self.phase * TAU).sin() > 0.0;
        self.phase = (self.phase + dt * (0.35 + 1.15 * self.effort) * if down { 1.25 } else { 0.85 }).rem_euclid(1.0);
        let _ = (old, w);
        self.lean.step((self.v.x * 0.0016).clamp(-0.6, 0.6), 0.8, 0.8, dt);
    }

    pub fn draw(&self, pen: &mut Pen, w: &World) {
        if self.under { self.below(pen, w) } else { self.beside(pen, w) }
    }

    fn below(&self, pen: &mut Pen, w: &World) {
        let (k, skin) = (self.s, &self.skin);
        let d = self.v.normalized();
        let d = if d.length() < 0.5 { vec2(0.0, -1.0) } else { d };
        let side = vec2(-d.y, d.x);
        let q = |x: f32, y: f32| self.at + d * x * k + side * y * k;
        let flap = (self.phase * TAU).cos() * self.effort;
        // Wings get shorter for the eye when they are raised or lowered.
        let span = 1.0 - 0.30 * flap.abs() - 0.10 * flap;
        for i in 0..7 {
            let a = (i as f32 - 3.0) * 0.15;
            pen.leaf(q(-22.0, (i as f32 - 3.0) * 2.0), q(-58.0 * a.cos(), a.sin() * 62.0), 6.0 * k, mix_rgb(skin.fill, skin.pale, 0.25 + 0.12 * (i % 2) as f32), skin.fill, 0.9 * k);
        }
        for s in [-1.0f32, 1.0] {
            let wrist = q(18.0 + 5.0 * flap, s * 52.0 * span);
            let shoulder = q(8.0, s * 9.0);
            for i in (0..15).rev() {
                let t = i as f32 / 14.0;
                let (root, out) = if t < 0.5 { (shoulder + (wrist - shoulder) * (t * 2.0), 0.10 + 0.25 * t) } else { (wrist, 0.22 + (t - 0.5) * 2.1) };
                let len = lerp(40.0, 66.0, smoothstep(0.35, 0.85, t)) * (1.0 - 0.22 * smoothstep(0.85, 1.0, t));
                let dir = (side * s * out.sin() * span - d * out.cos()).normalized();
                let ear = w.band(t);
                pen.leaf(root, root + dir * len * k, 6.4 * k, mix_rgb(mix_rgb(skin.fill, skin.pale, 0.20 + 0.25 * (i % 2) as f32), skin.line, 0.5 * ear * ear), skin.fill, 0.9 * k);
            }
            flesh(pen, skin, mix_rgb(skin.fill, skin.pale, 0.30), &[(shoulder, 8.5 * k, wrist, 5.0 * k), (wrist, 5.0 * k, wrist + (side * s * 0.8 * span - d * 0.3) * 18.0 * k, 2.6 * k)]);
        }
        let body = [(q(-20.0, 0.0), 9.0 * k, q(10.0, 0.0), 13.5 * k), (q(10.0, 0.0), 13.5 * k, q(24.0, 0.0), 12.5 * k)];
        flesh(pen, skin, skin.fill, &body);
        for i in 0..5 {
            for j in -1..=1 {
                let p = q(8.0 - 6.5 * i as f32, j as f32 * 5.5 * (1.0 - 0.1 * i as f32));
                pen.stroke(&[p + side * 2.4 * k, p - d * 2.6 * k, p - side * 2.4 * k], Tint(skin.pale, 0.9), |_| 0.7 * k);
            }
        }
        specks(pen, w, skin, &body, 9, self.salt, 1.5 * k);
        // Face of an owl: two discs with bright eyes, a small beak.
        for s in [-1.0f32, 1.0] {
            let e = q(29.0, s * 5.8);
            pen.dot(e, 5.6 * k, mix_rgb(skin.pale, skin.line, 0.35));
            pen.dot(e, 3.4 * k, [1.0, 0.86, 0.45]);
            pen.dot(e, 1.9 * k, skin.fill);
        }
        pen.leaf(q(30.0, 0.0), q(37.5, 0.0), 2.0 * k, skin.line, skin.pale, 0.4);
    }

    /// A crane that flies by, neck stretched out, legs behind.
    fn beside(&self, pen: &mut Pen, w: &World) {
        let (k, skin) = (self.s, &self.skin);
        let face = if self.v.x < 0.0 { -1.0 } else { 1.0 };
        let tilt = (self.v.y / self.v.x.abs().max(40.0)).atan().clamp(-0.7, 0.7);
        let (sn, cs) = tilt.sin_cos();
        let q = |x: f32, y: f32| self.at + vec2(face * (x * cs + y * sn), x * sn - y * cs) * k;
        let up = (self.phase * TAU).cos() * (0.25 + 0.75 * self.effort);
        let lag = (self.phase * TAU - 0.9).cos() * (0.25 + 0.75 * self.effort);
        let bob = -3.0 * lag;
        let wing = |pen: &mut Pen, far: bool| {
            let c = if far { mix_rgb(skin.fill, skin.pale, 0.55) } else { skin.fill };
            let shoulder = q(8.0, 5.0 + bob);
            let wrist = q(4.0 + if far { 6.0 } else { 0.0 }, 5.0 + bob + 40.0 * up);
            for i in (0..11).rev() {
                let t = i as f32 / 10.0;
                let root = shoulder + (wrist - shoulder) * (t * 1.6).min(1.0);
                let a = lerp(-0.1, 1.25, t) * lag;
                let d = vec2(-lerp(1.0, 0.45, t), a);
                let len = lerp(26.0, 52.0, smoothstep(0.2, 0.9, t));
                let tip = root + vec2(face * d.x, -d.y).normalized() * len * k;
                let ear = w.band(t);
                pen.leaf(root, tip, 4.8 * k, mix_rgb(mix_rgb(c, skin.pale, 0.15 + 0.2 * (i % 2) as f32), skin.line, 0.5 * ear * ear), skin.fill, 0.7 * k);
            }
            flesh(pen, skin, c, &[(shoulder, 5.0 * k, wrist, 2.6 * k)]);
        };
        wing(pen, true);
        for j in 0..2 {
            pen.line(q(-20.0, bob), 1.3 * k, q(-62.0, bob - 3.0 - 3.0 * j as f32 + 2.0 * lag), 0.8 * k, skin.line);
        }
        for i in 0..4 {
            pen.leaf(q(-14.0, bob), q(-36.0, bob + 3.0 - 3.0 * i as f32), 4.0 * k, skin.pale, skin.fill, 0.7 * k);
        }
        let neck = bend(&[q(14.0, bob + 1.0), q(28.0, bob + 6.0), q(42.0, bob + 5.0), q(54.0, bob + 9.0)], false, 4);
        let mut body: Vec<Limb> = vec![(q(-16.0, bob), 5.5 * k, q(12.0, bob + 1.0), 9.0 * k)];
        body.extend(neck.windows(2).enumerate().map(|(i, p)| { let t = i as f32 / 12.0; (p[0], (6.0 - 3.6 * t) * k, p[1], (6.0 - 3.6 * (t + 0.08)) * k) }));
        body.push((neck[neck.len() - 1], 3.6 * k, q(57.0, bob + 9.0), 3.0 * k));
        flesh(pen, skin, skin.fill, &body);
        pen.line(q(58.0, bob + 9.0), 1.6 * k, q(76.0, bob + 6.0), 0.4, skin.line);
        pen.dot(q(56.0, bob + 10.0), 1.0 * k, skin.line);
        pen.line(q(53.0, bob + 11.5), 1.6 * k, q(58.0, bob + 11.0), 1.2 * k, [0.92, 0.25, 0.18]);
        specks(pen, w, skin, &body[..2], 8, self.salt, 1.3 * k);
        wing(pen, false);
    }
}
