//! The skeleton behind the double-bass kit. Every hit is known ahead of time, so the sticks travel,
//! wind up and land exactly on the beat instead of twitching after it.

use std::f32::consts::PI;

use super::actors::{CastFrame, HAIR, Layer, StageEvent, chase, sprite};
use super::director::{Cues, hash01, smoothstep};
use super::moves::on_beat;
use super::puppet::{Act, Puppet, wave};
use super::rig::{Affine, Skeleton, StrandFeel, V2, v2};

/// Things to hit, with the wrist position and the point under the stick, in canvas pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Drum {
    Hat,
    Ride,
    CrashL,
    CrashR,
    TomL,
    TomM,
    TomR,
    FloorL,
    FloorR,
}

/// Design units of `tools/stage-art/drummer.py` → canvas.
const fn u(x: f32, y: f32) -> V2 {
    v2((x - 580.0) * 0.335 + 686.0, (y - 952.0) * 0.335 + 1203.0)
}

impl Drum {
    /// Wrist and stick tip for the left (0) or right (1) hand.
    fn spot(self, hand: usize) -> (V2, V2) {
        match (self, hand) {
            (Drum::Hat, _) => (u(318.0, 474.0), u(128.0, 462.0)),
            (Drum::Ride, _) => (u(890.0, 474.0), u(1084.0, 466.0)),
            (Drum::CrashL, _) => (u(368.0, 440.0), u(262.0, 322.0)),
            (Drum::CrashR, _) => (u(812.0, 440.0), u(918.0, 322.0)),
            (Drum::TomL, _) => (u(330.0, 424.0), u(420.0, 526.0)),
            (Drum::TomM, 0) => (u(440.0, 436.0), u(556.0, 514.0)),
            (Drum::TomM, _) => (u(720.0, 436.0), u(604.0, 514.0)),
            (Drum::TomR, _) => (u(830.0, 424.0), u(740.0, 526.0)),
            (Drum::FloorL, _) => (u(300.0, 540.0), u(186.0, 650.0)),
            (Drum::FloorR, _) => (u(872.0, 540.0), u(988.0, 650.0)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Groove {
    Rest,
    /// Hi-hat eighths and a dry backbeat.
    Verse,
    /// Crash-riding with a heavy backbeat.
    Chorus,
    /// Both hands flat out.
    Blast,
    /// Building up on the floor toms: out there the sticks are in plain sight.
    Roll,
}

/// Sixteenths per bar.
const GRID: i32 = 16;

/// What a hand hits on a sixteenth, and how hard.
fn note(groove: Groove, fill: bool, crash: bool, hand: usize, step: i32) -> Option<(Drum, f32)> {
    let s = step.rem_euclid(GRID);
    let left = hand == 0;
    if crash && s == 0 && groove != Groove::Rest {
        return Some((if left { Drum::CrashL } else { Drum::CrashR }, 1.0));
    }
    if fill && s >= 8 && matches!(groove, Groove::Verse | Groove::Chorus | Groove::Blast) {
        // A run around the kit, hand over hand.
        let mine = s % 2 == i32::from(!left);
        let drum = match (s, left) {
            (8..=9, true) => Drum::TomL,
            (8..=9, false) => Drum::TomM,
            (10..=11, true) => Drum::TomM,
            (10..=13, false) => Drum::TomR,
            (12..=13, true) => Drum::TomL,
            (_, true) => Drum::FloorL,
            (_, false) => Drum::FloorR,
        };
        return mine.then_some((drum, 0.62 + 0.05 * (s - 8) as f32));
    }
    match (groove, left) {
        (Groove::Rest, _) => None,
        (Groove::Verse, true) => (s % 2 == 0).then_some((Drum::Hat, if s % 4 == 0 { 0.55 } else { 0.32 })),
        (Groove::Verse, false) => matches!(s, 4 | 12).then_some((Drum::TomM, 0.85)).or((s == 10).then_some((Drum::TomR, 0.4))),
        (Groove::Chorus, false) => (s % 4 == 0).then_some((if s % 8 == 0 { Drum::CrashR } else { Drum::Ride }, 0.90)),
        (Groove::Chorus, true) => matches!(s, 4 | 12).then_some((Drum::TomM, 1.0)).or(matches!(s, 0 | 8).then_some((Drum::Hat, 0.7))),
        (Groove::Blast, true) => (s % 4 == 2).then_some((Drum::TomM, 0.75)).or((s % 4 == 0).then_some((Drum::Hat, 0.6))),
        (Groove::Blast, false) => (s % 4 == 0).then_some((Drum::CrashR, 0.85)).or((s % 4 == 2).then_some((Drum::TomR, 0.6))),
        (Groove::Roll, _) => (s % 2 == i32::from(!left)).then_some((if left { Drum::FloorL } else { Drum::FloorR }, 0.95)),
    }
}

/// A plate on a stand, or a drum head: gets hit, rings out.
#[derive(Default, Clone, Copy)]
struct Ring {
    x: f32,
    v: f32,
}

impl Ring {
    fn step(&mut self, dt: f32, stiff: f32, damp: f32) {
        let n = (dt / 0.006).ceil().max(1.0);
        for _ in 0..n as usize {
            self.v += (-stiff * self.x - damp * self.v) * dt / n;
            self.x += self.v * dt / n;
        }
    }
}

pub struct Drummer {
    puppet: Puppet,
    hands: [usize; 2],
    /// `cyL cyR hat ride`, then `tomL tomR tomM flL flR kickL kickR`.
    plates: [(usize, Ring); 4],
    shells: [(usize, Ring); 7],
    groove: Groove,
    next_groove: Groove,
    bar: i32,
    last_step: [i32; 2],
    /// Smoothed wrist and stick tip per hand.
    at: [Option<(V2, V2)>; 2],
    kick_side: usize,
    lean: f32,
    zeal: f32,
    stand: f32,
    seed: u32,
}

impl Drummer {
    pub fn new(sk: Skeleton, seed: u32) -> Option<Drummer> {
        let b = |n: &str| sk.bone(n).map(|b| (b, Ring::default()));
        let plates = [b("cyL")?, b("cyR")?, b("hat")?, b("ride")?];
        let shells = [b("tomL")?, b("tomR")?, b("tomM")?, b("flL")?, b("flR")?, b("kickL")?, b("kickR")?];
        let hands = [sk.bone("haL")?, sk.bone("haR")?];
        Some(Drummer {
            puppet: Puppet::new(sk, 0.75)?, hands, plates, shells, seed,
            groove: Groove::Rest, next_groove: Groove::Rest, bar: i32::MIN, last_step: [i32::MIN; 2], at: [None; 2],
            kick_side: 0, lean: 0.0, zeal: 0.0, stand: 0.0,
        })
    }

    fn wanted(&self, cues: &Cues, bar: i32) -> Groove {
        if cues.omen > 0.10 {
            Groove::Roll
        } else if cues.energy < 0.16 {
            Groove::Rest
        } else if cues.eruption_env > 0.2 {
            Groove::Blast
        } else if cues.energy_slow.max(cues.energy * 0.9) < 0.60 {
            Groove::Verse
        } else if cues.loud > 0.8 && hash01(self.seed ^ (bar.div_euclid(4) as u32).wrapping_mul(77)) < 0.30 {
            Groove::Blast
        } else {
            Groove::Chorus
        }
    }

    fn note(&self, hand: usize, step: i32) -> Option<(Drum, f32)> {
        let bar = step.div_euclid(GRID);
        let groove = if bar > self.bar { self.next_groove } else { self.groove };
        let every = if groove == Groove::Verse { 8 } else { 4 };
        note(groove, bar.rem_euclid(every) == every - 1, bar.rem_euclid(every) == 0, hand, step)
    }

    fn strike(&mut self, drum: Drum, power: f32) {
        let (plate, shell) = match drum {
            Drum::CrashL => (Some((0, -1.0)), None),
            Drum::CrashR => (Some((1, 1.0)), None),
            Drum::Hat => (Some((2, -0.35)), None),
            Drum::Ride => (Some((3, 0.7)), None),
            Drum::TomL => (None, Some(0)),
            Drum::TomR => (None, Some(1)),
            Drum::TomM => (None, Some(2)),
            Drum::FloorL => (None, Some(3)),
            Drum::FloorR => (None, Some(4)),
        };
        if let Some((i, dir)) = plate {
            self.plates[i].1.v += 4.4 * power * dir;
        }
        if let Some(i) = shell {
            self.shells[i].1.v += 1.5 * power;
        }
    }

    pub fn step(&mut self, cues: &Cues, dt: f32, out: &mut CastFrame) {
        let b = cues.beat;
        let bar = (b / 4.0).floor() as i32;
        let wanted = self.wanted(cues, bar);
        let urgent = wanted != self.groove && (wanted == Groove::Rest || self.groove == Groove::Rest || wanted == Groove::Roll || cues.eruption_now);
        if bar != self.bar || urgent {
            self.groove = if urgent { wanted } else { self.next_groove };
            self.next_groove = wanted;
            self.bar = bar;
        }
        let playing = self.groove != Groove::Rest;
        chase(&mut self.zeal, if playing { 0.45 + 0.55 * cues.energy.max(cues.omen) } else { 0.0 }, dt, 0.18);
        // Jumps to his feet when the volcano goes off.
        let up = cues.eruption.map_or(0.0, |t| smoothstep(0.0, 0.25, t) * (1.0 - smoothstep(3.2, 4.4, t)));
        chase(&mut self.stand, up, dt, 0.08);

        let hit = on_beat(b);
        let g = self.zeal;
        chase(&mut self.lean, 0.05 * wave(b * 0.25) + 0.03 * wave(b * 0.5), dt, 0.1);
        // The build-up gets wilder while the band is still quiet.
        let bang = smoothstep(0.55, 0.9, cues.energy.max(0.45 + 0.45 * cues.omen));
        let body = Act {
            hop: 0.0,
            sway: 0.020 * wave(b * 0.25) * g,
            crouch: 0.006 + 0.014 * hit * g - 0.115 * self.stand,
            lean: 0.05 + (0.10 + 0.30 * bang) * hit * g,
            chest: self.lean * g + 0.02 * wave(b * 0.125) + 0.035 * cues.omen * wave(b * 2.0),
            head: -0.10 * bang + (0.16 + 0.85 * bang) * hit * g + 0.05 * wave(b * 0.125),
            jaw: 0.10 + 1.0 * g * (0.5 - 0.5 * hit) * bang + 0.8 * self.stand,
            ..Default::default()
        };
        self.puppet.apply(&body, v2(0.0, 0.0), Default::default());

        let s = b * (GRID / 4) as f32;
        let now = s.floor() as i32;
        for hand in 0..2 {
            let side = if hand == 0 { -1.0 } else { 1.0 };
            // Resting: hands low in front of the ribs, sticks up and out.
            let rest = {
                let c = 580.0 + side * 132.0;
                let breath = 4.0 * wave(b * 0.125 + 0.2 * side);
                (u(c, 486.0 + breath), u(c + side * 74.0, 356.0 + breath))
            };
            let last = (now - 23..=now).rev().find_map(|k| self.note(hand, k).map(|n| (k, n)));
            let next = (now + 1..now + 24).find_map(|k| self.note(hand, k).map(|n| (k, n)));
            if let Some((k, (drum, power))) = last {
                if self.last_step[hand] != k {
                    if self.last_step[hand] != i32::MIN && now - k < 2 {
                        self.strike(drum, power * g);
                        if power > 0.95 && cues.loud > 0.6 {
                            out.events.push(StageEvent::Shake(0.05));
                        }
                    }
                    self.last_step[hand] = k;
                }
            }
            let (wrist, tip) = match (last, next) {
                (Some((a, (from, _))), Some((z, (to, power)))) => {
                    // Long gaps are waited out hovering; the swing itself takes at most a beat.
                    let gap = (z - a) as f32;
                    let swing = gap.min(5.0);
                    let p = ((s - z as f32 + swing) / swing).clamp(0.0, 1.0);
                    let hover = if gap > swing { 0.22 * smoothstep(0.0, 1.5, s - a as f32) * (1.0 - p) } else { 0.0 };
                    let lift = (PI * p.powf(1.7)).sin().max(0.0) * (0.30 + 0.70 * power) * (swing / 4.0).min(1.0).powf(0.6) + hover;
                    let (f, t) = (from.spot(hand), to.spot(hand));
                    let q = smoothstep(0.0, 0.85, p);
                    let reach = lift * (0.55 + 0.45 * g);
                    (f.0.lerp(t.0, q) + v2(-side * 3.0, -26.0) * reach, f.1.lerp(t.1, q) + v2(side * 6.0, -66.0) * reach)
                }
                _ => rest,
            };
            let ready = smoothstep(0.05, 0.4, g);
            let shift = v2(0.0, -38.0 * self.stand);
            let goal = (rest.0.lerp(wrist, ready) + shift, rest.1.lerp(tip, ready) + shift * 0.4);
            let (w, t) = self.at[hand].get_or_insert(goal);
            let k = 1.0 - (-dt / 0.014f32).exp();
            *w = w.lerp(goal.0, k);
            *t = t.lerp(goal.1, k);
            let (w, t) = (*w, *t);
            self.grip(hand, w, t);
        }

        // The kit answers.
        if cues.kick_now && playing {
            self.kick_side = 1 - self.kick_side;
            self.shells[5 + self.kick_side].1.v += 1.6;
        }
        let (sk, pose) = (&self.puppet.sk, &mut self.puppet.pose);
        for (i, (bone, ring)) in self.plates.iter_mut().enumerate() {
            let (stiff, damp) = if i == 2 { (900.0, 16.0) } else { (260.0, 3.2) };
            ring.step(dt, stiff, damp);
            pose.turn(sk, *bone, ring.x.clamp(-0.5, 0.5));
        }
        for (i, (bone, ring)) in self.shells.iter_mut().enumerate() {
            ring.step(dt, 2_200.0, 26.0);
            let k = ring.x.clamp(-0.05, 0.08);
            let size = if i >= 5 { v2(1.0 + k, 1.0 + k) } else { v2(1.0 + 0.6 * k, 1.0 - k) };
            pose.turn_with(sk, *bone, 0.0, v2(0.0, if i >= 5 { 0.0 } else { 26.0 * k }), size);
        }
        let force = v2(40.0 * wave(b * 0.13), 120.0 + 260.0 * bang * g);
        self.puppet.swing_hair(dt, StrandFeel { force, max_bend: 0.6, ..HAIR });

        let mut s = sprite(&self.puppet.sk, &self.puppet.pose, &Affine::IDENTITY, Layer::Ground);
        s.look[0] = 0.62;
        s.shadow = Some((self.puppet.ground + v2(0.0, 2.0), 178.0));
        out.sprites.push(s);
    }

    /// Puts a hand at `wrist` with the stick pointing at `tip`. Sticks pointing out of the picture get
    /// shorter instead of longer than they are.
    fn grip(&mut self, hand: usize, wrist: V2, tip: V2) {
        let a = self.puppet.arms[hand];
        let (sk, pose) = (&self.puppet.sk, &mut self.puppet.pose);
        let bone = self.hands[hand];
        let painted = sk.joint(bone);
        let fore = sk.joints[a.fore].tip - sk.joint(a.fore);
        // The stick was painted straight along the forearm, 196 units long.
        let length = 196.0 * 0.335;
        pose.reach(sk, a.upper, a.fore, painted, wrist);
        let at = pose.point(sk, a.fore, painted);
        let d = tip - at;
        let k = (d.len() / length).clamp(0.58, 1.06);
        let align = Affine::pivot(painted, v2(0.0, 0.0), -fore.angle(), v2(1.0, 1.0));
        let aim = Affine::pivot(v2(0.0, 0.0), at, d.angle(), v2(k, 0.5 + 0.5 * k));
        pose.set(bone, aim.then_inner(&align));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tip(d: &Drummer, hand: usize) -> V2 {
        let (sk, a) = (&d.puppet.sk, d.puppet.arms[hand]);
        let along = sk.joints[a.fore].tip - sk.joint(a.fore);
        d.puppet.pose.point(sk, d.hands[hand], sk.joint(d.hands[hand]) + along * (196.0 * 0.335 / along.len()))
    }

    #[test]
    fn sticks_land_on_the_drums_exactly_when_they_should() {
        let sk = super::super::assets::skeletons().unwrap()["drummer"].clone();
        let mut d = Drummer::new(sk, 9).unwrap();
        let mut checked = 0;
        for i in 0..60 * 30 {
            let beat = i as f32 / 60.0 * 2.0;
            let cues = Cues { energy: 0.9, energy_slow: 0.9, loud: 1.0, beat, bpm: 120.0, ..Default::default() };
            let mut frame = CastFrame::default();
            d.step(&cues, 1.0 / 60.0, &mut frame);
            let s = beat * 4.0;
            if i > 300 && s.fract() < 0.01 {
                for hand in 0..2 {
                    if let Some((drum, _)) = d.note(hand, s as i32) {
                        let off = (tip(&d, hand) - drum.spot(hand).1).len();
                        assert!(off < 26.0, "{drum:?} missed by {off} px at beat {beat}");
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 60);
    }

    #[test]
    fn rests_when_the_band_is_silent() {
        let sk = super::super::assets::skeletons().unwrap()["drummer"].clone();
        let mut d = Drummer::new(sk, 9).unwrap();
        for i in 0..240 {
            d.step(&Cues { beat: i as f32 / 30.0, bpm: 120.0, ..Default::default() }, 1.0 / 60.0, &mut CastFrame::default());
        }
        assert!(d.groove == Groove::Rest && d.plates.iter().all(|p| p.1.x == 0.0));
    }
}
