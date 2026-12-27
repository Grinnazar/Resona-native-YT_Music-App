//! Black sails on the horizon. Cannons fire with the drums, and in the best moment their powder
//! blows up. Then the brother ship comes, and has no luck either: something from below likes it, or
//! its crew decides that they would rather live.

use egui::{vec2, Vec2};

use super::departure::draw_flame;
use super::kraken::{Arm, Move};
use super::{Act, Layer, Prize, RED};
use crate::progress_bar::scene::rng::{ease, noise1, Rng};
use crate::tale::canvas::{ink, shine, tone, Canvas, Ink};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::folk::{Person, Pose, Prop, Purr, Who};
use crate::tale::voyage::land::light;
use crate::tale::voyage::look;
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::ship::{Livery, Ship};
use crate::tale::voyage::World;
use crate::tale::Tick;

struct Ball {
    from: Vec2,
    to: Vec2,
    k: f32,
    secs: f32,
    ours: bool,
    hits: bool,
    /// Place on the hull or in the sail that will be hit.
    spot: (f32, f32),
}

impl Ball {
    fn at(&self) -> Vec2 {
        self.from + (self.to - self.from) * self.k - vec2(0.0, 4.0 * self.k * (1.0 - self.k) * 40.0)
    }
}

/// Someone who flies through the air: out of a cannon or off a sinking ship.
struct Flyer {
    who: Person,
    p: Vec2,
    v: Vec2,
    wet: bool,
    /// Landed on our deck: runs until he meets the cat.
    aboard: Option<f32>,
}

/// How it ends for the second ship.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Fate {
    #[default]
    None,
    /// Pulled down by arms from below.
    Grabbed(f32),
    /// White flag, full speed back.
    Flees(f32),
}

#[derive(Default)]
pub struct Pirates {
    age: f32,
    foe: Option<Ship>,
    /// The first ship on its way to the bottom, once the second one is here.
    wreck: Option<Ship>,
    /// Seconds since the brother came.
    brother: Option<f32>,
    fate: Fate,
    grabs: bool,
    arms: Vec<Arm>,
    pulse: f32,
    crew: Vec<(f32, Person)>,
    balls: Vec<Ball>,
    flyers: Vec<Flyer>,
    rest: f32,
    ours_next: bool,
    hits_taken: usize,
    human_ball: bool,
    lost: bool,
    since: f32,
    prize: Prize,
    chest: Option<(Vec2, Vec2)>,
    leaving: bool,
    seed: f32,
}

impl Pirates {
    fn fire(&mut self, w: &mut World, ours: bool, strong: bool) {
        let Some(foe) = &mut self.foe else { return };
        let gun = w.rng.below(3);
        let u = [-13.0, -1.0, 11.0][gun];
        let (from, dir) = if ours { (w.ship.place(u, 4.5), 1.0) } else { (foe.place(u, 4.5), -1.0) };
        if ours { w.ship.recoil[gun] = 1.0 } else { foe.recoil[gun] = 1.0 };
        let hits = if ours { strong || w.rng.chance(0.75) } else { self.hits_taken < 4 && w.rng.chance(0.42) };
        let spot = (w.rng.range(-18.0, 26.0), w.rng.range(1.0, 11.0));
        let sails = !ours && hits && w.rng.chance(0.4);
        let to = if hits {
            let v = if sails { 44.0 } else { spot.1 };
            if ours { foe.place(spot.0, spot.1) } else { w.ship.place(spot.0, v) }
        } else {
            let x = if ours { foe.at.x - w.rng.range(56.0, 80.0) } else { w.ship.at.x + w.rng.range(60.0, 84.0) * if w.rng.chance(0.8) { 1.0 } else { -1.0 } };
            vec2(x, w.sea.y(x) + 2.0)
        };
        let secs = ((to - from).length() / 235.0).clamp(0.45, 1.3);
        self.balls.push(Ball { from, to, k: 0.0, secs, ours, hits, spot: if sails { (spot.0, 44.0) } else { spot } });
        let muzzle = from + vec2(dir * 5.0, 0.0);
        w.bits.burst(&mut w.rng, Bit::Spark, muzzle, 60.0, 12, 0.35, |r| if r > 0.5 { shine(255, 236, 150) } else { shine(255, 150, 60) });
        for i in 0..5 {
            let v = vec2(dir * (30.0 - 5.0 * i as f32), -3.0 * i as f32);
            w.bits.add(Bit::Smoke, muzzle, v, 1.5, 2.5 + 0.6 * i as f32, ink(206, 196, 190));
        }
        w.glow(muzzle, 26.0, shine(255, 180, 90), 0.9);
    }

    /// Another black sail: a new ship with a new crew.
    fn enter(&mut self, w: &mut World, x: f32) {
        let mut foe = Ship::new(Livery::Pirate, -1.0, vec2(x, w.sea.line), &mut w.rng);
        foe.flame_color = shine(255, 90, 60);
        foe.dye = w.rng.below(3);
        if let Some(old) = &self.foe {
            foe.dye = old.dye + 1;
        }
        self.wreck = self.foe.replace(foe);
        self.crew.clear();
        self.crew.push((-34.0, pirate(Who::PirateBoss, 0.4 + 0.3 * w.rng.unit(), &mut w.rng)));
        for (i, u) in [-8.0, 4.0, 14.0, 30.0].iter().enumerate() {
            self.crew.push((*u, pirate(Who::Pirate, 0.1 + 0.2 * i as f32, &mut w.rng)));
        }
    }

    /// Everybody jumps.
    fn overboard(&mut self, w: &mut World) {
        let Some(foe) = &self.foe else { return };
        for (u, who) in self.crew.drain(..) {
            let p = foe.place(u, Ship::deck(u));
            let v = vec2(w.rng.range(-60.0, 40.0), -w.rng.range(90.0, 150.0));
            self.flyers.push(Flyer { who, p, v, wet: false, aboard: None });
        }
    }

    /// What becomes of the brother, on a beat.
    fn decide(&mut self, w: &mut World) {
        let Some(foe) = &mut self.foe else { return };
        self.lost = true;
        if self.grabs {
            self.fate = Fate::Grabbed(0.0);
            let foam = tone(w.look.sea[5]);
            for (dx, long, thick, behind) in [(-50.0f32, 116.0, 8.0, true), (40.0, 124.0, 8.5, true), (-30.0, 92.0, 7.0, false), (56.0, 100.0, 7.5, false)] {
                let x = foe.at.x + dx;
                let mut arm = Arm::new(x, long, thick, w.rng.unit(), behind, 0.0);
                arm.act = Move::Lift(-dx.signum());
                self.arms.push(arm);
                let y = w.sea.y(x);
                w.bits.splash(&mut w.rng, vec2(x, y), 9.0, 130.0, 34, foam);
                w.sea.push(x, 12.0, 120.0);
            }
            w.shake = w.shake.max(4.0);
        } else {
            self.fate = Fate::Flees(0.0);
            foe.truce = true;
            foe.ports_open = 0.0;
        }
    }

    /// The end of the brother ship, step by step.
    fn end(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.pulse = (self.pulse * (-dt / 0.2).exp()).max(if a.beat { 1.0 } else { 0.0 });
        let foam = tone(w.look.sea[5]);
        match self.fate {
            Fate::None => {}
            Fate::Grabbed(s) => {
                let next = s + dt;
                self.fate = Fate::Grabbed(next);
                let mut jump = false;
                if let Some(foe) = &mut self.foe {
                    for arm in &mut self.arms {
                        let side = if arm.x < foe.at.x { 1.0 } else { -1.0 };
                        if next > 0.9 {
                            arm.act = Move::Grip(side);
                        }
                    }
                    if s < 1.5 && next >= 1.5 {
                        // Its masts break like matches.
                        foe.tears.extend([(1, 0.4, 0.4, 0.3), (0, 0.5, 0.6, 0.34), (2, 0.4, 0.5, 0.3)]);
                        let mid = foe.place(0.0, 40.0);
                        w.bits.burst(&mut w.rng, Bit::Splinter, mid, 90.0, 40, 3.0, |r| if r > 0.5 { ink(104, 82, 88) } else { ink(56, 42, 54) });
                        w.shake = w.shake.max(5.0);
                        w.sea.dent(foe.at.x, 30.0, 200.0);
                        jump = true;
                    }
                    if next > 1.5 {
                        foe.heel += (-0.62 - foe.heel) * 0.8 * dt;
                        foe.sunk += dt * (8.0 + 12.0 * (next - 1.5));
                        if w.rng.rate(26.0, dt) {
                            let x = foe.at.x + w.rng.signed() * 42.0;
                            let y = w.sea.y(x);
                            w.bits.splash(&mut w.rng, vec2(x, y), 6.0, 70.0, 7, foam);
                        }
                    }
                }
                if jump {
                    self.overboard(w);
                }
                if next > 4.4 {
                    // One of the arms says goodbye.
                    let bye = next < 9.0;
                    let x = w.right() - 6.0;
                    for (i, arm) in self.arms.iter_mut().enumerate() {
                        arm.act = if i == 0 && bye { Move::Sway } else { Move::Hidden };
                        if i == 0 {
                            ease(&mut arm.x, x, 0.7, dt);
                        }
                    }
                }
                for arm in &mut self.arms {
                    arm.step(dt, self.age, self.pulse);
                }
            }
            Fate::Flees(s) => {
                self.fate = Fate::Flees(s + dt);
                if let Some(foe) = &mut self.foe {
                    // Backwards, as fast as they can, and the ballast goes overboard.
                    foe.at.x += (6.0 + 13.0 * s).min(64.0) * dt;
                    foe.furl = 1.0;
                    if w.rng.rate(10.0, dt) {
                        let x = foe.at.x + 40.0;
                        let y = w.sea.y(x);
                        w.bits.splash(&mut w.rng, vec2(x, y), 4.0, 60.0, 8, foam);
                    }
                    if s < 3.4 && (a.beat || a.kick) {
                        // Coins for our trouble.
                        let from = foe.place(24.0, 24.0);
                        for _ in 0..5 {
                            let v = vec2((w.ship.at.x - from.x) * w.rng.range(0.30, 0.60), -w.rng.range(90.0, 150.0));
                            w.bits.add(Bit::Coin, from, v, 3.2, 1.0, shine(255, 210, 90));
                        }
                    }
                }
            }
        }
    }

    fn boom(&mut self, w: &mut World) {
        let Some(foe) = &mut self.foe else { return };
        self.lost = true;
        let mid = foe.place(0.0, 12.0);
        w.explode(mid, 1.9);
        w.explode(foe.place(-26.0, 22.0), 1.1);
        w.sea.dent(mid.x, 26.0, 260.0);
        foe.burning = 1.0;
        foe.tears.extend([(1, 0.35, 0.5, 0.26), (0, 0.6, 0.5, 0.3), (2, 0.5, 0.4, 0.24)]);
        let from = foe.place(6.0, 24.0);
        self.chest = Some((from, vec2((w.ship.at.x + 6.0 - from.x) / 2.1, -150.0)));
        self.overboard(w);
    }
}

fn pirate(who: Who, seed: f32, rng: &mut Rng) -> Person {
    let mut p = Person::new(who, seed + rng.unit() * 0.1);
    p.face = 1.0;
    p.prop = if rng.chance(0.6) || who == Who::PirateBoss { Prop::Sabre } else { Prop::None };
    p
}

impl Act for Pirates {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        w.turn_to(look::EMBER, 6.0);
        w.want = Weather { swell: 0.24, chop: 0.7, front: 0.85, mirror: 0.25, horizon: 0.45, line: 0.63, ..Default::default() };
        w.pace = 20.0;
        w.wind = 90.0;
        w.rain = 0.0;
        w.goal = -33.0;
        w.ship.furl = 0.0;
        w.deep.height = 0.0;
        for s in &mut w.shoals {
            s.leaving = true;
        }
        self.seed = w.rng.unit();
        self.enter(w, w.w + 120.0);
        self.grabs = w.rng.chance(0.55);
        self.human_ball = w.rng.chance(0.65);
        w.cat_to(34.0, 27.5);
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        self.rest += dt;
        let goal = w.right() + 6.0 * noise1(self.age * 0.2);
        if let Some(foe) = &mut self.foe {
            if !self.lost {
                let most = if self.brother.is_some() { 66.0 } else { 46.0 };
                foe.at.x += ((goal - foe.at.x) * 0.9).clamp(-most, 20.0) * dt;
            } else if self.brother.is_none() {
                foe.at.x -= w.speed * 0.6 * dt;
                foe.sunk += dt * (3.0 + 9.0 * (self.since * 0.4).min(1.6));
                foe.heel += (0.55 - foe.heel) * 0.3 * dt;
                foe.furl = 0.0;
                if w.rng.rate(9.0 * foe.burning, dt) {
                    let p = foe.place(w.rng.range(-36.0, 30.0), w.rng.range(18.0, 40.0));
                    w.bits.add(Bit::Smoke, p, vec2(0.0, -16.0), 2.2, 3.0, ink(58, 52, 62));
                }
                if foe.sunk > 40.0 {
                    foe.burning *= (-dt / 0.8).exp();
                }
                if w.rng.rate(foe.sunk * 0.25, dt) && foe.sunk < 120.0 {
                    let x = foe.at.x + w.rng.signed() * 30.0;
                    let foam = tone(w.look.sea[5]);
                    let y = w.sea.y(x);
                    w.bits.splash(&mut w.rng, vec2(x, y), 3.0, 34.0, 3, foam);
                }
            }
            foe.ports_open = 1.0;
            foe.step(dt, &mut w.sea, 80.0);
            let lamp = foe.lamp_at() + vec2(0.5, 3.0);
            if foe.sunk < 30.0 {
                w.glow(lamp, 22.0, shine(255, 80, 50), 0.5);
            }
            if foe.burning > 0.1 {
                w.glow(foe.place(0.0, 18.0), 46.0, shine(255, 120, 50), 0.5 * foe.burning * (0.8 + 0.3 * noise1(self.age * 9.0)));
            }
        }
        if self.foe.as_ref().is_some_and(|f| f.sunk > 130.0) {
            self.foe = None;
        }
        if let Some(wreck) = &mut self.wreck {
            wreck.at.x -= w.speed * 0.8 * dt;
            wreck.sunk += 16.0 * dt;
            wreck.burning *= (-dt / 1.6).exp();
            wreck.step(dt, &mut w.sea, 40.0);
        }
        if self.wreck.as_ref().is_some_and(|f| f.sunk > 130.0 || f.at.x < -110.0) {
            self.wreck = None;
        }
        // Black sails again.
        if self.lost && self.brother.is_none() && self.since > 5.0 && t.left() > 9.5 {
            self.enter(w, w.w + 84.0);
            self.brother = Some(0.0);
            self.lost = false;
            self.hits_taken = 2;
            self.human_ball = w.rng.chance(0.6);
        }
        if let Some(s) = &mut self.brother {
            *s += dt;
        }
        self.end(w, t);
        let near = self.foe.as_ref().is_some_and(|f| f.at.x < w.w + 6.0);
        w.ship.ports_open = if self.lost { 0.0 } else { 1.0 };
        for (u, p) in &mut self.crew {
            p.pose = match self.fate {
                // Hands up, in time with the music.
                Fate::Flees(_) => Pose::Wave,
                Fate::Grabbed(_) => Pose::Cheer,
                Fate::None if *u < -30.0 => Pose::Point,
                Fate::None if self.age < 6.0 => Pose::Cheer,
                Fate::None => Pose::Dance,
            };
            p.step(dt, a, 0.0);
        }
        if w.on_post() {
            w.captain.face = 1.0;
            let spots = self.age < 3.4 && !self.lost;
            w.captain.prop = if spots { Prop::Spyglass } else if self.lost { Prop::None } else { Prop::Sabre };
            w.captain.pose = if spots { Pose::Look } else if self.fate != Fate::None { Pose::Wave } else if self.lost { Pose::Cheer } else if (self.age * 0.4).sin() > -0.2 { Pose::Point } else { Pose::Steer(w.wheel.x) };
        }
        if !w.cat_busy() {
            w.cat.mood = if self.lost { Purr::Dance } else { Purr::Scared };
        }
        if near && !self.lost && self.age > 2.5 && self.brother.is_none_or(|s| s > 2.6) {
            if a.drop > 0.0 && self.rest > 0.3 {
                for _ in 0..3 {
                    self.fire(w, true, true);
                }
                self.fire(w, false, false);
                self.rest = 0.0;
            } else if (a.kick || a.snare && a.loud > 0.5) && self.rest > 0.34 {
                let ours = self.ours_next;
                self.ours_next = !ours;
                self.fire(w, ours, false);
                self.rest = 0.0;
            }
            if self.human_ball && t.to_peak() < 6.0 && a.beat && self.brother.is_none_or(|s| s > 4.4) {
                // They are out of cannonballs.
                self.human_ball = false;
                if let Some(foe) = &mut self.foe {
                    let from = foe.place(11.0, 6.0);
                    let secs = 1.55;
                    let to = w.ship.place(6.0, 14.0);
                    let v = vec2((to.x - from.x) / secs, (to.y - from.y) / secs - 0.5 * 190.0 * secs);
                    let who = Person::new(Who::Pirate, 0.7);
                    self.flyers.push(Flyer { who, p: from, v, wet: false, aboard: None });
                    w.explode(from, 0.35);
                }
            }
            if let Some(s) = self.brother {
                // Fights on while there is time.
                if s > 4.5 && t.left() < 12.0 && (a.drop > 0.0 || a.kick) || t.left() < 8.5 {
                    self.decide(w);
                }
            } else if t.to_peak() < 0.0 && (a.drop > 0.0 || a.kick || t.to_peak() < -2.0) || t.left() < 4.0 {
                self.boom(w);
            }
        }
        self.fly(w, t);
        if self.lost {
            self.since += dt;
            w.pace = 26.0;
        }
        if let Some((p, v)) = &mut self.chest {
            v.y += 150.0 * dt;
            *p += *v * dt;
            let (p, v) = (*p, *v);
            if w.rng.rate(50.0, dt) {
                w.bits.add(Bit::Coin, p, vec2(w.rng.signed() * 40.0, -w.rng.range(10.0, 60.0)), 1.6, 1.0, shine(255, 210, 90));
            }
            let deck = w.ship.place(6.0, 12.0);
            if v.y > 0.0 && p.y > deck.y {
                self.chest = None;
                w.ship.chest = 1.0;
                w.ship.captured_flag = true;
                w.bits.burst(&mut w.rng, Bit::Coin, deck, 90.0, 16, 1.4, |_| shine(255, 210, 90));
                self.prize.send(RED, deck, 1.4, 26.0);
            }
        }
        self.prize.step(w, dt);
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if !self.leaving {
            self.leaving = true;
            if self.brother.is_some() {
                self.fate = if self.lost { self.fate } else { Fate::Flees(0.0) };
                self.lost = true;
            } else if !self.lost {
                self.boom(w);
            }
            self.chest = None;
            w.ship.chest = 1.0;
            w.ship.captured_flag = true;
            self.prize.settle(w, RED);
            w.captain.prop = Prop::None;
            w.ship.ports_open = 0.0;
            for h in &mut w.ship.holes {
                h.2 = true;
            }
            w.cat.mood = Purr::Sit;
        }
        self.age += t.dt;
        for arm in &mut self.arms {
            arm.act = Move::Hidden;
            arm.step(t.dt, self.age, 0.0);
        }
        self.wreck = None;
        let flees = matches!(self.fate, Fate::Flees(_));
        if let Some(foe) = &mut self.foe {
            foe.sunk += if flees { 0.0 } else { 16.0 } * t.dt;
            foe.at.x += if flees { 74.0 } else { -w.speed } * t.dt;
            foe.burning *= (-t.dt / 1.5).exp();
            foe.step(t.dt, &mut w.sea, 40.0);
            if foe.sunk > 130.0 || foe.at.x < -110.0 || foe.at.x > w.w + 90.0 {
                self.foe = None;
            }
        }
        self.fly(w, t);
        self.foe.is_none() && self.flyers.is_empty() && self.arms.iter().all(Arm::gone)
    }

    fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World, at: Layer) {
        match at {
            Layer::Back => {
                for arm in self.arms.iter().filter(|a| a.behind) {
                    arm.draw(c, w, self.age, self.pulse);
                }
                for (foe, crewed) in self.wreck.iter().map(|f| (f, false)).chain(self.foe.iter().map(|f| (f, true))) {
                    let up = |at: &dyn Fn(f32, f32) -> Vec2| ((at(0.0, 1.0) - at(0.0, 0.0)) * 0.4 + vec2(0.0, -0.6)).normalized();
                    foe.draw(scrap, |c, at| {
                        for (u, p) in self.crew.iter().filter(|_| crewed) {
                            let mut p = p.clone();
                            p.face = -1.0;
                            p.draw(c, at(*u, Ship::deck(*u)), up(at), vec2(-30.0, 0.0));
                        }
                        if foe.burning > 0.05 {
                            for i in 0..9 {
                                let u = -38.0 + 8.4 * i as f32;
                                let size = (1.2 + 1.4 * noise1(self.age * 1.3 + i as f32 * 4.0).abs()) * foe.burning;
                                draw_flame(c, at(u, Ship::deck(u) + 5.0), size, self.age + i as f32 * 3.0, shine(255, 140, 50));
                            }
                        }
                    });
                    foe.paste(c, scrap, &w.sea, &light(&w.look, 1.0), w.water(), 1.0 - w.sea.now.front);
                }
            }
            Layer::Front => {
                for arm in self.arms.iter().filter(|a| !a.behind) {
                    arm.draw(c, w, self.age, self.pulse);
                }
                for f in &self.flyers {
                    scrap.resize(48, 48);
                    scrap.clear();
                    f.who.draw(scrap, vec2(24.0, 38.0), vec2(0.0, -1.0), Vec2::ZERO);
                    w.dip(c, scrap, f.p.x as i32 - 24, f.p.y as i32 - 38, &light(&w.look, 1.0));
                }
                for b in &self.balls {
                    let p = b.at();
                    c.disc(p, 2.2, ink(34, 30, 42));
                    c.put(p.x as i32 - 1, p.y as i32 - 1, ink(170, 164, 176));
                }
                if let Some((p, _)) = self.chest {
                    let (x, y) = (p.x as i32, p.y as i32);
                    c.rect(x - 6, y - 4, 13, 8, ink(150, 92, 56));
                    for i in [-6, -1, 4] {
                        c.rect(x + i, y - 4, 2, 8, ink(255, 200, 88));
                    }
                    c.rect(x - 5, y - 6, 11, 2, shine(255, 220, 110));
                }
            }
            _ => {}
        }
    }
}

impl Pirates {
    fn fly(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        let foam = tone(w.look.sea[5]);
        let mut landed: Vec<Ball> = Vec::new();
        let mut i = 0;
        while i < self.balls.len() {
            let b = &mut self.balls[i];
            b.k += dt / b.secs;
            let p = b.at();
            if w.rng.rate(34.0, dt) {
                w.bits.add(Bit::Smoke, p, Vec2::ZERO, 0.5, 1.4, ink(150, 140, 146));
            }
            if b.k >= 1.0 {
                landed.push(self.balls.swap_remove(i));
            } else {
                i += 1;
            }
        }
        for b in landed {
            if !b.hits {
                w.bits.splash(&mut w.rng, b.to, 3.5, 118.0, 26, foam);
                w.sea.dent(b.to.x, 7.0, 110.0);
                continue;
            }
            let wood: fn(f32) -> Ink = if b.ours { |r| if r > 0.5 { ink(96, 74, 80) } else { ink(48, 36, 48) } } else { |r| if r > 0.5 { ink(206, 136, 82) } else { ink(110, 66, 48) } };
            w.bits.burst(&mut w.rng, Bit::Splinter, b.to, 74.0, 16, 2.6, wood);
            w.bits.burst(&mut w.rng, Bit::Spark, b.to, 60.0, 10, 0.4, |_| shine(255, 190, 90));
            w.shake = w.shake.max(1.8);
            if b.ours {
                if let Some(foe) = &mut self.foe {
                    if foe.holes.len() < 6 {
                        foe.holes.push((b.spot.0, b.spot.1, false));
                    }
                    foe.vel.y += 16.0;
                }
            } else {
                self.hits_taken += 1;
                if b.spot.1 > 20.0 {
                    let sail = if b.spot.0 > 12.0 { 2 } else { 1 };
                    w.ship.tears.push((sail, w.rng.range(0.25, 0.75), w.rng.range(0.25, 0.7), 0.12));
                } else if w.ship.holes.len() < 5 {
                    w.ship.holes.push((b.spot.0, b.spot.1, false));
                }
                w.ship.vel.y += 16.0;
            }
        }
        let deck = w.ship.place(6.0, 9.5).y;
        let (ship_x, cat_u) = (w.ship.at.x, w.cat.at.x);
        let mut chase = None;
        for f in &mut self.flyers {
            if let Some(run) = &mut f.aboard {
                *run += dt;
                // Runs from the cat and jumps overboard.
                let u = f.p.x - ship_x;
                f.who.pose = if *run < 0.7 { Pose::Cheer } else { Pose::Walk };
                f.who.face = if *run < 0.7 { 1.0 } else { -1.0 };
                f.who.step(dt, t.audio, if *run < 0.7 { 0.0 } else { 40.0 });
                if *run > 0.7 {
                    chase = Some(u);
                    f.p.x -= 38.0 * dt;
                }
                f.p.y = w.ship.place(u, Ship::deck(u).min(27.0)).y;
                if u < -44.0 {
                    f.aboard = None;
                    f.v = vec2(-34.0, -84.0);
                }
                continue;
            }
            if f.wet {
                f.p.x -= w.speed * dt;
                f.p.y = w.sea.y(f.p.x) + 13.0 + 1.5 * noise1(self.age * 2.0 + f.p.x * 0.01);
                f.who.pose = Pose::Wave;
                f.who.step(dt, t.audio, 0.0);
                continue;
            }
            f.v.y += 190.0 * dt;
            f.p += f.v * dt;
            f.who.pose = Pose::Tumble(self.age);
            f.who.step(dt, t.audio, 0.0);
            if f.v.y > 0.0 && (f.p.x - ship_x - 6.0).abs() < 16.0 && f.p.y > deck {
                f.aboard = Some(0.0);
                w.shake = 1.5;
            } else if f.p.y > w.sea.y(f.p.x) + 4.0 {
                f.wet = true;
                let at = vec2(f.p.x, w.sea.y(f.p.x));
                w.bits.splash(&mut w.rng, at, 5.0, 90.0, 22, foam);
                w.sea.dent(at.x, 7.0, 80.0);
            }
        }
        if let Some(u) = chase {
            if !w.cat_busy() && cat_u > u + 8.0 {
                w.cat_to((u + 4.0).max(-40.0), Ship::deck(u) + 6.0);
            }
        }
        self.flyers.retain(|f| f.p.x > -30.0);
    }
}
