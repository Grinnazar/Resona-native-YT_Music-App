//! The scenes of the neon story.

mod bath;
mod blocks;
mod canyon;
mod crossing;
mod deep;
mod koi;
mod speakers;
mod street;
mod swallows;
mod train;
mod wall;
pub mod weather;

use super::film::{Shot, Turn};
use super::model::{Set, Who};
use super::{Door, World};
use crate::tale::script::{Chapter, Mood, Part};
use crate::tale::Tick;

pub trait Act: Send {
    fn step(&mut self, w: &mut World, t: &Tick);
    fn draw(&mut self, w: &World, shot: &mut Shot);
    /// Where the camera may leave the scene.
    fn door(&self, _w: &World) -> Option<Door> {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The lights of the street come on.
    Street,
    /// The bath house with the glowing pool.
    Bath,
    /// The corridor of worn blocks.
    Blocks,
    /// The road between the loudspeakers.
    Speakers,
    /// The wall where the glass goes for a walk.
    Wall,
    /// The town dreams of the sea.
    Deep,
    /// The last train, and somebody asleep in it.
    Train,
    /// Umbrellas on the big crossing.
    Crossing,
    /// Between the towers.
    Canyon,
    /// The same place, when the current fails and comes back.
    Overload,
    /// Lasers and drones over the roofs.
    Show,
    /// Morning in the same street.
    Dawn,
}

impl Kind {
    pub fn sets(&self) -> &'static [Set] {
        match self {
            Kind::Street | Kind::Dawn => &[Set::Street],
            Kind::Bath => &[Set::Bath],
            Kind::Wall => &[Set::Wall],
            Kind::Crossing => &[Set::Crossing],
            Kind::Train => &[Set::Train],
            Kind::Deep | Kind::Canyon | Kind::Overload | Kind::Show => &[Set::Canyon],
            Kind::Blocks | Kind::Speakers => &[],
        }
    }

    pub fn cast(&self) -> &'static [Who] {
        match self {
            Kind::Street => &[Who::Cat, Who::Walker, Who::Drone],
            Kind::Dawn => &[Who::Cat, Who::Walker, Who::Swallow],
            Kind::Blocks | Kind::Bath | Kind::Wall => &[Who::Cat],
            Kind::Speakers => &[Who::Cat, Who::Speaker],
            Kind::Canyon | Kind::Show => &[Who::Cat, Who::Car, Who::Cab, Who::Van],
            Kind::Deep => &[Who::Jelly, Who::Manta],
            Kind::Train => &[Who::Cat, Who::Strap, Who::Can],
            Kind::Crossing => &[Who::Cat, Who::Walker, Who::Car, Who::Cab, Who::Van],
            Kind::Overload => &[Who::Cat, Who::Car, Who::Cab, Who::Van, Who::Whale],
        }
    }

    /// Is there water on the ground to fall into?
    fn wet(self) -> bool {
        matches!(self, Kind::Street | Kind::Wall | Kind::Crossing)
    }
}

pub fn pool(ch: &Chapter) -> &'static [Kind] {
    match (ch.part, ch.mood) {
        (Part::Departure, _) => &[Kind::Street],
        (Part::Arrival, _) => &[Kind::Dawn],
        (Part::Climax, _) => &[Kind::Overload, Kind::Show, Kind::Crossing],
        (_, Mood::Calm) => &[Kind::Bath, Kind::Wall, Kind::Train, Kind::Deep],
        (_, Mood::Flow) => &[Kind::Crossing, Kind::Wall, Kind::Canyon, Kind::Train, Kind::Blocks],
        (_, Mood::Wild) => &[Kind::Speakers, Kind::Crossing, Kind::Canyon, Kind::Blocks],
    }
}

/// Chooses how one scene becomes the next: as wild as the music, and never twice in the same way.
pub fn turn(w: &mut World, was: Kind, now: Kind, door: bool, last: Turn, t: &Tick) -> Turn {
    let mut from: Vec<Turn> = match t.chapter().mood {
        Mood::Calm => vec![Turn::Tubes, Turn::Lights, Turn::Record],
        Mood::Flow => vec![Turn::Record, Turn::Scan, Turn::Tubes],
        Mood::Wild => vec![Turn::Glitch, Turn::Glitch, Turn::Scan, Turn::Record],
    };
    if door {
        from.extend([Turn::Door; 3]);
    }
    if was.wet() {
        from.push(Turn::Splash);
    }
    if now == Kind::Dawn {
        from = vec![Turn::Lights, Turn::Tubes];
    }
    if now == Kind::Deep && (door && was == Kind::Bath || was.wet()) {
        // The way to the bottom of the sea leads through water.
        return if was == Kind::Bath { Turn::Door } else { Turn::Splash };
    }
    from.retain(|k| *k != last);
    if from.is_empty() { Turn::Lights } else { from[w.rng.below(from.len())] }
}

pub fn begin(kind: Kind, w: &mut World, t: &Tick) -> Box<dyn Act> {
    match kind {
        Kind::Street => Box::new(street::Street::new(w, t, false)),
        Kind::Bath => Box::new(bath::Bath::new(w, t)),
        Kind::Blocks => Box::new(blocks::Blocks::new(w, t)),
        Kind::Speakers => Box::new(speakers::Speakers::new(w, t)),
        Kind::Wall => Box::new(wall::Wall::new(w, t)),
        Kind::Crossing => Box::new(crossing::Crossing::new(w, t)),
        Kind::Deep => Box::new(deep::Deep::new(w, t)),
        Kind::Train => Box::new(train::Train::new(w, t)),
        Kind::Canyon => Box::new(canyon::Canyon::new(w, t, canyon::Mode::Flight)),
        Kind::Overload => Box::new(canyon::Canyon::new(w, t, canyon::Mode::Overload)),
        Kind::Show => Box::new(canyon::Canyon::new(w, t, canyon::Mode::Show)),
        Kind::Dawn => Box::new(street::Street::new(w, t, true)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress_bar::audio::BarAudio;
    use crate::progress_bar::scene::rng::Rng;
    use crate::tale::neon::film::Film;
    use crate::tale::neon::model::Library;
    use crate::tale::neon::Neon;
    use crate::tale::{script, Frame, DT};

    const ALL: [Kind; 12] = [Kind::Street, Kind::Bath, Kind::Train, Kind::Deep, Kind::Blocks, Kind::Speakers, Kind::Wall, Kind::Crossing, Kind::Canyon, Kind::Overload, Kind::Show, Kind::Dawn];

    /// A song with a beat, quiet and loud parts.
    fn song(pos: f32) -> BarAudio {
        let on = |every: f32| (pos / every).fract() < DT / every;
        let loud = 0.5 + 0.5 * (pos * 0.3).sin();
        BarAudio {
            rms: 0.2 + 0.6 * loud,
            bass: loud * (1.0 - (pos * 2.0).fract()),
            mid: 0.4 * loud,
            high: 0.5 * loud,
            heat: loud,
            loud,
            beat: on(0.5),
            kick: on(0.5),
            snare: on(1.0),
            drop: if on(9.0) { 0.8 } else { 0.0 },
            bands: std::array::from_fn(|i| (0.5 + 0.5 * (pos * 3.0 + i as f32).sin()) * loud),
            notes: std::array::from_fn(|i| if (i + (pos * 4.0) as usize).is_multiple_of(9) { loud } else { 0.0 }),
            ..BarAudio::default()
        }
    }

    /// Plays one scene for a whole chapter and returns its last picture.
    fn play(kind: Kind, seed: f32, view: egui::Vec2, secs: f32) -> Film {
        let part = match kind {
            Kind::Street => Part::Departure,
            Kind::Dawn => Part::Arrival,
            Kind::Overload | Kind::Show => Part::Climax,
            _ => Part::Middle,
        };
        let chapters = [Chapter { from: 0.0, to: secs, part, mood: [Mood::Calm, Mood::Flow, Mood::Wild][(seed * 2.9) as usize], peak: 0.4 * secs }];
        let mut w = World::new(Rng::new(seed, 7), seed, Frame::print(view), Library::fresh());
        let quiet = BarAudio::default();
        let mut act = begin(kind, &mut w, &Tick { dt: DT, audio: &quiet, chapters: &chapters, index: 0, pos: 0.0 });
        let mut film = Film { aspect: w.aspect, ..Film::default() };
        let steps = ((secs + 2.0) / DT) as usize;
        for i in 0..steps {
            let audio = song(i as f32 * DT);
            let t = Tick { dt: DT, audio: &audio, chapters: &chapters, index: 0, pos: i as f32 * DT };
            w.hear(&t);
            act.step(&mut w, &t);
            if i % 40 == 0 || i + 1 == steps {
                film.now.reset();
                act.draw(&w, &mut film.now);
                film.check(&format!("{kind:?}"));
                if let Some(door) = act.door(&w) {
                    crate::tale::neon::fly_in(&mut film.now, door, 0.6, w.aspect);
                    film.check(&format!("the door of {kind:?}"));
                }
            }
        }
        film
    }

    #[test]
    fn every_scene_plays_in_every_window() {
        std::thread::scope(|s| {
            for (i, kind) in ALL.into_iter().enumerate() {
                s.spawn(move || {
                    let view = [egui::vec2(1280.0, 760.0), egui::vec2(500.0, 1100.0), egui::vec2(3440.0, 900.0)][i % 3];
                    let film = play(kind, i as f32 / ALL.len() as f32, view, 11.0);
                    assert!(film.now.glows.len() + film.now.blocks.len() > 20, "{kind:?} is empty");
                    assert!(kind.sets().is_empty() || film.now.stage.is_some(), "{kind:?} has no place");
                });
            }
        });
    }

    #[test]
    fn a_long_song_visits_many_places_and_changes_them_in_many_ways() {
        let chapters: Vec<Chapter> = script::guess(260.0, 0.3);
        let quiet = BarAudio::default();
        let tick = |pos: f32| Tick { dt: DT, audio: &quiet, chapters: &chapters, index: script::at(&chapters, pos), pos };
        let mut seen = std::collections::HashSet::new();
        let mut turns = std::collections::HashSet::new();
        for n in 0..6 {
            let mut story = Neon::new(n as f32 * 0.17, Frame::print(egui::vec2(1280.0, 760.0)), &tick(0.0), None);
            let mut last = story.cast.now;
            assert_eq!(last, Kind::Street);
            for i in 0..chapters.len() * 40 {
                let c = &chapters[i / 40];
                story.step(&tick(c.from + c.len() * (i % 40) as f32 / 40.0));
                if story.cast.now != last {
                    turns.insert(format!("{:?}", story.last_turn));
                    last = story.cast.now;
                }
                seen.insert(format!("{last:?}"));
            }
            assert_eq!(last, Kind::Dawn);
        }
        assert!(seen.len() >= 8, "{seen:?}");
        assert!(turns.len() >= 4, "{turns:?}");
    }
}
