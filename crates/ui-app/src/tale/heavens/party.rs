//! The wanderer and the small star fox that came along. Both walk on whatever ground there is.

use egui::{vec2, Vec2};

use super::beasts::{self, Runner};
use super::pen::Pen;
use super::spirits::Spirit;
use super::walker::Walker;
use super::World;
use crate::progress_bar::scene::rng::{ease, smoothstep};

pub struct Party {
    pub who: Walker,
    pub fox: Runner,
    /// Is the fox there at all?
    pub along: bool,
    /// Where the fox wants to be, if not at the side of the wanderer.
    pub fetch: Option<f32>,
    still: f32,
}

impl Party {
    pub fn new(w: &World, at: Vec2, s: f32, face: f32) -> Self {
        let who = Walker::new(at, s, face, w.dress);
        let fox = Runner::new(beasts::FOX, beasts::ROSE, at - vec2(face * 105.0 * s, 0.0), s * 0.95, face);
        Self { who, fox, along: w.met.iter().any(|m| m.who == Spirit::Fox), fetch: None, still: 0.0 }
    }

    /// `ground` gives the place of the feet for a place aside; `speed` is how fast the wanderer goes
    /// (its sign is the direction), `flow` how fast the ground passes in the picture.
    pub fn step(&mut self, w: &World, dt: f32, speed: f32, flow: f32, ground: impl Fn(f32) -> Vec2) {
        let slope = |x: f32, face: f32| -(ground(x + 14.0 * face).y - ground(x - 14.0 * face).y) / 28.0;
        let who = &mut self.who;
        if speed.abs() > 1.0 {
            who.face = speed.signum();
        }
        who.speed = speed;
        who.at = ground(who.at.x + (speed - flow) * dt);
        who.slope = slope(who.at.x, who.face);
        who.step(w, dt);

        let fox = &mut self.fox;
        let goal = self.fetch.unwrap_or(who.at.x - who.face * 100.0 * who.s);
        let off = goal - fox.at.x;
        // It runs ahead a little, falls behind, and catches up.
        let want = speed + (off * 1.8).clamp(-520.0, 520.0) * smoothstep(4.0, 30.0, off.abs());
        ease(&mut fox.speed, want, 0.25, dt);
        if fox.speed.abs() < 9.0 {
            fox.speed = 0.0;
        }
        self.still = if fox.speed.abs() < 12.0 { self.still + dt } else { 0.0 };
        fox.sit = f32::from(u8::from(self.still > 1.1));
        fox.face = if fox.speed.abs() > 14.0 { fox.speed.signum() } else { (who.at.x - fox.at.x).signum() };
        let move_by = fox.speed;
        fox.at = ground(fox.at.x + (move_by - flow) * dt);
        fox.slope = slope(fox.at.x, fox.face);
        fox.gaze = who.gaze.or(Some(who.lamp()));
        fox.step(w, dt);
    }

    pub fn draw(&self, pen: &mut Pen, w: &World) {
        if self.along {
            self.fox.draw(pen, w);
        }
        self.who.draw(pen, w);
    }
}
