//! Everything that floats, drips, burns or drifts: a small CPU particle system drawn as textured
//! quads. A few hundred live particles at most, so simulating them costs microseconds.

use std::f32::consts::{PI, TAU};

use super::actors::{CastFrame, StageEvent};
use super::director::{Cues, smoothstep};
use super::rig::{V2, v2};

pub const FLOATS_PER_VERTEX: usize = 12;
const MAX_PARTICLES: usize = 1_700;
pub const CRATER: V2 = v2(2076.0, 372.0);

/// Must match the `KIND_*` constants in `particle.frag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    Ember = 0,
    Smoke = 1,
    Fire = 2,
    Blob = 3,
    Bubble = 4,
    Ring = 5,
    Shadow = 6,
    Glow = 7,
    Cable = 8,
    Comet = 9,
}

/// Draw slots between the sprite layers, back to front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Slot {
    /// Ash and dragon fire that belong behind the eruption plume.
    FarFire,
    Plume,
    Air,
    LakeBack,
    LakeFront,
    GroundShadow,
    Dust,
    FrontShadow,
    Front,
}
pub const SLOTS: usize = 9;

#[derive(Debug, Clone, Copy)]
struct Particle {
    kind: Kind,
    slot: Slot,
    pos: V2,
    vel: V2,
    gravity: f32,
    drag: f32,
    size: f32,
    grow: f32,
    rot: f32,
    spin: f32,
    age: f32,
    life: f32,
    seed: f32,
    /// Heat for fire/blob/bubble, "lit from below" for smoke.
    heat: f32,
    color: [f32; 4],
    /// Splashes when it falls back below this line.
    floor: f32,
    /// Drawn as a comet with a flame tail that also leaves smoke behind.
    trail: bool,
}

impl Particle {
    fn new(kind: Kind, slot: Slot, pos: V2, life: f32, size: f32) -> Self {
        Self {
            kind, slot, pos, vel: v2(0.0, 0.0), gravity: 0.0, drag: 0.0, size, grow: 0.0, rot: 0.0,
            spin: 0.0, age: 0.0, life, seed: 0.0, heat: 1.0, color: [1.0; 4], floor: f32::MAX, trail: false,
        }
    }
}

struct Rng(u32);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

/// Turns a rate per second into whole spawns, carrying the remainder.
#[derive(Default, Clone, Copy)]
struct Emitter(f32);

impl Emitter {
    fn take(&mut self, rate: f32, dt: f32) -> usize {
        self.0 += rate * dt;
        let n = self.0.floor().max(0.0);
        self.0 -= n;
        n as usize
    }
}

#[derive(Default)]
struct Emitters {
    bubbles: Emitter,
    drops: Emitter,
    vapor: Emitter,
    ground_vapor: Emitter,
    crater: Emitter,
    embers: Emitter,
    jet: Emitter,
    fountain: Emitter,
    ash: Emitter,
    bombs: Emitter,
    rain: Emitter,
    fire: Emitter,
    waist: Emitter,
}

pub struct Particles {
    list: Vec<Particle>,
    rng: Rng,
    em: Emitters,
    lava_spots: Vec<V2>,
}

/// Apparent size of things on the lava: tiny at the horizon, full size at the bottom edge.
fn depth_scale(y: f32) -> f32 {
    0.22 + 1.0 * ((y - 1010.0) / 560.0).clamp(0.0, 1.1)
}

fn slot_for_lava(y: f32) -> Slot {
    if y > 1330.0 { Slot::Front } else if y > 1010.0 { Slot::LakeFront } else { Slot::LakeBack }
}

impl Particles {
    pub fn new(seed: u32, lava_spots: Vec<V2>) -> Self {
        Self { list: Vec::with_capacity(512), rng: Rng(seed | 1), em: Emitters::default(), lava_spots }
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.list.len()
    }

    fn push(&mut self, mut p: Particle) {
        if self.list.len() < MAX_PARTICLES {
            p.seed = self.rng.unit();
            self.list.push(p);
        }
    }

    fn lava_spot(&mut self) -> V2 {
        if self.lava_spots.is_empty() {
            return v2(1280.0, 1300.0);
        }
        // Prefer spots the control deck doesn't cover: retry once when hitting the middle.
        let mut pick = v2(0.0, 0.0);
        for _ in 0..2 {
            let i = (self.rng.unit() * self.lava_spots.len() as f32) as usize;
            pick = self.lava_spots[i.min(self.lava_spots.len() - 1)];
            if !(840.0..1720.0).contains(&pick.x) || pick.y < 1130.0 {
                break;
            }
        }
        pick + v2(12.0 * self.rng.signed(), 6.0 * self.rng.signed())
    }

    fn droplet(&mut self, at: V2, vel: V2, size: f32, slot: Slot) {
        let mut p = Particle::new(Kind::Blob, slot, at, 4.0, size);
        p.vel = vel;
        p.gravity = 950.0;
        p.floor = at.y + 2.0;
        p.trail = size > 16.0;
        self.push(p);
    }

    fn ripple(&mut self, at: V2, size: f32, slot: Slot) {
        let mut p = Particle::new(Kind::Ring, slot, at, 0.9, size * 0.4);
        p.grow = size * 2.2;
        p.color = [1.0, 0.72, 0.28, 0.75];
        self.push(p);
    }

    fn splash(&mut self, at: V2, power: f32, slot: Slot) {
        let k = depth_scale(at.y).max(0.5);
        self.ripple(at, 60.0 * power * k, slot);
        for _ in 0..(5.0 + 11.0 * power) as usize {
            let (s, u) = (self.rng.signed(), self.rng.unit());
            let vel = v2(s * 260.0 * power, -(180.0 + 420.0 * u) * (0.5 + 0.6 * power)) * k;
            let size = self.rng.range(3.5, 11.0) * k * (0.7 + 0.4 * power);
            self.droplet(at + v2(s * 26.0 * power, 0.0), vel, size, slot);
        }
        for _ in 0..(2.0 + 5.0 * power) as usize {
            let mut p = Particle::new(Kind::Fire, slot, at + v2(self.rng.signed() * 44.0 * power, -6.0), self.rng.range(0.35, 0.7), 26.0 * k * (0.6 + power));
            p.vel = v2(self.rng.signed() * 60.0, -self.rng.range(90.0, 260.0) * power) * k;
            p.grow = 60.0 * k;
            p.spin = self.rng.signed();
            self.push(p);
        }
    }

    fn vapor(&mut self, at: V2, k: f32, slot: Slot, heat: f32, alpha: f32) {
        let life = self.rng.range(2.8, 5.2);
        let mut p = Particle::new(Kind::Smoke, slot, at, life, self.rng.range(34.0, 70.0) * k);
        let side = self.rng.signed();
        p.vel = v2(side * 46.0, -self.rng.range(34.0, 86.0)) * k.max(0.45);
        p.grow = self.rng.range(34.0, 62.0) * k;
        p.rot = self.rng.range(0.0, TAU);
        p.spin = side * 0.25;
        p.heat = heat;
        let t = self.rng.unit();
        p.color = [0.60 + 0.12 * t, 0.50 + 0.08 * t, 0.54 + 0.06 * t, alpha];
        self.push(p);
    }

    fn dust(&mut self, at: V2, power: f32, slot: Slot) {
        for _ in 0..(2.0 + 4.0 * power) as usize {
            let side = self.rng.signed();
            let life = self.rng.range(0.7, 1.5);
            let mut p = Particle::new(Kind::Smoke, slot, at + v2(side * 34.0, -4.0), life, self.rng.range(12.0, 24.0));
            p.vel = v2(side * self.rng.range(40.0, 130.0), -self.rng.range(8.0, 46.0));
            p.drag = 2.2;
            p.grow = self.rng.range(34.0, 66.0) * (0.6 + 0.5 * power);
            p.rot = self.rng.range(0.0, TAU);
            p.spin = side;
            p.heat = 0.25;
            p.color = [0.58, 0.45, 0.43, 0.26 + 0.20 * power.min(1.0)];
            self.push(p);
        }
    }

    pub fn step(&mut self, dt: f32, cues: &Cues, cast: &CastFrame) {
        for ev in &cast.events {
            match *ev {
                StageEvent::Dust { at, power } => {
                    let slot = if at.y > 1235.0 { Slot::FrontShadow } else { Slot::Dust };
                    self.dust(at, power, slot);
                }
                StageEvent::LavaSplash { at, power } => self.splash(at, power, Slot::LakeFront),
                StageEvent::LavaThrow { at, vel, size } => {
                    let mut p = Particle::new(Kind::Blob, Slot::LakeFront, at, 5.0, size);
                    p.vel = vel;
                    p.gravity = 950.0;
                    p.trail = true;
                    p.floor = self.rng.range(1030.0, 1130.0);
                    self.push(p);
                }
                StageEvent::Shake(_) => {}
            }
        }
        self.emit_lava(dt, cues);
        self.emit_volcano(dt, cues);
        if let Some((at, out)) = cast.golem_waist {
            // Boiling lava collar hides where the body meets the surface.
            for _ in 0..self.em.waist.take(26.0 * out, dt) {
                let s = self.rng.signed();
                let slot = if self.rng.unit() < 0.35 { Slot::LakeBack } else { Slot::LakeFront };
                let mut p = Particle::new(Kind::Fire, slot, at + v2(s * 120.0, 4.0 + 10.0 * (1.0 - s * s)), self.rng.range(0.5, 1.0), self.rng.range(20.0, 40.0));
                p.vel = v2(s * 30.0, -self.rng.range(50.0, 150.0));
                p.grow = 18.0;
                p.spin = s * 1.5;
                p.heat = 0.85;
                self.push(p);
            }
        }
        if let Some(f) = cast.fire {
            let slot = if f.far { Slot::FarFire } else { Slot::Air };
            for _ in 0..self.em.fire.take(105.0 * f.power, dt) {
                let a = f.angle + 0.10 * self.rng.signed();
                let speed = self.rng.range(760.0, 1_020.0) * f.scale;
                let mut p = Particle::new(Kind::Fire, slot, f.at, self.rng.range(0.50, 0.82), 11.0 * f.scale);
                // Spread births along the frame so the stream has no gaps at low frame rates.
                let lead = self.rng.unit() * dt;
                p.vel = v2(a.cos(), a.sin()) * speed;
                p.pos = p.pos + p.vel * lead;
                p.drag = 0.8;
                p.gravity = -190.0;
                p.grow = 128.0 * f.scale;
                p.rot = self.rng.range(0.0, TAU);
                p.spin = self.rng.signed() * 2.5;
                self.push(p);
                if self.rng.unit() < 0.22 {
                    let mut e = Particle::new(Kind::Ember, slot, f.at, self.rng.range(0.7, 1.5), self.rng.range(3.0, 6.0));
                    e.vel = v2(a.cos(), a.sin()) * (speed * 0.8) + v2(self.rng.signed(), self.rng.signed()) * 90.0;
                    e.gravity = 220.0;
                    e.drag = 0.9;
                    self.push(e);
                }
            }
            let mut g = Particle::new(Kind::Glow, slot, f.at + v2(f.angle.cos(), f.angle.sin()) * (70.0 * f.scale), dt * 1.01, 210.0 * f.scale);
            g.color = [1.0, 0.45, 0.12, 0.34 * f.power];
            self.push(g);
        }
        self.integrate(dt);
    }

    fn emit_lava(&mut self, dt: f32, cues: &Cues) {
        let e = cues.energy;
        for _ in 0..self.em.bubbles.take(7.0 + 11.0 * e, dt) {
            let at = self.lava_spot();
            let k = depth_scale(at.y);
            let life = self.rng.range(0.9, 2.0);
            let size = self.rng.range(9.0, 34.0) * k;
            self.push(Particle::new(Kind::Bubble, slot_for_lava(at.y), at, life, size));
        }
        // Spurts leap out of the lava and fall back; kicks and hits make them jump together.
        let bursts = self.em.drops.take(5.0 + 16.0 * e, dt)
            + usize::from(cues.kick_now) * (2.0 + 5.0 * cues.loud) as usize
            + if cues.snare_now { (3.0 * cues.loud) as usize } else { 0 };
        for _ in 0..bursts {
            let at = self.lava_spot();
            let k = depth_scale(at.y);
            let n = 1 + (self.rng.unit() * (1.0 + 4.0 * e)) as usize;
            for _ in 0..n {
                let vel = v2(self.rng.signed() * 90.0, -self.rng.range(170.0, 330.0 + 330.0 * e)) * k.max(0.4);
                let size = self.rng.range(3.0, 10.0) * k;
                self.droplet(at, vel, size, slot_for_lava(at.y));
            }
        }
        for _ in 0..self.em.vapor.take(12.0 + 10.0 * e, dt) {
            let at = self.lava_spot();
            let k = 0.45 + depth_scale(at.y);
            self.vapor(at, k, slot_for_lava(at.y), 0.75, 0.17);
        }
        // Ground steam: seeps out of the rock on both shores, behind and in front of people.
        for _ in 0..self.em.ground_vapor.take(9.0 + 5.0 * e, dt) {
            let left = self.rng.unit() < 0.5;
            let x = if left { self.rng.range(-20.0, 860.0) } else { self.rng.range(1740.0, 2580.0) };
            let (y, slot) = if self.rng.unit() < 0.5 {
                (self.rng.range(1090.0, 1215.0), Slot::GroundShadow)
            } else {
                (self.rng.range(1270.0, 1420.0), Slot::Front)
            };
            self.vapor(v2(x, y), 1.25, slot, 0.30, 0.14);
        }
        for _ in 0..self.em.embers.take(9.0 + 26.0 * e, dt) {
            let at = self.lava_spot();
            let mut p = Particle::new(Kind::Ember, if at.y > 1200.0 { Slot::Front } else { Slot::LakeFront }, at, self.rng.range(1.8, 4.2), self.rng.range(1.8, 4.6));
            p.vel = v2(self.rng.signed() * 34.0, -self.rng.range(60.0, 190.0));
            p.gravity = -14.0;
            self.push(p);
        }
    }

    fn emit_volcano(&mut self, dt: f32, cues: &Cues) {
        let env = cues.eruption_env;
        for _ in 0..self.em.crater.take((3.0 + 3.0 * cues.energy) * (1.0 - env), dt) {
            let mut p = Particle::new(Kind::Smoke, Slot::Plume, CRATER + v2(self.rng.signed() * 70.0, -8.0), self.rng.range(3.5, 6.0), self.rng.range(34.0, 60.0));
            p.vel = v2(self.rng.range(4.0, 46.0), -self.rng.range(46.0, 96.0));
            p.grow = 34.0;
            p.rot = self.rng.range(0.0, TAU);
            p.spin = self.rng.signed() * 0.2;
            p.heat = 1.7;
            p.color = [0.34, 0.20, 0.19, 0.30];
            self.push(p);
        }
        for _ in 0..self.em.jet.take(5.0 * cues.loud * cues.kick, dt) {
            let at = CRATER + v2(self.rng.signed() * 60.0, 0.0);
            let vel = v2(self.rng.signed() * 120.0, -self.rng.range(180.0, 380.0));
            let mut p = Particle::new(Kind::Blob, Slot::Plume, at, 2.5, self.rng.range(3.0, 7.0));
            p.vel = vel;
            p.gravity = 520.0;
            p.floor = at.y + 30.0;
            self.push(p);
        }
        if env <= 0.01 {
            return;
        }
        if cues.eruption_now {
            for (size, grow, life) in [(60.0, 1_500.0, 1.1), (40.0, 980.0, 1.5)] {
                let mut p = Particle::new(Kind::Ring, Slot::Plume, CRATER, life, size);
                p.grow = grow;
                p.color = [1.0, 0.70, 0.40, 0.55];
                self.push(p);
            }
        }
        let t = cues.eruption.unwrap_or(0.0);
        let force = (1.0 - smoothstep(4.5, 8.5, t)) * (0.82 + 0.18 * (t * 9.0).sin() + 0.3 * cues.kick);
        // The mountain itself lights up.
        for (size, a) in [(560.0, 0.20), (240.0, 0.26)] {
            let mut g = Particle::new(Kind::Glow, Slot::Plume, CRATER + v2(0.0, -60.0), dt * 1.01, size * (0.9 + 0.2 * force));
            g.color = [1.0, 0.36, 0.08, a * env];
            self.push(g);
        }
        for _ in 0..self.em.jet.take(175.0 * force, dt) {
            let spread = self.rng.signed();
            let a = -PI * 0.5 + 0.50 * spread * spread.abs();
            let speed = self.rng.range(520.0, 1_250.0) * (1.0 - 0.30 * spread.abs()) * (0.75 + 0.35 * force);
            let mut p = Particle::new(Kind::Fire, Slot::Plume, CRATER + v2(spread * 42.0, 6.0), self.rng.range(0.50, 0.95), self.rng.range(22.0, 40.0));
            p.vel = v2(a.cos(), a.sin()) * speed;
            p.gravity = 620.0;
            p.drag = 0.5;
            p.grow = 84.0;
            self.push(p);
        }
        // Fountain: streaks of lava shooting almost straight up and raining back on the slopes.
        for _ in 0..self.em.fountain.take(46.0 * force, dt) {
            let spread = self.rng.signed();
            let mut p = Particle::new(Kind::Blob, Slot::Plume, CRATER + v2(spread * 56.0, 4.0), 3.0, self.rng.range(5.0, 12.0));
            p.vel = v2(spread * 330.0 + 60.0 * self.rng.signed(), -self.rng.range(430.0, 900.0));
            p.gravity = 900.0;
            p.trail = true;
            p.floor = CRATER.y + 40.0 + 380.0 * self.rng.unit() * spread.abs();
            self.push(p);
        }
        for _ in 0..self.em.ash.take(20.0 * env, dt) {
            let s = self.rng.signed();
            let mut p = Particle::new(Kind::Smoke, Slot::FarFire, CRATER + v2(s * 60.0, -30.0), self.rng.range(4.2, 7.2), self.rng.range(60.0, 100.0));
            p.vel = v2(s * 260.0 + 20.0, -self.rng.range(260.0, 600.0));
            p.drag = 0.95;
            p.gravity = -26.0;
            p.grow = self.rng.range(66.0, 112.0);
            p.rot = self.rng.range(0.0, TAU);
            p.spin = self.rng.signed() * 0.45;
            p.heat = 1.1;
            p.color = [0.15, 0.085, 0.09, 0.72];
            self.push(p);
        }
        for _ in 0..self.em.bombs.take(17.0 * force, dt) {
            let mut p = Particle::new(Kind::Blob, Slot::Air, CRATER + v2(self.rng.signed() * 50.0, -10.0), 6.0, self.rng.range(7.0, 21.0));
            p.vel = v2(self.rng.signed() * 760.0 - 90.0, -self.rng.range(420.0, 1_050.0));
            p.gravity = 780.0;
            p.trail = true;
            p.floor = self.rng.range(1_020.0, 1_520.0);
            self.push(p);
        }
        for _ in 0..self.em.rain.take(46.0 * env, dt) {
            let mut p = Particle::new(Kind::Ember, Slot::Front, v2(self.rng.range(-50.0, 2_610.0), self.rng.range(-60.0, 700.0)), self.rng.range(2.0, 4.5), self.rng.range(1.8, 5.0));
            p.vel = v2(-self.rng.range(20.0, 120.0), self.rng.range(70.0, 210.0));
            p.gravity = 20.0;
            self.push(p);
        }
    }

    fn integrate(&mut self, dt: f32) {
        let mut splashes: Vec<(V2, f32, Slot)> = Vec::new();
        let mut trails: Vec<(V2, V2, f32, Slot)> = Vec::new();
        let rng = &mut self.rng;
        self.list.retain_mut(|p| {
            p.age += dt;
            p.vel.y += p.gravity * dt;
            p.vel = p.vel * (-p.drag * dt).exp();
            if p.kind == Kind::Ember {
                // Embers flutter in the rising air.
                p.vel.x += 90.0 * dt * ((p.age * 3.1 + p.seed * TAU).sin() + (p.age * 1.3 + p.seed * 17.0).sin());
            }
            p.pos = p.pos + p.vel * dt;
            p.size += p.grow * dt;
            p.rot += p.spin * dt;
            if p.kind == Kind::Blob && p.vel.y > 0.0 && p.pos.y > p.floor {
                splashes.push((v2(p.pos.x, p.floor), p.size, p.slot));
                return false;
            }
            if p.trail && rng.unit() < dt * p.vel.len() / (p.size * 3.0) {
                trails.push((p.pos, p.vel, p.size, p.slot));
            }
            if p.age < p.life {
                return true;
            }
            if p.kind == Kind::Bubble {
                splashes.push((p.pos, -p.size, p.slot));
            }
            false
        });
        for (at, size, slot) in splashes {
            if slot == Slot::Plume {
                // Landed on rock: bursts into sparks, nothing to ripple there.
                for _ in 0..3 {
                    let mut e = Particle::new(Kind::Ember, slot, at, self.rng.range(0.3, 0.7), self.rng.range(2.0, 4.0));
                    e.vel = v2(self.rng.signed() * 130.0, -self.rng.range(40.0, 190.0));
                    e.gravity = 420.0;
                    self.push(e);
                }
                continue;
            }
            let popped = size < 0.0;
            let size = size.abs();
            self.ripple(at, size * if popped { 1.3 } else { 2.2 }, if popped { slot } else { slot_for_lava(at.y) });
            let n = if popped { 3 + (size * 0.14) as usize } else { usize::from(size > 9.0) * 3 };
            for _ in 0..n {
                let vel = v2(self.rng.signed() * 80.0, -self.rng.range(90.0, 260.0)) * (0.35 + size * 0.022);
                let drop = size * self.rng.range(0.10, 0.22);
                let from = at + v2(self.rng.signed() * size * 0.5, 0.0);
                self.droplet(from, vel, drop.max(1.6), slot);
            }
        }
        for (at, vel, size, slot) in trails {
            let from = at - vel * self.rng.range(0.05, 0.15);
            let mut e = Particle::new(Kind::Ember, slot, from, self.rng.range(0.5, 1.1), (size * 0.3).clamp(1.8, 4.5));
            e.vel = vel * 0.35 + v2(self.rng.signed(), self.rng.signed()) * 60.0;
            e.gravity = 260.0;
            self.push(e);
        }
    }

    /// Writes quads for all slots into `out` and returns per-slot `(first_quad, count)`.
    pub fn build(&self, cast: &CastFrame, out: &mut Vec<f32>) -> [(i32, i32); SLOTS] {
        out.clear();
        let mut ranges = [(0, 0); SLOTS];
        for (slot, range) in ranges.iter_mut().enumerate() {
            let first = out.len() / (4 * FLOATS_PER_VERTEX);
            if slot == Slot::GroundShadow as usize || slot == Slot::FrontShadow as usize {
                let front = slot == Slot::FrontShadow as usize;
                for s in &cast.sprites {
                    if let Some((at, w)) = s.shadow.filter(|_| (s.layer == super::actors::Layer::Front) == front) {
                        let mut p = Particle::new(Kind::Shadow, Slot::GroundShadow, at, 1.0, w);
                        p.color = [0.03, 0.01, 0.03, 0.55];
                        quad(out, &p, v2(w, 0.0), v2(0.0, w * 0.17));
                    }
                }
            }
            for p in self.list.iter().filter(|p| p.slot as usize == slot) {
                let (s, c) = p.rot.sin_cos();
                match p.kind {
                    Kind::Blob if p.trail => {
                        let speed = p.vel.len().max(1.0);
                        let dir = p.vel * (1.0 / speed);
                        let wide = p.size * 1.8;
                        // The tail grows out of the crater instead of popping in at full length.
                        let long = wide * (1.0 + (speed / 170.0).min(5.0) * smoothstep(0.0, 0.30, p.age));
                        let mut q = *p;
                        q.kind = Kind::Comet;
                        q.color[0] = long / wide;
                        q.heat = p.life;
                        q.pos = p.pos - dir * (long - wide);
                        quad(out, &q, dir * long, v2(-dir.y, dir.x) * wide);
                    }
                    // Stretched along the flight path.
                    Kind::Ember | Kind::Blob => {
                        let speed = p.vel.len().max(1.0);
                        let dir = p.vel * (1.0 / speed);
                        let long = p.size * (1.0 + (speed / 420.0).min(1.6));
                        let glow = if p.kind == Kind::Ember { 2.6 } else { 1.9 };
                        quad(out, p, dir * (long * glow), v2(-dir.y, dir.x) * (p.size * glow));
                    }
                    // The jet stays streaky while it is fast and rounds off as it slows down.
                    Kind::Fire if p.slot == Slot::Plume => {
                        let speed = p.vel.len().max(1.0);
                        let dir = p.vel * (1.0 / speed);
                        quad(out, p, dir * (p.size * (1.0 + (speed / 520.0).min(1.5))), v2(-dir.y, dir.x) * p.size);
                    }
                    Kind::Bubble => quad(out, p, v2(p.size * 1.6, 0.0), v2(0.0, p.size * 1.3)),
                    Kind::Ring if p.slot == Slot::Plume => quad(out, p, v2(p.size, 0.0), v2(0.0, p.size * 0.8)),
                    Kind::Ring => quad(out, p, v2(p.size, 0.0), v2(0.0, p.size * 0.32)),
                    _ => quad(out, p, v2(c, s) * p.size, v2(-s, c) * p.size),
                }
            }
            if slot == Slot::FrontShadow as usize {
                cable(out, &cast.cable);
            }
            let end = out.len() / (4 * FLOATS_PER_VERTEX);
            *range = (first as i32, (end - first) as i32);
        }
        ranges
    }
}

fn quad(out: &mut Vec<f32>, p: &Particle, ax: V2, ay: V2) {
    let age = (p.age / p.life).clamp(0.0, 1.0);
    for (u, v) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let at = p.pos + ax * u + ay * v;
        let [r, g, b, a] = p.color;
        out.extend_from_slice(&[at.x, at.y, u, v, f32::from(p.kind as u8), age, p.seed, p.heat, r, g, b, a]);
    }
}

fn cable(out: &mut Vec<f32>, pts: &[V2]) {
    let normal = |i: usize| {
        let d = pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)];
        let l = d.len().max(1e-3);
        v2(-d.y / l, d.x / l) * 3.4
    };
    for i in 0..pts.len().saturating_sub(1) {
        let (a, b, na, nb) = (pts[i], pts[i + 1], normal(i), normal(i + 1));
        for (at, v) in [(a - na, -1.0f32), (b - nb, -1.0), (b + nb, 1.0), (a + na, 1.0)] {
            out.extend_from_slice(&[at.x, at.y, 0.0, v, f32::from(Kind::Cable as u8), 0.0, 0.0, 0.0, 0.05, 0.04, 0.06, 1.0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particle_count_is_bounded_and_lava_falls_back() {
        let spots = (0..40).map(|i| v2(60.0 * i as f32, 1_400.0)).collect();
        let mut fx = Particles::new(9, spots);
        let cast = CastFrame::default();
        let mut verts = Vec::new();
        for i in 0..60 * 14 {
            let t = i as f32 / 60.0;
            let cues = Cues {
                energy: 1.0, loud: 1.0, kick: 1.0, kick_now: i % 12 == 0, snare_now: i % 24 == 0,
                eruption: (t < 11.0).then_some(t), eruption_env: if t < 8.0 { 1.0 } else { 0.0 },
                eruption_now: i == 0, ..Default::default()
            };
            fx.step(1.0 / 60.0, &cues, &cast);
            assert!(fx.len() <= MAX_PARTICLES);
            assert!(fx.list.iter().filter(|p| p.kind == Kind::Blob).all(|p| p.pos.y < 1_620.0));
            let ranges = fx.build(&cast, &mut verts);
            let quads: i32 = ranges.iter().map(|r| r.1).sum();
            assert_eq!(verts.len(), quads as usize * 4 * FLOATS_PER_VERTEX);
            assert!(verts.iter().all(|v| v.is_finite()));
        }
    }
}
