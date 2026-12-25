//! Small dependency-free 3D math kit for the artwork stage (vectors, quaternions, springs, noise).
//!
//! Convention: `x` right, `y` up, `z` *into* the scene. A character with no yaw faces `+z`.

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
    pub const ZERO: V3 = v3(0.0, 0.0, 0.0);
    pub const X: V3 = v3(1.0, 0.0, 0.0);
    pub const Y: V3 = v3(0.0, 1.0, 0.0);
    pub const Z: V3 = v3(0.0, 0.0, 1.0);

    #[inline]
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    #[inline]
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    #[inline]
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    /// Unit vector, or `+y` when degenerate.
    #[inline]
    pub fn norm(self) -> V3 {
        let l = self.len();
        if l > 1e-7 { self * (1.0 / l) } else { V3::Y }
    }
    #[inline]
    pub fn norm_or(self, fallback: V3) -> V3 {
        let l = self.len();
        if l > 1e-5 { self * (1.0 / l) } else { fallback }
    }
    #[inline]
    pub fn lerp(self, o: V3, t: f32) -> V3 {
        self + (o - self) * t
    }
    /// Component-wise product.
    #[inline]
    pub fn mul(self, o: V3) -> V3 {
        v3(self.x * o.x, self.y * o.y, self.z * o.z)
    }
    #[cfg(test)]
    #[inline]
    pub fn flip_x(self) -> V3 {
        v3(-self.x, self.y, self.z)
    }
    #[inline]
    pub fn arr(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

impl Add for V3 {
    type Output = V3;
    #[inline]
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    #[inline]
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    #[inline]
    fn mul(self, s: f32) -> V3 {
        v3(self.x * s, self.y * s, self.z * s)
    }
}
impl Div<f32> for V3 {
    type Output = V3;
    #[inline]
    fn div(self, s: f32) -> V3 {
        self * (1.0 / s)
    }
}
impl Neg for V3 {
    type Output = V3;
    #[inline]
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}
impl AddAssign for V3 {
    #[inline]
    fn add_assign(&mut self, o: V3) {
        *self = *self + o;
    }
}
impl SubAssign for V3 {
    #[inline]
    fn sub_assign(&mut self, o: V3) {
        *self = *self - o;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Default for Quat {
    fn default() -> Self {
        Self::ID
    }
}

impl Quat {
    pub const ID: Quat = Quat {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    #[inline]
    pub fn axis(axis: V3, angle: f32) -> Quat {
        let (s, c) = (angle * 0.5).sin_cos();
        Quat {
            x: axis.x * s,
            y: axis.y * s,
            z: axis.z * s,
            w: c,
        }
    }
    /// Pitch: positive leans `+y` towards `+z` (a forward bow).
    #[inline]
    pub fn rx(a: f32) -> Quat {
        Quat::axis(V3::X, a)
    }
    /// Yaw: positive turns `+z` towards `+x`.
    #[inline]
    pub fn ry(a: f32) -> Quat {
        Quat::axis(V3::Y, a)
    }
    /// Roll: positive leans `+y` towards `-x`.
    #[inline]
    pub fn rz(a: f32) -> Quat {
        Quat::axis(V3::Z, a)
    }
    /// Yaw, then pitch, then roll (applied to the vector in reverse order).
    #[inline]
    pub fn ypr(yaw: f32, pitch: f32, roll: f32) -> Quat {
        Quat::ry(yaw) * Quat::rx(pitch) * Quat::rz(roll)
    }
    #[inline]
    pub fn conj(self) -> Quat {
        Quat {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }
    #[inline]
    pub fn rot(self, v: V3) -> V3 {
        let u = v3(self.x, self.y, self.z);
        let t = u.cross(v) * 2.0;
        v + t * self.w + u.cross(t)
    }
    #[inline]
    pub fn normalized(self) -> Quat {
        let l = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if l < 1e-8 {
            return Quat::ID;
        }
        let i = 1.0 / l;
        Quat {
            x: self.x * i,
            y: self.y * i,
            z: self.z * i,
            w: self.w * i,
        }
    }
    /// Shortest-path normalized lerp.
    #[inline]
    pub fn nlerp(self, o: Quat, t: f32) -> Quat {
        let d = self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w;
        let s = if d < 0.0 { -1.0 } else { 1.0 };
        let k = 1.0 - t;
        Quat {
            x: self.x * k + o.x * t * s,
            y: self.y * k + o.y * t * s,
            z: self.z * k + o.z * t * s,
            w: self.w * k + o.w * t * s,
        }
        .normalized()
    }
    /// Rotation whose matrix columns are the given orthonormal axes.
    pub fn from_axes(x: V3, y: V3, z: V3) -> Quat {
        let tr = x.x + y.y + z.z;
        let q = if tr > 0.0 {
            let s = (tr + 1.0).sqrt() * 2.0;
            Quat {
                w: 0.25 * s,
                x: (y.z - z.y) / s,
                y: (z.x - x.z) / s,
                z: (x.y - y.x) / s,
            }
        } else if x.x > y.y && x.x > z.z {
            let s = (1.0 + x.x - y.y - z.z).max(1e-9).sqrt() * 2.0;
            Quat {
                w: (y.z - z.y) / s,
                x: 0.25 * s,
                y: (y.x + x.y) / s,
                z: (z.x + x.z) / s,
            }
        } else if y.y > z.z {
            let s = (1.0 + y.y - x.x - z.z).max(1e-9).sqrt() * 2.0;
            Quat {
                w: (z.x - x.z) / s,
                x: (y.x + x.y) / s,
                y: 0.25 * s,
                z: (z.y + y.z) / s,
            }
        } else {
            let s = (1.0 + z.z - x.x - y.y).max(1e-9).sqrt() * 2.0;
            Quat {
                w: (x.y - y.x) / s,
                x: (z.x + x.z) / s,
                y: (z.y + y.z) / s,
                z: 0.25 * s,
            }
        };
        q.normalized()
    }
    /// Rotation taking the orthonormal pair `(a0, b0)` onto `(a1, ~b1)`; `b1` is re-orthogonalized.
    pub fn from_pairs(a0: V3, b0: V3, a1: V3, b1: V3) -> Quat {
        let b1 = (b1 - a1 * a1.dot(b1)).norm_or(any_perp(a1));
        let bind = Quat::from_axes(a0, b0, a0.cross(b0));
        let pose = Quat::from_axes(a1, b1, a1.cross(b1));
        pose * bind.conj()
    }
}

impl Mul for Quat {
    type Output = Quat;
    #[inline]
    fn mul(self, b: Quat) -> Quat {
        let a = self;
        Quat {
            w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
            x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
            y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
            z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        }
    }
}

pub fn any_perp(a: V3) -> V3 {
    let o = if a.y.abs() < 0.9 { V3::Y } else { V3::X };
    a.cross(o).norm()
}

/// Rigid transform: rotate, then translate.
#[derive(Clone, Copy, Debug, Default)]
pub struct Xf {
    pub q: Quat,
    pub p: V3,
}

impl Xf {
    #[inline]
    pub fn new(q: Quat, p: V3) -> Self {
        Self { q, p }
    }
    #[inline]
    pub fn pt(&self, v: V3) -> V3 {
        self.q.rot(v) + self.p
    }
}

/// Damped harmonic oscillator; `freq` in Hz, `damp` 1.0 = critically damped.
/// Sub-stepped so that stiff springs stay stable at low frame rates.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
}

impl Spring {
    pub fn at(x: f32) -> Self {
        Self { x, v: 0.0 }
    }
    #[inline]
    pub fn step(&mut self, target: f32, freq: f32, damp: f32, dt: f32) -> f32 {
        let w = freq * std::f32::consts::TAU;
        let n = ((dt * w / 0.35).ceil() as i32).clamp(1, 12);
        let h = dt / n as f32;
        for _ in 0..n {
            let a = (target - self.x) * w * w - self.v * 2.0 * damp * w;
            self.v += a * h;
            self.x += self.v * h;
        }
        self.x
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Spring3 {
    pub x: V3,
    pub v: V3,
}

impl Spring3 {
    pub fn at(x: V3) -> Self {
        Self { x, v: V3::ZERO }
    }
    #[inline]
    pub fn step(&mut self, target: V3, freq: f32, damp: f32, dt: f32) -> V3 {
        let w = freq * std::f32::consts::TAU;
        let n = ((dt * w / 0.35).ceil() as i32).clamp(1, 12);
        let h = dt / n as f32;
        for _ in 0..n {
            let a = (target - self.x) * (w * w) - self.v * (2.0 * damp * w);
            self.v += a * h;
            self.x += self.v * h;
        }
        self.x
    }
}

/// xorshift32 generator.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        let s = seed.wrapping_mul(0x9E37_79B1) ^ 0x6D2B_79F5;
        Self(if s == 0 { 0xA3C5_9AC3 } else { s })
    }
    #[inline]
    pub fn u(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// Uniform in `[0, 1)`.
    #[inline]
    pub fn f(&mut self) -> f32 {
        (self.u() >> 8) as f32 * (1.0 / 16_777_216.0)
    }
    /// Uniform in `[a, b)`.
    #[inline]
    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// Uniform in `[-1, 1)`.
    #[inline]
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
#[inline]
pub fn sat(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
#[inline]
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = sat((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
/// Frame-rate independent exponential approach factor.
#[inline]
pub fn approach(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}
/// Wraps an angle to `[-PI, PI]`.
#[inline]
pub fn wrap_pi(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (a + PI).rem_euclid(TAU) - PI
}

#[inline]
fn hash3(x: i32, y: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ (z as u32).wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5BD1_E995);
    h ^= h >> 15;
    h = h.wrapping_mul(0x27D4_EB2F);
    h ^ (h >> 16)
}

#[inline]
pub fn hash01(x: i32, y: i32, z: i32) -> f32 {
    (hash3(x, y, z) & 0x00FF_FFFF) as f32 / 16_777_216.0
}

#[inline]
fn grad(h: u32, x: f32, y: f32, z: f32) -> f32 {
    match h & 15 {
        0 | 12 => x + y,
        1 | 14 => -x + y,
        2 => x - y,
        3 => -x - y,
        4 => x + z,
        5 => -x + z,
        6 => x - z,
        7 => -x - z,
        8 => y + z,
        9 | 13 => -y + z,
        10 => y - z,
        _ => -y - z,
    }
}

/// Gradient noise in roughly `[-1, 1]`; lattice wraps every `period` cells (0 = no wrap).
pub fn perlin3(p: V3, period: i32) -> f32 {
    let (fx, fy, fz) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (x, y, z) = (p.x - fx, p.y - fy, p.z - fz);
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let w = |a: i32| if period > 0 { a.rem_euclid(period) } else { a };
    let f = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v, s) = (f(x), f(y), f(z));
    let g = |dx: i32, dy: i32, dz: i32| {
        grad(
            hash3(w(ix + dx), w(iy + dy), w(iz + dz)),
            x - dx as f32,
            y - dy as f32,
            z - dz as f32,
        )
    };
    let a = lerp(
        lerp(g(0, 0, 0), g(1, 0, 0), u),
        lerp(g(0, 1, 0), g(1, 1, 0), u),
        v,
    );
    let b = lerp(
        lerp(g(0, 0, 1), g(1, 0, 1), u),
        lerp(g(0, 1, 1), g(1, 1, 1), u),
        v,
    );
    lerp(a, b, s)
}

pub fn fbm3(p: V3, octaves: u32) -> f32 {
    let (mut v, mut a, mut q) = (0.0, 0.5, p);
    for _ in 0..octaves {
        v += a * perlin3(q, 0);
        q = q * 2.03 + v3(17.1, 31.7, 9.2);
        a *= 0.5;
    }
    v
}

/// Tiling Worley noise: `(F1, F2, id of nearest cell)`, distances in cell units.
pub fn worley3(p: V3, period: i32) -> (f32, f32, f32) {
    let (ix, iy, iz) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
    let w = |a: i32| if period > 0 { a.rem_euclid(period) } else { a };
    let (mut d1, mut d2, mut id) = (9.0_f32, 9.0_f32, 0.0);
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (cx, cy, cz) = (ix + dx, iy + dy, iz + dz);
                let h = hash3(w(cx), w(cy), w(cz));
                let o = v3(
                    (h & 1023) as f32 / 1023.0,
                    ((h >> 10) & 1023) as f32 / 1023.0,
                    ((h >> 20) & 1023) as f32 / 1023.0,
                );
                let d = (v3(cx as f32, cy as f32, cz as f32) + o - p).len();
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                    id = (h >> 7 & 255) as f32 / 255.0;
                } else if d < d2 {
                    d2 = d;
                }
            }
        }
    }
    (d1, d2, id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_axes_and_pairs_round_trip() {
        let q = Quat::ypr(0.7, -0.4, 1.1);
        let r = Quat::from_axes(q.rot(V3::X), q.rot(V3::Y), q.rot(V3::Z));
        let p = v3(0.3, -1.2, 2.0);
        assert!((q.rot(p) - r.rot(p)).len() < 1e-4);

        let a1 = v3(0.2, 0.9, -0.3).norm();
        let m = Quat::from_pairs(V3::X, V3::Z, a1, v3(1.0, 0.0, 0.4));
        assert!((m.rot(V3::X) - a1).len() < 1e-4);
    }

    #[test]
    fn positive_pitch_bows_forward_and_springs_settle() {
        assert!(Quat::rx(0.5).rot(V3::Y).z > 0.4);
        assert!(Quat::ry(0.5).rot(V3::Z).x > 0.4);
        let mut s = Spring::default();
        for _ in 0..240 {
            s.step(1.0, 6.0, 0.4, 1.0 / 30.0);
        }
        assert!((s.x - 1.0).abs() < 1e-3);
    }
}
