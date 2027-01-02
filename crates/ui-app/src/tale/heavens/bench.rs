//! A workbench for the bar of this story: `STARS=ride` shows single things in front of black
//! (`STARS_BARE=0`) or white (`1`), so that they can be cut out, see `tools/bars`.
//! Only there with the feature `workbench`, never in the app people use.

use egui::{vec2, Vec2};

use super::acts::Act;
use super::beasts::{self, Fish, Flyer, Runner, Skin, Swimmer};
use super::pen::{Pen, TALL};
use super::press::Plate;
use super::walker::{self, Pose, Walker};
use super::{canal, guests, hills, World};
use crate::progress_bar::scene::rng::{mix_rgb, Rgb};
use crate::tale::Tick;

pub fn bare() -> Option<f32> {
    std::env::var("STARS_BARE").ok()?.parse().ok()
}

/// Thicker lines than in the film: the bar shows everything very small.
fn bold(skin: Skin, lw: f32) -> Skin {
    Skin { lw, ..skin }
}

pub struct Table {
    wish: String,
    runners: Vec<Runner>,
    fish: Vec<Swimmer>,
    birds: Vec<Flyer>,
    who: Walker,
}

impl Table {
    pub fn new(w: &mut World) -> Option<Self> {
        let wish = std::env::var("STARS").ok()?;
        w.dress = walker::RED;
        w.met.clear();
        let mid = vec2(w.w * 0.5, 700.0);
        let mut t = Self { wish, runners: Vec::new(), fish: Vec::new(), birds: Vec::new(), who: Walker::new(mid, 2.9, 1.0, w.dress) };
        match t.wish.as_str() {
            "ride" => {
                t.runners.push(Runner::new(beasts::HORSE, bold(beasts::NIGHT, 3.4), mid, 2.7, 1.0));
                t.who.pose = Pose::Ride;
                t.who.star = 1.0;
                t.who.floor = Some(3000.0);
            }
            "beasts" => {
                for (i, (build, skin)) in [(beasts::DEER, beasts::NIGHT), (beasts::FOX, beasts::ROSE)].into_iter().enumerate() {
                    t.runners.push(Runner::new(build, bold(skin, 3.4), mid + vec2(500.0 * i as f32 - 250.0, 0.0), if i == 0 { 2.4 } else { 3.4 }, 1.0));
                }
            }
            "whale" => t.fish.push(Swimmer::new(Fish::Whale, bold(beasts::NIGHT, 3.6), mid, 1.9, 0.0)),
            "dragon" => t.fish.push(Swimmer::new(Fish::Dragon, bold(beasts::FLAME, 3.0), mid, 2.4, 0.0)),
            "crane" => t.birds.push(Flyer::new(Skin { fill: [0.93, 0.95, 0.98], pale: [0.62, 0.70, 0.86], line: [0.10, 0.12, 0.30], lw: 1.6 }, mid, 3.0, false)),
            _ => {}
        }
        Some(t)
    }

    fn row(pen: &mut Pen, w: &World, plates: &[Plate], size: f32, y: f32, inks: [Rgb; 3], stretch: f32, tone: f32) {
        for (i, p) in plates.iter().enumerate() {
            let x = w.w * (i as f32 + 0.5) / plates.len() as f32;
            pen.print(*p, vec2(x, y), vec2(0.0, -size), stretch, inks, tone, 1.0);
        }
    }
}

impl Act for Table {
    fn step(&mut self, w: &mut World, t: &Tick) {
        w.level = 0.5;
        w.audio.pulse = 0.4;
        for r in &mut self.runners {
            r.speed = if self.wish == "ride" { 640.0 * r.s / 1.45 } else { 0.0 };
            r.step(w, t.dt);
        }
        for f in &mut self.fish {
            f.speed = 120.0;
            f.step(w, t.dt);
        }
        for b in &mut self.birds {
            b.v = vec2(200.0, 0.0);
            b.step(w, t.dt);
        }
        if self.wish == "ride" {
            self.who.at = self.runners[0].saddle().0;
            self.who.wind = -1100.0;
            self.who.step(w, t.dt);
        }
    }

    fn draw(&mut self, w: &World, pen: &mut Pen) {
        let page = [vec2(-50.0, -50.0), vec2(w.w + 50.0, -50.0), vec2(w.w + 50.0, TALL + 50.0), vec2(-50.0, TALL + 50.0)];
        pen.fill(&page, [bare().unwrap_or(0.0); 3]);
        let eye = pen.eye;
        if let Some(at) = self.fish.first().map(Swimmer::head).or(self.birds.first().map(|b| b.at)) {
            pen.eye.at = at - vec2(if self.fish.is_empty() { 0.0 } else { 260.0 }, 0.0);
        }
        self.runners.iter().for_each(|r| r.draw(pen, w));
        self.fish.iter().for_each(|f| f.draw(pen, w));
        self.birds.iter().for_each(|b| b.draw(pen, w));
        if self.wish == "ride" {
            self.who.draw(pen, w);
        }
        pen.eye = eye;
        let dome: Vec<Plate> = (0..6).map(Plate::Dome).collect();
        let thorn: Vec<Plate> = (0..4).map(Plate::Thorn).collect();
        match self.wish.as_str() {
            "trees" => {
                let lit = |t: &hills::Tone, k: f32| [mix_rgb(t.tree[0], t.light, k), t.tree[1], t.tree[2]];
                Self::row(pen, w, &dome, 270.0, 330.0, lit(&hills::SNOW, 0.0), 1.0, 0.52);
                Self::row(pen, w, &dome, 270.0, 640.0, lit(&hills::MIDNIGHT, 0.25), 1.0, 0.52);
                Self::row(pen, w, &thorn, 270.0, 950.0, [[1.0, 0.62, 0.36], [0.90, 0.30, 0.20], [0.80, 0.22, 0.16]], 1.0, 0.52);
            }
            "town" => {
                let houses: Vec<Plate> = (0..8).map(Plate::House).collect();
                let clouds: Vec<Plate> = (0..4).map(Plate::Cloud).collect();
                let more: Vec<Plate> = (4..8).map(Plate::Cloud).collect();
                Self::row(pen, w, &houses, 230.0, 330.0, canal::DUSK.house, 1.0, 0.5);
                let c = canal::DUSK.cloud;
                Self::row(pen, w, &clouds, 220.0, 640.0, [c[0], c[1], c[1]], 1.2, 0.5);
                Self::row(pen, w, &more, 220.0, 950.0, [c[0], c[1], c[1]], 1.2, 0.5);
            }
            "guests" => {
                let ink = [0.04, 0.03, 0.10];
                for (i, c) in [[[0.96, 0.44, 0.36], [1.0, 0.88, 0.66]], [[0.96, 0.66, 0.30], [0.80, 0.24, 0.34]], [[0.36, 0.50, 0.86], [0.95, 0.90, 0.82]]].into_iter().enumerate() {
                    guests::balloon(pen, w, vec2(w.w * (0.2 + 0.3 * i as f32), 250.0), 3.6, c, ink, ink, 0.0);
                }
                Self::row(pen, w, &[Plate::Giant(0), Plate::Giant(2), Plate::Giant(4)], 420.0, 960.0, [[1.0, 0.80, 0.52], [0.52, 0.28, 0.44], [0.12, 0.07, 0.16]], 1.1, 0.55);
            }
            _ => {}
        }
    }

    fn middle(&self, w: &World) -> Vec2 {
        vec2(w.w * 0.5, 500.0)
    }
}
