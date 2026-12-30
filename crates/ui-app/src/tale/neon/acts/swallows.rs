//! Swallows come with the morning. Every beat brings one, until they sit on the power lines like
//! notes on a staff. There each of them has a note of its own and hops when it sounds, and with the
//! last bars of the song they are gone.

use std::f32::consts::{PI, TAU};

use super::weather::{tint, Color};
use crate::progress_bar::scene::rng::{ease, hash, noise1, smoothstep, Spring};
use crate::tale::neon::film::{Air, Glow, Shot};
use crate::tale::neon::folk::{facing, light_of};
use crate::tale::neon::model::Who;
use crate::tale::neon::space::{v3, Place, Quat, V3};
use crate::tale::neon::World;
use crate::tale::Tick;

/// The lines between the two poles: how far out, how high, and how much they hang through. Seen from
/// the road the first and the last of them meet, so there are five.
const LINES: [[f32; 3]; 6] = [[-3.09, 8.0, 0.45], [-2.25, 8.0, 0.55], [-1.41, 8.0, 0.65], [-2.922, 8.8, 0.45], [-2.25, 8.8, 0.55], [-1.578, 8.8, 0.65]];
const POLES: [f32; 2] = [-3.45, 10.4];
/// The first one comes after this part of the chapter.
const BEGIN: f32 = 0.27;
/// Where the twelve notes sit: the line, and the place along the street. Deep notes sit low.
const SEATS: [(usize, f32); 12] = [(2, -0.6), (2, 3.9), (1, 1.3), (1, -2.2), (1, 5.0), (0, 0.35), (0, 2.6), (0, -1.5), (4, 4.4), (4, 1.9), (3, -2.5), (3, 3.3)];
/// How upright they sit.
const UP: f32 = 0.92;
const SIZE: f32 = 1.35;
/// From the middle of the body to the feet.
const FEET: f32 = 0.036 * SIZE;

fn on_line(i: usize, x: f32) -> V3 {
    let [y, z, sag] = LINES[i];
    let k = (x - POLES[0]) / (POLES[1] - POLES[0]);
    v3(x, y, z - 4.0 * sag * k * (1.0 - k) + 0.013)
}

/// A way through the air with four corners.
fn curve(p: &[V3; 4], k: f32) -> V3 {
    let [a, b, c] = [p[0].lerp(p[1], k), p[1].lerp(p[2], k), p[2].lerp(p[3], k)];
    a.lerp(b, k).lerp(b.lerp(c, k), k)
}

enum Doing {
    Come { path: [V3; 4], k: f32, secs: f32 },
    Sit,
    Leave { path: [V3; 4], k: f32, secs: f32 },
}

struct Bird {
    seat: usize,
    doing: Doing,
    at: V3,
    /// The way it flies, and how it leans into the curve.
    way: V3,
    bank: f32,
    /// 0 in flight, 1 on the line; and how it is turned there.
    down: f32,
    yaw: f32,
    /// How far the wings are open, where in its beat a wing is, and how wide it beats.
    open: f32,
    flap: f32,
    power: f32,
    rock: Spring,
    /// Height and speed of a hop.
    hop: [f32; 2],
    head: f32,
    look: f32,
    wait: f32,
    /// Its note, evened out: only a new sound makes it hop.
    heard: f32,
    seed: f32,
}

impl Bird {
    fn sits(&self) -> bool {
        matches!(self.doing, Doing::Sit)
    }

    fn turn(&self) -> Quat {
        let x = v3(1.0, 0.0, 0.0);
        let fly = Quat::yaw(facing(self.way)) * Quat::about(x, -self.way.z.clamp(-0.95, 0.95).asin()) * Quat::about(v3(0.0, 1.0, 0.0), self.bank);
        let sit = Quat::yaw(self.yaw) * Quat::about(x, -(UP + self.rock.x));
        fly.blend(sit, self.down)
    }
}

/// Light that runs along a line from where somebody has touched it.
struct Pluck {
    line: usize,
    x: f32,
    age: f32,
    power: f32,
}

#[derive(Default)]
pub struct Swallows {
    birds: Vec<Bird>,
    plucks: Vec<Pluck>,
    /// Seconds since the last one set out, and the length of a beat.
    since: f32,
    beat: f32,
    lap: f32,
    gone: bool,
    /// The last one that did something.
    last: Option<V3>,
}

impl Swallows {
    /// How many have to be on their way by now, with or without a beat. All of them shall sit for a
    /// while before they leave.
    fn due(t: &Tick) -> usize {
        let len = t.chapter().len();
        let from = BEGIN * len;
        let to = (len - 7.5).min(0.72 * len).max(from + 1.5);
        (((t.since() - from) / (to - from)).clamp(0.0, 1.0) * SEATS.len() as f32).ceil() as usize
    }

    /// Whoever jumps into the middle of the morning finds some of them there already.
    pub fn new(w: &mut World, t: &Tick) -> Self {
        let mut me = Self { beat: 0.5, ..Self::default() };
        for _ in 0..Self::due(t) {
            let seat = me.free(w);
            me.come(w, seat);
        }
        for b in &mut me.birds {
            let (line, x) = SEATS[b.seat];
            (b.doing, b.at, b.down, b.open) = (Doing::Sit, on_line(line, x) + v3(0.0, 0.0, FEET), 1.0, 0.0);
        }
        me
    }

    /// The seat whose note sounds the loudest.
    fn free(&self, w: &mut World) -> usize {
        let mut best = (0, -1.0);
        for i in (0..SEATS.len()).filter(|i| self.birds.iter().all(|b| b.seat != *i)) {
            let k = w.key(i) + 0.35 * w.rng.unit();
            if k > best.1 {
                best = (i, k);
            }
        }
        best.0
    }

    fn come(&mut self, w: &mut World, seat: usize) {
        let (line, x) = SEATS[seat];
        let to = on_line(line, x) + v3(0.0, 0.0, FEET);
        let side = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        // Some come over our heads, the others along the street.
        let over = w.rng.chance(0.4);
        let from = if over { v3(x * 0.4 + 4.5 * w.rng.signed(), -17.0, w.rng.range(5.2, 7.5)) } else { v3(side * w.rng.range(14.0, 17.0), w.rng.range(-8.0, -3.0), w.rng.range(8.5, 12.0)) };
        let flat = v3(to.x - from.x, to.y - from.y, 0.0).unit();
        // The last metres go upwards, that takes the speed away.
        let near = to - flat * 2.4 - v3(0.0, 0.0, 1.25);
        let far = from.lerp(near, 0.45) + v3(1.6 * w.rng.signed(), 0.0, 1.2 * w.rng.signed() - 0.5);
        // It sets out on a beat, and it lands on one.
        let secs = (2.3 / self.beat).round().max(1.0) * self.beat;
        let yaw = if over && w.rng.chance(0.6) { PI } else { 0.0 } + 0.55 * w.rng.signed();
        let seed = w.rng.range(0.0, 60.0);
        self.birds.push(Bird {
            seat,
            doing: Doing::Come { path: [from, far, near, to], k: 0.0, secs },
            at: from,
            way: (far - from).unit(),
            bank: 0.0,
            down: 0.0,
            yaw,
            open: 1.0,
            flap: seed,
            power: 1.0,
            rock: Spring::default(),
            hop: [0.0; 2],
            head: 0.0,
            look: 0.0,
            wait: 0.5,
            heard: 0.0,
            seed,
        });
    }

    /// All of them take off, one after the other from one side of the street to the other.
    fn leave(&mut self, w: &mut World) {
        let way = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        for b in &mut self.birds {
            let at = b.at;
            let lag = 0.045 * (at.x * way + 3.0).max(0.0) + 0.10 * w.rng.unit();
            let secs = w.rng.range(1.9, 2.3);
            let end = v3(way * w.rng.range(13.0, 17.0), w.rng.range(-8.0, -4.0), w.rng.range(9.5, 13.0));
            let path = if b.sits() {
                // First it lets itself fall, then it climbs.
                [at, at + v3(way * 0.8, -1.4, -1.5), at + v3(way * 5.0, -4.0, -0.8 + w.rng.unit()), end]
            } else {
                [at, at + b.way * 3.0, end.lerp(at, 0.5) - v3(0.0, 0.0, 1.0), end]
            };
            b.doing = Doing::Leave { path, k: -lag / secs, secs };
        }
        self.gone = true;
    }

    /// Where something happens; the cat wants to know.
    pub fn busy(&self) -> Option<V3> {
        self.last
    }

    pub fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, w.audio);
        self.since += dt;
        self.lap += dt;
        let beat = a.beat || a.kick;
        if beat {
            if (0.28..1.1).contains(&self.lap) {
                self.beat += (self.lap - self.beat) * 0.35;
            }
            self.lap = 0.0;
        }
        let late = Self::due(t).saturating_sub(self.birds.len());
        let open = !self.gone && t.since() > BEGIN * t.chapter().len() && self.birds.len() < SEATS.len();
        // Without a beat they come as time goes by.
        let alone = late > 0 && self.since > 0.3 && (self.lap > 1.3 || late > 3);
        if open && (beat && self.since > 0.25 || alone) {
            self.since = 0.0;
            for _ in 0..if beat { late.div_ceil(2).max(1) } else { 1 } {
                let seat = self.free(w);
                self.come(w, seat);
            }
        }
        if !self.gone && !self.birds.is_empty() && (t.left() < 3.6 && beat || t.left() < 2.95) {
            self.leave(w);
        }
        for b in &mut self.birds {
            let (line, x) = SEATS[b.seat];
            let mut wings = [0.0, 0.0];
            match &mut b.doing {
                Doing::Sit => {
                    // The line trembles with the bass.
                    if a.kick {
                        b.rock.v += (1.6 + 2.6 * a.bass) * (0.7 + 0.6 * hash(b.seat as i32));
                    }
                    let note = w.key(b.seat);
                    if note - b.heard > 0.22 && b.hop[0] <= 0.0 {
                        b.hop[1] = 0.85 + 0.75 * note;
                        b.heard = note;
                        self.plucks.push(Pluck { line, x, age: 0.0, power: note });
                        self.last = Some(b.at);
                    }
                    ease(&mut b.heard, note, 0.28, dt);
                    if b.hop[1] != 0.0 {
                        b.hop[1] -= 9.8 * dt;
                        b.hop[0] += b.hop[1] * dt;
                        wings = [0.85, 1.0];
                        if b.hop[0] <= 0.0 {
                            b.hop = [0.0; 2];
                            b.rock.v += 2.2;
                        }
                    }
                    b.at = on_line(line, x) + v3(0.0, 0.0, FEET + b.hop[0]);
                    b.down = 1.0;
                    // Birds look about in jerks; a snare makes them all turn their heads.
                    b.wait -= dt;
                    if b.wait < 0.0 || a.snare && w.rng.chance(0.55) {
                        b.wait = w.rng.range(0.7, 2.6);
                        b.look = 1.15 * w.rng.signed();
                    }
                }
                Doing::Come { path, k, secs } => {
                    *k += dt / *secs;
                    let at = curve(path, 1.0 - (1.0 - k.min(1.0)).powf(1.7));
                    fly(&mut b.at, &mut b.way, &mut b.bank, at, dt);
                    let brake = smoothstep(0.70, 0.96, *k);
                    b.down = smoothstep(0.76, 1.0, *k);
                    let burst = if noise1(w.t * 1.5 + b.seed) > -0.15 { 1.0 } else { 0.06 };
                    wings = [1.0, burst + (1.25 - burst) * brake];
                    b.look = 0.0;
                    if *k > 0.55 {
                        self.last = Some(b.at);
                    }
                    if *k >= 1.0 {
                        b.doing = Doing::Sit;
                        b.rock.v += 5.5;
                        b.heard = 1.0;
                        self.plucks.push(Pluck { line, x, age: 0.0, power: 0.9 });
                    }
                }
                Doing::Leave { path, k, secs } => {
                    *k += dt / *secs;
                    if *k > 0.0 {
                        fly(&mut b.at, &mut b.way, &mut b.bank, curve(path, k.min(1.0).powf(1.3)), dt);
                        b.down = b.down.min(1.0 - smoothstep(0.0, 0.16, *k));
                        let burst = if *k < 0.5 || noise1(w.t * 1.5 + b.seed) > -0.1 { 1.1 } else { 0.06 };
                        wings = [1.0, burst];
                        b.look = 0.0;
                    }
                }
            }
            b.rock.step(0.0, 2.1, 0.15, dt);
            b.rock.x = b.rock.x.clamp(-0.6, 0.6);
            let tau = if wings[0] > b.open { 0.03 } else { 0.07 };
            ease(&mut b.open, wings[0], tau, dt);
            ease(&mut b.power, wings[1], 0.07, dt);
            ease(&mut b.head, b.look, 0.035, dt);
            b.flap += dt * TAU * if b.sits() { 13.0 } else { 8.0 + 2.5 * b.down };
        }
        self.birds.retain(|b| !matches!(b.doing, Doing::Leave { k, .. } if k >= 1.0));
        for p in &mut self.plucks {
            p.age += dt;
        }
        self.plucks.retain(|p| p.age < 0.7);
    }

    /// `sun`: the light that falls on them from the front left.
    pub fn draw(&self, w: &World, shot: &mut Shot, sun: Color) {
        for p in &self.plucks {
            let k = p.power * (1.0 - p.age / 0.7).powi(2);
            for side in [-1.0, 1.0] {
                let x = p.x + side * 8.0 * p.age;
                if (POLES[0]..POLES[1]).contains(&x) {
                    shot.glows.push(Glow::line(Air::Spark, on_line(p.line, x - side * 0.35), on_line(p.line, x), 0.045, tint([1.0, 0.86, 0.62], 2.6 * k)));
                }
            }
        }
        let Some(m) = w.library.model(Who::Swallow) else { return };
        let rest = m.pose(usize::MAX, 0.0);
        let [x, y, z] = [v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0)];
        let sides = [("L", 1.0), ("R", -1.0)].map(|(n, side)| (side, ["fold", "wing", "tip", "tail"].map(|b| m.bone(&format!("{b}.{n}")))));
        let head = m.bone("head");
        for b in &self.birds {
            let mut pose = rest.clone();
            let beat = [b.power * b.flap.sin(), b.power * (b.flap - 1.1).sin()];
            for (side, [fold, wing, tip, tail]) in sides {
                pose.bend(wing, Quat::about(y, -side * (0.12 + 0.75 * beat[0])));
                pose.bend(tip, Quat::about(y, -side * (0.55 * beat[1] - 0.14)));
                pose.bend(tail, Quat::about(z, side * (0.03 + 0.09 * b.open + 0.30 * b.open * b.down)));
                for (bone, k) in [(fold, 1.0 - b.open), (wing, b.open)] {
                    if let Some(p) = bone.and_then(|i| pose.0.get_mut(i)) {
                        p.s = V3::from([k.max(0.002); 3]);
                    }
                }
            }
            // The head stays level, whatever the body does.
            pose.bend(head, Quat::about(x, (1.05 * UP + 0.7 * b.rock.x) * b.down) * Quat::yaw(b.head));
            let mut light = light_of(shot, b.at);
            for (side, k) in [(1, 0.65), (3, 0.80), (4, 0.35)] {
                light[side] = std::array::from_fn(|c| light[side][c] + sun[c] * k);
            }
            shot.figure(&m, Place::new(b.at, b.turn(), SIZE), &pose.stand(&m, &[]), [0.0; 4], [0.0; 4], &light);
        }
    }
}

/// Moves a bird to `to`; it looks where it flies, and leans into its curves.
fn fly(at: &mut V3, way: &mut V3, bank: &mut f32, to: V3, dt: f32) {
    let d = to - *at;
    if d.len() > 1e-5 {
        let next = way.lerp(d.unit(), 1.0 - (-dt / 0.06).exp()).unit();
        let turn = (way.x * next.y - way.y * next.x) / dt.max(1e-4);
        ease(bank, (-0.30 * turn).clamp(-1.0, 1.0), 0.12, dt);
        *way = next;
    }
    *at = to;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress_bar::audio::BarAudio;
    use crate::progress_bar::scene::rng::Rng;
    use crate::tale::neon::model::Library;
    use crate::tale::script::{Chapter, Mood, Part};
    use crate::tale::{Frame, DT};

    /// Plays a morning of `secs` seconds; gives how many sat on the lines at once.
    fn morning(secs: f32, beat: Option<f32>) -> usize {
        let chapters = [Chapter { from: 0.0, to: secs, part: Part::Arrival, mood: Mood::Flow, peak: 8.0 }];
        let quiet = BarAudio::default();
        let mut w = World::new(Rng::new(0.3, 7), 0.3, Frame::print(egui::vec2(1280.0, 760.0)), Library::fresh());
        let mut me = Swallows::new(&mut w, &Tick { dt: DT, audio: &quiet, chapters: &chapters, index: 0, pos: 0.0 });
        let mut most = 0;
        for i in 0..(secs / DT) as usize {
            let pos = i as f32 * DT;
            let on = beat.is_some_and(|b| (pos / b).fract() < DT / b);
            let notes = std::array::from_fn(|n| if (n + pos as usize).is_multiple_of(7) { 0.9 } else { 0.0 });
            let audio = BarAudio { rms: 0.5, bass: 0.7, beat: on, kick: on, snare: on, notes, ..BarAudio::default() };
            let t = Tick { dt: DT, audio: &audio, chapters: &chapters, index: 0, pos };
            w.hear(&t);
            me.step(&mut w, &t);
            for (n, b) in me.birds.iter().enumerate() {
                assert!(me.birds.iter().skip(n + 1).all(|o| o.seat != b.seat), "two on one place");
                assert!([b.at.x, b.at.y, b.at.z, b.rock.x, b.flap].iter().all(|v| v.is_finite()));
                if b.sits() {
                    let (line, x) = SEATS[b.seat];
                    assert!((b.at - on_line(line, x)).len() < 0.45, "{pos}: not on its line");
                }
            }
            most = most.max(me.birds.iter().filter(|b| b.sits()).count());
        }
        assert!(me.birds.is_empty(), "{} are still there after {secs} seconds", me.birds.len());
        most
    }

    #[test]
    fn all_twelve_sit_down_before_they_leave() {
        for secs in [15.0, 23.0, 40.0] {
            for beat in [None, Some(0.35), Some(0.5), Some(0.9)] {
                assert_eq!(morning(secs, beat), SEATS.len(), "{secs} seconds, a beat every {beat:?}");
            }
        }
        // Too short for all of them, but nobody is lost.
        morning(6.0, Some(0.5));
    }
}
