//! A concert among the graves: the dead stand in rows behind her and all do the same steps, and
//! before them bony hands hold up little lights.

use super::beasts::Purr;
use super::bits::Kind as Bit;
use super::cam::{take, Take};
use super::figure::{Body, Extra, Pose, Who};
use super::solid::{v3, Lamp, Painter, Place, Turn, V3};
use super::{Flock, World};
use crate::progress_bar::scene::rng::{hash, noise1, smoothstep};
use crate::tale::canvas::{ink, shine, Ink};
use crate::tale::Tick;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;

struct Dancer {
    body: Body,
    /// Place in the wedge behind her: to the right, and back.
    place: (f32, f32),
    wait: f32,
    up: f32,
}

/// A hand that comes out of the ground and holds a light.
struct Hand {
    at: V3,
    wait: f32,
    up: f32,
    look: f32,
}

pub struct Party {
    /// Her place, and the direction in which everybody looks.
    mid: V3,
    yaw: f32,
    dancers: Vec<Dancer>,
    hands: Vec<Hand>,
    /// Steps so far, and seconds since the last one.
    count: usize,
    rest: f32,
    /// Swings from side to side with the steps: -1..1.
    swing: f32,
}

const WEDGE: [(f32, f32); 11] = [(-1.4, 0.9), (1.4, 0.9), (-2.8, 1.2), (2.8, 1.2), (0.0, 2.5), (-4.2, 1.6), (4.2, 1.6), (-5.7, 1.9), (5.7, 1.9), (-2.1, 2.9), (2.1, 2.9)];
/// Place of the big one, if there is one.
const GIANT: (f32, f32) = (2.3, 2.9);
const HUES: [Ink; 4] = [shine(255, 96, 170), shine(96, 232, 240), shine(255, 190, 90), shine(170, 120, 255)];
const STAGE: [Take; 7] = [
    take(PI - 0.12, 4.3, 0.60, 1.40).lens(1.1).moves(0.05, 0.02, 0.0),
    take(PI + 0.10, 5.6, 2.3, 1.20).lens(1.1).moves(0.05, 0.0, 0.12),
    take(PI - 0.26, 3.1, 1.30, 1.28).lens(1.1).moves(0.08, 0.0, 0.0),
    take(PI + 0.06, 5.8, 3.0, 1.15).lens(1.1).moves(0.04, 0.0, 0.25),
    take(PI * 0.62, 4.6, 0.85, 1.35).moves(0.08, 0.0, 0.0),
    // From behind them one sees the lights of the audience.
    take(0.20, 6.6, 2.7, 1.30).moves(0.05, 0.0, 0.0),
    take(-0.34, 4.4, 1.0, 1.50).moves(0.06, 0.03, 0.0),
];

impl Party {
    /// `giant`: somebody big takes the place in the middle of the last row.
    pub fn new(w: &mut World, mid: V3, yaw: f32, giant: bool) -> Self {
        w.make_room(mid, 7.8);
        let mut dancers = Vec::new();
        for (i, place) in WEDGE.into_iter().enumerate() {
            if giant && place.1 > 2.0 && place.0 >= 0.0 {
                continue;
            }
            let who = if i % 3 == 2 { Who::Lady } else { Who::Gent };
            let mut body = Body::new(who, mid, yaw);
            if who == Who::Gent {
                match w.rng.below(5) {
                    0 | 1 => body.worn.push(Extra::Hat),
                    2 => body.worn.push(Extra::Horns),
                    3 => body.worn.push(Extra::Rose),
                    _ => {}
                }
            }
            dancers.push(Dancer { body, place, wait: 0.10 * i as f32, up: 0.0 });
        }
        let mut me = Self { mid, yaw, dancers, hands: Vec::new(), count: 0, rest: 0.0, swing: 0.0 };
        for i in 0..30 {
            // Rows of an audience, never quite straight.
            let (row, col) = ((i / 6) as f32, (i % 6) as f32 - 2.5);
            let x = col * 1.9 + 0.95 * (row % 2.0) + 0.7 * w.rng.signed();
            let at = me.spot(x, -(3.4 + 1.25 * row + 0.5 * w.rng.signed()));
            me.hands.push(Hand { at, wait: w.rng.range(0.2, 2.2), up: 0.0, look: w.rng.unit() });
        }
        for d in &mut me.dancers {
            let at = {
                let (x, back) = d.place;
                let turn = Turn::yaw(yaw);
                mid + turn.of(v3(x, 0.0, -back))
            };
            d.body.place(at - V3::UP * 1.9, yaw);
            d.body.floor = -1.9;
        }
        w.flock = Flock::Ring(mid + V3::UP * 3.6, 4.6);
        w.white = w.white.max(0.3);
        w.cam.shake = 0.8;
        w.shoot(&STAGE[..2], mid, yaw);
        me
    }

    fn spot(&self, x: f32, back: f32) -> V3 {
        self.mid + Turn::yaw(self.yaw).of(v3(x, 0.0, -back))
    }

    /// What everybody does right now, a little later further back.
    pub fn pose(&self, late: f32, bow: f32) -> Pose {
        if bow > 0.01 {
            return Pose::Bow(bow);
        }
        Pose::Dance(if self.rest < late { self.count.max(1) - 1 } else { self.count })
    }

    /// One step to the side and back; and once in a while everybody turns around.
    fn go(&self, late: f32) -> (f32, f32) {
        let side = [-0.24, 0.24, -0.24, 0.0, -0.30, 0.30, 0.0, 0.0, 0.16, -0.16, 0.16, -0.16, 0.0, 0.0, 0.0, 0.0][self.count % 16];
        let spin = if self.count % 16 == 7 { TAU * smoothstep(0.0, 0.42, self.rest - late) } else { 0.0 };
        (side, spin)
    }

    pub fn step(&mut self, w: &mut World, t: &Tick, giant: Option<&mut Body>) {
        let (dt, a) = (t.dt, t.audio);
        self.rest += dt;
        if (a.beat || a.kick) && self.rest > 0.27 || self.rest > 0.78 {
            self.count += 1;
            self.rest = 0.0;
        }
        let to = if self.count.is_multiple_of(2) { 1.0 } else { -1.0 };
        self.swing += (to - self.swing) * (1.0 - (-dt / 0.16).exp());
        let bow = smoothstep(2.3, 1.5, t.left());
        let turn = Turn::yaw(self.yaw);

        // She leads them.
        let (side, spin) = self.go(0.0);
        w.girl.glide(self.mid + turn.of(v3(side, 0.0, 0.0)), dt);
        w.girl.goal_yaw = self.yaw;
        if spin > 0.0 {
            w.girl.yaw = self.yaw + spin;
        }
        w.girl.pose = self.pose(0.0, bow);
        w.girl.hold = [None; 2];
        w.girl.gaze = Some(self.spot(0.6 * self.swing, -6.0) + V3::UP * 1.5);
        w.girl.smile = 1.0;
        w.girl.sings = true;

        for d in &mut self.dancers {
            d.wait -= dt;
            if d.wait > 0.0 {
                continue;
            }
            let (x, back) = d.place;
            if d.up == 0.0 {
                let at = self.mid + turn.of(v3(x, 0.05, -back));
                w.bits.burst(&mut w.rng, Bit::Splinter, at, 2.6, 18, 1.5, |_| ink(88, 72, 66));
            }
            d.up = (d.up + dt / 0.75).min(1.0);
            let sink = -1.9 * (1.0 - smoothstep(0.0, 1.0, d.up));
            d.body.floor = sink;
            d.body.glide(self.mid + turn.of(v3(x + side, sink, -back)), dt);
            d.body.goal_yaw = self.yaw;
            if spin > 0.0 {
                d.body.yaw = self.yaw + spin;
            }
            let late = 0.028 * back;
            d.body.pose = if bow > 0.01 {
                Pose::Bow(bow)
            } else if d.up < 1.0 {
                Pose::Cheer
            } else {
                Pose::Dance(if self.rest < late { self.count.max(1) - 1 } else { self.count })
            };
            d.body.step(dt, a, V3::ZERO);
        }
        // Nobody sees past the big one from behind.
        let shots = if giant.is_some() { &STAGE[..5] } else { &STAGE[..] };
        if let Some(b) = giant {
            let sway = 0.5 * side;
            b.glide(self.spot(GIANT.0 + sway, GIANT.1), dt);
            b.goal_yaw = self.yaw;
            b.pose = self.pose(0.06, bow);
            b.hold = [None; 2];
            b.gaze = Some(self.spot(0.0, -6.0));
        }
        for h in &mut self.hands {
            h.wait -= dt;
            if h.wait < 0.0 {
                if h.up == 0.0 {
                    let at = h.at;
                    w.bits.burst(&mut w.rng, Bit::Splinter, at, 1.4, 5, 1.1, |_| ink(88, 72, 66));
                }
                h.up = (h.up + dt / 0.6).min(1.0);
            }
        }
        // Sparks from the stage on every drop.
        if a.drop > 0.0 {
            w.flare = w.flare.max(0.5);
            for i in 0..4 {
                let at = self.spot(-4.5 + 3.0 * i as f32, 4.6);
                let hue = HUES[i % 4];
                w.bits.burst(&mut w.rng, Bit::Spark, at, 6.0, 26, 1.4, |_| hue);
            }
        }
        w.cat.gaze = None;
        if w.cat.at.y < 0.2 && !w.cat.leaps() {
            let to = self.spot(-0.75, -0.55);
            if (to - w.cat.at).flat().len() > 0.4 {
                w.cat.mood = Purr::Walk;
                w.cat.walk_to(to, 1.6, dt);
            } else {
                w.cat.mood = Purr::Dance;
                w.cat.yaw = self.yaw;
            }
        }
        w.film_at(t, self.mid, self.yaw, shots, 2.3);
    }

    pub fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        for (i, x) in [-4.0f32, 4.0].into_iter().enumerate() {
            let hue = HUES[(self.count / 2 + i * 2) % 4];
            let k = (0.75 + 0.85 * (-self.rest / 0.22).exp()) * (0.6 + 0.4 * w.loud) / 255.0;
            out.push(Lamp { at: self.spot(x, -1.2) + V3::UP * 2.0, reach: 8.5, color: std::array::from_fn(|j| (60.0 + 0.8 * f32::from(hue[j])) * k) });
        }
        // From below onto whoever stands in the last row.
        let k = 0.75 + 0.6 * w.pulse;
        out.push(Lamp { at: self.spot(0.0, 2.6) + V3::UP * 1.9, reach: 7.0, color: [0.95 * k, 0.62 * k, 1.05 * k] });
    }

    pub fn draw(&self, p: &mut Painter, w: &World) {
        for d in &self.dancers {
            if d.up > 0.0 {
                p.solid = smoothstep(1.0, 2.1, p.view(d.body.bones.chest.at).z).max(0.10);
                d.body.draw(p, &w.kit.skins);
                p.solid = 1.0;
            }
        }
        let face = Turn::yaw(self.yaw + PI);
        for h in &self.hands {
            if h.up > 0.0 && p.view(h.at).z > 0.9 {
                // They all sway to the same side.
                let roll = self.swing * 0.34 + 0.12 * noise1(w.time * 0.9 + h.look * 80.0);
                let turn = face.then(&Turn::yaw(1.2 * (h.look - 0.5))).then(&Turn::roll(roll));
                let at = h.at + V3::UP * (0.75 * smoothstep(0.0, 1.0, h.up) - 0.62 + 0.10 * w.pulse);
                p.mesh(&w.kit.arm, &Place::sized(at, turn, 1.45 + 0.35 * h.look), &w.kit.skins);
                if h.up > 0.8 {
                    let f = ((w.time * 9.0 + h.look * 30.0) as usize) % w.kit.flames.len();
                    p.card(&w.kit.flames[f], self.light_of(h, w), 0.15 + 0.10 * w.level((h.look * 31.0) as usize), h.look > 0.5, false);
                }
            }
        }
    }

    fn light_of(&self, h: &Hand, w: &World) -> V3 {
        let roll = self.swing * 0.34 + 0.12 * noise1(w.time * 0.9 + h.look * 80.0);
        let turn = Turn::yaw(self.yaw + PI).then(&Turn::yaw(1.2 * (h.look - 0.5))).then(&Turn::roll(roll));
        let size = 1.45 + 0.35 * h.look;
        h.at + V3::UP * (0.13 + 0.10 * w.pulse) + turn.of(v3(0.0, 0.52, 0.02)) * size
    }

    pub fn shadows(&self, p: &mut Painter, w: &World) {
        for d in &self.dancers {
            if d.up > 0.8 {
                w.shadow(p, v3(d.body.at.x, 0.0, d.body.at.z), 0.34);
            }
        }
    }

    pub fn shine(&self, p: &mut Painter, w: &World) {
        for h in &self.hands {
            if h.up > 0.8 {
                let l = w.level((h.look * 31.0) as usize);
                p.halo(self.light_of(h, w) + V3::UP * 0.08, 0.30 + 0.25 * l, shine(255, 170, 90), 0.30 + 0.30 * l);
            }
        }
        // Beams of light that swing over the stage.
        for i in 0..6 {
            let k = i as f32;
            let from = self.spot((k - 2.5) * 2.5, 5.6);
            let lean = 0.45 * self.swing * if i % 2 == 0 { 1.0 } else { -1.0 } + 0.25 * noise1(w.time * 0.5 + k * 9.0);
            let dir = Turn::yaw(self.yaw).of(v3(lean, 1.0, 0.22 * noise1(w.time * 0.4 + 50.0 + k * 7.0)).unit());
            let l = w.level(i * 5 + 2);
            let hue = HUES[(i + self.count / 4) % 4];
            p.shaft(from + dir * 0.3, 0.10, from + dir * 15.0, 1.5, hue, 0.16 + 0.46 * l);
            p.halo(from + V3::UP * 0.25, 0.7 + 0.5 * l, hue, 0.35 + 0.4 * l * hash(i as i32 + 3));
        }
    }
}
