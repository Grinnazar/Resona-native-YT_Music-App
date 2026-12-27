//! The old man of the storm, as sailors painted him in the corners of their maps: a face of
//! clouds that blows at ships. And everything his wind carries along.

use egui::{vec2, Vec2};

use crate::progress_bar::scene::rng::{ease, hash, noise1, smoothstep, Rng, Spring};
use crate::tale::canvas::{bayer, dim, ink, mix_ink, shine, tone, Canvas, Grain, Ink, Lump, Relief};
use crate::tale::voyage::folk;
use crate::tale::voyage::look::Look;

const W: i32 = 168;
const H: i32 = 132;
/// Middle of the lips, of the eyes and of the crown in the picture of the face.
const LIPS: Vec2 = vec2(45.0, 84.0);
const EYES: [Vec2; 2] = [vec2(45.0, 55.0), vec2(77.0, 56.0)];
const CROWN: Vec2 = vec2(84.0, 14.0);

pub struct Giant {
    /// How much of him the clouds have shaped, 0..1.
    pub seen: f32,
    pub awake: f32,
    /// -1 = draws breath, 1 = blows.
    pub breath: f32,
    pub angry: f32,
    /// Laughs at us, 0..1.
    pub fun: f32,
    pub hat: bool,
    /// His eyes flash with the lightning.
    pub spark: f32,
    cheeks: Spring,
    jaw: Spring,
    time: f32,
    /// Where he looks: up to one pixel each way.
    look: Vec2,
    forms: Vec<Relief>,
}

fn lumps(puffed: f32) -> Vec<Lump> {
    let mut list = Vec::new();
    let mut l = |x: f32, y: f32, rx: f32, ry: f32, z: f32| list.push(Lump { at: vec2(x, y), rx, ry, z });
    // Skull and the heavy forehead.
    l(88.0, 58.0, 44.0, 38.0, -14.0);
    l(62.0, 38.0, 25.0, 15.0, 4.0);
    l(47.0, 45.0, 12.0, 6.0, 15.0);
    l(74.0, 45.0, 17.0, 6.5, 17.0);
    // Nose: bridge, bulb and a nostril.
    l(55.0, 56.0, 6.5, 10.0, 15.0);
    l(49.0, 65.0, 11.0, 8.0, 21.0);
    l(59.0, 68.0, 6.0, 5.0, 17.0);
    // Cheeks swell like sails.
    l(86.0, 74.0, 17.0 + 7.0 * puffed, 13.0 + 8.0 * puffed, 11.0 + 10.0 * puffed);
    l(33.0, 72.0, 6.0 + 4.0 * puffed, 8.0 + 4.0 * puffed, 4.0 + 6.0 * puffed);
    l(76.0, 65.0, 10.0, 5.0, 11.0);
    // Moustache in two waves.
    for (x, y, r) in [(58.0, 76.5, 7.0), (68.0, 79.0, 8.0), (79.0, 84.0, 7.0), (89.0, 90.0, 5.5)] {
        l(x, y, r * 1.25, r * 0.75, 20.0);
    }
    l(37.0, 76.5, 6.0, 4.0, 16.0);
    l(30.0, 80.0, 4.5, 3.2, 12.0);
    // Chin and a beard that turns into weather.
    l(52.0, 101.0, 14.0, 9.0, 8.0);
    for (x, y, r) in [
        (40.0, 108.0, 8.0),
        (66.0, 109.0, 12.0),
        (52.0, 116.0, 10.0),
        (84.0, 106.0, 13.0),
        (76.0, 119.0, 12.0),
        (100.0, 113.0, 14.0),
        (118.0, 106.0, 13.0),
        (112.0, 121.0, 11.0),
        (134.0, 112.0, 11.0),
        (149.0, 117.0, 8.0),
    ] {
        l(x, y, r * 1.3, r * 0.8, 6.0);
    }
    // Curls: the wind combs them back.
    for (x, y, r) in [
        (48.0, 26.0, 9.0),
        (60.0, 18.0, 11.0),
        (76.0, 13.0, 12.0),
        (94.0, 12.0, 13.0),
        (111.0, 18.0, 13.0),
        (125.0, 29.0, 14.0),
        (133.0, 44.0, 14.0),
        (134.0, 61.0, 14.0),
        (130.0, 77.0, 13.0),
        (125.0, 92.0, 13.0),
        (147.0, 36.0, 9.0),
        (151.0, 53.0, 9.0),
        (149.0, 70.0, 10.0),
        (145.0, 88.0, 10.0),
        (110.0, 40.0, 13.0),
        (114.0, 58.0, 12.0),
    ] {
        l(x, y, r * 1.12, r * 0.95, 7.0);
    }
    // An ear between them.
    l(106.0, 62.0, 6.0, 9.0, 12.0);
    list
}

impl Giant {
    pub fn new() -> Self {
        let bump = |x: i32, y: i32| 1.1 * noise1(x as f32 * 0.17 + 2.6 * noise1(y as f32 * 0.12)) + 0.7 * noise1(y as f32 * 0.31 + 40.0);
        let forms = [0.0, 0.5, 1.0].map(|p| Relief::new(W, H, 3.0, &lumps(p), bump)).into();
        Self {
            seen: 0.0,
            awake: 0.0,
            breath: 0.0,
            angry: 0.0,
            fun: 0.0,
            hat: false,
            spark: 0.0,
            cheeks: Spring::default(),
            jaw: Spring::default(),
            time: 0.0,
            look: Vec2::ZERO,
            forms,
        }
    }

    /// `bass` moves his cheeks, `at` is where he looks, seen from his eyes.
    pub fn step(&mut self, dt: f32, bass: f32, at: Vec2) {
        self.time += dt;
        self.spark *= (-dt / 0.28).exp();
        let puff = self.breath.max(0.0);
        self.cheeks.step(puff * (0.65 + 0.5 * bass) + 0.25 * self.fun * bass, 3.4, 0.36, dt);
        let open = if self.breath < 0.0 { -0.9 * self.breath } else if puff > 0.1 { 0.30 } else { 0.14 * self.seen + self.fun * (0.35 + 0.75 * bass) };
        self.jaw.step(open, 4.2, 0.5, dt);
        let to = at.normalized() * vec2(1.6, 1.0);
        ease(&mut self.look.x, to.x, 0.25, dt);
        ease(&mut self.look.y, to.y, 0.25, dt);
    }

    /// Where his lips are when the picture of him stands at `at`.
    pub fn lips(at: Vec2) -> Vec2 {
        at + LIPS + vec2(-4.0, 1.0)
    }

    pub fn eyes(at: Vec2) -> Vec2 {
        at + (EYES[0] + EYES[1]) * 0.5
    }

    pub fn crown(at: Vec2) -> Vec2 {
        at + CROWN
    }

    pub fn draw(&self, c: &mut Canvas, look: &Look, at: Vec2, flash: f32) {
        if self.seen <= 0.01 {
            return;
        }
        let g = Grain::get();
        let t = self.time;
        let puff = self.cheeks.x.clamp(0.0, 1.0);
        let form = &self.forms[(puff * 2.0).round() as usize];
        let (ox, oy) = (at.x.round() as i32, at.y.round() as i32);
        let from = |k: usize, d: f32| tone(look.clouds[k].map(|v| v * d));
        // Seven steps from the belly of a cloud to its edge.
        let ramp = [from(3, 0.58), from(3, 0.86), from(2, 0.86), from(2, 1.06), from(1, 1.02), from(0, 1.02), from(0, 1.25)];
        let blue = shine(206, 226, 255);
        // The light comes from above on our side, lightning from below.
        let sun = [-0.52, -0.62, 0.58];
        let fire = [-0.80, 0.42, 0.42];
        for y in 0..H {
            for x in 0..W {
                // The clouds he is made of never stand still.
                let (u, v) = (x as f32, y as f32);
                let wob = 1.4 + 2.2 * smoothstep(96.0, 160.0, u) + 2.0 * smoothstep(100.0, 130.0, v);
                let sx = x + (wob * (g.at((v * 1.7 + t * 13.0) as i32, 11) - 0.5) * 2.0).round() as i32;
                let sy = y + (wob * 0.7 * (g.at((u * 1.7 - t * 11.0) as i32, 73) - 0.5) * 2.0).round() as i32;
                let Some(l) = form.light(sx, sy, sun) else { continue };
                let n = g.at((u * 1.1 + t * 7.0) as i32, (v * 1.5) as i32);
                let edge = smoothstep(150.0, 128.0, u + 14.0 * (n - 0.5)) * smoothstep(131.0, 118.0, v + 9.0 * (n - 0.5));
                if self.seen * 1.45 * edge < 0.55 * n + 0.45 * bayer(x, y) + 0.05 {
                    continue;
                }
                let lit = 0.40 + 0.50 * l + 0.16 * (n - 0.5) - 0.0016 * v;
                let i = ((lit * 7.0 + (bayer(x, y) - 0.5) * 0.9).floor().clamp(0.0, 6.0)) as usize;
                let mut col = ramp[i];
                if flash > 0.02 {
                    let f = form.light(sx, sy, fire).unwrap_or(0.0).max(0.0);
                    col = mix_ink(col, blue, (f * f * 1.1 * flash).min(0.85));
                }
                c.put(ox + x, oy + y, col);
            }
        }
        if self.seen > 0.55 {
            self.draw_face(c, look, vec2(ox as f32, oy as f32), &ramp);
        }
    }

    fn draw_face(&self, c: &mut Canvas, look: &Look, at: Vec2, ramp: &[Ink; 7]) {
        let t = self.time;
        let deep = dim(ramp[0], 0.42);
        let open = self.awake * if hash((t * 5.0) as i32) > 0.96 { 0.1 } else { 1.0 };
        for (k, eye) in EYES.into_iter().enumerate() {
            let (rx, ry) = ([6.0, 9.0][k], [5.0, 6.0][k]);
            let mid = at + eye;
            // The hollow, and in it something that is not a cloud.
            c.oval(mid, rx + 2.0, ry + 0.5, |u, v| (u * u + v * v < 0.86).then_some(ramp[0]));
            if open > 0.12 {
                let tilt = self.angry * 0.55;
                let lid = 1.0 - 1.25 * open + 0.45 * self.fun;
                let hot = mix_ink(shine(255, 226, 120), shine(236, 248, 255), self.spark.min(1.0));
                c.oval(mid, rx, ry, |u, v| {
                    // The upper lid hangs lower on the inside when he is angry.
                    let inner = if k == 0 { u } else { -u };
                    if v < -1.0 + lid.max(0.0) * 1.3 + tilt * (0.5 + 0.5 * inner) || v > 0.80 - 0.45 * self.fun {
                        return Some(deep);
                    }
                    Some(if u * u + v * v > 0.66 { dim(hot, 0.72) } else { hot })
                });
                let pupil = mid + self.look * vec2(rx * 0.30, ry * 0.26);
                c.oval(pupil, 1.9 + 0.4 * k as f32, 2.8, |_, _| Some(deep));
                c.put(pupil.x as i32 - 1, pupil.y as i32 - 2, shine(255, 255, 255));
                c.glow(mid, 15.0 + 9.0 * self.spark, hot, (0.16 + 0.55 * self.spark) * open);
            } else {
                // Asleep: a soft line.
                for dx in -(rx as i32)..=rx as i32 {
                    let y = mid.y + 2.0 - 0.030 * (dx * dx) as f32;
                    c.put(mid.x as i32 + dx, y as i32, deep);
                    c.put(mid.x as i32 + dx, y as i32 - 1, ramp[1]);
                }
            }
            // Bushy brows.
            let lift = 2.6 * self.fun - 1.2 * self.angry + 1.4 * (1.0 - self.awake) * -0.3;
            let (a, b) = if k == 0 { (vec2(8.0, -7.0), vec2(-9.0, -6.0)) } else { (vec2(-10.0, -7.0), vec2(15.0, -8.0)) };
            let (a, b) = (a + vec2(0.0, 5.0 * self.angry - lift), b + vec2(0.0, -2.0 * self.angry - lift));
            for i in 0..=6 {
                let u = i as f32 / 6.0;
                let p = mid + a + (b - a) * u + vec2(0.0, -2.6 * (u * std::f32::consts::PI).sin() + 0.8 * noise1(t * 1.6 + i as f32 * 2.0 + k as f32 * 9.0));
                let r = 3.4 - 1.5 * (u - 0.45).abs();
                c.disc(p + vec2(0.6, 1.2), r, ramp[2]);
                c.disc(p, r * 0.9, ramp[5]);
                c.disc(p - vec2(0.8, 0.9), r * 0.45, ramp[6]);
            }
        }
        // The mouth: a line, an O that swallows the wind, or lips that blow.
        let o = self.jaw.x.clamp(0.0, 1.2);
        let mid = at + LIPS;
        let (rx, ry) = if self.breath > 0.15 { (4.6, 4.2) } else { (5.0 + 3.6 * o + 5.0 * self.fun, 1.0 + 8.5 * o) };
        let mid = if self.breath > 0.15 { mid + vec2(-3.0, 1.0) } else { mid + vec2(2.0 * self.fun, 0.0) };
        for i in 0..18 {
            let a = i as f32 / 18.0 * std::f32::consts::TAU;
            let p = mid + vec2(a.cos() * (rx + 1.7), a.sin() * (ry + 1.5));
            let v = 0.5 - 0.5 * a.sin() - 0.25 * a.cos();
            c.disc(p, 2.0, ramp[(2.0 + 3.4 * v).clamp(0.0, 6.0) as usize]);
        }
        c.oval(mid, rx, ry.max(1.0), |_, v| Some(if v > 0.35 && self.fun > 0.3 { tone(look.clouds[2]) } else { deep }));
        if self.fun > 0.3 && ry > 3.0 {
            // Two teeth, that is all.
            c.rect((mid.x - 3.0) as i32, (mid.y - ry + 0.5) as i32, 3, 2, ramp[6]);
            c.rect((mid.x + 2.0) as i32, (mid.y - ry + 0.5) as i32, 2, 2, ramp[6]);
        }
        if self.hat {
            folk::draw_hat(c, at + CROWN + vec2(-14.0, -2.0 + 1.2 * self.cheeks.x), -0.24, 1.0);
        }
    }

    /// Wind as the old maps show it: lines with a curl at their end. It comes out of his mouth, or
    /// goes back into it.
    pub fn draw_wind(&self, c: &mut Canvas, at: Vec2, force: f32) {
        let blow = self.breath;
        if blow.abs() < 0.12 || self.seen < 0.6 {
            return;
        }
        let from = Self::lips(at);
        let t = self.time;
        let white = shine(232, 242, 255);
        for i in 0..11 {
            let r = hash(i * 13 + 5);
            let spread = -0.34 + 0.075 * i as f32;
            let long = (118.0 + 120.0 * r) * (0.55 + 0.45 * force);
            let curl = if i % 3 == 1 { 6.0 + 7.0 * r } else { 0.0 };
            let dir = if i < 5 { 1.0 } else { -1.0 };
            let mut last: Option<Vec2> = None;
            let steps = 40 + if curl > 0.0 { 16 } else { 0 };
            for k in 0..steps {
                let s = k as f32 / 40.0;
                let p = if s <= 1.0 {
                    let x = -long * s;
                    from + vec2(x, 0.4 * i as f32 - 2.0 + long * spread * s + 5.0 * noise1(s * 3.0 - t * 2.2 + i as f32 * 5.0) * s)
                } else {
                    // The curl.
                    let end = from + vec2(-long, 0.4 * i as f32 - 2.0 + long * spread + 5.0 * noise1(3.0 - t * 2.2 + i as f32 * 5.0));
                    let a = (s - 1.0) * 14.0;
                    let q = curl * (1.0 - (s - 1.0) / 0.42).max(0.0);
                    end + vec2(-a.sin() * q, (curl - a.cos() * q) * dir)
                };
                let run = (s * 1.15 + if blow > 0.0 { -t * 1.9 } else { t * 1.6 } + r).rem_euclid(1.0);
                let a = blow.abs() * smoothstep(0.0, 0.12, s) * if s > 1.0 { 0.9 } else { 1.0 };
                if let Some(q) = last.filter(|_| run < 0.42 + 0.2 * force) {
                    c.walk(q, p, |c, x, y| c.mix(x, y, white, 0.62 * a * (1.0 - run)));
                }
                last = Some(p);
            }
        }
    }
}

/// What the wind has picked up somewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum What {
    Cow,
    House,
    Umbrella,
    Barrel,
    Palm,
    Fish,
    Chair,
    Laundry,
}

const ALL: [What; 8] = [What::Cow, What::House, What::Umbrella, What::Barrel, What::Palm, What::Fish, What::Chair, What::Laundry];

/// How big they are compared with the measures below.
const SIZE: f32 = 1.35;

struct Flyer {
    what: What,
    p: Vec2,
    v: Vec2,
    turn: f32,
    spin: f32,
    age: f32,
    seed: f32,
}

#[derive(Default)]
pub struct Flyers {
    list: Vec<Flyer>,
    order: Vec<What>,
    wait: f32,
}

impl Flyers {
    pub fn step(&mut self, dt: f32, rng: &mut Rng, w: f32, horizon: f32, wind: f32, more: bool) {
        self.wait -= dt;
        if more && self.wait <= 0.0 {
            self.wait = rng.range(1.5, 3.2);
            if self.order.is_empty() {
                self.order = ALL.to_vec();
            }
            let what = self.order.swap_remove(rng.below(self.order.len()));
            let p = vec2(w + 24.0, horizon * rng.range(0.25, 0.95));
            self.list.push(Flyer { what, p, v: vec2(-rng.range(46.0, 74.0), rng.signed() * 6.0), turn: rng.range(0.0, 6.0), spin: rng.signed() * 2.6, age: 0.0, seed: rng.unit() });
        }
        for f in &mut self.list {
            f.age += dt;
            f.p += f.v * (0.5 + 0.5 * wind) * dt + vec2(0.0, 26.0 * noise1(f.age * 0.9 + f.seed * 80.0)) * dt;
            f.turn += f.spin * dt * (0.6 + 0.8 * wind);
        }
        self.list.retain(|f| f.p.x > -40.0);
    }

    pub fn draw(&self, c: &mut Canvas, look: &Look) {
        for f in &self.list {
            let (s, k) = f.turn.sin_cos();
            let at = |x: f32, y: f32| f.p + vec2(x * k - y * s, x * s + y * k) * SIZE;
            let lit = |i: Ink| tone(std::array::from_fn(|j| f32::from(i[j]) / 255.0 * look.tint[j].max(0.62)));
            let limb = |c: &mut Canvas, a: Vec2, ra: f32, b: Vec2, rb: f32, i: Ink| {
                let i = lit(i);
                c.limb(a, ra * SIZE, b, rb * SIZE, |_, v| if v > 0.4 { dim(i, 0.74) } else { i });
            };
            let t = f.age;
            match f.what {
                What::Cow => {
                    let (white, dark) = (ink(244, 240, 234), ink(58, 48, 58));
                    for (i, x) in [-6.5f32, -4.5, 4.0, 6.0].into_iter().enumerate() {
                        let swing = 2.6 * (t * 5.0 + i as f32 * 1.9).sin();
                        limb(c, at(x, 3.0), 1.3, at(x + swing, 9.0), 1.0, if i % 2 == 0 { white } else { dim(white, 0.8) });
                        c.disc(at(x + swing, 9.4), 1.0, lit(dark));
                    }
                    let (l, d) = (lit(white), lit(dark));
                    c.limb(at(-6.5, 0.0), 4.6 * SIZE, at(6.0, -0.6), 4.8 * SIZE, |u, v| {
                        let spot = noise1(u * 5.0 + 3.0) + 0.8 * noise1(v * 2.4 + u * 2.0 + 9.0);
                        if spot > 0.25 { d } else if v > 0.55 { dim(l, 0.8) } else { l }
                    });
                    c.oval(at(-1.0, 4.6), 2.2 * SIZE, 1.6 * SIZE, |_, _| Some(lit(ink(248, 170, 170))));
                    limb(c, at(-10.0, -2.0), 0.7, at(-13.0, 3.0 + 2.0 * (t * 7.0).sin()), 0.9, dark);
                    limb(c, at(8.0, -3.0), 3.0, at(11.5, -4.5), 2.8, white);
                    limb(c, at(12.6, -3.8), 1.9, at(13.8, -3.2), 1.9, ink(248, 176, 176));
                    for d in [-1.0f32, 1.0] {
                        limb(c, at(9.8 + d * 1.6, -7.0), 0.7, at(9.8 + d * 2.8, -9.4), 0.5, ink(236, 216, 170));
                    }
                    let e = at(11.6, -5.4);
                    c.put(e.x as i32, e.y as i32, ink(20, 16, 24));
                }
                What::House => {
                    // A very small one with a heart in the door.
                    let (wood, roof) = (lit(ink(176, 122, 84)), lit(ink(186, 74, 66)));
                    c.shape(&[at(-5.5, -6.0), at(5.5, -6.0), at(5.5, 9.0), at(-5.5, 9.0)], wood);
                    for x in [-2.0f32, 2.0] {
                        c.line(at(x, -5.0), at(x, 8.5), dim(wood, 0.78));
                    }
                    c.shape(&[at(-3.4, -2.6), at(3.4, -2.6), at(3.4, 9.0), at(-3.4, 9.0)], dim(wood, 0.72));
                    c.disc(at(-0.8, 0.6), 1.2, lit(ink(60, 40, 46)));
                    c.disc(at(0.9, 0.6), 1.2, lit(ink(60, 40, 46)));
                    c.shape(&[at(-1.9, 1.2), at(2.0, 1.2), at(0.0, 3.4)], lit(ink(60, 40, 46)));
                    c.shape(&[at(-8.0, -5.4), at(0.0, -11.0), at(8.0, -5.4)], roof);
                    c.line(at(-8.0, -5.4), at(8.0, -5.4), dim(roof, 0.7));
                }
                What::Umbrella => {
                    let (a, b) = (lit(ink(232, 72, 72)), lit(ink(248, 240, 224)));
                    let rim: Vec<Vec2> = (0..=8).map(|i| { let q = std::f32::consts::PI * (1.0 + i as f32 / 8.0); at(q.cos() * 10.0, q.sin() * 9.0) }).collect();
                    for i in 0..8 {
                        c.shape(&[at(0.0, 0.6), rim[i], rim[i + 1]], if i % 2 == 0 { a } else { b });
                    }
                    c.line(at(0.0, -9.0), at(0.0, 9.0), lit(ink(96, 70, 66)));
                    c.line(at(0.0, 9.0), at(2.0, 10.0), lit(ink(96, 70, 66)));
                    c.line(at(2.0, 10.0), at(3.2, 8.0), lit(ink(96, 70, 66)));
                }
                What::Barrel => {
                    limb(c, at(-4.5, 0.0), 4.4, at(4.5, 0.0), 4.4, ink(168, 112, 74));
                    for x in [-4.0f32, 0.0, 4.0] {
                        c.line(at(x, -4.6), at(x, 4.6), lit(ink(92, 86, 100)));
                    }
                }
                What::Palm => {
                    limb(c, at(0.0, 12.0), 1.6, at(1.6, 0.0), 1.3, ink(150, 104, 76));
                    limb(c, at(1.6, 0.0), 1.3, at(0.4, -8.0), 1.1, ink(164, 116, 82));
                    for i in 0..7 {
                        let a = i as f32 / 7.0 * std::f32::consts::TAU + 0.3 * (t * 4.0 + i as f32).sin();
                        let (x, y) = (a.cos() * 8.0, a.sin() * 5.0);
                        limb(c, at(0.4, -8.0), 1.2, at(0.4 + x * 0.6, -9.5 + y * 0.6), 1.3, ink(86, 158, 88));
                        limb(c, at(0.4 + x * 0.6, -9.5 + y * 0.6), 1.2, at(0.4 + x, -7.0 + y), 0.6, ink(66, 128, 80));
                    }
                }
                What::Fish => {
                    for i in 0..4 {
                        let o = vec2(9.0 * hash(i * 3 + 1) - 4.0, 13.0 * hash(i * 3 + 2) - 6.0) + vec2(0.0, 2.0 * (t * 6.0 + i as f32 * 2.0).sin());
                        let d = if i % 2 == 0 { 1.0 } else { -1.0 };
                        let bend = 1.6 * (t * 17.0 + i as f32).sin();
                        limb(c, at(o.x - 2.5 * d, o.y), 1.0, at(o.x + 2.5 * d, o.y + bend * 0.4), 1.7, ink(150, 190, 216));
                        c.shape(&[at(o.x - 2.5 * d, o.y), at(o.x - 5.5 * d, o.y - 2.0 + bend), at(o.x - 5.5 * d, o.y + 2.0 + bend)], lit(ink(110, 150, 186)));
                    }
                }
                What::Chair => {
                    let wood = ink(196, 146, 96);
                    limb(c, at(-3.5, -9.0), 0.8, at(-3.5, 8.0), 0.8, wood);
                    limb(c, at(4.0, 0.0), 0.8, at(4.0, 8.0), 0.8, wood);
                    c.shape(&[at(-4.0, -1.0), at(5.0, -1.0), at(5.0, 1.0), at(-4.0, 1.0)], lit(ink(226, 176, 116)));
                    for y in [-8.0f32, -5.0] {
                        limb(c, at(-3.5, y), 0.7, at(-1.0, y + 0.6), 0.7, wood);
                    }
                }
                What::Laundry => {
                    // Somebody's washing line with everything on it.
                    let line = |x: f32| at(x, 3.0 * (x * 0.16 + t * 4.0).sin());
                    for i in -10..10 {
                        c.line(line(i as f32 * 1.4), line((i + 1) as f32 * 1.4), lit(ink(214, 206, 196)));
                    }
                    for (i, col) in [ink(240, 240, 246), ink(238, 104, 96), ink(120, 176, 226)].into_iter().enumerate() {
                        let x = -9.0 + 8.4 * i as f32;
                        let (a, b) = (line(x), line(x + 5.0));
                        let flap = vec2(3.0 * (t * 9.0 + i as f32 * 2.0).sin(), 0.0);
                        let down = at(0.0, 8.0) - at(0.0, 0.0);
                        c.shape(&[a, b, b + down + flap, a + down + flap * 0.8], lit(col));
                        c.line(a + down * 0.5 + flap * 0.4, b + down * 0.5 + flap * 0.4, lit(dim(col, 0.82)));
                    }
                }
            }
        }
    }
}
