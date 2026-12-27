//! Small encounters on the way that have nothing to do with the story. Nobody can tell which ones
//! will come, or when.

use egui::{vec2, Vec2};

use super::bits::Kind as Bit;
use super::life::sunk;
use super::World;
use crate::progress_bar::scene::rng::{hash, noise1};
use crate::tale::canvas::{dim, ink, mix_ink, shine, tone, Canvas, Ink};
use crate::tale::Tick;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum What {
    Bottle,
    Duck,
    Turtle,
    Ray,
    Balloon,
    Steamer,
    FlyingFish,
    Comet,
    Saucer,
    Crate,
    Birds,
    Submarine,
}

struct Passer {
    what: What,
    p: Vec2,
    v: Vec2,
    age: f32,
    seed: f32,
}

#[derive(Default)]
pub struct Passers {
    list: Vec<Passer>,
    pub wait: f32,
    last: Vec<What>,
}

/// Where a visitor is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    Air,
    Horizon,
    Below,
    Water,
}

impl What {
    fn place(self) -> Where {
        match self {
            What::Balloon | What::Comet | What::Saucer | What::Birds => Where::Air,
            What::Steamer => Where::Horizon,
            What::Turtle | What::Ray | What::Submarine => Where::Below,
            What::Bottle | What::Duck | What::FlyingFish | What::Crate => Where::Water,
        }
    }

    fn fits(self, w: &World) -> bool {
        let (open, night, rough) = (w.sea.now.front < 0.2, w.look.stars > 0.5, w.sea.now.swell > 0.3);
        match self {
            What::Turtle | What::Ray => open,
            What::Submarine => open && w.h - w.sea.line > 90.0,
            What::Balloon | What::Birds => !night && !rough,
            What::Steamer | What::Duck | What::Bottle => !rough,
            What::Comet => night && w.look.lid < 0.4,
            What::Saucer => night,
            What::FlyingFish | What::Crate => true,
        }
    }
}

const ALL: [What; 12] =
    [What::Bottle, What::Duck, What::Turtle, What::Ray, What::Balloon, What::Steamer, What::FlyingFish, What::Comet, What::Saucer, What::Crate, What::Birds, What::Submarine];

impl Passers {
    pub fn step(&mut self, w: &mut World, t: &Tick) {
        let dt = t.dt;
        self.wait -= dt;
        if self.wait <= 0.0 {
            self.wait = w.rng.range(6.0, 13.0);
            let fits: Vec<What> = ALL.into_iter().filter(|x| x.fits(w) && !self.last.contains(x) && (*x != What::Saucer || w.rng.chance(0.3))).collect();
            if !fits.is_empty() {
                let what = fits[w.rng.below(fits.len())];
                self.last.push(what);
                if self.last.len() > 6 {
                    self.last.remove(0);
                }
                self.add(what, w);
            }
        }
        let foam = tone(w.look.sea[5]);
        for i in 0..self.list.len() {
            let s = &mut self.list[i];
            s.age += dt;
            let age = s.age;
            match s.what {
                What::Bottle | What::Duck | What::Crate => {
                    s.p.x += (s.v.x - w.speed * 0.9) * dt;
                    s.p.y = w.sea.y(s.p.x.clamp(0.0, w.w));
                }
                What::FlyingFish => {
                    // Three of them, one jump after the other.
                    s.p += s.v * dt;
                    s.v.y += 120.0 * dt;
                    let y = w.sea.y(s.p.x.clamp(0.0, w.w));
                    if s.v.y > 0.0 && s.p.y > y {
                        s.p.y = y;
                        s.v.y = -(44.0 + 26.0 * hash((age * 9.0) as i32));
                        let at = s.p;
                        w.bits.splash(&mut w.rng, at, 3.0, 34.0, 7, foam);
                    }
                }
                What::Turtle | What::Ray | What::Submarine => {
                    s.p.x += (s.v.x - w.speed * 0.45) * dt;
                    s.p.y += 3.0 * noise1(age * 0.5 + s.seed * 9.0) * dt;
                    if s.what == What::Submarine && w.rng.rate(5.0, dt) {
                        let p = s.p + vec2(16.0, 0.0);
                        w.bits.add(Bit::Bubble, p, vec2(8.0, -8.0), 3.0, 1.0, ink(200, 230, 240));
                    }
                }
                What::Saucer if t.audio.drop > 0.0 && age < 6.0 => s.v.x *= 1.6,
                _ => {}
            }
            if s.what.place() == Where::Air || s.what == What::Steamer {
                s.p += s.v * dt;
            }
        }
        let wide = w.w;
        self.list.retain(|s| s.age < 70.0 && s.p.x > -70.0 && s.p.x < wide + 90.0);
    }

    fn add(&mut self, what: What, w: &mut World) {
        let seed = w.rng.unit();
        let from_left = w.rng.chance(0.35);
        let edge = if from_left { -26.0 } else { w.w + 26.0 };
        let dir = if from_left { 1.0 } else { -1.0 };
        let (p, v) = match what {
            What::Bottle | What::Duck | What::Crate => (vec2(w.w + 14.0, w.sea.line), vec2(-9.0 * w.rng.unit() - 6.0, 0.0)),
            What::FlyingFish => (vec2(w.w + 10.0, w.sea.line), vec2(-62.0, -60.0)),
            What::Turtle | What::Ray => (vec2(edge, w.rng.range(w.sea.line + 22.0, w.h - 34.0)), vec2(dir * w.rng.range(11.0, 18.0), 0.0)),
            What::Submarine => (vec2(-40.0, w.h - 46.0), vec2(26.0, 0.0)),
            What::Balloon => (vec2(edge, w.sea.horizon * w.rng.range(0.24, 0.55)), vec2(dir * 5.0, -0.5)),
            What::Birds => (vec2(edge, w.sea.horizon * w.rng.range(0.12, 0.40)), vec2(dir * 13.0, -0.6)),
            What::Steamer => (vec2(edge, 0.0), vec2(dir * 4.6, 0.0)),
            What::Comet => (vec2(w.w * w.rng.range(0.66, 1.0), w.sea.horizon * 0.08), vec2(-3.4, 1.1)),
            What::Saucer => (vec2(edge, w.sea.horizon * 0.34), vec2(dir * 24.0, 0.0)),
        };
        self.list.push(Passer { what, p, v, age: 0.0, seed });
    }

    pub fn draw(&self, c: &mut Canvas, w: &World, place: Where) {
        let look = &w.look;
        let lit = |i: Ink| if i[3] == crate::tale::canvas::GLOWING { i } else { tone(std::array::from_fn(|k| f32::from(i[k]) / 255.0 * look.tint[k])) };
        for s in self.list.iter().filter(|s| s.what.place() == place) {
            let (x, y) = (s.p.x as i32, s.p.y as i32);
            let t = s.age + s.seed * 20.0;
            let right = s.v.x > 0.0;
            match s.what {
                What::Bottle => {
                    let a = 0.5 + 0.3 * noise1(t * 1.4);
                    let d = vec2(a.cos(), -a.sin());
                    let foot = s.p + vec2(0.0, 1.0);
                    c.limb(foot, 2.3, foot + d * 5.0, 2.1, |k, side| lit(if k > 0.25 && k < 0.8 && side.abs() < 0.4 { ink(250, 236, 196) } else if side < 0.0 { ink(150, 224, 180) } else { ink(74, 160, 126) }));
                    c.limb(foot + d * 5.0, 1.0, foot + d * 8.0, 1.0, |k, _| lit(if k > 0.7 { ink(176, 120, 76) } else { ink(120, 200, 158) }));
                }
                What::Duck => {
                    let bob = noise1(t * 1.6) * 0.8;
                    let y = y + bob as i32;
                    let (a, b) = (lit(ink(255, 222, 74)), lit(ink(226, 160, 40)));
                    c.oval(vec2(s.p.x, y as f32 - 1.5), 5.0, 3.4, |_, v| Some(if v > 0.35 { b } else { a }));
                    c.disc(vec2(s.p.x - 3.0, y as f32 - 6.0), 2.7, a);
                    c.shape(&[vec2(s.p.x + 4.0, y as f32 - 2.0), vec2(s.p.x + 7.0, y as f32 - 5.0), vec2(s.p.x + 3.0, y as f32 - 4.0)], a);
                    c.rect(x - 8, y - 6, 3, 1, lit(ink(255, 130, 60)));
                    c.put(x - 4, y - 7, ink(30, 24, 36));
                }
                What::Crate => {
                    let tilt = (noise1(t * 1.1) * 1.5) as i32;
                    for i in 0..9 {
                        let dy = tilt * (i - 4) / 4;
                        for j in 0..7 {
                            let edge = i == 0 || i == 8 || j == 0 || i == j + 1;
                            c.put(x - 4 + i, y - 4 + j + dy, lit(if edge { ink(120, 78, 54) } else { ink(196, 140, 86) }));
                        }
                    }
                    // Somebody lives on it.
                    if s.seed > 0.5 {
                        c.oval(vec2(s.p.x + 1.0, y as f32 - 6.0), 3.0, 2.0, |_, _| Some(lit(ink(236, 90, 70))));
                        let snap = (t * 5.0).sin() > 0.0;
                        for d in [-1, 1] {
                            c.rect(x + 1 + d * 4, y - 8 - i32::from(snap), 2, 2, lit(ink(236, 90, 70)));
                        }
                        c.put(x, y - 9, ink(24, 18, 28));
                        c.put(x + 2, y - 9, ink(24, 18, 28));
                    }
                }
                What::FlyingFish => {
                    for i in 0..3 {
                        let p = s.p + vec2(13.0 * i as f32, 3.0 * noise1(t * 2.0 + i as f32 * 4.0) + 2.0 * i as f32);
                        let d = vec2(s.v.x, s.v.y).normalized();
                        c.limb(p - d * 3.0, 0.8, p + d * 3.0, 1.4, |_, side| lit(if side > 0.0 { ink(120, 170, 220) } else { ink(226, 240, 250) }));
                        c.shape(&[p, p + vec2(4.0, -4.5), p + vec2(6.0, -1.5)], lit(ink(190, 226, 246)));
                    }
                }
                What::Turtle => {
                    let f = if right { 1.0 } else { -1.0 };
                    let depth = s.p.y - w.sea.y(s.p.x.clamp(0.0, w.w));
                    let col = |i: Ink| sunk(i, look, depth * 0.55);
                    let beat = (t * 2.2).sin();
                    let (skin, shell) = (col(ink(150, 206, 130)), [col(ink(176, 186, 96)), col(ink(118, 128, 70)), col(ink(72, 84, 62))]);
                    for (dx, len, k) in [(5.0, 10.0, 1.0), (-5.0, 6.0, -1.0)] {
                        let root = s.p + vec2(dx * f, 2.0);
                        c.limb(root, 1.8, root + vec2(-len * 0.6 * f, len * 0.7 * beat * k), 0.9, |_, _| skin);
                    }
                    c.limb(s.p + vec2(8.0 * f, 0.0), 2.0, s.p + vec2(12.5 * f, -1.5), 2.4, |_, _| skin);
                    c.put((s.p.x + 13.0 * f) as i32, y - 2, ink(20, 24, 30));
                    c.oval(s.p, 9.5, 5.6, |u, v| {
                        let cell = ((u * 3.0 + 9.0) as i32 + (v * 2.0 + 9.0) as i32 * 3) % 2;
                        (v < 0.45).then(|| if v > 0.25 { col(ink(226, 214, 160)) } else { shell[(cell as usize + usize::from(u * f < -0.3)).min(2)] })
                    });
                }
                What::Ray => {
                    let f = if right { 1.0 } else { -1.0 };
                    let depth = s.p.y - w.sea.y(s.p.x.clamp(0.0, w.w));
                    let col = |i: Ink| sunk(i, look, depth * 0.6);
                    let flap = (t * 1.7).sin();
                    let (back, belly) = (col(ink(70, 92, 140)), col(ink(206, 222, 240)));
                    let nose = s.p + vec2(12.0 * f, 0.0);
                    let tail = s.p - vec2(10.0 * f, 0.0);
                    for (side, tone_) in [(1.0, belly), (-1.0f32, back)] {
                        let span = 6.0 + 11.0 * (0.4 + 0.6 * flap * side).abs();
                        let q = |x: f32, k: f32| s.p + vec2(x * f, side * span * k);
                        c.shape(&[nose, q(9.0, 0.22), q(4.0, 0.62), q(-3.0, 1.0), q(-4.0, 0.62), q(-7.0, 0.24), tail], tone_);
                    }
                    c.limb(nose - vec2(3.0 * f, 0.0), 1.8, tail, 1.0, |_, v| if v * f < 0.1 { back } else { belly });
                    c.line(tail, tail - vec2(17.0 * f, 3.0 * flap), back);
                    c.put((nose.x - 3.0 * f) as i32, y, ink(20, 24, 40));
                }
                What::Submarine => {
                    let depth = s.p.y - w.sea.y(s.p.x.clamp(0.0, w.w));
                    let col = |i: Ink| sunk(i, look, depth * 0.45);
                    c.limb(s.p - vec2(9.0, 0.0), 6.0, s.p + vec2(9.0, 0.0), 6.5, |_, v| col(if v < -0.45 { ink(255, 232, 120) } else if v > 0.5 { ink(196, 128, 40) } else { ink(248, 194, 60) }));
                    c.rect(x - 3, y - 11, 7, 6, col(ink(236, 170, 52)));
                    c.limb(s.p + vec2(1.0, -11.0), 0.8, s.p + vec2(1.0, -16.0), 0.8, |_, _| col(ink(120, 110, 120)));
                    c.rect(x + 1, y - 17, 3, 2, col(ink(120, 110, 120)));
                    for i in -1..=1 {
                        c.disc(s.p + vec2(7.0 * i as f32, 0.0), 2.4, col(ink(120, 96, 84)));
                        c.disc(s.p + vec2(7.0 * i as f32, 0.0), 1.6, shine(180, 246, 255));
                    }
                    let spin = (t * 16.0).sin();
                    c.limb(s.p + vec2(-16.0, -4.0 * spin), 1.0, s.p + vec2(-16.0, 4.0 * spin), 1.0, |_, _| col(ink(150, 120, 90)));
                    // Headlight.
                    for i in 0..26 {
                        let h = i as f32 * 0.34;
                        for dy in -(h as i32)..=h as i32 {
                            c.add(x + 16 + i, y + dy, shine(255, 246, 190), 0.16 * (1.0 - i as f32 / 26.0));
                        }
                    }
                }
                What::Balloon => {
                    let col = [ink(240, 88, 84), ink(250, 244, 230)];
                    let shade = |i: Ink, k: f32| mix_ink(lit(dim(i, k)), tone(look.haze), 0.28);
                    c.oval(s.p, 11.0, 12.5, |u, v| {
                        if v > 0.55 && u.abs() > 1.35 - v {
                            return None;
                        }
                        let stripe = ((u / (1.0 - v * v).max(0.05).sqrt()).clamp(-0.99, 0.99).asin() * 2.6 + 10.0).floor() as i32 & 1;
                        Some(shade(col[stripe as usize], 1.06 - 0.30 * (v - u * 0.5).max(0.0)))
                    });
                    for d in [-3, 3] {
                        c.line(s.p + vec2(d as f32 * 1.6, 10.5), s.p + vec2(d as f32 * 0.8, 17.0), shade(ink(96, 72, 70), 1.0));
                    }
                    c.rect(x - 3, y + 17, 7, 4, shade(ink(168, 112, 70), 1.0));
                    let fire = noise1(t * 6.0) > 0.0;
                    if fire {
                        c.put(x, y + 13, shine(255, 210, 110));
                        c.put(x, y + 14, shine(255, 150, 70));
                    }
                }
                What::Birds => {
                    // A flock in the shape of a V.
                    for i in 0..9 {
                        let k = (i + 1) / 2;
                        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                        let back = if right { -1.0 } else { 1.0 };
                        let p = s.p + vec2(back * 7.0 * k as f32, side * 3.4 * k as f32 + noise1(t + i as f32) * 1.4);
                        let f = ((t * 6.0 + i as f32 * 0.7).sin() * 1.8) as i32;
                        let i = mix_ink(lit(ink(52, 48, 70)), tone(look.haze), 0.35);
                        c.put(p.x as i32, p.y as i32, i);
                        for d in [-1, 1] {
                            c.put(p.x as i32 + d, p.y as i32 - f.signum(), i);
                            c.put(p.x as i32 + 2 * d, p.y as i32 - f, i);
                        }
                    }
                }
                What::Steamer => {
                    let y = w.sea.row(0.13) as i32;
                    let i = |c: Ink| mix_ink(lit(c), tone(look.haze), 0.45);
                    let f = if right { 1 } else { -1 };
                    for j in 0..4 {
                        c.rect(x - 11 + j, y - 4 + j, 23 - 2 * j, 1, i(if j == 0 { ink(236, 230, 226) } else { ink(120, 44, 52) }));
                    }
                    c.rect(x - 7, y - 8, 14, 4, i(ink(240, 236, 230)));
                    for k in 0..4 {
                        c.put(x - 6 + k * 3, y - 6, shine(255, 220, 130));
                    }
                    for k in [-3, 2] {
                        c.rect(x + k, y - 13, 3, 5, i(ink(214, 80, 66)));
                        c.rect(x + k, y - 13, 3, 1, i(ink(50, 44, 56)));
                    }
                    for k in 0..16 {
                        let age = (t * 0.35 + k as f32 / 16.0).fract();
                        let p = vec2(x as f32 - f as f32 * age * 34.0, y as f32 - 14.0 - 11.0 * age.sqrt() + 1.5 * noise1(k as f32 * 3.0 + t));
                        c.oval(p, 1.0 + 3.0 * age, 0.8 + 2.0 * age, |u, v| (u * u + v * v < 1.0 - age * 0.7).then(|| i(ink(196, 190, 200))));
                    }
                }
                What::Comet => {
                    let tail = vec2(0.93, -0.36);
                    for k in 0..46 {
                        let q = s.p + tail * k as f32;
                        let wide = 0.6 + k as f32 * 0.11;
                        for j in -(wide as i32)..=wide as i32 {
                            c.add(q.x as i32, q.y as i32 + j, shine(140, 200, 255), 0.5 * (1.0 - k as f32 / 46.0).powi(2) * (s.age * 0.5).min(1.0));
                        }
                    }
                    c.glow(s.p, 8.0, shine(190, 230, 255), 0.7);
                    c.disc(s.p, 1.5, shine(255, 255, 255));
                }
                What::Saucer => {
                    let p = s.p + vec2(0.0, 5.0 * (t * 2.0).sin());
                    let y = p.y as i32;
                    let sea = w.sea.horizon + 16.0;
                    // The beam looks for fish.
                    for row in y + 3..sea as i32 {
                        let k = (row - y) as f32 / (sea - p.y);
                        let half = 3.0 + 12.0 * k;
                        for dx in -(half as i32)..=half as i32 {
                            if crate::tale::canvas::bayer(x + dx, row) < 0.6 {
                                c.add(x + dx, row, shine(120, 255, 170), 0.16 * (1.0 - 0.5 * k));
                            }
                        }
                    }
                    c.oval(p - vec2(0.0, 2.0), 4.5, 4.0, |_, v| (v < 0.2).then_some(shine(150, 240, 255)));
                    c.oval(p, 11.0, 3.0, |_, v| Some(if v < 0.0 { ink(186, 192, 214) } else { ink(104, 108, 142) }));
                    for i in -3..=3 {
                        let on = ((t * 8.0) as i32 + i).rem_euclid(3) == 0;
                        c.put(x + i * 3, y + 1, if on { shine(255, 240, 120) } else { shine(255, 90, 110) });
                    }
                }
            }
        }
    }
}
