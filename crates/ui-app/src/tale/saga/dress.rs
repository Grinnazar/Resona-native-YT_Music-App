//! What people are made of and what they wear, from rags to the armour somebody wins on his way.
//! A [`Dress`] is only a list of choices; [`Dress::cut`] cuts all of it for the joints in [`at`].

use std::sync::Arc;

use egui::{Vec2, vec2};

use super::arms::{self, Arm};
use super::paper::{Desk, Line, Model, Paint, Stuff, disc, hex, lay, limb, poly, shade, star, teeth};
use super::poses::{Grip, HIP, SHIN, THIGH};
use super::puppet::Body;
use crate::progress_bar::scene::rng::{Rgb, Rng, lerp, mix_rgb};

/// The joints of a person, in the order in which they hang from each other.
pub mod at {
    pub const HIP: usize = 0;
    pub const CHEST: usize = 1;
    pub const HEAD: usize = 2;
    pub const ARM: usize = 3;
    pub const FORE: usize = 4;
    pub const HAND: usize = 5;
    pub const FAR_ARM: usize = 6;
    pub const FAR_FORE: usize = 7;
    pub const FAR_HAND: usize = 8;
    pub const THIGH: usize = 9;
    pub const SHIN: usize = 10;
    pub const FOOT: usize = 11;
    pub const FAR_THIGH: usize = 12;
    pub const FAR_SHIN: usize = 13;
    pub const FAR_FOOT: usize = 14;
    pub const PAD: usize = 15;
    pub const FAR_PAD: usize = 16;
    pub const FLAP: usize = 17;
    pub const BACK_FLAP: usize = 18;
    pub const WEAPON: usize = 19;
    pub const OFF: usize = 20;
    /// Where a weapon waits: across the back, and at the belt; and a shield on the back.
    pub const SLING: usize = 21;
    pub const BELT: usize = 22;
    pub const BACK: usize = 23;
    /// The folds of a long skirt between its front and its back.
    pub const GORE: usize = 24;
    pub const GORES: usize = 5;
    pub const ALL: usize = 29;
}

pub const UPPER: f32 = 0.31;
pub const FORE: f32 = 0.28;
pub const SHOULDER: Vec2 = vec2(-0.01, 0.46);
pub const FAR_SHOULDER: Vec2 = vec2(0.055, 0.455);
pub const WAIST: Vec2 = vec2(0.0, 0.10);
pub const NECK: Vec2 = vec2(0.005, 0.53);
pub const PIN: Vec2 = vec2(-0.03, -0.02);
pub const FAR_PIN: Vec2 = vec2(0.05, -0.02);

/// Colours of somebody.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dyes {
    pub skin: Rgb,
    pub hair: Rgb,
    pub cloth: Rgb,
    pub cloth2: Rgb,
    pub leather: Rgb,
    pub metal: Rgb,
    pub trim: Rgb,
    /// What shines: gems, runes, eyes.
    pub gem: Rgb,
    /// The scarf he never takes off.
    pub scarf: Rgb,
}

/// What repeats on everything of one kind of armour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Motif {
    Spike,
    Wing,
    Horn,
    Skull,
    Thorn,
    Flame,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Head {
    Hair,
    Long,
    Bald,
    Crest,
    Braid,
    Hood,
    /// A hood in which only eyes can be seen.
    Shade,
    Cap,
    Helm,
    Visor,
    Horned,
    Skull,
    /// A pointed hat with a torn brim.
    Hat,
    Straw,
    Scarf,
    Crown,
    Kettle,
    /// Nothing but bones.
    Bone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Beard {
    None,
    Stubble,
    Full,
    Long,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Chest {
    Rags,
    Bare,
    Shirt,
    Apron,
    Leather,
    Mail,
    Plate,
    Robe,
    Fur,
    Gown,
    Bone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pads {
    None,
    Leather,
    Plate,
    Great,
    Fur,
    Feather,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sleeves {
    Bare,
    Wraps,
    Cloth,
    Bracer,
    Gauntlet,
    Wide,
    Bone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Legs {
    Rags,
    Cloth,
    Leather,
    Plate,
    Bone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Boots {
    Bare,
    Wraps,
    Shoes,
    High,
    Greaves,
    Fur,
    Bone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Skirt {
    None,
    /// Two torn strips of cloth.
    Strips,
    /// Plates that hang from the belt.
    Tassets,
    Coat,
    /// Down to the ankles.
    Robe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cape {
    None,
    Short,
    Long,
    Torn,
    Fur,
    Feather,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dress {
    pub dyes: Dyes,
    pub motif: Motif,
    pub head: Head,
    pub beard: Beard,
    /// Cloth over mouth and nose.
    pub mask: bool,
    pub chest: Chest,
    pub pads: Pads,
    pub sleeves: Sleeves,
    pub legs: Legs,
    pub boots: Boots,
    pub skirt: Skirt,
    pub cape: Cape,
    pub scarf: bool,
    pub weapon: Arm,
    pub off: Arm,
    /// How broad he is and how much he likes to eat.
    pub broad: f32,
    pub belly: f32,
    /// A number that decides about all the small things.
    pub seed: f32,
}

impl Default for Dress {
    fn default() -> Self {
        Self {
            dyes: Dyes {
                skin: hex(0xD9A47C),
                hair: hex(0x3A2A24),
                cloth: hex(0x6B5B4E),
                cloth2: hex(0x4A4048),
                leather: hex(0x5A3A28),
                metal: hex(0x8C94A0),
                trim: hex(0xD9B36A),
                gem: hex(0xFF7A2A),
                scarf: hex(0xC91F2B),
            },
            motif: Motif::Spike,
            head: Head::Hair,
            beard: Beard::None,
            mask: false,
            chest: Chest::Rags,
            pads: Pads::None,
            sleeves: Sleeves::Bare,
            legs: Legs::Rags,
            boots: Boots::Bare,
            skirt: Skirt::None,
            cape: Cape::None,
            scarf: false,
            weapon: Arm::None,
            off: Arm::None,
            broad: 1.0,
            belly: 0.0,
            seed: 0.5,
        }
    }
}

/// Cloth that flies behind: what it is made of and how it moves.
pub struct Flying {
    pub joint: usize,
    pub at: Vec2,
    pub model: Arc<Model>,
    pub long: f32,
    pub wide: [f32; 3],
    pub z: f32,
    pub points: usize,
    /// How heavy it is: 1 is a cape, less flutters more.
    pub heavy: f32,
}

/// Everything about somebody, cut and ready.
pub struct Suit {
    pub body: Body,
    pub flying: Vec<Flying>,
    pub grip: Grip,
    /// Where the other hand holds the weapon, and where the weapon hits, from its grip on.
    pub second: f32,
    pub reach: f32,
    pub off_reach: f32,
    /// The string of a bow: both ends, seen from the hand.
    pub string: Option<[Vec2; 2]>,
    /// Something that burns or shines at the end of the weapon in each hand.
    pub fire: [Option<Vec2>; 2],
    pub gem: Rgb,
    pub thread: Arc<Model>,
    pub arrow: Arc<Model>,
}

fn cloth(c: Rgb) -> Paint {
    Paint { edge: shade(c, 0.34), ..Paint::fade(shade(c, 0.05), shade(c, -0.10)) }.of(Stuff::Cloth)
}

fn skin(c: Rgb) -> Paint {
    Paint { edge: shade(c, 0.30), ..Paint::new(c) }
}

fn leather(c: Rgb) -> Paint {
    Paint { edge: shade(c, 0.36), ..Paint::new(c) }.of(Stuff::Card)
}

/// Card that shines. Foil has too many folds for something this small.
pub fn metal(c: Rgb) -> Paint {
    Paint { edge: shade(c, 0.55), shine: 0.80, ..Paint::fade(shade(c, -0.16), shade(c, -0.40)) }
}

fn gem(c: Rgb) -> Paint {
    Paint { edge: shade(c, 0.7), ..Paint::new(c) }.glow(0.85)
}

/// A pointed plate with a fold along its middle; its root is at the origin and it points along +x.
fn blade(d: &mut Desk, long: f32, wide: f32, z: f32, p: Paint) {
    d.lay(&poly(&[(0.0, -wide * 0.5), (long * 0.62, -wide * 0.34), (long, 0.0), (0.0, 0.0)]), z, p.shade(-0.16).tilt(0.2, -0.5));
    d.lay(&poly(&[(0.0, 0.0), (long, 0.0), (long * 0.62, wide * 0.36), (0.0, wide * 0.5)]), z + 0.002, p.shade(0.08).tilt(-0.2, 0.5));
}

/// A curved horn from the origin towards +x that bends up.
fn horn(long: f32, wide: f32, bend: f32) -> Line {
    let n = 6;
    let way: Line = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            vec2((bend * t).sin() / bend.max(0.01), (1.0 - (bend * t).cos()) / bend.max(0.01)) * long
        })
        .collect();
    super::paper::strip(&way, wide, 0.004)
}

/// What one motif adds to a plate: it grows out of `p` in the direction `turn`.
fn ornament(d: &mut Desk, m: Motif, p: Vec2, turn: f32, size: f32, z: f32, dyes: &Dyes) {
    let (bone, met, trim) = (Paint { edge: [1.0, 0.98, 0.93], ..Paint::fade(hex(0xEADFC6), hex(0xB9A585)) }, metal(dyes.metal), metal(dyes.trim));
    d.on(lay(p.x, p.y).turn(turn).size(size).z(z), |d| match m {
        Motif::Spike => blade(d, 0.20, 0.075, 0.0, met.shade(0.1)),
        Motif::Thorn => {
            for (a, l) in [(-0.35f32, 0.12), (0.0, 0.19), (0.4, 0.11)] {
                d.on(lay(0.0, 0.0).turn(a).z(0.004 * l), |d| blade(d, l, 0.05, 0.0, trim));
            }
        }
        Motif::Horn => {
            d.lay(&horn(0.26, 0.085, 1.1), 0.0, bone);
            d.lay(&poly(&[(-0.01, -0.05), (0.035, -0.045), (0.035, 0.045), (-0.01, 0.05)]), 0.01, trim);
        }
        Motif::Wing => {
            for i in 0..4 {
                let k = 1.0 - 0.19 * i as f32;
                d.on(lay(0.0, 0.0).turn(-0.16 + 0.30 * i as f32).z(-0.008 * i as f32), |d| {
                    d.lay(&poly(&[(0.0, -0.028), (0.24 * k, -0.02), (0.31 * k, 0.012), (0.22 * k, 0.03), (0.0, 0.03)]), 0.0, trim.shade(0.10 - 0.08 * i as f32));
                });
            }
        }
        Motif::Skull => {
            d.lay(&poly(&[(-0.02, -0.055), (0.07, -0.06), (0.105, -0.03), (0.10, 0.045), (0.05, 0.075), (-0.02, 0.06)]), 0.0, bone);
            d.lay(&poly(&[(0.03, -0.01), (0.07, -0.005), (0.075, 0.025), (0.035, 0.035)]), 0.012, Paint::new([0.05, 0.03, 0.04]));
            d.lay(&poly(&[(0.02, -0.06), (0.03, -0.095), (0.045, -0.06), (0.055, -0.095), (0.07, -0.06), (0.08, -0.09), (0.095, -0.05)]), 0.006, bone.shade(-0.1));
        }
        Motif::Flame => {
            d.lay(&poly(&[(0.0, -0.05), (0.10, -0.045), (0.21, -0.005), (0.13, 0.01), (0.17, 0.06), (0.07, 0.035), (0.05, 0.085), (0.0, 0.05)]), 0.0, trim);
        }
    });
}

impl Dress {
    /// Cuts everything he is made of.
    pub fn cut(&self) -> Suit {
        let mut rng = Rng::new(self.seed, 0xD4E5);
        let mut b = skeleton();
        self.legs(&mut b, &mut rng);
        self.trunk(&mut b, &mut rng);
        self.arms(&mut b, &mut rng);
        self.head(&mut b, &mut rng);
        let near = arms::cut(self.weapon, &self.dyes, self.motif, self.seed);
        let off = arms::cut(self.off, &self.dyes, self.motif, self.seed + 0.13);
        let grip = match (self.weapon, self.off) {
            (Arm::None, _) => Grip::Fists,
            (_, Arm::Dagger(_) | Arm::Axe(_) | Arm::Sword(_)) => Grip::Two,
            (w, _) => near.as_ref().map_or(Grip::Fists, |c| if w == Arm::None { Grip::Fists } else { c.grip }),
        };
        let mut suit = Suit { body: b, flying: Vec::new(), grip, second: 0.0, reach: 0.12, off_reach: 0.12, string: None, fire: [None; 2], gem: self.dyes.gem, thread: Arc::default(), arrow: Arc::default() };
        if grip == Grip::Bow {
            (suit.thread, suit.arrow) = (arms::thread(), arms::arrow(&self.dyes));
        }
        if let Some(c) = near {
            // A bow is held by the other hand, because this one draws it.
            let bow = c.grip == Grip::Bow;
            (suit.second, suit.reach, suit.string, suit.fire[usize::from(bow)]) = (c.second, c.reach, c.string, c.fire);
            if self.weapon == Arm::Guitar {
                // It hangs in front of him.
                let mut d = Desk::new(0.007);
                d.glue(&c.model, lay(-0.03, 0.06).turn(-1.12));
                suit.body.sheet(at::CHEST, 0.124, d);
                self.flying(&mut suit, &mut rng);
                return suit;
            }
            if bow {
                suit.body.add(at::OFF, -0.135, Arc::clone(&c.model));
            } else {
                suit.body.add(at::WEAPON, 0.165, Arc::clone(&c.model));
            }
            suit.body.add(if c.reach > 1.0 || bow { at::SLING } else { at::BELT }, if c.reach > 1.0 || bow { -0.035 } else { 0.115 }, c.model);
        }
        if let Some(c) = off {
            (suit.off_reach, suit.fire[1]) = (c.reach, c.fire.or(suit.fire[1]));
            suit.body.far(at::OFF, if c.shield { -0.215 } else { -0.135 }, Arc::clone(&c.model));
            if c.shield {
                suit.body.add(at::BACK, -0.050, c.model);
            }
        }
        self.flying(&mut suit, &mut rng);
        suit
    }

    fn legs(&self, b: &mut Body, rng: &mut Rng) {
        let c = &self.dyes;
        let k = lerp(1.0, self.broad, 0.7);
        if self.legs == Legs::Bone {
            let bone = bone();
            for (far, thigh, shin, foot) in [(true, at::FAR_THIGH, at::FAR_SHIN, at::FAR_FOOT), (false, at::THIGH, at::SHIN, at::FOOT)] {
                let mut d = [Desk::new(0.007), Desk::new(0.007), Desk::new(0.007)];
                shaft(&mut d[0], THIGH, 0.05, bone);
                shaft(&mut d[1], SHIN, 0.042, bone);
                d[1].lay(&poly(&[(0.03, -0.05), (0.05, -0.38), (0.035, -0.40), (0.015, -0.06)]), -0.008, bone.shade(-0.2));
                d[2].lay(&poly(&[(-0.07, -0.075), (0.20, -0.08), (0.17, -0.045), (0.05, -0.005), (0.02, 0.04), (-0.03, 0.03)]), 0.0, bone);
                for (d, (j, z)) in d.into_iter().zip([(thigh, 0.02), (shin, 0.03), (foot, 0.035)]) {
                    if far { b.far(j, z - 0.12, d.done()) } else { b.sheet(j, z, d) }
                }
            }
            return;
        }
        let trouser = match self.legs {
            Legs::Rags => cloth(shade(c.cloth2, 0.05)),
            Legs::Cloth => cloth(c.cloth2),
            Legs::Leather => leather(shade(c.leather, -0.18)),
            _ => cloth(shade(c.cloth2, -0.25)),
        };
        // Thigh: two sides of a fold.
        let mut thigh = Desk::new(0.009);
        let l = limb(THIGH, 0.225 * k, 0.205 * k, 0.140 * k);
        thigh.lay(&l, 0.0, trouser.tilt(-0.25, 0.1));
        thigh.lay(&poly(&[(0.02 * k, 0.06), (0.105 * k, 0.04), (0.105 * k, -0.14), (0.07 * k, -0.45), (0.0, -0.45), (0.035 * k, -0.18)]), 0.008, trouser.shade(-0.18).tilt(0.45, -0.1));
        match self.legs {
            Legs::Leather => {
                for y in [-0.16f32, -0.28] {
                    thigh.on(lay(0.0, y).turn(0.12), |d| {
                        d.lay(&poly(&[(-0.105 * k, -0.018), (0.105 * k, -0.018), (0.105 * k, 0.018), (-0.105 * k, 0.018)]), 0.018, leather(shade(c.leather, 0.10)));
                        d.lay(&poly(&[(0.02, -0.024), (0.06, -0.024), (0.06, 0.024), (0.02, 0.024)]), 0.026, metal(c.trim));
                    });
                }
            }
            Legs::Plate => {
                let m = metal(c.metal);
                thigh.lay(&poly(&[(-0.10 * k, -0.02), (0.10 * k, 0.02), (0.112 * k, -0.17), (0.075 * k, -0.35), (-0.055 * k, -0.35), (-0.095 * k, -0.17)]), 0.020, m.tilt(-0.35, 0.2));
                thigh.lay(&poly(&[(0.025 * k, 0.01), (0.10 * k, 0.02), (0.112 * k, -0.17), (0.075 * k, -0.35), (0.02 * k, -0.35), (0.045 * k, -0.17)]), 0.026, m.shade(-0.22).tilt(0.5, 0.0));
                thigh.lay(&poly(&[(-0.105 * k, -0.02), (0.105 * k, 0.022), (0.107 * k, -0.018), (-0.10 * k, -0.06)]), 0.034, metal(c.trim));
            }
            _ => {}
        }
        // Shin.
        let mut shin = Desk::new(0.009);
        let bare = self.legs == Legs::Rags && matches!(self.boots, Boots::Bare | Boots::Wraps);
        let base = if bare { skin(c.skin) } else { trouser };
        let l = limb(SHIN, 0.142 * k, 0.150 * k, 0.092 * k);
        shin.lay(&l, 0.0, base.tilt(-0.2, 0.1));
        shin.lay(&poly(&[(0.02 * k, 0.03), (0.068 * k, 0.02), (0.075 * k, -0.13), (0.045 * k, -0.42), (0.0, -0.42), (0.03 * k, -0.15)]), 0.006, base.shade(-0.18).tilt(0.45, 0.0));
        if self.legs == Legs::Rags {
            let rags = teeth(&poly(&[(-0.085 * k, -0.17), (0.085 * k, -0.15), (0.075 * k, 0.05), (-0.075 * k, 0.05)]), 0.05, 0.035, 0.0, rng);
            shin.lay(&rags, 0.012, trouser);
        }
        match self.boots {
            Boots::Wraps => {
                for (i, y) in [-0.20f32, -0.27, -0.34, -0.41].into_iter().enumerate() {
                    shin.on(lay(0.0, y).turn(if i % 2 == 0 { 0.22 } else { -0.18 }), |d| {
                        let w = 0.062 * k;
                        d.lay(&poly(&[(-w, -0.026), (w, -0.026), (w, 0.026), (-w, 0.026)]), 0.014 + 0.004 * (i % 2) as f32, cloth(mix_rgb(c.cloth, [0.8, 0.75, 0.66], 0.45)));
                    });
                }
            }
            Boots::High | Boots::Fur => {
                let p = leather(c.leather);
                shin.lay(&poly(&[(-0.078 * k, -0.08), (0.088 * k, -0.06), (0.080 * k, -0.24), (0.058 * k, -0.47), (-0.055 * k, -0.47), (-0.072 * k, -0.24)]), 0.016, p.tilt(-0.3, 0.1));
                shin.lay(&poly(&[(0.03 * k, -0.07), (0.088 * k, -0.06), (0.080 * k, -0.24), (0.058 * k, -0.47), (0.01 * k, -0.47), (0.035 * k, -0.24)]), 0.022, p.shade(-0.2).tilt(0.45, 0.0));
                if self.boots == Boots::Fur {
                    let l = teeth(&poly(&[(-0.10 * k, -0.19), (0.105 * k, -0.17), (0.105 * k, -0.02), (-0.095 * k, -0.04)]), 0.045, 0.035, 0.0, rng);
                    shin.lay(&l, 0.032, Paint::fade(shade(c.hair, 0.35), shade(c.hair, 0.05)).of(Stuff::Rough));
                } else {
                    shin.lay(&poly(&[(-0.090 * k, -0.17), (0.088 * k, -0.13), (0.102 * k, -0.03), (-0.092 * k, -0.06)]), 0.030, p.shade(0.16));
                    shin.on(lay(0.0, -0.33).turn(-0.15), |d| {
                        d.lay(&poly(&[(-0.068 * k, -0.014), (0.072 * k, -0.014), (0.072 * k, 0.014), (-0.068 * k, 0.014)]), 0.030, p.shade(0.22));
                    });
                }
            }
            Boots::Greaves => {
                let m = metal(c.metal);
                shin.lay(&poly(&[(-0.070 * k, 0.02), (0.090 * k, 0.05), (0.098 * k, -0.18), (0.062 * k, -0.46), (-0.050 * k, -0.46), (-0.066 * k, -0.18)]), 0.018, m.tilt(-0.35, 0.1));
                shin.lay(&poly(&[(0.035 * k, 0.05), (0.090 * k, 0.05), (0.098 * k, -0.18), (0.062 * k, -0.46), (0.020 * k, -0.46), (0.045 * k, -0.18)]), 0.026, m.shade(-0.20).tilt(0.5, 0.0));
                shin.lay(&poly(&[(-0.056 * k, -0.37), (0.076 * k, -0.35), (0.068 * k, -0.41), (-0.054 * k, -0.42)]), 0.034, metal(c.trim));
                // The knee, with what the motif gives it.
                shin.lay(&poly(&[(-0.075 * k, 0.03), (-0.02, 0.10), (0.075 * k, 0.08), (0.115 * k, 0.0), (0.06 * k, -0.07), (-0.05 * k, -0.05)]), 0.040, m.shade(0.12));
                let m = if self.motif == Motif::Skull { Motif::Spike } else { self.motif };
                ornament(&mut shin, m, vec2(0.085 * k, 0.02), 0.45, 0.62, 0.030, c);
            }
            _ => {}
        }
        // Foot.
        let mut foot = Desk::new(0.008);
        let (sole, top) = match self.boots {
            Boots::Bare => (skin(c.skin), None),
            Boots::Wraps => (skin(c.skin), Some(cloth(mix_rgb(c.cloth, [0.8, 0.75, 0.66], 0.45)))),
            Boots::Shoes => (leather(shade(c.leather, -0.1)), None),
            Boots::Greaves => (metal(shade(c.metal, -0.25)), Some(metal(c.metal))),
            _ => (leather(shade(c.leather, -0.22)), None),
        };
        foot.lay(&poly(&[(-0.075, 0.05), (0.05, 0.055), (0.085, 0.0), (0.185, -0.035), (0.235, -0.080), (-0.095, -0.080), (-0.105, -0.03)]), 0.0, sole);
        foot.lay(&poly(&[(-0.10, -0.080), (0.24, -0.080), (0.235, -0.060), (-0.10, -0.058)]), 0.010, sole.shade(-0.42));
        if let Some(p) = top {
            for (i, x) in [0.02f32, 0.08, 0.14].into_iter().enumerate() {
                foot.on(lay(x, -0.015 - 0.018 * i as f32).turn(-0.42), |d| {
                    d.lay(&poly(&[(-0.05, -0.030), (0.035, -0.030), (0.045, 0.032), (-0.045, 0.036)]), 0.018 - 0.004 * i as f32, p.shade(0.08 * i as f32));
                });
            }
        }
        for ((far, near), (z, m)) in [((at::FAR_THIGH, at::THIGH), (0.020, thigh.done())), ((at::FAR_SHIN, at::SHIN), (0.030, shin.done())), ((at::FAR_FOOT, at::FOOT), (0.024, foot.done()))] {
            b.far(far, z - 0.13, Arc::clone(&m));
            b.add(near, z, m);
        }
    }

    fn trunk(&self, b: &mut Body, rng: &mut Rng) {
        let c = &self.dyes;
        let (k, f) = (self.broad, self.belly);
        let (mut hip, mut d) = (Desk::new(0.009), Desk::new(0.010));
        if self.chest == Chest::Bone {
            let p = bone();
            hip.lay(&poly(&[(-0.13, 0.06), (0.12, 0.06), (0.14, 0.0), (0.07, -0.09), (0.0, -0.05), (-0.07, -0.09), (-0.14, 0.0)]), 0.0, p);
            hip.lay(&disc(0.035, 6), 0.01, Paint::new([0.08, 0.06, 0.07]));
            d.lay(&poly(&[(-0.03, -0.05), (0.02, -0.05), (0.03, 0.5), (-0.03, 0.5)]), -0.02, p.shade(-0.25));
            for i in 0..5 {
                let y = 0.16 + 0.075 * i as f32;
                let w = [0.12f32, 0.16, 0.18, 0.18, 0.15][i];
                d.lay(&poly(&[(-w, y + 0.02), (-w * 0.5, y + 0.045), (w * 0.4, y + 0.02), (w, y - 0.03), (w * 0.95, y - 0.055), (w * 0.3, y - 0.012), (-w * 0.5, y + 0.012), (-w * 1.02, y - 0.012)]), 0.008 * (i % 2) as f32, p);
            }
            d.lay(&poly(&[(-0.17, 0.47), (0.0, 0.52), (0.17, 0.48), (0.16, 0.45), (0.0, 0.485), (-0.16, 0.44)]), 0.02, p);
            b.sheet(at::HIP, 0.035, hip);
            b.sheet(at::CHEST, 0.05, d);
            return;
        }
        // Pelvis.
        let trouser = if self.legs == Legs::Leather { leather(shade(c.leather, -0.18)) } else { cloth(shade(c.cloth2, if self.legs == Legs::Plate { -0.25 } else { 0.0 })) };
        hip.lay(&poly(&[(-0.165 * k, 0.12), (0.145 * k + f * 0.6, 0.12), (0.165 * k + f * 0.5, -0.02), (0.13 * k, -0.13), (0.02, -0.17), (-0.09 * k, -0.15), (-0.175 * k, -0.05)]), 0.0, trouser);

        // Trunk: one base, and a darker side that turns away from the lamp.
        let line = poly(&[
            (-0.165 * k, -0.06), (0.145 * k + f * 0.7, -0.06), (0.180 * k + f, 0.08), (0.200 * k + f * 0.7, 0.22), (0.225 * k, 0.34), (0.190 * k, 0.45), (0.080, 0.535), (-0.060, 0.545),
            (-0.200 * k, 0.485), (-0.240 * k, 0.35), (-0.205 * k, 0.16),
        ]);
        let dark = poly(&[(0.035 * k + f * 0.5, -0.06), (0.145 * k + f * 0.7, -0.06), (0.180 * k + f, 0.08), (0.200 * k + f * 0.7, 0.22), (0.225 * k, 0.34), (0.190 * k, 0.45), (0.080, 0.535), (0.055, 0.40), (0.075 * k + f * 0.4, 0.20)]);
        let both = |d: &mut Desk, p: Paint| {
            d.lay(&line, 0.0, p.tilt(-0.30, 0.12));
            d.lay(&dark, 0.008, p.shade(-0.17).tilt(0.48, 0.0));
        };
        match self.chest {
            Chest::Rags | Chest::Shirt | Chest::Apron => {
                let p = cloth(c.cloth);
                both(&mut d, p);
                // An open collar.
                d.lay(&poly(&[(0.02, 0.545), (0.085, 0.53), (0.125, 0.40), (0.075, 0.30), (0.04, 0.42)]), 0.014, skin(shade(c.skin, -0.06)));
                d.lay(&poly(&[(-0.03, 0.555), (0.03, 0.55), (0.055, 0.42), (0.08, 0.28), (0.035, 0.36), (-0.01, 0.47)]), 0.022, p.shade(0.14));
                if self.chest == Chest::Rags {
                    let hem = teeth(&poly(&[(-0.185 * k, -0.15), (0.170 * k, -0.14), (0.155 * k, 0.03), (-0.175 * k, 0.03)]), 0.075, 0.055, 0.0, rng);
                    d.lay(&hem, -0.012, p.shade(-0.10));
                    // Patches with rough stitches.
                    d.on(lay(-0.08 * k, 0.13).turn(0.2), |d| {
                        d.lay(&poly(&[(-0.045, -0.04), (0.045, -0.035), (0.04, 0.045), (-0.04, 0.04)]), 0.014, cloth(shade(c.cloth2, 0.18)));
                    });
                    d.on(lay(0.10 * k, 0.22).turn(-0.3), |d| {
                        d.lay(&poly(&[(-0.028, -0.032), (0.032, -0.028), (0.028, 0.032), (-0.03, 0.028)]), 0.020, cloth(shade(c.leather, 0.12)));
                    });
                }
                if self.chest == Chest::Apron {
                    let a = leather(shade(c.leather, 0.02));
                    d.lay(&poly(&[(-0.10 * k, -0.06), (0.150 * k + f * 0.7, -0.06), (0.185 * k + f, 0.08), (0.19 * k + f * 0.6, 0.22), (0.17 * k, 0.33), (-0.02, 0.34), (-0.06 * k, 0.12)]), 0.026, a);
                    d.lay(&poly(&[(-0.02, 0.33), (0.02, 0.33), (-0.03, 0.54), (-0.065, 0.54)]), 0.030, a.shade(-0.15));
                    d.lay(&poly(&[(0.13 * k, 0.33), (0.165 * k, 0.33), (0.09, 0.53), (0.06, 0.53)]), 0.030, a.shade(-0.15));
                }
            }
            Chest::Bare => {
                let p = skin(c.skin);
                both(&mut d, p);
                let low = p.shade(-0.16);
                d.lay(&poly(&[(-0.05 * k, 0.30), (0.05, 0.27), (0.20 * k, 0.31), (0.21 * k, 0.35), (0.06, 0.315), (-0.05 * k, 0.33)]), 0.012, low);
                for y in [0.04f32, 0.12, 0.20] {
                    d.lay(&poly(&[(-0.02, y), (0.12 * k + f, y - 0.005), (0.125 * k + f, y + 0.014), (-0.02, y + 0.016)]), 0.012, low);
                }
                // War paint, and a strap across.
                for i in 0..3 {
                    d.on(lay(-0.12 * k + 0.055 * i as f32, 0.36).turn(-0.35), |d| {
                        d.lay(&poly(&[(-0.012, -0.10), (0.010, -0.09), (0.016, 0.07), (-0.010, 0.08)]), 0.016, Paint::new(c.scarf));
                    });
                }
                d.lay(&poly(&[(-0.21 * k, 0.44), (-0.15 * k, 0.49), (0.17 * k, 0.06), (0.155 * k, -0.02)]), 0.024, leather(c.leather));
                d.on(lay(0.0, 0.25).turn(0.85), |d| {
                    d.lay(&star(0.055, 0.036, 6), 0.034, metal(c.metal));
                    d.lay(&disc(0.022, 6), 0.042, gem(c.gem));
                });
            }
            Chest::Leather => {
                let p = leather(c.leather);
                both(&mut d, p);
                for (i, y) in [0.02f32, 0.13, 0.24].into_iter().enumerate() {
                    let w = 0.18 * k + 0.012 * i as f32;
                    d.lay(&poly(&[(-w, y - 0.03), (w + f, y - 0.045), (w + f, y + 0.045), (-w, y + 0.055)]), 0.014 + 0.007 * i as f32, p.shade(if i % 2 == 0 { 0.12 } else { 0.03 }).tilt(0.0, 0.25));
                    for x in [-0.12f32, 0.0, 0.12] {
                        d.on(lay(x * k, y), |d| {
                            d.lay(&disc(0.011, 5), 0.024 + 0.007 * i as f32, metal(c.trim));
                        });
                    }
                }
                d.lay(&poly(&[(-0.21 * k, 0.42), (-0.15 * k, 0.49), (0.18 * k, 0.10), (0.165 * k, 0.02)]), 0.040, p.shade(-0.30));
                d.lay(&poly(&[(-0.16 * k, 0.47), (-0.03, 0.56), (0.09, 0.545), (0.20 * k, 0.43), (0.07, 0.42), (-0.06, 0.43)]), 0.046, p.shade(0.20));
            }
            Chest::Mail | Chest::Plate => {
                let m = metal(c.metal);
                both(&mut d, metal(shade(c.metal, -0.30)));
                if self.chest == Chest::Mail {
                    // Rows of small scales, and a tabard over them.
                    for i in 0..7 {
                        let y = 0.44 - 0.075 * i as f32;
                        let w = [0.17, 0.215, 0.215, 0.20, 0.19, 0.18, 0.17][i] * k;
                        let l = teeth(&poly(&[(w + f * 0.5, y), (w + f * 0.5, y + 0.05), (-w, y + 0.05), (-w, y)]), 0.036, 0.022, 0.0, rng);
                        d.lay(&l, 0.012 + 0.003 * (7 - i) as f32, m.shade(if i % 2 == 0 { -0.12 } else { -0.24 }));
                    }
                    let t = cloth(c.cloth);
                    d.lay(&poly(&[(-0.05 * k, -0.06), (0.135 * k + f * 0.6, -0.06), (0.17 * k + f * 0.6, 0.20), (0.18 * k, 0.36), (0.10, 0.52), (-0.02, 0.53), (-0.055 * k, 0.30)]), 0.050, t);
                    d.on(lay(0.075 * k, 0.25).z(0.060), |d| {
                        d.lay(&star(0.062, 0.028, 5), 0.0, metal(c.trim));
                    });
                } else {
                    // Lames over the belly, a breastplate with a ridge, a collar.
                    for i in 0..3 {
                        let y = -0.045 + 0.07 * i as f32;
                        let w = 0.165 * k + 0.008 * i as f32;
                        d.lay(&poly(&[(-w, y - 0.03), (0.05, y - 0.050), (w + f, y - 0.03), (w + f, y + 0.055), (0.05, y + 0.035), (-w, y + 0.055)]), 0.016 + 0.007 * i as f32, m.shade(-0.10 + 0.04 * i as f32).tilt(0.0, 0.35));
                    }
                    d.lay(&poly(&[(-0.21 * k, 0.17), (0.055, 0.11), (0.06, 0.52), (-0.05, 0.545), (-0.19 * k, 0.47), (-0.235 * k, 0.33)]), 0.042, m.shade(0.06).tilt(-0.4, 0.15));
                    d.lay(&poly(&[(0.055, 0.11), (0.21 * k + f * 0.4, 0.18), (0.24 * k, 0.33), (0.19 * k, 0.45), (0.06, 0.52)]), 0.044, m.shade(-0.16).tilt(0.5, 0.05));
                    d.lay(&poly(&[(-0.215 * k, 0.20), (0.055, 0.140), (0.215 * k + f * 0.4, 0.21), (0.210 * k + f * 0.4, 0.175), (0.055, 0.100), (-0.208 * k, 0.165)]), 0.054, metal(c.trim));
                    d.lay(&poly(&[(-0.13 * k, 0.49), (-0.055, 0.585), (0.085, 0.575), (0.15 * k, 0.47), (0.05, 0.43)]), 0.058, m.shade(0.16));
                    d.on(lay(0.058, 0.33).z(0.060), |d| {
                        d.lay(&star(0.060, 0.030, if self.motif == Motif::Flame { 6 } else { 4 }), 0.0, metal(c.trim));
                        d.lay(&disc(0.024, 6), 0.010, gem(c.gem));
                    });
                }
            }
            Chest::Robe | Chest::Gown => {
                let p = cloth(c.cloth);
                both(&mut d, p);
                let t = cloth(c.trim);
                d.lay(&poly(&[(-0.10, 0.54), (-0.04, 0.555), (0.13 * k + f, 0.02), (0.07 * k + f, -0.03)]), 0.018, t);
                d.lay(&poly(&[(0.05, 0.55), (0.10, 0.535), (0.02, 0.26), (-0.10 * k, 0.02), (-0.15 * k, 0.03), (-0.04, 0.28)]), 0.012, t.shade(-0.18));
                d.lay(&poly(&[(-0.172 * k, -0.055), (0.155 * k + f, -0.075), (0.170 * k + f, 0.040), (-0.180 * k, 0.050)]), 0.030, cloth(c.cloth2));
                d.lay(&poly(&[(0.02, -0.075), (0.09, -0.078), (0.095, 0.045), (0.025, 0.048)]), 0.040, metal(c.trim));
                d.on(lay(0.058, -0.015).z(0.050), |d| {
                    d.lay(&star(0.030, 0.020, 4), 0.0, gem(c.gem));
                });
                if self.chest == Chest::Gown {
                    d.lay(&poly(&[(-0.14 * k, 0.47), (0.02, 0.40), (0.18 * k, 0.44), (0.09, 0.545), (-0.06, 0.555)]), 0.026, skin(c.skin));
                    d.lay(&poly(&[(-0.02, 0.44), (0.06, 0.44), (0.02, 0.36)]), 0.036, metal(c.trim));
                }
            }
            Chest::Fur => {
                both(&mut d, skin(c.skin));
                let fur = Paint::fade(shade(c.hair, 0.36), shade(c.hair, 0.02)).of(Stuff::Rough);
                let l = teeth(&poly(&[(-0.20 * k, -0.04), (0.02, -0.06), (0.05, 0.22), (0.04, 0.53), (-0.10, 0.53), (-0.23 * k, 0.45), (-0.24 * k, 0.25)]), 0.050, 0.045, -0.01, rng);
                d.lay(&l, 0.020, fur);
                let l = teeth(&poly(&[(0.13 * k + f, -0.05), (0.19 * k + f, 0.08), (0.225 * k, 0.34), (0.15 * k, 0.48), (0.10, 0.50), (0.11, 0.20)]), 0.050, 0.035, 0.01, rng);
                d.lay(&l, 0.022, fur.shade(-0.2));
                d.lay(&poly(&[(-0.21 * k, 0.42), (-0.16 * k, 0.48), (0.17 * k, 0.10), (0.16 * k, 0.03)]), 0.036, leather(c.leather));
            }
            Chest::Bone => {}
        }
        // Belt.
        if !matches!(self.chest, Chest::Robe | Chest::Gown) {
            let rope = self.chest == Chest::Rags;
            let p = if rope { cloth(hex(0xB9A077)) } else { leather(shade(c.leather, -0.25)) };
            hip.lay(&poly(&[(-0.178 * k, 0.045), (0.165 * k + f * 0.8, 0.03), (0.170 * k + f * 0.8, 0.085), (-0.182 * k, 0.105)]), 0.060, p);
            if rope {
                hip.lay(&poly(&[(0.07, 0.05), (0.10, 0.05), (0.11, -0.09), (0.085, -0.13), (0.075, -0.08)]), 0.066, p.shade(-0.1));
            } else {
                hip.lay(&poly(&[(0.03 + f * 0.4, 0.018), (0.105 + f * 0.4, 0.014), (0.105 + f * 0.4, 0.098), (0.03 + f * 0.4, 0.102)]), 0.070, metal(c.trim));
                hip.lay(&poly(&[(-0.13 * k, -0.045), (-0.055 * k, -0.045), (-0.050 * k, 0.05), (-0.135 * k, 0.05)]), 0.068, leather(shade(c.leather, 0.12)));
            }
        }
        self.skirt(b, rng);
        b.sheet(at::HIP, 0.040, hip);
        b.sheet(at::CHEST, 0.055, d);
    }

    /// Cloth and plates that hang from the belt, in front and behind.
    fn skirt(&self, b: &mut Body, rng: &mut Rng) {
        let c = &self.dyes;
        let k = self.broad;
        let mut front = Desk::new(0.009);
        let mut back = Desk::new(0.009);
        match self.skirt {
            Skirt::None => return,
            Skirt::Strips => {
                let p = cloth(c.cloth);
                front.lay(&poly(&[(-0.065, 0.04), (0.085, 0.04), (0.080, -0.24), (0.035, -0.19), (0.02, -0.34), (-0.02, -0.22), (-0.055, -0.28)]), 0.0, p);
                back.lay(&poly(&[(-0.085, 0.04), (0.06, 0.04), (0.05, -0.25), (0.01, -0.36), (-0.03, -0.24), (-0.075, -0.33)]), 0.0, p.shade(-0.24));
            }
            Skirt::Tassets => {
                let m = metal(c.metal);
                for i in 0..3 {
                    let y = -0.075 * i as f32;
                    let w = 0.092 - 0.008 * i as f32;
                    front.lay(&poly(&[(-w, y + 0.04), (w, y + 0.04), (w * 0.95, y - 0.06), (0.0, y - 0.105), (-w * 0.95, y - 0.06)]), 0.024 - 0.008 * i as f32, m.shade(0.06 - 0.10 * i as f32).tilt(0.0, 0.3));
                    back.lay(&poly(&[(-w * 1.1, y + 0.04), (w, y + 0.04), (w * 0.95, y - 0.06), (0.0, y - 0.105), (-w * 1.05, y - 0.06)]), 0.024 - 0.008 * i as f32, m.shade(-0.20 - 0.08 * i as f32).tilt(0.0, 0.3));
                }
                front.lay(&poly(&[(-0.05, 0.02), (0.055, 0.02), (0.05, -0.30), (0.0, -0.38), (-0.045, -0.31)]), -0.012, cloth(c.cloth));
            }
            Skirt::Coat | Skirt::Robe => {
                // Folded like a fan: every fold hangs from the belt by itself and covers a part of its neighbour.
                let robe = self.skirt == Skirt::Robe;
                let long = if robe { 0.87 } else { 0.52 };
                let p = cloth(c.cloth);
                for i in 0..at::GORES {
                    // A coat is open in front.
                    if !robe && i + 1 == at::GORES {
                        break;
                    }
                    let mid = (i as f32 - 2.0).abs();
                    let (top, hem) = (0.080 * k, (if robe { 0.170 } else { 0.125 }) * k);
                    let down = long * (1.0 + 0.03 * rng.signed());
                    let p = p.shade([-0.14, 0.05, -0.05, 0.08, -0.02][i]);
                    let mut d = Desk::new(0.009);
                    d.lay(&poly(&[(-top, 0.08), (-hem, -down * 0.95), (-hem * 0.35, -down), (hem * 0.35, -down * 0.965), (hem, -down * 0.985), (top, 0.08)]), 0.0, p.tilt(-0.35, 0.05));
                    d.lay(&poly(&[(top * 0.25, 0.05), (hem * 0.15, -down * 0.93), (hem, -down * 0.95), (top, 0.05)]), 0.006, p.shade(-0.16).tilt(0.45, 0.0));
                    let t = teeth(&poly(&[(-hem * 0.985, -down * 0.89), (-hem * 1.01, -down * 0.955), (hem * 1.01, -down * 0.985), (hem * 0.985, -down * 0.91)]), 0.07, 0.016, 0.0, rng);
                    d.lay(&t, 0.012, cloth(c.trim));
                    b.sheet(at::GORE + i, if robe { 0.096 } else { 0.074 } - 0.010 * mid, d);
                }
                return;
            }
        }
        // The front one lies on the thigh, the other one behind both legs.
        b.sheet(at::BACK_FLAP, -0.02, back);
        b.sheet(at::FLAP, 0.070, front);
    }

    fn arms(&self, b: &mut Body, rng: &mut Rng) {
        let c = &self.dyes;
        let k = lerp(1.0, self.broad, 0.8);
        if self.sleeves == Sleeves::Bone {
            let p = bone();
            for (far, arm, fore, hand) in [(true, at::FAR_ARM, at::FAR_FORE, at::FAR_HAND), (false, at::ARM, at::FORE, at::HAND)] {
                let mut d = [Desk::new(0.007), Desk::new(0.007), Desk::new(0.007)];
                shaft(&mut d[0], UPPER, 0.042, p);
                shaft(&mut d[1], FORE, 0.036, p);
                d[2].lay(&poly(&[(-0.03, 0.02), (0.03, 0.02), (0.045, -0.04), (0.055, -0.10), (0.02, -0.075), (0.012, -0.12), (-0.010, -0.075), (-0.025, -0.11), (-0.04, -0.04)]), 0.0, p);
                for (d, (j, z)) in d.into_iter().zip([(arm, 0.13), (fore, 0.145), (hand, 0.190)]) {
                    if far { b.far(j, z - 0.30, d.done()) } else { b.sheet(j, z, d) }
                }
            }
            return;
        }
        let own = skin(c.skin);
        let sleeve = match self.chest {
            Chest::Bare | Chest::Fur | Chest::Gown => own,
            Chest::Leather | Chest::Apron => cloth(shade(c.cloth, -0.05)),
            Chest::Mail | Chest::Plate => metal(shade(c.metal, -0.26)),
            _ => cloth(c.cloth),
        };
        let mut upper = Desk::new(0.009);
        let l = limb(UPPER, 0.170 * k, 0.142 * k, 0.108 * k);
        upper.lay(&l, 0.0, if self.chest == Chest::Rags { own } else { sleeve }.tilt(-0.3, 0.1));
        upper.lay(&poly(&[(0.02 * k, 0.05), (0.080 * k, 0.03), (0.075 * k, -0.10), (0.056 * k, -0.30), (0.0, -0.30), (0.030 * k, -0.12)]), 0.007, if self.chest == Chest::Rags { own } else { sleeve }.shade(-0.17).tilt(0.45, 0.0));
        if self.chest == Chest::Rags || self.chest == Chest::Shirt {
            let l = teeth(&poly(&[(-0.095 * k, -0.17), (0.092 * k, -0.15), (0.092 * k, 0.05), (0.0, 0.09), (-0.095 * k, 0.05)]), 0.05, 0.035, 0.0, rng);
            upper.lay(&l, 0.013, sleeve);
        }
        let mut fore = Desk::new(0.009);
        let l = limb(FORE, 0.112 * k, 0.122 * k, 0.076 * k);
        let base = if matches!(self.sleeves, Sleeves::Bare | Sleeves::Wraps | Sleeves::Bracer) { own } else { sleeve };
        fore.lay(&l, 0.0, base.tilt(-0.3, 0.1));
        fore.lay(&poly(&[(0.015 * k, 0.03), (0.052 * k, 0.02), (0.063 * k, -0.09), (0.040 * k, -0.27), (0.0, -0.27), (0.025 * k, -0.10)]), 0.006, base.shade(-0.17).tilt(0.45, 0.0));
        match self.sleeves {
            Sleeves::Wraps => {
                for (i, y) in [-0.09f32, -0.15, -0.21, -0.26].into_iter().enumerate() {
                    fore.on(lay(0.0, y).turn(if i % 2 == 0 { 0.25 } else { -0.2 }), |d| {
                        let w = 0.058 * k;
                        d.lay(&poly(&[(-w, -0.022), (w, -0.022), (w, 0.022), (-w, 0.022)]), 0.013 + 0.004 * (i % 2) as f32, cloth(mix_rgb(c.cloth, [0.8, 0.75, 0.66], 0.5)));
                    });
                }
            }
            Sleeves::Bracer => {
                let p = leather(c.leather);
                fore.lay(&poly(&[(-0.066 * k, -0.06), (0.070 * k, -0.045), (0.052 * k, -0.265), (-0.048 * k, -0.265)]), 0.014, p);
                for y in [-0.10f32, -0.20] {
                    fore.lay(&poly(&[(-0.066 * k, y - 0.014), (0.068 * k, y - 0.012), (0.066 * k, y + 0.014), (-0.066 * k, y + 0.012)]), 0.022, p.shade(-0.25));
                    fore.on(lay(0.012, y), |d| {
                        d.lay(&disc(0.013, 5), 0.030, metal(c.trim));
                    });
                }
            }
            Sleeves::Gauntlet => {
                let m = metal(c.metal);
                fore.lay(&poly(&[(-0.080 * k, 0.0), (0.075 * k, 0.03), (0.078 * k, -0.10), (0.050 * k, -0.275), (-0.048 * k, -0.275), (-0.072 * k, -0.10)]), 0.016, m.tilt(-0.35, 0.1));
                fore.lay(&poly(&[(0.02 * k, 0.03), (0.075 * k, 0.03), (0.078 * k, -0.10), (0.050 * k, -0.275), (0.01 * k, -0.275), (0.034 * k, -0.10)]), 0.023, m.shade(-0.2).tilt(0.5, 0.0));
                fore.lay(&poly(&[(-0.078 * k, -0.02), (0.078 * k, 0.012), (0.080 * k, -0.030), (-0.076 * k, -0.060)]), 0.031, metal(c.trim));
                // A blade that stands away from the elbow.
                fore.on(lay(-0.055 * k, -0.02).turn(2.3), |d| blade(d, 0.15, 0.07, 0.012, m.shade(0.1)));
            }
            Sleeves::Wide => {
                fore.lay(&poly(&[(-0.075 * k, 0.03), (0.070 * k, 0.03), (0.105, -0.20), (0.085, -0.255), (-0.02, -0.30), (-0.13, -0.40), (-0.155, -0.30)]), 0.014, sleeve);
                fore.lay(&poly(&[(0.105, -0.20), (0.085, -0.255), (-0.02, -0.30), (-0.13, -0.40), (-0.155, -0.345), (-0.035, -0.245), (0.080, -0.195)]), 0.022, cloth(c.trim));
            }
            _ => {}
        }
        let mut hand = Desk::new(0.007);
        let p = if self.sleeves == Sleeves::Gauntlet { metal(shade(c.metal, -0.12)) } else if self.sleeves == Sleeves::Bracer { leather(shade(c.leather, -0.12)) } else { own };
        hand.lay(&poly(&[(-0.042, 0.018), (0.042, 0.018), (0.062, -0.030), (0.052, -0.095), (0.012, -0.112), (-0.042, -0.100), (-0.055, -0.045)]), 0.0, p);
        hand.lay(&poly(&[(0.020, -0.040), (0.066, -0.034), (0.052, -0.098), (0.010, -0.114), (-0.006, -0.075)]), 0.008, p.shade(-0.12));

        for ((far, near), (z, m)) in [((at::FAR_ARM, at::ARM), (0.130, upper.done())), ((at::FAR_FORE, at::FORE), (0.150, fore.done())), ((at::FAR_HAND, at::HAND), (0.195, hand.done()))] {
            b.far(far, z - 0.32, Arc::clone(&m));
            b.add(near, z, m);
        }
        self.pads(b, rng);
    }

    fn pads(&self, b: &mut Body, rng: &mut Rng) {
        let c = &self.dyes;
        let k = lerp(1.0, self.broad, 0.8);
        let mut d = Desk::new(0.009);
        match self.pads {
            Pads::None => return,
            Pads::Leather => {
                for i in 0..2 {
                    let s = 1.0 - 0.18 * i as f32;
                    d.lay(&poly(&[(-0.115 * k * s, -0.045 - 0.065 * i as f32), (0.105 * k * s, -0.035 - 0.065 * i as f32), (0.115 * k * s, 0.02), (0.05 * k, 0.085), (-0.06 * k, 0.085), (-0.125 * k * s, 0.015)]), 0.012 * (1 - i) as f32, leather(shade(c.leather, 0.14 - 0.16 * i as f32)));
                }
            }
            Pads::Plate | Pads::Great => {
                let great = self.pads == Pads::Great;
                let g = if great { 1.32 } else { 1.0 };
                let m = metal(c.metal);
                for i in 0..3 {
                    let y = -0.050 * i as f32;
                    let w = (0.135 - 0.018 * i as f32) * k * g;
                    d.lay(&poly(&[(-w, y - 0.035), (0.0, y - 0.075), (w, y - 0.030), (w * 0.95, y + 0.045 * g), (w * 0.40, y + 0.110 * g), (-w * 0.45, y + 0.112 * g), (-w * 1.02, y + 0.040 * g)]), 0.030 - 0.012 * i as f32, m.shade(0.12 - 0.13 * i as f32).tilt(-0.1, 0.35));
                }
                let w = 0.135 * k * g;
                d.lay(&poly(&[(-w, -0.035), (0.0, -0.075), (w, -0.030), (w, -0.006), (0.0, -0.050), (-w, -0.010)]), 0.040, metal(c.trim));
                let n = if great { 3 } else { 1 };
                for i in 0..n {
                    let t = if n == 1 { 0.0 } else { i as f32 - 1.0 };
                    ornament(&mut d, self.motif, vec2(-0.02 + 0.055 * t * k * g, 0.080 * g - 0.03 * t.abs()), 1.75 - 0.42 * t, 0.72 * g * (1.0 - 0.18 * t.abs()), 0.020, c);
                }
            }
            Pads::Fur => {
                for i in 0..3 {
                    let s = 1.0 - 0.2 * i as f32;
                    let l = teeth(&poly(&[(-0.15 * k * s, -0.05), (0.13 * k * s, -0.045), (0.14 * k * s, 0.03), (0.05, 0.10 * s), (-0.07, 0.105 * s), (-0.155 * k * s, 0.03)]), 0.045, 0.045, 0.0, rng);
                    d.lay(&l, 0.012 * i as f32, Paint::fade(shade(c.hair, 0.18 + 0.12 * i as f32), shade(c.hair, 0.02)).of(Stuff::Rough));
                }
            }
            Pads::Feather => {
                for i in 0..7 {
                    let a = 2.6 + 0.33 * i as f32;
                    d.on(lay(0.0, 0.03).turn(a).z(0.006 * (i % 3) as f32), |d| {
                        d.lay(&poly(&[(0.0, -0.022), (0.14 * k, -0.026), (0.20 * k, 0.0), (0.14 * k, 0.026), (0.0, 0.022)]), 0.0, cloth(shade(c.cloth, if i % 2 == 0 { 0.16 } else { -0.08 })));
                    });
                }
                d.lay(&disc(0.05, 7), 0.030, metal(c.trim));
            }
        }
        let m = d.done();
        b.far(at::FAR_PAD, -0.115, Arc::clone(&m));
        b.add(at::PAD, 0.215, m);
    }

    fn head(&self, b: &mut Body, rng: &mut Rng) {
        let c = &self.dyes;
        let mut d = Desk::new(0.008);
        let (own, dark) = (skin(c.skin), Paint::new([0.045, 0.035, 0.05]));
        if self.head == Head::Bone {
            let p = bone();
            d.lay(&poly(&[(-0.02, -0.02), (0.025, -0.02), (0.03, 0.10), (-0.02, 0.10)]), -0.02, p.shade(-0.3));
            d.lay(&poly(&[(-0.10, 0.13), (-0.125, 0.23), (-0.07, 0.325), (0.04, 0.345), (0.115, 0.29), (0.125, 0.215), (0.13, 0.15), (0.10, 0.12), (0.0, 0.11)]), 0.0, p);
            d.lay(&poly(&[(0.035, 0.115), (0.125, 0.125), (0.115, 0.05), (0.045, 0.055), (0.0, 0.09)]), -0.006, p.shade(-0.14));
            d.lay(&poly(&[(0.045, 0.185), (0.105, 0.18), (0.112, 0.235), (0.055, 0.25)]), 0.010, dark);
            d.lay(&poly(&[(0.065, 0.20), (0.095, 0.198), (0.09, 0.22)]), 0.016, gem(c.gem));
            for i in 0..4 {
                let x = 0.05 + 0.02 * i as f32;
                d.lay(&poly(&[(x, 0.122), (x + 0.012, 0.122), (x + 0.010, 0.095), (x + 0.002, 0.095)]), 0.012, dark);
            }
            b.sheet(at::HEAD, 0.080, d);
            return;
        }
        // Neck, skull, and the side of the face that turns away from the light.
        d.lay(&poly(&[(-0.060, -0.05), (0.065, -0.05), (0.060, 0.11), (-0.055, 0.13)]), -0.030, own.shade(-0.22));
        d.lay(&poly(&[(-0.095, 0.13), (-0.115, 0.22), (-0.07, 0.315), (0.04, 0.335), (0.108, 0.285), (0.118, 0.225), (0.158, 0.175), (0.125, 0.155), (0.128, 0.115), (0.108, 0.062), (0.03, 0.045), (-0.04, 0.075)]), 0.0, own);
        d.lay(&poly(&[(0.045, 0.23), (0.118, 0.228), (0.158, 0.175), (0.125, 0.155), (0.128, 0.115), (0.108, 0.062), (0.06, 0.053), (0.075, 0.14)]), 0.005, own.shade(-0.14).tilt(0.5, 0.0));
        // The shadow of the brow, with an eye in it.
        d.lay(&poly(&[(0.035, 0.205), (0.120, 0.200), (0.122, 0.228), (0.03, 0.240)]), 0.010, own.shade(-0.55));
        d.lay(&poly(&[(0.068, 0.205), (0.102, 0.203), (0.100, 0.217), (0.070, 0.220)]), 0.014, Paint::new([0.93, 0.92, 0.88]));
        let hair = Paint { edge: shade(c.hair, 0.42), ..Paint::fade(shade(c.hair, 0.14), shade(c.hair, -0.10)) };
        match self.beard {
            Beard::None => {}
            Beard::Stubble => {
                d.lay(&poly(&[(0.0, 0.13), (0.05, 0.115), (0.125, 0.125), (0.108, 0.058), (0.03, 0.041), (-0.02, 0.07)]), 0.012, Paint::new(mix_rgb(c.skin, c.hair, 0.45)));
            }
            Beard::Full => {
                let l = teeth(&poly(&[(-0.03, 0.16), (0.045, 0.145), (0.138, 0.140), (0.135, 0.03), (0.06, -0.035), (-0.02, 0.03)]), 0.035, 0.022, 0.0, rng);
                d.lay(&l, 0.016, hair);
            }
            Beard::Long => {
                d.lay(&poly(&[(-0.04, 0.165), (0.045, 0.145), (0.140, 0.140), (0.150, 0.02), (0.125, -0.10), (0.095, -0.05), (0.075, -0.21), (0.045, -0.07), (0.01, -0.13), (-0.01, 0.0)]), 0.022, hair);
                d.lay(&poly(&[(0.05, 0.12), (0.125, 0.115), (0.110, -0.02), (0.080, -0.14), (0.065, 0.0)]), 0.030, hair.shade(0.14));
            }
        }
        if self.mask {
            d.lay(&poly(&[(-0.05, 0.195), (0.05, 0.185), (0.150, 0.180), (0.140, 0.05), (0.05, 0.0), (-0.03, 0.04)]), 0.024, cloth(shade(c.cloth2, -0.2)));
        }
        match self.head {
            Head::Bald => {}
            Head::Hair | Head::Long | Head::Braid => {
                let l = poly(&[(-0.10, 0.10), (-0.155, 0.16), (-0.125, 0.19), (-0.175, 0.26), (-0.125, 0.265), (-0.140, 0.345), (-0.075, 0.325), (-0.035, 0.395), (0.01, 0.345), (0.075, 0.385), (0.085, 0.330), (0.150, 0.315), (0.115, 0.270), (0.075, 0.262), (0.045, 0.285), (0.0, 0.245), (-0.02, 0.17), (-0.055, 0.13)]);
                d.lay(&l, 0.020, hair);
                d.lay(&poly(&[(-0.06, 0.305), (0.02, 0.335), (0.09, 0.300), (0.03, 0.300), (-0.02, 0.265)]), 0.028, hair.shade(0.16));
                if self.head == Head::Braid {
                    for i in 0..5 {
                        let k = 1.0 - 0.12 * i as f32;
                        d.on(lay(-0.115 - 0.012 * i as f32, 0.12 - 0.066 * i as f32).turn(-0.15).z(0.014 + 0.003 * (i % 2) as f32), |d| {
                            d.lay(&poly(&[(0.0, 0.045), (0.036 * k, 0.0), (0.0, -0.045), (-0.036 * k, 0.0)]), 0.0, hair.shade(if i % 2 == 0 { 0.10 } else { -0.05 }));
                        });
                    }
                }
            }
            Head::Crest => {
                for i in 0..7 {
                    let a = 2.45 - 0.30 * i as f32;
                    d.on(lay(-0.01, 0.20).turn(a).z(0.018 + 0.003 * (i % 2) as f32), |d| {
                        d.lay(&poly(&[(0.08, -0.030), (0.26, 0.0), (0.08, 0.030)]), 0.0, Paint { edge: shade(c.scarf, 0.4), ..Paint::new(if i % 2 == 0 { c.scarf } else { shade(c.scarf, -0.2) }) });
                    });
                }
            }
            Head::Hood | Head::Shade => {
                let p = cloth(c.cloth);
                if self.head == Head::Shade {
                    d.lay(&poly(&[(-0.04, 0.03), (0.150, 0.04), (0.165, 0.17), (0.125, 0.30), (0.0, 0.30)]), 0.026, dark);
                    for x in [0.055f32, 0.105] {
                        d.lay(&poly(&[(x, 0.195), (x + 0.032, 0.207), (x + 0.030, 0.222), (x - 0.002, 0.216)]), 0.032, gem(c.gem));
                    }
                } else {
                    d.lay(&poly(&[(-0.02, 0.04), (0.030, 0.050), (0.045, 0.185), (0.128, 0.198), (0.138, 0.300), (0.0, 0.320)]), 0.026, dark);
                    d.lay(&poly(&[(0.070, 0.210), (0.106, 0.214), (0.104, 0.226), (0.068, 0.222)]), 0.032, Paint::new(shade(c.skin, 0.55)).glow(0.25));
                }
                // Its opening, the side, and the tip that hangs over.
                d.lay(&poly(&[(-0.150, -0.02), (-0.165, 0.16), (-0.215, 0.30), (-0.130, 0.355), (-0.02, 0.415), (0.10, 0.375), (0.175, 0.275), (0.105, 0.300), (0.030, 0.270), (0.005, 0.160), (0.035, 0.030), (0.010, -0.050)]), 0.036, p);
                d.lay(&poly(&[(-0.090, 0.0), (-0.090, 0.17), (-0.110, 0.300), (-0.01, 0.370), (0.09, 0.350), (0.0, 0.300), (-0.030, 0.160), (-0.010, 0.02)]), 0.044, p.shade(0.12).tilt(-0.4, 0.1));
                d.lay(&poly(&[(-0.200, -0.075), (-0.150, 0.030), (0.0, 0.0), (0.110, 0.020), (0.170, -0.060), (0.06, -0.120), (-0.06, -0.125)]), 0.050, p.shade(-0.10));
            }
            Head::Cap => {
                let m = metal(c.metal);
                d.lay(&poly(&[(-0.125, 0.215), (-0.115, 0.30), (-0.04, 0.375), (0.045, 0.375), (0.115, 0.310), (0.132, 0.230), (0.0, 0.240)]), 0.022, m);
                d.lay(&poly(&[(-0.132, 0.205), (0.0, 0.228), (0.142, 0.218), (0.140, 0.250), (0.0, 0.262), (-0.130, 0.240)]), 0.030, metal(c.trim));
                d.lay(&poly(&[(0.100, 0.235), (0.128, 0.235), (0.150, 0.140), (0.128, 0.140)]), 0.032, m.shade(-0.1));
            }
            Head::Kettle => {
                let m = metal(c.metal);
                d.lay(&poly(&[(-0.105, 0.245), (-0.085, 0.340), (0.0, 0.395), (0.085, 0.345), (0.110, 0.245)]), 0.022, m);
                d.lay(&poly(&[(-0.205, 0.195), (0.0, 0.232), (0.215, 0.200), (0.125, 0.268), (-0.115, 0.268)]), 0.030, m.shade(-0.15));
            }
            Head::Helm | Head::Visor | Head::Horned => {
                let m = metal(c.metal);
                // The dome, the cheek with its slit, and a ridge.
                d.lay(&poly(&[(-0.130, 0.06), (-0.150, 0.22), (-0.100, 0.335), (0.0, 0.395), (0.085, 0.365), (0.145, 0.270), (0.150, 0.165), (0.125, 0.030), (0.02, 0.0), (-0.07, 0.01)]), 0.022, m.shade(-0.05).tilt(-0.35, 0.2));
                d.lay(&poly(&[(0.02, 0.0), (0.125, 0.030), (0.160, 0.165), (0.150, 0.270), (0.085, 0.365), (0.05, 0.250), (0.060, 0.120)]), 0.030, m.shade(-0.22).tilt(0.5, 0.0));
                if self.head == Head::Visor {
                    d.lay(&poly(&[(0.0, 0.240), (0.095, 0.250), (0.225, 0.150), (0.140, 0.060), (0.03, 0.050), (-0.005, 0.140)]), 0.040, m.shade(0.10).tilt(0.2, 0.3));
                    d.lay(&poly(&[(0.045, 0.190), (0.165, 0.178), (0.150, 0.200), (0.050, 0.212)]), 0.048, dark);
                    d.lay(&poly(&[(0.075, 0.190), (0.120, 0.186), (0.116, 0.196), (0.078, 0.200)]), 0.052, gem(c.gem));
                    for x in [0.06f32, 0.09, 0.12] {
                        d.lay(&poly(&[(x, 0.085), (x + 0.012, 0.085), (x + 0.016, 0.135), (x + 0.004, 0.135)]), 0.048, dark);
                    }
                } else {
                    d.lay(&poly(&[(0.030, 0.190), (0.158, 0.180), (0.156, 0.215), (0.025, 0.228)]), 0.036, dark);
                    d.lay(&poly(&[(0.105, 0.195), (0.130, 0.190), (0.120, 0.045), (0.098, 0.045)]), 0.036, dark);
                    d.lay(&poly(&[(0.060, 0.198), (0.112, 0.194), (0.108, 0.208), (0.062, 0.213)]), 0.042, gem(c.gem));
                }
                d.lay(&poly(&[(-0.152, 0.215), (0.01, 0.250), (0.160, 0.232), (0.156, 0.258), (0.01, 0.280), (-0.146, 0.244)]), 0.046, metal(c.trim));
                if self.head == Head::Horned {
                    let bone = Paint { edge: [1.0, 0.98, 0.93], ..Paint::fade(hex(0xEADFC6), hex(0xA8936F)) };
                    d.on(lay(-0.035, 0.290).turn(1.05).z(0.054), |d| {
                        d.lay(&horn(0.30, 0.085, 1.0), 0.0, bone);
                        d.lay(&poly(&[(-0.02, -0.052), (0.03, -0.048), (0.03, 0.048), (-0.02, 0.052)]), 0.008, metal(c.trim));
                    });
                    d.on(lay(0.080, 0.320).turn(0.95).z(0.012), |d| {
                        d.lay(&horn(0.27, 0.075, 1.0), 0.0, bone.shade(-0.18));
                    });
                } else {
                    // A crest of blades, or whatever belongs to this armour.
                    match self.motif {
                        Motif::Wing | Motif::Horn => ornament(&mut d, self.motif, vec2(-0.05, 0.255), 2.35, 1.0, 0.054, c),
                        Motif::Flame => {
                            for i in 0..5 {
                                d.on(lay(-0.01, 0.21).turn(2.5 - 0.42 * i as f32).z(0.012 + 0.002 * i as f32), |d| {
                                    d.lay(&poly(&[(0.10, -0.040), (0.23, -0.02), (0.30, 0.02), (0.19, 0.035), (0.10, 0.045)]), 0.0, Paint { edge: shade(c.scarf, 0.45), ..Paint::new(shade(c.scarf, 0.06 * i as f32)) });
                                });
                            }
                        }
                        _ => {
                            for i in 0..4 {
                                d.on(lay(-0.02, 0.20).turn(2.35 - 0.42 * i as f32).z(0.014), |d| {
                                    d.on(lay(0.12, 0.0), |d| blade(d, 0.17, 0.09, 0.0, m.shade(0.14)));
                                });
                            }
                        }
                    }
                }
            }
            Head::Skull => {
                // The skull of a beast over his own, with its horns.
                let p = Paint { edge: [1.0, 0.98, 0.93], ..Paint::fade(hex(0xEFE6D0), hex(0xBFAE8C)) };
                let l = teeth(&poly(&[(-0.17, 0.03), (-0.17, 0.25), (-0.04, 0.33), (0.0, 0.18), (-0.03, 0.02)]), 0.045, 0.035, 0.0, rng);
                d.lay(&l, 0.018, Paint::fade(shade(c.hair, 0.2), shade(c.hair, -0.1)).of(Stuff::Rough));
                d.lay(&poly(&[(-0.13, 0.235), (-0.09, 0.345), (0.02, 0.385), (0.12, 0.345), (0.235, 0.255), (0.245, 0.215), (0.16, 0.225), (0.06, 0.240), (-0.03, 0.215)]), 0.030, p);
                d.lay(&poly(&[(0.05, 0.285), (0.11, 0.275), (0.105, 0.310), (0.06, 0.318)]), 0.040, dark);
                d.lay(&poly(&[(0.10, 0.228), (0.115, 0.185), (0.132, 0.226), (0.155, 0.190), (0.168, 0.224), (0.195, 0.190), (0.205, 0.220), (0.228, 0.186), (0.243, 0.218)]), 0.034, p);
                for (x, a, z, k) in [(-0.05f32, 1.35f32, 0.044, 1.0f32), (0.03, 1.15, 0.022, 0.9)] {
                    d.on(lay(x, 0.335).turn(a).size(k).z(z), |d| {
                        d.lay(&horn(0.34, 0.080, 1.25), 0.0, p.shade(-0.25));
                    });
                }
            }
            Head::Hat => {
                let p = cloth(c.cloth);
                d.lay(&poly(&[(-0.135, 0.250), (-0.155, 0.420), (-0.265, 0.560), (-0.335, 0.560), (-0.235, 0.665), (-0.075, 0.560), (0.060, 0.400), (0.125, 0.255)]), 0.026, p);
                d.lay(&poly(&[(-0.02, 0.255), (-0.075, 0.420), (-0.170, 0.560), (-0.235, 0.665), (-0.075, 0.560), (0.060, 0.400), (0.125, 0.255)]), 0.034, p.shade(-0.18).tilt(0.4, 0.0));
                let l = teeth(&poly(&[(-0.310, 0.200), (-0.12, 0.215), (0.12, 0.195), (0.330, 0.165), (0.150, 0.275), (-0.140, 0.290)]), 0.075, 0.022, 0.0, rng);
                d.lay(&l, 0.044, p.shade(0.08));
                d.lay(&poly(&[(-0.142, 0.280), (0.135, 0.262), (0.115, 0.310), (-0.146, 0.330)]), 0.052, leather(c.leather));
                d.on(lay(0.045, 0.292).z(0.060), |d| {
                    d.lay(&star(0.032, 0.018, 4), 0.0, gem(c.gem));
                });
            }
            Head::Straw => {
                let p = Paint { edge: hex(0xF6E2A8), ..Paint::fade(hex(0xDDBB6A), hex(0xB98F45)) }.of(Stuff::Strips);
                d.lay(&poly(&[(-0.110, 0.255), (-0.070, 0.365), (0.055, 0.365), (0.105, 0.255)]), 0.026, p);
                let l = teeth(&poly(&[(-0.270, 0.190), (0.0, 0.235), (0.290, 0.185), (0.120, 0.285), (-0.120, 0.285)]), 0.05, 0.020, 0.0, rng);
                d.lay(&l, 0.036, p.shade(0.08));
                d.lay(&poly(&[(-0.112, 0.275), (0.110, 0.275), (0.098, 0.302), (-0.100, 0.302)]), 0.044, cloth(c.scarf));
            }
            Head::Scarf => {
                let p = cloth(c.scarf);
                d.lay(&poly(&[(-0.130, 0.060), (-0.155, 0.220), (-0.095, 0.335), (0.03, 0.365), (0.115, 0.310), (0.110, 0.268), (0.040, 0.265), (0.005, 0.150), (0.030, 0.050), (-0.03, 0.02)]), 0.026, p);
                d.lay(&poly(&[(-0.05, 0.09), (-0.07, 0.24), (0.0, 0.33), (0.10, 0.31), (0.02, 0.27), (-0.02, 0.15)]), 0.034, p.shade(0.12));
                d.lay(&poly(&[(0.02, 0.045), (0.09, 0.030), (0.12, -0.075), (0.06, -0.02), (0.02, -0.10)]), 0.040, p.shade(-0.1));
            }
            Head::Crown => {
                let l = poly(&[(-0.10, 0.10), (-0.145, 0.05), (-0.185, 0.02), (-0.165, 0.18), (-0.135, 0.29), (-0.055, 0.350), (0.05, 0.350), (0.118, 0.295), (0.07, 0.275), (0.02, 0.265), (-0.01, 0.17), (-0.03, 0.02), (-0.09, -0.12), (-0.16, -0.16)]);
                d.lay(&l, 0.020, hair);
                d.lay(&poly(&[(-0.125, 0.285), (-0.145, 0.405), (-0.085, 0.345), (-0.045, 0.440), (0.0, 0.350), (0.055, 0.435), (0.075, 0.345), (0.130, 0.385), (0.112, 0.275), (0.0, 0.300)]), 0.030, metal(c.trim));
                d.on(lay(0.02, 0.325).z(0.040), |d| {
                    d.lay(&disc(0.016, 5), 0.0, gem(c.gem));
                });
            }
            Head::Bone => {}
        }
        b.sheet(at::HEAD, 0.080, d);
    }

    /// Capes, scarves and long hair.
    fn flying(&self, s: &mut Suit, rng: &mut Rng) {
        let c = &self.dyes;
        // A strip from x = 0 to 1, one wide; its end is torn, and folds run along it.
        let mut banner = |p: Paint, trim: Option<Paint>, torn: f32, folds: usize, edge: f32| {
            let mut d = Desk::new(edge);
            let n = 5 + (torn * 4.0) as usize;
            let mut l = poly(&[(0.0, -0.5), (0.45, -0.5)]);
            l.extend((0..=n).map(|i| {
                let t = i as f32 / n as f32;
                vec2(if i % 2 == 0 { 1.0 - 0.06 * rng.unit() } else { 1.0 - torn * rng.range(0.10, 0.34) }, lerp(-0.5, 0.5, t))
            }));
            l.extend(poly(&[(0.45, 0.5), (0.0, 0.5)]));
            d.lay(&l, 0.0, p);
            if let Some(t) = trim {
                d.lay(&poly(&[(0.0, -0.5), (0.80, -0.5), (0.80, -0.42), (0.0, -0.42)]), 0.010, t);
                d.lay(&poly(&[(0.0, 0.42), (0.80, 0.42), (0.80, 0.5), (0.0, 0.5)]), 0.010, t);
            }
            for i in 0..folds {
                let y = lerp(-0.34, 0.34, (i as f32 + 0.5) / folds as f32) + 0.05 * rng.signed();
                let to = rng.range(0.62, 0.88);
                d.lay(&poly(&[(0.02, y - 0.035), (to * 0.6, y - 0.055), (to, y), (to * 0.6, y + 0.055), (0.02, y + 0.035)]), 0.008, p.shade(if i % 2 == 0 { -0.20 } else { 0.10 }));
            }
            d.done()
        };
        let mut put = |model, joint, at: Vec2, long: f32, wide: [f32; 3], z: f32, points: usize, heavy: f32| s.flying.push(Flying { joint, at, model, long, wide, z, points, heavy });
        let k = self.broad;
        match self.cape {
            Cape::None => {}
            Cape::Short => put(banner(cloth(c.cloth2), None, 0.4, 3, 0.035), at::CHEST, vec2(-0.11, 0.47), 0.72, [0.24 * k, 0.40 * k, 0.50 * k], -0.045, 7, 0.8),
            Cape::Long => put(banner(cloth(c.cloth), Some(cloth(c.trim)), 0.25, 4, 0.030), at::CHEST, vec2(-0.12, 0.48), 1.22, [0.26 * k, 0.52 * k, 0.72 * k], -0.045, 9, 1.0),
            Cape::Torn => put(banner(cloth(c.cloth2), None, 1.0, 5, 0.030), at::CHEST, vec2(-0.12, 0.48), 1.15, [0.26 * k, 0.50 * k, 0.66 * k], -0.045, 9, 0.9),
            Cape::Fur => {
                let fur = Paint::fade(shade(c.hair, 0.30), shade(c.hair, 0.05)).of(Stuff::Rough);
                put(banner(fur, None, 0.8, 5, 0.035), at::CHEST, vec2(-0.12, 0.48), 0.98, [0.34 * k, 0.50 * k, 0.56 * k], -0.045, 7, 1.3);
            }
            Cape::Feather => put(banner(cloth(shade(c.cloth, -0.25)), None, 1.0, 7, 0.028), at::CHEST, vec2(-0.12, 0.48), 1.05, [0.28 * k, 0.56 * k, 0.60 * k], -0.045, 8, 0.8),
        }
        if self.scarf {
            let p = Paint { edge: shade(c.scarf, 0.38), ..Paint::fade(shade(c.scarf, 0.06), shade(c.scarf, -0.12)) }.of(Stuff::Cloth);
            put(banner(p, None, 0.9, 1, 0.07), at::CHEST, vec2(-0.09, 0.53), 1.02, [0.10, 0.17, 0.20], -0.030, 10, 0.55);
            put(banner(p.shade(-0.14), None, 0.7, 1, 0.07), at::CHEST, vec2(-0.08, 0.51), 0.78, [0.09, 0.14, 0.15], -0.038, 8, 0.65);
            // The part around his neck.
            let mut d = Desk::new(0.009);
            d.lay(&poly(&[(-0.140, 0.475), (-0.120, 0.560), (-0.03, 0.605), (0.085, 0.590), (0.150, 0.515), (0.120, 0.450), (0.03, 0.425), (-0.07, 0.430)]), 0.0, p);
            d.lay(&poly(&[(-0.125, 0.505), (0.02, 0.475), (0.145, 0.525), (0.110, 0.470), (0.02, 0.440), (-0.08, 0.450)]), 0.010, p.shade(-0.22));
            d.lay(&poly(&[(-0.110, 0.560), (0.01, 0.535), (0.115, 0.575), (0.06, 0.598), (-0.03, 0.605)]), 0.010, p.shade(0.10));
            s.body.sheet(at::CHEST, 0.112, d);
        }
        if self.head == Head::Long {
            let p = Paint { edge: shade(c.hair, 0.4), ..Paint::new(c.hair) };
            put(banner(p, None, 0.9, 3, 0.05), at::HEAD, vec2(-0.09, 0.20), 0.62, [0.17, 0.21, 0.14], 0.050, 7, 0.7);
        }
    }
}

fn bone() -> Paint {
    Paint { edge: [1.0, 0.98, 0.93], ..Paint::fade(hex(0xE8DEC8), hex(0xB5A488)) }
}

/// A long bone from the joint down to the next one.
fn shaft(d: &mut Desk, long: f32, w: f32, p: Paint) {
    let l = poly(&[
        (-w, 0.02), (-w * 0.3, 0.035), (w * 0.3, 0.022), (w, 0.03), (w * 0.95, -0.02), (w * 0.42, -0.06), (w * 0.38, -long + 0.06), (w * 0.9, -long + 0.015), (w * 0.8, -long - 0.02), (-w * 0.8, -long - 0.02), (-w * 0.9, -long + 0.02),
        (-w * 0.38, -long + 0.06), (-w * 0.42, -0.06), (-w * 0.95, -0.025),
    ]);
    d.lay(&l, 0.0, p);
}

fn skeleton() -> Body {
    let mut b = Body::default();
    let under = |x: f32| vec2(0.0, -x);
    let all: [(Option<usize>, Vec2); at::ALL] = [
        (None, vec2(0.0, HIP)),
        (Some(at::HIP), WAIST),
        (Some(at::CHEST), NECK),
        (Some(at::CHEST), SHOULDER),
        (Some(at::ARM), under(UPPER)),
        (Some(at::FORE), under(FORE)),
        (Some(at::CHEST), FAR_SHOULDER),
        (Some(at::FAR_ARM), under(UPPER)),
        (Some(at::FAR_FORE), under(FORE)),
        (Some(at::HIP), PIN),
        (Some(at::THIGH), under(THIGH)),
        (Some(at::SHIN), under(SHIN)),
        (Some(at::HIP), FAR_PIN),
        (Some(at::FAR_THIGH), under(THIGH)),
        (Some(at::FAR_SHIN), under(SHIN)),
        (Some(at::CHEST), SHOULDER),
        (Some(at::CHEST), FAR_SHOULDER),
        (Some(at::HIP), vec2(0.075, 0.03)),
        (Some(at::HIP), vec2(-0.085, 0.03)),
        (Some(at::HAND), vec2(0.0, -0.045)),
        (Some(at::FAR_HAND), vec2(0.0, -0.045)),
        (Some(at::CHEST), vec2(-0.04, 0.50)),
        (Some(at::HIP), vec2(0.02, 0.09)),
        (Some(at::CHEST), vec2(-0.15, 0.24)),
        (Some(at::HIP), vec2(-0.095, 0.04)),
        (Some(at::HIP), vec2(-0.045, 0.04)),
        (Some(at::HIP), vec2(0.0, 0.04)),
        (Some(at::HIP), vec2(0.045, 0.04)),
        (Some(at::HIP), vec2(0.090, 0.04)),
    ];
    for (up, p) in all {
        b.joint(up, p.x, p.y);
    }
    b
}
