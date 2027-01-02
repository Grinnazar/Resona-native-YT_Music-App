//! One picture of the paper story, as a list of sheets for the graphics card.

use std::sync::Arc;

use super::grain::Grain;
use super::paper::Model;
use crate::progress_bar::scene::rng::Rgb;
pub use crate::tale::neon::space::{Place, Quat, V3, v3};

/// Where the camera stands and what it looks at; y points up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eye {
    pub at: V3,
    pub look: V3,
    /// Tilt of the head.
    pub roll: f32,
    /// Height of the view as an angle.
    pub open: f32,
}

impl Default for Eye {
    fn default() -> Self {
        Self { at: v3(0.0, 3.0, 16.0), look: v3(0.0, 3.0, 0.0), roll: 0.0, open: 0.66 }
    }
}

pub const NEAR: f32 = 1.0;
pub const FAR: f32 = 140.0;

/// Right, up and ahead of somebody who looks from one point to another.
pub fn axes(from: V3, to: V3, roll: f32) -> [V3; 3] {
    let f = (to - from).unit();
    let side = f.cross(v3(0.0, 1.0, 0.0));
    let r = if side.len() > 1e-3 { side.unit() } else { v3(1.0, 0.0, 0.0) };
    let u = r.cross(f);
    let (s, c) = roll.sin_cos();
    [r * c + u * s, u * c - r * s, f]
}

/// From the world to a picture, column by column. `half`: size of the view one metre ahead,
/// `mid`: where its middle is.
pub fn matrix(at: V3, [r, u, f]: [V3; 3], half: [f32; 2], mid: [f32; 2], near: f32, far: f32) -> [f32; 16] {
    let row = |v: V3, k: f32| [v.x * k, v.y * k, v.z * k, -v.dot(at) * k];
    let w = row(f, 1.0);
    let part = |v: V3, half: f32, mid: f32| {
        let a = row(v, 1.0 / half);
        std::array::from_fn::<f32, 4, _>(|i| a[i] - w[i] * mid / half)
    };
    let (x, y) = (part(r, half[0], mid[0]), part(u, half[1], mid[1]));
    let (a, b) = ((far + near) / (far - near), -2.0 * far * near / (far - near));
    let z: [f32; 4] = std::array::from_fn(|i| a * w[i] + if i == 3 { b } else { 0.0 });
    let m = [x, y, z, w];
    std::array::from_fn(|i| m[i % 4][i / 4])
}

impl Eye {
    pub fn axes(&self) -> [V3; 3] {
        axes(self.at, self.look, self.roll)
    }

    /// Half the size of the view one metre ahead.
    pub fn half(&self, aspect: f32) -> [f32; 2] {
        let k = (self.open * 0.5).tan();
        [k * aspect, k]
    }

    pub fn matrix(&self, aspect: f32) -> [f32; 16] {
        matrix(self.at, self.axes(), self.half(aspect), [0.0; 2], NEAR, FAR)
    }

    /// The part of the world at depth `z` that can be seen: left, right, bottom, top.
    pub fn sees(&self, aspect: f32, z: f32) -> [f32; 4] {
        let [r, u, f] = self.axes();
        let [hx, hy] = self.half(aspect);
        let mut out = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let d = f + r * (x * hx) + u * (y * hy);
            let far = if d.z < -0.05 { (z - self.at.z) / d.z } else { 200.0 };
            let p = self.at + d * far.clamp(0.0, 200.0);
            out = [out[0].min(p.x), out[1].max(p.x), out[2].min(p.y), out[3].max(p.y)];
        }
        out
    }
}

/// The lamp that casts all shadows.
#[derive(Debug, Clone, Copy)]
pub struct Lamp {
    pub at: V3,
    pub look: V3,
    pub color: Rgb,
    /// Its radius: the larger, the softer the shadows.
    pub wide: f32,
}

impl Default for Lamp {
    fn default() -> Self {
        Self { at: v3(-7.0, 11.0, 18.0), look: v3(0.0, 2.0, -12.0), color: [1.0; 3], wide: 1.0 }
    }
}

/// A small light that casts none.
#[derive(Debug, Clone, Copy, Default)]
pub struct Light {
    pub at: V3,
    pub reach: f32,
    pub color: Rgb,
}

pub const LIGHTS: usize = 8;

/// How the graphics card reads the numbers of a sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// Stiff: a place in the world.
    Stiff,
    /// Only the part on one side of a line; the other one is somewhere else.
    Half,
    /// Follows a chain of points: capes, ropes, necks.
    Chain,
}

/// How one sheet differs from others that were cut from the same model.
#[derive(Debug, Clone, Copy)]
pub struct Tone {
    pub tint: Rgb,
    /// White flash.
    pub flash: f32,
    /// How far it bends in the wind.
    pub bend: f32,
    pub glow: f32,
    /// Size of its fibres, and which part of the paper it was cut from.
    pub fibre: f32,
    pub seed: f32,
}

impl Default for Tone {
    fn default() -> Self {
        Self { tint: [1.0; 3], flash: 0.0, bend: 0.0, glow: 1.0, fibre: 1.0, seed: 0.0 }
    }
}

impl Tone {
    pub fn tint(c: Rgb) -> Self {
        Self { tint: c, ..Self::default() }
    }

    fn rows(&self) -> [[f32; 4]; 2] {
        let t = self.tint;
        [[t[0], t[1], t[2], self.flash], [self.bend, self.glow, self.fibre, self.seed]]
    }
}

/// The margin around somebody who was cut out of a lighter sheet: he stands out from everything behind him.
#[derive(Debug, Clone, Copy)]
pub struct Rim {
    pub color: Rgb,
    /// In metres.
    pub wide: f32,
    pub glow: f32,
}

/// How far behind somebody his margin is, so that it never lies on top of him.
const RIM: f32 = 0.17;

/// Numbers of a stiff sheet and of a half one.
pub const STIFF: usize = 5;
pub const HALF: usize = 6;

#[derive(Clone)]
pub struct Piece {
    pub model: Arc<Model>,
    pub way: Way,
    /// Where its numbers begin.
    pub row: usize,
    /// What is close to the camera is drawn first.
    pub near: f32,
    /// Whether it casts a shadow.
    pub casts: bool,
}

/// Paper in the air: shreds, leaves, snow. Tumbles by itself.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Bit {
    pub at: [f32; 3],
    pub size: f32,
    /// Two angles of its tumbling, its shape and a number of its own.
    pub turn: [f32; 2],
    pub kind: f32,
    pub seed: f32,
    /// Colour, and how much of it is light.
    pub color: [f32; 4],
}

/// Shapes of a [`Bit`], see `bit.frag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Shred = 0,
    Leaf = 1,
    Flake = 2,
    Dot = 3,
    Feather = 4,
    /// A long thin sliver, for rain.
    Streak = 5,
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
    pub color: [f32; 4],
}

/// Looks of a [`Glow`], see `glow.frag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Air {
    /// Soft light around a flame.
    Halo = 0,
    /// A line with a hot core.
    Beam = 1,
    /// A small hot spark, stretched along its way.
    Spark = 2,
    /// A ring that grows.
    Ring = 3,
    /// A wide shaft of light from a to b.
    Shaft = 4,
}

impl Glow {
    pub fn new(kind: Air, at: V3, r: f32, color: Rgb) -> Self {
        Self::line(kind, at, at, r, color)
    }

    pub fn line(kind: Air, a: V3, b: V3, r: f32, color: Rgb) -> Self {
        Self { a: a.arr(), r, b: b.arr(), kind: kind as u8 as f32, color: [color[0], color[1], color[2], 1.0] }
    }
}

/// How the finished picture is treated.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub exposure: f32,
    pub bloom: f32,
    pub vignette: f32,
    /// Colours: 1 as they are, 0 grey.
    pub vivid: f32,
    /// A picture in two colours for the hardest hits, from 0 to 1.
    pub punch: f32,
    pub ink: [Rgb; 2],
}

impl Default for Look {
    fn default() -> Self {
        Self { exposure: 1.0, bloom: 1.0, vignette: 0.5, vivid: 1.0, punch: 0.0, ink: [[0.03, 0.02, 0.03], [0.93, 0.10, 0.06]] }
    }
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
    pub eye: Eye,
    pub lamp: Lamp,
    /// Light from below and from above.
    pub below: Rgb,
    pub above: Rgb,
    /// Colour of the air, how dense it is and where it begins.
    pub haze: Rgb,
    pub dense: f32,
    pub clear: f32,
    pub wind: f32,
    pub lights: Vec<Light>,
    pub pieces: Vec<Piece>,
    pub rows: Vec<[f32; 4]>,
    pub bits: Vec<Bit>,
    pub glows: Vec<Glow>,
    pub look: Look,
    /// Middle and half size of the title, from 0 to 1.
    pub title: [f32; 4],
    pub grain: Arc<Grain>,
    /// Part of the world where somebody can see it: left, right.
    pub view: [f32; 2],
    /// Everything put on the film gets this margin.
    pub rim: Option<Rim>,
}

impl Film {
    /// Empty again, but keeps its memory.
    pub fn reset(&mut self) {
        let mut old = std::mem::take(self);
        old.pieces.clear();
        old.rows.clear();
        old.bits.clear();
        old.glows.clear();
        old.lights.clear();
        *self = Self { pieces: old.pieces, rows: old.rows, bits: old.bits, glows: old.glows, lights: old.lights, grain: old.grain, ..Self::default() };
    }

    /// Is any part of something of this size at this place in the picture?
    pub fn shows(&self, at: V3, reach: f32) -> bool {
        let far = (self.eye.at.z - at.z).max(0.5) * (self.eye.open * 0.5).tan() * self.aspect.max(0.1);
        (at.x - self.eye.at.x).abs() < far * 1.12 + reach + 1.5
    }

    fn push(&mut self, model: &Arc<Model>, way: Way, near: f32, casts: bool) {
        if !model.triangles.is_empty() {
            self.pieces.push(Piece { model: Arc::clone(model), way, row: self.rows.len(), near, casts });
        }
    }

    pub fn put(&mut self, model: &Arc<Model>, place: &Place, tone: &Tone) {
        let at = place.point(V3::default());
        let size = place.0.iter().map(|r| r[0].abs().max(r[1].abs())).fold(0.0, f32::max);
        if !self.shows(at, model.reach * size) {
            return;
        }
        self.push(model, Way::Stiff, at.z, true);
        self.rows.extend(tone.rows());
        self.rows.extend(place.0);
        if let Some(rows) = self.margin(model, Way::Stiff, at.z, tone) {
            self.rows.extend(rows);
            self.rows.extend(place.0);
        }
    }

    /// Begins the margin of what was put there last, if it has one.
    fn margin(&mut self, model: &Arc<Model>, way: Way, near: f32, tone: &Tone) -> Option<[[f32; 4]; 2]> {
        let (r, m) = (self.rim?, model.rim()?);
        self.push(m, way, near - RIM, false);
        Some([[r.color[0], r.color[1], r.color[2], -r.wide], [tone.bend, r.glow, 1.0, tone.seed]])
    }

    /// Without a shadow.
    pub fn put_light(&mut self, model: &Arc<Model>, place: &Place, tone: &Tone) {
        let n = self.pieces.len();
        self.put(model, place, tone);
        if let Some(p) = self.pieces.get_mut(n) {
            p.casts = false;
        }
    }

    /// Only what lies on the side of the line `x * a + y * b > c` in the model. The cut shows `white` metres of torn paper.
    pub fn half(&mut self, model: &Arc<Model>, place: &Place, tone: &Tone, line: [f32; 3], white: f32) {
        let line = [line[0], line[1], line[2], white];
        self.push(model, Way::Half, place.0[2][3], true);
        self.rows.extend(tone.rows());
        self.rows.extend(place.0);
        self.rows.push(line);
        if let Some(rows) = self.margin(model, Way::Half, place.0[2][3], tone) {
            self.rows.extend(rows);
            self.rows.extend(place.0);
            self.rows.push(line);
        }
    }

    /// Bends a model along points; x from 0 to 1 is the way, y is stretched by the fourth number.
    pub fn chain(&mut self, model: &Arc<Model>, points: &[[f32; 4]], z: f32, tone: &Tone) {
        if points.len() < 2 {
            return;
        }
        self.push(model, Way::Chain, points[0][2] + z, true);
        self.rows.extend(tone.rows());
        self.rows.push([points.len() as f32, z, 0.0, 0.0]);
        self.rows.extend_from_slice(points);
        if let Some(rows) = self.margin(model, Way::Chain, points[0][2] + z, tone) {
            self.rows.extend(rows);
            self.rows.push([points.len() as f32, z, 0.0, 0.0]);
            self.rows.extend_from_slice(points);
        }
    }

    pub fn light(&mut self, at: V3, reach: f32, color: Rgb) {
        if self.lights.len() < LIGHTS && reach > 0.0 && self.shows(at, reach) {
            self.lights.push(Light { at, reach, color });
        }
    }

    pub fn bit(&mut self, shape: Shape, at: V3, size: f32, turn: [f32; 2], seed: f32, color: Rgb, light: f32) {
        if self.shows(at, size) {
            self.bits.push(Bit { at: at.arr(), size, turn, kind: shape as u8 as f32, seed, color: [color[0], color[1], color[2], light] });
        }
    }

    /// Ready to be shown: what is close first, because it hides the rest.
    pub fn close(&mut self) {
        self.pieces.sort_by(|a, b| b.near.total_cmp(&a.near));
    }
}

#[cfg(test)]
impl Film {
    /// Every number is a number, and the graphics card has room for all of it.
    pub fn check(&self, what: &str) {
        fn fine<T>(list: &[T], name: &str, what: &str) {
            let n = std::mem::size_of_val(list) / 4;
            let numbers = unsafe { std::slice::from_raw_parts(list.as_ptr().cast::<f32>(), n) };
            assert!(numbers.iter().all(|v| v.is_finite()), "{what}: {name} is not finite");
        }
        fine(&self.rows, "a sheet", what);
        fine(&self.bits, "a shred", what);
        fine(&self.glows, "a light in the air", what);
        fine(&self.lights, "a small lamp", what);
        fine(&[self.lamp.at.with(self.lamp.wide), self.lamp.look.with(self.dense)], "the lamp", what);
        fine(&[self.below, self.above, self.haze, self.lamp.color], "the air", what);
        let e = self.eye;
        fine(&[e.at.with(e.roll), e.look.with(e.open)], "the camera", what);
        assert!((e.look - e.at).len() > 0.01 && e.open > 0.1 && e.open < 2.0, "{what}: {e:?}");
        for p in &self.pieces {
            let need = match p.way {
                Way::Stiff => STIFF,
                Way::Half => HALF,
                Way::Chain => 3 + self.rows.get(p.row + 2).map_or(0, |r| r[0] as usize),
            };
            assert!(p.row + need <= self.rows.len(), "{what}: a sheet without a place");
        }
        let rows = self.rows.len() + (std::mem::size_of_val(&self.bits[..]) + std::mem::size_of_val(&self.glows[..])) / 16;
        assert!(rows <= super::gpu::ROOM, "{what}: {rows} rows");
        assert!(self.pieces.len() < 2500, "{what}: {} sheets", self.pieces.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matrix_puts_what_the_eye_looks_at_in_the_middle() {
        let eye = Eye { at: v3(2.0, 5.0, 16.0), look: v3(3.0, 2.0, -4.0), roll: 0.1, open: 0.7 };
        let m = eye.matrix(1.7);
        let see = |p: V3| {
            let q = p.with(1.0);
            let r: [f32; 4] = std::array::from_fn(|i| (0..4).map(|j| m[j * 4 + i] * q[j]).sum());
            [r[0] / r[3], r[1] / r[3], r[2] / r[3]]
        };
        let a = see(eye.look);
        assert!(a[0].abs() < 1e-4 && a[1].abs() < 1e-4 && a[2] > -1.0 && a[2] < 1.0, "{a:?}");
        let [l, r, lo, hi] = Eye::default().sees(1.5, 0.0);
        let k = (Eye::default().open * 0.5).tan() * 16.0;
        assert!((r - 1.5 * k).abs() < 1e-3 && (l + r).abs() < 1e-3 && (hi - lo - 2.0 * k).abs() < 1e-3, "{l} {r} {lo} {hi}");
    }
}
