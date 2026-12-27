//! Flexible stalks and the wind that moves them.

use super::rng::{noise3, Rng, Spring};
use super::Pointer;

pub const JOINTS: usize = 5;

/// A chain of springy joints, rooted at one end: grass, flowers, ivy.
#[derive(Debug, Clone)]
pub struct Stalk {
    pub root: [f32; 2],
    /// Direction at the root in radians; a quarter turn points straight up.
    pub angle: f32,
    pub length: f32,
    /// Natural bend over the whole length in radians.
    pub curve: f32,
    joints: [Spring; JOINTS],
}

impl Stalk {
    pub fn new(root: [f32; 2], angle: f32, length: f32, curve: f32) -> Self {
        Self { root, angle, length, curve, joints: [Spring { x: curve / JOINTS as f32, v: 0.0 }; JOINTS] }
    }

    /// `push` is the sideways force; 1.0 bends an upright stalk by about a radian.
    pub fn step(&mut self, push: f32, dt: f32) {
        // Tall stalks swing slowly, short ones tremble.
        let hz = (6.2 / self.length.max(3.0).sqrt()).clamp(0.7, 3.2);
        let mut a = self.angle;
        for (i, joint) in self.joints.iter_mut().enumerate() {
            let t = (i + 1) as f32 / JOINTS as f32;
            let across = -a.sin();
            let target = (self.curve + push * across * (0.45 + 0.95 * t)) / JOINTS as f32;
            // Every joint follows a little later than the one below it, which makes the tip whip.
            a += joint.step(target, hz * (1.25 - 0.35 * t), 0.20, dt).clamp(-0.6, 0.6);
        }
    }

    /// Points from the root to the tip and the direction at the tip. `grown` shortens the stalk,
    /// `curl` rolls its end up like a young fern.
    pub fn trace(&self, grown: f32, curl: f32) -> ([[f32; 2]; JOINTS + 1], f32) {
        let step = self.length * grown / JOINTS as f32;
        let mut points = [self.root; JOINTS + 1];
        let mut a = self.angle;
        for (i, joint) in self.joints.iter().enumerate() {
            let t = (i + 1) as f32 / JOINTS as f32;
            a += joint.x + curl * t * t;
            points[i + 1] = [points[i][0] + a.cos() * step, points[i][1] + a.sin() * step];
        }
        (points, a)
    }
}

/// Point at `t` in `[0, 1]` along a traced stalk.
pub fn along(points: &[[f32; 2]; JOINTS + 1], t: f32) -> [f32; 2] {
    let f = t.clamp(0.0, 0.9999) * JOINTS as f32;
    let (i, k) = (f as usize, f.fract());
    [points[i][0] + (points[i + 1][0] - points[i][0]) * k, points[i][1] + (points[i + 1][1] - points[i][1]) * k]
}

/// A gust that runs along the bar and dies down.
#[derive(Debug, Clone, Copy)]
struct Gust {
    x: f32,
    v: f32,
    power: f32,
}

/// Moving air: a breeze that never repeats, gusts sent out by the music and the user's hand.
#[derive(Debug, Clone, Default)]
pub struct Wind {
    gusts: Vec<Gust>,
    time: f32,
}

impl Wind {
    /// Lets a pair of gusts run away from `x`.
    pub fn puff(&mut self, x: f32, power: f32, rng: &mut Rng) {
        if self.gusts.len() < 16 {
            let v = rng.range(170.0, 260.0);
            self.gusts.push(Gust { x, v, power });
            self.gusts.push(Gust { x, v: -v, power });
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        for g in &mut self.gusts {
            g.x += g.v * dt;
            g.power *= (-dt / 0.75).exp();
        }
        self.gusts.retain(|g| g.power > 0.03);
    }

    /// Sideways force at `(x, y)`, about `[-1, 1]` for a normal day.
    pub fn at(&self, x: f32, y: f32, pointer: Option<Pointer>) -> f32 {
        let t = self.time;
        let breeze = 0.60 * noise3(x * 0.0065 - t * 0.40, 3.0, t * 0.13) + 0.32 * noise3(x * 0.024 - t * 0.85, 8.0, t * 0.31);
        let gusts: f32 = self.gusts.iter().map(|g| {
            let q = (x - g.x) / 26.0;
            g.power * g.v.signum() * (-q * q).exp()
        }).sum();
        let hand = pointer.map_or(0.0, |p| {
            let (dx, dy) = (x - p.x, (y - p.y) * 0.5);
            let near = (1.0 - (dx * dx + dy * dy).sqrt() / 30.0).max(0.0);
            near * (dx.signum() * 1.1 + (p.vx * 0.006).clamp(-2.0, 2.0))
        });
        breeze + gusts + hand
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn stalks_lean_with_the_wind_and_swing_back() {
        let mut up = Stalk::new([0.0, 0.0], FRAC_PI_2, 24.0, 0.0);
        let mut hanging = Stalk::new([0.0, 0.0], -FRAC_PI_2, 24.0, 0.0);
        for _ in 0..240 {
            up.step(0.8, 1.0 / 60.0);
            hanging.step(0.8, 1.0 / 60.0);
        }
        let tip = |s: &Stalk| s.trace(1.0, 0.0).0[JOINTS];
        assert!(tip(&up)[0] > 5.0 && tip(&up)[1] > 10.0);
        assert!(tip(&hanging)[0] > 5.0 && tip(&hanging)[1] < -10.0);
        let mut overshoot = false;
        for _ in 0..600 {
            up.step(0.0, 1.0 / 60.0);
            overshoot |= tip(&up)[0] < -0.5;
        }
        assert!(overshoot, "it should swing");
        assert!(tip(&up)[0].abs() < 0.3, "and come to rest");
    }

    #[test]
    fn gusts_travel_and_fade() {
        let mut rng = Rng::new(0.2, 1);
        let mut wind = Wind::default();
        let calm = wind.at(100.0, 0.0, None);
        wind.puff(0.0, 1.0, &mut rng);
        let mut peak = 0.0f32;
        for _ in 0..60 {
            wind.step(1.0 / 60.0);
            peak = peak.max(wind.at(100.0, 0.0, None));
        }
        assert!(peak > calm + 0.25, "{peak} vs {calm}");
        (0..240).for_each(|_| wind.step(1.0 / 60.0));
        assert!(wind.gusts.is_empty());
    }
}
