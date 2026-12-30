//! A corridor of worn stone blocks with light in their edges. The walls breathe with the bands of
//! the music, notes light up the tiles of the floor, and beats run through it as waves.

use std::f32::consts::FRAC_PI_2;

use super::weather::{blend, tint, Bits, Color, CYAN, GOLD, ORANGE, PINK, VIOLET};
use super::Act;
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep};
use crate::tale::neon::film::{Air, Block, Glow, Shot, Sky, Stuff};
use crate::tale::neon::folk::{around, Cat};
use crate::tale::neon::space::{v3, Eye, Quat};
use crate::tale::neon::{Door, World};
use crate::tale::Tick;

/// Half the width of the corridor and length of one block.
const HALF: f32 = 2.4;
const LONG: f32 = 1.3;
/// Rows that are built ahead of the camera and behind it.
const AHEAD: i32 = 26;
const BEHIND: i32 = 3;
const LEVELS: i32 = 5;

/// Two colours for the walls and one for the floor.
const PALETTES: [[Color; 3]; 4] = [[ORANGE, CYAN, PINK], [PINK, CYAN, VIOLET], [VIOLET, ORANGE, CYAN], [PINK, GOLD, CYAN]];

struct Wave {
    /// Where it is along the corridor.
    y: f32,
    power: f32,
    way: f32,
}

pub struct Blocks {
    y: f32,
    speed: f32,
    waves: Vec<Wave>,
    /// Light of single tiles, by row and column.
    tiles: Vec<[f32; 4]>,
    bits: Bits,
    colors: [Color; 3],
    /// The corridor turns around the camera after a drop.
    roll: f32,
    goal: f32,
    /// How far the walls stand open.
    open: f32,
    sway: f32,
    cat: Option<Cat>,
}

const RING: usize = 64;

impl Blocks {
    pub fn new(w: &mut World, _t: &Tick) -> Self {
        Self {
            y: 0.0,
            speed: 3.0,
            waves: Vec::new(),
            tiles: vec![[0.0; 4]; RING],
            bits: Bits::default(),
            colors: PALETTES[w.rng.below(4)],
            roll: 0.0,
            goal: 0.0,
            open: 0.0,
            sway: w.rng.range(0.0, 100.0),
            cat: Cat::new(w, "sit", v3(-0.62, 16.0, 0.02), 0.2),
        }
    }

    /// Light of the waves at a place.
    fn wave(&self, y: f32) -> f32 {
        self.waves.iter().map(|v| v.power * (-(y - v.y).powi(2) / 2.2).exp()).sum::<f32>().min(2.0)
    }

    fn eye(&self, w: &World) -> Eye {
        let t = w.t * 0.5 + self.sway;
        let at = v3(0.75 * noise1(t * 0.35), self.y, 1.55 + 0.45 * noise1(t * 0.3 + 9.0) - 0.04 * w.kick);
        let look = at + v3(0.35 * noise1(t * 0.4 + 30.0), 4.0, 0.12 + 0.3 * noise1(t * 0.33 + 60.0));
        Eye { at, look, roll: self.roll + 0.10 * noise1(t * 0.3 + 90.0), open: 1.12 + 0.10 * (self.speed / 12.0).min(1.0) - 0.03 * w.kick }
    }
}

impl Act for Blocks {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, w.audio);
        ease(&mut self.speed, 1.6 + 5.0 * w.level + 4.0 * w.heat * w.level, 0.7, dt);
        self.y += self.speed * dt * (1.0 + 0.7 * w.kick);
        if a.kick {
            self.waves.push(Wave { y: self.y, power: 0.7 + 0.8 * a.bass, way: 24.0 });
        }
        if a.snare {
            self.waves.push(Wave { y: self.y + AHEAD as f32 * LONG, power: 0.6, way: -30.0 });
        }
        for v in &mut self.waves {
            v.y += v.way * dt;
            v.power *= (-dt * 0.7).exp();
        }
        let y = self.y;
        self.waves.retain(|v| v.y > y - 4.0 && v.y < y + 40.0 && v.power > 0.05);
        for row in &mut self.tiles {
            for c in row {
                *c *= (-dt * 2.2).exp();
            }
        }
        // Every note has its own tile in front of the camera.
        for i in 0..12 {
            if w.key(i) > 0.35 && w.rng.rate(9.0 * w.key(i), dt) {
                let row = (self.y / LONG) as i32 + 2 + (i as i32 * 5 + w.rng.below(4) as i32) % 15;
                self.tiles[row.rem_euclid(RING as i32) as usize][(i + w.rng.below(2)) % 4] = 1.0;
            }
        }
        if a.drop > 0.0 {
            self.goal += if w.rng.chance(0.5) { FRAC_PI_2 } else { -FRAC_PI_2 };
            self.open = 1.0;
            for _ in 0..4 {
                let at = v3(w.rng.range(-2.0, 2.0), self.y + w.rng.range(3.0, 9.0), w.rng.range(0.6, 3.6));
                self.bits.sparks(&mut w.rng, at, 24, 4.0, self.colors[0]);
            }
        }
        ease(&mut self.roll, self.goal, 0.55, dt);
        ease(&mut self.open, 0.0, 2.2, dt);
        if w.rng.rate(14.0, dt) {
            let at = v3(w.rng.range(-2.2, 2.2), self.y + w.rng.range(1.0, 14.0), w.rng.range(0.2, 4.0));
            let c = self.colors[w.rng.below(3)];
            self.bits.dust(&mut w.rng, at, 0.02, 3.0, tint(c, 0.5));
        }
        self.bits.step(dt, w.t, 0.0);
        if let Some(cat) = &mut self.cat {
            // It sits there as if this was a normal place, and watches us fly by.
            if cat.at.y < self.y - 0.6 {
                let row = ((self.y + 34.0) / LONG).round();
                cat.at = v3(if w.rng.chance(0.5) { -0.62 } else { 0.62 }, row * LONG, 0.02);
                cat.yaw = w.rng.range(-0.5, 0.5);
            }
            let row = (cat.at.y / LONG).round() as i32;
            let col = if cat.at.x < 0.0 { 1 } else { 2 };
            let tile = &mut self.tiles[row.rem_euclid(RING as i32) as usize][col];
            *tile = tile.max(0.55 + 0.45 * w.kick);
            cat.target = Some(v3(0.0, self.y, 1.6));
            cat.step(w, dt);
        }
    }

    fn draw(&mut self, w: &World, shot: &mut Shot) {
        shot.eye = self.eye(w);
        shot.sky = Sky::Void;
        let end = blend(self.colors[0], self.colors[1], 0.5 + 0.5 * (w.t * 0.13).sin());
        shot.knobs[0] = [end[0] * 0.5, end[1] * 0.5, end[2] * 0.5, 0.5 + 0.9 * w.level];
        let fog = tint(end, 0.05 + 0.10 * w.level);
        shot.fog = [fog[0], fog[1], fog[2], 0.045];
        shot.mirror = Some(0.0);
        shot.wet = 1.0;
        // Light from everywhere, from below and from above.
        let below = tint(self.colors[2], 0.10 + 0.16 * w.level);
        shot.lamps[6] = [below[0], below[1], below[2], 1.0];
        let above = tint([0.35, 0.4, 0.9], 0.10 + 0.08 * w.level);
        shot.lamps[7] = [above[0], above[1], above[2], 1.0];
        shot.look.split = 0.35 + w.audio.flash;
        shot.look.glitch = 0.6 * w.audio.flash;
        shot.look.exposure = 1.15;

        let first = (self.y / LONG) as i32 - BEHIND;
        for row in first..first + AHEAD + BEHIND {
            let y = row as f32 * LONG;
            let wave = self.wave(y);
            let far = (y - self.y).abs() / (AHEAD as f32 * LONG);
            for (s, side) in [(0, -1.0f32), (1, 1.0)] {
                let hue = self.colors[s];
                for level in 0..LEVELS {
                    let id = row * 37 + level * 7 + s as i32 * 3;
                    let (h, h2) = (hash(id), hash(id + 911));
                    // Some blocks are missing, some are double.
                    if h < 0.05 && level > 0 {
                        continue;
                    }
                    let tall = 0.62;
                    let push = w.band(0.03 + 0.15 * level as f32 + 0.10 * h2) * (0.35 + 0.65 * h2);
                    let out = 0.95 * push + 0.35 * h - 1.5 * self.open * (0.4 + h2) - 0.12 * wave;
                    let deep = 1.0;
                    let at = v3(side * (HALF + deep - out + 0.35 * noise1(y * 0.13 + 40.0 * s as f32)), y, 0.62 + level as f32 * tall * 2.0);
                    let c = blend(hue, self.colors[2], (level as f32 / LEVELS as f32 * 0.55 + 0.25 * h).min(1.0));
                    let power = 0.05 + 0.26 * w.level + 2.3 * push * push + 1.5 * wave;
                    let glow = tint(c, power * (1.0 - 0.35 * far));
                    let turn = Quat::about(v3(h - 0.5, 0.3, h2 - 0.5), 0.05 * (h - 0.5) + self.open * (h2 - 0.5) * 0.9);
                    shot.blocks.push(Block::new(Stuff::Worn, at, v3(deep, LONG * 0.485, tall * 0.97), turn).color([0.15, 0.13, 0.17], 0.5).glow(glow, 0.15 + 0.8 * wave).seed(h * 9.0));
                }
            }
            for col in 0..4 {
                let id = row * 91 + col;
                let note = self.tiles[row.rem_euclid(RING as i32) as usize][col as usize];
                let h = hash(id);
                let c = blend(self.colors[2], if h > 0.5 { self.colors[0] } else { self.colors[1] }, 0.5 + 0.5 * (h * 50.0).sin());
                let power = 0.03 + 0.16 * w.level * h + 2.4 * note + 0.6 * wave;
                let at = v3((col as f32 - 1.5) * LONG * 0.96, y, -0.16 - 0.05 * note + 0.03 * h);
                shot.blocks.push(Block::new(Stuff::Tile, at, v3(LONG * 0.46, LONG * 0.47, 0.16), Quat::default()).color([0.05, 0.05, 0.07], 0.3).glow(tint(c, power), 0.0).seed(h * 7.0));
                if note > 0.25 {
                    shot.glows.push(Glow::new(Air::Halo, at + v3(0.0, 0.0, 0.35), 0.9, tint(c, 0.28 * note)));
                    if note > 0.6 {
                        shot.light(at + v3(0.0, 0.0, 0.5), 3.4, tint(c, 2.4 * note));
                    }
                }
            }
            // A ceiling with gaps.
            for col in 0..3 {
                let id = row * 53 + col + 7;
                let h = hash(id);
                if h > 0.72 {
                    continue;
                }
                let drop = w.band(0.5 + 0.15 * col as f32) * h;
                let at = v3((col as f32 - 1.0) * 1.95, y, 6.9 - 0.8 * drop + 2.4 * self.open * h);
                let c = blend(self.colors[1], self.colors[0], col as f32 * 0.5);
                shot.blocks.push(Block::new(Stuff::Worn, at, v3(0.95, LONG * 0.485, 0.6), Quat::default()).color([0.12, 0.11, 0.15], 0.5).glow(tint(c, 0.10 + 0.4 * w.level + 1.2 * drop + wave), 0.15).seed(h * 5.0));
            }
        }
        // The waves themselves are lamps.
        for v in self.waves.iter().rev().take(4) {
            let c = if v.way > 0.0 { self.colors[0] } else { self.colors[1] };
            shot.light(v3(0.0, v.y, 2.4), 6.0, tint(c, 2.2 * v.power));
        }
        let glare = lerp(0.12, 0.7, smoothstep(0.1, 0.9, w.level));
        shot.glows.push(Glow::new(Air::Halo, v3(0.0, self.y + 34.0, 2.6), 6.5, tint(end, glare)));
        if let Some(cat) = &self.cat {
            let k = 0.35 + 0.5 * w.level + 0.8 * self.wave(cat.at.y);
            let light = around(tint(self.colors[0], k), tint(self.colors[1], k), tint(self.colors[1], 0.25 * k), tint(self.colors[2], 0.9));
            cat.draw(w, shot, &light, 0.55);
        }
        self.bits.draw(shot);
    }

    fn door(&self, _w: &World) -> Option<Door> {
        Some(Door { at: v3(0.0, self.y + 24.0, 2.6), face: v3(0.0, -1.0, 0.0), half: 1.4, water: None })
    }
}

