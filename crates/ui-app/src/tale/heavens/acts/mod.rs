//! The scenes of the star story.

mod canal;
mod court;
mod fall;
mod hole;
mod hunter;
mod planting;
mod ride;
mod snow;
mod storm;
mod whirl;
mod willow;

use egui::Vec2;

use super::pen::Pen;
use super::spirits::Spirit;
use super::World;
use crate::tale::script::{Chapter, Mood, Part};
use crate::tale::Tick;

pub trait Act: Send {
    fn step(&mut self, w: &mut World, t: &Tick);
    fn draw(&mut self, w: &World, pen: &mut Pen);
    /// What the picture is about; here the next print begins.
    fn middle(&self, w: &World) -> Vec2;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Fall,
    Snow,
    Willow,
    Court,
    Canal,
    Ride,
    Storm,
    Whirl,
    Hunter,
    Hole,
    Planting,
}

impl Kind {
    /// Who is met in this act.
    pub fn spirit(self) -> Option<Spirit> {
        match self {
            Kind::Fall => Some(Spirit::Fox),
            Kind::Snow => Some(Spirit::Deer),
            Kind::Willow => Some(Spirit::Koi),
            Kind::Court => Some(Spirit::Owl),
            Kind::Canal => Some(Spirit::Whale),
            Kind::Ride => Some(Spirit::Horse),
            Kind::Storm => Some(Spirit::Dragon),
            Kind::Hunter => Some(Spirit::Hunter),
            Kind::Whirl | Kind::Hole | Kind::Planting => None,
        }
    }
}

pub fn pool(ch: &Chapter) -> &'static [Kind] {
    match (ch.part, ch.mood) {
        (Part::Departure, _) => &[Kind::Fall],
        (Part::Climax, _) => &[Kind::Hunter, Kind::Hole],
        (Part::Arrival, _) => &[Kind::Planting],
        (_, Mood::Calm) => &[Kind::Snow, Kind::Willow, Kind::Court],
        (_, Mood::Flow) => &[Kind::Canal, Kind::Ride, Kind::Whirl, Kind::Court],
        (_, Mood::Wild) => &[Kind::Storm, Kind::Whirl, Kind::Ride],
    }
}

pub fn begin(kind: Kind, w: &mut World, t: &Tick) -> Box<dyn Act> {
    #[cfg(feature = "workbench")]
    if let Some(table) = super::bench::Table::new(w) {
        return Box::new(table);
    }
    match kind {
        Kind::Fall => Box::new(fall::Fall::new(w, t)),
        Kind::Snow => Box::new(snow::Snow::new(w, t)),
        Kind::Willow => Box::new(willow::Willow::new(w, t)),
        Kind::Court => Box::new(court::Court::new(w, t)),
        Kind::Canal => Box::new(canal::Canal::new(w, t)),
        Kind::Ride => Box::new(ride::Ride::new(w, t)),
        Kind::Storm => Box::new(storm::Storm::new(w, t)),
        Kind::Whirl => Box::new(whirl::Whirl::new(w, t)),
        Kind::Hunter => Box::new(hunter::Hunter::new(w, t)),
        Kind::Hole => Box::new(hole::Hole::new(w, t)),
        Kind::Planting => Box::new(planting::Planting::new(w, t)),
    }
}

#[cfg(test)]
pub mod tests {
    use egui::vec2;

    use super::*;
    use crate::progress_bar::audio::BarAudio;
    use crate::progress_bar::scene::rng::Rng;
    use crate::tale::heavens::pen::{Mark, Part as Piece, Sheet, TALL};
    use crate::tale::{Frame, DT};

    const ALL: [Kind; 11] = [
        Kind::Fall,
        Kind::Snow,
        Kind::Willow,
        Kind::Court,
        Kind::Canal,
        Kind::Ride,
        Kind::Storm,
        Kind::Whirl,
        Kind::Hunter,
        Kind::Hole,
        Kind::Planting,
    ];

    /// A loud song with a beat, or complete silence.
    fn sound(rng: &mut Rng, i: usize, loud: f32) -> BarAudio {
        let mut a = BarAudio::default();
        if loud == 0.0 {
            return a;
        }
        let hit = i.is_multiple_of(28);
        a.rms = loud * rng.range(0.6, 1.0);
        a.bass = loud * rng.unit();
        a.mid = loud * rng.unit();
        a.high = loud * rng.unit();
        a.heat = loud;
        a.loud = loud;
        a.pulse = if hit { 1.0 } else { 0.3 };
        a.beat = hit;
        a.kick = hit;
        a.snare = i % 56 == 28;
        a.drop = if i % 400 == 399 { loud } else { 0.0 };
        a.bands = std::array::from_fn(|_| loud * rng.unit());
        a
    }

    /// The graphics card can print all of it, and the parts cover the lists without a gap.
    pub fn check(sheet: &Sheet, what: &str) {
        let fine = |v: &[[f32; 4]]| v.as_flattened().iter().all(|x| x.is_finite());
        assert!(sheet.marks.iter().all(|Mark(m)| fine(m)), "{what}: a mark is not finite");
        assert!(sheet.corners.iter().all(|c| c.at.iter().chain(&c.color).all(|x| x.is_finite())), "{what}: a corner is not finite");
        assert!(sheet.lands.iter().all(|l| fine(&l.knobs)), "{what}: a land is not finite");
        assert!(sheet.marks.len() <= 65536, "{what}: {} marks", sheet.marks.len());
        assert!(!sheet.lands.is_empty(), "{what}: nothing to stand on");
        let (mut marks, mut corners) = (0, 0);
        for b in &sheet.batches {
            assert!(b.eye.at.is_finite() && b.eye.zoom > 0.0 && b.eye.roll.is_finite(), "{what}: {:?}", b.eye);
            match &b.part {
                Piece::Land(i) => assert!(*i < sheet.lands.len()),
                Piece::Marks(r) => {
                    assert_eq!(r.start, marks, "{what}");
                    marks = r.end;
                }
                Piece::Shapes(r) => {
                    assert!(r.start == corners && r.len() % 3 == 0, "{what}: {r:?}");
                    corners = r.end;
                }
            }
        }
        assert_eq!((marks, corners), (sheet.marks.len(), sheet.corners.len()), "{what}");
    }

    /// Plays one act in a chapter of `secs` seconds, beginning `late` seconds after its start.
    fn play(kind: Kind, view: Vec2, seed: f32, secs: f32, late: f32, loud: f32, every: usize) -> (World, Sheet, usize) {
        let mut rng = Rng::new(seed, 0x7E57);
        let mut w = World::new(Rng::new(seed, 1), seed, Frame::print(view));
        let part = match kind {
            Kind::Fall => Part::Departure,
            Kind::Hunter | Kind::Hole => Part::Climax,
            Kind::Planting => Part::Arrival,
            _ => Part::Middle,
        };
        let chapters = [Chapter { from: 30.0, to: 30.0 + secs, part, mood: Mood::Flow, peak: 30.0 + secs * 0.42 }];
        let mut audio = BarAudio::default();
        let mut pos = 30.0 + late;
        let mut act = begin(kind, &mut w, &Tick { dt: DT, audio: &audio, chapters: &chapters, index: 0, pos });
        let (mut sheet, mut most) = (Sheet::default(), 0);
        // A little longer than the chapter: it is still seen while the next one comes.
        for i in 0..((secs - late + 3.0) / DT) as usize {
            audio = sound(&mut rng, i, loud);
            let t = Tick { dt: DT, audio: &audio, chapters: &chapters, index: 0, pos };
            w.hear(&t);
            act.step(&mut w, &t);
            w.dust.step(DT, w.t);
            if i % every == 0 {
                let mut pen = Pen::new(sheet, w.w);
                act.draw(&w, &mut pen);
                sheet = pen.sheet;
                check(&sheet, &format!("{kind:?} {view} {secs} s, {pos} s"));
                most = most.max(sheet.marks.len());
                let mid = act.middle(&w);
                assert!(mid.is_finite(), "{kind:?}: {mid}");
            }
            pos += DT;
        }
        (w, sheet, most)
    }

    #[test]
    fn every_scene_plays_in_every_window_and_every_song() {
        std::thread::scope(|s| {
            for (i, kind) in ALL.into_iter().enumerate() {
                s.spawn(move || {
                    let seed = 0.07 + 0.08 * i as f32;
                    play(kind, vec2(1280.0, 760.0), seed, 23.0, 0.0, 0.8, 24);
                    play(kind, vec2(420.0, 900.0), seed + 0.01, 15.0, 0.0, 1.0, 40);
                    play(kind, vec2(3440.0, 900.0), seed + 0.02, 6.0, 0.0, 0.0, 40);
                    // Somebody skips into the middle and to the very end of it.
                    play(kind, vec2(1920.0, 1080.0), seed + 0.03, 25.0, 13.0, 0.5, 40);
                    play(kind, vec2(200.0, 200.0), seed + 0.04, 20.0, 19.5, 0.3, 30);
                });
            }
        });
    }

    #[test]
    fn whoever_is_met_stays_in_the_sky() {
        std::thread::scope(|s| {
            for kind in ALL {
                let Some(who) = kind.spirit() else { continue };
                s.spawn(move || {
                    for (loud, secs) in [(0.0, 23.0), (0.9, 23.0), (0.6, 15.0)] {
                        let (w, ..) = play(kind, vec2(1280.0, 760.0), 0.37, secs, 0.0, loud, 5000);
                        assert_eq!(w.met.iter().map(|m| m.who).collect::<Vec<_>>(), [who], "{kind:?} at {loud} in {secs} s");
                    }
                });
            }
        });
    }

    #[test]
    fn the_world_moves_with_the_music() {
        let still = play(Kind::Whirl, vec2(1280.0, 760.0), 0.6, 20.0, 0.0, 0.0, 5000).0;
        let loud = play(Kind::Whirl, vec2(1280.0, 760.0), 0.6, 20.0, 0.0, 1.0, 5000).0;
        assert!(loud.level > 0.5 && still.level < 0.01 && loud.dust.motes.len() > still.dust.motes.len() + 20);
    }

    /// `cargo test --release -p ui-app what_a_picture_costs -- --ignored --nocapture`
    #[test]
    #[ignore = "measures, checks nothing"]
    fn what_a_picture_costs() {
        for kind in ALL {
            let mut w = World::new(Rng::new(0.3, 1), 0.3, Frame::print(vec2(1920.0, 1080.0)));
            let chapters = [Chapter { from: 0.0, to: 23.0, part: Part::Middle, mood: Mood::Flow, peak: 10.0 }];
            let mut audio = BarAudio::default();
            let mut act = begin(kind, &mut w, &Tick { dt: DT, audio: &audio, chapters: &chapters, index: 0, pos: 0.0 });
            let mut rng = Rng::new(0.4, 2);
            let mut sheet = Sheet::default();
            let (mut steps, mut draws, mut worst, mut marks, mut corners, mut parts) = (0.0, 0.0, 0.0f64, 0, 0, 0);
            let n = (23.0 / DT) as usize;
            for i in 0..n {
                audio = sound(&mut rng, i, 0.8);
                let t = Tick { dt: DT, audio: &audio, chapters: &chapters, index: 0, pos: i as f32 * DT };
                let t0 = std::time::Instant::now();
                w.hear(&t);
                act.step(&mut w, &t);
                w.dust.step(DT, w.t);
                let t1 = std::time::Instant::now();
                let mut pen = Pen::new(sheet, w.w);
                act.draw(&w, &mut pen);
                sheet = pen.sheet;
                let (step, draw) = ((t1 - t0).as_secs_f64() * 1e3, t1.elapsed().as_secs_f64() * 1e3);
                steps += step;
                draws += draw;
                worst = worst.max(step + draw);
                marks = marks.max(sheet.marks.len());
                corners = corners.max(sheet.corners.len());
                parts = parts.max(sheet.batches.len());
            }
            let n = n as f64;
            println!("{kind:<9?} step {:.3} ms, draw {:.3} ms, worst {worst:.2} ms; most {marks} marks, {corners} corners, {parts} parts, {TALL}", steps / n, draws / n);
        }
        let t0 = std::time::Instant::now();
        let press = crate::tale::heavens::press::Press::new(0.4);
        println!("plates: {:.1} ms, {} kB", t0.elapsed().as_secs_f64() * 1e3, press.px.len() * std::mem::size_of_val(&press.px[0]) / 1024);
    }
}
