//! Builds everything that stands in the graveyard out of a few triangles.

use egui::Vec2;

use super::skins::Look;
use super::solid::{v3, Mesh, Painter, Place, Skin, Turn, V3};
use crate::progress_bar::scene::rng::Rng;

/// One ring of a tube: its middle, how it is turned, and half its width and depth.
#[derive(Debug, Clone, Copy)]
pub struct Ring {
    pub at: V3,
    pub turn: Turn,
    pub rx: f32,
    pub rz: f32,
}

pub fn ring(y: f32, rx: f32, rz: f32, z: f32) -> Ring {
    Ring { at: v3(0.0, y, z), turn: Turn::NONE, rx, rz }
}

/// How a texture is wrapped around a tube.
#[derive(Debug, Clone, Copy)]
pub struct Wrap {
    pub skin: usize,
    /// Pixels once around, first and last row.
    pub around: f32,
    pub from: f32,
    pub to: f32,
}

impl Wrap {
    pub fn new(skin: Look, around: f32, from: f32, to: f32) -> Self {
        Self { skin: skin as usize, around, from, to }
    }
}

impl Mesh {
    /// Tube through rings, given from top to bottom. The seam is at the back, the middle of the
    /// texture in front (z). `open` leaves out this half angle in front; both sides are then drawn.
    pub fn tube(&mut self, rings: &[Ring], sides: usize, wrap: Wrap, open: f32) {
        let base = self.corners.len() as u32;
        let way: Vec<f32> = rings
            .iter()
            .scan((rings[0].at, 0.0), |(last, sum), r| {
                *sum += (r.at - *last).len();
                *last = r.at;
                Some(*sum)
            })
            .collect();
        let last = way[way.len() - 1].max(1e-4);
        for (i, r) in rings.iter().enumerate() {
            let (a, b) = (rings[i.saturating_sub(1)], rings[(i + 1).min(rings.len() - 1)]);
            // Cones face up or down a little.
            let slope = ((b.rx + b.rz) - (a.rx + a.rz)) * 0.5 / (a.at - b.at).len().max(1e-3);
            for j in 0..=sides {
                let t = j as f32 / sides as f32;
                let angle = (t - 0.5) * std::f32::consts::TAU;
                let (s, c) = angle.sin_cos();
                let n = r.turn.of(v3(s / r.rx.max(1e-3) * r.rx.max(r.rz), slope, c / r.rz.max(1e-3) * r.rx.max(r.rz))).unit();
                let at = r.at + r.turn.of(v3(s * r.rx, 0.0, c * r.rz));
                self.corner(at, n, [wrap.around * (1.0 - t), wrap.from + (wrap.to - wrap.from) * way[i] / last]);
            }
        }
        let row = sides as u32 + 1;
        for i in 0..rings.len() as u32 - 1 {
            for j in 0..sides as u32 {
                let mid = ((j as f32 + 0.5) / sides as f32 - 0.5) * std::f32::consts::TAU;
                if open > 0.0 && mid.abs() < open {
                    continue;
                }
                let (a, b) = (base + i * row + j + 1, base + i * row + j);
                let (c, d) = (b + row, a + row);
                self.faces.push(([a, b, c], wrap.skin));
                self.faces.push(([a, c, d], wrap.skin));
                if open > 0.0 {
                    self.faces.push(([a, c, b], wrap.skin));
                    self.faces.push(([a, d, c], wrap.skin));
                }
            }
        }
    }

    /// Closes the end of a tube.
    pub fn lid(&mut self, r: &Ring, sides: usize, up: bool, skin: Look, uv: [f32; 2], scale: f32) {
        let n = r.turn.y * if up { 1.0 } else { -1.0 };
        let mid = self.corner(r.at, n, uv);
        let first = self.corners.len() as u32;
        for j in 0..=sides {
            let a = j as f32 / sides as f32 * std::f32::consts::TAU;
            let (s, c) = a.sin_cos();
            self.corner(r.at + r.turn.of(v3(s * r.rx, 0.0, c * r.rz)), n, [uv[0] + s * r.rx * scale, uv[1] + c * r.rz * scale]);
        }
        for j in 0..sides as u32 {
            self.faces.push((if up { [mid, first + j, first + j + 1] } else { [mid, first + j + 1, first + j] }, skin as usize));
        }
    }

    /// Box: middle of its floor, half sizes in x and z, height. Texture in pixels per metre.
    pub fn block(&mut self, at: V3, half: V3, skin: Look, scale: f32) {
        self.block_with(&Place::new(at, Turn::NONE), half, [skin, skin, skin], scale);
    }

    /// `half.y` is the whole height. Textures: front and back, sides, top.
    pub fn block_with(&mut self, at: &Place, half: V3, skins: [Look; 3], scale: f32) {
        let V3 { x, y, z } = half;
        let p = |sx: f32, sy: f32, sz: f32| at.of(v3(x * sx, y * sy, z * sz));
        let off = [(at.at.x * 7.3 + at.at.z * 3.1).rem_euclid(1.0) * 40.0, 0.0];
        let uv = |w: f32, h: f32| [[off[0], 0.0], [off[0] + w * scale, 0.0], [off[0] + w * scale, h * scale], [off[0], h * scale]];
        // Front (-z), back, right, left, top.
        self.quad([p(-1.0, 1.0, -1.0), p(1.0, 1.0, -1.0), p(1.0, 0.0, -1.0), p(-1.0, 0.0, -1.0)], uv(2.0 * x, y), skins[0] as usize);
        self.quad([p(1.0, 1.0, 1.0), p(-1.0, 1.0, 1.0), p(-1.0, 0.0, 1.0), p(1.0, 0.0, 1.0)], uv(2.0 * x, y), skins[0] as usize);
        self.quad([p(1.0, 1.0, -1.0), p(1.0, 1.0, 1.0), p(1.0, 0.0, 1.0), p(1.0, 0.0, -1.0)], uv(2.0 * z, y), skins[1] as usize);
        self.quad([p(-1.0, 1.0, 1.0), p(-1.0, 1.0, -1.0), p(-1.0, 0.0, -1.0), p(-1.0, 0.0, 1.0)], uv(2.0 * z, y), skins[1] as usize);
        self.quad([p(-1.0, 1.0, 1.0), p(1.0, 1.0, 1.0), p(1.0, 1.0, -1.0), p(-1.0, 1.0, -1.0)], uv(2.0 * x, 2.0 * z), skins[2] as usize);
    }

    /// Convex outline (clockwise from the front, which is -z), pulled out to a depth. The front
    /// shows the picture between `lo` and `hi`.
    #[allow(clippy::too_many_arguments)]
    pub fn slab(&mut self, outline: &[Vec2], depth: f32, front: Look, lo: Vec2, hi: Vec2, size: [f32; 2], side: Look, scale: f32) {
        let uv = |p: Vec2| [(p.x - lo.x) / (hi.x - lo.x) * size[0], (hi.y - p.y) / (hi.y - lo.y) * size[1]];
        let n = outline.len();
        for i in 1..n - 1 {
            let (a, b, c) = (outline[0], outline[i], outline[i + 1]);
            let f = |p: Vec2| v3(p.x, p.y, -depth * 0.5);
            let r = |p: Vec2| v3(p.x, p.y, depth * 0.5);
            self.tri([f(a), f(b), f(c)], [uv(a), uv(b), uv(c)], front as usize);
            self.tri([r(a), r(c), r(b)], [uv(a), uv(c), uv(b)], side as usize);
        }
        for i in 0..n {
            let (a, b) = (outline[i], outline[(i + 1) % n]);
            let l = (b - a).length();
            // Seen from outside: from the front edge to the back edge.
            self.quad(
                [v3(a.x, a.y, depth * 0.5), v3(b.x, b.y, depth * 0.5), v3(b.x, b.y, -depth * 0.5), v3(a.x, a.y, -depth * 0.5)],
                [[0.0, 0.0], [l * scale, 0.0], [l * scale, depth * scale], [0.0, depth * scale]],
                side as usize,
            );
        }
    }

    /// Sheet that can be seen from both sides: corners clockwise from the front.
    pub fn sheet(&mut self, p: [V3; 4], uv: [[f32; 2]; 4], skin: Look) {
        self.quad(p, uv, skin as usize);
        self.quad([p[1], p[0], p[3], p[2]], [uv[1], uv[0], uv[3], uv[2]], skin as usize);
    }
}

/// Round stick from `a` to `b` with two radii, for things that change their place every frame.
pub fn rod(p: &mut Painter, a: V3, ra: f32, b: V3, rb: f32, skin: Look, skins: &[Skin]) {
    let y = (a - b).unit();
    let side = if y.y.abs() > 0.9 { v3(0.0, 0.0, 1.0) } else { V3::UP };
    let turn = Turn::look((side - y * side.dot(y)).unit(), y);
    let mut m = Mesh::default();
    m.tube(&[Ring { at: V3::ZERO, turn, rx: ra, rz: ra }, Ring { at: b - a, turn, rx: rb, rz: rb }], 5, Wrap::new(skin, 16.0, 0.0, 14.0), 0.0);
    p.mesh(&m, &Place::new(a, Turn::NONE), skins);
}

/// Round bar through points.
pub fn bar(m: &mut Mesh, pts: &[V3], r: f32, skin: Look) {
    let n = pts.len();
    let rings: Vec<Ring> = (0..n)
        .map(|i| {
            let d = (pts[(i + 1).min(n - 1)] - pts[i.max(1) - 1]).unit();
            let side = if d.z.abs() > 0.8 { V3::UP } else { v3(0.0, 0.0, 1.0) };
            let z = (side - d * side.dot(d)).unit();
            Ring { at: pts[i], turn: Turn { x: (-d).cross(z), y: -d, z }, rx: r, rz: r }
        })
        .collect();
    m.tube(&rings, 5, Wrap::new(skin, 24.0, 0.0, 80.0), 0.0);
}

pub fn celtic() -> Mesh {
    let mut m = Mesh::default();
    m.block(V3::ZERO, v3(0.46, 0.20, 0.30), Look::Stone, 40.0);
    m.block(v3(0.0, 0.20, 0.0), v3(0.34, 0.34, 0.22), Look::Stone, 40.0);
    // The shaft gets a little narrower towards the top.
    let beam = |m: &mut Mesh, a: [f32; 4], b: [f32; 4], z: f32| {
        // a = x0, y, x1 at the top; b the same below: drawn as a slab.
        let o = [Vec2::new(a[0], a[1]), Vec2::new(a[2], a[3]), Vec2::new(b[2], b[3]), Vec2::new(b[0], b[1])];
        m.slab(&o, z, Look::Knots, Vec2::new(-0.2, 0.5), Vec2::new(0.2, 2.1), [32.0, 128.0], Look::Stone, 40.0);
    };
    beam(&mut m, [-0.115, 2.10, 0.115, 2.10], [-0.16, 0.54, 0.16, 0.54], 0.18);
    // Arms get wider at their ends.
    for s in [-1.0f32, 1.0] {
        let o = if s > 0.0 {
            [Vec2::new(0.09, 1.70), Vec2::new(0.52, 1.75), Vec2::new(0.52, 1.45), Vec2::new(0.09, 1.50)]
        } else {
            [Vec2::new(-0.52, 1.75), Vec2::new(-0.09, 1.70), Vec2::new(-0.09, 1.50), Vec2::new(-0.52, 1.45)]
        };
        m.slab(&o, 0.18, Look::Stone, Vec2::new(-0.6, 1.0), Vec2::new(0.6, 2.2), [64.0, 64.0], Look::Stone, 40.0);
    }
    // The ring.
    let (mid, r0, r1) = (Vec2::new(0.0, 1.60), 0.27, 0.37);
    let n = 12;
    for i in 0..n {
        let at = |k: i32, r: f32| {
            let a = std::f32::consts::TAU * k as f32 / n as f32 + 0.26;
            mid + Vec2::new(a.sin(), a.cos()) * r
        };
        let o = [at(i, r1), at(i + 1, r1), at(i + 1, r0), at(i, r0)];
        m.slab(&o, 0.10, Look::Stone, Vec2::new(-0.6, 1.0), Vec2::new(0.6, 2.2), [64.0, 64.0], Look::Stone, 40.0);
    }
    m
}

pub fn cross() -> Mesh {
    let mut m = Mesh::default();
    m.block(V3::ZERO, v3(0.30, 0.18, 0.22), Look::Stone, 40.0);
    m.block(v3(0.0, 0.18, 0.0), v3(0.09, 1.16, 0.08), Look::Stone, 40.0);
    m.block(v3(0.0, 0.84, 0.0), v3(0.34, 0.18, 0.075), Look::Stone, 40.0);
    m
}

/// Head stones: round, pointed or with shoulders. `face` is which inscription it shows.
pub fn stone(kind: usize, face: Look) -> Mesh {
    let mut m = Mesh::default();
    let (w, h) = [(0.34, 1.0), (0.32, 1.16), (0.40, 0.86), (0.28, 0.72)][kind % 4];
    let v = Vec2::new;
    let mut o = vec![];
    match kind % 4 {
        0 => {
            for i in 0..=6 {
                let a = std::f32::consts::PI * i as f32 / 6.0;
                o.push(v(-w * a.cos(), h - w + w * a.sin()));
            }
        }
        1 => o.extend([v(-w, h * 0.70), v(-w * 0.62, h * 0.90), v(0.0, h), v(w * 0.62, h * 0.90), v(w, h * 0.70)]),
        2 => o.extend([v(-w, h * 0.82), v(-w * 0.72, h * 0.82), v(-w * 0.52, h * 0.95), v(0.0, h), v(w * 0.52, h * 0.95), v(w * 0.72, h * 0.82), v(w, h * 0.82)]),
        _ => o.extend([v(-w, h), v(w, h * 0.96)]),
    }
    o.push(v(w, 0.0));
    o.push(v(-w, 0.0));
    // A fan needs a corner that sees all others: the lower left one does.
    o.rotate_right(1);
    m.slab(&o, 0.15, face, v(-w, 0.0), v(w, h), [32.0, 48.0], Look::Stone, 40.0);
    if kind.is_multiple_of(2) {
        m.block(V3::ZERO, v3(w + 0.10, 0.12, 0.17), Look::Stone, 40.0);
    }
    m
}

pub fn obelisk() -> Mesh {
    let mut m = Mesh::default();
    m.block(V3::ZERO, v3(0.42, 0.28, 0.42), Look::Stone, 40.0);
    m.block(v3(0.0, 0.28, 0.0), v3(0.32, 0.44, 0.32), Look::Stone, 40.0);
    let r = |y: f32, s: f32| Ring { at: v3(0.0, y, 0.0), turn: Turn::yaw(std::f32::consts::FRAC_PI_4), rx: s, rz: s };
    m.tube(&[r(2.62, 0.004), r(2.40, 0.19), r(0.72, 0.31)], 4, Wrap::new(Look::Stone, 64.0, 0.0, 64.0), 0.0);
    m
}

/// Stone coffin on a step.
pub fn tomb() -> Mesh {
    let mut m = Mesh::default();
    m.block(V3::ZERO, v3(0.70, 0.14, 1.30), Look::Stone, 40.0);
    m.block(v3(0.0, 0.14, 0.0), v3(0.52, 0.52, 1.10), Look::Knots, 40.0);
    m.block(v3(0.0, 0.66, 0.0), v3(0.62, 0.13, 1.20), Look::Stone, 40.0);
    m
}

pub fn iron_fence() -> Mesh {
    let mut m = Mesh::default();
    m.sheet([v3(-1.0, 1.7, 0.0), v3(1.0, 1.7, 0.0), v3(1.0, 0.0, 0.0), v3(-1.0, 0.0, 0.0)], [[0.0, 0.0], [64.0, 0.0], [64.0, 63.9], [0.0, 63.9]], Look::Fence);
    m
}

/// One wing of the gate, hinged at x = 0.
pub fn gate_wing() -> Mesh {
    let mut m = Mesh::default();
    m.sheet([v3(0.0, 3.1, 0.0), v3(1.55, 3.1, 0.0), v3(1.55, 0.04, 0.0), v3(0.0, 0.04, 0.0)], [[0.0, 0.0], [64.0, 0.0], [64.0, 127.9], [0.0, 127.9]], Look::Gate);
    m
}

/// The two pillars of the gate and the iron arch between them.
pub fn gate_frame() -> Mesh {
    let mut m = Mesh::default();
    for s in [-1.0f32, 1.0] {
        let x = 2.0 * s;
        m.block(v3(x, 0.0, 0.0), v3(0.42, 0.30, 0.42), Look::Brick, 40.0);
        m.block(v3(x, 0.30, 0.0), v3(0.34, 2.70, 0.34), Look::Brick, 40.0);
        m.block(v3(x, 3.0, 0.0), v3(0.44, 0.16, 0.44), Look::Stone, 40.0);
        let r = |y: f32, s: f32| Ring { at: v3(x, y, 0.0), turn: Turn::yaw(std::f32::consts::FRAC_PI_4), rx: s, rz: s };
        m.tube(&[r(3.52, 0.02), r(3.16, 0.52)], 4, Wrap::new(Look::Stone, 64.0, 0.0, 24.0), 0.0);
        let b = |y: f32, s: f32| Ring { at: v3(x, y, 0.0), turn: Turn::NONE, rx: s, rz: s };
        m.tube(&[b(3.92, 0.02), b(3.84, 0.13), b(3.70, 0.17), b(3.56, 0.12), b(3.48, 0.06)], 7, Wrap::new(Look::Stone, 48.0, 0.0, 32.0), 0.0);
    }
    m.sheet([v3(-1.72, 4.75, 0.0), v3(1.72, 4.75, 0.0), v3(1.72, 3.05, 0.0), v3(-1.72, 3.05, 0.0)], [[0.0, 0.0], [128.0, 0.0], [128.0, 63.9], [0.0, 63.9]], Look::Arch);
    m
}

/// Street lamp of the graveyard.
pub fn lamp_post() -> Mesh {
    let mut m = Mesh::default();
    let r = |y: f32, s: f32| ring(y, s, s, 0.0);
    m.tube(&[r(2.7, 0.03), r(0.7, 0.045), r(0.55, 0.10), r(0.0, 0.14)], 5, Wrap::new(Look::Iron, 16.0, 0.0, 60.0), 0.0);
    m.tube(&[r(3.16, 0.10), r(2.76, 0.07)], 4, Wrap::new(Look::Glass, 32.0, 0.0, 15.9), 0.0);
    m.tube(&[r(3.42, 0.01), r(3.24, 0.09), r(3.16, 0.16)], 4, Wrap::new(Look::Iron, 16.0, 0.0, 16.0), 0.0);
    m
}

/// The church: tower with a rose window and a portal, nave, roofs and buttresses. The front is -z.
/// Its windows are pieces of their own, so they can light up one after the other: the rose first,
/// then the pairs along the nave.
pub fn church() -> (Mesh, Vec<Mesh>) {
    let mut m = Mesh::default();
    let mut windows = Vec::new();
    let s = 16.0;
    // Tower.
    m.block(V3::ZERO, v3(2.6, 12.0, 2.6), Look::Brick, s);
    m.block(v3(0.0, 5.75, 0.0), v3(2.72, 0.22, 2.72), Look::Stone, s);
    m.block(v3(0.0, 12.0, 0.0), v3(2.85, 0.45, 2.85), Look::Stone, s);
    // Gables with a steep roof on top.
    let r = |y: f32, k: f32| Ring { at: v3(0.0, y, 0.0), turn: Turn::yaw(std::f32::consts::FRAC_PI_4), rx: k, rz: k };
    m.tube(&[r(22.5, 0.02), r(17.0, 1.7), r(12.45, 3.75)], 4, Wrap::new(Look::Roof, 128.0, 0.0, 128.0), 0.0);
    for (x, z) in [(-2.5f32, -2.5f32), (2.5, -2.5), (-2.5, 2.5), (2.5, 2.5)] {
        let q = |y: f32, k: f32| Ring { at: v3(x, y, z), turn: Turn::yaw(std::f32::consts::FRAC_PI_4), rx: k, rz: k };
        m.block(v3(x, 12.0, z), v3(0.28, 1.5, 0.28), Look::Stone, s);
        m.tube(&[q(15.2, 0.01), q(13.5, 0.40)], 4, Wrap::new(Look::Stone, 32.0, 0.0, 32.0), 0.0);
        m.block(v3(x * 1.06, 0.0, z * 1.06), v3(0.42, 8.6, 0.42), Look::Brick, s);
    }
    m.block(v3(0.0, 22.3, 0.0), v3(0.06, 1.5, 0.06), Look::Iron, s);
    m.block(v3(0.0, 23.1, 0.0), v3(0.42, 0.12, 0.06), Look::Iron, s);
    // Windows and portal stand a hand's breadth in front of the wall.
    let card = |m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, uv: [f32; 2], skin: Look| {
        m.quad([v3(x - w, y + h, z), v3(x + w, y + h, z), v3(x + w, y, z), v3(x - w, y, z)], [[0.0, 0.0], [uv[0], 0.0], [uv[0], uv[1]], [0.0, uv[1]]], skin as usize);
    };
    let mut rose = Mesh::default();
    card(&mut rose, 0.0, 6.4, -2.76, 1.85, 3.7, [64.0, 63.9], Look::Rose);
    windows.push(rose);
    card(&mut m, 0.0, 0.0, -2.78, 1.6, 4.6, [64.0, 95.9], Look::Portal);
    for x in [-1.2f32, 1.2] {
        card(&mut m, x, 10.2, -2.66, 0.42, 1.6, [16.0, 47.9], Look::Louvre);
    }
    // Steps in front of the portal.
    for i in 0..3 {
        let k = 0.35 * i as f32;
        m.block(v3(0.0, 0.0, -2.9), v3(2.3 - k, 0.14 + 0.13 * i as f32, 1.3 - k), Look::Stone, 24.0);
    }
    // Nave.
    let (half, wall, top, z0, z1) = (4.6f32, 6.2f32, 11.0f32, 2.4f32, 21.0f32);
    for i in 0..5 {
        for sx in [-1.0f32, 1.0] {
            let x = half * sx;
            let z = z0 + 2.2 + 3.7 * i as f32;
            let (l, r) = if sx < 0.0 { (z + 0.8, z - 0.8) } else { (z - 0.8, z + 0.8) };
            let q = x + 0.05 * sx;
            let mut w = Mesh::default();
            w.quad([v3(q, 5.2, l), v3(q, 5.2, r), v3(q, 1.5, r), v3(q, 1.5, l)], [[0.0, 0.0], [32.0, 0.0], [32.0, 63.9], [0.0, 63.9]], Look::Lancet as usize);
            windows.push(w);
            m.block(v3(x + 0.35 * sx, 0.0, z + 1.85), v3(0.40, 5.0, 0.36), Look::Brick, s);
        }
    }
    for sx in [-1.0f32, 1.0] {
        let x = half * sx;
        let (a, b) = if sx < 0.0 { (z1, z0) } else { (z0, z1) };
        m.quad([v3(x, wall, a), v3(x, wall, b), v3(x, 0.0, b), v3(x, 0.0, a)], [[0.0, 0.0], [(z1 - z0) * s, 0.0], [(z1 - z0) * s, wall * s], [0.0, wall * s]], Look::Brick as usize);
        // Roof half.
        let e = x * 1.12;
        let low = wall - 0.5;
        m.quad([v3(0.0, top, a), v3(0.0, top, b), v3(e, low, b), v3(e, low, a)], [[0.0, 0.0], [(z1 - z0) * s, 0.0], [(z1 - z0) * s, 7.0 * s], [0.0, 7.0 * s]], Look::Roof as usize);
    }
    // Gable in front of the nave, left and right of the tower.
    for z in [z0, z1] {
        let front = z == z0;
        let p = [v3(-half, 0.0, z), v3(-half, wall, z), v3(0.0, top, z), v3(half, wall, z), v3(half, 0.0, z)];
        for i in 1..4 {
            let t = if front { [p[0], p[i], p[i + 1]] } else { [p[0], p[i + 1], p[i]] };
            m.tri(t, t.map(|q| [q.x * s, -q.y * s]), Look::Brick as usize);
        }
        if front {
            for x in [-3.6f32, 3.6] {
                let mut w = Mesh::default();
                card(&mut w, x, 1.6, z - 0.05, 0.62, 3.2, [32.0, 63.9], Look::Lancet);
                windows.push(w);
            }
        }
    }
    (m, windows)
}

/// Small house of the dead.
pub fn crypt() -> Mesh {
    let mut m = Mesh::default();
    m.block(V3::ZERO, v3(1.7, 0.25, 1.5), Look::Stone, 24.0);
    m.block(v3(0.0, 0.25, 0.2), v3(1.35, 2.3, 1.2), Look::Brick, 24.0);
    m.block(v3(0.0, 2.55, 0.0), v3(1.65, 0.22, 1.5), Look::Stone, 24.0);
    let (w, z) = (1.7, 1.55);
    m.quad([v3(-w, 2.77, -z), v3(0.0, 3.6, -z), v3(w, 2.77, -z), v3(0.0, 2.76, -z)], [[0.0, 40.0], [40.0, 0.0], [80.0, 40.0], [40.0, 40.0]], Look::Stone as usize);
    for s in [-1.0f32, 1.0] {
        let (a, b) = if s < 0.0 { (z, -z) } else { (-z, z) };
        m.quad([v3(0.0, 3.62, a), v3(0.0, 3.62, b), v3(w * s * 1.04, 2.74, b), v3(w * s * 1.04, 2.74, a)], [[0.0, 0.0], [70.0, 0.0], [70.0, 40.0], [0.0, 40.0]], Look::Roof as usize);
        let c = |y: f32, r: f32| ring(y, r, r, 0.0);
        let mut col = Mesh::default();
        col.tube(&[c(2.30, 0.17), c(2.2, 0.11), c(0.1, 0.13), c(0.0, 0.18)], 6, Wrap::new(Look::Stone, 48.0, 0.0, 64.0), 0.0);
        m.join(&col, &Place::new(v3(1.05 * s, 0.25, -1.28), Turn::NONE));
    }
    m.quad([v3(-0.55, 2.2, -1.02), v3(0.55, 2.2, -1.02), v3(0.55, 0.25, -1.02), v3(-0.55, 0.25, -1.02)], [[0.0, 0.0], [32.0, 0.0], [32.0, 63.9], [0.0, 63.9]], Look::Lancet as usize);
    m
}

/// A bench of iron and wood.
pub fn bench() -> Mesh {
    let mut m = Mesh::default();
    m.block(v3(0.0, 0.42, 0.0), v3(0.75, 0.06, 0.20), Look::Wood, 40.0);
    m.block(v3(0.0, 0.62, 0.20), v3(0.75, 0.34, 0.03), Look::Wood, 40.0);
    for x in [-0.62f32, 0.62] {
        m.block(v3(x, 0.0, 0.0), v3(0.04, 0.44, 0.18), Look::Iron, 40.0);
        m.block(v3(x, 0.4, 0.21), v3(0.04, 0.6, 0.03), Look::Iron, 40.0);
    }
    m
}

/// Heap of earth over a fresh grave.
pub fn mound() -> Mesh {
    let mut m = Mesh::default();
    let r = |y: f32, a: f32, b: f32| ring(y, a, b, 0.0);
    m.tube(&[r(0.24, 0.06, 0.40), r(0.20, 0.24, 0.72), r(0.09, 0.42, 0.98), r(0.0, 0.52, 1.12)], 9, Wrap::new(Look::Soil, 96.0, 0.0, 40.0), 0.0);
    m
}

/// Lantern the girl carries; hangs from the origin.
pub fn lantern() -> Mesh {
    let mut m = Mesh::default();
    let r = |y: f32, s: f32| ring(y, s, s, 0.0);
    m.tube(&[r(0.0, 0.010), r(-0.05, 0.022)], 4, Wrap::new(Look::Iron, 8.0, 0.0, 8.0), 0.0);
    m.tube(&[r(-0.05, 0.012), r(-0.085, 0.060), r(-0.10, 0.074)], 6, Wrap::new(Look::Iron, 16.0, 0.0, 8.0), 0.0);
    m.tube(&[r(-0.10, 0.052), r(-0.23, 0.056)], 6, Wrap::new(Look::Glass, 32.0, 0.0, 15.9), 0.0);
    m.tube(&[r(-0.23, 0.072), r(-0.262, 0.076)], 6, Wrap::new(Look::Iron, 16.0, 0.0, 6.0), 0.0);
    m.lid(&r(-0.23, 0.072), 6, true, Look::Iron, [4.0, 4.0], 20.0);
    m
}

/// Head of the rider: a pumpkin with a burning grin. The face looks along z.
pub fn pumpkin() -> Mesh {
    let mut m = Mesh::default();
    let r = |y: f32, s: f32| ring(y, s, s * 0.94, 0.0);
    m.tube(&[r(0.120, 0.030), r(0.115, 0.070), r(0.075, 0.128), r(0.0, 0.150), r(-0.075, 0.126), r(-0.115, 0.060)], 12, Wrap::new(Look::Pumpkin, 64.0, 0.0, 62.0), 0.0);
    for c in &mut m.corners {
        let u = if c.at.z > 0.0 { c.at.x / 0.150 * 30.0 } else { 30.0f32.copysign(c.at.x) };
        c.uv = [32.0 + u, ((0.120 - c.at.y) / 0.235 * 62.0).clamp(0.0, 63.0)];
    }
    m.mend_back(32.0);
    m.tube(&[ring(0.185, 0.012, 0.012, -0.02), ring(0.105, 0.024, 0.024, 0.0)], 5, Wrap::new(Look::Bark, 16.0, 0.0, 16.0), 0.0);
    m
}

/// Bony arm that reaches out of the ground: wrist and fingers at the top.
pub fn arm() -> Mesh {
    let mut m = Mesh::default();
    let b = |to: f32| Wrap::new(Look::Bone, 12.0, 0.0, to);
    let r = |x: f32, y: f32, z: f32, k: f32, a: f32| Ring { at: v3(x, y, z), turn: Turn::roll(a), rx: k, rz: k };
    for s in [-1.0f32, 1.0] {
        m.tube(&[r(0.014 * s, 0.42, 0.0, 0.015, 0.0), r(0.024 * s, 0.22, 0.0, 0.011, 0.0), r(0.016 * s, -0.10, 0.0, 0.014, 0.0)], 5, b(40.0), 0.0);
    }
    m.block(v3(0.0, 0.41, 0.0), v3(0.036, 0.075, 0.013), Look::Bone, 60.0);
    for i in 0..5 {
        // Four fingers and a thumb, spread and a little bent.
        let k = i as f32 - 1.5;
        let (x, y, a, l) = if i == 4 { (-0.034, 0.430, 0.95, 0.045) } else { (0.021 * k, 0.485, -0.17 * k, 0.058 - 0.006 * k.abs()) };
        let up = v3(-a.sin(), a.cos(), 0.0);
        let (p0, p1) = (v3(x, y, 0.0), v3(x, y, 0.0) + up * l);
        let p2 = p1 + (up + v3(0.0, -0.10, 0.55)).unit() * (l * 0.9);
        m.tube(&[r(p1.x, p1.y, p1.z, 0.0085, a), r(p0.x, p0.y, p0.z, 0.0095, a)], 4, b(9.0), 0.0);
        m.tube(&[r(p2.x, p2.y, p2.z, 0.0050, a), r(p1.x, p1.y, p1.z, 0.0090, a)], 4, b(9.0), 0.0);
    }
    m
}

/// A fiddle: its chin end is the origin, the scroll points up (y), the strings are in front (z).
pub fn fiddle() -> Mesh {
    let mut m = Mesh::default();
    let r = |y: f32, x: f32, z: f32| ring(y, x, z, 0.0);
    m.tube(&[r(0.345, 0.012, 0.012), r(0.330, 0.050, 0.022), r(0.280, 0.080, 0.024), r(0.215, 0.054, 0.024), r(0.165, 0.054, 0.024), r(0.090, 0.098, 0.026), r(0.025, 0.080, 0.024), r(0.0, 0.020, 0.012)], 8, Wrap::new(Look::Wood, 24.0, 0.0, 40.0), 0.0);
    m.block(v3(0.0, 0.33, 0.012), v3(0.013, 0.25, 0.010), Look::Velvet, 60.0);
    m.block(v3(0.0, 0.57, 0.004), v3(0.020, 0.050, 0.022), Look::Wood, 60.0);
    m.block(v3(0.0, 0.145, 0.030), v3(0.022, 0.012, 0.014), Look::Bone, 60.0);
    m.block(v3(0.0, 0.05, 0.036), v3(0.006, 0.50, 0.002), Look::Bone, 60.0);
    m
}

/// A scythe: the hands hold it at the origin, the blade is above (y) and points to the left.
pub fn scythe() -> Mesh {
    let mut m = Mesh::default();
    bar(&mut m, &[v3(0.05, 1.05, 0.0), v3(0.0, 0.5, 0.0), v3(0.02, 0.0, 0.0), v3(-0.02, -0.9, 0.0)], 0.020, Look::Wood);
    let edge = |t: f32| v3(0.06 - 1.02 * t, 1.06 + 0.12 * (t * 3.1).sin() - 0.34 * t * t, 0.0);
    let back = |t: f32| edge(t) + v3(0.0, 0.15 * (1.0 - t).powf(0.7), 0.0);
    for i in 0..6 {
        let (a, b) = (i as f32 / 6.0, (i + 1) as f32 / 6.0);
        m.sheet([back(b), back(a), edge(a), edge(b)], [[b * 60.0, 0.0], [a * 60.0, 0.0], [a * 60.0, 14.0], [b * 60.0, 14.0]], Look::Marble);
    }
    m.block(v3(0.05, 0.98, 0.0), v3(0.035, 0.16, 0.035), Look::Iron, 40.0);
    m
}

/// A dead tree and its shadow picture for the distance.
pub struct Tree {
    pub mesh: Mesh,
    /// Branches as lines: from, to, thickness. For the flat picture and for things that sit on it.
    pub bones: Vec<(V3, V3, f32)>,
    /// Ends of the thin branches.
    pub tips: Vec<V3>,
    pub tall: f32,
}

pub fn tree(rng: &mut Rng, tall: f32, wild: f32) -> Tree {
    let mut mesh = Mesh::default();
    let mut bones = Vec::new();
    let mut tips = Vec::new();
    // Roots.
    for i in 0..5 {
        let a = (i as f32 + 0.6 * rng.unit()) / 5.0 * std::f32::consts::TAU;
        let d = v3(a.cos(), 0.0, a.sin());
        let (s, l) = (tall * 0.045, tall * rng.range(0.08, 0.15));
        let turn = |k: f32| Turn::look((d - V3::UP * k).cross(V3::UP).unit(), (V3::UP * k - d).unit());
        let rings = [
            Ring { at: v3(0.0, s * 2.4, 0.0) + d * (s * 0.4), turn: turn(1.2), rx: s * 0.62, rz: s * 0.62 },
            Ring { at: v3(0.0, s * 0.7, 0.0) + d * (l * 0.55), turn: turn(0.6), rx: s * 0.45, rz: s * 0.45 },
            Ring { at: d * l - V3::UP * 0.05, turn: turn(0.3), rx: s * 0.14, rz: s * 0.14 },
        ];
        mesh.tube(&rings, 4, Wrap::new(Look::Bark, 16.0, 0.0, 24.0), 0.0);
    }
    let mut open = vec![(V3::ZERO, v3(rng.signed() * 0.10, 1.0, rng.signed() * 0.10).unit(), tall * 0.34, tall * 0.045, 0)];
    while let Some((from, dir, len, r, depth)) = open.pop() {
        let steps = if depth < 2 { 3 } else { 2 };
        let (mut p, mut d) = (from, dir);
        let mut rings = Vec::new();
        let frame = |d: V3| {
            let side = if d.y.abs() > 0.95 { v3(1.0, 0.0, 0.0) } else { V3::UP };
            // Rings go from top to bottom, so their own "up" points back to the root.
            Turn::look(side.cross(d).unit(), -d)
        };
        let thin = 0.62;
        for i in 0..=steps {
            let k = i as f32 / steps as f32;
            rings.push(Ring { at: p, turn: frame(d), rx: r * (1.0 - (1.0 - thin) * k), rz: r * (1.0 - (1.0 - thin) * k) });
            if i < steps {
                let q = p + d * (len / steps as f32);
                bones.push((p, q, r * (1.0 - (1.0 - thin) * k)));
                p = q;
                d = (d + v3(rng.signed(), rng.signed() * 0.5 + 0.06, rng.signed()) * (0.34 * wild)).unit();
            }
        }
        if depth < 3 {
            mesh.tube(&rings, if depth == 0 { 6 } else { 4 }, Wrap::new(Look::Bark, if depth == 0 { 48.0 } else { 16.0 }, 0.0, 14.0 * len.max(0.4) * 2.0), 0.0);
        } else {
            mesh.tube(&[rings[0], rings[steps]], 3, Wrap::new(Look::Bark, 8.0, 0.0, 12.0), 0.0);
        }
        if depth >= 4 || r < tall * 0.0035 {
            tips.push(p);
            continue;
        }
        let kids = if depth == 0 { 3 + rng.below(2) } else { 2 + usize::from(rng.chance(0.35)) };
        let turn0 = rng.range(0.0, std::f32::consts::TAU);
        for i in 0..kids {
            let a = turn0 + i as f32 / kids as f32 * std::f32::consts::TAU + rng.signed() * 0.5;
            let f = frame(d);
            let out = f.x * a.cos() + f.z * a.sin();
            let spread = rng.range(0.42, 0.95) * (0.8 + 0.3 * wild);
            let dir = (d + out * spread + V3::UP * 0.08).unit();
            open.push((p - d * (len * 0.04), dir, len * rng.range(0.58, 0.84), r * thin * rng.range(0.66, 0.92), depth + 1));
        }
    }
    // Fine twigs are flat pictures.
    for (i, t) in tips.iter().enumerate() {
        if i % 2 == 0 {
            let s = tall * 0.085;
            let a = rng.range(0.0, std::f32::consts::PI);
            let (x, z) = (a.cos() * s, a.sin() * s);
            let up = t.y / tall - 0.3;
            let c = *t + v3(0.0, up * s, 0.0);
            mesh.sheet([c + v3(-x, s, -z), c + v3(x, s, z), c + v3(x, -s, z), c + v3(-x, -s, -z)], [[0.0, 0.0], [32.0, 0.0], [32.0, 31.9], [0.0, 31.9]], Look::Twigs);
        }
    }
    Tree { mesh, bones, tips, tall }
}

/// Arch of thorny stems over a path: the mesh and the places of its roses.
pub fn briar(rng: &mut Rng, wide: f32, tall: f32) -> (Mesh, Vec<V3>) {
    let mut m = Mesh::default();
    let mut buds = Vec::new();
    let way = |t: f32, k: f32, seed: f32| {
        // Up on the left, over the path, down on the right; every stem winds around the others.
        let a = std::f32::consts::PI * t;
        let (s, c) = a.sin_cos();
        let twist = t * 15.0 + k * 2.1 + seed;
        v3(-c * wide * (1.0 + 0.12 * s) + 0.13 * twist.sin(), s.powf(0.62) * tall - 0.1 + 0.11 * (twist * 1.3).sin() * s, 0.20 * twist.cos())
    };
    let seed = rng.range(0.0, 9.0);
    for k in 0..4 {
        let kf = k as f32;
        let n = 16;
        let (from, to) = if k < 2 { (0.0, 1.0) } else { (0.10 + 0.2 * rng.unit(), 0.62 + 0.3 * rng.unit()) };
        let r0 = [0.062, 0.050, 0.030, 0.026][k];
        let pts: Vec<V3> = (0..=n).map(|i| way(from + (to - from) * i as f32 / n as f32, kf, seed)).collect();
        let rings: Vec<Ring> = (0..=n)
            .map(|i| {
                let d = (pts[(i + 1).min(n)] - pts[i.max(1) - 1]).unit();
                let side = v3(0.0, 0.0, 1.0);
                let z = (side - d * side.dot(d)).unit();
                let thin = 1.0 - 0.45 * (i as f32 / n as f32 - 0.5).abs() * f32::from(u8::from(k >= 2));
                Ring { at: pts[i], turn: Turn { x: (-d).cross(z), y: -d, z }, rx: r0 * thin, rz: r0 * thin }
            })
            .collect();
        m.tube(&rings, 5, Wrap::new(Look::Bark, 16.0, 0.0, 190.0), 0.0);
        for i in 0..(n * 2) {
            let t = from + (to - from) * (i as f32 + rng.unit()) / (n * 2) as f32;
            let (p, q) = (way(t, kf, seed), way(t + 0.01, kf, seed));
            let d = (q - p).unit();
            let a = rng.range(0.0, std::f32::consts::TAU);
            let side = v3(0.0, 0.0, 1.0);
            let u = (side - d * side.dot(d)).unit();
            let out = u * a.cos() + d.cross(u) * a.sin();
            let foot = p + out * (r0 * 0.7);
            if i % 3 != 0 {
                // Thorn.
                let tip = foot + out * 0.085 + d * 0.035;
                m.sheet([foot - d * 0.022, tip, foot + d * 0.022, foot], [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]], Look::Bark);
            }
            if i % 2 == 0 {
                let l = 0.085 + 0.05 * rng.unit();
                let w = d.cross(out).unit() * (l * 0.55);
                let c = foot + out * l;
                m.sheet([c + out * l - w, c + out * l + w, c - out * l + w, c - out * l - w], [[1.0, 1.0], [15.0, 1.0], [15.0, 15.0], [1.0, 15.0]], Look::Leaf);
            }
            if i % 4 == 1 {
                buds.push(p + out * (r0 + 0.05));
            }
        }
    }
    (m, buds)
}
