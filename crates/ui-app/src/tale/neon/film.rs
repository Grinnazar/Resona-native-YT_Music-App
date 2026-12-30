//! One picture of the neon story, as a list of what the graphics card has to show.

use std::sync::Arc;

use super::model::{Model, Stage};
use super::space::{Eye, Place, Quat, V3};

/// A lamp that moves and lights what is near it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Light {
    pub at: V3,
    pub reach: f32,
    pub color: [f32; 3],
}

/// Light in the air: always faces the camera and only adds.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Glow {
    /// From here to there; the same twice for something round.
    pub a: [f32; 3],
    pub r: f32,
    pub b: [f32; 3],
    pub kind: f32,
    /// Red, green, blue and how much it covers instead of adding.
    pub color: [f32; 4],
    pub extra: [f32; 4],
}

/// Looks of a [`Glow`], see `glow.frag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Air {
    /// Soft light around a lamp.
    Halo,
    /// A line with a hot core.
    Beam,
    /// A small hot spark, stretched along its way.
    Spark,
    /// A puff of steam.
    Steam,
    /// A ring that grows.
    Ring,
    /// Glittering star with rays.
    Star,
    /// A drop of rain, stretched along its way.
    Rain,
    /// Darkness under somebody's feet, lying flat.
    Shade,
    /// A wide cone of light from a to b.
    Cone,
    /// A flat ring on the ground.
    Wave,
    /// A pair of eyes in the dark.
    Eyes,
    /// Bent glass with light in it; without current it is dull. extra: how bright it burns.
    Tube,
}

impl Glow {
    pub fn new(kind: Air, at: V3, r: f32, color: [f32; 3]) -> Self {
        Self::line(kind, at, at, r, color)
    }

    pub fn line(kind: Air, a: V3, b: V3, r: f32, color: [f32; 3]) -> Self {
        Self { a: a.arr(), r, b: b.arr(), kind: kind as u8 as f32, color: [color[0], color[1], color[2], 0.0], extra: [0.0; 4] }
    }

    pub fn extra(mut self, extra: [f32; 4]) -> Self {
        self.extra = extra;
        self
    }

    pub fn cover(mut self, k: f32) -> Self {
        self.color[3] = k;
        self
    }
}

/// A box, or a card when it has no depth; what is on it is painted by `block.frag`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Block {
    pub at: [f32; 3],
    pub kind: f32,
    pub half: [f32; 3],
    pub seed: f32,
    pub turn: [f32; 4],
    /// Colour and roughness.
    pub color: [f32; 4],
    /// Light and a number of its own.
    pub glow: [f32; 4],
    /// Part of the print sheet, or other numbers.
    pub pic: [f32; 4],
}

/// What a [`Block`] is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stuff {
    Plain = 0,
    /// Worn stone with light in its edges.
    Worn = 1,
    /// A floor tile with light under the glass.
    Tile = 2,
    /// A house with windows.
    Tower = 3,
    Vinyl = 4,
    /// The cover of the song.
    Cover = 5,
    /// From the print sheet, lit from behind.
    Print = 6,
    /// The next scene.
    Door = 7,
    /// A screen with the sound on it.
    Wave = 8,
    /// A ladder of small lamps.
    Ladder = 9,
    /// Thick shining water in a round pool.
    Pool = 10,
}

impl Block {
    pub fn new(kind: Stuff, at: V3, half: V3, turn: Quat) -> Self {
        Self { at: at.arr(), kind: kind as u8 as f32, half: half.arr(), seed: 0.0, turn: turn.0, color: [0.2, 0.2, 0.24, 0.6], glow: [0.0; 4], pic: [0.0; 4] }
    }

    pub fn color(mut self, c: [f32; 3], rough: f32) -> Self {
        self.color = [c[0], c[1], c[2], rough];
        self
    }

    pub fn glow(mut self, c: [f32; 3], own: f32) -> Self {
        self.glow = [c[0], c[1], c[2], own];
        self
    }

    pub fn pic(mut self, pic: [f32; 4]) -> Self {
        self.pic = pic;
        self
    }

    pub fn seed(mut self, seed: f32) -> Self {
        self.seed = seed;
        self
    }
}

/// Somebody made in Blender, in one pose.
#[derive(Clone)]
pub struct Figure {
    pub model: Arc<Model>,
    /// First row of its numbers in [`Shot::bones`]: look, tint, six lights, then three per bone.
    pub from: usize,
    /// How far away; far ones get less fur.
    pub far: f32,
}

/// Rows of a figure before its bones.
pub const HEAD: usize = 8;

/// The sky or whatever is behind everything, see `sky.frag`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sky {
    #[default]
    Night,
    /// Black space with drifting dust.
    Void,
    /// Clouds of light over the horizon, stripes and a low sun.
    Dawn,
    /// The dream behind the speakers: a road of stars.
    Stars,
}

/// How the finished picture is treated.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub exposure: f32,
    pub bloom: f32,
    /// Broken picture lines, 0 to 1.
    pub glitch: f32,
    /// Bright columns that melt downwards.
    pub melt: f32,
    /// Colours that come apart at the edges.
    pub split: f32,
    /// Everything as dots of a screen.
    pub dots: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self { exposure: 1.0, bloom: 1.0, glitch: 0.0, melt: 0.0, split: 0.15, dots: 0.0 }
    }
}

/// Groups of lamps whose light was baked apart.
pub const GROUPS: usize = 8;
pub const LIGHTS: usize = 8;
pub const RINGS: usize = 6;
pub const KNOBS: usize = 4;

/// One place, seen through one camera.
#[derive(Default)]
pub struct Shot {
    pub eye: Eye,
    pub stage: Option<Arc<Stage>>,
    /// Colour and power of every lamp group.
    pub lamps: [[f32; 4]; GROUPS],
    /// Flicker of single lamps.
    pub aux: [f32; 16],
    pub sky: Sky,
    pub knobs: [[f32; 4]; KNOBS],
    /// Colour and density.
    pub fog: [f32; 4],
    /// Light on blocks from below and from above; without it lamps 6 and 7 are taken.
    pub ambient: Option<[[f32; 4]; 2]>,
    /// Light that rises from the streets into the haze, and how high it reaches.
    pub haze: [f32; 4],
    /// Colour of the morning sun, and how high it stands: from 0 to 2.
    pub sun: [f32; 4],
    /// Height of the floor that mirrors.
    pub mirror: Option<f32>,
    pub wet: f32,
    pub rain: f32,
    pub blocks: Vec<Block>,
    /// Blocks that let light through; what is far away comes first.
    pub clear: Vec<Block>,
    pub figures: Vec<Figure>,
    pub bones: Vec<[f32; 4]>,
    pub glows: Vec<Glow>,
    pub lights: Vec<Light>,
    /// Circles on the water: middle, width and height of the wave.
    pub rings: [[f32; 4]; RINGS],
    pub look: Look,
}

impl Shot {
    /// Empty again, but keeps its memory.
    pub fn reset(&mut self) {
        let mut old = std::mem::take(self);
        old.blocks.clear();
        old.clear.clear();
        old.figures.clear();
        old.bones.clear();
        old.glows.clear();
        old.lights.clear();
        *self = Self { blocks: old.blocks, clear: old.clear, figures: old.figures, bones: old.bones, glows: old.glows, lights: old.lights, ..Self::default() };
    }

    pub fn light(&mut self, at: V3, reach: f32, color: [f32; 3]) {
        if self.lights.len() < LIGHTS && reach > 0.0 {
            self.lights.push(Light { at, reach, color });
        }
    }

    /// Puts somebody into the picture. `look`: numbers for eyes and screens; `tint` colours the parts that can be coloured.
    pub fn figure(&mut self, model: &Arc<Model>, place: Place, pose: &[Place], look: [f32; 4], tint: [f32; 4], light: &[[f32; 3]; 6]) {
        let from = self.bones.len();
        self.bones.extend([look, tint]);
        self.bones.extend(light.iter().map(|c| [c[0], c[1], c[2], 0.0]));
        for (bone, bind) in pose.iter().zip(&model.binds) {
            self.bones.extend((place * *bone * *bind).0);
        }
        let far = (place.point(V3::default()) - self.eye.at).len();
        self.figures.push(Figure { model: Arc::clone(model), from, far });
    }
}

/// How one scene becomes the next, see `finish.frag`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Turn {
    /// Dark first: the lights of the new scene come on in the shadows of the old one.
    #[default]
    Lights,
    /// Broken lines and melting columns, in the rhythm of the song.
    Glitch,
    /// Rings of a record that turn into the next picture.
    Record,
    /// Only the edges stay, as neon tubes, and bend into the next scene.
    Tubes,
    /// A line of laser light draws the new scene.
    Scan,
    /// Down into a puddle.
    Splash,
    /// The camera has flown into a screen: the new scene is already there.
    Door,
}

#[derive(Default)]
pub struct Film {
    /// Width divided by height.
    pub aspect: f32,
    /// Pages with the same number show the same.
    pub serial: u64,
    pub time: f32,
    pub seed: f32,
    /// Loudness, deep, middle, bright; evened loudness, beat, flash, heat.
    pub sound: [[f32; 4]; 2],
    pub bands: [[f32; 4]; 8],
    pub wave: [[f32; 4]; 16],
    /// The scene, and while it changes the one before.
    pub now: Shot,
    pub before: Option<Shot>,
    pub turn: Turn,
    /// How far the change has come.
    pub k: f32,
    pub middle: [f32; 2],
    /// Middle and half size of the title, from 0 to 1.
    pub title: [f32; 4],
}

#[cfg(test)]
impl Film {
    /// Every number is a number, and the graphics card has room for all of it.
    pub fn check(&self, what: &str) {
        fn fine<T>(list: &[T], name: &str, what: &str) {
            // All of these are plain numbers in a row.
            let n = std::mem::size_of_val(list) / 4;
            let numbers = unsafe { std::slice::from_raw_parts(list.as_ptr().cast::<f32>(), n) };
            assert!(numbers.iter().all(|v| v.is_finite()), "{what}: {name} is not finite");
        }
        let mut rows = 0;
        for shot in std::iter::once(&self.now).chain(&self.before) {
            fine(&shot.blocks, "a block", what);
            fine(&shot.clear, "glass", what);
            fine(&shot.glows, "a light in the air", what);
            fine(&shot.bones, "a bone", what);
            fine(&shot.lights, "a lamp that moves", what);
            fine(&shot.lamps, "a lamp", what);
            fine(&shot.knobs, "a knob", what);
            fine(&shot.rings, "a ring", what);
            fine(&shot.aux, "a flicker", what);
            fine(&[shot.fog, shot.haze], "the air", what);
            let e = shot.eye;
            fine(&[e.at.with(e.roll), e.look.with(e.open)], "the camera", what);
            assert!((e.look - e.at).len() > 0.01 && e.open > 0.1 && e.open < 2.6, "{what}: {e:?}");
            assert!(shot.lights.len() <= LIGHTS);
            for f in &shot.figures {
                assert!(f.from + HEAD + 3 * f.model.binds.len() <= shot.bones.len(), "{what}: somebody has no bones");
            }
            rows += (std::mem::size_of_val(&shot.blocks[..]) + std::mem::size_of_val(&shot.clear[..]) + std::mem::size_of_val(&shot.glows[..])) / 16 + shot.bones.len();
        }
        assert!(rows <= super::gpu::ROOM, "{what}: {rows} rows");
        assert!(self.aspect.is_finite() && self.k.is_finite(), "{what}");
    }
}
