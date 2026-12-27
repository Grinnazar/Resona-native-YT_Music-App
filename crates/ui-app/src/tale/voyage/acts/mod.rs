//! The adventures. Each one is a small play: it sets the weather, brings its own actors, reacts to
//! the music and leaves something behind.

mod arrival;
mod bay;
mod departure;
mod dragon;
mod fishing;
mod ghost;
mod giant;
mod ice;
mod jellies;
mod kraken;
mod mermaids;
mod pirates;
mod storm;
mod wave;
mod whale;

use egui::Vec2;

use super::{Flight, World};
use crate::tale::canvas::{shine, Canvas, Ink};
use crate::tale::script::{Chapter, Mood, Part};
use crate::tale::Tick;

const GOLD: Ink = shine(255, 214, 96);
const BLUE: Ink = shine(150, 210, 255);
const RED: Ink = shine(255, 104, 84);
const VIOLET: Ink = shine(214, 130, 255);
const WHITE: Ink = shine(236, 244, 255);
const CYAN: Ink = shine(96, 244, 236);
const GREEN: Ink = shine(130, 255, 150);
const ORANGE: Ink = shine(255, 160, 72);
const ICY: Ink = shine(150, 140, 255);
const PINK: Ink = shine(255, 140, 200);
const FOAM: Ink = shine(120, 232, 200);

/// The light an adventure gives: it flies into the rigging once, and hangs there in any case when
/// the adventure is over.
#[derive(Default)]
pub struct Prize {
    flight: Option<Flight>,
    sent: bool,
    given: bool,
}

impl Prize {
    pub fn sent(&self) -> bool {
        self.sent
    }

    pub fn send(&mut self, color: Ink, from: Vec2, secs: f32, high: f32) {
        if !self.sent {
            self.sent = true;
            self.flight = Some(Flight { from, to: from, k: 0.0, secs, color, high });
        }
    }

    /// True in the moment it arrives.
    pub fn step(&mut self, w: &mut World, dt: f32) -> bool {
        let Some(f) = &mut self.flight else { return false };
        f.to = w.ship.light_spot(w.ship.lights.len()).0;
        if !f.step(dt, w) {
            return false;
        }
        w.add_light(f.color);
        self.flight = None;
        self.given = true;
        true
    }

    /// The adventure is over: gives the light now if that has not happened yet.
    pub fn settle(&mut self, w: &mut World, color: Ink) -> bool {
        if self.given {
            return false;
        }
        w.add_light(color);
        self.flight = None;
        self.sent = true;
        self.given = true;
        true
    }
}

/// Where in the picture something is drawn right now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Layer {
    /// In front of the clouds, behind the sea.
    Sky,
    /// On the sea between two distances (1 = the ship).
    Far(f32, f32),
    /// Below the surface.
    Under,
    /// At the ship's distance: behind it, in front of it.
    Back,
    Front,
    /// Before everything.
    Over,
}

pub trait Act: Send {
    fn begin(&mut self, w: &mut World, t: &Tick);
    fn step(&mut self, w: &mut World, t: &Tick);
    /// The next chapter has begun: everything moves out of the picture. True when nothing is left.
    fn leave(&mut self, _w: &mut World, _t: &Tick) -> bool {
        true
    }
    fn draw(&self, _c: &mut Canvas, _scrap: &mut Canvas, _w: &World, _at: Layer) {}
    /// People and things on our ship; `at` finds places on it.
    fn aboard(&self, _c: &mut Canvas, _at: &dyn Fn(f32, f32) -> Vec2, _up: Vec2) {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Departure,
    Arrival,
    Fishing,
    Jellies,
    Ghost,
    Bay,
    Ice,
    Mermaids,
    Storm,
    Pirates,
    Kraken,
    Whale,
    Wave,
}

impl Kind {
    /// What may happen in this chapter.
    pub fn pool(ch: &Chapter) -> &'static [Kind] {
        match (ch.part, ch.mood) {
            (Part::Departure, _) => &[Kind::Departure],
            (Part::Arrival, _) => &[Kind::Arrival],
            (Part::Climax, _) => &[Kind::Kraken, Kind::Whale, Kind::Wave, Kind::Pirates, Kind::Storm],
            (_, Mood::Calm) => &[Kind::Fishing, Kind::Jellies, Kind::Ghost, Kind::Mermaids],
            (_, Mood::Flow) => &[Kind::Bay, Kind::Ice, Kind::Mermaids, Kind::Ghost, Kind::Fishing],
            (_, Mood::Wild) => &[Kind::Pirates, Kind::Storm, Kind::Ice, Kind::Bay],
        }
    }

    pub fn make(self) -> Box<dyn Act> {
        match self {
            Kind::Departure => Box::<departure::Departure>::default(),
            Kind::Arrival => Box::<arrival::Arrival>::default(),
            Kind::Fishing => Box::<fishing::Fishing>::default(),
            Kind::Jellies => Box::<jellies::Jellies>::default(),
            Kind::Ghost => Box::<ghost::GhostShip>::default(),
            Kind::Bay => Box::<bay::Bay>::default(),
            Kind::Ice => Box::<ice::Ice>::default(),
            Kind::Mermaids => Box::<mermaids::Mermaids>::default(),
            Kind::Storm => Box::<storm::Storm>::default(),
            Kind::Pirates => Box::<pirates::Pirates>::default(),
            Kind::Kraken => Box::<kraken::Kraken>::default(),
            Kind::Whale => Box::<whale::Leviathan>::default(),
            Kind::Wave => Box::<wave::GreatWave>::default(),
        }
    }

    /// What this adventure leaves behind when it was over before anyone looked.
    pub fn keepsake(self, w: &mut World) {
        let light = match self {
            Kind::Departure | Kind::Arrival => return,
            Kind::Fishing => {
                w.ship.big_fish = true;
                GOLD
            }
            Kind::Jellies => CYAN,
            Kind::Ghost => GREEN,
            Kind::Bay => ORANGE,
            Kind::Ice => {
                w.ship.ice = 1.0;
                ICY
            }
            Kind::Mermaids => {
                w.ship.garland = 1.0;
                PINK
            }
            Kind::Storm => {
                w.ship.tears.push((2, 0.62, 0.40, 0.15));
                BLUE
            }
            Kind::Pirates => {
                w.ship.chest = 1.0;
                w.ship.captured_flag = true;
                w.ship.holes.extend([(-6.0, 5.0, true), (17.0, 7.0, true)]);
                RED
            }
            Kind::Kraken => VIOLET,
            Kind::Whale => {
                w.sky.whale = 1.0;
                WHITE
            }
            Kind::Wave => {
                w.ship.koi = true;
                FOAM
            }
        };
        w.add_light(light);
    }
}
