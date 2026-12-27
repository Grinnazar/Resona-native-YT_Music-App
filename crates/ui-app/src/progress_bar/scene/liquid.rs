//! A real liquid in a long open trough, seen from the side.
//!
//! FLIP: particles carry the liquid, a coarse grid makes it incompressible. The playhead is a gate:
//! liquid is held back on its left and free to run away on its right. Everything is in points.

use super::rng::{ease, Rng};
use super::{Field, Moment, Pointer, Stage};

const AIR: u8 = 0;
const LIQUID: u8 = 1;
const WALL: u8 = 2;
/// Empty cells around the trough, so transfers never have to check for the border.
const BORDER: usize = 2;

/// How a liquid behaves.
#[derive(Debug, Clone, Copy)]
pub struct Nature {
    /// Rest level of the surface above the rail.
    pub level: f32,
    /// Bottom of the trough below the rail.
    pub floor: f32,
    pub gravity: f32,
    /// 1.0 keeps every swirl (water), lower values lose energy like syrup.
    pub liveliness: f32,
    /// Smoothing of velocity between neighbours per step, `[0, 1]`. Scaled by [`Bead::stiff`].
    pub thickness: f32,
    /// Seconds a drop survives after it got past the gate.
    pub outside_life: f32,
    /// [`Bead::charge`] of liquid that has just flowed in.
    pub fresh: f32,
}

/// One particle.
#[derive(Debug, Clone, Copy, Default)]
pub struct Bead {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// Free for the style: temperature of lava, foam of water.
    pub charge: f32,
    /// Random but constant value that travels with the liquid and gives it a texture.
    pub grain: f32,
    /// 1.0 inside the trough, counts down to 0 outside.
    pub life: f32,
    /// 0..1 resistance to flowing (cold lava).
    pub stiff: f32,
    /// Where it was before the last step.
    old: [f32; 2],
}

/// A thin jet that shoots out of the surface for a moment.
#[derive(Debug, Clone, Copy)]
pub struct Jet {
    pub x: f32,
    /// Direction, measured from straight up.
    pub angle: f32,
    pub speed: f32,
    /// Seconds it lasts, and seconds since it began.
    pub time: f32,
    pub age: f32,
    /// Width in beads.
    pub girth: f32,
}

pub struct Liquid {
    pub nature: Nature,
    pub beads: Vec<Bead>,
    /// Rest distance between particles.
    pub spacing: f32,
    /// Position of the gate.
    pub gate: f32,
    gate_v: f32,
    w: f32,
    top: f32,
    h: f32,
    nx: usize,
    ny: usize,
    u: Vec<f32>,
    v: Vec<f32>,
    u_old: Vec<f32>,
    v_old: Vec<f32>,
    u_weight: Vec<f32>,
    v_weight: Vec<f32>,
    pressure_density: Vec<f32>,
    kind: Vec<u8>,
    /// Cells with liquid in them that rests on something, from bottom to top.
    wet: Vec<u32>,
    /// Row per column up to which the liquid is connected to the floor. Drops above it just fly.
    crest: Vec<u32>,
    rest_density: f32,
    cell_start: Vec<u32>,
    cell_items: Vec<u32>,
    column_fill: Vec<f32>,
    /// Time the beads still have to catch up with, and length of their last step.
    owed: f32,
    stride: f32,
    rng: Rng,
}

impl Liquid {
    /// Creates a trough that is already filled up to `gate`.
    pub fn new(stage: Stage, nature: Nature, gate: f32, seed: f32) -> Self {
        let depth = nature.level + nature.floor;
        // Long bars get slightly bigger beads, which keeps the work per frame bounded.
        let h = (3.7 + (stage.w - 360.0).max(0.0) * 0.0013).clamp(3.7, 5.4);
        let spacing = h * 0.58;
        let top = stage.up + 14.0;
        let nx = (stage.w / h).ceil() as usize + 2 * BORDER + 6;
        let ny = ((nature.floor + top) / h).ceil() as usize + 2 * BORDER;
        let cells = nx * ny;
        let mut me = Self {
            nature,
            beads: Vec::new(),
            spacing,
            gate,
            gate_v: 0.0,
            w: stage.w,
            top,
            h,
            nx,
            ny,
            u: vec![0.0; cells],
            v: vec![0.0; cells],
            u_old: vec![0.0; cells],
            v_old: vec![0.0; cells],
            u_weight: vec![0.0; cells],
            v_weight: vec![0.0; cells],
            pressure_density: vec![0.0; cells],
            kind: vec![AIR; cells],
            wet: Vec::new(),
            crest: vec![0; nx],
            // Particles per cell when packed at `spacing` in a hexagonal pattern.
            rest_density: (h * h) / (spacing * spacing * 0.866),
            cell_start: vec![0; cells + 1],
            cell_items: Vec::new(),
            column_fill: vec![0.0; nx],
            owed: 0.0,
            stride: 1.0,
            rng: Rng::new(seed, 11),
        };
        let row_h = spacing * 0.866;
        for row in 0..(depth / row_h) as usize {
            let shift = if row % 2 == 0 { 0.25 } else { 0.75 };
            for col in 0..(gate / spacing) as usize {
                let x = (col as f32 + shift) * spacing;
                let y = -nature.floor + (row as f32 + 0.5) * row_h;
                me.emit(x, y, 0.0, 0.0);
            }
        }
        me
    }

    pub fn emit(&mut self, x: f32, y: f32, vx: f32, vy: f32) -> &mut Bead {
        let jitter = self.spacing * 0.08;
        let (x, y) = (x + self.rng.signed() * jitter, y + self.rng.signed() * jitter);
        let bead = Bead {
            x,
            y,
            old: [x, y],
            vx,
            vy,
            grain: self.rng.unit(),
            charge: self.nature.fresh,
            life: 1.0,
            ..Default::default()
        };
        self.beads.push(bead);
        self.beads.last_mut().expect("just pushed")
    }

    /// Liquid volume that belongs into the trough, in particles.
    fn wanted(&self) -> f32 {
        (self.nature.level + self.nature.floor) * self.gate / (self.spacing * self.spacing * 0.866)
    }

    /// Pushes everything within `radius` of `(x, y)`.
    pub fn kick(&mut self, x: f32, y: f32, radius: f32, vx: f32, vy: f32) {
        let r2 = 1.0 / (radius * radius);
        for d in &mut self.beads {
            let q = ((d.x - x).powi(2) + (d.y - y).powi(2)) * r2;
            if q < 1.0 && d.life >= 1.0 {
                let k = (1.0 - q) * (1.0 - q);
                d.vx += vx * k;
                d.vy += vy * k;
            }
        }
    }

    /// Shoots out what the jets need in the next `dt`. `line` is the height of the surface at a point
    /// of the bar; everything in a jet gets at least `charge`.
    pub fn spout(&mut self, jets: &mut Vec<Jet>, dt: f32, line: impl Fn(f32) -> f32, charge: f32) {
        for jet in jets.iter_mut() {
            // The pressure falls, so a jet is stretched on its way and tears into drops.
            let speed = jet.speed * (1.0 - 0.62 * jet.age / jet.time);
            let (dx, dy) = (jet.angle.sin(), jet.angle.cos());
            let y = line(jet.x);
            let mut due = speed * dt / self.spacing * jet.girth + self.rng.unit();
            while due >= 1.0 {
                due -= 1.0;
                let ahead = self.rng.unit() * speed * dt;
                let blur = self.spacing * 0.5;
                let (x, y) = (jet.x + dx * ahead + self.rng.signed() * blur, y + dy * ahead + self.rng.signed() * blur);
                let (vx, vy) = (dx * speed + self.rng.normal() * 5.0, dy * speed + self.rng.normal() * 5.0);
                if let Some(b) = self.bead_below(jet.x) {
                    (b.x, b.y, b.vx, b.vy, b.old) = (x, y, vx, vy, [x, y]);
                    b.charge = b.charge.max(charge);
                    b.stiff = 0.0;
                }
            }
            jet.age += dt;
        }
        jets.retain(|j| j.age < j.time);
    }

    /// Some bead from the bottom of the trough near `x`.
    fn bead_below(&mut self, x: f32) -> Option<&mut Bead> {
        const REACH: f32 = 8.0;
        for _ in 0..6 {
            let (px, py) = (x + self.rng.signed() * REACH, -self.nature.floor * self.rng.range(0.2, 1.0));
            let c = self.cell_of(px, py);
            let (from, to) = (self.cell_start[c] as usize, self.cell_start[c + 1] as usize);
            if from == to {
                continue;
            }
            // The index is from the last step, the bead may be another one by now.
            let pick = self.cell_items[from + self.rng.below(to - from)] as usize;
            if self.beads.get(pick).is_some_and(|b| b.life >= 1.0 && b.y < 0.0 && (b.x - x).abs() < REACH + self.h) {
                return self.beads.get_mut(pick);
            }
        }
        None
    }

    /// Keeps a round hole open in the liquid, e.g. a gas bubble that moves with `(vx, vy)`.
    pub fn hollow(&mut self, x: f32, y: f32, radius: f32, vx: f32, vy: f32) {
        for d in &mut self.beads {
            let (dx, dy) = (d.x - x, d.y - y);
            let r2 = dx * dx + dy * dy;
            if r2 < radius * radius && d.life >= 1.0 {
                let r = r2.sqrt().max(0.01);
                let (nx, ny) = (dx / r, dy / r);
                d.x += nx * (radius - r) * 0.5;
                d.y += ny * (radius - r) * 0.5;
                let inward = (d.vx - vx) * nx + (d.vy - vy) * ny;
                if inward < 0.0 {
                    d.vx -= nx * inward;
                    d.vy -= ny * inward;
                }
            }
        }
    }

    /// Advances the liquid. `lift` is an extra vertical acceleration per point of the bar.
    ///
    /// Long bars hold thousands of beads. Those are only worked out every other frame, and
    /// [`Self::splat`] shows them on their way from the last place to the current one.
    pub fn step(&mut self, m: &Moment, lift: impl Fn(f32) -> f32) {
        self.move_gate(m);
        self.owed += m.dt;
        let period = if self.is_long() { 1.0 / 36.0 } else { 1.0 / 72.0 };
        if self.owed + m.dt * 0.5 < period {
            return;
        }
        let owed = std::mem::take(&mut self.owed);
        self.stride = owed;
        for b in &mut self.beads {
            b.old = [b.x, b.y];
        }
        let steps = if owed > 0.036 { 2 } else { 1 };
        for _ in 0..steps {
            self.substep(owed / steps as f32, m.pointer, &lift);
        }
        self.keep_volume(owed);
    }

    fn is_long(&self) -> bool {
        self.w > 700.0
    }

    fn move_gate(&mut self, m: &Moment) {
        let target = m.head.clamp(0.0, self.w);
        let jump = target - self.gate;
        // A gentle push moves the liquid along; anything faster lets it slip past the gate.
        self.gate_v = (jump / m.dt.max(1e-3)).clamp(-260.0, 260.0);
        self.gate = target;
        if jump < 0.0 {
            // It pushes like a piston, but once too much has piled up the rest slips through.
            let crowded = self.beads.iter().filter(|d| d.life >= 1.0).count() as f32 > self.wanted() * 1.14;
            for d in &mut self.beads {
                let over = d.x - target;
                if over > 0.0 && d.life >= 1.0 {
                    if over < 7.0 && jump > -12.0 && !crowded {
                        d.x = target - 0.2 - 0.3 * over;
                        d.vx = d.vx.min(self.gate_v);
                    } else {
                        d.life = 0.999;
                        d.vx += 40.0;
                    }
                }
            }
        } else if jump > 0.0 {
            // Whatever still lies right of the old gate is welcome back.
            for d in &mut self.beads {
                if d.x < target {
                    d.life = 1.0;
                }
            }
        }
    }

    fn substep(&mut self, dt: f32, pointer: Option<Pointer>, lift: &impl Fn(f32) -> f32) {
        let floor = -self.nature.floor;
        let radius = self.spacing * 0.5;
        let outside = dt / self.nature.outside_life;
        for d in &mut self.beads {
            d.vy += (-self.nature.gravity + lift(d.x)) * dt;
            if let Some(p) = pointer {
                // A finger in the liquid: drags along what it touches.
                let (dx, dy) = (d.x - p.x, d.y - p.y);
                let q = (dx * dx + dy * dy) / (15.0 * 15.0);
                if q < 1.0 {
                    let k = (1.0 - q) * dt;
                    d.vx += (p.vx * 9.0 - d.vx * 4.0 + dx.signum() * 260.0) * k;
                    d.vy += (p.vy * 9.0 - d.vy * 4.0) * k;
                }
            }
            let speed2 = d.vx * d.vx + d.vy * d.vy;
            if speed2 > 420.0 * 420.0 {
                let k = 420.0 / speed2.sqrt();
                d.vx *= k;
                d.vy *= k;
            }
            d.x += d.vx * dt;
            d.y += d.vy * dt;
            if d.life < 1.0 {
                d.life -= outside;
            }
        }
        let (gone_left, gone_right) = (-30.0, self.w + 26.0);
        self.beads.retain(|d| d.life > 0.0 && d.x > gone_left && d.x < gone_right && d.y > floor - 40.0);

        self.sort_into_cells();
        for _ in 0..2 {
            self.separate();
        }
        self.collide(floor, radius);
        self.load_grid();
        self.solve(dt);
        self.read_grid();
    }

    #[inline]
    fn cell_of(&self, x: f32, y: f32) -> usize {
        let at = |v: f32, n: usize| ((v / self.h).floor() as isize + BORDER as isize).clamp(0, n as isize - 1) as usize;
        let (i, j) = (at(x, self.nx), at(y + self.nature.floor, self.ny));
        j * self.nx + i
    }

    /// Counting sort of the particles into grid cells.
    fn sort_into_cells(&mut self) {
        self.cell_start.fill(0);
        for i in 0..self.beads.len() {
            let c = self.cell_of(self.beads[i].x, self.beads[i].y);
            self.cell_start[c] += 1;
        }
        let mut sum = 0;
        for c in &mut self.cell_start {
            sum += *c;
            *c = sum;
        }
        self.cell_items.resize(self.beads.len(), 0);
        for i in 0..self.beads.len() {
            let c = self.cell_of(self.beads[i].x, self.beads[i].y);
            self.cell_start[c] -= 1;
            self.cell_items[self.cell_start[c] as usize] = i as u32;
        }
    }

    /// Particles are hard: pushes overlapping pairs apart.
    fn separate(&mut self) {
        let min = self.spacing * 0.96;
        let min2 = min * min;
        for j in 1..self.ny - 1 {
            for i in 1..self.nx - 1 {
                let c = j * self.nx + i;
                let (from, to) = (self.cell_start[c] as usize, self.cell_start[c + 1] as usize);
                if from == to {
                    continue;
                }
                // Own cell and half of the neighbours, so every pair is seen once.
                for (k, n) in [c, c + 1, c + self.nx - 1, c + self.nx, c + self.nx + 1].into_iter().enumerate() {
                    let (n_from, n_to) = (self.cell_start[n] as usize, self.cell_start[n + 1] as usize);
                    for a in from..to {
                        let pa = self.cell_items[a] as usize;
                        for b in (if k == 0 { a + 1 } else { n_from })..n_to {
                            let pb = self.cell_items[b] as usize;
                            let (dx, dy) = (self.beads[pb].x - self.beads[pa].x, self.beads[pb].y - self.beads[pa].y);
                            let d2 = dx * dx + dy * dy;
                            if d2 >= min2 || d2 < 1e-8 {
                                continue;
                            }
                            let d = d2.sqrt();
                            let push = 0.5 * (min - d) / d;
                            self.beads[pa].x -= dx * push;
                            self.beads[pa].y -= dy * push;
                            self.beads[pb].x += dx * push;
                            self.beads[pb].y += dy * push;
                        }
                    }
                }
            }
        }
    }

    fn collide(&mut self, floor: f32, radius: f32) {
        let (gate, gate_v, top) = (self.gate, self.gate_v, self.top);
        for d in &mut self.beads {
            if d.y < floor + radius {
                d.y = floor + radius;
                d.vy = d.vy.max(0.0);
                if d.life < 1.0 {
                    d.vx *= 0.94;
                }
            }
            if d.y > top {
                d.y = top;
                d.vy = d.vy.min(0.0);
            }
            if d.life >= 1.0 {
                if d.x < radius {
                    d.x = radius;
                    d.vx = d.vx.max(0.0);
                }
                if d.x > gate - radius {
                    // The gate is as high as the playhead; higher splashes clear it.
                    if d.y > 13.0 {
                        d.life = 0.999;
                    } else {
                        d.x = gate - radius;
                        d.vx = d.vx.min(gate_v);
                    }
                }
            } else if d.x < gate + radius && d.x > gate - 4.0 {
                if d.y > 13.0 {
                    if d.x < gate {
                        d.life = 1.0;
                    }
                } else {
                    d.x = gate + radius;
                    d.vx = d.vx.max(0.0);
                }
            }
        }
    }

    /// Bilinear weights of a point on a grid whose nodes are shifted by `(ox, oy)` cells.
    #[inline]
    fn weights(&self, x: f32, y: f32, ox: f32, oy: f32) -> (usize, [f32; 4]) {
        let fx = (x / self.h + BORDER as f32 - ox).clamp(0.0, self.nx as f32 - 1.001);
        let fy = ((y + self.nature.floor) / self.h + BORDER as f32 - oy).clamp(0.0, self.ny as f32 - 1.001);
        let (i, j) = (fx as usize, fy as usize);
        let (tx, ty) = (fx - i as f32, fy - j as f32);
        (j * self.nx + i, [(1.0 - tx) * (1.0 - ty), tx * (1.0 - ty), (1.0 - tx) * ty, tx * ty])
    }

    fn load_grid(&mut self) {
        let nx = self.nx;
        for a in [&mut self.u, &mut self.v, &mut self.u_weight, &mut self.v_weight, &mut self.pressure_density] {
            a.fill(0.0);
        }
        // Walls: bottom, left end, and the gate from the floor to its upper edge.
        let gate_cell = (self.gate / self.h).round() as usize + BORDER;
        let gate_top = ((13.0 + self.nature.floor) / self.h) as usize + BORDER;
        for j in 0..self.ny {
            for i in 0..nx {
                let gate = i == gate_cell && j <= gate_top;
                self.kind[j * nx + i] = if j < BORDER || i < BORDER || gate { WALL } else { AIR };
            }
        }
        self.wet.clear();
        for k in 0..self.beads.len() {
            let d = self.beads[k];
            let c = self.cell_of(d.x, d.y);
            match self.kind[c] {
                WALL => continue,
                LIQUID => {}
                _ => {
                    self.kind[c] = LIQUID;
                    let (i, j) = (c % nx, c / nx);
                    if i + 1 < nx && j + 1 < self.ny {
                        self.wet.push(c as u32);
                    }
                }
            }
            let (c, w) = self.weights(d.x, d.y, 0.0, 0.5);
            for (n, w) in [c, c + 1, c + nx, c + nx + 1].into_iter().zip(w) {
                self.u[n] += d.vx * w;
                self.u_weight[n] += w;
            }
            let (c, w) = self.weights(d.x, d.y, 0.5, 0.0);
            for (n, w) in [c, c + 1, c + nx, c + nx + 1].into_iter().zip(w) {
                self.v[n] += d.vy * w;
                self.v_weight[n] += w;
            }
            let (c, w) = self.weights(d.x, d.y, 0.5, 0.5);
            for (n, w) in [c, c + 1, c + nx, c + nx + 1].into_iter().zip(w) {
                self.pressure_density[n] += w;
            }
        }
        for (val, w) in self.u.iter_mut().zip(&self.u_weight).chain(self.v.iter_mut().zip(&self.v_weight)) {
            if *w > 0.0 {
                *val /= *w;
            }
        }
        for i in 0..nx {
            let mut j = BORDER;
            while j < self.ny && self.kind[j * nx + i] != AIR {
                j += 1;
            }
            self.crest[i] = j as u32;
        }
        let crest = &self.crest;
        self.wet.retain(|&c| c / (nx as u32) < crest[c as usize % nx]);
        self.wet.sort_unstable();
        self.block_walls();
        self.u_old.copy_from_slice(&self.u);
        self.v_old.copy_from_slice(&self.v);
    }

    /// Nothing flows through walls; next to the gate the liquid moves with it.
    fn block_walls(&mut self) {
        let nx = self.nx;
        for j in 0..self.ny {
            for i in 1..nx {
                let c = j * nx + i;
                if self.kind[c] == WALL || self.kind[c - 1] == WALL {
                    self.u[c] = if i > BORDER { self.gate_v } else { 0.0 };
                }
                if j > 0 && (self.kind[c] == WALL || self.kind[c - nx] == WALL) {
                    self.v[c] = 0.0;
                }
            }
        }
    }

    fn solve(&mut self, dt: f32) {
        let nx = self.nx;
        let thickness = self.nature.thickness;
        if thickness > 0.0 {
            // Viscosity: neighbours drag each other along. The air around them does not.
            let drag = |v: &mut [f32], weight: &[f32], c: usize| {
                let (mut sum, mut n) = (0.0, 0.0);
                for k in [c - 1, c + 1, c - nx, c + nx] {
                    if weight[k] > 0.0 {
                        sum += v[k];
                        n += 1.0;
                    }
                }
                if n > 0.0 {
                    v[c] += (sum / n - v[c]) * thickness;
                }
            };
            for _ in 0..2 {
                for &c in &self.wet {
                    drag(&mut self.u, &self.u_weight, c as usize);
                    drag(&mut self.v, &self.v_weight, c as usize);
                }
            }
            self.block_walls();
        }
        let relief = 0.06 * self.h / dt.max(1e-3);
        // What stays the same during the iterations: open sides and the push of crowded cells.
        let sides: Vec<([f32; 4], f32, f32)> = self.wet.iter().map(|&c| {
            let c = c as usize;
            let open = |n: usize| if self.kind[n] == WALL { 0.0 } else { 1.0 };
            let q = [open(c - 1), open(c + 1), open(c - nx), open(c + nx)];
            let sum: f32 = q.iter().sum();
            // Crowded cells push outwards, so volume does not get lost over time.
            let crowd = (self.pressure_density[c] - self.rest_density).max(0.0);
            (q, if sum > 0.0 { 1.88 / sum } else { 0.0 }, relief * crowd)
        }).collect();
        for _ in 0..34 {
            for (&c, ([l, r, b, t], share, push)) in self.wet.iter().zip(&sides) {
                let c = c as usize;
                let div = self.u[c + 1] - self.u[c] + self.v[c + nx] - self.v[c] - push;
                let p = -div * share;
                self.u[c] -= l * p;
                self.u[c + 1] += r * p;
                self.v[c] -= b * p;
                self.v[c + nx] += t * p;
            }
        }
    }

    fn read_grid(&mut self) {
        let nx = self.nx;
        let mix = |new: &[f32], old: &[f32], weight: &[f32], c: usize, w: [f32; 4]| {
            let (mut value, mut change, mut total) = (0.0, 0.0, 0.0);
            for (n, w) in [c, c + 1, c + nx, c + nx + 1].into_iter().zip(w) {
                if weight[n] > 0.0 {
                    value += new[n] * w;
                    change += (new[n] - old[n]) * w;
                    total += w;
                }
            }
            if total > 1e-6 { Some((value / total, change / total)) } else { None }
        };
        for k in 0..self.beads.len() {
            let d = self.beads[k];
            let c = self.cell_of(d.x, d.y);
            if self.kind[c] == WALL || (c / nx) as u32 >= self.crest[c % nx] {
                continue;
            }
            let lively = self.nature.liveliness * (1.0 - d.stiff);
            let (c, w) = self.weights(d.x, d.y, 0.0, 0.5);
            if let Some((value, change)) = mix(&self.u, &self.u_old, &self.u_weight, c, w) {
                self.beads[k].vx = value + (d.vx + change - value) * lively;
            }
            let (c, w) = self.weights(d.x, d.y, 0.5, 0.0);
            if let Some((value, change)) = mix(&self.v, &self.v_old, &self.v_weight, c, w) {
                self.beads[k].vy = value + (d.vy + change - value) * lively;
            }
        }
    }

    /// Refills where the trough runs low (new ground behind the playhead) and drains any excess.
    fn keep_volume(&mut self, dt: f32) {
        self.column_fill.fill(0.0);
        let mut inside = 0usize;
        for d in &self.beads {
            if d.life >= 1.0 {
                inside += 1;
                let c = ((d.x / self.h) as usize).min(self.nx - 1);
                self.column_fill[c] += 1.0;
            }
        }
        let wanted = self.wanted();
        let missing = wanted - inside as f32;
        if missing >= 1.0 {
            // Fills even a long empty stretch within about half a second.
            let budget = ((missing * dt * 5.0).ceil() as usize).clamp(1, 60);
            let columns = ((self.gate / self.h) as usize).max(1);
            let smooth: Vec<f32> = (0..columns)
                .map(|c| {
                    let (a, b) = (c.saturating_sub(3), (c + 4).min(columns));
                    self.column_fill[a..b].iter().sum::<f32>() / (b - a) as f32
                })
                .collect();
            let full = wanted / columns as f32;
            // After a jump forward there is a long dry stretch: a wave runs into it from the left.
            let dry = |c: &usize| smooth[*c] < 0.5 * full;
            let front = (0..columns).find(|c| dry(c) && (*c..(c + 7).min(columns)).all(|n| dry(&n)));
            let depth = self.nature.level + self.nature.floor;
            let rush = if self.nature.thickness > 0.0 { 0.6 } else { 1.0 };
            for _ in 0..budget {
                if let Some(front) = front {
                    let c = front as f32 + self.rng.normal().abs() * 9.0;
                    let x = (c * self.h).clamp(1.0, (self.gate - 1.0).max(1.0));
                    let y = -self.nature.floor + self.rng.unit() * depth * 1.1;
                    let (vx, vy) = (self.rng.range(110.0, 300.0) * rush, self.rng.range(-20.0, 70.0) * rush);
                    self.emit(x, y, vx, vy);
                    continue;
                }
                let c = (0..6).map(|_| self.rng.below(columns)).min_by(|a, b| smooth[*a].total_cmp(&smooth[*b])).unwrap_or(0);
                let need = (1.0 - smooth[c] / full).clamp(0.0, 1.0);
                let x = ((c as f32 + self.rng.unit()) * self.h).clamp(1.0, (self.gate - 1.0).max(1.0));
                let y = -self.nature.floor + self.rng.unit() * self.h;
                let up = need * need * self.rng.range(60.0, 210.0);
                let vx = self.rng.signed() * 20.0 * need;
                self.emit(x, y, vx, up);
            }
        } else if missing < -wanted * 0.02 {
            for _ in 0..((-missing * dt * 2.0).ceil() as usize).min(24) {
                let pick = self.rng.below(self.beads.len());
                if self.beads[pick].life >= 1.0 && self.beads[pick].y < 0.0 {
                    self.beads.swap_remove(pick);
                }
            }
        }
    }

    /// Paints the liquid into `field` as (amount, charge, grain, speed), all but the first weighted averages.
    pub fn splat(&self, field: &mut Field, stage: Stage) {
        let cell = (1.9 + (self.w - 360.0).max(0.0) * 0.0006).min(2.7);
        let (x0, y0) = (-12.0, -self.nature.floor - 5.0);
        field.reset([x0, y0], [self.w + 40.0, stage.up + 8.0 - y0], cell);
        let reach = self.spacing * 1.75;
        let (w, h) = (field.w as isize, field.h as isize);
        let inv = 1.0 / (reach * reach);
        // Scaled so that a full trough reads as about 1.0.
        let unit = 3.0 * self.spacing * self.spacing * 0.866 / (std::f32::consts::PI * reach * reach);
        let phase = if self.is_long() { (self.owed / self.stride).min(1.0) } else { 1.0 };
        for d in &self.beads {
            let size = if d.life < 1.0 { d.life.min(0.6) / 0.6 } else { 1.0 };
            let at = |old: f32, new: f32| old + (new - old) * phase;
            let (cx, cy) = ((at(d.old[0], d.x) - x0) / cell - 0.5, (at(d.old[1], d.y) - y0) / cell - 0.5);
            let r = reach / cell;
            let speed = (d.vx * d.vx + d.vy * d.vy).sqrt() * 0.005;
            for j in ((cy - r).ceil() as isize).max(0)..=((cy + r) as isize).min(h - 1) {
                let dy = (j as f32 - cy) * cell;
                for i in ((cx - r).ceil() as isize).max(0)..=((cx + r) as isize).min(w - 1) {
                    let dx = (i as f32 - cx) * cell;
                    let q = 1.0 - (dx * dx + dy * dy) * inv;
                    if q > 0.0 {
                        let k = q * q * unit * size;
                        let t = &mut field.texels[(j * w + i) as usize];
                        t[0] += k;
                        t[1] += k * d.charge;
                        t[2] += k * d.grain;
                        t[3] += k * speed;
                    }
                }
            }
        }
        for t in &mut field.texels {
            if t[0] > 1e-4 {
                let inv = 1.0 / t[0];
                t[1] *= inv;
                t[2] *= inv;
                t[3] *= inv;
            }
        }
    }

    /// Height of the surface over `n` evenly spaced points of the bar; the floor where it is dry.
    pub fn surface(&self, field: &Field, out: &mut [f32]) {
        let n = out.len();
        for (k, y) in out.iter_mut().enumerate() {
            let x = (k as f32 + 0.5) / n as f32 * self.w;
            let i = (((x - field.origin[0]) / field.cell - 0.5).round() as usize).min(field.w - 1);
            *y = -self.nature.floor;
            // Climb from the floor until the liquid ends; beads in the air do not count.
            let start = ((self.nature.floor * 0.4) / field.cell) as usize + 2;
            for j in start..field.h - 1 {
                let (a, b) = (field.texels[j * field.w + i][0], field.texels[(j + 1) * field.w + i][0]);
                if a < 0.5 {
                    break;
                }
                if b < 0.5 {
                    let t = (a - 0.5) / (a - b).max(1e-4);
                    *y = field.origin[1] + (j as f32 + 0.5 + t) * field.cell;
                    break;
                }
            }
        }
    }
}

/// Smoothed copy of a surface line, for things that swim on it.
pub fn follow_line(line: &mut [f32], target: &[f32], dt: f32) {
    for (y, t) in line.iter_mut().zip(target) {
        ease(y, *t, 0.03, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress_bar::audio::BarAudio;

    const DT: f32 = 1.0 / 60.0;
    const STAGE: Stage = Stage { w: 340.0, up: 54.0, down: 26.0 };
    const WATER: Nature = Nature { level: 4.0, floor: 11.0, gravity: 430.0, liveliness: 0.96, thickness: 0.0, outside_life: 1.5, fresh: 0.0 };

    fn run(l: &mut Liquid, head: f32, frames: usize, kick: f32) {
        let audio = BarAudio::default();
        for i in 0..frames {
            if kick > 0.0 && i % 20 == 0 {
                l.kick(head * 0.5, 0.0, 30.0, 20.0, kick);
            }
            l.step(&Moment { dt: DT, time: 0.0, stage: STAGE, head, audio: &audio, pointer: None, click: None }, |_| 0.0);
        }
    }

    fn inside(l: &Liquid) -> f32 {
        l.beads.iter().filter(|b| b.life >= 1.0).count() as f32
    }

    #[test]
    fn the_trough_stays_full_and_calm_water_is_level() {
        let mut l = Liquid::new(STAGE, WATER, 200.0, 0.3);
        let full = l.wanted();
        run(&mut l, 200.0, 120, 150.0);
        // It sloshes from end to end like in a basin until friction has calmed it down.
        run(&mut l, 200.0, 1100, 0.0);
        assert!((inside(&l) / full - 1.0).abs() < 0.12, "{} of {full}", inside(&l));
        assert!(l.beads.iter().all(|b| b.x.is_finite() && b.y.is_finite() && b.y >= -WATER.floor));
        let mut field = Field::default();
        l.splat(&mut field, STAGE);
        let mut line = [0.0; 100];
        l.surface(&field, &mut line);
        for (i, y) in line[4..52].iter().enumerate() {
            assert!((y - WATER.level).abs() < 3.5, "surface at {i}: {y}");
        }
        assert!(line[70..].iter().all(|y| *y < -WATER.floor + 3.0), "dry ahead of the gate");
    }

    #[test]
    fn seeking_back_lets_the_water_run_away_and_forward_fills_up_again() {
        let mut l = Liquid::new(STAGE, WATER, 260.0, 0.7);
        let full = inside(&l);
        run(&mut l, 90.0, 6, 0.0);
        assert!(l.beads.iter().filter(|b| b.life < 1.0).count() as f32 > full * 0.4, "it is not just gone");
        run(&mut l, 90.0, 200, 0.0);
        assert!(l.beads.iter().all(|b| b.life >= 1.0 && b.x <= 90.0));
        run(&mut l, 260.0, 240, 0.0);
        assert!(inside(&l) > full * 0.88, "{} of {full}", inside(&l));
    }
}
