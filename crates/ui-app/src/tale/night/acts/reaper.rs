//! Death himself waits in front of the church. He mows for her under a red moon and sends the
//! gravestones flying, until her light is stronger, or until he meets the cat.

use std::collections::VecDeque;

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep};
use crate::tale::canvas::{ink, shine};
use crate::tale::night::beasts::Purr;
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{take, Take};
use crate::tale::night::figure::{Body, Pose, Who};
use crate::tale::night::party::Party;
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, Lamp, Painter, Place, Turn, V3};
use crate::tale::night::yard::{Thing, What};
use crate::tale::night::{held, Flock, World, ROSE};
use crate::tale::Tick;

const PI: f32 = std::f32::consts::PI;
const SIZE: f32 = 2.5;

/// A stone the blade has torn out of the ground.
struct Flying {
    thing: Thing,
    vel: V3,
    axis: V3,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Shot {
    /// From behind her up to him.
    #[default]
    Up,
    /// Over his shoulder down to her.
    Down,
    /// Both from the side.
    Side,
    /// Around her.
    Her,
    /// His face.
    Face,
    /// The cat in his hand.
    Palm,
}

#[derive(Default)]
pub struct Reaper {
    mid: V3,
    him: Option<Body>,
    /// How far he has come out of the ground.
    up: f32,
    /// Where he stands around her.
    ang: f32,
    /// 0 = the scythe is raised, 1 = it has gone through; and when the stroke began.
    swing: f32,
    stroke: Option<f32>,
    /// 0 = it stands beside him, 1 = held with both hands.
    raise: f32,
    rest: f32,
    trail: VecDeque<(V3, V3)>,
    shield: f32,
    flying: Vec<Flying>,
    won: Option<f32>,
    /// He meets the cat.
    love: bool,
    hearts: Vec<(V3, f32, f32)>,
    /// How much of him is still here.
    there: f32,
    /// The scythe has left his hands.
    dropped: bool,
    held_cat: bool,
    shot: Shot,
    side: f32,
    front: f32,
    /// What comes after it: everybody dances.
    party: Option<Party>,
}

const HER: [Take; 3] = [take(PI - 0.4, 3.6, 0.5, 1.6).moves(0.05, 0.02, 0.0), take(PI + 0.25, 5.8, 3.8, 1.2).moves(0.07, 0.0, 0.0), take(PI - 0.6, 2.2, 1.45, 1.35).moves(0.04, 0.0, 0.0)];
const HIM: [Take; 3] = [take(PI - 0.45, 3.4, 3.2, 3.75).moves(0.05, 0.0, 0.10), take(PI + 0.3, 5.2, 1.2, 3.1).moves(-0.04, 0.0, 0.0), take(PI - 0.7, 3.0, 4.4, 3.8).moves(0.05, 0.0, 0.0)];
/// She and the tall one side by side.
const BOTH: [Take; 4] = [take(PI - 0.35, 7.0, 1.0, 2.2).moves(0.04, 0.0, 0.0), take(PI + 0.5, 8.2, 3.4, 2.0).moves(0.04, 0.0, 0.0), take(0.35, 7.4, 2.6, 2.1).moves(0.03, 0.0, 0.0), take(PI - 0.15, 6.4, 0.5, 2.4).moves(0.03, 0.0, 0.0)];
const ALONE: [Take; 4] = [take(PI - 0.35, 4.2, 0.9, 1.4).moves(0.04, 0.0, 0.0), take(PI + 0.4, 5.6, 2.4, 1.2).moves(0.04, 0.0, 0.0), take(0.3, 5.2, 2.2, 1.4).moves(0.03, 0.0, 0.0), take(PI - 0.5, 2.6, 1.4, 1.35).moves(0.03, 0.0, 0.0)];

impl Reaper {
    fn blade(&self, him: &Body) -> Place {
        let k = self.swing;
        let lead = him.front() * (1.0 - 0.7 * k) - him.right() * (0.2 + 0.8 * k) - V3::UP * (0.5 * (1.0 - k));
        // At rest the pole stands upright and the blade hangs over his hood.
        let calm = him.front() * 0.45 - him.right() * 0.9;
        let high = him.palm(1);
        let low = (high - V3::UP + him.right() * 0.10).to(him.palm(0), self.raise);
        held(low, high, calm.to(lead, self.raise), him.size)
    }

    /// The blade tears out whatever stands closest to its way.
    fn tear(&mut self, w: &mut World, at: V3, dir: V3) {
        let hit = |t: &Thing| matches!(t.what, What::Stone(_) | What::Cross | What::Celtic);
        let best = (0..w.set.things.len()).filter(|i| hit(&w.set.things[*i])).map(|i| (i, (w.set.things[i].at - at).flat().len())).min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((i, far)) = best else { return };
        if far > 9.0 {
            return;
        }
        let thing = w.set.things.swap_remove(i);
        let vel = dir.flat().unit() * w.rng.range(2.5, 5.0) + V3::UP * w.rng.range(4.5, 7.0) + v3(w.rng.signed(), 0.0, w.rng.signed());
        let axis = v3(w.rng.signed(), 0.4 * w.rng.signed(), w.rng.signed()).unit() * w.rng.range(3.0, 7.0);
        let from = thing.at;
        w.bits.burst(&mut w.rng, Bit::Splinter, from, 3.6, 26, 1.8, |r| if r > 0.5 { ink(96, 84, 76) } else { ink(150, 148, 150) });
        w.bits.burst(&mut w.rng, Bit::Puff, from, 1.2, 8, 1.4, |_| ink(120, 72, 76));
        self.flying.push(Flying { thing, vel, axis });
    }

    fn heart(&mut self, at: V3, look: f32) {
        if self.hearts.len() < 24 {
            self.hearts.push((at, 0.0, look));
        }
    }
}

impl Act for Reaper {
    fn begin(&mut self, w: &mut World, _: &Tick) {
        w.go_home();
        w.turn_to(sky::BLOOD, 0.1);
        w.wind = v3(1.3, 0.0, 0.5);
        let z = 46.0 + 6.0 * w.rng.unit();
        self.mid = w.set.path.at(z);
        w.make_room(self.mid, 5.6);
        w.sky.moon = [0.42 * if w.rng.chance(0.5) { 1.0 } else { -1.0 } + 0.1 * w.rng.signed(), 0.40];
        w.arrive(self.mid - v3(0.0, 0.0, 2.4), 0.0);
        self.love = w.rng.chance(0.5);
        self.there = 1.0;
        self.ang = 0.15 * w.rng.signed();
        self.side = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
        self.front = self.side;
        let mut him = Body::new(Who::Reaper, self.mid, PI);
        him.size = SIZE;
        him.pose = Pose::Swing(0.0);
        him.place(self.mid + v3(0.0, -4.6, 4.2), PI);
        self.him = Some(him);
        w.girl.sings = false;
        w.flock = Flock::Ring(self.mid + V3::UP * 1.4, 1.7);
        w.posts_from = z + 40.0;
        w.cam.side = self.side;
    }

    fn welcome(&self) -> bool {
        false
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let Some(mut him) = self.him.take() else { return };
        let since = t.since();
        let left = t.to_peak();
        let build = smoothstep(0.0, 1.0, since / (since + left.max(0.0)).max(0.1));
        self.rest += dt;
        self.shield *= (-dt / 0.25).exp();

        // He rises out of the ground, bats and earth fly.
        if self.up == 0.0 {
            w.bat_cloud(self.mid + v3(0.0, 1.0, 4.2), 22);
            w.cam.shake = 0.8;
        }
        self.up = (self.up + dt / 2.4).min(1.0);
        if self.up < 0.9 && w.rng.rate(60.0, dt) {
            let at = him.at.flat() + v3(w.rng.signed() * 1.2, 0.1, w.rng.signed() * 1.2);
            let vel = v3(w.rng.signed(), 2.0 + 2.0 * w.rng.unit(), w.rng.signed());
            w.bits.add(&mut w.rng, Bit::Splinter, at, vel, 1.4, ink(92, 70, 66));
        }
        let risen = smoothstep(0.0, 1.0, self.up);

        if self.won.is_none() {
            // He circles around her; the music brings him closer.
            // The moon stays behind him as long as it can.
            let to = w.sky.moon[0] * 0.8 + 0.55 * (w.time * 0.23).sin();
            ease(&mut self.ang, to, 2.0, dt);
            let far = lerp(6.2, 5.3, build) + 0.3 * noise1(w.time * 0.4);
            let at = self.mid + v3(self.ang.sin(), 0.0, self.ang.cos()) * far + V3::UP * (4.6 * (risen - 1.0) + 0.10 * (w.time * 1.3).sin() + 0.08);
            him.glide(at, dt);
            let to = w.girl.at - at;
            him.goal_yaw = to.x.atan2(to.z);
            him.gaze = Some(w.girl.eyes());

            // Strokes on the beat.
            let calm = lerp(2.3, 1.25, build);
            let hit = a.kick || a.snare || a.drop > 0.0 || a.beat;
            let last = left < 0.85;
            if self.stroke.is_none() && self.up >= 1.0 && self.rest > calm && (hit || self.rest > calm * 1.7) && !last {
                self.stroke = Some(0.0);
                self.rest = 0.0;
                w.gust = 0.8;
            }
            if let Some(s) = &mut self.stroke {
                let old = *s;
                *s += dt;
                let s = *s;
                self.swing = smoothstep(0.0, 0.24, s) * (1.0 - smoothstep(0.55, 1.15, s));
                if old < 0.13 && s >= 0.13 {
                    // It hits the ring of souls around her.
                    self.shield = 1.0;
                    w.cam.shake = 0.8;
                    w.white = w.white.max(0.10);
                    w.flare = w.flare.max(0.5);
                    let b = self.blade(&him);
                    let (tip, foot) = (b.of(v3(-0.80, 0.90, 0.0)), b.of(v3(0.0, 1.1, 0.0)));
                    let at = tip.to(w.girl.at + V3::UP * 1.2, 0.35);
                    w.bits.burst(&mut w.rng, Bit::Spark, at, 5.0, 40, 0.9, |r| if r > 0.5 { shine(190, 236, 255) } else { shine(255, 200, 150) });
                    for s in &mut w.souls {
                        let d = (s.at - him.at).flat().unit();
                        s.vel += d * 3.4 + V3::UP * 0.8;
                    }
                    let dir = tip - foot;
                    self.tear(w, tip.flat(), dir);
                    if build > 0.5 {
                        self.tear(w, him.at.flat() - dir * 1.5, dir);
                    }
                }
                if s > 1.15 {
                    self.stroke = None;
                }
            }
            let ready = self.stroke.is_some() || self.rest > calm * 0.55 && self.up >= 1.0 || last;
            ease(&mut self.raise, f32::from(u8::from(ready)), 0.12, dt);
            him.pose = if ready { Pose::Swing(self.swing) } else { Pose::Stand };
            him.hold[1] = (!ready).then(|| him.at + V3::UP * (1.22 * SIZE) + him.right() * (0.42 * SIZE) + him.front() * (0.18 * SIZE));

            // She holds her ground, and jumps aside when the blade comes.
            let duck = self.stroke.is_some_and(|s| s < 0.55);
            let dodge = if self.stroke.is_some() { 0.75 } else { 0.0 };
            let to = self.mid + him.right() * dodge * self.side;
            if since < 1.6 {
                w.girl.walk_to(self.mid, 1.7, dt);
            } else {
                w.girl.walk_to(to, 2.4, dt);
            }
            let d = him.at - w.girl.at;
            w.girl.goal_yaw = d.x.atan2(d.z);
            w.girl.gaze = Some(him.bones.head.at);
            w.girl.pose = if duck { Pose::Brace } else if since > 1.8 { Pose::Lift } else { Pose::Stand };
            w.flock = Flock::Ring(w.girl.at + V3::UP * 1.35, 1.55);
            // The cat hides behind her, or it does not.
            if last && self.love {
                let to = w.girl.at + d.flat().unit() * 1.5;
                w.cat.walk_to(to, 4.2, dt);
            } else {
                w.cat.mood = Purr::Hiss;
                let to = w.girl.at - d.flat().unit() * 0.7 + w.girl.right() * 0.5;
                if (w.cat.at - to).flat().len() > 0.8 {
                    w.cat.mood = Purr::Walk;
                    w.cat.walk_to(to, 2.6, dt);
                } else {
                    w.cat.yaw = d.x.atan2(d.z);
                }
            }
            if last {
                // The last one comes slowly.
                self.swing = 0.0;
                self.stroke = None;
                him.pose = Pose::Swing(0.0);
                w.dark = w.dark.max(0.22 * smoothstep(0.85, 0.1, left));
                if left < 0.10 {
                    self.won = Some(0.0);
                    w.girl.sings = true;
                    w.cam.shake = 1.0;
                    w.gust = 1.0;
                    if self.love {
                        w.white = 0.25;
                        self.swing = 0.42;
                        w.cat.mood = Purr::Sit;
                    } else {
                        w.white = 0.9;
                        w.flare = 2.0;
                        self.shield = 1.0;
                    }
                }
            }
        }

        if let Some(s) = self.won {
            let s = s + dt;
            self.won = Some(s);
            let d = him.at - w.girl.at;
            if s > if self.love { 6.2 } else { 4.3 } && self.party.is_none() && t.left() > 5.0 {
                // The loudest part is not over yet.
                self.party = Some(Party::new(w, self.mid, PI, self.love));
                w.turn_to(sky::STAGE, 0.6);
                self.there = f32::from(u8::from(self.love));
            }
            if let Some(mut p) = self.party.take() {
                p.step(w, t, self.love.then_some(&mut him));
                self.party = Some(p);
                if self.love {
                    // The best place of all is on his head.
                    w.cat.at = him.bones.head.of(v3(0.0, 0.205, 0.0));
                    w.cat.yaw = him.yaw;
                    w.cat.mood = Purr::Dance;
                    w.cat.glow = 1.8;
                }
            } else if self.love {
                self.befriend(w, &mut him, s, dt, a.beat || a.kick);
            } else {
                // Light from every soul; he turns into petals and crows.
                w.girl.pose = if s < 4.0 { Pose::Lift } else { Pose::Stand };
                w.girl.goal_yaw = d.x.atan2(d.z);
                w.flare = w.flare.max(1.2 * smoothstep(3.6, 0.6, s));
                w.flock = Flock::Ring(w.girl.at + V3::UP * 1.9, 2.0);
                him.pose = Pose::Brace;
                him.gaze = None;
                him.vel = V3::ZERO;
                him.at -= him.front() * (dt * 0.35 * smoothstep(3.0, 0.0, s));
                w.wind = him.front() * -4.0 * smoothstep(4.0, 1.0, s) + v3(0.5, 0.0, 0.2);
                if s > 0.9 {
                    if !self.dropped {
                        self.dropped = true;
                        let at = him.at.flat() + him.right() * 1.3;
                        w.plant_scythe(at, SIZE * 0.96);
                        w.turn_to(sky::SILVER, 4.5);
                    }
                    let old = self.there;
                    self.there = (1.0 - (s - 0.9) / 2.6).max(0.0);
                    if old > 0.0 && w.rng.rate(120.0, dt) {
                        let k = 1.0 - self.there;
                        // It begins at the hem of his robe.
                        let at = him.at + v3(w.rng.signed() * 0.9, 0.3 + 4.0 * k * w.rng.unit(), w.rng.signed() * 0.9);
                        let vel = v3(w.rng.signed(), 1.2, w.rng.signed()) - him.front() * 1.5;
                        let hue = if w.rng.chance(0.6) { ink(226, 60, 110) } else { ink(120, 24, 54) };
                        w.bits.add(&mut w.rng, Bit::Petal, at, vel, 8.0, hue);
                    }
                    if old > 0.5 && self.there <= 0.5 {
                        for i in 0..5 {
                            let at = him.at + V3::UP * (2.0 + 0.4 * i as f32);
                            w.free(at, ROSE);
                        }
                        let at = him.at + V3::UP * 2.6;
                        w.bat_cloud(at, 26);
                    }
                }
                if s > 5.0 {
                    let to = w.set.path.at(w.girl.at.z + 1.6);
                    w.girl.walk_to(to, 0.95, dt);
                    w.girl.gaze = None;
                    w.flock = Flock::Train;
                    w.cat.mood = Purr::Walk;
                    w.heel(dt);
                } else {
                    w.cat.mood = Purr::Sit;
                }
            }
            if s < 1.0 {
                // Whoever did not see it: this is the moment.
                self.shot = if self.love { Shot::Side } else { Shot::Up };
            }
        }

        let wind = w.wind * (1.0 + w.gust);
        him.step(dt, a, wind);
        if self.stroke.is_some() && self.won.is_none() {
            let b = self.blade(&him);
            self.trail.push_front((b.of(v3(0.05, 1.16, 0.0)), b.of(v3(-0.96, 0.84, 0.0))));
            self.trail.truncate(16);
        } else {
            self.trail.pop_back();
        }

        // Stones in the air come down again and stay where they fall.
        let mut down = Vec::new();
        for f in &mut self.flying {
            f.vel.y -= 9.8 * dt;
            f.thing.at += f.vel * dt;
            let n = f.axis.len();
            let axis = f.axis * (1.0 / n.max(0.01));
            f.thing.turn = spin(axis, n * dt).then(&f.thing.turn);
            if f.thing.at.y < 0.12 && f.vel.y < 0.0 {
                f.thing.at.y = 0.10;
                let yaw = f.thing.turn.z.x.atan2(f.thing.turn.z.z);
                f.thing.turn = Turn::yaw(yaw).then(&Turn::pitch(1.42)).then(&Turn::roll(0.1));
                down.push(f.thing);
            }
        }
        self.flying.retain(|f| f.thing.at.y > 0.101);
        for d in down {
            let at = d.at;
            w.bits.burst(&mut w.rng, Bit::Puff, at, 1.6, 9, 1.2, |_| ink(120, 80, 84));
            w.cam.shake = w.cam.shake.max(0.35);
            w.set.things.push(d);
        }
        for h in &mut self.hearts {
            h.1 += dt;
            h.0 += v3(0.25 * (h.1 * 3.0 + h.2 * 9.0).sin(), 0.55, 0.0) * dt;
        }
        self.hearts.retain(|h| h.1 < 2.6);

        if self.party.is_some() {
            self.him = Some(him);
            return;
        }
        // Pictures.
        let calm = self.won.is_some_and(|s| s > 1.0);
        if w.cam.due(a, if calm { 3.6 } else { 2.4 }) || w.cam.count == 0 {
            self.side = -self.side;
            let old = self.shot;
            for _ in 0..4 {
                self.shot = if calm {
                    if self.held_cat { [Shot::Palm, Shot::Her][w.rng.below(2)] } else { [Shot::Her, Shot::Side, Shot::Up][w.rng.below(3)] }
                } else {
                    [Shot::Up, Shot::Down, Shot::Side, Shot::Her, Shot::Face, Shot::Up][w.rng.below(6)]
                };
                if self.there < 0.2 {
                    self.shot = Shot::Her;
                }
                if self.shot != old {
                    break;
                }
            }
            if since < 2.0 {
                self.shot = Shot::Up;
            }
            w.cam.side = -self.side;
            w.cam.cut(HER[0]);
            let list: &[Take] = if self.shot == Shot::Face { &HIM } else if !calm { &HER } else if self.love { &BOTH } else { &ALONE };
            let (at, yaw) = if self.shot == Shot::Face { (him.at.flat(), him.yaw) } else { (between(w.girl.at, &him, calm && self.love), w.girl.yaw) };
            if matches!(self.shot, Shot::Her | Shot::Face) {
                w.shoot(list, at, yaw);
            }
        }
        let (shift, h, side) = (w.shift, w.h, self.side);
        let (her, he) = (w.girl.at, him.at.flat());
        match self.shot {
            Shot::Up => w.cam.across(dt, her + V3::UP * 1.3, he + V3::UP * (3.1 * risen).max(1.2), 2.7, 0.60, if calm { 0.85 } else { 0.92 }, side, shift, h),
            Shot::Down => w.cam.across(dt, he + V3::UP * 4.0, her + V3::UP * 0.8, 3.6, 5.4, 1.0, side, shift, h),
            Shot::Side => {
                let (l, r) = if self.front > 0.0 { (her, he) } else { (he, her) };
                w.cam.pair(dt, l, r, 0.7, 2.0, 1.15, self.front, shift, h);
            }
            Shot::Her => {
                let at = between(her, &him, calm && self.love);
                w.cam.follow(dt, at, w.girl.yaw);
            }
            Shot::Face => w.cam.follow(dt, he, him.yaw),
            Shot::Palm => {
                let to = w.cat.at + V3::UP * 0.45;
                let slow = 0.12 * w.cam.age;
                let eye = to + him.front() * (2.5 - slow) - him.right() * 0.8 + V3::UP * 0.30;
                w.cam.side = side;
                w.cam.track(dt, eye, to, 1.15, 0.3);
            }
        }
        self.him = Some(him);
    }

    fn end(&mut self, w: &mut World) {
        if !self.dropped {
            let at = self.mid + v3(2.2, 0.0, 1.0);
            w.plant_scythe(at, SIZE * 0.96);
        }
        for f in self.flying.drain(..) {
            let mut t = f.thing;
            t.at.y = 0.0;
            t.turn = Turn::yaw(t.look * 6.0);
            w.set.things.push(t);
        }
        if self.love {
            w.meet(Who::Reaper);
        }
        w.refill();
        w.girl.gaze = None;
        w.girl.pose = Pose::Stand;
        w.girl.smile = 0.0;
        w.girl.sings = true;
        w.cat.mood = Purr::Walk;
        w.cat.glow = 1.35;
        w.cat.at.y = 0.0;
        w.posts_from = -900.0;
        w.flock = Flock::Train;
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        if let (Some(h), true) = (&self.him, self.there > 0.3) {
            let k = 0.35 + 0.35 * w.pulse;
            out.push(Lamp { at: h.bones.chest.of(v3(0.0, 0.30, 0.55)), reach: 5.0, color: [0.9 * k, 0.30 * k, 0.34 * k] });
        }
        if let Some(q) = &self.party {
            q.lamps(w, out);
        } else if self.held_cat {
            out.push(Lamp { at: w.cat.at + V3::UP * 0.6 + (w.cam.at - w.cat.at).unit() * 0.6, reach: 1.7, color: [1.0, 0.72, 0.84] });
        }
        if self.shield > 0.05 {
            let k = self.shield * 1.3;
            out.push(Lamp { at: w.girl.at + V3::UP * 1.6, reach: 7.0, color: [0.5 * k, 0.85 * k, 1.0 * k] });
        }
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        let skins = &w.kit.skins;
        if let Some(h) = &self.him {
            if self.there > 0.02 {
                p.solid = self.there;
                p.tint = if self.party.is_some() { [2.3, 2.1, 2.4] } else { [1.5, 1.4, 1.5] };
                h.draw(p, skins);
                if !self.dropped {
                    p.mesh(&w.kit.scythe, &self.blade(h), skins);
                }
                p.tint = [1.0; 3];
                p.solid = 1.0;
            }
        }
        if let Some(q) = &self.party {
            q.draw(p, w);
        }
        for f in &self.flying {
            w.kit.draw_thing(p, &f.thing, &Default::default());
        }
        for (at, age, look) in &self.hearts {
            let k = smoothstep(0.0, 0.18, *age) * smoothstep(2.6, 2.0, *age);
            p.card(&w.kit.heart, *at, (0.20 + 0.10 * look) * k * (1.0 + 0.25 * w.pulse), false, false);
        }
    }

    fn shadows(&self, p: &mut Painter, w: &World) {
        if let (Some(h), true) = (&self.him, self.there > 0.5 && self.up > 0.5) {
            w.shadow(p, h.at.flat(), 1.3);
        }
        if let Some(q) = &self.party {
            q.shadows(p, w);
        }
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        if let Some(q) = &self.party {
            q.shine(p, w);
        }
        // What the blade leaves in the air.
        let n = self.trail.len();
        for i in 1..n {
            let ((a0, b0), (a1, b1)) = (self.trail[i - 1], self.trail[i]);
            let (k0, k1) = (1.0 - (i - 1) as f32 / 16.0, 1.0 - i as f32 / 16.0);
            let hue = shine(255, 120, 96);
            p.glare([(a0, 0.05 * k0), (b0, 0.8 * k0), (b1, 0.8 * k1)], hue);
            p.glare([(a0, 0.05 * k0), (b1, 0.8 * k1), (a1, 0.05 * k1)], hue);
        }
        if let (Some(h), true) = (&self.him, self.there > 0.2) {
            for x in [-0.036f32, 0.036] {
                let e = h.bones.head.of(v3(x, 0.008, 0.10));
                let hue = if self.love && self.won.is_some_and(|s| s > 0.8) { shine(255, 150, 190) } else { shine(255, 70, 50) };
                p.halo(e, 0.16 + 0.12 * w.pulse, hue, 0.85 * self.there);
            }
        }
        if self.shield > 0.03 {
            let mid = w.girl.at + V3::UP * 1.2;
            p.halo(mid, 2.5, shine(120, 200, 240), 0.5 * self.shield);
            for i in 0..150 {
                // A ball of light that shows only when it is hit.
                let y = 1.0 - 2.0 * (i as f32 + 0.5) / 150.0;
                let r = (1.0 - y * y).sqrt();
                let ang = i as f32 * 2.399 + w.time * 2.0;
                p.dot(mid + v3(ang.sin() * r, y, ang.cos() * r) * 1.9, shine(200, 240, 255), self.shield, true);
            }
        }
        if let (Some(s), Some(h), false) = (self.won, &self.him, self.love) {
            let k = smoothstep(0.0, 0.2, s) * smoothstep(3.4, 2.2, s);
            if k > 0.01 {
                let to = h.bones.chest.at;
                p.shaft(w.lantern_at(), 0.10, to + (to - w.lantern_at()) * 0.6, 0.9, shine(255, 226, 170), 0.9 * k);
                for s in w.souls.iter().take(12) {
                    p.shaft(s.at, 0.05, to + (to - s.at) * 0.5, 0.35, s.hue, 0.8 * k);
                }
            }
        }
    }
}

impl Reaper {
    /// The scythe hangs in the air, and there sits a cat.
    fn befriend(&mut self, w: &mut World, him: &mut Body, s: f32, dt: f32, beat: bool) {
        him.vel = V3::ZERO;
        let d = him.at - w.girl.at;
        w.girl.goal_yaw = d.x.atan2(d.z);
        w.girl.gaze = Some(if self.held_cat { w.cat.at } else { him.bones.head.at });
        let head = him.bones.head.at;
        w.wind = v3(0.5, 0.0, 0.2);
        if s < 1.7 {
            him.gaze = Some(w.cat.at);
            w.cat.mood = Purr::Sit;
            w.cat.yaw = d.x.atan2(d.z);
            w.cat.gaze = Some(head);
            w.girl.pose = Pose::Brace;
            ease(&mut self.swing, 0.12, 0.5, dt);
            him.pose = Pose::Swing(self.swing);
            if s > 0.7 && self.hearts.is_empty() {
                self.heart(head + V3::UP * 0.7, 1.0);
                w.turn_to(sky::LOVE, 3.0);
            }
            return;
        }
        if !self.dropped {
            self.dropped = true;
            let at = him.at.flat() + him.right() * 1.4;
            w.plant_scythe(at, SIZE * 0.96);
            w.cam.shake = 0.5;
        }
        w.girl.pose = if s < 4.4 { Pose::Cheer } else { Pose::Stand };
        w.girl.smile = 1.0;
        let front = him.front();
        if s < 3.4 {
            // He goes down on one knee and holds out his hand.
            him.pose = Pose::Kneel;
            him.gaze = Some(w.cat.at);
            him.hold = [Some(w.cat.at + V3::UP * 0.5 - front * 0.2), None];
            if s > 2.7 && !self.held_cat && !w.cat.leaps() {
                w.cat.leap_to(him.palm(0) + V3::UP * 0.06);
                self.held_cat = true;
            }
        } else {
            him.pose = Pose::Stand;
            let c = him.bones.chest;
            let bed = c.of(v3(-0.22, 0.13, 0.44)) + V3::UP * (0.03 * (w.time * 1.4).sin());
            him.hold[0] = Some(bed);
            // One finger strokes it from head to tail.
            let k = 0.5 + 0.5 * (w.time * 2.6).sin();
            him.hold[1] = Some(bed + V3::UP * (0.46 + 0.05 * k) + him.right() * (0.16 + 0.24 * k) - front * 0.12);
            him.gaze = Some(w.cat.at);
        }
        if self.held_cat && !w.cat.leaps() {
            w.cat.at = him.palm(0) + V3::UP * 0.07;
            w.cat.yaw = him.yaw + 0.55;
            w.cat.glow = 1.8;
            w.cat.mood = Purr::Rest;
            w.cat.gaze = None;
            if beat {
                let look = w.rng.unit();
                let at = w.cat.at + v3(w.rng.signed() * 0.4, 0.5 + 0.3 * w.rng.unit(), w.rng.signed() * 0.3);
                self.heart(at, look);
            }
        }
        if s > 5.2 {
            // From now on he goes with them for a while.
            let to = w.set.path.at(w.girl.at.z + 1.6);
            w.girl.walk_to(to, 0.8, dt);
            w.girl.gaze = Some(w.cat.at);
            w.flock = Flock::Train;
            let to = w.girl.at + v3(1.7 * self.side.signum(), 0.10 + 0.08 * (w.time * 1.4).sin(), 0.6);
            let step = him.at.to(to, 1.0 - (-dt / 1.4).exp());
            him.glide(step, dt);
            him.goal_yaw = w.girl.yaw;
        }
    }
}

/// Middle of both when they go together, else just hers.
fn between(her: V3, him: &Body, both: bool) -> V3 {
    if both { her.to(him.at.flat(), 0.5) } else { her }
}

/// Turn around any axis.
fn spin(axis: V3, a: f32) -> Turn {
    let (s, c) = a.sin_cos();
    let of = |v: V3| v * c + axis.cross(v) * s + axis * (axis.dot(v) * (1.0 - c));
    Turn { x: of(v3(1.0, 0.0, 0.0)), y: of(V3::UP), z: of(v3(0.0, 0.0, 1.0)) }
}
