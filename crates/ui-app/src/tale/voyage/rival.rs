//! He sits in a wash tub and fishes next to us. Nobody has more luck than he, until the big one
//! comes.

use egui::{vec2, Vec2};

use super::bits::Kind as Bit;
use super::land::light;
use super::life::{draw_fish, FISH};
use super::World;
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep, Spring};
use crate::tale::canvas::{ink, shine, tone, Canvas, Ink};
use crate::tale::Tick;

/// The sheet he is drawn on, and the place of the waterline on it.
const SHEET: (i32, i32) = (76, 66);
const FOOT: Vec2 = vec2(42.0, 52.0);
const WOOD: [Ink; 4] = [ink(230, 170, 106), ink(190, 124, 74), ink(140, 86, 56), ink(88, 52, 46)];
const IRON: [Ink; 2] = [ink(150, 162, 182), ink(86, 96, 122)];
const CREAM: [Ink; 2] = [ink(250, 232, 204), ink(214, 184, 156)];
const DARK: Ink = ink(28, 22, 34);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    Fish,
    /// Somebody has caught a boot.
    Laugh,
    /// The bow wave of a very big fish carries him along.
    Surf,
    /// Cannot believe it.
    Stare,
    /// One has to admit it.
    Cheer,
}

pub struct Rival {
    raccoon: bool,
    coat: [Ink; 3],
    x: f32,
    y: f32,
    v: f32,
    age: f32,
    tilt: Spring,
    nod: Spring,
    mood: Mood,
    /// Seconds until he goes on fishing.
    left: f32,
    /// Seconds until the next bite, or since he began to pull.
    wait: f32,
    pull: Option<f32>,
    kind: usize,
    pile: Vec<usize>,
    /// The hat on its own: place above the head, speed, turn.
    hat: Option<(Vec2, Vec2, f32)>,
    leaving: bool,
    pulse: f32,
}

/// Seconds the rod bends, and the fish flies.
const BEND: f32 = 0.45;
const FLIGHT: f32 = 0.75;

impl Rival {
    pub fn new(w: &mut World) -> Self {
        let coats = [[ink(255, 226, 96), ink(244, 180, 48), ink(190, 112, 40)], [ink(130, 206, 190), ink(66, 152, 152), ink(40, 96, 112)], [ink(246, 130, 104), ink(214, 72, 70), ink(142, 40, 60)]];
        Self {
            raccoon: w.rng.chance(0.45),
            coat: coats[w.rng.below(coats.len())],
            x: w.w + 46.0,
            y: w.sea.line,
            v: 0.0,
            age: 0.0,
            tilt: Spring::default(),
            nod: Spring::default(),
            mood: Mood::Fish,
            left: 0.0,
            wait: w.rng.range(1.0, 2.0),
            pull: None,
            kind: 0,
            pile: Vec::new(),
            hat: None,
            leaving: false,
            pulse: 0.0,
        }
    }

    pub fn x(&self) -> f32 {
        self.x
    }

    pub fn feel(&mut self, mood: Mood, secs: f32) {
        if mood != self.mood && mood != Mood::Fish {
            self.pull = None;
        }
        self.mood = mood;
        self.left = secs;
    }

    /// A wave comes over him, and the hat has had enough.
    pub fn drench(&mut self, w: &mut World) {
        self.tilt.v += 9.0;
        self.y -= 9.0;
        self.hat = Some((Vec2::ZERO, vec2(16.0, -96.0), 0.0));
        let at = vec2(self.x, self.y - 14.0);
        w.bits.splash(&mut w.rng, at, 16.0, 60.0, 26, tone(w.look.sea[5]));
    }

    pub fn leave(&mut self) {
        self.leaving = true;
    }

    pub fn gone(&self, w: &World) -> bool {
        self.leaving && self.x > w.w + 44.0
    }

    /// Where the line meets the water.
    fn float(&self, w: &World) -> Vec2 {
        let x = self.x - 27.0 + 1.5 * noise1(self.age * 0.7);
        vec2(x, w.sea.y(x))
    }

    pub fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        self.pulse = (self.pulse * (-dt / 0.18).exp()).max(if a.beat || a.kick { 1.0 } else { 0.0 });
        if a.beat || a.kick {
            self.nod.v += 24.0;
        }
        self.nod.step(0.0, 2.8, 0.42, dt);

        // Two strokes of an old motor bring him here and away again.
        let home = w.right() + 4.0 + if self.mood == Mood::Surf { 10.0 * noise1(self.age * 1.3) } else { 0.0 };
        if self.leaving {
            self.v = (self.v + 80.0 * dt).min(130.0);
        } else {
            let want = ((home - self.x) * 1.1).clamp(-60.0, 60.0);
            ease(&mut self.v, want, 0.35, dt);
        }
        self.x += self.v * dt;
        let near = self.x < w.w + 20.0;
        if near && self.v.abs() > 16.0 && w.rng.rate(16.0, dt) {
            let back = vec2(self.x + 15.0, self.y - 4.0);
            w.bits.add(Bit::Smoke, back, vec2(12.0, -9.0), 1.0, 2.0, ink(206, 210, 222));
            w.sea.dent(self.x + 16.0, 3.0, 26.0);
        }

        let (l, r) = (w.sea.y(self.x - 9.0), w.sea.y(self.x + 9.0));
        let surf = if self.mood == Mood::Surf { 0.30 } else { 0.0 };
        self.tilt.step((r - l) / 18.0 * 0.9 + surf - 0.0022 * self.v, 1.5, 0.30, dt);
        let sea = 0.5 * (l + r) + if self.mood == Mood::Surf { -3.0 } else { 0.0 };
        ease(&mut self.y, sea, 0.07, dt);
        if self.mood == Mood::Surf && near {
            w.sea.dent(self.x - 16.0, 9.0, -46.0 * dt * 10.0);
            if w.rng.rate(70.0, dt) {
                let at = vec2(self.x - 12.0 - 4.0 * w.rng.unit(), self.y);
                w.bits.splash(&mut w.rng, at, 3.0, 62.0, 1, tone(w.look.sea[5]));
            }
        }
        if w.look.stars > 0.35 && near {
            let lamp = vec2(self.x + 13.0, self.y - 21.0);
            w.glow(lamp, 24.0 + 5.0 * self.pulse, shine(255, 190, 90), 0.42);
        }

        // The hat finds its way home by itself.
        if let Some((p, v, turn)) = &mut self.hat {
            v.y += 120.0 * dt;
            v.x -= 22.0 * dt;
            *p += *v * dt;
            *turn += 7.0 * dt;
            let k = smoothstep(-26.0, 0.0, p.y) * f32::from(u8::from(v.y > 0.0));
            p.x *= 1.0 - k * (dt * 12.0).min(1.0);
            if v.y > 0.0 && p.y >= 0.0 {
                self.hat = None;
                self.nod.v += 40.0;
            }
        }

        if self.left > 0.0 {
            self.left -= dt;
            if self.left <= 0.0 {
                self.mood = Mood::Fish;
                self.wait = 1.2;
            }
        }
        if self.mood != Mood::Fish || self.leaving {
            return;
        }
        match &mut self.pull {
            None => {
                self.wait -= dt;
                if self.wait <= 0.0 && self.v.abs() < 14.0 && (a.snare || a.beat) {
                    self.pull = Some(0.0);
                    self.kind = w.rng.below(FISH.len());
                }
            }
            Some(k) => {
                let old = *k;
                *k += dt;
                let k = *k;
                if old < BEND && k >= BEND {
                    let at = self.float(w);
                    w.bits.splash(&mut w.rng, at, 3.0, 62.0, 14, tone(w.look.sea[5]));
                    w.sea.dent(at.x, 5.0, 46.0);
                }
                if k > BEND + FLIGHT {
                    self.pile.push(self.kind);
                    if self.pile.len() > 7 {
                        self.pile.remove(0);
                    }
                    self.pull = None;
                    self.wait = w.rng.range(1.4, 3.4);
                    self.nod.v += 34.0;
                }
            }
        }
    }

    pub fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World) {
        if self.x > w.w + 50.0 {
            return;
        }
        scrap.resize(SHEET.0, SHEET.1);
        scrap.clear();
        let (s, k) = self.tilt.x.clamp(-0.9, 0.9).sin_cos();
        let (ax, up) = (vec2(k, s), vec2(s, -k));
        let at = |x: f32, y: f32| FOOT + ax * x + up * y;
        let bend = self.pull.map_or(0.0, |k| smoothstep(0.0, 0.12, k) * smoothstep(BEND + 0.12, BEND, k));
        let tip = self.sketch(scrap, &at, bend);

        let (px, py) = ((self.x - FOOT.x).round() as i32, (self.y - FOOT.y).round() as i32);
        let sink = self.y - w.sea.y(self.x);
        let line = |x: i32| w.sea.y(x as f32) + sink;
        c.paste_with(scrap, px, py, &light(&w.look, 1.0), |x, y, i| {
            // What hangs under the tub is under water.
            let deep = y as f32 - line(x);
            (deep <= 3.0).then(|| if deep > 0.5 { crate::tale::canvas::mix_ink(i, tone(w.look.sea[3]), 0.55) } else { i })
        });
        let foam = tone(w.look.sea[5]);
        for x in -16..16 {
            if noise1(x as f32 * 0.4 + self.age * 2.0) > -0.2 {
                let x = self.x as i32 + x;
                c.put(x, line(x) as i32 + 1, foam);
            }
        }

        // Line, float and what hangs on them.
        if matches!(self.mood, Mood::Fish | Mood::Laugh) && !self.leaving && self.v.abs() < 40.0 {
            let tip = tip + vec2(px as f32, py as f32);
            let float = self.float(w);
            let thread = ink(236, 240, 248);
            match self.pull {
                Some(k) if k > BEND => {
                    let k = ((k - BEND) / FLIGHT).min(1.0);
                    let to = vec2(self.x + 7.0, self.y - 8.0);
                    let p = float + (to - float) * k - vec2(0.0, 118.0 * k * (1.0 - k));
                    let v = to - float - vec2(0.0, 118.0 * (1.0 - 2.0 * k));
                    if k < 0.6 {
                        c.walk(tip, p, |c, x, y| c.mix(x, y, thread, 0.6));
                    }
                    let (inks, len) = FISH[self.kind];
                    draw_fish(c, p, v, len * 1.25, len * 0.70, inks, (self.age * 22.0).sin(), 0.5);
                }
                _ => {
                    let foot = float + vec2(0.0, 2.0 * bend);
                    let hang = (1.0 - bend) * 5.0;
                    let mut last = tip;
                    for i in 1..=8 {
                        let k = i as f32 / 8.0;
                        let q = tip + (foot - tip) * k + vec2(0.0, hang * 4.0 * k * (1.0 - k));
                        c.walk(last, q, |c, x, y| c.mix(x, y, thread, 0.7));
                        last = q;
                    }
                    let dip = if self.wait < 0.7 && self.pull.is_none() { ((self.age * 9.0).sin() > 0.0) as i32 } else { (bend * 2.0) as i32 };
                    c.rect(foot.x as i32 - 1, foot.y as i32 - 2 + dip, 3, 2, ink(255, 206, 70));
                    c.rect(foot.x as i32 - 1, foot.y as i32 + dip, 3, 1, ink(250, 248, 240));
                    c.walk(foot, foot + vec2(1.0 + 2.0 * noise1(self.age), 26.0), |c, x, y| c.mix(x, y, thread, 0.35));
                }
            }
        }
    }

    /// Draws tub and fisher, gives back the tip of the rod.
    fn sketch(&self, c: &mut Canvas, at: &dyn Fn(f32, f32) -> Vec2, bend: f32) -> Vec2 {
        let right = at(1.0, 0.0) - at(0.0, 0.0);
        let round = |ramp: [Ink; 3], side: f32| ramp[if side < -0.3 { 0 } else if side < 0.45 { 1 } else { 2 }];
        // Far rim and the dark inside.
        c.oval(at(0.0, 8.4), 14.5, 2.8, |_, v| Some(if v < -0.5 { WOOD[1] } else { WOOD[3] }));
        // Pole with lantern and pennant.
        c.limb(at(12.0, 5.0), 0.7, at(13.0, 27.0), 0.7, |_, _| WOOD[2]);
        let wave = 1.6 * (self.age * 5.0).sin();
        c.shape(&[at(13.3, 27.0), at(21.0, 25.0 + wave), at(13.3, 22.6)], self.coat[1]);
        let lamp = at(13.0, 20.0);
        c.rect(lamp.x as i32 - 1, lamp.y as i32 - 2, 4, 1, IRON[1]);
        c.rect(lamp.x as i32 - 1, lamp.y as i32 - 1, 4, 4, shine(255, 214, 120));
        c.rect(lamp.x as i32 - 1, lamp.y as i32 + 3, 4, 1, IRON[1]);
        // His luck so far.
        for (i, kind) in self.pile.iter().enumerate() {
            let (inks, _) = FISH[*kind];
            let p = at(4.5 + (i % 4) as f32 * 2.3, 9.4 + (i / 4) as f32 * 2.4);
            let wag = 0.9 * (self.age * 8.0 + i as f32 * 2.0).sin() * self.pulse;
            c.limb(p, 1.4, p + vec2(wag, -4.0), 0.9, |_, side| round([inks[0], inks[1], inks[2]], side));
            c.shape(&[p + vec2(wag, -3.4), p + vec2(wag - 2.4, -7.2), p + vec2(wag + 2.4, -7.2)], inks[2]);
        }

        // He himself.
        let laugh = if self.mood == Mood::Laugh { (self.age * 26.0).sin() } else { 0.0 };
        let bob = (self.nod.x * 0.55).clamp(-2.0, 2.0) + 0.6 * laugh;
        let back = match self.mood {
            Mood::Laugh => 1.6,
            Mood::Surf => 2.2,
            _ => 1.6 * bend,
        };
        let fur = if self.raccoon { [ink(176, 182, 196), ink(126, 130, 148), ink(80, 82, 102)] } else { [ink(186, 130, 90), ink(138, 88, 64), ink(92, 56, 50)] };
        let hips = at(-1.5, 5.0);
        let neck = at(-2.0 + back, 15.0 + 0.4 * bob);
        if self.raccoon {
            let mut last = at(5.0, 10.0);
            for i in 0..5 {
                let k = i as f32 / 4.0;
                let q = at(6.0 + 6.0 * k, 11.0 + 9.0 * k + 1.5 * (self.age * 3.0 + k * 3.0).sin());
                c.limb(last, 2.0, q, 1.8, |_, side| if i % 2 == 0 { round(fur, side) } else { DARK });
                last = q;
            }
        }
        c.limb(hips, 6.2, neck, 4.2, |t, side| {
            let i = round(self.coat, side);
            if (side + 0.45).abs() < 0.13 && (t * 7.0).fract() < 0.45 { DARK } else { i }
        });
        c.limb(neck + vec2(-3.4, 0.4), 1.2, neck + vec2(3.4, 0.4), 1.2, |_, _| self.coat[0]);

        let head = neck + right * (-0.8 + 0.3 * back) + vec2(0.0, -5.4 - 0.7 * bob.max(0.0));
        for d in [-1.0f32, 1.0] {
            let e = head + vec2(d * 3.8 + 0.6, -3.4);
            c.disc(e, 1.8, fur[2]);
            c.put(e.x as i32, e.y as i32, if self.raccoon { CREAM[0] } else { fur[0] });
        }
        c.oval(head, 5.6, 5.0, |u, v| Some(if v > 0.55 || u > 0.7 { fur[2] } else if u + v < -0.5 { fur[0] } else { fur[1] }));
        let face = head + vec2(-1.5, 1.6);
        c.oval(face, 3.9, 2.8, |_, v| Some(CREAM[usize::from(v > 0.4)]));
        if self.raccoon {
            c.oval(head + vec2(-1.6, -0.9), 4.2, 1.5, |_, _| Some(ink(52, 48, 66)));
        }
        let (fx, fy) = (face.x as i32, face.y as i32);
        c.rect(fx - 2, fy - 2, 3, 2, DARK);
        // Whiskers, eyes and a mouth that tells what he thinks.
        for (dy, long) in [(0, 3), (2, 2)] {
            c.rect(fx - 4 - long, fy + dy, long, 1, CREAM[0]);
        }
        let shut = matches!(self.mood, Mood::Laugh) || self.age.rem_euclid(3.7) < 0.13;
        for dx in [-4, 2] {
            let (x, y) = (head.x as i32 + dx, head.y as i32 - 2);
            if shut {
                c.rect(x, y + 1, 2, 1, DARK);
            } else {
                let wide = i32::from(matches!(self.mood, Mood::Stare | Mood::Surf));
                c.rect(x - wide, y - wide, 2 + wide, 2 + wide, if self.raccoon { ink(255, 252, 240) } else { DARK });
                c.put(x, y, if self.raccoon { DARK } else { ink(255, 252, 240) });
            }
        }
        match self.mood {
            Mood::Laugh | Mood::Cheer => c.rect(fx - 2, fy + 1, 4, 2 + i32::from(self.pulse > 0.4), ink(150, 40, 56)),
            Mood::Stare | Mood::Surf => c.rect(fx - 1, fy + 1, 2, 2, ink(96, 30, 46)),
            Mood::Fish => c.rect(fx - 1, fy + 1, 2, 1, fur[2]),
        }
        self.draw_hat(c, head);

        // Arms last: rod, hat or applause.
        let (sl, sr) = (neck + vec2(-3.4, 2.6), neck + vec2(3.2, 2.8));
        let arm = |c: &mut Canvas, from: Vec2, to: Vec2| {
            let elbow = (from + to) * 0.5 + vec2(0.0, 1.6);
            c.limb(from, 1.9, elbow, 1.7, |_, side| round(self.coat, side));
            c.limb(elbow, 1.7, to, 1.4, |_, side| round(self.coat, side));
            c.disc(to, 1.7, fur[1]);
        };
        let grip = at(-9.5 + 2.6 * bend, 11.5 + 1.6 * bend + 0.5 * bob);
        let tip = grip + right * (-15.0 + 3.0 * bend) + vec2(0.0, -15.0 + 9.0 * bend);
        let rod = |c: &mut Canvas| {
            let mut last = grip + right * 4.0 + vec2(0.0, 3.6);
            for i in 0..=8 {
                let k = i as f32 / 8.0;
                let q = grip + (tip - grip) * k - vec2(0.0, (2.0 + 13.0 * bend) * k * (1.0 - k) * 2.0);
                c.line(last, q, if i < 4 { ink(132, 158, 74) } else { ink(196, 206, 110) });
                last = q;
            }
        };
        match self.mood {
            Mood::Fish => {
                rod(c);
                arm(c, sr, grip + right * 1.8);
                arm(c, sl, grip);
            }
            Mood::Laugh => {
                rod(c);
                arm(c, sl, grip);
                arm(c, sr, neck + vec2(-1.0, 7.0 + laugh));
            }
            Mood::Surf | Mood::Stare => {
                arm(c, sl, head + vec2(-6.0, -3.0));
                arm(c, sr, head + vec2(5.6, -3.4));
            }
            Mood::Cheer => {
                let up = 4.0 * self.pulse;
                arm(c, sl, neck + vec2(-7.5, -7.0 - up));
                arm(c, sr, neck + vec2(8.0, -7.0 - up));
            }
        }

        // Staves and hoops of the near side.
        let side = |y: f32| lerp(11.5, 14.5, ((y + 5.0) / 13.0).clamp(0.0, 1.0));
        c.poly(&[at(-14.5, 8.0), at(14.5, 8.0), at(11.5, -5.0), at(-11.5, -5.0)], |x, y| {
            let d = vec2(x as f32 + 0.5, y as f32 + 0.5) - at(0.0, 0.0);
            let (u, v) = (d.dot(right), -d.dot(vec2(-right.y, right.x)));
            let a = (u / side(v)).clamp(-0.999, 0.999).asin() / std::f32::consts::PI + 0.5;
            let hoop = (3.6..5.2).contains(&v) || (-3.0..-1.6).contains(&v);
            let gap = (a * 8.0).fract() < 0.14;
            Some(if hoop {
                IRON[usize::from(a > 0.62)]
            } else if gap {
                WOOD[3]
            } else {
                WOOD[if a < 0.30 { 0 } else if a < 0.68 { 1 } else { 2 }]
            })
        });
        c.limb(at(-14.0, 8.0), 0.9, at(14.0, 8.0), 0.9, |t, _| WOOD[usize::from(t > 0.55)]);
        tip
    }

    fn draw_hat(&self, c: &mut Canvas, head: Vec2) {
        let (off, turn) = self.hat.map_or((Vec2::ZERO, 0.0), |(p, _, turn)| (p, turn));
        let (s, k) = turn.sin_cos();
        let mid = head + vec2(0.4, -4.6) + off;
        let at = |x: f32, y: f32| mid + vec2(x * k - y * s, x * s + y * k);
        let hue = if self.raccoon { [ink(250, 220, 140), ink(226, 176, 92), ink(168, 112, 62)] } else { self.coat };
        c.limb(at(-2.8, -1.6), 2.9, at(2.4, -1.8), 3.1, |_, side| hue[if side < -0.2 { 0 } else { 1 }]);
        c.limb(at(-6.6, 0.8), 0.9, at(7.4, 1.6), 1.1, |_, side| hue[if side < 0.0 { 1 } else { 2 }]);
        c.line(at(-4.6, -0.4), at(4.8, -0.2), if self.raccoon { ink(206, 62, 62) } else { hue[2] });
    }
}
