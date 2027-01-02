//! The imp: a dragon that came out of its egg yesterday. It is cut from the same patterns as a large one and
//! tries everything a large one does, but its head is too heavy, its wings are too small, and instead of
//! fire there is a sneeze.

use std::f32::consts::PI;

use egui::{Vec2, vec2};

use super::dragon::{Breed, HALF, Look, OPEN, STAND, Shape, aim, kit};
use super::wings::*;
use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rng, lerp, noise1, smoothstep};
use crate::tale::saga::air::Hues;
use crate::tale::saga::film::{Film, Tone};
use crate::tale::saga::puppet::{Cut, Scene};

/// Its measures are those of a dragon, so the whole thing has to shrink to be 0.8 m high.
const SMALL: f32 = 0.26;

const BUILD: Build = Build {
    high: 1.32,
    neck: (vec2(0.60, 0.20), 1.30, 6),
    tail: (vec2(-1.02, 0.14), 2.7, 9),
    head: 1.15,
    hinge: vec2(0.10, -0.10),
    eye: vec2(0.66, 0.20),
    mouth: 1.22,
    wing: vec2(0.34, 0.42),
    flank: vec2(-0.62, 0.05),
    wing_bones: [0.70, 0.95],
    fingers: [1.35, 1.60, 1.65, 1.45, 1.20],
    front: Some(vec2(0.60, -0.24)),
    hind: vec2(-0.76, -0.06),
    arm: [0.62, 0.62],
    leg: [0.72, 0.64, 0.42],
    foot: 0.22,
    feet: [0.70, -0.66, 0.96, -0.40],
    step: [0.46, 0.34],
    hang: [vec2(0.72, -0.95), vec2(-0.86, -0.92)],
    raised: [vec2(1.20, -0.22), vec2(1.34, 0.06)],
    how: Manner { quick: 2.0, turns: 2.6, start: 0.18, crouch: 0.30, jump: 3.0, agile: 14.0, beats: 1.30, hit: 0.10, long: [0.7, 0.8, 2.4] },
};

const SHAPE: Shape = Shape { trunk: vec2(0.60, 0.88), thick: 0.95, paw: 0.92, fine: 0.55, edge: 2.4, eye: 1.45, crest: 0.85 };

pub struct Imp {
    w: Winged,
    /// Seconds since it fell on its nose, and the metres it will go until it does so again.
    nose: Option<f32>,
    left: f32,
    /// How long it has been tickled, when it will sneeze, and how much of the sneeze is left.
    tickle: f32,
    due: f32,
    sneeze: f32,
}

impl Imp {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        let kit = kit(&Look::new(Breed::any(rng), hues, BUILD, SHAPE), hues, rng);
        Self { w: Winged::new(BUILD, kit, STAND, HALF, size * SMALL, rng), nose: None, left: rng.range(1.0, 2.5), tickle: 0.0, due: 0.9, sneeze: 0.0 }
    }

    /// What it does like a large one, and what goes wrong with it.
    fn aim(&self, s: &Scene<'_>) -> Aim {
        let w = &self.w;
        let (t, time) = (w.since, s.time + w.seed);
        let mut a = aim(w, false, s);
        let p = &mut a.p;
        // It cannot get lower than its belly.
        p[LIFT] = p[LIFT].max(-0.56);
        match w.deed {
            Deed::Stand if !w.aloft => {
                // The head is so heavy that it sinks, until it notices.
                let nap = noise1(time * 0.55).max(0.0) * 1.4;
                p[HIGH] -= 0.75 * nap;
                p[NOD] -= 0.45 * nap;
                p[LID] = 1.0 - 0.8 * nap.min(1.0);
                // And it tries its wings.
                if noise1(time * 0.8 + 70.0) > 0.30 {
                    a.wing = HALF.mix(OPEN, 0.55 + 0.45 * (time * 24.0).sin());
                    a.pull = 5.0;
                    p[LIFT] += 0.06;
                }
            }
            Deed::Fly { .. } | Deed::Stand => {
                p[PITCH] += 0.20 * noise1(time * 1.6);
                p[TAIL] += 0.35 * noise1(time * 1.9 + 9.0);
                p[LEAN] += 0.16 * noise1(time * 1.3 + 30.0);
            }
            Deed::WindUp => {
                // As large as it can be, and that is hard on two legs.
                let sway = 0.13 * noise1(time * 2.6);
                (p[LIFT], p[PITCH], p[LEAN]) = (0.10, 0.72 + sway, -0.10 + 0.6 * sway);
                (p[NECK], p[LOW], p[HIGH], p[NOD]) = (0.52, 0.45, -1.55 - sway, -0.30);
                (p[REAR], p[HEAT]) = (1.0, 0.4);
                a.wing = OPEN;
                a.apart = 0.55;
            }
            Deed::Roar if t > 1.05 => {
                // Too much of it: it sits down.
                let k = smoothstep(1.05, 1.30, t) * (1.0 - smoothstep(1.95, 2.25, t));
                let stars = (1.0 - smoothstep(1.3, 2.2, t)) * (time * 21.0).sin();
                p[PITCH] = lerp(p[PITCH], 1.05, k);
                p[LIFT] = lerp(p[LIFT], -0.40, k);
                p[LEAN] = lerp(p[LEAN], -0.45, k);
                p[NOD] = lerp(p[NOD], 0.10 + 0.22 * stars, k);
                p[GAPE] = lerp(p[GAPE], 0.10, k);
                p[REAR] = k;
                a.wing = a.wing.mix(HALF.mix(OPEN, 0.5 + 0.4 * stars), k);
            }
            Deed::Hurt => p[PITCH] += 0.45 * (1.0 - smoothstep(0.1, 0.6, t)),
            Deed::Breathe { .. } => {
                let k = (self.tickle / self.due).clamp(0.0, 1.0);
                if self.sneeze > 0.0 || self.tickle < 0.18 && t > 0.3 {
                    (p[NECK], p[LOW], p[HIGH]) = (0.45, -0.20, -1.05);
                    (p[NOD], p[GAPE], p[LID]) = (-0.80, 0.85, 0.05);
                    p[HEAT] = 1.0;
                    (a.quick, a.tense) = (2.6, 1.9);
                } else {
                    // Higher and higher, in little jerks.
                    let jerk = 0.10 * (k * PI * 7.0).sin();
                    (p[NECK], p[LOW], p[HIGH]) = (0.95 + 0.20 * k, 0.55, -1.75 + 0.95 * k);
                    (p[NOD], p[GAPE]) = (-0.10 + 0.70 * k + jerk, 0.10 + 0.35 * k + jerk.abs());
                    p[LID] = 1.0 - 0.85 * k;
                    p[HEAT] = 0.15 + 0.35 * k;
                    a.quick = 1.6;
                }
                p[LEAN] = 0.0;
            }
            _ => {}
        }
        if let Some(t) = self.nose {
            self.stumble(&mut a, t, time);
        }
        a
    }

    /// Down on the nose, behind in the air; then it shakes its head and gets up.
    fn stumble(&self, a: &mut Aim, t: f32, time: f32) {
        let k = smoothstep(0.0, 0.10, t) * (1.0 - smoothstep(0.62, 0.95, t));
        let p = &mut a.p;
        let shake = smoothstep(0.55, 0.65, t) * (1.0 - smoothstep(0.9, 1.25, t)) * (time * 34.0).sin();
        let mut to = |i: usize, goal: f32| p[i] = lerp(p[i], goal, k);
        to(LIFT, -0.30);
        to(PITCH, -0.62);
        to(LEAN, 0.30);
        to(NECK, 0.10);
        to(LOW, -0.10);
        to(HIGH, -0.05);
        to(NOD, -0.42);
        to(GAPE, 0.22);
        to(LID, 0.1);
        to(TAIL, -0.95);
        to(COIL, -0.9);
        p[NOD] += 0.35 * shake;
        p[HIGH] += 0.20 * shake;
        a.wing = a.wing.mix(Spread { arm: 1.60, fore: 0.60, hand: 1.30, fan: 1.90 }, k);
        (a.quick, a.pull) = (lerp(a.quick, 2.6, k), lerp(a.pull, 3.0, k));
    }
}

impl Beast for Imp {
    winged!();

    fn size(&self) -> [f32; 2] {
        [0.75 * self.w.size / SMALL, 0.85 * self.w.size / SMALL]
    }

    fn breath(&self) -> f32 {
        self.w.flame
    }

    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        self.w.begin(s, rng);
        let (dt, w) = (s.dt, &mut self.w);
        // No landing without a fall, and no long way either.
        let goes = matches!(w.deed, Deed::Go { .. }) && !w.aloft;
        if goes {
            self.left -= w.vel.x.abs() * dt;
        }
        if self.nose.is_none() && (goes && self.left < 0.0 || w.touched && !matches!(w.deed, Deed::Fall | Deed::Rest)) {
            (self.nose, self.left) = (Some(0.0), rng.range(1.6, 5.0));
            w.neck.kick(vec2(3.0, -4.0));
        }
        self.nose = self.nose.map(|t| t + dt).filter(|t| *t < 1.25);
        w.free = if self.nose.is_some_and(|t| t < 0.85) { 0.0 } else { 1.0 };

        self.sneeze = (self.sneeze - dt).max(0.0);
        if matches!(w.deed, Deed::Breathe { .. }) {
            self.tickle += dt;
            if self.tickle > self.due {
                (self.tickle, self.due, self.sneeze) = (0.0, rng.range(0.7, 1.7), rng.range(0.10, 0.18));
                // It throws it back.
                w.vel.x -= 1.3 * w.goal;
                w.pose[LEAN].v -= 1.6;
                w.bob.v += 2.0;
            }
        } else {
            self.tickle = 0.0;
        }
        w.flame = if self.sneeze > 0.0 { 1.0 } else { w.flame * (-dt / 0.06).exp() };
        let a = self.aim(s);
        self.w.follow(&a, s, rng);
    }
}

#[cfg(test)]
mod tests {
    use super::super::wings::trial::{self, Stage};
    use super::*;

    fn one(hues: &Hues, rng: &mut Rng) -> Imp {
        Imp::new(hues, rng, 1.0)
    }

    #[test]
    fn imps_can_be_cut_in_every_scheme() {
        trial::paper("imp", one);
    }

    #[test]
    fn an_imp_can_do_everything_on_a_steep_road() {
        trial::everything("imp", one);
    }

    #[test]
    fn small_paws_stand_still_while_they_carry() {
        trial::steps("imp", [0.8, 1.6, 3.0], one, |i| &i.w);
    }

    #[test]
    fn its_little_jaws_are_there_when_the_blow_lands() {
        trial::blows("imp", one, |i| i.mouth());
    }

    #[test]
    fn an_imp_comes_down_where_it_shall_and_stays_there() {
        trial::flights("imp", one);
    }

    #[test]
    fn an_imp_falls_on_its_nose_and_gets_there_all_the_same() {
        let mut s = Stage::new(0.0, one);
        let (mut falls, mut lies) = (0, false);
        s.does(Deed::Go { to: 9.0, pace: 2.0 }, 14.0, |i, _| {
            falls += usize::from(i.nose.is_some() && !lies);
            lies = i.nose.is_some();
        });
        assert!((1..9).contains(&falls), "it fell {falls} times");
        assert!((s.b.at().x - 9.0).abs() < 0.5, "it is at {}", s.b.at().x);
    }

    #[test]
    fn all_the_fire_of_an_imp_is_a_sneeze() {
        let mut s = Stage::new(0.0, one);
        let (mut hot, mut sneezes, mut was) = (0, 0, false);
        s.does(Deed::Breathe { at: vec2(3.0, 0.5) }, 10.0, |i, _| {
            let is = i.breath() > 0.5;
            hot += usize::from(is);
            sneezes += usize::from(is && !was);
            was = is;
        });
        assert!((5..15).contains(&sneezes) && hot < 200, "{sneezes} sneezes in {hot} of 600 moments");
    }
}
