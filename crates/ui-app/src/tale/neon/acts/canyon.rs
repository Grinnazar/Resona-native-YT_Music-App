//! The canyon between the towers, high above the street. Cars stream by and every house is an
//! equaliser. In the biggest moment of a song the current fails, and when it comes back it is too
//! much; or lasers and a swarm of drones paint the sky over the roofs.

use std::f32::consts::{PI, TAU};

use super::weather::{blend, halos, hand, rain, tint, Bits, Color, CYAN, GOLD, ORANGE, PINK, VIOLET};
use super::Act;
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep};
use crate::tale::neon::film::{Air, Block, Glow, Shot, Sky, Stuff, GROUPS};
use crate::tale::neon::folk::{light_of, thing, Cat, Ghost};
use crate::tale::neon::model::{Set, Who};
use crate::tale::neon::prints;
use crate::tale::neon::space::{v3, Eye, Place, Quat, V3};
use crate::tale::neon::{Door, World};
use crate::tale::Tick;

/// Pink signs, cyan signs, warm lamps, streets below, great screen, violet lines, crowns, sky.
const LAMPS: [Color; GROUPS] = [PINK, CYAN, [1.0, 0.62, 0.30], [1.0, 0.36, 0.30], [0.95, 0.75, 1.0], VIOLET, [0.55, 0.85, 1.0], [0.16, 0.20, 0.55]];
/// Heights at which one can drive without hitting a bridge.
const LANES: [f32; 5] = [13.5, 27.3, 37.0, 42.0, 54.0];
/// The canyon ends here.
const END: f32 = 236.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Flight,
    /// Too much current.
    Overload,
    /// Lasers and drones above the roofs.
    Show,
}

struct Flyer {
    who: Who,
    at: V3,
    /// 1 drives ahead of us, -1 comes towards us.
    way: f32,
    fast: f32,
    color: Color,
    seed: f32,
}

/// One drone of the swarm.
#[derive(Clone, Copy, Default)]
struct Dot {
    at: V3,
    from: V3,
    color: Color,
    old: Color,
}

pub struct Canyon {
    mode: Mode,
    path: usize,
    y: f32,
    /// How far the camera gets.
    far: f32,
    along: f32,
    cars: Vec<Flyer>,
    train: f32,
    cats: Vec<Cat>,
    /// The whale of light that comes when there is too much current, and since when.
    whale: Option<(Ghost, f32)>,
    bits: Bits,
    gain: f32,
    /// How far along the canyon there is current.
    front: f32,
    groups: [f32; GROUPS],
    /// Too much light, right after it came back.
    surge: f32,
    since: f32,
    arcs: Vec<(V3, V3, f32, f32)>,
    swarm: Vec<Dot>,
    figure: usize,
    fly: f32,
    beam: f32,
    fan: f32,
}

/// What the swarm draws: a sign, how large, and how fast its poses change.
const FIGURES: [(&str, f32, f32); 6] = [("cat_sit", 104.0, 0.8), ("crane", 124.0, 5.0), ("butterfly", 112.0, 6.0), ("koi", 118.0, 4.0), ("rabbit", 116.0, 3.0), ("moon", 100.0, 0.0)];
const DRONES: usize = 640;
/// The middle of what they draw.
const STAGE: V3 = V3 { x: 0.0, y: 132.0, z: 172.0 };
/// Edge of the roof from which it is watched.
const ROOF: V3 = V3 { x: 0.0, y: -27.4, z: 111.2 };

impl Canyon {
    pub fn new(w: &mut World, t: &Tick, mode: Mode) -> Self {
        let far = match mode {
            Mode::Flight => (t.chapter().len() * 5.0).min(128.0),
            Mode::Overload => 62.0,
            Mode::Show => 60.0,
        };
        let cars = if mode == Mode::Show { 5 } else { 13 };
        let cars = (0..cars)
            .map(|i| {
                let way = if i % 2 == 0 { 1.0 } else { -1.0 };
                let who = [Who::Car, Who::Cab, Who::Van, Who::Car, Who::Car][w.rng.below(5)];
                let lane = LANES[if i < 6 { 1 + i / 2 } else { w.rng.below(5) }];
                let color = [CYAN, PINK, [1.0, 0.86, 0.62], VIOLET, ORANGE][w.rng.below(5)];
                let at = v3(way * w.rng.range(2.6, 5.4), w.rng.range(-10.0, 170.0), lane + w.rng.range(-0.5, 0.5));
                Flyer { who, at, way, fast: w.rng.range(11.0, 20.0), color, seed: w.rng.range(0.0, 50.0) }
            })
            .collect();
        let mut cats: Vec<Cat> = Vec::new();
        if mode == Mode::Show {
            for (x, yaw) in [(-1.05, PI - 0.22), (1.18, PI + 0.30), (1.52, PI - 0.1)] {
                cats.extend(Cat::new(w, "sit", ROOF + v3(x, 0.0, 0.0), yaw));
            }
        } else if let Some(s) = w.library.stage(Set::Canyon) {
            cats.extend(Cat::new(w, "sit", s.mark("cat"), PI + 0.25));
        }
        for (i, c) in cats.iter_mut().enumerate() {
            c.actor.t = i as f32 * 2.3;
        }
        Self {
            mode,
            path: w.rng.below(3),
            y: 0.0,
            far,
            along: 0.0,
            cars,
            train: -w.rng.range(1.0, 5.0),
            cats,
            whale: None,
            bits: Bits::default(),
            gain: 0.8,
            front: 1e4,
            groups: [1.0; GROUPS],
            surge: 0.0,
            since: 0.0,
            arcs: Vec::new(),
            swarm: vec![Dot::default(); if mode == Mode::Show { DRONES } else { 0 }],
            figure: w.rng.below(FIGURES.len()),
            fly: 1.0,
            beam: 0.0,
            fan: 0.0,
        }
    }

    fn eye(&self, w: &World) -> Eye {
        let wide = (1.6 / w.aspect.max(0.5)).clamp(0.8, 1.9);
        let y = self.y;
        let free = smoothstep(0.0, 24.0, y);
        let h = hand(w.t, w.seed, if self.mode == Mode::Show || self.path == 0 && y < 1.0 { 0.02 } else { lerp(0.03, 0.16, free) });
        let mut e = match self.mode {
            Mode::Show => {
                // We sit behind two who have the best seats.
                let k = smoothstep(0.0, 1.0, self.along);
                let a = (w.seed * 9.0).sin() * 0.35 + 0.35 * (w.t * 0.10).sin();
                let at = ROOF + v3(a, lerp(-3.3, -2.35, k), lerp(0.34, 0.62, k));
                Eye { at, look: at + v3(-0.10 * a, 1.0, lerp(0.30, 0.24, k)), roll: 0.015 * (w.t * 0.2).sin(), open: 1.02 }
            }
            _ => {
                let up = match self.path {
                    0 => lerp(28.02, 33.5, smoothstep(0.6, 26.0, y)),
                    1 => lerp(57.0, 33.0, smoothstep(0.0, 34.0, y)),
                    _ => lerp(13.0, 33.0, smoothstep(-2.0, 28.0, y)),
                };
                let sway = noise1(w.t * 0.11 + w.seed * 7.0) * smoothstep(10.0, 40.0, y);
                let start = match self.path {
                    0 => v3(-1.94, -6.62, 0.0),
                    1 => v3(1.5, -8.0, 0.0),
                    _ => v3(-3.0, -6.0, 0.0),
                };
                let at = v3(lerp(start.x, 2.0 * sway, free), start.y + y, up);
                let down = [3.4, 13.0, -6.0][self.path];
                let look = v3(lerp(start.x * 0.2, 1.2 * sway, free), at.y + 40.0, up - lerp(down, 5.0, free));
                Eye { at, look, roll: -0.10 * noise1(w.t * 0.11 + w.seed * 7.0 + 0.35) * free, open: 1.0 + 0.05 * w.heat }
            }
        };
        e.at += h;
        e.look += h * -1.0;
        // A kick is felt up here too.
        let jolt = 0.05 * self.surge;
        e.at += v3(noise1(w.t * 17.0), noise1(w.t * 19.0 + 5.0), noise1(w.t * 23.0 + 9.0)) * jolt;
        e.open = (e.open * wide.sqrt() * (1.0 - 0.014 * w.kick)).min(1.5);
        e
    }

    /// Where the current is, seen from the moment of the song.
    fn current(&mut self, w: &mut World, t: &Tick) {
        if self.mode != Mode::Overload {
            return;
        }
        let p = t.to_peak();
        let here = self.y;
        // The darkness runs towards us from the far end and the light runs back.
        self.front = if p > 1.9 || p < -4.0 {
            1e4
        } else if p > 0.0 {
            lerp(here - 30.0, 300.0, smoothstep(0.35, 1.9, p))
        } else {
            here - 20.0 - p * 420.0
        };
        for (i, g) in self.groups.iter_mut().enumerate() {
            let turn = [4, 1, 3, 6, 0, 2, 5, 7][i] as f32;
            let goal = if i == 7 {
                0.6
            } else if p > 0.35 + 0.19 * turn || p <= 0.0 {
                1.0
            } else {
                0.0
            };
            let tau = if goal > *g { 0.02 } else { 0.05 };
            ease(g, goal, tau, t.dt);
        }
        // Before it fails, everything flickers.
        if p > 0.0 && p < 7.0 && w.rng.rate(1.0 + (7.0 - p) * 1.6, t.dt) {
            let g = w.rng.below(7);
            self.groups[g] = 0.15;
        }
        if (-0.1..0.05).contains(&p) && self.surge < 0.5 {
            self.surge = 1.6;
        }
        if p < -0.15 && self.whale.is_none() {
            self.whale = Ghost::new(w, Who::Whale, 0.6).map(|g| (g, -p));
        }
        if p < 0.0 && p > -11.0 && (w.audio.snare || w.audio.kick) {
            // Lightning jumps from sign to sign.
            let (a, b) = (w.rng.range(8.0, 55.0), w.rng.range(-14.0, 14.0));
            let from = v3(-9.6, here + a, w.rng.range(24.0, 48.0));
            let to = v3(9.6, here + a + b, w.rng.range(24.0, 48.0));
            self.arcs.push((from, to, 0.0, w.rng.range(0.0, 100.0)));
            self.bits.sparks(&mut w.rng, from, 14, 6.0, CYAN);
            self.bits.sparks(&mut w.rng, to, 14, 6.0, CYAN);
        }
    }

    /// The figure the swarm shows now: a place and a colour for every drone.
    fn goal(&self, w: &World) -> Vec<(V3, Color)> {
        let (name, size, fast) = FIGURES[self.figure % FIGURES.len()];
        let mid = STAGE;
        let Some(signs) = w.library.signs() else { return Vec::new() };
        let Some(sign) = signs.get(name) else { return Vec::new() };
        let k = size / sign.size[0].max(sign.size[1]);
        let n = sign.poses();
        let step = w.t * fast * 0.5;
        let i = step as usize;
        let points = sign.bent(i % n, (i + 1) % n, smoothstep(0.0, 1.0, step.fract()));
        let mut dots: Vec<(V3, Color)> = sign.dots(&points, DRONES).into_iter().map(|(p, c)| (mid + v3((p[0] - sign.size[0] * 0.5) * k, 0.0, (p[1] - sign.size[1] * 0.5) * k), c)).collect();
        // Whoever has no place yet waits next to the last one.
        while let (true, Some(last)) = (dots.len() < DRONES, dots.last().copied()) {
            dots.push(last);
        }
        dots
    }

    fn swarm(&mut self, w: &mut World, t: &Tick) {
        if self.swarm.is_empty() {
            return;
        }
        let first = self.since <= t.dt * 1.5;
        self.fly += t.dt / 2.0;
        let big = t.audio.drop > 0.25 || t.to_peak().abs() < 0.06;
        if self.fly > 4.2 && t.audio.beat || big && self.fly > 1.4 {
            for d in &mut self.swarm {
                d.from = d.at;
                d.old = d.color;
            }
            self.figure += 1 + w.rng.below(FIGURES.len() - 2);
            self.fly = 0.0;
        }
        let goal = self.goal(w);
        let burst = STAGE;
        for (i, (d, (to, color))) in self.swarm.iter_mut().zip(goal).enumerate() {
            let own = hash(i as i32 * 5);
            if first {
                // They rise from the roofs.
                d.from = v3((own - 0.5) * 90.0, 60.0 + 150.0 * hash(i as i32 * 7), 70.0);
                d.old = tint(color, 0.2);
            }
            let k = smoothstep(0.0, 1.0, self.fly * 1.35 - 0.35 * own);
            // On their way they fly in a wide curve.
            let mut at = d.from.lerp(to, k);
            let away = (k * PI).sin();
            let a = own * TAU + k * 2.2;
            at += v3(a.cos(), 0.35 * a.sin(), a.sin()) * (away * (10.0 + 30.0 * hash(i as i32 * 11)));
            // Loud music pushes the whole figure apart.
            at += (at - burst) * (0.05 * w.kick * t.audio.bass);
            d.at = at + v3(noise1(w.t * 0.9 + own * 90.0), 0.0, noise1(w.t * 0.8 - own * 70.0)) * 0.25;
            d.color = blend(d.old, color, k);
        }
    }

    fn cars(&mut self, shot: &mut Shot, w: &World) {
        for c in &self.cars {
            let d = c.at - shot.eye.at;
            if d.len() < 2.4 {
                continue;
            }
            let sway = noise1(w.t * 0.5 + c.seed);
            let turn = if c.way > 0.0 { PI } else { 0.0 } + 0.05 * sway;
            let q = Quat::yaw(turn) * Quat::about(v3(0.0, 1.0, 0.0), 0.16 * noise1(w.t * 0.5 + c.seed + 0.6)) * Quat::about(v3(1.0, 0.0, 0.0), 0.03 * noise1(w.t * 0.8 + c.seed * 2.0));
            let place = Place::new(c.at, q, 1.0);
            let near = 1.0 - smoothstep(60.0, 130.0, d.len());
            let light = light_of(shot, c.at).map(|l| tint(l, 1.3));
            let own = [c.color[0], c.color[1], c.color[2], 1.1 + 1.4 * w.kick * w.audio.bass];
            if near > 0.0 {
                thing(shot, w, c.who, place, [6.0, 1.0, 0.0, 0.0], own, &light);
            }
            // Lamps in front, tail lights behind, and the glow of its jets.
            for x in [-0.62, 0.62] {
                let front = place.point(v3(x, -2.25, 0.58));
                let back = place.point(v3(x, 2.25, 0.72));
                if c.way < 0.0 {
                    shot.glows.push(Glow::new(Air::Halo, front, 0.75, tint([1.0, 0.93, 0.78], 0.9)));
                    shot.glows.push(Glow::line(Air::Cone, front, front + v3(0.0, -11.0, -1.2), 1.5, tint([1.0, 0.93, 0.78], 0.10)));
                } else {
                    let trail = 1.5 + 0.16 * c.fast * (0.4 + w.level);
                    shot.glows.push(Glow::line(Air::Spark, back - v3(0.0, trail, 0.0), back, 0.10, tint([1.0, 0.07, 0.10], 0.9)));
                    shot.glows.push(Glow::new(Air::Halo, back, 0.55, tint([1.0, 0.07, 0.10], 0.55)));
                }
            }
            shot.glows.push(Glow::new(Air::Halo, place.point(v3(0.0, 0.0, -0.1)), 1.9, tint(c.color, 0.10 + 0.12 * w.kick)));
        }
        // Down in the streets there are only two streams of light.
        for i in 0..150 {
            let h = |k: i32| hash(i * 13 + k + 900);
            let way = if i % 2 == 0 { 1.0 } else { -1.0 };
            let lane = (i / 2 % 3) as f32;
            let y = shot.eye.at.y - 10.0 + (h(2) * 220.0 + way * w.t * (7.0 + 3.0 * lane)).rem_euclid(220.0);
            let p = v3(way * (1.6 + 3.0 * lane) - 1.0, y, -24.6);
            let color = if way > 0.0 { [1.0, 0.09, 0.08] } else { [1.0, 0.80, 0.52] };
            shot.glows.push(Glow::line(Air::Spark, p - v3(0.0, way * (2.0 + 5.0 * w.level), 0.0), p, 0.42, tint(color, 1.3 + 1.2 * w.kick)));
        }
        // The rest of the traffic is only light.
        for i in 0..70 {
            let h = |k: i32| hash(i * 9 + k);
            let way = if i % 2 == 0 { 1.0 } else { -1.0 };
            let fast = 14.0 + 16.0 * h(1);
            let y = shot.eye.at.y + 40.0 + (h(2) * 190.0 + way * w.t * fast * 0.8).rem_euclid(190.0);
            if y > END {
                continue;
            }
            let p = v3(way * (1.0 + 6.0 * h(3)), y, -14.0 + 62.0 * h(4) * h(5));
            let color = if way > 0.0 { [1.0, 0.10, 0.12] } else { [1.0, 0.90, 0.72] };
            shot.glows.push(Glow::line(Air::Spark, p - v3(0.0, way * 2.6, 0.0), p, 0.16, tint(color, 0.7)));
        }
    }

    /// It rises out of the haze in front of us, turns over our heads and swims on between the houses.
    fn whale(&self, shot: &mut Shot, w: &World) {
        let Some((ghost, age)) = &self.whale else { return };
        let k = age / 15.0;
        let way = |k: f32| {
            let round = 0.55 + k * 4.6;
            let up = smoothstep(0.0, 0.34, k);
            v3(4.2 * round.sin(), shot.eye.at.y + 30.0 + 15.0 * (round * 0.8).cos() + 60.0 * smoothstep(0.62, 1.0, k), lerp(-26.0, 25.0, up) + 4.0 * (round * 0.9).sin())
        };
        let at = way(k);
        let to = (way(k + 0.012) - at).unit();
        let q = Quat::yaw(to.x.atan2(-to.y)) * Quat::about(v3(1.0, 0.0, 0.0), -to.z.clamp(-1.0, 1.0).asin()) * Quat::about(v3(0.0, 1.0, 0.0), 0.35 * (age * 0.5).sin());
        let there = smoothstep(0.0, 0.10, k) * (1.0 - smoothstep(0.90, 1.0, k));
        let color = blend([0.55, 0.95, 1.0], [1.0, 0.45, 0.85], 0.5 + 0.5 * (w.t * 0.35).sin());
        let light = [color[0], color[1], color[2], 1.5 + 1.1 * w.kick * w.audio.bass];
        ghost.draw(shot, Place::new(at, q, 1.55), light, there, 0.10 * w.snare + 0.4 * (1.0 - there), w.kick);
        shot.light(at, 46.0, tint(color, 150.0 * there * (0.6 + 0.8 * w.kick)));
        shot.glows.push(Glow::new(Air::Halo, at, 19.0, tint(color, 0.085 * there)));
    }

    fn train(&self, shot: &mut Shot) {
        if self.train < 0.0 {
            return;
        }
        let head = self.train * 34.0 - 60.0;
        for i in 0..7 {
            let y = head - i as f32 * 13.4;
            if !(shot.eye.at.y - 16.0..END + 20.0).contains(&y) {
                continue;
            }
            let at = v3(6.6, y, 11.4);
            shot.blocks.push(Block::new(Stuff::Plain, at, v3(1.35, 6.5, 1.45), Quat::default()).color([0.10, 0.10, 0.14], 0.35).pic([6.0, 0.0, 0.0, 0.0]));
            // Its windows are an equaliser that travels.
            for s in [-1.0, 1.0] {
                let q = Quat::yaw(s * 0.5 * PI);
                shot.blocks.push(Block::new(Stuff::Wave, at + v3(s * 1.37, 0.0, 0.25), v3(6.1, 0.0, 0.62), q).color([1.0, 0.55, 0.75], 0.0).glow([1.0, 0.78, 0.50], 1.5).pic([0.0, 14.0, 4.0, 0.0]));
                shot.blocks.push(Block::new(Stuff::Plain, at + v3(s * 1.36, 0.0, -0.85), v3(0.02, 6.45, 0.05), Quat::default()).color([0.0; 3], 0.5).glow(tint(PINK, 1.4), 0.0));
            }
            if i == 0 {
                shot.glows.push(Glow::line(Air::Cone, at + v3(0.0, 6.6, 0.0), at + v3(0.0, 34.0, -1.0), 3.0, tint([1.0, 0.92, 0.8], 0.16)));
                shot.light(at + v3(-2.0, 9.0, 0.0), 22.0, [16.0, 13.0, 10.0]);
            }
        }
    }

    fn lasers(&self, shot: &mut Shot, w: &World) {
        let Some(stage) = shot.stage.clone() else { return };
        let a = &w.audio;
        let power = 0.16 + 0.5 * w.level + 0.6 * w.kick * a.bass;
        for (i, m) in stage.marks("roof").enumerate() {
            let side = m.x.signum();
            if m.y < 8.0 || m.y > 190.0 {
                continue;
            }
            let color = [PINK, CYAN, [0.25, 1.0, 0.45], VIOLET][(i + self.figure) % 4];
            for k in 0..4 {
                let spread = (k as f32 - 1.5) * (0.10 + 0.20 * self.fan);
                let tilt = side * (0.55 + 0.35 * (self.beam * 0.7 + i as f32 * 0.9).sin()) + spread;
                let turn = 0.5 * (self.beam * 0.43 + i as f32 * 1.7).sin();
                let way = v3(-tilt.sin(), turn, tilt.cos().abs() + 0.12).unit();
                let level = power * (0.35 + 1.2 * w.band(0.08 + 0.22 * k as f32));
                shot.glows.push(Glow::line(Air::Beam, m, m + way * 260.0, 0.30, tint(color, 2.4 * level)).extra([1.0, 1.3, 0.0, 0.0]));
            }
            shot.glows.push(Glow::new(Air::Halo, m, 5.0, tint(color, 0.25 * power)));
        }
    }

    /// The city that goes on behind the first row of houses.
    fn city(shot: &mut Shot, w: &World) {
        for i in 0..90 {
            let h = |k: i32| hash(i * 11 + k);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (x, y) = if i < 64 { (side * (52.0 + 210.0 * h(1) * h(1)), -20.0 + 420.0 * h(2)) } else { (side * 160.0 * h(1), 300.0 + 190.0 * h(2)) };
            let half = v3(8.0 + 9.0 * h(3), 8.0 + 9.0 * h(4), 24.0 + 46.0 * h(5) * h(6));
            let color = [PINK, CYAN, VIOLET, GOLD][i as usize % 4];
            let b = Block::new(Stuff::Tower, v3(x, y, half.z - 26.0), half, Quat::default());
            shot.blocks.push(b.color([0.075, 0.070, 0.115], 0.7).glow(tint(color, 0.55 + 0.4 * w.level), 0.9 + 0.6 * w.heat).pic([0.5 + 0.8 * w.kick, 0.12, 0.0, 0.0]).seed(h(7)));
        }
    }
}

impl Act for Canyon {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, w.audio);
        self.since += dt;
        let len = t.chapter().len().max(6.0);
        // It waits a moment beside the cat before it flies off.
        let rest = if self.path == 0 && self.mode != Mode::Show { (0.16 * len).min(4.0) } else { 0.0 };
        let pace = if self.mode == Mode::Show { 1.0 } else { 0.55 + 0.9 * w.level };
        self.along = (self.along + dt * pace / (len - rest).max(4.0) * smoothstep(0.0, 2.5, self.since - rest)).min(1.0);
        self.y = self.far * self.along;
        ease(&mut self.gain, 0.70 + 0.40 * w.heat + 0.8 * self.surge, 0.3, dt);
        self.surge *= (-dt / 1.3).exp();
        self.beam += dt * (0.5 + 1.6 * w.level);
        if a.beat {
            self.beam += 0.22;
        }
        ease(&mut self.fan, 0.25 + 0.9 * w.kick + 0.4 * a.mid, 0.12, dt);
        self.current(w, t);
        for arc in &mut self.arcs {
            arc.2 += dt / 0.28;
        }
        self.arcs.retain(|a| a.2 < 1.0);
        if let Some((ghost, age)) = &mut self.whale {
            *age += dt;
            ghost.actor.step(dt * (0.85 + 0.5 * w.level));
        }
        self.swarm(w, t);
        let here = self.eye(w).at.y;
        let fast = 0.65 + 0.7 * w.level + 0.35 * w.kick * a.bass;
        for c in &mut self.cars {
            c.at.y += c.way * c.fast * fast * dt;
            c.at.x += 0.25 * noise1(w.t * 0.35 + c.seed * 3.0) * dt;
            let (gone, back) = if c.way > 0.0 { (c.at.y > (here + 175.0).min(END), here - 14.0) } else { (c.at.y < here - 12.0, (here + 170.0).min(END)) };
            if gone {
                c.at = v3(c.way * w.rng.range(2.6, 5.4), back - c.way * w.rng.range(0.0, 20.0), LANES[w.rng.below(5)] + w.rng.range(-0.5, 0.5));
            }
        }
        self.train += dt;
        if self.train > 12.0 {
            self.train = -w.rng.range(3.0, 9.0);
        }
        for (i, cat) in self.cats.iter_mut().enumerate() {
            cat.target = if self.mode == Mode::Show {
                // Now and then one looks at the other.
                ((w.t * 0.09 + i as f32 * 0.37).fract() < 0.8).then_some(STAGE)
            } else {
                // It follows the car that is nearest.
                let near = self.cars.iter().map(|c| c.at).filter(|p| p.y > cat.at.y + 2.0).min_by(|p, q| (p.y).total_cmp(&q.y));
                near.filter(|_| (w.t * 0.11).fract() < 0.7)
            };
            cat.step(w, dt);
        }
        if a.snare && w.rng.chance(0.25) {
            let at = v3(if w.rng.chance(0.5) { -10.0 } else { 10.0 }, here + w.rng.range(10.0, 50.0), w.rng.range(24.0, 46.0));
            self.bits.sparks(&mut w.rng, at, 12, 3.0, GOLD);
        }
        self.bits.step(dt, w.t, -30.0);
    }

    fn draw(&mut self, w: &World, shot: &mut Shot) {
        let a = &w.audio;
        shot.eye = self.eye(w);
        shot.stage = w.library.stage(Set::Canyon);
        let show = self.mode == Mode::Show;
        let calm = 0.50 + 0.35 * w.level + 0.7 * self.surge;
        let react = [
            calm + 0.55 * w.kick * a.bass.max(0.3),
            calm + 0.7 * a.mid,
            0.6 + 0.4 * w.level,
            0.55 + 0.75 * a.bass + 0.4 * w.kick,
            0.75 + 0.35 * w.level,
            calm + 0.6 * a.high + 0.5 * w.snare,
            0.6 + 0.8 * w.snare,
            1.0,
        ];
        for g in 0..GROUPS {
            let k = react[g] * self.groups[g] * (1.0 + 0.6 * a.flash);
            let c = tint(LAMPS[g], k);
            shot.lamps[g] = [c[0], c[1], c[2], k];
        }
        shot.lamps[7] = [0.05, 0.065, 0.20, 1.0];
        shot.aux = [1.0; 16];
        for (i, a) in shot.aux.iter_mut().enumerate().skip(1) {
            *a = 0.45 + 1.0 * w.band(0.03 + 0.062 * i as f32) + 0.25 * w.key(i * 5);
        }
        shot.sky = Sky::Night;
        let power = self.groups.iter().take(6).sum::<f32>() / 6.0;
        let glow = 0.35 + 0.65 * power;
        let far = if show { 0.42 } else { 1.0 };
        shot.knobs[0] = [0.20 * glow * far, 0.05 * glow * far, 0.27 * glow * far, if show { 0.15 } else { 0.42 }];
        shot.knobs[1] = [0.010, 0.012, 0.045, 0.8];
        let cloud = tint(blend([0.13, 0.05, 0.20], tint(PINK, 0.35), 0.6 * a.bass), glow * far);
        shot.knobs[2] = [cloud[0], cloud[1], cloud[2], 0.8];
        shot.knobs[3] = [self.gain, 0.13 + 0.16 * w.level, self.front, 0.0];
        let fog = tint(blend([0.028, 0.026, 0.085], [0.075, 0.020, 0.100], 0.5 * w.level), glow);
        shot.fog = [fog[0], fog[1], fog[2], if show { 0.0042 } else { 0.0105 }];
        let street = tint(blend([0.115, 0.028, 0.055], [0.20, 0.030, 0.12], a.bass), (0.6 + 0.6 * w.kick * a.bass) * (0.25 + 0.75 * power));
        shot.haze = [street[0], street[1], street[2], 17.0];
        shot.ambient = Some([[street[0], street[1], street[2], 0.0], [0.035, 0.040, 0.110, 0.0]]);
        shot.rain = if show { 0.0 } else { 0.35 + 0.4 * w.heat };
        shot.look.exposure = 1.30 + 0.35 * self.surge;
        shot.look.split = 0.2 + 0.7 * a.flash + 0.5 * self.surge;
        shot.look.glitch = 0.4 * a.flash + 0.35 * (self.surge - 0.8).max(0.0);
        shot.look.bloom = 1.0 + 0.4 * self.surge;

        halos(shot, 0.8);
        // What is playing is on the largest screen of the city.
        if let Some(stage) = shot.stage.clone() {
            let screen = stage.mark("cover");
            let half = stage.mark("cover_half").x;
            let on = self.groups[4];
            let sleeve = prints::SLEEVES[(w.seed * 15.9) as usize % 16];
            shot.blocks.push(Block::new(Stuff::Cover, screen - v3(0.0, 0.3, 0.0), v3(half, 0.0, half), Quat::default()).glow([on * (1.15 + 0.35 * w.kick * a.bass); 3], 0.0).pic([110.0, 0.0, 0.0, 0.0]).color([sleeve[0], sleeve[1], sleeve[2]], sleeve[3]));
            shot.glows.push(Glow::new(Air::Halo, screen - v3(0.0, 4.0, 0.0), 44.0, tint(LAMPS[4], 0.05 * on)));
        }
        if show {
            Self::city(shot, w);
            self.lasers(shot, w);
            for (i, d) in self.swarm.iter().enumerate() {
                let near = (0.55 + 0.9 * w.band(hash(i as i32 * 3) * 0.9)) * (0.8 + 0.5 * w.kick);
                let c = d.color.map(|c| c * c);
                shot.glows.push(Glow::new(Air::Halo, d.at, 1.9, tint(c, 0.9 * near)));
                shot.glows.push(Glow::new(Air::Halo, d.at, 0.62, tint(blend(c, [1.0; 3], 0.45), 2.0 * near)));
            }
            shot.light(STAGE - v3(0.0, 30.0, 40.0), 150.0, tint(blend(PINK, CYAN, 0.5 + 0.5 * (w.t * 0.2).sin()), 200.0 * (0.4 + w.level)));
        }
        self.cars(shot, w);
        self.train(shot);
        self.whale(shot, w);
        for (from, to, k, seed) in &self.arcs {
            // A new way for the lightning, thirty times a second.
            let jump = (w.t * 30.0) as i32;
            let mut last = *from;
            for i in 1..=12 {
                let s = i as f32 / 12.0;
                let wild = 2.6 * (s * PI).sin();
                let n = |o: i32| hash(jump * 31 + i * 7 + o + *seed as i32) - 0.5;
                let p = from.lerp(*to, s) + v3(n(0), n(1), n(2)) * (wild * 2.0) + v3(0.0, 0.0, -1.5 * (s * PI).sin());
                shot.glows.push(Glow::line(Air::Beam, last, p, 0.30, tint([0.55, 0.80, 1.0], 4.0 * (1.0 - k))));
                shot.glows.push(Glow::line(Air::Halo, last, p, 1.9, tint([0.30, 0.45, 1.0], 0.55 * (1.0 - k))));
                last = p;
            }
            shot.light(from.lerp(*to, 0.5), 26.0, tint([0.5, 0.75, 1.0], 60.0 * (1.0 - k)));
        }
        self.bits.draw(shot);
        let here = shot.eye.at.y;
        for cat in self.cats.iter().filter(|c| here < c.at.y + 6.0) {
            let mut light = light_of(shot, if show { v3(0.0, 0.0, 60.0) } else { cat.at + v3(0.0, 0.2, 0.3) });
            // The light of what they look at stands around their fur.
            let sky = if show { blend(blend(PINK, CYAN, 0.5 + 0.5 * (w.t * 0.7).sin()), [1.0; 3], 0.25) } else { blend(PINK, CYAN, 0.4) };
            let k = if show { 0.55 + 0.9 * w.level + 0.8 * w.kick * a.bass } else { 0.55 + 0.6 * w.level };
            light[2] = blend(light[2], tint(sky, k), 0.8);
            cat.draw(w, shot, &light, 0.35);
        }
        if show {
            let top = Block::new(Stuff::Worn, ROOF + v3(0.0, 0.0, -0.45), v3(9.0, 0.20, 0.45), Quat::default());
            shot.blocks.push(top.color([0.16, 0.15, 0.20], 0.7).glow([0.0; 3], 0.0).seed(3.0));
        }
        rain(shot, w, shot.rain, [0.50, 0.42, 0.75], 0.10);
    }

    fn door(&self, _w: &World) -> Option<Door> {
        (self.mode != Mode::Show).then(|| Door { at: v3(0.0, 248.2, 52.0), face: v3(0.0, -1.0, 0.0), half: 15.4, water: None })
    }
}
