//! What floats by close to us when the sea is rough: a bell buoy, fins, a turtle with an island on
//! its back, an octopus at the piano... Everything rides on the front waves and has an ear for the
//! music.

use egui::{vec2, Vec2};

use super::bits::Kind as Bit;
use super::land::{hut, light, Palm};
use super::World;
use crate::progress_bar::scene::rng::{ease, hash, noise1, smoothstep, Spring};
use crate::tale::canvas::{bayer, ink, mix_ink, shine, tone, Canvas, Ink};
use crate::tale::Tick;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Buoy,
    Barrel,
    Sharks,
    Island,
    Pianist,
    Crab,
    Duck,
    Fluke,
}

const ALL: [What; 8] = [What::Buoy, What::Barrel, What::Sharks, What::Island, What::Pianist, What::Crab, What::Duck, What::Fluke];

/// How far below the crest of its wave something floats, and how much faster than at the ship the
/// water there passes by.
const DEPTH: [f32; 2] = [5.0, 9.0];
const SCALE: [f32; 2] = [1.55, 2.2];
/// The sheet things are drawn on, and the place of the waterline on it.
const SHEET: (i32, i32) = (116, 104);
const FOOT: Vec2 = vec2(58.0, 78.0);

struct Thing {
    what: What,
    lane: usize,
    x: f32,
    y: f32,
    /// Its own speed on the screen.
    v: f32,
    age: f32,
    seed: f32,
    tilt: Spring,
    /// A bell, a head: whatever the drums set swinging.
    swing: Spring,
    /// Seconds since it began something (a leap, a slap on the water).
    act: Option<f32>,
    palm: Option<Palm>,
}

#[derive(Default)]
pub struct Drift {
    list: Vec<Thing>,
    wait: f32,
    last: Vec<What>,
    voices: [f32; 32],
    pulse: f32,
}

/// Turns the space of a thing (x along, y up from the waterline) into places on the sheet.
struct Frame {
    x: Vec2,
    up: Vec2,
}

impl Frame {
    fn new(tilt: f32) -> Self {
        let (s, c) = tilt.sin_cos();
        Self { x: vec2(c, s), up: vec2(s, -c) }
    }

    fn at(&self, x: f32, y: f32) -> Vec2 {
        FOOT + self.x * x + self.up * y
    }
}

impl Drift {
    /// Brings a certain thing now, for tests and pictures.
    pub fn bring(&mut self, what: What, w: &mut World) {
        let lane = usize::from(!matches!(what, What::Barrel | What::Sharks | What::Crab));
        let seed = w.rng.unit();
        let from = if what == What::Sharks { -40.0 } else { w.w + 46.0 };
        let v = match what {
            What::Sharks => 64.0,
            What::Island => 9.0,
            _ => w.rng.range(-10.0, 2.0),
        };
        let palm = (what == What::Island).then(|| Palm::new(vec2(-9.0, 15.0), 27.0, -0.22, &mut w.rng));
        // A tail comes up where there is nothing in front of it.
        let side = if w.rng.chance(0.4) { w.left() } else { w.right() };
        let x = if what == What::Fluke { side + 14.0 * w.rng.signed() } else { from };
        self.list.push(Thing { what, lane, x, y: w.h, v, age: 0.0, seed, tilt: Spring::default(), swing: Spring::default(), act: None, palm });
    }

    pub fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        for (v, band) in self.voices.iter_mut().zip(a.bands) {
            ease(v, band, if band > *v { 0.03 } else { 0.20 }, dt);
        }
        self.pulse = (self.pulse * (-dt / 0.2).exp()).max(if a.beat || a.kick { 1.0 } else { 0.0 });
        let rough = w.sea.now.front;
        if rough > 0.6 && w.want.front > 0.5 {
            self.wait -= dt;
            if self.wait <= 0.0 && self.list.len() < 3 {
                self.wait = w.rng.range(3.6, 6.4);
                let fits: Vec<What> = ALL.into_iter().filter(|k| !self.last.contains(k) && (*k != What::Duck || w.rng.chance(0.4))).collect();
                if !fits.is_empty() {
                    let what = fits[w.rng.below(fits.len())];
                    self.last.push(what);
                    if self.last.len() > 5 {
                        self.last.remove(0);
                    }
                    self.bring(what, w);
                }
            }
        }
        let foam = tone(w.look.sea[5]);
        let pulse = self.pulse;
        for s in &mut self.list {
            s.age += dt;
            let drift = (w.speed * SCALE[s.lane] * 0.8).max(24.0);
            if s.what != What::Fluke {
                s.x += (s.v - drift) * dt;
            }
            let half = if s.lane == 0 { 10.0 } else { 20.0 };
            let y = w.sea.front_y(s.x, s.lane) * 0.5 + 0.25 * (w.sea.front_y(s.x - half, s.lane) + w.sea.front_y(s.x + half, s.lane));
            let slope = (w.sea.front_y(s.x + half, s.lane) - w.sea.front_y(s.x - half, s.lane)) / (2.0 * half);
            s.y = y + DEPTH[s.lane] + (1.0 - rough) * 90.0;
            s.tilt.step(slope.atan() * 0.8 + 0.05 * noise1(s.age * 1.1 + s.seed * 30.0), 0.8, 0.35, dt);
            if a.kick {
                s.swing.v += 4.5 * a.bass * if s.swing.x > 0.0 { -1.0 } else { 1.0 };
            }
            s.swing.step(-s.tilt.x * 0.6, 1.1, 0.10, dt);
            let on = s.x > 0.0 && s.x < w.w;
            match s.what {
                What::Pianist if on && (a.beat || a.snare) => {
                    let hue = [shine(255, 214, 120), shine(150, 236, 255), shine(255, 150, 200), shine(170, 255, 170)][w.rng.below(4)];
                    let p = vec2(s.x + w.rng.range(-20.0, 20.0), s.y - 34.0);
                    w.bits.add(Bit::Note, p, vec2(w.rng.signed() * 8.0, -26.0), 2.2, 1.0, hue);
                }
                What::Sharks => {
                    if w.rng.rate(16.0, dt) && on {
                        let p = vec2(s.x + 6.0, s.y - 1.0);
                        w.bits.add(Bit::Drop, p, vec2(-14.0, -12.0 * w.rng.unit()), 0.7, 1.0, foam);
                    }
                    let free = (s.x - w.left()).abs() < 40.0 || (s.x - w.right() + 30.0).abs() < 40.0;
                    if s.act.is_none() && free && s.age > 1.0 && (a.drop > 0.0 || a.kick && w.rng.chance(0.7)) {
                        s.act = Some(0.0);
                        let at = vec2(s.x, s.y - 2.0);
                        w.bits.splash(&mut w.rng, at, 8.0, 100.0, 26, foam);
                    }
                }
                What::Fluke => {
                    if s.act.is_none() && s.age > 0.6 && (a.kick || s.age > 3.0) {
                        s.act = Some(0.0);
                    }
                    if let Some(k) = s.act {
                        let at = |dx: f32| vec2(s.x + dx, s.y - 3.0);
                        if k < 0.7 && w.rng.rate(50.0, dt) {
                            let dx = w.rng.signed() * 16.0;
                            w.bits.splash(&mut w.rng, at(dx), 4.0, 60.0, 4, foam);
                        }
                        if k < SLAP && k + dt >= SLAP {
                            for i in 0..5 {
                                w.bits.splash(&mut w.rng, at(-24.0 + 12.0 * i as f32), 12.0, 150.0, 26, foam);
                            }
                            w.shake = w.shake.max(2.5);
                        }
                    }
                }
                What::Buoy if on => {
                    if a.kick {
                        w.glow(vec2(s.x + (s.tilt.x * 40.0), s.y - 38.0), 30.0, shine(255, 96, 70), 0.6);
                    }
                    if pulse > 0.1 {
                        w.glow(vec2(s.x + (s.tilt.x * 40.0), s.y - 38.0), 22.0, shine(255, 110, 80), 0.5 * pulse);
                    }
                }
                _ => {}
            }
            if let Some(k) = &mut s.act {
                *k += dt;
            }
        }
        let gone = rough < 0.12;
        self.list.retain(|s| {
            let over = match s.what {
                What::Sharks => s.x > w.w + 70.0 || s.x < -90.0,
                What::Fluke => s.act.is_some_and(|k| k > SLAP + 0.6),
                _ => s.x < -56.0,
            };
            !over && !gone
        });
    }

    /// Draws what floats in front of one of the front waves.
    pub fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World, lane: usize) {
        for s in self.list.iter().filter(|s| s.lane == lane && s.x > -60.0 && s.x < w.w + 60.0) {
            scrap.resize(SHEET.0, SHEET.1);
            scrap.clear();
            let f = Frame::new(s.tilt.x);
            match s.what {
                What::Buoy => draw_buoy(scrap, &f, s, self.pulse),
                What::Barrel => draw_barrel(scrap, &f, s, self.pulse),
                What::Sharks => draw_sharks(scrap, s),
                What::Island => draw_island(scrap, &f, s, w, self.pulse),
                What::Pianist => draw_pianist(scrap, &f, s, &self.voices, self.pulse),
                What::Crab => draw_crab(scrap, &f, s, self.pulse),
                What::Duck => draw_duck(scrap, &f, s, self.pulse),
                What::Fluke => draw_fluke(scrap, s),
            }
            let (px, py) = ((s.x - FOOT.x).round() as i32, (s.y - FOOT.y).round() as i32);
            let sink = s.y - w.sea.front_y(s.x, lane);
            let line = |x: i32| w.sea.front_y(x as f32, lane) + sink;
            c.paste_with(scrap, px, py, &light(&w.look, 1.0), |x, y, i| {
                // The wave it sits in hides the rest.
                (y as f32 <= line(x)).then_some(i)
            });
            let foam = tone(w.look.sea[5]);
            for fx in 0..scrap.w {
                let y = line(px + fx).floor() as i32;
                if scrap.get(fx, y - py)[3] != 0 && noise1(fx as f32 * 0.4 + s.age * 2.2) > -0.3 {
                    c.put(px + fx, y, foam);
                    if (px + fx) % 3 == 0 {
                        c.mix(px + fx, y + 1, foam, 0.6);
                    }
                }
            }
        }
    }
}

const RED: [Ink; 3] = [ink(240, 92, 76), ink(204, 52, 52), ink(136, 32, 48)];
const WHITE: [Ink; 3] = [ink(255, 252, 244), ink(222, 224, 230), ink(150, 160, 182)];
const STEEL: [Ink; 3] = [ink(168, 180, 198), ink(110, 122, 146), ink(62, 70, 96)];
const WOOD: [Ink; 4] = [ink(222, 158, 98), ink(182, 116, 70), ink(132, 80, 54), ink(84, 50, 46)];

/// Shade of a round thing by the side the light falls on (-1 = lit).
fn round(ramp: [Ink; 3], side: f32) -> Ink {
    ramp[if side < -0.25 { 0 } else if side < 0.45 { 1 } else { 2 }]
}

/// A bell buoy with a lamp; a sea lion has made itself comfortable on it.
fn draw_buoy(c: &mut Canvas, f: &Frame, s: &Thing, pulse: f32) {
    let at = |x, y| f.at(x, y);
    // Float.
    c.limb(at(-13.0, 0.0), 7.0, at(13.0, 0.0), 7.0, |t, side| {
        let band = (t * 5.0) as i32 % 2 == 0;
        round(if band { RED } else { WHITE }, side)
    });
    c.limb(at(-15.0, 7.0), 1.5, at(15.0, 7.0), 1.5, |_, side| round(STEEL, side));
    // Frame and the bell inside it.
    for (x0, x1) in [(-10.0f32, -4.0f32), (10.0, 4.0)] {
        c.limb(at(x0, 8.0), 1.3, at(x1, 36.0), 1.1, |t, side| round(if (t * 6.0) as i32 % 2 == 0 { RED } else { WHITE }, side));
    }
    for y in [18.0, 27.0] {
        let half = 10.0 - (y - 8.0) / 28.0 * 6.0;
        c.line(at(-half, y), at(half, y), STEEL[1]);
    }
    c.line(at(-7.8, 18.0), at(5.9, 27.0), STEEL[2]);
    let hang = at(0.0, 31.0);
    let (sn, cs) = (s.swing.x * 1.2).clamp(-1.1, 1.1).sin_cos();
    let bell = |x: f32, y: f32| hang + vec2(x * cs - y * sn, x * sn + y * cs);
    c.limb(bell(-1.2 * sn, 6.0), 1.0, bell(-3.4 * sn, 12.5), 1.6, |_, _| ink(92, 60, 50));
    for i in 0..22 {
        let k = i as f32 / 21.0;
        let r = 2.2 + 2.2 * k.sqrt() + 2.6 * k.powi(5);
        c.walk(bell(-r, k * 10.5), bell(r, k * 10.5), |c, x, y| {
            let v = (vec2(x as f32 + 0.5, y as f32 + 0.5) - bell(0.0, k * 10.5)).x / r;
            c.put(x, y, if k > 0.90 { ink(255, 226, 130) } else if v < -0.35 { ink(196, 132, 56) } else if v < 0.35 { ink(234, 176, 78) } else { ink(255, 230, 150) });
        });
    }
    // Lamp.
    c.limb(at(-6.0, 36.5), 1.3, at(6.0, 36.5), 1.3, |_, side| round(STEEL, side));
    let on = pulse.min(1.0);
    c.disc(at(0.0, 41.0), 3.8, STEEL[2]);
    c.disc(at(0.0, 41.0), 3.0, mix_ink(shine(110, 24, 34), shine(255, 150, 120), on));
    c.limb(at(-2.6, 45.0), 1.0, at(2.6, 45.0), 1.0, |_, _| STEEL[1]);
    // The guest: barks along with the drums.
    let fur = [ink(172, 124, 96), ink(122, 82, 70), ink(76, 50, 52)];
    let up = 3.0 * pulse;
    c.limb(at(-14.0, 9.5), 1.4, at(-6.0, 11.0), 3.4, |_, side| round(fur, side));
    c.limb(at(-6.0, 11.0), 3.4, at(2.0, 12.5), 4.4, |_, side| round(fur, side));
    c.limb(at(2.0, 12.5), 4.2, at(7.0, 18.0 + up), 2.8, |_, side| round(fur, side));
    let head = at(8.4, 20.4 + up);
    c.disc(head, 3.2, fur[1]);
    c.limb(head + f.x * 2.0, 1.9, head + f.x * 4.4 + f.up * (0.4 + 1.6 * pulse), 1.4, |_, side| round(fur, side));
    if pulse > 0.35 {
        c.limb(head + f.x * 2.4 - f.up * 1.6, 1.0, head + f.x * 4.6 - f.up * 2.0, 0.8, |_, _| ink(214, 92, 96));
    }
    c.put((head + f.x * 1.0 + f.up * 0.9).x as i32, (head + f.x * 1.0 + f.up * 0.9).y as i32, ink(18, 14, 24));
    c.put((head + f.x * 5.4 + f.up * (0.8 + 1.6 * pulse)).x as i32, (head + f.x * 5.4 + f.up * (0.8 + 1.6 * pulse)).y as i32, ink(26, 18, 26));
    for (x, y) in [(1.0f32, 8.0f32), (-13.0, 8.2)] {
        c.limb(at(x, y + 2.0), 1.6, at(x + 5.0, y), 0.9, |_, _| fur[2]);
    }
}

/// A barrel of rum. The gull on it lifts off for a moment whenever the drum hits.
fn draw_barrel(c: &mut Canvas, f: &Frame, s: &Thing, pulse: f32) {
    let roll = 0.5 * s.swing.x + s.age * 0.22 + s.seed * 6.0;
    let mid = f.at(0.0, 3.5);
    let half = 15.0;
    for i in -60..=60 {
        let t = i as f32 / 60.0;
        let r = 11.0 - 3.4 * t * t;
        let p = mid + f.x * (half * t);
        c.walk(p - f.up * r, p + f.up * r, |c, x, y| {
            let v = ((vec2(x as f32 + 0.5, y as f32 + 0.5) - p).dot(f.up) / r).clamp(-0.99, 0.99);
            let turn = v.asin() + roll;
            let hoop = [0.26, 0.86].iter().any(|h| (t.abs() - h).abs() < 0.065);
            let seam = (turn * 2.4).rem_euclid(1.0) < 0.16;
            let shade = if v > 0.45 { 0 } else if v > -0.25 { 1 } else { 2 };
            let ink = if hoop { STEEL[shade] } else if seam { WOOD[3] } else { WOOD[shade + usize::from(hash((turn * 2.4).floor() as i32) > 0.6 && shade < 2)] };
            c.put(x, y, ink);
        });
    }
    // The lid with its tap.
    let lid = f.at(15.2, 3.5);
    c.oval(lid, 2.4, 7.4, |u, v| Some(if u * u + v * v > 0.72 { WOOD[3] } else { WOOD[1] }));
    c.put(lid.x as i32, lid.y as i32, ink(255, 206, 110));
    let hop = 3.5 * pulse * pulse;
    let p = f.at(-1.0, 17.0 + hop);
    let (feet, white, grey) = (ink(255, 150, 60), WHITE[0], ink(158, 172, 194));
    if hop < 1.0 {
        c.line(p - vec2(1.0, -3.0), p - vec2(1.0, 0.0), feet);
        c.line(p + vec2(1.0, 3.0), p + vec2(1.0, 0.0), feet);
    }
    let look = noise1(s.age * 0.7 + s.seed * 20.0) > 0.0;
    let d = if look { 1.0 } else { -1.0 };
    c.oval(p - vec2(0.0, 1.0), 6.0, 3.6, |_, v| Some(if v > 0.35 { WHITE[1] } else { white }));
    c.shape(&[p + vec2(-4.0 * d, -2.0), p + vec2(-9.0 * d, -2.0), p + vec2(-4.0 * d, 1.0)], ink(74, 80, 100));
    let head = p + vec2(4.6 * d, -5.6);
    c.disc(head, 2.7, white);
    c.limb(head + vec2(2.0 * d, 0.6), 0.9, head + vec2(5.0 * d, 1.2), 0.6, |_, _| ink(255, 176, 66));
    c.put((head.x + 0.8 * d) as i32, (head.y - 0.4) as i32, ink(22, 20, 32));
    if pulse > 0.3 {
        // Both wings up.
        for (k, ink) in [(-0.6f32, grey), (0.8, white)] {
            let q = p - vec2(2.0 * d - 2.0 * k, 3.0);
            c.shape(&[q, q + vec2((-7.0 + 5.0 * k) * d, -12.0 * pulse), q + vec2((-12.0 + 6.0 * k) * d, -10.0 * pulse), q + vec2(-5.0 * d, 1.0)], ink);
        }
    } else {
        c.oval(p + vec2(-1.6 * d, -1.4), 4.6, 2.3, |_, v| Some(if v > 0.3 { ink(110, 124, 150) } else { grey }));
    }
}

/// Fins that cut through the water, and once in a while the rest of the animal.
fn draw_sharks(c: &mut Canvas, s: &Thing) {
    let skin = [ink(150, 170, 194), ink(92, 110, 138), ink(58, 70, 98)];
    for (i, (dx, size)) in [(0.0f32, 1.0f32), (-26.0, 0.72), (-45.0, 0.55)].into_iter().enumerate() {
        if i == 0 && s.act.is_some_and(|k| k < LEAP) {
            continue;
        }
        let bob = 1.2 * noise1(s.age * 1.6 + i as f32 * 5.0);
        let o = FOOT + vec2(dx, bob + 1.0);
        let p = |x: f32, y: f32| o + vec2(x, -y) * size;
        let fin = [p(9.0, -3.0), p(4.0, 6.0), p(-3.0, 14.0), p(-7.0, 17.0), p(-6.0, 11.0), p(-7.5, 5.0), p(-10.0, -3.0)];
        c.poly(&fin, |x, y| {
            let v = (x as f32 - o.x) / size + (o.y - y as f32) * 0.55 / size;
            Some(if v > 3.6 { skin[0] } else if v > -2.0 { skin[1] } else { skin[2] })
        });
        // A notch from an old fight.
        let n = p(-7.0, 9.0);
        c.put(n.x as i32, n.y as i32, [0, 0, 0, 0]);
        // Tail far behind.
        let wag = 2.4 * (s.age * 6.0 + i as f32).sin();
        c.shape(&[p(-23.0, -3.0), p(-27.0 + wag * 0.3, 6.0), p(-28.0, -3.0)], skin[1]);
    }
    let Some(k) = s.act.filter(|k| *k < LEAP) else { return };
    // Out of the water in an arc, jaws first.
    let t = k / LEAP;
    let place = |t: f32| FOOT + vec2(-34.0 + 62.0 * t, 14.0 - 172.0 * t * (1.0 - t));
    let p = place(t);
    let d = (place(t + 0.02) - place(t - 0.02)).normalized();
    let n = vec2(d.y, -d.x);
    let bend = 5.0 * (k * 9.0).sin();
    let at = |x: f32, y: f32| p + d * x + n * (y - bend * (x / 26.0).powi(2) * if x < 0.0 { 1.0 } else { 0.0 });
    let open = smoothstep(0.05, 0.4, t) * (1.0 - smoothstep(0.62, 0.72, t));
    // Tail and fins behind the body.
    c.shape(&[at(-22.0, 0.0), at(-33.0, 11.0), at(-30.0, 1.0), at(-32.0, -7.0)], skin[2]);
    c.shape(&[at(2.0, 6.0), at(-6.0, 17.0), at(-9.0, 16.0), at(-8.0, 5.0)], skin[1]);
    // The body, slice by slice.
    for i in (0..=110).rev() {
        let u = i as f32 / 110.0;
        let x = 24.0 - 48.0 * u;
        let r = 8.6 * smoothstep(-0.03, 0.30, u).powf(0.7) * (1.0 - smoothstep(0.42, 1.04, u) * 0.86);
        let top = r;
        let low = r * 0.92;
        let mouth = open > 0.05 && u < 0.26;
        let q = at(x, 0.0);
        c.walk(q - n * low, q + n * top, |c, px, py| {
            let v = (vec2(px as f32 + 0.5, py as f32 + 0.5) - q).dot(n) / r.max(0.5);
            if mouth && v < -0.10 {
                return;
            }
            c.put(px, py, if v > 0.45 { skin[2] } else if v > 0.0 { skin[1] } else if v > -0.2 { skin[0] } else { WHITE[usize::from(v < -0.7)] });
        });
    }
    if open > 0.05 {
        let hinge = at(11.0, -1.6);
        let a = 0.75 * open;
        let jd = vec2(d.x * a.cos() - n.x * a.sin(), d.y * a.cos() - n.y * a.sin());
        c.shape(&[hinge, at(23.0, -0.4), hinge + jd * 13.0], ink(150, 34, 48));
        c.limb(hinge - n * 2.0, 3.0, hinge + jd * 12.0 - n, 1.4, |_, _| WHITE[1]);
        for i in 0..5 {
            let x = 13.0 + 2.1 * i as f32;
            c.line(at(x, -0.6), at(x + 0.4, -3.2), WHITE[0]);
            let q = hinge + jd * (2.5 + 2.1 * i as f32);
            c.line(q, q + n * 2.2, WHITE[0]);
        }
    }
    let eye = at(14.0, 2.4);
    c.rect(eye.x as i32, eye.y as i32, 2, 2, ink(12, 12, 20));
    for i in 0..3 {
        c.line(at(6.0 - 2.2 * i as f32, 2.4), at(5.4 - 2.2 * i as f32, -2.8), skin[2]);
    }
    c.shape(&[at(3.0, -4.0), at(-6.0, -14.0), at(-7.0, -11.0), at(-4.0, -4.0)], skin[1]);
}

/// Seconds a shark is in the air.
const LEAP: f32 = 1.25;

/// An old turtle that has not noticed that people moved in on its back.
fn draw_island(c: &mut Canvas, f: &Frame, s: &Thing, w: &World, pulse: f32) {
    let at = |x, y| f.at(x, y);
    let skin = [ink(176, 206, 140), ink(118, 160, 112), ink(70, 108, 92)];
    let shell = [ink(196, 170, 104), ink(150, 122, 78), ink(104, 82, 66), ink(66, 52, 56)];
    let row = 0.6 * (s.age * 1.7).sin();
    // Far flippers, tail, then neck and head.
    c.limb(at(20.0, -1.0), 4.0, at(33.0, -9.0 * row - 2.0), 1.8, |_, _| skin[2]);
    c.limb(at(-28.0, 1.0), 2.2, at(-37.0, -1.0), 0.8, |_, side| round(skin, side));
    let nod = 1.6 * pulse + 1.5 * noise1(s.age * 0.6);
    let head = at(40.0, 12.0 + nod);
    c.limb(at(25.0, 3.0), 5.2, at(35.0, 9.0 + nod * 0.7), 4.2, |t, side| if (t * 6.0).fract() < 0.22 { skin[2] } else { round(skin, side) });
    c.oval(head, 6.6, 5.2, |u, v| Some(if v < -0.35 { skin[0] } else if v > 0.5 || u < -0.75 { skin[2] } else { skin[1] }));
    c.oval(head + vec2(4.2, 1.6), 3.4, 2.8, |_, v| Some(if v < 0.1 { skin[0] } else { skin[1] }));
    // A friendly beak, wrinkles and a sleepy eye.
    c.line(head + vec2(1.0, 2.6), head + vec2(7.0, 2.0), skin[2]);
    c.put(head.x as i32, head.y as i32 + 2, skin[2]);
    let blink = noise1(s.age * 1.3 + 5.0) > 0.62;
    let e = head + vec2(1.4, -1.4);
    c.rect(e.x as i32 - 1, e.y as i32 - 1, 4, 3, skin[2]);
    if !blink {
        c.rect(e.x as i32, e.y as i32, 2, 2, ink(20, 18, 30));
        c.put(e.x as i32, e.y as i32, ink(255, 255, 255));
    }
    c.rect(e.x as i32 - 1, e.y as i32 - 1, 4, 1, skin[0]);
    // Shell with its plates.
    let mid = at(-1.0, -1.0);
    c.oval(mid, 31.0, 16.0, |u, v| {
        if v > 0.35 {
            return None;
        }
        let (gx, gy) = (u * 4.2 + 0.5 * ((v * 3.4).floor().rem_euclid(2.0)), v * 3.4);
        let (cx, cy) = ((gx.fract() + 1.0).fract() - 0.5, (gy.fract() + 1.0).fract() - 0.5);
        let gap = cx.abs() > 0.42 || cy.abs() > 0.40;
        let t = 1.1 + 1.3 * (v + 0.6) - 0.8 * u + if gap { 1.3 } else { 0.0 };
        Some(shell[t.clamp(0.0, 3.0) as usize])
    });
    c.oval(mid + vec2(0.0, 4.0), 32.5, 3.0, |_, v| Some(if v < 0.0 { shell[0] } else { shell[2] }));
    // Grass and bushes.
    let green = [ink(182, 218, 98), ink(104, 172, 82), ink(52, 118, 78)];
    for i in 0..15 {
        let u = i as f32 / 14.0 * 2.0 - 1.0;
        let up = 14.6 * (1.0 - (u * 0.78).powi(2)).sqrt();
        let q = at(-1.0 + 22.0 * u, up - 1.6);
        let r = 2.6 + 1.6 * hash(i * 7 + (s.seed * 99.0) as i32);
        c.disc(q, r, green[2]);
        c.disc(q + vec2(0.5, -0.8), r - 0.9, green[1]);
        c.put(q.x as i32 + 1, (q.y - r + 1.0) as i32, green[0]);
    }
    let foot = at(9.0, 14.0);
    hut(c, foot.x as i32, foot.y as i32 - 1, 14);
    if let Some(p) = &s.palm {
        p.draw(c, at(p.at.x, p.at.y - 1.0), w.wind * 0.35, w.time, pulse);
    }
    // Washing line between hut and palm.
    let (a, b) = (at(-10.0, 21.0), at(3.0, 21.0));
    for i in 0..13 {
        let t = i as f32 / 12.0;
        let q = a + (b - a) * t + vec2(0.0, 6.0 * t * (1.0 - t));
        c.put(q.x as i32, q.y as i32, ink(230, 224, 214));
        if i % 4 == 2 {
            let flap = (noise1(s.age * 5.0 + i as f32) * 1.4) as i32;
            c.rect(q.x as i32 - 1, q.y as i32 + 1, 3, 3, [RED[0], WHITE[0], ink(110, 170, 220)][i / 4 % 3]);
            c.rect(q.x as i32 - 1 + flap, q.y as i32 + 4, 3, 1, [RED[1], WHITE[1], ink(80, 130, 190)][i / 4 % 3]);
        }
    }
    // Near flippers paddle.
    c.limb(at(17.0, 0.0), 4.6, at(28.0 - 4.0 * row, 3.0 + 7.0 * row), 2.0, |_, side| round(skin, side));
}

/// An octopus who sits on a piano and plays what the song plays.
fn draw_pianist(c: &mut Canvas, f: &Frame, s: &Thing, voices: &[f32; 32], pulse: f32) {
    let at = |x, y| f.at(x, y);
    // Raft with a barrel at either end.
    for x in [-29.0, 29.0] {
        c.disc(at(x, -1.0), 6.5, WOOD[3]);
        c.disc(at(x, -1.0), 5.2, WOOD[1]);
        c.disc(at(x, -1.0), 2.6, WOOD[2]);
    }
    c.limb(at(-34.0, 5.0), 1.9, at(34.0, 5.0), 1.9, |t, side| if (t * 9.0).fract() < 0.08 { WOOD[3] } else { round([WOOD[0], WOOD[1], WOOD[2]], side) });
    // The piano: its body as rows of the leaning frame.
    let body = [ink(142, 62, 58), ink(104, 38, 46), ink(70, 24, 38), ink(44, 14, 28)];
    let gold = ink(240, 188, 88);
    for i in 0..60 {
        let y = 7.0 + i as f32 * 0.5;
        let half = if y > 34.8 { 26.0 } else { 24.0 };
        c.walk(at(-half, y), at(half, y), |c, px, py| {
            let x = (vec2(px as f32 + 0.5, py as f32 + 0.5) - FOOT).dot(f.x);
            let trim = (y - 8.0).abs() < 0.5 || (y - 33.0).abs() < 0.4 || (x.abs() - 22.5).abs() < 0.7;
            let panel = (23.0..32.0).contains(&y) && (11.0..19.0).contains(&x.abs());
            let ink = if y > 34.8 { body[0] } else if trim { gold } else if panel { body[2] } else if y < 15.0 { body[2 + usize::from(bayer(px, py) > 0.6)] } else { body[1] };
            c.put(px, py, ink);
        });
    }
    // Sheet of music and two candles.
    c.shape(&[at(-6.0, 24.0), at(6.0, 24.0), at(6.0, 32.0), at(-6.0, 32.0)], WHITE[0]);
    for i in 0..6 {
        let q = at(-4.0 + 1.7 * i as f32, 26.0 + 4.0 * hash(i * 3 + (s.seed * 50.0) as i32));
        c.put(q.x as i32, q.y as i32, ink(40, 30, 50));
    }
    for x in [-19.0f32, 19.0] {
        c.limb(at(x, 27.0), 0.9, at(x, 31.0), 0.9, |_, _| WHITE[0]);
        let flame = at(x, 33.0);
        c.disc(flame, 1.3 + 0.5 * noise1(s.age * 9.0 + x), shine(255, 190, 80));
        c.put(flame.x as i32, flame.y as i32, shine(255, 250, 210));
        c.glow(flame, 9.0, shine(255, 160, 70), 0.35);
    }
    // Keys: every voice of the song has one.
    let key = |i: usize| -23.0 + 46.0 * (i as f32 + 0.5) / 32.0;
    c.limb(at(-24.5, 17.5), 1.2, at(24.5, 17.5), 1.2, |_, _| body[3]);
    for i in 0..32 {
        let x = key(i);
        let on = (voices[i] * 1.5 - 0.35).clamp(0.0, 1.0);
        let hue = [shine(255, 120, 120), shine(255, 214, 110), shine(130, 240, 160), shine(120, 200, 255)][i / 8];
        let col = mix_ink(if i % 2 == 0 { WHITE[0] } else { WHITE[1] }, hue, on);
        for d in 0..5 {
            let q = at(x, 21.0 - d as f32 - on);
            c.put(q.x as i32, q.y as i32, col);
            c.put((q.x + 0.8) as i32, q.y as i32, col);
        }
        if [1, 3, 6, 8, 10].contains(&(i % 12)) && on < 0.5 {
            let q = at(x, 21.0);
            c.put(q.x as i32, q.y as i32, ink(24, 18, 30));
            c.put(q.x as i32, q.y as i32 + 1, ink(24, 18, 30));
        }
    }
    // The artist.
    let hues = [
        [ink(255, 170, 120), ink(232, 104, 88), ink(168, 58, 82)],
        [ink(206, 170, 255), ink(148, 104, 214), ink(94, 60, 160)],
        [ink(150, 236, 214), ink(72, 176, 170), ink(40, 112, 128)],
    ][(s.seed * 2.99) as usize];
    let bob = 2.0 * pulse;
    for arm in 0..6 {
        // Each arm looks after its own part of the keyboard and goes where it is loudest.
        let from = arm * 5 + 1;
        let best = (from..from + 5).max_by(|a, b| voices[*a].total_cmp(&voices[*b])).unwrap_or(from);
        let hit = voices[best];
        let side = if arm < 3 { -1.0 } else { 1.0 };
        let root = at(side * (2.0 + 2.5 * (if arm < 3 { 2 - arm } else { arm - 3 }) as f32), 37.5);
        let tip = at(key(best), 21.5 + 5.0 * (1.0 - hit).max(0.0) * (0.5 + 0.5 * (s.age * 5.0 + arm as f32 * 2.0).sin()));
        let elbow = at(key(best) * 0.86 + side * 3.0, 37.0 + 4.0 * hit);
        let mut last = root;
        for j in 1..=9 {
            let t = j as f32 / 9.0;
            let q = root * ((1.0 - t) * (1.0 - t)) + elbow * (2.0 * t * (1.0 - t)) + tip * (t * t);
            c.limb(last, 2.4 - 1.3 * t, q, 2.3 - 1.3 * t, |_, v| round(hues, v * side));
            last = q;
        }
    }
    let head = at(s.swing.x * 5.0, 47.0 + bob);
    c.oval(head, 11.0, 11.5 - bob * 0.5, |u, v| {
        let t = 0.75 - 0.75 * u + 0.8 * v + (bayer((u * 40.0) as i32, (v * 40.0) as i32) - 0.5) * 0.35;
        Some(hues[t.clamp(0.0, 2.0) as usize])
    });
    for (x, y, r) in [(-6.0f32, -6.0f32, 1.6f32), (-2.5, -8.5, 1.1), (6.5, -4.0, 1.3)] {
        c.disc(head + vec2(x, y), r, hues[2]);
    }
    c.limb(head + vec2(-5.0, 7.0), 4.0, head + vec2(5.0, 7.0), 4.0, |_, v| round(hues, v));
    let glad = pulse > 0.5;
    for d in [-1.0f32, 1.0] {
        let e = head + vec2(4.2 * d, 2.6);
        if glad {
            for i in -2..=2i32 {
                c.put(e.x as i32 + i, e.y as i32 + i.abs() - 1, ink(30, 18, 40));
            }
        } else {
            c.disc(e, 2.7, WHITE[0]);
            c.rect(e.x as i32, e.y as i32, 2, 2, ink(24, 18, 34));
        }
    }
    c.line(head + vec2(-1.5, 7.0), head + vec2(1.5, 7.0), hues[2]);
    // Top hat.
    let hat = head + vec2(3.5, -10.5 + bob * -0.6);
    c.limb(hat - vec2(5.0, 0.0), 0.9, hat + vec2(5.0, -1.0), 0.9, |_, _| ink(34, 28, 44));
    c.shape(&[hat + vec2(-3.0, 0.0), hat + vec2(3.0, -0.6), hat + vec2(3.6, -7.0), hat + vec2(-3.0, -6.4)], ink(46, 38, 58));
    c.line(hat + vec2(-3.0, -1.4), hat + vec2(3.0, -2.0), RED[1]);
}

/// A crab on holiday. The weather does not matter to it.
fn draw_crab(c: &mut Canvas, f: &Frame, s: &Thing, pulse: f32) {
    let at = |x, y| f.at(x, y);
    for (x, y) in [(-1.0f32, 4.6f32), (1.0, 1.4)] {
        c.limb(at(x - 18.0, y), 3.2, at(x + 17.0, y), 3.0, |t, side| if !(0.05..0.95).contains(&t) { WOOD[0] } else { round([WOOD[0], WOOD[1], WOOD[3]], side) });
    }
    c.line(at(-9.0, 6.0), at(-8.0, -1.0), ink(226, 206, 160));
    c.line(at(10.0, 6.0), at(9.0, -1.0), ink(226, 206, 160));
    // Sunshade.
    let lean = 0.10 + 0.5 * s.swing.x;
    let top = at(-5.0 + 26.0 * lean, 31.0);
    c.limb(at(-5.0, 4.0), 0.8, top, 0.8, |_, _| WHITE[1]);
    for i in 0..=24 {
        // Dome of cloth, row by row from the tip down to the scalloped rim.
        let k = i as f32 / 24.0;
        let half = 16.5 * k.sqrt() * (0.88 + 0.12 * k);
        let mid = top - f.up * (11.0 * k);
        c.walk(mid - f.x * half, mid + f.x * half, |c, x, y| {
            let u = ((vec2(x as f32 + 0.5, y as f32 + 0.5) - mid).dot(f.x) / half.max(0.5)).clamp(-0.999, 0.999);
            let piece = (u.asin() / std::f32::consts::PI + 0.5) * 6.0;
            if k > 0.90 && (piece.fract() - 0.5).abs() > 0.36 {
                return;
            }
            let shade = usize::from(u < -0.45 || k > 0.86);
            c.put(x, y, if piece as i32 % 2 == 0 { RED[shade] } else { WHITE[shade] });
        });
    }
    c.disc(top, 1.3, RED[1]);
    // The crab.
    let red = [ink(255, 134, 96), ink(232, 76, 62), ink(158, 40, 56)];
    let body = at(6.0, 9.0 + 1.6 * pulse);
    for i in 0..3 {
        for d in [-1.0f32, 1.0] {
            let k = body + vec2(d * (5.0 + 1.6 * i as f32), 1.0);
            c.line(k, k + vec2(d * 3.0, 3.4 + 0.8 * (s.age * 7.0 + i as f32 * 2.0).sin()), red[2]);
        }
    }
    c.oval(body, 7.6, 4.6, |u, v| Some(if v < -0.35 { red[0] } else if v > 0.45 || u < -0.8 { red[2] } else { red[1] }));
    for d in [-1.0f32, 1.0] {
        // Claws up on every drum.
        let up = 5.0 + 6.0 * if d > 0.0 { pulse } else { 0.4 + 0.6 * (s.age * 4.0).sin().abs() };
        let e = body + vec2(d * 9.5, -2.0);
        let q = e + vec2(d * 1.5, -up);
        c.limb(body + vec2(d * 6.0, 0.0), 1.2, e, 1.2, |_, _| red[2]);
        c.limb(e, 1.2, q, 1.2, |_, _| red[1]);
        let snap = 1.0 + 1.6 * (1.0 - pulse);
        c.oval(q - vec2(0.0, 2.0), 3.4, 3.2, |_, v| Some(if v < 0.0 { red[0] } else { red[1] }));
        c.shape(&[q - vec2(-snap * 0.5, 6.0), q - vec2(snap * 0.5, 6.0), q - vec2(0.0, 1.6)], [0, 0, 0, 0]);
        // Eyes on stalks behind dark glasses.
        c.line(body + vec2(d * 2.4, -4.0), body + vec2(d * 2.6, -7.0), red[1]);
        c.rect((body.x + d * 2.6) as i32 - 1, body.y as i32 - 9, 3, 3, ink(22, 20, 32));
    }
    c.rect(body.x as i32 - 2, body.y as i32 - 8, 5, 1, ink(22, 20, 32));
    c.put(body.x as i32 + 2, body.y as i32 - 9, shine(180, 220, 255));
    c.line(body + vec2(-2.0, 1.6), body + vec2(2.0, 1.6), red[2]);
}

/// Nobody knows how a bath toy of this size got here.
fn draw_duck(c: &mut Canvas, f: &Frame, s: &Thing, pulse: f32) {
    let yellow = [ink(255, 240, 130), ink(255, 212, 64), ink(232, 160, 40), ink(178, 104, 40)];
    let at = |x, y| f.at(x, y);
    let squash = 1.5 * pulse;
    let body = at(3.0, 8.0 - squash * 0.6);
    c.shape(&[at(16.0, 8.0), at(30.0, 21.0 - squash), at(20.0, 19.0 - squash)], yellow[1]);
    c.oval(body, 22.0 + squash, 13.5 - squash, |u, v| {
        let t = 1.2 - 0.9 * u * -0.5 + 1.5 * v + (bayer((u * 50.0) as i32, (v * 50.0) as i32) - 0.5) * 0.5;
        Some(yellow[t.clamp(0.0, 3.0) as usize])
    });
    c.oval(body + vec2(5.0, -1.0), 11.0, 6.5, |u, v| (u * u + v * v > 0.72 || v > 0.0).then(|| yellow[if v > 0.35 { 3 } else { 2 }]));
    let head = at(-13.0, 26.0 - squash + 1.5 * noise1(s.age * 0.8));
    c.disc(head, 11.0, yellow[2]);
    c.oval(head + vec2(0.6, -0.8), 10.2, 10.0, |u, v| Some(yellow[(0.75 + 1.1 * v - 0.5 * u).clamp(0.0, 2.0) as usize]));
    let open = 2.0 * pulse;
    c.oval(head + vec2(-11.0, 2.6 - open), 5.6, 2.4, |_, v| Some(if v < 0.0 { ink(255, 156, 72) } else { ink(230, 104, 50) }));
    c.oval(head + vec2(-10.0, 4.8 + open), 4.6, 1.9, |_, _| Some(ink(204, 82, 48)));
    c.disc(head + vec2(-3.4, -2.6), 2.4, ink(26, 22, 38));
    c.rect((head.x - 4.0) as i32, (head.y - 4.0) as i32, 2, 2, WHITE[0]);
    // It is a captain, too.
    let hat = head + vec2(1.0, -10.0);
    c.oval(hat - vec2(0.0, 2.0), 8.5, 4.0, |_, v| Some(if v < 0.2 { WHITE[0] } else { WHITE[1] }));
    c.limb(hat + vec2(-7.0, 1.4), 1.4, hat + vec2(7.0, 1.4), 1.4, |_, _| ink(40, 52, 104));
    c.limb(hat + vec2(-9.5, 3.0), 0.9, hat + vec2(-2.0, 3.0), 0.9, |_, _| ink(24, 30, 64));
    c.rect(hat.x as i32 - 1, hat.y as i32 - 1, 3, 3, ink(255, 206, 84));
}

/// Seconds until the tail hits the water.
const SLAP: f32 = 2.1;

/// The tail of something big: comes up, waits for the beat, slaps the sea.
fn draw_fluke(c: &mut Canvas, s: &Thing) {
    let Some(k) = s.act else { return };
    let up = smoothstep(0.0, 0.9, k) * (1.0 - smoothstep(SLAP - 0.34, SLAP + 0.05, k));
    let lean = 0.35 * (k * 1.9).sin() + 1.1 * smoothstep(SLAP - 0.4, SLAP, k);
    let high = 50.0 * up;
    let skin = [ink(126, 154, 186), ink(66, 90, 130), ink(38, 54, 90)];
    let at = |t: f32| FOOT + vec2(lean * high * 0.5 * t * t, 14.0 - (high + 14.0) * t);
    let mut last = at(0.0);
    for i in 1..=18 {
        let t = i as f32 / 18.0;
        let q = at(t);
        c.limb(last, 12.5 * (1.0 - t).powf(0.8) + 2.6, q, 12.5 * (1.0 - t).powf(0.8) + 2.4, |_, side| round(skin, side));
        last = q;
    }
    let d = (at(1.0) - at(0.86)).normalized();
    let n = vec2(-d.y, d.x);
    let root = at(0.96);
    let flap = 0.8 * (k * 2.6).sin();
    let pale = [ink(226, 234, 240), ink(172, 188, 206)];
    for side in [-1.0f32, 1.0] {
        let droop = |x: f32| flap * side * x * 0.10 - 0.010 * x * x * (1.3 - up);
        let q = |x: f32, y: f32| root + n * (side * x) + d * (y + droop(x));
        c.poly(&[q(-1.0, -10.0), q(8.0, -6.0), q(18.0, -1.0), q(27.0, 5.0), q(34.0, 12.0), q(27.0, 12.5), q(19.0, 11.0), q(10.0, 9.0), q(3.0, 5.0), q(-1.0, 1.5)], |x, y| {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5) - root;
            let (u, v) = (p.dot(n) * side, p.dot(d));
            // Dark rim, white underside with spots as on a map.
            let low = -9.0 + 0.45 * u + 0.006 * u * u + droop(u);
            let top = 4.0 + 7.6 * smoothstep(0.0, 20.0, u) + droop(u);
            let edge = (v - low).min(top - v) - 0.10 * (30.0 - u).max(0.0) * 0.2;
            let spot = noise1(u * 0.45 + s.seed * 40.0) + noise1(v * 0.7 + u * 0.2 + s.seed * 90.0);
            Some(if edge < 1.8 || u < 3.0 { skin[1] } else if edge < 3.2 && bayer(x, y) > 0.5 || spot > 0.75 { skin[0] } else if spot < -0.65 { pale[1] } else { pale[0] })
        });
    }
    c.limb(at(0.80), 3.6, root, 2.6, |_, side| round(skin, side));
    // Water runs off the edge.
    for i in 0..16 {
        let x = -26.0 + 3.4 * i as f32;
        let fall = (k * 1.6 + hash(i * 5)).fract();
        let p = root + n * x + d * 3.0 + vec2(0.0, 34.0 * fall);
        if up > 0.4 {
            c.put(p.x as i32, p.y as i32, ink(206, 226, 238));
            c.put(p.x as i32, p.y as i32 - 1, ink(166, 196, 220));
        }
    }
}
