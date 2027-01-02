//! What happens at each place. Every event builds its scene ahead of the hero and writes a [`Script`]
//! that is played when he is there.

mod foes;
mod start;
mod top;
mod trials;
mod village;
mod wilds;

use std::collections::VecDeque;
use std::sync::Arc;

use egui::vec2;

use super::air::Hues;
use super::beasts::{Deed, Kind};
use super::fight::{let_go, pass_blow};
use super::folk::{Folk, Slot};
use super::land::{Season, Site};
use super::person::{Act, Still};
use super::plan::{Event, Mate, Plan, Scene, Who};
use super::poses::Blow;
use super::props::{Item, wilds as nature};
use super::signs::Sign;
use super::world::{Cue, HERO, Script, World, pace};
use crate::progress_bar::scene::rng::Rng;
use crate::tale::script::Mood;

pub use start::opening;

/// What an event needs to be built.
pub struct Set<'a> {
    pub w: &'a mut World,
    pub s: Script,
    /// Middle of the place.
    pub x: f32,
    pub scene: &'a Scene,
    pub hues: Hues,
    pub rng: Rng,
    /// Those who come or go in this scene.
    pub comes: Option<Mate>,
    pub goes: Option<Mate>,
    /// Somebody who is with him turns against him here.
    pub traitor: bool,
    /// It is the last scene: he stays.
    pub last: bool,
}

/// How much room an event wants, and how long before the big moment he should be there.
pub struct Room {
    pub long: f32,
    pub lead: f32,
    pub bare: bool,
}

pub fn room(e: Event) -> Room {
    let (long, lead, bare) = match e {
        Event::Gift => (12.0, 4.6, false),
        Event::Smith => (13.0, 7.0, true),
        Event::Chop => (14.0, 7.5, true),
        Event::Build => (15.0, 7.5, true),
        Event::Brawl | Event::Raid => (18.0, 7.5, false),
        Event::Ambush | Event::Undead | Event::Cult | Event::Wolves => (20.0, 8.0, false),
        Event::Camp => (14.0, 9.0, true),
        Event::Hermit | Event::Wagon | Event::Captive => (15.0, 7.0, true),
        Event::Blade | Event::Frozen | Event::Mine | Event::Lights => (14.0, 6.5, true),
        Event::Bear | Event::Troll | Event::Golem | Event::Yeti | Event::Worm | Event::Spider | Event::Wyvern => (24.0, 9.0, true),
        Event::Bridge => (30.0, 6.5, true),
        Event::Climb => (22.0, 7.0, true),
        Event::Slide | Event::Boulder | Event::Ride | Event::Horse | Event::Ferry => (12.0, 6.0, false),
        Event::Betrayal => (18.0, 6.5, false),
        Event::Dragon => (34.0, 9.5, true),
        Event::Rival => (22.0, 8.5, true),
        Event::Riddle => (20.0, 8.0, true),
        Event::Hoard | Event::Princess | Event::Throne | Event::Nothing | Event::Peace | Event::Solo | Event::Wedding | Event::Map | Event::Imp => (22.0, 6.5, true),
    };
    Room { long, lead, bare }
}

/// Builds the scene of an event and writes down what happens there.
pub fn build(t: &mut Set<'_>) {
    match t.scene.event {
        Event::Gift => village::gift(t),
        Event::Smith => village::smith(t),
        Event::Brawl => village::brawl(t),
        Event::Raid => village::raid(t),
        Event::Build => village::build(t),
        Event::Chop => wilds::chop(t),
        Event::Camp => wilds::camp(t),
        Event::Hermit => wilds::hermit(t),
        Event::Wagon => wilds::wagon(t),
        Event::Bridge => wilds::bridge(t),
        Event::Ferry => wilds::ferry(t),
        Event::Horse => wilds::horse(t),
        Event::Ambush => foes::ambush(t),
        Event::Wolves => foes::wolves(t),
        Event::Undead => foes::undead(t),
        Event::Cult => foes::cult(t),
        Event::Captive => foes::captive(t),
        Event::Betrayal => foes::betrayal(t),
        Event::Bear => foes::boss(t, Kind::Bear),
        Event::Troll => foes::boss(t, Kind::Troll),
        Event::Golem => foes::boss(t, Kind::Golem),
        Event::Yeti => foes::boss(t, Kind::Yeti),
        Event::Worm => foes::boss(t, Kind::Worm),
        Event::Spider => foes::boss(t, Kind::Spider),
        Event::Wyvern => {
            // Between the cliffs a griffin has its nest as well.
            let high = matches!(t.scene.country.site, Site::Cliffs | Site::Snow);
            let kind = if high && t.rng.chance(0.55) { Kind::Griffin } else { Kind::Dragon };
            foes::boss(t, kind)
        }
        Event::Blade => trials::blade(t),
        Event::Frozen => trials::frozen(t),
        Event::Mine => trials::mine(t),
        Event::Lights => trials::lights(t),
        Event::Ride => trials::ride(t),
        Event::Climb => trials::climb(t),
        Event::Slide => trials::slide(t),
        Event::Boulder => trials::boulder(t),
        Event::Dragon => top::dragon(t),
        Event::Rival => top::rival(t),
        Event::Riddle => top::riddle(t),
        Event::Hoard => top::hoard(t),
        Event::Princess => top::princess(t),
        Event::Throne => top::throne(t),
        Event::Peace => top::peace(t),
        Event::Nothing => top::nothing(t),
        Event::Solo => top::solo(t),
        Event::Wedding => top::wedding(t),
        Event::Map => top::map(t),
        Event::Imp => top::imp(t),
    }
}

impl Set<'_> {
    /// Somebody stands `off` metres from the middle.
    pub fn person(&mut self, f: Folk, off: f32, facing: f32) -> usize {
        self.w.person(f, self.x + off, facing)
    }

    pub fn beast(&mut self, k: Kind, size: f32, off: f32, facing: f32) -> usize {
        self.w.beast(k, size, self.x + off, facing)
    }

    /// Something that stands there and never moves.
    pub fn put(&mut self, item: Item, off: f32, z: f32) {
        self.w.land.stand(Arc::new(item), self.x + off, z, 1.0, false);
    }

    pub fn put_flat(&mut self, item: Item, off: f32, z: f32, size: f32, flip: bool) {
        self.w.land.stand(Arc::new(item), self.x + off, z, size, flip);
    }

    pub fn thing(&mut self, item: Item, off: f32, z: f32) -> usize {
        self.w.thing(item, self.x + off, z)
    }

    pub fn wins(&self) -> Vec<(Slot, u8)> {
        self.scene.wins.clone()
    }

    pub fn pick<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.rng.below(list.len())]
    }

    /// He runs to this place; `lead` seconds before the big moment he is there.
    pub fn arrive(&mut self, off: f32) {
        let to = self.x + off;
        let lead = room(self.scene.event).lead;
        let mut way = Way { to, lead, hurdles: between(self.w, &mut self.rng, self.scene, to - 7.0) };
        self.s.then(move |w, c| way.step(w, c));
    }

    /// The camera stands still while something happens here.
    pub fn watch(&mut self, off: f32, high: f32) {
        self.s.watch(off, high);
    }

    /// What he wins flies to him from somebody, so that it arrives in the big moment.
    pub fn win_from(&mut self, id: usize) {
        let wins = self.wins();
        self.s.before(0.72);
        self.s.now(move |w| {
            w.keep(id, Still::Give);
            let heart = w.heart(id);
            let from = w.p(id).map_or(heart, |p| p.hand());
            w.gain(from, &wins);
        });
        self.s.gained();
        self.s.now(|w| w.air.flare = w.air.flare.max(0.35));
        self.s.decided();
    }

    /// He is happy for a moment.
    pub fn cheer(&mut self, secs: f32) {
        self.s.now(|w| {
            w.arm(HERO, true);
            w.keep(HERO, Still::Cheer);
        });
        self.s.wait(secs);
    }

    /// A few words about where he wants to go.
    pub fn greet(&mut self, id: usize) {
        self.s.meet(HERO, id);
        let first = self.pick(&[Sign::Ask, Sign::Ask, Sign::Shout, Sign::Dots]);
        self.s.say(id, first);
        self.s.wait(0.75);
        self.s.say(HERO, Sign::Mountain);
        self.s.wait(0.85);
    }

    /// The friend who comes in this scene, at this place.
    pub fn mate(&mut self, off: f32, facing: f32) -> Option<usize> {
        let m = self.comes?;
        Some(match m.who {
            Who::Man(f) => self.person(f, off, facing),
            Who::Dog => self.beast(Kind::Dog, 1.0, off, facing),
        })
    }

    /// He comes along.
    pub fn joins(&mut self, id: usize) {
        self.s.now(move |w| {
            w.say(id, Sign::Road);
            w.join(id);
        });
        self.s.wait(0.35);
    }

    /// At the end of every scene: he goes on, and whoever wants to go another way does so.
    pub fn leave(&mut self) {
        if let Some(id) = self.goes.and_then(|m| self.friend(m.who)) {
            self.s.now(move |w| {
                w.leave(id);
                w.face(id, HERO);
                w.face(HERO, id);
                w.act(id, Act::Wave);
                w.say(id, Sign::Heart);
            });
            self.s.wait(0.9);
            self.s.now(move |w| {
                let x = w.at(id).x;
                w.go(id, x - 40.0, 4.0);
            });
        }
        self.s.now(|w| {
            w.decided = true;
            w.lend(None);
            if !w.hero.busy() {
                w.act(HERO, Act::Free);
            }
            w.hero.look = None;
        });
        self.s.follow();
    }

    /// The number of a friend who is already with him.
    pub fn friend(&self, who: Who) -> Option<usize> {
        match who {
            Who::Man(f) => self.w.cast.iter().find(|a| a.friend.is_some() && a.folk == f).map(|a| a.id),
            Who::Dog => self.w.beasts.iter().find(|a| a.friend.is_some() && a.kind == Kind::Dog).map(|a| a.id),
        }
    }
}

/// Things on the road between two places.
#[derive(Debug, Clone)]
enum What {
    /// He jumps over it: half its width and its height.
    Jump(f32, f32),
    /// Shoots out of the ground in front of him, then the same.
    Burst(usize),
    /// Comes at him and is cut down in passing.
    Foe(usize),
    /// Birds that fly away.
    Birds(Vec<usize>),
    /// Somebody who greets him.
    Passer(usize),
}

struct Hurdle {
    x: f32,
    what: What,
    stage: u8,
    t: f32,
}

/// The way to the next place.
struct Way {
    to: f32,
    lead: f32,
    hurdles: VecDeque<Hurdle>,
}

/// Fills the road between here and the next place.
fn between(w: &mut World, rng: &mut Rng, scene: &Scene, to: f32) -> VecDeque<Hurdle> {
    let mut out = VecDeque::new();
    let hues = w.land.country.scheme.hues();
    let site = scene.country.site;
    let wild = match w.mood {
        Mood::Calm => 0.25,
        Mood::Flow => 0.6,
        Mood::Wild => 1.0,
    };
    // Not in sight yet, and not in the middle of another place.
    let mut x = (w.hero.at.x + w.ahead[0] + 13.0).max(w.land.open + 3.0);
    let armed = w.gear.weapon > 0;
    let mut last = 9;
    while x < to - 3.0 {
        let r = rng.unit();
        let kind = if r < 0.34 { 0 } else if r < 0.34 + 0.30 * wild && armed { 1 } else if r < 0.80 { 2 } else if matches!(site, Site::Village | Site::Field | Site::Forest | Site::River) { 3 } else { 4 };
        if kind == last {
            x += 2.0;
            last = 9;
            continue;
        }
        last = kind;
        let what = match kind {
            0 => {
                let (item, size) = match site {
                    Site::Village | Site::Field | Site::Forest | Site::River => (nature::log(&hues, rng), rng.range(0.85, 1.1)),
                    Site::Snow => (nature::spikes(&hues, rng, true), 0.55),
                    _ => (nature::spikes(&hues, rng, false), 0.55),
                };
                let (half, high) = if size < 0.7 { (0.55, 1.0) } else { (1.0 * size, 0.8 * size) };
                w.land.stand(Arc::new(item), x, -0.05, size, rng.chance(0.5));
                What::Jump(half, high)
            }
            1 => {
                let folk = match site {
                    Site::Ruins | Site::Graves | Site::Battlefield => Folk::Skeleton,
                    Site::Ash => Folk::Cultist,
                    Site::Cave => Folk::Skeleton,
                    _ => Folk::Bandit,
                };
                let wolf = matches!(site, Site::Snow | Site::Forest) && rng.chance(0.5);
                let id = if wolf { w.beast(Kind::Wolf, 1.0, x + 4.0, -1.0) } else { w.person(folk, x + 4.0, -1.0) };
                w.arm(id, true);
                w.is_foe(id);
                What::Foe(id)
            }
            2 => What::Birds((0..3 + rng.below(4)).map(|i| {
                let id = w.beast(if site == Site::Cave { Kind::Bat } else { Kind::Crow }, rng.range(0.9, 1.4), x + (i as f32 - 2.0) * rng.range(0.4, 0.8), if rng.chance(0.5) { 1.0 } else { -1.0 });
                if let Some(m) = w.monster(id) {
                    m.b.depth(rng.range(-1.6, 0.5));
                }
                id
            }).collect()),
            3 => {
                let f = [Folk::Farmer, Folk::Wife, Folk::Merchant, Folk::Guard, Folk::Monk, Folk::Woodcutter][rng.below(6)];
                let id = w.person(f, x + 2.0, -1.0);
                if let Some(p) = w.p(id) {
                    p.z = -1.7;
                }
                What::Passer(id)
            }
            _ => {
                let ice = scene.country.season == Season::Winter;
                let id = w.thing(nature::spikes(&hues, rng, ice), x, 0.0);
                if let Some(t) = w.moving(id) {
                    (t.size, t.wait) = (0.62, true);
                }
                What::Burst(id)
            }
        };
        out.push_back(Hurdle { x, what, stage: 0, t: 0.0 });
        x += rng.range(9.0, 17.0) * [1.5, 1.15, 0.9][w.mood as usize % 3];
    }
    out
}

impl Way {
    fn step(&mut self, w: &mut World, c: &Cue) -> bool {
        let x = w.hero.at.x;
        let beat = w.audio.kick || w.audio.snare;
        let mut done = false;
        if let Some(h) = self.hurdles.front_mut() {
            let d = h.x - x;
            if h.stage > 0 {
                h.t += c.dt;
            }
            match &h.what {
                What::Jump(half, high) => done = Self::jump(w, d, *half, *high, beat),
                What::Burst(id) => {
                    if h.stage == 0 {
                        if d < 6.5 && beat || d < 4.6 {
                            if let Some(t) = w.moving(*id) {
                                t.wait = false;
                            }
                            w.stamp(h.x, 2.0);
                            w.quake(0.35);
                            h.stage = 1;
                        }
                    } else {
                        done = Self::jump(w, d, 0.6, 1.1, beat);
                    }
                }
                What::Foe(id) => {
                    let id = *id;
                    let d = w.at(id).x - x;
                    match h.stage {
                        0 => {
                            if d < 12.0 {
                                let pace = if w.is_beast(id) { 6.0 } else { 4.6 };
                                w.go(id, x - 3.0, pace);
                                w.arm(HERO, true);
                            }
                            let blow = pass_blow(w);
                            let far = matches!(blow, Blow::Cast | Blow::Shoot);
                            let (from, least) = if far { (9.0, 5.0) } else { (w.hero.reach() + 1.9, w.hero.reach() + 0.95) };
                            if !w.hero.busy() && (d < from && beat || d < least) {
                                w.hero.drive = !far;
                                w.hero.facing = 1.0;
                                w.act(HERO, Act::Strike(blow));
                                w.last = blow;
                                h.stage = 1;
                            }
                        }
                        1 => {
                            if w.hero.landed() {
                                if matches!(w.last, Blow::Cast | Blow::Shoot) {
                                    let_go(w, HERO, id);
                                    h.stage = 2;
                                } else {
                                    let b = w.last;
                                    w.slay(id, b, vec2(1.0, 0.3), None);
                                    done = true;
                                }
                            } else if h.t > 1.0 {
                                done = true;
                            }
                        }
                        _ => {
                            let hit = w.hits.iter().find(|s| s.whom == id && s.by == HERO).map(|s| s.kind);
                            if hit.is_some() || h.t > 1.6 {
                                w.slay(id, Blow::Cast, vec2(1.0, 0.3), hit);
                                done = true;
                            }
                        }
                    }
                }
                What::Birds(list) => {
                    if d < 4.2 {
                        for (i, id) in list.clone().into_iter().enumerate() {
                            let p = w.at(id);
                            let to = p + vec2(4.0 + 1.7 * i as f32, 9.0 + (i * 7 % 5) as f32);
                            if let Some(m) = w.monster(id) {
                                m.b.tell(Deed::Fly { to, pace: 7.0 + (i % 3) as f32 });
                            }
                        }
                        done = true;
                    }
                }
                What::Passer(id) => {
                    if d < 5.0 {
                        let id = *id;
                        w.act(id, Act::Wave);
                        w.face(id, HERO);
                        done = true;
                    }
                }
            }
        }
        if done || self.hurdles.front().is_some_and(|h| h.x < x - 6.0) {
            self.hurdles.pop_front();
        }
        if !w.hero.busy() {
            w.hero.drive = false;
        }
        let left = self.to - x;
        if left < 0.35 && !w.hero.busy() {
            w.hero.drive = false;
            w.arm(HERO, false);
            return true;
        }
        if !w.hero.busy() {
            // As fast as the music, a little faster or slower so that he is there in time.
            let usual = pace(c.mood);
            let time = c.to_peak - self.lead;
            let pace = if w.rush { usual * 1.4 } else { (left / time.max(0.3)).clamp(usual * 0.80, usual * 1.5) };
            w.hero.go(self.to, pace);
        }
        false
    }

    fn jump(w: &mut World, d: f32, half: f32, high: f32, beat: bool) -> bool {
        if d < -half {
            return true;
        }
        if w.hero.busy() || !(d < half + 2.3 && beat || d < half + 1.2) {
            return false;
        }
        let to = w.hero.at.x + d + half + 1.1;
        let long = to - w.hero.at.x;
        // As long in the air as he would need on the ground.
        let secs = long / w.hero.speed.max(4.5);
        let high = (17.0 * secs * secs / 8.0).clamp(high + 0.25, high + 1.1);
        w.act(HERO, Act::Leap { to, high });
        w.leaps.push_back([w.hero.at.x, to, high]);
        true
    }
}

/// Everything about one scene: builds the country, the place and the way there.
pub fn prepare(w: &mut World, plan: &Plan, i: usize, secs: f32) -> Script {
    let scene = &plan.scenes[i];
    let r = room(scene.event);
    let [carried, takes] = w.ahead;
    let far = ((secs - takes - r.lead) * pace(w.mood)).clamp(0.0, 130.0);
    let goal = w.hero.at.x + carried + far;
    let before = w.land.country.site;
    if scene.country != w.land.country {
        if before != Site::Cave && scene.country.site != Site::Cave {
            // The last thing in the old country shows the way into the new one.
            let old = w.land.country.scheme.hues();
            let post = super::props::homes::signpost(&old, &mut Rng::new(scene.seed, 0x516));
            let x = w.land.end() - 1.7;
            w.land.stand(Arc::new(post), x, -1.72, 1.12, false);
        }
        w.enter(scene.country, scene.weather, scene.fall);
    } else {
        w.change(scene.weather, scene.fall);
    }
    let border = w.land.end();
    let hues = scene.country.scheme.hues();
    let mut rng = Rng::new(scene.seed, 0xAC7);
    if (before == Site::Cave) != (scene.country.site == Site::Cave) {
        // Into the mountain, or out of it.
        let out = before == Site::Cave;
        let item = super::props::heights::mouth(&hues, &mut rng, out);
        w.land.cut(&mut w.rng, border + 6.0);
        w.land.stand(Arc::new(item), border + if out { 4.3 } else { -4.3 }, 1.05, 1.0, false);
    }
    // The end of the earth may be further away than the place should be.
    let room = r.long * 0.5 + 3.0;
    if goal - room > w.land.end() {
        w.land.cut(&mut w.rng, goal - room);
    }
    let comes = plan.mates.iter().copied().find(|m| m.from == i);
    let goes = plan.mates.iter().copied().find(|m| m.to == Some(i) && m.ends == super::plan::Ends::Parts);
    let special = matches!(scene.event, Event::Bridge | Event::Climb | Event::Ferry);
    let x = if special { w.land.free() + r.long * 0.5 } else { w.land.site(&mut w.rng, r.long, r.bare) };
    let traitor = plan.mates.iter().any(|m| m.to == Some(i) && m.ends == super::plan::Ends::Betrays);
    let mut t = Set { w, s: Script::default(), x, scene, hues, rng, comes, goes, traitor, last: i + 1 == plan.scenes.len() };
    t.s.now(move |w| {
        w.place = x;
        w.decided = false;
        w.cam.chased = false;
    });
    build(&mut t);
    if !t.last {
        t.leave();
    }
    t.w.ahead = [0.0; 2];
    t.s
}

/// He is on the top, and the song goes on: he looks around, lifts his weapon when it is loud, and
/// rests when it is not.
pub struct Rest {
    wait: f32,
    turn: usize,
}

impl Default for Rest {
    fn default() -> Self {
        Self { wait: 3.5, turn: 0 }
    }
}

impl Rest {
    pub fn step(&mut self, w: &mut World, dt: f32) {
        if w.goes_on {
            let x = w.hero.at.x;
            let v = pace(w.mood);
            w.go(HERO, x + 12.0, v);
            return;
        }
        if w.closing {
            return;
        }
        // Higher and further away, slowly.
        w.cam.slow = 6.0;
        w.cam.high = (w.cam.high + 0.12 * dt).min(13.5);
        self.wait -= dt;
        if self.wait > 0.0 || !(w.audio.kick || self.wait < -1.0) {
            return;
        }
        self.turn += 1;
        self.wait = w.rng.range(3.2, 5.5);
        if w.audio.loud > 0.5 {
            // The mountain answers him.
            if w.deck.is_none() && !w.stays {
                w.arm(HERO, true);
                w.keep(HERO, if self.turn % 2 == 0 { Still::Cheer } else { Still::Lift });
            }
            let (p, gem) = (w.hero.tip(), w.gem());
            let x = w.hero.at.x + w.rng.range(-8.0, 8.0);
            let y = w.land.y(x);
            w.sparks.ring(p, 0.3, 3.4, gem, 0.5);
            w.sparks.bolt(&mut w.rng, super::film::v3(x + 1.0, y + 12.0, -4.2), super::film::v3(x, y, -3.4), 0.09, gem);
            w.air.flare = w.air.flare.max(0.4);
            w.quake(0.4);
            for id in w.friends() {
                w.keep(id, Still::Cheer);
            }
        } else if w.deck.is_none() && !w.stays {
            w.arm(HERO, false);
            let rests = [Still::Gaze, Still::Rest, Still::Gaze, Still::Kneel];
            w.keep(HERO, rests[self.turn % rests.len()]);
            for (i, id) in w.friends().into_iter().enumerate() {
                w.keep(id, rests[(self.turn + i + 1) % rests.len()]);
            }
        }
    }
}
