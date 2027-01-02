//! Things that have to be won from the mountain itself: ore, a sword in a stone, a wall, an avalanche.

use egui::{Vec2, vec2};

use super::Set;
use crate::progress_bar::scene::rng::{Spring, ease, lerp, smoothstep};
use crate::tale::saga::air::Hue;
use crate::tale::saga::arms::{self, Arm};
use crate::tale::saga::beasts::{Deed, Kind};
use crate::tale::saga::fight::blow_of;
use crate::tale::saga::film::v3;
use crate::tale::saga::folk::Folk;
use crate::tale::saga::land::color;
use crate::tale::saga::paper::{Desk, lay};
use crate::tale::saga::person::{Act, Still};
use crate::tale::saga::poses::{Blow, Work};
use crate::tale::saga::props::{Item, heights, homes, wilds};
use crate::tale::saga::signs::Sign;
use crate::tale::saga::sparks::Missile;
use crate::tale::saga::world::{Aim, HERO, USUAL, World};

/// A weapon that waits in a stone for the right one.
pub fn blade(t: &mut Set<'_>) {
    let stone = heights::stone(&t.hues, &mut t.rng);
    t.put(stone, 0.62, 0.0);
    // The weapon he will have.
    let mut gear = t.w.gear;
    for (s, l) in &t.scene.wins {
        *gear.slot(*s) = *l;
    }
    gear.weapon = gear.weapon.max(2);
    let dress = t.w.who.dress(&gear);
    let mut d = Desk::new(0.015);
    if let Some(c) = arms::cut(dress.weapon, &dress.dyes, dress.motif, dress.seed) {
        // The grip of a blade looks up. Everything with a head stands on its shaft, so that one sees what it is.
        let down = matches!(dress.weapon, Arm::Sword(_) | Arm::Great(_) | Arm::Dagger(_));
        let low = c.model.corners.iter().map(|c| c.at[1]).fold(f32::MAX, f32::min);
        let place = if down { lay(0.0, 0.62 + c.reach * 0.62).turn(std::f32::consts::PI) } else { lay(0.0, 0.46 - low).turn(-0.10) };
        d.on(place, |d| {
            d.glue(&c.model, lay(0.0, 0.0));
        });
    }
    let gem = dress.dyes.gem;
    let sword = t.thing(Item::new(d, 0.5).bend(0.0).sink(0.0).lamp(0.0, 1.3, 4.5, gem.map(|c| c * 2.0)), 0.62, 0.0);
    if let Some(o) = t.w.moving(sword) {
        o.dear = true;
    }
    for off in [-4.0, 4.4] {
        let item = heights::remains(&t.hues, &mut t.rng);
        t.put_flat(item, off, -2.0, 0.9, off > 0.0);
    }
    let friend = t.mate(-4.6, 1.0);
    t.arrive(-0.30);
    t.watch(0.4, 5.8);
    t.s.say(HERO, Sign::Star);
    t.s.wait(0.6);
    t.s.now(|w| {
        w.hero.facing = 1.0;
        w.arm(HERO, false);
        w.act(HERO, Act::Ready(Blow::Rise));
    });
    // It does not want to come.
    let mut shake = 0.0f32;
    t.s.then(move |w, c| {
        if w.audio.kick || w.audio.snare {
            shake = 1.0;
            let p = w.at(sword) + vec2(0.0, 0.7);
            w.sparks.sparks(&mut w.rng, p, 0.2, 12, gem, vec2(0.0, 2.4), 2.6);
            w.sparks.ring(p, 0.2, 0.9, gem, 0.25);
            w.quake(0.16);
        }
        shake *= (-c.dt * 6.0).exp();
        if let Some(o) = w.moving(sword) {
            o.turn = 0.05 * shake * (c.since * 40.0).sin();
        }
        c.to_peak <= 0.10 || w.rush
    });
    let wins = t.wins();
    t.s.now(move |w| {
        w.strike(HERO);
        if let Some(o) = w.moving(sword) {
            o.gone = true;
        }
        for (s, l) in &wins {
            let v = w.gear.slot(*s);
            *v = (*v).max(*l);
        }
        w.dress_up();
        w.arm(HERO, true);
    });
    t.s.wait(0.12);
    t.s.now(move |w| {
        w.keep(HERO, Still::Cheer);
        let tip = w.hero.heart() + vec2(0.0, 1.4);
        for i in 0..4 {
            let x = tip.x + (i as f32 - 1.5) * 3.6;
            w.sparks.bolt(&mut w.rng, v3(x, tip.y + 9.0, -2.0), v3(x * 0.2 + tip.x * 0.8, tip.y, -0.4), 0.09, gem);
        }
        w.sparks.ring(tip, 0.3, 4.2, gem, 0.55);
        w.sparks.sparks(&mut w.rng, tip, 0.3, 80, gem, vec2(0.0, 3.0), 8.0);
        w.hero.flash = 1.0;
        w.decide(1.2);
        w.decided = true;
    });
    t.s.wait(1.2);
    if let Some(id) = friend {
        t.joins(id);
    }
}

/// Somebody froze here with everything he had on.
pub fn frozen(t: &mut Set<'_>) {
    let ice = wilds::frozen(&t.hues, &mut t.rng);
    let ice = t.thing(ice, 1.35, -0.15);
    let friend = t.mate(-4.6, 1.0);
    t.arrive(-0.6);
    t.watch(0.5, 6.0);
    t.s.say(HERO, Sign::Ask);
    t.s.wait(0.7);
    t.s.now(|w| w.arm(HERO, true));
    chip(t, ice, [[0.75, 0.92, 1.0], [0.45, 0.72, 0.95], [1.0, 1.0, 1.0]]);
    let wins = t.wins();
    t.s.now(move |w| {
        let p = w.at(ice) + vec2(0.0, 1.2);
        if let Some(o) = w.moving(ice) {
            o.gone = true;
        }
        w.sparks.shreds(&mut w.rng, p, 0.1, 90, &[[0.75, 0.92, 1.0], [0.45, 0.72, 0.95], [1.0, 1.0, 1.0]], vec2(1.5, 2.0), 6.0);
        w.sparks.ring(p, 0.2, 3.0, [0.5, 0.85, 1.0], 0.4);
        w.decide(0.9);
        w.gain(p, &wins);
        w.decided = true;
    });
    t.s.gained();
    t.cheer(0.6);
    if let Some(id) = friend {
        t.joins(id);
    }
}

/// He strikes at something in the beat until just before the big moment, then once more.
fn chip(t: &mut Set<'_>, what: usize, colors: [[f32; 3]; 3]) {
    let mut before = Blow::Over;
    let mut sway = 0.0f32;
    let mut last = false;
    t.s.then(move |w, c| {
        let beat = w.audio.kick || w.audio.snare;
        if w.hero.landed() || w.hits.iter().any(|h| h.by == HERO) {
            if w.hero.landed() && matches!(before, Blow::Cast | Blow::Shoot | Blow::Throw) {
                crate::tale::saga::fight::let_go(w, HERO, what);
            } else {
                sway = 1.0;
                let p = w.at(what) + vec2(-0.5, 1.1);
                w.sparks.shreds(&mut w.rng, p, 0.2, 14, &colors, vec2(-1.2, 1.6), 3.4);
                w.clash(p, vec2(-1.0, 0.6), 0.8);
                if last {
                    return true;
                }
            }
        }
        sway *= (-c.dt * 7.0).exp();
        if let Some(o) = w.moving(what) {
            o.turn = 0.03 * sway * (c.since * 45.0).sin();
        }
        if w.hero.busy() || last {
            return last && c.to_peak < -0.6;
        }
        w.hero.facing = 1.0;
        if c.to_peak < 0.55 || w.rush {
            // The last one.
            if !matches!(w.hero.doing(), Act::Ready(_)) {
                before = if w.who.class.casts() { Blow::Cast } else { Blow::Over };
                w.act(HERO, Act::Ready(before));
            }
            if c.to_peak < 0.10 || w.rush {
                w.strike(HERO);
                last = true;
            }
        } else if beat {
            before = blow_of(w, HERO, before);
            w.act(HERO, Act::Strike(before));
        }
        false
    });
}

/// With a pickaxe into the rock.
pub fn mine(t: &mut Set<'_>) {
    let steps: Vec<usize> = (0..4).map(|i| {
        let item = heights::ore(&t.hues, &mut t.rng, i);
        let id = t.thing(item, 0.85, -0.10);
        if let Some(o) = t.w.moving(id) {
            o.wait = i > 0;
        }
        id
    }).collect();
    let item = heights::crystals(&t.hues, &mut t.rng);
    t.put(item, 4.6, -1.8);
    let a = t.person(Folk::Miner, 2.05, -1.0);
    if let Some(p) = t.w.p(a) {
        p.act(Act::Work(Work::Mine));
    }
    let friend = t.mate(-4.4, 1.0);
    t.arrive(-0.30);
    t.watch(0.6, 6.2);
    t.s.act(a, Act::Free);
    t.greet(a);
    t.s.say(a, Sign::Pick);
    t.s.now(move |w| w.toss(a, HERO, Sign::Pick));
    t.s.wait(0.62);
    t.s.now(move |w| {
        w.lend(Some(Arm::Pick));
        w.arm(HERO, true);
        w.hero.facing = 1.0;
        w.act(HERO, Act::Work(Work::Mine));
        w.act(a, Act::Work(Work::Mine));
    });
    for i in 1..4 {
        let (old, new) = (steps[i - 1], steps[i]);
        t.s.before([2.6, 1.3, 0.06][i - 1]);
        t.s.now(move |w| {
            if let Some(o) = w.moving(old) {
                o.gone = true;
            }
            if let Some(o) = w.moving(new) {
                (o.wait, o.up) = (false, true);
                o.fold = Spring { x: 1.0, v: 0.0 };
            }
            let h = w.hues();
            let c = [color(&h, Hue::Stone), color(&h, Hue::Stone2), color(&h, Hue::Fire)];
            let p = w.at(new) + vec2(0.0, 0.7);
            w.sparks.shreds(&mut w.rng, p, 0.2, 12 + 16 * i, &c, vec2(0.0, 2.0), 3.0 + i as f32);
            w.quake(0.2 * i as f32);
        });
    }
    let wins = t.wins();
    let ore = steps[3];
    t.s.now(move |w| {
        let p = w.at(ore) + vec2(0.0, 0.7);
        let gem = w.gem();
        w.sparks.sparks(&mut w.rng, p, 0.3, 80, gem, vec2(0.0, 5.0), 6.5);
        w.sparks.ring(p, 0.3, 3.0, gem, 0.45);
        w.decide(0.8);
        w.lend(None);
        w.act(HERO, Act::Guard);
        w.keep(a, Still::Cheer);
        w.gain(p, &wins);
        w.decided = true;
    });
    t.s.gained();
    t.cheer(0.6);
    if let Some(id) = friend {
        t.joins(id);
    }
}

/// Four bowls that have to burn: he lights one with every beat.
pub fn lights(t: &mut Set<'_>) {
    const AT: [f32; 4] = [-3.6, -1.2, 1.2, 3.6];
    let mut dark = Vec::new();
    let mut lit = Vec::new();
    for off in AT {
        for burns in [false, true] {
            let mut item = heights::brazier(&t.hues, &mut t.rng);
            if !burns {
                item.fires.clear();
                item.lamp = None;
            }
            let id = t.thing(item, off, -1.0);
            if let Some(o) = t.w.moving(id) {
                o.wait = burns;
            }
            if burns { lit.push(id) } else { dark.push(id) }
        }
    }
    let chest = homes::chest(&t.hues, &mut t.rng);
    let cx = t.x + 6.0;
    let chest = t.w.machine(chest, cx, -0.4);
    let friend = t.mate(-6.4, 1.0);
    t.arrive(-5.4);
    t.watch(0.4, 7.7);
    t.s.now(|w| {
        w.weather_dark(1.0);
        w.say(HERO, Sign::Flame);
    });
    t.s.wait(0.5);
    for (i, off) in AT.into_iter().enumerate() {
        let (old, new) = (dark[i], lit[i]);
        t.s.now(move |w| {
            let x = w.place + off - 0.8;
            w.go(HERO, x, 7.4);
        });
        t.s.then(move |w, c| (w.hero.at.x - w.place - off + 0.8).abs() < 0.4 || c.since > 1.6);
        t.s.before([3.2, 2.2, 1.2, 0.12][i]);
        t.s.now(|w| {
            w.arm(HERO, true);
            w.hero.facing = 1.0;
            let b = if w.who.class.casts() { Blow::Cast } else { Blow::Rise };
            w.act(HERO, Act::Strike(b));
        });
        t.s.wait(0.10);
        t.s.now(move |w| {
            if let Some(o) = w.moving(old) {
                o.gone = true;
            }
            if let Some(o) = w.moving(new) {
                (o.wait, o.up) = (false, true);
                o.fold = Spring { x: 1.0, v: 0.0 };
            }
            let p = w.at(new) + vec2(0.0, 1.35);
            w.sparks.sparks(&mut w.rng, p, 0.2, 34, [1.0, 0.65, 0.25], vec2(0.0, 3.6), 3.6);
            w.sparks.ring(p, 0.2, 1.4, [1.0, 0.6, 0.25], 0.3);
            w.quake(0.25);
            w.air.flare = 0.35;
        });
        t.s.wait(0.16);
    }
    t.s.now(|w| {
        w.decide(0.7);
        w.weather_dark(0.35);
        w.decided = true;
        let x = w.place + 5.0;
        w.go(HERO, x, 6.0);
    });
    t.s.wait(0.55);
    let wins = t.wins();
    super::wilds::open_chest(t, chest, wins);
    if let Some(id) = friend {
        t.joins(id);
    }
}

/// Through the mountain in a cart for ore. There are no brakes.
pub fn ride(t: &mut Set<'_>) {
    let cart = heights::cart(&t.hues, &mut t.rng);
    let start = t.x + 0.4;
    let cart = t.w.machine(cart, start, 0.0);
    let wins = t.wins();
    t.arrive(-1.2);
    t.watch(0.2, 6.9);
    t.s.say(HERO, Sign::Wheel);
    t.s.wait(0.4);
    t.s.now(move |w| w.act(HERO, Act::Leap { to: start, high: 1.3 }));
    t.s.wait(0.62);
    let mut laid = start - 4.0;
    let mut v = 0.0f32;
    let (mut air, mut fall) = (0.0f32, 0.0f32);
    let mut bats: Vec<usize> = Vec::new();
    let mut since = 0.0f32;
    let rails = std::sync::Arc::new(heights::rails(&t.hues, &mut t.rng));
    t.s.now(move |w| {
        w.arm(HERO, true);
        w.act(HERO, Act::Guard);
        w.cam.aim = Aim::Run;
        w.cam.high = 7.6;
        w.stamp(start, 1.2);
    });
    let mut last = false;
    t.s.then(move |w, c| {
        if !w.decided {
            let time = c.to_peak.max(0.5) + 0.8;
            (w.decided, w.ahead) = (true, [10.9 * time, time]);
        }
        // Rails grow in front of the cart.
        while laid < w.at(cart).x + 30.0 && laid < w.land.end() - 5.0 {
            let (a, b) = (w.land.y(laid - 2.0), w.land.y(laid + 2.0));
            let rails = std::sync::Arc::clone(&rails);
            w.land.stand_at(rails, laid, (a + b) * 0.5 + 0.02, 0.0, 1.0, false, ((b - a) / 4.0).atan());
            laid += 3.9;
        }
        since += c.dt;
        ease(&mut v, 9.6 + 2.6 * w.audio.loud, 0.8, c.dt);
        let x = w.at(cart).x + v * c.dt;
        let ground = w.land.y(x) + 0.06;
        // It jumps with the drum; the last jump is the highest.
        if air <= 0.0 && since > 0.7 {
            if w.audio.kick && since > 1.2 {
                (fall, since) = (3.4, 0.0);
                w.quake(0.3);
            }
            if !last && (c.to_peak < 0.55 || w.rush) {
                (fall, last, since) = (7.4, true, 0.0);
                w.shout(HERO, Sign::Shout);
                w.keep(HERO, Still::Cheer);
                w.quake(0.6);
            }
        }
        fall -= 13.0 * c.dt;
        let before = air;
        air = (air + fall * c.dt).max(0.0);
        if before > 0.0 && air <= 0.0 {
            w.quake(if last { 0.9 } else { 0.35 });
            w.stamp(x, 1.2);
            fall = 0.0;
        }
        let tilt = w.land.tilt(x).atan() * smoothstep(0.6, 0.0, air) + 0.10 * (fall * 0.2).clamp(-1.0, 1.0) * smoothstep(0.0, 0.3, air);
        if let Some(m) = w.engine(cart) {
            m.at = vec2(x, ground + air);
            m.tilt = tilt;
            let turn = m.goals[1] - v * c.dt / 0.2;
            for g in [1, 2] {
                m.goals[g] = turn;
                m.turns[g] = Spring { x: turn, v: 0.0 };
            }
        }
        w.deck = Some(vec2(x - 0.05, ground + air + 0.38));
        if air <= 0.0 && w.rng.rate(50.0, c.dt) {
            let side = if w.rng.chance(0.5) { -0.5 } else { 0.5 };
            let p = vec2(x + side, ground);
            w.sparks.sparks(&mut w.rng, p, 0.25, 3, [1.0, 0.7, 0.3], vec2(-3.0, 1.2), 2.2);
        }
        // Bats come at him out of the dark.
        bats.retain(|b| w.alive(*b));
        if bats.len() < 2 && w.audio.snare && !last {
            let y = w.land.y(x) + w.rng.range(2.0, 3.4);
            let id = w.beast(Kind::Bat, 1.5, x + 12.0, -1.0);
            if let Some(m) = w.monster(id) {
                m.b.put(vec2(x + 12.0, y));
            }
            bats.push(id);
        }
        for id in bats.clone() {
            let to = w.hero.head() + vec2(1.2, 0.0);
            if let Some(m) = w.monster(id) {
                m.b.tell(Deed::Fly { to, pace: 5.0 });
            }
            let d = w.at(id).x - w.hero.at.x;
            if d < 2.6 && !w.hero.busy() && !last {
                let b = blow_of(w, HERO, w.last);
                let b = if matches!(b, Blow::Smash | Blow::Cast | Blow::Shoot | Blow::Ground) { Blow::Over } else { b };
                w.last = b;
                w.act(HERO, Act::Strike(b));
            }
            if d < 1.7 {
                w.slay(id, Blow::Over, vec2(-1.0, 0.8), None);
            }
        }
        last && air <= 0.0 && since > 0.3 || c.since > 26.0
    });
    t.s.now(move |w| {
        w.deck = None;
        let to = w.hero.at.x + 3.6;
        let y = w.land.y(w.hero.at.x);
        w.hero.at.y = y;
        w.act(HERO, Act::Leap { to, high: 1.6 });
        w.decide(0.8);
        let p = w.at(cart) + vec2(0.0, 0.8);
        w.gain(p, &wins);
        w.cam.high = USUAL;
    });
    // The cart rolls on for a while and stops.
    t.s.now(move |w| {
        let mut v = 6.0f32;
        w.jobs.push(Box::new(move |w: &mut World, c| {
            v -= 7.0 * c.dt;
            if let Some(m) = w.machines.iter_mut().find(|m| m.id == cart) {
                m.at.x += v.max(0.0) * c.dt;
            }
            let x = w.at(cart).x;
            let y = w.land.y(x) + 0.06;
            if let Some(m) = w.engine(cart) {
                m.at.y = y;
                m.tilt = 0.0;
            }
            v <= 0.0
        }));
    });
    t.s.gained();
    t.cheer(0.4);
}

/// Up a wall, with hands and feet.
pub fn climb(t: &mut Set<'_>) {
    let high = 7.6;
    let wall = t.x - 1.2;
    t.w.land.cliff(wall, high);
    t.w.land.sweep(wall - 2.6, wall + 1.0);
    let long = super::room(t.scene.event).long;
    t.w.land.site(&mut t.w.rng, long, false);
    let low = t.w.land.y(wall - 2.0);
    let top = t.w.land.y(wall + 1.2);
    // Its edge lies a step before the point where the ground is measured to be high.
    let edge = wall - 0.45;
    // The rock, with ledges and with what is left of those who tried it before him.
    for i in 0..2 {
        let c = &t.scene.country;
        let winter = c.site == crate::tale::saga::land::Site::Snow || c.season == crate::tale::saga::land::Season::Winter;
        let rock = wilds::crag(&t.hues, &mut t.rng, winter);
        t.w.land.fix_at(std::sync::Arc::new(rock), edge + 3.45 + 6.7 * i as f32, top - 1.15 - 9.0 * 1.15, 1.98 - 0.05 * i as f32, 1.15);
    }
    let nest = wilds::nest(&t.hues, &mut t.rng);
    t.put(nest, 3.0, -0.9);
    let mut birds = Vec::new();
    for i in 0..2 {
        let id = t.w.beast(Kind::Harpy, 1.0, edge + 3.4 + 2.2 * i as f32, -1.0);
        birds.push(id);
    }
    let wins = t.wins();
    let place = t.x;
    let off = edge - 0.42 - place;
    t.arrive(off);
    t.s.now(move |w| {
        w.walls.clear();
        w.walls.push(vec2(edge, top));
        w.cam.aim = Aim::Still(edge + 0.2);
        w.cam.high = 8.3;
        w.hero.facing = 1.0;
        w.say(HERO, Sign::Mountain);
        w.arm(HERO, false);
    });
    t.s.wait(0.35);
    t.s.now(move |w| {
        w.hero.act(Act::Climb { to: top, pace: 1.7 });
        for (i, id) in birds.iter().enumerate() {
            if let Some(m) = w.monster(*id) {
                m.b.tell(Deed::Fly { to: vec2(edge - 4.0 - 1.5 * i as f32, low + 5.0 + i as f32), pace: 7.0 });
            }
        }
    });
    let mut rock = 0.6f32;
    let mut slips = 0;
    let mut side = 1.0f32;
    t.s.then(move |w, c| {
        // As fast as the time to the big moment asks for.
        let left = top - w.hero.at.y;
        let pace = (left / (c.to_peak - 0.55).max(0.4)).clamp(0.9, 7.0);
        w.hero.climb_at(pace);
        rock -= c.dt;
        if (w.audio.kick || w.audio.snare) && rock <= 0.0 && left > 1.6 {
            rock = 0.55;
            // Stones from above. Most of them miss him.
            let x = edge - 0.35 + w.rng.range(-1.6, 0.0);
            let from = vec2(x, top + 2.5);
            let to = vec2(x + w.rng.signed() * 0.4, low);
            w.throw_at(Missile::Rock, from, to, usize::MAX, usize::MAX);
            if slips < 1 && left < 4.6 && w.rng.chance(0.5) {
                slips += 1;
                w.hero.at.y -= 0.7;
                w.hero.flash = 0.8;
                w.quake(0.6);
                w.shout(HERO, Sign::Shout);
            }
            // The birds change sides.
            side = -side;
            for (i, id) in w.beasts.iter().filter(|b| b.kind == Kind::Harpy && b.end.is_none()).map(|b| b.id).collect::<Vec<_>>().into_iter().enumerate() {
                let p = w.hero.at + vec2(-2.2 - 1.6 * i as f32 - 0.8 * side, 1.6 + 1.1 * side);
                if let Some(m) = w.monster(id) {
                    m.b.tell(Deed::Fly { to: p, pace: 6.0 });
                    m.b.face(1.0);
                }
            }
        }
        left <= 0.05 || w.rush && c.since > 1.0 || c.since > 20.0
    });
    t.s.now(move |w| {
        w.hero.at.y = top;
        w.arm(HERO, true);
        w.act(HERO, Act::Leap { to: edge + 1.7, high: 1.5 });
        w.cam.aim = Aim::Spot(edge + 2.2);
    });
    t.s.wait(0.34);
    t.s.now(move |w| {
        let near: Vec<usize> = w.beasts.iter().filter(|b| b.kind == Kind::Harpy && b.end.is_none()).map(|b| b.id).collect();
        for id in near {
            let p = w.heart(id);
            let gem = w.gem();
            w.sparks.bolt(&mut w.rng, v3(w.hero.heart().x, w.hero.heart().y, 0.2), v3(p.x, p.y, 0.1), 0.06, gem);
            w.slay(id, Blow::Thrust, vec2(-0.6, 1.0), None);
        }
        w.decide(0.9);
        w.decided = true;
    });
    t.s.then(|w, c| !w.hero.busy() || c.since > 1.0);
    t.s.now(move |w| {
        let p = vec2(place + 3.0, top + 0.8);
        w.gain(p, &wins);
    });
    t.s.gained();
    t.cheer(0.5);
}

/// Half the mountain comes after him.
pub fn slide(t: &mut Set<'_>) {
    let rocky = !matches!(t.scene.country.site, crate::tale::saga::land::Site::Snow) && t.scene.country.season != crate::tale::saga::land::Season::Winter;
    let parts = wilds::slide(&t.hues, &mut t.rng, rocky);
    let ids: Vec<usize> = parts.into_iter().map(|p| {
        let id = t.thing(p, 0.0, 0.0);
        if let Some(o) = t.w.moving(id) {
            o.wait = true;
        }
        id
    }).collect();
    let hues = t.hues;
    let dust = if rocky { [color(&hues, Hue::Stone), color(&hues, Hue::Stone2)] } else { [[0.96, 0.98, 1.0], [0.75, 0.86, 0.97]] };
    let wins = t.wins();
    let boulder = wilds::boulder(&t.hues, &mut t.rng);
    let boulder = t.thing(boulder, 60.0, -0.9);
    if let Some(o) = t.w.moving(boulder) {
        o.wait = true;
    }
    t.arrive(-1.0);
    let mut safe = 0.0f32;
    t.s.now(move |w| {
        w.shout(HERO, Sign::Shout);
        w.quake(1.0);
        (w.cam.high, w.cam.chased) = (8.4, true);
    });
    let run = ids.clone();
    let mut front = f32::MIN;
    let mut hidden = 0.0f32;
    t.s.then(move |w, c| {
        let x = w.hero.at.x;
        if front == f32::MIN {
            front = x - 11.5;
            // Behind this rock he will be safe.
            let time = c.to_peak.max(2.6);
            safe = x + time * 8.2;
            (w.decided, w.ahead) = (true, [safe - x + 3.0, time + 1.9]);
            let y = w.land.y(safe) + 1.5;
            if let Some(o) = w.moving(boulder) {
                (o.at, o.size, o.wait) = (vec2(safe, y), 1.9, false);
            }
        }
        let arrived = x > safe - 2.3;
        // It comes closer with every beat, never quite close enough.
        let gap = if arrived { -20.0 } else { lerp(4.6, 2.5, w.audio.pulse) };
        let goal = x - gap;
        let pace = if arrived { 15.0 } else { 7.0 + 3.0 * (goal - front) };
        front += pace.clamp(4.0, 16.0) * c.dt;
        for (i, id) in run.iter().enumerate() {
            let y = w.land.y(front) - 0.5;
            let wave = 0.25 * (c.since * 9.0 + i as f32 * 1.7).sin();
            if let Some(o) = w.moving(*id) {
                o.wait = false;
                o.up = true;
                o.at = vec2(front - 3.2 + 0.5 * wave, y + wave * 0.6);
                o.turn = 0.05 * wave;
            }
        }
        w.cam.shake = w.cam.shake.max(0.30 + 0.25 * w.audio.pulse);
        if w.rng.rate(40.0, c.dt) {
            let p = vec2(front + w.rng.range(-1.0, 1.6), w.land.y(front) + w.rng.range(0.2, 3.4));
            w.sparks.shreds(&mut w.rng, p, 0.4, 5, &dust, vec2(3.4, 1.6), 3.4);
        }
        if !arrived {
            if !w.hero.busy() {
                w.go(HERO, safe - 1.0, 8.4);
            }
            return false;
        }
        if hidden == 0.0 {
            w.act(HERO, Act::Leap { to: safe + 0.9, high: 2.7 });
        }
        hidden += c.dt;
        if hidden > 0.75 && !matches!(w.hero.doing(), Act::Keep(_)) && !w.hero.busy() {
            w.hero.facing = 1.0;
            w.keep(HERO, Still::Kneel);
        }
        hidden > 1.9
    });
    t.s.now(move |w| {
        for id in &ids {
            if let Some(o) = w.moving(*id) {
                o.gone = true;
            }
        }
        w.decide(0.6);
        w.cam.chased = false;
        w.act(HERO, Act::Guard);
        let p = w.at(boulder) + vec2(0.6, 1.4);
        w.gain(p, &wins);
        w.cam.high = USUAL;
    });
    t.s.gained();
    t.cheer(0.5);
}

/// A stone as large as a house rolls after him.
pub fn boulder(t: &mut Set<'_>) {
    let item = wilds::boulder(&t.hues, &mut t.rng);
    let id = t.thing(item, 0.0, 0.12);
    if let Some(o) = t.w.moving(id) {
        o.wait = true;
    }
    let hues = t.hues;
    let wins = t.wins();
    t.arrive(-1.0);
    t.s.now(move |w| {
        w.shout(HERO, Sign::Shout);
        w.quake(0.9);
        (w.cam.high, w.cam.chased) = (8.1, true);
    });
    const R: f32 = 2.1;
    let mut begun = false;
    let (mut air, mut fall) = (0.0f32, 0.0f32);
    let mut turned = false;
    t.s.then(move |w, c| {
        let x = w.hero.at.x;
        if !begun {
            begun = true;
            let time = c.to_peak.max(0.5);
            (w.decided, w.ahead) = (true, [7.6 * time, time + 0.4]);
            let from = x - 11.0;
            let y = w.land.y(from) + R + 6.0;
            air = 6.0;
            if let Some(o) = w.moving(id) {
                (o.at, o.size, o.wait, o.up) = (vec2(from, y), R, false, true);
                o.fold = Spring { x: 1.0, v: 0.0 };
            }
        }
        let at = w.at(id).x;
        let end = if w.rush { 0.0 } else { c.to_peak };
        let gap = if turned { 0.0 } else { lerp(3.9, 5.4, smoothstep(1.0, 5.0, end)) };
        let v = (6.5 + 2.6 * (x - gap - at)).clamp(3.0, 13.0);
        if air <= 0.0 && w.audio.kick {
            fall = 3.2;
            w.quake(0.35);
            w.stamp(at, 1.8);
        }
        fall -= 13.0 * c.dt;
        air = (air + fall * c.dt).max(0.0);
        if air <= 0.0 {
            fall = fall.max(0.0);
        }
        let nx = at + v * c.dt;
        let y = w.land.y(nx) + R * 0.95 + air;
        if let Some(o) = w.moving(id) {
            o.at = vec2(nx, y);
            o.turn -= v * c.dt / R;
        }
        w.cam.shake = w.cam.shake.max(0.22);
        if !turned {
            if !w.hero.busy() {
                w.go(HERO, x + 9.0, 7.6);
            }
            if end < 0.75 {
                // Enough running.
                turned = true;
                w.halt(HERO);
                w.arm(HERO, true);
                w.hero.facing = -1.0;
                let b = if w.who.class.casts() || w.hero.grip() == crate::tale::saga::poses::Grip::Bow { Blow::Ground } else { Blow::Over };
                w.act(HERO, Act::Ready(b));
            }
            return false;
        }
        if matches!(w.hero.doing(), Act::Ready(_)) && nx > x - R - 1.4 {
            w.strike(HERO);
        }
        nx > x - R - 0.75 || c.since > 30.0
    });
    t.s.now(move |w| {
        let p = w.at(id);
        if let Some(o) = w.moving(id) {
            o.gone = true;
        }
        let c = [color(&hues, Hue::Stone), color(&hues, Hue::Stone2), color(&hues, Hue::Earth1)];
        for i in 0..5 {
            let q = p + Vec2::angled(i as f32 * 1.26) * 1.1;
            w.sparks.shreds(&mut w.rng, q, 0.2, 26, &c, vec2(-2.0, 2.0), 6.0);
        }
        let gem = w.gem();
        w.sparks.ring(p, 0.3, 4.6, gem, 0.5);
        w.cam.chased = false;
        w.decide(1.2);
        w.gain(p, &wins);
        w.cam.high = USUAL;
    });
    t.s.gained();
    t.s.now(|w| w.hero.facing = 1.0);
    t.cheer(0.7);
}
