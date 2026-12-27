//! Voices from the rocks. Everyone aboard forgets the course for a while. In the middle of the song
//! the choir gets into the water, swims rings around the ship and jumps over its bow.

use egui::{vec2, Vec2};

use super::{Act, Layer, Prize, PINK};
use crate::progress_bar::scene::rng::{ease, hash, noise1, smoothstep, Spring};
use crate::tale::canvas::{dim, ink, mix_ink, shine, tone, Canvas, Ink};
use crate::tale::cloth::{Chain, Pull};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::deep::Region;
use crate::tale::voyage::folk::{Pose, Prop, Purr};
use crate::tale::voyage::land::{ledge, light, Land, Shape};
use crate::tale::voyage::life::sunk;
use crate::tale::voyage::look::{self, Look};
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::World;
use crate::tale::Tick;

struct Mermaid {
    /// Seat, seen from the middle of the rock and its waterline.
    seat: Vec2,
    face: f32,
    hair: Vec<Chain>,
    /// Light, body, dark.
    locks: [Ink; 3],
    skin: Ink,
    tail: [Ink; 3],
    lean: Spring,
    fluke: Spring,
    hand: Spring,
    mouth: f32,
    harp: bool,
    beats: usize,
    seed: f32,
    /// In the water instead of on the rock.
    swim: Option<Swim>,
}

/// The way a swimmer took, newest first; the body follows it.
#[derive(Clone)]
struct Swim {
    way: Vec<Vec2>,
    p: Vec2,
    v: Vec2,
    wet: bool,
    /// On the way back to the rock.
    home: bool,
}

const FALL: f32 = 150.0;

impl Mermaid {
    fn new(seat: Vec2, face: f32, kind: usize, seed: f32) -> Self {
        let looks: [([Ink; 3], Ink, [Ink; 3]); 4] = [
            ([ink(255, 158, 120), ink(232, 92, 84), ink(166, 46, 74)], ink(252, 208, 176), [ink(156, 255, 214), ink(66, 200, 176), ink(28, 128, 136)]),
            ([ink(156, 214, 255), ink(88, 140, 232), ink(54, 78, 168)], ink(238, 186, 150), [ink(255, 206, 240), ink(232, 122, 196), ink(150, 62, 150)]),
            ([ink(120, 92, 104), ink(64, 44, 66), ink(36, 24, 44)], ink(172, 112, 82), [ink(255, 236, 150), ink(248, 176, 72), ink(190, 104, 56)]),
            ([ink(236, 250, 200), ink(170, 220, 122), ink(92, 156, 92)], ink(206, 150, 116), [ink(214, 190, 255), ink(146, 118, 230), ink(88, 66, 168)]),
        ];
        let (locks, skin, tail) = looks[kind % 4];
        Self {
            seat,
            face,
            hair: (0..5).map(|i| Chain::new(7, 2.3 + 0.1 * i as f32, Vec2::ZERO, vec2(-0.3 * face, 1.0))).collect(),
            locks,
            skin,
            tail,
            lean: Spring::default(),
            fluke: Spring::default(),
            hand: Spring::default(),
            mouth: 0.0,
            harp: false,
            beats: 0,
            seed,
            swim: None,
        }
    }

    /// Off the rock, head first.
    fn dive(&mut self, seat: Vec2) {
        let p = seat - vec2(0.0, 12.0);
        let v = vec2(-34.0 - 16.0 * self.seed, -64.0);
        self.swim = Some(Swim { way: (0..60).map(|i| p + vec2(0.2, 1.0) * i as f32 * 0.6).collect(), p, v, wet: false, home: false });
    }

    /// Rings around the ship; jumps with the drums. True when it is back in its seat.
    fn paddle(&mut self, w: &mut World, t: &Tick, time: f32, seat: Vec2, foam: Ink) -> bool {
        let Some(s) = &mut self.swim else { return false };
        let (dt, a) = (t.dt, t.audio);
        let line = w.sea.y(s.p.x.clamp(0.0, w.w));
        let wet = s.p.y > line;
        if wet != s.wet {
            let at = vec2(s.p.x, line);
            w.bits.splash(&mut w.rng, at, 5.0, 80.0, 20, foam);
            w.sea.dent(at.x, 7.0, 70.0);
            s.wet = wet;
        }
        if wet {
            let deep = w.h - line;
            let turn = time * 0.74 + self.seed * 7.4;
            let mut goal = vec2(w.w * 0.5 + (w.w * 0.5 - 34.0) * turn.sin(), line + deep * (0.46 + 0.26 * (2.0 * turn + 1.0).sin()));
            if s.home {
                goal = vec2(seat.x - 34.0, line + 10.0);
            }
            let want = goal - s.p;
            let fast = want.length().clamp(1.0, 1e6);
            let want = want / fast * (fast * 1.6).clamp(34.0, 150.0);
            s.v += (want - s.v) * (2.4 * dt).min(1.0);
            let side = (s.p.x - w.left() - 26.0).abs() < 50.0 || (s.p.x - w.right() + 20.0).abs() < 60.0;
            if s.home && (goal - s.p).length() < 16.0 {
                // The last jump ends in the old seat.
                let secs = 0.82;
                let to = seat - vec2(0.0, 12.0) - s.p;
                s.v = vec2(to.x / secs, to.y / secs - 0.5 * FALL * secs);
            } else if !s.home && side && s.p.y < line + 0.55 * deep && s.v.y < 26.0 && (a.kick || a.drop > 0.0) {
                s.v = vec2(s.v.x.signum() * s.v.x.abs().clamp(44.0, 84.0), -118.0 - 46.0 * w.rng.unit());
            }
        } else {
            s.v.y += FALL * dt;
            if s.home && s.v.y > 0.0 && (s.p - seat + vec2(0.0, 12.0)).length() < 9.0 {
                self.swim = None;
                return true;
            }
        }
        s.p += s.v * dt;
        while (s.p - s.way[0]).length() >= 1.0 {
            let next = s.way[0] + (s.p - s.way[0]).normalized();
            s.way.insert(0, next);
            s.way.truncate(64);
        }
        let (p, v) = (s.p, s.v);
        let soft = if wet { 0.4 } else { 1.0 };
        for (i, h) in self.hair.iter_mut().enumerate() {
            let d = v.normalized();
            let up = vec2(d.y, -d.x) * if d.x > 0.0 { 1.0 } else { -1.0 };
            let pull = Pull { gravity: if wet { -34.0 } else { 90.0 }, wind: v * -1.9 + up * 46.0 * i as f32 / 4.0, flutter: 0.8 * soft, drag: 3.4, ..Default::default() };
            h.step(dt, p - d * 2.4 + up * (1.0 + 0.7 * i as f32), &pull, time + i as f32 * 0.7);
        }
        if wet && w.rng.rate(5.0, dt) {
            w.bits.add(Bit::Bubble, p, vec2(0.0, -10.0), 2.0, 1.0, ink(210, 236, 244));
        }
        false
    }

    /// Stretched out along its way, arms forward, fluke beating.
    fn draw_swim(&self, c: &mut Canvas, off: Vec2, time: f32) {
        let Some(s) = &self.swim else { return };
        let last = s.way.len() - 1;
        let at = |k: f32| {
            let i = (k as usize).min(last);
            let d = s.way[i.saturating_sub(3)] - s.way[(i + 4).min(last)];
            let d = if d.length_sq() > 0.01 { d.normalized() } else { vec2(-1.0, 0.0) };
            let beat = (time * 9.0 - k * 0.22 + self.seed * 20.0).sin() * 3.4 * smoothstep(9.0, 38.0, k);
            (s.way[i] - off + vec2(-d.y, d.x) * beat, d)
        };
        // Tail and fluke.
        let (end, d) = at(37.0);
        let n = vec2(-d.y, d.x);
        for side in [-1.0f32, 1.0] {
            c.shape(&[end, end - d * 6.0 + n * side * 6.0, end - d * 10.0 + n * side * 7.0, end - d * 5.0 + n * side * 1.2], self.tail[if side < 0.0 { 0 } else { 1 }]);
        }
        for i in (0..=44).rev() {
            let k = 5.0 + i as f32 * 0.74;
            let (p, d) = at(k);
            let n = vec2(-d.y, d.x) * if d.x > 0.0 { 1.0 } else { -1.0 };
            let r = if k < 14.0 { 2.3 + 0.06 * (k - 5.0) } else { 3.2 * (1.0 - (k - 14.0) / 25.0).max(0.0).powf(0.7) + 0.9 };
            c.walk(p - n * r, p + n * r, |c, x, y| {
                let v = (vec2(x as f32 + 0.5, y as f32 + 0.5) - p).dot(n) / r;
                let scale = k > 14.0 && ((k * 0.55) as i32 + (v * 2.0) as i32) % 2 == 0;
                c.put(x, y, if v < -0.35 { self.tail[0] } else if v > 0.45 || scale && v > -0.1 { self.tail[2] } else { self.tail[1] });
            });
        }
        // Arms: long strokes, then the head.
        let (chest, d) = at(7.0);
        let n = vec2(-d.y, d.x) * if d.x > 0.0 { 1.0 } else { -1.0 };
        for (side, phase) in [(1.0f32, 0.0f32), (-1.0, 2.6)] {
            let a = 0.35 + 0.9 * (0.5 + 0.5 * (time * 3.6 + phase + self.seed * 9.0).sin());
            let reach = d * a.cos() + n * (side * a.sin());
            let hand = chest + reach * 11.0;
            c.limb(chest, 1.2, chest + reach * 5.0, 1.0, |_, _| self.tail[1]);
            c.limb(chest + reach * 5.0, 1.0, hand, 0.9, |_, _| self.skin);
        }
        // Hair streams over her back like a flag.
        for (n, h) in self.hair.iter().enumerate() {
            for (i, p) in h.p.windows(2).enumerate() {
                let r = 2.0 - 0.18 * i as f32;
                let col = self.locks[[2, 1, 1, 0, 1][n]];
                c.limb(p[0] - off, r, p[1] - off, r - 0.15, |_, s| if s > 0.45 { self.locks[2] } else { col });
            }
        }
        let (head, d) = at(0.0);
        let f = if d.x > 0.0 { 1.0 } else { -1.0 };
        c.disc(head - d * 0.8, 4.3, self.locks[1]);
        c.oval(head - d * 0.6 - vec2(0.0, 0.8), 3.6, 3.2, |_, v| (v < -0.1).then_some(self.locks[0]));
        c.oval(head + d * 1.4 + vec2(0.0, 0.7), 2.8, 3.0, |_, _| Some(self.skin));
        let e = head + d * 1.8 + vec2(0.4 * f, 0.0);
        c.rect(e.x as i32, e.y as i32, 1, 2, ink(40, 34, 60));
        c.rect(e.x as i32 + 2 * f as i32, e.y as i32, 1, 2, ink(40, 34, 60));
        c.put(e.x as i32 + f as i32, e.y as i32 + 3, ink(196, 52, 84));
        c.rect((head.x - 2.0 * f) as i32 - 1, head.y as i32 - 4, 3, 2, ink(255, 244, 226));
    }

    fn head(&self, at: Vec2) -> Vec2 {
        at + vec2((2.0 + self.lean.x * 9.0) * self.face, -17.5 + self.lean.x.abs())
    }

    fn step(&mut self, dt: f32, t: &Tick, at: Vec2, time: f32) {
        let a = t.audio;
        if a.beat {
            self.beats += 1;
        }
        let side = if self.beats.is_multiple_of(2) { 1.0 } else { -1.0 };
        self.lean.step(0.10 * side + 0.05 * noise1(time * 0.7 + self.seed * 9.0), 1.3, 0.6, dt);
        self.fluke.step(if a.pulse > 0.4 { 1.0 } else { 0.0 }, 3.2, 0.45, dt);
        self.hand.step(side * (0.4 + 0.6 * a.pulse), 3.0, 0.5, dt);
        let sing = (a.mid * 1.5 - 0.25).clamp(0.0, 1.0);
        ease(&mut self.mouth, sing, 0.07, dt);
        let head = self.head(at);
        for (i, h) in self.hair.iter_mut().enumerate() {
            let k = i as f32 / 4.0;
            let root = head + vec2((-2.6 + 2.0 * k) * self.face, -3.0 + 2.0 * (1.0 - k));
            let pull = Pull { gravity: 90.0, wind: vec2(-16.0 - 12.0 * noise1(time * 0.9 + self.seed * 7.0), 0.0), flutter: 0.9, drag: 3.2, ..Default::default() };
            h.step(dt, root, &pull, time + i as f32 * 0.7);
        }
    }

    fn draw(&self, c: &mut Canvas, at: Vec2, time: f32) {
        let f = self.face;
        let head = self.head(at);
        for h in self.hair.iter().take(3) {
            for (i, p) in h.p.windows(2).enumerate() {
                let r = 1.7 - 0.16 * i as f32;
                c.limb(p[0], r, p[1], r - 0.15, |_, s| if s > 0.2 { self.locks[2] } else { self.locks[1] });
            }
        }
        // The tail hangs over the edge and beats time.
        let mut p = at + vec2(1.0 * f, -1.5);
        let mut dir = 0.15f32;
        for i in 0..9 {
            let k = i as f32 / 8.0;
            dir += 0.20 - 0.06 * self.fluke.x * k;
            let q = p + vec2(dir.cos() * f, dir.sin()) * 2.5;
            let r = 3.2 * (1.0 - k).powf(0.7) + 0.9;
            c.limb(p, r, q, r * 0.92, |t, s| {
                let s = s * f;
                if s < -0.35 { self.tail[0] } else if s > 0.45 || ((i as f32 + t) * 2.0) as i32 % 2 == 0 && s > -0.05 { self.tail[2] } else { self.tail[1] }
            });
            p = q;
        }
        let swing = 0.9 * self.fluke.x + 0.2 * (time * 2.0 + self.seed * 9.0).sin();
        for s in [-1.0f32, 1.0] {
            let a = dir + s * 0.62 - swing * 0.5;
            c.shape(&[p, p + vec2((a - 0.25).cos() * f, (a - 0.25).sin()) * 5.0, p + vec2(a.cos() * f, a.sin()) * 8.0, p + vec2((a + 0.3).cos() * f, (a + 0.3).sin()) * 5.0], self.tail[if s < 0.0 { 0 } else { 1 }]);
        }
        let hip = at + vec2(0.0, -2.0);
        let neck = head + vec2(-0.8 * f, 4.0);
        // Dress of sea silk, from the neck to the hips.
        c.limb(neck + vec2(0.0, 1.4), 2.3, hip, 3.0, |t, s| if (t * 8.0) as i32 % 3 == 2 { self.tail[0] } else if s * f > 0.3 { self.tail[2] } else { self.tail[1] });
        c.limb(neck, 1.0, neck + vec2(0.0, 1.4), 1.2, |_, _| dim(self.skin, 0.86));
        c.limb(neck + vec2(-1.6 * f, 2.2), 1.1, hip + vec2(-4.2 * f, 1.2), 0.9, |t, _| if t < 0.3 { self.tail[2] } else { dim(self.skin, 0.84) });
        if self.harp {
            let h = hip + vec2(5.0 * f, -1.0);
            let top = h + vec2(3.0 * f, -13.0);
            c.limb(h, 1.1, h + vec2(5.0 * f, -9.0), 1.0, |_, s| if s > 0.0 { ink(255, 226, 120) } else { ink(206, 140, 50) });
            c.limb(h + vec2(5.0 * f, -9.0), 1.0, top + vec2(-4.0 * f, 0.0), 1.0, |_, _| ink(255, 210, 96));
            for i in 0..4 {
                let k = i as f32 / 4.0;
                let sway = if (self.beats + i).is_multiple_of(4) { self.hand.x } else { 0.0 };
                let (a, b) = (h + vec2((1.0 + 4.0 * k) * f, -2.0 - 6.0 * k), top + vec2((-3.0 + 4.0 * k) * f, 1.0 + 2.0 * k));
                c.line(a, (a + b) * 0.5 + vec2(sway, 0.0), shine(255, 250, 220));
                c.line((a + b) * 0.5 + vec2(sway, 0.0), b, shine(255, 250, 220));
            }
        }
        // Head: hair at the back, face, fringe, a shell.
        c.oval(head + vec2(-0.8 * f, -0.6), 4.3, 4.6, |_, v| Some(if v < -0.4 { self.locks[0] } else { self.locks[1] }));
        c.oval(head + vec2(0.9 * f, 0.7), 3.2, 3.5, |_, _| Some(self.skin));
        let (x, y) = (head.x as i32, head.y as i32);
        let d = f as i32;
        for i in 0..5 {
            c.put(x + d * (i - 1), y - 3 + (i == 4) as i32, self.locks[usize::from(i > 2)]);
            c.put(x + d * (i - 1), y - 2 + (i == 4) as i32, self.locks[1]);
        }
        let blink = hash((time * 4.0 + self.seed * 50.0) as i32) > 0.95;
        for e in [1, 3] {
            c.put(x + d * e, y + 1, if blink { dim(self.skin, 0.7) } else { ink(40, 34, 60) });
            if !blink {
                c.put(x + d * e, y, ink(40, 34, 60));
            }
        }
        c.put(x, y + 2, mix_ink(self.skin, ink(255, 110, 130), 0.5));
        c.put(x + d * 4, y + 2, mix_ink(self.skin, ink(255, 110, 130), 0.4));
        let open = (self.mouth * 2.6) as i32;
        c.rect(x + if d > 0 { 2 } else { -2 }, y + 3, 1 + open.min(1), 1 + open.min(2), ink(196, 52, 84));
        c.rect(x - 2 * d - 1, y - 4, 3, 2, ink(255, 244, 226));
        c.put(x - 2 * d, y - 3, ink(255, 170, 190));
        for h in self.hair.iter().skip(3) {
            for (i, p) in h.p.windows(2).enumerate() {
                let r = 1.4 - 0.15 * i as f32;
                c.limb(p[0], r, p[1], r - 0.12, |_, s| if s < 0.0 { self.locks[0] } else { self.locks[1] });
            }
        }
        let reach = hip + vec2((6.6 + 1.6 * self.hand.x) * f, -6.6 - 2.0 * self.hand.x);
        let hand = if self.harp { hip + vec2((6.0 + 1.2 * self.hand.x) * f, -7.0) } else { reach };
        let elbow = (neck + vec2(1.4 * f, 2.6) + hand) * 0.5 + vec2(0.0, 2.2);
        c.limb(neck + vec2(1.4 * f, 2.4), 1.2, elbow, 1.0, |t, _| if t < 0.7 { self.tail[1] } else { self.skin });
        c.limb(elbow, 1.0, hand, 0.9, |_, _| self.skin);
    }
}

#[derive(Default)]
pub struct Mermaids {
    age: f32,
    rock: Option<Land>,
    choir: Vec<Mermaid>,
    arrived: bool,
    /// Seconds they have been singing, and how many have jumped so far.
    sung: f32,
    jumped: usize,
    notes: usize,
    prize: Prize,
    leaving: bool,
}

impl Mermaids {
    fn base(&self, w: &World) -> Option<Vec2> {
        let r = self.rock.as_ref()?;
        Some(vec2(w.sea.column(r.world, r.scale), w.sea.row(r.scale) + 1.0))
    }
}

impl Act for Mermaids {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        let rosy = Look { stars: 0.5, puffs: 0.8, ..look::DUSK };
        let evening = [rosy, look::GOLD][w.rng.below(2)];
        w.turn_to(evening, 6.0);
        w.want = Weather { swell: 0.05, chop: 0.20, front: 0.0, mirror: 0.8, glow: 0.25, horizon: 0.44, line: 0.60 };
        let region = [Region::Reef, Region::Ruins][w.rng.below(2)];
        w.deep.enter(region, &w.sea, w.w);
        w.deep.height = 1.0;
        w.scenery(&[(Shape::Stack, 0.98, 0.52, 100.0), (Shape::Arch, 0.10, 0.30, 70.0), (Shape::Palms, 0.66, 0.20, 74.0)]);
        w.shores.clear();
        w.pace = 34.0;
        w.wind = 40.0;
        w.rain = 0.0;
        w.snow = 0.0;
        w.ship.furl = 0.0;
        w.goal = 36.0;
        // The rock they sit on is made to measure.
        let steps = [(8.0f32, 9.0f32), (22.0, 21.0), (40.0, 30.0), (60.0, 25.0), (80.0, 13.0), (98.0, 6.0)];
        let (picture, base) = ledge(&steps, 110, &mut w.rng);
        let world = w.sea.world(w.w + 90.0, 0.94);
        let mut rock = Land::new(Shape::Coast, world, 0.94, 40.0, &mut w.rng);
        rock.picture = picture;
        rock.base = base;
        self.rock = Some(rock);
        let first = w.rng.below(4);
        let harp = w.rng.below(3);
        for (i, seat) in [vec2(-24.0, 22.0), vec2(-4.0, 31.0), vec2(16.0, 26.0)].into_iter().enumerate() {
            let mut m = Mermaid::new(seat, if i == 2 { 1.0 } else { -1.0 }, first + i, 0.2 + 0.31 * i as f32);
            m.harp = i == harp;
            self.choir.push(m);
        }
        w.cat_to(24.0, 26.0);
        for _ in 0..2 {
            w.add_shoal(10);
        }
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        let Some(base) = self.base(w) else { return };
        // The ship stops by itself, right where they want it.
        let far = base.x - (w.right() - 6.0);
        w.pace = (far * 0.9).clamp(0.0, 40.0);
        if far < 24.0 {
            self.arrived = true;
        }
        w.ship.furl = if far < 60.0 { 1.0 } else { 0.0 };
        let time = w.time;
        let foam = tone(w.look.sea[5]);
        if self.arrived {
            self.sung += dt;
        }
        // One after the other gets into the water, on the beat, and comes home before the end.
        let party = self.sung > 6.5 && t.left() > 8.5;
        if party && a.beat && self.jumped < self.choir.len() {
            let m = &mut self.choir[self.jumped];
            let seat = base + vec2(m.seat.x, -m.seat.y);
            m.dive(seat);
            self.jumped += 1;
        }
        for m in &mut self.choir {
            let seat = base + vec2(m.seat.x, -m.seat.y);
            if let Some(s) = &mut m.swim {
                s.home = t.left() < 7.5;
                if !m.paddle(w, t, time, seat, foam) {
                    continue;
                }
            }
            m.step(dt, t, seat, time);
        }
        let singers = self.choir.iter().filter(|m| m.swim.is_none()).count();
        if (a.beat || a.snare) && singers > 0 {
            let i = self.notes % singers;
            self.notes += 1;
            let Some(m) = self.choir.iter().filter(|m| m.swim.is_none()).nth(i) else { return };
            let from = m.head(base + vec2(m.seat.x, -m.seat.y)) + vec2(4.0 * m.face, -2.0);
            let v = vec2(-22.0 - 10.0 * w.rng.unit(), -14.0 + 6.0 * w.rng.signed());
            w.bits.add(Bit::Note, from, v, 5.0, 1.0, [shine(255, 170, 210), shine(255, 226, 140), shine(150, 236, 255)][self.notes % 3]);
        }
        if w.rng.rate(1.6, dt) {
            let p = base + vec2(w.rng.signed() * 44.0, -30.0 * w.rng.unit());
            w.bits.add(Bit::Petal, p, vec2(-14.0, -4.0), 5.0, 1.0, ink(255, 170, 200));
        }
        if w.on_post() {
            w.captain.face = 1.0;
            // Who sings out there?
            w.captain.prop = if self.arrived { Prop::None } else { Prop::Spyglass };
            w.captain.pose = if !self.arrived {
                Pose::Look
            } else if (self.age * 0.5).sin() > 0.0 {
                Pose::Wave
            } else {
                Pose::Dance
            };
        }
        if !w.cat_busy() {
            // It has only eyes for the tails.
            w.cat.eye_on = vec2(base.x - w.ship.at.x, 6.0);
            w.cat.mood = if a.pulse > 0.6 { Purr::Dance } else { Purr::Sit };
        }
        if (t.to_peak() < 0.0 || t.left() < 7.0) && self.arrived && !self.prize.sent() {
            self.prize.send(PINK, base + vec2(-4.0, -56.0), 2.6, 44.0);
        }
        if self.prize.step(w, dt) {
            w.ship.garland = 1.0;
            let at = w.ship.place(0.0, 20.0);
            w.bits.burst(&mut w.rng, Bit::Petal, at, 60.0, 34, 5.0, |r| if r > 0.6 { ink(255, 236, 240) } else { ink(255, 140, 180) });
        }
        let line = w.sea.y(base.x);
        w.glow(vec2(base.x - 6.0, line - 34.0), 44.0, shine(255, 150, 170), 0.12 + 0.12 * a.pulse);
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if !self.leaving {
            self.leaving = true;
            self.prize.settle(w, PINK);
            w.ship.garland = 1.0;
            w.ship.furl = 0.0;
            w.goal = -33.0;
            w.captain.prop = Prop::None;
        }
        let Some(base) = self.base(w) else { return true };
        let time = w.time;
        let foam = tone(w.look.sea[5]);
        for m in &mut self.choir {
            let seat = base + vec2(m.seat.x, -m.seat.y);
            if let Some(s) = &mut m.swim {
                // Too late for the rock: down into the deep.
                s.home = false;
                if s.wet {
                    s.v.y += 260.0 * t.dt;
                }
                m.paddle(w, t, time, seat, foam);
            } else {
                m.step(t.dt, t, seat, time);
            }
        }
        if let Some(r) = &mut self.rock {
            r.seen -= 0.22 * t.dt;
            if r.seen <= 0.0 || base.x < -70.0 {
                self.rock = None;
            }
        }
        self.rock.is_none()
    }

    fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World, at: Layer) {
        if at == Layer::Front {
            let mut l = light(&w.look, 1.0);
            l.alpha = self.rock.as_ref().map_or(1.0, |r| r.seen.clamp(0.0, 1.0));
            for m in &self.choir {
                let Some(s) = &m.swim else { continue };
                scrap.resize(112, 112);
                scrap.clear();
                let off = vec2((s.p.x - 56.0).floor(), (s.p.y - 56.0).floor());
                m.draw_swim(scrap, off, w.time);
                c.paste_with(scrap, off.x as i32, off.y as i32, &l, |x, y, i| {
                    let d = y as f32 - w.sea.y(x as f32);
                    Some(if d > 0.0 { sunk(i, &w.look, d * 0.45) } else { i })
                });
            }
            return;
        }
        if at != Layer::Back {
            return;
        }
        let (Some(rock), Some(base)) = (&self.rock, self.base(w)) else { return };
        rock.draw(c, scrap, &w.look, base.x, base.y, 0.0, w.time, 0.0);
        let mut l = light(&w.look, 1.0);
        l.alpha = rock.seen.clamp(0.0, 1.0);
        const PAD: Vec2 = vec2(34.0, 44.0);
        for m in self.choir.iter().filter(|m| m.swim.is_none()) {
            let seat = base + vec2(m.seat.x, -m.seat.y);
            scrap.resize(68, 74);
            scrap.clear();
            // Drawn at its real place, moved into the small picture.
            let off = vec2((seat.x - PAD.x).floor(), (seat.y - PAD.y).floor());
            let mut here = m.shifted(off);
            here.seat = m.seat;
            here.draw(scrap, seat - off, w.time);
            c.paste(scrap, off.x as i32, off.y as i32, &l);
        }
        // Their light on the water in front of the rock.
        let row = base.y as i32 + 1;
        for x in (base.x - 46.0) as i32..(base.x + 46.0) as i32 {
            if noise1(x as f32 * 0.31 + w.time * 1.6) > 0.25 {
                c.mix(x, row + 1 + (x & 1), tone(w.look.sea[4]), 0.5);
            }
        }
    }
}

impl Mermaid {
    /// Copy whose hair is measured from another corner.
    fn shifted(&self, off: Vec2) -> Self {
        let mut hair = self.hair.clone();
        for h in &mut hair {
            h.shift(-off);
        }
        Self { hair, swim: None, locks: self.locks, tail: self.tail, lean: self.lean, fluke: self.fluke, hand: self.hand, ..*self }
    }
}
