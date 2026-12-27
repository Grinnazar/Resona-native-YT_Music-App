//! Hair of the two lead characters. Every painted lock is a chain of small rigid links that the
//! `rapier2d` physics engine swings around (inertia, weight, air drag, springs back to the painted
//! shape, a limit per joint), and is drawn as a smooth ribbon carrying the painted strands.

use std::f32::consts::TAU;

use rapier2d::prelude::{
    ImpulseJointHandle, MassProperties, MotorModel, PhysicsWorld, Pose as Isometry, RevoluteJointBuilder,
    RigidBodyBuilder, RigidBodyHandle, Rotation, Vector,
};

use super::rig::{Affine, Lock, MAX_BONES, Skeleton, V2, v2, wrap_angle};

/// The engine likes sizes around one: a hundred canvas pixels are one unit.
const UNIT: f32 = 0.01;
/// Canvas px/s². The figures are about 450 px tall.
const GRAVITY: f32 = 2_300.0;
/// Physics runs at its own steady pace, whatever the display does; frames in between are blended.
const STEP: f32 = 1.0 / 60.0;
const MOST_STEPS: usize = 4;
/// Radians one joint can bend away from the painted shape before the ribbon would fold.
const MAX_BEND: f32 = 0.55;
/// How far a joint gives way when the hair below it is held out sideways, at the root and at the tip.
const GIVE: (f32, f32) = (0.045, 0.10);
/// Locks over the face are combed there; they may move, but not cover the eyes.
const FRINGE_GIVE: f32 = 0.20;
/// How much a lock follows each neighbour, `0.0..=0.33`.
const CLING: f32 = 0.22;
/// Half the width of a strip of loose strands.
const WISP: f32 = 4.5;
/// Smooth pieces per link.
const SMOOTH: usize = 3;
/// A head moving further than this in one frame was a cut, not a move.
const TELEPORT: f32 = 260.0;
/// The bone slot ribbons are bound to; always the identity.
pub const RIBBON_BONE: u8 = (MAX_BONES - 1) as u8;

/// Same layout as the vertices of the cut-out parts.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HairVertex {
    pos: [i16; 2],
    uv: [u16; 2],
    bones: [u8; 4],
    weights: [u8; 4],
}

/// A run of indices in [`HairMesh`]: first, count.
pub type Run = (i32, i32);

/// Ribbons of everybody on stage for one frame.
#[derive(Default)]
pub struct HairMesh {
    pub vertices: Vec<HairVertex>,
    pub indices: Vec<u16>,
}

impl HairMesh {
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
    }
}

/// How one figure's hair goes between its cut-out parts.
#[derive(Debug, Clone, Copy, Default)]
pub struct HairParts {
    /// Drawn before the figure, darkest first.
    pub back: [Run; 2],
    /// Drawn once the parts up to `split` are there.
    pub front: [Run; 2],
    pub split: i32,
}

/// What blows and pulls at the hair, besides the head it grows on.
#[derive(Debug, Clone, Copy)]
pub struct HairFeel {
    /// Where wind and weight together pull the hair in the painting, in multiples of its weight.
    pub flow: V2,
    /// Steady push on top of the painted flow, and how strongly it comes in gusts (px/s²).
    pub push: V2,
    pub gusts: f32,
    /// 1.0 is normal; loose hair swings out further during headbanging.
    pub stiffness: f32,
}

struct Chain {
    lock: Lock,
    fringe: bool,
    links: Vec<(RigidBodyHandle, ImpulseJointHandle)>,
    /// Spring constants and damping of the joints at `stiffness` 1.
    springs: Vec<(f32, f32)>,
    masses: Vec<f32>,
    /// How far every link has turned against the head: one step ago, now, and as shown.
    was: Vec<f32>,
    is: Vec<f32>,
    swing: Vec<f32>,
    points: Vec<V2>,
}

pub struct Mane {
    world: PhysicsWorld,
    skull: RigidBodyHandle,
    bone: usize,
    pivot: V2,
    chains: Vec<Chain>,
    /// Atlas strips with a few single strands.
    wisps: Vec<[f32; 4]>,
    last: Option<(V2, f32)>,
    clock: f32,
    /// Time that is not simulated yet, less than one step.
    due: f32,
    stiffness: f32,
    /// Spare list of points.
    combed: Vec<V2>,
}

fn unit(p: V2) -> Vector {
    Vector::new(p.x * UNIT, p.y * UNIT)
}

fn rotate(p: V2, r: &Rotation) -> V2 {
    let q = r.transform_vector(Vector::new(p.x, p.y));
    v2(q.x, q.y)
}

impl Mane {
    pub fn new(sk: &Skeleton) -> Option<Mane> {
        let bone = sk.locks.first()?.bone;
        let pivot = sk.joint(bone);
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::ZERO;
        world.integration_parameters.num_solver_iterations = 3;
        // Stiff springs in a long chain need several passes, or they come out far too soft.
        world.integration_parameters.num_internal_pgs_iterations = 5;
        world.integration_parameters.dt = STEP;
        let ponytail = sk.locks.iter().any(|l| !l.front);
        let skull = world.insert_body(RigidBodyBuilder::kinematic_position_based().translation(unit(pivot)));
        let chains = sk
            .locks
            .iter()
            .map(|lock| {
                let n = lock.path.len() - 1;
                let fringe = ponytail && lock.front;
                let middle = |i: usize| lock.path[i].lerp(lock.path[i + 1], 0.5);
                let length = |i: usize| (lock.path[i + 1] - lock.path[i]).len();
                // Locks get thinner, so the tips are light and whip around.
                let masses: Vec<f32> = (0..n).map(|i| lock.width * UNIT * length(i) * UNIT * (1.0 - 0.6 * i as f32 / n as f32)).collect();
                let mut before = (skull, pivot);
                let mut links = Vec::with_capacity(n);
                let mut springs = Vec::with_capacity(n);
                for i in 0..n {
                    let inertia = masses[i] * (length(i) * UNIT).powi(2) / 12.0;
                    let body = world.insert_body(
                        RigidBodyBuilder::dynamic()
                            .translation(unit(middle(i)))
                            .additional_mass_properties(MassProperties::new(Vector::ZERO, masses[i], inertia))
                            .linear_damping(1.8)
                            .angular_damping(1.0)
                            .can_sleep(false),
                    );
                    // The spring has to hold everything that hangs from this joint.
                    let load: f32 = (i..n).map(|j| masses[j] * ((middle(j) - lock.path[i]).len() * UNIT).powi(2)).sum::<f32>() + inertia;
                    let weight: f32 = (i..n).map(|j| masses[j] * (middle(j) - lock.path[i]).len() * UNIT).sum::<f32>() * GRAVITY * UNIT;
                    let give = (GIVE.0 + (GIVE.1 - GIVE.0) * i as f32 / (n - 1) as f32) * if fringe { FRINGE_GIVE } else { 1.0 };
                    let spring = weight / give;
                    springs.push((spring, 2.0 * 0.10 * (spring * load).sqrt()));
                    let joint = RevoluteJointBuilder::new()
                        .local_anchor1(unit(lock.path[i] - before.1))
                        .local_anchor2(unit(lock.path[i] - middle(i)))
                        .motor_model(MotorModel::ForceBased)
                        .motor_position(0.0, springs[i].0, springs[i].1)
                        .limits([-MAX_BEND, MAX_BEND]);
                    links.push((body, world.insert_impulse_joint(before.0, body, joint)));
                    before = (body, middle(i));
                }
                Chain { lock: lock.clone(), fringe, links, springs, masses, was: vec![0.0; n], is: vec![0.0; n], swing: vec![0.0; n], points: lock.path.clone() }
            })
            .collect();
        Some(Mane { world, skull, bone, pivot, chains, wisps: sk.wisps.clone(), last: None, clock: 0.0, due: 0.0, stiffness: 1.0, combed: Vec::new() })
    }

    /// Lays the hair down exactly as painted, seen from the head.
    fn comb(&mut self, at: V2, turn: f32) {
        let rot = Rotation::new(turn);
        if let Some(b) = self.world.bodies.get_mut(self.skull) {
            b.set_position(Isometry::from_parts(unit(at), rot), true);
        }
        for c in &mut self.chains {
            c.was.fill(0.0);
            c.is.fill(0.0);
            for (i, (body, _)) in c.links.iter().enumerate() {
                let middle = c.lock.path[i].lerp(c.lock.path[i + 1], 0.5);
                if let Some(b) = self.world.bodies.get_mut(*body) {
                    b.set_position(Isometry::from_parts(unit(at + rotate(middle - self.pivot, &rot)), rot), true);
                    b.set_linvel(Vector::ZERO, true);
                    b.set_angvel(0.0, true);
                }
            }
        }
    }

    pub fn step(&mut self, head: &Affine, dt: f32, feel: HairFeel) {
        let (at, turn) = (head.apply(self.pivot), head.rotation());
        let (from, turned) = match self.last {
            Some((p, r)) if (p - at).len() < TELEPORT => (p, r),
            _ => {
                self.comb(at, turn);
                (at, turn)
            }
        };
        self.last = Some((at, turn));
        self.clock += dt;
        if (feel.stiffness - self.stiffness).abs() > 0.02 {
            self.stiffness = feel.stiffness;
            for c in &self.chains {
                for ((_, joint), (k, d)) in c.links.iter().zip(&c.springs) {
                    if let Some(j) = self.world.impulse_joints.get_mut(*joint, false) {
                        j.data.set_motor_position(rapier2d::prelude::JointAxis::AngX, 0.0, k * self.stiffness, d * self.stiffness.sqrt());
                    }
                }
            }
        }

        // With the head upright the hair is painted the way wind and weight want it; what counts is
        // how much a tilted head changes that.
        let flow = feel.flow * GRAVITY;
        let sag = flow - rotate(flow, &Rotation::new(turn));
        let t = self.clock;
        for (k, c) in self.chains.iter().enumerate() {
            let k = k as f32;
            for (i, (body, _)) in c.links.iter().enumerate() {
                // Ripples run from the roots to the tips, a little different in every lock.
                let along = (i + 1) as f32 / c.links.len() as f32;
                let gust = 0.55 * (TAU * 0.21 * t + 0.12 * k).sin() + 0.45 * (TAU * 0.83 * t - 3.6 * along + 0.3 * k).sin();
                let flutter = (TAU * 1.9 * t - 5.5 * along + 0.9 * k).sin();
                let wind = feel.push * (1.0 + 0.4 * gust) + v2(0.75 * gust, 0.65 * gust + 0.55 * flutter) * feel.gusts;
                let wind = wind * if c.fringe { 0.3 } else { 0.35 + 0.65 * along };
                let force = (sag + wind) * (c.masses[i] * UNIT);
                if let Some(b) = self.world.bodies.get_mut(*body) {
                    b.reset_forces(false);
                    b.add_force(Vector::new(force.x, force.y), true);
                }
            }
        }

        self.due = (self.due + dt).min(STEP * MOST_STEPS as f32);
        while self.due >= STEP {
            self.due -= STEP;
            let done = 1.0 - (self.due / dt.max(1e-4)).min(1.0);
            self.tick(from.lerp(at, done), turned + (turn - turned) * done);
        }
        let blend = self.due / STEP;
        for c in &mut self.chains {
            for ((shown, was), is) in c.swing.iter_mut().zip(&c.was).zip(&c.is) {
                *shown = was + (is - was) * blend;
            }
        }
        // Only the directions of the links are taken over: walking the chain again from the exact
        // root keeps every lock as long as it was painted.
        // Hair clings to its neighbours, which keeps a mane together instead of splitting into claws.
        for k in 0..self.chains.len() {
            let c = &self.chains[k];
            let beside = |j: usize| self.chains.get(j).filter(|o| o.fringe == c.fringe && o.lock.front == c.lock.front && !c.fringe);
            let (a, b) = (beside(k.wrapping_sub(1)), beside(k + 1));
            let mut points = std::mem::take(&mut self.combed);
            points.clear();
            let mut p = head.apply(c.lock.path[0]);
            points.push(p);
            for i in 0..c.links.len() {
                let along = (i as f32 + 0.5) / c.links.len() as f32;
                let own = c.swing[i];
                let pull = |o: Option<&Chain>| o.map_or(0.0, |o| CLING * (o.swing_at(along) - own));
                p = p + rotate(c.lock.path[i + 1] - c.lock.path[i], &Rotation::new(turn + own + pull(a) + pull(b)));
                points.push(p);
            }
            self.combed = std::mem::replace(&mut self.chains[k].points, points);
        }
        if self.chains.iter().any(|c| c.points.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())) {
            self.last = None;
        }
    }

    /// One step of the physics, with the head at a given place.
    fn tick(&mut self, at: V2, turn: f32) {
        let head = Rotation::new(turn);
        if let Some(b) = self.world.bodies.get_mut(self.skull) {
            b.set_next_kinematic_position(Isometry::from_parts(unit(at), head));
        }
        self.world.step();
        for c in &mut self.chains {
            std::mem::swap(&mut c.was, &mut c.is);
            let mut p = at + rotate(c.lock.path[0] - self.pivot, &head);
            let mut before = 0.0;
            let mut knotted = false;
            for (i, (body, _)) in c.links.iter().enumerate() {
                let Some(b) = self.world.bodies.get_mut(*body) else { continue };
                let bend = wrap_angle(b.rotation().angle() - turn - before);
                before += bend.clamp(-MAX_BEND, MAX_BEND);
                c.is[i] = before;
                knotted |= bend.abs() > 2.0 * MAX_BEND;
                if knotted {
                    // A violent jerk broke through the limit: untangle the rest of the lock.
                    let (a, z) = (c.lock.path[i], c.lock.path[i + 1]);
                    let rot = Rotation::new(turn + before);
                    b.set_position(Isometry::from_parts(unit(p + rotate((z - a) * 0.5, &rot)), rot), true);
                    b.set_angvel(0.0, true);
                    p = p + rotate(z - a, &rot);
                }
            }
        }
    }

    pub fn bone(&self) -> usize {
        self.bone
    }

    /// Adds the ribbons to the mesh of this frame.
    pub fn weave(&self, split: i32, mesh: &mut HairMesh) -> HairParts {
        let mut parts = HairParts { split, ..Default::default() };
        for (front, runs) in [(false, &mut parts.back), (true, &mut parts.front)] {
            // First a wide dark copy that gives the hair body and closes the gaps between the locks.
            for (run, wide) in runs.iter_mut().zip([1.55, 1.0]) {
                let first = mesh.indices.len();
                for (k, c) in self.chains.iter().enumerate().filter(|(_, c)| c.lock.front == front) {
                    c.ribbon(mesh, wide);
                    if wide == 1.0 && !c.fringe {
                        c.flyaways(mesh, &self.wisps, self.clock, k as f32);
                    }
                }
                *run = (first as i32, (mesh.indices.len() - first) as i32);
            }
        }
        parts
    }
}

impl Chain {
    /// Swing at `along` (`0.0..=1.0`) of the way down the lock.
    fn swing_at(&self, along: f32) -> f32 {
        let n = self.swing.len();
        let x = (along * n as f32 - 0.5).clamp(0.0, (n - 1) as f32);
        let i = (x as usize).min(n.saturating_sub(2));
        let next = self.swing[(i + 1).min(n - 1)];
        self.swing[i] + (next - self.swing[i]) * (x - i as f32)
    }

    /// Point and direction at `t` links from the root, on a smooth curve through all joints.
    fn curve(&self, t: f32) -> (V2, V2) {
        let p = &self.points;
        let n = p.len() - 1;
        let i = (t as usize).min(n - 1);
        if t > n as f32 {
            // Beyond the tip it just goes on straight.
            let (last, dir) = (p[n], p[n] - p[n - 1]);
            return (last + dir * (t - n as f32), dir * (1.0 / dir.len().max(1e-3)));
        }
        let u = t - i as f32;
        let before = if i > 0 { p[i - 1] } else { p[0] * 2.0 - p[1] };
        let after = if i + 2 <= n { p[i + 2] } else { p[n] * 2.0 - p[n - 1] };
        let (a, b) = ((p[i + 1] - before) * 0.5, (after - p[i]) * 0.5);
        let d = p[i + 1] - p[i];
        let c2 = d * 3.0 - a * 2.0 - b;
        let c3 = (a + b) - d * 2.0;
        let at = p[i] + (a + (c2 + c3 * u) * u) * u;
        let dir = a + (c2 * 2.0 + c3 * (3.0 * u)) * u;
        (at, dir * (1.0 / dir.len().max(1e-3)))
    }

    /// Lays a strip of the atlas along the lock, up to `reach` times its length; `edges` gives its two sides at a point.
    fn strip(&self, mesh: &mut HairMesh, uv: [f32; 4], reach: f32, rings: usize, mut edges: impl FnMut(f32, V2, V2) -> (V2, V2)) {
        let base = mesh.vertices.len() as u16;
        let n = (self.points.len() - 1) as f32;
        for r in 0..=rings {
            let k = r as f32 / rings as f32;
            let (p, dir) = self.curve(k * n * reach);
            let (a, b) = edges(k, p, dir);
            for (q, u) in [(a, uv[0]), (b, uv[2])] {
                let fix = |x: f32| (x * 8.0).clamp(-32_000.0, 32_000.0) as i16;
                mesh.vertices.push(HairVertex {
                    pos: [fix(q.x), fix(q.y)],
                    uv: [(u * 65_535.0) as u16, ((uv[1] + (uv[3] - uv[1]) * k) * 65_535.0) as u16],
                    bones: [RIBBON_BONE, 0, 0, 0],
                    weights: [255, 0, 0, 0],
                });
            }
        }
        for r in 0..rings as u16 {
            let q = base + r * 2;
            mesh.indices.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2]);
        }
    }

    fn ribbon(&self, mesh: &mut HairMesh, wide: f32) {
        let half = 0.5 * self.lock.width;
        self.strip(mesh, self.lock.uv, 1.0, (self.points.len() - 1) * SMOOTH, |along, p, d| {
            // Looking from the root to the tip, the left edge of the strip is on the left.
            let side = v2(d.y, -d.x) * (half * (1.0 + (wide - 1.0) * (1.0 - along * along)));
            (p + side, p - side)
        });
    }

    /// Single strands that left the lock and flutter beside it.
    fn flyaways(&self, mesh: &mut HairMesh, wisps: &[[f32; 4]], t: f32, k: f32) {
        for (s, uv) in wisps.iter().enumerate() {
            let q = k * 2.0 + s as f32;
            let away = if s == 0 { 1.0 } else { -1.0 } * (0.55 + 0.35 * (q * 2.4).sin());
            self.strip(mesh, *uv, 1.16, (self.points.len() - 1) * 2, |along, p, d| {
                let wave = 0.28 * (TAU * 0.9 * t - 6.0 * along + q * 1.7).sin();
                let off = self.lock.width * (away * (0.20 + 0.60 * along * along) + wave * along);
                let side = v2(d.y, -d.x);
                let c = p + side * off;
                (c + side * WISP, c - side * WISP)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    const CALM: HairFeel = HairFeel { flow: v2(0.0, 0.0), push: v2(0.0, 0.0), gusts: 0.0, stiffness: 1.0 };

    fn mane(name: &str) -> (Skeleton, Mane) {
        let sk = super::super::assets::skeletons().unwrap()[name].clone();
        let m = Mane::new(&sk).unwrap();
        (sk, m)
    }

    #[test]
    fn hair_rests_exactly_as_painted() {
        for name in ["man", "singer"] {
            let (sk, mut m) = mane(name);
            for _ in 0..120 {
                m.step(&Affine::IDENTITY, 1.0 / 60.0, CALM);
            }
            for (c, lock) in m.chains.iter().zip(&sk.locks) {
                for (p, q) in c.points.iter().zip(&lock.path) {
                    assert!((*p - *q).len() < 0.5, "{name}: {p:?} instead of {q:?}");
                }
            }
        }
    }

    /// The point of the whole module: hair lags behind the head, swings past it and calms down, and
    /// it does the same thing at any frame rate.
    #[test]
    fn hair_lags_swings_and_settles_at_any_frame_rate() {
        for (name, fps) in [("man", 60), ("man", 30), ("singer", 60), ("singer", 144)] {
            let (sk, mut m) = mane(name);
            let neck = m.pivot;
            let calm = HairFeel { flow: v2(if name == "man" { -0.75 } else { 0.8 }, 0.4), ..CALM };
            let tip = |m: &Mane| *m.chains[3].points.last().unwrap();
            let painted = *sk.locks[3].path.last().unwrap();
            let nod = |a: f32| Affine::pivot(neck, neck, a, v2(1.0, 1.0));
            m.step(&nod(0.0), 1.0 / fps as f32, calm);
            let (mut most_late, mut swing) = (0.0f32, 0.0f32);
            for i in 1..=fps * 5 {
                let t = i as f32 / fps as f32;
                let a = 0.9 * (t / 0.12).min(1.0);
                m.step(&nod(a), 1.0 / fps as f32, calm);
                let stiff = nod(a).apply(painted);
                let off = (tip(&m) - stiff).len();
                if t < 0.2 { most_late = most_late.max(off) } else { swing = swing.max(off) }
                if t > 4.9 {
                    // It ends up between stiff and hanging straight down.
                    let hanging = (stiff - painted).len();
                    assert!(off < 0.8 * hanging, "{name}: {off} px off for good, {hanging} is limp");
                    let before = tip(&m);
                    m.step(&nod(a), 1.0 / fps as f32, calm);
                    assert!((tip(&m) - before).len() < 0.6, "{name}: never calms down");
                }
            }
            assert!(most_late > 35.0, "{name} at {fps}: follows like a helmet ({most_late})");
            assert!(swing > 15.0, "{name} at {fps}: {swing}");
        }
    }

    #[test]
    fn stays_whole_through_the_wildest_moves() {
        for name in ["man", "singer"] {
            let (sk, mut m) = mane(name);
            let neck = m.pivot;
            let mut worst = 0.0f32;
            for i in 0..60 * 20 {
                let t = i as f32 / 60.0;
                let a = 1.4 * (t * 15.0).sin();
                let at = neck + v2(60.0 * (t * 3.0).sin(), 80.0 * (t * 9.0).sin().abs()) + if i == 600 { v2(-1500.0, 0.0) } else { v2(0.0, 0.0) };
                let feel = HairFeel { flow: v2(0.0, 1.0), push: v2(900.0, 900.0), gusts: 1500.0, stiffness: 0.4 };
                m.step(&Affine::pivot(neck, at, a, v2(1.0, 1.0)), 1.0 / 60.0, feel);
                for (c, lock) in m.chains.iter().zip(&sk.locks) {
                    for w in 0..lock.path.len() - 1 {
                        let (now, painted) = ((c.points[w + 1] - c.points[w]).len(), (lock.path[w + 1] - lock.path[w]).len());
                        assert!((now - painted).abs() < 0.05, "a lock stretched");
                    }
                    let bend = |w: &[V2]| wrap_angle((w[2] - w[1]).angle() - (w[1] - w[0]).angle());
                    for (now, painted) in c.points.windows(3).zip(lock.path.windows(3)) {
                        worst = worst.max(wrap_angle(bend(now) - bend(painted)).abs());
                    }
                }
            }
            assert!(worst < 1.3 * MAX_BEND, "{name}: hair folds by {worst} rad");
        }
    }

    #[test]
    fn costs_next_to_nothing() {
        let (_, mut man) = mane("man");
        let (_, mut singer) = mane("singer");
        let mut mesh = HairMesh::default();
        let start = Instant::now();
        const FRAMES: u32 = 4_000;
        for i in 0..FRAMES {
            let a = 0.6 * (i as f32 * 0.2).sin();
            mesh.clear();
            for m in [&mut man, &mut singer] {
                let head = Affine::pivot(m.pivot, m.pivot, a, v2(1.0, 1.0));
                m.step(&head, 1.0 / 60.0, HairFeel { gusts: 500.0, ..CALM });
                m.weave(0, &mut mesh);
            }
        }
        let each = start.elapsed() / FRAMES;
        println!("hair: {each:?} per frame, {} vertices", mesh.vertices.len());
        assert!(mesh.vertices.len() < 65_535);
    }
}
