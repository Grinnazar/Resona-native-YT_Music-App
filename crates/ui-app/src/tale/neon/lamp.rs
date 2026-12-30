//! How neon signs behave: they strike with a stutter, hum, and give up when the current is too much.

use crate::progress_bar::scene::rng::{ease, hash};

/// One lamp, or many on one switch.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lamp {
    on: bool,
    /// Seconds since somebody used the switch.
    since: f32,
    seed: i32,
    glow: f32,
    /// Seconds of trouble left.
    broken: f32,
}

impl Lamp {
    pub fn new(on: bool, seed: i32) -> Self {
        Self { on, since: 9.0, seed, glow: f32::from(u8::from(on)), broken: 0.0 }
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    pub fn switch(&mut self, on: bool) {
        if self.on != on {
            self.on = on;
            self.since = 0.0;
        }
    }

    /// Stutters for a while.
    pub fn hurt(&mut self, secs: f32) {
        self.broken = self.broken.max(secs);
    }

    pub fn step(&mut self, dt: f32) {
        self.since += dt;
        self.broken = (self.broken - dt).max(0.0);
        let cell = |rate: f32| hash(self.seed.wrapping_mul(131) ^ (self.since * rate) as i32);
        let goal = if !self.on {
            // The last glow, now and then a spark.
            if self.since < 0.5 && cell(22.0) > 0.7 { 0.35 } else { 0.0 }
        } else if self.since < 0.12 {
            1.3
        } else if self.since < 0.75 {
            // The gas does not want to at first.
            if cell(17.0) > 0.52 { 1.1 } else { 0.06 }
        } else if self.broken > 0.0 && cell(19.0) > 0.45 {
            0.12
        } else {
            1.0
        };
        let tau = if goal > self.glow { 0.012 } else { 0.045 };
        ease(&mut self.glow, goal, tau, dt);
    }

    pub fn glow(&self) -> f32 {
        self.glow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lamp_stutters_then_burns_and_goes_out() {
        let mut l = Lamp::new(false, 3);
        l.switch(true);
        let mut seen = Vec::new();
        for _ in 0..120 {
            l.step(1.0 / 60.0);
            seen.push(l.glow());
        }
        assert!(seen[..45].iter().any(|v| *v < 0.5) && seen[..10].iter().any(|v| *v > 0.8), "{seen:?}");
        assert!(seen[80..].iter().all(|v| (v - 1.0).abs() < 0.2));
        l.switch(false);
        for _ in 0..90 {
            l.step(1.0 / 60.0);
        }
        assert!(l.glow() < 0.01);
    }
}
