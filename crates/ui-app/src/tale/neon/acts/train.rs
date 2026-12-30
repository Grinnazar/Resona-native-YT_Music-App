//! The last train of the night. The carriage is almost empty: a cat sleeps on the long seat, next to
//! a record somebody bought. Straps swing, a can rolls about, rain runs over the glass, and the
//! lights of the quarter wander through the carriage in the rhythm of the song.

use std::f32::consts::FRAC_PI_2;

use super::weather::{blend, halos, hand, tint, Color, CYAN, GOLD, ORANGE, PINK, VIOLET};
use super::Act;
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep, Spring};
use crate::tale::neon::film::{Air, Block, Glow, Shot, Sky, Stuff, GROUPS};
use crate::tale::neon::folk::{light_of, thing, Cat};
use crate::tale::neon::lamp::Lamp;
use crate::tale::neon::model::{Set, Who};
use crate::tale::neon::space::{v3, Eye, Place, Quat, V3};
use crate::tale::neon::{prints, Door, World};
use crate::tale::Tick;

/// Where the light of the three windows comes in, along the carriage.
const INLETS: [f32; 3] = [-3.1, -0.1, 3.4];
/// The far houses come round again after so many metres.
const ROUND: f32 = 240.0;
/// Between these two the houses near the line can be seen.
const NEAR: [f32; 2] = [-36.0, 48.0];
/// Houses and lamps outside stand on the ground, the line runs high above it.
const GROUND: f32 = -11.0;
const TEAL: Color = [0.10, 0.85, 0.80];

const TALL: [([f32; 4], Color); 6] = [
    (prints::TALL_RAMEN, [1.0, 0.16, 0.08]),
    (prints::TALL_KARAOKE, [0.60, 0.22, 1.0]),
    (prints::TALL_BATH, [0.25, 0.42, 1.0]),
    (prints::TALL_DENKI, [0.10, 1.0, 0.55]),
    (prints::TALL_MAHJONG, [0.75, 1.0, 0.75]),
    (prints::TALL_HOTEL, [1.0, 0.22, 0.80]),
];
const WIDE: [([f32; 4], Color); 4] = [(prints::SIGN_RECORDS, PINK), (prints::SIGN_HOTEL, [1.0, 0.2, 0.8]), (prints::SIGN_CAFE, ORANGE), (prints::SIGN_GAME, CYAN)];
const GLASS: [(&str, Color); 5] = [("cat_sit", [1.0, 0.75, 0.40]), ("koi", ORANGE), ("moon", GOLD), ("crane", [0.5, 0.55, 1.0]), ("lotus", PINK)];

#[derive(Clone, Copy)]
enum Board {
    Tall(usize),
    Wide(usize),
    Moon,
    Eye,
    Glass(usize),
}

impl Board {
    fn color(self) -> Color {
        match self {
            Board::Tall(i) => TALL[i].1,
            Board::Wide(i) => WIDE[i].1,
            Board::Moon => [1.0, 0.35, 0.45],
            Board::Eye => TEAL,
            Board::Glass(i) => GLASS[i].1,
        }
    }
}

struct House {
    x: f32,
    y: f32,
    half: V3,
    seed: f32,
    color: Color,
    board: Option<Board>,
    /// Where the board hangs, seen from the middle of its roof.
    hang: [f32; 2],
    band: f32,
}

/// A lamp beside the line that runs past the windows.
struct Sweep {
    x: f32,
    color: Color,
    power: f32,
}

struct Strap {
    at: V3,
    along: Spring,
    aside: Spring,
    /// No two are quite as long.
    hz: f32,
}

struct Banner {
    at: V3,
    swing: Spring,
    pics: [[f32; 4]; 2],
}

pub struct Train {
    /// Metres the train has come, its speed and how it changes.
    gone: f32,
    fast: f32,
    push: f32,
    houses: Vec<House>,
    next_house: f32,
    far: Vec<House>,
    sweeps: Vec<Sweep>,
    next_color: usize,
    straps: Vec<Strap>,
    banners: Vec<Banner>,
    can: [f32; 3],
    cat: Option<Cat>,
    lamps: [Lamp; 8],
    inside: f32,
    fall: [Color; 3],
    shaft: f32,
    /// The other train, when it comes along: where its head is.
    other: Option<f32>,
    met: bool,
    along: f32,
    since: f32,
    bump: f32,
}

impl Train {
    pub fn new(w: &mut World, _t: &Tick) -> Self {
        let stage = w.library.stage(Set::Train);
        let mark = |n: &str| stage.as_ref().map(|s| s.mark(n)).unwrap_or_default();
        let marks = |n: &str| stage.iter().flat_map(|s| s.marks(n)).collect::<Vec<_>>();
        let curled = w.rng.range(-0.45, 0.25);
        let mut me = Self {
            gone: w.rng.range(0.0, 200.0),
            fast: 11.0,
            push: 0.0,
            houses: Vec::new(),
            next_house: 0.0,
            far: Vec::new(),
            sweeps: Vec::new(),
            next_color: 0,
            straps: Vec::new(),
            banners: Vec::new(),
            can: [w.rng.range(-0.5, 1.5), 0.0, 0.0],
            cat: Cat::new(w, "sleep", mark("cat"), curled),
            lamps: std::array::from_fn(|i| Lamp::new(true, i as i32 * 5 + 2)),
            inside: 0.8,
            fall: [[0.0; 3]; 3],
            shaft: 0.4,
            other: None,
            met: false,
            along: 0.0,
            since: 0.0,
            bump: 0.0,
        };
        for at in marks("strap") {
            let hz = 0.74 * w.rng.range(0.94, 1.06);
            me.straps.push(Strap { at, along: Spring::default(), aside: Spring { x: 0.08 * w.rng.signed(), v: 0.0 }, hz });
        }
        let posters = [prints::POSTER_LIVE, prints::POSTER_CAT, prints::POSTER_BATH, prints::POSTER_FM, prints::POSTER_WAVE];
        let first = w.rng.below(posters.len());
        for (i, at) in marks("banner").into_iter().enumerate() {
            me.banners.push(Banner { at, swing: Spring::default(), pics: [posters[(first + i * 2) % 5], posters[(first + i * 2 + 1) % 5]] });
        }
        for i in 0..30 {
            let x = i as f32 / 30.0 * ROUND + w.rng.range(-3.0, 3.0);
            let near = w.rng.unit();
            let half = v3(w.rng.range(4.0, 8.5), 4.0, 0.0);
            let top = lerp(4.0, 30.0, w.rng.unit().powi(2)) + 10.0 * near;
            let color = [PINK, CYAN, VIOLET, VIOLET, ORANGE][w.rng.below(5)];
            let (y, seed, band) = (lerp(30.0, 78.0, near), w.rng.range(1.0, 90.0), w.rng.unit());
            me.far.push(House { x, y, half: v3(half.x, half.y, (top - GROUND) * 0.5), seed, color, board: None, hang: [0.0; 2], band });
        }
        let mut x = NEAR[0];
        while x < NEAR[1] {
            x += me.build(w, x);
        }
        me.next_house = x - NEAR[1];
        me
    }

    /// A house beside the line, with its left edge at `x`. Returns the way to the next one.
    fn build(&mut self, w: &mut World, x: f32) -> f32 {
        let wide = w.rng.range(2.6, 5.2);
        let top = w.rng.range(-0.6, 3.4);
        let board = match w.rng.below(10) {
            0..=3 => Some(Board::Tall(w.rng.below(TALL.len()))),
            4 | 5 => Some(Board::Wide(w.rng.below(WIDE.len()))),
            6 => Some(Board::Moon),
            7 => Some(Board::Eye),
            8 => Some(Board::Glass(w.rng.below(GLASS.len()))),
            _ => None,
        };
        let hang = match board {
            Some(Board::Tall(_)) => [w.rng.signed() * (wide - 0.6), -0.7],
            Some(Board::Wide(_)) => [0.0, 0.75],
            Some(_) => [0.0, 1.9],
            None => [0.0; 2],
        };
        let y = w.rng.range(8.5, 13.0) + wide * 0.3;
        let color = board.map_or(VIOLET, Board::color);
        let (seed, band) = (w.rng.range(1.0, 90.0), w.rng.unit());
        self.houses.push(House { x: x + wide, y, half: v3(wide, 2.2, (top - GROUND) * 0.5), seed, color, board, hang, band });
        wide * 2.0 + w.rng.range(0.8, 7.0)
    }

    fn eye(&self, w: &World) -> Eye {
        let k = smoothstep(0.08, 0.86, self.along);
        let tall = (1.6 / w.aspect.max(0.5)).clamp(0.75, 1.9);
        // From the door along the carriage, then down to the seat where the cat sleeps.
        let start = Eye { at: v3(2.75, -1.02, 1.44), look: v3(-0.9, 1.2, 1.10), roll: 0.0, open: 1.02 };
        let end = Eye { at: v3(-0.50, -0.14, 0.87), look: v3(-0.04, 1.25, 0.82), roll: 0.0, open: 0.80 };
        let mut e = start.mix(&end, k);
        let h = hand(w.t, w.seed, lerp(0.022, 0.009, k));
        // The carriage rocks; every joint of the rails can be felt.
        let rock = v3(0.0, 0.010 * noise1(w.t * 0.9), 0.0035 * self.bump * (self.since * 34.0).sin());
        e.at += h + rock;
        e.look += h * -1.0 + rock * 0.4;
        e.roll += 0.008 * noise1(w.t * 0.6 + 4.0) + 0.004 * self.bump;
        e.open = (e.open * tall.sqrt()).min(1.5);
        e
    }
}

impl Act for Train {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, w.audio);
        self.since += dt;
        self.along = (t.since() / t.chapter().len().max(6.0)).clamp(0.0, 1.0);
        // The louder the song, the faster the train.
        let before = self.fast;
        ease(&mut self.fast, 8.0 + 9.0 * w.level + 4.0 * w.heat, 1.5, dt);
        let push = (self.fast - before) / dt.max(1e-4);
        ease(&mut self.push, push, 0.10, dt);
        let way = self.fast * dt;
        self.gone += way;
        ease(&mut self.bump, 0.0, 0.16, dt);

        for h in &mut self.houses {
            h.x -= way;
        }
        self.houses.retain(|h| h.x + h.half.x > NEAR[0]);
        self.next_house -= way;
        while self.next_house <= 0.0 {
            let at = NEAR[1] + self.next_house;
            self.next_house += self.build(w, at);
        }

        // The other train meets us at the big moment.
        if !self.met && t.to_peak() < 0.6 {
            self.met = true;
            if t.to_peak() > -1.0 {
                self.other = Some(46.0);
            }
        }
        if let Some(x) = &mut self.other {
            *x -= (self.fast + 26.0) * dt;
        }
        self.other = self.other.filter(|x| *x > -190.0);

        if a.kick {
            self.bump = 0.5 + 0.8 * a.bass;
            let color = [GOLD, PINK, CYAN, VIOLET][self.next_color % 4];
            self.next_color += 1;
            if self.sweeps.len() < 4 {
                self.sweeps.push(Sweep { x: 11.0, color, power: 0.35 + 0.75 * a.bass });
            }
        }
        for s in &mut self.sweeps {
            s.x -= (self.fast + 9.0) * dt;
        }
        self.sweeps.retain(|s| s.x > -16.0);

        // What hangs swings as it would in a real carriage: against the push, and sideways over the joints.
        let lean = -(self.push / 9.8).clamp(-0.5, 0.5);
        let sway = 0.07 * noise1(w.t * 0.45);
        for (i, s) in self.straps.iter_mut().enumerate() {
            if a.kick {
                s.aside.v += (0.45 + 0.9 * a.bass) * (0.8 + 0.4 * hash(i as i32)) * if s.aside.v < 0.0 { -1.0 } else { 1.0 };
            }
            if a.snare {
                s.along.v += 0.55 * w.level * (0.7 + 0.6 * hash(i as i32 + 40));
            }
            s.along.step(lean, s.hz, 0.10, dt);
            s.aside.step(sway, s.hz, 0.09, dt);
            s.along.x = s.along.x.clamp(-0.9, 0.9);
            s.aside.x = s.aside.x.clamp(-0.55, 0.55);
        }
        for (i, b) in self.banners.iter_mut().enumerate() {
            if a.snare {
                b.swing.v += 0.5 * w.level * if i % 2 == 0 { 1.0 } else { -1.0 };
            }
            b.swing.step(lean * 0.9 + 0.03 * noise1(w.t * 0.8 + i as f32 * 5.0), 0.92, 0.14, dt);
        }
        // The can rolls against the push, and slows down by itself.
        let [x, v, turn] = &mut self.can;
        *v += (-0.5 * self.push + 0.30 * noise1(w.t * 0.35 + 9.0) - 0.35 * *v) * dt;
        *x += *v * dt;
        *turn += *v * dt / 0.033;
        if *x < -2.6 && *v < 0.0 || *x > 3.0 && *v > 0.0 {
            *v *= -0.45;
        }
        *x = x.clamp(-2.65, 3.05);

        if a.drop > 0.0 {
            for l in &mut self.lamps {
                l.hurt(0.3 + 0.6 * a.drop);
            }
        } else if a.snare && w.rng.chance(0.10) {
            let i = w.rng.below(8);
            self.lamps[i].hurt(0.35);
        }
        for l in &mut self.lamps {
            l.step(dt);
        }
        // Loud music leaves the carriage to the light of the town.
        let goal = lerp(1.0, 0.42, smoothstep(0.25, 0.85, w.level * (0.5 + 0.5 * w.heat)));
        ease(&mut self.inside, goal, 0.9, dt);

        // What the signs, the lamps and the other train throw into the carriage.
        let mut fall = [[0.0; 3]; 3];
        let mut add = |x: f32, soft: f32, c: Color, k: f32| {
            for (f, at) in fall.iter_mut().zip(INLETS) {
                let k = k * (-((x - at) / soft).powi(2)).exp();
                for (f, c) in f.iter_mut().zip(c) {
                    *f += c * k;
                }
            }
        };
        for h in &self.houses {
            if h.board.is_some() {
                add(h.x + h.hang[0], 3.4, h.color, (0.30 + 0.95 * w.band(0.1 + 0.8 * h.band) + 0.7 * w.kick * a.bass) * 9.0 / h.y);
            }
        }
        for s in &self.sweeps {
            add(s.x, 1.9, s.color, 2.0 * s.power);
        }
        if let Some(x) = self.other {
            let there = |at: f32| smoothstep(1.5, -1.5, x - at) * smoothstep(-122.0, -118.0, x - at);
            for (i, at) in INLETS.into_iter().enumerate() {
                let k = there(at) * (0.85 + 0.35 * (self.gone * 0.7 + i as f32 * 2.0).sin());
                for (f, c) in fall[i].iter_mut().zip([1.0, 0.74, 0.48]) {
                    *f += c * k;
                }
            }
        }
        for (f, g) in self.fall.iter_mut().flatten().zip(fall.iter().flatten()) {
            let tau = if *g > *f { 0.05 } else { 0.16 };
            ease(f, *g, tau, dt);
        }
        let shaft = 0.30 + 0.35 * w.level + 0.9 * w.key(40) + 0.5 * w.kick * a.bass;
        ease(&mut self.shaft, shaft, 0.06, dt);
        if let Some(cat) = &mut self.cat {
            cat.step(w, dt);
        }
    }

    fn draw(&mut self, w: &World, shot: &mut Shot) {
        let a = &w.audio;
        shot.eye = self.eye(w);
        shot.stage = w.library.stage(Set::Train);
        let mean = self.lamps.iter().map(Lamp::glow).sum::<f32>() / 8.0;
        // The lamps hang on the same wire as the motors, and so does the song.
        let inside = self.inside * mean * (0.88 + 0.75 * w.kick * a.bass);
        let warm = [1.0, 0.86, 0.72];
        let mut set = |g: usize, c: Color, k: f32, own: f32| shot.lamps[g] = [c[0] * k, c[1] * k, c[2] * k, own];
        set(0, warm, 0.115 * inside, 0.55 * self.inside);
        set(1, [0.45, 0.9, 1.0], 0.8, 0.9);
        for (i, c) in self.fall.into_iter().enumerate() {
            set(2 + i, c, 2.6, 1.0);
        }
        set(5, PINK, 1.5 * self.shaft, self.shaft);
        set(6, [1.0, 0.72, 0.46], 1.1, 0.75 + 0.1 * noise1(w.t * 1.3));
        set(7, [0.20, 0.17, 0.46], 0.55 + 0.25 * w.level, 1.0);
        debug_assert_eq!(GROUPS, 8);
        shot.aux = [1.0; 16];
        for (i, l) in self.lamps.iter().enumerate() {
            shot.aux[1 + i] = l.glow();
        }
        shot.sky = Sky::Night;
        shot.knobs[0] = [0.17 + 0.10 * w.level, 0.045, 0.21, 0.24];
        shot.knobs[1] = [0.010, 0.013, 0.046, 0.6];
        shot.knobs[2] = [0.10, 0.04, 0.16, 0.6];
        // For the drops on the glass: how much the wind bends their way, and how far they have come.
        shot.knobs[3] = [smoothstep(5.0, 20.0, self.fast), self.gone * 0.055 + w.t * 0.12, 0.0, 0.0];
        shot.fog = [0.040, 0.020, 0.072, 0.0095];
        shot.haze = [0.10 + 0.08 * a.bass, 0.022, 0.12, 9.0];
        shot.mirror = Some(0.0);
        shot.wet = 0.62;
        shot.rain = 0.0;
        shot.look.exposure = 1.25 + 0.15 * a.flash;
        shot.look.split = 0.15 + 0.6 * a.flash;
        let all = self.fall.iter().fold([0.0; 3], |s: Color, c| [s[0] + c[0], s[1] + c[1], s[2] + c[2]]);
        let near = blend(tint(warm, 0.42 * inside), tint(all, 0.16), 0.45);
        shot.ambient = Some([[near[0] * 0.5, near[1] * 0.5, near[2] * 0.5, 1.0], [near[0], near[1], near[2], 1.0]]);
        halos(shot, 0.35);
        let Some(stage) = shot.stage.clone() else { return };

        // ---- outside
        for (i, h) in self.far.iter().enumerate() {
            let x = (h.x - self.gone).rem_euclid(ROUND) - ROUND * 0.42;
            let at = v3(x, h.y, GROUND + h.half.z);
            let k = 0.45 + 0.6 * w.level + 0.9 * w.kick * a.bass;
            shot.blocks.push(Block::new(Stuff::Tower, at, h.half, Quat::default()).color([0.030, 0.028, 0.050], 0.7).glow(tint(h.color, k), 0.25 + 0.75 * w.level).pic([if i % 4 == 0 { 0.8 } else { 0.0 }, 0.0, 0.0, 0.0]).seed(h.seed));
        }
        for h in &self.houses {
            let top = GROUND + 2.0 * h.half.z;
            shot.blocks.push(Block::new(Stuff::Tower, v3(h.x, h.y, GROUND + h.half.z), h.half, Quat::default()).color([0.055, 0.048, 0.075], 0.7).glow(tint(h.color, 0.5), 0.15).pic([0.5, 0.0, 0.0, 0.0]).seed(h.seed));
            let Some(board) = h.board else { continue };
            let k = 0.45 + 1.0 * w.band(0.1 + 0.8 * h.band) + 0.8 * w.kick * a.bass;
            let at = v3(h.x + h.hang[0], h.y - h.half.y - 0.35, top + h.hang[1]);
            let mut card = |half: V3, pic: [f32; 4]| shot.blocks.push(Block::new(Stuff::Print, at, half, Quat::default()).pic(pic).glow([1.5 * k; 3], 0.0));
            match board {
                Board::Tall(i) => card(v3(0.52, 0.12, 2.16), TALL[i].0),
                Board::Wide(i) => card(v3(2.3, 0.12, 0.55), WIDE[i].0),
                Board::Moon => card(v3(1.35, 0.12, 1.8), prints::AD_MOON),
                Board::Eye => card(v3(1.35, 0.12, 1.8), prints::AD_EYE),
                Board::Glass(i) => {
                    let signs = w.library.signs();
                    if let Some(sign) = signs.as_ref().and_then(|s| s.get(GLASS[i].0)).filter(|_| h.x.abs() < 26.0) {
                        let size = 3.4 / sign.size[1].max(sign.size[0]);
                        let corner = at - v3(sign.size[0] * size * 0.5, 0.0, sign.size[1] * size * 0.5);
                        sign.draw(shot, &sign.bent(0, 0, 0.0), &Place::new(corner, Quat::default(), size), 1.7, 1.15 * k, 1.0, 4, |_, c| c);
                    }
                }
            }
            shot.glows.push(Glow::new(Air::Halo, at - v3(0.0, 0.3, 0.0), 3.6, tint(h.color, 0.10 * k)));
        }
        for s in &self.sweeps {
            // The pole and its lamp, blurred by the speed.
            let at = v3(s.x, 3.5, 2.75);
            shot.blocks.push(Block::new(Stuff::Plain, v3(s.x, 3.6, 0.0), v3(0.07, 0.07, 2.85), Quat::default()).color([0.02, 0.02, 0.03], 0.6));
            shot.glows.push(Glow::line(Air::Beam, at - v3(0.45, 0.0, 0.0), at + v3(0.45, 0.0, 0.0), 0.10, tint(s.color, 2.6 * s.power)));
            shot.glows.push(Glow::new(Air::Halo, at, 1.7, tint(s.color, 0.55 * s.power)));
        }
        if let Some(head) = self.other {
            for car in 0..6 {
                let mid = head + 10.0 + car as f32 * 20.4;
                if !(-34.0..44.0).contains(&mid) {
                    continue;
                }
                shot.blocks.push(Block::new(Stuff::Plain, v3(mid, 4.1, 1.05), v3(10.0, 1.3, 1.45), Quat::default()).color([0.10, 0.11, 0.15], 0.35).pic([6.0, 0.0, 0.0, 0.0]));
                shot.blocks.push(Block::new(Stuff::Plain, v3(mid, 2.79, 0.55), v3(10.0, 0.02, 0.07), Quat::default()).color([0.02; 3], 0.4).glow(tint(PINK, 0.9), 0.0));
                for i in 0..8 {
                    let x = mid - 8.6 + i as f32 * 2.46;
                    let flat = |at: V3, half: V3, glow: Color| Block::new(Stuff::Plain, at, half, Quat::default()).color([0.012; 3], 0.4).glow(glow, 0.0);
                    shot.blocks.push(flat(v3(x, 2.80, 1.42), v3(0.86, 0.02, 0.42), [0.40, 0.25, 0.14]));
                    shot.blocks.push(flat(v3(x, 2.785, 1.72), v3(0.80, 0.02, 0.035), [1.5, 1.2, 0.9]));
                    // Somebody sits or stands in there.
                    for j in 0..2 {
                        let h = hash(car * 16 + i * 2 + j + 7);
                        if h < 0.8 {
                            let (a, tall) = (x - 0.42 + 0.84 * j as f32 + 0.3 * (h - 0.3), if h < 0.2 { 0.30 } else { 0.16 });
                            shot.blocks.push(flat(v3(a, 2.775, 1.00 + tall * 0.5), v3(0.19, 0.015, tall * 0.5), [0.0; 3]));
                            shot.blocks.push(flat(v3(a, 2.775, 1.08 + tall), v3(0.085, 0.015, 0.11), [0.0; 3]));
                        }
                    }
                }
            }
        }
        for i in 0..90 {
            let h = |k: i32| hash(i * 11 + k);
            let fall = 7.0 + 2.0 * h(3);
            let x = (h(0) * 21.0 - self.gone).rem_euclid(21.0) - 9.5;
            let p = v3(x, 1.9 + 5.0 * h(1) * h(1), 4.4 - (h(2) * 5.2 + w.t * fall).rem_euclid(5.2));
            let c = blend([0.55, 0.60, 0.95], tint(all, 0.6), 0.5);
            shot.glows.push(Glow::line(Air::Rain, p, p - v3(self.fast, 0.0, fall) * 0.030, 0.005 + 0.001 * p.y, tint(c, 0.17)));
        }

        // ---- inside
        for b in &self.banners {
            let q = Quat::about(v3(0.0, 1.0, 0.0), b.swing.x);
            for (i, pic) in b.pics.iter().enumerate() {
                let at = b.at + q.turn(v3(0.0, -0.175 + 0.35 * i as f32, -0.28));
                shot.blocks.push(Block::new(Stuff::Print, at, v3(0.17, 0.002, 0.255), q * Quat::yaw(FRAC_PI_2)).pic(*pic).glow(tint(near, 0.35), 0.0));
            }
        }
        for s in &self.straps {
            let q = Quat::about(v3(0.0, 1.0, 0.0), -s.along.x) * Quat::about(v3(1.0, 0.0, 0.0), s.aside.x);
            let light = light_of(shot, s.at - v3(0.0, 0.0, 0.3));
            thing(shot, w, Who::Strap, Place::new(s.at, q, 1.0), [0.0; 4], [0.0; 4], &light);
        }
        let [x, _, turn] = self.can;
        let at = v3(x, 0.46, 0.034);
        let light = light_of(shot, at + v3(0.0, -0.1, 0.12));
        thing(shot, w, Who::Can, Place::new(at, Quat::about(v3(0.0, 1.0, 0.0), turn) * Quat::yaw(FRAC_PI_2), 1.0), [0.0; 4], [0.0; 4], &light);
        shot.glows.push(Glow::new(Air::Shade, v3(x, 0.46, 0.004), 0.075, [0.0; 3]).cover(0.6));
        let show = stage.mark("display");
        shot.blocks.push(Block::new(Stuff::Wave, show, v3(0.79, 0.0, 0.092), Quat::default()).color([1.0, 0.16, 0.03], 0.4).glow([1.0, 0.50, 0.08], 1.5).pic([0.0, 48.0, 7.0, 0.0]));
        // The record leans against the back of the seat; its disc looks out of the sleeve.
        let foot = stage.mark("record");
        let q = Quat::about(v3(0.0, 0.0, 1.0), -0.10) * Quat::about(v3(1.0, 0.0, 0.0), -0.26);
        let light = light_of(shot, foot + v3(0.0, -0.12, 0.2));
        let front = tint([light[3][0] + light[4][0], light[3][1] + light[4][1], light[3][2] + light[4][2]], 0.42);
        let lit = [front[0] + 0.10, front[1] + 0.10, front[2] + 0.12];
        let sleeve = prints::SLEEVES[(w.seed * 15.9) as usize % 16];
        shot.blocks.push(Block::new(Stuff::Plain, foot + q.turn(v3(0.0, 0.006, 0.160)), v3(0.160, 0.004, 0.160), q).color([0.02, 0.02, 0.03], 0.5));
        shot.blocks.push(Block::new(Stuff::Cover, foot + q.turn(v3(0.0, 0.0, 0.160)), v3(0.158, 0.0, 0.158), q).glow(lit, 0.0).color([sleeve[0], sleeve[1], sleeve[2]], sleeve[3]));
        shot.blocks.push(Block::new(Stuff::Vinyl, foot + q.turn(v3(0.075, 0.012, 0.162)), v3(0.150, 0.0, 0.150), q).pic(prints::LABEL).glow(lit, 0.0));
        if let Some(cat) = &self.cat {
            // The window behind it is the brightest thing here; without care only its outline would be left.
            let mut light = light_of(shot, cat.at + v3(0.0, -0.05, 0.22));
            light[2] = tint(light[2], 0.40);
            for i in [0, 1, 3, 4] {
                light[i] = blend(tint(light[i], 1.7), near, 0.35);
            }
            cat.draw(w, shot, &light, 0.55);
        }
        // Light in the damp air under the windows.
        for (f, x) in self.fall.iter().zip([-2.35, -0.15, 2.05]) {
            shot.glows.push(Glow::line(Air::Cone, v3(x, 1.40, 1.45), v3(x - 0.25, 0.15, 0.25), 0.85, tint(*f, 0.030)));
        }
    }

    fn door(&self, w: &World) -> Option<Door> {
        // Out of the window.
        let at = w.library.stage(Set::Train)?.marks("window").nth(1)?;
        Some(Door { at: at + v3(0.0, -0.02, -0.04), face: v3(0.0, -1.0, 0.0), half: 0.36, water: None })
    }
}
