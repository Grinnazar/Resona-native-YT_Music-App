//! Goth: a foggy graveyard like on the first PlayStation. A girl with a lantern walks along the
//! song and lights the candles; the fog is real gas and drifts around whatever stirs it.

use std::f32::consts::PI;

use crate::progress_bar::scene::pixels::{Art, PixelImage};
use crate::progress_bar::scene::rng::{curl, ease, lerp, noise1, noise3, smoothstep, Rng, Wander};
use crate::progress_bar::scene::smoke::{Nature, Smoke};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN, SIDE};

const CELL: f32 = 2.0;
/// Colour of the lit fog.
const MIST: [f32; 3] = [112.0, 172.0, 178.0];
/// Where feet and stones stand.
const GROUND: f32 = -9.0;
const FOG: Nature = Nature { buoyancy: -14.0, fade: 5.5, cool: 4.0, swirl: 5.0, floor: -20.0, coarse: 1.6 };

const CELTIC: Art = Art::new(&[
    "...cb....", "...cb....", "..ccbbb..", ".cb.cb.b.", "cccccccbb", "cccccccbb", ".cb.cb.b.", "..ccbbb..", "...cb....", "...cb....", "...cb....", "..ccbbb..", ".cccccbb.",
], (4, 12));
const CROSS: Art = Art::new(&["...cb..", "...cb..", ".cccbb.", ".cccbb.", "...cb..", "...cb..", "...cb..", "...cb..", "..ccbb.", ".ccccbb"], (3, 9));
const STONE: Art = Art::new(&["..cccb..", ".cccccb.", "cccccccb", "ccaaaccb", "cccccccb", "ccaacccb", "cccccccb", "cccccccb", "cccccccb"], (3, 8));
const SLAB: Art = Art::new(&[".cccccb.", "cccccccb", "ccaaaccb", "cccccccb", "ccaaaacb", "cccccccb"], (3, 5));
const ANGEL: Art = Art::new(&[
    "....cc.....", "....cc.....", "cc..cc..bb.", "ccc.cc.bbb.", "cccccccbbb.", ".cccccbbb..", "..ccccbb...", "...cccb....", "...cccb....", "...cccb....", "..ccccbb...", "..ccccbb...", ".ccccccbb..", ".ccccccbb..",
], (4, 13));
const CHURCH: Art = Art::new(&[
    "......................k....", ".....................kkk...", "......................k....", "......................n....", ".....................nnm...", ".....................nnm...",
    "....................nnnmm..", "....................nnnmm..", "...................nnnnmmm.", "...................nnnnmmm.", "...................nnpppmm.", "...k...............nnpppmm.",
    "..kkk..............nnpppmm.", "...k...............nnnnmmm.", "...nnn.............nnnnmmm.", "..nnnnnnnnnnnnnnnnnnnnnmmm.", ".nnnnnnnnnnnnnnnnnnnnpppmm.", "nnnnnnnnnnnnnnnnnnnnpppppm.",
    "nnnnnnnnnnnnnnnnnnnnpppppm.", ".nnnpnnnpnnnpnnnpnnnnpppmm.", ".nnpppnpppnpppnpppnnnnnmmm.", ".nnpppnpppnpppnpppnnnnnmmm.", ".nnpppnpppnpppnpppnnnkkkmm.", ".nnpppnpppnpppnpppnnkkkkkm.",
    ".nnnnnnnnnnnnnnnnnnnkkkkkm.", ".nnnnnnnnnnnnnnnnnnnkkkkkm.",
], (13, 25));
/// Everything above the hem of the coat.
const GIRL: Art = Art::new(&[
    "...HHHHH.....",
    "..HhhhhhH....",
    ".HhhhhhhhH...",
    ".HhhhhhhhhH..",
    "HhhhHffHffh..",
    "HhhhHfeffe...",
    "HhhhHfmfff...",
    "HhhhhffflF...",
    "HhhhH.fff....",
    ".hhhHccc.....",
    ".hhkkppfk....",
    ".hkkkppppk...",
    "..kKkpqpkkk..",
    "..kKkppp.kff.",
    ".kkKkqppk.y..",
    ".kkKkkkkk.Y..",
    ".kkKkkKkkyYy.",
    "kkkKkkKkkyYy.",
    "kkkKkkKkkk...",
], (5, 21));
const LEGS: [Art; 4] = [
    Art::new(&["..s....s.....", "..s....s.....", ".bbb..bbb...."], (5, 2)),
    Art::new(&["...s..s......", "...s..s......", "...bbbbbb...."], (5, 2)),
    Art::new(&["....ss.......", "....ss.......", "....bbbb....."], (5, 2)),
    Art::new(&["...s..s......", "..s...s......", "..bbb.bbb...."], (5, 2)),
];
const BAT: [Art; 3] = [
    Art::new(&["v.......v", "vv.v.v.vv", ".vvvvvvv.", "...vvv..."], (4, 2)),
    Art::new(&[".........", ".vvvvvvv.", "vvvvvvvvv", "v..vvv..v"], (4, 2)),
    Art::new(&[".........", "..vvvvv..", ".vvvvvvv.", "vv.v.v.vv"], (4, 2)),
];
const CROW: Art = Art::new(&["..kk...", ".ykkk..", "..kkkk.", "...kkkk", "...k.k."], (3, 4));
const CROW_FLY: [Art; 2] = [Art::new(&["k.....k", ".kk.kk.", "ykkkkk.", "....kkk"], (3, 2)), Art::new(&[".......", "ykkkkk.", ".kk.kkk", "k.....k"], (3, 1))];

struct Grave {
    x: f32,
    art: usize,
    lean: f32,
    depth: f32,
    look: f32,
}

struct Tree {
    /// Lines in points relative to the root, with their thickness.
    twigs: Vec<([f32; 2], [f32; 2], bool)>,
    x: f32,
}

struct Candle {
    x: f32,
    y: f32,
    tall: i32,
    /// Heat of the wick: rises when lit, a gust can blow it down.
    burn: f32,
    look: f32,
}

struct Bat {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    flap: f32,
    age: f32,
}

struct Crow {
    grave: usize,
    /// Position while it flies, `None` while it sits.
    air: Option<[f32; 4]>,
    wait: f32,
}

struct Soul {
    x: f32,
    y: f32,
    age: f32,
    life: f32,
    look: f32,
}

pub struct Goth {
    graves: Vec<Grave>,
    trees: Vec<Tree>,
    churches: Vec<f32>,
    moon: [f32; 2],
    candles: Vec<Candle>,
    bats: Vec<Bat>,
    crows: Vec<Crow>,
    souls: Vec<Soul>,
    fog: Smoke,
    breeze: Wander,
    gust: f32,
    walk: f32,
    glow: f32,
    last_head: f32,
    facing: f32,
    rng: Rng,
}

/// Dead tree: every branch splits into thinner, more crooked ones.
fn tree(rng: &mut Rng, x: f32) -> Tree {
    let mut twigs = Vec::new();
    let mut open = vec![([0.0f32, 0.0f32], PI * 0.5 + rng.signed() * 0.14, rng.range(10.0, 14.0), 0)];
    while let Some((mut at, mut angle, length, depth)) = open.pop() {
        let mut gone = 0.0;
        while gone < length {
            let step = 3.4;
            angle += rng.normal() * 0.17;
            let to = [at[0] + angle.cos() * step, at[1] + angle.sin() * step];
            twigs.push((at, to, depth == 0));
            at = to;
            gone += step;
        }
        if depth < 4 && length > 3.0 {
            for side in [-1.0f32, 1.0] {
                if rng.chance(0.93 - 0.13 * depth as f32) {
                    open.push((at, angle + side * rng.range(0.30, 0.85), length * rng.range(0.55, 0.82), depth + 1));
                }
            }
        }
    }
    Tree { twigs, x }
}

impl Goth {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let mut rng = Rng::new(seed, 153);
        let mut churches = Vec::new();
        let mut x = stage.w.min(360.0) * rng.range(0.18, 0.40);
        while x < stage.w - 30.0 {
            churches.push(x);
            x += rng.range(330.0, 520.0);
        }
        let mut trees = Vec::new();
        let mut x = rng.range(4.0, 30.0);
        while x < stage.w {
            if churches.iter().all(|c| (c - x).abs() > 42.0) {
                trees.push(tree(&mut rng, x));
            }
            x += rng.range(48.0, 120.0);
        }
        let mut graves = Vec::new();
        let mut x = rng.range(2.0, 12.0);
        while x < stage.w - 4.0 {
            let pick = rng.unit();
            let art = if pick < 0.22 { 0 } else if pick < 0.48 { 1 } else if pick < 0.72 { 2 } else if pick < 0.92 { 3 } else { 4 };
            graves.push(Grave { x, art, lean: rng.normal() * 0.10, depth: rng.unit(), look: rng.unit() });
            x += rng.range(13.0, 34.0);
        }
        graves.sort_by(|a, b| b.depth.total_cmp(&a.depth));
        let mut candles = Vec::new();
        let mut x = 3.0;
        while x < stage.w {
            let y = GROUND - 6.0 - 2.0 * (rng.unit() * 3.0).floor();
            candles.push(Candle { x, y, tall: 2 + rng.below(5) as i32, burn: f32::from(u8::from(x < head)), look: rng.unit() });
            // Candles stand in small groups.
            x += if rng.chance(0.42) { rng.range(5.0, 7.0) } else { rng.range(12.0, 27.0) };
        }
        let crows = graves.iter().enumerate().filter(|(_, g)| g.art != 4 && g.look > 0.80).map(|(i, _)| Crow { grave: i, air: None, wait: 0.0 }).collect();
        // The fog only needs the lower part of the picture.
        let low = Stage { up: 24.0, ..stage };
        let mut fog = Smoke::new(low, FOG);
        for i in 0..(stage.w / 16.0) as usize {
            fog.emit(i as f32 * 16.0 + rng.unit() * 16.0, rng.range(-14.0, 2.0), rng.range(9.0, 18.0), 0.5, 0.0, 1.0);
        }
        let moon = [churches.first().map_or(stage.w * 0.3, |c| c + 44.0), 31.0];
        Self {
            graves, trees, churches, moon, candles, bats: Vec::new(), crows, souls: Vec::new(), fog, breeze: Wander::default(), gust: 0.0, walk: 0.0, glow: 0.5, last_head: head, facing: 1.0, rng,
        }
    }

    fn hear(&mut self, m: &Moment) {
        let a = m.audio;
        ease(&mut self.glow, 0.34 + 0.66 * a.loud * (0.5 + 0.5 * a.rms) + 0.35 * a.pulse, 0.10, m.dt);
        if a.kick || a.beat {
            // The step of the beat rolls through the fog.
            for _ in 0..(m.stage.w / 260.0).ceil() as usize {
                let (x, side) = (self.rng.unit() * m.stage.w, self.rng.signed().signum());
                self.fog.blow(x, -8.0, 24.0, side * 34.0 * (0.4 + a.bass), 26.0 * (0.4 + a.bass));
            }
        }
        if (a.beat && self.rng.chance(0.16 + 0.25 * a.loud)) || a.drop > 0.0 {
            let n = if a.drop > 0.0 { 9 + (m.stage.w / 130.0) as usize } else { 1 };
            for _ in 0..n {
                if self.bats.len() < 34 && !self.churches.is_empty() {
                    let r = &mut self.rng;
                    let from = self.churches[r.below(self.churches.len())] + 17.0;
                    self.bats.push(Bat { x: from + r.normal() * 4.0, y: r.range(26.0, 40.0), vx: r.signed() * 60.0, vy: r.range(0.0, 34.0), flap: r.unit() * 3.0, age: 0.0 });
                }
            }
        }
        if a.drop > 0.0 || m.click.is_some() {
            // A cold gust: the flames duck, the crows leave.
            self.gust = 1.0;
            for c in &mut self.crows {
                if c.air.is_none() {
                    let g = &self.graves[c.grave];
                    let r = &mut self.rng;
                    c.air = Some([g.x, 12.0, r.signed() * 40.0, r.range(24.0, 44.0)]);
                }
            }
        }
        self.gust *= (-m.dt / 0.8).exp();
        if self.rng.rate((0.5 + 2.2 * a.mid * a.loud) * (m.head / 350.0).max(0.2), m.dt) && self.souls.len() < 40 {
            let i = self.rng.below(self.graves.len());
            let x = self.graves[i].x;
            if x < m.head {
                self.souls.push(Soul { x, y: 0.0, age: 0.0, life: self.rng.range(2.0, 4.0), look: self.rng.unit() });
            }
        }
    }

    fn fly(&mut self, m: &Moment) {
        for b in &mut self.bats {
            b.age += m.dt;
            let (u, v) = curl(b.x * 0.017 + b.flap * 0.1, b.y * 0.04, m.time * 0.5);
            b.vx += (u * 60.0 + b.vx.signum() * 34.0 - b.vx) * (m.dt * 2.4).min(1.0);
            b.vy += (v * 38.0 + (36.0 - b.y) * 1.6 - b.vy) * (m.dt * 2.8).min(1.0);
            b.x += b.vx * m.dt;
            b.y += b.vy * m.dt;
            b.flap += m.dt * (11.0 + 0.1 * b.vy.max(0.0));
        }
        let w = m.stage.w;
        self.bats.retain(|b| b.age < 9.0 && b.x > -26.0 && b.x < w + 26.0);
        for c in &mut self.crows {
            let g = &self.graves[c.grave];
            if let Some([x, y, vx, vy]) = &mut c.air {
                let goal_y = if c.wait < 3.0 { 34.0 } else { 9.0 };
                let goal_x = if c.wait < 3.0 { *x + vx.signum() * 60.0 } else { g.x };
                *vx += ((goal_x - *x).clamp(-60.0, 60.0) * 0.9 - *vx) * (m.dt * 1.6).min(1.0);
                *vy += ((goal_y - *y) * 1.5 - *vy) * (m.dt * 2.6).min(1.0);
                *x += *vx * m.dt;
                *y += *vy * m.dt;
                c.wait += m.dt;
                if c.wait > 3.0 && (*x - g.x).abs() < 3.0 && (*y - 9.0).abs() < 3.0 {
                    c.air = None;
                }
            } else {
                c.wait = 0.0;
                if m.pointer.is_some_and(|p| (p.x - g.x).abs() < 14.0) {
                    c.air = Some([g.x, 11.0, if g.x > m.head { 40.0 } else { -40.0 }, 30.0]);
                }
            }
        }
        for s in &mut self.souls {
            s.age += m.dt;
            s.x += noise3(s.look * 80.0, m.time * 0.5, 1.0) * 9.0 * m.dt;
            s.y += (7.0 + 9.0 * s.look) * m.dt;
        }
        self.souls.retain(|s| s.age < s.life);
    }
}

fn at(img: &PixelImage, x: f32, y: f32) -> (i32, i32) {
    (((x - img.origin[0]) / CELL).floor() as i32, ((img.origin[1] - y) / CELL).floor() as i32)
}

fn dim(rgb: [u8; 3], k: f32) -> [u8; 3] {
    rgb.map(|v| (f32::from(v) * k).min(255.0) as u8)
}

impl Scene for Goth {
    fn step(&mut self, m: &Moment) {
        let a = m.audio;
        self.hear(m);
        self.fly(m);
        let run = m.head - self.last_head;
        self.last_head = m.head;
        // She walks to the beat; a jump of the playhead makes her hurry.
        let pace = if a.rms > 0.01 { 3.2 + 2.6 * a.loud } else { 0.0 } + (run.abs() * 0.5).min(3.0) / m.dt.max(0.004) * 0.12;
        self.walk += m.dt * pace.min(16.0);
        if run.abs() > 0.8 {
            self.facing = run.signum();
        } else if run > 0.0 {
            self.facing = 1.0;
        }
        for c in &mut self.candles {
            let lit = c.x < m.head;
            let draft = self.gust * 0.65 + m.pointer.map_or(0.0, |p| (1.0 - (p.x - c.x).abs() / 16.0).max(0.0) * (p.vx.abs() * 0.004).min(0.9));
            let target = if lit { 1.0 - draft } else { 0.0 };
            // Catches one by one, not all at once.
            let tau = if target > c.burn { 0.10 + 0.35 * c.look } else { 0.16 };
            ease(&mut c.burn, target, tau, m.dt);
        }
        let breeze = self.breeze.step(&mut self.rng, m.dt, 7.0) * 9.0 + 5.0 + 60.0 * self.gust * self.facing;
        let mut due = m.stage.w * 0.062 * m.dt * 60.0 + self.rng.unit();
        while due >= 1.0 {
            due -= 1.0;
            let x = self.rng.range(-14.0, m.stage.w + 14.0);
            let y = -11.0 + 7.0 * self.rng.normal();
            let radius = self.rng.range(6.0, 13.0);
            self.fog.emit(x, y, radius, 1.5 + 1.1 * a.mid, 0.0, m.dt);
        }
        // Her steps part the fog.
        self.fog.blow(m.head, -9.0, 13.0, 40.0 * self.facing * m.dt * pace.min(6.0), 24.0 * m.dt);
        self.fog.step(m.dt, breeze, 34.0 + 34.0 * a.bass, m.pointer);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let (w, up) = (m.stage.w, m.stage.up);
        let a = m.audio;
        self.fog.paint(&mut pic.field);
        // Candle light along the ground.
        let mut light = [0.0f32; ROW_LEN];
        let to_row = ROW_LEN as f32 / w;
        for c in &self.candles {
            let k = c.burn * (0.55 + 0.45 * a.band(0.15 + 0.7 * c.look)) * (0.80 + 0.20 * noise1(m.time * 7.0 + c.look * 300.0));
            let mid = c.x * to_row;
            let reach = 13.0 * to_row;
            let (from, to) = ((mid - reach * 2.2).max(0.0) as usize, (mid + reach * 2.2) as usize + 1);
            for (i, cell) in light.iter_mut().enumerate().take(to).skip(from) {
                let d = (i as f32 + 0.5 - mid) / reach;
                *cell += k * (-d * d).exp();
            }
        }
        for (cell, l) in pic.row_mut(0).iter_mut().zip(light) {
            *cell = [l, 0.0, 0.0, 0.0];
        }
        pic.knobs[0] = [CELL, GROUND, self.glow, self.gust];
        pic.knobs[1] = [m.head + 9.5 * self.facing, -2.0, self.moon[0], self.moon[1]];

        let mut img = std::mem::take(&mut pic.pixels);
        img.reset([-SIDE, up], [w + 2.0 * SIDE, up + m.stage.down], CELL);
        let shown = |x: f32| 0.40 + 0.60 * smoothstep(m.head + 16.0, m.head - 20.0, x);
        let glow = |x: f32| {
            let f = (x * to_row).clamp(0.0, ROW_LEN as f32 - 1.0) as usize;
            light[f].min(1.4)
        };
        // Old consoles could not place corners exactly: now and then things jump by a pixel.
        let jitter = |look: f32| i32::from(noise1((m.time * 5.0).floor() * 3.7 + look * 500.0) > 0.86);

        for &x in &self.churches {
            let p = at(&img, x, GROUND + 1.0);
            let k = shown(x);
            // The windows breathe with the music.
            let window = 0.30 + 0.70 * self.glow;
            img.stamp(p.0 + jitter(x), p.1, &CHURCH, 0.0, |c, px, py| Some(match c {
                b'p' if x < m.head + 20.0 => dim([255, 122, 176], (window * (0.82 + 0.18 * noise1(px as f32 * 0.9 + m.time * 3.0))).min(1.0)),
                b'p' => [34, 40, 54],
                b'k' => dim([10, 13, 19], k),
                b'm' => dim([17, 23, 31], k),
                _ => dim(if (px + py) % 6 == 0 { [40, 52, 62] } else { [29, 38, 48] }, k),
            }));
        }
        for t in &self.trees {
            let k = shown(t.x);
            let sway = noise1(m.time * 0.5 + t.x) * 0.035 + self.gust * 0.10 + noise1(m.time * 2.3 + t.x) * 0.012 * (1.0 + a.loud);
            let root = at(&img, t.x, GROUND);
            for (from, to, trunk) in &t.twigs {
                let q = |p: &[f32; 2]| [root.0 as f32 + (p[0] + p[1] * p[1] * 0.035 * sway * 10.0) / CELL, root.1 as f32 - p[1] / CELL];
                let (f, g) = (q(from), q(to));
                let c = dim(if *trunk { [34, 38, 46] } else { [24, 28, 36] }, k);
                img.line(f, g, c, 1.0);
                if *trunk {
                    img.line([f[0] + 1.0, f[1]], [g[0] + 1.0, g[1]], dim([14, 17, 23], k), 1.0);
                }
            }
        }
        for g in &self.graves {
            let art = [&CELTIC, &CROSS, &STONE, &SLAB, &ANGEL][g.art];
            let far = g.depth;
            let p = at(&img, g.x, GROUND - 1.0 + 4.0 * far);
            let (k, warm) = (shown(g.x), glow(g.x) * lerp(1.0, 0.45, far));
            img.stamp(p.0 + jitter(g.look), p.1, art, g.lean, |c, _, py| {
                // Dark shapes in front of the mist: the farther away, the more of it covers them.
                let low = (1.0 - (p.1 - py) as f32 / 13.0).max(0.0);
                let base: [f32; 3] = match c {
                    b'c' => [36.0, 49.0, 57.0],
                    b'b' => [20.0, 28.0, 35.0],
                    _ => [15.0, 20.0, 27.0],
                };
                // Candles light them from their feet.
                let lit = [74.0, 34.0, 30.0];
                Some(std::array::from_fn(|i| ((lerp(base[i], MIST[i] * 0.62, far * 0.46) + lit[i] * warm * low) * k).min(255.0) as u8))
            });
        }
        for c in &self.crows {
            if let Some([x, y, vx, _]) = c.air {
                let p = at(&img, x, y);
                img.stamp(p.0, p.1, &CROW_FLY[((m.time * 7.0 + c.grave as f32) as usize) % 2].flipped(vx > 0.0), 0.0, |ch, _, _| Some(if ch == b'y' { [214, 160, 90] } else { [16, 16, 24] }));
            } else {
                let g = &self.graves[c.grave];
                let tall = [13, 10, 9, 6, 14][g.art];
                let p = at(&img, g.x, GROUND - 1.0 + 4.0 * g.depth);
                let bob = i32::from(noise1(m.time * 1.7 + g.look * 50.0) > 0.45);
                let lean = (tall as f32 * g.lean).round() as i32;
                img.stamp(p.0 + lean, p.1 - tall + bob - i32::from(bob > 0), &CROW.flipped(noise1(m.time * 0.4 + g.look * 90.0) > 0.0), 0.0, |ch, _, _| Some(if ch == b'y' { [214, 160, 90] } else { [18, 18, 27] }));
            }
        }
        for c in &self.candles {
            let p = at(&img, c.x, c.y);
            let k = shown(c.x);
            let warm = c.burn;
            for j in 0..c.tall {
                for i in 0..2 {
                    let edge = if i == 0 { 1.0 } else { 0.72 };
                    let near = 1.0 - j as f32 / c.tall as f32; // the wax glows below the flame
                    let up_k = 0.55 + 0.45 * (1.0 - near);
                    let base = dim([206, 196, 190], (0.34 * k + 0.62 * warm * up_k) * edge);
                    img.put(p.0 + i, p.1 - j, base);
                }
            }
            // A drop of wax on one side.
            if c.look > 0.5 {
                img.put(p.0 - 1, p.1 - c.tall + 2, dim([206, 196, 190], 0.3 * k + 0.4 * warm));
            }
            let top = p.1 - c.tall;
            if warm > 0.25 {
                let flick = noise3(m.time * 5.0, c.look * 90.0, 2.0);
                let tall = 1.6 + 2.2 * warm * (0.5 + 0.5 * a.band(0.15 + 0.7 * c.look)) + 0.8 * flick;
                let lean = noise3(m.time * 2.2, c.look * 40.0, 5.0) * 0.8 + self.gust * 1.6 * self.facing;
                for j in 0..tall.round().max(1.0) as i32 {
                    let t = j as f32 / tall;
                    let x = p.0 + (lean * t * 1.4).round() as i32;
                    let rgb = if j == 0 { [255, 246, 214] } else if t < 0.55 { [255, 196, 128] } else { [244, 104, 156] };
                    img.put(x, top - j, rgb);
                    if j == 0 {
                        img.put(x + 1, top, [255, 208, 150]);
                    }
                }
            } else {
                img.put(p.0, top, [30, 28, 34]);
                if warm > 0.04 {
                    // Just blown out: a thread of smoke.
                    for j in 1..6 {
                        img.blend(p.0 + (noise1(m.time * 2.0 + j as f32 * 0.6) * 1.4) as i32, top - j, [130, 150, 160], 0.35);
                    }
                }
            }
        }
        for s in &self.souls {
            let k = (s.age / s.life * PI).sin();
            let p = at(&img, s.x, s.y);
            for (dx, dy, f) in [(0, 0, 1.0), (0, 1, 0.7), (0, 2, 0.4), (1, 0, 0.5), (-1, 0, 0.5)] {
                img.light(p.0 + dx, p.1 + dy, [120, 214, 220], 0.62 * k * f);
            }
        }
        for b in &self.bats {
            let p = at(&img, b.x, b.y);
            let frame = [0, 1, 2, 1][(b.flap as usize) % 4];
            img.stamp(p.0, p.1, &BAT[frame], 0.0, |_, _, _| Some([30, 26, 40]));
        }

        // The girl with the lantern, outlined so she stands out from the fog.
        let step = (self.walk as usize) % 4;
        let bob = i32::from(step % 2 == 1);
        let p = at(&img, m.head - 1.0 * self.facing, GROUND - 5.0);
        let flip = self.facing < 0.0;
        let swing = noise1(m.time * 1.3) * 0.04;
        let blink = noise1(m.time * 0.9 + 7.0) > 0.80;
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            img.stamp(p.0 + dx, p.1 + dy, &LEGS[step].flipped(flip), 0.0, |_, _, _| Some([7, 7, 12]));
            img.stamp(p.0 + dx, p.1 + bob + dy, &GIRL.flipped(flip), swing, |_, _, _| Some([7, 7, 12]));
        }
        img.stamp(p.0, p.1, &LEGS[step].flipped(flip), 0.0, |c, _, py| {
            Some(if c == b's' { if py % 2 == 0 { [232, 112, 168] } else { [34, 28, 44] } } else { [40, 34, 52] })
        });
        let shine = 0.62 + 0.38 * self.glow;
        img.stamp(p.0, p.1 + bob, &GIRL.flipped(flip), swing, |c, px, py| Some(match c {
            b'h' => if (px * 5 + py) % 7 < 2 { [226, 224, 238] } else { [164, 160, 194] },
            b'H' => [58, 52, 86],
            b'f' | b'F' => [232, 226, 224],
            b'e' => if blink { [170, 160, 170] } else { [26, 14, 32] },
            // Make-up that ran down with a tear.
            b'm' => [150, 128, 150],
            b'l' => [66, 16, 40],
            b'c' => if px % 2 == 0 { [212, 214, 224] } else { [16, 14, 22] },
            b'p' => if py % 2 == 0 { [240, 126, 182] } else { [252, 206, 224] },
            b'q' => [206, 88, 146],
            b'y' => dim([120, 104, 130], shine),
            b'Y' => dim([255, 232, 244], shine),
            b'K' => [62, 54, 80],
            _ => [30, 26, 40],
        }));
        pic.pixels = img;
    }
}
