//! Things that hang and flutter: ropes, flags, tails and hair (chains), sails (sheets). Verlet
//! integration, so they stay stable no matter what the ship or the wind does.

use egui::{vec2, Vec2};

use crate::progress_bar::scene::rng::noise1;

/// A chain of points; the first one is held.
#[derive(Debug, Clone)]
pub struct Chain {
    pub p: Vec<Vec2>,
    old: Vec<Vec2>,
    pub link: f32,
}

/// Forces on a chain in pixels per second squared.
#[derive(Debug, Clone, Copy)]
pub struct Pull {
    pub gravity: f32,
    pub wind: Vec2,
    /// How much the wind wobbles, and how much air slows the chain down.
    pub flutter: f32,
    pub drag: f32,
    /// Direction the chain wants to keep at its root, and how strongly.
    pub rest: Vec2,
    pub stiff: f32,
}

impl Default for Pull {
    fn default() -> Self {
        Self { gravity: 220.0, wind: Vec2::ZERO, flutter: 0.0, drag: 2.0, rest: Vec2::ZERO, stiff: 0.0 }
    }
}

impl Chain {
    pub fn new(points: usize, link: f32, at: Vec2, along: Vec2) -> Self {
        let p: Vec<Vec2> = (0..points).map(|i| at + along * (link * i as f32)).collect();
        Self { old: p.clone(), p, link }
    }

    pub fn tip(&self) -> Vec2 {
        self.p[self.p.len() - 1]
    }

    /// Puts the whole chain somewhere else without tearing at it.
    pub fn shift(&mut self, by: Vec2) {
        for p in self.p.iter_mut().chain(&mut self.old) {
            *p += by;
        }
    }

    pub fn step(&mut self, dt: f32, anchor: Vec2, pull: &Pull, time: f32) {
        if (self.p[0] - anchor).length() > 60.0 {
            self.shift(anchor - self.p[0]);
        }
        let steps = (dt / 0.0125).ceil().max(1.0);
        let h = dt / steps;
        let from = self.p[0];
        let keep = (-pull.drag * h).exp();
        let n = self.p.len();
        for s in 1..=steps as usize {
            self.old[0] = self.p[0];
            self.p[0] = from + (anchor - from) * (s as f32 / steps);
            for i in 1..n {
                let t = i as f32 / n as f32;
                let gust = noise1(time * 5.1 - t * 3.7) * pull.flutter;
                let cross = vec2(-pull.wind.y, pull.wind.x) * (noise1(time * 3.3 - t * 4.9 + 40.0) * pull.flutter);
                let mut a = vec2(0.0, pull.gravity) + pull.wind * (1.0 + gust) + cross;
                if pull.stiff > 0.0 {
                    let want = self.p[0] + pull.rest * (self.link * i as f32);
                    a += (want - self.p[i]) * (pull.stiff * (1.0 - t));
                }
                let v = (self.p[i] - self.old[i]) * keep;
                self.old[i] = self.p[i];
                self.p[i] += v + a * (h * h);
            }
            for _ in 0..4 {
                for i in 1..n {
                    let d = self.p[i] - self.p[i - 1];
                    let len = d.length().max(1e-4);
                    let fix = d * ((len - self.link) / len);
                    if i == 1 {
                        self.p[i] -= fix;
                    } else {
                        self.p[i - 1] += fix * 0.5;
                        self.p[i] -= fix * 0.5;
                    }
                }
            }
        }
    }
}

pub type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(a: V3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// A sail: the upper edge is tied to its yard, the lower corners are held by ropes.
#[derive(Debug, Clone)]
pub struct Sheet {
    pub cols: usize,
    pub rows: usize,
    pub p: Vec<V3>,
    old: Vec<V3>,
    size: [f32; 2],
    /// 0 = fully set, 1 = rolled up at the yard.
    pub furl: f32,
}

impl Sheet {
    /// `width` along z, `height` down along y, hanging at the origin.
    pub fn new(cols: usize, rows: usize, width: f32, height: f32) -> Self {
        let p: Vec<V3> = (0..rows * cols)
            .map(|i| {
                let (c, r) = ((i % cols) as f32 / (cols - 1) as f32, (i / cols) as f32 / (rows - 1) as f32);
                [3.0 * (r * std::f32::consts::PI).sin(), -height * r, (c - 0.5) * width]
            })
            .collect();
        Self { cols, rows, old: p.clone(), p, size: [width, height], furl: 0.0 }
    }

    /// `wind` blows along x (forward), `sway` is how the ship itself moves (accelerations).
    /// `narrow` pulls the upper edge together (1 = full width).
    pub fn step(&mut self, dt: f32, wind: f32, flap: f32, sway: [f32; 2], time: f32) {
        let steps = (dt / 0.0125).ceil().max(1.0);
        let h = dt / steps;
        let (cols, rows) = (self.cols, self.rows);
        let set = 1.0 - 0.90 * self.furl;
        let (rest_x, rest_y) = (self.size[0] / (cols - 1) as f32, self.size[1] * set / (rows - 1) as f32);
        let keep = (-1.9 * h).exp();
        for s in 0..steps as usize {
            let t = time + s as f32 * h;
            let mut force = vec![[0.0f32; 3]; self.p.len()];
            for r in 0..rows - 1 {
                for c in 0..cols - 1 {
                    let i = r * cols + c;
                    let q = [i, i + 1, i + cols, i + cols + 1];
                    let n = cross(sub(self.p[q[3]], self.p[q[0]]), sub(self.p[q[2]], self.p[q[1]]));
                    let area = norm(n).max(1e-3);
                    let n = n.map(|v| v / area);
                    let gust = 1.0 + flap * noise1(t * 2.9 + r as f32 * 0.55 - c as f32 * 0.35);
                    let side = flap * 0.35 * noise1(t * 3.7 + c as f32 * 0.8 + 50.0);
                    let hit = (wind * gust * n[0] + wind * side * n[2]) * area * 0.012;
                    for k in q {
                        for a in 0..3 {
                            force[k][a] += n[a] * hit;
                        }
                    }
                }
            }
            for i in cols..self.p.len() {
                let a = [force[i][0] - sway[0], force[i][1] - 150.0 - sway[1], force[i][2]];
                for (k, a) in a.iter().enumerate() {
                    let v = (self.p[i][k] - self.old[i][k]) * keep;
                    self.old[i][k] = self.p[i][k];
                    self.p[i][k] += v.clamp(-3.0, 3.0) + a * h * h;
                }
            }
            for _ in 0..5 {
                let mut tie = |a: usize, b: usize, rest: f32| {
                    let d = sub(self.p[b], self.p[a]);
                    let len = norm(d).max(1e-4);
                    let (wa, wb) = if a < cols { (0.0, 1.0) } else { (0.5, 0.5) };
                    let k = (len - rest) / len;
                    for (x, v) in d.iter().enumerate() {
                        self.p[a][x] += v * k * wa;
                        self.p[b][x] -= v * k * wb;
                    }
                };
                for r in 0..rows {
                    for c in 0..cols {
                        let i = r * cols + c;
                        if c + 1 < cols && r > 0 {
                            tie(i, i + 1, rest_x);
                        }
                        if r + 1 < rows {
                            tie(i, i + cols, rest_y);
                        }
                    }
                }
                // Ropes at the lower corners.
                for (c, side) in [(0, -1.0), (cols - 1, 1.0)] {
                    let i = (rows - 1) * cols + c;
                    let hold = [2.5, -self.size[1] * set, side * (self.size[0] * 0.5 + 1.5)];
                    let d = sub(self.p[i], hold);
                    let len = norm(d);
                    let slack = 2.0 + 3.0 * self.furl;
                    if len > slack {
                        for (x, v) in d.iter().enumerate() {
                            self.p[i][x] -= v * (len - slack) / len;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rope_keeps_its_length_and_hangs_down() {
        let mut c = Chain::new(9, 4.0, vec2(50.0, 10.0), vec2(1.0, 0.0));
        for i in 0..600 {
            let t = i as f32 / 60.0;
            c.step(1.0 / 60.0, vec2(50.0 + 12.0 * (t * 3.0).sin(), 10.0), &Pull::default(), t);
            let len: f32 = c.p.windows(2).map(|p| (p[1] - p[0]).length()).sum();
            assert!((len - 32.0).abs() < 6.0, "{len}");
        }
        for i in 0..900 {
            c.step(1.0 / 60.0, vec2(50.0, 10.0), &Pull::default(), i as f32 / 60.0);
        }
        assert!((c.tip() - vec2(50.0, 42.0)).length() < 2.5, "{:?}", c.tip());
    }

    #[test]
    fn a_sail_fills_in_the_wind_and_never_explodes() {
        for hz in [30.0f32, 60.0, 144.0] {
            let mut s = Sheet::new(7, 6, 40.0, 34.0);
            let belly = |s: &Sheet| s.p.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
            for i in 0..(6.0 * hz) as usize {
                s.step(1.0 / hz, 90.0, 0.4, [0.0, 0.0], i as f32 / hz);
            }
            let full = belly(&s);
            assert!((3.0..24.0).contains(&full), "{full} at {hz}");
            for i in 0..(6.0 * hz) as usize {
                let jolt = if i % 40 == 0 { 900.0 } else { 0.0 };
                s.step(1.0 / hz, 400.0, 1.0, [jolt, -jolt], i as f32 / hz);
            }
            assert!(s.p.iter().flatten().all(|v| v.is_finite() && v.abs() < 90.0));
            s.furl = 1.0;
            for i in 0..(4.0 * hz) as usize {
                s.step(1.0 / hz, 30.0, 0.4, [0.0, 0.0], i as f32 / hz);
            }
            let low = s.p.iter().map(|p| p[1]).fold(0.0, f32::min);
            assert!(low > -14.0, "{low}");
        }
    }
}
