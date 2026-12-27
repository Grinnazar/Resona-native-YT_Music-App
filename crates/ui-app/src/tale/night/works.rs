//! Inside of the clock tower: the great dial with the moon behind it, wheels that turn each other,
//! the pendulum, weights and bells.

use egui::{vec2, Vec2};

use super::nave::panel;
use super::shapes::{bar, ring, rod, Wrap};
use super::skins::Look;
use super::solid::{v3, Mesh, Painter, Place, Skin, Turn, V3};
use crate::progress_bar::scene::rng::{noise1, smoothstep};
use crate::tale::canvas::{dim, ink, Canvas, Ink, GLOWING};

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;

/// Middle of the dial, and its radius.
pub const DIAL: V3 = v3(0.0, 5.0, 9.0);
pub const R: f32 = 4.4;
/// The room: half its width, the wall with the door, and the roof.
pub const WALL: f32 = 7.6;
pub const DOOR: f32 = -4.6;
const ROOF: f32 = 13.0;
/// The walk in front of the dial: its height and its middle.
pub const WALK: f32 = 1.5;
pub const WALK_Z: f32 = 6.35;
/// Where the pendulum hangs, how long it is and how big its disc.
pub const PIVOT: V3 = v3(0.0, 10.3, 5.05);
pub const LONG: f32 = 8.2;
pub const DISC: f32 = 0.72;
/// Radius of a wheel per tooth, so all of them fit into each other.
const TOOTH: f32 = 0.10;
/// Way of the moonlight: metres back into the room for every metre down.
pub const FALL: f32 = 1.2;
/// Side of the picture of light that falls through the dial.
const SLIDE: i32 = 128;

/// A wheel: its place, its teeth, and the wheel that drives it (or the train it begins).
pub struct Wheel {
    pub at: V3,
    pub n: usize,
    pub by: Result<usize, usize>,
    mesh: usize,
}

/// How everything in the tower stands right now.
#[derive(Debug, Clone, Default)]
pub struct State {
    /// Turn of the first wheel of every train.
    pub trains: [f32; 4],
    /// Minutes since midnight, may be negative.
    pub minutes: f32,
    /// Brightness of the glass, and of every number.
    pub glass: f32,
    pub digits: [f32; 12],
    /// Angle of the pendulum, positive to the right.
    pub swing: f32,
    pub bells: [f32; 3],
    /// How far the weights have sunk, 0..1.
    pub sunk: f32,
    pub lever: f32,
}

pub struct Works {
    room: Mesh,
    timber: Mesh,
    glass: Mesh,
    digits: Vec<Mesh>,
    minute: Mesh,
    hour: Mesh,
    cogs: Vec<Mesh>,
    pub wheels: Vec<Wheel>,
    disc: Mesh,
    bell: Mesh,
    weight: Mesh,
    pub stand: Mesh,
    /// The dial as light on the floor: what comes through, before anything stands in the way.
    plain: Canvas,
    slide: Canvas,
}

/// Toothed wheel around z, `n` teeth; its angle is measured clockwise from the top.
fn cog(n: usize, spokes: usize, thick: f32, skin: Look) -> Mesh {
    let mut m = Mesh::default();
    let r = n as f32 * TOOTH;
    let (root, tip) = (r - 0.115, r + 0.095);
    let rim = if r > 0.75 { root - 0.10 - 0.09 * r } else { 0.0 };
    let z = thick * 0.5;
    let step = TAU / n as f32;
    let at = |a: f32, r: f32| v3(a.sin() * r, a.cos() * r, 0.0);
    let uv = |p: V3| [p.x * 30.0 + 90.0, 90.0 - p.y * 30.0];
    // Front and back at once; corners clockwise from the front.
    let mut plate = |p: [V3; 4], z: f32| {
        let (f, b) = (v3(0.0, 0.0, -z), v3(0.0, 0.0, z));
        m.quad([p[0] + f, p[1] + f, p[2] + f, p[3] + f], p.map(uv), skin as usize);
        m.quad([p[1] + b, p[0] + b, p[3] + b, p[2] + b], [uv(p[1]), uv(p[0]), uv(p[3]), uv(p[2])], skin as usize);
    };
    for i in 0..n {
        let a = i as f32 * step;
        plate([at(a - 0.17 * step, tip), at(a + 0.17 * step, tip), at(a + 0.31 * step, root), at(a - 0.31 * step, root)], z);
        if rim > 0.0 {
            plate([at(a - 0.5 * step, root), at(a + 0.5 * step, root), at(a + 0.5 * step, rim), at(a - 0.5 * step, rim)], z);
        } else {
            plate([at(a - 0.5 * step, root), at(a + 0.5 * step, root), V3::ZERO, V3::ZERO], z);
        }
    }
    let hub = 0.13 + 0.05 * r;
    if rim > 0.0 {
        for i in 0..spokes {
            // A little wider at the hub.
            let a = (i as f32 + 0.5) / spokes as f32 * TAU;
            let (up, side) = (at(a, 1.0), v3(a.cos(), -a.sin(), 0.0));
            let (w0, w1) = (0.075 + 0.02 * r, 0.05 + 0.012 * r);
            plate([up * (rim + 0.03) - side * w1, up * (rim + 0.03) + side * w1, up * hub + side * w0, up * hub - side * w0], z * 0.6);
        }
    }
    // The hub stands out.
    for i in 0..8 {
        let (a, b) = (i as f32 / 8.0 * TAU, (i + 1) as f32 / 8.0 * TAU);
        plate([at(a, hub + 0.05), at(b, hub + 0.05), at(b, 0.0), at(a, 0.0)], z + 0.07);
    }
    let mut edge = |a: V3, b: V3, z: f32| {
        // Seen from outside while going around clockwise.
        let (f, k) = (v3(0.0, 0.0, -z), v3(0.0, 0.0, z));
        let l = (b - a).len() * 30.0;
        m.quad([a + k, b + k, b + f, a + f], [[0.0, 0.0], [l, 0.0], [l, 60.0 * z], [0.0, 60.0 * z]], skin as usize);
    };
    for i in 0..n {
        let a = i as f32 * step;
        let (p, q, s, t) = (at(a - 0.31 * step, root), at(a - 0.17 * step, tip), at(a + 0.17 * step, tip), at(a + 0.31 * step, root));
        edge(p, q, z);
        edge(q, s, z);
        edge(s, t, z);
        edge(t, at(a + 0.69 * step, root), z);
        if rim > 0.0 {
            edge(at(a + 0.5 * step, rim), at(a - 0.5 * step, rim), z);
        }
    }
    for i in 0..8 {
        edge(at(i as f32 / 8.0 * TAU, hub + 0.05), at((i + 1) as f32 / 8.0 * TAU, hub + 0.05), z + 0.07);
    }
    m
}

/// Flat round picture that looks to the front, or to the back.
fn disc(m: &mut Mesh, r: f32, z: f32, skin: Look, half: f32, sides: usize, front: bool) {
    let n = v3(0.0, 0.0, if front { -1.0 } else { 1.0 });
    let mid = m.corner(v3(0.0, 0.0, z), n, [half, half]);
    let first = m.corners.len() as u32;
    for i in 0..=sides {
        let (s, c) = (i as f32 / sides as f32 * TAU).sin_cos();
        m.corner(v3(s * r, c * r, z), n, [half + s * (half - 0.5), half - c * (half - 0.5)]);
    }
    for i in 0..sides as u32 {
        m.faces.push((if front { [mid, first + i, first + i + 1] } else { [mid, first + i + 1, first + i] }, skin as usize));
    }
}

/// Flat pieces of a clock hand that points up, one behind the other.
fn hand(parts: &[&[[f32; 2]]]) -> Mesh {
    let mut m = Mesh::default();
    for p in parts {
        let o: Vec<Vec2> = p.iter().map(|q| vec2(q[0], q[1])).collect();
        m.slab(&o, 0.07, Look::Iron, vec2(-1.0, -1.0), vec2(1.0, 4.0), [32.0, 80.0], Look::Iron, 20.0);
    }
    m
}

const MINUTE: [&[[f32; 2]]; 4] = [
    &[[-0.075, 3.30], [0.075, 3.30], [0.13, -0.90], [-0.13, -0.90]],
    &[[0.0, 3.32], [0.30, 2.78], [0.0, 2.44], [-0.30, 2.78]],
    &[[0.0, 4.06], [0.19, 3.42], [0.0, 3.16], [-0.19, 3.42]],
    &[[-0.24, -0.62], [0.24, -0.62], [0.30, -1.08], [-0.30, -1.08]],
];
const HOUR: [&[[f32; 2]]; 4] = [
    &[[-0.11, 2.10], [0.11, 2.10], [0.17, -0.70], [-0.17, -0.70]],
    &[[-0.10, 2.18], [0.10, 2.18], [0.46, 1.92], [-0.46, 1.92]],
    &[[-0.46, 1.94], [0.46, 1.94], [0.10, 1.62], [-0.10, 1.62]],
    &[[0.0, 2.92], [0.30, 2.24], [0.0, 1.90], [-0.30, 2.24]],
];

/// Turns something in the plane of the dial, clockwise.
fn turned(p: [f32; 2], a: f32) -> [f32; 2] {
    let (s, c) = a.sin_cos();
    [p[0] * c + p[1] * s, p[1] * c - p[0] * s]
}

impl Works {
    pub fn new(skins: &[Skin]) -> Self {
        let mut room = Mesh::default();
        // Wall around the dial: from the circle out to the edges of the wall.
        let n = 48;
        let out = |a: f32| {
            let (s, c) = a.sin_cos();
            let far = (WALL / s.abs().max(1e-3)).min(if c > 0.0 { ROOF - DIAL.y } else { DIAL.y } / c.abs().max(1e-3)) * 1.35;
            v3(s, c, 0.0) * far + DIAL
        };
        for i in 0..n {
            let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
            let on = |a: f32| v3(a.sin(), a.cos(), 0.0) * (R - 0.02) + DIAL;
            let uv = |p: V3| [p.x * 20.0, -p.y * 20.0];
            let p = [out(a), out(b), on(b), on(a)];
            room.quad(p, p.map(uv), Look::Brick as usize);
        }
        let frame: Vec<V3> = (0..=32).map(|i| { let (s, c) = (i as f32 / 32.0 * TAU).sin_cos(); v3(s, c, 0.0) * (R + 0.12) + DIAL - v3(0.0, 0.0, 0.06) }).collect();
        bar(&mut room, &frame, 0.24, Look::Hewn);
        for s in [-1.0f32, 1.0] {
            let long = DIAL.z - DOOR;
            let along = v3(0.0, 0.0, long) * -s;
            panel(&mut room, v3(WALL * s, ROOF, if s > 0.0 { DIAL.z } else { DOOR }), along, v3(0.0, -ROOF, 0.0), [8, 7], Look::Brick, 20.0);
            for z in [0.6f32, 3.6] {
                let x = (WALL - 0.05) * s;
                let (l, r) = (z + 0.62 * s, z - 0.62 * s);
                room.quad([v3(x, 6.1, l), v3(x, 6.1, r), v3(x, 3.0, r), v3(x, 3.0, l)], [[0.0, 0.0], [32.0, 0.0], [32.0, 63.9], [0.0, 63.9]], Look::Lancet as usize);
            }
        }
        panel(&mut room, v3(WALL, ROOF, DOOR), v3(-2.0 * WALL, 0.0, 0.0), v3(0.0, -ROOF, 0.0), [6, 6], Look::Brick, 20.0);
        room.quad([v3(1.1, 3.3, DOOR + 0.05), v3(-1.1, 3.3, DOOR + 0.05), v3(-1.1, 0.0, DOOR + 0.05), v3(1.1, 0.0, DOOR + 0.05)], [[0.0, 0.0], [64.0, 0.0], [64.0, 95.9], [0.0, 95.9]], Look::Portal as usize);
        panel(&mut room, v3(-WALL, ROOF, DOOR), v3(2.0 * WALL, 0.0, 0.0), v3(0.0, 0.0, DIAL.z - DOOR), [4, 4], Look::Wood, 16.0);

        let mut timber = Mesh::default();
        for s in [-1.0f32, 1.0] {
            for z in [-1.4f32, 2.1, 5.4] {
                timber.block(v3(7.15 * s, 0.0, z), v3(0.24, ROOF, 0.24), Look::Wood, 40.0);
            }
            // Braces between the posts.
            for (z0, z1) in [(-1.4f32, 2.1f32), (5.4, 2.1)] {
                bar(&mut timber, &[v3(7.15 * s, 6.9, z0), v3(7.15 * s, 9.6, z1)], 0.13, Look::Wood);
            }
            for y in [6.8f32, 10.3] {
                timber.block(v3(7.15 * s, y, 2.0), v3(0.18, 0.34, 6.8), Look::Wood, 40.0);
            }
            timber.block(v3(3.9 * s, 10.7, 2.0), v3(0.20, 0.42, 6.8), Look::Wood, 40.0);
            // Little houses at the ends of the walk, where the figures wait.
            timber.block(v3(6.98 * s, WALK, WALK_Z), v3(0.62, 2.35, 0.52), Look::Wood, 40.0);
            timber.quad(
                if s > 0.0 {
                    [v3(6.35, WALK + 2.15, WALK_Z + 0.42), v3(6.35, WALK + 2.15, WALK_Z - 0.42), v3(6.35, WALK, WALK_Z - 0.42), v3(6.35, WALK, WALK_Z + 0.42)]
                } else {
                    [v3(-6.35, WALK + 2.15, WALK_Z - 0.42), v3(-6.35, WALK + 2.15, WALK_Z + 0.42), v3(-6.35, WALK, WALK_Z + 0.42), v3(-6.35, WALK, WALK_Z - 0.42)]
                },
                [[0.0, 0.0], [64.0, 0.0], [64.0, 95.9], [0.0, 95.9]],
                Look::Portal as usize,
            );
        }
        for (z, y) in [(PIVOT.z, 10.3f32), (1.2, 10.3), (-2.4, 8.8)] {
            timber.block(v3(0.0, y, z), v3(WALL, 0.44, 0.24), Look::Wood, 40.0);
        }
        // The walk in front of the dial, on beams, with a railing of iron.
        timber.block(v3(0.0, WALK - 0.20, WALK_Z), v3(WALL, 0.20, 0.56), Look::Wood, 40.0);
        for i in 0..7 {
            let x = (i as f32 - 3.0) * 2.3;
            timber.block(v3(x, 0.0, WALK_Z + 0.36), v3(0.11, WALK - 0.2, 0.11), Look::Wood, 40.0);
        }
        // Steps up to it on the left.
        for i in 0..5 {
            timber.block(v3(-6.4 + 0.42 * i as f32, 0.0, WALK_Z - 0.95), v3(0.21, 1.42 - 0.29 * i as f32, 0.36), Look::Wood, 40.0);
        }

        let mut glass = Mesh::default();
        disc(&mut glass, R, 0.0, Look::Dial, 128.0, 48, true);
        // Every number is a piece of its own, so it can light up when the bell has struck.
        let digits = (1..=12)
            .map(|k| {
                let a = k as f32 / 12.0 * TAU;
                let (up, side) = (v3(a.sin(), a.cos(), 0.0), v3(a.cos(), -a.sin(), 0.0));
                let c = up * (R * 0.773) - v3(0.0, 0.0, 0.08);
                let (cx, cy) = (((k - 1) % 4 * 32) as f32, ((k - 1) / 4 * 32) as f32);
                let mut m = Mesh::default();
                m.quad([c - side * 0.60 + up * 0.53, c + side * 0.60 + up * 0.53, c + side * 0.60 - up * 0.53, c - side * 0.60 - up * 0.53], [[cx, cy], [cx + 31.9, cy], [cx + 31.9, cy + 31.9], [cx, cy + 31.9]], Look::Digits as usize);
                m
            })
            .collect();

        // Wheels in chains from the floor to the beams, left and right of the dial.
        let z = 7.95;
        let mut wheels: Vec<Wheel> = Vec::new();
        let mut cogs: Vec<Mesh> = Vec::new();
        let mut sizes: Vec<usize> = Vec::new();
        let mut put = |at: V3, n: usize, by: Result<usize, usize>, skin: Look| {
            let mesh = sizes.iter().position(|s| *s == n).unwrap_or_else(|| {
                sizes.push(n);
                cogs.push(cog(n, if n > 15 { 6 } else { 5 }, 0.20, skin));
                sizes.len() - 1
            });
            wheels.push(Wheel { at, n, by, mesh });
        };
        // From the middle of one wheel to the next: teeth of both and a direction.
        let next = |at: V3, a: usize, b: usize, way: f32| at + v3(way.sin(), way.cos(), 0.0) * ((a + b) as f32 * TOOTH);
        let a = v3(5.75, 2.75, z);
        put(a, 17, Err(0), Look::Brass);
        let b = next(a, 17, 11, -0.24);
        put(b, 11, Ok(0), Look::Iron);
        let c = next(b, 11, 8, 0.62);
        put(c, 8, Ok(1), Look::Brass);
        let d = next(c, 8, 14, -0.10);
        put(d, 14, Ok(2), Look::Brass);
        let e = v3(-5.65, 6.35, z);
        put(e, 15, Err(1), Look::Brass);
        let f = next(e, 15, 9, 2.80);
        put(f, 9, Ok(4), Look::Iron);
        let g = next(f, 9, 13, -2.62);
        put(g, 13, Ok(5), Look::Brass);
        let h = next(e, 15, 12, 0.22);
        put(h, 12, Ok(4), Look::Iron);
        // Close to the lens, half in the floor.
        put(v3(3.55, 0.05, 2.75), 13, Err(2), Look::Iron);
        put(v3(-4.7, -0.35, 1.7), 17, Err(3), Look::Brass);

        let mut disc_mesh = Mesh::default();
        disc(&mut disc_mesh, DISC, -0.12, Look::Bob, 32.0, 20, true);
        disc(&mut disc_mesh, DISC, 0.12, Look::Bob, 32.0, 20, false);
        for i in 0..20 {
            let (a, b) = (i as f32 / 20.0 * TAU, (i + 1) as f32 / 20.0 * TAU);
            let q = |a: f32, z: f32| v3(a.sin() * DISC, a.cos() * DISC, z);
            disc_mesh.quad([q(a, 0.12), q(b, 0.12), q(b, -0.12), q(a, -0.12)], [[0.0, 0.0], [6.0, 0.0], [6.0, 6.0], [0.0, 6.0]], Look::Gold as usize);
        }

        let mut bell = Mesh::default();
        let r = |y: f32, k: f32| ring(y, k, k, 0.0);
        bell.tube(&[r(0.06, 0.06), r(-0.02, 0.24), r(-0.14, 0.36), r(-0.52, 0.42), r(-0.86, 0.56), r(-1.04, 0.70), r(-1.10, 0.72)], 12, Wrap::new(Look::Brass, 96.0, 0.0, 50.0), 0.001);
        bell.block(v3(0.0, 0.02, 0.0), v3(0.07, 0.24, 0.10), Look::Iron, 40.0);
        bell.tube(&[r(-0.20, 0.03), r(-0.98, 0.035), r(-1.02, 0.11), r(-1.14, 0.13), r(-1.24, 0.06)], 6, Wrap::new(Look::Iron, 16.0, 0.0, 40.0), 0.0);

        let mut weight = Mesh::default();
        weight.tube(&[r(0.10, 0.05), r(0.0, 0.10), r(-0.05, 0.27), r(-0.80, 0.27), r(-0.88, 0.20), r(-0.94, 0.06)], 9, Wrap::new(Look::Iron, 64.0, 0.0, 50.0), 0.0);

        let mut stand = Mesh::default();
        stand.tube(&[r(0.13, 0.40), r(0.10, 0.44), r(0.03, 0.44), r(0.0, 0.50)], 10, Wrap::new(Look::Gold, 64.0, 0.0, 14.0), 0.0);
        stand.lid(&r(0.13, 0.40), 10, true, Look::Velvet, [20.0, 20.0], 40.0);

        // The same dial in small, as light.
        let skin = &skins[Look::Dial as usize];
        let mut plain = Canvas::new(SLIDE, SLIDE);
        let k = skin.w / SLIDE;
        for y in 0..SLIDE {
            for x in 0..SLIDE {
                let mut sum = [0u32; 3];
                for i in 0..k * k {
                    let p = skin.px[((y * k + i / k) * skin.w + x * k + i % k) as usize];
                    let c: Ink = match p[3] {
                        GLOWING => p,
                        // Nothing holds the moon back where the glass is broken.
                        0 if (x - SLIDE / 2).pow(2) + (y - SLIDE / 2).pow(2) < (SLIDE / 2 - 3).pow(2) => ink(255, 255, 255),
                        _ => [0, 0, 0, 255],
                    };
                    for j in 0..3 {
                        sum[j] += u32::from(c[j]);
                    }
                }
                let n = (k * k) as u32;
                plain.put(x, y, ink((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8));
            }
        }
        Self { room, timber, glass, digits, minute: hand(&MINUTE), hour: hand(&HOUR), cogs, wheels, disc: disc_mesh, bell, weight, stand, slide: plain.clone(), plain }
    }

    /// Angle of a wheel: it is turned by its neighbour, tooth into gap.
    pub fn angle(&self, i: usize, s: &State) -> f32 {
        let w = &self.wheels[i];
        match w.by {
            Err(train) => s.trains[train],
            Ok(j) => {
                let v = &self.wheels[j];
                let d = w.at - v.at;
                let way = d.x.atan2(d.y);
                way + PI + ((way - self.angle(j, s)) * v.n as f32 - PI) / w.n as f32
            }
        }
    }

    /// Middle of the pendulum's disc, and the direction from there up to its hook.
    pub fn disc_at(swing: f32) -> (V3, V3) {
        let up = v3(-swing.sin(), swing.cos(), 0.0);
        (PIVOT - up * LONG, up)
    }

    pub fn bell_at(i: usize) -> V3 {
        [v3(-3.0, 10.2, 1.2), v3(0.35, 10.2, 1.2), v3(3.4, 10.2, 1.2)][i % 3]
    }

    const BELLS: [f32; 3] = [1.15, 1.45, 0.95];

    /// Paints the light that falls through the dial, with everything that stands in its way.
    /// `more` are people and things: from, to, radius.
    pub fn cast(&mut self, s: &State, more: &[(V3, V3, f32)]) {
        self.slide.px.copy_from_slice(&self.plain.px);
        let k = SLIDE as f32 / (2.0 * R);
        let dark: Ink = ink(0, 0, 0);
        // Where in the plane of the dial something in the room is hit by the light.
        let onto = |p: V3| vec2((p.x - DIAL.x + R) * k, (R - (p.y + (DIAL.z - p.z) / FALL - DIAL.y)) * k);
        for (i, lit) in s.digits.iter().enumerate() {
            let a = (i + 1) as f32 / 12.0 * TAU;
            let c = vec2((R + a.sin() * R * 0.773) * k, (R - a.cos() * R * 0.773) * k);
            // Numbers are dark until they burn themselves.
            let hue = if *lit > 0.25 { dim(ink(255, 190, 100), lit.min(1.0)) } else { dark };
            let (up, side) = (vec2(a.sin(), -a.cos()), vec2(a.cos(), a.sin()));
            for j in [-1.0f32, 0.0, 1.0] {
                if (i + 1) % 5 == 0 && j != 0.0 {
                    continue;
                }
                let m = c + side * (j * 4.4);
                self.slide.limb(m - up * 5.6, 1.1, m + up * 5.6, 1.1, |_, _| hue);
            }
        }
        for (parts, a) in [&MINUTE, &HOUR].into_iter().zip(Self::hands(s)) {
            for p in parts.iter() {
                let o: Vec<Vec2> = p.iter().map(|q| turned(*q, a)).map(|t| vec2((R + t[0]) * k, (R - t[1]) * k)).collect();
                self.slide.shape(&o, dark);
            }
        }
        for (i, w) in self.wheels.iter().enumerate() {
            let c = onto(w.at);
            let r = w.n as f32 * TOOTH;
            if w.at.z < 4.0 || c.x + r * k < 0.0 || c.x - r * k > SLIDE as f32 {
                continue;
            }
            let turn = self.angle(i, s);
            let rim = r * 0.80;
            for y in ((c.y - (r + 0.1) * k).max(0.0) as i32)..=((c.y + (r + 0.1) * k) as i32).min(SLIDE - 1) {
                for x in ((c.x - (r + 0.1) * k).max(0.0) as i32)..=((c.x + (r + 0.1) * k) as i32).min(SLIDE - 1) {
                    let d = (vec2(x as f32 + 0.5, y as f32 + 0.5) - c) / k;
                    let l = d.length();
                    let a = d.x.atan2(-d.y) - turn;
                    let tooth = ((a / TAU * w.n as f32).rem_euclid(1.0) - 0.5).abs() > 0.26;
                    let spoke = ((a / TAU * 6.0).rem_euclid(1.0) - 0.5).abs() * TAU / 6.0 * l < 0.10;
                    if l < r - 0.1 && (l > rim || l < 0.25 || spoke) || l < r + 0.09 && l >= r - 0.1 && tooth {
                        self.slide.put(x, y, dark);
                    }
                }
            }
        }
        let (mid, up) = Self::disc_at(s.swing);
        self.slide.disc(onto(mid), DISC * k, dark);
        self.slide.limb(onto(mid), 0.7, onto(mid + up * 6.0), 0.7, |_, _| dark);
        for (a, b, r) in more {
            self.slide.limb(onto(*a), (r * k).max(0.8), onto(*b), (r * k).max(0.8), |_, _| dark);
        }
    }

    /// Light on the floor: 0..1 for red, green and blue.
    #[inline]
    pub fn on_floor(&self, x: f32, z: f32) -> [f32; 3] {
        let k = SLIDE as f32 / (2.0 * R);
        let y = (DIAL.z - z) / FALL - DIAL.y;
        let (u, v) = ((x - DIAL.x + R) * k, (R - y) * k);
        if u < 0.0 || v < 0.0 || u >= SLIDE as f32 || v >= SLIDE as f32 {
            return [0.0; 3];
        }
        let c = self.slide.px[(v as i32 * SLIDE + u as i32) as usize];
        [f32::from(c[0]) / 255.0, f32::from(c[1]) / 255.0, f32::from(c[2]) / 255.0]
    }

    /// Angles of the minute hand and of the hour hand.
    pub fn hands(s: &State) -> [f32; 2] {
        [s.minutes / 60.0 * TAU, s.minutes / 720.0 * TAU]
    }

    /// Is there room for a camera, and nothing big before it?
    pub fn clear(eye: V3, _to: V3) -> bool {
        let inside = eye.x.abs() < 6.3 && eye.z > DOOR + 0.6 && eye.z < DIAL.z - 0.8 && eye.y < 9.6 && eye.y > 0.3;
        let walk = (eye.y - WALK + 0.1).abs() < 0.5 && (eye.z - WALK_Z).abs() < 0.9;
        inside && !walk && (eye - v3(3.55, 0.05, 2.75)).len() > 1.9 && (eye - v3(-4.7, -0.35, 1.7)).len() > 2.2
    }

    pub fn draw(&self, p: &mut Painter, skins: &[Skin], s: &State, level: &dyn Fn(usize) -> f32, time: f32) {
        let home = Place::new(V3::ZERO, Turn::NONE);
        p.glow = 0.22 + 0.9 * level(3) * smoothstep(0.2, 0.7, s.glass);
        p.mesh(&self.room, &home, skins);
        p.glow = 1.0;
        p.mesh(&self.timber, &home, skins);
        let front = Place::new(DIAL, Turn::NONE);
        p.glow = s.glass;
        p.mesh(&self.glass, &front, skins);
        for (m, lit) in self.digits.iter().zip(s.digits) {
            p.glow = lit;
            p.mesh(m, &front, skins);
        }
        p.glow = 1.0;
        let [minute, hour] = Self::hands(s);
        p.mesh(&self.hour, &Place::new(DIAL - v3(0.0, 0.0, 0.16), Turn::roll(hour)), skins);
        p.mesh(&self.minute, &Place::new(DIAL - v3(0.0, 0.0, 0.26), Turn::roll(minute)), skins);
        for (i, w) in self.wheels.iter().enumerate() {
            p.mesh(&self.cogs[w.mesh], &Place::new(w.at, Turn::roll(self.angle(i, s))), skins);
        }
        // The pendulum on its rod, and the anchor it moves.
        let (mid, up) = Self::disc_at(s.swing);
        rod(p, PIVOT, 0.055, mid + up * (DISC - 0.02), 0.045, Look::Gold, skins);
        p.mesh(&self.disc, &Place::new(mid, Turn::roll(-s.swing)), skins);
        for (i, (swing, size)) in s.bells.iter().zip(Self::BELLS).enumerate() {
            let at = Place::sized(Self::bell_at(i), Turn::roll(*swing), size);
            p.mesh(&self.bell, &at, skins);
        }
        for (i, x) in [-6.05f32, 6.15].into_iter().enumerate() {
            let y = if i == 0 { 8.8 - 6.0 * s.sunk } else { 7.6 - 5.4 * s.sunk };
            let sway = 0.05 * noise1(time * 0.8 + 9.0 * i as f32);
            let at = v3(x + sway, y, 5.35);
            p.mesh(&self.weight, &Place::new(at, Turn::roll(sway)), skins);
            // Links of a chain.
            let n = ((10.6 - y) / 0.17) as i32;
            for k in 0..n {
                let y = y + 0.1 + 0.17 * k as f32;
                let q = v3(x + sway * (1.0 - k as f32 / n as f32), y, 5.35);
                p.thread(q, q + V3::UP * 0.12, if k % 2 == 0 { ink(96, 92, 88) } else { ink(48, 46, 52) });
            }
        }
        // The lever she pulls.
        let foot = LEVER;
        let tip = foot + v3(-0.55 + 1.10 * s.lever, 1.05, 0.0).unit() * 1.15;
        rod(p, foot + V3::UP * 0.1, 0.05, tip, 0.035, Look::Iron, skins);
        rod(p, tip + (tip - foot).unit() * 0.16, 0.05, tip - (tip - foot).unit() * 0.10, 0.05, Look::Petal, skins);
        rod(p, foot + V3::UP * 0.26, 0.10, foot, 0.24, Look::Iron, skins);
    }
}

/// Foot of the lever that lets the pendulum go.
pub const LEVER: V3 = v3(-2.75, 0.0, 3.3);
