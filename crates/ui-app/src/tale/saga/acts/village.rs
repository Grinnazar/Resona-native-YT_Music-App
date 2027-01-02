//! In the village, and wherever people live: gifts, smiths, brawls.

use egui::vec2;

use super::Set;
use crate::tale::saga::arms::Arm;
use crate::tale::saga::fight::Fight;
use crate::tale::saga::folk::Folk;
use crate::tale::saga::land::Site;
use crate::tale::saga::person::{Act, Still};
use crate::tale::saga::poses::{Blow, Work};
use crate::tale::saga::props::homes;
use crate::tale::saga::signs::Sign;
use crate::tale::saga::world::{HERO, World};

const PEOPLE: [Folk; 7] = [Folk::Farmer, Folk::Wife, Folk::Elder, Folk::Keeper, Folk::Merchant, Folk::Woodcutter, Folk::Boy];

impl Set<'_> {
    /// Whoever sees him from afar waves at him.
    fn hails(&mut self, id: usize) {
        self.s.now(move |w| {
            w.jobs.push(Box::new(move |w: &mut World, _| {
                let d = (w.at(id).x - w.hero.at.x).abs();
                if d < 7.5 {
                    w.act(id, Act::Wave);
                }
                d < 7.5
            }));
        });
    }

    /// People who look on.
    pub fn crowd(&mut self, places: &[f32]) -> Vec<usize> {
        places
            .iter()
            .map(|off| {
                let f = self.pick(&PEOPLE);
                let id = self.person(f, *off, if *off > 0.0 { -1.0 } else { 1.0 });
                let z = -1.35 - 0.35 * self.rng.unit();
                if let Some(p) = self.w.p(id) {
                    p.z = z;
                }
                id
            })
            .collect()
    }

    pub fn all_cheer(&mut self, ids: &[usize]) {
        let ids = ids.to_vec();
        self.s.now(move |w| {
            for id in &ids {
                w.face(*id, HERO);
                w.keep(*id, Still::Cheer);
            }
        });
    }
}

/// Somebody in the village gives him the first things for his way.
pub fn gift(t: &mut Set<'_>) {
    let kind = t.rng.below(6);
    let giver = match kind {
        2 => Folk::Boy,
        4 => Folk::Merchant,
        5 => Folk::Guard,
        _ => t.pick(&[Folk::Farmer, Folk::Wife, Folk::Elder, Folk::Keeper, Folk::Farmer]),
    };
    let a = t.person(giver, if kind == 2 { 5.2 } else { 1.35 }, -1.0);
    let others = t.crowd(&[-4.4, 3.7, 5.3]);
    if kind != 1 {
        t.hails(a);
    }
    t.arrive(-0.85);
    t.watch(0.4, 6.5);
    match kind {
        // An old friend, who is afraid for him.
        0 => {
            t.s.send(a, 0.55, 4.0);
            t.s.wait(0.5);
            t.s.meet(HERO, a);
            t.s.say(a, Sign::Heart);
            t.s.wait(0.9);
            t.s.say(HERO, Sign::Mountain);
            t.s.wait(0.9);
            t.s.shout(a, Sign::Skull);
            t.s.wait(0.8);
            t.s.shout(HERO, Sign::Fist);
            t.s.wait(0.6);
        }
        // Everybody laughs at him, only a boy believes in him.
        2 => {
            let (b, c) = (others[0], others[1]);
            t.s.meet(HERO, c);
            t.s.say(c, Sign::Ask);
            t.s.wait(0.6);
            t.s.say(HERO, Sign::Mountain);
            t.s.wait(0.8);
            t.s.say(c, Sign::Skull);
            t.s.keep(c, Still::Shrug);
            t.s.say(b, Sign::Dots);
            t.s.wait(0.8);
            t.s.keep(HERO, Still::Hang);
            t.s.send(a, 0.65, 5.2);
            t.s.wait(0.7);
            t.s.shout(a, Sign::Heart);
            t.s.keep(HERO, Still::Gaze);
            t.s.meet(HERO, a);
        }
        // He has one coin left.
        3 => {
            t.greet(a);
            t.s.say(a, Sign::Coin);
            t.s.wait(0.8);
            t.s.now(move |w| {
                w.keep(HERO, Still::Give);
                w.toss(HERO, a, Sign::Coin);
            });
            t.s.wait(0.7);
        }
        // Stop the thief!
        4 => {
            let thief = t.person(Folk::Thief, 8.6, -1.0);
            t.s.now(move |w| {
                w.shout(a, Sign::Coin);
                w.face(HERO, a);
                let x = w.place - 9.0;
                w.go(thief, x, 7.0);
            });
            t.s.then(move |w, c| {
                let d = w.at(thief).x - w.hero.at.x;
                if d < 2.6 && !w.hero.busy() {
                    w.hero.facing = 1.0;
                    w.act(HERO, Act::Strike(Blow::Kick));
                }
                w.hero.landed() || c.since > 2.5
            });
            t.s.now(move |w| {
                w.hurt(thief, vec2(1.0, 0.2));
                w.act(thief, Act::Fling { by: 4.6, up: 4.4 });
                w.toss(thief, a, Sign::Coin);
                w.quake(0.4);
            });
            t.s.wait(0.9);
            t.s.now(move |w| {
                w.act(thief, Act::GetUp);
                w.face(a, HERO);
                w.say(a, Sign::Heart);
                w.keep(a, Still::Cheer);
            });
            t.s.wait(0.6);
            t.s.now(move |w| {
                let x = w.place + 24.0;
                w.go(thief, x, 7.5);
                w.face(HERO, a);
            });
        }
        // An old soldier wants to see what he can do.
        5 => {
            t.greet(a);
            t.s.shout(a, Sign::Fist);
            t.s.wait(0.5);
            t.s.fight(Fight::new(vec![a]).long(2.2).harmless().bare());
            t.s.meet(HERO, a);
            t.s.say(a, Sign::Star);
        }
        _ => {
            t.greet(a);
            t.s.say(a, Sign::Dots);
            t.s.wait(0.7);
        }
    }
    t.win_from(a);
    t.all_cheer(&others);
    t.cheer(0.6);
    t.s.now(move |w| w.act(a, Act::Wave));
}

/// A smith, his anvil, and something new to wear.
pub fn smith(t: &mut Set<'_>) {
    let forge = match t.scene.country.site {
        Site::Village => t.rng.below(2),
        Site::Cave | Site::Ash => 3,
        _ => 2,
    };
    let folk = match forge {
        0 => t.pick(&[Folk::Smith, Folk::Dwarf]),
        1 => t.pick(&[Folk::OldSmith, Folk::Smith]),
        _ => t.pick(&[Folk::Dwarf, Folk::Dwarf, Folk::Smith, Folk::OldSmith]),
    };
    let item = homes::forge(&t.hues, &mut t.rng, forge);
    t.put(item, 1.7, -1.25);
    let anvil = homes::anvil(&t.hues, &mut t.rng);
    t.put(anvil, 0.35, -0.12);
    let a = t.person(folk, 1.32, -1.0);
    if let Some(p) = t.w.p(a) {
        p.z = -0.22;
        p.act(Act::Work(Work::Forge));
    }
    let friend = t.mate(4.4, -1.0);
    t.arrive(-0.72);
    t.watch(0.6, 6.4);
    let deal = t.rng.below(5);
    t.s.now(move |w| w.act(a, Act::Free));
    t.greet(a);
    match deal {
        // He pays.
        0 => {
            t.s.say(a, Sign::Coin);
            t.s.wait(0.7);
            t.s.now(move |w| {
                w.keep(HERO, Still::Give);
                w.toss(HERO, a, Sign::Coin);
            });
            t.s.wait(0.75);
            t.s.now(move |w| {
                w.act(a, Act::Work(Work::Forge));
                w.act(HERO, Act::Guard);
            });
        }
        // No money: he works for it.
        1 | 2 => {
            t.s.say(a, Sign::Coin);
            t.s.wait(0.6);
            t.s.keep(HERO, Still::Shrug);
            t.s.wait(0.7);
            t.s.say(a, Sign::Hammer);
            t.s.now(move |w| w.toss(a, HERO, Sign::Hammer));
            t.s.wait(0.65);
            t.s.now(move |w| {
                w.lend(Some(Arm::SmithHammer));
                w.arm(HERO, true);
                w.act(HERO, Act::Work(Work::Forge));
            });
            t.s.wait(0.35);
            t.s.act(a, Act::Work(Work::Forge));
        }
        // The smith has a heart, or a brother who never came back.
        3 => {
            t.s.say(a, Sign::Heart);
            t.s.wait(0.8);
            t.s.now(move |w| {
                w.act(a, Act::Work(Work::Forge));
                w.keep(HERO, Still::Gaze);
            });
        }
        // First he wants to know what this one can take.
        _ => {
            t.s.shout(a, Sign::Fist);
            t.s.wait(0.5);
            t.s.fight(Fight::new(vec![a]).long(2.4).harmless().bare());
            t.s.now(move |w| {
                w.go(a, w.place + 1.32, 3.0);
                w.go(HERO, w.place - 0.72, 3.0);
                w.say(a, Sign::Star);
            });
            t.s.wait(0.7);
            t.s.meet(HERO, a);
            t.s.act(a, Act::Work(Work::Forge));
        }
    }
    // Two last blows, then it is done.
    t.s.before(0.70);
    let wins = t.wins();
    let x = t.x + 0.35;
    t.s.now(move |w| {
        let p = vec2(x, w.land.y(x) + 0.85);
        w.sparks.sparks(&mut w.rng, p, 0.4, 70, [1.0, 0.62, 0.2], vec2(0.0, 5.0), 7.0);
        w.sparks.ring(p, 0.4, 2.2, [1.0, 0.55, 0.2], 0.4);
        w.quake(0.6);
        w.lend(None);
        w.act(HERO, Act::Guard);
        w.keep(a, Still::Give);
        w.gain(p, &wins);
    });
    t.s.gained();
    t.s.now(|w| w.decide(0.35));
    t.s.decided();
    t.cheer(0.7);
    if let Some(id) = friend {
        t.joins(id);
    }
    t.s.act(a, Act::Work(Work::Forge));
}

/// Fists fly, and everybody has a good time.
pub fn brawl(t: &mut Set<'_>) {
    let item = homes::house(&t.hues, &mut t.rng, 3);
    t.put(item, 3.0, -3.0);
    let keeper = t.person(Folk::Keeper, 5.6, -1.0);
    let foes: Vec<usize> = (0..3).map(|i| {
        let f = [Folk::Woodcutter, Folk::Miner, Folk::Farmer, Folk::Smith][(i + t.rng.below(2)) % 4];
        t.person(f, 1.7 + 1.3 * i as f32, -1.0)
    }).collect();
    let crowd = t.crowd(&[-5.6, -4.5]);
    let first = foes[0];
    t.arrive(-1.0);
    t.watch(0.6, 6.8);
    t.s.meet(HERO, first);
    t.s.shout(first, Sign::Fist);
    t.s.wait(0.55);
    t.s.shout(HERO, Sign::Skull);
    t.s.wait(0.45);
    t.all_cheer(&crowd);
    t.s.fight(Fight::new(foes).bare());
    t.s.now(move |w| {
        w.go(keeper, w.hero.at.x + 1.6, 4.0);
        w.say(keeper, Sign::Star);
    });
    t.s.wait(0.8);
    t.s.meet(HERO, keeper);
    t.win_from(keeper);
    t.cheer(0.5);
}

/// Bandits in the village.
pub fn raid(t: &mut Set<'_>) {
    let n = if t.scene.boss { 6 } else { 4 };
    let mut foes: Vec<usize> = (0..n).map(|i| t.person(Folk::Bandit, 8.4 + 1.25 * i as f32, -1.0)).collect();
    if t.scene.boss {
        foes.push(t.person(Folk::Chief, 17.0, -1.0));
    }
    let people = t.crowd(&[1.0, 2.1, 3.4]);
    let who = people[0];
    let run = people.clone();
    t.s.now(move |w| {
        // They run for their lives, past him.
        w.jobs.push(Box::new(move |w: &mut World, _| {
            if w.hero.at.x < w.place - 9.0 {
                return false;
            }
            for (i, id) in run.iter().enumerate() {
                let x = w.place - 6.4 - 1.1 * i as f32;
                w.go(*id, x, 5.8);
                w.shout(*id, if i == 0 { Sign::Shout } else { Sign::Skull });
            }
            true
        }));
    });
    t.arrive(-1.6);
    t.watch(0.4, 7.4);
    let come = foes.clone();
    t.s.now(move |w| {
        for (i, id) in come.iter().enumerate() {
            w.arm(*id, true);
            let x = w.place + 1.4 + 1.2 * i as f32;
            w.go(*id, x, 6.6);
        }
        w.arm(HERO, true);
        w.act(HERO, Act::Guard);
    });
    t.s.wait(0.75);
    t.s.fight(Fight::new(foes));
    t.all_cheer(&people);
    t.s.now(move |w| {
        let x = w.hero.at.x - 1.5;
        w.go(who, x, 5.5);
    });
    t.s.wait(0.9);
    t.s.meet(HERO, who);
    t.win_from(who);
    t.cheer(0.5);
}

/// A house grows out of the ground, one part with every few blows.
pub fn build(t: &mut Set<'_>) {
    let steps: Vec<usize> = (0..4).map(|i| {
        let item = homes::house(&t.hues, &mut t.rng, i);
        let id = t.thing(item, 1.6, -1.6);
        if let Some(h) = t.w.moving(id) {
            h.wait = i > 0;
        }
        id
    }).collect();
    let a = t.person(t.scene_folk(), -0.1, -1.0);
    if let Some(p) = t.w.p(a) {
        p.z = -0.9;
    }
    let friend = t.mate(-4.0, 1.0);
    t.arrive(-1.7);
    t.watch(0.7, 7.2);
    t.greet(a);
    t.s.say(a, Sign::House);
    t.s.wait(0.6);
    t.s.now(move |w| {
        w.lend(Some(Arm::SmithHammer));
        w.arm(HERO, true);
        w.go(HERO, w.place + 0.6, 4.0);
        w.go(a, w.place + 3.6, 4.0);
    });
    t.s.wait(0.9);
    t.s.now(move |w| {
        w.hero.facing = 1.0;
        w.act(HERO, Act::Work(Work::Build));
        if let Some(p) = w.p(a) {
            p.facing = -1.0;
            p.act(Act::Work(Work::Build));
        }
    });
    for i in 1..4 {
        let (old, new) = (steps[i - 1], steps[i]);
        t.s.before(3.6 - 1.15 * i as f32);
        t.s.kick(0.3);
        t.s.now(move |w| {
            if let Some(h) = w.moving(old) {
                h.gone = true;
            }
            if let Some(h) = w.moving(new) {
                h.wait = false;
                h.up = true;
                h.fold.x = 0.72;
                h.fold.v = 4.0;
            }
            for off in [-1.8, 0.4, 2.2] {
                let x = w.place + 1.6 + off;
                w.stamp(x, 0.9);
            }
            w.quake(0.35);
        });
    }
    t.s.now(move |w| {
        w.lend(None);
        w.act(a, Act::Free);
        w.act(HERO, Act::Free);
        w.go(a, w.hero.at.x + 1.6, 3.4);
        w.decide(0.3);
    });
    t.s.wait(0.6);
    t.s.meet(HERO, a);
    t.win_from(a);
    t.cheer(0.5);
    if let Some(id) = friend {
        t.joins(id);
    }
}

impl Set<'_> {
    fn scene_folk(&self) -> Folk {
        [Folk::Farmer, Folk::Woodcutter, Folk::Keeper][(self.scene.seed * 3.0) as usize % 3]
    }
}
