//! People and animals of the voyage. Everyone shares one small skeleton: poses only say where hands,
//! feet and hips should go, springs and inverse kinematics do the moving.

use egui::{vec2, Vec2};

use crate::progress_bar::audio::BarAudio;
use crate::progress_bar::scene::rng::{ease, hash, noise1, Spring};
use crate::tale::canvas::{dim, ink, mix_ink, shine, Art, Canvas, Ink};
use crate::tale::cloth::{Chain, Pull};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Captain,
    Sailor,
    PirateBoss,
    Pirate,
    Bones,
    Islander,
    Girl,
    Keeper,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pose {
    Stand,
    Walk,
    /// Hands on the wheel, turned by this angle.
    Steer(f32),
    /// Braced against the storm.
    Brace,
    /// Sitting with a rod; how hard the line pulls.
    Fish(f32),
    Point,
    Wave,
    Cheer,
    Dance,
    /// How far the bellows are open, 0..1.
    Squeeze(f32),
    Tumble(f32),
    /// Holds a spyglass to the eye.
    Look,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prop {
    None,
    Accordion,
    Sabre,
    Spyglass,
    Torch,
}

struct Outfit {
    head: &'static [&'static str],
    neck: (i32, i32),
    /// Light, body, dark.
    coat: [Ink; 3],
    stripe: Option<Ink>,
    legs: Ink,
    boots: Ink,
    skin: Ink,
    peg: bool,
    tail: bool,
}

const CAPTAIN: [&str; 12] = [
    "...HHHHHH..",
    "..HHHggHHH.",
    ".HhhhhhhhHH",
    "GGGGGGGGGGG",
    ".HwwssssH..",
    "..wwssesse.",
    "..wwsssnnn.",
    "..wwbbwwww.",
    "..wwwwwwww.",
    "...wwwwwb..",
    "....wwwb...",
    ".....wb....",
];
/// What is left when the wind has taken the hat.
const BARE: [&str; 12] = [
    "...........",
    "...........",
    "....w..w...",
    "...ssswss..",
    "..wsssssss.",
    "..wwssesse.",
    "..wwsssnnn.",
    "..wwbbwwww.",
    "..wwwwwwww.",
    "...wwwwwb..",
    "....wwwb...",
    ".....wb....",
];
const SAILOR: [&str; 9] = [
    "...rrrr..",
    "..rrRrrr.",
    ".rrrrrrr.",
    "rrsssssss",
    "R.dssesse",
    "..dssssn.",
    "..dsssss.",
    "...sssm..",
    "....ss...",
];
const PIRATE_BOSS: [&str; 13] = [
    "....KKKK.....",
    "..KKKwwKKK...",
    ".KKKKwwKKKKK.",
    "KKKKKKKKKKKKK",
    ".KKkkkkkkkKK.",
    "...ddssssd...",
    "...dKKssese..",
    "...dsssssnn..",
    "...ooossooo..",
    "...oooooooo..",
    "....oooooo...",
    ".....oooo....",
    "......oo.....",
];
const PIRATE: [&str; 9] = [
    "...kkkk..",
    "..kkwkkk.",
    ".kkkkkkk.",
    "kksssssss",
    "k.sKKsse.",
    "..ssssnn.",
    "..dsssdd.",
    "...dddd..",
    "....dd...",
];
const BONES: [&str; 9] = [
    "..wwwww..",
    ".wwwwwww.",
    ".wwwwwww.",
    ".wKKwKKw.",
    ".wKewKew.",
    ".wwwKwww.",
    "..wwwww..",
    "..wKwKw..",
    "...www...",
];
const ISLANDER: [&str; 10] = [
    "....yy....",
    "...yyyy...",
    "..yYYYYy..",
    "yyyyyyyyyy",
    ".ddsssss..",
    ".ddsseses.",
    "..dssssn..",
    "...sssm...",
    "...ssss...",
    "....ss....",
];
const GIRL: [&str; 11] = [
    "...dddd...",
    "..ddddpp..",
    ".ddddppp..",
    ".dddddpss.",
    ".ddssssss.",
    ".ddssesse.",
    ".ddssssn..",
    ".dddssm...",
    ".dd.sss...",
    ".dd..s....",
    "..d.......",
];
const KEEPER: [&str; 12] = [
    "....YYYY...",
    "...YyyyyY..",
    "..YyyyyyyY.",
    ".YYYYYYYYYY",
    "YY.wsssss..",
    "...wssesse.",
    "...wsssnn..",
    "..wwwwwwww.",
    "..wwwwwwww.",
    "...wwwwww..",
    "....wwww...",
    ".....ww....",
];

fn outfit(who: Who) -> Outfit {
    let skin = ink(246, 190, 148);
    let base = |head, neck, coat| Outfit { head, neck, coat, stripe: None, legs: ink(74, 82, 112), boots: ink(50, 38, 44), skin, peg: false, tail: false };
    match who {
        Who::Captain => Outfit {
            legs: ink(222, 208, 184),
            peg: true,
            tail: true,
            ..base(&CAPTAIN, (5, 9), [ink(92, 124, 190), ink(54, 78, 142), ink(32, 46, 92)])
        },
        Who::Sailor => Outfit { stripe: Some(ink(70, 110, 180)), ..base(&SAILOR, (4, 8), [ink(250, 246, 236), ink(232, 226, 220), ink(178, 176, 190)]) },
        Who::PirateBoss => Outfit {
            legs: ink(70, 58, 66),
            tail: true,
            peg: true,
            ..base(&PIRATE_BOSS, (6, 9), [ink(196, 62, 58), ink(142, 34, 46), ink(84, 20, 38)])
        },
        Who::Pirate => Outfit { stripe: Some(ink(52, 46, 60)), legs: ink(96, 74, 62), ..base(&PIRATE, (4, 8), [ink(224, 212, 200), ink(196, 180, 172), ink(134, 120, 126)]) },
        Who::Bones => Outfit {
            legs: ink(206, 226, 206),
            boots: ink(160, 190, 172),
            skin: ink(226, 240, 222),
            ..base(&BONES, (4, 8), [ink(120, 170, 156), ink(84, 132, 124), ink(52, 92, 92)])
        },
        Who::Islander => Outfit { legs: ink(238, 210, 150), skin: ink(192, 124, 86), boots: ink(192, 124, 86), ..base(&ISLANDER, (5, 9), [ink(255, 150, 92), ink(230, 106, 74), ink(168, 66, 66)]) },
        Who::Girl => Outfit { legs: ink(190, 122, 84), skin: ink(192, 124, 86), boots: ink(190, 122, 84), ..base(&GIRL, (5, 9), [ink(126, 224, 204), ink(72, 182, 176), ink(40, 122, 136)]) },
        Who::Keeper => Outfit { legs: ink(66, 74, 96), tail: true, ..base(&KEEPER, (6, 9), [ink(255, 222, 96), ink(240, 184, 56), ink(178, 120, 42)]) },
    }
}

fn head_ink(who: Who, ch: u8, skin: Ink) -> Option<Ink> {
    Some(match (who, ch) {
        (_, b's') => skin,
        (_, b'n') => mix_ink(skin, ink(226, 100, 84), 0.45),
        (Who::Bones, b'e') => shine(150, 255, 190),
        (_, b'e') => ink(30, 26, 40),
        (_, b'm') => ink(170, 74, 70),
        (_, b'H') => ink(38, 54, 104),
        (_, b'h') => ink(66, 92, 156),
        (_, b'g' | b'G') => ink(255, 206, 92),
        (_, b'w') => ink(246, 244, 236),
        (_, b'b') => ink(200, 202, 214),
        (Who::Sailor, b'r') => ink(232, 76, 66),
        (_, b'R') => ink(178, 46, 54),
        (Who::Girl, b'd') => ink(56, 38, 52),
        (_, b'd') => ink(94, 58, 50),
        (_, b'p') => ink(255, 122, 160),
        (Who::Keeper, b'y') => ink(255, 220, 92),
        (Who::Keeper, b'Y') => ink(224, 164, 48),
        (_, b'y') => ink(248, 220, 140),
        (_, b'Y') => ink(206, 160, 92),
        (_, b'o') => ink(204, 84, 44),
        (_, b'K') => ink(26, 22, 34),
        (_, b'k') => ink(64, 54, 74),
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy, Default)]
struct Soft {
    x: Spring,
    y: Spring,
}

impl Soft {
    fn new(p: Vec2) -> Self {
        Self { x: Spring { x: p.x, v: 0.0 }, y: Spring { x: p.y, v: 0.0 } }
    }

    fn step(&mut self, to: Vec2, hz: f32, damping: f32, dt: f32) {
        self.x.step(to.x, hz, damping, dt);
        self.y.step(to.y, hz, damping, dt);
    }

    fn get(&self) -> Vec2 {
        vec2(self.x.x, self.y.x)
    }
}

/// A person, standing at a place its owner decides. Measures are in pixels, y points up.
#[derive(Debug, Clone)]
pub struct Person {
    pub who: Who,
    pub pose: Pose,
    pub prop: Prop,
    /// 1 looks to the right, -1 to the left.
    pub face: f32,
    hands: [Soft; 2],
    feet: [Soft; 2],
    hip: Soft,
    lean: Spring,
    nod: Spring,
    stride: f32,
    beats: u32,
    bounce: f32,
    pub time: f32,
    /// How far the head has jumped off its neck: a trick only skeletons can do.
    pub pop: f32,
    seed: f32,
    size: f32,
    /// Lost the hat.
    pub bare: bool,
    /// Something shines right through: only the bones can be seen.
    pub bones: bool,
}

impl Person {
    pub fn new(who: Who, seed: f32) -> Self {
        Self {
            who,
            pose: Pose::Stand,
            prop: Prop::None,
            face: 1.0,
            hands: [Soft::new(vec2(-3.0, 8.0)), Soft::new(vec2(3.0, 8.0))],
            feet: [Soft::new(vec2(-1.6, 0.0)), Soft::new(vec2(1.8, 0.0))],
            hip: Soft::new(vec2(0.0, 7.0)),
            lean: Spring::default(),
            nod: Spring::default(),
            stride: seed * 6.0,
            beats: (seed * 90.0) as u32,
            bounce: 0.0,
            time: seed * 50.0,
            pop: 0.0,
            seed,
            size: if who == Who::Girl { 0.86 } else { 1.0 },
            bare: false,
            bones: false,
        }
    }

    /// `walk` is how fast the feet move over the ground in pixels a second.
    pub fn step(&mut self, dt: f32, a: &BarAudio, walk: f32) {
        self.time += dt;
        self.stride += walk.abs() * dt * 0.42;
        if a.beat {
            self.beats = self.beats.wrapping_add(1);
            self.bounce = 1.0;
        }
        self.bounce *= (-dt / 0.13).exp();
        let t = self.time;
        let b = self.bounce;
        let odd = if self.beats.is_multiple_of(2) { 1.0 } else { -1.0 };
        let idle = noise1(t * 0.7 + self.seed * 20.0);
        // hips, lean, hand behind, hand in front, foot behind, foot in front, nod
        type Frame = (Vec2, f32, Vec2, Vec2, Vec2, Vec2, f32);
        let stand: Frame = (vec2(0.2 * idle, 7.2 - 0.5 * b), 0.02 * idle, vec2(-3.2, 6.4), vec2(3.0, 6.6), vec2(-1.7, 0.0), vec2(1.9, 1.3 * b), 0.4 * b);
        let (hip, lean, h0, h1, f0, f1, nod) = match self.pose {
            Pose::Stand => stand,
            Pose::Walk => {
                let (s, c) = self.stride.sin_cos();
                (vec2(0.0, 7.0 + 0.5 * (2.0 * self.stride).cos()), 0.10, vec2(4.2 * s, 7.2 + 0.8 * s.abs()), vec2(-4.2 * s, 7.2 + 0.8 * s.abs()), vec2(3.2 * c, (2.2 * -s).max(0.0)), vec2(-3.2 * c, (2.2 * s).max(0.0)), 0.0)
            }
            Pose::Steer(a) => {
                let grip = |k: f32| vec2(7.2 + 4.4 * (a + k).cos(), 9.0 + 4.4 * (a + k).sin());
                (vec2(0.6 * a.sin(), 7.0 - 0.5 * b), 0.08, grip(2.4), grip(0.9), vec2(-2.4, 0.0), vec2(2.2, 0.0), 0.3 * b)
            }
            Pose::Brace => (vec2(-0.6, 5.8), 0.26 + 0.06 * noise1(t * 3.0), vec2(1.6, 18.6), vec2(6.6, 9.4), vec2(-4.4, 0.0), vec2(3.6, 0.0), -0.6),
            Pose::Fish(pull) => {
                let w = 0.5 * noise1(t * 2.2);
                (vec2(-1.2 * pull, 1.8), -0.05 - 0.30 * pull, vec2(3.6 - 1.4 * pull, 6.6 + 2.0 * pull + w), vec2(5.4 - 1.8 * pull, 7.8 + 2.6 * pull + w), vec2(4.6, -3.6 + 0.6 * idle), vec2(5.6, -3.2 - 0.6 * idle), 0.5 * b)
            }
            Pose::Point => (vec2(0.4, 7.2), 0.10, vec2(-3.6, 7.2), vec2(9.6, 15.4 + 0.5 * idle), vec2(-2.4, 0.0), vec2(2.8, 0.0), 0.0),
            Pose::Wave => {
                let w = (t * 9.0 + self.seed * 9.0).sin();
                (vec2(0.0, 7.2 - 0.4 * b), 0.0, vec2(-3.2, 6.6), vec2(7.6 + 1.8 * w, 20.0 - 0.8 * w), vec2(-1.7, 0.0), vec2(1.9, 0.0), 0.3 * w)
            }
            Pose::Cheer => {
                let up = 3.4 * b;
                (vec2(0.0, 7.0 + up), 0.0, vec2(-7.4, 19.4 + up + idle), vec2(7.8, 19.8 + up - idle), vec2(-2.0, up * 0.8), vec2(2.2, up * 0.8), 0.5)
            }
            Pose::Dance => {
                let kick = b * 3.2;
                (
                    vec2(1.4 * odd * (0.4 + 0.6 * b), 6.7 - 0.9 * b),
                    0.12 * odd,
                    vec2(-6.6, 12.0 + 5.0 * odd),
                    vec2(6.8, 12.0 - 5.0 * odd),
                    vec2(-2.2 - if odd < 0.0 { kick } else { 0.0 }, if odd < 0.0 { kick } else { 0.0 }),
                    vec2(2.4 + if odd > 0.0 { kick } else { 0.0 }, if odd > 0.0 { kick } else { 0.0 }),
                    0.8 * odd * b,
                )
            }
            Pose::Squeeze(open) => {
                let e = open.clamp(0.0, 1.0);
                (vec2(0.7 * odd * b, 7.1 - 0.6 * b), 0.10 * (e - 0.5), vec2(-1.8 - 2.4 * e, 10.4), vec2(3.2 + 4.2 * e, 10.8 + 0.8 * e), vec2(-2.0, 0.0), vec2(2.2, 1.6 * b), 0.7 * b)
            }
            Pose::Tumble(k) => {
                let (s, c) = (k * 9.0).sin_cos();
                (vec2(0.0, 7.0), k * 5.0, vec2(-6.0 * c, 12.0 + 6.0 * s), vec2(6.0 * c, 12.0 - 6.0 * s), vec2(-4.0 * s, 3.0 * c), vec2(4.0 * s, -3.0 * c), 0.0)
            }
            Pose::Look => (vec2(0.4, 7.0), 0.05 + 0.03 * idle, vec2(-3.4, 8.4), vec2(8.6, 14.6 + 0.5 * idle), vec2(-2.0, 0.0), vec2(2.6, 0.0), 0.2 * b),
        };
        let quick = if matches!(self.pose, Pose::Walk | Pose::Dance | Pose::Cheer | Pose::Wave | Pose::Tumble(_)) { 7.5 } else { 4.0 };
        self.hip.step(hip, quick, 0.7, dt);
        self.lean.step(lean, if matches!(self.pose, Pose::Tumble(_)) { 12.0 } else { 2.6 }, 0.6, dt);
        self.nod.step(nod, 5.0, 0.6, dt);
        self.hands[0].step(h0, quick, 0.62, dt);
        self.hands[1].step(h1, quick, 0.62, dt);
        self.feet[0].step(f0, 9.0, 0.9, dt);
        self.feet[1].step(f1, 9.0, 0.9, dt);
    }

    /// Draws the person with its feet at `foot`; `up` is the direction it stands in.
    pub fn draw(&self, c: &mut Canvas, foot: Vec2, up: Vec2, wind: Vec2) {
        let who = if self.bones { Who::Bones } else { self.who };
        let o = outfit(who);
        let k = self.size;
        let side = vec2(-up.y, up.x) * self.face;
        let at = |p: Vec2| foot + (side * p.x + up * p.y) * k;
        let hip = self.hip.get();
        let (s, cs) = self.lean.x.sin_cos();
        let shoulder = hip + vec2(s, cs) * 7.4;
        let limb = |c: &mut Canvas, from: Vec2, to: Vec2, l: f32, bend: f32, r: (f32, f32), ink: Ink, end: Ink, share: f32| {
            let d = to - from;
            let len = d.length().clamp(0.5, 2.0 * l - 0.05);
            let to = from + d.normalized() * len;
            let h = (l * l - len * len * 0.25).max(0.0).sqrt() * bend;
            let n = d.normalized();
            let mid = (from + to) * 0.5 + vec2(-n.y, n.x) * h;
            c.limb(at(from), r.0 * k, at(mid), r.0 * k, |_, _| ink);
            c.limb(at(mid), r.0 * k, at(to), r.1 * k, |t, _| if t > share { end } else { ink });
        };
        let (dark, body, lit) = (o.coat[2], o.coat[1], o.coat[0]);
        let far = |c: Ink| dim(c, 0.72);
        let [h0, h1] = [self.hands[0].get(), self.hands[1].get()];
        let [f0, f1] = [self.feet[0].get(), self.feet[1].get()];
        limb(c, shoulder + vec2(-1.2, -0.6), h0, 4.3, -1.0, (1.35, 1.2), dark, far(o.skin), 0.62);
        if self.prop == Prop::Accordion {
            self.draw_accordion(c, at(h0), at(h1));
        }
        limb(c, hip + vec2(-0.8, 0.0), f0 + vec2(0.0, 0.9), 4.0, 1.0, (1.5, 1.4), far(o.legs), far(o.boots), 0.45);
        if o.peg {
            let knee = (hip + f1) * 0.5 + vec2(0.8, 0.4);
            c.limb(at(hip + vec2(0.8, 0.0)), 1.6 * k, at(knee), 1.4 * k, |_, _| o.legs);
            c.line(at(knee), at(f1), ink(190, 128, 82));
            c.line(at(knee + vec2(0.9, 0.0)), at(f1 + vec2(0.6, 0.0)), ink(150, 96, 64));
        } else {
            limb(c, hip + vec2(0.8, 0.0), f1 + vec2(0.0, 0.9), 4.0, 1.0, (1.55, 1.45), o.legs, o.boots, 0.45);
            c.limb(at(f1 + vec2(0.0, 0.7)), 1.1 * k, at(f1 + vec2(1.6, 0.6)), 0.9 * k, |_, _| o.boots);
        }
        // Coat: shoulders, waist and a skirt that blows in the wind.
        let across = vec2(cs, -s);
        let pts = [shoulder - across * 3.0, shoulder + across * 3.0, hip + across * 2.6 - vec2(0.0, 0.4), hip - across * 2.7 - vec2(0.0, 0.4)].map(at);
        let (left, right) = (at(shoulder - across * 3.0), at(shoulder + across * 3.0));
        let span = right - left;
        c.poly(&pts, |x, y| {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5) - left;
            let t = (p.x * span.x + p.y * span.y) / span.length_sq().max(0.1);
            if let Some(st) = o.stripe {
                let down = (p.x * -up.x + p.y * -up.y) / k;
                if (down as i32) % 3 == 1 {
                    return Some(st);
                }
            }
            Some(if t > 0.72 { lit } else if t < 0.30 { dark } else { body })
        });
        if o.tail {
            let blow = wind * 0.05;
            let sway = noise1(self.time * 6.0) * wind.length() * 0.012;
            let drop = 5.2 * k;
            let skirt = [at(hip - across * 2.8 + vec2(0.0, 0.8)), at(hip + across * 2.8 + vec2(0.0, 0.8))];
            let end = [skirt[0] - up * drop + blow + vec2(-0.6 * self.face, sway), skirt[1] - up * (drop - 0.8) + blow * 0.5];
            c.poly(&[skirt[0], skirt[1], end[1], end[0]], |x, y| {
                let t = (vec2(x as f32, y as f32) - skirt[0]).x * self.face;
                Some(if t > 4.0 { lit } else if t < 1.2 { dark } else { body })
            });
            // Buttons and belt.
            for i in 0..3 {
                let p = at(shoulder + across * 1.2 + (hip - shoulder) * (0.2 + 0.27 * i as f32));
                c.put(p.x as i32, p.y as i32, ink(255, 206, 92));
            }
        }
        let neck = at(shoulder + vec2(s, cs) * 0.6 + vec2(0.3 + 0.4 * self.nod.x, -0.4 * self.nod.x.abs() + self.pop));
        let art = Art::new(if self.bare && !self.bones { &BARE } else { o.head }, o.neck).flipped(self.face < 0.0);
        let blink = hash((self.time * 6.0) as i32 + (self.seed * 1000.0) as i32) > 0.965;
        c.art(neck.x.floor() as i32, neck.y.floor() as i32, &art, |ch| if blink && ch == b'e' && who != Who::Bones { Some(o.skin) } else { head_ink(who, ch, o.skin) });
        if self.bones && self.who == Who::Captain && !self.bare {
            draw_hat(c, neck + up * 7.6, 0.06 * self.face, self.face);
        }
        match self.prop {
            Prop::Sabre => {
                let h = at(h1);
                let d = (at(h1 + vec2(4.0, 6.0)) - h).normalized();
                c.line(h, h + d * 9.0, ink(226, 236, 246));
                c.line(h + vec2(-1.0, 0.0), h + vec2(1.0, 0.0), ink(255, 206, 92));
            }
            Prop::Spyglass => {
                let h = at(shoulder + vec2(4.0, 5.4));
                c.limb(h, 1.0, h + side * 7.0, 1.4, |t, _| if t > 0.85 || t < 0.1 { ink(255, 206, 92) } else { ink(112, 74, 58) });
            }
            Prop::Torch => {
                let h = at(h1);
                c.limb(h - up * 2.0, 0.8, h + up * 6.0, 1.1, |_, _| ink(126, 82, 58));
            }
            _ => {}
        }
        limb(c, shoulder + vec2(1.0, -0.8), h1, 4.4, -1.0, (1.45, 1.3), body, o.skin, 0.62);
    }

    /// Hand in front, on the screen, when standing at `foot`.
    pub fn hand(&self, foot: Vec2, up: Vec2) -> Vec2 {
        let side = vec2(-up.y, up.x) * self.face;
        let h = self.hands[1].get();
        foot + (side * h.x + up * h.y) * self.size
    }

    fn draw_accordion(&self, c: &mut Canvas, a: Vec2, b: Vec2) {
        let (a, b) = if a.x < b.x { (a, b) } else { (b, a) };
        let d = b - a;
        let folds = 7;
        for i in 0..folds {
            let (p, q) = (a + d * (i as f32 / folds as f32), a + d * ((i + 1) as f32 / folds as f32));
            let bump = if i % 2 == 0 { 4.4 } else { 3.6 };
            c.shape(&[p + vec2(0.0, -bump), q + vec2(0.0, -bump), q + vec2(0.0, bump), p + vec2(0.0, bump)], if i % 2 == 0 { ink(226, 66, 72) } else { ink(150, 34, 56) });
        }
        c.shape(&[a + vec2(-2.4, -4.4), a + vec2(0.4, -4.4), a + vec2(0.4, 4.4), a + vec2(-2.4, 4.4)], ink(70, 40, 50));
        c.shape(&[b + vec2(-0.4, -4.4), b + vec2(2.4, -4.4), b + vec2(2.4, 4.4), b + vec2(-0.4, 4.4)], ink(70, 40, 50));
        for i in 0..4 {
            c.put(b.x as i32 + 1, b.y as i32 - 3 + 2 * i, ink(250, 244, 230));
        }
    }
}

/// The captain's hat on its own; `turn` is its angle, `face` the way it looks.
pub fn draw_hat(c: &mut Canvas, at: Vec2, turn: f32, face: f32) {
    let (s, k) = turn.sin_cos();
    let q = |x: f32, y: f32| at + vec2(x * face * k + y * s, x * face * s - y * k);
    c.shape(&[q(-4.6, 0.4), q(-4.4, 2.0), q(-2.4, 4.4), q(1.8, 4.6), q(4.6, 2.8), q(5.4, 0.4)], ink(44, 58, 108));
    c.shape(&[q(-4.0, 1.8), q(-2.2, 4.4), q(1.6, 4.6), q(0.6, 3.4)], ink(74, 94, 156));
    c.limb(q(-5.4, 0.0), 0.7, q(5.4, 0.0), 0.7, |_, _| ink(255, 206, 92));
    c.disc(q(0.8, 2.8), 0.9, ink(255, 224, 120));
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Purr {
    Sit,
    Walk,
    Leap,
    Sleep,
    Dance,
    Scared,
}

/// The ship's cat. Lives on the ship, moves by itself, never does what it is told.
#[derive(Debug, Clone)]
pub struct Cat {
    /// Along the ship and above its waterline.
    pub at: Vec2,
    pub vel: Vec2,
    pub face: f32,
    pub mood: Purr,
    pub fish: Option<Ink>,
    /// Where it is looking, on the ship.
    pub eye_on: Vec2,
    pub color: [Ink; 3],
    tail: Chain,
    stride: f32,
    bob: f32,
    pub time: f32,
    look: f32,
}

const CAT_HEAD: [&str; 6] = ["o....o.", "oo..oo.", "oooooo.", "oeooeo.", "ooppoo.", ".wwww.."];
pub const GINGER: [Ink; 3] = [ink(250, 164, 78), ink(206, 104, 44), ink(255, 234, 200)];
/// The same cat, seen through.
pub const BONE_CAT: [Ink; 3] = [ink(222, 244, 226), ink(92, 146, 132), ink(250, 255, 246)];

impl Cat {
    pub fn new(at: Vec2, color: [Ink; 3]) -> Self {
        Self {
            at,
            vel: Vec2::ZERO,
            face: 1.0,
            mood: Purr::Sit,
            fish: None,
            eye_on: at + vec2(30.0, 0.0),
            color,
            tail: Chain::new(6, 1.9, Vec2::ZERO, vec2(-1.0, 0.0)),
            stride: 0.0,
            bob: 0.0,
            time: 0.0,
            look: 0.0,
        }
    }

    pub fn step(&mut self, dt: f32, a: &BarAudio) {
        self.time += dt;
        self.stride += self.vel.x.abs() * dt * 0.55;
        if a.beat {
            self.bob = 1.0;
        }
        self.bob *= (-dt / 0.14).exp();
        if self.vel.x.abs() > 2.0 {
            self.face = self.vel.x.signum();
        }
        ease(&mut self.look, ((self.eye_on.x - self.at.x) * self.face).clamp(-20.0, 20.0) / 20.0, 0.25, dt);
        // The tail lives in its own space and is put where the hips are when the cat is drawn.
        let want = match self.mood {
            Purr::Sit => vec2(-0.9, -0.5 - 0.3 * noise1(self.time)),
            Purr::Sleep => vec2(0.6, -0.1),
            Purr::Scared => vec2(-0.3, -1.0),
            Purr::Leap => vec2(-1.0, -0.2 + self.vel.y * 0.004),
            Purr::Walk | Purr::Dance => vec2(-0.6, -0.9 + 0.5 * self.bob),
        };
        self.tail.link = if self.mood == Purr::Scared { 1.7 } else { 1.9 };
        let pull = Pull { gravity: 30.0, rest: want.normalized(), stiff: 190.0, wind: vec2(26.0 * noise1(self.time * 1.9), 0.0), drag: 5.0, ..Default::default() };
        self.tail.step(dt.min(0.04), Vec2::ZERO, &pull, self.time);
    }

    /// `at` maps the cat's own space (forward, up) to the canvas.
    pub fn draw(&self, c: &mut Canvas, foot: Vec2, up: Vec2, dir: f32) {
        let side = vec2(-up.y, up.x) * self.face * dir;
        let at = |x: f32, y: f32| foot + side * x + up * y;
        let [body, stripe, belly] = self.color;
        let far = dim(body, 0.72);
        let b = self.bob;
        let leg = |c: &mut Canvas, from: Vec2, to: Vec2, ink: Ink| c.limb(from, 1.0, to, 0.85, |t, _| if t > 0.8 { belly } else { ink });
        let (s, k) = self.stride.sin_cos();
        let (hip, chest, head) = match self.mood {
            Purr::Sit => {
                let (hip, chest) = (at(-1.6, 2.2), at(1.4, 4.2 - 0.3 * b));
                leg(c, at(1.6, 3.0), at(1.9, 0.6), far);
                leg(c, at(2.4, 3.0), at(3.0, 0.6), body);
                (hip, chest, at(2.6, 7.8 - 0.7 * b))
            }
            Purr::Sleep => (at(-1.6, 1.8), at(1.6, 1.8), at(3.6, 2.2 + 0.3 * (self.time * 1.6).sin())),
            Purr::Scared => {
                for x in [-2.6, -1.4, 2.0, 3.2] {
                    leg(c, at(x * 0.9, 4.0), at(x * 1.15, 0.6), if x < 0.0 { far } else { body });
                }
                (at(-2.4, 5.0), at(2.4, 5.0), at(5.0, 6.6))
            }
            Purr::Leap => {
                let up = (self.vel.y * 0.02).clamp(-0.5, 0.5);
                leg(c, at(-3.0, 3.0 - up * 4.0), at(-6.0, 1.6 - up * 5.0), body);
                leg(c, at(3.0, 3.6 + up * 4.0), at(6.2, 3.0 + up * 6.0), body);
                (at(-2.6, 3.6 - up * 4.0), at(2.6, 4.0 + up * 4.0), at(5.6, 6.0 + up * 5.0))
            }
            Purr::Walk | Purr::Dance => {
                let hop = if self.mood == Purr::Dance { 1.6 * b } else { 0.0 };
                let (s, k) = if self.mood == Purr::Dance { (b * 0.8, 1.0) } else { (s, k) };
                leg(c, at(-2.6, 3.4 + hop), at(-2.8 - 2.0 * k, 0.6 + (s * 1.4).max(0.0)), far);
                leg(c, at(2.4, 3.4 + hop), at(2.2 + 2.0 * k, 0.6 + (-s * 1.4).max(0.0) + hop), far);
                leg(c, at(-2.4, 3.4 + hop), at(-2.4 + 2.0 * k, 0.6 + (-s * 1.4).max(0.0)), body);
                leg(c, at(2.6, 3.4 + hop), at(2.8 - 2.0 * k, 0.6 + (s * 1.4).max(0.0) + hop), body);
                (at(-2.6, 4.2 + hop), at(2.6, 4.4 + hop), at(5.4, 6.8 + hop - 0.4 * b))
            }
        };
        let fat = if self.mood == Purr::Scared { 1.5 } else { 0.9 };
        let root = hip - side * 1.2;
        let tail = |i: usize| root + vec2(self.tail.p[i].x * self.face * dir, self.tail.p[i].y);
        for i in 0..self.tail.p.len() - 1 {
            c.limb(tail(i), fat, tail(i + 1), fat * 0.9, |_, _| if i % 2 == 1 { stripe } else { body });
        }
        let len = (chest - hip).length().max(0.1);
        c.limb(hip, 2.5, chest, 2.2, |t, side_of| {
            let line = ((t * len * 0.62 + 0.4).fract() < 0.34) && side_of * self.face * dir < 0.35;
            if line { stripe } else if side_of * self.face * dir > 0.55 { belly } else { body }
        });
        // Head with ears, eyes and nose.
        let art = Art::new(&CAT_HEAD, (3, 4)).flipped(self.face * dir < 0.0);
        let sleepy = self.mood == Purr::Sleep || hash((self.time * 5.0) as i32) > 0.95;
        let nudge = (self.look * 0.8 * self.face * dir).round() as i32;
        c.art(head.x.floor() as i32 + nudge, head.y.floor() as i32, &art, |ch| {
            Some(match ch {
                b'o' => body,
                b'e' if sleepy => stripe,
                b'e' => ink(34, 40, 34),
                b'p' => ink(240, 130, 130),
                b'w' => belly,
                _ => return None,
            })
        });
        if let Some(f) = self.fish {
            let m = head + side * 3.0 + up * -1.0;
            c.limb(m - side * 0.5 + up * 2.0, 1.2, m - up * 2.5, 0.7, |_, s| if s > 0.0 { f } else { mix_ink(f, ink(255, 255, 255), 0.5) });
        }
    }
}
