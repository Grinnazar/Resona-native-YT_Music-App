//! Weapons, armour and tools: they hang in forges, lie on battlefields and stand on graves.

use egui::{Vec2, vec2};

use super::parts::{Cutter, P};
use crate::tale::saga::paper::{Lay, Paint, Stuff, disc, lay, star};

impl Cutter<'_> {
    /// A sword that stands on its point at (0, 0), 1 m long.
    pub fn sword(&mut self, at: Lay, cloth: Paint) {
        let i = self.i;
        let w = 0.052;
        self.on(at, |c| {
            c.cut(&[(0.0, 0.0), (0.0, 0.74), (-w, 0.74), (-w * 0.92, 0.10)], 0.0, i.steel.tilt(-0.4, 0.1));
            c.cut(&[(0.0, 0.0), (w * 0.92, 0.10), (w, 0.74), (0.0, 0.74)], 0.004, i.steel.shade(-0.28).tilt(0.4, 0.1));
            c.cut(&[(-0.024, 0.75), (0.024, 0.75), (0.022, 0.94), (-0.022, 0.94)], 0.012, cloth.of(Stuff::Cloth));
            c.cut(&[(-0.21, 0.80), (-0.15, 0.725), (0.0, 0.745), (0.15, 0.725), (0.21, 0.80), (0.0, 0.782)], 0.022, i.gold);
            c.cut(&[(-0.042, 0.965), (0.0, 0.92), (0.042, 0.965), (0.0, 1.015)], 0.022, i.gold);
        });
    }

    /// A hammer that hangs head down from the end of its handle at (0, 0), 1 m long.
    pub fn hammer(&mut self, at: Lay) {
        let i = self.i;
        self.on(at, |c| {
            c.beam((0.0, 0.02), (0.0, -0.94), 0.075, 0.0, i.plank.shade(0.10));
            c.cut(&[(-0.24, -0.70), (0.12, -0.70), (0.28, -0.80), (0.12, -0.96), (-0.24, -0.96)], 0.02, i.iron);
            c.cut(&[(-0.24, -0.70), (-0.17, -0.70), (-0.17, -0.96), (-0.24, -0.96)], 0.035, i.steel);
        });
    }

    /// Tongs that hang from their grips, 1 m long.
    pub fn tongs(&mut self, at: Lay) {
        let i = self.i;
        self.on(at, |c| {
            for s in [-1.0f32, 1.0] {
                c.limb(&[(s * 0.10, 0.0), (s * 0.05, -0.50), (-s * 0.06, -0.68), (-s * 0.12, -0.84), (-s * 0.02, -1.0)], 0.05, 0.035, if s < 0.0 { 0.0 } else { 0.014 }, i.iron);
            }
            c.d.lay(&disc(0.05, 6).into_iter().map(|p| p + vec2(0.0, -0.60)).collect::<Vec<_>>(), 0.03, i.steel);
        });
    }

    pub fn horseshoe(&mut self, at: Lay) {
        let i = self.i;
        self.on(at, |c| {
            c.limb(&[(-0.34, -0.46), (-0.44, -0.05), (-0.26, 0.34), (0.0, 0.46), (0.26, 0.34), (0.44, -0.05), (0.34, -0.46)], 0.20, 0.20, 0.0, i.iron);
        });
    }

    /// A shield around (0, 0), 1 m high: 0 round, 1 pointed, 2 split by a blow.
    pub fn shield(&mut self, at: Lay, kind: usize, cloth: Paint) {
        let i = self.i;
        self.on(at, |c| {
            if kind == 1 {
                let l = [(-0.40, 0.46), (0.0, 0.54), (0.40, 0.46), (0.36, 0.0), (0.0, -0.58), (-0.36, 0.0)];
                c.cut(&l, 0.0, i.iron);
                let k = |p: P| (p.0 * 0.82, p.1 * 0.84);
                c.cut(&[k(l[1]), k(l[0]), k(l[5]), k(l[4])], 0.02, cloth.tilt(-0.35, 0.0));
                c.cut(&[k(l[1]), k(l[4]), k(l[3]), k(l[2])], 0.022, cloth.shade(-0.30).tilt(0.35, 0.0));
                c.cut(&[(-0.34, 0.08), (0.34, 0.08), (0.33, 0.20), (-0.33, 0.20)], 0.036, i.steel);
            } else {
                if kind == 2 {
                    c.cut(&[(-0.28, -0.40), (0.05, -0.50), (0.38, -0.30), (0.50, 0.02), (0.30, 0.10), (0.36, 0.30), (0.12, 0.22), (0.02, 0.44), (-0.30, 0.38), (-0.50, 0.05)], 0.0, i.iron);
                } else {
                    c.d.lay(&disc(0.50, 11), 0.0, i.iron);
                }
                for k in 0..4 {
                    let a = |t: f32| Vec2::angled((k as f32 + t) * std::f32::consts::FRAC_PI_2 + 0.12) * if kind == 2 && k == 1 { 0.24 } else { 0.42 };
                    let (p, q, r) = (a(0.03), a(0.5), a(0.97));
                    let paint = if k % 2 == 0 { cloth } else { i.plank.shade(0.08) };
                    c.cut(&[(p.x * 0.10, p.y * 0.10), (p.x, p.y), (q.x, q.y), (r.x, r.y), (r.x * 0.10, r.y * 0.10)], 0.02, paint);
                }
            }
            c.d.lay(&star(0.17, 0.10, 6), 0.045, i.steel);
            c.d.lay(&disc(0.07, 6), 0.065, i.gold);
        });
    }

    /// A helmet that stands on (0, 0), 1 m high: 0 with a slit, 1 with horns, 2 pointed.
    pub fn helmet(&mut self, at: Lay, kind: usize) {
        let i = self.i;
        self.on(at, |c| {
            if kind == 1 {
                for s in [-1.0f32, 1.0] {
                    c.limb(&[(s * 0.30, 0.58), (s * 0.66, 0.66), (s * 0.80, 0.98), (s * 0.70, 1.36)], 0.24, 0.01, -0.015, i.bone);
                }
            }
            let top = if kind == 2 { 1.32 } else { 1.0 };
            c.cut(&[(-0.36, 0.0), (0.0, 0.05), (0.0, top), (-0.24, 0.86), (-0.42, 0.55)], 0.0, i.steel.shade(-0.12).tilt(-0.4, 0.2));
            c.cut(&[(0.0, 0.05), (0.36, 0.0), (0.42, 0.55), (0.24, 0.86), (0.0, top)], 0.004, i.steel.shade(-0.36).tilt(0.4, 0.2));
            c.cut(&[(-0.36, 0.40), (-0.06, 0.34), (0.0, 0.46), (0.06, 0.34), (0.36, 0.40), (0.34, 0.54), (0.0, 0.58), (-0.34, 0.54)], 0.02, i.dark);
            c.cut(&[(-0.05, 0.10), (0.05, 0.10), (0.07, 0.62), (0.0, top - 0.03), (-0.07, 0.62)], 0.034, i.gold);
            c.cut(&[(-0.44, 0.58), (0.44, 0.58), (0.42, 0.68), (-0.42, 0.68)], 0.045, i.iron);
        });
    }

    /// Armour on a stand, its feet at (0, 0), 1 m high without a helmet.
    pub fn armour(&mut self, at: Lay, cloth: Paint) {
        let i = self.i;
        self.on(at, |c| {
            c.beam((0.0, 0.0), (0.0, 1.0), 0.05, -0.02, i.beam);
            c.beam((-0.20, 0.0), (0.20, 0.0), 0.05, -0.01, i.beam);
            c.cut(&[(-0.22, 0.48), (0.22, 0.48), (0.28, 0.24), (0.10, 0.12), (0.02, 0.26), (-0.12, 0.10), (-0.28, 0.22)], 0.0, cloth.of(Stuff::Cloth));
            for s in [-1.0f32, 1.0] {
                c.cut(&[(0.0, 0.42), (s * 0.20, 0.50), (s * 0.27, 0.80), (s * 0.15, 0.94), (0.0, 0.88)], 0.02, i.steel.shade(if s < 0.0 { -0.08 } else { -0.32 }).tilt(s * 0.45, 0.1));
                c.cut(&[(s * 0.16, 0.96), (s * 0.40, 1.02), (s * 0.42, 0.84), (s * 0.36, 0.74), (s * 0.22, 0.80)], 0.04, i.iron.shade(0.12));
                c.cut(&[(s * 0.30, 0.98), (s * 0.46, 1.12), (s * 0.40, 0.92)], 0.05, i.steel);
            }
            c.cut(&[(-0.24, 0.46), (0.24, 0.46), (0.23, 0.53), (-0.23, 0.53)], 0.045, i.gold);
        });
    }

    /// An arrow that came from above and stuck at (0, 0), 1 m long.
    pub fn arrow(&mut self, at: Lay, cloth: Paint) {
        let i = self.i;
        self.on(at, |c| {
            c.cut(&[(-0.014, -0.08), (0.014, -0.08), (0.014, 0.96), (-0.014, 0.96)], 0.0, i.plank);
            for s in [-1.0f32, 1.0] {
                c.cut(&[(s * 0.012, 0.70), (s * 0.075, 0.78), (s * 0.075, 1.02), (s * 0.012, 0.93)], 0.008, cloth);
            }
        });
    }

    /// A lance that stands at (0, 0); a broken one ends in splinters, a whole one in a blade.
    pub fn lance(&mut self, at: Lay, long: f32, broken: bool) {
        let i = self.i;
        self.on(at, |c| {
            let w = 0.045;
            if broken {
                c.cut(&[(-w, -0.4), (w, -0.4), (w, long * 0.82), (w * 1.9, long * 0.96), (w * 0.5, long * 0.90), (0.0, long * 1.05), (-w * 0.5, long * 0.86), (-w * 1.5, long)], 0.0, i.plank);
            } else {
                c.cut(&[(-w, -0.4), (w, -0.4), (w * 0.7, long - 0.3), (-w * 0.7, long - 0.3)], 0.0, i.plank);
                c.cut(&[(-w * 0.7, long - 0.34), (0.0, long - 0.34), (0.0, long + 0.12), (-0.11, long - 0.12)], 0.02, i.steel);
                c.cut(&[(0.0, long - 0.34), (w * 0.7, long - 0.34), (0.11, long - 0.12), (0.0, long + 0.12)], 0.022, i.steel.shade(-0.3));
            }
        });
    }
}

/// An axe that points down with its blade; its handle goes up.
pub fn axe(c: &mut Cutter, at: Lay) {
    let i = c.i;
    c.on(at, |c| {
        c.beam((0.0, -0.05), (0.03, 0.95), 0.055, 0.0, i.plank.shade(0.12));
        c.cut(&[(-0.05, 0.06), (0.06, 0.04), (0.20, -0.10), (0.24, 0.10), (0.20, 0.32), (0.06, 0.20), (-0.05, 0.20)], 0.02, i.iron);
        c.cut(&[(0.155, -0.055), (0.20, -0.10), (0.24, 0.10), (0.20, 0.32), (0.155, 0.27), (0.18, 0.10)], 0.035, i.steel);
    });
}

/// Swords crossed behind a shield, 1 m high around (0, 0).
pub fn trophy(c: &mut Cutter, at: Lay, kind: usize, cloth: Paint) {
    c.on(at, |c| {
        for s in [-1.0f32, 1.0] {
            c.sword(lay(s * 0.42, -0.56).turn(s * 0.66).size(1.22).z(if s < 0.0 { 0.0 } else { 0.03 }), cloth);
        }
        c.shield(lay(0.0, 0.0).size(0.78).z(0.07), kind, cloth);
    });
}
