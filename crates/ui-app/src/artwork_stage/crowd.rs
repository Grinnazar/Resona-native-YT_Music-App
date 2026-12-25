//! The crowd: independent people with their own timing, stamina and attention span.
//! Quiet music lets them stroll, chat and sway with torches; heavy music turns them into a pit.

use std::f32::consts::PI;

use super::audio::Feel;
use super::body::{Skeleton, b};
use super::director::{Director, Particle, View};
use super::frame::*;
use super::math::*;
use super::performers::{Core, Torso, bang, wander};
use super::rig::*;
use super::world::plateau_height;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Doing {
    Stand,
    Stroll,
    Chat,
    Sway,
    Nod,
    Bang,
    Jump,
    Fist,
    Horns,
    Mosh,
    Cheer,
    /// Turned toward the volcano, shielding the face.
    Awe,
}

struct Fan {
    female: bool,
    core: Core,
    /// Preferred spot as (normalized screen x, depth), so any window shape stays populated.
    spot: (f32, f32),
    home: V3,
    goal: V3,
    doing: Doing,
    until: f64,
    /// Timing error in beats: nobody claps like a machine.
    lag: f32,
    /// How easily this person goes wild, `[0, 1]`.
    wild: f32,
    id: f32,
    side: usize,
    hands: [Spring3; 2],
    tint: V3,
    torch: bool,
    torch_acc: f32,
    react: f32,
    faces_stage: bool,
    bones: Option<Bones>,
}

pub struct Crowd {
    fans: Vec<Fan>,
    male: Skeleton,
    female: Skeleton,
    rng: Rng,
    aspect: f32,
    t: f32,
    pit: V3,
    active: usize,
}

impl Crowd {
    pub fn new(male: &Skeleton, female: &Skeleton, seed: f32) -> Self {
        let mut rng = Rng::new((seed * 7.7e5) as u32 + 5);
        let mut fans = Vec::new();
        // Stratified over both flanks so any prefix of the list is still evenly spread.
        for i in 0..Quality::BEAUTIFUL.crowd {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let u = ((i / 2) as f32 * 0.618 + rng.f() * 0.10).fract();
            let v = ((i / 2) as f32 * 0.755 + rng.f() * 0.12).fract();
            let z = 14.8 + 17.5 * v * v.sqrt();
            let hue = rng.f();
            let lum = rng.r(1.0, 2.6);
            let tint = match (hue * 5.0) as usize {
                0 => v3(1.5, 0.7, 0.65),
                1 => v3(0.7, 0.95, 1.3),
                2 => v3(1.15, 1.0, 0.75),
                _ => v3(0.95, 0.95, 1.0),
            } * lum;
            let female = rng.f() < 0.42;
            let scale = if female {
                rng.r(0.90, 0.98)
            } else {
                rng.r(0.96, 1.07)
            };
            fans.push(Fan {
                female,
                core: Core::new(V3::ZERO, PI, 0.11, scale, rng.r(0.85, 1.2)),
                spot: (side * (0.27 + 0.78 * u), z),
                home: V3::ZERO,
                goal: V3::ZERO,
                doing: Doing::Stand,
                until: rng.r(0.0, 6.0) as f64,
                lag: rng.s() * 0.07,
                wild: rng.f(),
                id: i as f32 + seed * 37.0,
                side: (rng.f() < 0.65) as usize,
                hands: [Spring3::default(); 2],
                tint,
                torch: i % 7 == 3,
                torch_acc: 0.0,
                react: 0.0,
                faces_stage: rng.f() < 0.8,
                bones: None,
            });
        }
        Self {
            fans,
            male: male.clone(),
            female: female.clone(),
            rng,
            aspect: 0.0,
            t: seed * 100.0,
            pit: V3::ZERO,
            active: 0,
        }
    }

    fn layout(&mut self, d: &Director, view: &View) {
        let first = self.aspect == 0.0;
        self.aspect = view.aspect;
        let at = |s: (f32, f32)| {
            let x = s.0 * s.1 * d.cam.tanf * view.aspect;
            v3(x, plateau_height(x, s.1), s.1)
        };
        self.pit = at((0.86, 24.0));
        for f in &mut self.fans {
            f.home = at(f.spot);
            f.goal = f.home;
            if first {
                let yaw = PI + self.rng.s() * 0.5;
                f.core.center = f.home;
                f.core.yaw = Spring::at(yaw);
                f.core.steps = Stepper::new(f.home, yaw, 0.11);
            }
        }
    }

    pub fn step(&mut self, dt: f32, f: &Feel, d: &mut Director, view: &View, count: usize) {
        self.t += dt;
        if (self.aspect - view.aspect).abs() > 0.01 {
            self.layout(d, view);
        }
        let n = count.min(self.fans.len());
        self.active = n;
        // Personal space: a soft push that also ripples bumps through the pit.
        let mut push = vec![V3::ZERO; n];
        for i in 0..n {
            for j in i + 1..n {
                let v = self.fans[i].core.center - self.fans[j].core.center;
                let d2 = v.x * v.x + v.z * v.z;
                if d2 < 0.72 {
                    let l = d2.sqrt().max(0.05);
                    let p = v3(v.x, 0.0, v.z) * ((0.85 - l) * 3.2 / l);
                    push[i] += p;
                    push[j] -= p;
                }
            }
        }
        for i in 0..n {
            let buddy = (0..n)
                .filter(|&j| j != i)
                .min_by(|&a, &c| {
                    let q = |j: usize| (self.fans[j].core.center - self.fans[i].core.center).len();
                    q(a).total_cmp(&q(c))
                })
                .map(|j| self.fans[j].core.center);
            let sk = if self.fans[i].female {
                &self.female
            } else {
                &self.male
            };
            self.fans[i].step(
                dt,
                f,
                d,
                &mut self.rng,
                self.t,
                push[i],
                self.pit,
                buddy,
                sk,
            );
        }
    }

    pub fn write(&self, out: &mut FrameData, d: &Director) {
        for female in [false, true] {
            let first = (out.bones.len() / BONE_TEXELS) as u32;
            let mut count = 0;
            for f in self.fans[..self.active]
                .iter()
                .filter(|f| f.female == female)
            {
                let Some(bn) = &f.bones else { continue };
                if (first + count) as usize >= MAX_CHARS {
                    break;
                }
                let sk = if female { &self.female } else { &self.male };
                let t = f.tint;
                bn.write(
                    sk,
                    &mut out.bones,
                    [t.x, t.y, t.z, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    None,
                );
                count += 1;
                f.write_props(out, bn, d);
            }
            if count > 0 {
                let mesh = if female {
                    Skin::FanFemale
                } else {
                    Skin::FanMale
                };
                out.skins.push(SkinDraw { mesh, first, count });
            }
        }
    }
}

impl Fan {
    fn choose(&mut self, f: &Feel, rng: &mut Rng) {
        let k = sat(f.intensity * 0.85 + self.wild * 0.30 - 0.08);
        // (what, preferred intensity, tolerance, popularity)
        let table = [
            (Doing::Stand, 0.10, 0.35, 0.8),
            (Doing::Stroll, 0.08, 0.38, 1.3),
            (Doing::Chat, 0.12, 0.30, 0.7),
            (Doing::Sway, 0.30, 0.28, if self.torch { 3.0 } else { 0.9 }),
            (Doing::Nod, 0.50, 0.32, 1.4),
            (Doing::Bang, 0.90, 0.38, 1.4),
            (Doing::Jump, 0.92, 0.30, 1.1),
            (Doing::Fist, 0.75, 0.32, 1.0),
            (Doing::Horns, 0.85, 0.36, 1.1),
            (
                Doing::Mosh,
                1.05,
                0.26,
                if self.home.x > 0.0 { 1.5 } else { 0.0 },
            ),
        ];
        let w = |e: &(Doing, f32, f32, f32)| {
            let again = if e.0 == self.doing { 0.15 } else { 1.0 };
            again * (1.0 - ((k - e.1) / e.2).abs()).max(0.0) * e.3
        };
        let mut r = rng.f() * table.iter().map(w).sum::<f32>();
        let mut next = Doing::Nod;
        for e in &table {
            r -= w(e);
            if r <= 0.0 && w(e) > 0.0 {
                next = e.0;
                break;
            }
        }
        self.doing = next;
        self.until = f.beat + rng.r(8.0, 26.0) as f64;
        self.side = (rng.f() < 0.6) as usize;
        self.goal = match next {
            Doing::Stroll => self.home + v3(rng.s() * 4.5, 0.0, rng.s() * 3.5),
            _ => self.home + v3(rng.s() * 0.8, 0.0, rng.s() * 0.8),
        };
    }

    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        dt: f32,
        f: &Feel,
        d: &mut Director,
        rng: &mut Rng,
        time: f32,
        push: V3,
        pit: V3,
        buddy: Option<V3>,
        sk: &Skeleton,
    ) {
        let k = f.intensity;
        // --- Decisions ---
        if d.blast {
            // The shock wave needs a moment to register; some people never look away from the band.
            self.react = if rng.f() < 0.85 {
                rng.r(0.15, 0.9)
            } else {
                0.0
            };
        }
        if self.react > 0.0 {
            self.react -= dt;
            if self.react <= 0.0 {
                self.doing = Doing::Awe;
                self.until = f.beat + rng.r(7.0, 13.0) as f64;
            }
        }
        if f.drop_fired && k > 0.55 && self.doing != Doing::Awe && rng.f() < 0.45 + 0.4 * self.wild
        {
            self.doing = if rng.f() < 0.65 {
                Doing::Jump
            } else {
                Doing::Fist
            };
            self.until = f.beat + rng.r(7.0, 15.0) as f64;
        }
        if f.beat >= self.until || self.until > f.beat + 40.0 {
            if self.doing == Doing::Awe && k > 0.3 {
                self.doing = Doing::Cheer;
                self.until = f.beat + rng.r(5.0, 10.0) as f64;
            } else {
                self.choose(f, rng);
            }
        }
        let doing = self.doing;
        let amp = (0.35 + 0.75 * k) * (0.7 + 0.5 * self.wild);
        let beat = (f.beat % 4096.0) as f32 + 0.05 + self.lag + 0.04 * wander(time * 0.3, self.id);
        let h = bang(beat);
        let sway = (beat * PI * 0.5 + self.id * 0.2).sin();
        let look = wander(time * 0.23, self.id + 0.3);

        // --- Locomotion ---
        let pos = self.core.center;
        let mut to = v3(self.goal.x - pos.x, 0.0, self.goal.z - pos.z);
        let mut top = if doing == Doing::Stroll {
            1.05 + 0.25 * self.wild
        } else {
            0.9
        };
        if doing == Doing::Mosh {
            // Circle pit: chase a point running around the centre, bouncing off everybody else.
            let c = v3(pos.x - pit.x, 0.0, pos.z - pit.z);
            let r = c.len().max(0.1);
            let tangent = v3(-c.z, 0.0, c.x) * (1.0 / r);
            let want_r = 1.7 + 1.1 * wander(time * 0.5, self.id + 0.7).abs();
            to = tangent * 2.6 - c * ((r - want_r) * 1.2 / r);
            top = if r > 6.0 { 2.4 } else { 1.9 + 0.8 * self.wild };
        }
        let dist = to.len();
        let want = if dist > 0.18 {
            to.norm() * top.min(dist * 1.6)
        } else {
            V3::ZERO
        };
        self.core.vel += (want + push - self.core.vel) * approach(5.0, dt);
        let speed = self.core.vel.len();
        let walk = sat(speed * 1.5 - 0.25);

        // --- Facing ---
        let stage_yaw = if self.faces_stage {
            (-pos.x * 0.8).atan2(6.0 - pos.z) + 0.35 * look
        } else {
            0.45 + 0.8 * look
        };
        let mut yaw = match doing {
            Doing::Awe => (d.crater.x - pos.x).atan2(d.crater.z - pos.z) + 0.15 * look,
            Doing::Chat => buddy.map_or(stage_yaw, |o| (o.x - pos.x).atan2(o.z - pos.z)),
            _ => stage_yaw,
        };
        let heading = self.core.vel.x.atan2(self.core.vel.z);
        yaw += wrap_pi(heading - yaw) * walk;

        // --- Body ---
        let mut t = Torso {
            pel: v3(0.05 * wander(time * 0.24, self.id + 0.1), -0.01, 0.0),
            hips: v3(0.0, 0.0, 0.07 * wander(time * 0.24, self.id + 0.1)),
            spine: v3(0.04, 0.0, 0.0),
            chest: v3(
                0.04,
                0.10 * look,
                -0.04 * wander(time * 0.24, self.id + 0.1),
            ),
            neck: v3(0.04, 0.16 * look, 0.0),
            head: v3(
                -0.04 + 0.10 * wander(time * 0.31, self.id + 0.2),
                0.42 * look * (1.0 - 0.6 * k),
                0.0,
            ),
        };
        // Hand offsets from the shoulders in a body-facing frame.
        let stride = self.core.steps.stride(self.core.yaw.x) * walk;
        let mut hr = [
            v3(-0.12, -0.52, 0.06 - 0.55 * stride),
            v3(0.12, -0.52, 0.06 + 0.55 * stride),
        ];
        let mut air = 0.0;
        self.core.steps.half_width = 0.10 + 0.07 * k;
        match doing {
            Doing::Stand | Doing::Stroll => {
                t.head.x += 0.06 * h * k;
                if self.wild > 0.6 && walk < 0.3 {
                    // Arms folded.
                    hr = [v3(0.13, -0.27, 0.23), v3(-0.13, -0.24, 0.25)];
                }
            }
            Doing::Chat => {
                // Talks with the hands.
                let g = wander(time * 1.3, self.id + 0.4);
                let e = wander(time * 1.1, self.id + 0.5);
                hr[1] = v3(0.06 + 0.10 * g, -0.22 + 0.14 * e, 0.32);
                hr[0] = v3(-0.08, -0.36 + 0.10 * g.max(0.0), 0.24);
                t.head.x += 0.10 * e;
                t.chest.z += 0.05 * g;
            }
            Doing::Sway => {
                t.pel.x += 0.09 * sway;
                t.hips.z += 0.07 * sway;
                t.spine.z -= 0.10 * sway;
                t.chest.z -= 0.08 * sway;
                t.head.z += 0.10 * sway;
                hr[self.side] = v3(-0.10 * sway, 0.50, 0.08);
                if self.wild > 0.5 && !self.torch {
                    hr[1 - self.side] = v3(-0.10 * sway, 0.48, 0.08);
                }
            }
            Doing::Nod => {
                t.pel.y -= 0.022 * h * amp;
                t.pel.x += 0.03 * sway;
                t.chest.x += 0.08 * h * amp;
                t.neck.x += 0.14 * h * amp;
                t.head.x += 0.30 * h * amp;
            }
            Doing::Bang => {
                let slow = self.wild < 0.4;
                let h = if slow { bang(beat * 0.5) } else { h };
                self.core.steps.stagger = 0.10 * (self.side as f32 * 2.0 - 1.0);
                t.pel += v3(0.0, -0.05 - 0.05 * h, -0.05 - 0.05 * h) * amp;
                t.hips.x += (0.10 + 0.16 * h) * amp;
                t.spine.x += (0.10 + 0.24 * h) * amp;
                t.chest.x += (0.05 + 0.30 * h) * amp;
                t.neck.x += (-0.06 + 0.40 * h) * amp;
                t.head.x += (-0.18 + 0.66 * h) * amp;
                t.head.z += 0.12 * sway * self.wild;
                hr[0] = v3(-0.05, -0.40, 0.20 + 0.10 * h);
                hr[1] = v3(0.05, -0.40, 0.20 + 0.10 * h);
            }
            Doing::Jump => {
                // Ballistic: height follows from how long the feet are off the ground.
                let p = (beat + 0.02).rem_euclid(1.0);
                let fly = 0.70;
                let ground = 1.0 - fly;
                if p > ground {
                    let x = (p - ground) / fly;
                    let secs = fly * f.beat_len();
                    air = (9.81 * secs * secs / 8.0).min(0.30)
                        * 1.25
                        * 4.0
                        * x
                        * (1.0 - x)
                        * (0.55 + 0.45 * amp);
                    t.pel.y += 0.015;
                } else {
                    t.pel.y -= 0.11 * (p / ground * PI).sin();
                    t.hips.x += 0.12;
                    t.spine.x += 0.10;
                }
                t.head.x += 0.16 * h;
                let up = 0.38 + 0.12 * h;
                hr[self.side] = v3(0.0, up, 0.14);
                hr[1 - self.side] = if self.wild > 0.55 {
                    v3(0.0, up - 0.05, 0.16)
                } else {
                    v3(0.0, -0.24, 0.24)
                };
            }
            Doing::Fist => {
                let pump = h;
                t.pel.y -= 0.03 * h * amp;
                t.chest.x += 0.08 * h;
                t.chest.y += (self.side as f32 * 2.0 - 1.0) * -0.22;
                t.head.x += 0.16 * h;
                hr[self.side] = v3(0.02, 0.24 + 0.30 * pump, 0.20 + 0.06 * pump);
            }
            Doing::Horns => {
                t.pel.y -= 0.03 * h * amp;
                t.neck.x += 0.12 * h * amp;
                t.head.x += 0.24 * h * amp;
                hr[self.side] = v3(0.05 * sway, 0.50 - 0.07 * h, 0.12);
                if self.wild > 0.7 {
                    hr[1 - self.side] = v3(0.05 * sway, 0.48 - 0.07 * h, 0.12);
                }
            }
            Doing::Mosh => {
                t.hips.x += 0.16;
                t.spine.x += 0.16;
                t.chest.y += 0.35 * (beat * PI).sin();
                t.head.x += 0.18 * h;
                hr[0] = v3(-0.12, -0.14, 0.32 + 0.12 * stride);
                hr[1] = v3(0.12, -0.14, 0.32 - 0.12 * stride);
            }
            Doing::Cheer => {
                let w = (time * 7.0 + self.id).sin();
                t.chest.x -= 0.10;
                t.head.x -= 0.16;
                t.pel.y += 0.02 * w;
                hr[0] = v3(-0.12 + 0.03 * w, 0.48, 0.06);
                hr[1] = v3(0.12 + 0.03 * w, 0.48, 0.06);
            }
            Doing::Awe => {
                t.pel += v3(0.0, -0.07, -0.08);
                t.hips.x += 0.10;
                t.spine.x += 0.08;
                t.head.x -= 0.10;
                hr[self.side] = v3(if self.side == 0 { 0.16 } else { -0.16 }, 0.16, 0.30);
            }
        }
        self.core.air = air;
        let (mut pose, _) = self.core.step(dt, yaw, &t, &plateau_height);
        let pre = Bones::solve(sk, &pose);
        let chest = pre.x[b::CHEST];
        let s = self.core.scale;
        let frame = Quat::ry(self.core.yaw.x).nlerp(chest.q, 0.45);
        for i in 0..2 {
            let sx = if i == 0 { -1.0 } else { 1.0 };
            let mut rel = hr[i];
            if self.torch && i == self.side && !matches!(doing, Doing::Mosh | Doing::Awe) {
                rel = rel.lerp(
                    v3(0.08 * sx, 0.34, 0.18),
                    if rel.y < 0.2 { 1.0 } else { 0.0 },
                );
            }
            let sho = pre.x[b::UARM[i]].p;
            // The spring lives in body space so locomotion never drags the hands behind.
            let r = self.hands[i].step(frame.rot(rel * s), 3.1 * self.core.snap, 0.60, dt);
            pose.hands[i] = HandGoal {
                pos: sho + r,
                pole: chest.q.rot(if rel.y > 0.15 {
                    v3(sx, -0.1, -0.35)
                } else {
                    v3(sx * 0.8, -0.5, -0.8)
                }),
                rot: None,
            };
        }
        pose.hair = self.core.swing_hair(dt, &pre.x[b::HEAD]);
        let bones = Bones::solve(sk, &pose);

        if self.torch {
            let tip = self.torch_tip(&bones);
            self.torch_acc += dt * 22.0;
            while self.torch_acc > 1.0 {
                self.torch_acc -= 1.0;
                let (a, c) = (rng.s(), rng.f());
                d.spawn(Particle {
                    p: tip + v3(a * 0.03, 0.02, 0.0),
                    v: self.core.vel * 0.4 + v3(a * 0.15, 0.75 + 0.5 * c, 0.0),
                    r: 0.10 + 0.05 * c,
                    grow: -0.06,
                    life: 0.34 + 0.22 * c,
                    gravity: -1.0,
                    drag: 0.8,
                    color: v3(1.2, 0.95, 0.70),
                    alpha: 0.9,
                    kind: Fx::Flame,
                    rnd: c,
                    ..Particle::default()
                });
            }
        }
        self.bones = Some(bones);
    }

    fn torch_tip(&self, bn: &Bones) -> V3 {
        let sx = if self.side == 0 { -1.0 } else { 1.0 };
        let palm = bn.x[b::HAND[self.side]].pt(v3(sx * 0.07, -0.02, 0.0) * bn.scale);
        palm + (V3::Y + bn.x[b::CHEST].q.rot(v3(0.0, 0.0, 0.25))).norm() * 0.42
    }

    fn write_props(&self, out: &mut FrameData, bn: &Bones, _d: &Director) {
        let s = bn.scale;
        let skin = [0.30, 0.18, 0.13, 0.2];
        for i in 0..2 {
            let sx = if i == 0 { -1.0 } else { 1.0 };
            let hand = &bn.x[b::HAND[i]];
            let mut seg = |a: V3, c: V3, r: f32| {
                let (a, c) = (hand.pt(a * s), hand.pt(c * s));
                out.capsules.push(CapsuleInst {
                    a: [a.x, a.y, a.z, r * s],
                    b: [c.x, c.y, c.z, r * 0.85 * s],
                    c: skin,
                });
            };
            let horns = self.doing == Doing::Horns || self.doing == Doing::Jump && self.wild > 0.6;
            // Closed knuckles, plus two raised fingers for the horns.
            seg(
                v3(sx * 0.098, -0.022, 0.024),
                v3(sx * 0.094, -0.022, -0.024),
                0.020,
            );
            if horns {
                seg(
                    v3(sx * 0.095, 0.0, 0.030),
                    v3(sx * 0.185, 0.006, 0.040),
                    0.0105,
                );
                seg(
                    v3(sx * 0.090, 0.0, -0.028),
                    v3(sx * 0.165, 0.006, -0.042),
                    0.0095,
                );
            } else if matches!(
                self.doing,
                Doing::Cheer | Doing::Sway | Doing::Awe | Doing::Chat
            ) {
                for (z, l) in [
                    (0.030, 0.075),
                    (0.010, 0.085),
                    (-0.010, 0.08),
                    (-0.028, 0.062),
                ] {
                    seg(
                        v3(sx * 0.09, -0.004, z),
                        v3(sx * (0.09 + l), -0.012, z * 1.7),
                        0.0095,
                    );
                }
            }
        }
        if self.torch {
            let tip = self.torch_tip(bn);
            let sx = if self.side == 0 { -1.0 } else { 1.0 };
            let palm = bn.x[b::HAND[self.side]].pt(v3(sx * 0.07, -0.02, 0.0) * s);
            let low = palm - (tip - palm) * 0.45;
            out.capsules.push(CapsuleInst {
                a: [low.x, low.y, low.z, 0.013],
                b: [tip.x, tip.y, tip.z, 0.020],
                c: [0.06, 0.035, 0.02, 0.1],
            });
            let fl = 0.8
                + 0.2 * (self.id * 9.0 + out.globals.first().map_or(0.0, |g| g[0]) * 11.0).sin();
            out.particles.push(ParticleInst {
                p: [tip.x, tip.y + 0.12, tip.z - 0.05, 1.25],
                s: [0.0, 0.0, 0.0, Fx::Glow as u8 as f32],
                c: [0.34 * fl, 0.125 * fl, 0.03 * fl, 1.0],
                e: [0.0, 0.0, 0.0, 0.0],
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::audio::AudioFeel;
    use super::super::body::{FEMALE, MALE};
    use super::*;

    fn run(energy: f32) -> (Crowd, f32) {
        let (m, w) = (Skeleton::new(&MALE), Skeleton::new(&FEMALE));
        let mut c = Crowd::new(&m, &w, 0.3);
        let mut d = Director::new(0.3, v3(1130.0, 900.0, 2320.0));
        let mut a = AudioFeel::default();
        let (dt, view) = (1.0 / 60.0, View::default());
        let mut travel = 0.0;
        for i in 0..60 * 20 {
            let s = a.synth(dt, energy, 128.0);
            let f = a.step(dt, s);
            d.step(dt, &f);
            c.step(dt, &f, &mut d, &view, 30);
            if i > 600 {
                travel += c.fans[..30]
                    .iter()
                    .map(|f| f.core.vel.len() * dt)
                    .sum::<f32>();
            }
        }
        (c, travel / 30.0)
    }

    #[test]
    fn calm_music_strolls_and_heavy_music_goes_wild() {
        let (calm, walked) = run(0.12);
        assert!(walked > 1.0, "people stroll when it is quiet ({walked} m)");
        let has =
            |c: &Crowd, p: &[Doing]| c.fans[..30].iter().filter(|f| p.contains(&f.doing)).count();
        assert_eq!(has(&calm, &[Doing::Jump, Doing::Mosh, Doing::Bang]), 0);
        let (heavy, _) = run(1.0);
        let wild = has(
            &heavy,
            &[
                Doing::Jump,
                Doing::Mosh,
                Doing::Bang,
                Doing::Horns,
                Doing::Fist,
            ],
        );
        assert!(wild > 18, "{wild} of 30 are going wild");
        for f in &heavy.fans[..30] {
            assert!(
                f.bones
                    .as_ref()
                    .is_some_and(|b| b.x.iter().all(|x| x.p.len().is_finite()))
            );
        }
    }
}
