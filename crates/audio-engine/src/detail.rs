//! Fine-grained view of the music for visuals that draw the sound itself: a 32-band spectrum, the
//! piano keys that are sounding right now and one oscilloscope sweep.
//!
//! Runs inside the audio output thread and only for the parts the UI asked for, so every buffer is
//! allocated once in [`DetailAnalyzer::new`].

use std::f32::consts::TAU;
use std::sync::Arc;

use rustfft::{num_complex::Complex, Fft, FftPlanner};

pub const SPECTRUM_BANDS: usize = 32;
pub const PIANO_KEYS: usize = 88;
pub const WAVE_POINTS: usize = 64;

/// Spectrum and waveform are wanted.
pub const DETAIL_BANDS: u32 = 1;
/// Piano keys are wanted.
pub const DETAIL_NOTES: u32 = 2;

const FFT_SIZE: usize = 2048;
const BAND_HOP: usize = 512;
/// Notes are analyzed at a quarter of the sample rate, which gives four times the pitch resolution.
const DECIMATION: u32 = 4;
const NOTE_HOP: usize = 256;
const BAND_RANGE_DB: f32 = 44.0;
const NOTE_RANGE_DB: f32 = 38.0;
/// Spacing of the first overtones above a key, in semitones.
const OVERTONES: [usize; 7] = [12, 19, 24, 28, 31, 34, 36];

/// See the module docs. All values are already scaled for display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioSpectrum {
    /// Log-spaced bands from about 25 Hz to 16 kHz in `[0, 1]`.
    pub bands: [f32; SPECTRUM_BANDS],
    /// How strongly each piano key (A0 to C8) sounds, in `[0, 1]`.
    pub notes: [f32; PIANO_KEYS],
    /// Mono signal in `[-1, 1]`, starting at a rising zero crossing.
    pub wave: [f32; WAVE_POINTS],
}

impl Default for AudioSpectrum {
    fn default() -> Self {
        Self { bands: [0.0; SPECTRUM_BANDS], notes: [0.0; PIANO_KEYS], wave: [0.0; WAVE_POINTS] }
    }
}

/// Second-order low-pass; two of them keep the decimated signal free of aliases.
#[derive(Debug, Clone, Copy, Default)]
struct LowPass {
    b0: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl LowPass {
    fn new(cutoff: f32, rate: f32, q: f32) -> Self {
        let w = TAU * cutoff / rate;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self { b0: (1.0 - cos) * 0.5 / a0, a1: -2.0 * cos / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    #[inline]
    fn apply(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = 2.0 * self.b0 * x - self.a1 * y + self.z2;
        self.z2 = self.b0 * x - self.a2 * y;
        y
    }
}

/// Ring buffer that is windowed and transformed every few samples.
struct Spectrogram {
    ring: Vec<f32>,
    write: usize,
    since_hop: usize,
}

impl Spectrogram {
    fn new() -> Self {
        Self { ring: vec![0.0; FFT_SIZE], write: 0, since_hop: 0 }
    }

    /// Returns `true` once per `hop` samples.
    #[inline]
    fn push(&mut self, sample: f32, hop: usize) -> bool {
        self.ring[self.write] = sample;
        self.write = (self.write + 1) % FFT_SIZE;
        self.since_hop += 1;
        let due = self.since_hop >= hop;
        if due {
            self.since_hop = 0;
        }
        due
    }

    #[inline]
    fn at(&self, i: usize) -> f32 {
        self.ring[(self.write + i) % FFT_SIZE]
    }

    fn clear(&mut self) {
        self.ring.fill(0.0);
    }
}

pub(crate) struct DetailAnalyzer {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    buf: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
    mags: Vec<f32>,
    full: Spectrogram,
    slow: Spectrogram,
    low_pass: [LowPass; 2],
    phase: u32,
    sample_rate: f32,
    band_edges: [usize; SPECTRUM_BANDS + 1],
    band_ref_db: f32,
    note_ref_db: f32,
    out: AudioSpectrum,
    active: u32,
}

impl DetailAnalyzer {
    pub fn new(sample_rate: u32) -> Self {
        let fft = FftPlanner::new().plan_fft_forward(FFT_SIZE);
        let scratch = vec![Complex::default(); fft.get_inplace_scratch_len()];
        let mut me = Self {
            fft,
            window: (0..FFT_SIZE).map(|i| 0.5 - 0.5 * (TAU * i as f32 / FFT_SIZE as f32).cos()).collect(),
            buf: vec![Complex::default(); FFT_SIZE],
            scratch,
            mags: vec![0.0; FFT_SIZE / 2],
            full: Spectrogram::new(),
            slow: Spectrogram::new(),
            low_pass: [LowPass::default(); 2],
            phase: 0,
            sample_rate: 48_000.0,
            band_edges: [0; SPECTRUM_BANDS + 1],
            band_ref_db: -30.0,
            note_ref_db: -30.0,
            out: AudioSpectrum::default(),
            active: 0,
        };
        me.configure_rate(sample_rate);
        me
    }

    pub fn configure_rate(&mut self, sample_rate: u32) {
        self.sample_rate = sample_rate.max(8_000) as f32;
        let cutoff = (self.sample_rate / DECIMATION as f32 * 0.42).min(4_800.0);
        // Pole pairs of a fourth-order Butterworth filter.
        self.low_pass = [0.541, 1.307].map(|q| LowPass::new(cutoff, self.sample_rate, q));
        self.band_edges = band_edges(self.sample_rate / FFT_SIZE as f32);
    }

    pub fn reset(&mut self) {
        self.full.clear();
        self.slow.clear();
        self.out = AudioSpectrum::default();
        self.band_ref_db = -30.0;
        self.note_ref_db = -30.0;
    }

    /// Selects what to analyze ([`DETAIL_BANDS`] | [`DETAIL_NOTES`]).
    #[inline]
    pub fn set_active(&mut self, wanted: u32) {
        if wanted != self.active {
            self.active = wanted;
            self.reset();
        }
    }

    #[inline]
    pub fn push(&mut self, mono: f32) {
        if self.active & DETAIL_BANDS != 0 && self.full.push(mono, BAND_HOP) {
            self.analyze_bands();
        }
        if self.active & DETAIL_NOTES != 0 {
            let low = self.low_pass.iter_mut().fold(mono, |x, stage| stage.apply(x));
            self.phase += 1;
            if self.phase >= DECIMATION {
                self.phase = 0;
                if self.slow.push(low, NOTE_HOP) {
                    self.analyze_notes();
                }
            }
        }
    }

    /// The latest result, or `None` while nothing was asked for.
    #[inline]
    pub fn latest(&self) -> Option<&AudioSpectrum> {
        (self.active != 0).then_some(&self.out)
    }

    fn transform(&mut self, slow: bool) {
        let ring = if slow { &self.slow } else { &self.full };
        for (i, (out, w)) in self.buf.iter_mut().zip(&self.window).enumerate() {
            *out = Complex::new(ring.at(i) * w, 0.0);
        }
        self.fft.process_with_scratch(&mut self.buf, &mut self.scratch);
        // A full-scale sine reads as 1.0.
        let scale = 4.0 / FFT_SIZE as f32;
        for (mag, bin) in self.mags.iter_mut().zip(&self.buf) {
            *mag = bin.norm() * scale;
        }
    }

    fn analyze_bands(&mut self) {
        self.transform(false);
        let dt = BAND_HOP as f32 / self.sample_rate;
        let mut levels = [0.0f32; SPECTRUM_BANDS];
        let mut loudest = f32::MIN;
        for (i, level) in levels.iter_mut().enumerate() {
            let bins = &self.mags[self.band_edges[i]..self.band_edges[i + 1]];
            let power: f32 = bins.iter().map(|m| m * m).sum();
            // Music falls by roughly 3 dB per octave; lifting the top makes all bands useful.
            let tilt = 17.0 * i as f32 / (SPECTRUM_BANDS - 1) as f32;
            *level = 10.0 * (power + 1e-10).log10() + tilt;
            loudest = loudest.max(*level);
        }
        self.band_ref_db = follow_peak(self.band_ref_db, loudest, dt).max(-46.0);
        for (out, level) in self.out.bands.iter_mut().zip(levels) {
            *out = ((level - self.band_ref_db) / BAND_RANGE_DB + 1.0).clamp(0.0, 1.0);
        }

        // One sweep of ~16 ms, triggered on the steepest rising zero crossing of an earlier stretch.
        let step = (self.sample_rate * 0.016 / WAVE_POINTS as f32).max(1.0) as usize;
        let start = FFT_SIZE - (step * WAVE_POINTS + 600).min(FFT_SIZE - 1);
        let trigger = (start..FFT_SIZE - step * WAVE_POINTS - 8)
            .filter(|&i| self.full.at(i) <= 0.0 && self.full.at(i + 1) > 0.0)
            .max_by(|&a, &b| {
                let rise = |i: usize| self.full.at(i + 8) - self.full.at(i);
                rise(a).total_cmp(&rise(b))
            })
            .unwrap_or(start);
        for (k, out) in self.out.wave.iter_mut().enumerate() {
            let sum: f32 = (0..step).map(|j| self.full.at(trigger + k * step + j)).sum();
            *out = (sum / step as f32).clamp(-1.0, 1.0);
        }
    }

    fn analyze_notes(&mut self) {
        self.transform(true);
        let rate = self.sample_rate / DECIMATION as f32;
        let dt = NOTE_HOP as f32 / rate;
        let hz_per_bin = rate / FFT_SIZE as f32;
        let loudest = self.mags[4..].iter().copied().fold(1e-6, f32::max);
        self.note_ref_db = follow_peak(self.note_ref_db, 20.0 * loudest.log10(), dt).max(-52.0);

        let mut keys = [0.0f32; PIANO_KEYS];
        for bin in 4..self.mags.len() - 1 {
            let [l, m, r] = [self.mags[bin - 1], self.mags[bin], self.mags[bin + 1]];
            if m <= l || m < r {
                continue;
            }
            let level = (20.0 * m.max(1e-7).log10() - self.note_ref_db) / NOTE_RANGE_DB + 1.0;
            if level <= 0.0 {
                continue;
            }
            // The true peak lies between bins; a parabola through three of them finds it.
            let offset = 0.5 * (l - r) / (l - 2.0 * m + r).min(-1e-9);
            let hz = (bin as f32 + offset.clamp(-0.5, 0.5)) * hz_per_bin;
            let key = (12.0 * (hz / 27.5).log2()).round();
            if (0.0..PIANO_KEYS as f32).contains(&key) {
                let key = &mut keys[key as usize];
                *key = key.max(level.min(1.0));
            }
        }
        // Overtones of a played key are not keys of their own.
        for n in (0..PIANO_KEYS).rev() {
            let hidden = OVERTONES.iter().any(|&up| n >= up && keys[n - up] > keys[n] * 0.86);
            if hidden {
                keys[n] *= 0.25;
            }
        }
        self.out.notes = keys;
    }
}

/// Follows a level upwards at once and lets it sink slowly, so visuals fill their range in quiet songs too.
fn follow_peak(current: f32, level: f32, dt: f32) -> f32 {
    if level > current {
        current + (level - current) * (1.0 - (-dt / 0.05).exp())
    } else {
        current + (level - current).max(-24.0) * (1.0 - (-dt / 7.0).exp())
    }
}

/// Log-spaced band borders, except that every band gets at least one FFT bin of its own.
fn band_edges(hz_per_bin: f32) -> [usize; SPECTRUM_BANDS + 1] {
    let last = ((16_000.0 / hz_per_bin) as usize).min(FFT_SIZE / 2);
    let build = |ratio: f32| {
        let mut edges = [1usize; SPECTRUM_BANDS + 1];
        let mut at = 1.0f32;
        for edge in edges.iter_mut().skip(1) {
            at = (at + 1.0).max(at * ratio);
            *edge = at as usize;
        }
        edges
    };
    let (mut lo, mut hi) = (1.0f32, 2.0f32);
    for _ in 0..30 {
        let mid = 0.5 * (lo + hi);
        if build(mid)[SPECTRUM_BANDS] > last { hi = mid } else { lo = mid }
    }
    build(lo).map(|e| e.min(last))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: u32 = 48_000;

    fn analyze(wanted: u32, secs: f32, signal: impl Fn(f32) -> f32) -> AudioSpectrum {
        let mut a = DetailAnalyzer::new(SR);
        a.set_active(wanted);
        for i in 0..(secs * SR as f32) as usize {
            a.push(signal(i as f32 / SR as f32));
        }
        *a.latest().unwrap()
    }

    /// Fundamental plus fading overtones, like a real string.
    fn string(hz: f32, t: f32) -> f32 {
        (1..6).map(|h| (TAU * hz * h as f32 * t).sin() / (h * h) as f32).sum::<f32>() * 0.25
    }

    fn loudest(levels: &[f32], n: usize) -> Vec<usize> {
        let mut order: Vec<usize> = (0..levels.len()).collect();
        order.sort_by(|&a, &b| levels[b].total_cmp(&levels[a]));
        order.truncate(n);
        order.sort_unstable();
        order
    }

    #[test]
    fn finds_the_keys_of_a_chord_and_ignores_their_overtones() {
        // A minor: A3, C4, E4 are keys 36, 39 and 43 of a piano.
        let s = analyze(DETAIL_NOTES, 0.6, |t| string(220.0, t) + string(261.63, t) + string(329.63, t));
        assert_eq!(loudest(&s.notes, 3), [36, 39, 43]);
        let extra = s.notes.iter().enumerate().filter(|(k, v)| ![36, 39, 43].contains(k) && **v > 0.5).count();
        assert_eq!(extra, 0, "{:?}", s.notes);
    }

    #[test]
    fn bands_rise_with_pitch_and_cover_everything() {
        let edges = band_edges(SR as f32 / FFT_SIZE as f32);
        assert!(edges.windows(2).all(|w| w[1] > w[0]), "{edges:?}");
        assert!(edges[SPECTRUM_BANDS] as f32 * SR as f32 / FFT_SIZE as f32 > 14_000.0);
        let peak = |hz: f32| loudest(&analyze(DETAIL_BANDS, 0.3, |t| (TAU * hz * t).sin() * 0.5).bands, 1)[0];
        let found = [55.0, 200.0, 1_000.0, 6_000.0].map(peak);
        assert!(found.is_sorted() && found[0] < 3 && found[3] > 24, "{found:?}");
    }

    #[test]
    fn wave_starts_at_a_rising_zero_crossing() {
        let s = analyze(DETAIL_BANDS, 0.3, |t| (TAU * 120.0 * t).sin() * 0.8);
        assert!(s.wave[0].abs() < 0.12 && s.wave[4] > 0.1, "{:?}", &s.wave[..6]);
        assert!(s.wave.iter().any(|v| *v > 0.7) && s.wave.iter().any(|v| *v < -0.7));
    }

    #[test]
    fn costs_nothing_until_asked() {
        let mut a = DetailAnalyzer::new(SR);
        (0..4096).for_each(|_| a.push(0.5));
        assert!(a.latest().is_none() && a.out == AudioSpectrum::default());
    }
}
