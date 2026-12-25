//! Procedural world baked once on a background thread: eroded volcanic terrain, lava channels traced
//! down the real drainage of that terrain, and the tiling noise volumes used by every shader.

use super::geom::{RigidMesh, Vert, pack_color};
use super::math::*;

/// Terrain covers `x in [-EXTENT/2, EXTENT/2]`, `z in [0, EXTENT]` (metres).
pub const EXTENT: f32 = 8000.0;
pub const CRATER_X: f32 = 1130.0;
pub const CRATER_Z: f32 = 2320.0;
/// Side length (metres) of the high-resolution lava map centred on the main volcano.
pub const LAVA_EXTENT: f32 = 2900.0;
pub const LAVA_Z0: f32 = CRATER_Z - 1900.0;
pub const LAVA_X0: f32 = CRATER_X - LAVA_EXTENT * 0.5;

pub const CAM_Y: f32 = 8.0;
pub const NOISE3_N: usize = 64;
pub const NOISE2_N: usize = 512;

/// Static data uploaded to the GPU once.
pub struct WorldData {
    pub size: usize,
    /// RGBA8: normal.x, normal.z, ambient occlusion, soft drainage mask.
    pub normal_ao: Vec<u8>,
    pub lava_size: usize,
    /// RGBA8: channel strength, travel distance from the crater, flow direction x / z.
    pub lava: Vec<u8>,
    pub terrain_verts: Vec<[f32; 3]>,
    pub terrain_idx: Vec<u32>,
    pub plateau: RigidMesh,
    pub lake_verts: Vec<[f32; 3]>,
    pub lake_idx: Vec<u32>,
    pub crater: V3,
    /// RGBA8 512²: fbm, Worley F1, Worley edge distance, cell id.
    pub noise2: Vec<u8>,
    /// RGBA8 64³: Perlin-Worley shape, Worley erosion, Perlin fbm, high Worley.
    pub noise3: Vec<u8>,
}

struct Field {
    n: usize,
    cell: f32,
    h: Vec<f32>,
}

impl Field {
    #[inline]
    fn at(&self, x: i32, z: i32) -> f32 {
        let m = self.n as i32 - 1;
        self.h[z.clamp(0, m) as usize * self.n + x.clamp(0, m) as usize]
    }
    /// Bilinear height at grid coordinates.
    fn sample(&self, gx: f32, gz: f32) -> f32 {
        let (x0, z0) = (gx.floor(), gz.floor());
        let (fx, fz) = (gx - x0, gz - z0);
        let (x0, z0) = (x0 as i32, z0 as i32);
        lerp(
            lerp(self.at(x0, z0), self.at(x0 + 1, z0), fx),
            lerp(self.at(x0, z0 + 1), self.at(x0 + 1, z0 + 1), fx),
            fz,
        )
    }
    fn world(&self, x: f32, z: f32) -> f32 {
        self.sample((x + EXTENT * 0.5) / self.cell, z / self.cell)
    }
}

fn ridged(p: V3, octaves: u32) -> f32 {
    let (mut v, mut a, mut q, mut prev) = (0.0, 0.5, p, 1.0);
    for _ in 0..octaves {
        let n = 1.0 - (perlin3(q, 0) * 1.35).abs();
        let n = n * n;
        v += a * n * prev;
        prev = n;
        q = q * 2.07 + v3(5.3, 1.7, 11.9);
        a *= 0.52;
    }
    v
}

/// Height before erosion.
fn raw_height(x: f32, z: f32) -> f32 {
    let p = v3(x, 0.0, z);
    let warp = v3(
        fbm3(p * 0.0011 + v3(3.1, 0.0, 7.7), 3),
        0.0,
        fbm3(p * 0.0011 + v3(19.4, 5.0, 2.2), 3),
    ) * 420.0;
    let q = p + warp;

    // Lava lake basin.
    let e =
        ((x / 980.0).powi(2) + ((z - 520.0) / 900.0).powi(2)).sqrt() + fbm3(p * 0.0042, 4) * 0.34;
    let shore = smooth(0.92, 1.75, e);

    let r = ridged(q * 0.00050, 6);
    let far = smooth(3000.0, 6400.0, z);
    let side = smooth(700.0, 2600.0, x.abs());
    let mut h = -34.0 + shore * (52.0 + fbm3(q * 0.002, 5) * 90.0);
    h += shore * r * (150.0 + 380.0 * side * (1.0 - far * 0.3) + 1150.0 * far);

    // Main stratovolcano: concave flanks, radial gullies, breached crater.
    let (dx, dz) = (x - CRATER_X, z - CRATER_Z);
    let ang = dx.atan2(-dz);
    let d =
        (dx * dx + dz * dz).sqrt() * (1.0 + 0.09 * perlin3(v3(ang.cos(), ang.sin(), 0.3) * 1.7, 0));
    let gully = (perlin3(v3(ang.cos() * 5.5, ang.sin() * 5.5, d * 0.0016), 0).abs() - 0.22)
        * smooth(60.0, 420.0, d)
        * smooth(1700.0, 700.0, d);
    let cone = 940.0 * (-d / 690.0).exp() * smooth(2300.0, 900.0, d) + gully * 190.0;
    let rim_r = 92.0 + 14.0 * perlin3(v3(ang.cos() * 2.0, ang.sin() * 2.0, 4.4), 0);
    let bowl = smooth(rim_r, rim_r * 0.35, d) * 120.0;
    let breach =
        (-(ang * ang) / 0.10).exp() * smooth(20.0, 60.0, d) * smooth(210.0, 90.0, d) * 46.0;
    // The footing must sink away from the mountain, or it would cover the lake basin.
    let volcano = cone - bowl - breach + lerp(-90.0, 10.0, smooth(2100.0, 1150.0, d));
    h = h.max(volcano) + (h.min(volcano) * 0.12).max(0.0) * smooth(0.0, 60.0, volcano);

    // Secondary horned peak on the opposite flank.
    let (px, pz) = (x + 1750.0, z - 3900.0);
    let pd = (px * px * 1.25 + pz * pz).sqrt();
    let horn =
        1050.0 * (-pd / 560.0).exp() + ridged(q * 0.0016, 5) * 260.0 * smooth(1500.0, 200.0, pd);
    let near = smooth(2200.0, 900.0, pd);
    h.max(horn * near - 90.0 * (1.0 - near))
}

/// Droplet hydraulic erosion: carves the drainage network that later guides the lava.
fn erode(f: &mut Field, droplets: usize, rng: &mut Rng) {
    let n = f.n;
    let inv = 1.0 / f.cell;
    for h in &mut f.h {
        *h *= inv;
    }
    // Radius-2 cone brush.
    let mut brush: Vec<(i32, i32, f32)> = Vec::new();
    for dz in -2i32..=2 {
        for dx in -2i32..=2 {
            let w = 2.5 - ((dx * dx + dz * dz) as f32).sqrt();
            if w > 0.0 {
                brush.push((dx, dz, w));
            }
        }
    }
    let total: f32 = brush.iter().map(|b| b.2).sum();
    brush.iter_mut().for_each(|b| b.2 /= total);

    let lim = (n - 4) as f32;
    for i in 0..droplets {
        // Half the rain falls on the volcano, where detail is looked at the most.
        let (mut x, mut z) = if i % 2 == 0 {
            let a = rng.r(0.0, std::f32::consts::TAU);
            let r = rng.f().sqrt() * 1500.0;
            (
                (CRATER_X + a.cos() * r + EXTENT * 0.5) * inv,
                (CRATER_Z + a.sin() * r) * inv,
            )
        } else {
            (rng.r(4.0, lim), rng.r(4.0, lim))
        };
        let (mut dx, mut dz) = (0.0f32, 0.0f32);
        let (mut speed, mut water, mut sediment) = (1.0f32, 1.0f32, 0.0f32);
        for _ in 0..44 {
            if x < 4.0 || z < 4.0 || x >= lim || z >= lim {
                break;
            }
            let (xi, zi) = (x as usize, z as usize);
            let (fx, fz) = (x - xi as f32, z - zi as f32);
            let k = zi * n + xi;
            let (a, b, c, d) = (f.h[k], f.h[k + 1], f.h[k + n], f.h[k + n + 1]);
            let gx = (b - a) * (1.0 - fz) + (d - c) * fz;
            let gz = (c - a) * (1.0 - fx) + (d - b) * fx;
            let h0 = lerp(lerp(a, b, fx), lerp(c, d, fx), fz);
            dx = dx * 0.08 - gx * 0.92;
            dz = dz * 0.08 - gz * 0.92;
            let l = (dx * dx + dz * dz).sqrt();
            if l < 1e-6 {
                break;
            }
            dx /= l;
            dz /= l;
            let (nx, nz) = (x + dx, z + dz);
            let h1 = f.sample(nx, nz);
            let dh = h1 - h0;
            let cap = (-dh).max(0.012) * speed * water * 4.2;
            if dh > 0.0 || sediment > cap {
                let amt = if dh > 0.0 {
                    dh.min(sediment)
                } else {
                    (sediment - cap) * 0.28
                };
                sediment -= amt;
                f.h[k] += amt * (1.0 - fx) * (1.0 - fz);
                f.h[k + 1] += amt * fx * (1.0 - fz);
                f.h[k + n] += amt * (1.0 - fx) * fz;
                f.h[k + n + 1] += amt * fx * fz;
            } else {
                let amt = ((cap - sediment) * 0.32).min(-dh);
                for &(bx, bz, w) in &brush {
                    f.h[(zi as i32 + bz) as usize * n + (xi as i32 + bx) as usize] -= amt * w;
                }
                sediment += amt;
            }
            speed = (speed * speed - dh * 4.0).max(0.02).sqrt();
            water *= 0.985;
            x = nx;
            z = nz;
        }
    }
    for h in &mut f.h {
        *h *= f.cell;
    }
}

/// Streams of lava walk downhill from the breached rim; strength, travel distance and direction are
/// splatted into a map so the shader can grow the network outward as the song gets louder.
fn trace_lava(f: &Field, size: usize, rng: &mut Rng) -> Vec<u8> {
    let cell = LAVA_EXTENT / size as f32;
    let mut strength = vec![0.0f32; size * size];
    let mut arrival = vec![1.0e9f32; size * size];
    let mut dirs = vec![(0.0f32, 0.0f32); size * size];
    let streams = 340;
    let max_travel = 2300.0f32;
    for s in 0..streams {
        // A few trunks spill through the breach; the rest bleed out all over the facing flank.
        let main = s % 24 == 0;
        let spread = rng.s();
        let (ang, r) = if main {
            (spread * 0.5, 84.0)
        } else {
            (spread * 2.1, 84.0 + rng.f() * rng.f() * 760.0)
        };
        let (mut x, mut z) = (CRATER_X + ang.sin() * r, CRATER_Z - ang.cos() * r);
        let (mut vx, mut vz) = (ang.sin(), -ang.cos());
        let mut travel = r - 84.0;
        let limit = if main {
            max_travel
        } else {
            travel + max_travel * rng.r(0.10, 0.45)
        };
        let start = travel;
        let base_w = if main {
            rng.r(6.0, 9.5)
        } else {
            rng.r(2.6, 4.6)
        };
        let wob = rng.r(0.0, 100.0);
        while travel < limit {
            let e = 9.0;
            let gx = f.world(x + e, z) - f.world(x - e, z);
            let gz = f.world(x, z + e) - f.world(x, z - e);
            let g = (gx * gx + gz * gz).sqrt().max(1e-3);
            let jit = perlin3(v3(x * 0.012, z * 0.012, wob), 0) * 1.5;
            vx = vx * 0.80 + (-gx / g - vz * jit * 0.4) * 0.20;
            vz = vz * 0.80 + (-gz / g + vx * jit * 0.4) * 0.20;
            let l = (vx * vx + vz * vz).sqrt().max(1e-3);
            let (ux, uz) = (vx / l, vz / l);
            x += ux * cell;
            z += uz * cell;
            travel += cell;
            if f.world(x, z) < -4.0 {
                break;
            }
            let (mx, mz) = ((x - LAVA_X0) / cell, (z - LAVA_Z0) / cell);
            if mx < 4.0 || mz < 4.0 || mx > size as f32 - 5.0 || mz > size as f32 - 5.0 {
                break;
            }
            let fade = 1.0 - ((travel - start) / (limit - start)).powi(3);
            let w = base_w * (0.65 + 0.35 * fade) / cell;
            let ri = (w * 2.4).ceil() as i32;
            for oz in -ri..=ri {
                for ox in -ri..=ri {
                    let (cx, cz) = (mx as i32 + ox, mz as i32 + oz);
                    if cx < 0 || cz < 0 || cx >= size as i32 || cz >= size as i32 {
                        continue;
                    }
                    let (ddx, ddz) = (cx as f32 + 0.5 - mx, cz as f32 + 0.5 - mz);
                    let g = (-(ddx * ddx + ddz * ddz) / (w * w)).exp();
                    let k = cz as usize * size + cx as usize;
                    strength[k] = strength[k].max(g * fade * if main { 1.0 } else { 0.72 });
                    if g > 0.02 {
                        arrival[k] = arrival[k].min(travel);
                        dirs[k].0 += ux * g;
                        dirs[k].1 += uz * g;
                    }
                }
            }
        }
    }
    let mut out = vec![0u8; size * size * 4];
    for k in 0..size * size {
        let (dx, dz) = dirs[k];
        let l = (dx * dx + dz * dz).sqrt().max(1e-4);
        out[k * 4] = (sat(strength[k]) * 255.0) as u8;
        out[k * 4 + 1] = (sat(arrival[k] / max_travel) * 255.0) as u8;
        out[k * 4 + 2] = ((dx / l * 0.5 + 0.5) * 255.0) as u8;
        out[k * 4 + 3] = ((dz / l * 0.5 + 0.5) * 255.0) as u8;
    }
    out
}

fn box_blur(src: &[f32], n: usize, r: usize) -> Vec<f32> {
    let mut tmp = vec![0.0f32; n * n];
    let mut out = vec![0.0f32; n * n];
    let w = 1.0 / (2 * r + 1) as f32;
    for z in 0..n {
        let row = &src[z * n..(z + 1) * n];
        let mut acc: f32 = (0..=2 * r)
            .map(|i| row[i.saturating_sub(r).min(n - 1)])
            .sum();
        for x in 0..n {
            tmp[z * n + x] = acc * w;
            acc += row[(x + r + 1).min(n - 1)] - row[x.saturating_sub(r)];
        }
    }
    for x in 0..n {
        let at = |i: usize| tmp[i.min(n - 1) * n + x];
        let mut acc: f32 = (0..=2 * r).map(|i| at(i.saturating_sub(r))).sum();
        for z in 0..n {
            out[z * n + x] = acc * w;
            acc += at(z + r + 1) - at(z.saturating_sub(r));
        }
    }
    out
}

/// Walkable height of the basalt plateau in front of the lava lake (also used by the crowd).
pub fn plateau_height(x: f32, z: f32) -> f32 {
    let p = v3(x * 0.11, 0.0, z * 0.11);
    let edge = 38.0 + fbm3(v3(x * 0.055, 2.0, 0.7), 4) * 13.0;
    let bumps = fbm3(p, 4) * 0.62 + (ridged(p * 0.55 + v3(4.0, 0.0, 1.0), 3) - 0.3) * 0.5;
    let flat = 3.9 + bumps * 0.8;
    let side = smooth(24.0, 64.0, x.abs()) * 2.6;
    let drop = smooth(edge - 2.5, edge + 3.5, z);
    lerp(flat + side, -2.5, drop)
}

fn grid_indices(cols: usize, rows: usize) -> Vec<u32> {
    let mut idx = Vec::with_capacity((cols - 1) * (rows - 1) * 6);
    for r in 0..rows - 1 {
        for c in 0..cols - 1 {
            let a = (r * cols + c) as u32;
            let (b, d, e) = (a + 1, a + cols as u32, a + cols as u32 + 1);
            idx.extend_from_slice(&[a, d, b, b, d, e]);
        }
    }
    idx
}

/// Perspective fan: columns are view rays, rows get exponentially further apart.
fn fan(
    cols: usize,
    rows: usize,
    z0: f32,
    z1: f32,
    slope: f32,
    h: impl Fn(f32, f32) -> f32,
) -> (Vec<[f32; 3]>, Vec<u32>) {
    let mut v = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        let z = z0 * (z1 / z0).powf(r as f32 / (rows - 1) as f32);
        for c in 0..cols {
            let x = (c as f32 / (cols - 1) as f32 * 2.0 - 1.0) * slope * z;
            v.push([x, h(x, z), z]);
        }
    }
    (v, grid_indices(cols, rows))
}

fn build_noise2() -> Vec<u8> {
    let n = NOISE2_N;
    let mut out = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let p = v3(x as f32 / n as f32, y as f32 / n as f32, 0.0);
            let (mut f, mut a, mut per) = (0.0, 0.5, 6);
            for o in 0..6 {
                f += a * perlin3(
                    v3(p.x * per as f32, p.y * per as f32, 0.5 + o as f32 * 7.0),
                    per,
                );
                a *= 0.55;
                per *= 2;
            }
            let warp = perlin3(v3(p.x * 16.0, p.y * 16.0, 3.5), 16) * 0.35;
            let (f1, f2, id) = worley3(v3(p.x * 16.0 + warp, p.y * 16.0 - warp, 0.5), 16);
            let k = (y * n + x) * 4;
            out[k] = (sat(f * 0.95 + 0.5) * 255.0) as u8;
            out[k + 1] = (sat(f1 * 0.9) * 255.0) as u8;
            out[k + 2] = (sat((f2 - f1) * 1.6) * 255.0) as u8;
            out[k + 3] = (id * 255.0) as u8;
        }
    }
    out
}

fn build_noise3(threads: usize) -> Vec<u8> {
    let n = NOISE3_N;
    let mut out = vec![0u8; n * n * n * 4];
    let slab = n.div_ceil(threads);
    std::thread::scope(|s| {
        for (t, chunk) in out.chunks_mut(slab * n * n * 4).enumerate() {
            s.spawn(move || {
                for (i, px) in chunk.chunks_exact_mut(4).enumerate() {
                    let (x, y, z) = (i % n, (i / n) % n, i / (n * n) + t * slab);
                    let p = v3(x as f32, y as f32, z as f32) * (1.0 / n as f32);
                    let mut per = 0.0;
                    let (mut a, mut f) = (0.5, 4);
                    for _ in 0..4 {
                        per += a * perlin3(p * f as f32 + v3(0.5, 0.5, 0.5), f);
                        a *= 0.5;
                        f *= 2;
                    }
                    let per = per * 0.9 + 0.5;
                    let w = |f: i32| 1.0 - worley3(p * f as f32, f).0.min(1.0);
                    let (w4, w8, w16) = (w(4), w(8), w(16));
                    let low = w4 * 0.625 + w8 * 0.25 + w16 * 0.125;
                    let high = w8 * 0.55 + w16 * 0.45;
                    // Perlin remapped by Worley gives billowing cauliflower shapes.
                    let shape = (per - (low - 1.0)) / (1.0 - (low - 1.0));
                    px[0] = (sat((shape - 0.35) * 1.5) * 255.0) as u8;
                    px[1] = (sat(high) * 255.0) as u8;
                    px[2] = (sat(per) * 255.0) as u8;
                    px[3] = (sat(w16) * 255.0) as u8;
                }
            });
        }
    });
    out
}

/// Builds every static world asset. Runs for roughly a second on worker threads.
pub fn build(threads: usize, detail: f32) -> WorldData {
    let n = ((1024.0 * detail) as usize).max(64);
    let cell = EXTENT / (n - 1) as f32;
    let mut f = Field {
        n,
        cell,
        h: vec![0.0; n * n],
    };
    let band = n.div_ceil(threads);
    std::thread::scope(|s| {
        for (t, chunk) in f.h.chunks_mut(band * n).enumerate() {
            s.spawn(move || {
                for (i, h) in chunk.iter_mut().enumerate() {
                    let (x, z) = (i % n, i / n + t * band);
                    *h = raw_height(x as f32 * cell - EXTENT * 0.5, z as f32 * cell);
                }
            });
        }
    });
    let mut rng = Rng::new(77);
    erode(&mut f, (210_000.0 * detail * detail) as usize, &mut rng);

    let (lava_size, mut lava, noise2, noise3) = (
        ((1024.0 * detail) as usize).max(64),
        Vec::new(),
        &mut Vec::new(),
        &mut Vec::new(),
    );
    let mut blur_small = Vec::new();
    let mut blur_large = Vec::new();
    {
        let (fr, lava_ref) = (&f, &mut lava);
        let (bs, bl) = (&mut blur_small, &mut blur_large);
        std::thread::scope(|s| {
            s.spawn(move || *lava_ref = trace_lava(fr, lava_size, &mut Rng::new(5)));
            s.spawn(move || {
                *bs = box_blur(&fr.h, n, 3);
                *bl = box_blur(&fr.h, n, 14.min(n / 8));
            });
            s.spawn(|| *noise2 = build_noise2());
            *noise3 = build_noise3(threads);
        });
    }

    let mut normal_ao = vec![0u8; n * n * 4];
    for z in 0..n {
        for x in 0..n {
            let (xi, zi) = (x as i32, z as i32);
            let nx = f.at(xi - 1, zi) - f.at(xi + 1, zi);
            let nz = f.at(xi, zi - 1) - f.at(xi, zi + 1);
            let nr = v3(nx, 2.0 * cell, nz).norm();
            let k = z * n + x;
            let ao = sat(0.78
                + (f.h[k] - blur_small[k]) / (cell * 2.2) * 0.5
                + (f.h[k] - blur_large[k]) / (cell * 14.0) * 0.6);
            let drain = sat((blur_small[k] - f.h[k]) / (cell * 0.8));
            normal_ao[k * 4] = ((nr.x * 0.5 + 0.5) * 255.0) as u8;
            normal_ao[k * 4 + 1] = ((nr.z * 0.5 + 0.5) * 255.0) as u8;
            normal_ao[k * 4 + 2] = (ao * 255.0) as u8;
            normal_ao[k * 4 + 3] = (drain * 255.0) as u8;
        }
    }

    let (terrain_verts, terrain_idx) = fan(
        (460.0 * detail) as usize,
        (340.0 * detail) as usize,
        90.0,
        7900.0,
        1.28,
        |x, z| f.world(x, z),
    );
    let (pv, plateau_idx) = fan(
        (220.0 * detail) as usize,
        (110.0 * detail) as usize,
        9.0,
        66.0,
        1.35,
        plateau_height,
    );
    let rock = pack_color(v3(0.06, 0.055, 0.062), 0.4);
    let plateau = RigidMesh {
        v: pv
            .iter()
            .map(|&p| {
                let e = 0.12;
                let n = v3(
                    plateau_height(p[0] - e, p[2]) - plateau_height(p[0] + e, p[2]),
                    2.0 * e,
                    plateau_height(p[0], p[2] - e) - plateau_height(p[0], p[2] + e),
                );
                Vert {
                    p,
                    n: n.norm().arr(),
                    c: rock,
                }
            })
            .collect(),
        i: plateau_idx,
    };
    let (lake_verts, lake_idx) = fan(
        (150.0 * detail) as usize,
        (150.0 * detail) as usize,
        30.0,
        2200.0,
        1.35,
        |_, _| 0.0,
    );
    let crater = v3(CRATER_X, f.world(CRATER_X, CRATER_Z - 95.0), CRATER_Z);
    WorldData {
        size: n,
        normal_ao,
        lava_size,
        lava,
        terrain_verts,
        terrain_idx,
        plateau,
        lake_verts,
        lake_idx,
        crater,
        noise2: std::mem::take(noise2),
        noise3: std::mem::take(noise3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_detail_world_has_a_volcano_above_a_lake() {
        let w = build(2, 0.12);
        assert!(w.crater.y > 250.0, "crater at {}", w.crater.y);
        assert!(
            w.terrain_verts
                .iter()
                .all(|v| v.iter().all(|c| c.is_finite()))
        );
        assert!(w.lava.chunks_exact(4).any(|t| t[0] > 120));
        let max = w.terrain_idx.iter().max().copied().unwrap_or(0) as usize;
        assert!(max < w.terrain_verts.len());
    }
}
