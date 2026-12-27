//! The voyage, told with chiptunes: a small ship carries a flame from the palm island to the dark
//! lighthouse. Every chapter of the song is an adventure on the way; what is won or broken stays
//! that way until the song is over, and the lights won on the way light up the tower in the end.

pub mod acts;
pub mod bits;
pub mod deep;
pub mod drift;
pub mod folk;
pub mod land;
pub mod life;
pub mod look;
pub mod passers;
pub mod rival;
pub mod sea;
pub mod ship;
pub mod sky;

use egui::{vec2, Vec2};

use super::canvas::{ink, mix_ink, shine, tone, Canvas, Ink};
use super::script::Cast;
use super::{Frame, Tick};
use crate::progress_bar::scene::rng::{ease, lerp, noise1, Rng, Spring};
use acts::{Act, Kind, Layer};
use bits::{Bits, Kind as Bit};
use deep::Deep;
use drift::Drift;
use folk::{Cat, Person, Pose, Purr, Who};
use land::{Land, Shape};
use life::{Gull, Shoal};
use look::Look;
use passers::{Passers, Where};
use sea::{Sea, Weather, RIDGES};
use ship::{Lantern, Livery, Ship};
use sky::Sky;

/// Light in the picture that is added at the very end.
#[derive(Debug, Clone, Copy)]
pub struct Glow {
    pub at: Vec2,
    pub r: f32,
    pub color: Ink,
    pub force: f32,
}

/// Everything all adventures share.
pub struct World {
    pub w: f32,
    pub h: f32,
    /// Width of the middle that cover and controls hide, in pixels.
    pub gap: f32,
    pub rng: Rng,
    pub time: f32,
    pub look: Look,
    turn: (Look, Look, f32, f32),
    pub sky: Sky,
    pub sea: Sea,
    pub deep: Deep,
    pub ship: Ship,
    pub captain: Person,
    /// Where the captain stands on the ship and wants to go.
    pub post: f32,
    pub goal: f32,
    deck: f32,
    pub wheel: Spring,
    pub cat: Cat,
    hop: Option<(Vec2, Vec2, f32, f32)>,
    pub bits: Bits,
    pub want: Weather,
    /// How fast we sail and want to sail, pixels a second.
    pub speed: f32,
    pub pace: f32,
    pub wind: f32,
    pub rain: f32,
    pub snow: f32,
    wet: f32,
    white: f32,
    pub shake: f32,
    heave: f32,
    drift_x: f32,
    /// Moves the ship away from its usual place, in pixels.
    pub lean_in: f32,
    pub glows: Vec<Glow>,
    pub land: Vec<Land>,
    pub shoals: Vec<Shoal>,
    pub gulls: Vec<Gull>,
    /// What may still come over the horizon while we sail, and how far until the next piece.
    pub shores: Vec<Shape>,
    ahead: [f32; 3],
    pub gust: f32,
}

impl World {
    fn new(seed: f32, frame: Frame) -> Self {
        let mut rng = Rng::new(seed, 0xB0A7);
        let (w, h) = (frame.w as f32, frame.h as f32);
        let sea = Sea::new(&mut rng, w, h);
        let mut ship = Ship::new(Livery::Ours, 1.0, vec2(w * 0.17, h * 0.63), &mut rng);
        ship.furl = 0.0;
        let cat = Cat::new(vec2(34.0, 27.0), folk::GINGER);
        Self {
            w,
            h,
            gap: frame.gap,
            time: 0.0,
            look: look::DAY,
            turn: (look::DAY, look::DAY, 1.0, 1.0),
            sky: Sky::new(&mut rng),
            deep: Deep::new(rng.unit()),
            captain: Person::new(Who::Captain, 0.37),
            post: -33.0,
            goal: -33.0,
            deck: Ship::deck(-33.0),
            wheel: Spring::default(),
            cat,
            hop: None,
            bits: Bits::default(),
            want: Weather::default(),
            speed: 0.0,
            pace: 20.0,
            wind: 60.0,
            rain: 0.0,
            snow: 0.0,
            wet: 0.0,
            white: 0.0,
            shake: 0.0,
            heave: 0.0,
            drift_x: 0.0,
            lean_in: 0.0,
            glows: Vec::new(),
            land: Vec::new(),
            shoals: Vec::new(),
            gulls: Vec::new(),
            shores: Vec::new(),
            ahead: [60.0, 90.0, 140.0],
            gust: 0.0,
            ship,
            sea,
            rng,
        }
    }

    /// Middle of the free space left and right of the controls.
    pub fn left(&self) -> f32 {
        (self.w - self.gap) * 0.25
    }

    pub fn right(&self) -> f32 {
        self.w - self.left()
    }

    /// Time of day and weather change over some seconds.
    pub fn turn_to(&mut self, look: Look, secs: f32) {
        self.turn = (self.now_look(), look, 0.0, secs.max(0.1));
    }

    fn now_look(&self) -> Look {
        let k = self.turn.2.clamp(0.0, 1.0);
        Look::blend(&self.turn.0, &self.turn.1, k * k * (3.0 - 2.0 * k))
    }

    pub fn glow(&mut self, at: Vec2, r: f32, color: Ink, force: f32) {
        self.glows.push(Glow { at, r, color, force });
    }

    /// The cat jumps to another place on the ship.
    pub fn cat_to(&mut self, u: f32, v: f32) {
        let to = vec2(u, v);
        if (self.cat.at - to).length() > 2.0 && self.hop.is_none() {
            let secs = 0.35 + (self.cat.at - to).length() * 0.006;
            self.hop = Some((self.cat.at, to, 0.0, secs));
            self.cat.mood = Purr::Leap;
        }
    }

    pub fn cat_busy(&self) -> bool {
        self.hop.is_some()
    }

    pub fn add_light(&mut self, color: Ink) {
        if self.ship.lights.len() < 15 {
            self.ship.lights.push(Lantern { color, age: 0.0 });
        }
    }

    /// Something new swims into the picture.
    pub fn add_shoal(&mut self, count: usize) {
        let y = lerp(self.sea.line + 16.0, self.h - 14.0, self.rng.unit());
        let from = if self.rng.chance(0.75) { self.w + 30.0 } else { -30.0 };
        let mut s = Shoal::new(&mut self.rng, count, vec2(from, y));
        let side = if self.rng.chance(0.5) { self.left() } else { self.right() };
        s.goal = vec2(side + self.rng.signed() * 30.0, y);
        self.shoals.push(s);
    }

    /// The old coasts vanish in the haze and these come out of it: shape, column as a part of the
    /// width, distance, size. They also keep coming while we sail on.
    pub fn scenery(&mut self, list: &[(Shape, f32, f32, f32)]) {
        for l in &mut self.land {
            l.leaving = true;
        }
        for (shape, at, scale, size) in list {
            let world = self.sea.world(at * self.w, *scale);
            let mut l = Land::new(*shape, world, *scale, *size, &mut self.rng);
            l.seen = 0.0;
            self.land.push(l);
        }
        self.shores = list.iter().map(|l| l.0).collect();
    }

    fn coast(&mut self, dt: f32) {
        for l in &mut self.land {
            l.seen = (l.seen + dt * if l.leaving { -0.28 } else { 0.30 }).clamp(0.0, 1.0);
        }
        self.land.retain(|l| !(l.leaving && l.seen <= 0.0));
        if self.shores.is_empty() {
            return;
        }
        for lane in 0..3 {
            let scale = [0.15, 0.28, 0.48][lane] * self.rng.range(0.9, 1.1);
            self.ahead[lane] -= self.speed * scale * dt;
            if self.ahead[lane] <= 0.0 {
                let shape = self.shores[self.rng.below(self.shores.len())];
                let size = self.rng.range(52.0, 92.0) * (0.55 + scale) * if matches!(shape, Shape::Coast | Shape::Palms) { 1.35 } else { 1.0 };
                let column = self.w + size * 0.7 + 8.0;
                let world = self.sea.world(column, scale);
                let l = Land::new(shape, world, scale, size, &mut self.rng);
                self.land.push(l);
                self.ahead[lane] = size + self.rng.range(70.0, 210.0) * (0.5 + scale);
            }
        }
    }

    /// Color of the water around a depth, for things that shine through it.
    pub fn water(&self) -> Ink {
        tone(self.look.sea[2])
    }

    fn step(&mut self, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        self.time += dt;
        self.glows.clear();
        self.turn.2 += dt / self.turn.3;
        self.look = self.now_look().flash(self.sky.flash);
        ease(&mut self.speed, self.pace, 1.8, dt);
        ease(&mut self.wet, self.rain, 1.6, dt);
        ease(&mut self.white, self.snow, 2.0, dt);
        self.shake *= (-dt / 0.22).exp();
        if a.kick {
            self.gust = 1.0;
        }
        self.gust *= (-dt / 0.22).exp();
        self.sky.step(dt, self.w, self.speed, &self.look, &a.bands);
        self.sea.step(dt, self.w, self.h, &self.want, self.speed, &a.bands, self.heave);
        self.deep.step(dt, self.deep.height, &a.bands);

        // The ship: sails thump with the bass drum.
        let wind = self.wind * (0.55 + 0.5 * a.loud) + 70.0 * self.gust * a.bass;
        self.ship.step(dt, &mut self.sea, wind);
        let home = self.left() - 1.0 + self.lean_in + 7.0 * noise1(self.time * 0.07);
        ease(&mut self.drift_x, home, 1.6, dt);
        self.ship.at.x = self.drift_x;
        let still = self.h * self.sea.now.line;
        let off = (self.ship.at.y - self.heave) - still;
        ease(&mut self.heave, -off * 0.45, 0.5, dt);
        self.spray(dt);
        self.crew(t);

        self.bits.step(dt, &self.sea, wind, self.speed, self.time);
        let (rng, sea) = (&mut self.rng, &self.sea);
        for s in &mut self.shoals {
            s.step(dt, rng, sea, a, self.speed * 0.5, self.h);
        }
        self.shoals.retain(|s| !s.gone());
        for g in &mut self.gulls {
            g.step(dt, self.time, a);
        }
        self.gulls.retain(|g| !(g.leaving && g.p.y < -20.0));
        self.coast(dt);
        let sea = &self.sea;
        self.land.retain(|l| sea.column(l.world, l.scale) + l.half() > -30.0);
    }

    /// Water thrown up by the bow, foam along the hull and the wake.
    fn spray(&mut self, dt: f32) {
        let foam = tone(self.look.sea[5]);
        let bow = vec2(self.ship.at.x + 34.0, self.sea.y(self.ship.at.x + 34.0));
        if self.ship.slam > 0.12 {
            let f = self.ship.slam.min(1.6);
            self.bits.splash(&mut self.rng, bow, 9.0, 60.0 + 95.0 * f, (24.0 * f) as usize + 6, foam);
            self.shake = self.shake.max(1.6 * f);
        }
        if self.speed > 6.0 {
            if self.rng.rate(self.speed * 0.42, dt) {
                self.bits.splash(&mut self.rng, bow, 3.0, 16.0 + self.speed * 0.8, 2, foam);
            }
            if self.rng.rate(self.speed * 0.30, dt) {
                let x = self.ship.at.x - 38.0 + self.rng.range(0.0, 70.0);
                let long = self.rng.range(3.0, 8.0);
                self.bits.add(Bit::Foam, vec2(x, self.sea.y(x)), Vec2::ZERO, self.rng.range(0.9, 2.4), long, foam);
            }
        }
    }

    fn crew(&mut self, t: &Tick) {
        let (dt, a) = (t.dt, t.audio);
        let far = self.goal - self.post;
        let mut walk = 0.0;
        if far.abs() > 1.0 {
            walk = 24.0 * far.signum();
            self.post += (walk * dt).clamp(-far.abs(), far.abs());
            self.captain.face = far.signum();
            self.captain.pose = Pose::Walk;
        }
        ease(&mut self.deck, Ship::deck(self.post), 0.09, dt);
        let steer = 0.5 * noise1(self.time * 0.33) + self.ship.tilt * 1.4;
        self.wheel.step(steer * 2.2, 0.8, 0.6, dt);
        self.captain.step(dt, a, walk);
        if let Some((from, to, k, secs)) = &mut self.hop {
            *k += dt / *secs;
            let arc = 4.0 * *k * (1.0 - *k);
            let high = 7.0 + (*to - *from).length() * 0.16;
            self.cat.at = *from + (*to - *from) * k.min(1.0) + vec2(0.0, arc.max(0.0) * high);
            self.cat.vel = vec2((to.x - from.x) / *secs, high * 4.0 * (1.0 - 2.0 * *k) / *secs);
            if *k >= 1.0 {
                self.cat.at = *to;
                self.cat.vel = Vec2::ZERO;
                self.cat.mood = Purr::Sit;
                self.hop = None;
            }
        }
        self.cat.step(dt, a);
    }

    /// Draws something that may be partly under water at the ship's distance.
    pub fn dip(&self, c: &mut Canvas, figure: &Canvas, x: i32, y: i32, light: &super::canvas::Light) {
        let water = self.water();
        c.paste_with(figure, x, y, light, |px, py, i| {
            let d = py as f32 - self.sea.y(px as f32);
            if d <= 0.0 {
                return Some(i);
            }
            let a = 0.55 + 0.03 * d + 0.5 * self.sea.now.front;
            (a < 0.97).then(|| mix_ink(i, water, a))
        });
    }

    /// A big bang: fire, smoke, splinters.
    pub fn explode(&mut self, at: Vec2, force: f32) {
        let n = (60.0 * force) as usize;
        self.bits.burst(&mut self.rng, Bit::Spark, at, 130.0 * force, n, 1.3, |r| if r > 0.6 { shine(255, 240, 170) } else if r > 0.25 { shine(255, 160, 60) } else { shine(255, 90, 50) });
        self.bits.burst(&mut self.rng, Bit::Splinter, at, 120.0 * force, n / 2, 3.5, |r| if r > 0.5 { ink(120, 80, 62) } else { ink(70, 50, 54) });
        for _ in 0..(12.0 * force) as usize {
            let v = vec2(self.rng.signed() * 40.0, -self.rng.range(4.0, 46.0)) * force;
            let p = at + vec2(self.rng.signed() * 12.0, self.rng.signed() * 8.0) * force;
            let life = self.rng.range(1.2, 2.8);
            self.bits.add(Bit::Smoke, p, v, life, 3.0 + 3.0 * force, ink(96, 88, 98));
        }
        self.glow(at, 60.0 * force, shine(255, 170, 80), 1.0);
        self.shake = self.shake.max(4.0 * force);
        self.sky.flash = self.sky.flash.max(0.35 * force.min(1.6));
    }

    /// True while the captain is where he should be.
    pub fn on_post(&self) -> bool {
        (self.goal - self.post).abs() < 1.2
    }
}

pub struct Voyage {
    pub w: World,
    cast: Cast<Kind>,
    act: Box<dyn Act>,
    old: Vec<Box<dyn Act>>,
    pub passers: Passers,
    pub drift: Drift,
    cel: Canvas,
    scrap: Canvas,
}

/// Salt for the choice of adventures.
const CAST: u32 = 0xCA57;

impl Voyage {
    pub fn new(seed: f32, frame: Frame, t: &Tick) -> Self {
        let cast = Cast::new(t.chapters, t.index, &mut Rng::new(seed, CAST), Kind::pool);
        Self::with_cast(seed, frame, t, cast)
    }

    pub fn with_cast(seed: f32, frame: Frame, t: &Tick, cast: Cast<Kind>) -> Self {
        let mut w = World::new(seed, frame);
        // Whoever joins in the middle of the song sees what has happened so far.
        for kind in cast.scenes.iter().take(t.index) {
            kind.keepsake(&mut w);
        }
        let mut act = cast.now.make();
        w.drift_x = w.left() - 1.0;
        act.begin(&mut w, t);
        w.turn.2 = 1.0;
        w.look = w.turn.1;
        w.sea.settle(&w.want);
        let mut me = Self { w, cast, act, old: Vec::new(), passers: Passers::default(), drift: Drift::default(), cel: Canvas::default(), scrap: Canvas::default() };
        // Let waves and sails find their shape before anyone looks.
        let still = Tick { dt: 1.0 / 60.0, audio: &Default::default(), ..*t };
        for _ in 0..90 {
            me.w.step(&still);
        }
        me
    }

    /// The song has been measured in the meantime, or was guessed wrong.
    pub fn replan(&mut self, t: &Tick, seed: f32) {
        self.cast.replan(t.chapters, t.index, t.pos, &mut Rng::new(seed, CAST), Kind::pool);
    }

    pub fn step(&mut self, t: &Tick) {
        if self.cast.turn(t.chapters, t.index) {
            let mut act = self.cast.now.make();
            act.begin(&mut self.w, t);
            self.old.push(std::mem::replace(&mut self.act, act));
        }
        self.w.step(t);
        self.act.step(&mut self.w, t);
        self.passers.step(&mut self.w, t);
        self.drift.step(&mut self.w, t);
        let w = &mut self.w;
        self.old.retain_mut(|a| !a.leave(w, t));
    }

    pub fn draw(&mut self, c: &mut Canvas) {
        let Self { w, act, old, cel, scrap, passers, drift, .. } = self;
        let look = w.look;
        let acts = || old.iter().chain(std::iter::once(&*act));
        w.sky.draw(c, &look, w.sea.horizon, w.time);
        for a in acts() {
            a.draw(c, scrap, w, Layer::Sky);
        }
        passers.draw(c, w, Where::Air);
        let mut near = 0.0;
        for k in 0..RIDGES {
            let far = near;
            near = w.sea.scale_of(k);
            for l in w.land.iter().filter(|l| l.scale > far && l.scale <= near) {
                let x = w.sea.column(l.world, l.scale);
                let y = if l.bob { w.sea.y_at(x, l.scale) } else { w.sea.row(l.scale) } + 1.0;
                l.draw(c, scrap, &look, x, y, w.wind * 0.4, w.time, w.gust);
            }
            for a in acts() {
                a.draw(c, scrap, w, Layer::Far(far, near));
            }
            w.sea.draw_ridge(c, &look, k);
            if k == 1 {
                passers.draw(c, w, Where::Horizon);
            }
            if k == RIDGES - 3 {
                w.sea.draw_mist(c, &look, false);
            }
        }
        w.sea.draw_window(c, &look);
        w.deep.draw(c, &w.sea, &look, w.time);
        for s in &w.shoals {
            s.draw(c, &w.sea, &look);
        }
        passers.draw(c, w, Where::Below);
        for a in acts() {
            a.draw(c, scrap, w, Layer::Under);
            a.draw(c, scrap, w, Layer::Back);
        }

        // The ship with everyone aboard.
        let up = |at: &dyn Fn(f32, f32) -> Vec2| ((at(0.0, 1.0) - at(0.0, 0.0)) * 0.4 + vec2(0.0, -0.6)).normalized();
        let wind = vec2(w.wind * 0.5, 0.0);
        let (post, deck, wheel, captain) = (w.post, w.deck, w.wheel.x, &w.captain);
        let cat = &w.cat;
        w.ship.draw(cel, |c, at| {
            let u = up(at);
            for a in acts() {
                a.aboard(c, at, u);
            }
            draw_wheel(c, at(-25.8, Ship::deck(-25.8) + 9.0), at(-25.8, Ship::deck(-25.8)), wheel);
            captain.draw(c, at(post, deck), u, wind);
            cat.draw(c, at(cat.at.x, cat.at.y), u, 1.0);
        });
        let light = super::canvas::Light {
            tint: look.tint,
            rim: look.rim,
            rim_from: (if look.orb_at[0] < 0.4 { -1 } else { 1 }, -1),
            haze: look.haze,
            fade: look.mist * 0.16,
            ..Default::default()
        };
        w.ship.paste(c, cel, &w.sea, &light, tone(look.sea[2]), 1.0 - w.sea.now.front);
        passers.draw(c, w, Where::Water);
        for a in acts() {
            a.draw(c, scrap, w, Layer::Front);
        }
        w.sea.draw_mist(c, &look, true);
        for (lane, k) in Sea::front_ridges().enumerate() {
            w.sea.draw_ridge(c, &look, k);
            if lane < 2 && w.sea.now.front > 0.1 {
                drift.draw(c, scrap, w, lane);
            }
        }
        let shine_through = [look.tint[0].max(0.35), look.tint[1].max(0.35), look.tint[2].max(0.35)];
        w.bits.draw(c, &w.sea, shine_through, w.time);
        for g in &w.gulls {
            g.draw(c, look.tint, 1.0);
        }
        for a in acts() {
            a.draw(c, scrap, w, Layer::Over);
        }
        if w.wet > 0.02 {
            bits::draw_rain(c, &w.sea, w.wet, 0.16 + w.wind * 0.0016, w.time, tone(look.clouds[0]));
        }
        if w.white > 0.02 {
            bits::draw_snow(c, w.white, w.wind, w.time, w.sea.travel * 0.6);
        }
        w.lamps(c);
        if w.shake > 0.5 {
            let (dx, dy) = (noise1(w.time * 31.0) * w.shake, noise1(w.time * 29.0 + 50.0) * w.shake);
            shift(c, dx.round() as i32, dy.round() as i32);
        }
    }
}

impl World {
    /// The ship's lamp, its lights and whatever else shines.
    fn lamps(&self, c: &mut Canvas) {
        let dark = self.look.dark;
        let lamp = self.ship.lamp_at() + vec2(0.5, 3.0);
        let flame = self.ship.flame * (0.86 + 0.14 * noise1(self.time * 8.0) + 0.25 * self.gust);
        let hue = self.ship.flame_color;
        let warm = [f32::from(hue[0]) / 255.0, f32::from(hue[1]) / 255.0 * 0.72, f32::from(hue[2]) / 255.0 * 0.45];
        c.lamp(lamp, 44.0 * flame.sqrt().max(0.1), warm, 0.62 * dark * flame);
        let deep = [hue[0], (f32::from(hue[1]) * 0.66) as u8, (f32::from(hue[2]) * 0.42) as u8, 255];
        c.glow(lamp, 30.0 * (0.5 + 0.5 * flame), deep, (0.10 + 0.42 * dark) * flame);
        c.glow(lamp, 9.0, hue, 0.6 * flame);
        // Reflection on the water below.
        if dark > 0.2 && self.sea.now.front < 0.8 {
            let y = self.sea.y(lamp.x);
            for i in 0..14 {
                let wob = noise1(self.time * 3.0 + i as f32 * 1.7) * 3.0;
                let half = 1.0 + 1.5 * noise1(self.time * 2.0 + i as f32 * 2.3).abs();
                for dx in -(half as i32)..=half as i32 {
                    c.add((lamp.x + wob) as i32 + dx, y as i32 + 1 + i, deep, 0.5 * dark * flame * (1.0 - i as f32 / 14.0));
                }
            }
        }
        for i in 0..self.ship.lights.len() {
            let (p, col) = self.ship.light_spot(i);
            let beat = 0.75 + 0.45 * self.gust;
            c.glow(p, 7.0 + 3.0 * dark, col, (0.25 + 0.35 * dark) * beat);
        }
        for g in &self.glows {
            c.glow(g.at, g.r, g.color, g.force);
        }
    }
}

fn draw_wheel(c: &mut Canvas, hub: Vec2, foot: Vec2, turn: f32) {
    c.limb(foot, 1.2, hub, 0.9, |_, s| if s > 0.0 { ink(120, 78, 56) } else { ink(84, 54, 48) });
    for i in 0..24 {
        let a = i as f32 / 24.0 * std::f32::consts::TAU;
        let p = hub + vec2(a.cos(), a.sin()) * 3.6;
        c.put(p.x.floor() as i32, p.y.floor() as i32, ink(176, 112, 70));
    }
    for i in 0..4 {
        let a = turn + i as f32 * std::f32::consts::FRAC_PI_4;
        let d = vec2(a.cos(), -a.sin()) * 5.2;
        c.line(hub - d, hub + d, ink(206, 142, 88));
    }
    c.put(hub.x as i32, hub.y as i32, ink(255, 206, 92));
}

/// Moves the finished picture by a few pixels.
fn shift(c: &mut Canvas, dx: i32, dy: i32) {
    if (dx, dy) == (0, 0) {
        return;
    }
    let old = c.px.clone();
    for y in 0..c.h {
        for x in 0..c.w {
            let (sx, sy) = ((x - dx).clamp(0, c.w - 1), (y - dy).clamp(0, c.h - 1));
            c.px[(y * c.w + x) as usize] = old[(sy * c.w + sx) as usize];
        }
    }
}

/// A ball of light on its way from one place to another; leaves a trail of sparks.
#[derive(Debug, Clone, Copy)]
pub struct Flight {
    pub from: Vec2,
    pub to: Vec2,
    pub k: f32,
    pub secs: f32,
    pub color: Ink,
    pub high: f32,
}

impl Flight {
    pub fn at(&self) -> Vec2 {
        let k = self.k.clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        self.from + (self.to - self.from) * k - vec2(0.0, 4.0 * k * (1.0 - k) * self.high)
    }

    /// Returns true when it has arrived.
    pub fn step(&mut self, dt: f32, w: &mut World) -> bool {
        self.k += dt / self.secs;
        let p = self.at();
        if w.rng.rate(40.0, dt) {
            let v = vec2(w.rng.signed() * 9.0, w.rng.signed() * 9.0);
            w.bits.add(Bit::Mote, p, v, 0.8, 1.0, self.color);
        }
        w.glow(p, 13.0, self.color, 0.8);
        w.glow(p, 4.0, shine(255, 255, 255), 0.9);
        self.k >= 1.0
    }
}

