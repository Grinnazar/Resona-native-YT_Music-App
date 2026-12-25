//! Instruments and scenery meshes.

use super::frame::*;
use super::geom::*;
use super::math::*;

fn hex(h: u32) -> V3 {
    let f = |s: u32| ((h >> s & 255) as f32 / 255.0).powf(2.2);
    v3(f(16), f(8), f(0))
}

/// Flying V, local x along the neck (body near 0, headstock near +0.85), z out of the face.
fn flying_v() -> RigidMesh {
    let mut m = RigidMesh::default();
    let body = pack_color(hex(0x5c0d12), 0.95);
    let black = pack_color(hex(0x101012), 0.85);
    let wood = pack_color(hex(0x3a2417), 0.45);
    let steel = pack_color(hex(0xb8bcc6), 1.0);
    for s in [1.0f32, -1.0] {
        let mut o = [
            (0.165, 0.030 * s),
            (0.150, -0.045 * s),
            (0.000, -0.095 * s),
            (-0.305, -0.285 * s),
            (-0.385, -0.215 * s),
            (-0.095, 0.022 * s),
        ];
        if s < 0.0 {
            o.reverse();
        }
        m.prism(&o, 0.021, 0.007, body, &Xf::default());
        let mut g = [
            (0.10, -0.012 * s),
            (0.02, -0.070 * s),
            (-0.19, -0.185 * s),
            (-0.09, -0.005 * s),
        ];
        if s < 0.0 {
            g.reverse();
        }
        m.prism(
            &g,
            0.003,
            0.001,
            black,
            &Xf::new(Quat::ID, v3(0.0, 0.0, 0.0225)),
        );
    }
    m.prism(
        &[(0.12, -0.026), (0.66, -0.021), (0.66, 0.021), (0.12, 0.026)],
        0.011,
        0.004,
        wood,
        &Xf::new(Quat::ID, v3(0.0, 0.0, 0.020)),
    );
    m.prism(
        &[
            (0.655, -0.022),
            (0.72, -0.055),
            (0.90, -0.012),
            (0.90, 0.012),
            (0.72, 0.055),
            (0.655, 0.022),
        ],
        0.008,
        0.003,
        black,
        &Xf::new(Quat::ID, v3(0.0, 0.0, 0.012)),
    );
    for (x, w) in [(0.085, 0.016), (0.0, 0.016), (-0.062, 0.010)] {
        m.prism(
            &[
                (x - w, -0.036),
                (x + w, -0.036),
                (x + w, 0.036),
                (x - w, 0.036),
            ],
            0.005,
            0.002,
            steel,
            &Xf::new(Quat::ID, v3(0.0, 0.0, 0.028)),
        );
    }
    for k in 0..6 {
        let (x, s) = (
            0.735 + (k / 2) as f32 * 0.045,
            if k % 2 == 0 { 1.0 } else { -1.0 },
        );
        let xf = Xf::new(
            Quat::rz(if s > 0.0 { 0.0 } else { std::f32::consts::PI }),
            v3(x, s * 0.045, 0.012),
        );
        m.lathe(
            &[(0.0, 0.0), (0.007, 0.002), (0.007, 0.022), (0.0, 0.026)],
            6,
            steel,
            &xf,
        );
    }
    for k in 0..6 {
        let y = -0.0125 + k as f32 * 0.005;
        m.prism(
            &[
                (-0.062, y),
                (0.70, y * 0.75),
                (0.70, y * 0.75 + 0.0012),
                (-0.062, y + 0.0012),
            ],
            0.0007,
            0.0002,
            steel,
            &Xf::new(Quat::ID, v3(0.0, 0.0, 0.0355)),
        );
    }
    m
}

/// Drum kit centred on its own origin at floor level, audience side toward `-z`.
fn drum_kit() -> RigidMesh {
    let mut m = RigidMesh::default();
    let shell = pack_color(hex(0x3b0a0d), 0.9);
    let head = pack_color(hex(0x9a948a), 0.25);
    let steel = pack_color(hex(0x9a9ea8), 1.0);
    let black = pack_color(hex(0x141416), 0.7);
    let mut drum = |c: V3, q: Quat, r: f32, h: f32| {
        let xf = Xf::new(q, c);
        m.lathe(&[(r, -h * 0.5), (r, h * 0.5)], 22, shell, &xf);
        for y in [-h * 0.5, h * 0.5] {
            m.lathe(
                &[
                    (r + 0.002, y - 0.014),
                    (r + 0.012, y - 0.010),
                    (r + 0.012, y + 0.010),
                    (r + 0.002, y + 0.014),
                ],
                22,
                steel,
                &xf,
            );
        }
        // The kick drums face the crowd with black resonant heads; everything else is coated white.
        let top = if r > 0.25 { black } else { head };
        m.lathe(&[(r, h * 0.5 - 0.002), (0.0, h * 0.5)], 22, top, &xf);
        m.lathe(&[(0.0, -h * 0.5), (r, -h * 0.5 + 0.002)], 22, top, &xf);
    };
    let front = Quat::rx(-std::f32::consts::FRAC_PI_2);
    drum(v3(-0.36, 0.30, -0.10), Quat::ry(0.12) * front, 0.29, 0.44);
    drum(v3(0.36, 0.30, -0.10), Quat::ry(-0.12) * front, 0.29, 0.44);
    drum(
        v3(-0.25, 0.80, -0.06),
        Quat::rx(0.30) * Quat::rz(-0.10),
        0.145,
        0.22,
    );
    drum(
        v3(0.13, 0.80, -0.08),
        Quat::rx(0.30) * Quat::rz(0.05),
        0.155,
        0.23,
    );
    drum(v3(-0.66, 0.48, 0.38), Quat::rx(0.05), 0.205, 0.40);
    drum(v3(0.24, 0.62, 0.40), Quat::rx(0.06), 0.180, 0.15);
    for (x, z, h) in CYMBALS.map(|c| (c.0.x, c.0.z, c.0.y)) {
        m.lathe(
            &[(0.012, 0.10), (0.012, h)],
            6,
            steel,
            &Xf::new(Quat::ID, v3(x, 0.0, z)),
        );
        for k in 0..3 {
            let a = k as f32 * 2.094 + x;
            let q = Quat::ry(a) * Quat::rx(2.05);
            m.lathe(
                &[(0.010, 0.0), (0.010, 0.36)],
                5,
                steel,
                &Xf::new(q, v3(x, 0.17, z)),
            );
        }
    }
    // Throne.
    m.lathe(
        &[(0.0, 0.46), (0.17, 0.47), (0.17, 0.53), (0.0, 0.55)],
        14,
        black,
        &Xf::new(Quat::ID, v3(0.0, 0.0, 0.78)),
    );
    m.lathe(
        &[(0.02, 0.0), (0.02, 0.47)],
        6,
        steel,
        &Xf::new(Quat::ID, v3(0.0, 0.0, 0.78)),
    );
    m
}

/// Cymbal centres (kit space, y = stand height) and radii: crash L, crash R, ride, hi-hat, china.
pub const CYMBALS: [(V3, f32); 5] = [
    (v3(-0.62, 1.22, -0.12), 0.235),
    (v3(0.52, 1.25, -0.14), 0.225),
    (v3(-0.92, 1.02, 0.30), 0.265),
    (v3(0.66, 0.92, 0.42), 0.185),
    (v3(0.98, 1.30, 0.10), 0.215),
];

fn cymbal() -> RigidMesh {
    let mut m = RigidMesh::default();
    let brass = pack_color(hex(0xb07a2c), 1.0);
    m.lathe(
        &[
            (1.0, -0.045),
            (0.55, 0.0),
            (0.20, 0.018),
            (0.15, 0.085),
            (0.0, 0.11),
        ],
        26,
        brass,
        &Xf::default(),
    );
    m
}

fn mic() -> RigidMesh {
    let mut m = RigidMesh::default();
    let black = pack_color(hex(0x121214), 0.8);
    let steel = pack_color(hex(0xc8ccd4), 1.0);
    m.lathe(
        &[(0.0, -0.13), (0.012, -0.128), (0.015, -0.04), (0.019, 0.0)],
        10,
        black,
        &Xf::default(),
    );
    m.lathe(
        &[
            (0.019, 0.0),
            (0.027, 0.012),
            (0.028, 0.032),
            (0.019, 0.052),
            (0.0, 0.060),
        ],
        12,
        steel,
        &Xf::default(),
    );
    m
}

/// Mesh table indexed by [`Prop`].
pub fn build() -> Vec<RigidMesh> {
    let mut v = vec![RigidMesh::default(); PROP_COUNT];
    v[Prop::HexColumn as usize] = hex_column();
    v[Prop::Boulder as usize] = boulder(3.7);
    v[Prop::FlyingV as usize] = flying_v();
    v[Prop::Mic as usize] = mic();
    v[Prop::DrumKit as usize] = drum_kit();
    v[Prop::Cymbal as usize] = cymbal();
    v
}

/// Uniformly or non-uniformly scaled instance matrix.
pub fn inst(xf: &Xf, s: V3, tint: V3, emit: f32) -> PropInst {
    let (x, y, z) = (
        xf.q.rot(V3::X) * s.x,
        xf.q.rot(V3::Y) * s.y,
        xf.q.rot(V3::Z) * s.z,
    );
    PropInst {
        m: [
            [x.x, y.x, z.x, xf.p.x],
            [x.y, y.y, z.y, xf.p.y],
            [x.z, y.z, z.z, xf.p.z],
        ],
        tint: [tint.x, tint.y, tint.z, emit],
    }
}
