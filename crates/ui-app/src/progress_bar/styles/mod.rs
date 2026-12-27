//! One module per look of the progress bar. Every style is built around its own kind of physics.

mod candy;
mod electric;
mod garden;
mod goth;
mod jazz;
mod lava;
mod meadow;
mod piano;
mod pixel;
mod rap;
mod stars;
mod synthwave;
mod water;

use super::audio::BarAudio;
use super::classifier::ProgressGenre as Genre;
use super::scene::rng::Rgb;
use super::scene::sprites::{Shape, Sprite};
use super::scene::{Scene, Stage};

/// Creates the scene of a style as if the song had been playing up to `head`.
pub fn build(genre: Genre, stage: Stage, head: f32, seed: f32) -> Box<dyn Scene> {
    match genre {
        Genre::CalmAmbient => Box::new(garden::Garden::new(stage, head, seed)),
        Genre::ClassicalPiano => Box::new(piano::Piano::new(stage, head, seed)),
        Genre::MetalHardRock => Box::new(lava::Lava::new(stage, head, seed)),
        Genre::ElectronicEdm => Box::new(electric::Electric::new(stage, head, seed)),
        Genre::JazzSoul => Box::new(jazz::Jazz::new(stage, head, seed)),
        Genre::HipHopTrap => Box::new(rap::Rap::new(stage, head, seed)),
        Genre::SynthwaveRetro => Box::new(synthwave::Synthwave::new(stage, head, seed)),
        Genre::AcousticFolk => Box::new(meadow::Meadow::new(stage, head, seed)),
        Genre::CinematicScore => Box::new(stars::Stars::new(stage, head, seed)),
        Genre::PopDance => Box::new(candy::Candy::new(stage, head, seed)),
        Genre::ChiptunePixel => Box::new(pixel::PixelSea::new(stage, head, seed)),
        Genre::LofiChillhop => Box::new(water::Water::new(stage, head, seed)),
        Genre::GothDarkwave => Box::new(goth::Goth::new(stage, head, seed)),
    }
}

/// Light around the playhead.
pub fn accent(genre: Genre) -> Rgb {
    let c = genre.playhead_glow();
    [c.r(), c.g(), c.b()].map(|v| f32::from(v) / 255.0)
}

/// What the playhead is made of.
fn metal(genre: Genre) -> Rgb {
    match genre {
        Genre::ClassicalPiano | Genre::JazzSoul => [0.98, 0.80, 0.46],
        Genre::HipHopTrap => [1.0, 0.79, 0.36],
        Genre::CalmAmbient => [0.93, 0.97, 0.90],
        Genre::PopDance => [1.0, 0.94, 0.97],
        _ => [0.93, 0.95, 0.98],
    }
}

/// The upright pill at the current position, lit in the colour of the style. In the pixel worlds a
/// figure stands there instead, and the pill only appears for the hand that wants to grab it.
pub fn playhead(genre: Genre, x: f32, hover: f32, audio: &BarAudio) -> Vec<Sprite> {
    let glow = accent(genre);
    let figure = matches!(genre, Genre::ChiptunePixel | Genre::GothDarkwave | Genre::AcousticFolk);
    let shown = if figure { hover } else { 1.0 };
    if shown < 0.02 {
        return Vec::new();
    }
    let k = (0.42 + 0.20 * audio.pulse + 0.35 * hover) * shown;
    let mut pill = Sprite::along(Shape::Cap, [x - 3.8 - hover * 0.7, 0.0], [x + 3.8 + hover * 0.7, 0.0], 9.8 + hover * 1.4, metal(genre), 1.0);
    pill.p = [shown, if genre == Genre::MetalHardRock { 0.55 + 0.45 * audio.pulse } else { 0.0 }];
    vec![Sprite::glow(x, 0.0, 26.0 + 6.0 * hover, glow.map(|c| c * k)), pill]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress_bar::audio::Listener;
    use crate::progress_bar::scene::{Moment, Picture, Pointer};

    const DT: f32 = 1.0 / 60.0;

    struct Run {
        scene: Box<dyn Scene>,
        pic: Picture,
        listener: Listener,
        stage: Stage,
        time: f32,
    }

    impl Run {
        fn new(genre: Genre, w: f32, head: f32) -> Self {
            let stage = Stage { w, up: 54.0, down: 26.0 };
            Self { scene: build(genre, stage, head * w, 0.42), pic: Picture::default(), listener: Listener::default(), stage, time: 0.0 }
        }

        fn frame(&mut self, head: f32, playing: bool, pointer: Option<Pointer>, click: Option<f32>) {
            self.time += DT;
            self.listener.step(DT, false, playing, &Default::default(), &Default::default());
            let m = Moment { dt: DT, time: self.time, stage: self.stage, head: head * self.stage.w, audio: &self.listener.now, pointer, click };
            self.scene.step(&m);
            self.pic.clear();
            self.scene.draw(&m, &mut self.pic);
        }

        fn check(&self, what: &str) {
            let p = &self.pic;
            let sprites = p.back.iter().chain(&p.front);
            assert!(sprites.clone().count() < 5_400, "{what}: too many sprites");
            let numbers = sprites
                .flat_map(|s| s.pos.into_iter().chain(s.axis).chain([s.width]).chain(s.p).chain(s.rgb).chain([s.solid]))
                .chain(p.rows.iter().flatten().copied())
                .chain(p.field.texels.iter().flatten().copied())
                .chain(p.knobs.into_iter().flatten());
            assert!(numbers.into_iter().all(f32::is_finite), "{what}: not a number");
        }
    }

    /// Wild seeking, hovering, clicking and pausing at every size must never break a scene.
    #[test]
    fn every_style_survives_rough_handling() {
        std::thread::scope(|s| {
            for &genre in Genre::ALL {
                s.spawn(move || {
                    for w in [60.0, 348.0, 1550.0] {
                        let mut run = Run::new(genre, w, 0.0);
                        for (i, head) in [0.0, 0.02, 0.9, 0.31, 0.3, 1.0, 0.55, 0.0, 0.5].into_iter().enumerate() {
                            for k in 0..if w > 1000.0 { 6 } else { 24 } {
                                let x = head * w + 20.0 * (k as f32).sin();
                                let pointer = (i % 2 == 1).then_some(Pointer { x, y: 3.0, vx: 500.0, vy: -300.0 });
                                run.frame(head, i % 4 != 3, pointer, (k == 5).then_some(x));
                            }
                            run.check(&format!("{genre:?} at {w} pt, head {head}"));
                        }
                    }
                });
            }
        });
    }

    /// Prints what a frame costs: `cargo test --release cost_per_frame -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_per_frame() {
        for &genre in Genre::ALL {
            let cost = [348.0, 1550.0].map(|w| {
                let mut run = Run::new(genre, w, 0.6);
                (0..90).for_each(|_| run.frame(0.6, true, None, None));
                let start = std::time::Instant::now();
                (0..240).for_each(|_| run.frame(0.6, true, None, None));
                (start.elapsed().as_secs_f64() * 1e6 / 240.0, run.pic.back.len() + run.pic.front.len())
            });
            println!("{:<16} {:>5.0} us {:>5} sprites | {:>5.0} us {:>5} sprites", format!("{genre:?}"), cost[0].0, cost[0].1, cost[1].0, cost[1].1);
        }
    }
}
