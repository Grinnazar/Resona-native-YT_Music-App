//! Up in the ice the sky itself plays the music, and the penguins know all the moves.

use egui::vec2;

use super::{Act, Layer, Prize, ICY};
use crate::progress_bar::scene::rng::{ease, hash, noise1, Rng};
use crate::tale::canvas::{ink, shine, tone, Art, Canvas, Ink};
use crate::tale::voyage::bits::Kind as Bit;
use crate::tale::voyage::folk::{Pose, Purr};
use crate::tale::voyage::land::{light, Land, Shape};
use crate::tale::voyage::look;
use crate::tale::voyage::sea::Weather;
use crate::tale::voyage::World;
use crate::tale::Tick;

const PENGUIN: Art = Art::new(
    &[
        "..kkkk..",
        ".kkkkkk.",
        ".kkwewwo",
        ".kkwwwoo",
        ".kkkwwk.",
        "kkkwwwkk",
        "kkwwwwwk",
        "kkwwwwwk",
        "kkwwwwwk",
        ".kwwwwk.",
        ".kkwwkk.",
        "..oo.oo.",
    ],
    (4, 11),
);
const SLIDE: Art = Art::new(&["..kkkkkkkk..", "okkkkkkkkkkk", ".kwwwwwwwwkk", "..wwwwwwww.."], (6, 3));
const CHICK: Art = Art::new(&["..gg..", ".gwwg.", ".geeg.", ".goog.", "gggggg", "gggggg", ".gggg.", ".o..o."], (3, 7));
const BEAR: Art = Art::new(
    &[
        "...............ww.ww..",
        "..............wwwwww..",
        "....wwwwwwww..wwwewwe.",
        "..wwwwwwwwwwwwwwwwwwKK",
        ".wwwwwwwwwwwwrrrwwwww.",
        "wwwwwwwwwwwwwrrrrrs...",
        "wwwwwwwwwwwwwwrr.rr...",
        "swwwwwwwwwwwwww..r....",
        ".swwwwwwwwwwwws.......",
        ".sswwssssswwwss.......",
        "..www.....wwws........",
        "..wwww....wwww........",
    ],
    (10, 11),
);

fn paint(ch: u8) -> Option<Ink> {
    Some(match ch {
        b'k' => ink(38, 42, 66),
        b'w' => ink(250, 252, 255),
        b's' => ink(186, 208, 230),
        b'e' | b'K' => ink(22, 22, 36),
        b'o' => ink(255, 160, 58),
        b'g' => ink(158, 168, 186),
        b'r' => ink(230, 68, 76),
        _ => return None,
    })
}

struct Penguin {
    /// Place on the floe, seen from its middle.
    u: f32,
    face: f32,
    hop: f32,
    v: f32,
    chick: bool,
    /// Slides off on its belly: time since the start.
    slide: Option<f32>,
}

struct Floe {
    land: Land,
    folk: Vec<Penguin>,
    bear: bool,
    /// Sinks a little when everyone jumps.
    dip: f32,
}

#[derive(Default)]
pub struct Ice {
    age: f32,
    floes: Vec<Floe>,
    /// Thin ice the bow breaks through: place in the world, half width, how far it has tipped.
    plates: Vec<(f32, f32, f32)>,
    ahead: f32,
    beats: usize,
    prize: Prize,
    leaving: bool,
}

impl Ice {
    fn floe(rng: &mut Rng, world: f32, scale: f32, size: f32) -> Floe {
        let land = Land::new(Shape::Floe, world, scale, size, rng);
        let bear = rng.chance(0.30);
        let n = if bear { 1 } else { (size / 15.0) as i32 };
        let folk = (0..n)
            .map(|i| Penguin {
                u: ((i as f32 + 0.5) / n as f32 - 0.5) * size * 0.66 + if bear { size * 0.32 } else { 0.0 },
                face: if rng.chance(0.5) { 1.0 } else { -1.0 },
                hop: 0.0,
                v: 0.0,
                chick: rng.chance(0.26),
                slide: None,
            })
            .collect();
        Floe { land, folk, bear, dip: 0.0 }
    }
}

impl Act for Ice {
    fn begin(&mut self, w: &mut World, _t: &Tick) {
        w.turn_to(look::POLAR, 7.0);
        w.want = Weather { swell: 0.05, chop: 0.16, front: 0.0, mirror: 0.95, horizon: 0.47, line: 0.64, ..Default::default() };
        w.deep.enter(crate::tale::voyage::deep::Region::Ice, &w.sea, w.w);
        w.deep.height = 0.9;
        w.scenery(&[(Shape::Berg, 0.90, 0.42, 92.0), (Shape::Berg, 0.10, 0.27, 64.0), (Shape::Berg, 0.66, 0.18, 80.0), (Shape::Berg, 1.12, 0.33, 70.0)]);
        w.pace = 13.0;
        w.wind = 40.0;
        w.rain = 0.0;
        w.snow = 0.75;
        w.ship.furl = 0.0;
        w.goal = 34.0;
        for (at, scale, size) in [(w.right() - 8.0, 0.78, 78.0), (w.right() + 130.0, 0.70, 62.0), (w.left() + 74.0, 0.62, 44.0)] {
            let world = w.sea.world(at, scale);
            let mut f = Self::floe(&mut w.rng, world, scale, size);
            f.land.seen = 0.0;
            self.floes.push(f);
        }
        w.cat_to(26.0, 26.0);
        self.ahead = 30.0;
    }

    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.age += dt;
        let want = 0.55 + 0.55 * a.loud;
        ease(&mut w.sky.aurora, want, 1.4, dt);
        w.ship.ice = (w.ship.ice + dt * 0.06).min(1.0);
        w.snow = 0.5 + 0.5 * a.high;
        if a.beat {
            self.beats += 1;
        }
        // New floes and thin ice ahead.
        self.ahead -= w.speed * dt;
        if self.ahead < 0.0 {
            self.ahead = w.rng.range(26.0, 90.0);
            let half = w.rng.range(6.0, 15.0);
            let world = w.sea.world(w.w + 20.0, 1.0);
            self.plates.push((world, half, 0.0));
        }
        if self.floes.iter().all(|f| w.sea.column(f.land.world, f.land.scale) < w.w - 40.0) {
            let (scale, size) = (w.rng.range(0.55, 0.88), w.rng.range(48.0, 88.0));
            let world = w.sea.world(w.w + size, scale);
            let f = Self::floe(&mut w.rng, world, scale, size);
            self.floes.push(f);
        }
        for f in &mut self.floes {
            f.land.seen = (f.land.seen + 0.35 * dt).min(1.0);
            let k = f.land.scale;
            let mut thump = 0.0f32;
            for (i, p) in f.folk.iter_mut().enumerate() {
                if let Some(s) = &mut p.slide {
                    *s += dt;
                    p.u += p.face * (20.0 + 90.0 * *s) * dt;
                    if p.u.abs() > f.land.half() - 2.0 {
                        let x = w.sea.column(f.land.world, k) + p.u;
                        let at = vec2(x, w.sea.y_at(x, k));
                        w.bits.splash(&mut w.rng, at, 3.0, 46.0, 9, ink(226, 244, 255));
                        // It climbs out again at the other end.
                        p.slide = None;
                        p.u = -p.u.signum() * f.land.half() * 0.62;
                        p.hop = 9.0;
                        p.v = 0.0;
                    }
                    continue;
                }
                // A wave of hops runs through the row; everyone together on the bass drum.
                let mine = a.beat && (self.beats + i).is_multiple_of(3);
                if p.hop <= 0.0 && (a.kick || mine) {
                    p.v = if a.kick { 48.0 } else { 30.0 } * w.rng.range(0.85, 1.15);
                    if w.rng.chance(0.2) {
                        p.face = -p.face;
                    }
                }
                if p.v != 0.0 || p.hop > 0.0 {
                    p.v -= 190.0 * dt;
                    p.hop += p.v * dt;
                    if p.hop <= 0.0 {
                        p.hop = 0.0;
                        p.v = 0.0;
                        thump += 0.5;
                    }
                }
                if !p.chick && (a.drop > 0.0 || a.beat && w.rng.chance(0.015)) {
                    p.slide = Some(0.0);
                    p.hop = 0.0;
                    p.v = 0.0;
                }
            }
            f.dip = (f.dip * (-dt / 0.25).exp()).max(thump.min(2.0));
        }
        let sea = &w.sea;
        self.floes.retain(|f| sea.column(f.land.world, f.land.scale) > -f.land.half() - 10.0);
        // The bow cracks the ice.
        let bow = w.ship.at.x + 42.0;
        for (world, half, tip) in &mut self.plates {
            let x = w.sea.column(*world, 1.0);
            if *tip == 0.0 && x - *half < bow {
                *tip = 0.01;
                w.shake = w.shake.max(0.9);
                let at = vec2(x, w.sea.y(x));
                w.bits.splash(&mut w.rng, at, *half, 40.0, 8, ink(240, 250, 255));
                w.bits.burst(&mut w.rng, Bit::Splinter, at, 40.0, 7, 2.0, |r| if r > 0.5 { ink(255, 255, 255) } else { ink(176, 220, 242) });
                w.sea.dent(x, *half, 34.0);
            }
            if *tip > 0.0 {
                *tip = (*tip + dt * 1.6).min(1.0);
            }
        }
        let sea = &w.sea;
        self.plates.retain(|p| sea.column(p.0, 1.0) > -20.0);
        if (t.to_peak() < 0.0 || t.left() < 8.0) && self.age > 5.0 && !self.prize.sent() {
            // A ribbon of the northern lights lets go of the sky.
            let from = vec2(w.right() - 10.0, w.sea.horizon * 0.30);
            self.prize.send(ICY, from, 3.0, -12.0);
        }
        self.prize.step(w, dt);
        if w.on_post() {
            w.captain.face = 1.0;
            w.captain.pose = if (self.age * 0.4).sin() > 0.3 { Pose::Wave } else { Pose::Dance };
            if w.rng.rate(0.7, dt) {
                let p = w.ship.place(38.0, 44.0);
                w.bits.add(Bit::Smoke, p, vec2(7.0, -3.0), 0.9, 1.4, ink(226, 238, 250));
            }
        }
        if !w.cat_busy() {
            w.cat.mood = if self.age > 9.0 { Purr::Sleep } else { Purr::Sit };
        }
        if w.shoals.is_empty() {
            w.add_shoal(8);
        }
    }

    fn leave(&mut self, w: &mut World, t: &Tick) -> bool {
        if !self.leaving {
            self.leaving = true;
            self.prize.settle(w, ICY);
            w.snow = 0.0;
            w.goal = -33.0;
            w.ship.ice = 1.0;
            w.cat.mood = Purr::Sit;
        }
        ease(&mut w.sky.aurora, 0.0, 1.6, t.dt);
        for f in &mut self.floes {
            f.land.seen -= 0.30 * t.dt;
        }
        self.floes.retain(|f| f.land.seen > 0.0);
        self.plates.retain(|p| w.sea.column(p.0, 1.0) > -20.0);
        if self.floes.is_empty() {
            self.plates.clear();
        }
        if self.floes.is_empty() && w.sky.aurora < 0.04 {
            w.sky.aurora = 0.0;
            return true;
        }
        false
    }

    fn draw(&self, c: &mut Canvas, scrap: &mut Canvas, w: &World, at: Layer) {
        match at {
            Layer::Far(far, near) => {
                for f in self.floes.iter().filter(|f| f.land.scale > far && f.land.scale <= near) {
                    let k = f.land.scale;
                    let x = w.sea.column(f.land.world, k);
                    let y = w.sea.y_at(x, k) + 1.0 + f.dip;
                    f.land.draw(c, scrap, &w.look, x, y, 0.0, w.time, 0.0);
                    let l = light(&w.look, k.max(0.8));
                    if f.land.seen < 0.5 {
                        continue;
                    }
                    let top = |u: f32| {
                        let col = ((u + f.land.half()) as i32).clamp(0, f.land.picture.w - 1);
                        (0..f.land.base).find(|r| f.land.picture.get(col, *r)[3] != 0).map_or(y, |r| y - (f.land.base - r) as f32)
                    };
                    for p in &f.folk {
                        let art = if p.slide.is_some() { SLIDE } else if p.chick { CHICK } else { PENGUIN };
                        scrap.resize(20, 18);
                        scrap.clear();
                        scrap.art(10, 15, &art.flipped(p.face < 0.0), paint);
                        if p.slide.is_none() && !p.chick && p.hop > 1.5 {
                            // Flippers out while it is in the air.
                            for s in [-1, 1] {
                                scrap.line(vec2(10.0 + 3.0 * s as f32, 9.0), vec2(10.0 + 6.0 * s as f32, 7.0), ink(38, 42, 66));
                            }
                        }
                        c.paste(scrap, (x + p.u) as i32 - 10, (top(p.u) - p.hop) as i32 - 15, &l);
                    }
                    if f.bear {
                        scrap.resize(26, 18);
                        scrap.clear();
                        let nod = if hash(self.beats as i32) > 0.5 && w.gust > 0.3 { 1 } else { 0 };
                        scrap.art(12, 14 + nod, &BEAR, paint);
                        c.paste(scrap, x as i32 - 20, top(-8.0) as i32 - 14, &l);
                    }
                }
            }
            Layer::Front => {
                let (white, blue, deep) = (tone([0.96 * w.look.tint[0], w.look.tint[1], w.look.tint[2]]), tone([0.66 * w.look.tint[0], 0.84 * w.look.tint[1], 0.95 * w.look.tint[2]]), tone([0.34, 0.56, 0.74]));
                for (world, half, tip) in &self.plates {
                    let x = w.sea.column(*world, 1.0);
                    for s in [-1.0f32, 1.0] {
                        // Whole at first, then two halves that drift apart and tilt.
                        let mid = vec2(x + s * (half * 0.5 + 5.0 * tip), 0.0);
                        let bob = noise1(self.age * 1.3 + world) * 0.8;
                        let slant = s * 0.42 * tip * (1.0 - 0.5 * tip) + 0.05 * noise1(self.age + world + s);
                        for dx in -(half * 0.5) as i32..=(half * 0.5) as i32 {
                            let px = mid.x + dx as f32;
                            let y = w.sea.y(px) + bob + dx as f32 * slant;
                            c.put(px as i32, y as i32 - 1, white);
                            c.put(px as i32, y as i32, white);
                            c.put(px as i32, y as i32 + 1, blue);
                            c.mix(px as i32, y as i32 + 2, deep, 0.7);
                        }
                    }
                }
                if self.prize.sent() && !self.leaving {
                    c.glow(vec2(w.right() - 10.0, w.sea.horizon * 0.30), 26.0, shine(150, 120, 255), 0.25);
                }
            }
            _ => {}
        }
    }
}
