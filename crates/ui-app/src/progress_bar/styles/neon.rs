//! The neon quarter: the song is its electricity. A car glides along a wet street, and wherever it
//! has passed, the signs flicker on, each with its own part of the music. The lights of the car stay
//! behind on the road like in a long exposure. Loud songs wake an animal made of light.

use super::parade::LANDS as QUARTERS;
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, scale_rgb, smoothstep, Rgb, Rng, Spring};
use crate::progress_bar::scene::sheet::{Cut, Sheet, Stand};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN, SIDE};

/// Height of the pavement and of the lane.
const CURB: f32 = -0.5;
const LANE: f32 = -11.5;
/// Length of one quarter of the town.
const QUARTER: f32 = 310.0;

const PINK: Rgb = [1.0, 0.18, 0.55];
const CYAN: Rgb = [0.16, 0.80, 1.0];
const VIOLET: Rgb = [0.60, 0.32, 1.0];
const WARM: Rgb = [1.0, 0.58, 0.24];
const RED: Rgb = [1.0, 0.22, 0.16];
const GREEN: Rgb = [0.20, 1.0, 0.62];

/// What can stand there: its name, the light it throws, and how it moves if it is a sign with
/// several pictures.
type Kind = (&'static str, Rgb, &'static [usize], f32);

const fn still(name: &'static str, light: Rgb) -> Kind {
    (name, light, &[0], 0.0)
}

const HOUSES: [&[Kind]; QUARTERS] = [
    &[still("street0", PINK), still("street1", WARM), still("street2", GREEN), still("street3", WARM), still("street4", CYAN), still("street5", VIOLET)],
    &[still("centre0", PINK), still("centre1", CYAN), still("centre2", PINK), still("centre3", VIOLET), still("centre4", CYAN), still("centre5", WARM)],
    &[still("tower0", CYAN), still("tower1", VIOLET), still("tower2", PINK), still("tower3", WARM), still("tower4", WARM)],
    // A garden of glass tubes.
    &[
        still("lotus0", PINK),
        still("daisy0", VIOLET),
        ("koi0", WARM, &[0, 1, 2, 3], 5.0),
        still("tulip0", PINK),
        ("rabbit0", WARM, &[0, 0, 0, 1, 2, 3], 6.0),
        still("sprig0", GREEN),
        ("butterfly0", CYAN, &[0, 1, 2, 1], 7.0),
        still("sprout0", CYAN),
        still("moon0", WARM),
        ("crane0", CYAN, &[0, 1, 2, 3], 5.0),
        still("grass0", GREEN),
    ],
];
const BITS: [Kind; 11] = [
    still("bit1", WARM),
    still("bit0", CYAN),
    still("walker0", PINK),
    still("bit4", WARM),
    still("bit2", CYAN),
    still("walker1", CYAN),
    still("bit5", WARM),
    still("bit1", WARM),
    still("bit6", PINK),
    still("walker2", WARM),
    still("bit3", GREEN),
];
/// They sit on the roofs of small things: on what, how high, and who.
const CATS: [(&str, f32, Kind); 3] = [
    ("bit0", 12.8, ("catsit0", WARM, &[0, 0, 0, 0, 0, 2, 0, 0, 1, 1, 1, 1, 1, 2, 1, 1], 3.0)),
    ("bit5", 11.8, ("catwalk0", WARM, &[0, 1, 2, 3, 4, 5], 7.0)),
    ("street0", 40.2, ("catsit0", WARM, &[1, 1, 1, 1, 2, 1, 1, 0, 0, 0, 0, 0, 2, 0], 2.6)),
];

/// The pictures of one kind.
#[derive(Clone)]
struct Look {
    dark: Cut,
    windows: Option<Cut>,
    /// The sign, or the poses of a sign that moves.
    signs: Vec<Cut>,
    light: Rgb,
    order: &'static [usize],
    pace: f32,
    cat: Option<(f32, usize)>,
    bass: bool,
}

struct Thing {
    x: f32,
    look: usize,
    /// Decides which part of the music it listens to and how it flickers.
    luck: f32,
    size: f32,
    flip: bool,
    on: bool,
    /// Seconds since the current reached it. Below zero it still has to wait.
    age: f32,
    light: f32,
}

struct Flyer {
    at: [f32; 2],
    speed: f32,
    car: Cut,
    size: f32,
}

struct Spark {
    at: [f32; 2],
    v: [f32; 2],
    age: f32,
    life: f32,
    rgb: Rgb,
}

pub struct Neon {
    looks: Vec<Look>,
    /// Where the looks of each quarter begin and end, and those of the small things.
    ranges: [(usize, usize); QUARTERS + 1],
    houses: Vec<Thing>,
    bits: Vec<Thing>,
    /// Which quarter comes first.
    first: usize,
    count: usize,
    car: Cut,
    walked: f32,
    speed: f32,
    tilt: Spring,
    bob: Spring,
    traffic: Vec<Flyer>,
    sparks: Vec<Spark>,
    /// The animal of light: how far it has got, and which one.
    giant: Option<(f32, &'static str)>,
    /// Too much current: everything shines brighter.
    surge: f32,
    last_head: f32,
    sheet: &'static Sheet,
    rng: Rng,
}

fn look(sheet: &Sheet, kind: Kind) -> Look {
    let (name, light, order, pace) = kind;
    let base = name.trim_end_matches(char::is_numeric);
    let signs = if order.len() > 1 { (0..).map_while(|i| sheet.find(&format!("{base}{i}s"))).collect() } else { sheet.find(&format!("{name}s")).into_iter().collect() };
    Look { dark: sheet.get(name), windows: sheet.find(&format!("{name}w")), signs, light, order, pace, cat: None, bass: name == "centre4" }
}

impl Neon {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let sheet = Sheet::neon();
        let mut rng = Rng::new(seed, 2);
        let mut looks = Vec::new();
        let mut ranges = [(0, 0); QUARTERS + 1];
        for (range, kinds) in ranges.iter_mut().zip(HOUSES.into_iter().chain([&BITS[..]])) {
            let from = looks.len();
            looks.extend(kinds.iter().map(|k| look(sheet, *k)));
            *range = (from, looks.len());
        }
        for (under, high, cat) in CATS {
            let all = HOUSES.into_iter().flatten().chain(&BITS);
            let at = all.into_iter().position(|k| k.0 == under).unwrap_or(0);
            looks.push(look(sheet, cat));
            looks[at].cat = Some((high, looks.len() - 1));
        }
        let car = sheet.get(["car", "car", "cab", "van"][rng.below(4)]);
        let mut me = Self {
            looks,
            ranges,
            houses: Vec::new(),
            bits: Vec::new(),
            first: rng.below(QUARTERS),
            count: rng.below(30),
            car,
            walked: 0.0,
            speed: 0.0,
            tilt: Spring::default(),
            bob: Spring::default(),
            traffic: Vec::new(),
            sparks: Vec::new(),
            giant: None,
            surge: 0.0,
            last_head: head,
            sheet,
            rng,
        };
        me.build(stage.w);
        for t in me.houses.iter_mut().chain(&mut me.bits) {
            if t.x < head {
                (t.on, t.age, t.light) = (true, 9.0, 1.0);
            }
        }
        me
    }

    fn quarter(&self, x: f32) -> usize {
        (self.first + ((x + self.walked + SIDE).max(0.0) / QUARTER) as usize) % QUARTERS
    }

    /// Fills the street up to its right end.
    fn build(&mut self, w: f32) {
        let end = w + SIDE + 30.0;
        loop {
            let from = self.houses.last().map_or(-SIDE - 10.0, |t| t.x + self.half(t));
            if from > end {
                break;
            }
            let q = self.quarter(from);
            let garden = q == 3;
            let (a, b) = self.ranges[q];
            self.count += 1;
            let look = a + self.count % (b - a);
            let size = if garden { self.rng.range(1.25, 1.75) } else { self.rng.range(0.84, 0.90) };
            let gap = match q {
                2 => self.rng.range(2.0, 13.0),
                3 => self.rng.range(-1.0, 9.0),
                _ => self.rng.range(-0.5, 3.0),
            };
            let mut t = self.thing(look, size);
            t.flip = garden && self.rng.chance(0.5);
            t.x = from + gap + self.half(&t);
            self.houses.push(t);
        }
        loop {
            let from = self.bits.last().map_or(-SIDE, |t| t.x);
            if from > end {
                break;
            }
            let (a, b) = self.ranges[QUARTERS];
            self.count += 1;
            // Only people stand in the garden.
            let kind = if self.quarter(from) == 3 { [2, 5, 9][self.count % 3] } else { self.count % (b - a) };
            let mut t = self.thing(a + kind, 0.92);
            t.flip = self.rng.chance(0.3) && self.looks[t.look].signs.is_empty();
            t.x = from + self.rng.range(26.0, 84.0);
            self.bits.push(t);
        }
    }

    fn thing(&mut self, look: usize, size: f32) -> Thing {
        Thing { x: 0.0, look, luck: self.rng.unit(), size, flip: false, on: false, age: 0.0, light: 0.0 }
    }

    fn half(&self, t: &Thing) -> f32 {
        self.looks[t.look].dark.wide() * 0.5 * t.size
    }

    /// The street scrolls by, and the current reaches one house after the other.
    fn street(&mut self, m: &Moment) {
        let way = self.speed * m.dt;
        self.walked += way;
        for t in self.houses.iter_mut().chain(&mut self.bits) {
            t.x -= way;
        }
        self.houses.retain(|t| t.x > -SIDE - 40.0);
        self.bits.retain(|t| t.x > -SIDE - 40.0);
        self.build(m.stage.w);

        for t in self.houses.iter_mut().chain(&mut self.bits) {
            let far = m.head - t.x;
            if !t.on && (far > 14.0 || (far > -4.0 && (m.audio.kick || m.audio.beat))) {
                // After a click the light runs along the street.
                (t.on, t.age) = (true, -(far.abs() - 14.0).max(0.0) / 800.0);
            } else if t.on && far < -12.0 {
                t.on = false;
            }
            t.age += m.dt;
            if !t.on {
                ease(&mut t.light, 0.0, 0.10, m.dt);
                continue;
            }
            // Old tubes need a few tries.
            let long = 0.35 + 0.5 * t.luck;
            let k = (t.age / long).clamp(0.0, 1.0);
            let try_ = hash((t.age * 14.0).floor() as i32 * 13 + (t.luck * 9e3) as i32);
            let before = t.light;
            t.light = if t.age < 0.0 { 0.0 } else if k >= 1.0 { 1.0 } else if try_ < k { 1.0 } else { 0.12 * k };
            if before < 0.2 && t.light > 0.9 && self.sparks.len() < 90 {
                let c = self.looks[t.look].light;
                let y = self.looks[t.look].dark.tall() * t.size * self.rng.range(0.4, 0.8);
                for _ in 0..3 {
                    let r = &mut self.rng;
                    self.sparks.push(Spark { at: [t.x + r.signed() * 8.0, y], v: [r.signed() * 34.0, r.range(-6.0, 40.0)], age: 0.0, life: r.range(0.3, 0.8), rgb: c });
                }
            }
        }
    }

    fn sky(&mut self, m: &Moment) {
        let (a, w) = (m.audio, m.stage.w);
        if self.traffic.len() < 5 && a.loud > 0.05 && self.rng.rate(0.16 + 0.5 * a.heat, m.dt) {
            let r = &mut self.rng;
            let speed = r.range(60.0, 130.0) * if r.chance(0.6) { 1.0 } else { -1.0 };
            let car = self.sheet.get(["car", "cab", "van", "car"][r.below(4)]);
            self.traffic.push(Flyer { at: [if speed > 0.0 { -40.0 } else { m.head }, r.range(26.0, 41.0)], speed, car, size: r.range(0.30, 0.46) });
        }
        for f in &mut self.traffic {
            f.at[0] += f.speed * (0.7 + 0.6 * a.loud) * m.dt;
        }
        let head = m.head;
        self.traffic.retain(|f| f.at[0] > -50.0 && f.at[0] < head + 2.0);
        for s in &mut self.sparks {
            s.age += m.dt;
            s.v[1] -= 150.0 * m.dt;
            s.at[0] += s.v[0] * m.dt;
            s.at[1] += s.v[1] * m.dt;
            if s.at[1] < CURB && s.v[1] < 0.0 {
                s.v[1] *= -0.4;
            }
        }
        self.sparks.retain(|s| s.age < s.life);
        if a.drop > 0.35 {
            self.surge = 1.0;
            if self.giant.is_none() {
                self.giant = Some((-60.0, if self.rng.chance(0.6) { "whale" } else { "manta" }));
            }
        }
        self.surge *= (-m.dt / 1.6).exp();
        if let Some((x, _)) = &mut self.giant {
            *x += (w / 6.0 + 40.0) * m.dt;
            if *x > w + 70.0 {
                self.giant = None;
            }
        }
    }

    /// How brightly a thing's sign shines now.
    fn sign(&self, t: &Thing, m: &Moment) -> f32 {
        let a = m.audio;
        let ear = if self.looks[t.look].bass { a.bass } else { a.band(t.luck) };
        // A few signs never stop flickering.
        let broken = t.luck < 0.07 && noise1(m.time * 9.0 + t.luck * 900.0) > 0.35;
        t.light * if broken { 0.3 } else { 0.48 + 0.42 * ear + 0.16 * a.pulse * a.loud + 0.35 * self.surge }
    }

    fn draw_thing(&self, t: &Thing, m: &Moment, out: &mut Vec<Sprite>) {
        let l = &self.looks[t.look];
        let y = CURB;
        let how = Stand { size: t.size, flip: t.flip, ..Stand::default() };
        let sign = self.sign(t, m);
        let window = t.light * (0.68 + 0.16 * m.audio.loud + 0.2 * self.surge);
        // In the light of the others one sees more of the walls.
        let wall = lerp(0.62, 0.90, t.light);
        out.push(l.dark.sprite(t.x, y, Stand { tint: [wall; 3], ..how }));
        let pose = l.order[(m.time * l.pace + t.luck * 40.0) as usize % l.order.len()];
        let lit = l.signs.get(pose).copied();
        let mut show = |cut: Cut, x: f32, y: f32, k: f32, mirror: bool| {
            if k < 0.01 {
                return;
            }
            out.push(cut.sprite(x, y, Stand { tint: [k; 3], solid: 0.0, ..how }));
            if mirror {
                let wet = Stand { tint: [k * 0.42; 3], solid: 0.0, up: 0.60, ..how };
                let strips = (cut.tall() * t.size / 5.0).ceil().clamp(1.0, 9.0) as usize;
                out.extend(cut.mirrored(x, y - 1.0, wet, strips, |d| 0.9 * noise1(d * 0.55 + m.time * 2.2 + t.luck * 30.0) * (-d * 0.10).min(1.5)));
            }
        };
        if let Some(w) = l.windows {
            show(w, t.x, y, window, true);
        }
        if let Some(s) = lit {
            show(s, t.x, y, sign, true);
        }
        if let Some((high, cat)) = l.cat {
            let c = &self.looks[cat];
            let pose = c.order[(m.time * c.pace + t.luck * 40.0) as usize % c.order.len()];
            let (x, y) = (t.x + if high > 20.0 { 5.0 } else { 0.0 }, y + high * t.size);
            let size = if high > 20.0 { 0.62 } else { 0.78 };
            out.push(self.sheet.get(if c.signs.len() == 3 { "catsit0" } else { "catwalk0" }).sprite(x, y, Stand { size, tint: [0.7 * (1.0 - t.light); 3], solid: 1.0 - t.light, ..Stand::default() }));
            out.push(c.signs[pose].sprite(x, y, Stand { size, tint: [sign * 1.1; 3], solid: 0.0, ..Stand::default() }));
        }
    }
}

impl Scene for Neon {
    fn step(&mut self, m: &Moment) {
        let a = m.audio;
        let pace = if a.loud < 0.02 { 0.0 } else { 14.0 + 40.0 * a.loud * (0.55 + 0.45 * a.heat) + 60.0 * self.surge };
        let before = self.speed;
        ease(&mut self.speed, pace, 0.45, m.dt);
        // The nose goes up when it gets faster, and every kick shakes the car a little.
        let push = ((self.speed - before) / m.dt.max(1e-3) * 0.0016).clamp(-0.09, 0.09);
        self.tilt.step(push, 2.2, 0.5, m.dt);
        if a.kick {
            self.bob.v += 14.0 * a.bass;
        }
        self.bob.step(0.5 * noise1(m.time * 0.9), 2.4, 0.35, m.dt);
        if (m.head - self.last_head).abs() > 30.0 {
            self.surge = self.surge.max(0.5);
        }
        self.last_head = m.head;
        self.street(m);
        self.sky(m);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let (a, w) = (m.audio, m.stage.w);
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            *cell = [a.band((i as f32 + 0.5) / ROW_LEN as f32), 0.0, 0.0, 0.0];
        }
        // The light every place of the street gets.
        let step = w / ROW_LEN as f32;
        let mut light = [[0.0f32; 3]; ROW_LEN];
        for t in self.houses.iter().chain(&self.bits) {
            let k = self.sign(t, m) * if t.size < 1.0 { 0.85 } else { 0.55 };
            if k < 0.02 {
                continue;
            }
            let c = self.looks[t.look].light;
            let wide = 9.0 + 0.32 * self.half(t);
            let (from, to) = ((t.x - 3.0 * wide) / step, (t.x + 3.0 * wide) / step);
            for (i, cell) in light.iter_mut().enumerate().take(to.max(0.0) as usize).skip(from.max(0.0) as usize) {
                let d = ((i as f32 + 0.5) * step - t.x) / wide;
                let g = k * (-d * d).exp();
                for (v, c) in cell.iter_mut().zip(c) {
                    *v += g * c;
                }
            }
        }
        for (cell, c) in pic.row_mut(1).iter_mut().zip(light) {
            *cell = [c[0], c[1], c[2], 0.0];
        }
        pic.knobs[0] = [CURB, self.walked, self.surge, LANE];
        pic.knobs[1] = [m.head - 13.0, self.bob.x, 0.0, 0.0];

        let out = &mut pic.front;
        for t in &self.houses {
            self.draw_thing(t, m, out);
        }
        if let Some((x, who)) = self.giant {
            let y = 27.0 + 4.0 * (x * 0.018).sin();
            let k = smoothstep(-60.0, 20.0, x) * smoothstep(w + 60.0, w - 20.0, x);
            let frame = (m.time * if who == "whale" { 3.4 } else { 5.0 }) as usize % 8;
            out.push(Sprite::glow(x, y, 60.0, scale_rgb(if who == "whale" { [0.05, 0.13, 0.32] } else { [0.19, 0.07, 0.27] }, k)));
            out.push(self.sheet.get(&format!("{who}{frame}")).sprite(x, y, Stand { tint: [k * (0.95 + 0.4 * a.pulse); 3], solid: 0.55 * k, turn: 0.10 * (x * 0.018).cos(), ..Stand::default() }));
        }
        for f in &self.traffic {
            let k = smoothstep(m.head, m.head - 34.0, f.at[0]) * smoothstep(-40.0, 0.0, f.at[0]);
            let back = f.speed.signum();
            let y = f.at[1] + 2.0 * noise1(f.at[0] * 0.02);
            let long = 26.0 + 0.24 * f.speed.abs();
            out.push(Sprite::along(Shape::Streak, [f.at[0] - back * (8.0 + long), y + 1.6], [f.at[0] - back * 5.0, y + 1.6], 0.75, scale_rgb(RED, 0.9 * k), 0.0));
            out.push(f.car.sprite(f.at[0], y, Stand { size: f.size, flip: f.speed < 0.0, tint: [k * 1.25; 3], solid: k, ..Stand::default() }));
            out.push(Sprite::glow(f.at[0] + back * 6.5, y + 1.6, 5.0, scale_rgb([1.0, 0.95, 0.85], 0.55 * k)));
        }
        for t in &self.bits {
            self.draw_thing(t, m, out);
        }

        // Head lights fall onto the road and into the rain ahead.
        let (x, y) = (m.head, LANE + 0.8 + self.bob.x * 0.5);
        for (k, wide, long) in [(0.34, 5.5, 74.0), (0.5, 2.6, 46.0)] {
            out.push(Sprite::along(Shape::Beam, [x + 17.0, y + 2.6], [x + 17.0 + long, y + 0.8], wide, scale_rgb([0.86, 0.92, 1.0], k), 0.0).with(0.7 + 0.3 * a.pulse, 0.0));
        }
        out.push(Sprite::along(Shape::Glow, [x - 19.0, y - 1.0], [x + 19.0, y - 1.0], 5.0, scale_rgb(CYAN, 0.42 + 0.35 * a.bass), 0.0));
        out.push(self.car.sprite(x, y, Stand { turn: self.tilt.x, tint: [1.28; 3], ..Stand::default() }));
        out.push(Sprite::glow(x + 16.5, y + 4.4, 7.0 + 3.0 * a.pulse, [0.62, 0.68, 0.76]));
        out.push(Sprite::glow(x - 16.5, y + 4.8, 7.0, scale_rgb(RED, 0.6 + 0.3 * a.pulse)));
        for s in &self.sparks {
            let k = 1.0 - s.age / s.life;
            out.push(Sprite::along(Shape::Streak, [s.at[0] - s.v[0] * 0.03, s.at[1] - s.v[1] * 0.03], s.at, 0.55, scale_rgb(s.rgb, k), 0.0));
        }
    }
}
