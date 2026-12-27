//! FFT side of the audio analyzer: absolute loudness, spectral flux, flatness and drum onsets.
//!
//! Runs inside the audio output thread, so every buffer is allocated once in [`SpectralAnalyzer::new`].

use std::f32::consts::TAU;
use std::sync::Arc;

use rustfft::{num_complex::Complex, Fft, FftPlanner};

/// Loudness reported while nothing is playing.
pub const SILENCE_DB: f32 = -90.0;

const FFT_SIZE: usize = 1024;
const HOP: usize = 512;
const BINS: usize = FFT_SIZE / 2;
const LOUDNESS_TAU_SECS: f32 = 0.40;
/// Below this the 400 ms loudness is treated as silence and onsets are ignored.
const ONSET_GATE_DB: f32 = -52.0;

const KICK_HZ: (f32, f32) = (30.0, 130.0);
const SNARE_BODY_HZ: (f32, f32) = (170.0, 420.0);
const SNARE_NOISE_HZ: (f32, f32) = (2_000.0, 7_000.0);

/// One hop-rate result, accumulated between two `take_frame` calls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SpectralFrame {
    pub loudness_db: f32,
    pub flux: f32,
    pub flatness: f32,
    pub kicks: u32,
    pub snares: u32,
}

/// Fires when a flux band jumps clearly above its own recent average.
#[derive(Debug, Clone, Copy)]
struct OnsetGate {
    avg: f32,
    prev: f32,
    cooldown: f32,
    ratio: f32,
    min_gap: f32,
}

impl OnsetGate {
    const fn new(ratio: f32, min_gap: f32) -> Self {
        Self {
            avg: 0.0,
            prev: 0.0,
            cooldown: 0.0,
            ratio,
            min_gap,
        }
    }

    fn step(&mut self, dt: f32, flux: f32) -> bool {
        self.cooldown = (self.cooldown - dt).max(0.0);
        let rising = flux > self.prev;
        self.prev = flux;
        let fired = rising && self.cooldown <= 0.0 && flux > 0.06 + self.avg * self.ratio;
        self.avg += (1.0 - (-dt / 0.9).exp()) * (flux - self.avg);
        if fired {
            self.cooldown = self.min_gap;
        }
        fired
    }
}

/// Cheap K-weighting stand-in: high-pass against sub rumble, then a +4 dB high shelf.
#[derive(Debug, Clone, Default)]
pub(crate) struct Weighting {
    hp_state: f32,
    hp_coeff: f32,
    shelf_state: f32,
    shelf_coeff: f32,
}

impl Weighting {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            hp_coeff: 1.0 - (-TAU * 60.0 / sample_rate).exp(),
            shelf_coeff: 1.0 - (-TAU * 1_500.0 / sample_rate).exp(),
            ..Default::default()
        }
    }

    #[inline]
    pub fn apply(&mut self, mono: f32) -> f32 {
        self.hp_state += self.hp_coeff * (mono - self.hp_state);
        let hp = mono - self.hp_state;
        self.shelf_state += self.shelf_coeff * (hp - self.shelf_state);
        hp + 0.58 * (hp - self.shelf_state)
    }
}

pub(crate) struct SpectralAnalyzer {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    ring: Vec<f32>,
    write: usize,
    since_hop: usize,
    buf: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
    prev_mag: Vec<f32>,
    sample_rate: f32,
    weighting: Weighting,
    mean_square: f32,
    ms_coeff: f32,
    flux: f32,
    flux_ref: f32,
    flatness: f32,
    kick: OnsetGate,
    snare: OnsetGate,
    kicks: u32,
    snares: u32,
}

impl SpectralAnalyzer {
    pub fn new(sample_rate: u32) -> Self {
        let fft = FftPlanner::new().plan_fft_forward(FFT_SIZE);
        let scratch = vec![Complex::default(); fft.get_inplace_scratch_len()];
        let window = (0..FFT_SIZE)
            .map(|i| 0.5 - 0.5 * (TAU * i as f32 / FFT_SIZE as f32).cos())
            .collect();
        let mut me = Self {
            fft,
            window,
            ring: vec![0.0; FFT_SIZE],
            write: 0,
            since_hop: 0,
            buf: vec![Complex::default(); FFT_SIZE],
            scratch,
            prev_mag: vec![0.0; BINS],
            sample_rate: 48_000.0,
            weighting: Weighting::default(),
            mean_square: 0.0,
            ms_coeff: 0.0,
            flux: 0.0,
            flux_ref: 0.1,
            flatness: 0.0,
            kick: OnsetGate::new(1.9, 0.11),
            snare: OnsetGate::new(2.1, 0.13),
            kicks: 0,
            snares: 0,
        };
        me.configure_rate(sample_rate);
        me
    }

    pub fn configure_rate(&mut self, sample_rate: u32) {
        let sr = sample_rate.max(8_000) as f32;
        self.sample_rate = sr;
        self.weighting = Weighting::new(sr);
        self.ms_coeff = 1.0 - (-1.0 / (LOUDNESS_TAU_SECS * sr)).exp();
    }

    pub fn reset(&mut self) {
        self.ring.fill(0.0);
        self.prev_mag.fill(0.0);
        self.write = 0;
        self.since_hop = 0;
        self.weighting = Weighting::new(self.sample_rate);
        self.mean_square = 0.0;
        self.flux = 0.0;
        self.flux_ref = 0.1;
        self.flatness = 0.0;
        self.kick = OnsetGate::new(self.kick.ratio, self.kick.min_gap);
        self.snare = OnsetGate::new(self.snare.ratio, self.snare.min_gap);
        self.kicks = 0;
        self.snares = 0;
    }

    #[inline]
    pub fn push(&mut self, mono: f32) {
        let weighted = self.weighting.apply(mono);
        self.mean_square += self.ms_coeff * (weighted * weighted - self.mean_square);

        self.ring[self.write] = mono;
        self.write = (self.write + 1) % FFT_SIZE;
        self.since_hop += 1;
        if self.since_hop >= HOP {
            self.since_hop = 0;
            self.analyze_hop();
        }
    }

    fn loudness_db(&self) -> f32 {
        (10.0 * self.mean_square.max(1e-9).log10()).max(SILENCE_DB)
    }

    fn analyze_hop(&mut self) {
        for (i, out) in self.buf.iter_mut().enumerate() {
            let s = self.ring[(self.write + i) % FFT_SIZE];
            *out = Complex::new(s * self.window[i], 0.0);
        }
        self.fft
            .process_with_scratch(&mut self.buf, &mut self.scratch);

        let hz_per_bin = self.sample_rate / FFT_SIZE as f32;
        let (mut kick, mut body, mut noise, mut total) = (Band::default(), Band::default(), Band::default(), Band::default());
        let (mut log_sum, mut lin_sum, mut flat_n) = (0.0f32, 0.0f32, 0u32);
        for bin in 1..BINS {
            let hz = bin as f32 * hz_per_bin;
            let power = self.buf[bin].norm_sqr();
            // Log compression keeps flux meaningful for both a quiet verse and a wall of guitars.
            let mag = (1.0 + 14.0 * power.sqrt() * (2.0 / FFT_SIZE as f32) * 8.0).ln();
            let rise = (mag - self.prev_mag[bin]).max(0.0);
            self.prev_mag[bin] = mag;

            total.add(rise);
            if in_band(hz, KICK_HZ) {
                kick.add(rise);
            } else if in_band(hz, SNARE_BODY_HZ) {
                body.add(rise);
            } else if in_band(hz, SNARE_NOISE_HZ) {
                noise.add(rise);
            }
            if (200.0..8_000.0).contains(&hz) {
                let p = power + 1e-9;
                log_sum += p.ln();
                lin_sum += p;
                flat_n += 1;
            }
        }

        let dt = HOP as f32 / self.sample_rate;
        let raw_flux = total.mean();
        self.flux_ref = (self.flux_ref * (-dt / 6.0).exp()).max(raw_flux).max(0.05);
        self.flux = self.flux.max(raw_flux / self.flux_ref);

        let n = flat_n.max(1) as f32;
        let flat = ((log_sum / n).exp() / (lin_sum / n)).clamp(0.0, 1.0);
        // Real music lives in roughly 0.0..0.35, so spread that over the full range.
        let flat = (flat / 0.35).clamp(0.0, 1.0);
        self.flatness += (1.0 - (-dt / 0.25).exp()) * (flat - self.flatness);

        let audible = self.loudness_db() > ONSET_GATE_DB;
        let kick_hit = self.kick.step(dt, kick.mean());
        let snare_hit = self.snare.step(dt, (body.mean() * noise.mean()).sqrt());
        self.kicks += u32::from(kick_hit && audible);
        self.snares += u32::from(snare_hit && audible);
    }

    pub fn take_frame(&mut self) -> SpectralFrame {
        let frame = SpectralFrame {
            loudness_db: self.loudness_db(),
            flux: self.flux,
            flatness: self.flatness,
            kicks: self.kicks,
            snares: self.snares,
        };
        self.flux *= 0.6;
        self.kicks = 0;
        self.snares = 0;
        frame
    }
}

#[derive(Default)]
struct Band {
    sum: f32,
    n: u32,
}

impl Band {
    #[inline]
    fn add(&mut self, v: f32) {
        self.sum += v;
        self.n += 1;
    }

    #[inline]
    fn mean(&self) -> f32 {
        self.sum / self.n.max(1) as f32
    }
}

#[inline]
fn in_band(hz: f32, (lo, hi): (f32, f32)) -> bool {
    hz >= lo && hz < hi
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: u32 = 48_000;

    fn tone(a: &mut SpectralAnalyzer, hz: f32, amp: f32, secs: f32) {
        for i in 0..(secs * SR as f32) as usize {
            a.push((TAU * hz * i as f32 / SR as f32).sin() * amp);
        }
    }

    #[test]
    fn loudness_is_absolute_and_not_auto_gained() {
        let mut a = SpectralAnalyzer::new(SR);
        tone(&mut a, 440.0, 0.5, 8.0);
        let loud = a.take_frame().loudness_db;
        tone(&mut a, 440.0, 0.05, 8.0);
        let quiet = a.take_frame().loudness_db;
        assert!((loud - quiet - 20.0).abs() < 1.0, "{loud} vs {quiet}");
        a.reset();
        assert_eq!(a.take_frame().loudness_db, SILENCE_DB);
    }

    #[test]
    fn counts_kicks_but_not_sustained_tones() {
        let mut a = SpectralAnalyzer::new(SR);
        for _ in 0..8 {
            for i in 0..SR as usize / 2 {
                let t = i as f32 / SR as f32;
                a.push((TAU * (55.0 + 60.0 * (-t * 40.0).exp()) * t).sin() * (-t * 14.0).exp() * 0.9);
            }
        }
        let hits = a.take_frame().kicks;
        assert!((7..=9).contains(&hits), "expected ~8 kicks, got {hits}");

        a.reset();
        tone(&mut a, 80.0, 0.6, 1.0);
        a.take_frame();
        tone(&mut a, 80.0, 0.6, 4.0);
        assert_eq!(a.take_frame().kicks, 0);
    }

    #[test]
    fn noise_is_flatter_than_a_tone() {
        let mut a = SpectralAnalyzer::new(SR);
        tone(&mut a, 700.0, 0.4, 1.0);
        let tonal = a.take_frame().flatness;
        let mut x = 0x1234_5678u32;
        for _ in 0..SR {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            a.push((x as f32 / u32::MAX as f32 - 0.5) * 0.6);
        }
        let noisy = a.take_frame().flatness;
        assert!(noisy > 0.9 && tonal < 0.1, "noise {noisy}, tone {tonal}");
    }
}
