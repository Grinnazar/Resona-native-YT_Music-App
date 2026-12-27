//! Smoke, steam and fog: an incompressible gas on a grid (stable fluids with vorticity).
//!
//! The wind lives on a coarse grid, the smoke itself on one that is twice as fine. Warm smoke rises.

use super::rng::fbm3;
use super::{Field, Pointer, Stage};

#[derive(Debug, Clone, Copy)]
pub struct Nature {
    /// Upward acceleration of fully warm, dense smoke in points per second².
    pub buoyancy: f32,
    /// Seconds until smoke has thinned out to a third.
    pub fade: f32,
    /// Seconds until it has cooled down to a third.
    pub cool: f32,
    /// Strength of the small eddies that keep smoke curling.
    pub swirl: f32,
    /// Lowest point the smoke can reach, relative to the rail.
    pub floor: f32,
    /// Size of the grid cells relative to the finest useful one; soft fog can do with more.
    pub coarse: f32,
}

pub struct Smoke {
    pub nature: Nature,
    cell: f32,
    x0: f32,
    nx: usize,
    ny: usize,
    /// Wind through the left and lower side of every cell.
    u: Vec<f32>,
    v: Vec<f32>,
    curl: Vec<f32>,
    spare: Vec<f32>,
    /// (amount, warmth) on the fine grid, `2 nx * 2 ny`.
    gas: Vec<[f32; 2]>,
    gas_next: Vec<[f32; 2]>,
    gas_back: Vec<[f32; 2]>,
    /// Smallest and largest value a fine cell may take after the correction.
    range: Vec<[f32; 2]>,
    gusts: Vec<[f32; 2]>,
    /// Coarse cells with smoke in or next to them.
    busy: Vec<bool>,
    /// Runs of columns the wind is worked out for: where there is smoke and a bit around it.
    windy: Vec<(usize, usize)>,
    time: f32,
    /// Time the wind still has to catch up with.
    owed: f32,
}

/// The wind changes slowly, so it is only worked out about this often; the smoke moves every frame.
const WIND_PERIOD: f32 = 1.0 / 36.0;

impl Smoke {
    pub fn new(stage: Stage, nature: Nature) -> Self {
        // Coarser for long bars, which keeps the work per frame bounded.
        let cell = nature.coarse * (3.2 + (stage.w - 360.0).max(0.0) * 0.0013).min(4.9);
        let x0 = -20.0;
        let nx = ((stage.w + 40.0) / cell).ceil() as usize;
        let ny = ((stage.up + 6.0 - nature.floor) / cell).ceil() as usize;
        let n = nx * ny;
        Self {
            nature,
            cell,
            x0,
            nx,
            ny,
            u: vec![0.0; n],
            v: vec![0.0; n],
            curl: vec![0.0; n],
            spare: vec![0.0; n],
            gas: vec![[0.0; 2]; n * 4],
            gas_next: vec![[0.0; 2]; n * 4],
            gas_back: vec![[0.0; 2]; n * 4],
            range: vec![[0.0; 2]; n * 4],
            gusts: Vec::new(),
            busy: vec![false; n],
            windy: Vec::new(),
            time: 0.0,
            owed: 0.0,
        }
    }

    /// Adds smoke with a soft round brush. `rate` is the amount per second at the centre.
    pub fn emit(&mut self, x: f32, y: f32, radius: f32, rate: f32, warmth: f32, dt: f32) {
        let half = self.cell * 0.5;
        let (w, h) = (self.nx * 2, self.ny * 2);
        let (cx, cy) = ((x - self.x0) / half - 0.5, (y - self.nature.floor) / half - 0.5);
        let r = (radius / half).max(0.8);
        for j in ((cy - r).max(0.0) as usize)..=((cy + r).max(0.0) as usize).min(h - 1) {
            for i in ((cx - r).max(0.0) as usize)..=((cx + r).max(0.0) as usize).min(w - 1) {
                let q = 1.0 - ((i as f32 - cx).powi(2) + (j as f32 - cy).powi(2)) / (r * r);
                if q > 0.0 {
                    let g = &mut self.gas[j * w + i];
                    let add = rate * dt * q;
                    g[1] = (g[1] * g[0] + warmth * add) / (g[0] + add).max(1e-5);
                    g[0] = (g[0] + add).min(1.6);
                }
            }
        }
    }

    /// Pushes the air around `(x, y)`.
    pub fn blow(&mut self, x: f32, y: f32, radius: f32, vx: f32, vy: f32) {
        let r = radius / self.cell;
        let (cx, cy) = ((x - self.x0) / self.cell, (y - self.nature.floor) / self.cell);
        for j in ((cy - r).max(1.0) as usize)..((cy + r + 1.0).max(1.0) as usize).min(self.ny) {
            for i in ((cx - r).max(1.0) as usize)..((cx + r + 1.0).max(1.0) as usize).min(self.nx) {
                let fall = |dx: f32, dy: f32| (1.0 - (dx * dx + dy * dy) / (r * r)).max(0.0);
                let c = j * self.nx + i;
                self.u[c] += vx * fall(i as f32 - cx, j as f32 + 0.5 - cy);
                self.v[c] += vy * fall(i as f32 + 0.5 - cx, j as f32 - cy);
            }
        }
    }

    /// Advances the gas. `breeze` is the wind the air tends to, on top of its own turbulence.
    pub fn step(&mut self, dt: f32, breeze: f32, turbulence: f32, pointer: Option<Pointer>) {
        self.time += dt;
        if let Some(p) = pointer {
            let push = 7.0 * dt;
            self.blow(p.x, p.y, 24.0, p.vx * push, p.vy * push);
        }
        self.owed += dt;
        if self.owed + dt * 0.5 >= WIND_PERIOD {
            let dt = std::mem::take(&mut self.owed).min(0.05);
            self.find_windy(breeze);
            self.add_forces(dt, breeze, turbulence);
            self.make_incompressible();
            self.carry_wind(dt);
        }
        self.carry_gas(dt);
    }

    /// Finds the columns with smoke in reach. The air elsewhere just follows the breeze.
    fn find_windy(&mut self, breeze: f32) {
        const MARGIN: usize = 7;
        let (nx, ny) = (self.nx, self.ny);
        self.windy.clear();
        for i in 0..nx {
            if (0..ny).any(|j| self.busy[j * nx + i]) {
                let (from, to) = (i.saturating_sub(MARGIN).max(1), (i + MARGIN + 1).min(nx - 1));
                match self.windy.last_mut() {
                    Some(run) if run.1 >= from => run.1 = to,
                    _ => self.windy.push((from, to)),
                }
            }
        }
        let mut at = 0;
        for &(from, to) in self.windy.iter().chain([(nx, nx)].iter()) {
            for j in 0..ny {
                self.u[j * nx + at..j * nx + from].fill(breeze);
                self.v[j * nx + at..j * nx + from].fill(0.0);
            }
            at = to;
        }
    }

    fn add_forces(&mut self, dt: f32, breeze: f32, turbulence: f32) {
        let (nx, ny, cell) = (self.nx, self.ny, self.cell);
        let fine = nx * 2;
        let calm = (-dt / 1.6).exp();
        // Slow, never repeating gusts. They are much bigger than a cell, so a loose net of them will do.
        const NET: usize = 5;
        let (gw, gh) = (nx / NET + 2, ny / NET + 2);
        self.gusts.clear();
        for j in 0..gh {
            for i in 0..gw {
                let (x, y) = ((i * NET) as f32 * cell, (j * NET) as f32 * cell);
                self.gusts.push([
                    fbm3(x * 0.013, y * 0.02, self.time * 0.23) * turbulence,
                    fbm3(x * 0.017 + 40.0, y * 0.02, self.time * 0.27) * turbulence * 0.5,
                ]);
            }
        }
        let columns = || self.windy.iter().flat_map(|&(from, to)| from..to);
        for j in 1..ny {
            let (gj, ty) = (j / NET, (j % NET) as f32 / NET as f32);
            for i in columns() {
                let c = j * nx + i;
                let (gi, tx) = (i / NET, (i % NET) as f32 / NET as f32);
                let g = |n: usize| {
                    let (a, b) = (self.gusts[gj * gw + gi][n], self.gusts[gj * gw + gi + 1][n]);
                    let (c, d) = (self.gusts[(gj + 1) * gw + gi][n], self.gusts[(gj + 1) * gw + gi + 1][n]);
                    (a + (b - a) * tx) * (1.0 - ty) + (c + (d - c) * tx) * ty
                };
                let lift = |a: usize| {
                    let g = self.gas[a];
                    g[0].min(1.0) * g[1]
                };
                let below = (j * 2 - 1) * fine + i * 2;
                let rise = 0.25 * (lift(below) + lift(below + 1) + lift(below + fine) + lift(below + fine + 1));
                self.u[c] = (self.u[c] - breeze) * calm + breeze + g(0) * dt;
                self.v[c] = self.v[c] * calm + (rise * self.nature.buoyancy + g(1)) * dt;
            }
        }
        if self.nature.swirl <= 0.0 {
            return;
        }
        for j in 1..ny - 1 {
            for i in columns() {
                let c = j * nx + i;
                self.curl[c] = (self.v[c] - self.v[c - 1] - self.u[c] + self.u[c - nx]) / cell;
            }
        }
        // Vorticity confinement: gives back the eddies the coarse grid swallows.
        for j in 2..ny - 2 {
            for i in self.windy.iter().flat_map(|&(from, to)| from + 1..to - 1) {
                let c = j * nx + i;
                let gx = self.curl[c + 1].abs() - self.curl[c - 1].abs();
                let gy = self.curl[c + nx].abs() - self.curl[c - nx].abs();
                let k = self.nature.swirl * self.curl[c] * cell * dt / ((gx * gx + gy * gy).sqrt() + 1e-3);
                self.u[c] += gy * k;
                self.v[c] -= gx * k;
            }
        }
    }

    fn make_incompressible(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
        self.v[..nx].fill(0.0);
        for _ in 0..14 {
            for j in 0..ny - 1 {
                let below = if j == 0 { 0.0 } else { 1.0 };
                let share = -1.75 / (3.0 + below);
                for &(from, to) in &self.windy {
                    let (v_row, v_above) = self.v[j * nx..(j + 2) * nx].split_at_mut(nx);
                    let u = &mut self.u[j * nx + from..=j * nx + to];
                    let (v_row, v_above) = (&mut v_row[from..to], &mut v_above[from..to]);
                    let mut left = u[0];
                    for k in 0..to - from {
                        let p = (u[k + 1] - left + v_above[k] - v_row[k]) * share;
                        u[k] = left - p;
                        left = u[k + 1] + p;
                        v_row[k] -= below * p;
                        v_above[k] += p;
                    }
                    u[to - from] = left;
                }
            }
        }
    }

    /// Bilinear lookup at grid position `(x, y)` in cells.
    #[inline]
    fn sample(a: &[f32], nx: usize, ny: usize, x: f32, y: f32) -> f32 {
        let (x, y) = (x.clamp(0.0, nx as f32 - 1.001), y.clamp(0.0, ny as f32 - 1.001));
        let (i, j) = (x as usize, y as usize);
        let (tx, ty) = (x - i as f32, y - j as f32);
        let c = j * nx + i;
        (a[c] * (1.0 - tx) + a[c + 1] * tx) * (1.0 - ty) + (a[c + nx] * (1.0 - tx) + a[c + nx + 1] * tx) * ty
    }

    /// Wind at a point of the bar.
    #[inline]
    pub fn wind(&self, x: f32, y: f32) -> (f32, f32) {
        let (gx, gy) = ((x - self.x0) / self.cell, (y - self.nature.floor) / self.cell);
        (Self::sample(&self.u, self.nx, self.ny, gx, gy - 0.5), Self::sample(&self.v, self.nx, self.ny, gx - 0.5, gy))
    }

    fn carry_wind(&mut self, dt: f32) {
        let (nx, ny, k) = (self.nx, self.ny, dt / self.cell);
        self.curl.copy_from_slice(&self.u);
        self.spare.copy_from_slice(&self.v);
        for j in 0..ny - 1 {
            for i in self.windy.iter().flat_map(|&(from, to)| from..to) {
                let c = j * nx + i;
                let (u, v) = (&self.u, &self.v);
                // Speed in the middle of the left side, then in the middle of the lower side.
                let (vx, vy) = (u[c], 0.25 * (v[c - 1] + v[c] + v[c + nx - 1] + v[c + nx]));
                self.curl[c] = Self::sample(u, nx, ny, i as f32 - vx * k, j as f32 - vy * k);
                if j > 0 {
                    let (vx, vy) = (0.25 * (u[c - nx] + u[c - nx + 1] + u[c] + u[c + 1]), v[c]);
                    self.spare[c] = Self::sample(v, nx, ny, i as f32 - vx * k, j as f32 - vy * k);
                }
            }
        }
        std::mem::swap(&mut self.u, &mut self.curl);
        std::mem::swap(&mut self.v, &mut self.spare);
    }

    /// Bilinear lookup in the gas together with the range of the four values around it.
    #[inline]
    fn sample_gas(a: &[[f32; 2]], w: usize, h: usize, x: f32, y: f32) -> ([f32; 2], f32, f32) {
        let (x, y) = (x.clamp(0.0, w as f32 - 1.001), y.clamp(0.0, h as f32 - 1.001));
        let (i, j) = (x as usize, y as usize);
        let (tx, ty) = (x - i as f32, y - j as f32);
        let c = j * w + i;
        let q = [a[c], a[c + 1], a[c + w], a[c + w + 1]];
        let k = [(1.0 - tx) * (1.0 - ty), tx * (1.0 - ty), (1.0 - tx) * ty, tx * ty];
        let mix = |n: usize| q[0][n] * k[0] + q[1][n] * k[1] + q[2][n] * k[2] + q[3][n] * k[3];
        let lo = q[0][0].min(q[1][0]).min(q[2][0]).min(q[3][0]);
        let hi = q[0][0].max(q[1][0]).max(q[2][0]).max(q[3][0]);
        ([mix(0), mix(1)], lo, hi)
    }

    /// Marks the coarse cells smoke can get to within this step.
    fn find_busy(&mut self, dt: f32) {
        let (nx, ny) = (self.nx, self.ny);
        let w = nx * 2;
        let fastest = self.u.iter().chain(&self.v).fold(0.0f32, |m, v| m.max(v.abs()));
        let reach = (fastest * dt / self.cell).ceil().min(4.0) as usize + 1;
        self.busy.fill(false);
        for j in 0..ny {
            for i in 0..nx {
                let f = j * 2 * w + i * 2;
                if self.gas[f][0] + self.gas[f + 1][0] + self.gas[f + w][0] + self.gas[f + w + 1][0] > 2e-3 {
                    for y in j.saturating_sub(reach)..(j + reach + 1).min(ny) {
                        self.busy[y * nx + i.saturating_sub(reach)..y * nx + (i + reach + 1).min(nx)].fill(true);
                    }
                }
            }
        }
    }

    /// Moves the smoke with the wind, there and back again (MacCormack), which keeps wisps sharp.
    fn carry_gas(&mut self, dt: f32) {
        self.find_busy(dt);
        let (nx, w, h) = (self.nx, self.nx * 2, self.ny * 2);
        let k = dt / (self.cell * 0.5);
        let thin = (-dt / self.nature.fade).exp();
        let cool = (-dt / self.nature.cool).exp();
        for j in 0..h {
            // Rows of the wind grid around this fine row and how much the upper one counts.
            let (u_low, u_up) = (j.div_ceil(2).saturating_sub(1), j.div_ceil(2).min(self.ny - 1));
            let u_mix = if j % 2 == 0 { 0.75 } else { 0.25 };
            let (v_low, v_up) = (j / 2, (j / 2 + 1).min(self.ny - 1));
            let v_mix = if j % 2 == 0 { 0.25 } else { 0.75 };
            for i in 0..w {
                let c = j * w + i;
                if !self.busy[(j / 2) * nx + i / 2] {
                    self.gas_next[c] = [0.0; 2];
                    continue;
                }
                let u_at = |row: usize| {
                    let (n, t) = (row * nx + i / 2, if i % 2 == 0 { 0.25 } else { 0.75 });
                    let next = if i / 2 + 1 < nx { self.u[n + 1] } else { self.u[n] };
                    self.u[n] + (next - self.u[n]) * t
                };
                let v_at = |row: usize| {
                    let left = i.div_ceil(2).saturating_sub(1);
                    let (a, b) = (self.v[row * nx + left], self.v[row * nx + i.div_ceil(2).min(nx - 1)]);
                    a + (b - a) * if i % 2 == 0 { 0.75 } else { 0.25 }
                };
                let u = k * (u_at(u_low) * (1.0 - u_mix) + u_at(u_up) * u_mix);
                let v = k * (v_at(v_low) * (1.0 - v_mix) + v_at(v_up) * v_mix);
                self.gas_back[c] = [u, v];
                let (gas, lo, hi) = Self::sample_gas(&self.gas, w, h, i as f32 - u, j as f32 - v);
                self.gas_next[c] = gas;
                self.range[c] = [lo, hi];
            }
        }
        for j in 0..h {
            for i in 0..w {
                let c = j * w + i;
                let ahead = self.gas_next[c];
                if ahead[0] < 1e-3 {
                    self.gas_back[c] = [0.0; 2];
                    continue;
                }
                let [u, v] = self.gas_back[c];
                let round_trip = Self::sample_gas(&self.gas_next, w, h, i as f32 + u, j as f32 + v).0[0];
                let [lo, hi] = self.range[c];
                let sharp = (ahead[0] + 0.5 * (self.gas[c][0] - round_trip)).clamp(lo, hi);
                self.gas_back[c] = [sharp * thin, ahead[1] * cool];
            }
        }
        std::mem::swap(&mut self.gas, &mut self.gas_back);
    }

    /// Copies the smoke into `field` as (amount, warmth, wind x, wind y).
    pub fn paint(&self, field: &mut Field) {
        let half = self.cell * 0.5;
        field.reset([self.x0, self.nature.floor], [self.nx as f32 * self.cell, self.ny as f32 * self.cell], half);
        let w = self.nx * 2;
        for j in 0..field.h.min(self.ny * 2) {
            for i in 0..field.w.min(w) {
                let g = self.gas[j * w + i];
                let c = (j / 2) * self.nx + i / 2;
                field.texels[j * field.w + i] = [g[0], g[1], self.u[c], self.v[c]];
            }
        }
    }

    #[cfg(test)]
    pub fn amount(&self) -> f32 {
        self.gas.iter().map(|g| g[0]).sum()
    }

    #[cfg(test)]
    pub fn mean_height(&self) -> f32 {
        let (w, half) = (self.nx * 2, self.cell * 0.5);
        let weighted: f32 = self.gas.iter().enumerate().map(|(c, g)| g[0] * (c / w) as f32 * half).sum();
        weighted / self.amount().max(1e-6) + self.nature.floor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAGE: Stage = Stage { w: 360.0, up: 54.0, down: 24.0 };
    const NATURE: Nature = Nature { buoyancy: 220.0, fade: 3.0, cool: 1.5, swirl: 5.0, floor: -6.0, coarse: 1.0 };

    #[test]
    fn warm_smoke_rises_and_fades() {
        let mut s = Smoke::new(STAGE, NATURE);
        for _ in 0..20 {
            s.emit(180.0, 2.0, 7.0, 6.0, 1.0, 1.0 / 60.0);
            s.step(1.0 / 60.0, 0.0, 10.0, None);
        }
        let (start, amount) = (s.mean_height(), s.amount());
        (0..45).for_each(|_| s.step(1.0 / 60.0, 0.0, 10.0, None));
        assert!(s.mean_height() > start + 4.0, "{} -> {}", start, s.mean_height());
        (0..400).for_each(|_| s.step(1.0 / 60.0, 0.0, 10.0, None));
        assert!(s.amount() < amount * 0.35);
        assert!(s.gas.iter().chain(&s.gas_back).flatten().chain(&s.u).chain(&s.v).all(|v| v.is_finite()));
    }

    #[test]
    fn wind_neither_gathers_nor_thins_out() {
        let mut s = Smoke::new(STAGE, NATURE);
        s.windy.push((1, s.nx - 1));
        s.blow(100.0, 20.0, 24.0, 200.0, 90.0);
        (0..3).for_each(|_| s.make_incompressible());
        let nx = s.nx;
        let worst = (1..s.ny - 2)
            .flat_map(|j| (2..nx - 2).map(move |i| j * nx + i))
            .map(|c| (s.u[c + 1] - s.u[c] + s.v[c + nx] - s.v[c]).abs())
            .fold(0.0, f32::max);
        assert!(worst < 4.0, "{worst}");
    }
}
