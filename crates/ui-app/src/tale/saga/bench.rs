//! A workbench for whoever builds this story. `SAGA` says what to look at, for example
//! `SAGA=country:Village/Autumn/Rust` or `SAGA=beast:Crow`, and `SAGA_ZOOM=2` comes closer.
//! Only there with the feature `workbench`, never in the app people use.

use egui::vec2;

use super::acts;
use super::air::{Air, Border, Hole, Hues, Scheme, Sky, Weather};
use super::beasts::{self, Beast, Deed};
use super::film::{Eye, Film, Place, Quat, Tone, v3};
use super::folk::{CLASSES, FOLK};
use super::fx::Cuts;
use super::land::{Country, Land, Season, Site};
use super::person::{Act, Person, Still};
use super::plan::{EVENTS, Ends, Event, Mate, Plan, Who};
use super::poses::{Blow, Work};
use super::props;
use super::puppet::{Body, Scene};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::Rng;

pub fn wish(what: &str) -> Option<String> {
    let all = std::env::var("SAGA").ok()?;
    all.split(';').find_map(|w| w.strip_prefix(what)?.strip_prefix(':').map(str::to_owned))
}

/// `SAGA_BARE=0` or `1`: only the wanted thing, in front of black or white. Two such pictures give a
/// clean cut-out, see `tools/bars`.
pub fn bare() -> Option<f32> {
    std::env::var("SAGA_BARE").ok()?.parse().ok()
}

pub fn zoom() -> f32 {
    std::env::var("SAGA_ZOOM").ok().and_then(|z| z.parse().ok()).unwrap_or(1.0)
}

pub fn scheme(name: &str) -> Scheme {
    use Scheme::*;
    [Ember, Blood, Violet, Rust, Frost, Gilded, Wild, Moss, Bone].into_iter().find(|s| format!("{s:?}") == name).unwrap_or(Rust)
}

pub fn country() -> Option<Country> {
    let w = wish("country")?;
    let mut parts = w.split('/');
    let (site, season, scheme_) = (parts.next()?.to_owned(), parts.next().unwrap_or("Summer").to_owned(), parts.next().unwrap_or("Rust").to_owned());
    use Season::*;
    use Site::*;
    let site = [Village, Field, Forest, River, Shore, Burnt, Battlefield, Graves, Foothills, Cave, Cliffs, Snow, Ash, Ruins, Summit].into_iter().find(|s| format!("{s:?}") == site)?;
    let season = [Spring, Summer, Autumn, Winter].into_iter().find(|s| format!("{s:?}") == season)?;
    let slope = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.04);
    Some(Country { site, season, scheme: scheme(&scheme_), slope })
}

/// One or more things in a row, such as `SAGA=item:anvil,forge0`; those with joints turn all of them.
pub struct Table {
    items: Vec<(f32, props::Item)>,
    bodies: Vec<(f32, Body)>,
}

impl Table {
    pub fn new(names: &str, hues: &Hues, rng: &mut Rng) -> Self {
        let (mut items, mut bodies, mut x) = (Vec::new(), Vec::new(), 0.0);
        for n in names.split(',') {
            let one = props::homes::show(n, hues, rng).or_else(|| props::wilds::show(n, hues, rng)).or_else(|| props::heights::show(n, hues, rng));
            if let Some(i) = one {
                x += i.half + 0.6;
                let half = i.half;
                items.push((x, i));
                x += half + 0.6;
            } else if let Some(b) = props::homes::show_body(n, hues, rng).or_else(|| props::heights::show_body(n, hues, rng)) {
                bodies.push((x + 2.6, b));
                x += 5.2;
            } else {
                eprintln!("nothing is called {n}");
            }
        }
        for v in items.iter_mut().map(|i| &mut i.0).chain(bodies.iter_mut().map(|b| &mut b.0)) {
            *v -= x * 0.5;
        }
        Self { items, bodies }
    }

    pub fn draw(&self, film: &mut Film, audio: &BarAudio, hues: &Hues, cuts: &Cuts, y: f32) {
        for (x, i) in &self.items {
            super::land::draw_item(film, i, &Place::new(v3(*x, y - i.sink, 0.0), Quat::default(), i.size), 0.3, 1.0, audio, hues, cuts);
        }
        for (x, b) in &self.bodies {
            let turns: Vec<f32> = (0..b.joints.len()).map(|i| if i == 0 { 0.0 } else { 0.6 * (film.time * 1.3 + i as f32).sin().max(0.0) }).collect();
            let places = b.places(&Place::new(v3(*x, y, 0.0), Quat::default(), 1.0), &turns);
            b.draw(film, &places, &Tone::default(), None);
        }
    }
}

/// One or more people in a row who do the same thing again and again, such as
/// `SAGA=person:Sword0,Sword3/Over`: a class with its level, or one of the folk, and an act.
pub struct Row {
    people: Vec<Person>,
    act: String,
    clock: f32,
}

impl Row {
    pub fn new(wish: &str) -> Self {
        let (names, act) = wish.split_once('/').unwrap_or((wish, "Guard"));
        let names: Vec<&str> = names.split(',').collect();
        let wide = std::env::var("SAGA_GAP").ok().and_then(|z| z.parse().ok()).unwrap_or(2.4);
        let people = names
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let (dress, size) = super::folk::by_name(n, 0.31 + 0.17 * i as f32);
                let mut p = Person::new(dress, size, vec2((i as f32 - (names.len() - 1) as f32 * 0.5) * wide, 0.0));
                p.armed = !matches!(act, "Walk" | "Run" | "Sprint" | "Free");
                p
            })
            .collect();
        Self { people, act: act.to_owned(), clock: 0.0 }
    }

    pub fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        self.clock += s.dt;
        let strike = |p: &mut Person, b: Blow, t: f32| {
            if t < 0.6 && !matches!(p.doing(), Act::Ready(_)) {
                p.act(Act::Ready(b));
            } else if t >= 0.6 {
                p.strike();
            }
        };
        for p in &mut self.people {
            let t = self.clock.rem_euclid(1.8);
            let far = p.at.x + 100.0;
            match self.act.as_str() {
                "Walk" => p.go(far, 1.7),
                "Jog" => p.go(far, 3.2),
                "Run" | "RunArmed" => p.go(far, 5.0),
                "Sprint" => p.go(far, 7.2),
                "Free" => p.act(Act::Free),
                "Guard" => p.act(Act::Guard),
                "Over" => strike(p, Blow::Over, t),
                "Rise" => strike(p, Blow::Rise, t),
                "Thrust" => strike(p, Blow::Thrust, t),
                "Spin" => strike(p, Blow::Spin, t),
                "Smash" => strike(p, Blow::Smash, t),
                "Left" => strike(p, Blow::Left, t),
                "Punch" => strike(p, Blow::Punch, t),
                "Hook" => strike(p, Blow::Hook, t),
                "Kick" => strike(p, Blow::Kick, t),
                "Throw" => strike(p, Blow::Throw, t),
                "Cast" => strike(p, Blow::Cast, t),
                "Ground" => strike(p, Blow::Ground, t),
                "Shoot" => strike(p, Blow::Shoot, t),
                "Kneel" => p.act(Act::Keep(Still::Kneel)),
                "Sit" => p.act(Act::Keep(Still::Sit)),
                "Rest" => p.act(Act::Keep(Still::Rest)),
                "Cheer" => p.act(Act::Keep(Still::Cheer)),
                "Give" => p.act(Act::Keep(Still::Give)),
                "Shrug" => p.act(Act::Keep(Still::Shrug)),
                "Hang" => p.act(Act::Keep(Still::Hang)),
                "Lift" => p.act(Act::Keep(Still::Lift)),
                "Gaze" => p.act(Act::Keep(Still::Gaze)),
                "Block" => p.act(Act::Keep(Still::Block)),
                "Down" => p.act(Act::Keep(Still::Down)),
                "Hurt" if t < s.dt => p.act(Act::Hurt),
                "Fling" if t < s.dt => p.act(Act::Fling { by: -3.0, up: 4.5 }),
                "Drop" if t < s.dt => p.act(Act::Drop),
                "GetUp" if t < s.dt => p.act(Act::GetUp),
                "Roll" if t < s.dt => p.act(Act::Roll { pace: 4.0 }),
                "Leap" if t < s.dt => p.act(Act::Leap { to: p.at.x + 3.0, high: 1.2 }),
                "Forge" => p.act(Act::Work(Work::Forge)),
                "Mine" => p.act(Act::Work(Work::Mine)),
                "Chop" => p.act(Act::Work(Work::Chop)),
                "Build" => p.act(Act::Work(Work::Build)),
                "Strum" => p.act(Act::Work(Work::Strum)),
                "Eat" => p.act(Act::Eat),
                "Bang" => p.act(Act::Bang),
                "Wave" => p.act(Act::Wave),
                "Climb" => p.act(Act::Climb { to: 100.0, pace: 1.1 }),
                _ => {}
            }
            p.step(s, rng);
        }
    }

    pub fn x(&self) -> f32 {
        self.people.iter().map(|p| p.at.x).sum::<f32>() / self.people.len().max(1) as f32
    }

    pub fn y(&self) -> f32 {
        self.people.first().map_or(0.0, |p| p.at.y)
    }

    pub fn draw(&self, film: &mut Film, swoosh: &std::sync::Arc<super::paper::Model>) {
        for p in &self.people {
            p.draw(film, &Tone::default(), swoosh, None);
        }
    }
}

/// One beast that does everything it can, one deed after the other.
pub struct Cage {
    beast: Box<dyn Beast + Send>,
    clock: f32,
    step: usize,
}

const DEEDS: [(f32, &str); 12] = [(0.0, "stand"), (1.5, "go"), (3.0, "run"), (4.5, "back"), (6.0, "windup"), (7.0, "blow"), (8.0, "hurt"), (9.0, "roar"), (10.5, "rest"), (12.0, "fly"), (14.0, "breathe"), (16.0, "fall")];

impl Cage {
    pub fn new(name: &str, hues: &Hues, rng: &mut Rng, x: f32, y: f32) -> Option<Self> {
        let kind = beasts::ALL.into_iter().find(|k| format!("{k:?}") == name)?;
        let size = std::env::var("SAGA_SIZE").ok().and_then(|z| z.parse().ok()).unwrap_or(1.0);
        let mut beast = beasts::beast(kind, hues, rng, size);
        beast.put(vec2(x, y));
        Some(Self { beast, clock: 0.0, step: 0 })
    }

    pub fn step(&mut self, s: &Scene<'_>, rng: &mut Rng) {
        self.clock += s.dt;
        while self.step < DEEDS.len() && self.clock >= DEEDS[self.step].0 {
            let x = self.beast.at().x;
            let deed = match DEEDS[self.step].1 {
                "go" => Deed::Go { to: x + 3.0, pace: 2.0 },
                "run" => Deed::Go { to: x + 9.0, pace: 6.0 },
                "back" => {
                    self.beast.face(-1.0);
                    Deed::Go { to: x - 6.0, pace: 4.0 }
                }
                "windup" => Deed::WindUp,
                "blow" => Deed::Blow,
                "hurt" => Deed::Hurt,
                "roar" => Deed::Roar,
                "rest" => Deed::Rest,
                "fly" => {
                    self.beast.face(1.0);
                    Deed::Fly { to: self.beast.at() + vec2(5.0, 3.0), pace: 4.0 }
                }
                "breathe" => Deed::Breathe { at: vec2(x + 6.0, self.beast.at().y) },
                "fall" => Deed::Fall,
                _ => Deed::Stand,
            };
            self.beast.tell(deed);
            self.step += 1;
        }
        self.beast.step(s, rng);
        if self.beast.landed() {
            eprintln!("the blow landed at {:.2}", self.clock);
        }
    }

    pub fn x(&self) -> f32 {
        self.beast.at().x
    }

    pub fn draw(&self, film: &mut Film) {
        self.beast.draw(film, &Tone::default(), None);
    }

    pub fn y(&self) -> f32 {
        self.beast.at().y
    }
}

/// A place with nothing but what `SAGA` asks for: one landscape, things, people or a beast.
pub struct Show {
    air: Air,
    land: Land,
    border: Border,
    eye: Eye,
    hero: f32,
    time: f32,
    aspect: f32,
    cuts: Cuts,
    swoosh: std::sync::Arc<super::paper::Model>,
    cage: Option<Cage>,
    table: Option<Table>,
    row: Option<Row>,
}

impl Show {
    pub fn new(seed: f32, aspect: f32, rng: &mut Rng) -> Option<Self> {
        if !["country", "beast", "item", "person"].iter().any(|w| wish(w).is_some()) || wish("event").is_some() {
            return None;
        }
        let n = (seed * 1000.0) as usize;
        let schemes = [Scheme::Ember, Scheme::Blood, Scheme::Violet, Scheme::Rust, Scheme::Frost, Scheme::Gilded, Scheme::Wild, Scheme::Moss, Scheme::Bone];
        let scheme = schemes[n % 9];
        let country = country().unwrap_or(Country { site: Site::Forest, season: if scheme == Scheme::Frost { Season::Winter } else { Season::Summer }, scheme, slope: 0.05 });
        let sky = [Sky::Bands, Sky::Rays, Sky::Smoke, Sky::Plain][(n / 9) % 4];
        let cave = if country.site == Site::Cave { 1.0 } else { 0.0 };
        let weather = Weather { scheme: country.scheme, sky, wild: 0.8, high: 0.6, night: 0.0, near: 0.4, above: 0.0, cave, torch: false };
        let eye = Eye { at: v3(0.0, 3.2, 16.0), look: v3(0.0, 2.7, 0.0), roll: 0.0, open: 0.58 };
        let hues = country.scheme.hues();
        Some(Self {
            air: Air::new(rng, aspect, weather, 0.0),
            land: Land::new(rng, country, -30.0),
            border: Border::new(rng, [Hole::Jagged, Hole::Arch, Hole::Torn, Hole::Teeth, Hole::Thorns][n % 5], eye.half(aspect)),
            eye,
            hero: 0.0,
            time: 0.0,
            aspect,
            cuts: Cuts::new(rng),
            swoosh: super::arms::swoosh(),
            cage: wish("beast").and_then(|n| Cage::new(&n, &hues, rng, 0.0, 0.0)),
            table: wish("item").map(|n| Table::new(&n, &hues, rng)),
            row: wish("person").map(|n| Row::new(&n)),
        })
    }

    pub fn step(&mut self, rng: &mut Rng, dt: f32, audio: &BarAudio) {
        self.time += dt;
        self.hero += 5.0 * dt;
        if let Some(c) = &self.cage {
            self.hero = c.x();
        }
        if self.table.is_some() {
            self.hero = 0.0;
        }
        let mut y = self.land.y(self.hero);
        if let Some(r) = &self.row {
            self.hero = r.x();
            y = r.y();
        }
        let z = zoom();
        self.eye.at = v3(self.hero, y + 1.0 + 2.2 / z, 16.0 / z);
        self.eye.look = v3(self.hero, y + 1.0 + 1.7 / z, 0.0);
        let sees = self.eye.sees(self.aspect, 0.0);
        self.air.step(rng, dt, audio, self.eye.at.x);
        self.land.step(rng, dt, audio, self.hero, [sees[0], sees[1]]);
        self.border.step(dt, audio);
        let scene = Scene { dt, time: self.time, audio, land: &self.land, wind: 0.5 };
        if let Some(c) = &mut self.cage {
            c.step(&scene, rng);
        }
        if let Some(r) = &mut self.row {
            r.step(&scene, rng);
        }
    }

    pub fn draw(&self, film: &mut Film, audio: &BarAudio) {
        film.eye = self.eye;
        film.wind = 0.5;
        self.air.draw(film, audio);
        if bare().is_some() {
            film.look = super::film::Look { bloom: 0.0, vignette: 0.0, ..film.look };
        } else {
            self.land.draw(film, audio, &self.air.hues, &self.cuts);
            self.border.draw(film, &self.air.hues, 0.0, 1.0, 0.0, super::film::V3::default());
        }
        // Small pictures need a wider margin than the film.
        if let Some(wide) = std::env::var("SAGA_RIM").ok().and_then(|w| w.parse().ok()) {
            film.rim = Some(super::film::Rim { color: super::paper::hex(0xFFF1DC), wide, glow: 0.0 });
        }
        if let Some(t) = &self.table {
            t.draw(film, audio, &self.air.hues, &self.cuts, self.land.y(self.hero));
        }
        if let Some(c) = &self.cage {
            c.draw(film);
        }
        if let Some(r) = &self.row {
            r.draw(film, &self.swoosh);
        }
        film.lamp = self.air.lamp(film);
    }
}

/// Changes a plan so that every scene shows the wanted event: `SAGA=event:Dragon;class:Fire;gear:3`.
/// `mate:Archer` meets somebody there, `with:Archer` brings somebody along. True without an opening.
pub fn bend(plan: &mut Plan, chapters: &[crate::tale::script::Chapter]) -> bool {
    if let Some(c) = wish("class") {
        plan.class = CLASSES.into_iter().find(|k| format!("{k:?}") == c).unwrap_or(plan.class);
    }
    for (i, c) in chapters.iter().enumerate() {
        eprintln!("CHAPTER {i}: {:.0}-{:.0} {:?} {:?} peak {:.1}", c.from, c.to, c.part, c.mood, c.peak);
    }
    let Some(name) = wish("event") else {
        for (i, s) in plan.scenes.iter().enumerate() {
            eprintln!("STORY {i}: {:?} {:?}/{:?}/{:?} slope {:.2} night {:.1} wins {:?}", s.event, s.country.site, s.country.season, s.country.scheme, s.country.slope, s.weather.night, s.wins);
        }
        eprintln!("STORY {:?} {:?} {:?} {:?} mates {:?}", plan.class, plan.peak, plan.start, plan.season, plan.mates);
        return false;
    };
    let Some(event) = EVENTS.into_iter().find(|e| format!("{e:?}") == name) else {
        eprintln!("no event is called {name}");
        return false;
    };
    let sites = Plan::sites_of(event);
    let n = plan.scenes.len();
    for (i, s) in plan.scenes.iter_mut().enumerate() {
        s.event = event;
        s.boss = wish("boss").is_some();
        s.country = country().unwrap_or_else(|| Country { site: sites[(s.seed * 97.0) as usize % sites.len()], ..s.country });
        s.weather.scheme = s.country.scheme;
        s.weather.cave = if s.country.site == Site::Cave { 1.0 } else { 0.0 };
        s.weather.night = wish("night").and_then(|v| v.parse().ok()).unwrap_or(s.weather.night);
        s.fall = super::sparks::Fall::of(s.country.site, s.country.season);
        s.weather.torch = wish("torch").is_some();
        if wish("rain").is_some() {
            (s.fall, s.weather.sky, s.weather.night) = (super::sparks::Fall::Rain, super::air::Sky::Smoke, s.weather.night.max(0.35));
        }
        if i == 0 && s.wins.is_empty() && i + 1 < n {
            s.wins = vec![(super::folk::Slot::Chest, 2)];
        }
        if let Some(w) = wish("wins") {
            use super::folk::Slot::*;
            s.wins = w.split(',').filter_map(|w| [Boots, Legs, Sleeves, Chest, Pads, Head, Cape, Weapon].into_iter().find(|s| format!("{s:?}") == w)).map(|s| (s, 3)).collect();
        }
    }
    let who = |n: &str| if n == "Dog" { Who::Dog } else { Who::Man(FOLK.into_iter().find(|f| format!("{f:?}") == n).unwrap_or(FOLK[0])) };
    plan.mates.clear();
    if let Some(m) = wish("mate") {
        plan.mates.push(Mate { who: who(&m), from: 0, to: None, ends: Ends::Stays });
    }
    if let Some(m) = wish("with") {
        let ends = if matches!(event, Event::Betrayal | Event::Rival) { Ends::Betrays } else { Ends::Parts };
        plan.mates.push(Mate { who: who(&m), from: usize::MAX, to: Some(0), ends });
    }
    let _ = acts::room(event);
    true
}

/// The gear he starts with.
pub fn gear() -> Option<u8> {
    wish("gear").and_then(|g| g.parse().ok())
}
