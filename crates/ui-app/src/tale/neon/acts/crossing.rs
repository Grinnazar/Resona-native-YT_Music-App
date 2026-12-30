//! The big crossing in the rain, seen from above. At first ninety people with lamps in their
//! umbrellas only want to get to the other side. Then the song gets hold of them, and the crossing
//! becomes a kaleidoscope. In the middle of it all sits the cat.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::weather::{blend, halos, hand, rain, tint, Bits, Color, CYAN, GOLD, ORANGE, PINK, VIOLET};
use super::Act;
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep, Spring};
use crate::tale::neon::film::{Air, Block, Glow, Shot, Sky, Stuff, GROUPS, RINGS};
use crate::tale::neon::folk::{facing, light_of, thing, Cat, Crowd, Passer};
use crate::tale::neon::model::{Set, Who};
use crate::tale::neon::space::{v3, Eye, Place, Quat, V3};
use crate::tale::neon::{prints, Door, World};
use crate::tale::script::Mood;
use crate::tale::Tick;

/// Rings of six, twelve, eighteen, twenty-four and thirty people around the cat.
const PEOPLE: usize = 90;
/// The way from one ring to the next.
const APART: f32 = 1.27;
const COLORS: [Color; 5] = [PINK, CYAN, ORANGE, VIOLET, [0.10, 1.0, 0.62]];
/// Each ring has its colour, in one of these orders.
const FANS: [[usize; 5]; 4] = [[0, 1, 0, 3, 1], [2, 0, 3, 1, 0], [1, 4, 1, 3, 0], [0, 2, 0, 3, 1]];

struct Walker {
    at: V3,
    way: V3,
    yaw: f32,
    /// Where in its step it is, as an angle.
    step: f32,
    corner: usize,
    goal: V3,
    note: usize,
    own: Color,
    color: Color,
    lamp: f32,
    lean: [f32; 2],
    open: Spring,
    spin: f32,
    fast: f32,
    /// Some are taller; so their umbrellas pass each other.
    tall: f32,
    ring: usize,
    /// Where on its ring, from 0 to 1.
    on: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Figure {
    Rings,
    Flower,
    Spiral,
    Star,
}

pub struct Crossing {
    people: Vec<Walker>,
    cat: Option<Cat>,
    /// How much the song has hold of them.
    dance: f32,
    figure: Figure,
    before: Figure,
    change: f32,
    turned: f32,
    /// Light that runs outwards from the middle: how far, and how strong.
    waves: Vec<(f32, f32)>,
    fan: usize,
    side: f32,
    bits: Bits,
    rings: [[f32; 4]; RINGS],
    next: usize,
    age: f32,
    since: f32,
    zoom: f32,
    roll: f32,
    up: f32,
    from: f32,
    to: f32,
}

fn corner(i: usize) -> V3 {
    let (sx, sy) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i % 4];
    v3(sx, sy, 0.0)
}

impl Crossing {
    pub fn new(w: &mut World, t: &Tick) -> Self {
        let mut people = Vec::with_capacity(PEOPLE);
        for ring in 0..5 {
            let n = 6 * (ring + 1);
            for i in 0..n {
                let c = w.rng.below(4);
                let mut me = Walker {
                    at: V3::default(),
                    way: V3::default(),
                    yaw: 0.0,
                    step: w.rng.range(0.0, TAU),
                    corner: c,
                    goal: V3::default(),
                    note: w.rng.below(12),
                    own: COLORS[w.rng.below(5)],
                    color: [0.0; 3],
                    lamp: 0.2,
                    lean: [0.0; 2],
                    open: Spring { x: 1.0, v: 0.0 },
                    spin: w.rng.range(0.0, TAU),
                    fast: w.rng.range(1.25, 1.75),
                    tall: 0.16 * w.rng.signed(),
                    ring,
                    on: i as f32 / n as f32,
                };
                me.color = me.own;
                // They wait at the corner, some are already on their way.
                let at = corner(c);
                let (a, b) = (w.rng.range(7.5, 11.6), w.rng.range(7.5, 11.6));
                me.at = v3(at.x * a, at.y * b, 0.0);
                me.goal = me.at;
                me.yaw = facing(-me.at);
                people.push(me);
            }
        }
        let long = t.chapter().len();
        // The dance is around the biggest moment, or in the middle.
        let peak = t.to_peak() + t.since();
        let (from, to) = if peak > 6.0 && peak < long - 3.0 { ((peak - 7.0).max(3.5), (peak + 9.0).min(long - 2.0)) } else if t.chapter().mood == Mood::Wild { (0.22 * long, long - 1.5) } else { (0.36 * long, 0.88 * long) };
        let side = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        Self {
            people,
            cat: Cat::new(w, "walk", v3(-5.9 * side, -6.4, 0.0), facing(v3(5.9 * side, 6.4, 0.0))),
            dance: 0.0,
            figure: Figure::Rings,
            before: Figure::Rings,
            change: 1.0,
            turned: w.rng.range(0.0, TAU),
            waves: Vec::new(),
            fan: w.rng.below(FANS.len()),
            side,
            bits: Bits::default(),
            rings: [[0.0; 4]; RINGS],
            next: 0,
            age: 0.0,
            since: 0.0,
            zoom: 0.0,
            roll: 0.0,
            up: 0.0,
            from,
            to,
        }
    }

    /// Where somebody belongs in a figure of the dance.
    fn spot(&self, f: Figure, p: &Walker) -> V3 {
        let way = if p.ring.is_multiple_of(2) { 1.0 } else { -1.0 };
        let r = 1.55 + APART * p.ring as f32;
        let (a, r) = match f {
            Figure::Rings => (p.on * TAU + self.turned * way * 2.2 / (1.0 + 0.45 * p.ring as f32), r),
            Figure::Flower => {
                let a = p.on * TAU + self.turned * 0.5;
                (a, r * (0.98 + 0.24 * ((a - self.turned * 0.9) * 6.0).cos() * (p.ring as f32 / 4.0)))
            }
            Figure::Spiral => {
                // Six arms.
                let n = 6 * (p.ring + 1);
                let i = (p.on * n as f32).round() as usize;
                let (arm, along) = (i % 6, i / 6 + p.ring * (p.ring + 1) / 2);
                let k = along as f32 / 14.0;
                (arm as f32 / 6.0 * TAU + k * 2.5 + self.turned, 1.5 + 5.9 * k)
            }
            Figure::Star => {
                // Rings with six corners: together they are a honeycomb.
                let a = p.on * 6.0;
                let (n, k) = (a.floor(), a.fract());
                let c = |i: f32| v3((i * PI / 3.0).cos(), (i * PI / 3.0).sin(), 0.0);
                let q = c(n).lerp(c(n + 1.0), k) * r;
                (q.y.atan2(q.x) + self.turned * 0.55, q.len())
            }
        };
        v3(a.cos() * r, a.sin() * r, 0.0)
    }

    fn color(&self, p: &Walker) -> Color {
        let fan = FANS[self.fan % FANS.len()];
        match self.figure {
            Figure::Spiral => COLORS[fan[((p.on * 6.0 * (p.ring + 1) as f32).round() as usize) % 6 % 2]],
            _ => COLORS[fan[p.ring]],
        }
    }

    fn eye(&self, w: &World) -> Eye {
        let tall = (1.6 / w.aspect.max(0.45)).clamp(0.95, 2.4);
        let s = self.side;
        let slow = self.age * 0.035;
        // Among the houses first, then high above.
        let low = Eye {
            at: v3(s * (3.2 - 3.0 * slow), -12.8 + 1.2 * slow, 5.2 + 2.2 * smoothstep(0.0, 9.0, self.age)),
            look: v3(-s * 0.6, 0.8, 1.35),
            roll: 0.02 * s,
            open: 0.98,
        };
        let high = Eye { at: v3(0.0, -0.35, lerp(5.4, 15.4, self.zoom) * tall), look: v3(0.0, 0.0, 0.5), roll: self.roll, open: 0.96 };
        let mut e = low.mix(&high, smoothstep(0.0, 1.0, self.up));
        let h = hand(w.t, w.seed, 0.05);
        e.at += h;
        e.look += h * 0.6;
        e.open *= 1.0 - 0.018 * w.kick;
        e
    }

    fn ring(&mut self, at: V3, high: f32) {
        self.rings[self.next % RINGS] = [at.x, at.y, 0.03, high];
        self.next += 1;
    }
}

impl Act for Crossing {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, w.audio);
        self.age += dt;
        self.since += dt;
        let at = t.since();
        let on = at > self.from && at < self.to;
        ease(&mut self.dance, f32::from(u8::from(on)), if on { 1.1 } else { 0.7 }, dt);
        let rise = f32::from(u8::from(at > self.from - 1.2 && at < self.to + 6.0));
        self.up += (rise - self.up).clamp(-dt / 3.0, dt / 3.4);
        ease(&mut self.zoom, if on { smoothstep(-0.5, 7.5, at - self.from) } else { 0.25 }, 1.4, dt);
        let way = self.side * (0.035 + 0.09 * w.level * self.dance);
        self.roll += way * dt;
        self.turned += dt * self.side * (0.10 + 0.24 * w.level + 0.55 * w.kick * a.bass.max(0.3));
        // Another figure on a drop, or when this one has been there for long enough.
        self.change = (self.change + dt / 1.6).min(1.0);
        if self.dance > 0.5 && (a.drop > 0.0 && self.since > 2.0 || a.beat && self.since > 7.0) {
            self.before = self.figure;
            let all = [Figure::Rings, Figure::Flower, Figure::Spiral, Figure::Star];
            let i = all.iter().position(|f| *f == self.figure).unwrap_or(0);
            self.figure = all[(i + 1 + w.rng.below(3)) % 4];
            self.fan += 1 + w.rng.below(2);
            self.change = 0.0;
            self.since = 0.0;
            for p in &mut self.people {
                p.open.v -= 7.0;
            }
            self.waves.push((0.0, 1.4));
        }
        if a.kick {
            self.waves.push((0.0, 0.5 + 0.7 * a.bass));
            self.ring(v3(0.0, 0.0, 0.0), 0.03 + 0.03 * a.bass);
        }
        for v in &mut self.waves {
            v.0 += dt * 11.0;
            v.1 *= (-dt * 1.1).exp();
        }
        self.waves.retain(|v| v.0 < 14.0);
        for r in &mut self.rings {
            r[2] += 2.4 * dt;
            r[3] *= (-dt * 0.9).exp();
        }

        let goals: Vec<V3> = self
            .people
            .iter()
            .map(|p| {
                let now = self.spot(self.figure, p);
                if self.change < 1.0 { self.spot(self.before, p).lerp(now, smoothstep(0.0, 1.0, self.change)) } else { now }
            })
            .collect();
        let paints: Vec<Color> = self.people.iter().map(|p| self.color(p)).collect();
        let green = self.age > 1.3;
        let places: Vec<V3> = self.people.iter().map(|p| p.at).collect();
        let cat = self.cat.as_ref().map(|c| c.at);
        let odd = (self.age * 2.0) as usize % 2;
        for (i, p) in self.people.iter_mut().enumerate() {
            let to = p.goal - p.at;
            if self.dance < 0.3 && green && to.len() < 0.5 {
                // To another corner, and there wait for a moment.
                if w.rng.rate(0.9, dt) || self.age < 3.0 {
                    p.corner = (p.corner + 1 + w.rng.below(3)) % 4;
                    let c = corner(p.corner);
                    p.goal = v3(c.x * w.rng.range(7.8, 12.0), c.y * w.rng.range(7.8, 12.0), 0.0);
                }
            }
            let pace = p.fast * (0.75 + 0.5 * w.level);
            let walk = if to.len() > 0.35 { to.unit() * pace } else { to };
            // In the dance everybody follows a point that moves.
            let glide = (goals[i] - p.at) * 3.6;
            let glide = if glide.len() > 4.4 { glide.unit() * 4.4 } else { glide };
            let mut want = walk.lerp(glide, self.dance);
            // Nobody runs into somebody else or steps on the cat.
            let room = lerp(1.22, 0.62, self.dance);
            let mut push = V3::default();
            for q in &places {
                let d = p.at - *q;
                let l2 = d.x * d.x + d.y * d.y;
                if l2 > 1e-6 && l2 < room * room {
                    let l = l2.sqrt();
                    push += d * ((room - l) / l);
                }
            }
            if let Some(c) = cat {
                let d = v3(p.at.x - c.x, p.at.y - c.y, 0.0);
                let l = d.len().max(0.05);
                if l < 1.25 {
                    push += d * ((1.25 - l) / l * 1.5);
                }
            }
            want += push * 2.6;
            let k = (dt * lerp(5.0, 8.0, self.dance)).min(1.0);
            p.way += (want - p.way) * k;
            p.at += p.way * dt;
            let speed = p.way.len();
            if speed > 0.12 {
                let goal = facing(p.way);
                let d = (goal - p.yaw + PI).rem_euclid(TAU) - PI;
                p.yaw += d * (dt * 6.0).min(1.0);
            }
            p.step += dt * speed.max(0.02) * Crowd::PACE;
            // Umbrellas lean into the wind of walking.
            ease(&mut p.lean[0], p.way.x * 0.10, 0.25, dt);
            ease(&mut p.lean[1], p.way.y * 0.10, 0.25, dt);
            p.spin += dt * (0.15 + self.dance * (0.5 + 3.4 * w.snare)) * if p.ring.is_multiple_of(2) { 1.0 } else { -1.0 };
            if a.snare && self.dance > 0.5 && p.ring % 2 == odd {
                p.open.v -= 4.2;
            }
            p.open.step(1.0, 1.7, 0.42, dt);
            let r = v3(p.at.x, p.at.y, 0.0).len();
            let wave: f32 = self.waves.iter().map(|v| v.1 * (-((r - v.0) / 0.9).powi(2)).exp()).sum();
            let own = 0.16 + 0.22 * w.level + 0.85 * w.key(p.note);
            let all = 0.20 + 0.75 * w.band(0.04 + 0.2 * p.ring as f32) + 1.1 * wave.min(1.6);
            let goal = lerp(own + 0.35 * wave, all, self.dance);
            let tau = if goal > p.lamp { 0.03 } else { 0.22 };
            ease(&mut p.lamp, goal, tau, dt);
            // New colours run from the middle to the edge.
            if self.dance < 0.35 || self.since > 0.13 * p.ring as f32 {
                let goal = if self.dance < 0.35 { p.own } else { paints[i] };
                for (c, g) in p.color.iter_mut().zip(goal) {
                    ease(c, g, 0.11, dt);
                }
            }
        }
        if let Some(cat) = &mut self.cat {
            // It crosses with everybody else, but only to the middle.
            if cat.actor.is("walk") {
                let to = v3(-cat.at.x, -cat.at.y, 0.0);
                let left = to.len();
                let need = left / (self.from - at).max(0.4);
                let fast = cat.actor.speed().max(0.3) * (need / cat.actor.speed().max(0.3)).clamp(1.0, 3.2);
                if left > 0.10 && green {
                    cat.at += to.unit() * (fast * dt).min(left);
                    cat.actor.step(dt * (fast / cat.actor.speed().max(0.3) - 1.0));
                } else if left <= 0.10 {
                    cat.actor.play("sit", 0.35);
                    cat.yaw = 0.0;
                }
            }
            cat.target = Some(v3(0.0, -2.2, 5.0));
            cat.step(w, dt);
        }
        if w.rng.rate(5.0, dt) {
            let at = v3(w.rng.range(-8.0, 8.0), w.rng.range(-8.0, 8.0), 0.1);
            self.bits.steam(&mut w.rng, at, 0.9, tint([0.35, 0.25, 0.55], 0.04 + 0.05 * w.level));
        }
        self.bits.step(dt, w.t, 0.0);
    }

    fn draw(&mut self, w: &World, shot: &mut Shot) {
        let a = &w.audio;
        shot.eye = self.eye(w);
        shot.stage = w.library.stage(Set::Crossing);
        let calm = 0.50 + 0.35 * w.level;
        let dark = 1.0 - 0.45 * self.dance;
        let react = [
            (calm + 0.6 * w.kick * a.bass.max(0.3)) * dark,
            (calm + 0.6 * a.mid) * dark,
            0.10 + 0.55 * w.level + 0.35 * self.dance,
            0.08 + 0.5 * w.level + 0.8 * self.dance * w.kick,
            0.75 * dark,
            (calm + 0.5 * a.high + 0.4 * w.snare) * dark,
            0.70 * dark,
            1.0,
        ];
        let fan = FANS[self.fan % FANS.len()];
        let colors: [Color; GROUPS] = [PINK, CYAN, blend([0.62, 0.84, 1.0], COLORS[fan[1]], 0.7 * self.dance), blend([1.0, 0.5, 0.8], COLORS[fan[0]], 0.7 * self.dance), [1.0, 0.74, 0.44], blend(VIOLET, ORANGE, 0.5), [1.0, 0.66, 0.40], [0.12, 0.14, 0.42]];
        for g in 0..GROUPS {
            let c = tint(colors[g], react[g] * (1.0 + 0.5 * a.flash));
            shot.lamps[g] = [c[0], c[1], c[2], react[g]];
        }
        shot.lamps[7] = [0.045, 0.052, 0.16, 1.0];
        shot.aux = [1.0; 16];
        // The stripes on the road are an equaliser.
        for (i, a) in shot.aux[1..14].iter_mut().enumerate() {
            *a = 0.10 + 1.75 * w.band(i as f32 / 13.0).powi(2) + 0.2 * w.kick;
        }
        shot.sky = Sky::Night;
        shot.knobs[0] = [0.13, 0.04, 0.19, 0.30];
        shot.knobs[1] = [0.010, 0.013, 0.048, 0.8];
        shot.knobs[2] = [0.09, 0.035, 0.15, 0.6];
        shot.knobs[3] = [0.9, 0.18 + 0.14 * w.level, 999.0, 0.0];
        let fog = blend([0.022, 0.018, 0.055], [0.055, 0.017, 0.075], 0.5 * w.level);
        shot.fog = [fog[0], fog[1], fog[2], 0.0075];
        shot.mirror = Some(0.0);
        shot.wet = 1.0;
        shot.rain = 0.55 + 0.35 * w.heat;
        shot.rings = self.rings;
        shot.look.exposure = 1.25 + 0.2 * a.flash;
        shot.look.split = 0.2 + 0.7 * a.flash;
        halos(shot, 0.6);
        if let Some(stage) = shot.stage.clone() {
            let (at, half) = (stage.mark("cover"), stage.mark("cover_half").x);
            let sleeve = prints::SLEEVES[(w.seed * 15.9) as usize % 16];
            shot.blocks.push(Block::new(Stuff::Cover, at, v3(half, 0.0, half), Quat::default()).glow([react[0] * 1.5; 3], 0.0).pic([70.0, 0.0, 0.0, 0.0]).color([sleeve[0], sleeve[1], sleeve[2]], sleeve[3]));
            for (i, m) in stage.marks("car").enumerate() {
                let q = Quat::yaw(m.z * FRAC_PI_2);
                let place = Place::new(v3(m.x, m.y, 0.16 + 0.03 * noise1(w.t * 0.8 + i as f32 * 9.0) + 0.05 * w.kick * a.bass), q, 1.0);
                let color = [CYAN, PINK, ORANGE, VIOLET][i % 4];
                let light = light_of(shot, place.point(V3::default()));
                thing(shot, w, [Who::Car, Who::Cab, Who::Van][i % 3], place, [6.0, 1.0, 0.0, 0.0], [color[0], color[1], color[2], 1.0 + 1.2 * w.kick * a.bass], &light);
                for x in [-0.62, 0.62] {
                    let front = place.point(v3(x, -2.25, 0.58));
                    shot.glows.push(Glow::new(Air::Halo, front, 0.55, tint([1.0, 0.93, 0.78], 0.7)));
                    shot.glows.push(Glow::line(Air::Cone, front, place.point(v3(x * 1.4, -8.0, 0.0)), 1.2, tint([1.0, 0.93, 0.78], 0.08)));
                    shot.glows.push(Glow::new(Air::Halo, place.point(v3(x, 2.25, 0.72)), 0.4, tint([1.0, 0.07, 0.10], 0.5)));
                }
            }
        }
        // Lamps that turn with the dance.
        for i in 0..6 {
            let k = i as f32 / 6.0 * TAU + self.turned * 0.5;
            let r = lerp(5.0, 3.9, self.dance);
            let c = blend(COLORS[i % 4], COLORS[fan[i % 5]], self.dance);
            shot.light(v3(k.cos() * r, k.sin() * r, 1.5), 5.2, tint(c, 0.7 + 1.1 * w.level + 1.6 * w.kick * self.dance));
        }
        if let Some(crowd) = Crowd::new(&w.library) {
            let pulse = self.waves.last().map_or([2.0, 0.0], |v| [v.0 * 0.32, 0.55 * v.1]);
            let ring = [pulse[0].fract().max(pulse[0].min(2.0) - 1.0), pulse[1]];
            for p in &self.people {
                let who = Passer { at: p.at, yaw: p.yaw, step: p.step, speed: p.way.len(), lean: p.lean, open: p.open.x, spin: p.spin, tall: p.tall, color: p.color, lamp: p.lamp, ring };
                crowd.draw(shot, &who);
            }
        }
        if let Some(cat) = &self.cat {
            let mut light = light_of(shot, cat.at + v3(0.0, 0.0, 0.3));
            let c = blend(COLORS[fan[0]], [1.0; 3], 0.4);
            for l in light.iter_mut().take(5) {
                *l = blend(*l, tint(c, 0.5 + 0.7 * w.kick), 0.5 * self.dance + 0.2);
            }
            cat.draw(w, shot, &light, 0.4);
            // Its place: a ring of light that beats.
            let k = self.dance;
            shot.glows.push(Glow::new(Air::Wave, cat.at + v3(0.0, 0.0, 0.02), 0.62 + 0.16 * w.kick, tint(GOLD, k * (0.8 + 1.4 * w.kick))).extra([0.05, 0.0, 0.0, 0.0]));
            for v in &self.waves {
                shot.glows.push(Glow::new(Air::Wave, v3(0.0, 0.0, 0.03), v.0.max(0.05), tint(COLORS[fan[1]], 0.35 * v.1 * k)).extra([0.35 / v.0.max(1.0), 0.0, 0.0, 0.0]));
            }
        }
        self.bits.draw(shot);
        rain(shot, w, shot.rain, [0.62, 0.55, 0.90], 0.06 + 0.02 * hash(w.t as i32));
    }

    fn door(&self, _w: &World) -> Option<Door> {
        // Into the umbrella that is nearest to the middle.
        let p = self.people.iter().min_by(|a, b| a.at.len().total_cmp(&b.at.len()))?;
        Some(Door { at: p.at + v3(0.0, 0.0, 2.2), face: v3(0.0, -0.05, 1.0), half: 0.6, water: Some(p.color) })
    }
}
