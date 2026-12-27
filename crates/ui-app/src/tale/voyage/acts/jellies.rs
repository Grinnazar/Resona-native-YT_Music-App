//! The night the sea shines. Jellyfish rise from the deep, and in the end they do not stop at the surface.

use egui::vec2;

use super::{Act, Layer, Prize, CYAN};
use crate::progress_bar::scene::rng::noise1;
use crate::tale::canvas::{shine, tone, Canvas};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::deep::Region;
use crate::tale::voyage::folk::{Pose, Prop, Purr};
use crate::tale::voyage::land::Shape;
use crate::tale::voyage::life::Jelly;
use crate::tale::voyage::look::{self, Look};
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::World;
use crate::tale::Tick;

#[derive(Default)]
pub struct Jellies {
    age: f32,
    list: Vec<Jelly>,
    beats: u32,
    /// They have started to leave the water.
    rising: bool,
    prize: Prize,
    leaving: bool,
}

const MOST: usize = 15;

impl Jellies {
    fn spawn(&mut self, w: &mut World, r: f32) {
        let side = if self.list.len().is_multiple_of(2) { w.right() } else { w.left() };
        let x = side + w.rng.signed() * 58.0;
        let mut j = Jelly::new(&mut w.rng, vec2(x, w.h + r * 2.0), r);
        j.goal_y = w.rng.range(w.sea.line + 18.0 + r, w.h - 14.0);
        self.list.push(j);
    }
}

impl Act for Jellies {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        let moon = [0.24, 0.76][w.rng.below(2)];
        w.turn_to(Look { orb_at: [moon, 0.72], orb_r: 8.0, puffs: 0.3, ..look::NIGHT }, 6.0);
        w.want = Weather { swell: 0.03, chop: 0.10, front: 0.0, mirror: 0.98, glow: 1.0, horizon: 0.36, line: 0.47 };
        let region = [Region::Kelp, Region::Reef][w.rng.below(2)];
        w.deep.enter(region, &w.sea, w.w);
        w.deep.height = 0.8;
        w.scenery(&[(Shape::Stack, 0.93, 0.26, 46.0), (Shape::Coast, 0.70, 0.12, 90.0), (Shape::Palms, 0.10, 0.18, 54.0)]);
        w.pace = 5.0;
        w.wind = 18.0;
        w.rain = 0.0;
        w.snow = 0.0;
        w.ship.furl = 1.0;
        w.goal = -33.0;
        w.cat_to(36.0, 27.5);
        for i in 0..4 {
            let r = 6.0 + 3.0 * i as f32;
            self.spawn(w, r);
        }
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        if self.list.len() < MOST && !self.rising && w.rng.rate(0.75 + 0.5 * a.loud, dt) {
            let r = w.rng.range(4.5, 12.0);
            self.spawn(w, r);
        }
        if a.beat {
            self.beats += 1;
        }
        // Half way through the first ones find out that they can fly.
        let ch = t.chapter();
        if !self.rising && self.age > 5.0 && (t.pos > ch.from + 0.5 * (ch.to - ch.from) || t.left() < 14.0) {
            self.rising = true;
            self.spawn(w, 21.0);
        }
        if self.rising && a.beat && self.beats.is_multiple_of(2) {
            if let Some(j) = self.list.iter_mut().filter(|j| !j.free).min_by(|a, b| a.p.y.total_cmp(&b.p.y)) {
                j.free = true;
                j.goal_y = w.rng.range(0.10, 0.86) * w.sea.horizon;
            }
        }
        let foam = tone(w.look.sea[5]);
        for j in &mut self.list {
            let was = j.p.y - w.sea.y(j.p.x);
            j.step(dt, a, &w.sea, w.speed * 0.4);
            if j.free {
                let lift = ((j.p.y - j.goal_y) * 0.5).clamp(-14.0, 24.0);
                j.v.y += (-lift - j.v.y) * (1.1 * dt);
            }
            let now = j.p.y - w.sea.y(j.p.x);
            if was > 0.0 && now <= 0.0 {
                // Through the surface: a ring of light and drops that shine.
                w.sea.push(j.p.x, j.r, 60.0);
                let at = vec2(j.p.x, w.sea.y(j.p.x));
                w.bits.splash(&mut w.rng, at, j.r, 46.0, 12, foam);
                w.bits.burst(&mut w.rng, Bit::Mote, at, 30.0, 10, 2.0, |_| j.color);
            }
            if a.beat && now > 0.0 && now < 60.0 {
                w.sea.push(j.p.x, j.r * 0.8, 9.0 * a.bands[j.voice]);
            }
            if now < 0.0 {
                w.glow(j.p, j.r * 1.6, j.color, 0.25 + 0.3 * a.bands[j.voice]);
                // Their light runs over the water below them.
                let y = w.sea.y(j.p.x);
                w.glow(vec2(j.p.x, y + 2.0), j.r * 1.2, j.color, 0.22);
            }
        }
        self.list.retain(|j| j.p.x > -60.0);
        if self.prize.step(w, dt) {
            w.bits.burst(&mut w.rng, Bit::Mote, w.ship.place(0.0, 60.0), 40.0, 26, 2.4, |_| CYAN);
        }
        if self.rising && !self.prize.sent() {
            let big = self.list.iter().filter(|j| j.free && j.p.y < w.sea.line - 40.0).max_by(|a, b| a.r.total_cmp(&b.r));
            if let Some(j) = big {
                if j.r > 16.0 || t.left() < 6.0 {
                    let from = j.p;
                    self.prize.send(CYAN, from, 2.4, 24.0);
                }
            }
        }
        if w.on_post() {
            w.captain.face = 1.0;
            w.captain.prop = Prop::Accordion;
            w.captain.pose = Pose::Squeeze(0.5 + 0.5 * (self.age * (1.6 + 1.6 * a.mid)).sin());
            if a.beat || a.snare {
                let from = w.ship.place(-28.0, 52.0);
                let hue = self.list.get(self.beats as usize % self.list.len().max(1)).map_or(CYAN, |j| j.color);
                w.bits.add(Bit::Note, from, vec2(12.0 + 12.0 * w.rng.unit(), -14.0), 3.4, 1.0, hue);
            }
        }
        // The cat would love to catch one.
        if !w.cat_busy() {
            let near = self.list.iter().filter(|j| j.free).min_by(|a, b| (a.p - w.ship.at).length().total_cmp(&(b.p - w.ship.at).length()));
            if let Some(j) = near {
                w.cat.eye_on = vec2(j.p.x - w.ship.at.x, w.ship.at.y - j.p.y);
                w.cat.mood = if (j.p - w.ship.place(36.0, 40.0)).length() < 40.0 && a.beat { Purr::Dance } else { Purr::Sit };
            }
        }
        if w.rng.rate(5.0 + 14.0 * a.high, dt) {
            let p = vec2(w.rng.range(0.0, w.w), w.rng.range(w.sea.line + 6.0, w.h));
            w.bits.add(Bit::Mote, p, vec2(0.0, -4.0), 3.5, 1.0, shine(90, 230, 220));
        }
        if w.rng.rate(0.10, dt) {
            w.sky.shooting_star(w.w, w.h);
        }
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if !self.leaving {
            self.leaving = true;
            self.prize.settle(w, CYAN);
            w.captain.prop = Prop::None;
            w.cat.mood = Purr::Sit;
            w.ship.furl = 0.0;
        }
        self.age += t.dt;
        for (i, j) in self.list.iter_mut().enumerate() {
            j.step(t.dt, t.audio, &w.sea, w.speed);
            // Up and away, the others sink back into the dark.
            j.v.y += if j.free { -46.0 } else { 40.0 } * t.dt;
            j.v.x += (10.0 * noise1(self.age + i as f32 * 3.0) - 8.0) * t.dt;
        }
        self.list.retain(|j| j.p.y > -60.0 && j.p.y < w.h + 50.0 && j.p.x > -50.0);
        self.list.is_empty()
    }

    fn draw(&self, c: &mut Canvas, _scrap: &mut Canvas, w: &World, at: Layer) {
        for (i, j) in self.list.iter().enumerate() {
            let wet = j.p.y > w.sea.y(j.p.x);
            let place = if wet { Layer::Under } else if i % 3 == 0 { Layer::Front } else { Layer::Back };
            if at == place {
                j.draw(c, &w.look);
            }
        }
    }
}
