//! Cuts a song into the chapters of a story, from the loudness of the whole song.

use audio_engine::SongLoudness;

use crate::progress_bar::scene::rng::Rng;
use crate::stage::climax::{self, Curve};

/// What a part of the song feels like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Calm,
    Flow,
    Wild,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Departure,
    Middle,
    /// The biggest moment of the song is in here, at [`Chapter::peak`].
    Climax,
    Arrival,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chapter {
    /// Seconds of the song.
    pub from: f32,
    pub to: f32,
    pub part: Part,
    pub mood: Mood,
    /// Second in which the biggest thing should happen.
    pub peak: f32,
}

impl Chapter {
    pub fn len(&self) -> f32 {
        self.to - self.from
    }
}

/// Shortest and longest chapter in seconds.
const SHORT: f32 = 15.0;
const LONG: f32 = 32.0;
/// Usual length of a chapter.
const USUAL: f32 = 23.0;
/// How long the climax may build up before it hits, and how long it takes to see what it did.
const LEAD: f32 = 9.0;
const AFTER: f32 = 13.0;
/// Length that is assumed for endless streams.
const ENDLESS: f32 = 3600.0;

/// How much the song changes at a moment.
fn change(curve: &Curve, t: f32) -> f32 {
    let step = |w: f32| (curve.db(t, t + w) - curve.db((t - w).max(0.0), t)).abs();
    step(8.0) + 0.5 * step(3.0)
}

/// The best moment to cut between two times; even a flat song gets one.
fn best_cut(curve: &Curve, lo: f32, hi: f32) -> f32 {
    let mid = (lo + hi) * 0.5;
    let half = ((hi - lo) * 0.5).max(0.1);
    (0..=((hi - lo) / 0.25).max(0.0) as usize)
        .map(|i| lo + i as f32 * 0.25)
        .max_by(|&a, &b| {
            let score = |t: f32| change(curve, t) - 0.4 * (t - mid).abs() / half;
            score(a).total_cmp(&score(b))
        })
        .unwrap_or(mid)
}

/// Plans the chapters of a measured song.
pub fn plan(song: &SongLoudness) -> Vec<Chapter> {
    let secs = song.duration_secs();
    if secs < 24.0 {
        return guess(secs, 0.5);
    }
    let curve = Curve::new(song);
    let short = SHORT.min(secs * 0.17);
    let peaks = climax::plan(song, 0.0).times;

    let mut cuts = vec![0.0, secs];
    // The boss needs a run-up, so its chapter starts a little before the hit.
    let mut bosses: Vec<(f32, f32)> = Vec::new();
    let lead = LEAD.min(secs * 0.07);
    for &peak in &peaks {
        let from = (peak - lead).max(short);
        if from + lead + 6.0 < secs - short && bosses.iter().all(|b| from > b.1 + 20.0 || b.1 > from + 20.0) {
            cuts.push(from);
            bosses.push((from, peak));
        }
    }
    let free = |t: f32, cuts: &[f32], gap: f32| {
        cuts.iter().all(|c| (c - t).abs() >= gap) && bosses.iter().all(|b| t < b.0 || t > b.1 + gap.min(12.0))
    };
    // Some songs save their best for the very end: then coming home is the big moment.
    let finale = peaks.iter().copied().find(|p| *p > secs * 0.6 && bosses.iter().all(|b| b.1 != *p && b.1 + 20.0 < *p));
    if let Some(p) = finale {
        cuts.push((p - lead).min(secs - short));
    }
    // Home is left and reached at a moment the song offers for it.
    let ways = [(short, (secs * 0.2).clamp(short, 30.0)), ((secs * 0.8).max(secs - 34.0), secs - short)];
    for (lo, hi) in ways.into_iter().take(if finale.is_some() { 1 } else { 2 }) {
        let t = best_cut(&curve, lo, hi);
        if free(t, &cuts, short * 0.8) {
            cuts.push(t);
        }
    }
    // A late fight still leaves time to come home.
    if bosses.iter().any(|b| cuts.iter().all(|c| *c <= b.0 || *c >= secs)) {
        cuts.push(secs - short);
    }
    let wanted = ((secs / USUAL).round() as usize).clamp(3, 18);
    let mut moments: Vec<(f32, f32)> = (0..(secs / 0.25) as usize)
        .map(|i| i as f32 * 0.25)
        .map(|t| (change(&curve, t), t))
        .collect();
    moments.sort_by(|a, b| b.0.total_cmp(&a.0));
    for &(force, t) in &moments {
        if cuts.len() > wanted || force < 1.2 {
            break;
        }
        if free(t, &cuts, short) {
            cuts.push(t);
        }
    }
    // Nothing may go on forever.
    cuts.sort_by(f32::total_cmp);
    let mut i = 0;
    while i + 1 < cuts.len() {
        let (a, b) = (cuts[i], cuts[i + 1]);
        let boss = bosses.iter().find(|p| (p.0 - a).abs() < 0.01);
        let lo = boss.map_or(a + short, |p| p.1 + AFTER);
        let hi = (b - short).min(a + LONG);
        if b - a > LONG && lo <= hi {
            cuts.insert(i + 1, best_cut(&curve, lo, hi));
        } else {
            i += 1;
        }
    }

    let level: Vec<f32> = cuts.windows(2).map(|c| curve.db(c[0], c[1])).collect();
    let mut order: Vec<usize> = (0..level.len()).collect();
    order.sort_by(|&a, &b| level[a].total_cmp(&level[b]));
    let (soft, loud) = (level[order[0]], level[order[order.len() - 1]]);
    let span = (loud - soft).max(5.0);
    let last = level.len() - 1;
    level
        .iter()
        .enumerate()
        .map(|(i, db)| {
            let (from, to) = (cuts[i], cuts[i + 1]);
            // Where the part stands within this song: squashed pop songs only move by a few dB.
            let rank = order.iter().position(|o| *o == i).unwrap_or(0) as f32 / last.max(1) as f32;
            let heat = 0.5 * rank + 0.5 * (1.0 - (loud - db) / span).clamp(0.0, 1.0);
            let boss = bosses.iter().find(|p| (p.0 - from).abs() < 0.01);
            let part = match i {
                0 => Part::Departure,
                _ if i == last => Part::Arrival,
                _ if boss.is_some() => Part::Climax,
                _ => Part::Middle,
            };
            let mood = match heat {
                _ if part == Part::Climax => Mood::Wild,
                h if h < 0.38 => Mood::Calm,
                h if h < 0.70 => Mood::Flow,
                _ => Mood::Wild,
            };
            let big = boss.map(|p| p.1).or(finale.filter(|p| part == Part::Arrival && *p > from && *p < to));
            let peak = big.unwrap_or_else(|| best_cut(&curve, from + (to - from) * 0.35, from + (to - from) * 0.8));
            Chapter { from, to, part, mood, peak }
        })
        .collect()
}

/// Chapters for a song nobody has measured (yet): only its length is known.
pub fn guess(secs: f32, seed: f32) -> Vec<Chapter> {
    let secs = if secs.is_finite() && secs > 6.0 { secs.min(4.0 * ENDLESS) } else { ENDLESS };
    let mut rng = Rng::new(seed, 0x5C21);
    let count = ((secs / USUAL).round() as usize).max(3);
    let mut cuts = vec![0.0f32];
    for i in 1..count {
        let step = secs / count as f32;
        cuts.push(step * (i as f32 + 0.22 * rng.signed()));
    }
    cuts.push(secs);
    let top = climax::guess(secs);
    let boss = cuts.windows(2).position(|c| (c[0]..c[1]).contains(&top)).unwrap_or(1).clamp(1, count - 2);
    let moods = [Mood::Calm, Mood::Flow, Mood::Wild];
    let mut last = rng.below(3);
    (0..count)
        .map(|i| {
            let (from, to) = (cuts[i], cuts[i + 1]);
            // Never the same mood twice in a row.
            last = (last + 1 + rng.below(2)) % 3;
            let (part, mood) = match i {
                0 => (Part::Departure, Mood::Calm),
                _ if i == count - 1 => (Part::Arrival, Mood::Flow),
                _ if i == boss => (Part::Climax, Mood::Wild),
                _ => (Part::Middle, moods[last]),
            };
            Chapter { from, to, part, mood, peak: from + (to - from) * 0.4 }
        })
        .collect()
}

/// The scenes of a story, one for every chapter, and which of them is on stage.
pub struct Cast<K> {
    pub scenes: Vec<K>,
    /// The scene on stage and the part of the song it was made for.
    pub now: K,
    part: Part,
    index: Option<usize>,
}

impl<K: Copy + PartialEq + 'static> Cast<K> {
    /// Chooses a scene for every chapter from the pool of its mood, never the same twice while
    /// there is a choice.
    pub fn new(chapters: &[Chapter], index: usize, rng: &mut Rng, pool: fn(&Chapter) -> &'static [K]) -> Self {
        Self::with(choose(chapters, rng, Vec::new(), Vec::new(), pool), chapters, index)
    }

    pub fn with(scenes: Vec<K>, chapters: &[Chapter], index: usize) -> Self {
        Self { now: scenes[index], part: chapters[index].part, index: Some(index), scenes }
    }

    /// The song has been measured in the meantime: other chapters. What is on stage goes on, unless
    /// the song has come to a part that must not be missed.
    pub fn replan(&mut self, chapters: &[Chapter], index: usize, pos: f32, rng: &mut Rng, pool: fn(&Chapter) -> &'static [K]) {
        let seen = self.scenes[..self.index.map_or(0, |i| i + 1)].to_vec();
        let mut scenes = seen.clone();
        scenes.resize(index, self.now);
        let ch = chapters[index];
        let missed = match ch.part {
            Part::Arrival => self.part != Part::Arrival,
            Part::Climax => self.part != Part::Climax && ch.peak - pos > 4.0,
            Part::Middle => self.part == Part::Departure,
            Part::Departure => false,
        };
        if !missed {
            scenes.push(self.now);
        }
        self.scenes = choose(chapters, rng, scenes, seen, pool);
        self.index = (!missed).then_some(index);
    }

    /// True when another scene has to begin; [`Cast::now`] is the new one then.
    pub fn turn(&mut self, chapters: &[Chapter], index: usize) -> bool {
        if self.index == Some(index) || index >= self.scenes.len() {
            return false;
        }
        *self = Self::with(std::mem::take(&mut self.scenes), chapters, index);
        true
    }
}

fn choose<K: Copy + PartialEq + 'static>(chapters: &[Chapter], rng: &mut Rng, mut scenes: Vec<K>, mut seen: Vec<K>, pool: fn(&Chapter) -> &'static [K]) -> Vec<K> {
    for ch in chapters.iter().skip(scenes.len()) {
        let pool = pool(ch);
        let last = scenes.last().copied();
        let count = |k: &K| if Some(*k) == last { usize::MAX } else { seen.iter().filter(|u| *u == k).count() };
        let least = pool.iter().map(count).min();
        let fresh: Vec<K> = pool.iter().copied().filter(|k| Some(count(k)) == least).collect();
        let kind = fresh[rng.below(fresh.len())];
        seen.push(kind);
        scenes.push(kind);
    }
    scenes
}

/// Index of the chapter playing at a moment.
pub fn at(chapters: &[Chapter], pos: f32) -> usize {
    chapters.iter().rposition(|c| pos >= c.from).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(parts: &[(f32, f32)]) -> SongLoudness {
        let end = parts.last().unwrap().0;
        let db = (0..(end / 0.05) as usize)
            .map(|i| {
                let t = i as f32 * 0.05;
                parts.iter().find(|p| t < p.0).unwrap().1 + if i % 10 == 0 { 2.0 } else { -1.0 }
            })
            .collect();
        SongLoudness { hop_secs: 0.05, db }
    }

    fn check(c: &[Chapter], secs: f32) {
        assert!(c.len() >= 3, "{c:?}");
        assert_eq!((c[0].from, c[0].part), (0.0, Part::Departure));
        assert!((c[c.len() - 1].to - secs).abs() < 0.1 && c[c.len() - 1].part == Part::Arrival);
        for w in c.windows(2) {
            assert_eq!(w[0].to, w[1].from);
        }
        for ch in c {
            assert!(ch.len() > 1.5 && ch.peak >= ch.from && ch.peak <= ch.to, "{ch:?}");
        }
    }

    #[test]
    fn chapters_follow_the_parts_of_the_song() {
        let c = plan(&song(&[(20.0, -26.0), (50.0, -14.0), (75.0, -8.0), (100.0, -24.0), (140.0, -7.0), (165.0, -26.0)]));
        check(&c, 165.0);
        let has_cut = |t: f32| c.iter().any(|ch| (ch.from - t).abs() < 2.0);
        assert!(has_cut(20.0) && has_cut(75.0), "{c:?}");
        let boss = c.iter().find(|ch| ch.part == Part::Climax).expect("a climax");
        assert!((boss.peak - 100.0).abs() < 0.2 && boss.from < 95.0, "{boss:?}");
        let quiet = c[at(&c, 85.0)];
        assert_eq!(quiet.mood, Mood::Calm, "{c:?}");
    }

    #[test]
    fn any_song_gives_a_complete_story() {
        let mut rng = Rng::new(0.3, 1);
        for n in 0..300 {
            let (mut parts, mut t) = (vec![], 0.0);
            for _ in 0..1 + n % 11 {
                t += rng.range(10.0, 60.0);
                parts.push((t, rng.range(-40.0, -4.0)));
            }
            let c = plan(&song(&parts));
            check(&c, song(&parts).duration_secs());
            // The biggest moment of the song is always the big moment of a scene.
            let best = climax::plan(&song(&parts), 0.0).times;
            assert!(t < 60.0 || c.iter().any(|ch| ch.part != Part::Middle && best.iter().any(|b| (b - ch.peak).abs() < 0.01)), "{t} {best:?} {c:?}");
            assert!(c.iter().all(|ch| ch.len() < LONG + SHORT), "{c:?}");
        }
        for secs in [0.0, f32::NAN, 7.0, 30.0, 95.0, 240.0, 5000.0] {
            let c = guess(secs, 0.7);
            check(&c, c[c.len() - 1].to);
            assert!(c.windows(2).skip(1).filter(|w| w[0].mood == w[1].mood).count() < c.len() / 2);
        }
    }

    /// Scenes as plain numbers: 0 leaves home, 9 comes home, 7 and 8 are bosses.
    fn pool(ch: &Chapter) -> &'static [u8] {
        match (ch.part, ch.mood) {
            (Part::Departure, _) => &[0],
            (Part::Arrival, _) => &[9],
            (Part::Climax, _) => &[7, 8],
            (_, Mood::Calm) => &[1, 2],
            (_, Mood::Flow) => &[2, 3, 4],
            (_, Mood::Wild) => &[4, 5, 6],
        }
    }

    #[test]
    fn no_scene_comes_twice_in_a_row() {
        let mut rng = Rng::new(0.4, 2);
        for n in 0..200 {
            let c = guess(60.0 + n as f32 * 3.0, n as f32 / 200.0);
            let cast = Cast::new(&c, 0, &mut rng, pool);
            assert_eq!((cast.scenes.len(), cast.scenes[0], cast.scenes[c.len() - 1]), (c.len(), 0, 9));
            assert!(cast.scenes.windows(2).all(|w| w[0] != w[1]), "{:?}", cast.scenes);
        }
    }

    #[test]
    fn a_better_plan_neither_breaks_a_scene_nor_loses_the_ending() {
        let mut rng = Rng::new(0.4, 3);
        for n in 0..400 {
            let secs = 90.0 + (n % 20) as f32 * 9.0;
            let (first, second) = (guess(secs, rng.unit()), guess(secs, rng.unit()));
            let pos = secs * rng.unit();
            let (old, new) = (at(&first, pos), at(&second, pos));
            let mut cast = Cast::new(&first, old, &mut rng, pool);
            let on_stage = cast.now;
            cast.replan(&second, new, pos, &mut rng, pool);
            assert_eq!(cast.scenes.len(), second.len());
            let changed = cast.turn(&second, new);
            assert_eq!(changed, cast.now != on_stage, "{on_stage} {:?}", cast.scenes);
            match second[new].part {
                Part::Arrival => assert_eq!(cast.now, 9),
                Part::Middle | Part::Climax if first[old].part == Part::Middle && second[new].part == Part::Middle => assert!(!changed),
                _ => {}
            }
            for i in new + 1..second.len() {
                assert!(cast.turn(&second, i));
                assert!(pool(&second[i]).contains(&cast.now));
            }
        }
    }

    #[test]
    fn a_squashed_song_still_has_ups_and_downs() {
        let c = plan(&song(&[(30.0, -9.0), (70.0, -7.5), (100.0, -9.5), (150.0, -7.0), (180.0, -8.5), (210.0, -7.0)]));
        let moods: std::collections::HashSet<_> = c.iter().map(|ch| format!("{:?}", ch.mood)).collect();
        assert_eq!(moods.len(), 3, "{c:?}");
    }
}
