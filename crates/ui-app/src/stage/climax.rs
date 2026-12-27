//! Finds the one or two moments of a song that deserve a volcanic eruption.
//!
//! Works on the loudness curve of the *whole* song, known in advance, so the choice is "the hardest
//! drop of this song" and not "it happens to be loud right now".

use audio_engine::SongLoudness;

use super::director::smoothstep;

/// What the eruption is judged by: how the next seconds compare with the ones before.
const LOOK_AHEAD: f32 = 8.0;
const LOOK_BACK: f32 = 7.0;
/// A real climax also stays loud for a while.
const LOOK_FAR: f32 = 22.0;
/// Leave time to settle in at the start and to burn out before the end.
const INTRO_SECS: f32 = 20.0;
const OUTRO_SECS: f32 = 16.0;
/// A second eruption needs a long song, a long rest and a moment nearly as good as the best one.
const ENCORE_MIN_SONG: f32 = 140.0;
const ENCORE_MIN_REST: f32 = 40.0;
const ENCORE_MIN_FORCE: f32 = 0.85;

#[derive(Debug, Clone, PartialEq)]
pub struct Climax {
    /// Song positions in seconds, ascending: always one, sometimes two.
    pub times: Vec<f32>,
    /// Loudness of the song's loud parts in dBFS.
    pub loud_db: f32,
}

#[derive(Clone, Copy)]
struct Moment {
    at: f32,
    /// How hard it hits, and that plus how well it sits in the song.
    force: f32,
    score: f32,
    /// How loud the following seconds are within this song's range, `0.0..=1.0`.
    level: f32,
    /// How much louder they are than the seconds before, in dB.
    rise: f32,
}

/// Running sums of power, so the mean over any window costs two lookups.
pub struct Curve {
    hop: f32,
    sum: Vec<f64>,
}

impl Curve {
    pub fn new(song: &SongLoudness) -> Self {
        let mut sum = Vec::with_capacity(song.db.len() + 1);
        let mut acc = 0.0;
        sum.push(acc);
        for d in &song.db {
            acc += 10f64.powf(f64::from(*d) / 10.0);
            sum.push(acc);
        }
        Self { hop: song.hop_secs, sum }
    }

    /// Mean loudness in dB. Below -50 dB everything counts as the same silence.
    pub fn db(&self, from: f32, to: f32) -> f32 {
        let at = |t: f32| ((t / self.hop).round().max(0.0) as usize).min(self.sum.len() - 1);
        let (a, b) = (at(from), at(to));
        if b <= a {
            return -50.0;
        }
        (10.0 * ((self.sum[b] - self.sum[a]) / (b - a) as f64).max(1e-5).log10()) as f32
    }
}

/// Picks the eruption moments at or after `from`. Even a perfectly flat song gets one.
pub fn plan(song: &SongLoudness, from: f32) -> Climax {
    let secs = song.duration_secs();
    let curve = Curve::new(song);
    let mut levels: Vec<f32> = (0..secs as usize).map(|s| curve.db(s as f32, s as f32 + 1.0)).collect();
    levels.sort_by(f32::total_cmp);
    let pick = |p: usize| levels.get(levels.len().saturating_sub(1) * p / 100).copied().unwrap_or(-50.0);
    let (soft, loud) = (pick(10), pick(95));
    // Heavily compressed songs only span a few dB; don't mistake their wobble for drama.
    let span = (loud - soft).max(7.0);

    let lo = INTRO_SECS.min(secs * 0.2).max(from);
    let hi = (secs - OUTRO_SECS).max(secs * 0.6).max(lo);
    let moments: Vec<Moment> = (0..=((hi - lo) / 0.1) as usize)
        .map(|i| {
            let at = lo + i as f32 * 0.1;
            let after = curve.db(at, (at + LOOK_AHEAD).min(secs));
            let rise = after - curve.db((at - LOOK_BACK).max(0.0), at - 0.3);
            let attack = curve.db(at, at + 1.0) - curve.db(at - 1.0, at);
            let level_of = |db: f32| (1.0 - (loud - db) / span).clamp(0.0, 1.15);
            let level = level_of(after);
            let lasting = level_of(curve.db(at, (at + LOOK_FAR).min(secs)));
            // Songs save their best for later, and any band sounds huge right after its own intro.
            let progress = at / secs.max(1.0);
            let late = smoothstep(0.04, 0.55, progress) - 0.7 * smoothstep(0.78, 0.96, progress);
            let force = 0.9 * level + 0.5 * lasting + 0.45 * (rise / 12.0).clamp(0.0, 1.0) + 0.25 * (attack / 9.0).clamp(0.0, 1.0);
            let score = force + 0.38 * late;
            Moment { at, score, force, level, rise }
        })
        .collect();

    let best = |ok: &dyn Fn(&Moment) -> bool| moments.iter().filter(|m| ok(m)).copied().max_by(|a, b| a.score.total_cmp(&b.score));
    let Some(first) = best(&|_| true) else { return Climax { times: vec![lo], loud_db: loud } };
    let mut times = vec![snap_to_hit(&curve, first.at, lo, hi)];
    if secs >= ENCORE_MIN_SONG {
        let rest = ENCORE_MIN_REST.max(secs * 0.22);
        let encore = best(&|m| (m.at - first.at).abs() >= rest && m.level > 0.80 && m.rise > 2.0);
        if let Some(second) = encore.filter(|m| m.force >= ENCORE_MIN_FORCE * first.force) {
            times.push(snap_to_hit(&curve, second.at, lo, hi));
            times.sort_by(f32::total_cmp);
        }
    }
    Climax { times, loud_db: loud }
}

/// Moves a moment onto the hit itself: the steepest jump in loudness close by.
fn snap_to_hit(curve: &Curve, at: f32, lo: f32, hi: f32) -> f32 {
    (-16..=16)
        .map(|i| (at + i as f32 * 0.05).clamp(lo, hi))
        .max_by(|&a, &b| {
            let jump = |t: f32| curve.db(t, t + 0.15) - curve.db(t - 0.15, t) - 0.8 * (t - at).abs();
            jump(a).total_cmp(&jump(b))
        })
        .unwrap_or(at)
}

/// Used when the song could not be measured: past the middle, where most songs peak.
pub fn guess(duration_secs: f32) -> f32 {
    duration_secs * 0.62
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Loudness curve from `(until second, dB)` sections, with a drum-like wobble on top.
    fn song(parts: &[(f32, f32)]) -> SongLoudness {
        let end = parts.last().unwrap().0;
        let db = (0..(end / 0.05) as usize)
            .map(|i| {
                let t = i as f32 * 0.05;
                let level = parts.iter().find(|p| t < p.0).unwrap().1;
                level + if i % 10 == 0 { 2.0 } else { -1.0 }
            })
            .collect();
        SongLoudness { hop_secs: 0.05, db }
    }

    #[test]
    fn picks_the_hardest_drop_and_not_the_first_loud_part() {
        let c = plan(&song(&[(20.0, -22.0), (45.0, -10.0), (70.0, -18.0), (90.0, -30.0), (130.0, -6.0)]), 0.0);
        assert_eq!(c.times.len(), 1, "{c:?}");
        assert!((c.times[0] - 90.0).abs() < 0.11, "{c:?}");
        assert!((c.loud_db + 6.0).abs() < 1.0);
    }

    #[test]
    fn every_song_gets_exactly_one_or_two() {
        let mut rnd = 0u32;
        for n in 0..200 {
            let mut parts = vec![];
            let mut t = 0.0;
            for _ in 0..3 + n % 9 {
                rnd += 1;
                t += 4.0 + 50.0 * super::super::director::hash01(rnd);
                parts.push((t, -34.0 + 30.0 * super::super::director::hash01(rnd ^ 0xABCD)));
            }
            let c = plan(&song(&parts), 0.0);
            assert!((1..=2).contains(&c.times.len()));
            assert!(c.times.iter().all(|x| *x > 0.0 && *x < t - 5.0), "{c:?} in {t} s");
            assert!(c.times.windows(2).all(|w| w[1] - w[0] >= 40.0), "{c:?}");
        }
    }

    #[test]
    fn flat_songs_still_erupt_once() {
        for level in [-5.0, -24.0] {
            let c = plan(&song(&[(200.0, level)]), 0.0);
            assert_eq!(c.times.len(), 1);
            assert!((60.0..190.0).contains(&c.times[0]), "{c:?}");
        }
    }

    #[test]
    fn two_equal_drops_far_apart_both_count() {
        let c = plan(&song(&[(40.0, -20.0), (70.0, -7.0), (110.0, -22.0), (150.0, -6.5), (180.0, -20.0)]), 0.0);
        assert_eq!(c.times.len(), 2, "{c:?}");
        assert!((c.times[0] - 40.0).abs() < 0.11 && (c.times[1] - 110.0).abs() < 0.11, "{c:?}");
    }

    #[test]
    fn lands_on_the_hit_after_a_breath_and_respects_the_start() {
        let s = song(&[(80.0, -20.0), (99.6, -12.0), (100.0, -60.0), (130.0, -5.0), (136.0, -20.0)]);
        assert!((plan(&s, 0.0).times[0] - 100.0).abs() < 0.11);
        assert!(plan(&s, 110.0).times[0] >= 110.0);
        // Nothing to go by is no reason to crash.
        assert_eq!(plan(&SongLoudness { hop_secs: 0.05, db: vec![] }, 0.0).times.len(), 1);
    }
}
