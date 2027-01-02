//! Jointed paper puppets: flat sheets that turn around pins, as in a shadow theatre. People and
//! beasts are both made this way, and both can be cut in two by a good blow.

use std::f32::consts::PI;
use std::sync::Arc;

use egui::{Vec2, vec2};

use super::film::{Film, Place, Quat, Tone, V3, v3};
use super::land::Land;
use super::paper::{Desk, Model};
use crate::progress_bar::audio::BarAudio;
use crate::tale::cloth::{Chain, Pull};

/// A pin, and the joint it hangs from.
#[derive(Debug, Clone, Copy)]
pub struct Joint {
    pub up: Option<usize>,
    /// Where the pin is, seen from the joint above.
    pub at: Vec2,
}

/// A sheet that is fixed to a joint; `z` says what lies on top of what.
#[derive(Clone)]
pub struct Sheet {
    pub model: Arc<Model>,
    pub joint: usize,
    pub z: f32,
    /// How bright it is: parts on the far side are darker.
    pub light: f32,
}

#[derive(Clone, Default)]
pub struct Body {
    pub joints: Vec<Joint>,
    pub sheets: Vec<Sheet>,
}

/// A blow that went right through somebody: the two halves come apart.
#[derive(Debug, Clone, Copy)]
pub struct Cut {
    /// A point of the cut in the world, and the direction across it.
    pub at: Vec2,
    pub across: Vec2,
    /// Seconds since it happened, and the way the blow went.
    pub since: f32,
    pub push: Vec2,
}

impl Body {
    /// A new pin at `x`, `y` seen from joint `up`. Returns its number.
    pub fn joint(&mut self, up: Option<usize>, x: f32, y: f32) -> usize {
        self.joints.push(Joint { up, at: vec2(x, y) });
        self.joints.len() - 1
    }

    pub fn sheet(&mut self, joint: usize, z: f32, desk: Desk) {
        self.add(joint, z, desk.done());
    }

    pub fn add(&mut self, joint: usize, z: f32, model: Arc<Model>) {
        self.sheets.push(Sheet { model, joint, z, light: 1.0 });
    }

    /// The same, but on the side that lies in the shade.
    pub fn far(&mut self, joint: usize, z: f32, model: Arc<Model>) {
        self.sheets.push(Sheet { model, joint, z, light: 0.62 });
    }

    /// Where every joint is when each is turned by its angle; a joint without one hangs straight.
    /// Joints have to come after the one they hang from.
    pub fn places(&self, root: &Place, turns: &[f32]) -> Vec<Place> {
        let mut out: Vec<Place> = Vec::with_capacity(self.joints.len());
        for (i, j) in self.joints.iter().enumerate() {
            let a = turns.get(i).copied().unwrap_or(0.0);
            let own = Place::new(v3(j.at.x, j.at.y, 0.0), Quat::about(v3(0.0, 0.0, 1.0), a), 1.0);
            let up = j.up.map_or(*root, |u| out[u]);
            out.push(up * own);
        }
        out
    }

    pub fn draw(&self, film: &mut Film, places: &[Place], tone: &Tone, cut: Option<&Cut>) {
        self.draw_if(film, places, tone, cut, |_| true);
    }

    /// Only the sheets on joints that `shown` wants.
    pub fn draw_if(&self, film: &mut Film, places: &[Place], tone: &Tone, cut: Option<&Cut>, shown: impl Fn(usize) -> bool) {
        for s in &self.sheets {
            let Some(p) = places.get(s.joint).filter(|_| shown(s.joint)) else { continue };
            let place = *p * lift(s.z);
            let tone = Tone { tint: tone.tint.map(|c| c * s.light), ..*tone };
            match cut {
                None => film.put(&s.model, &place, &tone),
                Some(c) => {
                    for side in [1.0f32, -1.0] {
                        let n = c.across * side;
                        let m = place.0;
                        // The line of the cut, as the sheet sees it.
                        let line = [n.x * m[0][0] + n.y * m[1][0], n.x * m[0][1] + n.y * m[1][1], n.dot(c.at) - n.x * m[0][3] - n.y * m[1][3]];
                        let k = (line[0] * line[0] + line[1] * line[1]).sqrt().max(1e-4);
                        film.half(&s.model, &(c.half(side) * place), &tone, [line[0] / k, line[1] / k, line[2] / k], 0.03);
                    }
                }
            }
        }
    }
}

impl Cut {
    /// Where one of the halves has gone: they slide apart, tip over and fall.
    pub fn half(&self, side: f32) -> Place {
        let t = self.since;
        let n = self.across * side;
        let up = if n.y > 0.0 { 1.0 } else { 0.35 };
        let by = n * (0.10 * (t * 9.0).min(1.0) + 0.75 * t * up) + self.push * (0.9 * t * up) + vec2(0.0, (1.7 * t * up - 5.2 * t * t) * if n.y > 0.0 { 1.0 } else { 0.42 });
        let turn = -side * self.push.x.signum() * (0.5 * t + 2.0 * t * t) * up;
        let to = Place::new(v3(self.at.x + by.x, self.at.y + by.y, 0.12 * side * t.min(1.0)), Quat::about(v3(0.0, 0.0, 1.0), turn), 1.0);
        to * Place::new(v3(-self.at.x, -self.at.y, 0.0), Quat::default(), 1.0)
    }
}

/// A little further to the front.
pub fn lift(z: f32) -> Place {
    Place::new(v3(0.0, 0.0, z), Quat::default(), 1.0)
}

/// Puts a puppet on the stage. `side`: 1 looks to the right, -1 to the left; in between it is just
/// turning around like a card. `roll` tips it over.
pub fn stand(at: V3, side: f32, size: f32, roll: f32) -> Place {
    let c = side.clamp(-1.0, 1.0);
    let c = if c.abs() < 0.06 { 0.06f32.copysign(c) } else { c };
    let s = (1.0 - c * c).max(0.0).sqrt() * 0.4;
    let (sin, cos) = roll.sin_cos();
    let (x, y) = (v3(c * size, 0.0, s * size), v3(0.0, size, 0.0));
    let (a, b) = (x * cos + y * sin, y * cos - x * sin);
    Place([[a.x, b.x, 0.0, at.x], [a.y, b.y, 0.0, at.y], [a.z, b.z, size, at.z]])
}

/// Angles of two bones, `a` and `b` long, that hang from `from` and shall reach `to`. Zero hangs
/// straight down, positive swings forward. `bend`: -1 for knees, 1 for elbows.
pub fn reach(from: Vec2, to: Vec2, a: f32, b: f32, bend: f32) -> [f32; 2] {
    let d = to - from;
    let l = d.length().clamp((a - b).abs() + 1e-3, (a + b) * 0.9995);
    let way = d.x.atan2(-d.y);
    let up = ((a * a + l * l - b * b) / (2.0 * a * l)).clamp(-1.0, 1.0).acos();
    let low = ((a * a + b * b - l * l) / (2.0 * a * b)).clamp(-1.0, 1.0).acos();
    [way - up * bend, (PI - low) * bend]
}

/// Everything around a puppet that it reacts to.
pub struct Scene<'a> {
    pub dt: f32,
    pub time: f32,
    pub audio: &'a BarAudio,
    pub land: &'a Land,
    pub wind: f32,
}

/// Cloth, hair or a rope on a puppet: it hangs from a joint and flies behind.
pub struct Tail {
    pub chain: Chain,
    pub model: Arc<Model>,
    /// Width along the way: at the pin, in the middle, at the end.
    pub wide: [f32; 3],
    pub z: f32,
    pub pull: Pull,
}

impl Tail {
    /// `model` goes from x = 0 to 1 and is one unit wide.
    pub fn new(model: Arc<Model>, at: Vec2, long: f32, points: usize, wide: [f32; 3], z: f32) -> Self {
        let link = long / (points - 1).max(1) as f32;
        Self { chain: Chain::new(points.max(2), link, at, vec2(-0.6, -0.8)), model, wide, z, pull: Pull { gravity: -11.0, drag: 2.4, flutter: 0.9, ..Pull::default() } }
    }

    pub fn step(&mut self, dt: f32, at: Vec2, wind: Vec2, time: f32) {
        // A puppet that was put somewhere else takes its cape along.
        if (self.chain.p[0] - at).length() > 3.0 {
            self.chain.shift(at - self.chain.p[0]);
        }
        self.pull.wind = wind;
        self.chain.step(dt, at, &self.pull, time);
    }

    pub fn draw(&self, film: &mut Film, z: f32, size: f32, tone: &Tone) {
        let n = self.chain.p.len();
        let points: Vec<[f32; 4]> = self
            .chain
            .p
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let t = i as f32 / (n - 1) as f32;
                let w = if t < 0.5 { self.wide[0] + (self.wide[1] - self.wide[0]) * t * 2.0 } else { self.wide[1] + (self.wide[2] - self.wide[1]) * (t * 2.0 - 1.0) };
                [p.x, p.y, z + self.z * size, w * size]
            })
            .collect();
        film.chain(&self.model, &points, 0.0, tone);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_bones_reach_what_is_near_enough() {
        for (x, y) in [(0.3, -0.7), (-0.4, -0.5), (0.0, -0.88), (0.5, 0.2)] {
            for bend in [-1.0, 1.0] {
                let [a, b] = reach(Vec2::ZERO, vec2(x, y), 0.46, 0.44, bend);
                let knee = vec2(a.sin(), -a.cos()) * 0.46;
                let foot = knee + vec2((a + b).sin(), -(a + b).cos()) * 0.44;
                assert!((foot - vec2(x, y)).length() < 0.02, "{x} {y} {bend}: {foot:?}");
                assert!(b * bend >= 0.0);
            }
        }
    }

    #[test]
    fn joints_hang_from_each_other() {
        let mut b = Body::default();
        let hip = b.joint(None, 0.0, 1.0);
        let knee = b.joint(Some(hip), 0.0, -0.5);
        let p = b.places(&stand(v3(3.0, 0.0, 0.0), 1.0, 2.0, 0.0), &[std::f32::consts::FRAC_PI_2]);
        let k = p[knee].point(V3::default());
        assert!((k.x - 4.0).abs() < 1e-4 && (k.y - 2.0).abs() < 1e-4, "{k:?}");
    }
}
