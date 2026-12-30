//! The yard behind the workshop where the signs of the quarter are bent. When nobody looks, the
//! glass goes for a walk: a neon cat steps from sign to sign in the rhythm of the song, flowers
//! light up where it was, and butterflies come off the wall.

use super::weather::{blend, halos, hand, tint, Bits, Color, CYAN, GOLD, ORANGE, PINK, VIOLET};
use super::Act;
use crate::progress_bar::scene::rng::{curl, ease, lerp, noise1, smoothstep};
use crate::tale::neon::film::{Shot, Sky, GROUPS, RINGS};
use crate::tale::neon::folk::{facing, light_of, Cat};
use crate::tale::neon::lamp::Lamp;
use crate::tale::neon::model::Set;
use crate::tale::neon::signs::{between, Sign};
use crate::tale::neon::space::{v3, Eye, Place, Quat, V3};
use crate::tale::neon::{Door, World};
use crate::tale::Tick;

/// The large cat, compared to its drawing.
const SIZE: f32 = 1.35;
/// Where the glass hangs, and how high the feet of the cat are.
const PLANE: f32 = -0.27;
const FEET: f32 = 0.66;
/// From one figure to the next.
const STEP: f32 = 0.247 * SIZE;
/// Here the walk ends, under the moon.
const END: f32 = -5.9;
const MOON: V3 = v3(-6.5, PLANE, 3.72);
const WARM: Color = [1.0, 0.84, 0.62];
/// Seconds that each figure of the jump is lit.
const LEAP: [f32; 4] = [0.30, 0.20, 0.30, 0.24];

#[derive(Clone, Copy, PartialEq)]
enum Doing {
    Walk,
    /// Seconds since it went down for the jump.
    Jump(f32),
    Sit(f32),
}

/// Glass that has just gone out.
struct Old {
    points: Vec<[f32; 2]>,
    at: V3,
    power: f32,
}

struct Plant {
    name: &'static str,
    at: V3,
    size: f32,
    note: usize,
    grown: f32,
    glow: f32,
    lamp: Lamp,
}

/// A butterfly that has come off the wall.
struct Moth {
    at: V3,
    way: V3,
    age: f32,
    life: f32,
    size: f32,
    color: Color,
    seed: f32,
}

/// A fish of light that lives in the puddles. A strong kick makes it leap.
#[derive(Clone, Copy)]
struct Koi {
    at: V3,
    swim: f32,
    /// Seconds since it left the water.
    leap: Option<f32>,
}

/// Seconds in the air, how high and how far.
const AIR: f32 = 1.05;
const HIGH: f32 = 1.35;
const LONG: f32 = 1.9;

pub struct Wall {
    /// Left edge of the drawing of the cat.
    x: f32,
    phase: f32,
    doing: Doing,
    cat: Lamp,
    old: Vec<Old>,
    plants: Vec<Plant>,
    moths: Vec<Moth>,
    koi: [Koi; 2],
    /// A crane that crosses the picture, and how far it is.
    crane: f32,
    moon: Lamp,
    moon_grown: f32,
    watchers: Vec<Cat>,
    bits: Bits,
    rings: [[f32; 4]; RINGS],
    next: usize,
    focus: f32,
    /// How far the camera stands back.
    wide: f32,
    age: f32,
    wait: f32,
    done: bool,
}

fn hang(sign: &Sign, mid: V3, turn: Quat, size: f32) -> Place {
    Place::new(mid - turn.turn(v3(sign.size[0] * 0.5 * size, 0.0, sign.size[1] * 0.5 * size)), turn, size)
}

impl Wall {
    pub fn new(w: &mut World, t: &Tick) -> Self {
        let x = (END + 1.05 * (t.left() - 4.0)).clamp(END + 3.0, 11.8);
        let mut plants = Vec::new();
        let mut at = -9.0;
        while at < 14.5 {
            let name = ["tulip", "daisy", "sprig", "sprout", "grass", "lotus", "grass", "tulip"][w.rng.below(8)];
            let size = w.rng.range(0.58, 0.95);
            let seed = (at * 97.0) as i32;
            // Those behind the cat are lit already.
            plants.push(Plant { name, at: v3(at, PLANE + 0.02 * w.rng.signed(), 0.16), size, note: w.rng.below(12), grown: f32::from(u8::from(at > x + 2.0)), glow: 0.0, lamp: Lamp::new(at > x + 2.0, seed) });
            at += w.rng.range(0.42, 0.95) * if name == "lotus" { 1.25 } else { 1.0 };
        }
        let mut watchers = Vec::new();
        if let Some(stage) = w.library.stage(Set::Wall) {
            for (i, m) in stage.marks("cat").enumerate() {
                let way = if i == 0 { v3(1.0, 0.25, 0.0) } else { v3(0.5, 0.8, 0.0) };
                watchers.extend(Cat::new(w, "sit", m, facing(way)).map(|mut c| {
                    c.actor.t = i as f32 * 1.7;
                    c
                }));
            }
        }
        Self {
            x,
            phase: 0.0,
            doing: Doing::Walk,
            cat: Lamp::new(false, 7),
            old: Vec::new(),
            plants,
            moths: Vec::new(),
            koi: [v3(x - 0.6, -2.5, 0.0), v3(x + 1.6, -3.3, 0.0)].map(|at| Koi { at, swim: at.y, leap: None }),
            crane: -1.0,
            moon: Lamp::new(false, 11),
            moon_grown: 0.0,
            watchers,
            bits: Bits::default(),
            rings: [[0.0; 4]; RINGS],
            next: 0,
            focus: x,
            wide: 0.0,
            age: 0.0,
            wait: 5.0,
            done: false,
        }
    }

    /// Middle of the cat.
    fn mid(&self) -> V3 {
        let dx = match self.doing {
            Doing::Walk => 1.0,
            Doing::Jump(s) => lerp(1.0, -0.52, smoothstep(0.2, 1.0, s)),
            Doing::Sit(_) => 0.75,
        };
        let up = if let Doing::Jump(s) = self.doing { 0.9 * (s.clamp(0.0, 1.04) * 3.0).sin().max(0.0) } else { 0.0 };
        v3(self.x + dx * SIZE, PLANE, FEET + 1.05 + up)
    }

    /// The glass that burns now, and its lower left corner.
    fn glass(&self, w: &World) -> Option<(Vec<[f32; 2]>, V3, &'static str)> {
        let signs = w.library.signs()?;
        let at = v3(self.x, PLANE, FEET);
        Some(match self.doing {
            Doing::Walk => {
                let i = self.phase as usize;
                // It stands, then clicks into the next figure.
                (signs.get("cat_walk")?.bent(i, i + 1, smoothstep(0.55, 1.0, self.phase.fract())), at, "cat_walk")
            }
            Doing::Jump(s) => {
                let (walk, jump) = (signs.get("cat_walk")?, signs.get("cat_jump")?);
                let at = at - v3(1.2 * SIZE, 0.0, 0.0);
                let mut from = 0.0;
                let mut points = jump.bent(3, 3, 0.0);
                for (i, long) in LEAP.into_iter().enumerate() {
                    if s < from + long {
                        points = jump.bent(i, (i + 1).min(3), smoothstep(0.45, 1.0, (s - from) / long));
                        break;
                    }
                    from += long;
                }
                if s < 0.16 {
                    // Down from the last step.
                    let i = self.phase as usize;
                    let stand: Vec<_> = walk.bent(i, i, 0.0).iter().map(|p| [p[0] + 1.2, p[1]]).collect();
                    points = between(&stand, &points, smoothstep(0.0, 1.0, s / 0.16));
                }
                (points, at, "cat_jump")
            }
            Doing::Sit(s) => {
                let sign = signs.get("cat_sit")?;
                let sway = 0.5 + 0.5 * (s * 1.4).sin();
                let points = sign.bent(0, 1, smoothstep(0.25, 0.75, sway));
                // It closes its eyes when it is petted by the light of the moon.
                (between(&points, &sign.bent(2, 2, 0.0), smoothstep(2.6, 3.4, s) * (1.0 - smoothstep(6.0, 6.6, s))), at, "cat_sit")
            }
        })
    }

    fn eye(&self, w: &World) -> Eye {
        let tall = (1.55 / w.aspect.max(0.45)).clamp(0.92, 2.3);
        let start = 1.0 - smoothstep(0.0, 6.0, self.age);
        let drift = noise1(self.age * 0.09 + w.seed * 30.0);
        // First low over the wet ground, then beside the cat, far back when it jumps.
        let far = lerp(4.5, 6.7, self.wide).min(8.5 / tall) * tall + 0.8 * start;
        let at = v3(self.focus - 1.6 - 1.3 * drift, PLANE - far, lerp(1.35, 0.42, start) + 0.5 * self.wide + 0.25 * noise1(self.age * 0.13 + 7.0));
        // The cat is beside the middle, where the cover may be.
        let aside = (0.62 + 0.45 * w.gap) * (w.aspect / 1.7).min(1.25);
        let look = v3(self.focus - 1.25 * aside, 0.0, lerp(1.62, 1.35, start) + 0.62 * self.wide);
        let h = hand(w.t, w.seed, 0.02);
        Eye { at: at + h, look: look + h * -1.5, roll: 0.02 * drift, open: 0.98 - 0.02 * w.kick }
    }

    fn moth(&mut self, w: &mut World, at: V3, color: Color) {
        if self.moths.len() < 7 {
            let way = v3(w.rng.range(-0.9, 0.2), w.rng.range(-0.9, -0.4), w.rng.range(0.5, 1.1));
            self.moths.push(Moth { at, way, age: 0.0, life: w.rng.range(6.0, 9.0), size: w.rng.range(0.34, 0.56), color, seed: w.rng.range(0.0, 90.0) });
        }
    }

    fn ring(&mut self, at: V3, high: f32) {
        self.rings[self.next % RINGS] = [at.x, at.y, 0.03, high];
        self.next += 1;
    }
}

impl Act for Wall {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, w.audio);
        self.age += dt;
        self.wait -= dt;
        self.cat.switch(self.age > 0.35);
        self.cat.step(dt);
        if a.snare && w.heat > 0.6 && w.rng.chance(0.2) {
            self.cat.hurt(0.25);
        }
        let left = t.left();
        let before = self.phase as usize;
        match &mut self.doing {
            Doing::Walk => {
                // It is under the moon in time, but every step belongs to the music.
                let want = ((self.x - END) / (left - 3.5).max(0.6)).clamp(0.45, 2.2);
                let speed = want * (0.45 + 0.65 * w.level + 0.9 * w.kick) * smoothstep(0.3, 1.4, self.age);
                self.x -= speed * dt;
                self.phase += speed * dt / STEP;
                let big = !self.done && t.to_peak() < 0.3 && t.to_peak() > -1.0;
                let room = self.x > END + 1.9 * SIZE && left > 5.0;
                if room && self.age > 3.0 && (big || self.wait < 0.0 && (a.drop > 0.0 || a.beat && w.level > 0.45)) {
                    self.doing = Doing::Jump(0.0);
                    self.done |= big;
                    self.wait = w.rng.range(5.0, 8.0);
                } else if self.x <= END + 0.04 || left < 3.0 {
                    self.doing = Doing::Sit(0.0);
                    self.cat = Lamp::new(false, 13);
                }
            }
            Doing::Jump(s) => {
                let was = *s;
                *s += dt;
                let end: f32 = LEAP.iter().sum();
                if was < LEAP[0] && *s >= LEAP[0] {
                    let at = v3(self.x + 1.2 * SIZE, PLANE - 0.05, FEET);
                    self.bits.sparks(&mut w.rng, at, 34, 2.6, WARM);
                }
                if *s >= end {
                    self.x -= 1.52 * SIZE;
                    self.phase = 0.0;
                    self.doing = Doing::Walk;
                    let at = v3(self.x + 0.5 * SIZE, PLANE - 0.05, FEET);
                    self.bits.sparks(&mut w.rng, at, 26, 1.8, WARM);
                    self.ring(v3(at.x, -1.6, 0.0), 0.06);
                    for p in &mut self.plants {
                        if (p.at.x - at.x).abs() < 5.0 {
                            p.lamp.switch(true);
                            p.glow = 1.0;
                        }
                    }
                }
            }
            Doing::Sit(s) => *s += dt,
        }
        // A figure that goes out glows for a moment.
        for o in &mut self.old {
            o.power *= (-dt / 0.20).exp();
        }
        self.old.retain(|o| o.power > 0.03);
        let sits = matches!(self.doing, Doing::Sit(_));
        if self.phase as usize != before || matches!(self.doing, Doing::Jump(_)) && self.old.last().is_none_or(|o| o.power < 0.55) {
            if let Some((points, at, _)) = self.glass(w).filter(|_| !sits) {
                self.old.push(Old { points, at, power: 0.85 });
            }
            if self.old.len() > 3 {
                self.old.remove(0);
            }
        }
        self.moon.switch(sits || self.x < END + 2.2);
        self.moon.step(dt);
        ease(&mut self.moon_grown, f32::from(u8::from(self.moon.is_on())), 0.6, dt);

        // Flowers grow out of the plinth where the cat has been; every one has its note.
        let front = self.mid().x - 0.5;
        let mut wake: Vec<(V3, Color)> = Vec::new();
        for p in &mut self.plants {
            if !p.lamp.is_on() && p.at.x > front {
                p.lamp.switch(true);
                p.glow = 1.0;
                let up = v3(0.0, -0.05, 0.45);
                let color = blend(CYAN, PINK, w.rng.unit());
                self.bits.sparks(&mut w.rng, p.at + up, 7, 0.9, color);
                if w.rng.chance(0.45) {
                    wake.push((p.at + v3(0.1, -0.05, 0.75), [PINK, CYAN, ORANGE, VIOLET][p.note % 4]));
                }
            }
            p.lamp.step(dt);
            let goal = f32::from(u8::from(p.lamp.is_on()));
            ease(&mut p.grown, goal, 0.35, dt);
            let note = 1.3 * w.key(p.note);
            let tau = if note > p.glow { 0.03 } else { 0.5 };
            ease(&mut p.glow, note, tau, dt);
        }
        if a.snare && self.age > 2.0 && w.rng.chance(0.6) {
            let i = w.rng.below(self.plants.len().max(1));
            if let Some(p) = self.plants.get(i).filter(|p| p.lamp.is_on() && (p.at.x - self.focus).abs() < 4.5) {
                wake.push((p.at + v3(0.1, -0.05, 0.75), [PINK, CYAN, ORANGE, VIOLET][p.note % 4]));
            }
        }
        for (at, color) in wake {
            self.moth(w, at, color);
        }
        for m in &mut self.moths {
            m.age += dt;
            let (x, z) = curl(m.at.x * 0.45 + m.seed, m.at.z * 0.45, w.t * 0.12);
            let home = v3(self.focus - 1.5 - m.at.x, -2.0 - m.at.y, 2.3 - m.at.z) * 0.22;
            let goal = v3(x * 1.3 - 0.25, 0.8 * noise1(w.t * 0.5 + m.seed), z * 0.9) + home + v3(0.0, 0.0, 0.8 * w.kick);
            m.way += (goal - m.way) * (dt * 1.6).min(1.0);
            m.at += m.way * dt;
            m.at.z = m.at.z.max(0.35);
            m.at.y = m.at.y.min(PLANE - 0.05);
            if w.rng.rate(5.0, dt) {
                self.bits.dust(&mut w.rng, m.at, 0.018, 1.2, m.color);
            }
        }
        self.moths.retain(|m| m.age < m.life);
        // Two fish of light live in the puddles and follow it.
        let goal = self.mid().x;
        let mut splash = Vec::new();
        for (i, f) in self.koi.iter_mut().enumerate() {
            let n = i as f32;
            f.swim += dt * (1.1 + 1.6 * w.level + 1.2 * w.kick);
            if let Some(s) = &mut f.leap {
                *s += dt;
                if *s > AIR {
                    f.leap = None;
                    f.at.x -= LONG;
                    splash.push(f.at);
                }
                continue;
            }
            let to = goal - 0.6 + 2.0 * n + 1.3 * (self.age * 0.21 + n * 2.4).sin();
            let y = -2.2 - 0.8 * n + 0.45 * (self.age * 0.33 + n).sin();
            f.at = v3(f.at.x + (to - f.at.x) * (0.7 * dt).min(1.0), f.at.y + (y - f.at.y) * (0.8 * dt).min(1.0), 0.0);
            if a.kick && a.bass > 0.35 && self.age > 2.5 && w.rng.chance(0.15) {
                f.leap = Some(0.0);
                splash.push(f.at);
            }
        }
        for at in splash {
            self.ring(at, 0.055);
            self.bits.sparks(&mut w.rng, at + v3(0.0, 0.0, 0.05), 16, 1.7, blend(ORANGE, GOLD, 0.4));
        }
        for r in &mut self.rings {
            r[2] += 1.6 * dt;
            r[3] *= (-dt * 1.3).exp();
        }
        // Half way a crane crosses the yard, and one can see the town behind the wall.
        let k = t.since() / t.chapter().len().max(1.0);
        if k > 0.30 && self.crane < 0.0 {
            self.crane = 0.0;
        }
        if self.crane >= 0.0 {
            self.crane += dt / 8.5;
        }
        let look = self.mid();
        for c in &mut self.watchers {
            // A butterfly near its nose is more interesting than the big one.
            let near = self.moths.iter().map(|m| m.at).filter(|m| (*m - c.at).len() < 2.4).min_by(|a, b| (*a - c.at).len().total_cmp(&(*b - c.at).len()));
            c.target = Some(near.unwrap_or(look));
            c.step(w, dt);
        }
        if w.rng.rate(2.5, dt) {
            let at = v3(self.focus + w.rng.range(-5.0, 4.0), w.rng.range(-3.0, -0.8), 0.05);
            self.bits.steam(&mut w.rng, at, 0.6, tint([0.30, 0.22, 0.45], 0.05 + 0.05 * w.level));
        }
        self.bits.step(dt, w.t, 0.0);
        ease(&mut self.focus, look.x, 0.8, dt);
        let wide = if (0.0..0.85).contains(&self.crane) { 1.75 } else if matches!(self.doing, Doing::Jump(_)) { 1.0 } else if sits { 0.2 } else { 0.2 + 0.4 * smoothstep(0.4, 0.9, w.level * w.heat) };
        ease(&mut self.wide, wide, 1.3, dt);
    }

    fn draw(&mut self, w: &World, shot: &mut Shot) {
        let a = &w.audio;
        shot.eye = self.eye(w);
        shot.stage = w.library.stage(Set::Wall);
        let calm = 0.35 + 0.4 * w.level;
        let react = [0.55 + 0.25 * a.mid, 0.7 + 0.3 * a.high, calm + 0.7 * w.kick * a.bass.max(0.3), 0.6 + 0.5 * w.snare, 0.5, calm + 0.6 * a.mid, 0.10 + 0.12 * w.level, 1.0];
        let colors: [Color; GROUPS] = [[1.0, 0.62, 0.28], [0.45, 0.85, 1.0], PINK, VIOLET, CYAN, PINK, [1.0, 0.55, 0.28], [0.12, 0.14, 0.42]];
        for g in 0..GROUPS {
            let c = tint(colors[g], react[g]);
            shot.lamps[g] = [c[0], c[1], c[2], react[g]];
        }
        shot.lamps[7] = [0.030, 0.034, 0.105, 1.0];
        shot.aux = [1.0; 16];
        shot.aux[4] = 0.35 + 0.8 * w.key(3);
        shot.aux[5] = 0.25 + 0.9 * w.key(8);
        for (i, a) in shot.aux[8..].iter_mut().enumerate() {
            *a = 0.55 + 0.7 * w.band(0.1 * (i + 1) as f32);
        }
        shot.sky = Sky::Night;
        shot.knobs[0] = [0.16, 0.05, 0.23, 0.36];
        shot.knobs[1] = [0.010, 0.013, 0.048, 1.0];
        shot.knobs[2] = [0.11, 0.05, 0.18, 0.5];
        shot.knobs[3] = [0.9, 0.16 + 0.12 * w.level, 999.0, 0.0];
        let fog = blend([0.018, 0.013, 0.042], [0.050, 0.016, 0.060], 0.5 * w.level);
        shot.fog = [fog[0], fog[1], fog[2], 0.020];
        shot.mirror = Some(0.0);
        shot.wet = 1.0;
        shot.rain = 0.0;
        shot.rings = self.rings;
        shot.look.exposure = 1.25 + 0.2 * a.flash;
        shot.look.split = 0.2 + 0.7 * a.flash;
        halos(shot, 0.8);

        let Some(signs) = w.library.signs() else { return };
        let mid = self.mid();
        let power = self.cat.glow() * (0.62 + 0.40 * w.level + 0.35 * w.kick);
        let same = |_: usize, c: Color| c;
        for o in &self.old {
            if let Some(sign) = signs.get("cat_walk") {
                sign.draw(shot, &o.points, &Place::new(o.at, Quat::default(), SIZE), SIZE, 0.55 * o.power * power, 1.0, 2, same);
            }
        }
        if let Some((points, at, name)) = self.glass(w) {
            if let Some(sign) = signs.get(name) {
                sign.draw(shot, &points, &Place::new(at - v3(0.0, 0.02, 0.0), Quat::default(), SIZE), SIZE, power, 1.0, 1, same);
            }
        }
        shot.light(mid + v3(-0.6, -0.75, 0.1), 5.2, tint(WARM, 3.6 * power));
        shot.light(mid + v3(0.9, -0.7, 0.3), 4.2, tint(blend(ORANGE, WARM, 0.4), 1.7 * power));
        if let Some(sign) = signs.get("moon") {
            let k = self.moon.glow() * (0.85 + 0.3 * w.kick);
            sign.draw(shot, &sign.bent(0, 0, 0.0), &hang(sign, MOON, Quat::default(), 1.05), 1.3, k, self.moon_grown, 1, same);
            if k > 0.02 {
                shot.light(MOON + v3(0.1, -0.7, 0.0), 5.0, tint(GOLD, 3.0 * k * self.moon_grown));
            }
        }
        // The brightest flowers light the wall, too.
        let near = |x: f32| (x - self.focus + 1.0).abs();
        let mut best: Vec<(f32, V3, Color)> = Vec::new();
        for p in self.plants.iter().filter(|p| near(p.at.x) < 8.5) {
            let Some(sign) = signs.get(p.name) else { continue };
            let k = p.lamp.glow() * (0.28 + 0.25 * w.level + 0.9 * p.glow);
            sign.draw(shot, &sign.bent(0, 0, 0.0), &Place::new(p.at, Quat::default(), p.size), p.size * 1.25, k, p.grown, 2, same);
            let color = sign.tubes.first().map_or(PINK, |t| t.color).map(|c| c * c);
            best.push((k * p.glow, p.at + v3(0.25, -0.35, 0.45), tint(color, 1.5 * k)));
        }
        for (i, f) in self.koi.iter().enumerate() {
            let Some(sign) = signs.get("koi") else { continue };
            let step = f.swim * 1.4;
            let n = step as usize;
            let points = sign.bent(n, n + 1, smoothstep(0.0, 1.0, step.fract()));
            // In the water it lies flat, in the air it shows its side. Its drawing looks up to the left.
            let (at, turn, size, up) = match f.leap {
                Some(s) => {
                    let k = s / AIR;
                    let way = v3(-LONG, 0.0, HIGH * 4.0 * (1.0 - 2.0 * k));
                    let q = Quat::about(v3(0.0, -1.0, 0.0), way.z.atan2(way.x) - 2.6);
                    (f.at + v3(-LONG * k, 0.0, HIGH * 4.0 * k * (1.0 - k) - 0.12), q, 0.72, 1.0)
                }
                None => {
                    let flat = Quat::yaw(0.52 + 0.16 * (step * 1.57).sin()) * Quat::about(v3(1.0, 0.0, 0.0), -std::f32::consts::FRAC_PI_2);
                    (f.at + v3(0.0, 0.0, 0.02), flat, 0.62, 0.0)
                }
            };
            let k = self.cat.glow() * (0.45 + 0.6 * a.bass + 0.3 * w.kick + 0.35 * up);
            let turned = [ORANGE, PINK][i];
            sign.draw(shot, &points, &hang(sign, at, turn, size), 0.95, k, 1.0, 2, |_, c| if i == 0 { c } else { blend(c, turned, 0.55) });
            shot.light(at + v3(0.0, 0.0, 0.35), 2.4, tint(turned, (0.8 + 1.2 * up) * k));
        }
        if let Some(sign) = signs.get("crane").filter(|_| (0.0..1.0).contains(&self.crane)) {
            let k = self.crane;
            let beat = w.t * 4.2;
            let n = beat as usize;
            // Its drawing flies to the right.
            let points: Vec<_> = sign.bent(n, n + 1, smoothstep(0.0, 1.0, beat.fract())).iter().map(|p| [sign.size[0] - p[0], p[1]]).collect();
            let at = v3(self.focus + lerp(8.5, -11.0, k), -1.5 - 1.2 * (k * 3.1).sin(), 3.9 + 0.55 * (k * 5.0).sin() + 0.10 * (beat * 1.57).sin());
            sign.draw(shot, &points, &hang(sign, at, Quat::about(v3(0.0, 1.0, 0.0), 0.10), 1.15), 1.2, 0.75 + 0.4 * w.level, 1.0, 1, same);
            shot.light(at + v3(0.0, -0.3, -0.2), 3.6, tint(blend(CYAN, WARM, 0.5), 1.8));
        }
        for m in &self.moths {
            let Some(sign) = signs.get("butterfly") else { continue };
            let beat = (m.age * 7.5 + m.seed) % 4.0;
            let n = beat as usize;
            let order = [0, 1, 2, 1];
            let points = sign.bent(order[n % 4], order[(n + 1) % 4], beat.fract());
            let free = smoothstep(0.1, 1.2, m.age);
            let turn = Quat::yaw(free * (0.9 * noise1(w.t * 0.6 + m.seed) + 0.5 * m.way.x)) * Quat::about(v3(0.0, 1.0, 0.0), free * 0.35 * noise1(w.t * 0.8 - m.seed)) * Quat::about(v3(1.0, 0.0, 0.0), free * 0.5);
            let fade = smoothstep(0.0, 0.2, m.age) * smoothstep(0.0, 1.2, m.life - m.age);
            sign.draw(shot, &points, &hang(sign, m.at, turn, m.size), m.size * 1.3, fade * (0.75 + 0.5 * a.high), 1.0, 2, |_, c| blend(c, m.color, 0.35));
            best.push((0.9 * fade, m.at, tint(m.color, 1.1 * fade)));
        }
        best.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, at, c) in best.into_iter().take(3) {
            shot.light(at, 2.4, c);
        }
        for i in 0..14 {
            // Small stars of glass on the mesh, for the bright notes.
            let Some(sign) = signs.get("sparkle") else { break };
            let x = -10.0 + i as f32 * 1.85 + 0.6 * noise1(i as f32 * 5.1);
            if near(x) < 7.0 {
                let k = self.cat.glow() * (1.5 * w.band(0.55 + 0.03 * (i % 12) as f32) + 0.4 * w.key(i * 5)).min(1.4);
                let color = [GOLD, CYAN, [1.0, 0.8, 0.7], PINK][i % 4];
                sign.draw(shot, &sign.bent(0, 0, 0.0), &Place::new(v3(x, PLANE, 2.75 + 1.0 * noise1(i as f32 * 3.3 + 0.7)), Quat::default(), 0.75), 0.9, k, 1.0, 3, |_, _| color);
            }
        }
        for cat in &self.watchers {
            if (cat.at.x - shot.eye.at.x).abs() > 9.0 {
                continue;
            }
            let mut light = light_of(shot, cat.at + v3(0.0, -0.1, 0.25));
            let far = (mid - cat.at).len();
            let c = tint(WARM, 0.75 * power / (0.8 + 0.25 * far * far));
            // The big cat of light stands behind them.
            light[2] = blend(light[2], c, 0.75);
            let side = usize::from(mid.x < cat.at.x);
            light[side] = blend(light[side], c, 0.6);
            cat.draw(w, shot, &light, 0.4);
        }
        self.bits.draw(shot);
    }

    fn door(&self, _w: &World) -> Option<Door> {
        // Into the moon.
        Some(Door { at: MOON, face: v3(0.0, -1.0, 0.0), half: 0.62, water: Some(GOLD) })
    }
}
