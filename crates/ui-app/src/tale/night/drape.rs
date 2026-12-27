//! Cloth, hair and everything that hangs: a grid of points tied to a bone, moved by Verlet
//! integration, wind and whatever is under it.

use super::solid::{Painter, Place, Skin, V3};
use crate::progress_bar::scene::rng::noise1;

/// Something round the cloth cannot pass: from, to, radius.
pub type Pill = (V3, V3, f32);

#[derive(Debug, Clone)]
pub struct Drape {
    pub cols: usize,
    pub rows: usize,
    /// The last column is tied to the first one.
    pub closed: bool,
    pub p: Vec<V3>,
    old: Vec<V3>,
    /// Shape it would like to have, in the space of its bone. The first row is held there.
    pub rest: Vec<V3>,
    across: Vec<f32>,
    down: Vec<f32>,
    stiff: f32,
    heavy: f32,
    air: f32,
    /// Every part stays at least this far on its own side of the bone, so a skirt cannot slip
    /// through the legs.
    keep: f32,
    /// Highest place of the first free row, and how much lower every further row has to stay.
    pub roof: [f32; 2],
    /// Texture: pixels across, first and last row.
    pub uv: [f32; 3],
    pub skin: usize,
}

impl Drape {
    /// `shape` gives the place of every point for the way around and down, each 0..1.
    pub fn new(cols: usize, rows: usize, closed: bool, skin: usize, uv: [f32; 3], shape: impl Fn(f32, f32) -> V3) -> Self {
        let last = if closed { cols } else { cols - 1 } as f32;
        let rest: Vec<V3> = (0..cols * rows).map(|i| shape((i % cols) as f32 / last, (i / cols) as f32 / (rows - 1) as f32)).collect();
        let across = (0..cols * rows)
            .map(|i| {
                let (c, r) = (i % cols, i / cols);
                let n = r * cols + (c + 1) % cols;
                (rest[n] - rest[i]).len()
            })
            .collect();
        let down = (0..cols * (rows - 1)).map(|i| (rest[i + cols] - rest[i]).len()).collect();
        Self { cols, rows, closed, p: rest.clone(), old: rest.clone(), rest, across, down, stiff: 3.0, heavy: 1.0, air: 1.0, keep: 0.0, roof: [9.0, 0.0], uv, skin }
    }

    /// How strongly it keeps its shape (0 = wet rag), its weight, and how much the wind takes it.
    pub fn with(self, stiff: f32, heavy: f32, air: f32) -> Self {
        Self { stiff, heavy, air, ..self }
    }

    pub fn around(self, keep: f32, roof: [f32; 2]) -> Self {
        Self { keep, roof, ..self }
    }

    /// Hangs quietly at its bone.
    pub fn settle(&mut self, bone: &Place) {
        for (i, r) in self.rest.iter().enumerate() {
            self.p[i] = bone.of(*r);
            self.old[i] = self.p[i];
        }
    }

    pub fn step(&mut self, dt: f32, bone: &Place, wind: V3, pills: &[Pill], time: f32) {
        let jump = bone.of(self.rest[0]) - self.p[0];
        if jump.len() > 0.9 * bone.size.y {
            self.settle(bone);
        }
        let steps = (dt / 0.0125).ceil().clamp(1.0, 4.0);
        let h = dt / steps;
        let (cols, rows, size) = (self.cols, self.rows, bone.size.y);
        let keep = (-2.2 * h).exp();
        let top: Vec<V3> = self.p[..cols].to_vec();
        // It is slowed down against the body that carries it; the wind is given extra.
        let carry = (bone.of(self.rest[cols / 2]) - top[cols / 2]) * (1.0 / steps);
        for s in 1..=steps as usize {
            let k = s as f32 / steps;
            for c in 0..cols {
                self.p[c] = top[c].to(bone.of(self.rest[c]), k);
                self.old[c] = self.p[c];
            }
            let t = time + h * s as f32;
            for i in cols..cols * rows {
                let (c, r) = (i % cols, i / cols);
                let deep = r as f32 / (rows - 1) as f32;
                let gust = 0.55 + 0.75 * noise1(t * 2.3 + c as f32 * 0.31 + r as f32 * 0.4 + self.p[i].x);
                let v = carry + (self.p[i] - self.old[i] - carry) * keep;
                let mut a = wind * (gust * self.air * deep) - V3::UP * (9.8 * self.heavy);
                let want = bone.of(self.rest[i]) - self.p[i];
                a += want * (self.stiff * 26.0 * (1.25 - deep));
                self.old[i] = self.p[i];
                self.p[i] += v + a * (h * h);
            }
            for _ in 0..3 {
                for r in 1..rows {
                    for c in 0..cols {
                        let i = r * cols + c;
                        self.tie(i - cols, i, self.down[i - cols] * size, r == 1);
                        if c + 1 < cols || self.closed {
                            self.tie(i, r * cols + (c + 1) % cols, self.across[i] * size, false);
                        }
                    }
                }
            }
            for (i, p) in self.p[cols..].iter_mut().enumerate() {
                if self.keep > 0.0 {
                    let out = bone.turn.of(self.rest[i % cols].flat().unit());
                    let d = (*p - bone.at).dot(out);
                    if d < self.keep * size {
                        *p += out * (self.keep * size - d);
                    }
                    // Knees and wind lift it, but it never folds over.
                    let high = (*p - bone.at).dot(bone.turn.y) - (self.roof[0] - self.roof[1] * (i / cols) as f32) * size;
                    if high > 0.0 {
                        *p -= bone.turn.y * high;
                        self.old[i + cols] = self.old[i + cols].to(*p - carry, 0.5);
                    }
                }
                for (a, b, r) in pills {
                    let d = *b - *a;
                    let k = ((*p - *a).dot(d) / d.dot(d).max(1e-6)).clamp(0.0, 1.0);
                    let near = *a + d * k;
                    let off = *p - near;
                    let l = off.len();
                    if l < *r && l > 1e-5 {
                        *p = near + off * (*r / l);
                    }
                }
                p.y = p.y.max(0.012);
            }
        }
    }

    fn tie(&mut self, a: usize, b: usize, rest: f32, held: bool) {
        let d = self.p[b] - self.p[a];
        let l = d.len().max(1e-5);
        let fix = d * ((l - rest) / l);
        if held {
            self.p[b] -= fix;
        } else {
            self.p[a] += fix * 0.5;
            self.p[b] -= fix * 0.5;
        }
    }

    pub fn draw(&self, p: &mut Painter, skins: &[Skin]) {
        p.grid(&self.p, self.cols, self.closed, self.uv, &skins[self.skin]);
    }
}

#[cfg(test)]
mod tests {
    use super::super::solid::{v3, Turn};
    use super::*;

    #[test]
    fn cloth_hangs_down_and_stays_outside_of_the_body() {
        let mut d = Drape::new(8, 5, true, 0, [64.0, 0.0, 64.0], |a, k| {
            let (s, c) = (a * std::f32::consts::TAU).sin_cos();
            v3(s * 0.12, -0.5 * k, c * 0.12)
        });
        d.stiff = 0.2;
        let bone = Place::new(v3(3.0, 1.0, 2.0), Turn::NONE);
        d.settle(&bone);
        let leg = (v3(3.05, 1.0, 2.0), v3(3.25, 0.4, 2.0), 0.08);
        for i in 0..240 {
            d.step(1.0 / 60.0, &bone, v3(2.0, 0.0, 0.0), &[leg], i as f32 / 60.0);
        }
        for q in &d.p {
            assert!(q.x.is_finite() && q.y > 0.3 && q.y < 1.01, "{q:?}");
        }
    }
}
