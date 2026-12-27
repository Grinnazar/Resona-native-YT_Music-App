//! Everything small is a sprite: one instanced quad whose shape is computed in `sprite.frag`.

use super::rng::Rgb;

/// Shapes known to `sprite.frag`. The comments say what the two free parameters mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Shape {
    /// Soft round light.
    Glow = 0,
    /// Ball. `p0`: how three-dimensional it is lit.
    Ball,
    /// Round stick from -axis to +axis. `p0`: width at the far end relative to the near end.
    Stem,
    /// Leaf along the axis. `p0`: 0 lance, 1 heart. `p1`: which half catches the light (-1..1).
    Leaf,
    /// Flower petal along the axis. `p0`: notch at the tip.
    Petal,
    /// Flying spark: hot head at +axis, tail at -axis.
    Streak,
    /// Ring outline. `p0`: thickness relative to the radius.
    Ring,
    /// Water drop with a highlight. `p0`: how much light shines through.
    Drop,
    /// Rounded box. `p0`: corner radius relative to the smaller side. `p1`: metal shine.
    Block,
    /// Sliver of glass with a rainbow edge. `p0`: cut variant. `p1`: hue shift.
    Shard,
    /// Star with four rays. `p0`: ray length relative to the size.
    Star,
    /// Cloud of smoke or dust. `p0`: noise variant. `p1`: how far it has dissolved.
    Puff,
    /// Soap bubble. `p0`: hue shift.
    Bubble,
    /// Flame, base at -axis. `p0`: flicker phase.
    Flame,
    /// Electric arc piece. `p0`: thickness of the white core relative to the width.
    Arc,
    /// Playhead. `p0`: how visible it is. `p1`: heat on its left side.
    Cap,
    /// Bar of light with soft edges. `p0`, `p1`: brightness at the near and far end.
    Beam,
}

/// `solid` 1.0 covers what is behind, 0.0 only adds light.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[repr(C)]
pub struct Sprite {
    pub pos: [f32; 2],
    /// Half of the long axis, in points; zero for round things.
    pub axis: [f32; 2],
    /// Half of the short axis, in points.
    pub width: f32,
    pub shape: f32,
    pub p: [f32; 2],
    pub rgb: Rgb,
    pub solid: f32,
}

pub const SPRITE_FLOATS: usize = 12;

impl Sprite {
    pub const fn round(shape: Shape, x: f32, y: f32, radius: f32, rgb: Rgb, solid: f32) -> Self {
        Self { pos: [x, y], axis: [0.0, 0.0], width: radius, shape: shape as u8 as f32, p: [0.0, 0.0], rgb, solid }
    }

    /// Stretches from `a` to `b`.
    pub fn along(shape: Shape, a: [f32; 2], b: [f32; 2], width: f32, rgb: Rgb, solid: f32) -> Self {
        Self {
            pos: [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5],
            axis: [(b[0] - a[0]) * 0.5, (b[1] - a[1]) * 0.5],
            width,
            shape: shape as u8 as f32,
            p: [0.0, 0.0],
            rgb,
            solid,
        }
    }

    pub const fn with(mut self, p0: f32, p1: f32) -> Self {
        self.p = [p0, p1];
        self
    }

    pub const fn glow(x: f32, y: f32, radius: f32, rgb: Rgb) -> Self {
        Self::round(Shape::Glow, x, y, radius, rgb, 0.0)
    }
}
