//! A small software 3D engine with the habits of a console from 1995: corners snap to whole pixels,
//! textures are tiny, there are 15 bits of colour, and everything ends in the fog.
//! Lengths are metres; x points right, y up and z away from the camera.

use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

use egui::{vec2, Vec2};

use crate::progress_bar::scene::rng::{noise1, Rgb};
use crate::tale::canvas::{bayer, Canvas, Ink, GLOWING};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[inline]
pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub const ZERO: Self = v3(0.0, 0.0, 0.0);
    pub const UP: Self = v3(0.0, 1.0, 0.0);

    #[inline]
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    pub fn cross(self, o: Self) -> Self {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }

    #[inline]
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Same direction, length 1.
    #[inline]
    pub fn unit(self) -> Self {
        self * (1.0 / self.len().max(1e-6))
    }

    #[inline]
    pub fn to(self, o: Self, t: f32) -> Self {
        self + (o - self) * t
    }

    /// Without its height.
    pub fn flat(self) -> Self {
        v3(self.x, 0.0, self.z)
    }
}

impl Add for V3 {
    type Output = Self;
    #[inline]
    fn add(self, o: Self) -> Self {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for V3 {
    type Output = Self;
    #[inline]
    fn sub(self, o: Self) -> Self {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f32> for V3 {
    type Output = Self;
    #[inline]
    fn mul(self, k: f32) -> Self {
        v3(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for V3 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}

impl AddAssign for V3 {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}

impl SubAssign for V3 {
    fn sub_assign(&mut self, o: Self) {
        *self = *self - o;
    }
}

/// Orientation: where the own axes of a thing point in the world.
#[derive(Debug, Clone, Copy)]
pub struct Turn {
    pub x: V3,
    pub y: V3,
    pub z: V3,
}

impl Turn {
    pub const NONE: Self = Self { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 1.0, 0.0), z: v3(0.0, 0.0, 1.0) };

    /// Around the vertical axis; 0 looks along z, a quarter turn along x.
    pub fn yaw(a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self { x: v3(c, 0.0, -s), y: V3::UP, z: v3(s, 0.0, c) }
    }

    /// Nose up is positive.
    pub fn pitch(a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self { x: v3(1.0, 0.0, 0.0), y: v3(0.0, c, -s), z: v3(0.0, s, c) }
    }

    /// Leans to its right.
    pub fn roll(a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self { x: v3(c, -s, 0.0), y: v3(s, c, 0.0), z: v3(0.0, 0.0, 1.0) }
    }

    /// Looks along `forward` with its head towards `up`.
    pub fn look(forward: V3, up: V3) -> Self {
        let z = forward.unit();
        let x = up.cross(z).unit();
        Self { x, y: z.cross(x), z }
    }

    #[inline]
    pub fn of(&self, v: V3) -> V3 {
        self.x * v.x + self.y * v.y + self.z * v.z
    }

    /// The other way round: a direction in the world as seen from this orientation.
    #[inline]
    pub fn back(&self, v: V3) -> V3 {
        v3(self.x.dot(v), self.y.dot(v), self.z.dot(v))
    }

    /// First `inner`, then this one.
    pub fn then(&self, inner: &Self) -> Self {
        Self { x: self.of(inner.x), y: self.of(inner.y), z: self.of(inner.z) }
    }
}

/// Where a thing stands, how it is turned and how big it is.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub at: V3,
    pub turn: Turn,
    pub size: V3,
}

impl Place {
    pub fn new(at: V3, turn: Turn) -> Self {
        Self { at, turn, size: v3(1.0, 1.0, 1.0) }
    }

    pub fn sized(at: V3, turn: Turn, size: f32) -> Self {
        Self { at, turn, size: v3(size, size, size) }
    }

    pub fn of(&self, v: V3) -> V3 {
        self.at + self.turn.of(v3(v.x * self.size.x, v.y * self.size.y, v.z * self.size.z))
    }
}

/// The integer below a number between -4 and 4 million, taken straight from its bits: rounding
/// functions are real calls on old processors, and this runs for every pixel. Whole numbers stay
/// what they are because a little less than a half is taken away.
#[inline(always)]
fn whole(x: f32) -> i32 {
    ((x - 0.4998) + 12_582_912.0).to_bits() as i32 - 0x4B40_0000
}

/// Closest integer; far outside of any picture it only has to be big.
#[inline(always)]
fn nearest(x: f32) -> i32 {
    whole(x.clamp(-1.0e5, 1.0e5) + 0.5)
}

/// Texture; sides are powers of two. Alpha 0 is a hole, [`GLOWING`] shines by itself.
#[derive(Debug, Clone)]
pub struct Skin {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Ink>,
}

impl Skin {
    pub fn new(w: i32, h: i32, mut paint: impl FnMut(i32, i32) -> Ink) -> Self {
        Self { w, h, px: (0..w * h).map(|i| paint(i % w, i / w)).collect() }
    }

    pub fn from_canvas(c: &Canvas) -> Self {
        Self::new(c.w, c.h, |x, y| c.get(x, y))
    }

    #[inline(always)]
    fn at(&self, u: f32, v: f32) -> Ink {
        let x = whole(u) & (self.w - 1);
        let y = whole(v) & (self.h - 1);
        self.px[(y * self.w + x) as usize]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Corner {
    pub at: V3,
    pub n: V3,
    /// Texture coordinates in pixels.
    pub uv: [f32; 2],
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub corners: Vec<Corner>,
    /// Three corners and the number of the texture.
    pub faces: Vec<([u32; 3], usize)>,
    /// Farthest corner from the origin.
    pub reach: f32,
}

impl Mesh {
    pub fn corner(&mut self, at: V3, n: V3, uv: [f32; 2]) -> u32 {
        self.reach = self.reach.max(at.len());
        self.corners.push(Corner { at, n, uv });
        self.corners.len() as u32 - 1
    }

    /// Flat four-sided face; corners go around it. Texture coordinates belong to the corners.
    pub fn quad(&mut self, p: [V3; 4], uv: [[f32; 2]; 4], skin: usize) {
        // Clockwise seen from outside, like everywhere else in here.
        let n = (p[1] - p[0]).cross(p[2] - p[0]).unit();
        let i: Vec<u32> = (0..4).map(|k| self.corner(p[k], n, uv[k])).collect();
        self.faces.push(([i[0], i[1], i[2]], skin));
        self.faces.push(([i[0], i[2], i[3]], skin));
    }

    pub fn tri(&mut self, p: [V3; 3], uv: [[f32; 2]; 3], skin: usize) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).unit();
        let i: Vec<u32> = (0..3).map(|k| self.corner(p[k], n, uv[k])).collect();
        self.faces.push(([i[0], i[1], i[2]], skin));
    }

    /// Adds another mesh, moved to its place.
    /// For pictures projected from the front: at the back, left and right half meet in corners that
    /// can only belong to one of them. Gives the other half corners of its own, or the whole picture
    /// would be squeezed into the gap. `mid` is the middle column of the picture.
    pub fn mend_back(&mut self, mid: f32) {
        for f in 0..self.faces.len() {
            let ids = self.faces[f].0;
            let middle: f32 = ids.iter().map(|i| self.corners[*i as usize].at.x).sum();
            for (k, i) in ids.into_iter().enumerate() {
                let c = self.corners[i as usize];
                if c.at.z <= 0.0 && c.at.x.abs() < 1e-3 && (c.uv[0] - mid) * middle < 0.0 {
                    self.corners.push(Corner { uv: [2.0 * mid - c.uv[0], c.uv[1]], ..c });
                    self.faces[f].0[k] = self.corners.len() as u32 - 1;
                }
            }
        }
    }

    pub fn join(&mut self, other: &Mesh, place: &Place) {
        let base = self.corners.len() as u32;
        for c in &other.corners {
            self.corner(place.of(c.at), place.turn.of(c.n), c.uv);
        }
        self.faces.extend(other.faces.iter().map(|(i, s)| ([i[0] + base, i[1] + base, i[2] + base], *s)));
    }
}

/// The camera.
#[derive(Debug, Clone, Copy)]
pub struct Eye {
    pub at: V3,
    /// 0 looks along z.
    pub yaw: f32,
    pub pitch: f32,
    /// Focal length, measured in heights of the picture.
    pub zoom: f32,
    /// Moves the middle of the lens: -1 is the left, 1 the right third of the picture.
    pub side: f32,
}

impl Eye {
    /// Looks from one point to another.
    pub fn aim(at: V3, target: V3, zoom: f32, side: f32) -> Self {
        let d = target - at;
        Self { at, yaw: d.x.atan2(d.z), pitch: d.y.atan2((d.x * d.x + d.z * d.z).sqrt()), zoom, side }
    }

    pub fn turn(&self) -> Turn {
        Turn::yaw(self.yaw).then(&Turn::pitch(self.pitch))
    }
}

/// A light in the scene.
#[derive(Debug, Clone, Copy)]
pub struct Lamp {
    pub at: V3,
    pub reach: f32,
    pub color: Rgb,
}

/// Air and sky light.
#[derive(Debug, Clone, Copy)]
pub struct Air {
    pub fog: Rgb,
    /// Distance at which about two thirds are hidden by the fog.
    pub far: f32,
    /// Light from everywhere, and from the moon.
    pub calm: Rgb,
    pub moon: Rgb,
    pub moon_from: V3,
}

#[derive(Clone, Copy)]
struct Seen {
    /// In front of the camera: right, up, away.
    p: V3,
    light: [f32; 3],
    uv: [f32; 2],
}

/// Reaches so far that nothing is ever drawn behind it.
const FAR: f32 = 1.0 / 400.0;
const NEAR: f32 = 0.12;
const FOG_STEPS: usize = 512;
/// Fog is looked up by distance: steps per metre.
const PER_M: f32 = 6.0;

pub struct Painter<'a> {
    pub c: &'a mut Canvas,
    pub depth: &'a mut Vec<f32>,
    pub eye: Eye,
    pub turn: Turn,
    pub air: Air,
    pub lamps: Vec<Lamp>,
    /// Pixels per metre at a distance of one metre.
    pub f: f32,
    pub mid: Vec2,
    fog: Vec<u16>,
    /// How strong glowing textures shine.
    pub glow: f32,
    /// Everything drawn is multiplied with this.
    pub tint: Rgb,
    /// The next meshes are mirrored: their corners go around the other way.
    pub mirrored: bool,
    /// Draws the reflection in the ground instead of the things themselves.
    pub below: bool,
    /// See-through things: this part of their pixels is drawn.
    pub solid: f32,
    /// Nothing closer to the lens than this is drawn.
    pub near: f32,
    scratch: Vec<Seen>,
}

/// How much the fog hides at every distance.
fn fog_table(far: f32) -> Vec<u16> {
    (0..FOG_STEPS)
        .map(|i| {
            let d = i as f32 / PER_M / far.max(0.5);
            (256.0 * (1.0 - (-d.powf(1.45)).exp())) as u16
        })
        .collect()
}

impl<'a> Painter<'a> {
    pub fn new(c: &'a mut Canvas, depth: &'a mut Vec<f32>, eye: Eye, air: Air, shift: f32) -> Self {
        let n = (c.w * c.h) as usize;
        depth.clear();
        depth.resize(n, FAR);
        let (w, h) = (c.w as f32, c.h as f32);
        let fog = fog_table(air.far);
        Self { f: h * eye.zoom, mid: vec2(w * 0.5 + eye.side * shift, h * 0.5), turn: eye.turn(), c, depth, eye, air, lamps: Vec::new(), fog, glow: 1.0, tint: [1.0; 3], mirrored: false, below: false, solid: 1.0, near: NEAR, scratch: Vec::new() }
    }

    /// Changes how far one can see, for things that have to show through the fog.
    pub fn fogged(&mut self, far: f32) {
        if far != self.air.far {
            self.air.far = far;
            self.fog = fog_table(far);
        }
    }

    #[inline]
    pub fn view(&self, p: V3) -> V3 {
        let p = if self.below { v3(p.x, -p.y, p.z) } else { p };
        self.turn.back(p - self.eye.at)
    }

    /// True where nothing solid has been drawn yet.
    #[inline]
    pub fn empty(&self, i: usize) -> bool {
        self.depth[i] <= FAR
    }

    /// Place in the picture and distance; nothing when it is behind the camera.
    pub fn spot(&self, p: V3) -> Option<(Vec2, f32)> {
        let v = self.view(p);
        (v.z > NEAR).then(|| (vec2(self.mid.x + self.f * v.x / v.z, self.mid.y - self.f * v.y / v.z), v.z))
    }

    /// Row of the horizon.
    pub fn horizon(&self) -> f32 {
        self.mid.y + self.f * self.eye.pitch.tan()
    }

    /// 0 = clear, 1 = nothing but fog.
    pub fn haze(&self, z: f32) -> f32 {
        f32::from(self.fog[((z * PER_M) as usize).min(FOG_STEPS - 1)]) / 256.0
    }

    /// Light arriving at a point on a surface.
    pub fn light(&self, p: V3, n: V3) -> [f32; 3] {
        self.light_by(p, n, u32::MAX)
    }

    /// Which lamps can reach into a ball at all, one bit for each.
    fn lamps_near(&self, p: V3, r: f32) -> u32 {
        self.lamps.iter().take(32).enumerate().filter(|(_, l)| (l.at - p).len() < l.reach + r).fold(0, |m, (i, _)| m | 1 << i)
    }

    #[inline]
    fn light_by(&self, p: V3, n: V3, mut which: u32) -> [f32; 3] {
        let a = &self.air;
        let up = 0.80 + 0.20 * n.y;
        let m = n.dot(a.moon_from).max(0.0);
        let mut l: [f32; 3] = std::array::from_fn(|i| a.calm[i] * up + a.moon[i] * m);
        while which != 0 {
            let Some(lamp) = self.lamps.get(which.trailing_zeros() as usize) else { break };
            which &= which - 1;
            let d = lamp.at - p;
            let r2 = d.dot(d);
            if r2 < lamp.reach * lamp.reach {
                let r = r2.sqrt().max(0.05);
                let k = 1.0 - r / lamp.reach;
                let face = (n.dot(d) / r).max(0.0) * 0.78 + 0.22;
                let k = k * k * face * 1.6;
                for i in 0..3 {
                    l[i] += lamp.color[i] * k;
                }
            }
        }
        l
    }

    /// Can a ball at `p` be seen at all?
    pub fn sees(&self, p: V3, r: f32) -> bool {
        let v = self.view(p);
        if v.z < -r || v.z - r > self.air.far * 2.5 {
            return false;
        }
        let z = (v.z + r).max(NEAR);
        let half = (self.c.w as f32 * 0.5 + (self.mid.x - self.c.w as f32 * 0.5).abs()) / self.f;
        v.x.abs() - r * 1.6 < half * z
    }

    pub fn mesh(&mut self, mesh: &Mesh, at: &Place, skins: &[Skin]) {
        self.mesh_with(mesh, at, skins, |p| p);
    }

    /// Like [`Self::mesh`]; `bend` may still move every corner in the space of the mesh.
    pub fn mesh_with(&mut self, mesh: &Mesh, at: &Place, skins: &[Skin], bend: impl Fn(V3) -> V3) {
        let big = at.size.x.abs().max(at.size.y.abs()).max(at.size.z.abs());
        if !self.sees(at.at, mesh.reach * big) {
            return;
        }
        let which = self.lamps_near(at.at, mesh.reach * big);
        const UNLIT: [f32; 3] = [-1.0; 3];
        let mut corners = std::mem::take(&mut self.scratch);
        corners.clear();
        corners.extend(mesh.corners.iter().map(|c| Seen { p: self.view(at.of(bend(c.at))), light: UNLIT, uv: c.uv }));
        let (b, c) = if self.mirrored != self.below { (2, 1) } else { (1, 2) };
        for (i, skin) in &mesh.faces {
            let i = [i[0] as usize, i[b] as usize, i[c] as usize];
            // Seen from behind? Then nobody needs to know how it is lit.
            let q = [corners[i[0]].p, corners[i[1]].p, corners[i[2]].p];
            if (q[1] - q[0]).cross(q[2] - q[0]).dot(q[0]) >= 0.0 {
                continue;
            }
            for k in i {
                if corners[k].light == UNLIT {
                    let own = &mesh.corners[k];
                    corners[k].light = self.light_by(at.of(bend(own.at)), at.turn.of(own.n), which);
                }
            }
            self.face([corners[i[0]], corners[i[1]], corners[i[2]]], &skins[*skin]);
        }
        self.scratch = corners;
    }

    /// Cloth: a grid of points in the world, seen from both sides. `uv`: pixels across, first and
    /// last row of the texture.
    pub fn grid(&mut self, pts: &[V3], cols: usize, closed: bool, uv: [f32; 3], skin: &Skin) {
        let rows = pts.len() / cols;
        let wide = if closed { cols + 1 } else { cols };
        let last = (wide - 1).max(1) as f32;
        let at = |c: usize, r: usize| pts[r * cols + c % cols];
        let mut seen: Vec<(Seen, [f32; 3])> = Vec::with_capacity(wide * rows);
        for r in 0..rows {
            for c in 0..wide {
                let left = if c > 0 { at(c - 1, r) } else if closed { at(cols - 1, r) } else { at(c, r) };
                let right = if c + 1 < wide || closed { at(c + 1, r) } else { at(c, r) };
                let n = (right - left).cross(at(c, (r + 1).min(rows - 1)) - at(c, r.saturating_sub(1))).unit();
                let p = at(c, r);
                let tex = [uv[0] * c as f32 / last, uv[1] + (uv[2] - uv[1]) * r as f32 / (rows - 1).max(1) as f32];
                seen.push((Seen { p: self.view(p), light: self.light(p, n), uv: tex }, self.light(p, -n)));
            }
        }
        for r in 0..rows - 1 {
            for c in 0..wide - 1 {
                let (a, b) = (r * wide + c, r * wide + c + 1);
                let (d, e) = (a + wide, b + wide);
                for t in [[a, b, e], [a, e, d]] {
                    let q = t.map(|i| seen[i].0);
                    let back = t.map(|i| Seen { light: seen[i].1, ..seen[i].0 });
                    let (front, back) = if self.below { ([q[0], q[2], q[1]], back) } else { (q, [back[0], back[2], back[1]]) };
                    self.face(front, skin);
                    self.face(back, skin);
                }
            }
        }
    }

    fn face(&mut self, t: [Seen; 3], skin: &Skin) {
        debug_assert!(skin.w & (skin.w - 1) == 0 && skin.h & (skin.h - 1) == 0, "textures repeat only in powers of two");
        let near = self.near;
        let behind = t.iter().filter(|s| s.p.z < near).count();
        if behind == 3 {
            return;
        }
        if behind == 0 {
            self.fill(&t, skin);
            return;
        }
        // Cuts off what is behind the camera.
        let mut out: Vec<Seen> = Vec::with_capacity(4);
        for i in 0..3 {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            if a.p.z >= near {
                out.push(a);
            }
            if (a.p.z >= near) != (b.p.z >= near) {
                let k = (near - a.p.z) / (b.p.z - a.p.z);
                out.push(Seen {
                    p: a.p.to(b.p, k),
                    light: std::array::from_fn(|j| a.light[j] + (b.light[j] - a.light[j]) * k),
                    uv: [a.uv[0] + (b.uv[0] - a.uv[0]) * k, a.uv[1] + (b.uv[1] - a.uv[1]) * k],
                });
            }
        }
        for i in 1..out.len().saturating_sub(1) {
            self.fill(&[out[0], out[i], out[i + 1]], skin);
        }
    }

    fn fill(&mut self, t: &[Seen; 3], skin: &Skin) {
        // Whole pixels, like the old hardware: things tremble a little when the camera moves.
        let q: [(f32, f32, f32); 3] = std::array::from_fn(|i| {
            let iz = 1.0 / t[i].p.z;
            (nearest(self.mid.x + self.f * t[i].p.x * iz) as f32, nearest(self.mid.y - self.f * t[i].p.y * iz) as f32, iz)
        });
        let area = (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[2].0 - q[0].0) * (q[1].1 - q[0].1);
        if area <= 0.0 {
            return;
        }
        let (w, h) = (self.c.w, self.c.h);
        let top = if self.below { self.horizon().max(0.0) } else { 0.0 };
        let y0 = q[0].1.min(q[1].1).min(q[2].1).max(top) as i32;
        let y1 = (q[0].1.max(q[1].1).max(q[2].1) as i32).min(h);
        let x_low = q[0].0.min(q[1].0).min(q[2].0);
        let x_high = q[0].0.max(q[1].0).max(q[2].0);
        if y0 >= y1 || x_high <= 0.0 || x_low >= w as f32 {
            return;
        }
        // Every value is a plane over the picture: at the first corner, per pixel right, per row down.
        let inv = 1.0 / area;
        let plane = |a: f32, b: f32, c: f32| {
            let (e1, e2) = (b - a, c - a);
            let dx = (e1 * (q[2].1 - q[0].1) - e2 * (q[1].1 - q[0].1)) * inv;
            let dy = (e2 * (q[1].0 - q[0].0) - e1 * (q[2].0 - q[0].0)) * inv;
            (a, dx, dy)
        };
        let iz = plane(q[0].2, q[1].2, q[2].2);
        let us = plane(t[0].uv[0] * q[0].2, t[1].uv[0] * q[1].2, t[2].uv[0] * q[2].2);
        let vs = plane(t[0].uv[1] * q[0].2, t[1].uv[1] * q[1].2, t[2].uv[1] * q[2].2);
        let ls: [(f32, f32, f32); 3] = std::array::from_fn(|i| plane(t[0].light[i] * 256.0 * self.tint[i], t[1].light[i] * 256.0 * self.tint[i], t[2].light[i] * 256.0 * self.tint[i]));
        let fog: [i32; 3] = self.air.fog.map(|v| (v * 255.0) as i32);
        let glow = (self.glow * 256.0) as i32;
        let holes = self.solid < 0.99;
        for y in y0..y1 {
            let line = y as f32 + 0.5;
            let (mut x0, mut x1) = (f32::MAX, f32::MIN);
            for i in 0..3 {
                let (a, b) = (q[i], q[(i + 1) % 3]);
                if (a.1 <= line) != (b.1 <= line) {
                    let x = a.0 + (line - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                }
            }
            let from = nearest(x0).max(0);
            let to = nearest(x1).min(w);
            if from >= to {
                continue;
            }
            let (ox, oy) = (from as f32 + 0.5 - q[0].0, line - q[0].1);
            let start = |p: (f32, f32, f32)| p.0 + p.1 * ox + p.2 * oy;
            let (mut z, mut u, mut v) = (start(iz), start(us), start(vs));
            // Light runs along in fixed point.
            let mut l: [i32; 3] = std::array::from_fn(|i| (start(ls[i]) * 1024.0) as i32);
            let dl: [i32; 3] = std::array::from_fn(|i| (ls[i].1 * 1024.0) as i32);
            let row = (y * w) as usize;
            let (px, deep) = (&mut self.c.px[row + from as usize..row + to as usize], &mut self.depth[row + from as usize..row + to as usize]);
            for (x, (p, d)) in px.iter_mut().zip(deep).enumerate() {
                if z > *d && !(holes && bayer(x as i32 + from, y) > self.solid) {
                    let far = 1.0 / z;
                    let texel = skin.at(u * far, v * far);
                    if texel[3] != 0 {
                        *d = z;
                        let mut k = i32::from(self.fog[(whole(far * PER_M) as usize).min(FOG_STEPS - 1)]);
                        let shines = texel[3] == GLOWING;
                        if shines {
                            k = k * 5 / 8;
                        }
                        for i in 0..3 {
                            let lit = if shines { (i32::from(texel[i]) * glow) >> 8 } else { (i32::from(texel[i]) * (l[i] >> 10)) >> 8 }.clamp(0, 255);
                            p[i] = (lit + (((fog[i] - lit) * k) >> 8)) as u8;
                        }
                        p[3] = 255;
                    }
                }
                z += iz.1;
                u += us.1;
                v += vs.1;
                l[0] = l[0].wrapping_add(dl[0]);
                l[1] = l[1].wrapping_add(dl[1]);
                l[2] = l[2].wrapping_add(dl[2]);
            }
        }
    }

    /// Picture that always faces the camera, standing on `at`; `size` is its height in metres.
    pub fn card(&mut self, skin: &Skin, at: V3, size: f32, flip: bool, lit: bool) {
        self.card_with(skin, at, size, flip, lit, 1.0);
    }

    /// A see-through card: `alpha` of the pixels are drawn.
    pub fn card_with(&mut self, skin: &Skin, at: V3, size: f32, flip: bool, lit: bool, alpha: f32) {
        let Some((p, z)) = self.spot(at) else { return };
        if z < 0.55 {
            return;
        }
        let k = self.f / z * size / skin.h as f32;
        let (w, h) = (skin.w as f32 * k, skin.h as f32 * k);
        let foot = if self.below { p.y + h } else { p.y };
        if h < 1.0 || p.x + w < 0.0 || p.x - w > self.c.w as f32 || foot - h > self.c.h as f32 || foot < 0.0 {
            return;
        }
        let alpha = alpha * self.solid;
        let light = if lit { self.light(at + v3(0.0, size * 0.5, 0.0), -self.turn.z) } else { [1.0; 3] };
        let light: [i32; 3] = std::array::from_fn(|i| (light[i] * self.tint[i] * 256.0) as i32);
        let own: [i32; 3] = std::array::from_fn(|i| (self.tint[i] * 256.0) as i32);
        let fog = self.air.fog.map(|v| (v * 255.0) as i32);
        let haze = i32::from(self.fog[((z * PER_M) as usize).min(FOG_STEPS - 1)]);
        let iz = 1.0 / z;
        let (x0, y0) = ((p.x - w * 0.5).round(), (foot - h).round());
        for y in (y0.max(0.0) as i32)..((y0 + h).ceil().min(self.c.h as f32) as i32) {
            let v = ((y as f32 + 0.5 - y0) / k) as i32;
            if v >= skin.h {
                break;
            }
            let v = if self.below { skin.h - 1 - v } else { v };
            for x in (x0.max(0.0) as i32)..((x0 + w).ceil().min(self.c.w as f32) as i32) {
                let u = ((x as f32 + 0.5 - x0) / k) as i32;
                if u >= skin.w {
                    break;
                }
                let u = if flip { skin.w - 1 - u } else { u };
                let texel = skin.px[(v * skin.w + u) as usize];
                let i = (y * self.c.w + x) as usize;
                if texel[3] == 0 || iz <= self.depth[i] {
                    continue;
                }
                if alpha < 0.99 && bayer(x, y) > alpha {
                    continue;
                }
                let shines = texel[3] == GLOWING;
                let k = if shines { haze / 2 } else { haze };
                let out: [i32; 3] = std::array::from_fn(|j| {
                    let c = ((i32::from(texel[j]) * if shines { own[j] } else { light[j] }) >> 8).min(255);
                    c + (((fog[j] - c) * k) >> 8)
                });
                self.c.px[i] = [out[0] as u8, out[1] as u8, out[2] as u8, 255];
                if alpha >= 0.99 {
                    self.depth[i] = iz;
                }
            }
        }
    }

    /// Soft light around a point; things in front of it hide it.
    pub fn halo(&mut self, at: V3, r: f32, color: Ink, force: f32) {
        let Some((p, z)) = self.spot(at) else { return };
        let r = self.f / z * r;
        if r < 0.8 || p.x + r < 0.0 || p.x - r > self.c.w as f32 || p.y + r < 0.0 || p.y - r > self.c.h as f32 {
            return;
        }
        let iz = 1.0 / (z - 0.25).max(NEAR);
        let mut open = 0;
        for (dx, dy) in [(0.0, 0.0), (0.12, 0.0), (-0.12, 0.0), (0.0, 0.12), (0.0, -0.12)] {
            let (x, y) = ((p.x + dx * r) as i32, (p.y + dy * r) as i32);
            if x >= 0 && y >= 0 && x < self.c.w && y < self.c.h {
                open += i32::from(self.depth[(y * self.c.w + x) as usize] < iz);
            } else {
                open += 1;
            }
        }
        let seen = open as f32 / 5.0;
        let force = force * seen * (1.0 - 0.75 * self.haze(z));
        self.c.glow(p, r.min(self.c.w as f32), color, force);
    }

    /// Beam of light between two points with their radii, strongest at `a`; things in front hide it.
    pub fn shaft(&mut self, a: V3, ra: f32, b: V3, rb: f32, color: Ink, force: f32) {
        let (Some((p, z0)), Some((q, z1))) = (self.spot(a), self.spot(b)) else { return };
        let (w0, w1) = (self.f / z0 * ra, self.f / z1 * rb);
        let (i0, i1) = (1.0 / (z0 - ra).max(NEAR), 1.0 / (z1 - rb).max(NEAR));
        let force = force * (1.0 - 0.6 * self.haze(z0.min(z1)));
        let upright = (q.y - p.y).abs() >= (q.x - p.x).abs();
        let (from, to) = if upright { (p.y, q.y) } else { (p.x, q.x) };
        let edge = if upright { self.c.h } else { self.c.w };
        let long = to - from;
        if long.abs() < 1.0 || force < 0.01 {
            return;
        }
        for i in (from.min(to).max(0.0) as i32)..(from.max(to).min(edge as f32) as i32) {
            let t = (i as f32 + 0.5 - from) / long;
            let mid = if upright { p.x + (q.x - p.x) * t } else { p.y + (q.y - p.y) * t };
            let half = (w0 + (w1 - w0) * t).max(0.6);
            let iz = i0 + (i1 - i0) * t;
            let k = force * (1.0 - t * t);
            for j in ((mid - half).floor() as i32)..=((mid + half) as i32) {
                let (x, y) = if upright { (j, i) } else { (i, j) };
                if x < 0 || y < 0 || x >= self.c.w || y >= self.c.h || self.depth[(y * self.c.w + x) as usize] >= iz {
                    continue;
                }
                let d = ((j as f32 + 0.5 - mid) / half).abs();
                let a = k * (1.0 - d * d).max(0.0);
                // In steps, like everything here.
                let a = ((a * 9.0 + bayer(x, y) - 0.4).floor() / 9.0).max(0.0);
                if a > 0.0 {
                    self.c.add(x, y, color, a);
                }
            }
        }
    }

    /// See-through triangle of light, each corner with its own strength.
    pub fn glare(&mut self, t: [(V3, f32); 3], color: Ink) {
        let (Some((a, za)), Some((b, zb)), Some((c, zc))) = (self.spot(t[0].0), self.spot(t[1].0), self.spot(t[2].0)) else { return };
        let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        if area.abs() < 0.5 {
            return;
        }
        let (w, h) = (self.c.w as f32, self.c.h as f32);
        let (x0, x1) = (a.x.min(b.x).min(c.x).max(0.0) as i32, a.x.max(b.x).max(c.x).min(w - 1.0) as i32);
        let (y0, y1) = (a.y.min(b.y).min(c.y).max(0.0) as i32, a.y.max(b.y).max(c.y).min(h - 1.0) as i32);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let u = ((c.x - b.x) * (p.y - b.y) - (c.y - b.y) * (p.x - b.x)) / area;
                let v = ((a.x - c.x) * (p.y - c.y) - (a.y - c.y) * (p.x - c.x)) / area;
                let s = 1.0 - u - v;
                if u < 0.0 || v < 0.0 || s < 0.0 {
                    continue;
                }
                let iz = u / za + v / zb + s / zc;
                if self.depth[(y * self.c.w + x) as usize] >= iz {
                    continue;
                }
                let k = t[0].1 * u + t[1].1 * v + t[2].1 * s;
                let k = ((k * 8.0 + bayer(x, y) - 0.4).floor() / 8.0).clamp(0.0, 1.0);
                if k > 0.0 {
                    self.c.add(x, y, color, k);
                }
            }
        }
    }

    /// Single bright or dark pixels: embers, dust, drops.
    pub fn dot(&mut self, at: V3, color: Ink, alpha: f32, add: bool) {
        let Some((p, z)) = self.spot(at) else { return };
        let (x, y) = (p.x as i32, p.y as i32);
        if x < 0 || y < 0 || x >= self.c.w || y >= self.c.h || self.depth[(y * self.c.w + x) as usize] >= 1.0 / z {
            return;
        }
        let a = alpha * (1.0 - self.haze(z));
        let big = (self.f / z * 0.018) as i32;
        for dy in 0..=big.min(3) {
            for dx in 0..=big.min(3) {
                if add {
                    self.c.add(x + dx, y + dy, color, a);
                } else {
                    self.c.mix(x + dx, y + dy, color, a);
                }
            }
        }
    }

    /// Line between two points in the world, one pixel wide.
    pub fn thread(&mut self, a: V3, b: V3, color: Ink) {
        let (Some((p, z0)), Some((q, z1))) = (self.spot(a), self.spot(b)) else { return };
        let n = (q - p).length().ceil().clamp(1.0, 600.0);
        let haze = self.haze((z0 + z1) * 0.5);
        let fog = self.air.fog.map(|v| (v * 255.0) as u8);
        let c = crate::tale::canvas::mix_ink(color, [fog[0], fog[1], fog[2], 255], if color[3] == GLOWING { haze * 0.5 } else { haze });
        for i in 0..=n as i32 {
            let t = i as f32 / n;
            let (s, z) = (p + (q - p) * t, z0 + (z1 - z0) * t);
            let (x, y) = (s.x as i32, s.y as i32);
            if x >= 0 && y >= 0 && x < self.c.w && y < self.c.h && self.depth[(y * self.c.w + x) as usize] < 1.0 / (z - 0.02) {
                self.c.put(x, y, c);
            }
        }
    }

    /// Light on the ground is worked out every few pixels and blended in between.
    const STEP: i32 = 6;

    fn floor_light(&self, reach: f32) -> (usize, Vec<[f32; 3]>) {
        let cols = (self.c.w / Self::STEP + 2) as usize;
        let rows = (self.c.h / Self::STEP + 2) as usize;
        let meets = |x: f32, y: f32| {
            let d = self.turn.of(v3((x - self.mid.x) / self.f, (self.mid.y - y) / self.f, 1.0));
            (d.y < -1e-4).then(|| {
                let t = -self.eye.at.y / d.y;
                (self.eye.at + d * t, t)
            })
        };
        let light = (0..rows * cols)
            .map(|i| {
                let (x, y) = ((i % cols) as i32 * Self::STEP, (i / cols) as i32 * Self::STEP);
                match meets(x as f32, y as f32).or_else(|| meets(x as f32, (y + Self::STEP) as f32)) {
                    Some((p, t)) if t < reach => self.light(p, V3::UP),
                    _ => self.air.calm,
                }
            })
            .collect();
        (cols, light)
    }

    /// Flat ground at height 0. `paint` gets the place in the world and gives the colour there, or
    /// nothing where there is no ground.
    pub fn ground(&mut self, reach: f32, mut paint: impl FnMut(f32, f32) -> Option<[f32; 3]>) {
        let (w, h) = (self.c.w, self.c.h);
        let high = self.eye.at.y;
        let fog = self.air.fog;
        const STEP: i32 = Painter::STEP;
        let (cols, light) = self.floor_light(reach);
        let ray = |x: f32, y: f32| self.turn.of(v3((x - self.mid.x) / self.f, (self.mid.y - y) / self.f, 1.0));
        let meets = |x: f32, y: f32| {
            let d = ray(x, y);
            (d.y < -1e-4).then(|| {
                let t = -high / d.y;
                (self.eye.at + d * t, t)
            })
        };
        let start = (self.horizon().floor().max(0.0) as i32).min(h);
        let mut done: Vec<(usize, [u8; 3])> = Vec::with_capacity(w as usize);
        for y in start..h {
            let Some((p, t)) = meets(0.5, y as f32 + 0.5) else { continue };
            if t <= NEAR || t > reach {
                continue;
            }
            let across = ray(1.5, y as f32 + 0.5) * t - ray(0.5, y as f32 + 0.5) * t;
            let iz = 1.0 / t;
            let haze = self.haze(t);
            let row = (y * w) as usize;
            let (ly, fy) = ((y / STEP) as usize, (y % STEP) as f32 / STEP as f32);
            done.clear();
            for x in 0..w {
                let i = row + x as usize;
                if self.depth[i] >= iz {
                    continue;
                }
                let q = p + across * x as f32;
                let Some(c) = paint(q.x, q.z) else { continue };
                let (lx, fx) = ((x / STEP) as usize, (x % STEP) as f32 / STEP as f32);
                let (a, b) = (ly * cols + lx, (ly + 1) * cols + lx);
                let out: [u8; 3] = std::array::from_fn(|k| {
                    let top = light[a][k] + (light[a + 1][k] - light[a][k]) * fx;
                    let low = light[b][k] + (light[b + 1][k] - light[b][k]) * fx;
                    let v = c[k] * (top + (low - top) * fy) * self.tint[k];
                    ((v + (fog[k] - v) * haze).clamp(0.0, 1.0) * 255.0) as u8
                });
                done.push((i, out));
            }
            for (i, o) in &done {
                self.c.px[*i] = [o[0], o[1], o[2], 255];
                self.depth[*i] = iz;
            }
        }
    }

    /// Turns everything that has been drawn below the horizon into a reflection on a surface at
    /// height 0. `wave` gives, for a place, how far the picture is shifted (in metres), how clear
    /// the mirror is and the colour of the surface itself; a `lit` surface also shows the light
    /// that falls on it. After this, real things can be drawn.
    pub fn mirror(&mut self, lit: bool, mut wave: impl FnMut(f32, f32) -> (f32, f32, [f32; 3])) {
        let (cols, light) = if lit { self.floor_light(self.air.far * 1.6) } else { (0, Vec::new()) };
        let (w, h) = (self.c.w, self.c.h);
        let high = self.eye.at.y;
        let ray = |x: f32, y: f32| self.turn.of(v3((x - self.mid.x) / self.f, (self.mid.y - y) / self.f, 1.0));
        let start = (self.horizon().floor().max(0.0) as i32).min(h);
        let mut line: Vec<Ink> = Vec::with_capacity(w as usize);
        let fog = self.air.fog;
        for y in start..h {
            let d = ray(0.5, y as f32 + 0.5);
            let row = (y * w) as usize;
            if d.y > -1e-4 {
                continue;
            }
            let t = -high / d.y;
            let p = self.eye.at + d * t;
            let across = ray(1.5, y as f32 + 0.5) * t - ray(0.5, y as f32 + 0.5) * t;
            let iz = 1.0 / t;
            let haze = self.haze(t);
            line.clear();
            line.extend_from_slice(&self.c.px[row..row + w as usize]);
            for x in 0..w {
                let i = row + x as usize;
                let q = p + across * x as f32;
                let (off, clear, mut own) = wave(q.x, q.z);
                if lit {
                    let (lx, ly) = ((x / Self::STEP) as usize, (y / Self::STEP) as usize);
                    let (fx, fy) = ((x % Self::STEP) as f32 / Self::STEP as f32, (y % Self::STEP) as f32 / Self::STEP as f32);
                    let (a, b) = (ly * cols + lx, (ly + 1) * cols + lx);
                    for (k, v) in own.iter_mut().enumerate() {
                        let top = light[a][k] + (light[a + 1][k] - light[a][k]) * fx;
                        let low = light[b][k] + (light[b + 1][k] - light[b][k]) * fx;
                        *v *= top + (low - top) * fy;
                    }
                }
                let from = (x + (off * self.f * iz) as i32).clamp(0, w - 1) as usize;
                let seen = line[from];
                let clear = clear * (1.0 - haze);
                let out = &mut self.c.px[i];
                for k in 0..3 {
                    let base = own[k] + (fog[k] - own[k]) * haze;
                    let v = base * 255.0 * (1.0 - clear) + f32::from(seen[k]) * clear;
                    out[k] = v.clamp(0.0, 255.0) as u8;
                }
                self.depth[i] = iz;
            }
        }
    }

    /// Dark patch on the ground under something.
    pub fn stain(&mut self, at: V3, rx: f32, rz: f32, force: f32) {
        let at = v3(at.x, 0.004, at.z);
        let Some((_, z)) = self.spot(at) else { return };
        if z > self.air.far * 1.8 {
            return;
        }
        let force = force * (1.0 - self.haze(z));
        let ring: Vec<Vec2> = (0..12)
            .filter_map(|i| {
                let a = i as f32 / 12.0 * std::f32::consts::TAU;
                self.spot(at + v3(a.cos() * rx, 0.0, a.sin() * rz)).map(|s| s.0)
            })
            .collect();
        if ring.len() < 12 {
            return;
        }
        let near = 1.0 / (z - rx.max(rz) - 0.3).max(NEAR);
        let (w, depth) = (self.c.w, &*self.depth);
        let mut hits = Vec::new();
        self.c.poly(&ring, |x, y| {
            let i = (y * w + x) as usize;
            if depth[i] < near {
                hits.push(i);
            }
            None
        });
        let k = (256.0 * (1.0 - force)) as u32;
        for i in hits {
            let p = &mut self.c.px[i];
            for v in &mut p[..3] {
                *v = ((u32::from(*v) * k) >> 8) as u8;
            }
        }
    }

    /// Fog that lies on the ground between `at` and the camera: rows of slow, thin cloud.
    pub fn mist(&mut self, y0: i32, y1: i32, z: f32, force: f32, drift: f32, color: Ink) {
        let iz = 1.0 / z;
        let g = crate::tale::canvas::Grain::get();
        for y in y0.max(0)..y1.min(self.c.h) {
            let k = (y - y0) as f32 / (y1 - y0).max(1) as f32;
            let body = (4.0 * k * (1.0 - k)) * force;
            for x in 0..self.c.w {
                let i = (y * self.c.w + x) as usize;
                if self.depth[i] >= iz {
                    continue;
                }
                let n = g.at((x as f32 * 0.6 + drift) as i32, (y as f32 * 1.7 + z * 40.0) as i32);
                let a = body * (n * 1.9 - 0.45);
                if a > 0.0 {
                    let a = ((a * 6.0 + bayer(x, y) - 0.3).floor() / 6.0).clamp(0.0, 0.9);
                    self.c.px[i] = crate::tale::canvas::mix_ink(self.c.px[i], color, a);
                }
            }
        }
    }
}

/// Fifteen bits of colour with the dither pattern of the old console.
pub fn crush(c: &mut Canvas) {
    let w = c.w.max(1) as usize;
    for (y, row) in c.px.chunks_exact_mut(w).enumerate() {
        let add: [i32; 4] = std::array::from_fn(|x| (bayer(x as i32, y as i32) * 8.0) as i32 - 3);
        for (x, p) in row.iter_mut().enumerate() {
            let a = add[x & 3];
            for v in &mut p[..3] {
                let q = (i32::from(*v) + a).clamp(0, 255) >> 3;
                *v = (q << 3 | q >> 2) as u8;
            }
        }
    }
}

/// Slow, irregular movement of a hand-held camera.
pub fn sway(t: f32, seed: f32) -> V3 {
    v3(noise1(t * 0.31 + seed * 50.0), noise1(t * 0.27 + seed * 80.0 + 30.0), noise1(t * 0.23 + seed * 20.0 + 60.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_are_undone_by_their_inverse() {
        let t = Turn::yaw(0.7).then(&Turn::pitch(-0.4)).then(&Turn::roll(0.2));
        let v = v3(0.3, -1.2, 2.0);
        assert!((t.back(t.of(v)) - v).len() < 1e-5);
    }

    #[test]
    fn the_camera_sees_its_target_in_the_middle_of_the_lens() {
        let eye = Eye::aim(v3(2.0, 1.5, -3.0), v3(-1.0, 0.8, 6.0), 1.4, 1.0);
        let (mut c, mut depth) = (Canvas::new(400, 240), Vec::new());
        let air = Air { fog: [0.5; 3], far: 20.0, calm: [1.0; 3], moon: [0.0; 3], moon_from: V3::UP };
        let p = Painter::new(&mut c, &mut depth, eye, air, 120.0);
        let (at, z) = p.spot(v3(-1.0, 0.8, 6.0)).expect("in front of the camera");
        assert!((at - vec2(320.0, 120.0)).length() < 0.6, "{at:?}");
        assert!(z > 9.0);
    }

    #[test]
    fn numbers_are_cut_like_floor_does_it() {
        for i in -4000..4000 {
            assert_eq!(whole(i as f32), i);
            let x = i as f32 * 0.37 + 0.011;
            assert_eq!(whole(x), x.floor() as i32, "{x}");
            assert_eq!(nearest(x), (x + 0.5).floor() as i32, "{x}");
        }
        assert!(nearest(1.0e9) >= 100_000 && nearest(-1.0e9) <= -99_999);
    }

    #[test]
    fn closer_faces_hide_farther_ones() {
        let (mut c, mut depth) = (Canvas::new(64, 64), Vec::new());
        let air = Air { fog: [0.0; 3], far: 900.0, calm: [1.25; 3], moon: [0.0; 3], moon_from: V3::UP };
        let eye = Eye { at: V3::ZERO, yaw: 0.0, pitch: 0.0, zoom: 1.0, side: 0.0 };
        let mut p = Painter::new(&mut c, &mut depth, eye, air, 0.0);
        let skins = [Skin::new(1, 1, |_, _| [250, 0, 0, 255]), Skin::new(1, 1, |_, _| [0, 250, 0, 255])];
        let wall = |skin| {
            let mut m = Mesh::default();
            m.quad([v3(-9.0, 9.0, 0.0), v3(9.0, 9.0, 0.0), v3(9.0, -9.0, 0.0), v3(-9.0, -9.0, 0.0)], [[0.0; 2]; 4], skin);
            m
        };
        p.mesh(&wall(0), &Place::new(v3(0.0, 0.0, 3.0), Turn::NONE), &skins);
        p.mesh(&wall(1), &Place::new(v3(0.0, 0.0, 6.0), Turn::NONE), &skins);
        assert!(c.get(32, 32)[0] > 200 && c.get(32, 32)[1] == 0);
    }
}
