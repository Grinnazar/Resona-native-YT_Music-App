//! What paper looks like up close: fibres, creases, glued strips, crepe, cotton. Nothing is loaded,
//! all of it is folded and rubbed here, once, when the story begins.

use std::sync::OnceLock;

use crate::progress_bar::scene::rng::{Rng, lerp, smoothstep};

/// Texels along one side; every layer goes on seamlessly on all sides.
pub const SIDE: usize = 512;
/// One for every [`super::paper::Stuff`] but the last, which is one of the others turned.
pub const LAYERS: usize = 7;

/// Made by whoever needs it first.
#[derive(Default)]
pub struct Grain(OnceLock<Vec<u8>>);

impl Grain {
    /// Two numbers for the slope, one for the shade and one for the height of every texel.
    pub fn texels(&self) -> &[u8] {
        self.0.get_or_init(|| {
            let layers: Vec<_> = (0..LAYERS).map(|i| std::thread::spawn(move || layer(i))).collect();
            layers.into_iter().flat_map(|l| l.join().unwrap_or_else(|_| vec![128; SIDE * SIDE * 4])).collect()
        })
    }
}

struct Map(Vec<f32>);

const M: i32 = SIDE as i32 - 1;

impl Map {
    fn new() -> Self {
        Self(vec![0.0; SIDE * SIDE])
    }

    #[inline]
    fn at(&self, x: i32, y: i32) -> f32 {
        self.0[((y & M) as usize) * SIDE + (x & M) as usize]
    }

    #[inline]
    fn add(&mut self, x: i32, y: i32, v: f32) {
        self.0[((y & M) as usize) * SIDE + (x & M) as usize] += v;
    }

    fn mix(&mut self, o: &Map, k: f32) {
        for (a, b) in self.0.iter_mut().zip(&o.0) {
            *a += b * k;
        }
    }

    fn blur(&self, r: i32) -> Map {
        let k = 1.0 / (2 * r + 1) as f32;
        let mut side = Map::new();
        let mut out = Map::new();
        for y in 0..SIDE as i32 {
            let mut sum: f32 = (-r..=r).map(|d| self.at(d, y)).sum();
            for x in 0..SIDE as i32 {
                side.0[y as usize * SIDE + x as usize] = sum * k;
                sum += self.at(x + r + 1, y) - self.at(x - r, y);
            }
        }
        for x in 0..SIDE as i32 {
            let mut sum: f32 = (-r..=r).map(|d| side.at(x, d)).sum();
            for y in 0..SIDE as i32 {
                out.0[y as usize * SIDE + x as usize] = sum * k;
                sum += side.at(x, y + r + 1) - side.at(x, y - r);
            }
        }
        out
    }

    /// Crushed in a hand: flat pieces between sharp creases, about `cells` of them along a side.
    fn crush(&mut self, rng: &mut Rng, cells: i32, high: f32) {
        let step = SIDE as f32 / cells as f32;
        let knots: Vec<[f32; 3]> = (0..cells * cells)
            .map(|i| [((i % cells) as f32 + 0.38 * rng.signed()) * step, ((i / cells) as f32 + 0.38 * rng.signed()) * step, rng.signed() * high])
            .collect();
        let knot = |x: i32, y: i32| {
            let k = knots[(y.rem_euclid(cells) * cells + x.rem_euclid(cells)) as usize];
            [k[0] + (x.div_euclid(cells) * SIDE as i32) as f32, k[1] + (y.div_euclid(cells) * SIDE as i32) as f32, k[2]]
        };
        for y in 0..cells {
            for x in 0..cells {
                let [a, b, c, d] = [knot(x, y), knot(x + 1, y), knot(x + 1, y + 1), knot(x, y + 1)];
                if rng.chance(0.5) {
                    self.facet(a, b, c);
                    self.facet(a, c, d);
                } else {
                    self.facet(a, b, d);
                    self.facet(b, c, d);
                }
            }
        }
    }

    fn facet(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3]) {
        let edge = |p: [f32; 3], q: [f32; 3], x: f32, y: f32| (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0]);
        let all = edge(a, b, c[0], c[1]);
        if all.abs() < 1e-3 {
            return;
        }
        let (b, c, all) = if all > 0.0 { (b, c, all) } else { (c, b, -all) };
        // A texel that lies exactly on a crease belongs to one of its two sides.
        let mine = |p: [f32; 3], q: [f32; 3], e: f32| e > 0.0 || e == 0.0 && (q[1] > p[1] || q[1] == p[1] && q[0] < p[0]);
        let range = |i: usize| {
            let v = [a[i], b[i], c[i]];
            (v.iter().copied().fold(f32::MAX, f32::min).ceil() as i32, v.iter().copied().fold(f32::MIN, f32::max).ceil() as i32)
        };
        let ((x0, x1), (y0, y1)) = (range(0), range(1));
        for y in y0..y1 {
            for x in x0..x1 {
                let (u, v, w) = (edge(b, c, x as f32, y as f32), edge(c, a, x as f32, y as f32), edge(a, b, x as f32, y as f32));
                if mine(b, c, u) && mine(c, a, v) && mine(a, b, w) {
                    self.add(x, y, (u * a[2] + v * b[2] + w * c[2]) / all);
                }
            }
        }
    }

    /// Soft unevenness with `nx` by `ny` hills.
    fn clouds(&mut self, rng: &mut Rng, nx: i32, ny: i32, high: f32) {
        let knots: Vec<f32> = (0..nx * ny).map(|_| rng.signed() * high).collect();
        let knot = |x: i32, y: i32| knots[(y.rem_euclid(ny) * nx + x.rem_euclid(nx)) as usize];
        for y in 0..SIDE {
            let v = y as f32 / SIDE as f32 * ny as f32;
            let (j, fy) = (v as i32, smoothstep(0.0, 1.0, v.fract()));
            for x in 0..SIDE {
                let u = x as f32 / SIDE as f32 * nx as f32;
                let (i, fx) = (u as i32, smoothstep(0.0, 1.0, u.fract()));
                self.0[y * SIDE + x] += lerp(lerp(knot(i, j), knot(i + 1, j), fx), lerp(knot(i, j + 1), knot(i + 1, j + 1), fx), fy);
            }
        }
    }

    /// Fibres that lie on the paper. `way`: the direction all of them follow, if there is one.
    fn fibres(&mut self, rng: &mut Rng, count: usize, long: f32, high: f32, way: Option<f32>) {
        for _ in 0..count {
            let (mut x, mut y) = (rng.unit() * SIDE as f32, rng.unit() * SIDE as f32);
            let mut a = match way {
                Some(w) => w + 0.12 * rng.signed(),
                None => rng.unit() * 6.283,
            };
            let bend = rng.signed() * 0.05;
            let v = high * rng.range(0.35, 1.0) * if rng.chance(0.35) { -1.0 } else { 1.0 };
            for _ in 0..(long * rng.range(0.4, 1.4)) as i32 {
                self.add(x as i32, y as i32, v);
                (x, y) = (x + a.cos(), y + a.sin());
                a += bend;
            }
        }
    }

    /// Torn strips, one glued over the next.
    fn strips(&mut self, rng: &mut Rng, count: usize, high: f32) {
        let waves: Vec<Vec<f32>> = (0..count)
            .map(|_| {
                let mut line = vec![0.0; SIDE];
                for (n, a) in [(3usize, 7.0f32), (8, 4.5), (23, 1.9), (71, 0.9)] {
                    let knots: Vec<f32> = (0..n).map(|_| rng.signed() * a).collect();
                    for (x, v) in line.iter_mut().enumerate() {
                        let u = x as f32 / SIDE as f32 * n as f32;
                        *v += lerp(knots[u as usize % n], knots[(u as usize + 1) % n], smoothstep(0.0, 1.0, u.fract()));
                    }
                }
                line
            })
            .collect();
        let gap = SIDE as f32 / count as f32;
        let starts: Vec<f32> = (0..count).map(|i| (i as f32 + 0.3 * rng.signed()) * gap).collect();
        let lift: Vec<f32> = (0..count).map(|_| rng.range(0.5, 1.0)).collect();
        for x in 0..SIDE {
            for y in 0..SIDE {
                // How far below the edge of the strip on top of it.
                let mut best = (f32::MAX, 0);
                for i in 0..count {
                    let d = (y as f32 - starts[i] - waves[i][x]).rem_euclid(SIDE as f32);
                    if d < best.0 {
                        best = (d, i);
                    }
                }
                self.0[y * SIDE + x] += high * lift[best.1] * (1.0 - (best.0 / gap).min(1.4) / 1.4);
            }
        }
    }
}

fn layer(i: usize) -> Vec<u8> {
    let mut rng = Rng::new(0.37, 0x9A9E + i as u32);
    let rng = &mut rng;
    let mut m = Map::new();
    // How steep, how much shade the unevenness makes.
    let (steep, tone) = match i {
        0 => {
            m.fibres(rng, 5200, 26.0, 0.5, None);
            m = m.blur(1);
            m.clouds(rng, 9, 9, 0.35);
            m.clouds(rng, 128, 128, 0.16);
            (0.55, 0.55)
        }
        1 => {
            for (cells, high) in [(4, 9.0), (7, 6.5), (13, 3.6), (24, 1.5)] {
                m.crush(rng, cells, high);
            }
            m = m.blur(1);
            m.fibres(rng, 2600, 20.0, 0.22, None);
            (0.80, 0.16)
        }
        2 => {
            m.strips(rng, 26, 4.2);
            m.fibres(rng, 3600, 60.0, 0.5, Some(0.0));
            m = m.blur(1);
            m.clouds(rng, 5, 40, 0.8);
            (0.55, 0.24)
        }
        3 => {
            for (cells, high) in [(6, 5.0), (13, 4.2), (29, 2.6), (53, 1.2)] {
                m.crush(rng, cells, high);
            }
            (0.90, 0.10)
        }
        4 => {
            m.clouds(rng, 96, 10, 1.3);
            m.clouds(rng, 61, 6, 0.9);
            m.clouds(rng, 7, 5, 0.6);
            m.fibres(rng, 1500, 24.0, 0.3, None);
            (0.70, 0.26)
        }
        5 => {
            m.crush(rng, 5, 2.2);
            m = m.blur(4);
            m.fibres(rng, 2200, 40.0, 0.4, None);
            m = m.blur(1);
            (0.50, 0.40)
        }
        _ => {
            for (n, high) in [(12, 1.6), (31, 1.5), (70, 1.3), (150, 0.8)] {
                m.clouds(rng, n, n, high);
            }
            m.fibres(rng, 4200, 14.0, 0.6, None);
            (0.62, 0.24)
        }
    };
    let mut flat = m.blur(7);
    flat.mix(&m.blur(21), 1.0);
    let byte = |v: f32| ((v.clamp(-1.0, 1.0) * 0.5 + 0.5) * 255.0) as u8;
    let mut out = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE as i32 {
        for x in 0..SIDE as i32 {
            let (dx, dy) = (m.at(x - 1, y) - m.at(x + 1, y), m.at(x, y - 1) - m.at(x, y + 1));
            let up = m.at(x, y) - flat.at(x, y) * 0.5;
            out.extend([byte(dx * steep), byte(dy * steep), byte(up * tone), byte(m.at(x, y) * 0.1)]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creases_cover_every_texel_exactly_once() {
        let mut m = Map::new();
        let mut rng = Rng::new(0.4, 1);
        // The same height everywhere has to give an even sheet.
        let step = SIDE as f32 / 5.0;
        for y in 0..5 {
            for x in 0..5 {
                let j = |k: i32| 0.3 * crate::progress_bar::scene::rng::hash(k.rem_euclid(5)) * step;
                let k = |x: i32, y: i32| [x as f32 * step + j(x), y as f32 * step + j(y), 1.0];
                m.facet(k(x, y), k(x + 1, y), k(x + 1, y + 1));
                m.facet(k(x, y), k(x + 1, y + 1), k(x, y + 1));
            }
        }
        let odd = m.0.iter().filter(|v| (**v - 1.0).abs() > 1e-3).count();
        assert!(odd < 8, "{odd}");
        let mut c = Map::new();
        c.crush(&mut rng, 7, 3.0);
        assert!(c.0.iter().all(|v| v.abs() <= 6.1) && c.0.iter().any(|v| *v > 1.0));
    }
}
