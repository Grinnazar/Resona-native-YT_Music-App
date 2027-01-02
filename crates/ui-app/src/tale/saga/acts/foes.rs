//! Those who do not want him to get there.

use egui::vec2;

use super::Set;
use crate::tale::saga::beasts::{Deed, Kind};
use crate::tale::saga::fight::{Boss, Fight};
use crate::tale::saga::folk::Folk;
use crate::tale::saga::land::Site;
use crate::tale::saga::person::{Act, Still};
use crate::tale::saga::poses::Blow;
use crate::tale::saga::props::{heights, homes, wilds};
use crate::tale::saga::signs::Sign;
use crate::tale::saga::world::HERO;
use crate::tale::script::Mood;

impl Set<'_> {
    /// How many come: more in wild parts and against more friends.
    fn many(&self) -> usize {
        let base = match self.scene.mood {
            Mood::Calm => 2,
            Mood::Flow => 3,
            Mood::Wild => 4,
        };
        base + usize::from(self.scene.boss) * 2 + self.w.friends().len().min(1)
    }

    /// They come running from both sides.
    fn storm(&mut self, foes: &[usize]) {
        let come = foes.to_vec();
        self.s.now(move |w| {
            for (i, id) in come.iter().enumerate() {
                w.arm(*id, true);
                let side = if w.at(*id).x > w.hero.at.x { 1.0 } else { -1.0 };
                let x = w.hero.at.x + side * (2.6 + 0.8 * i as f32);
                w.go(*id, x, 7.0);
            }
            w.arm(HERO, true);
            w.act(HERO, Act::Guard);
        });
    }

    /// Takes what the last of them had.
    fn loot(&mut self) {
        let wins = self.wins();
        self.s.now(move |w| {
            let x = w.hero.at.x + 1.6 * w.hero.facing;
            let from = vec2(x, w.land.y(x) + 0.6);
            w.gain(from, &wins);
        });
        self.s.decided();
        self.s.gained();
        self.s.now(|w| w.air.flare = w.air.flare.max(0.35));
    }
}

pub fn ambush(t: &mut Set<'_>) {
    let n = t.many();
    let mut foes = Vec::new();
    for i in 0..n {
        // Some of them wait behind him.
        let off = if i % 3 == 2 { -9.0 - i as f32 * 0.5 } else { 7.6 + 1.1 * i as f32 };
        foes.push(t.person(Folk::Bandit, off, -off.signum()));
    }
    if t.scene.boss || t.rng.chance(0.35) {
        foes.push(t.person(Folk::Chief, 11.0, -1.0));
    }
    let friend = t.mate(-10.5, 1.0);
    let first = foes[0];
    t.arrive(0.0);
    t.watch(0.0, 7.4);
    t.s.shout(HERO, Sign::Ask);
    t.s.shout(first, Sign::Coin);
    t.storm(&foes);
    t.s.wait(0.55);
    if let Some(id) = friend {
        // Somebody comes to help.
        t.s.now(move |w| {
            w.shout(id, Sign::Fist);
            w.join(id);
            w.arm(id, true);
            let x = w.hero.at.x - 1.5;
            w.go(id, x, 8.0);
        });
    }
    t.s.fight(Fight::new(foes));
    t.loot();
    t.cheer(0.5);
}

pub fn wolves(t: &mut Set<'_>) {
    let n = t.many() + 1;
    let mut foes = Vec::new();
    for i in 0..n {
        let off = if i % 2 == 1 { -8.6 - i as f32 * 0.5 } else { 7.6 + 0.9 * i as f32 };
        let size = t.rng.range(0.95, 1.1);
        foes.push(t.beast(Kind::Wolf, size, off, -off.signum()));
    }
    foes.push(t.beast(Kind::Wolf, 1.45, 11.5, -1.0));
    let friend = t.mate(-11.0, 1.0);
    t.arrive(0.0);
    t.watch(0.0, 7.1);
    let first = foes[0];
    t.s.now(move |w| {
        w.shout(HERO, Sign::Claw);
        if let Some(m) = w.monster(first) {
            m.b.tell(Deed::Roar);
        }
    });
    t.storm(&foes);
    t.s.wait(0.6);
    if let Some(id) = friend {
        t.s.now(move |w| {
            w.join(id);
            w.arm(id, true);
            let x = w.hero.at.x - 1.5;
            w.go(id, x, 8.0);
        });
    }
    t.s.fight(Fight::new(foes));
    t.loot();
    t.cheer(0.4);
}

/// The dead get up, one with every beat.
pub fn undead(t: &mut Set<'_>) {
    let n = t.many() + 2;
    let mut foes: Vec<usize> = (0..n).map(|i| {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let off = side * (1.9 + 1.05 * (i / 2) as f32 + 0.3 * t.rng.unit());
        t.person(Folk::Skeleton, off, -side)
    }).collect();
    foes.push(t.person(Folk::BoneKnight, 5.6, -1.0));
    for id in &foes {
        if let Some(a) = t.w.actor(*id) {
            a.hidden = true;
        }
    }
    for off in [-4.6, 3.9] {
        let item = homes::grave(&t.hues, &mut t.rng);
        t.put(item, off, -1.9);
    }
    t.arrive(-0.2);
    t.watch(0.2, 7.4);
    t.s.now(|w| {
        w.shout(HERO, Sign::Skull);
        w.arm(HERO, true);
        w.act(HERO, Act::Guard);
        w.quake(0.5);
    });
    let rise = foes.clone();
    let mut i = 0;
    t.s.then(move |w, c| {
        // Out of the ground on the beat, the first ones at once.
        if (w.audio.kick || w.audio.snare || c.since > 0.28 * i as f32 || w.rush) && i < rise.len() {
            let id = rise[i];
            i += 1;
            if let Some(a) = w.actor(id) {
                a.hidden = false;
                a.p.fold.v = 3.0;
            }
            let x = w.at(id).x;
            w.stamp(x, 1.3);
            w.quake(0.15);
            w.face(id, HERO);
        }
        i >= rise.len()
    });
    t.s.wait(0.25);
    t.s.fight(Fight::new(foes));
    t.loot();
    t.cheer(0.5);
}

/// Those who pray to the fire.
pub fn cult(t: &mut Set<'_>) {
    let n = t.many().max(3);
    let item = heights::brazier(&t.hues, &mut t.rng);
    t.put(item, 3.6, -1.7);
    let item = heights::brazier(&t.hues, &mut t.rng);
    t.put(item, -3.9, -1.8);
    let foes: Vec<usize> = (0..n).map(|i| t.person(Folk::Cultist, [2.7, 4.6, -3.4, 5.8, -5.0, 6.8][i % 6], if i % 6 == 2 || i % 6 == 4 { 1.0 } else { -1.0 })).collect();
    for id in &foes {
        t.w.arm(*id, true);
        t.w.keep(*id, Still::Lift);
    }
    let first = foes[0];
    let friend = t.mate(-9.5, 1.0);
    t.arrive(-0.8);
    t.watch(0.3, 7.4);
    t.s.shout(first, Sign::Flame);
    t.s.now(|w| w.air.flare = 0.6);
    t.s.wait(0.55);
    if let Some(id) = friend {
        t.s.now(move |w| {
            w.join(id);
            w.arm(id, true);
            let x = w.hero.at.x - 1.5;
            w.go(id, x, 8.0);
        });
    }
    t.s.fight(Fight::new(foes));
    t.loot();
    t.cheer(0.4);
}

/// Somebody sits in a cage, and others watch over it.
pub fn captive(t: &mut Set<'_>) {
    let cage = homes::cage(&t.hues, &mut t.rng);
    let cage = t.thing(cage, 3.0, -0.75);
    let id = t.mate(3.0, -1.0).unwrap_or_else(|| {
        let f = t.pick(&[Folk::Miner, Folk::Merchant, Folk::Monk, Folk::Wife]);
        t.person(f, 3.0, -1.0)
    });
    let comes = t.comes.is_some();
    if let Some(p) = t.w.p(id) {
        p.z = -0.75;
        p.act(Act::Keep(Still::Hang));
    } else if let Some(m) = t.w.monster(id) {
        m.b.depth(-0.75);
        m.b.tell(Deed::Rest);
    }
    let guard = if matches!(t.scene.country.site, Site::Ash | Site::Ruins | Site::Cave) { Folk::Cultist } else { Folk::Bandit };
    let n = t.many().min(3);
    let foes: Vec<usize> = (0..n).map(|i| t.person(guard, [1.2, 5.0, 6.2][i], -1.0)).collect();
    t.arrive(-1.7);
    t.watch(0.9, 7.2);
    t.s.shout(id, Sign::Cage);
    t.s.shout(HERO, Sign::Fist);
    t.storm(&foes);
    t.s.wait(0.4);
    t.s.fight(Fight::new(foes).long(4.6));
    t.s.now(move |w| {
        let x = w.place + 1.5;
        w.go(HERO, x, 6.5);
        w.keep(id, Still::Cheer);
    });
    t.s.wait(0.5);
    t.s.before(0.30);
    t.s.now(move |w| {
        w.halt(HERO);
        w.hero.facing = 1.0;
        w.arm(HERO, true);
        w.act(HERO, Act::Strike(Blow::Kick));
    });
    t.s.wait(0.08);
    t.s.now(move |w| {
        let p = w.at(cage) + vec2(0.0, 1.2);
        if let Some(c) = w.moving(cage) {
            c.gone = true;
        }
        let c = w.colors(usize::MAX);
        w.sparks.shreds(&mut w.rng, p, 0.0, 70, &c, vec2(2.0, 2.0), 5.0);
        w.sparks.ring(p, 0.3, 2.6, [1.0, 0.9, 0.7], 0.35);
        w.decide(0.8);
        w.act(id, Act::Guard);
    });
    t.s.wait(0.5);
    t.s.meet(HERO, id);
    t.s.say(id, Sign::Heart);
    t.win_from(id);
    if comes {
        t.joins(id);
    } else {
        t.s.now(move |w| {
            w.act(id, Act::Wave);
        });
    }
}

/// A friend who is none.
pub fn betrayal(t: &mut Set<'_>) {
    let there = t.w.cast.iter().find(|a| a.friend.is_some()).map(|a| a.id);
    // Somebody who jumped into the middle of the song has not met him yet.
    let id = there.unwrap_or_else(|| t.person(Folk::Thief, 1.8, -1.0));
    let flees = t.rng.chance(0.5);
    t.arrive(0.6);
    t.watch(-0.2, 6.7);
    t.s.now(move |w| {
        w.leave(id);
        let x = w.hero.at.x - 1.9;
        if (w.at(id).x - x).abs() > 1.0 && w.at(id).x < w.hero.at.x {
            w.go(id, x, 6.0);
        }
        w.hero.look = None;
        w.keep(HERO, Still::Gaze);
        w.say(HERO, Sign::Mountain);
    });
    t.s.wait(0.9);
    t.s.now(move |w| {
        w.face(id, HERO);
        w.arm(id, true);
        w.ready(id, Blow::Over);
        w.shout(id, Sign::Crown);
        w.air.flare = 0.4;
    });
    t.s.wait(0.55);
    t.s.now(move |w| {
        w.face(HERO, id);
        w.shout(HERO, Sign::Shout);
        w.act(HERO, Act::Leap { to: w.hero.at.x + 1.6, high: 1.2 });
        w.strike(id);
    });
    t.s.wait(0.5);
    if flees {
        t.s.fight(Fight::new(vec![id]).harmless());
        t.s.now(move |w| {
            let side = if w.at(id).x > w.hero.at.x { 1.0 } else { -1.0 };
            w.hurt(id, vec2(side, 0.3));
            w.act(id, Act::Fling { by: 5.0 * side, up: 4.6 });
            w.decide(0.9);
        });
        t.s.wait(1.0);
        t.s.now(move |w| {
            w.act(id, Act::GetUp);
        });
        t.s.wait(0.7);
        t.s.now(move |w| {
            let x = w.place - 40.0;
            w.go(id, x, 8.0);
            w.say(id, Sign::Skull);
        });
    } else {
        t.s.fight(Fight::new(vec![id]));
    }
    t.loot();
    t.s.now(|w| {
        w.arm(HERO, false);
        w.keep(HERO, Still::Hang);
    });
    t.s.wait(1.0);
}

/// Something much larger than he is.
pub fn boss(t: &mut Set<'_>, kind: Kind) {
    let site = t.scene.country.site;
    let (size, enter) = match kind {
        Kind::Bear => (1.55, 9.5),
        Kind::Troll => (1.0, 10.0),
        Kind::Golem => (1.0, 10.0),
        Kind::Yeti => (1.1, 10.0),
        Kind::Dragon => (0.72, 12.0),
        Kind::Griffin => (1.45, 12.0),
        Kind::Worm => (1.0, 4.2),
        _ => (1.2, 9.5),
    };
    let id = t.beast(kind, size, enter, -1.0);
    let lair = vec2(t.x + 2.6, t.w.land.y(t.x + 2.6));
    if let Some(m) = t.w.monster(id) {
        m.b.depth(-0.5);
        m.hidden = kind != Kind::Golem;
        if kind == Kind::Golem {
            // Nobody notices the heap of rocks beside the road.
            m.b.put(lair);
            m.b.tell(Deed::Rest);
        }
    }
    let high = t.w.monster(id).map_or(3.0, |m| m.b.size()[1]);
    // It lives here.
    match kind {
        Kind::Bear => {
            let item = homes::tent(&t.hues, &mut t.rng);
            t.put_flat(item, -5.4, -2.0, 0.9, false);
        }
        Kind::Dragon | Kind::Griffin => {
            let item = wilds::nest(&t.hues, &mut t.rng);
            t.put(item, 6.4, -1.4);
        }
        _ => {
            let item = heights::remains(&t.hues, &mut t.rng);
            t.put(item, 5.4, -1.9);
            if matches!(site, Site::Cave | Site::Snow) {
                let item = heights::crystals(&t.hues, &mut t.rng);
                t.put(item, -5.2, -1.9);
            }
        }
    }
    let friend = t.mate(-11.0, 1.0);
    t.arrive(-2.6);
    t.watch(0.6, (high * 1.45 + 2.6).clamp(7.4, 11.4));
    t.s.now(move |w| {
        w.cam.slow = 0.6;
        w.shout(HERO, Sign::Shout);
        w.act(HERO, Act::Guard);
        w.arm(HERO, true);
        if let Some(m) = w.monster(id) {
            m.hidden = false;
        }
        let to = w.place + 2.4;
        let y = w.land.y(to);
        match kind {
            Kind::Golem => {
                if let Some(m) = w.monster(id) {
                    m.b.tell(Deed::Stand);
                }
                w.say(HERO, Sign::Ask);
            }
            Kind::Dragon | Kind::Griffin => {
                let from = w.place + 14.0;
                if let Some(m) = w.monster(id) {
                    m.b.put(vec2(from, y + 9.0));
                    m.b.tell(Deed::Fly { to: vec2(to + 1.0, y), pace: 11.0 });
                }
            }
            Kind::Worm => {
                w.stamp(to + 1.6, 4.0);
                w.quake(1.0);
            }
            _ => w.go(id, to, 6.5),
        }
    });
    t.s.then(move |w, c| {
        // The ground trembles under its steps.
        if w.audio.kick {
            w.quake(0.25);
        }
        let d = (w.at(id).x - w.place - 2.4).abs();
        // The golem needs its time to pull itself together.
        if kind == Kind::Golem { c.since > 2.5 || w.rush && c.since > 1.0 } else { d < 1.2 || c.since > 1.7 }
    });
    if let Some(f) = friend {
        t.s.now(move |w| {
            w.join(f);
            w.arm(f, true);
            let x = w.hero.at.x - 1.6;
            w.go(f, x, 8.0);
        });
    }
    let b = if kind == Kind::Dragon { Boss::new(id).flees() } else { Boss::new(id) };
    t.s.boss(b);
    if kind == Kind::Dragon {
        t.s.now(move |w| {
            let to = w.at(id) + vec2(26.0, 16.0);
            if let Some(m) = w.monster(id) {
                m.b.tell(Deed::Fly { to, pace: 12.0 });
            }
        });
        t.s.wait(0.5);
    }
    t.loot();
    t.cheer(0.9);
}
