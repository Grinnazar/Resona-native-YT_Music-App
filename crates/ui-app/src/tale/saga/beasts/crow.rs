//! A crow cut from black paper: it hops, takes off when somebody comes, and glides in circles.

use std::sync::Arc;

use egui::{Vec2, vec2};

use super::{Beast, Deed};
use crate::progress_bar::scene::rng::{Rng, Spring, noise1};
use crate::tale::saga::air::{Hue, Hues};
use crate::tale::saga::film::{Film, Tone, v3};
use crate::tale::saga::paper::{Desk, Paint, Stuff, poly};
use crate::tale::saga::props::ink;
use crate::tale::saga::puppet::{Body, Cut, Scene, stand};

const TRUNK: usize = 0;
const HEAD: usize = 1;
const WING: usize = 2;
const TIP: usize = 3;
const FAR_WING: usize = 4;
const FAR_TIP: usize = 5;
const TAIL: usize = 6;
const LEGS: usize = 7;

pub struct Crow {
    body: Body,
    at: Vec2,
    goal: f32,
    side: Spring,
    size: f32,
    z: f32,
    deed: Deed,
    since: f32,
    beat: f32,
    speed: Vec2,
    seed: f32,
    landed: bool,
}

impl Crow {
    pub fn new(hues: &Hues, rng: &mut Rng, size: f32) -> Self {
        let black = ink(hues, Hue::Front).shade(0.06).of(Stuff::Card);
        let mut b = Body::default();
        // Every part hangs from one that was made before it.
        b.joint(None, 0.0, 0.16);
        b.joint(Some(TRUNK), 0.15, 0.09);
        b.joint(Some(TRUNK), 0.04, 0.06);
        b.joint(Some(WING), -0.02, 0.26);
        b.joint(Some(TRUNK), 0.06, 0.06);
        b.joint(Some(FAR_WING), -0.02, 0.26);
        b.joint(Some(TRUNK), -0.16, 0.0);
        b.joint(Some(TRUNK), 0.0, -0.06);
        let mut d = Desk::new(0.006);
        d.lay(&poly(&[(-0.20, 0.00), (-0.06, -0.08), (0.10, -0.06), (0.19, 0.04), (0.17, 0.12), (0.06, 0.12), (-0.10, 0.07)]), 0.0, black);
        b.sheet(TRUNK, 0.0, d);
        let mut d = Desk::new(0.006);
        d.lay(&poly(&[(-0.05, -0.05), (0.05, -0.04), (0.08, 0.0), (0.21, -0.02), (0.09, 0.045), (0.03, 0.08), (-0.05, 0.05)]), 0.0, black);
        d.lay(&poly(&[(0.03, 0.022), (0.05, 0.018), (0.045, 0.038)]), 0.01, Paint::new([0.9, 0.2, 0.1]).glow(0.5));
        b.sheet(HEAD, 0.01, d);
        let wing = |low: bool, black: Paint| {
            let mut d = Desk::new(0.006);
            let l = if low { poly(&[(0.05, 0.0), (0.03, 0.27), (-0.07, 0.26), (-0.12, 0.17), (-0.09, 0.15), (-0.14, 0.08), (-0.08, 0.07), (-0.12, 0.0)]) } else { poly(&[(0.05, 0.0), (0.05, 0.16), (0.0, 0.36), (-0.03, 0.20), (-0.07, 0.31), (-0.08, 0.16), (-0.13, 0.23), (-0.12, 0.09), (-0.16, 0.10), (-0.12, 0.0)]) };
            d.lay(&l, 0.0, black);
            d.done()
        };
        let (low, tip) = (wing(true, black.shade(0.10)), wing(false, black.shade(0.05)));
        b.far(FAR_WING, -0.03, Arc::clone(&low));
        b.far(FAR_TIP, -0.035, Arc::clone(&tip));
        b.add(WING, 0.03, low);
        b.add(TIP, 0.035, tip);
        let mut d = Desk::new(0.006);
        d.lay(&poly(&[(0.03, 0.03), (-0.12, 0.05), (-0.24, 0.04), (-0.19, 0.0), (-0.23, -0.05), (-0.11, -0.03), (0.03, -0.03)]), 0.0, black);
        b.sheet(TAIL, -0.01, d);
        let mut d = Desk::new(0.004);
        for x in [0.0, 0.05] {
            d.lay(&poly(&[(x - 0.008, 0.02), (x + 0.008, 0.02), (x + 0.008, -0.09), (x + 0.04, -0.10), (x - 0.02, -0.10)]), 0.0, black.shade(0.2));
        }
        b.sheet(LEGS, -0.01, d);
        Self { body: b, at: Vec2::ZERO, goal: 1.0, side: Spring { x: 1.0, v: 0.0 }, size, z: 0.0, deed: Deed::Stand, since: 0.0, beat: rng.unit() * 6.0, speed: Vec2::ZERO, seed: rng.range(0.0, 99.0), landed: false }
    }

    fn flies(&self) -> bool {
        matches!(self.deed, Deed::Fly { .. })
    }
}

impl Beast for Crow {
    fn at(&self) -> Vec2 {
        self.at
    }

    fn put(&mut self, at: Vec2) {
        self.at = at;
    }

    fn face(&mut self, side: f32) {
        self.goal = side.signum();
    }

    fn depth(&mut self, z: f32) {
        self.z = z;
    }

    fn size(&self) -> [f32; 2] {
        [0.2 * self.size, 0.35 * self.size]
    }

    fn tell(&mut self, deed: Deed) {
        self.deed = deed;
        self.since = 0.0;
    }

    fn deed(&self) -> Deed {
        self.deed
    }

    fn landed(&self) -> bool {
        self.landed
    }

    fn step(&mut self, s: &Scene<'_>, _rng: &mut Rng) {
        self.landed = self.deed == Deed::Blow && self.since < 0.1 && self.since + s.dt >= 0.1;
        self.since += s.dt;
        if matches!(self.deed, Deed::Blow | Deed::Hurt | Deed::Roar) && self.since > 0.6 {
            self.tell(Deed::Stand);
        }
        self.side.step(self.goal, 3.0, 0.8, s.dt);
        let want = match self.deed {
            Deed::Fly { to, pace } => (to - self.at).normalized() * pace,
            Deed::Go { to, pace } => vec2((to - self.at.x).clamp(-1.0, 1.0) * pace, 0.0),
            _ => Vec2::ZERO,
        };
        self.speed += (want - self.speed) * (1.0 - (-s.dt * 3.0).exp());
        self.at += self.speed * s.dt;
        self.beat += s.dt * (9.0 + 5.0 * self.speed.y.max(0.0) + 4.0 * s.audio.loud);
        if !self.flies() {
            self.at.y += (s.land.y(self.at.x) - self.at.y) * (1.0 - (-s.dt * 6.0).exp());
        }
    }

    fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>) {
        let up = f32::from(u8::from(self.flies()));
        let flap = self.beat.sin();
        let look = 0.25 * noise1(self.since * 1.3 + self.seed);
        let turns = [
            up * (0.15 + 0.03 * self.speed.y),
            look - 0.2 * up,
            if self.flies() { 0.3 + flap * 0.95 } else { 1.95 },
            if self.flies() { 0.25 + (self.beat - 0.9).sin() * 0.7 } else { -0.35 },
            if self.flies() { 0.15 + flap * 0.9 } else { 1.95 },
            if self.flies() { 0.25 + (self.beat - 0.9).sin() * 0.7 } else { -0.35 },
            0.1 * flap * up,
            -1.2 * up,
        ];
        let root = stand(v3(self.at.x, self.at.y + 0.03 * flap * up, self.z), self.side.x, self.size, 0.0);
        let places = self.body.places(&root, &turns);
        self.body.draw(film, &places, tone, cut);
    }
}
