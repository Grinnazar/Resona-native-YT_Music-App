//! Nobody in this story uses words. What they mean stands on a scrap of paper as a picture.

use std::sync::Arc;

use egui::{Vec2, vec2};

use super::film::{Film, Place, Quat, Tone, v3};
use super::folk::{Class, Slot};
use super::paper::{Desk, Line, Model, Paint, Stuff, blob, curve, disc, hex, lay, poly, star, strip, teeth};
use crate::progress_bar::scene::rng::{Rng, Spring, smoothstep};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sign {
    Mountain,
    Boot,
    Leg,
    Glove,
    Plate,
    Pad,
    Helm,
    Cape,
    Sword,
    Axe,
    Dagger,
    Staff,
    Bow,
    Fist,
    Hammer,
    Pick,
    Tree,
    House,
    Coin,
    Meat,
    Flame,
    Heart,
    Skull,
    Crown,
    Claw,
    Cage,
    Wheel,
    Map,
    Bell,
    Note,
    Ask,
    Shout,
    Dots,
    Star,
    Road,
}

pub const SIGNS: [Sign; 35] = [
    Sign::Mountain, Sign::Boot, Sign::Leg, Sign::Glove, Sign::Plate, Sign::Pad, Sign::Helm, Sign::Cape, Sign::Sword, Sign::Axe, Sign::Dagger, Sign::Staff, Sign::Bow, Sign::Fist, Sign::Hammer, Sign::Pick, Sign::Tree, Sign::House, Sign::Coin,
    Sign::Meat, Sign::Flame, Sign::Heart, Sign::Skull, Sign::Crown, Sign::Claw, Sign::Cage, Sign::Wheel, Sign::Map, Sign::Bell, Sign::Note, Sign::Ask, Sign::Shout, Sign::Dots, Sign::Star, Sign::Road,
];

/// The picture of something he can win.
pub fn of(slot: Slot, class: Class) -> Sign {
    match slot {
        Slot::Boots => Sign::Boot,
        Slot::Legs => Sign::Leg,
        Slot::Sleeves => Sign::Glove,
        Slot::Chest => Sign::Plate,
        Slot::Pads => Sign::Pad,
        Slot::Head => Sign::Helm,
        Slot::Cape => Sign::Cape,
        Slot::Weapon => match class {
            Class::Knight => Sign::Sword,
            Class::Berserker => Sign::Axe,
            Class::Assassin => Sign::Dagger,
            Class::Ranger => Sign::Bow,
            _ => Sign::Staff,
        },
    }
}

fn card(c: u32) -> Paint {
    Paint::new(hex(c)).of(Stuff::Card)
}

/// Cuts the picture, about 1 wide and 1 high around the origin.
pub fn picture(d: &mut Desk, s: Sign) {
    let (iron, dark, wood, gold, red, bone) = (card(0x9AA3B2), card(0x2A2630), card(0x7A4E2E), card(0xE8AE3A), card(0xD23A2A), card(0xEDE3CC));
    match s {
        Sign::Mountain => {
            d.lay(&poly(&[(-0.55, -0.38), (0.55, -0.38), (0.30, 0.02), (0.20, -0.04), (-0.02, 0.46), (-0.20, 0.10), (-0.30, 0.16)]), 0.0, card(0x5A6478).of(Stuff::Crumpled));
            d.lay(&poly(&[(-0.02, 0.46), (-0.15, 0.20), (-0.07, 0.24), (-0.01, 0.12), (0.05, 0.22), (0.11, 0.17)]), 0.02, bone);
            d.lay(&poly(&[(0.30, 0.02), (0.20, -0.16), (0.34, -0.10), (0.42, -0.18)]), 0.02, bone);
        }
        Sign::Boot => {
            d.lay(&poly(&[(-0.22, -0.40), (0.42, -0.40), (0.44, -0.26), (0.30, -0.12), (0.10, -0.06), (0.12, 0.42), (-0.24, 0.42)]), 0.0, wood);
            d.lay(&poly(&[(-0.26, 0.26), (0.15, 0.26), (0.18, 0.46), (-0.29, 0.46)]), 0.02, gold);
            d.lay(&poly(&[(-0.24, -0.46), (0.46, -0.46), (0.44, -0.34), (-0.24, -0.34)]), 0.02, dark);
        }
        Sign::Leg => {
            for x in [-0.22f32, 0.16] {
                d.on(lay(x, 0.0).turn(-x * 0.2), |d| {
                    d.lay(&poly(&[(-0.12, -0.44), (0.12, -0.44), (0.17, 0.0), (0.18, 0.44), (-0.18, 0.44), (-0.16, 0.0)]), 0.0, iron);
                    d.lay(&poly(&[(-0.17, -0.02), (0.0, -0.12), (0.18, -0.02), (0.20, 0.12), (0.0, 0.20), (-0.19, 0.12)]), 0.02, gold);
                });
            }
        }
        Sign::Glove => {
            d.lay(&poly(&[(-0.20, -0.42), (0.18, -0.42), (0.26, -0.02), (0.44, 0.10), (0.36, 0.22), (0.20, 0.16), (0.16, 0.44), (-0.22, 0.44), (-0.26, -0.02)]), 0.0, iron);
            for i in 0..3 {
                d.lay(&poly(&[(-0.24, 0.06), (-0.10, 0.02), (-0.08, 0.14), (-0.22, 0.18)]).iter().map(|p| *p + vec2(0.125 * i as f32, 0.0)).collect::<Line>(), 0.02, gold);
            }
            d.lay(&poly(&[(-0.30, -0.46), (0.28, -0.46), (0.22, -0.24), (-0.24, -0.24)]), 0.02, gold);
        }
        Sign::Plate => {
            d.lay(&poly(&[(-0.24, -0.44), (0.24, -0.44), (0.32, 0.02), (0.46, 0.34), (0.22, 0.44), (0.0, 0.32), (-0.22, 0.44), (-0.46, 0.34), (-0.32, 0.02)]), 0.0, iron);
            d.lay(&poly(&[(0.0, -0.44), (0.24, -0.44), (0.32, 0.02), (0.46, 0.34), (0.22, 0.44), (0.0, 0.32)]), 0.02, card(0x6E7686));
            d.lay(&poly(&[(0.0, -0.30), (0.10, 0.02), (0.0, 0.20), (-0.10, 0.02)]), 0.04, gold);
        }
        Sign::Pad => {
            for (i, c) in [(0, 0x6E7686u32), (1, 0x9AA3B2), (2, 0xC2C9D4)] {
                let k = 1.0 - 0.26 * i as f32;
                d.lay(&poly(&[(-0.46 * k, -0.26), (0.46 * k, -0.26), (0.40 * k, 0.12 * k + 0.05), (0.12 * k, 0.40 * k), (-0.22 * k, 0.34 * k), (-0.44 * k, 0.10 * k)]).iter().map(|p| *p + vec2(0.0, 0.10 * i as f32)).collect::<Line>(), 0.02 * i as f32, card(c));
            }
            d.lay(&poly(&[(0.10, 0.42), (0.40, 0.26), (0.52, 0.60)]), 0.05, gold);
        }
        Sign::Helm => {
            d.lay(&poly(&[(-0.34, -0.40), (0.34, -0.40), (0.38, 0.02), (0.26, 0.32), (0.0, 0.44), (-0.26, 0.32), (-0.38, 0.02)]), 0.0, iron);
            d.lay(&poly(&[(-0.24, -0.02), (0.24, -0.02), (0.20, 0.10), (-0.20, 0.10)]), 0.02, dark);
            d.lay(&poly(&[(-0.05, -0.40), (0.05, -0.40), (0.07, 0.02), (-0.07, 0.02)]), 0.03, dark);
            for s in [-1.0f32, 1.0] {
                d.lay(&poly(&[(0.30 * s, 0.10), (0.36 * s, 0.24), (0.62 * s, 0.52), (0.56 * s, 0.14)]), 0.02, bone);
            }
        }
        Sign::Cape => {
            d.lay(&poly(&[(-0.44, -0.46), (-0.26, -0.36), (-0.12, -0.48), (0.04, -0.36), (0.20, -0.48), (0.32, -0.36), (0.48, -0.44), (0.24, 0.40), (-0.22, 0.40)]), 0.0, red.of(Stuff::Cloth));
            d.lay(&poly(&[(-0.02, -0.38), (0.04, -0.36), (0.20, -0.48), (0.10, 0.36), (0.0, 0.36)]), 0.02, card(0x8E1E1A).of(Stuff::Cloth));
            d.lay(&poly(&[(-0.26, 0.34), (0.28, 0.34), (0.22, 0.48), (-0.20, 0.48)]), 0.03, gold);
        }
        Sign::Sword => d.on(lay(0.0, 0.0).turn(-0.7), |d| {
            d.lay(&poly(&[(-0.07, -0.18), (0.07, -0.18), (0.08, 0.46), (0.0, 0.62), (-0.08, 0.46)]), 0.0, iron);
            d.lay(&poly(&[(0.0, -0.18), (0.07, -0.18), (0.08, 0.46), (0.0, 0.62)]), 0.02, card(0xD6DCE6));
            d.lay(&poly(&[(-0.26, -0.26), (0.26, -0.26), (0.30, -0.14), (-0.30, -0.14)]), 0.03, gold);
            d.lay(&poly(&[(-0.05, -0.54), (0.05, -0.54), (0.05, -0.24), (-0.05, -0.24)]), 0.02, wood);
            d.lay(&grown_star(0.09, 6), 0.03, gold).lay(&disc(0.001, 3), 0.0, gold);
        }),
        Sign::Axe => d.on(lay(0.0, 0.0).turn(-0.5), |d| {
            d.lay(&poly(&[(-0.05, -0.56), (0.05, -0.56), (0.05, 0.50), (-0.05, 0.50)]), 0.0, wood);
            for s in [-1.0f32, 1.0] {
                d.lay(&poly(&[(0.04 * s, 0.12), (0.34 * s, -0.04), (0.44 * s, 0.24), (0.34 * s, 0.54), (0.04 * s, 0.38)]), 0.02, iron);
                d.lay(&poly(&[(0.34 * s, -0.04), (0.44 * s, 0.24), (0.34 * s, 0.54), (0.33 * s, 0.24)]), 0.03, card(0xD6DCE6));
            }
        }),
        Sign::Dagger => {
            for (x, a) in [(-0.12f32, 0.55f32), (0.12, -0.55)] {
                d.on(lay(x, 0.0).turn(a).z(if a > 0.0 { 0.0 } else { 0.06 }), |d| {
                    d.lay(&poly(&[(-0.07, -0.10), (0.06, -0.10), (0.10, 0.22), (0.02, 0.54), (-0.06, 0.24)]), 0.0, iron);
                    d.lay(&poly(&[(-0.16, -0.18), (0.16, -0.18), (0.16, -0.08), (-0.16, -0.08)]), 0.02, gold);
                    d.lay(&poly(&[(-0.05, -0.46), (0.05, -0.46), (0.05, -0.16), (-0.05, -0.16)]), 0.01, dark);
                });
            }
        }
        Sign::Staff => d.on(lay(0.0, 0.0).turn(-0.35), |d| {
            d.lay(&poly(&[(-0.045, -0.60), (0.045, -0.60), (0.045, 0.24), (-0.045, 0.24)]), 0.0, wood);
            for s in [-1.0f32, 1.0] {
                d.lay(&poly(&[(0.02 * s, 0.16), (0.24 * s, 0.30), (0.22 * s, 0.52), (0.10 * s, 0.66), (0.14 * s, 0.42), (0.02 * s, 0.30)]), 0.02, wood);
            }
            d.lay(&poly(&[(0.0, 0.26), (0.11, 0.42), (0.0, 0.62), (-0.11, 0.42)]), 0.03, card(0x5AD0FF).glow(0.6));
        }),
        Sign::Bow => {
            let bow = curve(&[vec2(0.10, -0.56), vec2(0.34, -0.26), vec2(0.38, 0.0), vec2(0.34, 0.26), vec2(0.10, 0.56)], 4);
            d.lay(&strip(&bow, 0.08, 0.08), 0.0, wood);
            d.lay(&strip(&[vec2(0.10, -0.54), vec2(-0.16, 0.0), vec2(0.10, 0.54)], 0.018, 0.018), 0.01, bone);
            d.lay(&strip(&[vec2(-0.16, 0.0), vec2(0.54, 0.0)], 0.04, 0.04), 0.02, dark);
            d.lay(&poly(&[(0.50, -0.10), (0.74, 0.0), (0.50, 0.10)]), 0.03, iron);
        }
        Sign::Fist => {
            d.lay(&poly(&[(-0.18, -0.46), (0.18, -0.46), (0.22, -0.16), (0.40, -0.10), (0.42, 0.26), (0.30, 0.34), (-0.34, 0.34), (-0.42, 0.20), (-0.38, -0.08), (-0.22, -0.18)]), 0.0, card(0xC98A5E));
            for i in 0..4 {
                d.lay(&poly(&[(-0.38, 0.06), (-0.22, 0.04), (-0.20, 0.30), (-0.34, 0.32)]).iter().map(|p| *p + vec2(0.19 * i as f32, 0.0)).collect::<Line>(), 0.02, card(0xE0A67A));
            }
            d.lay(&poly(&[(-0.22, -0.50), (0.22, -0.50), (0.24, -0.28), (-0.22, -0.28)]), 0.03, red);
        }
        Sign::Hammer => d.on(lay(0.0, 0.0).turn(-0.5), |d| {
            d.lay(&poly(&[(-0.05, -0.56), (0.05, -0.56), (0.05, 0.30), (-0.05, 0.30)]), 0.0, wood);
            d.lay(&poly(&[(-0.36, 0.16), (0.26, 0.16), (0.42, 0.30), (0.26, 0.48), (-0.36, 0.48)]), 0.02, iron);
            d.lay(&poly(&[(-0.40, 0.12), (-0.24, 0.12), (-0.24, 0.52), (-0.40, 0.52)]), 0.03, card(0x6E7686));
        }),
        Sign::Pick => d.on(lay(0.0, 0.0).turn(-0.4), |d| {
            d.lay(&poly(&[(-0.05, -0.56), (0.05, -0.56), (0.05, 0.42), (-0.05, 0.42)]), 0.0, wood);
            d.lay(&poly(&[(-0.60, 0.12), (-0.26, 0.40), (0.0, 0.48), (0.26, 0.40), (0.60, 0.12), (0.24, 0.26), (0.0, 0.30), (-0.24, 0.26)]), 0.02, iron);
        }),
        Sign::Tree => {
            d.lay(&poly(&[(-0.07, -0.50), (0.07, -0.50), (0.05, -0.20), (-0.05, -0.20)]), 0.0, wood);
            for i in 0..3 {
                let (w, y) = (0.42 - 0.10 * i as f32, -0.26 + 0.24 * i as f32);
                d.lay(&poly(&[(-w, y), (0.0, y + 0.08), (w, y), (0.0, y + 0.42)]), 0.02 * i as f32, card(if i % 2 == 0 { 0x2E6A4A } else { 0x4A8A58 }));
            }
        }
        Sign::House => {
            d.lay(&poly(&[(-0.34, -0.44), (0.34, -0.44), (0.34, 0.06), (-0.34, 0.06)]), 0.0, bone);
            d.lay(&poly(&[(-0.08, -0.44), (0.12, -0.44), (0.12, -0.10), (-0.08, -0.10)]), 0.02, wood);
            d.lay(&poly(&[(-0.50, 0.02), (0.50, 0.02), (0.0, 0.50)]), 0.03, red);
        }
        Sign::Coin => {
            for (x, y, z) in [(-0.20f32, -0.16f32, 0.0f32), (0.20, -0.12, 0.03), (0.0, 0.14, 0.06)] {
                d.on(lay(x, y).z(z), |d| {
                    d.lay(&disc(0.27, 14), 0.0, card(0xB9801E));
                    d.lay(&disc(0.21, 12), 0.01, gold.glow(0.15));
                    d.lay(&poly(&[(0.0, -0.11), (0.09, 0.0), (0.0, 0.11), (-0.09, 0.0)]), 0.02, card(0xB9801E));
                });
            }
        }
        Sign::Meat => {
            d.lay(&poly(&[(-0.50, -0.42), (-0.38, -0.50), (0.02, -0.12), (-0.10, -0.02)]), 0.0, bone);
            let mut rng = Rng::new(0.4, 5);
            d.lay(&super::paper::moved(&blob(&mut rng, 0.34, 0.27, 12, 0.10), vec2(0.14, 0.12)), 0.02, card(0xA2482A));
            d.lay(&super::paper::moved(&blob(&mut rng, 0.20, 0.13, 10, 0.10), vec2(0.10, 0.18)), 0.03, card(0xD07A4A));
        }
        Sign::Flame => {
            for (k, c) in [(1.0f32, 0xD23A1Eu32), (0.68, 0xF28A2A), (0.38, 0xFFE08A)] {
                d.lay(&poly(&[(-0.24 * k, -0.46), (0.24 * k, -0.46), (0.40 * k, -0.12 - 0.2 * (1.0 - k)), (0.24 * k, 0.22 * k - 0.2 * (1.0 - k)), (0.14 * k, 0.02 * k - 0.2 * (1.0 - k)), (0.0, 0.58 * k - 0.24 * (1.0 - k)), (-0.18 * k, 0.12 * k - 0.2 * (1.0 - k)), (-0.28 * k, 0.24 * k - 0.2 * (1.0 - k)), (-0.38 * k, -0.14 - 0.2 * (1.0 - k))]), 0.02 * (1.0 - k) * 3.0, card(c).glow(0.35));
            }
        }
        Sign::Heart => {
            let l = curve(&[vec2(0.0, -0.44), vec2(0.38, 0.0), vec2(0.42, 0.26), vec2(0.20, 0.42), vec2(0.0, 0.22), vec2(-0.20, 0.42), vec2(-0.42, 0.26), vec2(-0.38, 0.0), vec2(0.0, -0.44)], 3);
            d.lay(&l[..l.len() - 1], 0.0, red);
            d.lay(&poly(&[(-0.30, 0.14), (-0.20, 0.30), (-0.06, 0.20), (-0.16, 0.06)]), 0.02, card(0xF0806E));
        }
        Sign::Skull => {
            d.lay(&poly(&[(-0.20, -0.44), (0.20, -0.44), (0.22, -0.18), (0.40, -0.02), (0.38, 0.28), (0.18, 0.46), (-0.18, 0.46), (-0.38, 0.28), (-0.40, -0.02), (-0.22, -0.18)]), 0.0, bone);
            for s in [-1.0f32, 1.0] {
                d.lay(&poly(&[(0.08 * s, 0.0), (0.28 * s, 0.06), (0.24 * s, 0.22), (0.08 * s, 0.14)]), 0.02, dark);
            }
            d.lay(&poly(&[(-0.05, -0.12), (0.05, -0.12), (0.0, 0.0)]), 0.02, dark);
            for x in [-0.10f32, 0.0, 0.10] {
                d.lay(&strip(&[vec2(x, -0.44), vec2(x, -0.26)], 0.025, 0.025), 0.02, dark);
            }
        }
        Sign::Crown => {
            d.lay(&poly(&[(-0.42, -0.34), (0.42, -0.34), (0.50, 0.30), (0.24, 0.02), (0.0, 0.46), (-0.24, 0.02), (-0.50, 0.30)]), 0.0, gold.glow(0.12));
            d.lay(&poly(&[(-0.44, -0.40), (0.44, -0.40), (0.42, -0.22), (-0.42, -0.22)]), 0.02, card(0xB9801E));
            for (x, c) in [(-0.24f32, 0xD23A2Au32), (0.0, 0x3A8AD0), (0.24, 0xD23A2A)] {
                d.lay(&poly(&[(x, -0.18), (x + 0.07, -0.08), (x, 0.02), (x - 0.07, -0.08)]), 0.03, card(c));
            }
        }
        Sign::Claw => {
            for i in 0..3 {
                let x = -0.26 + 0.26 * i as f32;
                d.lay(&strip(&curve(&[vec2(x + 0.18, 0.50), vec2(x + 0.02, 0.06), vec2(x - 0.16, -0.50)], 4), 0.02, 0.02).iter().enumerate().map(|(k, p)| *p + vec2(if k < 9 { 0.07 } else { -0.03 }, 0.0) * (1.0 - (p.y * 1.7).powi(2)).max(0.0)).collect::<Line>(), 0.0, red);
            }
        }
        Sign::Cage => {
            for i in 0..5 {
                let x = -0.32 + 0.16 * i as f32;
                d.lay(&strip(&[vec2(x, -0.40), vec2(x, 0.34)], 0.05, 0.05), 0.0, iron);
            }
            for y in [-0.42f32, 0.36] {
                d.lay(&poly(&[(-0.42, y - 0.06), (0.42, y - 0.06), (0.42, y + 0.06), (-0.42, y + 0.06)]), 0.02, dark);
            }
            d.lay(&poly(&[(-0.10, -0.16), (0.10, -0.16), (0.10, 0.06), (-0.10, 0.06)]), 0.04, gold);
        }
        Sign::Wheel => {
            d.lay_open(&disc(0.46, 16), &[disc(0.35, 16)], 0.0, wood);
            for i in 0..4 {
                let a = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4) * 0.40;
                d.lay(&strip(&[-a, a], 0.06, 0.06), 0.01 + 0.004 * i as f32, wood.shade(0.1));
            }
            d.lay(&disc(0.11, 8), 0.04, iron);
        }
        Sign::Map => {
            let mut rng = Rng::new(0.7, 5);
            d.lay(&super::paper::torn(&poly(&[(-0.50, -0.34), (0.48, -0.40), (0.50, 0.32), (-0.46, 0.40)]), &mut rng, 0.05), 0.0, card(0xDCC48E));
            d.lay(&poly(&[(-0.10, -0.12), (0.34, -0.12), (0.12, 0.26)]), 0.02, card(0x6A5A4A));
            for i in 0..4 {
                let x = -0.40 + 0.11 * i as f32;
                d.lay(&strip(&[vec2(x, -0.20 + 0.03 * i as f32), vec2(x + 0.06, -0.17 + 0.03 * i as f32)], 0.04, 0.04), 0.02, red);
            }
            for a in [0.7f32, -0.7] {
                d.on(lay(0.12, 0.28).turn(a), |d| {
                    d.lay(&poly(&[(-0.13, -0.03), (0.13, -0.03), (0.13, 0.03), (-0.13, 0.03)]), 0.03, red);
                });
            }
        }
        Sign::Bell => {
            d.lay(&disc(0.10, 8).iter().map(|p| *p + vec2(0.0, -0.42)).collect::<Line>(), 0.0, dark);
            d.lay(&poly(&[(-0.44, -0.38), (0.44, -0.38), (0.30, -0.18), (0.24, 0.22), (0.10, 0.40), (-0.10, 0.40), (-0.24, 0.22), (-0.30, -0.18)]), 0.02, gold);
            d.lay(&poly(&[(-0.30, -0.18), (0.30, -0.18), (0.32, -0.08), (-0.32, -0.08)]), 0.04, card(0xB9801E));
        }
        Sign::Note => {
            for (x, y) in [(-0.24f32, -0.34f32), (0.24, -0.24)] {
                d.on(lay(x, y).turn(0.4), |d| {
                    d.lay(&grown(&disc(0.15, 10), 1.25, 0.9), 0.0, dark);
                });
                d.lay(&poly(&[(x + 0.08, y), (x + 0.15, y), (x + 0.15, y + 0.72), (x + 0.08, y + 0.72)]), 0.0, dark);
            }
            d.lay(&poly(&[(-0.16, 0.26), (0.39, 0.36), (0.39, 0.52), (-0.16, 0.42)]), 0.02, dark);
        }
        Sign::Ask => {
            let hook = curve(&[vec2(-0.22, 0.18), vec2(-0.12, 0.42), vec2(0.14, 0.42), vec2(0.22, 0.20), vec2(0.04, 0.0), vec2(0.0, -0.18)], 4);
            d.lay(&strip(&hook, 0.15, 0.13), 0.0, red);
            d.lay(&poly(&[(-0.02, -0.46), (0.08, -0.36), (-0.02, -0.26), (-0.12, -0.36)]), 0.0, red);
        }
        Sign::Shout => {
            d.lay(&poly(&[(-0.05, -0.18), (0.06, -0.18), (0.16, 0.50), (-0.14, 0.46)]), 0.0, red);
            d.lay(&poly(&[(0.0, -0.48), (0.11, -0.37), (0.0, -0.26), (-0.11, -0.37)]), 0.0, red);
        }
        Sign::Dots => {
            for x in [-0.28f32, 0.0, 0.28] {
                d.lay(&poly(&[(x, -0.11), (x + 0.11, 0.0), (x, 0.11), (x - 0.11, 0.0)]), 0.0, dark);
            }
        }
        Sign::Star => {
            d.lay(&star(0.50, 0.21, 5), 0.0, gold.glow(0.25));
            d.lay(&star(0.26, 0.11, 5), 0.02, bone);
        }
        Sign::Road => {
            d.lay(&poly(&[(-0.42, -0.46), (0.16, -0.46), (0.24, -0.10), (-0.02, 0.10), (0.16, 0.30), (0.10, 0.46), (0.0, 0.46), (0.02, 0.32), (-0.20, 0.10), (0.02, -0.12)]), 0.0, card(0xB08A5A));
            d.lay(&poly(&[(0.10, 0.22), (0.62, 0.22), (0.36, 0.60)]), -0.02, card(0x5A6478));
        }
    }
}

fn grown(l: &[Vec2], x: f32, y: f32) -> Line {
    super::paper::grown(l, x, y)
}

fn grown_star(r: f32, n: usize) -> Line {
    super::paper::moved(&star(r, r * 0.7, n), vec2(0.0, -0.56))
}

/// The scrap of paper around a picture. A shout has points like a comet, its tail shows who said it.
fn scrap(rng: &mut Rng, loud: bool) -> Desk {
    let mut d = Desk::new(0.02);
    let line = |k: f32, rng: &mut Rng| -> Line {
        let l = if loud { star(0.98 * k, 0.72 * k, 11) } else { teeth(&grown(&disc(0.74 * k, 14), 1.10, 1.0), 0.30, 0.07, 0.02, rng) };
        grown(&l, 1.0, 0.92)
    };
    d.lay(&poly(&[(-0.34, -0.40), (0.04, -0.52), (-0.60, -1.22)]), -0.02, card(0x1E1A22));
    d.lay(&line(1.08, rng), 0.0, card(0x1E1A22));
    d.lay(&poly(&[(-0.28, -0.44), (0.0, -0.52), (-0.50, -1.06)]), 0.03, Paint::new([0.96, 0.93, 0.85]).of(Stuff::Card));
    d.lay(&line(0.98, rng), 0.03, Paint::new([0.96, 0.93, 0.85]).of(Stuff::Card));
    d
}

/// All bubbles and cards, cut when somebody needs them for the first time.
pub struct Signs {
    bubbles: Vec<Option<Arc<Model>>>,
    cards: Vec<Option<Arc<Model>>>,
    rng: Rng,
}

impl Signs {
    pub fn new(seed: f32) -> Self {
        Self { bubbles: vec![None; SIGNS.len() * 2], cards: vec![None; SIGNS.len()], rng: Rng::new(seed, 0x519) }
    }

    pub fn bubble(&mut self, s: Sign, loud: bool) -> Arc<Model> {
        let i = s as usize * 2 + usize::from(loud);
        if self.bubbles[i].is_none() {
            let mut d = scrap(&mut self.rng, loud);
            d.on(lay(0.0, 0.0).size(0.86).z(0.07), |d| picture(d, s));
            self.bubbles[i] = Some(d.done());
        }
        self.bubbles[i].clone().unwrap_or_default()
    }

    /// Only the picture: something he wins, on its way to him.
    pub fn card(&mut self, s: Sign) -> Arc<Model> {
        let i = s as usize;
        if self.cards[i].is_none() {
            let mut d = Desk::new(0.03);
            d.on(lay(0.0, 0.0), |d| picture(d, s));
            self.cards[i] = Some(d.done());
        }
        self.cards[i].clone().unwrap_or_default()
    }
}

/// A bubble that pops up over somebody's head and folds away again.
pub struct Bubble {
    pub who: usize,
    pub model: Arc<Model>,
    pub since: f32,
    pub long: f32,
    pub open: Spring,
    pub at: Vec2,
    pub loud: bool,
    /// On which side of the head it stands.
    pub side: f32,
}

impl Bubble {
    pub fn step(&mut self, dt: f32) {
        self.since += dt;
        self.open.step(f32::from(u8::from(self.since < self.long)), 3.4, 0.42, dt);
    }

    pub fn gone(&self) -> bool {
        self.since > self.long + 0.35
    }

    pub fn draw(&self, film: &mut Film, z: f32, pulse: f32) {
        let k = self.open.x.max(0.0);
        if k < 0.02 {
            return;
        }
        let shake = if self.loud { 0.05 * (self.since * 41.0).sin() * (1.0 - smoothstep(0.1, 0.5, self.since)) } else { 0.0 };
        let size = 0.60 * k * (1.0 + 0.06 * pulse);
        let q = Quat::about(v3(0.0, 0.0, 1.0), shake + (1.0 - k) * 0.6 * self.side);
        let place = Place::stretched(v3(self.at.x + 0.62 * self.side, self.at.y + 0.95, z), q, v3(size, size, 1.0));
        // The tail points down to the left: turned around, but never the picture mirrored.
        film.put(&self.model, &place, &Tone { glow: 1.0, ..Tone::default() });
    }
}

