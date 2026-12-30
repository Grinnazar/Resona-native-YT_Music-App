//! Neon signs in the shape of animals and plants. A real sign that moves is a few figures of bent
//! glass which light up one after the other; here the glass can also bend from one to the next.

use std::collections::HashMap;

use serde::Deserialize;

use super::film::{Air, Glow, Shot};
use super::space::{Place, V3};

#[derive(Deserialize)]
pub struct Tube {
    pub color: [f32; 3],
    pub width: f32,
    len: usize,
}

#[derive(Deserialize)]
struct Info {
    name: String,
    size: [f32; 2],
    poses: usize,
    tubes: Vec<Tube>,
}

#[derive(Deserialize)]
pub struct Index {
    signs: Vec<Info>,
}

/// A figure in several poses, in metres: to the right and up, from the lower left corner.
pub struct Sign {
    pub size: [f32; 2],
    pub tubes: Vec<Tube>,
    /// The points of all tubes, one tube after the other.
    poses: Vec<Vec<[f32; 2]>>,
}

pub type Signs = HashMap<String, Sign>;

/// Glass on its way from one figure to another that has the same tubes.
pub fn between(a: &[[f32; 2]], b: &[[f32; 2]], k: f32) -> Vec<[f32; 2]> {
    a.iter().zip(b).map(|(a, b)| [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]).collect()
}

pub fn read(index: Index, raw: &[u8]) -> Result<Signs, String> {
    let mut at = 0;
    let mut out = Signs::new();
    for i in index.signs {
        let n: usize = i.tubes.iter().map(|t| t.len).sum();
        let big = i.size[0].max(i.size[1]);
        let mut poses = Vec::with_capacity(i.poses);
        for _ in 0..i.poses {
            let part = raw.get(at..at + n * 4).ok_or("a sign is cut off")?;
            at += n * 4;
            let number = |b: &[u8]| (f32::from(u16::from_le_bytes([b[0], b[1]])) / 65535.0 * 1.5 - 0.25) * big;
            poses.push(part.as_chunks::<4>().0.iter().map(|b| [number(b), number(&b[2..])]).collect());
        }
        if poses.is_empty() || n == 0 {
            return Err(format!("{} is empty", i.name));
        }
        out.insert(i.name, Sign { size: i.size, tubes: i.tubes, poses });
    }
    Ok(out)
}

impl Sign {
    pub fn poses(&self) -> usize {
        self.poses.len()
    }

    /// The glass between two poses.
    pub fn bent(&self, from: usize, to: usize, k: f32) -> Vec<[f32; 2]> {
        between(&self.poses[from % self.poses.len()], &self.poses[to % self.poses.len()], k)
    }

    /// Every tube with its points.
    pub fn parts<'a>(&'a self, points: &'a [[f32; 2]]) -> impl Iterator<Item = (&'a Tube, &'a [[f32; 2]])> {
        let mut at = 0;
        self.tubes.iter().map(move |t| {
            let part = &points[at..at + t.len];
            at += t.len;
            (t, part)
        })
    }

    /// Hangs the glass up at `place`, which looks towards -y; its lower left corner is there.
    /// `power` is the current, `grow` how much of every tube burns already. For small ones
    /// every `skip`th point is enough.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, shot: &mut Shot, points: &[[f32; 2]], place: &Place, thick: f32, power: f32, grow: f32, skip: usize, paint: impl Fn(usize, [f32; 3]) -> [f32; 3]) {
        self.glass(shot, |i| place.point(V3 { x: points[i][0], y: 0.0, z: points[i][1] }), thick, power, grow, skip, paint);
    }

    /// The same with a place of its own for every point.
    #[allow(clippy::too_many_arguments)]
    pub fn glass(&self, shot: &mut Shot, at: impl Fn(usize) -> V3, thick: f32, power: f32, grow: f32, skip: usize, paint: impl Fn(usize, [f32; 3]) -> [f32; 3]) {
        let mut first = 0;
        for (n, tube) in self.tubes.iter().enumerate() {
            let color = paint(n, tube.color);
            let color = color.map(|c| c * c);
            let r = tube.width * 0.5 * thick;
            let end = first + tube.len.max(1) - 1;
            let on = first + (grow * tube.len as f32) as usize;
            for i in (first..end).step_by(skip.max(1)) {
                let level = if i < on { power } else { 0.0 };
                shot.glows.push(Glow::line(Air::Tube, at(i), at((i + skip.max(1)).min(end)), r, color).extra([level, 0.0, 0.0, 0.0]));
            }
            if power > 0.02 {
                // What it throws at the wall behind.
                for i in (first..on.min(end)).step_by(6) {
                    shot.glows.push(Glow::line(Air::Halo, at(i), at((i + 6).min(end)), r * 14.0, color.map(|c| c * 0.16 * power)));
                }
            }
            first += tube.len;
        }
    }

    /// `n` places spread evenly over all the glass, with the colour there.
    pub fn dots(&self, points: &[[f32; 2]], n: usize) -> Vec<([f32; 2], [f32; 3])> {
        let len = |s: &[[f32; 2]]| (s[0][0] - s[1][0]).hypot(s[0][1] - s[1][1]);
        let whole: f32 = self.parts(points).map(|(_, l)| l.windows(2).map(len).sum::<f32>()).sum();
        let step = whole / n.max(1) as f32;
        let mut out = Vec::with_capacity(n);
        let mut rest = step * 0.5;
        for (tube, line) in self.parts(points) {
            for s in line.windows(2) {
                let l = len(s).max(1e-6);
                while rest < l && out.len() < n {
                    let k = rest / l;
                    out.push(([s[0][0] + (s[1][0] - s[0][0]) * k, s[0][1] + (s[1][1] - s[0][1]) * k], tube.color));
                    rest += step;
                }
                rest -= l;
            }
        }
        out
    }
}
