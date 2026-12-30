//! The hunter: a giant made of stars who stands behind the hills and draws a bow.

use std::f32::consts::PI;

use egui::{vec2, Vec2};

use super::beasts::{flesh, specks, Limb, Skin};
use super::pen::{bend, Pen, Tint};
use super::walker::joint;
use super::World;
use crate::progress_bar::scene::rng::{lerp, mix_rgb, noise1, Spring};
use crate::tale::cloth::{Chain, Pull};

pub struct Titan {
    pub skin: Skin,
    /// Middle of the belt.
    pub at: Vec2,
    pub s: f32,
    pub face: f32,
    /// How far the bow is drawn, and where it points (0 = level, more = up).
    pub draw: f32,
    pub aim: f32,
    /// Is there an arrow on the string?
    pub arrow: bool,
    /// Both arms hang down (0) or hold the bow (1).
    pub ready: Spring,
    pub want_ready: f32,
    twang: Spring,
    cape: Vec<Chain>,
}

impl Titan {
    pub fn new(skin: Skin, at: Vec2, s: f32, face: f32) -> Self {
        let cape = (0..8).map(|i| Chain::new(11, (21.0 - i as f32 * 0.9) * s, at - vec2(0.0, 150.0 * s), vec2(-face * 0.4, 0.9))).collect();
        Self { skin, at, s, face, draw: 0.0, aim: 0.3, arrow: true, ready: Spring::default(), want_ready: 0.0, twang: Spring::default(), cape }
    }

    fn out(&self, p: Vec2) -> Vec2 {
        self.at + vec2(self.face * p.x, -p.y) * self.s
    }

    fn lean(&self) -> f32 {
        -0.10 - 0.14 * self.draw * self.ready.x + 0.10 * self.aim
    }

    fn up(&self, p: Vec2) -> Vec2 {
        // The trunk turns above the belt.
        let (s, c) = self.lean().sin_cos();
        vec2(p.x * c + p.y * s, -p.x * s + p.y * c)
    }

    fn hands(&self) -> [Vec2; 2] {
        let k = self.ready.x;
        let near = self.up(vec2(22.0, 128.0));
        let dir = vec2(self.aim.cos(), self.aim.sin());
        let bow = near + dir * 128.0;
        let string = bow - dir * lerp(34.0, 138.0, self.draw) + vec2(-dir.y, dir.x) * 4.0;
        let hang = [vec2(52.0, 20.0), vec2(-44.0, 10.0)];
        [hang[0] + (bow - hang[0]) * k, hang[1] + (string - hang[1]) * k]
    }

    /// Tip of the arrow, and its direction.
    pub fn tip(&self) -> (Vec2, Vec2) {
        let [_, string] = self.hands();
        let dir = vec2(self.aim.cos(), self.aim.sin());
        (self.out(string + dir * 178.0), vec2(self.face * dir.x, -dir.y))
    }

    pub fn head(&self) -> Vec2 {
        self.out(self.up(vec2(6.0, 186.0)))
    }

    /// The string is let go.
    pub fn loose(&mut self) {
        self.arrow = false;
        self.twang.v = self.draw * 70.0;
        self.draw = 0.0;
    }

    pub fn step(&mut self, w: &World, dt: f32) {
        self.ready.step(self.want_ready, 0.45, 0.95, dt);
        self.twang.step(0.0, 5.0, 0.10, dt);
        let wind = -self.face * (220.0 + 260.0 * w.level);
        let k = self.s;
        for i in 0..self.cape.len() {
            let t = i as f32 / 7.0;
            let root = self.out(self.up(vec2(lerp(-34.0, 16.0, t), 142.0 + 6.0 * (t * PI).sin())));
            let pull = Pull { gravity: 260.0 * k, wind: vec2(wind * k, -30.0), flutter: 0.9, drag: 2.0, ..Pull::default() };
            self.cape[i].step(dt, root, &pull, w.t * 0.6 + t * 0.7);
        }
    }

    pub fn draw(&self, pen: &mut Pen, w: &World) {
        let (k, skin) = (self.s, &self.skin);
        let q = |p: Vec2| self.out(p);
        let u = |x: f32, y: f32| self.up(vec2(x, y));
        // Cape: a sheet between the chains.
        for i in 0..self.cape.len() - 1 {
            let (a, b) = (&self.cape[i].p, &self.cape[i + 1].p);
            let c = mix_rgb(skin.fill, skin.pale, 0.18 + 0.30 * (0.5 + 0.5 * noise1(i as f32 * 1.7 + w.t * 0.5)));
            for j in 0..a.len() - 1 {
                pen.fill_with(&[a[j], b[j], b[j + 1], a[j + 1]], |_| Tint(c, 1.0));
            }
        }
        for (i, c) in self.cape.iter().enumerate() {
            let edge = i == 0 || i == self.cape.len() - 1;
            pen.stroke(&c.p, Tint(if edge { skin.line } else { skin.pale }, 0.9), |_| if edge { skin.lw } else { 0.9 });
        }
        let last: Vec<Vec2> = self.cape.iter().map(Chain::tip).collect();
        pen.stroke(&last, skin.line, |_| skin.lw);

        let [bow, string] = self.hands();
        let (near, far) = (u(20.0, 128.0), u(-26.0, 130.0));
        let arm = |a: Vec2, b: Vec2, side: f32| -> Vec<Limb> {
            let e = joint(a, b, 66.0, 68.0, side);
            vec![(q(a), 19.0 * k, q(e), 13.0 * k), (q(e), 13.0 * k, q(b), 8.5 * k), (q(b), 8.5 * k, q(b + (b - e).normalized() * 9.0), 7.5 * k)]
        };
        let far_c = mix_rgb(skin.fill, skin.pale, 0.16);
        // The arm that draws the string is on the far side.
        flesh(pen, skin, far_c, &arm(far, string, 1.0));
        // Legs and skirt.
        for (x, y) in [(-22.0, 0.0), (20.0, 1.0)] {
            let knee = vec2(x * 1.7, -104.0);
            let foot = vec2(x * 2.1 + 6.0 * y, -214.0);
            flesh(pen, skin, if y > 0.0 { skin.fill } else { far_c }, &[(q(vec2(x, -4.0)), 27.0 * k, q(knee), 17.0 * k), (q(knee), 17.0 * k, q(foot), 10.0 * k), (q(foot), 9.0 * k, q(foot + vec2(24.0, -4.0)), 6.0 * k)]);
        }
        for i in 0..7 {
            let t = i as f32 / 6.0;
            let a = vec2(lerp(-36.0, 36.0, t), -2.0);
            let b = vec2(lerp(-52.0, 50.0, t) + 5.0 * noise1(w.t * 0.8 + i as f32), -64.0 - 8.0 * (i % 2) as f32);
            pen.leaf(q(a), q(b), 13.0 * k, mix_rgb(skin.fill, skin.pale, 0.35), skin.fill, 1.4 * k);
        }
        let trunk: Vec<Limb> = vec![(q(vec2(0.0, 2.0)), 34.0 * k, q(u(-1.0, 60.0)), 33.0 * k), (q(u(-1.0, 60.0)), 33.0 * k, q(u(-3.0, 112.0)), 43.0 * k), (q(u(-20.0, 126.0)), 22.0 * k, q(u(16.0, 126.0)), 22.0 * k), (q(u(-2.0, 140.0)), 14.0 * k, q(u(4.0, 168.0)), 12.0 * k)];
        flesh(pen, skin, skin.fill, &trunk);
        // Muscles, cut with a few bent lines.
        for (a, m, b) in [((-26.0, 108.0), (-8.0, 98.0), (0.0, 112.0)), ((0.0, 112.0), (12.0, 98.0), (30.0, 106.0)), ((0.0, 110.0), (-2.0, 70.0), (0.0, 24.0)), ((-17.0, 78.0), (-1.0, 73.0), (16.0, 78.0)), ((-15.0, 58.0), (-1.0, 53.0), (14.0, 58.0)), ((-14.0, 38.0), (-1.0, 33.0), (13.0, 38.0)), ((-32.0, 90.0), (-25.0, 60.0), (-29.0, 30.0)), ((30.0, 88.0), (25.0, 58.0), (29.0, 28.0))] {
            pen.stroke(&bend(&[u(a.0, a.1), u(m.0, m.1), u(b.0, b.1)].map(q), false, 5), Tint(skin.pale, 0.95), |t| 1.7 * k * (t * PI).sin() + 0.3);
        }
        specks(pen, w, skin, &trunk, 30, 71, 2.6 * k);
        // Belt with its three stars.
        pen.line(q(vec2(-35.0, 4.0)), 7.5 * k, q(vec2(35.0, 2.0)), 7.5 * k, skin.line);
        pen.line(q(vec2(-34.0, 4.0)), 5.6 * k, q(vec2(34.0, 2.0)), 5.6 * k, skin.pale);
        for i in 0..3 {
            let ear = w.band(0.05 + 0.1 * i as f32);
            pen.glint(q(vec2(-17.0 + 17.0 * i as f32, 3.5)), (3.4 + 3.0 * ear) * k, 9.0, 0.0, [1.0, 0.96, 0.85]);
        }
        // Head with a band around the hair.
        let look = 0.5 * self.aim * self.ready.x;
        let h = |x: f32, y: f32| { let (s, c) = look.sin_cos(); u(5.0, 184.0) + vec2(x * c - y * s, x * s + y * c) };
        for i in 0..6 {
            let a = 1.9 + 0.32 * i as f32;
            let root = h(a.cos() * 18.0, a.sin() * 20.0);
            let blow = noise1(w.t * 1.2 + i as f32 * 0.8);
            pen.leaf(q(root), q(root + vec2(-34.0 - 5.0 * i as f32, 4.0 + 8.0 * blow - 5.0 * i as f32)), 8.0 * k, mix_rgb(skin.pale, skin.fill, 0.4), skin.fill, 1.2 * k);
        }
        let face = bend(&[h(-17.0, -8.0), h(-19.0, 10.0), h(-8.0, 25.0), h(9.0, 24.0), h(18.0, 12.0), h(18.5, 4.0), h(24.0, -3.0), h(18.5, -6.0), h(18.0, -13.0), h(12.0, -22.0), h(0.0, -20.0)].map(q), true, 4);
        pen.cut(&face, skin.fill, skin.line, skin.lw);
        pen.stroke(&bend(&[h(-19.0, 9.0), h(0.0, 12.0), h(18.5, 9.0)].map(q), false, 5), skin.line, |_| 2.4 * k);
        pen.glint(q(h(17.0, 12.0)), 2.8 * k, 7.0, 0.0, skin.line);
        pen.line(q(h(9.0, 4.0)), 1.6 * k, q(h(15.0, 4.5)), 1.6 * k, [1.0, 0.95, 0.75]);
        pen.stroke(&bend(&[h(18.0, -9.0), h(13.0, -9.5), h(10.0, -8.0)].map(q), false, 3), skin.line, |_| 0.8 * k);

        if self.ready.x > 0.05 {
            self.weapon(pen, w, bow, string);
        }
        flesh(pen, skin, skin.fill, &arm(near, bow, -1.0));
        pen.line(q(near), 18.4 * k, q(near), 18.4 * k, skin.fill);
        let wrist = q(bow);
        pen.dot(wrist, 10.0 * k, skin.line);
        pen.dot(wrist, 8.4 * k, skin.pale);
    }

    fn weapon(&self, pen: &mut Pen, w: &World, bow: Vec2, string: Vec2) {
        let (k, skin) = (self.s, &self.skin);
        let q = |p: Vec2| self.out(p);
        let dir = vec2(self.aim.cos(), self.aim.sin());
        let side = vec2(-dir.y, dir.x);
        let big = self.ready.x;
        let bent = 26.0 + 34.0 * self.draw + self.twang.x;
        let limb = |s: f32| bend(&[bow + side * s * 10.0, bow + side * s * 60.0 + dir * 9.0, bow + side * s * 112.0 - dir * bent * 0.55, bow + side * s * (142.0 - 14.0 * self.draw) - dir * bent, bow + side * s * (156.0 - 16.0 * self.draw) - dir * (bent - 12.0)].map(|p| q(bow + (p - bow) * big)), false, 5);
        for s in [-1.0, 1.0] {
            let l = limb(s);
            pen.stroke(&l, skin.line, |t| (6.5 - 4.2 * t) * k + skin.lw * 0.6);
            pen.stroke(&l, skin.pale, |t| (6.0 - 4.2 * t) * k);
            let tip = q(bow + (side * s * (142.0 - 14.0 * self.draw) - dir * bent) * big);
            let hold = q(if self.arrow || self.draw > 0.02 { string } else { bow - dir * (bent + self.twang.x * 0.8) });
            pen.beam(tip, 1.0 * k, hold, 1.0 * k, Tint(skin.line, 0.95));
            pen.glint(tip, 2.6 * k, 8.0, 0.3, skin.line);
        }
        if self.arrow {
            let (tip, d) = self.tip();
            let tail = q(string);
            pen.line(tail, 2.0 * k, tip, 2.0 * k, skin.line);
            for i in 0..3 {
                let at = tail + d * (6.0 + 9.0 * i as f32) * k;
                for s in [-1.0, 1.0] {
                    pen.line(at, 1.1 * k, at - d * 13.0 * k + vec2(-d.y, d.x) * s * 9.0 * k, 0.5, skin.line);
                }
            }
            let force = 0.35 + 0.65 * self.draw;
            let beat = 1.0 + 0.4 * w.audio.pulse;
            pen.glow(tip, 170.0 * k * force * beat, Tint([1.0, 0.86, 0.52], 0.7 * force));
            pen.glint(tip, 9.0 * k * force * beat, 13.0, 0.0, [1.0, 0.96, 0.82]);
        }
    }
}
