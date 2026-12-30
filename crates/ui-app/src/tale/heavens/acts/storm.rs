//! Star storm. Meteors break the hills on every beat, lightning walks over the crests, and a dragon
//! made of fire weaves through the clouds. The lantern holds a dome of light over the wanderer. At
//! the peak the dragon comes down, sees the star, and flies up into the sky with the storm.

use egui::{vec2, Vec2};

use super::Act;
use crate::progress_bar::scene::rng::{ease, hash, lerp, mix_rgb, smoothstep, Rng};
use crate::tale::heavens::beasts::{self, Fish, Swimmer};
use crate::tale::heavens::dust::{Kind as Dusty, Mote};
use crate::tale::heavens::guests::{Bolt, Meteor};
use crate::tale::heavens::hills::{self, Hills, Tone, Whirl};
use crate::tale::heavens::party::Party;
use crate::tale::heavens::pen::{Pen, Tint};
use crate::tale::heavens::press::Plate;
use crate::tale::heavens::spirits::{self, Spirit};
use crate::tale::heavens::walker::Pose;
use crate::tale::heavens::World;
use crate::tale::Tick;

const STAGE: usize = 3;
const GOLD: [f32; 3] = [1.0, 0.84, 0.52];
const FIRE: [f32; 3] = [1.0, 0.52, 0.20];

#[derive(Clone, Copy, PartialEq)]
enum Beast {
    Wild,
    /// Dives at the star.
    Comes,
    /// Circles around the light, seconds since.
    Tame(f32),
}

pub struct Storm {
    land: Hills,
    tones: [Tone; 2],
    us: Party,
    side: f32,
    row: f32,
    flow: f32,
    rocks: Vec<Meteor>,
    bolts: Vec<Bolt>,
    dragon: Swimmer,
    beast: Beast,
    goal: Vec2,
    breath: f32,
    /// The dome flares up when something hits it.
    dome: f32,
    flash: f32,
    /// 0 = storm, 1 = the sky is clear again.
    calm: f32,
    drift: f32,
    next: usize,
}

impl Storm {
    pub fn new(w: &mut World, _: &Tick) -> Self {
        let mut rng = Rng::new(w.rng.unit(), 0x5702);
        let tones = if rng.chance(0.6) { [hills::EMBER, hills::VERMILION] } else { [Tone { heaven: [0.4, 0.3, 0.3], ..hills::MIDNIGHT }, hills::MIDNIGHT] };
        let mut land = Hills::new(&mut rng, w.w, tones[0], 5, 385.0, 905.0);
        land.plant(&mut rng, 0.7, if tones[0].share > 0.6 { 0.85 } else { 0.35 });
        for _ in 0..4 {
            land.whirls.push(Whirl::default());
        }
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let row = land.hills[STAGE].low * 1.35;
        let x = w.w * 0.5 - side * w.w * 0.20;
        let at = vec2(x, land.crest(STAGE, x) + row - land.hills[STAGE].low);
        let us = Party::new(w, at, 1.35, side);
        let mut dragon = Swimmer::new(Fish::Dragon, beasts::FLAME, vec2(w.w * 0.5 + side * w.w * 0.75, 240.0), 1.35, if side > 0.0 { 3.0 } else { 0.1 });
        dragon.speed = 330.0;
        w.dust.motes.clear();
        w.dust.floor = 0.0;
        Self { land, tones, us, side, row, flow: 0.0, rocks: Vec::new(), bolts: Vec::new(), dragon, beast: Beast::Wild, goal: vec2(w.w * 0.4, 200.0), breath: 0.0, dome: 0.0, flash: 0.0, calm: 0.0, drift: rng.unit() * 40.0, next: 0 }
    }

    /// Middle and radius of the dome.
    fn dome(&self) -> (Vec2, f32) {
        (self.us.who.at - vec2(0.0, 60.0), 168.0)
    }
}

impl Act for Storm {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.land.step(dt);
        self.drift += dt * (0.5 + 0.8 * w.level) * self.side;
        let tame = matches!(self.beast, Beast::Tame(_));
        ease(&mut self.calm, f32::from(u8::from(tame)), 2.6, dt);
        self.land.tone = self.tones[0].mix(&self.tones[1], self.calm);
        ease(&mut self.flash, 0.0, 0.16, dt);
        ease(&mut self.dome, 0.0, 0.5, dt);
        self.land.lit = 0.35 + 1.4 * self.flash;

        // Running against the storm, stopping when the dragon comes.
        let coming = self.beast == Beast::Comes || matches!(self.beast, Beast::Tame(s) if s < 5.0);
        let speed = if coming { 0.0 } else { lerp(150.0 + 95.0 * w.level, 80.0, self.calm) };
        ease(&mut self.flow, self.side * speed, 0.7, dt);
        self.land.aside += self.flow / self.row * dt;
        let (land, row) = (&self.land, self.row);
        let ground = |x: f32| vec2(x, land.crest(STAGE, x) + row - land.hills[STAGE].low);
        self.us.who.gaze = (self.beast != Beast::Wild).then(|| self.dragon.head());
        self.us.who.pose = if coming { Pose::Lift } else { Pose::Up };
        self.us.who.wind = -self.side * lerp(260.0, 40.0, self.calm);
        self.us.step(w, dt, self.side * speed, self.flow, ground);

        // Meteors: each picks a place on some hill and falls towards it.
        if (t.audio.beat || t.audio.kick && w.rng.chance(0.5)) && self.rocks.len() < 9 && !tame {
            let hill = 1 + w.rng.below(3);
            let x = w.rng.unit() * w.w;
            let ground = self.land.crest(hill, x) + self.land.hills[hill].low * 0.30;
            let far = self.land.hills[hill].low / self.row;
            let v = vec2(-self.side * w.rng.range(300.0, 620.0), w.rng.range(560.0, 860.0)) * lerp(0.55, 1.0, far);
            let fly = (ground + 80.0) / v.y;
            self.rocks.push(Meteor { p: vec2(x, ground) - v * fly, v, r: lerp(2.0, 6.5, far) * w.rng.range(0.8, 1.3), floor: ground, hill, color: mix_rgb(GOLD, FIRE, w.rng.unit()) });
        }
        let (mid, wide) = self.dome();
        let mut hits = Vec::new();
        self.rocks.retain_mut(|r| {
            r.v.y += 120.0 * dt;
            r.p += r.v * dt;
            let d = r.p - mid;
            if r.hill == STAGE && d.length() < wide && r.v.dot(d) < 0.0 {
                // Bounces off the light.
                let n = d.normalized();
                r.v = (r.v - n * 2.0 * r.v.dot(n)) * 0.8;
                r.p = mid + n * wide;
                hits.push((r.p, None, r.r));
                r.hill = 9;
            }
            if r.hill < 9 && r.p.y >= r.floor {
                hits.push((r.p, Some(r.hill), r.r));
                return false;
            }
            r.p.y < 1100.0 && r.p.y > -400.0
        });
        for (p, hill, size) in hits {
            let k = size / 6.0;
            w.dust.burst(&mut w.rng, p, (34.0 * k) as usize + 8, 420.0 * (0.5 + 0.5 * k), GOLD);
            w.dust.wave(p, 420.0 * (0.5 + 0.5 * k), 0.9, GOLD, if hill.is_some() { 0.24 } else { 0.0 });
            self.flash = self.flash.max(0.30 * k);
            let Some(hill) = hill else {
                self.dome = 1.0;
                continue;
            };
            let (x, r) = self.land.ground(hill, p);
            self.land.shake(x, r, 0.9 * k + 0.35);
            let z = self.land.depth(r);
            self.land.whirls[self.next % 4] = Whirl { hill, x, z, size: 0.05, spin: w.rng.unit() * 6.0 };
            self.next += 1;
            let ink = self.land.tone.ink[0];
            for _ in 0..(40.0 * k) as usize {
                let v = Vec2::angled(-w.rng.range(0.4, 2.74)) * w.rng.range(80.0, 460.0) * (0.4 + 0.6 * k);
                w.dust.add(Mote { kind: Dusty::Grain, p, v, r: w.rng.range(0.8, 3.2) * (0.5 + 0.5 * k), age: 0.0, life: w.rng.range(0.9, 2.2), color: ink, turn: 0.0, front: hill >= STAGE });
            }
        }
        for q in &mut self.land.whirls {
            if q.size > 0.0 {
                q.size += (1.15 - q.size) * dt * 1.6;
                q.spin += dt * 0.2;
            }
        }

        // Lightning.
        if (t.audio.snare || t.audio.drop > 0.0) && self.bolts.len() < 3 && !tame {
            let hill = 1 + w.rng.below(2);
            let x = w.w * w.rng.range(0.04, 0.96);
            let to = vec2(x, self.land.crest(hill, x) + 6.0);
            let from = vec2(x + w.rng.signed() * 190.0, 60.0);
            self.bolts.push(Bolt::new(&mut w.rng, from, to));
            self.flash = 1.0;
            w.dust.burst(&mut w.rng, to, 16, 220.0, [0.9, 0.95, 1.0]);
        }
        self.bolts.iter_mut().for_each(|b| b.age += dt);
        self.bolts.retain(|b| b.age < 0.6);

        self.fly(w, t);
        w.dust.wind = vec2(-self.side * lerp(240.0, 30.0, self.calm), 0.0);
        w.dust.whirl = lerp(150.0, 50.0, self.calm);
        let ash = mix_rgb(self.land.tone.haze, self.land.tone.light, 0.4);
        w.dust.weather(&mut w.rng, Dusty::Leaf, w.w, lerp(9.0, 2.0, self.calm), dt, ash);
        if tame && w.rng.rate(24.0, dt) {
            let p = vec2(w.rng.unit() * w.w, w.rng.range(-20.0, 420.0));
            w.dust.star(&mut w.rng, p, vec2(0.0, 26.0), GOLD);
        }
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        self.land.sky(pen, w);
        if self.flash > 0.03 {
            pen.glow(vec2(w.w * 0.5, 120.0), w.w * 0.75, Tint([0.85, 0.80, 1.0], 0.30 * self.flash));
        }
        spirits::signs(pen, w, self.land.tone.light, 0.25 + 0.65 * self.calm);
        let up = matches!(self.beast, Beast::Tame(s) if s > 3.6);
        if up {
            self.dragon.draw(pen, w);
        }
        self.clouds(pen, w, 0);
        self.bolts.iter().for_each(|b| b.draw(pen, [0.93, 0.95, 1.0]));
        self.rocks.iter().filter(|r| r.hill == 1).for_each(|r| r.draw(pen, w));
        let Self { land, us, rocks, .. } = self;
        land.draw(pen, w, |pen, i| {
            rocks.iter().filter(|r| r.hill == i + 1 && i > 0).for_each(|r| r.draw(pen, w));
            if i == STAGE {
                w.dust.draw(pen, w, false);
                us.draw(pen, w);
            }
        });
        self.rocks.iter().filter(|r| r.hill >= 4).for_each(|r| r.draw(pen, w));
        self.shield(pen, w);
        if !up {
            self.dragon.draw(pen, w);
        }
        self.clouds(pen, w, 1);
        w.dust.draw(pen, w, true);
    }

    fn middle(&self, _: &World) -> Vec2 {
        self.dragon.head()
    }
}

impl Storm {
    fn fly(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        let lamp = self.us.who.lamp();
        let head = self.dragon.head();
        let off = (self.goal - head).length();
        match &mut self.beast {
            Beast::Wild => {
                if off < 150.0 || w.rng.rate(0.25, dt) {
                    // Always across the whole sky, high and low in turn.
                    let right = head.x < w.w * 0.5;
                    let x = if right { w.rng.range(0.62, 1.02) } else { w.rng.range(-0.02, 0.38) };
                    self.goal = vec2(w.w * x, w.rng.range(90.0, 470.0));
                }
                self.dragon.steer(self.goal, 1.9, dt);
                ease(&mut self.dragon.speed, 300.0 + 240.0 * w.level, 0.5, dt);
                if t.audio.kick {
                    self.breath = 0.45;
                }
                if t.to_peak() < 1.2 {
                    self.beast = Beast::Comes;
                }
            }
            Beast::Comes => {
                self.goal = lamp + vec2(self.side * 60.0, -40.0);
                self.dragon.steer(self.goal, 3.4, dt);
                ease(&mut self.dragon.speed, 560.0, 0.4, dt);
                if (head - lamp).length() < 190.0 {
                    self.beast = Beast::Tame(0.0);
                    self.dome = 1.6;
                    self.flash = 1.0;
                    self.breath = 0.0;
                    let (x, r) = self.land.ground(STAGE, self.us.who.at);
                    self.land.shake(x, r, 1.7);
                    w.dust.burst(&mut w.rng, lamp, 120, 620.0, GOLD);
                    w.dust.ring(lamp, 900.0, 1.8, GOLD);
                }
            }
            Beast::Tame(s) => {
                *s += dt;
                // Around the light, higher with every turn, then away.
                let a = *s * 2.3 * self.side + 0.6;
                let k = smoothstep(2.4, 7.0, *s);
                let mid = lamp + (vec2(w.w * 0.5 + self.side * w.w * 0.18, 172.0) - lamp) * k;
                self.goal = mid + vec2(a.cos() * 245.0, a.sin() * 150.0) * lerp(1.0, 0.75, k);
                self.dragon.steer(self.goal, 3.6, dt);
                ease(&mut self.dragon.speed, 360.0 + 90.0 * w.level, 0.8, dt);
                self.dragon.s = lerp(1.35, 0.62, smoothstep(3.4, 9.0, *s));
                if *s > 7.0 || t.left() < 3.2 {
                    w.meet(Spirit::Dragon);
                }
            }
        }
        self.breath = (self.breath - dt).max(0.0);
        ease(&mut self.dragon.gape, if self.breath > 0.0 { 1.0 } else { 0.0 }, 0.06, dt);
        self.dragon.step(w, dt);
        if self.breath > 0.0 {
            let d = Vec2::angled(self.dragon.angle);
            for _ in 0..4 {
                let v = (d + vec2(w.rng.signed(), w.rng.signed()) * 0.22) * w.rng.range(380.0, 760.0) + d * self.dragon.speed * 0.5;
                let kind = if w.rng.chance(0.25) { Dusty::Smoke } else { Dusty::Spark };
                let r = if kind == Dusty::Smoke { w.rng.range(5.0, 11.0) } else { w.rng.range(1.2, 3.4) };
                w.dust.add(Mote { kind, p: self.dragon.head() + d * 34.0 * self.dragon.s, v, r, age: 0.0, life: w.rng.range(0.3, 0.9), color: mix_rgb(FIRE, GOLD, w.rng.unit()), turn: 0.0, front: true });
            }
        }
        if w.rng.rate(22.0, dt) {
            let p = self.dragon.p[w.rng.below(self.dragon.p.len())];
            w.dust.star(&mut w.rng, p, vec2(0.0, 12.0), FIRE);
        }
    }

    /// The light that nothing gets through: a net of fine lines that rings when it is hit.
    fn shield(&self, pen: &mut Pen, w: &World) {
        let (mid, r) = self.dome();
        let k = (0.30 + 0.25 * w.audio.pulse) * (1.0 - self.calm) + self.dome;
        if k < 0.02 {
            return;
        }
        let r = r * (1.0 + 0.03 * self.dome * (w.t * 38.0).sin());
        let c = mix_rgb(GOLD, [1.0; 3], 0.4 * self.dome.min(1.0));
        pen.halo(mid, r, 1.0, 1.1 + 1.6 * self.dome, Tint(c, 0.8 * k.min(1.2)));
        for i in 1..5 {
            // Meridians that turn with time.
            let a = (i as f32 * 0.7 + w.t * 0.5).rem_euclid(std::f32::consts::PI);
            let wide = a.cos().abs().max(0.05);
            let line: Vec<Vec2> = (0..=16).map(|j| { let q = j as f32 / 16.0 * std::f32::consts::PI; mid + vec2(q.sin() * wide * a.cos().signum(), -q.cos()) * r }).collect();
            for p in line.windows(2) {
                pen.beam(p[0], 0.7, p[1], 0.7, Tint(c, 0.42 * k.min(1.4)));
            }
        }
        pen.glow(mid, r * 1.5, Tint(GOLD, 0.16 * k.min(1.5)));
    }

    /// Two layers of heavy clouds; lightning shines through them.
    fn clouds(&self, pen: &mut Pen, w: &World, layer: i32) {
        let t = &self.land.tone;
        let gone = self.calm * 330.0;
        for i in 0..11 {
            let n = i * 2 + layer;
            let h = |k: i32| hash(n * 53 + k + (self.land.seed * 5e3) as i32);
            let speed = lerp(14.0, 30.0, layer as f32) * (0.8 + 0.4 * h(1));
            let size = lerp(150.0, 250.0, h(2)) * (0.8 + 0.5 * layer as f32);
            let span = w.w + size * 4.0;
            let x = (h(3) * span - self.drift * speed).rem_euclid(span) - size * 2.0;
            let y = lerp(95.0, 175.0, h(4)) - 62.0 * layer as f32 - gone * (1.0 + 0.4 * layer as f32);
            if y < -30.0 {
                continue;
            }
            let near = self.bolts.iter().map(|b| b.light(x)).fold(0.0f32, f32::max);
            let ear = w.band(h(5));
            let lit = mix_rgb(mix_rgb(t.sky[1], t.haze, 0.35 + 0.25 * ear), [0.93, 0.93, 1.0], (0.35 * self.flash + 0.8 * near).min(1.0));
            let dark = mix_rgb(t.sky[0], t.sky[1], 0.30 + 0.35 * near);
            pen.print(Plate::Cloud((h(6) * 8.0) as u8), vec2(x, y), vec2(0.0, -size), if h(7) < 0.5 { -1.5 } else { 1.5 }, [lit, dark, mix_rgb(dark, [0.0; 3], 0.5)], 0.42 + 0.3 * near + 0.08 * ear, 1.0);
        }
    }
}
