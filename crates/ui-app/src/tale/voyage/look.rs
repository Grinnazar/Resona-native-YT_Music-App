//! Colours of the voyage: time of day and weather. The sea ramps are the ones of the progress bar.

use crate::progress_bar::scene::rng::{lerp, mix_rgb, Rgb};

const fn c(r: u8, g: u8, b: u8) -> Rgb {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}

#[derive(Debug, Clone, Copy)]
pub struct Look {
    /// From straight up down to the horizon.
    pub sky: [Rgb; 4],
    /// Sun or moon, and the light around it.
    pub orb: Rgb,
    pub halo: Rgb,
    /// Sunlit edge, body, shade, belly.
    pub clouds: [Rgb; 4],
    /// From the deep up to the foam.
    pub sea: [Rgb; 6],
    /// Air between us and far things.
    pub haze: Rgb,
    /// Light on figures, and the bright edge the sun or moon gives them.
    pub tint: Rgb,
    pub rim: Rgb,
    pub stars: f32,
    /// How many fair weather clouds, and how closed the grey ceiling is.
    pub puffs: f32,
    pub lid: f32,
    pub mist: f32,
    /// Place of the sun or moon: 0..1 across, 0..1 from the horizon up; and its size.
    pub orb_at: [f32; 2],
    pub orb_r: f32,
    /// How much lamps matter, 0 at noon to 1 at night.
    pub dark: f32,
}

pub const DAWN: Look = Look {
    sky: [c(74, 92, 158), c(146, 132, 184), c(236, 160, 160), c(255, 208, 156)],
    orb: c(255, 240, 200),
    halo: c(255, 150, 90),
    clouds: [c(255, 226, 190), c(244, 178, 164), c(198, 132, 160), c(136, 106, 158)],
    sea: [c(26, 48, 98), c(46, 84, 134), c(86, 122, 160), c(166, 150, 176), c(240, 186, 164), c(255, 238, 214)],
    haze: c(240, 178, 162),
    tint: [1.0, 0.88, 0.86],
    rim: c(120, 60, 24),
    stars: 0.12,
    puffs: 0.8,
    lid: 0.0,
    mist: 0.25,
    orb_at: [0.74, 0.22],
    orb_r: 13.0,
    dark: 0.35,
};

pub const DAY: Look = Look {
    sky: [c(52, 116, 200), c(84, 156, 222), c(140, 198, 234), c(206, 234, 234)],
    orb: c(255, 252, 226),
    halo: c(150, 130, 80),
    clouds: [c(255, 255, 250), c(226, 240, 246), c(170, 202, 228), c(126, 164, 206)],
    sea: [c(14, 50, 104), c(22, 78, 140), c(34, 116, 172), c(70, 164, 196), c(146, 214, 220), c(242, 252, 250)],
    haze: c(176, 214, 230),
    tint: [1.0, 1.0, 1.0],
    rim: c(36, 34, 24),
    stars: 0.0,
    puffs: 1.0,
    lid: 0.0,
    mist: 0.0,
    orb_at: [0.70, 0.86],
    orb_r: 11.0,
    dark: 0.0,
};

pub const GOLD: Look = Look {
    sky: [c(66, 62, 126), c(150, 84, 132), c(236, 122, 96), c(255, 200, 104)],
    orb: c(255, 242, 178),
    halo: c(255, 130, 50),
    clouds: [c(255, 214, 142), c(244, 134, 102), c(178, 82, 108), c(102, 58, 112)],
    sea: [c(28, 32, 82), c(52, 50, 112), c(108, 72, 128), c(190, 100, 112), c(250, 164, 100), c(255, 236, 186)],
    haze: c(236, 134, 104),
    tint: [1.0, 0.80, 0.70],
    rim: c(130, 70, 22),
    stars: 0.1,
    puffs: 0.9,
    lid: 0.0,
    mist: 0.1,
    orb_at: [0.72, 0.17],
    orb_r: 18.0,
    dark: 0.4,
};

pub const DUSK: Look = Look {
    sky: [c(26, 26, 72), c(58, 46, 108), c(128, 72, 134), c(232, 126, 130)],
    orb: c(255, 220, 190),
    halo: c(200, 80, 90),
    clouds: [c(236, 148, 150), c(150, 88, 140), c(88, 60, 120), c(50, 42, 94)],
    sea: [c(14, 20, 58), c(26, 34, 86), c(48, 52, 116), c(96, 76, 142), c(196, 122, 150), c(248, 210, 206)],
    haze: c(150, 86, 134),
    tint: [0.74, 0.66, 0.86],
    rim: c(120, 56, 62),
    stars: 0.55,
    puffs: 0.7,
    lid: 0.0,
    mist: 0.15,
    orb_at: [0.78, 0.05],
    orb_r: 15.0,
    dark: 0.75,
};

pub const NIGHT: Look = Look {
    sky: [c(8, 12, 36), c(14, 24, 62), c(24, 46, 92), c(54, 88, 128)],
    orb: c(244, 246, 222),
    halo: c(90, 120, 160),
    clouds: [c(150, 176, 206), c(74, 98, 144), c(40, 56, 98), c(22, 32, 66)],
    sea: [c(11, 19, 46), c(16, 37, 79), c(23, 65, 120), c(36, 99, 156), c(143, 204, 224), c(237, 249, 251)],
    haze: c(30, 56, 100),
    tint: [0.50, 0.58, 0.86],
    rim: c(70, 92, 120),
    stars: 1.0,
    puffs: 0.55,
    lid: 0.0,
    mist: 0.1,
    orb_at: [0.76, 0.66],
    orb_r: 13.0,
    dark: 1.0,
};

pub const STORM: Look = Look {
    sky: [c(18, 24, 42), c(30, 40, 62), c(48, 62, 84), c(82, 104, 122)],
    orb: c(150, 170, 180),
    halo: c(30, 40, 50),
    clouds: [c(112, 130, 146), c(72, 84, 106), c(46, 54, 76), c(27, 32, 52)],
    sea: [c(9, 22, 40), c(14, 40, 62), c(22, 64, 86), c(44, 100, 116), c(118, 170, 174), c(222, 238, 234)],
    haze: c(58, 78, 98),
    tint: [0.60, 0.68, 0.80],
    rim: c(36, 48, 56),
    stars: 0.0,
    puffs: 0.0,
    lid: 1.0,
    mist: 0.2,
    orb_at: [0.7, 0.9],
    orb_r: 0.0,
    dark: 0.85,
};

/// Sick green calm in which other ships drift.
pub const HAUNTED: Look = Look {
    sky: [c(16, 32, 40), c(30, 56, 62), c(58, 92, 92), c(110, 146, 134)],
    orb: c(220, 244, 216),
    halo: c(60, 110, 90),
    clouds: [c(142, 176, 160), c(92, 126, 120), c(58, 88, 90), c(32, 54, 62)],
    sea: [c(8, 24, 32), c(14, 42, 50), c(26, 66, 70), c(54, 100, 96), c(134, 180, 160), c(226, 246, 226)],
    haze: c(92, 128, 120),
    tint: [0.58, 0.74, 0.72],
    rim: c(50, 84, 66),
    stars: 0.15,
    puffs: 0.0,
    lid: 0.35,
    mist: 1.0,
    orb_at: [0.70, 0.55],
    orb_r: 15.0,
    dark: 0.9,
};

pub const POLAR: Look = Look {
    sky: [c(6, 10, 34), c(12, 28, 62), c(26, 62, 98), c(86, 140, 160)],
    orb: c(236, 250, 250),
    halo: c(70, 120, 140),
    clouds: [c(176, 214, 220), c(98, 142, 170), c(54, 86, 126), c(26, 46, 84)],
    sea: [c(8, 24, 54), c(14, 46, 84), c(24, 80, 120), c(58, 130, 156), c(160, 220, 222), c(246, 255, 253)],
    haze: c(60, 108, 136),
    tint: [0.64, 0.78, 0.94],
    rim: c(50, 84, 90),
    stars: 0.9,
    puffs: 0.2,
    lid: 0.0,
    mist: 0.25,
    orb_at: [0.86, 0.30],
    orb_r: 9.0,
    dark: 0.8,
};

/// Blood red evening: the pirates' sky.
pub const EMBER: Look = Look {
    sky: [c(40, 22, 46), c(92, 34, 58), c(176, 62, 58), c(250, 142, 74)],
    orb: c(255, 214, 140),
    halo: c(230, 80, 30),
    clouds: [c(255, 168, 98), c(196, 78, 68), c(118, 46, 68), c(62, 32, 58)],
    sea: [c(18, 16, 42), c(36, 28, 66), c(78, 42, 80), c(142, 62, 78), c(234, 130, 86), c(255, 226, 186)],
    haze: c(168, 70, 66),
    tint: [0.90, 0.68, 0.66],
    rim: c(140, 60, 26),
    stars: 0.1,
    puffs: 0.75,
    lid: 0.25,
    mist: 0.1,
    orb_at: [0.66, 0.20],
    orb_r: 21.0,
    dark: 0.6,
};

impl Look {
    pub fn blend(a: &Look, b: &Look, t: f32) -> Look {
        if t <= 0.0 {
            return *a;
        }
        if t >= 1.0 {
            return *b;
        }
        let row = |x: [Rgb; 4], y: [Rgb; 4]| std::array::from_fn(|i| mix_rgb(x[i], y[i], t));
        // The sun does not slide sideways across the sky: it sets here and rises there.
        let far = (a.orb_at[0] - b.orb_at[0]).abs() + (a.orb_at[1] - b.orb_at[1]).abs() > 0.02;
        let (orb_at, orb_r) = if !far {
            (a.orb_at, lerp(a.orb_r, b.orb_r, t))
        } else if t < 0.5 {
            ([a.orb_at[0], lerp(a.orb_at[1], -0.35, (t * 2.0).powi(2))], a.orb_r)
        } else {
            ([b.orb_at[0], lerp(b.orb_at[1], -0.35, (2.0 - t * 2.0).powi(2))], b.orb_r)
        };
        Look {
            sky: row(a.sky, b.sky),
            orb: mix_rgb(a.orb, b.orb, t),
            halo: mix_rgb(a.halo, b.halo, t),
            clouds: row(a.clouds, b.clouds),
            sea: std::array::from_fn(|i| mix_rgb(a.sea[i], b.sea[i], t)),
            haze: mix_rgb(a.haze, b.haze, t),
            tint: mix_rgb(a.tint, b.tint, t),
            rim: mix_rgb(a.rim, b.rim, t),
            stars: lerp(a.stars, b.stars, t),
            puffs: lerp(a.puffs, b.puffs, t),
            lid: lerp(a.lid, b.lid, t),
            mist: lerp(a.mist, b.mist, t),
            orb_at,
            orb_r,
            dark: lerp(a.dark, b.dark, t),
        }
    }

    /// A lightning bolt or an explosion brightens everything for a moment.
    pub fn flash(mut self, k: f32) -> Look {
        if k <= 0.01 {
            return self;
        }
        let light = c(214, 230, 246);
        let up = |c: Rgb, by: f32| mix_rgb(c, light, (k * by).min(0.9));
        self.sky = self.sky.map(|c| up(c, 0.45));
        self.clouds = [up(self.clouds[0], 0.9), up(self.clouds[1], 0.75), up(self.clouds[2], 0.5), up(self.clouds[3], 0.3)];
        self.haze = up(self.haze, 0.5);
        for (i, s) in self.sea.iter_mut().enumerate() {
            *s = up(*s, 0.10 + 0.09 * i as f32);
        }
        self.tint = [self.tint[0] + 0.55 * k, self.tint[1] + 0.55 * k, self.tint[2] + 0.5 * k];
        self.rim = up(self.rim, 0.8);
        self
    }
}
