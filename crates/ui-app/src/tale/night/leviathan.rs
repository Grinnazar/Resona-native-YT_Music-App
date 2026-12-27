//! A whale that died long ago and still swims, only that its sea is made of fog now.

use super::raven::trunk;
use super::shapes::{bar, Wrap};
use super::skins::Look;
use super::solid::{v3, Lamp, Mesh, Painter, Place, Turn, V3};
use super::yard::Kit;
use crate::progress_bar::scene::rng::{ease, hash, noise1, smoothstep};
use crate::tale::canvas::shine;

const PI: f32 = std::f32::consts::PI;

/// All its bones.
pub struct Skeleton {
    skull: Mesh,
    jaw: Mesh,
    joint: Mesh,
    ribs: Mesh,
    arms: [Mesh; 2],
    fluke: Mesh,
}

fn bone(around: f32, long: f32) -> Wrap {
    Wrap::new(Look::Bone, around, 0.0, long)
}

/// A row of teeth on both sides, from the tip to the hinge.
fn teeth(m: &mut Mesh, up: f32, y: f32, spots: &[(f32, f32)]) {
    for (i, (x, z)) in spots.iter().enumerate() {
        let l = 0.34 - 0.03 * i as f32;
        for s in [-1.0f32, 1.0] {
            let (a, tip) = (v3(x * s, y, *z), v3(x * s * 1.05, y + up * l, z - 0.04));
            let r = 0.075;
            let q = [a + v3(r, 0.0, r * 0.5), a + v3(-r, 0.0, r * 0.5), a + v3(0.0, 0.0, -r)];
            for k in 0..3 {
                let (b, c) = (q[k], q[(k + 1) % 3]);
                let p = if up > 0.0 { [tip, c, b] } else { [tip, b, c] };
                m.tri(p, [[4.0, 0.0], [8.0, 14.0], [0.0, 14.0]], Look::Bone as usize);
                m.tri([p[0], p[2], p[1]], [[4.0, 0.0], [0.0, 14.0], [8.0, 14.0]], Look::Bone as usize);
            }
        }
    }
}

const HINGE: V3 = v3(0.0, -0.42, 0.35);

impl Skeleton {
    pub fn new() -> Self {
        let mut skull = Mesh::default();
        trunk(
            &mut skull,
            &[[5.0, -0.34, 0.10, 0.07], [4.5, -0.22, 0.26, 0.16], [3.4, 0.02, 0.36, 0.24], [2.5, 0.22, 0.56, 0.36], [1.7, 0.42, 0.98, 0.62], [0.9, 0.46, 1.16, 0.82], [0.2, 0.40, 0.92, 0.76], [-0.2, 0.30, 0.34, 0.34]],
            9,
            bone(64.0, 90.0),
        );
        for s in [-1.0f32, 1.0] {
            // Sockets with something that still looks out of them, and arches of the cheeks.
            let (c, n) = (v3(1.02 * s, 0.50, 1.34), v3(0.90 * s, 0.10, 0.42).unit());
            let side = v3(n.z, 0.0, -n.x);
            for (r, off, look) in [(0.40, 0.09, Look::CatFur), (0.15, 0.13, Look::Glow)] {
                let c = c + n * off;
                let p = [c + V3::UP * r - side * r * 0.45, c + V3::UP * r * 0.45 + side * r, c - V3::UP * r + side * r * 0.45, c - V3::UP * r * 0.45 - side * r];
                skull.sheet(p, [[1.0, 1.0], [6.0, 1.0], [6.0, 6.0], [1.0, 6.0]], look);
            }
            bar(&mut skull, &[v3(1.05 * s, 0.22, 0.35), v3(1.32 * s, -0.02, 0.95), v3(1.12 * s, -0.06, 1.65), v3(0.62 * s, 0.02, 2.3)], 0.12, Look::Bone);
        }
        teeth(&mut skull, -1.0, -0.20, &[(0.16, 4.5), (0.26, 4.05), (0.32, 3.6), (0.36, 3.15), (0.44, 2.7), (0.56, 2.25)]);
        let mut jaw = Mesh::default();
        for s in [-1.0f32, 1.0] {
            bar(&mut jaw, &[v3(0.98 * s, 0.0, 0.0), v3(0.92 * s, -0.22, 0.9), v3(0.52 * s, -0.24, 2.2), v3(0.30 * s, -0.16, 3.4), v3(0.06 * s, 0.0, 4.5)], 0.13, Look::Bone);
        }
        teeth(&mut jaw, 1.0, -0.08, &[(0.12, 4.2), (0.22, 3.75), (0.30, 3.3), (0.38, 2.85), (0.46, 2.4), (0.58, 1.95)]);
        let mut joint = Mesh::default();
        joint.block(v3(0.0, -0.26, 0.0), v3(0.27, 0.52, 0.36), Look::Bone, 20.0);
        // The blade on its back leans to the tail, and there are two short ones at the sides.
        let k = |x: f32, y: f32, z: f32| v3(x, y, z);
        joint.sheet([k(0.0, 1.20, -0.62), k(0.0, 1.16, -0.20), k(0.0, 0.20, 0.30), k(0.0, 0.20, -0.26)], [[4.0, 0.0], [12.0, 0.0], [15.0, 28.0], [0.0, 28.0]], Look::Bone);
        for s in [-1.0f32, 1.0] {
            joint.sheet([k(0.92 * s, 0.10, -0.30), k(0.92 * s, 0.10, 0.02), k(0.22 * s, 0.06, 0.24), k(0.22 * s, 0.06, -0.22)], [[4.0, 0.0], [12.0, 0.0], [15.0, 20.0], [0.0, 20.0]], Look::Bone);
        }
        let mut ribs = Mesh::default();
        for s in [-1.0f32, 1.0] {
            bar(&mut ribs, &[v3(0.20 * s, 0.0, 0.0), v3(1.10 * s, -0.02, -0.10), v3(1.62 * s, -0.72, -0.22), v3(1.56 * s, -1.62, -0.36), v3(0.92 * s, -2.42, -0.50)], 0.095, Look::Bone);
        }
        let arms = [-1.0f32, 1.0].map(|s| {
            let mut arm = Mesh::default();
            let from = v3(0.75 * s, -0.25, -0.20);
            bar(&mut arm, &[V3::ZERO, from], 0.17, Look::Bone);
            for i in 0..5 {
                let a = -0.35 - 0.30 * i as f32;
                let l = [2.1f32, 2.5, 2.3, 1.8, 1.2][i];
                let dir = v3(a.cos() * s, -0.22, a.sin());
                bar(&mut arm, &[from, from + dir * (l * 0.55), from + dir * l - V3::UP * 0.18], 0.060, Look::Bone);
            }
            arm
        });
        let mut fluke = Mesh::default();
        for s in [-1.0f32, 1.0] {
            for i in 0..4 {
                let a = 0.30 + 0.36 * i as f32;
                let l = [1.4f32, 2.0, 2.5, 2.6][i];
                bar(&mut fluke, &[V3::ZERO, v3(a.sin() * l * 0.55 * s, 0.10, -a.cos() * l * 0.55), v3(a.sin() * l * s, 0.0, -a.cos() * l)], 0.060, Look::Bone);
            }
            // Rags of what it once swam with.
            let (a, b) = (0.30f32, 1.38f32);
            let q = [v3(0.1 * s, 0.03, -0.1), v3(b.sin() * 2.3 * s, 0.03, -b.cos() * 2.3), v3(0.84f32.sin() * 2.2 * s, 0.03, -0.84f32.cos() * 2.2), v3(a.sin() * 1.3 * s, 0.03, -a.cos() * 1.3)];
            fluke.sheet(q, [[0.0, 0.0], [63.0, 20.0], [40.0, 62.0], [2.0, 50.0]], Look::RobeHem);
        }
        Self { skull, jaw, joint, ribs, arms, fluke }
    }
}

const LINKS: usize = 18;
/// Metres between two joints of its back.
const STEP: f32 = 1.32;
/// How long a leap takes.
pub const LEAP: f32 = 5.2;

pub struct Whale {
    from: V3,
    /// Metres per second through the fog.
    speed: f32,
    age: f32,
    /// How far the fog has gone back since then.
    way: f32,
    mouth: f32,
    heart: f32,
    lean: f32,
}

impl Whale {
    pub fn new(from: V3, speed: f32) -> Self {
        Self { from, speed, age: 0.0, way: 0.0, mouth: 0.0, heart: 0.4, lean: 0.34 * from.x.signum() }
    }

    /// Its way through the fog: it comes closer on the way.
    fn path(&self, t: f32) -> V3 {
        let k = (t / LEAP).clamp(-0.5, 1.5);
        self.from + v3(-9.5 * smoothstep(0.0, 0.75, k) * self.from.x.signum(), -7.5 + 23.0 * (PI * k).sin(), self.speed * t - self.way)
    }

    /// `on` is how far everything went by; false when it has gone.
    pub fn step(&mut self, dt: f32, on: f32, bass: f32) -> bool {
        self.age += dt;
        self.way += on;
        // It sings while it is in the air.
        let air = smoothstep(0.10, 0.30, self.age / LEAP) * smoothstep(0.95, 0.75, self.age / LEAP);
        ease(&mut self.mouth, air * (0.10 + 0.62 * bass), 0.09, dt);
        ease(&mut self.heart, 0.30 + 0.9 * bass, 0.07, dt);
        self.age < LEAP + 1.9
    }

    fn link(&self, i: f32) -> (V3, Turn) {
        let t = self.age - i * STEP / self.speed;
        let (a, b) = (self.path(t - 0.06), self.path(t + 0.06));
        // The tail beats up and down.
        let k = (i / LINKS as f32).max(0.0);
        let beat = 0.9 * k * k * (self.age * 4.4 - i * 0.42).sin();
        (a.to(b, 0.5) + V3::UP * beat, Turn::look((b - a).unit(), V3::UP).then(&Turn::roll(self.lean)))
    }

    /// Middle of the breast.
    pub fn chest(&self) -> V3 {
        let (at, turn) = self.link(4.0);
        at + turn.of(v3(0.0, -1.3, 0.0))
    }

    /// Where it breaks through the fog: place, seconds since then.
    pub fn splashes(&self) -> impl Iterator<Item = (V3, f32)> + '_ {
        [0.107f32, 0.893].into_iter().filter_map(|k| {
            let t = k * LEAP;
            let old = self.age - t;
            (0.0..2.2).contains(&old).then(|| {
                let p = self.path(t);
                (v3(p.x, 0.0, p.z), old)
            })
        })
    }

    pub fn lamp(&self) -> Lamp {
        Lamp { at: self.chest(), reach: 6.5, color: [0.30 * self.heart, 0.95 * self.heart, 1.15 * self.heart] }
    }

    pub fn draw(&self, p: &mut Painter, kit: &Kit, time: f32) {
        let (b, skins) = (&kit.bones, &kit.skins);
        let size = |i: f32| 1.0 - 0.74 * smoothstep(5.0, LINKS as f32, i);
        for i in 0..LINKS {
            let k = i as f32;
            let (at, turn) = self.link(k);
            if at.y < -3.6 {
                continue;
            }
            let place = Place::sized(at, turn, size(k));
            p.mesh(&b.joint, &place, skins);
            if (1..10).contains(&i) {
                let wide = [0.0, 0.78, 0.98, 1.08, 1.10, 1.06, 0.96, 0.82, 0.64, 0.46][i];
                p.mesh(&b.ribs, &Place::sized(at, turn, wide), skins);
            }
            if i == 2 {
                for (s, arm) in [-1.0f32, 1.0].into_iter().zip(&b.arms) {
                    let row = 0.35 * (self.age * 2.6).sin() - 0.25;
                    p.mesh(arm, &Place::sized(at + turn.of(v3(1.0 * s, -0.9, 0.0)), turn.then(&Turn::roll(-row * s)), 1.0), skins);
                }
            }
            if i == LINKS - 1 {
                p.mesh(&b.fluke, &Place::sized(at, turn.then(&Turn::pitch(0.35 * (self.age * 4.4 - 8.4).sin())), 0.95), skins);
            }
            // Passengers.
            if matches!(i, 5 | 7 | 8 | 11) && self.age < LEAP * (0.42 + 0.08 * hash(i as i32 * 3)) {
                let f = usize::from(noise1(time * 1.4 + k) > 0.2);
                p.card(&kit.crows[f], at + turn.of(v3(0.0, 1.05 * size(k), -0.35)), 0.62, i == 7, true);
            }
        }
        let (at, turn) = self.link(-1.2);
        if at.y > -4.5 {
            let old = p.glow;
            p.glow = 0.7 + 0.6 * self.heart;
            p.mesh(&b.skull, &Place::new(at, turn), skins);
            p.glow = old;
            p.mesh(&b.jaw, &Place::new(at + turn.of(HINGE), turn.then(&Turn::pitch(-self.mouth))), skins);
        }
    }

    pub fn shine(&self, p: &mut Painter, kit: &Kit, time: f32) {
        let at = self.chest();
        if at.y < -2.0 {
            return;
        }
        let blue = shine(80, 226, 255);
        p.halo(at, 3.4, blue, 0.22 + 0.34 * self.heart);
        p.halo(at, 1.2, shine(210, 250, 255), 0.30 + 0.45 * self.heart);
        let f = ((time * 11.0) as usize) % kit.flames.len();
        let old = p.tint;
        p.tint = [0.5, 1.1, 1.5];
        p.card(&kit.flames[f], at - V3::UP * (0.7 + 0.3 * self.heart), 1.3 + 0.7 * self.heart, false, false);
        p.tint = old;
        let (at, turn) = self.link(-1.2);
        for s in [-1.0f32, 1.0] {
            p.halo(at + turn.of(v3(1.18 * s, 0.52, 1.42)), 0.9, blue, 0.30 + 0.30 * self.heart);
        }
    }
}
