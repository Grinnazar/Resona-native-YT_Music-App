//! Turns raw telemetry into musical "feel": smoothed bands, a phase-locked beat clock and a slow
//! section intensity that knows a verse from a chorus even on heavily compressed metal masters.

use audio_engine::AudioTelemetrySnapshot;

use super::math::*;

/// Musical state consumed by every animated system.
#[derive(Clone, Copy, Debug, Default)]
pub struct Feel {
    pub rms: f32,
    pub bass: f32,
    pub mid: f32,
    pub high: f32,
    /// Slow 0..1 section energy: ~0.15 quiet intro, ~0.5 verse, ~0.9 full-on chorus.
    pub intensity: f32,
    pub kick: f32,
    pub snare: f32,
    pub bpm: f32,
    /// Continuous beat counter; integers land on beats.
    pub beat: f64,
    pub beat_fired: bool,
    pub drop_fired: bool,
    /// Fired on hard-hit transients between beats (snare, crash).
    pub hit_fired: bool,
}

impl Feel {
    #[inline]
    pub fn beat_len(&self) -> f32 {
        60.0 / self.bpm.max(40.0)
    }
}

pub struct AudioFeel {
    pub feel: Feel,
    last_drop: u32,
    last_beat: u32,
    primed: bool,
    since_beat: f32,
    intervals: [f32; 12],
    n: usize,
    phase_err: f32,
    lo: f32,
    hi: f32,
    slow: f32,
    onset_prev: f32,
    hit_cd: f32,
    demo_t: f32,
}

impl Default for AudioFeel {
    fn default() -> Self {
        Self {
            feel: Feel {
                bpm: 126.0,
                intensity: 0.35,
                ..Feel::default()
            },
            last_drop: 0,
            last_beat: 0,
            primed: false,
            since_beat: 0.0,
            intervals: [0.0; 12],
            n: 0,
            phase_err: 0.0,
            lo: 0.25,
            hi: 0.75,
            slow: 0.4,
            onset_prev: 0.0,
            hit_cd: 0.0,
            demo_t: 0.0,
        }
    }
}

impl AudioFeel {
    /// Synthetic but musical telemetry used while buffering, in demo mode and by the render lab.
    pub fn synth(&mut self, dt: f32, energy: f32, bpm: f32) -> AudioTelemetrySnapshot {
        let before = self.demo_t * bpm / 60.0;
        self.demo_t += dt;
        let b = self.demo_t * bpm / 60.0;
        let ph = b.fract();
        let kick = (-ph * 7.0).exp();
        let snare = if (b as i64) % 2 == 1 {
            (-ph * 9.0).exp()
        } else {
            0.0
        };
        let eighth = (-(b * 2.0).fract() * 5.0).exp();
        let beat = b.floor() > before.floor();
        let bar = beat && (b as i64) % 16 == 0;
        AudioTelemetrySnapshot {
            rms: sat(energy * (0.72 + 0.28 * kick)),
            bass: sat(energy * (0.45 + 0.55 * kick)),
            mid: sat(energy * (0.55 + 0.25 * eighth)),
            high: sat(energy * (0.35 + 0.4 * eighth + 0.35 * snare)),
            heat: sat(energy * 1.05 - 0.1),
            drop_seq: self.last_drop.wrapping_add((bar && energy > 0.5) as u32),
            drop_strength: 0.9,
            centroid: 0.5,
            onset: sat(energy * kick.max(snare)),
            zcr: 0.4,
            beat_seq: self.last_beat.wrapping_add((beat && energy > 0.08) as u32),
        }
    }

    pub fn step(&mut self, dt: f32, s: AudioTelemetrySnapshot) -> Feel {
        let f = &mut self.feel;
        let chase = |cur: &mut f32, to: f32, up: f32, down: f32| {
            let rate = if to > *cur { up } else { down };
            *cur += (to - *cur) * approach(rate, dt);
        };
        chase(&mut f.rms, s.rms, 45.0, 7.0);
        chase(&mut f.bass, s.bass, 60.0, 8.5);
        chase(&mut f.mid, s.mid, 45.0, 7.0);
        chase(&mut f.high, s.high, 60.0, 9.0);

        if !self.primed {
            self.last_beat = s.beat_seq;
            self.last_drop = s.drop_seq;
            self.primed = true;
        }
        f.drop_fired = s.drop_seq != self.last_drop;
        f.beat_fired = s.beat_seq != self.last_beat || f.drop_fired;
        self.last_drop = s.drop_seq;
        self.last_beat = s.beat_seq;

        self.hit_cd -= dt;
        f.hit_fired = s.onset > 0.45 && s.onset > self.onset_prev + 0.12 && self.hit_cd <= 0.0;
        if f.hit_fired {
            self.hit_cd = 0.11;
        }
        self.onset_prev = s.onset;

        f.kick = f.kick * (-dt * 7.5).exp();
        f.snare = f.snare * (-dt * 9.0).exp();
        if f.beat_fired {
            f.kick = f.kick.max(0.45 + 0.55 * s.bass);
        }
        if f.hit_fired {
            f.snare = f.snare.max(sat(s.onset * 0.6 + s.high * 0.5));
        }

        // Section intensity: loudness re-normalised against this track's own recent range.
        let loud = s.rms * 0.55 + s.heat * 0.25 + s.bass * 0.20;
        self.slow += (loud - self.slow) * approach(0.9, dt);
        self.lo +=
            (self.slow - self.lo) * approach(if self.slow < self.lo { 1.2 } else { 0.022 }, dt);
        self.hi +=
            (self.slow - self.hi) * approach(if self.slow > self.hi { 1.2 } else { 0.016 }, dt);
        let span = (self.hi - self.lo).max(0.16);
        let rel = sat((self.slow - self.lo) / span);
        let target = sat(rel * 0.45 + smooth(0.10, 0.80, self.slow) * 0.62);
        let r = if target > f.intensity { 1.1 } else { 0.55 };
        f.intensity += (target - f.intensity) * approach(r, dt);

        self.track_tempo(dt);
        self.feel
    }

    /// Phase-locked loop: beats pull the clock gently instead of snapping it, so motion never pops.
    fn track_tempo(&mut self, dt: f32) {
        let f = &mut self.feel;
        self.since_beat += dt;
        if f.beat_fired {
            let mut iv = self.since_beat;
            self.since_beat = 0.0;
            if (0.18..=2.6).contains(&iv) {
                while iv < 0.34 {
                    iv *= 2.0;
                }
                while iv > 0.76 {
                    iv *= 0.5;
                }
                self.intervals[self.n % 12] = iv;
                self.n += 1;
                let k = self.n.min(12);
                let mut v = self.intervals;
                v[..k].sort_by(f32::total_cmp);
                let median = v[k / 2];
                let want = 60.0 / median;
                f.bpm += (want - f.bpm) * if self.n < 8 { 0.35 } else { 0.10 };
            }
            // Nearest half-beat is accepted as "on the grid" so off-beat hits do not drag the clock.
            let ph = f.beat.fract() as f32;
            let err = if ph > 0.5 { ph - 1.0 } else { ph };
            if err.abs() < 0.30 {
                self.phase_err = -err * 0.45;
            }
        }
        let pull = self.phase_err * approach(9.0, dt);
        self.phase_err -= pull;
        let adv = dt * f.bpm / 60.0;
        f.beat += (adv + pull).max(adv * 0.25) as f64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_to_tempo_and_separates_quiet_from_loud() {
        let mut a = AudioFeel::default();
        let dt = 1.0 / 60.0;
        for _ in 0..60 * 14 {
            let s = a.synth(dt, 0.85, 150.0);
            a.step(dt, s);
        }
        assert!((a.feel.bpm - 150.0).abs() < 6.0, "bpm {}", a.feel.bpm);
        let loud = a.feel.intensity;
        for _ in 0..60 * 8 {
            let s = a.synth(dt, 0.18, 150.0);
            a.step(dt, s);
        }
        assert!(
            loud > 0.75 && a.feel.intensity < 0.35,
            "{loud} -> {}",
            a.feel.intensity
        );
    }
}
