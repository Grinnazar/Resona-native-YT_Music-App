use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

use crate::detail::{AudioSpectrum, DetailAnalyzer, PIANO_KEYS, SPECTRUM_BANDS, WAVE_POINTS};
pub use crate::detail::{DETAIL_BANDS, DETAIL_NOTES};
pub use crate::spectral::SILENCE_DB;
use crate::spectral::{SpectralAnalyzer, SpectralFrame};

/// Cutoff frequencies (Hz) for the lightweight 3-band 1-pole IIR crossover.
const BASS_CUTOFF_HZ: f32 = 220.0;
const MID_CUTOFF_HZ: f32 = 2_200.0;
/// Minimum interval (seconds) between discrete drop/peak pulse triggers.
const DROP_COOLDOWN_SECS: f32 = 0.26;
/// Minimum interval (seconds) between regular rhythmic beat/onset triggers (~300 BPM cap).
const BEAT_COOLDOWN_SECS: f32 = 0.19;

/// Lock-free snapshot of real-time normalized audio energy and peak/drop telemetry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioTelemetrySnapshot {
    /// Overall normalized loudness in `[0.0, 1.0]`.
    pub rms: f32,
    /// Low-frequency band (~20–220 Hz) in `[0.0, 1.0]`.
    pub bass: f32,
    /// Mid-frequency band (~220–2200 Hz) in `[0.0, 1.0]`.
    pub mid: f32,
    /// High-frequency band (~2200+ Hz) in `[0.0, 1.0]`.
    pub high: f32,
    /// Sustained high-intensity factor (chorus / hot sections) in `[0.0, 1.0]`.
    pub heat: f32,
    /// Monotonically incremented each time a strong beat/drop onset is detected.
    pub drop_seq: u32,
    /// Normalized strength of the latest drop event in `[0.0, 1.0]`.
    pub drop_strength: f32,
    /// Normalized spectral brightness proxy in `[0.0, 1.0]` (warm/dark -> bright/crisp).
    pub centroid: f32,
    /// Instantaneous percussive onset / transient punch in `[0.0, 1.0]`.
    pub onset: f32,
    /// Normalized zero-crossing rate in `[0.0, 1.0]` (smooth/tonal -> noisy/distorted/hi-hat rich).
    pub zcr: f32,
    /// Monotonically incremented on rhythmic beats/onsets for BPM-synced animations.
    pub beat_seq: u32,
    /// Absolute (not auto-gained) perceptual loudness over ~400 ms in dBFS. Unlike `rms` this keeps
    /// quiet verses quiet, so the UI can tell song sections apart. [`SILENCE_DB`] when silent.
    pub loudness_db: f32,
    /// Broadband spectral flux in `[0.0, 1.0]`: how much *new* energy just appeared in the spectrum.
    pub flux: f32,
    /// Spectral flatness in `[0.0, 1.0]`: clean tones -> low, distortion and cymbals -> high.
    pub flatness: f32,
    /// Monotonically incremented on kick-drum style low-band onsets.
    pub kick_seq: u32,
    /// Monotonically incremented on snare/clap style mid + noise onsets.
    pub snare_seq: u32,
}

impl Default for AudioTelemetrySnapshot {
    fn default() -> Self {
        Self {
            rms: 0.0,
            bass: 0.0,
            mid: 0.0,
            high: 0.0,
            heat: 0.0,
            drop_seq: 0,
            drop_strength: 0.0,
            centroid: 0.0,
            onset: 0.0,
            zcr: 0.0,
            beat_seq: 0,
            loudness_db: SILENCE_DB,
            flux: 0.0,
            flatness: 0.0,
            kick_seq: 0,
            snare_seq: 0,
        }
    }
}

/// Shared lock-free telemetry channel written by the audio output thread and read by the UI.
///
/// When `enabled` is `false`, the audio thread checks a single `Relaxed` atomic load and
/// bypasses all DSP analysis completely.
#[derive(Debug)]
pub struct AudioTelemetry {
    enabled: AtomicBool,
    rms_bits: AtomicU32,
    bass_bits: AtomicU32,
    mid_bits: AtomicU32,
    high_bits: AtomicU32,
    heat_bits: AtomicU32,
    drop_seq: AtomicU32,
    drop_strength_bits: AtomicU32,
    centroid_bits: AtomicU32,
    onset_bits: AtomicU32,
    zcr_bits: AtomicU32,
    beat_seq: AtomicU32,
    loudness_bits: AtomicU32,
    flux_bits: AtomicU32,
    flatness_bits: AtomicU32,
    kick_seq: AtomicU32,
    snare_seq: AtomicU32,
    /// Which parts of [`AudioSpectrum`] the UI wants right now.
    detail: AtomicU32,
    bands: [AtomicU32; SPECTRUM_BANDS / 4],
    notes: [AtomicU32; PIANO_KEYS / 4],
    wave: [AtomicU32; WAVE_POINTS / 4],
}

/// Stores values from `lo..=hi` as bytes, four to an atomic.
fn pack(cells: &[AtomicU32], values: &[f32], lo: f32, hi: f32) {
    for (cell, four) in cells.iter().zip(values.as_chunks::<4>().0) {
        let byte = |v: f32| (((v - lo) / (hi - lo)).clamp(0.0, 1.0) * 255.0).round() as u8;
        cell.store(u32::from_le_bytes(four.map(byte)), Ordering::Relaxed);
    }
}

fn unpack(cells: &[AtomicU32], values: &mut [f32], lo: f32, hi: f32) {
    for (cell, four) in cells.iter().zip(values.as_chunks_mut::<4>().0) {
        for (v, b) in four.iter_mut().zip(cell.load(Ordering::Relaxed).to_le_bytes()) {
            *v = lo + (hi - lo) * f32::from(b) / 255.0;
        }
    }
}

impl Default for AudioTelemetry {
    fn default() -> Self {
        Self {
            enabled: AtomicBool::new(false),
            rms_bits: AtomicU32::new(0),
            bass_bits: AtomicU32::new(0),
            mid_bits: AtomicU32::new(0),
            high_bits: AtomicU32::new(0),
            heat_bits: AtomicU32::new(0),
            drop_seq: AtomicU32::new(0),
            drop_strength_bits: AtomicU32::new(0),
            centroid_bits: AtomicU32::new(0),
            onset_bits: AtomicU32::new(0),
            zcr_bits: AtomicU32::new(0),
            beat_seq: AtomicU32::new(0),
            // `0.0` would read as full-scale loudness, so silence has to be spelled out.
            loudness_bits: AtomicU32::new(SILENCE_DB.to_bits()),
            flux_bits: AtomicU32::new(0),
            flatness_bits: AtomicU32::new(0),
            kick_seq: AtomicU32::new(0),
            snare_seq: AtomicU32::new(0),
            detail: AtomicU32::new(0),
            bands: Default::default(),
            notes: Default::default(),
            wave: Default::default(),
        }
    }
}

impl AudioTelemetry {
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn set_enabled(&self, enabled: bool) {
        let prev = self.enabled.swap(enabled, Ordering::Relaxed);
        if prev && !enabled {
            self.clear_levels();
        }
    }

    #[inline]
    pub fn clear_levels(&self) {
        self.rms_bits.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.bass_bits.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.mid_bits.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.high_bits.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.heat_bits.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.drop_strength_bits
            .store(0.0f32.to_bits(), Ordering::Relaxed);
        self.centroid_bits
            .store(0.0f32.to_bits(), Ordering::Relaxed);
        self.onset_bits.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.zcr_bits.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.loudness_bits
            .store(SILENCE_DB.to_bits(), Ordering::Relaxed);
        self.flux_bits.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.flatness_bits
            .store(0.0f32.to_bits(), Ordering::Relaxed);
        self.publish_detail(&AudioSpectrum::default());
    }

    #[inline]
    pub(crate) fn publish_detail(&self, s: &AudioSpectrum) {
        pack(&self.bands, &s.bands, 0.0, 1.0);
        pack(&self.notes, &s.notes, 0.0, 1.0);
        pack(&self.wave, &s.wave, -1.0, 1.0);
    }

    #[inline]
    pub fn spectrum(&self) -> AudioSpectrum {
        let mut s = AudioSpectrum::default();
        unpack(&self.bands, &mut s.bands, 0.0, 1.0);
        unpack(&self.notes, &mut s.notes, 0.0, 1.0);
        unpack(&self.wave, &mut s.wave, -1.0, 1.0);
        s
    }

    #[inline]
    pub(crate) fn publish_spectral(&self, frame: SpectralFrame) {
        self.loudness_bits
            .store(frame.loudness_db.to_bits(), Ordering::Relaxed);
        self.flux_bits
            .store(frame.flux.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.flatness_bits
            .store(frame.flatness.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        if frame.kicks > 0 {
            self.kick_seq.fetch_add(frame.kicks, Ordering::Release);
        }
        if frame.snares > 0 {
            self.snare_seq.fetch_add(frame.snares, Ordering::Release);
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub(crate) fn publish(
        &self,
        rms: f32,
        bass: f32,
        mid: f32,
        high: f32,
        heat: f32,
        drop_strength: Option<f32>,
        centroid: f32,
        onset: f32,
        zcr: f32,
        beat_fired: bool,
    ) {
        self.rms_bits
            .store(rms.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.bass_bits
            .store(bass.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.mid_bits
            .store(mid.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.high_bits
            .store(high.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.heat_bits
            .store(heat.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.centroid_bits
            .store(centroid.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.onset_bits
            .store(onset.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.zcr_bits
            .store(zcr.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        if let Some(strength) = drop_strength {
            self.drop_strength_bits
                .store(strength.clamp(0.0, 1.0).to_bits(), Ordering::Release);
            self.drop_seq.fetch_add(1, Ordering::Release);
        }
        if beat_fired {
            self.beat_seq.fetch_add(1, Ordering::Release);
        }
    }

    #[inline]
    pub fn snapshot(&self) -> AudioTelemetrySnapshot {
        let drop_seq = self.drop_seq.load(Ordering::Acquire);
        let beat_seq = self.beat_seq.load(Ordering::Acquire);
        AudioTelemetrySnapshot {
            rms: f32::from_bits(self.rms_bits.load(Ordering::Relaxed)),
            bass: f32::from_bits(self.bass_bits.load(Ordering::Relaxed)),
            mid: f32::from_bits(self.mid_bits.load(Ordering::Relaxed)),
            high: f32::from_bits(self.high_bits.load(Ordering::Relaxed)),
            heat: f32::from_bits(self.heat_bits.load(Ordering::Relaxed)),
            drop_seq,
            drop_strength: f32::from_bits(self.drop_strength_bits.load(Ordering::Relaxed)),
            centroid: f32::from_bits(self.centroid_bits.load(Ordering::Relaxed)),
            onset: f32::from_bits(self.onset_bits.load(Ordering::Relaxed)),
            zcr: f32::from_bits(self.zcr_bits.load(Ordering::Relaxed)),
            beat_seq,
            loudness_db: f32::from_bits(self.loudness_bits.load(Ordering::Relaxed)),
            flux: f32::from_bits(self.flux_bits.load(Ordering::Relaxed)),
            flatness: f32::from_bits(self.flatness_bits.load(Ordering::Relaxed)),
            kick_seq: self.kick_seq.load(Ordering::Acquire),
            snare_seq: self.snare_seq.load(Ordering::Acquire),
        }
    }
}

/// Cloneable handle exposed by `AudioEngineHandle` to the UI thread.
#[derive(Debug, Clone, Default)]
pub struct AudioTelemetryHandle {
    inner: Arc<AudioTelemetry>,
}

impl AudioTelemetryHandle {
    pub(crate) fn from_arc(inner: Arc<AudioTelemetry>) -> Self {
        Self { inner }
    }

    /// Creates a disconnected silent telemetry handle (useful for demo/tests).
    pub fn disabled() -> Self {
        Self {
            inner: Arc::new(AudioTelemetry::new()),
        }
    }

    #[inline]
    pub fn set_enabled(&self, enabled: bool) {
        self.inner.set_enabled(enabled);
    }

    #[inline]
    pub fn snapshot(&self) -> AudioTelemetrySnapshot {
        self.inner.snapshot()
    }

    /// Chooses which parts of [`Self::spectrum`] are analyzed ([`DETAIL_BANDS`] | [`DETAIL_NOTES`]).
    #[inline]
    pub fn want_detail(&self, parts: u32) {
        self.inner.detail.store(parts, Ordering::Relaxed);
    }

    #[inline]
    pub fn spectrum(&self) -> AudioSpectrum {
        self.inner.spectrum()
    }
}

/// Zero-allocation audio-thread analyzer using a 3-band 1-pole IIR crossover,
/// fast-attack/slow-release AGC normalization, and rolling-baseline drop detection.
pub struct PcmAnalyzer {
    spectral: SpectralAnalyzer,
    detail: DetailAnalyzer,
    sample_rate: u32,
    a_bass: f32,
    a_mid: f32,
    lp_bass: f32,
    lp_mid: f32,
    // Per-chunk accumulators
    frames: u32,
    sum_rms: f32,
    sum_bass: f32,
    sum_mid: f32,
    sum_high: f32,
    zero_crossings: u32,
    prev_mono: f32,
    // Adaptive envelopes
    env_rms: f32,
    env_bass: f32,
    env_mid: f32,
    env_high: f32,
    // Rolling energy trackers for drop/heat/beat detection
    fast_energy: f32,
    slow_energy: f32,
    prev_chunk_energy: f32,
    peak_ref: f32,
    heat: f32,
    centroid: f32,
    onset: f32,
    zcr: f32,
    cooldown_secs: f32,
    beat_cooldown_secs: f32,
    cleared: bool,
}

impl PcmAnalyzer {
    pub fn new(sample_rate: u32) -> Self {
        let mut me = Self {
            spectral: SpectralAnalyzer::new(sample_rate),
            detail: DetailAnalyzer::new(sample_rate),
            sample_rate: 0,
            a_bass: 0.0,
            a_mid: 0.0,
            lp_bass: 0.0,
            lp_mid: 0.0,
            frames: 0,
            sum_rms: 0.0,
            sum_bass: 0.0,
            sum_mid: 0.0,
            sum_high: 0.0,
            zero_crossings: 0,
            prev_mono: 0.0,
            env_rms: 0.12,
            env_bass: 0.10,
            env_mid: 0.08,
            env_high: 0.06,
            fast_energy: 0.0,
            slow_energy: 0.0,
            prev_chunk_energy: 0.0,
            peak_ref: 0.12,
            heat: 0.0,
            centroid: 0.35,
            onset: 0.0,
            zcr: 0.0,
            cooldown_secs: 0.0,
            beat_cooldown_secs: 0.0,
            cleared: true,
        };
        me.configure_rate(sample_rate);
        me
    }

    pub fn configure_rate(&mut self, sample_rate: u32) {
        let sr = sample_rate.max(8_000);
        if sr == self.sample_rate {
            return;
        }
        self.sample_rate = sr;
        self.spectral.configure_rate(sr);
        self.detail.configure_rate(sr);
        let srf = sr as f32;
        self.a_bass = (1.0 - (-TAU * BASS_CUTOFF_HZ / srf).exp()).clamp(0.0005, 0.999);
        self.a_mid = (1.0 - (-TAU * MID_CUTOFF_HZ / srf).exp()).clamp(0.0005, 0.999);
    }

    pub fn reset(&mut self) {
        self.spectral.reset();
        self.detail.reset();
        self.lp_bass = 0.0;
        self.lp_mid = 0.0;
        self.frames = 0;
        self.sum_rms = 0.0;
        self.sum_bass = 0.0;
        self.sum_mid = 0.0;
        self.sum_high = 0.0;
        self.zero_crossings = 0;
        self.prev_mono = 0.0;
        self.fast_energy = 0.0;
        self.slow_energy = 0.0;
        self.prev_chunk_energy = 0.0;
        self.heat = 0.0;
        self.centroid = 0.35;
        self.onset = 0.0;
        self.zcr = 0.0;
        self.cooldown_secs = 0.0;
        self.beat_cooldown_secs = 0.0;
    }

    /// Marks telemetry silent once when paused, muted, or disabled.
    #[inline]
    pub fn mark_silent(&mut self, telemetry: &AudioTelemetry) {
        if !self.cleared {
            telemetry.clear_levels();
            self.reset();
            self.cleared = true;
        }
    }

    /// Accumulates one pre-gain stereo frame (real-time callback safe).
    #[inline]
    pub fn push_stereo_frame(&mut self, left: f32, right: f32) {
        let mono = (left + right) * 0.5;
        if !mono.is_finite() {
            return;
        }
        self.spectral.push(mono);
        self.detail.push(mono);
        self.lp_bass += self.a_bass * (mono - self.lp_bass);
        self.lp_mid += self.a_mid * (mono - self.lp_mid);
        let bass = self.lp_bass;
        let mid = self.lp_mid - self.lp_bass;
        let high = mono - self.lp_mid;

        if (mono >= 0.0) != (self.prev_mono >= 0.0) {
            self.zero_crossings += 1;
        }
        self.prev_mono = mono;

        self.sum_rms += mono * mono;
        self.sum_bass += bass * bass;
        self.sum_mid += mid * mid;
        self.sum_high += high * high;
        self.frames += 1;
    }

    /// Finalizes accumulated frames and publishes a snapshot into `telemetry`.
    pub fn finish_chunk(&mut self, telemetry: &AudioTelemetry) {
        if self.frames == 0 {
            return;
        }
        let inv_n = 1.0 / self.frames as f32;
        let dt = self.frames as f32 / self.sample_rate.max(8_000) as f32;

        let raw_rms = (self.sum_rms * inv_n).sqrt();
        let raw_bass = (self.sum_bass * inv_n).sqrt();
        let raw_mid = (self.sum_mid * inv_n).sqrt();
        let raw_high = (self.sum_high * inv_n).sqrt();
        // Zero-crossing rate normalized roughly against ~4 kHz upper bound.
        let raw_zcr = ((self.zero_crossings as f32 * inv_n) * (self.sample_rate as f32 / 8_000.0))
            .clamp(0.0, 1.0);

        self.frames = 0;
        self.sum_rms = 0.0;
        self.sum_bass = 0.0;
        self.sum_mid = 0.0;
        self.sum_high = 0.0;
        self.zero_crossings = 0;

        // Fast-attack, slow-release AGC envelope with a sane noise floor.
        let update_env = |env: &mut f32, val: f32, floor: f32| -> f32 {
            let coeff = if val > *env {
                smooth_coeff(dt, 0.09)
            } else {
                smooth_coeff(dt, 2.8)
            };
            *env = (*env + coeff * (val - *env)).max(floor);
            if val < 0.0025 {
                0.0
            } else {
                ((val / *env) * 0.88).clamp(0.0, 1.0)
            }
        };

        let rms = update_env(&mut self.env_rms, raw_rms, 0.06);
        let bass = update_env(&mut self.env_bass, raw_bass, 0.05);
        let mid = update_env(&mut self.env_mid, raw_mid, 0.045);
        let high = update_env(&mut self.env_high, raw_high, 0.03);

        let energy = 0.60 * raw_bass + 0.40 * raw_rms;
        self.cooldown_secs = (self.cooldown_secs - dt).max(0.0);
        self.beat_cooldown_secs = (self.beat_cooldown_secs - dt).max(0.0);

        let prev_slow = self.slow_energy;
        let drop_strength = if energy > 0.08
            && self.cooldown_secs <= 0.0
            && energy > prev_slow.max(0.032) * 1.42
        {
            let ratio = energy / prev_slow.max(0.032);
            let surge = ((ratio - 1.35) / 1.10).clamp(0.28, 1.0);
            let scale = (energy / self.peak_ref.max(0.10)).clamp(0.45, 1.0);
            self.cooldown_secs = DROP_COOLDOWN_SECS;
            Some((surge * scale).clamp(0.22, 1.0))
        } else {
            None
        };

        // Lighter rhythmic beat/onset pulse for tight tempo-synced visuals
        let delta_energy = (energy - self.prev_chunk_energy).max(0.0);
        self.prev_chunk_energy = energy;
        let raw_onset = (delta_energy / self.peak_ref.max(0.08) * 3.2).clamp(0.0, 1.0);
        let onset_a = if raw_onset > self.onset {
            smooth_coeff(dt, 0.025)
        } else {
            smooth_coeff(dt, 0.14)
        };
        self.onset = (self.onset + onset_a * (raw_onset - self.onset)).clamp(0.0, 1.0);

        let beat_fired = energy > 0.045
            && self.beat_cooldown_secs <= 0.0
            && (energy > self.fast_energy.max(0.025) * 1.16 || drop_strength.is_some());
        if beat_fired {
            self.beat_cooldown_secs = BEAT_COOLDOWN_SECS;
        }

        let band_sum = raw_bass + raw_mid + raw_high;
        let raw_centroid = if band_sum > 0.004 {
            ((raw_mid * 0.45 + raw_high * 1.15) / band_sum).clamp(0.0, 1.0)
        } else {
            0.35
        };
        let cent_a = smooth_coeff(dt, 0.12);
        self.centroid = (self.centroid + cent_a * (raw_centroid - self.centroid)).clamp(0.0, 1.0);
        self.zcr = (self.zcr + cent_a * (raw_zcr - self.zcr)).clamp(0.0, 1.0);

        let fast_a = smooth_coeff(dt, 0.11);
        let slow_a = smooth_coeff(dt, 2.1);
        self.fast_energy += fast_a * (energy - self.fast_energy);
        self.slow_energy += slow_a * (energy - self.slow_energy);

        let peak_a = if energy > self.peak_ref {
            smooth_coeff(dt, 0.12)
        } else {
            smooth_coeff(dt, 7.5)
        };
        self.peak_ref = (self.peak_ref + peak_a * (energy - self.peak_ref)).max(0.08);

        let raw_heat = if energy < 0.008 {
            0.0
        } else {
            let over_avg = (self.fast_energy / self.slow_energy.max(0.035) - 1.02) * 1.55;
            let near_peak = (self.fast_energy / self.peak_ref.max(0.10) - 0.56) * 1.15;
            (over_avg.max(0.0) + near_peak.max(0.0)).clamp(0.0, 1.0)
        };
        let heat_a = if raw_heat > self.heat {
            smooth_coeff(dt, 0.16)
        } else {
            smooth_coeff(dt, 0.65)
        };
        self.heat = (self.heat + heat_a * (raw_heat - self.heat)).clamp(0.0, 1.0);

        telemetry.publish(
            rms,
            bass,
            mid,
            high,
            self.heat,
            drop_strength,
            self.centroid,
            self.onset,
            self.zcr,
            beat_fired,
        );
        telemetry.publish_spectral(self.spectral.take_frame());
        if let Some(spectrum) = self.detail.latest() {
            telemetry.publish_detail(spectrum);
        }
        self.detail.set_active(telemetry.detail.load(Ordering::Relaxed));
        self.cleared = false;
    }

    /// Convenience helper for contiguous interleaved stereo PCM slices (Linux output thread).
    #[inline]
    pub fn process_interleaved(
        &mut self,
        samples: &[f32],
        muted: bool,
        telemetry: &AudioTelemetry,
    ) {
        if muted || !telemetry.is_enabled() {
            self.mark_silent(telemetry);
            return;
        }
        for frame in samples.as_chunks::<2>().0 {
            self.push_stereo_frame(frame[0], frame[1]);
        }
        self.finish_chunk(telemetry);
    }
}

/// Runs the exact same analysis as the live output thread over a PCM buffer, without an audio device.
/// Used by demo recordings and tests so visuals react to the same telemetry users get.
pub struct OfflineAnalyzer {
    analyzer: PcmAnalyzer,
    telemetry: AudioTelemetry,
}

impl OfflineAnalyzer {
    pub fn new(sample_rate: u32) -> Self {
        let telemetry = AudioTelemetry::new();
        telemetry.set_enabled(true);
        telemetry.detail.store(DETAIL_BANDS | DETAIL_NOTES, Ordering::Relaxed);
        Self {
            analyzer: PcmAnalyzer::new(sample_rate),
            telemetry,
        }
    }

    /// Feeds interleaved stereo samples in device-sized chunks and returns the resulting snapshot.
    pub fn feed(&mut self, interleaved: &[f32]) -> AudioTelemetrySnapshot {
        for chunk in interleaved.chunks(1024) {
            self.analyzer
                .process_interleaved(chunk, false, &self.telemetry);
        }
        self.telemetry.snapshot()
    }

    pub fn spectrum(&self) -> AudioSpectrum {
        self.telemetry.spectrum()
    }
}

#[inline]
fn smooth_coeff(dt: f32, tau: f32) -> f32 {
    if tau <= 0.0 || dt <= 0.0 {
        1.0
    } else {
        (1.0 - (-dt / tau).exp()).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine_stereo(freq_hz: f32, amp: f32, sr: u32, frames: usize, phase_offset: usize) -> Vec<f32> {
        let mut out = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let t = (i + phase_offset) as f32 / sr as f32;
            let s = (TAU * freq_hz * t).sin() * amp;
            out.push(s);
            out.push(s);
        }
        out
    }

    #[test]
    fn disabled_or_muted_outputs_zero() {
        let telemetry = AudioTelemetry::new();
        let mut analyzer = PcmAnalyzer::new(48_000);
        let chunk = sine_stereo(80.0, 0.8, 48_000, 1024, 0);

        // Disabled by default -> stays silent
        analyzer.process_interleaved(&chunk, false, &telemetry);
        let snap = telemetry.snapshot();
        assert_eq!(snap.rms, 0.0);
        assert_eq!(snap.drop_seq, 0);

        // Enabled + muted -> stays silent
        telemetry.set_enabled(true);
        analyzer.process_interleaved(&chunk, true, &telemetry);
        assert_eq!(telemetry.snapshot().rms, 0.0);
    }

    #[test]
    fn spectrum_reaches_the_ui_only_while_wanted() {
        let handle = AudioTelemetryHandle::disabled();
        handle.set_enabled(true);
        let mut analyzer = PcmAnalyzer::new(48_000);
        let mut feed = |chunks: usize| {
            for k in 0..chunks {
                analyzer.process_interleaved(&sine_stereo(440.0, 0.6, 48_000, 1024, k * 1024), false, &handle.inner);
            }
            handle.spectrum()
        };
        assert_eq!(feed(12).bands, [0.0; SPECTRUM_BANDS]);
        handle.want_detail(DETAIL_BANDS | DETAIL_NOTES);
        let s = feed(30);
        assert!(s.notes[48] > 0.9, "A4 is key 48: {:?}", s.notes);
        assert!(s.bands.iter().any(|b| *b > 0.9) && s.wave.iter().any(|w| *w > 0.4));
        handle.set_enabled(false);
        assert_eq!(handle.spectrum().notes, [0.0; PIANO_KEYS]);
    }

    #[test]
    fn separates_bass_and_treble_bands() {
        let sr = 48_000;
        let telemetry = AudioTelemetry::new();
        telemetry.set_enabled(true);

        let mut low_a = PcmAnalyzer::new(sr);
        for k in 0..10 {
            let chunk = sine_stereo(65.0, 0.5, sr, 1024, k * 1024);
            low_a.process_interleaved(&chunk, false, &telemetry);
        }
        let low_snap = telemetry.snapshot();
        assert!(
            low_snap.bass > low_snap.high * 4.0 && low_snap.bass > 0.3,
            "expected strong bass dominance, got {low_snap:?}"
        );

        let mut hi_a = PcmAnalyzer::new(sr);
        for k in 0..10 {
            let chunk = sine_stereo(6_000.0, 0.5, sr, 1024, k * 1024);
            hi_a.process_interleaved(&chunk, false, &telemetry);
        }
        let hi_snap = telemetry.snapshot();
        assert!(
            hi_snap.high > hi_snap.bass * 4.0 && hi_snap.high > 0.3,
            "expected strong treble dominance, got {hi_snap:?}"
        );
    }

    #[test]
    fn detects_drop_and_respects_cooldown() {
        let sr = 48_000;
        let telemetry = AudioTelemetry::new();
        telemetry.set_enabled(true);
        let mut analyzer = PcmAnalyzer::new(sr);

        // Quiet intro (~1.2s)
        for k in 0..55 {
            let quiet = sine_stereo(100.0, 0.05, sr, 1024, k * 1024);
            analyzer.process_interleaved(&quiet, false, &telemetry);
        }
        let before = telemetry.snapshot().drop_seq;

        // Sudden loud drop (~100ms = 5 chunks) -> should fire once, not 5 times
        for k in 0..5 {
            let loud = sine_stereo(90.0, 0.85, sr, 1024, (55 + k) * 1024);
            analyzer.process_interleaved(&loud, false, &telemetry);
        }
        let after = telemetry.snapshot();
        assert_eq!(after.drop_seq, before + 1, "expected exactly 1 drop trigger");
        assert!(after.drop_strength > 0.2);
        assert!(after.heat > 0.15);
    }
}
