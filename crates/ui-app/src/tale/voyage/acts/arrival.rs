//! The dark lighthouse. Every light won on the way flies over, the tower wakes up and the harbour
//! celebrates.

use egui::{vec2, Vec2};

use super::{Act, Layer};
use crate::progress_bar::scene::rng::{ease, noise1};
use crate::tale::canvas::{bayer, ink, mix_ink, shine, Canvas, Ink};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::deep::Region;
use crate::tale::voyage::folk::{Person, Pose, Prop, Purr, Who};
use crate::tale::voyage::land::{light, Lighthouse, Town, TOWER};
use crate::tale::voyage::look;
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::{Flight, World};
use crate::tale::Tick;

struct Rocket {
    p: Vec2,
    v: Vec2,
    fuse: f32,
    color: Ink,
}

#[derive(Default)]
pub struct Arrival {
    age: f32,
    tower: Option<Lighthouse>,
    town: Option<Town>,
    /// Where the lighthouse stands in the world.
    place: f32,
    /// Lights that are still aboard, on their way, and arrived.
    sent: usize,
    flying: Vec<Flight>,
    arrived: usize,
    /// 0 = dark, 1 = burning.
    on: f32,
    ignited: bool,
    since: f32,
    beam: f32,
    awake: f32,
    color: [f32; 3],
    folk: Vec<(f32, Person)>,
    rockets: Vec<Rocket>,
    voices: [f32; 32],
}

impl Arrival {
    fn lamp(&self, w: &World) -> Vec2 {
        let x = w.sea.column(self.place, 1.0);
        vec2(x + 18.0, w.sea.line - 36.0 - TOWER - 10.0)
    }

    fn hue(&self) -> Ink {
        shine(self.color[0] as u8, self.color[1] as u8, self.color[2] as u8)
    }
}

impl Act for Arrival {
    fn begin(&mut self, w: &mut World, t: &Tick) {
        let look = [look::NIGHT, look::DUSK, look::NIGHT][w.rng.below(3)];
        w.turn_to(look, 6.0);
        w.want = Weather { swell: 0.05, chop: 0.25, front: 0.0, mirror: 0.85, horizon: 0.47, line: 0.66, ..Default::default() };
        w.deep.enter(Region::Reef, &w.sea, w.w);
        w.deep.height = 0.9;
        w.rain = 0.0;
        w.snow = 0.0;
        w.wind = 50.0;
        w.ship.furl = 0.0;
        w.goal = -33.0;
        self.tower = Some(Lighthouse::new(&mut w.rng));
        self.town = Some(Town::new(&mut w.rng, (w.w * 0.62).max(180.0)));
        // Sail in so that we stop right in time.
        let secs = (t.chapter().len() * 0.30).min(t.to_peak() - 4.0).clamp(3.0, 7.5);
        w.pace = 34.0;
        self.place = w.sea.world(w.right() + 12.0, 1.0) + w.pace * secs * 0.86 + 40.0;
        self.color = [255.0, 200.0, 110.0];
        for i in 0..6 {
            let who = [Who::Islander, Who::Girl, Who::Sailor, Who::Keeper, Who::Girl, Who::Islander][i];
            let mut p = Person::new(who, 0.1 + 0.15 * i as f32);
            p.face = -1.0;
            let x = [-8.0, 6.0, -148.0, -160.0, -134.0, 20.0][i];
            self.folk.push((x + 2.0 * w.rng.signed(), p));
        }
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        for (v, b) in self.voices.iter_mut().zip(&a.bands) {
            ease(v, *b, if *b > *v { 0.05 } else { 0.4 }, dt);
        }
        let x = w.sea.column(self.place, 1.0);
        let goal = w.right() + 12.0;
        w.pace = ((x - goal) * 0.62).clamp(0.0, 40.0);
        if w.pace < 6.0 {
            w.ship.furl = 1.0;
            w.goal = 30.0;
        }
        if w.on_post() {
            w.captain.face = 1.0;
            let waits = w.goal > 0.0 && !self.ignited;
            w.captain.prop = if waits && self.arrived == 0 { Prop::Spyglass } else { Prop::None };
            w.captain.pose = if w.goal < 0.0 {
                Pose::Steer(w.wheel.x)
            } else if self.ignited {
                Pose::Cheer
            } else if self.arrived == 0 {
                Pose::Look
            } else {
                Pose::Point
            };
        }
        let lamp = self.lamp(w);
        let total = w.ship.lights.len();
        let near = x < w.w - 30.0;
        // One light after another flies over, on the beat.
        let hurry = t.left() < 9.0 || t.to_peak() < 4.5;
        if near && self.sent < total && (a.beat || hurry) && self.flying.len() < if hurry { 4 } else { 2 } && self.age > 2.0 {
            let (from, color) = w.ship.light_spot(self.sent);
            self.flying.push(Flight { from, to: lamp, k: 0.0, secs: 1.5, color, high: 46.0 });
            self.sent += 1;
        }
        // The flame itself goes last.
        let last = self.sent == total && self.flying.is_empty() && !self.ignited && near && self.age > 3.0;
        // It arrives at the big moment of the song, or on a beat if that comes late.
        if last && (t.to_peak() < 1.3 || t.left() < 7.0 || a.beat && t.since() > 0.6 * t.chapter().len()) && w.ship.flame > 0.5 {
            self.flying.push(Flight { from: w.ship.lamp_at(), to: lamp, k: 0.0, secs: 1.3, color: shine(255, 176, 84), high: 60.0 });
            w.ship.flame = 0.12;
        }
        let mut here = Vec::new();
        self.flying.retain_mut(|f| {
            f.to = lamp;
            let done = f.step(dt, w);
            if done {
                here.push(f.color);
            }
            !done
        });
        for color in here {
            self.arrived += 1;
            for (c, n) in self.color.iter_mut().zip(color) {
                *c += (f32::from(n) - *c) * 0.35;
            }
            w.bits.burst(&mut w.rng, Bit::Spark, lamp, 55.0, 16, 0.8, |_| color);
            if self.arrived > total {
                self.ignited = true;
                w.sky.flash = 0.5;
                w.bits.burst(&mut w.rng, Bit::Spark, lamp, 150.0, 70, 1.4, |r| if r > 0.5 { shine(255, 236, 170) } else { color });
                for (_, p) in &mut self.folk {
                    p.pose = Pose::Cheer;
                }
                w.cat.mood = Purr::Dance;
            }
        }
        let want = if self.ignited { 1.0 } else { 0.5 * self.arrived as f32 / (total + 1) as f32 };
        ease(&mut self.on, want, 0.25, dt);
        if self.ignited {
            self.since += dt;
            self.beam += dt * (0.55 + 0.35 * a.loud);
            ease(&mut self.awake, 1.05, 3.4, dt);
            // The whole town throws paper out of the windows.
            if a.beat && self.since > 0.4 {
                let from = vec2(x - 30.0 - 130.0 * w.rng.unit(), w.sea.row(0.92) - 44.0 - 40.0 * w.rng.unit());
                let hues = [ink(255, 120, 110), ink(120, 230, 255), ink(255, 214, 96), ink(170, 255, 150), ink(236, 160, 255)];
                w.bits.burst(&mut w.rng, Bit::Confetti, from, 60.0, 30, 5.0, |r| hues[(r * 4.99) as usize]);
            }
            // Fireworks over the harbour.
            if (a.kick || a.snare && self.since > 4.0) && self.rockets.len() < 7 && self.since > 0.8 {
                let x = if w.rng.chance(0.7) { w.right() + w.rng.signed() * 62.0 } else { w.left() + w.rng.signed() * 50.0 };
                let hues = [shine(255, 120, 110), shine(120, 230, 255), shine(255, 214, 96), shine(160, 255, 150), shine(214, 140, 255)];
                let v = vec2(w.rng.signed() * 10.0, -w.rng.range(112.0, 150.0));
                let color = hues[w.rng.below(hues.len())];
                self.rockets.push(Rocket { p: vec2(x, w.sea.line - 20.0), v, fuse: w.rng.range(0.75, 1.15), color });
            }
        } else {
            self.awake = self.awake.max(0.12 * self.arrived as f32 / (total + 1) as f32);
        }
        let mut pop = Vec::new();
        self.rockets.retain_mut(|r| {
            r.v.y += 60.0 * dt;
            r.p += r.v * dt;
            r.fuse -= dt;
            if r.fuse < 0.0 {
                pop.push((r.p, r.color));
            }
            r.fuse >= 0.0
        });
        for r in &self.rockets {
            w.bits.add(Bit::Spark, r.p, vec2(0.0, 20.0), 0.35, 1.0, shine(255, 200, 120));
        }
        for (p, color) in pop {
            // A full ball, a ring around a bright heart, or a golden willow that sinks slowly.
            let shape = w.rng.below(3);
            let gold = shine(255, 206, 120);
            for i in 0..84 {
                let ang = i as f32 * 2.399;
                let heart = i % 4 == 0;
                let (v, life, hue) = match shape {
                    0 => (92.0 * w.rng.unit().sqrt(), 1.5, if heart { gold } else { color }),
                    1 => (if heart { 34.0 } else { 80.0 }, 1.4, if heart { gold } else { color }),
                    _ => (70.0 * w.rng.unit().sqrt(), 2.3, gold),
                };
                w.bits.add(Bit::Spark, p, vec2(ang.cos(), ang.sin()) * v, life * w.rng.range(0.7, 1.1), 2.0, hue);
            }
            w.glow(p, 90.0, color, 1.2);
        }
        for (_, p) in &mut self.folk {
            if !self.ignited {
                p.pose = if x < w.w { Pose::Wave } else { Pose::Stand };
            }
            p.step(dt, a, 0.0);
        }
        if self.on > 0.02 {
            w.glow(lamp, 26.0 + 30.0 * self.on, self.hue(), 0.75 * self.on);
        }
        if w.shoals.len() < 2 {
            w.add_shoal(8);
        }
    }

    fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World, at: Layer) {
        let (Some(tower), Some(town)) = (&self.tower, &self.town) else { return };
        let x = w.sea.column(self.place, 1.0);
        match at {
            Layer::Far(far, near) if far < 0.9 && near >= 0.9 => {
                let left = x - town.picture.w as f32 + 42.0;
                let y = w.sea.row(0.92) + 1.0;
                town.draw(c, &w.look, left, y, self.awake, &self.voices);
                // People on the quay.
                scrap.resize(200, 44);
                scrap.clear();
                for (off, p) in &self.folk {
                    p.draw(scrap, vec2(170.0 + off, 42.0), vec2(0.0, -1.0), Vec2::ZERO);
                }
                c.paste(scrap, (x - 230.0) as i32, y as i32 - 46, &light(&w.look, 0.9));
            }
            Layer::Back => {
                tower.draw(c, scrap, &w.look, x, w.sea.line + 4.0, self.on, self.awake.max(0.15 * self.on), self.hue());
            }
            Layer::Over if self.on > 0.3 && self.ignited => self.draw_beam(c, w),
            _ => {}
        }
    }
}

impl Arrival {
    /// The beam turns: long and thin to the side, short and bright when it points at us.
    fn draw_beam(&self, c: &mut Canvas, w: &World) {
        let from = self.lamp(w);
        let hue = mix_ink(self.hue(), shine(255, 255, 255), 0.35);
        for k in 0..2 {
            let turn = self.beam + k as f32 * std::f32::consts::PI;
            let (s, co) = turn.sin_cos();
            let reach = co * w.w * 1.1;
            if co.abs() < 0.06 {
                continue;
            }
            let bright = (0.55 + 0.45 * s).clamp(0.2, 1.0) * self.on;
            let dir = co.signum();
            let n = (reach.abs() as i32).min(c.w);
            for i in 4..n {
                let px = from.x + dir * i as f32;
                if px < 0.0 || px >= c.w as f32 {
                    break;
                }
                let t = i as f32 / reach.abs();
                let half = 2.0 + i as f32 * 0.15 / co.abs().max(0.35).sqrt();
                let mid = from.y + 0.07 * i as f32 * (0.4 + s * 0.6);
                for py in (mid - half) as i32..=(mid + half) as i32 {
                    let v = 1.0 - ((py as f32 - mid) / half).powi(2);
                    let dust = 0.8 + 0.4 * noise1(px * 0.09 + py as f32 * 0.13 + w.time * 0.6);
                    let a = ((bright * v.max(0.0).sqrt() * (1.0 - t).max(0.0).powf(0.6) * dust) * 6.0 + bayer(px as i32, py) - 0.35).floor() / 6.0;
                    if a > 0.0 {
                        c.mix(px as i32, py, hue, a * 0.66);
                    }
                }
            }
        }
    }
}
