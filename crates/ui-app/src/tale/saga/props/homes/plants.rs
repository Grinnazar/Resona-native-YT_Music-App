//! Everything that grows, and the stones between it.

use egui::vec2;

use super::parts::{Cutter, P};
use crate::progress_bar::scene::rng::lerp;
use crate::tale::saga::land::Season;
use crate::tale::saga::paper::{Paint, Stuff, blob, lay, teeth};

impl Cutter<'_> {
    /// A bare tree whose branches end in points. Returns where they end, for leaves, snow and crows.
    pub fn tree(&mut self, h: f32, lean: f32, thick: f32, bark: Paint) -> Vec<P> {
        let mut tips = Vec::new();
        let n = 5;
        let mut trunk: Vec<P> = vec![(0.0, -0.4)];
        for k in 1..=n {
            let t = k as f32 / n as f32;
            trunk.push((lean * t * t + if k % 2 == 0 { 1.0 } else { -1.0 } * h * 0.022 * self.rng.range(0.5, 1.5), h * t));
        }
        let at = |t: f32| -> P {
            let s = (t * n as f32).clamp(0.0, n as f32 - 1e-3);
            let (a, b) = (trunk[s as usize], trunk[s as usize + 1]);
            (lerp(a.0, b.0, s.fract()), lerp(a.1, b.1, s.fract()))
        };
        self.limb(&trunk, thick, 0.02, 0.06, bark);
        tips.push(trunk[n]);
        // Roots, and a side in the shade.
        self.cut(&[(-thick * 1.15, -0.3), (thick * 1.1, -0.3), (thick * 0.42, h * 0.10), (-thick * 0.40, h * 0.12)], 0.05, bark);
        let shaded: Vec<P> = trunk.iter().take(n).map(|p| (p.0 + thick * 0.16, p.1)).collect();
        self.limb(&shaded, thick * 0.42, 0.01, 0.085, bark.shade(-0.28));
        let count = 7 + self.rng.below(3);
        for k in 0..count {
            let t = lerp(0.30, 0.90, (k as f32 + 0.4 * self.rng.unit()) / count as f32);
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            let (p, long) = (at(t), h * lerp(0.44, 0.20, t) * self.rng.range(0.75, 1.15));
            let rise = self.rng.range(0.25, 0.95);
            let bend = self.rng.range(0.15, 0.6);
            let mid = (p.0 + s * long * 0.45, p.1 + long * 0.45 * rise);
            let end = (p.0 + s * long * (0.45 + 0.42 * (1.0 - bend * 0.4)), p.1 + long * (0.45 * rise + 0.55 * (rise + bend) * 0.7));
            let w = thick * lerp(0.62, 0.22, t);
            self.limb(&[p, mid, end], w, 0.012, 0.03 - 0.02 * (k % 3) as f32, bark.shade(-0.05 * (k % 3) as f32));
            tips.push(end);
            for (f, side) in [(0.42f32, -1.0f32), (0.72, 1.0)] {
                let q = (lerp(p.0, end.0, f), lerp(p.1, end.1, f) + long * 0.03);
                let a = (end.1 - p.1).atan2(end.0 - p.0) + side * s * self.rng.range(0.5, 1.0);
                let l = long * self.rng.range(0.26, 0.42);
                let tip = (q.0 + a.cos() * l, q.1 + a.sin() * l);
                let w = w * 0.30;
                self.cut(&[(q.0 - a.sin() * w, q.1 + a.cos() * w), (q.0 + a.sin() * w, q.1 - a.cos() * w), tip], 0.02 - 0.02 * (k % 3) as f32, bark.shade(-0.04 * (k % 3) as f32));
                tips.push(tip);
            }
            self.drift(&[(p.0 + s * thick * 0.4, p.1 + w * 0.6), (mid.0, mid.1 + w * 0.4), (end.0, end.1 + 0.02)], 0.07, 0.075);
        }
        tips
    }

    /// Bunches of leaves at the ends of branches; in spring they are blossoms.
    pub fn foliage(&mut self, tips: &[P], size: f32, z: f32) {
        let i = self.i;
        for (k, (x, y)) in tips.iter().enumerate() {
            let s = size * self.rng.range(0.75, 1.30);
            let mut paint = i.leaf[k % 3].shade(self.rng.range(-0.10, 0.08));
            if i.season == Season::Spring {
                paint = paint.shade(0.30);
            }
            let z = z + 0.045 * (k % 4) as f32;
            let out = teeth(&blob(self.rng, s * 1.10, s * 0.62, 6, 0.22), s * 0.60, s * 0.44, s * 0.16, self.rng);
            let inner = teeth(&blob(self.rng, s * 0.62, s * 0.34, 5, 0.20), s * 0.56, s * 0.32, s * 0.12, self.rng);
            self.d.on(lay(*x, *y), |d| {
                d.lay(&out, z, paint);
                d.on(lay(-s * 0.16, s * 0.18), |d| {
                    d.lay(&inner, z + 0.024, paint.shade(0.16));
                });
            });
        }
    }

    /// A small spruce of `n` sheets.
    pub fn spruce(&mut self, x: f32, y: f32, h: f32, n: usize, z: f32) {
        let i = self.i;
        self.slab(x, y - 0.4, h * 0.06, h * 0.5 + 0.4, z, i.beam);
        for k in 0..n {
            let t = k as f32 / n as f32;
            let (w, a, b) = (h * lerp(0.25, 0.08, t) * self.rng.range(0.9, 1.1), y + h * lerp(0.14, 0.76, t), h * 1.2 / n as f32);
            let j = self.off(h * 0.012);
            let paint = i.fir.shade(if k % 2 == 0 { -0.10 } else { 0.06 });
            self.cut(&[(x - w, a - b * 0.34 + j), (x - w * 0.55, a - b * 0.06), (x - w * 0.30, a - b * 0.26), (x, a - b * 0.04), (x + w * 0.34, a - b * 0.28), (x + w * 0.55, a - b * 0.04), (x + w, a - b * 0.34 - j), (x + w * 0.30, a + b * 0.46), (x, a + b)], z + 0.03 + 0.03 * k as f32, paint);
            if let Some(snow) = i.snow {
                self.cut(&[(x - w * 0.70, a - b * 0.12), (x - w * 0.30, a + b * 0.02), (x + w * 0.10, a - b * 0.06), (x + w * 0.62, a - b * 0.08), (x + w * 0.22, a + b * 0.50), (x, a + b * 1.02), (x - w * 0.24, a + b * 0.48)], z + 0.045 + 0.03 * k as f32, snow);
            }
        }
    }

    /// Ripe wheat, `h` high: every ear is a point of the sheet.
    pub fn wheat(&mut self, x: [f32; 2], h: f32, step: f32, z: f32, paint: Paint) {
        let n = ((x[1] - x[0]) / step).round().max(2.0) as usize;
        let lean = self.off(0.10) * h;
        let mut l = vec![vec2(x[0], -0.4), vec2(x[1], -0.4)];
        for k in (0..n).rev() {
            let part = (k as f32 + 0.5) / n as f32;
            let at = lerp(x[0], x[1], part) + self.off(step * 0.25);
            // It grows lower towards both ends, so that no field ends like a wall.
            let h = h * (1.0 - 0.62 * (2.0 * part - 1.0).powi(6));
            let (t, b, w) = (h * self.rng.range(0.80, 1.10), lean + self.off(0.05) * h, step * 0.36);
            l.push(vec2(at + step * 0.46, h * self.rng.range(0.38, 0.60)));
            l.push(vec2(at + b * 0.7 + w * 0.35, t * 0.70));
            l.push(vec2(at + b * 0.9 + w, t * 0.80));
            l.push(vec2(at + b * 1.3, t));
            l.push(vec2(at + b * 0.9 - w, t * 0.82));
            l.push(vec2(at + b * 0.7 - w * 0.35, t * 0.70));
        }
        self.d.lay(&l, z, paint);
    }

    /// A rough stone that lies or stands on the ground, folded once.
    pub fn boulder(&mut self, x: f32, y: f32, w: f32, h: f32, z: f32, paint: Paint) {
        let j: [f32; 5] = std::array::from_fn(|_| self.rng.signed() * 0.12);
        let top = x + w * j[0];
        self.cut(&[(x - w, y), (x + w, y), (x + w * (0.92 + j[1]), y + h * 0.48), (x + w * 0.48, y + h * (0.90 + j[2])), (top, y + h), (x - w * 0.56, y + h * (0.80 + j[3])), (x - w * (0.96 + j[4]), y + h * 0.40)], z, paint.of(Stuff::Crumpled));
        self.cut(&[(x + w * 0.10, y), (x + w * 0.97, y), (x + w * (0.88 + j[1]), y + h * 0.46), (x + w * 0.46, y + h * (0.86 + j[2])), (top + w * 0.05, y + h * 0.95), (x - w * 0.08, y + h * 0.50)], z + 0.025, paint.of(Stuff::Crumpled).shade(-0.18).tilt(0.45, 0.05));
        self.drift(&[(x - w * 0.62, y + h * 0.78), (top, y + h), (x + w * 0.55, y + h * 0.86)], h * 0.10, z + 0.05);
    }

    /// A branch that reaches into the picture from above, `side` says from where.
    pub fn bough(&mut self, side: f32, bark: Paint) -> Vec<P> {
        let way: Vec<P> = [(3.7f32, 4.6f32), (1.7, 2.1), (0.7, 1.35), (-0.4, 0.55), (-1.3, 0.35), (-2.0, -0.10)].iter().map(|p| (p.0 * side, p.1)).collect();
        self.limb(&way, 0.52, 0.02, 0.0, bark);
        let mut tips = vec![way[5]];
        for (k, (t, dx, dy)) in [(1usize, -1.2f32, -0.35f32), (2, 0.2, -1.15), (2, -1.3, 0.75), (3, -0.5, -0.95), (3, -1.1, 0.65), (4, -0.2, -0.65), (4, -0.8, 0.40)].into_iter().enumerate() {
            let p = way[t];
            let end = (p.0 + dx * side * self.rng.range(0.8, 1.15), p.1 + dy * self.rng.range(0.8, 1.15));
            let mid = (lerp(p.0, end.0, 0.55) + 0.10 * side, lerp(p.1, end.1, 0.45));
            self.limb(&[p, mid, end], 0.16 - 0.012 * k as f32, 0.012, -0.02 - 0.01 * (k % 3) as f32, bark);
            tips.push(end);
            for f in [0.45f32, 0.75] {
                let q = (lerp(p.0, end.0, f), lerp(p.1, end.1, f));
                let tip = (q.0 - side * self.rng.range(0.15, 0.40), q.1 + self.off(0.32));
                self.cut(&[(q.0, q.1 - 0.035), (q.0, q.1 + 0.035), tip], -0.03 - 0.01 * (k % 3) as f32, bark);
                tips.push(tip);
            }
        }
        tips
    }
}
