//! The old bath house "moon's hot water" at night. The pool glows, every low note draws a figure
//! on it, and koi of light swim in it. Eyes open in the dark when a note sounds; when it gets loud
//! one sees whose they are. In the biggest moment the cat at the rim reaches for a fish.

use std::f32::consts::{PI, TAU};

use super::koi::Koi;
use super::weather::{blend, halos, hand, tint, Bits, Color, CYAN, GOLD, PINK, VIOLET};
use super::Act;
use crate::progress_bar::scene::rng::{ease, lerp, smoothstep};
use crate::tale::neon::film::{Air, Block, Glow, Shot, Sky, Stuff, GROUPS, RINGS};
use crate::tale::neon::folk::{facing, light_of, Around, Cat};
use crate::tale::neon::model::Set;
use crate::tale::neon::space::{v3, Eye, Quat, V3};
use crate::tale::neon::{Door, World};
use crate::tale::Tick;

const WATER: f32 = -0.22;
/// The fish shine right under the skin of the water.
const SKIN: f32 = 0.012;
const POOL: f32 = 3.4;
/// Seconds from the beginning of the movement until the paw is in the water.
const REACH: f32 = 1.967;
/// Where the others sit and watch: how far from the middle of the pool, how far round it from the
/// curious one, and how high.
const SEATS: [(f32, f32, f32); 6] = [(3.63, -0.27, 0.0), (4.35, 0.10, -0.12), (4.75, -0.14, -0.12), (3.66, 0.34, 0.0), (5.2, 0.27, -0.12), (4.2, -0.42, -0.12)];

/// Their colours, and which note makes them shine.
const FISH: [(Color, f32); 4] = [([1.0, 0.50, 0.13], 0.10), ([0.42, 0.95, 1.0], 0.34), ([1.0, 0.86, 0.36], 0.58), ([1.0, 0.94, 0.90], 0.80)];
/// So many of them stay with the cats at first, the others have the pool for themselves.
const HOME: usize = 3;
/// Where somebody walks on the rim, from the middle of the pool.
const WALK: f32 = 3.63;

struct Fish {
    body: Koi,
    power: f32,
    scare: f32,
}

struct Watcher {
    at: V3,
    note: usize,
    open: f32,
    look: f32,
    blink: f32,
    color: Color,
}

pub struct Bath {
    rings: [[f32; 4]; RINGS],
    next: usize,
    cat: Option<Cat>,
    /// Where the cat stands around the pool.
    turn: f32,
    side: f32,
    watchers: Vec<Watcher>,
    guests: Vec<Cat>,
    /// Somebody comes along the rim to join them, and how far it still is around the pool.
    walk: Option<(Cat, f32)>,
    fish: Vec<Fish>,
    /// Seconds until one of them wants to leap, and until the next one may.
    urge: f32,
    rest: f32,
    bits: Bits,
    figures: [f32; 3],
    light: f32,
    touched: f32,
    done: bool,
    along: f32,
    wait: f32,
    /// How far the camera has risen over the pool; after 1 it looks up again. And how far around
    /// it has gone.
    rise: f32,
    orbit: f32,
}

/// The pool shines at whoever sits around it.
fn shine(mut light: Around, at: V3, color: Color) -> Around {
    let to = (v3(0.0, 0.0, WATER) - at).unit();
    for (side, k) in light.iter_mut().zip([to.x, -to.x, to.y, -to.y, to.z, -to.z]) {
        for (s, c) in side.iter_mut().zip(color) {
            *s += c * k.max(0.0);
        }
    }
    light
}

impl Bath {
    pub fn new(w: &mut World, t: &Tick) -> Self {
        let side: f32 = if w.rng.chance(0.5) { 1.0 } else { -1.0 };
        let turn: f32 = 0.42 * side;
        let at = v3(turn.sin(), turn.cos(), 0.0) * (POOL + 0.112);
        let mut cat = Cat::new(w, "crouch", at, facing(-at));
        if let Some(c) = &mut cat {
            c.target = None;
        }
        let mut ledges: Vec<V3> = w.library.stage(Set::Bath).map(|s| s.marks("ledge").filter(|m| m.y > -3.0).collect()).unwrap_or_default();
        let mut watchers = Vec::new();
        for i in 0..14 {
            if ledges.is_empty() {
                break;
            }
            let at = ledges.swap_remove(w.rng.below(ledges.len()));
            let color = [GOLD, [0.5, 1.0, 0.4], CYAN, [1.0, 0.45, 0.2]][w.rng.below(4)];
            watchers.push(Watcher { at, note: i * 7 % 12, open: 0.0, look: 0.0, blink: w.rng.range(1.0, 7.0), color });
        }
        let paw = v3(turn.sin(), turn.cos(), 0.0) * (POOL + 0.112 - 0.210);
        let guests = SEATS.into_iter().filter_map(|(r, a, z)| {
            let at = v3((turn + a).sin() * r, (turn + a).cos() * r, z);
            let aside = 0.35 * w.rng.signed();
            let mut c = Cat::new(w, "sit", at, facing(paw - at) + aside)?;
            c.actor.t = w.rng.range(0.0, 6.0);
            c.target = Some(paw);
            Some(c)
        });
        let guests = guests.collect();
        let walk = Cat::new(w, "walk", v3(-turn.sin(), -turn.cos(), 0.0) * WALK, 0.0).map(|c| (c, 3.05));
        let fish = (0..FISH.len()).map(|i| {
            let a = turn + [0.35, -0.25, 0.05, PI][i];
            let r = [2.5, 2.2, 2.8, 1.8][i] + 0.1 * w.rng.signed();
            Fish { body: Koi::new(v3(a.sin() * r, a.cos() * r, WATER + SKIN), w.rng.range(0.0, TAU), 0.36 + 0.03 * i as f32), power: 0.3, scare: 0.0 }
        });
        let fish = fish.collect();
        Self {
            rings: [[0.0; 4]; RINGS],
            next: 0,
            cat,
            turn,
            side,
            watchers,
            guests,
            walk,
            fish,
            urge: -1.0,
            rest: 4.0,
            bits: Bits::default(),
            figures: [0.0; 3],
            light: 0.3,
            touched: 9.0,
            done: t.to_peak() < REACH,
            along: 0.0,
            wait: 6.0,
            rise: 0.0,
            orbit: 0.0,
        }
    }

    fn ring(&mut self, at: V3, high: f32) {
        self.rings[self.next % RINGS] = [at.x, at.y, 0.03, high];
        self.next += 1;
    }

    fn paw(&self) -> V3 {
        let at = v3(self.turn.sin(), self.turn.cos(), 0.0) * (POOL + 0.112 - 0.210);
        v3(at.x, at.y, WATER)
    }

    /// From the cat into the pool, and along the rim.
    fn axes(&self) -> [V3; 2] {
        let (s, c) = self.turn.sin_cos();
        [v3(-s, -c, 0.0), v3(c, -s, 0.0)]
    }

    /// The fish go round in front of the cats, later around the whole pool, and flee from a paw.
    fn swim(&mut self, w: &mut World, dt: f32) {
        let a = w.audio;
        let [inwards, round] = self.axes();
        let paw = self.paw();
        let wide = smoothstep(0.0, 1.0, self.rise);
        let place = |i: usize| {
            let n = i as f32;
            if i < HOME {
                let mid = (paw + inwards * (0.44 + 0.03 * n) + round * 0.10).lerp(v3(0.0, 0.1, WATER), wide);
                (mid, lerp(0.78 + 0.06 * n, 2.05 - 0.10 * n, wide), lerp(0.25 + 0.03 * n, 1.95 - 0.10 * n, wide))
            } else {
                (v3(0.0, -0.5 + 0.5 * wide, WATER), 1.35 - 0.35 * wide, 1.15 - 0.15 * wide)
            }
        };
        let angle = |at: V3, i: usize| {
            let (mid, long, broad) = place(i);
            ((at - mid).dot(inwards) / broad).atan2((at - mid).dot(round) / long)
        };
        let lead = self.fish.first().map_or(0.0, |f| angle(f.body.at, 0));
        let mut wet = Vec::new();
        for (i, f) in self.fish.iter_mut().enumerate() {
            let sound = w.band(FISH[i].1);
            ease(&mut f.power, 0.50 + 1.1 * sound + 0.45 * w.kick * a.bass, 0.07, dt);
            f.scare *= (-dt / 0.75).exp();
            let (mid, long, broad) = place(i);
            let on = angle(f.body.at, i);
            let next = on + 0.75;
            let mut goal = mid + round * (long * next.cos()) + inwards * (broad * next.sin());
            // They keep their distance to each other.
            let gap = if i < HOME { (lead + i as f32 * TAU / HOME as f32 - on).sin() } else { 0.0 };
            let mut pace = (0.36 + 0.55 * w.level + 0.40 * w.kick * a.bass + 0.25 * sound) * (1.0 + lerp(0.35, 0.60, wide) * gap);
            if f.scare > 0.12 {
                goal = f.body.at + (f.body.at - paw).unit();
                pace += 2.1 * f.scare;
            }
            let far = v3(f.body.at.x, f.body.at.y, 0.0).len();
            if far > 2.72 {
                goal = v3(0.0, 0.0, WATER);
            }
            wet.extend(f.body.step(goal, pace, WATER + SKIN, dt));
            if w.rng.rate(5.0 * f.body.speed, dt) {
                self.bits.dust(&mut w.rng, f.body.middle(), 0.012, 1.4, FISH[i].0);
            }
        }
        // One that swims along the rim is the best to look at in the air.
        self.urge -= dt;
        self.rest -= dt;
        let wild = self.rise > 0.3 && a.kick && a.bass > 0.4 && self.rest < 0.0 && w.rng.chance(0.4);
        if (a.drop > 0.0 && self.rest < 0.0) || wild {
            self.urge = 1.2;
        }
        if self.urge > 0.0 && self.touched > 0.30 {
            let ready = |f: &Fish| {
                let to = v3(f.body.way.cos(), f.body.way.sin(), 0.0);
                let land = f.body.at + to * 1.5;
                !f.body.flies() && to.dot(round).abs() > 0.72 && v3(land.x, land.y, 0.0).len() < 3.0
            };
            if let Some(f) = self.fish.iter_mut().find(|f| ready(f)) {
                f.body.leap(0.62 + 0.25 * w.level, 1.45);
                wet.push(f.body.at);
                self.urge = -1.0;
                self.rest = w.rng.range(5.0, 9.0);
            }
        }
        for at in wet {
            self.ring(at, 0.050);
            self.bits.sparks(&mut w.rng, at + v3(0.0, 0.0, 0.04), 22, 1.6, blend(PINK, [1.0; 3], 0.45));
        }
    }

    /// What somebody at a place looks at: a fish in the air, or the nearest one.
    fn prey(&self, from: V3) -> Option<V3> {
        let far = |f: &Fish| (f.body.at - from).len() - if f.body.flies() { 4.0 } else { 0.0 };
        self.fish.iter().min_by(|a, b| far(a).total_cmp(&far(b))).map(|f| f.body.middle())
    }

    fn eye(&self, w: &World) -> Eye {
        let paw = self.paw();
        let k = smoothstep(0.0, 1.0, self.along);
        let tall = (1.6 / w.aspect.max(0.5)).clamp(0.8, 1.9);
        // From the door, over the water, close to the cat, which is then beside the middle.
        let start = Eye { at: v3(-self.side * 2.2, -6.6, 1.55), look: v3(self.side * 0.2, 2.0, 1.75), roll: 0.0, open: 1.06 };
        let [inwards, round] = self.axes();
        let drift = (w.t * 0.13).sin();
        let at = paw + inwards * 1.12 - round * (0.50 + 0.14 * drift) + v3(0.0, 0.0, 0.84 + 0.06 * (w.t * 0.17).cos());
        let focus = paw + inwards * 0.06 + v3(0.0, 0.0, 0.07);
        let way = focus - at;
        let right = v3(way.y, -way.x, 0.0).unit();
        let end = Eye { at, look: focus - right * 0.22, roll: 0.03, open: 0.90 };
        let mut e = start.mix(&end, k);
        e.at.z += 0.5 * (k * PI).sin();
        // Afterwards it rises and goes around the pool, until the moon looks into the picture.
        let up = smoothstep(0.0, 1.0, self.rise);
        let a = self.turn + PI + self.side * (0.70 - self.orbit);
        let look = v3(self.turn.sin(), self.turn.cos(), -0.8).lerp(v3(0.2, 2.6, 1.45), smoothstep(0.7, 1.9, self.rise));
        let over = Eye { at: v3(a.sin() * 3.3, a.cos() * 3.3, 2.45), look, roll: 0.0, open: 1.02 };
        e = e.mix(&over, up);
        e.at.z += 0.45 * (up * PI).sin();
        let h = hand(w.t, w.seed, lerp(0.025, 0.007, k));
        e.at += h;
        e.look += h * -1.2;
        e.open = (e.open * tall.sqrt() * (1.0 - 0.01 * w.kick)).min(1.5);
        e
    }
}

impl Act for Bath {
    fn step(&mut self, w: &mut World, t: &Tick) {
        let (dt, a) = (t.dt, w.audio);
        // It arrives in time for the big moment.
        let way = (0.5 * t.chapter().len()).min(t.since() + t.to_peak().max(0.0) - REACH).clamp(6.0, 15.0);
        self.along = (self.along + dt / way).min(1.0);
        self.touched += dt;
        if a.kick {
            let p = w.rng.range(0.0, TAU);
            let r = w.rng.range(0.4, 2.6);
            self.ring(v3(p.cos() * r, p.sin() * r, 0.0), 0.016 + 0.022 * a.bass);
        }
        for r in &mut self.rings {
            r[2] += 1.5 * dt;
            r[3] *= (-dt * 0.95).exp();
        }
        for (i, (f, band)) in self.figures.iter_mut().zip([0.06, 0.18, 0.34]).enumerate() {
            let goal = (w.band(band) - 0.25).max(0.0) * [0.030, 0.018, 0.010][i];
            let tau = if goal > *f { 0.05 } else { 0.4 };
            ease(f, goal, tau, dt);
        }
        ease(&mut self.light, 0.25 + 0.75 * smoothstep(0.25, 0.85, w.level * (0.6 + 0.4 * w.heat)), 0.5, dt);

        // The paw is in the water when the song is at its biggest, and now and then in between.
        self.wait -= dt;
        let time = !self.done && t.to_peak() < REACH && t.to_peak() > REACH - 0.3;
        let idle = self.wait < 0.0 && a.beat && (t.to_peak() > 8.0 || t.to_peak() < -6.0) && t.left() > 5.0;
        if let Some(mut cat) = self.cat.take() {
            if (time || idle) && cat.actor.is("crouch") {
                cat.actor.play("reach", 0.25);
                self.done |= time;
                self.wait = w.rng.range(8.0, 14.0);
            }
            if cat.actor.is("reach") && cat.actor.done() {
                cat.actor.play("crouch", 0.4);
            }
            cat.step(w, dt);
            // It follows them with its head, but not with its nose in the water.
            let still = cat.actor.is("reach");
            cat.target = self.prey(cat.at).filter(|_| !still).map(|p| v3(p.x, p.y, cat.at.z + 0.33));
            if cat.actor.passes("touch") {
                let paw = self.paw();
                self.ring(paw, 0.085);
                self.touched = 0.0;
                self.urge = 2.5;
                for f in &mut self.fish {
                    f.scare = smoothstep(3.2, 0.8, (f.body.at - paw).len());
                }
                self.bits.sparks(&mut w.rng, paw + v3(0.0, 0.0, 0.03), 26, 1.5, blend(PINK, [1.0; 3], 0.3));
            }
            self.cat = Some(cat);
        }
        let mut guests = std::mem::take(&mut self.guests);
        for g in &mut guests {
            g.target = self.prey(g.at);
            g.step(w, dt);
        }
        self.guests = guests;
        if let Some((mut cat, mut away)) = self.walk.take() {
            if away > 0.66 {
                away -= cat.actor.speed() / WALK * dt;
                let on = self.turn + self.side * away;
                cat.at = v3(on.sin(), on.cos(), 0.0) * WALK;
                cat.yaw = facing(v3(-on.cos(), on.sin(), 0.0) * self.side);
            } else {
                cat.actor.play("sit", 0.6);
            }
            cat.target = self.prey(cat.at);
            cat.step(w, dt);
            self.walk = Some((cat, away));
        }
        self.swim(w, dt);
        // After the big moment there is time to look at the whole pool.
        if self.rise > 0.0 || (t.to_peak() < -3.4 && self.along >= 1.0 && t.left() > 6.0) {
            self.rise = (self.rise + dt / 7.0).min(2.5);
            self.orbit += dt * 0.065 * smoothstep(0.2, 0.8, self.rise);
        }
        let wake = (1.2 - self.touched).clamp(0.0, 1.0);
        for e in &mut self.watchers {
            e.blink -= dt;
            if e.blink < -0.14 {
                e.blink = w.rng.range(2.0, 7.0);
            }
            let goal = if e.blink < 0.0 { 0.0 } else { (1.5 * w.key(e.note) + 0.25 * w.level + wake).min(1.0) };
            let tau = if goal > e.open { 0.05 } else if e.blink < 0.0 { 0.03 } else { 0.7 };
            ease(&mut e.open, goal, tau, dt);
            ease(&mut e.look, (w.t * 0.31 + e.note as f32).sin(), 0.4, dt);
        }
        if w.rng.rate(7.0, dt) {
            let p = w.rng.range(0.0, TAU);
            let at = v3(p.cos() * 2.8, p.sin() * 2.8, WATER + 0.1);
            self.bits.steam(&mut w.rng, at, 0.7, tint(PINK, 0.05 + 0.10 * w.level));
        }
        if w.rng.rate(3.0 + 12.0 * w.level, dt) {
            let p = w.rng.range(0.0, TAU);
            let at = v3(p.cos() * 2.5, p.sin() * 2.5, WATER + 0.05);
            let color = blend(PINK, VIOLET, w.rng.unit());
            self.bits.dust(&mut w.rng, at, 0.022, 4.0, color);
        }
        self.bits.step(dt, w.t, WATER);
    }

    fn draw(&mut self, w: &World, shot: &mut Shot) {
        let a = &w.audio;
        shot.eye = self.eye(w);
        shot.stage = w.library.stage(Set::Bath);
        let touch = (-self.touched * 1.1).exp();
        let hue = blend(PINK, [1.0, 0.10, 0.80], 0.5 + 0.5 * (w.t * 0.1).sin());
        let deep = 0.35 + 0.55 * w.level + 0.35 * w.kick * a.bass + 1.3 * touch;
        let k = self.light;
        let power = [1.4 * deep, 0.40 + 0.5 * a.mid + 0.3 * k, 0.10 + 0.5 * k + 0.2 * a.bass, 0.35 + 0.8 * w.kick, 0.25 + 0.75 * k, 0.35 + 0.6 * a.high, 0.25 + 0.75 * k, 0.0];
        let colors: [Color; GROUPS] = [hue, [1.0, 0.72, 0.34], [1.0, 0.52, 0.26], [1.0, 0.2, 0.75], CYAN, VIOLET, PINK, [0.10, 0.14, 0.42]];
        for g in 0..GROUPS {
            let c = tint(colors[g], power[g]);
            shot.lamps[g] = [c[0], c[1], c[2], power[g]];
        }
        shot.lamps[7] = [0.05 + 0.03 * k, 0.07 + 0.03 * k, 0.22 + 0.08 * k, 1.0];
        shot.aux = [1.0; 16];
        // The lamps above the mirrors are an equaliser all around the room.
        for (i, a) in shot.aux[8..14].iter_mut().enumerate() {
            *a = 0.12 + 1.5 * w.band(0.05 + 0.15 * i as f32);
        }
        shot.sky = Sky::Night;
        shot.knobs[0] = [0.10, 0.03, 0.16, 0.35];
        shot.knobs[1] = [0.008, 0.012, 0.045, 1.5];
        shot.knobs[2] = [0.10, 0.05, 0.17, 0.35];
        shot.knobs[3] = [self.figures[0], self.figures[1], self.figures[2], 1.0];
        let fog = blend([0.020, 0.012, 0.045], tint(hue, 0.10), 0.35 * w.level + 0.5 * touch);
        shot.fog = [fog[0], fog[1], fog[2], 0.040];
        shot.mirror = Some(WATER);
        shot.wet = 0.0;
        shot.rings = self.rings;
        shot.look.exposure = 1.2 + 0.25 * touch;
        shot.look.split = 0.2 + 0.6 * touch;
        shot.blocks.push(Block::new(Stuff::Pool, v3(0.0, 0.0, WATER - 0.05), v3(POOL, POOL, 0.05), Quat::default()).color([1.0, 0.75, 0.95], 0.1).glow(tint(hue, 0.55 + 0.9 * deep), 0.0).pic([POOL + 0.01, 0.0, 0.0, 0.0]));
        shot.light(self.paw() + v3(0.0, 0.0, 0.25), 3.2, tint(PINK, 4.5 * touch));
        shot.light(v3(0.0, 0.0, 0.4), 6.0, tint(hue, 1.0 * deep));
        halos(shot, 0.9);
        shot.glows.push(Glow::new(Air::Halo, v3(0.0, 0.0, 0.2), 5.0, tint(hue, 0.045 * deep)));
        if touch > 0.02 {
            let r = 0.15 + 2.2 * self.touched;
            shot.glows.push(Glow::new(Air::Wave, self.paw() + v3(0.0, 0.0, 0.012), r, tint([1.0, 0.6, 0.9], 1.4 * touch)).extra([0.06, 0.0, 0.0, 0.0]));
        }
        for e in &self.watchers {
            let at = e.at + v3(-e.at.x, -e.at.y, 0.0).unit() * 0.12 + v3(0.0, 0.0, 0.33);
            shot.glows.push(Glow::new(Air::Eyes, at, 0.105, tint(e.color, 1.1)).extra([e.open, 1.0 - 0.8 * w.level, e.look, 0.0]));
        }
        // From far away they would be lost in the dark.
        let near = tint(hue, (0.10 + 0.22 * deep) * (0.6 + 1.2 * smoothstep(0.0, 1.0, self.rise)));
        for g in &self.guests {
            let mut light = shine(light_of(shot, g.at + v3(0.0, 0.0, 0.2)), g.at, near);
            light[5] = blend(light[5], tint(hue, 0.12 * deep), 0.6);
            g.draw(w, shot, &light, 0.5);
        }
        if let Some((cat, ..)) = &self.walk {
            let mut light = shine(light_of(shot, cat.at + v3(0.0, 0.0, 0.2)), cat.at, near);
            light[5] = blend(light[5], tint(hue, 0.20 * deep), 0.6);
            cat.draw(w, shot, &light, 0.4);
        }
        if let Some(signs) = w.library.signs() {
            if let Some(sign) = signs.get("koi") {
                for (f, (color, _)) in self.fish.iter().zip(FISH) {
                    f.body.draw(shot, sign, color, f.power);
                    shot.light(f.body.middle() + v3(0.0, 0.0, 0.05), 1.5, tint(color, 0.8 * f.power));
                }
            }
        }
        if let Some(cat) = &self.cat {
            let mut light = shine(light_of(shot, cat.at + v3(0.0, 0.0, 0.25)), cat.at, near);
            // The water lights it from below.
            light[5] = blend(light[5], tint(hue, 0.30 * deep), 0.7);
            cat.draw(w, shot, &light, 0.35);
        }
        self.bits.draw(shot);
    }

    fn door(&self, _w: &World) -> Option<Door> {
        // Into the water.
        Some(Door { at: v3(0.0, 0.4, WATER + 0.01), face: v3(0.0, -0.15, 1.0), half: 1.1, water: Some(PINK) })
    }
}
