//! A black lake behind the graves. The ferryman takes her across; hundreds of candles float on the
//! water, each one listens to its own note. At the big moment they all leave the water and stay in
//! the sky for the rest of the night.

use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep, Rng};
use crate::tale::canvas::{shine, Grain, Ink};
use crate::tale::night::beasts::Purr;
use crate::tale::night::bits::Kind as Bit;
use crate::tale::night::cam::{take, Cam, Take};
use crate::tale::night::figure::{Body, Pose, Who};
use crate::tale::night::shapes::{self, ring, Wrap};
use crate::tale::night::skins::Look;
use crate::tale::night::solid::{v3, Lamp, Mesh, Painter, Place, Turn, V3};
use crate::tale::night::yard::{Set, EMBER, WAX};
use crate::tale::night::{sky, Flock, World, BLUE};
use crate::tale::Tick;

struct Light {
    at: V3,
    look: f32,
    /// How far it has risen from the water.
    up: f32,
    /// Waits this long after the big moment.
    wait: f32,
    hue: Ink,
}

/// Bones of something very big below the boat.
struct Fish {
    at: V3,
    yaw: f32,
    /// 0..1 while it is in the air, from the first to the second place.
    leap: f32,
    way: (V3, V3),
}

/// Seconds the fish spends in the air.
const LEAP: f32 = 2.4;

#[derive(Default)]
pub struct Ferry {
    man: Option<Body>,
    boat: Mesh,
    bones: Mesh,
    at: V3,
    speed: f32,
    row: f32,
    tilt: f32,
    lights: Vec<Light>,
    rings: Vec<(V3, f32, f32)>,
    fish: Option<Fish>,
    pole: V3,
    risen: bool,
    freed: usize,
    /// Seconds since the fish has leapt.
    rest: f32,
}

const TAKES: [Take; 7] = [
    take(2.55, 5.0, 1.2, 0.85).moves(0.05, 0.0, 0.03),
    take(0.5, 5.6, 1.8, 0.85).moves(0.04, 0.05, 0.0),
    take(1.35, 6.2, 0.75, 0.95).moves(0.03, 0.03, 0.0),
    take(2.9, 3.3, 1.15, 0.9),
    take(1.2, 9.0, 3.0, 0.8).lens(1.25).moves(0.05, 0.0, 0.0),
    take(-2.2, 6.6, 0.6, 1.2).moves(0.03, 0.05, 0.0),
    take(0.15, 6.4, 3.9, 0.3).moves(0.06, 0.0, 0.0),
];

fn hull() -> Mesh {
    let mut m = Mesh::default();
    // Ribs from stern to bow: half width, height of the edge, height of the keel.
    let ribs = [(-1.75f32, 0.05f32, 0.95f32, 0.62f32), (-1.35, 0.34, 0.50, 0.05), (-0.60, 0.50, 0.38, -0.10), (0.30, 0.52, 0.37, -0.12), (1.05, 0.38, 0.46, -0.02), (1.55, 0.17, 0.64, 0.24), (1.85, 0.03, 0.98, 0.66)];
    for i in 0..ribs.len() - 1 {
        let (a, b) = (ribs[i], ribs[i + 1]);
        for s in [-1.0f32, 1.0] {
            let edge = |r: (f32, f32, f32, f32)| v3(r.1 * s, r.2, r.0);
            let belly = |r: (f32, f32, f32, f32)| v3(r.1 * 0.72 * s, lerp(r.3, r.2, 0.35), r.0);
            let keel = |r: (f32, f32, f32, f32)| v3(0.0, r.3, r.0);
            let u = |z: f32| z * 26.0 + 60.0;
            for (p, q, v) in [(edge(a), belly(a), 0.0), (belly(a), keel(a), 18.0)] {
                let (p2, q2) = if v == 0.0 { (edge(b), belly(b)) } else { (belly(b), keel(b)) };
                m.sheet([p, p2, q2, q], [[u(a.0), v], [u(b.0), v], [u(b.0), v + 14.0], [u(a.0), v + 14.0]], Look::Wood);
            }
        }
    }
    // Floor and benches.
    m.block(v3(0.0, 0.02, 0.0), v3(0.36, 0.03, 1.1), Look::Wood, 40.0);
    m.block(v3(0.0, 0.26, 0.42), v3(0.44, 0.05, 0.14), Look::Wood, 40.0);
    m.block(v3(0.0, 0.26, -0.78), v3(0.42, 0.05, 0.12), Look::Wood, 40.0);
    m
}

/// Ribs, skull and tail of the great fish.
fn fish_bones() -> Mesh {
    let mut m = Mesh::default();
    let b = |f: f32| Wrap::new(Look::Bone, 12.0, 0.0, f);
    let mut spine = Vec::new();
    for i in 0..9 {
        let z = 1.2 - 0.52 * i as f32;
        let k = 0.075 * (1.0 - 0.07 * i as f32);
        spine.push(crate::tale::night::shapes::Ring { at: v3(0.0, 0.0, z), turn: Turn { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 0.0, 1.0), z: v3(0.0, -1.0, 0.0) }, rx: k, rz: k });
    }
    m.tube(&spine, 5, b(120.0), 0.0);
    for i in 0..8 {
        let z = 0.95 - 0.44 * i as f32;
        let l = 0.95 * (1.0 - ((i as f32 - 2.0) / 7.0).powi(2)).max(0.2);
        for s in [-1.0f32, 1.0] {
            let mut rib = Mesh::default();
            rib.tube(&[ring(0.0, 0.050, 0.055, 0.0), ring(-l * 0.45, 0.044, 0.050, 0.10), ring(-l * 0.8, 0.034, 0.038, 0.06), ring(-l, 0.012, 0.012, -0.06)], 5, b(40.0), 0.0);
            m.join(&rib, &Place::new(v3(0.03 * s, 0.0, z), Turn::roll(-s * 0.55).then(&Turn::pitch(0.25))));
        }
    }
    let mut head = Mesh::default();
    head.tube(&[ring(0.75, 0.05, 0.07, 0.0), ring(0.45, 0.20, 0.24, 0.0), ring(0.05, 0.34, 0.40, 0.0), ring(-0.18, 0.18, 0.24, 0.0)], 8, Wrap::new(Look::Bone, 48.0, 0.0, 60.0), 0.0);
    for s in [-1.0f32, 1.0] {
        // Dark holes with a light deep inside, and teeth along the jaw.
        for (k, x, skin) in [(0.105, 0.315, Look::Robe), (0.045, 0.325, Look::Glow)] {
            let c = v3(x * s, 0.20, -0.06);
            let q = [c + v3(0.0, k, -k), c + v3(0.0, k, k), c + v3(0.0, -k, k), c + v3(0.0, -k, -k)];
            head.sheet(q, [[2.0, 2.0]; 4], skin);
        }
        for i in 0..5 {
            let (y, w) = (0.36 + 0.08 * i as f32, 0.22 - 0.036 * i as f32);
            let c = v3(w * s, y, 0.16 - 0.03 * i as f32);
            head.sheet([c, c + v3(0.0, 0.05, 0.0), c + v3(0.0, 0.025, 0.11), c + v3(0.0, 0.02, 0.10)], [[2.0, 2.0]; 4], Look::Bone);
        }
    }
    m.join(&head, &Place::new(v3(0.0, 0.02, 1.35), Turn::pitch(-std::f32::consts::FRAC_PI_2)));
    for s in [-1.0f32, 1.0] {
        m.sheet([v3(0.0, 0.0, -3.0), v3(0.0, 0.95 * s, -3.9), v3(0.0, 0.6 * s, -3.7), v3(0.0, 0.0, -3.3)], [[0.0, 0.0], [15.0, 0.0], [15.0, 30.0], [0.0, 30.0]], Look::Bone);
    }
    m
}

impl Fish {
    /// Out of the water and in a high bow through the free third of the picture.
    fn jump(&mut self, w: &World, eye: V3, to: V3) {
        let dir = w.free_side(eye, to, w.cam.side, w.cam.now.zoom);
        let mid = eye.flat() + v3(dir.sin(), 0.0, dir.cos()) * 11.5;
        let across = v3(dir.cos(), 0.0, -dir.sin()) * (2.9 * w.cam.side);
        self.way = (mid + across * 1.25, mid - across * 0.75);
        self.leap = 0.0;
    }
}

/// How high the fish leaps.
const HEIGHT: f32 = 4.6;

impl Ferry {
    fn ripple(&mut self, at: V3, force: f32) {
        if self.rings.len() < 10 {
            self.rings.push((at, 0.0, force));
        }
    }

    fn boat_place(&self, time: f32) -> Place {
        let roll = 0.035 * noise1(time * 0.8) + self.tilt;
        Place::new(self.at + V3::UP * (0.05 + 0.02 * noise1(time * 1.1)), Turn::roll(roll).then(&Turn::pitch(0.02 * noise1(time * 0.7 + 40.0))))
    }
}

impl Act for Ferry {
    fn begin(&mut self, w: &mut World, t: &Tick) {
        let mut rng = Rng::new(w.rng.unit(), 0xFE44);
        // About where the boat will be at the big moment.
        let there = 0.85 * (t.chapter().peak - t.chapter().from);
        w.enter(Set::lake(&mut rng, there));
        w.turn_to(sky::LAKE, 0.1);
        w.wind = v3(0.25, 0.0, -0.1);
        w.grows = false;
        self.boat = hull();
        self.bones = fish_bones();
        self.at = v3(0.0, 0.0, 0.0);
        self.speed = 0.7;
        w.arrive(v3(0.0, 0.32, 0.42), 0.0);
        w.girl.pose = Pose::Sit(0.30);
        w.girl.floor = 0.06;
        w.cat.mood = Purr::Sit;
        let mut man = Body::new(Who::Ferryman, v3(0.0, 0.34, -1.05), 0.0);
        man.pose = Pose::Row(0.0);
        self.man = Some(man);
        // Candles in little paper boats, all the way to the other shore.
        let long = t.chapter().len() * 0.9 + 26.0;
        let n = (long * 4.6) as usize;
        for i in 0..n {
            let z = -7.0 + long * (i as f32 + rng.unit()) / n as f32;
            let x = rng.signed() * rng.range(0.6, 9.0);
            let x = x + 1.1 * x.signum();
            let hue = [EMBER, EMBER, shine(255, 140, 190), shine(130, 220, 230)][rng.below(4)];
            self.lights.push(Light { at: v3(x, 0.0, z), look: rng.unit(), up: 0.0, wait: rng.range(0.0, 3.0), hue });
        }
        // First of all the boat in the moonlight.
        w.cam.side = if w.rng.chance(0.5) { -1.0 } else { 1.0 };
        let turn = w.moonward(0.0, w.cam.side, 1.2);
        w.cam.cut(take(turn, 7.0, 1.3, 1.25).moves(0.012, 0.0, 0.10));
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        // One push of the pole every two beats or so.
        self.row = (self.row + dt * (0.30 + 0.16 * a.loud)).fract();
        let pushes = smoothstep(0.08, 0.3, self.row) * (1.0 - smoothstep(0.45, 0.65, self.row));
        self.speed += (0.35 + 1.5 * pushes - self.speed) * (1.0 - (-dt / 0.9).exp());
        self.at.z += self.speed * dt;
        self.at.x = 0.9 * noise1(self.at.z * 0.07 + 3.0);
        ease(&mut self.tilt, 0.05 * pushes - 0.02, 0.4, dt);
        let boat = self.boat_place(w.time);
        let seat = boat.of(v3(0.0, 0.0, 0.42));
        w.girl.at = seat;
        w.girl.floor = seat.y + 0.02;
        w.girl.pose = Pose::Sit(0.30);
        w.girl.goal_yaw = 0.45 * noise1(w.time * 0.12);
        w.girl.gaze = Some(if self.risen { self.at + v3(1.0, 6.0, 9.0) } else { self.at + v3(2.4 * noise1(w.time * 0.2), 0.2, 5.0) });
        w.cat.place(boat.of(v3(0.0, 0.47, 1.18)), 0.25 * noise1(w.time * 0.3));
        w.cat.mood = Purr::Sit;
        w.cat.gaze = Some(self.at + v3(0.6 * noise1(w.time * 0.5), 0.0, 3.0));
        if let Some(m) = &mut self.man {
            let foot = boat.of(v3(0.05, 0.05, -1.15));
            m.at = foot;
            m.floor = foot.y;
            m.pose = Pose::Row(self.row);
            m.step(dt, a, w.wind);
            // The pole goes from his hands to the ground of the lake.
            let to = boat.of(v3(0.78, -1.3, lerp(-0.4, -2.0, pushes.max(smoothstep(0.3, 0.6, self.row)))));
            self.pole += (to - self.pole) * (1.0 - (-dt / 0.12).exp());
        }
        if a.beat || a.kick {
            let r = 1.0 + 6.0 * w.rng.unit();
            let ang = w.rng.unit() * std::f32::consts::TAU;
            let at = self.at + v3(ang.sin() * r, 0.0, ang.cos() * r + 2.0);
            self.ripple(at, 0.5 + a.bass);
        }
        if w.rng.rate(1.2, dt) {
            let at = self.at + v3(0.78, 0.0, -1.0);
            self.ripple(at, 0.4);
        }
        for r in &mut self.rings {
            r.1 += dt;
        }
        self.rings.retain(|r| r.1 < 3.4);
        // The great fish of bones circles below the boat and leaps once.
        let fish = self.fish.get_or_insert(Fish { at: v3(3.0, -1.2, 6.0), yaw: 0.0, leap: -1.0, way: (V3::ZERO, V3::ZERO) });
        let ang = w.time * 0.32;
        let goal = v3(self.at.x + 3.8 * ang.sin(), -0.75, self.at.z + 2.6 + 3.8 * ang.cos());
        let old = fish.at;
        fish.at += (goal - fish.at) * (1.0 - (-dt / 0.9).exp());
        let d = fish.at - old;
        if d.flat().len() > 1e-4 {
            fish.yaw = d.x.atan2(d.z);
        }
        // They rise.
        if !self.risen && t.to_peak() < 0.0 {
            self.risen = true;
            w.flare = 0.6;
            w.cam.side = -w.cam.side;
            let turn = w.moonward(0.0, w.cam.side, 1.05);
            let shot = take(turn, 7.6, 0.75, 1.75).lens(1.05).moves(0.014, 0.16, 0.0);
            w.cam.cut(shot);
            let (eye, to) = Cam::spot(&shot, 0.0, self.at + V3::UP * 0.1, 0.0);
            fish.jump(w, eye, to);
            for _ in 0..3 {
                self.freed += 1;
                let at = self.at + v3(w.rng.signed() * 2.0, 0.3, 2.0 + w.rng.unit() * 3.0);
                w.free(at, BLUE);
            }
        }
        // Once more, when the music asks for it.
        self.rest += dt;
        if let Some(f) = self.fish.as_mut().filter(|f| f.leap >= 1.0 && self.rest > 9.0 && w.cam.age > 0.8 && w.cam.age < 3.0 && t.left() > 4.0) {
            if a.drop > 0.0 || a.kick && a.loud > 0.5 {
                let (eye, to) = (w.cam.at, w.cam.to);
                f.jump(w, eye, to);
                self.rest = 0.0;
            }
        }
        if let Some(f) = &mut self.fish {
            if (0.0..1.0).contains(&f.leap) {
                let k = f.leap;
                f.leap += dt / LEAP;
                let (a0, b0) = f.way;
                f.at = a0.to(b0, k) + V3::UP * (4.0 * HEIGHT * k * (1.0 - k) - 1.0);
                let d = b0 - a0;
                f.yaw = d.x.atan2(d.z);
                if w.rng.rate(60.0, dt) {
                    let at = f.at + v3(w.rng.signed(), w.rng.signed() * 0.5, w.rng.signed());
                    w.bits.add(&mut w.rng, Bit::Spark, at, V3::ZERO, 1.2, shine(170, 230, 240));
                }
                if k >= 1.0 || k < dt {
                    let at = v3(f.at.x, 0.0, f.at.z);
                    w.cam.shake = 0.4;
                    w.bits.burst(&mut w.rng, Bit::Spark, at, 4.5, 60, 1.4, |_| shine(190, 236, 244));
                }
            }
        }
        for l in &mut self.lights {
            l.at.x += 0.05 * noise1(w.time * 0.2 + l.look * 90.0) * dt;
            // The boat pushes them aside.
            let d = (l.at - self.at).flat();
            if l.up < 0.05 && d.x.abs() < 0.85 && d.z.abs() < 2.1 {
                l.at.x += (0.85 - d.x.abs()) * d.x.signum() * dt * 3.0;
            }
            if self.risen && (l.at.z - self.at.z < 15.0 || l.up > 0.0) {
                l.wait -= dt;
                if l.wait < 0.0 {
                    l.up += dt * (0.35 + 0.35 * l.look + 0.5 * a.loud) * (1.0 + 0.06 * l.up);
                    l.at.x += 0.10 * noise1(w.time * 0.6 + l.look * 50.0) * dt;
                }
            }
        }
        if self.risen {
            w.sky.lanterns = (w.sky.lanterns + dt * 0.11).min(1.0);
        }
        w.flock = Flock::Ring(self.at + v3(0.0, 1.7, 0.6), 2.4);
        let (at, yaw) = (self.at + V3::UP * 0.1, 0.0);
        if w.cam.due(a, 5.5) && !(self.risen && t.to_peak() > -6.0) {
            let World { cam, rng, .. } = w;
            cam.next(rng, &TAKES, at, yaw, |_, _| true);
        }
        w.cam.follow(dt, at, yaw);
        w.lamp = 1.0;
    }

    fn end(&mut self, w: &mut World) {
        w.sky.lanterns = 1.0;
        w.meet(Who::Ferryman);
        w.grows = true;
        while self.freed < 3 {
            self.freed += 1;
            let at = w.girl.at + V3::UP;
            w.free(at, BLUE);
        }
        w.girl.pose = Pose::Stand;
        w.go_home();
    }

    fn lamps(&self, w: &World, out: &mut Vec<Lamp>) {
        // The nearest lights on the water.
        let mut near: Vec<&Light> = self.lights.iter().filter(|l| l.up < 6.0).collect();
        near.sort_by(|a, b| (a.at - w.cam.to).len().total_cmp(&(b.at - w.cam.to).len()));
        out.extend(near.iter().take(5).map(|l| Lamp { at: l.at + V3::UP * (0.35 + l.up), reach: 2.4, color: WAX.map(|v| v * (0.35 + 0.5 * w.level((l.look * 31.0) as usize))) }));
    }

    fn draw(&self, p: &mut Painter, w: &World) {
        let place = self.boat_place(w.time);
        p.mesh(&self.boat, &place, &w.kit.skins);
        if let Some(m) = &self.man {
            p.tint = [1.25; 3];
            m.draw(p, &w.kit.skins);
            p.tint = [1.0; 3];
            let top = m.palm(0) + (m.palm(0) - self.pole).unit() * 0.55;
            shapes::rod(p, top, 0.022, self.pole, 0.022, Look::Wood, &w.kit.skins);
            // His own lamp hangs at the stern.
            let hook = place.of(v3(0.0, 1.45, -1.72));
            shapes::rod(p, hook, 0.016, place.of(v3(0.0, 0.8, -1.72)), 0.02, Look::Iron, &w.kit.skins);
        }
        if let Some(f) = &self.fish {
            let pitch = if (0.0..1.0).contains(&f.leap) { 1.1 - 2.2 * f.leap } else { 0.0 };
            // Under water it is seen where the reflection would be.
            let sunk = f.at.y < -0.4;
            if (!sunk || p.below) && p.view(f.at).z > 2.6 {
                let f = Fish { at: v3(f.at.x, if sunk { -f.at.y } else { f.at.y }, f.at.z), ..*f };
                p.glow = 0.8 + 0.4 * w.loud;
                p.mesh(&self.bones, &Place::new(f.at, Turn::yaw(f.yaw).then(&Turn::pitch(pitch))), &w.kit.skins);
                p.glow = 1.0;
            }
        }
        // Paper boats with candles in them.
        for l in &self.lights {
            let at = l.at + V3::UP * (l.up + 0.015 * noise1(w.time * 1.3 + l.look * 30.0));
            if !p.sees(at, 0.3) || p.view(at).z > p.air.far * 2.0 {
                continue;
            }
            let level = w.level((l.look * 31.0) as usize);
            if l.up > 0.05 {
                p.card(&w.kit.balloon, at, (0.20 + 0.5 * l.up).min(0.38 + 0.10 * l.look), false, false);
                continue;
            }
            p.card(&w.kit.paper, at, 0.20, l.look > 0.5, true);
            let f = ((w.time * 9.0 + l.look * 40.0) as usize) % w.kit.flames.len();
            p.card(&w.kit.flames[f], at + V3::UP * 0.13, 0.10 + 0.17 * level, l.look > 0.5, false);
        }
    }

    fn surface(&self, p: &mut Painter, w: &World) {
        let g = Grain::get();
        let t = w.time;
        let rings = &self.rings;
        let boat = self.at;
        let own = [w.look.top[0] * 0.55, w.look.top[1] * 0.62, w.look.top[2] * 0.70];
        let fish = self.fish.as_ref().filter(|f| !(0.0..1.0).contains(&f.leap)).map(|f| (f.at, f.yaw.sin(), f.yaw.cos()));
        let pulse = w.pulse;
        p.mirror(false, |x, z| {
            let n = g.at((x * 22.0 + t * 7.0) as i32, (z * 60.0 - t * 9.0) as i32) - 0.5;
            let mut off = 0.10 * n;
            let mut light = 0.10 * (n - 0.25).max(0.0);
            for (at, age, force) in rings {
                let d = ((x - at.x) * (x - at.x) + (z - at.z) * (z - at.z)).sqrt() - age * 1.5;
                if d.abs() < 0.16 {
                    let k = (1.0 - d.abs() / 0.16) * (1.0 - age / 3.4) * force;
                    off += 0.10 * k;
                    light += 0.22 * k;
                }
            }
            // The wake spreads behind the boat.
            let (dx, dz) = (x - boat.x, boat.z - z);
            if dz > -1.8 {
                let arm = (dx.abs() - 0.42 - 0.26 * (dz + 1.8)).abs();
                if arm < 0.09 {
                    light += 0.20 * (1.0 - arm / 0.09) * (1.0 - (dz + 1.8) / 14.0).max(0.0);
                }
            }
            let mut c = [own[0] + light, own[1] + light, own[2] + light];
            if let Some((at, s, k)) = fish {
                // Something shines down there.
                let (u, v) = (x - at.x, z - at.z);
                let (along, across) = (u * s + v * k, u * k - v * s);
                if (-2.8..1.9).contains(&along) && across.abs() < 0.9 {
                    let rib = (along * 14.0).sin() > 0.1 && across.abs() < 0.8 * (1.0 - (along + 0.4).powi(2) / 7.0);
                    if rib || across.abs() < 0.07 {
                        let q = 0.20 + 0.22 * pulse;
                        c = [c[0] + 0.45 * q, c[1] + 1.2 * q, c[2] + 1.15 * q];
                    }
                }
            }
            (off, 0.82, c)
        });
    }

    fn shine(&self, p: &mut Painter, w: &World) {
        for l in &self.lights {
            let at = l.at + V3::UP * (l.up + 0.2);
            if p.sees(at, 0.8) {
                let level = w.level((l.look * 31.0) as usize);
                p.halo(at, 0.34 + 0.30 * level, l.hue, 0.30 + 0.32 * level);
            }
        }
        if !p.below {
            let hook = self.boat_place(w.time).of(v3(0.0, 1.30, -1.72));
            p.halo(hook, 0.7, shine(110, 230, 220), 0.55 + 0.2 * w.pulse);
            p.halo(hook, 0.2, shine(230, 255, 250), 0.9);
        }
    }
}
