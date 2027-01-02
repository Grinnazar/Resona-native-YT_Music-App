//! On the way: work, rest, strangers, bridges.

use std::sync::Arc;

use egui::{Vec2, vec2};

use super::Set;
use crate::progress_bar::scene::rng::{Rng, lerp, smoothstep};
use crate::tale::saga::air::{Hue, Hues, Weather};
use crate::tale::saga::arms::Arm;
use crate::tale::saga::beasts::{Deed, Kind};
use crate::tale::saga::fight::Fight;
use crate::tale::saga::folk::Folk;
use crate::tale::saga::land::{Deck, paint};
use crate::tale::saga::paper::{Desk, Stuff, hang};
use crate::tale::saga::person::{Act, Still};
use crate::tale::saga::poses::{Blow, Work};
use crate::tale::saga::props::{Item, homes, wilds};
use crate::tale::saga::signs::Sign;
use crate::tale::saga::sparks::Missile;
use crate::tale::saga::world::{Aim, HERO, USUAL, World};

/// A tree falls in the beat.
pub fn chop(t: &mut Set<'_>) {
    let [stump, tree] = homes::timber(&t.hues, &mut t.rng);
    t.put(stump, 0.55, -0.22);
    let tree = t.thing(tree, 0.55, -0.22);
    if let Some(o) = t.w.moving(tree) {
        o.at.y += 0.45;
    }
    let a = t.person(Folk::Woodcutter, 1.62, -1.0);
    if let Some(p) = t.w.p(a) {
        p.act(Act::Work(Work::Chop));
    }
    let friend = t.mate(-3.8, 1.0);
    t.arrive(-0.46);
    t.watch(0.9, 7.4);
    t.s.act(a, Act::Free);
    t.greet(a);
    t.s.say(a, Sign::Tree);
    t.s.now(move |w| w.toss(a, HERO, Sign::Axe));
    t.s.wait(0.62);
    t.s.now(move |w| {
        w.lend(Some(Arm::WoodAxe));
        w.arm(HERO, true);
        w.hero.facing = 1.0;
        w.act(HERO, Act::Work(Work::Chop));
    });
    t.s.wait(0.30);
    t.s.act(a, Act::Work(Work::Chop));
    // It trembles with every blow.
    let mut lean = 0.0f32;
    t.s.then(move |w, c| {
        let hit = w.landed(HERO) || w.landed(a);
        if hit {
            lean = 0.028;
            let p = w.at(tree) + vec2(0.0, 3.4);
            let leaves = leaves(w);
            w.sparks.shreds(&mut w.rng, p, -0.1, 7, &leaves, vec2(0.0, -0.4), 2.2);
        }
        lean *= (-c.dt * 9.0).exp();
        if let Some(o) = w.moving(tree) {
            o.turn = lean * (c.since * 34.0).sin();
        }
        c.to_peak <= 1.15 || w.rush
    });
    t.s.now(move |w| {
        w.shout(a, Sign::Shout);
        w.act(HERO, Act::Guard);
        let x = w.place + 9.0;
        w.go(a, x, 7.6);
    });
    let mut v = 0.12f32;
    t.s.then(move |w, c| {
        let Some(o) = w.moving(tree) else { return true };
        v += (0.7 + 5.2 * o.turn.abs()) * c.dt;
        o.turn -= v * c.dt;
        if o.turn > -1.52 {
            return false;
        }
        o.turn = -1.52;
        let y = w.land.y(w.place + 3.0);
        let leaves = leaves(w);
        for i in 0..6 {
            let p = vec2(w.place + 1.2 + i as f32, y + 0.2);
            w.stamp(p.x, 1.4);
            w.sparks.shreds(&mut w.rng, p, 0.1, 14, &leaves, vec2(0.6, 2.0), 3.6);
        }
        w.decide(0.7);
        true
    });
    t.s.now(move |w| {
        w.lend(None);
        w.keep(HERO, Still::Cheer);
        let x = w.hero.at.x + 1.7;
        w.go(a, x, 5.5);
    });
    t.s.wait(1.0);
    t.s.meet(HERO, a);
    t.win_from(a);
    if let Some(id) = friend {
        t.joins(id);
    }
}

fn leaves(w: &World) -> Vec<[f32; 3]> {
    let h = w.hues();
    [Hue::Leaf0, Hue::Leaf1, Hue::Leaf2, Hue::Pine0].map(|k| crate::tale::saga::land::color(&h, k)).to_vec()
}

/// A fire in the night, something to eat, and time for a story.
pub fn camp(t: &mut Set<'_>) {
    let fire = homes::campfire(&t.hues, &mut t.rng);
    let fire = t.thing(fire, 0.35, -0.30);
    if let Some(o) = t.w.moving(fire) {
        o.wait = true;
    }
    let tent = homes::tent(&t.hues, &mut t.rng);
    t.put(tent, -4.2, -2.2);
    let lonely = t.w.friends().is_empty();
    let guest = t.mate(10.5, -1.0).or_else(|| {
        (lonely && t.rng.chance(0.65)).then(|| {
            let f = t.pick(&[Folk::Bard, Folk::Bard, Folk::Hermit, Folk::Monk, Folk::Merchant]);
            t.person(f, 10.5, -1.0)
        })
    });
    let comes = t.comes.is_some();
    t.arrive(-0.75);
    t.watch(0.35, 5.9);
    t.s.now(|w| {
        w.keep(HERO, Still::Kneel);
        for (i, id) in w.friends().into_iter().enumerate() {
            let x = w.place + 1.6 + 1.0 * i as f32;
            w.leave(id);
            w.go(id, x, 3.4);
            w.jobs.push(Box::new(move |w: &mut World, _| {
                let there = (w.at(id).x - x).abs() < 0.3;
                if there {
                    w.face(id, HERO);
                    w.keep(id, Still::Rest);
                }
                there
            }));
        }
    });
    t.s.wait(0.5);
    for _ in 0..2 {
        t.s.kick(0.6);
        t.s.now(|w| {
            let p = vec2(w.place + 0.3, w.land.y(w.place) + 0.2);
            w.sparks.sparks(&mut w.rng, p, 0.2, 16, [1.0, 0.7, 0.3], vec2(0.0, 1.4), 2.6);
        });
        t.s.wait(0.2);
    }
    t.s.now(move |w| {
        if let Some(o) = w.moving(fire) {
            o.wait = false;
        }
        w.air.flare = 0.5;
        let p = vec2(w.place + 0.35, w.land.y(w.place) + 0.3);
        w.sparks.sparks(&mut w.rng, p, 0.2, 40, [1.0, 0.6, 0.2], vec2(0.0, 3.0), 3.0);
    });
    t.s.wait(0.5);
    t.s.keep(HERO, Still::Rest);
    t.s.wait(0.7);
    if let Some(id) = guest {
        t.s.now(move |w| {
            w.say(HERO, Sign::Ask);
            let x = w.place + 1.55;
            w.go(id, x, 4.6);
        });
        t.s.then(move |w, c| (w.at(id).x - w.place - 1.55).abs() < 0.25 || c.since > 2.6 || w.rush);
        t.s.now(move |w| {
            w.face(id, HERO);
            w.act(id, Act::Wave);
            w.say(id, Sign::Meat);
        });
        t.s.wait(0.6);
        t.s.now(move |w| w.toss(id, HERO, Sign::Meat));
        t.s.wait(0.6);
    }
    t.s.now(|w| {
        w.lend(Some(Arm::Meat));
        w.act(HERO, Act::Eat);
    });
    if let Some(id) = guest {
        t.s.now(move |w| {
            let bard = w.cast.iter().any(|a| a.id == id && a.folk == Folk::Bard);
            if bard {
                w.act(id, Act::Work(Work::Strum));
                w.jobs.push(Box::new(move |w: &mut World, c| {
                    if w.audio.snare && w.rng.chance(0.4) {
                        w.say(id, Sign::Note);
                    }
                    let _ = c;
                    w.decided
                }));
            } else {
                w.keep(id, Still::Rest);
            }
        });
    }
    t.s.wait(2.4);
    t.s.before(1.7);
    let wins = t.wins();
    t.s.now(move |w| {
        w.lend(None);
        w.keep(HERO, Still::Rest);
        w.say(HERO, Sign::Mountain);
    });
    t.s.before(0.72);
    t.s.now(move |w| {
        // Something warm from whoever sits there, or made by himself.
        let from = match guest.and_then(|g| w.p(g)) {
            Some(p) => p.hand(),
            None => vec2(w.place + 0.35, w.land.y(w.place) + 0.9),
        };
        if let Some(g) = guest {
            w.keep(g, Still::Give);
        }
        w.act(HERO, Act::Guard);
        w.gain(from, &wins);
    });
    t.s.gained();
    t.s.now(|w| {
        // Every fire dreams of being larger.
        w.air.flare = 0.6;
        let p = vec2(w.place + 0.35, w.land.y(w.place) + 0.5);
        w.sparks.sparks(&mut w.rng, p, 0.2, 60, [1.0, 0.6, 0.2], vec2(0.0, 5.0), 4.0);
    });
    // He practises until the sun comes up.
    t.s.now(|w| {
        w.decided = true;
        w.arm(HERO, true);
        let now = w.air.goal();
        w.weather(Weather { night: 0.0, ..now }, w.fall_now());
    });
    let mut blow = Blow::Over;
    t.s.then(move |w, c| {
        if c.since > 3.2 || c.left < 2.0 || w.rush {
            return !w.hero.busy();
        }
        if !w.hero.busy() && (w.audio.kick || w.audio.snare) {
            blow = crate::tale::saga::fight::blow_of(w, HERO, blow);
            w.hero.act(Act::Strike(blow));
            if w.rng.chance(0.3) {
                w.hero.facing = -w.hero.facing;
            }
        }
        false
    });
    t.s.now(move |w| {
        w.hero.facing = 1.0;
        for id in w.cast.iter().filter(|a| matches!(a.p.doing(), Act::Keep(Still::Rest))).map(|a| a.id).collect::<Vec<_>>() {
            w.act(id, Act::Free);
        }
    });
    if let (Some(id), true) = (guest, comes) {
        t.joins(id);
    } else if let Some(id) = guest {
        t.s.act(id, Act::Wave);
    }
    t.s.now(|w| {
        // Whoever came with him goes on with him.
        let with: Vec<usize> = w.cast.iter().filter(|a| a.mate).map(|a| a.id).collect();
        for id in with {
            w.join(id);
        }
    });
}

/// Somebody who lives alone and knows more than others.
pub fn hermit(t: &mut Set<'_>) {
    let kind = t.rng.below(3);
    let folk = [Folk::Witch, Folk::Hermit, Folk::Monk][kind];
    let a = t.person(folk, 1.75, -1.0);
    let friend = t.mate(-4.4, 1.0);
    if kind != 2 {
        let hut = homes::hut(&t.hues, &mut t.rng);
        t.put(hut, 4.3, -3.1);
    }
    match kind {
        0 => {
            // A brew that changes whoever drinks it.
            let pot = homes::cauldron(&t.hues, &mut t.rng);
            let pot = t.thing(pot, 0.55, -0.24);
            t.arrive(-0.85);
            t.watch(0.5, 6.4);
            t.greet(a);
            t.s.say(a, Sign::Skull);
            t.s.wait(0.5);
            for s in [Sign::Claw, Sign::Heart, Sign::Flame] {
                t.s.kick(0.5);
                t.s.now(move |w| {
                    w.arm(a, true);
                    w.act(a, Act::Strike(Blow::Throw));
                    w.toss(a, pot, s);
                    let gem = w.p(a).map_or([0.5, 1.0, 0.4], |p| p.dress.dyes.gem);
                    let p = w.at(pot) + vec2(0.0, 1.15);
                    w.sparks.sparks(&mut w.rng, p, 0.2, 24, gem, vec2(0.0, 3.2), 3.2);
                    w.sparks.ring(p, 0.2, 1.1, gem, 0.3);
                });
                t.s.wait(0.36);
            }
            t.s.before(0.70);
            let wins = t.wins();
            t.s.now(move |w| {
                let gem = w.p(a).map_or([0.5, 1.0, 0.4], |p| p.dress.dyes.gem);
                let p = w.at(pot) + vec2(0.0, 1.15);
                w.sparks.sparks(&mut w.rng, p, 0.3, 90, gem, vec2(0.0, 6.0), 7.0);
                w.sparks.ring(p, 0.3, 3.4, gem, 0.5);
                w.quake(0.7);
                w.air.flare = 0.6;
                w.keep(a, Still::Lift);
                w.act(HERO, Act::Guard);
                w.gain(p, &wins);
            });
            t.s.gained();
            t.s.now(|w| w.decide(0.4));
        }
        1 => {
            // Light from the sky into his weapon.
            t.arrive(-0.9);
            t.watch(0.5, 7.2);
            t.greet(a);
            t.s.say(a, Sign::Dots);
            t.s.wait(0.6);
            t.s.now(move |w| {
                w.arm(a, true);
                w.keep(a, Still::Lift);
                w.arm(HERO, true);
                w.keep(HERO, Still::Kneel);
                w.weather_dark(0.8);
            });
            storm_until(t, a, 0.62);
            let wins = t.wins();
            t.s.now(move |w| {
                w.keep(HERO, Still::Cheer);
                let p = w.hero.at + vec2(0.0, 7.0);
                w.gain(p, &wins);
            });
            t.s.gained();
            t.s.now(|w| {
                let (tip, gem) = (w.hero.tip(), w.gem());
                w.throw_at(Missile::Storm, tip + vec2(0.0, 8.0), tip, HERO, usize::MAX);
                w.sparks.ring(tip, 0.3, 3.2, gem, 0.5);
                w.decide(0.9);
            });
            t.s.wait(0.5);
        }
        _ => {
            // The master does not even open his eyes.
            t.arrive(-1.1);
            t.watch(0.3, 6.5);
            t.greet(a);
            t.s.say(a, Sign::Fist);
            t.s.wait(0.4);
            t.s.fight(Fight::new(vec![a]).long(3.4).harmless().bare());
            t.s.now(move |w| {
                w.face(a, HERO);
                w.face(HERO, a);
                w.say(a, Sign::Star);
            });
            t.s.wait(0.5);
            t.win_from(a);
        }
    }
    t.s.decided();
    t.cheer(0.6);
    if let Some(id) = friend {
        t.joins(id);
    }
}

/// Lightning around somebody who calls it, on every beat.
fn storm_until(t: &mut Set<'_>, who: usize, before: f32) {
    t.s.then(move |w, c| {
        if w.audio.kick || w.audio.snare {
            let x = w.at(who).x + w.rng.range(-7.0, 6.0);
            let top = vec2(x + w.rng.signed(), w.land.y(x) + 10.0);
            let low = vec2(x, w.land.y(x) + 0.3);
            let gem = w.p(who).map_or([0.7, 0.8, 1.0], |p| p.dress.dyes.gem);
            let z = w.rng.range(-4.0, -2.0);
            w.sparks.bolt(&mut w.rng, crate::tale::saga::film::v3(top.x, top.y, z), crate::tale::saga::film::v3(low.x, low.y, z), 0.08, gem);
            w.air.flare = w.air.flare.max(0.35);
            w.quake(0.15);
        }
        c.to_peak <= before || w.rush
    });
}

/// A merchant whose wagon has lost a wheel.
pub fn wagon(t: &mut Set<'_>) {
    let whole = homes::wagon(&t.hues, &mut t.rng, false);
    let broken = homes::wagon(&t.hues, &mut t.rng, true);
    let (whole, broken) = (t.thing(whole, 1.9, -0.75), t.thing(broken, 1.9, -0.75));
    if let Some(o) = t.w.moving(whole) {
        o.wait = true;
    }
    let a = t.person(Folk::Merchant, 0.1, 1.0);
    let friend = t.mate(-4.2, 1.0);
    t.arrive(-1.5);
    t.watch(0.8, 6.8);
    t.greet(a);
    t.s.shout(a, Sign::Wheel);
    t.s.wait(0.7);
    t.s.now(move |w| {
        let x = w.place + 0.72;
        w.go(HERO, x, 4.4);
        let x = w.place + 3.9;
        w.go(a, x, 5.0);
    });
    t.s.wait(0.75);
    t.s.now(move |w| {
        w.hero.facing = 1.0;
        w.keep(HERO, Still::Lift);
        w.face(a, HERO);
        w.act(a, Act::Work(Work::Build));
    });
    // It is heavy.
    t.s.then(move |w, c| {
        let beat = w.audio.pulse;
        if let Some(o) = w.moving(broken) {
            o.turn = 0.012 * (c.since * 30.0).sin() * beat + 0.05 * smoothstep(0.0, 2.0, c.since);
        }
        if w.audio.kick {
            let x = w.hero.at.x;
            w.stamp(x, 0.5);
        }
        c.to_peak <= 0.05 || w.rush
    });
    t.s.now(move |w| {
        if let Some(o) = w.moving(broken) {
            o.gone = true;
        }
        if let Some(o) = w.moving(whole) {
            (o.wait, o.up) = (false, true);
            o.fold.x = 0.80;
            o.fold.v = 3.0;
        }
        for off in [0.6, 2.0, 3.4] {
            let x = w.place + off;
            w.stamp(x, 1.2);
        }
        w.decide(0.5);
        w.act(HERO, Act::Guard);
        w.keep(a, Still::Cheer);
    });
    t.s.wait(0.6);
    t.s.now(move |w| {
        let x = w.hero.at.x + 1.6;
        w.go(a, x, 5.0);
    });
    t.s.wait(0.6);
    t.s.meet(HERO, a);
    t.win_from(a);
    t.cheer(0.4);
    if let Some(id) = friend {
        t.joins(id);
    }
}

/// Water, cut in long strips: they swing against each other.
pub fn water(rng: &mut Rng, hues: &Hues, long: f32, tone: f32) -> Item {
    let mut d = Desk::new(0.022);
    let n = (long / 0.62) as usize;
    let mut top = Vec::new();
    for i in 0..n {
        let x = -long * 0.5 + long * i as f32 / n as f32;
        let w = long / n as f32;
        let h = rng.range(0.16, 0.30);
        // Every wave leans over a little.
        for (u, v) in [(0.0, 0.0), (0.25, 0.42), (0.50, 0.86), (0.66, 1.0), (0.80, 0.72), (0.88, 0.30)] {
            top.push(vec2(x + w * u, h * v));
        }
    }
    top.push(vec2(long * 0.5, 0.0));
    top.reverse();
    let p = paint(hues, Hue::Water);
    d.lay(&hang(top.clone(), -3.2), 0.0, p.shade(tone).of(Stuff::Rough));
    let foam: Vec<Vec2> = top.iter().map(|v| vec2(v.x + 0.10, v.y * 0.55 - 0.22)).collect();
    d.lay(&hang(foam, -3.2), 0.07, p.shade(tone - 0.10).of(Stuff::Card));
    Item::new(d, long * 0.5).bend(0.0).hop(0.0).sink(0.0)
}

/// The rock on the far side of a gorge, one sheet lower and closer than the other: one looks down into it.
fn canyon(t: &mut Set<'_>, half: f32, y: f32) {
    for k in 0..5 {
        let (f, wide) = (k as f32, half + 4.4 - 0.7 * k as f32);
        let mut d = Desk::new(0.03);
        let n = 17;
        let crest: Vec<Vec2> = (0..=n)
            .map(|i| {
                let x = lerp(wide, -wide, i as f32 / n as f32);
                // Higher at both sides, broken in the middle.
                let side = (x / wide).powi(2);
                vec2(x + 0.18 * t.rng.signed(), 0.9 * side + if i % 2 == 0 { t.rng.range(0.15, 0.75) } else { t.rng.range(-0.5, 0.0) })
            })
            .collect();
        let hue = [Hue::Hill0, Hue::Hill1, Hue::Hill2, Hue::Earth1, Hue::Earth2][k];
        d.lay(&hang(crest.clone(), -11.0), 0.0, paint(&t.hues, hue).shade(-0.04 * f).of(Stuff::Crumpled));
        let low: Vec<Vec2> = crest.iter().enumerate().map(|(i, p)| vec2(p.x * 0.96, p.y - 0.75 - 0.35 * (i % 3) as f32)).collect();
        d.lay(&hang(low, -11.0), 0.10, paint(&t.hues, hue).shade(-0.12 - 0.04 * f).of(Stuff::Crumpled));
        t.w.land.fix_at(Arc::new(Item::new(d, wide).bend(0.0).hop(0.0).sink(0.0)), t.x, y - 0.1 - 0.85 * f, -7.0 + 1.25 * f, 1.0);
    }
}

/// Everything about a gorge: cuts it into the road and puts a bridge over it. The hero comes from the
/// left; `half` is half its width.
fn gorge(t: &mut Set<'_>, half: f32, deep: f32, sag: f32) -> f32 {
    let x = t.x;
    t.w.land.jump(x - half, -deep);
    t.w.land.jump(x + half, deep);
    t.w.land.sweep(x - half - 0.8, x + half + 0.8);
    let long = super::room(t.scene.event).long;
    t.w.land.site(&mut t.w.rng, long, true);
    let y = [t.w.land.ground(x - half - 1.2), t.w.land.ground(x + half + 1.2)];
    t.w.land.decks.push(Deck { from: x - half - 0.65, to: x + half + 0.15, y, sag, broken: false });
    // Something falls down there.
    canyon(t, half, y[0]);
    let fall = wilds::waterfall(&t.hues, &mut t.rng);
    t.w.land.fix_at(Arc::new(fall), x + 0.4, y[0] - 11.6, -5.1, 1.12);
    for (z, tone) in [(-1.6, -0.05), (-0.7, 0.05), (0.4, 0.12)] {
        let item = water(&mut t.rng, &t.hues, half * 2.0 + 1.0, tone);
        t.w.land.fix_at(Arc::new(item.bob(0.10)), x, y[0] - 4.3 - 0.35 * z, z, 1.0);
    }
    y[0]
}

/// A bridge, and somebody or something that does not want him to reach the other side.
pub fn bridge(t: &mut Set<'_>) {
    if t.rng.chance(0.5) { guarded(t) } else { breaking(t) }
}

fn guarded(t: &mut Set<'_>) {
    let half = 4.9;
    gorge(t, half, 11.0, 0.0);
    let arch = wilds::arch(&t.hues, &mut t.rng);
    t.put(arch, 0.0, 0.0);
    let folk = t.pick(&[Folk::Guard, Folk::BoneKnight, Folk::Chief, Folk::Rival]);
    let a = t.person(folk, 1.3, -1.0);
    t.w.arm(a, true);
    t.arrive(-1.2);
    t.watch(0.0, 7.2);
    t.s.meet(HERO, a);
    t.s.shout(a, Sign::Fist);
    t.s.wait(0.6);
    t.s.say(HERO, Sign::Mountain);
    t.s.wait(0.5);
    // The others wait: this is between the two of them.
    t.s.fight(Fight::new(vec![a]).harmless().alone());
    t.s.now(move |w| {
        let side = if w.at(a).x > w.hero.at.x { 1.0 } else { -1.0 };
        w.hero.facing = side;
        w.act(HERO, Act::Strike(Blow::Kick));
    });
    t.s.wait(0.08);
    let wins = t.wins();
    t.s.now(move |w| {
        let side = w.hero.facing;
        let p = w.heart(a);
        w.hurt(a, vec2(side, 0.3));
        w.gain(p, &wins);
        if let Some(p) = w.p(a) {
            p.act(Act::Fling { by: 0.0, up: 0.0 });
            p.drop = Some(vec2(side * 2.4, 5.4));
            p.z = 1.15;
        }
        w.shout(a, Sign::Shout);
        w.decide(1.0);
    });
    t.s.decided();
    t.s.gained();
    t.cheer(0.6);
}

fn breaking(t: &mut Set<'_>) {
    let half = 6.0;
    let y = gorge(t, half, 13.0, 0.75);
    let mut planks = Vec::new();
    let n = (half * 2.0) as usize + 1;
    let deck = t.w.land.decks.last().copied();
    for i in 0..n {
        let off = i as f32 - half;
        let item = wilds::plank(&t.hues, &mut t.rng);
        let id = t.thing(item, off, 0.0);
        let (a, b) = (t.w.land.y(t.x + off - 0.5), t.w.land.y(t.x + off + 0.5));
        let inside = deck.is_some_and(|d| t.x + off > d.from && t.x + off < d.to);
        let level = t.w.land.y(t.x + off);
        if let Some(o) = t.w.moving(id) {
            if inside {
                o.at.y = level;
                o.turn = (b - a).atan();
            } else {
                o.at.y = y;
            }
        }
        planks.push(id);
    }
    for off in [-half - 0.6, half + 0.7] {
        let item = wilds::posts(&t.hues, &mut t.rng);
        t.put(item, off, 0.0);
    }
    let chest = homes::chest(&t.hues, &mut t.rng);
    let cx = t.x + half + 4.2;
    let chest = t.w.machine(chest, cx, -0.45);
    t.arrive(-half - 1.6);
    t.watch(0.6, 7.9);
    t.s.shout(HERO, Sign::Ask);
    // Over it as fast as he can; it holds just long enough.
    t.s.before(half * 2.0 / 6.4 + 0.2);
    let mut next = 0;
    let mut jumped = false;
    t.s.then(move |w, c| {
        let edge = w.place + half;
        if !w.hero.busy() && !jumped {
            w.go(HERO, edge + 1.5, 6.6);
        }
        let x = w.hero.at.x;
        if !jumped && x > edge - 2.9 {
            jumped = true;
            w.shout(HERO, Sign::Shout);
            w.act(HERO, Act::Leap { to: edge + 1.5, high: 1.7 });
            // Whoever runs behind him leaps from the same board.
            w.leaps.push_back([x, edge + 1.3, 1.7]);
            w.quake(0.8);
        }
        // It falls apart behind the last one of them, a piece with every beat and a few more.
        let last = w.friends().iter().map(|id| w.at(*id).x).filter(|f| *f > x - 7.0).fold(x, f32::min);
        let safe = jumped && last > edge - 2.6;
        while next < planks.len() && (safe || w.at(planks[next]).x < last - 1.1 - if w.audio.kick { 0.0 } else { 0.9 }) {
            let id = planks[next];
            let v = vec2(w.rng.signed() * 0.8, w.rng.range(0.5, 1.8));
            let spin = w.rng.signed() * 5.0;
            if let Some(o) = w.moving(id) {
                (o.v, o.spin, o.falls) = (v, spin, true);
            }
            let p = w.at(id);
            let c = [[0.45, 0.32, 0.22], [0.6, 0.45, 0.3]];
            for d in &mut w.land.decks {
                d.broken |= p.x > d.from && p.x < d.to;
            }
            w.sparks.shreds(&mut w.rng, p, 0.1, 6, &c, v, 2.4);
            w.quake(0.12);
            next += 1;
        }
        jumped && !w.hero.busy() && last > edge - 0.2 || c.since > 5.0
    });
    t.s.now(|w| {
        w.decide(0.8);
        let x = w.hero.at.x;
        w.stamp(x, 1.6);
        // Friends who are still on the other side find another way.
        for id in w.friends() {
            let y = w.land.y(x - 0.8);
            if let Some(p) = w.p(id) {
                if p.at.x < x - 1.0 {
                    p.at = vec2(p.at.x, y);
                    p.act(Act::Leap { to: x - 1.2, high: 2.4 });
                }
            }
        }
    });
    t.s.decided();
    t.s.wait(0.4);
    let wins = t.wins();
    t.s.now(move |w| {
        let x = w.at(chest).x - 1.0;
        w.go(HERO, x, 5.0);
    });
    t.s.wait(0.65);
    open_chest(t, chest, wins);
}

/// The lid flies open, and what is in it comes to him.
pub fn open_chest(t: &mut Set<'_>, chest: usize, wins: Vec<(crate::tale::saga::folk::Slot, u8)>) {
    t.s.now(move |w| {
        w.face(HERO, chest);
        w.keep(HERO, Still::Kneel);
    });
    t.s.kick(0.6);
    t.s.now(move |w| {
        if let Some(m) = w.engine(chest) {
            if let Some(g) = m.goals.get_mut(1) {
                *g = 1.9;
            }
        }
        let p = w.at(chest) + vec2(0.0, 0.7);
        w.sparks.sparks(&mut w.rng, p, 0.3, 50, [1.0, 0.8, 0.35], vec2(0.0, 4.0), 4.0);
        w.sparks.ring(p, 0.3, 2.0, [1.0, 0.8, 0.4], 0.4);
        w.air.flare = 0.4;
        w.act(HERO, Act::Guard);
        w.gain(p, &wins);
    });
    t.s.gained();
    t.cheer(0.5);
}

/// Over the water, while somebody on the bank shoots at them.
pub fn ferry(t: &mut Set<'_>) {
    // The lake lies behind the place where the boat waits.
    let half = 11.0;
    let x = t.w.land.free() + half + 6.0;
    t.x = x;
    t.w.land.lake(x - half, x + half, 2.6);
    t.w.land.sweep(x - half - 0.6, x + half + 0.6);
    t.w.land.site(&mut t.w.rng, half * 2.0 + 12.0, false);
    let y = t.w.land.ground(x - half - 1.5) - 0.42;
    // Waves, one row in front of the other; the closest ones are the lowest and the darkest.
    for (k, (z, low, tone)) in [(-2.3, 0.0, 0.10), (-1.5, 0.06, 0.05), (-0.8, 0.12, 0.0), (0.55, 0.18, 0.04), (0.98, 0.48, -0.05), (1.40, 0.82, -0.14), (1.85, 1.20, -0.24), (2.30, 1.64, -0.35)].into_iter().enumerate() {
        let item = water(&mut t.rng, &t.hues, half * 2.0 + 0.6, tone);
        t.w.land.stand_at(Arc::new(item.bob(0.04 + 0.03 * (k % 3) as f32)), x, y - 0.10 - low, z, 1.0, k % 2 == 1, 0.0);
    }
    // Whoever is on the lake is as high as the boat.
    t.w.land.decks.push(Deck { from: x - half - 0.2, to: x + half + 0.3, y: [y + 0.05; 2], sag: 0.0, broken: false });
    let boat = homes::boat(&t.hues, &mut t.rng);
    let start = x - half + 1.9;
    let boat = t.w.thing(boat, start, 0.0);
    if let Some(o) = t.w.moving(boat) {
        o.at.y = y;
    }
    let folk = t.pick(&[Folk::Hermit, Folk::Monk, Folk::Skeleton]);
    let man = t.w.person(folk, start - 1.1, 1.0);
    let wins = t.wins();
    t.arrive(-half - 0.9);
    let mut sails = 0.0f32;
    let mut shot = 0.0f32;
    t.s.now(move |w| {
        w.place = x;
        w.say(man, Sign::Road);
        w.act(HERO, Act::Leap { to: start - 0.1, high: 1.0 });
        w.alone = true;
        if let Some(p) = w.p(man) {
            p.armed = true;
            p.z = 0.0;
        }
        // The ferryman stands in his boat, not in the water.
        w.jobs.push(Box::new(move |w: &mut World, _| {
            let at = w.at(boat);
            if let Some(p) = w.p(man) {
                p.at = at + vec2(-1.15, 0.05);
                p.drop = Some(Vec2::ZERO);
            }
            false
        }));
    });
    t.s.wait(0.5);
    t.s.now(move |w| {
        w.arm(HERO, true);
        w.act(HERO, Act::Guard);
        w.hero.facing = 1.0;
        w.cam.high = 7.4;
        for (i, id) in w.friends().into_iter().enumerate() {
            w.keep(id, Still::Rest);
            w.jobs.push(Box::new(move |w: &mut World, _| {
                let at = w.at(boat);
                if let Some(p) = w.p(id) {
                    p.at = at + vec2(-0.55 - 0.5 * i as f32, -0.15);
                    p.drop = Some(Vec2::ZERO);
                }
                w.decided
            }));
        }
    });
    t.s.then(move |w, c| {
        let end = x + half - 1.6;
        let time = (c.to_peak - 0.5).max(0.3);
        let at = w.at(boat);
        let left = end - at.x;
        // Rowed in the beat.
        let want = (left / time).clamp(2.2, 6.4) * (0.75 + 0.5 * w.audio.pulse);
        sails += (want - sails) * (1.0 - (-c.dt * 2.2).exp());
        let rock = 0.05 * (c.since * 2.1).sin() + 0.02 * w.audio.bass;
        if let Some(o) = w.moving(boat) {
            o.at.x += sails * c.dt;
            o.at.y = y + 0.06 * (c.since * 1.7).sin();
            o.turn = rock;
        }
        w.deck = Some(w.at(boat) + vec2(0.35, 0.05 + rock * 0.4));
        if w.rng.rate(14.0, c.dt) {
            let p = w.at(boat) + vec2(1.6, 0.05);
            w.sparks.shreds(&mut w.rng, p, 0.5, 2, &[[0.85, 0.93, 1.0], [0.6, 0.8, 0.95]], vec2(0.8, 1.2), 1.4);
        }
        // Arrows from the bank.
        shot -= c.dt;
        if (w.audio.kick || w.audio.snare) && shot <= 0.0 && left > 3.0 {
            shot = 0.30;
            let to = w.hero.heart();
            let from = to + vec2(9.5, w.rng.range(1.5, 5.0));
            w.throw_at(Missile::Arrow, from, to, usize::MAX, HERO);
        }
        for h in std::mem::take(&mut w.hits) {
            if h.whom == HERO && !w.hero.busy() {
                let b = [Blow::Rise, Blow::Over, Blow::Spin][w.rng.below(3)];
                w.hero.act(Act::Strike(b));
                w.clash(h.at, vec2(-1.0, 0.8), 0.9);
            }
        }
        left < 0.4 || w.rush || c.since > 16.0
    });
    t.s.now(move |w| {
        w.deck = None;
        w.decided = true;
        w.alone = false;
        let to = x + half + 1.4;
        w.act(HERO, Act::Leap { to, high: 1.5 });
        for id in w.friends() {
            if let Some(p) = w.p(id) {
                p.drop = None;
                p.act(Act::Leap { to: to - 1.2, high: 1.3 });
            }
        }
    });
    t.s.wait(0.72);
    t.s.now(move |w| {
        let at = w.hero.at.x;
        w.stamp(at, 1.5);
        w.decide(0.7);
        let from = w.heart(man);
        w.gain(from, &wins);
    });
    t.s.gained();
    t.cheer(0.5);
}

/// A horse! And a pack of wolves that wants to have it.
pub fn horse(t: &mut Set<'_>) {
    let a = t.person(Folk::Farmer, 2.6, -1.0);
    let id = t.beast(Kind::Horse, 1.0, 0.9, 1.0);
    let wins = t.wins();
    t.arrive(-0.9);
    t.watch(0.4, 6.9);
    t.s.meet(HERO, a);
    t.s.say(a, Sign::Road);
    t.s.wait(0.5);
    t.s.now(move |w| {
        w.gain(w.heart(a), &wins);
        let to = w.at(id).x;
        w.act(HERO, Act::Leap { to, high: 1.9 });
    });
    t.s.then(|w, _| !w.hero.busy());
    let mut wolves = Vec::new();
    t.s.now(move |w| {
        w.act(a, Act::Wave);
        w.cam.aim = Aim::Run;
        (w.cam.high, w.cam.chased) = (8.6, true);
        w.act(HERO, Act::Ride);
        w.arm(HERO, true);
        w.carried = true;
    });
    let mut begun = false;
    t.s.then(move |w, c| {
        let end = c.to_peak.max(3.4 - c.since);
        if !w.decided {
            (w.decided, w.ahead) = (true, [10.6 * end + 4.0, end + 0.6]);
        }
        let x = w.at(id).x;
        w.go(id, x + 14.0, 10.6);
        let seat = w.beasts.iter().find(|b| b.id == id).and_then(|b| b.b.saddle());
        if let Some((p, tilt)) = seat {
            w.hero.facing = 1.0;
            w.hero.act(Act::Ride);
            w.hero.carry(p, tilt);
            w.hero.speed = 0.0;
        }
        if !begun && c.since > 0.8 {
            begun = true;
            for i in 0..3 {
                let from = w.hero.at.x - 11.0 - 1.4 * i as f32;
                let k = w.beast(Kind::Wolf, 1.05, from, 1.0);
                if let Some(m) = w.monster(k) {
                    m.b.depth([0.55, -0.7, 0.2][i]);
                }
                wolves.push(k);
            }
        }
        for (i, k) in wolves.iter().enumerate() {
            // They come closer and closer.
            let gap = lerp(5.6, 1.7, smoothstep(5.0, 0.6, end)) + 1.5 * i as f32;
            let to = w.hero.at.x - gap;
            let far = to - w.at(*k).x;
            w.go(*k, to + 6.0, (10.6 + 1.6 * far).clamp(6.0, 15.0));
        }
        if w.audio.kick {
            let p = w.at(id).x - 0.6;
            w.stamp(p, 0.7);
        }
        end <= 0.0 || w.rush && c.since > 2.0
    });
    let kick = t.rng.unit();
    t.s.now(move |w| {
        // Hooves are weapons too.
        if let Some(m) = w.monster(id) {
            m.b.tell(if kick < 0.6 { Deed::Blow } else { Deed::Roar });
        }
        let near: Vec<usize> = w.beasts.iter().filter(|b| b.kind == Kind::Wolf && b.end.is_none()).map(|b| b.id).collect();
        for k in near {
            w.slay(k, Blow::Kick, vec2(-1.0, 0.5), None);
        }
        w.decide(0.9);
    });
    t.s.wait(0.55);
    t.s.now(move |w| {
        w.carried = false;
        let to = w.hero.at.x + 2.6;
        let y = w.land.y(w.hero.at.x);
        w.hero.air = (w.hero.at.y - y).max(0.0);
        w.hero.at.y = y;
        w.act(HERO, Act::Leap { to, high: 1.2 });
        w.guard(id);
        (w.cam.high, w.cam.chased) = (USUAL, false);
    });
    t.s.wait(0.6);
}
