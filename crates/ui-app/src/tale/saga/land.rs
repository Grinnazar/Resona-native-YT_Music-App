//! The road from the village to the top of the mountain: one long strip of paper earth. It is cut
//! only a little ahead of him, and everything on it folds up when he comes near.

use std::collections::VecDeque;
use std::sync::Arc;

use egui::vec2;

use super::air::{Hue, Hues, Scheme, screen};
use super::film::{Film, Place, Quat, Tone, v3};
use super::fx::Cuts;
use super::paper::{Desk, Line, Model, Paint, Stuff, teeth};
use super::props::{self, Kit};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{Rgb, Rng, Spring, ease, lerp, noise1, smoothstep};

/// Kinds of country he comes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Site {
    Village,
    Field,
    Forest,
    River,
    Shore,
    Burnt,
    Battlefield,
    Graves,
    Foothills,
    Cave,
    Cliffs,
    Snow,
    Ash,
    Ruins,
    Summit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

/// A stretch of country.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Country {
    pub site: Site,
    pub season: Season,
    pub scheme: Scheme,
    /// How steep the road is.
    pub slope: f32,
}

/// Distance between two measured points of the road.
const STEP: f32 = 0.5;
/// Length of one strip of earth.
const STRIP: usize = 16;
/// Nobody is more than this far behind.
const BEHIND: f32 = 34.0;
/// Height of the roof of a cave above the road.
pub const ROOF: f32 = 4.4;

/// Something that stands beside the road and folds up.
pub struct Prop {
    pub item: Arc<props::Item>,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub size: f32,
    pub flip: bool,
    /// 0 flat on the ground, 1 upright.
    pub fold: Spring,
    pub up: bool,
    pub seed: f32,
    /// Comes up from below, or down from above, instead of folding.
    pub rises: bool,
    /// Leans to one side, like rails on a slope.
    pub lean: f32,
}

struct Strip {
    x: f32,
    y: f32,
    sheets: Vec<(Arc<Model>, f32)>,
}

/// A hill behind the road, cut from one sheet.
struct Hill {
    x: f32,
    y: f32,
    z: f32,
    half: f32,
    model: Arc<Model>,
    rise: Spring,
    up: bool,
}

/// A bridge: feet stand on it, not on the ground far below.
#[derive(Debug, Clone, Copy)]
pub struct Deck {
    pub from: f32,
    pub to: f32,
    pub y: [f32; 2],
    /// How far it hangs down in the middle.
    pub sag: f32,
    /// It fell apart: nothing can lie on it any more. Only the camera and those who leap over still follow it.
    pub broken: bool,
}

pub struct Land {
    /// Heights of the road, and the number of the first one.
    line: VecDeque<f32>,
    first: i64,
    slope: f32,
    pub country: Country,
    kit: Arc<Kit>,
    strips: VecDeque<Strip>,
    hills: Vec<Hill>,
    pub props: Vec<Prop>,
    /// Up to where props and hills were placed.
    next: [f32; 8],
    /// Even ground until here.
    level: f32,
    /// Nothing may stand on the road side here.
    clear: Vec<(f32, f32)>,
    salt: f32,
    /// How far ahead things have already unfolded.
    pub open: f32,
    pub decks: Vec<Deck>,
    /// Places where the ground suddenly is higher or lower, and by how much.
    jumps: VecDeque<(f32, f32)>,
    /// The next strip is the first one of another country.
    fresh: bool,
    /// Lakes: the shore behind them goes on as if they were not there.
    lakes: Vec<(f32, f32)>,
    /// Steep walls in the road.
    cliffs: Vec<f32>,
}

pub fn paint(hues: &Hues, h: Hue) -> Paint {
    Paint::new(screen(hues[h]))
}

pub fn color(hues: &Hues, h: Hue) -> Rgb {
    screen(hues[h])
}

impl Land {
    pub fn new(rng: &mut Rng, country: Country, from: f32) -> Self {
        let hues = country.scheme.hues();
        let first = (from / STEP) as i64;
        let mut line = VecDeque::new();
        line.push_back(0.0);
        let x = first as f32 * STEP;
        Self {
            line,
            first,
            slope: country.slope,
            country,
            kit: Arc::new(props::kit(&country, &hues, rng)),
            strips: VecDeque::new(),
            hills: Vec::new(),
            props: Vec::new(),
            next: [x; 8],
            level: x,
            clear: Vec::new(),
            salt: rng.range(0.0, 900.0),
            open: from - 60.0,
            decks: Vec::new(),
            jumps: VecDeque::new(),
            fresh: false,
            lakes: Vec::new(),
            cliffs: Vec::new(),
        }
    }

    /// The end of the earth that is already cut.
    pub fn end(&self) -> f32 {
        (self.first + self.line.len() as i64 - 1) as f32 * STEP
    }

    pub fn start(&self) -> f32 {
        self.first as f32 * STEP
    }

    /// Height of the road, or of the bridge that leads on.
    pub fn y(&self, x: f32) -> f32 {
        for d in &self.decks {
            if x > d.from && x < d.to {
                let u = (x - d.from) / (d.to - d.from);
                return lerp(d.y[0], d.y[1], u) - d.sag * 4.0 * u * (1.0 - u);
            }
        }
        self.ground(x)
    }

    /// Where something that falls down comes to rest.
    pub fn floor(&self, x: f32) -> f32 {
        if self.decks.iter().any(|d| d.broken && x > d.from && x < d.to) { self.ground(x) } else { self.y(x) }
    }

    /// Height of the earth itself.
    pub fn ground(&self, x: f32) -> f32 {
        let s = x / STEP - self.first as f32;
        let last = self.line.len() - 1;
        if s <= 0.0 {
            return self.line[0];
        }
        let i = (s as usize).min(last);
        lerp(self.line[i], self.line[(i + 1).min(last)], (s - i as f32).clamp(0.0, 1.0))
    }

    /// How steep it is around here, as a slope.
    pub fn tilt(&self, x: f32) -> f32 {
        (self.y(x + 0.6) - self.y(x - 0.6)) / 1.2
    }

    /// From the end of the earth on the country is another one.
    pub fn enter(&mut self, rng: &mut Rng, country: Country) {
        if country != self.country {
            self.fresh = true;
            self.country = country;
            self.kit = Arc::new(props::kit(&country, &country.scheme.hues(), rng));
        }
    }

    /// Where the next place that somebody asks for would begin.
    pub fn free(&self) -> f32 {
        self.end().max(self.level) + 3.0
    }

    /// From `x` on, where no earth is yet, the ground is this much higher.
    pub fn jump(&mut self, x: f32, by: f32) {
        self.jumps.push_back((x, by));
    }

    /// A wall that has to be climbed.
    pub fn cliff(&mut self, x: f32, high: f32) {
        self.jump(x, high);
        self.cliffs.push(x);
    }

    /// Between two places, where no earth is yet, the ground lies deeper and is full of water.
    pub fn lake(&mut self, from: f32, to: f32, deep: f32) {
        self.jump(from, -deep);
        self.jump(to, deep);
        self.lakes.push((from, to));
    }

    /// Height of the shore behind the road.
    fn shore(&self, x: f32) -> f32 {
        let lake = self.lakes.iter().find(|l| x > l.0 - 1.0 && x < l.1 + 0.6);
        self.y(lake.map_or(x, |l| l.0 - 1.0).min(self.end()))
    }

    /// Where the foot of something wide is: at the lower end of a wall, or it would hang in the air.
    fn foot(&self, x: f32, half: f32) -> f32 {
        self.cliffs.iter().find(|c| (x - **c).abs() < half + 0.5).map_or(self.shore(x), |c| self.shore(x).min(self.shore(c - 1.2)))
    }

    /// Nothing may stand beside the road between two places.
    pub fn sweep(&mut self, from: f32, to: f32) {
        self.clear.push((from, to));
    }

    /// Cuts even ground, `long` metres of it, at the end of the earth, and says where its middle is.
    /// With `bare` nothing grows there.
    pub fn site(&mut self, rng: &mut Rng, long: f32, bare: bool) -> f32 {
        let from = self.free();
        self.level = from + long;
        if bare {
            self.clear.push((from, from + long));
        }
        self.cut(rng, from + long + 4.0);
        from + long * 0.5
    }

    /// Cuts the earth up to `to`.
    pub fn cut(&mut self, rng: &mut Rng, to: f32) {
        while self.end() < to {
            self.strip(rng);
        }
    }

    fn strip(&mut self, rng: &mut Rng) {
        let x0 = self.end();
        let y0 = self.line[self.line.len() - 1];
        let mut knots = vec![vec2(0.0, 0.0)];
        for i in 1..=STRIP {
            let x = x0 + i as f32 * STEP;
            let even = x < self.level;
            let goal = if even { 0.0 } else { self.country.slope };
            ease(&mut self.slope, goal, 1.6, STEP);
            let rough = if even { 0.0 } else { 0.05 + 0.22 * self.country.slope.abs().min(0.6) };
            let mut y = self.line[self.line.len() - 1] + (self.slope + rough * noise1(x * 0.9 + self.salt)) * STEP;
            while self.jumps.front().is_some_and(|j| j.0 <= x) {
                y += self.jumps.pop_front().map_or(0.0, |j| j.1);
            }
            self.line.push_back(y);
            knots.push(vec2(i as f32 * STEP, y - y0));
        }
        let hues = self.country.scheme.hues();
        // Heights of the earth that is there already, on the last metres before this strip.
        let before: Vec<f32> = (1..=6).map(|i| self.ground(x0 - i as f32 * STEP) - y0).collect();
        let over = std::mem::take(&mut self.fresh).then_some(&before[..]);
        let sheets = earth(rng, &knots, over, &self.country, &hues);
        self.strips.push_back(Strip { x: x0, y: y0, sheets });
        let end = self.end();
        self.furnish(rng, end, &hues);
    }

    fn is_clear(&self, x: f32, half: f32) -> bool {
        self.clear.iter().all(|c| x + half < c.0 || x - half > c.1)
    }

    /// Hills and props up to `end`.
    fn furnish(&mut self, rng: &mut Rng, end: f32, hues: &Hues) {
        let kit = Arc::clone(&self.kit);
        for (row, z) in [(0, -9.4f32), (1, -7.3), (2, -5.2)] {
            let wall = &kit.wall[row];
            while self.next[row] < end && !wall.is_empty() {
                let item = pick(rng, wall);
                let half = item.half * item.size;
                let x = self.next[row] + half * 0.92;
                self.next[row] = x + half * 0.92;
                let (y, flip) = (self.foot(x, half) - item.sink, rng.chance(0.5));
                self.props.push(Prop { x, y, z: z - rng.range(0.0, 0.5), size: item.size, item, flip, fold: Spring::default(), up: false, seed: rng.unit(), rises: true, lean: 0.0 });
            }
            while self.next[row] < end {
                let w = rng.range(8.0, 13.0);
                let x = self.next[row] + w * 0.36;
                let y = self.foot(x, w * 0.6);
                let model = hill(rng, w, row, &self.country, &kit, hues, self.tilt(x.min(end)).clamp(-0.7, 0.7));
                self.hills.push(Hill { x, y, z: z - rng.range(0.0, 0.8), half: w * 0.6, model: Arc::new(model), rise: Spring::default(), up: false });
                self.next[row] += w * rng.range(0.44, 0.62);
            }
        }
        // Close behind the road, on both sides of it, and in front of everything.
        for (row, list, z) in [(3, &kit.near, (-4.2, -2.7)), (4, &kit.side, (-2.4, -1.5)), (5, &kit.front, (2.3, 3.2))] {
            while self.next[row] < end {
                if list.is_empty() {
                    self.next[row] = end;
                    break;
                }
                let item = pick(rng, list);
                let size = rng.range(0.82, 1.18) * item.size;
                let half = item.half * size;
                let x = self.next[row] + half;
                self.next[row] = x + half * rng.range(0.75, 1.1) + item.gap * rng.range(0.4, 1.6);
                // Big things stand further back, a site needs its middle for those who act there.
                if row != 5 && !self.is_clear(x, half * 0.8) {
                    continue;
                }
                // On top of a wall nothing stands in front of the road: from below one would see it hang there.
                if self.cliffs.iter().any(|c| x > c - half - 1.6 && x < c + half + if row == 5 { 12.0 } else { 1.0 }) {
                    continue;
                }
                let y = self.y(x.min(end)) - item.sink;
                self.props.push(Prop { item, x, y, z: rng.range(z.0, z.1), size, flip: rng.chance(0.5), fold: Spring::default(), up: false, seed: rng.unit(), rises: false, lean: 0.0 });
            }
        }
        // The roof of a cave, and what hangs down from above.
        while self.next[6] < end && !kit.roof.is_empty() {
            let item = pick(rng, &kit.roof);
            let half = item.half * item.size;
            let x = self.next[6] + half * 0.92;
            self.next[6] = x + half * 0.92;
            let y = self.brim(x, end) + ROOF;
            for z in [-2.95, 1.35] {
                self.props.push(Prop { x: x + if z < 0.0 { half * 0.7 } else { 0.0 }, y: y + if z < 0.0 { 0.35 } else { 0.0 }, z: z + rng.range(-0.1, 0.1), size: item.size, item: Arc::clone(&item), flip: rng.chance(0.5), fold: Spring::default(), up: false, seed: rng.unit(), rises: true, lean: 0.0 });
            }
        }
        while self.next[7] < end && !kit.above.is_empty() {
            let item = pick(rng, &kit.above);
            let size = item.size * rng.range(0.85, 1.15);
            let half = item.half * size;
            let x = self.next[7] + half;
            self.next[7] = x + half + item.gap * rng.range(0.4, 1.6);
            // Whoever climbs a wall looks down on what hangs over the road in front of it.
            if self.cliffs.iter().any(|c| x > c - 18.0 && x < c + 3.0) {
                continue;
            }
            let y = self.brim(x, end) + ROOF + 0.6;
            self.props.push(Prop { item, x, y, z: rng.range(1.5, 2.6), size, flip: rng.chance(0.5), fold: Spring::default(), up: false, seed: rng.unit(), rises: true, lean: 0.0 });
        }
        for n in &mut self.next[6..] {
            *n = n.max(end - 2.0);
        }
    }

    /// The height from which things hang down: over a gorge that of its brim and not that of its bottom.
    fn brim(&self, x: f32, end: f32) -> f32 {
        let here = self.y(x.min(end));
        let beside = self.y(x - 8.0).max(self.y((x + 8.0).min(end)));
        if beside - here > 4.5 { beside } else { here }
    }

    /// Puts something in a place of its own.
    pub fn stand(&mut self, item: Arc<props::Item>, x: f32, z: f32, size: f32, flip: bool) {
        let y = self.y(x) - item.sink;
        self.props.push(Prop { item, x, y, z, size, flip, fold: Spring::default(), up: false, seed: (x * 0.37).fract().abs(), rises: false, lean: 0.0 });
    }

    /// The same at a height of its own, for example far below a bridge.
    #[allow(clippy::too_many_arguments)]
    pub fn stand_at(&mut self, item: Arc<props::Item>, x: f32, y: f32, z: f32, size: f32, flip: bool, lean: f32) {
        self.props.push(Prop { item, x, y, z, size, flip, fold: Spring::default(), up: false, seed: (x * 0.37).fract().abs(), rises: false, lean });
    }

    /// The same for something that was always there and does not unfold.
    pub fn fix_at(&mut self, item: Arc<props::Item>, x: f32, y: f32, z: f32, size: f32) {
        self.stand_at(item, x, y, z, size, false, 0.0);
        if let Some(p) = self.props.last_mut() {
            (p.up, p.fold.x) = (true, 1.0);
        }
    }

    /// `here`: where the hero is. `sees`: the left and right end of what the camera shows.
    pub fn step(&mut self, rng: &mut Rng, dt: f32, audio: &BarAudio, here: f32, sees: [f32; 2]) {
        self.cut(rng, sees[1].max(here) + 26.0);
        // Everything folds up in a wave that hurries ahead of him, in the beat.
        let goal = (here + 7.5).max(sees[0] + (sees[1] - sees[0]) * 0.80);
        let pace = if self.open < goal - 14.0 { 70.0 } else { 9.0 };
        self.open = (self.open + pace * dt).min(goal + if audio.kick { 2.5 } else { 0.0 }).max(self.open);
        for p in &mut self.props {
            // Walls and roofs are never seen half done: they stand before he can look at them.
            let early = if p.rises { p.item.half * p.size + 6.0 + 0.6 * (-p.z).max(0.0) } else { 0.0 };
            if !p.up && p.x - early < self.open {
                p.up = true;
                p.fold.v = 1.5;
            }
            p.fold.step(f32::from(u8::from(p.up)), 1.7 / p.size.max(0.4).sqrt(), 0.36, dt);
        }
        for h in &mut self.hills {
            h.up |= h.x - h.half < self.open + 6.0;
            h.rise.step(f32::from(u8::from(h.up)), 0.9, 0.55, dt);
        }
        let gone = here.min(sees[0]) - BEHIND;
        while self.line.len() > STRIP + 1 && self.start() + (STRIP as f32) * STEP < gone {
            self.line.drain(..STRIP);
            self.first += STRIP as i64;
        }
        while self.strips.front().is_some_and(|s| s.x + (STRIP as f32) * STEP < gone) {
            self.strips.pop_front();
        }
        self.hills.retain(|h| h.x + h.half > gone);
        self.props.retain(|p| p.x + p.item.half * p.size > gone);
        self.clear.retain(|c| c.1 > gone);
        self.decks.retain(|d| d.to > gone);
        self.lakes.retain(|l| l.1 > gone);
        self.cliffs.retain(|c| *c > gone);
    }

    pub fn draw(&self, film: &mut Film, audio: &BarAudio, hues: &Hues, cuts: &Cuts) {
        let q = Quat::default();
        for s in &self.strips {
            let tone = Tone { seed: (s.x * 0.0137).fract().abs(), bend: 0.05, ..Tone::default() };
            for (m, z) in &s.sheets {
                film.put(m, &Place::new(v3(s.x, s.y, *z), q, 1.0), &tone);
            }
        }
        for h in &self.hills {
            let y = h.y - (1.0 - h.rise.x) * 7.0;
            film.put(&h.model, &Place::new(v3(h.x, y, h.z), q, 1.0), &Tone { fibre: 0.62, bend: 0.10, seed: (h.x * 0.061).fract().abs(), ..Tone::default() });
        }
        for p in &self.props {
            let up = p.fold.x;
            if up < 0.01 {
                continue;
            }
            let place = p.place(film.time, audio);
            draw_item(film, &p.item, &place, p.seed, up, audio, hues, cuts);
        }
    }
}

impl Prop {
    fn place(&self, time: f32, audio: &BarAudio) -> Place {
        let up = self.fold.x;
        let flip = if self.flip { -1.0 } else { 1.0 };
        let bob = self.item.bob * (time * 1.1 + self.x * 0.7).sin();
        if self.rises {
            let from = if self.item.sink < 0.0 || self.z > 1.0 || self.y > 4.0 && self.z > -3.0 { 7.0 } else { -7.0 };
            return Place::stretched(v3(self.x, self.y + (1.0 - up) * from + bob, self.z), Quat::default(), v3(self.size * flip, self.size, self.size));
        }
        // Hinged at the ground: it lies on its back and is pulled up.
        let q = Quat::about(v3(1.0, 0.0, 0.0), (up - 1.0) * 1.5);
        let k = self.size * smoothstep(0.0, 0.25, up).max(0.05);
        let beat = 1.0 + 0.030 * self.item.hop * audio.pulse;
        let place = Place::stretched(v3(self.x, self.y + bob, self.z), q, v3(k * flip, k * beat, self.size));
        if self.lean == 0.0 { place } else { place * Place::new(v3(0.0, 0.0, 0.0), Quat::about(v3(0.0, 0.0, 1.0), self.lean), 1.0) }
    }
}

/// Draws a thing with everything that moves, burns and shines on it. `up`: how far it is unfolded.
#[allow(clippy::too_many_arguments)]
pub fn draw_item(film: &mut Film, item: &props::Item, place: &Place, seed: f32, up: f32, audio: &BarAudio, hues: &Hues, cuts: &Cuts) {
    let tone = Tone { bend: item.bend, seed, glow: 0.85 + 0.35 * audio.loud + 0.35 * audio.pulse, ..Tone::default() };
    film.put(&item.model, place, &tone);
    for t in &item.turns {
        let a = film.time * t.pace + seed * 6.0;
        let on = *place * Place::new(v3(t.at.x, t.at.y, t.z), Quat::about(v3(0.0, 0.0, 1.0), a), 1.0);
        film.put(&t.model, &on, &tone);
    }
    let up = up.clamp(0.0, 1.0);
    if let Some(l) = &item.lamp {
        let flick = 0.80 + 0.20 * noise1(film.time * 9.0 + seed * 90.0) + 0.45 * audio.bass;
        film.light(place.point(v3(l.at.x, l.at.y, 0.8)), l.reach, l.color.map(|c| c * flick * up));
    }
    let size = place.0[1][1].abs().max(place.0[0][0].abs());
    for (i, (at, high)) in item.fires.iter().enumerate() {
        let p = place.point(v3(at.x, at.y, 0.12));
        if film.shows(p, 2.0) && up > 0.3 {
            cuts.fire(film, hues, p, high * size * up, seed + i as f32 * 0.37, audio);
        }
    }
    for (i, (at, much)) in item.smoke.iter().enumerate() {
        let p = place.point(v3(at.x, at.y, -0.1));
        if film.shows(p, 2.0) && up > 0.8 {
            cuts.smoke(film, hues, p, much * size, seed + i as f32 * 0.29);
        }
    }
}

fn pick(rng: &mut Rng, list: &[Arc<props::Item>]) -> Arc<props::Item> {
    let all: f32 = list.iter().map(|i| i.often).sum();
    let mut at = rng.unit() * all;
    for i in list {
        at -= i.often;
        if at <= 0.0 {
            return Arc::clone(i);
        }
    }
    Arc::clone(&list[list.len() - 1])
}

/// The road and the earth under it, for the heights `knots`. Where a country begins its torn end lies
/// on top of the one before; `over` holds the heights there, going back step by step.
fn earth(rng: &mut Rng, knots: &[egui::Vec2], over: Option<&[f32]>, c: &Country, hues: &Hues) -> Vec<(Arc<Model>, f32)> {
    let long = STRIP as f32 * STEP;
    let rock = matches!(c.site, Site::Cliffs | Site::Ash | Site::Cave | Site::Ruins | Site::Summit);
    let snow = (c.season == Season::Winter || c.site == Site::Snow) && !matches!(c.site, Site::Cave | Site::Ash);
    let white = Paint::new([0.93, 0.95, 0.98]).edge([1.0; 3]);
    let turf = if snow { white } else { paint(hues, Hue::Turf) };
    let mut out = Vec::new();
    let high = |x: f32| over.map_or(0.0, |l| {
        let s = (-x / STEP).clamp(0.0, l.len() as f32 - 0.01);
        let (i, t) = (s as usize, s.fract());
        let at = |i: usize| if i == 0 { 0.0 } else { l[(i - 1).min(l.len() - 1)] };
        lerp(at(i), at(i + 1), t)
    });
    let mut top = Desk::new(0.02);
    top.floor(knots, -2.5, 1.02, turf.of(if rock { Stuff::Crumpled } else { Stuff::Rough }).shade(-0.06));
    let trail: Line = knots.iter().map(|p| *p + vec2(0.0, 0.012)).collect();
    let road = paint(hues, Hue::Road);
    let road = if snow { Paint::new(crate::progress_bar::scene::rng::mix_rgb(road.top, white.top, 0.55)).of(Stuff::Rough) } else { road.of(Stuff::Strips) };
    top.floor(&trail, -1.35, 0.42, road);
    if over.is_some() {
        top.fringe(|x| high(x) + 0.016, -2.5, 1.02, 2.2, turf.of(if rock { Stuff::Crumpled } else { Stuff::Rough }).shade(-0.06), rng);
        top.fringe(|x| high(x) + 0.028, -1.35, 0.42, 2.8, road, rng);
    }
    out.push((top.done(), 0.0));
    // Sheets of a new country begin further to the left and lie in front of the old ones.
    let (first, front) = if over.is_some() { (4, 0.05) } else { (0, 0.0) };
    let way: Line = (1..=first).rev().map(|i| vec2(-(i as f32) * STEP, high(-(i as f32) * STEP))).chain(knots.iter().copied()).collect();
    let along = |by: f32, wild: f32, salt: f32| -> Line { way.iter().map(|p| *p + vec2(0.0, by + wild * noise1(p.x * 0.7 + salt))).collect() };
    let band = |rng: &mut Rng, up: Line, down: Line, size: f32, deep: f32, low: f32| -> Line {
        // Teeth on the upper edge, and hanging ones on the lower one.
        let mut line = teeth_open(&down, size, -low, rng);
        let mut upper = teeth_open(&up, size, deep, rng);
        upper.reverse();
        line.extend(upper);
        if over.is_some() {
            // Down along the torn end.
            let (a, b) = (up[0], down[0]);
            let n = ((a.y - b.y).abs() / 0.24).clamp(2.0, 16.0) as usize;
            for k in 1..n {
                let t = k as f32 / n as f32;
                line.push(a + (b - a) * t + vec2(if k % 2 == 1 { rng.range(0.35, 1.15) } else { rng.range(-0.25, 0.15) }, 0.0));
            }
        }
        line
    };
    let (size, deep) = if snow { (0.9, 0.05) } else if rock { (0.55, 0.16) } else { (0.14, 0.17) };
    // Grass, snow or stones along the front of the road.
    let mut lip = Desk::new(0.018).sway(0.0, 0.5);
    lip.endless = true;
    let low = if snow { 0.25 } else if rock { 0.3 } else { 0.13 };
    let line = band(rng, along(0.05, 0.05, 3.0), along(-0.34, 0.14, 40.0), size, deep, low);
    lip.lay(&line, 0.0, turf.of(if rock { Stuff::Crumpled } else { Stuff::Rough }));
    if !rock {
        let line = band(rng, along(-0.02, 0.05, 9.0), along(-0.20, 0.10, 70.0), size * 1.3, deep * 0.8, low * 0.8);
        lip.lay(&line, 0.12, turf.shade(if snow { 0.10 } else { 0.14 }).of(Stuff::Rough));
    }
    out.push((lip.done(), 1.02 + front));
    // Layers of earth, each further to the front, with things that were lost long ago.
    let salt = rng.range(0.0, 90.0);
    for (i, (h, from, to, z)) in [(Hue::Earth0, -0.10, -1.9, 0.98), (Hue::Earth1, -1.02, -3.2, 1.42), (Hue::Earth2, -1.95, -9.0, 1.92)].into_iter().enumerate() {
        let mut d = Desk::new(0.02);
        d.endless = true;
        let up = along(from, 0.30, salt + i as f32 * 31.0);
        let down: Line = way.iter().map(|p| *p + vec2(0.0, to)).collect();
        let line = band(rng, up, down, if i == 0 { 0.8 } else { 1.1 }, 0.20, 0.0);
        d.lay(&line, 0.0, paint(hues, h).of(if i == 1 { Stuff::Strips } else { Stuff::Crumpled }));
        for _ in 0..2 {
            let x = rng.range(0.6, long - 0.6);
            let y = knots[(x / STEP) as usize].y + from - rng.range(0.35, 0.75);
            props::buried(&mut d, rng, vec2(x, y), hues, h);
        }
        out.push((d.done(), z + front));
    }
    // What grows behind the road.
    let mut back = Desk::new(0.018).sway(0.0, 1.2);
    back.endless = true;
    let (size, deep) = if snow { (1.3, 0.10) } else if rock { (0.9, 0.34) } else { (0.20, 0.34) };
    let down: Line = way.iter().map(|p| *p - vec2(0.0, 0.9)).collect();
    let line = band(rng, along(0.16, 0.16, 17.0), down, size, deep, 0.0);
    back.lay(&line, 0.0, turf.shade(-0.18).of(if rock { Stuff::Crumpled } else { Stuff::Rough }));
    out.push((back.done(), -2.45 + front));
    out
}

/// Teeth on one side of a line with two ends; positive `deep` points to the left of the way.
fn teeth_open(l: &[egui::Vec2], size: f32, deep: f32, rng: &mut Rng) -> Line {
    if deep == 0.0 {
        return l.to_vec();
    }
    let closed = teeth(l, size, -deep, 0.0, rng);
    // The last edge closes the line; its teeth are not wanted.
    let last = l[l.len() - 1];
    let end = closed.iter().rposition(|p| (*p - last).length() < 1e-4).unwrap_or(closed.len() - 1);
    closed[..=end].to_vec()
}

/// A hill behind the road with what grows on it, cut from one sheet.
fn hill(rng: &mut Rng, w: f32, row: usize, c: &Country, kit: &Kit, hues: &Hues, tilt: f32) -> Model {
    let mut d = Desk::new(0.03).sway(1.0, 6.0);
    let steep = c.slope.abs();
    let high = [3.7, 2.5, 1.45][row] * rng.range(0.75, 1.3) * (1.0 + steep * 1.2);
    let hue = [Hue::Hill0, Hue::Hill1, Hue::Hill2][row];
    let rock = matches!(c.site, Site::Cliffs | Site::Ash | Site::Ruins | Site::Summit | Site::Foothills);
    let salt = rng.range(0.0, 900.0);
    let sharp = if rock { 0.55 } else { 0.10 };
    let n = 22;
    let crest: Line = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let x = lerp(w * 0.62, -w * 0.62, t);
            let arch = (t * std::f32::consts::PI).sin().max(0.0).powf(0.7);
            let bump = noise1(x * 0.35 + salt) * 0.5 + noise1(x * 1.1 + salt) * 0.2 * (1.0 + sharp * 2.0) + if i % 2 == 0 { sharp * 0.3 } else { -sharp * 0.3 };
            vec2(x, high * arch * (0.85 + 0.35 * bump) + x * tilt - 0.4)
        })
        .collect();
    // What stands on the crest is glued behind the hill, so that its feet are covered.
    if !kit.hill.is_empty() {
        let mut t = rng.range(0.10, 0.25);
        while t < 0.9 {
            let item = pick(rng, &kit.hill);
            let i = ((t * n as f32) as usize).min(n - 1);
            let p = crest[i];
            let k = item.size * rng.range(0.75, 1.15) * [0.62, 0.78, 0.95][row];
            let flip = if rng.chance(0.5) { -1.0 } else { 1.0 };
            d.glue(&item.model, super::paper::lay(p.x, p.y - 0.12 - item.sink).wide(k * flip, k).z(-0.05 - 0.02 * (i % 3) as f32));
            t += (item.half * 2.0 * k + item.gap * rng.range(0.2, 1.0)) / (w * 1.24);
        }
    }
    let line = super::paper::hang(crest.clone(), -9.0 - w * tilt.abs());
    let stuff = if rock { Stuff::Crumpled } else { Stuff::Rough };
    let base = paint(hues, hue);
    d.lay(&line, 0.0, Paint { low: super::paper::shade(base.low, -0.35), ..base }.of(stuff));
    // One or two folds in the hill.
    for i in 0..2 {
        let k = 0.72 - 0.26 * i as f32;
        let shift = rng.signed() * w * 0.16;
        let inner: Line = crest.iter().map(|p| vec2(p.x * k + shift, p.y * k - 0.35 - 0.2 * i as f32 + p.x * tilt * (1.0 - k) + 0.12 * noise1(p.x * 2.0 + salt))).collect();
        let line = super::paper::hang(inner, -9.0 - w * tilt.abs());
        d.lay(&line, 0.14 * (i + 1) as f32, base.shade(if i == 0 { 0.07 } else { -0.10 }).of(stuff));
    }
    d.model()
}
