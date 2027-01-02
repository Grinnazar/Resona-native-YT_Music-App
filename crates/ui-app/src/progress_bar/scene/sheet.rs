//! Pictures cut out of the full-screen stories, so that a bar really consists of the same things as its
//! story. `tools/bars` makes the sheets in `assets/bars`; next to each is a list of what lies where.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::rng::Rgb;
use super::sprites::{Shape, Sprite};

/// The name of the picture, which [`crate::style_files`] has, and the list that belongs to it.
pub type File = (&'static str, &'static str);

macro_rules! file {
    ($name:literal) => {
        (concat!("bars/", $name, ".webp"), include_str!(concat!("../../../../../assets/bars/", $name, ".txt")))
    };
}

pub const PAPER: File = file!("paper");
pub const NEON: File = file!("neon");
pub const STARS: File = file!("stars");

/// One thing on a sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    /// Upper left corner and size in pixels.
    at: [f32; 2],
    size: [f32; 2],
    /// The spot it stands on, from the upper left corner.
    foot: [f32; 2],
    /// Pixels per point at its natural size.
    fine: f32,
}

/// How to draw a cut-out.
#[derive(Debug, Clone, Copy)]
pub struct Stand {
    pub size: f32,
    /// Stretched upwards by this: 0 lies flat, 1 stands.
    pub up: f32,
    /// Turned around its foot, against the clock.
    pub turn: f32,
    pub flip: bool,
    pub tint: Rgb,
    /// 1 covers what is behind, 0 only adds light.
    pub solid: f32,
}

impl Default for Stand {
    fn default() -> Self {
        Self { size: 1.0, up: 1.0, turn: 0.0, flip: false, tint: [1.0; 3], solid: 1.0 }
    }
}

impl Cut {
    /// Natural height above its foot in points.
    pub fn tall(&self) -> f32 {
        self.foot[1] / self.fine
    }

    pub fn wide(&self) -> f32 {
        self.size[0] / self.fine
    }

    /// Only what lies between `from` and `to`, counted from the top (0) to the bottom (1). It turns
    /// around its own middle.
    pub fn slice(&self, from: f32, to: f32) -> Self {
        let (top, tall) = ((self.size[1] * from).floor(), (self.size[1] * (to - from)).floor().max(2.0));
        Self { at: [self.at[0], self.at[1] + top], size: [self.size[0], tall], foot: [self.size[0] * 0.5, tall * 0.5], fine: self.fine }
    }

    /// How it mirrors in wet ground at `(x, y)`: upside down, in `strips` that `shift` moves to the side.
    /// `how.up` says how long the mirror image is.
    pub fn mirrored(&self, x: f32, y: f32, how: Stand, strips: usize, shift: impl Fn(f32) -> f32) -> impl Iterator<Item = Sprite> {
        let k = how.size / self.fine;
        let side = if how.flip { -1.0 } else { 1.0 };
        let (cut, dx) = (*self, (self.size[0] * 0.5 - self.foot[0]) * k * side);
        (0..strips).filter_map(move |i| {
            let (from, to) = (i as f32 / strips as f32, (i + 1) as f32 / strips as f32);
            let deep = (cut.foot[1] - cut.size[1] * (from + to) * 0.5) * k * how.up;
            (deep > 0.0).then(|| cut.slice(from, to).sprite(x + dx + shift(y - deep), y - deep, Stand { up: -how.up, ..how }))
        })
    }

    /// The cut-out with its foot at `(x, y)`.
    pub fn sprite(&self, x: f32, y: f32, how: Stand) -> Sprite {
        let k = how.size / self.fine;
        let side = if how.flip { -1.0 } else { 1.0 };
        let (sin, cos) = how.turn.sin_cos();
        // From the foot to the middle of the picture.
        let (dx, dy) = ((self.size[0] * 0.5 - self.foot[0]) * k * side, (self.foot[1] - self.size[1] * 0.5) * k * how.up);
        let half = self.size[0] * 0.5 * k;
        let pack = |v: [f32; 2]| v[0] * 4096.0 + v[1];
        Sprite {
            pos: [x + dx * cos - dy * sin, y + dx * sin + dy * cos],
            axis: [cos * half, sin * half],
            width: self.size[1] * 0.5 * k * how.up,
            // Nothing lies in the very corner of a sheet, so there is always a number to turn around.
            p: [pack(self.at) * side, pack(self.size)],
            rgb: how.tint,
            solid: how.solid,
            ..Sprite::round(Shape::Piece, x, y, 1.0, how.tint, how.solid)
        }
    }
}

/// Everything on a sheet by its name.
#[derive(Debug, Default)]
pub struct Sheet(HashMap<&'static str, Cut>);

impl Sheet {
    fn read(list: &'static str) -> Self {
        Self(
            list.lines()
                .filter_map(|line| {
                    let mut words = line.split_whitespace();
                    let name = words.next()?;
                    let n: Vec<f32> = words.filter_map(|w| w.parse().ok()).collect();
                    let [x, y, w, h, fx, fy, fine] = n[..] else { return None };
                    Some((name, Cut { at: [x, y], size: [w, h], foot: [fx, fy], fine }))
                })
                .collect(),
        )
    }

    pub fn paper() -> &'static Self {
        static SHEET: OnceLock<Sheet> = OnceLock::new();
        SHEET.get_or_init(|| Self::read(PAPER.1))
    }

    pub fn neon() -> &'static Self {
        static SHEET: OnceLock<Sheet> = OnceLock::new();
        SHEET.get_or_init(|| Self::read(NEON.1))
    }

    pub fn stars() -> &'static Self {
        static SHEET: OnceLock<Sheet> = OnceLock::new();
        SHEET.get_or_init(|| Self::read(STARS.1))
    }

    /// The thing with this name. A test makes sure that all of them are there.
    pub fn get(&self, name: &str) -> Cut {
        *self.0.get(name).unwrap_or_else(|| panic!("nothing on the sheet is called {name}"))
    }

    pub fn find(&self, name: &str) -> Option<Cut> {
        self.0.get(name).copied()
    }

    /// All things whose names begin like this and end with a number, in their order.
    pub fn all(&self, name: &str) -> Vec<Cut> {
        (0..).map_while(|i| self.0.get(format!("{name}{i}").as_str()).copied()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_lies_on_its_sheet() {
        for ((picture, _), sheet, moving) in [
            (PAPER, Sheet::paper(), &[][..]),
            (NEON, Sheet::neon(), &[("whale", 8), ("manta", 8), ("walker", 3)]),
            (STARS, Sheet::stars(), &[("ride", 10), ("wyrm", 8), ("whale", 8), ("crane", 6), ("balloon", 3)]),
        ] {
            let picture = image::load_from_memory(&crate::style_files::read(picture).unwrap()).unwrap();
            assert!(!sheet.0.is_empty());
            for (name, cut) in &sheet.0 {
                assert!(cut.at[0] >= 1.0 && cut.at[1] >= 1.0, "{name} lies in the corner");
                assert!(cut.at[0] + cut.size[0] <= picture.width() as f32 && cut.at[1] + cut.size[1] <= picture.height() as f32, "{name} hangs over");
                assert!(cut.size[0] < 4096.0 && cut.size[1] < 4096.0 && cut.fine > 0.0, "{name} is too large");
            }
            for &(name, count) in moving {
                assert!(sheet.all(name).len() >= count, "pictures of {name} are missing");
            }
        }
    }

    #[test]
    fn a_mirror_image_lies_below() {
        let cut = Sheet::neon().get("street0");
        let how = Stand { up: 0.6, ..Stand::default() };
        let strips: Vec<_> = cut.mirrored(100.0, -2.0, how, 6, |_| 0.0).collect();
        assert!(strips.len() >= 5);
        assert!(strips.iter().all(|s| s.pos[1] < -2.0 && s.width < 0.0));
    }
}
