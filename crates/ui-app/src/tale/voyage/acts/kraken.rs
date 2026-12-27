//! Something wakes up below. Some songs end in a fight, in others it turns out to love music.

use egui::{vec2, Vec2};

use super::{Act, Layer, Prize, VIOLET};
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep, Rng};
use crate::tale::canvas::{bayer, dim, grain, ink, mix_ink, shine, tone, Canvas, Ink, Light, Lump, Relief};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::folk::{Pose, Prop, Purr};
use crate::tale::voyage::look::{self, Look};
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::World;
use crate::tale::Tick;

const SKIN: [Ink; 4] = [ink(255, 150, 140), ink(206, 72, 104), ink(136, 36, 88), ink(76, 20, 66)];
const CUP: Ink = ink(255, 214, 196);

/// What an arm is doing; every pose is a set of bends the arm follows with some inertia.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Move {
    Hidden,
    Sway,
    /// Raised to strike, then down onto the water.
    Lift(f32),
    Slam(f32),
    /// Around the ship's mast.
    Hug,
    /// Around something on this side.
    Grip(f32),
}

pub struct Arm {
    /// Column of its root.
    pub x: f32,
    long: f32,
    thick: f32,
    /// Direction at the root, bend over the length, curl at the tip.
    lean: f32,
    bend: f32,
    curl: f32,
    speed: [f32; 3],
    rise: f32,
    pub act: Move,
    seed: f32,
    pub behind: bool,
    /// Leans to this side to keep out of the way.
    aside: f32,
}

impl Arm {
    pub fn new(x: f32, long: f32, thick: f32, seed: f32, behind: bool, aside: f32) -> Self {
        let curl = if aside == 0.0 { 1.0 } else { -1.0 };
        Self { x, long, thick, lean: 0.0, bend: 0.0, curl, speed: [0.0; 3], rise: 0.0, act: Move::Hidden, seed, behind, aside }
    }

    pub fn gone(&self) -> bool {
        self.act == Move::Hidden && self.rise < 0.03
    }

    fn points(&self, time: f32, y: f32) -> [Vec2; 25] {
        let mut out = [Vec2::ZERO; 25];
        let step = self.long / 24.0;
        let mut p = vec2(self.x, y + 16.0 + (1.0 - self.rise) * (self.long + 20.0));
        for (i, o) in out.iter_mut().enumerate() {
            let t = i as f32 / 24.0;
            *o = p;
            let wave = 0.24 * (t * 5.2 - time * 2.1 + self.seed * 20.0).sin() * t;
            let a = -std::f32::consts::FRAC_PI_2 + self.lean + self.bend * t + self.curl * t * t * t + wave;
            p += vec2(a.cos(), a.sin()) * step;
        }
        out
    }

    pub fn step(&mut self, dt: f32, time: f32, beat: f32) {
        let side = if self.seed > 0.5 { 1.0 } else { -1.0 };
        let (lean, bend, curl, hz) = match self.act {
            Move::Hidden | Move::Sway => {
                let w = noise1(time * 0.5 + self.seed * 40.0);
                (0.24 * w + 0.12 * beat * side + 0.42 * self.aside, 0.7 * noise1(time * 0.4 + self.seed * 70.0) - 0.5 * self.aside, if self.aside == 0.0 { side } else { self.aside } * (2.6 + 0.9 * beat), 1.1)
            }
            Move::Lift(dir) => (-0.25 * dir, -0.5 * dir, -1.6 * dir, 1.7),
            Move::Slam(dir) => (0.70 * dir, 1.10 * dir, 0.35 * dir, 3.4),
            Move::Hug => (-0.5, -1.1, -2.9, 0.9),
            Move::Grip(dir) => (0.30 * dir, 1.25 * dir, 2.7 * dir, 1.3),
        };
        for ((v, s), to) in [&mut self.lean, &mut self.bend, &mut self.curl].into_iter().zip(&mut self.speed).zip([lean, bend, curl]) {
            let w = std::f32::consts::TAU * hz;
            *s += ((to - *v) * w * w - *s * 2.0 * 0.55 * w) * dt.min(0.03);
            *v += *s * dt.min(0.03);
        }
        let up = if self.act == Move::Hidden { 0.0 } else { 1.0 };
        ease(&mut self.rise, up, if up > 0.5 { 0.55 } else { 0.8 }, dt);
    }

    pub fn draw(&self, c: &mut Canvas, w: &World, time: f32, pulse: f32) {
        if self.rise < 0.02 {
            return;
        }
        let p = self.points(time, w.sea.y(self.x));
        let tint = |i: Ink| tone(std::array::from_fn(|k| f32::from(i[k]) / 255.0 * w.look.tint[k].max(0.42)));
        let skin = SKIN.map(tint);
        let (cup, shade) = (tint(CUP), tint(dim(CUP, 0.6)));
        let inner = if self.curl >= 0.0 { 1.0 } else { -1.0 };
        let r = |t: f32| self.thick * (1.0 - t).powf(0.72) + 1.1;
        let water = w.water();
        for i in 0..24 {
            let (a, b) = (p[i], p[i + 1]);
            let (ta, tb) = (i as f32 / 24.0, (i + 1) as f32 / 24.0);
            let band = (pulse * 6.0 - ta * 7.0 + time * 1.3).sin();
            let (x0, x1) = ((a.x.min(b.x) - r(ta) - 1.0) as i32, (a.x.max(b.x) + r(ta) + 1.0) as i32);
            let (y0, y1) = ((a.y.min(b.y) - r(ta) - 1.0) as i32, (a.y.max(b.y) + r(ta) + 1.0) as i32);
            let d = b - a;
            let len2 = d.length_sq().max(0.01);
            for y in y0.max(0)..=y1.min(c.h - 1) {
                for x in x0.max(0)..=x1.min(c.w - 1) {
                    let q = vec2(x as f32 + 0.5, y as f32 + 0.5) - a;
                    let k = (q.dot(d) / len2).clamp(0.0, 1.0);
                    let off = q - d * k;
                    let rr = lerp(r(ta), r(tb), k);
                    if off.length_sq() > rr * rr {
                        continue;
                    }
                    let side = (d.x * q.y - d.y * q.x) / len2.sqrt() / rr;
                    let v = 1.55 - off.x / rr * 0.9 + off.y / rr * 0.7 - 0.55 * band.max(0.0) * pulse + (bayer(x, y) - 0.5) * 0.6;
                    let mut i = skin[v.clamp(0.0, 3.0) as usize];
                    if side * inner > 0.50 {
                        i = shade;
                    }
                    let deep = y as f32 - w.sea.y(x as f32);
                    if deep > 0.0 {
                        let a = 0.5 + deep * 0.02 + 0.5 * w.sea.now.front;
                        if a > 0.96 {
                            continue;
                        }
                        i = mix_ink(i, water, a);
                    }
                    c.put(x, y, i);
                }
            }
            // Suckers.
            let n = vec2(-d.y, d.x).normalized() * inner;
            let s = a + n * (r(ta) * 0.62);
            if r(ta) > 1.8 && s.y < w.sea.y(s.x) {
                c.disc(s, (r(ta) * 0.36).max(0.8), cup);
                if r(ta) > 3.6 {
                    c.put(s.x as i32, s.y as i32, tint(ink(170, 60, 90)));
                }
            }
        }
    }
}

#[derive(Default)]
pub struct Kraken {
    age: f32,
    arms: Vec<Arm>,
    /// How far the head is out of the water, 0..1.
    head: f32,
    awake: bool,
    /// It likes the song.
    dances: bool,
    jaw: f32,
    hurt: f32,
    hits: usize,
    next: f32,
    skin: [f32; 32],
    pulse: f32,
    done: bool,
    harpoon: Option<(Vec2, Vec2)>,
    prize: Prize,
    leaving: bool,
    x: f32,
    shape: Option<Head>,
}

/// Night-black sea with a violet sky.
const ABYSS: Look = Look {
    sky: [[0.05, 0.04, 0.12], [0.11, 0.07, 0.22], [0.22, 0.12, 0.32], [0.42, 0.26, 0.44]],
    clouds: [[0.52, 0.40, 0.58], [0.30, 0.22, 0.40], [0.17, 0.13, 0.27], [0.09, 0.07, 0.17]],
    sea: [[0.03, 0.05, 0.12], [0.05, 0.10, 0.20], [0.08, 0.18, 0.30], [0.16, 0.32, 0.42], [0.44, 0.60, 0.66], [0.86, 0.92, 0.94]],
    haze: [0.22, 0.15, 0.32],
    tint: [0.70, 0.66, 0.84],
    rim: [0.26, 0.18, 0.32],
    lid: 0.85,
    ..look::STORM
};

impl Kraken {
    fn base(&self, w: &World) -> Vec2 {
        vec2(self.x + 5.0 * noise1(self.age * 0.3), w.sea.y(self.x) + 6.0 + (1.0 - self.head) * 116.0)
    }
}

impl Act for Kraken {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        w.turn_to(ABYSS, 6.0);
        w.want = Weather { swell: 0.30, chop: 0.8, front: 0.9, mirror: 0.1, horizon: 0.44, line: 0.64, ..Default::default() };
        w.pace = 9.0;
        w.wind = 70.0;
        w.rain = 0.25;
        w.deep.height = 0.0;
        w.ship.furl = 0.0;
        w.goal = 34.0;
        self.dances = w.rng.chance(0.45);
        self.x = w.right() - 2.0;
        self.next = 2.0;
        self.shape = Some(sculpt(&mut w.rng));
        let left = w.ship.at.x;
        for (dx, long, thick, behind) in [(-62.0f32, 96.0, 7.5, true), (76.0, 104.0, 8.0, true), (46.0, 74.0, 6.0, false)] {
            self.arms.push(Arm::new(left + dx, long, thick, w.rng.unit(), behind, 0.0));
        }
        for (dx, long, thick, behind) in [(-66.0f32, 88.0, 7.5, false), (62.0, 92.0, 8.5, false), (-50.0, 118.0, 8.0, true), (48.0, 104.0, 8.0, true)] {
            self.arms.push(Arm::new(self.x + dx, long, thick, w.rng.unit(), behind, dx.signum()));
        }
        w.cat_to(-3.0, 70.0);
        for s in &mut w.shoals {
            s.leaving = true;
        }
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        for (s, b) in self.skin.iter_mut().zip(&a.bands) {
            ease(s, *b, if *b > *s { 0.05 } else { 0.35 }, dt);
        }
        self.pulse = (self.pulse * (-dt / 0.2).exp()).max(if a.beat { 1.0 } else { 0.0 });
        let foam = tone(w.look.sea[5]);
        // First only a few tips come up to feel the ship, one per beat.
        if a.beat && self.age > self.next && !self.done {
            let count = if self.awake { self.arms.len() } else { 3 };
            if let Some(arm) = self.arms[..count].iter_mut().find(|m| m.act == Move::Hidden) {
                arm.act = Move::Sway;
                let x = arm.x;
                let y = w.sea.y(x);
                w.bits.splash(&mut w.rng, vec2(x, y), 7.0, 80.0, 22, foam);
                w.sea.push(x, 10.0, 120.0);
                self.next = self.age + 0.9;
            }
        }
        let rise = t.to_peak() < 0.35 && self.age > 3.0 || t.left() < 10.0;
        if rise && !self.awake {
            self.awake = true;
            self.jaw = 1.0;
            self.next = self.age;
            w.shake = 5.0;
            w.sea.push(self.x, 60.0, 260.0);
            for i in 0..7 {
                let x = self.x - 48.0 + 16.0 * i as f32;
                let y = w.sea.y(x);
                w.bits.splash(&mut w.rng, vec2(x, y), 9.0, 150.0, 26, foam);
            }
            w.sky.flash = 0.7;
        }
        ease(&mut self.head, if self.awake && !self.done { 1.0 } else { 0.0 }, if self.done { 1.4 } else { 0.7 }, dt);
        self.jaw = (self.jaw - dt * 0.45).max(if a.drop > 0.0 && !self.dances { 1.0 } else { 0.0 });
        self.hurt *= (-dt / 0.35).exp();

        // Arms strike the water with the drums, or conduct along.
        let since = t.to_peak();
        for (i, arm) in self.arms.iter_mut().enumerate() {
            let toward = if arm.x < self.x - 90.0 { if arm.x < w.ship.at.x { 1.0 } else { -1.0 } } else if arm.x < self.x { -1.0 } else { 1.0 };
            match arm.act {
                Move::Sway if self.awake && !self.dances && a.snare && (i + self.hits).is_multiple_of(3) => arm.act = Move::Lift(toward),
                Move::Lift(d) if a.kick => {
                    arm.act = Move::Slam(d);
                }
                Move::Slam(d) => {
                    let tip = arm.points(self.age, w.sea.y(arm.x))[21];
                    if tip.y > w.sea.y(tip.x) - 4.0 {
                        w.sea.dent(tip.x, 16.0, 240.0);
                        let at = vec2(tip.x, w.sea.y(tip.x));
                        w.bits.splash(&mut w.rng, at, 13.0, 140.0, 40, foam);
                        w.shake = w.shake.max(3.0);
                        self.hits += 1;
                        arm.act = Move::Sway;
                        arm.speed = [0.0, 0.0, -9.0 * d];
                    }
                }
                _ => {}
            }
            arm.step(dt, self.age, self.pulse);
        }
        // One of them grabs the mast.
        if self.awake && !self.dances && !self.done {
            let hug = since < -3.0;
            self.arms[1].act = if hug { Move::Hug } else { self.arms[1].act };
            w.ship.heel = if hug { 0.13 + 0.10 * noise1(self.age * 1.7) + 0.05 * self.pulse } else { 0.0 };
        }
        if self.done {
            w.ship.heel *= (-dt / 0.5).exp();
            for arm in &mut self.arms {
                arm.act = Move::Hidden;
            }
        }
        if w.on_post() {
            w.captain.face = 1.0;
            if self.dances && self.awake {
                w.captain.prop = Prop::Accordion;
                w.captain.pose = Pose::Squeeze(0.5 + 0.5 * (self.age * 3.0).sin() * (0.4 + 0.6 * a.mid));
                if a.beat || a.snare {
                    let p = w.ship.place(38.0, 44.0);
                    let hue = [shine(255, 214, 120), shine(150, 236, 255), shine(255, 150, 200)][self.hits % 3];
                    self.hits += 1;
                    w.bits.add(Bit::Note, p, vec2(26.0 + 14.0 * w.rng.unit(), -20.0), 2.6, 1.0, hue);
                }
            } else {
                w.captain.prop = Prop::Sabre;
                w.captain.pose = if self.awake { Pose::Point } else { Pose::Brace };
            }
        }
        if !w.cat_busy() {
            w.cat.mood = if self.dances && self.awake { Purr::Dance } else { Purr::Scared };
        }
        // The fight: harpoons on the drops and strong beats, until it has enough.
        if self.awake && !self.done {
            if !self.dances && self.harpoon.is_none() && since < -1.5 && (a.drop > 0.0 || a.kick && w.rng.chance(0.3)) {
                let from = w.ship.place(44.0, 34.0);
                let to = self.base(w) - vec2(8.0, 52.0);
                self.harpoon = Some((from, (to - from).normalized() * 330.0));
                w.bits.burst(&mut w.rng, Bit::Spark, from, 40.0, 10, 0.4, |_| shine(255, 210, 130));
            }
            if t.left() < 5.0 {
                self.done = true;
                let from = self.base(w) - vec2(0.0, 40.0);
                self.prize.send(VIOLET, from, 1.9, 50.0);
                if !self.dances {
                    for _ in 0..30 {
                        let p = from + vec2(w.rng.signed() * 40.0, w.rng.range(10.0, 50.0));
                        w.bits.add(Bit::Smoke, p, vec2(w.rng.signed() * 20.0, -8.0), 2.4, 5.0, ink(46, 24, 62));
                    }
                }
            }
        }
        if let Some((p, v)) = &mut self.harpoon {
            *p += *v * dt;
            let p = *p;
            if p.x > self.x - 14.0 {
                self.hurt = 1.0;
                self.jaw = 0.8;
                w.bits.burst(&mut w.rng, Bit::Spark, p, 80.0, 22, 0.6, |r| if r > 0.5 { shine(255, 230, 160) } else { shine(214, 130, 255) });
                w.shake = w.shake.max(2.5);
                self.harpoon = None;
            }
        }
        self.prize.step(w, dt);
        if self.head > 0.4 {
            for e in [-20.0, 17.0] {
                let p = self.base(w) + vec2(e, -42.0);
                w.glow(p, 17.0, shine(255, 200, 60), 0.35 * self.head);
            }
        }
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if !self.leaving {
            self.leaving = true;
            self.done = true;
            w.captain.prop = Prop::None;
            w.cat.mood = Purr::Sit;
            w.rain = 0.0;
            w.goal = -33.0;
            self.prize.settle(w, VIOLET);
        }
        self.age += t.dt;
        w.ship.heel *= (-t.dt / 0.5).exp();
        ease(&mut self.head, 0.0, 0.8, t.dt);
        for arm in &mut self.arms {
            arm.act = Move::Hidden;
            arm.step(t.dt, self.age, 0.0);
        }
        self.head < 0.03 && self.arms.iter().all(Arm::gone)
    }

    fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World, at: Layer) {
        match at {
            Layer::Back => {
                for arm in self.arms.iter().filter(|a| a.behind) {
                    arm.draw(c, w, self.age, self.pulse);
                }
                self.draw_head(c, scrap, w);
            }
            Layer::Front => {
                for arm in self.arms.iter().filter(|a| !a.behind) {
                    arm.draw(c, w, self.age, self.pulse);
                }
                if let Some((p, v)) = self.harpoon {
                    let d = v.normalized();
                    c.line(w.ship.place(44.0, 34.0), p, ink(196, 170, 130));
                    c.limb(p - d * 12.0, 0.9, p, 0.9, |_, _| ink(150, 104, 70));
                    c.shape(&[p + d * 6.0, p + vec2(-d.y, d.x) * 2.6, p - vec2(-d.y, d.x) * 2.6], ink(226, 236, 246));
                }
            }
            _ => {}
        }
    }
}

/// The head is modelled once and then lit, leant and painted every frame.
struct Head {
    form: Relief,
    /// Spots that shine with the music: place, radius and which part of the spectrum.
    spots: Vec<(Vec2, f32, usize)>,
}

const MID: Vec2 = vec2(60.0, 112.0);

fn sculpt(rng: &mut Rng) -> Head {
    let l = |x: f32, y: f32, rx: f32, ry: f32, z: f32| Lump { at: vec2(x, y), rx, ry, z };
    let mut lumps = vec![
        l(62.0, 40.0, 34.0, 33.0, 4.0),
        l(74.0, 28.0, 24.0, 22.0, 2.0),
        l(56.0, 62.0, 37.0, 27.0, 7.0),
        // Cheeks and jaw.
        l(33.0, 82.0, 15.0, 15.0, 9.0),
        l(84.0, 81.0, 16.0, 15.0, 9.0),
        l(58.0, 94.0, 31.0, 20.0, 6.0),
        // Brows, then two crowns of horns.
        l(39.0, 60.0, 14.0, 7.5, 24.0),
        l(77.0, 58.0, 15.0, 8.0, 24.0),
        l(98.0, 88.0, 8.0, 6.0, 6.0),
        l(105.0, 85.0, 5.0, 5.0, 4.0),
    ];
    for (x, y, dx, n) in [(30.0f32, 52.0f32, -3.4f32, 7), (88.0, 50.0, 3.6, 7), (42.0, 44.0, -1.5, 4), (76.0, 40.0, 1.9, 4)] {
        for i in 0..n {
            let t = i as f32 / n as f32;
            let r = 6.2 * (1.0 - t).powf(0.8) + 1.3;
            lumps.push(l(x + dx * i as f32 * (1.0 - 0.45 * t), y - 4.4 * i as f32, r, r * 1.25, 22.0 - 4.0 * t));
        }
    }
    for _ in 0..34 {
        let (a, r) = (rng.range(0.0, std::f32::consts::TAU), rng.unit().sqrt());
        let q = vec2(60.0 + a.cos() * r * 32.0, 44.0 + a.sin() * r * 34.0);
        lumps.push(l(q.x, q.y, rng.range(1.4, 3.6), rng.range(1.4, 3.2), 34.0 * (1.0 - r * r) + 2.0));
    }
    let spots = (0..24)
        .map(|_| {
            let (a, r) = (rng.range(0.0, std::f32::consts::TAU), rng.unit().sqrt());
            (vec2(64.0 + a.cos() * r * 29.0, 33.0 + a.sin() * r * 25.0), rng.range(1.2, 3.4), rng.below(30))
        })
        .collect();
    let form = Relief::new(120, 118, 2.2, &lumps, |x, y| 1.5 * noise1(x as f32 * 0.21 + 3.0 * noise1(y as f32 * 0.13)) + 0.9 * noise1(y as f32 * 0.34 + x as f32 * 0.05));
    Head { form, spots }
}

impl Kraken {
    fn draw_head(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World) {
        let Some(head) = &self.shape else { return };
        if self.head < 0.02 {
            return;
        }
        // Painted on a sheet of its own; the part under water is left out when it is pasted.
        const SHEET: Vec2 = vec2(88.0, 122.0);
        let base = self.base(w);
        let (ox, oy) = ((base.x - SHEET.x).floor(), (base.y - SHEET.y).floor());
        let b = base - vec2(ox, oy);
        let look = (w.ship.place(0.0, 26.0) - base).normalized();
        scrap.resize(176, 164);
        scrap.clear();
        let picture = c;
        let c = scrap;
        let sway = 0.05 * noise1(self.age * 0.7) + if self.dances { 0.13 * (self.age * 2.6).sin() } else { 0.0 };
        let bob = if self.dances { 3.0 * self.pulse } else { 1.5 * noise1(self.age * 0.9) };
        let tint = |i: Ink| tone(std::array::from_fn(|k| (f32::from(i[k]) / 255.0 * w.look.tint[k].max(0.45) + 0.45 * self.hurt).min(1.0)));
        let ramp = [ink(48, 12, 52), ink(88, 22, 74), ink(140, 38, 90), ink(194, 66, 104), ink(238, 116, 124), ink(255, 190, 170)].map(tint);
        let back = tint(ink(128, 92, 190));
        // From the head's own space to the picture: it leans like a tree.
        let at = |q: Vec2| {
            let up = MID.y - q.y;
            b + vec2(q.x - MID.x + sway * up * (1.0 + up * 0.006), q.y - MID.y - bob * up / 100.0)
        };
        self.draw_fins(c, &at, &ramp);
        for y in 0..head.form.h {
            let shift = at(vec2(0.0, y as f32));
            let py = shift.y as i32;
            for x in 0..head.form.w {
                let Some(l) = head.form.light(x, y, [0.52, -0.58, 0.63]) else { continue };
                let px = (shift.x + x as f32) as i32;
                let v = l * 3.9 + 0.9 + (bayer(px, py) - 0.5) * 0.8 - 0.8 * (y as f32 / 118.0 - 0.5).max(0.0);
                let mut i = ramp[v.clamp(0.0, 4.0) as usize];
                if l > 0.965 && grain(x * 5, y * 5) > 0.45 {
                    i = ramp[5];
                }
                // Light of the sky from behind.
                if head.form.light(x, y, [-0.93, -0.30, 0.0]).unwrap_or(0.0) > 0.70 + 0.2 * bayer(px, py) {
                    i = back;
                }
                c.put(px, py, i);
                // Rows collapse a little when it bobs; fill the gap below.
                if bob > 0.0 {
                    c.put(px, py + 1, i);
                }
            }
        }
        for (q, r, band) in &head.spots {
            let lit = if self.dances { shine(110, 255, 226) } else { shine(255, 176, 80) };
            let v = (self.skin[*band] * 1.4 - 0.15).clamp(0.0, 1.0);
            let p = at(*q);
            c.oval(p, r + 0.8, r + 0.4, |_, _| Some(ramp[1]));
            c.oval(p, *r, r * 0.85, |_, k| Some(mix_ink(if k < 0.0 { ramp[2] } else { ramp[3] }, lit, v)));
        }
        self.draw_face(c, &at, &ramp, look);
        picture.paste_with(c, ox as i32, oy as i32, &Light::default(), |x, y, i| (y as f32 <= w.sea.y(x as f32) + 2.0).then_some(i));
    }

    /// Fins on both sides that beat with the bass.
    fn draw_fins(&self, c: &mut Canvas, at: &impl Fn(Vec2) -> Vec2, ramp: &[Ink; 6]) {
        for s in [-1.0f32, 1.0] {
            let root = [at(vec2(60.0 + 26.0 * s, 28.0)), at(vec2(60.0 + 34.0 * s, 62.0))];
            let flap = 0.25 * (self.age * 2.3 + s).sin() + 0.5 * self.pulse;
            let mut edge = Vec::new();
            for i in 0..=8 {
                let t = i as f32 / 8.0;
                let r = 27.0 * (t * std::f32::consts::PI).sin().max(0.0).powf(0.7) * (0.8 + 0.2 * (i % 2) as f32) + 2.0;
                let wave = 3.0 * (self.age * 4.0 + i as f32 * 0.9).sin() * t;
                edge.push(root[0] + (root[1] - root[0]) * t + vec2(s * r, -r * (0.50 + flap) + wave));
            }
            let mut shape = edge.clone();
            shape.push(root[1]);
            shape.push(root[0]);
            c.poly(&shape, |x, y| Some(if bayer(x, y) > 0.55 { ramp[2] } else { ramp[1] }));
            for (i, e) in edge.iter().enumerate() {
                let r = root[0] + (root[1] - root[0]) * (i as f32 / 8.0);
                c.line(r, *e, ramp[3]);
            }
        }
    }

    fn draw_face(&self, c: &mut Canvas, at: &impl Fn(Vec2) -> Vec2, ramp: &[Ink; 6], look: Vec2) {
        // Mouth with a beak behind a beard of small arms.
        let open = smoothstep(0.0, 1.0, self.jaw);
        let gape = 2.0 + 10.0 * open + if self.dances { 3.0 * self.pulse } else { 0.0 };
        let m = at(vec2(58.0, 91.0));
        c.oval(m, 13.0, gape + 1.5, |_, _| Some(ramp[1]));
        c.oval(m, 11.5, gape, |_, v| Some(if v > 0.45 && self.dances { ink(226, 90, 120) } else { ink(34, 6, 30) }));
        for s in [-1.0f32, 1.0] {
            let bone = [ink(255, 236, 200), ink(206, 168, 128)];
            c.shape(&[m + vec2(-8.0, s * gape), m + vec2(8.0, s * gape), m + vec2(1.5, s * gape * 0.12)], bone[1]);
            c.shape(&[m + vec2(-6.0, s * gape), m + vec2(4.0, s * gape), m + vec2(0.5, s * gape * 0.22)], bone[0]);
        }
        for i in 0..9 {
            let t = i as f32 / 8.0 * 2.0 - 1.0;
            let root = at(vec2(58.0 + 27.0 * t, 90.0 - 5.0 * t * t + 3.0 * (1.0 - t.abs())));
            let voice = self.skin[(i * 3 + 2) as usize];
            let mut a = std::f32::consts::FRAC_PI_2 - t * (0.35 + 0.9 * open) - 0.16 * (self.age * 1.9 + i as f32 * 1.7).sin();
            let mut p = root;
            for k in 0..11 {
                let f = k as f32 / 10.0;
                let q = p + vec2(a.cos(), a.sin()) * 3.1;
                a += (0.10 + 0.20 * voice) * (self.age * 2.6 + i as f32 * 2.1 - f * 4.0).sin() - t * 0.13 * f - 0.22 * t * voice * f;
                let r = 3.7 * (1.0 - f).powf(0.7) + 0.7;
                c.limb(p, r, q, r * 0.93, |_, side| ramp[if side > 0.55 { 1 } else if side > -0.35 { 2 + i as usize % 2 } else { 4 }]);
                if k % 2 == 1 && r > 1.6 {
                    c.put(p.x as i32, p.y as i32 + 1, tone([0.95, 0.76, 0.70]));
                }
                p = q;
            }
        }
        // Eyes that follow the ship.
        for (q, r, s) in [(vec2(40.0, 70.0), 8.6, 1.0f32), (vec2(77.0, 69.0), 9.6, -1.0)] {
            let e = at(q);
            let glad = self.dances && self.pulse > 0.45;
            let blink = hash((self.age * 2.2) as i32 + 7) > 0.94;
            c.oval(e, r + 2.2, r + 1.4, |_, _| Some(ramp[0]));
            c.oval(e, r + 0.6, r, |_, v| Some(if v < 0.0 { ramp[2] } else { ramp[3] }));
            if glad {
                // Closed with joy.
                for i in -7..=7 {
                    let y = (i * i) as f32 * 0.09 - 3.0;
                    c.rect(e.x as i32 + i, (e.y + y) as i32, 1, 2, ink(34, 8, 34));
                }
                continue;
            }
            if blink {
                c.rect((e.x - r) as i32, e.y as i32, (r * 2.0) as i32, 1, ramp[0]);
                continue;
            }
            let lid = if self.dances { 0.92 } else { 0.70 - 0.35 * self.hurt };
            c.oval(e, r, r - 0.8, |u, v| {
                // The lid slants towards the middle: angry; flat when it is happy.
                if v < -lid + if self.dances { 0.0 } else { u * s * 0.50 } {
                    return None;
                }
                let (px, py) = (u - look.x * 0.32, v - look.y * 0.28);
                let slit = if self.dances { px * px * 4.0 + py * py * 4.4 } else { px * px * 20.0 + py * py * 2.0 };
                let d = u * u + v * v;
                Some(if slit < 0.55 { ink(26, 8, 28) } else if d > 0.80 { shine(214, 84, 36) } else if d > 0.42 { shine(255, 172, 48) } else { shine(255, 232, 110) })
            });
            c.rect(e.x as i32 - 4, e.y as i32 - 4, 2, 2, shine(255, 255, 255));
            c.put(e.x as i32 + 3, e.y as i32 + 3, shine(255, 250, 200));
        }
    }
}
