//! 03 · Metal: molten rock. Every bead of it has its own temperature: the bass heats it from below,
//! the air turns it into a stiff dark crust, and eruptions tear that crust open again.

use std::f32::consts::PI;

use crate::progress_bar::scene::liquid::{follow_line, Jet, Liquid, Nature};
use crate::progress_bar::scene::rng::{curl, ease, fbm3, lerp, noise3, smoothstep, Rng};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Field, Moment, Picture, Scene, Stage};

const NATURE: Nature = Nature { level: 3.5, floor: 11.5, gravity: 360.0, liveliness: 0.86, thickness: 0.30, outside_life: 2.2, fresh: 0.72 };
const COLUMNS: usize = 160;

/// Gas breaking through the surface: the melt bulges, and jets of it shoot out of the tear.
struct Eruption {
    x: f32,
    width: f32,
    power: f32,
    age: f32,
}

/// Seconds the melt is pushed up by an eruption.
const BULGE: f32 = 0.10;

/// Gas on its way up. It waits below the surface as a dome until a hit lets it burst.
struct Gas {
    x: f32,
    y: f32,
    size: f32,
    age: f32,
    waits: f32,
}

/// Glowing particle that rides the hot air.
struct Ember {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    size: f32,
}

struct Haze {
    x: f32,
    y: f32,
    vx: f32,
    age: f32,
    life: f32,
    look: f32,
}

/// Pattern of the melt: patches of slag that get kneaded by the flow.
fn texture(x: f32, y: f32, t: f32) -> f32 {
    (0.5 + 0.85 * fbm3(x * 0.115, y * 0.17, t)).clamp(0.02, 1.0)
}

pub struct Lava {
    liquid: Liquid,
    field: Field,
    surface: Vec<f32>,
    line: Vec<f32>,
    /// Temperature of the rock below, one value per column.
    rock: Vec<f32>,
    gas: Vec<Gas>,
    eruptions: Vec<Eruption>,
    jets: Vec<Jet>,
    embers: Vec<Ember>,
    haze: Vec<Haze>,
    rng: Rng,
}

impl Lava {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let mut liquid = Liquid::new(stage, NATURE, head, seed);
        for b in &mut liquid.beads {
            // Cooler towards the old end of the flow and near the surface.
            let depth = (NATURE.level - b.y) / (NATURE.level + NATURE.floor);
            b.charge = 0.30 + 0.45 * depth + 0.10 * b.grain;
            b.grain = texture(b.x, b.y, 0.0);
        }
        Self {
            liquid,
            field: Field::default(),
            surface: vec![NATURE.level; COLUMNS],
            line: vec![NATURE.level; COLUMNS],
            rock: (0..COLUMNS).map(|i| if (i as f32) < head / stage.w * COLUMNS as f32 { 0.7 } else { 0.0 }).collect(),
            gas: Vec::new(),
            eruptions: Vec::new(),
            jets: Vec::new(),
            embers: Vec::new(),
            haze: Vec::new(),
            rng: Rng::new(seed, 6),
        }
    }

    fn line_at(&self, x: f32, w: f32) -> f32 {
        let f = (x / w * COLUMNS as f32 - 0.5).clamp(0.0, COLUMNS as f32 - 1.001);
        let i = f as usize;
        lerp(self.line[i], self.line[i + 1], f - i as f32)
    }

    fn erupt(&mut self, x: f32, width: f32, power: f32, w: f32) {
        let count = 1 + (power * 2.6) as usize;
        let lean = self.rng.signed() * 0.25;
        for i in 0..count {
            // Fanned out, each with its own strength, so no burst looks like another.
            let fan = if count > 1 { i as f32 / (count - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
            let r = &mut self.rng;
            let angle = lean + fan * r.range(0.18, 0.55) + r.signed() * 0.12;
            self.jets.push(Jet {
                x: x + angle.sin() * width * 0.8,
                angle,
                speed: r.range(125.0, 215.0) * (0.45 + 0.62 * power),
                time: r.range(0.04, 0.10) * (0.7 + 0.5 * power),
                age: 0.0,
                girth: 1.5,
            });
        }
        self.eruptions.push(Eruption { x, width, power, age: 0.0 });
        let y = self.line_at(x, w);
        for _ in 0..(3.0 + 11.0 * power) as usize {
            let r = &mut self.rng;
            self.embers.push(Ember {
                x: x + r.signed() * width * 0.6,
                y: y + r.unit() * 3.0,
                vx: r.normal() * 34.0,
                vy: r.range(40.0, 120.0) * (0.5 + 0.7 * power),
                age: 0.0,
                life: r.range(0.7, 2.2),
                size: r.range(0.45, 1.15),
            });
        }
    }

    fn hear(&mut self, m: &Moment) {
        let a = m.audio;
        let gate = self.liquid.gate;
        let density = (gate / 350.0).clamp(0.4, 4.5);

        // Gas gathers all the time, faster in loud parts.
        let limit = (3.0 + 5.0 * density) as usize;
        if self.gas.len() < limit && self.rng.rate(density * (0.7 + 3.5 * a.loud * a.mid + 2.5 * a.bass), m.dt) {
            let x = self.rng.range(6.0, (gate - 6.0).max(7.0));
            if self.gas.iter().all(|g| (g.x - x).abs() > 16.0) {
                let size = self.rng.range(2.6, 4.6) + 2.4 * a.bass * self.rng.unit();
                self.gas.push(Gas { x, y: -NATURE.floor + 1.0, size, age: 0.0, waits: self.rng.range(0.5, 2.4) });
            }
        }
        let hit = a.kick || (a.beat && a.bass > 0.55);
        let mut bursts = 0;
        for i in (0..self.gas.len()).rev() {
            let top = self.line_at(self.gas[i].x, m.stage.w);
            let g = &mut self.gas[i];
            g.age += m.dt;
            let ready = g.y > top - g.size - 2.5;
            if !ready {
                g.y += (26.0 + 30.0 * a.bass) * m.dt;
            } else {
                g.y += (top - g.size * 0.35 - g.y) * (m.dt * 9.0).min(1.0);
                g.waits -= m.dt;
            }
            if g.x > gate - 3.0 || g.age > 6.0 {
                self.gas.swap_remove(i);
            } else if ready && (g.waits < 0.0 || hit || a.drop > 0.0) {
                let (x, size) = (g.x, g.size);
                let force = if hit || a.drop > 0.0 { 0.45 + 0.55 * a.bass * a.loud } else { 0.28 };
                self.gas.swap_remove(i);
                self.erupt(x, size * 1.25, force * (0.6 + size * 0.09), m.stage.w);
                bursts += 1;
            }
        }
        if hit && bursts == 0 {
            let x = self.rng.unit() * gate;
            let width = self.rng.range(4.5, 9.0);
            self.erupt(x, width, 0.35 + 0.45 * a.bass * a.loud, m.stage.w);
        }
        if a.drop > 0.0 {
            for _ in 0..(density * 2.2) as usize + 1 {
                let (x, width) = (self.rng.range(8.0, (gate - 8.0).max(9.0)), self.rng.range(4.0, 7.5));
                let power = 0.85 + 0.40 * a.drop * self.rng.unit();
                self.erupt(x, width, power, m.stage.w);
            }
        }
        for e in &mut self.eruptions {
            e.age += m.dt;
        }
        self.eruptions.retain(|e| e.age < 0.14);
        let columns = COLUMNS as f32 / m.stage.w;
        let line = &self.line;
        self.liquid.spout(&mut self.jets, m.dt, |x| line[((x * columns) as usize).min(COLUMNS - 1)], 0.86);
    }

    fn flow(&mut self, m: &Moment) {
        const N: usize = 160;
        let w = m.stage.w;
        for g in &self.gas {
            let grown = smoothstep(0.0, 0.35, g.age);
            self.liquid.hollow(g.x, g.y, g.size * grown, 0.0, 34.0);
        }
        let lift: [f32; N] = std::array::from_fn(|i| {
            let x = i as f32 / (N - 1) as f32 * w;
            let slow = noise3(x * 0.022, m.time * 0.45, 1.0) * (90.0 + 170.0 * m.audio.bass);
            let burst: f32 = self.eruptions.iter().map(|e| {
                let q = (x - e.x) / e.width;
                e.power * (-q * q).exp() * ((e.age / BULGE).min(1.0) * PI).sin()
            }).sum();
            slow + burst * 1_350.0
        });
        self.liquid.step(m, |x| {
            let f = (x / w * (N - 1) as f32).clamp(0.0, N as f32 - 1.001);
            let i = f as usize;
            lerp(lift[i], lift[i + 1], f - i as f32)
        });

        // Quiet music lets everything cool down to a dull glow under a closed crust.
        let heating = 0.16 + 0.75 * m.audio.loud * (0.35 + 0.65 * m.audio.bass) + 0.45 * m.audio.heat;
        let line = std::mem::take(&mut self.line);
        let columns = COLUMNS as f32 / w;
        for b in &mut self.liquid.beads {
            if b.grain == 0.0 || b.life < 1.0 {
                b.grain = b.grain.max(0.02);
            }
            let top = line[((b.x * columns) as usize).min(COLUMNS - 1)];
            let below = top - b.y;
            let speed = (b.vx * b.vx + b.vy * b.vy).sqrt();
            let loss = if b.life < 1.0 {
                0.62
            } else if below < -3.0 {
                0.26
            } else {
                // Thin skin that cools; stirring brings fresh lava up.
                0.05 + 0.62 * smoothstep(4.0, 0.0, below) * (1.0 - 0.8 * smoothstep(26.0, 110.0, speed))
            };
            let gain = heating * smoothstep(4.0, 12.0, below) * (1.0 - b.charge);
            b.charge = (b.charge + (gain - loss * (0.25 + b.charge)) * m.dt).clamp(0.0, 1.0);
            b.stiff = 0.80 * smoothstep(0.42, 0.10, b.charge);
            // Hot lava is lighter and rises, like in a lava lamp.
            b.vy += (b.charge - 0.5) * 60.0 * m.dt;
        }
        self.line = line;
        for e in &self.eruptions {
            for b in &mut self.liquid.beads {
                let d = (b.x - e.x).abs() / (e.width * 1.1);
                if d < 1.0 {
                    b.charge = (b.charge + (1.0 - d) * 2.6 * m.dt * (0.4 + e.power)).min(1.0);
                }
            }
        }

        self.liquid.splat(&mut self.field, m.stage);
        self.liquid.surface(&self.field, &mut self.surface);
        follow_line(&mut self.line, &self.surface, m.dt);
        for (i, r) in self.rock.iter_mut().enumerate() {
            let covered = self.surface[i] > -NATURE.floor + 2.0;
            ease(r, if covered { 0.35 + 0.5 * m.audio.loud } else { 0.0 }, if covered { 1.2 } else { 2.2 }, m.dt);
        }
    }

    fn fly(&mut self, m: &Moment) {
        let gate = self.liquid.gate;
        let glow = 0.25 + m.audio.loud * (0.6 + 1.6 * m.audio.high + 1.5 * m.audio.heat);
        let mut due = 9.0 * glow * gate / 350.0 * m.dt + self.rng.unit();
        while due >= 1.0 {
            due -= 1.0;
            let x = self.rng.unit() * gate;
            let y = self.line_at(x, m.stage.w);
            let r = &mut self.rng;
            self.embers.push(Ember {
                x, y, vx: r.normal() * 5.0, vy: r.range(8.0, 34.0), age: 0.0, life: r.range(0.9, 2.6), size: r.range(0.35, 0.8),
            });
        }
        for e in &mut self.embers {
            e.age += m.dt;
            // Rising heat carries embers around in eddies.
            let (u, v) = curl(e.x * 0.034, e.y * 0.045 - m.time * 0.5, m.time * 0.35);
            let k = 1.0 - (-m.dt * 1.9).exp();
            e.vx += (u * 17.0 - e.vx) * k;
            e.vy += (v * 14.0 + 17.0 - e.vy) * k;
            e.x += e.vx * m.dt;
            e.y += e.vy * m.dt;
        }
        let top = m.stage.up;
        self.embers.retain(|e| e.age < e.life && e.y < top);

        if self.rng.rate(2.2 * gate / 350.0, m.dt) && self.haze.len() < 60 {
            let x = self.rng.unit() * gate;
            let y = self.line_at(x, m.stage.w) + 3.0;
            let r = &mut self.rng;
            self.haze.push(Haze { x, y, vx: r.normal() * 3.0, age: 0.0, life: r.range(2.2, 3.8), look: r.unit() });
        }
        for h in &mut self.haze {
            h.age += m.dt;
            h.x += (h.vx + 6.0 * noise3(h.x * 0.02, h.y * 0.03, m.time * 0.3)) * m.dt;
            h.y += (13.0 - 2.0 * h.age) * m.dt;
        }
        self.haze.retain(|h| h.age < h.life);
    }
}

impl Scene for Lava {
    fn step(&mut self, m: &Moment) {
        self.hear(m);
        self.flow(m);
        self.fly(m);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        std::mem::swap(&mut self.field, &mut pic.field);
        let w = m.stage.w;
        for h in &self.haze {
            let k = h.age / h.life;
            let a = 0.34 * smoothstep(0.0, 0.25, k) * (1.0 - k);
            pic.back.push(Sprite::round(Shape::Puff, h.x, h.y, 6.0 + 9.0 * k, [0.20, 0.15, 0.15], a).with(h.look, k * 0.7));
            if let Some(s) = pic.back.last_mut() {
                s.rgb = s.rgb.map(|c| c * a);
            }
        }
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            let t = (i as f32 + 0.5) / 256.0;
            let c = ((t * COLUMNS as f32) as usize).min(COLUMNS - 1);
            *cell = [self.line_at(t * w, w), 0.0, self.rock[c], 0.0];
        }
        pic.knobs[0] = [NATURE.floor, 0.0, 0.0, 0.0];

        for e in &self.embers {
            let k = e.age / e.life;
            let flicker = 0.75 + 0.25 * noise3(e.age * 14.0, e.x, 2.0);
            let hot = (1.0 - k) * flicker;
            let rgb = [1.0 * hot + 0.15 * (1.0 - k), 0.62 * hot * hot + 0.12 * hot, 0.22 * hot * hot * hot];
            let speed = (e.vx * e.vx + e.vy * e.vy).sqrt();
            if speed > 45.0 {
                let tail = 0.030;
                pic.front.push(Sprite::along(Shape::Streak, [e.x - e.vx * tail, e.y - e.vy * tail], [e.x, e.y], e.size * 0.95, rgb, 0.0));
            } else {
                pic.front.push(Sprite::glow(e.x, e.y, e.size * 3.4, rgb.map(|c| c * 0.85)));
                pic.front.push(Sprite::round(Shape::Ball, e.x, e.y, e.size * 0.62, [rgb[0] * 1.2, rgb[1] * 1.3, rgb[2] * 1.6], 0.0));
            }
        }
    }
}
