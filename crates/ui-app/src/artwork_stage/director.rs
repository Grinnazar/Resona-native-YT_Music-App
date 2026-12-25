//! World director: camera, palette mood, lava pressure, eruptions, storm, pyro and loose particles.

use super::audio::Feel;
use super::frame::*;
use super::math::*;

/// Colour mood of a track: picked from its seed, then tinted by the album palette.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    pub moon: V3,
    pub zenith: V3,
    pub horizon: V3,
    pub fog: V3,
    pub bolt: V3,
    pub stars: f32,
}

const MOODS: [Mood; 4] = [
    // Storm teal
    Mood {
        moon: v3(0.36, 0.74, 0.92),
        zenith: v3(0.006, 0.022, 0.036),
        horizon: v3(0.040, 0.078, 0.098),
        fog: v3(0.050, 0.120, 0.145),
        bolt: v3(0.62, 0.62, 1.30),
        stars: 0.8,
    },
    // Blood moon over indigo
    Mood {
        moon: v3(1.05, 0.40, 0.22),
        zenith: v3(0.012, 0.012, 0.040),
        horizon: v3(0.066, 0.040, 0.090),
        fog: v3(0.066, 0.062, 0.140),
        bolt: v3(0.45, 0.85, 1.25),
        stars: 1.0,
    },
    // Violet rite
    Mood {
        moon: v3(0.70, 0.55, 1.05),
        zenith: v3(0.015, 0.010, 0.036),
        horizon: v3(0.090, 0.046, 0.104),
        fog: v3(0.090, 0.064, 0.150),
        bolt: v3(0.95, 0.50, 1.25),
        stars: 0.9,
    },
    // Verdigris dawn
    Mood {
        moon: v3(0.70, 0.92, 0.62),
        zenith: v3(0.005, 0.022, 0.026),
        horizon: v3(0.080, 0.090, 0.056),
        fog: v3(0.056, 0.115, 0.095),
        bolt: v3(0.50, 1.10, 0.95),
        stars: 0.6,
    },
];

#[derive(Clone, Copy, Debug, Default)]
struct Bolt {
    top: V3,
    bot: V3,
    age: f32,
    life: f32,
    seed: u32,
    power: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub p: V3,
    pub v: V3,
    pub r: f32,
    pub grow: f32,
    pub age: f32,
    pub life: f32,
    pub gravity: f32,
    pub drag: f32,
    pub color: V3,
    pub alpha: f32,
    pub kind: Fx,
    pub rnd: f32,
    pub spin: f32,
    /// Heavy ejecta sheds sparks and splashes into the lake.
    pub bomb: bool,
}

impl Default for Particle {
    fn default() -> Self {
        Self {
            p: V3::ZERO,
            v: V3::ZERO,
            r: 0.02,
            grow: 0.0,
            age: 0.0,
            life: 1.0,
            gravity: 0.0,
            drag: 0.0,
            color: v3(1.0, 1.0, 1.0),
            alpha: 1.0,
            kind: Fx::Spark,
            rnd: 0.0,
            spin: 0.0,
            bomb: false,
        }
    }
}

const MAX_PARTICLES: usize = 900;

/// Eruptions run through explicit acts so that the big one is rare and always feels earned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Dormant,
    /// Pressure is full: the mountain strains until the next drop releases it.
    Straining {
        t: f32,
    },
    Erupting {
        t: f32,
    },
    Aftermath {
        t: f32,
    },
}

const ERUPTION_SECS: f32 = 13.0;
const AFTERMATH_SECS: f32 = 26.0;
/// Minimum quiet time between two eruptions.
const ERUPTION_COOLDOWN: f32 = 55.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct PyroVent {
    pub pos: V3,
    pub fuel: f32,
    pub light: f32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Ring {
    x: f32,
    z: f32,
    r: f32,
    amp: f32,
}

/// Screen-space placement of the UI, in normalized bottom-left coordinates.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub aspect: f32,
    pub art_uv: [f32; 2],
    pub art_half: f32,
    pub stage_half_w: f32,
    pub accent: V3,
    pub accent2: V3,
    pub progress: f32,
}

impl View {
    /// Everything except playback progress, which only matters while time advances.
    pub fn same_layout(&self, o: &Self) -> bool {
        self.aspect == o.aspect
            && self.art_uv == o.art_uv
            && self.art_half == o.art_half
            && self.accent == o.accent
            && self.accent2 == o.accent2
    }
}

impl Default for View {
    fn default() -> Self {
        Self {
            aspect: 1.9,
            art_uv: [0.5, 0.7],
            art_half: 0.22,
            stage_half_w: 0.16,
            accent: v3(0.9, 0.25, 0.3),
            accent2: v3(0.5, 0.3, 0.6),
            progress: 0.4,
        }
    }
}

pub struct Camera {
    pub pos: V3,
    pub right: V3,
    pub up: V3,
    pub fwd: V3,
    pub tanf: f32,
    pub near: f32,
    pub far: f32,
}

pub struct Director {
    rng: Rng,
    pub time: f32,
    pub seed: f32,
    mood: Mood,
    pub crater: V3,
    pub cam: Camera,
    dolly: Spring,
    punch: Spring,
    shake: f32,
    pub act: Act,
    pub pressure: f32,
    cooldown: f32,
    pub eruption: f32,
    plume: f32,
    vein: f32,
    reach: f32,
    crater_glow: f32,
    fountain: f32,
    lake_heat: f32,
    bolts: [Bolt; 3],
    bolt_cd: f32,
    rings: [Ring; 4],
    ring_next: usize,
    shock: Ring,
    shock_world: V3,
    pub vents: [PyroVent; 2],
    pyro_cd: f32,
    pub particles: Vec<Particle>,
    scroll_cloud: f32,
    scroll_fog: f32,
    scroll_lava: f32,
    scroll_plume: f32,
    scroll_crust: f32,
    scroll_ember: f32,
    fringe: f32,
    exposure: f32,
    pub dragon_fire: Option<V3>,
    bomb_acc: f32,
    /// Set for one step when the blast goes off.
    pub blast: bool,
}

impl Director {
    pub fn new(seed: f32, crater: V3) -> Self {
        let mood = MOODS[((seed * 997.0) as usize) % MOODS.len()];
        Self {
            rng: Rng::new((seed * 1.0e6) as u32 + 1),
            time: seed * 400.0,
            seed,
            mood,
            crater,
            cam: Camera {
                pos: v3(0.0, super::world::CAM_Y, 0.0),
                right: V3::X,
                up: V3::Y,
                fwd: V3::Z,
                tanf: 0.384,
                near: 0.8,
                far: 14000.0,
            },
            dolly: Spring::default(),
            punch: Spring::default(),
            shake: 0.0,
            act: Act::Dormant,
            pressure: 0.25,
            cooldown: 20.0,
            eruption: 0.0,
            plume: 0.10,
            vein: 0.3,
            reach: 0.3,
            crater_glow: 0.3,
            fountain: 0.0,
            lake_heat: 0.3,
            bolts: [Bolt::default(); 3],
            bolt_cd: 2.0,
            rings: [Ring::default(); 4],
            ring_next: 0,
            shock: Ring::default(),
            shock_world: crater,
            vents: [PyroVent::default(); 2],
            pyro_cd: 0.0,
            particles: Vec::with_capacity(MAX_PARTICLES),
            scroll_cloud: seed * 9000.0,
            scroll_fog: seed * 7.0,
            scroll_lava: 0.0,
            scroll_plume: 0.0,
            scroll_crust: seed * 3.0,
            scroll_ember: seed * 5.0,
            fringe: 0.0,
            exposure: 1.0,
            dragon_fire: None,
            bomb_acc: 0.0,
            blast: false,
        }
    }

    pub fn spawn(&mut self, p: Particle) {
        if self.particles.len() < MAX_PARTICLES {
            self.particles.push(p);
        }
    }

    pub fn is_erupting(&self) -> bool {
        matches!(self.act, Act::Erupting { .. })
    }

    /// Forces the straining phase to finish on the next drop (used by previews and tests).
    pub fn prime_eruption(&mut self) {
        self.pressure = 1.0;
        self.cooldown = 0.0;
    }

    fn erupt(&mut self) {
        self.act = Act::Erupting { t: 0.0 };
        self.pressure = 0.0;
        self.cooldown = ERUPTION_COOLDOWN;
        self.shake = 1.6;
        self.blast = true;
        self.fringe = 1.0;
        self.shock = Ring {
            x: 0.0,
            z: 0.0,
            r: 0.01,
            amp: 1.0,
        };
        self.shock_world = self.crater;
        for _ in 0..2 {
            self.strike(true);
        }
        for _ in 0..46 {
            self.throw_bomb(1.0);
        }
    }

    fn throw_bomb(&mut self, power: f32) {
        let a = self.rng.r(0.0, std::f32::consts::TAU);
        let side = self.rng.f().powf(0.6) * 0.75;
        let speed = self.rng.r(110.0, 235.0) * power;
        let v = v3(a.cos() * side, 1.0, a.sin() * side - 0.25) * speed;
        let (r, life, rnd) = (self.rng.r(5.0, 12.0), self.rng.r(6.0, 11.0), self.rng.f());
        self.spawn(Particle {
            p: self.crater + v3(a.cos() * 30.0, -10.0, a.sin() * 30.0),
            v,
            r,
            life,
            gravity: 36.0,
            color: v3(3.4, 1.35, 0.35),
            rnd,
            bomb: true,
            ..Particle::default()
        });
    }

    fn strike(&mut self, at_plume: bool) {
        let slot = (0..3)
            .max_by(|&a, &b| {
                let k = |i: usize| self.bolts[i].age / self.bolts[i].life.max(1e-3);
                k(a).total_cmp(&k(b))
            })
            .unwrap_or(0);
        let (top, bot) = if at_plume {
            let h = self.rng.r(420.0, 1100.0) * self.plume.max(0.6);
            let a = self.rng.r(-1.0, 1.0);
            (
                self.crater + v3(a * 330.0, h, -120.0),
                self.crater
                    + v3(
                        -a * 140.0 + self.rng.s() * 90.0,
                        self.rng.r(20.0, 200.0),
                        -100.0,
                    ),
            )
        } else {
            let z = self.rng.r(2300.0, 5200.0);
            let x = self.rng.s() * z * 0.62;
            (
                v3(x, 1040.0, z),
                v3(
                    x + self.rng.s() * 420.0,
                    self.rng.r(180.0, 380.0),
                    z + self.rng.s() * 250.0,
                ),
            )
        };
        self.bolts[slot] = Bolt {
            top,
            bot,
            age: 0.0,
            life: self.rng.r(0.38, 0.62),
            seed: self.rng.u(),
            power: if at_plume { 1.5 } else { 1.0 },
        };
    }

    pub fn ring(&mut self, x: f32, z: f32, amp: f32) {
        self.rings[self.ring_next] = Ring { x, z, r: 0.5, amp };
        self.ring_next = (self.ring_next + 1) % self.rings.len();
    }

    pub fn fire_pyro(&mut self, amount: f32) {
        for v in &mut self.vents {
            v.fuel = v.fuel.max(amount);
        }
    }

    pub fn step(&mut self, dt: f32, f: &Feel) {
        self.time += dt;
        self.blast = false;
        let k = f.intensity;

        // --- Lava follows loudness: quiet songs sleep, choruses open the whole mountain ---
        let strain = match self.act {
            Act::Straining { t } => 0.25 + 0.20 * (t * 0.5).min(1.0),
            _ => 0.0,
        };
        let vt = sat(0.04 + k * 0.92 + f.kick * 0.10 + strain) + self.eruption * 0.25;
        self.vein += (vt - self.vein) * approach(if vt > self.vein { 2.6 } else { 0.7 }, dt);
        let rt = 0.06 + 0.92 * smooth(0.12, 0.92, k) + strain * 0.4 + self.eruption * 0.4;
        // Channels creep downhill and cool from the bottom up.
        self.reach += (rt - self.reach) * approach(if rt > self.reach { 0.55 } else { 0.20 }, dt);
        let lt = sat(0.12 + 0.75 * k + 0.22 * f.bass);
        self.lake_heat += (lt - self.lake_heat) * approach(1.8, dt);

        // --- Eruption acts ---
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.act = match self.act {
            Act::Dormant => {
                self.pressure = sat(self.pressure + dt * (k - 0.42) * 0.045);
                if self.pressure >= 1.0 && self.cooldown <= 0.0 && k > 0.6 {
                    Act::Straining { t: 0.0 }
                } else {
                    Act::Dormant
                }
            }
            Act::Straining { t } => {
                self.shake = self.shake.max(0.10 + 0.10 * (t * 0.4).min(1.0));
                if (f.drop_fired && t > 1.2) || t > 14.0 {
                    self.erupt();
                    self.act
                } else if k < 0.35 {
                    Act::Dormant
                } else {
                    Act::Straining { t: t + dt }
                }
            }
            Act::Erupting { t } if t < ERUPTION_SECS => Act::Erupting { t: t + dt },
            Act::Erupting { .. } => Act::Aftermath { t: 0.0 },
            Act::Aftermath { t } if t < AFTERMATH_SECS => Act::Aftermath { t: t + dt },
            Act::Aftermath { .. } => Act::Dormant,
        };
        let (e_to, plume_to, fount_to) = match self.act {
            Act::Erupting { t } => {
                let env = smooth(ERUPTION_SECS, ERUPTION_SECS * 0.45, t);
                (0.30 + 0.70 * env, 1.0, env * (0.75 + 0.45 * f.kick))
            }
            Act::Aftermath { t } => (0.0, 1.0 - 0.9 * smooth(0.0, AFTERMATH_SECS, t), 0.0),
            Act::Straining { .. } => (0.05, 0.22, 0.06 + 0.10 * f.kick),
            Act::Dormant => (0.0, 0.10, 0.05 * smooth(0.7, 1.0, k) * f.kick),
        };
        if self.blast {
            self.eruption = 1.25;
        }
        self.eruption +=
            (e_to - self.eruption) * approach(if e_to > self.eruption { 6.0 } else { 1.1 }, dt);
        self.plume +=
            (plume_to - self.plume) * approach(if plume_to > self.plume { 0.55 } else { 0.5 }, dt);
        self.fountain += (fount_to - self.fountain)
            * approach(if fount_to > self.fountain { 5.0 } else { 1.6 }, dt);
        let gt = sat(0.15 + 0.55 * k + 0.25 * f.kick + self.pressure * 0.15 + strain);
        self.crater_glow += (gt - self.crater_glow) * approach(5.0, dt);
        if let Act::Erupting { t } = self.act {
            if t < ERUPTION_SECS * 0.7 {
                self.bomb_acc += dt * (3.5 + 8.0 * f.kick);
                while self.bomb_acc > 1.0 {
                    self.bomb_acc -= 1.0;
                    self.throw_bomb(0.85);
                }
                self.shake = self.shake.max(0.32 + 0.3 * f.kick);
            }
        }

        // --- Storm ---
        self.bolt_cd -= dt;
        for b in &mut self.bolts {
            b.age += dt;
        }
        if self.bolt_cd <= 0.0 && (f.hit_fired || f.drop_fired) {
            let plume = self.eruption > 0.25 && self.rng.f() < 0.7;
            let chance = 0.10 + 0.35 * k + if plume { 0.5 } else { 0.0 };
            if self.rng.f() < chance {
                self.strike(plume);
                self.bolt_cd = if plume {
                    self.rng.r(0.35, 1.1)
                } else {
                    self.rng.r(2.4, 6.5) - 1.6 * k
                };
            } else {
                self.bolt_cd = 0.25;
            }
        }

        // --- Lake rings, pressure wave, pyro ---
        for r in &mut self.rings {
            r.r += dt * (20.0 + r.r * 0.25);
            r.amp *= (-dt * 1.3).exp();
        }
        if f.beat_fired && f.bass > 0.45 && self.rng.f() < 0.35 + 0.5 * k {
            let x = self.rng.s() * 60.0;
            let z = self.rng.r(60.0, 150.0);
            self.ring(x, z, 0.35 + 0.5 * f.bass * k);
        }
        self.shock.r += dt * (0.55 + self.shock.r * 0.35);
        self.shock.amp *= (-dt * 1.7).exp();
        self.fringe *= (-dt * 4.0).exp();
        self.pyro_cd -= dt;
        if f.drop_fired && k > 0.5 && self.pyro_cd <= 0.0 {
            self.fire_pyro(0.45 + 0.6 * k);
            self.pyro_cd = 5.5;
        }
        if f.drop_fired {
            self.fringe = self.fringe.max(0.45);
            self.shake = self.shake.max(0.22 * k);
        }
        self.step_pyro(dt);
        self.step_particles(dt);

        // --- Camera: breathing dolly, push-in on builds, weight on every kick ---
        self.shake *= (-dt * 2.4).exp();
        self.punch.step(f.kick * k, 5.0, 0.45, dt);
        let lean = match self.act {
            Act::Straining { .. } => 1.0,
            Act::Erupting { .. } => -0.8,
            _ => (k - 0.5) * 0.6,
        };
        self.dolly.step(lean, 0.12, 1.0, dt);
        let t = self.time;
        let sway =
            |fr: f32, ph: f32| (t * fr + ph).sin() * 0.6 + (t * fr * 1.73 + ph * 2.1).sin() * 0.4;
        let sh = self.shake;
        let jitter =
            |ph: f32| sh * ((t * 31.0 + ph).sin() * 0.55 + (t * 47.3 + ph * 3.0).sin() * 0.45);
        self.cam.pos = v3(
            sway(0.13, 0.0) * 0.34,
            super::world::CAM_Y + sway(0.17, 1.4) * 0.10 - self.punch.x * 0.012
                + jitter(2.0) * 0.030,
            self.dolly.x * 0.42,
        );
        let yaw = sway(0.11, 2.2) * 0.010 + jitter(0.0) * 0.0055;
        let pitch = 0.105 + sway(0.14, 0.6) * 0.004 + jitter(1.0) * 0.0060 + self.punch.x * 0.0022;
        let roll = sway(0.09, 4.0) * 0.004 + jitter(4.0) * 0.004;
        let q = Quat::ry(yaw) * Quat::rx(-pitch) * Quat::rz(roll);
        self.cam.right = q.rot(V3::X);
        self.cam.up = q.rot(V3::Y);
        self.cam.fwd = q.rot(V3::Z);
        self.cam.tanf = 0.384 * (1.0 - self.dolly.x * 0.022 - self.punch.x * 0.006);
        let ex = 1.0 - 0.10 * self.eruption + 0.12 * (1.0 - k);
        self.exposure += (ex - self.exposure) * approach(1.2, dt);

        // Scroll offsets are integrated so speed changes never make textures jump.
        self.scroll_cloud += dt * (9.0 + 16.0 * k);
        self.scroll_fog += dt * (0.010 + 0.012 * k);
        self.scroll_lava += dt * (0.10 + 0.26 * k + 0.2 * self.eruption);
        self.scroll_plume += dt * mix3(14.0, 30.0, 62.0, self.plume, self.eruption);
        self.scroll_crust += dt * (0.0035 + 0.0075 * k);
        self.scroll_ember += dt * (0.35 + 1.1 * k + 0.35 * f.kick);
    }

    fn step_pyro(&mut self, dt: f32) {
        for i in 0..self.vents.len() {
            let v = self.vents[i];
            let lit = v.fuel > 0.0;
            let target = if lit { 1.0 } else { 0.0 };
            let flick = 0.82 + 0.18 * (self.time * 37.0 + i as f32 * 2.0).sin();
            self.vents[i].fuel = (v.fuel - dt).max(0.0);
            self.vents[i].light +=
                (target * flick - v.light) * approach(if lit { 22.0 } else { 5.0 }, dt);
            if !lit {
                continue;
            }
            let n = (dt * 70.0 + self.rng.f()) as usize;
            for _ in 0..n {
                let (a, b, c) = (self.rng.s(), self.rng.s(), self.rng.f());
                self.spawn(Particle {
                    p: v.pos + v3(a * 0.05, 0.05, b * 0.05),
                    v: v3(a * 0.55, 5.2 + 2.4 * c, b * 0.55),
                    r: 0.16,
                    grow: 0.75,
                    life: 0.42 + 0.22 * c,
                    drag: 1.7,
                    gravity: -1.5,
                    color: v3(0.80, 0.62, 0.50),
                    kind: Fx::Flame,
                    rnd: c,
                    ..Particle::default()
                });
            }
        }
    }

    fn step_particles(&mut self, dt: f32) {
        let mut splashes: [(V3, f32); 6] = [(V3::ZERO, 0.0); 6];
        let mut ns = 0;
        let mut i = 0;
        while i < self.particles.len() {
            let p = &mut self.particles[i];
            p.age += dt;
            p.v.y -= p.gravity * dt;
            p.v = p.v * (1.0 - p.drag * dt).max(0.0);
            p.p += p.v * dt;
            p.r += p.grow * dt;
            let sunk = p.bomb && p.p.y < 0.0;
            if sunk && ns < splashes.len() && p.p.z < 1500.0 {
                splashes[ns] = (p.p, p.r);
                ns += 1;
            }
            if p.age >= p.life || sunk || p.p.y < -20.0 {
                self.particles.swap_remove(i);
            } else {
                i += 1;
            }
        }
        for &(p, r) in &splashes[..ns] {
            self.ring(p.x, p.z, 1.2);
            for _ in 0..7 {
                let (a, c) = (self.rng.r(0.0, 6.28), self.rng.f());
                self.spawn(Particle {
                    p: v3(p.x, 1.0, p.z),
                    v: v3(a.cos() * 16.0, 24.0 + 34.0 * c, a.sin() * 16.0),
                    r: r * 0.28,
                    life: 1.9,
                    gravity: 34.0,
                    color: v3(3.0, 1.0, 0.22),
                    rnd: c,
                    ..Particle::default()
                });
            }
        }
    }

    /// Projects a world point to normalized screen coordinates (bottom-left origin).
    pub fn to_uv(&self, p: V3, aspect: f32) -> [f32; 2] {
        let d = p - self.cam.pos;
        let z = d.dot(self.cam.fwd).max(0.01);
        [
            d.dot(self.cam.right) / (z * self.cam.tanf * aspect) * 0.5 + 0.5,
            d.dot(self.cam.up) / (z * self.cam.tanf) * 0.5 + 0.5,
        ]
    }

    /// Current brightness of bolt `i`: a sharp strike followed by two flickering return strokes.
    fn bolt_level(b: &Bolt) -> f32 {
        if b.life <= 0.0 || b.age >= b.life {
            return 0.0;
        }
        let x = b.age / b.life;
        let s =
            |c: f32, w: f32| (-((x - c) / w).max(0.0) * 3.0).exp() * if x >= c { 1.0 } else { 0.0 };
        (s(0.0, 0.22) + 0.75 * s(0.30, 0.2) + 0.4 * s(0.58, 0.25)).min(1.2) * (1.0 - x) * b.power
    }

    pub fn write(&self, out: &mut FrameData, f: &Feel, view: &View) {
        let m = &self.mood;
        let tint = |c: V3, a: V3, k: f32| {
            let l = c.x.max(c.y).max(c.z);
            let al = a.x.max(a.y).max(a.z).max(0.05);
            c.lerp(a * (l / al), k)
        };
        let moon = tint(m.moon, view.accent, 0.18);
        let zen = tint(m.zenith, view.accent2, 0.22);
        let hor = tint(m.horizon, view.accent2, 0.25);
        let fog = tint(m.fog, view.accent2, 0.20);
        let c = &self.cam;
        let g = &mut out.globals;
        let v4 = |v: V3, w: f32| [v.x, v.y, v.z, w];

        // The moon rises on the left and sets on the right as the track plays.
        let p = view.progress;
        let az = lerp(-0.56, 0.50, p);
        let el = 0.235 + 0.155 * (p * std::f32::consts::PI).sin();
        let moon_dir = v3(az.sin() * el.cos(), el.sin(), az.cos() * el.cos());
        let eclipse = smooth(0.35, 0.95, p) * (0.55 + 0.45 * self.seed);

        g[0] = [
            self.time % 4096.0,
            (f.beat % 4096.0) as f32,
            view.aspect,
            self.seed,
        ];
        g[1] = [f.rms, f.bass, f.mid, f.high];
        g[2] = [f.intensity, f.kick, f.snare, f.intensity];
        g[3] = [self.vein, self.reach, self.eruption, self.plume];
        let mut flash = 0.0f32;
        for (i, b) in self.bolts.iter().enumerate() {
            let l = Self::bolt_level(b);
            flash = flash.max(l);
            g[16 + i] = v4(b.top.lerp(b.bot, 0.35), l * 1.6);
        }
        g[4] = [flash, p, self.exposure, self.fountain];
        g[5] = v4(c.pos, c.tanf);
        g[6] = v4(c.right, c.near);
        g[7] = v4(c.up, c.far);
        g[8] = v4(c.fwd, 1.0);
        g[9] = v4(self.crater, self.crater_glow);
        g[10] = v4(moon_dir, 0.055);
        g[11] = v4(moon * (0.95 - 0.35 * eclipse), eclipse);
        g[12] = v4(zen, m.stars);
        g[13] = v4(hor, 0.000_12);
        g[14] = v4(fog, 0.75 + 0.45 * (1.0 - f.intensity));
        g[15] = v4(view.accent, self.lake_heat);
        g[19] = v4(m.bolt, 0.0);
        for (i, r) in self.rings.iter().enumerate() {
            g[20 + i] = [r.x, r.z, r.r, r.amp];
        }
        let suv = self.to_uv(self.shock_world, view.aspect);
        g[24] = [suv[0], suv[1], self.shock.r, self.shock.amp];
        g[25] = [
            view.art_uv[0],
            view.art_uv[1],
            view.art_half,
            view.stage_half_w,
        ];
        g[27] = [
            self.scroll_cloud,
            self.scroll_cloud * 0.35,
            self.scroll_fog,
            0.0,
        ];
        for (i, v) in self.vents.iter().enumerate() {
            g[28 + i] = v4(v.pos + v3(0.0, 1.1, 0.0), v.light);
        }
        g[31] = [
            self.scroll_ember,
            self.time * 0.5,
            0.4 * (self.time * 0.21).sin(),
            0.45 + 0.55 * f.intensity + 0.3 * f.kick + 0.5 * self.eruption,
        ];
        let ash = match self.act {
            Act::Erupting { .. } => 1.0,
            Act::Aftermath { t } => 1.0 - t / AFTERMATH_SECS,
            _ => 0.30,
        };
        g[32] = [self.scroll_plume, 0.0, ash, 0.0];
        let crust = self.scroll_crust;
        g[33] = [
            self.scroll_lava,
            (f.beat % 1024.0) as f32 * 0.5,
            crust,
            crust * 0.4,
        ];
        g[34] = [
            self.fringe + 0.25 * f.kick * f.intensity,
            (self.time * 60.0).floor() % 64.0 * 5.588_238,
            1.0,
            0.0,
        ];

        out.embers = (260.0 + 760.0 * f.intensity + 600.0 * self.eruption) as u32;
        out.fountain = if self.fountain > 0.02 { 2200 } else { 0 };
        for p in &self.particles {
            let x = p.age / p.life;
            let (streak, fade) = match p.kind {
                Fx::Spark => (p.v * if p.bomb { 0.10 } else { 0.035 }, 1.0 - x * x),
                Fx::Smoke => (V3::ZERO, smooth(0.0, 0.2, x) * (1.0 - smooth(0.4, 1.0, x))),
                Fx::Flame => {
                    // Tongues point along fast jets and straight up once they slow down.
                    let dir = V3::Y
                        .lerp(p.v.norm_or(V3::Y), sat(p.v.len() * 0.10 - 0.4))
                        .norm_or(V3::Y);
                    (dir * (p.r * 0.9), smooth(0.0, 0.08, x))
                }
                _ => (V3::ZERO, 1.0 - x),
            };
            out.particles.push(ParticleInst {
                p: v4(p.p, p.r),
                s: v4(streak, p.kind as u8 as f32),
                c: v4(p.color, p.alpha * fade),
                e: [x, p.rnd, p.rnd * 6.28 + p.spin * p.age, 0.0],
            });
        }
        self.write_bolts(out);
    }

    fn write_bolts(&self, out: &mut FrameData) {
        for b in &self.bolts {
            let level = Self::bolt_level(b);
            if level < 0.02 {
                continue;
            }
            let mut rng = Rng::new(b.seed);
            let mut pts = vec![b.top, b.bot];
            let mut amp = (b.bot - b.top).len() * 0.16;
            for _ in 0..6 {
                let mut next = Vec::with_capacity(pts.len() * 2);
                for w in pts.windows(2) {
                    next.push(w[0]);
                    next.push(
                        w[0].lerp(w[1], 0.5) + v3(rng.s(), rng.s() * 0.35, rng.s() * 0.4) * amp,
                    );
                }
                next.push(b.bot);
                pts = next;
                amp *= 0.52;
            }
            let dist = (b.top - self.cam.pos).len();
            let width = dist * 0.0085;
            let col = self.mood.bolt * (1.5 * level);
            self.bolt_strip(out, &pts, width, col, level);
            // Forks split off and die out.
            for _ in 0..5 {
                let i = (rng.f() * (pts.len() - 14) as f32) as usize + 4;
                let dir = (pts[i + 6] - pts[i]).norm();
                let mut q = pts[i];
                let mut d = (dir + v3(rng.s() * 0.9, 0.0, 0.0)).norm();
                let step = dist * rng.r(0.004, 0.008);
                let mut fork = vec![q];
                for _ in 0..rng.r(8.0, 22.0) as usize {
                    d = (d + v3(rng.s(), rng.s() * 0.5 - 0.12, 0.0) * 0.55).norm();
                    q += d * step;
                    fork.push(q);
                }
                self.bolt_strip(out, &fork, width * 0.42, col * 0.5, level * 0.8);
            }
        }
    }

    fn bolt_strip(&self, out: &mut FrameData, pts: &[V3], width: f32, col: V3, level: f32) {
        let n = pts.len();
        let mut prev: Option<(V3, V3, f32)> = None;
        for (i, &p) in pts.iter().enumerate() {
            let a = pts[i.saturating_sub(1)];
            let b = pts[(i + 1).min(n - 1)];
            let side = (b - a).cross(self.cam.fwd).norm();
            let x = i as f32 / (n - 1) as f32;
            let w = width * (1.0 - 0.65 * x);
            let cur = (p - side * w, p + side * w, level * (1.0 - 0.6 * x));
            if let Some((l0, r0, a0)) = prev {
                let v = |q: V3, s: f32, a: f32| RibbonVert {
                    p: q.arr(),
                    t: [a, 0.0, 0.0, 2.0],
                    c: [col.x, col.y, col.z, s],
                };
                out.glow.extend_from_slice(&[
                    v(l0, -1.0, a0),
                    v(r0, 1.0, a0),
                    v(cur.0, -1.0, cur.2),
                    v(r0, 1.0, a0),
                    v(cur.1, 1.0, cur.2),
                    v(cur.0, -1.0, cur.2),
                ]);
            }
            prev = Some(cur);
        }
    }
}

fn mix3(a: f32, b: f32, c: f32, t1: f32, t2: f32) -> f32 {
    lerp(lerp(a, b, sat(t1)), c, sat(t2))
}

#[cfg(test)]
mod tests {
    use super::super::audio::AudioFeel;
    use super::*;

    fn run(d: &mut Director, a: &mut AudioFeel, secs: f32, energy: f32) -> usize {
        let dt = 1.0 / 60.0;
        let mut blasts = 0;
        for _ in 0..(secs / dt) as usize {
            let s = a.synth(dt, energy, 140.0);
            let f = a.step(dt, s);
            d.step(dt, &f);
            blasts += d.blast as usize;
        }
        blasts
    }

    #[test]
    fn eruptions_are_rare_and_need_a_loud_section() {
        let crater = v3(1290.0, 760.0, 2650.0);
        let mut a = AudioFeel::default();
        let mut d = Director::new(0.3, crater);
        assert_eq!(
            run(&mut d, &mut a, 60.0, 0.22),
            0,
            "quiet passages never erupt"
        );
        let loud = run(&mut d, &mut a, 180.0, 0.9);
        assert!(
            (1..=3).contains(&loud),
            "{loud} eruptions in three loud minutes"
        );
    }

    #[test]
    fn veins_track_loudness() {
        let mut a = AudioFeel::default();
        let mut d = Director::new(0.7, v3(1290.0, 760.0, 2650.0));
        run(&mut d, &mut a, 10.0, 0.15);
        let quiet = (d.vein, d.reach);
        run(&mut d, &mut a, 10.0, 0.95);
        assert!(d.vein > quiet.0 + 0.4 && d.reach > quiet.1 + 0.4);
    }
}
