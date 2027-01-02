//! The signs in the sky: every star animal the wanderer has met stays there for the rest of the
//! song and listens to the music.

use egui::{vec2, Vec2};

use super::beasts;
use super::pen::Pen;
use super::World;
use crate::progress_bar::scene::rng::{hash, noise1, smoothstep, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spirit {
    Fox,
    Deer,
    Koi,
    Owl,
    Whale,
    Horse,
    Dragon,
    Hunter,
}

pub type Points = &'static [(f32, f32)];
pub type Links = &'static [(usize, usize)];

impl Spirit {
    /// Stars (x to the right, y up, both about -1 to 1) and the lines between them.
    pub fn chart(self) -> (Points, Links) {
        match self {
            Spirit::Fox => (
                &[(0.95, 0.20), (0.62, 0.45), (0.58, 0.85), (0.35, 0.20), (-0.40, 0.15), (-0.75, 0.32), (-1.0, 0.75), (0.32, -0.60), (-0.45, -0.60)],
                &[(0, 1), (1, 2), (1, 3), (3, 4), (4, 5), (5, 6), (3, 7), (4, 8)],
            ),
            Spirit::Deer => (
                &[(0.85, 0.35), (0.60, 0.50), (0.75, 0.95), (0.40, 1.0), (0.55, 0.78), (0.32, 0.0), (-0.50, 0.0), (-0.72, 0.18), (0.40, -0.85), (0.22, -0.85), (-0.42, -0.85), (-0.62, -0.80)],
                &[(0, 1), (1, 4), (4, 2), (4, 3), (1, 5), (5, 6), (6, 7), (5, 8), (5, 9), (6, 10), (6, 11)],
            ),
            Spirit::Koi => (
                &[(0.95, 0.05), (0.45, 0.42), (0.40, -0.32), (-0.15, 0.32), (-0.15, -0.20), (-0.55, 0.05), (-1.0, 0.50), (-0.95, -0.42)],
                &[(0, 1), (0, 2), (1, 3), (2, 4), (3, 5), (4, 5), (5, 6), (5, 7), (1, 2)],
            ),
            Spirit::Owl => (
                &[(0.0, 0.75), (-0.28, 0.42), (0.28, 0.42), (0.0, 0.20), (-1.0, 0.35), (1.0, 0.35), (-0.55, -0.10), (0.55, -0.10), (0.0, -0.75)],
                &[(0, 1), (0, 2), (1, 3), (2, 3), (1, 4), (2, 5), (4, 6), (5, 7), (6, 8), (7, 8)],
            ),
            Spirit::Whale => (
                &[(0.95, 0.0), (0.55, 0.38), (0.0, 0.45), (-0.50, 0.20), (-0.80, 0.10), (-1.05, 0.50), (-1.10, -0.15), (-0.10, -0.32), (0.55, -0.35), (0.12, -0.78)],
                &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (4, 6), (4, 7), (7, 8), (8, 0), (7, 9)],
            ),
            Spirit::Horse => (
                &[(1.0, 0.55), (0.70, 0.80), (0.35, 0.22), (-0.45, 0.20), (-0.95, -0.05), (0.75, -0.25), (0.98, -0.55), (0.30, -0.70), (-0.70, -0.35), (-1.0, -0.75), (-0.35, -0.75)],
                &[(0, 1), (1, 2), (2, 3), (3, 4), (2, 5), (5, 6), (2, 7), (3, 8), (8, 9), (3, 10)],
            ),
            Spirit::Dragon => (
                &[(1.0, 0.55), (0.72, 0.78), (0.58, 0.45), (0.28, 0.10), (0.0, 0.42), (-0.30, 0.55), (-0.50, 0.10), (-0.38, -0.38), (-0.70, -0.62), (-1.05, -0.35)],
                &[(0, 1), (1, 2), (2, 0), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7), (7, 8), (8, 9)],
            ),
            Spirit::Hunter => (
                &[(-0.35, 0.60), (0.32, 0.55), (-0.02, 0.92), (-0.14, 0.02), (0.0, 0.05), (0.14, 0.08), (-0.30, -0.85), (0.36, -0.80), (0.82, 0.62), (0.98, 0.20), (0.86, -0.22)],
                &[(0, 1), (0, 2), (1, 2), (0, 3), (1, 5), (3, 4), (4, 5), (3, 6), (5, 7), (1, 9), (8, 9), (9, 10)],
            ),
        }
    }

    /// Prints the sign with its middle at `at`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(self, pen: &mut Pen, w: &World, at: Vec2, size: f32, tilt: f32, c: Rgb, k: f32) {
        if k <= 0.01 {
            return;
        }
        let (points, links) = self.chart();
        let (s, co) = tilt.sin_cos();
        let points: Vec<Vec2> = points.iter().map(|(x, y)| at + vec2(x * co + y * s, x * s - y * co) * size).collect();
        beasts::sign(pen, w, &points, links, c, k, 1.4 + size * 0.008);
    }
}

/// A sign and the moment since it stands in the sky.
#[derive(Debug, Clone, Copy)]
pub struct Met {
    pub who: Spirit,
    pub since: f32,
}

/// Where the `i`-th sign stands in the sky.
pub fn seat(w: &World, i: usize) -> Vec2 {
    let x = [0.10, 0.88, 0.27, 0.71, 0.50, 0.40, 0.62, 0.18][i % 8];
    let h = hash((w.seed * 1e4) as i32 + i as i32 * 31);
    vec2(w.w * (x + 0.03 * (h - 0.5)), 95.0 + 95.0 * hash((w.seed * 1e4) as i32 + i as i32 * 77))
}

/// All signs that have been collected; `k` is how clearly they are to be seen.
pub fn signs(pen: &mut Pen, w: &World, c: Rgb, k: f32) {
    let size = 58.0 * (w.w / 1150.0).clamp(0.5, 1.0);
    for (i, m) in w.met.iter().enumerate() {
        let show = smoothstep(0.0, 2.5, w.t - m.since);
        let float = vec2(noise1(w.t * 0.05 + i as f32 * 7.0), noise1(w.t * 0.06 + i as f32 * 3.0)) * 7.0;
        m.who.draw(pen, w, seat(w, i) + float, size, 0.12 * noise1(w.t * 0.04 + i as f32), c, k * show);
    }
}
