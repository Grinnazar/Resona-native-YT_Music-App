//! The mourning angels. Nobody ever sees them move, but whenever it gets dark for a moment they
//! stand closer to her. When her light reaches all of them they remember what they are.

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep};
use crate::tale::canvas::shine;
use crate::tale::night::beasts::Purr;
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{take, Cam, Take};
use crate::tale::night::figure::{Body, Extra, Pose, Who};
use crate::tale::night::sky;
use crate::tale::night::solid::{v3, Lamp, Painter, V3};
use crate::tale::night::{Flock, World, BLUE};
use crate::tale::Tick;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;

struct Statue {
    body: Body,
    /// Its place around her, 0..1, and how much closer than the others it comes.
    lap: f32,
    haste: f32,
    /// The light it carries afterwards.
    light: f32,
}

/// Pictures between two moments of darkness.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shot {
    /// Around her.
    Her,
    /// Her face, and one of them behind her.
    Behind(usize),
    /// Over the wing of one of them.
    Over(usize),
    /// Only its face.
    Stare(usize),
}

pub struct Angels {
    mid: V3,
    ring: Vec<Statue>,
    /// Seconds of darkness that are left, and since when it has been light.
    night: f32,
    since: f32,
    count: usize,
    shot: Shot,
    side: f32,
    /// Where she looked when the picture began.
    face: f32,
    /// Since when they are awake.
    woke: Option<f32>,
    /// They stand in two rows along her way.
    guard: bool,
    beam: f32,
    freed: bool,
}

impl Default for Angels {
    fn default() -> Self {
        Self { mid: V3::ZERO, ring: Vec::new(), night: 0.0, since: 0.0, count: 0, shot: Shot::Her, side: 1.0, face: 0.0, woke: None, guard: false, beam: 0.0, freed: false }
    }
}

const HER: [Take; 5] = [
    take(0.30, 4.6, 2.2, 1.25).moves(0.03, 0.0, 0.05),
    take(PI - 0.5, 5.4, 3.4, 0.9).moves(0.05, 0.0, 0.10),
    take(0.9, 6.0, 1.0, 1.35).moves(0.04, 0.0, 0.12),
    take(PI - 0.35, 3.4, 0.5, 1.45).moves(0.03, 0.02, 0.0),
    take(0.1, 6.4, 5.2, 0.5).moves(0.05, 0.0, 0.10),
];
/// She hangs in the column of light.
const RISE: [Take; 4] = [
    take(PI - 0.35, 5.0, 0.6, 1.75).moves(0.10, 0.02, 0.0),
    take(PI + 0.4, 3.0, 1.5, 1.65).moves(-0.12, 0.05, 0.0),
    take(0.4, 6.4, 5.0, 0.9).moves(0.12, 0.0, 0.0),
    take(PI - 0.2, 7.4, 1.2, 2.0).moves(0.06, 0.0, 0.0),
];
const GUARD: [Take; 4] = [
    take(PI - 0.12, 4.4, 1.5, 1.3).moves(0.02, 0.0, 0.0),
    take(0.10, 4.8, 2.3, 1.3).moves(0.0, 0.0, 0.0),
    take(PI + 0.25, 6.6, 3.6, 1.0).moves(0.03, 0.0, 0.0),
    take(PI - 0.5, 2.6, 0.6, 1.5).moves(0.05, 0.0, 0.0),
];

impl Angels {
    /// It is dark: everybody takes another place, and so does the camera.
    fn shift(&mut self, w: &mut World, t: &Tick) {
        self.count += 1;
        let done = t.since() / (t.since() + t.to_peak().max(0.0)).max(0.1);
        let her = self.mid;
        let near = lerp(7.8, 1.75, smoothstep(0.0, 1.0, done.powf(0.85)));
        let n = self.ring.len();
        for (i, s) in self.ring.iter_mut().enumerate() {
            s.lap += 0.02 * w.rng.signed();
            let far = (near * s.haste).max(1.45);
            let ang = s.lap * TAU;
            let at = her + v3(ang.sin(), 0.0, ang.cos()) * far;
            let to = her - at;
            let b = &mut s.body;
            let bold = 1.0 - smoothstep(2.2, 6.5, far) + 0.25 * w.rng.signed();
            b.pose = if bold < 0.30 { Pose::Weep } else if bold < 0.75 || i % 3 == 0 { Pose::Reach } else { Pose::Swing(0.15 + 0.3 * w.rng.unit()) };
            b.wings = smoothstep(0.35, 1.0, bold) * (0.7 + 0.3 * w.rng.unit());
            b.gaze = (bold > 0.30).then(|| w.girl.eyes());
            b.place(at, to.x.atan2(to.z) + 0.15 * w.rng.signed());
        }
        self.side = -self.side;
        let i = w.rng.below(n);
        let nearest = (0..n).min_by(|a, b| {
            let d = |i: usize| (self.ring[i].body.at - her).len();
            d(*a).total_cmp(&d(*b))
        });
        let nearest = nearest.unwrap_or(0);
        self.shot = match self.count % 5 {
            0 | 3 => Shot::Her,
            1 => Shot::Behind(if near < 6.0 { nearest } else { i }),
            2 => Shot::Over(nearest),
            _ => Shot::Stare(nearest),
        };
        if self.shot == Shot::Her {
            w.cam.side = self.side;
            let yaw = w.girl.yaw;
            self.face = yaw;
            w.shoot(&HER, her, yaw);
            // One of them always stands in the free part of the picture.
            let (eye, to) = Cam::spot(&w.cam.now, 0.6, her, yaw);
            let dir = w.free_side(eye, to, self.side, w.cam.now.zoom);
            let (e, d) = ((eye - her).flat(), v3(dir.sin(), 0.0, dir.cos()));
            let far = (near * 1.05).max(2.0);
            let half = e.dot(d);
            let root = half * half - e.dot(e) + far * far;
            if root > 0.0 {
                let q = e + d * (root.sqrt() - half);
                let want = q.x.atan2(q.z) / TAU;
                let gap = |lap: f32| (want - lap + 0.5).rem_euclid(1.0) - 0.5;
                let turn = self.ring.iter().map(|s| gap(s.lap)).min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0);
                for s in &mut self.ring {
                    let b = &mut s.body;
                    let r = (b.at - her).len();
                    s.lap += turn;
                    let ang = s.lap * TAU;
                    b.place(her + v3(ang.sin(), 0.0, ang.cos()) * r, ang + PI);
                }
            }
        } else {
            w.cam.cut(take(0.0, 3.0, 1.5, 1.4));
        }
        // She turns to whoever has come closest; when it stands behind her in the picture, she
        // has not noticed it yet.
        let to = self.ring[nearest].body.at - her;
        let yaw = to.x.atan2(to.z);
        if let Shot::Behind(k) = self.shot {
            let to = self.ring[k].body.at - her;
            w.girl.place(her, to.x.atan2(to.z) + PI + 0.25 * self.side);
        }
        w.girl.goal_yaw = yaw;
    }

    /// Two rows beside the path, wings open, a light in every hand.
    fn line_up(&mut self, w: &mut World) {
        self.guard = true;
        let z = w.girl.at.z;
        for (i, s) in self.ring.iter_mut().enumerate() {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let zz = z + 2.0 + 2.1 * (i / 2) as f32;
            let at = w.set.path.at(zz) + v3(side * 1.55, 0.0, 0.0);
            s.body.pose = Pose::Lift;
            s.body.wings = 1.0;
            s.body.gaze = None;
            s.body.place(at, -side * (PI * 0.5 + 0.25));
        }
        let at = w.girl.at;
        w.make_room(at + v3(0.0, 0.0, 5.0), 5.2);
        w.cam.side = -w.cam.side;
        w.cam.cut(GUARD[1]);
    }
}

impl Act for Angels {
    fn begin(&mut self, w: &mut World, _: &Tick) {
        w.go_home();
        w.turn_to(sky::PALE, 0.1);
        w.wind = v3(0.5, 0.0, 0.2);
        let z = 14.0 + 34.0 * w.rng.unit();
        self.mid = w.set.path.at(z);
        w.make_room(self.mid, 4.6);
        let yaw = w.rng.signed();
        w.arrive(self.mid, yaw);
        w.flock = Flock::Ring(self.mid + V3::UP * 1.7, 1.25);
        w.cat.place(self.mid + v3(-0.8, 0.0, 0.4), 2.0);
        w.girl.sings = false;
        w.posts_from = z - 30.0;
        for i in 0..8 {
            let mut body = Body::new(Who::Angel, self.mid, 0.0);
            body.worn.push(Extra::Wings);
            self.ring.push(Statue { body, lap: (i as f32 + 0.4 * w.rng.signed()) / 8.0, haste: w.rng.range(0.82, 1.25), light: 0.0 });
        }
        self.side = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
    }

    fn welcome(&self) -> bool {
        false
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        if self.count == 0 {
            // The first picture shows her, and one of them far away.
            self.count = 2;
            self.shift(w, t);
        }
        self.since += dt;
        let left = t.to_peak();
        if self.woke.is_none() {
            // Before it goes out, the light flickers.
            let calm = lerp(3.4, 1.5, a.loud) - 0.5 * a.heat;
            let fear = smoothstep(calm * 0.6, calm, self.since);
            w.lamp = 1.0 - 0.55 * fear * smoothstep(0.0, 0.5, noise1(w.time * 21.0)) - 0.15 * fear;
            let hit = a.snare || a.drop > 0.0 || a.beat && w.rng.chance(0.5);
            if self.night <= 0.0 && left > 1.6 && (hit && self.since > calm || self.since > calm * 1.8) {
                self.night = 0.13 + 0.10 * w.rng.unit();
                self.since = 0.0;
                if a.heat > 0.5 && w.rng.chance(0.4) {
                    w.lightning();
                }
            }
            // The last darkness is long: one hears them come.
            if left < 0.62 && self.night <= 0.0 && self.woke.is_none() {
                self.night = left.max(0.0) + 0.02;
                self.since = -9.0;
            }
            if self.night > 0.0 {
                let old = self.night;
                self.night -= dt;
                w.dark = 1.0;
                w.lamp = 0.0;
                if self.since < -5.0 {
                    if self.night <= 0.0 {
                        self.woke = Some(0.0);
                    }
                } else if old > 0.06 && self.night <= 0.06 {
                    self.shift(w, t);
                }
            }
            w.cat.mood = Purr::Hiss;
            let near = self.ring.iter().min_by(|a, b| (a.body.at - w.cat.at).len().total_cmp(&(b.body.at - w.cat.at).len()));
            if let Some(s) = near {
                let d = s.body.at - w.cat.at;
                ease(&mut w.cat.yaw, d.x.atan2(d.z), 0.15, dt);
                w.cat.gaze = Some(s.body.bones.head.at);
                w.girl.gaze = (self.since > 0.35).then_some(s.body.bones.head.at);
            }
            w.girl.pose = if self.since > 0.5 || self.count > 4 { Pose::Lift } else { Pose::Stand };
        }

        let her = w.girl.at;
        if let Some(s) = &mut self.woke {
            let fresh = *s == 0.0;
            *s += dt;
            let s = *s;
            if fresh {
                // Light!
                w.dark = 0.0;
                w.white = 0.9;
                w.flare = 0.9;
                w.turn_to(sky::SILVER, 2.5);
                w.lamp = 1.0;
                w.cam.shake = 1.0;
                w.gust = 1.0;
                w.cat.mood = Purr::Sit;
                w.cat.gaze = None;
                w.girl.gaze = None;
                w.wear(Extra::Wings);
                w.wake_angels();
                w.girl.sings = true;
                w.cam.side = self.side;
                w.cam.cut(RISE[0]);
                self.face = w.girl.yaw;
                w.girl.goal_yaw = self.face;
                let n = self.ring.len();
                for (i, g) in self.ring.iter_mut().enumerate() {
                    // A half circle behind her, open to the camera.
                    let k = (i as f32 + 0.5) / n as f32;
                    let ang = self.face + PI + (k - 0.5) * 3.9;
                    let at = her + v3(ang.sin(), 0.0, ang.cos()) * if i % 2 == 0 { 2.1 } else { 3.1 };
                    g.body.pose = if i % 2 == 0 { Pose::Kneel } else { Pose::Cheer };
                    g.body.wings = 1.0;
                    g.body.gaze = Some(her + V3::UP * 2.4);
                    g.body.place(at, ang + PI);
                }
            }
            for g in &mut self.ring {
                ease(&mut g.light, 1.0, 0.8, dt);
            }
            ease(&mut self.beam, if s < 5.2 { 1.0 } else { 0.0 }, if s < 5.2 { 0.10 } else { 0.9 }, dt);
            // White feathers out of the sky.
            let much = if s < 1.0 { 90.0 } else if s < 6.0 { 26.0 } else { 7.0 };
            if w.rng.rate(much, dt) {
                let at = her + v3(w.rng.signed() * 3.4, 2.4 + 2.6 * w.rng.unit(), w.rng.signed() * 3.4);
                w.bits.add(&mut w.rng, Bit::Feather, at, V3::ZERO, 7.0, shine(232, 240, 255));
            }
            if s < 5.6 {
                let up = 0.85 * smoothstep(0.15, 1.6, s) * (1.0 - smoothstep(4.2, 5.4, s)) + 0.05 * (s * 2.2).sin() * smoothstep(1.0, 2.0, s) * (1.0 - smoothstep(4.0, 5.0, s));
                w.girl.pose = if up > 0.12 { Pose::Float } else { Pose::Stand };
                w.girl.at.y = up;
                w.girl.floor = up;
                w.flock = Flock::Spiral(her + V3::UP * 0.4, 2.3, 6.0);
                if !self.freed && s > 1.2 {
                    self.freed = true;
                    for g in self.ring.iter().step_by(3) {
                        let at = g.body.at + V3::UP * 1.6;
                        w.free(at, BLUE);
                    }
                }
                w.film(t, &RISE, 2.6);
            } else {
                w.girl.at.y = 0.0;
                w.girl.floor = 0.0;
                if !self.guard && t.left() > 4.0 {
                    // One last time it gets dark, and nobody is afraid any more.
                    if self.night <= 0.0 {
                        self.night = 0.30;
                    }
                    self.night -= dt;
                    w.dark = 1.0;
                    if self.night <= 0.15 {
                        self.line_up(w);
                        w.flock = Flock::Train;
                        self.night = 0.0;
                    }
                }
                if self.guard {
                    w.girl.pose = Pose::Stand;
                    let to = w.set.path.at(w.girl.at.z + 1.6);
                    w.girl.walk_to(to, 1.0, dt);
                    w.cat.mood = if w.cat.mood == Purr::Sit { Purr::Walk } else { w.cat.mood };
                    w.heel(dt);
                }
                w.film(t, if self.guard { &GUARD } else { &RISE }, 3.6);
            }
            return;
        }

        // The camera while they come.
        let (shift, h, side) = (w.shift, w.h, self.side);
        let up = |b: &Body, y: f32| b.at + V3::UP * y;
        match self.shot {
            Shot::Her => {
                w.cam.follow(dt, her, self.face);
            }
            Shot::Behind(i) => {
                let b = &self.ring[i].body;
                w.cam.across(dt, up(&w.girl, 1.4), up(b, 1.45), 1.5, 1.42, 1.15, side, shift, h);
            }
            Shot::Over(i) => {
                let b = &self.ring[i].body;
                w.cam.across(dt, up(b, 1.5), up(&w.girl, 1.25), 1.9, 1.95, 1.15, side, shift, h);
            }
            Shot::Stare(i) => {
                let b = &self.ring[i].body;
                let to = b.bones.head.at - V3::UP * 0.05;
                let eye = to + b.bones.head.turn.z.flat().unit() * (1.25 - 0.10 * w.cam.age.min(3.0)) + V3::UP * 0.06;
                w.cam.side = side;
                w.cam.track(dt, eye, to, 1.2, 0.3);
            }
        }
    }

    fn end(&mut self, w: &mut World) {
        w.lamp = 1.0;
        w.dark = 0.0;
        w.girl.at.y = 0.0;
        w.girl.floor = 0.0;
        w.girl.pose = Pose::Stand;
        w.girl.gaze = None;
        w.girl.sings = true;
        w.cat.gaze = None;
        w.cat.mood = Purr::Walk;
        w.posts_from = -900.0;
        w.wear(Extra::Wings);
        w.wake_angels();
        w.meet(Who::Angel);
        w.refill();
        w.flock = Flock::Train;
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        if self.beam > 0.02 {
            let k = self.beam * (0.50 + 0.25 * w.pulse);
            out.push(Lamp { at: self.mid + V3::UP * 4.6, reach: 10.0, color: [1.0 * k, 1.08 * k, 1.3 * k] });
        }
        for g in self.ring.iter().filter(|_| self.guard).step_by(2) {
            let k = g.light * (0.45 + 0.4 * w.pulse);
            out.push(Lamp { at: g.body.palm(1) + V3::UP * 0.2, reach: 2.6, color: [0.55 * k, 0.75 * k, 1.1 * k] });
        }
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        p.tint = [1.1, 1.1, 1.15];
        let eye = p.eye.at;
        let lens = p.near;
        for s in &self.ring {
            // Nobody stands right before the lens.
            let near = (s.body.at - eye).flat().len();
            if near > 1.1 {
                p.near = if near < 2.4 { 0.75 } else { lens };
                s.body.draw(p, &w.kit.skins);
            }
        }
        p.near = lens;
        p.tint = [1.0; 3];
    }

    fn shadows(&self, p: &mut Painter, w: &World) {
        for s in &self.ring {
            if (s.body.at - p.eye.at).flat().len() > 1.1 {
                w.shadow(p, s.body.at, 0.5);
            }
        }
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        if self.beam > 0.02 {
            let blue = shine(196, 220, 255);
            let k = self.beam * (0.34 + 0.16 * w.pulse);
            p.shaft(self.mid + V3::UP * 11.0, 1.1, self.mid - V3::UP * 6.0, 2.9, blue, k);
            p.shaft(self.mid + V3::UP * 11.0, 0.35, self.mid - V3::UP * 4.0, 1.2, shine(255, 255, 255), k * 0.7);
        }
        for (i, s) in self.ring.iter().enumerate() {
            if s.light < 0.02 {
                continue;
            }
            // A thin ring of light above every head.
            let c = s.body.bones.head.at + V3::UP * 0.26;
            let hue = shine(255, 236, 186);
            for k in 0..16 {
                let ang = k as f32 / 16.0 * TAU;
                p.dot(c + v3(ang.sin() * 0.15, 0.0, ang.cos() * 0.15), hue, s.light, true);
            }
            if self.guard {
                let l = w.level(i * 2);
                p.halo(s.body.palm(1) + V3::UP * 0.10, 0.32 + 0.35 * l, shine(170, 208, 255), s.light * (0.5 + 0.4 * l));
            }
        }
    }
}
