//! Everything that floats, drips, burns or drifts: a small CPU particle system drawn as textured
//! quads. A few hundred live particles at most, so simulating them costs microseconds.

use std::f32::consts::{PI, TAU};

use super::actors::{CastFrame, StageEvent};
use super::director::{Cues, STRIKE_FALL_SECS, smoothstep};
use super::powers::{Bolt, Powers};
use super::rig::{V2, v2};

pub const FLOATS_PER_VERTEX: usize = 12;
const MAX_PARTICLES: usize = 2_400;
/// Sparks stop here, so they never crowd out lava, fire and smoke during an eruption.
const MAX_WITH_SPARKS: usize = 1_700;
pub const CRATER: V2 = v2(2076.0, 372.0);
/// The small volcano on the horizon.
pub const FAR_CRATER: V2 = v2(615.0, 855.0);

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
    Bolt = 10,
    /// A piece of a sound wave, flying towards `rot`.
    Wave = 11,
    /// A glow that dies down over its life.
    Flash = 12,
}

/// Draw slots between the sprite layers, back to front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Slot {
    /// The small volcano on the horizon, behind everybody.
    FarPeak,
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
pub const SLOTS: usize = 10;

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub kind: Kind,
    pub slot: Slot,
    pub pos: V2,
    pub vel: V2,
    pub gravity: f32,
    pub drag: f32,
    pub size: f32,
    pub grow: f32,
    pub rot: f32,
    pub spin: f32,
    pub age: f32,
    pub life: f32,
    seed: f32,
    /// Heat for fire/blob/bubble, "lit from below" for smoke. Embers above 1.5 use `color`.
    pub heat: f32,
    pub color: [f32; 4],
    /// Splashes when it falls back below this line.
    pub floor: f32,
    /// Drawn as a comet with a flame tail that also leaves smoke behind.
    pub trail: bool,
}

impl Particle {
    pub fn new(kind: Kind, slot: Slot, pos: V2, life: f32, size: f32) -> Self {
        Self {
            kind, slot, pos, vel: v2(0.0, 0.0), gravity: 0.0, drag: 0.0, size, grow: 0.0, rot: 0.0,
            spin: 0.0, age: 0.0, life, seed: 0.0, heat: 1.0, color: [1.0; 4], floor: f32::MAX, trail: false,
        }
    }
}

pub struct Rng(u32);

impl Rng {
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn signed(&mut self) -> f32 {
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
    far_smoke: Emitter,
    far_jet: Emitter,
    far_blobs: Emitter,
    far_bombs: Emitter,
    far_ash: Emitter,
    far_jet_small: Emitter,
    /// Charge of the ash cloud; discharges at one.
    far_storm: f32,
}

pub struct Particles {
    list: Vec<Particle>,
    bolts: Vec<Bolt>,
    powers: Powers,
    pub rng: Rng,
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
        Self { list: Vec::with_capacity(512), bolts: Vec::new(), powers: Powers::default(), rng: Rng(seed | 1), em: Emitters::default(), lava_spots }
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.list.len()
    }

    pub fn push(&mut self, mut p: Particle) {
        let room = if p.kind == Kind::Ember { MAX_WITH_SPARKS } else { MAX_PARTICLES };
        if self.list.len() < room {
            p.seed = self.rng.unit();
            self.list.push(p);
        }
    }

    pub fn bolt(&mut self, b: Bolt) {
        if b.color[3] > 0.004 {
            self.bolts.push(b);
        }
    }

    /// A jagged bolt with a few branches.
    #[allow(clippy::too_many_arguments)]
    pub fn lightning(&mut self, from: V2, to: V2, wide: f32, color: [f32; 4], life: f32, slot: Slot, tied: bool) {
        let points = self.jagged(from, to);
        let far = (to - from).len();
        for _ in 0..(far / 170.0) as usize {
            let i = (points.len() as f32 * self.rng.range(0.15, 0.80)) as usize;
            let way = (to - from).angle() + self.rng.signed() * 0.95;
            let end = points[i] + v2(way.cos(), way.sin()) * (far * self.rng.range(0.10, 0.26));
            let twig = self.jagged(points[i], end);
            self.bolt(Bolt { points: twig, wide: wide * 0.45, color: [color[0], color[1], color[2], color[3] * 0.6], slot, age: 0.0, life: life * 0.8, tied, string: false });
        }
        self.bolt(Bolt { points, wide, color, slot, age: 0.0, life, tied, string: false });
    }

    /// Moves everything that sticks to the guitar.
    pub fn pull(&mut self, by: V2) {
        for b in self.bolts.iter_mut().filter(|b| b.tied) {
            b.points.iter_mut().for_each(|p| *p = *p + by);
        }
    }

    /// Halves the line again and again, pushing every new corner aside.
    fn jagged(&mut self, from: V2, to: V2) -> Vec<V2> {
        let mut line = vec![from, to];
        let mut off = (to - from).len() * 0.13;
        while off > 1.5 && line.len() < 64 {
            let mut next = Vec::with_capacity(line.len() * 2);
            for w in line.windows(2) {
                let d = w[1] - w[0];
                let side = v2(-d.y, d.x) * (1.0 / d.len().max(1e-3));
                next.extend([w[0], w[0].lerp(w[1], 0.5) + side * (off * self.rng.signed())]);
            }
            next.push(to);
            line = next;
            off *= 0.52;
        }
        line
    }

    /// Lava bombs in the air that `hit` picks burst into sparks.
    pub fn shatter(&mut self, hit: impl Fn(V2) -> bool, color: [f32; 4]) {
        let mut broken = Vec::new();
        self.list.retain(|p| {
            let gone = p.kind == Kind::Blob && p.trail && matches!(p.slot, Slot::Air | Slot::Front) && hit(p.pos);
            if gone {
                broken.push((p.pos, p.vel, p.size));
            }
            !gone
        });
        for (at, vel, size) in broken {
            let mut ring = Particle::new(Kind::Ring, Slot::Plume, at, 0.45, size);
            ring.slot = Slot::Front;
            ring.grow = size * 9.0;
            ring.color = color;
            ring.rot = 1.0;
            self.push(ring);
            for i in 0..14 {
                let a = TAU * (i as f32 + self.rng.unit()) / 14.0;
                let mut e = Particle::new(Kind::Ember, Slot::Front, at, self.rng.range(0.5, 1.2), self.rng.range(2.2, 5.5));
                e.vel = v2(a.cos(), a.sin()) * self.rng.range(80.0, 420.0) + vel * 0.25;
                e.gravity = 520.0;
                e.drag = 1.2;
                if i % 3 == 0 {
                    e.heat = 2.0;
                    e.color = color;
                }
                self.push(e);
            }
        }
    }

    /// Ages the bolts; the ones made for a single frame are gone in the next.
    pub fn begin_frame(&mut self, dt: f32) {
        self.bolts.retain_mut(|b| {
            b.age += dt;
            b.age < b.life
        });
    }

    #[cfg(test)]
    pub fn bolts(&self) -> &[Bolt] {
        &self.bolts
    }

    #[cfg(test)]
    pub fn bombs(&self) -> usize {
        self.list.iter().filter(|p| p.kind == Kind::Blob && p.trail).count()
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
        self.begin_frame(dt);
        let mut powers = std::mem::take(&mut self.powers);
        powers.step(dt, cues, cast, self);
        self.powers = powers;
        self.emit_lava(dt, cues);
        self.emit_volcano(dt, cues);
        self.emit_far_volcano(dt, cues);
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
        for _ in 0..self.em.crater.take((3.0 + 3.0 * cues.energy + 9.0 * cues.omen) * (1.0 - env), dt) {
            let mut p = Particle::new(Kind::Smoke, Slot::Plume, CRATER + v2(self.rng.signed() * 70.0, -8.0), self.rng.range(3.5, 6.0), self.rng.range(34.0, 60.0));
            p.vel = v2(self.rng.range(4.0, 46.0), -self.rng.range(46.0, 96.0));
            p.grow = 34.0;
            p.rot = self.rng.range(0.0, TAU);
            p.spin = self.rng.signed() * 0.2;
            p.heat = 1.7;
            p.color = [0.34, 0.20, 0.19, 0.30];
            self.push(p);
        }
        for _ in 0..self.em.jet.take(5.0 * cues.loud * cues.kick + 14.0 * cues.omen, dt) {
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

    /// Same recipe as the main volcano, at a fifth of the size and strength.
    fn emit_far_volcano(&mut self, dt: f32, cues: &Cues) {
        let burst = cues.far_burst;
        for _ in 0..self.em.far_smoke.take(3.6 + 2.4 * cues.energy + 7.0 * burst, dt) {
            let side = self.rng.signed();
            let mut p = Particle::new(Kind::Smoke, Slot::FarPeak, FAR_CRATER + v2(side * 8.0, -2.0), self.rng.range(4.0, 6.5), self.rng.range(9.0, 14.0));
            // The wind bends the column to the right.
            p.vel = v2(self.rng.range(8.0, 22.0), -self.rng.range(24.0, 38.0) * (1.0 + 0.9 * burst));
            p.drag = 0.10;
            p.grow = self.rng.range(7.0, 11.0) * (1.0 + 0.4 * burst);
            p.rot = self.rng.range(0.0, TAU);
            p.spin = side * 0.25;
            p.heat = 0.9 + 0.5 * cues.energy + 0.6 * burst;
            p.color = [0.25, 0.18, 0.21, 0.62];
            self.push(p);
        }
        // Its own big eruption: a shock wave, a taller fire, a fan of bombs over the hills, and lightning
        // in the ash.
        let big = cues.far_eruption.map_or(0.0, |_| burst);
        if cues.strike.is_some_and(|(t, power)| power >= 1.0 && (STRIKE_FALL_SECS..STRIKE_FALL_SECS + dt * 1.001).contains(&t)) {
            for (size, grow, life) in [(16.0, 460.0, 0.9), (10.0, 270.0, 1.2)] {
                let mut p = Particle::new(Kind::Ring, Slot::FarPeak, FAR_CRATER, life, size);
                p.grow = grow;
                p.rot = 1.0;
                p.color = [1.0, 0.72, 0.46, 0.60];
                self.push(p);
            }
            for _ in 0..26 {
                self.far_bomb(1.25);
            }
        }
        for _ in 0..self.em.far_bombs.take(9.0 * big, dt) {
            self.far_bomb(1.0);
        }
        self.em.far_storm += dt * big * 1.7;
        if self.em.far_storm > 1.0 {
            self.em.far_storm = -0.5 * self.rng.unit();
            let from = FAR_CRATER + v2(self.rng.range(10.0, 90.0), -self.rng.range(120.0, 230.0));
            let to = from + v2(self.rng.signed() * 90.0, self.rng.range(30.0, 90.0));
            self.lightning(from, to, 2.6, [0.62, 0.66, 1.0, 0.75], 0.16, Slot::FarPeak, false);
        }
        let force = burst * (0.8 + 0.3 * cues.kick);
        for _ in 0..self.em.far_jet.take(210.0 * big * (0.8 + 0.3 * cues.kick), dt) {
            // The column of fire of the big one, three times as high.
            let spread = self.rng.signed();
            let mut p = Particle::new(Kind::Fire, Slot::FarPeak, FAR_CRATER + v2(spread * 9.0, 3.0), self.rng.range(0.55, 1.05), self.rng.range(3.6, 6.5));
            // Fastest in the middle: a spear, not a fan.
            let fast = 1.0 - 0.45 * spread.abs();
            p.vel = v2(spread * spread.abs() * 62.0, -self.rng.range(170.0, 520.0) * fast * (0.45 + 0.55 * big));
            p.gravity = 230.0;
            p.drag = 0.5;
            p.grow = 17.0;
            p.heat = 0.96;
            self.push(p);
        }
        for _ in 0..self.em.far_ash.take(9.0 * big, dt) {
            let s = self.rng.signed();
            let mut p = Particle::new(Kind::Smoke, Slot::FarPeak, FAR_CRATER + v2(s * 14.0, -16.0), self.rng.range(4.0, 6.5), self.rng.range(17.0, 28.0));
            p.vel = v2(26.0 + s * 46.0, -self.rng.range(75.0, 165.0));
            p.drag = 0.55;
            p.grow = self.rng.range(20.0, 34.0);
            p.rot = self.rng.range(0.0, TAU);
            p.spin = s * 0.35;
            p.heat = 1.3;
            p.color = [0.16, 0.10, 0.11, 0.62];
            self.push(p);
        }
        for _ in 0..self.em.far_jet_small.take(120.0 * force * (1.0 - 0.6 * big), dt) {
            let spread = self.rng.signed();
            let mut p = Particle::new(Kind::Fire, Slot::FarPeak, FAR_CRATER + v2(spread * 6.0, 2.0), self.rng.range(0.40, 0.80), self.rng.range(3.5, 6.0));
            p.vel = v2(spread * spread.abs() * 52.0, -self.rng.range(90.0, 230.0) * (0.55 + 0.45 * burst));
            p.gravity = 130.0;
            p.drag = 0.5;
            p.grow = 14.0;
            p.heat = 0.92;
            self.push(p);
        }
        let spits = self.em.far_blobs.take(26.0 * force + 5.0 * cues.loud * cues.kick, dt);
        for _ in 0..spits {
            let spread = self.rng.signed();
            let mut p = Particle::new(Kind::Blob, Slot::FarPeak, FAR_CRATER + v2(spread * 9.0, 0.0), 3.0, self.rng.range(1.6, 3.4));
            p.vel = v2(spread * 75.0, -self.rng.range(70.0, 130.0 + 90.0 * burst));
            p.gravity = 190.0;
            p.floor = FAR_CRATER.y + 8.0 + 70.0 * spread.abs() * self.rng.unit();
            self.push(p);
        }
        if burst > 0.01 {
            let mut g = Particle::new(Kind::Glow, Slot::FarPeak, FAR_CRATER + v2(0.0, -14.0), dt * 1.01, 130.0);
            g.color = [1.0, 0.38, 0.10, 0.42 * burst];
            self.push(g);
        }
    }

    /// A lava bomb of the small volcano: drags a flame and lands on its slopes or behind the hills.
    fn far_bomb(&mut self, power: f32) {
        let s = self.rng.signed();
        let mut p = Particle::new(Kind::Blob, Slot::FarPeak, FAR_CRATER + v2(s * 7.0, -3.0), 4.0, self.rng.range(2.2, 4.8));
        p.vel = v2(s * 170.0, -self.rng.range(150.0, 370.0)) * power;
        p.gravity = 260.0;
        p.trail = true;
        p.floor = FAR_CRATER.y + 30.0 + 75.0 * self.rng.unit();
        self.push(p);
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
            if slot == Slot::FarPeak {
                if size > 2.4 {
                    let mut g = Particle::new(Kind::Flash, slot, at, 0.35, size * 6.0);
                    g.color = [1.0, 0.45, 0.14, 0.5];
                    self.push(g);
                }
                continue;
            }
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
            let mut e = Particle::new(Kind::Ember, slot, from, self.rng.range(0.5, 1.1), (size * 0.3).clamp(if slot == Slot::FarPeak { 0.8 } else { 1.8 }, 4.5));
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
                        let slow = if p.slot == Slot::FarPeak { 60.0 } else { 170.0 };
                        let long = wide * (1.0 + (speed / slow).min(5.0) * smoothstep(0.0, 0.30, p.age));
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
                    Kind::Fire if p.slot == Slot::FarPeak => {
                        let speed = p.vel.len().max(1.0);
                        let dir = p.vel * (1.0 / speed);
                        quad(out, p, dir * (p.size * (1.0 + (speed / 95.0).min(2.2))), v2(-dir.y, dir.x) * p.size);
                    }
                    Kind::Bubble => quad(out, p, v2(p.size * 1.6, 0.0), v2(0.0, p.size * 1.3)),
                    Kind::Ring if p.slot == Slot::Plume || p.rot > 0.0 => quad(out, p, v2(p.size, 0.0), v2(0.0, p.size * 0.8)),
                    Kind::Ring => quad(out, p, v2(p.size, 0.0), v2(0.0, p.size * 0.32)),
                    Kind::Wave => crescent(out, p, v2(c, s), v2(-s, c)),
                    _ => quad(out, p, v2(c, s) * p.size, v2(-s, c) * p.size),
                }
            }
            for b in self.bolts.iter().filter(|b| b.slot as usize == slot) {
                bolt(out, b);
            }
            if slot == Slot::FrontShadow as usize {
                cable(out, &cast.cable, &cast.cable_glow);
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

/// Only the part of a wave's circle that is visible.
fn crescent(out: &mut Vec<f32>, p: &Particle, ahead: V2, side: V2) {
    let age = (p.age / p.life).clamp(0.0, 1.0);
    let [r, g, b, a] = p.color;
    for (u, v) in [(0.30f32, -0.82f32), (1.0, -0.82), (1.0, 0.82), (0.30, 0.82)] {
        let at = p.pos + ahead * (u * p.size) + side * (v * p.size);
        out.extend_from_slice(&[at.x, at.y, u, v, f32::from(p.kind as u8), age, p.seed, p.heat, r, g, b, a]);
    }
}

/// Quads along a line, `half` wide on both sides. `info` gives kind, age, seed, heat of a piece.
fn ribbon(out: &mut Vec<f32>, pts: &[V2], half: impl Fn(usize) -> f32, info: impl Fn(usize) -> [f32; 4], color: [f32; 4]) {
    let normal = |i: usize| {
        let d = pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)];
        let l = d.len().max(1e-3);
        v2(-d.y / l, d.x / l) * half(i)
    };
    for i in 0..pts.len().saturating_sub(1) {
        let (a, b, na, nb) = (pts[i], pts[i + 1], normal(i), normal(i + 1));
        let ([k, age, seed, heat], [r, g, bl, al]) = (info(i), color);
        for (at, v) in [(a - na, -1.0f32), (b - nb, -1.0), (b + nb, 1.0), (a + na, 1.0)] {
            out.extend_from_slice(&[at.x, at.y, 0.0, v, k, age, seed, heat, r, g, bl, al]);
        }
    }
}

fn cable(out: &mut Vec<f32>, pts: &[V2], glow: &[f32]) {
    let last = pts.len().max(2) - 1;
    let light = |i: usize| glow.get(i * glow.len() / last).copied().unwrap_or(0.0);
    ribbon(out, pts, |_| 3.4, |i| [f32::from(Kind::Cable as u8), 0.0, 0.0, light(i)], [0.05, 0.04, 0.06, 1.0]);
}

fn bolt(out: &mut Vec<f32>, b: &Bolt) {
    let n = b.points.len() as f32;
    // The glow is three times as wide as the bolt, which gets thinner towards its end.
    ribbon(out, &b.points, |i| b.wide * 3.0 * (1.0 - 0.45 * i as f32 / n), |_| [f32::from(Kind::Bolt as u8), b.age / b.life, 0.0, f32::from(u8::from(b.string))], b.color);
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
