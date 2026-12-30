//! The wanderer: a small figure in a hooded cloak with a long scarf, carrying a fallen star in a
//! lantern. Feet stand where they step, cloth and lantern hang on what the body does.

use egui::{vec2, Vec2};

use super::pen::{bend, Pen, Tint};
use super::World;
use crate::progress_bar::scene::rng::{ease, lerp, mix_rgb, noise1, scale_rgb, smoothstep, Rgb, Spring};
use crate::tale::cloth::{Chain, Pull};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    /// Stands, or walks when there is any speed.
    Up,
    Sit,
    Kneel,
    /// One arm stretched out to something ahead.
    Reach,
    /// The lantern held high.
    Lift,
    /// On the back of an animal.
    Ride,
    /// Both arms thrown up.
    Cheer,
}

/// Where hip, feet and hands are, in hundredths of the height.
#[derive(Debug, Clone, Copy)]
struct Stand {
    hip: Vec2,
    lean: f32,
    feet: [Vec2; 2],
    /// Hands measured from the shoulder; the first one holds the staff.
    hands: [Vec2; 2],
    head: f32,
}

impl Pose {
    fn stand(self) -> Stand {
        let s = |hx, hy, lean, f: [f32; 4], h: [f32; 4], head| Stand { hip: vec2(hx, hy), lean, feet: [vec2(f[0], f[1]), vec2(f[2], f[3])], hands: [vec2(h[0], h[1]), vec2(h[2], h[3])], head };
        match self {
            Pose::Up => s(0.0, 43.0, 0.03, [6.0, 0.0, -5.0, 0.0], [15.0, -7.0, -4.0, -22.0], 0.0),
            Pose::Sit => s(-2.0, 11.0, -0.05, [25.0, 0.0, 19.0, 0.0], [17.0, -8.0, 12.0, -17.0], -0.12),
            Pose::Kneel => s(-3.0, 24.0, 0.32, [13.0, 0.0, -19.0, 0.0], [17.0, -17.0, 19.0, -14.0], 0.30),
            Pose::Reach => s(1.0, 42.5, 0.10, [9.0, 0.0, -9.0, 0.0], [10.0, -13.0, 22.0, 4.0], -0.10),
            Pose::Lift => s(0.0, 44.0, -0.06, [6.0, 0.0, -6.0, 0.0], [13.0, 17.0, -8.0, -18.0], -0.32),
            Pose::Ride => s(0.0, 12.0, 0.18, [11.0, -14.0, 5.0, -14.0], [16.0, -4.0, 18.0, -9.0], 0.05),
            Pose::Cheer => s(0.0, 45.0, -0.10, [8.0, 0.0, -8.0, 0.0], [15.0, 19.0, -13.0, 20.0], -0.38),
        }
    }
}

/// Colours of the clothes.
#[derive(Debug, Clone, Copy)]
pub struct Dress {
    pub cloak: [Rgb; 2],
    pub scarf: [Rgb; 2],
    pub ink: Rgb,
}

pub const RED: Dress = Dress { cloak: [[0.80, 0.16, 0.11], [0.45, 0.06, 0.08]], scarf: [[0.98, 0.84, 0.56], [0.79, 0.52, 0.28]], ink: [0.10, 0.04, 0.05] };
pub const BLUE: Dress = Dress { cloak: [[0.17, 0.24, 0.52], [0.07, 0.10, 0.28]], scarf: [[0.99, 0.72, 0.30], [0.83, 0.38, 0.17]], ink: [0.02, 0.03, 0.09] };
pub const DARK: Dress = Dress { cloak: [[0.13, 0.13, 0.19], [0.05, 0.05, 0.09]], scarf: [[0.95, 0.33, 0.22], [0.62, 0.12, 0.13]], ink: [0.01, 0.01, 0.03] };
pub const PALE: Dress = Dress { cloak: [[0.95, 0.92, 0.85], [0.66, 0.64, 0.68]], scarf: [[0.90, 0.26, 0.18], [0.55, 0.09, 0.12]], ink: [0.09, 0.08, 0.13] };

pub struct Walker {
    /// Ground between the feet.
    pub at: Vec2,
    /// Height in units is a hundred times this.
    pub s: f32,
    /// Looks to the right (1) or left (-1).
    pub face: f32,
    /// Units per second along the ground.
    pub speed: f32,
    pub pose: Pose,
    pub dress: Dress,
    /// Slope of the ground.
    pub slope: f32,
    pub wind: f32,
    /// 0 = empty lantern, 1 = the star shines in it.
    pub star: f32,
    pub staff: bool,
    /// Where the eyes look, in the picture.
    pub gaze: Option<Vec2>,
    /// Height at which the scarf comes to lie, if that is not where the feet are.
    pub floor: Option<f32>,
    phase: f32,
    walk: f32,
    parts: [Spring; 11],
    turn: Spring,
    look: f32,
    blink: f32,
    hem: Spring,
    tip: Spring,
    last: Vec2,
    push: Vec2,
    scarf: Chain,
    lamp: Chain,
}

/// Two bones from `a` to `b`; returns the joint. `side` says which way it bends.
pub fn joint(a: Vec2, b: Vec2, l1: f32, l2: f32, side: f32) -> Vec2 {
    let d = b - a;
    let len = d.length().clamp((l1 - l2).abs() + 0.01, l1 + l2 - 0.01);
    let dir = if d.length() > 1e-4 { d.normalized() } else { vec2(0.0, 1.0) };
    let k = (l1 * l1 - l2 * l2 + len * len) / (2.0 * len);
    let h = (l1 * l1 - k * k).max(0.0).sqrt();
    a + dir * k + vec2(-dir.y, dir.x) * h * side
}

impl Walker {
    pub fn new(at: Vec2, s: f32, face: f32, dress: Dress) -> Self {
        let st = Pose::Up.stand();
        let flat = Self::flat(&st);
        let neck = at + vec2(0.0, -76.0 * s);
        Self {
            at,
            s,
            face,
            speed: 0.0,
            pose: Pose::Up,
            dress,
            slope: 0.0,
            wind: 0.0,
            star: 1.0,
            staff: true,
            gaze: None,
            floor: None,
            phase: 0.0,
            walk: 0.0,
            parts: std::array::from_fn(|i| Spring { x: flat[i], v: 0.0 }),
            turn: Spring { x: face, v: 0.0 },
            look: 0.0,
            blink: 0.0,
            hem: Spring::default(),
            tip: Spring::default(),
            last: at,
            push: Vec2::ZERO,
            scarf: Chain::new(15, 5.6 * s, neck, vec2(-face * 0.8, 0.6)),
            lamp: Chain::new(4, 3.6 * s, neck + vec2(face * 30.0 * s, -30.0 * s), vec2(0.0, 1.0)),
        }
    }

    fn flat(s: &Stand) -> [f32; 11] {
        [s.hip.x, s.hip.y, s.lean, s.feet[0].x, s.feet[0].y, s.feet[1].x, s.feet[1].y, s.hands[0].x, s.hands[0].y, s.hands[1].x, s.hands[1].y]
    }

    /// Puts the figure somewhere else at once, with everything that hangs on it.
    pub fn place(&mut self, at: Vec2) {
        let by = at - self.at;
        self.at = at;
        self.last = at;
        self.scarf.shift(by);
        self.lamp.shift(by);
    }

    /// Body coordinates (forward, up) to the picture.
    fn out(&self, x: f32, y: f32) -> Vec2 {
        self.at + vec2(self.turn.x * x, -y) * self.s
    }

    /// Length of one whole step cycle in hundredths of the height.
    fn stride(&self) -> f32 {
        let v = self.speed.abs() / self.s.max(0.01);
        46.0 + 0.22 * v.min(180.0)
    }

    fn now(&self) -> Stand {
        let p = &self.parts;
        let mut s = Stand {
            hip: vec2(p[0].x, p[1].x),
            lean: p[2].x,
            feet: [vec2(p[3].x, p[4].x), vec2(p[5].x, p[6].x)],
            hands: [vec2(p[7].x, p[8].x), vec2(p[9].x, p[10].x)],
            head: 0.0,
        };
        s.head = self.look;
        if self.walk > 0.001 {
            let half = self.stride() * 0.30;
            let back = if self.speed * self.face < 0.0 { -1.0 } else { 1.0 };
            for (i, foot) in s.feet.iter_mut().enumerate() {
                let t = (self.phase + i as f32 * 0.5).rem_euclid(1.0);
                // On the ground for 60 % of the time, moving with it.
                let (x, y) = if t < 0.6 {
                    (lerp(half, -half, t / 0.6), 0.0)
                } else {
                    let k = (t - 0.6) / 0.4;
                    (lerp(-half, half, smoothstep(0.0, 1.0, k)), (k * std::f32::consts::PI).sin() * 7.5)
                };
                *foot += (vec2(x * back + 1.0, y) - *foot) * self.walk;
            }
            let bob = (self.phase * 2.0 * std::f32::consts::TAU).cos();
            s.hip.y += (-1.2 + 1.3 * bob) * self.walk;
            s.lean += 0.10 * self.walk * back;
            let swing = (self.phase * std::f32::consts::TAU).sin() * self.walk;
            s.hands[1].x += 11.0 * swing;
            s.hands[1].y += 2.0 * swing.abs();
            s.hands[0].x -= 2.5 * swing;
        }
        s
    }

    fn shoulder(&self, s: &Stand) -> Vec2 {
        s.hip + vec2(s.lean.sin(), s.lean.cos()) * 30.0
    }

    pub fn head(&self) -> Vec2 {
        let s = self.now();
        let q = s.hip + vec2(s.lean.sin(), s.lean.cos()) * 43.0;
        self.out(q.x, q.y)
    }

    /// Hand that holds the staff, and the free one.
    pub fn hand(&self, i: usize) -> Vec2 {
        let s = self.now();
        let q = self.shoulder(&s) + s.hands[i];
        self.out(q.x, q.y)
    }

    fn staff_top(&self) -> Vec2 {
        let hand = self.hand(0);
        let tilt = 0.10 + 0.5 * self.parts[2].x;
        hand + vec2(self.turn.x * tilt.sin(), -tilt.cos()) * 46.0 * self.s
    }

    pub fn lamp(&self) -> Vec2 {
        self.lamp.tip() + vec2(0.0, 6.0 * self.s)
    }

    pub fn step(&mut self, w: &World, dt: f32) {
        let goal = Self::flat(&self.pose.stand());
        for (i, (p, g)) in self.parts.iter_mut().zip(goal).enumerate() {
            // Hands are quicker than the hip.
            p.step(g, if i >= 7 { 1.9 } else { 1.5 }, 0.82, dt);
        }
        self.turn.step(self.face, 2.2, 0.9, dt);
        let v = self.speed.abs() / self.s.max(0.01);
        ease(&mut self.walk, if self.pose == Pose::Up && v > 3.0 { 1.0 } else { 0.0 }, 0.18, dt);
        // While a foot is on the ground it moves exactly as fast as the ground does.
        self.phase = (self.phase + v * dt / self.stride()).rem_euclid(1.0);
        let head = self.head();
        let look = self.gaze.map_or(self.pose.stand().head, |g| {
            let d = g - head;
            (d.y.atan2((d.x * self.face).max(0.4 * d.y.abs() + 1.0))).clamp(-0.7, 0.6)
        });
        ease(&mut self.look, look, 0.25, dt);
        self.blink -= dt;
        if self.blink < -0.13 {
            self.blink = 1.4 + 3.5 * (0.5 + 0.5 * noise1(w.t * 3.7 + self.s * 10.0));
        }
        let moved = (self.at - self.last) / dt.max(1e-3);
        self.last = self.at;
        self.push += (moved - self.push) * (1.0 - (-dt / 0.10).exp());
        // What the air does to cloth: wind, and the way we go.
        let air = self.wind - self.push.x.clamp(-900.0, 900.0) - self.speed * 0.9;
        self.hem.step((air / (150.0 * self.s.max(0.05))).clamp(-1.6, 1.6), 1.3, 0.35, dt);
        self.tip.step((air / (190.0 * self.s.max(0.05))).clamp(-1.4, 1.4), 1.7, 0.30, dt);
        let s = self.now();
        let neck = s.hip + vec2(s.lean.sin(), s.lean.cos()) * 34.0;
        let neck = self.out(neck.x - 4.0, neck.y);
        let k = self.s;
        self.scarf.step(dt, neck, &Pull { gravity: 230.0 * k, wind: vec2(air * 2.6 - self.face * 60.0 * k, -30.0 * k - 0.4 * air.abs()), flutter: 0.9, drag: 2.4, ..Pull::default() }, w.t + self.s);
        // It lies on the ground instead of hanging into it.
        let floor = self.floor.unwrap_or(self.at.y) - 1.5 * k;
        for p in &mut self.scarf.p {
            p.y = p.y.min(floor);
        }
        let top = self.staff_top();
        self.lamp.step(dt, top, &Pull { gravity: 700.0 * k, wind: vec2(air * 0.8, 0.0), flutter: 0.4, drag: 1.3, ..Pull::default() }, w.t);
    }

    pub fn draw(&self, pen: &mut Pen, w: &World) {
        let (k, d) = (self.s, &self.dress);
        let s = self.now();
        let q = |v: Vec2| self.out(v.x, v.y);
        let line = (0.9 * k).max(0.55);
        let dir = vec2(s.lean.sin(), s.lean.cos());
        let side = vec2(dir.y, -dir.x);
        let body = |along: f32, off: f32| s.hip + dir * along + side * off;
        let ink = d.ink;

        // Scarf behind everything.
        let n = self.scarf.p.len();
        for i in 0..n - 1 {
            let (a, b) = (self.scarf.p[i], self.scarf.p[i + 1]);
            let t = i as f32 / n as f32;
            let half = k * (3.6 - 1.0 * t);
            pen.line(a, half + line, b, half + line, ink);
        }
        for i in 0..n - 1 {
            let (a, b) = (self.scarf.p[i], self.scarf.p[i + 1]);
            let t = i as f32 / n as f32;
            let half = k * (3.6 - 1.0 * t);
            // It turns in the wind: the back is darker.
            let back = smoothstep(-0.15, 0.35, ((b - a).normalized().y * self.turn.x.signum() + 0.4 * noise1(w.t * 1.7 - t * 4.0)) * 0.8);
            pen.line(a, half, b, half, mix_rgb(d.scarf[0], d.scarf[1], back));
        }
        for i in [5, 9, 12] {
            pen.glint(self.scarf.p[i], 0.8 * k, 5.0, 0.4, Tint([1.0, 0.95, 0.8], 0.35 + 0.65 * w.band(i as f32 / 13.0)));
        }

        // Arm in the back.
        let shoulder = self.shoulder(&s);
        self.arm(pen, shoulder + side * -2.0, shoulder + s.hands[1], true);

        // Legs.
        for i in [1, 0] {
            let hip = s.hip + vec2(if i == 0 { 2.0 } else { -2.0 }, 0.0);
            let lift = self.slope * s.feet[i].x;
            let foot = s.feet[i] + vec2(0.0, lift);
            let ankle = foot + vec2(-1.0, 3.0);
            let knee = joint(hip, ankle, 21.5, 21.5, 1.0);
            let c = if i == 0 { mix_rgb(ink, d.cloak[1], 0.45) } else { mix_rgb(ink, d.cloak[1], 0.15) };
            pen.line(q(hip), 4.4 * k, q(knee), 3.6 * k, c);
            pen.line(q(knee), 3.6 * k, q(ankle), 2.7 * k, c);
            pen.line(q(foot + vec2(-2.5, 2.2)), 2.7 * k, q(foot + vec2(5.0, 1.7)), 2.0 * k, ink);
        }

        // Cloak: from the shoulders to a hem that swings.
        let sits = smoothstep(34.0, 14.0, s.hip.y);
        let fly = self.hem.x * self.turn.x.signum();
        let wave = |i: f32| 1.6 * noise1(w.t * 2.3 + i * 1.7) * (0.4 + self.hem.x.abs());
        let low = lerp(17.0, 1.5, sits);
        let knee = joint(s.hip, s.feet[0] + vec2(-1.0, 3.0), 21.5, 21.5, 1.0);
        let front = vec2((s.feet[0].x * 0.55 + 9.0).max(knee.x + 4.0) + 3.0 * fly.max(0.0), low + 4.0 + 5.0 * fly.abs());
        let rear = vec2((s.feet[1].x * 0.5 - 12.0).min(s.hip.x - 11.0) + 15.0 * fly, low - 1.0 + 9.0 * fly.abs());
        let hem = |t: f32| {
            let p = rear + (front - rear) * t;
            p + vec2(0.0, -2.6 * (t * std::f32::consts::PI).sin() + wave(t * 4.0))
        };
        let shape = bend(
            &[body(33.0, -5.0), body(24.0, -9.5), body(2.0, -11.0 + 3.0 * fly), rear, hem(0.33), hem(0.66), front, body(4.0, 9.0 + 1.5 * fly.max(0.0)), body(24.0, 8.0), body(33.0, 4.5)].map(q),
            true,
            5,
        );
        let (light, shade) = (d.cloak[0], d.cloak[1]);
        let lit = self.star * 0.35;
        let warm = mix_rgb(light, [1.0, 0.86, 0.55], lit * 0.5);
        let (from, to) = (q(body(0.0, -12.0)), q(body(0.0, 13.0)));
        let span = to - from;
        pen.cut_with(&shape, |p| mix_rgb(shade, warm, smoothstep(0.15, 0.95, (p - from).dot(span) / span.length_sq().max(1e-3))).into(), ink, line);
        // Folds.
        for i in 0..4 {
            let t = 0.16 + 0.22 * i as f32;
            let a = body(24.0 - 3.0 * (i % 2) as f32, -6.0 + 13.0 * t);
            let b = hem(t);
            let m = (a + b) * 0.5 + vec2(1.5 * fly - 1.0, 0.0);
            pen.stroke(&bend(&[a, m, b].map(q), false, 5), Tint(ink, 0.75), |t| line * (0.35 + 0.75 * t));
        }
        // Border of the cloak, stitched with small stars.
        for i in 0..5 {
            let p = q(hem(0.10 + 0.20 * i as f32) + vec2(0.0, 3.4));
            pen.dot(p, 0.85 * k, Tint(d.scarf[0], 0.9));
        }

        // Head in its hood.
        let head = body(44.0, 1.2);
        let (sn, cs) = s.head.sin_cos();
        let h = |x: f32, y: f32| head + vec2(x * cs + y * sn, -x * sn + y * cs);
        let wag = self.tip.x * self.turn.x.signum();
        let tail = h(-17.0 + 9.0 * wag.clamp(-0.6, 1.6), 9.0 - 6.0 * (1.0 - wag.abs()).max(0.0) + 5.0 * wag.abs());
        let hood = bend(&[h(9.0, -9.5), h(11.0, 1.0), h(7.5, 9.5), h(-1.0, 12.5), h(-9.0, 10.0), tail, h(-10.5, 0.5), h(-8.0, -9.0), h(0.0, -12.0)].map(q), true, 5);
        pen.cut_with(&hood, |p| mix_rgb(shade, warm, smoothstep(-9.0, 9.0, (p.x - q(head).x) * self.turn.x.signum() / k)).into(), ink, line);
        let face = bend(&[h(9.6, -7.5), h(10.6, 0.5), h(7.0, 7.0), h(2.6, 4.5), h(1.6, -3.0), h(4.5, -8.5)].map(q), true, 4);
        pen.fill(&face, mix_rgb(ink, shade, 0.10));
        let shut = self.blink < 0.0;
        for (x, y) in [(5.0, 0.0), (8.8, -0.2)] {
            let c = Tint([1.0, 0.93, 0.70], 1.0);
            if shut {
                pen.line(q(h(x - 1.0, y)), 0.35 * k, q(h(x + 1.0, y)), 0.35 * k, c);
            } else {
                pen.line(q(h(x, y - 1.1)), 1.15 * k, q(h(x, y + 1.1)), 1.15 * k, c);
            }
        }
        pen.stroke(&bend(&[body(36.5, -7.0), body(33.0, 0.0), body(36.0, 8.5)].map(q), false, 5), ink, |_| 3.3 * k + line);
        pen.stroke(&bend(&[body(36.5, -7.0), body(33.0, 0.0), body(36.0, 8.5)].map(q), false, 5), d.scarf[0], |_| 3.3 * k);

        // Staff and lantern, then the hand around it.
        if self.staff {
            let hand = self.hand(0);
            let top = self.staff_top();
            let along = (hand - top).normalized();
            let end = hand + along * (if self.pose == Pose::Up || self.pose == Pose::Reach { (self.at.y - hand.y).max(0.0) / along.y.max(0.3) } else { 34.0 * k });
            pen.line(top, 1.5 * k + line * 0.6, end, 1.7 * k + line * 0.6, ink);
            pen.line(top, 0.9 * k, end, 1.1 * k, mix_rgb(d.scarf[1], ink, 0.35));
            let curl: Vec<Vec2> = (0..8).map(|i| { let a = i as f32 * 0.62; top + vec2(-self.turn.x * (1.0 - a.cos()) * 5.0, -a.sin() * 5.0) * k }).collect();
            pen.stroke(&curl, ink, |t| (1.8 - 0.9 * t) * k);
            self.lantern(pen, w);
        }
        self.arm(pen, shoulder + side * 2.5, shoulder + s.hands[0], false);
    }

    fn arm(&self, pen: &mut Pen, from: Vec2, to: Vec2, back: bool) {
        let (k, d) = (self.s, &self.dress);
        let line = (0.9 * k).max(0.55);
        let elbow = joint(from, to, 13.5, 13.5, -1.0);
        let q = |v: Vec2| self.out(v.x, v.y);
        let c = if back { d.cloak[1] } else { mix_rgb(d.cloak[0], d.cloak[1], 0.35) };
        let parts = [(from, elbow, 4.6, 4.2), (elbow, from + (to - from) * 1.0, 4.2, 4.8)];
        for (a, b, ra, rb) in parts {
            pen.line(q(a), ra * k + line, q(b), rb * k + line, d.ink);
        }
        pen.dot(q(to + (to - elbow).normalized() * 3.4), 2.7 * k, d.ink);
        for (a, b, ra, rb) in parts {
            pen.line(q(a), ra * k, q(b), rb * k, c);
        }
    }

    fn lantern(&self, pen: &mut Pen, w: &World) {
        let (k, ink) = (self.s, self.dress.ink);
        let p = &self.lamp.p;
        pen.stroke(p, ink, |_| 0.55 * k);
        let hang = (p[p.len() - 1] - p[p.len() - 2]).normalized();
        let side = vec2(-hang.y, hang.x);
        let top = self.lamp.tip();
        let at = |x: f32, y: f32| top + side * (x * k) + hang * (y * k);
        let mid = at(0.0, 7.0);
        let beat = 1.0 + 0.35 * w.audio.pulse;
        if self.star > 0.01 {
            let warm = [1.0, 0.86, 0.52];
            pen.glow(mid, (52.0 + 26.0 * w.level) * k * beat, Tint(warm, 0.55 * self.star));
            pen.glow(mid, 15.0 * k, Tint([1.0, 0.95, 0.8], 0.9 * self.star));
            pen.glint(mid, 2.5 * k * beat, 7.5, 0.25 * noise1(w.t * 0.8), Tint([1.0, 0.94, 0.76], self.star));
        }
        for (a, b) in [((-3.0, 0.8), (3.0, 0.8)), ((-3.0, 0.8), (-5.2, 5.0)), ((3.0, 0.8), (5.2, 5.0)), ((-5.2, 5.0), (-4.0, 13.0)), ((5.2, 5.0), (4.0, 13.0)), ((-4.0, 13.0), (4.0, 13.0))] {
            pen.line(at(a.0, a.1), 0.75 * k, at(b.0, b.1), 0.75 * k, ink);
        }
        pen.line(at(-4.4, 13.8), 1.2 * k, at(4.4, 13.8), 1.2 * k, ink);
        pen.line(at(0.0, -0.8), 1.2 * k, at(0.0, 0.6), 2.2 * k, scale_rgb(ink, 1.0));
    }
}
