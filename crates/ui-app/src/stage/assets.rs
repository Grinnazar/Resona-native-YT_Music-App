//! Embedded artwork for the metal stage plus the off-thread decoder.

use std::collections::HashMap;

use super::rig::{self, Skeleton, V2, v2};

pub const RIGS_JSON: &str = include_str!("../../../../assets/stage/metal/rigs.json");
pub const RIGS_BIN: &[u8] = include_bytes!("../../../../assets/stage/metal/rigs.bin");
const PLATE: &[u8] = include_bytes!("../../../../assets/stage/metal/plate.webp");
const ATLAS: &[u8] = include_bytes!("../../../../assets/stage/metal/atlas.webp");
const MAPS: &[u8] = include_bytes!("../../../../assets/stage/metal/maps.png");
const GLOW: &[u8] = include_bytes!("../../../../assets/stage/metal/glow.png");
const FLOW: &[u8] = include_bytes!("../../../../assets/stage/metal/flow.png");

pub const NOISE_SIZE: usize = 256;

/// RGBA8 pixels ready for `glTexImage2D`.
pub struct Pixels {
    pub width: i32,
    pub height: i32,
    pub rgba: Vec<u8>,
}

/// Everything the GPU needs. Dropped right after upload, so it costs no RAM while playing.
pub struct DecodedArt {
    /// Clean background painting: no people, no UI.
    pub plate: Pixels,
    /// All character parts, premultiplied alpha.
    pub atlas: Pixels,
    /// R lava lake, G main vein, B small veins (distance field: 0.5 is the edge,
    /// the full range spans 24 canvas pixels), A island cracks.
    pub maps: Pixels,
    /// Blurred versions for light spill: R main vein, G small veins, B volcano body, A lava lake.
    pub glow: Pixels,
    /// Stream coordinates on the volcano: width, height, interleaved (distance from the crater
    /// along the nearest vein, signed distance across the main vein), both `0.0..=1.0`.
    pub flow: (i32, i32, Vec<f32>),
    pub noise: Pixels,
    /// Points on the lava lake where bubbles and spurts may appear.
    pub lava_spots: Vec<V2>,
}

pub fn skeletons() -> Result<HashMap<String, Skeleton>, String> {
    rig::parse_skeletons(RIGS_JSON)
}

fn decode(name: &str, bytes: &[u8]) -> Result<Pixels, String> {
    let img = image::load_from_memory(bytes).map_err(|e| format!("{name}: {e}"))?.into_rgba8();
    let (w, h) = img.dimensions();
    Ok(Pixels { width: w as i32, height: h as i32, rgba: img.into_raw() })
}

pub fn decode_art() -> Result<DecodedArt, String> {
    let mut atlas = decode("atlas", ATLAS)?;
    for px in atlas.rgba.as_chunks_mut::<4>().0 {
        let a = u32::from(px[3]);
        for c in &mut px[..3] {
            *c = ((u32::from(*c) * a + 127) / 255) as u8;
        }
    }
    let flow = image::load_from_memory(FLOW).map_err(|e| format!("flow: {e}"))?.into_luma16();
    let (fw, fh) = flow.dimensions();
    // The file stacks both channels on top of each other; the GPU wants them interleaved.
    let (along, across) = flow.as_raw().split_at((fw * fh / 2) as usize);
    let unit = |v: &u16| f32::from(*v) / 65535.0;
    let flow_px = along.iter().zip(across).flat_map(|(a, b)| [unit(a), unit(b)]).collect();
    let maps = decode("maps", MAPS)?;
    let mut lava_spots = Vec::new();
    for y in (0..maps.height).step_by(12) {
        for x in (0..maps.width).step_by(12) {
            let lava = maps.rgba[((y * maps.width + x) * 4) as usize];
            // Rows are closer together in the distance, so thin them out there.
            let far = y < 580 && (x / 12 + y / 12) % 3 != 0;
            if lava > 230 && !far {
                lava_spots.push(v2(x as f32 * 2.0, y as f32 * 2.0));
            }
        }
    }
    Ok(DecodedArt {
        lava_spots,
        plate: decode("plate", PLATE)?,
        atlas,
        maps,
        glow: decode("glow", GLOW)?,
        flow: (fw as i32, fh as i32 / 2, flow_px),
        noise: make_noise(),
    })
}

/// Seamlessly tiling noise: R soft clouds, G billowy smoke, B fine grain, A ridged filaments.
/// One lookup replaces four octaves of hash noise in the shaders.
fn make_noise() -> Pixels {
    let n = NOISE_SIZE;
    let grid = |period: usize, seed: u32| -> Vec<f32> {
        (0..period * period)
            .map(|i| super::director::hash01(seed.wrapping_mul(7919).wrapping_add(i as u32)))
            .collect()
    };
    // Periodic value noise with a quintic fade.
    let sample = |g: &[f32], period: usize, x: usize, y: usize| -> f32 {
        let fx = x as f32 * period as f32 / n as f32;
        let fy = y as f32 * period as f32 / n as f32;
        let (ix, iy) = (fx as usize, fy as usize);
        let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let (u, v) = (fade(fx.fract()), fade(fy.fract()));
        let at = |i: usize, j: usize| g[(j % period) * period + i % period];
        let top = at(ix, iy) + (at(ix + 1, iy) - at(ix, iy)) * u;
        let bot = at(ix, iy + 1) + (at(ix + 1, iy + 1) - at(ix, iy + 1)) * u;
        top + (bot - top) * v
    };
    let mut planes: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0; n * n]);
    for (ch, plane) in planes.iter_mut().enumerate() {
        let base = [4usize, 5, 16, 6][ch];
        for oct in 0..5usize {
            let period = base << oct;
            if period > n / 2 {
                break;
            }
            let g = grid(period, (ch * 16 + oct + 1) as u32);
            let amp = [0.5f32, 0.55, 0.62, 0.5][ch].powi(oct as i32);
            for y in 0..n {
                for x in 0..n {
                    let v = sample(&g, period, x, y);
                    plane[y * n + x] += amp
                        * match ch {
                            1 => (2.0 * v - 1.0).abs(),
                            3 => 1.0 - (2.0 * v - 1.0).abs(),
                            _ => v,
                        };
                }
            }
        }
        let (lo, hi) = plane.iter().fold((f32::MAX, f32::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        plane.iter_mut().for_each(|v| *v = (*v - lo) / (hi - lo).max(1e-6));
    }
    let rgba = (0..n * n)
        .flat_map(|i| std::array::from_fn::<u8, 4, _>(|c| (planes[c][i] * 255.0 + 0.5) as u8))
        .collect();
    Pixels { width: n as i32, height: n as i32, rgba }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn art_decodes_with_matching_sizes() {
        let art = decode_art().unwrap();
        assert!(art.lava_spots.len() > 300);
        assert_eq!((art.plate.width, art.plate.height), (2560, 1600));
        for p in [&art.plate, &art.atlas, &art.maps, &art.glow, &art.noise] {
            assert_eq!(p.rgba.len(), (p.width * p.height * 4) as usize);
        }
        // Premultiplied: colour never exceeds alpha.
        assert!(art.atlas.rgba.as_chunks::<4>().0.iter().all(|p| p[..3].iter().all(|&c| c <= p[3])));
    }
}
