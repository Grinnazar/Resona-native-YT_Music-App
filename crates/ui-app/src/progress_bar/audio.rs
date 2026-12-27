//! What the custom progress bars hear: levels smoothed for the eye, the real spectrum and hits.

use audio_engine::{AudioSpectrum, AudioTelemetrySnapshot, PIANO_KEYS, SPECTRUM_BANDS, WAVE_POINTS};

use super::scene::rng::{ease, noise1, smoothstep, Rng};

/// Everything the styles react to. Levels are in `[0, 1]`.
#[derive(Debug, Clone, Copy)]
pub struct BarAudio {
    pub rms: f32,
    pub bass: f32,
    pub mid: f32,
    pub high: f32,
    /// How hot this part of the song is (chorus, drop).
    pub heat: f32,
    /// Real loudness, not evened out: a whisper stays near 0.
    pub loud: f32,
    /// Flash after a drop, fades within a moment.
    pub flash: f32,
    /// Fades after every beat.
    pub pulse: f32,
    pub beat: bool,
    pub kick: bool,
    pub snare: bool,
    /// Strength of a drop in the moment it happens, otherwise 0.
    pub drop: f32,
    /// Real frequency bands from deep to bright.
    pub bands: [f32; SPECTRUM_BANDS],
    /// Piano keys that are sounding.
    pub notes: [f32; PIANO_KEYS],
    /// Oscilloscope sweep in `[-1, 1]`, scaled to use the range.
    pub wave: [f32; WAVE_POINTS],
}

impl Default for BarAudio {
    fn default() -> Self {
        Self {
            rms: 0.0,
            bass: 0.0,
            mid: 0.0,
            high: 0.0,
            heat: 0.0,
            loud: 0.0,
            flash: 0.0,
            pulse: 0.0,
            beat: false,
            kick: false,
            snare: false,
            drop: 0.0,
            bands: [0.0; SPECTRUM_BANDS],
            notes: [0.0; PIANO_KEYS],
            wave: [0.0; WAVE_POINTS],
        }
    }
}

impl BarAudio {
    /// Level of the spectrum at `t` from 0 (deep) to 1 (bright).
    #[inline]
    pub fn band(&self, t: f32) -> f32 {
        let f = t.clamp(0.0, 1.0) * (SPECTRUM_BANDS - 1) as f32;
        let i = (f as usize).min(SPECTRUM_BANDS - 2);
        self.bands[i] + (self.bands[i + 1] - self.bands[i]) * (f - i as f32)
    }
}

/// Turns the analyzer's raw numbers into a [`BarAudio`], once per frame.
#[derive(Debug, Clone)]
pub struct Listener {
    pub now: BarAudio,
    wave_peak: f32,
    seen: Option<[u32; 4]>,
    /// Seconds since the last drop.
    rested: f32,
    pretend: Pretender,
}

/// The big effects need a break in between, otherwise they are nothing special.
const DROP_REST: f32 = 2.6;

impl Default for Listener {
    fn default() -> Self {
        Self { now: BarAudio::default(), wave_peak: 0.1, seen: None, rested: DROP_REST, pretend: Pretender::new() }
    }
}

impl Listener {
    /// `live` is false while there is no analysis (muted, screenshots); the bars then get made-up music.
    pub fn step(&mut self, dt: f32, live: bool, playing: bool, snap: &AudioTelemetrySnapshot, spectrum: &AudioSpectrum) {
        let a = &mut self.now;
        a.flash *= (-dt / 0.22).exp();
        a.pulse *= (-dt / 0.14).exp();
        (a.beat, a.kick, a.snare, a.drop) = (false, false, false, 0.0);

        let (heard, notes);
        if live && playing {
            let seq = [snap.beat_seq, snap.kick_seq, snap.snare_seq, snap.drop_seq];
            // The counters run on while the bar is off, so the first look only takes note of them.
            let old = self.seen.replace(seq).unwrap_or(seq);
            a.beat = seq[0] != old[0];
            a.kick = seq[1] != old[1];
            a.snare = seq[2] != old[2];
            if seq[3] != old[3] {
                a.drop = snap.drop_strength.clamp(0.3, 1.0);
            }
            heard = Levels {
                base: [snap.rms, snap.bass, snap.mid, snap.high, snap.heat],
                loud: smoothstep(-46.0, -9.0, snap.loudness_db),
                bands: spectrum.bands,
                wave: spectrum.wave,
            };
            notes = spectrum.notes;
        } else if playing {
            heard = self.pretend.step(dt, a);
            notes = self.pretend.notes;
        } else {
            self.seen = None;
            heard = Levels::default();
            notes = [0.0; PIANO_KEYS];
        }

        let follow = |cur: &mut f32, target: f32, rise: f32, fall: f32| {
            ease(cur, target, if target > *cur { rise } else { fall }, dt);
        };
        follow(&mut a.rms, heard.base[0], 0.04, 0.18);
        follow(&mut a.bass, heard.base[1], 0.03, 0.16);
        follow(&mut a.mid, heard.base[2], 0.045, 0.18);
        follow(&mut a.high, heard.base[3], 0.035, 0.14);
        follow(&mut a.heat, heard.base[4], 0.18, 0.55);
        follow(&mut a.loud, heard.loud, 0.06, 0.35);
        for (cur, target) in a.bands.iter_mut().zip(heard.bands) {
            follow(cur, target, 0.012, 0.13);
        }
        for (cur, target) in a.notes.iter_mut().zip(notes) {
            follow(cur, target, 0.012, 0.10);
        }
        let peak = heard.wave.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        follow(&mut self.wave_peak, peak.max(0.02), 0.02, 2.5);
        let gain = 0.9 / self.wave_peak;
        for (cur, target) in a.wave.iter_mut().zip(heard.wave) {
            ease(cur, (target * gain).clamp(-1.0, 1.0), 0.012, dt);
        }

        self.rested += dt;
        if a.drop > 0.0 && self.rested < DROP_REST {
            (a.drop, a.kick, a.beat) = (0.0, true, true);
        }
        if a.drop > 0.0 {
            self.rested = 0.0;
            a.flash = a.flash.max(a.drop);
            a.pulse = 1.0;
        } else if a.beat {
            a.pulse = a.pulse.max(0.85);
        }
    }
}

struct Levels {
    base: [f32; 5],
    loud: f32,
    bands: [f32; SPECTRUM_BANDS],
    wave: [f32; WAVE_POINTS],
}

impl Default for Levels {
    fn default() -> Self {
        Self { base: [0.0; 5], loud: 0.0, bands: [0.0; SPECTRUM_BANDS], wave: [0.0; WAVE_POINTS] }
    }
}

/// Invents plausible music for moments without any analysis, so the bar never looks frozen.
#[derive(Debug, Clone)]
struct Pretender {
    rng: Rng,
    time: f32,
    next_beat: f32,
    count: u32,
    kick: f32,
    snare: f32,
    notes: [f32; PIANO_KEYS],
}

impl Pretender {
    fn new() -> Self {
        Self { rng: Rng::new(0.61, 77), time: 0.0, next_beat: 0.3, count: 0, kick: 0.0, snare: 0.0, notes: [0.0; PIANO_KEYS] }
    }

    fn step(&mut self, dt: f32, a: &mut BarAudio) -> Levels {
        self.time += dt;
        self.kick *= (-dt / 0.12).exp();
        self.snare *= (-dt / 0.09).exp();
        for n in &mut self.notes {
            *n *= (-dt / 0.35).exp();
        }
        if self.time >= self.next_beat {
            self.next_beat += 0.26;
            self.count += 1;
            match self.count % 4 {
                0 => (a.beat, a.kick, self.kick) = (true, true, 1.0),
                2 => (a.beat, a.snare, self.snare) = (true, true, 1.0),
                _ => {}
            }
            if self.count.is_multiple_of(32) {
                a.drop = 0.7;
            }
            for _ in 0..2 {
                let key = 24 + self.rng.below(44);
                self.notes[key] = self.rng.range(0.6, 1.0);
            }
        }
        let t = self.time;
        let bass = 0.22 + 0.62 * self.kick + 0.08 * noise1(t * 1.7);
        let mid = 0.42 + 0.22 * noise1(t * 1.3 + 9.0) + 0.2 * self.snare;
        let high = 0.26 + 0.18 * noise1(t * 2.6 + 4.0) + 0.45 * self.snare;
        Levels {
            base: [0.5 + 0.15 * noise1(t * 0.9 + 2.0), bass, mid, high, 0.38],
            loud: 0.6 + 0.12 * noise1(t * 0.4),
            bands: std::array::from_fn(|i| {
                let f = i as f32 / (SPECTRUM_BANDS - 1) as f32;
                let level = if f < 0.25 { bass } else if f < 0.7 { mid } else { high };
                (level * 0.9 + 0.35 * noise1(t * 3.0 + i as f32 * 7.7)).clamp(0.0, 1.0)
            }),
            wave: std::array::from_fn(|i| {
                let x = i as f32 / WAVE_POINTS as f32;
                0.6 * (x * 12.57).sin() + 0.4 * noise1(x * 9.0 + t * 6.0) * x.min(0.2) * 5.0
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn hits_are_reported_once_and_old_ones_not_at_all() {
        let mut l = Listener::default();
        let spectrum = AudioSpectrum::default();
        let mut snap = AudioTelemetrySnapshot { rms: 0.5, kick_seq: 40, beat_seq: 90, drop_seq: 7, ..Default::default() };
        l.step(DT, true, true, &snap, &spectrum);
        assert!(!l.now.kick && !l.now.beat && l.now.drop == 0.0);
        snap.kick_seq += 1;
        snap.drop_seq += 1;
        snap.drop_strength = 0.8;
        l.step(DT, true, true, &snap, &spectrum);
        assert!(l.now.kick && !l.now.beat && l.now.drop == 0.8 && l.now.flash == 0.8);
        l.step(DT, true, true, &snap, &spectrum);
        assert!(!l.now.kick && l.now.drop == 0.0 && l.now.flash < 0.8);
    }

    #[test]
    fn silence_is_dark_and_pausing_calms_everything_down() {
        let mut l = Listener::default();
        let loud = AudioTelemetrySnapshot { rms: 0.8, bass: 0.9, loudness_db: -10.0, ..Default::default() };
        let spectrum = AudioSpectrum { bands: [0.9; SPECTRUM_BANDS], ..Default::default() };
        (0..60).for_each(|_| l.step(DT, true, true, &loud, &spectrum));
        assert!(l.now.loud > 0.9 && l.now.band(0.5) > 0.85);
        (0..180).for_each(|_| l.step(DT, true, false, &loud, &spectrum));
        assert!(l.now.loud < 0.01 && l.now.bass < 0.01 && l.now.band(0.5) < 0.01);
        (0..60).for_each(|_| l.step(DT, true, true, &Default::default(), &Default::default()));
        assert!(l.now.loud < 0.01 && !l.now.beat);
    }

    #[test]
    fn without_analysis_the_music_is_made_up_but_varied() {
        let mut l = Listener::default();
        let (mut kicks, mut snares, mut loud) = (0, 0, 0.0f32);
        for _ in 0..600 {
            l.step(DT, false, true, &Default::default(), &Default::default());
            kicks += u32::from(l.now.kick);
            snares += u32::from(l.now.snare);
            loud = loud.max(l.now.band(0.1));
        }
        assert!(kicks >= 8 && snares >= 8 && loud > 0.5, "{kicks} {snares} {loud}");
    }
}
