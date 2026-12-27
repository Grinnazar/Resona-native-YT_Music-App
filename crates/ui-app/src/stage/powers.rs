//! What the two leads can do with their instruments. Both powers follow the music all the time and
//! have one big moment in every eruption: the guitarist calls lightning down on the small volcano,
//! and the singer's scream shatters the lava that rains on the stage.

use std::f32::consts::{PI, TAU};

use super::actors::{CastFrame, Guitar, Mic};
use super::director::{Cues, STRIKE_FALL_SECS, smoothstep};
use super::particles::{FAR_CRATER, Kind, Particle, Particles, Slot};
use super::rig::{V2, v2};

/// Electric blue for the guitar, violet for the voice: both stay apart from all the orange.
const ELECTRIC: [f32; 3] = [0.40, 0.66, 1.0];
const VOICE: [f32; 3] = [0.44, 0.34, 1.0];

/// A flash of lightning, or a glowing string: a line that lives for a few frames.
pub struct Bolt {
    pub points: Vec<V2>,
    pub wide: f32,
    pub color: [f32; 4],
    pub slot: Slot,
    pub age: f32,
    pub life: f32,
    /// Moves along with the headstock of the guitar.
    pub tied: bool,
    /// A glowing string instead of a white-hot flash.
    pub string: bool,
}

/// The front of a scream on its way out.
struct Front {
    from: V2,
    aim: f32,
    age: f32,
}

const SCREAM_SPEED: f32 = 860.0;
const SCREAM_SECS: f32 = 1.05;
/// Half the opening angle of a scream.
const SCREAM_FAN: f32 = 0.80;

#[derive(Default)]
pub struct Powers {
    /// Light pulses running up the neck, `0.0..=1.0`.
    pulses: Vec<f32>,
    crackle: f32,
    /// Where the headstock was in the last frame.
    held: Option<V2>,
    /// Time of the strike in the last frame.
    struck: f32,
    until_wave: f32,
    singing: bool,
    fronts: Vec<Front>,
}

fn tint(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

impl Powers {
    pub fn step(&mut self, dt: f32, cues: &Cues, cast: &CastFrame, fx: &mut Particles) {
        if let Some(g) = &cast.guitar {
            self.electrify(dt, cues, g, fx);
        }
        if let Some(m) = &cast.mic {
            self.sing(dt, cues, m, fx);
        }
    }

    fn electrify(&mut self, dt: f32, cues: &Cues, g: &Guitar, fx: &mut Particles) {
        let playing = smoothstep(0.10, 0.45, cues.energy);
        let hot = (0.25 * playing + 0.45 * cues.loud + 0.35 * cues.eruption_env + 0.8 * cues.omen).min(1.0);
        if cues.kick_now && cues.energy > 0.2 || cues.snare_now && cues.loud > 0.4 {
            self.pulses.push(0.0);
        }
        // Strings hum with the song, and every drum hit sends a pulse up the neck.
        let hum = playing * (0.10 + 0.16 * cues.mid) + hot * (0.10 + 0.26 * cues.kick);
        if let Some(before) = self.held.replace(g.headstock) {
            fx.pull(g.headstock - before);
        }
        let nut = g.strings[1].1;
        let along = nut - g.strings[0].0;
        let long = along.len().max(1.0);
        let across = v2(-along.y, along.x) * (1.0 / long);
        let glow = |a: V2, b: V2, wide: f32, alpha: f32, fx: &mut Particles| {
            for side in [-3.2, 0.0, 3.2] {
                // The strings run together towards the nut.
                let points = vec![a + across * side, b + across * (side * 0.8)];
                fx.bolt(Bolt { points, wide, color: tint(ELECTRIC, alpha), slot: Slot::Front, age: 0.0, life: dt * 1.01, tied: false, string: true });
            }
        };
        for (a, b) in g.strings {
            glow(a, b, 0.9, hum, fx);
        }
        let light = |at: V2, size: f32, a: f32| {
            let mut p = Particle::new(Kind::Glow, Slot::Front, at, dt * 1.01, size);
            p.color = tint(ELECTRIC, a);
            p
        };
        for p in &mut self.pulses {
            *p += dt / 0.20;
            let at = if *p < 0.85 { g.pick.lerp(nut, *p / 0.85) } else { nut.lerp(g.headstock, (*p - 0.85) / 0.15) };
            fx.push(light(at, 26.0 + 16.0 * hot, 0.55 * playing));
            // The stretch of the strings it is passing lights up, except under his hand.
            for (a, b) in g.strings {
                let on = |q: V2| ((q - g.strings[0].0).x * along.x + (q - g.strings[0].0).y * along.y) / long;
                let (from, to, mid) = (on(a), on(b), on(at));
                let (lo, hi) = ((mid - 26.0).max(from), (mid + 10.0).min(to));
                if hi > lo + 2.0 {
                    let q = |x: f32| a.lerp(b, (x - from) / (to - from));
                    glow(q(lo), q(hi), 1.2 + 0.5 * hot, 0.85 * playing, fx);
                }
            }
        }
        self.pulses.retain(|p| *p < 1.0);
        fx.push(light(g.headstock, 60.0 + 60.0 * hot, 0.30 * hot * (0.5 + 0.8 * cues.kick) + 0.5 * cues.omen));

        // Loud riffs spit sparks at the pick, and lightning crackles off the headstock.
        self.crackle += dt * (hot - 0.25).max(0.0) * 9.0;
        let zaps = usize::from(cues.kick_now && hot > 0.35) + usize::from(cues.snare_now && hot > 0.55) + self.crackle as usize;
        self.crackle = self.crackle.fract();
        for _ in 0..zaps.min(3) {
            let a = -0.35 * PI + 1.25 * fx.rng.signed();
            let far = fx.rng.range(40.0, 85.0 + 75.0 * hot);
            let from = if fx.rng.unit() < 0.7 { g.headstock } else { nut };
            fx.lightning(from, from + v2(a.cos(), a.sin()) * far, 1.7 + 1.2 * hot, tint(ELECTRIC, 0.55 + 0.4 * hot), 0.13, Slot::Front, true);
        }
        if cues.snare_now && cues.loud > 0.3 || cues.kick_now && cues.loud > 0.7 {
            for _ in 0..(4.0 + 7.0 * cues.loud) as usize {
                let mut e = Particle::new(Kind::Ember, Slot::Front, g.pick, fx.rng.range(0.25, 0.60), fx.rng.range(2.0, 4.2));
                e.vel = v2(120.0 + 190.0 * fx.rng.signed(), -fx.rng.range(60.0, 330.0));
                e.gravity = 620.0;
                e.heat = 2.0;
                e.color = tint(ELECTRIC, 1.0);
                fx.push(e);
            }
        }

        let Some((t, power)) = cues.strike else {
            self.struck = f32::MAX;
            return;
        };
        let before = if t < self.struck { -1.0 } else { self.struck };
        let now = |at: f32| before < at && at <= t;
        self.struck = t;
        // Out of the guitar, into the clouds…
        let sky = v2(690.0, -40.0);
        let cloud = v2(560.0 + 40.0 * power, 250.0 - 120.0 * power);
        for (at, wide) in [(0.0, 5.5), (0.07, 4.0), (0.15, 3.0)] {
            if now(at) {
                fx.lightning(g.headstock, cloud, wide * power, tint(ELECTRIC, power), 0.24, Slot::Front, false);
                fx.push(flash(g.headstock, 260.0 * power, 0.55, 0.30, Slot::Front));
            }
        }
        // …and down on the mountain, in several strokes like the real thing.
        for (i, at) in [0.0, 0.13, 0.30, 0.52].into_iter().enumerate() {
            if now(STRIKE_FALL_SECS + at) && (power >= 1.0 || i < 2) {
                let k = power * (1.0 - 0.14 * i as f32);
                let from = sky + v2(90.0 * fx.rng.signed(), 0.0);
                fx.lightning(from, FAR_CRATER, 8.5 * k, tint(ELECTRIC, k), 0.26, Slot::FarPeak, false);
                fx.push(flash(FAR_CRATER, 420.0 * k, 0.55 * k, 0.28, Slot::FarPeak));
                fx.push(flash(v2(sky.x, 150.0), 620.0 * k, 0.34 * k, 0.30, Slot::FarPeak));
            }
        }
    }

    fn sing(&mut self, dt: f32, cues: &Cues, m: &Mic, fx: &mut Particles) {
        let screaming = m.scream > 0.35;
        let mut g = Particle::new(Kind::Glow, Slot::Front, m.at, dt * 1.01, 30.0 + 26.0 * m.scream + 12.0 * m.voice);
        g.color = tint(VOICE, 0.40 * m.voice * (0.4 + 0.6 * cues.energy) + 0.22 * m.scream);
        fx.push(g);

        // Every syllable leaves the microphone as a wave, and a held note keeps sending them.
        self.until_wave -= dt;
        let onset = m.voice > 0.34 && !self.singing;
        self.singing = m.voice > if self.singing { 0.24 } else { 0.34 };
        if onset || (self.singing || screaming) && self.until_wave <= 0.0 {
            self.until_wave = if screaming { 0.15 } else { 0.26 };
            let mut w = Particle::new(Kind::Wave, Slot::Front, m.at, 0.85, 18.0);
            w.rot = m.aim;
            w.grow = 190.0 + 170.0 * cues.loud;
            w.color = tint(VOICE, (0.42 + 0.60 * m.voice) * (0.35 + 0.65 * smoothstep(0.15, 0.6, cues.energy)));
            if screaming {
                w.life = SCREAM_SECS;
                w.size = 30.0;
                w.grow = SCREAM_SPEED;
                w.heat = 0.42;
                w.color = tint(VOICE, 1.25 * m.scream);
                self.fronts.push(Front { from: m.at, aim: m.aim, age: 0.0 });
            }
            fx.push(w);
        }
        for f in &mut self.fronts {
            f.age += dt;
            let reach = 30.0 + SCREAM_SPEED * f.age;
            let hit = |p: V2| {
                let d = p - f.from;
                let off = (d.angle() - f.aim + PI).rem_euclid(TAU) - PI;
                d.len() < reach && off.abs() < SCREAM_FAN
            };
            fx.shatter(hit, tint(VOICE, 1.0));
        }
        self.fronts.retain(|f| f.age < SCREAM_SECS * 0.85);
    }
}

fn flash(at: V2, size: f32, a: f32, life: f32, slot: Slot) -> Particle {
    let mut p = Particle::new(Kind::Flash, slot, at, life, size);
    p.color = tint([0.62, 0.74, 1.0], a);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage() -> CastFrame {
        CastFrame {
            guitar: Some(Guitar { strings: [(v2(328.0, 991.0), v2(410.0, 907.0)), (v2(432.0, 885.0), v2(456.0, 861.0))], headstock: v2(488.0, 842.0), pick: v2(322.0, 1002.0) }),
            mic: Some(Mic { at: v2(2313.0, 878.0), aim: -2.4, voice: 0.0, scream: 0.0 }),
            ..Default::default()
        }
    }

    #[test]
    fn instruments_are_silent_without_music_and_wild_when_loud() {
        let lit = |cues: &Cues, voice: f32| {
            let (mut p, mut fx, mut cast) = (Powers::default(), Particles::new(3, Vec::new()), stage());
            cast.mic.as_mut().unwrap().voice = voice;
            let mut bright = 0.0f32;
            let mut zaps = 0;
            for i in 0..120 {
                let c = Cues { kick_now: cues.energy > 0.0 && i % 26 == 0, ..*cues };
                fx.begin_frame(1.0 / 60.0);
                p.step(1.0 / 60.0, &c, &cast, &mut fx);
                bright = bright.max(fx.bolts().iter().map(|b| b.color[3]).fold(0.0, f32::max));
                zaps += fx.bolts().iter().filter(|b| b.points.len() > 3 && b.age == 0.0).count();
            }
            (bright, zaps)
        };
        assert_eq!(lit(&Cues::default(), 0.0), (0.0, 0));
        let soft = lit(&Cues { energy: 0.35, mid: 0.4, ..Default::default() }, 0.4);
        let loud = lit(&Cues { energy: 1.0, loud: 1.0, mid: 0.8, kick: 0.5, ..Default::default() }, 0.8);
        assert!(soft.0 > 0.05 && soft.1 == 0, "{soft:?}");
        assert!(loud.0 > 0.6 && loud.1 >= 5, "{loud:?}");
    }

    #[test]
    fn the_strike_reaches_the_mountain_at_any_frame_rate() {
        for dt in [1.0 / 144.0, 1.0 / 60.0, 1.0 / 20.0] {
            let (mut p, mut fx, cast) = (Powers::default(), Particles::new(3, Vec::new()), stage());
            let mut hits = 0;
            let mut t = 0.0;
            while t < 1.2 {
                fx.begin_frame(dt);
                p.step(dt, &Cues { strike: Some((t, 1.0)), energy: 1.0, ..Default::default() }, &cast, &mut fx);
                hits += fx.bolts().iter().filter(|b| b.age == 0.0 && (*b.points.last().unwrap() - FAR_CRATER).len() < 1.0).count();
                t += dt;
            }
            assert_eq!(hits, 4, "at {dt}");
        }
    }

    #[test]
    fn a_scream_breaks_the_falling_lava_in_front_of_it() {
        let (mut p, mut fx, mut cast) = (Powers::default(), Particles::new(3, Vec::new()), stage());
        let m = cast.mic.as_mut().unwrap();
        m.scream = 1.0;
        let (at, aim) = (m.at, m.aim);
        let bomb = |a: f32| {
            let mut b = Particle::new(Kind::Blob, Slot::Air, at + v2((aim + a).cos(), (aim + a).sin()) * 420.0, 6.0, 14.0);
            b.trail = true;
            b
        };
        fx.push(bomb(0.1));
        fx.push(bomb(2.0));
        for _ in 0..50 {
            p.step(1.0 / 60.0, &Cues { energy: 1.0, ..Default::default() }, &cast, &mut fx);
        }
        assert_eq!(fx.bombs(), 1, "one was in the way, one was behind her");
    }
}
