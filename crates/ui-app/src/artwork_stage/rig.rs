//! Character rig: skeleton solve with IK limbs, footstep planner, fingers and strand hair.

use super::body::{Skeleton, b};
use super::frame::*;
use super::math::*;

/// Foot target: the ball of the foot (toe joint) plus yaw and pitch (positive = heel up).
#[derive(Clone, Copy, Debug, Default)]
pub struct FootGoal {
    pub ball: V3,
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct HandGoal {
    /// Wrist position in world space.
    pub pos: V3,
    /// Direction the elbow points toward (world space, any length).
    pub pole: V3,
    /// World rotation of the hand; `None` keeps it aligned with the forearm.
    pub rot: Option<Quat>,
}

/// Full-body pose: spine by forward kinematics, limbs by inverse kinematics.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub root: V3,
    pub root_q: Quat,
    pub spine: Quat,
    pub chest: Quat,
    pub neck: Quat,
    pub head: Quat,
    pub shrug: [f32; 2],
    pub hands: [HandGoal; 2],
    pub feet: [FootGoal; 2],
    pub scale: f32,
    /// World rotations of the two hair pendulum bones.
    pub hair: [Quat; 2],
}

/// Solved joint frames in world space.
#[derive(Clone, Copy, Debug)]
pub struct Bones {
    pub x: [Xf; BONES],
    pub scale: f32,
}

struct Limb {
    mid: V3,
    end: V3,
    upper: Quat,
    lower: Quat,
}

/// Analytic two-bone IK. `a0` is the bind direction of the limb, `f0` its bind flexion direction.
fn two_bone(root: V3, goal: V3, pole: V3, la: f32, lb: f32, a0: V3, f0: V3) -> Limb {
    let to = goal - root;
    let reach = (la + lb) * 0.997;
    let d = to.len().clamp((la - lb).abs() + 0.02 * la, reach);
    let dir = to.norm_or(a0);
    let side = (pole - dir * dir.dot(pole)).norm_or(any_perp(dir));
    let ca = ((la * la + d * d - lb * lb) / (2.0 * la * d)).clamp(-1.0, 1.0);
    let sa = (1.0 - ca * ca).sqrt();
    let mid = root + (dir * ca + side * sa) * la;
    let end = root + dir * d;
    let u = (mid - root).norm();
    let l = (end - mid).norm();
    let bend = (l - u * u.dot(l) - side * 0.05).norm_or(-side);
    let bend = (bend - u * u.dot(bend)).norm_or(-side);
    let (c, s) = (u.dot(l), l.dot(bend));
    Limb {
        mid,
        end,
        upper: Quat::from_pairs(a0, f0, u, bend),
        lower: Quat::from_pairs(a0, f0, l, bend * c - u * s),
    }
}

/// Rotation angle of `q` about local x.
fn twist_x(q: Quat) -> f32 {
    wrap_pi(2.0 * q.x.atan2(q.w))
}

impl Bones {
    pub fn solve(sk: &Skeleton, pose: &Pose) -> Bones {
        let s = pose.scale;
        let j = |i: usize| sk.j[i] * s;
        let seg = |a: usize, c: usize| (sk.j[c] - sk.j[a]).len() * s;
        let mut x = [Xf::default(); BONES];

        // Feet first: they are planted, everything else negotiates around them.
        let mut ankles = [V3::ZERO; 2];
        for i in 0..2 {
            let f = pose.feet[i];
            let yaw = Quat::ry(f.yaw);
            let q = yaw * Quat::rx(f.pitch);
            let arm = j(b::FOOT[i]) - j(b::TOE[i]);
            let ball = if f.pitch < 0.0 {
                f.ball + V3::Y * ((-f.pitch).sin() * 0.17 * s)
            } else {
                f.ball
            };
            ankles[i] = ball + q.rot(v3(0.0, arm.y, arm.z));
            x[b::FOOT[i]] = Xf::new(q, ankles[i]);
            x[b::TOE[i]] = Xf::new(if f.pitch > 0.0 { yaw } else { q }, ball);
        }
        // Drop the pelvis if a leg would overstretch.
        let mut root = pose.root;
        let legs = seg(b::THIGH[0], b::SHIN[0]) + seg(b::SHIN[0], b::FOOT[0]);
        for i in 0..2 {
            let hip = root + pose.root_q.rot(j(b::THIGH[i]) - j(b::PELVIS));
            let over = (hip - ankles[i]).len() - legs * 0.992;
            if over > 0.0 {
                root.y -= over.min(0.25 * s) * 1.05;
            }
        }

        x[b::PELVIS] = Xf::new(pose.root_q, root);
        let child = |p: &Xf, pi: usize, i: usize, q: Quat| Xf::new(p.q * q, p.pt(j(i) - j(pi)));
        x[b::SPINE] = child(&x[b::PELVIS], b::PELVIS, b::SPINE, pose.spine);
        x[b::CHEST] = child(&x[b::SPINE], b::SPINE, b::CHEST, pose.chest);
        x[b::NECK] = child(&x[b::CHEST], b::CHEST, b::NECK, pose.neck);
        x[b::HEAD] = child(&x[b::NECK], b::NECK, b::HEAD, pose.head);
        x[b::HAIR_A] = Xf::new(pose.hair[0], x[b::HEAD].pt(j(b::HAIR_A) - j(b::HEAD)));
        x[b::HAIR_B] = Xf::new(pose.hair[1], x[b::HAIR_A].pt(j(b::HAIR_B) - j(b::HAIR_A)));

        for i in 0..2 {
            let sx = if i == 0 { -1.0 } else { 1.0 };
            let hg = pose.hands[i];
            // The shoulder girdle follows a raised or reaching arm.
            let chest = x[b::CHEST];
            let sho = chest.pt(j(b::UARM[i]) - j(b::CHEST));
            let want = chest.q.conj().rot(hg.pos - sho).norm();
            let lift = (0.10 + 0.42 * want.y.max(0.0) + pose.shrug[i]).min(0.62);
            let fwd = want.z * 0.22 - (want.x * -sx).max(0.0) * 0.10;
            let cq = Quat::rz(sx * lift - sx * 0.10) * Quat::ry(-sx * fwd);
            x[b::CLAV[i]] = child(&chest, b::CHEST, b::CLAV[i], cq);
            let sho = x[b::CLAV[i]].pt(j(b::UARM[i]) - j(b::CLAV[i]));
            let arm = two_bone(
                sho,
                hg.pos,
                hg.pole,
                seg(b::UARM[i], b::FARM[i]),
                seg(b::FARM[i], b::HAND[i]),
                v3(sx, 0.0, 0.0),
                V3::Z,
            );
            let hand_q = hg.rot.unwrap_or(arm.lower);
            // Pronation is shared between elbow and wrist, as in a real forearm.
            let tw = twist_x(arm.lower.conj() * hand_q);
            x[b::UARM[i]] = Xf::new(arm.upper, sho);
            x[b::FARM[i]] = Xf::new(arm.lower * Quat::rx(tw * 0.5), arm.mid);
            x[b::HAND[i]] = Xf::new(hand_q, arm.end);

            let hip = x[b::PELVIS].pt(j(b::THIGH[i]) - j(b::PELVIS));
            let foot_fwd = Quat::ry(pose.feet[i].yaw).rot(V3::Z);
            let pole = foot_fwd * 0.75
                + pose.root_q.rot(V3::Z) * 0.45
                + pose.root_q.rot(V3::X) * (sx * 0.14);
            let leg = two_bone(
                hip,
                ankles[i],
                pole,
                seg(b::THIGH[i], b::SHIN[i]),
                seg(b::SHIN[i], b::FOOT[i]),
                v3(0.0, -1.0, 0.0),
                v3(0.0, 0.0, -1.0),
            );
            x[b::THIGH[i]] = Xf::new(leg.upper, hip);
            x[b::SHIN[i]] = Xf::new(leg.lower, leg.mid);
        }
        Bones { x, scale: s }
    }

    /// Appends one row of the bone texture. `outer` re-bases the whole figure (used by the titan).
    pub fn write(
        &self,
        sk: &Skeleton,
        out: &mut Vec<[f32; 4]>,
        tint: [f32; 4],
        misc: [f32; 4],
        outer: Option<(Xf, f32)>,
    ) {
        for (i, x) in self.x.iter().enumerate() {
            let (mut q, mut p, mut s) = (x.q, x.p - x.q.rot(sk.j[i] * self.scale), self.scale);
            if let Some((o, k)) = outer {
                p = o.pt(p * k);
                q = o.q * q;
                s *= k;
            }
            let (ax, ay, az) = (q.rot(V3::X) * s, q.rot(V3::Y) * s, q.rot(V3::Z) * s);
            out.push([ax.x, ay.x, az.x, p.x]);
            out.push([ax.y, ay.y, az.y, p.y]);
            out.push([ax.z, ay.z, az.z, p.z]);
        }
        out.push(tint);
        out.push(misc);
        out.push([0.0; 4]);
    }
}

/// Plans footsteps so that feet stay glued to the ground and only move when balance asks for it.
#[derive(Clone, Copy, Debug)]
pub struct Stepper {
    pub feet: [Foot; 2],
    pub half_width: f32,
    pub splay: f32,
    /// Extra fore/aft offset of each foot in the stance (a wide power stance uses this).
    pub stagger: f32,
    last: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Foot {
    pub pos: V3,
    yaw: f32,
    from: V3,
    from_yaw: f32,
    to: V3,
    to_yaw: f32,
    /// 1 = planted, otherwise swing progress in `[0, 1)`.
    t: f32,
    dur: f32,
    height: f32,
    speed: f32,
}

impl Stepper {
    pub fn new(center: V3, yaw: f32, half_width: f32) -> Self {
        let q = Quat::ry(yaw);
        let mk = |s: f32| {
            let pos = center + q.rot(v3(s * half_width, 0.0, 0.05)) + V3::Y * 0.032;
            Foot {
                pos,
                yaw: yaw + s * 0.2,
                from: pos,
                to: pos,
                t: 1.0,
                dur: 0.3,
                ..Foot::default()
            }
        };
        Self {
            feet: [mk(-1.0), mk(1.0)],
            half_width,
            splay: 0.2,
            stagger: 0.0,
            last: 0,
        }
    }

    pub fn swinging(&self) -> Option<usize> {
        self.feet.iter().position(|f| f.t < 1.0)
    }

    /// Advances the plan; returns `true` on the frame a foot lands.
    pub fn step(
        &mut self,
        dt: f32,
        center: V3,
        yaw: f32,
        vel: V3,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> bool {
        let speed = v3(vel.x, 0.0, vel.z).len();
        let mut landed = false;
        for f in &mut self.feet {
            if f.t < 1.0 {
                f.t = (f.t + dt / f.dur).min(1.0);
                let e = f.t * f.t * (3.0 - 2.0 * f.t);
                f.pos = f.from.lerp(f.to, e);
                f.yaw = f.from_yaw + wrap_pi(f.to_yaw - f.from_yaw) * e;
                f.pos.y += (f.t * std::f32::consts::PI).sin() * f.height;
                landed |= f.t >= 1.0;
            } else {
                f.pos.y = ground(f.pos.x, f.pos.z) + 0.032;
            }
        }
        // Running allows a brief flight phase; walking keeps one foot down at all times.
        let free = match self.swinging() {
            None => true,
            Some(i) => speed > 2.0 && self.feet[i].t > 0.72,
        };
        if !free {
            return landed;
        }
        let q = Quat::ry(yaw);
        let dur = (0.40 - 0.065 * speed).clamp(0.20, 0.40);
        let mut best = (0.0f32, 0usize, V3::ZERO);
        for i in 0..2 {
            if self.feet[i].t < 1.0 {
                continue;
            }
            let s = if i == 0 { -1.0 } else { 1.0 };
            let w = self.half_width * (1.0 - 0.45 * sat(speed / 1.2));
            let home = center + q.rot(v3(s * w, 0.0, 0.05 - s * self.stagger)) + vel * (dur * 1.05);
            let err = v3(
                home.x - self.feet[i].pos.x,
                0.0,
                home.z - self.feet[i].pos.z,
            )
            .len()
                + wrap_pi(yaw + s * self.splay - self.feet[i].yaw).abs() * 0.12
                + if i != self.last {
                    0.05 * sat(speed * 3.0)
                } else {
                    0.0
                };
            if err > best.0 {
                best = (err, i, home);
            }
        }
        let limit = 0.11 + 0.16 * sat(speed / 1.4);
        if best.0 > limit {
            let (_, i, home) = best;
            let s = if i == 0 { -1.0 } else { 1.0 };
            let g = ground(home.x, home.z) + 0.032;
            let f = &mut self.feet[i];
            f.from = v3(f.pos.x, f.pos.y, f.pos.z);
            f.from_yaw = f.yaw;
            f.to = v3(home.x, g, home.z);
            f.to_yaw = yaw + s * self.splay * (1.0 - 0.6 * sat(speed));
            f.t = 0.0;
            f.dur = dur;
            f.height = 0.055 + 0.05 * speed.min(3.0) * 0.6;
            f.speed = speed;
            self.last = i;
        }
        landed
    }

    /// Forces a foot to stamp in place (used for on-beat stomps).
    pub fn stomp(&mut self, i: usize, dur: f32, height: f32) {
        if self.swinging().is_none() {
            let f = &mut self.feet[i];
            f.from = f.pos;
            f.to = f.pos;
            f.from_yaw = f.yaw;
            f.to_yaw = f.yaw;
            f.t = 0.0;
            f.dur = dur;
            f.height = height;
            f.speed = 0.0;
        }
    }

    /// Foot goals with roll-through: heel lifts behind the body, toes lift before heel strike.
    pub fn goals(&self, center: V3, yaw: f32, air: f32) -> [FootGoal; 2] {
        let fwd = Quat::ry(yaw).rot(V3::Z);
        std::array::from_fn(|i| {
            let f = self.feet[i];
            let behind = (center - f.pos).dot(fwd);
            let k = sat(f.speed * 0.9);
            let pitch = if f.t < 1.0 {
                let lift = smooth(0.0, 0.25, f.t) * smooth(0.75, 0.30, f.t);
                0.85 * lift * k + 0.25 * lift - 0.30 * smooth(0.6, 0.95, f.t) * k
            } else {
                smooth(0.10, 0.42, behind) * 0.75
            };
            FootGoal {
                ball: f.pos + V3::Y * air,
                yaw: f.yaw,
                pitch: pitch + sat(air * 6.0) * 0.55,
            }
        })
    }

    /// Signed stride: positive when the left foot is ahead. Drives counter-swinging arms.
    pub fn stride(&self, yaw: f32) -> f32 {
        let fwd = Quat::ry(yaw).rot(V3::Z);
        (self.feet[0].pos - self.feet[1].pos).dot(fwd)
    }

    /// Balance point between the feet, biased toward whichever is carrying weight.
    pub fn support(&self) -> V3 {
        let w = |f: &Foot| if f.t < 1.0 { 0.32 } else { 1.0 };
        let (a, c) = (w(&self.feet[0]), w(&self.feet[1]));
        (self.feet[0].pos * a + self.feet[1].pos * c) / (a + c)
    }
}

/// Finger curls (index, middle, ring, pinky, thumb): 0 = straight, 1 = fist.
#[derive(Clone, Copy, Debug)]
pub struct HandShape {
    pub curl: [f32; 5],
    pub spread: f32,
}

impl HandShape {
    pub const RELAXED: Self = Self {
        curl: [0.25, 0.32, 0.38, 0.42, 0.25],
        spread: 0.3,
    };
    pub const FIST: Self = Self {
        curl: [0.95, 1.0, 1.0, 1.0, 0.8],
        spread: 0.0,
    };
    pub const HORNS: Self = Self {
        curl: [0.02, 1.0, 1.0, 0.04, 0.95],
        spread: 0.55,
    };
    pub const CLAW: Self = Self {
        curl: [0.36, 0.34, 0.36, 0.40, 0.25],
        spread: 1.0,
    };
    pub const PICK: Self = Self {
        curl: [0.72, 0.80, 0.85, 0.88, 0.62],
        spread: 0.1,
    };

    pub fn lerp(self, o: Self, t: f32) -> Self {
        Self {
            curl: std::array::from_fn(|i| lerp(self.curl[i], o.curl[i], t)),
            spread: lerp(self.spread, o.spread, t),
        }
    }
}

pub fn fingers(
    out: &mut Vec<CapsuleInst>,
    hand: &Xf,
    side: usize,
    s: f32,
    h: &HandShape,
    col: V3,
    gain: f32,
) {
    let sx = if side == 0 { -1.0 } else { 1.0 };
    const F: [(f32, f32, [f32; 3]); 4] = [
        (0.095, 0.030, [0.041, 0.026, 0.021]),
        (0.099, 0.010, [0.045, 0.029, 0.022]),
        (0.096, -0.010, [0.041, 0.027, 0.021]),
        (0.087, -0.029, [0.032, 0.021, 0.019]),
    ];
    let mut seg = |a: V3, c: V3, ra: f32, rb: f32| {
        let (a, c) = (hand.pt(a * s), hand.pt(c * s));
        out.push(CapsuleInst {
            a: [a.x, a.y, a.z, ra * s * gain],
            b: [c.x, c.y, c.z, rb * s * gain],
            c: [col.x, col.y, col.z, 0.22],
        });
    };
    for (k, (fx, fz, len)) in F.iter().enumerate() {
        let mut p = v3(sx * fx, -0.002, *fz);
        let fan = (1.5 - k as f32) * 0.14 * h.spread;
        let mut a = 0.0;
        for (n, l) in len.iter().enumerate() {
            a += h.curl[k] * [1.25, 1.65, 1.05][n];
            let d = v3(sx * a.cos() * fan.cos(), -a.sin(), fan.sin() * a.cos());
            let q = p + d * *l;
            let r = 0.0092 - 0.0011 * n as f32;
            seg(p, q, r, r - 0.0010);
            p = q;
        }
    }
    let c = h.curl[4];
    let mut p = v3(sx * 0.026, -0.010, 0.036);
    let mut d = v3(sx * (0.62 + 0.2 * c), -0.22 - 0.35 * c, 0.75 - 0.75 * c).norm();
    for (n, l) in [0.040, 0.032, 0.026].iter().enumerate() {
        let q = p + d * *l;
        seg(p, q, 0.0120 - 0.0014 * n as f32, 0.0106 - 0.0014 * n as f32);
        d = (d + v3(sx * 0.35 * c, -0.25 * c, -0.65 * c)).norm();
        p = q;
    }
}

/// Position-based strands attached to a bone: hair, tattered cloth strips, straps.
pub struct Strands {
    roots: Vec<(V3, V3)>,
    p: Vec<V3>,
    q: Vec<V3>,
    n: usize,
    seg: Vec<f32>,
    /// How strongly the first nodes keep growing out along their root normal.
    pub stiff: f32,
    pub drag: f32,
    jitter: Vec<f32>,
}

impl Strands {
    /// `roots` are `(position, outward normal)` in the local frame of the driving bone.
    pub fn new(roots: Vec<(V3, V3)>, n: usize, length: f32, vary: f32, rng: &mut Rng) -> Self {
        let m = roots.len();
        let seg = (0..m)
            .map(|_| length * (1.0 - vary * rng.f()) / (n - 1) as f32)
            .collect();
        Self {
            p: vec![V3::ZERO; m * n],
            q: vec![V3::ZERO; m * n],
            roots,
            n,
            seg,
            stiff: 0.30,
            drag: 1.4,
            jitter: (0..m).map(|_| rng.f()).collect(),
        }
    }

    pub fn reset(&mut self, bone: &Xf) {
        for (i, (r, d)) in self.roots.iter().enumerate() {
            let (base, dir) = (bone.pt(*r), bone.q.rot(*d));
            for k in 0..self.n {
                let t = k as f32 * self.seg[i];
                let p = base + dir * (t * 0.15) - V3::Y * t;
                self.p[i * self.n + k] = p;
                self.q[i * self.n + k] = p;
            }
        }
    }

    /// Verlet step with sphere colliders `(centre, radius)`.
    pub fn step(&mut self, dt: f32, bone: &Xf, wind: V3, spheres: &[(V3, f32)]) {
        let sub = if dt > 0.012 { 2 } else { 1 };
        let h = dt / sub as f32;
        let keep = (-self.drag * h).exp();
        for _ in 0..sub {
            for (i, (r, d)) in self.roots.iter().enumerate() {
                let (base, dir) = (bone.pt(*r), bone.q.rot(*d));
                let seg = self.seg[i];
                let flutter = 0.55 + 0.9 * self.jitter[i];
                let s = &mut self.p[i * self.n..(i + 1) * self.n];
                let o = &mut self.q[i * self.n..(i + 1) * self.n];
                for k in 1..self.n {
                    let t = k as f32 / self.n as f32;
                    let v = (s[k] - o[k]) * keep;
                    o[k] = s[k];
                    s[k] += v + (V3::Y * -9.81 + wind * (flutter * t)) * (h * h);
                }
                s[0] = base;
                o[0] = base;
                // Growth direction: hair leaves the scalp along its root, then gravity takes over.
                let grow = base + dir * seg;
                s[1] = s[1].lerp(grow, self.stiff);
                s[2] = s[2].lerp(grow + (s[1] - base).norm() * seg, self.stiff * 0.35);
                for pass in 0..4 {
                    // Two-way constraints conserve momentum; alternate sweeps converge both ways.
                    for i in 1..self.n {
                        let k = if pass % 2 == 0 { i } else { self.n - i };
                        let d = s[k] - s[k - 1];
                        let l = d.len().max(1e-6);
                        let fix = d * ((l - seg) / l);
                        if k == 1 {
                            s[k] -= fix;
                        } else {
                            s[k] -= fix * 0.5;
                            s[k - 1] += fix * 0.5;
                        }
                    }
                    for &(c, r) in spheres {
                        for k in 1..self.n {
                            let d = s[k] - c;
                            if d.dot(d) < r * r {
                                s[k] = c + d.norm() * r;
                                // Contact friction: strands rest on shoulders instead of bouncing.
                                o[k] = o[k].lerp(s[k], 0.25);
                            }
                        }
                    }
                }
                // Remaining stretch is removed without feeding energy back into the motion.
                for k in 1..self.n {
                    let d = s[k] - s[k - 1];
                    let l = d.len().max(1e-6);
                    let fix = d * ((l - seg) / l);
                    s[k] -= fix;
                    o[k] -= fix;
                    let v = s[k] - o[k];
                    let top = 9.0 * h;
                    if v.dot(v) > top * top {
                        o[k] = s[k] - v.norm() * top;
                    }
                }
            }
        }
    }

    pub fn node(&self, strand: usize, k: usize) -> V3 {
        self.p[strand * self.n + k]
    }

    /// Emits camera-facing ribbons, `children` interpolated strands per simulated guide.
    pub fn hair(&self, out: &mut Vec<RibbonVert>, cam: V3, children: usize, width: f32, col: V3) {
        let m = self.roots.len();
        for i in 0..m {
            for c in 0..children {
                // Children lean toward a neighbour and re-clump at the tip.
                let nb = if c % 2 == 0 {
                    (i + 1) % m
                } else {
                    (i + m - 1) % m
                };
                let near = (self.roots[i].0 - self.roots[nb].0).len() < 0.075;
                let mixk = if near {
                    (c as f32 + 0.35) / (children as f32 * 1.7)
                } else {
                    0.0
                };
                let off = v3(
                    hash01(i as i32, c as i32, 1) - 0.5,
                    hash01(i as i32, c as i32, 2) - 0.5,
                    hash01(i as i32, c as i32, 3) - 0.5,
                ) * 0.030;
                let shade = 0.65 + 0.7 * hash01(i as i32, c as i32, 4);
                // Layered cut: every strand stops somewhere else along its guide.
                let cut = 0.62 + 0.38 * hash01(i as i32, c as i32, 5).sqrt();
                let at = |k: usize| {
                    let x = k as f32 * cut;
                    let (j, fr) = (
                        (x as usize).min(self.n - 2),
                        x - (x as usize).min(self.n - 2) as f32,
                    );
                    let t = x / (self.n - 1) as f32;
                    let a = self.node(i, j).lerp(self.node(i, j + 1), fr);
                    let b = self.node(nb, j).lerp(self.node(nb, j + 1), fr);
                    a.lerp(b, mixk * (1.0 - 0.75 * t)) + off * (t * (1.35 - t))
                };
                let w = |k: usize| {
                    let t = k as f32 / (self.n - 1) as f32;
                    width * (0.75 + 0.55 * t) * (1.0 - t.powi(4)).max(0.06)
                };
                ribbon(out, self.n, cam, &at, &w, col * shade, None);
            }
        }
    }

    /// Emits each strand as a wide cloth strip facing along its root normal.
    pub fn cloth(&self, out: &mut Vec<RibbonVert>, bone: &Xf, cam: V3, width: f32, col: V3) {
        for (i, (_, d)) in self.roots.iter().enumerate() {
            let nrm = bone.q.rot(*d);
            let ragged = 0.75 + 0.5 * self.jitter[i];
            let at = |k: usize| self.node(i, k);
            let w = |k: usize| {
                let t = k as f32 / (self.n - 1) as f32;
                width * ragged * (0.75 + 0.45 * t) * (1.0 - (t * 1.02).powi(6)).max(0.08)
            };
            ribbon(out, self.n, cam, &at, &w, col, Some(nrm));
        }
    }
}

/// Builds a triangle strip through `n` nodes, facing the camera or a fixed normal.
fn ribbon(
    out: &mut Vec<RibbonVert>,
    n: usize,
    cam: V3,
    at: &dyn Fn(usize) -> V3,
    width: &dyn Fn(usize) -> f32,
    col: V3,
    face: Option<V3>,
) {
    let mut prev: Option<[RibbonVert; 2]> = None;
    for k in 0..n {
        let p = at(k);
        let t = (at((k + 1).min(n - 1)) - at(k.saturating_sub(1))).norm();
        let view = (cam - p).norm();
        let side = t.cross(face.unwrap_or(view)).norm_or(V3::X);
        let w = width(k);
        let attr = match face {
            None => [t.x, t.y, t.z, 0.0],
            Some(_) => {
                let nn = side.cross(t).norm();
                [nn.x, nn.y, nn.z, 1.0]
            }
        };
        let mk = |s: f32| RibbonVert {
            p: (p + side * (w * s)).arr(),
            t: attr,
            c: [col.x, col.y, col.z, s],
        };
        let cur = [mk(-1.0), mk(1.0)];
        if let Some(q) = prev {
            out.extend_from_slice(&[q[0], q[1], cur[0], q[1], cur[1], cur[0]]);
        }
        prev = Some(cur);
    }
}

/// Scalp roots: a cap over the back and sides that leaves the face open.
pub fn scalp(head_origin: V3, count: usize, rng: &mut Rng) -> Vec<(V3, V3)> {
    let c = v3(0.0, 1.730, -0.020) - head_origin;
    let mut v = Vec::with_capacity(count);
    let golden = 2.399_963;
    for i in 0..count {
        // Fibonacci cap from the crown down to the hairline.
        let y = 1.0 - 1.02 * (i as f32 + 0.5) / count as f32;
        let r = (1.0 - y * y).max(0.0).sqrt();
        let mut a = i as f32 * golden + rng.s() * 0.15;
        // Nothing grows out of the face; the fringe is swept back and falls behind the ears.
        let front = a.cos();
        if front > 0.15 && y < 0.80 {
            a = a.sin().signum() * (1.45 + 1.5 * rng.f());
        }
        let d = v3(a.sin() * r, y, a.cos() * r);
        let swept = d + v3(
            d.x.signum() * 0.35 * (1.0 - r),
            0.10,
            -0.45 - 0.35 * d.z.max(0.0),
        );
        v.push((c + v3(d.x * 0.080, d.y * 0.088, d.z * 0.096), swept.norm()));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::super::body::{MALE, Skeleton};
    use super::*;

    fn stand(sk: &Skeleton, hand: V3) -> Pose {
        let st = Stepper::new(V3::ZERO, 0.0, 0.14);
        let _ = sk;
        Pose {
            root: v3(0.0, 0.95, 0.0),
            root_q: Quat::ID,
            spine: Quat::rx(0.1),
            chest: Quat::ID,
            neck: Quat::ID,
            head: Quat::ID,
            shrug: [0.0; 2],
            hands: [
                HandGoal {
                    pos: hand.flip_x(),
                    pole: v3(-0.4, -0.5, -1.0),
                    rot: None,
                },
                HandGoal {
                    pos: hand,
                    pole: v3(0.4, -0.5, -1.0),
                    rot: None,
                },
            ],
            feet: st.goals(V3::ZERO, 0.0, 0.0),
            scale: 1.0,
            hair: [Quat::ID; 2],
        }
    }

    #[test]
    fn ik_reaches_targets_and_keeps_limb_lengths() {
        let sk = Skeleton::new(&MALE);
        let goal = v3(0.28, 1.25, 0.32);
        let bones = Bones::solve(&sk, &stand(&sk, goal));
        assert!((bones.x[b::HAND[1]].p - goal).len() < 1e-3);
        let fore = (bones.x[b::HAND[1]].p - bones.x[b::FARM[1]].p).len();
        assert!((fore - (sk.j[b::HAND[1]] - sk.j[b::FARM[1]]).len()).abs() < 1e-3);
        // Bone frames must agree with solved joints: elbow -> wrist along local x.
        let tip = bones.x[b::FARM[1]].pt(sk.j[b::HAND[1]] - sk.j[b::FARM[1]]);
        assert!((tip - goal).len() < 2e-2, "{tip:?}");
        // Knees bend forward, never backward.
        for i in 0..2 {
            assert!(bones.x[b::SHIN[i]].p.z > bones.x[b::FOOT[i]].p.z - 0.05);
        }
    }

    #[test]
    fn walking_plants_feet() {
        let mut st = Stepper::new(V3::ZERO, 0.0, 0.12);
        let (mut c, vel, dt) = (V3::ZERO, v3(0.0, 0.0, 1.3), 1.0 / 60.0);
        let (mut slides, mut steps) = (0, 0);
        for _ in 0..600 {
            let before = st.feet;
            c += vel * dt;
            steps += st.step(dt, c, 0.0, vel, &|_, _| 0.0) as usize;
            for i in 0..2 {
                if before[i].t >= 1.0 && st.feet[i].t >= 1.0 {
                    slides += ((st.feet[i].pos - before[i].pos).len() > 1e-4) as usize;
                }
            }
        }
        assert_eq!(slides, 0, "planted feet must not slide");
        assert!((14..40).contains(&steps), "{steps} steps in ten seconds");
        let lag = (st.support().z - c.z).abs();
        assert!(lag < 0.6, "feet keep up with the body ({lag})");
    }
}
