//! Land and ice. Shapes are grown once from a seed and then only lit and moved.

use egui::{vec2, Vec2};

use super::look::Look;
use crate::progress_bar::scene::rng::{hash, mix_rgb, noise1, smoothstep, Rng};
use crate::tale::canvas::{bayer, dim, grain, ink, mix_ink, shine, Canvas, Ink, Light};

const SAND: [Ink; 3] = [ink(255, 236, 184), ink(238, 204, 142), ink(194, 150, 108)];
const GREEN: [Ink; 4] = [ink(178, 214, 92), ink(96, 168, 78), ink(46, 116, 76), ink(24, 72, 68)];
const ROCK: [Ink; 4] = [ink(204, 188, 170), ink(152, 134, 130), ink(100, 86, 98), ink(60, 52, 72)];
const ICE: [Ink; 4] = [ink(255, 255, 255), ink(206, 236, 246), ink(136, 194, 224), ink(78, 138, 186)];

/// How the air between us and a thing `scale` away changes it.
pub fn light(look: &Look, scale: f32) -> Light {
    let fade = (1.0 - scale).max(0.0).powf(1.5) * 0.80;
    Light {
        tint: look.tint,
        haze: mix_rgb(look.haze, look.sky[3], 0.35),
        fade: (fade + look.mist * 0.45 * (1.0 - scale * 0.7).max(0.0)).min(0.92),
        rim: look.rim.map(|v| v * (0.3 + 0.7 * scale)),
        rim_from: (if look.orb_at[0] < 0.5 { -1 } else { 1 }, -1),
        ..Default::default()
    }
}

/// Broken rock: every spot belongs to a facet with its own light, edges between them are dark.
fn facet(x: f32, y: f32, size: f32, seed: f32) -> f32 {
    let (u, v) = (x / size + 0.35 * noise1(y * 0.09 + seed), y / (size * 1.35) + 0.35 * noise1(x * 0.08 + seed + 9.0));
    let (iu, iv) = (u.floor() as i32, v.floor() as i32);
    let (mut best, mut next, mut id) = (9.0f32, 9.0f32, 0);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let n = (iu + dx) * 73 + (iv + dy) * 1931 + seed as i32 * 7;
            let (px, py) = ((iu + dx) as f32 + hash(n), (iv + dy) as f32 + hash(n + 5));
            let d = (px - u).powi(2) + (py - v).powi(2);
            if d < best {
                (next, best, id) = (best, d, n);
            } else if d < next {
                next = d;
            }
        }
    }
    let edge = next.sqrt() - best.sqrt();
    (hash(id + 11) - 0.5) * 2.4 + if edge < 0.09 { 1.2 } else { 0.0 }
}

/// Bushes and treetops: round lumps, lit from the upper right.
pub fn leaves(c: &mut Canvas, balls: &[[f32; 3]], ramp: [Ink; 4], seed: i32) {
    let (mut x0, mut y0, mut x1, mut y1) = (c.w, c.h, 0, 0);
    for b in balls {
        x0 = x0.min((b[0] - b[2]) as i32);
        y0 = y0.min((b[1] - b[2]) as i32);
        x1 = x1.max((b[0] + b[2]) as i32 + 1);
        y1 = y1.max((b[1] + b[2]) as i32 + 1);
    }
    for y in y0.max(0)..y1.min(c.h) {
        for x in x0.max(0)..x1.min(c.w) {
            let mut best = (0.0f32, 0.0f32);
            for (i, b) in balls.iter().enumerate() {
                let (dx, dy) = (x as f32 + 0.5 - b[0], y as f32 + 0.5 - b[1]);
                let rough = 1.0 - 0.22 * hash((dy.atan2(dx) * 4.0) as i32 + i as i32 * 17 + seed);
                let r = b[2] * rough;
                let z2 = r * r - dx * dx - dy * dy;
                if z2 > 0.0 {
                    let z = z2.sqrt() + i as f32 * 0.35;
                    if z > best.0 {
                        best = (z, (0.45 * dx - 0.78 * dy + 0.42 * z2.sqrt()) / r);
                    }
                }
            }
            if best.0 > 0.0 {
                let leaf = grain(x * 7 + seed, y * 7) - 0.5;
                let k = (2.55 - 2.3 * best.1 + leaf * 2.2 + (bayer(x, y) - 0.5) * 0.5).clamp(0.0, 3.0) as usize;
                c.put(x, y, ramp[k]);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Beach, jungle and maybe a hut.
    Palms,
    /// Steep rock, sometimes with a hole to look through.
    Stack,
    Arch,
    Berg,
    Floe,
    Volcano,
    /// Far coast without details.
    Coast,
}

pub struct Land {
    /// Place in the world and distance (1 = where the ship is).
    pub world: f32,
    pub scale: f32,
    pub picture: Canvas,
    /// Row of the waterline in the picture.
    pub base: i32,
    pub palms: Vec<Palm>,
    /// Where smoke comes out.
    smoke: Option<Vec2>,
    pub seed: f32,
    pub bob: bool,
    /// Comes out of the haze and goes back into it, 0..1.
    pub seen: f32,
    pub leaving: bool,
}

#[derive(Debug, Clone)]
pub struct Palm {
    pub at: Vec2,
    pub tall: f32,
    pub lean: f32,
    seed: f32,
}

impl Land {
    pub fn new(shape: Shape, world: f32, scale: f32, size: f32, rng: &mut Rng) -> Self {
        let (picture, base, palms) = match shape {
            Shape::Palms => island(rng, size),
            Shape::Stack => stack(rng, size, false),
            Shape::Arch => stack(rng, size, true),
            Shape::Berg => berg(rng, size),
            Shape::Floe => floe(rng, size),
            Shape::Volcano => volcano(rng, size),
            Shape::Coast => coast(rng, size),
        };
        let smoke = (shape == Shape::Volcano).then(|| vec2(picture.w as f32 * 0.5, 4.0));
        Self { world, scale, picture, base, palms, smoke, seed: rng.unit(), bob: matches!(shape, Shape::Berg | Shape::Floe), seen: 1.0, leaving: false }
    }

    pub fn half(&self) -> f32 {
        self.picture.w as f32 * 0.5
    }

    /// Draws it with its middle at column `x`, standing in water of height `y`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, look: &Look, x: f32, y: f32, wind: f32, time: f32, pulse: f32) {
        let (px, py) = ((x - self.half()).round() as i32, y.round() as i32 - self.base);
        if px > c.w + 40 || px + self.picture.w < -40 {
            return;
        }
        let mut l = light(look, self.scale);
        l.alpha = (self.seen * 1.02).min(1.0);
        c.paste_with(&self.picture, px, py, &l, |_, cy, i| (cy <= py + self.base).then_some(i));
        if let Some(s) = self.smoke {
            let top = vec2(px as f32 + s.x, py as f32 + s.y);
            c.glow(top, 5.0 + 6.0 * pulse, shine(255, 120, 50), (0.35 + 0.5 * pulse) * l.alpha);
            let hue = mix_ink(ink(92, 78, 92), crate::tale::canvas::tone(look.haze), 0.25 + 0.6 * l.fade);
            for i in 0..11 {
                let k = (time * 0.055 + i as f32 / 11.0).fract();
                let r = 1.6 + 7.0 * k;
                let mid = top + vec2((3.0 + wind * 0.35) * k * (0.6 + k) + 2.5 * noise1(time * 0.4 + i as f32 * 3.0) * k, -k * (14.0 + 0.36 * self.picture.w as f32));
                let much = smoothstep(0.0, 0.08, k) * (1.0 - k) * 0.95 * l.alpha;
                for dy in -(r as i32)..=r as i32 {
                    for dx in -(r as i32)..=r as i32 {
                        let (x, y) = (mid.x as i32 + dx, mid.y as i32 + dy);
                        let round = 1.0 - ((dx * dx + dy * dy) as f32 / (r * r)).powi(2);
                        if bayer(x, y) < much * round {
                            c.put(x, y, if dx + dy < 0 { mix_ink(hue, ink(255, 236, 224), 0.22) } else { hue });
                        }
                    }
                }
            }
        }
        // A line of foam where it meets the water.
        let foam = mix_ink(crate::tale::canvas::tone(look.sea[5]), crate::tale::canvas::tone(look.haze), l.fade);
        for fx in 0..self.picture.w {
            if self.picture.get(fx, self.base - 1)[3] != 0 && noise1(fx as f32 * 0.35 + time * 1.3 + self.seed * 60.0) > -0.25 {
                c.mix(px + fx, py + self.base, foam, l.alpha);
            }
        }
        for p in &self.palms {
            let t = p.tall + 24.0;
            scrap.resize(((t * 2.0) as i32).max(8), (t + 22.0) as i32);
            scrap.clear();
            let foot = vec2(scrap.w as f32 * 0.5, scrap.h as f32 - 2.0);
            p.draw(scrap, foot, wind, time, pulse);
            c.paste(scrap, px + (p.at.x - foot.x) as i32, py + (p.at.y - foot.y) as i32, &l);
        }
    }
}

impl Palm {
    pub fn new(at: Vec2, tall: f32, lean: f32, rng: &mut Rng) -> Self {
        Self { at, tall, lean, seed: rng.unit() }
    }

    pub fn draw(&self, c: &mut Canvas, foot: Vec2, wind: f32, time: f32, pulse: f32) {
        let t = self.tall;
        let sway = (noise1(time * 0.8 + self.seed * 40.0) * 0.05 + 0.03 * pulse) * t * (0.5 + wind * 0.012) + wind * 0.02 * t * 0.3;
        let lean = self.lean * t;
        let at = |k: f32| foot + vec2(lean * k * k + sway * k * k, -t * k);
        let steps = (t / 1.0) as i32;
        for i in 0..steps {
            let k = i as f32 / steps as f32;
            let r = (1.9 - 0.8 * k) * (t / 34.0).clamp(0.55, 1.2);
            let ring = i % 4 == 0;
            let p = at(k);
            for dx in -(r.ceil() as i32)..=r.ceil() as i32 {
                if (dx as f32).abs() <= r {
                    let ink = if ring { ink(92, 62, 56) } else if dx > 0 { ink(196, 146, 98) } else { ink(146, 100, 74) };
                    c.put((p.x + dx as f32) as i32, p.y as i32, ink);
                }
            }
        }
        let top = at(1.0);
        let len = t * 0.52 + 5.0;
        for i in 0..9 {
            let a = -0.35 + i as f32 / 8.0 * 3.84 + 0.25 * (hash(i * 7 + (self.seed * 900.0) as i32) - 0.5);
            let dir = vec2(-a.cos(), -a.sin().max(-0.12));
            let back = i % 2 == 1;
            let flutter = 1.4 * noise1(time * 2.6 + i as f32 * 2.1 + self.seed * 30.0) * (1.0 + wind * 0.02);
            let mut last = top;
            let n = 9;
            for j in 1..=n {
                let k = j as f32 / n as f32;
                let q = top + dir * (len * k) + vec2(wind * 0.045 * k * k * len * 0.25 + flutter * k, len * 0.62 * k * k * (0.75 + 0.5 * dir.x.abs()));
                let ramp = if back { [GREEN[2], GREEN[3]] } else { [GREEN[1], GREEN[2]] };
                let hang = (len * 0.26 * (1.0 - (2.0 * k - 0.9).powi(2))).max(0.0);
                c.walk(last, q, |c, x, y| {
                    for h in 0..=hang as i32 {
                        let gap = (x + y + h) % 3 == 0 && h > 1 + hang as i32 / 3;
                        if !gap {
                            c.put(x, y + h, if h == 0 && !back { GREEN[0] } else if h < 2 { ramp[0] } else { ramp[1] });
                        }
                    }
                });
                last = q;
            }
        }
        for (dx, dy) in [(-2, 1), (1, 2), (-1, 3)] {
            let q = top + vec2(dx as f32, dy as f32);
            c.rect(q.x as i32, q.y as i32, 2, 2, ink(112, 70, 52));
            c.put(q.x as i32 + 1, q.y as i32, ink(172, 114, 76));
        }
    }
}

fn island(rng: &mut Rng, size: f32) -> (Canvas, i32, Vec<Palm>) {
    let (w, h) = (size, size * 0.40);
    let base = h as i32;
    let mut c = Canvas::new(w as i32 + 4, base + 3);
    let seed = (rng.unit() * 900.0) as i32;
    let hill = |t: f32| (t * std::f32::consts::PI).sin().max(0.0);
    let side = rng.range(0.3, 0.7);
    // Rocky core behind the jungle.
    for x in 0..c.w {
        let t = x as f32 / w;
        let peak = (1.0 - ((t - side) / 0.26).powi(2)).max(0.0) * h * 0.80 * (0.8 + 0.3 * noise1(t * 14.0 + seed as f32));
        for y in 0..peak as i32 {
            let v = 1.6 + facet(x as f32, y as f32, 8.0, seed as f32) - (t - side) * 5.0;
            c.put(x, base - 3 - y, ROCK[v.clamp(0.0, 3.0) as usize]);
        }
    }
    let mut balls = Vec::new();
    let n = (w / 7.0) as i32;
    for i in 0..n * 2 {
        let t = 0.10 + 0.80 * (i as f32 + rng.unit()) / (n * 2) as f32;
        let up = hill((t - 0.08) / 0.84) * h * rng.range(0.10, 0.52);
        balls.push([t * w, h - 4.0 - up, h * rng.range(0.10, 0.19)]);
    }
    balls.sort_by(|a, b| a[1].total_cmp(&b[1]));
    leaves(&mut c, &balls, GREEN, seed);
    // Beach.
    for x in 0..c.w {
        let t = x as f32 / w;
        let up = hill(t).powf(0.35) * h * 0.13 + 1.2 * noise1(t * 18.0 + seed as f32);
        for y in 0..=(up.max(0.0) as i32) {
            let k = if y < 2 { 2 } else if y as f32 > up - 1.5 { 0 } else { 1 };
            c.put(x, base - y, SAND[k]);
        }
    }
    if size > 70.0 && rng.chance(0.8) {
        let x = w * if side < 0.5 { rng.range(0.62, 0.78) } else { rng.range(0.22, 0.38) };
        hut(&mut c, x as i32, base - (h * 0.12) as i32, (h * 0.34) as i32);
    }
    let count = 2 + (size / 45.0) as usize;
    let palms = (0..count)
        .map(|i| {
            let t = 0.10 + 0.80 * (i as f32 + rng.range(0.2, 0.8)) / count as f32;
            let lean = if t < 0.5 { -1.0 } else { 1.0 } * rng.range(0.08, 0.42);
            Palm::new(vec2(t * w, h - h * 0.08), h * rng.range(0.55, 0.92), lean, rng)
        })
        .collect();
    (c, base, palms)
}

/// Straw hut with a lit window.
pub fn hut(c: &mut Canvas, x: i32, y: i32, s: i32) {
    let half = s / 2;
    for dy in 0..s * 6 / 10 {
        for dx in -half..=half {
            let post = dx.abs() == half || dx % 3 == 0;
            c.put(x + dx, y - dy, if post { ink(126, 84, 60) } else { ink(176, 126, 84) });
        }
    }
    c.rect(x - 1, y - s * 3 / 10, 3, s * 3 / 10 + 1, ink(60, 38, 42));
    c.rect(x + half / 2 + 1, y - s * 4 / 10, 2, 2, shine(255, 212, 112));
    for dy in 0..s * 6 / 10 {
        let r = half + 3 - dy * (half + 2) / (s * 6 / 10).max(1);
        for dx in -r..=r {
            let k = (dx * 5 + dy * 3).rem_euclid(4);
            c.put(x + dx, y - s * 5 / 10 - dy, if dx.abs() == r || k == 0 { ink(156, 110, 62) } else if dx > 0 { ink(238, 200, 118) } else { ink(204, 158, 86) });
        }
    }
}

/// Rock face with cracks and a cap of grass.
fn stack(rng: &mut Rng, size: f32, arch: bool) -> (Canvas, i32, Vec<Palm>) {
    let (w, h) = if arch { (size, size * 0.72) } else { (size * 0.62, size) };
    let base = h as i32 + 6;
    let mut c = Canvas::new(w as i32 + 6, base + 3);
    let s = rng.range(0.0, 400.0);
    let lean = rng.signed() * 0.18;
    let hole = (rng.range(0.42, 0.58), rng.range(0.20, 0.27), rng.range(0.42, 0.56));
    for y in 0..=h as i32 {
        let up = y as f32 / h;
        let half = w * 0.5 * (1.0 - 0.44 * up.powf(0.7) + 0.10 * noise1(up * 9.0 + s) + 0.06 * noise1(up * 23.0 + s));
        let half = if up > 0.93 { half * (1.0 - (up - 0.93) * 6.0) } else { half };
        let mid = w * 0.5 + 3.0 + lean * h * up * 0.5 + 0.05 * w * noise1(up * 4.0 + s + 60.0);
        for x in (mid - half) as i32..=(mid + half) as i32 {
            let u = (x as f32 - mid) / half.max(1.0);
            if arch {
                let (hx, hy) = ((x as f32 / w - hole.0) / hole.1, up / hole.2);
                let r = hx * hx + hy * hy;
                if r < 1.0 + 0.12 * noise1(up * 20.0 + x as f32 * 0.3 + s) {
                    continue;
                }
            }
            let v = 1.7 + facet(x as f32, y as f32, (size * 0.085).clamp(4.0, 9.0), s) - u * 1.0 + 0.6 * (1.0 - up) + (bayer(x, y) - 0.5) * 0.45;
            c.put(x, base - 2 - y, ROCK[v.clamp(0.0, 3.0) as usize]);
        }
    }
    // Grass on top and on ledges.
    for x in 0..c.w {
        if let Some(y) = (0..c.h).find(|y| c.get(x, *y)[3] != 0) {
            let top = base - 2 - y;
            if top as f32 > h * 0.55 {
                let deep = 2 + (3.0 * hash(x / 2 + s as i32)) as i32;
                for d in 0..deep {
                    c.put(x, y + d, GREEN[(d as usize).min(2)]);
                }
                if hash(x * 3 + s as i32) > 0.7 {
                    c.put(x, y - 1, GREEN[1]);
                }
            }
        }
    }
    // Weed line at the water.
    for y in 0..4 {
        for x in 0..c.w {
            let i = c.get(x, base - 2 - y);
            if i[3] != 0 {
                c.put(x, base - 2 - y, mix_ink(i, ink(38, 74, 66), 0.6 - 0.12 * y as f32));
            }
        }
    }
    let palms = if rng.chance(0.4) && !arch { vec![Palm::new(vec2(c.w as f32 * 0.5 + lean * h * 0.5, base as f32 - h + 3.0), h * 0.28, rng.signed() * 0.3, rng)] } else { vec![] };
    (c, base, palms)
}

/// Sharp blocks of ice with blue shadows; the lower half hangs below the surface.
/// Shards of ice behind each other, every one with a bright and a dark face.
fn berg(rng: &mut Rng, size: f32) -> (Canvas, i32, Vec<Palm>) {
    let (w, h) = (size, size * rng.range(0.62, 0.95));
    let base = h as i32 + 2;
    let mut c = Canvas::new(w as i32 + 2, base + 2);
    let seed = rng.range(0.0, 300.0);
    let n = 3 + rng.below(3);
    let main = rng.below(n);
    let mut shards: Vec<[f32; 5]> = (0..n)
        .map(|i| {
            let mid = w * (0.20 + 0.60 * (i as f32 + 0.5 * rng.unit()) / (n - 1).max(1) as f32);
            let high = if i == main { h } else { h * rng.range(0.30, 0.74) };
            // Middle, half width, height, where the tip leans, how flat it is on top.
            [mid, high * rng.range(0.34, 0.50), high, rng.signed() * 0.45, if rng.chance(0.3) { rng.range(0.2, 0.5) } else { 0.06 }]
        })
        .collect();
    shards.sort_by(|a, b| b[2].total_cmp(&a[2]));
    for (i, [mid, half, high, lean, flat]) in shards.iter().enumerate() {
        let s = seed + i as f32 * 41.0;
        for y in 0..=*high as i32 {
            let up = y as f32 / high;
            let jag = 1.0 + 0.10 * (noise1(up * 7.0 + s) + noise1((up * 5.0 + s).floor() * 3.7));
            let r = half * (1.0 - up * (1.0 - flat)) * jag;
            let m = mid + lean * half * up;
            let ridge = m + r * (0.10 + 0.32 * noise1(up * 3.0 + s + 20.0));
            for x in (m - r) as i32..=(m + r) as i32 {
                let u = (x as f32 - m) / r.max(1.0);
                let lit = x as f32 > ridge;
                let v = if lit { 0.75 } else { 1.95 } + 0.42 * facet(x as f32, y as f32, 9.0, s) + 0.7 * (1.0 - up).powi(3) + (bayer(x, y) - 0.5) * 0.45;
                let snow = up > 0.90 - 0.10 * hash(x / 2 + i as i32 * 9) || u > 0.90 || (x as f32 - ridge).abs() < 0.7;
                let deep = y < 3;
                c.put(x, base - y, ICE[if deep { 3 } else if snow { usize::from(!lit && up < 0.9) } else { v.clamp(0.0, 3.0) as usize }]);
            }
        }
    }
    (c, base, vec![])
}

/// A low rock with places to sit on: `steps` are the tops, from left to right.
pub fn ledge(steps: &[(f32, f32)], w: i32, rng: &mut Rng) -> (Canvas, i32) {
    let high = steps.iter().fold(0.0f32, |a, s| a.max(s.1)) as i32 + 6;
    let mut c = Canvas::new(w + 4, high + 4);
    let seed = rng.range(0.0, 300.0);
    for x in 2..w {
        let i = steps.iter().rposition(|s| s.0 <= x as f32).unwrap_or(0);
        let (from, up) = steps[i];
        let next = steps.get(i + 1).copied().unwrap_or((w as f32, 0.0));
        let t = ((x as f32 - from) / (next.0 - from)).clamp(0.0, 1.0);
        let top = up + (next.1 - up) * smoothstep(0.62, 1.0, t) + 1.5 * noise1(x as f32 * 0.33 + seed);
        for y in 0..top as i32 {
            let v = 1.55 + facet(x as f32, y as f32, 6.5, seed) + 0.8 * (t - 0.8).max(0.0) + if y < 4 { 1.0 } else { 0.0 } + (bayer(x, y) - 0.5) * 0.4;
            let mut i = ROCK[v.clamp(0.0, 3.0) as usize];
            let turf = 1.6 + 2.2 * hash(x / 2 + seed as i32);
            if y as f32 > top - turf {
                i = GREEN[usize::from(y as f32 <= top - 1.2) + usize::from(hash(x * 7) > 0.7)];
            }
            c.put(x, high - y, i);
        }
    }
    (c, high)
}

fn floe(rng: &mut Rng, size: f32) -> (Canvas, i32, Vec<Palm>) {
    let h = 5.0;
    let base = h as i32;
    let mut c = Canvas::new(size as i32 + 2, base + 2);
    let s = rng.range(0.0, 90.0);
    for x in 0..c.w {
        let t = x as f32 / size;
        let top = (h - 1.0) * (1.0 - (2.0 * t - 1.0).powi(8)) + 0.8 * noise1(t * 9.0 + s);
        for y in 0..=top.max(0.0) as i32 {
            c.put(x, base - y, ICE[if y as f32 > top - 1.5 { 0 } else if y < 2 { 2 } else { 1 }]);
        }
    }
    (c, base, vec![])
}

fn volcano(rng: &mut Rng, size: f32) -> (Canvas, i32, Vec<Palm>) {
    let (w, h) = (size, size * 0.52);
    let base = h as i32 + 4;
    let mut c = Canvas::new(w as i32 + 2, base + 2);
    let s = rng.range(0.0, 300.0);
    for x in 0..c.w {
        let t = (x as f32 / w - 0.5).abs() * 2.0;
        let top = (h * (1.0 - t).max(0.0).powf(1.35)).min(h * 0.86) * (1.0 + 0.05 * noise1(x as f32 * 0.2 + s));
        for y in 0..=top as i32 {
            let u = x as f32 / w - 0.5;
            let rib = noise1(u / (1.15 - y as f32 / h) * 13.0 + s);
            let v = 1.8 - 1.1 * u.signum() * (0.6 + 0.4 * rib) - 0.6 * rib + (bayer(x, y) - 0.5) * 0.5;
            let mut ink = ROCK[v.clamp(0.0, 3.0) as usize];
            if (y as f32) < h * 0.34 + 4.0 * noise1(x as f32 * 0.3 + s) {
                ink = GREEN[(v + 0.4).clamp(0.0, 3.0) as usize];
            }
            // Veins of lava near the top.
            if y as f32 > h * 0.45 && (rib - 0.1).abs() < 0.10 * (y as f32 / h) {
                ink = shine(255, 140, 56);
            }
            c.put(x, base - y, ink);
        }
        if top > h * 0.80 {
            c.put(x, base - top as i32, shine(255, 208, 110));
        }
    }
    (c, base, vec![])
}

fn coast(rng: &mut Rng, size: f32) -> (Canvas, i32, Vec<Palm>) {
    let h = size * 0.17;
    let base = h as i32 + 2;
    let mut c = Canvas::new(size as i32 + 2, base + 2);
    let s = rng.range(0.0, 300.0);
    for x in 0..c.w {
        let t = x as f32 / size;
        let env = (t * std::f32::consts::PI).sin().max(0.0).powf(0.6);
        let top = env * h * (0.55 + 0.35 * noise1(t * 7.0 + s) + 0.12 * noise1(t * 25.0 + s));
        for y in 0..=top.max(0.0) as i32 {
            let lit = noise1(x as f32 * 0.22 + y as f32 * 0.35 + s) > 0.1;
            c.put(x, base - y, if y < 1 { SAND[1] } else if lit { GREEN[1] } else { GREEN[2] });
        }
    }
    (c, base, vec![])
}

/// The lighthouse on its rock: the goal of the voyage.
pub struct Lighthouse {
    rock: Canvas,
    base: i32,
}

pub const TOWER: f32 = 96.0;

impl Lighthouse {
    pub fn new(rng: &mut Rng) -> Self {
        let (w, h) = (120.0f32, 46.0f32);
        let base = h as i32 + 4;
        let mut c = Canvas::new(w as i32 + 4, base + 3);
        let s = rng.range(0.0, 300.0);
        for x in 0..c.w {
            let t = x as f32 / w;
            let env = smoothstep(0.0, 0.30, t) * (1.0 - smoothstep(0.80, 1.05, t));
            let top = h * env * (0.84 + 0.12 * noise1(t * 8.0 + s)) + 2.0;
            for y in 0..=top as i32 {
                let v = 1.75 + facet(x as f32, y as f32, 9.0, s) - (t - 0.5) * 1.3 + 0.6 * (1.0 - y as f32 / h) + (bayer(x, y) - 0.5) * 0.45;
                let grass = y as f32 > top - 2.5 && env > 0.75;
                c.put(x, base - y, if grass { GREEN[(top as i32 - y).clamp(0, 2) as usize] } else { ROCK[v.clamp(0.0, 3.0) as usize] });
            }
        }
        // Keeper's cottage.
        let (hx, hy) = (30, base - (h * 0.80) as i32);
        c.rect(hx, hy - 11, 20, 12, ink(236, 226, 210));
        c.rect(hx, hy - 11, 4, 12, ink(186, 176, 176));
        c.rect(hx + 12, hy - 7, 4, 8, ink(98, 62, 54));
        for r in 0..8 {
            for x in r - 2..22 - r {
                c.put(hx + x, hy - 12 - r, if (x + r) % 3 == 0 { ink(166, 62, 56) } else { ink(214, 92, 72) });
            }
        }
        c.rect(hx + 3, hy - 20, 3, 5, ink(140, 120, 116));
        Self { rock: c, base }
    }

    /// `on` lights the lamp, `turn` is the angle of the beam, `windows` how many are lit (0..1).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, look: &Look, x: f32, y: f32, on: f32, windows: f32, color: Ink) -> Vec2 {
        let l = Light { fade: look.mist * 0.10, ..light(look, 1.0) };
        let (px, py) = (x as i32 - self.rock.w / 2, y as i32 - self.base + 1);
        c.paste(&self.rock, px, py, &l);
        let (tw, th) = (40, TOWER as i32 + 26);
        scrap.resize(tw, th);
        scrap.clear();
        let mid = tw as f32 * 0.5;
        let foot = th - 2;
        let tall = TOWER;
        for yy in 0..tall as i32 {
            let t = yy as f32 / tall;
            let half = 10.5 - 4.2 * t;
            for xx in (mid - half) as i32..(mid + half) as i32 {
                let u = (xx as f32 + 0.5 - mid) / half;
                // The bands wind around the tower.
                let band = ((yy as f32 + u * 4.0) / 15.0).floor() as i32 % 2 == 0;
                let v = 0.9 - u * 1.1 + (bayer(xx, yy) - 0.5) * 0.5;
                let k = v.clamp(0.0, 2.0) as usize;
                let ink = if band { [ink(240, 86, 74), ink(204, 54, 58), ink(140, 34, 50)][k] } else { [ink(255, 252, 244), ink(224, 218, 220), ink(164, 160, 180)][k] };
                scrap.put(xx, foot - yy, ink);
            }
        }
        for (i, yy) in [14, 38, 62].iter().enumerate() {
            let lit = windows > 0.2 + 0.25 * i as f32;
            scrap.rect(mid as i32 - 1, foot - yy - 5, 3, 5, if lit { shine(255, 220, 130) } else { ink(62, 52, 72) });
        }
        scrap.rect(mid as i32 - 2, foot - 7, 5, 8, ink(98, 62, 54));
        // Gallery and lamp room.
        let g = foot - tall as i32;
        scrap.rect(mid as i32 - 10, g - 1, 20, 3, ink(74, 66, 88));
        for i in 0..5 {
            scrap.rect(mid as i32 - 10 + i * 5 - i32::from(i == 4), g - 5, 1, 4, ink(74, 66, 88));
        }
        scrap.rect(mid as i32 - 10, g - 5, 20, 1, ink(110, 100, 120));
        for yy in 0..11 {
            for xx in -5..5 {
                let frame = xx == -5 || xx == 4 || xx == 0 && on < 0.5;
                let core = (xx as f32 + 0.5).abs() < 2.6 && (2..9).contains(&yy);
                let dark = ink(52, 58, 84);
                let glass = if on > 0.02 { mix_ink(dark, if core { mix_ink(color, ink(255, 255, 255), 0.7) } else { color }, on.min(1.0)) } else { dark };
                scrap.put(mid as i32 + xx, g - 3 - yy, if frame { ink(60, 54, 74) } else if on > 0.3 { [glass[0], glass[1], glass[2], 254] } else { glass });
            }
        }
        for r in 0..7 {
            for xx in r - 7..7 - r {
                scrap.put(mid as i32 + xx, g - 14 - r, if xx > 1 { ink(226, 84, 70) } else { ink(168, 48, 58) });
            }
        }
        scrap.rect(mid as i32 - 1, g - 23, 1, 3, ink(60, 54, 74));
        let (tx, ty) = (px + 78 - tw / 2, py + self.base - 36 - foot);
        c.paste(scrap, tx, ty, &l);
        for i in 0..2 {
            let q = (px + 34 + i * 6, py + self.base - 36 - 7);
            if windows > 0.1 {
                c.rect(q.0, q.1, 3, 3, shine(255, 214, 120));
            }
        }
        vec2((tx + mid as i32) as f32, (ty + g - 8) as f32)
    }
}

/// Houses of the harbour, climbing up the hill behind the quay.
pub struct Town {
    pub picture: Canvas,
    pub base: i32,
    /// Windows: place, size, order in which they light up.
    pub windows: Vec<(i32, i32, f32)>,
}

impl Town {
    pub fn new(rng: &mut Rng, w: f32) -> Self {
        let h = 86.0f32;
        let base = h as i32;
        let mut c = Canvas::new(w as i32, base + 2);
        let s = rng.range(0.0, 200.0);
        let hill = |x: f32| (12.0 + 48.0 * smoothstep(0.0, 0.8, x / w) + 6.0 * noise1(x * 0.04 + s)).max(4.0);
        for x in 0..c.w {
            let top = hill(x as f32) as i32;
            for y in 0..top {
                let lit = noise1(x as f32 * 0.2 + y as f32 * 0.3 + s) > 0.0;
                c.put(x, base - y, if lit { GREEN[1] } else { GREEN[2] });
            }
        }
        let walls = [ink(255, 224, 178), ink(246, 168, 132), ink(240, 206, 122), ink(150, 200, 206), ink(238, 238, 228), ink(226, 142, 150), ink(172, 208, 158)];
        let roofs = [ink(206, 86, 66), ink(176, 64, 62), ink(222, 118, 72), ink(92, 92, 128)];
        let mut windows = Vec::new();
        // Back row first.
        let mut spots: Vec<(f32, f32)> = Vec::new();
        for row in 0..3 {
            let mut x = 6.0 + 9.0 * row as f32;
            while x < w - 14.0 {
                spots.push((x, (hill(x) - 4.0) * (0.92 - 0.42 * row as f32)));
                x += rng.range(15.0, 25.0);
            }
        }
        for (i, (x, up)) in spots.iter().enumerate() {
            let (bw, bh) = (rng.range(11.0, 17.0) as i32, rng.range(12.0, 22.0) as i32);
            let (x, y) = (*x as i32, base - up.max(4.0) as i32);
            let wall = walls[rng.below(walls.len())];
            let roof = roofs[rng.below(roofs.len())];
            c.rect(x, y - bh, bw, bh + 4, wall);
            c.rect(x, y - bh, 3, bh + 4, dim(wall, 0.72));
            c.rect(x, y - bh, bw, 1, dim(wall, 0.85));
            let gable = rng.chance(0.6);
            let rh = if gable { bw / 2 + 1 } else { 5 };
            for r in 0..rh {
                let (a, b) = if gable { (x - 1 + r, x + bw + 1 - r) } else { (x - 1 + r / 2, x + bw + 1 - r / 2) };
                for xx in a..b {
                    c.put(xx, y - bh - r, if r == 0 { dim(roof, 0.7) } else if (xx + r) % 4 == 0 { dim(roof, 0.82) } else { roof });
                }
            }
            if rng.chance(0.5) {
                c.rect(x + bw - 4, y - bh - rh.min(6) - 2, 2, 5, dim(roof, 0.6));
            }
            for wy in 0..(bh - 4) / 6 {
                for wx in 0..(bw - 3) / 5 {
                    let (px, py) = (x + 3 + wx * 5, y - bh + 4 + wy * 6);
                    c.rect(px, py, 2, 3, ink(66, 62, 92));
                    windows.push((px, py, hash(i as i32 * 13 + wx * 5 + wy * 7)));
                }
            }
            if rng.chance(0.5) {
                c.rect(x + bw / 2 - 1, y - 3, 3, 6, dim(wall, 0.45));
            }
        }
        // Stone quay.
        for y in 0..5 {
            for x in 0..c.w {
                let joint = (x + (y / 2) * 5) % 9 == 0 || y == 2;
                c.put(x, base - y, if y == 4 { ROCK[0] } else if joint { ROCK[3] } else { ROCK[2] });
            }
        }
        Self { picture: c, base, windows }
    }

    /// `awake` says how many windows are lit, `voices` make them flicker with the music.
    pub fn draw(&self, c: &mut Canvas, look: &Look, x: f32, y: f32, awake: f32, voices: &[f32; 32]) {
        let (px, py) = (x as i32, y as i32 - self.base);
        c.paste(&self.picture, px, py, &light(look, 0.86));
        for (i, (wx, wy, order)) in self.windows.iter().enumerate() {
            if *order < awake {
                let v = voices[i % 32];
                let warm = if i % 5 == 0 { shine(255, 170, 90) } else { shine(255, 220, 124) };
                let col = mix_ink(shine(190, 128, 74), warm, 0.35 + 0.65 * v);
                c.rect(px + wx, py + wy, 2, 3, col);
                if v > 0.55 {
                    c.add(px + wx - 1, py + wy + 1, warm, 0.3);
                    c.add(px + wx + 2, py + wy + 1, warm, 0.3);
                }
            }
        }
    }
}
