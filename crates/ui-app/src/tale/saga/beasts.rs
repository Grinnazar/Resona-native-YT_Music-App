//! Animals and monsters. [`Beast`] is what the story sees; every kind has its own file.

pub mod bat;
pub mod bear;
pub mod brute;
pub mod crow;
pub mod dragon;
pub mod gait;
pub mod golem;
pub mod griffin;
pub mod harpy;
pub mod horse;
pub mod imp;
pub mod spider;
pub mod troll;
pub mod wings;
pub mod wolf;
pub mod worm;
pub mod yeti;

use egui::Vec2;

use super::air::Hues;
use super::film::{Film, Tone};
use super::puppet::{Cut, Scene};
use crate::progress_bar::scene::rng::Rng;

/// What a beast can be told to do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Deed {
    /// Stands or hovers and breathes.
    Stand,
    /// To this place on the road, at this many metres per second.
    Go { to: f32, pace: f32 },
    /// Through the air.
    Fly { to: Vec2, pace: f32 },
    /// Gets ready to strike and stays like that, trembling, until it is told to [`Deed::Blow`].
    WindUp,
    /// Strikes: [`Beast::landed`] is true once, about a tenth of a second later.
    Blow,
    /// A hit: it flinches. This, [`Deed::Blow`] and [`Deed::Roar`] end by themselves, then it stands again.
    Hurt,
    Roar,
    /// Falls over and stays down.
    Fall,
    /// Sits, sleeps or cowers, whatever this kind does.
    Rest,
    /// Fire, ice or webs from the mouth to this point, for as long as nothing else is told. Those that
    /// have none take it as [`Deed::WindUp`].
    Breathe { at: Vec2 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Crow,
    Bat,
    Wolf,
    /// A wolf that belongs to somebody.
    Dog,
    Bear,
    Horse,
    Spider,
    /// Rocks that got up.
    Golem,
    Yeti,
    Troll,
    /// Half eagle, half lion: somebody can ride on it.
    Griffin,
    Harpy,
    /// Comes out of the earth, or out of lava or snow.
    Worm,
    Dragon,
    /// A dragon that came out of its egg yesterday.
    Imp,
}

#[cfg(feature = "workbench")]
pub const ALL: [Kind; 15] = [Kind::Crow, Kind::Bat, Kind::Wolf, Kind::Dog, Kind::Bear, Kind::Horse, Kind::Spider, Kind::Golem, Kind::Yeti, Kind::Troll, Kind::Griffin, Kind::Harpy, Kind::Worm, Kind::Dragon, Kind::Imp];

/// One beast on the stage. Its feet are at `at`; `side` is 1 when it looks to the right.
/// It turns around like a card, never in one step, and it goes from one pose to the next smoothly.
pub trait Beast {
    fn at(&self) -> Vec2;
    fn put(&mut self, at: Vec2);
    fn face(&mut self, side: f32);
    /// How far in front of the middle of the road it goes; negative is behind it. All its sheets stay within 0.35 m of that.
    fn depth(&mut self, z: f32);
    /// Half its width and its height.
    fn size(&self) -> [f32; 2];
    fn tell(&mut self, deed: Deed);
    fn deed(&self) -> Deed;
    fn step(&mut self, s: &Scene<'_>, rng: &mut Rng);
    /// True in the one step in which its blow reaches whoever stands in front of it.
    fn landed(&self) -> bool;
    /// Where its mouth is.
    fn mouth(&self) -> Vec2 {
        self.at() + egui::vec2(0.0, self.size()[1] * 0.8)
    }
    /// How strong its breath is right now, from 0 to 1.
    fn breath(&self) -> f32 {
        0.0
    }
    /// Where somebody can sit on it, and how far that place is tilted.
    fn saddle(&self) -> Option<(Vec2, f32)> {
        None
    }
    fn draw(&self, film: &mut Film, tone: &Tone, cut: Option<&Cut>);
}

pub fn beast(kind: Kind, hues: &Hues, rng: &mut Rng, size: f32) -> Box<dyn Beast + Send> {
    match kind {
        Kind::Crow => Box::new(crow::Crow::new(hues, rng, size)),
        Kind::Wolf => Box::new(wolf::wolf(hues, rng, size)),
        Kind::Dog => Box::new(wolf::dog(hues, rng, size)),
        Kind::Bear => Box::new(bear::bear(hues, rng, size)),
        Kind::Horse => Box::new(horse::horse(hues, rng, size)),
        Kind::Golem => Box::new(golem::Golem::new(hues, rng, size)),
        Kind::Yeti => Box::new(yeti::Yeti::new(hues, rng, size)),
        Kind::Troll => Box::new(troll::Troll::new(hues, rng, size)),
        Kind::Dragon => Box::new(dragon::Dragon::new(hues, rng, size)),
        Kind::Bat => Box::new(bat::Bat::new(hues, rng, size)),
        Kind::Spider => Box::new(spider::Spider::new(hues, rng, size)),
        Kind::Worm => Box::new(worm::Worm::new(hues, rng, size)),
        Kind::Griffin => Box::new(griffin::Griffin::new(hues, rng, size)),
        Kind::Harpy => Box::new(harpy::Harpy::new(hues, rng, size)),
        Kind::Imp => Box::new(imp::Imp::new(hues, rng, size)),
    }
}
