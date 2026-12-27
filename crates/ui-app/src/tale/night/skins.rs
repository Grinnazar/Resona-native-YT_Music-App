//! All textures, painted by code when the night begins. Small on purpose.

use egui::{vec2, Vec2};

use super::shapes::Tree;
use super::solid::Skin;
use crate::progress_bar::scene::rng::{hash, noise1, smoothstep, Rng};
use crate::tale::canvas::{bayer, dim, ink, mix_ink, shine, Canvas, Grain, Ink};

/// Number of every texture in the book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Stone,
    Knots,
    Brick,
    Roof,
    Bark,
    Twigs,
    Wood,
    Iron,
    Glass,
    Fence,
    Gate,
    Arch,
    Rose,
    Portal,
    Lancet,
    Louvre,
    Soil,
    GraveA,
    GraveB,
    GraveC,
    GraveD,
    // The girl.
    Face,
    FaceBlink,
    FaceSing,
    FaceSmile,
    Hair,
    HairTips,
    Top,
    Coat,
    CoatHem,
    Skirt,
    Socks,
    Boots,
    Skin,
    /// Fingers with black nails; the glove ends in lace.
    Hand,
    Choker,
    // Others.
    CatFur,
    CatFace,
    Bone,
    Skull,
    Ribs,
    Robe,
    RobeHem,
    Void,
    Marble,
    MarbleFace,
    Wing,
    WingDark,
    Silk,
    SilkHem,
    Pipe,
    Floor,
    Carpet,
    Glow,
    Petal,
    Gold,
    Velvet,
    Ember,
    HorseFur,
    Mane,
    Rage,
    Pumpkin,
    Leaf,
    /// Painted sky on the vault of the church.
    Stars,
    /// Keys of the organ.
    Keys,
    /// Smooth blocks of the church's columns and arches.
    Hewn,
    /// The great clock: its glass, the twelve numbers, old brass, the picture on the pendulum.
    Dial,
    Digits,
    Brass,
    Bob,
    /// The same clock from outside.
    Hours,
    /// Walls of the ossuary.
    Bones,
    /// Wing, body and beak of the ravens.
    Quill,
    Plume,
    Horn,
    Count,
}

const NONE: Ink = [0; 4];

fn grey(v: f32, tint: [f32; 3]) -> Ink {
    let q = |i: usize| (v * tint[i] * 255.0).clamp(0.0, 255.0) as u8;
    ink(q(0), q(1), q(2))
}

/// Rough surface: two sizes of noise, tileable by 64.
fn rough(x: i32, y: i32, seed: i32) -> f32 {
    let g = Grain::get();
    0.6 * g.at(x * 4 + seed * 37, y * 4 + seed * 11) + 0.4 * g.at(x * 12 + seed * 5, y * 12 + 90)
}

const STONE: [f32; 3] = [0.86, 0.98, 1.02];

fn stone(x: i32, y: i32, seed: i32) -> Ink {
    let r = rough(x, y, seed);
    let mut v = 0.34 + 0.26 * r;
    if r < 0.30 {
        v *= 0.72;
    }
    let crack = (noise1(x as f32 * 0.16 + seed as f32) * 9.0 + 32.0 - y as f32).abs() < 0.7 && hash(x / 9 + seed) > 0.45;
    if crack {
        v *= 0.55;
    }
    // Moss in patches.
    let moss = Grain::get().at(x * 5 + 400 + seed, y * 5 + 200);
    if moss > 0.66 {
        return grey(v, [0.72, 1.02, 0.72]);
    }
    grey(v, STONE)
}

fn brick(x: i32, y: i32) -> Ink {
    let row = y / 6;
    let shift = if row % 2 == 0 { 0 } else { 7 };
    let (bx, by) = ((x + shift).rem_euclid(14), y % 6);
    let id = (x + shift).div_euclid(14) * 7 + row * 31;
    let r = rough(x, y, 3);
    if bx == 0 || by == 0 {
        return grey(0.20 + 0.08 * r, STONE);
    }
    let v = 0.31 + 0.15 * hash(id) + 0.16 * r + if by == 1 { 0.05 } else { 0.0 } - if by == 5 { 0.04 } else { 0.0 };
    grey(v, if hash(id + 5) > 0.84 { [0.94, 0.90, 0.92] } else { STONE })
}

/// Front of a head stone: frame, a sign on top, lines of an inscription nobody can read any more.
fn grave(kind: i32) -> Skin {
    Skin::new(32, 64, |x, y| {
        if y >= 48 {
            return stone(x, y, kind);
        }
        let base = stone(x, y + kind * 13, kind + 7);
        let line = |on: bool, k: f32| if on { Some(dim(base, k)) } else { None };
        let (u, v) = (x as f32 - 15.5, y as f32);
        let sign = match kind {
            0 => (u.abs() < 1.6 && (8.0..20.0).contains(&v)) || (u.abs() < 4.6 && (11.0..14.0).contains(&v)),
            1 => {
                // Skull.
                let head = u * u / 26.0 + (v - 14.0).powi(2) / 24.0 < 1.0;
                let hole = ((u.abs() - 2.4).powi(2) + (v - 14.5).powi(2) < 2.4) || (u.abs() < 0.9 && (17.0..19.0).contains(&v));
                (head || (u.abs() < 3.0 && (18.0..21.0).contains(&v))) && !hole
            }
            2 => {
                // Moon and star.
                let a = (u + 1.5).powi(2) + (v - 14.0).powi(2) < 26.0;
                let b = (u - 1.4).powi(2) + (v - 13.0).powi(2) < 19.0;
                (a && !b) || (u - 3.2).abs() + (v - 13.0).abs() < 1.8
            }
            _ => (u * u + (v - 14.0).powi(2)).sqrt() < 5.5 && ((v - 14.0).atan2(u) * 4.0).cos() > -0.1,
        };
        let row = (y - 25) / 4;
        let text = y > 24 && (y - 25) % 4 < 2 && row < 5 && u.abs() < 10.0 - 3.0 * hash(row * 7 + kind * 3) && hash(x / 2 + row * 17 + kind * 41) > 0.30;
        let frame = u.abs() > 12.5 && u.abs() < 14.0 && y > 6;
        line(sign, 0.50).or_else(|| line(text, 0.62)).or_else(|| line(frame, 0.74)).unwrap_or_else(|| if y < 2 { dim(base, 1.25) } else { base })
    })
}

fn bars(w: i32, h: i32, step: i32, top: i32, rails: &[i32], fancy: bool) -> Skin {
    let col = |x: i32, y: i32| grey(0.13 + 0.10 * rough(x, y, 9) + if x % step == 0 { 0.05 } else { 0.0 }, [0.82, 1.0, 1.1]);
    Skin::new(w, h, |x, y| {
        let k = x % step;
        let tall = top + if fancy { ((x / step) % 2) * 4 } else { 0 };
        let bar = k < 2 && y > tall;
        // Spear heads.
        let d = tall - y;
        let head = (0..6).contains(&d) && (k as f32 - 0.5).abs() < [1.0, 2.4, 2.4, 1.6, 1.0, 0.6][d as usize];
        let rail = rails.iter().any(|r| (y - r).abs() < 2 && y - r != 1);
        if bar || head || rail { col(x, y) } else { NONE }
    })
}

/// Window of coloured glass between lead and stone.
fn rose() -> Skin {
    let hues = [shine(255, 122, 176), shine(255, 178, 120), shine(150, 226, 232), shine(196, 130, 240), shine(255, 226, 150)];
    Skin::new(64, 64, |x, y| {
        let (u, v) = ((x as f32 - 31.5) / 31.5, (y as f32 - 31.5) / 31.5);
        let r = (u * u + v * v).sqrt();
        let a = v.atan2(u);
        if r > 1.0 {
            return NONE;
        }
        let frame = grey(0.26 + 0.16 * rough(x, y, 5), STONE);
        if r > 0.90 {
            return if (a * 10.0).sin() > -0.4 { frame } else { dim(frame, 0.6) };
        }
        let petal = (a / std::f32::consts::TAU * 12.0 + 12.0).fract();
        let id = (a / std::f32::consts::TAU * 12.0 + 12.0).floor() as i32 % 12;
        if r > 0.42 {
            // Twelve petals with a round window at their end.
            let edge = (petal - 0.5).abs() * 2.0;
            let (cx, cy) = ((petal - 0.5) * r * std::f32::consts::TAU / 12.0, r - 0.76);
            let eye = (cx * cx + cy * cy).sqrt();
            if eye < 0.085 {
                return hues[(id as usize + 2) % 5];
            }
            if eye < 0.115 || edge > 0.86 - 0.10 * r || r < 0.46 {
                return dim(frame, 0.8);
            }
            return if r > 0.66 { dim(hues[(id as usize * 2) % 5], 0.72) } else { hues[(id as usize) % 5] };
        }
        let inner = ((a / std::f32::consts::TAU * 6.0 + 6.25).fract() - 0.5).abs();
        if r < 0.13 {
            return shine(255, 244, 214);
        }
        if inner > 0.44 || r < 0.17 || r > 0.38 {
            return dim(frame, 0.75);
        }
        hues[(((a / std::f32::consts::TAU * 6.0 + 6.25).floor() as i32 % 6) as usize + 1) % 5]
    })
}

/// Inside of a pointed arch, -1..1 across, 0 at the top to 1 at the bottom.
fn pointed(u: f32, v: f32, spring: f32) -> bool {
    if v > spring {
        return u.abs() < 1.0;
    }
    let k = (spring - v) / spring;
    // Two circles that meet in the tip.
    u.abs() < 1.0 - 1.0 * k.powf(2.1)
}

fn lancet() -> Skin {
    Skin::new(32, 64, |x, y| {
        let (u, v) = ((x as f32 - 15.5) / 15.5, y as f32 / 63.0);
        if !pointed(u, v, 0.34) {
            return NONE;
        }
        let frame = grey(0.24 + 0.16 * rough(x, y, 5), STONE);
        if !pointed(u * 1.22, (v - 0.045) * 1.03, 0.34) || v > 0.95 {
            return frame;
        }
        let lead = x == 15 || x == 16 || (x + y) % 9 == 0 || (x - y).rem_euclid(9) == 0;
        if lead {
            return grey(0.09, STONE);
        }
        let id = (x + y) / 9 * 13 + (x - y).div_euclid(9) * 7;
        match (hash(id) * 5.0) as i32 {
            0 => shine(255, 122, 176),
            1 => shine(206, 92, 150),
            2 => shine(255, 176, 128),
            3 => shine(140, 206, 216),
            _ => shine(238, 150, 196),
        }
    })
}

fn portal() -> Skin {
    Skin::new(64, 128, |x, y| {
        if y >= 96 {
            return NONE;
        }
        let (u, v) = ((x as f32 - 31.5) / 31.5, y as f32 / 95.0);
        if !pointed(u, v, 0.42) {
            return NONE;
        }
        // Three stepped arches, then the doors.
        for i in 0..4 {
            let k = 1.0 + 0.13 * i as f32;
            if !pointed(u * k, (v - 0.03 * i as f32) * 1.02, 0.42) {
                return grey(0.40 - 0.09 * (i % 2) as f32 + 0.12 * rough(x, y, 5) - 0.05 * i as f32, STONE);
            }
        }
        if v < 0.44 {
            // A rose of four leaves above the doors.
            let (dx, dy) = (x as f32 - 31.5, y as f32 - 29.0);
            let r = dx.hypot(dy);
            if r < 1.7 {
                return shine(255, 240, 206);
            }
            let leaf = [(0.0f32, -1.0f32), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)].iter().position(|(a, b)| (dx - 5.0 * a).hypot(dy - 5.0 * b) < 4.8);
            return match leaf {
                Some(i) if (dx.abs() - dy.abs()).abs() > 0.8 && r > 2.8 => {
                    let k = 0.72 + 0.40 * rough(x * 2, y * 2, 4);
                    let [a, b, c] = [[255.0, 120.0, 150.0], [120.0, 220.0, 226.0], [255.0, 196.0, 110.0], [190.0, 130.0, 255.0]][i].map(|v: f32| (v * k).min(255.0) as u8);
                    shine(a, b, c)
                }
                Some(_) => grey(0.07, STONE),
                None if r < 11.0 => grey(0.44 + 0.10 * rough(x, y, 5), STONE),
                None => grey(0.28 + 0.12 * rough(x, y, 5), STONE),
            };
        }
        let plank = x % 5 == 0 || x == 31 || x == 32;
        let band = (y - 56).rem_euclid(18) < 3;
        if band {
            return grey(0.16, STONE);
        }
        grey(if plank { 0.10 } else { 0.20 + 0.08 * rough(x, y * 3, 5) }, [1.1, 0.86, 0.80])
    })
}

// --- the girl -------------------------------------------------------------

const PALE: Ink = ink(226, 220, 222);
const PALE_DARK: Ink = ink(176, 170, 186);
const KOHL: Ink = ink(30, 20, 36);

/// The face from the front, 3 mm to a pixel; it is projected onto the head.
/// `eyes`: 0 open, 1 closed; `mouth`: 0 calm, 1 singing, 2 smiling.
fn face(eyes: i32, mouth: i32) -> Skin {
    Skin::new(64, 64, |x, y| {
        let (u, v) = (x as f32 - 31.5, y as f32);
        let side = u.abs();
        let soft = (bayer(x, y) - 0.5) * 0.14;
        // Cheeks get darker to the sides and below the cheekbones, one side of the nose too.
        let mut shade = 0.030 * (side - 15.0).max(0.0) + 0.045 * (side - 9.0 - (56.0 - v) * 0.55).max(0.0) * f32::from(u8::from(v > 42.0));
        if (0.6..2.2).contains(&u) && (30.0..40.0).contains(&v) {
            shade += 0.30;
        }
        if side < 3.4 && (41.0..43.0).contains(&v) {
            shade += 0.34;
        }
        if side < 4.5 && (54.5..56.5).contains(&v) {
            shade += 0.34;
        }
        if v > 60.0 {
            shade += 0.3;
        }
        if side < 1.0 && (31.0..40.0).contains(&v) {
            shade -= 0.12;
        }
        let mut c = mix_ink(PALE, PALE_DARK, (shade + soft).clamp(0.0, 1.0));
        // A little blush.
        let blush = (side - 15.0).powi(2) / 40.0 + (v - 42.0).powi(2) / 16.0;
        if blush < 1.0 && bayer(x, y) > 0.35 {
            c = mix_ink(c, ink(226, 150, 176), 0.34);
        }
        // Brows, thin and sad.
        let brow = 23.4 - 0.10 * (side - 5.0) + 0.030 * (side - 12.0).powi(2) * f32::from(u8::from(side > 12.0));
        if (5.0..18.0).contains(&side) && (v - brow).abs() < 0.9 {
            c = ink(52, 38, 60);
        }
        // Eyes: smoky make-up drawn out to the side, white, iris, light.
        let (ex, ey) = (side - 10.6, v - 31.0 + 0.10 * (side - 10.6));
        let smoke = ex * ex / (if ex > 0.0 { 92.0 } else { 52.0 }) + (ey + 0.8) * (ey + 0.8) / 27.0;
        if smoke < 1.0 {
            c = if smoke > 0.66 { mix_ink(c, ink(74, 50, 84), 0.85) } else { KOHL };
            let white = ex * ex / 26.0 + (ey - 0.2) * (ey - 0.2) / 6.8;
            if eyes == 0 && white < 1.0 && ey > -1.3 + 0.045 * ex * ex {
                c = ink(236, 238, 242);
                let gaze = ex * ex + ey * ey;
                if gaze < 6.6 {
                    c = if ey > 0.0 { ink(150, 222, 222) } else { ink(96, 164, 176) };
                }
                if gaze < 1.6 {
                    c = ink(12, 8, 18);
                }
                if (u - (10.6f32.copysign(u) - 1.0)).abs() < 0.8 && (-1.4..-0.2).contains(&ey) {
                    c = ink(255, 255, 255);
                }
            } else if eyes == 1 && (ey - 1.4 + ex * ex * 0.035).abs() < 0.7 && ex.abs() < 6.0 {
                c = ink(120, 92, 128);
            }
        } else if smoke < 1.7 {
            c = mix_ink(c, ink(92, 66, 104), 0.55 - 0.7 * (smoke - 1.0));
        }
        // Black tears.
        for (tx, long) in [(6.4, 41.0), (10.4, 47.0), (14.0, 40.0)] {
            if (side - tx - 0.04 * (v - 35.0)).abs() < 0.62 && v > 34.0 && v < long - 3.0 * hash(tx as i32 + i32::from(u > 0.0) * 9) {
                c = mix_ink(c, KOHL, 0.86);
            }
        }
        // Ring in the nose.
        if (43.0..46.0).contains(&v) && ((side * side + (v - 43.4) * (v - 43.4)).sqrt() - 1.9).abs() < 0.62 {
            c = ink(214, 220, 234);
        }
        // Full dark lips.
        let open = if mouth == 1 { 2.6 } else { 0.0 };
        let half = [7.6, 6.0, 9.4][mouth as usize];
        if side < half {
            let q = side / half;
            // Corners go down, or up when she smiles.
            let curve = if mouth == 2 { 2.6 * q * q - 1.0 } else { -1.3 * q * q + 0.4 };
            let lip = v - 49.6 + curve;
            let bow = if side < 1.2 { 0.9 } else { 0.0 };
            let up = (2.9 + 0.3 * open) * (1.0 - q.powi(2)).sqrt() - bow;
            let low = (3.4 + open) * (1.0 - q * q).sqrt();
            if lip > -up && lip < low {
                c = ink(58, 18, 40);
                if lip.abs() < 0.6 + open * (1.0 - q * q) {
                    c = if mouth == 1 { ink(18, 4, 12) } else { ink(22, 6, 16) };
                }
                if (lip - 1.9 - open).abs() < 0.6 && (-3.6..0.6).contains(&u) {
                    c = ink(150, 84, 112);
                }
            }
        }
        c
    })
}

const HAIR: [Ink; 4] = [ink(178, 176, 226), ink(136, 132, 196), ink(94, 88, 154), ink(52, 46, 92)];

fn strands(tips: bool) -> Skin {
    Skin::new(64, 64, |x, y| {
        let s = hash(x / 2 * 7 + 3);
        let fine = noise1(x as f32 * 0.9 + 4.0) * 0.5 + 0.5;
        // Dark roots, light in the middle, streaks all the way down.
        let v = y as f32 / 63.0;
        let mut k = 1.1 + 1.6 * s - 1.1 * fine + if v < 0.20 { 2.6 * (0.20 - v) / 0.20 } else { 0.0 };
        // Shine like a band around the head.
        if (v - 0.34 - 0.04 * noise1(x as f32 * 0.4)).abs() < 0.06 {
            k -= 1.2;
        }
        k += (bayer(x, y) - 0.5) * 0.7;
        if tips {
            // Jagged ends.
            let end = 0.70 + 0.30 * hash(x / 3 * 13 + 1) - 0.10 * ((x % 3) as f32 - 1.0).abs();
            if v > end {
                return NONE;
            }
        }
        let c = HAIR[k.clamp(0.0, 3.0) as usize];
        if v < 0.10 { mix_ink(c, ink(24, 20, 34), 0.75) } else { c }
    })
}

fn cloth(base: Ink, folds: f32, seed: i32, hem: bool) -> Skin {
    Skin::new(64, 64, move |x, y| {
        let f = noise1(x as f32 * folds + seed as f32 + 0.6 * noise1(y as f32 * 0.07 + x as f32 * 0.05)) * 0.5 + 0.5;
        let g = rough(x, y, seed);
        if hem {
            let end = 52.0 + 10.0 * hash(x / 3 * 7 + seed) - 4.0 * ((x % 3) - 1).abs() as f32;
            if y as f32 > end || (y > 40 && hash(x / 2 + y / 3 * 31 + seed) > 0.95) {
                return NONE;
            }
        }
        dim(base, 0.62 + 0.62 * f + 0.25 * (g - 0.5) + (bayer(x, y) - 0.5) * 0.12)
    })
}

/// Three rows of feathers that fan out from an arm: long ones at the back.
fn wing(tint: [f32; 3]) -> Skin {
    let mut c = Canvas::new(64, 64);
    let arm = |t: f32| {
        let (a, b, d) = (vec2(2.0, 20.0), vec2(25.0, 7.0), vec2(45.0, 11.0));
        if t < 0.5 { a + (b - a) * (t * 2.0) } else { b + (d - b) * (t * 2.0 - 1.0) }
    };
    for (row, (long, n, r)) in [(43.0f32, 14, 3.1f32), (27.0, 13, 2.9), (15.0, 12, 2.8)].into_iter().enumerate() {
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let a = 1.72 - 1.42 * t.powf(1.25) + 0.05 * hash(i * 7 + row as i32);
            let l = long * (0.70 + 0.42 * (t * 2.5).sin()) * (0.94 + 0.10 * hash(i * 13 + row as i32 * 5));
            let p = arm(t);
            let light = [0.78, 0.92, 1.06][row] + 0.10 * hash(i * 3 + row as i32 * 11);
            c.limb(p, r, p + vec2(a.cos(), a.sin()) * l, r * 0.62, |k, s| {
                let edge = if s.abs() > 0.62 { 0.52 } else if s.abs() < 0.16 { 0.80 } else { 1.0 };
                grey(light * edge * (1.08 - 0.30 * k), tint)
            });
        }
    }
    for i in 0..12 {
        let (a, b) = (arm(i as f32 / 12.0), arm((i + 1) as f32 / 12.0));
        c.limb(a, 3.4, b, 3.2, |_, s| grey(1.12 - 0.22 * (s + 1.0), tint));
    }
    Skin::from_canvas(&c)
}

fn make(look: Look) -> Skin {
    match look {
        Look::Stone => Skin::new(64, 64, |x, y| stone(x, y, 1)),
        Look::Knots => Skin::new(32, 128, |x, y| {
            let base = stone(x, y, 2);
            // Two bands that wind around each other.
            let w = (y as f32 * 0.20).sin() * 7.0;
            let u = x as f32 - 15.5;
            let over = (y as f32 * 0.20).cos() > 0.0;
            let (a, b) = ((u - w).abs(), (u + w).abs());
            let (first, second) = if over { (a, b) } else { (b, a) };
            if u.abs() > 12.0 && u.abs() < 13.2 {
                dim(base, 0.6)
            } else if first < 1.8 {
                dim(base, 1.32)
            } else if first < 3.0 {
                dim(base, 0.5)
            } else if second < 1.8 {
                dim(base, 1.18)
            } else if second < 3.0 {
                dim(base, 0.55)
            } else {
                dim(base, 0.86)
            }
        }),
        Look::Brick => Skin::new(64, 64, |x, y| {
            // 14 pixels per brick do not fit into 64: use a repeat of 4 with 16.
            brick(x * 14 / 16, y * 60 / 64)
        }),
        Look::Roof => Skin::new(64, 64, |x, y| {
            let row = y / 8;
            let k = (x + (row % 2) * 4) % 8;
            let v = 0.16 + 0.10 * hash((x + (row % 2) * 4) / 8 * 3 + row * 17) + 0.06 * rough(x, y, 4);
            let round = (k as f32 - 3.5).powi(2) / 14.0 > (7 - y % 8) as f32 * 0.5;
            grey(if y % 8 == 7 || round { 0.09 } else if y % 8 == 0 { v + 0.06 } else { v }, [0.80, 0.94, 1.10])
        }),
        Look::Bark => Skin::new(64, 64, |x, y| {
            let g = Grain::get();
            let r = g.at(x * 14, y * 3);
            let v = 0.12 + 0.22 * r + if r < 0.36 { -0.07 } else { 0.0 };
            grey(v, [0.94, 0.96, 1.02])
        }),
        Look::Twigs => {
            let mut c = Canvas::new(32, 32);
            let mut rng = Rng::new(0.37, 9);
            let mut open = vec![(vec2(16.0, 31.0), -1.57f32, 11.0f32, 0)];
            while let Some((p, a, l, d)) = open.pop() {
                let q = p + vec2(a.cos(), a.sin()) * l;
                c.line(p, q, if d == 0 { ink(46, 48, 56) } else { ink(34, 36, 44) });
                if d < 4 {
                    for s in [-1.0f32, 1.0] {
                        open.push((p + (q - p) * rng.range(0.55, 1.0), a + s * rng.range(0.25, 0.75), l * rng.range(0.55, 0.85), d + 1));
                    }
                }
            }
            Skin::from_canvas(&c)
        }
        Look::Wood => Skin::new(64, 64, |x, y| {
            let g = Grain::get();
            let plank = y / 8;
            let v = 0.20 + 0.08 * hash(plank * 3) + 0.12 * g.at(x * 3 + plank * 50, y * 15);
            grey(if y % 8 == 0 { 0.07 } else { v }, [1.12, 0.92, 0.82])
        }),
        Look::Iron => Skin::new(16, 16, |x, y| grey(0.12 + 0.12 * rough(x * 3, y * 3, 2) + if x % 8 < 2 { 0.06 } else { 0.0 }, [0.86, 0.98, 1.08])),
        Look::Glass => Skin::new(32, 16, |x, y| if x % 8 == 0 || y == 0 || y == 15 { ink(26, 26, 32) } else { mix_ink(shine(255, 190, 110), shine(255, 250, 220), 1.0 - ((y as f32 - 9.0) / 7.0).powi(2)) }),
        Look::Fence => bars(64, 64, 8, 9, &[18, 56], true),
        Look::Gate => Skin::new(64, 128, |x, y| {
            let col = grey(0.13 + 0.10 * rough(x, y, 9), [0.82, 1.0, 1.1]);
            // Higher towards the middle.
            let top = 26 - (x as f32 * 0.30 + 5.0 * (x as f32 / 63.0).powi(3)) as i32;
            let bar = x % 9 < 2 && y > top;
            let d = top - y;
            let head = (0..7).contains(&d) && ((x % 9) as f32 - 0.5).abs() < [1.0, 2.6, 2.8, 2.0, 1.4, 1.0, 0.6][d as usize];
            let rail = [34, 78, 122].iter().any(|r| (y - r).abs() < 2);
            let frame = !(2..61).contains(&x) && y > top;
            // Four leaves in a ring between the rails, and curls in the corners.
            let (cx, cy) = ((x - 31) as f32, (y - 56) as f32);
            let r = cx.hypot(cy);
            let leaf = [(6.2f32, 0.0f32), (-6.2, 0.0), (0.0, 6.2), (0.0, -6.2)].iter().map(|c| (cx - c.0).hypot(cy - c.1)).fold(f32::MAX, f32::min);
            let foil = (leaf - 6.6).abs() < 0.9 || cx.abs() + cy.abs() < 2.6 || cx.abs().min(cy.abs()) < 1.0 && r > 12.0;
            let corner = ((cx.abs() - 30.0).hypot(cy.abs() - 21.0) - 10.5).abs() < 0.9;
            let curl = (r - 16.0).abs() < 1.1 || foil && r < 16.0 || corner && r > 16.0;
            if bar && !(38..=74).contains(&y) || head || rail || frame || curl && (36..76).contains(&y) { col } else { NONE }
        }),
        Look::Arch => Skin::new(128, 64, |x, y| {
            let col = grey(0.13 + 0.10 * rough(x, y, 9), [0.82, 1.0, 1.1]);
            let u = (x as f32 - 63.5) / 63.5;
            let bow = 40.0 * (1.0 - u * u) + 2.0;
            let up = 63.0 - y as f32;
            let band = (up - bow).abs() < 1.5 || (up - bow * 0.62).abs() < 1.2;
            let post = x % 11 < 2 && up < bow && up > bow * 0.62;
            // A cross on top of it and thorns along the bow.
            let cross = (x - 63).abs() < 2 && up > 40.0 && up < 62.0 || (x - 63).abs() < 7 && (up - 54.0).abs() < 1.6;
            let thorn = x % 11 < 2 && up >= bow && up < bow + 5.0;
            if band || post || cross || thorn { col } else { NONE }
        }),
        Look::Rose => rose(),
        Look::Portal => portal(),
        Look::Lancet => lancet(),
        Look::Louvre => Skin::new(16, 64, |x, y| {
            let (u, v) = ((x as f32 - 7.5) / 7.5, y as f32 / 47.0);
            if y >= 48 || !pointed(u, v, 0.3) {
                return NONE;
            }
            if u.abs() > 0.78 { grey(0.34, STONE) } else if y % 6 < 3 { grey(0.17, STONE) } else { grey(0.05, STONE) }
        }),
        Look::Soil => Skin::new(64, 64, |x, y| {
            let r = rough(x, y, 6);
            grey(0.13 + 0.16 * r + if hash(x * 3 + y * 71) > 0.93 { 0.14 } else { 0.0 }, [1.10, 0.94, 0.86])
        }),
        Look::GraveA => grave(0),
        Look::GraveB => grave(1),
        Look::GraveC => grave(2),
        Look::GraveD => grave(3),
        Look::Face => face(0, 0),
        Look::FaceBlink => face(1, 0),
        Look::FaceSing => face(0, 1),
        Look::FaceSmile => face(1, 2),
        Look::Hair => strands(false),
        Look::HairTips => strands(true),
        Look::Top => Skin::new(64, 64, |x, y| {
            // Stripes in two pinks, a black cross in front.
            let wave = noise1(y as f32 * 0.22 + (x / 4) as f32 * 0.7) * 1.2;
            let s = (x as f32 + wave).rem_euclid(4.0) < 2.0;
            let c = if s { ink(242, 136, 190) } else { ink(196, 84, 146) };
            let (u, v) = (x as f32 - 31.5, y as f32);
            let pendant = u.abs() < 0.9 && (10.0..22.0).contains(&v) || u.abs() < 3.2 && (13.0..15.0).contains(&v);
            if pendant { ink(210, 216, 228) } else { dim(c, 0.92 + 0.12 * rough(x, y, 3)) }
        }),
        Look::Coat => cloth(ink(46, 42, 60), 0.42, 5, false),
        Look::CoatHem => cloth(ink(46, 42, 60), 0.42, 5, true),
        Look::Skirt => Skin::new(64, 64, |x, y| {
            // Pleats, and lace along the hem.
            let k = x % 8;
            let c = if k < 2 { ink(24, 20, 32) } else if k < 5 { ink(58, 50, 74) } else { ink(40, 34, 54) };
            if y > 54 {
                let hole = ((x % 6) - 3).pow(2) + (y - 58).pow(2) < 5;
                if hole || y > 60 + (x % 6 - 3).abs() % 3 {
                    return NONE;
                }
                return ink(120, 72, 108);
            }
            c
        }),
        Look::Socks => Skin::new(32, 64, |x, y| dim(if (y / 5) % 2 == 0 { ink(228, 110, 168) } else { ink(36, 30, 46) }, 0.8 + 0.3 * hash(x / 2 + y / 5 * 7) + if x > 20 { -0.15 } else { 0.0 })),
        Look::Boots => Skin::new(32, 32, |x, y| {
            if y > 25 {
                return dim(ink(70, 64, 82), 0.7 + 0.4 * f32::from(u8::from(x % 4 < 2)));
            }
            if y % 8 == 3 && (11..21).contains(&x) {
                return ink(196, 200, 214);
            }
            dim(ink(40, 36, 50), 0.8 + 0.5 * rough(x, y, 7))
        }),
        Look::Skin => Skin::new(16, 16, |x, y| mix_ink(PALE, PALE_DARK, 0.4 * rough(x * 4, y * 4, 8))),
        Look::Hand => Skin::new(64, 32, |x, y| {
            // The four fingers lie side by side: the first one in front, the smallest at the back.
            let across = 2.0 * (1.0 - ((x as f32 + 0.5 - 32.0) / 64.0 * std::f32::consts::TAU).cos());
            let (finger, within) = ((across as usize).min(3), across.fract());
            let long = [29, 32, 30, 26][finger];
            if y >= long {
                return NONE;
            }
            let skin = mix_ink(PALE, PALE_DARK, 0.25 + 0.4 * rough(x, y, 8));
            let hem = 7 + i32::from(x % 6 < 3);
            match y {
                _ if y < hem => {
                    if y == 3 || y == 6 || (x + y) % 3 == 0 && y > 1 { mix_ink(ink(24, 20, 32), skin, 0.22) } else { ink(24, 20, 32) }
                }
                _ if y >= long - 4 && (0.22..0.80).contains(&within) => ink(34, 24, 40),
                16.. if finger < 3 && within > 0.86 || finger > 0 && within < 0.12 => ink(104, 84, 116),
                15 | 16 if (0.3..0.7).contains(&within) => PALE_DARK,
                _ => skin,
            }
        }),
        Look::Choker => Skin::new(32, 8, |x, y| if x % 4 == 1 && (2..6).contains(&y) { ink(230, 234, 244) } else { ink(24, 20, 32) }),
        Look::CatFur => Skin::new(32, 32, |x, y| dim(ink(44, 42, 56), 0.62 + 0.75 * rough(x * 2, y * 2, 4))),
        Look::CatFace => Skin::new(64, 32, |x, y| {
            let (u, v) = (x as f32 - 31.5, y as f32);
            let e = (u.abs() - 6.2).powi(2) / 11.0 + (v - 14.0).powi(2) / 9.0;
            if e < 1.0 {
                return if (u.abs() - 6.2).abs() < 0.9 { ink(10, 10, 16) } else { shine(190, 255, 130) };
            }
            if u.abs() < 1.6 && (18.0..20.0).contains(&v) {
                return ink(214, 130, 150);
            }
            if (20.0..23.0).contains(&v) && u.abs() < 5.0 && (v - 20.0 - u.abs() * 0.3).abs() < 0.7 {
                return ink(18, 16, 24);
            }
            dim(ink(44, 42, 56), 0.7 + 0.6 * rough(x * 2, y * 2, 4))
        }),
        Look::Bone => Skin::new(16, 32, |x, y| grey(0.62 + 0.25 * rough(x * 3, y * 3, 5) - if y % 16 == 0 { 0.2 } else { 0.0 }, [1.04, 1.0, 0.88])),
        Look::Skull => Skin::new(64, 64, |x, y| {
            let (u, v) = (x as f32 - 31.5, y as f32);
            let side = u.abs();
            let base = grey(0.70 + 0.20 * rough(x, y, 5) - 0.016 * (side - 14.0).max(0.0), [1.04, 1.0, 0.88]);
            let eye = (side - 11.0).powi(2) / 56.0 + (v - 30.0).powi(2) / 50.0;
            if eye < 1.0 {
                let glow = (side - 11.0).powi(2) + (v - 31.0).powi(2);
                return if glow < 4.0 { shine(190, 255, 240) } else if glow < 9.0 { shine(70, 190, 176) } else { ink(16, 14, 22) };
            }
            if eye < 1.35 {
                return dim(base, 0.62);
            }
            if side < 0.8 + (v - 37.0) * 0.55 && (37.0..43.5).contains(&v) {
                return ink(20, 16, 24);
            }
            // Hollow cheeks and two rows of teeth.
            if (47.0..58.0).contains(&v) {
                let q = side / 15.0;
                if q > 1.0 {
                    return dim(base, 0.55);
                }
                return if (v - 52.5 + 1.6 * q * q).abs() < 0.8 { ink(24, 20, 28) } else if x % 4 == 0 { dim(base, 0.5) } else { dim(base, 1.14) };
            }
            if v > 58.0 { dim(base, 0.82) } else { base }
        }),
        Look::Ribs => Skin::new(64, 64, |x, y| {
            let u = x as f32 - 31.5;
            let curve = y as f32 + 0.012 * u * u;
            let rib = curve.rem_euclid(10.0) < 5.0 && y < 52;
            let mid = u.abs() < 2.4 || u.abs() > 28.5;
            if rib || mid { grey(0.62 + 0.2 * rough(x, y, 5) - if curve.rem_euclid(10.0) > 3.4 { 0.2 } else { 0.0 }, [1.04, 1.0, 0.88]) } else { NONE }
        }),
        Look::Robe => cloth(ink(38, 38, 52), 0.30, 11, false),
        Look::RobeHem => cloth(ink(38, 38, 52), 0.30, 11, true),
        Look::Void => Skin::new(64, 64, |x, y| {
            let (u, v) = (x as f32 - 31.5, y as f32);
            let e = (u.abs() - 11.0).powi(2) / 20.0 + (v - 30.0 + 0.3 * (u.abs() - 11.0)).powi(2) / 9.0;
            if e < 1.0 { shine(120, 236, 255) } else { ink(6, 6, 12) }
        }),
        Look::Marble => Skin::new(64, 64, |x, y| {
            let f = noise1(x as f32 * 0.34 + 0.8 * noise1(y as f32 * 0.09)) * 0.5 + 0.5;
            let vein = (noise1(x as f32 * 0.05 + y as f32 * 0.07) * 3.0).fract().abs() < 0.08;
            grey(0.46 + 0.22 * f + 0.10 * rough(x, y, 3) - if vein { 0.14 } else { 0.0 }, [0.92, 1.0, 1.02])
        }),
        Look::MarbleFace => Skin::new(64, 64, |x, y| {
            let (u, v) = (x as f32 - 31.5, y as f32);
            let side = u.abs();
            let mut k = 0.68 + 0.10 * rough(x, y, 3) - 0.014 * (side - 14.0).max(0.0);
            let (ex, ey) = (side - 10.6, v - 31.0);
            let e = ex * ex / 46.0 + ey * ey / 16.0;
            if e < 1.0 {
                k -= if (ey - 1.0 + ex * ex * 0.03).abs() < 0.9 { 0.36 } else { 0.14 };
            }
            if (0.4..2.4).contains(&u) && (29.0..40.0).contains(&v) || side < 3.4 && (41.0..43.0).contains(&v) {
                k -= 0.18;
            }
            let q = side / 7.0;
            let lip = v - 49.6 - 1.2 * q * q;
            if q < 1.0 && lip.abs() < 2.8 * (1.0 - q * q).sqrt() {
                k -= if lip.abs() < 0.7 { 0.34 } else { 0.12 };
            }
            // Dark tears.
            if (side - 10.6).abs() < 0.8 && (33.0..52.0).contains(&v) {
                k -= 0.22;
            }
            grey(k, [0.92, 1.0, 1.02])
        }),
        Look::Wing => wing([0.66, 0.72, 0.74]),
        Look::WingDark => wing([0.22, 0.18, 0.30]),
        Look::Silk => cloth(ink(206, 198, 220), 0.36, 21, false),
        Look::SilkHem => cloth(ink(206, 198, 220), 0.36, 21, true),
        Look::Pipe => Skin::new(32, 128, |x, y| {
            let u = (x as f32 - 15.5) / 15.5;
            let mouth = (96..108).contains(&y) && u.abs() < 0.62 && (y as f32) > 96.0 + 9.0 * u * u;
            if mouth {
                return ink(14, 12, 20);
            }
            let v = 0.50 + 0.38 * (1.0 - (u + 0.35).powi(2) * 1.4) - 0.2 * u;
            grey(v.max(0.1) * 0.9, [1.06, 0.94, 0.74])
        }),
        Look::Floor => Skin::new(64, 64, |x, y| {
            let odd = (x / 32 + y / 32) % 2 == 0;
            let edge = x % 32 == 0 || y % 32 == 0;
            grey(if edge { 0.10 } else if odd { 0.40 + 0.12 * rough(x, y, 2) } else { 0.17 + 0.08 * rough(x, y, 3) }, STONE)
        }),
        Look::Carpet => Skin::new(64, 64, |x, y| {
            let u = (x as f32 - 31.5).abs();
            if u > 28.0 {
                return ink(206, 158, 96);
            }
            let d = ((x - 32).abs() + ((y % 32) - 16).abs()) % 16;
            if d < 2 { ink(196, 84, 120) } else { dim(ink(132, 34, 66), 0.85 + 0.3 * rough(x, y, 3)) }
        }),
        Look::Glow => Skin::new(8, 8, |_, _| shine(255, 250, 230)),
        Look::Petal => Skin::new(16, 16, |x, y| {
            let (u, v) = (x as f32 - 7.5, y as f32 - 7.5);
            if u * u + v * v > 56.0 { NONE } else { dim(ink(240, 90, 150), 0.7 + 0.5 * (1.0 - (u * u + v * v) / 56.0)) }
        }),
        Look::Gold => Skin::new(16, 16, |x, y| dim(ink(226, 176, 92), 0.66 + 0.5 * rough(x * 4, y * 4, 3) + if y < 2 { 0.3 } else { 0.0 })),
        Look::Velvet => cloth(ink(58, 44, 76), 0.40, 33, false),
        Look::Ember => Skin::new(16, 16, |x, y| {
            let r = rough(x * 4, y * 4, 12);
            if r > 0.55 { shine(255, 196, 110) } else if r > 0.36 { shine(255, 96, 60) } else { ink(60, 16, 20) }
        }),
        Look::HorseFur => Skin::new(64, 64, |x, y| {
            let shine_line = 0.5 + 0.5 * noise1(x as f32 * 0.22 + y as f32 * 0.03);
            dim(ink(48, 44, 60), 0.62 + 0.55 * shine_line * rough(x, y, 9) + 0.25 * rough(x * 2, y * 2, 4))
        }),
        Look::Mane => Skin::new(64, 64, |x, y| {
            let end = 34.0 + 30.0 * hash(x / 2 * 7 + 3);
            if y as f32 > end {
                return NONE;
            }
            dim(ink(58, 50, 74), 0.5 + 0.8 * hash(x * 13) + (bayer(x, y) - 0.5) * 0.2)
        }),
        Look::Rage => Skin::new(8, 8, |_, _| shine(255, 74, 54)),
        // Seen from the front like the faces.
        Look::Pumpkin => Skin::new(64, 64, |x, y| {
            let (u, v) = (x as f32 - 31.5, y as f32);
            let side = u.abs();
            let eye = v > 20.0 && v < 34.0 && (side - 12.0).abs() < (v - 19.0) * 0.52;
            let nose = v > 33.0 && v < 39.0 && side < (v - 32.0) * 0.5;
            let grin = v - 43.0 - 0.018 * -(side * side) * 1.0;
            let teeth = if (x / 5) % 2 == 0 { 3.0 } else { 0.0 };
            let mouth = side < 22.0 && grin > 4.0 - 8.0 * (1.0 - (side / 22.0).powi(2)) * 0.5 + teeth * 0.6 && grin < 9.0 - 0.012 * side * side - teeth * 0.4;
            if eye || nose || mouth {
                return if v > 30.0 { shine(255, 214, 110) } else { shine(255, 176, 70) };
            }
            let rib = 0.72 + 0.28 * (u * 0.42).cos().abs();
            dim(ink(226, 110, 44), rib * (0.80 + 0.26 * rough(x, y, 4)))
        }),
        Look::Leaf => Skin::new(16, 16, |x, y| {
            let (u, v) = (x as f32 - 7.5, y as f32 - 7.5);
            let (a, b) = (u + v, u - v);
            if a * a / 190.0 + b * b / 62.0 > 1.0 {
                return NONE;
            }
            dim(ink(64, 104, 72), if b.abs() < 1.0 { 1.35 } else { 0.72 + 0.34 * hash(x * 3 + y * 17) })
        }),
        Look::Stars => Skin::new(64, 64, |x, y| {
            // A golden star in every cell, moved a little.
            let (cx, cy) = (x.div_euclid(11), y.div_euclid(11));
            let id = cx * 31 + cy * 77;
            let (sx, sy) = (cx * 11 + 3 + (hash(id) * 5.0) as i32, cy * 11 + 3 + (hash(id + 9) * 5.0) as i32);
            let (dx, dy) = ((x - sx).abs(), (y - sy).abs());
            let big = hash(id + 3) > 0.55;
            if dx + dy == 0 || big && dx + dy == 1 {
                return shine(255, 214, 130);
            }
            let r = rough(x, y, 9);
            dim(ink(52, 58, 122), 0.62 + 0.5 * r)
        }),
        Look::Hewn => Skin::new(64, 64, |x, y| {
            let r = rough(x, y, 6);
            let row = y / 16;
            let joint = y % 16 == 0 || (x + row % 2 * 16) % 32 == 0;
            let v = 0.44 + 0.16 * r + 0.05 * hash(row * 7 + (x + row % 2 * 16) / 32);
            grey(if joint { v * 0.66 } else if y % 16 == 1 { v * 1.10 } else { v }, [0.98, 0.94, 1.06])
        }),
        Look::Keys => Skin::new(64, 8, |x, y| {
            if x % 4 == 0 {
                return ink(40, 36, 44);
            }
            let black = y < 5 && matches!((x / 4) % 7, 0 | 1 | 3 | 4 | 5) && x % 4 >= 2;
            if black { ink(28, 24, 36) } else { ink(226, 218, 206) }
        }),
        Look::Dial => dial(),
        Look::Digits => digits(),
        Look::Brass => Skin::new(64, 64, |x, y| {
            let r = rough(x, y, 14);
            let old = Grain::get().at(x * 5 + 130, y * 5 + 610);
            // Green where the damp got to it, a bright scratch here and there.
            let v = 0.36 + 0.30 * r + if hash(x + y / 7 * 31) > 0.95 { 0.14 } else { 0.0 } - if y % 16 == 0 { 0.10 } else { 0.0 };
            grey(v, if old > 0.60 { [0.62, 0.94, 0.80] } else { [1.22, 0.88, 0.50] })
        }),
        Look::Bob => bob(),
        Look::Hours => hours(),
        Look::Bones => bones(),
        Look::Quill => quill(),
        Look::Plume => Skin::new(64, 64, |x, y| plume(x, y, 0.0)),
        Look::Horn => Skin::new(32, 32, |x, y| grey(0.16 + 0.10 * rough(x, y, 4) + if (10..14).contains(&x) { 0.22 } else { 0.0 }, [0.94, 0.96, 1.10])),
        Look::Count => Skin::new(1, 1, |_, _| NONE),
    }
}

/// Milk glass between iron ribs with the moon behind it. Two panes are broken.
fn dial() -> Skin {
    const TAU: f32 = std::f32::consts::TAU;
    let milk = [shine(204, 220, 226), shine(188, 206, 220), shine(220, 228, 222)];
    let warm = [shine(230, 118, 168), shine(116, 180, 200), shine(232, 164, 116)];
    Skin::new(256, 256, |x, y| {
        let (u, v) = ((x as f32 - 127.5) / 127.5, (y as f32 - 127.5) / 127.5);
        let r = (u * u + v * v).sqrt();
        if r > 1.0 {
            return NONE;
        }
        // Clockwise from the top, like time.
        let a = u.atan2(-v).rem_euclid(TAU);
        let iron = |k: f32| grey(k * (0.12 + 0.10 * rough(x, y, 9)), [0.90, 0.98, 1.12]);
        // Way along the circle to the closest of `n` ribs.
        let rib = |n: f32, off: f32| {
            let q = a / TAU * n + off;
            (q - q.round()).abs() / n * TAU * r
        };
        for (at, far, seed) in [(4.06f32, 0.79f32, 3.0f32), (1.84, 0.76, 47.0)] {
            // Holes with sharp edges, and cracks that run away from them.
            let (dx, dy) = (u - at.sin() * far, v + at.cos() * far);
            let d = dx.hypot(dy);
            let way = dy.atan2(dx);
            let edge = 0.062 + 0.040 * noise1(way * 2.6 + seed) + 0.018 * noise1(way * 9.0 + seed);
            if d < edge {
                return NONE;
            }
            if d < edge + 0.012 {
                return shine(250, 255, 255);
            }
            let crack = ((way * 1.1 + seed).sin() * 0.5 + d * 3.0 * noise1(d * 9.0 + seed)).abs();
            if d < 0.17 && crack < 0.045 && r > 0.66 && r < 0.89 {
                return shine(140, 160, 176);
            }
        }
        let pane = |c: Ink, id: i32| {
            // Never quite even, darker towards the rim, and dirty in the corners.
            let g = Grain::get();
            let cloud = 0.6 * g.at(x * 2 + 70, y * 2 + 20) + 0.4 * g.at(x * 7, y * 7 + 400);
            dim(c, (0.80 + 0.30 * cloud + 0.10 * hash(id)) * (1.04 - 0.16 * r * r))
        };
        let sector = |n: f32, off: f32| (a / TAU * n + off).floor() as i32;
        match r {
            _ if r > 0.968 => iron(1.0),
            _ if r > 0.912 => {
                let five = rib(12.0, 0.0);
                if five < 0.020 - 0.5 * (r - 0.940).abs() || rib(60.0, 0.0) < 0.0062 { iron(0.9) } else { pane(milk[1], sector(60.0, 0.5)) }
            }
            _ if r > 0.892 => iron(1.2),
            _ if r > 0.655 => {
                if rib(12.0, 0.5) < 0.0105 { iron(1.0) } else { pane(milk[0], sector(12.0, 0.5) + 70) }
            }
            _ if r > 0.622 => {
                // A chain of beads.
                if rib(48.0, 0.0) < 0.012 && (0.632..0.646).contains(&r) { shine(236, 190, 120) } else { iron(1.2) }
            }
            _ if r > 0.285 => {
                let q = a / TAU * 12.0 + 0.5;
                let across = (q.fract() - 0.5) * 2.0;
                let up = 1.0 - (r - 0.285) / 0.337;
                let id = q.floor() as i32 % 12;
                if !pointed(across / 0.90, up, 0.46) {
                    // Small round eye between two arches.
                    let eye = (rib(12.0, 0.5)).hypot(r - 0.575);
                    return if eye < 0.026 { pane(milk[2], id) } else { iron(1.0) };
                }
                if !pointed(across / 0.76, (up - 0.05) * 1.03, 0.46) || up > 0.95 || across.abs() < 0.07 && up > 0.44 {
                    return iron(1.0);
                }
                pane(warm[id as usize % 3], id * 5 + i32::from(across > 0.0))
            }
            _ if r > 0.262 => iron(1.2),
            _ if r > 0.090 => {
                if rib(8.0, 0.0) < 0.010 { iron(1.0) } else { pane(if sector(8.0, 0.0) % 2 == 0 { shine(250, 214, 140) } else { milk[2] }, sector(8.0, 0.0)) }
            }
            _ => iron(1.1),
        }
    })
}

/// I to XII, four in a row, 32 pixels each: pale gold that only shines when the hour has struck.
fn digits() -> Skin {
    let mut c = Canvas::new(128, 128);
    let gold = |y: f32| mix_ink(shine(255, 238, 180), shine(255, 168, 84), y / 32.0);
    for (i, text) in ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII"].into_iter().enumerate() {
        let (ox, oy) = ((i % 4 * 32) as f32, (i / 4 * 32) as f32);
        let wide = |g: char| if g == 'I' { 5.0 } else { 12.0 };
        let gap = if text.len() > 3 { 0.6 } else { 1.6 };
        let all: f32 = text.chars().map(wide).sum::<f32>() + gap * (text.len() - 1) as f32;
        let k = (30.0 / all).min(1.0);
        let mut x = ox + 16.0 - all * k * 0.5;
        let (top, low) = (oy + 3.0, oy + 29.0);
        for g in text.chars() {
            let w = wide(g) * k;
            // A stroke of a broad pen: foot, head and how thick it is.
            let mut pen = |x0: f32, x1: f32, r: f32| {
                c.limb(vec2(x0, top + 1.0), r, vec2(x1, low - 1.0), r, |t, _| gold(3.0 + 26.0 * t));
            };
            match g {
                'I' => pen(x + w * 0.5, x + w * 0.5, 1.7 * k),
                'V' => {
                    pen(x + w * 0.16, x + w * 0.52, 1.8 * k);
                    pen(x + w * 0.86, x + w * 0.54, 0.9 * k);
                }
                _ => {
                    pen(x + w * 0.14, x + w * 0.86, 1.8 * k);
                    pen(x + w * 0.86, x + w * 0.14, 0.9 * k);
                }
            }
            // Serifs.
            for (y, from) in [(top, gold(3.0)), (low - 1.0, gold(29.0))] {
                if g == 'V' && y > top {
                    continue;
                }
                let feet: &[(f32, f32)] = if g == 'I' { &[(0.5, 0.56)] } else { &[(0.14, 0.24), (0.86, 0.20)] };
                for (mid, half) in feet {
                    c.limb(vec2(x + w * (mid - half), y + 0.5), 0.75, vec2(x + w * (mid + half), y + 0.5), 0.75, |_, _| from);
                }
            }
            if g == 'I' {
                // The little thorn in the middle of a gothic stroke.
                c.oval(vec2(x + w * 0.5, oy + 16.0), 2.7 * k, 1.9, |_, _| Some(gold(16.0)));
            }
            x += w + gap * k;
        }
    }
    Skin::from_canvas(&c)
}

/// Enamel on the pendulum: a sleeping moon with three stars in a golden ring.
fn bob() -> Skin {
    Skin::new(64, 64, |x, y| {
        let (u, v) = ((x as f32 - 31.5) / 31.5, (y as f32 - 31.5) / 31.5);
        let r = u.hypot(v);
        let gold = |k: f32| dim(ink(236, 186, 96), k * (0.78 + 0.34 * rough(x * 2, y * 2, 3)));
        if r > 0.80 {
            let bead = (v.atan2(u) * 16.0).sin() > 0.55 && (0.86..0.96).contains(&r);
            return gold(if bead { 1.20 } else if r > 0.96 || r < 0.84 { 0.55 } else { 0.86 });
        }
        // The crescent: one circle without another.
        let (mx, my) = (u + 0.10, v);
        let inside = mx.hypot(my) < 0.62 && (u - 0.20).hypot(v + 0.04) > 0.50;
        if inside {
            let eye = (u + 0.42).hypot((v + 0.10) * 1.2);
            if (eye - 0.105).abs() < 0.022 && v > -0.10 {
                return ink(60, 36, 32);
            }
            let mouth = (v - 0.24 + 0.35 * (u + 0.36).powi(2)).abs() < 0.022 && (-0.46..-0.26).contains(&u);
            return if mouth { ink(60, 36, 32) } else { gold(1.12 - 0.5 * (mx.hypot(my) - 0.3).max(0.0)) };
        }
        for (sx, sy, big) in [(0.30f32, -0.22f32, 0.17f32), (0.16, 0.20, 0.10), (0.50, 0.12, 0.08)] {
            let (dx, dy) = ((u - sx).abs() / big, (v - sy).abs() / big);
            if dx.sqrt() + dy.sqrt() < 1.0 {
                return shine(255, 226, 150);
            }
        }
        dim(ink(44, 40, 84), 0.7 + 0.5 * rough(x, y, 8))
    })
}

const RAVEN: [f32; 3] = [0.82, 0.90, 1.24];

/// Small feathers like tiles on a roof, black with a blue edge.
fn plume(x: i32, y: i32, more: f32) -> Ink {
    let row = y.div_euclid(8);
    let shift = if row % 2 == 0 { 0 } else { 4 };
    let (u, v) = (((x + shift).rem_euclid(8) as f32 - 3.5) / 4.0, y.rem_euclid(8) as f32 / 8.0);
    let id = (x + shift).div_euclid(8) * 7 + row * 13;
    let edge = v + 0.55 * u * u;
    let k = 0.13 + 0.07 * hash(id) + 0.05 * rough(x * 2, y * 2, 8) + more;
    let k = if edge > 0.98 { k * 0.45 } else if edge > 0.74 { k + 0.17 } else if u.abs() < 0.14 { k + 0.05 } else { k };
    // Some of them shine green, like oil.
    grey(k, if hash(id + 5) > 0.72 { [0.70, 1.02, 1.12] } else { RAVEN })
}

/// A wing: across from the shoulder to the tip, down from the front edge to the ends of the
/// feathers. The long ones at the tip stand apart like fingers.
fn quill() -> Skin {
    Skin::new(128, 64, |x, y| {
        if y < 5 {
            return grey(if y < 2 { 0.40 } else { 0.24 }, RAVEN);
        }
        if y < 29 {
            return plume(x, y - 5, 0.02);
        }
        let id = x / 8;
        let q = (x % 8) as f32 - 3.5;
        let far = x >= 64;
        let end = if far { 63.5 } else { 55.0 + 5.0 * hash(id * 3) };
        let k = (y as f32 - 29.0) / (end - 29.0);
        let half = if far { 4.2 - 2.4 * smoothstep(0.22, 0.95, k) } else { 4.2 - 1.2 * smoothstep(0.70, 1.0, k) };
        let round = if k > 0.90 { half * (1.0 - ((k - 0.90) / 0.10).powi(2)).max(0.0).sqrt() } else { half };
        if k > 1.0 || q.abs() > round {
            return NONE;
        }
        let v = 0.15 + 0.06 * hash(id) + 0.05 * rough(x, y, 9);
        let v = if q.abs() < 0.6 { v + 0.16 } else if q > round - 1.1 { v * 0.45 } else if q < 1.1 - round { v + 0.20 } else { v };
        grey(v, if id % 5 == 2 { [0.72, 1.0, 1.12] } else { RAVEN })
    })
}

/// Thigh bones piled up to a wall, only their ends look out; every now and then a row of skulls.
fn bones() -> Skin {
    let tint = [1.06, 1.0, 0.86];
    Skin::new(64, 64, |x, y| {
        let dark = grey(0.09, [1.0, 0.92, 0.9]);
        let band = y % 32;
        if band < 14 {
            // Skulls, shoulder to shoulder.
            let id = (x + (y / 32) * 8).div_euclid(16).rem_euclid(4) + 4 * (y / 32);
            let (u, v) = ((x + (y / 32) * 8).rem_euclid(16) as f32 - 7.5, band as f32 - 5.6);
            let age = 0.60 + 0.16 * hash(id * 13) + 0.16 * rough(x * 2, y * 2, 5);
            let head = u * u / 49.0 + v * v / 33.0;
            let jaw = u.abs() < 3.9 && (4.0..8.0).contains(&v);
            if head > 1.0 && !jaw {
                return dark;
            }
            if (u.abs() - 3.0).powi(2) / 3.6 + (v - 0.9).powi(2) / 4.4 < 1.0 || u.abs() < 0.9 && (2.6..4.6).contains(&v) {
                return grey(0.10, tint);
            }
            if jaw && v > 5.4 && (x % 2 == 0 || v > 7.0) {
                return grey(age * 0.55, tint);
            }
            return grey(age * (1.10 - 0.30 * head.min(1.0) - 0.02 * v), tint);
        }
        // Two knobs belong to every bone.
        let row = (band - 14) / 6;
        let shift = row * 4 + 3 * (y / 32);
        let id = (x + shift).div_euclid(8).rem_euclid(8) * 5 + row * 11 + (y / 32) * 37;
        let (u, v) = ((x + shift).rem_euclid(8) as f32 - 3.5, ((band - 14) % 6) as f32 - 2.4);
        let knob = |du: f32| (u - du).powi(2) / 4.6 + v * v / 5.4;
        let d = knob(-1.5).min(knob(1.5));
        if d > 1.0 {
            return dark;
        }
        let age = 0.46 + 0.24 * hash(id) + 0.14 * rough(x * 2, y * 2, 6);
        grey(age * (1.12 - 0.42 * d - 0.05 * v) * if u.abs() < 0.8 { 0.86 } else { 1.0 }, tint)
    })
}

/// Dial on the tower as one sees it from the yard. Its hands are drawn anew all the time.
fn hours() -> Skin {
    Skin::new(32, 32, |x, y| {
        let (u, v) = ((x as f32 - 15.5) / 15.5, (y as f32 - 15.5) / 15.5);
        let r = u.hypot(v);
        if r > 1.0 {
            return NONE;
        }
        if r > 0.84 {
            return grey(0.26 + 0.16 * rough(x, y, 5), STONE);
        }
        let a = u.atan2(-v) / std::f32::consts::TAU * 12.0;
        if (a - a.round()).abs() * r < 0.13 && r > 0.60 { grey(0.12, STONE) } else { shine(255, 230, 184) }
    })
}

pub fn book() -> Vec<Skin> {
    use Look::*;
    [
        Stone, Knots, Brick, Roof, Bark, Twigs, Wood, Iron, Glass, Fence, Gate, Arch, Rose, Portal, Lancet, Louvre, Soil, GraveA, GraveB, GraveC, GraveD, Face, FaceBlink, FaceSing, FaceSmile, Hair, HairTips, Top, Coat, CoatHem, Skirt,
        Socks, Boots, Skin, Hand, Choker, CatFur, CatFace, Bone, Skull, Ribs, Robe, RobeHem, Void, Marble, MarbleFace, Wing, WingDark, Silk, SilkHem, Pipe, Floor, Carpet, Glow, Petal, Gold, Velvet, Ember, HorseFur, Mane, Rage, Pumpkin, Leaf, Stars, Keys, Hewn, Dial, Digits, Brass, Bob, Hours, Bones, Quill, Plume, Horn, Count,
    ]
    .into_iter()
    .map(make)
    .collect()
}

/// Flat picture of a tree for the distance, `size` pixels high and wide.
pub fn tree_card(t: &Tree, size: i32) -> Skin {
    let mut c = Canvas::new(size, size);
    let k = (size - 2) as f32 / (t.tall * 1.12);
    let at = |p: super::solid::V3| vec2(size as f32 * 0.5 + (p.x * 0.9 + p.z * 0.44) * k, size as f32 - 1.0 - p.y * k);
    let (light, dark) = (ink(52, 56, 66), ink(30, 33, 42));
    for (a, b, r) in &t.bones {
        let r = r * k;
        if r > 0.8 {
            c.limb(at(*a), r, at(*b), r * 0.8, |_, s| if s < -0.2 { light } else { dark });
        } else {
            c.line(at(*a), at(*b), dark);
        }
    }
    let mut rng = Rng::new(t.tall.fract(), 77);
    for tip in &t.tips {
        for _ in 0..5 {
            let a = -1.57 + rng.signed() * 1.5;
            let p = at(*tip);
            let q = p + vec2(a.cos(), a.sin()) * size as f32 * rng.range(0.02, 0.055);
            c.line(p, q, dark);
            if rng.chance(0.7) {
                let b = a + rng.signed() * 0.9;
                c.line(q, q + vec2(b.cos(), b.sin()) * size as f32 * 0.028, dark);
            }
        }
    }
    Skin::from_canvas(&c)
}

/// Grass, reeds and flowers as small cards.
pub fn tufts() -> Vec<Skin> {
    let mut out = Vec::new();
    for kind in 0..7 {
        let mut c = Canvas::new(32, 32);
        let mut rng = Rng::new(0.13 + kind as f32 * 0.11, 31);
        let blades = [15, 11, 19, 9, 13, 8, 6][kind];
        for i in 0..blades {
            let x = 16.0 + rng.signed() * 10.0;
            let tall = rng.range(9.0, 25.0) * [1.0, 0.7, 0.8, 1.15, 1.0, 1.0, 0.9][kind];
            let lean = (x - 16.0) * 0.6 + rng.signed() * 7.0;
            let v = rng.range(0.16, 0.34);
            let col = grey(v, if kind == 1 { [1.1, 0.96, 0.72] } else { [0.76, 1.05, 0.86] });
            let mut last = vec2(x, 31.0);
            for k in 1..=5 {
                let t = k as f32 / 5.0;
                let q = vec2(x + lean * t * t, 31.0 - tall * t);
                c.line(last, q, col);
                last = q;
            }
            if kind >= 5 && i % 2 == 0 {
                // Roses.
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                    let hue = if dx + dy < 0 { ink(255, 150, 200) } else { ink(214, 60, 124) };
                    c.put(last.x as i32 + dx, last.y as i32 + dy, hue);
                }
            }
        }
        out.push(Skin::from_canvas(&c));
    }
    out
}

/// Candles of different heights in one little group: wax only, the flames are extra.
pub fn candles() -> Skin {
    let mut c = Canvas::new(16, 16);
    for (x, tall) in [(3, 5), (7, 10), (11, 7)] {
        for y in 0..tall {
            for dx in 0..3 {
                let col = [ink(232, 222, 214), ink(206, 194, 188), ink(150, 138, 146)][dx as usize];
                c.put(x + dx, 15 - y, if y == tall - 1 { dim(col, 1.1) } else { col });
            }
        }
        c.put(x + 3, 15 - tall + 3, ink(206, 194, 188));
        c.put(x + 1, 15 - tall, ink(40, 30, 34));
    }
    Skin::from_canvas(&c)
}

/// Grave light: a candle in a glass with an iron lid. Painted white, coloured when drawn.
pub fn glims() -> Vec<Skin> {
    (0..3)
        .map(|f| {
            Skin::new(8, 16, |x, y| {
                let u = (x as f32 - 3.5).abs();
                match y {
                    0..=2 => NONE,
                    3 => if u < 1.0 { ink(60, 60, 72) } else { NONE },
                    4..=5 => if u < 3.0 { ink(74, 74, 88) } else { NONE },
                    14..=15 => if u < 3.6 { ink(50, 50, 62) } else { NONE },
                    _ => {
                        if u > 3.0 {
                            return NONE;
                        }
                        let d = ((x as f32 - 3.5 - [0.0, 0.5, -0.5][f]).powi(2) + (y as f32 - 10.0 + [0.0, 0.6, 0.2][f]).powi(2) * 0.36).sqrt();
                        let v = (1.12 - 0.30 * d).clamp(0.24, 1.0);
                        let q = |k: f32| (255.0 * (v * k + (v - 0.7).max(0.0) * 1.4).min(1.0)) as u8;
                        shine(q(1.0), q(1.0), q(1.0))
                    }
                }
            })
        })
        .collect()
}

pub fn heart() -> Skin {
    from_art(&[".rr.rr..", "rwrrrrr.", "rrrrrrr.", "rrrrrrr.", ".rrrrr..", "..rrr...", "...r....", "........"], |c| if c == b'w' { shine(255, 214, 230) } else { shine(255, 92, 146) })
}

/// Clouds with the moon on their backs; at the bottom they dissolve into the fog.
pub fn clouds() -> Vec<Skin> {
    (0..4)
        .map(|kind| {
            let mut rng = Rng::new(0.13 + 0.21 * kind as f32, 0xC10D);
            // Heads grow out of heads: big ones first, small ones on their backs.
            let mut heads: Vec<[f32; 4]> = (0..7)
                .map(|i| {
                    let u = (i as f32 * 0.382 + rng.range(0.0, 0.1)).fract() * 2.0 - 1.0;
                    let mid = 1.0 - u * u;
                    [64.0 + u * 40.0, 58.0 - mid * rng.range(6.0, 24.0), (8.0 + 7.0 * mid) * rng.range(0.8, 1.15), 0.0]
                })
                .collect();
            for from in [0usize, 7] {
                for i in from..heads.len() {
                    let [cx, cy, r, near] = heads[i];
                    for _ in 0..if from == 0 { 4 } else { 3 } {
                        let a = rng.range(-2.9, -0.2);
                        let r1 = r * rng.range(0.34, 0.56);
                        heads.push([cx + a.cos() * r * 0.86, cy + a.sin() * r * 0.86, r1, near + rng.range(-0.3, 0.5) * r]);
                    }
                }
            }
            Skin::new(128, 64, |x, y| {
                let w = 4.0 * (rough(x * 2, y * 2, 3 + kind) - 0.5);
                let (px, py) = (x as f32 + 0.5 + w, y as f32 + 0.5 - w);
                let mut front = -90.0f32;
                let mut k = 0.0;
                for [cx, cy, r, near] in &heads {
                    let (dx, dy) = ((px - cx) / r, (py - cy) / r);
                    let q = 1.0 - dx * dx - dy * dy;
                    if q > 0.0 && q.sqrt() * r + near > front {
                        front = q.sqrt() * r + near;
                        k = (0.24 * dx - 0.80 * dy + 0.30 * q.sqrt()).max(0.0);
                    }
                }
                let sunk = (y as f32 - 30.0) / 30.0 + 0.9 * (rough(x, y * 2, 7 + kind) - 0.5);
                if front < -80.0 || 0.15 + 0.85 * bayer(x, y) < sunk {
                    return NONE;
                }
                // Bright backs, and shade deep inside.
                let high = 1.0 - y as f32 / 64.0;
                let v = ((0.46 + 0.26 * k + 0.30 * high + 0.10 * (rough(x, y, 5) - 0.5)).clamp(0.0, 1.0) * 255.0) as u8;
                ink(v, v, v)
            })
        })
        .collect()
}

/// Notes one can see: two shapes in three colours.
pub fn notes() -> Vec<Skin> {
    let one: &[&str] = &["...ww...", "...www..", "...w.ww.", "...w..w.", "...w....", ".www....", "wwww....", ".ww....."];
    let two: &[&str] = &["..wwwwww", "..w....w", "..wwwwww", "..w....w", "..w....w", ".ww...ww", "www..www", ".w....w."];
    [shine(255, 214, 130), shine(170, 250, 236), shine(255, 160, 206)].into_iter().flat_map(|c| [one, two].map(|a| from_art(a, |_| c))).collect()
}

/// A rose from bud to full bloom.
pub fn blossoms() -> Vec<Skin> {
    (0..4)
        .map(|open| {
            Skin::new(16, 16, |x, y| {
                let (u, v) = (x as f32 - 7.5, y as f32 - 7.5);
                let r = (u * u + v * v).sqrt();
                let a = v.atan2(u);
                let wide = [2.6, 4.2, 6.0, 7.4][open];
                // Petals are rounded, each row turned against the one inside.
                let edge = wide * (0.90 + 0.10 * (a * 5.0 + open as f32).cos());
                if r > edge {
                    let leaf = r < edge + 1.8 && (a * 3.0 + 0.6).cos() > 0.55;
                    return if leaf && open < 3 { ink(58, 96, 66) } else { NONE };
                }
                // A spiral of light and shadow.
                let turn = (a / std::f32::consts::TAU * 3.0 + r * 0.52 + 6.0).fract();
                let k = 0.60 + 0.52 * turn - 0.030 * (v + u) + if r < 1.4 { -0.25 } else { 0.0 };
                dim(ink(236, 74, 132), k)
            })
        })
        .collect()
}

/// Pairs of eyes in the dark: closed, half open, open and looking left, ahead, right.
pub fn eyes() -> Vec<Skin> {
    (0..5)
        .map(|f| {
            Skin::new(16, 8, |x, y| {
                let side = if x < 8 { -1.0f32 } else { 1.0 };
                let (u, v) = (x as f32 - 7.5 - 4.2 * side, y as f32 - 3.5);
                let lid = [0.0, 0.9, 2.5, 2.5, 2.5][f];
                // Slanted almonds.
                let e = u * u / 9.0 + (v + 0.22 * u * side).powi(2) / (lid * lid + 0.02);
                if e > 1.0 {
                    return NONE;
                }
                let look = [0.0, 0.0, -1.2, 0.0, 1.2][f];
                if f > 0 && (u - look).abs() < 0.75 {
                    return ink(10, 10, 16);
                }
                if e > 0.62 { shine(210, 180, 70) } else { shine(250, 244, 150) }
            })
        })
        .collect()
}

/// Lantern of thin paper with a flame inside; it flies.
pub fn balloon() -> Skin {
    Skin::new(16, 16, |x, y| {
        let (u, v) = ((x as f32 - 7.5).abs(), y as f32);
        let half = if v < 4.0 { 6.4 * (1.0 - ((4.0 - v) / 4.6).powi(2)).max(0.0).sqrt() } else { 6.4 - (v - 4.0) * 0.20 };
        if u > half {
            return NONE;
        }
        if v > 14.0 {
            return ink(90, 50, 44);
        }
        // Brightest right above the flame, with a few folds in the paper.
        let d = (u * u * 0.8 + (v - 13.0).powi(2) * 0.55).sqrt();
        let k = (1.0 - d / 11.0).clamp(0.0, 1.0);
        let fold = if x % 5 == 2 { 0.86 } else { 1.0 };
        let c = mix_ink(shine(236, 118, 84), shine(255, 240, 190), k);
        let c = dim(c, fold);
        shine(c[0], c[1], c[2])
    })
}

/// Folded paper boat that carries a candle.
pub fn paper() -> Skin {
    Skin::new(16, 8, |x, y| {
        let (u, v) = (x as f32 - 7.5, y as f32);
        let sail = v < 4.0 && u.abs() < 0.6 + v * 1.15;
        let hull = v >= 3.0 && u.abs() < 8.0 - (v - 3.0) * 1.1;
        if !sail && !hull {
            return NONE;
        }
        let fold = if hull && (v - 3.0).abs() < 0.5 { 1.18 } else if u > 0.0 { 0.74 } else { 1.0 };
        dim(ink(222, 208, 206), fold * (0.92 + 0.14 * hash(x * 5 + y * 31)))
    })
}

pub const WICKS: [Vec2; 3] = [Vec2::new(4.5, 5.0), Vec2::new(8.5, 10.0), Vec2::new(12.5, 7.0)];

/// Three frames of a flame.
pub fn flames() -> Vec<Skin> {
    (0..4)
        .map(|f| {
            Skin::new(8, 16, |x, y| {
                let up = (15 - y) as f32 / 13.0;
                if up > 1.0 {
                    return NONE;
                }
                let sway = [0.0, 0.7, -0.6, 0.2][f] * up * up * 2.0;
                let half = 3.3 * (up * 3.1).sin().max(0.0).powf(0.7) * (1.15 - up);
                let d = (x as f32 - 3.5 - sway).abs();
                if d > half {
                    NONE
                } else if d < half * 0.45 && up < 0.62 {
                    shine(255, 250, 222)
                } else if up < 0.75 {
                    shine(255, 200, 118)
                } else {
                    shine(255, 128, 150)
                }
            })
        })
        .collect()
}

/// A freed soul: a small face in a drop of light with a ragged tail.
pub fn souls() -> Vec<Skin> {
    (0..3)
        .map(|f| {
            Skin::new(16, 32, |x, y| {
                let (u, v) = (x as f32 - 7.5, y as f32);
                let head = u * u / 38.0 + (v - 8.0).powi(2) / 44.0;
                let tail_half = 6.0 * (1.0 - smoothstep(8.0, 31.0, v));
                let sway = 2.4 * ((v * 0.36) + f as f32 * 2.1).sin() * smoothstep(10.0, 30.0, v);
                let body = head < 1.0 || v > 8.0 && (u - sway).abs() < tail_half;
                if !body {
                    return NONE;
                }
                let eye = (u.abs() - 2.6).abs() < 1.1 && (v - 8.0).abs() < 1.7;
                let mouth = u.abs() < 1.2 && (v - 12.5).abs() < 1.3;
                if eye || mouth {
                    return ink(40, 84, 100);
                }
                let edge = head > 0.62 && v < 9.0 || v >= 9.0 && (u - sway).abs() > tail_half - 1.2;
                if v > 20.0 && bayer(x, y) < (v - 20.0) / 13.0 {
                    return NONE;
                }
                if edge { shine(126, 222, 226) } else { shine(206, 250, 246) }
            })
        })
        .collect()
}

pub fn bats() -> Vec<Skin> {
    let art: [&[&str]; 3] = [
        &["................", "v..............v", "vv...v....v...vv", "vvv..vv..vv..vvv", ".vvvvvvvvvvvvvv.", "..vvvvvvvvvvvv..", "...v..vvvv..v...", ".......vv......."],
        &["................", "................", ".....v....v.....", "..vvvvv..vvvvv..", "vvvvvvvvvvvvvvvv", "vv..vvvvvvvv..vv", "......vvvv......", ".......vv......."],
        &["................", "................", ".....v....v.....", "....vvvvvvvv....", "..vvvvvvvvvvvv..", ".vvv..vvvv..vvv.", "vv.....vv.....vv", "v..............v"],
    ];
    art.iter().map(|a| from_art(a, |_| ink(26, 22, 36))).collect()
}

pub fn crows() -> Vec<Skin> {
    let art: [&[&str]; 4] = [
        &["................", "................", "....kkk.........", "..ykekkk........", "....kkkkk.......", ".....kkkkkkk....", "......kkkkkkkk..", "........k.k..kk."],
        &["................", "................", "................", "....kkk.........", "..ykekkkkkkk....", "....kkkkkkkkkk..", "......kkkkkk.kk.", "........k.k....."],
        &["........kk......", ".......kkkk.....", "......kkkkk.....", "..kkkkkkkk......", "yykekkkkkkkkkk..", "....kkkkkkkkkkkk", "................", "................"],
        &["................", "................", "..kkk...........", "yykekkkkkkkkkk..", "....kkkkkkkkkkkk", "......kkkkk.....", ".......kkkk.....", "........kk......"],
    ];
    art.iter()
        .map(|a| {
            from_art(a, |c| match c {
                b'y' => ink(222, 170, 98),
                b'e' => shine(255, 120, 110),
                _ => ink(22, 21, 32),
            })
        })
        .collect()
}

/// Somebody under a bed sheet with two holes in it.
pub fn sheets() -> Vec<Skin> {
    (0..3)
        .map(|f| {
            Skin::new(32, 42, |x, y| {
                let (u, v) = (x as f32 - 15.5, y as f32);
                let sway = f as f32 * 2.1;
                let half = if v < 13.0 { 9.0 * (1.0 - ((13.0 - v) / 13.0).powi(2)).max(0.0).sqrt() } else { 9.0 + 5.0 * ((v - 13.0) / 28.0).powf(1.4) };
                let hem = 38.6 + 2.0 * (u * 0.72 + sway).sin();
                if u.abs() > half || v > hem {
                    return NONE;
                }
                let hole = |a: f32, b: f32, r: f32, t: f32| ((u - a) / r).powi(2) + ((v - b) / t).powi(2) < 1.0;
                if hole(-3.6, 12.5, 2.0, 3.0) || hole(3.6, 12.5, 2.0, 3.0) || hole(0.0, 18.4, 1.3, 1.5) {
                    return ink(24, 18, 34);
                }
                let fold = (u * 0.72 + 1.5 * (v * 0.13 + sway).sin()).sin() * smoothstep(14.0, 30.0, v);
                let blush = hole(-6.4, 16.6, 1.6, 1.1) || hole(6.4, 16.6, 1.6, 1.1);
                let light = 0.88 - 0.20 * (u / half.max(1.0)).powi(2) + 0.13 * fold - 0.10 * smoothstep(20.0, 42.0, v);
                if blush { grey(light, [1.0, 0.74, 0.82]) } else { grey(light, [0.97, 0.97, 1.05]) }
            })
        })
        .collect()
}

/// Looks at you, blinks, looks away, and flies in two pictures.
pub fn owls() -> Vec<Skin> {
    let hue = |c: u8| match c {
        b'e' => shine(255, 206, 92),
        b'p' => ink(18, 14, 22),
        b'k' => ink(214, 160, 84),
        b'l' => ink(150, 132, 122),
        b'f' => ink(196, 178, 158),
        _ => ink(82, 68, 72),
    };
    let front: [&str; 16] = [
        ".b.........b.", ".bb.bbbbb.bb.", ".bbbbbbbbbbb.", "bbfffbbbfffbb", "bfeeefbfeeefb", "bfepefbfepefb", "bbfffbkbfffbb", ".bbbbbkbbbbb.", "bbflflflflfbb", "bblflflflflbb", "bbflflflflfbb",
        "bbblflflflbbb", ".bbflflflfbb.", "..bbflflfbb..", "...bbbbbbb...", "....kk.kk....",
    ];
    let mut blink = front;
    blink[4] = "bfffffbfffffb";
    blink[5] = "bfpppfbfpppfb";
    let mut away = front;
    away[3] = "bbbbbbfffbffb";
    away[4] = "bbbbbfeeefeeb";
    away[5] = "bbbbbfepefepb";
    away[6] = "bbbbbbfffkffb";
    away[7] = ".bbbbbbbbkbb.";
    let up: [&str; 12] = [
        "bb..........", "bbbb........", ".blbbb......", ".bblbbb...b.", "..bblbbb.bbb", "...bblbbbbff", "....bblbbfep", ".....bbbbbff", "......bbfbfl", "........bflf", "..........bb", "...........k",
    ];
    let down: [&str; 12] =
        ["..........b.", ".........bbb", ".......bbbff", "...bbbbbbfep", "..bblblbbbff", ".bblbbbbbbfl", "bblbb...bflf", "blb......bfl", "bb........bb", "b..........k", "............", "............"];
    let half = |rows: &[&str; 12]| {
        let rows: Vec<String> = rows.iter().map(|r| r.chars().chain(r.chars().rev()).collect()).collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        from_art(&rows, hue)
    };
    let mut out = vec![from_art(&front, hue), from_art(&blink, hue), from_art(&away, hue), from_art(&front, hue)];
    out.extend([half(&up), half(&down)]);
    out
}

/// On her broom, with a passenger: a shape before the moon.
pub fn witches() -> Vec<Skin> {
    (0..2)
        .map(|f| {
            let mut c = Canvas::new(48, 32);
            let (dark, soft) = (ink(20, 15, 32), ink(42, 32, 62));
            let blow = f as f32 * 1.6;
            // Cape and hair in the wind, broom, body, hat.
            c.shape(&[vec2(24.0, 9.0), vec2(13.0, 8.0 + blow), vec2(6.0, 11.0 - blow), vec2(9.0, 14.0 + blow), vec2(18.0, 19.0), vec2(24.0, 19.0)], soft);
            c.shape(&[vec2(14.0, 21.0), vec2(5.0, 18.0), vec2(0.0, 22.0 + blow * 0.5), vec2(2.0, 25.0), vec2(6.0, 26.0), vec2(14.0, 23.5)], dark);
            c.limb(vec2(12.0, 22.0), 0.9, vec2(46.0, 19.0), 0.8, |_, _| dark);
            c.limb(vec2(24.0, 11.0), 2.6, vec2(21.0, 20.0), 3.2, |_, _| dark);
            c.limb(vec2(22.0, 20.0), 1.7, vec2(29.0, 22.0), 1.4, |_, _| dark);
            c.limb(vec2(29.0, 22.0), 1.3, vec2(27.0, 28.0), 0.9, |_, _| dark);
            c.limb(vec2(27.0, 28.0), 0.9, vec2(30.0, 28.6), 0.6, |_, _| dark);
            c.limb(vec2(25.0, 11.0), 1.3, vec2(33.0, 19.0), 0.9, |_, _| dark);
            c.disc(vec2(26.5, 7.0), 2.7, dark);
            c.line(vec2(29.0, 7.0), vec2(31.0, 8.0), dark);
            c.line(vec2(21.0, 5.6), vec2(32.0, 5.0), dark);
            c.line(vec2(21.0, 4.8), vec2(32.0, 4.2), dark);
            c.shape(&[vec2(23.0, 5.0), vec2(30.0, 4.4), vec2(24.0, 0.0), vec2(20.0, 0.5 + blow * 0.4)], dark);
            // The cat sits in front and enjoys it.
            c.disc(vec2(40.0, 15.0), 2.0, dark);
            c.limb(vec2(39.0, 18.0), 1.8, vec2(40.0, 16.0), 1.5, |_, _| dark);
            for x in [38.6f32, 41.4] {
                c.line(vec2(x, 13.4), vec2(x + (x - 40.0) * 0.3, 11.6), dark);
            }
            c.trail(&[vec2(37.5, 18.5), vec2(35.6, 16.5), vec2(36.0, 13.0 + blow)], dark);
            Skin::from_canvas(&c)
        })
        .collect()
}

fn from_art(rows: &[&str], paint: impl Fn(u8) -> Ink) -> Skin {
    let w = rows[0].len() as i32;
    Skin::new(w, rows.len() as i32, |x, y| match rows[y as usize].as_bytes()[x as usize] {
        b'.' => NONE,
        c => paint(c),
    })
}
