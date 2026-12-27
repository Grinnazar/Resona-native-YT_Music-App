//! A raven as big as a ship, and the land above the fog that it flies over.

use super::shapes::{self, bar, ring, Ring, Wrap};
use super::skins::Look;
use super::solid::{v3, Mesh, Painter, Place, Turn, V3};
use super::yard::Kit;
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{ease, hash, noise1, smoothstep, Rng, Spring};

const TAU: f32 = std::f32::consts::TAU;

/// Bodies of ravens: all of them share one model.
pub struct Plumage {
    body: Mesh,
    jaw: Mesh,
    claw: Mesh,
    /// One that sits, and its head.
    sits: Mesh,
    face: Mesh,
}

/// Rings around the way from beak to tail: depth, height, half width and half height.
pub fn trunk(m: &mut Mesh, rings: &[[f32; 4]], sides: usize, wrap: Wrap) {
    let turn = Turn::look(V3::UP, v3(0.0, 0.0, 1.0));
    let r: Vec<Ring> = rings.iter().map(|[z, y, rx, ry]| Ring { at: v3(0.0, *y, *z), turn, rx: *rx, rz: *ry }).collect();
    m.tube(&r, sides, wrap, 0.0);
}

const JAW: V3 = v3(0.0, 0.385, 1.93);

impl Plumage {
    pub fn new() -> Self {
        let mut body = Mesh::default();
        let plume = |around: f32, from: f32, to: f32| Wrap::new(Look::Plume, around, from, to);
        trunk(
            &mut body,
            &[[1.34, 0.36, 0.19, 0.21], [1.05, 0.22, 0.30, 0.32], [0.62, 0.06, 0.43, 0.44], [0.10, 0.0, 0.49, 0.46], [-0.50, 0.01, 0.43, 0.38], [-1.05, 0.05, 0.28, 0.23], [-1.60, 0.09, 0.10, 0.07]],
            10,
            plume(128.0, 0.0, 120.0),
        );
        trunk(&mut body, &[[2.02, 0.45, 0.10, 0.10], [1.93, 0.47, 0.165, 0.165], [1.74, 0.49, 0.228, 0.222], [1.52, 0.45, 0.232, 0.232], [1.26, 0.33, 0.205, 0.225]], 9, plume(64.0, 0.0, 44.0));
        // The beak ends in a hook.
        trunk(&mut body, &[[2.60, 0.27, 0.006, 0.010], [2.55, 0.35, 0.026, 0.040], [2.34, 0.44, 0.060, 0.062], [1.94, 0.47, 0.115, 0.095]], 7, Wrap::new(Look::Horn, 32.0, 0.0, 31.0));
        for s in [-1.0f32, 1.0] {
            // Eyes in a dark ring.
            let c = v3(0.214 * s, 0.535, 1.745);
            let (r, n) = (0.060, v3(0.20 * s, 0.0, 0.12));
            let side = v3(-n.z, 0.0, n.x).unit() * s;
            let up = V3::UP;
            for (r, off, look) in [(r * 1.55, 0.004, Look::Horn), (r, 0.012, Look::Glow)] {
                let c = c + n.unit() * off;
                let p = [c + up * r - side * r * 0.4, c + up * r * 0.4 + side * r, c - up * r + side * r * 0.4, c - up * r * 0.4 - side * r];
                body.sheet(p, [[1.0, 1.0], [6.0, 1.0], [6.0, 6.0], [1.0, 6.0]], look);
            }
        }
        let mut jaw = Mesh::default();
        trunk(&mut jaw, &[[0.50, 0.015, 0.012, 0.010], [0.36, 0.0, 0.050, 0.030], [0.0, -0.01, 0.090, 0.050]], 6, Wrap::new(Look::Horn, 32.0, 0.0, 31.0));
        let mut claw = Mesh::default();
        bar(&mut claw, &[v3(0.0, 0.0, 0.0), v3(0.0, -0.20, 0.10)], 0.055, Look::Horn);
        for k in [-1.0f32, 0.0, 1.0] {
            bar(&mut claw, &[v3(0.0, -0.20, 0.10), v3(0.07 * k, -0.25, 0.26), v3(0.09 * k, -0.36, 0.30)], 0.026, Look::Horn);
        }
        bar(&mut claw, &[v3(0.0, -0.20, 0.10), v3(0.0, -0.30, -0.04)], 0.026, Look::Horn);
        let (sits, face) = seated();
        Self { body, jaw, claw, sits, face }
    }
}

/// Where the neck of a sitting raven ends.
const NAPE: V3 = v3(0.0, 1.86, 0.52);

/// A raven with folded wings, ten times too big. Its feet are at the origin.
fn seated() -> (Mesh, Mesh) {
    let plume = |around: f32, from: f32, to: f32| Wrap::new(Look::Plume, around, from, to);
    let mut trunk_of = Mesh::default();
    trunk(&mut trunk_of, &[[1.12, 0.04, 0.24, 0.26], [0.78, 0.0, 0.42, 0.44], [0.28, -0.03, 0.54, 0.55], [-0.30, 0.0, 0.53, 0.50], [-0.82, 0.06, 0.36, 0.33], [-1.25, 0.12, 0.17, 0.12]], 9, plume(96.0, 0.0, 88.0));
    // Tail and folded wings lie on each other like tiles.
    for (x, y, l, w) in [(0.0f32, 0.10f32, 2.45f32, 0.24f32), (0.10, 0.06, 2.30, 0.20), (-0.10, 0.06, 2.30, 0.20)] {
        trunk_of.sheet([v3(x - w * 0.6, y, -0.9), v3(x + w * 0.6, y, -0.9), v3(x + w, y - 0.03, -l), v3(x - w, y - 0.03, -l)], [[66.0, 30.0], [86.0, 30.0], [88.0, 62.0], [64.0, 62.0]], Look::Quill);
    }
    let mut wing = Mesh::default();
    trunk(&mut wing, &[[0.72, 0.02, 0.05, 0.12], [0.45, 0.02, 0.12, 0.32], [0.0, 0.03, 0.15, 0.42], [-0.6, 0.07, 0.13, 0.36], [-1.25, 0.13, 0.09, 0.22], [-1.95, 0.16, 0.03, 0.07]], 7, plume(64.0, 0.0, 104.0));
    for s in [-1.0f32, 1.0] {
        trunk_of.join(&wing, &Place::new(v3(0.47 * s, 0.06, 0.0), Turn::yaw(0.10 * s).then(&Turn::roll(-0.18 * s))));
    }
    let mut sits = Mesh::default();
    sits.join(&trunk_of, &Place::new(v3(0.0, 1.02, 0.0), Turn::pitch(0.88)));
    for s in [-1.0f32, 1.0] {
        bar(&mut sits, &[v3(0.20 * s, 0.62, 0.02), v3(0.20 * s, 0.05, 0.10)], 0.07, Look::Horn);
        for k in [-1.0f32, 0.0, 1.0] {
            bar(&mut sits, &[v3(0.20 * s, 0.06, 0.10), v3(0.20 * s + 0.11 * k, 0.0, 0.36)], 0.035, Look::Horn);
        }
    }
    let mut face = Mesh::default();
    trunk(&mut face, &[[0.42, 0.10, 0.08, 0.08], [0.34, 0.12, 0.19, 0.18], [0.12, 0.15, 0.28, 0.27], [-0.14, 0.09, 0.28, 0.29], [-0.36, -0.12, 0.20, 0.26]], 9, plume(56.0, 0.0, 40.0));
    trunk(&mut face, &[[0.98, -0.08, 0.008, 0.012], [0.92, 0.0, 0.035, 0.05], [0.68, 0.07, 0.075, 0.085], [0.30, 0.08, 0.13, 0.13]], 6, Wrap::new(Look::Horn, 32.0, 0.0, 31.0));
    for s in [-1.0f32, 1.0] {
        let (c, n) = (v3(0.262 * s, 0.20, 0.17), v3(0.94 * s, 0.10, 0.32).unit());
        let side = v3(n.z, 0.0, -n.x).unit();
        let r = 0.062;
        let c = c + n * 0.012;
        face.sheet([c + V3::UP * r - side * r, c + V3::UP * r + side * r, c - V3::UP * r + side * r, c - V3::UP * r - side * r], [[1.0, 1.0], [6.0, 1.0], [6.0, 6.0], [1.0, 6.0]], Look::Glow);
    }
    (sits, face)
}

/// The small one that sits on her shoulder. When it is startled it flutters up for a moment.
pub struct Mate {
    at: V3,
    yaw: f32,
    look: f32,
    nod: Spring,
    fright: f32,
    wings: Raven,
    time: f32,
}

impl Mate {
    /// Its place, seen from the bones of her chest.
    pub const SEAT: V3 = v3(-0.198, 0.3185, -0.005);

    pub fn new(at: V3) -> Self {
        Self { at, yaw: 0.0, look: 0.0, nod: Spring::default(), fright: 0.0, wings: Raven::new(at, 0.085, 0.0), time: 0.0 }
    }

    pub fn step(&mut self, dt: f32, a: &BarAudio, at: V3, yaw: f32, scared: bool) {
        self.time += dt;
        (self.at, self.yaw) = (at, yaw);
        self.fright = if scared { 1.1 } else { (self.fright - dt).max(0.0) };
        // Birds move their heads in jerks.
        let goal = 1.7 * (hash((self.time * 1.15) as i32 * 7 + 5) - 0.5);
        ease(&mut self.look, goal, 0.045, dt);
        if a.beat || a.snare {
            self.nod.v += 2.2;
        }
        self.nod.step(0.0, 2.8, 0.45, dt);
        let up = smoothstep(0.0, 0.35, self.fright) * smoothstep(1.1, 0.8, self.fright);
        self.wings.at = at + V3::UP * (0.13 + 0.17 * up);
        self.wings.yaw = yaw + 0.3 * (self.time * 7.0).sin() * up;
        self.wings.pitch = 0.75;
        self.wings.brakes = 1.0;
        self.wings.effort = 1.0;
        self.wings.step(dt, a);
    }

    pub fn draw(&self, p: &mut Painter, kit: &Kit) {
        let old = (p.tint, p.glow);
        p.tint = [1.7, 1.7, 1.75];
        if self.fright > 0.0 {
            self.wings.draw(p, kit, 0.9);
        } else {
            p.glow = 0.9;
            let size = 0.108;
            let turn = Turn::yaw(self.yaw - 0.42);
            p.mesh(&kit.ravens.sits, &Place::sized(self.at, turn, size), &kit.skins);
            let nod = 0.35 * self.nod.x.clamp(-1.0, 1.0);
            let head = Turn::yaw(self.yaw - 0.35 + self.look).then(&Turn::pitch(-nod));
            p.mesh(&kit.ravens.face, &Place::sized(self.at + turn.of(NAPE * size), head, size), &kit.skins);
        }
        (p.tint, p.glow) = old;
    }
}

/// One raven in the air.
pub struct Raven {
    pub at: V3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub size: f32,
    /// How hard it works: 0 = glides.
    pub effort: f32,
    /// Feet forward, tail spread: it brakes.
    pub brakes: f32,
    phase: f32,
    amp: f32,
    beak: Spring,
}

const COLS: usize = 9;

impl Raven {
    pub fn new(at: V3, size: f32, phase: f32) -> Self {
        Self { at, yaw: 0.0, pitch: 0.0, roll: 0.0, size, effort: 0.6, brakes: 0.0, phase, amp: 0.4, beak: Spring::default() }
    }

    pub fn turn(&self) -> Turn {
        Turn::yaw(self.yaw).then(&Turn::pitch(self.pitch)).then(&Turn::roll(self.roll))
    }

    /// The whole bird is lifted by every stroke.
    fn mid(&self) -> V3 {
        self.at - V3::UP * (0.26 * self.size * self.amp * (self.phase * TAU - 0.7).cos())
    }

    /// A point on its body.
    pub fn of(&self, q: V3) -> V3 {
        self.mid() + self.turn().of(q * self.size)
    }

    /// True when the wings begin to push down.
    pub fn step(&mut self, dt: f32, a: &BarAudio) -> bool {
        let rate = (0.75 + 0.55 * self.effort) / self.size.powf(0.45);
        let old = self.phase;
        self.phase += rate * dt;
        if a.beat || a.kick {
            // The stroke falls on the beat.
            let off = (self.phase * 2.0).round() * 0.5 - self.phase;
            self.phase += off * 0.55;
        }
        ease(&mut self.amp, 0.06 + 0.66 * self.effort, 0.35, dt);
        if a.snare && a.high > 0.45 {
            self.beak.v += 6.0;
        }
        self.beak.step(0.0, 3.4, 0.6, dt);
        self.beak.x = self.beak.x.clamp(0.0, 0.6);
        let hit = self.phase.floor() > old.floor();
        if self.phase > 900.0 {
            self.phase -= 900.0;
        }
        hit && self.amp > 0.2
    }

    /// Cloth of one wing: columns along the bone, rows from the front edge to the back.
    fn wing(&self, side: f32, cols: usize, rows: usize) -> Vec<V3> {
        let ph = self.phase * TAU;
        let a = self.amp;
        let mut at = v3(0.34, 0.20, 0.62);
        let step = 2.75 / (cols - 1) as f32;
        let mut pts = vec![V3::ZERO; cols * rows];
        for c in 0..cols {
            let u = c as f32 / (cols - 1) as f32;
            let lag = ph - 1.35 * u;
            let up = 0.12 - 0.16 * u + a * (0.55 + 0.70 * u) * lag.cos() + 0.25 * self.brakes;
            // On its way up the wing folds a little.
            let fold = a * (0.10 - lag.sin()).max(0.0) * 0.8;
            let out = v3(up.cos(), up.sin(), 0.0);
            let sweep = if u < 0.42 { 0.30 - 0.2 * fold } else { -0.30 - 0.9 * fold };
            let fan = 0.04 + 1.22 * smoothstep(0.30, 1.0, u) - 0.5 * fold * u;
            let long = 1.22 + 0.62 * smoothstep(0.25, 0.85, u) - 0.36 * smoothstep(0.86, 1.0, u);
            for r in 0..rows {
                let v = r as f32 / (rows - 1) as f32;
                let way = out * fan.sin() - v3(0.0, 0.0, fan.cos());
                let bend = V3::UP * (v * u * 0.55 * a * lag.sin() + v * v * (0.14 * a * u - 0.10));
                let q = at + way * (long * v) + bend;
                pts[r * cols + c] = v3(q.x * side, q.y, q.z);
            }
            at += (out * sweep.cos() + v3(0.0, 0.0, sweep.sin())) * step;
        }
        pts
    }

    pub fn draw(&self, p: &mut Painter, kit: &Kit, eyes: f32) {
        if !p.sees(self.at, 4.6 * self.size) {
            return;
        }
        let skins = &kit.skins;
        let (mid, turn) = (self.mid(), self.turn());
        let to = |q: V3| mid + turn.of(q * self.size);
        let near = p.view(mid).z < 16.0 * self.size.max(0.5);
        let (cols, rows) = if near { (COLS, 4) } else { (5, 2) };
        let quill = &skins[Look::Quill as usize];
        for side in [-1.0f32, 1.0] {
            let pts: Vec<V3> = self.wing(side, cols, rows).into_iter().map(to).collect();
            p.grid(&pts, cols, false, [127.9, 0.0, 63.9], quill);
        }
        // Tail like a fan.
        let (n, rows) = (5usize, 3usize);
        let wide = 0.26 + 0.40 * self.brakes + 0.05 * (self.phase * TAU).sin();
        let drop = -0.10 + 0.55 * self.brakes + 0.16 * self.amp * (self.phase * TAU - 1.6).sin();
        let mut tail = Vec::with_capacity(n * rows);
        for r in 0..rows {
            let v = r as f32 / (rows - 1) as f32;
            for c in 0..n {
                let a = (c as f32 / (n - 1) as f32 * 2.0 - 1.0) * wide;
                let l = 1.65 * v * (1.0 - 0.30 * (a / wide).abs());
                tail.push(to(v3(a.sin() * (0.30 + l), 0.10 - drop * v * 0.6 - 0.10 * a.abs() * v, -1.22 - a.cos() * l)));
            }
        }
        p.grid(&tail, n, false, [55.9, 18.0, 63.9], quill);
        let at = Place::sized(mid, turn, self.size);
        let old = p.glow;
        p.glow = eyes;
        p.mesh(&kit.ravens.body, &at, skins);
        p.glow = old;
        p.mesh(&kit.ravens.jaw, &Place::sized(at.of(JAW), turn.then(&Turn::pitch(-self.beak.x)), self.size), skins);
        for s in [-1.0f32, 1.0] {
            let swing = 1.1 * self.brakes - 0.9;
            p.mesh(&kit.ravens.claw, &Place::sized(at.of(v3(0.17 * s, -0.36, -0.25)), turn.then(&Turn::pitch(swing)), self.size * (0.8 + 0.5 * self.brakes)), skins);
        }
    }

    /// Ends of both wings.
    pub fn tips(&self) -> [V3; 2] {
        let (mid, turn) = (self.mid(), self.turn());
        [-1.0f32, 1.0].map(|s| mid + turn.of(self.wing(s, 5, 2)[9] * self.size))
    }

    pub fn eyes(&self) -> [V3; 2] {
        [-1.0f32, 1.0].map(|s| self.of(v3(0.23 * s, 0.54, 1.76)))
    }
}

/// What looks out of the fog, and what hangs above it.
pub struct Heights {
    pub crags: Vec<Mesh>,
    pub isles: Vec<Mesh>,
    /// A bridge without ends; one can fly through its arch.
    pub bridge: Mesh,
    pub castle: Mesh,
    /// Its windows in groups; every group listens to a frequency of its own.
    pub panes: Vec<Mesh>,
}

pub const PANES: usize = 16;

fn rock(rng: &mut Rng, rings: &[(f32, f32)], sides: usize, wild: f32, skin: Look) -> Mesh {
    let mut m = Mesh::default();
    let seed = rng.range(0.0, 400.0);
    let turn = |k: f32| Turn::yaw(k);
    let r: Vec<Ring> = rings
        .iter()
        .enumerate()
        .map(|(i, (y, r))| {
            let k = seed + i as f32 * 7.3;
            let off = v3(noise1(k), 0.0, noise1(k + 90.0)) * (wild * r);
            Ring { at: v3(off.x, *y, off.z), turn: turn(noise1(k + 40.0) * 0.5), rx: r * (1.0 + 0.22 * noise1(k + 11.0)), rz: r * (1.0 + 0.22 * noise1(k + 23.0)) }
        })
        .collect();
    let around = rings.iter().fold(0.0f32, |a, b| a.max(b.1)) * 60.0;
    let long = (rings[0].0 - rings[rings.len() - 1].0).abs() * 14.0;
    m.tube(&r, sides, Wrap::new(skin, around, 0.0, long), 0.0);
    m
}

impl Heights {
    pub fn new(rng: &mut Rng, kit: &Kit) -> Self {
        let crags = (0..4).map(|i| crag(rng, kit, i)).collect();
        let isles = (0..4)
            .map(|i| {
                let r = [2.7f32, 3.4, 2.3, 3.0][i];
                let mut m = rock(rng, &[(0.0, r), (-0.35, r * 1.03), (-1.1, r * 0.78), (-2.2, r * 0.44), (-3.9, 0.06)], 8, 0.10, Look::Stone);
                m.lid(&ring(0.0, r * 0.98, r * 0.98, 0.0), 9, true, Look::Soil, [32.0, 32.0], 16.0);
                let lamp = shapes::lamp_post();
                let faces = [Look::GraveA, Look::GraveB, Look::GraveC, Look::GraveD];
                let mut put = |mesh: &Mesh, x: f32, z: f32, yaw: f32, size: f32| m.join(mesh, &Place::sized(v3(x * r, -0.03, z * r), Turn::yaw(yaw).then(&Turn::roll(0.06 * noise1(x * 9.0 + z * 5.0))), size));
                match i {
                    0 => {
                        put(&kit.trees[0].mesh, 0.10, 0.30, 0.4, 0.62);
                        put(&kit.celtic, -0.45, -0.25, 0.3, 1.0);
                    }
                    1 => {
                        put(&kit.crypt, 0.0, 0.22, 0.2, 0.92);
                        put(&kit.cross, 0.62, -0.30, -0.4, 1.0);
                    }
                    2 => {
                        put(&kit.angels[0], 0.0, 0.12, 0.0, 1.1);
                    }
                    _ => {
                        put(&kit.trees[2].mesh, -0.25, 0.32, 2.0, 0.55);
                        put(&kit.obelisk, 0.38, 0.10, 0.5, 1.0);
                    }
                }
                put(&shapes::stone(i, faces[i]), -0.55, 0.20, 0.5, 1.0);
                put(&shapes::stone(i + 3, faces[(i + 2) % 4]), 0.35, -0.55, -0.2, 0.9);
                put(&lamp, if i % 2 == 0 { 0.66 } else { -0.70 }, -0.10, 0.0, 0.9);
                // Chains that once held it, with lights at their ends.
                for k in 0..3 {
                    let a = k as f32 * 2.1 + i as f32;
                    let (x, z, l) = (a.sin() * r * 0.55, a.cos() * r * 0.55, 2.0 + 0.8 * k as f32);
                    bar(&mut m, &[v3(x, -1.0, z), v3(x, -1.4 - l, z)], 0.035, Look::Iron);
                    m.join(&shapes::lantern(), &Place::sized(v3(x, -1.4 - l, z), Turn::NONE, 2.6));
                }
                m
            })
            .collect();
        let (castle, panes) = castle(rng);
        Self { crags, isles, bridge: bridge(rng), castle, panes }
    }
}

/// What stands so high that it looks out of the fog: a needle of rock with a tree on it, a tower
/// whose roof is gone, a needle with a statue, and the top of a drowned church.
fn crag(rng: &mut Rng, kit: &Kit, i: usize) -> Mesh {
    let needle = |rng: &mut Rng, t: f32| {
        let mut rings = vec![(t, 0.95f32), (t - 0.5, 1.12)];
        for k in 1..7 {
            let u = k as f32 / 7.0;
            rings.push((t * (1.0 - u) - 0.5, (0.9 + 2.6 * u * u) * rng.range(0.80, 1.22)));
        }
        rings.push((-3.0, 4.2));
        rock(rng, &rings, 9, 0.16, Look::Stone)
    };
    match i {
        0 | 2 => {
            let t = [9.5f32, 0.0, 12.0][i];
            let mut m = needle(rng, t);
            m.lid(&ring(t, 0.98, 0.98, 0.0), 9, true, Look::Soil, [32.0, 32.0], 16.0);
            if i == 0 {
                m.join(&kit.trees[1].mesh, &Place::sized(v3(0.0, t - 0.1, 0.0), Turn::yaw(1.0), 0.55));
                m.join(&kit.cross, &Place::sized(v3(0.5, t, -0.5), Turn::yaw(0.2).then(&Turn::roll(0.12)), 0.9));
            } else {
                m.join(&kit.angels[0], &Place::sized(v3(0.0, t, 0.0), Turn::NONE, 1.5));
            }
            m
        }
        1 => {
            let mut m = Mesh::default();
            let (r, t, s) = (1.9f32, 13.0f32, 12.0f32);
            let q = |y: f32, r: f32| ring(y, r, r, 0.0);
            m.tube(&[q(t, r), q(-3.0, r * 1.25)], 9, Wrap::new(Look::Brick, 128.0, 0.0, 16.0 * s), 0.001);
            for y in [t * 0.36, t * 0.70] {
                m.tube(&[q(y + 0.4, r * 1.16), q(y, r * 1.20)], 9, Wrap::new(Look::Stone, 64.0, 0.0, 8.0), 0.0);
            }
            // What is left of its battlements.
            for k in 0..9 {
                let a = k as f32 / 9.0 * TAU;
                let high = [1.9f32, 1.2, 0.0, 0.5, 2.4, 2.9, 1.6, 0.0, 0.8][k];
                if high > 0.0 {
                    m.block_with(&Place::new(v3(a.sin() * r * 0.92, t - 0.1, a.cos() * r * 0.92), Turn::yaw(a)), v3(0.62, high, 0.24), [Look::Brick; 3], s);
                }
            }
            for (k, y) in [t * 0.14, t * 0.46, t * 0.78].into_iter().enumerate() {
                for j in 0..4 {
                    let a = j as f32 * TAU / 4.0 + 0.5 * k as f32;
                    let (out, side) = (v3(a.sin(), 0.0, a.cos()), v3(-a.cos(), 0.0, a.sin()));
                    let c = out * (r * (1.27 - 0.022 * y)) + V3::UP * y;
                    let up = V3::UP * 1.7;
                    m.quad([c - side * 0.42 + up, c + side * 0.42 + up, c + side * 0.42, c - side * 0.42], [[0.0, 0.0], [32.0, 0.0], [32.0, 63.9], [0.0, 63.9]], Look::Lancet as usize);
                }
            }
            m
        }
        _ => {
            let mut m = Mesh::default();
            let q = |y: f32, r: f32| ring(y, r, r, 0.0);
            m.block(v3(0.0, -3.0, 0.0), v3(1.9, 8.4, 1.9), Look::Brick, 12.0);
            m.block(v3(0.0, 5.4, 0.0), v3(2.15, 0.45, 2.15), Look::Stone, 12.0);
            m.tube(&[q(14.5, 0.03), q(5.8, 2.1)], 8, Wrap::new(Look::Roof, 128.0, 0.0, 150.0), 0.0);
            for (x, z) in [(-1.8f32, -1.8f32), (1.8, -1.8), (-1.8, 1.8), (1.8, 1.8)] {
                let q = |y: f32, r: f32| Ring { at: v3(x, y, z), turn: Turn::NONE, rx: r, rz: r };
                m.tube(&[q(9.0, 0.02), q(6.6, 0.36), q(5.6, 0.36)], 5, Wrap::new(Look::Stone, 32.0, 0.0, 40.0), 0.0);
            }
            bar(&mut m, &[v3(0.0, 16.4, 0.0), v3(0.0, 14.2, 0.0)], 0.07, Look::Iron);
            bar(&mut m, &[v3(-0.55, 15.7, 0.0), v3(0.55, 15.7, 0.0)], 0.07, Look::Iron);
            for (out, side) in [(v3(0.0, 0.0, -1.0), v3(1.0, 0.0, 0.0)), (v3(1.0, 0.0, 0.0), v3(0.0, 0.0, 1.0)), (v3(-1.0, 0.0, 0.0), v3(0.0, 0.0, -1.0))] {
                for k in [-0.75f32, 0.75] {
                    let c = out * 1.93 + side * k + V3::UP * 1.4;
                    let up = V3::UP * 2.9;
                    m.quad([c - side * 0.5 + up, c + side * 0.5 + up, c + side * 0.5, c - side * 0.5], [[0.0, 0.0], [32.0, 0.0], [32.0, 63.9], [0.0, 63.9]], Look::Louvre as usize);
                }
            }
            m
        }
    }
}

/// Half the way between its pillars, and the height at which the arch begins.
pub const ARCH: (f32, f32) = (8.6, 3.0);

fn bridge(rng: &mut Rng) -> Mesh {
    let mut m = Mesh::default();
    let ((half, y0), thick, deep, s) = (ARCH, 1.5f32, 1.7f32, 10.0f32);
    let road = 20.0;
    for side in [-1.0f32, 1.0] {
        m.block(v3(side * (half + 1.7), -4.0, 0.0), v3(1.7, 4.0 + y0, deep + 0.3), Look::Brick, s);
        m.block(v3(side * (half + 1.7), y0, 0.0), v3(1.95, 0.5, deep + 0.55), Look::Stone, s);
        // Pointed: each half is a part of a circle around the foot of the other one.
        let n = 7;
        let r = 2.0 * half;
        let at = |k: usize, r: f32, z: f32| {
            let a = k as f32 / n as f32 * std::f32::consts::FRAC_PI_3;
            v3(side * (r * a.cos() - half), y0 + 0.5 + r * a.sin(), z)
        };
        let mut face = |q: [V3; 4], uv: [[f32; 2]; 4], look: Look| {
            let q = if side > 0.0 { q } else { [q[1], q[0], q[3], q[2]] };
            let uv = if side > 0.0 { uv } else { [uv[1], uv[0], uv[3], uv[2]] };
            m.quad(q, uv, look as usize);
        };
        for k in 0..n {
            let l = r * std::f32::consts::FRAC_PI_3 / n as f32 * s;
            let (u0, u1) = (l * k as f32, l * (k + 1) as f32);
            let t = thick * s;
            let hewn = Look::Hewn;
            // Front, back and the side one sees from below.
            face([at(k + 1, r, -deep), at(k + 1, r + thick, -deep), at(k, r + thick, -deep), at(k, r, -deep)], [[u1, 0.0], [u1, t], [u0, t], [u0, 0.0]], hewn);
            face([at(k + 1, r + thick, deep), at(k + 1, r, deep), at(k, r, deep), at(k, r + thick, deep)], [[u1, t], [u1, 0.0], [u0, 0.0], [u0, t]], hewn);
            face([at(k + 1, r, deep), at(k + 1, r, -deep), at(k, r, -deep), at(k, r, deep)], [[u1, 0.0], [u1, 34.0], [u0, 34.0], [u0, 0.0]], hewn);
            // The wall between the arch and the road.
            let (a, b) = (at(k, r + thick, 0.0), at(k + 1, r + thick, 0.0));
            let (d, top) = (deep - 0.2, road);
            let uv = |p: V3| [p.x.abs() * s, (top - p.y) * s];
            let q = |p: V3, z: f32| v3(p.x, p.y.min(top), z);
            let up = |p: V3, z: f32| v3(p.x, top, z);
            face([up(b, -d), up(a, -d), q(a, -d), q(b, -d)], [[b.x.abs() * s, 0.0], [a.x.abs() * s, 0.0], uv(a), uv(b)], Look::Brick);
            face([up(a, d), up(b, d), q(b, d), q(a, d)], [[a.x.abs() * s, 0.0], [b.x.abs() * s, 0.0], uv(b), uv(a)], Look::Brick);
        }
        // The wall above the pillar, broken off at its end.
        let x = side * (half + 2.5 + thick * 0.5);
        m.block(v3(x, y0 + 0.4, 0.0), v3(0.95, road - y0 - 0.4, deep - 0.2), Look::Brick, s);
        for k in 0..4 {
            let l = rng.range(0.5, 1.4);
            m.block(v3(side * (half + 4.4 + 0.5 * l), y0 + 5.0 + 3.2 * k as f32, 0.0), v3(l, rng.range(1.2, 2.8), deep - rng.range(0.3, 0.8)), Look::Brick, s);
        }
    }
    m.block(v3(0.0, y0 + 0.5 + 1.732 * half - 0.5, 0.0), v3(0.8, 2.3, deep + 0.15), Look::Stone, s);
    m.block(v3(0.0, road, 0.0), v3(half + 5.0, 0.6, deep + 0.35), Look::Stone, s);
    for k in 0..15 {
        let x = (k as f32 - 7.0) * 1.8;
        if rng.chance(0.16) {
            continue;
        }
        for z in [-deep - 0.1, deep + 0.1] {
            m.block(v3(x, road + 0.6, z), v3(0.62, rng.range(0.7, 1.0), 0.20), Look::Brick, s);
        }
    }
    let post = shapes::lamp_post();
    for x in [-9.0f32, 0.0, 9.0] {
        m.join(&post, &Place::sized(v3(x, road + 0.55, -deep + 0.4), Turn::NONE, 1.15));
    }
    // Something still hangs from the middle of the arch.
    let top = y0 + 0.5 + 1.732 * half - 0.4;
    bar(&mut m, &[v3(0.0, top, 0.0), v3(0.0, top - 2.6, 0.0)], 0.05, Look::Iron);
    m.join(&shapes::lantern(), &Place::sized(v3(0.0, top - 3.5, 0.0), Turn::NONE, 3.4));
    m
}

/// Towers on a rock; the ball in there never ends.
fn castle(rng: &mut Rng) -> (Mesh, Vec<Mesh>) {
    let mut m = rock(rng, &[(5.0, 7.6), (3.0, 8.6), (0.0, 10.4), (-4.0, 12.5)], 11, 0.03, Look::Stone);
    m.lid(&ring(5.0, 7.6, 7.6, 0.0), 11, true, Look::Stone, [32.0, 32.0], 10.0);
    let mut panes: Vec<Mesh> = (0..PANES).map(|_| Mesh::default()).collect();
    let s = 12.0;
    let base = 4.6;
    m.block(v3(0.0, base, 0.0), v3(3.6, 9.0, 3.2), Look::Brick, s);
    m.block(v3(0.0, base + 9.0, 0.0), v3(3.9, 0.5, 3.5), Look::Stone, s);
    m.block(v3(0.0, base + 9.0, 0.0), v3(1.7, 8.0, 1.7), Look::Brick, s);
    let spire = |m: &mut Mesh, x: f32, z: f32, r: f32, y0: f32, y1: f32| {
        let q = |y: f32, r: f32| Ring { at: v3(x, y, z), turn: Turn::NONE, rx: r, rz: r };
        m.tube(&[q(y1, r), q(y0, r * 1.04)], 7, Wrap::new(Look::Brick, 60.0 * r, 0.0, (y1 - y0) * s), 0.0);
        m.tube(&[q(y1 + 0.5, r * 1.24), q(y1 - 0.1, r * 1.16)], 7, Wrap::new(Look::Stone, 60.0, 0.0, 8.0), 0.0);
        m.tube(&[q(y1 + 0.4 + 4.4 * r, 0.02), q(y1 + 0.4 + 1.6 * r, r * 0.62), q(y1 + 0.35, r * 1.36)], 7, Wrap::new(Look::Roof, 80.0, 0.0, 60.0), 0.0);
        m.tube(&[q(y1 + 1.6 + 4.4 * r, 0.02), q(y1 + 4.3 * r, 0.05)], 4, Wrap::new(Look::Iron, 8.0, 0.0, 12.0), 0.0);
    };
    spire(&mut m, 0.0, 0.0, 1.9, base + 15.0, base + 18.5);
    for (i, (x, z)) in [(-4.0f32, -3.4f32), (4.0, -3.4), (-4.0, 3.4), (4.0, 3.4)].into_iter().enumerate() {
        spire(&mut m, x, z, 1.25, base - 1.0, base + [11.5, 9.5, 8.5, 12.5][i]);
    }
    for (x, z, t) in [(-6.3f32, 0.4f32, 5.0f32), (6.4, -0.6, 6.4)] {
        spire(&mut m, x, z, 0.9, 1.5, base + t);
    }
    // Windows on all four sides, in rows.
    let mut n = 0;
    let mut pane = |c: V3, side: V3, w: f32, h: f32| {
        let up = V3::UP * h;
        let q = side * w;
        panes[n % PANES].quad([c - q + up, c + q + up, c + q, c - q], [[0.0, 0.0], [32.0, 0.0], [32.0, 63.9], [0.0, 63.9]], Look::Lancet as usize);
        n += 1;
    };
    for (out, side, d, half) in [(v3(0.0, 0.0, -1.0), v3(1.0, 0.0, 0.0), 3.25f32, 2.2f32), (v3(1.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 3.65, 1.9), (v3(-1.0, 0.0, 0.0), v3(0.0, 0.0, -1.0), 3.65, 1.9)] {
        for row in 0..3 {
            for k in 0..4 {
                let u = (k as f32 / 3.0 * 2.0 - 1.0) * half;
                pane(out * d + side * u + V3::UP * (base + 1.0 + 2.7 * row as f32), side, 0.46, 1.75);
            }
        }
        for k in [-0.8f32, 0.8] {
            pane(out * 1.75 + side * k + V3::UP * (base + 11.0), side, 0.40, 2.2);
        }
    }
    for (x, z, y) in [(-4.0f32, -3.4f32, 9.0f32), (4.0, -3.4, 7.2)] {
        pane(v3(x, base + y, z - 1.32), v3(1.0, 0.0, 0.0), 0.40, 1.5);
        pane(v3(x, base + y - 4.0, z - 1.32), v3(1.0, 0.0, 0.0), 0.40, 1.5);
    }
    (m, panes)
}

/// Height of the fog sea at a place, 0..1, and the light on the slope that looks along `to`.
pub fn foam(g: impl Fn(i32, i32) -> f32, x: f32, z: f32, to: [f32; 2]) -> (f32, f32) {
    // Round heads with sharp valleys between them, like clouds from above.
    let puff = |x: f32, z: f32| (2.0 * g(x as i32, z as i32) - 1.0).abs();
    let h = |x: f32, z: f32| 0.46 * g((x * 2.6 + 6000.0) as i32, (z * 2.6 + 900.0) as i32) + 0.36 * puff(x * 5.5 + 5000.0, z * 5.5 + 60.0) + 0.18 * puff(x * 15.0 + 9000.0, z * 15.0 + 700.0);
    let a = h(x, z);
    (a, (a - h(x + to[0] * 1.1, z + to[1] * 1.1)) * 2.4)
}
