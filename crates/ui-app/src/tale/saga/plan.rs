//! What happens in a song: which country follows on which, whom he meets, what he wins. It depends
//! only on the song and on one number, so the story can begin at any place of it.

use super::air::{Hole, Scheme, Sky, Weather};
use super::folk::{CLASSES, Class, Folk, Gear, Slot};
use super::land::{Country, Season, Site};
use super::sparks::Fall;
use crate::progress_bar::scene::rng::{Rng, lerp};
use crate::tale::script::{Chapter, Mood, Part};

/// What can happen on the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Event {
    // In the village.
    Gift,
    Smith,
    Brawl,
    Raid,
    Build,
    // On the way.
    Chop,
    Ambush,
    Wagon,
    Wolves,
    Bear,
    Bridge,
    Ferry,
    Camp,
    Hermit,
    Captive,
    Blade,
    Undead,
    Lights,
    Spider,
    Mine,
    Ride,
    Worm,
    Climb,
    Slide,
    Boulder,
    Yeti,
    Frozen,
    Golem,
    Cult,
    Troll,
    Horse,
    Wyvern,
    Betrayal,
    // At the top.
    Dragon,
    Hoard,
    Princess,
    Riddle,
    Peace,
    Rival,
    Nothing,
    Throne,
    // Not serious.
    Solo,
    Wedding,
    Map,
    Imp,
}

#[cfg(feature = "workbench")]
pub const EVENTS: [Event; 45] = [
    Event::Gift, Event::Smith, Event::Brawl, Event::Raid, Event::Build, Event::Chop, Event::Ambush, Event::Wagon,
    Event::Wolves, Event::Bear, Event::Bridge, Event::Ferry, Event::Camp, Event::Hermit, Event::Captive, Event::Blade,
    Event::Undead, Event::Lights, Event::Spider, Event::Mine, Event::Ride, Event::Worm, Event::Climb, Event::Slide,
    Event::Boulder, Event::Yeti, Event::Frozen, Event::Golem, Event::Cult, Event::Troll, Event::Horse, Event::Wyvern,
    Event::Betrayal, Event::Dragon, Event::Hoard, Event::Princess, Event::Riddle, Event::Peace, Event::Rival, Event::Nothing,
    Event::Throne, Event::Solo, Event::Wedding, Event::Map, Event::Imp,
];

/// Which part of the way it belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Taste {
    Talk,
    Fight,
    Danger,
    Rest,
    Boss,
}

struct Card {
    event: Event,
    taste: Taste,
    sites: &'static [Site],
    /// How often, in calm, in flowing and in wild parts.
    often: [f32; 3],
    /// What somebody may win here, the most likely first.
    wins: &'static [Slot],
}

use Slot::{Boots, Cape, Chest, Head, Legs, Pads, Sleeves, Weapon};

const CARDS: &[Card] = &[
    Card { event: Event::Smith, taste: Taste::Talk, sites: &[Site::Village, Site::Foothills, Site::Forest, Site::Cave, Site::Ash], often: [2.0, 2.2, 1.2], wins: &[Weapon, Chest, Pads, Sleeves, Head, Legs] },
    Card { event: Event::Brawl, taste: Taste::Fight, sites: &[Site::Village], often: [0.4, 1.0, 1.4], wins: &[Sleeves, Weapon, Head, Legs] },
    Card { event: Event::Raid, taste: Taste::Fight, sites: &[Site::Village, Site::Field], often: [0.2, 1.0, 2.0], wins: &[Weapon, Chest, Sleeves, Cape] },
    Card { event: Event::Build, taste: Taste::Talk, sites: &[Site::Village, Site::Field, Site::Forest], often: [1.6, 1.0, 0.1], wins: &[Sleeves, Cape, Legs, Chest] },
    Card { event: Event::Chop, taste: Taste::Talk, sites: &[Site::Forest], often: [1.6, 1.0, 0.1], wins: &[Sleeves, Boots, Cape, Legs] },
    Card { event: Event::Ambush, taste: Taste::Fight, sites: &[Site::Forest, Site::Field, Site::Foothills, Site::River, Site::Ruins], often: [0.3, 1.4, 2.4], wins: &[Pads, Chest, Weapon, Sleeves, Legs, Head] },
    Card { event: Event::Wagon, taste: Taste::Talk, sites: &[Site::Field, Site::Forest, Site::Foothills, Site::River], often: [1.2, 1.2, 0.3], wins: &[Cape, Boots, Legs, Head] },
    Card { event: Event::Wolves, taste: Taste::Fight, sites: &[Site::Forest, Site::Snow, Site::Field], often: [0.4, 1.2, 2.0], wins: &[Pads, Cape, Boots] },
    Card { event: Event::Bear, taste: Taste::Boss, sites: &[Site::Forest], often: [0.2, 0.9, 1.0], wins: &[Pads, Cape, Chest] },
    Card { event: Event::Bridge, taste: Taste::Fight, sites: &[Site::River, Site::Foothills, Site::Cliffs], often: [0.4, 1.4, 1.4], wins: &[Head, Weapon, Legs] },
    Card { event: Event::Ferry, taste: Taste::Danger, sites: &[Site::River], often: [1.4, 1.2, 0.8], wins: &[Boots, Cape, Legs] },
    Card { event: Event::Camp, taste: Taste::Rest, sites: &[Site::Forest, Site::Foothills, Site::Cliffs, Site::River, Site::Ruins, Site::Snow], often: [3.4, 0.3, 0.0], wins: &[Cape, Legs, Sleeves] },
    Card { event: Event::Hermit, taste: Taste::Talk, sites: &[Site::Forest, Site::Foothills, Site::Cliffs, Site::Snow, Site::Ruins], often: [2.0, 1.0, 0.1], wins: &[Weapon, Cape, Head, Sleeves] },
    Card { event: Event::Captive, taste: Taste::Fight, sites: &[Site::Forest, Site::Foothills, Site::Ruins, Site::Ash, Site::Cave], often: [0.5, 1.3, 1.2], wins: &[Sleeves, Pads, Weapon] },
    Card { event: Event::Blade, taste: Taste::Talk, sites: &[Site::Ruins, Site::Forest, Site::Foothills, Site::Cave, Site::Snow], often: [1.2, 1.2, 0.8], wins: &[Weapon, Head] },
    Card { event: Event::Undead, taste: Taste::Fight, sites: &[Site::Ruins, Site::Graves, Site::Battlefield, Site::Cave], often: [0.5, 1.4, 2.4], wins: &[Head, Chest, Pads, Weapon] },
    Card { event: Event::Lights, taste: Taste::Talk, sites: &[Site::Ruins, Site::Cave], often: [1.4, 1.2, 0.4], wins: &[Head, Chest, Cape] },
    Card { event: Event::Spider, taste: Taste::Boss, sites: &[Site::Cave], often: [0.3, 1.2, 1.4], wins: &[Sleeves, Legs, Cape] },
    Card { event: Event::Mine, taste: Taste::Talk, sites: &[Site::Cave], often: [1.4, 1.1, 0.3], wins: &[Weapon, Chest, Sleeves, Pads] },
    Card { event: Event::Ride, taste: Taste::Danger, sites: &[Site::Cave], often: [0.1, 1.4, 2.4], wins: &[Boots, Pads, Head] },
    Card { event: Event::Worm, taste: Taste::Boss, sites: &[Site::Ash, Site::Snow, Site::Battlefield], often: [0.1, 0.8, 1.6], wins: &[Chest, Pads, Legs] },
    Card { event: Event::Climb, taste: Taste::Danger, sites: &[Site::Cliffs, Site::Foothills, Site::Snow], often: [0.6, 1.4, 1.2], wins: &[Boots, Sleeves, Cape] },
    Card { event: Event::Slide, taste: Taste::Danger, sites: &[Site::Snow, Site::Cliffs, Site::Ash], often: [0.0, 1.1, 2.4], wins: &[Boots, Legs] },
    Card { event: Event::Boulder, taste: Taste::Danger, sites: &[Site::Cliffs, Site::Foothills, Site::Cave, Site::Ruins, Site::Ash], often: [0.1, 1.1, 1.8], wins: &[Boots, Legs, Sleeves] },
    Card { event: Event::Yeti, taste: Taste::Boss, sites: &[Site::Snow], often: [0.2, 1.0, 1.6], wins: &[Pads, Cape, Chest] },
    Card { event: Event::Frozen, taste: Taste::Talk, sites: &[Site::Snow], often: [1.2, 1.2, 0.6], wins: &[Chest, Head, Weapon, Legs] },
    Card { event: Event::Golem, taste: Taste::Boss, sites: &[Site::Foothills, Site::Ruins, Site::Cliffs, Site::Ash, Site::Cave], often: [0.1, 1.0, 1.6], wins: &[Chest, Pads, Weapon] },
    Card { event: Event::Cult, taste: Taste::Fight, sites: &[Site::Ash, Site::Ruins, Site::Cave], often: [0.4, 1.4, 1.8], wins: &[Cape, Weapon, Head] },
    Card { event: Event::Troll, taste: Taste::Boss, sites: &[Site::Forest, Site::River, Site::Foothills, Site::Ruins], often: [0.1, 1.0, 1.6], wins: &[Pads, Chest, Head] },
    Card { event: Event::Horse, taste: Taste::Danger, sites: &[Site::Field, Site::Foothills, Site::Forest], often: [0.2, 1.1, 1.6], wins: &[Cape, Boots] },
    Card { event: Event::Wyvern, taste: Taste::Boss, sites: &[Site::Cliffs, Site::Ash, Site::Ruins, Site::Snow], often: [0.0, 0.4, 0.8], wins: &[Chest, Weapon, Pads] },
];

/// What the mountain is like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Peak {
    /// A long way that hardly goes up at all.
    Gentle,
    /// Up, up, up.
    Steep,
    /// A volcano.
    Fire,
    /// Snow from the first step on.
    Ice,
}

/// How he lost everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    Burnt,
    Battlefield,
    Grave,
    Wreck,
    ThrownOut,
}

/// Somebody who goes with him.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mate {
    pub who: Who,
    /// Scenes in which he comes and goes; he may stay until the end.
    pub from: usize,
    pub to: Option<usize>,
    pub ends: Ends,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Man(Folk),
    Dog,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ends {
    Stays,
    /// Says goodbye.
    Parts,
    /// Turns against him.
    Betrays,
}

/// One chapter of the story.
#[derive(Debug, Clone)]
pub struct Scene {
    pub event: Event,
    pub country: Country,
    pub weather: Weather,
    pub fall: Fall,
    pub mood: Mood,
    /// What he has after it.
    pub wins: Vec<(Slot, u8)>,
    /// A number for everything small.
    pub seed: f32,
    pub boss: bool,
}

pub struct Plan {
    pub class: Class,
    #[cfg(feature = "workbench")]
    pub season: Season,
    #[cfg(feature = "workbench")]
    pub peak: Peak,
    pub start: Start,
    pub home: Country,
    pub sky: Weather,
    pub scenes: Vec<Scene>,
    pub mates: Vec<Mate>,
    pub hole: Hole,
    /// He never gets a weapon, and does not need one.
    #[cfg(any(test, feature = "workbench"))]
    pub bare: bool,
}

fn taste(e: Event) -> Taste {
    CARDS.iter().find(|c| c.event == e).map_or(Taste::Talk, |c| c.taste)
}

fn pick<T: Copy>(rng: &mut Rng, list: &[T]) -> T {
    list[rng.below(list.len())]
}

/// Colours that suit a place in a season, and not those of the last two places again.
fn scheme(rng: &mut Rng, site: Site, season: Season, before: [Option<Scheme>; 2]) -> Scheme {
    use Scheme::{Blood, Bone, Ember, Frost, Gilded, Moss, Rust, Violet, Wild};
    let list: &[Scheme] = match (site, season) {
        (Site::Village, Season::Spring) => &[Moss, Rust, Gilded],
        (Site::Village, Season::Summer) => &[Rust, Moss, Wild],
        (Site::Village, Season::Autumn) => &[Gilded, Rust, Blood],
        (Site::Village, Season::Winter) => &[Frost, Bone, Wild, Violet],
        (Site::Field, Season::Winter) => &[Frost, Bone, Blood],
        (Site::Field, _) => &[Gilded, Rust, Moss, Blood],
        (Site::Forest, Season::Spring) => &[Moss, Wild, Violet],
        (Site::Forest, Season::Summer) => &[Moss, Gilded, Wild, Violet],
        (Site::Forest, Season::Autumn) => &[Gilded, Blood, Rust, Ember],
        (Site::Forest, Season::Winter) => &[Frost, Bone, Violet, Blood],
        (Site::River, Season::Winter) => &[Frost, Bone, Violet],
        (Site::River, _) => &[Frost, Moss, Rust, Wild],
        (Site::Foothills, Season::Winter) => &[Frost, Bone, Wild, Violet, Ember],
        (Site::Foothills, _) => &[Rust, Wild, Moss, Bone, Violet],
        (Site::Cliffs, _) => &[Wild, Rust, Violet, Bone, Blood],
        (Site::Snow, _) => &[Frost, Bone, Violet, Blood, Wild],
        (Site::Ash, _) => &[Ember, Violet, Blood],
        (Site::Cave, _) => &[Violet, Ember, Frost, Rust],
        (Site::Ruins, Season::Winter) => &[Frost, Bone, Violet, Blood, Ember],
        (Site::Ruins, _) => &[Blood, Violet, Bone, Moss],
        (Site::Summit, Season::Winter) => &[Bone, Frost, Violet, Blood],
        (Site::Summit, _) => &[Blood, Ember, Violet, Bone, Gilded],
        (Site::Burnt, _) => &[Ember, Blood],
        (Site::Battlefield, _) => &[Ember, Blood, Bone],
        (Site::Graves, _) => &[Violet, Frost, Bone],
        (Site::Shore, _) => &[Rust, Frost, Ember],
    };
    let new: Vec<Scheme> = list.iter().copied().filter(|s| !before.contains(&Some(*s))).collect();
    if let [_, ..] = new[..] {
        return pick(rng, &new);
    }
    // A short list: at least another one than right before.
    list.iter().copied().find(|s| before[0] != Some(*s)).unwrap_or(list[0])
}

fn sky(rng: &mut Rng, site: Site, s: Scheme) -> Sky {
    let list: &[Sky] = match site {
        Site::Ash | Site::Burnt => &[Sky::Smoke, Sky::Smoke, Sky::Rays],
        Site::Summit => &[Sky::Rays, Sky::Bands, Sky::Rays],
        Site::Snow => &[Sky::Bands, Sky::Plain, Sky::Rays],
        _ => &[Sky::Bands, Sky::Rays, Sky::Plain, Sky::Bands, Sky::Smoke],
    };
    if s == Scheme::Ember { pick(rng, &[Sky::Smoke, Sky::Rays]) } else { pick(rng, list) }
}

fn slope(rng: &mut Rng, peak: Peak, site: Site, t: f32) -> f32 {
    let base = match peak {
        Peak::Gentle => lerp(0.05, 0.13, t),
        Peak::Steep => lerp(0.10, 0.36, t),
        Peak::Fire | Peak::Ice => lerp(0.07, 0.24, t),
    };
    let k = match site {
        Site::Village | Site::Field | Site::Shore | Site::Burnt | Site::Battlefield | Site::Graves => 0.15,
        Site::River => 0.4,
        Site::Cave => 0.35,
        Site::Forest => 0.7,
        Site::Cliffs => 1.3,
        _ => 1.0,
    };
    base * k * rng.range(0.8, 1.2)
}

/// Where the way leads, `t` of the way up.
fn sites(peak: Peak, t: f32) -> &'static [Site] {
    if t < 0.21 {
        return &[Site::Village, Site::Field, Site::Forest];
    }
    match (peak, (t * 3.2) as usize) {
        (Peak::Gentle, 0 | 1) => &[Site::Forest, Site::River, Site::Foothills, Site::Battlefield, Site::Field],
        (Peak::Gentle, _) => &[Site::Foothills, Site::Ruins, Site::River, Site::Cliffs, Site::Forest, Site::Graves],
        (Peak::Steep, 0 | 1) => &[Site::Forest, Site::Foothills, Site::River, Site::Cave],
        (Peak::Steep, _) => &[Site::Cliffs, Site::Cave, Site::Snow, Site::Ruins, Site::Cliffs],
        (Peak::Fire, 0 | 1) => &[Site::Forest, Site::Foothills, Site::Ruins, Site::Cave, Site::Battlefield],
        (Peak::Fire, _) => &[Site::Ash, Site::Cave, Site::Cliffs, Site::Ash, Site::Ruins],
        (Peak::Ice, 0 | 1) => &[Site::Forest, Site::Foothills, Site::River, Site::Snow],
        (Peak::Ice, _) => &[Site::Snow, Site::Cave, Site::Cliffs, Site::Snow, Site::Ruins],
    }
}

/// What the season brings, or a thunderstorm: that one comes with the wild parts of a song.
fn falls(rng: &mut Rng, land: &Country, mood: Mood, event: Event) -> Fall {
    let dry = land.season == Season::Winter
        || matches!(land.site, Site::Cave | Site::Snow | Site::Ash | Site::Burnt | Site::Summit)
        || matches!(event, Event::Gift | Event::Camp | Event::Peace | Event::Princess | Event::Wedding);
    if !dry && rng.chance(if mood == Mood::Wild { 0.38 } else { 0.16 }) { Fall::Rain } else { Fall::of(land.site, land.season) }
}

impl Plan {
    pub fn new(seed: f32, chapters: &[Chapter]) -> Self {
        Self::again(seed, chapters, &[])
    }

    /// The same story in other chapters. What has `begun` already stays as it is.
    pub fn again(seed: f32, chapters: &[Chapter], begun: &[Scene]) -> Self {
        let mut rng = Rng::new(seed, 0x7A1E);
        let n = chapters.len().max(2);
        let class = pick(&mut rng, &CLASSES);
        let peak = pick(&mut rng, &[Peak::Gentle, Peak::Steep, Peak::Steep, Peak::Fire, Peak::Ice]);
        let season = match peak {
            Peak::Ice => pick(&mut rng, &[Season::Winter, Season::Winter, Season::Autumn]),
            _ => pick(&mut rng, &[Season::Spring, Season::Spring, Season::Summer, Season::Summer, Season::Autumn, Season::Autumn, Season::Autumn, Season::Winter]),
        };
        let start = pick(&mut rng, &[Start::Burnt, Start::Burnt, Start::Battlefield, Start::Grave, Start::Wreck, Start::ThrownOut]);
        let hole = pick(&mut rng, &[Hole::Jagged, Hole::Arch, Hole::Torn, Hole::Teeth, Hole::Thorns, Hole::Jagged]);
        // One song in ten is not quite serious.
        let joke = rng.chance(0.10).then(|| pick(&mut rng, &[Event::Solo, Event::Wedding, Event::Map, Event::Imp]));
        let bare = joke.is_none() && rng.chance(0.03) && !class.casts();
        let first = match start {
            Start::Burnt => Site::Burnt,
            Start::Battlefield => Site::Battlefield,
            Start::Grave => Site::Graves,
            Start::Wreck => Site::Shore,
            Start::ThrownOut => Site::Village,
        };
        let mut before = [None; 2];
        let mut country = |rng: &mut Rng, site: Site, t: f32| {
            let season = if t > 0.62 && peak == Peak::Steep && site != Site::Ash { Season::Winter } else { season };
            let s = scheme(rng, site, season, before);
            before = [Some(s), before[0]];
            Country { site, season, scheme: s, slope: slope(rng, peak, site, t) }
        };
        let home = country(&mut rng, first, 0.0);
        // Day and night follow each other all the way up.
        let day = rng.unit();
        let weather = |rng: &mut Rng, c: &Country, t: f32, night: f32| {
            let (wild, high) = match peak {
                Peak::Gentle => (0.35, 0.35),
                Peak::Steep => (0.95, 0.95),
                Peak::Fire => (0.85, 0.7),
                Peak::Ice => (0.75, 0.8),
            };
            // Some caves are dark because nobody thought of a torch.
            let inside = c.site == Site::Cave;
            let torch = Rng::new(seed, 0x70C4 + (t * 500.0) as u32).chance(if inside { 0.62 } else if night > 0.8 { 0.35 } else { 0.0 });
            Weather { torch, scheme: c.scheme, sky: sky(rng, c.site, c.scheme), wild: wild * lerp(0.7, 1.05, t), high, night, near: lerp(0.10, 0.96, t), above: if t > 0.45 { (t - 0.45) / 0.55 } else { 0.0 }, cave: if c.site == Site::Cave { 1.0 } else { 0.0 } }
        };
        let gloom = match start {
            Start::Grave => 0.85,
            Start::Wreck | Start::ThrownOut => rng.range(0.0, 0.7),
            _ => rng.range(0.0, 0.4),
        };
        let home_sky = weather(&mut rng, &home, 0.0, gloom);
        let climax = chapters.iter().position(|c| c.part == Part::Climax);
        // A fight that comes late is the last one, and what follows is the reward.
        let late = climax.is_some_and(|c| c + 2 >= n && c > 0);
        let mut used: Vec<Event> = Vec::new();
        let mut tastes: Vec<Taste> = Vec::new();
        let mut gear = Gear::default();
        let mut scenes: Vec<Scene> = Vec::new();
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let c = chapters.get(i).copied().unwrap_or(Chapter { from: 0.0, to: 20.0, part: Part::Middle, mood: Mood::Flow, peak: 10.0 });
            let boss = Some(i) == climax;
            let last = i + 1 == n;
            if let Some(s) = begun.get(i).filter(|_| !last || begun[i].country.site == Site::Summit) {
                for (slot, l) in &s.wins {
                    *gear.slot(*slot) = *l;
                }
                used.push(s.event);
                tastes.push(taste(s.event));
                scenes.push(Scene { mood: c.mood, boss, ..s.clone() });
                continue;
            }
            let (event, site) = if i == 0 {
                (Event::Gift, Site::Village)
            } else if last {
                let end = joke.unwrap_or_else(|| Self::ending(&mut rng, late, peak));
                (end, Site::Summit)
            } else if boss && late {
                let e = if rng.chance(0.65) { Event::Dragon } else { Event::Rival };
                (e, Site::Summit)
            } else {
                Self::draw(&mut rng, peak, t, c.mood, boss, &used, &tastes, &gear, bare)
            };
            let mut land = country(&mut rng, site, t);
            if boss && late {
                land.slope = 0.10;
            }
            if last && late {
                // The same place, seen again after the fight.
                if let Some(s) = scenes.last() {
                    land = Country { slope: 0.06, ..s.country };
                }
            }
            let turn = (day + i as f32 * 0.21).fract();
            let mut night: f32 = if turn > 0.72 { 1.0 } else if turn > 0.60 { 0.5 } else { 0.0 };
            if event == Event::Camp {
                night = 1.0;
            }
            if matches!(event, Event::Peace | Event::Wedding | Event::Princess) {
                night = 0.0;
            }
            let mut sky = weather(&mut rng, &land, t, night);
            let fall = falls(&mut Rng::new(seed, 0x4A1 + i as u32), &land, c.mood, event);
            if fall == Fall::Rain {
                (sky.sky, sky.night) = (Sky::Smoke, sky.night.max(0.35));
            }
            let wins = Self::wins(&mut rng, event, i, n, &gear, bare);
            for (s, l) in &wins {
                *gear.slot(*s) = *l;
            }
            used.push(event);
            tastes.push(taste(event));
            scenes.push(Scene { event, country: land, fall, weather: sky, mood: c.mood, wins, seed: rng.unit(), boss });
        }
        let mates = Self::company(&mut rng, &mut scenes, n, late, begun.len());
        Self {
            class,
            #[cfg(feature = "workbench")]
            season,
            #[cfg(feature = "workbench")]
            peak,
            start,
            home,
            sky: home_sky,
            scenes,
            mates,
            hole,
            #[cfg(any(test, feature = "workbench"))]
            bare,
        }
    }

    fn ending(rng: &mut Rng, late: bool, peak: Peak) -> Event {
        let r = rng.unit();
        if late {
            // The fight is over: this is what he gets for it.
            return if r < 0.24 { Event::Hoard } else if r < 0.48 { Event::Princess } else if r < 0.68 { Event::Peace } else if r < 0.84 { Event::Throne } else { Event::Nothing };
        }
        let dragon = if peak == Peak::Fire { 0.40 } else { 0.26 };
        if r < dragon {
            return Event::Dragon;
        }
        pick(rng, &[Event::Riddle, Event::Riddle, Event::Rival, Event::Rival, Event::Hoard, Event::Princess, Event::Peace, Event::Peace, Event::Nothing, Event::Throne])
    }

    /// The next thing that happens, and where.
    #[allow(clippy::too_many_arguments)]
    fn draw(rng: &mut Rng, peak: Peak, t: f32, mood: Mood, boss: bool, used: &[Event], tastes: &[Taste], gear: &Gear, bare: bool) -> (Event, Site) {
        let here = sites(peak, t);
        let m = match mood {
            Mood::Calm => 0,
            Mood::Flow => 1,
            Mood::Wild => 2,
        };
        let armed = gear.weapon > 0 || bare;
        let weight = |c: &Card, here: &[Site]| -> f32 {
            if used.contains(&c.event) || !c.sites.iter().any(|s| here.contains(s)) {
                return 0.0;
            }
            let mut k = c.often[m];
            if boss {
                k = if c.taste == Taste::Boss { 3.0 } else if matches!(c.event, Event::Undead | Event::Raid | Event::Ambush | Event::Slide | Event::Ride) { 0.5 } else { 0.0 };
            } else if c.taste == Taste::Boss && !armed {
                k *= 0.05;
            }
            // Not the same kind of thing again and again.
            if tastes.last() == Some(&c.taste) {
                k *= 0.22;
            }
            // Without a weapon he looks for one first.
            if !armed && c.wins.first() == Some(&Weapon) {
                k *= 3.0;
            }
            k
        };
        let all: &[Site] = &[Site::Village, Site::Field, Site::Forest, Site::River, Site::Foothills, Site::Cave, Site::Cliffs, Site::Snow, Site::Ash, Site::Ruins, Site::Graves, Site::Battlefield];
        for near in [here, &all[2..], all] {
            let sum: f32 = CARDS.iter().map(|c| weight(c, near)).sum();
            if sum <= 0.0 {
                continue;
            }
            let mut at = rng.unit() * sum;
            for c in CARDS {
                at -= weight(c, near);
                if at <= 0.0 && weight(c, near) > 0.0 {
                    let fit: Vec<Site> = near.iter().copied().filter(|s| c.sites.contains(s)).collect();
                    return (c.event, pick(rng, &fit));
                }
            }
        }
        // Everything has happened already: bandits always find somebody.
        (Event::Ambush, Site::Foothills)
    }

    /// He should have everything when he stands on the top, and something new after every step.
    fn wins(rng: &mut Rng, event: Event, i: usize, n: usize, gear: &Gear, bare: bool) -> Vec<(Slot, u8)> {
        if i + 1 >= n {
            return Vec::new();
        }
        let steps = (n - 1) as f32;
        let level = ((i as f32 + 1.0) / steps * 3.4).round().clamp(1.0, 3.0) as u8;
        let mut now = *gear;
        let most = |s: Slot| if s == Weapon { level + 1 } else { level };
        let mut wants: Vec<Slot> = Vec::new();
        if i == 0 {
            wants.extend_from_slice(if rng.chance(0.5) { &[Boots, Legs] } else { &[Legs, Boots] });
        } else if let Some(c) = CARDS.iter().find(|c| c.event == event) {
            // Nobody stands on the top with a rusty blade.
            if i + 3 >= n && now.weapon < 3 {
                wants.push(Weapon);
            }
            wants.extend_from_slice(c.wins);
        }
        let mut rest = vec![Chest, Pads, Boots, Legs, Sleeves, Head, Cape, Weapon];
        for i in (1..rest.len()).rev() {
            rest.swap(i, rng.below(i + 1));
        }
        // What he lacks most comes first.
        rest.sort_by_key(|s| *now.slot(*s));
        wants.extend(rest);
        let missing: u32 = [Boots, Legs, Sleeves, Chest, Pads, Head, Cape].iter().map(|s| u32::from(3 - (*now.slot(*s)).min(3))).sum::<u32>() + u32::from(4 - now.weapon.min(4));
        let left = (n - 1 - i) as f32;
        let count = ((missing as f32 / left / if n < 7 { 1.7 } else { 1.25 }).ceil() as usize).clamp(1, if n < 7 { 4 } else { 3 });
        let mut out: Vec<(Slot, u8)> = Vec::new();
        for s in wants {
            if out.len() >= count {
                break;
            }
            if s == Weapon && (bare || i == 0) {
                continue;
            }
            let has = *now.slot(s);
            if has < most(s) && out.iter().all(|o| o.0 != s) {
                // A step at a time, unless there is no time for that.
                let to = if n < 8 { most(s) } else { (has + 1).max(most(s) - 1) };
                *now.slot(s) = to;
                out.push((s, to));
            }
        }
        out
    }

    /// Who goes with him, and for how long.
    fn company(rng: &mut Rng, scenes: &mut [Scene], n: usize, late: bool, begun: usize) -> Vec<Mate> {
        let mut out = Vec::new();
        if n < 5 || rng.chance(0.24) || begun + 3 > n {
            return out;
        }
        let who = if rng.chance(0.16) { Who::Dog } else { Who::Man(pick(rng, &[Folk::Archer, Folk::Squire, Folk::Thief, Folk::Shieldmaid, Folk::Shieldmaid, Folk::Bard])) };
        // Whoever he sets free comes with him.
        let free = scenes.iter().position(|s| s.event == Event::Captive).filter(|i| *i >= begun);
        let last = n - 1;
        let from = free.unwrap_or(1 + rng.below((n / 3).max(1))).max(begun).min(last - 1);
        let r = rng.unit();
        let ends = if who == Who::Dog || r < 0.42 { Ends::Stays } else if r < 0.70 { Ends::Parts } else { Ends::Betrays };
        let mut to = None;
        if ends != Ends::Stays {
            let a = from + 2;
            if a < last {
                let at = a + rng.below(last - a);
                to = Some(at);
                if ends == Ends::Betrays {
                    if at + 1 < last && scenes[at].event != Event::Captive && !scenes[at].boss {
                        scenes[at].event = Event::Betrayal;
                    } else if scenes[last].event != Event::Rival {
                        to = Some(last);
                        if !late && !matches!(scenes[last].event, Event::Solo | Event::Wedding | Event::Map | Event::Imp) {
                            scenes[last].event = Event::Rival;
                        }
                    }
                }
            }
        }
        let ends = if to.is_none() { Ends::Stays } else { ends };
        out.push(Mate { who, from, to, ends });
        if n > 8 && rng.chance(0.35) {
            let other = if who == Who::Dog { Who::Man(Folk::Squire) } else { Who::Dog };
            let from = (from + 2 + rng.below(3)).min(last - 1);
            out.push(Mate { who: other, from, to: None, ends: Ends::Stays });
        }
        out
    }

    /// Where an event can happen, for the workbench.
    #[cfg(feature = "workbench")]
    pub fn sites_of(e: Event) -> &'static [Site] {
        CARDS.iter().find(|c| c.event == e).map_or(if e == Event::Gift { &[Site::Village] } else if e == Event::Betrayal { &[Site::Cliffs, Site::Forest] } else { &[Site::Summit] }, |c| c.sites)
    }

    /// Everything he owns when scene `i` begins.
    pub fn gear(&self, i: usize) -> Gear {
        let mut g = Gear::default();
        for s in self.scenes.iter().take(i) {
            for (slot, l) in &s.wins {
                let v = g.slot(*slot);
                *v = (*v).max(*l);
            }
        }
        g
    }

    /// Who is with him when scene `i` begins.
    pub fn with(&self, i: usize) -> Vec<Mate> {
        self.mates.iter().copied().filter(|m| m.from < i && m.to.map_or(true, |t| t >= i)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tale::script;

    #[test]
    fn every_song_has_a_story_that_leads_to_the_top() {
        let mut jokes = 0;
        let mut classes = std::collections::HashSet::new();
        let mut events = std::collections::HashSet::new();
        for k in 0..1500 {
            let seed = k as f32 / 1500.0;
            let secs = 40.0 + (k * 37 % 560) as f32;
            let chapters = script::guess(secs, seed);
            let p = Plan::new(seed, &chapters);
            assert_eq!(p.scenes.len(), chapters.len());
            assert_eq!(p.scenes[0].country.site, Site::Village, "he begins in a village");
            assert_eq!(p.scenes[p.scenes.len() - 1].country.site, Site::Summit);
            classes.insert(p.class);
            for s in &p.scenes {
                events.insert(s.event);
            }
            jokes += u32::from(matches!(p.scenes[p.scenes.len() - 1].event, Event::Solo | Event::Wedding | Event::Map | Event::Imp));
            // Something new after every step, until he has all of it.
            let mut g = p.gear(p.scenes.len());
            let full = [Boots, Legs, Sleeves, Chest, Pads, Head, Cape].iter().filter(|s| *g.slot(**s) >= 2).count();
            if p.scenes.len() >= 6 {
                assert!(full >= 5, "{} scenes, only {full} good things: {g:?}", p.scenes.len());
                assert!(p.bare || g.weapon >= 3, "{g:?}");
            }
            for w in p.scenes.windows(2) {
                assert!(w[0].event != w[1].event || w[0].event == Event::Ambush, "twice the same: {:?}", w[0].event);
            }
        }
        assert_eq!(classes.len(), CLASSES.len());
        assert!((90..230).contains(&jokes), "{jokes} of 1500");
        assert!(events.len() > 38, "{} events", events.len());
    }

    #[test]
    fn the_same_song_has_the_same_story() {
        let c = script::guess(230.0, 0.4);
        let (a, b) = (Plan::new(0.31, &c), Plan::new(0.31, &c));
        assert!(a.scenes.iter().zip(&b.scenes).all(|(a, b)| a.event == b.event && a.country == b.country && a.wins == b.wins));
        assert_eq!(a.mates, b.mates);
    }
}
