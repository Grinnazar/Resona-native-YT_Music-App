//! Software canvas of the full-screen stories: a small picture that is shown with big, sharp pixels.

use egui::{vec2, Vec2};

pub use crate::progress_bar::scene::pixels::{bayer, Art};
use crate::progress_bar::scene::rng::Rgb as Tone;

/// Red, green, blue and what kind of pixel it is: [`SOLID`], [`GLOWING`] or 0 for nothing.
pub type Ink = [u8; 4];
pub const SOLID: u8 = 255;
/// Pixels that shine by themselves; the light around them does not change them.
pub const GLOWING: u8 = 254;

#[inline]
pub const fn ink(r: u8, g: u8, b: u8) -> Ink {
    [r, g, b, SOLID]
}

#[inline]
pub const fn shine(r: u8, g: u8, b: u8) -> Ink {
    [r, g, b, GLOWING]
}

/// Colour from a palette in `[0, 1]`.
#[inline]
pub fn tone(c: Tone) -> Ink {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    [q(c[0]), q(c[1]), q(c[2]), SOLID]
}

#[inline]
pub fn mix_ink(a: Ink, b: Ink, t: f32) -> Ink {
    let t = (t.clamp(0.0, 1.0) * 256.0) as i32;
    let m = |i: usize| (i32::from(a[i]) + (((i32::from(b[i]) - i32::from(a[i])) * t) >> 8)) as u8;
    [m(0), m(1), m(2), a[3]]
}

#[inline]
pub fn dim(c: Ink, k: f32) -> Ink {
    let k = (k.max(0.0) * 256.0) as u32;
    let m = |v: u8| ((u32::from(v) * k) >> 8).min(255) as u8;
    [m(c[0]), m(c[1]), m(c[2]), c[3]]
}

/// How the surroundings light a finished figure when it is pasted into the picture.
#[derive(Debug, Clone, Copy)]
pub struct Light {
    /// Colour of the light all around, 1 = daylight.
    pub tint: Tone,
    /// Air between us and the figure.
    pub haze: Tone,
    pub fade: f32,
    /// Bright edge on the side the sun, moon or a lightning bolt is.
    pub rim: Tone,
    pub rim_from: (i32, i32),
    /// Dark outline that sets the figure off from a busy background; 0 = none.
    pub outline: f32,
    /// See-through figures (ghosts, reflections) are drawn with this much of the pixels' colour.
    pub alpha: f32,
}

impl Default for Light {
    fn default() -> Self {
        Self { tint: [1.0; 3], haze: [0.0; 3], fade: 0.0, rim: [0.0; 3], rim_from: (1, -1), outline: 0.0, alpha: 1.0 }
    }
}

/// One lump of a [`Relief`]: an ellipse with a height, `z` lifts it above its neighbours.
#[derive(Debug, Clone, Copy)]
pub struct Lump {
    pub at: Vec2,
    pub rx: f32,
    pub ry: f32,
    pub z: f32,
}

/// Something soft and round, modelled once from lumps that melt into each other: every pixel
/// knows which way its surface faces, so it can be lit from anywhere.
#[derive(Debug, Clone, Default)]
pub struct Relief {
    pub w: i32,
    pub h: i32,
    face: Vec<[i8; 3]>,
}

impl Relief {
    /// `soft` is how far the lumps melt together, in pixels of height.
    pub fn new(w: i32, h: i32, soft: f32, lumps: &[Lump], bump: impl Fn(i32, i32) -> f32) -> Self {
        let mut high = vec![f32::MIN; (w * h) as usize];
        let mut sum = vec![0.0f32; (w * h) as usize];
        let mut inside = vec![false; (w * h) as usize];
        for l in lumps {
            // Outside of its outline a lump still pulls on its neighbours a little.
            let (rx, ry) = (l.rx * 1.3, l.ry * 1.3);
            for y in ((l.at.y - ry).floor().max(0.0) as i32)..=((l.at.y + ry).ceil() as i32).min(h - 1) {
                for x in ((l.at.x - rx).floor().max(0.0) as i32)..=((l.at.x + rx).ceil() as i32).min(w - 1) {
                    let (u, v) = ((x as f32 + 0.5 - l.at.x) / l.rx, (y as f32 + 0.5 - l.at.y) / l.ry);
                    let q = 1.0 - u * u - v * v;
                    if q > -0.69 {
                        let i = (y * w + x) as usize;
                        sum[i] += ((l.z + l.rx.min(l.ry) * q) / soft).exp();
                        inside[i] |= q > 0.0;
                    }
                }
            }
        }
        for (i, s) in sum.iter().enumerate() {
            if *s > 0.0 {
                high[i] = s.ln() * soft + bump(i as i32 % w, i as i32 / w);
            }
        }
        let at = |x: i32, y: i32, or: f32| {
            let v = if x < 0 || y < 0 || x >= w || y >= h { f32::MIN } else { high[(y * w + x) as usize] };
            if v == f32::MIN { or } else { v }
        };
        let mut face = vec![[0i8; 3]; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if inside[i] {
                    let here = high[i];
                    let dx = (at(x + 1, y, here - 2.0) - at(x - 1, y, here - 2.0)) * 0.5;
                    let dy = (at(x, y + 1, here - 2.0) - at(x, y - 1, here - 2.0)) * 0.5;
                    let k = 126.0 / (dx * dx + dy * dy + 1.0).sqrt();
                    face[i] = [(-dx * k) as i8, (-dy * k) as i8, (k as i8).max(1)];
                }
            }
        }
        Self { w, h, face }
    }

    /// Brightness (-1 to 1) of a pixel under light from the direction `l`; nothing outside.
    #[inline]
    pub fn light(&self, x: i32, y: i32, l: [f32; 3]) -> Option<f32> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let n = self.face[(y * self.w + x) as usize];
        (n[2] != 0).then(|| (f32::from(n[0]) * l[0] + f32::from(n[1]) * l[1] + f32::from(n[2]) * l[2]) / 126.0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Ink>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Self { w, h, px: vec![[0; 4]; (w.max(0) * h.max(0)) as usize] }
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        if (self.w, self.h) != (w, h) {
            *self = Self::new(w, h);
        }
    }

    pub fn clear(&mut self) {
        self.px.fill([0; 4]);
    }

    #[inline]
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }

    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Ink {
        self.at(x, y).map_or([0; 4], |i| self.px[i])
    }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: Ink) {
        if let Some(i) = self.at(x, y) {
            self.px[i] = c;
        }
    }

    /// Lays a colour over the pixel, `a` from 0 to 1. Does nothing where the canvas is empty.
    #[inline]
    pub fn mix(&mut self, x: i32, y: i32, c: Ink, a: f32) {
        if let Some(i) = self.at(x, y) {
            if self.px[i][3] != 0 {
                self.px[i] = mix_ink(self.px[i], c, a);
            }
        }
    }

    /// Adds light to the pixel.
    #[inline]
    pub fn add(&mut self, x: i32, y: i32, c: Ink, a: f32) {
        if let Some(i) = self.at(x, y) {
            let k = (a.clamp(0.0, 4.0) * 256.0) as u32;
            let p = &mut self.px[i];
            if p[3] != 0 {
                for j in 0..3 {
                    p[j] = (u32::from(p[j]) + ((u32::from(c[j]) * k) >> 8)).min(255) as u8;
                }
            }
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, c);
            }
        }
    }

    /// Fills a shape given by its corners. `paint` gives the colour of each pixel, or nothing.
    pub fn poly(&mut self, corners: &[Vec2], mut paint: impl FnMut(i32, i32) -> Option<Ink>) {
        let (mut top, mut low) = (f32::MAX, f32::MIN);
        for c in corners {
            top = top.min(c.y);
            low = low.max(c.y);
        }
        if !(top.is_finite() && low.is_finite()) {
            return;
        }
        let from = (top - 0.5).ceil().max(0.0) as i32;
        let to = ((low - 0.5).floor() as i32).min(self.h - 1);
        let mut cuts = [0.0f32; 24];
        for y in from..=to {
            let line = y as f32 + 0.5;
            let mut n = 0;
            for (i, a) in corners.iter().enumerate() {
                let b = corners[(i + 1) % corners.len()];
                if (a.y <= line) != (b.y <= line) && n < cuts.len() {
                    cuts[n] = a.x + (line - a.y) * (b.x - a.x) / (b.y - a.y);
                    n += 1;
                }
            }
            cuts[..n].sort_by(f32::total_cmp);
            for pair in cuts[..n].as_chunks::<2>().0 {
                let x0 = (pair[0] - 0.5).ceil().max(0.0) as i32;
                let x1 = ((pair[1] - 0.5).floor() as i32).min(self.w - 1);
                for x in x0..=x1 {
                    if let Some(c) = paint(x, y) {
                        self.px[(y * self.w + x) as usize] = c;
                    }
                }
            }
        }
    }

    /// Fills a shape with one colour.
    pub fn shape(&mut self, corners: &[Vec2], c: Ink) {
        self.poly(corners, |_, _| Some(c));
    }

    /// Thick line with round ends that may get thinner. `paint` gets the way along it (0..1) and
    /// across it (-1 = left of the direction, 1 = right).
    pub fn limb(&mut self, a: Vec2, ra: f32, b: Vec2, rb: f32, mut paint: impl FnMut(f32, f32) -> Ink) {
        let r = ra.max(rb) + 1.0;
        let (x0, x1) = ((a.x.min(b.x) - r).floor().max(0.0) as i32, ((a.x.max(b.x) + r).ceil() as i32).min(self.w - 1));
        let (y0, y1) = ((a.y.min(b.y) - r).floor().max(0.0) as i32, ((a.y.max(b.y) + r).ceil() as i32).min(self.h - 1));
        let d = b - a;
        let len2 = d.length_sq().max(1e-4);
        let len = len2.sqrt();
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5) - a;
                let t = ((p.x * d.x + p.y * d.y) / len2).clamp(0.0, 1.0);
                let radius = ra + (rb - ra) * t;
                let off = p - d * t;
                if off.length_sq() <= radius * radius {
                    let side = (d.x * p.y - d.y * p.x) / (len * radius.max(0.5));
                    self.px[(y * self.w + x) as usize] = paint(t, side.clamp(-1.0, 1.0));
                }
            }
        }
    }

    /// Filled ellipse; `paint` gets the place inside it, each from -1 to 1.
    pub fn oval(&mut self, c: Vec2, rx: f32, ry: f32, mut paint: impl FnMut(f32, f32) -> Option<Ink>) {
        let (x0, x1) = ((c.x - rx).floor().max(0.0) as i32, ((c.x + rx).ceil() as i32).min(self.w - 1));
        let (y0, y1) = ((c.y - ry).floor().max(0.0) as i32, ((c.y + ry).ceil() as i32).min(self.h - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (u, v) = ((x as f32 + 0.5 - c.x) / rx, (y as f32 + 0.5 - c.y) / ry);
                if u * u + v * v <= 1.0 {
                    if let Some(ink) = paint(u, v) {
                        self.px[(y * self.w + x) as usize] = ink;
                    }
                }
            }
        }
    }

    pub fn disc(&mut self, c: Vec2, r: f32, ink: Ink) {
        self.oval(c, r, r, |_, _| Some(ink));
    }

    /// Straight line of single pixels.
    pub fn line(&mut self, a: Vec2, b: Vec2, c: Ink) {
        self.walk(a, b, |me, x, y| me.put(x, y, c));
    }

    /// Visits the pixels between two points.
    pub fn walk(&mut self, a: Vec2, b: Vec2, mut visit: impl FnMut(&mut Self, i32, i32)) {
        let n = (b.x - a.x).abs().max((b.y - a.y).abs()).ceil().clamp(1.0, 4000.0);
        for i in 0..=n as i32 {
            let p = a + (b - a) * (i as f32 / n);
            visit(self, p.x.floor() as i32, p.y.floor() as i32);
        }
    }

    pub fn trail(&mut self, points: &[Vec2], c: Ink) {
        for p in points.windows(2) {
            self.line(p[0], p[1], c);
        }
    }

    /// Draws text art with its pivot at `(x, y)`; `paint` turns a character into a colour.
    pub fn art(&mut self, x: i32, y: i32, art: &Art, paint: impl Fn(u8) -> Option<Ink>) {
        for (row, line) in art.rows.iter().enumerate() {
            let line = line.as_bytes();
            for (col, &ch) in line.iter().enumerate() {
                if ch == b'.' {
                    continue;
                }
                let (col, pivot) = if art.flip { (line.len() - 1 - col, line.len() as i32 - 1 - art.pivot.0) } else { (col, art.pivot.0) };
                if let Some(c) = paint(ch) {
                    self.put(x + col as i32 - pivot, y + row as i32 - art.pivot.1, c);
                }
            }
        }
    }

    /// Round halo of light in a few dithered rings.
    pub fn glow(&mut self, c: Vec2, r: f32, color: Ink, strength: f32) {
        if strength <= 0.004 || r < 1.0 {
            return;
        }
        let (x0, x1) = ((c.x - r).floor().max(0.0) as i32, ((c.x + r).ceil() as i32).min(self.w - 1));
        let (y0, y1) = ((c.y - r).floor().max(0.0) as i32, ((c.y + r).ceil() as i32).min(self.h - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (dx, dy) = (x as f32 + 0.5 - c.x, y as f32 + 0.5 - c.y);
                let d = (dx * dx + dy * dy).sqrt() / r;
                if d < 1.0 {
                    let level = ((1.0 - d) * (1.0 - d) * 6.0 + bayer(x, y) * 0.9 - 0.1).floor().max(0.0) / 6.0;
                    if level > 0.0 {
                        self.add(x, y, color, level * strength);
                    }
                }
            }
        }
    }

    /// Light falling on whatever is already there: dark things stay darker than bright ones.
    pub fn lamp(&mut self, c: Vec2, r: f32, color: Tone, strength: f32) {
        if strength <= 0.004 || r < 1.0 {
            return;
        }
        let (x0, x1) = ((c.x - r).floor().max(0.0) as i32, ((c.x + r).ceil() as i32).min(self.w - 1));
        let (y0, y1) = ((c.y - r).floor().max(0.0) as i32, ((c.y + r).ceil() as i32).min(self.h - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (dx, dy) = (x as f32 + 0.5 - c.x, y as f32 + 0.5 - c.y);
                let d = (dx * dx + dy * dy).sqrt() / r;
                if d >= 1.0 {
                    continue;
                }
                let level = ((1.0 - d * d) * 5.0 + bayer(x, y) - 0.2).floor().max(0.0) / 5.0 * strength;
                let p = &mut self.px[(y * self.w + x) as usize];
                if p[3] == SOLID && level > 0.0 {
                    for j in 0..3 {
                        let v = f32::from(p[j]);
                        p[j] = (v + (v * 1.6 + 16.0) * color[j] * level).min(255.0) as u8;
                    }
                }
            }
        }
    }

    /// Puts a figure into the picture, lit by its surroundings.
    pub fn paste(&mut self, figure: &Canvas, x: i32, y: i32, light: &Light) {
        self.paste_with(figure, x, y, light, |_, _, c| Some(c));
    }

    /// Like [`Self::paste`]; `finish` may still change or drop every pixel at its final place.
    pub fn paste_with(&mut self, figure: &Canvas, x: i32, y: i32, light: &Light, mut finish: impl FnMut(i32, i32, Ink) -> Option<Ink>) {
        let edge = i32::from(light.outline > 0.0);
        let tint = light.tint.map(|v| (v.max(0.0) * 256.0) as u32);
        let haze = light.haze.map(|v| (v.clamp(0.0, 1.0) * 255.0) as i32);
        let fade = (light.fade.clamp(0.0, 1.0) * 256.0) as i32;
        let rim = light.rim.map(|v| (v.max(0.0) * 255.0) as u32);
        let has_rim = rim.iter().any(|v| *v > 2);
        let line: Tone = std::array::from_fn(|i| light.tint[i] * 0.10 + light.haze[i] * light.fade * 0.6);
        let line = tone(line);
        for fy in (-edge).max(-y)..(figure.h + edge).min(self.h - y) {
            for fx in (-edge).max(-x)..(figure.w + edge).min(self.w - x) {
                let c = figure.get(fx, fy);
                let mut out;
                let mut a = light.alpha;
                if c[3] == 0 {
                    if edge == 0 {
                        continue;
                    }
                    let near = |dx, dy| figure.get(fx + dx, fy + dy)[3] == SOLID;
                    if !(near(1, 0) || near(-1, 0) || near(0, 1) || near(0, -1)) {
                        continue;
                    }
                    out = line;
                    a *= light.outline;
                } else {
                    out = c;
                    if c[3] == SOLID {
                        for j in 0..3 {
                            out[j] = ((u32::from(c[j]) * tint[j]) >> 8).min(255) as u8;
                        }
                        if has_rim && figure.get(fx + light.rim_from.0, fy + light.rim_from.1)[3] == 0 {
                            for j in 0..3 {
                                out[j] = (u32::from(out[j]) + rim[j]).min(255) as u8;
                            }
                        }
                    }
                    for j in 0..3 {
                        out[j] = (i32::from(out[j]) + (((haze[j] - i32::from(out[j])) * fade) >> 8)) as u8;
                    }
                }
                let (cx, cy) = (x + fx, y + fy);
                if let Some(c) = finish(cx, cy, out) {
                    let i = (cy * self.w + cx) as usize;
                    self.px[i] = if a >= 0.995 { c } else { mix_ink(self.px[i], c, a) };
                }
            }
        }
    }
}

/// Value noise that can be laid side by side; made once, then only looked up.
#[derive(Clone, Copy)]
pub struct Grain(&'static [u8; 65536]);

impl Grain {
    pub fn get() -> Self {
        static TILE: std::sync::OnceLock<Box<[u8; 65536]>> = std::sync::OnceLock::new();
        Self(TILE.get_or_init(make_tile))
    }

    /// Smooth random value in `[0, 1]` for a place.
    #[inline(always)]
    pub fn at(self, x: i32, y: i32) -> f32 {
        f32::from(self.0[(usize::from(y as u8) << 8) | usize::from(x as u8)]) * (1.0 / 255.0)
    }
}

/// Single lookup; loops over many pixels better hold a [`Grain`].
pub fn grain(x: i32, y: i32) -> f32 {
    Grain::get().at(x, y)
}

/// Close to `exp(-x)` for positive numbers, but cheap enough for every pixel.
#[inline(always)]
pub fn fade_out(x: f32) -> f32 {
    let x = x.max(0.0);
    1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x)
}

fn make_tile() -> Box<[u8; 65536]> {
    use crate::progress_bar::scene::rng::hash;
    let layer = |x: f32, y: f32, cells: i32, salt: i32| {
        let (u, v) = (x * cells as f32 / 256.0, y * cells as f32 / 256.0);
        let (iu, iv) = (u.floor(), v.floor());
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let (tu, tv) = (s(u - iu), s(v - iv));
        let corner = |dx: i32, dy: i32| {
            let (cx, cy) = ((iu as i32 + dx).rem_euclid(cells), (iv as i32 + dy).rem_euclid(cells));
            hash(cx + cy * 311 + salt * 7919)
        };
        let top = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * tu;
        let low = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * tu;
        top + (low - top) * tv
    };
    let raw: Vec<f32> = (0..256 * 256)
        .map(|i| {
            let (x, y) = ((i % 256) as f32, (i / 256) as f32);
            layer(x, y, 8, 1) * 0.50 + layer(x, y, 16, 2) * 0.27 + layer(x, y, 32, 3) * 0.15 + layer(x, y, 64, 4) * 0.08
        })
        .collect();
    let (lo, hi) = raw.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    Box::new(std::array::from_fn(|i| ((raw[i] - lo) / (hi - lo) * 255.0) as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_stay_inside_the_canvas_and_fill_what_they_should() {
        let mut c = Canvas::new(20, 12);
        let red = ink(200, 0, 0);
        c.shape(&[vec2(-30.0, -30.0), vec2(50.0, -30.0), vec2(50.0, 40.0), vec2(-30.0, 40.0)], red);
        assert!(c.px.iter().all(|p| *p == red));
        c.clear();
        c.shape(&[vec2(2.0, 2.0), vec2(6.0, 2.0), vec2(6.0, 5.0), vec2(2.0, 5.0)], red);
        assert_eq!(c.px.iter().filter(|p| **p == red).count(), 12);
        c.limb(vec2(-5.0, 3.0), 3.0, vec2(60.0, 9.0), 1.0, |_, _| red);
        c.oval(vec2(19.0, 11.0), 6.0, 4.0, |_, _| Some(red));
        c.line(vec2(-9.0, -9.0), vec2(40.0, 30.0), red);
        c.glow(vec2(0.0, 0.0), 9.0, red, 1.0);
        c.shape(&[vec2(f32::NAN, 0.0), vec2(1.0, 1.0)], red);
    }

    #[test]
    fn glowing_pixels_keep_their_colour_in_the_dark() {
        let mut figure = Canvas::new(3, 1);
        figure.put(0, 0, ink(200, 200, 200));
        figure.put(1, 0, shine(200, 200, 200));
        let mut c = Canvas::new(8, 3);
        c.px.fill(ink(9, 9, 9));
        c.paste(&figure, 2, 1, &Light { tint: [0.5; 3], ..Default::default() });
        assert_eq!(c.get(2, 1), ink(100, 100, 100));
        assert_eq!(c.get(3, 1), shine(200, 200, 200));
        assert_eq!(c.get(4, 1), ink(9, 9, 9));
        // Partly outside is fine too.
        c.paste(&figure, -2, -1, &Light { outline: 1.0, ..Default::default() });
        c.paste(&figure, 7, 2, &Light { outline: 1.0, ..Default::default() });
    }

    #[test]
    fn noise_tiles_without_a_seam() {
        for i in 0..256 {
            assert!((grain(255, i) - grain(256, i)).abs() < 0.12 && (grain(i, 255) - grain(i, 256)).abs() < 0.12);
        }
        let mean = (0..65536).map(|i| grain(i & 255, i >> 8)).sum::<f32>() / 65536.0;
        assert!((0.35..0.65).contains(&mean), "{mean}");
    }
}
