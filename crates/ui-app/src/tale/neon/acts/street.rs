//! The street with the record shop, by night and in the morning. In the beginning it is dark; the
//! first notes run along the cable and switch the signs on, letter by letter. People walk home under
//! umbrellas that glow. In the end the lamps go out one after the other, the sun creeps down the
//! houses, and swallows sit down on the power lines.

use std::f32::consts::{FRAC_PI_2, PI};

use super::swallows::Swallows;
use super::weather::{blend, halos, hand, moths, rain, tint, Bits, Color, CYAN, GOLD, ORANGE, PINK, VIOLET};
use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep, Spring};
use crate::tale::neon::film::{Air, Block, Glow, Shot, Sky, Stuff, GROUPS, RINGS};
use crate::tale::neon::folk::{facing, light_of, thing, Cat, Crowd, Passer};
use crate::tale::neon::lamp::Lamp;
use crate::tale::neon::model::{Set, Stage, Who};
use crate::tale::neon::prints;
use crate::tale::neon::space::{v3, Eye, Place, Quat, V3};
use crate::tale::neon::{Door, World};
use crate::tale::script::Part;
use crate::tale::Tick;

/// Colours of the lamp groups: big sign, second line, shop, machines, ramen, side signs, street lamps, sky.
const LAMPS: [Color; GROUPS] = [PINK, CYAN, [1.0, 0.70, 0.62], [0.62, 0.86, 1.0], ORANGE, VIOLET, [0.62, 0.80, 1.0], [0.20, 0.24, 0.62]];
/// The order in which they come on.
const ORDER: [usize; 7] = [6, 2, 4, 3, 5, 0, 1];

/// Where people walk: on the pavement and on the road, with the height of the ground.
const WAYS: [(f32, f32); 3] = [(-1.75, 0.13), (-4.3, 0.0), (-5.3, 0.0)];
const SILK: [Color; 5] = [PINK, CYAN, GOLD, VIOLET, [0.10, 1.0, 0.62]];

/// Somebody on the way home.
struct Stroll {
    who: Passer,
    way: f32,
    open: Spring,
    note: usize,
}

/// The way of the drone that brings a parcel to the shop: `k` from 0 to 1, and the side it comes from.
fn delivery(k: f32, way: f32) -> V3 {
    let (come, go) = (smoothstep(0.0, 0.42, k), smoothstep(0.58, 1.0, k));
    v3(-way * 14.0, -6.2, 5.8).lerp(v3(5.35, -2.1, 2.75), come).lerp(v3(way * 14.0, -5.6, 7.2), go)
}

struct Pulse {
    /// How far along the cable.
    k: f32,
    power: f32,
}

pub struct Street {
    dawn: bool,
    /// Begins in the dark.
    first: bool,
    groups: [Lamp; GROUPS],
    letters: [Lamp; 6],
    others: [Lamp; 9],
    /// Seconds until the next lamp has to come on even without a beat.
    wait: f32,
    switched: usize,
    pulses: Vec<Pulse>,
    rings: [[f32; 4]; RINGS],
    next_ring: usize,
    bits: Bits,
    disc: f32,
    since: f32,
    /// How far the chapter has come.
    along: f32,
    path: usize,
    car: f32,
    car_way: f32,
    morning: f32,
    cat: Option<Cat>,
    people: Vec<Stroll>,
    birds: Swallows,
    parcel: Option<(f32, f32)>,
}

impl Street {
    pub fn new(w: &mut World, t: &Tick, dawn: bool) -> Self {
        let first = t.chapter().part == Part::Departure && t.since() < 8.0 && t.pos < 12.0;
        let lamp = |i: usize| Lamp::new(!first, i as i32 * 7 + 3);
        let mut me = Self {
            dawn,
            first,
            groups: std::array::from_fn(lamp),
            letters: std::array::from_fn(|i| lamp(i + 20)),
            others: std::array::from_fn(|i| lamp(i + 40)),
            wait: 1.2,
            switched: if first { 0 } else { usize::MAX },
            pulses: Vec::new(),
            rings: [[0.0; 4]; RINGS],
            next_ring: 0,
            bits: Bits::default(),
            disc: 0.0,
            since: 0.0,
            along: 0.0,
            path: w.rng.below(3),
            car: -1.0,
            car_way: 1.0,
            morning: 0.0,
            cat: Self::stage(w).and_then(|s| Cat::new(w, "sit", s.mark("cat"), -0.35)),
            people: Vec::new(),
            birds: if dawn { Swallows::new(w, t) } else { Swallows::default() },
            parcel: None,
        };
        me.groups[7] = Lamp::new(true, 1);
        if !first {
            let x = w.rng.range(-5.0, 1.0);
            me.come(w, x, 1);
        }
        me
    }

    fn stage(w: &World) -> Option<std::sync::Arc<Stage>> {
        w.library.stage(Set::Street)
    }

    /// The next lamp of the street.
    fn switch_next(&mut self, on: bool) {
        let i = self.switched;
        self.switched = self.switched.saturating_add(1);
        // First the small lamps around, then the big sign letter by letter, then the rest.
        match i {
            0 => self.others[6].switch(on),
            1..=5 => self.groups[ORDER[i - 1]].switch(on),
            6..=11 => {
                self.groups[0].switch(on);
                self.letters[i - 6].switch(on);
            }
            12 => self.groups[1].switch(on),
            13..=20 => self.others[(i - 13) % 9].switch(on),
            _ => {}
        }
    }

    /// Somebody turns up at `x`.
    fn come(&mut self, w: &mut World, x: f32, lane: usize) {
        let (y, ground) = WAYS[lane];
        let way = if x > 0.0 { -1.0 } else { 1.0 };
        let at = v3(x, y + 0.35 * w.rng.signed(), ground);
        let color = SILK[w.rng.below(SILK.len())];
        let who = Passer { at, yaw: facing(v3(way, 0.0, 0.0)), step: w.rng.range(0.0, 6.0), speed: w.rng.range(1.05, 1.45), lean: [0.0; 2], open: 1.0, spin: w.rng.range(0.0, 6.0), tall: 0.06 * w.rng.signed(), color, lamp: 0.3, ring: [0.0; 2] };
        self.people.push(Stroll { who, way, open: Spring { x: 1.0, v: 0.0 }, note: w.rng.below(60) + 14 });
    }

    fn all(&mut self) -> impl Iterator<Item = &mut Lamp> {
        self.groups.iter_mut().chain(&mut self.letters).chain(&mut self.others)
    }

    fn eye(&self, w: &World) -> Eye {
        let k = smoothstep(0.0, 1.0, self.along);
        let wide = (1.6 / w.aspect.max(0.5)).clamp(0.75, 1.9);
        let eye = |at: V3, look: V3, roll: f32, open: f32| Eye { at, look, roll, open };
        // Low over the wet road, so that every sign is there twice.
        let end = eye(v3(0.5, -11.6, 1.3), v3(0.35, 0.0, 2.35), 0.0, 0.92);
        // In the morning it rises from the street to the power lines, until there is sky above them.
        let (way, over) = (smoothstep(0.02, 0.45, self.along), smoothstep(0.26, 0.84, self.along));
        let half = end.mix(&eye(v3(0.0, -12.6, 2.9), v3(0.3, 0.0, 3.9), 0.0, 0.94), way);
        let (a, b) = match (self.dawn, self.path) {
            (true, _) => (half, eye(v3(0.75, -10.6, 5.5), v3(1.05, 0.0, 6.95), 0.0, 0.92)),
            (_, 0) => (eye(v3(-2.8, -7.6, 0.34), v3(0.6, 0.0, 2.0), 0.03, 1.0), end),
            (_, 1) => (eye(v3(4.4, -9.6, 3.9), v3(-0.6, 0.0, 2.1), -0.02, 0.98), end),
            _ => (eye(v3(0.2, -12.6, 0.4), v3(0.2, 0.0, 3.0), 0.0, 0.95), eye(v3(0.9, -9.6, 1.2), v3(0.7, 0.0, 2.3), 0.0, 0.98)),
        };
        let mut e = a.mix(&b, if self.dawn { over } else { k });
        let h = hand(w.t, w.seed, 0.05);
        e.at += h;
        e.look += h * -1.4;
        e.at.y = lerp(0.0, e.at.y, wide.clamp(1.0, 1.25)).max(-14.5);
        e.open = (e.open * (1.0 - 0.012 * w.kick) * wide.sqrt()).min(1.5);
        e
    }

    fn poster(&self, w: &World) -> V3 {
        Self::stage(w).map_or(v3(3.25, -0.36, 1.75), |_| v3(3.25, -0.36, 1.75))
    }
}

impl Act for Street {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.since += dt;
        let len = t.chapter().len().max(4.0);
        self.along = (t.since() / len).clamp(0.0, 1.0);
        let a = w.audio;
        let loud = w.level > 0.06;
        if self.first && self.switched < 21 {
            // Every beat brings one more light; without beats they come on their own.
            self.wait -= dt * if loud { 1.0 } else { 0.35 };
            let quick = len < 9.0 || t.left() < 4.0;
            if (a.beat || a.kick) && self.since > 0.7 && self.wait < 0.75 || self.wait < 0.0 || quick && self.wait < 0.8 {
                self.switch_next(true);
                self.wait = if quick { 0.9 } else { 1.05 };
                self.pulses.push(Pulse { k: 0.35, power: 1.0 });
            }
        }
        if self.dawn {
            self.morning = smoothstep(0.05, 0.85, self.along);
            // The music goes, and with it the current.
            let done = smoothstep(0.35, 0.97, self.along);
            let gone = (done * 21.0) as usize;
            if self.switched > 21 {
                self.switched = 0;
            }
            while self.switched < gone.min(21) {
                self.switch_next(false);
            }
        }
        for l in self.all() {
            l.step(dt);
        }
        if a.kick {
            self.pulses.push(Pulse { k: 0.0, power: 0.6 + 0.4 * a.bass });
            let i = self.next_ring % RINGS;
            self.next_ring += 1;
            let at = [(-3.4, -5.6), (1.2, -6.4), (4.6, -4.8), (-1.0, -7.4), (2.6, -7.8), (-5.4, -6.8)][i];
            self.rings[i] = [at.0, at.1, 0.05, 0.14 + 0.24 * a.bass];
        }
        for r in &mut self.rings {
            r[2] += dt * 1.7;
            r[3] *= (-dt * 1.5).exp();
        }
        for p in &mut self.pulses {
            p.k += dt * 1.5;
        }
        self.parcel = match self.parcel {
            Some((k, way)) => Some((k + dt / 9.5, way)).filter(|p| p.0 < 1.0),
            None if !self.dawn && self.since > 3.5 && t.left() > 4.5 && w.rng.rate(0.24, dt) => Some((0.0, if w.rng.chance(0.5) { 1.0 } else { -1.0 })),
            None => None,
        };
        let stage = Self::stage(w);
        if let Some(stage) = &stage {
            if self.pulses.iter().any(|p| p.k >= 1.0) && w.level > 0.35 && w.rng.chance(0.35) {
                let end = stage.marks("feed").last().unwrap_or_default();
                self.bits.sparks(&mut w.rng, end, 10, 1.6, blend(GOLD, CYAN, 0.3));
            }
            if w.rng.rate(5.0 + 7.0 * w.level, dt) {
                self.bits.steam(&mut w.rng, stage.mark("steam"), 0.35, blend([0.10, 0.09, 0.15], tint(PINK, 0.25), 0.5 * w.audio.bass));
            }
            if w.rng.rate(3.0, dt) {
                let pots: Vec<_> = stage.marks("pot").collect();
                if let Some(p) = pots.get(w.rng.below(pots.len().max(1))) {
                    self.bits.steam(&mut w.rng, *p, 0.16, [0.22, 0.12, 0.05]);
                }
            }
            if a.drop > 0.0 && self.morning < 0.5 {
                // Too much current.
                for l in self.letters.iter_mut().chain(&mut self.others) {
                    l.hurt(0.25 + 0.5 * a.drop);
                }
                for m in stage.marks("streetlamp").chain(stage.marks("gooselamp")) {
                    self.bits.sparks(&mut w.rng, m, 22, 2.6, GOLD);
                }
            }
        }
        self.pulses.retain(|p| p.k < 1.0);
        // Three at most, and nobody comes when it is almost over.
        let most = if self.dawn { 1 } else { 3 };
        let often = if self.people.is_empty() { 0.55 } else { 0.10 + 0.14 * w.heat };
        if self.people.len() < most && self.since > 2.2 && self.morning < 0.2 && w.rng.rate(often, dt) {
            let lane = w.rng.below(WAYS.len());
            let edge = (7.5 + 1.2 * (WAYS[lane].0 + 5.3)) * (w.aspect / 1.6).clamp(0.7, 1.7);
            let x = if w.rng.chance(0.5) { edge } else { -edge };
            if self.people.iter().all(|p| (p.who.at.x - x).abs() > 2.0 || (p.who.at.y - WAYS[lane].0).abs() > 0.8) {
                self.come(w, x, lane);
            }
        }
        for p in &mut self.people {
            let way = p.way;
            p.who.at.x += way * p.who.speed * dt;
            p.who.step += dt * p.who.speed * Crowd::PACE;
            p.who.spin += dt * (0.2 + 1.6 * w.snare) * way;
            if a.kick {
                p.open.v -= 2.6 * a.bass;
            }
            p.open.step(1.0, 1.7, 0.42, dt);
            p.who.open = p.open.x;
            p.who.lean = [0.10 * way + 0.05 * noise1(w.t * 0.7 + p.note as f32), -0.06];
            let goal = 0.30 + 0.25 * w.level + 0.9 * w.key(p.note);
            let tau = if goal > p.who.lamp { 0.03 } else { 0.25 };
            ease(&mut p.who.lamp, goal, tau, dt);
        }
        let far = 13.0 * (w.aspect / 1.6).clamp(1.0, 1.7);
        self.people.retain(|p| p.who.at.x.abs() < far);
        if self.dawn {
            self.birds.step(w, t);
        }
        if let Some(cat) = &mut self.cat {
            // It watches the sign being switched on, later whatever moves.
            let near = self.people.iter().map(|p| p.who.at).min_by(|p, q| (*p - cat.at).len().total_cmp(&(*q - cat.at).len())).filter(|p| (*p - cat.at).len() < 5.5);
            let sign = v3(0.6 + 0.9 * (self.switched as f32 - 6.0).clamp(0.0, 5.0), -0.4, 4.2);
            cat.target = if self.birds.busy().is_some() {
                self.birds.busy()
            } else if (6..13).contains(&self.switched) && !self.dawn {
                Some(sign)
            } else if self.car >= 0.0 {
                Some(v3(self.car_way * lerp(-15.0, 15.0, self.car), -8.0, 0.8))
            } else if let Some((k, way)) = self.parcel.filter(|p| (0.15..0.85).contains(&p.0)) {
                Some(delivery(k, way))
            } else if let Some(p) = near {
                Some(p + v3(0.0, 0.0, 1.7))
            } else {
                ((w.t * 0.07).fract() < 0.35).then(|| v3(0.0, -10.0, 1.5))
            };
            cat.step(w, dt);
        }
        self.bits.step(dt, w.t, 0.0);
        self.disc += dt * (0.6 + 4.2 * w.level.min(1.0));
        if self.car >= 0.0 {
            self.car += dt / 1.9;
            if self.car > 1.0 {
                self.car = -1.0;
            }
        } else if !self.dawn && (w.rng.rate(0.07 + 0.1 * w.heat, dt) || a.drop > 0.3) && self.since > 3.0 {
            self.car = 0.0;
            self.car_way = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        }
    }

    fn draw(&mut self, w: &World, shot: &mut Shot) {
        shot.eye = self.eye(w);
        shot.stage = Self::stage(w);
        let a = &w.audio;
        let day = self.morning;
        // Each group listens to its own part of the music.
        let calm = 0.34 + 0.30 * w.level;
        let kick = w.kick * a.bass.max(0.35);
        let react = [
            calm + 1.25 * kick + 0.20 * a.bass,
            calm + 0.9 * a.mid + 0.5 * kick,
            0.46 + 0.3 * w.level + 0.25 * a.mid + 0.45 * kick,
            0.5 + 0.6 * w.snare + 0.2 * a.high,
            0.42 + 0.6 * a.bass + 0.6 * kick,
            calm + 0.7 * a.high + 0.6 * w.snare,
            0.85 + 0.1 * w.level,
            1.0,
        ];
        for g in 0..GROUPS {
            let k = self.groups[g].glow() * react[g] * (1.0 + 0.8 * a.flash);
            let c = tint(LAMPS[g], k * if g == 0 { self.letters.iter().map(Lamp::glow).sum::<f32>() / 6.0 } else { 1.0 });
            shot.lamps[g] = [c[0], c[1], c[2], k];
        }
        // In the morning the shadows are blue and the sun is gold.
        let sky = blend([0.17, 0.2, 0.55], [0.58, 0.56, 0.92], day);
        // The clouds throw the light of the whole quarter back.
        let sky = tint(sky, 0.30 + 0.2 * w.level + 0.34 * kick * (1.0 - 0.6 * day) + 1.25 * day);
        let up = if self.dawn { smoothstep(0.24, 0.55, self.along) } else { 0.0 };
        let high = 2.0 * smoothstep(0.30, 1.0, self.along);
        let gold = tint(blend([1.0, 0.36, 0.16], [1.0, 0.66, 0.38], high * 0.5), up * (2.3 + 0.8 * high) * (0.94 + 0.34 * kick));
        shot.sun = [gold[0], gold[1], gold[2], high];
        shot.lamps[7] = [sky[0], sky[1], sky[2], 1.0];
        shot.aux = [1.0; 16];
        for (i, l) in self.letters.iter().enumerate() {
            // The big letters are an equaliser.
            shot.aux[1 + i] = l.glow() * (0.40 + 1.15 * w.band(0.04 + 0.15 * i as f32));
        }
        for (i, l) in self.others.iter().enumerate() {
            let notes = if i >= 5 { 0.25 + 1.1 * w.key(i * 5) + 0.35 * f32::from(u8::from((w.t * 0.13 + i as f32 * 1.7).sin() > 0.0)) } else { 1.0 };
            shot.aux[7 + i] = l.glow() * notes;
        }
        shot.sky = if day > 0.0 { Sky::Dawn } else { Sky::Night };
        let low = blend(blend([0.16, 0.05, 0.22], [0.45, 0.08, 0.30], 0.6 * w.level), [1.0, 0.45, 0.30], day);
        let high = blend([0.010, 0.014, 0.050], [0.20, 0.27, 0.56], day);
        shot.knobs[0] = [low[0], low[1], low[2], 0.30 + 0.12 * day];
        shot.knobs[1] = [high[0], high[1], high[2], 1.0 - day];
        let cloud = blend(blend([0.10, 0.05, 0.17], tint(PINK, 0.42), 0.35 * a.bass + 0.65 * kick), [0.95, 0.5, 0.5], day);
        shot.knobs[2] = [cloud[0], cloud[1], cloud[2], 0.55];
        shot.knobs[3] = [-0.26, 0.08 + 0.23 * day, day, 0.0];
        let fog = blend(blend([0.030, 0.018, 0.060], [0.10, 0.02, 0.09], 0.6 * w.level), [0.46, 0.27, 0.30], day);
        shot.fog = [fog[0], fog[1], fog[2], 0.016 - 0.004 * day];
        shot.mirror = Some(0.0);
        shot.wet = 1.0 - 0.35 * day;
        shot.rain = (0.55 + 0.45 * w.heat) * (1.0 - day);
        shot.rings = self.rings;
        shot.look.split = 0.2 + 0.8 * a.flash;
        shot.look.exposure = 1.25 + 0.2 * a.flash;
        shot.look.glitch = 0.5 * a.flash * (1.0 - day);

        halos(shot, 1.0);
        if let Some(stage) = shot.stage.clone() {
            // The current on its way to the shop.
            let line: Vec<V3> = stage.marks("feed").collect();
            for p in &self.pulses {
                let at = |k: f32| {
                    let x = k.clamp(0.0, 1.0) * (line.len().max(2) - 1) as f32;
                    let i = (x as usize).min(line.len().saturating_sub(2));
                    line.get(i).copied().unwrap_or_default().lerp(line.get(i + 1).copied().unwrap_or_default(), x - i as f32)
                };
                if line.len() > 1 {
                    let power = p.power * (1.0 - day);
                    shot.glows.push(Glow::line(Air::Spark, at(p.k - 0.05), at(p.k), 0.05, tint([0.7, 0.95, 1.0], 2.4 * power)));
                    shot.glows.push(Glow::new(Air::Halo, at(p.k), 0.5, tint(CYAN, 0.35 * power)));
                    shot.light(at(p.k), 3.0, tint(CYAN, 1.2 * power));
                }
            }
            for l in stage.marks("streetlamp") {
                let k = shot.lamps[6][3];
                shot.glows.push(Glow::line(Air::Cone, l, l + v3(0.0, -0.1, -5.6), 1.9, tint(LAMPS[6], 0.055 * k)));
                moths(shot, w.t, l, 5, tint(LAMPS[6], k));
            }
            let disc = stage.mark("disc");
            let turn = Quat::about(v3(0.0, 1.0, 0.0), self.disc);
            shot.blocks.push(Block::new(Stuff::Vinyl, disc, v3(0.34, 0.0, 0.34), turn).pic(prints::LABEL).glow(tint(LAMPS[2], shot.lamps[2][3]), 0.0));
            let plate = stage.mark("platter");
            shot.blocks.push(Block::new(Stuff::Vinyl, plate, v3(0.15, 0.0, 0.15), Quat::about(v3(1.0, 0.0, 0.0), -FRAC_PI_2) * turn).pic(prints::LABEL).glow(tint(LAMPS[2], shot.lamps[2][3]), 0.0));
        }
        // What is playing hangs in the window.
        let p = self.poster(w);
        shot.blocks.push(Block::new(Stuff::Plain, p + v3(0.0, 0.012, 0.0), v3(0.53, 0.008, 0.53), Quat::default()).color([0.012, 0.012, 0.016], 0.5));
        shot.blocks.push(Block::new(Stuff::Cover, p, v3(0.5, 0.0, 0.5), Quat::default()).glow([shot.lamps[2][3] * 1.15; 3], 0.0));
        if self.car >= 0.0 {
            // Somebody drives by behind us.
            let x = self.car_way * lerp(-15.0, 15.0, self.car);
            let k = (self.car * PI).sin();
            shot.light(v3(x, -8.0, 0.9), 11.0, tint([1.0, 0.86, 0.66], 26.0 * k));
            shot.light(v3(x - self.car_way * 3.6, -7.6, 0.7), 6.0, tint([1.0, 0.06, 0.05], 9.0 * k));
        }
        self.bits.draw(shot);
        if let Some(crowd) = (!self.people.is_empty()).then(|| Crowd::new(&w.library)).flatten() {
            for p in &self.people {
                crowd.draw(shot, &p.who);
                // The umbrella lights its owner, the wet ground and the walls nearby.
                shot.light(p.who.at + v3(0.0, 0.0, 1.95), 4.2, tint(p.who.color, 1.5 * p.who.lamp));
            }
        }
        if let Some((k, way)) = self.parcel {
            let at = delivery(k, way) + v3(0.0, 0.0, 0.05 * (w.t * 2.3).sin());
            let fast = (delivery(k + 0.01, way) - delivery(k - 0.01, way)) * (1.0 / (0.02 * 9.5));
            // It leans into the way it flies, as such machines do.
            let lean = Quat::about(v3(-fast.y, fast.x, 0.0).unit(), (0.085 * v3(fast.x, fast.y, 0.0).len()).min(0.42));
            let q = if fast.len() > 0.05 { lean * Quat::yaw(facing(fast + v3(0.0, 0.8, 0.0))) } else { Quat::yaw(facing(v3(0.0, 1.0, 0.0))) };
            let light = light_of(shot, v3(at.x, at.y, at.z.min(2.3)));
            thing(shot, w, Who::Drone, Place::new(at, q, 0.95), [6.0, 1.0, 0.0, 0.0], [0.6, 0.95, 1.0, 1.2 + 0.8 * w.kick], &light);
            let blink = if (w.t * 1.3).fract() < 0.16 { 1.0 } else { 0.08 };
            shot.glows.push(Glow::new(Air::Halo, at + v3(0.0, 0.0, 0.32), 0.34, tint([1.0, 0.10, 0.12], 1.6 * blink)));
            shot.glows.push(Glow::line(Air::Cone, at, v3(at.x, at.y, (at.z - 3.4).max(0.0)), 0.85, tint([0.72, 0.92, 1.0], 0.10)));
            shot.light(at - v3(0.0, 0.0, 0.35), 4.5, tint([0.72, 0.92, 1.0], 1.6));
        }
        if self.dawn {
            self.birds.draw(w, shot, tint(gold, 0.42));
        }
        if let Some(cat) = &self.cat {
            let light = light_of(shot, cat.at + v3(0.0, -0.1, 0.25));
            cat.draw(w, shot, &light, 0.0);
        }
        let wash = blend([0.45, 0.42, 0.75], PINK, 0.25 + 0.3 * a.bass);
        rain(shot, w, shot.rain, wash, 0.08);
    }

    fn door(&self, w: &World) -> Option<Door> {
        Some(Door { at: self.poster(w), face: v3(0.0, -1.0, 0.0), half: 0.5, water: None })
    }
}
