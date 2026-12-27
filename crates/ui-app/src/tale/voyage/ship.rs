//! A wooden ship: floats on the real waves, carries real sails and keeps every scar and every
//! trophy until the end of the song. The pirates sail the same yard's work in other colours.

use egui::{vec2, Vec2};

use super::sea::Sea;
use crate::progress_bar::scene::rng::{ease, hash, noise1, smoothstep, Rng};
use crate::tale::canvas::{bayer, dim, ink, mix_ink, shine, Canvas, Ink, Light};
use crate::tale::cloth::{Chain, Pull, Sheet};

/// Size of the picture the ship is drawn into, and where its middle at the waterline is.
pub const CEL: (i32, i32) = (176, 156);
const ORIGIN: Vec2 = vec2(82.0, 116.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Livery {
    Ours,
    Pirate,
    Ghost,
}

struct Paint {
    /// Light to dark.
    wood: [Ink; 5],
    trim: Ink,
    mast: [Ink; 2],
    sail: [Ink; 4],
    flag: [Ink; 2],
    window: Ink,
    rope: Ink,
}

const OURS: Paint = Paint {
    wood: [ink(206, 136, 82), ink(178, 110, 64), ink(134, 78, 48), ink(98, 58, 44), ink(64, 38, 40)],
    trim: ink(255, 200, 88),
    mast: [ink(122, 84, 62), ink(82, 54, 48)],
    sail: [ink(255, 248, 226), ink(250, 236, 204), ink(222, 200, 168), ink(178, 150, 134)],
    flag: [ink(236, 74, 62), ink(178, 40, 52)],
    window: shine(255, 220, 122),
    rope: ink(96, 72, 58),
};
const PIRATE: Paint = Paint {
    wood: [ink(104, 82, 88), ink(78, 60, 70), ink(56, 42, 54), ink(40, 30, 42), ink(24, 18, 30)],
    trim: ink(196, 52, 48),
    mast: [ink(86, 66, 66), ink(54, 40, 46)],
    sail: [ink(104, 40, 48), ink(80, 28, 40), ink(58, 20, 34), ink(38, 14, 28)],
    flag: [ink(40, 36, 46), ink(22, 20, 30)],
    window: shine(255, 120, 60),
    rope: ink(64, 50, 54),
};
const DYES: [[Ink; 4]; 3] = [
    PIRATE.sail,
    [ink(82, 76, 100), ink(60, 54, 78), ink(42, 38, 58), ink(28, 24, 42)],
    [ink(86, 104, 58), ink(62, 82, 50), ink(42, 60, 44), ink(28, 42, 36)],
];
const GHOST: Paint = Paint {
    wood: [ink(150, 206, 180), ink(112, 170, 150), ink(80, 134, 124), ink(56, 100, 98), ink(34, 68, 72)],
    trim: ink(206, 255, 220),
    mast: [ink(120, 176, 156), ink(72, 120, 112)],
    sail: [ink(196, 240, 214), ink(156, 210, 184), ink(110, 168, 150), ink(72, 124, 116)],
    flag: [ink(130, 220, 180), ink(80, 150, 130)],
    window: shine(150, 255, 190),
    rope: ink(80, 130, 118),
};

struct Rig {
    /// Foot of the mast, height of the yard above the waterline.
    mast: f32,
    yard: f32,
    half: f32,
    cloth: Sheet,
    main: bool,
}

/// Something won or lost on the way; stays for the rest of the song.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lantern {
    pub color: Ink,
    pub age: f32,
}

pub struct Ship {
    pub livery: Livery,
    /// 1 sails to the right, -1 to the left.
    pub dir: f32,
    pub at: Vec2,
    pub vel: Vec2,
    /// Bow up is positive, in radians.
    pub tilt: f32,
    spin: f32,
    rigs: Vec<Rig>,
    flag: Chain,
    trophy: Chain,
    streamer: Chain,
    lantern: Chain,
    /// 0 = sails set, 1 = rolled up.
    pub furl: f32,
    pub wind: f32,
    /// Flame of the lamp: how big and how bright, 0..1.
    pub flame: f32,
    pub flame_color: Ink,
    /// Shot holes as places on the hull, and which of them are nailed shut already.
    pub holes: Vec<(f32, f32, bool)>,
    /// Holes in the sails: sail, place in it (0..1), size.
    pub tears: Vec<(usize, f32, f32, f32)>,
    pub lights: Vec<Lantern>,
    pub ports_open: f32,
    pub recoil: [f32; 3],
    /// Sinking: how deep it already is.
    pub sunk: f32,
    pub burning: f32,
    pub captured_flag: bool,
    /// Has given up: a white flag.
    pub truce: bool,
    /// Pirates dye their sails: 0 blood, 1 night, 2 poison.
    pub dye: usize,
    /// A koi streamer at the bow, for those who have met the dragon.
    pub koi: bool,
    pub chest: f32,
    pub garland: f32,
    pub ice: f32,
    pub big_fish: bool,
    pub time: f32,
    seed: f32,
    /// Leaning over for good: a sinking ship, a kraken pulling at it.
    pub heel: f32,
    /// How hard the bow just hit the water.
    pub slam: f32,
    last_v: Vec2,
}

fn hull_top(u: f32) -> f32 {
    if u < -21.0 {
        25.0 + (-21.0 - u) * 0.13
    } else if u < 21.0 {
        13.5 + 0.0055 * u * u
    } else {
        20.0 + (u - 21.0) * 0.22
    }
}

fn hull_low(u: f32) -> f32 {
    if u > 12.0 {
        -9.0 + ((u - 12.0) / 32.0).powf(2.3) * 31.0
    } else if u < -31.0 {
        -9.0 + ((-31.0 - u) / 13.0).powf(1.7) * 17.0
    } else {
        -9.0
    }
}

impl Ship {
    pub fn new(livery: Livery, dir: f32, at: Vec2, rng: &mut Rng) -> Self {
        let rig = |mast: f32, yard: f32, half: f32, drop: f32, main: bool| Rig { mast, yard, half, cloth: Sheet::new(7, 6, half * 2.0, drop), main };
        Self {
            livery,
            dir,
            at,
            vel: Vec2::ZERO,
            tilt: 0.0,
            spin: 0.0,
            rigs: vec![rig(-3.0, 80.0, 14.5, 16.0, false), rig(-3.0, 61.0, 21.0, 33.0, true), rig(24.0, 57.0, 16.5, 29.0, false)],
            flag: Chain::new(9, 2.6, at, vec2(1.0, 0.0)),
            trophy: Chain::new(5, 2.4, at, vec2(1.0, 0.0)),
            streamer: Chain::new(8, 2.7, at, vec2(1.0, 0.0)),
            lantern: Chain::new(3, 2.0, at, vec2(0.0, 1.0)),
            furl: 0.0,
            wind: 60.0,
            flame: 1.0,
            flame_color: shine(255, 178, 84),
            holes: Vec::new(),
            tears: Vec::new(),
            lights: Vec::new(),
            ports_open: 0.0,
            recoil: [0.0; 3],
            sunk: 0.0,
            burning: 0.0,
            captured_flag: false,
            truce: false,
            dye: 0,
            koi: false,
            chest: 0.0,
            garland: 0.0,
            ice: 0.0,
            big_fish: false,
            time: rng.range(0.0, 90.0),
            seed: rng.unit(),
            heel: 0.0,
            slam: 0.0,
            last_v: Vec2::ZERO,
        }
    }

    /// Place on the ship (forward, up from the waterline) on the screen.
    pub fn place(&self, u: f32, v: f32) -> Vec2 {
        self.at + self.turn(u, v)
    }

    fn turn(&self, u: f32, v: f32) -> Vec2 {
        let (s, c) = self.tilt.sin_cos();
        vec2((u * c - v * s) * self.dir, -(u * s + v * c))
    }

    pub fn lamp_at(&self) -> Vec2 {
        self.at + (self.lantern.tip() - ORIGIN)
    }

    /// Height of the deck a person stands on at `u`.
    pub fn deck(u: f32) -> f32 {
        if u < -21.0 { 25.0 + (-21.0 - u) * 0.13 } else if u < 21.0 { 9.5 } else { 20.0 + (u - 21.0) * 0.22 }
    }

    pub fn step(&mut self, dt: f32, sea: &mut Sea, wind: f32) {
        self.time += dt;
        ease(&mut self.wind, wind * (1.0 - 0.8 * self.furl), 0.12, dt);
        for l in &mut self.lights {
            l.age += dt;
        }
        for r in &mut self.recoil {
            *r *= (-dt / 0.16).exp();
        }
        let steps = (dt / 0.0125).ceil().max(1.0);
        let h = dt / steps;
        self.slam = 0.0;
        for _ in 0..steps as usize {
            let (back, mid, front) = (sea.y(self.at.x - 30.0 * self.dir), sea.y(self.at.x), sea.y(self.at.x + 30.0 * self.dir));
            let float = back * 0.3 + mid * 0.4 + front * 0.3 + self.sunk;
            // Buoyancy lifts hard, gravity only pulls with its own strength: over a steep crest the
            // ship really takes off for a moment.
            let a = ((float - self.at.y) * 46.0).clamp(-420.0, 190.0) - self.vel.y * 6.2;
            let before = self.vel.y;
            self.vel.y += a * h;
            self.at.y += self.vel.y * h;
            if before > 34.0 && self.at.y > float - 1.0 {
                self.slam = self.slam.max((before - 24.0) / 60.0);
            }
            let want = ((back - front) / 60.0).atan().clamp(-0.62, 0.62) + self.heel;
            self.spin += ((want - self.tilt) * 30.0 - self.spin * 5.2) * h;
            self.tilt += self.spin * h;
        }
        if self.slam > 0.05 {
            sea.dent(self.at.x + 26.0 * self.dir, 13.0, 95.0 * self.slam.min(1.6));
        }
        let acc = (self.vel - self.last_v) / dt.max(1e-3);
        self.last_v = self.vel;
        let sway = [(acc.x * self.dir + self.spin * 40.0).clamp(-260.0, 260.0), (-acc.y).clamp(-260.0, 260.0)];
        for r in &mut self.rigs {
            ease(&mut r.cloth.furl, self.furl, 0.8, dt);
            r.cloth.step(dt, self.wind, 0.30 + 0.002 * self.wind, sway, self.time);
        }
        let blow = vec2(self.dir * (90.0 + self.wind * 3.2), -14.0);
        let tie = |me: &Self, u, v| ORIGIN + me.turn(u, v);
        let anchor = tie(self, -3.0, 95.0);
        self.flag.step(dt, anchor, &Pull { gravity: 120.0, wind: blow, flutter: 0.9, drag: 2.6, ..Default::default() }, self.time);
        let anchor = tie(self, 24.0, 71.0);
        self.trophy.step(dt, anchor, &Pull { gravity: 120.0, wind: blow, flutter: 0.9, drag: 2.6, ..Default::default() }, self.time + 9.0);
        let anchor = tie(self, 63.0, 42.0);
        self.streamer.step(dt, anchor, &Pull { gravity: 90.0, wind: blow * 0.8, flutter: 0.8, drag: 2.6, ..Default::default() }, self.time + 4.0);
        let hook = tie(self, -47.0, 43.0);
        self.lantern.step(dt, hook, &Pull { gravity: 260.0, wind: blow * 0.06, flutter: 0.6, drag: 1.2, ..Default::default() }, self.time);
    }

    /// Draws the ship into its own small picture. `crew` draws people between the deck and the rail.
    pub fn draw(&self, c: &mut Canvas, crew: impl FnOnce(&mut Canvas, &dyn Fn(f32, f32) -> Vec2)) {
        c.resize(CEL.0, CEL.1);
        c.clear();
        let dyed = Paint { sail: DYES[self.dye % DYES.len()], ..PIRATE };
        let p = match self.livery {
            Livery::Ours => &OURS,
            Livery::Pirate => &dyed,
            Livery::Ghost => &GHOST,
        };
        let at = |u: f32, v: f32| ORIGIN + self.turn(u, v);
        // Ropes behind everything.
        let top = at(-3.0, 88.0);
        let fore = at(24.0, 68.0);
        for (a, b) in [(top, at(-40.0, 28.0)), (top, at(-14.0, 15.0)), (top, at(9.0, 14.0)), (fore, at(14.0, 14.0)), (fore, at(34.0, 22.0)), (top, fore)] {
            c.line(a, b, p.rope);
        }
        for i in 1..9 {
            let t = i as f32 / 9.0;
            c.line(at(-14.0 + 9.4 * t, 15.0 + 62.0 * t), at(9.0 - 10.2 * t, 14.0 + 63.0 * t), p.rope);
        }
        let bow = at(64.0, 37.0);
        c.limb(at(36.0, 22.0), 1.7, bow, 0.8, |_, s| if s < 0.0 { p.mast[0] } else { p.mast[1] });
        self.draw_jib(c, p, fore, bow, at(40.0, 25.0));
        for (u, v0, v1, r) in [(-3.0, 6.0, 94.0, 2.0f32), (24.0, 12.0, 71.0, 1.6)] {
            c.limb(at(u, v0), r, at(u, v1), r * 0.5, |_, s| if s * self.dir > 0.1 { p.mast[1] } else { p.mast[0] });
        }
        // Crow's nest.
        for dv in 0..5 {
            let half = 4.5 + dv as f32 * 0.5;
            c.line(at(-3.0 - half, 64.0 + dv as f32), at(-3.0 + half, 64.0 + dv as f32), if dv == 4 { p.wood[0] } else if dv % 2 == 0 { p.wood[2] } else { p.wood[1] });
        }
        self.draw_rig(c, p, 2);
        crew(c, &at);
        self.draw_cargo(c, &at);
        self.draw_hull(c, p);
        self.draw_rig(c, p, 0);
        self.draw_rig(c, p, 1);
        if self.truce {
            self.draw_flag(c, &self.flag, [ink(255, 255, 250), ink(206, 210, 220)], 8.5, false);
        } else {
            self.draw_flag(c, &self.flag, p.flag, 5.0, self.livery != Livery::Ours);
        }
        if self.captured_flag {
            self.draw_flag(c, &self.trophy, PIRATE.flag, 4.0, true);
        }
        if self.koi {
            c.line(at(62.0, 35.0), at(63.0, 43.0), p.mast[1]);
            draw_streamer(c, &self.streamer);
        }
        self.draw_souvenirs(c, &at);
        self.draw_lights(c, &at, p);
        self.draw_lamp(c, &at, p);
    }

    fn draw_hull(&self, c: &mut Canvas, p: &Paint) {
        let (s, k) = self.tilt.sin_cos();
        for y in 0..c.h {
            for x in 0..c.w {
                let (dx, dy) = ((x as f32 + 0.5 - ORIGIN.x) * self.dir, y as f32 + 0.5 - ORIGIN.y);
                let (u, v) = (dx * k - dy * s, -(dx * s + dy * k));
                if !(-46.0..46.0).contains(&u) || !(-10.0..29.0).contains(&v) {
                    continue;
                }
                let (top, low) = (hull_top(u), hull_low(u));
                if v > top || v < low {
                    continue;
                }
                if let Some(i) = self.plank(u, v, top - v, v - low, p) {
                    c.put(x, y, i);
                }
            }
        }
        // Rails on the raised decks.
        let at = |u: f32, v: f32| ORIGIN + self.turn(u, v);
        for (a, b) in [(-44.0, -22.0), (22.0, 41.0)] {
            let n = ((b - a) / 4.0) as i32;
            for i in 0..=n {
                let u = a + (b - a) * i as f32 / n as f32;
                c.line(at(u, hull_top(u)), at(u, hull_top(u) + 4.0), p.wood[2]);
            }
            c.line(at(a, hull_top(a) + 4.0), at(b, hull_top(b) + 4.0), p.wood[0]);
        }
    }

    /// Colour of the hull at a place; `down` is measured from its upper edge, `up` from the keel.
    fn plank(&self, u: f32, v: f32, down: f32, up: f32, p: &Paint) -> Option<Ink> {
        let castle = u < -21.0;
        if down < 1.2 {
            return Some(p.wood[0]);
        }
        for (i, h) in self.holes.iter().enumerate() {
            let (dx, dy) = (u - h.0, v - h.1);
            let r = 3.0 + 1.2 * hash(i as i32 * 7 + 3) + 0.9 * noise1((dy.atan2(dx)) * 2.0 + i as f32 * 5.0);
            let d = (dx * dx + dy * dy).sqrt();
            if h.2 {
                // Two boards nailed across.
                if dx.abs() < 5.0 && ((dy - dx * 0.25).abs() < 1.3 || (dy + 2.6 + dx * 0.15).abs() < 1.1) {
                    return Some(if dx.abs() > 3.9 { p.wood[4] } else { ink(224, 170, 112) });
                }
            }
            if d < r {
                return Some(if d > r - 1.1 { p.wood[4] } else { ink(18, 12, 20) });
            }
        }
        if castle {
            // Cabin with lit windows and golden frames.
            let (cu, cv) = (u + 32.5, down - 7.0);
            for w in [-7.5f32, 0.0, 7.5] {
                let (wx, wy) = ((cu - w).abs(), cv.abs());
                if wx < 2.0 && wy < 2.6 {
                    return Some(if wx < 0.5 || (cv).abs() < 0.4 { p.wood[4] } else { p.window });
                }
                if wx < 3.0 && wy < 3.6 {
                    return Some(p.trim);
                }
            }
            if (2.0..3.0).contains(&down) || (12.0..13.0).contains(&down) {
                return Some(p.trim);
            }
        } else if self.livery == Livery::Ours && (3.4..4.6).contains(&down) && u < 44.0 {
            return Some(p.trim);
        }
        for (i, g) in [-13.0f32, -1.0, 11.0].iter().enumerate() {
            let (gx, gy) = (u - g, v - 4.5);
            if gx.abs() < 2.6 && gy.abs() < 2.4 {
                let open = self.ports_open;
                if gx.abs() > 1.7 || gy.abs() > 1.6 {
                    return Some(p.wood[4]);
                }
                if open > 0.5 {
                    let back = self.recoil[i] * 1.6;
                    return Some(if gx.abs() < 1.2 - back * 0.4 && gy.abs() < 1.2 { ink(74, 78, 92) } else { ink(16, 12, 20) });
                }
                return Some(p.wood[3]);
            }
        }
        // Planks follow the upper edge; light comes from above.
        let row = ((down - 1.2) / 2.6).floor();
        let seam = (down - 1.2) - row * 2.6 < 0.75;
        let butt = hash(row as i32 * 31 + ((u + row * 9.0) / 15.0).floor() as i32 * 7);
        let end = ((u + row * 9.0) / 15.0).fract().abs() < 0.07;
        let round = smoothstep(14.0, 0.0, up) * 1.5 + smoothstep(26.0, 46.0, u.abs()) * 0.8;
        let mut t = 1.15 + round + if seam { 1.0 } else { 0.0 } + if end { 0.8 } else { 0.0 } + (butt - 0.5) * 0.8;
        if down < 3.4 {
            t -= 0.5;
        }
        // Weed and dark wet wood below the water.
        if v < 1.0 {
            t += 0.9;
            if hash((u * 0.7) as i32 * 13 + row as i32) > 0.72 {
                return Some(mix_ink(p.wood[3], ink(46, 92, 74), 0.7));
            }
        }
        Some(p.wood[(t.max(0.0) as usize).min(4)])
    }

    /// Treasure on deck.
    fn draw_cargo(&self, c: &mut Canvas, at: &impl Fn(f32, f32) -> Vec2) {
        if self.chest > 0.0 {
            let p = at(6.0, 11.0);
            let (x, y) = (p.x as i32, p.y as i32);
            c.rect(x - 6, y - 7, 13, 8, ink(150, 92, 56));
            for i in [-6, -1, 4] {
                c.rect(x + i, y - 7, 2, 8, ink(255, 200, 88));
            }
            for i in 0..11 {
                let up = (3.0 * (1.0 - ((i as f32 - 5.0) / 5.5).powi(2)) + 1.5 * hash(i * 3)) as i32;
                c.rect(x - 5 + i, y - 7 - up, 1, up + 1, if hash(i * 7) > 0.8 { shine(255, 110, 120) } else if i % 2 == 0 { shine(255, 220, 110) } else { ink(226, 150, 50) });
            }
            c.line(at(-1.0, 19.0), at(-3.0, 25.0), ink(120, 72, 48));
            let glint = (self.time * 1.7) as i32;
            c.put(x - 5 + (hash(glint) * 11.0) as i32, y - 9, shine(255, 255, 240));
        }
    }

    /// Flowers along the rail, ice on the ropes, a golden fish on the mast.
    fn draw_souvenirs(&self, c: &mut Canvas, at: &impl Fn(f32, f32) -> Vec2) {
        if self.garland > 0.0 {
            for i in 0..34 {
                let u = -42.0 + i as f32 * 2.5;
                let sag = 2.6 * ((u * 0.21).sin().abs());
                let p = at(u, hull_top(u) - 1.0 - sag);
                let hue = [ink(255, 140, 180), ink(255, 236, 240), ink(110, 190, 110), ink(255, 206, 110)][(i % 4) as usize];
                c.put(p.x as i32, p.y as i32, hue);
                if i % 4 < 2 {
                    c.put(p.x as i32 + 1, p.y as i32, hue);
                    c.put(p.x as i32, p.y as i32 + 1, dim(hue, 0.85));
                }
            }
        }
        if self.ice > 0.0 {
            let white = ink(236, 250, 255);
            for (mast, yard, half) in [(-3.0, 81.5, 14.0f32), (-3.0, 62.5, 20.0), (24.0, 58.5, 16.0)] {
                let n = (half * 1.6) as i32;
                for i in -n..=n {
                    let p = at(mast + i as f32 * 0.8, yard);
                    c.put(p.x as i32, p.y as i32, white);
                    let drip = hash(i * 13 + yard as i32) * 5.0 * self.ice;
                    for d in 3..3 + drip as i32 {
                        c.put(p.x as i32, p.y as i32 + d, if d % 2 == 0 { white } else { ink(170, 214, 236) });
                    }
                }
            }
            for i in 0..26 {
                let u = -44.0 + i as f32 * 3.4;
                let p = at(u, hull_top(u) + if u < -21.0 || u > 21.0 { 4.6 } else { 0.4 });
                c.put(p.x as i32, p.y as i32, white);
                c.put(p.x as i32 + 1, p.y as i32, white);
            }
        }
        if self.big_fish {
            let p = at(24.0, 74.0);
            let (gold, dark) = (shine(255, 214, 96), ink(206, 130, 44));
            let turn = (self.time * 0.8).sin();
            let s = if turn > 0.0 { 1.0 } else { -1.0 };
            c.oval(p, 4.0 * (0.5 + 0.5 * turn.abs()), 2.4, |_, v| Some(if v > 0.3 { dark } else { gold }));
            c.shape(&[p - vec2(3.0 * s, 0.0), p - vec2(6.4 * s, 2.6), p - vec2(6.4 * s, -2.6)], dark);
        }
    }

    fn draw_rig(&self, c: &mut Canvas, p: &Paint, i: usize) {
        let rig = &self.rigs[i];
        // Seen from ahead at an angle, otherwise a square sail would be a line.
        let project = |q: [f32; 3]| ORIGIN + self.turn(rig.mast + 1.5 + q[0] * 0.86 + q[2] * 0.80, rig.yard + q[1] + q[2] * 0.05);
        let sheet = &rig.cloth;
        let (cols, rows) = (sheet.cols, sheet.rows);
        let set = 1.0 - sheet.furl;
        for r in 0..rows - 1 {
            for k in 0..cols - 1 {
                let ids = [r * cols + k, r * cols + k + 1, (r + 1) * cols + k + 1, (r + 1) * cols + k];
                let q = ids.map(|i| project(sheet.p[i]));
                let uv = [[k as f32, r as f32], [k as f32 + 1.0, r as f32], [k as f32 + 1.0, r as f32 + 1.0], [k as f32, r as f32 + 1.0]];
                // How the cloth is turned towards the light decides its shade.
                let (a, b) = (sheet.p[ids[2]], sheet.p[ids[0]]);
                let lean = ((a[0] - b[0]) * 0.55 + (sheet.p[ids[1]][0] - b[0]) * 0.8) / 6.0;
                for t in [[0usize, 1, 2], [0, 2, 3]] {
                    let (a, b, d) = (q[t[0]], q[t[1]], q[t[2]]);
                    let det = (b.x - a.x) * (d.y - a.y) - (d.x - a.x) * (b.y - a.y);
                    if det.abs() < 0.05 {
                        continue;
                    }
                    c.poly(&[a, b, d], |x, y| {
                        let (px, py) = (x as f32 + 0.5 - a.x, y as f32 + 0.5 - a.y);
                        let s = (px * (d.y - a.y) - (d.x - a.x) * py) / det;
                        let w = ((b.x - a.x) * py - px * (b.y - a.y)) / det;
                        let mix = |j: usize| uv[t[0]][j] + (uv[t[1]][j] - uv[t[0]][j]) * s + (uv[t[2]][j] - uv[t[0]][j]) * w;
                        let (u, v) = (mix(0) / (cols - 1) as f32, mix(1) / (rows - 1) as f32);
                        self.sail_ink(p, i, u.clamp(0.0, 1.0), v.clamp(0.0, 1.0), lean, set, x, y)
                    });
                }
            }
        }
        let (a, b) = (project([0.0, 0.0, -rig.half - 1.5]), project([0.0, 0.0, rig.half + 1.5]));
        c.limb(a, 1.1, b, 1.1, |_, _| p.mast[0]);
        if sheet.furl > 0.6 {
            let (a, b) = (project([1.0, -2.0, -rig.half + 1.0]), project([1.0, -2.0, rig.half - 1.0]));
            c.limb(a, 2.0, b, 2.0, |t, s| if (t * 9.0).fract() < 0.16 { p.rope } else if s < 0.1 { p.sail[1] } else { p.sail[2] });
        } else {
            // Ropes from the lower corners to the rail.
            let last = (rows - 1) * cols;
            for (corner, u) in [(last, -9.0), (last + cols - 1, 9.0)] {
                c.line(project(sheet.p[corner]), ORIGIN + self.turn(rig.mast + u, 15.0), p.rope);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn sail_ink(&self, p: &Paint, sail: usize, u: f32, v: f32, lean: f32, set: f32, x: i32, y: i32) -> Option<Ink> {
        for (n, t) in self.tears.iter().enumerate() {
            if t.0 == sail {
                let (dx, dy) = ((u - t.1) * 1.25, v - t.2);
                let r = t.3 * (1.0 + 0.35 * noise1(dy.atan2(dx) * 2.5 + n as f32 * 11.0));
                if dx * dx + dy * dy < r * r {
                    return None;
                }
            }
        }
        let rig = &self.rigs[sail];
        let edge = u < 0.035 || u > 0.965 || v > 0.965;
        let mut t = 1.15 - 1.25 * lean + 0.55 * v + if edge { 0.8 } else { 0.0 };
        // Seams between the strips of cloth.
        let strip = u * 5.0;
        if strip.fract() < 0.07 && set > 0.3 {
            t += 0.7;
        }
        t += 0.22 * noise1(u * 5.0 + v * 7.0 + self.seed * 50.0);
        let k = (t + (bayer(x, y) - 0.5) * 0.5).clamp(0.0, 3.0) as usize;
        if rig.main && set > 0.3 {
            let (ex, ey) = ((u - 0.5) * rig.half * 2.0, (v - 0.48) * 33.0);
            if let Some(m) = emblem(self.livery, ex, ey) {
                return Some(if k >= 2 { dim(m, 0.78) } else { m });
            }
        }
        if self.livery == Livery::Ours && !rig.main && (0.62..0.80).contains(&v) {
            return Some(if k >= 2 { p.flag[1] } else { p.flag[0] });
        }
        Some(p.sail[k])
    }

    fn draw_jib(&self, c: &mut Canvas, p: &Paint, top: Vec2, bow: Vec2, foot: Vec2) {
        c.line(top, bow, p.rope);
        if self.furl > 0.7 || self.livery == Livery::Ghost {
            return;
        }
        let belly = 2.0 + self.wind * 0.05 + 1.5 * noise1(self.time * 2.3);
        let a = top + (bow - top) * 0.16;
        let b = top + (bow - top) * 0.90;
        let mid = (a + foot) * 0.5 + vec2(self.dir * belly, 0.0);
        let low = (b + foot) * 0.5 + vec2(0.0, -belly * 0.4);
        c.poly(&[a, b, low, foot, mid], |x, y| {
            let t = (x as f32 - foot.x) * self.dir * 0.055 + (y as f32 - a.y) * 0.012;
            Some(p.sail[((2.3 - t * 1.4 + (bayer(x, y) - 0.5) * 0.6).clamp(0.0, 3.0)) as usize])
        });
        c.line(foot, b, p.rope);
    }

    fn draw_flag(&self, c: &mut Canvas, chain: &Chain, color: [Ink; 2], size: f32, skull: bool) {
        let n = chain.p.len();
        for i in 0..n - 1 {
            let (a, b) = (chain.p[i], chain.p[i + 1]);
            let d = (b - a).normalized();
            let up = if d.x.abs() < 0.15 { vec2(0.6, -0.6) } else { vec2(-d.y, d.x) * -self.dir.signum() };
            let up = if up.y > 0.0 { up * -1.0 } else { up };
            let half = |i: usize| size * 0.5 * (1.0 - 0.45 * i as f32 / n as f32);
            let shade = if (i as f32 * 0.9 + self.time * 7.0).sin() > 0.25 { color[1] } else { color[0] };
            c.shape(&[a + up * half(i), b + up * half(i + 1), b - up * half(i + 1), a - up * half(i)], shade);
        }
        if skull {
            let m = chain.p[n / 2];
            for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (0, 0), (-1, 0), (1, 0), (0, 1)] {
                c.put(m.x as i32 + dx, m.y as i32 + dy, ink(230, 226, 214));
            }
        }
    }

    /// Lights collected on the way hang between the masts.
    fn draw_lights(&self, c: &mut Canvas, at: &impl Fn(f32, f32) -> Vec2, p: &Paint) {
        if self.lights.is_empty() {
            return;
        }
        let spots = [(at(24.0, 68.0), at(64.0, 37.0)), (at(-3.0, 88.0), at(-45.0, 41.0)), (at(-3.0, 90.0), at(24.0, 68.0))];
        let sag = |a: Vec2, b: Vec2, t: f32| a + (b - a) * t + vec2(0.0, 7.0 * (4.0 * t * (1.0 - t)));
        for (k, (a, b)) in spots.iter().enumerate() {
            let here = self.lights.iter().skip(k).step_by(3).count();
            if here == 0 {
                continue;
            }
            for i in 0..24 {
                c.line(sag(*a, *b, i as f32 / 24.0), sag(*a, *b, (i + 1) as f32 / 24.0), p.rope);
            }
        }
        for (i, l) in self.lights.iter().enumerate() {
            let (pos, _) = self.light_spot(i);
            let q = ORIGIN + (pos - self.at);
            let grown = (l.age * 2.0).min(1.0);
            c.put(q.x as i32, q.y as i32 - 2, p.rope);
            for (dx, dy) in [(0, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (0, 2)] {
                if grown > 0.5 || (dx, dy) == (0, 0) {
                    let core = (dx, dy) == (0, 0) || (dx, dy) == (0, 1);
                    c.put(q.x as i32 + dx, q.y as i32 + dy, if core { mix_ink(l.color, shine(255, 255, 255), 0.6) } else { l.color });
                }
            }
        }
    }

    /// Place on the screen and colour of a collected light.
    pub fn light_spot(&self, i: usize) -> (Vec2, Ink) {
        let spots = [((24.0, 68.0), (64.0, 37.0)), ((-3.0, 88.0), (-45.0, 41.0)), ((-3.0, 90.0), (24.0, 68.0))];
        let (a, b) = spots[i % 3];
        let (a, b) = (self.place(a.0, a.1), self.place(b.0, b.1));
        let t = [0.5, 0.26, 0.74, 0.12, 0.88][(i / 3) % 5];
        let swing = 0.8 * noise1(self.time * 1.4 + i as f32 * 3.0);
        let color = self.lights.get(i).map_or(shine(255, 255, 255), |l| l.color);
        (a + (b - a) * t + vec2(swing, 7.0 * (4.0 * t * (1.0 - t)) + 2.0), color)
    }

    fn draw_lamp(&self, c: &mut Canvas, at: &impl Fn(f32, f32) -> Vec2, p: &Paint) {
        c.line(at(-43.0, 27.0), at(-43.0, 43.0), p.mast[1]);
        c.line(at(-43.0, 43.0), at(-47.0, 43.0), p.mast[1]);
        let q = self.lantern.tip();
        let (x, y) = (q.x as i32, q.y as i32);
        c.rect(x - 1, y - 1, 3, 1, p.trim);
        c.rect(x - 2, y, 5, 6, ink(60, 46, 44));
        c.rect(x - 2, y + 6, 5, 1, p.trim);
        let hot = mix_ink(self.flame_color, shine(255, 255, 240), 0.55);
        if self.flame > 0.04 {
            for dy in 0..5 {
                for dx in -1i32..=1 {
                    let lick = noise1(self.time * 9.0 + dy as f32 * 1.7 + dx as f32 * 3.0);
                    let lit = self.flame * 5.5 + lick > (4 - dy) as f32 + dx.abs() as f32 * 1.6;
                    c.put(x + dx, y + 1 + dy, if lit && dy > 1 && dx == 0 { hot } else if lit { [self.flame_color[0], self.flame_color[1], self.flame_color[2], 254] } else { dim(self.flame_color, 0.45) });
                }
            }
        }
    }

    /// Puts the finished ship into the scene. The part below the surface shows through the water.
    pub fn paste(&self, c: &mut Canvas, cel: &Canvas, sea: &Sea, light: &Light, water: Ink, clear: f32) {
        let (x, y) = ((self.at.x - ORIGIN.x).round() as i32, (self.at.y - ORIGIN.y).round() as i32);
        c.paste_with(cel, x, y, light, |px, py, col| {
            let d = py as f32 - sea.y(px as f32);
            if d < 0.0 {
                return Some(col);
            }
            // Under water: tinted and fading, or hidden behind opaque waves.
            let a = 0.50 + d * 0.022 + (1.0 - clear) * 0.6;
            (a < 0.97).then(|| mix_ink([col[0], col[1], col[2], 255], water, a))
        });
    }
}

/// A koi of cloth that swims in the wind.
fn draw_streamer(c: &mut Canvas, chain: &Chain) {
    let n = chain.p.len();
    let (white, red, dark) = (ink(252, 246, 234), ink(228, 84, 58), ink(160, 44, 44));
    for i in 0..(n - 1) * 3 {
        let (k, f) = (i / 3, (i % 3) as f32 / 3.0);
        let (a, b) = (chain.p[k], chain.p[k + 1]);
        let d = (b - a).normalized();
        let side = vec2(-d.y, d.x);
        let t = i as f32 / ((n - 1) * 3) as f32;
        let half = if t < 0.80 { 3.1 - 2.0 * t } else { 1.4 + 9.0 * (t - 0.80) };
        let p = a + (b - a) * f;
        c.walk(p - side * half, p + side * half, |c, x, y| {
            let v = (vec2(x as f32 + 0.5, y as f32 + 0.5) - p).dot(side) * side.y.signum() / half;
            let patch = (t * 9.0).sin() + 0.4 * v > 0.25;
            c.put(x, y, if t > 0.80 { if v.abs() < (t - 0.80) * 3.0 { return } else { red } } else if v > 0.45 { if patch { dark } else { ink(214, 210, 208) } } else if patch { red } else { white });
        });
    }
    let e = chain.p[0] + (chain.p[1] - chain.p[0]) * 0.8;
    c.put(e.x as i32, e.y as i32 - 1, ink(24, 24, 40));
}

/// Picture on the main sail, in pixels around its middle.
fn emblem(livery: Livery, x: f32, y: f32) -> Option<Ink> {
    match livery {
        Livery::Ours => {
            // A flame in a ring: what this voyage is about.
            let d = (x * x + (y - 1.0) * (y - 1.0)).sqrt();
            let wide = if y < 1.5 { (y + 8.0) * 0.46 } else { (7.0 - y).max(0.0).sqrt() * 1.9 };
            if y > -8.0 && y < 7.0 && x.abs() < wide.min(6.5) + 0.7 * (y * 0.9).sin() {
                let inner = if y < 2.5 { (y + 2.0) * 0.5 } else { (6.0 - y).max(0.0).sqrt() * 1.2 };
                return Some(if x.abs() < inner { ink(255, 212, 96) } else { ink(238, 108, 58) });
            }
            (10.2..11.8).contains(&d).then_some(ink(226, 84, 62))
        }
        Livery::Pirate | Livery::Ghost => {
            const SKULL: [&str; 13] = [
                "....#######....",
                "...#########...",
                "..###########..",
                "..##..###..##..",
                "..#....#....#..",
                "..##..###..##..",
                "...####.####...",
                "....#######....",
                ".##.#.#.#.#.##.",
                "####.#.#.#.####",
                "...##.....##...",
                "####.......####",
                ".##.........##.",
            ];
            let (col, row) = ((x + 7.5).floor(), (y + 6.5).floor());
            let hit = (0.0..13.0).contains(&row) && (0.0..15.0).contains(&col) && SKULL[row as usize].as_bytes()[col as usize] == b'#';
            hit.then_some(if livery == Livery::Pirate { ink(236, 228, 208) } else { ink(36, 82, 82) })
        }
    }
}
