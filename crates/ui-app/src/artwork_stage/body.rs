//! Sculpts people (and one titan) as smooth signed-distance anatomy, then extracts a skinned mesh.

use super::frame::BONES;
use super::geom::{SkinMesh, SkinVert, pack_color};
use super::math::*;

/// Bone indices. Left is `-x`, right is `+x` for a character facing `+z`.
pub mod b {
    pub const PELVIS: usize = 0;
    pub const SPINE: usize = 1;
    pub const CHEST: usize = 2;
    pub const NECK: usize = 3;
    pub const HEAD: usize = 4;
    pub const CLAV: [usize; 2] = [5, 9];
    pub const UARM: [usize; 2] = [6, 10];
    pub const FARM: [usize; 2] = [7, 11];
    pub const HAND: [usize; 2] = [8, 12];
    pub const THIGH: [usize; 2] = [13, 17];
    pub const SHIN: [usize; 2] = [14, 18];
    pub const FOOT: [usize; 2] = [15, 19];
    pub const TOE: [usize; 2] = [16, 20];
    /// Hair pendulum chain used by the crowd's sculpted hair.
    pub const HAIR_A: usize = 21;
    pub const HAIR_B: usize = 22;
}

pub const PARENT: [usize; BONES] = [
    0, 0, 1, 2, 3, 2, 5, 6, 7, 2, 9, 10, 11, 0, 13, 14, 15, 0, 17, 18, 19, 4, 21, 0,
];

/// Bind-pose joint positions (T-pose, metres).
#[derive(Clone, Debug)]
pub struct Skeleton {
    pub j: [V3; BONES],
}

#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub shoulder: f32,
    pub chest: f32,
    pub waist: f32,
    pub hip: f32,
    pub limb: f32,
    pub leg: f32,
    pub female: bool,
}

pub const MALE: Build = Build {
    shoulder: 1.0,
    chest: 1.0,
    waist: 0.98,
    hip: 0.95,
    limb: 1.0,
    leg: 1.0,
    female: false,
};
pub const FEMALE: Build = Build {
    shoulder: 0.86,
    chest: 0.84,
    waist: 0.80,
    hip: 1.03,
    limb: 0.80,
    leg: 1.02,
    female: true,
};

impl Skeleton {
    pub fn new(bd: &Build) -> Self {
        let mut j = [V3::ZERO; BONES];
        let ly = |y: f32| 0.95 + (y - 0.95) * bd.leg;
        j[b::PELVIS] = v3(0.0, 0.98, 0.0);
        j[b::SPINE] = v3(0.0, 1.09, 0.005);
        j[b::CHEST] = v3(0.0, 1.26, -0.005);
        j[b::NECK] = v3(0.0, 1.515, -0.015);
        j[b::HEAD] = v3(0.0, 1.60, 0.0);
        j[b::HAIR_A] = v3(0.0, 1.70, -0.085);
        j[b::HAIR_B] = v3(0.0, 1.50, -0.125);
        for (s, sx) in [(0, -1.0), (1, 1.0)] {
            let sh = 0.182 * bd.shoulder;
            j[b::CLAV[s]] = v3(sx * 0.03, 1.462, 0.0);
            j[b::UARM[s]] = v3(sx * sh, 1.458, -0.012);
            j[b::FARM[s]] = v3(sx * (sh + 0.285), 1.458, -0.012);
            j[b::HAND[s]] = v3(sx * (sh + 0.545), 1.458, -0.006);
            j[b::THIGH[s]] = v3(sx * 0.094 * bd.hip, 0.945, 0.0);
            j[b::SHIN[s]] = v3(sx * 0.104 * bd.hip, ly(0.515), 0.008);
            j[b::FOOT[s]] = v3(sx * 0.108 * bd.hip, ly(0.095), -0.018);
            j[b::TOE[s]] = v3(sx * 0.112 * bd.hip, ly(0.032), 0.118);
        }
        Self { j }
    }
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    Capsule {
        a: V3,
        b: V3,
        ra: f32,
        rb: f32,
    },
    Ellipsoid {
        c: V3,
        r: V3,
        q: Quat,
    },
    /// Garment: everything sculpted so far, inflated and cut to a height band with an open front.
    Shell {
        off: f32,
        y0: f32,
        y1: f32,
        open: f32,
        xmax: f32,
    },
}

#[derive(Clone, Copy, Debug)]
struct Prim {
    bone: usize,
    shape: Shape,
    k: f32,
    col: V3,
    spec: f32,
    /// Fabric fold / rock displacement amplitude (metres).
    rough: f32,
    freq: f32,
}

#[derive(Clone, Copy)]
struct Mat {
    col: V3,
    spec: f32,
    rough: f32,
    freq: f32,
}

const fn mat(r: f32, g: f32, bl: f32, spec: f32, rough: f32, freq: f32) -> Mat {
    Mat {
        col: v3(r, g, bl),
        spec,
        rough,
        freq,
    }
}

const SKIN: Mat = mat(0.34, 0.20, 0.145, 0.22, 0.0, 1.0);
const LEATHER: Mat = mat(0.034, 0.029, 0.031, 0.50, 0.0040, 15.0);
const DENIM: Mat = mat(0.040, 0.046, 0.066, 0.10, 0.0065, 11.0);
const TEE: Mat = mat(0.032, 0.030, 0.034, 0.08, 0.0060, 9.0);
const HAIR: Mat = mat(0.045, 0.026, 0.017, 0.35, 0.010, 14.0);
const ROCK: Mat = mat(0.05, 0.045, 0.05, 0.25, 0.022, 7.0);

struct Sculpt {
    prims: Vec<Prim>,
}

impl Sculpt {
    fn cap(&mut self, bone: usize, m: Mat, a: V3, c: V3, ra: f32, rb: f32, k: f32) {
        self.prims.push(Prim {
            bone,
            shape: Shape::Capsule { a, b: c, ra, rb },
            k,
            col: m.col,
            spec: m.spec,
            rough: m.rough,
            freq: m.freq,
        });
    }
    fn ell(&mut self, bone: usize, m: Mat, c: V3, r: V3, k: f32) {
        self.ell_q(bone, m, c, r, Quat::ID, k);
    }
    fn ell_q(&mut self, bone: usize, m: Mat, c: V3, r: V3, q: Quat, k: f32) {
        self.prims.push(Prim {
            bone,
            shape: Shape::Ellipsoid { c, r, q },
            k,
            col: m.col,
            spec: m.spec,
            rough: m.rough,
            freq: m.freq,
        });
    }
    fn shell(&mut self, m: Mat, off: f32, y0: f32, y1: f32, open: f32, xmax: f32) {
        self.prims.push(Prim {
            bone: b::CHEST,
            shape: Shape::Shell {
                off,
                y0,
                y1,
                open,
                xmax,
            },
            k: 0.004,
            col: m.col,
            spec: m.spec,
            rough: m.rough,
            freq: m.freq,
        });
    }
}

fn smin(a: f32, c: f32, k: f32) -> f32 {
    let h = (k - (a - c).abs()).max(0.0) / k.max(1e-5);
    a.min(c) - h * h * k * 0.25
}

impl Prim {
    /// Signed distance ignoring blending; `run` is the union of everything before this primitive.
    fn dist(&self, p: V3, run: f32) -> f32 {
        let d = match self.shape {
            Shape::Capsule { a, b, ra, rb } => {
                let ba = b - a;
                let t = sat((p - a).dot(ba) / ba.dot(ba).max(1e-9));
                (p - a - ba * t).len() - lerp(ra, rb, t)
            }
            Shape::Ellipsoid { c, r, q } => {
                let l = q.conj().rot(p - c);
                let k0 = v3(l.x / r.x, l.y / r.y, l.z / r.z).len();
                let k1 = v3(l.x / (r.x * r.x), l.y / (r.y * r.y), l.z / (r.z * r.z)).len();
                if k1 < 1e-6 {
                    -r.x.min(r.y).min(r.z)
                } else {
                    k0 * (k0 - 1.0) / k1
                }
            }
            Shape::Shell {
                off,
                y0,
                y1,
                open,
                xmax,
            } => {
                let hem = y0 + 0.022 * perlin3(p * 13.0, 0);
                let mut d = (run - off)
                    .max(hem - p.y)
                    .max(p.y - y1)
                    .max(p.x.abs() - xmax - 0.010 * perlin3(p * 30.0, 0));
                if open > 0.0 && p.z > 0.0 {
                    d = d.max(open * (0.55 + (y1 - p.y) * 0.9) - p.x.abs());
                }
                d
            }
        };
        if self.rough > 0.0 && d < 0.08 {
            d + perlin3(v3(p.x, p.y * 0.8, p.z) * self.freq + v3(3.3, 1.1, 7.0), 0) * self.rough
        } else {
            d
        }
    }

    fn bound(&self) -> (V3, f32) {
        match self.shape {
            Shape::Capsule { a, b, ra, rb } => ((a + b) * 0.5, (b - a).len() * 0.5 + ra.max(rb)),
            Shape::Ellipsoid { c, r, .. } => (c, r.x.max(r.y).max(r.z)),
            Shape::Shell { .. } => (V3::ZERO, 1.0e3),
        }
    }
}

struct Field<'a> {
    prims: &'a [Prim],
    bounds: Vec<(V3, f32)>,
}

impl<'a> Field<'a> {
    fn new(prims: &'a [Prim]) -> Self {
        Self {
            prims,
            bounds: prims.iter().map(Prim::bound).collect(),
        }
    }

    fn eval(&self, p: V3) -> f32 {
        let mut d = 1.0e3f32;
        for (q, (c, r)) in self.prims.iter().zip(&self.bounds) {
            let low = (p - *c).len() - r - q.rough;
            if low > d + q.k || low > 0.16 && d < 1.0e3 && low > d {
                continue;
            }
            d = smin(d, q.dist(p, d), q.k);
        }
        d
    }

    fn grad(&self, p: V3, e: f32) -> V3 {
        v3(
            self.eval(p + V3::X * e) - self.eval(p - V3::X * e),
            self.eval(p + V3::Y * e) - self.eval(p - V3::Y * e),
            self.eval(p + V3::Z * e) - self.eval(p - V3::Z * e),
        )
    }

    /// Colour, specular and up to four normalized bone weights at a surface point.
    fn surface(&self, p: V3) -> (V3, f32, [u8; 4], [u8; 4]) {
        let mut near = [1.0e3f32; BONES];
        let (mut col, mut spec, mut cw) = (V3::ZERO, 0.0, 0.0);
        let mut run = 1.0e3f32;
        for q in self.prims {
            let d = q.dist(p, run);
            run = smin(run, d, q.k);
            let w = (-(d.max(-0.01)) / 0.0035).exp();
            col += q.col * w;
            spec += q.spec * w;
            cw += w;
            if !matches!(q.shape, Shape::Shell { .. }) {
                near[q.bone] = near[q.bone].min(d);
            }
        }
        let cw = cw.max(1e-20);
        let dom = (0..BONES)
            .min_by(|&a, &c| near[a].total_cmp(&near[c]))
            .unwrap_or(0);
        let mut w: Vec<(usize, f32)> = (0..BONES)
            .filter(|&i| {
                i == dom
                    || PARENT[i] == dom
                    || PARENT[dom] == i
                    || (PARENT[PARENT[dom]] == i && dom < 5)
            })
            .map(|i| {
                let soft = if i <= b::HEAD || dom <= b::HEAD {
                    0.034
                } else {
                    0.019
                };
                (i, (-(near[i] - near[dom]) / soft).exp())
            })
            .collect();
        w.sort_by(|a, c| c.1.total_cmp(&a.1));
        w.truncate(4);
        let sum: f32 = w.iter().map(|x| x.1).sum();
        let (mut bi, mut bw) = ([0u8; 4], [0u8; 4]);
        let mut left = 255i32;
        for (k, &(i, x)) in w.iter().enumerate().skip(1) {
            let v = (x / sum * 255.0) as i32;
            bi[k] = i as u8;
            bw[k] = v as u8;
            left -= v;
        }
        bi[0] = w[0].0 as u8;
        bw[0] = left.clamp(0, 255) as u8;
        (col / cw, spec / cw, bi, bw)
    }
}

/// Naive surface nets over a dense grid, then snapped onto the true surface.
fn extract(prims: &[Prim], lo: V3, hi: V3, cell: f32, out: &mut SkinMesh) {
    let f = Field::new(prims);
    let n = |a: f32, c: f32| ((c - a) / cell).ceil() as usize + 1;
    let (nx, ny, nz) = (n(lo.x, hi.x), n(lo.y, hi.y), n(lo.z, hi.z));
    let at = |x: usize, y: usize, z: usize| (z * ny + y) * nx + x;
    let pos = |x: usize, y: usize, z: usize| lo + v3(x as f32, y as f32, z as f32) * cell;
    let mut val = vec![0.0f32; nx * ny * nz];
    for z in 0..nz {
        for y in 0..ny {
            let mut x = 0;
            while x < nx {
                let d = f.eval(pos(x, y, z));
                val[at(x, y, z)] = d;
                // Far from the surface the field cannot change sign for a while.
                let skip = ((d.abs() * 0.5 - 0.03) / cell).max(0.0) as usize;
                for k in 1..=skip.min(nx - x - 1) {
                    val[at(x + k, y, z)] = d;
                }
                x += skip + 1;
            }
        }
    }
    let mut id = vec![u32::MAX; nx * ny * nz];
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let (mut sum, mut cnt) = (V3::ZERO, 0.0f32);
                let corner = |i: usize| (x + (i & 1), y + (i >> 1 & 1), z + (i >> 2 & 1));
                for (i, j) in [
                    (0, 1),
                    (2, 3),
                    (4, 5),
                    (6, 7),
                    (0, 2),
                    (1, 3),
                    (4, 6),
                    (5, 7),
                    (0, 4),
                    (1, 5),
                    (2, 6),
                    (3, 7),
                ] {
                    let (a, c) = (corner(i), corner(j));
                    let (va, vc) = (val[at(a.0, a.1, a.2)], val[at(c.0, c.1, c.2)]);
                    if (va < 0.0) != (vc < 0.0) {
                        sum += pos(a.0, a.1, a.2).lerp(pos(c.0, c.1, c.2), va / (va - vc));
                        cnt += 1.0;
                    }
                }
                if cnt == 0.0 {
                    continue;
                }
                let mut p = sum / cnt;
                for _ in 0..2 {
                    let g = f.grad(p, cell * 0.25).norm();
                    p -= g * f.eval(p).clamp(-cell * 0.5, cell * 0.5);
                }
                let nrm = f.grad(p, cell * 0.45).norm();
                let mut occ = 0.0;
                for h in [0.02f32, 0.05, 0.10] {
                    occ += (h - f.eval(p + nrm * h)).max(0.0) / h * 0.33;
                }
                let ao = (1.0 - 0.85 * occ).clamp(0.12, 1.0);
                let (col, spec, bones, weights) = f.surface(p);
                id[at(x, y, z)] = out.v.len() as u32;
                out.v.push(SkinVert {
                    p: p.arr(),
                    n: nrm.arr(),
                    c: pack_color(col * ao, spec * ao),
                    bones,
                    weights,
                });
            }
        }
    }
    for z in 1..nz - 1 {
        for y in 1..ny - 1 {
            for x in 1..nx - 1 {
                let s = val[at(x, y, z)] < 0.0;
                let mut quad = |a: u32, c: u32, d: u32, e: u32| {
                    if [a, c, d, e].iter().all(|&i| i != u32::MAX) {
                        out.i.extend_from_slice(&[a, c, d, a, d, e]);
                    }
                };
                if s != (val[at(x + 1, y, z)] < 0.0) {
                    quad(
                        id[at(x, y - 1, z - 1)],
                        id[at(x, y, z - 1)],
                        id[at(x, y, z)],
                        id[at(x, y - 1, z)],
                    );
                }
                if s != (val[at(x, y + 1, z)] < 0.0) {
                    quad(
                        id[at(x - 1, y, z - 1)],
                        id[at(x, y, z - 1)],
                        id[at(x, y, z)],
                        id[at(x - 1, y, z)],
                    );
                }
                if s != (val[at(x, y, z + 1)] < 0.0) {
                    quad(
                        id[at(x - 1, y - 1, z)],
                        id[at(x, y - 1, z)],
                        id[at(x, y, z)],
                        id[at(x - 1, y, z)],
                    );
                }
            }
        }
    }
}

/// What a sculpted person wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outfit {
    /// Open leather vest over bare arms, leather trousers, heavy boots.
    Guitarist,
    /// Laced leather top, bare shoulders, arm warmers, tall boots.
    Singer,
    /// T-shirt and jeans.
    Fan,
}

fn body_prims(sk: &Skeleton, bd: &Build, fit: Outfit) -> Vec<Prim> {
    let mut s = Sculpt { prims: Vec::new() };
    let (c, sh, h, l) = (bd.chest, bd.shoulder, bd.hip, bd.limb);
    let top = match fit {
        Outfit::Guitarist | Outfit::Singer => SKIN,
        Outfit::Fan => TEE,
    };
    let legs = if fit == Outfit::Fan { DENIM } else { LEATHER };
    // --- Torso ---
    s.ell(
        b::SPINE,
        top,
        v3(0.0, 1.10, 0.002),
        v3(0.126 * bd.waist, 0.135, 0.090 * bd.waist),
        0.05,
    );
    s.ell(
        b::CHEST,
        top,
        v3(0.0, 1.30, -0.010),
        v3(0.150 * c, 0.180, 0.108 * c.max(0.9)),
        0.05,
    );
    s.ell(
        b::CHEST,
        top,
        v3(0.0, 1.415, -0.016),
        v3(0.165 * sh, 0.070, 0.082),
        0.05,
    );
    for sx in [-1.0f32, 1.0] {
        if bd.female {
            s.ell(
                b::CHEST,
                top,
                v3(sx * 0.058, 1.330, 0.062),
                v3(0.066, 0.066, 0.052),
                0.055,
            );
        } else {
            s.ell(
                b::CHEST,
                top,
                v3(sx * 0.074, 1.362, 0.066),
                v3(0.084, 0.058, 0.042),
                0.022,
            );
            s.ell(
                b::SPINE,
                top,
                v3(sx * 0.034, 1.135, 0.078),
                v3(0.034, 0.10, 0.022),
                0.02,
            );
        }
        s.ell(
            b::CHEST,
            top,
            v3(sx * 0.112 * c, 1.27, -0.036),
            v3(0.062, 0.140, 0.066),
            0.05,
        );
        s.ell(
            b::PELVIS,
            legs,
            v3(sx * 0.070 * h, 0.915, -0.052),
            v3(0.086, 0.092, 0.084),
            0.045,
        );
    }
    s.ell(
        b::PELVIS,
        legs,
        v3(0.0, 0.960, -0.004),
        v3(0.146 * h, 0.098, 0.104),
        0.04,
    );

    for (i, sx) in [(0usize, -1.0f32), (1, 1.0)] {
        let (sj, ej, wj) = (sk.j[b::UARM[i]], sk.j[b::FARM[i]], sk.j[b::HAND[i]]);
        s.cap(
            b::CLAV[i],
            top,
            v3(sx * 0.045, 1.520, -0.024),
            sj + v3(-sx * 0.02, 0.004, 0.0),
            0.040,
            0.044 * l,
            0.05,
        );
        let sleeve = if fit == Outfit::Fan { TEE } else { SKIN };
        s.ell(
            b::UARM[i],
            sleeve,
            sj + v3(sx * 0.018, 0.002, 0.0),
            v3(0.072, 0.064, 0.066) * l,
            0.035,
        );
        s.cap(b::UARM[i], SKIN, sj, ej, 0.048 * l, 0.038 * l, 0.03);
        s.ell(
            b::UARM[i],
            sleeve,
            sj + v3(sx * 0.125, 0.0, 0.010),
            v3(0.090, 0.045 * l, 0.050 * l),
            0.03,
        );
        s.ell(
            b::FARM[i],
            SKIN,
            ej + v3(sx * 0.075, 0.0, 0.002),
            v3(0.090, 0.040 * l, 0.043 * l),
            0.03,
        );
        s.cap(
            b::FARM[i],
            SKIN,
            ej,
            wj,
            0.038 * l,
            0.0255 * l.max(0.9),
            0.03,
        );
        // Palm; fingers are posed separately at runtime.
        let pw = if bd.female { 0.88 } else { 1.0 };
        s.ell(
            b::HAND[i],
            SKIN,
            wj + v3(sx * 0.050, -0.002, 0.002),
            v3(0.054, 0.0165, 0.042) * pw,
            0.012,
        );
        s.ell(
            b::HAND[i],
            SKIN,
            wj + v3(sx * 0.028, -0.010, 0.030),
            v3(0.034, 0.017, 0.018) * pw,
            0.012,
        );

        // --- Legs ---
        let (hj, kj, aj, tj) = (
            sk.j[b::THIGH[i]],
            sk.j[b::SHIN[i]],
            sk.j[b::FOOT[i]],
            sk.j[b::TOE[i]],
        );
        let lm = if bd.female { 0.93 } else { 1.0 };
        s.cap(b::THIGH[i], legs, hj, kj, 0.086 * lm, 0.055 * lm, 0.045);
        s.ell(
            b::THIGH[i],
            legs,
            hj.lerp(kj, 0.38) + v3(sx * 0.012, 0.0, 0.016),
            v3(0.074, 0.175, 0.078) * lm,
            0.04,
        );
        s.cap(b::SHIN[i], legs, kj, aj, 0.053 * lm, 0.040, 0.03);
        s.ell(
            b::SHIN[i],
            legs,
            kj.lerp(aj, 0.30) + v3(0.0, 0.0, -0.022),
            v3(0.050, 0.115, 0.052) * lm,
            0.03,
        );
        let shaft = if fit == Outfit::Singer { 0.10 } else { 0.42 };
        s.cap(
            b::SHIN[i],
            LEATHER,
            kj.lerp(aj, shaft),
            aj,
            0.061,
            0.055,
            0.012,
        );
        s.cap(
            b::FOOT[i],
            LEATHER,
            aj + v3(0.0, -0.022, 0.0),
            tj + v3(0.0, 0.020, -0.012),
            0.050,
            0.044,
            0.02,
        );
        s.ell(
            b::FOOT[i],
            LEATHER,
            v3(aj.x, tj.y + 0.004, aj.z - 0.032),
            v3(0.043, 0.040, 0.048),
            0.015,
        );
        s.ell(
            b::TOE[i],
            LEATHER,
            tj + v3(0.0, 0.006, 0.042),
            v3(0.049, 0.037, 0.062),
            0.018,
        );
    }

    // --- Clothes ---
    match fit {
        Outfit::Guitarist => {
            s.shell(LEATHER, 0.015, 1.03, 1.560, 0.075, 0.172);
        }
        Outfit::Singer => {
            s.shell(LEATHER, 0.007, 1.00, 1.385, 0.0, 0.2);
            for i in 0..2 {
                s.cap(
                    b::FARM[i],
                    LEATHER,
                    sk.j[b::FARM[i]].lerp(sk.j[b::HAND[i]], 0.22),
                    sk.j[b::HAND[i]],
                    0.037,
                    0.030,
                    0.006,
                );
            }
        }
        Outfit::Fan => {
            s.shell(TEE, 0.010, 0.93, 1.50, 0.0, 0.19);
        }
    }
    s.ell(
        b::PELVIS,
        LEATHER,
        v3(0.0, 1.022, 0.0),
        v3(0.143 * bd.waist.max(0.9), 0.024, 0.106),
        0.006,
    );
    s.cap(
        b::NECK,
        SKIN,
        v3(0.0, 1.49, -0.022),
        v3(0.0, 1.61, -0.002),
        0.055 * l.max(0.86),
        0.050 * l.max(0.86),
        0.03,
    );
    s.prims
}

fn head_prims(bd: &Build, beard: bool) -> Vec<Prim> {
    let mut s = Sculpt { prims: Vec::new() };
    let h = b::HEAD;
    let w = if bd.female { 0.93 } else { 1.0 };
    s.ell(
        h,
        SKIN,
        v3(0.0, 1.722, -0.014),
        v3(0.074 * w, 0.088, 0.092),
        0.03,
    );
    s.ell(
        h,
        SKIN,
        v3(0.0, 1.668, 0.026),
        v3(0.060 * w, 0.072, 0.062),
        0.03,
    );
    s.cap(
        h,
        SKIN,
        v3(-0.040 * w, 1.634, 0.020),
        v3(0.0, 1.608, 0.066),
        0.022,
        0.021,
        0.022,
    );
    s.cap(
        h,
        SKIN,
        v3(0.040 * w, 1.634, 0.020),
        v3(0.0, 1.608, 0.066),
        0.022,
        0.021,
        0.022,
    );
    s.cap(
        h,
        SKIN,
        v3(-0.034, 1.722, 0.068),
        v3(0.034, 1.722, 0.068),
        0.0135,
        0.0135,
        0.014,
    );
    s.cap(
        h,
        SKIN,
        v3(0.0, 1.716, 0.080),
        v3(0.0, 1.681, 0.098),
        0.0075,
        0.0125,
        0.010,
    );
    s.cap(
        h,
        SKIN,
        v3(-0.016, 1.646, 0.084),
        v3(0.016, 1.646, 0.084),
        0.0075,
        0.0075,
        0.007,
    );
    for sx in [-1.0f32, 1.0] {
        s.ell(
            h,
            SKIN,
            v3(sx * 0.047 * w, 1.688, 0.052),
            v3(0.021, 0.016, 0.021),
            0.016,
        );
        s.ell(
            h,
            SKIN,
            v3(sx * 0.077 * w, 1.690, -0.006),
            v3(0.009, 0.030, 0.018),
            0.006,
        );
        // Dark sockets read as eyes at any distance.
        s.ell(
            h,
            mat(0.012, 0.010, 0.010, 0.6, 0.0, 1.0),
            v3(sx * 0.030, 1.704, 0.0735),
            v3(0.0135, 0.0060, 0.0075),
            0.003,
        );
    }
    if beard {
        s.ell(
            h,
            HAIR,
            v3(0.0, 1.592, 0.062),
            v3(0.043, 0.052, 0.034),
            0.012,
        );
        s.cap(
            h,
            HAIR,
            v3(-0.052, 1.660, 0.030),
            v3(0.0, 1.602, 0.072),
            0.018,
            0.022,
            0.012,
        );
        s.cap(
            h,
            HAIR,
            v3(0.052, 1.660, 0.030),
            v3(0.0, 1.602, 0.072),
            0.018,
            0.022,
            0.012,
        );
        s.cap(
            h,
            HAIR,
            v3(-0.022, 1.660, 0.090),
            v3(0.022, 1.660, 0.090),
            0.0085,
            0.0085,
            0.006,
        );
    }
    s.cap(
        b::NECK,
        SKIN,
        v3(0.0, 1.53, -0.018),
        v3(0.0, 1.62, -0.002),
        0.050 * w,
        0.048 * w,
        0.02,
    );
    // Scalp under the strands.
    s.ell(
        h,
        HAIR,
        v3(0.0, 1.736, -0.022),
        v3(0.078 * w, 0.084, 0.092),
        0.010,
    );
    s.prims
}

/// High-detail performer: separate finer grid for the head.
pub fn hero(bd: &Build, fit: Outfit, beard: bool, detail: f32) -> (Skeleton, SkinMesh) {
    let sk = Skeleton::new(bd);
    let mut m = SkinMesh::default();
    extract(
        &body_prims(&sk, bd, fit),
        v3(-0.88, -0.03, -0.19),
        v3(0.88, 1.62, 0.24),
        0.0135 / detail,
        &mut m,
    );
    extract(
        &head_prims(bd, beard),
        v3(-0.11, 1.52, -0.14),
        v3(0.11, 1.85, 0.13),
        0.0062 / detail,
        &mut m,
    );
    (sk, m)
}

/// Mid-distance fan with sculpted hair hanging from the hair pendulum bones.
pub fn fan(bd: &Build, detail: f32) -> (Skeleton, SkinMesh) {
    let sk = Skeleton::new(bd);
    let mut m = SkinMesh::default();
    let mut p = body_prims(&sk, bd, Outfit::Fan);
    p.extend(head_prims(bd, false));
    let mut s = Sculpt { prims: p };
    s.ell(
        b::HEAD,
        HAIR,
        v3(0.0, 1.742, -0.026),
        v3(0.090, 0.090, 0.100),
        0.02,
    );
    s.cap(
        b::HAIR_A,
        HAIR,
        v3(0.0, 1.72, -0.085),
        v3(0.0, 1.50, -0.120),
        0.066,
        0.075,
        0.03,
    );
    let end = if bd.female { 1.24 } else { 1.33 };
    s.cap(
        b::HAIR_B,
        HAIR,
        v3(0.0, 1.50, -0.122),
        v3(0.0, end, -0.135),
        0.072,
        0.034,
        0.03,
    );
    extract(
        &s.prims,
        v3(-0.88, -0.03, -0.24),
        v3(0.88, 1.88, 0.24),
        0.027 / detail,
        &mut m,
    );
    (sk, m)
}

/// Colossus of cooled lava on the same skeleton, sculpted in human scale and enlarged at runtime.
pub fn titan(detail: f32) -> (Skeleton, SkinMesh) {
    let sk = Skeleton::new(&Build {
        shoulder: 1.42,
        ..MALE
    });
    let mut s = Sculpt { prims: Vec::new() };
    let r = ROCK;
    s.ell(b::PELVIS, r, v3(0.0, 0.95, 0.0), v3(0.18, 0.13, 0.14), 0.06);
    s.ell(b::SPINE, r, v3(0.0, 1.12, 0.0), v3(0.17, 0.16, 0.14), 0.07);
    s.ell(
        b::CHEST,
        r,
        v3(0.0, 1.34, -0.01),
        v3(0.25, 0.21, 0.18),
        0.07,
    );
    s.ell(
        b::CHEST,
        r,
        v3(0.0, 1.48, -0.07),
        v3(0.27, 0.11, 0.15),
        0.07,
    );
    for sx in [-1.0f32, 1.0] {
        s.ell(
            b::CHEST,
            r,
            v3(sx * 0.115, 1.38, 0.115),
            v3(0.13, 0.085, 0.065),
            0.03,
        );
        s.ell(
            b::SPINE,
            r,
            v3(sx * 0.055, 1.16, 0.115),
            v3(0.052, 0.13, 0.04),
            0.03,
        );
    }
    for (i, sx) in [(0usize, -1.0f32), (1, 1.0)] {
        let (sj, ej, wj) = (sk.j[b::UARM[i]], sk.j[b::FARM[i]], sk.j[b::HAND[i]]);
        s.cap(
            b::CLAV[i],
            r,
            v3(sx * 0.05, 1.53, -0.04),
            sj,
            0.075,
            0.09,
            0.06,
        );
        s.ell(
            b::UARM[i],
            r,
            sj + v3(sx * 0.02, 0.02, 0.0),
            v3(0.135, 0.125, 0.125),
            0.04,
        );
        // Shoulder spires.
        for (dx, dz, len) in [
            (0.00, -0.03, 0.17),
            (0.07, 0.02, 0.12),
            (-0.06, -0.05, 0.13),
        ] {
            let base = sj + v3(sx * dx, 0.08, dz);
            s.cap(
                b::UARM[i],
                r,
                base,
                base + v3(sx * len * 0.45, len, -len * 0.35),
                0.046,
                0.006,
                0.02,
            );
        }
        s.cap(b::UARM[i], r, sj, ej, 0.092, 0.070, 0.04);
        s.ell(
            b::FARM[i],
            r,
            ej + v3(sx * 0.11, 0.0, 0.0),
            v3(0.16, 0.088, 0.092),
            0.04,
        );
        s.cap(b::FARM[i], r, ej, wj, 0.072, 0.066, 0.04);
        s.cap(
            b::FARM[i],
            r,
            ej + v3(-sx * 0.02, 0.0, -0.05),
            ej + v3(-sx * 0.08, 0.02, -0.17),
            0.045,
            0.006,
            0.02,
        );
        s.ell(
            b::HAND[i],
            r,
            wj + v3(sx * 0.07, 0.0, 0.0),
            v3(0.085, 0.050, 0.075),
            0.03,
        );
        for f in 0..4 {
            let z = -0.055 + f as f32 * 0.037;
            let a = wj + v3(sx * 0.12, 0.0, z);
            s.cap(
                b::HAND[i],
                r,
                a,
                a + v3(sx * 0.075, -0.025, 0.0),
                0.024,
                0.020,
                0.01,
            );
            s.cap(
                b::HAND[i],
                r,
                a + v3(sx * 0.075, -0.025, 0.0),
                a + v3(sx * 0.105, -0.095, 0.0),
                0.020,
                0.008,
                0.01,
            );
        }
        let (hj, kj, aj) = (sk.j[b::THIGH[i]], sk.j[b::SHIN[i]], sk.j[b::FOOT[i]]);
        s.cap(b::THIGH[i], r, hj, kj, 0.12, 0.085, 0.05);
        s.cap(b::SHIN[i], r, kj, aj, 0.085, 0.075, 0.04);
        s.ell(
            b::FOOT[i],
            r,
            aj + v3(0.0, -0.04, 0.06),
            v3(0.075, 0.06, 0.15),
            0.03,
        );
    }
    // Hunched head with a crown of horns and a heavy jaw.
    let h = b::HEAD;
    s.cap(
        b::NECK,
        r,
        v3(0.0, 1.50, -0.02),
        v3(0.0, 1.64, 0.03),
        0.105,
        0.080,
        0.05,
    );
    s.ell(h, r, v3(0.0, 1.715, 0.010), v3(0.088, 0.095, 0.105), 0.03);
    s.ell(h, r, v3(0.0, 1.640, 0.055), v3(0.072, 0.050, 0.070), 0.02);
    s.cap(
        h,
        r,
        v3(-0.06, 1.735, 0.092),
        v3(0.06, 1.735, 0.092),
        0.024,
        0.024,
        0.02,
    );
    for sx in [-1.0f32, 1.0] {
        let a = v3(sx * 0.070, 1.775, 0.0);
        let m1 = v3(sx * 0.165, 1.835, -0.035);
        let m2 = v3(sx * 0.215, 1.935, 0.015);
        s.cap(h, r, a, m1, 0.036, 0.027, 0.015);
        s.cap(h, r, m1, m2, 0.027, 0.015, 0.012);
        s.cap(h, r, m2, v3(sx * 0.195, 2.03, 0.075), 0.015, 0.003, 0.010);
        s.cap(
            h,
            r,
            v3(sx * 0.035, 1.80, -0.02),
            v3(sx * 0.055, 1.90, -0.08),
            0.022,
            0.004,
            0.012,
        );
        s.cap(
            h,
            r,
            v3(sx * 0.055, 1.625, 0.085),
            v3(sx * 0.066, 1.575, 0.120),
            0.015,
            0.003,
            0.010,
        );
        // Tusks glow through the emission channel painted by the rig.
        s.ell(
            h,
            mat(1.0, 0.55, 0.15, 0.0, 0.0, 1.0),
            v3(sx * 0.036, 1.706, 0.103),
            v3(0.019, 0.009, 0.012),
            0.002,
        );
    }
    let mut m = SkinMesh::default();
    extract(
        &s.prims,
        v3(-1.12, -0.06, -0.30),
        v3(1.12, 2.08, 0.32),
        0.021 / detail,
        &mut m,
    );
    (sk, m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sculpted_fan_is_closed_human_sized_and_weighted() {
        let (_, m) = fan(&MALE, 0.6);
        assert!(m.v.len() > 400 && m.i.len() % 3 == 0);
        let top = m.v.iter().map(|v| v.p[1]).fold(f32::MIN, f32::max);
        assert!((1.75..1.95).contains(&top), "height {top}");
        for v in &m.v {
            assert_eq!(v.weights.iter().map(|w| *w as i32).sum::<i32>(), 255);
            assert!(v.bones.iter().all(|&i| (i as usize) < BONES));
        }
    }
}
