//! The top of the mountain, and what waits there. After it he only looks into the distance until the
//! song is over.

use egui::vec2;

use super::Set;
use crate::progress_bar::scene::rng::Spring;
use crate::tale::saga::arms::Arm;
use crate::tale::saga::beasts::{Deed, Kind};
use crate::tale::saga::fight::{Boss, Fight};
use crate::tale::saga::film::v3;
use crate::tale::saga::folk::Folk;
use crate::tale::saga::person::{Act, Still};
use crate::tale::saga::poses::{Blow, Work};
use crate::tale::saga::props::{heights, homes};
use crate::tale::saga::signs::Sign;
use crate::tale::saga::sparks::{Fall, Missile};
use crate::tale::saga::world::{Aim, HERO, World};

impl Set<'_> {
    /// The sun comes up behind everything.
    fn sunrise(&mut self) {
        self.s.now(|w| {
            w.weather_dark(0.0);
            w.air.flare = 0.8;
        });
    }

    /// He made it. The camera goes back so that one can see how high he is.
    fn done(&mut self) {
        self.s.now(|w| {
            w.decided = true;
            w.cam.slow = 3.0;
            w.cam.high = 10.2;
            let x = w.hero.at.x;
            w.cam.aim = Aim::Spot(x + 0.6);
        });
    }
}

/// Everything he has learned, against something that has eaten all the others.
pub fn dragon(t: &mut Set<'_>) {
    let id = t.beast(Kind::Dragon, 1.0, 4.8, -1.0);
    if let Some(m) = t.w.monster(id) {
        m.b.depth(-0.6);
        m.b.tell(Deed::Rest);
    }
    let gold = heights::hoard(&t.hues, &mut t.rng);
    t.put(gold, 8.4, -2.0);
    for off in [-7.0, -11.5] {
        let item = heights::remains(&t.hues, &mut t.rng);
        t.put_flat(item, off, -2.0, 1.0, off < -8.0);
    }
    t.arrive(-3.6);
    t.watch(0.9, 11.1);
    t.s.now(|w| {
        w.cam.slow = 0.7;
        w.arm(HERO, true);
        w.act(HERO, Act::Guard);
        w.shout(HERO, Sign::Shout);
    });
    t.s.wait(0.7);
    t.s.boss(Boss::new(id));
    t.s.now(|w| {
        w.keep(HERO, Still::Cheer);
        w.decided = true;
        for id in w.friends() {
            w.keep(id, Still::Cheer);
        }
    });
    t.s.wait(1.6);
    if t.last {
        t.sunrise();
        t.done();
    }
}

/// Somebody was here first: a knight as black as the night, or the friend who left him.
pub fn rival(t: &mut Set<'_>) {
    let seat = heights::throne(&t.hues, &mut t.rng);
    t.put(seat, 4.6, -1.5);
    for off in [-4.8, 7.4] {
        let item = heights::brazier(&t.hues, &mut t.rng);
        t.put(item, off, -1.7);
    }
    let old = t.w.cast.iter().find(|a| t.traitor && a.friend.is_some()).map(|a| a.id);
    let a = old.unwrap_or_else(|| t.person(Folk::Rival, 4.0, -1.0));
    if old.is_none() {
        t.w.keep(a, Still::Sit);
    }
    t.arrive(-1.8);
    t.watch(0.8, 7.4);
    if old.is_some() {
        // He always wanted to be the first one up here.
        t.s.now(move |w| {
            w.leave(a);
            let x = w.place + 2.0;
            w.go(a, x, 7.0);
            w.say(HERO, Sign::Heart);
        });
        t.s.wait(1.0);
        t.s.now(move |w| {
            w.face(a, HERO);
            w.arm(a, true);
            w.shout(a, Sign::Crown);
        });
    } else {
        t.s.now(move |w| {
            w.act(a, Act::Guard);
            w.arm(a, true);
            w.shout(a, Sign::Skull);
        });
    }
    t.s.now(|w| {
        w.weather_dark(0.75);
        w.arm(HERO, true);
        w.act(HERO, Act::Guard);
        // The sky takes part in it.
        w.jobs.push(Box::new(|w: &mut World, _| {
            if w.audio.kick && w.rng.chance(0.45) {
                let x = w.hero.at.x + w.rng.range(-9.0, 9.0);
                let y = w.land.y(x);
                let z = w.rng.range(-6.0, -2.4);
                w.sparks.bolt(&mut w.rng, v3(x + 1.0, y + 12.0, z), v3(x, y, z), 0.09, [0.85, 0.85, 1.0]);
                w.air.flare = w.air.flare.max(0.45);
            }
            w.decided
        }));
    });
    t.s.wait(0.7);
    t.s.fight(Fight::new(vec![a]).alone());
    t.s.now(|w| {
        w.decided = true;
        w.arm(HERO, false);
        w.keep(HERO, Still::Gaze);
    });
    t.s.wait(0.9);
    t.sunrise();
    t.cheer(1.2);
    t.done();
}

/// A door without a handle: three rings that have to find each other.
pub fn riddle(t: &mut Set<'_>) {
    let gate = heights::gate(&t.hues, &mut t.rng);
    let gx = t.x + 1.9;
    let gate = t.w.machine(gate, gx, -1.1);
    let turns = [1.9f32, -2.6, 2.2];
    if let Some(m) = t.w.engine(gate) {
        for (i, a) in turns.into_iter().enumerate() {
            m.goals[i + 1] = a;
            m.turns[i + 1] = Spring { x: a, v: 0.0 };
        }
        m.glow = 0.25;
    }
    for off in [-4.4, 6.6] {
        let item = heights::brazier(&t.hues, &mut t.rng);
        t.put(item, off, -1.7);
    }
    t.arrive(-1.3);
    t.watch(0.9, 7.6);
    t.s.now(|w| {
        w.say(HERO, Sign::Ask);
        w.keep(HERO, Still::Gaze);
    });
    t.s.wait(1.2);
    for i in 0..3 {
        let last = i == 2;
        // First the wrong way round.
        if i == 1 {
            t.s.before(4.0);
            t.s.kick(0.5);
            t.s.now(move |w| {
                push(w);
                if let Some(m) = w.engine(gate) {
                    m.goals[2] -= 1.1;
                }
                w.shout(HERO, Sign::Skull);
                w.quake(0.4);
            });
            t.s.wait(0.6);
        }
        t.s.before([5.4, 2.4, 0.16][i]);
        if !last {
            t.s.kick(0.6);
        }
        t.s.now(push);
        t.s.wait(0.10);
        t.s.now(move |w| {
            let p = w.at(gate) + vec2(0.0, 2.6);
            if let Some(m) = w.engine(gate) {
                m.goals[i + 1] = 0.0;
                m.glow = 0.4 + 0.35 * i as f32;
            }
            let gem = w.gem();
            w.sparks.ring(p, -0.8, 2.6 - 0.5 * i as f32, gem, 0.4);
            w.sparks.sparks(&mut w.rng, p, -0.7, 24, gem, vec2(0.0, 1.0), 5.0);
            w.quake(0.45);
        });
        t.s.wait(0.35);
    }
    // The light behind it was always there.
    t.s.now(move |w| {
        if let Some(m) = w.engine(gate) {
            m.glow = 2.6;
        }
        let p = w.at(gate) + vec2(0.0, 2.6);
        w.sparks.ring(p, -0.7, 6.0, [1.0, 0.85, 0.5], 0.7);
        w.sparks.sparks(&mut w.rng, p, -0.6, 120, [1.0, 0.85, 0.5], vec2(0.0, 1.0), 9.0);
        w.decide(1.2);
        w.decided = true;
        w.keep(HERO, Still::Cheer);
    });
    t.s.wait(0.9);
    t.sunrise();
    t.s.now(move |w| {
        // It opens: the rings turn on and sink into the ground, one after the other.
        w.jobs.push(Box::new(move |w: &mut World, c| {
            let light = 4.0 + 1.2 * w.audio.pulse;
            if let Some(m) = w.engine(gate) {
                m.goals[1] += 0.5 * c.dt;
                m.goals[2] -= 0.4 * c.dt;
                m.goals[3] += 0.3 * c.dt;
                m.glow = light;
            }
            false
        }));
        w.keep(HERO, Still::Gaze);
    });
    t.done();
}

fn push(w: &mut World) {
    w.hero.facing = 1.0;
    w.arm(HERO, true);
    let b = if w.who.class.casts() { Blow::Cast } else { Blow::Thrust };
    w.act(HERO, Act::Strike(b));
}

/// Gold, more than anybody can carry.
pub fn hoard(t: &mut Set<'_>) {
    let gold = heights::hoard(&t.hues, &mut t.rng);
    t.put(gold, 2.4, -1.0);
    let happy = t.rng.chance(0.6);
    t.arrive(-1.2);
    t.watch(0.6, 7.1);
    t.s.shout(HERO, Sign::Shout);
    t.s.keep(HERO, Still::Gaze);
    t.s.before(0.7);
    t.s.now(|w| {
        let x = w.place + 0.5;
        w.act(HERO, Act::Leap { to: x, high: 1.5 });
    });
    t.s.before(0.0);
    t.s.now(|w| {
        let gold = [[1.0, 0.78, 0.25], [0.95, 0.62, 0.12], [1.0, 0.9, 0.5]];
        for i in 0..5 {
            let p = vec2(w.place + 0.4 + 0.8 * i as f32, w.land.y(w.place) + 0.8);
            w.sparks.shreds(&mut w.rng, p, 0.2, 34, &gold, vec2(0.0, 6.0), 6.0);
        }
        w.decide(0.9);
        w.decided = true;
        w.keep(HERO, Still::Cheer);
        // It rains gold with every beat.
        w.jobs.push(Box::new(move |w: &mut World, c| {
            if w.audio.kick {
                let p = vec2(w.place + w.rng.range(0.4, 4.0), w.land.y(w.place) + 1.4);
                w.sparks.shreds(&mut w.rng, p, 0.2, 16, &gold, vec2(0.0, 5.0), 4.0);
            }
            let _ = c;
            w.closing
        }));
    });
    t.s.wait(1.6);
    if happy {
        t.s.now(|w| w.toss_at(vec2(w.place + 2.4, w.land.y(w.place) + 1.4), HERO, Sign::Crown));
        t.s.wait(0.7);
        t.s.now(|w| {
            w.crown = true;
            w.dress_up();
            w.hero.flash = 1.0;
            w.hero.twirl();
            w.quake(0.3);
        });
        t.s.wait(0.8);
        t.s.keep(HERO, Still::Sit);
    } else {
        // And now? It cannot talk, and nobody is here to share it with.
        t.s.now(|w| {
            w.say(HERO, Sign::Coin);
            w.keep(HERO, Still::Shrug);
        });
        t.s.wait(1.3);
        t.s.now(|w| {
            w.say(HERO, Sign::Heart);
            w.keep(HERO, Still::Hang);
        });
        t.s.wait(1.4);
    }
    t.sunrise();
    t.done();
}

/// Somebody lives in the tower, and does not like it there.
pub fn princess(t: &mut Set<'_>) {
    let tower = heights::temple(&t.hues, &mut t.rng);
    t.put(tower, 5.4, -3.3);
    let cage = homes::cage(&t.hues, &mut t.rng);
    let cage = t.thing(cage, 1.7, -0.7);
    let a = t.person(Folk::Princess, 1.7, -1.0);
    if let Some(p) = t.w.p(a) {
        p.z = -0.7;
    }
    // Sometimes she did not wait for anybody.
    let strong = t.rng.chance(0.4);
    let beast = strong.then(|| t.person(Folk::Rival, 3.6, -1.0));
    if strong {
        if let Some(o) = t.w.moving(cage) {
            o.gone = true;
        }
        t.w.arm(a, true);
        if let Some(b) = beast {
            t.w.keep(b, Still::Down);
        }
        t.w.keep(a, Still::Cheer);
    } else {
        t.w.keep(a, Still::Hang);
    }
    t.arrive(-1.1);
    t.watch(0.7, 7.2);
    if strong {
        t.s.meet(HERO, a);
        t.s.shout(HERO, Sign::Shout);
        t.s.wait(0.8);
        t.s.now(move |w| {
            w.keep(a, Still::Shrug);
            w.say(a, Sign::Dots);
        });
        t.s.wait(1.2);
        t.s.now(|w| {
            w.keep(HERO, Still::Shrug);
            w.say(HERO, Sign::Mountain);
        });
        t.s.before(0.1);
        t.s.now(move |w| {
            w.keep(a, Still::Cheer);
            w.arm(HERO, true);
            w.keep(HERO, Still::Cheer);
            w.shout(a, Sign::Fist);
            let gem = w.gem();
            let p = w.hero.heart() + vec2(1.4, 0.8);
            w.sparks.ring(p, 0.2, 4.0, gem, 0.5);
            w.sparks.sparks(&mut w.rng, p, 0.2, 60, gem, vec2(0.0, 3.0), 6.0);
            w.decide(0.8);
        });
    } else {
        t.s.shout(a, Sign::Cage);
        t.s.wait(0.6);
        t.s.shout(HERO, Sign::Fist);
        t.s.before(0.62);
        t.s.now(|w| {
            w.arm(HERO, true);
            w.hero.facing = 1.0;
            w.act(HERO, Act::Ready(Blow::Kick));
        });
        t.s.before(0.08);
        t.s.now(|w| w.strike(HERO));
        t.s.wait(0.08);
        t.s.now(move |w| {
            let p = w.at(cage) + vec2(0.0, 1.2);
            if let Some(c) = w.moving(cage) {
                c.gone = true;
            }
            let c = w.colors(usize::MAX);
            w.sparks.shreds(&mut w.rng, p, 0.0, 80, &c, vec2(2.0, 2.0), 5.5);
            w.sparks.ring(p, 0.3, 3.0, [1.0, 0.9, 0.7], 0.4);
            w.decide(1.0);
            w.keep(a, Still::Cheer);
        });
    }
    t.s.wait(1.0);
    t.sunrise();
    t.s.now(move |w| {
        w.decided = true;
        let x = w.hero.at.x + 0.95;
        w.go(a, x, 3.4);
        w.arm(HERO, false);
        w.act(HERO, Act::Free);
    });
    t.s.wait(0.8);
    t.s.meet(HERO, a);
    t.s.say(a, Sign::Heart);
    t.s.wait(1.3);
    t.s.now(move |w| {
        // Both look the same way.
        for id in [HERO, a] {
            if let Some(p) = w.p(id) {
                p.facing = 1.0;
                p.look = None;
            }
            w.keep(id, Still::Gaze);
        }
    });
    t.done();
}

/// An empty chair. Some sit down on it, others know better.
pub fn throne(t: &mut Set<'_>) {
    let seat = heights::throne(&t.hues, &mut t.rng);
    let seat = t.thing(seat, 1.8, -0.55);
    for off in [-4.6, 6.0] {
        let item = heights::brazier(&t.hues, &mut t.rng);
        t.put(item, off, -1.7);
    }
    let takes = t.rng.chance(0.5);
    t.arrive(-0.4);
    t.watch(0.7, 6.9);
    t.s.say(HERO, Sign::Crown);
    t.s.keep(HERO, Still::Gaze);
    t.s.wait(0.9);
    if takes {
        t.s.before(0.9);
        t.s.now(|w| {
            let x = w.place + 1.85;
            w.act(HERO, Act::Leap { to: x, high: 1.1 });
        });
        t.s.before(0.05);
        t.s.now(|w| {
            w.hero.facing = -1.0;
            w.hero.z = 0.24;
            w.keep(HERO, Still::Sit);
            w.deck = Some(vec2(w.place + 1.80, w.land.y(w.place) + 0.36));
            w.crown = true;
            w.dress_up();
            w.hero.flash = 1.0;
            let p = w.hero.heart();
            let gem = w.gem();
            w.sparks.ring(p, 0.3, 4.4, gem, 0.6);
            w.decide(1.1);
            for id in w.friends() {
                w.keep(id, Still::Kneel);
            }
        });
    } else {
        // Nobody should have this.
        t.s.now(|w| {
            w.shout(HERO, Sign::Skull);
            w.arm(HERO, true);
        });
        t.s.before(0.45);
        t.s.now(|w| {
            w.hero.facing = 1.0;
            w.act(HERO, Act::Ready(Blow::Over));
        });
        t.s.before(0.09);
        t.s.now(|w| w.strike(HERO));
        t.s.wait(0.09);
        t.s.now(move |w| {
            let p = w.at(seat) + vec2(0.0, 1.4);
            if let Some(o) = w.moving(seat) {
                o.gone = true;
            }
            let c = w.colors(usize::MAX);
            w.sparks.shreds(&mut w.rng, p, 0.2, 110, &c, vec2(2.6, 2.0), 7.0);
            w.sparks.ring(p, 0.2, 4.0, [1.0, 0.85, 0.6], 0.5);
            w.decide(1.2);
        });
        t.s.wait(0.6);
        t.cheer(1.2);
    }
    t.s.now(|w| w.decided = true);
    t.s.wait(1.2);
    t.sunrise();
    t.done();
}

/// A tree, a bell, and nothing else. It is enough.
pub fn peace(t: &mut Set<'_>) {
    let tree = heights::old_tree(&t.hues, &mut t.rng);
    t.put(tree, 3.4, -1.9);
    let bell = heights::bell(&t.hues, &mut t.rng);
    let bx = t.x - 0.9;
    let bell = t.w.machine(bell, bx, -1.2);
    t.arrive(-2.4);
    t.watch(0.5, 7.6);
    t.s.keep(HERO, Still::Gaze);
    t.s.say(HERO, Sign::Dots);
    t.s.wait(1.2);
    t.s.before(0.30);
    t.s.now(|w| {
        w.hero.facing = 1.0;
        w.act(HERO, Act::Strike(Blow::Punch));
    });
    t.s.wait(0.07);
    t.s.now(move |w| {
        if let Some(m) = w.engine(bell) {
            m.turns[2].v = 3.4;
        }
    });
    t.s.before(0.0);
    t.s.now(move |w| {
        ring(w, bell, 1.0);
        w.decide(0.7);
        w.decided = true;
        w.weather_dark(0.0);
        // From now on the drum rings it.
        w.jobs.push(Box::new(move |w: &mut World, c| {
            if w.audio.kick && c.since > 0.0 {
                ring(w, bell, 0.35 * w.audio.bass);
            }
            w.closing
        }));
        let now = w.air.goal();
        w.weather(now, Fall::Petals);
    });
    t.s.wait(1.6);
    t.s.now(|w| {
        let x = w.place + 2.3;
        w.go(HERO, x, 2.6);
        w.arm(HERO, false);
    });
    t.s.wait(2.0);
    t.s.now(|w| {
        w.halt(HERO);
        w.keep(HERO, Still::Rest);
        w.say(HERO, Sign::Heart);
        for (i, id) in w.friends().into_iter().enumerate() {
            let x = w.hero.at.x - 1.1 - 0.9 * i as f32;
            if let Some(p) = w.p(id) {
                p.at.x = p.at.x.max(x - 3.0);
            }
            w.keep(id, Still::Rest);
        }
    });
    t.sunrise();
    t.done();
}

fn ring(w: &mut World, bell: usize, k: f32) {
    let p = w.at(bell) + vec2(0.0, 2.6);
    if let Some(m) = w.engine(bell) {
        m.turns[1].v += 2.4 * k;
        m.turns[2].v -= 1.0 * k;
    }
    for i in 0..3 {
        w.sparks.ring(p, -0.6, (2.2 + 2.0 * i as f32) * k.max(0.3), [1.0, 0.85, 0.6].map(|c| c * k * (1.0 - 0.25 * i as f32)), 0.5 + 0.2 * i as f32);
    }
    w.quake(0.3 * k);
}

/// There is nothing. Somebody else was here long ago.
pub fn nothing(t: &mut Set<'_>) {
    let item = heights::remains(&t.hues, &mut t.rng);
    t.put(item, 2.0, -1.2);
    let glad = t.rng.chance(0.6);
    t.arrive(-0.6);
    t.watch(0.4, 6.5);
    t.s.keep(HERO, Still::Gaze);
    t.s.shout(HERO, Sign::Ask);
    t.s.wait(1.0);
    t.s.now(|w| {
        w.act(HERO, Act::Free);
        w.hero.facing = -1.0;
    });
    t.s.wait(0.6);
    t.s.now(|w| w.hero.facing = 1.0);
    t.s.wait(0.5);
    t.s.before(0.05);
    t.s.now(|w| {
        // All this way, for this.
        w.act(HERO, Act::Drop);
        w.decide(0.8);
        w.quake(0.5);
        w.say(HERO, Sign::Skull);
    });
    t.s.wait(1.9);
    t.s.act(HERO, Act::GetUp);
    t.s.wait(0.9);
    t.sunrise();
    t.s.keep(HERO, Still::Shrug);
    t.s.wait(1.0);
    if glad {
        t.s.now(|w| {
            w.say(HERO, Sign::Mountain);
            w.keep(HERO, Still::Cheer);
        });
        t.s.wait(1.6);
    }
    t.s.now(|w| {
        w.arm(HERO, false);
        w.decided = true;
        w.keep(HERO, Still::Rest);
    });
    t.done();
}

/// Not serious: there is a stage up here, and he can play.
pub fn solo(t: &mut Set<'_>) {
    let wall = homes::amps(&t.hues, &mut t.rng);
    t.put(wall, 0.2, -2.1);
    let crowd: Vec<usize> = [-6.0, -4.6, 4.4, 5.6, 6.8].into_iter().map(|off| {
        let f = t.pick(&[Folk::Skeleton, Folk::Bandit, Folk::Dwarf, Folk::Monk, Folk::Farmer, Folk::Witch, Folk::Cultist]);
        t.person(f, off, if off > 0.0 { -1.0 } else { 1.0 })
    }).collect();
    t.arrive(0.0);
    t.watch(0.0, 7.1);
    t.s.say(HERO, Sign::Note);
    t.s.wait(0.6);
    t.s.before(0.4);
    t.s.now(|w| {
        w.lend(Some(Arm::Guitar));
        w.arm(HERO, true);
        w.hero.twirl();
    });
    t.s.before(0.0);
    t.s.now(move |w| {
        w.act(HERO, Act::Work(Work::Strum));
        w.decide(1.1);
        w.decided = true;
        w.stays = true;
        for id in crowd.iter().copied().chain(w.friends()) {
            w.face(id, HERO);
            w.act(id, Act::Bang);
        }
        w.jobs.push(Box::new(|w: &mut World, _| {
            if w.audio.kick {
                let x = w.place + w.rng.range(-8.0, 8.0);
                let y = w.land.y(x);
                let gem = w.gem();
                w.sparks.bolt(&mut w.rng, v3(x + 1.0, y + 12.0, -3.4), v3(x, y + 0.5, -2.6), 0.09, gem);
                w.air.flare = w.air.flare.max(0.4);
                for off in [-2.6, 2.8] {
                    let p = vec2(w.place + off, y + 0.2);
                    w.sparks.sparks(&mut w.rng, p, 0.2, 18, [1.0, 0.6, 0.2], vec2(0.0, 7.0), 2.0);
                }
            }
            if w.audio.snare && w.rng.chance(0.3) {
                w.say(HERO, Sign::Note);
            }
            w.closing
        }));
    });
    t.s.wait(3.0);
}

/// Not serious: forget the mountain, they get married.
pub fn wedding(t: &mut Set<'_>) {
    let arch = homes::wedding(&t.hues, &mut t.rng);
    t.put(arch, 0.7, -1.0);
    let bride = t.friend(crate::tale::saga::plan::Who::Man(Folk::Shieldmaid)).unwrap_or_else(|| t.person(Folk::Shieldmaid, 1.3, -1.0));
    let monk = t.person(Folk::Monk, 0.55, -1.0);
    if let Some(p) = t.w.p(monk) {
        p.z = -0.95;
    }
    let guests: Vec<usize> = [-5.4, -4.2, -3.1, 4.2, 5.3, 6.4].into_iter().map(|off| {
        let f = t.pick(&[Folk::Farmer, Folk::Wife, Folk::Smith, Folk::Boy, Folk::Elder, Folk::Bard, Folk::Keeper]);
        t.person(f, off, if off > 0.0 { -1.0 } else { 1.0 })
    }).collect();
    t.arrive(-0.25);
    t.watch(0.6, 6.7);
    t.s.now(move |w| {
        w.leave(bride);
        let x = w.place + 1.3;
        w.go(bride, x, 4.0);
    });
    t.s.wait(0.8);
    t.s.meet(HERO, bride);
    t.s.say(HERO, Sign::Mountain);
    t.s.wait(0.9);
    t.s.keep(HERO, Still::Shrug);
    t.s.say(bride, Sign::Heart);
    t.s.wait(0.9);
    t.s.keep(HERO, Still::Kneel);
    t.s.now(|w| w.lend(Some(Arm::Flowers)));
    t.s.say(HERO, Sign::Heart);
    t.s.before(0.0);
    t.s.now(move |w| {
        w.keep(HERO, Still::Cheer);
        w.keep(bride, Still::Cheer);
        w.arm(HERO, true);
        w.decide(0.8);
        w.decided = true;
        w.stays = true;
        for id in guests.iter().copied().chain([monk]) {
            w.keep(id, Still::Cheer);
        }
        let now = w.air.goal();
        w.weather(now, Fall::Petals);
        w.jobs.push(Box::new(|w: &mut World, _| {
            if w.audio.kick {
                let p = vec2(w.place + w.rng.range(-3.0, 4.0), w.land.y(w.place) + 3.4);
                w.sparks.shreds(&mut w.rng, p, 0.3, 16, &[[1.0, 0.45, 0.55], [1.0, 0.95, 0.9], [0.95, 0.75, 0.35]], vec2(0.0, 1.4), 3.0);
            }
            w.closing
        }));
    });
    t.sunrise();
    t.s.wait(3.0);
}

/// Not serious: the treasure is a map. To another mountain.
pub fn map(t: &mut Set<'_>) {
    let chest = homes::chest(&t.hues, &mut t.rng);
    let cx = t.x + 0.9;
    let chest = t.w.machine(chest, cx, -0.3);
    t.arrive(-0.4);
    t.watch(0.4, 5.8);
    t.s.shout(HERO, Sign::Star);
    t.s.keep(HERO, Still::Kneel);
    t.s.before(0.0);
    t.s.now(move |w| {
        if let Some(m) = w.engine(chest) {
            m.goals[1] = 1.9;
        }
        let p = w.at(chest) + vec2(0.0, 0.7);
        w.sparks.sparks(&mut w.rng, p, 0.3, 60, [1.0, 0.8, 0.35], vec2(0.0, 4.0), 5.0);
        w.sparks.ring(p, 0.3, 2.6, [1.0, 0.8, 0.4], 0.4);
        w.decide(0.8);
        w.toss_at(p, HERO, Sign::Map);
        w.act(HERO, Act::Guard);
    });
    t.s.wait(0.9);
    t.s.now(|w| {
        w.keep(HERO, Still::Gaze);
        w.speak(HERO, Sign::Mountain, true, 2.2);
    });
    t.s.wait(1.5);
    t.s.keep(HERO, Still::Hang);
    t.s.wait(1.2);
    t.s.shout(HERO, Sign::Fist);
    t.s.wait(0.6);
    t.s.now(|w| {
        // On to the next one.
        w.decided = true;
        w.cam.high = 8.1;
        w.cam.aim = Aim::Run;
        w.goes_on = true;
    });
}

/// Not serious: the dragon is one day old.
pub fn imp(t: &mut Set<'_>) {
    let gold = heights::hoard(&t.hues, &mut t.rng);
    t.put_flat(gold, 3.4, -1.2, 0.8, false);
    let id = t.beast(Kind::Imp, 1.0, 1.7, -1.0);
    t.arrive(-1.6);
    t.watch(0.3, 6.2);
    t.s.now(move |w| {
        w.weather_dark(0.6);
        w.shout(HERO, Sign::Shout);
        w.arm(HERO, true);
        w.act(HERO, Act::Guard);
        w.quake(0.5);
    });
    t.s.wait(0.9);
    t.s.now(move |w| {
        if let Some(m) = w.monster(id) {
            m.b.tell(Deed::Roar);
        }
        w.say(id, Sign::Dots);
    });
    t.s.wait(1.0);
    t.s.keep(HERO, Still::Shrug);
    t.s.say(HERO, Sign::Ask);
    t.s.before(0.1);
    t.s.now(move |w| {
        // One tiny flame.
        let p = w.at(id) + vec2(-0.3, 0.5);
        let to = w.hero.at + vec2(0.4, 0.5);
        w.throw_at(Missile::Fire, p, to, id, usize::MAX);
        w.quake(0.3);
        w.decide(0.4);
    });
    t.s.wait(0.9);
    t.s.now(move |w| {
        w.arm(HERO, false);
        w.keep(HERO, Still::Kneel);
        w.say(HERO, Sign::Heart);
        w.decided = true;
        let x = w.hero.at.x + 0.75;
        if let Some(m) = w.monster(id) {
            m.b.tell(Deed::Go { to: x, pace: 2.4 });
        }
    });
    t.s.wait(1.4);
    t.sunrise();
    t.s.now(move |w| {
        w.say(id, Sign::Heart);
        w.keep(HERO, Still::Rest);
    });
    t.done();
}
