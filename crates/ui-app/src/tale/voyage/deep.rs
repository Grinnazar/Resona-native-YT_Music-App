//! The world under the ship: a sea floor that goes on forever, with reefs, forests of kelp, sunken
//! ruins and wrecks. Every spot is grown from its place, so nothing has to be remembered.

use egui::{vec2, Vec2};

use super::life::sunk;
use super::look::Look;
use super::sea::Sea;
use crate::progress_bar::scene::rng::{ease, hash, noise1};
use crate::tale::canvas::{bayer, dim, grain, ink, mix_ink, shine, tone, Canvas, Ink};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Reef,
    Kelp,
    Ruins,
    Bones,
    Ice,
}

pub struct Deep {
    pub region: Region,
    next: Region,
    /// Where the new region begins, in the world.
    border: f32,
    /// 0 = far below, 1 = high enough to see everything on it.
    pub height: f32,
    seed: i32,
    voices: [f32; 32],
}

impl Deep {
    pub fn new(seed: f32) -> Self {
        Self { region: Region::Reef, next: Region::Reef, border: f32::MIN, height: 0.0, seed: (seed * 9000.0) as i32, voices: [0.0; 32] }
    }

    /// The new landscape begins beyond the right edge and comes in as the ship sails on.
    pub fn enter(&mut self, region: Region, sea: &Sea, w: f32) {
        if region != self.next {
            self.region = self.next;
            self.next = region;
            self.border = sea.world(w + 30.0, 1.0);
        }
    }

    pub fn step(&mut self, dt: f32, height: f32, bands: &[f32; 32]) {
        ease(&mut self.height, height, 3.5, dt);
        for (v, b) in self.voices.iter_mut().zip(bands) {
            ease(v, *b, if *b > *v { 0.05 } else { 0.35 }, dt);
        }
    }

    /// Row of the floor for a place in the world.
    pub fn floor(&self, world: f32, h: f32) -> f32 {
        let s = self.seed as f32 * 0.013;
        h + 34.0 - 58.0 * self.height - 9.0 * noise1(world * 0.011 + s) - 4.0 * noise1(world * 0.037 + s) - 1.2 * noise1(world * 0.14)
    }

    pub fn draw(&self, c: &mut Canvas, sea: &Sea, look: &Look, time: f32) {
        if self.height < 0.03 || sea.now.front > 0.97 {
            return;
        }
        let h = c.h as f32;
        let depth = (h - sea.line).max(1.0);
        let sand = sunk(ink(236, 206, 150), look, 34.0);
        let (lit, body, dark) = (mix_ink(sand, tone(look.sea[3]), 0.25), sand, mix_ink(dim(sand, 0.55), tone(look.sea[0]), 0.45));
        // A darker ridge further back.
        let back = mix_ink(tone(look.sea[1]), tone(look.sea[0]), 0.25);
        let back_lit = mix_ink(back, tone(look.sea[2]), 0.4);
        let far = |x: f32| (sea.travel * 0.5 + x) * 0.8 + 900.0;
        for x in 0..c.w {
            let top = self.floor(far(x as f32), h) - 11.0 - 7.0 * noise1(far(x as f32) * 0.05);
            let under = sea.y(x as f32) + 8.0;
            for y in top.max(under) as i32..c.h {
                c.put(x, y, if (y as f32) < top + 1.5 { back_lit } else { back });
            }
        }
        let cells = (sea.world(-40.0, 0.5) / 26.0) as i32..=(sea.world(c.w as f32 + 40.0, 0.5) / 26.0) as i32;
        for i in cells {
            if hash(i * 11 + self.seed) > 0.62 {
                let x = sea.column(i as f32 * 26.0, 0.5);
                let foot = self.floor(far(x), h) - 9.0;
                let tall = 10.0 + 26.0 * hash(i * 17 + self.seed);
                let sway = 3.0 * noise1(time * 0.5 + i as f32);
                for k in 0..tall as i32 {
                    let t = k as f32 / tall;
                    c.put((x + sway * t * t * 2.0 + 1.5 * (k as f32 * 0.5 + time).sin()) as i32, (foot - k as f32) as i32, back_lit);
                }
            }
        }
        for x in 0..c.w {
            let world = sea.world(x as f32, 1.0);
            let top = self.floor(world, h);
            for y in top.max(0.0) as i32..c.h {
                let d = y as f32 - top;
                let ripple = grain((world * 1.1) as i32, (d * 5.0) as i32 + 30);
                let v = d * 0.13 + (bayer(x, y) - 0.5) * 0.9 + if ripple > 0.62 { -0.5 } else { 0.0 };
                c.put(x, y, if d < 1.0 || v < 0.2 { lit } else if v < 1.4 { body } else { dark });
            }
        }
        const STEP: f32 = 15.0;
        for i in (sea.world(-46.0, 1.0) / STEP) as i32..=(sea.world(c.w as f32 + 46.0, 1.0) / STEP) as i32 {
            let world = (i as f32 + 0.7 * hash(i * 31 + self.seed)) * STEP;
            let x = sea.column(world, 1.0);
            let foot = vec2(x, self.floor(world, h) + 1.5);
            if foot.y > h + 26.0 {
                continue;
            }
            let region = if world > self.border { self.next } else { self.region };
            let r = |k: i32| hash(i * 57 + k * 101 + self.seed);
            let down = (foot.y - sea.line) / depth * 55.0;
            let col = |i: Ink| sunk(i, look, down);
            self.grow(c, region, foot, i, &r, &col, time);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn grow(&self, c: &mut Canvas, region: Region, foot: Vec2, i: i32, r: &impl Fn(i32) -> f32, col: &impl Fn(Ink) -> Ink, time: f32) {
        let pick = r(0);
        let voice = self.voices[(r(1) * 31.0) as usize];
        match region {
            Region::Reef => {
                if pick < 0.30 {
                    self.pipes(c, foot, i, r, col);
                } else if pick < 0.52 {
                    let hue = col([ink(255, 122, 110), ink(255, 170, 90), ink(236, 96, 160), ink(188, 120, 236)][(r(3) * 3.99) as usize]);
                    branch(c, foot, -1.57, 7.0 + 7.0 * r(2), 2.2, 4, [dim(hue, 0.82), hue], i, time, voice);
                } else if pick < 0.68 {
                    // Brain coral.
                    let rr = 5.0 + 5.0 * r(4);
                    let (a, b) = (col(ink(250, 206, 120)), col(ink(190, 126, 84)));
                    c.oval(foot, rr * 1.2, rr, |u, v| (v < 0.1).then(|| if ((u * 9.0 + (v * 7.0).sin() * 1.6) as i32 + 40) % 2 == 0 { a } else { b }));
                } else if pick < 0.82 {
                    // Sea fan that bends in the current.
                    let hue = col([ink(226, 86, 150), ink(150, 96, 226), ink(240, 150, 70)][(r(5) * 2.99) as usize]);
                    for a in 0..9 {
                        let ang = -1.57 + (a as f32 - 4.0) * 0.22 + 0.10 * noise1(time * 0.8 + i as f32);
                        c.line(foot, foot + vec2(ang.cos(), ang.sin()) * (9.0 + 9.0 * r(6) - (a as f32 - 4.0).abs()), hue);
                    }
                } else {
                    weed(c, foot, 9.0 + 9.0 * r(7), col(ink(86, 190, 120)), time, i, voice);
                }
            }
            Region::Kelp => {
                for k in 0..2 {
                    kelp(c, foot + vec2(k as f32 * 5.0 - 2.0, 0.0), 34.0 + 48.0 * r(2 + k), [col(ink(150, 190, 80)), col(ink(84, 136, 66))], time, i * 3 + k, voice);
                }
                if pick > 0.72 {
                    rock(c, foot, 5.0 + 6.0 * r(8), col, i);
                }
            }
            Region::Ruins => {
                if pick < 0.42 {
                    column(c, foot, 14.0 + 30.0 * r(2), r(3) < 0.4, (r(4) - 0.5) * 0.3, col);
                } else if pick < 0.52 {
                    chest(c, foot, voice, col);
                } else if pick < 0.64 {
                    // Head of a giant statue.
                    statue(c, foot, col, voice);
                } else if pick < 0.84 {
                    rock(c, foot, 4.0 + 7.0 * r(8), col, i);
                } else {
                    weed(c, foot, 9.0 + 12.0 * r(7), col(ink(74, 160, 130)), time, i, voice);
                }
            }
            Region::Bones => {
                if pick < 0.5 {
                    let tall = 16.0 + 16.0 * r(2);
                    let bone = col(ink(236, 228, 206));
                    for s in 0..10 {
                        let t = s as f32 / 10.0;
                        let p = foot + vec2(9.0 * (t * 2.6).sin(), -tall * t);
                        c.limb(p, 1.6 - t, p + vec2(1.0, -tall * 0.1), 1.4 - t, |_, s| if s > 0.0 { bone } else { dim(bone, 0.7) });
                    }
                } else if pick < 0.62 {
                    wreck(c, foot, col, i);
                } else if pick < 0.8 {
                    rock(c, foot, 4.0 + 5.0 * r(8), col, i);
                } else {
                    weed(c, foot, 8.0 + 8.0 * r(7), col(ink(100, 150, 110)), time, i, voice);
                }
            }
            Region::Ice => {
                if pick < 0.4 {
                    rock(c, foot, 5.0 + 9.0 * r(8), col, i);
                } else if pick < 0.7 {
                    // Sea stars and urchins.
                    let hue = col([ink(255, 140, 96), ink(240, 96, 130), ink(150, 120, 230)][(r(5) * 2.99) as usize]);
                    for a in 0..5 {
                        let ang = a as f32 * 1.2566 + r(9) * 3.0;
                        c.line(foot - vec2(0.0, 2.0), foot - vec2(0.0, 2.0) + vec2(ang.cos(), ang.sin() * 0.6) * 4.0, hue);
                    }
                } else {
                    weed(c, foot, 8.0 + 9.0 * r(7), col(ink(96, 170, 190)), time, i, voice);
                }
            }
        }
    }

    /// Tube corals: a spectrum analyser that grew by itself.
    fn pipes(&self, c: &mut Canvas, foot: Vec2, i: i32, r: &impl Fn(i32) -> f32, col: &impl Fn(Ink) -> Ink) {
        let hues = [[ink(255, 214, 120), ink(240, 140, 70)], [ink(255, 170, 210), ink(214, 74, 150)], [ink(170, 255, 236), ink(48, 178, 186)], [ink(214, 186, 255), ink(126, 88, 214)]];
        let [light, body] = hues[(r(2) * 3.99) as usize].map(col);
        let n = 3 + (r(3) * 3.0) as i32;
        for k in 0..n {
            let voice = self.voices[((i * 5 + k * 3).rem_euclid(32)) as usize];
            let tall = 5.0 + 8.0 * hash(i * 7 + k) + 17.0 * voice;
            let x = foot.x + (k as f32 - n as f32 * 0.5) * 3.6;
            for y in 0..tall as i32 {
                let py = foot.y as i32 - y;
                c.put(x as i32, py, body);
                c.put(x as i32 + 1, py, light);
                c.put(x as i32 - 1, py, dim(body, 0.7));
            }
            let top = foot.y as i32 - tall as i32;
            c.rect(x as i32 - 1, top, 3, 1, light);
            c.put(x as i32, top, dim(body, 0.4));
            if voice > 0.55 {
                c.add(x as i32, top - 1, light, voice);
                c.add(x as i32, top - 2, light, voice * 0.5);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn branch(c: &mut Canvas, from: Vec2, angle: f32, len: f32, r: f32, left: i32, inks: [Ink; 2], seed: i32, time: f32, voice: f32) {
    let sway = 0.05 * noise1(time * 0.9 + left as f32 + seed as f32);
    let a = angle + sway;
    let to = from + vec2(a.cos(), a.sin()) * len;
    let [body, light] = inks;
    c.limb(from, r, to, r * 0.75, |_, s| if s > 0.1 { light } else { body });
    if left == 0 {
        if voice > 0.4 {
            c.add(to.x as i32, to.y as i32 - 1, ink(255, 240, 220), voice * 0.8);
        }
        return;
    }
    let n = 2 + i32::from(hash(seed * 3 + left) > 0.6);
    for i in 0..n {
        let spread = (i as f32 - (n - 1) as f32 * 0.5) * 0.75 + 0.3 * (hash(seed * 7 + left * 13 + i) - 0.5);
        branch(c, to, angle + spread, len * 0.72, r * 0.72, left - 1 - i32::from(hash(seed + left * 5 + i * 3) > 0.7).min(left - 1), inks, seed.wrapping_mul(5) + i + 1, time, voice);
    }
}

fn weed(c: &mut Canvas, foot: Vec2, tall: f32, ink: Ink, time: f32, seed: i32, voice: f32) {
    for b in -2..=2 {
        let h = tall * (1.0 - 0.14 * (b as f32).abs()) * (0.8 + 0.4 * hash(seed * 9 + b));
        for k in 0..h as i32 {
            let t = k as f32 / h;
            let x = foot.x + b as f32 * (1.2 + t * 2.2) + (2.0 + 2.5 * voice) * t * noise1(time * 1.1 + t * 1.5 + b as f32 * 0.4 + seed as f32);
            c.put(x as i32, foot.y as i32 - k, if t > 0.7 { ink } else { dim(ink, 0.72) });
        }
    }
}

fn kelp(c: &mut Canvas, foot: Vec2, tall: f32, inks: [Ink; 2], time: f32, seed: i32, voice: f32) {
    let s = seed as f32 * 3.7;
    for k in 0..tall as i32 {
        let t = k as f32 / tall;
        let x = foot.x + (5.0 + 4.0 * voice) * t * noise1(time * 0.45 + t * 1.8 + s) + 3.0 * t;
        let y = foot.y as i32 - k;
        c.put(x as i32, y, inks[1]);
        if k % 5 == 0 {
            let side = if (k / 5) % 2 == 0 { 1 } else { -1 };
            let len = 5 + (3.0 * (1.0 - t)) as i32;
            let droop = noise1(time * 0.9 + k as f32 * 0.3 + s);
            for j in 1..len {
                let yy = y - j / 3 + (droop * j as f32 * 0.35) as i32;
                c.put(x as i32 + side * j, yy, inks[0]);
                if j < len - 2 {
                    c.put(x as i32 + side * j, yy + 1, inks[1]);
                }
            }
        }
    }
}

fn rock(c: &mut Canvas, foot: Vec2, r: f32, col: &impl Fn(Ink) -> Ink, seed: i32) {
    let ramp = [col(ink(176, 170, 172)), col(ink(118, 112, 126)), col(ink(72, 68, 90))];
    c.oval(foot, r * 1.3, r, |u, v| {
        let rough = 0.82 + 0.2 * noise1(v.atan2(u) * 2.4 + seed as f32);
        (u * u + v * v < rough * rough && v < 0.2).then(|| ramp[(1.2 - u * 0.8 + v * 0.9 + 0.5 * noise1(u * 4.0 + seed as f32)).clamp(0.0, 2.0) as usize])
    });
}

/// Pillar of the sunken city; some have fallen.
fn column(c: &mut Canvas, foot: Vec2, tall: f32, broken: bool, lean: f32, col: &impl Fn(Ink) -> Ink) {
    let [light, body, dark] = [col(ink(238, 226, 200)), col(ink(188, 174, 164)), col(ink(122, 112, 122))];
    let at = |x: f32, y: f32| foot + vec2(x + y * lean, -y);
    for y in 0..tall as i32 {
        for x in -4..=4 {
            let edge = broken && y as f32 > tall - 5.0 && hash(x * 3 + tall as i32) * 6.0 < y as f32 - (tall - 5.0);
            if edge {
                continue;
            }
            let p = at(x as f32, y as f32);
            c.put(p.x as i32, p.y as i32, if x % 3 == 0 { dark } else if x > 0 { light } else { body });
        }
    }
    let mut slab = |y: f32, half: i32| {
        for x in -half..=half {
            for d in 0..3 {
                let p = at(x as f32, y + d as f32);
                c.put(p.x as i32, p.y as i32, if d == 2 { light } else if x < -half + 2 { dark } else { body });
            }
        }
    };
    slab(0.0, 6);
    if !broken {
        slab(tall, 6);
        slab(tall + 3.0, 7);
    }
}

fn chest(c: &mut Canvas, foot: Vec2, voice: f32, col: &impl Fn(Ink) -> Ink) {
    let (x, y) = (foot.x as i32, foot.y as i32 - 1);
    let (wood, dark, gold) = (col(ink(150, 92, 56)), col(ink(86, 50, 44)), shine(255, 208, 88));
    c.rect(x - 7, y - 7, 14, 8, wood);
    for i in [-7, -3, 2, 6] {
        c.rect(x + i, y - 7, 1, 8, dark);
    }
    let open = 3 + (4.0 * voice) as i32;
    for i in 0..open {
        c.rect(x - 7 - i / 3, y - 8 - i, 14, 1, if i == open - 1 { wood } else { gold });
    }
    c.rect(x - 6, y - 8, 12, 2, gold);
    c.glow(vec2(x as f32, y as f32 - 8.0), 12.0 + 12.0 * voice, ink(255, 200, 90), 0.25 + 0.6 * voice);
}

fn statue(c: &mut Canvas, foot: Vec2, col: &impl Fn(Ink) -> Ink, voice: f32) {
    const FACE: [&str; 20] = [
        "....lllllllll.....", "..lllllbbbblllb...", ".llbbbbbbbbbbbbb..", ".lbbbbbbbbbbbbbbd.", "lbbbbbbbbbbbbbbbd.", "lbddddbbbddddbbdd.", "lbdeedbbbdeedbbdd.", "lbbbbbblbbbbbbbdd.", "lbbbbbllbbbbbbbdd.",
        ".bbbbbllbbbbbbddd.", ".bbbbllldbbbbbdd..", ".bbbbbddbbbbbbdd..", "..bbbbbbbbbbbddd..", "..bbddddddbbbdd...", "..bbbllllbbbddd...", "...bbbbbbbbbdd....", "...bbbbbbbbddd....", "....bbbbbbddd.....", "....bbbbbdddd.....", "...bbbbbbbbddd....",
    ];
    let inks = [col(ink(226, 220, 204)), col(ink(170, 164, 164)), col(ink(108, 104, 122))];
    let (x, y) = (foot.x as i32 - 9, foot.y as i32 - 18);
    for (r, line) in FACE.iter().enumerate() {
        for (k, ch) in line.bytes().enumerate() {
            let i = match ch {
                b'l' => inks[0],
                b'b' => inks[1],
                b'd' => inks[2],
                b'e' => mix_ink(inks[2], shine(120, 255, 236), (voice * 1.4).min(1.0)),
                _ => continue,
            };
            c.put(x + k as i32, y + r as i32, i);
        }
    }
}

fn wreck(c: &mut Canvas, foot: Vec2, col: &impl Fn(Ink) -> Ink, seed: i32) {
    let (wood, dark) = (col(ink(122, 84, 66)), col(ink(66, 46, 52)));
    let flip = if hash(seed * 3) > 0.5 { 1.0 } else { -1.0 };
    for x in -22..=22 {
        let xf = x as f32;
        let top = 9.0 + (xf * flip + 20.0).max(0.0) * 0.28 + 1.5 * noise1(xf * 0.5 + seed as f32);
        for y in 0..top as i32 {
            let gone = noise1(xf * 0.22 + seed as f32) > 0.32 && y > 4;
            if gone && x % 6 != 0 {
                continue;
            }
            let p = foot + vec2(xf, -y as f32);
            c.put(p.x as i32, p.y as i32, if y % 3 == 0 || x % 6 == 0 { dark } else { wood });
        }
    }
    c.limb(foot + vec2(-4.0 * flip, -10.0), 1.4, foot + vec2(9.0 * flip, -40.0), 0.8, |_, _| wood);
    c.line(foot + vec2(-3.0 * flip, -32.0), foot + vec2(14.0 * flip, -26.0), wood);
}
