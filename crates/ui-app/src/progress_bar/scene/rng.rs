//! Randomness and smooth noise. Everything is seeded per song, so a song always looks like itself
//! and no two songs look alike.

use std::f32::consts::TAU;

/// Small xorshift generator.
#[derive(Debug, Clone)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: f32, salt: u32) -> Self {
        let mut state = mix(seed.to_bits() ^ mix(salt.wrapping_add(0x9E37_79B9)));
        if state == 0 {
            state = 0x1234_5678;
        }
        Self(state)
    }

    /// Next value in `[0, 1)`.
    #[inline]
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    #[inline]
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    /// Next value in `[-1, 1)`.
    #[inline]
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    #[inline]
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    /// `true` on average `per_sec` times a second when asked every `dt` seconds.
    #[inline]
    pub fn rate(&mut self, per_sec: f32, dt: f32) -> bool {
        self.chance(per_sec * dt)
    }

    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n.saturating_sub(1))
    }

    /// Roughly normal distributed value with mean 0 and deviation 1.
    #[inline]
    pub fn normal(&mut self) -> f32 {
        (self.unit() + self.unit() + self.unit() + self.unit() - 2.0) * 1.732
    }
}

#[inline]
const fn mix(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^ (h >> 16)
}

/// Fixed random value in `[0, 1)` for an integer.
#[inline]
pub fn hash(n: i32) -> f32 {
    (mix(n as u32 ^ 0x5BD1_E995) >> 8) as f32 / (1u32 << 24) as f32
}

#[inline]
fn hash3(x: i32, y: i32, z: i32) -> f32 {
    hash(x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ z.wrapping_mul(1_274_126_177))
}

#[inline]
fn fade(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Smooth noise in `[-1, 1]` over a line.
#[inline]
pub fn noise1(x: f32) -> f32 {
    let i = x.floor();
    let t = fade(x - i);
    let i = i as i32;
    (hash(i) * (1.0 - t) + hash(i.wrapping_add(1)) * t) * 2.0 - 1.0
}

/// Smooth noise in `[-1, 1]` over a volume; use time as the third axis for patterns that never loop.
pub fn noise3(x: f32, y: f32, z: f32) -> f32 {
    let (ix, iy, iz) = (x.floor(), y.floor(), z.floor());
    let (tx, ty, tz) = (fade(x - ix), fade(y - iy), fade(z - iz));
    let (ix, iy, iz) = (ix as i32, iy as i32, iz as i32);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let edge = |dy: i32, dz: i32| lerp(hash3(ix, iy + dy, iz + dz), hash3(ix + 1, iy + dy, iz + dz), tx);
    let plane = |dz: i32| lerp(edge(0, dz), edge(1, dz), ty);
    lerp(plane(0), plane(1), tz) * 2.0 - 1.0
}

/// Two octaves of [`noise3`].
pub fn fbm3(x: f32, y: f32, z: f32) -> f32 {
    noise3(x, y, z) * 0.68 + noise3(x * 2.17 + 31.0, y * 2.17 - 7.0, z * 1.6 + 5.0) * 0.32
}

/// Turbulent wind that neither gathers nor thins out anywhere: the curl of a noise field.
pub fn curl(x: f32, y: f32, z: f32) -> (f32, f32) {
    const E: f32 = 0.08;
    let dx = noise3(x + E, y, z) - noise3(x - E, y, z);
    let dy = noise3(x, y + E, z) - noise3(x, y - E, z);
    (dy / (2.0 * E), -dx / (2.0 * E))
}

/// A value that strolls around zero at its own pace (Ornstein-Uhlenbeck process) instead of
/// repeating like a sine. Stays within about `[-1, 1]`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Wander {
    pub value: f32,
    drift: f32,
}

impl Wander {
    /// `tau` is roughly how many seconds it keeps going one way.
    pub fn step(&mut self, rng: &mut Rng, dt: f32, tau: f32) -> f32 {
        let k = dt / tau;
        self.drift += -self.drift * k * 2.0 + rng.normal() * (2.0 * k).sqrt();
        self.value += (self.drift - self.value * 1.4) * k * 1.6;
        self.value
    }
}

/// A critically damped follower: moves smoothly towards a target without overshooting.
#[derive(Debug, Clone, Copy, Default)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
}

impl Spring {
    /// `hz` is the natural frequency, `damping` 1.0 settles fastest, lower values swing.
    #[inline]
    pub fn step(&mut self, target: f32, hz: f32, damping: f32, dt: f32) -> f32 {
        let w = TAU * hz;
        // Implicit integration: stable at any frame rate.
        let f = 1.0 + 2.0 * dt * damping * w;
        let hww = dt * w * w;
        let det = 1.0 / (f + dt * hww);
        let x = (f * self.x + dt * self.v + dt * hww * target) * det;
        self.v = (self.v + hww * (target - self.x)) * det;
        self.x = x;
        x
    }
}

/// Moves `value` towards `target`, covering 63 % of the way in `tau` seconds.
#[inline]
pub fn ease(value: &mut f32, target: f32, tau: f32, dt: f32) {
    *value += (target - *value) * (1.0 - (-dt / tau).exp());
}

#[inline]
pub fn smoothstep(lo: f32, hi: f32, x: f32) -> f32 {
    fade(((x - lo) / (hi - lo)).clamp(0.0, 1.0))
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub type Rgb = [f32; 3];

#[inline]
pub fn mix_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}

#[inline]
pub fn scale_rgb(c: Rgb, k: f32) -> Rgb {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// Hue in turns, saturation and value in `[0, 1]`.
pub fn hsv(h: f32, s: f32, v: f32) -> Rgb {
    let channel = |shift: f32| {
        let k = ((h + shift).rem_euclid(1.0) * 6.0 - 3.0).abs() - 1.0;
        v * (1.0 - s + s * k.clamp(0.0, 1.0))
    };
    [channel(0.0), channel(2.0 / 3.0), channel(1.0 / 3.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs_differ_but_each_one_is_reproducible() {
        let draw = |seed| { let mut r = Rng::new(seed, 1); [r.unit(), r.unit(), r.unit()] };
        assert_eq!(draw(0.25), draw(0.25));
        assert_ne!(draw(0.25), draw(0.2500001));
        assert_ne!(draw(0.0), draw(0.5));
        let mut r = Rng::new(0.7, 3);
        let mean = (0..4000).map(|_| r.normal()).sum::<f32>() / 4000.0;
        assert!(mean.abs() < 0.08, "{mean}");
    }

    #[test]
    fn wander_stays_in_bounds_and_does_not_loop() {
        let mut r = Rng::new(0.3, 9);
        let mut w = Wander::default();
        let track: Vec<f32> = (0..60 * 120).map(|_| w.step(&mut r, 1.0 / 60.0, 0.8)).collect();
        assert!(track.iter().all(|v| v.abs() < 3.0));
        assert!(track.iter().any(|v| *v > 0.4) && track.iter().any(|v| *v < -0.4));
        // Compare a stretch with every later stretch: a loop would match almost perfectly somewhere.
        let closest = (240..track.len() - 240)
            .map(|at| (0..240).map(|i| (track[i] - track[at + i]).abs()).sum::<f32>() / 240.0)
            .fold(f32::MAX, f32::min);
        assert!(closest > 0.03, "repeats itself: {closest}");
    }

    #[test]
    fn curl_has_no_sources() {
        for i in 0..50 {
            let (x, y, z) = (i as f32 * 0.37, i as f32 * 0.21, i as f32 * 0.11);
            let e = 0.01;
            let div = (curl(x + e, y, z).0 - curl(x - e, y, z).0 + curl(x, y + e, z).1 - curl(x, y - e, z).1) / (2.0 * e);
            assert!(div.abs() < 0.3, "divergence {div}");
        }
    }
}
