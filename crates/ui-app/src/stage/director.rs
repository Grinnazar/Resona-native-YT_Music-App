//! Turns raw audio telemetry into stage direction: how hard the song goes right now, where the beat
//! is, and when the rare set pieces (volcano, golem, dragon) get their cue.

use audio_engine::AudioTelemetrySnapshot;

/// Loudness assumed for "this song at full blast" until the song proves otherwise.
const START_REF_DB: f32 = -11.0;
/// How far below the loudest part still counts as something (0.0 energy).
const ENERGY_RANGE_DB: f32 = 17.0;
const ERUPTION_SECS: f32 = 11.0;
const ERUPTION_MIN_SONG_SECS: f32 = 14.0;
/// The hit has to stay hard for this long, so a single crash cymbal can't set the volcano off.
const ERUPTION_CONFIRM_SECS: f32 = 0.45;
const GOLEM_COOLDOWN_SECS: f32 = 6.0;
const GOLEM_MIN_SECS: f32 = 6.5;
const GOLEM_MAX_SECS: f32 = 13.0;
const DRAGON_VISIT_SECS: f32 = 9.5;
const HISTORY_HZ: f32 = 10.0;
const HISTORY_LEN: usize = 100;
const TEMPO_HZ: f32 = 64.0;
const TEMPO_LEN: usize = 384;
const LAG_MIN: usize = 20;
const LAG_MAX: usize = 54;

#[derive(Debug, Clone, Copy)]
pub struct DirectorInput {
    pub dt: f32,
    pub snap: AudioTelemetrySnapshot,
    pub position_secs: f32,
    pub duration_secs: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragonAct {
    /// Glides in, hovers, breathes fire towards the crowd and leaves over the volcano.
    FlyBy,
    /// Reserved for the eruption: circles the crater while breathing fire.
    CraterLoop,
}

/// Everything the choreography needs to know about the music for one frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cues {
    /// Song-relative energy, fast (~0.3 s) and slow (~3 s), both `0.0..=1.0`.
    pub energy: f32,
    pub energy_slow: f32,
    /// `0.0` while the song is quiet, `1.0` once it is loud enough for lava to pour everywhere.
    pub loud: f32,
    pub bass: f32,
    pub mid: f32,
    /// Decaying `1.0 -> 0.0` pulses.
    pub kick: f32,
    pub snare: f32,
    pub hit: f32,
    pub kick_now: bool,
    pub snare_now: bool,
    /// Continuous beat counter; the fractional part is the phase inside the current beat.
    pub beat: f32,
    pub bpm: f32,
    /// Seconds since the eruption started, if it is running.
    pub eruption: Option<f32>,
    /// `0.0..=1.0` envelope of the eruption.
    pub eruption_env: f32,
    pub eruption_now: bool,
    /// Seconds since the golem got its cue, if it is on stage.
    pub golem: Option<f32>,
    /// Set once the golem should sink again (seconds since that cue).
    pub golem_leave: Option<f32>,
    pub dragon: Option<(DragonAct, f32)>,
}

/// The song earned an eruption; now wait for the exact moment.
#[derive(Debug, Clone, Copy, Default)]
struct Armed {
    held: f32,
    dipped: f32,
}

struct Pulse(f32);

impl Pulse {
    fn decay(&mut self, dt: f32, tau: f32) {
        self.0 *= (-dt / tau).exp();
    }
}

fn chase(cur: &mut f32, target: f32, dt: f32, attack: f32, release: f32) {
    let tau = if target > *cur { attack } else { release };
    *cur += (1.0 - (-dt / tau).exp()) * (target - *cur);
}

/// Autocorrelation tempo estimate with a phase-locked beat clock on top.
struct BeatClock {
    ring: [f32; TEMPO_LEN],
    write: usize,
    filled: usize,
    /// Fill level and running value of the bin being written.
    acc: f32,
    bin: f32,
    since_estimate: f32,
    /// Evidence per beat length, collected over many seconds.
    evidence: [f32; LAG_MAX + 2],
    bpm: f32,
    beat: f32,
}

impl BeatClock {
    fn new() -> Self {
        Self {
            ring: [0.0; TEMPO_LEN],
            write: 0,
            filled: 0,
            acc: 0.0,
            bin: 0.0,
            since_estimate: 0.0,
            evidence: [0.0; LAG_MAX + 2],
            bpm: 120.0,
            beat: 0.0,
        }
    }

    fn step(&mut self, dt: f32, onset: f32, drum_hit: bool) {
        // Spread the value over the bins this frame covers. Point sampling would alias the display
        // rate against the bin rate and "hear" a rhythm that isn't in the music.
        let mut left = dt * TEMPO_HZ;
        while left > 0.0 {
            let part = left.min(1.0 - self.acc);
            self.bin += onset * part;
            self.acc += part;
            left -= part;
            if self.acc >= 1.0 - 1e-4 {
                self.ring[self.write] = self.bin;
                self.write = (self.write + 1) % TEMPO_LEN;
                self.filled = (self.filled + 1).min(TEMPO_LEN);
                (self.acc, self.bin) = (0.0, 0.0);
            }
        }

        self.since_estimate += dt;
        if self.since_estimate > 1.0 && self.filled >= TEMPO_LEN / 2 {
            self.since_estimate = 0.0;
            if let Some(bpm) = self.estimate() {
                // Jump on a real tempo change, glide on jitter.
                let blend = if (bpm / self.bpm - 1.0).abs() > 0.12 { 1.0 } else { 0.35 };
                self.bpm += (bpm - self.bpm) * blend;
            }
        }

        self.beat += dt * self.bpm / 60.0;
        if drum_hit {
            // Pull the clock towards the drums, treating off-beat eighths as on-grid too.
            let err = (self.beat * 2.0 + 0.5).fract() - 0.5;
            self.beat -= err * 0.5 * 0.22;
        }
    }

    fn at(&self, back: usize) -> f32 {
        self.ring[(self.write + TEMPO_LEN - 1 - back) % TEMPO_LEN]
    }

    fn estimate(&mut self) -> Option<f32> {
        // A light blur forgives hits that straddle two bins.
        let soft: Vec<f32> = (0..self.filled)
            .map(|i| 0.5 * self.at(i) + 0.25 * (self.at(i.saturating_sub(1)) + self.at((i + 1).min(self.filled - 1))))
            .collect();
        let mean = soft.iter().sum::<f32>() / soft.len() as f32;
        let corr = |lag: usize| {
            let n = soft.len() - lag;
            (0..n).map(|i| (soft[i] - mean) * (soft[i + lag] - mean)).sum::<f32>() / n as f32
        };
        let power = corr(0).max(1e-9);
        for lag in LAG_MIN - 1..=LAG_MAX + 1 {
            // A real beat also repeats after two beats; look one bin around because of rounding.
            let twice = (2 * lag - 1..=2 * lag + 1).map(&corr).fold(f32::MIN, f32::max);
            self.evidence[lag] = 0.82 * self.evidence[lag] + (corr(lag) + 0.7 * twice) / power;
        }
        let e = &self.evidence;
        let score = |lag: usize| {
            let bpm = TEMPO_HZ * 60.0 / lag as f32;
            e[lag] * (-((bpm / 125.0).log2().powi(2)) / 0.9).exp()
        };
        let top = |a: usize, b: usize| (a..=b).max_by(|&x, &y| score(x).total_cmp(&score(y))).unwrap_or(a);
        let mut lag = top(LAG_MIN, LAG_MAX);
        // Tempo rarely changes inside a song: a rival has to be clearly better than what we have.
        let now = ((TEMPO_HZ * 60.0 / self.bpm).round() as usize).clamp(LAG_MIN + 1, LAG_MAX - 1);
        let held = top(now - 1, now + 1);
        if score(held) > 0.68 * score(lag) {
            lag = held;
        }
        // Parabola through the neighbours recovers the tempo between two bins.
        let bend = e[lag - 1] - 2.0 * e[lag] + e[lag + 1];
        let shift = if bend < -1e-9 { (0.5 * (e[lag - 1] - e[lag + 1]) / bend).clamp(-0.5, 0.5) } else { 0.0 };
        (score(lag) > 0.15).then_some(TEMPO_HZ * 60.0 / (lag as f32 + shift))
    }
}

pub struct Director {
    seed: u32,
    ref_db: f32,
    energy: f32,
    energy_slow: f32,
    loud: f32,
    bass: f32,
    mid: f32,
    kick: Pulse,
    snare: Pulse,
    hit: Pulse,
    last_kick: u32,
    last_snare: u32,
    last_drop: u32,
    synced: bool,
    clock: BeatClock,
    /// Energy history at `HISTORY_HZ`, newest last, for "what was it like a few seconds ago".
    history: Vec<f32>,
    history_acc: f32,
    heard_secs: f32,
    drum_density: f32,

    eruption: Option<f32>,
    erupted: bool,
    eruption_arm: Option<Armed>,
    /// Recent loudness at `HISTORY_HZ`, newest last.
    loudness: [f32; 6],
    /// Seconds since the music briefly dropped out (the classic breath before the hit).
    since_gap: f32,
    gap: f32,
    golem: Option<f32>,
    golem_leave: Option<f32>,
    golem_rest: f32,
    dragon: Option<(DragonAct, f32)>,
    dragon_cues: Vec<f32>,
    dragon_rest: f32,
}

impl Director {
    pub fn new(seed: u32) -> Self {
        let r = |n: u32| hash01(seed.wrapping_mul(31).wrapping_add(n));
        let mut dragon_cues = vec![0.16 + 0.26 * r(1)];
        if r(2) < 0.6 {
            dragon_cues.push(0.56 + 0.28 * r(3));
        }
        Self {
            seed,
            ref_db: START_REF_DB,
            energy: 0.0,
            energy_slow: 0.0,
            loud: 0.0,
            bass: 0.0,
            mid: 0.0,
            kick: Pulse(0.0),
            snare: Pulse(0.0),
            hit: Pulse(0.0),
            last_kick: 0,
            last_snare: 0,
            last_drop: 0,
            synced: false,
            clock: BeatClock::new(),
            history: Vec::with_capacity(HISTORY_LEN + 1),
            history_acc: 0.0,
            heard_secs: 0.0,
            drum_density: 0.0,
            eruption: None,
            erupted: false,
            eruption_arm: None,
            loudness: [-90.0; 6],
            since_gap: 99.0,
            gap: 0.0,
            golem: None,
            golem_leave: None,
            golem_rest: 6.0,
            dragon: None,
            dragon_cues,
            dragon_rest: 0.0,
        }
    }

    pub fn seed(&self) -> u32 {
        self.seed
    }

    /// Mean energy between `from` and `to` seconds ago.
    fn past_energy(&self, from: f32, to: f32) -> f32 {
        let n = self.history.len();
        let a = n.saturating_sub((from * HISTORY_HZ) as usize);
        let b = n.saturating_sub((to * HISTORY_HZ) as usize);
        let slice = &self.history[a.min(b)..b];
        if slice.is_empty() {
            self.energy_slow
        } else {
            slice.iter().sum::<f32>() / slice.len() as f32
        }
    }

    pub fn step(&mut self, input: DirectorInput) -> Cues {
        let DirectorInput { dt, snap, .. } = input;
        if !self.synced {
            self.synced = true;
            self.last_kick = snap.kick_seq;
            self.last_snare = snap.snare_seq;
            self.last_drop = snap.drop_seq;
        }
        let audible = snap.loudness_db > -60.0;
        if audible {
            self.heard_secs += dt;
            // The reference climbs quickly with the loudest part and forgets very slowly.
            chase(&mut self.ref_db, snap.loudness_db.max(-24.0), dt, 1.2, 90.0);
        }

        let level = 1.0 + (snap.loudness_db - self.ref_db) / ENERGY_RANGE_DB;
        let grit = 0.10 * (snap.flatness - 0.3) + 0.06 * self.drum_density;
        let target = if audible { (level + grit).clamp(0.0, 1.0) } else { 0.0 };
        chase(&mut self.energy, target, dt, 0.16, 0.38);
        chase(&mut self.energy_slow, target, dt, 2.2, 3.0);
        let loud_target = smoothstep(0.48, 0.74, self.energy);
        chase(&mut self.loud, loud_target, dt, 0.35, 1.4);
        chase(&mut self.bass, snap.bass, dt, 0.03, 0.16);
        chase(&mut self.mid, snap.mid, dt, 0.045, 0.16);

        self.kick.decay(dt, 0.13);
        self.snare.decay(dt, 0.15);
        self.hit.decay(dt, 0.30);
        let kick_now = snap.kick_seq != self.last_kick;
        let snare_now = snap.snare_seq != self.last_snare;
        let drop_now = snap.drop_seq != self.last_drop;
        self.last_kick = snap.kick_seq;
        self.last_snare = snap.snare_seq;
        self.last_drop = snap.drop_seq;
        if kick_now {
            self.kick.0 = 1.0;
        }
        if snare_now {
            self.snare.0 = 1.0;
        }
        if drop_now {
            self.hit.0 = self.hit.0.max(snap.drop_strength);
        }
        let drums = f32::from(u8::from(kick_now)) + f32::from(u8::from(snare_now));
        // ~8 drum hits per second is full double-kick/blast-beat territory.
        self.drum_density += (1.0 - (-dt / 1.2f32).exp()) * (drums / dt.max(1e-3) / 8.0 - self.drum_density);
        let density = self.drum_density.clamp(0.0, 1.0);
        // Drum hits are the most reliable clue, the spectral flux covers songs without clear drums.
        let onset = 0.5 * snap.flux + f32::from(u8::from(kick_now)) + 1.4 * f32::from(u8::from(snare_now));
        self.clock.step(dt, onset, kick_now || snare_now);

        self.history_acc += dt * HISTORY_HZ;
        while self.history_acc >= 1.0 {
            self.history_acc -= 1.0;
            self.history.push(self.energy);
            self.loudness.rotate_left(1);
            self.loudness[5] = snap.loudness_db;
            if self.history.len() > HISTORY_LEN {
                self.history.remove(0);
            }
        }

        self.since_gap += dt;
        if self.energy > 0.45 && snap.rms < 0.16 {
            self.gap += dt;
            if self.gap > 0.07 {
                self.since_gap = 0.0;
            }
        } else {
            self.gap = 0.0;
        }

        let eruption_now = self.step_eruption(&input, density, kick_now || drop_now);
        self.step_golem(dt);
        self.step_dragon(&input, eruption_now);

        Cues {
            energy: self.energy.clamp(0.0, 1.0),
            energy_slow: self.energy_slow.clamp(0.0, 1.0),
            loud: self.loud.clamp(0.0, 1.0),
            bass: self.bass,
            mid: self.mid,
            kick: self.kick.0,
            snare: self.snare.0,
            hit: self.hit.0,
            kick_now,
            snare_now,
            beat: self.clock.beat,
            bpm: self.clock.bpm,
            eruption: self.eruption,
            eruption_env: self.eruption.map_or(0.0, eruption_envelope),
            eruption_now,
            golem: self.golem,
            golem_leave: self.golem_leave,
            dragon: self.dragon,
        }
    }

    /// One eruption per song, and only when the drop earns it: a real jump in loudness that lands at
    /// (nearly) the hardest level this song has reached, and stays there.
    fn step_eruption(&mut self, input: &DirectorInput, density: f32, hit: bool) -> bool {
        if let Some(t) = self.eruption.as_mut() {
            *t += input.dt;
            if *t > ERUPTION_SECS {
                self.eruption = None;
            }
            return false;
        }
        if self.erupted || self.heard_secs < ERUPTION_MIN_SONG_SECS {
            return false;
        }
        let progress = if input.duration_secs > 1.0 {
            (input.position_secs / input.duration_secs).clamp(0.0, 1.0)
        } else {
            0.5
        };
        let before = self.past_energy(5.0, 1.2);
        let jump = self.energy - before;
        // Song-relative energy alone can't tell a chorus from a wall of sound, absolute level can.
        let punch = smoothstep(-15.0, -5.5, input.snap.loudness_db);
        let score = 0.34 * self.energy
            + 0.75 * jump.clamp(0.0, 0.5)
            + 0.30 * punch
            + 0.16 * density
            + 0.10 * input.snap.flatness
            + 0.05 * input.snap.bass;
        // Picky early on (a harder drop is probably coming), more generous near the end.
        let needed = 1.12 - 0.20 * smoothstep(0.35, 0.85, progress);

        match self.eruption_arm {
            None => {
                if score > needed && self.energy > 0.86 && jump > 0.16 {
                    self.eruption_arm = Some(Armed::default());
                }
                false
            }
            Some(mut armed) => {
                let hard = self.energy > 0.84;
                armed.held += input.dt;
                armed.dipped = if hard { 0.0 } else { armed.dipped + input.dt };
                let after_gap = self.since_gap < 0.30;
                if armed.dipped > if after_gap || self.gap > 0.0 { 1.2 } else { 0.25 } {
                    self.eruption_arm = None;
                    return false;
                }
                self.eruption_arm = Some(armed);
                // A riser is still climbing: hold on until it lands. Either the music takes a breath
                // and comes back with a hit, or the level has stopped rising.
                let climbing = input.snap.loudness_db - self.loudness[0] > 1.6;
                let landed = armed.held >= ERUPTION_CONFIRM_SECS && hard && !climbing;
                let drop = after_gap && self.gap == 0.0 && hit;
                if drop || landed {
                    self.eruption_arm = None;
                    self.erupted = true;
                    self.eruption = Some(0.0);
                    return true;
                }
                false
            }
        }
    }

    /// The golem climbs out when the music swells massively, and stays while it stays loud.
    fn step_golem(&mut self, dt: f32) {
        self.golem_rest = (self.golem_rest - dt).max(0.0);
        if let Some(leave) = self.golem_leave.as_mut() {
            *leave += dt;
            if let Some(t) = self.golem.as_mut() {
                *t += dt;
            }
            if *leave > 1.8 {
                self.golem = None;
                self.golem_leave = None;
                self.golem_rest = GOLEM_COOLDOWN_SECS;
            }
            return;
        }
        if let Some(t) = self.golem.as_mut() {
            *t += dt;
            let hold = self.eruption.is_some_and(|e| e < ERUPTION_SECS * 0.7);
            if !hold && (*t > GOLEM_MAX_SECS || (*t > GOLEM_MIN_SECS && self.energy < 0.6)) {
                self.golem_leave = Some(0.0);
            }
            return;
        }
        let rise = self.energy - self.past_energy(6.0, 2.0);
        let climbing = self.past_energy(0.6, 0.0) > self.past_energy(1.8, 1.0);
        let swell = rise > 0.30 && self.energy > 0.58 && climbing;
        let early_ok = self.heard_secs > 8.0;
        if early_ok && (self.eruption.is_some_and(|e| e < 1.0) || (swell && self.golem_rest <= 0.0)) {
            self.golem = Some(0.0);
        }
    }

    fn step_dragon(&mut self, input: &DirectorInput, eruption_now: bool) {
        self.dragon_rest = (self.dragon_rest - input.dt).max(0.0);
        if let Some((act, t)) = self.dragon.as_mut() {
            *t += input.dt;
            if *t > DRAGON_VISIT_SECS {
                self.dragon = None;
                self.dragon_rest = 8.0;
            } else if eruption_now && *act == DragonAct::FlyBy && *t < 0.6 {
                *act = DragonAct::CraterLoop;
            }
            return;
        }
        if self.eruption.is_some_and(|e| (0.8..3.0).contains(&e)) {
            self.dragon = Some((DragonAct::CraterLoop, 0.0));
            return;
        }
        if input.duration_secs < 1.0 || self.dragon_rest > 0.0 {
            return;
        }
        let progress = input.position_secs / input.duration_secs;
        let due = self.dragon_cues.first().is_some_and(|&c| progress >= c);
        if due && self.energy > 0.5 && self.eruption.is_none() && self.eruption_arm.is_none() {
            // Seeking past several cues still gives a single visit.
            self.dragon_cues.retain(|&c| c > progress);
            self.dragon = Some((DragonAct::FlyBy, 0.0));
        }
    }
}

fn eruption_envelope(t: f32) -> f32 {
    smoothstep(0.0, 0.18, t) * (1.0 - smoothstep(5.5, ERUPTION_SECS, t))
}

pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Stable pseudo-random value in `[0, 1)`.
pub fn hash01(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2_ae35);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use audio_engine::OfflineAnalyzer;

    const SR: usize = 48_000;
    const FPS: usize = 60;

    /// Noise + kick "band" whose level follows `level(t)` in dB, run through the real analyzer.
    fn perform(secs: f32, level: impl Fn(f32) -> f32) -> Vec<(f32, Cues)> {
        perform_at(120.0, secs, level)
    }

    fn perform_at(bpm: f32, secs: f32, level: impl Fn(f32) -> f32) -> Vec<(f32, Cues)> {
        let mut analyzer = OfflineAnalyzer::new(SR as u32);
        let mut director = Director::new(5);
        let mut noise = 0x1357_9bdfu32;
        let mut out = Vec::new();
        for frame in 0..(secs * FPS as f32) as usize {
            let mut pcm = Vec::with_capacity(SR / FPS * 2);
            for i in 0..SR / FPS {
                let t = (frame * SR / FPS + i) as f32 / SR as f32;
                let beat = (t * bpm / 60.0).fract() * 60.0 / bpm;
                noise ^= noise << 13;
                noise ^= noise >> 17;
                noise ^= noise << 5;
                let hiss = noise as f32 / u32::MAX as f32 - 0.5;
                let kick = (std::f32::consts::TAU * 62.0 * beat).sin() * (-beat * 16.0).exp();
                let guitar = (std::f32::consts::TAU * 110.0 * t).sin().signum() * 0.4;
                let s = (guitar + hiss * 0.5 + kick * 0.9) * 10f32.powf(level(t) / 20.0) * 1.3;
                pcm.extend([s.clamp(-1.0, 1.0); 2]);
            }
            let t = frame as f32 / FPS as f32;
            let cues = director.step(DirectorInput {
                dt: 1.0 / FPS as f32,
                snap: analyzer.feed(&pcm),
                position_secs: t,
                duration_secs: secs,
            });
            out.push((t, cues));
        }
        out
    }

    fn eruptions(run: &[(f32, Cues)]) -> Vec<f32> {
        run.iter().filter(|(_, c)| c.eruption_now).map(|(t, _)| *t).collect()
    }

    #[test]
    fn erupts_once_on_the_hard_drop() {
        // Verse, chorus, breakdown, monster drop, breakdown, second monster drop.
        let run = perform(80.0, |t| match t {
            t if t < 20.0 => -22.0,
            t if t < 30.0 => -9.0,
            t if t < 38.0 => -26.0,
            t if t < 52.0 => -2.0,
            t if t < 60.0 => -26.0,
            _ => -2.0,
        });
        let hits = eruptions(&run);
        assert_eq!(hits.len(), 1, "erupted at {hits:?}");
        assert!((38.0..40.5).contains(&hits[0]) || (20.0..22.0).contains(&hits[0]), "{hits:?}");
    }

    #[test]
    fn flat_songs_never_erupt() {
        assert!(eruptions(&perform(60.0, |_| -5.0)).is_empty());
        assert!(eruptions(&perform(60.0, |_| -24.0)).is_empty());
    }

    #[test]
    fn small_veins_stay_dim_in_quiet_parts() {
        let run = perform(40.0, |t| if t < 20.0 { -26.0 } else { -4.0 });
        let at = |s: f32| run[(s * FPS as f32) as usize].1.loud;
        assert!(at(15.0) < 0.1, "quiet: {}", at(15.0));
        assert!(at(25.0) > 0.9, "loud: {}", at(25.0));
    }

    #[test]
    fn golem_needs_a_big_swell_and_dragon_skips_quiet_parts() {
        let quiet = perform(60.0, |_| -28.0);
        assert!(quiet.iter().all(|(_, c)| c.golem.is_none() && c.dragon.is_none()));

        let swell = perform(40.0, |t| if t < 18.0 { -26.0 } else { (-26.0 + (t - 18.0) * 8.0).min(-3.0) });
        let first = swell.iter().find(|(_, c)| c.golem.is_some()).map(|(t, _)| *t);
        assert!(first.is_some_and(|t| (18.5..23.0).contains(&t)), "{first:?}");
        assert!(swell.iter().any(|(_, c)| c.dragon.is_some()));
    }

    #[test]
    fn trace_song() {
        let Some(path) = std::env::var_os("STAGE_TRACE") else { return };
        let raw = std::fs::read(path).unwrap();
        let pcm: Vec<f32> = raw[44..].chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0).collect();
        let (mut an, mut d) = (OfflineAnalyzer::new(48_000), Director::new(5));
        for (i, c) in pcm.chunks_exact(1600).enumerate() {
            let t = i as f32 / 60.0;
            let snap = an.feed(c);
            let c = d.step(DirectorInput { dt: 1.0 / 60.0, snap, position_secs: t, duration_secs: 60.0 });
            if i % 60 == 0 {
                eprintln!("{t:4.0}s db={:6.1} ref={:5.1} E={:.2} slow={:.2} loud={:.2} bpm={:.0} golem={:?} dragon={:?} erupt={:?}", snap.loudness_db, d.ref_db, c.energy, c.energy_slow, c.loud, c.bpm, c.golem.map(|g| g as i32), c.dragon.map(|g| g.1 as i32), c.eruption.map(|g| g as i32));
            }
        }
    }

    #[test]
    fn finds_the_tempo() {
        for bpm in [96.0, 120.0, 140.0, 171.0] {
            let got = perform_at(bpm, 16.0, |_| -5.0).last().unwrap().1.bpm;
            assert!((got / bpm - 1.0).abs() < 0.03, "{bpm} BPM heard as {got}");
        }
    }

    #[test]
    fn waits_for_the_drop_at_the_end_of_a_riser() {
        // 4 s riser, 0.3 s of silence, then the hit at 30 s.
        let run = perform(45.0, |t| match t {
            t if t < 25.7 => -27.0,
            t if t < 29.7 => -27.0 + (t - 25.7) * 4.6,
            t if t < 30.0 => -80.0,
            _ => -1.0,
        });
        let hits = eruptions(&run);
        assert!(hits.len() == 1 && (29.98..30.3).contains(&hits[0]), "{hits:?}");
    }
}
