//! What one picture of the story consists of: things to print, one over the other. The story only
//! writes this list; [`super::gpu`] prints it as sharp as the screen is.
//!
//! The picture is always 1000 units high, y points down.

use std::ops::Range;
use std::sync::Arc;

use egui::{vec2, Vec2};

use super::press::{Plate, Press};
use crate::progress_bar::scene::rng::Rgb;

/// Height of every picture in its own units.
pub const TALL: f32 = 1000.0;

pub const fn rgb(c: u32) -> Rgb {
    [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

/// Colour and how much of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tint(pub Rgb, pub f32);

impl From<Rgb> for Tint {
    fn from(c: Rgb) -> Self {
        Self(c, 1.0)
    }
}

/// One small thing with soft edges, see `mark.frag` for what the numbers mean.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mark(pub [[f32; 4]; 4]);

/// Corner of a filled shape.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Corner {
    pub at: [f32; 2],
    pub color: [f32; 4],
}

const LINE: f32 = 0.0;
const GLOW: f32 = 1.0;
const GLINT: f32 = 2.0;
const RING: f32 = 3.0;
const LEAF: f32 = 4.0;
const PRINT: f32 = 5.0;
const SHARD: f32 = 6.0;
const ORB: f32 = 7.0;

/// The five worlds, each with a shader of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    Dunes,
    Lake,
    Court,
    Canal,
    Deep,
}

impl Place {
    pub const COUNT: usize = 5;
}

pub const KNOBS: usize = 32;

/// The ground a world stands on, and everything its shader wants to know.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Land {
    pub place: Place,
    pub knobs: [[f32; 4]; KNOBS],
}

impl Land {
    pub fn new(place: Place) -> Self {
        let mut knobs = [[0.0; 4]; KNOBS];
        knobs[0] = [0.0, TALL, 0.0, 0.0];
        Self { place, knobs }
    }

    pub fn color(&mut self, i: usize, c: Rgb, w: f32) {
        self.knobs[i] = [c[0], c[1], c[2], w];
    }
}

/// Where we look: the middle of the view, how close, and how much the head is tilted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eye {
    pub at: Vec2,
    pub zoom: f32,
    pub roll: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Land(usize),
    Marks(Range<usize>),
    Shapes(Range<usize>),
}

/// Things that are printed together.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub part: Part,
    pub eye: Eye,
    /// 0 = the whole picture, 1 = only where the new print has come through already.
    pub fresh: bool,
    /// Mirrored in water: height of the water line, size of the waves; 0 = not mirrored.
    pub mirror: [f32; 2],
}

/// How a new print comes through the old one.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Reveal {
    /// Middle of it, in picture units.
    pub at: [f32; 2],
    /// 0 = only the old print, 1 = only the new one.
    pub k: f32,
    /// 0 rings, 1 brush strokes from the side, 2 ink that soaks through.
    pub kind: f32,
}

/// One finished picture.
#[derive(Debug, Clone, Default)]
pub struct Sheet {
    /// Another number for every picture.
    pub serial: u64,
    pub w: f32,
    pub time: f32,
    pub seed: f32,
    pub marks: Vec<Mark>,
    pub corners: Vec<Corner>,
    pub lands: Vec<Land>,
    pub batches: Vec<Batch>,
    pub reveal: Reveal,
    /// rms, bass, mid, high; loud, pulse, flash, grain.
    pub sound: [[f32; 4]; 2],
    pub bands: [[f32; 4]; 8],
    /// Middle and half size of the title, and how dark it is behind it.
    pub title: [f32; 4],
    pub press: Option<Arc<Press>>,
}

pub struct Pen {
    pub sheet: Sheet,
    pub eye: Eye,
    pub fresh: bool,
    mirror: Option<Mirror>,
    /// Everything is this visible.
    pub veil: f32,
}

#[derive(Debug, Clone, Copy)]
struct Mirror {
    line: f32,
    squash: f32,
    wave: f32,
    dim: f32,
    toward: Rgb,
}

fn pack(c: Rgb) -> f32 {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round();
    q(c[0]) + q(c[1]) * 256.0 + q(c[2]) * 65536.0
}

impl Pen {
    pub fn new(mut sheet: Sheet, w: f32) -> Self {
        sheet.w = w;
        sheet.marks.clear();
        sheet.corners.clear();
        sheet.lands.clear();
        sheet.batches.clear();
        Self { sheet, eye: Eye { at: vec2(w * 0.5, TALL * 0.5), zoom: 1.0, roll: 0.0 }, fresh: false, mirror: None, veil: 1.0 }
    }

    /// Takes over an older picture; what comes next is printed over it.
    pub fn trace(&mut self, old: &Sheet) {
        let (marks, corners, lands) = (self.sheet.marks.len(), self.sheet.corners.len(), self.sheet.lands.len());
        self.sheet.marks.extend_from_slice(&old.marks);
        self.sheet.corners.extend_from_slice(&old.corners);
        self.sheet.lands.extend_from_slice(&old.lands);
        self.sheet.batches.extend(old.batches.iter().map(|b| {
            let part = match &b.part {
                Part::Land(i) => Part::Land(i + lands),
                Part::Marks(r) => Part::Marks(r.start + marks..r.end + marks),
                Part::Shapes(r) => Part::Shapes(r.start + corners..r.end + corners),
            };
            Batch { part, fresh: false, ..*b }
        }));
    }

    /// Everything until [`Self::dry`] is a reflection in water that begins at `line`.
    pub fn mirror(&mut self, line: f32, squash: f32, wave: f32, dim: f32, toward: Rgb) {
        self.mirror = Some(Mirror { line, squash, wave, dim, toward });
    }

    pub fn dry(&mut self) {
        self.mirror = None;
    }

    fn batch(&self, part: Part) -> Batch {
        Batch { part, eye: self.eye, fresh: self.fresh, mirror: self.mirror.map_or([0.0; 2], |m| [m.line, m.wave]) }
    }

    pub fn land(&mut self, land: Land) {
        self.sheet.lands.push(land);
        let batch = self.batch(Part::Land(self.sheet.lands.len() - 1));
        self.sheet.batches.push(batch);
    }

    fn at(&self, p: Vec2) -> Vec2 {
        self.mirror.map_or(p, |m| vec2(p.x, m.line + (m.line - p.y) * m.squash))
    }

    fn hue(&self, c: Rgb) -> Rgb {
        self.mirror.map_or(c, |m| std::array::from_fn(|i| c[i] + (m.toward[i] - c[i]) * m.dim))
    }

    fn put(&mut self, mark: Mark) {
        let n = self.sheet.marks.len();
        self.sheet.marks.push(mark);
        let next = self.batch(Part::Marks(n..n + 1));
        match self.sheet.batches.last_mut() {
            Some(Batch { part: Part::Marks(r), eye, fresh, mirror }) if (*eye, *fresh, *mirror) == (next.eye, next.fresh, next.mirror) => r.end = n + 1,
            _ => self.sheet.batches.push(next),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn small(&mut self, kind: f32, a: Vec2, b: Vec2, r: [f32; 2], c: Tint, more: [f32; 3], light: f32) {
        let k = c.1 * self.veil;
        if k <= 0.003 {
            return;
        }
        let (a, b, rgb) = (self.at(a), self.at(b), self.hue(c.0));
        self.put(Mark([[a.x, a.y, b.x, b.y], [r[0], r[1], kind, 0.0], [rgb[0], rgb[1], rgb[2], k], [more[0], more[1], more[2], light]]));
    }

    /// Line with round ends that may get thinner; `ra` and `rb` are half its width.
    pub fn line(&mut self, a: Vec2, ra: f32, b: Vec2, rb: f32, c: impl Into<Tint>) {
        self.small(LINE, a, b, [ra, rb], c.into(), [0.0; 3], 0.0);
    }

    /// The same, but it shines.
    pub fn beam(&mut self, a: Vec2, ra: f32, b: Vec2, rb: f32, c: impl Into<Tint>) {
        self.small(LINE, a, b, [ra, rb], c.into(), [0.0; 3], 1.0);
    }

    pub fn dot(&mut self, at: Vec2, r: f32, c: impl Into<Tint>) {
        self.small(LINE, at, at, [r, r], c.into(), [0.0; 3], 0.0);
    }

    /// Line through many points, `wide` gives half its width at each part of the way.
    pub fn stroke(&mut self, points: &[Vec2], c: impl Into<Tint>, wide: impl Fn(f32) -> f32) {
        let c = c.into();
        let n = (points.len().max(2) - 1) as f32;
        for (i, p) in points.windows(2).enumerate() {
            self.line(p[0], wide(i as f32 / n), p[1], wide((i + 1) as f32 / n), c);
        }
    }

    pub fn glow(&mut self, at: Vec2, r: f32, c: impl Into<Tint>) {
        self.small(GLOW, at, at, [r, r], c.into(), [0.0; 3], 1.0);
    }

    /// A star: core of size `r` with four long rays, turned a little.
    pub fn glint(&mut self, at: Vec2, r: f32, rays: f32, turn: f32, c: impl Into<Tint>) {
        self.small(GLINT, at, at, [r, r * rays.max(1.0)], c.into(), [turn, 0.0, 0.0], 1.0);
    }

    /// A drawn circle, `squash` makes it an ellipse; `dry` lets the brush skip parts of it.
    pub fn ring(&mut self, at: Vec2, r: f32, squash: f32, half: f32, dry: f32, c: impl Into<Tint>) {
        self.small(RING, at, at, [r, half], c.into(), [squash, dry, 0.0], 0.0);
    }

    pub fn halo(&mut self, at: Vec2, r: f32, squash: f32, half: f32, c: impl Into<Tint>) {
        self.small(RING, at, at, [r, half], c.into(), [squash, 0.0, 0.0], 1.0);
    }

    /// Pointed leaf from its stalk to its tip, one half in the shade.
    pub fn leaf(&mut self, from: Vec2, to: Vec2, half: f32, c: impl Into<Tint>, shade: Rgb, ink: f32) {
        self.small(LEAF, from, to, [half, half], c.into(), [pack(self.hue(shade)), ink, 0.0], 0.0);
    }

    /// Sliver of glass: `a` to `b` is its long way, `look` its shape, `turn` the colours in it.
    pub fn shard(&mut self, a: Vec2, b: Vec2, half: f32, look: f32, turn: f32, c: impl Into<Tint>) {
        self.small(SHARD, a, b, [half, half], c.into(), [look, turn, 0.0], 0.0);
    }

    /// Ball with engraved shading: light from `sun` (an angle), `lines` hatch it.
    pub fn orb(&mut self, at: Vec2, r: f32, c: impl Into<Tint>, shade: Rgb, sun: f32, lines: f32) {
        self.small(ORB, at, at, [r, r], c.into(), [pack(self.hue(shade)), sun, lines], 0.0);
    }

    /// Prints a plate: `foot` is the middle of its lower edge, `up` points to the upper one.
    /// `wide` may be negative to turn it around. The colours are for light, shade and lines.
    #[allow(clippy::too_many_arguments)]
    pub fn print(&mut self, plate: Plate, foot: Vec2, up: Vec2, wide: f32, inks: [Rgb; 3], tone: f32, alpha: f32) {
        let k = alpha * self.veil;
        if k <= 0.003 {
            return;
        }
        let (a, b) = (self.at(foot), self.at(foot + up));
        let half = up.length() * plate.aspect() * 0.5 * wide;
        let [u, v, du, dv] = plate.rect();
        let c = inks.map(|c| pack(self.hue(c)));
        self.put(Mark([[a.x, a.y, b.x, b.y], [half, k, PRINT, f32::from(u8::from(matches!(plate, Plate::Giant(_))))], [c[0], c[1], c[2], tone], [u, v, du, dv]]));
    }

    /// Fills a shape given by its corners; it may be bent, but must not cross itself.
    pub fn fill(&mut self, points: &[Vec2], c: impl Into<Tint>) {
        let c = c.into();
        if c.1 >= 0.99 {
            // Nothing else smooths the edges.
            self.cut_with(points, |_| c, c, 0.5);
        } else {
            self.fill_with(points, |_| c);
        }
    }

    pub fn fill_with(&mut self, points: &[Vec2], paint: impl Fn(Vec2) -> Tint) {
        let n = self.sheet.corners.len();
        for t in triangles(points) {
            for i in t {
                let Tint(c, a) = paint(points[i]);
                let (p, c) = (self.at(points[i]), self.hue(c));
                self.sheet.corners.push(Corner { at: [p.x, p.y], color: [c[0], c[1], c[2], a * self.veil] });
            }
        }
        let end = self.sheet.corners.len();
        if end == n {
            return;
        }
        let next = self.batch(Part::Shapes(n..end));
        match self.sheet.batches.last_mut() {
            Some(Batch { part: Part::Shapes(r), eye, fresh, mirror }) if (*eye, *fresh, *mirror) == (next.eye, next.fresh, next.mirror) => r.end = end,
            _ => self.sheet.batches.push(next),
        }
    }

    /// Filled shape with a drawn edge.
    pub fn cut(&mut self, points: &[Vec2], c: impl Into<Tint>, edge: impl Into<Tint>, half: f32) {
        let c = c.into();
        self.cut_with(points, |_| c, edge, half);
    }

    pub fn cut_with(&mut self, points: &[Vec2], paint: impl Fn(Vec2) -> Tint, edge: impl Into<Tint>, half: f32) {
        self.fill_with(points, paint);
        let edge = edge.into();
        for (i, p) in points.iter().enumerate() {
            self.line(*p, half, points[(i + 1) % points.len()], half, edge);
        }
    }
}

/// Cuts a shape into triangles by clipping its ears.
fn triangles(p: &[Vec2]) -> Vec<[usize; 3]> {
    let mut out = Vec::with_capacity(p.len().saturating_sub(2));
    if p.len() < 3 || p.iter().any(|v| !v.is_finite()) {
        return out;
    }
    let cross = |a: Vec2, b: Vec2, c: Vec2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    let area: f32 = (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a.x * b.y - b.x * a.y }).sum();
    let side = if area < 0.0 { -1.0 } else { 1.0 };
    let mut left: Vec<usize> = (0..p.len()).collect();
    while left.len() > 3 {
        let n = left.len();
        let ear = (0..n).find(|&i| {
            let (a, b, c) = (p[left[(i + n - 1) % n]], p[left[i]], p[left[(i + 1) % n]]);
            cross(a, b, c) * side > 0.0
                && left.iter().enumerate().all(|(k, &j)| {
                    let q = p[j];
                    k == i || k == (i + 1) % n || k == (i + n - 1) % n
                        || !(cross(a, b, q) * side >= 0.0 && cross(b, c, q) * side >= 0.0 && cross(c, a, q) * side >= 0.0)
                })
        });
        // A shape that crosses itself has no ear left: cut somewhere, it is only a picture.
        let i = ear.unwrap_or(0);
        out.push([left[(i + n - 1) % n], left[i], left[(i + 1) % n]]);
        left.remove(i);
    }
    out.push([left[0], left[1], left[2]]);
    out
}

/// Smooth closed or open curve through points.
pub fn bend(points: &[Vec2], closed: bool, parts: usize) -> Vec<Vec2> {
    let n = points.len();
    if n < 3 {
        return points.to_vec();
    }
    let at = |i: isize| if closed { points[i.rem_euclid(n as isize) as usize] } else { points[i.clamp(0, n as isize - 1) as usize] };
    let spans = if closed { n } else { n - 1 };
    let mut out = Vec::with_capacity(spans * parts + 1);
    for i in 0..spans as isize {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..parts {
            let t = k as f32 / parts as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push((b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2 + (b * 3.0 - a - c * 3.0 + d) * t3) * 0.5);
        }
    }
    if !closed {
        out.push(points[n - 1]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bent_shapes_are_filled_completely_and_only_once() {
        let l = [vec2(0.0, 0.0), vec2(4.0, 0.0), vec2(4.0, 1.0), vec2(1.0, 1.0), vec2(1.0, 4.0), vec2(0.0, 4.0)];
        let area = |p: &[Vec2]| -> f32 {
            triangles(p).iter().map(|t| { let [a, b, c] = t.map(|i| p[i]); ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs() * 0.5 }).sum()
        };
        assert!((area(&l) - 7.0).abs() < 1e-4);
        let back: Vec<Vec2> = l.iter().rev().copied().collect();
        assert!((area(&back) - 7.0).abs() < 1e-4);
        let round = bend(&[vec2(0.0, -10.0), vec2(10.0, 0.0), vec2(0.0, 10.0), vec2(-10.0, 0.0)], true, 8);
        assert_eq!(round.len(), 32);
        assert!((area(&round) - 300.0).abs() < 30.0, "{}", area(&round));
        assert!(triangles(&[vec2(f32::NAN, 0.0); 5]).is_empty() && triangles(&l[..2]).is_empty());
    }

    #[test]
    fn things_of_one_kind_are_printed_together_and_a_traced_picture_stays_whole() {
        let mut pen = Pen::new(Sheet::default(), 1600.0);
        for i in 0..5 {
            pen.dot(vec2(i as f32, 0.0), 1.0, [1.0; 3]);
        }
        pen.fill(&[vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(0.0, 1.0)], Tint([1.0; 3], 0.5));
        pen.dot(Vec2::ZERO, 1.0, [1.0; 3]);
        assert_eq!(pen.sheet.batches.len(), 3);
        let old = pen.sheet.clone();
        let mut next = Pen::new(Sheet::default(), 1600.0);
        next.dot(Vec2::ZERO, 2.0, [0.0; 3]);
        next.trace(&old);
        assert_eq!(next.sheet.batches[1].part, Part::Marks(1..6));
        assert_eq!(next.sheet.marks.len(), 7);
        pen.mirror(500.0, 0.8, 3.0, 0.5, [0.0; 3]);
        pen.dot(vec2(3.0, 400.0), 1.0, [1.0; 3]);
        let m = pen.sheet.marks.last().unwrap().0;
        assert_eq!((m[0][1], m[2][0]), (580.0, 0.5));
    }
}
