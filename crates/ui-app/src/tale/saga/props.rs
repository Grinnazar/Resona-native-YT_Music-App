//! What stands beside the road. A [`Kit`] holds everything that belongs to one country.

pub mod heights;
pub mod homes;
pub mod wilds;

use std::sync::Arc;

use egui::{Vec2, vec2};

use super::air::{Hue, Hues, screen};
use super::land::{Country, Season, Site};
use super::paper::{Desk, Line, Model, Paint, Stuff, lay, poly, slab, teeth};
use crate::progress_bar::scene::rng::{Rgb, Rng, lerp};

/// A part that turns, such as the sails of a mill.
pub struct Turning {
    pub model: Arc<Model>,
    pub at: Vec2,
    pub z: f32,
    /// Turns per second, more or less; negative is the other way round.
    pub pace: f32,
}

pub struct Shine {
    pub at: Vec2,
    pub reach: f32,
    pub color: Rgb,
}

/// One thing, cut once and used many times. It stands on y = 0, its middle is x = 0; metres, he is 2 m tall.
pub struct Item {
    pub model: Arc<Model>,
    /// Half its width, and the free space it wants beside it.
    pub half: f32,
    pub gap: f32,
    pub size: f32,
    /// How often it is chosen, compared with the others.
    pub often: f32,
    /// How far it sways in the wind (only sheets cut with [`Desk::sway`]) and hops with the beat.
    pub bend: f32,
    pub hop: f32,
    /// How deep it stands in the ground.
    pub sink: f32,
    /// Rises and falls all the time, like waves.
    pub bob: f32,
    pub turns: Vec<Turning>,
    pub lamp: Option<Shine>,
    /// Flames: where they burn and how high.
    pub fires: Vec<(Vec2, f32)>,
    /// Smoke: where it comes out and how much.
    pub smoke: Vec<(Vec2, f32)>,
}

impl Item {
    pub fn new(desk: Desk, half: f32) -> Self {
        Self { model: desk.done(), half, gap: 1.0, size: 1.0, often: 1.0, bend: 0.12, hop: 1.0, sink: 0.05, bob: 0.0, turns: Vec::new(), lamp: None, fires: Vec::new(), smoke: Vec::new() }
    }

    pub fn gap(mut self, v: f32) -> Self {
        self.gap = v;
        self
    }

    pub fn often(mut self, v: f32) -> Self {
        self.often = v;
        self
    }

    pub fn bend(mut self, v: f32) -> Self {
        self.bend = v;
        self
    }

    pub fn hop(mut self, v: f32) -> Self {
        self.hop = v;
        self
    }

    pub fn sink(mut self, v: f32) -> Self {
        self.sink = v;
        self
    }

    pub fn bob(mut self, v: f32) -> Self {
        self.bob = v;
        self
    }

    /// Light that falls on everything around, `reach` metres far; about 1 to 4 per colour.
    pub fn lamp(mut self, x: f32, y: f32, reach: f32, color: Rgb) -> Self {
        self.lamp = Some(Shine { at: vec2(x, y), reach, color });
        self
    }

    pub fn fire(mut self, x: f32, y: f32, high: f32) -> Self {
        self.fires.push((vec2(x, y), high));
        self
    }

    pub fn smoke(mut self, x: f32, y: f32, much: f32) -> Self {
        self.smoke.push((vec2(x, y), much));
        self
    }

    pub fn turning(mut self, model: Arc<Model>, x: f32, y: f32, z: f32, pace: f32) -> Self {
        self.turns.push(Turning { model, at: vec2(x, y), z, pace });
        self
    }
}

/// Everything that stands in one country.
#[derive(Default)]
pub struct Kit {
    /// Glued to the crests of the hills, 5 to 10 m behind the road. Few points: there are many of them.
    pub hill: Vec<Arc<Item>>,
    /// Large things close behind the road: houses, trees, rocks.
    pub near: Vec<Arc<Item>>,
    /// Small things right beside the road, not taller than 1.2 m: he runs in front of them.
    pub side: Vec<Arc<Item>>,
    /// Dark shapes in front of everything, at most 0.9 m tall.
    pub front: Vec<Arc<Item>>,
    /// Sheets that stand edge to edge instead of hills: cliffs, the walls of a cave, the sea. The
    /// rows are 9.4, 7.3 and 5.2 m behind the road; an empty row keeps its hills.
    pub wall: [Vec<Arc<Item>>; 3],
    /// Edge to edge above the road, such as the roof of a cave: y = 0 is its lower edge, 4.4 m above the road.
    pub roof: Vec<Arc<Item>>,
    /// Single things that hang from above in front of the road: branches, chains. y = 0 is 5 m above the road, they hang down.
    pub above: Vec<Arc<Item>>,
}

pub fn ink(hues: &Hues, h: Hue) -> Paint {
    Paint::new(screen(hues[h]))
}

/// A spruce of folded, fringed sheets.
pub fn pine(rng: &mut Rng, h: f32, dark: Paint, light: Paint, trunk: Paint, snow: Option<Paint>) -> Desk {
    let mut d = Desk::new(0.02).sway(h * 0.1, h);
    d.lay(&poly(&[(-h * 0.030, 0.0), (h * 0.030, 0.0), (h * 0.012, h * 0.9), (-h * 0.012, h * 0.9)]), 0.0, trunk.of(Stuff::Bark));
    let n = 6 + rng.below(3);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let (w, y, tall) = (h * lerp(0.235, 0.055, t) * rng.range(0.9, 1.1), h * lerp(0.13, 0.80, t), h * 0.20);
        let droop = tall * 0.42;
        let shape = |k: f32, rng: &mut Rng| -> Line {
            let base = poly(&[(-w * k, -droop * k), (-w * 0.42 * k, -droop * 0.10), (0.0, -droop * 0.30), (w * 0.42 * k, -droop * 0.10), (w * k, -droop * k), (w * 0.36 * k, tall * 0.42), (0.0, tall), (-w * 0.36 * k, tall * 0.42)]);
            teeth(&base, h * 0.022, h * 0.016, 0.0, rng)
        };
        let l = shape(1.0, rng);
        let p = if i % 2 == 0 { dark } else { Paint { top: crate::progress_bar::scene::rng::mix_rgb(dark.top, light.top, 0.55), ..light } };
        d.on(lay(0.0, y).turn(rng.signed() * 0.05).z(0.05 + 0.05 * i as f32), |d| {
            d.lay(&l, 0.0, p.of(Stuff::Card));
            let l = shape(0.66, rng);
            d.lay(&l, 0.025, light);
            if let Some(s) = snow {
                let cap = poly(&[(-w * 0.62, -droop * 0.35), (-w * 0.3, droop * 0.05), (-w * 0.12, -droop * 0.15), (w * 0.10, droop * 0.1), (w * 0.35, -droop * 0.12), (w * 0.60, -droop * 0.30), (w * 0.25, tall * 0.48), (0.0, tall * 1.02), (-w * 0.25, tall * 0.48)]);
                d.lay(&cap, 0.05, s.of(Stuff::Rough));
            }
        });
    }
    d
}

/// Things in the earth: stones, bones, a lost sword.
pub fn buried(d: &mut Desk, rng: &mut Rng, at: Vec2, hues: &Hues, around: Hue) {
    let stone = Paint { ..ink(hues, around).shade(0.16) };
    let n = 5 + rng.below(3);
    let (w, h) = (rng.range(0.14, 0.42), rng.range(0.10, 0.22));
    let l = super::paper::blob(rng, w, h, n, 0.2);
    d.on(lay(at.x, at.y).z(0.03), |d| {
        d.lay(&l, 0.0, stone.of(Stuff::Crumpled));
    });
}

/// What stands in a country.
pub fn kit(c: &Country, hues: &Hues, rng: &mut Rng) -> Kit {
    match c.site {
        Site::Village | Site::Field | Site::Burnt | Site::Battlefield | Site::Graves | Site::Shore => homes::kit(c, hues, rng),
        Site::Forest | Site::River | Site::Foothills | Site::Cliffs | Site::Snow => wilds::kit(c, hues, rng),
        Site::Cave | Site::Ash | Site::Ruins | Site::Summit => heights::kit(c, hues, rng),
    }
}

/// A wood of spruces: for countries nobody has furnished yet.
pub fn wood(c: &Country, hues: &Hues, rng: &mut Rng) -> Kit {
    let snow = (c.season == Season::Winter || c.site == Site::Snow).then(|| Paint::new([0.97, 0.98, 1.0]));
    let (dark, light, trunk) = (ink(hues, Hue::Pine1), ink(hues, Hue::Pine0), ink(hues, Hue::Trunk));
    let mut kit = Kit::default();
    for _ in 0..4 {
        let h = rng.range(3.4, 6.4);
        let item = Arc::new(Item::new(pine(rng, h, dark, light, trunk, snow), h * 0.24).gap(0.8).bend(0.25));
        kit.near.push(Arc::clone(&item));
    }
    for _ in 0..3 {
        let h = rng.range(1.8, 3.2);
        kit.hill.push(Arc::new(Item::new(pine(rng, h, dark, light, trunk, snow), h * 0.24).gap(0.6)));
    }
    let mut d = Desk::new(0.02);
    let l = teeth(&slab(1.4, 0.3), 0.12, 0.25, 0.05, rng);
    d.lay(&l, 0.0, ink(hues, Hue::Front));
    kit.front.push(Arc::new(Item::new(d, 0.8).gap(6.0)));
    kit
}
