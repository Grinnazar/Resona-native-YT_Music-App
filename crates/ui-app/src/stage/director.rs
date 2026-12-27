//! Turns raw audio telemetry into stage direction: how hard the song goes right now, where the beat
//! is, and when the rare set pieces (volcano, golem, dragon) get their cue.

use audio_engine::AudioTelemetrySnapshot;

use super::climax::{self, Climax};

/// Loudness assumed for "this song at full blast" until the song proves otherwise.
const START_REF_DB: f32 = -11.0;
/// How far below the loudest part still counts as something (0.0 energy).
const ENERGY_RANGE_DB: f32 = 17.0;
const ERUPTION_SECS: f32 = 11.0;
/// The volcano starts to rumble this long before a planned eruption.
const OMEN_SECS: f32 = 5.0;
/// Position jumps larger than this are seeks, not playback.
const SEEK_SECS: f32 = 0.8;
/// Perceived volume, relative to the song's loud parts, below which the small veins stay black.
const VEIN_FLOOR: f32 = 0.22;
/// The small volcano on the horizon: short bursts, far more often than the main eruption, plus a
/// whole eruption of its own as the answer to the big one.
const FAR_BURST_SECS: f32 = 5.0;
const FAR_ERUPTION_SECS: f32 = 9.5;
/// When, after the main volcano blew, the guitarist calls lightning down on the small one.
pub const STRIKES: [f32; 2] = [1.35, 5.90];
/// From the lightning in his guitar to the one that hits the mountain.
pub const STRIKE_FALL_SECS: f32 = 0.14;
const STRIKE_SECS: f32 = 1.2;
const FAR_REST_SECS: f32 = 12.0;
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
    /// How far lava has run down the main volcano: `0.0` dry rock, `1.0` every vein full.
    pub lava: f32,
    /// Perceived volume right now: `1.0` as loud as the song gets, `0.0` quiet. Lights the veins.
    pub volume: f32,
    /// `0.0..=1.0` burst of the small volcano on the horizon.
    pub far_burst: f32,
    /// Seconds since the small volcano's own big eruption began.
    pub far_eruption: Option<f32>,
    /// The guitarist's lightning: seconds since he played it, and its power.
    pub strike: Option<(f32, f32)>,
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
    /// Rises `0.0 -> 1.0` in the last seconds before a planned eruption.
    pub omen: f32,
    /// Seconds since the golem got its cue, if it is on stage.
    pub golem: Option<f32>,
    /// Set once the golem should sink again (seconds since that cue).
    pub golem_leave: Option<f32>,
    pub dragon: Option<(DragonAct, f32)>,
}

/// When the main volcano erupts. The decision comes from the loudness of the whole song.
enum Script {
    /// The song is still being measured: nothing may erupt yet.
    Unknown,
    Planned(Climax),
    /// The song could not be measured: one eruption on the first hit after this position.
    Guess { after: f32, done: bool },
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
        for (lag, seen) in self.evidence.iter_mut().enumerate().take(LAG_MAX + 2).skip(LAG_MIN - 1) {
            // A real beat also repeats after two beats; look one bin around because of rounding.
            let twice = (2 * lag - 1..=2 * lag + 1).map(&corr).fold(f32::MIN, f32::max);
            *seen = 0.82 * *seen + (corr(lag) + 0.7 * twice) / power;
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
    lava: f32,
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
    script: Script,
    last_position: f32,
    volume: f32,
    /// Seconds since the small volcano's burst began, and how strong it is.
    far: Option<(f32, f32)>,
    far_rest: f32,
    strike: Option<(f32, f32)>,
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
            lava: 0.0,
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
            script: Script::Unknown,
            last_position: 0.0,
            volume: 0.0,
            far: None,
            far_rest: 4.0,
            strike: None,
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

    /// True until [`Self::follow`] or [`Self::improvise`] settled when the volcano erupts.
    pub fn needs_script(&self) -> bool {
        matches!(self.script, Script::Unknown)
    }

    pub fn follow(&mut self, plan: Climax) {
        // Also settles how loud "loud" is, instead of finding out along the way.
        self.ref_db = plan.loud_db.max(-24.0);
        self.script = Script::Planned(plan);
    }

    pub fn improvise(&mut self, duration_secs: f32) {
        self.script = Script::Guess { after: climax::guess(duration_secs), done: false };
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
            if !matches!(self.script, Script::Planned(_)) {
                // The reference climbs quickly with the loudest part and forgets very slowly.
                chase(&mut self.ref_db, snap.loudness_db.max(-24.0), dt, 1.2, 90.0);
            }
        }
        // Ten decibels less sound half as loud.
        let volume = 2f32.powf((snap.loudness_db - self.ref_db) / 10.0);
        let volume = if audible { ((volume - VEIN_FLOOR) / (1.0 - VEIN_FLOOR)).clamp(0.0, 1.0) } else { 0.0 };
        chase(&mut self.volume, volume, dt, 0.05, 0.16);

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
        // Drum hits are the most reliable clue, the spectral flux covers songs without clear drums.
        let onset = 0.5 * snap.flux + f32::from(u8::from(kick_now)) + 1.4 * f32::from(u8::from(snare_now));
        self.clock.step(dt, onset, kick_now || snare_now);

        self.history_acc += dt * HISTORY_HZ;
        while self.history_acc >= 1.0 {
            self.history_acc -= 1.0;
            self.history.push(self.energy);
            if self.history.len() > HISTORY_LEN {
                self.history.remove(0);
            }
        }

        let eruption_now = self.step_eruption(&input, kick_now || drop_now);
        let omen = self.omen(input.position_secs);
        let lava = ((self.energy - 0.22) / 0.70).clamp(0.0, 1.0).max(self.eruption.map_or(0.0, eruption_envelope));
        chase(&mut self.lava, lava, dt, 0.8, 1.7);
        self.step_far_volcano(dt, drop_now);
        self.step_golem(dt);
        self.step_dragon(&input, eruption_now);

        Cues {
            energy: self.energy.clamp(0.0, 1.0),
            energy_slow: self.energy_slow.clamp(0.0, 1.0),
            loud: self.loud.clamp(0.0, 1.0),
            lava: self.lava,
            volume: self.volume,
            far_burst: self.far.map_or(0.0, |(t, power)| power * far_envelope(t, power >= 1.0)),
            far_eruption: self.far.filter(|(_, power)| *power >= 1.0).map(|(t, _)| t),
            strike: self.strike,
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
            omen,
            golem: self.golem,
            golem_leave: self.golem_leave,
            dragon: self.dragon,
        }
    }

    /// Runs the eruptions this song was given, at the moment playback reaches them.
    fn step_eruption(&mut self, input: &DirectorInput, hit: bool) -> bool {
        let from = std::mem::replace(&mut self.last_position, input.position_secs);
        let to = input.position_secs;
        if let Some(t) = self.eruption.as_mut() {
            *t += input.dt;
            if *t > ERUPTION_SECS {
                self.eruption = None;
            }
            return false;
        }
        let playing_on = to > from && to - from < SEEK_SECS;
        let now = match &mut self.script {
            Script::Unknown => false,
            Script::Planned(plan) => playing_on && plan.times.iter().any(|&t| from < t && t <= to),
            Script::Guess { after, done } => {
                // Give up waiting for a drum hit after a while.
                let due = !*done && playing_on && to >= *after && *after > 1.0 && (hit || to > *after + 4.0);
                *done |= due;
                due
            }
        };
        if now {
            self.eruption = Some(0.0);
        }
        now
    }

    /// Seconds until the next planned eruption.
    fn until_eruption(&self, position: f32) -> Option<f32> {
        let Script::Planned(plan) = &self.script else { return None };
        plan.times.iter().map(|t| t - position).find(|d| *d > 0.0)
    }

    fn omen(&self, position: f32) -> f32 {
        match self.until_eruption(position) {
            Some(left) if self.eruption.is_none() && left < OMEN_SECS => (1.0 - left / OMEN_SECS).powi(2),
            _ => 0.0,
        }
    }

    /// The small volcano answers the main eruption, and puffs on its own when a loud part kicks in.
    fn step_far_volcano(&mut self, dt: f32, drop_now: bool) {
        self.far_rest = (self.far_rest - dt).max(0.0);
        if let Some((t, power)) = self.far.as_mut() {
            *t += dt;
            if *t > if *power >= 1.0 { FAR_ERUPTION_SECS } else { FAR_BURST_SECS } {
                self.far = None;
            }
        }
        if let Some((t, power)) = self.strike.as_mut() {
            let before = *t;
            *t += dt;
            // The mountain answers the moment it is hit.
            let hit = (before..*t).contains(&STRIKE_FALL_SECS);
            if hit && self.far.is_none_or(|(_, p)| p < *power) {
                self.far = Some((0.0, *power));
                self.far_rest = FAR_REST_SECS;
            }
            if *t > STRIKE_SECS {
                self.strike = None;
            }
        }
        if let Some(t) = self.eruption {
            if STRIKES.iter().any(|s| (t - dt..t).contains(s)) {
                self.strike = Some((0.0, 1.0));
            }
            return;
        }
        let rise = self.energy - self.past_energy(4.0, 1.0);
        if self.far_rest <= 0.0 && self.loud > 0.5 && (rise > 0.18 || drop_now) {
            self.strike = Some((0.0, 0.65));
            self.far_rest = FAR_REST_SECS;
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
        // The sky has to be free for the eruption.
        let free = self.eruption.is_none() && self.until_eruption(input.position_secs).is_none_or(|t| t > DRAGON_VISIT_SECS);
        if due && free && self.energy > 0.5 {
            // Seeking past several cues still gives a single visit.
            self.dragon_cues.retain(|&c| c > progress);
            self.dragon = Some((DragonAct::FlyBy, 0.0));
        }
    }
}

fn eruption_envelope(t: f32) -> f32 {
    smoothstep(0.0, 0.18, t) * (1.0 - smoothstep(5.5, ERUPTION_SECS, t))
}

/// The big eruption sags after the first burst and flares up again under the second lightning.
fn far_envelope(t: f32, big: bool) -> f32 {
    if !big {
        return smoothstep(0.0, 0.25, t) * (1.0 - smoothstep(1.8, FAR_BURST_SECS, t));
    }
    let again = STRIKES[1] - STRIKES[0];
    let sag = 0.45 * smoothstep(2.4, again - 0.2, t) * (1.0 - smoothstep(again, again + 0.2, t));
    smoothstep(0.0, 0.25, t) * (1.0 - sag) * (1.0 - smoothstep(again + 1.6, FAR_ERUPTION_SECS, t))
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
    use audio_engine::{OfflineAnalyzer, SongLoudness};

    const SR: usize = 48_000;
    const FPS: usize = 60;

    /// Noise + kick "band" whose level follows `level(t)` in dB, run through the real analyzer.
    fn perform(secs: f32, level: impl Fn(f32) -> f32) -> Vec<(f32, Cues)> {
        perform_at(120.0, secs, level)
    }

    fn perform_at(bpm: f32, secs: f32, level: impl Fn(f32) -> f32) -> Vec<(f32, Cues)> {
        let mut noise = 0x1357_9bdfu32;
        let mut pcm = Vec::with_capacity((secs * SR as f32) as usize * 2);
        for i in 0..(secs * FPS as f32) as usize * (SR / FPS) {
            let t = i as f32 / SR as f32;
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
        let mut director = Director::new(5);
        director.follow(climax::plan(&SongLoudness::measure(&pcm, SR as u32), 0.0));
        play(&mut director, &pcm, 0.0, secs)
    }

    fn play(director: &mut Director, pcm: &[f32], from: f32, secs: f32) -> Vec<(f32, Cues)> {
        let mut analyzer = OfflineAnalyzer::new(SR as u32);
        let frames = pcm.as_chunks::<{ SR / FPS * 2 }>().0.iter().enumerate();
        frames
            .map(|(i, frame)| {
                let t = from + i as f32 / FPS as f32;
                let input = DirectorInput { dt: 1.0 / FPS as f32, snap: analyzer.feed(frame), position_secs: t, duration_secs: secs };
                (t, director.step(input))
            })
            .collect()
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
        assert!((hits[0] - 38.0).abs() < 0.2 || (hits[0] - 60.0).abs() < 0.2, "{hits:?}");
    }

    #[test]
    fn flat_songs_erupt_once_too() {
        for level in [-5.0, -24.0] {
            assert_eq!(eruptions(&perform(60.0, |_| level)).len(), 1);
        }
    }

    #[test]
    fn long_songs_with_two_big_drops_erupt_twice() {
        let run = perform(170.0, |t| if (60.0..80.0).contains(&t) || (120.0..150.0).contains(&t) { -3.0 } else { -20.0 });
        let hits = eruptions(&run);
        assert!(hits.len() == 2 && (hits[0] - 60.0).abs() < 0.2 && (hits[1] - 120.0).abs() < 0.2, "{hits:?}");
        let omen = |t: f32| run[(t * FPS as f32) as usize].1.omen;
        assert!(omen(50.0) == 0.0 && omen(59.5) > 0.6 && omen(61.0) == 0.0);
    }

    #[test]
    fn eruptions_follow_the_position_and_not_the_level() {
        let loud = vec![0.6; SR * 2 * 20];
        let plan = Climax { times: vec![30.0], loud_db: -6.0 };
        // Loud, but the song is still being measured.
        let mut d = Director::new(5);
        assert!(eruptions(&play(&mut d, &loud, 20.0, 200.0)).is_empty());
        // Seeking over the moment is not reaching it, playing into it is.
        d.follow(plan);
        assert!(eruptions(&play(&mut d, &loud, 45.0, 200.0)).is_empty());
        assert_eq!(eruptions(&play(&mut d, &loud, 20.0, 200.0)).len(), 1);
        // No measurement at all: once, at a likely position.
        let mut d = Director::new(5);
        d.improvise(200.0);
        assert!(eruptions(&play(&mut d, &loud, 90.0, 200.0)).is_empty());
        let hits = eruptions(&play(&mut d, &loud, 110.0, 200.0));
        assert!(hits.len() == 1 && (124.0..128.1).contains(&hits[0]), "{hits:?}");
    }

    #[test]
    fn small_veins_are_black_when_quiet_and_scale_with_the_volume() {
        let run = perform(50.0, |t| match t {
            t if t < 12.0 => -60.0,
            t if t < 22.0 => -28.0,
            t if t < 32.0 => -12.0,
            _ => -4.0,
        });
        let at = |s: f32| run[(s * FPS as f32) as usize].1.volume;
        assert_eq!((at(10.0), at(20.0)), (0.0, 0.0));
        assert!((0.3..0.6).contains(&at(31.0)), "medium: {}", at(31.0));
        assert!(at(45.0) > 0.85, "loud: {}", at(45.0));
    }

    #[test]
    fn loudness_opens_the_scene_up() {
        let run = perform(40.0, |t| if t < 20.0 { -26.0 } else { -4.0 });
        let at = |s: f32| run[(s * FPS as f32) as usize].1.loud;
        assert!(at(15.0) < 0.1, "quiet: {}", at(15.0));
        assert!(at(25.0) > 0.9, "loud: {}", at(25.0));
    }

    #[test]
    fn lava_runs_down_with_the_volume_and_leaves_quiet_parts_dry() {
        let run = perform(50.0, |t| match t {
            t if t < 15.0 => -30.0,
            t if t < 30.0 => -15.0,
            t if t < 40.0 => -4.0,
            _ => -32.0,
        });
        let at = |s: f32| run[(s * FPS as f32) as usize].1.lava;
        assert!(at(14.0) < 0.01 && at(49.0) < 0.02, "quiet: {} {}", at(14.0), at(49.0));
        assert!((0.25..0.85).contains(&at(29.0)), "medium: {}", at(29.0));
        assert!(at(39.0) > 0.95, "loud: {}", at(39.0));
    }

    #[test]
    fn small_volcano_bursts_on_loud_parts_and_with_the_eruption() {
        let peak = |run: &[(f32, Cues)], a: f32, b: f32| {
            run.iter().filter(|(t, _)| (a..b).contains(t)).map(|(_, c)| c.far_burst).fold(0.0, f32::max)
        };
        let run = perform(60.0, |t| if t < 38.0 { -26.0 } else { -2.0 });
        let boom = eruptions(&run)[0];
        assert_eq!(peak(&run, 0.0, 37.0), 0.0);
        assert!(peak(&run, boom, boom + 3.0) > 0.99);
        // Its own eruption: lightning first, then the mountain, and it burns nearly as long.
        let first = |f: &dyn Fn(&Cues) -> bool| run.iter().find(|(t, c)| *t >= boom && f(c)).map(|(t, _)| t - boom).unwrap();
        let struck = first(&|c| c.strike.is_some());
        let burst = first(&|c| c.far_eruption.is_some());
        assert!((struck - STRIKES[0]).abs() < 0.05 && (burst - struck - STRIKE_FALL_SECS).abs() < 0.05, "{struck} {burst}");
        let burning = run.iter().filter(|(_, c)| c.far_eruption.is_some() && c.far_burst > 0.3).count() as f32 / FPS as f32;
        assert!((6.0..9.0).contains(&burning), "{burning} s");
    }

    #[test]
    fn golem_needs_a_big_swell_and_dragon_skips_quiet_parts() {
        let quiet = perform(90.0, |t| if t < 60.0 { -28.0 } else { -3.0 });
        assert!(quiet.iter().filter(|(t, _)| *t < 60.0).all(|(_, c)| c.golem.is_none() && c.dragon.is_none()));

        let swell = perform(40.0, |t| if t < 18.0 { -26.0 } else { (-26.0 + (t - 18.0) * 8.0).min(-3.0) });
        let first = swell.iter().find(|(_, c)| c.golem.is_some()).map(|(t, _)| *t);
        assert!(first.is_some_and(|t| (18.5..23.0).contains(&t)), "{first:?}");
        assert!(swell.iter().any(|(_, c)| c.dragon.is_some()));
    }

    /// `STAGE_TRACE=song.wav cargo test trace_song -- --nocapture` prints what the stage makes of it.
    #[test]
    fn trace_song() {
        let Some(path) = std::env::var_os("STAGE_TRACE") else { return };
        let raw = std::fs::read(path).unwrap();
        let pcm: Vec<f32> = raw[44..].as_chunks::<2>().0.iter().map(|b| f32::from(i16::from_le_bytes(*b)) / 32768.0).collect();
        let plan = climax::plan(&SongLoudness::measure(&pcm, SR as u32), 0.0);
        eprintln!("{plan:?}");
        let mut d = Director::new(5);
        d.follow(plan);
        for (t, c) in play(&mut d, &pcm, 0.0, pcm.len() as f32 / 2.0 / SR as f32).iter().step_by(FPS) {
            eprintln!("{t:4.0}s E={:.2} slow={:.2} loud={:.2} vol={:.2} bpm={:.0} omen={:.1} golem={:?} dragon={:?} erupt={:?}", c.energy, c.energy_slow, c.loud, c.volume, c.bpm, c.omen, c.golem.map(|g| g as i32), c.dragon.map(|g| g.1 as i32), c.eruption.map(|g| g as i32));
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
    fn erupts_on_the_drop_at_the_end_of_a_riser() {
        // 4 s riser, 0.3 s of silence, then the hit at 30 s.
        let run = perform(60.0, |t| match t {
            t if t < 25.7 => -27.0,
            t if t < 29.7 => -27.0 + (t - 25.7) * 4.6,
            t if t < 30.0 => -80.0,
            _ => -1.0,
        });
        let hits = eruptions(&run);
        assert!(hits.len() == 1 && (29.9..30.3).contains(&hits[0]), "{hits:?}");
    }
}
