//! A night in the graveyard, told with goth music: a girl with a lantern opens the cemetery gate,
//! wakes the lost souls on her way and leads them through the dark until the sun comes up. What
//! she lights stays lit, what grows behind her keeps growing, and with every chapter another
//! window of the church begins to shine. See `solid.rs` for the look of it.

pub mod acts;
pub mod beasts;
pub mod bits;
pub mod callers;
pub mod cam;
pub mod drape;
pub mod figure;
pub mod nave;
pub mod leviathan;
pub mod ossuary;
pub mod party;
pub mod raven;
pub mod shapes;
pub mod skins;
pub mod sky;
pub mod solid;
pub mod works;
pub mod yard;

use std::collections::VecDeque;

use egui::vec2;

use raven::Mate;
use super::canvas::{bayer, dim, ink, mix_ink, shine, tone, Canvas, Grain, Ink};
use super::script::Cast;
use super::{Frame, Tick};
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep, Rng, Spring};
use acts::{Act, Kind};
use beasts::{Bat, Cat, Crow, Rope, Soul, SOUL};
use bits::{Bits, Kind as Bit};
use callers::Callers;
use cam::{Cam, Take};
use figure::{Body, Extra, Who};
use ossuary::Pal;
use sky::{Look, Sky};
use solid::{crush, v3, Lamp, Mesh, Painter, Place, Turn, V3};
use yard::{Breeze, Floor, Kit, Set, Thing, What, EMBER, WAX};

/// How the freed souls move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Flock {
    /// One after the other behind the girl.
    Train,
    /// Around a place: middle, radius.
    Ring(V3, f32),
    /// In a spiral that rises: middle, radius, height.
    Spiral(V3, f32, f32),
    /// In the benches of the church, the first row at this depth.
    Seats(f32),
    /// On the edge of a wheel: middle, radius, and how far it has turned.
    Wheel(V3, f32, f32),
    /// Like the tail of a comet behind something fast.
    Wake(V3),
}

/// A little light somebody left on a grave. It waits for the night in which it may burn.
pub struct Glim {
    pub at: V3,
    look: f32,
    hue: usize,
    lit: f32,
}

/// Red, amber, white and blue glass.
const GLASS: [[f32; 3]; 4] = [[1.0, 0.34, 0.36], [1.0, 0.66, 0.26], [1.0, 0.92, 0.74], [0.50, 0.78, 1.0]];

fn glims(rng: &mut Rng, set: &Set) -> Vec<Glim> {
    let mut out = Vec::new();
    for t in &set.things {
        let (n, front, wide, up) = match t.what {
            What::Celtic | What::Obelisk | What::Angel(_) => (4, 0.62, 0.50, 0.0),
            What::Cross | What::Stone(_) => (3, 0.42, 0.42, 0.0),
            What::Tomb => (6, 0.0, 0.42, 0.75),
            What::Crypt => (6, 1.9, 1.4, 0.0),
            _ => continue,
        };
        for _ in 0..n {
            if rng.chance(0.72) {
                let off = v3(rng.signed() * wide, 0.0, if up > 0.0 { rng.signed() * 0.95 } else { -front - 0.25 * rng.unit() });
                let at = t.at + Turn::yaw(t.turn.z.x.atan2(t.turn.z.z)).of(off) + V3::UP * up;
                out.push(Glim { at, look: rng.unit(), hue: rng.below(9).min(5) % 4, lit: 0.0 });
            }
        }
    }
    out
}

/// Everything all chapters share.
pub struct World {
    pub h: f32,
    /// Pixels between the middle of the picture and the middle of the free space beside it.
    pub shift: f32,
    pub rng: Rng,
    pub time: f32,
    pub kit: Kit,
    lantern: Mesh,
    pumpkin_mesh: Mesh,
    pub look: Look,
    turn: (Look, Look, f32, f32),
    pub sky: Sky,
    pub set: Set,
    home: Option<Set>,
    /// Stones that made room for a chapter.
    pub cleared: Vec<Thing>,
    pub callers: Callers,
    /// People who stand around: no shot begins right behind one of them. Place and size.
    pub crowd: Vec<(V3, f32)>,
    pub girl: Body,
    /// Nobody sees her in some shots.
    pub girl_here: bool,
    /// How much of her is still there, 1 = all.
    pub girl_solid: f32,
    rope: Rope,
    /// Brightness of the lantern, and a flash on top of it.
    pub lamp: f32,
    pub flare: f32,
    /// The lantern has become a pumpkin.
    pub pumpkin: bool,
    pub cat: Cat,
    pub cat_here: bool,
    /// A small skull that hops along since it has heard her sing.
    pub pal: Option<Pal>,
    /// Where it wants to go when it does not simply follow her.
    pub pal_to: Option<V3>,
    /// Height of the floor around her.
    pub floor: f32,
    /// A small raven that sits on her shoulder since she flew with the big one.
    pub perch: Option<Mate>,
    pub souls: Vec<Soul>,
    pub flock: Flock,
    trail: VecDeque<V3>,
    pub crows: Vec<Crow>,
    pub bats: Vec<Bat>,
    pub bits: Bits,
    pub cam: Cam,
    pub wind: V3,
    pub gust: f32,
    jerk: f32,
    /// Fog that swallows the picture between two chapters.
    pub veil: f32,
    /// Seconds since the fog began to come in, and the number of the chapter it hides.
    wipe: Option<f32>,
    chapter: i32,
    pub closing: bool,
    /// Overlays: white flash, sudden darkness.
    pub white: f32,
    pub dark: f32,
    pub rain: f32,
    wet: f32,
    bands: [f32; 32],
    breath: f32,
    pub loud: f32,
    pub pulse: f32,
    /// How many windows of the church shine: never fewer than before.
    pub windows: f32,
    pub glow_up: f32,
    /// Wings of the gate, in radians.
    pub gate: [Spring; 2],
    pub gate_open: f32,
    /// Lamp posts up to this depth burn.
    pub posts: f32,
    /// Those behind this depth have gone out.
    pub posts_from: f32,
    posts_now: f32,
    /// Flowers that grew where she walked.
    pub flowers: Vec<(V3, f32, f32)>,
    pub grows: bool,
    last_flower: V3,
    hidden: f32,
    pub glims: Vec<Glim>,
    /// Everybody she met tonight; they come to say goodbye.
    pub met: Vec<Who>,
    /// How much of the last chapter is over.
    pub dawn: f32,
    /// Wave of fire that lights them: where it began and how far it has come.
    pub wave: Option<(V3, f32)>,
    /// The clock on the church runs again: 0 = dark, 1 = its dial shines.
    pub clock: f32,
    /// The time it shows. It stood still at a quarter to twelve and will be six when the song ends.
    pub hours: f32,
}

impl World {
    fn new(seed: f32, frame: Frame) -> Self {
        let mut rng = Rng::new(seed, 0x607C);
        let (w, h) = (frame.w as f32, frame.h as f32);
        let kit = Kit::new(&mut rng);
        let set = Set::yard(&mut rng);
        let glims = glims(&mut rng, &set);
        let at = v3(0.0, 0.0, -11.0);
        Self {
            h,
            shift: (w + frame.gap) * 0.25,
            time: rng.range(0.0, 300.0),
            kit,
            lantern: shapes::lantern(),
            pumpkin_mesh: shapes::pumpkin(),
            look: sky::TEAL,
            turn: (sky::TEAL, sky::TEAL, 1.0, 1.0),
            sky: Sky::new(&mut rng),
            set,
            home: None,
            cleared: Vec::new(),
            callers: Callers::default(),
            crowd: Vec::new(),
            girl: Body::new(Who::Girl, at, 0.0),
            girl_here: true,
            girl_solid: 1.0,
            rope: Rope::new(2, DROP, at),
            lamp: 1.0,
            flare: 0.0,
            pumpkin: false,
            cat: Cat::new(v3(0.5, 0.0, -1.6), std::f32::consts::PI),
            cat_here: true,
            pal: None,
            pal_to: None,
            floor: 0.0,
            perch: None,
            souls: Vec::new(),
            flock: Flock::Train,
            trail: VecDeque::new(),
            crows: Vec::new(),
            bats: Vec::new(),
            bits: Bits::default(),
            cam: Cam::new(rng.unit()),
            wind: v3(0.8, 0.0, 0.2),
            gust: 0.0,
            jerk: 0.0,
            veil: 1.0,
            wipe: None,
            chapter: rng.below(90) as i32,
            closing: false,
            white: 0.0,
            dark: 0.0,
            rain: 0.0,
            wet: 0.0,
            bands: [0.0; 32],
            breath: 0.4,
            loud: 0.5,
            pulse: 0.0,
            windows: 0.0,
            glow_up: 0.0,
            gate: [Spring::default(); 2],
            gate_open: 0.0,
            posts: -90.0,
            posts_from: -900.0,
            posts_now: -90.0,
            flowers: Vec::new(),
            grows: true,
            last_flower: at,
            hidden: 0.0,
            glims,
            met: Vec::new(),
            dawn: 0.0,
            wave: None,
            clock: 0.0,
            hours: -0.25,
            rng,
        }
    }

    pub fn turn_to(&mut self, look: Look, secs: f32) {
        self.turn = (self.look, look, 0.0, secs.max(0.05));
    }

    /// Loudness of one of the frequency bands; every thing listens to its own.
    pub fn level(&self, i: usize) -> f32 {
        self.bands[i * 7 % 32]
    }

    /// Goes to another place; the graveyard waits as she left it.
    pub fn enter(&mut self, set: Set) {
        let old = std::mem::replace(&mut self.set, set);
        if old.home && self.home.is_none() {
            self.home = Some(old);
        }
        self.floor = 0.0;
        self.crows.clear();
        self.bats.clear();
        self.trail.clear();
    }

    pub fn go_home(&mut self) {
        self.floor = 0.0;
        if let Some(home) = self.home.take() {
            self.set = home;
            self.trail.clear();
            self.crows.clear();
            self.bats.clear();
        }
    }

    /// The yard, wherever we are right now.
    pub fn yard(&mut self) -> &mut Set {
        self.home.as_mut().unwrap_or(&mut self.set)
    }

    pub fn meet(&mut self, who: Who) {
        if !self.met.contains(&who) {
            self.met.push(who);
        }
    }

    /// She got something that she keeps until the end of the song.
    pub fn wear(&mut self, what: Extra) {
        if !self.girl.worn.contains(&what) {
            self.girl.worn.push(what);
        }
    }

    /// Everything within this circle makes room; [`Self::refill`] brings it back.
    pub fn make_room(&mut self, mid: V3, r: f32) {
        self.refill();
        let far = |t: &Thing| (t.at - mid).flat().len() - 0.8 * t.what.bulk().0;
        let low = |t: &Thing| matches!(t.what, What::Tuft(_));
        self.cleared = self.set.things.iter().copied().filter(|t| far(t) < r && !low(t)).collect();
        self.set.things.retain(|t| far(t) >= r || low(t) && far(t) > r * 0.85);
    }

    /// The scythe stays in the ground, and roses climb up on it.
    pub fn plant_scythe(&mut self, at: V3, size: f32) {
        let turn = Turn::yaw(0.5).then(&Turn::roll(0.16)).then(&Turn::roll(std::f32::consts::PI));
        self.yard().things.push(Thing { what: What::Scythe, at: at + V3::UP * (0.92 * size), turn, size, look: 0.5 });
        for i in 0..14 {
            let a = i as f32 * 2.4;
            let r = 0.12 + 0.10 * (i as f32).sqrt() * size * 0.5;
            let look = self.rng.unit();
            self.flowers.push((at + v3(a.sin() * r, 0.0, a.cos() * r), 0.0, look));
        }
    }

    /// All stone angels of the graveyard open their wings.
    pub fn wake_angels(&mut self) {
        for t in self.cleared.iter_mut() {
            if let What::Angel(k) = &mut t.what {
                *k = 1;
            }
        }
        for t in &mut self.yard().things {
            if let What::Angel(k) = &mut t.what {
                *k = 1;
            }
        }
    }

    pub fn refill(&mut self) {
        let back = std::mem::take(&mut self.cleared);
        self.yard().things.extend(back);
    }

    /// Places the girl, her cat and the souls.
    pub fn arrive(&mut self, at: V3, yaw: f32) {
        self.girl.place(at, yaw);
        self.rope = Rope::new(2, DROP, self.girl.palm(1));
        let r = self.girl.right();
        self.cat.place(at + r * 0.8 - self.girl.front() * 0.5, yaw);
        if let Some(p) = &mut self.pal {
            p.place(at - r * 0.8 - self.girl.front() * 0.8, yaw);
        }
        self.trail.clear();
        self.flock = Flock::Train;
        for (i, s) in self.souls.iter_mut().enumerate() {
            s.at = at - v3(yaw.sin(), 0.0, yaw.cos()) * (1.0 + 0.55 * i as f32) + V3::UP * 1.6;
            s.vel = V3::ZERO;
        }
        self.last_flower = at;
    }

    /// Does the lamp post at this depth burn?
    fn burns(&self, z: f32) -> bool {
        z < self.posts_now && z > self.posts_from
    }

    pub fn lantern_at(&self) -> V3 {
        self.rope.p[1]
    }

    pub fn lightning(&mut self) {
        let yaw = self.cam.eye().yaw + self.rng.signed() * 0.7;
        self.sky.strike(&mut self.rng, yaw);
        self.cam.shake = self.cam.shake.max(0.5);
        self.gust = 1.0;
    }

    /// A soul leaves its grave and joins the others.
    pub fn free(&mut self, at: V3, hue: Ink) {
        if self.souls.len() < 26 {
            let look = self.rng.unit();
            self.souls.push(Soul::new(at, look, hue));
        }
        let n = 14;
        self.bits.burst(&mut self.rng, Bit::Mote, at, 1.2, n, 2.0, |_| hue);
    }

    pub fn window(&mut self, more: f32) {
        self.windows = (self.windows + more).min(self.kit.windows.len() as f32);
    }

    pub fn bat_cloud(&mut self, at: V3, n: usize) {
        for _ in 0..n {
            if self.bats.len() < 60 {
                let r = &mut self.rng;
                let v = v3(r.signed() * 4.0, r.range(0.5, 3.0), r.range(-3.0, 0.5));
                let p = at + v3(r.signed(), r.signed(), r.signed()) * 0.8;
                self.bats.push(Bat::new(p, v, r));
            }
        }
    }

    /// Films the girl with shots from a list, a new one every `least` seconds or so.
    pub fn film(&mut self, t: &Tick, list: &[Take], least: f32) {
        let (at, yaw) = (self.girl.at, self.girl.yaw);
        self.cam.ahead = self.girl.vel.flat() * 2.5;
        self.film_at(t, at, yaw, list, least);
        self.cam.ahead = V3::ZERO;
    }

    /// Turn of a shot that shows the moon in the free third beside somebody who stands on `side`
    /// and looks along `yaw`.
    pub fn moonward(&self, yaw: f32, side: f32, zoom: f32) -> f32 {
        self.sky.moon[0] + (2.0 * self.shift / (self.h * zoom)).atan() * side - yaw
    }

    /// Direction from a camera at `eye`, which looks at `to`, into the free third of the picture.
    pub fn free_side(&self, eye: V3, to: V3, side: f32, zoom: f32) -> f32 {
        let d = to - eye;
        d.x.atan2(d.z) - (2.0 * self.shift / (self.h * zoom)).atan() * side
    }

    /// Place of a point in pixels from the middle of the picture, and how far away it is.
    pub fn on_screen(&self, at: V3) -> Option<(f32, f32, f32)> {
        let eye = self.cam.eye();
        let v = eye.turn().back(at - eye.at);
        let f = self.h * eye.zoom;
        (v.z > 0.5).then(|| (eye.side * self.shift + f * v.x / v.z, -f * v.y / v.z, v.z))
    }

    /// Is a point in the third of the picture in which nobody stands?
    pub fn in_free_third(&self, at: V3) -> bool {
        self.on_screen(at).is_some_and(|(x, _, _)| (x + self.cam.side.signum() * self.shift).abs() < 0.34 * self.shift)
    }

    /// The same around any other place.
    pub fn film_at(&mut self, t: &Tick, at: V3, yaw: f32, list: &[Take], least: f32) {
        // Something came between: a look from elsewhere.
        self.hidden = if self.clear(self.cam.at, self.cam.to) { 0.0 } else { self.hidden + t.dt };
        if self.cam.due(t.audio, least) || self.hidden > 0.5 && self.cam.age > 0.8 {
            self.hidden = 0.0;
            self.shoot(list, at, yaw);
        }
        self.cam.follow(t.dt, at, yaw);
    }

    /// The next shot from a list, from a place with a clear view.
    pub fn shoot(&mut self, list: &[Take], at: V3, yaw: f32) {
        let Self { cam, rng, set, crowd, gate, h, shift, .. } = self;
        // The subject changes sides with every shot, so this is where the next free third will be.
        let beside = (2.0 * *shift / (*h * cam::WIDE)).atan() * cam.side;
        cam.next(rng, list, at, yaw, |a, b| {
            let d = b - a;
            set.clear(a, b) && apart(crowd, a, b) && !(set.home && barred(gate, a, b)) && set.open(a, d.x.atan2(d.z) + beside)
        });
    }

    /// Nothing big stands between two places.
    pub fn clear(&self, a: V3, b: V3) -> bool {
        self.set.clear(a, b) && apart(&self.crowd, a, b) && !(self.set.home && barred(&self.gate, a, b))
    }

    /// How far a soul has to move so that it does not float in front of her.
    fn aside(&self, at: V3) -> V3 {
        let mut push = V3::ZERO;
        for (body, size) in [(self.girl.bones.head.at + V3::UP * 0.06, 0.22), (self.girl.bones.chest.at, 0.20)] {
            let line = body - self.cam.at;
            let along = (at - self.cam.at).dot(line) / line.dot(line).max(0.01);
            if (0.1..1.02).contains(&along) {
                let off = at + push - (self.cam.at + line * along);
                let room = 0.34 + size * along;
                let d = off.len();
                if d < room {
                    let way = if d > 0.02 { off * (1.0 / d) } else { V3::UP };
                    push += way * (room - d);
                }
            }
        }
        push
    }

    /// Skulls do not swim.
    fn pal_here(&self) -> Option<&Pal> {
        self.pal.as_ref().filter(|_| self.set.floor != Floor::Lake)
    }

    /// The cat trots along beside her.
    pub fn heel(&mut self, dt: f32) {
        let side = if noise1(self.time * 0.08) > 0.0 { 1.0 } else { -1.0 };
        let to = self.girl.at + self.girl.right() * (0.62 * side) + self.girl.front() * (0.25 + 0.4 * noise1(self.time * 0.13 + 30.0));
        let far = (to - self.cat.at).flat().len();
        if self.cat.mood == beasts::Purr::Walk && far > 0.14 || far > 0.7 {
            self.cat.walk_to(to, 0.7 + far * 0.9, dt);
        } else if !self.cat.leaps() && self.cat.mood == beasts::Purr::Walk {
            self.cat.walk_to(to, 0.5, dt);
        }
    }

    fn step(&mut self, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.time += dt;
        self.turn.2 += dt / self.turn.3;
        let k = self.turn.2.clamp(0.0, 1.0);
        self.look = Look::blend(&self.turn.0, &self.turn.1, k * k * (3.0 - 2.0 * k));
        for (b, v) in self.bands.iter_mut().zip(a.bands) {
            ease(b, v, if v > *b { 0.03 } else { 0.14 }, dt);
        }
        sky::breathe(&mut self.breath, (0.35 + 0.65 * a.loud) * (0.55 + 0.45 * a.rms.min(1.0)), dt);
        self.loud = a.loud;
        self.pulse = a.pulse;
        if a.kick || a.beat {
            self.gust = self.gust.max(0.35 + 0.3 * a.bass);
        }
        if a.snare {
            self.jerk = 1.0;
        }
        if a.drop > 0.0 {
            self.gust = 1.0;
            self.cam.shake = self.cam.shake.max(0.6);
        }
        self.gust *= (-dt / 0.9).exp();
        self.jerk *= (-dt / 0.22).exp();
        self.flare *= (-dt / 0.35).exp();
        self.white *= (-dt / 0.12).exp();
        self.dark *= (-dt / 0.07).exp();
        if let Some(s) = &mut self.wipe {
            *s += dt;
        }
        ease(&mut self.veil, f32::from(u8::from(self.closing)), if self.closing { 0.18 } else { 0.55 }, dt);
        ease(&mut self.wet, self.rain, 1.2, dt);
        self.sky.wind = 1.0 + 4.0 * self.gust;
        self.sky.breath = self.breath;
        self.sky.step(dt);
        self.cam.step(dt, a);
        let blow = self.wind * (1.0 + 0.6 * noise1(self.time * 0.5)) * (1.0 + 2.2 * self.gust);

        // An endless road: what is left behind comes again far ahead.
        if let Some(long) = self.set.again {
            let here = self.girl.at.z;
            for g in &mut self.set.things {
                g.at.z += long * ((here - g.at.z) / long).round();
            }
        }
        self.girl.sings = true;
        self.girl.step(dt, a, blow);
        if self.girl.worn.contains(&Extra::Wings) {
            // They beat with the music, only a little.
            let to = (0.34 + 0.30 * self.pulse + 0.5 * self.gust).min(1.0);
            ease(&mut self.girl.wings, to, 0.10, dt);
        }
        let hand = self.girl.palm(1);
        let swing = v3(noise1(self.time * 1.9), 0.0, noise1(self.time * 1.6 + 9.0)) * (0.6 + 2.0 * self.gust);
        self.rope.step(dt, hand, v3(0.0, -9.8, 0.0) + swing + blow * 0.3, 0.0, |_| V3::ZERO);
        self.cat.step(dt, a);
        if let Some(c) = &mut self.perch {
            let at = self.girl.bones.chest.of(Mate::SEAT);
            c.step(dt, a, at, self.girl.yaw, a.drop > 0.0 || self.white > 0.4);
        }
        if let Some(mut p) = self.pal.take() {
            let speed = self.girl.vel.flat().len();
            let (f, r) = (self.girl.front(), self.girl.right());
            // Behind her while she walks, beside her when she stands.
            let k = smoothstep(0.3, 1.0, speed);
            let goal = (self.girl.at + f * lerp(0.35, -1.0, k) - r * lerp(0.85, 0.35, k)).flat() + V3::UP * self.floor;
            let goal = self.pal_to.unwrap_or(goal);
            if (goal - p.at).flat().len() > 7.0 {
                p.place(goal, self.girl.yaw);
            }
            if p.step(dt, a, goal, self.girl.eyes()) {
                let at = p.at + V3::UP * 0.05;
                self.bits.burst(&mut self.rng, Bit::Puff, at, 0.4, 2, 0.6, |_| ink(120, 116, 124));
            }
            self.pal = Some(p);
        }

        if self.clock > 0.0 {
            let rest = t.chapters.last().map_or(0.0, |c| c.to - t.pos).max(1.0);
            self.hours += (6.0 - self.hours) * (dt / rest).min(1.0);
        }

        // The souls remember the way she took.
        let here = self.girl.at;
        if self.trail.front().is_none_or(|p| (*p - here).len() > 0.15) {
            self.trail.push_front(here);
            self.trail.truncate(140);
        }
        let n = self.souls.len();
        for i in 0..n {
            let look = self.souls[i].look;
            let goal = match self.flock {
                Flock::Train => {
                    let back = 0.9 + 0.52 * i as f32;
                    let step = (back / 0.15) as usize;
                    let p = self.trail.get(step).copied().unwrap_or_else(|| {
                        let last = self.trail.back().copied().unwrap_or(here);
                        last - self.girl.front() * (back - 0.15 * self.trail.len() as f32).max(0.0)
                    });
                    let side = v3((i as f32 * 2.4 + self.time * 0.5).sin(), 0.0, (i as f32 * 2.4 + self.time * 0.5).cos()) * 0.42;
                    p + side + V3::UP * (1.25 + 0.75 * look)
                }
                Flock::Ring(mid, r) => {
                    let ang = i as f32 / n as f32 * std::f32::consts::TAU + self.time * 0.45;
                    mid + v3(ang.sin() * r, 0.35 * (ang * 2.0 + self.time).sin(), ang.cos() * r)
                }
                Flock::Seats(z) => {
                    let row = (i / 4) as f32;
                    v3([-2.35, 2.35, -1.55, 1.55][i % 4], 1.12, z - 1.7 * row)
                }
                Flock::Wheel(mid, r, turn) => {
                    let ang = i as f32 / n as f32 * std::f32::consts::TAU + turn;
                    mid + v3(ang.sin() * r, ang.cos() * r, 0.0)
                }
                Flock::Wake(at) => {
                    let (k, ang) = (i as f32, i as f32 * 2.4 + self.time * 0.9);
                    at + v3(ang.sin() * (0.9 + 0.10 * k), 0.5 + 0.7 * ang.cos(), -3.2 - 0.75 * k)
                }
                Flock::Spiral(mid, r, high) => {
                    let k = (i as f32 / n as f32 + self.time * 0.12).fract();
                    let ang = k * 14.0 + self.time * 1.1;
                    mid + v3(ang.sin() * r * (1.0 - 0.6 * k), high * k, ang.cos() * r * (1.0 - 0.6 * k))
                }
            };
            self.souls[i].step(dt, self.time, goal, a);
            let k = if self.cam.age < 0.05 { 1.0 } else { 1.0 - (-dt / 0.10).exp() };
            let aside = self.aside(self.souls[i].at);
            self.souls[i].at += aside * k;
        }
        for c in &mut self.crows {
            c.step(dt, self.time);
        }
        self.crows.retain(|c| c.at.y < 15.0);
        let time = self.time;
        self.bats.retain_mut(|b| b.step(dt, time));
        self.bits.step(dt, blow, self.time);

        for c in &mut self.set.candles {
            let draft = (self.gust - 0.7).max(0.0) * 0.8;
            ease(&mut c.burn, if c.lit { 1.0 - draft } else { 0.0 }, if c.lit { 0.10 + 0.3 * c.look } else { 0.2 }, dt);
        }
        for (i, g) in self.gate.iter_mut().enumerate() {
            let to = self.gate_open * [1.0, 0.94][i] + 0.012 * self.gust * noise1(self.time * 5.0 + i as f32 * 9.0);
            g.step(to, 0.75, 0.32, dt);
        }
        if self.posts_now < self.posts {
            self.posts_now = (self.posts_now + dt * 26.0).min(self.posts);
        }
        self.glow_up *= (-dt / 0.8).exp();
        if let Some((mid, r)) = &mut self.wave {
            *r = (*r + dt * (4.0 + 9.0 * a.loud)).min(140.0);
            let (mid, r) = (*mid, *r);
            for g in &mut self.glims {
                if (g.at - mid).flat().len() < r {
                    ease(&mut g.lit, 1.0, 0.25 + 0.5 * g.look, dt);
                }
            }
        }
        // Roses grow in her footsteps.
        for f in &mut self.flowers {
            f.1 = (f.1 + dt * 0.8).min(1.0);
        }
        if self.grows && self.set.home && (here - self.last_flower).len() > 0.9 {
            self.last_flower = here;
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let at = self.set.path.at(here.z) + v3(side * self.rng.range(1.15, 1.9), 0.0, self.rng.signed() * 0.5);
            let look = self.rng.unit();
            if self.flowers.len() < 160 {
                self.flowers.push((at, 0.0, look));
            }
        }
    }

    fn lights(&self, out: &mut Vec<Lamp>) {
        let power = self.lamp * (0.90 + 0.35 * self.pulse + 1.6 * self.flare + 0.10 * noise1(self.time * 7.0));
        let hue = if self.pumpkin { [1.0, 0.50, 0.16] } else { WAX };
        if self.girl_here {
            out.push(Lamp { at: self.lantern_at(), reach: 4.4 + 1.2 * self.pulse + 6.0 * self.flare, color: hue.map(|v| v * power) });
        }
        if let Some(pal) = self.pal_here() {
            out.push(pal.lamp(self.level(5)));
        }
        // Whatever burns closest to the point the camera looks at.
        let mid = self.cam.to;
        let mut near: Vec<(f32, Lamp)> = Vec::new();
        for (i, c) in self.set.candles.iter().enumerate() {
            let d = (c.at - mid).len();
            if c.burn > 0.05 && d < 11.0 {
                near.push((d, Kit::candle_lamp(c, self.level(i))));
            }
        }
        for (i, s) in self.souls.iter().enumerate() {
            if i % 3 == 0 {
                let c = [f32::from(s.hue[0]) / 255.0, f32::from(s.hue[1]) / 255.0, f32::from(s.hue[2]) / 255.0];
                near.push(((s.at - mid).len() + 1.0, Lamp { at: s.at, reach: 2.4, color: c.map(|v| v * (0.35 + 0.35 * self.level(i))) }));
            }
        }
        for t in &self.set.things {
            if t.what == What::Post && self.burns(t.at.z) {
                let at = t.at + V3::UP * 2.9;
                let d = (at - mid).len();
                if d < 14.0 {
                    near.push((d - 1.5, Lamp { at, reach: 5.5, color: WAX.map(|v| v * (0.7 + 0.3 * self.level((t.look * 31.0) as usize))) }));
                }
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.extend(near.into_iter().take(9).map(|n| n.1));
    }

    /// Everything with a surface.
    fn solids(&self, p: &mut Painter, act: &dyn Act) {
        let b = Breeze { time: self.time, lean: 0.35 + 1.4 * self.gust, jerk: self.jerk };
        let focus = self.cam.to;
        let eye = p.eye.at;
        for t in &self.set.things {
            // Nothing may stand between the camera and the one it films.
            let (wide, tall) = t.what.bulk();
            let near = (t.at - eye).flat().len();
            if what_is_small(t.what) && near < 1.1 {
                continue;
            }
            if wide > 0.0 {
                if near < wide + 0.75 && eye.y < tall + 0.4 {
                    continue;
                }
                let d = (focus - eye).flat();
                let k = (t.at - eye).flat().dot(d) / d.dot(d).max(0.01);
                if (0.0..0.93).contains(&k) {
                    let off = ((t.at - eye).flat() - d * k).len();
                    let line = eye.y + (focus.y - eye.y) * k;
                    if line < tall + 0.3 {
                        p.solid = smoothstep(wide * 0.6 + 0.1, wide + 0.45, off).max(0.12);
                    }
                }
            }
            if t.what == What::Post {
                p.glow = if self.burns(t.at.z) { 0.8 + 0.4 * self.level((t.look * 31.0) as usize) } else { 0.10 };
            }
            let lens = p.near;
            if matches!(t.what, What::Tree(_)) {
                p.near = 1.5;
            }
            self.kit.draw_thing(p, t, &b);
            p.near = lens;
            p.glow = 1.0;
            p.solid = 1.0;
        }
        if self.set.home {
            for (side, open) in [-1.0f32, 1.0].into_iter().zip(&self.gate) {
                let mut at = wing(side, open);
                at.size.x = -side;
                p.mirrored = side > 0.0;
                p.mesh(&self.kit.wing, &at, &self.kit.skins);
                p.mirrored = false;
            }
        }
        if let Some(at) = self.set.church {
            let far = p.air.far;
            p.fogged(far * 2.6);
            let lit = self.windows;
            let up = 0.8 * self.glow_up;
            let hour = [0.10 + self.clock * (0.85 + 0.35 * self.pulse), self.hours];
            self.kit.draw_church(p, at, lit, &|i| self.level(i + 2) + up, 0.35 + 0.6 * lit.min(1.0), hour);
            p.fogged(far);
        }
        let draft = self.wind.x * (0.3 + 2.0 * self.gust);
        for (i, c) in self.set.candles.iter().enumerate() {
            if p.sees(c.at, 0.5) && p.view(c.at).z < p.air.far * 2.2 {
                self.kit.draw_candles(p, c, self.level(i), self.time, draft);
            }
        }
        for (at, age, look) in self.flowers.iter().filter(|_| self.set.home) {
            let i = 5 + usize::from(*look > 0.5);
            p.card(&self.kit.tufts[i], *at, (0.42 + 0.3 * look) * age, *look > 0.75, true);
        }
        if self.set.home && self.wave.is_some() {
            let tint = p.tint;
            for (i, g) in self.glims.iter().enumerate() {
                if g.lit > 0.05 && p.sees(g.at, 0.2) {
                    let f = ((self.time * 8.0 + g.look * 50.0) as usize) % 3;
                    let k = g.lit * (0.72 + 0.5 * self.level(i));
                    p.tint = GLASS[g.hue].map(|v| v * k);
                    p.card(&self.kit.glims[f], g.at, 0.21 + 0.07 * g.look, false, false);
                }
            }
            p.tint = tint;
        }
        if self.girl_here {
            p.solid = self.girl_solid;
            p.tint = [1.28; 3];
            self.girl.draw(p, &self.kit.skins);
            p.tint = [1.0; 3];
            let hand = self.rope.p[0];
            let up = (hand - self.rope.p[1]).unit();
            let ring = hand - up * CHAIN;
            let side = self.girl.right();
            let turn = Turn::look(side.cross(up).unit(), up);
            if self.pumpkin {
                p.glow = 0.8 + 0.5 * self.pulse + self.flare;
                let at = Place::sized(ring - up * 0.10, Turn::yaw(self.girl.yaw).then(&Turn::roll(0.4 * up.dot(side))), 0.80);
                p.mesh(&self.pumpkin_mesh, &at, &self.kit.skins);
            } else {
                p.glow = 0.75 + 0.5 * self.pulse + self.flare;
                p.mesh(&self.lantern, &Place::sized(ring, turn, 1.12), &self.kit.skins);
            }
            p.glow = 1.0;
            p.thread(hand, ring, ink(30, 28, 36));
            p.solid = 1.0;
            if let Some(c) = &self.perch {
                c.draw(p, &self.kit);
            }
        }
        if self.cat_here {
            self.cat.draw(p, &self.kit.skins);
        }
        if let Some(pal) = self.pal_here() {
            pal.draw(p, &self.kit, self.level(5));
        }
        for c in &self.crows {
            c.draw(p, &self.kit, self.time);
        }
        for b in &self.bats {
            b.draw(p, &self.kit);
        }
        if !p.below {
            self.callers.draw(p, self);
        }
        act.draw(p, self);
    }

    fn shine(&self, p: &mut Painter, act: &dyn Act) {
        for (i, s) in self.souls.iter().enumerate() {
            s.draw(p, &self.kit, self.time, self.level(i * 3 + 1));
        }
        act.shine(p, self);
        self.callers.shine(p, self);
        for (i, c) in self.set.candles.iter().enumerate() {
            if c.burn > 0.05 && p.sees(c.at, 0.8) {
                let l = self.level(i);
                p.halo(c.at + V3::UP * 0.28, 0.55 + 0.35 * l, EMBER, c.burn * (0.28 + 0.34 * l));
            }
        }
        if self.set.home && self.wave.is_some() {
            for (i, g) in self.glims.iter().enumerate() {
                if g.lit > 0.05 && p.sees(g.at, 0.3) && p.view(g.at).z < 24.0 {
                    let l = self.level(i);
                    let c = GLASS[g.hue].map(|v| (v * 255.0) as u8);
                    p.halo(g.at + V3::UP * 0.10, 0.42 + 0.30 * l, shine(c[0], c[1], c[2]), g.lit * (0.34 + 0.36 * l));
                }
            }
        }
        for t in &self.set.things {
            if t.what == What::Post && self.burns(t.at.z) && p.sees(t.at, 3.0) {
                let l = self.level((t.look * 31.0) as usize);
                p.halo(t.at + V3::UP * 2.95, 1.1 + 0.5 * l, EMBER, 0.42 + 0.25 * l);
            }
        }
        for (i, s) in self.souls.iter().enumerate() {
            s.shine(p, self.level(i * 3 + 1));
        }
        if self.girl_here {
            let at = self.lantern_at();
            let hue = if self.pumpkin { shine(255, 150, 50) } else { EMBER };
            let k = self.lamp * self.girl_solid;
            p.halo(at, 1.0 + 0.5 * self.pulse + 3.0 * self.flare, hue, (0.40 + 0.25 * self.pulse + self.flare) * k);
            p.halo(at, 0.30, shine(255, 240, 200), 0.5 * k);
        }
        if let Some(pal) = self.pal_here() {
            pal.shine(p, self.level(5));
        }
        if let Some(at) = self.set.church {
            if self.windows > 0.5 {
                let k = 0.35 + 0.4 * self.level(2) + self.glow_up;
                p.halo(at + v3(0.0, 8.2, -2.9), 3.4, shine(255, 120, 176), k * self.windows.min(1.0) * 0.7);
            }
            if self.clock > 0.0 {
                p.halo(at + v3(0.0, 11.0, -2.9), 1.9, shine(255, 214, 140), self.clock * (0.40 + 0.35 * self.pulse));
            }
        }
        self.bits.draw(p, self.time);
    }

    /// A lantern like hers that somebody else holds.
    pub fn draw_lantern(&self, p: &mut Painter, at: V3) {
        p.mesh(&self.lantern, &Place::sized(at, Turn::NONE, 1.12), &self.kit.skins);
    }

    /// Slow fog close to the ground and dark corners.
    fn fog(&self, p: &mut Painter) {
        if matches!(self.set.floor, Floor::Nave | Floor::Own) {
            return;
        }
        let y = p.horizon() as i32;
        let h = p.c.h;
        let f = p.air.fog.map(|v| (v * 255.0).min(255.0) as u8);
        let col = [f[0], f[1], f[2], 255];
        let k = 0.45 + 0.5 * self.breath;
        let drift = self.time * 5.0 + self.cam.at.x * 26.0;
        p.mist(y - h / 14, y + h / 5, 9.0, 0.55 * k, drift, col);
        p.mist(y + h / 12, y + h / 2, 3.2, 0.42 * k, -drift * 1.4, col);
    }

    /// Shadow under everybody who stands on the ground.
    pub fn shadow(&self, p: &mut Painter, at: V3, r: f32) {
        if at.y < 0.3 {
            p.stain(at, r, r * 0.8, 0.5);
        }
    }
}

/// Length of the lantern's chain, and how far the flame hangs below her hand.
const CHAIN: f32 = 0.15;
const DROP: f32 = 0.31;

/// Where one wing of the gate hangs.
fn wing(side: f32, open: &Spring) -> Place {
    Place::new(v3(1.607 * side, 0.0, 0.0), Turn::yaw(-side * open.x.clamp(-0.2, 2.2)))
}

/// Does a wing of the gate hang right before the lens?
fn barred(gate: &[Spring; 2], eye: V3, to: V3) -> bool {
    let way = (to - eye).flat().unit();
    [-1.0f32, 1.0].into_iter().zip(gate).any(|(side, open)| {
        let hinge = wing(side, open);
        (0..=4).any(|k| {
            let d = (hinge.of(v3(-side * 0.38 * k as f32, 0.0, 0.0)) - eye).flat();
            let along = d.dot(way);
            d.len() < 1.0 || (0.0..1.7).contains(&along) && (d - way * along).len() < 0.6
        })
    })
}

/// Nobody stands in the way of a look from `a` to `b`.
fn apart(crowd: &[(V3, f32)], a: V3, b: V3) -> bool {
    let d = (b - a).flat();
    crowd.iter().all(|(at, size)| {
        let to = (*at - a).flat();
        let k = (to.dot(d) / d.dot(d).max(0.01)).clamp(0.0, 1.0);
        to.len() > 1.35 * size && (k > 0.9 || (to - d * k).len() > 0.42 * size)
    })
}

fn what_is_small(w: What) -> bool {
    matches!(w, What::Tuft(_) | What::Mound)
}

pub struct Night {
    pub w: World,
    cast: Cast<Kind>,
    act: Box<dyn Act>,
    depth: Vec<f32>,
}

/// Salt for the choice of scenes.
const CAST: u32 = 0x90CA;

impl Night {
    pub fn new(seed: f32, frame: Frame, t: &Tick) -> Self {
        let cast = Cast::new(t.chapters, t.index, &mut Rng::new(seed, CAST), Kind::pool);
        Self::with_cast(seed, frame, t, cast)
    }

    pub fn with_cast(seed: f32, frame: Frame, t: &Tick, cast: Cast<Kind>) -> Self {
        let mut w = World::new(seed, frame);
        // Whoever joins in the middle of the song sees what has happened so far.
        for kind in cast.scenes.iter().take(t.index) {
            kind.keepsake(&mut w);
        }
        let mut act = cast.now.make();
        act.begin(&mut w, t);
        w.turn.2 = 1.0;
        w.look = w.turn.1;
        Self { w, cast, act, depth: Vec::new() }
    }

    /// The song has been measured in the meantime, or was guessed wrong.
    pub fn replan(&mut self, t: &Tick, seed: f32) {
        self.cast.replan(t.chapters, t.index, t.pos, &mut Rng::new(seed, CAST), Kind::pool);
    }

    pub fn step(&mut self, t: &Tick) {
        let over = self.cast.now;
        if self.cast.turn(t.chapters, t.index) {
            self.act.end(&mut self.w);
            self.w.crowd.clear();
            self.w.callers.clear();
            self.w.pal_to = None;
            over.keepsake_light(&mut self.w);
            self.act = self.cast.now.make();
            self.w.closing = false;
            self.w.veil = 1.0;
            self.w.girl_here = true;
            self.w.cat_here = true;
            self.act.begin(&mut self.w, t);
        }
        // The fog comes in just before the next chapter.
        self.w.closing = t.index + 1 < t.chapters.len() && t.left() < 0.75;
        if self.w.closing && self.w.wipe.is_none_or(|s| s > 4.0) {
            self.w.wipe = Some(0.0);
            self.w.chapter += 1;
        }
        self.w.step(t);
        self.act.step(&mut self.w, t);
        if !self.w.cam.stands() {
            // Cut, but not aimed yet: no picture from the old place.
            let (at, yaw) = (self.w.girl.at, self.w.girl.yaw);
            self.w.cam.follow(0.0, at, yaw);
        }
        let mut callers = std::mem::take(&mut self.w.callers);
        callers.step(&mut self.w, t, self.act.welcome());
        self.w.callers = callers;
    }

    pub fn draw(&mut self, c: &mut Canvas) {
        let (w, act) = (&self.w, &*self.act);
        let mut look = w.look;
        let k = 0.80 + 0.26 * w.breath;
        look.fog = look.fog.map(|v| v * k);
        look.far = lerp(look.far * (0.86 + 0.28 * w.breath), 1.3, w.veil.powf(0.7));
        let mut p = Painter::new(c, &mut self.depth, w.cam.eye(), w.sky.air(&look), w.shift);
        w.lights(&mut p.lamps);
        act.lamps(w, &mut p.lamps);
        let wet = matches!(w.set.floor, Floor::Lake | Floor::Nave);
        // Looking up at the vault nobody sees the floor.
        let floor = p.horizon() < p.c.h as f32 - 2.0;
        if wet && floor {
            p.below = true;
            w.solids(&mut p, act);
            w.sky.draw(&mut p, &look, true);
            w.shine(&mut p, act);
            p.below = false;
            act.surface(&mut p, w);
        }
        w.solids(&mut p, act);
        if wet && !floor {
            w.sky.draw(&mut p, &look, false);
        }
        if !wet {
            if w.set.floor == Floor::Own {
                act.ground(&mut p, w);
            } else {
                p.ground(look.far * 3.2, w.set.paint());
            }
            if w.girl_here {
                w.shadow(&mut p, w.girl.at, 0.34);
            }
            if w.cat_here {
                w.shadow(&mut p, w.cat.at, 0.22);
            }
            if let Some(pal) = &w.pal {
                w.shadow(&mut p, pal.at.flat(), 0.17);
            }
            act.shadows(&mut p, w);
            w.sky.draw(&mut p, &look, false);
        }
        w.shine(&mut p, act);
        w.fog(&mut p);
        act.over(&mut p, w);
        w.callers.over(&mut p, w);
        if w.wet > 0.02 {
            bits::rain(&mut p, w.wet, w.wind * 2.0, w.time);
        }
        let fog = p.air.fog;
        finish(c, w, fog);
        fly_past(c, w, fog);
        crush(c);
    }
}

/// Dark corners, flashes, darkness and the veil between two chapters.
fn finish(c: &mut Canvas, w: &World, fog: [f32; 3]) {
    let (cw, ch) = (c.w, c.h);
    let edge = |i: i32, n: i32| {
        let u = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
        1.0 - 0.30 * u * u * u * u
    };
    let cols: Vec<f32> = (0..cw).map(|x| edge(x, cw)).collect();
    let white = w.white.clamp(0.0, 1.0);
    let dark = 1.0 - w.dark.clamp(0.0, 1.0);
    let veil = smoothstep(0.45, 1.0, w.veil);
    let f = fog.map(|v| (v * 255.0).min(255.0) as u8);
    let fog: Ink = [f[0], f[1], f[2], 255];
    let g = Grain::get();
    for y in 0..ch {
        let row = edge(y, ch) * dark;
        for x in 0..cw {
            let i = (y * cw + x) as usize;
            let k = (row * cols[x as usize] * 256.0) as u32;
            let p = &mut c.px[i];
            for v in &mut p[..3] {
                *v = ((u32::from(*v) * k) >> 8) as u8;
            }
            if veil > 0.01 {
                // It does not close evenly: clouds of fog come first, and they roll.
                let (u, v) = (x as f32, y as f32);
                let n = g.at((u * 0.8 + w.time * 30.0) as i32, (v * 1.6) as i32);
                let far = g.at((u * 0.42 + w.time * 46.0) as i32, (v * 0.95 + 8.0 * n) as i32);
                let dot = bayer(x, y) - 0.5;
                let a = (veil * 1.9 - 0.9 * n + 0.10 * dot).clamp(0.0, 1.0);
                let step = ((0.65 * far + 0.35 * n + 0.10 * v / ch as f32) * 9.0 + dot).floor().clamp(2.0, 7.0);
                *p = mix_ink(*p, dim(fog, 0.44 + 0.105 * step), a);
            }
            if white > 0.01 {
                *p = mix_ink(*p, ink(255, 255, 255), white);
            }
        }
    }
}

/// The bats fly ahead of the fog.
fn fly_past(c: &mut Canvas, w: &World, fog: [f32; 3]) {
    let Some(s) = w.wipe.filter(|s| *s < 2.4) else { return };
    let col = tone(fog.map(|v| v * 0.16));
    let way = if w.chapter % 2 == 0 { 1.0 } else { -1.0 };
    for i in 0..13 {
        let r = |k: i32| hash(i * 7 + k + 131 * w.chapter);
        let size = 5.0 + 15.0 * r(0) * r(0);
        let k = s * (0.55 + 0.035 * size) - 0.75 * r(1);
        let x = c.w as f32 * 0.5 + way * (k - 0.35) * c.w as f32 * 1.25;
        let y = c.h as f32 * (0.06 + 0.8 * r(2)) + 9.0 * noise1(s * 2.3 + r(3) * 90.0) - 14.0 * k;
        let beat = ((s * (13.0 - 0.3 * size) + r(4) * 9.0) * 2.2).sin();
        let mid = vec2(x, y - beat * size * 0.10);
        c.oval(mid, size * 0.13 + 0.6, size * 0.20 + 0.6, |_, _| Some(col));
        for d in [-1.0f32, 1.0] {
            // Arm, wrist and the scalloped skin between the fingers.
            let q = |u: f32, v: f32| mid + vec2(d * u, v - beat * u * (0.55 + 0.35 * u / size)) ;
            c.shape(&[q(0.0, -size * 0.12), q(size * 0.45, -size * 0.30), q(size, -size * 0.02), q(size * 0.74, size * 0.10), q(size * 0.62, size * 0.02), q(size * 0.40, size * 0.20), q(size * 0.26, size * 0.06), q(0.0, size * 0.20)], col);
            c.put((mid.x + d * size * 0.10) as i32, (mid.y - size * 0.26) as i32, col);
        }
    }
}

/// Place of the scythe between two hands; its blade points along `lead`.
pub fn held(low: V3, high: V3, lead: V3, size: f32) -> Place {
    let y = (high - low).unit();
    let x = -(lead - y * lead.dot(y)).unit();
    Place::sized(high, Turn { x, y, z: x.cross(y) }, size)
}

/// Colours of the freed souls.
pub const BLUE: Ink = SOUL;
pub const ROSE: Ink = shine(236, 140, 206);
pub const GREEN: Ink = shine(150, 240, 160);
pub const GOLD: Ink = shine(250, 206, 120);
