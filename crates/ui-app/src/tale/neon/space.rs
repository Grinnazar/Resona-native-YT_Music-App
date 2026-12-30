//! A little geometry: metres, z points up.

use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl From<[f32; 3]> for V3 {
    fn from(a: [f32; 3]) -> Self {
        v3(a[0], a[1], a[2])
    }
}

impl V3 {
    pub fn arr(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    /// With a fourth number behind it.
    pub fn with(self, w: f32) -> [f32; 4] {
        [self.x, self.y, self.z, w]
    }

    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }

    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn unit(self) -> V3 {
        let l = self.len();
        if l > 1e-6 { self * (1.0 / l) } else { v3(0.0, 0.0, 1.0) }
    }

    pub fn lerp(self, o: V3, k: f32) -> V3 {
        self + (o - self) * k
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl AddAssign for V3 {
    fn add_assign(&mut self, o: V3) {
        *self = *self + o;
    }
}

impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        self * -1.0
    }
}

/// A turn, as w, x, y, z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat(pub [f32; 4]);

impl Default for Quat {
    fn default() -> Self {
        Quat([1.0, 0.0, 0.0, 0.0])
    }
}

impl Quat {
    pub fn about(axis: V3, angle: f32) -> Self {
        let (s, c) = (angle * 0.5).sin_cos();
        let a = axis.unit() * s;
        Quat([c, a.x, a.y, a.z])
    }

    pub fn yaw(angle: f32) -> Self {
        Self::about(v3(0.0, 0.0, 1.0), angle)
    }

    pub fn unit(self) -> Self {
        let q = self.0;
        let l = q.iter().map(|v| v * v).sum::<f32>().sqrt();
        if l > 1e-6 { Quat(q.map(|v| v / l)) } else { Quat::default() }
    }

    /// The short way from one turn to another.
    pub fn blend(self, o: Quat, k: f32) -> Self {
        let near = self.0.iter().zip(&o.0).map(|(a, b)| a * b).sum::<f32>() < 0.0;
        let s = if near { -1.0 } else { 1.0 };
        Quat(std::array::from_fn(|i| self.0[i] + (o.0[i] * s - self.0[i]) * k)).unit()
    }

    pub fn turn(self, v: V3) -> V3 {
        let [w, x, y, z] = self.0;
        let u = v3(x, y, z);
        let t = u.cross(v) * 2.0;
        v + t * w + u.cross(t)
    }
}

impl Mul for Quat {
    type Output = Quat;
    fn mul(self, o: Quat) -> Quat {
        let ([a, b, c, d], [e, f, g, h]) = (self.0, o.0);
        Quat([a * e - b * f - c * g - d * h, a * f + b * e + c * h - d * g, a * g - b * h + c * e + d * f, a * h + b * g - c * f + d * e])
    }
}

/// Place, turn and size: three rows of four numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place(pub [[f32; 4]; 3]);

impl Default for Place {
    fn default() -> Self {
        Self::new(V3::default(), Quat::default(), 1.0)
    }
}

impl Place {
    pub fn new(at: V3, q: Quat, size: f32) -> Self {
        Self::stretched(at, q, v3(size, size, size))
    }

    pub fn stretched(at: V3, q: Quat, size: V3) -> Self {
        let (x, y, z) = (q.turn(v3(size.x, 0.0, 0.0)), q.turn(v3(0.0, size.y, 0.0)), q.turn(v3(0.0, 0.0, size.z)));
        Place([[x.x, y.x, z.x, at.x], [x.y, y.y, z.y, at.y], [x.z, y.z, z.z, at.z]])
    }

    pub fn point(&self, p: V3) -> V3 {
        let r = |i: usize| self.0[i][0] * p.x + self.0[i][1] * p.y + self.0[i][2] * p.z + self.0[i][3];
        v3(r(0), r(1), r(2))
    }
}

impl Mul for Place {
    type Output = Place;
    fn mul(self, o: Place) -> Place {
        let (a, b) = (self.0, o.0);
        Place(std::array::from_fn(|i| {
            std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j] + if j == 3 { a[i][3] } else { 0.0 })
        }))
    }
}

/// Where the camera stands and what it looks at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eye {
    pub at: V3,
    pub look: V3,
    /// Tilt of the head.
    pub roll: f32,
    /// Height of the view as an angle.
    pub open: f32,
}

impl Default for Eye {
    fn default() -> Self {
        Self { at: v3(0.0, -10.0, 1.7), look: v3(0.0, 0.0, 1.7), roll: 0.0, open: 0.85 }
    }
}

pub const NEAR: f32 = 0.08;
pub const FAR: f32 = 900.0;

impl Eye {
    pub fn mix(&self, o: &Eye, k: f32) -> Eye {
        let l = |a: f32, b: f32| a + (b - a) * k;
        Eye { at: self.at.lerp(o.at, k), look: self.look.lerp(o.look, k), roll: l(self.roll, o.roll), open: l(self.open, o.open) }
    }

    /// Right, up and forward.
    pub fn axes(&self) -> [V3; 3] {
        let f = (self.look - self.at).unit();
        let side = f.cross(v3(0.0, 0.0, 1.0));
        // Straight up or down there is no side; then the picture's top is y.
        let r = if side.len() > 1e-3 { side.unit() } else { v3(1.0, 0.0, 0.0) };
        let u = r.cross(f);
        let (s, c) = self.roll.sin_cos();
        [r * c + u * s, u * c - r * s, f]
    }

    /// From the world to the screen, column by column. `flip`: seen in a mirror on the floor at that height.
    pub fn matrix(&self, aspect: f32, flip: Option<f32>) -> [f32; 16] {
        let [r, u, f] = self.axes();
        let k = 1.0 / (self.open * 0.5).tan();
        let (a, b) = ((FAR + NEAR) / (NEAR - FAR), 2.0 * FAR * NEAR / (NEAR - FAR));
        // Rows: x, y, depth, w.
        let row = |v: V3, k: f32| [v.x * k, v.y * k, v.z * k, -v.dot(self.at) * k];
        let (x, y, w) = (row(r, k / aspect.max(0.01)), row(u, k), row(f, 1.0));
        let z: [f32; 4] = std::array::from_fn(|i| -a * w[i] + if i == 3 { b } else { 0.0 });
        let mut m = [x, y, z, w];
        if let Some(h) = flip {
            for r in &mut m {
                r[3] += r[2] * 2.0 * h;
                r[2] = -r[2];
            }
        }
        std::array::from_fn(|i| m[i % 4][i / 4])
    }

    /// Where a point is on the screen, from -1 to 1, and how far away.
    #[cfg(test)]
    pub fn see(&self, p: V3, aspect: f32) -> [f32; 3] {
        let [r, u, f] = self.axes();
        let d = p - self.at;
        let far = d.dot(f);
        let k = 1.0 / ((self.open * 0.5).tan() * far.max(1e-3));
        [d.dot(r) * k / aspect.max(0.01), d.dot(u) * k, far]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matrix_and_the_eye_agree_and_a_mirror_shows_the_other_side() {
        let eye = Eye { at: v3(1.0, -8.0, 2.0), look: v3(0.0, 1.0, 3.0), roll: 0.2, open: 0.9 };
        let through = |m: &[f32; 16], p: V3| {
            let q = p.with(1.0);
            let r: [f32; 4] = std::array::from_fn(|i| (0..4).map(|j| m[j * 4 + i] * q[j]).sum());
            [r[0] / r[3], r[1] / r[3], r[3]]
        };
        let (m, mirror) = (eye.matrix(1.6, None), eye.matrix(1.6, Some(0.5)));
        for p in [v3(0.0, 0.0, 2.0), v3(3.0, 4.0, 1.0), v3(-2.0, 9.0, 6.0)] {
            let (a, b) = (through(&m, p), eye.see(p, 1.6));
            assert!(a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-3), "{a:?} {b:?}");
            let (a, b) = (through(&mirror, p), eye.see(v3(p.x, p.y, 1.0 - p.z), 1.6));
            assert!(a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-3), "{a:?} {b:?}");
        }
    }

    #[test]
    fn turns_follow_each_other() {
        let (a, b) = (Quat::yaw(0.7), Quat::about(v3(1.0, 0.0, 0.0), -0.4));
        let p = v3(0.3, 2.0, -1.0);
        assert!(((a * b).turn(p) - a.turn(b.turn(p))).len() < 1e-5);
        let (m, n) = (Place::new(v3(1.0, 2.0, 3.0), a, 2.0), Place::new(v3(-1.0, 0.5, 0.0), b, 0.5));
        assert!(((m * n).point(p) - m.point(n.point(p))).len() < 1e-5);
    }
}
