//! The sea: real wave trains seen in perspective, ridge behind ridge, plus free waves that anything
//! falling into the water sets off. In calm weather its front is cut open like an aquarium.


use super::look::Look;
use crate::progress_bar::scene::rng::{ease, lerp, mix_rgb, noise1, smoothstep, Rng};
use crate::tale::canvas::{bayer, fade_out, mix_ink, tone, Canvas, Grain, Ink};

/// Ridges between the horizon and the ship, the last one carries the ship; then the ones in front.
pub const RIDGES: usize = 10;
const FRONT: usize = 3;
/// Width of a cell of the free waves in pixels.
const CELL: f32 = 2.0;
const EDGE: f32 = 40.0;

/// Wavelength at the ship, height with full swell, height with full chop, slant of the crests.
const TRAINS: [(f32, f32, f32, f32); 6] =
    [(470.0, 58.0, 0.0, 0.42), (241.0, 17.0, 0.0, -0.35), (113.0, 5.5, 1.7, 0.9), (59.0, 1.8, 2.3, -0.7), (31.0, 0.5, 1.6, 1.3), (17.0, 0.0, 0.9, -1.1)];
const GRAVITY: f32 = 74.0;

/// What a scene wants the sea to be like; the sea gets there on its own.
#[derive(Debug, Clone, Copy)]
pub struct Weather {
    /// Long waves and short waves, 0..1.
    pub swell: f32,
    pub chop: f32,
    /// 1: closer waves roll in front of the ship. 0: the front is open and shows the world below.
    pub front: f32,
    /// Glassy water that mirrors everything.
    pub mirror: f32,
    /// Tiny animals that glow when the water moves.
    pub glow: f32,
    /// Horizon and waterline of the ship as parts of the height.
    pub horizon: f32,
    pub line: f32,
}

impl Default for Weather {
    fn default() -> Self {
        Self { swell: 0.10, chop: 0.35, front: 0.0, mirror: 0.6, glow: 0.0, horizon: 0.47, line: 0.63 }
    }
}

/// A single giant wave: steep in front (left), long behind.
#[derive(Debug, Clone, Copy, Default)]
pub struct Hump {
    pub x: f32,
    pub high: f32,
    pub front: f32,
    pub back: f32,
}

impl Hump {
    /// Height above the other waves at a column.
    pub fn at(&self, x: f32) -> f32 {
        let d = x - self.x;
        let k = if d < 0.0 {
            // Hollow face, but round at the very top.
            let steep = (1.0 + d / self.front).max(0.0).powf(1.75);
            steep + (1.0 - steep) * 0.5 * (1.0 - smoothstep(0.0, 0.30, -d / self.front))
        } else {
            1.0 - smoothstep(0.0, 1.0, d / self.back)
        };
        self.high * k
    }
}

struct Ridge {
    /// Size of things at this distance, 1 = at the ship.
    scale: f32,
    top: Vec<f32>,
}

pub struct Sea {
    pub now: Weather,
    clock: [f32; 6],
    lift: [f32; 6],
    ridges: Vec<Ridge>,
    free: Vec<f32>,
    speed: Vec<f32>,
    pub hump: Hump,
    /// Height of the water at the ship's distance for every column.
    pub surface: Vec<f32>,
    /// How far the ship has come, in pixels at its distance.
    pub travel: f32,
    pub horizon: f32,
    pub line: f32,
    pub time: f32,
    /// Extra glow where the water was stirred, per cell of the free waves.
    stirred: Vec<f32>,
    crest: Vec<f32>,
    w: f32,
    h: f32,
}

impl Sea {
    pub fn new(rng: &mut Rng, w: f32, h: f32) -> Self {
        // One wave with a pointed crest and a flat trough, mean 0.
        let raw: Vec<f32> = (0..1024).map(|i| (1.35 * ((i as f32 / 1024.0 * std::f32::consts::TAU).cos() - 1.0)).exp()).collect();
        let mean = raw.iter().sum::<f32>() / 1024.0;
        Self {
            now: Weather::default(),
            clock: std::array::from_fn(|_| rng.unit()),
            lift: [0.0; 6],
            ridges: (1..=RIDGES)
                .map(|k| (k as f32 / RIDGES as f32).powf(1.45))
                .chain([1.55, 2.2, 3.1])
                .map(|scale| Ridge { scale, top: Vec::new() })
                .collect(),
            free: Vec::new(),
            speed: Vec::new(),
            hump: Hump::default(),
            surface: Vec::new(),
            travel: rng.range(0.0, 5000.0),
            horizon: h * 0.47,
            line: h * 0.63,
            time: rng.range(0.0, 500.0),
            stirred: Vec::new(),
            crest: raw.iter().map(|v| (v - mean) * 1.25).collect(),
            w,
            h,
        }
    }

    /// Jumps to the weather a story begins with.
    pub fn settle(&mut self, want: &Weather) {
        self.now = *want;
        self.horizon = self.h * want.horizon;
        self.line = self.h * want.line;
    }

    /// `bands` make the small waves dance, `heave` moves the camera with the ship.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, dt: f32, w: f32, h: f32, want: &Weather, speed: f32, bands: &[f32; 32], heave: f32) {
        let n = &mut self.now;
        ease(&mut n.swell, want.swell, 2.4, dt);
        ease(&mut n.chop, want.chop, 1.0, dt);
        ease(&mut n.front, want.front, 1.6, dt);
        ease(&mut n.mirror, want.mirror, 2.0, dt);
        ease(&mut n.glow, want.glow, 2.0, dt);
        ease(&mut n.horizon, want.horizon, 2.6, dt);
        ease(&mut n.line, want.line, 2.6, dt);
        (self.w, self.h) = (w, h);
        self.time += dt;
        self.travel += speed * dt;
        self.horizon = h * n.horizon + heave * 0.35;
        self.line = h * n.line + heave;
        let level = |a: usize, b: usize| bands[a..b].iter().sum::<f32>() / (b - a) as f32;
        let voices = [level(0, 4), level(2, 7), level(6, 13), level(12, 20), level(18, 26), level(24, 32)];
        for (i, (len, swell, chop, _)) in TRAINS.iter().enumerate() {
            let k = std::f32::consts::TAU / len;
            self.clock[i] = (self.clock[i] + (GRAVITY * k).sqrt() / std::f32::consts::TAU * dt).fract();
            let voice = if i < 2 { 0.86 + 0.3 * voices[i] } else { 0.55 + 1.3 * voices[i] };
            ease(&mut self.lift[i], (swell * n.swell + chop * n.chop) * voice, if i < 2 { 0.9 } else { 0.16 }, dt);
        }

        let cells = ((w + 2.0 * EDGE) / CELL) as usize;
        if self.free.len() != cells {
            self.free = vec![0.0; cells];
            self.speed = vec![0.0; cells];
            self.stirred = vec![0.0; cells];
        }
        let steps = (dt / 0.0125).ceil().max(1.0);
        let sdt = dt / steps;
        let pull = (84.0 / CELL).powi(2) * sdt;
        for _ in 0..steps as usize {
            for i in 1..cells - 1 {
                self.speed[i] += (self.free[i - 1] + self.free[i + 1] - 2.0 * self.free[i]) * pull - self.free[i] * 1.6 * sdt;
            }
            let keep = (-1.1 * sdt).exp();
            for (h, v) in self.free.iter_mut().zip(&mut self.speed) {
                *v *= keep;
                *h = (*h + *v * sdt).clamp(-34.0, 34.0);
            }
            for i in 0..8 {
                // Waves run out at the edges instead of bouncing back.
                let k = 0.80 + 0.025 * i as f32;
                self.speed[i] *= k;
                self.free[i] *= k;
                let j = cells - 1 - i;
                self.speed[j] *= k;
                self.free[j] *= k;
            }
        }
        let cool = (-dt / 0.9).exp();
        for (s, v) in self.stirred.iter_mut().zip(&self.speed) {
            *s = (*s * cool).max((v.abs() * 0.022).min(1.0));
        }
        self.lay_out();
    }

    fn lay_out(&mut self) {
        let (w, n) = (self.w as usize, self.now);
        let depth = self.line - self.horizon;
        for (k, r) in self.ridges.iter_mut().enumerate() {
            let s = r.scale;
            let closer = k >= RIDGES;
            let z = 130.0 * (1.0 / s - 1.0);
            // The waves right in front of us must not hide the whole ship.
            let size = if closer { 0.80 + 0.12 * s } else { s };
            let slide = if closer { (1.0 - n.front) * (self.h - self.line + 60.0) + n.swell * 9.0 * (s - 1.0) } else { 0.0 };
            let base = self.horizon + depth * if closer { 1.0 + (s - 1.0) * 0.82 } else { s } + slide;
            r.top.clear();
            r.top.resize(w, base);
            for (i, (len, _, _, slant)) in TRAINS.iter().enumerate() {
                let a = self.lift[i] * size;
                if a < 0.08 || len * s < 7.0 {
                    continue;
                }
                let per_px = 1.0 / (len * s);
                let start = (self.travel - self.w * 0.5 / s + slant * z) / len + self.clock[i] + i as f32 * 0.37;
                // Big waves come in sets.
                let groups = |x: f32| 0.82 + 0.34 * noise1((start + x * per_px) * 0.31 + i as f32 * 5.0);
                let (g0, g1) = (groups(0.0), groups(self.w));
                for (x, top) in r.top.iter_mut().enumerate() {
                    let phase = (start + x as f32 * per_px).rem_euclid(1.0);
                    let group = if len * s > 90.0 { groups(x as f32) } else { lerp(g0, g1, x as f32 / self.w) };
                    *top -= a * group * self.crest[((phase * 1024.0) as usize) & 1023];
                }
            }
        }
        let own = &mut self.ridges[RIDGES - 1].top;
        for (x, top) in own.iter_mut().enumerate() {
            let at = (x as f32 + EDGE) / CELL;
            let i = at as usize;
            *top -= lerp(self.free[i], self.free[i + 1], at - i as f32);
            if self.hump.high > 0.5 {
                *top -= self.hump.at(x as f32);
            }
        }
        self.surface.clear();
        self.surface.extend_from_slice(own);
    }

    pub fn y(&self, x: f32) -> f32 {
        if self.surface.is_empty() {
            return self.line;
        }
        let x = x.clamp(0.0, self.surface.len() as f32 - 1.001);
        let i = x as usize;
        lerp(self.surface[i], self.surface[(i + 1).min(self.surface.len() - 1)], x - i as f32)
    }

    /// Height of the water `scale` away.
    pub fn y_at(&self, x: f32, scale: f32) -> f32 {
        let k = self.ridges[..RIDGES].iter().position(|r| r.scale >= scale - 0.001).unwrap_or(RIDGES - 1);
        let top = &self.ridges[k].top;
        if top.is_empty() {
            return self.line;
        }
        top[(x.max(0.0) as usize).min(top.len() - 1)]
    }

    /// Height of one of the waves in front of the ship.
    pub fn front_y(&self, x: f32, lane: usize) -> f32 {
        let top = &self.ridges[RIDGES + lane.min(FRONT - 1)].top;
        if top.is_empty() {
            return self.h;
        }
        top[(x.max(0.0) as usize).min(top.len() - 1)]
    }

    /// Pushes the water up (positive) or down around a column, in pixels a second.
    pub fn push(&mut self, x: f32, half: f32, v: f32) {
        let mid = (x + EDGE) / CELL;
        let r = (half / CELL).max(1.0);
        for i in ((mid - r).floor().max(0.0) as usize)..=((mid + r).ceil().max(0.0) as usize) {
            if let Some(s) = self.speed.get_mut(i) {
                let t = 1.0 - ((i as f32 - mid) / r).powi(2);
                *s = (*s + v * t.max(0.0)).clamp(-420.0, 420.0);
            }
        }
    }

    /// Something falls into the water: a dent with a rim around it.
    pub fn dent(&mut self, x: f32, half: f32, force: f32) {
        self.push(x, half, -force);
        self.push(x - half * 1.4, half * 0.7, force * 0.75);
        self.push(x + half * 1.4, half * 0.7, force * 0.75);
    }

    /// Screen column of something that lies still in the world while we sail past.
    pub fn column(&self, world: f32, scale: f32) -> f32 {
        self.w * 0.5 + (world - self.travel) * scale
    }

    pub fn world(&self, column: f32, scale: f32) -> f32 {
        self.travel + (column - self.w * 0.5) / scale
    }

    /// Row of the still water `scale` away.
    pub fn row(&self, scale: f32) -> f32 {
        self.horizon + (self.line - self.horizon) * scale
    }

    pub fn scale_of(&self, ridge: usize) -> f32 {
        self.ridges[ridge].scale
    }

    fn ramp(&self, look: &Look, scale: f32) -> [Ink; 7] {
        let far = ((1.0 - scale).max(0.0)).powf(1.6) * 0.86;
        let near = ((scale - 1.0) * 0.20).clamp(0.0, 0.5);
        std::array::from_fn(|i| {
            let c = look.sea[i.min(5)];
            let c = mix_rgb(c, look.haze, far * if i >= 4 { 0.5 } else { 1.0 });
            tone(mix_rgb(c, look.sea[0], near * if i >= 4 { 0.35 } else { 1.0 }))
        })
    }

    /// Paints the water that is visible on one ridge, down to the next one.
    pub fn draw_ridge(&self, c: &mut Canvas, look: &Look, k: usize) {
        let r = &self.ridges[k];
        let s = r.scale;
        if k >= RIDGES && self.now.front < 0.02 {
            return;
        }
        let ramp = self.ramp(look, s);
        let own = k == RIDGES - 1;
        let next = if own { (self.now.front > 0.02).then(|| &self.ridges[RIDGES]) } else { self.ridges.get(k + 1) };
        let n = self.now;
        let rough = (n.swell * 1.25).min(1.0);
        let tall = 6.0 + 40.0 * n.swell;
        let mirror = if k < RIDGES { n.mirror * (1.0 - rough) } else { 0.0 };
        let depth = (self.line - self.horizon).max(1.0);
        let light_x = look.orb_at[0] * self.w;
        let glitter = if look.orb_r > 1.0 && look.orb_at[1] > -0.1 { 1.0 - rough * 0.8 } else { 0.0 };
        let (glint, sun) = (tone(mix_rgb(look.orb, look.sea[5], 0.3)), tone(mix_rgb(look.sea[4], look.orb, 0.45)));
        let t = self.time;
        let slip = (t * 5.0) as i32;
        let g = Grain::get();
        let (crest_k, tall_k) = (1.0 / (5.0 + 5.0 * rough), 1.0 / (tall * 1.5));
        let (up, down) = (1.5 * (0.25 + 0.75 * rough), 1.35 * (0.25 + 0.75 * rough));
        // Close waves show finer detail, not bigger dots.
        let fine = s.max(1.0);
        for x in 0..self.w as usize {
            let top = r.top[x];
            let y0 = top.ceil().max(0.0) as i32;
            let low = next.map_or(self.h, |nx| nx.top[x]);
            let y1 = (low.ceil() as i32).min(c.h);
            if y0 >= y1 {
                continue;
            }
            let before = r.top[x.saturating_sub(3)];
            let after = r.top[(x + 3).min(r.top.len() - 1)];
            // Positive on the side that falls towards the right, where the light comes from.
            let slope = ((after - before) / 6.0).clamp(-1.0, 1.0);
            let place = self.travel + (x as f32 - self.w * 0.5) / s;
            let world = place as i32;
            let along = (place * 0.42 * fine) as i32;
            let steep = slope.abs();
            let curve = (r.top[x.saturating_sub(5)] + r.top[(x + 5).min(r.top.len() - 1)] - 2.0 * top) / (1.0 + 2.0 * s);
            let peak = smoothstep(0.35, 1.5, curve);
            let lean = 2.05 + 0.95 * slope * (0.4 + rough);
            let off = (x as f32 - light_x) * (x as f32 - light_x);
            let foamy = rough > 0.08;
            let steep = 0.052 * rough * (0.35 + 1.6 * steep.min(0.6));
            let cap = peak * (1.2 + 5.0 * rough) * s.min(1.3) * (0.35 + 1.3 * g.at(world, k as i32 * 40 + slip / 2));
            let glow_here = if n.glow > 0.02 && own { self.stirred[((x as f32 + EDGE) / CELL) as usize] } else { 0.0 };
            for y in y0..y1 {
                let d = (y as f32 - top) / s.max(0.12);
                let far = ((y as f32 - self.horizon) / depth).clamp(0.0, 1.0);
                let shade = bayer(x as i32, y);
                // Dashes of light and dark that lie flat on the water.
                let row = (d * fine * 0.37) as i32 + k as i32 * 29;
                let dash = g.at(along + row * 37 + slip * (1 + (row & 1)), row * 23);
                let low = (d * tall_k).min(1.0);
                let mut v = lean + up * fade_out(d * crest_k) - down * low * low * (3.0 - 2.0 * low);
                if dash > 0.63 {
                    v += 0.85 * (1.0 - 0.4 * rough);
                } else if dash < 0.36 {
                    v -= 0.70;
                }
                let mut ink = ramp[(v + (shade - 0.5) * 0.55).clamp(0.0, 3.99) as usize];
                if mirror > 0.03 {
                    let wob = g.at(world / 3 + slip, y * 9 + slip) - 0.5;
                    let push = (wob * (2.0 + 9.0 * far)) as i32;
                    let sy = (2.0 * self.horizon - y as f32 + (dash - 0.5) * 6.0 * far) as i32;
                    let seen = c.get((x as i32 + push).clamp(0, c.w - 1), sy.clamp(0, c.h - 1));
                    let k = mirror * (0.80 - 0.42 * far) * if dash < 0.36 { 0.55 } else { 1.0 };
                    ink = mix_ink(ink, seen, k);
                }
                if glitter > 0.05 && k < RIDGES {
                    let spread = 5.0 + 34.0 * far;
                    let off = off / (spread * spread);
                    if off < 4.0 {
                        let odds = fade_out(off * 1.1) * glitter;
                        let spark = g.at(world * 2 / 3 + slip * 3 + row * 11, row * 41 + slip * 2);
                        if spark > 1.0 - 0.52 * odds {
                            ink = if spark > 1.0 - 0.34 * odds { glint } else { sun };
                        }
                    }
                }
                if foamy {
                    // Veins of foam that run down the face of the big waves.
                    let run = (place * 0.55 + d * 0.9 * slope.signum()) * fine;
                    let vein = (g.at((run + t * 7.0) as i32, (d * 1.5 * fine - t * 9.0) as i32 + k as i32 * 50) - 0.5).abs();
                    let reach = steep * (1.0 - 0.75 * low);
                    if vein < reach {
                        ink = ramp[if vein < reach * 0.4 { 4 } else { 3 }];
                    }
                }
                // Breaking crests.
                if d * s < cap {
                    ink = ramp[if d * s < cap * 0.6 { 5 } else { 4 }];
                } else if y == y0 && (rough > 0.1 || dash > 0.55) && k > 2 {
                    ink = ramp[if slope > 0.12 || dash > 0.6 { 4 } else { 3 }];
                }
                if glow_here > 0.04 {
                    let a = glow_here * n.glow * fade_out(d / 9.0);
                    if a > shade * 0.8 {
                        ink = mix_ink(ink, [96, 255, 236, 255], a.min(0.9));
                    }
                }
                c.px[(y * c.w + x as i32) as usize] = ink;
            }
        }
    }

    /// The world below the ship, seen through the open front of the sea.
    pub fn draw_window(&self, c: &mut Canvas, look: &Look) {
        let n = self.now;
        let open = 1.0 - n.front;
        if open < 0.02 {
            return;
        }
        let ramp: [Ink; 6] = std::array::from_fn(|i| tone(look.sea[i]));
        let deep = tone(mix_rgb(look.sea[0], [0.01, 0.02, 0.05], 0.45));
        let room = (self.h - self.line).max(20.0);
        let t = self.time;
        let shafts: Vec<f32> = (0..(self.w + room) as usize)
            .map(|x| {
                let xf = x as f32 + self.travel * 0.35;
                let a = noise1(xf * 0.043 + t * 0.11) * 0.6 + noise1(xf * 0.12 - t * 0.17) * 0.4;
                (a * 1.7).clamp(0.0, 1.0)
            })
            .collect();
        let g = Grain::get();
        // How dark it gets on the way down, worked out once per row.
        let gloom: Vec<f32> = (0..=c.h + 40).map(|d| 2.75 - 2.9 * (d as f32 / room).powf(0.72)).collect();
        for x in 0..self.w as usize {
            let top = self.surface[x];
            let y0 = top.ceil().max(0.0) as i32;
            let glow_here = self.stirred[((x as f32 + EDGE) / CELL) as usize] * n.glow;
            for y in y0..c.h {
                let d = y as f32 - top;
                let down = d / room;
                let shaft = shafts[((x as f32 + d * 0.55) as usize).min(shafts.len() - 1)] * (1.0 - down).max(0.0);
                let shade = bayer(x as i32, y);
                let ripple = if d < 9.0 { 0.5 * (g.at((x as f32 * 1.4 + self.travel * 1.4) as i32 + (t * 14.0) as i32, (d * 4.0) as i32) - 0.4) } else { 0.0 };
                let v = gloom[(d as usize).min(gloom.len() - 1)] + 0.95 * shaft + ripple + (shade - 0.5) * 0.62;
                let mut ink = if v < 0.0 { deep } else { ramp[(v as usize).min(3)] };
                if d < 1.0 {
                    ink = ramp[4];
                } else if d < 2.0 {
                    ink = ramp[3];
                }
                if glow_here > 0.04 {
                    let a = glow_here * fade_out(d / 11.0);
                    if a > shade * 0.7 {
                        ink = mix_ink(ink, [96, 255, 236, 255], a.min(0.85));
                    }
                }
                let i = (y * c.w + x as i32) as usize;
                c.px[i] = if open > 0.98 { ink } else { mix_ink(c.px[i], ink, open) };
            }
        }
    }

    /// Fog that lies on the water, thicker towards the horizon.
    pub fn draw_mist(&self, c: &mut Canvas, look: &Look, near: bool) {
        if look.mist < 0.03 {
            return;
        }
        let ink = tone(mix_rgb(look.haze, look.sky[3], 0.35));
        let mid = if near { self.line + 4.0 } else { self.horizon + 3.0 };
        let half = if near { 30.0 } else { 26.0 } * (0.5 + 0.8 * look.mist);
        let drift = self.time * if near { 7.0 } else { 3.0 } + self.travel * if near { 0.8 } else { 0.25 };
        let grains = Grain::get();
        for y in ((mid - half) as i32).max(0)..((mid + half * 0.8) as i32).min(c.h) {
            let off = (y as f32 - mid) / half;
            let body = (1.0 - off * off).max(0.0) * look.mist * if near { 0.62 } else { 0.95 };
            for x in 0..c.w {
                let g = grains.at((x as f32 * 0.55 + drift) as i32, (y as f32 * 1.9) as i32 + i32::from(near) * 90);
                let a = ((body * (g * 1.9 - 0.25)) * 5.0 + bayer(x, y) - 0.3).floor() / 5.0;
                if a > 0.0 {
                    c.mix(x, y, ink, a.min(0.86));
                }
            }
        }
    }

    pub fn front_ridges() -> std::ops::Range<usize> {
        RIDGES..RIDGES + FRONT
    }

    /// Slope of the water around a column, positive = falls to the right.
    pub fn slope(&self, x: f32, half: f32) -> f32 {
        (self.y(x + half) - self.y(x - half)) / (2.0 * half)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(want: Weather, secs: f32) -> Sea {
        let mut sea = Sea::new(&mut Rng::new(0.4, 2), 400.0, 250.0);
        for _ in 0..(secs * 60.0) as usize {
            sea.step(1.0 / 60.0, 400.0, 250.0, &want, 30.0, &[0.4; 32], 0.0);
        }
        sea
    }

    #[test]
    fn storms_are_high_and_calm_water_is_flat() {
        let range = |s: &Sea| {
            let (lo, hi) = s.surface.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
            hi - lo
        };
        let calm = run(Weather { swell: 0.02, chop: 0.1, ..Default::default() }, 12.0);
        let wild = run(Weather { swell: 1.0, chop: 1.0, front: 1.0, ..Default::default() }, 12.0);
        assert!(range(&calm) < 5.0, "{}", range(&calm));
        assert!(range(&wild) > 35.0, "{}", range(&wild));
        assert!(wild.surface.iter().all(|y| *y > 40.0 && *y < 245.0));
    }

    #[test]
    fn a_splash_runs_away_and_dies_down_at_any_frame_rate() {
        for hz in [20.0f32, 60.0, 144.0] {
            let mut sea = run(Weather { swell: 0.0, chop: 0.0, ..Default::default() }, 8.0);
            sea.dent(200.0, 10.0, 300.0);
            let mut far = 0.0f32;
            for _ in 0..(8.0 * hz) as usize {
                sea.step(1.0 / hz, 400.0, 250.0, &Weather { swell: 0.0, chop: 0.0, ..Default::default() }, 0.0, &[0.0; 32], 0.0);
                far = far.max((sea.y(300.0) - sea.line).abs());
            }
            assert!(far > 0.6, "{far} at {hz}");
            assert!(sea.surface.iter().all(|y| (y - sea.line).abs() < 1.2), "still moving at {hz}");
        }
    }
}
