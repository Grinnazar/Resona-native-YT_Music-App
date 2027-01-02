//! Everything far away: the sky in curtains of paper, sun or moon, mountains, clouds, and the light.
//! Its sheets are cut in grey and get their colour while they are shown, so one land can slowly
//! turn into the next.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use egui::vec2;

use super::film::{Film, Lamp, Place, Quat, Tone, V3, v3};
use super::paper::{Desk, Line, Model, Paint, Stuff, blob, disc, hang, hex, lay, poly, scallops, shade, torn};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{Rgb, Rng, Spring, ease, lerp, mix_rgb, noise1, smoothstep};

/// Places in a list of colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
#[allow(dead_code)] // Some of them are only reached by counting on from the one before.
pub enum Hue {
    /// From the horizon upwards.
    Sky0,
    Sky1,
    Sky2,
    Sky3,
    Sky4,
    Disc,
    Disc2,
    Cloud,
    Cloud2,
    /// Mountains: far, in the middle, near.
    Far0,
    Far1,
    Far2,
    /// The mountain he wants to climb, and what lies on its top.
    Goal,
    Cap,
    /// Hills behind the road: far, in the middle, near.
    Hill0,
    Hill1,
    Hill2,
    /// The road, what grows along it, and the earth under it.
    Road,
    Turf,
    Earth0,
    Earth1,
    Earth2,
    Leaf0,
    Leaf1,
    Leaf2,
    Pine0,
    Pine1,
    Trunk,
    Stone,
    Stone2,
    Front,
    Frame0,
    Frame1,
    Frame2,
    /// Fire, lava, windows.
    Fire,
    Water,
    Lamp,
    Above,
    Below,
    Haze,
}

pub const HUES: usize = Hue::Haze as usize + 1;

/// Colours of a land, as light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hues(pub [Rgb; HUES]);

impl std::ops::Index<Hue> for Hues {
    type Output = Rgb;
    fn index(&self, h: Hue) -> &Rgb {
        &self.0[h as usize]
    }
}

impl Hues {
    pub fn mix(&self, o: &Hues, k: f32) -> Hues {
        Hues(std::array::from_fn(|i| mix_rgb(self.0[i], o.0[i], k)))
    }

    /// Leaves of trees in summer: green, if there is any green among these colours.
    pub fn summer(&self) -> [Rgb; 3] {
        let c = |h: Hue| screen(self[h]);
        let leaf = [Hue::Leaf0, Hue::Leaf1, Hue::Leaf2].map(c);
        let green = |c: &Rgb| c[1] > c[0] * 1.06;
        match [Hue::Hill1, Hue::Hill2, Hue::Turf].map(c).into_iter().find(green) {
            Some(g) if !green(&leaf[0]) => [shade(g, 0.10), shade(g, -0.12), mix_rgb(shade(g, 0.18), leaf[2], 0.28)],
            _ => leaf,
        }
    }
}

/// The colour schemes, each after a picture made of paper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    /// Slate, ash and one huge orange sun.
    Ember,
    /// Red on red in front of a pale sky.
    Blood,
    /// A purple night with burning veins.
    Violet,
    /// Cliffs of rust and ochre, a frame as blue as the sea.
    Rust,
    /// Cold blue and snow.
    Frost,
    /// A wood with golden light behind it.
    Gilded,
    /// Brown cardboard, black trees, a blue lake.
    Wild,
    /// Tan rock, moss and waterfalls.
    Moss,
    /// White paper and a red sun.
    Bone,
}

impl Scheme {
    pub fn hues(self) -> Hues {
        let c: [u32; HUES] = match self {
            Scheme::Ember => [
                0x4A4650, 0x3D3B47, 0x33323E, 0x2A2A35, 0x21212B, 0xFF9C14, 0xF25A10, 0xA3A2A6, 0xDDD0B6, 0x565862, 0x494A55, 0x3C3D48, 0x6E6D74, 0xFF7A12,
                0x4B4C56, 0x3F404A, 0x35363F, 0x5F5A5C, 0x47464E, 0x3A3942, 0x2E2D36, 0x232229, 0xF0581A, 0xD8430F, 0xF98A2A, 0x54231E, 0x3B1816, 0x4A2B24, 0x6C6A70, 0x4C4B53,
                0x17161C, 0x2A2932, 0x1F1E26, 0x15141A, 0xFF8A1E, 0x5D7486, 0xFFE6C4, 0x4A5064, 0x3A2A26, 0x3E3A44,
            ],
            Scheme::Blood => [
                0xEADDC2, 0xE2C9A6, 0xCF6A54, 0xB32A2A, 0x8C171C, 0xF4E9D0, 0xE9D3AE, 0xE4483E, 0xF2E6CE, 0xC2403A, 0xA8262A, 0x8B191F, 0x9E1F25, 0xF3E7D0,
                0x9A2025, 0x7C171C, 0x641217, 0xB5453B, 0x8E1F22, 0x6D1519, 0x521116, 0x3A0D12, 0xD8262A, 0xB3161C, 0xF0523E, 0x5E1317, 0x420E12, 0x3A1416, 0x7A2A2A, 0x5A1C1F,
                0x260A0D, 0xB2141C, 0x860F16, 0x5A0B11, 0xFFB03A, 0xB8483E, 0xFFEFD6, 0x6E4A48, 0x4A1A18, 0xD9A78A,
            ],
            Scheme::Violet => [
                0x5A2A8C, 0x452078, 0x331862, 0x24124C, 0x180D38, 0xE868FF, 0xB038E8, 0xB23EE4, 0x7C2ABF, 0x5B2C96, 0x43227A, 0x2F1A5C, 0x1F1B3E, 0xFF3C96,
                0x35205F, 0x291A4D, 0x1F153D, 0x4A3470, 0x3A2560, 0x2C1C4C, 0x20143A, 0x160E2A, 0xC840E0, 0x9A2CC8, 0xFF5CB8, 0x2A1C52, 0x1D143C, 0x2A1A44, 0x4C3F78, 0x352B5A,
                0x0E0A20, 0x1C1440, 0x150F31, 0x0D0A22, 0xFFA21E, 0x4C3AB0, 0xEBCBFF, 0x4C3A8C, 0x46184A, 0x4E2C86,
            ],
            Scheme::Rust => [
                0xF8D49C, 0xF1A85A, 0xDE7044, 0xC1453A, 0x93303A, 0xF6E8CB, 0xF0D3A2, 0xF7D9B0, 0xE08A58, 0xD9824C, 0xB8573A, 0x8A3C36, 0x7A4438, 0xF6E3C0,
                0xC48A44, 0xA4582E, 0x7E3A2A, 0xDDB27C, 0xB87436, 0x9A4A2C, 0x6E3228, 0x3C2A30, 0x1F5A66, 0x18444F, 0xD8782E, 0x1D4757, 0x143440, 0x4A2C28, 0xB07440, 0x7C4630,
                0x0F2A38, 0x184256, 0x12323F, 0x0B222E, 0xFFB43C, 0x2F7594, 0xFFEBCB, 0x5C6880, 0x4A2E2A, 0xEDB27A,
            ],
            Scheme::Frost => [
                0xE4EDF6, 0xCFDFEE, 0xB4CCE2, 0x93B4D4, 0x6E97C4, 0xFBFDFF, 0xE6EEF8, 0xF5F8FC, 0xD5E1EE, 0xC5CDE6, 0xA9BAD8, 0x89A3C6, 0xA2B2D6, 0xFDFEFF,
                0xBBD0E3, 0xA2BDD6, 0x8AA9C6, 0xEAF1F8, 0xF6F9FD, 0xBACFE4, 0x8AAACB, 0x587FAC, 0x3F7288, 0x2F5C72, 0x6A98A4, 0x2B566B, 0x1E4256, 0x47505E, 0x9AACC2, 0x71879F,
                0x173A56, 0x2A62C4, 0x1B469C, 0x102C70, 0xFFB65A, 0x4A8FD8, 0xF6F9FF, 0x7E9CC8, 0x64789C, 0xCFDEEE,
            ],
            Scheme::Gilded => [
                0xFFF0BE, 0xFCD98C, 0xEFB45C, 0xCB8740, 0x95603A, 0xFFF6D4, 0xFFE39A, 0xF6DDA4, 0xDDB06C, 0xE8BE78, 0xCB9654, 0xA87442, 0x9C7048, 0xFFF0C0,
                0xB88C50, 0x9A7244, 0x7C5A3A, 0xD8B074, 0x8E8450, 0x8C6440, 0x6A4A34, 0x483228, 0xA8954E, 0x847C44, 0xE0AE54, 0x6E6E42, 0x545636, 0x70482E, 0xA88058, 0x7C5C40,
                0x3A281E, 0xD2C2A2, 0xAC9878, 0x7E6A50, 0xFFC24A, 0x8CB6A2, 0xFFE9B8, 0x8C7048, 0x7C5426, 0xF6CE84,
            ],
            Scheme::Wild => [
                0xF6F5F0, 0xE6ECEE, 0xD2E0E6, 0xB4CBD8, 0x8FB0C6, 0xFFFFFF, 0xEDEAE0, 0xFFFFFF, 0xDCD9CF, 0x2C6CBC, 0x1F55A0, 0xC78A3E, 0x2A5E9E, 0xF5F3EC,
                0xCB9246, 0x54703E, 0x3B5436, 0xD6AE72, 0xB98038, 0x9A6C40, 0x7A5434, 0x523822, 0xE05A26, 0xC23E1E, 0xF2B436, 0x23252A, 0x17181C, 0x1B1A1C, 0x7E7468, 0x5A5248,
                0x121214, 0xB48354, 0x94683E, 0x6C4A2C, 0xFFB43C, 0x2E7FC8, 0xFFF6E4, 0x7C8A98, 0x5C4632, 0xE6ECEE,
            ],
            Scheme::Moss => [
                0xDCEBEE, 0xC2DBE0, 0xA4C8CE, 0x80ABB2, 0x5C8A92, 0xFFF3D2, 0xF6DDA8, 0xF5F8F6, 0xCFDEDD, 0x9CB3B4, 0x8A9488, 0xA08468, 0x8A7B70, 0xF3F6F4,
                0xB58E68, 0x967456, 0x6E6258, 0xC9A47C, 0x74822F, 0xA57E5C, 0x7C6250, 0x4E4442, 0x5C7A34, 0x44602C, 0x8E9C3E, 0x1F5146, 0x153A34, 0x5C4432, 0xB48E6C, 0x7E6A5C,
                0x1C2A26, 0x7C6450, 0x5C4A3E, 0x3C322C, 0xFFB24A, 0x86C8DC, 0xFFF4DE, 0x64808A, 0x4C5038, 0xCADEE0,
            ],
            Scheme::Bone => [
                0xF2F2F3, 0xE8E8EB, 0xDDDDE2, 0xCFCFD6, 0xBEBEC8, 0xE0202A, 0xB8121C, 0xFFFFFF, 0xE2E2E8, 0xDADAE0, 0xCACAD2, 0xB8B8C2, 0xC4C4CC, 0xFFFFFF,
                0xE2E2E6, 0xD2D2D8, 0xC0C0C8, 0xF0F0F2, 0x3E3E48, 0xD6D6DC, 0xB4B4BE, 0x8C8C98, 0xDC1E28, 0xB3121C, 0xF23A3C, 0x34343C, 0x22222A, 0x26242A, 0xC6C6CE, 0x9A9AA6,
                0x1C1C22, 0xE6E6EA, 0xC6C6CE, 0x9E9EAA, 0xFF3A2A, 0xB8BCC8, 0xFFFFFF, 0x8C8E9E, 0x787080, 0xEEEEF1,
            ],
        };
        Hues(c.map(|v| linear(hex(v))))
    }

    /// How dense the air is, how bright the lamp and the sky are, and whether a night is lit by the
    /// moon (0) or by something golden (1).
    fn weather(self) -> [f32; 5] {
        match self {
            Scheme::Ember => [0.004, 1.55, 0.62, 0.42, 0.35],
            Scheme::Blood => [0.006, 1.30, 0.66, 0.36, 0.25],
            Scheme::Violet => [0.007, 1.35, 0.72, 0.44, 0.00],
            Scheme::Rust => [0.006, 1.25, 0.58, 0.32, 0.35],
            Scheme::Frost => [0.010, 1.02, 0.62, 0.40, 0.00],
            Scheme::Gilded => [0.011, 1.18, 0.52, 0.42, 1.00],
            Scheme::Wild => [0.004, 1.16, 0.58, 0.34, 0.15],
            Scheme::Moss => [0.009, 1.16, 0.60, 0.34, 0.00],
            Scheme::Bone => [0.008, 0.98, 0.56, 0.42, 0.00],
        }
    }
}

pub fn linear(c: Rgb) -> Rgb {
    c.map(|v| v * (v * (v * 0.305_306_01 + 0.682_171_1) + 0.012_522_878))
}

/// Back again, for sheets that are cut in their final colours.
pub fn screen(c: Rgb) -> Rgb {
    c.map(|v| if v <= 0.0 { 0.0 } else { (1.055 * v.powf(1.0 / 2.4) - 0.055).clamp(0.0, 1.0) })
}

/// What the sky is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    /// Wavy curtains, one below the other.
    Bands,
    /// Shards that point away from the sun.
    Rays,
    /// Masses of smoke that hang from above.
    Smoke,
    /// One crumpled sheet.
    Plain,
}

const SKIES: [Sky; 4] = [Sky::Bands, Sky::Rays, Sky::Smoke, Sky::Plain];

/// Grey for sheets that are coloured later: they are cut a little darker, so that edges can be lighter.
const BODY: f32 = 0.86;

pub fn grey(v: f32) -> Paint {
    let c = [v * BODY; 3];
    Paint { edge: [1.0; 3], ..Paint::new(c) }
}

/// The tint that gives such a sheet this colour.
fn dye(c: Rgb) -> Rgb {
    let k = 1.0 / linear([BODY; 3])[0];
    c.map(|v| v * k)
}

struct Range {
    /// Where it stands, without the share of the way that it goes along with.
    u: f32,
    z: f32,
    size: f32,
    body: Arc<Model>,
    cap: Arc<Model>,
    layer: usize,
    rise: Spring,
}

struct Cloud {
    u: f32,
    y: f32,
    z: f32,
    pace: f32,
    size: f32,
    model: Arc<Model>,
    pale: bool,
}

/// How much of the way every row of mountains goes along, and how deep it stands.
const ROWS: [(f32, f32); 3] = [(0.93, -20.5), (0.84, -16.5), (0.68, -12.5)];

/// What the land asks of the sky.
#[derive(Debug, Clone, Copy)]
pub struct Weather {
    pub scheme: Scheme,
    pub sky: Sky,
    /// How sharp the mountains are and how high: from hills to teeth.
    pub wild: f32,
    pub high: f32,
    pub night: f32,
    /// How far he has come: the mountain grows.
    pub near: f32,
    /// Height above the valley: clouds lie below him.
    pub above: f32,
    /// Inside the mountain there is no sky.
    pub cave: f32,
    /// He has a torch with him.
    pub torch: bool,
}

pub struct Air {
    pub hues: Hues,
    pub now: Weather,
    goal: Weather,
    /// Density, lamp, light from above and from below.
    force: [f32; 5],
    skies: [Vec<Arc<Model>>; 4],
    shown: [f32; 4],
    disc: Vec<Arc<Model>>,
    pub sun: [f32; 2],
    rings: [Spring; 4],
    ranges: Vec<Range>,
    clouds: Vec<Cloud>,
    kinds: Vec<Arc<Model>>,
    pub mountain: [Arc<Model>; 3],
    pub flare: f32,
    wide: f32,
    time: f32,
    spin: f32,
    hit: Spring,
    next: [f32; 3],
}

/// A mountain cut from several sheets: its body with folds, and what lies on its top.
/// `wild` makes it sharper. It stands on y = 0.
pub fn mountain(rng: &mut Rng, w: f32, h: f32, wild: f32, folds: usize, edge: f32) -> [Model; 2] {
    // The highest one has its top right in the middle: something may stand on it.
    let top = vec2(if folds > 8 { 0.0 } else { w * 0.10 * rng.signed() }, h);
    // Half of the silhouette, from the top downwards.
    let side = |to: f32, rng: &mut Rng| -> Line {
        let steps = 7 + (wild * 6.0) as usize;
        let mut out = vec![top];
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let slope = t.powf(lerp(1.05, 1.32, wild));
            let base = vec2(lerp(top.x, to, slope), h * (1.0 - t));
            let tooth = h * lerp(0.010, 0.055, wild) * (1.0 - t * 0.6);
            let out_ = to.signum();
            out.push(base + vec2(out_ * tooth * rng.range(-0.9, 0.5), tooth * rng.range(0.1, 1.0)));
            if i < steps {
                out.push(base + vec2(out_ * tooth * rng.range(0.2, 1.3), -tooth * rng.range(0.3, 1.2)));
            }
        }
        out
    };
    let (left, right) = (side(-w * 0.5, rng), side(w * 0.5, rng));
    let mut outline: Line = left.iter().rev().copied().collect();
    outline.extend(right.iter().skip(1));
    outline.push(vec2(w * 0.52, -h * 0.35));
    outline.push(vec2(-w * 0.52, -h * 0.35));
    let mut body = Desk::new(edge);
    body.lay(&outline, 0.0, Paint { low: [0.60; 3], ..grey(0.96) }.of(Stuff::Crumpled));
    // The way of a ridge from the top to its foot.
    let ridge = |to: f32, rng: &mut Rng| -> Line {
        let n = 8;
        (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let zig = if i == 0 { 0.0 } else { w * 0.035 * (0.4 + t) * if i % 2 == 0 { 1.0 } else { -1.0 } * rng.range(0.5, 1.2) };
                vec2(lerp(top.x, to, t.powf(0.9)) + zig, h * (1.0 - t) - if i == n { h * 0.3 } else { 0.0 })
            })
            .collect()
    };
    // The side that lies in the shade, a little inside the outline.
    let mid = ridge(w * 0.07 * rng.signed(), rng);
    let mut dark = mid.clone();
    dark.extend(right.iter().skip(1).rev().map(|p| *p - vec2(edge * 2.0, edge * 2.0)));
    body.lay(&dark, edge * 3.0, Paint { low: [0.42; 3], ..grey(0.66) }.of(Stuff::Crumpled).tilt(0.45, -0.1));
    for i in 0..folds {
        // Ribs of rock that lean on both sides.
        let left_ = i % 2 == 0;
        let s = if left_ { -1.0 } else { 1.0 };
        let start = rng.range(0.22, 0.62);
        let on = &mid[((start * 8.0) as usize).min(6)];
        let foot = vec2(on.x + s * w * rng.range(0.10, 0.27), -h * 0.2);
        let deep = w * rng.range(0.05, 0.11);
        let mut rib = vec![*on];
        for k in 1..5 {
            let t = k as f32 / 5.0;
            rib.push(*on + (foot - *on) * t + vec2(rng.signed() * w * 0.018, rng.signed() * h * 0.012));
        }
        rib.push(foot);
        rib.push(foot + vec2(s * deep * 1.5, 0.0));
        for k in (1..5).rev() {
            let t = k as f32 / 5.0;
            rib.push(*on + (foot - *on) * t + vec2(s * deep * t * rng.range(0.6, 1.3), rng.signed() * h * 0.015));
        }
        let v = if left_ { 0.76 } else { 0.50 };
        body.lay(&rib, edge * (4.0 + i as f32 * 0.8), Paint { low: [v * 0.72; 3], ..grey(v) }.of(Stuff::Crumpled).tilt(s * 0.35, 0.0));
    }
    // Snow, ash or fire on the top: down to a zigzag line, brighter on the side of the lamp.
    let deep = rng.range(0.18, 0.42);
    let cut = |l: &Line| -> Line { l.iter().copied().take_while(|p| p.y > h * (1.0 - deep)).collect() };
    let (l, r) = (cut(&left), cut(&right));
    let mut cap = Desk::new(edge);
    let snow = |a: &Line, b: &Line, rng: &mut Rng| -> Line {
        // Down along `a`, back in teeth to `b`, and up again.
        let (p, q) = (a.last().copied().unwrap_or(top), b.last().copied().unwrap_or(top));
        let mut out: Line = a.clone();
        let n = 4 + rng.below(4);
        let long = rng.range(0.35, 1.0);
        for i in 1..n {
            let t = (i as f32 + 0.22 * rng.signed()) / n as f32;
            let drop = h * deep * long * if i % 2 == 1 { rng.range(0.15, 0.60) } else { rng.range(-0.28, 0.02) };
            out.push(p + (q - p) * t - vec2(0.0, drop));
        }
        out.extend(b.iter().rev());
        out
    };
    let middle: Line = cut(&mid);
    let grow = |l: Line, by: f32| -> Line { l.into_iter().map(|p| vec2(top.x + (p.x - top.x) * by, p.y + edge * 1.5)).collect() };
    let lit = snow(&l, &middle, rng);
    cap.lay(&grow(lit, 1.03), edge * 9.0, grey(1.0).of(Stuff::Rough).tilt(-0.2, 0.2));
    let off = snow(&middle, &r, rng);
    cap.lay(&grow(off, 1.03), edge * 8.0, grey(0.72).of(Stuff::Rough).tilt(0.5, 0.0));
    [body.model(), cap.model()]
}

/// A cloud of layered scallops, flat below.
pub fn cloud(rng: &mut Rng, w: f32, h: f32, edge: f32) -> Model {
    let mut d = Desk::new(edge);
    let layers = 3 + rng.below(2);
    for i in 0..layers {
        let k = 1.0 - i as f32 * 0.22;
        let (lw, lh) = (w * k, h * lerp(1.0, 0.45, i as f32 / layers as f32));
        let shift = rng.signed() * w * 0.10 * i as f32;
        let arch: Line = (0..=14)
            .map(|j| {
                let t = j as f32 / 14.0;
                let bump = 0.65 + 0.35 * noise1(t * 3.1 + rng.range(0.0, 0.2) + i as f32 * 9.0);
                vec2(shift + lerp(lw * 0.5, -lw * 0.5, t), lh * (t * PI).sin().max(0.0).powf(0.6) * bump)
            })
            .collect();
        let line = scallops(&hang(arch, -h * 0.10), 11 + rng.below(6) - i, 0.55, rng);
        let v = lerp(0.70, 1.0, i as f32 / (layers - 1) as f32);
        d.lay(&line, i as f32 * edge * 6.0, Paint { low: [v * 0.82; 3], ..grey(v) }.of(Stuff::Rough));
    }
    d.model()
}

/// Curtains, shards or smoke, `w` wide around the middle, in five greys that become the colours of the sky.
fn sky(kind: Sky, rng: &mut Rng, w: f32, sun: [f32; 2]) -> Vec<Arc<Model>> {
    let edge = 0.07;
    let back = |stuff| {
        let mut d = Desk::new(edge);
        d.lay(&poly(&[(-w, -26.0), (w, -26.0), (w, 34.0), (-w, 34.0)]), 0.0, grey(1.0).of(stuff));
        d.done()
    };
    match kind {
        Sky::Plain => vec![back(Stuff::Crumpled)],
        Sky::Bands => {
            let mut out = vec![back(Stuff::Card)];
            for i in 1..5 {
                let mut d = Desk::new(edge);
                // Folded several times: every colour comes in a few sheets.
                for f in 0..3 {
                    let level = -3.5 + (i - 1) as f32 * 4.4 + f as f32 * 1.5;
                    let (salt, slant) = (rng.range(0.0, 500.0), rng.signed() * 0.10);
                    let mut edge_: Line = (0..=46)
                        .map(|k| {
                            let x = lerp(-w, w, k as f32 / 46.0);
                            let near = ((x - sun[0]) / 9.0).powi(2);
                            // The curtains part around the sun.
                            let part = 3.6 * (-near).exp() * smoothstep(9.0, 0.0, (level - sun[1]).abs());
                            vec2(x, level + slant * x + part + 1.5 * noise1(x * 0.13 + salt) + 0.62 * noise1(x * 0.41 + salt * 1.7) + if k % 2 == 0 { 0.22 } else { -0.22 })
                        })
                        .collect();
                    edge_.push(vec2(w, 36.0));
                    edge_.push(vec2(-w, 36.0));
                    let v = 1.0 - f as f32 * 0.13;
                    d.lay(&edge_, f as f32 * 0.24, Paint { low: [BODY * v; 3], top: [BODY * v * 0.8; 3], ..grey(1.0) });
                }
                out.push(d.done());
            }
            out
        }
        Sky::Rays => {
            let mut out = vec![back(Stuff::Card)];
            for i in 1..4 {
                let mut d = Desk::new(edge);
                let n = 17 + rng.below(6);
                for k in 0..n {
                    let a = (k as f32 + 0.3 * rng.signed()) / n as f32 * TAU;
                    let (half, near, far) = (TAU / n as f32 * rng.range(0.20, 0.34), rng.range(7.5, 11.0) + (3 - i) as f32 * 2.2, 90.0);
                    let at = |a: f32, r: f32| vec2(a.cos() * r, a.sin() * r);
                    let shard = vec![at(a, near), at(a + half * 0.55, near * 1.5), at(a + half * 0.5, near * 1.8), at(a + half, far), at(a - half, far), at(a - half * 0.7, near * 2.1), at(a - half * 0.55, near * 1.7)];
                    let v = rng.range(0.84, 1.0);
                    d.lay(&shard, (k % 3) as f32 * 0.12, Paint { low: [BODY * v; 3], ..grey(v) }.tilt(rng.signed() * 0.3, rng.signed() * 0.3));
                }
                out.push(d.done());
            }
            out
        }
        Sky::Smoke => {
            let mut out = vec![back(Stuff::Card)];
            for i in 1..5 {
                let mut d = Desk::new(edge);
                for f in 0..2 {
                    let level = 0.8 + (i - 1) as f32 * 3.7 + f as f32 * 1.7;
                    let salt = rng.range(0.0, 500.0);
                    let mut line: Line = (0..=30)
                        .map(|k| {
                            let x = lerp(-w, w, k as f32 / 30.0);
                            vec2(x, level + 2.4 * noise1(x * 0.10 + salt) + 1.0 * noise1(x * 0.33 + salt * 3.0))
                        })
                        .collect();
                    line.push(vec2(w, 40.0));
                    line.push(vec2(-w, 40.0));
                    let long = 4.0 * w + 80.0;
                    let round = scallops(&line, (long / rng.range(2.6, 4.2)) as usize, 0.62, rng);
                    let v = 1.0 - f as f32 * 0.16;
                    d.lay(&round, f as f32 * 0.35, Paint { low: [BODY * v; 3], top: [BODY * v * 0.72; 3], ..grey(1.0) }.of(Stuff::Rough));
                }
                out.push(d.done());
            }
            out
        }
    }
}

impl Air {
    /// `aspect` of the picture, `start` of the camera.
    pub fn new(rng: &mut Rng, aspect: f32, weather: Weather, start: f32) -> Self {
        let wide = 17.0 * aspect.max(0.6) + 12.0;
        let sun = [rng.range(0.10, 0.52) * 13.0 * aspect * if rng.chance(0.75) { 1.0 } else { -1.0 }, rng.range(1.5, 6.5)];
        let skies = SKIES.map(|k| sky(k, rng, wide, sun));
        let disc = (0..4)
            .map(|i| {
                let mut d = Desk::new(0.06);
                let r = 5.6 - i as f32 * 1.15;
                let line = if i == 0 { disc(r, 72) } else { blob(rng, r * 1.02, r * 0.98, 40, 0.012) };
                d.lay(&line, 0.0, grey(1.0).of(if i % 2 == 0 { Stuff::Crumpled } else { Stuff::Strips }));
                d.done()
            })
            .collect();
        let kinds = (0..7).map(|_| { let (w, h) = (rng.range(5.0, 9.5), rng.range(1.5, 2.8)); Arc::new(cloud(rng, w, h, 0.045)) }).collect();
        let [body, cap] = mountain(rng, 30.0, 17.0, 0.95, 11, 0.06);
        let mut castle = Desk::new(0.05);
        crown(&mut castle, rng);
        let mut air = Self {
            hues: weather.scheme.hues(),
            now: weather,
            goal: weather,
            force: weather.scheme.weather(),
            skies,
            shown: SKIES.map(|k| f32::from(u8::from(k == weather.sky))),
            disc,
            sun,
            rings: [Spring::default(); 4],
            ranges: Vec::new(),
            clouds: Vec::new(),
            kinds,
            mountain: [Arc::new(body), Arc::new(cap), castle.done()],
            flare: 0.0,
            wide,
            time: 0.0,
            spin: rng.signed(),
            hit: Spring::default(),
            next: [0.0; 3],
        };
        for i in 0..3 {
            air.next[i] = start * (1.0 - ROWS[i].0) - air.reach(i);
        }
        air.grow(rng, start, true);
        for i in 0..11 {
            let model = Arc::clone(&air.kinds[rng.below(7)]);
            let deep = rng.below(3);
            let z = [-23.0, -18.6, -14.6][deep] - 0.13 * i as f32;
            air.clouds.push(Cloud { u: rng.range(-1.0, 1.0) * wide, y: rng.range(2.4, 10.5) * [1.0, 0.85, 0.72][deep], z, pace: rng.range(0.12, 0.40), size: rng.range(0.6, 1.25), model, pale: rng.chance(0.5) });
        }
        air
    }

    /// Half the width of a row of mountains that can be seen.
    fn reach(&self, row: usize) -> f32 {
        self.wide * (16.0 - ROWS[row].1) / 50.0 + 9.0
    }

    pub fn aim(&mut self, weather: Weather) {
        self.goal = weather;
    }

    /// What the weather will be soon.
    pub fn goal(&self) -> Weather {
        self.goal
    }

    /// More mountains on the right, as far as somebody can see.
    fn grow(&mut self, rng: &mut Rng, camera: f32, at_once: bool) {
        for row in 0..3 {
            let (along, z) = ROWS[row];
            let to = camera * (1.0 - along) + self.reach(row);
            while self.next[row] < to {
                let (wild, high) = (self.goal.wild, self.goal.high);
                let w = rng.range(9.0, 17.0) * [1.15, 0.95, 0.80][row];
                let h = (w * rng.range(0.26, 0.40) * (0.5 + 0.75 * wild) * lerp(0.75, 1.35, high)).max(1.0) * [1.25, 1.0, 0.72][row];
                let folds = 3 + rng.below(4);
                let [body, cap] = mountain(rng, w, h, wild, folds, 0.05);
                let rise = if at_once { Spring { x: 1.0, v: 0.0 } } else { Spring::default() };
                self.ranges.push(Range { u: self.next[row] + w * 0.5, z: z - rng.range(0.0, 1.6), size: 1.0, body: Arc::new(body), cap: Arc::new(cap), layer: row, rise });
                self.next[row] += w * rng.range(0.42, 0.66);
            }
        }
        let gone: [f32; 3] = std::array::from_fn(|i| camera * (1.0 - ROWS[i].0) - self.reach(i) - 12.0);
        self.ranges.retain(|r| r.u > gone[r.layer]);
    }

    pub fn step(&mut self, rng: &mut Rng, dt: f32, audio: &BarAudio, camera: f32) {
        self.time += dt;
        self.grow(rng, camera, false);
        let hues = self.goal.scheme.hues();
        let k = 1.0 - (-dt / 1.6_f32).exp();
        self.hues = self.hues.mix(&hues, k);
        for (v, t) in self.force.iter_mut().zip(self.goal.scheme.weather()) {
            ease(v, t, 1.6, dt);
        }
        let g = self.goal;
        for (v, t, tau) in [(&mut self.now.night, g.night, 2.6), (&mut self.now.near, g.near, 6.0), (&mut self.now.above, g.above, 5.0), (&mut self.now.cave, g.cave, 0.7), (&mut self.now.wild, g.wild, 2.0), (&mut self.now.high, g.high, 2.0)] {
            ease(v, t, tau, dt);
        }
        (self.now.scheme, self.now.sky) = (g.scheme, g.sky);
        for (i, v) in self.shown.iter_mut().enumerate() {
            let goal = f32::from(u8::from(SKIES[i] == g.sky));
            *v += (goal - *v).clamp(-dt / 2.2, dt / 2.2);
        }
        if audio.kick {
            self.hit.v += 2.6 + audio.bass * 3.0;
        }
        self.hit.step(0.0, 1.9, 0.42, dt);
        for (i, r) in self.rings.iter_mut().enumerate() {
            r.step(audio.bands[2 + i * 7].min(1.2) * 0.8 + self.hit.x * 0.10, 3.2 - i as f32 * 0.3, 0.5, dt);
        }
        self.spin += dt * (0.010 + 0.05 * audio.loud * audio.mid);
        for r in &mut self.ranges {
            r.rise.step(1.0, 0.55, 0.62, dt);
        }
        for c in &mut self.clouds {
            c.u -= c.pace * dt * (1.0 + audio.loud);
        }
        ease(&mut self.flare, 0.0, 0.35, dt);
    }

    /// Height of the horizon seen from the camera.
    fn horizon(&self) -> f32 {
        -1.4 - 2.6 * self.now.above
    }

    pub fn draw(&self, film: &mut Film, audio: &BarAudio) {
        let c = &self.hues;
        let night = self.now.night;
        let [dense, lamp, above, below, warm] = self.force;
        let dark = lerp(1.0, 0.34, night);
        let moon = mix_rgb([0.62, 0.74, 1.0], [1.0, 0.70, 0.38], warm);
        // A golden night is a box with a lamp inside: what is far away glows, what is near is dark.
        let boxed = smoothstep(0.5, 1.0, warm) * night;
        let deep = |c: Rgb, dim: f32, glow: f32| -> Rgb {
            let k = lerp(lerp(1.0, dim, night), glow, boxed);
            let gold = [1.0, 0.80, 0.44];
            std::array::from_fn(|i| c[i] * lerp(1.0, gold[i], boxed) * k)
        };
        let cool = |c: Rgb, k: f32| -> Rgb { std::array::from_fn(|i| c[i] * lerp(1.0, moon[i], night * 0.8) * k) };
        film.lamp.color = cool(c[Hue::Lamp], lamp * lerp(1.0, 0.62, night) * (1.0 + 0.10 * self.hit.x + self.flare * 1.6));
        film.above = cool(c[Hue::Above], above * dark.sqrt() * 1.5);
        film.below = cool(c[Hue::Below], below * dark.sqrt() * 1.5);
        film.haze = cool(c[Hue::Haze], lerp(dark, 0.86, boxed) * 0.9);
        // The air begins right behind the road: whoever stands there is clearer than the hills.
        film.dense = dense * 1.9 + 0.008;
        film.clear = film.eye.at.z + 2.2;
        let (ex, ey) = (film.eye.at.x, film.eye.at.y);
        #[cfg(feature = "workbench")]
        if let Some(k) = super::bench::bare() {
            (film.haze, film.dense) = ([k; 3], 0.0);
            return;
        }
        if self.now.cave > 0.97 {
            return;
        }
        let flat = Quat::default();
        // The sky, one curtain in front of the other.
        for (kind, sheets) in self.skies.iter().enumerate() {
            let shown = self.shown[kind];
            if shown <= 0.0 {
                continue;
            }
            // A new sky comes down like a stage curtain, the old one goes up.
            let lift = (1.0 - smoothstep(0.0, 1.0, shown)) * 42.0;
            for (i, m) in sheets.iter().enumerate() {
                let tint = deep(dye(c.0[(Hue::Sky0 as usize + i).min(Hue::Sky4 as usize)]), 0.30, 1.05 - 0.10 * i as f32);
                let z = -34.0 + i as f32 * 0.85 + kind as f32 * 0.03;
                let tone = Tone { fibre: 0.22, seed: i as f32 * 0.17, ..Tone::tint(tint) };
                let sway = (self.time * 0.11 + i as f32 * 1.9).sin() * 0.7;
                let place = if SKIES[kind] == Sky::Rays && i > 0 {
                    let a = self.spin * if i % 2 == 0 { 1.0 } else { -0.7 } + i as f32;
                    let k = 1.0 + 0.05 * self.rings[i].x;
                    Place::new(v3(ex + self.sun[0], ey + self.sun[1] + lift, z), Quat::about(v3(0.0, 0.0, 1.0), a), k)
                } else if i == 0 {
                    if shown < 0.5 {
                        continue;
                    }
                    Place::new(v3(ex, ey, z - 0.4), flat, 1.0)
                } else {
                    let pull = -0.35 * self.rings[(i - 1) % 4].x;
                    Place::new(v3(ex + sway, ey + lift + pull, z), flat, 1.0)
                };
                film.put(m, &place, &tone);
            }
        }
        // Sun or moon: rings that come forward with the sound.
        for (i, m) in self.disc.iter().enumerate() {
            let k = i as f32 / 3.0;
            let tint = dye(mix_rgb(c[Hue::Disc], c[Hue::Disc2], if i % 2 == 0 { k * 0.5 } else { 0.35 + k * 0.4 })).map(|v| v * lerp(1.0, lerp(0.85, 1.25, boxed), night));
            let push = 0.12 + 0.55 * i as f32 + 0.75 * self.rings[i].x.max(0.0);
            let size = 1.0 + 0.045 * self.rings[i].x + 0.015 * self.hit.x;
            let place = Place::new(v3(ex + self.sun[0], ey + self.sun[1], -29.9 + push), Quat::about(v3(0.0, 0.0, 1.0), self.spin * (i as f32 - 1.0) * 1.6), size);
            let shine = tint.map(|v| v * 1.12);
            film.put(m, &place, &Tone { fibre: 0.32, seed: 0.3 + k, ..Tone::tint(shine) });
        }
        // The mountain he wants to climb.
        let near = self.now.near;
        let base = ey + self.horizon();
        let size = lerp(0.30, 1.06, smoothstep(0.0, 1.0, near));
        let gx = ex + (film.view[0] + film.view[1]) * 0.0 + self.sun[0].signum() * lerp(-9.0, -5.5, near) * (film.aspect / 1.78).clamp(0.5, 1.4);
        let gy = base - 1.8 - 5.0 * self.now.above * near;
        for (i, m) in self.mountain.iter().enumerate() {
            let hue = [c[Hue::Goal], c[Hue::Cap], c[Hue::Goal].map(|v| v * 0.55)][i];
            let place = Place::new(v3(gx, gy, -26.5 + i as f32 * 0.02), flat, size);
            film.put(m, &place, &Tone { fibre: 0.30, ..Tone::tint(deep(dye(hue), 0.42, 0.62)) });
        }
        // Mountains that move with the frequencies.
        for r in &self.ranges {
            let (along, _) = ROWS[r.layer];
            let x = ex * along + r.u;
            let beat = audio.bands[(4 + r.layer * 8 + (r.u.abs() * 0.7) as usize % 6).min(31)];
            let y = base - 0.9 - r.layer as f32 * 0.75 - (1.0 - r.rise.x) * 9.0 - self.now.above * (0.6 + r.layer as f32 * 1.6);
            let place = Place::stretched(v3(x, y, r.z), flat, v3(r.size, r.size * (1.0 + 0.10 * beat), 1.0));
            let hue = c.0[Hue::Far0 as usize + r.layer];
            film.put(&r.body, &place, &Tone { fibre: 0.36, seed: (r.u * 0.137).fract().abs(), ..Tone::tint(deep(dye(hue), 0.36, 0.60 - 0.14 * r.layer as f32)) });
            film.put(&r.cap, &place, &Tone { fibre: 0.5, ..Tone::tint(deep(dye(mix_rgb(c[Hue::Cap], hue, 0.22 + 0.18 * r.layer as f32)), 0.45, 0.72 - 0.14 * r.layer as f32)) });
        }
        let half = self.wide * 0.9;
        for (i, cl) in self.clouds.iter().enumerate() {
            let along = 0.90 - 0.05 * (i % 3) as f32;
            let k = (16.0 - cl.z) / 50.0;
            let span = half * k + 7.0;
            let u = (cl.u - ex * (1.0 - along) + span).rem_euclid(span * 2.0) - span;
            // High up the clouds lie below him.
            let y = base + lerp(cl.y + 1.0, cl.y * 0.42 - 2.4, self.now.above);
            let tint = deep(dye(if cl.pale { c[Hue::Cloud2] } else { c[Hue::Cloud] }), 0.36, 0.66);
            film.put(&cl.model, &Place::new(v3(ex + u, y + 0.12 * (self.time * 0.4 + i as f32).sin(), cl.z), flat, cl.size), &Tone { fibre: 0.4, seed: i as f32 * 0.09, ..Tone::tint(tint) });
        }
    }

    /// The lamp of the theatre: up on the left, it swings a little with the hardest beats.
    pub fn lamp(&self, film: &Film) -> Lamp {
        let eye = film.eye;
        let [r, u, f] = eye.axes();
        let swing = 0.35 * self.hit.x;
        Lamp { at: eye.at + r * (swing - 8.0) + u * (8.5 + 0.2 * swing) - f * 3.0, look: eye.at + f * 24.0, color: film.lamp.color, wide: 1.15 }
    }

}

/// Towers on the highest peak, so that everybody can see where the way ends.
fn crown(d: &mut Desk, rng: &mut Rng) {
    for i in 0..5 {
        let x = (i as f32 - 2.0) * 0.42 + 0.1 * rng.signed();
        let h = [0.9, 1.5, 2.3, 1.4, 0.8][i] * rng.range(0.85, 1.15);
        d.on(lay(x, 17.0 - 1.35 * x.abs() - 0.3).z(-0.10 + 0.03 * (i % 2) as f32), |d| {
            d.lay(&poly(&[(-0.15, -0.9), (0.15, -0.9), (0.13, h), (0.21, h), (0.0, h + 0.62), (-0.21, h), (-0.13, h)]), 0.0, grey(0.8));
        });
    }
}

/// Frames cut out of the sheets in front of the stage: the camera looks through them.
pub struct Border {
    sheets: Vec<Arc<Model>>,
    push: [Spring; 5],
}

/// How the holes in the frame were cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hole {
    /// Broken out with a hammer.
    Jagged,
    /// Arches inside arches.
    Arch,
    /// Torn cardboard.
    Torn,
    /// The mouth of a cave: teeth of stone.
    Teeth,
    /// Branches and thorns.
    Thorns,
}

impl Border {
    /// `half`: half the size of the picture one metre in front of the camera.
    pub fn new(rng: &mut Rng, hole: Hole, half: [f32; 2]) -> Self {
        let sheets = (0..4)
            .map(|i| {
                // The nearest sheet has the largest hole.
                let far = FRAME + i as f32 * 0.55;
                let (w, h) = (half[0] * far, half[1] * far);
                let open = 1.055 - i as f32 * 0.036;
                let (rx, ry) = (w * open * 0.985, h * open * 0.97);
                let mut d = Desk::new(0.022);
                // Large enough to cover the picture when the hole has become small.
                let out = poly(&[(-w * 3.6, -h * 3.0), (w * 3.6, -h * 3.0), (w * 3.6, h * 3.0), (-w * 3.6, h * 3.0)]);
                let corner = |k: f32| -> Line {
                    // A box with cut corners, against the clock from the lower right.
                    let c = h * k;
                    poly(&[(rx - c, -ry), (rx, -ry + c), (rx, ry - c), (rx - c, ry), (-rx + c, ry), (-rx, ry - c), (-rx, -ry + c), (-rx + c, -ry)])
                };
                let line = match hole {
                    Hole::Jagged => {
                        let base = split(&corner(0.16), 0.30 * h);
                        base.iter().enumerate().map(|(k, p)| *p + vec2(rng.signed(), rng.signed()) * (h * 0.055) + p.normalized() * (h * if k % 2 == 0 { 0.035 } else { -0.03 })).collect()
                    }
                    Hole::Arch => {
                        let mut l = poly(&[(-rx * 0.99, -ry * 1.4), (rx * 0.99, -ry * 1.4)]);
                        let rise = ry * 0.95;
                        l.extend((0..=28).map(|k| {
                            let a = k as f32 / 28.0 * PI;
                            vec2(a.cos() * rx * 0.99, ry - rise + a.sin().max(0.0).powf(0.72) * rise)
                        }));
                        l
                    }
                    Hole::Torn => torn(&split(&corner(0.22), 0.4 * h), rng, h * 0.045),
                    Hole::Teeth => {
                        let base = split(&corner(0.24), 0.17 * h);
                        base.iter().enumerate().map(|(k, p)| if k % 2 == 0 { *p } else { *p - p.normalized() * (h * rng.range(0.03, 0.15)) }).collect()
                    }
                    Hole::Thorns => {
                        let base = split(&corner(0.20), 0.10 * h);
                        base.iter().enumerate().map(|(k, p)| *p - p.normalized() * (h * if k % 3 == 1 { rng.range(0.05, 0.14) } else { rng.range(-0.02, 0.02) }) + vec2(rng.signed(), rng.signed()) * h * 0.01).collect()
                    }
                };
                let stuff = match hole {
                    Hole::Torn => Stuff::Strips,
                    Hole::Teeth => Stuff::Crumpled,
                    _ => Stuff::Card,
                };
                if hole == Hole::Torn {
                    // The white inside of the cardboard shows along the hole.
                    let k = 0.03 * h;
                    let inner: Line = line.iter().map(|p| *p - p.normalized() * (k * rng.range(0.4, 1.4))).collect();
                    d.lay_open(&out, &[inner], -0.02, Paint::new([0.98; 3]).of(Stuff::Rough));
                }
                d.lay_open(&out, &[line], 0.0, Paint { edge: [1.0; 3], ..grey(1.0) }.of(stuff));
                d.done()
            })
            .collect();
        Self { sheets, push: [Spring::default(); 5] }
    }

    pub fn step(&mut self, dt: f32, audio: &BarAudio) {
        for (i, p) in self.push.iter_mut().enumerate() {
            if audio.kick {
                p.v += 0.9 + 0.5 * audio.bass;
            }
            p.step(0.0, 2.6 - i as f32 * 0.25, 0.42, dt);
        }
    }

    /// `open`: 0 far outside the picture, 1 in its place. `shut`: 1 when only `him` is still seen.
    pub fn draw(&self, film: &mut Film, hues: &Hues, night: f32, open: f32, shut: f32, him: V3) {
        if open <= 0.01 {
            return;
        }
        let [r, u, f] = film.eye.axes();
        let q = turn_of(r, u, f);
        let to = him - film.eye.at;
        let way = (r * to.dot(r) + u * to.dot(u)) * (shut / to.dot(f).max(1.0));
        for (i, m) in self.sheets.iter().enumerate() {
            let far = FRAME + i as f32 * 0.55;
            let hue = mix_rgb(hues[Hue::Frame0], hues[Hue::Frame2], i as f32 / 3.0);
            let small = 0.63 - 0.065 * i as f32;
            let size = 1.0 + (1.0 - open) * (0.35 + 0.1 * i as f32) + 0.012 * self.push[i].x;
            let place = Place(q).at(film.eye.at + (f + way) * far, [size * lerp(1.0, small * 0.80, shut), size * lerp(1.0, small, shut)]);
            film.put_light(m, &place, &Tone { fibre: 1.9, seed: 0.1 + i as f32 * 0.21, ..Tone::tint(dye(hue).map(|v| v * lerp(1.0, 0.55, night))) });
        }
    }
}

/// Distance of the nearest sheet of the frame.
const FRAME: f32 = 6.2;

fn turn_of(r: V3, u: V3, f: V3) -> [[f32; 4]; 3] {
    [[r.x, u.x, -f.x, 0.0], [r.y, u.y, -f.y, 0.0], [r.z, u.z, -f.z, 0.0]]
}

trait At {
    fn at(self, p: V3, size: [f32; 2]) -> Place;
}

impl At for Place {
    fn at(self, p: V3, size: [f32; 2]) -> Place {
        let m = self.0;
        Place(std::array::from_fn(|i| [m[i][0] * size[0], m[i][1] * size[1], m[i][2], p.arr()[i]]))
    }
}

/// More points along a line, about `step` apart.
pub fn split(l: &[egui::Vec2], step: f32) -> Line {
    let n = l.len();
    (0..n)
        .flat_map(|i| {
            let (a, b) = (l[i], l[(i + 1) % n]);
            let k = ((b - a).length() / step).round().max(1.0) as usize;
            (0..k).map(move |j| a + (b - a) * (j as f32 / k as f32))
        })
        .collect()
}
