//! Evening over a long canal: a wall of giant trees on one side, clouds that throw shadows across
//! the sky, houses, fields and boats. Everything runs towards one point and slowly passes by.
//! `canal.frag` prints ground and sky. `Z` is the way into the picture, `X` the way aside.

use egui::{vec2, Vec2};

use super::pen::{rgb, Land, Pen, Place};
use super::press::Plate;
use super::World;
use crate::progress_bar::scene::rng::{ease, hash, mix_rgb, noise1, smoothstep, Rgb, Rng};

#[derive(Debug, Clone, Copy)]
pub struct Tone {
    /// Sky above and below, shade of the clouds, fields light and dark, dark land, water, ink, light.
    pub land: [Rgb; 9],
    pub cloud: [Rgb; 2],
    /// Trees near and far, light and shade.
    pub wood: [Rgb; 4],
    pub house: [Rgb; 3],
    pub rays: f32,
    pub stars: f32,
}

pub const SUNSET: Tone = Tone {
    land: [rgb(0xc9502f), rgb(0xffa878), rgb(0x8d4a4f), rgb(0x86ad5a), rgb(0x3c6b3a), rgb(0x0f3d3a), rgb(0x3f6b70), rgb(0x0c1512), rgb(0xffe6b0)],
    cloud: [rgb(0xffe9cf), rgb(0xb26a63)],
    wood: [rgb(0x7f9462), rgb(0x0f1f16), rgb(0xc77f45), rgb(0x3d3a20)],
    house: [rgb(0xf0dcb8), rgb(0xa8452c), rgb(0x1c120f)],
    rays: 0.72,
    stars: 0.35,
};
pub const DAWN: Tone = Tone {
    land: [rgb(0x2c5c86), rgb(0xffd0b8), rgb(0x6c86ab), rgb(0x9cc08a), rgb(0x44765f), rgb(0x1d4a5e), rgb(0x4f93a8), rgb(0x0a1420), rgb(0xfff3d0)],
    cloud: [rgb(0xfff4ec), rgb(0x9a93b8)],
    wood: [rgb(0x7fb39a), rgb(0x10312f), rgb(0xe2a9a0), rgb(0x4e6a72)],
    house: [rgb(0xfdeedd), rgb(0xc96a58), rgb(0x1a1a26)],
    rays: 0.45,
    stars: 0.5,
};
pub const DUSK: Tone = Tone {
    land: [rgb(0x0c1034), rgb(0xb04a78), rgb(0x2c2358), rgb(0x3f6d74), rgb(0x1a3a4c), rgb(0x0a1c30), rgb(0x2c3a74), rgb(0x04050f), rgb(0xffd58a)],
    cloud: [rgb(0xf5a6b4), rgb(0x4a2f6e)],
    wood: [rgb(0x46699a), rgb(0x060b20), rgb(0xa8588c), rgb(0x241c48)],
    house: [rgb(0xb8a2c4), rgb(0x5c2b55), rgb(0x0a0716)],
    rays: 0.55,
    stars: 1.1,
};

/// Fields, canal from, canal to, edge of the wood.
const EDGES: [f32; 4] = [-1.35, -0.46, 0.50, 0.86];

pub struct Canal {
    pub tone: Tone,
    /// Where everything meets.
    pub eye: Vec2,
    /// Way travelled, and speed.
    pub way: f32,
    pub speed: f32,
    drift: f32,
    ring: [f32; 2],
    seed: f32,
}

/// Something that stands on the ground: way into the picture, aside, size, what.
struct Thing {
    z: f32,
    x: f32,
    kind: u8,
    id: i32,
}

impl Canal {
    pub fn new(rng: &mut Rng, w: f32, tone: Tone) -> Self {
        Self { tone, eye: vec2(w * rng.range(0.40, 0.47), 545.0), way: rng.range(0.0, 60.0), speed: 1.0, drift: rng.unit() * 50.0, ring: [2000.0, 0.0], seed: rng.unit() }
    }

    pub fn step(&mut self, w: &World, dt: f32) {
        self.way += dt * self.speed * (0.45 + 0.75 * w.level);
        self.drift += dt * 0.22;
        self.ring[0] += dt * 620.0;
        ease(&mut self.ring[1], 0.0, 0.7, dt);
        if w.audio.kick {
            self.ring = [0.0, 0.4 + 0.6 * w.level];
        }
    }

    /// Place on the ground in the picture, and how big one unit is there.
    pub fn spot(&self, x: f32, z: f32) -> (Vec2, f32) {
        let r = 1000.0 / z.max(0.2);
        (self.eye + vec2(x * r, r), r)
    }

    pub fn ground(&self, pen: &mut Pen, w: &World) {
        let mut l = Land::new(Place::Canal);
        let t = &self.tone.land;
        l.knobs[1] = [self.eye.x, self.eye.y, self.way, self.seed];
        l.color(2, t[0], 0.0);
        l.color(3, t[1], 0.0);
        l.color(4, t[2], self.tone.rays);
        for i in 5..11 {
            l.color(i, t[i - 2], 0.0);
        }
        l.knobs[11] = EDGES;
        l.knobs[12] = [self.tone.stars * (0.8 + 0.4 * w.level), self.ring[0], self.ring[1], 0.0];
        pen.land(l);
    }

    /// Clouds in rows, those far away first.
    pub fn clouds(&self, pen: &mut Pen, w: &World) {
        let t = &self.tone;
        for i in (0..46).rev() {
            let cell = i as f32 * 0.62 + 1.1;
            let n = i + (self.drift / 0.62) as i32;
            let z = cell - self.drift.rem_euclid(0.62);
            let h = |k: i32| hash(n.wrapping_mul(977).wrapping_add(k + (self.seed * 9e3) as i32));
            for lane in 0..2 {
                let x = -1.9 + 1.55 * lane as f32 + 1.1 * (h(lane) - 0.5) + 0.25 * z.ln();
                let r = 1000.0 / z * 0.55;
                let size = r * (0.55 + 0.5 * h(3 + lane));
                let foot = self.eye + vec2(x * r, -r * (0.95 + 0.25 * h(5 + lane)) - 6.0);
                if foot.x < -size * 1.2 || foot.x > w.w + size * 1.2 || foot.y < -20.0 || size < 5.0 {
                    continue;
                }
                let far = smoothstep(4.0, 26.0, z);
                let ear = w.band(h(9 + lane));
                let lit = mix_rgb(mix_rgb(t.cloud[0], t.land[8], 0.6 * ear), t.land[1], far * 0.55);
                let dark = mix_rgb(t.cloud[1], t.land[1], far * 0.75);
                let grow = 1.0 + 0.05 * ear + 0.02 * noise1(w.t * 0.2 + z);
                let wide = if h(12 + lane) < 0.5 { -1.0 } else { 1.0 };
                pen.print(Plate::Cloud((h(14 + lane) * 8.0) as u8), foot, vec2(0.0, -size * grow), wide, [lit, dark, dark], 0.46 + 0.1 * ear, smoothstep(0.7, 1.4, z));
            }
        }
    }

    /// Trees, houses and boats from far to near. `between` may add things at a depth.
    pub fn things(&self, pen: &mut Pen, w: &World, mut between: impl FnMut(&mut Pen, f32, f32)) {
        let t = &self.tone;
        let mut list: Vec<Thing> = Vec::with_capacity(260);
        for (lane, (x, every)) in [(EDGES[3] + 0.16, 0.36f32), (EDGES[3] + 0.60, 0.46), (EDGES[3] + 1.15, 0.6)].into_iter().enumerate() {
            let first = (self.way / every).floor() as i32;
            for i in 0..70 {
                let n = first + i;
                let z = n as f32 * every - self.way;
                if z > 0.72 && (z < 14.0 || n % 2 == 0) {
                    list.push(Thing { z, x, kind: lane as u8, id: n * 3 + lane as i32 });
                }
            }
        }
        for (kind, every, x) in [(10u8, 0.52f32, EDGES[2] + 0.16), (11, 1.7, 0.0)] {
            let first = (self.way / every).floor() as i32;
            for i in 0..40 {
                let n = first + i;
                let z = n as f32 * every - self.way;
                if z > 0.8 && z < 30.0 {
                    list.push(Thing { z, x, kind, id: n * 7 + 5000 * i32::from(kind) });
                }
            }
        }
        list.sort_by(|a, b| b.z.total_cmp(&a.z));
        let mut last = f32::MAX;
        for it in &list {
            between(pen, last, it.z);
            last = it.z;
            let h = |k: i32| hash(it.id.wrapping_mul(613).wrapping_add(k * 37 + (self.seed * 7e3) as i32));
            let far = smoothstep(1.5, 24.0, it.z);
            let show = smoothstep(0.72, 1.0, it.z);
            match it.kind {
                0..=2 => {
                    let lane = f32::from(it.kind);
                    let (foot, r) = self.spot(it.x + 0.12 * (h(1) - 0.5), it.z);
                    let size = r * (0.92 + 0.24 * h(2) + 0.38 * lane);
                    if foot.x - size > w.w || size < 3.0 {
                        continue;
                    }
                    let ear = w.band(h(3));
                    let warm = smoothstep(0.35, 0.8, h(4)) * 0.75 + 0.25 * far;
                    let lit = mix_rgb(mix_rgb(t.wood[0], t.wood[2], warm), t.land[8], 0.35 * ear * ear);
                    let dark = mix_rgb(t.wood[1], t.wood[3], warm);
                    let haze = |c: Rgb| mix_rgb(c, t.land[1], 0.45 * far * far);
                    let sway = 0.03 * noise1(w.t * 0.6 + h(5) * 30.0) * (0.6 + 2.0 * w.level);
                    let wide = if h(6) < 0.5 { -1.12 } else { 1.12 };
                    pen.print(Plate::Giant((h(7) * 6.0) as u8), foot, vec2(sway, -1.0) * size * (1.0 + 0.04 * ear), wide, [haze(lit), haze(dark), haze(mix_rgb(dark, t.land[7], 0.6))], 0.42 + 0.16 * ear, show);
                }
                10 => {
                    if h(1) < 0.30 {
                        continue;
                    }
                    let (foot, r) = self.spot(it.x + 0.05 * (h(2) - 0.5), it.z);
                    let haze = |c: Rgb| mix_rgb(c, t.land[1], 0.6 * far);
                    let lamp = w.band(h(3));
                    let ink = mix_rgb(t.house[2], t.land[8], (lamp * lamp * 1.3).min(1.0) * f32::from(u8::from(h(4) < 0.7)));
                    pen.print(Plate::House((h(5) * 8.0) as u8), foot, vec2(0.0, -r * 0.25), if h(6) < 0.5 { -1.0 } else { 1.0 }, [haze(t.house[0]), haze(t.house[1]), haze(ink)], 0.5, show);
                }
                _ => {
                    let bob = noise1(w.t * 0.7 + h(1) * 90.0);
                    let x = EDGES[1] + 0.16 + 0.64 * h(2) + 0.01 * bob;
                    let (foot, r) = self.spot(x, it.z);
                    let turn = vec2(0.03 * bob, -1.0);
                    pen.print(Plate::Boat((h(3) * 2.0) as u8), foot + vec2(0.0, r * 0.012), turn * r * 0.15, if h(4) < 0.5 { -1.0 } else { 1.0 }, [t.house[0], t.house[1], t.land[7]], 0.5, show);
                }
            }
        }
        between(pen, last, 0.0);
    }
}
