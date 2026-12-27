//! A bell in the green fog. The ship that comes along has been at the bottom of the sea for ages,
//! but its crew still loves to dance, and sails wherever it likes: right through us, for example.
//! The drowned come up to watch.

use egui::{vec2, Vec2};

use super::departure::draw_flame;
use super::{Act, Layer, Prize, GREEN};
use crate::progress_bar::scene::rng::{ease, hash, noise1, smoothstep};
use crate::tale::canvas::{ink, mix_ink, shine, tone, Canvas, Ink};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::folk::{Person, Pose, Prop, Purr, Who, BONE_CAT, GINGER};
use crate::tale::voyage::land::{light, Shape};
use crate::tale::voyage::look;
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::ship::{Livery, Ship};
use crate::tale::voyage::World;
use crate::tale::Tick;

/// A small green flame that hovers over the water and sings one part of the spectrum.
struct Wisp {
    world: f32,
    scale: f32,
    voice: usize,
    high: f32,
    seed: f32,
}

#[derive(Default)]
pub struct GhostShip {
    age: f32,
    ship: Option<Ship>,
    /// How much of it can be seen: it only exists while there is music.
    seen: f32,
    crew: Vec<(f32, Person)>,
    wisps: Vec<Wisp>,
    toll: f32,
    /// Seconds since it set off to sail through us.
    pass: Option<f32>,
    passed: bool,
    /// How far the ships are one, 0..1.
    one: f32,
    /// The audience, 0..1 out of the water.
    crowd: f32,
    voices: [f32; 32],
    beats: usize,
    sway: f32,
    prize: Prize,
    leaving: bool,
}

const SPIRIT: Ink = shine(140, 255, 176);
/// Skulls that look to the right; the last three rows are the jaw.
const SKULL: [&str; 14] = [
    "...aaaaaa.....",
    ".aaaaaaaaab...",
    "aaaaaaaaaaab..",
    "aaaaaaaaaaabb.",
    "aaaaaaaaaaaab.",
    "baaaaaaakkkab.",
    "baaaaaaakekab.",
    "bbaaaaaakkkabb",
    ".cbbaaaaaaakkb",
    "..ccbaaaaaaab.",
    "...cbakakakak.",
    "...cb.........",
    "...cbbakakak..",
    "....ccbbbbb...",
];
const SMALL: [&str; 12] = [
    "..aaaaa....",
    ".aaaaaaab..",
    "aaaaaaaaab.",
    "aaaaaaaaab.",
    "baaaaakkab.",
    "bbaaaakeabb",
    ".cbaaaaakkb",
    "..cbaaaaab.",
    "...bakakak.",
    "...c.......",
    "...cbakak..",
    "....cbbb...",
];
/// How many of the drowned come up.
const HEADS: i32 = 17;
/// Our own lamp.
const FLAME: Ink = shine(255, 178, 84);

impl GhostShip {
    /// Skulls and bony arms at the front, like the first rows of a concert.
    fn crowd(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let was = self.crowd;
        let up = if self.age > 8.0 && !self.leaving { 1.0 } else { 0.0 };
        ease(&mut self.crowd, up, 1.1, dt);
        if a.beat {
            self.beats += 1;
        }
        ease(&mut self.sway, if self.beats.is_multiple_of(2) { 1.0 } else { -1.0 }, 0.22, dt);
        for (v, band) in self.voices.iter_mut().zip(a.bands) {
            ease(v, band, if band > *v { 0.04 } else { 0.25 }, dt);
        }
        if was < 0.35 && self.crowd >= 0.35 {
            let foam = tone(w.look.sea[5]);
            for i in 0..HEADS {
                let (x, y) = Self::place(w, i);
                w.bits.splash(&mut w.rng, vec2(x, y), 6.0, 52.0, 9, foam);
            }
        }
    }

    /// Where someone in the audience stands, and the water there.
    fn place(w: &World, i: i32) -> (f32, f32) {
        let row = i % 2;
        let x = (i as f32 + 0.5 + 0.5 * (hash(i * 7) - 0.5)) / HEADS as f32 * (w.w + 20.0) - 10.0;
        (x, w.h * if row == 0 { 0.965 } else { 0.885 } + 5.0 * hash(i * 13))
    }

    fn draw_crowd(&self, c: &mut Canvas, w: &World) {
        if self.crowd < 0.03 {
            return;
        }
        let deep = tone(w.look.sea[0]);
        let bone = [ink(196, 236, 208), ink(130, 184, 160), ink(70, 118, 108), ink(34, 66, 68)];
        // Back row first.
        for i in (0..HEADS).filter(|i| i % 2 == 1).chain((0..HEADS).filter(|i| i % 2 == 0)) {
            let (x, water) = Self::place(w, i);
            let (r1, r2) = (hash(i * 31), hash(i * 17 + 3));
            let voice = self.voices[(i * 5 + 2) as usize % 32];
            let sink = (1.0 - smoothstep(0.35 * r1, 0.65 + 0.35 * r1, self.crowd)) * 46.0;
            let near = if i % 2 == 0 { 1.0 } else { 0.82 };
            let foot = vec2(x + 2.4 * self.sway, water + 9.0 + sink);
            let up = vec2(0.10 * self.sway, -1.0);
            let head = foot + up * ((22.0 + 5.0 * voice) * near);
            let shade = move |p: Vec2, col: usize| {
                // The deeper, the more they belong to the sea.
                let d = p.y - water;
                if d > 9.0 { None } else { Some(mix_ink(bone[col], deep, (0.12 + 0.10 * d).clamp(0.12, 0.92))) }
            };
            let limb = |c: &mut Canvas, a: Vec2, ra: f32, b: Vec2, rb: f32, dark: bool| {
                let steps = (b - a).length().ceil().max(1.0) as i32;
                for j in 0..=steps {
                    let t = j as f32 / steps as f32;
                    let (q, r) = (a + (b - a) * t, ra + (rb - ra) * t);
                    for dy in -(r as i32)..=r as i32 {
                        for dx in -(r as i32)..=r as i32 {
                            if (dx * dx + dy * dy) as f32 <= r * r + 0.3 {
                                let p = q + vec2(dx as f32, dy as f32);
                                let col = if dark { 2 } else if dx as f32 > r * 0.2 { 0 } else { 1 };
                                if let Some(ink) = shade(p, col) {
                                    c.put(p.x as i32, p.y as i32, ink);
                                }
                            }
                        }
                    }
                }
            };
            // Ribs and spine, then arms in the air.
            limb(c, foot, 1.6 * near, head, 1.4 * near, true);
            for k in 0..3 {
                let y = foot + up * ((13.0 - 3.5 * k as f32) * near);
                limb(c, y - vec2(7.0 * near, -1.5), 0.6, y + vec2(7.0 * near, 1.5), 0.6, true);
            }
            let arms = if r2 > 0.62 { 2 } else { 1 };
            for n in 0..arms {
                let side = if (r1 > 0.5) == (n == 0) { 1.0f32 } else { -1.0 };
                let root = foot + up * (14.0 * near) + vec2(side * 7.5 * near, 0.0);
                let wave = 0.34 * self.sway + 0.25 * (self.age * 2.6 + r2 * 9.0).sin();
                let elbow = root + vec2(side * 5.0 + 3.0 * wave, -9.0) * near;
                let hand = elbow + vec2(9.0 * wave, -11.0 - 5.0 * voice) * near;
                limb(c, root, 1.4 * near, elbow, 1.0 * near, false);
                limb(c, elbow, 1.0 * near, hand, 0.8, false);
                for f in 0..3 {
                    let a = (f as f32 - 1.0) * 0.5 + 0.4 * wave;
                    limb(c, hand, 0.5, hand + vec2(a.sin(), -a.cos()) * 4.2 * near, 0.3, false);
                }
                if r2 > 0.30 && n == 0 {
                    // A lighter for the slow songs.
                    let f = hand - vec2(0.0, 5.0);
                    let lick = (1.6 * noise1(self.age * 7.0 + r1 * 40.0)) as i32;
                    let (fx, fy) = (f.x as i32, f.y as i32);
                    c.rect(fx - 1, fy - 1, 3, 3, SPIRIT);
                    c.rect(fx, fy - 4 - (2.0 * voice) as i32, 1, 4, SPIRIT);
                    c.put(fx + lick.signum(), fy - 2, SPIRIT);
                    c.rect(fx, fy - 1, 1, 2, shine(240, 255, 236));
                    c.glow(f - vec2(0.0, 1.0), 8.0, SPIRIT, 0.45);
                }
            }
            // Skulls in profile: they watch the dancers and sing along.
            let art: &[&str] = if i % 2 == 0 { &SKULL } else { &SMALL };
            let (wide, tall) = (art[0].len() as i32, art.len() as i32);
            let look = if x < w.ship.at.x || self.ship.as_ref().is_some_and(|s| s.at.x < w.w + 20.0 && s.at.x > x) { 1 } else { -1 };
            let (hx, hy) = (head.x as i32 - wide / 2, head.y as i32 - tall / 2);
            let open = (voice * 3.4) as i32;
            let jaw = tall - 3;
            let scarf = [ink(150, 62, 74), ink(94, 36, 58)];
            for (row, line) in art.iter().enumerate() {
                let y = hy + row as i32 + if row as i32 >= jaw { open } else { 0 };
                for (col, ch) in line.bytes().enumerate() {
                    let x = if look > 0 { hx + col as i32 } else { hx + wide - 1 - col as i32 };
                    let cloth = r1 < 0.26 && row < 4;
                    let col = match ch {
                        b'a' => 0,
                        b'b' => 1,
                        b'c' => 2,
                        b'k' => 3,
                        b'e' => {
                            c.put(x, y, SPIRIT);
                            continue;
                        }
                        _ => continue,
                    };
                    if let Some(ink) = shade(vec2(x as f32, y as f32), col) {
                        c.put(x, y, if cloth { scarf[usize::from(row == 3 || col > 0)] } else { ink });
                    }
                }
            }
            if r1 < 0.26 {
                // The knot of the scarf.
                let k = vec2(if look > 0 { hx as f32 - 1.0 } else { (hx + wide) as f32 }, hy as f32 + 3.0);
                c.limb(k, 1.0, k + vec2(-3.0 * look as f32, 2.0 + self.sway), 0.6, |_, _| scarf[1]);
            }
            // A hat here and there.
            if r1 > 0.74 {
                limb(c, head + vec2(-8.5, -5.5) * near, 0.9, head + vec2(8.5, -5.5) * near, 0.9, true);
                limb(c, head + vec2(-1.0, -9.0) * near, 3.6 * near, head + vec2(1.0, -8.0) * near, 3.8 * near, true);
            }
        }
    }

    fn sail(&mut self, w: &mut World, dt: f32, goal: f32) {
        let most = if self.pass.is_some() { 50.0 } else { 40.0 };
        let Some(ship) = &mut self.ship else { return };
        ship.at.x += ((goal - ship.at.x) * 0.7).clamp(-most, most) * dt;
        let far = (ship.at.x - w.ship.at.x).abs();
        self.one = (1.0 - far / 62.0).max(0.0) * self.seen.min(1.0);
        // Whoever stands in the middle of a ghost can be seen through.
        w.captain.bones = self.one > 0.30;
        w.cat.color = if self.one > 0.30 { BONE_CAT } else { GINGER };
        w.ship.flame_color = mix_ink(FLAME, SPIRIT, smoothstep(0.0, 0.5, self.one));
        if self.one > 0.0 && w.rng.rate(90.0 * self.one, dt) {
            let p = w.ship.place(w.rng.range(-44.0, 50.0), w.rng.range(0.0, 90.0));
            let v = vec2(w.rng.signed() * 10.0, -w.rng.range(4.0, 26.0));
            w.bits.add(Bit::Mote, p, v, 2.2, 1.0, SPIRIT);
        }
        w.glow(w.ship.place(0.0, 34.0), 74.0, SPIRIT, 0.16 * self.one);
        ship.step(dt, &mut w.sea, 40.0);
        let lamp = ship.lamp_at() + vec2(0.5, 3.0);
        w.glow(lamp, 26.0, SPIRIT, 0.5 * self.seen);
        w.glow(ship.place(0.0, 30.0), 70.0, shine(60, 190, 130), 0.16 * self.seen * (1.0 - 0.7 * self.one));
    }
}

impl Act for GhostShip {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        w.turn_to(look::HAUNTED, 6.0);
        w.want = Weather { swell: 0.08, chop: 0.22, front: 0.5, mirror: 0.45, horizon: 0.45, line: 0.63, ..Default::default() };
        w.deep.height = 0.0;
        w.scenery(&[(Shape::Stack, 0.90, 0.30, 58.0), (Shape::Arch, 0.12, 0.24, 60.0), (Shape::Stack, 0.62, 0.17, 44.0)]);
        w.pace = 9.0;
        w.wind = 34.0;
        w.rain = 0.0;
        w.snow = 0.0;
        w.ship.furl = 0.0;
        w.goal = 34.0;
        for g in &mut w.gulls {
            g.leaving = true;
        }
        for s in &mut w.shoals {
            s.leaving = true;
        }
        let mut ship = Ship::new(Livery::Ghost, -1.0, vec2(w.w + 120.0, w.sea.line), &mut w.rng);
        ship.flame_color = SPIRIT;
        ship.holes.extend([(-4.0, 6.0, false), (17.0, 3.0, false)]);
        self.ship = Some(ship);
        for (i, u) in [-34.0f32, -12.0, 1.0, 13.0, 31.0].iter().enumerate() {
            let mut p = Person::new(Who::Bones, 0.11 + 0.19 * i as f32);
            p.face = if i % 2 == 0 { -1.0 } else { 1.0 };
            p.prop = if i == 1 { Prop::Accordion } else { Prop::None };
            self.crew.push((*u, p));
        }
        for i in 0..13 {
            let scale = 0.20 + 0.86 * ((i * 5 % 13) as f32 / 12.0);
            let column = w.w * (i as f32 + 0.5 * w.rng.unit()) / 12.5;
            self.wisps.push(Wisp { world: w.sea.world(column, scale), scale, voice: (i * 2 + 2) as usize, high: 0.0, seed: w.rng.unit() });
        }
        w.cat_to(26.0, 26.0);
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        let here = self.age > 2.5;
        ease(&mut self.seen, if here { 0.42 + 0.62 * a.loud } else { 0.0 }, 0.7, dt);
        let right = w.right();
        let mut goal = if here { right + 5.0 * noise1(self.age * 0.2) } else { w.w + 110.0 };
        // In the middle of the party it takes the short way: through us and out on the other side,
        // only to come out of the fog again.
        let time = t.left() > 11.0 && self.age > 9.0;
        if self.pass.is_none() && !self.passed && time && (a.drop > 0.0 || a.kick || self.age > 12.0) {
            self.pass = Some(0.0);
        }
        if let Some(s) = &mut self.pass {
            *s += dt;
            goal = -210.0;
            if let Some(ship) = self.ship.as_mut().filter(|s| s.at.x < -84.0) {
                ship.at.x = w.w + 100.0;
                self.pass = None;
                self.passed = true;
            }
        }
        self.sail(w, dt, goal);
        self.crowd(w, t);
        let party = self.age > 7.0;
        for (i, (_, p)) in self.crew.iter_mut().enumerate() {
            p.pose = if !party {
                if i == 0 { Pose::Wave } else { Pose::Stand }
            } else if i == 1 {
                Pose::Squeeze(0.5 + 0.5 * (self.age * 3.4).sin())
            } else if t.audio.drop > 0.0 {
                Pose::Cheer
            } else {
                Pose::Dance
            };
            // Their heads jump along with the snare.
            if party && a.snare {
                p.pop = p.pop.max(4.0 + 4.0 * w.rng.unit());
            }
            p.pop = (p.pop - 26.0 * dt).max(0.0);
            p.step(dt, a, 0.0);
        }
        for f in &mut self.wisps {
            let level = a.bands[f.voice.min(31)];
            let tau = if level > f.high { 0.05 } else { 0.35 };
            ease(&mut f.high, level, tau, dt);
            let x = w.sea.column(f.world, f.scale);
            if x < -20.0 {
                f.world = w.sea.world(w.w + 20.0, f.scale);
            }
            let p = vec2(x, w.sea.row(f.scale) - (8.0 + 40.0 * f.high) * f.scale);
            w.glow(p, 15.0 * f.scale + 4.0, SPIRIT, 0.22 + 0.4 * f.high);
        }
        self.toll -= dt;
        if self.toll < 0.0 && a.beat {
            // Souls drift up from the water.
            self.toll = 0.9;
            for _ in 0..3 {
                let x = w.rng.range(0.0, w.w);
                let y = w.sea.y(x);
                w.bits.add(Bit::Mote, vec2(x, y), vec2(w.rng.signed() * 5.0, -13.0), 5.0, 1.0, SPIRIT);
            }
        }
        if w.on_post() {
            w.captain.face = 1.0;
            w.captain.pose = if self.age < 5.5 { Pose::Brace } else if self.age < 9.0 { Pose::Wave } else { Pose::Dance };
        }
        if !w.cat_busy() {
            w.cat.mood = if self.age < 11.0 { Purr::Scared } else { Purr::Dance };
        }
        if (t.to_peak() < 0.0 || t.left() < 7.0) && self.age > 8.0 && !self.prize.sent() {
            if let Some(ship) = &self.ship {
                self.prize.send(GREEN, ship.lamp_at() + vec2(0.0, 3.0), 2.2, 46.0);
            }
        }
        self.prize.step(w, dt);
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if !self.leaving {
            self.leaving = true;
            self.pass = None;
            self.prize.settle(w, GREEN);
            w.goal = -33.0;
            w.cat.mood = Purr::Sit;
            if let Some(ship) = &self.ship {
                // Falls apart into light.
                for _ in 0..90 {
                    let p = ship.place(w.rng.range(-44.0, 50.0), w.rng.range(-4.0, 92.0));
                    let v = vec2(w.rng.signed() * 12.0, -w.rng.range(4.0, 30.0));
                    let life = w.rng.range(1.5, 4.0);
                    w.bits.add(Bit::Mote, p, v, life, 1.0, SPIRIT);
                }
            }
        }
        self.age += t.dt;
        ease(&mut self.seen, 0.0, 0.7, t.dt);
        let goal = self.ship.as_ref().map_or(0.0, |s| s.at.x + 40.0);
        self.sail(w, t.dt, goal);
        self.crowd(w, t);
        for f in &mut self.wisps {
            ease(&mut f.high, 0.0, 0.5, t.dt);
        }
        if self.seen < 0.03 && self.crowd < 0.03 {
            self.wisps.clear();
            self.ship = None;
            w.captain.bones = false;
            w.cat.color = GINGER;
            w.ship.flame_color = FLAME;
        }
        self.ship.is_none()
    }

    fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World, at: Layer) {
        let flames = |c: &mut Canvas, far: f32, near: f32| {
            for f in self.wisps.iter().filter(|f| f.scale > far && f.scale <= near) {
                let x = w.sea.column(f.world, f.scale) + 6.0 * f.scale * noise1(self.age * 0.6 + f.seed * 30.0);
                let y = w.sea.row(f.scale);
                let p = vec2(x, y - (6.0 + 40.0 * f.high) * f.scale);
                let size = (0.5 + 0.9 * f.high) * f.scale * self.seen.max(0.5);
                // A thread of light down to the water, like the string of a balloon.
                c.walk(p, vec2(x, y), |c, x, y| c.add(x, y, SPIRIT, 0.10));
                draw_flame(c, p, size, self.age + f.seed * 9.0, SPIRIT);
                c.add(x as i32, y as i32 + 1, SPIRIT, 0.5);
                c.add(x as i32 + 1, y as i32 + 1, SPIRIT, 0.35);
            }
        };
        match at {
            Layer::Far(far, near) if near < 0.99 => flames(c, far, near),
            Layer::Over => self.draw_crowd(c, w),
            Layer::Back | Layer::Front => {
                if at == Layer::Front {
                    flames(c, 0.98, 2.0);
                }
                // Between us and the viewer while it sails through us.
                let through = self.pass.is_some();
                if let Some(ship) = self.ship.as_ref().filter(|_| through == (at == Layer::Front)) {
                    ship.draw(scrap, |c, at| {
                        let up = ((at(0.0, 1.0) - at(0.0, 0.0)) * 0.4 + vec2(0.0, -0.6)).normalized();
                        for (u, p) in &self.crew {
                            p.draw(c, at(*u, Ship::deck(*u)), up, vec2(-20.0, 0.0));
                        }
                    });
                    // Turned into light: the darker parts let the fog through.
                    let deep = w.water();
                    let mut l = light(&w.look, 1.0);
                    l.alpha = self.seen.min(0.92) * (1.0 - 0.52 * smoothstep(0.0, 0.5, self.one));
                    l.tint = [0.62, 1.05, 0.86];
                    let t = self.age;
                    ship.paste(c, scrap, &w.sea, &l, mix_ink(deep, SPIRIT, 0.2), 1.0 - w.sea.now.front);
                    let p = ship.place(0.0, 40.0);
                    for i in 0..20 {
                        let q = p + vec2(52.0 * noise1(t * 0.3 + i as f32 * 7.0), 44.0 * noise1(t * 0.27 + i as f32 * 3.0 + 40.0));
                        c.add(q.x as i32, q.y as i32, SPIRIT, self.seen * 0.8);
                    }
                }
            }
            _ => {}
        }
    }
}
