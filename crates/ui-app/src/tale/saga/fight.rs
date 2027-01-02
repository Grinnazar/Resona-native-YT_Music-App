//! Fights in the beat: somebody raises his weapon, holds his breath until the drum, and strikes. The
//! last enemy falls in the big moment of the song.

use std::f32::consts::PI;

use egui::{Vec2, vec2};

use super::beasts::{Deed, Kind};
use super::folk::Class;
use super::person::{Act, Still};
use super::poses::{Blow, Grip};
use super::sparks::Missile;
use super::world::{Cue, HERO, World, missile};
use crate::progress_bar::scene::rng::{Rng, lerp};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Turn {
    /// Stands ready for this long.
    Rest(f32),
    Close,
    Hold,
    Swing,
    /// Something he threw is on its way.
    Fly,
}

/// What somebody does about a blow.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Answer {
    Block,
    Roll,
    Leap,
    Hurt,
}

/// Two who fight each other.
struct Duel {
    who: usize,
    foe: Option<usize>,
    turn: Turn,
    t: f32,
    /// It is his turn, not the turn of his enemy.
    mine: bool,
    blow: Blow,
    answer: Answer,
    count: u32,
}

/// What the whole fight wants from a duel right now.
struct Order {
    /// Seconds until the last one has to fall.
    end: f32,
    /// One of them may fall now.
    due: bool,
    /// Only one is left.
    last: bool,
    /// Nobody falls: practice, or a boss that has its own time.
    harmless: bool,
}

/// How somebody strikes with what he has in his hands.
pub fn blow_of(w: &mut World, id: usize, before: Blow) -> Blow {
    let mut rng = Rng::new(w.rng.unit(), 0xB10);
    let class = w.who.class;
    let Some(p) = w.p(id) else { return Blow::Over };
    let grip = if p.armed { p.grip() } else { Grip::Fists };
    let list: &[Blow] = match grip {
        Grip::Fists => &[Blow::Punch, Blow::Hook, Blow::Kick, Blow::Punch],
        Grip::One => &[Blow::Over, Blow::Rise, Blow::Thrust, Blow::Spin, Blow::Over, Blow::Smash],
        Grip::Long => &[Blow::Over, Blow::Rise, Blow::Spin, Blow::Smash],
        Grip::Two => &[Blow::Over, Blow::Left, Blow::Rise, Blow::Left, Blow::Spin, Blow::Thrust],
        Grip::Staff => if id != HERO || class.casts() { &[Blow::Cast, Blow::Cast, Blow::Ground] } else { &[Blow::Over, Blow::Thrust] },
        Grip::Bow => &[Blow::Shoot],
    };
    for _ in 0..6 {
        let b = list[rng.below(list.len())];
        if b != before || list.len() < 2 {
            return b;
        }
    }
    list[0]
}

/// Is this something that flies to the enemy?
fn flies(b: Blow) -> bool {
    matches!(b, Blow::Cast | Blow::Shoot | Blow::Throw)
}

/// What flies out of somebody's hands.
fn thrown(w: &World, id: usize) -> Missile {
    if id == HERO {
        return missile(w.who.class);
    }
    let staff = w.cast.iter().find(|a| a.id == id).is_some_and(|a| a.p.grip() == Grip::Staff);
    if staff { Missile::Fire } else { Missile::Arrow }
}

/// Lets the thing go that he holds in his hands.
pub fn let_go(w: &mut World, id: usize, whom: usize) {
    let kind = thrown(w, id);
    let from = match w.p(id) {
        Some(p) if kind == Missile::Arrow => p.other_hand(),
        Some(p) => p.other_hand() + vec2(0.2 * p.facing, 0.05),
        None => w.heart(id),
    };
    w.throw(kind, from, id, whom);
}

impl Duel {
    fn new(who: usize, rng: &mut Rng) -> Self {
        Self { who, foe: None, turn: Turn::Rest(0.1), t: 0.0, mine: rng.chance(0.5), blow: Blow::Over, answer: Answer::Block, count: 0 }
    }

    /// Next: who strikes, and how.
    fn choose(&mut self, w: &mut World, o: &Order) {
        let hurry = o.due || o.end < 1.3 && o.last;
        // Whoever defended himself strikes back.
        self.mine = hurry || if self.mine { w.rng.chance(0.45) } else { w.rng.chance(0.85) };
        let striker = if self.mine { self.who } else { self.foe.unwrap_or(self.who) };
        self.blow = blow_of(w, striker, self.blow);
        self.turn = Turn::Close;
        self.t = 0.0;
        self.count += 1;
        let r = w.rng.unit();
        self.answer = if r < 0.42 { Answer::Block } else if r < 0.68 { Answer::Roll } else if r < 0.90 { Answer::Leap } else { Answer::Hurt };
        if self.who != HERO && self.answer == Answer::Leap {
            self.answer = Answer::Block;
        }
    }

    /// How far away the striker wants to stand.
    fn distance(&self, w: &mut World, striker: usize, other: usize) -> f32 {
        let half = w.half(other);
        if flies(self.blow) {
            return if striker == HERO { 4.8 } else { 5.6 } + half;
        }
        match w.p(striker) {
            Some(p) => match self.blow {
                Blow::Ground => 1.8 + half,
                Blow::Smash => p.reach() + 1.35 + half * 0.8,
                Blow::Kick | Blow::Punch | Blow::Hook => 0.95 * p.size + half * 0.8,
                _ => p.reach() * 0.88 + half * 0.8,
            },
            None => w.half(striker) * 1.4 + 0.55,
        }
    }

    fn step(&mut self, w: &mut World, c: &Cue, o: &Order, free: &[usize]) {
        self.t += c.dt;
        if !w.alive(self.who) {
            return;
        }
        let foe = match self.foe.filter(|f| w.alive(*f)) {
            Some(f) => f,
            None => {
                let x = w.at(self.who).x;
                let near = free.iter().copied().min_by(|a, b| (w.at(*a).x - x).abs().total_cmp(&(w.at(*b).x - x).abs()));
                self.foe = near;
                let Some(f) = near else { return };
                if w.busy(self.who) {
                    self.foe = None;
                    return;
                }
                (self.turn, self.t) = (Turn::Rest(0.06), 0.0);
                f
            }
        };
        let (a, b) = if self.mine { (self.who, foe) } else { (foe, self.who) };
        match self.turn {
            Turn::Rest(long) => {
                for id in [self.who, foe] {
                    w.guard(id);
                    if !w.busy(id) {
                        w.face(id, if id == foe { self.who } else { foe });
                    }
                }
                if self.t >= long && !w.busy(self.who) && !w.busy(foe) {
                    self.choose(w, o);
                }
            }
            Turn::Close => {
                let want = self.distance(w, a, b);
                let (xa, xb) = (w.at(a).x, w.at(b).x);
                let side = if xb >= xa { 1.0 } else { -1.0 };
                let gap = (xb - xa).abs();
                if !w.busy(b) {
                    w.guard(b);
                    w.face(b, a);
                }
                let there = if flies(self.blow) { gap > 2.4 && gap < 9.5 } else { gap < want + 0.30 };
                if there || self.t > 1.5 {
                    if self.t > 1.5 && gap > want + 1.6 {
                        // Never reached him: try again.
                        (self.turn, self.t) = (Turn::Rest(0.0), 0.0);
                        return;
                    }
                    if flies(self.blow) && gap <= 2.4 {
                        self.blow = if w.p(a).is_some_and(|p| p.grip() == Grip::Staff) { Blow::Ground } else { Blow::Kick };
                    }
                    w.halt(a);
                    w.face(a, b);
                    w.ready(a, self.blow);
                    if b == HERO && self.answer == Answer::Block {
                        w.keep(HERO, Still::Block);
                    }
                    (self.turn, self.t) = (Turn::Hold, 0.0);
                } else if !w.busy(a) {
                    let pace = if a == HERO { 7.6 } else { 6.4 };
                    let goal = if flies(self.blow) { xb - side * want.clamp(3.0, 7.0) } else { xb - side * (want - 0.12) };
                    w.go(a, goal, pace);
                }
            }
            Turn::Hold => {
                w.face(a, b);
                let least = if self.mine { 0.13 } else { 0.32 };
                let lag = if flies(self.blow) { 0.09 + (w.at(b).x - w.at(a).x).abs() / 19.0 } else { hit_after(self.blow) };
                let beat = w.audio.kick || w.audio.snare;
                let now = if self.mine && o.last && !o.harmless && o.end < 1.1 {
                    // The last blow of a fight belongs to the big moment.
                    o.end <= lag
                } else {
                    self.t > least && (beat || self.t > 0.62)
                };
                if now {
                    w.strike(a);
                    if b == HERO {
                        self.dodge(w, a);
                    }
                    (self.turn, self.t) = (Turn::Swing, 0.0);
                }
            }
            Turn::Swing => {
                if w.landed(a) {
                    if flies(self.blow) {
                        let_go(w, a, b);
                        (self.turn, self.t) = (Turn::Fly, 0.0);
                    } else {
                        self.lands(w, o, a, b, None);
                    }
                } else if self.t > 1.0 {
                    (self.turn, self.t) = (Turn::Rest(0.0), 0.0);
                }
            }
            Turn::Fly => {
                let hit = w.hits.iter().find(|h| h.by == a && h.whom == b).map(|h| h.kind);
                if hit.is_some() || self.t > 1.1 {
                    self.lands(w, o, a, b, hit.or(Some(Missile::Arrow)));
                }
            }
        }
    }

    /// The hero rolls or jumps out of the way.
    fn dodge(&mut self, w: &mut World, from: usize) {
        let side = if w.at(from).x >= w.hero.at.x { 1.0 } else { -1.0 };
        let half = w.half(from);
        match self.answer {
            Answer::Roll if half < 1.0 => w.act(HERO, Act::Roll { pace: side * 6.8 }),
            Answer::Roll => w.act(HERO, Act::Roll { pace: -side * 6.0 }),
            Answer::Leap if half < 1.0 => {
                let to = w.at(from).x + side * 1.7;
                w.act(HERO, Act::Leap { to, high: 2.0 });
            }
            _ => {}
        }
    }

    /// A blow is there.
    fn lands(&mut self, w: &mut World, o: &Order, a: usize, b: usize, magic: Option<Missile>) {
        self.t = 0.0;
        self.turn = Turn::Rest(w.rng.range(0.02, 0.16));
        let (pa, pb) = (w.at(a).x, w.at(b).x);
        let side = if pb >= pa { 1.0 } else { -1.0 };
        let way = vec2(side, 0.25);
        let gap = (pb - pa).abs();
        let reach = self.distance(w, a, b) + 1.3;
        if self.blow == Blow::Ground {
            // The ground bursts open, everybody near flies away.
            w.stamp(pa + side * 0.8, 2.2);
            let (p, gem) = (vec2(pa + side * 0.9, w.at(a).y + 0.2), w.gem());
            w.sparks.ring(p, 0.35, 3.0, gem, 0.35);
            w.quake(0.45);
        }
        if magic.is_none() && gap > reach {
            return;
        }
        if self.mine {
            let kill = !o.harmless && o.due && (!o.last || o.end < 0.25);
            if kill {
                let magic = magic.filter(|m| *m != Missile::Arrow && *m != Missile::Knife);
                w.slay(b, self.blow, way, magic);
                if o.last {
                    w.decide(1.0);
                }
                self.foe = None;
                self.turn = Turn::Rest(0.10);
                return;
            }
            let p = w.heart(b);
            let r = w.rng.unit();
            if w.is_beast(b) || r < 0.40 && magic.is_none() || self.blow == Blow::Ground {
                w.hurt(b, way);
                if !w.is_beast(b) && (matches!(self.blow, Blow::Kick | Blow::Ground | Blow::Smash) || w.rng.chance(0.2)) {
                    // Thrown back; he will get up again.
                    let (by, up) = (side * w.rng.range(3.0, 4.6), w.rng.range(2.8, 3.8));
                    w.act(b, Act::Fling { by, up });
                    self.turn = Turn::Rest(0.55);
                }
            } else {
                // Blocked: metal on metal.
                w.act(b, Act::Keep(Still::Block));
                w.clash(p + vec2(-side * 0.35, 0.15), way, 1.0);
                if let Some(q) = w.p(b) {
                    q.at.x += side * 0.22;
                }
            }
        } else if b == HERO {
            let p = w.hero.heart();
            match self.answer {
                Answer::Roll | Answer::Leap if w.half(a) < 1.0 || self.answer == Answer::Roll => {
                    w.stamp(pb, 0.6);
                }
                Answer::Hurt if magic.is_none() || o.end > 2.0 => {
                    w.hurt(HERO, way);
                    if w.half(a) > 1.0 {
                        w.act(HERO, Act::Fling { by: side * 5.0, up: 3.6 });
                    }
                    self.turn = Turn::Rest(0.25);
                }
                _ => {
                    w.keep(HERO, Still::Block);
                    w.clash(p + vec2(-side * 0.45, 0.10), way, 1.2);
                    w.hero.at.x += side * if w.half(a) > 1.0 { 0.55 } else { 0.16 };
                }
            }
        } else if w.rng.chance(0.5) {
            w.keep(b, Still::Block);
            let p = w.heart(b);
            w.clash(p + vec2(-side * 0.4, 0.1), way, 1.0);
        } else {
            w.hurt(b, way);
        }
    }
}

/// Seconds from letting go to the hit.
fn hit_after(b: Blow) -> f32 {
    super::poses::blow(b, false).hit
}

/// Many against one, or against him and his friends.
pub struct Fight {
    foes: Vec<usize>,
    all: usize,
    duels: Vec<Duel>,
    /// Length of the fight; without one it ends in the big moment of the chapter.
    long: Option<f32>,
    span: f32,
    t: f32,
    done: f32,
    harmless: bool,
    /// Only fists.
    bare: bool,
    /// His friends look on.
    alone: bool,
}

impl Fight {
    pub fn new(foes: Vec<usize>) -> Self {
        Self { all: foes.len(), foes, duels: Vec::new(), long: None, span: 0.0, t: 0.0, done: 0.0, harmless: false, bare: false, alone: false }
    }

    /// Ends after this time and not in the big moment.
    pub fn long(mut self, secs: f32) -> Self {
        self.long = Some(secs);
        self
    }

    /// Nobody gets hurt.
    pub fn harmless(mut self) -> Self {
        self.harmless = true;
        self
    }

    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    pub fn alone(mut self) -> Self {
        self.alone = true;
        self
    }

    fn end(&self, w: &World, c: &Cue) -> f32 {
        if w.rush { 0.0 } else { self.long.map_or(c.to_peak, |l| l - self.t) }
    }

    pub fn step(&mut self, w: &mut World, c: &Cue) -> bool {
        self.t += c.dt;
        let end = self.end(w, c);
        if self.duels.is_empty() {
            self.span = end.max(0.5);
            w.alone = true;
            w.hero.halt();
            self.duels.push(Duel::new(HERO, &mut w.rng));
            w.arm(HERO, !self.bare);
            for f in w.friends().into_iter().filter(|_| !self.alone) {
                self.duels.push(Duel::new(f, &mut w.rng));
                w.arm(f, !self.bare);
            }
            for f in self.foes.clone() {
                w.arm(f, !self.bare);
                w.is_foe(f);
            }
        }
        let living: Vec<usize> = self.foes.iter().copied().filter(|f| w.alive(*f)).collect();
        if living.is_empty() || self.harmless && end <= 0.0 {
            self.done += c.dt;
            if self.done > 0.30 {
                w.alone = false;
                for d in &self.duels {
                    w.guard(d.who);
                }
                return true;
            }
            return false;
        }
        let dead = self.all - living.len();
        let left = living.len();
        // They fall one after the other, the last one in the big moment.
        let part = 0.84 * (1.0 - (dead as f32 + 1.0) / self.all.max(1) as f32).max(0.0).powf(0.9);
        let due = end <= self.span * part + if left == 1 { 0.20 } else { 0.0 };
        let mut taken: Vec<usize> = self.duels.iter().filter_map(|d| d.foe).filter(|f| w.alive(*f)).collect();
        for i in 0..self.duels.len() {
            let mut d = std::mem::replace(&mut self.duels[i], Duel::new(HERO, &mut Rng::new(0.0, 0)));
            // He wants somebody for himself; when nobody is left, two take on the same one.
            let mut free: Vec<usize> = living.iter().copied().filter(|f| !taken.contains(f)).collect();
            if free.is_empty() && (d.who == HERO || left > 1) {
                free = living.clone();
            }
            let order = Order { end, due: due && (d.who == HERO || left > 1), last: left == 1, harmless: self.harmless || left == 1 && d.who != HERO };
            d.step(w, c, &order, &free);
            if let Some(f) = d.foe {
                if !taken.contains(&f) {
                    taken.push(f);
                }
            }
            self.duels[i] = d;
        }
        // The others wait around him for their turn.
        let x = w.hero.at.x;
        for (j, f) in living.iter().copied().filter(|f| !taken.contains(f)).enumerate() {
            if w.busy(f) {
                continue;
            }
            let at = w.at(f).x;
            let side = if j % 2 == 0 { 1.0 } else { -1.0 };
            let goal = x + side * (3.1 + 0.95 * (j / 2) as f32 + w.half(f)) + 0.5 * (self.t * 0.9 + j as f32).sin();
            let still = w.p(f).is_some_and(|p| matches!(p.doing(), Act::Keep(Still::Down)));
            if still {
                w.act(f, Act::GetUp);
            } else if (goal - at).abs() > 0.7 {
                w.go(f, goal, if (goal - at).abs() > 3.0 { 6.0 } else { 3.0 });
            } else {
                w.guard(f);
                w.face(f, HERO);
            }
        }
        // Whoever was thrown to the ground gets up again.
        for f in living {
            if let Some(p) = w.p(f) {
                if matches!(p.doing(), Act::Keep(Still::Down)) && p.since > 0.25 {
                    p.act(Act::GetUp);
                }
            }
        }
        for id in w.friends().into_iter().chain([HERO]) {
            if let Some(p) = w.p(id) {
                if matches!(p.doing(), Act::Keep(Still::Down)) && p.since > 0.15 {
                    p.act(Act::GetUp);
                }
            }
        }
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    Roar,
    Rest(f32),
    /// The monster comes closer, draws back, strikes.
    Stalk,
    Wind,
    Blow,
    Breath(f32),
    /// His turn: this many hits are left.
    Close(u8),
    Hold(u8),
    Swing(u8),
    Fly(u8),
    Last,
    Falls,
}

/// One against something very large.
pub struct Boss {
    id: usize,
    phase: Phase,
    t: f32,
    blow: Blow,
    answer: Answer,
    friends: Vec<Duel>,
    /// It gets away in the end instead of falling.
    pub flees: bool,
    turns: u32,
    begun: bool,
}

impl Boss {
    pub fn new(id: usize) -> Self {
        Self { id, phase: Phase::Roar, t: 0.0, blow: Blow::Over, answer: Answer::Roll, friends: Vec::new(), flees: false, turns: 0, begun: false }
    }

    pub fn flees(mut self) -> Self {
        self.flees = true;
        self
    }

    fn to(&mut self, p: Phase) {
        self.phase = p;
        self.t = 0.0;
    }

    fn breathes(w: &World, id: usize) -> bool {
        w.beasts.iter().find(|b| b.id == id).is_some_and(|b| matches!(b.kind, Kind::Dragon | Kind::Yeti))
    }

    pub fn step(&mut self, w: &mut World, c: &Cue) -> bool {
        self.t += c.dt;
        let id = self.id;
        let end = if w.rush { 0.0 } else { c.to_peak };
        if !self.begun {
            self.begun = true;
            w.alone = true;
            w.arm(HERO, true);
            w.hero.halt();
            w.guard(HERO);
            for f in w.friends() {
                self.friends.push(Duel::new(f, &mut w.rng));
                w.arm(f, true);
            }
            if let Some(m) = w.monster(id) {
                m.b.tell(Deed::Roar);
            }
            w.quake(0.6);
        }
        if !w.alive(id) {
            if self.t > 0.9 {
                w.alone = false;
                w.guard(HERO);
                return true;
            }
            return false;
        }
        let (x, hx) = (w.at(id).x, w.hero.at.x);
        let side = if x >= hx { 1.0 } else { -1.0 };
        let [half, high] = w.monster(id).map_or([1.0, 3.0], |m| m.b.size());
        let front = half * 0.62;
        // Where its fist, claw or mouth comes down.
        let far = match w.beasts.iter().find(|b| b.id == id).map(|b| b.kind) {
            Some(Kind::Golem) => 1.46 * half,
            Some(Kind::Yeti) => 1.66 * half,
            Some(Kind::Troll) => 1.79 * half,
            Some(Kind::Worm) => 1.75,
            Some(Kind::Dragon) => half,
            Some(Kind::Griffin) => 1.18 * half,
            _ => front + 0.7,
        };
        let gap = (x - hx).abs();
        let casts = w.who.class.casts() || w.who.class == Class::Ranger && w.gear.weapon > 0;
        let beat = w.audio.kick || w.audio.snare;
        if !matches!(self.phase, Phase::Blow | Phase::Falls) && !w.busy(id) {
            w.face(id, HERO);
        }
        // Time for the last blow: he needs a moment to get up there.
        let run_up = if casts { 1.15 } else { 0.95 };
        if end < run_up && !matches!(self.phase, Phase::Last | Phase::Falls | Phase::Breath(_)) && !w.hero.busy() {
            self.finish(w, casts, side, front, high, end.max(0.45));
        }
        match self.phase {
            Phase::Roar => {
                if self.t > 0.12 && self.t < 0.9 {
                    w.cam.shake = w.cam.shake.max(0.35);
                }
                if self.t > 1.0 {
                    self.to(Phase::Rest(0.1));
                }
            }
            Phase::Rest(long) => {
                w.guard(HERO);
                w.guard(id);
                if !w.hero.busy() {
                    w.face(HERO, id);
                }
                if matches!(w.hero.doing(), Act::Keep(Still::Down)) {
                    w.act(HERO, Act::GetUp);
                }
                if self.t > long && !w.hero.busy() && !w.busy(id) {
                    self.turns += 1;
                    if self.turns % 2 == 1 {
                        if Self::breathes(w, id) && self.turns % 4 == 3 && end > 3.6 && gap > front + 1.5 {
                            self.to(Phase::Breath(1.5));
                        } else {
                            self.to(Phase::Stalk);
                        }
                    } else {
                        let hits = 2 + w.rng.below(2) as u8;
                        self.to(Phase::Close(hits));
                    }
                }
            }
            Phase::Stalk => {
                w.guard(HERO);
                w.face(HERO, id);
                let want = far + 0.2;
                if gap <= want + 0.4 || self.t > 1.3 {
                    w.ready(id, Blow::Over);
                    let r = w.rng.unit();
                    self.answer = if r < 0.40 { Answer::Roll } else if r < 0.66 { Answer::Leap } else if r < 0.88 { Answer::Block } else { Answer::Hurt };
                    self.to(Phase::Wind);
                } else {
                    w.go(id, hx + side * want, 4.4);
                }
            }
            Phase::Wind => {
                w.face(HERO, id);
                if self.answer == Answer::Block && self.t > 0.12 {
                    w.keep(HERO, Still::Block);
                }
                if self.t > 0.46 && (beat || self.t > 0.95) {
                    w.strike(id);
                    match self.answer {
                        Answer::Roll => w.act(HERO, Act::Roll { pace: -side * 6.4 }),
                        Answer::Leap => w.act(HERO, Act::Leap { to: hx - side * 3.0, high: 1.5 }),
                        _ => {}
                    }
                    self.to(Phase::Blow);
                }
            }
            Phase::Blow => {
                if w.landed(id) {
                    let p = vec2(w.at(id).x - side * far, w.at(id).y);
                    w.stamp(p.x, 2.4);
                    w.quake(0.65);
                    let ring = w.ground();
                    w.sparks.ring(p + vec2(0.0, 0.2), 0.4, 2.4, ring, 0.35);
                    match self.answer {
                        Answer::Block => {
                            let q = w.hero.heart();
                            w.clash(q + vec2(side * 0.4, 0.2), vec2(-side, 0.4), 1.8);
                            w.hero.at.x -= side * 0.7;
                        }
                        Answer::Hurt => {
                            w.hurt(HERO, vec2(-side, 0.3));
                            w.act(HERO, Act::Fling { by: -side * 5.4, up: 4.0 });
                        }
                        _ => {}
                    }
                    self.to(Phase::Rest(0.18));
                } else if self.t > 1.4 {
                    self.to(Phase::Rest(0.1));
                }
            }
            Phase::Breath(long) => {
                // He holds against it with everything he has.
                let at = w.hero.heart() + vec2(side * 0.5, 0.0);
                w.face(HERO, id);
                w.keep(HERO, Still::Block);
                if let Some(m) = w.monster(id) {
                    m.b.tell(Deed::Breathe { at });
                }
                let force = w.beasts.iter().find(|b| b.id == id).map_or(0.0, |b| b.b.breath());
                if force > 0.3 {
                    w.hero.at.x -= side * 0.9 * c.dt;
                    w.cam.shake = w.cam.shake.max(0.30);
                    let q = w.hero.heart() + vec2(side * 0.45, 0.1);
                    let hot = if w.is(id, Kind::Yeti) { [0.5, 0.85, 1.0] } else { [1.0, 0.6, 0.2] };
                    if w.rng.rate(60.0, c.dt) {
                        let up = vec2(-side * 2.0, w.rng.signed() * 5.0);
                        w.sparks.sparks(&mut w.rng, q, 0.35, 3, hot, up, 3.0);
                    }
                }
                if self.t > long || end < 0.9 {
                    if let Some(m) = w.monster(id) {
                        m.b.tell(Deed::Stand);
                    }
                    self.to(Phase::Rest(0.15));
                }
            }
            Phase::Close(n) => {
                w.guard(id);
                let want = if casts { front + 4.2 } else { front + w.hero.reach() * 0.72 };
                let there = if casts { gap > front + 2.2 && gap < front + 7.5 } else { gap <= want + 0.3 };
                if there || self.t > 1.4 {
                    self.blow = blow_of(w, HERO, self.blow);
                    if casts && self.blow == Blow::Ground {
                        self.blow = Blow::Cast;
                    }
                    w.halt(HERO);
                    w.face(HERO, id);
                    w.ready(HERO, self.blow);
                    self.to(Phase::Hold(n));
                } else if !w.hero.busy() {
                    w.go(HERO, x - side * want, 8.0);
                }
            }
            Phase::Hold(n) => {
                if self.t > 0.10 && (beat || self.t > 0.55) {
                    w.strike(HERO);
                    self.to(Phase::Swing(n));
                }
            }
            Phase::Swing(n) => {
                if w.hero.landed() {
                    if flies(self.blow) {
                        let_go(w, HERO, id);
                        self.to(Phase::Fly(n));
                    } else {
                        self.wound(w, side, front, n);
                    }
                } else if self.t > 1.0 {
                    self.to(Phase::Rest(0.0));
                }
            }
            Phase::Fly(n) => {
                if w.hits.iter().any(|h| h.by == HERO && h.whom == id) || self.t > 1.0 {
                    self.wound(w, side, front, n);
                }
            }
            Phase::Last => {
                let hit = if casts {
                    if w.hero.landed() {
                        let_go(w, HERO, id);
                        if let Some(s) = w.shots.last_mut() {
                            s.size = 2.6;
                        }
                    }
                    if matches!(w.hero.doing(), Act::Ready(_)) {
                        let gem = w.gem();
                        let p = w.hero.other_hand();
                        if w.rng.rate(70.0, c.dt) {
                            let a = w.rng.range(0.0, 2.0 * PI);
                            let q = p + Vec2::angled(a) * 1.1;
                            w.sparks.sparks(&mut w.rng, q, 0.3, 1, gem, (p - q) * 3.4, 0.4);
                        }
                        if end <= 0.42 || self.t > 2.0 {
                            w.strike(HERO);
                        }
                    }
                    w.hits.iter().any(|h| h.by == HERO && h.whom == id) || self.t > 2.6
                } else {
                    w.hero.landed() || self.t > 1.8
                };
                if hit {
                    let way = vec2(side, 0.2);
                    let at = if casts { w.heart(id) } else { w.hero.tip() };
                    let gem = w.gem();
                    w.sparks.ring(at, 0.5, 4.5, gem, 0.5);
                    w.sparks.sparks(&mut w.rng, at, 0.4, 50, gem, vec2(-side * 1.0, 2.0), 8.0);
                    w.decide(1.4);
                    if self.flees {
                        w.hurt(id, way);
                        w.settle(id);
                        w.alone = false;
                        return true;
                    }
                    w.slay(id, Blow::Smash, way, None);
                    self.to(Phase::Falls);
                }
            }
            Phase::Falls => {}
        }
        // His friends do what they can.
        let order = Order { end: 9.0, due: false, last: false, harmless: true };
        let mut friends = std::mem::take(&mut self.friends);
        for d in &mut friends {
            d.mine = true;
            d.step(w, c, &order, &[id]);
        }
        self.friends = friends;
        false
    }

    /// He hit it.
    fn wound(&mut self, w: &mut World, side: f32, front: f32, left: u8) {
        let p = vec2(w.at(self.id).x - side * front * 0.8, w.hero.heart().y + 0.3);
        let colors = w.colors(self.id);
        w.sparks.shreds(&mut w.rng, p, 0.3, 16, &colors, vec2(-side * 1.2, 1.6), 3.4);
        w.clash(p, vec2(-side, 0.6), 1.0);
        let deep = left <= 1;
        if let Some(m) = w.monster(self.id) {
            m.flash = 0.8;
            if deep {
                m.b.tell(Deed::Hurt);
            }
        }
        if deep { self.to(Phase::Rest(0.22)) } else { self.to(Phase::Close(left - 1)) }
    }

    /// The last blow: from above with everything he has, or with all his magic at once.
    fn finish(&mut self, w: &mut World, casts: bool, side: f32, front: f32, high: f32, end: f32) {
        w.guard(self.id);
        if casts {
            let b = if w.who.class == Class::Ranger { Blow::Shoot } else { Blow::Cast };
            w.face(HERO, self.id);
            w.ready(HERO, b);
        } else {
            let to = w.at(self.id).x - side * front * 0.62;
            let top = (high * 0.60 - 0.9).clamp(0.6, 3.6);
            w.hero.facing = side;
            let from = w.hero.at.x;
            // Not from too near, nobody jumps straight up.
            let long = lerp(0.62, 0.95, ((to - from).abs() / 5.0).min(1.0)).min(end.max(0.5));
            w.act(HERO, Act::Dive { to, top, long });
        }
        self.to(Phase::Last);
    }
}

/// Many who run past: he cuts them down without stopping.
pub fn pass_blow(w: &mut World) -> Blow {
    let grip = w.hero.grip();
    let list: &[Blow] = match grip {
        _ if !w.hero.armed || w.gear.weapon == 0 => &[Blow::Kick, Blow::Hook, Blow::Punch],
        Grip::Two => &[Blow::Over, Blow::Rise, Blow::Left, Blow::Spin],
        Grip::Staff => &[Blow::Cast],
        Grip::Bow => &[Blow::Shoot],
        _ => &[Blow::Over, Blow::Rise, Blow::Spin],
    };
    list[w.rng.below(list.len())]
}
