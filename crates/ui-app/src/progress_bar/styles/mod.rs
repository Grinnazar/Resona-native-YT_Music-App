//! One module per look of the progress bar, each a small piece of a full-screen story.

mod goth;
mod neon;
mod paper;
mod parade;
mod pixel;
mod stars;

use super::audio::BarAudio;
use super::classifier::ProgressGenre as Genre;
use super::scene::rng::Rgb;
use super::scene::sprites::{Shape, Sprite};
use super::scene::{Scene, Stage};

/// Creates the scene of a style as if the song had been playing up to `head`.
pub fn build(genre: Genre, stage: Stage, head: f32, seed: f32) -> Box<dyn Scene> {
    match genre {
        Genre::SynthwaveRetro => Box::new(neon::Neon::new(stage, head, seed)),
        Genre::CinematicScore => Box::new(stars::Stars::new(stage, head, seed)),
        Genre::ChiptunePixel => Box::new(pixel::PixelSea::new(stage, head, seed)),
        Genre::GothDarkwave => Box::new(goth::Goth::new(stage, head, seed)),
        // The others have the plain slider and never come here.
        _ => Box::new(paper::Paper::new(stage, head, seed)),
    }
}

/// Light around the playhead.
pub fn accent(genre: Genre) -> Rgb {
    let c = genre.playhead_glow();
    [c.r(), c.g(), c.b()].map(|v| f32::from(v) / 255.0)
}

/// Every bar has somebody or something that travels at the current position. The upright pill only
/// appears for the hand that wants to grab it, lit in the colour of the style.
pub fn playhead(genre: Genre, x: f32, hover: f32, audio: &BarAudio) -> Vec<Sprite> {
    if hover < 0.02 {
        return Vec::new();
    }
    let k = (0.42 + 0.20 * audio.pulse + 0.35 * hover) * hover;
    let mut pill = Sprite::along(Shape::Cap, [x - 3.8 - hover * 0.7, 0.0], [x + 3.8 + hover * 0.7, 0.0], 9.8 + hover * 1.4, [0.93, 0.95, 0.98], 1.0);
    pill.p = [hover, if genre == Genre::MetalHardRock { 0.55 + 0.45 * audio.pulse } else { 0.0 }];
    vec![Sprite::glow(x, 0.0, 26.0 + 6.0 * hover, accent(genre).map(|c| c * k)), pill]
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
            for genre in Genre::BARS {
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
        for genre in Genre::BARS {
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
