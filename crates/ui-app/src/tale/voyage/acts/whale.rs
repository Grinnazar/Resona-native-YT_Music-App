//! The great whale. Sings below the ship, and at the biggest moment of the song it flies. Later it
//! takes off for good: with its calf it swims up through the night and becomes stars.

use egui::{vec2, Vec2};

use super::{Act, Layer, Prize, WHITE};
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep};
use crate::tale::canvas::{bayer, ink, shine, tone, Canvas, Ink};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::deep::Region;
use crate::tale::voyage::folk::{Pose, Purr};
use crate::tale::voyage::life::{sunk, Whale};
use crate::tale::voyage::look::{self, Look};
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::World;
use crate::tale::Tick;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Swims below, back and forth.
    Below,
    /// Seconds since it turned upwards; it breaks the surface at [`UP`].
    Leap(f32),
    /// Rests beside us and blows, for that many seconds.
    Rest(f32),
    /// Swims up through the air.
    Fly(f32),
}

/// Seconds from the deep to the surface.
const UP: f32 = 1.3;
/// Seconds it takes to swim up to the stars, and how many of them it is below before.
const FLY: f32 = 11.2;
const DIVE: f32 = 2.6;

pub struct Leviathan {
    age: f32,
    whale: Option<Whale>,
    calf: Option<Whale>,
    /// The calf is in the air.
    hop: bool,
    stage: Stage,
    rings: Vec<(Vec2, f32)>,
    prize: Prize,
    /// 1 = made of flesh, 0 = only stars are left.
    solid: f32,
    leaving: f32,
}

impl Default for Leviathan {
    fn default() -> Self {
        Self { age: 0.0, whale: None, calf: None, hop: false, stage: Stage::Below, rings: Vec::new(), prize: Prize::default(), solid: 1.0, leaving: 0.0 }
    }
}

/// Clear night with a moon that fills half the sky.
fn moonlit() -> Look {
    Look { orb_r: 34.0, orb_at: [0.80, 0.52], puffs: 0.35, halo: [0.40, 0.52, 0.72], ..look::NIGHT }
}

impl Leviathan {
    /// What goes on around it: the captain, the gift, the night itself.
    fn night(&mut self, w: &mut World, dt: f32) {
        if w.on_post() {
            w.captain.face = 1.0;
            w.captain.pose = match self.stage {
                Stage::Below => Pose::Stand,
                Stage::Leap(s) if s > UP => Pose::Cheer,
                Stage::Fly(s) if s > 1.0 && s < 4.0 => Pose::Point,
                _ => Pose::Wave,
            };
        }
        self.prize.step(w, dt);
        if w.rng.rate(2.0, dt) {
            let p = vec2(w.rng.range(0.0, w.w), w.rng.range(w.sea.line + 12.0, w.h));
            w.bits.add(Bit::Mote, p, Vec2::ZERO, 4.0, 1.0, shine(96, 220, 230));
        }
        // The more of it has become stars, the more of them fall.
        if w.rng.rate(if self.whale.is_none() { 0.9 } else { 0.12 }, dt) {
            w.sky.shooting_star(w.w, w.h);
        }
    }

    /// Dives, comes up at the edge of the picture, swims around the moon and across the sky, and
    /// turns into stars over the ship.
    fn fly(&mut self, w: &mut World, t: &Tick, whale: &mut Whale, s: f32, foam: Ink) {
        let dt = t.dt;
        self.stage = Stage::Fly(s + dt);
        if s < DIVE {
            whale.v += (vec2(-26.0, 84.0) - whale.v) * (1.5 * dt).min(1.0);
            whale.stars += (0.4 - whale.stars) * dt;
            whale.step(dt);
            if s + dt >= DIVE {
                *whale = Whale::new(vec2(w.w - 40.0, w.h + 24.0), vec2(6.0, -90.0), 0.86);
                whale.back = 1.0;
                if let Some(calf) = &mut self.calf {
                    let color = calf.color;
                    *calf = Whale::new(vec2(w.w - 12.0, w.h + 150.0), vec2(0.0, -90.0), calf.size);
                    calf.color = color;
                }
            }
            return;
        }
        let top = w.sea.horizon * 0.10;
        let end = vec2(w.left() - 40.0, top + 18.0);
        let goal = if whale.p.y > w.sea.horizon * 0.72 {
            vec2(w.w - 27.0, w.sea.horizon * 0.5)
        } else if whale.p.x > w.right() {
            vec2(w.right() - 30.0, top + 15.0)
        } else {
            end
        };
        let far = (end - whale.p).length();
        // Takes all the time the song still gives it.
        let way = (goal - whale.p).length() + (end - goal).length() + if whale.p.y > w.sea.horizon * 0.72 { 50.0 } else { 0.0 };
        let speed = (way / (t.left() - 4.4).max(0.5)).clamp(56.0, 104.0) * smoothstep(-20.0, 70.0, far) + 4.0;
        whale.v += ((goal - whale.p).normalized() * speed - whale.v) * (2.3 * dt).min(1.0);
        whale.size += (0.62 - whale.size) * (0.20 * dt);
        whale.stars = 1.0 + 0.5 * t.audio.pulse;
        whale.step(dt);
        let line = w.sea.y((w.w - 36.0).min(whale.p.x.max(0.0)));
        // The sea runs off its belly.
        if s < 9.0 && w.rng.rate(130.0, dt) {
            let (p, d) = whale.spine(w.rng.range(0.05, 0.95));
            if p.y < line {
                let kind = if w.rng.chance(0.4) { Bit::Mote } else { Bit::Drop };
                let off = vec2(-d.y, d.x) * w.rng.signed() * 14.0;
                w.bits.add(kind, p + off, vec2(w.rng.signed() * 10.0, 8.0), 2.4, 1.0, if kind == Bit::Mote { shine(150, 236, 255) } else { foam });
            }
        }
        let (nose, tail) = (whale.p, whale.spine(0.98).0);
        if nose.y < line && tail.y > line - 4.0 && w.rng.rate(14.0, dt) {
            let at = vec2(w.w - 36.0 + w.rng.signed() * 18.0, line);
            w.bits.splash(&mut w.rng, at, 9.0, 120.0, 16, foam);
            w.sea.dent(at.x, 14.0, 60.0);
        }
        w.glow(whale.spine(0.30).0, 62.0, shine(110, 200, 255), 0.30 * self.solid);
        if far < 50.0 || t.left() < 2.8 {
            self.solid = (self.solid - 0.42 * dt).max(0.0);
            w.sky.whale = w.sky.whale.max(0.01);
            if w.rng.rate(60.0, dt) {
                let (p, d) = whale.spine(w.rng.range(0.0, 1.0));
                let off = vec2(-d.y, d.x) * w.rng.signed() * 14.0;
                w.bits.add(Bit::Mote, p + off, vec2(w.rng.signed() * 5.0, -w.rng.range(0.0, 8.0)), 2.2, 1.0, shine(190, 224, 255));
            }
            if self.solid < 0.4 {
                // One of its stars is for us.
                self.prize.send(WHITE, end + vec2(26.0, 6.0), 2.2, 8.0);
            }
        }
    }

    /// Where the body is `s` seconds after the start: up in front of the moon, a moment of silence
    /// in the air, then it falls on its back.
    fn leap(w: &World, s: f32) -> (Vec2, f32, f32) {
        let line = w.sea.line;
        let (x, top) = (w.right() + 8.0, line - 138.0);
        let up = -1.45;
        if s < UP {
            let k = s / UP;
            return (vec2(x + 6.0, lerp(w.h + 80.0, line, k * k * (1.6 - 0.6 * k))), up, 0.12);
        }
        let k = ((s - UP) / 1.7).min(1.0);
        let rise = 1.0 - (1.0 - k).powf(2.4);
        let high = vec2(x + 6.0 - 16.0 * rise, lerp(line, top, rise));
        if s < UP + 1.7 {
            return (high, up - 0.22 * rise, 0.12 + 0.10 * rise);
        }
        // Falls around its tail.
        let k = ((s - UP - 1.7) / 1.55).min(1.0);
        let k = 0.12 * k + 0.88 * k * k * k;
        let a = up - 0.22 - 1.42 * k;
        let foot = vec2(x + 2.0, line + 12.0) + vec2(34.0 * k, 4.0 * k);
        (foot + vec2(a.cos(), a.sin()) * 146.0 * (1.0 - 0.02 * k), a, 0.22 + 0.25 * k)
    }

    fn guide(&mut self, w: &mut World, t: &Tick, foam: Ink) {
        let (Some(calf), Some(mother)) = (&mut self.calf, &self.whale) else { return };
        let dt = t.dt;
        let line = w.sea.y(calf.p.x.clamp(0.0, w.w));
        if self.hop {
            calf.v.y += 150.0 * dt;
            if calf.p.y > line + 6.0 && calf.v.y > 0.0 {
                self.hop = false;
                let at = vec2(calf.p.x, line);
                w.bits.splash(&mut w.rng, at, 8.0, 80.0, 24, foam);
                w.sea.dent(at.x, 10.0, 110.0);
            }
        } else {
            let (side, _) = mother.spine(0.42);
            let mut to = side + vec2(-6.0 * mother.v.x.signum(), 26.0 + 5.0 * noise1(self.age * 0.6));
            if matches!(self.stage, Stage::Leap(_)) {
                to = vec2(w.w + 120.0, w.h - 30.0);
            }
            let flying = matches!(self.stage, Stage::Fly(_));
            if flying {
                // Beside its mother, a little lower.
                let (side, _) = mother.spine(0.66);
                to = side + vec2(0.0, 31.0 + 5.0 * noise1(self.age * 0.9));
            }
            let want = (to - calf.p) * if flying { 1.3 } else { 0.8 };
            calf.v += (want - calf.v) * (1.6 * dt).min(1.0);
            let seen = calf.p.x > w.right() - 40.0 && calf.p.x < w.w - 6.0;
            if matches!(self.stage, Stage::Rest(_)) && seen && (a_leap(t) || w.rng.rate(0.10, dt)) {
                self.hop = true;
                calf.v = vec2(-44.0 - 20.0 * w.rng.unit(), -108.0);
                let at = vec2(calf.p.x, line);
                w.bits.splash(&mut w.rng, at, 6.0, 70.0, 18, foam);
                w.sea.push(at.x, 9.0, 60.0);
            }
        }
        if calf.v.x.abs() > 4.0 {
            calf.back = if calf.v.x > 0.0 { -1.0 } else { 1.0 };
        }
        calf.stars = 0.4 + 0.6 * t.audio.pulse;
        calf.step(dt);
    }
}

fn a_leap(t: &Tick) -> bool {
    t.audio.drop > 0.0
}

impl Act for Leviathan {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        w.turn_to(moonlit(), 6.0);
        w.want = Weather { swell: 0.05, chop: 0.18, front: 0.0, mirror: 0.95, glow: 0.7, horizon: 0.42, line: 0.56 };
        w.deep.enter(Region::Bones, &w.sea, w.w);
        w.deep.height = 0.55;
        w.pace = 10.0;
        w.wind = 40.0;
        w.rain = 0.0;
        w.ship.furl = 0.0;
        w.goal = 34.0;
        let mut whale = Whale::new(vec2(w.w + 190.0, w.h - 44.0), vec2(-46.0, 0.0), 0.86);
        whale.stars = 0.7;
        self.whale = Some(whale);
        let mut calf = Whale::new(vec2(w.w + 260.0, w.h - 40.0), vec2(-46.0, 0.0), 0.33);
        calf.color = [ink(196, 214, 232), ink(98, 124, 168), ink(58, 78, 124)];
        self.calf = Some(calf);
        w.cat_to(28.0, 26.0);
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        let foam = tone(w.look.sea[5]);
        self.night(w, dt);
        let Some(mut whale) = self.whale.take() else { return };
        ease(&mut whale.stars, 0.45 + 0.75 * a.pulse + 0.4 * a.mid, 0.12, dt);
        match self.stage {
            Stage::Below => {
                // Long loops below the ship, nose always towards the way it swims.
                let deep = w.sea.line + 0.62 * (w.h - w.sea.line) + 9.0 * noise1(self.age * 0.3);
                let turn = if whale.v.x < 0.0 && whale.p.x < -150.0 { Some(1.0) } else if whale.v.x > 0.0 && whale.p.x > w.w + 170.0 { Some(-1.0) } else { None };
                if let Some(d) = turn {
                    let y = w.h - w.rng.range(26.0, 48.0);
                    whale = Whale::new(vec2(whale.p.x, y), vec2(50.0 * d, 0.0), whale.size);
                    whale.stars = 0.7;
                }
                whale.v.y += ((deep - whale.p.y) * 0.5 - whale.v.y) * dt;
                if a.beat && whale.p.x > 0.0 && whale.p.x < w.w {
                    self.rings.push((whale.spine(0.1).0, 0.0));
                }
                whale.back = if whale.v.x > 0.0 { -1.0 } else { 1.0 };
                whale.step(dt);
                if t.to_peak() < UP && self.age > 3.0 || t.left() < 14.0 {
                    whale = Whale::new(vec2(w.w, w.h + 80.0), vec2(0.0, -1.0), 1.0);
                    whale.back = 1.0;
                    self.stage = Stage::Leap(0.0);
                }
            }
            Stage::Leap(s) => {
                let next = s + dt;
                self.stage = Stage::Leap(next);
                let (p, angle, bend) = Self::leap(w, next);
                whale.pose(p, angle, bend);
                whale.idle(dt * 0.6);
                whale.stars = 1.1;
                let x = w.right() + 12.0;
                if s < UP {
                    w.sea.push(x, 24.0, 150.0 * dt * (1.0 + 3.0 * s));
                    w.glow(vec2(x, w.sea.line + 30.0), 60.0, shine(110, 220, 255), 0.5 * s);
                }
                if s < UP && next >= UP {
                    for i in 0..7 {
                        let q = vec2(x + 9.0 * (i as f32 - 3.0), w.sea.line);
                        w.bits.splash(&mut w.rng, q, 12.0, 210.0, 34, foam);
                    }
                    w.sea.dent(x, 26.0, 260.0);
                    w.shake = 6.0;
                    w.sky.flash = 0.5;
                }
                let fall = UP + 3.25;
                if s < fall && next >= fall {
                    for i in 0..11 {
                        let q = vec2(x + 30.0 - 15.0 * i as f32, w.sea.line);
                        w.bits.splash(&mut w.rng, q, 14.0, 190.0, 36, foam);
                    }
                    for (dx, f) in [(-90.0, 260.0), (-40.0, 330.0), (10.0, 260.0)] {
                        w.sea.dent(x + dx, 24.0, f);
                    }
                    w.shake = 8.0;
                }
                // Water and starlight rain off the body.
                if next > UP && next < fall && w.rng.rate(170.0, dt) {
                    let (p, d) = whale.spine(w.rng.range(0.05, 0.9));
                    if p.y < w.sea.line {
                        let kind = if w.rng.chance(0.3) { Bit::Mote } else { Bit::Drop };
                        let off = vec2(-d.y, d.x) * w.rng.signed() * 20.0;
                        w.bits.add(kind, p + off, vec2(w.rng.signed() * 14.0, 12.0), 2.0, 1.0, if kind == Bit::Mote { shine(150, 236, 255) } else { foam });
                    }
                }
                if next > fall + 0.9 {
                    whale = Whale::new(vec2(w.w + 150.0, w.h - 50.0), vec2(-40.0, 0.0), 0.86);
                    // No time to rest in a short chapter.
                    self.stage = if t.left() < FLY + 2.0 { Stage::Fly(DIVE - dt * 0.5) } else { Stage::Rest(0.0) };
                }
            }
            Stage::Rest(s) => {
                self.stage = Stage::Rest(s + dt);
                if t.left() < FLY + 2.0 || t.left() < FLY + 6.0 && (a.drop > 0.0 || a.kick) {
                    self.stage = Stage::Fly(0.0);
                }
                let goal = vec2(w.right() - 60.0, w.sea.line + 13.0);
                whale.v += ((goal - whale.p) * vec2(0.35, 0.8) - whale.v) * (0.9 * dt);
                whale.v.x = whale.v.x.min(-3.0);
                whale.step(dt);
                if a.drop > 0.0 || a.kick && w.rng.chance(0.22) {
                    // It blows.
                    let p = whale.spine(0.14).0 - vec2(0.0, 12.0);
                    for _ in 0..26 {
                        let v = vec2(w.rng.signed() * 16.0, -w.rng.range(60.0, 118.0));
                        w.bits.add(Bit::Drop, p, v, 2.5, 1.0, foam);
                    }
                }
            }
            Stage::Fly(_) => {}
        }
        if let Stage::Fly(s) = self.stage {
            self.fly(w, t, &mut whale, s, foam);
        }
        self.whale = Some(whale);
        self.guide(w, t, foam);
        if matches!(self.stage, Stage::Fly(_)) && self.solid <= 0.0 {
            self.whale = None;
            self.calf = None;
        }
        for r in &mut self.rings {
            r.1 += dt;
        }
        self.rings.retain(|r| r.1 < 2.0);
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if self.leaving == 0.0 {
            w.sky.whale = w.sky.whale.max(0.01);
            w.goal = -33.0;
            self.prize.settle(w, WHITE);
            w.cat.mood = Purr::Sit;
        }
        self.leaving += t.dt;
        self.age += t.dt;
        self.rings.clear();
        let up = matches!(self.stage, Stage::Fly(_));
        if up {
            self.solid = (self.solid - 0.5 * t.dt).max(0.0);
        }
        for whale in [&mut self.whale, &mut self.calf].into_iter().flatten() {
            whale.v.y += if up { -10.0 } else { 26.0 } * t.dt;
            whale.v.x -= 8.0 * t.dt;
            whale.stars *= (-t.dt / 1.2).exp();
            whale.step(t.dt);
        }
        self.leaving > 5.0 || up && self.solid <= 0.0
    }

    fn draw(&self, c: &mut Canvas, _scrap: &mut Canvas, w: &World, at: Layer) {
        let look = w.look;
        let sea = &w.sea;
        let below = |i: Ink, x: i32, y: i32| {
            let d = y as f32 - sea.y(x as f32);
            (d > 0.0).then(|| sunk(i, &look, 6.0 + d * 0.34))
        };
        let above = |i: Ink, x: i32, y: i32| {
            let t = look.tint;
            let lift = if matches!(self.stage, Stage::Fly(_)) { 1.65 } else { 1.3 };
            let d = y as f32 - sea.y(x as f32);
            (d <= 0.0 && bayer(x, y) < self.solid).then(|| tone([f32::from(i[0]) / 255.0 * t[0] * lift, f32::from(i[1]) / 255.0 * t[1] * lift, f32::from(i[2]) / 255.0 * t[2] * lift]))
        };
        match at {
            Layer::Under => {
                for (p, age) in &self.rings {
                    let r = 8.0 + 46.0 * age;
                    let n = (r * 5.0) as i32;
                    for i in 0..n {
                        let a = i as f32 / n as f32 * std::f32::consts::TAU;
                        let q = *p + vec2(a.cos() * r, a.sin() * r * 0.7);
                        if q.y > sea.y(q.x) + 2.0 && hash(i * 3) > 0.35 {
                            c.add(q.x as i32, q.y as i32, shine(110, 220, 240), 0.45 * (1.0 - age / 2.0));
                        }
                    }
                }
                for whale in self.calf.iter().chain(&self.whale) {
                    whale.draw(c, &mut { below });
                }
            }
            Layer::Back => {
                for whale in self.whale.iter().chain(&self.calf) {
                    whale.draw(c, &mut { above });
                }
            }
            _ => {}
        }
    }
}
