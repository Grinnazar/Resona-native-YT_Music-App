//! Nothing to do but fish, next to somebody who is much better at it. Until something really big
//! bites.

use egui::{vec2, Vec2};

use super::{Act, Layer, Prize, GOLD};
use crate::progress_bar::scene::rng::{ease, lerp, noise1};
use crate::tale::canvas::{ink, mix_ink, shine, Canvas, Ink};
use crate::tale::cloth::{Chain, Pull};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::deep::Region;
use crate::tale::voyage::folk::{Pose, Purr};
use crate::tale::voyage::life::{draw_fish, sunk, FISH};
use crate::tale::voyage::look;
use crate::tale::voyage::rival::{Mood, Rival};
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::World;
use crate::tale::Tick;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Catch {
    Fish(usize, f32),
    Boot,
    Crab,
    Bottle,
    Giant,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Play {
    /// The hook sinks and waits.
    Wait(f32),
    /// Something comes closer.
    Come(Catch, Vec2),
    /// It hangs on the hook and fights.
    Fight(Catch, f32),
    /// Flying aboard.
    Fly(Catch, Vec2, Vec2),
    /// The giant drags the whole ship along, then leaps.
    Drag(f32),
    Leap(Vec2, Vec2, f32),
}

pub struct Fishing {
    age: f32,
    play: Play,
    line: Option<Chain>,
    hook: Vec2,
    pull: f32,
    caught: Vec<Catch>,
    giant_done: bool,
    prize: Prize,
    leaving: f32,
    thief: bool,
    rival: Option<Rival>,
}

impl Default for Fishing {
    fn default() -> Self {
        Self { age: 0.0, play: Play::Wait(1.4), line: None, hook: Vec2::ZERO, pull: 0.0, caught: Vec::new(), giant_done: false, prize: Prize::default(), leaving: 0.0, thief: false, rival: None }
    }
}

const SEAT: f32 = 38.0;
const GOLDEN: [Ink; 3] = [ink(255, 246, 190), ink(255, 196, 66), ink(214, 116, 40)];

impl Fishing {
    /// Tip of the rod; it bends with the pull.
    fn rod(&self, w: &World) -> (Vec2, Vec2) {
        let foot = w.ship.place(w.post, 24.5);
        let hand = w.captain.hand(foot, vec2(0.0, -1.0));
        let bend = self.pull;
        (hand, hand + vec2(25.0 + 3.0 * bend, -19.0 + 17.0 * bend))
    }

    fn active(&self) -> bool {
        self.leaving <= 0.0
    }
}

impl Act for Fishing {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        let looks = [look::DAY, look::GOLD, look::DUSK, look::NIGHT, look::DAWN];
        let look = looks[w.rng.below(looks.len())];
        w.turn_to(look, 7.0);
        w.want = Weather { swell: 0.035, chop: 0.16, front: 0.0, mirror: 0.9, horizon: 0.40, line: 0.55, ..Default::default() };
        let region = [Region::Kelp, Region::Reef, Region::Ruins][w.rng.below(3)];
        w.deep.enter(region, &w.sea, w.w);
        w.deep.height = 0.95;
        w.pace = 5.0;
        w.wind = 26.0;
        w.rain = 0.0;
        w.ship.furl = 1.0;
        w.goal = SEAT;
        for _ in 0..3 {
            let n = 7 + w.rng.below(8);
            w.add_shoal(n);
        }
        w.cat_to(28.0, 26.0);
        self.rival = Some(Rival::new(w));
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        if let Some(r) = &mut self.rival {
            r.step(w, t);
        }
        if !w.on_post() {
            return;
        }
        w.captain.face = 1.0;
        w.captain.pose = Pose::Fish(self.pull);
        let (_, tip) = self.rod(w);
        let line = self.line.get_or_insert_with(|| Chain::new(12, 3.0, tip, vec2(0.3, 1.0)));
        let depth = w.sea.y(tip.x) + 40.0 + 6.0 * noise1(self.age * 0.5);
        // What the hook does decides where the line goes.
        let (mut goal, mut tug) = (vec2(tip.x + 3.0, depth), 0.0);
        let mut next;
        match self.play {
            Play::Wait(left) => {
                next = Play::Wait(left - dt);
                if left <= 0.0 {
                    let big = !self.giant_done && (t.left() < 13.0 || t.to_peak() < 0.0);
                    let r = w.rng.unit();
                    let what = if big { Catch::Giant } else if r < 0.12 { Catch::Boot } else if r < 0.24 { Catch::Crab } else if r < 0.34 { Catch::Bottle } else { Catch::Fish(w.rng.below(FISH.len()), w.rng.range(1.2, 2.0)) };
                    let from = match what {
                        Catch::Boot | Catch::Bottle | Catch::Crab => vec2(self.hook.x + 6.0, w.h + 8.0),
                        Catch::Giant => vec2(-40.0, self.hook.y + 20.0),
                        _ => vec2(self.hook.x + 90.0, self.hook.y + w.rng.signed() * 18.0),
                    };
                    next = Play::Come(what, from);
                }
            }
            Play::Come(what, p) => {
                let speed = if what == Catch::Giant { 46.0 } else { 34.0 };
                let d = self.hook - p;
                let close = d.length() < 4.0;
                let q = if close { self.hook } else { p + d.normalized() * speed * dt };
                next = Play::Come(what, q);
                // It bites on the beat.
                if close && (a.snare || a.kick || a.beat) {
                    next = if what == Catch::Giant { Play::Drag(0.0) } else { Play::Fight(what, 0.0) };
                    w.bits.burst(&mut w.rng, Bit::Bubble, self.hook, 16.0, 7, 2.5, |_| ink(200, 230, 240));
                }
            }
            Play::Fight(what, k) => {
                let k = k + dt;
                tug = 0.62 + 0.25 * noise1(self.age * 6.0);
                let up = (k / 1.5).min(1.0);
                goal = vec2(tip.x + 9.0 * noise1(self.age * 3.0), lerp(depth, w.sea.y(tip.x) + 3.0, up));
                next = Play::Fight(what, k);
                if k > 1.5 {
                    let at = vec2(goal.x, w.sea.y(goal.x));
                    w.bits.splash(&mut w.rng, at, 4.0, 75.0, 16, crate::tale::canvas::tone(w.look.sea[5]));
                    w.sea.dent(at.x, 7.0, 60.0);
                    next = Play::Fly(what, at, vec2(-34.0, -112.0));
                }
            }
            Play::Fly(what, p, v) => {
                let v = v + vec2(0.0, 190.0 * dt);
                let p = p + v * dt;
                goal = p;
                next = Play::Fly(what, p, v);
                let deck = w.ship.place(14.0, 14.0);
                if v.y > 0.0 && p.y > deck.y - 2.0 || p.x < deck.x {
                    if let Catch::Fish(kind, _) = what {
                        // Sometimes the cat is faster.
                        if !self.thief && w.rng.chance(0.4) {
                            self.thief = true;
                            w.cat.fish = Some(FISH[kind].0[1]);
                            w.cat_to(-22.0, 32.0);
                        }
                    }
                    self.caught.push(what);
                    if let (Some(r), Catch::Boot | Catch::Bottle) = (&mut self.rival, what) {
                        r.feel(Mood::Laugh, 2.2);
                    }
                    next = Play::Wait(w.rng.range(0.8, 2.2));
                }
            }
            Play::Drag(k) => {
                let k = k + dt;
                tug = 1.0 + 0.2 * noise1(self.age * 9.0);
                goal = vec2(w.ship.at.x + 26.0 + 16.0 * noise1(self.age * 1.7), depth + 4.0 + 10.0 * noise1(self.age * 2.1));
                w.pace = 74.0;
                w.ship.tilt -= 0.24 * dt;
                w.cat.mood = Purr::Scared;
                next = Play::Drag(k);
                if let Some(r) = &mut self.rival {
                    r.feel(if k < 0.7 { Mood::Stare } else { Mood::Surf }, 9.0);
                }
                if k > 2.2 && (a.drop > 0.0 || a.kick && k > 3.0) || k > 5.0 {
                    let at = vec2(w.ship.at.x - 34.0, w.sea.y(goal.x));
                    // Right over the whole picture, down before the bow of the other one.
                    let far = self.rival.as_ref().map_or(200.0, |r| r.x().min(w.w - 20.0) - 40.0) - at.x;
                    next = Play::Leap(at, vec2(far / 2.55, -196.0), 0.0);
                    if let Some(r) = &mut self.rival {
                        r.feel(Mood::Stare, 9.0);
                    }
                    w.bits.splash(&mut w.rng, at, 13.0, 150.0, 60, crate::tale::canvas::tone(w.look.sea[5]));
                    w.sea.dent(at.x, 16.0, 190.0);
                    w.shake = 3.0;
                }
            }
            Play::Leap(p, v, k) => {
                let v = v + vec2(0.0, 150.0 * dt);
                let p = p + v * dt;
                let k = k + dt;
                goal = tip + vec2(8.0, 20.0);
                w.pace = 5.0;
                if w.rng.rate(60.0, dt) {
                    let q = p + vec2(w.rng.signed() * 16.0, w.rng.signed() * 8.0);
                    w.bits.add(Bit::Spark, q, vec2(0.0, 0.0), 0.9, 1.0, shine(255, 220, 110));
                }
                w.glow(p, 34.0, shine(255, 190, 70), 0.5);
                next = Play::Leap(p, v, k);
                if v.y > 0.0 && p.y > w.sea.y(p.x) {
                    w.bits.splash(&mut w.rng, p, 15.0, 130.0, 50, crate::tale::canvas::tone(w.look.sea[5]));
                    w.sea.dent(p.x, 18.0, 210.0);
                    w.cat.mood = Purr::Sit;
                    self.giant_done = true;
                    if let Some(r) = &mut self.rival {
                        r.drench(w);
                        r.feel(Mood::Cheer, 5.5);
                    }
                    self.prize.send(GOLD, p + vec2(0.0, -30.0), 1.6, 40.0);
                    next = Play::Wait(2.5);
                }
            }
        }
        self.play = next;
        ease(&mut self.pull, tug, 0.10, dt);
        let quick = if matches!(self.play, Play::Fly(..)) { 0.02 } else { 0.28 };
        let mut hook = self.hook;
        if hook == Vec2::ZERO {
            hook = tip;
        }
        ease(&mut hook.x, goal.x, quick, dt);
        ease(&mut hook.y, goal.y, quick, dt);
        self.hook = hook;
        let long = (hook - tip).length();
        line.link = (long / 10.6).clamp(1.0, 9.0);
        line.step(dt, tip, &Pull { gravity: 90.0, drag: 3.0, ..Default::default() }, self.age);
        // The far end belongs to the hook.
        let last = (line.p.len() - 1) as f32;
        let slack = (1.0 - self.pull).clamp(0.0, 1.0) * 0.55;
        for (i, p) in line.p.iter_mut().enumerate() {
            let k = i as f32 / last;
            let to = tip + (hook - tip) * k;
            *p += (to - *p) * (1.0 - slack * (1.0 - k));
        }
        if self.prize.step(w, dt) {
            w.ship.big_fish = true;
        }
        if !w.cat_busy() && w.cat.mood == Purr::Sit {
            w.cat.eye_on = self.hook - w.ship.at;
            if w.rng.rate(0.10, dt) {
                w.cat.fish = None;
                let spot = [vec2(28.0, 26.0), vec2(4.0, 16.0), vec2(-22.0, 32.0)][w.rng.below(3)];
                w.cat_to(spot.x, spot.y);
            }
        }
        if w.shoals.len() < 3 {
            w.add_shoal(9);
        }
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if self.leaving == 0.0 {
            w.ship.furl = 0.0;
            w.goal = -33.0;
            w.cat.fish = None;
            for s in &mut w.shoals {
                s.leaving = true;
            }
            self.prize.settle(w, GOLD);
            w.ship.big_fish = true;
            if let Some(r) = &mut self.rival {
                r.leave();
            }
        }
        self.leaving += t.dt;
        self.rival.as_mut().is_none_or(|r| {
            r.step(w, t);
            r.gone(w)
        })
    }

    fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World, at: Layer) {
        if let (Layer::Front, Some(r)) = (at, &self.rival) {
            r.draw(c, scrap, w);
        }
        let fish = |c: &mut Canvas, p: Vec2, dir: Vec2, what: Catch, wet: bool| {
            let depth = if wet { (p.y - w.sea.y(p.x)).max(0.0) } else { 0.0 };
            let col = |i: Ink| if wet { sunk(i, &w.look, depth) } else { i };
            match what {
                Catch::Fish(kind, size) => {
                    let (inks, len) = FISH[kind];
                    draw_fish(c, p, dir, len * size, len * size * 0.55, inks.map(col), (self.age * 14.0).sin(), 0.4);
                }
                Catch::Giant => draw_fish(c, p, dir, 46.0, 25.0, if wet { GOLDEN.map(|i| mix_ink(i, col(i), 0.45)) } else { GOLDEN }, (self.age * 9.0).sin(), 0.8),
                Catch::Boot => {
                    let (a, b) = (col(ink(116, 82, 66)), col(ink(70, 50, 50)));
                    let (x, y) = (p.x as i32, p.y as i32);
                    c.rect(x - 2, y, 4, 6, a);
                    c.rect(x - 2, y + 5, 8, 3, a);
                    c.rect(x - 2, y + 8, 8, 1, b);
                    c.rect(x - 2, y, 4, 1, b);
                }
                Catch::Crab => {
                    let (a, b) = (col(ink(240, 96, 70)), col(ink(170, 50, 52)));
                    c.oval(p + vec2(0.0, 3.0), 5.0, 3.2, |_, v| Some(if v < 0.0 { a } else { b }));
                    for s in [-1.0f32, 1.0] {
                        let snap = 1.5 * (self.age * 8.0).sin();
                        c.limb(p + vec2(4.0 * s, 1.5), 0.8, p + vec2(7.0 * s, -2.0 + snap), 1.6, |_, _| a);
                        for i in 0..3 {
                            c.line(p + vec2(3.5 * s, 4.0 + i as f32), p + vec2((6.5 + i as f32) * s, 7.0 + i as f32 * 0.5), b);
                        }
                        c.put((p.x + 1.6 * s) as i32, p.y as i32 - 1, ink(20, 16, 24));
                    }
                }
                Catch::Bottle => {
                    let (a, b) = (col(ink(120, 200, 150)), col(ink(230, 214, 170)));
                    c.limb(p + vec2(0.0, 2.0), 2.2, p + vec2(3.0, 7.0), 2.2, |_, s| if s > 0.2 { a } else { b });
                    c.limb(p, 0.8, p + vec2(0.0, 2.0), 0.9, |_, _| a);
                }
            }
        };
        match at {
            Layer::Under => match self.play {
                Play::Come(what, p) => fish(c, p, self.hook - p, what, true),
                Play::Fight(what, _) => fish(c, self.hook + vec2(1.0, 3.0), vec2(-0.2, -1.0), what, true),
                Play::Drag(_) => {
                    fish(c, self.hook + vec2(-20.0, 3.0), vec2(1.0, 0.25 * noise1(self.age * 4.0) - 0.1), Catch::Giant, true);
                }
                _ => {}
            },
            Layer::Front if self.active() => {
                match self.play {
                    Play::Fly(what, p, v) => fish(c, p, v, what, false),
                    Play::Leap(p, v, _) => fish(c, p, v, Catch::Giant, p.y > w.sea.y(p.x)),
                    _ => {}
                }
                if let Some(line) = &self.line {
                    let (hand, tip) = self.rod(w);
                    // The rod is a curve that gives way.
                    let mut last = hand - vec2(4.0, -3.0);
                    for i in 1..=8 {
                        let k = i as f32 / 8.0;
                        let q = hand + (tip - hand) * k - vec2(0.0, (4.0 + 11.0 * self.pull) * k * (1.0 - k) * 2.0);
                        c.line(last, q, if i < 4 { ink(156, 104, 66) } else { ink(210, 160, 100) });
                        last = q;
                    }
                    let thread = mix_ink(w.water(), ink(240, 244, 250), 0.6);
                    for p in line.p.windows(2) {
                        c.walk(p[0], p[1], |c, x, y| c.mix(x, y, thread, 0.75));
                    }
                    let x = line.p.iter().find(|p| p.y > w.sea.y(p.x) - 1.0).map(|p| p.x);
                    if let (Some(x), Play::Wait(_) | Play::Come(..)) = (x, self.play) {
                        // Float: dips when something bites.
                        let dip = if matches!(self.play, Play::Come(_, p) if (p - self.hook).length() < 8.0) { 1.5 } else { 0.0 };
                        let y = w.sea.y(x) + dip;
                        c.rect(x as i32 - 1, y as i32 - 2, 3, 2, ink(236, 70, 62));
                        c.rect(x as i32 - 1, y as i32, 3, 2, ink(250, 248, 240));
                    }
                }
            }
            _ => {}
        }
    }

    fn aboard(&self, c: &mut Canvas, at: &dyn Fn(f32, f32) -> Vec2, _up: Vec2) {
        // The barrel fills up.
        let p = at(12.0, 10.0);
        let n = self.caught.len().min(5) as i32;
        for i in 0..n {
            let what = self.caught[self.caught.len() - 1 - i as usize];
            let col = match what {
                Catch::Fish(k, _) => FISH[k].0[1],
                Catch::Boot => ink(116, 82, 66),
                Catch::Crab => ink(240, 96, 70),
                _ => ink(120, 200, 150),
            };
            let (x, y) = (p.x as i32 - 3 + i * 2, p.y as i32 - 10 - (i % 2) * 2);
            c.rect(x, y, 2, 4, col);
            c.rect(x - 1, y - 1, 4, 1, col);
        }
        c.rect(p.x as i32 - 5, p.y as i32 - 8, 11, 9, ink(166, 112, 68));
        for dy in [-7, -2] {
            c.rect(p.x as i32 - 5, p.y as i32 + dy, 11, 1, ink(92, 78, 82));
        }
        c.rect(p.x as i32 - 5, p.y as i32 - 8, 2, 9, ink(120, 78, 56));
    }
}
