//! Mesh containers and the handful of parametric builders used for props and scenery.

use super::math::*;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Vert {
    pub p: [f32; 3],
    pub n: [f32; 3],
    /// Linear-ish albedo (stored as sqrt) in rgb, specular strength in a.
    pub c: [u8; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct SkinVert {
    pub p: [f32; 3],
    pub n: [f32; 3],
    pub c: [u8; 4],
    pub bones: [u8; 4],
    pub weights: [u8; 4],
}

#[derive(Clone, Debug, Default)]
pub struct Mesh<T> {
    pub v: Vec<T>,
    pub i: Vec<u32>,
}

pub type RigidMesh = Mesh<Vert>;
pub type SkinMesh = Mesh<SkinVert>;

pub fn pack_color(rgb: V3, spec: f32) -> [u8; 4] {
    let e = |c: f32| (sat(c).sqrt() * 255.0) as u8;
    [e(rgb.x), e(rgb.y), e(rgb.z), (sat(spec) * 255.0) as u8]
}

impl RigidMesh {
    fn push_tri(&mut self, a: V3, b: V3, c: V3, col: [u8; 4], out: V3) {
        let mut n = (b - a).cross(c - a).norm();
        if n.dot(out) < 0.0 {
            n = -n;
        }
        let k = self.v.len() as u32;
        for p in [a, b, c] {
            self.v.push(Vert {
                p: p.arr(),
                n: n.arr(),
                c: col,
            });
        }
        self.i.extend_from_slice(&[k, k + 1, k + 2]);
    }

    fn push_quad(&mut self, a: V3, b: V3, c: V3, d: V3, col: [u8; 4], out: V3) {
        self.push_tri(a, b, c, col, out);
        self.push_tri(a, c, d, col, out);
    }

    /// Prism from a convex-ish outline in the XY plane, bevelled front and back, thickness along `z`.
    pub fn prism(&mut self, outline: &[(f32, f32)], half: f32, bevel: f32, col: [u8; 4], xf: &Xf) {
        let n = outline.len();
        let c = outline.iter().fold(V3::ZERO, |a, p| a + v3(p.0, p.1, 0.0)) / n as f32;
        let at = |i: usize, z: f32, inset: f32| {
            let p = v3(outline[i % n].0, outline[i % n].1, 0.0);
            let q = p + (c - p).norm_or(V3::ZERO) * inset;
            xf.pt(v3(q.x, q.y, z))
        };
        let cf = xf.pt(v3(c.x, c.y, half));
        let cb = xf.pt(v3(c.x, c.y, -half));
        let fwd = xf.q.rot(V3::Z);
        for i in 0..n {
            let mid = (at(i, 0.0, 0.0) + at(i + 1, 0.0, 0.0)) * 0.5 - xf.pt(v3(c.x, c.y, 0.0));
            let s = half - bevel;
            self.push_quad(
                at(i, -s, 0.0),
                at(i + 1, -s, 0.0),
                at(i + 1, s, 0.0),
                at(i, s, 0.0),
                col,
                mid,
            );
            self.push_quad(
                at(i, s, 0.0),
                at(i + 1, s, 0.0),
                at(i + 1, half, bevel),
                at(i, half, bevel),
                col,
                mid + fwd * 0.1,
            );
            self.push_quad(
                at(i, -s, 0.0),
                at(i + 1, -s, 0.0),
                at(i + 1, -half, bevel),
                at(i, -half, bevel),
                col,
                mid - fwd * 0.1,
            );
            self.push_tri(cf, at(i, half, bevel), at(i + 1, half, bevel), col, fwd);
            self.push_tri(cb, at(i, -half, bevel), at(i + 1, -half, bevel), col, -fwd);
        }
    }

    /// Surface of revolution around local `+y`; `profile` is `(radius, y)` from bottom to top.
    pub fn lathe(&mut self, profile: &[(f32, f32)], sides: usize, col: [u8; 4], xf: &Xf) {
        let base = self.v.len() as u32;
        for (k, &(r, y)) in profile.iter().enumerate() {
            let (r0, y0) = profile[k.saturating_sub(1)];
            let (r1, y1) = profile[(k + 1).min(profile.len() - 1)];
            let slope = v3(y1 - y0, r0 - r1, 0.0).norm_or(V3::X);
            for s in 0..=sides {
                let (sn, cs) = (s as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
                self.v.push(Vert {
                    p: xf.pt(v3(cs * r, y, sn * r)).arr(),
                    n: xf.q.rot(v3(cs * slope.x, slope.y, sn * slope.x)).arr(),
                    c: col,
                });
            }
        }
        let w = sides as u32 + 1;
        for k in 0..profile.len() as u32 - 1 {
            for s in 0..sides as u32 {
                let a = base + k * w + s;
                self.i
                    .extend_from_slice(&[a, a + 1, a + w, a + 1, a + w + 1, a + w]);
            }
        }
    }
}

/// Unit hexagonal basalt column: radius 1, top at `y = 0`, bottom at `y = -1`, chamfered top edge.
pub fn hex_column() -> RigidMesh {
    let mut m = RigidMesh::default();
    let col = pack_color(v3(0.075, 0.07, 0.078), 0.35);
    let ring = |r: f32, y: f32, i: usize| {
        let a = i as f32 / 6.0 * std::f32::consts::TAU;
        v3(a.cos() * r, y, a.sin() * r)
    };
    for i in 0..6 {
        let mid = ring(1.0, 0.0, i) + ring(1.0, 0.0, i + 1);
        m.push_quad(
            ring(1.0, -1.0, i),
            ring(1.0, -1.0, i + 1),
            ring(1.0, -0.03, i + 1),
            ring(1.0, -0.03, i),
            col,
            mid,
        );
        m.push_quad(
            ring(1.0, -0.03, i),
            ring(1.0, -0.03, i + 1),
            ring(0.9, 0.0, i + 1),
            ring(0.9, 0.0, i),
            col,
            mid + V3::Y,
        );
        m.push_tri(
            V3::ZERO,
            ring(0.9, 0.0, i),
            ring(0.9, 0.0, i + 1),
            col,
            V3::Y,
        );
    }
    m
}

/// Jagged boulder: a displaced icosphere-ish lat/long ball of unit radius.
pub fn boulder(seed: f32) -> RigidMesh {
    let mut m = RigidMesh::default();
    let col = pack_color(v3(0.07, 0.062, 0.07), 0.3);
    let (nu, nv) = (14usize, 9usize);
    let p = |u: usize, v: usize| {
        let a = (u % nu) as f32 / nu as f32 * std::f32::consts::TAU;
        let b = v as f32 / nv as f32 * std::f32::consts::PI;
        let d = v3(a.cos() * b.sin(), b.cos(), a.sin() * b.sin());
        let r = 0.82
            + 0.42 * perlin3(d * 1.7 + v3(seed, 0.0, 0.0), 0)
            + 0.2 * perlin3(d * 4.0 + v3(0.0, seed, 0.0), 0);
        d * r
    };
    for v in 0..nv {
        for u in 0..nu {
            let c = p(u, v) + p(u + 1, v + 1);
            m.push_quad(p(u, v), p(u + 1, v), p(u + 1, v + 1), p(u, v + 1), col, c);
        }
    }
    m
}
