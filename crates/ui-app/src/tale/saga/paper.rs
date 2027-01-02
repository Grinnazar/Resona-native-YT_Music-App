//! Paper: cutting shapes out of it and gluing them on top of each other.
//!
//! Everything in this story is made of flat sheets. A [`Line`] is the way of the knife, a [`Desk`] glues
//! many sheets into one [`Model`] that the graphics card keeps. Units are metres, x points forward,
//! y up and z to the viewer.

use std::sync::{Arc, OnceLock};

use egui::{vec2, Vec2};

use crate::progress_bar::scene::rng::{lerp, mix_rgb, noise1, Rgb, Rng};

/// A closed line, against the clock.
pub type Line = Vec<Vec2>;

pub const fn hex(c: u32) -> Rgb {
    [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

/// Brighter with a positive `k`, darker with a negative one.
pub fn shade(c: Rgb, k: f32) -> Rgb {
    if k >= 0.0 { mix_rgb(c, [1.0, 0.99, 0.96], k) } else { mix_rgb(c, [0.02, 0.015, 0.03], -k) }
}

/// One corner of a sheet, as the graphics card reads it.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Corner {
    pub at: [f32; 3],
    /// The way it faces, and what it is made of.
    pub normal: [i8; 4],
    /// Colour and how much it shines by itself.
    pub color: [u8; 4],
    /// How far it bends in the wind, whether it is a cut edge, how much it glitters, a number of its sheet.
    pub more: [u8; 4],
}

/// What a sheet is made of, see `sheet.frag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stuff {
    /// Smooth card.
    #[default]
    Card = 0,
    /// Was a ball once.
    Crumpled = 1,
    /// Glued strips, one over the other: bark, earth, straw.
    Strips = 2,
    /// Metal foil.
    Foil = 3,
    /// Tissue with threads: cloth.
    Cloth = 4,
    /// Thin paper with light behind it.
    Tissue = 5,
    /// Rough like cotton: snow, moss, smoke.
    Rough = 6,
    /// Strips that run upwards.
    Bark = 7,
}

#[derive(Debug, Clone, Copy)]
pub struct Paint {
    pub top: Rgb,
    pub low: Rgb,
    /// Where the knife went through.
    pub edge: Rgb,
    pub glow: f32,
    pub shine: f32,
    pub stuff: Stuff,
    /// Lit as if it was folded this way.
    pub tilt: Vec2,
}

impl Paint {
    pub fn new(c: Rgb) -> Self {
        Self { top: c, low: c, edge: mix_rgb(c, [0.98, 0.95, 0.90], 0.42), glow: 0.0, shine: 0.0, stuff: Stuff::Card, tilt: Vec2::ZERO }
    }

    /// Another colour at the lower end.
    pub fn fade(top: Rgb, low: Rgb) -> Self {
        Self { low, ..Self::new(top) }
    }

    pub fn of(mut self, stuff: Stuff) -> Self {
        self.stuff = stuff;
        self
    }

    pub fn glow(mut self, k: f32) -> Self {
        self.glow = k;
        self
    }

    pub fn foil(mut self, k: f32) -> Self {
        self.shine = k;
        self.stuff = Stuff::Foil;
        self
    }

    pub fn tilt(mut self, x: f32, y: f32) -> Self {
        self.tilt = vec2(x, y);
        self
    }

    pub fn edge(mut self, c: Rgb) -> Self {
        self.edge = c;
        self
    }

    pub fn shade(mut self, k: f32) -> Self {
        (self.top, self.low, self.edge) = (shade(self.top, k), shade(self.low, k), shade(self.edge, k * 0.6));
        self
    }
}

/// Finished and glued. The same model may stand in many places.
#[derive(Debug, Default)]
pub struct Model {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u32>,
    /// How far it reaches from its origin.
    pub reach: f32,
    rim: OnceLock<Option<Arc<Model>>>,
}

impl Model {
    /// The margin that is left when somebody cuts it out along its outline: a thin border behind all of
    /// it. Its corners say which way they grow, `sheet.vert` knows how far.
    pub fn rim(&self) -> Option<&Arc<Model>> {
        self.rim.get_or_init(|| self.margin()).as_ref()
    }

    /// Puts what lies on top first. It hides the rest, and the graphics card skips what is hidden.
    fn front_first(&mut self) {
        let deep = |t: &[u32]| t.iter().map(|i| self.corners[*i as usize].at[2]).sum::<f32>();
        let mut list: Vec<(f32, [u32; 3])> = self.triangles.chunks_exact(3).map(|t| (deep(t), [t[0], t[1], t[2]])).collect();
        list.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.triangles.clear();
        self.triangles.extend(list.iter().flat_map(|t| t.1));
    }

    fn margin(&self) -> Option<Arc<Model>> {
        let mut out = Model { reach: self.reach + 0.1, ..Model::default() };
        // The first corner of the outline that is being followed, and the last piece of it.
        let mut start: Option<u32> = None;
        let mut i = 0;
        while i + 3 < self.corners.len() {
            let [a, b] = [self.corners[i], self.corners[i + 1]];
            if a.more[1] != 255 {
                i += 1;
                continue;
            }
            i += 4;
            let way = vec2(f32::from(a.normal[0]), f32::from(a.normal[1])).normalized() * 127.0;
            let grows = [way.x as i8, way.y as i8, 0, 0];
            let at = out.corners.len() as u32;
            for (p, normal) in [(a, [0; 4]), (b, [0; 4]), (b, grows), (a, grows)] {
                out.corners.push(Corner { at: p.at, normal, color: [255; 4], more: [p.more[0], 0, 0, 0] });
            }
            out.triangles.extend([at, at + 1, at + 2, at, at + 2, at + 3]);
            // Around the corner from the piece before.
            let same = |x: u32, y: u32| out.corners[x as usize].at == out.corners[y as usize].at;
            let joined = start.is_some() && same(at - 3, at);
            if !joined {
                start = Some(at);
            }
            let first = start.unwrap_or(at);
            let closes = first != at && same(at + 1, first);
            if joined {
                out.triangles.extend([at, at - 2, at + 3]);
            }
            if closes {
                out.triangles.extend([first, at + 2, first + 3]);
                start = None;
            }
        }
        (!out.triangles.is_empty()).then(|| Arc::new(out))
    }
}

/// Where a sheet goes on the desk.
#[derive(Debug, Clone, Copy)]
pub struct Lay {
    pub at: Vec2,
    pub turn: f32,
    pub size: Vec2,
    pub z: f32,
}

impl Default for Lay {
    fn default() -> Self {
        Self { at: Vec2::ZERO, turn: 0.0, size: vec2(1.0, 1.0), z: 0.0 }
    }
}

pub fn lay(x: f32, y: f32) -> Lay {
    Lay { at: vec2(x, y), ..Lay::default() }
}

impl Lay {
    pub fn turn(mut self, a: f32) -> Self {
        self.turn = a;
        self
    }

    pub fn size(mut self, k: f32) -> Self {
        self.size = vec2(k, k);
        self
    }

    pub fn wide(mut self, x: f32, y: f32) -> Self {
        self.size = vec2(x, y);
        self
    }

    pub fn z(mut self, z: f32) -> Self {
        self.z = z;
        self
    }

    pub fn point(&self, p: Vec2) -> Vec2 {
        let (s, c) = self.turn.sin_cos();
        let q = vec2(p.x * self.size.x, p.y * self.size.y);
        self.at + vec2(q.x * c - q.y * s, q.x * s + q.y * c)
    }

    fn then(&self, inner: &Lay) -> Lay {
        // Good for turns and even sizes, which is all anybody needs here.
        let flip = if self.size.x * self.size.y < 0.0 { -1.0 } else { 1.0 };
        Lay { at: self.point(inner.at), turn: self.turn + inner.turn * flip, size: vec2(self.size.x * inner.size.x, self.size.y * inner.size.y), z: self.z + inner.z }
    }
}

/// Where the sheets of a model are glued together.
pub struct Desk {
    model: Model,
    /// Width of the cut edge that catches the light, and how thick the paper is.
    pub edge: f32,
    pub thick: f32,
    /// From this height on it bends in the wind, up to that one.
    pub sway: Option<(f32, f32)>,
    /// The sheet goes on in the next model: its left and right side are no cut edges.
    pub endless: bool,
    put: Lay,
    sheets: u32,
}

impl Desk {
    pub fn new(edge: f32) -> Self {
        Self { model: Model::default(), edge, thick: edge * 1.5, sway: None, endless: false, put: Lay::default(), sheets: 0 }
    }

    pub fn sway(mut self, from: f32, to: f32) -> Self {
        self.sway = Some((from, to));
        self
    }

    /// Everything glued by `f` goes to this place.
    pub fn on<R>(&mut self, l: Lay, f: impl FnOnce(&mut Self) -> R) -> R {
        let old = self.put;
        self.put = old.then(&l);
        let r = f(self);
        self.put = old;
        r
    }

    pub fn lay(&mut self, line: &[Vec2], z: f32, paint: Paint) -> &mut Self {
        self.lay_open(line, &[], z, paint)
    }

    /// A sheet with holes in it.
    pub fn lay_open(&mut self, line: &[Vec2], holes: &[Line], z: f32, paint: Paint) -> &mut Self {
        if line.len() < 3 {
            return self;
        }
        let put = self.put;
        let place = |l: &[Vec2], ccw: bool| -> Line {
            let mut out: Line = l.iter().map(|p| put.point(*p)).collect();
            if (area(&out) > 0.0) != ccw {
                out.reverse();
            }
            out
        };
        let mut rings = vec![place(line, true)];
        rings.extend(holes.iter().filter(|h| h.len() > 2).map(|h| place(h, false)));
        let all: Line = rings.iter().flatten().copied().collect();
        let (lo, hi) = rings[0].iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
        self.sheets = self.sheets.wrapping_add(1);
        let own = (self.sheets.wrapping_mul(97) & 255) as u8;
        let z = put.z + z;
        let sway = self.sway;
        let bend = |y: f32| sway.map_or(0, |(a, b)| (((y - a) / (b - a).max(1e-3)).clamp(0.0, 1.0) * 255.0) as u8);
        let color = |y: f32, edge: bool| {
            let c = if edge { paint.edge } else { mix_rgb(paint.low, paint.top, ((y - lo) / (hi - lo).max(1e-4)).clamp(0.0, 1.0)) };
            let b = c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
            [b[0], b[1], b[2], (paint.glow.clamp(0.0, 1.0) * 255.0) as u8]
        };
        let shine = (paint.shine.clamp(0.0, 1.0) * 255.0) as u8;
        let tilt = if put.size.x < 0.0 { vec2(-paint.tilt.x, paint.tilt.y) } else { paint.tilt };
        let face = pack(tilt.x, tilt.y, 1.0, paint.stuff);

        let first = self.model.corners.len() as u32;
        let mut inner: Vec<Line> = rings.iter().map(|r| inset(r, self.edge)).collect();
        let ends = rings[0].iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
        let endless = self.endless;
        let side = move |p: Vec2| endless && ((p.x - ends.0).abs() < 1e-3 || (p.x - ends.1).abs() < 1e-3);
        for (i, r) in inner[0].iter_mut().zip(&rings[0]) {
            if side(*r) {
                i.x = r.x;
            }
        }
        for p in inner.iter().flatten() {
            self.corner(*p, z, face, color(p.y, false), [bend(p.y), 0, shine, own]);
        }
        let tris = fill(&all, &rings.iter().map(Vec::len).collect::<Vec<_>>());
        self.model.triangles.extend(tris.into_iter().map(|t| first + t));

        // The slope from the front of the sheet to its cut edge.
        for (ring, inner) in rings.iter().zip(&inner) {
            let n = ring.len();
            for i in 0..n {
                let j = (i + 1) % n;
                let d = ring[j] - ring[i];
                let l = d.length();
                if l < 1e-5 || side(ring[i]) && side(ring[j]) && d.x.abs() < 1e-3 {
                    continue;
                }
                let out = pack(d.y / l * 0.9, -d.x / l * 0.9, 0.75, paint.stuff);
                let at = self.model.corners.len() as u32;
                for (p, z) in [(ring[i], z - self.thick), (ring[j], z - self.thick), (inner[j], z), (inner[i], z)] {
                    self.corner(p, z, out, color(p.y, true), [bend(p.y), 255, shine, own]);
                }
                self.model.triangles.extend([at, at + 1, at + 2, at, at + 2, at + 3]);
            }
        }
        self
    }

    /// Torn, not cut: the white inside of the paper shows along the edge.
    pub fn tear(&mut self, line: &[Vec2], z: f32, paint: Paint, rng: &mut Rng, rough: f32) -> &mut Self {
        let outer = torn(line, rng, rough);
        let white = Paint { top: shade(paint.top, 0.72), low: shade(paint.low, 0.60), edge: [0.97, 0.95, 0.91], ..paint };
        self.lay(&outer, z - self.thick * 0.5, white);
        let salt = rng.range(0.0, 900.0);
        let n = outer.len();
        let normals = miters(&outer);
        let ccw = if area(&outer) > 0.0 { 1.0 } else { -1.0 };
        let inner: Line = (0..n)
            .map(|i| {
                let k = 0.55 + 0.75 * noise1(salt + i as f32 * 0.31) + 0.35 * noise1(salt + 50.0 + i as f32 * 1.3);
                outer[i] - normals[i] * (ccw * rough * k.max(0.05))
            })
            .collect();
        self.lay(&inner, z, paint)
    }

    /// Glues a finished model on, for example a window or a banner.
    pub fn glue(&mut self, m: &Model, at: Lay) -> &mut Self {
        let put = self.put.then(&at);
        let first = self.model.corners.len() as u32;
        let (s, c) = put.turn.sin_cos();
        let flip = put.size.x < 0.0;
        for k in &m.corners {
            let p = put.point(vec2(k.at[0], k.at[1]));
            let (mut nx, ny) = (f32::from(k.normal[0]), f32::from(k.normal[1]));
            if flip {
                nx = -nx;
            }
            let normal = [(nx * c - ny * s) as i8, (nx * s + ny * c) as i8, k.normal[2], k.normal[3]];
            self.model.corners.push(Corner { at: [p.x, p.y, put.z + k.at[2]], normal, ..*k });
            self.model.reach = self.model.reach.max(p.length());
        }
        self.model.triangles.extend(m.triangles.iter().map(|t| first + t));
        self
    }

    fn corner(&mut self, p: Vec2, z: f32, normal: [i8; 4], color: [u8; 4], more: [u8; 4]) {
        self.model.reach = self.model.reach.max((p.x * p.x + p.y * p.y + z * z).sqrt());
        self.model.corners.push(Corner { at: [p.x, p.y, z], normal, color, more });
    }

    /// A folded strip that lies on the ground: along `line`, from depth `far` to `near`.
    pub fn floor(&mut self, line: &[Vec2], far: f32, near: f32, paint: Paint) -> &mut Self {
        self.sheets = self.sheets.wrapping_add(1);
        let own = (self.sheets.wrapping_mul(97) & 255) as u8;
        let mix = |k: f32| {
            let c = mix_rgb(paint.low, paint.top, k).map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
            [c[0], c[1], c[2], (paint.glow * 255.0) as u8]
        };
        for w in line.windows(2) {
            let d = (w[1] - w[0]).normalized();
            let n = pack(-d.y, d.x, 0.0, paint.stuff);
            let at = self.model.corners.len() as u32;
            for (p, z, k) in [(w[0], near, 1.0), (w[1], near, 1.0), (w[1], far, 0.0), (w[0], far, 0.0)] {
                self.corner(p, z, n, mix(k), [0, 0, 0, own]);
            }
            self.model.triangles.extend([at, at + 1, at + 2, at, at + 2, at + 3]);
        }
        self
    }

    /// The torn end of a floor: points that reach to the left over whatever lies there. `high`: height of
    /// the ground at a place.
    pub fn fringe(&mut self, high: impl Fn(f32) -> f32, far: f32, near: f32, long: f32, paint: Paint, rng: &mut Rng) -> &mut Self {
        self.sheets = self.sheets.wrapping_add(1);
        let own = (self.sheets.wrapping_mul(97) & 255) as u8;
        let up = pack(0.0, 1.0, 0.0, paint.stuff);
        let color = |p: Paint, c: Rgb| {
            let c = c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
            [c[0], c[1], c[2], (p.glow * 255.0) as u8]
        };
        let n = ((near - far) / 0.30).round().max(2.0) as usize;
        let deep = |k: usize| lerp(far, near, k as f32 / n as f32);
        for k in 0..n {
            let x = -long * if k % 2 == 0 { rng.range(0.55, 1.0) } else { rng.range(0.10, 0.50) };
            let at = self.model.corners.len() as u32;
            for (x, z, c) in [(0.0, deep(k + 1), paint.top), (0.0, deep(k), paint.top), (x, lerp(deep(k), deep(k + 1), rng.range(0.3, 0.7)), paint.edge)] {
                self.corner(vec2(x, high(x)), z, up, color(paint, c), [0, 0, 0, own]);
            }
            self.model.triangles.extend([at, at + 1, at + 2]);
        }
        self
    }

    pub fn done(self) -> Arc<Model> {
        Arc::new(self.model())
    }

    pub fn model(mut self) -> Model {
        self.model.front_first();
        self.model
    }
}

fn pack(x: f32, y: f32, z: f32, stuff: Stuff) -> [i8; 4] {
    let l = (x * x + y * y + z * z).sqrt().max(1e-4);
    [(x / l * 127.0) as i8, (y / l * 127.0) as i8, (z / l * 127.0) as i8, stuff as i8]
}

pub fn cross(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

/// Twice the area; positive if the line runs against the clock.
pub fn area(l: &[Vec2]) -> f32 {
    (0..l.len()).map(|i| cross(l[i], l[(i + 1) % l.len()])).sum()
}

/// The way out of the shape at every point; longer at corners, so that a shifted edge stays parallel.
fn miters(l: &[Vec2]) -> Vec<Vec2> {
    let n = l.len();
    let normal = |i: usize| {
        let d = l[(i + 1) % n] - l[i];
        let k = d.length().max(1e-6);
        vec2(d.y / k, -d.x / k)
    };
    (0..n)
        .map(|i| {
            let (a, b) = (normal((i + n - 1) % n), normal(i));
            (a + b) * (1.0 / (1.0 + a.x * b.x + a.y * b.y).max(0.45))
        })
        .collect()
}

/// The same line a little further inside. Fine details lose less than the asked width.
pub fn inset(l: &[Vec2], by: f32) -> Line {
    let n = l.len();
    let out = miters(l);
    (0..n)
        .map(|i| {
            let (a, b) = ((l[i] - l[(i + n - 1) % n]).length(), (l[(i + 1) % n] - l[i]).length());
            l[i] - out[i] * by.min(0.30 * a.min(b))
        })
        .collect()
}

fn inside(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    cross(b - a, p - a) >= 0.0 && cross(c - b, p - b) >= 0.0 && cross(a - c, p - c) >= 0.0
}

fn crosses(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let (r, s) = (b - a, d - c);
    let k = cross(r, s);
    if k.abs() < 1e-12 {
        return false;
    }
    let (t, u) = (cross(c - a, s) / k, cross(c - a, r) / k);
    t > 1e-5 && t < 1.0 - 1e-5 && u > 1e-5 && u < 1.0 - 1e-5
}

/// Triangles for a shape. `p` holds its outline, followed by the holes; `rings` says how many points each has.
fn fill(p: &[Vec2], rings: &[usize]) -> Vec<u32> {
    let mut ring: Vec<u32> = (0..rings[0] as u32).collect();
    let mut from = rings[0];
    for &n in &rings[1..] {
        let hole: Vec<u32> = (from as u32..(from + n) as u32).collect();
        from += n;
        // A cut from the hole to the outline that crosses nothing.
        let mut ways: Vec<(f32, usize, usize)> = Vec::new();
        for (h, hp) in hole.iter().enumerate().step_by((n / 24).max(1)) {
            for (r, rp) in ring.iter().enumerate() {
                ways.push(((p[*hp as usize] - p[*rp as usize]).length_sq(), h, r));
            }
        }
        ways.sort_by(|a, b| a.0.total_cmp(&b.0));
        let free = |h: usize, r: usize| {
            let (a, b) = (p[hole[h] as usize], p[ring[r] as usize]);
            let hits = |l: &[u32]| (0..l.len()).any(|i| crosses(a, b, p[l[i] as usize], p[l[(i + 1) % l.len()] as usize]));
            !hits(&ring) && !hits(&hole)
        };
        let Some(&(_, h, r)) = ways.iter().find(|w| free(w.1, w.2)).or(ways.first()) else { continue };
        let mut way: Vec<u32> = ring[..=r].to_vec();
        way.extend((0..=n).map(|i| hole[(h + i) % n]));
        way.extend_from_slice(&ring[r..]);
        ring = way;
    }
    let mut out = Vec::with_capacity(ring.len() * 3);
    let (mut i, mut miss) = (0, 0);
    while ring.len() > 3 {
        let n = ring.len();
        i %= n;
        let [a, b, c] = [ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]];
        let [pa, pb, pc] = [a, b, c].map(|k| p[k as usize]);
        let bend = cross(pb - pa, pc - pb);
        let ear = bend > 0.0
            && !ring.iter().any(|&k| {
                let q = p[k as usize];
                q != pa && q != pb && q != pc && inside(q, pa, pb, pc)
            });
        // A line that touches itself has no clean ear left at some point; then any corner will do.
        if ear || bend.abs() < 1e-10 || miss > n {
            if bend.abs() >= 1e-10 {
                out.extend([a, b, c]);
            }
            ring.remove(i);
            i = i.saturating_sub(1);
            miss = 0;
        } else {
            i += 1;
            miss += 1;
        }
    }
    out.extend(ring);
    out
}

// ============================================================================
// Shapes
// ============================================================================

pub fn poly(p: &[(f32, f32)]) -> Line {
    p.iter().map(|(x, y)| vec2(*x, *y)).collect()
}

/// A box that stands on the ground, `w` wide around the middle.
pub fn slab(w: f32, h: f32) -> Line {
    poly(&[(-w * 0.5, 0.0), (w * 0.5, 0.0), (w * 0.5, h), (-w * 0.5, h)])
}

pub fn disc(r: f32, n: usize) -> Line {
    (0..n).map(|i| Vec2::angled(i as f32 / n as f32 * std::f32::consts::TAU) * r).collect()
}

/// Points between `a` and `b` radius, like a star or a cog.
pub fn star(a: f32, b: f32, points: usize) -> Line {
    (0..points * 2).map(|i| Vec2::angled(i as f32 / points as f32 * std::f32::consts::PI) * if i % 2 == 0 { a } else { b }).collect()
}

fn bow(a: Vec2, b: Vec2, c: Vec2, d: Vec2, t: f32) -> Vec2 {
    let (t2, t3) = (t * t, t * t * t);
    (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2 + (b * 3.0 - a - c * 3.0 + d) * t3) * 0.5
}

/// A round curve through all the points.
pub fn curve(l: &[Vec2], per: usize) -> Line {
    let n = l.len();
    let mut out: Line = (0..n.saturating_sub(1))
        .flat_map(|i| {
            let [a, b, c, d] = [l[i.saturating_sub(1)], l[i], l[i + 1], l[(i + 2).min(n - 1)]];
            (0..per).map(move |k| bow(a, b, c, d, k as f32 / per as f32))
        })
        .collect();
    out.extend(l.last());
    out
}

/// A strip along a line that starts `a` wide and ends `b` wide.
pub fn strip(l: &[Vec2], a: f32, b: f32) -> Line {
    let n = l.len();
    let side = |i: usize| {
        let d = (l[(i + 1).min(n - 1)] - l[i.saturating_sub(1)]).normalized();
        vec2(-d.y, d.x) * (lerp(a, b, i as f32 / (n - 1).max(1) as f32) * 0.5)
    };
    let mut out: Line = (0..n).map(|i| l[i] - side(i)).collect();
    out.extend((0..n).rev().map(|i| l[i] + side(i)));
    out
}

/// An arm or a leg from the joint downwards: widths at the joint, at the thickest place and at the end.
pub fn limb(long: f32, a: f32, belly: f32, b: f32) -> Line {
    poly(&[
        (-a * 0.42, a * 0.28), (a * 0.10, a * 0.42), (a * 0.48, a * 0.18), (belly * 0.52, -long * 0.30), (b * 0.52, -long * 0.96), (b * 0.10, -long - b * 0.25),
        (-b * 0.46, -long * 0.97), (-belly * 0.44, -long * 0.36), (-a * 0.52, -a * 0.10),
    ])
}

/// Cuts teeth into a line, `size` apart and `deep` outwards, all of them leaning by `lean`: fur, grass, shingles.
pub fn teeth(l: &[Vec2], size: f32, deep: f32, lean: f32, rng: &mut Rng) -> Line {
    let n = l.len();
    let mut out = Line::new();
    for i in 0..n {
        let (a, b) = (l[i], l[(i + 1) % n]);
        let d = b - a;
        let long = d.length();
        let count = (long / size).round().max(1.0) as usize;
        let (way, side) = (d / long.max(1e-5), vec2(d.y, -d.x) / long.max(1e-5));
        for k in 0..count {
            let (s, e) = (k as f32 / count as f32, (k as f32 + 1.0) / count as f32);
            out.push(a + d * s);
            let tip = lerp(s, e, 0.5 + 0.18 * rng.signed());
            out.push(a + d * tip + side * (deep * rng.range(0.55, 1.25)) + way * (lean * rng.range(0.6, 1.3)));
        }
    }
    out
}

/// As if it had been torn by hand.
pub fn torn(l: &[Vec2], rng: &mut Rng, rough: f32) -> Line {
    let step = (rough * 2.2).max(0.02);
    let salt = rng.range(0.0, 999.0);
    let n = l.len();
    let ccw = if area(l) > 0.0 { 1.0 } else { -1.0 };
    let mut out = Line::new();
    let mut way = 0.0;
    for i in 0..n {
        let (a, b) = (l[i], l[(i + 1) % n]);
        let d = b - a;
        let long = d.length();
        let count = (long / step).ceil().clamp(1.0, 90.0) as usize;
        let side = vec2(d.y, -d.x) / long.max(1e-5) * ccw;
        for k in 0..count {
            let s = k as f32 / count as f32;
            let at = salt + way + long * s;
            let wild = noise1(at / step * 0.23) * 0.9 + noise1(at / step * 0.71 + 7.0) * 0.5 + rng.signed() * 0.35;
            out.push(a + d * s + side * (wild * rough));
        }
        way += long;
    }
    out
}

/// A round shape that no two hands would cut the same way.
pub fn blob(rng: &mut Rng, rx: f32, ry: f32, points: usize, wild: f32) -> Line {
    let turn = rng.range(0.0, 6.28);
    (0..points)
        .map(|i| {
            let a = Vec2::angled(turn + (i as f32 + 0.35 * rng.signed()) / points as f32 * std::f32::consts::TAU);
            vec2(a.x * rx, a.y * ry) * (1.0 + wild * rng.signed())
        })
        .collect()
}

/// Half circles along the way of an arch, like clouds and round trees have them.
pub fn scallops(l: &[Vec2], bumps: usize, deep: f32, rng: &mut Rng) -> Line {
    // Even steps along the whole line first.
    let n = l.len();
    let long: f32 = (0..n).map(|i| (l[(i + 1) % n] - l[i]).length()).sum();
    let mut marks: Vec<f32> = (0..bumps).map(|i| (i as f32 + 0.30 * rng.signed()) / bumps as f32 * long).collect();
    marks.sort_by(f32::total_cmp);
    let at = |mut s: f32| {
        s = s.rem_euclid(long);
        for i in 0..n {
            let d = l[(i + 1) % n] - l[i];
            let k = d.length();
            if s <= k {
                return l[i] + d * (s / k.max(1e-5));
            }
            s -= k;
        }
        l[0]
    };
    let mut out = Line::new();
    for i in 0..bumps {
        let (a, b) = (at(marks[i]), at(if i + 1 < bumps { marks[i + 1] } else { marks[0] + long }));
        let (mid, half) = ((a + b) * 0.5, (b - a) * 0.5);
        let side = vec2(half.y, -half.x);
        for k in 0..7 {
            let (s, c) = (std::f32::consts::PI * k as f32 / 7.0).sin_cos();
            out.push(mid - half * c + side * (s * deep));
        }
    }
    out
}

pub fn moved(l: &[Vec2], by: Vec2) -> Line {
    l.iter().map(|p| *p + by).collect()
}

pub fn grown(l: &[Vec2], x: f32, y: f32) -> Line {
    l.iter().map(|p| vec2(p.x * x, p.y * y)).collect()
}

/// Down from the ends of an open line to the depth `y`.
pub fn hang(mut l: Line, y: f32) -> Line {
    if let (Some(a), Some(b)) = (l.first().copied(), l.last().copied()) {
        l.push(vec2(b.x, y));
        l.push(vec2(a.x, y));
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covered(p: &[Vec2], t: &[u32]) -> f32 {
        t.chunks(3).map(|t| cross(p[t[1] as usize] - p[t[0] as usize], p[t[2] as usize] - p[t[0] as usize]).abs()).sum()
    }

    #[test]
    fn triangles_cover_the_whole_sheet_and_leave_the_holes_open() {
        let mut rng = Rng::new(0.3, 8);
        for n in 0..60 {
            let mut l = blob(&mut rng, 2.0, 1.4, 6 + n % 30, 0.25);
            if n % 3 == 0 {
                l = teeth(&l, 0.2, 0.1, 0.02, &mut rng);
            }
            let t = fill(&l, &[l.len()]);
            assert!((covered(&l, &t) - area(&l)).abs() < 0.02 * area(&l), "{n}");
            let mut hole = blob(&mut rng, 0.5, 0.4, 9, 0.2);
            hole.reverse();
            let mut all = l.clone();
            all.extend(&hole);
            let t = fill(&all, &[l.len(), hole.len()]);
            assert!((covered(&all, &t) - area(&l) - area(&hole)).abs() < 0.03 * area(&l), "{n} with a hole");
        }
    }

    #[test]
    fn a_glued_model_is_whole() {
        let mut rng = Rng::new(0.7, 2);
        let mut desk = Desk::new(0.02).sway(0.0, 2.0);
        desk.tear(&slab(1.0, 2.0), 0.0, Paint::new(hex(0xAA3322)), &mut rng, 0.04);
        desk.on(lay(0.0, 1.0).turn(0.4).size(0.5).z(0.1), |d| {
            d.lay(&star(1.0, 0.5, 7), 0.0, Paint::new([0.9; 3]).glow(1.0));
        });
        desk.floor(&poly(&[(0.0, 0.0), (1.0, 0.2), (2.0, 0.1)]), -1.0, 1.0, Paint::new([0.5; 3]));
        let m = desk.done();
        assert!(m.triangles.iter().all(|t| (*t as usize) < m.corners.len()) && m.triangles.len() % 3 == 0);
        assert!(m.corners.iter().all(|c| c.at.iter().all(|v| v.is_finite())) && m.reach > 1.9 && m.reach < 3.0, "{}", m.reach);
        assert_eq!(std::mem::size_of::<Corner>(), 24);
    }

    #[test]
    fn a_torn_line_stays_close_to_the_cut() {
        let mut rng = Rng::new(0.2, 4);
        let l = slab(3.0, 2.0);
        let t = torn(&l, &mut rng, 0.05);
        assert!(t.len() > 60 && t.iter().all(|p| p.x.abs() < 1.7 && p.y > -0.2 && p.y < 2.2));
    }
}
