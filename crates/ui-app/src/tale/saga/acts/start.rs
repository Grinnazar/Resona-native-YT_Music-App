//! How it begins: he has nothing left, looks up, and sees the mountain.

use std::sync::Arc;

use egui::vec2;

use crate::progress_bar::scene::rng::Rng;
use crate::tale::saga::air::Hues;
use crate::tale::saga::beasts::{Deed, Kind};
use crate::tale::saga::folk::Folk;
use crate::tale::saga::person::{Act, Still};
use crate::tale::saga::plan::{Plan, Start};
use crate::tale::saga::props::{heights, homes};
use crate::tale::saga::signs::Sign;
use crate::tale::saga::world::{Aim, HERO, Script, USUAL, World};

/// Builds the place where he lost everything, around the hero, and says what he does there. It takes
/// at most `secs` seconds until he runs.
pub fn opening(w: &mut World, plan: &Plan, x: f32, secs: f32) -> Script {
    let hues: Hues = plan.home.scheme.hues();
    let mut rng = Rng::new(plan.scenes[0].seed, 0x0BE6);
    let mut s = Script::default();
    let put = |w: &mut World, item, off: f32, z: f32, flip: bool| w.land.stand(Arc::new(item), x + off, z, 1.0, flip);
    w.hero.at.x = x - 0.9;
    let mut crows = Vec::new();
    match plan.start {
        Start::Burnt => {
            put(w, homes::home(&hues, &mut rng, true), 0.9, -3.3, false);
            put(w, homes::grave(&hues, &mut rng), -3.9, -1.9, false);
            w.keep(HERO, Still::Kneel);
            crows = birds(w, &mut rng, x, &[1.9, 2.8, -3.3]);
        }
        Start::Battlefield => {
            put(w, heights::remains(&hues, &mut rng), 2.6, -1.9, false);
            put(w, heights::remains(&hues, &mut rng), -3.6, -2.2, true);
            w.keep(HERO, Still::Down);
            crows = birds(w, &mut rng, x, &[0.5, 1.4, 3.0, -2.6, -3.4]);
        }
        Start::Grave => {
            put(w, homes::grave(&hues, &mut rng), 0.25, -0.7, false);
            put(w, homes::grave(&hues, &mut rng), 2.6, -2.1, true);
            put(w, homes::grave(&hues, &mut rng), -3.2, -2.0, false);
            w.keep(HERO, Still::Kneel);
            crows = birds(w, &mut rng, x, &[2.4, 3.4]);
        }
        Start::Wreck => {
            put(w, homes::wreck(&hues, &mut rng), -1.8, -3.4, false);
            w.keep(HERO, Still::Prone);
            crows = birds(w, &mut rng, x, &[2.1, 3.2]);
        }
        Start::ThrownOut => {
            put(w, homes::house(&hues, &mut rng, 3), -4.0, -2.8, false);
            w.hero.at.x = x - 3.9;
        }
    }
    s.now(move |w| {
        w.place = x;
        w.cam.aim = Aim::Still(x + 0.1);
        w.cam.high = if plan_is_wide(&w.cast) { 6.4 } else { 4.9 };
        w.cut_camera();
        w.cam.slow = 1.3;
        w.cam.high = 7.1;
    });
    if plan.start == Start::ThrownOut {
        let a = w.person(Folk::Guard, x - 4.3, 1.0);
        let b = w.person(Folk::Guard, x - 5.4, 1.0);
        w.hero.up = true;
        s.now(move |w| w.act(HERO, Act::Fling { by: 4.2, up: 4.6 }));
        s.wait(0.55);
        s.now(move |w| {
            let at = w.hero.at;
            w.stamp(at.x, 1.2);
            w.say(a, Sign::Skull);
            w.act(b, Act::Wave);
        });
        s.wait(0.9);
        s.now(move |w| {
            let far = w.place - 16.0;
            w.go(a, far, 2.4);
            w.go(b, far, 2.2);
        });
    }
    // He gets up with the music.
    let most = secs.clamp(1.2, 7.0);
    s.then(move |w, c| c.since >= most || c.since > 1.6 && w.audio.drop > 0.0 || c.since > most * 0.6 && w.audio.kick && w.audio.loud > 0.55 || w.rush);
    s.now(move |w| {
        w.act(HERO, Act::GetUp);
        w.quake(0.3);
        for (i, id) in crows.iter().enumerate() {
            let to = w.at(*id) + vec2(4.0 + i as f32 * 1.3, 9.0);
            if let Some(m) = w.monster(*id) {
                m.b.tell(Deed::Fly { to, pace: 7.0 });
            }
        }
    });
    s.wait(0.72);
    s.now(|w| {
        w.hero.facing = 1.0;
        w.keep(HERO, Still::Gaze);
        w.say(HERO, Sign::Mountain);
        w.cam.high = USUAL;
    });
    s.wait(1.0);
    s.now(|w| w.cam.slow = 0.6);
    s.follow();
    s.now(|w| w.cam.slow = 0.25);
    s
}

/// Some openings need more room from the first picture on.
fn plan_is_wide(cast: &[crate::tale::saga::world::Actor]) -> bool {
    !cast.is_empty()
}

fn birds(w: &mut World, rng: &mut Rng, x: f32, at: &[f32]) -> Vec<usize> {
    at.iter()
        .map(|off| {
            let id = w.beast(Kind::Crow, rng.range(1.0, 1.4), x + off, if rng.chance(0.5) { 1.0 } else { -1.0 });
            if let Some(m) = w.monster(id) {
                m.b.depth(rng.range(-1.2, 0.3));
            }
            id
        })
        .collect()
}
