//! Rare guests: a colossus of cooled lava that wades up out of the lake when the song peaks,
//! and a dragon that crosses the storm and sets it on fire.

use std::f32::consts::{PI, TAU};

use super::audio::Feel;
use super::body::Skeleton;
use super::director::{Director, Particle, View};
use super::frame::*;
use super::math::*;
use super::performers::bang;
use super::rig::*;

/// Titan metres per human metre.
const GIANT: f32 = 118.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mood {
    Asleep,
    Rising,
    Head,
    Slam,
    Roar,
    Sinking,
}

pub struct Titan {
    sk: Skeleton,
    mood: Mood,
    age: f32,
    until: f64,
    left: u32,
    /// Seconds of sustained climax needed before the next visit.
    hunger: f32,
    base: V3,
    rise: Spring,
    rot: [Spring3; 5],
    pel: Spring3,
    hands: [Spring3; 2],
    molten: f32,
    slam_side: usize,
    hit: bool,
    bones: Option<Bones>,
    rng: Rng,
    drip: f32,
}

impl Titan {
    pub fn new(sk: &Skeleton, seed: f32) -> Self {
        Self {
            sk: sk.clone(),
            mood: Mood::Asleep,
            age: 0.0,
            until: 0.0,
            left: 0,
            hunger: 22.0,
            base: V3::ZERO,
            rise: Spring::at(-1.0),
            rot: [Spring3::default(); 5],
            pel: Spring3::default(),
            hands: [
                Spring3::at(v3(-0.5, 0.9, 0.2)),
                Spring3::at(v3(0.5, 0.9, 0.2)),
            ],
            molten: 0.6,
            slam_side: 0,
            hit: false,
            bones: None,
            rng: Rng::new((seed * 3.1e5) as u32 + 77),
            drip: 0.0,
        }
    }

    #[cfg(test)]
    pub fn awake(&self) -> bool {
        self.mood != Mood::Asleep
    }

    /// Calls the titan up immediately (previews).
    pub fn summon(&mut self) {
        self.hunger = 0.0;
    }

    pub fn step(&mut self, dt: f32, f: &Feel, d: &mut Director, view: &View) {
        let k = f.intensity;
        if self.mood == Mood::Asleep {
            if k > 0.72 {
                self.hunger -= dt;
            }
            if self.hunger <= 0.0 && f.beat_fired && !d.is_erupting() {
                self.mood = Mood::Rising;
                self.until = f.beat + 8.0;
                self.left = 4 + (self.rng.f() * 3.0) as u32;
                self.age = 0.0;
                let z = 560.0;
                self.base = v3(-0.50 * z * 0.384 * view.aspect, 0.0, z);
                self.rise = Spring::at(-1.15);
                for _ in 0..3 {
                    let r = v3(self.rng.s() * 50.0, 0.0, self.rng.s() * 30.0);
                    d.ring(self.base.x + r.x, self.base.z + r.z, 1.0);
                }
            }
            self.bones = None;
            return;
        }
        self.age += dt;
        if f.beat >= self.until {
            self.hit = false;
            if self.left == 0 || k < 0.35 {
                if self.mood == Mood::Sinking {
                    self.mood = Mood::Asleep;
                    self.hunger = 80.0 + 40.0 * self.rng.f();
                    return;
                }
                self.mood = Mood::Sinking;
                self.until = f.beat + 12.0;
                self.left = 0;
            } else {
                self.left -= 1;
                let r = self.rng.f();
                self.mood = match self.mood {
                    Mood::Rising => Mood::Roar,
                    Mood::Head if r < 0.7 => Mood::Slam,
                    Mood::Slam if r < 0.4 => Mood::Slam,
                    _ => Mood::Head,
                };
                self.slam_side = 1 - self.slam_side;
                self.until =
                    (f.beat / 4.0).round() * 4.0 + if self.mood == Mood::Head { 16.0 } else { 8.0 };
            }
        }
        // Mass: everything happens at half time and through slow springs.
        let beat = (f.beat % 4096.0) as f32;
        let h = bang(beat * 0.5 + 0.08);
        let breathe = (self.age * 0.9).sin();
        let mut t = [
            v3(0.05, 0.0, 0.0),
            v3(0.08 + 0.02 * breathe, 0.05 * (self.age * 0.23).sin(), 0.0),
            v3(0.10, 0.08 * (self.age * 0.31).sin(), 0.0),
            v3(0.08, 0.10 * (self.age * 0.27).sin(), 0.0),
            v3(
                0.05,
                0.22 * (self.age * 0.19).sin(),
                0.05 * (self.age * 0.4).sin(),
            ),
        ];
        let mut hand = [v3(-0.46, 0.96, 0.24), v3(0.46, 0.96, 0.24)];
        let mut lift = 0.0;
        let mut heat = 0.55 + 0.30 * k + 0.35 * f.kick * k;
        match self.mood {
            Mood::Rising => {
                // Hauls itself up on both arms.
                let x = sat(self.age / 4.5);
                t[1].x += 0.45 * (1.0 - x);
                t[2].x += 0.40 * (1.0 - x);
                t[4].x += 0.35 * (1.0 - x);
                hand = [
                    v3(-0.55, 0.92 + 0.1 * x, 0.42),
                    v3(0.55, 0.92 + 0.1 * x, 0.42),
                ];
            }
            Mood::Head => {
                t[1].x += 0.12 * h * k;
                t[2].x += 0.20 * h * k;
                t[3].x += 0.22 * h * k;
                t[4].x += 0.42 * h * k - 0.08;
                hand = [
                    v3(-0.50, 1.02 - 0.05 * h, 0.36),
                    v3(0.50, 1.02 - 0.05 * h, 0.36),
                ];
            }
            Mood::Slam => {
                // Eight beats: wind up through four, strike on the fifth.
                let p = 1.0 - ((self.until - f.beat) / 8.0).clamp(0.0, 1.0) as f32;
                let i = self.slam_side;
                let sx = if i == 0 { -1.0 } else { 1.0 };
                let up = smooth(0.05, 0.42, p) * (1.0 - smooth(0.46, 0.51, p));
                let low = smooth(0.46, 0.51, p) * (1.0 - smooth(0.70, 0.95, p));
                hand[i] = hand[i]
                    .lerp(v3(sx * 0.42, 2.10, 0.05), up)
                    .lerp(v3(sx * 0.34, 0.74, 0.62), low);
                t[1].x += -0.16 * up + 0.34 * low;
                t[2].x += -0.18 * up + 0.30 * low;
                t[2].y += sx * (0.26 * up - 0.30 * low);
                t[4].x += -0.14 * up + 0.16 * low;
                lift = 0.05 * up - 0.06 * low;
                heat += 0.35 * low;
                if p > 0.505 && !self.hit {
                    self.hit = true;
                    self.splash(d, i);
                }
            }
            Mood::Roar => {
                let a = smooth(0.0, 0.8, self.age.min(9.0))
                    * (1.0 - smooth(0.5, 0.0, (self.until - f.beat) as f32));
                let shake = (self.age * 23.0).sin() * 0.015;
                hand = [v3(-0.86, 1.42 + shake, 0.10), v3(0.86, 1.42 - shake, 0.10)];
                t[1].x -= 0.16 * a;
                t[2].x -= 0.24 * a;
                t[3].x -= 0.16 * a;
                t[4].x -= 0.30 * a + shake;
                heat += 0.45 * a;
            }
            Mood::Sinking => {
                t[1].x += 0.16;
                t[4].x += 0.26;
                heat *= 0.75;
            }
            Mood::Asleep => {}
        }
        self.molten += (heat - self.molten) * approach(4.0, dt);
        let level = if self.mood == Mood::Sinking {
            -1.35
        } else {
            0.0
        };
        let rise = self
            .rise
            .step(level, if level < -0.1 { 0.10 } else { 0.16 }, 0.85, dt);
        let tune = [0.55, 0.62, 0.70, 0.85, 1.0];
        let mut r = [V3::ZERO; 5];
        for i in 0..5 {
            r[i] = self.rot[i].step(t[i], tune[i], 0.62, dt);
        }
        let pel = self.pel.step(
            v3(0.05 * (self.age * 0.5).sin(), lift - 0.03 * h * k, 0.0),
            0.7,
            0.7,
            dt,
        );
        let q = |v: V3| Quat::ypr(v.y, v.x, v.z);
        let fast = if self.mood == Mood::Slam { 1.7 } else { 0.8 };
        let hands = std::array::from_fn(|i| {
            let sx = if i == 0 { -1.0 } else { 1.0 };
            HandGoal {
                pos: self.hands[i].step(hand[i], fast, 0.66, dt),
                pole: v3(sx, -0.35, -0.55),
                rot: None,
            }
        });
        let pose = Pose {
            root: v3(0.0, 0.95, 0.0) + pel,
            root_q: q(r[0]),
            spine: q(r[1]),
            chest: q(r[2]),
            neck: q(r[3]),
            head: q(r[4]),
            shrug: [0.0; 2],
            hands,
            feet: [-0.22, 0.22].map(|x| FootGoal {
                ball: v3(x, 0.03, 0.05),
                yaw: x,
                pitch: 0.0,
            }),
            scale: 1.0,
            hair: [Quat::ID; 2],
        };
        self.bones = Some(Bones::solve(&self.sk, &pose));
        // Knee-deep in lava: the waterline sits at the thighs once fully risen.
        self.base.y = (rise - 0.80) * GIANT;

        self.drip += dt * (4.0 + 16.0 * smooth(6.0, 0.0, self.age));
        while self.drip > 1.0 {
            self.drip -= 1.0;
            let (a, u, w) = (self.rng.s(), self.rng.f(), self.rng.f());
            let p = self
                .outer()
                .pt(v3(a * 0.42, 0.9 + 0.75 * u, -0.14 + 0.2 * w) * GIANT);
            if p.y > 2.0 {
                d.spawn(Particle {
                    p,
                    v: v3(a * 5.0, -2.0, -3.0),
                    r: 0.55 + 0.7 * w,
                    life: 3.4,
                    gravity: 9.81,
                    color: v3(2.6, 0.85, 0.16),
                    rnd: u,
                    bomb: w > 0.75,
                    ..Particle::default()
                });
            }
        }
    }

    fn outer(&self) -> Xf {
        // Faces the viewer, turned a little toward the band.
        Xf::new(Quat::ry(PI - 0.38), self.base)
    }

    fn splash(&mut self, d: &mut Director, i: usize) {
        let sx = if i == 0 { -1.0 } else { 1.0 };
        let p = self.outer().pt(v3(sx * 0.34, 0.0, 0.62) * GIANT);
        d.ring(p.x, p.z, 1.6);
        for _ in 0..46 {
            let (a, u, w) = (self.rng.r(0.0, TAU), self.rng.f(), self.rng.f());
            d.spawn(Particle {
                p: v3(p.x + a.cos() * 9.0, 1.0, p.z + a.sin() * 9.0),
                v: v3(
                    a.cos() * (8.0 + 16.0 * w),
                    24.0 + 34.0 * u,
                    a.sin() * (8.0 + 16.0 * w),
                ),
                r: 0.7 + 1.3 * w,
                life: 4.5 + 2.0 * u,
                gravity: 12.0,
                color: v3(3.0, 1.05, 0.22),
                rnd: u,
                bomb: w > 0.8,
                ..Particle::default()
            });
        }
        for _ in 0..7 {
            let (a, u) = (self.rng.s(), self.rng.f());
            d.spawn(Particle {
                p: v3(p.x + a * 16.0, 5.0, p.z),
                v: v3(a * 6.0, 9.0 + 7.0 * u, 0.0),
                r: 12.0 + 8.0 * u,
                grow: 6.0,
                life: 4.0 + 2.0 * u,
                drag: 0.5,
                color: v3(0.16, 0.075, 0.055),
                alpha: 0.55,
                kind: Fx::Smoke,
                rnd: u,
                spin: a * 0.3,
                ..Particle::default()
            });
        }
    }

    pub fn write(&self, out: &mut FrameData) {
        let Some(bn) = &self.bones else { return };
        let first = (out.bones.len() / BONE_TEXELS) as u32;
        if first as usize >= MAX_CHARS {
            return;
        }
        bn.write(
            &self.sk,
            &mut out.bones,
            [1.0, 1.0, 1.0, 0.0],
            [sat(self.molten * 0.8), 0.37, 1.6, 0.0],
            Some((self.outer(), GIANT)),
        );
        out.skins.push(SkinDraw {
            mesh: Skin::Titan,
            first,
            count: 1,
        });
    }
}

const SEGS: usize = 30;
const FLIGHT: f32 = 17.0;

pub struct Dragon {
    /// Flight progress in `[0, 1]`, negative while away.
    t: f32,
    wait: f32,
    dir: f32,
    flap: f32,
    spine: [V3; SEGS],
    roll: Spring,
    breath: f32,
    fire_acc: f32,
    seed: f32,
    rng: Rng,
}

impl Dragon {
    pub fn new(seed: f32) -> Self {
        Self {
            t: -1.0,
            wait: 26.0,
            dir: 1.0,
            flap: 0.0,
            spine: [V3::ZERO; SEGS],
            roll: Spring::default(),
            breath: 0.0,
            fire_acc: 0.0,
            seed,
            rng: Rng::new((seed * 9.3e5) as u32 + 3),
        }
    }

    pub fn summon(&mut self) {
        self.wait = 0.0;
    }

    /// Enters high on one side, dives past the peaks behind the cover and climbs out on the other.
    fn path(&self, t: f32, aspect: f32) -> V3 {
        let x = (t - 0.5) * 2.9 * self.dir;
        let z = 120.0 - 34.0 * (t * PI).sin() + 14.0 * (t * 7.0 + self.seed * 9.0).sin();
        let ndc_y =
            0.42 - 0.62 * (1.0 - (2.0 * t - 1.0).powi(2)).max(-0.3) * 0.55 + 0.07 * (t * 9.0).sin();
        v3(
            x * z * 0.384 * aspect,
            super::world::CAM_Y + z * (0.105 + 0.384 * ndc_y),
            z,
        )
    }

    pub fn step(&mut self, dt: f32, f: &Feel, d: &mut Director, view: &View) {
        d.dragon_fire = None;
        if self.t < 0.0 {
            if f.intensity > 0.35 {
                self.wait -= dt;
            }
            if self.wait <= 0.0 && f.beat_fired {
                self.t = 0.0;
                self.dir = if self.rng.f() < 0.5 { 1.0 } else { -1.0 };
                let p = self.path(-0.05, view.aspect);
                self.spine = [p; SEGS];
            }
            return;
        }
        self.t += dt / FLIGHT * (0.85 + 0.35 * f.intensity);
        if self.t > 1.12 {
            self.t = -1.0;
            self.wait = 60.0 + 50.0 * self.rng.f();
            return;
        }
        // Two wing beats per bar, with a glide while breathing fire.
        let glide = 1.0 - 0.65 * self.breath;
        self.flap += dt * f.bpm / 60.0 * 0.5 * TAU * (0.55 + 0.45 * glide);
        let lift = -(self.flap - 0.7).sin();
        let mut head = self.path(self.t, view.aspect);
        head.y += lift * 1.3 * glide;
        self.spine[0] = head;
        let seg = 0.92;
        for i in 1..SEGS {
            // The body trails the head's actual trajectory; a travelling wave runs down the tail.
            let w = (self.flap - i as f32 * 0.42).sin() * 0.010 * i as f32;
            let to = self.spine[i] + V3::Y * (w - 0.25 * dt * i as f32 * 0.2);
            let v = (to - self.spine[i - 1]).norm_or(v3(-self.dir, 0.0, 0.0));
            self.spine[i] = self.spine[i - 1] + v * seg;
        }
        let a = self.path(self.t + 0.02, view.aspect) - self.path(self.t, view.aspect);
        let c = self.path(self.t + 0.06, view.aspect) - self.path(self.t + 0.04, view.aspect);
        let turn = a.norm().cross(c.norm());
        self.roll.step(
            (turn.y * 9.0).clamp(-0.7, 0.7) + 0.35 * self.dir,
            0.6,
            0.8,
            dt,
        );

        // Fire over the crowd on both flanks, hidden while passing behind the cover art.
        let window = (0.22..0.40).contains(&self.t) || (0.62..0.80).contains(&self.t);
        let want = if window && f.intensity > 0.45 {
            1.0
        } else {
            0.0
        };
        self.breath += (want - self.breath) * approach(if want > 0.5 { 5.0 } else { 3.0 }, dt);
        if self.breath > 0.05 {
            let fwd = (self.spine[0] - self.spine[2]).norm();
            let aim = (fwd + v3(0.0, -0.62, -0.10)).norm();
            let mouth = self.spine[0] + fwd * 1.5;
            self.fire_acc += dt * 95.0 * self.breath;
            while self.fire_acc > 1.0 {
                self.fire_acc -= 1.0;
                let (a, u, w) = (self.rng.s(), self.rng.f(), self.rng.s());
                let (near, push) = (self.rng.f(), self.rng.f());
                d.spawn(Particle {
                    p: mouth + aim * (near * 0.6),
                    v: aim * (22.0 + 13.0 * push) + v3(a, w, 0.0) * 3.4 + fwd * 5.0,
                    r: 0.55 + 0.35 * u,
                    grow: 3.4,
                    life: 0.85 + 0.35 * u,
                    drag: 1.1,
                    gravity: -4.0,
                    color: v3(0.75, 0.56, 0.45),
                    alpha: 0.85,
                    kind: Fx::Flame,
                    rnd: u,
                    ..Particle::default()
                });
            }
            d.dragon_fire = Some(mouth + aim * 9.0);
        }
    }

    pub fn breath(&self) -> f32 {
        if self.t < 0.0 { 0.0 } else { self.breath }
    }

    pub fn write(&self, out: &mut FrameData) {
        if self.t < 0.0 {
            return;
        }
        let hide = [0.030, 0.024, 0.030, 0.55];
        let mut cap = |a: V3, c: V3, ra: f32, rb: f32, col: [f32; 4]| {
            out.capsules.push(CapsuleInst {
                a: [a.x, a.y, a.z, ra],
                b: [c.x, c.y, c.z, rb],
                c: col,
            });
        };
        let s = &self.spine;
        let radius = |i: usize| {
            let x = i as f32 / (SEGS - 1) as f32;
            // Neck, deep chest at a third of the length, long whip tail.
            let chest = (-((x - 0.34) / 0.13).powi(2)).exp();
            0.34 + 0.78 * chest - 0.30 * smooth(0.45, 1.0, x)
        };
        for i in 0..SEGS - 1 {
            cap(s[i], s[i + 1], radius(i), radius(i + 1), hide);
            let up = self.up(i);
            if i > 1 && i < SEGS - 3 {
                let r = radius(i);
                cap(
                    s[i] + up * (r * 0.7),
                    s[i + 1] + up * (r * 1.55 + 0.10),
                    0.13 * r + 0.04,
                    0.015,
                    hide,
                );
            }
            // Furnace glow under the throat and belly while breathing fire.
            if i < 11 {
                let g = self.breath * (0.5 + 0.5 * (self.flap * 5.0 - i as f32).sin()).max(0.25);
                if g > 0.04 {
                    let o = up * (-radius(i) * 0.80);
                    cap(
                        s[i] + o,
                        s[i + 1] + o,
                        radius(i) * 0.36,
                        radius(i + 1) * 0.36,
                        [1.0, 0.28, 0.05, -1.1 * g],
                    );
                }
            }
        }
        // Tail blade.
        let (e, e1) = (s[SEGS - 1], s[SEGS - 2]);
        let back = (e - e1).norm();
        let side = back.cross(self.up(SEGS - 1)).norm();
        for k in [-1.0f32, 1.0] {
            cap(e, e + back * 0.9 + side * (0.55 * k), 0.10, 0.01, hide);
        }
        // Head: skull, jaws, swept horns.
        let fwd = (s[0] - s[2]).norm();
        let up = self.up(0);
        let right = fwd.cross(up).norm();
        let h = s[0] + fwd * 0.35;
        let open = 0.10 + 0.42 * self.breath;
        cap(h, h + fwd * 0.75, 0.40, 0.27, hide);
        cap(
            h + fwd * 0.6 + up * 0.06,
            h + fwd * 1.45 + up * (0.04 + 0.12 * open),
            0.24,
            0.13,
            hide,
        );
        cap(
            h + fwd * 0.4 - up * 0.18,
            h + fwd * 1.30 - up * (0.20 + 0.85 * open),
            0.17,
            0.09,
            hide,
        );
        for k in [-1.0f32, 1.0] {
            let b0 = h + right * (0.22 * k) + up * 0.26;
            let b1 = b0 - fwd * 0.75 + up * 0.36 + right * (0.18 * k);
            cap(b0, b1, 0.12, 0.07, hide);
            cap(b1, b1 - fwd * 0.55 + up * 0.05, 0.07, 0.012, hide);
            let eye = h + fwd * 0.52 + right * (0.24 * k) + up * 0.15;
            cap(eye, eye + fwd * 0.10, 0.055, 0.045, [1.0, 0.50, 0.10, -3.2]);
        }
        self.write_wings(out);
        // Legs tucked along the belly.
        for (i, k) in [(9usize, -1.0f32), (9, 1.0), (14, -1.0), (14, 1.0)] {
            let up = self.up(i);
            let back = (s[i + 1] - s[i]).norm();
            let right = back.cross(up).norm();
            let hip = s[i] + right * (0.55 * k) - up * 0.45;
            let knee = hip + back * 0.9 - up * 0.42 + right * (0.12 * k);
            let foot = knee + back * 1.0 + up * 0.10;
            for (a, c, ra, rb) in [(hip, knee, 0.30, 0.17), (knee, foot, 0.16, 0.09)] {
                out.capsules.push(CapsuleInst {
                    a: [a.x, a.y, a.z, ra],
                    b: [c.x, c.y, c.z, rb],
                    c: hide,
                });
            }
        }
    }

    fn up(&self, i: usize) -> V3 {
        let i = i.min(SEGS - 2);
        let f = (self.spine[i] - self.spine[i + 1]).norm();
        let r = f.cross(V3::Y).norm_or(V3::Z);
        let u = r.cross(f).norm();
        Quat::axis(f, self.roll.x).rot(u)
    }

    fn write_wings(&self, out: &mut FrameData) {
        let root = 9usize;
        let up = self.up(root);
        let fwd = (self.spine[root - 1] - self.spine[root + 1]).norm();
        let right = fwd.cross(up).norm();
        let glide = 1.0 - 0.65 * self.breath;
        let hide = [0.034, 0.026, 0.032, 0.5];
        let skin = v3(0.070, 0.022, 0.022);
        for k in [-1.0f32, 1.0] {
            // Up-stroke folds the hand wing, down-stroke spreads it; the tip lags the shoulder.
            let a = (self.flap).sin() * 0.62 * glide + 0.16;
            let lag = (self.flap - 0.95).sin() * 0.55 * glide;
            let fold = (0.5 + 0.5 * (self.flap + 1.2).sin()) * 0.55 * glide;
            let dir = |ang: f32, sweep: f32| {
                (right * (k * ang.cos() * sweep.cos())
                    + up * (ang.sin())
                    + fwd * (sweep.sin() * ang.cos()))
                .norm()
            };
            let p0 = self.spine[root] + right * (0.75 * k) + up * 0.42;
            let p1 = p0 + dir(a + 0.28, 0.30) * 3.4;
            let p2 = p1 + dir(a + lag * 0.5 - 0.10, 0.42 - fold) * 4.0;
            let tips: [V3; 5] = std::array::from_fn(|n| {
                let x = n as f32 / 4.0;
                let sweep = lerp(0.18, -1.45, x) - fold * (1.0 - 0.5 * x);
                p2 + dir(a + lag - 0.22 - 0.14 * x, sweep) * lerp(6.4, 4.2, x)
            });
            let heel = self.spine[root + 8] + right * (0.42 * k) + up * 0.1;
            let mut cap = |a: V3, c: V3, ra: f32, rb: f32| {
                out.capsules.push(CapsuleInst {
                    a: [a.x, a.y, a.z, ra],
                    b: [c.x, c.y, c.z, rb],
                    c: hide,
                });
            };
            cap(p0, p1, 0.34, 0.20);
            cap(p1, p2, 0.20, 0.14);
            cap(p2, p2 + fwd * 0.7 + up * 0.2, 0.09, 0.01);
            for t in tips {
                cap(p2, t, 0.095, 0.018);
            }
            // Membrane: sagging panels between the fingers, then finger -> elbow -> flank.
            let sag = up * (-0.55 * (self.flap - 0.4).cos() * glide - 0.25);
            let mut panel = |hub: V3, a: V3, c: V3, bay: f32| {
                const N: usize = 5;
                let pt = |i: usize, j: usize| {
                    // i runs hub -> rim, j across the panel; the free rim is scalloped inward.
                    let (u, w) = (i as f32 / N as f32, j as f32 / N as f32);
                    let arch = 4.0 * w * (1.0 - w);
                    hub + (a.lerp(c, w) - hub) * (u * (1.0 - bay * arch)) + sag * (arch * u * 0.8)
                };
                for i in 0..N {
                    for j in 0..N {
                        let q = [pt(i, j), pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j)];
                        let n = (q[2] - q[0]).cross(q[3] - q[1]).norm_or(up);
                        for m in [0usize, 1, 2, 0, 2, 3] {
                            let rib = if m == 0 || m == 3 { j } else { j + 1 } as f32 / N as f32;
                            let shade = 0.65 + 0.35 * (4.0 * rib * (1.0 - rib));
                            out.ribbons.push(RibbonVert {
                                p: q[m].arr(),
                                t: [n.x, n.y, n.z, 1.0],
                                c: [skin.x * shade, skin.y * shade, skin.z * shade, 0.0],
                            });
                        }
                    }
                }
            };
            for w in tips.windows(2) {
                panel(p2, w[0], w[1], 0.20);
            }
            panel(p1, p2 + (tips[4] - p2) * 0.98, heel, 0.16);
            panel(p1, p2, p2 + (tips[4] - p2) * 0.98, 0.0);
            panel(p0, p1, heel, 0.10);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::audio::AudioFeel;
    use super::super::body::MALE;
    use super::*;

    #[test]
    fn guests_only_show_up_in_loud_music_and_leave_again() {
        let sk = Skeleton::new(&MALE);
        let (dt, view) = (1.0 / 60.0, View::default());
        let visit = |energy: f32| {
            let (mut t, mut g) = (Titan::new(&sk, 0.4), Dragon::new(0.4));
            let mut d = Director::new(0.4, v3(1130.0, 900.0, 2320.0));
            let mut a = AudioFeel::default();
            let (mut titan, mut dragon) = (0, 0);
            for _ in 0..60 * 100 {
                let s = a.synth(dt, energy, 140.0);
                let f = a.step(dt, s);
                d.step(dt, &f);
                t.step(dt, &f, &mut d, &view);
                g.step(dt, &f, &mut d, &view);
                titan += t.awake() as usize;
                dragon += (g.t >= 0.0) as usize;
                assert!(g.spine.iter().all(|p| p.len().is_finite()));
            }
            (titan as f32 / 6000.0, dragon as f32 / 6000.0)
        };
        let (t, g) = visit(1.0);
        assert!((0.1..0.75).contains(&t), "titan on screen {t}");
        assert!((0.08..0.45).contains(&g), "dragon on screen {g}");
        assert_eq!(visit(0.12), (0.0, 0.0), "calm songs stay undisturbed");
    }
}
