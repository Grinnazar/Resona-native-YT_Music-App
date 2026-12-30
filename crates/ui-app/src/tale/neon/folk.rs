//! Who lives in the quarter: how they move from one movement to the next, look at things and
//! follow the music.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use super::film::{Air, Glow, Shot, GROUPS};
use super::model::{Library, Model, Pose, Who};
use super::space::{v3, Place, Quat, V3};
use super::World;
use crate::progress_bar::scene::rng::{ease, lerp, noise1, smoothstep};

/// Light from six sides: right, left, back, front, above, below.
pub type Around = [[f32; 3]; 6];

/// Light that comes from two sides and the ground, for scenes without baked light.
pub fn around(left: [f32; 3], right: [f32; 3], above: [f32; 3], below: [f32; 3]) -> Around {
    let mid = |k: f32| std::array::from_fn(|i| (left[i] + right[i]) * k);
    [right, left, mid(0.35), mid(0.3), above, below]
}

/// Plays the movements of a model and blends one into the next.
pub struct Actor {
    pub model: Arc<Model>,
    clip: usize,
    pub t: f32,
    before: f32,
    /// The pose in which the last movement was left, seconds since then, and the time to forget it.
    old: Option<(Pose, f32, f32)>,
}

impl Actor {
    pub fn new(library: &Library, who: Who, clip: &str) -> Option<Self> {
        let model = library.model(who)?;
        let clip = model.clip(clip);
        Some(Self { model, clip, t: 0.0, before: 0.0, old: None })
    }

    pub fn play(&mut self, name: &str, fade: f32) {
        let clip = self.model.clip(name);
        if clip != self.clip {
            self.old = Some((self.pose(), 0.0, fade.max(0.01)));
            self.clip = clip;
            self.t = 0.0;
            self.before = 0.0;
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.before = self.t;
        self.t += dt;
        if let Some((_, since, _)) = &mut self.old {
            *since += dt;
        }
        self.old = self.old.take().filter(|o| o.1 < o.2);
    }

    pub fn is(&self, name: &str) -> bool {
        self.model.clips.get(self.clip).is_some_and(|c| c.name == name)
    }

    /// A movement that is not repeated has come to its end.
    pub fn done(&self) -> bool {
        self.model.clips.get(self.clip).is_none_or(|c| !c.again && self.t >= c.secs())
    }

    /// True in the step in which the movement passes this moment.
    pub fn passes(&self, mark: &str) -> bool {
        let Some(c) = self.model.clips.get(self.clip) else { return false };
        let Some(at) = c.marks.get(mark).map(|f| f / super::model::FPS) else { return false };
        let (mut a, mut b) = (self.before, self.t);
        if c.again {
            let whole = (a / c.secs()).floor() * c.secs();
            a -= whole;
            b -= whole;
            return a <= at && at < b || b > c.secs() && at < b - c.secs();
        }
        a <= at && at < b
    }

    /// Metres per second at which the feet do not slide.
    pub fn speed(&self) -> f32 {
        self.model.clips.get(self.clip).map_or(0.0, |c| c.speed)
    }

    pub fn pose(&self) -> Pose {
        let mut pose = self.model.pose(self.clip, self.t);
        if let Some((old, since, fade)) = &self.old {
            pose.blend(old, 1.0 - smoothstep(0.0, 1.0, since / fade));
        }
        pose
    }
}

/// The black cat of the quarter.
pub struct Cat {
    pub actor: Actor,
    pub at: V3,
    /// The way it looks: 0 is towards -y.
    pub yaw: f32,
    /// What it looks at, in the world.
    pub target: Option<V3>,
    head: [f32; 2],
    pupil: f32,
    tap: f32,
    ear: f32,
    eyes: [f32; 3],
}

impl Cat {
    pub fn new(w: &World, clip: &str, at: V3, yaw: f32) -> Option<Self> {
        let actor = Actor::new(&w.library, Who::Cat, clip)?;
        let eyes = [[1.0, 0.72, 0.12], [0.45, 1.0, 0.35], [0.25, 0.85, 1.0]][(w.seed * 2.99) as usize % 3];
        Some(Self { actor, at, yaw, target: None, head: [0.0; 2], pupil: 0.6, tap: 0.0, ear: 0.0, eyes })
    }

    pub fn step(&mut self, w: &World, dt: f32) {
        self.actor.step(dt);
        // Its pupils know how bright it is, its tail knows the beat, and its ears hear every snare.
        ease(&mut self.pupil, (1.0 - 0.95 * w.level - w.audio.flash).clamp(0.05, 1.0), 0.25, dt);
        ease(&mut self.tap, w.kick, 0.05, dt);
        ease(&mut self.ear, w.snare, 0.03, dt);
        let mut goal = [0.0, 0.0];
        if let Some(target) = self.target {
            let d = target - (self.at + v3(0.0, 0.0, 0.35));
            let yaw = d.x.atan2(-d.y) - self.yaw;
            let yaw = (yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            let pitch = d.z.atan2((d.x * d.x + d.y * d.y).sqrt());
            // It cannot look behind itself.
            if yaw.abs() < 2.2 {
                goal = [yaw.clamp(-1.15, 1.15), pitch.clamp(-0.5, 0.75)];
            }
        }
        for (h, g) in self.head.iter_mut().zip(goal) {
            ease(h, g, 0.28, dt);
        }
    }

    pub fn draw(&self, w: &World, shot: &mut Shot, light: &Around, shade: f32) {
        let m = &self.actor.model;
        let mut pose = self.actor.pose();
        let t = w.t;
        // Asleep it keeps its tail around itself.
        let calm = if self.actor.is("sleep") { 0.12 } else { 1.0 };
        for (i, name) in ["tail.05", "tail.06", "tail.07", "tail.08"].iter().enumerate() {
            let k = (i + 1) as f32 * 0.25;
            pose.bend(m.bone(name), Quat::about(v3(0.0, 0.0, 1.0), k * calm * (0.22 * noise1(t * 0.7 - i as f32 * 0.25) + 0.30 * self.tap)));
        }
        for (name, s) in [("ear.L", 1.0), ("ear.R", -1.0)] {
            pose.bend(m.bone(name), Quat::about(v3(0.0, 1.0, 0.0), s * (0.16 * self.ear + 0.06 * noise1(t * 0.9 + s * 7.0))));
        }
        // Yaw and pitch are given in the room of the body; it faces -y there.
        let turn = |k: f32| Quat::yaw(self.head[0] * k) * Quat::about(v3(1.0, 0.0, 0.0), -self.head[1] * k);
        let bones = [("neck.01", 0.25), ("neck", 0.3), ("head", 0.45)].map(|(n, k)| (m.bone(n), turn(k)));
        let stand = pose.stand(m, &bones);
        let place = Place::new(self.at, Quat::yaw(self.yaw), 1.0);
        let eyes = [self.eyes[0], self.eyes[1], self.eyes[2], 1.0];
        shot.figure(m, place, &stand, [self.pupil, 0.55 + 0.6 * w.level, 0.0, 0.0], eyes, light);
        if shade > 0.0 {
            shot.glows.push(Glow::new(Air::Shade, self.at + v3(0.0, 0.0, 0.006), 0.30, [0.0; 3]).cover(shade));
        }
    }
}

/// Places a thing without bones, for example a car. `glow` is the colour of its lamps.
pub fn thing(shot: &mut Shot, w: &World, who: Who, place: Place, look: [f32; 4], glow: [f32; 4], light: &Around) {
    if let Some(m) = w.library.model(who) {
        let stand = m.pose(usize::MAX, 0.0).stand(&m, &[]);
        shot.figure(&m, place, &stand, look, glow, light);
    }
}

/// Somebody who walks through the rain, under an umbrella with a lamp in its shaft.
#[derive(Clone, Copy)]
pub struct Passer {
    pub at: V3,
    pub yaw: f32,
    /// Where in its step it is, as an angle, and how fast it walks.
    pub step: f32,
    pub speed: f32,
    /// How far the umbrella leans, in the world.
    pub lean: [f32; 2],
    pub open: f32,
    pub spin: f32,
    /// Some are taller; so their umbrellas pass each other.
    pub tall: f32,
    pub color: [f32; 3],
    pub lamp: f32,
    /// A ring of light that runs over the silk, and how strong it is.
    pub ring: [f32; 2],
}

/// The part of a step in which the foot stands on the ground.
const STAND: f32 = 0.58;

/// How far a leg is turned back, and how high its foot is, at a point of the circle of two steps.
/// On the ground the foot stays where it is while the body passes over it, then it swings forward.
fn stride(k: f32) -> (f32, f32) {
    let k = k.rem_euclid(1.0);
    if k < STAND {
        return (lerp(-0.42, 0.42, k / STAND), 0.0);
    }
    let k = (k - STAND) / (1.0 - STAND);
    (lerp(0.42, -0.42, smoothstep(0.0, 1.0, k)), (k * PI).sin())
}

/// Everybody with an umbrella shares one model.
pub struct Crowd {
    model: Arc<Model>,
    bones: [Option<usize>; 4],
    rest: Pose,
}

impl Crowd {
    /// How far a metre brings somebody in the circle of two steps, as an angle.
    pub const PACE: f32 = TAU / 1.35;

    pub fn new(library: &Library) -> Option<Self> {
        let model = library.model(Who::Walker)?;
        Some(Self { bones: ["body", "leg.L", "leg.R", "umbrella"].map(|n| model.bone(n)), rest: model.pose(usize::MAX, 0.0), model })
    }

    pub fn draw(&self, shot: &mut Shot, p: &Passer) {
        let mut pose = self.rest.clone();
        let [body, left, right, umbrella] = self.bones;
        let x = v3(1.0, 0.0, 0.0);
        let go = (p.speed / 0.9).min(1.0);
        for (leg, half) in [(left, 0.0), (right, 0.5)] {
            let (back, up) = stride(p.step / TAU + half);
            pose.bend(leg, Quat::about(x, back * go));
            if let Some(b) = leg {
                pose.0[b].t.z += 0.06 * up * go;
            }
        }
        // Tallest when one foot is right below, lowest when both are far apart.
        let bob = 0.026 * (2.0 * (p.step - 0.5 * STAND * TAU)).cos() * go;
        pose.bend(body, Quat::yaw(0.09 * p.step.sin()) * Quat::about(x, 0.05 * p.speed.min(2.0)));
        if let Some(b) = body {
            pose.0[b].t.z += bob;
        }
        if let Some(b) = umbrella {
            let u = &mut pose.0[b];
            u.t.z += bob + p.tall;
            // Its lean is known in the world, the bone lives in the room of the body.
            let lean = Quat::yaw(-p.yaw).turn(v3(p.lean[0], p.lean[1], 0.0));
            u.q = Quat::about(v3(-lean.y, lean.x, 0.0), lean.len()) * Quat::yaw(p.spin - p.yaw) * u.q;
            let k = p.open.clamp(0.30, 1.12);
            u.s = v3(k, k, 1.0);
        }
        let stand = pose.stand(&self.model, &[]);
        // Everybody stands in the light of the own lamp.
        let mut light = light_of(shot, p.at + v3(0.0, 0.0, 1.3)).map(|l| l.map(|c| c * 0.55));
        light[4] = p.color.map(|c| c * 0.45 * p.lamp);
        let [r, g, b] = p.color;
        shot.figure(&self.model, Place::new(p.at, Quat::yaw(p.yaw), 1.0), &stand, [p.lamp * 1.25, 0.8, p.ring[0], p.ring[1] * (0.4 + p.lamp)], [r, g, b, 0.35 + 1.6 * p.lamp], &light);
        shot.glows.push(Glow::new(Air::Halo, p.at + v3(0.0, 0.0, 0.10), 1.35, p.color.map(|c| c * 0.055 * p.lamp)));
    }
}

/// An animal made of light: `there` tells how much of it can be seen, `beat` moves its tail. The
/// last number of its light is the power.
pub struct Ghost {
    pub actor: Actor,
}

impl Ghost {
    pub fn new(w: &World, who: Who, t: f32) -> Option<Self> {
        let mut actor = Actor::new(&w.library, who, "swim")?;
        actor.t = t;
        Some(Self { actor })
    }

    pub fn draw(&self, shot: &mut Shot, place: Place, light: [f32; 4], there: f32, flicker: f32, beat: f32) {
        let m = &self.actor.model;
        let mut pose = self.actor.pose();
        for bone in ["spine.06", "spine.07", "fluke", "tail.03", "tail.04"] {
            pose.bend(m.bone(bone), Quat::about(v3(1.0, 0.0, 0.0), 0.10 * beat));
        }
        if let Some(b) = m.bone("rim").and_then(|b| pose.0.get_mut(b)) {
            // A jellyfish pulls its bell together.
            let k = 1.0 - 0.28 * beat.min(1.0);
            b.s = v3(b.s.x * k, b.s.y, b.s.z * k);
        }
        let stand = pose.stand(m, &[]);
        shot.figure(m, place, &stand, [there, flicker, 0.0, 0.0], light, &[[0.0; 3]; 6]);
    }
}

/// A tower of loudspeakers; `push` moves its cones, large, middle and small.
pub fn speaker(shot: &mut Shot, w: &World, place: Place, push: [f32; 3], glow: [f32; 4], light: &Around) {
    if let Some(m) = w.library.model(Who::Speaker) {
        let mut pose = m.pose(usize::MAX, 0.0);
        for (name, p) in ["low", "mid", "high"].into_iter().zip(push) {
            if let Some(b) = m.bone(name) {
                pose.0[b].t.y -= p;
            }
        }
        let stand = pose.stand(&m, &[]);
        shot.figure(&m, place, &stand, [0.0; 4], glow, light);
    }
}

/// Light of the baked place where somebody stands.
pub fn light_of(shot: &Shot, at: V3) -> Around {
    let lamps: &[[f32; 4]; GROUPS] = &shot.lamps;
    shot.stage.as_ref().map_or([[0.1; 3]; 6], |s| s.light_at(at, lamps))
}

/// The way from one place to another as a turn; models face -y.
pub fn facing(way: V3) -> f32 {
    if way.x.abs() + way.y.abs() < 1e-5 { 0.0 } else { way.y.atan2(way.x) + FRAC_PI_2 }
}
