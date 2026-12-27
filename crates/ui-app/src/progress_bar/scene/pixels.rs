//! A tiny software canvas for the styles that are real pixel art.

/// RGBA image with premultiplied alpha; row 0 is the top one.
#[derive(Debug, Clone, Default)]
pub struct PixelImage {
    pub w: usize,
    pub h: usize,
    /// Upper left corner in points and the size of one pixel.
    pub origin: [f32; 2],
    pub cell: f32,
    pub px: Vec<[u8; 4]>,
}

impl PixelImage {
    pub fn clear(&mut self) {
        self.px.clear();
        self.w = 0;
        self.h = 0;
    }

    /// Makes the canvas cover the given points and empties it.
    pub fn reset(&mut self, origin: [f32; 2], size: [f32; 2], cell: f32) {
        self.origin = origin;
        self.cell = cell;
        self.w = (size[0] / cell).ceil() as usize;
        self.h = (size[1] / cell).ceil() as usize;
        self.px.clear();
        self.px.resize(self.w * self.h, [0; 4]);
    }

    /// `(x, y of the lower edge, width, height)` in points.
    pub fn rect(&self) -> [f32; 4] {
        let h = self.h as f32 * self.cell;
        [self.origin[0], self.origin[1] - h, self.w as f32 * self.cell, h]
    }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, rgb: [u8; 3]) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = [rgb[0], rgb[1], rgb[2], 255];
        }
    }

    /// Lays a colour over the pixel; `a` from 0 to 1.
    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, rgb: [u8; 3], a: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h && a > 0.0 {
            let p = &mut self.px[y as usize * self.w + x as usize];
            let a = a.min(1.0);
            for (dst, src) in p.iter_mut().zip([rgb[0], rgb[1], rgb[2], 255]) {
                *dst = (f32::from(src) * a + f32::from(*dst) * (1.0 - a)).round() as u8;
            }
        }
    }

    /// Adds light to the pixel without covering it.
    #[inline]
    pub fn light(&mut self, x: i32, y: i32, rgb: [u8; 3], a: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h && a > 0.0 {
            let p = &mut self.px[y as usize * self.w + x as usize];
            for (dst, src) in p.iter_mut().zip(rgb) {
                *dst = dst.saturating_add((f32::from(src) * a) as u8);
            }
        }
    }

    /// Draws text art, one character per pixel, with `pivot` (column, row of the art) at `(x, y)`.
    /// `tilt` leans it by that many pixels per pixel, the way old games rotated things. `ink` gives
    /// the colour of a character at a place on the canvas or nothing.
    pub fn stamp(&mut self, x: i32, y: i32, art: &Art, tilt: f32, ink: impl Fn(u8, i32, i32) -> Option<[u8; 3]>) {
        for (row, line) in art.rows.iter().enumerate() {
            let line = line.as_bytes();
            for (col, &ch) in line.iter().enumerate() {
                if ch == b'.' {
                    continue;
                }
                let col = if art.flip { line.len() - 1 - col } else { col };
                let (cx, cy) = (col as i32 - art.pivot.0, row as i32 - art.pivot.1);
                let px = x + cx - (cy as f32 * tilt).round() as i32;
                let py = y + cy + (cx as f32 * tilt).round() as i32;
                if let Some(rgb) = ink(ch, px, py) {
                    self.put(px, py, rgb);
                }
            }
        }
    }

    /// Straight line of single pixels.
    pub fn line(&mut self, from: [f32; 2], to: [f32; 2], rgb: [u8; 3], a: f32) {
        let n = (to[0] - from[0]).abs().max((to[1] - from[1]).abs()).ceil().max(1.0);
        for i in 0..=n as usize {
            let t = i as f32 / n;
            let (x, y) = (from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t);
            self.blend(x.floor() as i32, y.floor() as i32, rgb, a);
        }
    }
}

/// Picture made of characters; a dot is see-through.
#[derive(Debug, Clone, Copy)]
pub struct Art {
    pub rows: &'static [&'static str],
    pub pivot: (i32, i32),
    pub flip: bool,
}

impl Art {
    pub const fn new(rows: &'static [&'static str], pivot: (i32, i32)) -> Self {
        Self { rows, pivot, flip: false }
    }

    pub const fn flipped(mut self, flip: bool) -> Self {
        self.flip = flip;
        self
    }
}

/// Ordered dithering threshold in `[0, 1)`: turns smooth shades into the classic checker patterns.
#[inline]
pub fn bayer(x: i32, y: i32) -> f32 {
    const M: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    (f32::from(M[(y & 3) as usize][(x & 3) as usize]) + 0.5) / 16.0
}
