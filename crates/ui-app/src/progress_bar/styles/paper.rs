//! Paper: the pop-up book of the metal story. Everything lies folded flat ahead of the warrior and
//! jumps up to the beat as they run past: a village, a forest, snow, burning land and the temple at
//! the end. All figures are cut out of the story itself.

use std::f32::consts::TAU;

use super::parade::{land, Parade, Row, LANDS};
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep, Rgb, Rng, Spring};
use crate::progress_bar::scene::sheet::{Cut, Sheet, Stand};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN, SIDE};

/// Where everything stands.
const GROUND: f32 = -7.0;
/// Big things and small ones in front of them.
const ROWS: [Row; 2] = [Row { names: ["home", "wood", "snow", "fire"], gap: (27.0, 47.0) }, Row { names: ["yard", "moss", "frost", "ash"], gap: (34.0, 74.0) }];
const SMALL: usize = 1;
/// Scraps of paper that drift through the air: leaves, needles, snow and embers.
const DRIFT: [[Rgb; 2]; LANDS] = [
    [[0.89, 0.42, 0.16], [0.96, 0.72, 0.30]],
    [[0.36, 0.48, 0.20], [0.72, 0.66, 0.30]],
    [[0.96, 0.98, 1.00], [0.75, 0.85, 0.96]],
    [[1.00, 0.55, 0.16], [0.85, 0.16, 0.14]],
];
const CREAM: Rgb = [1.0, 0.92, 0.80];
const CLASSES: [&str; 3] = ["knight", "berserk", "fire"];
/// Pictures of a run and of a strike.
const STEPS: usize = 10;
const STRIKE: [f32; 7] = [0.00, 0.05, 0.09, 0.13, 0.18, 0.26, 0.36];
const STRIKE_LONG: f32 = 0.52;

struct Foe {
    x: f32,
    cut: Cut,
    up: Spring,
}

/// One half of a foe that has been cut in two.
struct Half {
    cut: Cut,
    at: [f32; 2],
    v: [f32; 2],
    turn: f32,
    spin: f32,
    age: f32,
}

/// A scrap of paper in the air.
struct Scrap {
    at: [f32; 2],
    v: [f32; 2],
    turn: f32,
    spin: f32,
    size: f32,
    rgb: Rgb,
    age: f32,
    life: f32,
    /// Falls slowly like a leaf, or rises like an ember.
    light: f32,
}

struct Crow {
    at: [f32; 2],
    v: [f32; 2],
    flap: f32,
}

struct Dragon {
    x: f32,
    speed: f32,
    flap: f32,
    /// Time since it began to spit fire.
    fire: f32,
}

pub struct Paper {
    way: Parade,
    /// How far the page is open in every column.
    open: Vec<Spring>,
    /// How far the world has moved past the warrior.
    walked: f32,
    speed: f32,
    run: f32,
    strike: Option<f32>,
    class: usize,
    level: usize,
    /// Glows for a moment after new armour.
    proud: f32,
    foe: Option<Foe>,
    rest: f32,
    bolt: Option<[f32; 2]>,
    halves: Vec<Half>,
    scraps: Vec<Scrap>,
    crows: Vec<Crow>,
    dragon: Option<Dragon>,
    last_head: f32,
    sheet: &'static Sheet,
    rng: Rng,
}

/// What the warrior wears at this point of the song.
fn level(head: f32, w: f32) -> usize {
    [0.18, 0.44, 0.74].iter().filter(|&&k| head > k * w).count()
}

impl Paper {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let sheet = Sheet::paper();
        let mut rng = Rng::new(seed, 6);
        let way = Parade::new(sheet, &ROWS, 0.34, &mut rng, stage.w, head);
        Self {
            way,
            open: (0..ROW_LEN).map(|i| Spring { x: if (i as f32 + 0.5) / ROW_LEN as f32 * stage.w < head { 1.0 } else { 0.0 }, v: 0.0 }).collect(),
            walked: 0.0,
            speed: 0.0,
            run: 0.0,
            strike: None,
            class: (rng.unit() * 2.999) as usize,
            level: level(head, stage.w),
            proud: 0.0,
            foe: None,
            rest: 2.0,
            bolt: None,
            halves: Vec::new(),
            scraps: Vec::new(),
            crows: Vec::new(),
            dragon: None,
            last_head: head,
            sheet,
            rng,
        }
    }

    fn burst(&mut self, x: f32, y: f32, count: usize, force: f32, colors: [Rgb; 2]) {
        for _ in 0..count {
            let r = &mut self.rng;
            let angle = r.range(0.1, 3.0);
            let v = force * r.range(0.3, 1.0);
            self.scraps.push(Scrap {
                at: [x + r.signed() * 4.0, y + r.signed() * 4.0],
                v: [angle.cos() * v, angle.sin() * v],
                turn: r.range(0.0, TAU),
                spin: r.signed() * 14.0,
                size: r.range(0.7, 1.7),
                rgb: colors[r.below(2)],
                age: 0.0,
                life: r.range(0.7, 1.6),
                light: 0.0,
            });
        }
    }

    /// The world runs past, and what leaves it on the left is made anew on the right.
    fn travel(&mut self, m: &Moment) {
        let a = m.audio;
        // A hit stops the world for the blink of an eye.
        let held = self.strike.is_some_and(|t| (0.08..0.20).contains(&t));
        let pace = if a.loud < 0.02 { 0.0 } else { 15.0 + 30.0 * a.loud * (0.6 + 0.4 * a.heat) };
        ease(&mut self.speed, pace, 0.25, m.dt);
        let way = self.speed * m.dt * if held { 0.1 } else { 1.0 };
        self.walked += way;
        if !held {
            self.run += way / 27.0;
        }

        let w = m.stage.w;
        let jumped = (m.head - self.last_head).abs() > 30.0;
        self.last_head = m.head;
        if jumped {
            (self.foe, self.bolt, self.strike) = (None, None, None);
        }
        let awake = self.way.step(way, m, &mut self.rng);
        for (x, l) in awake.into_iter().take(12) {
            self.burst(x, GROUND + 2.0, 3, 46.0, DRIFT[l]);
            if self.crows.len() < 5 && self.rng.chance(0.16) {
                let v = [self.rng.range(18.0, 44.0), self.rng.range(16.0, 30.0)];
                self.crows.push(Crow { at: [x, GROUND + 24.0], v, flap: self.rng.unit() });
            }
        }
        for (i, o) in self.open.iter_mut().enumerate() {
            let x = (i as f32 + 0.5) / ROW_LEN as f32 * w;
            let slow = 1.0 / (1.0 + (x - m.head).abs() / 200.0);
            o.step(smoothstep(m.head + 6.0, m.head - 16.0, x), 2.6 * slow.max(0.4), 0.42, m.dt);
            o.x = o.x.clamp(0.0, 1.5);
        }
    }

    /// Foes come in loud parts and are cut in two on the beat.
    fn fight(&mut self, m: &Moment) {
        let a = m.audio;
        let now = level(m.head, m.stage.w);
        if now > self.level {
            self.proud = 1.0;
            self.burst(m.head, 8.0, 18, 95.0, [CREAM, [1.0, 0.70, 0.24]]);
        }
        self.level = now;
        self.proud *= (-m.dt / 0.7).exp();

        self.rest -= m.dt * (0.35 + 1.3 * a.loud);
        if self.foe.is_none() && self.rest < 0.0 && (a.kick || a.beat) && a.loud > 0.12 && m.head + 90.0 < m.stage.w {
            let all = self.sheet.all("foe");
            // The rival only comes near the end.
            let n = if self.level == 3 { all.len() } else { all.len() - 1 };
            self.foe = Some(Foe { x: m.head + 78.0, cut: all[self.rng.below(n)], up: Spring::default() });
            self.rest = self.rng.range(2.2, 5.0);
        }
        let mage = self.class == 2 && self.level > 0;
        let reach = if mage { 62.0 } else { 25.0 + 4.0 * self.level as f32 };
        if let Some(f) = &mut self.foe {
            f.x -= (self.speed + 6.0) * m.dt;
            f.up.step(1.0, 3.6, 0.36, m.dt);
            let near = f.x - m.head;
            if self.strike.is_none() && near < reach && (a.beat || a.kick || near < reach - 9.0) {
                self.strike = Some(0.0);
                if mage {
                    self.bolt = Some([m.head + 16.0, 8.0]);
                }
            }
        }
        if let Some(t) = &mut self.strike {
            *t += m.dt;
        }
        if let (Some(b), Some(f)) = (&mut self.bolt, &self.foe) {
            b[0] += 260.0 * m.dt;
            b[1] += (6.0 - b[1]) * m.dt * 4.0;
            if b[0] >= f.x - 4.0 {
                self.bolt = None;
                self.fell(m, [1.0, 0.62, 0.20]);
            }
        } else if !mage && self.strike.is_some_and(|t| t > 0.09) && self.foe.is_some() {
            self.fell(m, [0.86, 0.12, 0.14]);
        }
        if self.strike.is_some_and(|t| t > STRIKE_LONG) {
            self.strike = None;
        }
        // Drops call the dragon.
        if a.drop > 0.35 && self.dragon.is_none() {
            self.dragon = Some(Dragon { x: m.stage.w + 60.0, speed: m.stage.w / 3.4 + 60.0, flap: 0.0, fire: -0.6 });
        }
    }

    /// The foe falls apart.
    fn fell(&mut self, m: &Moment, color: Rgb) {
        let Some(f) = self.foe.take() else { return };
        let split = self.rng.range(0.42, 0.56);
        let tall = f.cut.tall();
        for (from, to, up) in [(0.0, split, 1.0), (split, 1.0, 0.0)] {
            self.halves.push(Half {
                cut: f.cut.slice(from, to),
                at: [f.x, GROUND + tall * (1.0 - (from + to) * 0.5)],
                v: [self.rng.range(46.0, 90.0) * (0.45 + 0.75 * up), 40.0 + 66.0 * up],
                turn: 0.0,
                spin: self.rng.range(4.0, 8.0) * if up > 0.5 { -1.0 } else { 0.6 },
                age: 0.0,
            });
        }
        self.burst(f.x, GROUND + 15.0, 14, 110.0 + 60.0 * m.audio.bass, [color, CREAM]);
    }

    fn fly(&mut self, m: &Moment) {
        for h in &mut self.halves {
            h.age += m.dt;
            h.v[1] -= 250.0 * m.dt;
            h.at[0] += (h.v[0] - self.speed) * m.dt;
            h.at[1] += h.v[1] * m.dt;
            h.turn += h.spin * m.dt;
        }
        self.halves.retain(|h| h.at[1] > -40.0);

        let rate = 0.012 * m.head * (0.4 + 1.6 * m.audio.loud);
        if self.scraps.len() < 260 && self.rng.rate(rate, m.dt) {
            let r = &mut self.rng;
            let x = r.unit() * m.head;
            let l = land(x, m.stage.w);
            // Embers rise, everything else falls.
            let rises = l == LANDS - 1;
            self.scraps.push(Scrap {
                at: [x, if rises { GROUND + 4.0 } else { r.range(26.0, m.stage.up - 8.0) }],
                v: [r.range(-14.0, 2.0), 0.0],
                turn: r.range(0.0, TAU),
                spin: r.signed() * 5.0,
                size: r.range(0.55, 1.15),
                rgb: DRIFT[l][r.below(2)],
                age: 0.0,
                life: r.range(1.8, 3.6),
                light: if rises { 1.0 } else { -1.0 },
            });
        }
        for s in &mut self.scraps {
            s.age += m.dt;
            let sway = 16.0 * noise1(s.at[1] * 0.08 + s.turn * 0.2 + s.age);
            if s.light == 0.0 {
                s.v[1] -= 190.0 * m.dt;
                s.v[0] *= (-m.dt * 1.4).exp();
            } else {
                ease(&mut s.v[0], sway - self.speed * 0.4, 0.4, m.dt);
                ease(&mut s.v[1], s.light * lerp(9.0, 24.0, (s.light + 1.0) * 0.5) * (1.0 + m.audio.bass), 0.4, m.dt);
            }
            s.at[0] += s.v[0] * m.dt;
            s.at[1] += s.v[1] * m.dt;
            s.turn += s.spin * m.dt;
        }
        self.scraps.retain(|s| s.age < s.life && s.at[1] > -24.0);

        for c in &mut self.crows {
            c.flap += m.dt * 3.0;
            c.v[1] += 6.0 * m.dt;
            c.at[0] += c.v[0] * m.dt;
            c.at[1] += c.v[1] * m.dt;
        }
        let (w, up) = (m.stage.w, m.stage.up);
        self.crows.retain(|c| c.at[1] < up && c.at[0] < w + SIDE);

        if let Some(d) = &mut self.dragon {
            d.x -= d.speed * m.dt;
            d.flap += m.dt * 1.5;
            d.fire += m.dt;
            if d.x < -80.0 {
                self.dragon = None;
            }
        }
    }

    fn warrior(&self) -> Cut {
        // Without any music they stand and wait.
        let name = |who: &str, act: &str, i: usize| self.sheet.get(&format!("{who}{}{act}{i}", self.level));
        let who = CLASSES[self.class];
        if let Some(t) = self.strike {
            return name(who, "hit", STRIKE.iter().rposition(|&k| t >= k).unwrap_or(0));
        }
        if self.speed < 3.0 {
            return name(who, "hit", 6);
        }
        let runner = if self.level == 0 { CLASSES[0] } else { who };
        name(runner, "run", (self.run * STEPS as f32) as usize % STEPS)
    }
}

fn shadow(x: f32, y: f32, wide: f32, k: f32) -> Sprite {
    Sprite { axis: [wide, 0.0], ..Sprite::round(Shape::Glow, x, y, 3.4, [0.0; 3], k) }
}

impl Scene for Paper {
    fn step(&mut self, m: &Moment) {
        self.travel(m);
        self.fight(m);
        self.fly(m);
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        let a = m.audio;
        let w = m.stage.w;
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            *cell = [self.open[i].x, 0.0, 0.0, 0.0];
        }
        for (i, cell) in pic.row_mut(1).iter_mut().enumerate() {
            *cell = [a.band((i as f32 + 0.5) / ROW_LEN as f32), 0.0, 0.0, 0.0];
        }
        pic.knobs[0] = [GROUND, self.walked, self.proud, 0.0];

        let out = &mut pic.front;
        if let Some(d) = &self.dragon {
            let cut = self.sheet.get(&format!("dragon{}", (d.flap * 8.0) as usize % 8));
            let y = 20.0 + 4.0 * (d.x * 0.02).sin();
            if d.fire > 0.0 {
                // A stream of fire from its mouth down to the ground.
                let mouth = [d.x - 32.0, y + 11.0];
                out.push(Sprite::glow(mouth[0] - 18.0, mouth[1] - 14.0, 30.0, [0.6, 0.24, 0.05]));
                for i in 0..7 {
                    let k = (i as f32 + (d.fire * 5.0).fract()) / 7.0;
                    let at = |k: f32| [mouth[0] - 34.0 * k, mouth[1] - 22.0 * k - 12.0 * k * k];
                    let hot = [1.0, lerp(0.86, 0.46, k), lerp(0.46, 0.12, k)];
                    out.push(Sprite::along(Shape::Flame, at(k + 0.12), at(k - 0.22), lerp(1.6, 6.0, k), hot, 0.9 * (1.0 - k * k)).with(i as f32 * 0.37, 0.0));
                }
            }
            out.push(cut.sprite(d.x, y, Stand { size: 0.86, flip: true, ..Stand::default() }));
        }

        // The temple at the end is always in sight.
        let goal = self.sheet.get("goal");
        let lit = smoothstep(w - 90.0, w - 14.0, m.head);
        out.push(Sprite::glow(w - 6.0, 6.0, 30.0 + 20.0 * lit, [0.9, 0.38, 0.10].map(|c| c * (0.16 + 0.6 * lit) * (0.7 + 0.5 * a.pulse))));
        out.push(goal.sprite(w - 6.0, GROUND + 0.5, Stand { size: 0.80, tint: [lerp(0.50, 1.0, lit); 3], ..Stand::default() }));

        for t in self.way.things.iter().filter(|t| t.row != SMALL).chain(self.way.things.iter().filter(|t| t.row == SMALL)) {
            let y = if t.row == SMALL { GROUND - 2.0 } else { GROUND + 0.6 };
            let played = smoothstep(m.head + 16.0, m.head - 4.0, t.x);
            // Laid down it is in the shade.
            let tone = lerp(0.42, 1.0, played) * lerp(0.75, 1.0, t.up.x.min(1.0));
            if t.up.x > 0.2 {
                let warm = if t.land == LANDS - 1 && t.row != SMALL { (0.22 + 0.5 * a.bass) * played } else { 0.0 };
                if warm > 0.01 {
                    out.push(Sprite::glow(t.x, y + 7.0, 17.0, [0.95 * warm, 0.36 * warm, 0.08 * warm]));
                }
                out.push(shadow(t.x + 2.0, y, t.cut.wide() * 0.55, 0.5 * played));
            }
            let flip = t.look * 7.0 % 1.0 > 0.5 && t.land > 0;
            out.push(t.cut.sprite(t.x, y, Stand { up: 0.10 + 0.90 * t.up.x, turn: t.turn.x * t.up.x.min(1.0), flip, tint: [tone; 3], ..Stand::default() }));
        }

        for c in &self.crows {
            let cut = self.sheet.get(&format!("crow{}", (c.flap * 6.0) as usize % 6));
            out.push(cut.sprite(c.at[0], c.at[1], Stand { size: 0.8, ..Stand::default() }));
        }
        if let Some(f) = &self.foe {
            out.push(shadow(f.x, GROUND - 1.5, 9.0, 0.55 * f.up.x.min(1.0)));
            out.push(f.cut.sprite(f.x, GROUND - 1.5, Stand { up: 0.06 + 0.94 * f.up.x, flip: true, ..Stand::default() }));
        }

        let proud = self.proud;
        if proud > 0.02 {
            out.push(Sprite::glow(m.head, 9.0, 34.0 + 16.0 * (1.0 - proud), [1.0 * proud, 0.74 * proud, 0.34 * proud]));
        }
        let still = if self.speed < 3.0 { 0.0 } else { (self.run * TAU * 2.0).sin().abs() };
        out.push(shadow(m.head, GROUND - 1.8, 11.0 - 2.0 * still, 0.6));
        out.push(self.warrior().sprite(m.head, GROUND - 1.8, Stand { size: 1.1, ..Stand::default() }));
        if let Some(b) = self.bolt {
            out.push(Sprite::glow(b[0], b[1], 20.0, [1.0, 0.48, 0.12]));
            out.push(Sprite::along(Shape::Flame, [b[0] + 5.0, b[1]], [b[0] - 15.0, b[1]], 5.5, [1.0, 0.8, 0.4], 1.0).with(m.time.fract(), 0.0));
        }

        for h in &self.halves {
            let turn = h.turn;
            out.push(h.cut.sprite(h.at[0], h.at[1], Stand { turn, flip: true, ..Stand::default() }));
        }
        for s in &self.scraps {
            let k = 1.0 - smoothstep(s.life * 0.7, s.life, s.age);
            // They turn over while they fly, so their width changes all the time.
            let flat = 0.25 + 0.75 * (s.turn * 1.3).cos().abs();
            let (sin, cos) = s.turn.sin_cos();
            let size = s.size * k;
            if s.light > 0.0 {
                out.push(Sprite::glow(s.at[0], s.at[1], 5.0 * size, s.rgb.map(|c| c * 0.7)));
            }
            out.push(Sprite::along(Shape::Block, [s.at[0] - cos * size, s.at[1] - sin * size], [s.at[0] + cos * size, s.at[1] + sin * size], size * flat, s.rgb, 1.0).with(0.0, 0.0));
        }
    }
}
