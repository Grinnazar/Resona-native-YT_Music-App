//! The place itself: everything that stands in it, laid out anew for every song.

use super::figure::{self, Body, Extra, Pose, Who};
use super::nave::Nave;
use super::leviathan::Skeleton;
use super::ossuary::Skull;
use super::raven::Plumage;
use super::shapes::{self, Tree};
use super::skins::{self, Look as Tex};
use super::solid::{v3, Lamp, Mesh, Painter, Place, Skin, Turn, V3};
use crate::progress_bar::scene::rng::{hash, noise1, smoothstep, Rgb, Rng};
use crate::tale::canvas::{ink, shine, Grain, Ink};
use std::f32::consts::TAU;

/// All models and textures. Painted once per night.
pub struct Kit {
    pub skins: Vec<Skin>,
    pub celtic: Mesh,
    pub cross: Mesh,
    pub stones: Vec<Mesh>,
    pub obelisk: Mesh,
    pub tomb: Mesh,
    pub mound: Mesh,
    pub fence: Mesh,
    pub wing: Mesh,
    pub frame: Mesh,
    pub post: Mesh,
    pub church: Mesh,
    pub windows: Vec<Mesh>,
    hours: Mesh,
    pub crypt: Mesh,
    pub bench: Mesh,
    /// Stone angels: in mourning, and with open wings.
    pub angels: Vec<Mesh>,
    pub scythe: Mesh,
    pub trees: Vec<Tree>,
    pub arm: Mesh,
    pub fiddle: Mesh,
    pub skull: Skull,
    /// What a skull may wear: a top hat, a crown, a wreath of roses.
    pub caps: [Mesh; 3],
    pub notes: Vec<Skin>,
    pub ravens: Plumage,
    pub bones: Skeleton,
    pub clouds: Vec<Skin>,
    pub far_trees: Vec<Skin>,
    pub tufts: Vec<Skin>,
    pub wax: Skin,
    pub paper: Skin,
    pub balloon: Skin,
    pub blossoms: Vec<Skin>,
    pub heart: Skin,
    pub eyes: Vec<Skin>,
    pub glims: Vec<Skin>,
    pub flames: Vec<Skin>,
    pub souls: Vec<Skin>,
    pub bats: Vec<Skin>,
    pub crows: Vec<Skin>,
    pub sheets: Vec<Skin>,
    pub owls: Vec<Skin>,
    pub witches: Vec<Skin>,
}

impl Kit {
    pub fn new(rng: &mut Rng) -> Self {
        let faces = [Tex::GraveA, Tex::GraveB, Tex::GraveC, Tex::GraveD];
        let trees: Vec<Tree> = [6.5f32, 8.5, 7.4, 10.0].into_iter().map(|t| {
            let (tall, wild) = (t * rng.range(0.9, 1.15), rng.range(0.8, 1.25));
            shapes::tree(rng, tall, wild)
        }).collect();
        let (church, windows) = shapes::church();
        let mut hours = Mesh::default();
        let r = Self::HOURS.1;
        hours.quad([v3(-r, r, 0.0), v3(r, r, 0.0), v3(r, -r, 0.0), v3(-r, -r, 0.0)], [[0.0, 0.0], [31.9, 0.0], [31.9, 31.9], [0.0, 31.9]], Tex::Hours as usize);
        Self {
            skins: skins::book(),
            celtic: shapes::celtic(),
            cross: shapes::cross(),
            stones: (0..8).map(|i| shapes::stone(i, faces[(i + i / 4) % 4])).collect(),
            obelisk: shapes::obelisk(),
            tomb: shapes::tomb(),
            mound: shapes::mound(),
            fence: shapes::iron_fence(),
            wing: shapes::gate_wing(),
            frame: shapes::gate_frame(),
            post: shapes::lamp_post(),
            church,
            windows,
            hours,
            crypt: shapes::crypt(),
            bench: shapes::bench(),
            scythe: shapes::scythe(),
            angels: vec![statue(Pose::Weep, 0.05), statue(Pose::Lift, 0.95)],
            arm: shapes::arm(),
            fiddle: shapes::fiddle(),
            skull: Skull::new(),
            caps: [figure::top_hat(), figure::crown(0.106), figure::wreath(0.098)],
            notes: skins::notes(),
            ravens: Plumage::new(),
            bones: Skeleton::new(),
            clouds: skins::clouds(),
            far_trees: trees.iter().map(|t| skins::tree_card(t, 128)).collect(),
            trees,
            tufts: skins::tufts(),
            wax: skins::candles(),
            paper: skins::paper(),
            balloon: skins::balloon(),
            blossoms: skins::blossoms(),
            heart: skins::heart(),
            eyes: skins::eyes(),
            glims: skins::glims(),
            flames: skins::flames(),
            souls: skins::souls(),
            bats: skins::bats(),
            crows: skins::crows(),
            sheets: skins::sheets(),
            owls: skins::owls(),
            witches: skins::witches(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum What {
    Celtic,
    Cross,
    Stone(usize),
    Obelisk,
    Tomb,
    Mound,
    Fence,
    Frame,
    Post,
    Crypt,
    Bench,
    /// 0 = mourns, 1 = has remembered what it is.
    Angel(usize),
    /// Stuck in the ground since its owner gave up.
    Scythe,
    Tree(usize),
    Tuft(usize),
}

impl What {
    /// Half width and height of what one cannot look through.
    pub fn bulk(self) -> (f32, f32) {
        match self {
            What::Tuft(_) => (0.0, 0.5),
            What::Tree(_) => (0.55, 9.0),
            What::Celtic | What::Obelisk | What::Angel(_) => (0.55, 2.4),
            What::Stone(_) | What::Cross => (0.45, 1.2),
            What::Tomb => (1.2, 1.0),
            What::Crypt => (2.4, 3.6),
            What::Post => (0.15, 3.4),
            _ => (0.0, 0.0),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Thing {
    pub what: What,
    pub at: V3,
    pub turn: Turn,
    pub size: f32,
    /// Fixed random number of this thing.
    pub look: f32,
}

/// A few candles in one spot.
#[derive(Debug, Clone, Copy)]
pub struct Candles {
    pub at: V3,
    /// 0 = dark, 1 = burns.
    pub burn: f32,
    pub lit: bool,
    pub look: f32,
}

/// What the ground is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Floor {
    /// Grass and a winding path.
    Yard,
    /// Black water with a shore.
    Lake,
    /// Chessboard of marble with a carpet.
    Nave,
    /// The chapter lays its own floor.
    Own,
}

/// The way through the graveyard.
#[derive(Debug, Clone)]
pub struct Path {
    pub wide: f32,
    /// Its middle, every [`Path::STEP`] metres.
    xs: Vec<f32>,
}

impl Path {
    const STEP: f32 = 0.25;
    const FROM: f32 = -30.0;

    /// Winds between the gate and `to`; straight at both ends.
    pub fn new(rng: &mut Rng, to: f32, bend: f32) -> Self {
        let seed = rng.range(0.0, 500.0);
        let xs = (0..560)
            .map(|i| {
                let z = Self::FROM + i as f32 * Self::STEP;
                let k = smoothstep(2.0, 16.0, z) * (1.0 - smoothstep(to - 16.0, to - 3.0, z));
                bend * k * (noise1(z * 0.055 + seed) * 1.4 + 0.3 * noise1(z * 0.16 + seed * 2.0))
            })
            .collect();
        Self { wide: 1.15, xs }
    }

    /// Straight on for ever.
    pub fn straight(wide: f32) -> Self {
        Self { wide, xs: vec![0.0; 2] }
    }

    /// Middle of the path at a depth.
    #[inline]
    pub fn x(&self, z: f32) -> f32 {
        let k = ((z - Self::FROM) / Self::STEP).clamp(0.0, self.xs.len() as f32 - 1.001);
        let i = k as usize;
        self.xs[i] + (self.xs[i + 1] - self.xs[i]) * (k - i as f32)
    }

    pub fn at(&self, z: f32) -> V3 {
        v3(self.x(z), 0.0, z)
    }

    /// Direction of the path as a yaw.
    pub fn yaw(&self, z: f32) -> f32 {
        (self.x(z + 0.6) - self.x(z - 0.6)).atan2(1.2)
    }
}

pub struct Set {
    pub floor: Floor,
    /// This is the graveyard with the gate she opened, not some other place.
    pub home: bool,
    /// The scenery repeats after this many metres of the path.
    pub again: Option<f32>,
    pub path: Path,
    pub things: Vec<Thing>,
    pub candles: Vec<Candles>,
    /// Where the church stands, if one can see it from here.
    pub church: Option<V3>,
}

/// Where the church stands at the end of the path.
pub const CHURCH_Z: f32 = 68.0;

/// After this distance the road across the moor begins again.
pub const MOOR: f32 = 84.0;

fn thing(rng: &mut Rng, what: What, at: V3, yaw: f32, size: f32) -> Thing {
    // Old stones lean.
    let tired = match what {
        What::Celtic | What::Cross | What::Stone(_) => 0.085,
        What::Tree(_) => 0.03,
        _ => 0.0,
    };
    let turn = Turn::yaw(yaw).then(&Turn::roll(rng.normal() * tired)).then(&Turn::pitch(rng.normal() * tired * 0.7));
    Thing { what, at, turn, size, look: rng.unit() }
}

/// An angel on a pedestal, hewn out of one block.
fn statue(pose: Pose, wings: f32) -> Mesh {
    let mut b = Body::new(Who::Angel, v3(0.0, 0.0, 0.0), 0.0);
    b.worn.push(Extra::Wings);
    b.wings = wings;
    b.pose = pose;
    b.place(V3::ZERO, 0.0);
    let mut m = Mesh::default();
    m.block(V3::ZERO, v3(0.44, 0.16, 0.44), Tex::Stone, 40.0);
    m.block(v3(0.0, 0.16, 0.0), v3(0.35, 0.40, 0.35), Tex::Stone, 40.0);
    m.block(v3(0.0, 0.56, 0.0), v3(0.40, 0.08, 0.40), Tex::Stone, 40.0);
    m.join(&b.bake(), &Place::new(v3(0.0, 0.64, 0.0), Turn::yaw(std::f32::consts::PI)));
    m
}

/// Some stone that marks a grave.
fn marker(rng: &mut Rng) -> (What, f32) {
    let pick = rng.unit();
    let size = rng.range(0.92, 1.18);
    if pick < 0.20 {
        (What::Celtic, size)
    } else if pick < 0.38 {
        (What::Cross, size * 1.05)
    } else if pick < 0.44 {
        (What::Obelisk, size * 0.95)
    } else if pick < 0.49 {
        (What::Tomb, 0.95)
    } else if pick < 0.56 {
        (What::Angel(0), rng.range(0.80, 0.95))
    } else {
        (What::Stone(rng.below(8)), size)
    }
}

impl Set {
    /// The graveyard between the gate and the church.
    pub fn yard(rng: &mut Rng) -> Self {
        let path = Path::new(rng, CHURCH_Z - 3.0, 3.6);
        let mut things = Vec::new();
        let mut candles = Vec::new();
        let mut z = 3.4;
        while z < CHURCH_Z - 5.0 {
            for side in [-1.0f32, 1.0] {
                for lane in 0..6 {
                    let off = 2.25 + lane as f32 * 2.6 + rng.signed() * 0.65;
                    if rng.chance([0.08, 0.14, 0.20, 0.26, 0.34, 0.42][lane]) {
                        continue;
                    }
                    let zz = z + rng.signed() * 0.8;
                    let at = v3(path.x(zz) + side * off, 0.0, zz);
                    if lane >= 1 && rng.chance(0.20) {
                        let t = rng.below(4);
                        let (yaw, size) = (rng.range(0.0, TAU), rng.range(0.8, 1.15));
                        things.push(thing(rng, What::Tree(t), at, yaw, size));
                        continue;
                    }
                    let (what, size) = marker(rng);
                    // Stones look at the path and at whoever comes from the gate.
                    let yaw = -side * rng.range(0.1, 0.75) + rng.signed() * 0.12;
                    things.push(thing(rng, what, at, yaw, size));
                    let front = Turn::yaw(yaw).of(v3(0.0, 0.0, -1.0));
                    if rng.chance(0.18) && what != What::Tomb {
                        things.push(thing(rng, What::Mound, at + front * 1.35, yaw, 1.0));
                    }
                    if lane < 3 && rng.chance(0.62 - 0.12 * lane as f32) {
                        let spot = match what {
                            What::Tomb => at + v3(rng.signed() * 0.3, 0.76, rng.signed() * 0.7),
                            _ => at + front * rng.range(0.42, 0.62) + v3(rng.signed() * 0.35, 0.0, 0.0),
                        };
                        candles.push(Candles { at: spot, burn: 0.0, lit: false, look: rng.unit() });
                    }
                }
            }
            z += rng.range(2.1, 3.0);
        }
        // Grass where nobody walks.
        for _ in 0..620 {
            let z = rng.range(-17.0, CHURCH_Z + 2.0);
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let off = 1.35 + 15.0 * rng.unit() * rng.unit();
            let (what, size) = (What::Tuft(rng.below(5)), rng.range(0.34, 0.8));
            things.push(thing(rng, what, v3(path.x(z) + side * off, 0.0, z), 0.0, size));
        }
        // Lamps along the path, a bench here and there.
        let mut z = 7.0;
        let mut side = 1.0;
        while z < CHURCH_Z - 8.0 {
            let at = v3(path.x(z) + side * 1.75, 0.0, z);
            things.push(thing(rng, What::Post, at, 0.0, 1.0));
            if rng.chance(0.4) {
                let z = z + rng.range(2.5, 4.0);
                things.push(thing(rng, What::Bench, v3(path.x(z) - side * 1.9, 0.0, z), side * 1.35, 1.0));
            }
            side = -side;
            z += rng.range(8.0, 12.0);
        }
        // The fence on both sides of the gate, with trees behind and before it.
        things.push(Thing { what: What::Frame, at: V3::ZERO, turn: Turn::NONE, size: 1.0, look: 0.0 });
        for i in 0..11 {
            for side in [-1.0f32, 1.0] {
                things.push(thing(rng, What::Fence, v3(side * (3.35 + 2.0 * i as f32), 0.0, 0.0), 0.0, 1.0));
            }
        }
        // The road outside: trees, a few forgotten graves, a lamp that has not burned for years.
        for i in 0..14 {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let at = v3(side * rng.range(2.6, 9.5), 0.0, rng.range(-17.0, -1.8));
            if rng.chance(0.55) {
                let (what, size) = marker(rng);
                let yaw = -side * rng.range(0.2, 0.9);
                things.push(thing(rng, what, at, yaw, size));
            }
        }
        for i in 0..13 {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let at = v3(side * rng.range(4.2, 15.0), 0.0, -1.8 - 1.35 * i as f32 + rng.signed());
            let t = rng.below(4);
            let (yaw, size) = (rng.range(0.0, TAU), rng.range(0.85, 1.2));
            things.push(thing(rng, What::Tree(t), at, yaw, size));
        }
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let z = rng.range(26.0, 40.0);
        let at = v3(path.x(z) + side * 7.4, 0.0, z);
        things.retain(|t| (t.at - at).len() > 3.4);
        candles.retain(|t| (t.at - at).len() > 2.6);
        things.push(Thing { what: What::Crypt, at, turn: Turn::yaw(-side * 1.0), size: 1.0, look: 0.0 });
        Self { floor: Floor::Yard, home: true, again: None, path, things, candles, church: Some(v3(0.0, 0.0, CHURCH_Z)) }
    }

    /// Inside of the church; the act brings walls and organ along.
    pub fn nave() -> Self {
        Self { floor: Floor::Nave, ..Self::empty() }
    }

    /// Nothing at all yet.
    pub fn empty() -> Self {
        Self { floor: Floor::Own, home: false, again: None, path: Path::straight(1.1), things: Vec::new(), candles: Vec::new(), church: None }
    }

    /// The black lake: the oldest part of the graveyard has drowned in it, church and all. Around
    /// `open` the water is wide and free.
    pub fn lake(rng: &mut Rng, open: f32) -> Self {
        let mut things = Vec::new();
        let mut z = -8.0;
        while z < 74.0 {
            for side in [-1.0f32, 1.0] {
                // Stones near the boat, trees behind them.
                if rng.chance(0.72) && (z - open - 2.0).abs() > 6.0 {
                    let (what, size) = match rng.below(5) {
                        0 => (What::Celtic, 1.25),
                        1 => (What::Cross, 1.35),
                        2 => (What::Obelisk, 1.15),
                        3 => (What::Stone(rng.below(8)), 1.35),
                        _ => (What::Celtic, 1.0),
                    };
                    let at = v3(side * rng.range(2.7, 5.2), -rng.range(0.15, 0.75), z + rng.signed());
                    let yaw = -side * rng.range(0.2, 1.1);
                    let mut t = thing(rng, what, at, yaw, size);
                    t.turn = t.turn.then(&Turn::roll(rng.signed() * 0.16));
                    things.push(t);
                    if rng.chance(0.5) {
                        let (what, size) = (What::Tuft(rng.below(5)), rng.range(0.4, 0.9));
                        let at = v3(at.x + rng.signed() * 0.6, -0.06, at.z - 0.3);
                        things.push(thing(rng, what, at, 0.0, size));
                    }
                }
                if rng.chance(0.60) {
                    let free = 11.0 * smoothstep(17.0, 8.0, (z - open - 4.0).abs());
                    let at = v3(side * (free + rng.range(5.5, 15.0)), -0.35, z + rng.signed() * 1.5);
                    let (t, yaw, size) = (rng.below(4), rng.range(0.0, TAU), rng.range(0.8, 1.25));
                    things.push(thing(rng, What::Tree(t), at, yaw, size));
                }
            }
            z += rng.range(3.4, 5.2);
        }
        let mut side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let mut z = 2.0;
        while z < 60.0 {
            let lean = Turn::roll(rng.signed() * 0.10).then(&Turn::pitch(rng.signed() * 0.08));
            things.push(Thing { what: What::Post, at: v3(side * rng.range(2.0, 2.5), -0.85, z), turn: lean, size: 1.0, look: rng.unit() });
            side = -side;
            z += rng.range(6.5, 9.0);
        }
        Self { floor: Floor::Lake, home: false, again: None, path: Path::straight(1.0), things, candles: Vec::new(), church: Some(v3(side * 5.5, -1.3, 58.0)) }
    }

    /// The forest behind the graveyard: old trees, thorns, a narrow path.
    pub fn forest(rng: &mut Rng) -> Self {
        let mut path = Path::new(rng, 400.0, 2.3);
        path.wide = 0.95;
        let mut things = Vec::new();
        let mut z = -14.0;
        while z < 78.0 {
            for side in [-1.0f32, 1.0] {
                for (lane, chance) in [(0, 0.62), (1, 0.85), (2, 0.9)] {
                    if !rng.chance(chance) {
                        continue;
                    }
                    let off = [rng.range(2.5, 3.5), rng.range(4.4, 6.6), rng.range(7.6, 13.0)][lane];
                    let zz = z + rng.signed() * 1.2;
                    let at = v3(path.x(zz) + side * off, 0.0, zz);
                    let (t, yaw) = (rng.below(4), rng.range(0.0, TAU));
                    let size = rng.range(0.72, 1.0) + 0.1 * lane as f32;
                    things.push(thing(rng, What::Tree(t), at, yaw, size));
                }
                if rng.chance(0.16) {
                    let zz = z + rng.signed();
                    let (what, size) = marker(rng);
                    let at = v3(path.x(zz) + side * rng.range(1.9, 2.6), -0.08, zz);
                    let yaw = -side * rng.range(0.3, 1.2);
                    things.push(thing(rng, what, at, yaw, size));
                }
            }
            z += rng.range(2.5, 3.4);
        }
        for _ in 0..560 {
            let z = rng.range(-10.0, 76.0);
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let off = 1.05 + 9.0 * rng.unit() * rng.unit();
            let (what, size) = (What::Tuft(rng.below(7)), rng.range(0.34, 0.95));
            things.push(thing(rng, what, v3(path.x(z) + side * off, 0.0, z), 0.0, size));
        }
        Self { floor: Floor::Yard, home: false, again: None, path, things, candles: Vec::new(), church: None }
    }

    /// A road between old trees that never ends.
    pub fn avenue(rng: &mut Rng) -> Self {
        const LONG: f32 = 76.0;
        let mut things = Vec::new();
        let n = 17;
        for i in 0..n {
            for side in [-1.0f32, 1.0] {
                let z = LONG * (i as f32 + 0.25 * rng.signed()) / n as f32;
                // The first row leans over the road like a roof.
                let (t, yaw, size) = (rng.below(4), rng.range(0.0, TAU), rng.range(0.95, 1.25));
                let at = v3(side * rng.range(3.3, 4.2), 0.0, z);
                let mut g = thing(rng, What::Tree(t), at, yaw, size);
                g.turn = Turn::roll(side * rng.range(0.07, 0.20)).then(&g.turn);
                things.push(g);
                for _ in 0..2 {
                    let (t, yaw, size) = (rng.below(4), rng.range(0.0, TAU), rng.range(0.8, 1.2));
                    let at = v3(side * rng.range(6.5, 16.0), 0.0, z + rng.range(-2.0, 2.0));
                    things.push(thing(rng, What::Tree(t), at, yaw, size));
                }
                if rng.chance(0.62) {
                    let (what, size) = marker(rng);
                    let at = v3(side * rng.range(2.5, 5.4), 0.0, z + 2.2 + rng.signed() * 0.7);
                    let yaw = -side * rng.range(0.4, 1.3);
                    things.push(thing(rng, what, at, yaw, size));
                }
                // Pieces of an old fence along the road, some have fallen over.
                if rng.chance(0.5) {
                    let at = v3(side * 2.55, 0.0, z + rng.signed());
                    let mut g = thing(rng, What::Fence, at, std::f32::consts::FRAC_PI_2, 0.85);
                    if rng.chance(0.4) {
                        g.turn = Turn::roll(side * rng.range(0.1, 0.5)).then(&g.turn);
                    }
                    things.push(g);
                }
            }
        }
        for _ in 0..430 {
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let at = v3(side * (1.75 + 10.0 * rng.unit() * rng.unit()), 0.0, rng.range(0.0, LONG));
            let (what, size) = (What::Tuft(rng.below(5)), rng.range(0.34, 0.8));
            things.push(thing(rng, what, at, 0.0, size));
        }
        for i in 0..8 {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            things.push(thing(rng, What::Post, v3(side * 2.15, 0.0, LONG * (i as f32 + 0.5) / 8.0), 0.0, 1.0));
        }
        Self { floor: Floor::Yard, home: false, again: Some(LONG), path: Path::straight(1.65), things, candles: Vec::new(), church: None }
    }

    /// Open land under a low moon: a road between the edge of the forest and a wide moor, on which
    /// a few lonely trees and forgotten graves stand. `light` is the side of the moon.
    pub fn moor(rng: &mut Rng, light: f32) -> Self {
        const LONG: f32 = MOOR;
        let mut things = Vec::new();
        let n = 18;
        for i in 0..n {
            let z = LONG * (i as f32 + 0.3 * rng.signed()) / n as f32;
            // Whoever films them from the side of the forest needs some room.
            for (near, far) in [(9.6, 11.5), (11.5, 15.0), (14.0, 22.0)] {
                let at = v3(-light * rng.range(near, far), 0.0, z + rng.range(-2.0, 2.0));
                let (t, yaw, size) = (rng.below(4), rng.range(0.0, TAU), rng.range(0.95, 1.3));
                things.push(thing(rng, What::Tree(t), at, yaw, size));
            }
            if i % 3 == 1 {
                let at = v3(light * rng.range(11.0, 24.0), 0.0, z);
                let (t, yaw, size) = (rng.below(4), rng.range(0.0, TAU), rng.range(0.8, 1.15));
                things.push(thing(rng, What::Tree(t), at, yaw, size));
            }
            for (side, near, far, often) in [(light, 7.0, 17.0, 0.8), (light, 2.6, 5.0, 0.25), (-light, 2.6, 3.4, 0.18)] {
                if rng.chance(often) {
                    let (what, size) = marker(rng);
                    let at = v3(side * rng.range(near, far), 0.0, z + 2.0 * rng.signed());
                    let yaw = -side * rng.range(0.4, 1.3);
                    things.push(thing(rng, what, at, yaw, size));
                }
            }
            if rng.chance(0.45) {
                let at = v3(light * 2.55, 0.0, z + rng.signed());
                let mut g = thing(rng, What::Fence, at, std::f32::consts::FRAC_PI_2, 0.85);
                g.turn = Turn::roll(light * rng.range(0.0, 0.5)).then(&g.turn);
                things.push(g);
            }
        }
        for _ in 0..430 {
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let at = v3(side * (1.75 + 12.0 * rng.unit() * rng.unit()), 0.0, rng.range(0.0, LONG));
            let (what, size) = (What::Tuft(rng.below(5)), rng.range(0.34, 0.8));
            things.push(thing(rng, what, at, 0.0, size));
        }
        for i in 0..6 {
            things.push(thing(rng, What::Post, v3(-light * 2.15, 0.0, LONG * (i as f32 + 0.5) / 6.0), 0.0, 1.0));
        }
        Self { floor: Floor::Yard, home: false, again: Some(LONG), path: Path::straight(1.65), things, candles: Vec::new(), church: None }
    }

    /// Nothing big stands between a camera and what it looks at.
    pub fn clear(&self, eye: V3, to: V3) -> bool {
        if self.floor == Floor::Nave {
            return Nave::clear(eye, to);
        }
        let d = (to - eye).flat();
        let l2 = d.dot(d).max(0.01);
        let blocks = |at: V3, wide: f32, tall: f32| {
            let k = (at - eye).flat().dot(d) / l2;
            if !(-0.05..0.92).contains(&k) {
                return false;
            }
            let off = ((at - eye).flat() - d * k).len();
            off < wide + 0.10 && eye.y + (to.y - eye.y) * k < tall
        };
        let gate = self.home && [-2.0f32, 2.0].iter().any(|x| blocks(v3(*x, 0.0, 0.0), 0.5, 4.0));
        let wall = self.home && eye.z > CHURCH_Z - 4.5 && eye.x.abs() < 7.0;
        !gate && !wall && !self.things.iter().any(|t| {
            let (wide, tall) = t.what.bulk();
            // Nor does the camera hang in the branches.
            let twigs = matches!(t.what, What::Tree(_)) && eye.y > 1.5 && (t.at - eye).flat().len() < 2.4;
            twigs || wide > 0.3 && blocks(t.at, wide * 0.8, tall)
        })
    }

    /// Is there something to see from `eye` in the direction `yaw`, and no wall right before the lens?
    pub fn open(&self, eye: V3, yaw: f32) -> bool {
        let way = v3(yaw.sin(), 0.0, yaw.cos());
        let fills = |at: V3, wide: f32, tall: f32| {
            let d = (at - eye).flat();
            let along = d.dot(way);
            tall > eye.y && (0.0..3.4 * wide).contains(&along) && (d - way * along).len() < wide + 0.25 * along
        };
        let gate = self.home && [-2.0f32, 2.0].iter().any(|x| fills(v3(*x, 0.0, 0.0), 0.5, 4.0));
        !gate && !self.things.iter().any(|t| {
            let (wide, tall) = t.what.bulk();
            wide > 0.3 && fills(t.at, wide, tall)
        })
    }

    /// Colour of the ground at a place, before any light falls on it.
    pub fn paint(&self) -> impl Fn(f32, f32) -> Option<[f32; 3]> + '_ {
        let g = Grain::get();
        let path = &self.path;
        let floor = self.floor;
        move |x, z| {
            let fine = g.at((x * 70.0) as i32, (z * 70.0) as i32);
            let mid = g.at((x * 17.0) as i32 + 90, (z * 17.0) as i32);
            Some(match floor {
                Floor::Yard => {
                    let d = (x - path.x(z)).abs() + 0.55 * (mid - 0.5);
                    // Trodden earth with flat stones in it.
                    let way = 1.0 - smoothstep(path.wide - 0.25, path.wide + 0.35, d);
                    let grass = 0.13 + 0.26 * fine * (0.35 + 0.9 * mid);
                    let slab = {
                        let (u, v) = (x * 1.5 + (z * 1.1).floor() * 0.5, z * 1.1);
                        let (fu, fv) = (u - u.floor() - 0.5, v - v.floor() - 0.5);
                        let id = hash(u.floor() as i32 * 71 + v.floor() as i32 * 1013);
                        if id > 0.38 && fu.abs().max(fv.abs()) + 0.10 * (fine - 0.5) < 0.42 { 0.10 + 0.09 * id } else { 0.0 }
                    };
                    let earth = 0.24 + 0.20 * fine + slab;
                    let k = |a: f32, b: f32| a + (b - a) * way;
                    [k(grass * 0.72, earth * 0.96), k(grass * 0.98, earth * 0.98), k(grass * 0.88, earth * 0.98)]
                }
                Floor::Lake => {
                    let v = 0.13 + 0.26 * fine * (0.35 + 0.9 * mid);
                    [v * 0.72, v * 0.95, v * 0.92]
                }
                Floor::Nave | Floor::Own => {
                    let (i, j) = ((x * 1.0).floor() as i32, (z * 1.0).floor() as i32);
                    let v = if (i + j) & 1 == 0 { 0.50 } else { 0.13 };
                    let v = v + 0.09 * (fine - 0.5);
                    [v, v, v * 1.05]
                }
            })
        }
    }
}

/// How the scenery moves in the wind and with the music.
#[derive(Debug, Clone, Copy, Default)]
pub struct Breeze {
    pub time: f32,
    /// Push along x in metres at a height of one metre.
    pub lean: f32,
    /// Sudden jerk through all trees.
    pub jerk: f32,
}

impl Kit {
    pub fn draw_thing(&self, p: &mut Painter, t: &Thing, b: &Breeze) {
        let place = Place::sized(t.at, t.turn, t.size);
        let mesh = match t.what {
            What::Celtic => &self.celtic,
            What::Cross => &self.cross,
            What::Stone(i) => &self.stones[i % self.stones.len()],
            What::Obelisk => &self.obelisk,
            What::Tomb => &self.tomb,
            What::Mound => &self.mound,
            What::Fence => &self.fence,
            What::Frame => &self.frame,
            What::Post => &self.post,
            What::Crypt => &self.crypt,
            What::Bench => &self.bench,
            What::Angel(i) => &self.angels[i % 2],
            What::Scythe => &self.scythe,
            What::Tree(i) => {
                let i = i % self.trees.len();
                let far = p.view(t.at).z;
                if far > p.air.far * 0.62 {
                    p.card(&self.far_trees[i], t.at, self.trees[i].tall * 1.12 * t.size, t.look > 0.5, true);
                    return;
                }
                let w = b.lean * (0.6 + 0.6 * noise1(b.time * 0.9 + t.look * 40.0)) + b.jerk * (0.6 + 0.8 * t.look) * noise1(b.time * 23.0 + t.look * 90.0);
                p.mesh_with(&self.trees[i].mesh, &place, &self.skins, |q| {
                    let k = q.y * q.y * 0.012;
                    v3(q.x + w * k, q.y, q.z + 0.4 * w * k)
                });
                return;
            }
            What::Tuft(i) => {
                let sway = b.lean + b.jerk * 0.5;
                p.card(&self.tufts[i % self.tufts.len()], t.at + v3(sway * 0.03, 0.0, 0.0), t.size, t.look > 0.5, true);
                return;
            }
        };
        p.mesh(mesh, &place, &self.skins);
    }

    /// Place of the clock on the tower, and its radius.
    const HOURS: (V3, f32) = (v3(0.0, 11.0, -2.70), 0.76);

    /// The church with its lights: `lit` windows shine. `clock` is the light of its dial and the
    /// time in hours.
    pub fn draw_church(&self, p: &mut Painter, at: V3, lit: f32, bands: &dyn Fn(usize) -> f32, portal: f32, clock: [f32; 2]) {
        let place = Place::new(at, Turn::NONE);
        let old = p.glow;
        let (mid, r) = Self::HOURS;
        let mid = at + mid;
        p.glow = clock[0];
        p.mesh(&self.hours, &Place::new(mid, Turn::NONE), &self.skins);
        for (turns, long) in [(clock[1] / 12.0, 0.46f32), (clock[1], 0.74)] {
            let a = turns.fract() * std::f32::consts::TAU;
            let mid = mid - v3(0.0, 0.0, 0.05);
            p.thread(mid, mid + v3(a.sin(), a.cos(), 0.0) * (r * long), ink(24, 18, 28));
        }
        p.glow = portal;
        p.mesh(&self.church, &place, &self.skins);
        for (i, w) in self.windows.iter().enumerate() {
            let on = (lit - i as f32).clamp(0.0, 1.0);
            p.glow = 0.16 + on * (0.55 + 0.75 * bands(i));
            p.mesh(w, &place, &self.skins);
        }
        p.glow = old;
    }

    /// Wax and flames of a group of candles.
    pub fn draw_candles(&self, p: &mut Painter, c: &Candles, level: f32, time: f32, draft: f32) {
        const SIZE: f32 = 0.34;
        p.card(&self.wax, c.at, SIZE, false, true);
        if c.burn < 0.05 {
            return;
        }
        let side = p.turn.x;
        for (i, w) in skins::WICKS.iter().enumerate() {
            let k = SIZE / 16.0;
            let at = c.at + side * ((w.x - 8.0) * k) + V3::UP * ((w.y - 0.6) * k);
            let f = ((time * 9.0 + c.look * 40.0 + i as f32 * 1.7) as usize) % self.flames.len();
            let tall = (0.10 + 0.13 * level) * c.burn * (0.85 + 0.3 * noise1(time * 7.0 + c.look * 90.0 + i as f32 * 9.0));
            p.card(&self.flames[f], at + side * (draft * 0.05) - p.turn.z * 0.03, tall, draft < 0.0, false);
        }
    }

    /// Light a group of candles gives.
    pub fn candle_lamp(c: &Candles, level: f32) -> Lamp {
        Lamp { at: c.at + v3(0.0, 0.42, -0.1), reach: 2.2 + 1.4 * level, color: WAX.map(|v| v * c.burn * (0.55 + 0.7 * level)) }
    }
}

pub const WAX: Rgb = [1.0, 0.54, 0.30];
pub const EMBER: Ink = shine(255, 170, 96);
