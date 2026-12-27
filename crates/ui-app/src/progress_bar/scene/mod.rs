//! The small physics engine behind the custom progress bars.
//!
//! A [`Scene`] simulates one style around the progress rail and describes what to draw as a
//! [`Picture`]. Nothing in here knows about egui or OpenGL and every solver works in points on a
//! [`Stage`] of any size, so the same worlds can later fill a whole window instead of a bar.

pub mod liquid;
pub mod pixels;
pub mod rng;
pub mod smoke;
pub mod sprites;
pub mod stalk;

use sprites::Sprite;

use super::audio::BarAudio;
use pixels::PixelImage;

/// Space around the progress rail in points. `x` runs from 0 to `w` along the rail, `y` is 0 on it
/// and grows upwards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stage {
    pub w: f32,
    pub up: f32,
    pub down: f32,
}

/// Free space left and right of the rail that scenes may draw into.
pub const SIDE: f32 = 18.0;

/// Mouse or finger above the bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pointer {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

/// Everything a scene gets to know about the current moment.
#[derive(Debug, Clone, Copy)]
pub struct Moment<'a> {
    pub dt: f32,
    /// Seconds since the scene was created.
    pub time: f32,
    pub stage: Stage,
    /// Position of the playhead.
    pub head: f32,
    pub audio: &'a BarAudio,
    pub pointer: Option<Pointer>,
    /// Where the user just clicked.
    pub click: Option<f32>,
}

/// One style of the progress bar.
pub trait Scene: Send {
    /// Advances the simulation by `m.dt` seconds.
    fn step(&mut self, m: &Moment);
    /// Describes the current state. `pic` arrives empty but keeps its buffers.
    fn draw(&mut self, m: &Moment, pic: &mut Picture);
}

/// A grid of four smooth values per cell, drawn with interpolation.
#[derive(Debug, Clone, Default)]
pub struct Field {
    /// Lower left corner in points.
    pub origin: [f32; 2],
    /// Cell size in points.
    pub cell: f32,
    pub w: usize,
    pub h: usize,
    pub texels: Vec<[f32; 4]>,
}

impl Field {
    /// Empties the field and makes it cover `size` points from `origin` on.
    pub fn reset(&mut self, origin: [f32; 2], size: [f32; 2], cell: f32) {
        self.origin = origin;
        self.cell = cell;
        self.w = (size[0] / cell).ceil() as usize;
        self.h = (size[1] / cell).ceil() as usize;
        self.texels.clear();
        self.texels.resize(self.w * self.h, [0.0; 4]);
    }

    pub fn is_empty(&self) -> bool {
        self.texels.is_empty()
    }

    /// `(x, y, width, height)` in points.
    pub fn rect(&self) -> [f32; 4] {
        [self.origin[0], self.origin[1], self.w as f32 * self.cell, self.h as f32 * self.cell]
    }
}

/// Values per row of [`Picture::rows`].
pub const ROW_LEN: usize = 256;
pub const ROWS: usize = 8;

/// What one frame of a style looks like, ready for the GPU.
#[derive(Debug, Clone, Default)]
pub struct Picture {
    /// Drawn before the style's own shader.
    pub back: Vec<Sprite>,
    /// Drawn on top of it.
    pub front: Vec<Sprite>,
    /// Lines of numbers the style's shader can look up, e.g. a spectrum.
    pub rows: Vec<[f32; 4]>,
    pub field: Field,
    /// Pixel art, drawn without interpolation.
    pub pixels: PixelImage,
    /// Two free slots for the style's shader.
    pub knobs: [[f32; 4]; 2],
}

impl Picture {
    pub fn clear(&mut self) {
        self.back.clear();
        self.front.clear();
        self.rows.clear();
        self.field.texels.clear();
        self.pixels.clear();
        self.knobs = [[0.0; 4]; 2];
    }

    pub fn row_mut(&mut self, row: usize) -> &mut [[f32; 4]] {
        if self.rows.len() < (row + 1) * ROW_LEN {
            self.rows.resize((row + 1) * ROW_LEN, [0.0; 4]);
        }
        &mut self.rows[row * ROW_LEN..(row + 1) * ROW_LEN]
    }
}
