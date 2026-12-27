//! Colours of the night, the moon with its clouds, and the shapes that stand far away in the fog.

use egui::vec2;

use super::solid::{v3, Air, Eye, Painter, V3};
use crate::progress_bar::scene::rng::{ease, hash, lerp, mix_rgb, noise1, smoothstep, Rgb, Rng};
use crate::tale::canvas::{bayer, Canvas, Grain, Ink};

/// How a place is lit.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub fog: Rgb,
    /// How far one can see, in metres.
    pub far: f32,
    /// Light from everywhere, from the moon.
    pub calm: Rgb,
    pub beam: Rgb,
    /// Upper sky, clouds, face of the moon.
    pub top: Rgb,
    pub cloud: Rgb,
    pub disc: Rgb,
    /// Radius of the moon in radians.
    pub size: f32,
    /// How much of the sky the clouds cover, and how clear the stars are.
    pub cover: f32,
    pub stars: f32,
}

impl Look {
    pub fn blend(a: &Self, b: &Self, t: f32) -> Self {
        Self {
            fog: mix_rgb(a.fog, b.fog, t),
            far: lerp(a.far, b.far, t),
            calm: mix_rgb(a.calm, b.calm, t),
            beam: mix_rgb(a.beam, b.beam, t),
            top: mix_rgb(a.top, b.top, t),
            cloud: mix_rgb(a.cloud, b.cloud, t),
            disc: mix_rgb(a.disc, b.disc, t),
            size: lerp(a.size, b.size, t),
            cover: lerp(a.cover, b.cover, t),
            stars: lerp(a.stars, b.stars, t),
        }
    }
}

/// The colours everybody knows from the progress bar: pale teal fog and black stones.
pub const TEAL: Look = Look {
    fog: [0.50, 0.73, 0.76],
    far: 19.0,
    calm: [0.56, 0.69, 0.75],
    beam: [0.38, 0.50, 0.50],
    top: [0.16, 0.29, 0.36],
    cloud: [0.62, 0.82, 0.82],
    disc: [0.94, 1.0, 0.95],
    size: 0.17,
    cover: 0.5,
    stars: 0.25,
};
/// White stone under a cold moon.
pub const PALE: Look = Look {
    fog: [0.36, 0.42, 0.57],
    far: 21.0,
    calm: [0.50, 0.55, 0.70],
    beam: [0.86, 0.92, 1.02],
    top: [0.07, 0.09, 0.18],
    cloud: [0.52, 0.58, 0.74],
    disc: [1.0, 1.0, 1.0],
    size: 0.17,
    cover: 0.6,
    stars: 0.5,
};
/// The sky above the church when its vault opens.
pub const HEAVEN: Look = Look {
    fog: [0.30, 0.20, 0.40],
    far: 42.0,
    calm: [0.56, 0.48, 0.70],
    beam: [0.72, 0.62, 0.84],
    top: [0.05, 0.04, 0.15],
    cloud: [0.40, 0.26, 0.50],
    disc: [1.0, 0.92, 0.96],
    size: 0.30,
    cover: 0.18,
    stars: 1.6,
};
/// Death has met a cat.
pub const LOVE: Look = Look {
    fog: [0.62, 0.38, 0.56],
    far: 34.0,
    calm: [0.68, 0.55, 0.70],
    beam: [0.96, 0.72, 0.88],
    top: [0.16, 0.08, 0.26],
    cloud: [0.80, 0.48, 0.68],
    disc: [1.0, 0.80, 0.88],
    size: 0.36,
    cover: 0.35,
    stars: 1.0,
};
/// The same night after the angels woke up.
pub const SILVER: Look = Look {
    fog: [0.50, 0.60, 0.76],
    far: 27.0,
    calm: [0.60, 0.66, 0.80],
    beam: [1.02, 1.08, 1.18],
    top: [0.10, 0.14, 0.28],
    cloud: [0.70, 0.76, 0.90],
    disc: [1.0, 1.0, 1.0],
    size: 0.18,
    cover: 0.35,
    stars: 1.0,
};
/// The hour in which every grave has its light: darker, but one can see far.
pub const VIGIL: Look = Look {
    fog: [0.22, 0.34, 0.42],
    far: 27.0,
    calm: [0.34, 0.44, 0.54],
    beam: [0.34, 0.44, 0.48],
    top: [0.05, 0.09, 0.15],
    cloud: [0.40, 0.56, 0.62],
    disc: [0.96, 1.0, 0.95],
    size: 0.18,
    cover: 0.4,
    stars: 0.9,
};
pub const LAKE: Look = Look {
    fog: [0.27, 0.38, 0.56],
    far: 27.0,
    calm: [0.52, 0.58, 0.82],
    beam: [0.46, 0.56, 0.70],
    top: [0.05, 0.07, 0.18],
    cloud: [0.46, 0.58, 0.78],
    disc: [0.96, 0.98, 1.0],
    size: 0.20,
    cover: 0.32,
    stars: 1.0,
};
pub const ABSINTHE: Look = Look {
    fog: [0.30, 0.47, 0.36],
    far: 20.0,
    calm: [0.46, 0.60, 0.50],
    beam: [0.40, 0.58, 0.42],
    top: [0.05, 0.11, 0.10],
    cloud: [0.44, 0.66, 0.50],
    disc: [0.92, 1.0, 0.76],
    size: 0.18,
    cover: 0.5,
    stars: 0.5,
};
pub const ROSES: Look = Look {
    fog: [0.42, 0.30, 0.46],
    far: 15.0,
    calm: [0.52, 0.44, 0.62],
    beam: [0.52, 0.40, 0.56],
    top: [0.09, 0.06, 0.16],
    cloud: [0.62, 0.44, 0.62],
    disc: [1.0, 0.86, 0.94],
    size: 0.18,
    cover: 0.4,
    stars: 0.7,
};
pub const TEMPEST: Look = Look {
    fog: [0.28, 0.38, 0.44],
    far: 21.0,
    calm: [0.44, 0.53, 0.63],
    beam: [0.42, 0.50, 0.56],
    top: [0.07, 0.10, 0.15],
    cloud: [0.34, 0.44, 0.50],
    disc: [0.80, 0.90, 0.92],
    size: 0.13,
    cover: 1.0,
    stars: 0.0,
};
pub const BLOOD: Look = Look {
    fog: [0.54, 0.17, 0.19],
    far: 28.0,
    calm: [0.58, 0.38, 0.47],
    beam: [0.86, 0.34, 0.30],
    top: [0.07, 0.02, 0.06],
    cloud: [0.52, 0.16, 0.18],
    disc: [1.0, 0.42, 0.32],
    size: 0.34,
    cover: 0.5,
    stars: 0.4,
};
pub const NAVE: Look = Look {
    fog: [0.19, 0.12, 0.23],
    far: 36.0,
    calm: [0.46, 0.39, 0.56],
    beam: [0.30, 0.22, 0.34],
    top: [0.02, 0.01, 0.03],
    cloud: [0.10, 0.06, 0.12],
    disc: [1.0, 0.7, 0.9],
    size: 0.0,
    cover: 0.0,
    stars: 0.0,
};
/// The wild ride under a harvest moon.
pub const HUNT: Look = Look { fog: [0.40, 0.22, 0.24], far: 26.0, calm: [0.52, 0.42, 0.50], beam: [0.78, 0.50, 0.34], top: [0.07, 0.04, 0.16], cloud: [0.74, 0.36, 0.34], disc: [1.0, 0.74, 0.40], size: 0.34, cover: 0.46, stars: 0.8 };
/// The concert of the dead.
pub const STAGE: Look = Look { fog: [0.25, 0.17, 0.42], far: 32.0, calm: [0.54, 0.49, 0.74], beam: [0.52, 0.48, 0.70], top: [0.04, 0.02, 0.13], cloud: [0.52, 0.34, 0.74], disc: [1.0, 0.94, 1.0], size: 0.25, cover: 0.40, stars: 1.2 };
/// High above the fog on the back of the raven: a clear night, a storm, and the great light.
pub const ABOVE: Look = Look {
    fog: [0.30, 0.38, 0.56],
    far: 62.0,
    calm: [0.42, 0.46, 0.62],
    beam: [0.52, 0.56, 0.70],
    top: [0.03, 0.05, 0.17],
    cloud: [0.56, 0.64, 0.86],
    disc: [1.0, 1.0, 0.94],
    size: 0.26,
    cover: 0.36,
    stars: 1.4,
};
pub const STORM: Look = Look { fog: [0.20, 0.29, 0.38], far: 56.0, calm: [0.48, 0.55, 0.66], beam: [0.42, 0.50, 0.60], top: [0.03, 0.05, 0.11], cloud: [0.42, 0.52, 0.62], disc: [0.86, 0.94, 0.96], size: 0.22, cover: 0.80, stars: 0.3 };
pub const GLORY: Look = Look { fog: [0.56, 0.36, 0.54], far: 74.0, calm: [0.54, 0.46, 0.62], beam: [0.72, 0.52, 0.56], top: [0.10, 0.05, 0.26], cloud: [1.0, 0.66, 0.74], disc: [1.0, 0.90, 0.80], size: 0.42, cover: 0.42, stars: 1.6 };
/// Among the bones under the church, before and after the first note.
pub const CRYPT: Look = Look {
    fog: [0.07, 0.09, 0.13],
    far: 20.0,
    calm: [0.24, 0.27, 0.34],
    beam: [0.05, 0.05, 0.06],
    top: [0.01, 0.01, 0.02],
    cloud: [0.05, 0.05, 0.07],
    disc: [0.9, 0.9, 1.0],
    size: 0.0,
    cover: 0.0,
    stars: 0.0,
};
pub const CHOIR: Look = Look { fog: [0.19, 0.11, 0.12], far: 24.0, calm: [0.42, 0.34, 0.36], ..CRYPT };
/// Under the beams of the clock tower, before and after midnight.
pub const CLOCK: Look = Look {
    fog: [0.10, 0.13, 0.20],
    far: 34.0,
    calm: [0.30, 0.32, 0.42],
    beam: [0.10, 0.12, 0.16],
    top: [0.05, 0.08, 0.17],
    cloud: [0.44, 0.56, 0.70],
    disc: [0.96, 1.0, 0.98],
    size: 0.20,
    cover: 0.3,
    stars: 1.0,
};
pub const TWELVE: Look = Look {
    fog: [0.20, 0.13, 0.22],
    far: 36.0,
    calm: [0.42, 0.34, 0.44],
    beam: [0.16, 0.12, 0.16],
    top: [0.09, 0.06, 0.20],
    cloud: [0.66, 0.44, 0.58],
    disc: [1.0, 0.94, 0.82],
    size: 0.20,
    cover: 0.3,
    stars: 1.2,
};
/// The last hour before the sun: blue and quiet.
pub const EARLY: Look = Look {
    fog: [0.52, 0.56, 0.74],
    far: 26.0,
    calm: [0.54, 0.56, 0.72],
    beam: [0.42, 0.44, 0.58],
    top: [0.12, 0.17, 0.38],
    cloud: [0.62, 0.58, 0.78],
    disc: [0.86, 0.84, 0.98],
    size: 0.13,
    cover: 0.45,
    stars: 0.8,
};
pub const DAWN: Look = Look {
    fog: [0.88, 0.68, 0.62],
    far: 34.0,
    calm: [0.70, 0.64, 0.72],
    beam: [0.86, 0.62, 0.46],
    top: [0.36, 0.44, 0.66],
    cloud: [1.0, 0.80, 0.70],
    disc: [1.0, 0.95, 0.78],
    size: 0.12,
    cover: 0.55,
    stars: 0.15,
};

const TURN: f32 = std::f32::consts::TAU;
const AROUND: i32 = 2048;
const TALL: i32 = 96;

/// Shapes at the end of the world, once around: two layers of hills with trees, crosses and towers.
struct Rim {
    /// Lowest free row for every column, and twigs above it as a mask.
    mask: Vec<u8>,
}

pub struct Sky {
    rims: [Rim; 2],
    /// Mountains instead, for those who fly.
    crests: Option<[Rim; 2]>,
    pub high: bool,
    /// Where the moon stands: yaw and height in radians.
    pub moon: [f32; 2],
    pub time: f32,
    pub wind: f32,
    /// White-out of a lightning bolt, 0..1, and where it stands.
    pub flash: f32,
    pub bolt: Option<Bolt>,
    /// How strongly the glow around the moon breathes.
    pub breath: f32,
    /// Lights that have risen from the lake: how many of them are up there, 0..1.
    pub lanterns: f32,
    /// The disc is the sun, not the moon: 0..1.
    pub sun: f32,
    /// Seconds, without the wind.
    clock: f32,
    seed: i32,
}

/// One lightning bolt as a jagged line in yaw and height.
#[derive(Clone)]
pub struct Bolt {
    pub points: Vec<[f32; 2]>,
    pub twigs: Vec<[[f32; 2]; 2]>,
    pub age: f32,
}

fn rim(rng: &mut Rng, near: bool) -> Rim {
    let mut c = Canvas::new(AROUND, TALL);
    let solid: Ink = [255; 4];
    let k = if near { 1.0 } else { 0.6 };
    let base = if near { 14.0 } else { 20.0 };
    let phase = rng.range(0.0, 90.0);
    // Hills that close the circle without a seam.
    let hill = |x: i32| {
        let a = x as f32 / AROUND as f32 * TURN;
        base + 9.0 * k * noise1(phase + 3.0 * a.cos() + 40.0) + 7.0 * k * noise1(phase + 3.4 * a.sin()) + 2.0 * noise1(phase + 11.0 * (a * 2.0).cos())
    };
    for x in 0..AROUND {
        let top = TALL - hill(x) as i32;
        for y in top..TALL {
            c.put(x, y, solid);
        }
    }
    let mut x = 10.0;
    while x < AROUND as f32 - 40.0 {
        let foot = TALL as f32 - hill(x as i32) + 1.0;
        let kind = rng.unit();
        if kind < 0.42 {
            // Dead tree.
            let tall = rng.range(24.0, 52.0) * k;
            let mut open = vec![(vec2(x, foot), -1.57 + rng.signed() * 0.12, tall * 0.36, 0)];
            while let Some((p, a, l, d)) = open.pop() {
                let q = p + vec2(a.cos(), a.sin()) * l;
                if d < 2 {
                    c.limb(p, (1.6 - 0.7 * d as f32) * k, q, (1.0 - 0.4 * d as f32) * k, |_, _| solid);
                } else {
                    c.line(p, q, solid);
                }
                if d < 5 {
                    for s in [-1.0f32, 1.0] {
                        open.push((q, a + s * rng.range(0.2, 0.72), l * rng.range(0.55, 0.84), d + 1));
                    }
                }
            }
            x += rng.range(12.0, 60.0);
        } else if kind < 0.86 {
            // Crosses and stones on the hill.
            for _ in 0..2 + rng.below(4) {
                let foot = TALL as f32 - hill(x as i32) + 1.0;
                let s = rng.range(5.0, 11.0) * k;
                let lean = rng.signed() * 0.12;
                let up = vec2(lean, -1.0) * s;
                let foot = vec2(x, foot);
                if rng.chance(0.6) {
                    c.limb(foot, 0.8 * k, foot + up, 0.8 * k, |_, _| solid);
                    let m = foot + up * 0.66;
                    c.limb(m - vec2(s * 0.32, 0.0), 0.7 * k, m + vec2(s * 0.32, 0.0), 0.7 * k, |_, _| solid);
                } else {
                    c.oval(foot + up * 0.3, s * 0.32, s * 0.5, |_, _| Some(solid));
                }
                x += rng.range(8.0, 15.0) * k + 2.0;
            }
        } else {
            // A lonely tower.
            let w = rng.range(6.0, 10.0) * k;
            let t = rng.range(20.0, 34.0) * k;
            c.shape(&[vec2(x, foot), vec2(x, foot - t), vec2(x + w * 0.5, foot - t * 1.7), vec2(x + w, foot - t), vec2(x + w, foot)], solid);
            c.line(vec2(x + w * 0.5, foot - t * 1.7), vec2(x + w * 0.5, foot - t * 1.7 - 5.0 * k), solid);
            c.shape(&[vec2(x + w, foot), vec2(x + w, foot - t * 0.45), vec2(x + w + 4.0 * k, foot - t * 0.8), vec2(x + w * 3.0, foot - t * 0.8), vec2(x + w * 3.2, foot - t * 0.45), vec2(x + w * 3.2, foot)], solid);
            x += w * 3.0 + rng.range(20.0, 90.0);
        }
    }
    Rim { mask: c.px.iter().map(|p| p[3]).collect() }
}

/// Mountains with castles on them.
fn crest(rng: &mut Rng, near: bool) -> Rim {
    let mut c = Canvas::new(AROUND, TALL);
    let solid: Ink = [255; 4];
    let k = if near { 1.0 } else { 0.74 };
    let n = if near { 34 } else { 46 };
    let wide = AROUND as f32 / n as f32;
    let tops: Vec<[f32; 3]> = (0..n).map(|i| [(i as f32 + rng.unit()) * wide, rng.range(9.0, 40.0) * k, rng.range(0.42, 1.0)]).collect();
    let high = |x: i32| {
        let u = x as f32;
        let top = tops.iter().fold(6.0f32, |m, [at, top, slope]| {
            let d = (u - at).abs();
            m.max(top - d.min(AROUND as f32 - d) * slope)
        });
        top + 2.6 * noise1(u * 0.12) + 1.3 * noise1(u * 0.41 + 50.0)
    };
    for x in 0..AROUND {
        for y in TALL - high(x) as i32..TALL {
            c.put(x, y, solid);
        }
    }
    for [at, top, _] in &tops {
        if *top < 26.0 * k || !(30.0..AROUND as f32 - 30.0).contains(at) || rng.chance(0.35) {
            continue;
        }
        let foot = TALL as f32 - high(*at as i32) + 3.0;
        for i in 0..5 {
            let (x, w) = (at + (i as f32 - 2.0) * 4.6 * k, rng.range(1.6, 2.8) * k);
            let t = rng.range(7.0, 13.0) * k * if i == 2 { 1.5 } else { 1.0 };
            let foot = foot + (i as f32 - 2.0).abs() * 2.6;
            c.shape(&[vec2(x - w, foot + 6.0), vec2(x - w, foot - t), vec2(x, foot - t - 3.6 * w), vec2(x + w, foot - t), vec2(x + w, foot + 6.0)], solid);
        }
        c.shape(&[vec2(at - 10.0 * k, foot + 8.0), vec2(at - 9.0 * k, foot - 3.0 * k), vec2(at + 9.0 * k, foot - 3.0 * k), vec2(at + 10.0 * k, foot + 8.0)], solid);
    }
    Rim { mask: c.px.iter().map(|p| p[3]).collect() }
}

impl Sky {
    /// Gets the mountains ready that one sees from above while `high` is set.
    pub fn climb(&mut self, rng: &mut Rng) {
        self.crests = Some([crest(rng, false), crest(rng, true)]);
    }

    pub fn new(rng: &mut Rng) -> Self {
        Self {
            rims: [rim(rng, false), rim(rng, true)],
            crests: None,
            high: false,
            // Beside the picture's middle when one looks up the path.
            moon: [rng.range(0.56, 0.74) * if rng.chance(0.5) { 1.0 } else { -1.0 }, rng.range(0.27, 0.36)],
            time: rng.range(0.0, 400.0),
            wind: 1.0,
            flash: 0.0,
            bolt: None,
            breath: 0.0,
            lanterns: 0.0,
            sun: 0.0,
            clock: 0.0,
            seed: rng.below(250) as i32,
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt * self.wind;
        self.clock += dt;
        self.flash *= (-dt / 0.13).exp();
        if let Some(b) = &mut self.bolt {
            b.age += dt;
            if b.age > 0.34 {
                self.bolt = None;
            }
        }
    }

    /// Lightning strikes somewhere around a direction.
    pub fn strike(&mut self, rng: &mut Rng, yaw: f32) {
        let mut p = [yaw + rng.signed() * 0.35, 0.95];
        let mut points = vec![p];
        let mut twigs = Vec::new();
        while p[1] > 0.03 {
            let q = [p[0] + rng.signed() * 0.075, p[1] - rng.range(0.03, 0.10)];
            if rng.chance(0.32) {
                let mut t = q;
                let side = rng.signed().signum();
                for _ in 0..3 {
                    let u = [t[0] + side * rng.range(0.01, 0.07), t[1] - rng.range(0.01, 0.06)];
                    twigs.push([t, u]);
                    t = u;
                }
            }
            points.push(q);
            p = q;
        }
        self.bolt = Some(Bolt { points, twigs, age: 0.0 });
        self.flash = 1.0;
    }

    /// Where a camera sees the moon: its light side is always round, so it stands a little lower
    /// than its angles say when it is not in the middle. One metre away from the lens.
    pub fn seen_moon(&self, eye: &Eye) -> V3 {
        let off = (self.moon[0] - eye.yaw + TURN * 0.5).rem_euclid(TURN) - TURN * 0.5;
        eye.turn().of(v3(off.clamp(-1.4, 1.4).tan(), (self.moon[1] - eye.pitch).clamp(-1.3, 1.3).tan(), 1.0))
    }

    /// Direction the moonlight comes from.
    pub fn beam_from(&self) -> V3 {
        let [yaw, up] = self.moon;
        let up = up.max(0.10);
        v3(yaw.sin() * up.cos(), up.sin(), yaw.cos() * up.cos())
    }

    pub fn air(&self, look: &Look) -> Air {
        let f = self.flash * 0.9;
        let add = |c: Rgb, k: f32| [c[0] + 0.80 * f * k, c[1] + 0.90 * f * k, c[2] + 1.0 * f * k];
        // Light also comes from the side of the camera, or everything in front of the moon is black.
        Air { fog: add(look.fog, 0.55), far: look.far, calm: add(look.calm, 0.9), moon: add(look.beam, 0.8), moon_from: self.beam_from() }
    }

    /// Fills everything that is still empty after all solid things were drawn. With `mirror` the
    /// sky is also seen upside down below the horizon.
    pub fn draw(&self, p: &mut Painter, look: &Look, mirror: bool) {
        let g = Grain::get();
        let (w, h) = (p.c.w, p.c.h);
        let f = p.f;
        let air = p.air;
        let bright = 1.0 + 0.9 * self.flash;
        let cols: Vec<(f32, i32)> = (0..w)
            .map(|x| {
                let a = p.eye.yaw + ((x as f32 + 0.5 - p.mid.x) / f).atan();
                (a, ((a / TURN).rem_euclid(1.0) * AROUND as f32) as i32 & (AROUND - 1))
            })
            .collect();
        let per = AROUND as f32 / TURN;
        let t = self.time;
        let rims = self.crests.as_ref().filter(|_| self.high).unwrap_or(&self.rims);
        // The moon stays round, wherever in the picture it is.
        let mut off = (self.moon[0] - p.eye.yaw).rem_euclid(TURN);
        if off > TURN * 0.5 {
            off -= TURN;
        }
        let ahead = off.abs() < 1.4;
        let moon = vec2(p.mid.x + f * off.clamp(-1.4, 1.4).tan(), p.mid.y - f * (self.moon[1] - p.eye.pitch).clamp(-1.3, 1.3).tan());
        let glow_k = 1.0 / (look.size * 3.4 + 0.12);
        // Seven tones of sky between the horizon and the top: dithered like on the old console.
        const TONES: f32 = 13.0;
        for y in 0..h {
            let mut el = p.eye.pitch + ((p.mid.y - y as f32 - 0.5) / f).atan();
            if mirror && el < 0.0 {
                el = -el;
            }
            let row = TALL - 1 - ((el + 0.02) * per) as i32;
            if el < -0.06 {
                let c = [(air.fog[0] * 255.0) as u8, (air.fog[1] * 255.0) as u8, (air.fog[2] * 255.0) as u8, 255];
                for i in (y * w) as usize..((y + 1) * w) as usize {
                    if p.empty(i) {
                        p.c.px[i] = c;
                    }
                }
                continue;
            }
            let high = smoothstep(-0.02, 0.85, el);
            let base = mix_rgb(air.fog, look.top, high);
            let flat = 1.0 / (0.16 + el.max(0.0));
            let thick = look.cover * smoothstep(0.02, 0.16, el);
            let starry = look.stars > 0.02 && el > 0.10;
            let sunk = 1.0 - 0.45 * smoothstep(0.30, 0.0, el);
            let dark = [look.top[0] * 0.8, look.top[1] * 0.8, look.top[2] * 0.8];
            // Clouds, moon and halo are soft: every second pixel is enough, the dither hides it.
            let mut soft = [0.0f32; 3];
            let mut done = -2;
            let my_y = (y as f32 + 0.5 - moon.y) / f;
            for x in 0..w {
                let at = (y * w + x) as usize;
                if !p.empty(at) {
                    continue;
                }
                let (a, col) = cols[x as usize];
                if x > done + 1 {
                    done = x;
                    let dx = (x as f32 + 0.5 - moon.x) / f;
                    let r = if ahead { (dx * dx + my_y * my_y).sqrt() } else { 9.0 };
                    let mut c = base;
                    let halo = 1.0 / (1.0 + (r * glow_k) * (r * glow_k) * 6.0);
                    for i in 0..3 {
                        c[i] += look.disc[i] * halo * (0.30 + 0.16 * self.breath);
                    }
                    if r < look.size {
                        // Face of the moon: seas and craters, darker to the rim.
                        let (u, v) = (dx / look.size, my_y / look.size);
                        let seas = g.at((u * 46.0) as i32 + 40 + self.seed, (v * 46.0) as i32 + 90);
                        let fine = g.at((u * 130.0) as i32 + 9, (v * 130.0) as i32 + 60);
                        let dark = 1.0 - self.sun;
                        let shade = 1.02 - 0.34 * dark * smoothstep(0.52, 0.72, seas) - 0.16 * dark * smoothstep(0.5, 0.8, fine) - 0.22 * dark * (u * u + v * v).powi(3) + 0.25 * self.sun;
                        c = [look.disc[0] * shade, look.disc[1] * shade, look.disc[2] * shade];
                    }
                    if thick > 0.01 {
                        let sx = a * 150.0;
                        let n = 0.62 * g.at((sx * 0.55 + t * 1.6) as i32 + self.seed, (el * 330.0 * (0.4 + 0.12 * flat)) as i32) + 0.38 * g.at((sx * 1.9 + t * 3.1) as i32, (el * 800.0) as i32 + 31);
                        let k = smoothstep(0.62 - 0.34 * thick, 0.86 - 0.22 * thick, n);
                        if k > 0.0 {
                            // Clouds shine where the moon is behind them.
                            let near = 0.55 + 0.9 * halo;
                            let cc = [look.cloud[0] * near, look.cloud[1] * near, look.cloud[2] * near];
                            c = mix_rgb(c, cc, k * if r < look.size { 0.62 } else { 0.72 });
                        }
                    }
                    soft = c;
                }
                let mut c = soft;
                // Stars between the clouds.
                if starry {
                    let s = hash(col * 173 + row * 9176 + self.seed);
                    if s > 0.9962 {
                        let tw = 0.55 + 0.45 * noise1(t * 1.6 + s * 90000.0);
                        for v in &mut c {
                            *v += 0.6 * look.stars * tw * high.sqrt();
                        }
                    }
                }
                // Silhouettes.
                if row >= 0 {
                    let i = (row.min(TALL - 1) * AROUND) as usize;
                    let veil = if rims[1].mask[i + col as usize] != 0 {
                        0.34
                    } else if rims[0].mask[i + ((col + 700) & (AROUND - 1)) as usize] != 0 {
                        0.17
                    } else {
                        0.0
                    };
                    if veil > 0.0 {
                        c = mix_rgb(mix_rgb(c, air.fog, 0.42), dark, veil * sunk);
                    }
                }
                let d = bayer(x, y) - 0.5;
                let px = &mut p.c.px[at];
                for i in 0..3 {
                    let v = (c[i] * bright * TONES + d * 0.9).round() / TONES;
                    let v = v * 0.75 + c[i] * bright * 0.25;
                    px[i] = (v.clamp(0.0, 1.0) * 255.0) as u8;
                }
                px[3] = 255;
            }
        }
        self.draw_lanterns(p, mirror);
        self.draw_bolt(p);
    }

    /// Hundreds of small flames drift between the stars.
    fn draw_lanterns(&self, p: &mut Painter, mirror: bool) {
        const MOST: i32 = 260;
        let t = self.clock;
        for i in 0..(self.lanterns * MOST as f32) as i32 {
            let (a, b, c) = (hash(i * 5 + 11), hash(i * 5 + 12), hash(i * 5 + 13));
            let yaw = a * TURN + 0.012 * t * (c - 0.3) + 0.02 * noise1(t * 0.2 + c * 80.0);
            let high = 0.06 + 0.95 * (b + t * 0.0035 * (0.5 + c)).fract().powf(1.3);
            let mut off = (yaw - p.eye.yaw).rem_euclid(TURN);
            if off > TURN * 0.5 {
                off -= TURN;
            }
            if off.abs() > 1.2 {
                continue;
            }
            let x = (p.mid.x + p.f * off.tan()) as i32;
            let flicker = 0.72 + 0.28 * noise1(t * 5.0 + a * 300.0);
            let hue: Ink = if c > 0.8 { [255, 150, 200, 255] } else { [255, 190, 116, 255] };
            for up in [high, -high] {
                if up < 0.0 && !mirror {
                    continue;
                }
                let y = (p.mid.y - p.f * (up - p.eye.pitch).clamp(-1.3, 1.3).tan()) as i32;
                let free = |x: i32, y: i32, p: &Painter| x >= 0 && y >= 0 && x < p.c.w && y < p.c.h && p.empty((y * p.c.w + x) as usize);
                if !free(x, y, p) {
                    continue;
                }
                p.c.add(x, y, [255, 236, 190, 255], flicker);
                let big = c > 0.45;
                for (dx, dy, k) in [(0, 1, 0.75), (1, 0, 0.42), (-1, 0, 0.42), (0, -1, 0.36), (1, 1, 0.42), (-1, 1, 0.42), (0, 2, 0.34)] {
                    if (big || k > 0.4) && free(x + dx, y + dy, p) {
                        p.c.add(x + dx, y + dy, hue, k * flicker);
                    }
                }
            }
        }
    }

    fn draw_bolt(&self, p: &mut Painter) {
        let Some(b) = &self.bolt else { return };
        if b.age > 0.05 && b.age < 0.10 {
            return;
        }
        let spot = |q: &[f32; 2]| {
            let mut da = (q[0] - p.eye.yaw).rem_euclid(TURN);
            if da > TURN * 0.5 {
                da -= TURN;
            }
            (da.abs() < 1.35).then(|| vec2(p.mid.x + p.f * da.tan(), p.mid.y - p.f * (q[1] - p.eye.pitch).clamp(-1.3, 1.3).tan()))
        };
        let fade = 1.0 - smoothstep(0.12, 0.34, b.age);
        let hot: Ink = [255, 255, 255, 255];
        let line = |c: &mut Canvas, a: &[f32; 2], b: &[f32; 2], k: f32, wide: bool| {
            if let (Some(a), Some(b)) = (spot(a), spot(b)) {
                c.walk(a, b, |c, x, y| {
                    c.mix(x, y, hot, k);
                    if wide {
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1)] {
                            c.mix(x + dx, y + dy, [214, 236, 255, 255], k * 0.55);
                        }
                    }
                });
            }
        };
        for q in b.points.windows(2) {
            line(p.c, &q[0], &q[1], fade, true);
        }
        for q in &b.twigs {
            line(p.c, &q[0], &q[1], fade * 0.8, false);
        }
    }
}

/// Follows the volume: fog and moon glow brighter in loud parts.
pub fn breathe(value: &mut f32, loud: f32, dt: f32) {
    ease(value, loud, if loud > *value { 0.12 } else { 0.5 }, dt);
}
