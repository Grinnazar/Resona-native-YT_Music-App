//! The story for rock and metal, cut from paper: somebody who has nothing left wants to reach the top
//! of the mountain. He starts in a village, gets better gear with everything that happens to him, and
//! nobody knows what waits on the top.
//!
//! The whole way is one long road, so he is never suddenly somewhere else. [`plan`] decides what
//! happens in a song, [`acts`] builds each place and plays what happens there, [`world`] moves
//! everybody, [`land`] cuts the road a little ahead of him, [`air`] is everything far away, and
//! [`gpu`] lights it like a paper theatre.

pub mod acts;
pub mod air;
pub mod arms;
pub mod beasts;
#[cfg(feature = "workbench")]
pub mod bench;
pub mod dress;
pub mod fight;
pub mod film;
pub mod folk;
pub mod fx;
pub mod gpu;
pub mod grain;
pub mod land;
pub mod paper;
pub mod person;
pub mod plan;
pub mod poses;
pub mod props;
pub mod puppet;
pub mod signs;
pub mod sparks;
pub mod world;

use std::sync::Arc;

use super::{Frame, Tick};
use crate::progress_bar::scene::rng::Rng;
use air::{Air, Border};
use film::{Eye, Film, v3};
use grain::Grain;
use land::Land;
use plan::{Plan, Who};
use world::{HERO, Script, World};

/// Seconds before the end of the song in which the book is closed.
const CLOSE: f32 = 2.4;

pub struct Saga {
    w: World,
    plan: Plan,
    /// What happens now, and what comes after it as soon as its place is built.
    script: Script,
    next: Option<Script>,
    scene: usize,
    /// Nothing is left to do: he is on the top.
    rest: Option<acts::Rest>,
    seed: f32,
    time: f32,
    grain: Arc<Grain>,
    spare: Vec<Film>,
    #[cfg(feature = "workbench")]
    show: Option<Box<bench::Show>>,
}

impl Saga {
    pub fn new(seed: f32, frame: Frame, tick: &Tick<'_>, grain: Option<Arc<Grain>>) -> Self {
        let mut rng = Rng::new(seed, 0x5A6A);
        let aspect = (frame.w as f32 / frame.h.max(1) as f32).max(0.2);
        #[allow(unused_mut)]
        let mut plan = Plan::new(seed, tick.chapters);
        #[allow(unused_mut)]
        let mut skip = false;
        #[cfg(feature = "workbench")]
        let show = bench::Show::new(seed, aspect, &mut rng).map(Box::new);
        #[cfg(feature = "workbench")]
        {
            skip = show.is_none() && bench::bend(&mut plan, tick.chapters);
        }
        let last = plan.scenes.len() - 1;
        let index = tick.index.min(last);
        let begins = index == 0 && tick.to_peak() > 5.0 && !skip;
        // Too late for what happens in this chapter: he is already on his way to the next place.
        let scene = if tick.to_peak() < 4.0 && !skip { (index + 1).min(last) } else { index };
        let there = &plan.scenes[scene];
        let (country, sky, fall) = if begins { (plan.home, plan.sky, sparks::Fall::of(plan.home.site, plan.home.season)) } else { (there.country, there.weather, there.fall) };
        let air = Air::new(&mut rng, aspect, sky, 0.0);
        let land = Land::new(&mut rng, country, -44.0);
        let open = Eye { at: v3(0.0, 3.2, 16.0), look: v3(0.0, 2.7, 0.0), roll: 0.0, open: 0.58 };
        let border = Border::new(&mut rng, plan.hole, open.half(aspect));
        let hero = folk::Hero::new(plan.class, &mut Rng::new(seed, 0x4E20));
        #[allow(unused_mut)]
        let mut gear = plan.gear(scene);
        #[cfg(feature = "workbench")]
        if let Some(l) = bench::gear() {
            gear = folk::Gear { weapon: l + 1, ..folk::Gear::all(l) };
        }
        let mut w = World::new(rng, aspect, *tick.audio, tick.chapter().mood, air, land, border, hero, gear);
        w.weather(sky, fall);
        let mut s = Self { script: Script::default(), next: None, scene, rest: None, seed, time: 0.0, grain: grain.unwrap_or_default(), spare: Vec::new(), plan, w, #[cfg(feature = "workbench")] show };
        if begins {
            s.begin(tick);
        } else {
            s.go_on(tick);
        }
        s.w.cut_camera();
        s.step(tick);
        s
    }

    /// From the very start: he has nothing left.
    fn begin(&mut self, tick: &Tick<'_>) {
        let w = &mut self.w;
        let x = w.land.site(&mut w.rng, 26.0, true);
        let peak = tick.to_peak();
        // He needs time to run to the first village and to talk to somebody there.
        let lies = (peak - acts::room(self.plan.scenes[0].event).lead - 4.6).clamp(1.2, 7.0);
        self.script = acts::opening(w, &self.plan, x, lies);
        self.script.append(acts::prepare(w, &self.plan, 0, peak - lies - 1.7));
        let x = w.hero.at.x;
        w.hero.at.y = w.land.y(x);
    }

    /// Somewhere in the middle of a song: he is on his way, with everything he has won so far.
    fn go_on(&mut self, tick: &Tick<'_>) {
        let w = &mut self.w;
        w.land.cut(&mut w.rng, 6.0);
        w.hero.at.y = w.land.y(0.0);
        for m in self.plan.with(self.scene) {
            let id = match m.who {
                Who::Man(f) => w.person(f, -1.6, 1.0),
                Who::Dog => w.beast(beasts::Kind::Dog, 1.0, -1.6, 1.0),
            };
            w.join(id);
        }
        let peak = tick.chapters.get(self.scene).map_or(tick.pos, |c| c.peak);
        w.mood = tick.chapter().mood;
        self.script = acts::prepare(w, &self.plan, self.scene, peak - tick.pos);
        let v = world::pace(w.mood);
        w.go(HERO, 60.0, v);
        w.hero.speed = v;
    }

    pub fn grain(&self) -> Arc<Grain> {
        Arc::clone(&self.grain)
    }

    /// The cover and the controls hide the middle of the picture.
    pub fn covered(&mut self, on: bool) {
        let other = self.w.cam.covered != on;
        self.w.cam.covered = on;
        if other && self.time < 0.3 {
            // It has only just begun: nobody has seen yet where the camera stood.
            self.w.cut_camera();
        }
    }

    /// The song is better known now. What has begun goes on, the rest is planned again.
    pub fn replan(&mut self, tick: &Tick<'_>, seed: f32) {
        let n = tick.chapters.len().max(2);
        let index = tick.index.min(n - 1);
        // In the new count this chapter may have another number.
        let ahead = usize::from(tick.to_peak() < 0.0 && self.rest.is_none() && self.scene > 0);
        let mut at = (index + ahead).min(n - 1);
        if self.next.is_some() {
            at = at.min(n.saturating_sub(2));
        }
        let old = &self.plan.scenes;
        let mut begun: Vec<plan::Scene> = (0..=at).map(|i| old[if i == at { self.scene } else { i.min(self.scene) }].clone()).collect();
        if let (Some(_), Some(s)) = (&self.next, old.get(self.scene + 1)) {
            begun.push(s.clone());
        }
        let mut plan = Plan::again(seed, tick.chapters, &begun);
        // Friends he has already met stay who they are.
        if self.plan.mates.iter().any(|m| m.from < begun.len()) || self.w.friends().len() + usize::from(self.w.beasts.iter().any(|b| b.friend.is_some())) > 0 {
            plan.mates = self.plan.mates.iter().copied().filter(|m| m.from != self.scene || !self.w.decided).collect();
        }
        #[cfg(feature = "workbench")]
        bench::bend(&mut plan, tick.chapters);
        self.plan = plan;
        self.scene = at;
    }

    pub fn step(&mut self, tick: &Tick<'_>) {
        self.time += tick.dt;
        #[cfg(feature = "workbench")]
        if let Some(show) = &mut self.show {
            self.w.audio = *tick.audio;
            show.step(&mut self.w.rng, tick.dt, tick.audio);
            return;
        }
        let w = &mut self.w;
        let last = self.plan.scenes.len() - 1;
        let dt = w.pace(tick.dt);
        w.audio = *tick.audio;
        w.mood = tick.chapter().mood;
        w.rush = tick.index > self.scene && self.rest.is_none();
        let here = tick.chapters.get(self.scene).copied().unwrap_or(tick.chapter());
        let to_end = tick.chapters.last().map_or(f32::MAX, |c| c.to) - tick.pos;
        w.closing |= to_end < CLOSE && tick.index == tick.chapters.len() - 1;
        match &mut self.rest {
            Some(rest) => rest.step(w, dt),
            None => {
                let over = self.script.step(w, dt, here.peak - tick.pos, here.to - tick.pos);
                if self.next.is_none() && self.scene < last && (over || w.decided) {
                    // Time to build the next place, far enough ahead that nobody sees it.
                    let peak = tick.chapters.get(self.scene + 1).map_or(20.0, |c| c.peak - tick.pos);
                    self.next = Some(acts::prepare(w, &self.plan, self.scene + 1, peak - if over { 0.0 } else { 1.8 }));
                }
                if over {
                    w.settle_gains_late();
                    match self.next.take() {
                        Some(s) => {
                            self.script = s;
                            self.scene += 1;
                        }
                        None => self.rest = Some(acts::Rest::default()),
                    }
                }
            }
        }
        w.step(dt, tick.dt);
    }

    pub fn give_back(&mut self, film: Film) {
        self.spare.push(film);
    }

    pub fn draw(&mut self) -> Film {
        let mut film = self.spare.pop().unwrap_or_default();
        film.reset();
        let a = &self.w.audio;
        film.grain = Arc::clone(&self.grain);
        film.aspect = self.w.aspect;
        film.time = self.time;
        film.seed = self.seed;
        film.sound = [[a.rms, a.bass, a.mid, a.high], [a.loud, a.pulse, a.flash, a.heat]];
        film.bands = std::array::from_fn(|i| std::array::from_fn(|j| a.bands[i * 4 + j]));
        #[cfg(feature = "workbench")]
        if let Some(show) = &self.show {
            show.draw(&mut film, a);
            film.close();
            return film;
        }
        self.w.draw(&mut film);
        film.lamp = self.w.air.lamp(&film);
        film.close();
        film
    }
}
