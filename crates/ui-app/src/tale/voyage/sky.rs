//! The sky: dithered bands of colour, stars, sun and moon, clouds that build up and drift.

use egui::{vec2, Vec2};

use super::look::Look;
use crate::progress_bar::scene::rng::{ease, mix_rgb, noise1, smoothstep, Rng};
use crate::tale::canvas::{bayer, grain, mix_ink, shine, tone, Canvas, Grain, Ink, Lump, Relief};

/// Fair weather cloud: how much light every pixel gets, 0 = nothing there.
struct Puff {
    w: i32,
    h: i32,
    light: Vec<u8>,
}

impl Puff {
    /// Heaps up soft lumps on a flat base: big ones in the middle, small ones where it still grows.
    fn new(rng: &mut Rng, w: f32, h: f32) -> Self {
        let mut lumps: Vec<Lump> = Vec::new();
        // Nothing may stick out of the picture.
        let mut lump = |x: f32, y: f32, r: f32, z: f32| {
            let at = vec2(x.clamp(r * 1.2, (w - r * 1.2).max(r * 1.2)), y.max(r + 1.0));
            lumps.push(Lump { at, rx: r * 1.12, ry: r, z });
        };
        let base = h * 0.86;
        let n = (w / (h * 0.26)).ceil() as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let arch = (t * std::f32::consts::PI).sin().max(0.0).powf(0.7);
            let r = h * (0.08 + 0.20 * arch) * rng.range(0.85, 1.15);
            lump(w * (0.07 + 0.86 * t), base - r * 0.45, r, 0.0);
        }
        let towers = 2 + rng.below(3);
        for i in 0..towers {
            let side = (i as f32 + 0.5) / towers as f32 - 0.5;
            let mid = w * (0.5 + 0.66 * side + 0.05 * rng.signed());
            let tall = h * (0.60 - 0.55 * side.abs()) * rng.range(0.70, 1.0);
            // A heap: wide below, one round head on top.
            for j in 0..9 {
                let up = (j as f32 / 8.0).powf(0.8);
                let r = h * (0.25 - 0.09 * up) * rng.range(0.85, 1.12);
                let x = mid + rng.signed() * h * 0.42 * (1.0 - up);
                lump(x, base - h * 0.10 - up * tall, r, h * 0.05 * rng.unit());
                // Buds growing out of it.
                for _ in 0..2 {
                    let a = -std::f32::consts::FRAC_PI_2 + rng.signed() * 1.7;
                    let q = vec2(x, base - h * 0.10 - up * tall) + vec2(a.cos() * 1.12, a.sin()) * r * rng.range(0.7, 0.98);
                    lump(q.x, q.y, r * rng.range(0.34, 0.55), h * 0.09);
                }
            }
        }
        let (iw, ih) = (w.ceil() as i32, h.ceil() as i32);
        let form = Relief::new(iw, ih, h * 0.035, &lumps, |_, _| 0.0);
        let mut light = vec![0u8; (iw * ih) as usize];
        for y in 0..ih {
            for x in 0..iw {
                let Some(l) = form.light(x, y, [0.50, -0.68, 0.54]) else { continue };
                let high = 1.0 - y as f32 / h;
                // The base is flat, with a few tatters.
                if y as f32 > base + 0.5 + 1.6 * noise1(x as f32 * 0.35 + w) {
                    continue;
                }
                let v = 0.44 * l.max(-0.2) + 0.52 * high.powf(0.75) + 0.13;
                light[(y * iw + x) as usize] = (24.0 + v.clamp(0.0, 1.0) * 231.0) as u8;
            }
        }
        Self { w: iw, h: ih, light }
    }
}

struct Cloud {
    shape: usize,
    x: f32,
    /// Height above the horizon as a part of the sky, and distance: 0 = far.
    up: f32,
    near: f32,
    flip: bool,
    /// Grows in and shrinks away when the weather changes.
    size: f32,
}

struct Bolt {
    points: Vec<Vec2>,
    age: f32,
}

pub struct Sky {
    rng: Rng,
    puffs: Vec<Puff>,
    clouds: Vec<Cloud>,
    stars: Vec<(f32, f32, f32)>,
    meteors: Vec<(Vec2, Vec2, f32)>,
    bolts: Vec<Bolt>,
    drift: f32,
    /// Curtains of light over the ice, 0..1, and what the bands of the music do to them.
    pub aurora: f32,
    curtain: [f32; 32],
    pub flash: f32,
    /// The whale that became a constellation stays in the sky, 0..1.
    pub whale: f32,
}

/// Stars of the whale constellation and the lines between them.
const WHALE: [(f32, f32); 11] = [(0.0, 9.0), (7.0, 3.0), (17.0, 0.0), (28.0, 2.0), (38.0, 8.0), (46.0, 9.0), (54.0, 3.0), (55.0, 14.0), (24.0, 15.0), (10.0, 14.0), (20.0, 23.0)];
const LINES: [(usize, usize); 12] = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (5, 7), (4, 8), (8, 9), (9, 0), (9, 10), (8, 10)];
/// Its calf swims below it.
const CALF: [(f32, f32); 6] = [(3.0, 31.0), (9.0, 27.0), (16.0, 29.0), (21.0, 26.0), (22.0, 32.0), (9.0, 34.0)];
const SMALL: [(usize, usize); 6] = [(0, 1), (1, 2), (2, 3), (2, 4), (2, 5), (5, 0)];

impl Sky {
    pub fn new(rng: &mut Rng) -> Self {
        let mut rng = Rng::new(rng.unit(), 0x5711);
        let puffs = (0..9)
            .map(|i| {
                let w = [34.0, 46.0, 58.0, 70.0, 84.0, 98.0, 112.0, 130.0, 150.0][i];
                let h = w * rng.range(0.34, 0.52);
                Puff::new(&mut rng, w, h)
            })
            .collect();
        let stars = (0..260).map(|_| (rng.unit(), rng.unit().powf(1.3), rng.unit())).collect();
        Self {
            puffs,
            clouds: Vec::new(),
            stars,
            meteors: Vec::new(),
            bolts: Vec::new(),
            drift: rng.range(0.0, 900.0),
            aurora: 0.0,
            curtain: [0.0; 32],
            flash: 0.0,
            whale: 0.0,
            rng,
        }
    }

    /// `speed` is how fast the ship sails, in pixels a second.
    pub fn step(&mut self, dt: f32, w: f32, speed: f32, look: &Look, bands: &[f32; 32]) {
        self.drift += dt * (3.0 + speed * 0.10);
        self.flash *= (-dt / 0.13).exp();
        if self.whale > 0.0 {
            self.whale = (self.whale + dt * 0.25).min(1.0);
        }
        for (c, b) in self.curtain.iter_mut().zip(bands) {
            ease(c, *b, if *b > *c { 0.05 } else { 0.5 }, dt);
        }
        let wanted = (look.puffs * w / 46.0).round() as usize;
        if self.clouds.is_empty() && wanted > 0 {
            // The first ones are already there.
            for i in 0..wanted {
                let x = (i as f32 + self.rng.unit()) / wanted as f32 * (w + 160.0) - 80.0;
                self.add_cloud(x, 1.0);
            }
        }
        let calm = look.puffs > 0.05;
        for c in &mut self.clouds {
            c.x -= dt * (1.6 + speed * 0.11) * (0.35 + 1.4 * c.near);
            ease(&mut c.size, if calm { 1.0 } else { 0.0 }, 2.2, dt);
        }
        self.clouds.retain(|c| c.x > -170.0 && c.size > 0.04);
        if self.clouds.len() < wanted && self.rng.rate(0.8, dt) {
            let x = if self.rng.chance(0.5) { w + self.rng.range(10.0, 90.0) } else { self.rng.range(-40.0, w) };
            self.add_cloud(x, if x > w { 1.0 } else { 0.0 });
        }
        for m in &mut self.meteors {
            m.0 += m.1 * dt;
            m.2 += dt;
        }
        self.meteors.retain(|m| m.2 < 0.9);
        for b in &mut self.bolts {
            b.age += dt;
        }
        self.bolts.retain(|b| b.age < 0.32);
    }

    fn add_cloud(&mut self, x: f32, size: f32) {
        let near = self.rng.unit().powf(1.4);
        let shape = ((near * 6.0) as usize + self.rng.below(3)).min(self.puffs.len() - 1);
        self.clouds.push(Cloud { shape, x, up: 0.10 + 0.74 * near + 0.1 * self.rng.signed(), near, flip: self.rng.chance(0.5), size });
        self.clouds.sort_by(|a, b| a.near.total_cmp(&b.near));
    }

    pub fn shooting_star(&mut self, w: f32, h: f32) {
        let from = vec2(self.rng.range(0.1, 0.95) * w, self.rng.range(0.02, 0.22) * h);
        let v = vec2(-self.rng.range(110.0, 190.0), self.rng.range(36.0, 80.0));
        self.meteors.push((from, v, 0.0));
    }

    /// Lightning from the clouds down to `ground`; lights up the whole scene.
    pub fn lightning(&mut self, x: f32, ground: f32, force: f32) {
        self.flash = self.flash.max(force);
        let mut p = vec2(x + self.rng.signed() * 26.0, -2.0);
        let mut points = vec![p];
        while p.y < ground {
            let pull = (x - p.x) * (4.0 / (ground - p.y).max(9.0)).clamp(0.05, 0.5) * 2.0;
            p += vec2(self.rng.signed() * 8.0 + pull, self.rng.range(4.0, 11.0));
            points.push(p);
            if self.rng.chance(0.16) && points.len() > 3 {
                // A side branch that ends in the air.
                let mut q = p;
                let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                let mut branch = vec![q];
                for _ in 0..3 + self.rng.below(5) {
                    q += vec2(side * self.rng.range(2.0, 9.0), self.rng.range(2.0, 7.0));
                    branch.push(q);
                }
                self.bolts.push(Bolt { points: branch, age: 0.06 });
            }
        }
        if let Some(last) = points.last_mut() {
            *last = vec2(x, ground);
        }
        self.bolts.push(Bolt { points, age: 0.0 });
    }

    /// Where the sun or moon stands.
    pub fn orb(look: &Look, w: f32, horizon: f32) -> Vec2 {
        vec2(look.orb_at[0] * w, horizon * (1.0 - 0.86 * look.orb_at[1]))
    }

    pub fn draw(&self, c: &mut Canvas, look: &Look, horizon: f32, time: f32) {
        const BANDS: usize = 18;
        let ramp: [Ink; BANDS] = std::array::from_fn(|i| {
            let t = i as f32 / (BANDS - 1) as f32 * 3.0;
            let k = (t as usize).min(2);
            tone(mix_rgb(look.sky[k], look.sky[k + 1], t - k as f32))
        });
        let end = (horizon as i32 + 40).min(c.h);
        for y in 0..end {
            let v = (y as f32 / horizon).clamp(0.0, 1.0).powf(1.12) * (BANDS - 1) as f32;
            let row = (y * c.w) as usize;
            // Four neighbours decide between two bands: the classic dithered sky.
            let pick: [Ink; 4] = std::array::from_fn(|x| ramp[((v + bayer(x as i32, y) * 0.94) as usize).min(BANDS - 1)]);
            for (x, px) in c.px[row..row + c.w as usize].iter_mut().enumerate() {
                *px = pick[x & 3];
            }
        }
        self.draw_stars(c, look, horizon, time);
        if self.aurora > 0.01 {
            self.draw_aurora(c, horizon, time);
        }
        self.draw_orb(c, look, horizon);
        self.draw_lid(c, look, horizon);
        self.draw_puffs(c, look, horizon);
        self.draw_bolts(c);
    }

    fn draw_stars(&self, c: &mut Canvas, look: &Look, horizon: f32, time: f32) {
        if look.stars < 0.03 {
            return;
        }
        for (i, s) in self.stars.iter().enumerate() {
            let seen = (look.stars * 1.25 - s.2).clamp(0.0, 1.0);
            if seen <= 0.0 {
                continue;
            }
            let (x, y) = ((s.0 * c.w as f32) as i32, (s.1 * horizon * 0.9) as i32);
            let blink = 0.62 + 0.38 * noise1(time * 1.7 + i as f32 * 9.7);
            let hue = if i % 7 == 0 { shine(255, 214, 170) } else if i % 5 == 0 { shine(160, 200, 255) } else { shine(232, 240, 255) };
            let a = seen.min(0.6) * 1.6 * blink * (1.0 - 0.6 * s.1);
            c.add(x, y, hue, a);
            if s.2 < 0.10 && blink > 0.78 {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    c.add(x + dx, y + dy, hue, a * 0.35);
                }
            }
        }
        if self.whale > 0.0 {
            let k = self.whale * look.stars;
            let left = c.w as f32 * 0.055;
            for (stars, lines) in [(&WHALE[..], &LINES[..]), (&CALF[..], &SMALL[..])] {
                let at = |i: usize| vec2(left + stars[i].0 * 1.5, horizon * 0.10 + stars[i].1 * 1.4);
                for (a, b) in lines {
                    c.walk(at(*a), at(*b), |c, x, y| {
                        if (x + y) % 2 == 0 {
                            c.add(x, y, shine(130, 180, 255), 0.30 * k);
                        }
                    });
                }
                for i in 0..stars.len() {
                    let p = at(i);
                    let a = k * (0.8 + 0.3 * noise1(time * 1.4 + i as f32 * 5.0));
                    c.add(p.x as i32, p.y as i32, shine(255, 255, 255), a);
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        c.add(p.x as i32 + dx, p.y as i32 + dy, shine(160, 200, 255), a * 0.45);
                    }
                }
            }
        }
        for m in &self.meteors {
            let fade = 1.0 - m.2 / 0.9;
            c.walk(m.0, m.0 - m.1 * 0.16 * fade, |c, x, y| c.add(x, y, shine(230, 244, 255), 0.5 * fade));
            c.add(m.0.x as i32, m.0.y as i32, shine(255, 255, 255), fade);
        }
    }

    fn draw_aurora(&self, c: &mut Canvas, horizon: f32, time: f32) {
        let green = tone([0.16, 0.86, 0.56]);
        let blue = tone([0.20, 0.62, 0.90]);
        let violet = tone([0.62, 0.24, 0.86]);
        for (n, base) in [(0, 0.62f32), (1, 0.44), (2, 0.30)] {
            let n = n as f32;
            for x in 0..c.w {
                let u = x as f32 / c.w as f32;
                let xf = x as f32;
                let low = horizon * (base + 0.10 * noise1(xf * 0.011 + time * 0.09 + n * 31.0) + 0.05 * noise1(xf * 0.037 - time * 0.16 + n * 7.0));
                let band = ((u + n * 0.21).fract() * 31.0) as usize;
                let voice = self.curtain[band.min(31)];
                let fold = 0.5 + 0.5 * noise1(xf * 0.085 + time * 0.55 + n * 13.0 + 1.6 * noise1(xf * 0.02 + time * 0.2));
                let tall = horizon * (0.12 + 0.34 * voice) * (0.55 + 0.6 * fold);
                let a = self.aurora * (0.20 + 0.75 * voice) * (0.30 + 0.70 * fold) * (1.0 - 0.18 * n);
                if a < 0.03 || tall < 1.0 {
                    continue;
                }
                let top = (low - tall).max(0.0) as i32;
                for y in top..low as i32 {
                    let t = (low - y as f32) / tall;
                    let edge = smoothstep(0.0, 0.10, t) * (1.0 - t).powf(1.35);
                    let level = ((edge * a * 1.5) * 6.0 + bayer(x, y) - 0.2).floor().max(0.0) / 6.0;
                    if level > 0.0 {
                        let hue = if t < 0.42 { mix_ink(green, blue, t / 0.42) } else { mix_ink(blue, violet, (t - 0.42) / 0.5) };
                        c.add(x, y, hue, level * 0.62);
                    }
                }
            }
        }
    }

    fn draw_orb(&self, c: &mut Canvas, look: &Look, horizon: f32) {
        if look.orb_r < 1.0 {
            return;
        }
        let at = Self::orb(look, c.w as f32, horizon);
        let r = look.orb_r;
        c.glow(at, r * 5.2, tone(look.halo), 0.34);
        c.glow(at, r * 2.6, tone(look.halo), 0.42);
        let (body, shade) = (tone(look.orb), tone(mix_rgb(look.orb, look.halo, 0.32)));
        let night = look.stars > 0.5;
        c.oval(at, r, r, |u, v| {
            if !night {
                return Some(body);
            }
            // A few seas on the moon.
            let spot = grain((u * 30.0) as i32 + 40, (v * 30.0) as i32 + 90);
            Some(if spot > 0.56 && u * u + v * v < 0.86 { shade } else { body })
        });
    }

    /// The grey ceiling: long layers like in an old sea painting.
    fn draw_lid(&self, c: &mut Canvas, look: &Look, horizon: f32) {
        if look.lid < 0.02 {
            return;
        }
        let ramp: [Ink; 4] = std::array::from_fn(|i| tone(look.clouds[3 - i]));
        let far = tone(mix_rgb(look.clouds[1], look.haze, 0.5));
        let (d1, d2) = (self.drift, self.drift * 1.9 + 300.0);
        let g = Grain::get();
        for y in 0..(horizon as i32 + 2).min(c.h) {
            let down = y as f32 / horizon;
            // Layers get thinner and closer towards the horizon.
            let squeeze = 1.5 + 4.2 * down * down;
            let (v1, v2) = ((y as f32 * squeeze) as i32, (y as f32 * squeeze * 1.7) as i32 + 77);
            let need = 0.18 + 0.78 * (1.0 - look.lid) + 0.55 * down.powi(3);
            let zoom = 0.42 + 0.5 * down;
            for x in 0..c.w {
                let xf = x as f32 * zoom;
                let a = g.at((xf + d1 * (0.5 + down)) as i32, v1);
                let b = g.at((xf * 1.6 + d2 * (0.5 + down)) as i32, v2);
                let thick = a * 0.62 + b * 0.38;
                if thick + (bayer(x, y) - 0.5) * 0.05 < need * 0.62 {
                    continue;
                }
                let lit = a - 0.62 * g.at((xf + d1 * (0.5 + down)) as i32 - 3, v1 + 7) + 0.24 * b;
                let k = (lit * 5.2 - 0.35 + (bayer(x, y) - 0.5) * 0.55).clamp(0.0, 3.0) as usize;
                let ink = if down > 0.72 { mix_ink(ramp[k], far, (down - 0.72) * 3.0) } else { ramp[k] };
                c.put(x, y, ink);
            }
        }
    }

    fn draw_puffs(&self, c: &mut Canvas, look: &Look, horizon: f32) {
        if self.clouds.is_empty() {
            return;
        }
        let left_lit = look.orb_at[0] < 0.5;
        for cloud in &self.clouds {
            let p = &self.puffs[cloud.shape];
            let zoom = 0.45 + 0.75 * cloud.near;
            let fade = 0.62 * (1.0 - cloud.near).powi(2) + 0.08;
            let ramp: [Ink; 4] = std::array::from_fn(|i| tone(mix_rgb(look.clouds[3 - i], mix_rgb(look.sky[3], look.haze, 0.4), fade)));
            let (w, h) = ((p.w as f32 * zoom) as i32, (p.h as f32 * zoom) as i32);
            let (x0, y0) = (cloud.x as i32, (horizon * (1.0 - cloud.up)) as i32 - h);
            let melt = ((1.0 - cloud.size) * 200.0) as u8;
            for y in y0.max(0)..(y0 + h).min(c.h) {
                let v = (((y - y0) as f32 / zoom) as i32).min(p.h - 1);
                for x in x0.max(0)..(x0 + w).min(c.w) {
                    let u = (((x - x0) as f32 / zoom) as i32).min(p.w - 1);
                    let u = if cloud.flip != left_lit { p.w - 1 - u } else { u };
                    let l = p.light[(v * p.w + u) as usize];
                    if l == 0 || (melt > 0 && (grain(u * 3, v * 5) * 255.0) as u8 <= melt) {
                        continue;
                    }
                    let k = ((f32::from(l) - 24.0) / 231.0 * 4.4 - 0.45 + (bayer(x, y) - 0.5) * 0.5).clamp(0.0, 3.0) as usize;
                    c.put(x, y, ramp[k]);
                }
            }
        }
    }

    fn draw_bolts(&self, c: &mut Canvas) {
        for b in &self.bolts {
            let a = 1.0 - b.age / 0.32;
            let main = b.points.len() > 9;
            for p in b.points.windows(2) {
                c.walk(p[0], p[1], |c, x, y| {
                    for (dx, dy, k) in [(0, 0, 1.0), (1, 0, 0.55), (-1, 0, 0.4), (0, 1, 0.4)] {
                        if main || (dx, dy) == (0, 0) {
                            c.add(x + dx, y + dy, shine(210, 230, 255), a * k);
                        }
                    }
                });
            }
        }
    }
}
