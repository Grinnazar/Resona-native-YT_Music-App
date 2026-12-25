//! The band. Every performer is driven by springs chasing musical targets, so accents overshoot,
//! settle and overlap like real bodies instead of replaying clips.

use std::f32::consts::{PI, TAU};

use super::audio::Feel;
use super::body::{Skeleton, b};
use super::director::{Director, Particle, View};
use super::frame::*;
use super::math::*;
use super::props::{CYMBALS, inst};
use super::rig::*;

/// Rotation targets are `(pitch, yaw, roll)` per spine segment, all in radians.
#[derive(Clone, Copy, Debug, Default)]
pub struct Torso {
    /// Pelvis offset from its neutral spot in the body frame (x right, y up, z forward).
    pub pel: V3,
    pub hips: V3,
    pub spine: V3,
    pub chest: V3,
    pub neck: V3,
    pub head: V3,
}

/// Spring-damped torso plus footwork, shared by the band and the crowd.
#[derive(Clone, Debug)]
pub struct Core {
    pub center: V3,
    pub vel: V3,
    pub yaw: Spring,
    pub steps: Stepper,
    pel: Spring3,
    rot: [Spring3; 5],
    pub scale: f32,
    /// Spring speed multiplier: heavy bodies ~0.85, wiry ones ~1.2.
    pub snap: f32,
    pub air: f32,
    hair: [Spring3; 2],
}

impl Core {
    pub fn new(center: V3, yaw: f32, half_width: f32, scale: f32, snap: f32) -> Self {
        Self {
            center,
            vel: V3::ZERO,
            yaw: Spring::at(yaw),
            steps: Stepper::new(center, yaw, half_width),
            pel: Spring3::default(),
            rot: [Spring3::default(); 5],
            scale,
            snap,
            air: 0.0,
            hair: [Spring3::at(V3::ZERO); 2],
        }
    }

    /// Integrates root motion and springs, returns a pose whose hands still hang at the sides.
    pub fn step(
        &mut self,
        dt: f32,
        yaw: f32,
        t: &Torso,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> (Pose, bool) {
        let yt = self.yaw.x + wrap_pi(yaw - self.yaw.x);
        self.yaw.step(yt, 1.1, 0.9, dt);
        self.center += self.vel * dt;
        self.center.y = ground(self.center.x, self.center.z);
        let landed = self
            .steps
            .step(dt, self.center, self.yaw.x, self.vel, ground);
        let s = self.snap;
        let pel = self.pel.step(t.pel, 2.9 * s, 0.55, dt);
        // Frequencies rise toward the head but damping falls: energy whips up the spine.
        let tune = [
            (2.8, 0.62),
            (3.1, 0.60),
            (3.5, 0.56),
            (4.1, 0.50),
            (4.6, 0.46),
        ];
        let want = [t.hips, t.spine, t.chest, t.neck, t.head];
        let mut r = [V3::ZERO; 5];
        for i in 0..5 {
            r[i] = self.rot[i].step(want[i], tune[i].0 * s, tune[i].1, dt);
        }
        let q = |v: V3| Quat::ypr(v.y, v.x, v.z);
        let yaw = self.yaw.x;
        let body = Quat::ry(yaw);
        let sup = self.steps.support();
        // Weight sits between the feet while standing and leads them while moving.
        let mix = 0.62 - 0.35 * sat(self.vel.len());
        let base = v3(self.center.x, 0.0, self.center.z).lerp(v3(sup.x, 0.0, sup.z), mix);
        let spread = (self.steps.feet[0].pos - self.steps.feet[1].pos).len();
        let sink = 0.10 * spread * spread;
        let lean = body.conj().rot(self.vel) * 0.055;
        let root = v3(base.x, self.center.y + self.air, base.z)
            + body.rot(v3(pel.x, 0.955 - 0.016 - sink + pel.y, pel.z)) * self.scale;
        let root_q = body * Quat::ypr(r[0].y, r[0].x + lean.z, r[0].z - lean.x);
        let feet = self.steps.goals(self.center, yaw, self.air);
        let rest = |sx: f32| HandGoal {
            pos: root + body.rot(v3(sx * 0.30, -0.10, 0.06)) * self.scale,
            pole: body.rot(v3(sx * 0.5, 0.0, -1.0)),
            rot: None,
        };
        let pose = Pose {
            root,
            root_q,
            spine: q(r[1]),
            chest: q(r[2]),
            neck: q(r[3]),
            head: q(r[4]),
            shrug: [0.0; 2],
            hands: [rest(-1.0), rest(1.0)],
            feet,
            scale: self.scale,
            hair: [Quat::ID; 2],
        };
        (pose, landed)
    }

    /// Sculpted crowd hair swings as a two-link pendulum lagging behind the skull.
    pub fn swing_hair(&mut self, dt: f32, head: &Xf) -> [Quat; 2] {
        let root = head.pt(v3(0.0, 0.10, -0.085));
        let mut out = [Quat::ID; 2];
        let mut anchor = root;
        for (i, len) in [0.20f32, 0.22].iter().enumerate() {
            let h = &mut self.hair[i];
            if (h.x - anchor).len() > 1.5 {
                *h = Spring3::at(anchor - V3::Y * *len);
            }
            h.v += (V3::Y * -9.81 - h.v * 2.2) * dt;
            h.x += h.v * dt;
            let d = (h.x - anchor).norm_or(-V3::Y);
            // Keep it outside the back of the head and neck.
            let back = head.q.rot(-V3::Z);
            let push = 0.12 - d.dot(back);
            let d = if push > 0.0 {
                (d + back * push).norm()
            } else {
                d
            };
            let fixed = anchor + d * *len;
            h.v += (fixed - h.x) * (0.85 / dt.max(1e-3));
            h.x = fixed;
            out[i] = Quat::from_pairs(-V3::Y, V3::Z, d, head.q.rot(V3::Z));
            anchor = fixed;
        }
        out
    }
}

/// Head-down pulse: fast whip down landing on the beat, slower recovery.
pub fn bang(phase: f32) -> f32 {
    let p = phase.rem_euclid(1.0);
    let q = if p < 0.62 {
        p / 0.62 * 0.5
    } else {
        0.5 + (p - 0.62) / 0.38 * 0.5
    };
    (0.5 + 0.5 * (q * TAU).cos()).powf(1.25)
}

/// Smooth wandering value in `[-1, 1]`, unique per `id`.
pub fn wander(t: f32, id: f32) -> f32 {
    perlin3(v3(t, id * 13.7, 0.5), 0) * 1.6
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    Groove,
    Bang,
    HalfTime,
    Windmill,
    LeanBack,
    Stomp,
    Salute,
}

fn add(t: &mut Torso, o: &Torso) {
    t.pel += o.pel;
    t.hips += o.hips;
    t.spine += o.spine;
    t.chest += o.chest;
    t.neck += o.neck;
    t.head += o.head;
}

/// Torso targets for a move. `beat` already contains the performer's lead time.
fn torso_for(m: Move, beat: f32, amp: f32, wild: f32, bpm: f32) -> Torso {
    let h = bang(beat);
    let sway = (beat * PI * 0.5).sin();
    let mut t = Torso {
        pel: v3(0.045 * sway * amp, -0.012 - 0.018 * h * amp, 0.0),
        hips: v3(0.02, 0.05 * sway, 0.045 * sway) * amp,
        spine: v3(0.05, 0.0, -0.03 * sway * amp),
        chest: v3(
            0.05 + 0.03 * h * amp,
            -0.05 * sway * amp,
            -0.03 * sway * amp,
        ),
        neck: v3(0.06 + 0.05 * h * amp, 0.0, 0.0),
        head: v3(0.02 + 0.10 * h * amp, 0.06 * sway, 0.03 * sway),
    };
    match m {
        Move::Groove | Move::Salute => {}
        Move::Bang => add(
            &mut t,
            &Torso {
                pel: v3(0.0, -0.035 - 0.050 * h, -0.05 - 0.05 * h) * amp,
                hips: v3(0.10 + 0.10 * h, 0.0, 0.0) * amp,
                spine: v3(0.12 + 0.13 * h, 0.0, 0.0) * amp,
                chest: v3(0.10 + 0.20 * h, 0.05 * sway, 0.0) * amp,
                neck: v3(-0.05 + 0.38 * bang(beat - 0.05), 0.0, 0.0) * amp,
                head: v3(
                    -0.16 + 0.62 * bang(beat - 0.09),
                    0.10 * sway * wild,
                    0.10 * sway * wild,
                ) * amp,
            },
        ),
        Move::HalfTime => {
            let p = beat * 0.5;
            let h = bang(p);
            add(
                &mut t,
                &Torso {
                    pel: v3(0.0, -0.05 - 0.09 * h, -0.05 - 0.10 * h) * amp,
                    hips: v3(0.08 + 0.26 * h, 0.0, 0.0) * amp,
                    spine: v3(-0.04 + 0.32 * h, 0.0, 0.0) * amp,
                    chest: v3(-0.10 + 0.40 * h, 0.0, 0.0) * amp,
                    neck: v3(-0.12 + 0.44 * bang(p - 0.03), 0.0, 0.0) * amp,
                    head: v3(-0.26 + 0.72 * bang(p - 0.05), 0.0, 0.12 * sway) * amp,
                },
            );
        }
        Move::Windmill => {
            // One revolution per beat, halved when the song is too fast for a neck.
            let rate = if bpm > 138.0 { 0.5 } else { 1.0 };
            let (s, c) = (beat * rate * TAU).sin_cos();
            add(
                &mut t,
                &Torso {
                    pel: v3(-0.035 * s, -0.09, -0.10) * amp,
                    hips: v3(0.26 + 0.05 * c, 0.05 * s, 0.05 * s) * amp,
                    spine: v3(0.24 + 0.08 * c, 0.08 * s, 0.08 * s) * amp,
                    chest: v3(0.24 + 0.16 * c, 0.14 * s, 0.16 * s) * amp,
                    neck: v3(0.10 + 0.30 * c, 0.10 * s, 0.32 * s) * amp,
                    head: v3(0.06 + 0.46 * c, 0.20 * s, 0.52 * s) * amp,
                },
            );
        }
        Move::LeanBack => add(
            &mut t,
            &Torso {
                pel: v3(0.03 * sway, -0.085, 0.13) * amp,
                hips: v3(-0.17, 0.05 * sway, 0.0) * amp,
                spine: v3(-0.20, 0.06 * sway, 0.0) * amp,
                chest: v3(-0.22 - 0.03 * h, 0.08 * sway, 0.05 * sway) * amp,
                neck: v3(-0.24, 0.0, 0.06 * sway) * amp,
                head: v3(-0.30 + 0.12 * h, 0.16 * sway, 0.12 * sway) * amp,
            },
        ),
        Move::Stomp => add(
            &mut t,
            &Torso {
                pel: v3(0.0, -0.03 - 0.045 * h, -0.02) * amp,
                hips: v3(0.08, 0.0, 0.0) * amp,
                spine: v3(0.10 + 0.05 * h, 0.0, 0.0) * amp,
                chest: v3(0.08 + 0.10 * h, 0.0, 0.0) * amp,
                neck: v3(0.02 + 0.14 * h, 0.0, 0.0) * amp,
                head: v3(-0.04 + 0.30 * h, 0.0, 0.0) * amp,
            },
        ),
    }
    t
}

/// Keeps the eyes on the audience: the head counters part of the forward lean below it.
fn level_head(t: &mut Torso, amount: f32) {
    let lean = t.hips.x + t.spine.x + t.chest.x + t.neck.x;
    t.head.x -= (lean + 0.04) * amount;
    t.head.z -= (t.hips.z + t.spine.z + t.chest.z) * amount * 0.6;
}

/// Shared "what do I do for the next bars" logic with no immediate repeats.
struct Mover {
    now: Move,
    until: f64,
    amp: Spring,
    roam: V3,
    roam_until: f64,
}

impl Mover {
    fn new() -> Self {
        Self {
            now: Move::Groove,
            until: 0.0,
            amp: Spring::at(0.4),
            roam: V3::ZERO,
            roam_until: 0.0,
        }
    }

    fn update(&mut self, rng: &mut Rng, f: &Feel, table: &[(Move, f32, f32)]) {
        let k = f.intensity;
        if f.beat >= self.until || (f.drop_fired && f.beat + 6.0 < self.until) {
            let pick = |rng: &mut Rng, skip: Move| {
                let w = |m: &(Move, f32, f32)| {
                    if m.0 == skip {
                        0.0
                    } else {
                        (1.0 - ((k - m.1) / m.2).abs()).max(0.0)
                    }
                };
                let sum: f32 = table.iter().map(w).sum();
                let mut r = rng.f() * sum;
                for m in table {
                    r -= w(m);
                    if r <= 0.0 && w(m) > 0.0 {
                        return m.0;
                    }
                }
                Move::Groove
            };
            self.now = pick(rng, self.now);
            self.until = (f.beat / 4.0).floor() * 4.0 + if rng.f() < 0.5 { 8.0 } else { 12.0 };
        }
        if f.beat >= self.roam_until {
            // Calm sections wander, heavy ones hold their ground.
            let r = 0.55 - 0.25 * k;
            self.roam = v3(rng.s() * r, 0.0, rng.s() * r * 0.35);
            self.roam_until = f.beat + rng.r(6.0, 14.0) as f64 * (0.8 + k as f64);
        }
    }
}

/// Where on screen a performer stands: anchored to the free area beside the UI at any aspect.
#[derive(Clone, Copy, Debug)]
struct Mark {
    /// Normalized device x (from centre), feet height in NDC, depth in metres.
    side: f32,
    ndc_y: f32,
    z: f32,
}

impl Mark {
    fn place(&self, view: &View) -> V3 {
        let ui = (view.stage_half_w * 2.0).clamp(0.2, 0.75);
        let x = if self.side.abs() > 0.5 {
            // Middle of the flank.
            self.side.signum() * (ui + (1.0 - ui) * (self.side.abs()))
        } else {
            self.side.signum() * (ui + (1.0 - ui) * self.side.abs())
        };
        v3(
            x * self.z * 0.384 * view.aspect,
            super::world::CAM_Y + self.z * (0.105 + self.ndc_y * 0.384),
            self.z,
        )
    }
}

/// Basalt platform made of hexagonal columns around a mark.
struct Ledge {
    cols: Vec<(f32, f32, f32, f32)>,
}

impl Ledge {
    fn new(rng: &mut Rng, rx: f32, rz: f32) -> Self {
        let r = 0.215;
        let mut cols = Vec::new();
        let (nx, nz) = ((rx / (r * 1.5)) as i32 + 1, (rz / (r * 1.732)) as i32 + 1);
        for ix in -nx..=nx {
            for iz in -nz..=nz {
                let x = ix as f32 * r * 1.52;
                let z = (iz as f32 + if ix.rem_euclid(2) == 1 { 0.5 } else { 0.0 }) * r * 1.755;
                let e = ((x / rx).powi(2) + (z / rz).powi(2)).sqrt() + rng.s() * 0.13;
                if e > 1.05 {
                    continue;
                }
                // Level under the performer, broken and stepped toward the rim.
                let edge = smooth(0.52, 1.0, e);
                let top = -edge * edge * rng.r(0.15, 1.25) + (rng.f() - 0.5) * 0.022;
                cols.push((x, z, top, rng.f()));
            }
        }
        Self { cols }
    }

    fn write(&self, out: &mut FrameData, at: V3, f: &Feel) {
        let heat = 0.22 + 0.55 * f.intensity + 0.45 * f.kick * f.intensity;
        for &(x, z, top, r) in &self.cols {
            let xf = Xf::new(Quat::ry(r * 0.12), at + v3(x, top, z));
            let g = 0.55 + 0.75 * r;
            out.props[Prop::HexColumn as usize].push(inst(
                &xf,
                v3(0.213, 4.0, 0.213),
                v3(g, g * 0.97, g),
                -heat,
            ));
        }
    }
}

pub struct Guitarist {
    sk: Skeleton,
    core: Core,
    mover: Mover,
    rng: Rng,
    hair: Strands,
    warm: bool,
    t: f32,
    fret: Spring,
    fret_to: f32,
    neck: Spring,
    salute: Spring,
    gaze: Spring,
    strum: f32,
    bones: Option<Bones>,
    axe: Xf,
    mark: Mark,
    ledge: Ledge,
    at: V3,
    ring: f32,
}

impl Guitarist {
    fn new(sk: Skeleton, seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let head = sk.j[b::HEAD];
        let hair = Strands::new(scalp(head, 84, &mut rng), 12, 0.60, 0.30, &mut rng);
        let ledge = Ledge::new(&mut rng, 2.1, 1.5);
        Self {
            sk,
            core: Core::new(V3::ZERO, 2.7, 0.27, 1.06, 1.0),
            mover: Mover::new(),
            hair,
            rng,
            warm: false,
            t: 0.0,
            fret: Spring::at(0.45),
            fret_to: 0.45,
            neck: Spring::at(0.35),
            salute: Spring::default(),
            gaze: Spring::default(),
            strum: 0.0,
            bones: None,
            axe: Xf::default(),
            mark: Mark {
                side: -0.53,
                ndc_y: -0.80,
                z: 5.9,
            },
            ledge,
            at: V3::ZERO,
            ring: 0.0,
        }
    }

    fn step(&mut self, dt: f32, f: &Feel, d: &Director, view: &View) {
        self.t += dt;
        let at = self.mark.place(view);
        if !self.warm || (at - self.at).len() > 0.5 {
            self.core = Core::new(at, 2.7, 0.27, 1.06, 1.0);
        }
        self.at = at;
        let k = f.intensity;
        self.mover.update(
            &mut self.rng,
            f,
            &[
                (Move::Groove, 0.25, 0.55),
                (Move::Stomp, 0.55, 0.40),
                (Move::Bang, 0.85, 0.45),
                (Move::HalfTime, 0.75, 0.45),
                (Move::Windmill, 1.0, 0.35),
                (Move::LeanBack, 0.65, 0.45),
                (Move::Salute, 0.9, 0.18),
            ],
        );
        let m = self.mover.now;
        let amp = self.mover.amp.step(0.30 + 0.85 * k, 0.8, 1.0, dt)
            * (1.0 + 0.18 * wander(self.t * 0.4, 1.0));
        let lead = 0.075 * f.bpm / 60.0;
        let beat = (f.beat % 4096.0) as f32 + lead + 0.03 * wander(self.t * 0.7, 2.0);
        let mut t = torso_for(m, beat, amp, 0.8, f.bpm);
        // Weight rolls slowly between the legs; the free shoulder follows the riff.
        let shift = wander(self.t * 0.22, 3.0);
        t.pel.x += 0.075 * shift;
        t.hips.z += 0.06 * shift;
        t.chest.y += 0.10 * wander(self.t * 0.35, 4.0);
        t.head.y += 0.28 * wander(self.t * 0.28, 5.0) * (1.0 - 0.6 * k);
        if d.eruption > 0.35 {
            t.head.x -= 0.10;
        }
        let free = matches!(m, Move::Bang | Move::HalfTime | Move::Windmill);
        self.gaze.step(if free { 0.0 } else { 0.75 }, 1.4, 0.8, dt);
        level_head(&mut t, self.gaze.x);

        self.core.steps.half_width = 0.19 + 0.13 * k;
        self.core.steps.stagger = -0.06 - 0.10 * k;
        self.core.steps.splay = 0.34;
        let goal = at + self.mover.roam;
        let to = v3(
            goal.x - self.core.center.x,
            0.0,
            goal.z - self.core.center.z,
        );
        let speed = (to.len() * 1.1).min(0.75);
        let want = to.norm_or(V3::ZERO) * if to.len() > 0.10 { speed } else { 0.0 };
        self.core.vel += (want - self.core.vel) * approach(3.5, dt);
        if m == Move::Stomp && (beat * 0.5).fract() < 0.5 && (beat * 0.5).fract() > 0.40 {
            self.core
                .steps
                .stomp(0, 0.10 * f.beat_len() * 2.0 + 0.08, 0.13 * amp);
        }
        let to_cam = (-self.core.center.x * 0.8).atan2(-self.core.center.z);
        let yaw = to_cam + 0.24 * wander(self.t * 0.16, 6.0) + 0.10;
        let ground_y = at.y;
        let (mut pose, landed) = self.core.step(dt, yaw, &t, &|_, _| ground_y);
        let _ = landed;

        // --- Guitar hangs from the shoulder: half hips, half chest ---
        let pre = Bones::solve(&self.sk, &pose);
        let (pel, chest) = (pre.x[b::PELVIS], pre.x[b::CHEST]);
        let body = pel.q.nlerp(chest.q, 0.50);
        let lift = match m {
            Move::LeanBack => 0.85,
            Move::Salute => 0.75,
            Move::Bang | Move::HalfTime | Move::Windmill => 0.26,
            _ => 0.40,
        };
        let na = self
            .neck
            .step(lift + 0.10 * (beat * PI).sin() * amp, 1.6, 0.6, dt);
        let nx = body.rot(v3(-na.cos(), na.sin(), 0.16)).norm();
        let face = body.rot(v3(0.0, 0.16, 1.0));
        let nz = (face - nx * nx.dot(face)).norm();
        let hang = pel.p.lerp(chest.p, 0.36) + body.rot(v3(0.075, -0.02, 0.185)) * self.core.scale;
        self.axe = Xf::new(Quat::from_axes(nx, nz.cross(nx), nz), hang);

        // Chord hand jumps between positions; picking hand rides the subdivision of the riff.
        if f.beat_fired && self.rng.f() < 0.35 + 0.45 * k {
            self.fret_to = self.rng.r(0.26, 0.60);
        }
        let fx = self.fret.step(self.fret_to, 6.0, 0.75, dt);
        let sub = if k > 0.62 { 4.0 } else { 2.0 };
        self.strum = (beat * sub * TAU * 0.5).sin();
        self.ring = (self.ring * (-dt * 5.0).exp()).max(f.mid * 0.6 + f.snare * 0.6);
        let vib =
            (self.t * 34.0).sin() * 0.004 * smooth(0.5, 0.0, (self.fret_to - fx).abs() * 20.0);
        let ax = self.axe;
        let up = ax.q.rot(-V3::Y);
        let hand_rot = |finger: V3, palm: V3, sx: f32| {
            Quat::from_pairs(
                v3(sx, 0.0, 0.0),
                v3(0.0, -1.0, 0.0),
                ax.q.rot(finger.norm()),
                ax.q.rot(palm.norm()),
            )
        };
        pose.hands[0] = HandGoal {
            pos: ax.pt(v3(fx + vib, 0.085, -0.028)),
            pole: chest.q.rot(v3(-0.55, -1.0, 0.25)),
            rot: Some(hand_rot(v3(0.12, -0.62, 0.78), v3(0.0, -0.70, -0.72), -1.0)),
        };
        let pick = ax.pt(v3(
            -0.055,
            -0.065 + 0.050 * self.strum * (0.35 + 0.8 * k),
            0.062,
        ));
        let sal = self
            .salute
            .step(if m == Move::Salute { 1.0 } else { 0.0 }, 1.7, 0.65, dt);
        let sho = chest.pt(v3(0.20, 0.20, 0.0) * self.core.scale);
        let pump = 0.06 * bang(beat);
        let horn_at = sho
            + chest
                .q
                .nlerp(Quat::ry(self.core.yaw.x), 0.6)
                .rot(v3(0.16, 0.47 - pump, 0.10))
                * self.core.scale;
        let pick_rot = hand_rot(v3(0.45, 0.80, -0.20), v3(0.10, 0.15, -1.0), 1.0);
        let horn_rot = Quat::ry(self.core.yaw.x)
            * Quat::from_pairs(
                V3::X,
                -V3::Y,
                v3(0.10, 0.98, 0.10).norm(),
                v3(0.0, -0.1, 1.0),
            );
        pose.hands[1] = HandGoal {
            pos: pick.lerp(horn_at, sat(sal)),
            pole: chest.q.rot(v3(1.0, -0.15 - 0.3 * sal, -0.55)),
            rot: Some(pick_rot.nlerp(horn_rot, sat(sal))),
        };
        pose.shrug[0] = 0.02;
        let bones = Bones::solve(&self.sk, &pose);
        let _ = up;

        let head = bones.x[b::HEAD];
        if !self.warm {
            self.hair.reset(&head);
            self.warm = true;
        }
        let wind = v3(1.6 * wander(self.t * 0.5, 7.0) + 1.0, 0.8, 1.2)
            * (0.6 + 1.5 * k + 6.0 * d.eruption);
        self.hair.step(dt, &head, wind, &body_spheres(&bones));
        self.bones = Some(bones);
    }

    fn write(&self, out: &mut FrameData, cam: V3, f: &Feel, kids: usize) {
        self.ledge.write(out, self.at, f);
        let Some(bn) = &self.bones else { return };
        push_skin(out, Skin::HeroMale, |o| {
            bn.write(
                &self.sk,
                o,
                [1.0, 1.0, 1.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                None,
            )
        });
        self.hair
            .hair(&mut out.ribbons, cam, kids, 0.0050, v3(0.016, 0.010, 0.008));
        out.props[Prop::FlyingV as usize].push(inst(
            &self.axe,
            v3(1.12, 1.12, 1.12),
            v3(1.0, 1.0, 1.0),
            0.0,
        ));
        let sal = sat(self.salute.x);
        let skin = v3(0.30, 0.175, 0.125);
        let fret = HandShape {
            curl: [0.62, 0.58, 0.66, 0.60, 0.45],
            spread: 0.55,
        };
        fingers(
            &mut out.capsules,
            &bn.x[b::HAND[0]],
            0,
            bn.scale,
            &fret,
            skin,
            1.0,
        );
        fingers(
            &mut out.capsules,
            &bn.x[b::HAND[1]],
            1,
            bn.scale,
            &HandShape::PICK.lerp(HandShape::HORNS, sal),
            skin,
            1.0,
        );
        for i in 0..2 {
            wristband(
                &mut out.capsules,
                &bn.x[b::FARM[i]],
                if i == 0 { -1.0 } else { 1.0 },
                bn.scale,
            );
        }
        // Strings light up with the riff: thin emissive filaments over the neck.
        let glow = self.ring * f.intensity * 1.3;
        if glow > 0.05 {
            for s in [-0.010f32, 0.0, 0.010] {
                let a = self.axe.pt(v3(-0.06, s * 1.2, 0.042) * 1.12);
                let c = self.axe.pt(v3(0.70, s, 0.040) * 1.12);
                out.capsules.push(CapsuleInst {
                    a: [a.x, a.y, a.z, 0.0014],
                    b: [c.x, c.y, c.z, 0.0014],
                    c: [1.0, 0.42, 0.12, -glow],
                });
            }
        }
        // Strap over the left shoulder.
        let ch = bn.x[b::CHEST];
        let pts = [
            self.axe.pt(v3(0.13, 0.0, -0.01)),
            ch.pt(v3(-0.10, 0.04, 0.135)),
            ch.pt(v3(-0.115, 0.215, 0.060)),
            ch.pt(v3(-0.10, 0.19, -0.095)),
            ch.pt(v3(0.06, -0.08, -0.125)),
            ch.pt(v3(0.175, -0.24, 0.0)),
            self.axe.pt(v3(-0.24, -0.16, -0.01)),
        ];
        for w in pts.windows(2) {
            out.capsules.push(CapsuleInst {
                a: [w[0].x, w[0].y, w[0].z, 0.014],
                b: [w[1].x, w[1].y, w[1].z, 0.014],
                c: [0.012, 0.010, 0.010, 0.6],
            });
        }
    }
}

/// Hair colliders: skull, neck, shoulders, upper back.
fn body_spheres(bn: &Bones) -> [(V3, f32); 6] {
    let (h, c) = (bn.x[b::HEAD], bn.x[b::CHEST]);
    let s = bn.scale;
    [
        (h.pt(v3(0.0, 0.120, -0.010) * s), 0.094 * s),
        (h.pt(v3(0.0, 0.055, 0.030) * s), 0.074 * s),
        (h.pt(v3(0.0, -0.04, -0.012) * s), 0.062 * s),
        (c.pt(v3(0.0, 0.085, -0.010) * s), 0.150 * s),
        (bn.x[b::UARM[0]].p, 0.082 * s),
        (bn.x[b::UARM[1]].p, 0.082 * s),
    ]
}

fn push_skin(out: &mut FrameData, mesh: Skin, write: impl FnOnce(&mut Vec<[f32; 4]>)) {
    let first = (out.bones.len() / BONE_TEXELS) as u32;
    if first as usize >= MAX_CHARS {
        return;
    }
    write(&mut out.bones);
    out.skins.push(SkinDraw {
        mesh,
        first,
        count: 1,
    });
}

/// Spiked leather cuff.
fn wristband(out: &mut Vec<CapsuleInst>, fore: &Xf, sx: f32, s: f32) {
    let at = |x: f32, a: f32, r: f32| fore.pt(v3(sx * x, a.cos() * r, a.sin() * r) * s);
    let (a, c) = (at(0.150, 0.0, 0.0), at(0.225, 0.0, 0.0));
    out.push(CapsuleInst {
        a: [a.x, a.y, a.z, 0.0385 * s],
        b: [c.x, c.y, c.z, 0.0345 * s],
        c: [0.010, 0.009, 0.010, 0.7],
    });
    for row in 0..2 {
        for k in 0..7 {
            let ang = (k as f32 + 0.5 * row as f32) / 7.0 * TAU;
            let x = 0.168 + 0.036 * row as f32;
            let (a, c) = (at(x, ang, 0.034), at(x, ang, 0.060));
            out.push(CapsuleInst {
                a: [a.x, a.y, a.z, 0.0062 * s],
                b: [c.x, c.y, c.z, 0.0010 * s],
                c: [0.42, 0.44, 0.50, 1.0],
            });
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gesture {
    Rest,
    Horns,
    Claw,
    Sweep,
    Reach,
    HoldMic,
}

pub struct Singer {
    sk: Skeleton,
    core: Core,
    mover: Mover,
    rng: Rng,
    hair: Strands,
    skirt: Strands,
    warm: bool,
    t: f32,
    singing: bool,
    phrase_until: f64,
    mic_up: Spring,
    gesture: Gesture,
    gesture_until: f64,
    left: Spring3,
    left_shape: HandShape,
    shake: f32,
    gaze: Spring,
    bones: Option<Bones>,
    mic: Xf,
    mark: Mark,
    ledge: Ledge,
    at: V3,
}

impl Singer {
    fn new(sk: Skeleton, seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let hair = Strands::new(scalp(sk.j[b::HEAD], 88, &mut rng), 13, 0.70, 0.22, &mut rng);
        // Tattered half-skirt: leather strips from the belt, open at the front.
        let roots = (0..15)
            .map(|i| {
                let a = lerp(0.95, TAU - 0.95, i as f32 / 14.0);
                let d = v3(a.sin(), 0.0, a.cos());
                (
                    v3(d.x * 0.140, 0.035, d.z * 0.105),
                    (d + v3(0.0, -0.8, 0.0)).norm(),
                )
            })
            .collect();
        let mut skirt = Strands::new(roots, 9, 0.66, 0.25, &mut rng);
        skirt.stiff = 0.04;
        skirt.drag = 2.4;
        let ledge = Ledge::new(&mut rng, 2.5, 1.6);
        Self {
            sk,
            core: Core::new(V3::ZERO, -2.7, 0.2, 0.97, 1.12),
            mover: Mover::new(),
            rng,
            hair,
            skirt,
            warm: false,
            t: 50.0,
            singing: true,
            phrase_until: 0.0,
            mic_up: Spring::at(1.0),
            gesture: Gesture::Rest,
            gesture_until: 0.0,
            left: Spring3::default(),
            left_shape: HandShape::RELAXED,
            shake: 0.0,
            gaze: Spring::default(),
            bones: None,
            mic: Xf::default(),
            mark: Mark {
                side: 0.50,
                ndc_y: -0.77,
                z: 7.0,
            },
            ledge,
            at: V3::ZERO,
        }
    }

    fn step(&mut self, dt: f32, f: &Feel, d: &Director, view: &View) {
        self.t += dt;
        let at = self.mark.place(view);
        if !self.warm || (at - self.at).len() > 0.5 {
            self.core = Core::new(at, -2.7, 0.2, 0.97, 1.12);
        }
        self.at = at;
        let k = f.intensity;
        self.mover.update(
            &mut self.rng,
            f,
            &[
                (Move::Groove, 0.35, 0.65),
                (Move::Bang, 0.9, 0.40),
                (Move::HalfTime, 0.8, 0.40),
                (Move::Windmill, 1.0, 0.28),
                (Move::LeanBack, 0.6, 0.35),
                (Move::Stomp, 0.7, 0.30),
            ],
        );
        if f.beat >= self.phrase_until {
            self.singing = !self.singing || self.rng.f() < 0.35;
            let n = if self.singing {
                self.rng.r(8.0, 16.0)
            } else {
                self.rng.r(4.0, 8.0)
            };
            self.phrase_until = (f.beat / 4.0).floor() * 4.0 + n as f64;
        }
        // While singing the body supports the voice; banging happens between lines.
        let m = match (self.singing, self.mover.now) {
            (true, Move::Bang | Move::HalfTime | Move::Windmill) => Move::Stomp,
            (_, m) => m,
        };
        if f.beat >= self.gesture_until {
            let pool: &[Gesture] = match (self.singing, k > 0.55) {
                (true, true) => &[
                    Gesture::Claw,
                    Gesture::Horns,
                    Gesture::Sweep,
                    Gesture::Reach,
                ],
                (true, false) => &[
                    Gesture::HoldMic,
                    Gesture::Reach,
                    Gesture::Sweep,
                    Gesture::Rest,
                ],
                (false, true) => &[Gesture::Horns, Gesture::Horns, Gesture::Rest],
                (false, false) => &[Gesture::Rest, Gesture::HoldMic],
            };
            self.gesture = pool[(self.rng.f() * pool.len() as f32) as usize % pool.len()];
            self.gesture_until = (f.beat / 2.0).floor() * 2.0 + self.rng.r(4.0, 9.0) as f64;
        }

        let amp = self.mover.amp.step(0.30 + 0.80 * k, 0.8, 1.0, dt);
        let beat =
            (f.beat % 4096.0) as f32 + 0.07 * f.bpm / 60.0 + 0.04 * wander(self.t * 0.6, 12.0);
        let mut t = torso_for(m, beat, amp, 1.0, f.bpm);
        let scream = if self.singing {
            smooth(0.45, 0.9, k) * smooth(0.15, 0.55, f.mid)
        } else {
            0.0
        };
        self.shake += (scream - self.shake) * approach(5.0, dt);
        let sc = self.shake;
        // Screams come from the gut: fold over the diaphragm, chin up, knees soft.
        t.pel += v3(0.0, -0.075, -0.045) * sc;
        t.hips.x += 0.20 * sc;
        t.spine.x += 0.24 * sc;
        t.chest.x += 0.14 * sc;
        t.neck.x -= 0.10 * sc;
        t.head.x -= 0.26 * sc - 0.02 * (self.t * 41.0).sin() * sc;
        let shift = wander(self.t * 0.26, 13.0);
        t.pel.x += 0.065 * shift + 0.03 * (beat * PI * 0.5).sin();
        t.hips.z += 0.10 * shift;
        t.chest.z -= 0.06 * shift;
        t.chest.y += 0.16 * wander(self.t * 0.31, 14.0);
        t.head.y += 0.30 * wander(self.t * 0.33, 15.0);
        t.head.z += 0.10 * wander(self.t * 0.24, 16.0);
        let free = matches!(m, Move::Bang | Move::HalfTime | Move::Windmill);
        self.gaze.step(if free { 0.0 } else { 0.95 }, 1.4, 0.8, dt);
        level_head(&mut t, self.gaze.x);

        self.core.steps.half_width = 0.13 + 0.12 * k;
        self.core.steps.stagger = 0.07 * wander(self.t * 0.1, 17.0);
        let goal = at + self.mover.roam.mul(v3(1.5, 1.0, 1.0));
        let to = v3(
            goal.x - self.core.center.x,
            0.0,
            goal.z - self.core.center.z,
        );
        let want = to.norm_or(V3::ZERO)
            * if to.len() > 0.12 {
                (to.len() * 1.0).min(0.85)
            } else {
                0.0
            };
        self.core.vel += (want - self.core.vel) * approach(3.0, dt);
        let to_cam = (-self.core.center.x * 0.8).atan2(-self.core.center.z);
        // Walks where she looks, turns back to the viewer when she stops.
        let walk = sat(self.core.vel.len() * 1.6 - 0.25);
        let heading = self.core.vel.x.atan2(self.core.vel.z);
        let mut yaw = to_cam + 0.30 * wander(self.t * 0.15, 18.0);
        yaw += wrap_pi(heading - yaw) * walk * 0.55;
        if d.eruption > 0.7 && !self.singing {
            yaw += wrap_pi(0.35 - yaw) * 0.45;
        }
        let ground_y = at.y;
        let (mut pose, _) = self.core.step(dt, yaw, &t, &|_, _| ground_y);

        let pre = Bones::solve(&self.sk, &pose);
        let (pel, chest, head) = (pre.x[b::PELVIS], pre.x[b::CHEST], pre.x[b::HEAD]);
        let s = self.core.scale;
        // --- Microphone hand ---
        let up = self
            .mic_up
            .step(if self.singing { 1.0 } else { 0.0 }, 2.2, 0.75, dt);
        let mouth = head.pt(v3(0.0, 0.045, 0.108) * s);
        let mic_dir = head.q.rot(v3(-0.42, 0.62, -0.66)).norm();
        let sing_at = mouth - mic_dir * (0.075 * s) + head.q.rot(v3(0.030, -0.012, 0.045)) * s;
        let low_at = pel.pt(v3(0.30, -0.02, 0.16) * s) + V3::Y * (0.03 * bang(beat));
        let grip = Quat::from_pairs(
            V3::X,
            -V3::Y,
            head.q.rot(v3(-0.55, 0.45, -0.15)).norm(),
            head.q.rot(v3(-0.45, -0.25, -0.85)),
        );
        let low_q = pel.q
            * Quat::from_pairs(
                V3::X,
                -V3::Y,
                v3(0.15, -0.80, 0.55).norm(),
                v3(-1.0, 0.0, 0.1),
            );
        let u = sat(up);
        pose.hands[1] = HandGoal {
            pos: low_at.lerp(sing_at, u) + chest.q.rot(V3::Z) * ((u * (1.0 - u)) * 0.45),
            pole: chest.q.rot(v3(1.0, -0.55 + 0.75 * sc, 0.05)),
            rot: Some(low_q.nlerp(grip, u)),
        };
        // --- Free hand: expressive, always chasing through a loose spring ---
        let sho = chest.pt(v3(-0.158, 0.198, -0.005) * s);
        let frame = Quat::ry(self.core.yaw.x).nlerp(chest.q, 0.45);
        let pulse = bang(beat);
        let tremble = v3((self.t * 39.0).sin(), (self.t * 33.0).cos(), 0.0) * (0.012 * sc);
        let (rel, shape, rot): (V3, HandShape, Option<Quat>) = match self.gesture {
            Gesture::Rest => (
                v3(
                    -0.13 - 0.05 * walk,
                    -0.47,
                    0.05 - 0.55 * self.core.steps.stride(self.core.yaw.x) * walk,
                ),
                HandShape::RELAXED,
                None,
            ),
            Gesture::Horns => (
                v3(-0.13, 0.43 - 0.09 * pulse, 0.12 + 0.03 * pulse),
                HandShape::HORNS,
                Some(
                    frame
                        * Quat::from_pairs(
                            -V3::X,
                            -V3::Y,
                            v3(-0.08, 0.99, 0.08).norm(),
                            v3(0.0, -0.1, 1.0),
                        ),
                ),
            ),
            Gesture::Claw => (
                v3(-0.24, -0.06 - 0.05 * pulse, 0.38),
                HandShape::CLAW,
                Some(
                    frame
                        * Quat::from_pairs(
                            -V3::X,
                            -V3::Y,
                            v3(-0.35, 0.55, 0.75).norm(),
                            v3(0.35, 0.80, -0.45),
                        ),
                ),
            ),
            Gesture::Sweep => {
                let a = (self.t * 0.85).sin();
                (
                    v3(-0.28 - 0.14 * a, 0.02 + 0.10 * a, 0.36 - 0.20 * a.abs()),
                    HandShape::CLAW.lerp(HandShape::RELAXED, 0.6),
                    Some(
                        frame
                            * Quat::from_pairs(
                                -V3::X,
                                -V3::Y,
                                v3(-0.65 - 0.3 * a, 0.12, 0.70).norm(),
                                v3(0.0, -0.9, 0.3),
                            ),
                    ),
                )
            }
            Gesture::Reach => (
                v3(-0.12, 0.15 + 0.04 * pulse, 0.46),
                HandShape::CLAW.lerp(HandShape::RELAXED, 0.45),
                Some(
                    frame
                        * Quat::from_pairs(
                            -V3::X,
                            -V3::Y,
                            v3(-0.10, 0.35, 0.93).norm(),
                            v3(0.2, 0.75, -0.4),
                        ),
                ),
            ),
            Gesture::HoldMic => (
                frame.conj().rot(sing_at - sho) + v3(-0.055, -0.045, 0.02),
                HandShape::PICK,
                None,
            ),
        };
        let lh = self
            .left
            .step(sho + frame.rot(rel * s) + tremble, 2.7, 0.62, dt);
        self.left_shape = self.left_shape.lerp(shape, approach(9.0, dt));
        let elbow = if rel.y > 0.2 {
            v3(-1.0, -0.3, -0.3)
        } else {
            v3(-0.9, -0.55, -0.75)
        };
        pose.hands[0] = HandGoal {
            pos: lh,
            pole: chest.q.rot(elbow),
            rot,
        };
        let bones = Bones::solve(&self.sk, &pose);
        let hand = bones.x[b::HAND[1]];
        let palm = hand.pt(v3(0.070, -0.026, 0.004) * s);
        let mic_q = Quat::from_pairs(
            V3::Y,
            V3::Z,
            mic_dir.lerp(hand.q.rot(v3(0.1, 0.0, 1.0)), 1.0 - u).norm(),
            head.q.rot(V3::X),
        );
        self.mic = Xf::new(mic_q, palm + mic_q.rot(V3::Y) * (0.062 * s));

        let head = bones.x[b::HEAD];
        let pel = bones.x[b::PELVIS];
        if !self.warm {
            self.hair.reset(&head);
            self.skirt.reset(&pel);
            self.warm = true;
        }
        let wind = v3(-1.4 + 1.5 * wander(self.t * 0.45, 19.0), 0.9, 1.0)
            * (0.7 + 1.7 * k + 7.0 * d.eruption);
        self.hair.step(dt, &head, wind, &body_spheres(&bones));
        let j = |i: usize| bones.x[i].p;
        let legs = [
            (pel.pt(v3(0.0, -0.05, 0.0) * s), 0.125 * s),
            (j(b::THIGH[0]).lerp(j(b::SHIN[0]), 0.35), 0.090 * s),
            (j(b::THIGH[1]).lerp(j(b::SHIN[1]), 0.35), 0.090 * s),
            (j(b::THIGH[0]).lerp(j(b::SHIN[0]), 0.80), 0.075 * s),
            (j(b::THIGH[1]).lerp(j(b::SHIN[1]), 0.80), 0.075 * s),
        ];
        self.skirt.step(dt, &pel, wind * 0.9, &legs);
        self.bones = Some(bones);
    }

    fn write(&self, out: &mut FrameData, cam: V3, f: &Feel, view: &View, kids: usize) {
        self.ledge.write(out, self.at, f);
        let Some(bn) = &self.bones else { return };
        push_skin(out, Skin::HeroFemale, |o| {
            bn.write(
                &self.sk,
                o,
                [1.05, 1.0, 1.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                None,
            )
        });
        // Dyed hair borrows the album's accent colour.
        let a = view.accent;
        let hair = v3(0.085, 0.016, 0.012).lerp(a * (0.12 / a.x.max(a.y).max(a.z).max(0.05)), 0.55);
        self.hair.hair(&mut out.ribbons, cam, kids, 0.0050, hair);
        self.skirt.cloth(
            &mut out.ribbons,
            &bn.x[b::PELVIS],
            cam,
            0.034,
            v3(0.020, 0.016, 0.018),
        );
        let skin = v3(0.33, 0.20, 0.15);
        let u = sat(self.mic_up.x);
        fingers(
            &mut out.capsules,
            &bn.x[b::HAND[0]],
            0,
            bn.scale * 0.92,
            &self.left_shape,
            skin,
            0.92,
        );
        fingers(
            &mut out.capsules,
            &bn.x[b::HAND[1]],
            1,
            bn.scale * 0.92,
            &HandShape::PICK.lerp(HandShape::FIST, 0.4 * u),
            skin,
            0.92,
        );
        out.props[Prop::Mic as usize].push(inst(
            &self.mic,
            v3(1.05, 1.05, 1.05),
            v3(1.0, 1.0, 1.0),
            0.0,
        ));
    }
}

pub struct Drummer {
    sk: Skeleton,
    core: Core,
    hair: Strands,
    warm: bool,
    t: f32,
    rng: Rng,
    tips: [Spring3; 2],
    /// Upcoming strike per hand: (beat of the hit, target in kit space, power).
    plan: [(f64, V3, f32); 2],
    prev: [(f64, V3); 2],
    cym: [(Spring, Spring); 5],
    flash: [f32; 2],
    bones: Option<Bones>,
    sticks: [(V3, V3); 2],
    mark: Mark,
    ledge: Ledge,
    at: V3,
}

const SNARE: V3 = v3(0.24, 0.715, 0.40);
const TOM_A: V3 = v3(0.13, 0.925, -0.05);
const TOM_B: V3 = v3(-0.25, 0.925, -0.03);
const FLOOR_TOM: V3 = v3(-0.66, 0.69, 0.38);

impl Drummer {
    fn new(sk: Skeleton, seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let hair = Strands::new(scalp(sk.j[b::HEAD], 44, &mut rng), 9, 0.40, 0.3, &mut rng);
        let ledge = Ledge::new(&mut rng, 1.9, 1.6);
        Self {
            sk,
            core: Core::new(V3::ZERO, PI, 0.2, 1.02, 1.15),
            hair,
            warm: false,
            t: 90.0,
            rng,
            tips: [Spring3::default(); 2],
            plan: [(0.0, CYMBALS[3].0, 0.5), (0.0, SNARE, 0.5)],
            prev: [(0.0, SNARE), (0.0, SNARE)],
            cym: [(Spring::default(), Spring::default()); 5],
            flash: [0.0; 2],
            bones: None,
            sticks: [(V3::ZERO, V3::ZERO); 2],
            mark: Mark {
                side: -0.13,
                ndc_y: -0.56,
                z: 11.5,
            },
            ledge,
            at: V3::ZERO,
        }
    }

    /// Next target for a hand after `beat`, following a real rock pattern with fills.
    fn next_hit(&mut self, hand: usize, beat: f64, k: f32) -> (f64, V3, f32) {
        let bar_pos = |b: f64| (b.round() as i64).rem_euclid(16);
        let fill = k > 0.45 && bar_pos(beat.floor()) >= 14;
        if fill {
            let step = 0.25;
            let mut n = (beat / step).floor() * step + step;
            // Alternate sticking.
            if ((n / step).round() as i64).rem_euclid(2) != hand as i64 {
                n += step;
            }
            let run = [
                SNARE, SNARE, TOM_A, TOM_A, TOM_B, TOM_B, FLOOR_TOM, FLOOR_TOM,
            ];
            let i = ((n.rem_euclid(2.0)) / step) as usize % 8;
            return (n, run[i], 0.9);
        }
        if hand == 1 {
            // Back-beat on 2 and 4, crash on the one of every fourth bar.
            let every = if k > 0.3 { 2.0 } else { 4.0 };
            let off = if k > 0.3 { 1.0 } else { 2.0 };
            let n = ((beat - off) / every).floor() * every + off + every;
            let one = (beat / 16.0).floor() * 16.0 + 16.0;
            if k > 0.45 && one < n {
                (one, CYMBALS[0].0 + v3(0.05, 0.02, 0.12), 1.0)
            } else {
                (n, SNARE, 0.55 + 0.45 * k)
            }
        } else {
            // Leading hand stays open: hats when tight, china and crash when the song opens up.
            let step = if k > 0.35 { 0.5 } else { 1.0 };
            let n = (beat / step).floor() * step + step;
            let crash = k > 0.45 && n.fract() == 0.0 && bar_pos(n) % 8 == 0;
            let at = if crash {
                CYMBALS[1].0
            } else if k > 0.72 {
                CYMBALS[4].0
            } else {
                CYMBALS[3].0
            };
            (
                n,
                at + v3(0.0, 0.02, 0.10),
                if crash { 1.0 } else { 0.35 + 0.35 * k },
            )
        }
    }

    fn step(&mut self, dt: f32, f: &Feel, d: &mut Director, view: &View) {
        self.t += dt;
        let at = self.mark.place(view);
        self.at = at;
        let k = f.intensity;
        // The kit faces the viewer, so kit space is world space around the mark.
        let seat = at + v3(0.0, 0.0, 0.78);
        self.core.center = seat;
        let lead = 0.028 * f.bpm as f64 / 60.0;
        let now = f.beat + lead;
        for i in 0..2 {
            if now >= self.plan[i].0 || self.plan[i].0 > now + 4.5 {
                let (hit, target, pow) = self.plan[i];
                if (now - hit).abs() < 0.5 {
                    self.land(d, target, pow, f);
                    self.flash[i] = pow;
                }
                self.prev[i] = (now, target);
                self.plan[i] = self.next_hit(i, now + 1e-4, k);
            }
            self.flash[i] *= (-dt * 12.0).exp();
        }
        let mut goal = [V3::ZERO; 2];
        for i in 0..2 {
            let (t0, p0) = self.prev[i];
            let (t1, p1, pow) = self.plan[i];
            let x = sat(((now - t0) / (t1 - t0).max(1e-3)) as f32);
            // Rebound, travel, wind up high, then snap down in the last fifth.
            let travel = smooth(0.10, 0.72, x);
            let span = ((t1 - t0) as f32 * f.beat_len()).clamp(0.05, 1.2);
            let h = (0.08 + 0.24 * pow) * smooth(0.0, 0.35, span);
            let lift = if x < 0.80 {
                smooth(0.0, 0.55, x)
            } else {
                1.0 - ((x - 0.80) / 0.20).powi(2)
            };
            goal[i] = p0.lerp(p1, travel) + v3(0.0, lift * h, 0.04 * lift);
        }
        let h = bang((f.beat % 4096.0) as f32 + 0.1);
        let reach = (goal[0] + goal[1]) * 0.5;
        let nod = 0.25 + 0.75 * k;
        let torso = Torso {
            pel: v3(0.0, 0.0, 0.0),
            hips: v3(0.05, 0.0, 0.0),
            spine: v3(0.10 + 0.05 * h * nod, -reach.x * 0.12, 0.0),
            chest: v3(0.08 + 0.10 * h * nod, -reach.x * 0.30, reach.x * 0.10),
            neck: v3(0.02 + 0.18 * h * nod, 0.0, 0.0),
            head: v3(
                -0.06 + 0.42 * h * nod,
                reach.x * 0.2 + 0.25 * wander(self.t * 0.3, 3.0),
                0.10 * wander(self.t * 0.4, 4.0),
            ),
        };
        let gy = at.y;
        let (mut pose, _) = self.core.step(dt, PI, &torso, &|_, _| gy);
        // Seated: pelvis on the throne, feet on the double pedals.
        let s = self.core.scale;
        pose.root = seat + v3(0.0, 0.70, 0.0);
        let sub = if k > 0.7 { 4.0 } else { 2.0 };
        for i in 0..2 {
            let ph = ((f.beat * sub * 0.5 + i as f64 * 0.5).fract()) as f32;
            let tap = (ph * TAU).cos().max(0.0) * (0.2 + 0.8 * k);
            let sx = if i == 0 { 1.0 } else { -1.0 };
            pose.feet[i] = FootGoal {
                ball: at + v3(sx * 0.30, 0.06, 0.36),
                yaw: PI + sx * -0.25,
                pitch: 0.10 + 0.42 * tap,
            };
        }
        let pre = Bones::solve(&self.sk, &pose);
        let chest = pre.x[b::CHEST];
        for i in 0..2 {
            // Kit +x is the drummer's left when facing the viewer.
            let tip = self.tips[i].step(at + goal[i], 11.0, 0.72, dt);
            let sx = if i == 0 { -1.0 } else { 1.0 };
            let sho = chest.pt(v3(sx * 0.19, 0.18, 0.0) * s);
            let back = (sho + v3(0.0, -0.22, -0.02) - tip).norm();
            let wrist = tip + back * 0.36 + V3::Y * 0.02;
            let dir = (tip - wrist).norm();
            let rot = Quat::from_pairs(
                v3(sx, 0.0, 0.0),
                -V3::Y,
                dir.lerp((wrist - sho).norm(), 0.35).norm(),
                v3(-sx * -0.25, -1.0, 0.0),
            );
            pose.hands[i] = HandGoal {
                pos: wrist,
                pole: chest.q.rot(v3(sx * 1.0, -0.55, -0.35)),
                rot: Some(rot),
            };
            self.sticks[i] = (tip, wrist);
        }
        let bones = Bones::solve(&self.sk, &pose);
        for i in 0..2 {
            let sx = if i == 0 { -1.0 } else { 1.0 };
            let palm = bones.x[b::HAND[i]].pt(v3(sx * 0.070, -0.020, 0.0) * s);
            let dir = (self.sticks[i].0 - palm).norm();
            self.sticks[i] = (palm + dir * 0.34, palm - dir * 0.08);
        }
        for c in &mut self.cym {
            c.0.step(0.0, 1.5, 0.10, dt);
            c.1.step(0.0, 1.1, 0.12, dt);
        }
        let head = bones.x[b::HEAD];
        if !self.warm {
            self.hair.reset(&head);
            self.warm = true;
        }
        self.hair.step(
            dt,
            &head,
            v3(1.0, 0.5, 0.8) * (0.5 + k),
            &body_spheres(&bones),
        );
        self.bones = Some(bones);
    }

    /// A stick lands: cymbals swing, drum skins spit molten droplets when the song burns.
    fn land(&mut self, d: &mut Director, target: V3, pow: f32, f: &Feel) {
        let near = (0..CYMBALS.len()).find(|&i| (CYMBALS[i].0 - target).len() < 0.2);
        if let Some(i) = near {
            self.cym[i].0.v += 7.5 * pow;
            self.cym[i].1.v += self.rng.s() * 4.0 * pow;
        }
        let n = (pow * smooth(0.35, 0.95, f.intensity) * if near.is_some() { 7.0 } else { 13.0 })
            as usize;
        for _ in 0..n {
            let (a, r, u) = (self.rng.r(0.0, TAU), self.rng.f(), self.rng.f());
            d.spawn(Particle {
                p: self.at + target + v3(a.cos() * 0.08, 0.02, a.sin() * 0.08),
                v: v3(a.cos() * (0.5 + r), 1.6 + 2.4 * u, a.sin() * (0.5 + r)),
                r: 0.008 + 0.010 * r,
                life: 0.55 + 0.45 * u,
                gravity: 7.5,
                color: v3(3.0, 1.0, 0.22),
                rnd: u,
                ..Particle::default()
            });
        }
    }

    fn write(&self, out: &mut FrameData, cam: V3, f: &Feel, kids: usize) {
        self.ledge.write(out, self.at, f);
        let one = v3(1.0, 1.0, 1.0);
        let kit = Xf::new(Quat::ID, self.at);
        out.props[Prop::DrumKit as usize].push(inst(&kit, one, one, 0.0));
        for (i, (p, r)) in CYMBALS.iter().enumerate() {
            let (a, c) = self.cym[i];
            let tilt = 0.16 + a.x.clamp(-0.6, 0.6);
            let q = Quat::rx(-tilt)
                * Quat::rz(c.x.clamp(-0.4, 0.4) + if p.x > 0.0 { 0.12 } else { -0.12 });
            out.props[Prop::Cymbal as usize].push(inst(
                &Xf::new(q, self.at + *p),
                v3(*r, *r, *r),
                one,
                0.0,
            ));
        }
        // Molten sigils on the kick drums: a mountain in a ring that flares with every kick.
        let glow = 0.25 + 0.5 * f.intensity + 2.6 * f.kick * (0.3 + 0.7 * f.intensity);
        let c = [1.0, 0.30, 0.06, -0.55 * glow];
        for sx in [-1.0f32, 1.0] {
            let face = Xf::new(Quat::ry(-0.12 * sx), self.at + v3(0.36 * sx, 0.30, -0.10));
            let mut line = |a: (f32, f32), b: (f32, f32), r: f32| {
                let (a, b) = (face.pt(v3(a.0, a.1, -0.224)), face.pt(v3(b.0, b.1, -0.224)));
                out.capsules.push(CapsuleInst {
                    a: [a.x, a.y, a.z, r],
                    b: [b.x, b.y, b.z, r],
                    c,
                });
            };
            for k in 0..20 {
                let p = |k: i32| {
                    (
                        (k as f32 / 20.0 * TAU).cos() * 0.225,
                        (k as f32 / 20.0 * TAU).sin() * 0.225,
                    )
                };
                line(p(k), p(k + 1), 0.0045);
            }
            const PEAK: [(f32, f32); 7] = [
                (-0.17, -0.10),
                (-0.045, 0.105),
                (-0.018, 0.075),
                (0.012, 0.088),
                (0.042, 0.108),
                (0.17, -0.10),
                (-0.17, -0.10),
            ];
            for w in PEAK.windows(2) {
                line(w[0], w[1], 0.006);
            }
            line((0.0, 0.072), (-0.022, 0.012), 0.005);
            line((-0.022, 0.012), (0.018, -0.035), 0.005);
            line((0.018, -0.035), (-0.008, -0.098), 0.005);
        }
        let Some(bn) = &self.bones else { return };
        push_skin(out, Skin::HeroMale, |o| {
            bn.write(
                &self.sk,
                o,
                [0.9, 0.95, 1.1, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                None,
            )
        });
        self.hair.hair(
            &mut out.ribbons,
            cam,
            kids.min(2),
            0.0085,
            v3(0.028, 0.022, 0.018),
        );
        for i in 0..2 {
            fingers(
                &mut out.capsules,
                &bn.x[b::HAND[i]],
                i,
                bn.scale,
                &HandShape::FIST,
                v3(0.30, 0.18, 0.13),
                1.0,
            );
            let (t, g) = self.sticks[i];
            out.capsules.push(CapsuleInst {
                a: [g.x, g.y, g.z, 0.0085],
                b: [t.x, t.y, t.z, 0.0060],
                c: [0.42, 0.28, 0.15, 0.4],
            });
        }
    }
}

pub struct Band {
    pub guitarist: Guitarist,
    pub singer: Singer,
    pub drummer: Drummer,
}

impl Band {
    pub fn new(male: &Skeleton, female: &Skeleton, seed: f32) -> Self {
        let s = (seed * 1.0e5) as u32;
        Self {
            guitarist: Guitarist::new(male.clone(), s + 11),
            singer: Singer::new(female.clone(), s + 23),
            drummer: Drummer::new(male.clone(), s + 37),
        }
    }

    pub fn step(&mut self, dt: f32, f: &Feel, d: &mut Director, view: &View) {
        self.guitarist.step(dt, f, d, view);
        self.singer.step(dt, f, d, view);
        self.drummer.step(dt, f, d, view);
        let (g, s) = (self.guitarist.at, self.singer.at);
        d.vents[0].pos = g + v3(-1.15, -0.25, 1.35);
        d.vents[1].pos = s + v3(1.55, -0.25, 1.1);
    }

    pub fn write(&self, out: &mut FrameData, cam: V3, f: &Feel, view: &View) {
        let kids = if out.quality.samples > 2 { 4 } else { 2 };
        self.guitarist.write(out, cam, f, kids);
        self.singer.write(out, cam, f, view, kids);
        self.drummer.write(out, cam, f, kids);
    }
}
