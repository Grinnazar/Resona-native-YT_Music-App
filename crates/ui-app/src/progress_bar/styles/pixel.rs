//! Chiptune: a voyage in real pixel art. The playhead is a little ship on a sea that gets up as
//! the music does; it sails from a palm island to the lighthouse at the end of the song.

use std::f32::consts::PI;

use crate::progress_bar::scene::pixels::{Art, PixelImage};
use crate::progress_bar::scene::rng::{ease, lerp, noise1, noise3, smoothstep, Rng};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN, SIDE};

/// Size of a picture pixel in points.
const CELL: f32 = 2.0;
/// Calm water level.
const LEVEL: f32 = -3.0;

const SHIP: Art = Art::new(&[
    "...........mrrr...........",
    "...........mrrrrr.........",
    "...........mr.............",
    ".......sssssssst..........",
    "...m..sssssssssst..b......",
    "...mr.ssssRRRssstt.sb.....",
    "...m..sssRooRRsstt.ssb....",
    ".sssst.ssRoooRssttt.ssb...",
    ".sssst.ssRooRRssttt.sssb..",
    ".sssst.sssRRRsssttt.ssstb.",
    "..sst.ssssssssssstt.sssttb",
    "...m...sssssssssstt.....bb",
    "l..m.......m..........bb..",
    "hyyyh......m........bbh...",
    "hyhyh......m......hhhh....",
    "dhhhhhhhhhhhhhhhhhhhhd....",
    "dhwwhwwhhwwhhwwhhwwhd.....",
    ".dhdkhhdkhhdkhhdkhhd......",
    ".ddwwwwwwwwwwwwwwwd.......",
    "..ddddddddddddddd.........",
], (11, 18));
const COINS: [Art; 3] = [
    Art::new(&[".ggg.", "gyggo", "gyggo", "gyggo", "gyggo", ".goo."], (2, 5)),
    Art::new(&["..g..", ".ygo.", ".ygo.", ".ygo.", ".ygo.", "..o.."], (2, 5)),
    Art::new(&["..o..", "..g..", "..g..", "..g..", "..g..", "..o.."], (2, 5)),
];
const PILLAR: Art = Art::new(&[
    "..gggggg..",
    ".gGggGggg.",
    "..oooccc..",
    "..ookocc..",
    ".oookccc..",
    ".okoooccc.",
    "..oookcc..",
    "..oooccc..",
    ".ookoockc.",
    ".oooocccc.",
    ".okoookcc.",
    ".ooookccc.",
    "ooookocccc",
    "okooooockc",
    "ooooookccc",
], (5, 14));
const ARCH: Art = Art::new(&[
    "...ggggggggggg......",
    "..gGgggGgggGggg.....",
    ".oooookoooocccccg...",
    ".okooooookocckccc...",
    "oooooo.....oocccc...",
    "oookoo......okccc...",
    "ooooo........oocc...",
    ".okoo........ookcc..",
    ".oooo........ooccc..",
    "oooko.......oookcc..",
    "ookooo......ooocccc.",
    "oooooo.....ookoocccc",
], (9, 11));
const PALMS: Art = Art::new(&[
    "....ll..lll..",
    "..lllLlLLll..",
    ".l.lLLtLl..l.",
    ".l..l.t.Ll.l.",
    "......t......",
    "..ll..t.lll..",
    ".lLLltt.LtLl.",
    "l.t.Ltt..t.l.",
    "..t..t..t....",
    "...t.t..t....",
    ".xxxxxxxxxxx.",
    "xxxXxxxXxxxxx",
], (6, 11));
const RIVAL: Art = Art::new(&[
    ".........mrr...",
    ".........mrrr..",
    "......kkkkkm...",
    "..m..kkkkkkm...",
    "..m.kkkwwkkm...",
    ".kkkkkwkwwkm.b.",
    ".kkkkkwwwwkmkb.",
    ".kkk.kkwkkkm.kb",
    "..m..kkkkkkm..b",
    "l.m......m....b",
    "ddd......m..ddb",
    "dddddddddddddd.",
    ".dddrddrddrdd..",
    "..ddddddddddd..",
], (7, 12));
const FISH: Art = Art::new(&["..aa.t", ".awaat", "aaaaat", "..ww.t"], (3, 2));
const TAIL: Art = Art::new(&[
    "nn.........nn",
    "nnnn.....nnnn",
    ".nnnnn.nnnnn.",
    "..nnnnnnnnn..",
    "....nnnnn....",
    ".....nnn.....",
    ".....nnn.....",
    "....nnnnn....",
    "....nnnnn....",
    "...nnnnnnn...",
], (6, 9));
const GULL: [Art; 3] = [
    Art::new(&["w.....w", ".w...w.", "..www.."], (3, 2)),
    Art::new(&[".......", "www.www", "...w..."], (3, 2)),
    Art::new(&["..www..", ".w...w.", "w.....w"], (3, 1)),
];
const LIGHTHOUSE: Art = Art::new(&[
    "....k....",
    "...rrr...",
    "..rrrrr..",
    "..kyyyk..",
    "..kyyyk..",
    "..kkkkk..",
    "...wwe...",
    "...wwe...",
    "...rrq...",
    "...rrq...",
    "..wwwee..",
    "..wwwee..",
    "..rrrqq..",
    "..rrrqq..",
    "..wwwee..",
    ".uuuuuuu.",
    "uuuUUuuuU",
    "UuuUUUuUU",
    "UUUUUUUUU",
], (4, 16));
const ISLAND: Art = Art::new(&[
    "...ll..lll....",
    "..llll.lll.l..",
    ".l..lLlLlL.l..",
    ".....tLL...lL.",
    "....t..L......",
    "....t.........",
    "...tt.........",
    "...t..........",
    "...tt.........",
    "..xxxxxxxx....",
    ".xxxxxxxxxxxx.",
    "XxXXxxXXXxXXXX",
    "XXXXXXXXXXXXXX",
], (4, 10));

/// Light of the sky near the water and what the rocks look like in it, from morning to night.
const DAY: [([f32; 3], [f32; 3]); 4] = [
    ([250.0, 200.0, 150.0], [1.00, 0.94, 0.92]),
    ([255.0, 150.0, 90.0], [0.94, 0.72, 0.66]),
    ([200.0, 80.0, 90.0], [0.66, 0.46, 0.60]),
    ([60.0, 50.0, 110.0], [0.36, 0.38, 0.62]),
];

struct Coin {
    x: f32,
    turn: f32,
    y: f32,
    vy: f32,
    /// Seconds since the ship picked it up.
    taken: Option<f32>,
}

struct Spray {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
}

struct Drop {
    x: f32,
    y: f32,
    v: f32,
}

struct Gull {
    x: f32,
    y: f32,
    flap: f32,
    look: f32,
}

struct Leap {
    x: f32,
    v: f32,
    age: f32,
    height: f32,
}

struct Whale {
    x: f32,
    age: f32,
}

struct Flash {
    path: Vec<[f32; 2]>,
    age: f32,
}

pub struct PixelSea {
    /// Height the wind gives the water and the free waves on top of it.
    wind: Vec<f32>,
    free: Vec<[f32; 2]>,
    foam: Vec<f32>,
    storm: f32,
    /// How far the wave trains have travelled.
    march: f32,
    ship: [f32; 2],
    tilt: [f32; 2],
    coins: Vec<Coin>,
    spray: Vec<Spray>,
    rain: Vec<Drop>,
    gulls: Vec<Gull>,
    leaps: Vec<Leap>,
    whale: Option<Whale>,
    flash: Option<Flash>,
    last_head: f32,
    seed: f32,
    rng: Rng,
}

impl PixelSea {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let mut rng = Rng::new(seed, 142);
        let mut coins = Vec::new();
        let mut x = rng.range(26.0, 44.0);
        while x < stage.w - 26.0 {
            // Small groups with gaps, like in a platform game.
            for _ in 0..1 + rng.below(3) {
                if x < stage.w - 26.0 {
                    coins.push(Coin { x, turn: x * 0.045, y: 0.0, vy: 0.0, taken: (x < head).then_some(9.0) });
                }
                x += 13.0;
            }
            x += rng.range(16.0, 46.0);
        }
        let gulls = (0..(stage.w / 210.0).ceil() as usize + 1).map(|_| Gull { x: rng.unit() * stage.w, y: rng.range(30.0, 44.0), flap: rng.unit() * 9.0, look: rng.unit() }).collect();
        Self {
            wind: vec![0.0; ROW_LEN], free: vec![[0.0; 2]; ROW_LEN], foam: vec![0.0; ROW_LEN], storm: 0.3, march: rng.unit() * 900.0, ship: [LEVEL, 0.0], tilt: [0.0; 2],
            coins, spray: Vec::new(), rain: Vec::new(), gulls, leaps: Vec::new(), whale: None, flash: None, last_head: head, seed, rng,
        }
    }

    /// Water level at `x`, front layer.
    fn sea(&self, x: f32, w: f32) -> f32 {
        let f = (x / w * ROW_LEN as f32 - 0.5).clamp(0.0, ROW_LEN as f32 - 1.001);
        let at = |i: usize| self.wind[i] + self.free[i][0];
        LEVEL + lerp(at(f as usize), at(f as usize + 1), f.fract())
    }

    fn push(&mut self, x: f32, w: f32, reach: f32, speed: f32) {
        let step = w / ROW_LEN as f32;
        for (i, n) in self.free.iter_mut().enumerate() {
            let d = ((i as f32 + 0.5) * step - x) / reach;
            if d.abs() < 2.5 {
                n[1] += speed * (1.0 - d * d) * (-d * d).exp();
            }
        }
    }

    fn splash(&mut self, x: f32, w: f32, n: usize, power: f32) {
        let y = self.sea(x, w);
        for _ in 0..n {
            let r = &mut self.rng;
            self.spray.push(Spray { x: x + r.normal() * 3.0, y, vx: r.normal() * 22.0 * power, vy: r.range(24.0, 90.0) * power, age: 0.0 });
        }
    }

    fn waves(&mut self, m: &Moment) {
        let a = m.audio;
        let w = m.stage.w;
        let step = w / ROW_LEN as f32;
        ease(&mut self.storm, (0.10 + 0.95 * a.loud * (0.45 + 0.55 * a.rms)).min(1.0), 1.1, m.dt);
        self.march += m.dt * (0.55 + 0.75 * self.storm + 0.5 * a.bass);
        let t = self.march;
        // Three trains of waves with pointed crests. Their height and rhythm keep changing.
        let trains = [(94.0f32, 24.0f32, 2.2f32, 6.8f32), (41.0, 17.0, 1.2, 3.6), (17.0, 11.0, 0.5, 1.5)];
        for i in 0..ROW_LEN {
            let x = (i as f32 + 0.5) * step;
            let calm = 0.45 + 0.55 * smoothstep(m.head + 46.0, m.head - 10.0, x);
            let mut h = 0.0;
            for (k, (length, speed, low, high)) in trains.into_iter().enumerate() {
                if length < step * 3.0 {
                    continue;
                }
                let k = k as f32;
                let bend = 1.4 * noise3(x * 0.0085, t * 0.14, k * 9.0 + self.seed * 50.0);
                let phase = (x - t * speed) / length * 2.0 * PI + bend + k * 2.1;
                let crest = (0.5 + 0.5 * phase.cos()).powf(1.7) * 2.0 - 0.85;
                let size = (low + high * self.storm) * (0.62 + 0.50 * noise3(x * 0.011 - t * 0.21, k * 5.0, t * 0.09));
                h += crest * size;
            }
            self.wind[i] = h * calm;
        }
        if a.kick || (a.beat && a.bass > 0.5) {
            for _ in 0..(m.head / 330.0).ceil() as usize {
                let x = self.rng.unit() * m.head;
                let force = 0.3 + 0.7 * a.bass * a.loud;
                self.push(x, w, 15.0, 74.0 * force);
                self.splash(x, w, (9.0 * force) as usize, 0.6 + 0.5 * force);
            }
        }
        if let Some(p) = m.pointer {
            let deep = self.sea(p.x, w) - p.y;
            if deep > -6.0 {
                self.push(p.x, w, 9.0, (-190.0 + p.vy * 0.4) * m.dt * 6.0);
            }
        }
        if let Some(x) = m.click {
            self.push(x, w, 12.0, -110.0);
            self.splash(x, w, 16, 1.2);
        }
        // Free waves spread by the wave equation.
        let speed = 78.0f32;
        let steps = (speed * m.dt / step / 0.8).ceil().max(1.0) as usize;
        let dt = m.dt / steps as f32;
        let link = (speed / step).powi(2);
        for _ in 0..steps {
            let mut left = self.free[0][0];
            for i in 0..ROW_LEN {
                let right = self.free[(i + 1).min(ROW_LEN - 1)][0];
                let [y, v] = self.free[i];
                self.free[i][1] = v + ((left + right - 2.0 * y) * link - v * 1.3 - y * 3.0) * dt;
                left = y;
            }
            for n in &mut self.free {
                n[0] = (n[0] + n[1] * dt).clamp(-9.0, 13.0);
            }
        }
        // Crests that get too steep turn white.
        for i in 0..ROW_LEN {
            let at = |i: usize| self.wind[i] + self.free[i][0];
            let reach = (6.0 / step).ceil() as usize;
            let (l, r) = (at(i.saturating_sub(reach)), at((i + reach).min(ROW_LEN - 1)));
            let sharp = at(i) - (l + r) * 0.5;
            let born = smoothstep(1.3, 3.4, sharp) * (0.35 + 0.65 * self.storm);
            self.foam[i] = (self.foam[i] - m.dt * 0.85).max(born).max(0.0);
        }
    }

    fn sail(&mut self, m: &Moment) {
        let w = m.stage.w;
        let run = m.head - self.last_head;
        self.last_head = m.head;
        // Archimedes: the deeper it dips, the harder it is pushed up. In the air it just falls.
        let water = (self.sea(m.head - 7.0, w) + 2.0 * self.sea(m.head, w) + self.sea(m.head + 7.0, w)) * 0.25;
        let deep = water - self.ship[0];
        let lift = if deep > -1.5 { deep * 190.0 - self.ship[1] * 7.5 } else { -240.0 };
        let before = self.ship[1];
        self.ship[1] = (self.ship[1] + lift * m.dt).clamp(-120.0, 120.0);
        self.ship[0] = (self.ship[0] + self.ship[1] * m.dt).clamp(-16.0, 24.0);
        if before < -34.0 && deep > 0.0 {
            self.splash(m.head + 9.0, w, 7, 0.9);
            self.push(m.head, w, 9.0, -24.0);
        }
        let slope = (self.sea(m.head + 11.0, w) - self.sea(m.head - 11.0, w)) / 22.0;
        let bow = slope + (run * 0.03).clamp(-0.25, 0.25);
        self.tilt[1] += ((bow - self.tilt[0]) * 60.0 - self.tilt[1] * 7.0) * m.dt;
        self.tilt[0] = (self.tilt[0] + self.tilt[1] * m.dt).clamp(-0.42, 0.42);
        if self.storm > 0.45 && self.rng.rate(5.0 * self.storm, m.dt) {
            self.splash(m.head + 11.0, w, 2, 0.6);
        }
    }

    fn live(&mut self, m: &Moment) {
        let a = m.audio;
        let w = m.stage.w;
        for i in 0..self.coins.len() {
            let level = self.sea(self.coins[i].x, w);
            let c = &mut self.coins[i];
            c.turn += m.dt * (0.8 + 0.9 * a.loud);
            match &mut c.taken {
                Some(t) => {
                    *t += m.dt;
                    if c.x > m.head + 3.0 {
                        c.taken = None;
                    }
                }
                None => {
                    // They hop on the beat, one after the other.
                    if a.beat && noise1(c.x * 0.7 + m.time) > 0.1 {
                        c.vy = 46.0;
                    }
                    if a.drop > 0.0 {
                        c.vy = 105.0;
                    }
                    let target = level.max(LEVEL) + 7.0;
                    c.vy += ((target - c.y) * 120.0 - c.vy * 7.0) * m.dt;
                    c.y += c.vy * m.dt;
                    if c.x < m.head + 8.0 {
                        c.taken = Some(0.0);
                    }
                }
            }
        }
        for s in &mut self.spray {
            s.age += m.dt;
            s.vy -= 210.0 * m.dt;
            s.x += s.vx * m.dt;
            s.y += s.vy * m.dt;
        }
        self.spray.retain(|s| s.age < 1.2 && s.y > -20.0);
        self.spray.truncate(320);

        let wet = smoothstep(0.42, 0.85, self.storm);
        let mut due = wet * w * 0.42 * m.dt + self.rng.unit();
        while due >= 1.0 && self.rain.len() < 420 {
            due -= 1.0;
            let r = &mut self.rng;
            self.rain.push(Drop { x: r.range(-10.0, w + 60.0), y: m.stage.up, v: r.range(170.0, 260.0) });
        }
        let level: Vec<f32> = self.rain.iter().map(|d| self.sea(d.x, w)).collect();
        for (d, level) in self.rain.iter_mut().zip(level) {
            d.y -= d.v * m.dt;
            d.x -= d.v * 0.32 * m.dt;
            if d.y < level {
                d.v = 0.0;
            }
        }
        self.rain.retain(|d| d.v > 0.0);

        for g in &mut self.gulls {
            let hurry = 9.0 + 16.0 * self.storm;
            g.x += (hurry * (0.6 + 0.6 * g.look) + 8.0 * noise1(m.time * 0.4 + g.look * 70.0)) * m.dt;
            let height = 36.0 + 8.0 * noise1(m.time * 0.23 + g.look * 31.0);
            g.y += (height - g.y) * 0.8 * m.dt;
            g.flap += m.dt * if noise1(m.time * 0.6 + g.look * 13.0) > -0.1 { 9.0 } else { 0.0 };
            if g.x > w + 20.0 {
                g.x = -18.0;
                g.look = self.rng.unit();
            }
        }
        if (a.snare && self.rng.chance(0.30)) || self.rng.rate(0.12, m.dt) {
            let x = self.rng.unit() * m.head;
            let v = if self.rng.chance(0.5) { 1.0 } else { -1.0 } * self.rng.range(14.0, 34.0);
            if self.leaps.len() < 5 {
                self.splash(x, w, 5, 0.7);
                let height = self.rng.range(10.0, 24.0);
                self.leaps.push(Leap { x, v, age: 0.0, height });
            }
        }
        for i in (0..self.leaps.len()).rev() {
            self.leaps[i].age += m.dt;
            if self.leaps[i].age > 0.8 {
                let x = self.leaps[i].x + self.leaps[i].v * 0.8;
                self.leaps.swap_remove(i);
                self.splash(x, w, 5, 0.6);
            }
        }
        if a.drop > 0.0 {
            let r = &mut self.rng;
            let (mut x, mut y) = (r.unit() * w, m.stage.up - 2.0);
            let mut path = vec![[x, y]];
            while y > 0.0 {
                x += r.normal() * 5.0;
                y -= r.range(3.0, 8.0);
                path.push([x, y]);
            }
            self.flash = Some(Flash { path, age: 0.0 });
            if self.whale.is_none() && m.head > 60.0 {
                let x = self.rng.range(16.0, m.head - 34.0);
                self.whale = Some(Whale { x, age: 0.0 });
                self.push(x, w, 16.0, 60.0);
                self.splash(x, w, 20, 1.0);
            }
        }
        if let Some(f) = &mut self.flash {
            f.age += m.dt;
            if f.age > 0.45 {
                self.flash = None;
            }
        }
        if let Some(v) = &mut self.whale {
            v.age += m.dt;
            let (x, age) = (v.x, v.age);
            if age > 2.3 {
                self.whale = None;
                self.push(x, w, 16.0, -80.0);
                self.splash(x, w, 16, 0.9);
            }
        }
    }
}

/// The colour of something in the distance at `x`: in the light of its hour, dark where the ship has not
/// been yet.
fn far_ink(rgb: [f32; 3], x: f32, m: &Moment) -> [u8; 3] {
    let hour = (x / m.stage.w * 3.0).clamp(0.0, 2.999);
    let (a, b, t) = (DAY[hour as usize], DAY[hour as usize + 1], hour.fract());
    let shown = smoothstep(m.head + 6.0, m.head - 10.0, x);
    std::array::from_fn(|i| {
        let lit = lerp(rgb[i] * lerp(a.1[i], b.1[i], t), lerp(a.0[i], b.0[i], t), 0.24);
        lerp([30.0, 38.0, 62.0][i] * (0.4 + 0.6 * rgb[i] / 255.0), lit, shown) as u8
    })
}

/// Screen position on the canvas.
fn at(img: &PixelImage, x: f32, y: f32) -> (i32, i32) {
    (((x - img.origin[0]) / CELL).floor() as i32, ((img.origin[1] - y) / CELL).floor() as i32)
}

impl Scene for PixelSea {
    fn step(&mut self, m: &Moment) {
        self.waves(m);
        self.sail(m);
        self.live(m);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let (w, up) = (m.stage.w, m.stage.up);
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            let near = LEVEL + self.wind[i] + self.free[i][0];
            // The row behind is a slower copy of the sea a little further along.
            let k = (i + 37) % ROW_LEN;
            let far = LEVEL + 5.5 + self.wind[k] * 0.62 + noise1(i as f32 * w * 0.0002 + self.march * 0.3) * 1.5;
            *cell = [near, far, self.foam[i], self.foam[k] * 0.6];
        }
        let struck = self.flash.as_ref().map_or(0.0, |f| if f.age < 0.05 || (0.12..0.18).contains(&f.age) { 1.0 } else { (0.3 - f.age).max(0.0) });
        pic.knobs[0] = [CELL, self.storm, self.march, struck];
        // The sun goes down behind the ship, and later the moon comes up.
        let day = (m.head / w).clamp(0.0, 1.0);
        let moon = day > 0.74;
        let high = if moon { lerp(2.0, 27.0, (day - 0.74) / 0.26) } else { lerp(27.0, -2.0, (day / 0.74).powf(1.3)) };
        pic.knobs[1] = [m.head - 44.0, LEVEL + 6.0 + high, 11.0 + 1.5 * m.audio.pulse, if moon { 1.0 } else { 0.0 }];

        let mut img = std::mem::take(&mut pic.pixels);
        img.reset([-SIDE, up], [w + 2.0 * SIDE, up + m.stage.down], CELL);
        let shown = |x: f32| smoothstep(m.head + 5.0, m.head - 5.0, x);

        // Rocks and islands in the distance stand behind the far waves, and somebody with black sails
        // keeps an eye on the ship.
        let behind: Vec<i32> = (0..img.w as i32)
            .map(|px| {
                let i = ((img.origin[0] + (px as f32 + 0.5) * CELL) / w * ROW_LEN as f32).clamp(0.0, ROW_LEN as f32 - 1.0) as usize;
                at(&img, 0.0, pic.rows[i][1]).1
            })
            .collect();
        let count = (w / 128.0).round().max(2.0) as usize;
        for i in 0..count {
            let luck = noise1(i as f32 * 7.7 + self.seed * 91.0);
            let x = (i as f32 + 0.62 + 0.26 * luck) / count as f32 * w;
            let kind = (i + (self.seed * 40.0) as usize) % 4;
            let art = [&PILLAR, &PALMS, &ARCH, &PILLAR][kind];
            let p = at(&img, x, LEVEL + 3.0 - if kind == 3 { 5.0 } else { 0.0 });
            img.stamp(p.0, p.1, &art.flipped(luck > 0.0), 0.0, |c, px, py| {
                let here = -SIDE + px as f32 * CELL;
                behind.get(px.max(0) as usize).is_none_or(|l| py <= *l + 1).then(|| {
                    far_ink(match c {
                        b'g' => [148.0, 176.0, 92.0],
                        b'G' => [96.0, 130.0, 80.0],
                        b'o' => [190.0, 152.0, 140.0],
                        b'k' => [122.0, 92.0, 104.0],
                        b'c' => [146.0, 112.0, 120.0],
                        b'l' => [112.0, 168.0, 96.0],
                        b'L' => [60.0, 122.0, 84.0],
                        b't' => [146.0, 98.0, 72.0],
                        b'x' => [244.0, 208.0, 150.0],
                        _ => [206.0, 160.0, 118.0],
                    }, here, m)
                })
            });
        }
        let rival = w * (0.78 + 0.07 * (m.time * 0.05).sin());
        let p = at(&img, rival, LEVEL + 4.0 + 1.2 * noise1(m.time * 0.5));
        img.stamp(p.0, p.1, &RIVAL.flipped((m.time * 0.05).cos() < 0.0), 0.05 * noise1(m.time * 0.6), |c, px, py| {
            let here = -SIDE + px as f32 * CELL;
            behind.get(px.max(0) as usize).is_none_or(|l| py <= *l + 1).then(|| match c {
                b'l' => [255, 176, 92],
                _ => far_ink(match c {
                    b'k' => [58.0, 54.0, 74.0],
                    b'w' => [236.0, 232.0, 224.0],
                    b'r' => [196.0, 52.0, 58.0],
                    b'm' | b'b' => [92.0, 66.0, 66.0],
                    _ => [104.0, 62.0, 64.0],
                }, here, m),
            })
        });

        for d in &self.rain {
            let p = at(&img, d.x, d.y);
            for k in 0..3 {
                img.blend(p.0 + i32::from(k == 0), p.1 - k, [150, 182, 214], 0.55 - 0.13 * k as f32);
            }
        }
        for g in &self.gulls {
            let frame = [0, 1, 2, 1][(g.flap as usize) % 4];
            let p = at(&img, g.x, g.y);
            img.stamp(p.0, p.1, &GULL[frame], 0.0, |_, _, _| Some([206, 218, 230]));
        }
        if let Some(f) = &self.flash {
            if f.age < 0.05 || (0.10..0.20).contains(&f.age) {
                for q in f.path.windows(2) {
                    let (a, b) = (at(&img, q[0][0], q[0][1]), at(&img, q[1][0], q[1][1]));
                    img.line([a.0 as f32, a.1 as f32], [b.0 as f32, b.1 as f32], [240, 246, 255], 1.0);
                    img.line([a.0 as f32 + 1.0, a.1 as f32], [b.0 as f32 + 1.0, b.1 as f32], [120, 170, 240], 0.7);
                }
            }
        }

        // Whatever stands in the water is cut off at the surface.
        let level: Vec<i32> = (0..img.w as i32).map(|px| at(&img, 0.0, self.sea(img.origin[0] + (px as f32 + 0.5) * CELL, w)).1).collect();
        let dry = |px: i32, py: i32| level.get(px.max(0) as usize).is_none_or(|l| py <= *l);

        let bay = at(&img, 2.0, LEVEL + 1.0);
        img.stamp(bay.0, bay.1, &ISLAND, 0.0, |c, px, py| dry(px, py - 2).then_some(match c {
            b'l' => [96, 190, 96],
            b'L' => [44, 122, 82],
            b't' => [150, 98, 58],
            b'x' => [240, 208, 140],
            _ => [196, 150, 96],
        }));
        let tower = at(&img, w - 3.0, LEVEL + 2.0);
        let night = 0.45 + 0.55 * shown(w - 20.0);
        img.stamp(tower.0, tower.1, &LIGHTHOUSE, 0.0, |c, px, py| dry(px, py - 2).then(|| {
            let rgb = match c {
                b'r' => [214, 62, 58],
                b'q' => [150, 38, 50],
                b'w' => [236, 232, 220],
                b'e' => [172, 172, 182],
                b'k' => [52, 48, 66],
                b'y' => return [255, 226, 132],
                b'u' => [96, 104, 112],
                _ => [62, 70, 84],
            };
            rgb.map(|v: u8| (f32::from(v) * night) as u8)
        }));
        // Its beam sweeps over the sea in steps.
        let sweep = (m.time * 0.55).fract();
        let (lx, ly) = (tower.0, tower.1 - 13);
        let reach = 34.0 * (sweep * 2.0 * PI).cos();
        for k in 3..(reach.abs() as i32) {
            let spread = 1 + k / 7;
            for j in -spread..=spread {
                let (px, py) = (lx + k * reach.signum() as i32, ly + j);
                if dry(px, py) && crate::progress_bar::scene::pixels::bayer(px, py) < 0.42 * (1.0 - k as f32 / 34.0) {
                    img.blend(px, py, [255, 226, 132], 0.8);
                }
            }
        }

        if let Some(v) = &self.whale {
            let rise = (v.age / 2.3 * PI).sin().max(0.0).sqrt();
            let p = at(&img, v.x, self.sea(v.x, w) - 17.0 + 19.0 * rise);
            img.stamp(p.0, p.1, &TAIL, 0.10 * (v.age * 3.4).sin(), |_, px, py| {
                let edge = (px + py) % 5 == 0;
                dry(px, py).then_some(if edge { [74, 96, 138] } else { [46, 62, 104] })
            });
        }
        for l in &self.leaps {
            let t = l.age / 0.8;
            let x = l.x + l.v * l.age;
            let p = at(&img, x, self.sea(l.x, w) + l.height * 4.0 * t * (1.0 - t));
            let tilt = (1.0 - 2.0 * t) * 0.45 * l.v.signum();
            img.stamp(p.0, p.1, &FISH.flipped(l.v > 0.0), -tilt, |c, px, py| dry(px, py).then_some(match c {
                b'a' => [255, 150, 84],
                b'w' => [255, 224, 190],
                _ => [220, 96, 66],
            }));
        }
        for c in &self.coins {
            match c.taken {
                None => {
                    let frame = ((c.turn * 4.0) as usize) % 4;
                    let art = COINS[[0, 1, 2, 1][frame]].flipped(frame == 3);
                    let p = at(&img, c.x, c.y);
                    let shade = 0.62 + 0.38 * smoothstep(120.0, 10.0, c.x - m.head);
                    img.stamp(p.0, p.1, &art, 0.0, |ch, _, _| Some(match ch {
                        b'y' => [255, 244, 190],
                        b'g' => [255, 200, 64],
                        _ => [196, 122, 34],
                    }.map(|v: u8| (f32::from(v) * shade) as u8)));
                }
                Some(t) if t < 0.5 => {
                    let p = at(&img, c.x, c.y + 40.0 * t);
                    let r = 1 + (t * 12.0) as i32;
                    for (dx, dy) in [(r, 0), (-r, 0), (0, r), (0, -r), (0, 0)] {
                        img.blend(p.0 + dx, p.1 - 2 + dy, [255, 236, 150], 1.0 - t * 1.6);
                    }
                }
                Some(_) => {}
            }
        }

        let p = at(&img, m.head, self.ship[0] + 2.5);
        let lamp = 0.86 + 0.14 * noise1(m.time * 9.0);
        img.stamp(p.0, p.1, &SHIP, -0.6 * self.tilt[0], |c, px, py| dry(px, py).then_some(match c {
            b'm' | b'b' => [104, 70, 54],
            b'r' | b'R' => [226, 62, 56],
            b'o' => [255, 164, 66],
            b's' => [252, 242, 220],
            b't' => [220, 198, 176],
            b'h' => [206, 128, 60],
            b'w' => [156, 88, 48],
            b'y' => [250, 204, 92],
            b'k' => [44, 28, 36],
            b'l' => [255, (228.0 * lamp) as u8, (128.0 * lamp) as u8],
            _ => [100, 54, 42],
        }));
        for s in &self.spray {
            let p = at(&img, s.x, s.y);
            let k = 1.0 - s.age / 1.2;
            img.blend(p.0, p.1, if k > 0.55 { [240, 250, 255] } else { [160, 206, 230] }, 0.5 + 0.5 * k);
        }
        pic.pixels = img;
    }
}
