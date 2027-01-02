//! What stands along the way in the bars with a traveller: the world runs past to the left, and
//! things come to life where the song has been.

use crate::progress_bar::scene::rng::{hash, noise1, Rng, Spring};
use crate::progress_bar::scene::sheet::{Cut, Sheet};
use crate::progress_bar::scene::{Moment, SIDE};

/// The way has this many parts, each as long as the others and with things of its own.
pub const LANDS: usize = 4;

/// The part of the way at `x`.
pub fn land(x: f32, w: f32) -> usize {
    ((x.max(0.0) / w * LANDS as f32) as usize).min(LANDS - 1)
}

/// Things of one kind, side by side.
pub struct Row {
    /// What stands there in each part of the way: beginnings of names on the sheet.
    pub names: [&'static str; LANDS],
    /// From one to the next, in points.
    pub gap: (f32, f32),
}

pub struct Thing {
    pub x: f32,
    pub row: usize,
    /// Decides what exactly it is.
    pub look: f32,
    pub land: usize,
    pub cut: Cut,
    /// Whether the song has been here, and how far it has come to life (0 to 1, and a bit above).
    pub on: bool,
    pub up: Spring,
    /// How far it leans.
    pub turn: Spring,
}

pub struct Parade {
    pub things: Vec<Thing>,
    sheet: &'static Sheet,
    rows: &'static [Row],
    count: u32,
    /// How much they swing when they get up: 1 not at all.
    calm: f32,
}

impl Parade {
    pub fn new(sheet: &'static Sheet, rows: &'static [Row], calm: f32, rng: &mut Rng, w: f32, head: f32) -> Self {
        let mut p = Self { things: Vec::new(), sheet, rows, count: rng.below(50) as u32, calm };
        for (n, row) in rows.iter().enumerate() {
            let mut x = -SIDE + rng.range(0.0, row.gap.0);
            while x < w + SIDE {
                p.add(x, n, w, head);
                x += rng.range(row.gap.0, row.gap.1);
            }
        }
        p
    }

    fn choose(&self, row: usize, land: usize, look: f32) -> Cut {
        let all = self.sheet.all(self.rows[row].names[land]);
        all[((look * all.len() as f32) as usize).min(all.len() - 1)]
    }

    fn add(&mut self, x: f32, row: usize, w: f32, head: f32) {
        // The golden ratio never brings the same thing twice in a row.
        self.count += 1;
        let (look, land) = ((self.count as f32 * 0.618_034).fract(), land(x, w));
        let on = x < head;
        let up = Spring { x: if on { 1.0 } else { 0.0 }, v: 0.0 };
        self.things.push(Thing { x, row, look, land, cut: self.choose(row, land, look), on, up, turn: Spring::default() });
    }

    /// Moves everything by `way` points. Returns where something has just come to life.
    pub fn step(&mut self, way: f32, m: &Moment, rng: &mut Rng) -> Vec<(f32, usize)> {
        let (a, w) = (m.audio, m.stage.w);
        for t in &mut self.things {
            t.x -= way;
        }
        for (n, row) in self.rows.iter().enumerate() {
            let last = self.things.iter().filter(|t| t.row == n).map(|t| t.x).fold(f32::MIN, f32::max);
            if last + rng.range(row.gap.0, row.gap.1) < w + SIDE {
                self.add(w + SIDE, n, w, m.head);
            }
        }
        self.things.retain(|t| t.x > -SIDE - 12.0);

        let mut awake = Vec::new();
        for i in 0..self.things.len() {
            let t = &self.things[i];
            let here = land(t.x, w);
            // Whoever crosses a border goes to sleep and wakes up as something of the next land.
            let other = (here != t.land && t.up.x < 0.08).then(|| self.choose(t.row, here, t.look));
            let t = &mut self.things[i];
            if let Some(cut) = other {
                (t.land, t.cut) = (here, cut);
            }
            // They wake up with the beat, or at the latest when the traveller is past them.
            if !t.on && (t.x < m.head - 24.0 || (t.x < m.head + 8.0 && (a.kick || a.beat))) {
                t.on = true;
                awake.push((t.x, t.land));
            } else if t.on && t.x > m.head + 14.0 {
                t.on = false;
            }
            let up = if t.on && here == t.land { 1.0 } else { 0.0 };
            // A click sends a wave along the way: whatever is far off follows later.
            let slow = 1.0 / (1.0 + (t.x - m.head).abs() / 260.0);
            t.up.step(up, 3.4 * slow.max(0.45), if up > 0.5 { self.calm } else { 0.9 }, m.dt);
            t.up.x = t.up.x.clamp(0.0, 1.6);
            let push = m.pointer.map_or(0.0, |p| (p.vx * 0.0007).clamp(-0.5, 0.5) * (-((t.x - p.x) / 26.0).powi(2)).exp());
            if a.kick {
                t.turn.v += (hash((t.look * 1e4) as i32) - 0.5) * 2.6 * a.bass;
            }
            t.turn.step(-push + 0.012 * noise1(t.look * 90.0 + m.time * 0.9), 2.6, 0.22, m.dt);
            t.turn.x = t.turn.x.clamp(-0.6, 0.6);
        }
        awake
    }
}
