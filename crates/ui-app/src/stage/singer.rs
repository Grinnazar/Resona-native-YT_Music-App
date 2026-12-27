//! The vocalist: a dozen stage acts, a face, three free hands and one very alive microphone cable.

use std::f32::consts::{PI, TAU};

use super::actors::{CastFrame, Layer, Mic, Repertoire, StageEvent, Stroll, chase, sprite};
use super::director::{Cues, hash01, smoothstep};
use super::hair::{HairFeel, Mane};
use super::moves::{hop_arc, on_beat};
use super::puppet::{Act, Dangle, Puppet, arm, wave};
use super::rig::{Affine, Skeleton, V2, v2};

/// The free hand comes in three shapes.
const OPEN: usize = 0;
const HORNS: usize = 1;
const FIST: usize = 2;

const CROON: usize = 0;
const GROOVE: usize = 1;
const STRUT: usize = 2;
const BELT: usize = 3;
const ROAR: usize = 4;
const RAISE: usize = 5;
const BANG: usize = 6;
const WINDMILL: usize = 7;
const CALL: usize = 8;
const JUMP: usize = 9;
const STOMP: usize = 10;
/// Only for the eruption: the scream that stops lava.
const BANSHEE: usize = 11;
const ACTS: usize = 12;
/// Seconds of the eruption that belong to the scream.
const SCREAM: (f32, f32) = (0.7, 3.7);

/// One act at one moment: the body plus everything only a singer has.
#[derive(Default, Clone, Copy)]
struct Take {
    body: Act,
    /// Where the microphone is, besides at the mouth: held out to the crowd, or down at the chest.
    crowd: f32,
    low: f32,
    /// Eyes: 1 is closed. Brows: -1 furious, +1 yearning.
    shut: f32,
    brow: f32,
    /// How much of the act is sung, and how much of that is one long note.
    sing: f32,
    hold: f32,
    /// Face turned towards the viewer (+) or away (-).
    turn: f32,
}

impl Take {
    fn add_scaled(&mut self, o: &Take, w: f32) {
        self.body.add_scaled(&o.body, w);
        for (a, b) in [
            (&mut self.crowd, o.crowd), (&mut self.low, o.low), (&mut self.shut, o.shut), (&mut self.brow, o.brow),
            (&mut self.sing, o.sing), (&mut self.hold, o.hold), (&mut self.turn, o.turn),
        ] {
            *a += b * w;
        }
    }
}

/// She is painted with open eyes, mid-word. Closed lids and closed lips are extra layers on top.
struct Face {
    face: usize,
    jaw: usize,
    lips: usize,
    lids: usize,
    brow: usize,
}

/// Steps per second the light in the cable moves.
const ECHO_HZ: f32 = 60.0;

pub struct Singer {
    puppet: Puppet,
    mane: Mane,
    face: Face,
    hands: [Option<usize>; 3],
    mic: usize,
    /// Where the cable leaves the microphone in the painting.
    plug: V2,
    set: Repertoire<ACTS>,
    stroll: Stroll,
    voice: f32,
    blink: f32,
    next_blink: f32,
    hand: usize,
    airborne: bool,
    turn: f32,
    cable: Vec<(V2, V2)>,
    /// What the voice was a moment ago, for the light in the cable.
    echo: [f32; 40],
    echo_acc: f32,
    seed: u32,
}

impl Singer {
    const CABLE_END: V2 = v2(2585.0, 1302.0);
    /// Wrist → end of the microphone, painted.
    const PLUG: V2 = v2(-25.3, -4.8);
    /// Wrist → ball of the microphone, painted.
    const BALL: V2 = v2(32.5, -32.0);
    /// Painted wrist → where it has to be for the microphone to touch the lips.
    const TO_MOUTH: V2 = v2(5.0, -2.0);
    /// How far the chin comes up from the painted, open mouth until the lips meet.
    const JAW: V2 = v2(1.2, -7.2);

    pub fn new(sk: Skeleton, seed: u32) -> Option<Singer> {
        let find = |n: &str| sk.bone(n);
        let face = Face { face: find("face")?, jaw: find("jaw")?, lips: find("mshut")?, lids: find("eshut")?, brow: find("brow")? };
        let hands = [find("h_open"), find("h_horns"), find("h_fist")];
        let mic = find("haL")?;
        let plug = sk.joint(mic) + Self::PLUG;
        let mane = Mane::new(&sk)?;
        let mut puppet = Puppet::new(sk, 0.12)?;
        puppet.dangles = [("vestL", 0.08), ("vestR", 0.08), ("strapL", 0.40), ("strapR", 0.40), ("chain", 0.45)].iter().filter_map(|&(n, l)| Dangle::find(&puppet.sk, n, l)).collect();
        Some(Singer {
            puppet, mane, face, hands, mic, plug, seed,
            set: Repertoire::new(),
            stroll: Stroll::default(),
            voice: 0.0, blink: 0.0, next_blink: 2.0, hand: OPEN, airborne: false, turn: 0.0,
            cable: Vec::new(), echo: [0.0; 40], echo_acc: 0.0,
        })
    }

    /// What to do for the next phrase. Never the same thing twice in a row.
    fn choose(&self, cues: &Cues, block: i32) -> usize {
        let menu: &[usize] = if cues.energy_slow.max(cues.energy * 0.8) < 0.30 {
            &[CROON, CROON, GROOVE]
        } else if cues.loud > 0.5 {
            &[ROAR, RAISE, BANG, JUMP, BELT, WINDMILL, CALL, STOMP]
        } else {
            &[GROOVE, STRUT, BELT, CALL, RAISE, STOMP]
        };
        let r = |n: u32| (hash01(self.seed ^ (block as u32).wrapping_mul(389) ^ n) * menu.len() as f32) as usize % menu.len();
        let pick = r(0x77);
        if menu[pick] == self.set.current && menu.len() > 1 { menu[(pick + 1 + r(0x1234) % (menu.len() - 1)) % menu.len()] } else { menu[pick] }
    }

    fn take(act: usize, cues: &Cues) -> Take {
        let b = cues.beat;
        let hit = on_beat(b);
        let (w1, w2, w4, w8) = (wave(b), wave(b * 0.5), wave(b * 0.25), wave(b * 0.125));
        let g = 0.6 + 0.5 * cues.energy;
        let shake = 0.5 * wave(b * 4.0) + 0.5 * wave(b * 5.7);
        let bar = b.rem_euclid(4.0);
        // The arm on the left holds the microphone; IK moves it later.
        let mic = arm(0.9, 2.0);
        match act {
            // Close to the microphone, eyes closed, the free hand draws the melody.
            CROON => Take {
                body: Act {
                    sway: 0.018 * w8, crouch: 0.008 + 0.006 * hit, lean: 0.06 + 0.05 * w4, chest: 0.03 * w8, head: 0.06 + 0.07 * w4,
                    arms: [mic, arm(0.55 + 0.30 * wave(b * 0.125 + 0.2), 1.00 + 0.45 * wave(b * 0.25 + 0.1))], ..Default::default()
                },
                shut: 0.75, brow: 0.6, sing: 0.8, hold: 0.5, turn: 0.25 * w8, ..Default::default()
            },
            // Hips left, hips right; the hand rides along.
            GROOVE => Take {
                body: Act {
                    sway: 0.030 * w2 * g, crouch: 0.014 + 0.022 * hit * g, lean: 0.05 * w4 + 0.05 * hit, chest: -0.07 * w2 * g, head: 0.13 * hit * g + 0.05 * w2,
                    arms: [mic, arm(0.72 + 0.26 * w2, 0.75 + 0.40 * wave(b * 0.5 + 0.12))],
                    feet: [v2(0.0, 0.0), v2(0.0, -0.016 * (1.0 - hit) * g)], ..Default::default()
                },
                sing: 1.0, turn: 0.35 * w4, ..Default::default()
            },
            // Prowling along the edge of the stage.
            STRUT => Take {
                body: Act {
                    sway: 0.020 * w2, crouch: 0.026 + 0.018 * hit, lean: 0.17 + 0.04 * w2, chest: 0.10 * w2, head: -0.10 + 0.10 * hit,
                    arms: [mic, arm(0.55 + 0.42 * w2, 0.55 + 0.30 * w2)], ..Default::default()
                },
                sing: 1.0, brow: -0.5, turn: 0.4 * w8, ..Default::default()
            },
            // One long note: leans back further and further while the hand climbs to the sky.
            BELT => {
                let climb = smoothstep(0.0, 5.0, b.rem_euclid(8.0)) * (1.0 - smoothstep(7.2, 8.0, b.rem_euclid(8.0)));
                Take {
                    body: Act {
                        sway: -0.018 - 0.020 * climb, crouch: 0.022 + 0.010 * climb + 0.006 * hit, lean: -0.08 - 0.24 * climb, chest: -0.03 - 0.07 * climb,
                        head: -0.06 - 0.24 * climb + 0.012 * shake * climb,
                        arms: [mic, arm(0.95 + 1.45 * climb, 0.75 - 0.35 * climb + 0.05 * shake)], ..Default::default()
                    },
                    shut: smoothstep(0.15, 0.5, climb), brow: 1.0, sing: 1.0, hold: climb, turn: 0.15, ..Default::default()
                }
            }
            // Folded over the microphone, claws out, shaking with it.
            ROAR => Take {
                body: Act {
                    sway: 0.035 + 0.006 * shake, crouch: 0.090 + 0.016 * hit, lean: 0.40 + 0.05 * hit, chest: 0.12 + 0.015 * shake, head: 0.06 + 0.06 * hit + 0.03 * shake,
                    arms: [mic, arm(1.10 + 0.10 * hit + 0.05 * shake, 1.45 + 0.15 * shake - 0.20 * hit)],
                    feet: [v2(-0.045, 0.0), v2(0.045, 0.0)], ..Default::default()
                },
                brow: -1.0, sing: 1.0, hold: 0.85, turn: 0.10, ..Default::default()
            },
            // Horns up, pumped on every beat.
            RAISE => Take {
                body: Act {
                    hop: 0.022 * hop_arc(b) * g, sway: -0.012 + 0.012 * w2, crouch: 0.018 + 0.026 * hit, lean: -0.13 + 0.10 * hit, chest: -0.05 + 0.03 * w2, head: -0.14 + 0.20 * hit,
                    arms: [mic, arm(2.80 - 0.34 * hit, 0.18 + 0.42 * hit)], ..Default::default()
                },
                sing: 0.8, turn: 0.45, brow: -0.4, ..Default::default()
            },
            // Straight-down headbanging, microphone parked at the chest.
            BANG => Take {
                body: Act {
                    sway: 0.018 * w4, crouch: 0.050 + 0.034 * hit, lean: 0.02 + 0.46 * hit, chest: 0.02 + 0.18 * hit, head: -0.55 + 1.25 * hit,
                    arms: [mic, arm(1.05 - 0.40 * hit, 1.30 - 0.50 * hit)],
                    feet: [v2(-0.035, 0.0), v2(0.035, 0.0)], ..Default::default()
                },
                low: 1.0, shut: 0.8, brow: -1.0, ..Default::default()
            },
            // The hair windmill: the head draws big circles, a hand on the thigh keeps the balance.
            WINDMILL => {
                let a = TAU * b * if cues.bpm > 150.0 { 0.5 } else { 1.0 };
                Take {
                    body: Act {
                        sway: 0.030 + 0.030 * a.sin(), crouch: 0.090 + 0.016 * a.cos(), lean: 0.46 + 0.16 * a.cos(), chest: 0.16 + 0.10 * (a - 0.4).cos(), head: 0.10 + 0.80 * (a - 0.8).cos(),
                        arms: [mic, arm(0.62, -0.62 + 0.06 * a.sin())],
                        feet: [v2(-0.050, 0.0), v2(0.050, 0.0)], ..Default::default()
                    },
                    low: 1.0, shut: 1.0, brow: -0.6, ..Default::default()
                }
            }
            // Half a phrase sung, then the microphone goes to the crowd and a hand to the ear.
            CALL => {
                let ask = smoothstep(3.5, 4.1, b.rem_euclid(8.0)) * (1.0 - smoothstep(7.4, 8.0, b.rem_euclid(8.0)));
                let sung = arm(1.35 + 0.18 * hit, 0.25 + 0.25 * w2);
                let ear = arm(1.72 + 0.05 * hit, 2.32);
                Take {
                    body: Act {
                        sway: 0.012 * w2 + 0.035 * ask, crouch: 0.016 + 0.020 * hit + 0.020 * ask, lean: 0.05 + 0.16 * ask + 0.03 * hit, chest: 0.04 * w2,
                        head: 0.08 * hit - 0.04 * ask,
                        arms: [mic, super::puppet::Arm {
                            raise: sung.raise + (ear.raise - sung.raise) * ask, bend: sung.bend + (ear.bend - sung.bend) * ask, wrist: 0.3 * ask,
                        }], ..Default::default()
                    },
                    crowd: ask, sing: 1.0 - ask, brow: 0.5 * ask, turn: -0.5 * ask, ..Default::default()
                }
            }
            // A big leap on the one, landing in a crouch.
            JUMP => {
                let air = if bar < 1.0 { hop_arc(bar) } else { 0.0 };
                let land = smoothstep(0.86, 0.98, bar) * (1.0 - smoothstep(1.0, 1.7, bar));
                // Crouch before the leap, and push off from it.
                let wind_up = smoothstep(3.4, 3.95, bar) + 1.0 - smoothstep(0.0, 0.30, bar);
                Take {
                    body: Act {
                        hop: 0.21 * air, crouch: 0.02 + 0.02 * hit + 0.085 * land + 0.075 * wind_up, lean: 0.03 - 0.16 * air + 0.26 * land + 0.16 * wind_up, chest: -0.08 * air,
                        head: 0.14 * hit - 0.22 * air + 0.20 * land,
                        arms: [mic, arm(1.0 + 1.75 * air + 0.55 * hit * (1.0 - air) - 0.5 * wind_up, 0.75 - 0.45 * air)],
                        feet: [v2(-0.055, -0.120) * air, v2(0.060, -0.165) * air], ..Default::default()
                    },
                    sing: 1.0 - air, brow: -0.6, turn: 0.4 * air, ..Default::default()
                }
            }
            // Leaning into the wall of heat, head back, a claw against the falling lava.
            BANSHEE => Take {
                body: Act {
                    sway: 0.030 + 0.004 * shake, crouch: 0.055 + 0.010 * shake, lean: -0.20 + 0.012 * shake, chest: -0.10 + 0.015 * shake, head: -0.30 + 0.035 * shake,
                    arms: [mic, arm(1.95 + 0.06 * shake, 0.55 + 0.10 * shake)],
                    feet: [v2(-0.050, 0.0), v2(0.050, 0.0)], ..Default::default()
                },
                shut: 0.0, brow: -1.0, sing: 1.0, hold: 1.0, turn: 0.10, ..Default::default()
            },
            // One boot on the rock in front, stomping the beat, fist punching along.
            _ => {
                let up = 0.5 - 0.5 * (TAU * b).cos();
                Take {
                    body: Act {
                        sway: 0.030, crouch: 0.050 + 0.020 * hit, lean: 0.13 + 0.07 * hit, chest: 0.05 * w1, head: -0.06 + 0.22 * hit,
                        arms: [mic, arm(1.55 + 0.80 * hit, 1.55 - 1.25 * hit)],
                        feet: [v2(-0.050, -0.075 * up), v2(0.030, 0.0)], ..Default::default()
                    },
                    sing: 1.0, brow: -0.9, turn: 0.2, ..Default::default()
                }
            }
        }
    }

    pub fn step(&mut self, cues: &Cues, dt: f32, out: &mut CastFrame) {
        let b = cues.beat;
        let erupting = cues.eruption_env > 0.12;
        // Loud songs change the act faster.
        let block = (b / 8.0).floor() as i32;
        let calm_down = cues.energy < 0.22 && !matches!(self.set.current, CROON | GROOVE);
        if block != self.set.block || calm_down {
            self.set.current = if calm_down { CROON } else { self.choose(cues, block) };
            self.set.block = block;
        }
        if erupting {
            // Leap out of the way, scream at the volcano, then lose it completely.
            self.set.current = match cues.eruption.unwrap_or(0.0) {
                t if t < SCREAM.0 => JUMP,
                t if t < SCREAM.1 => BANSHEE,
                _ => WINDMILL,
            };
        } else if cues.omen > 0.05 {
            self.set.current = BELT;
        }
        self.set.step(dt, 0.20);
        self.hand = match self.set.current {
            RAISE | JUMP => HORNS,
            BANG | STOMP => FIST,
            _ => OPEN,
        };

        let mut t = Take::default();
        for (act, w) in self.set.w.iter().enumerate().filter(|(_, w)| **w > 0.004) {
            t.add_scaled(&Self::take(act, cues), *w);
        }
        if cues.omen > 0.0 {
            // The longest note of the show climbs until the mountain answers.
            t.body.arms[1].raise += (2.75 - t.body.arms[1].raise) * cues.omen;
            t.body.lean -= 0.10 * cues.omen;
            t.hold = t.hold.max(cues.omen);
        }

        // Three beats of voice, one beat of breath; held notes ring through. The mids open the mouth.
        let p = (b * 0.25).fract();
        let phrase = smoothstep(0.0, 0.08, p) * (1.0 - smoothstep(0.74, 0.84, p));
        let phrase = phrase + (1.0 - smoothstep(0.90, 0.99, p) - phrase).max(0.0) * t.hold;
        let syllable = 0.45 + 0.55 * wave(b * 0.5 + 0.14).abs().powf(0.7);
        let syllable = syllable + (0.92 + 0.08 * wave(b * 6.0) - syllable) * t.hold;
        let voice = phrase * syllable * (0.45 + 0.55 * cues.mid.max(cues.energy)) * smoothstep(0.03, 0.16, cues.energy) * t.sing;
        chase(&mut self.voice, voice, dt, 0.045);

        let range = if self.set.w[STRUT] > 0.5 { (-95.0, 45.0) } else { (-52.0, 34.0) };
        let x = self.stroll.step(cues, dt, self.seed ^ 0xA3, range, if self.set.w[STRUT] > 0.5 { 4.0 } else { 8.0 });
        let feet = self.puppet.feet.update(dt, x, 22.0, 0.30 - 0.10 * cues.energy);
        let at = self.puppet.ground + v2(x, 0.0);
        if self.puppet.feet.landed.is_some() && cues.energy > 0.3 {
            out.events.push(StageEvent::Dust { at, power: 0.25 });
        }
        let airborne = t.body.hop > 0.05;
        if self.airborne && !airborne {
            out.events.push(StageEvent::Dust { at, power: 0.9 });
            out.events.push(StageEvent::Shake(0.12));
        }
        self.airborne = airborne;
        self.puppet.apply(&t.body, v2(x, 0.0), feet);
        self.puppet.lean_on_knee(1, self.set.w[WINDMILL]);
        self.puppet.show(&self.hands, self.hand, 1, t.body.arms[1].wrist + 0.10 * wave(b * 0.5));
        self.express(&t, dt);
        self.hold_mic(&t, dt);
        let scream = cues.eruption.map_or(0.0, |t| smoothstep(SCREAM.0 + 0.15, SCREAM.0 + 0.45, t) * (1.0 - smoothstep(SCREAM.1 - 0.4, SCREAM.1, t)));
        self.amplify(cues, scream, dt, out);

        self.puppet.swing_dangles(dt);
        // The wind blows from the left; a windmill throws the hair around in circles.
        let spin = self.set.w[WINDMILL];
        let a = TAU * b * if cues.bpm > 150.0 { 0.5 } else { 1.0 };
        let feel = HairFeel {
            flow: v2(0.70, 0.45),
            push: v2(130.0, -50.0) * (0.4 + 0.6 * cues.energy) + v2((a - 1.2).cos(), (a - 1.2).sin()) * (1300.0 * spin),
            gusts: 420.0 + 500.0 * cues.energy,
            stiffness: 1.0 - 0.60 * spin - 0.40 * self.set.w[BANG],
        };
        self.mane.step(&self.puppet.pose.at(&self.puppet.sk, self.mane.bone()), dt, feel);

        // Two rounds of corner cutting turn the rope nodes into a smooth curve.
        let mut line: Vec<V2> = self.cable.iter().map(|p| p.0).collect();
        for _ in 0..2 {
            let ends = (line[0], line[line.len() - 1]);
            line = std::iter::once(ends.0)
                .chain(line.windows(2).flat_map(|w| [w[0].lerp(w[1], 0.25), w[0].lerp(w[1], 0.75)]))
                .chain(std::iter::once(ends.1))
                .collect();
        }
        out.cable = line;
        let mut s = sprite(&self.puppet.sk, &self.puppet.pose, &Affine::IDENTITY, Layer::Front);
        s.shadow = Some((at + v2(0.0, 6.0), 165.0 * (1.0 - 1.4 * t.body.hop)));
        s.look[0] = 0.75;
        s.wear(&self.puppet.sk, &self.mane, &mut out.hair);
        out.sprites.push(s);
    }

    /// Mouth, eyes, brows, and the small shift of the features that reads as turning the head.
    fn express(&mut self, t: &Take, dt: f32) {
        self.next_blink -= dt;
        if self.next_blink < 0.0 {
            self.blink = 0.13;
            self.next_blink = 1.2 + 3.5 * hash01((self.cable.first().map_or(0.0, |p| p.0.x) * 64.0) as u32);
        }
        self.blink = (self.blink - dt).max(0.0);
        chase(&mut self.turn, t.turn, dt, 0.15);
        let (sk, pose) = (&self.puppet.sk, &mut self.puppet.pose);
        let one = v2(1.0, 1.0);
        // Voice opens the mouth, the last bit of the way the lips meet.
        let shut = 1.0 - smoothstep(0.02, 0.72, self.voice);
        pose.turn_with(sk, self.face.face, 0.0, v2(-2.2 * self.turn, 0.0), v2(1.0 + 0.04 * self.turn, 1.0));
        pose.turn_with(sk, self.face.jaw, 0.0, Self::JAW * shut + v2(0.0, 1.6 * smoothstep(0.75, 1.0, self.voice)), one);
        pose.turn_with(sk, self.face.lips, 0.0, v2(0.0, 0.0), if shut > 0.86 { one } else { one * 0.001 });
        let lids = t.shut > 0.5 || self.blink > 0.0;
        pose.turn_with(sk, self.face.lids, 0.0, v2(0.0, 0.0), if lids { one } else { one * 0.001 });
        // Furious brows drop towards the nose, yearning ones climb.
        pose.turn_with(sk, self.face.brow, 0.08 * t.brow, v2(-0.3 * t.brow.min(0.0), -1.2 * t.brow), one);
    }

    /// Tells the rest of the stage where the voice comes from, and sends it down the cable.
    fn amplify(&mut self, cues: &Cues, scream: f32, dt: f32, out: &mut CastFrame) {
        let (sk, pose) = (&self.puppet.sk, &self.puppet.pose);
        let head = pose.at(sk, self.puppet.head).rotation();
        // She looks to the left, a little down; the eruption gets it right in the face.
        let ahead = PI - 0.05 + head;
        let up = PI + 0.95;
        out.mic = Some(Mic {
            at: pose.point(sk, self.mic, sk.joint(self.mic) + Self::BALL),
            aim: ahead + (up - ahead) * scream,
            voice: self.voice,
            scream,
        });
        self.echo_acc += dt * ECHO_HZ;
        while self.echo_acc >= 1.0 {
            self.echo_acc -= 1.0;
            self.echo.rotate_right(1);
            self.echo[0] = (self.voice * smoothstep(0.1, 0.5, cues.energy)).max(scream);
        }
        out.cable_glow.extend_from_slice(&self.echo);
    }

    fn hold_mic(&mut self, t: &Take, dt: f32) {
        let length = self.puppet.arm_length(0);
        let a = self.puppet.arms[0];
        let (sk, pose) = (&self.puppet.sk, &mut self.puppet.pose);
        let wrist = sk.joint(self.mic);
        let (head, chest) = (pose.at(sk, self.puppet.head), pose.at(sk, self.puppet.chest));
        // Closer while singing, a hand's breadth away while breathing.
        let near = Self::TO_MOUTH + v2(-6.0, 4.0) * (1.0 - smoothstep(0.05, 0.3, self.voice));
        let at_mouth = head.apply(wrist + near);
        // Beside the shoulder, so the elbow stays outside.
        let at_chest = chest.apply(wrist + v2(-26.0, 20.0));
        let shoulder = chest.apply(sk.joint(a.upper));
        let to_crowd = shoulder + v2(-0.955, -0.12) * (0.985 * length);
        let mouth = 1.0 - t.low - t.crowd;
        let target = at_mouth * mouth + at_chest * t.low + to_crowd * t.crowd;
        let rot = head.rotation() * mouth + (chest.rotation() - 0.35) * t.low - 2.05 * t.crowd;
        pose.reach(sk, a.upper, a.fore, wrist, target);
        pose.set(self.mic, Affine::pivot(wrist, target, rot, v2(1.0, 1.0)));
        let plug = pose.point(sk, self.mic, self.plug);
        self.step_cable(plug, dt);
    }

    /// Verlet rope with a floor.
    fn step_cable(&mut self, plug: V2, dt: f32) {
        const N: usize = 22;
        const SEG: f32 = 33.0;
        if self.cable.is_empty() {
            self.cable = (0..N)
                .map(|i| {
                    let t = i as f32 / (N - 1) as f32;
                    let mut p = plug.lerp(Self::CABLE_END, t);
                    p.y = (p.y + 340.0 * (PI * t).sin()).min(1290.0);
                    (p, p)
                })
                .collect();
        }
        let steps = (dt / 0.012).ceil().clamp(1.0, 6.0) as usize;
        let h = dt / steps as f32;
        for _ in 0..steps {
            for (p, q) in &mut self.cable {
                let vel = (*p - *q) * (1.0 - 1.6 * h);
                *q = *p;
                *p = *p + vel + v2(0.0, 1500.0 * h * h);
            }
            for _ in 0..10 {
                self.cable[0].0 = plug;
                self.cable[N - 1].0 = Self::CABLE_END;
                for i in 0..N - 1 {
                    let d = self.cable[i + 1].0 - self.cable[i].0;
                    let fix = d * (0.5 * (1.0 - SEG / d.len().max(1e-3)));
                    self.cable[i].0 = self.cable[i].0 + fix;
                    self.cable[i + 1].0 = self.cable[i + 1].0 - fix;
                }
                // Rubber resists bending, which irons out kinks.
                for i in 1..N - 1 {
                    let mid = (self.cable[i - 1].0 + self.cable[i + 1].0) * 0.5;
                    self.cable[i].0 = self.cable[i].0.lerp(mid, 0.10);
                }
                for (i, (p, q)) in self.cable.iter_mut().enumerate() {
                    let floor = 1262.0 + 30.0 * i as f32 / N as f32;
                    if p.y > floor {
                        p.y = floor;
                        // Friction: a cable on rock doesn't slide much.
                        q.x += (p.x - q.x) * 0.4;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Quiet, medium, loud, omen, eruption, loud, quiet: every act plays and none of them pops.
    #[test]
    fn performs_every_act_without_jumping_around() {
        let sk = super::super::assets::skeletons().unwrap()["singer"].clone();
        let mut acts = [false; ACTS];
        for seed in 1..5 {
            let mut s = Singer::new(sk.clone(), seed).unwrap();
            let mut before: Option<[V2; 3]> = None;
            for i in 0..60 * 150 {
                let t = i as f32 / 60.0;
                let energy = match t {
                    t if t < 12.0 => 0.15,
                    t if t < 45.0 => 0.45,
                    t if t < 145.0 => 0.92,
                    _ => 0.1,
                };
                let boom = t - 100.0;
                let cues = Cues {
                    energy, energy_slow: energy, loud: smoothstep(0.48, 0.74, energy), mid: 0.5, beat: t * 2.3, bpm: 138.0,
                    omen: if (-5.0..0.0).contains(&boom) { (1.0 + boom / 5.0).powi(2) } else { 0.0 },
                    eruption: (0.0..11.0).contains(&boom).then_some(boom),
                    eruption_env: if (0.0..9.0).contains(&boom) { 1.0 } else { 0.0 },
                    ..Default::default()
                };
                s.step(&cues, 1.0 / 60.0, &mut CastFrame::default());
                acts[s.set.current] = true;
                let p = &s.puppet;
                let at = |b: usize| p.pose.point(&p.sk, b, p.sk.joints[b].tip);
                let now = [at(p.head), at(p.arms[1].fore), at(s.mic)];
                if let Some(old) = before.replace(now) {
                    for ((a, b), limit) in old.iter().zip(&now).zip([38.0, 44.0, 44.0]) {
                        assert!((*a - *b).len() < limit, "{} px in one frame at {t} s, act {}", (*a - *b).len(), s.set.current);
                    }
                }
            }
        }
        assert_eq!(acts, [true; ACTS]);
    }
}
