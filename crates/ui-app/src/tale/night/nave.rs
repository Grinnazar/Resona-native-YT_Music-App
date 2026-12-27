//! Inside of the church: columns, a painted vault, coloured windows and the great organ.

use super::shapes::{bar, ring, Wrap};
use super::skins::Look;
use super::solid::{v3, Mesh, Painter, Place, Skin, Turn, V3};
use crate::progress_bar::scene::rng::{noise1, smoothstep, Spring};

const TAU: f32 = std::f32::consts::TAU;

/// One pair of columns to the next.
pub const BAY: f32 = 4.5;
pub const BAYS: usize = 6;
/// Middle of the columns, and the outer walls.
const COLUMN: f32 = 3.1;
const WALL: f32 = 5.6;
/// Where the vault begins, and its ridge.
const SPRING: f32 = 6.4;
const RIDGE: f32 = 10.2;
/// Steps of the choir, front of the organ, and the wall behind it.
pub const CHOIR: f32 = 20.4;
pub const ORGAN: f32 = 24.4;
const END: f32 = BAY * BAYS as f32 + 0.6;
/// Height of the choir's floor.
pub const HIGH: f32 = 0.36;
pub const PIPES: usize = 32;
pub const ROSE: V3 = v3(0.0, 7.95, END - 0.12);
/// The two windows of a bay, seen from its middle.
pub const LANCETS: [f32; 2] = [-0.82, 0.82];

pub struct Nave {
    column: Mesh,
    walls: Mesh,
    vault: Mesh,
    ribs: Mesh,
    window: Mesh,
    end: Mesh,
    gable: Mesh,
    front: Mesh,
    rose: Mesh,
    pew: Mesh,
    stand: Mesh,
    crown: Mesh,
    choir: Mesh,
    organ: Mesh,
    pipe: Mesh,
    banner: Mesh,
}

/// How everything in it moves right now.
#[derive(Debug, Clone, Default)]
pub struct Sway {
    pub time: f32,
    /// Heights of the pipes.
    pub pipes: Vec<Spring>,
    pub rose: f32,
    /// How far the chandeliers hang to the side.
    pub swing: [Spring; 2],
    /// The vault dissolves and shows the sky.
    pub open: f32,
    /// Colour of the light behind the windows.
    pub glass: [f32; 3],
    /// Brightness of the rose window and of the stars on the vault.
    pub shine: f32,
    pub stars: f32,
}

/// Flat piece seen by somebody who stands in front of it: its upper left corner, the way to the
/// right and down. In small parts, so light can fall on it.
pub(super) fn panel(m: &mut Mesh, at: V3, right: V3, down: V3, parts: [usize; 2], skin: Look, scale: f32) {
    let n = -right.cross(down).unit();
    let (w, h) = (right.len() * scale, down.len() * scale);
    let row = parts[0] as u32 + 1;
    let base = m.corners.len() as u32;
    for j in 0..=parts[1] {
        for i in 0..=parts[0] {
            let (u, v) = (i as f32 / parts[0] as f32, j as f32 / parts[1] as f32);
            m.corner(at + right * u + down * v, n, [u * w, v * h]);
        }
    }
    for j in 0..parts[1] as u32 {
        for i in 0..parts[0] as u32 {
            let a = base + j * row + i;
            m.faces.push(([a, a + 1, a + row + 1], skin as usize));
            m.faces.push(([a, a + row + 1, a + row], skin as usize));
        }
    }
}

/// The vault from its foot (0) to the ridge (1), for the right half.
fn arch(t: f32) -> (f32, f32) {
    // Part of a big circle: steep at the foot, pointed at the top.
    let a = t * 1.12;
    (COLUMN * (1.0 - (1.0 - a.cos()) / (1.0 - 1.12f32.cos())), SPRING + (RIDGE - SPRING) * a.sin() / 1.12f32.sin())
}

/// Round window, or its frame, that looks to the front (-z).
fn disc(m: &mut Mesh, r: f32, skin: Look, half: f32) {
    let n = v3(0.0, 0.0, -1.0);
    let mid = m.corner(V3::ZERO, n, [half, half]);
    let first = m.corners.len() as u32;
    for i in 0..=24 {
        let (s, c) = (i as f32 / 24.0 * TAU).sin_cos();
        m.corner(v3(s * r, c * r, 0.0), n, [half + s * (half - 0.5), half - c * (half - 0.5)]);
    }
    for i in 0..24 {
        m.faces.push(([mid, first + i, first + i + 1], skin as usize));
    }
}

/// Height, width and place of a pipe: high towers outside and in the middle, slopes between them.
pub fn pipe(i: usize) -> (V3, f32, f32) {
    let u = (i as f32 + 0.5) / PIPES as f32 * 2.0 - 1.0;
    let a = u.abs();
    let tower = (1.0 - ((a - 0.86) / 0.15).powi(2)).max(0.0);
    let mid = (1.0 - (a / 0.22).powi(2)).max(0.0);
    let slope = 1.35 + 0.95 * (1.0 - ((a - 0.50) / 0.34).abs()).max(0.0);
    let tall = slope + 1.85 * tower.sqrt() + 0.75 * mid.sqrt();
    let round = 0.34 * tower + 0.42 * mid;
    (v3(u * 2.95, 2.62, ORGAN - 0.10 - round), tall, 0.070 + 0.022 * tower + 0.014 * mid)
}

impl Nave {
    pub fn new() -> Self {
        let mut column = Mesh::default();
        let q = |y: f32, r: f32| ring(y, r, r, 0.0);
        column.block(V3::ZERO, v3(0.48, 0.30, 0.48), Look::Hewn, 40.0);
        column.tube(&[q(5.35, 0.50), q(5.15, 0.44), q(4.92, 0.29), q(4.84, 0.33), q(4.76, 0.28), q(3.2, 0.27), q(1.7, 0.27), q(0.52, 0.28), q(0.42, 0.36), q(0.30, 0.40)], 8, Wrap::new(Look::Hewn, 96.0, 0.0, 200.0), 0.0);
        column.block(v3(0.0, 5.35, 0.0), v3(0.52, 0.16, 0.52), Look::Hewn, 40.0);

        // Walls, side roofs and pointed arches between the columns.
        let mut walls = Mesh::default();
        let mut window = Mesh::default();
        for s in [-1.0f32, 1.0] {
            let along = v3(0.0, 0.0, BAY) * -s;
            let from = if s > 0.0 { BAY } else { 0.0 };
            panel(&mut walls, v3(WALL * s, 5.0, from), along, v3(0.0, -5.0, 0.0), [4, 4], Look::Brick, 20.0);
            panel(&mut walls, v3(COLUMN * s, 5.9, from), along, v3((WALL - COLUMN) * s, -0.9, 0.0), [3, 2], Look::Stars, 20.0);
            // Two high windows and a small rose above them.
            let x = (WALL - 0.04) * s;
            for mid in LANCETS {
                let (l, r) = (BAY * 0.5 + mid + 0.62 * s, BAY * 0.5 + mid - 0.62 * s);
                window.quad([v3(x, 3.95, l), v3(x, 3.95, r), v3(x, 1.05, r), v3(x, 1.05, l)], [[0.0, 0.0], [32.0, 0.0], [32.0, 63.9], [0.0, 63.9]], Look::Lancet as usize);
            }
            let mut eye = Mesh::default();
            disc(&mut eye, 0.52, Look::Rose, 32.0);
            window.join(&eye, &Place::new(v3(x, 4.36, BAY * 0.5), Turn::yaw(s * std::f32::consts::FRAC_PI_2)));
            for i in 0..3 {
                // Reliefs under the windows.
                walls.block(v3(x, 0.10, BAY * (i as f32 + 0.5) / 3.0), v3(0.06, 0.74, 0.60), Look::Knots, 40.0);
            }
            let n = 8;
            let bow = |i: usize| {
                let u = i as f32 / n as f32 * 2.0 - 1.0;
                v3(COLUMN * s, 5.45 + 1.0 * (1.0 - u.abs().powf(1.9)).max(0.0).powf(0.62), BAY * 0.5 + u * (BAY * 0.5 - 0.42))
            };
            for i in 0..n {
                let (a, b) = (bow(i), bow(i + 1));
                let (a1, b1) = (v3(a.x, SPRING + 0.1, a.z), v3(b.x, SPRING + 0.1, b.z));
                let uv = |p: V3| [p.z * 20.0, -p.y * 20.0];
                walls.sheet([a1, b1, b, a], [uv(a1), uv(b1), uv(b), uv(a)], Look::Hewn);
            }
            let pts: Vec<V3> = (0..=n).map(bow).collect();
            bar(&mut walls, &pts, 0.09, Look::Hewn);
        }

        // The vault is painted like a sky.
        let mut vault = Mesh::default();
        let steps = 5;
        for s in [-1.0f32, 1.0] {
            for i in 0..steps {
                let (a, b) = (arch(i as f32 / steps as f32), arch((i + 1) as f32 / steps as f32));
                let (hi, lo) = (v3(b.0 * s, b.1, 0.0), v3(a.0 * s, a.1, 0.0));
                let from = if s > 0.0 { BAY } else { 0.0 };
                panel(&mut vault, hi + v3(0.0, 0.0, from), v3(0.0, 0.0, BAY) * -s, lo - hi, [3, 1], Look::Stars, 24.0);
            }
        }
        let mut ribs = Mesh::default();
        let across: Vec<V3> = (-6..=6i32).map(|i| { let (x, y) = arch(1.0 - i.abs() as f32 / 6.0); v3(x * (i.signum() as f32), y - 0.06, 0.0) }).collect();
        bar(&mut ribs, &across, 0.13, Look::Hewn);
        for s in [-1.0f32, 1.0] {
            let pts: Vec<V3> = across.iter().map(|p| v3(p.x * s, p.y, BAY * 0.5 + p.x / COLUMN * BAY * 0.5)).collect();
            bar(&mut ribs, &pts, 0.075, Look::Hewn);
        }

        // Wall behind the organ and the one with the portal.
        let mut end = Mesh::default();
        panel(&mut end, v3(-WALL, 5.4, END), v3(2.0 * WALL, 0.0, 0.0), v3(0.0, -5.4, 0.0), [6, 3], Look::Brick, 20.0);
        let mut gable = Mesh::default();
        panel(&mut gable, v3(-WALL, RIDGE + 0.2, END), v3(2.0 * WALL, 0.0, 0.0), v3(0.0, -RIDGE + 5.2, 0.0), [6, 4], Look::Brick, 20.0);
        let mut front = Mesh::default();
        panel(&mut front, v3(WALL, RIDGE, -0.4), v3(-2.0 * WALL, 0.0, 0.0), v3(0.0, -RIDGE, 0.0), [6, 6], Look::Brick, 20.0);
        front.quad([v3(1.6, 4.6, -0.36), v3(-1.6, 4.6, -0.36), v3(-1.6, 0.0, -0.36), v3(1.6, 0.0, -0.36)], [[0.0, 0.0], [64.0, 0.0], [64.0, 95.9], [0.0, 95.9]], Look::Portal as usize);
        let mut rose = Mesh::default();
        disc(&mut rose, 2.05, Look::Rose, 32.0);

        let mut pew = Mesh::default();
        pew.block(v3(0.0, 0.42, 0.0), v3(0.68, 0.06, 0.20), Look::Wood, 40.0);
        pew.block(v3(0.0, 0.42, 0.22), v3(0.68, 0.52, 0.03), Look::Wood, 40.0);
        for x in [-0.70f32, 0.70] {
            pew.block(v3(x, 0.0, 0.02), v3(0.04, 0.98, 0.26), Look::Wood, 40.0);
        }

        let mut stand = Mesh::default();
        stand.tube(&[q(1.24, 0.15), q(1.20, 0.03), q(0.62, 0.05), q(0.58, 0.025), q(0.10, 0.03), q(0.0, 0.19)], 6, Wrap::new(Look::Iron, 24.0, 0.0, 50.0), 0.0);
        stand.lid(&q(1.24, 0.15), 6, true, Look::Iron, [8.0, 8.0], 30.0);

        // Chandelier: hangs from the origin.
        let mut crown = Mesh::default();
        let hoop: Vec<V3> = (0..=14).map(|i| { let (s, c) = (i as f32 / 14.0 * TAU).sin_cos(); v3(s * 0.95, -3.9, c * 0.95) }).collect();
        bar(&mut crown, &hoop, 0.045, Look::Iron);
        for i in 0..5 {
            let (s, c) = (i as f32 / 5.0 * TAU).sin_cos();
            bar(&mut crown, &[v3(0.0, -2.9, 0.0), v3(s * 0.95, -3.9, c * 0.95)], 0.018, Look::Iron);
        }
        bar(&mut crown, &[V3::ZERO, v3(0.0, -2.9, 0.0)], 0.02, Look::Iron);

        let mut choir = Mesh::default();
        for i in 0..3 {
            let k = i as f32;
            choir.block(v3(0.0, 0.0, CHOIR + 0.45 * k + 3.6), v3(WALL, HIGH / 3.0 * (k + 1.0), 3.6), Look::Stone, 24.0);
        }
        // Case, music desk and keys of the organ.
        let mut organ = Mesh::default();
        let z = ORGAN + 0.6;
        organ.block(v3(0.0, HIGH, z), v3(3.15, 2.2, 0.75), Look::Wood, 24.0);
        organ.block(v3(0.0, HIGH + 2.2, z - 0.06), v3(3.30, 0.10, 0.90), Look::Gold, 24.0);
        for x in [-2.6f32, 0.0, 2.6] {
            organ.block(v3(x, HIGH, z - 0.20), v3(0.55, 2.24, 0.80), Look::Wood, 24.0);
            organ.block(v3(x, HIGH + 2.2, z - 0.42), v3(0.62, 0.12, 0.62), Look::Gold, 24.0);
            organ.block(v3(x, HIGH + 1.0, z - 1.02), v3(0.40, 0.90, 0.03), Look::Knots, 40.0);
        }
        for x in [-1.3f32, 1.3] {
            organ.block(v3(x, HIGH + 0.5, z - 0.77), v3(0.48, 1.35, 0.03), Look::Knots, 40.0);
        }
        organ.block(v3(0.0, HIGH, ORGAN - 0.95), v3(0.82, 0.82, 0.34), Look::Wood, 40.0);
        for i in 0..3 {
            // Three rows of keys, one behind the other.
            let (y, z) = (HIGH + 0.80 + 0.075 * i as f32, ORGAN - 1.20 + 0.16 * i as f32);
            organ.block(v3(0.0, y, z + 0.10), v3(0.74, 0.035, 0.10), Look::Wood, 40.0);
            organ.quad([v3(-0.70, y + 0.040, z + 0.19), v3(0.70, y + 0.040, z + 0.19), v3(0.70, y + 0.038, z), v3(-0.70, y + 0.038, z)], [[0.0, 0.0], [63.9, 0.0], [63.9, 7.9], [0.0, 7.9]], Look::Keys as usize);
        }
        organ.block(v3(0.0, HIGH, ORGAN - 1.68), v3(0.62, 0.46, 0.17), Look::Wood, 40.0);

        // One metre of pipe with a mouth at its foot.
        let mut pipe = Mesh::default();
        pipe.tube(&[q(1.0, 1.0), q(0.5, 1.0), q(0.14, 1.0), q(0.0, 0.22)], 6, Wrap::new(Look::Pipe, 32.0, 0.0, 112.0), 0.0);
        for c in &mut pipe.corners {
            // The seam is behind.
            c.uv[0] = c.uv[0].clamp(0.0, 31.9);
        }

        let mut banner = Mesh::default();
        for i in 0..5 {
            let (a, b) = (-0.55 * i as f32, -0.55 * (i + 1) as f32);
            let v = |y: f32| -y / 2.75 * 127.0;
            banner.sheet([v3(-0.33, a, 0.0), v3(0.33, a, 0.0), v3(0.33, b, 0.0), v3(-0.33, b, 0.0)], [[0.0, v(a)], [63.9, v(a)], [63.9, v(b)], [0.0, v(b)]], Look::Carpet);
        }
        Self { column, walls, vault, ribs, window, end, gable, front, rose, pew, stand, crown, choir, organ, pipe, banner }
    }

    /// Where the pews stand.
    pub fn pews() -> impl Iterator<Item = V3> {
        (0..9).flat_map(|i| [-1.95f32, 1.95].map(|x| v3(x, 0.0, 4.2 + 1.7 * i as f32)))
    }

    /// Where the candles stand beside the way.
    pub fn stands() -> impl Iterator<Item = V3> {
        (0..5).flat_map(|i| [-1.16f32, 1.16].map(|x| v3(x, 0.0, 3.3 + 3.4 * i as f32))).chain([v3(-1.9, HIGH, 22.6), v3(1.9, HIGH, 22.6)])
    }

    /// Is there room for a camera at `eye`, and a free line to `to`?
    pub fn clear(eye: V3, to: V3) -> bool {
        let inside = eye.x.abs() < 4.7 && eye.z > 0.2 && eye.z < ORGAN - 1.0 && eye.y < SPRING + 1.6;
        let low = eye.y < 1.35 && (1.0..2.9).contains(&eye.x.abs()) && (3.6..18.4).contains(&eye.z);
        let d = (to - eye).flat();
        let l2 = d.dot(d).max(0.01);
        let column = (0..=BAYS).any(|i| {
            [-COLUMN, COLUMN].iter().any(|x| {
                let q = (v3(*x, 0.0, i as f32 * BAY) - eye).flat();
                let k = q.dot(d) / l2;
                q.len() < 0.9 || (0.0..0.95).contains(&k) && (q - d * k).len() < 0.62
            })
        });
        inside && !low && !column
    }

    /// Middle of a chandelier's ring.
    pub fn crown_at(i: usize, s: &Sway) -> V3 {
        let a = s.swing[i].x;
        v3(a.sin() * 3.9, RIDGE - 0.2 - 3.9 * a.cos(), 7.6 + 8.6 * i as f32)
    }

    pub fn draw(&self, p: &mut Painter, skins: &[Skin], s: &Sway, level: &dyn Fn(usize) -> f32) {
        let whole = p.solid;
        let at = |z: f32| Place::new(v3(0.0, 0.0, z), Turn::NONE);
        let left = 1.0 - s.open;
        for i in 0..BAYS {
            let z = i as f32 * BAY;
            for x in [-COLUMN, COLUMN] {
                p.mesh(&self.column, &Place::new(v3(x, 0.0, z), Turn::NONE), skins);
            }
            p.mesh(&self.walls, &at(z), skins);
            p.glow = 0.34 + 1.10 * level(i * 2 + 1) + 0.4 * s.shine * s.open;
            let tint = p.tint;
            p.tint = s.glass;
            p.mesh(&self.window, &at(z), skins);
            p.tint = tint;
            p.glow = 1.0;
            if left > 0.02 {
                // It opens above the organ first.
                let here = smoothstep(0.0, 0.5, left * 1.5 - 0.5 * i as f32 / BAYS as f32);
                p.solid = here.min(whole);
                p.glow = 0.35 + 1.0 * s.stars * (0.6 + 0.8 * level(i * 3));
                p.mesh(&self.vault, &at(z), skins);
                p.glow = 1.0;
                p.solid = whole;
            }
            p.mesh(&self.ribs, &at(z), skins);
            // Banners between the columns.
            if i > 0 {
                for side in [-1.0f32, 1.0] {
                    let sway = 0.10 * noise1(s.time * 0.9 + i as f32 * 3.0 + side) + 0.22 * (level(i + 9) - 0.3).max(0.0);
                    let turn = Turn::yaw(side * std::f32::consts::FRAC_PI_2);
                    p.mesh_with(&self.banner, &Place::new(v3((COLUMN - 0.56) * side, 4.7, z), turn), skins, |q| v3(q.x, q.y, q.z - sway * q.y * q.y * 0.16));
                }
            }
        }
        for x in [-COLUMN, COLUMN] {
            p.mesh(&self.column, &Place::new(v3(x, 0.0, BAYS as f32 * BAY), Turn::NONE), skins);
        }
        p.mesh(&self.end, &at(0.0), skins);
        if left > 0.02 {
            p.solid = left.min(whole);
            p.mesh(&self.gable, &at(0.0), skins);
            p.solid = whole;
        }
        p.mesh(&self.front, &at(0.0), skins);
        p.glow = 0.35 + 1.1 * s.shine;
        // Without its wall the rose hangs free among the stars.
        p.mesh(&self.rose, &Place::sized(ROSE + V3::UP * (0.7 * s.open), Turn::roll(s.rose), 1.0 + 0.25 * s.open), skins);
        p.glow = 1.0;
        for q in Self::pews() {
            p.mesh(&self.pew, &Place::new(q, Turn::NONE), skins);
        }
        for q in Self::stands() {
            p.mesh(&self.stand, &Place::new(q, Turn::NONE), skins);
        }
        p.mesh(&self.choir, &at(0.0), skins);
        p.mesh(&self.organ, &at(0.0), skins);
        for (i, h) in s.pipes.iter().enumerate() {
            let (foot, tall, r) = pipe(i);
            let mut place = Place::new(foot, Turn::yaw(std::f32::consts::PI));
            place.size = v3(r, (tall + h.x).max(0.3), r);
            p.mesh(&self.pipe, &place, skins);
        }
        for (i, swing) in s.swing.iter().enumerate() {
            let hook = v3(0.0, RIDGE - 0.2, 7.6 + 8.6 * i as f32);
            p.mesh(&self.crown, &Place::new(hook, Turn::roll(swing.x)), skins);
        }
    }
}
