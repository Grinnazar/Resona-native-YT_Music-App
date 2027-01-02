//! Everything that is on the stage right now, and the hands that move it: the hero, everybody he
//! meets, beasts, things that roll and fly, the camera. The story says what happens in [`Script`]s.

use std::collections::VecDeque;
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::air::{Air, Border, Hue, Hues, Weather};
use super::arms::Arm;
use super::beasts::{self, Beast, Deed, Kind};
use super::fight::{Boss, Fight};
use super::film::{Air as Lit, Eye, Film, Glow, Place, Quat, Rim, Tone, v3};
use super::folk::{self, Class, Folk, Gear, Slot};
use super::fx::Cuts;
use super::land::{Country, Land, color, draw_item};
use super::paper::{Model, shade};
use super::person::{Act, Person, Still};
use super::poses::{Blow, Work};
use super::props::Item;
use super::puppet::{Body, Cut, Scene};
use super::signs::{Bubble, Sign, Signs, of};
use super::sparks::{Fall, Missile, Missiles, Shot, Sparks};
use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{Rgb, Rng, Spring, ease, lerp, mix_rgb, noise1, smoothstep};
use crate::tale::script::Mood;

/// The hero's number; everybody else gets another one.
pub const HERO: usize = 0;
/// Height of what the camera shows of the road when nothing special happens, in metres.
pub const USUAL: f32 = 7.9;

/// What becomes of somebody who lost.
#[derive(Debug, Clone, Copy)]
pub enum End {
    /// Cut in two along the way of the blade.
    Cut(Cut),
    /// Turns to ash, ice or shreds.
    Shreds,
    /// Lies where he fell and folds up after a while.
    Lies,
}

pub struct Actor {
    pub id: usize,
    pub folk: Folk,
    pub p: Person,
    /// Goes with him, this far behind.
    pub friend: Option<f32>,
    /// Belongs to him, even if he sits by the fire right now.
    pub mate: bool,
    /// Somebody he has to fight.
    pub foe: bool,
    /// Not to be seen until the story needs him.
    pub hidden: bool,
    pub end: Option<(End, f32)>,
    pub tint: Rgb,
}

pub struct Monster {
    pub id: usize,
    pub kind: Kind,
    pub b: Box<dyn Beast + Send>,
    pub end: Option<(End, f32)>,
    pub tint: Rgb,
    pub flash: f32,
    /// Comes out of the ground or from the sky: not there yet.
    pub hidden: bool,
    /// Runs along with him.
    pub friend: Option<f32>,
}

/// A thing that is moved: it rolls, falls, floats or is carried away.
pub struct Thing {
    pub id: usize,
    pub item: Arc<Item>,
    pub at: Vec2,
    pub z: f32,
    pub size: f32,
    pub flip: f32,
    pub turn: f32,
    /// Where it turns around, seen from its foot.
    pub pin: Vec2,
    pub v: Vec2,
    pub spin: f32,
    /// Falls until it lies on the road.
    pub falls: bool,
    pub fold: Spring,
    pub up: bool,
    /// Lies flat until the story needs it.
    pub wait: bool,
    pub gone: bool,
    /// He wants to have it: it has a margin that shines.
    pub dear: bool,
}

/// Something with joints that is no beast: a chest, a gate, a bell, a mine cart.
pub struct Machine {
    pub id: usize,
    pub body: Body,
    pub at: Vec2,
    pub z: f32,
    pub size: f32,
    pub tilt: f32,
    pub turns: Vec<Spring>,
    pub goals: Vec<f32>,
    pub fold: Spring,
    pub up: bool,
    pub glow: f32,
}

/// A picture that flies from one to another: money, bread, a new pair of boots.
struct Flight {
    model: Arc<Model>,
    from: Vec2,
    to: usize,
    t: f32,
    wait: f32,
    /// What it becomes when it arrives.
    slot: Option<(Slot, u8)>,
}

/// Where the camera looks.
#[derive(Debug, Clone, Copy)]
pub enum Aim {
    /// Runs along with him.
    Run,
    /// Stays around a place.
    Spot(f32),
    /// Does not move at all.
    Still(f32),
}

pub struct Camera {
    pub aim: Aim,
    /// Height of what it shows, in metres, how long it takes to get there, and how much higher it looks.
    pub high: f32,
    pub slow: f32,
    want: f32,
    pub lift: f32,
    /// 0 runs along, 1 stays at the place.
    hold: f32,
    spot: f32,
    zoom: Spring,
    y: Spring,
    up: f32,
    pub shake: f32,
    punch: Spring,
    roll: Spring,
    /// The cover and the controls hide the middle of the picture.
    pub covered: bool,
    side: f32,
    /// Something is after him: more of the road behind him is seen.
    pub chased: bool,
    back: f32,
    /// How fast he runs, from 0 to 1.
    haste: f32,
    x: f32,
}

/// Everything a story can move.
pub struct World {
    pub rng: Rng,
    pub time: f32,
    pub aspect: f32,
    pub audio: BarAudio,
    pub mood: Mood,
    pub air: Air,
    pub land: Land,
    pub border: Border,
    pub cuts: Cuts,
    swoosh: Arc<Model>,
    pub signs: Signs,
    pub missiles: Missiles,
    pub sparks: Sparks,
    pub who: folk::Hero,
    pub gear: Gear,
    pub hero: Person,
    pub cast: Vec<Actor>,
    pub beasts: Vec<Monster>,
    pub things: Vec<Thing>,
    pub machines: Vec<Machine>,
    pub shots: Vec<Shot>,
    /// Who was hit by what since the last step.
    pub hits: Vec<Shot>,
    bubbles: Vec<Bubble>,
    flights: Vec<Flight>,
    pub cam: Camera,
    next: usize,
    /// Middle of the place where it happens.
    pub place: f32,
    /// The song has gone on: everything has to come to its end now.
    pub rush: bool,
    /// Slow motion, and the picture in two colours: seconds that are left.
    slow: f32,
    punch: f32,
    /// What the weather will be from this place on.
    borders: VecDeque<(f32, Weather, Fall)>,
    fall: Fall,
    pub wind: f32,
    /// The hero is carried by something that the story moves.
    pub carried: bool,
    /// He moves by himself, nobody follows.
    pub alone: bool,
    /// The moment everything led to is over; the way to the next place may be built.
    pub decided: bool,
    /// How many metres something will still carry him, and for how many seconds.
    pub ahead: [f32; 2],
    /// Where he jumped over something, from, to and how high: everybody who follows does the same.
    pub leaps: VecDeque<[f32; 3]>,
    /// Walls everybody has to climb: where, and the height of the upper edge.
    pub walls: Vec<Vec2>,
    /// Small things that go on beside the story.
    pub jobs: Vec<Do>,
    /// The book closes: everything folds down, and how far that is.
    pub closing: bool,
    pub shut: f32,
    /// A torch in his other hand, or a tool instead of his weapon.
    pub torch: bool,
    /// How bright it burns: comes and goes slowly.
    lit: f32,
    /// Seconds until the next thunder may come.
    thunder: f32,
    pub tool: Option<Arm>,
    /// His last blow.
    pub last: Blow,
    /// The hero stands on something that moves: this is where his feet are.
    pub deck: Option<Vec2>,
    /// He found a crown.
    pub crown: bool,
    /// At the top: he goes on with what he does there, or he runs on to the next mountain.
    pub stays: bool,
    pub goes_on: bool,
}

/// One step of a story: true when it is over.
pub type Do = Box<dyn FnMut(&mut World, &Cue) -> bool>;

/// What a step of the story knows about the song.
#[derive(Debug, Clone, Copy)]
pub struct Cue {
    pub dt: f32,
    /// Seconds since this step of the story began.
    pub since: f32,
    /// Seconds until the big moment, and until the chapter ends.
    pub to_peak: f32,
    pub left: f32,
    pub mood: Mood,
}

impl World {
    #[allow(clippy::too_many_arguments)]
    pub fn new(mut rng: Rng, aspect: f32, audio: BarAudio, mood: Mood, air: Air, land: Land, border: Border, who: folk::Hero, gear: Gear) -> Self {
        let hero = Person::new(who.dress(&gear), who.size, vec2(0.0, land.y(0.0)));
        let cuts = Cuts::new(&mut rng);
        let missiles = Missiles::new(&mut rng);
        let signs = Signs::new(rng.unit());
        let y = land.y(0.0);
        let cam = Camera { aim: Aim::Run, high: USUAL, slow: 0.25, want: USUAL, lift: 0.0, hold: 0.0, spot: 0.0, zoom: Spring { x: USUAL, v: 0.0 }, y: Spring { x: y, v: 0.0 }, up: 0.0, shake: 0.0, punch: Spring::default(), roll: Spring::default(), covered: false, side: 0.0, chased: false, back: 0.0, haste: 0.0, x: 0.0 };
        Self { rng, time: 0.0, aspect, audio, mood, air, land, border, cuts, swoosh: super::arms::swoosh(), signs, missiles, sparks: Sparks::default(), who, gear, hero, cast: Vec::new(), beasts: Vec::new(), things: Vec::new(), machines: Vec::new(), shots: Vec::new(), hits: Vec::new(), bubbles: Vec::new(), flights: Vec::new(), cam, next: 1, place: 0.0, rush: false, slow: 0.0, punch: 0.0, borders: VecDeque::new(), fall: Fall::Nothing, wind: 0.5, carried: false, alone: false, decided: false, ahead: [0.0; 2], leaps: VecDeque::new(), walls: Vec::new(), jobs: Vec::new(), closing: false, shut: 0.0, torch: false, lit: 0.0, thunder: 0.0, tool: None, last: Blow::Over, deck: None, crown: false, stays: false, goes_on: false }
    }

    fn number(&mut self) -> usize {
        self.next += 1;
        self.next - 1
    }

    pub fn hues(&self) -> Hues {
        self.air.hues
    }

    // Who is there ------------------------------------------------------------------------------

    /// Somebody stands at `x`; he unfolds when the road does.
    pub fn person(&mut self, f: Folk, x: f32, facing: f32) -> usize {
        let (dress, size) = folk::folk(f, &mut self.rng);
        self.dressed(f, dress, size, x, facing)
    }

    pub fn dressed(&mut self, f: Folk, dress: super::dress::Dress, size: f32, x: f32, facing: f32) -> usize {
        let id = self.number();
        let mut p = Person::new(dress, size, vec2(x, self.land.y(x)));
        p.facing = facing;
        p.up = false;
        p.fold = Spring::default();
        p.z = -0.55 - 0.12 * (id % 4) as f32;
        self.cast.push(Actor { id, folk: f, p, friend: None, mate: false, foe: false, hidden: false, end: None, tint: [1.0; 3] });
        id
    }

    pub fn beast(&mut self, k: Kind, size: f32, x: f32, facing: f32) -> usize {
        let id = self.number();
        let hues = self.land.country.scheme.hues();
        let mut b = beasts::beast(k, &hues, &mut self.rng, size);
        b.put(vec2(x, self.land.y(x)));
        b.face(facing);
        b.depth(-0.35);
        self.beasts.push(Monster { id, kind: k, b, end: None, tint: [1.0; 3], flash: 0.0, hidden: false, friend: None });
        id
    }

    pub fn thing(&mut self, item: Item, x: f32, z: f32) -> usize {
        let id = self.number();
        let at = vec2(x, self.land.y(x) - item.sink);
        self.things.push(Thing { id, item: Arc::new(item), at, z, size: 1.0, flip: 1.0, turn: 0.0, pin: Vec2::ZERO, v: Vec2::ZERO, spin: 0.0, falls: false, fold: Spring::default(), up: false, wait: false, gone: false, dear: false });
        id
    }

    pub fn machine(&mut self, body: Body, x: f32, z: f32) -> usize {
        let id = self.number();
        let n = body.joints.len();
        let at = vec2(x, self.land.y(x));
        self.machines.push(Machine { id, body, at, z, size: 1.0, tilt: 0.0, turns: vec![Spring::default(); n], goals: vec![0.0; n], fold: Spring::default(), up: false, glow: 1.0 });
        id
    }

    pub fn actor(&mut self, id: usize) -> Option<&mut Actor> {
        self.cast.iter_mut().find(|a| a.id == id)
    }

    pub fn monster(&mut self, id: usize) -> Option<&mut Monster> {
        self.beasts.iter_mut().find(|a| a.id == id)
    }

    pub fn moving(&mut self, id: usize) -> Option<&mut Thing> {
        self.things.iter_mut().find(|a| a.id == id)
    }

    pub fn engine(&mut self, id: usize) -> Option<&mut Machine> {
        self.machines.iter_mut().find(|a| a.id == id)
    }

    /// Somebody on two legs, him as well.
    pub fn p(&mut self, id: usize) -> Option<&mut Person> {
        if id == HERO { Some(&mut self.hero) } else { self.actor(id).map(|a| &mut a.p) }
    }

    /// Where somebody or something is.
    pub fn at(&self, id: usize) -> Vec2 {
        if id == HERO {
            return self.hero.at;
        }
        let person = self.cast.iter().find(|a| a.id == id).map(|a| a.p.at);
        let beast = || self.beasts.iter().find(|a| a.id == id).map(|a| a.b.at());
        let thing = || self.things.iter().find(|a| a.id == id).map(|a| a.at);
        let engine = || self.machines.iter().find(|a| a.id == id).map(|a| a.at);
        person.or_else(beast).or_else(thing).or_else(engine).unwrap_or(self.hero.at)
    }

    /// The middle of somebody: where a blow hits.
    pub fn heart(&self, id: usize) -> Vec2 {
        if id == HERO {
            return self.hero.heart();
        }
        if let Some(a) = self.cast.iter().find(|a| a.id == id) {
            return a.p.heart();
        }
        if let Some(b) = self.beasts.iter().find(|a| a.id == id) {
            return b.b.at() + vec2(0.0, b.b.size()[1] * 0.45);
        }
        self.at(id) + vec2(0.0, 1.0)
    }

    /// Half the width of somebody.
    pub fn half(&self, id: usize) -> f32 {
        self.beasts.iter().find(|a| a.id == id).map_or(0.30, |b| b.b.size()[0] * 0.55)
    }

    pub fn alive(&self, id: usize) -> bool {
        id == HERO || self.cast.iter().any(|a| a.id == id && a.end.is_none()) || self.beasts.iter().any(|a| a.id == id && a.end.is_none())
    }

    pub fn is_beast(&self, id: usize) -> bool {
        self.beasts.iter().any(|a| a.id == id)
    }

    // What they do ------------------------------------------------------------------------------

    pub fn act(&mut self, id: usize, act: Act) {
        if let Some(p) = self.p(id) {
            p.act(act);
        }
    }

    pub fn keep(&mut self, id: usize, still: Still) {
        self.act(id, Act::Keep(still));
    }

    /// Runs somewhere, as long as he is not in the middle of something.
    pub fn go(&mut self, id: usize, x: f32, pace: f32) {
        if let Some(p) = self.p(id) {
            if !p.busy() {
                p.go(x, pace);
            }
        } else if let Some(m) = self.monster(id) {
            m.b.tell(Deed::Go { to: x, pace });
        }
    }

    /// Turns towards somebody.
    pub fn face(&mut self, id: usize, to: usize) {
        let d = self.at(to).x - self.at(id).x;
        let head = self.p(to).map(|p| p.head());
        if d.abs() < 0.05 {
            return;
        }
        if let Some(p) = self.p(id) {
            p.facing = d.signum();
            p.look = head;
        } else if let Some(m) = self.monster(id) {
            m.b.face(d.signum());
        }
    }

    pub fn halt(&mut self, id: usize) {
        if let Some(p) = self.p(id) {
            p.halt();
        }
    }

    pub fn is(&self, id: usize, k: Kind) -> bool {
        self.beasts.iter().any(|b| b.id == id && b.kind == k)
    }

    /// It has had enough and stands still, whatever it did before.
    pub fn settle(&mut self, id: usize) {
        if let Some(m) = self.monster(id) {
            m.b.tell(Deed::Hurt);
        }
    }

    /// Raises a weapon or a claw and keeps it there.
    pub fn ready(&mut self, id: usize, blow: Blow) {
        if let Some(p) = self.p(id) {
            p.halt();
            p.act(Act::Ready(blow));
        } else if let Some(m) = self.monster(id) {
            m.b.tell(Deed::WindUp);
        }
    }

    pub fn strike(&mut self, id: usize) {
        if let Some(p) = self.p(id) {
            p.strike();
        } else if let Some(m) = self.monster(id) {
            m.b.tell(Deed::Blow);
        }
    }

    pub fn landed(&self, id: usize) -> bool {
        if id == HERO {
            return self.hero.landed();
        }
        self.cast.iter().find(|a| a.id == id).map(|a| a.p.landed()).or_else(|| self.beasts.iter().find(|b| b.id == id).map(|b| b.b.landed())).unwrap_or(true)
    }

    pub fn busy(&self, id: usize) -> bool {
        if id == HERO {
            return self.hero.busy();
        }
        self.cast.iter().find(|a| a.id == id).map(|a| a.p.busy()).or_else(|| self.beasts.iter().find(|b| b.id == id).map(|b| matches!(b.b.deed(), Deed::Blow | Deed::Hurt | Deed::Roar))).unwrap_or(false)
    }

    /// Stands ready for whatever comes.
    pub fn guard(&mut self, id: usize) {
        if let Some(p) = self.p(id) {
            if !p.busy() {
                p.act(Act::Guard);
            }
        } else if let Some(m) = self.monster(id) {
            if matches!(m.b.deed(), Deed::Go { .. } | Deed::WindUp | Deed::Rest) {
                m.b.tell(Deed::Stand);
            }
        }
    }

    /// Everybody can see that he means trouble.
    pub fn is_foe(&mut self, id: usize) {
        if let Some(a) = self.actor(id) {
            a.foe = true;
        }
    }

    pub fn arm(&mut self, id: usize, armed: bool) {
        if let Some(p) = self.p(id) {
            p.armed = armed;
        }
    }

    /// He says something without words.
    pub fn say(&mut self, id: usize, s: Sign) {
        self.speak(id, s, false, 1.7);
    }

    pub fn shout(&mut self, id: usize, s: Sign) {
        self.speak(id, s, true, 1.4);
    }

    pub fn speak(&mut self, id: usize, s: Sign, loud: bool, long: f32) {
        let model = self.signs.bubble(s, loud);
        self.bubbles.retain(|b| b.who != id);
        let side = 1.0;
        let at = self.head(id);
        self.bubbles.push(Bubble { who: id, model, since: 0.0, long, open: Spring::default(), at, loud, side });
    }

    pub fn head(&self, id: usize) -> Vec2 {
        if id == HERO {
            return self.hero.head();
        }
        if let Some(a) = self.cast.iter().find(|a| a.id == id) {
            return a.p.head();
        }
        if let Some(b) = self.beasts.iter().find(|a| a.id == id) {
            return b.b.at() + vec2(0.0, b.b.size()[1]);
        }
        self.at(id) + vec2(0.0, 2.0)
    }

    /// One of them starts to go with him.
    pub fn join(&mut self, id: usize) {
        let n = self.cast.iter().filter(|a| a.friend.is_some()).count() + self.beasts.iter().filter(|b| b.friend.is_some()).count();
        let far = 1.7 + 1.35 * n as f32;
        if let Some(a) = self.actor(id) {
            a.friend = Some(far);
            a.mate = true;
            a.p.armed = false;
        } else if let Some(m) = self.monster(id) {
            m.friend = Some(far);
        }
    }

    pub fn leave(&mut self, id: usize) {
        if let Some(a) = self.actor(id) {
            a.friend = None;
        } else if let Some(m) = self.monster(id) {
            m.friend = None;
        }
    }

    pub fn friends(&self) -> Vec<usize> {
        self.cast.iter().filter(|a| a.friend.is_some() && a.end.is_none()).map(|a| a.id).collect()
    }

    /// Throws a picture of something to somebody.
    pub fn toss(&mut self, from: usize, to: usize, s: Sign) {
        let model = self.signs.card(s);
        let from = self.p(from).map(|p| p.hand()).unwrap_or(self.heart(from));
        self.flights.push(Flight { model, from, to, t: 0.0, wait: 0.0, slot: None });
    }

    /// The same from a place where nobody stands.
    pub fn toss_at(&mut self, from: Vec2, to: usize, s: Sign) {
        let model = self.signs.card(s);
        self.flights.push(Flight { model, from, to, t: 0.0, wait: 0.0, slot: None });
    }

    /// New things for him come from this place; each arrives with a beat.
    pub fn gain(&mut self, from: Vec2, wins: &[(Slot, u8)]) {
        for (i, (slot, level)) in wins.iter().enumerate() {
            let model = self.signs.card(of(*slot, self.who.class));
            let from = from + vec2(0.25 * i as f32, 0.12 * i as f32);
            self.flights.push(Flight { model, from, to: HERO, t: -0.16 * i as f32, wait: 0.0, slot: Some((*slot, *level)) });
        }
    }

    /// The next scene begins: whatever still flies has to arrive soon.
    pub fn settle_gains_late(&mut self) {
        for f in &mut self.flights {
            f.wait = f.wait.max(0.2);
        }
    }

    /// What he looks like right now.
    pub fn suit(&self) -> super::dress::Dress {
        let mut d = self.who.dress(&self.gear);
        if let Some(t) = self.tool {
            (d.weapon, d.off) = (t, Arm::None);
        }
        if self.torch && matches!(d.off, Arm::None | Arm::Shield(_) | Arm::Dagger(_) | Arm::Axe(_)) && !matches!(d.weapon, Arm::Great(_) | Arm::GreatAxe(_) | Arm::Bow(_)) {
            d.off = Arm::Torch;
        }
        if self.crown {
            (d.head, d.mask) = (super::dress::Head::Crown, false);
        }
        d
    }

    pub fn dress_up(&mut self) {
        let d = self.suit();
        self.hero.wear(d);
    }

    /// Somebody lends him a tool, or he gives it back.
    pub fn lend(&mut self, tool: Option<Arm>) {
        if self.tool != tool {
            self.tool = tool;
            self.dress_up();
        }
    }

    /// Lightning far behind the mountains, on the hardest hits of the drums.
    fn storm(&mut self, dt: f32) {
        self.thunder -= dt;
        let hit = self.audio.drop > 0.0 || self.audio.snare && self.audio.loud > 0.55;
        if self.fall != Fall::Rain || self.thunder > 0.0 || !hit {
            return;
        }
        self.thunder = self.rng.range(1.6, 4.5);
        let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        let (x, y) = (self.cam.x + side * self.rng.range(4.0, 17.0), self.cam.y.x);
        let c = [0.72, 0.80, 1.0];
        self.sparks.bolt(&mut self.rng, v3(x + side * 2.0, y + 19.0, -21.0), v3(x, y + 1.0, -19.5), 0.17, c);
        self.air.flare = self.air.flare.max(0.55);
    }

    /// He takes a torch, or puts it away.
    pub fn light(&mut self, on: bool) {
        if self.torch != on {
            self.torch = on;
            self.dress_up();
        }
    }

    pub fn gains_done(&self) -> bool {
        self.flights.iter().all(|f| f.slot.is_none())
    }

    pub fn throw(&mut self, kind: Missile, from: Vec2, by: usize, whom: usize) {
        let to = self.heart(whom);
        self.throw_at(kind, from, to, by, whom);
    }

    pub fn throw_at(&mut self, kind: Missile, from: Vec2, to: Vec2, by: usize, whom: usize) {
        if kind == Missile::Storm {
            let c = self.gem();
            self.sparks.bolt(&mut self.rng, v3(from.x, from.y, 0.2), v3(to.x, to.y, 0.1), 0.07, c);
            self.sparks.bolt(&mut self.rng, v3(to.x + 0.8, to.y + 9.0, -0.6), v3(to.x, to.y, 0.1), 0.10, c);
            self.air.flare = self.air.flare.max(0.5);
        }
        self.shots.push(Shot::new(kind, from, to, by, whom));
    }

    /// Colour of his gem: everything magic about him has it.
    pub fn gem(&self) -> Rgb {
        self.hero.dress.dyes.gem
    }

    // Hits --------------------------------------------------------------------------------------

    pub fn quake(&mut self, k: f32) {
        self.cam.shake = (self.cam.shake + k).min(1.4);
        self.cam.roll.v += self.rng.signed() * k * 0.25;
        self.cam.punch.v += k * 2.2;
    }

    /// The hardest hits: time stands still for a moment, and the picture has only two colours.
    pub fn decide(&mut self, k: f32) {
        self.slow = self.slow.max(0.34 * k);
        self.punch = self.punch.max(0.16 * k);
        self.air.flare = self.air.flare.max(k);
        self.quake(0.7 * k);
    }

    pub fn colors(&self, id: usize) -> Vec<Rgb> {
        if let Some(a) = self.cast.iter().find(|a| a.id == id) {
            let d = a.p.dress.dyes;
            return vec![d.cloth, d.cloth2, d.leather, d.metal];
        }
        if id == HERO {
            let d = self.hero.dress.dyes;
            return vec![d.scarf, d.scarf, d.cloth, d.leather];
        }
        let h = self.air.hues;
        match self.beasts.iter().find(|b| b.id == id).map(|b| b.kind) {
            Some(Kind::Dragon | Kind::Imp | Kind::Worm) => vec![color(&h, Hue::Fire), color(&h, Hue::Leaf1), shade(color(&h, Hue::Stone), -0.3)],
            Some(Kind::Yeti) => vec![[0.9, 0.93, 0.97], [0.7, 0.78, 0.9]],
            Some(Kind::Golem) => vec![color(&h, Hue::Stone), color(&h, Hue::Stone2), color(&h, Hue::Fire)],
            Some(Kind::Troll) => vec![shade(color(&h, Hue::Turf), -0.3), color(&h, Hue::Stone2)],
            _ => vec![shade(color(&h, Hue::Trunk), -0.2), shade(color(&h, Hue::Stone2), -0.3)],
        }
    }

    /// Metal on metal.
    pub fn clash(&mut self, p: Vec2, way: Vec2, k: f32) {
        self.sparks.sparks(&mut self.rng, p, 0.3, (16.0 * k) as usize, [1.0, 0.82, 0.45], way * 3.0, 4.5);
        self.sparks.ring(p, 0.35, 0.55 * k, [0.9, 0.75, 0.5], 0.20);
        self.quake(0.16 * k);
    }

    /// Somebody is hit and stumbles back. `way`: the push.
    pub fn hurt(&mut self, id: usize, way: Vec2) {
        let (heart, colors) = (self.heart(id), self.colors(id));
        self.sparks.shreds(&mut self.rng, heart, 0.1, 10, &colors, way * 1.4, 2.6);
        self.quake(0.2);
        if let Some(p) = self.p(id) {
            p.act(Act::Hurt);
            p.flash = 1.0;
            p.at.x += way.x * 0.10;
        } else if let Some(m) = self.monster(id) {
            m.b.tell(Deed::Hurt);
            m.flash = 1.0;
        }
    }

    /// It is over for somebody.
    pub fn slay(&mut self, id: usize, blow: Blow, way: Vec2, magic: Option<Missile>) {
        let (heart, colors) = (self.heart(id), self.colors(id));
        let big = self.half(id) > 0.8;
        self.sparks.shreds(&mut self.rng, heart, 0.15, if big { 60 } else { 30 }, &colors, way * 2.2, 4.2);
        self.quake(if big { 0.9 } else { 0.4 });
        let blade = matches!(blow, Blow::Over | Blow::Rise | Blow::Spin | Blow::Left | Blow::Smash) && magic.is_none();
        let across = match blow {
            Blow::Over | Blow::Smash => vec2(0.75, 0.66),
            Blow::Rise => vec2(-0.66, 0.75),
            _ => vec2(0.12, 0.99),
        };
        let across = vec2(across.x * way.x.signum(), across.y).normalized();
        let push = way;
        let bare = !self.hero.armed;
        if let Some(a) = self.actor(id) {
            let bones = a.folk == Folk::Skeleton;
            a.p.flash = 1.0;
            a.p.halt();
            let end = match magic {
                Some(Missile::Fire | Missile::Ice | Missile::Storm) => End::Shreds,
                _ if bones => End::Shreds,
                None if blade && !bare => End::Cut(Cut { at: heart, across, since: 0.0, push }),
                _ => End::Lies,
            };
            match end {
                End::Lies => a.p.act(Act::Fling { by: way.x * 2.2, up: 3.4 }),
                End::Shreds => a.p.act(Act::Hurt),
                End::Cut(_) => {}
            }
            match magic {
                Some(Missile::Ice) => a.tint = [0.55, 0.85, 1.25],
                Some(Missile::Fire) => a.tint = [0.30, 0.22, 0.20],
                _ => {}
            }
            a.end = Some((end, 0.0));
            a.friend = None;
        } else if let Some(m) = self.monster(id) {
            m.flash = 1.0;
            let small = m.b.size()[1] < 1.6;
            if small && blade {
                m.end = Some((End::Cut(Cut { at: heart, across, since: 0.0, push }), 0.0));
            } else {
                m.b.tell(Deed::Fall);
                m.end = Some((End::Lies, 0.0));
            }
        }
        let c = match magic {
            Some(Missile::Ice) => [0.4, 0.85, 1.0],
            Some(Missile::Fire) => color(&self.air.hues, Hue::Fire),
            Some(Missile::Storm) => self.gem(),
            _ => [1.0, 0.95, 0.85],
        };
        self.sparks.ring(heart, 0.3, if big { 3.4 } else { 1.7 }, c.map(|v| v * 0.8), 0.32);
        if magic.is_some() {
            self.sparks.sparks(&mut self.rng, heart, 0.2, 26, c, way * 2.0, 6.0);
        }
    }

    // The place ---------------------------------------------------------------------------------

    /// From the end of the earth on the country is another one, and so will be the weather there.
    pub fn enter(&mut self, country: Country, weather: Weather, fall: Fall) {
        self.land.enter(&mut self.rng, country);
        let x = self.land.end();
        self.borders.push_back((x, weather, fall));
    }

    /// What the sky looks like right now.
    pub fn weather(&mut self, weather: Weather, fall: Fall) {
        self.borders.clear();
        self.air.aim(weather);
        self.fall = fall;
    }

    /// Another weather over the same country, from the end of the earth on.
    pub fn change(&mut self, weather: Weather, fall: Fall) {
        let x = self.land.end();
        self.borders.push_back((x, weather, fall));
    }

    /// Darker or brighter than it was.
    pub fn weather_dark(&mut self, night: f32) {
        let now = self.air.goal();
        self.air.aim(Weather { night, ..now });
    }

    /// What falls from the sky right now.
    pub fn fall_now(&self) -> Fall {
        self.fall
    }

    pub fn ground(&self) -> Rgb {
        color(&self.air.hues, Hue::Road)
    }

    /// Dust around somebody's feet.
    pub fn stamp(&mut self, x: f32, k: f32) {
        let c = self.ground();
        let p = vec2(x, self.land.y(x));
        self.sparks.dust(&mut self.rng, p, 0.2, (12.0 * k) as usize, c, 1.0 + k, 1.6 + k);
    }

    // One step ----------------------------------------------------------------------------------

    /// How much slower time passes right now.
    pub fn pace(&mut self, dt: f32) -> f32 {
        self.slow = (self.slow - dt).max(0.0);
        self.punch = (self.punch - dt).max(0.0);
        if self.slow > 0.0 { dt * 0.22 } else { dt }
    }

    pub fn step(&mut self, dt: f32, real: f32) {
        self.time += dt;
        if self.closing {
            // The frame closes in on him, and the camera with it.
            (self.cam.high, self.cam.slow) = (self.cam.high.min(8.0), 0.8);
            self.shut += real / 1.6;
        }
        let audio = self.audio;
        while self.borders.front().is_some_and(|b| b.0 < self.hero.at.x + 5.0) {
            if let Some((_, w, f)) = self.borders.pop_front() {
                self.air.aim(w);
                self.fall = f;
                self.light(w.torch);
            }
        }
        let burns = self.hero.torch().is_some();
        ease(&mut self.lit, f32::from(u8::from(burns)), 0.5, dt);
        self.storm(dt);
        ease(&mut self.wind, 0.25 + 0.55 * audio.loud + if self.mood == Mood::Wild { 0.35 } else { 0.0 }, 1.2, dt);
        let mut jobs = std::mem::take(&mut self.jobs);
        let cue = Cue { dt, since: self.time, to_peak: 0.0, left: 0.0, mood: self.mood };
        jobs.retain_mut(|j| !j(self, &cue));
        jobs.append(&mut self.jobs);
        self.jobs = jobs;
        self.lead();
        if let Some(d) = self.deck {
            // What he stands on is not the road.
            (self.hero.at, self.hero.speed, self.hero.drop) = (d, 0.0, Some(Vec2::ZERO));
        }
        let scene = Scene { dt, time: self.time, audio: &audio, land: &self.land, wind: self.wind };
        if self.carried {
            // Something else moves him; his limbs still do what they want.
            let (at, act) = (self.hero.at, self.hero.doing());
            self.hero.step(&scene, &mut self.rng);
            if act == Act::Ride {
                self.hero.at = at;
            }
        } else {
            self.hero.step(&scene, &mut self.rng);
        }
        if let Some(d) = self.deck {
            (self.hero.at, self.hero.drop) = (d, None);
        }
        self.hero.up = true;
        let open = self.land.open;
        for a in &mut self.cast {
            a.p.up = !a.hidden && a.p.at.x < open + 1.0 && !a.end.is_some_and(|(e, t)| matches!(e, End::Lies) && t > 2.2);
            if let Some((end, t)) = &mut a.end {
                *t += dt;
                if let End::Cut(c) = end {
                    c.since += dt;
                }
            }
            if !matches!(a.end, Some((End::Cut(_), _))) {
                a.p.step(&scene, &mut self.rng);
            }
        }
        for m in &mut self.beasts {
            ease(&mut m.flash, 0.0, 0.07, dt);
            if let Some((end, t)) = &mut m.end {
                *t += dt;
                if let End::Cut(c) = end {
                    c.since += dt;
                    continue;
                }
            }
            if !m.hidden {
                m.b.step(&scene, &mut self.rng);
            }
        }
        self.crumble(dt);
        self.move_things(dt);
        self.fly(dt);
        self.feet();
        let hues = self.air.hues;
        let mut there = Vec::new();
        for mut s in std::mem::take(&mut self.shots) {
            // What is thrown at somebody follows him a little.
            if s.whom != usize::MAX {
                let goal = self.heart(s.whom);
                if s.kind != Missile::Rock && s.left > 0.03 {
                    let long = s.v.length();
                    s.v = (goal - s.at).normalized() * long;
                    s.left = (goal - s.at).length() / long.max(1.0);
                }
            }
            if s.step(&mut self.rng, dt, &mut self.sparks, &hues) { there.push(s) } else { self.shots.push(s) }
        }
        for s in &there {
            match s.kind {
                Missile::Fire => {
                    self.sparks.ring(s.at, 0.3, 1.5, color(&hues, Hue::Fire), 0.30);
                    self.sparks.sparks(&mut self.rng, s.at, 0.2, 24, color(&hues, Hue::Fire), s.v * 0.12, 5.0);
                }
                Missile::Ice => {
                    self.sparks.ring(s.at, 0.3, 1.3, [0.35, 0.8, 1.0], 0.30);
                    self.sparks.shreds(&mut self.rng, s.at, 0.2, 16, &[[0.75, 0.93, 1.0], [0.45, 0.75, 1.0]], s.v * 0.1, 3.6);
                }
                Missile::Rock => {
                    self.stamp(s.at.x, 1.4);
                    let c = [color(&hues, Hue::Stone), color(&hues, Hue::Stone2)];
                    self.sparks.shreds(&mut self.rng, s.at, 0.2, 18, &c, Vec2::ZERO, 4.0);
                    self.quake(0.4);
                }
                _ => {}
            }
        }
        self.hits = there;
        for b in &mut self.bubbles {
            b.step(real);
        }
        self.bubbles.retain(|b| !b.gone());
        for i in 0..self.bubbles.len() {
            let to = self.head(self.bubbles[i].who);
            self.bubbles[i].at = to;
        }
        self.look(real);
        let eye = self.eye();
        let sees = eye.sees(self.aspect, 0.0);
        self.air.step(&mut self.rng, dt, &audio, eye.at.x);
        self.land.step(&mut self.rng, dt, &audio, self.hero.at.x, [sees[0], sees[1]]);
        self.border.step(real, &audio);
        self.sparks.weather(&mut self.rng, dt, self.fall, sees, &hues, &audio, self.wind);
        self.sparks.step(dt, &self.land, self.time);
        let gone = sees[0].min(self.hero.at.x) - 16.0;
        let deep = self.hero.at.y - 26.0;
        self.cast.retain(|a| a.p.at.y > deep && (a.friend.is_some() || a.p.at.x > gone) && !a.end.is_some_and(|(e, t)| t > if matches!(e, End::Lies) { 3.2 } else { 1.7 }));
        self.beasts.retain(|m| (m.friend.is_some() || m.b.at().x > gone - 8.0) && !m.end.is_some_and(|(e, t)| matches!(e, End::Cut(_)) && t > 1.7));
        self.things.retain(|t| !t.gone && t.at.x > gone - 6.0);
        self.machines.retain(|t| t.at.x > gone - 6.0);
    }

    /// Friends run where they belong.
    fn lead(&mut self) {
        if self.alone {
            return;
        }
        let (x, v, facing) = (self.hero.at.x, self.hero.speed.abs(), 1.0f32);
        let free = matches!(self.hero.doing(), Act::Free | Act::Leap { .. } | Act::Roll { .. }) || v > 1.0;
        while self.leaps.len() > 6 {
            self.leaps.pop_front();
        }
        for a in &mut self.cast {
            let Some(far) = a.friend else { continue };
            if let Some(r) = self.walls.iter().find(|r| a.p.at.x > r.x - 0.9 && a.p.at.x < r.x + 0.2 && a.p.at.y < r.y - 0.05) {
                // Up the wall behind him.
                if !matches!(a.p.doing(), Act::Climb { .. }) {
                    a.p.at.x = r.x - 0.36;
                    a.p.facing = 1.0;
                    a.p.act(Act::Climb { to: r.y, pace: 4.4 });
                }
                continue;
            }
            if let (Act::Climb { .. }, Some(r)) = (a.p.doing(), self.walls.first()) {
                if !a.p.busy() {
                    a.p.act(Act::Leap { to: r.x + 1.0, high: 0.5 });
                }
                continue;
            }
            if let Some(l) = self.leaps.iter().find(|l| a.p.at.x > l[0] - 0.3 && a.p.at.x < l[0] + 0.7 && a.p.speed > 1.0) {
                if !a.p.busy() {
                    a.p.act(Act::Leap { to: l[1], high: l[2] });
                }
            }
            if a.p.busy() || !matches!(a.p.doing(), Act::Free | Act::Guard) && !free {
                continue;
            }
            let goal = x - far * facing;
            let d = goal - a.p.at.x;
            if v > 1.0 || d.abs() > 1.4 {
                // Whoever is too far behind runs faster, nobody stops in the same step as he does.
                let pace = (v + 1.4 * d * d.signum() * if d > 0.0 { 1.0 } else { -0.7 }).clamp(1.6, 9.0);
                if d.abs() > 0.25 || v > 1.0 {
                    a.p.go(goal + v * 0.35, pace);
                }
            }
        }
        for m in &mut self.beasts {
            let Some(far) = m.friend else { continue };
            let goal = x - far;
            let d = goal - m.b.at().x;
            if d.abs() > 0.8 && m.end.is_none() {
                m.b.tell(Deed::Go { to: goal + v * 0.3, pace: (v + 1.2 * d).clamp(1.5, 9.5) });
            }
        }
    }

    /// Those who turn to shreds lose them bit by bit.
    fn crumble(&mut self, dt: f32) {
        let mut bits = Vec::new();
        for a in &self.cast {
            if let Some((End::Shreds, t)) = a.end {
                if t < 0.9 {
                    bits.push((a.p.heart(), a.p.dress.dyes, a.tint));
                }
            }
        }
        for (p, d, tint) in bits {
            if self.rng.rate(70.0, dt) {
                let off = vec2(self.rng.signed() * 0.35, self.rng.range(-0.9, 0.7));
                let c = [d.cloth, d.cloth2, d.metal].map(|c| std::array::from_fn(|i| c[i] * tint[i]));
                self.sparks.shreds(&mut self.rng, p + off, 0.15, 3, &c, vec2(0.4, 0.8), 1.6);
            }
        }
    }

    fn move_things(&mut self, dt: f32) {
        let open = self.land.open;
        let pulse = self.audio.pulse;
        for t in &mut self.things {
            t.up = !t.wait && (t.up || t.at.x < open + t.item.half);
            t.fold.step(f32::from(u8::from(t.up)), 1.8 / t.size.max(0.5).sqrt(), 0.40, dt);
            if t.falls {
                t.v.y -= 13.0 * dt;
                let ground = self.land.ground(t.at.x) - t.item.sink;
                if t.at.y + t.v.y * dt <= ground {
                    t.at.y = ground;
                    t.v = vec2(t.v.x, -t.v.y * 0.25);
                    if t.v.y.abs() < 0.6 {
                        t.v.y = 0.0;
                    }
                }
            }
            t.at += t.v * dt;
            t.turn += t.spin * dt;
        }
        for m in &mut self.machines {
            m.up |= m.at.x < open + 2.0;
            m.fold.step(f32::from(u8::from(m.up)), 1.5, 0.42, dt);
            for (s, g) in m.turns.iter_mut().zip(&m.goals) {
                s.step(*g, 1.6, 0.45, dt);
            }
            let _ = pulse;
        }
    }

    /// Pictures on their way from one to another.
    fn fly(&mut self, dt: f32) {
        let kick = self.audio.kick;
        let mut arrived = Vec::new();
        for f in &mut self.flights {
            f.t += dt / 0.62;
            if f.t >= 1.0 {
                f.wait += dt;
            }
        }
        let mut i = 0;
        while i < self.flights.len() {
            let f = &self.flights[i];
            // What he wins arrives with a beat, one after the other.
            let ready = f.t >= 1.0 && (f.slot.is_none() || kick || f.wait > 0.42 || self.rush);
            if ready && (f.slot.is_none() || arrived.iter().all(|a: &Flight| a.slot.is_none()) || self.rush) {
                arrived.push(self.flights.remove(i));
            } else {
                i += 1;
            }
        }
        for f in arrived {
            let Some((slot, level)) = f.slot else { continue };
            let v = self.gear.slot(slot);
            *v = (*v).max(level);
            self.dress_up();
            self.hero.flash = 1.0;
            if matches!(self.hero.doing(), Act::Free | Act::Guard | Act::Keep(_)) {
                self.hero.twirl();
            }
            let p = self.hero.heart();
            let gem = self.gem();
            self.sparks.ring(p, 0.4, 2.3, gem.map(|c| c * 0.9), 0.42);
            let c = [self.hero.dress.dyes.trim, self.hero.dress.dyes.metal, self.hero.dress.dyes.cloth];
            self.sparks.shreds(&mut self.rng, p, 0.3, 16, &c, vec2(0.0, 1.2), 3.4);
            self.sparks.sparks(&mut self.rng, p, 0.3, 14, gem, vec2(0.0, 1.0), 4.4);
            self.quake(0.18);
        }
    }

    /// Dust where somebody runs or lands.
    fn feet(&mut self) {
        let mut at = Vec::new();
        let mut works = Vec::new();
        let mut one = |p: &Person, rng: &mut Rng| {
            if p.air > 0.0 || p.fold.x < 0.9 {
                return;
            }
            let v = p.speed.abs();
            if v > 3.4 && rng.chance(0.10 + 0.02 * v) {
                at.push((vec2(p.at.x - 0.25 * p.facing, p.at.y), p.z, 1, 0.5));
            }
            if p.landed() && matches!(p.doing(), Act::Free | Act::Guard) {
                at.push((p.at, p.z, 12, 1.6));
            }
            if let (true, Act::Work(w)) = (p.landed(), p.doing()) {
                works.push((w, p.tip(), p.facing));
            }
        };
        one(&self.hero, &mut self.rng);
        for a in &self.cast {
            one(&a.p, &mut self.rng);
        }
        let c = self.ground();
        for (p, z, n, wide) in at {
            self.sparks.dust(&mut self.rng, p, z, n, c, wide, 1.5);
        }
        let hues = self.air.hues;
        for (w, p, facing) in works {
            let way = vec2(-1.6 * facing, 2.4);
            match w {
                Work::Forge => {
                    self.sparks.sparks(&mut self.rng, p, 0.3, 18, [1.0, 0.62, 0.22], way, 4.4);
                    self.sparks.ring(p, 0.3, 0.45, [1.0, 0.6, 0.25], 0.18);
                    self.cam.shake = (self.cam.shake + 0.12).min(1.0);
                }
                Work::Mine => {
                    self.sparks.sparks(&mut self.rng, p, 0.3, 9, [1.0, 0.85, 0.5], way, 3.6);
                    let c = [color(&hues, Hue::Stone), color(&hues, Hue::Stone2)];
                    self.sparks.shreds(&mut self.rng, p, 0.2, 7, &c, way, 2.6);
                    self.cam.shake = (self.cam.shake + 0.12).min(1.0);
                }
                Work::Chop | Work::Build => {
                    let c = [shade(color(&hues, Hue::Trunk), 0.3), [0.85, 0.66, 0.42]];
                    self.sparks.shreds(&mut self.rng, p, 0.2, 7, &c, way, 2.4);
                }
                Work::Strum => self.sparks.ring(p, 0.3, 0.9, self.gem(), 0.30),
            }
        }
    }

    // The camera --------------------------------------------------------------------------------

    fn look(&mut self, dt: f32) {
        let hero = self.hero.at;
        let spot = match self.cam.aim {
            Aim::Run => None,
            // He may move around a little without the camera running after every step. When the cover hides
            // the middle there is less room for that.
            Aim::Spot(x) => Some(lerp(x, hero.x, lerp(0.45, 0.85, self.cam.side))),
            Aim::Still(x) => Some(x),
        };
        let audio = self.audio;
        let (air, speed) = (self.hero.air, self.hero.speed.abs());
        let c = &mut self.cam;
        ease(&mut c.side, f32::from(u8::from(c.covered)), 0.7, dt);
        ease(&mut c.back, f32::from(u8::from(c.chased)), 0.6, dt);
        ease(&mut c.want, c.high, c.slow, dt);
        // The faster he runs, the more of the road ahead has to be seen.
        ease(&mut c.haste, if spot.is_none() { ((speed - 3.0) / 4.0).clamp(0.0, 1.0) } else { 0.0 }, 0.9, dt);
        c.zoom.step((c.want + 0.7 * c.haste) * lerp(1.0, 1.10, c.side), 0.75, 0.95, dt);
        let wide = c.zoom.x * self.aspect;
        let hold = if let Some(x) = spot {
            if c.hold < 0.02 {
                c.spot = x;
            }
            ease(&mut c.spot, x, 0.45, dt);
            1.0
        } else {
            0.0
        };
        c.hold += (hold - c.hold).clamp(-dt / 1.1, dt / 1.1);
        let k = c.hold * c.hold * (3.0 - 2.0 * c.hold);
        // Running, he is left of the middle, so that one sees where he goes. Behind the cover nobody sees him.
        let run = hero.x + wide * lerp(lerp(0.10 + 0.05 * c.haste, -0.17, c.back), 0.31, c.side);
        let stay = c.spot + wide * lerp(0.0, 0.30, c.side);
        c.x = lerp(run, stay, k);
        if !matches!(c.aim, Aim::Still(_)) {
            // Wherever a fight takes him, he does not leave the picture.
            let far = wide * lerp(0.33, 0.37, c.side);
            c.x = c.x.clamp(hero.x - far, hero.x + far);
        }
        // Up a wall it goes with him, and a little with everything that carries him.
        let road = self.land.y(lerp(hero.x + 1.0, c.spot, k));
        let goal = if matches!(self.hero.doing(), Act::Climb { .. }) { hero.y } else if self.deck.is_some() { lerp(road, hero.y, 0.25) } else { road };
        c.y.step(goal, 1.3, 1.0, dt);
        ease(&mut c.up, c.lift + (air - 0.8).max(0.0) * 0.4, 0.35, dt);
        c.shake *= (-dt * 5.2).exp();
        if audio.kick {
            c.punch.v += 0.9 * audio.bass;
        }
        c.punch.step(0.0, 2.6, 0.5, dt);
        c.roll.step(0.0, 1.7, 0.4, dt);
    }

    pub fn eye(&self) -> Eye {
        let c = &self.cam;
        let k = c.zoom.x / 9.55 * (1.0 - 0.014 * c.punch.x.clamp(-2.0, 3.0));
        let t = self.time;
        let s = c.shake * c.shake * k;
        let (dx, dy) = (s * 0.42 * noise1(t * 17.0), s * 0.34 * noise1(t * 19.0 + 40.0));
        let y = c.y.x + c.up;
        Eye { at: v3(c.x + dx, y + 1.0 + 2.2 * k + dy, 16.0 * k), look: v3(c.x + dx * 0.6, y + 1.0 + 1.7 * k + dy, 0.0), roll: 0.010 * c.roll.x + s * 0.02 * noise1(t * 13.0 + 9.0), open: 0.58 }
    }

    /// Puts the camera where it wants to be, for the first picture.
    pub fn cut_camera(&mut self) {
        let c = &mut self.cam;
        c.want = c.high;
        c.zoom = Spring { x: c.high, v: 0.0 };
        c.y = Spring { x: self.land.y(self.hero.at.x), v: 0.0 };
        c.hold = if matches!(c.aim, Aim::Run) { 0.0 } else { 1.0 };
        if let Aim::Spot(x) | Aim::Still(x) = c.aim {
            c.spot = x;
        }
        c.side = f32::from(u8::from(c.covered));
        self.look(0.0);
    }

    // The picture -------------------------------------------------------------------------------

    pub fn draw(&self, film: &mut Film) {
        let a = &self.audio;
        let hues = &self.air.hues;
        let night = self.air.now.night;
        film.eye = self.eye();
        film.wind = self.wind;
        self.air.draw(film, a);
        // The lights of the theatre follow him, most of all at night and in a cave.
        let dark = night.max(self.air.now.cave);
        let h = self.hero.heart();
        // Without a torch a cave is colder and darker.
        let blind = self.air.now.cave * (1.0 - self.lit);
        let lamp = mix_rgb([1.0, 0.90, 0.74], [0.52, 0.66, 0.95], blind);
        film.light(v3(h.x - 0.8, h.y + 1.5, 3.2), 7.5, lamp.map(|c| c * lerp(0.35, 1.5, dark) * lerp(1.0, 0.62, blind) * (0.9 + 0.35 * a.pulse)));
        self.land.draw(film, a, hues, &self.cuts);
        let q = Quat::default();
        for t in &self.things {
            let up = t.fold.x;
            if up < 0.01 {
                continue;
            }
            let k = smoothstep(0.0, 0.25, up).max(0.05);
            let hinge = Place::new(v3(t.at.x, t.at.y, t.z), Quat::about(v3(1.0, 0.0, 0.0), (up - 1.0) * 1.5), 1.0);
            let spun = Place::new(v3(t.pin.x, t.pin.y, 0.0), Quat::about(v3(0.0, 0.0, 1.0), t.turn), 1.0) * Place::new(v3(-t.pin.x, -t.pin.y, 0.0), q, 1.0);
            let place = hinge * spun * Place::stretched(v3(0.0, 0.0, 0.0), q, v3(t.size * k * t.flip, t.size * k, t.size));
            film.rim = t.dear.then(|| Rim { color: self.gem(), wide: 0.026 * (1.0 + 0.5 * a.pulse), glow: 0.7 });
            draw_item(film, &t.item, &place, (t.id as f32 * 0.17).fract(), up, a, hues, &self.cuts);
            if t.dear {
                // Light falls on it from above.
                let k = up.clamp(0.0, 1.0) * (0.20 + 0.16 * a.pulse) * lerp(0.7, 1.0, dark);
                let foot = v3(t.at.x, t.at.y - 0.1, t.z - 0.5);
                film.glows.push(Glow::line(Lit::Shaft, foot + v3(2.6, 8.5, -0.4), foot, 1.25, mix_rgb(film.lamp.color, self.gem(), 0.35).map(|v| v * k)));
            }
            film.rim = None;
        }
        for m in &self.machines {
            let up = m.fold.x;
            if up < 0.01 {
                continue;
            }
            let k = m.size * smoothstep(0.0, 0.25, up).max(0.05);
            let root = Place::new(v3(m.at.x, m.at.y, m.z), Quat::about(v3(1.0, 0.0, 0.0), (up - 1.0) * 1.5), 1.0) * Place::new(v3(0.0, 0.0, 0.0), Quat::about(v3(0.0, 0.0, 1.0), m.tilt), k);
            let turns: Vec<f32> = m.turns.iter().map(|s| s.x).collect();
            let places = m.body.places(&root, &turns);
            m.body.draw(film, &places, &Tone { glow: m.glow * (0.85 + 0.4 * a.pulse), ..Tone::default() }, None);
        }
        // Whoever takes part in the story was cut out with a margin of lighter paper, so that he stands out
        // from the background; it grows with the beat, and his enemies have one in the colour of fire.
        let beat = a.pulse;
        let (cream, fire) = ([0.95, 0.88, 0.74], color(hues, Hue::Fire));
        let hot: Rgb = std::array::from_fn(|i| lerp(cream[i], fire[i], 0.62));
        let bright = lerp(1.0, 1.25, night);
        let margin = |c: Rgb, wide: f32| Some(Rim { color: c.map(|v| v * bright), wide: wide * (1.0 + 0.35 * beat), glow: 0.10 + 0.22 * night + 0.30 * beat * a.loud });
        for m in &self.beasts {
            if m.hidden {
                continue;
            }
            let calm = matches!(m.kind, Kind::Crow | Kind::Bat | Kind::Dog | Kind::Horse) || m.friend.is_some();
            film.rim = if matches!(m.kind, Kind::Crow | Kind::Bat) { None } else if calm { margin(cream, 0.020) } else { margin(hot, 0.026) };
            let tone = Tone { tint: m.tint, flash: m.flash, glow: 1.0 + 0.5 * a.pulse, ..Tone::default() };
            let cut = match &m.end {
                Some((End::Cut(c), _)) => Some(c),
                _ => None,
            };
            m.b.draw(film, &tone, cut);
            film.rim = None;
            let breath = m.b.breath();
            if let (true, Deed::Breathe { at }) = (breath > 0.03, m.b.deed()) {
                let from = m.b.mouth();
                self.cuts.breath(film, hues, v3(from.x, from.y, 0.0), v3(at.x, at.y, 0.1), breath, matches!(m.kind, Kind::Yeti));
            }
        }
        for a in self.cast.iter() {
            film.rim = if a.foe { margin(hot, 0.022) } else { margin(cream, 0.018) };
            let gone = match a.end {
                Some((End::Shreds, t)) => smoothstep(0.35, 1.1, t),
                _ => 0.0,
            };
            if gone > 0.98 {
                continue;
            }
            let tone = Tone { tint: a.tint.map(|v| v * (1.0 - 0.6 * gone)), flash: 0.0, ..Tone::default() };
            let cut = match &a.end {
                Some((End::Cut(c), _)) => Some(*c),
                // What falls to shreds comes apart along a line that wanders.
                Some((End::Shreds, t)) if *t > 0.35 => Some(Cut { at: a.p.heart() + vec2(0.0, 0.2), across: vec2(0.35, 0.94), since: (*t - 0.35) * 0.8, push: vec2(0.5, 0.0) }),
                _ => None,
            };
            a.p.draw(film, &tone, &self.swoosh, cut.as_ref());
            film.rim = None;
            self.torchlight(film, &a.p);
        }
        film.rim = margin(cream, 0.026);
        self.hero.draw(film, &Tone::default(), &self.swoosh, None);
        film.rim = None;
        self.torchlight(film, &self.hero);
        self.magic(film);
        for s in &self.shots {
            self.missiles.draw(film, &self.cuts, hues, s, a);
        }
        self.sparks.draw(film, night);
        for f in &self.flights {
            let t = f.t.clamp(0.0, 1.0);
            if f.t < 0.0 {
                continue;
            }
            let to = if f.to == HERO { self.hero.heart() } else { self.heart(f.to) };
            let k = t * t * (3.0 - 2.0 * t);
            let hover = f.wait * 6.0;
            let p = f.from + (to - f.from) * k + vec2(0.0, 1.5 * (std::f32::consts::PI * t).sin() + if f.slot.is_some() && t >= 1.0 { 0.9 + 0.06 * hover.sin() } else { 0.0 });
            let grow = smoothstep(0.0, 0.25, t) * if f.slot.is_some() { 0.85 } else { 0.55 };
            // It turns like a card in the air.
            let c = (f.t * 5.0).cos();
            let place = Place::stretched(v3(p.x, p.y, 0.75), Quat::about(v3(0.0, 0.0, 1.0), 0.25 * (f.t * 7.0).sin()), v3(grow * c.signum() * c.abs().max(0.12), grow, 1.0));
            film.put(&f.model, &place, &Tone { glow: 1.6, ..Tone::default() });
            if f.slot.is_some() {
                film.glows.push(Glow::new(Lit::Halo, v3(p.x, p.y, 0.7), 1.5 * grow, self.gem().map(|v| v * 0.32)));
            }
        }
        for b in &self.bubbles {
            b.draw(film, 0.9, a.pulse);
        }
        let him = v3(self.hero.at.x, self.hero.at.y + 1.25, self.hero.z);
        self.border.draw(film, hues, night, smoothstep(0.0, 1.6, self.time), smoothstep(0.05, 1.15, self.shut), him);
        film.look.punch = (self.punch / 0.10).min(1.0);
        film.look.ink = [[0.03, 0.02, 0.03], color(hues, Hue::Fire)];
        film.look.exposure = 1.0 + 0.25 * self.air.flare;
        film.look.vignette = 0.5 + 0.25 * night;
    }

    fn torchlight(&self, film: &mut Film, p: &Person) {
        if let Some(t) = p.torch() {
            let k = 0.85 + 0.15 * noise1(self.time * 11.0) + 0.35 * self.audio.bass;
            self.cuts.fire(film, &self.air.hues, v3(t.x, t.y - 0.05, p.z - 0.05), 0.42 * p.size, 0.3, &self.audio);
            let c = color(&self.air.hues, Hue::Fire);
            film.light(v3(t.x, t.y + 0.3, p.z + 0.9), 7.5, c.map(|v| v * 2.6 * k));
        }
    }

    /// The end of his staff and the edge of the best weapons shine in the colour of his gem.
    fn magic(&self, film: &mut Film) {
        let gem = self.gem();
        if let (Some(f), true) = (self.hero.flame(), self.who.class.casts()) {
            let ready = matches!(self.hero.doing(), Act::Ready(_) | Act::Strike(_));
            let k = (0.35 + 0.65 * self.audio.pulse) * if ready { 2.2 } else { 1.0 };
            film.glows.push(Glow::new(Lit::Halo, v3(f.x, f.y, 0.2), 0.8 + 0.5 * k, gem.map(|v| v * 0.35 * k)));
            film.light(v3(f.x, f.y, 0.9), 4.5, gem.map(|v| v * 1.2 * k));
        } else if self.gear.weapon >= 4 && self.hero.armed {
            let t = self.hero.tip();
            film.glows.push(Glow::new(Lit::Halo, v3(t.x, t.y, 0.15), 0.7, gem.map(|v| v * 0.25 * self.audio.pulse)));
        }
    }
}

/// What happens, one step after the other.
#[derive(Default)]
pub struct Script {
    steps: VecDeque<Do>,
    since: f32,
}

impl Script {
    /// Goes on. True when nothing is left to do.
    pub fn step(&mut self, w: &mut World, dt: f32, to_peak: f32, left: f32) -> bool {
        self.since += dt;
        // Several short steps may happen at once, but never so many that nobody sees them.
        for _ in 0..12 {
            let Some(mut f) = self.steps.pop_front() else { return true };
            let cue = Cue { dt, since: self.since, to_peak, left, mood: w.mood };
            if f(w, &cue) {
                self.since = 0.0;
            } else {
                self.steps.push_front(f);
                break;
            }
        }
        self.steps.is_empty()
    }

    /// What another script says happens after this one.
    pub fn append(&mut self, mut other: Script) {
        self.steps.append(&mut other.steps);
    }

    pub fn then(&mut self, f: impl FnMut(&mut World, &Cue) -> bool + 'static) -> &mut Self {
        self.steps.push_back(Box::new(f));
        self
    }

    /// Something that is done in a moment.
    pub fn now(&mut self, f: impl FnOnce(&mut World) + 'static) -> &mut Self {
        let mut f = Some(f);
        self.then(move |w, _| {
            if let Some(f) = f.take() {
                f(w);
            }
            true
        })
    }

    /// Waits, but not when the song is already further on.
    pub fn wait(&mut self, secs: f32) -> &mut Self {
        self.then(move |w, c| c.since >= if w.rush { secs * 0.25 } else { secs })
    }

    /// Waits for a kick of the drum, at most this long.
    pub fn kick(&mut self, most: f32) -> &mut Self {
        self.then(move |w, c| c.since > 0.05 && w.audio.kick || c.since >= most || w.rush)
    }

    /// Waits until this many seconds before the big moment.
    pub fn before(&mut self, secs: f32) -> &mut Self {
        self.then(move |w, c| c.to_peak <= secs || w.rush)
    }

    /// Somebody else goes somewhere; nobody waits for him.
    pub fn send(&mut self, id: usize, off: f32, pace: f32) -> &mut Self {
        self.now(move |w| {
            let to = w.place + off;
            w.go(id, to, pace);
        })
    }

    /// Two look at each other.
    pub fn meet(&mut self, a: usize, b: usize) -> &mut Self {
        self.now(move |w| {
            w.face(a, b);
            w.face(b, a);
        })
    }

    pub fn fight(&mut self, mut f: Fight) -> &mut Self {
        self.then(move |w, c| f.step(w, c))
    }

    pub fn boss(&mut self, mut b: Boss) -> &mut Self {
        self.then(move |w, c| b.step(w, c))
    }

    /// The big moment is over: from now on the way to the next place is built.
    pub fn decided(&mut self) -> &mut Self {
        self.now(|w| w.decided = true)
    }

    pub fn say(&mut self, id: usize, s: Sign) -> &mut Self {
        self.now(move |w| w.say(id, s))
    }

    pub fn shout(&mut self, id: usize, s: Sign) -> &mut Self {
        self.now(move |w| w.shout(id, s))
    }

    pub fn act(&mut self, id: usize, a: Act) -> &mut Self {
        self.now(move |w| w.act(id, a))
    }

    pub fn keep(&mut self, id: usize, s: Still) -> &mut Self {
        self.now(move |w| w.keep(id, s))
    }

    /// Everything he wins has arrived.
    pub fn gained(&mut self) -> &mut Self {
        self.then(|w, c| w.gains_done() || c.since > 6.0)
    }

    /// The camera stays between him and the scene.
    pub fn watch(&mut self, off: f32, high: f32) -> &mut Self {
        self.now(move |w| {
            w.cam.aim = Aim::Spot(w.place + off);
            w.cam.high = high;
        })
    }

    /// The camera runs along with him again.
    pub fn follow(&mut self) -> &mut Self {
        self.now(|w| {
            w.cam.aim = Aim::Run;
            w.cam.high = USUAL;
            w.cam.lift = 0.0;
        })
    }
}

/// How fast he runs in a part of a song.
pub fn pace(m: Mood) -> f32 {
    match m {
        Mood::Calm => 4.2,
        Mood::Flow => 5.6,
        Mood::Wild => 7.0,
    }
}

/// What his class throws.
pub fn missile(c: Class) -> Missile {
    match c {
        Class::Fire => Missile::Fire,
        Class::Ice => Missile::Ice,
        Class::Storm => Missile::Storm,
        Class::Ranger => Missile::Arrow,
        _ => Missile::Knife,
    }
}
