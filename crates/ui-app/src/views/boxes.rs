use std::f32::consts::TAU;

use egui::{Align2, Color32, CornerRadius, Id, Painter, Pos2, Rect, Ui, Vec2, pos2, vec2};
use ytm_core::PlaybackStatus;

use crate::anim;
use crate::app::YtMusicApp;
use crate::icons::{self, Icon};
use crate::kit::{self, ink};
use crate::media;
use crate::theme;
use crate::views::place;

/// The printed boxes of the menu. Under the pointer the heart beats and lets small hearts go, and the
/// cassette dances and throws notes. While a song plays both keep a little of that, in frames that are
/// drawn anyway.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Liked,
    Playlists,
}

impl Kind {
    const fn look(self) -> (Color32, &'static str) {
        match self {
            Self::Liked => (place::LIKED.0, "Liked songs"),
            Self::Playlists => (place::PLAYLISTS.0, "Playlists"),
        }
    }

    /// Seconds from one beat to the next.
    const fn beat(self) -> f32 {
        match self {
            Self::Liked => 0.86,
            Self::Playlists => 0.48,
        }
    }
}

/// A box you can press: a picture with its name under it. `open`: its page is the one you see.
pub(super) fn show(app: &YtMusicApp, ui: &mut Ui, size: Vec2, kind: Kind, open: bool) -> bool {
    let (color, label) = kind.look();
    let p = kit::pressable(ui, size, label);
    let playing = anim::should_animate_playing_visual(ui.ctx(), app.snapshot.status == PlaybackStatus::Playing, anim::animations_enabled(ui.ctx()));
    let toy = play(ui.ctx(), p.response.id.with("toy"), kind, p.response.hovered(), p.response.clicked(), playing);
    if ui.is_rect_visible(p.rect) {
        let open_t = anim::active_t(ui.ctx(), p.response.id.with("open"), open);
        let color = theme::blend_rgb(color, Color32::WHITE, p.hover_t * 0.14);
        let top = kit::paint_key(ui.painter(), p.rect, 11.0, color, 4.0, p.press_t.max(open_t * 0.7));
        kit::paint_halftone(ui.painter(), top.shrink(2.0), top.left_bottom(), top.size() * 1.05, 7.0, theme::blend_rgb(color, Color32::BLACK, 0.12));
        kit::paint_grain(ui.painter(), top, CornerRadius::same(11), 1.0);

        let room = Rect::from_min_max(top.min, pos2(top.max.x, top.max.y - 21.0));
        let inside = ui.painter().with_clip_rect(top.shrink(1.0).intersect(ui.clip_rect()));
        match kind {
            Kind::Liked => paint_heart(ui.painter(), &inside, room, color, &toy, anim::reactive_frame(ui.ctx()).bass),
            Kind::Playlists => paint_tape(ui.painter(), &inside, room, color, &toy, p.hover_t),
        }

        kit::paint_line(ui, pos2(top.center().x, top.max.y - 13.0), Align2::CENTER_CENTER, label, kit::bold(13.5), theme::INK_DARK, top.width() - 8.0);
        if open_t > 0.01 {
            let ring = egui::Stroke::new(2.5_f32, theme::with_alpha(ink::CREAM, (open_t * 255.0) as u8));
            ui.painter().rect_stroke(Rect::from_min_max(top.min, p.rect.max).expand(1.0), CornerRadius::same(12), ring, egui::StrokeKind::Outside);
        }
        kit::focus_ring(ui, &p.response, p.rect, 11.0);
    }
    p.response.clicked()
}

fn paint_heart(painter: &Painter, inside: &Painter, room: Rect, color: Color32, toy: &Toy, bass: f32) {
    let side = room.height() * 0.74;
    let at = room.center() + vec2(0.0, 1.0 - toy.lift.at);
    let small = theme::blend_rgb(color, Color32::WHITE, 0.78);
    for bit in &toy.bits {
        let (spot, size) = bit.now(at, side);
        icons::paint_icon(inside, Rect::from_center_size(spot, Vec2::splat(size)), Icon::HeartFilled, theme::with_alpha(small, bit.alpha()));
    }
    let side = side * (1.0 + toy.swell.at + bass.clamp(0.0, 1.0) * 0.07);
    icons::paint_icon(painter, Rect::from_center_size(at, Vec2::splat(side)), Icon::HeartFilled, ink::CREAM);
}

fn paint_tape(painter: &Painter, inside: &Painter, room: Rect, color: Color32, toy: &Toy, hover_t: f32) {
    let width = (room.height() * 1.14).min(room.width() * 0.72);
    let at = room.center() + vec2(0.0, 2.0 - toy.lift.at);
    let dark = theme::blend_rgb(color, theme::INK_DARK, 0.72);
    for bit in &toy.bits {
        let (spot, size) = bit.now(at, width);
        icons::paint_icon(inside, Rect::from_center_size(spot, Vec2::splat(size)), Icon::MusicNote, theme::with_alpha(dark, bit.alpha()));
    }
    let look = media::Cassette {
        shell: Color32::from_rgb(0x2B, 0x3A, 0x38),
        paper: ink::CREAM,
        stripes: [ink::CORAL, ink::BUTTER],
        mark: None,
    };
    media::paint_cassette(painter, at, width, &look, -0.07 * (1.0 - hover_t) + toy.lean.at, toy.angle);
}

// ============================================================================
// What moves
// ============================================================================

/// Something on a spring, away from its place by `at`.
#[derive(Clone, Copy, Default)]
struct Spring {
    at: f32,
    speed: f32,
}

impl Spring {
    fn step(&mut self, stiff: f32, damp: f32, dt: f32) {
        self.speed += (-stiff * self.at - damp * self.speed) * dt;
        self.at += self.speed * dt;
    }

    fn rests(self) -> bool {
        self.at.abs() < 0.002 && self.speed.abs() < 0.02
    }
}

/// A small heart or a note on its way out.
#[derive(Clone, Copy)]
struct Bit {
    age: f32,
    life: f32,
    /// Where it starts, in widths of the picture, and how fast it goes, in points a second.
    from: Vec2,
    speed: Vec2,
    sway: f32,
    size: f32,
}

impl Bit {
    fn now(&self, center: Pos2, picture: f32) -> (Pos2, f32) {
        let k = self.age / self.life;
        let sway = (self.age * 5.0 + self.sway * TAU).sin() * 2.2 * k;
        // The air slows it down.
        let way = self.speed * (1.0 - (-1.6 * self.age).exp()) / 1.6;
        (center + self.from * picture + way + vec2(sway, 0.0), self.size * (k * 7.0).min(1.0))
    }

    fn alpha(&self) -> u8 {
        let k = self.age / self.life;
        ((1.0 - k) * 2.6 * 255.0).clamp(0.0, 255.0) as u8
    }
}

#[derive(Clone)]
struct Toy {
    time: f64,
    swell: Spring,
    lift: Spring,
    lean: Spring,
    /// Angle and speed of the reels.
    angle: f32,
    spin: f32,
    /// Seconds to the next beat, and to the second, softer stroke of a heart.
    next: f32,
    echo: f32,
    beats: u32,
    thrown: u32,
    bits: Vec<Bit>,
    seed: u32,
}

/// Where the reels stand when nothing has moved yet.
const REELS: f32 = 0.35;
const NEVER: f32 = f32::MAX;
const MOST_BITS: usize = 14;

impl Toy {
    fn new(time: f64) -> Self {
        Self {
            time,
            swell: Spring::default(),
            lift: Spring::default(),
            lean: Spring::default(),
            angle: REELS,
            spin: 0.0,
            next: NEVER,
            echo: NEVER,
            beats: 0,
            thrown: 0,
            bits: Vec::new(),
            seed: (time * 1000.0) as u32 | 1,
        }
    }

    fn chance(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }

    fn between(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.chance()
    }

    fn throw(&mut self, kind: Kind, how_many: usize) {
        for _ in 0..how_many {
            if self.bits.len() >= MOST_BITS {
                return;
            }
            // Notes leave to the left and to the right in turn, hearts mostly go up.
            self.thrown += 1;
            let side = if self.thrown.is_multiple_of(2) { -1.0 } else { 1.0 };
            let bit = match kind {
                Kind::Liked => Bit {
                    age: 0.0,
                    life: self.between(0.9, 1.5),
                    from: vec2(side * self.between(0.10, 0.36), self.between(-0.16, 0.10)),
                    speed: vec2(side * self.between(14.0, 54.0), -self.between(18.0, 50.0)),
                    sway: self.chance(),
                    size: self.between(8.0, 15.0),
                },
                Kind::Playlists => Bit {
                    age: 0.0,
                    life: self.between(0.8, 1.2),
                    from: vec2(side * self.between(0.34, 0.46), self.between(-0.16, 0.10)),
                    speed: vec2(side * self.between(24.0, 44.0), -self.between(12.0, 40.0)),
                    sway: self.chance(),
                    size: self.between(11.0, 15.0),
                },
            };
            self.bits.push(bit);
        }
    }

    fn strike(&mut self, kind: Kind) {
        self.beats += 1;
        match kind {
            Kind::Liked => {
                self.swell.speed += 4.2;
                self.echo = 0.17;
                let n = 2 + usize::from(self.chance() > 0.6);
                self.throw(kind, n);
            }
            Kind::Playlists => {
                let side = if self.beats.is_multiple_of(2) { 1.0 } else { -1.0 };
                self.lean.speed += side * self.between(1.9, 2.6);
                self.lift.speed += self.between(48.0, 66.0);
                self.throw(kind, 1);
            }
        }
    }

    fn step(&mut self, kind: Kind, hovered: bool, playing: bool, dt: f32) {
        if hovered {
            self.next = if self.next == NEVER { 0.0 } else { self.next - dt };
            if self.next <= 0.0 {
                self.next += kind.beat();
                self.strike(kind);
            }
        } else {
            self.next = NEVER;
        }
        if self.echo != NEVER {
            self.echo -= dt;
            if self.echo <= 0.0 {
                self.echo = NEVER;
                self.swell.speed += 2.4;
            }
        }
        // Small steps, so the springs stay true at any frame rate.
        for _ in 0..4 {
            let dt = dt / 4.0;
            self.swell.step(420.0, 17.0, dt);
            self.lift.step(330.0, 13.0, dt);
            self.lean.step(190.0, 8.0, dt);
        }
        let goal = if hovered { 6.0 } else if playing { 1.7 } else { 0.0 };
        self.spin += (goal - self.spin) * (1.0 - (-dt * 4.0).exp());
        self.angle = (self.angle + self.spin * dt).rem_euclid(TAU);
        for bit in &mut self.bits {
            bit.age += dt;
        }
        self.bits.retain(|b| b.age < b.life);
    }

    /// Nothing but the song moves it, if anything.
    fn calm(&self, playing: bool) -> bool {
        self.bits.is_empty() && self.echo == NEVER && self.swell.rests() && self.lift.rests() && self.lean.rests() && (playing || self.spin < 0.03)
    }
}

/// The next moment of a box. Asks for frames only under the pointer and until everything has come to rest.
fn play(ctx: &egui::Context, id: Id, kind: Kind, hovered: bool, pressed: bool, playing: bool) -> Toy {
    let now = ctx.input(|i| i.time);
    if !anim::animations_enabled(ctx) || anim::is_screenshot_mode(ctx) || !anim::is_window_visible(ctx) {
        return Toy::new(now);
    }
    let known = ctx.data(|d| d.get_temp::<Toy>(id));
    if known.is_none() && !hovered && !pressed && !playing {
        return Toy::new(now);
    }
    let mut toy = known.unwrap_or_else(|| Toy::new(now));
    let dt = (now - toy.time).clamp(0.0, 0.05) as f32;
    toy.time = now;
    if pressed {
        toy.swell.speed += 4.0;
        toy.lift.speed += 60.0;
        toy.throw(kind, 5);
    }
    toy.step(kind, hovered, playing, dt);
    if hovered || !toy.calm(playing) {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, toy.clone()));
    toy
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two seconds under the pointer and three without, at 60 frames a second. Returns what was seen in
    /// each frame: how far it moved, how many bits flew, and whether another frame was asked for.
    fn run(kind: Kind, animations: bool, playing: bool) -> Vec<(f32, usize, bool)> {
        let ctx = egui::Context::default();
        (0..300)
            .map(|i| {
                let mut seen = (0.0, 0);
                let input = egui::RawInput { time: Some(f64::from(i) / 60.0), focused: true, ..Default::default() };
                let out = ctx.run(input, |ctx| {
                    anim::sync_frame_state(ctx, animations, false, true);
                    let toy = play(ctx, Id::new("box"), kind, i < 120, i == 60, playing);
                    seen = (toy.swell.at.abs() + toy.lift.at.abs() + toy.lean.at.abs(), toy.bits.len());
                });
                let again = out.viewport_output.values().any(|v| v.repaint_delay.is_zero());
                (seen.0, seen.1, again)
            })
            .collect()
    }

    #[test]
    fn a_box_moves_under_the_pointer_and_comes_to_rest() {
        for kind in [Kind::Liked, Kind::Playlists] {
            for playing in [false, true] {
                let seen = run(kind, true, playing);
                assert!(seen[..120].iter().any(|s| s.0 > 0.1) && seen[..120].iter().any(|s| s.1 > 2));
                assert!(seen.iter().all(|s| s.0 < 14.0 && s.1 <= MOST_BITS));
                let last = seen[seen.len() - 1];
                assert!(last.0 < 0.01 && last.1 == 0 && !last.2, "it must not ask for frames for ever");
            }
        }
    }

    #[test]
    fn hearts_and_notes_leave_on_both_sides() {
        for kind in [Kind::Liked, Kind::Playlists] {
            let mut toy = Toy::new(1.0);
            for _ in 0..4 {
                toy.strike(kind);
            }
            assert!(toy.bits.iter().any(|b| b.speed.x < 0.0) && toy.bits.iter().any(|b| b.speed.x > 0.0));
        }
    }

    #[test]
    fn a_resting_interface_has_still_boxes() {
        assert!(run(Kind::Liked, false, true).iter().skip(3).all(|s| *s == (0.0, 0, false)));
    }
}
