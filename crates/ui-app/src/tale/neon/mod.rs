//! One night in the neon quarter Otomachi, the "town of sound". Nobody is the hero here, the place
//! itself is: the song is its electricity. The first notes switch the signs on, quiet parts let them
//! glow, loud ones overload them. When the song ends it is morning, the last lamp goes out, and the
//! swallows on the power lines take over.
//!
//! The places and creatures were built in Blender ([`model`] reads them), [`acts`] bring them to
//! life, and [`gpu`] shows the [`film::Film`] that comes out.

pub mod acts;
pub mod film;
pub mod folk;
pub mod gpu;
pub mod lamp;
pub mod model;
pub mod prints;
pub mod signs;
pub mod space;

use std::sync::Arc;

use acts::{Act, Kind};
use film::{Block, Film, Shot, Stuff, Turn};
use model::Library;
use space::{v3, Eye, Quat, V3};

use super::script::Cast;
use super::{Frame, Tick};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{ease, lerp, smoothstep, Rng};

/// What all acts share.
pub struct World {
    pub rng: Rng,
    pub seed: f32,
    /// Width of the picture divided by its height.
    pub aspect: f32,
    /// Share of the width that cover and controls may hide in the middle.
    pub gap: f32,
    /// Seconds since the story began.
    pub t: f32,
    pub audio: BarAudio,
    /// Loudness, evened out a little and a lot.
    pub level: f32,
    pub heat: f32,
    /// Jumps up with every kick and every snare, and falls back.
    pub kick: f32,
    pub snare: f32,
    bands: [f32; 32],
    keys: [f32; 12],
    pub library: Arc<Library>,
}

impl World {
    fn new(rng: Rng, seed: f32, frame: Frame, library: Arc<Library>) -> Self {
        Self {
            rng,
            seed,
            aspect: frame.w as f32 / frame.h.max(1) as f32,
            gap: (frame.gap / frame.w.max(1) as f32).clamp(0.0, 0.9),
            t: 0.0,
            audio: BarAudio::default(),
            level: 0.0,
            heat: 0.0,
            kick: 0.0,
            snare: 0.0,
            bands: [0.0; 32],
            keys: [0.0; 12],
            library,
        }
    }

    /// One of the frequency bands, from deep (0) to bright (1).
    pub fn band(&self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0) * 31.0;
        let i = (x as usize).min(30);
        lerp(self.bands[i], self.bands[i + 1], x - i as f32)
    }

    /// How much one of the twelve notes sounds, in any octave.
    pub fn key(&self, i: usize) -> f32 {
        self.keys[i % 12]
    }

    fn hear(&mut self, t: &Tick) {
        self.t += t.dt;
        let a = *t.audio;
        ease(&mut self.level, a.rms.max(0.8 * a.loud), 0.12, t.dt);
        ease(&mut self.heat, a.heat, 1.2, t.dt);
        for (b, a) in self.bands.iter_mut().zip(&a.bands) {
            ease(b, *a, if *a > *b { 0.03 } else { 0.2 }, t.dt);
        }
        let mut keys = [0.0f32; 12];
        for (i, n) in a.notes.iter().enumerate() {
            keys[i % 12] = keys[i % 12].max(*n);
        }
        for (k, n) in self.keys.iter_mut().zip(keys) {
            ease(k, n, if n > *k { 0.02 } else { 0.35 }, t.dt);
        }
        self.kick *= (-t.dt / 0.16).exp();
        self.snare *= (-t.dt / 0.13).exp();
        if a.kick {
            self.kick = 1.0;
        }
        if a.snare {
            self.snare = 1.0;
        }
        self.audio = a;
    }
}

/// Something in a scene the camera can fly into: a screen, a window, a hole.
#[derive(Debug, Clone, Copy)]
pub struct Door {
    pub at: V3,
    /// The way it faces.
    pub face: V3,
    /// Half its height; it is as wide as the picture then.
    pub half: f32,
    /// A round hole in water whose edge shines like this, instead of a screen.
    pub water: Option<[f32; 3]>,
}

struct Leaving {
    act: Box<dyn Act>,
    /// Its chapter: for this scene the time goes on where it was.
    index: usize,
    turn: Turn,
    k: f32,
    secs: f32,
    door: Option<Door>,
}

pub struct Neon {
    w: World,
    cast: Cast<Kind>,
    act: Box<dyn Act>,
    /// The chapter that is playing.
    index: usize,
    leaving: Option<Leaving>,
    last_turn: Turn,
    room: Film,
}

impl Neon {
    /// Unpacking takes a moment, so `library` may come from the story before.
    pub fn new(seed: f32, frame: Frame, t: &Tick, library: Option<Arc<Library>>) -> Self {
        let mut rng = Rng::new(seed, 0x4E30);
        let cast = Cast::new(t.chapters, t.index, &mut rng, acts::pool);
        let library = library.unwrap_or_else(Library::fresh);
        let mut w = World::new(rng, seed, frame, library);
        let act = acts::begin(cast.now, &mut w, t);
        let me = Self { w, cast, act, index: t.index, leaving: None, last_turn: Turn::Lights, room: Film::default() };
        me.look_ahead(t.index);
        me
    }

    pub fn library(&self) -> Arc<Library> {
        Arc::clone(&self.w.library)
    }

    /// Unpacks what the next scene needs while this one still plays, and forgets old places.
    fn look_ahead(&self, index: usize) {
        let mut need: Vec<_> = self.cast.now.sets().to_vec();
        let next = self.cast.scenes.get(index + 1).copied();
        need.extend(next.iter().flat_map(|n| n.sets()));
        need.extend(self.leaving.iter().flat_map(|_| self.cast.scenes.get(index.wrapping_sub(1)).into_iter().flat_map(|k| k.sets())));
        self.w.library.keep(&need);
        let library = Arc::clone(&self.w.library);
        let who: Vec<_> = next.iter().flat_map(|n| n.cast()).copied().collect();
        // Without this thread the next scene only begins a blink later.
        let _ = std::thread::Builder::new().name("tale art".into()).spawn(move || {
            library.paper();
            for set in need {
                library.stage(set);
            }
            for w in who {
                library.model(w);
            }
        });
    }

    pub fn step(&mut self, t: &Tick) {
        self.w.hear(t);
        let was = self.cast.now;
        if self.cast.turn(t.chapters, t.index) {
            let new = acts::begin(self.cast.now, &mut self.w, t);
            let old = std::mem::replace(&mut self.act, new);
            let door = old.door(&self.w);
            let turn = acts::turn(&mut self.w, was, self.cast.now, door.is_some(), self.last_turn, t);
            self.last_turn = turn;
            let secs = match turn {
                Turn::Lights => 2.4,
                Turn::Glitch => 1.6,
                Turn::Record => 2.4,
                Turn::Tubes => 2.8,
                Turn::Scan => 2.2,
                Turn::Splash => 2.3,
                Turn::Door => 2.6,
            };
            self.leaving = Some(Leaving { act: old, index: self.index, turn, k: 0.0, secs, door });
            self.look_ahead(t.index);
        }
        if let Some(l) = &mut self.leaving {
            l.k += t.dt / l.secs;
            // A beat pushes the change forward.
            if t.audio.beat && matches!(l.turn, Turn::Glitch | Turn::Scan) {
                l.k += 0.04;
            }
            l.act.step(&mut self.w, &Tick { index: l.index, ..*t });
            if l.k >= 1.0 {
                self.leaving = None;
            }
        }
        self.index = t.index;
        self.act.step(&mut self.w, t);
    }

    pub fn replan(&mut self, t: &Tick, seed: f32) {
        let mut rng = Rng::new(seed, 0x4E31);
        self.cast.replan(t.chapters, t.index, t.pos, &mut rng, acts::pool);
        self.look_ahead(t.index);
    }

    /// Writes the picture.
    pub fn draw(&mut self) -> Film {
        let w = &self.w;
        let mut film = std::mem::take(&mut self.room);
        film.aspect = w.aspect;
        film.time = w.t;
        film.seed = w.seed;
        let a = &w.audio;
        film.sound = [[a.rms, a.bass, a.mid, a.high], [w.level, a.pulse, a.flash, w.heat]];
        for (i, b) in w.bands.iter().enumerate() {
            film.bands[i / 4][i % 4] = *b;
        }
        for (i, v) in a.wave.iter().enumerate() {
            film.wave[i / 4][i % 4] = *v;
        }
        film.now.reset();
        self.act.draw(w, &mut film.now);
        film.turn = Turn::Lights;
        film.k = 1.0;
        film.middle = [0.5, 0.5];
        match &mut self.leaving {
            Some(l) => {
                let shot = film.before.get_or_insert_default();
                shot.reset();
                l.act.draw(w, shot);
                film.turn = l.turn;
                film.k = l.k.clamp(0.0, 1.0);
                if let (Turn::Door, Some(door)) = (l.turn, l.door) {
                    fly_in(shot, door, film.k, w.aspect);
                }
                if l.turn == Turn::Splash {
                    // Look down to the water while it comes closer.
                    let k = smoothstep(0.0, 0.8, film.k);
                    let e = shot.eye;
                    let ahead = e.look - e.at;
                    shot.eye.look = e.look.lerp(v3(e.at.x + ahead.x * 0.35, e.at.y + ahead.y * 0.35, shot.mirror.unwrap_or(0.0)), k * 0.8);
                    shot.eye.at.z = lerp(e.at.z, shot.mirror.unwrap_or(0.0) + 0.5, k);
                }
            }
            None => film.before = None,
        }
        film
    }

    /// Takes back a film that is no longer needed, for its memory.
    pub fn give_back(&mut self, film: Film) {
        self.room = film;
    }
}

/// Moves the camera until the door fills the picture; the new scene is already to be seen in it.
fn fly_in(shot: &mut Shot, door: Door, k: f32, aspect: f32) {
    let k = smoothstep(0.0, 0.93, k);
    // Slow at first, then falling in.
    let k = k * k * (1.6 - 0.6 * k);
    let face = door.face.unit();
    let far = door.half / (shot.eye.open * 0.5).tan();
    let end = Eye { at: door.at + face * (far * 0.985), look: door.at, roll: 0.0, open: shot.eye.open };
    // The way there is a curve that ends straight in front of the door.
    let mid = door.at + face * (far * 3.0 + 0.4);
    let start = shot.eye;
    let at = start.at.lerp(mid, k).lerp(mid.lerp(end.at, k), k);
    let look = start.look.lerp(end.look, smoothstep(0.0, 0.7, k));
    shot.eye = Eye { at, look, roll: start.roll * (1.0 - k), open: start.open };
    // A card looks towards -y; here it is turned to the door, whether that stands or lies.
    let turn = Quat::yaw(face.x.atan2(-face.y)) * Quat::about(v3(1.0, 0.0, 0.0), -face.z.clamp(-1.0, 1.0).asin());
    let mut card = Block::new(Stuff::Door, door.at + face * 0.015, v3(door.half * aspect, 0.0, door.half), turn);
    let fade = 1.0 - smoothstep(0.02, 0.35, k);
    let near = 1.0 - smoothstep(0.5, 0.95, k);
    card = match door.water {
        Some(c) => card.color(c, 1.0).glow(c.map(|c| c * 0.5), fade).pic([0.0, 0.0, near, (0.12 + 0.75 * smoothstep(0.0, 0.3, k)).max(1.3 * aspect.max(1.0) * smoothstep(0.35, 0.9, k))]),
        None => card.color([1.0; 3], 1.0).glow([0.02, 0.02, 0.05], fade).pic([90.0 * aspect, 90.0, 0.8 * near, 0.0]),
    };
    shot.blocks.insert(0, card);
}
