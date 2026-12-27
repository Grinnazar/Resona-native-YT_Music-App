//! Small encounters in the dark that have nothing to do with the story. Nobody can tell which ones
//! will come, or when.

use egui::vec2;

use super::bits::Kind as Bit;
use super::figure::{Body, Pose, Who};
use super::solid::{v3, Painter, Place, Turn, V3};
use super::yard::{Floor, What as Thing};
use super::{World, BLUE, GREEN};
use crate::progress_bar::scene::rng::{ease, hash, lerp, noise1, smoothstep, Spring};
use crate::tale::canvas::{ink, shine};
use crate::tale::Tick;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    /// Somebody under a bed sheet follows her from stone to stone.
    Sheet,
    /// A gentleman looks out of his grave and greets.
    Riser,
    Owl,
    /// Lights that hop over the ground.
    Wisps,
    /// Comes down on a thread right before the lens.
    Spider,
    /// Crosses the moon. Sometimes she loses her hat.
    Witch,
    /// A falling star.
    Star,
    /// Stands far away between the trees and watches. With every shot he is a little closer.
    Stranger,
}

const ALL: [What; 8] = [What::Sheet, What::Riser, What::Owl, What::Wisps, What::Spider, What::Witch, What::Star, What::Stranger];

struct Caller {
    what: What,
    at: V3,
    /// To its right, seen from the camera.
    side: V3,
    age: f32,
    look: f32,
    body: Option<Body>,
    /// Number of the shot for which it took its place, and of the places before.
    shot: usize,
    places: usize,
    /// Seconds since then.
    here: f32,
    /// How far it has come out.
    out: Spring,
    /// Moves on the beat.
    hop: f32,
    turned: bool,
    flies: Option<V3>,
    gone: bool,
}

#[derive(Default)]
pub struct Callers {
    list: Vec<Caller>,
    /// Seconds until the next one, 0 before the first.
    pub wait: f32,
    last: Vec<What>,
    /// Number of the last shot.
    shot: usize,
    /// The hat of the witch on its way down to the cat.
    hat: Option<(V3, f32)>,
}

impl What {
    /// How long it stays.
    fn stay(self) -> f32 {
        match self {
            What::Sheet => 21.0,
            What::Riser => 5.6,
            What::Owl => 15.0,
            What::Wisps => 9.0,
            What::Spider => 6.0,
            What::Witch => 5.0,
            What::Star => 1.3,
            What::Stranger => 24.0,
        }
    }

    /// In how many shots it shows up.
    fn places(self) -> usize {
        match self {
            What::Sheet => 4,
            What::Owl | What::Stranger => 3,
            _ => 1,
        }
    }
}

/// A stone in the free third with a clear view of it.
fn stone(w: &mut World, near: f32, far: f32, fits: impl Fn(Thing) -> bool) -> Option<V3> {
    let eye = w.cam.at;
    let list: Vec<V3> = w
        .set
        .things
        .iter()
        .filter(|t| fits(t.what))
        .filter(|t| {
            (near..far).contains(&(t.at - eye).flat().len()) && w.in_free_third(t.at + V3::UP * 0.6) && w.clear(eye, t.at + V3::UP)
        })
        .map(|t| t.at)
        .collect();
    (!list.is_empty()).then(|| list[w.rng.below(list.len())])
}

/// A free place on the ground in the free third.
fn spot(w: &mut World, near: f32, far: f32) -> Option<V3> {
    let eye = w.cam.at;
    let yaw = w.free_side(eye, w.cam.to, w.cam.side.signum(), w.cam.zoom);
    for _ in 0..24 {
        let a = yaw + 0.16 * w.rng.signed();
        let at = eye.flat() + v3(a.sin(), 0.0, a.cos()) * w.rng.range(near, far);
        let apart = w.set.things.iter().all(|t| (t.at - at).flat().len() > t.what.bulk().0 + 0.55);
        if apart && w.in_free_third(at + V3::UP) && w.clear(eye, at + V3::UP * 1.2) {
            return Some(at);
        }
    }
    None
}

/// Looks for a place in the picture that begins right now; `n` counts the places before.
fn find(what: What, w: &mut World, n: usize) -> Option<V3> {
    let eye = w.cam.at;
    let dry = w.set.floor == Floor::Yard;
    match what {
        What::Sheet => {
            let at = stone(w, 3.0, 7.5, |t| matches!(t, Thing::Stone(_) | Thing::Cross | Thing::Celtic | Thing::Obelisk)).filter(|_| dry)?;
            Some(at + (at - eye).flat().unit() * 0.42)
        }
        What::Riser => {
            // Before the stone, where the grave is.
            let at = stone(w, 3.8, 7.0, |t| matches!(t, Thing::Stone(_) | Thing::Cross)).filter(|_| dry)?;
            Some(at + (eye - at).flat().unit() * 0.85)
        }
        What::Owl => {
            let at = stone(w, 2.6, 6.5, |t| matches!(t, Thing::Cross | Thing::Celtic | Thing::Obelisk | Thing::Stone(_)))?;
            let t = w.set.things.iter().find(|t| (t.at - at).len() < 0.01)?;
            let tall = match t.what {
                Thing::Cross => 1.30,
                Thing::Celtic => 2.28,
                Thing::Obelisk => 2.62,
                _ => 1.06,
            };
            let seat = t.at + t.turn.of(V3::UP * (tall * t.size));
            let free = w.crows.iter().all(|c| (c.at - seat).len() > 0.6) && w.on_screen(seat + V3::UP * 0.5).is_some_and(|s| s.1 > -0.46 * w.h);
            free.then_some(seat)
        }
        What::Wisps => spot(w, 6.0, 9.5),
        What::Stranger => {
            let (near, far) = [(10.0, 13.0), (6.6, 8.4), (4.0, 5.2)][n.min(2)];
            spot(w, near, far).filter(|_| dry && !w.met.contains(&Who::Reaper))
        }
        What::Spider => Some(V3::ZERO),
        What::Witch => {
            // Only when one can see the moon.
            let far = eye + w.sky.seen_moon(&w.cam.eye()) * 50.0;
            let (x, y, _) = w.on_screen(far)?;
            let free = (x + w.cam.side.signum() * w.shift).abs() < 0.62 * w.shift && y.abs() < 0.46 * w.h;
            (free && w.sky.sun < 0.1).then_some(far)
        }
        What::Star => {
            let a = w.free_side(eye, w.cam.to, w.cam.side.signum(), w.cam.zoom) + 0.10 * w.rng.signed();
            let far = eye + v3(a.sin(), 0.0, a.cos()) * 46.0;
            let up = far + V3::UP * w.rng.range(15.0, 22.0);
            (w.on_screen(up).is_some_and(|s| s.1 > -0.48 * w.h) && w.look.stars > 0.2).then_some(up)
        }
    }
}

impl Caller {
    fn settle(&mut self, at: V3, w: &World) {
        let eye = w.cam.at;
        let to = (at - eye).flat().unit();
        self.at = at;
        self.side = v3(to.z, 0.0, -to.x);
        self.shot = w.cam.count;
        self.here = 0.0;
        self.out = Spring { x: if self.what == What::Spider { -0.4 } else { 0.0 }, v: 0.0 };
        if let Some(b) = &mut self.body {
            let look = if self.what == What::Riser { eye - at } else { w.girl.at - at };
            if self.what == What::Stranger {
                b.size = 1.35;
            }
            b.place(if self.what == What::Riser { at - V3::UP * 1.75 } else { at }, look.x.atan2(look.z));
        }
    }
}

impl Callers {
    pub fn clear(&mut self) {
        self.list.clear();
        self.wait = self.wait.max(4.0);
    }

    pub fn step(&mut self, w: &mut World, t: &Tick, welcome: bool) {
        let (dt, a) = (t.dt, t.audio);
        if self.last.is_empty() && self.wait == 0.0 {
            self.wait = w.rng.range(7.0, 14.0);
        }
        self.wait -= dt;
        // They take their places with a new picture, so there is time to see them.
        let cut = w.cam.count != self.shot && w.cam.stands();
        if cut {
            self.shot = w.cam.count;
        }
        let fine = w.veil < 0.1 && w.cam.side.abs() > 0.9 && w.cam.age < 0.2;
        if cut {
            self.list.retain_mut(|c| {
                if c.what.places() == 1 || c.flies.is_some() {
                    return c.what != What::Spider;
                }
                c.places += 1;
                let next = if fine && c.places < c.what.places() { find(c.what, w, c.places) } else { None };
                next.is_some_and(|at| {
                    c.settle(at, w);
                    true
                })
            });
        }
        if cut && fine && self.wait <= 0.0 && welcome && self.list.is_empty() && t.left() > 6.0 {
            let inside = w.set.floor == Floor::Nave;
            let mut open: Vec<What> = ALL.into_iter().filter(|x| !self.last.contains(x) && (!inside || *x == What::Spider)).collect();
            while !open.is_empty() {
                let what = open.swap_remove(w.rng.below(open.len()));
                let Some(at) = find(what, w, 0) else { continue };
                let look = w.rng.unit();
                let body = match what {
                    What::Riser => Some(Who::Gent),
                    What::Stranger => Some(Who::Reaper),
                    _ => None,
                };
                let body = body.map(|who| {
                    let mut b = Body::new(who, at, 0.0);
                    b.sings = true;
                    b
                });
                let mut c = Caller { what, at, side: V3::ZERO, age: 0.0, look, body, shot: 0, places: 0, here: 0.0, out: Spring::default(), hop: 0.0, turned: false, flies: None, gone: false };
                c.settle(at, w);
                self.list.push(c);
                self.last.push(what);
                if self.last.len() > 5 {
                    self.last.remove(0);
                }
                w.cam.hold = if what == What::Riser { 5.4 } else { 3.6 };
                self.wait = w.rng.range(9.0, 20.0);
                break;
            }
        }

        for c in &mut self.list {
            c.age += dt;
            c.here += dt;
            if a.beat {
                c.hop = 1.0;
            }
            c.hop *= (-dt / 0.20).exp();
            let (age, stay) = (c.age, c.what.stay());
            match c.what {
                What::Sheet => {
                    // Out, a look around, back; out again on the other side.
                    let k = c.here;
                    let first = if c.places % 2 == 0 { 1.0 } else { -1.0 };
                    let to = if k < 0.25 { 0.0 } else if k < 2.3 { first } else if k < 3.0 || k > 5.6 { 0.0 } else { -first };
                    c.out.step(to, 1.5, 0.62, dt);
                }
                What::Riser => {
                    let k = age / stay;
                    let up = smoothstep(0.0, 0.16, k) - smoothstep(0.80, 1.0, k);
                    let rises = (0.02..0.18).contains(&k) || (0.80..0.97).contains(&k);
                    if rises && w.rng.rate(26.0, dt) {
                        let at = c.at + v3(w.rng.signed() * 0.3, 0.04, w.rng.signed() * 0.3);
                        let v = v3(w.rng.signed() * 0.8, 1.6, w.rng.signed() * 0.8);
                        w.bits.add(&mut w.rng, Bit::Splinter, at, v, 1.4, ink(74, 58, 52));
                    }
                    if let Some(b) = &mut c.body {
                        let y = lerp(-1.75, -0.86, up);
                        b.glide(c.at + V3::UP * y, dt);
                        b.at.y = y;
                        b.gaze = Some(w.cam.at);
                        b.pose = if k > 0.2 { Pose::Wave } else { Pose::Stand };
                        // He takes off his hat, and a little more than that.
                        ease(&mut b.toss, if (0.45..0.62).contains(&k) { 0.16 + 0.05 * c.hop } else { 0.0 }, 0.09, dt);
                        b.step(dt, a, w.wind);
                        b.at.y = y;
                    }
                }
                What::Owl => {
                    if a.snare {
                        c.turned = !c.turned;
                    }
                    let near = (w.girl.at - c.at).flat().len() < 1.3;
                    if c.flies.is_none() && (c.places + 1 == c.what.places() && c.here > 1.8 || near || a.drop > 0.0 && c.here > 1.0) {
                        let r = &mut w.rng;
                        c.flies = Some(c.side * (2.6 * r.signed().signum()) + v3(0.0, 1.0, 0.0));
                    }
                    if let Some(v) = &mut c.flies {
                        *v += (v3(v.x, 0.9, v.z) - *v) * dt;
                        c.at += *v * dt;
                    }
                }
                What::Wisps => {
                    let away = (c.at - w.girl.at).flat().unit();
                    c.at += (c.side * 0.35 * (c.look - 0.5).signum() + away * 0.25) * dt;
                }
                What::Spider => {
                    let k = age / stay;
                    let to = if k < 0.72 { 1.0 } else { -0.4 };
                    c.out.step(to + 0.10 * a.bass * f32::from(u8::from(k < 0.72)), 1.1, 0.42, dt);
                }
                What::Witch => {
                    let k = age / stay;
                    if k > 0.5 && !c.turned {
                        c.turned = true;
                        if !w.cat.hat && w.cat_here && w.rng.chance(0.75) {
                            self.hat = Some((w.cat.at + v3(0.7, 5.2, 0.4), 0.0));
                        }
                    }
                }
                What::Star => {}
                What::Stranger => {
                    if let Some(b) = &mut c.body {
                        b.gaze = Some(w.girl.eyes());
                        b.step(dt, a, w.wind);
                    }
                    c.gone |= w.sky.flash > 0.5 || (w.girl.at - c.at).flat().len() < 1.8;
                }
            }
            c.gone |= c.age > stay;
        }
        self.list.retain(|c| !c.gone);

        if let Some((at, age)) = &mut self.hat {
            // It sails down like a leaf and finds the only head of its size.
            *age += dt;
            let goal = w.cat.skull();
            let high = at.y - goal.y;
            let swing = v3((*age * 2.6).sin(), 0.0, (*age * 2.1).cos()) * (0.55 * smoothstep(0.2, 2.0, high));
            let to = goal.flat() + swing;
            at.x += (to.x - at.x) * (dt * 2.4).min(1.0);
            at.z += (to.z - at.z) * (dt * 2.4).min(1.0);
            at.y -= dt * 1.25 * (1.0 + 0.4 * (*age * 5.2).sin());
            if high < 0.12 {
                w.cat.hat = true;
                let p = goal;
                w.bits.burst(&mut w.rng, Bit::Mote, p, 0.7, 14, 1.4, |r| if r > 0.5 { shine(236, 150, 255) } else { shine(160, 255, 190) });
                self.hat = None;
            } else if !w.cat_here {
                self.hat = None;
            }
        }
    }

    pub fn draw(&self, p: &mut Painter, w: &World) {
        for c in &self.list {
            match c.what {
                What::Sheet => {
                    let k = c.out.x;
                    let duck = 0.30 * (1.0 - k.abs().min(1.0));
                    let at = c.at + c.side * (0.62 * k) + V3::UP * (0.05 * c.hop - duck + 0.03 * noise1(c.age * 1.4));
                    let f = ((c.age * 3.0) as usize) % 3;
                    p.card(&w.kit.sheets[f], at, 1.36, k < 0.0, true);
                }
                What::Riser | What::Stranger => {
                    if let Some(b) = &c.body {
                        p.tint = if c.what == What::Riser { [1.35; 3] } else { [0.62, 0.62, 0.72] };
                        b.draw(p, &w.kit.skins);
                        p.tint = [1.0; 3];
                    }
                }
                What::Owl => {
                    let near = p.view(c.at).z;
                    if near < 1.6 {
                        continue;
                    }
                    let f = if c.flies.is_some() {
                        4 + ((c.age * 5.0) as usize & 1)
                    } else if c.age.rem_euclid(3.3) < 0.14 {
                        1
                    } else {
                        [0, 2][usize::from(c.turned)]
                    };
                    let size = if c.flies.is_some() { 0.62 } else { 0.55 };
                    let flip = c.flies.map_or(c.look > 0.5, |v| p.turn.x.dot(v) < 0.0);
                    p.tint = [1.5; 3];
                    p.card(&w.kit.owls[f], c.at - V3::UP * 0.03, size * (1.0 + 0.05 * c.hop), flip, true);
                    p.tint = [1.0; 3];
                }
                What::Witch => {
                    let k = c.age / c.what.stay();
                    let far = p.air.far;
                    p.fogged(400.0);
                    let at = c.at + c.side * lerp(-15.0, 15.0, k) + V3::UP * (3.4 * (k - 0.5) - 2.3 + 0.8 * (c.age * 2.4).sin());
                    p.card(&w.kit.witches[(c.age * 6.0) as usize & 1], at, 5.4, false, false);
                    p.fogged(far);
                }
                _ => {}
            }
        }
        if let Some((at, age)) = self.hat {
            let turn = Turn::yaw(age * 2.0).then(&Turn::roll(0.45 * (age * 2.6).cos()));
            p.tint = [1.4; 3];
            w.cat.draw_cap(p, &Place::sized(at, turn, 1.5), &w.kit.skins);
            p.tint = [1.0; 3];
        }
    }

    pub fn shine(&self, p: &mut Painter, w: &World) {
        for c in &self.list {
            let fade = smoothstep(0.0, 0.7, c.age) * (1.0 - smoothstep(c.what.stay() - 1.2, c.what.stay(), c.age));
            match c.what {
                What::Wisps => {
                    for i in 0..7 {
                        let l = w.level(i * 2 + 3);
                        let h = hash(i as i32 * 7 + (c.look * 90.0) as i32);
                        // Every light jumps a little later than the one before it.
                        let ph = (c.age * 0.9 - i as f32 * 0.16 + h).rem_euclid(1.0);
                        let at = c.at + c.side * ((i as f32 - 3.0) * 0.62 + 0.3 * h) + v3(0.0, 0.16 + 0.75 * (4.0 * ph * (1.0 - ph)) * (0.5 + 0.7 * l), 0.4 * (h - 0.5));
                        let hue = if i % 3 == 0 { BLUE } else { GREEN };
                        p.halo(at, 0.46 + 0.3 * l, hue, (0.5 + 0.4 * l) * fade);
                        p.halo(at, 0.10, shine(236, 255, 236), 0.9 * fade);
                    }
                }
                What::Owl if c.flies.is_none() && c.age.rem_euclid(3.3) > 0.14 => {
                    p.halo(c.at + V3::UP * 0.36, 0.34, shine(255, 190, 90), 0.30 + 0.3 * c.hop);
                }
                What::Stranger => {
                    if let Some(b) = &c.body {
                        // Only his eyes tell that he is not a tree.
                        let blink = if c.age.rem_euclid(4.0) > 3.86 { 0.0 } else { 1.0 };
                        let e = b.eyes();
                        for s in [-0.055f32, 0.055] {
                            p.halo(e + b.right() * s + b.front() * 0.12, 0.07, shine(255, 236, 214), blink);
                        }
                    }
                }
                What::Star => {
                    let k = c.age / c.what.stay();
                    let far = p.air.far;
                    p.fogged(400.0);
                    let go = c.side * (16.0 * (c.look - 0.5).signum()) - V3::UP * 7.0;
                    let head = c.at + go * k;
                    let light = (4.0 * k * (1.0 - k)).min(1.0);
                    p.shaft(head, 0.26, head - go * (0.75 * k.min(0.7)), 0.04, shine(214, 236, 255), 1.6 * light);
                    p.halo(head, 2.0, shine(230, 244, 255), light);
                    p.fogged(far);
                }
                _ => {}
            }
        }
    }

    /// Right before the lens.
    pub fn over(&self, p: &mut Painter, w: &World) {
        for c in self.list.iter().filter(|c| c.what == What::Spider) {
            let h = p.c.h as f32;
            let x = p.c.w as f32 * 0.5 - w.cam.side.signum() * w.shift * (0.86 + 0.26 * c.look) + 5.0 * (c.age * 1.7).sin();
            let y = h * (0.34 * c.out.x + 0.02);
            let dark = ink(12, 10, 20);
            let (cx, cy) = (x.round(), y.round());
            p.c.line(vec2(cx, -1.0), vec2(cx, cy - 4.0), ink(92, 92, 112));
            // Legs in two joints; they tap to the high notes.
            for i in 0..8 {
                let (s, n) = (if i % 2 == 0 { -1.0f32 } else { 1.0 }, (i / 2) as f32);
                let tap = 1.6 * (c.age * 9.0 + i as f32 * 1.3).sin() * (0.25 + w.level(20 + i));
                let knee = vec2(cx + s * (6.0 + 1.2 * n), cy - 6.0 + 3.4 * n + tap);
                let foot = vec2(cx + s * (9.0 + 0.9 * (1.5 - n).abs()), cy - 1.0 + 4.6 * n + tap);
                p.c.line(vec2(cx + s * 2.0, cy - 1.0 + 0.8 * n), knee, dark);
                p.c.line(knee, foot, dark);
            }
            p.c.oval(vec2(cx, cy - 2.0), 4.6, 5.2, |u, v| {
                // A pale skull on its back.
                let skull = (u * 2.1).powi(2) + (v * 2.2 + 0.35).powi(2) < 1.0;
                let eye = ((u.abs() - 0.22) * 6.0).powi(2) + ((v + 0.2) * 6.0).powi(2) < 1.0;
                Some(if skull && !eye { ink(196, 188, 204) } else if u + v < -0.75 { ink(58, 50, 74) } else { dark })
            });
            p.c.oval(vec2(cx, cy + 4.6), 3.2, 2.8, |_, _| Some(dark));
            for s in [-1.0f32, 1.0] {
                p.c.put((cx + s * 1.6) as i32, (cy + 5.4) as i32, shine(255, 92, 110));
            }
        }
    }
}
