//! The things music comes on. Each kind has its own object, so you see what you will get before you
//! read a word: a song is a record, a playlist is a mixtape, an album is a CD in its case, and an
//! artist is a backstage pass on a strap.

use std::f32::consts::TAU;

use egui::epaint::{Mesh, TextShape, Vertex};
use egui::{Color32, CornerRadius, Galley, Id, Painter, Pos2, Rect, Shape, Stroke, TextureId, Ui, Vec2, pos2, vec2};
use std::sync::Arc;

use crate::anim;
use crate::app::YtMusicApp;
use crate::icons::{self, Icon};
use crate::kit::{self, ink};
use crate::theme::{self, AlbumPalette, INK_DARK};
use crate::views;

/// Whether a list is an album (or single, or EP) and not a playlist.
pub fn is_album(browse_id: &str, subtitle: &str) -> bool {
    browse_id.starts_with("MPREb_")
        || subtitle.to_ascii_lowercase().split(|c: char| !c.is_alphanumeric()).any(|word| matches!(word, "album" | "single" | "ep"))
}

// ============================================================================
// Painting at an angle
// ============================================================================

/// A painter for something that hangs or lies at an angle: everything is laid out straight and turned
/// around `pivot` on the way to the screen.
struct Turned<'a> {
    painter: &'a Painter,
    pivot: Pos2,
    angle: f32,
    sin: f32,
    cos: f32,
}

impl<'a> Turned<'a> {
    fn new(painter: &'a Painter, pivot: Pos2, angle: f32) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self { painter, pivot, angle, sin, cos }
    }

    fn at(&self, p: Pos2) -> Pos2 {
        let d = p - self.pivot;
        self.pivot + vec2(d.x * self.cos - d.y * self.sin, d.x * self.sin + d.y * self.cos)
    }

    fn poly(&self, points: impl IntoIterator<Item = Pos2>, color: Color32) {
        self.painter.add(Shape::convex_polygon(points.into_iter().map(|p| self.at(p)).collect(), color, Stroke::NONE));
    }

    /// `radius` is for the upper left, upper right, lower left and lower right corner.
    fn rect(&self, rect: Rect, radius: [f32; 4], color: Color32) {
        self.poly(kit::rounded_outline(rect, radius), color);
    }

    fn circle(&self, center: Pos2, radius: f32, color: Color32) {
        self.painter.circle_filled(self.at(center), radius, color);
    }

    fn line(&self, a: Pos2, b: Pos2, width: f32, color: Color32) {
        self.painter.line_segment([self.at(a), self.at(b)], Stroke::new(width, color));
    }

    fn picture(&self, texture: TextureId, rect: Rect, uv: Rect, tint: Color32) {
        let mut mesh = Mesh::with_texture(texture);
        for (p, uv) in [(rect.left_top(), uv.left_top()), (rect.right_top(), uv.right_top()), (rect.right_bottom(), uv.right_bottom()), (rect.left_bottom(), uv.left_bottom())] {
            mesh.vertices.push(Vertex { pos: self.at(p), uv, color: tint });
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        self.painter.add(Shape::mesh(mesh));
    }

    fn text(&self, center: Pos2, galley: Arc<Galley>, color: Color32) {
        let at = self.at(center - galley.size() * 0.5);
        self.painter.add(TextShape::new(at, galley, color).with_angle(self.angle).with_override_text_color(color));
    }
}

/// How far something on a strap swings, in radians. The pointer pushes it when it comes in: the faster,
/// the further. After that it is a real pendulum, and at rest it costs nothing.
pub fn swing(ctx: &egui::Context, id: Id, touched: bool) -> f32 {
    #[derive(Clone, Copy)]
    struct Swing {
        angle: f32,
        speed: f32,
        time: f64,
        touched: bool,
    }
    const PACE: f32 = TAU / 1.05;
    const FRICTION: f32 = 0.95;

    if !anim::animations_enabled(ctx) || anim::is_screenshot_mode(ctx) || !anim::is_window_visible(ctx) {
        return 0.0;
    }
    let known = ctx.data(|d| d.get_temp::<Swing>(id));
    if known.is_none() && !touched {
        return 0.0;
    }
    let (now, push) = ctx.input(|i| (i.time, i.pointer.velocity().x));
    let mut s = known.unwrap_or(Swing { angle: 0.0, speed: 0.0, time: now, touched: false });
    if touched && !s.touched {
        // Something below its nail goes right when it turns against the clock.
        s.speed -= (push / 700.0).clamp(-0.85, 0.85) + 0.22 * if push < 0.0 { -1.0 } else { 1.0 };
    }
    s.touched = touched;
    let dt = (now - s.time).clamp(0.0, 0.05) as f32;
    s.time = now;
    let steps = (dt / 0.004).ceil().max(1.0);
    for _ in 0..steps as usize {
        s.speed -= (PACE * PACE * s.angle.sin() + FRICTION * s.speed) * dt / steps;
        s.angle += s.speed * dt / steps;
    }
    let still = s.angle.abs() < 0.0012 && s.speed.abs() < 0.012;
    if still && !touched {
        ctx.data_mut(|d| d.remove::<Swing>(id));
        return 0.0;
    }
    if still {
        s.angle = 0.0;
        s.speed = 0.0;
    } else {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, s));
    s.angle
}

/// Angle of the reels of a cassette. The motor needs a moment to get going, and they run out slowly.
pub fn reels(ctx: &egui::Context, id: Id, running: bool) -> f32 {
    #[derive(Clone, Copy)]
    struct Reels {
        angle: f32,
        speed: f32,
        time: f64,
    }
    const REST: f32 = 0.35;

    if !anim::animations_enabled(ctx) || anim::is_screenshot_mode(ctx) || !anim::is_window_visible(ctx) {
        return REST;
    }
    let known = ctx.data(|d| d.get_temp::<Reels>(id));
    let now = ctx.input(|i| i.time);
    let mut r = match known {
        Some(r) => r,
        None if running => Reels { angle: REST, speed: 0.0, time: now },
        None => return REST,
    };
    let dt = (now - r.time).clamp(0.0, 0.05) as f32;
    r.time = now;
    let goal = if running { 2.6 } else { 0.0 };
    r.speed += (goal - r.speed) * (1.0 - (-dt * if running { 6.0 } else { 3.0 }).exp());
    r.angle = (r.angle + r.speed * dt).rem_euclid(TAU);
    if running || r.speed > 0.02 {
        ctx.request_repaint();
    } else {
        r.speed = 0.0;
    }
    ctx.data_mut(|d| d.insert_temp(id, r));
    r.angle
}

// ============================================================================
// Playlist: a mixtape
// ============================================================================

pub struct Cassette {
    pub shell: Color32,
    pub paper: Color32,
    pub stripes: [Color32; 2],
    pub mark: Option<Icon>,
}

impl Cassette {
    fn of(inks: &AlbumPalette) -> Self {
        Self {
            shell: theme::blend_rgb(theme::blend_rgb(inks.primary, INK_DARK, 0.72), Color32::from_rgb(70, 66, 74), 0.25),
            paper: ink::CREAM,
            stripes: [inks.primary, inks.secondary],
            mark: None,
        }
    }

    pub const LIKED: Self = Self {
        shell: Color32::from_rgb(0xFF, 0xF1, 0xDC),
        paper: ink::PINK,
        stripes: [Color32::from_rgb(0xE8, 0x4E, 0x80), Color32::from_rgb(0xFF, 0xD2, 0x4F)],
        mark: Some(Icon::HeartFilled),
    };
}

/// Real cassettes are 100.4 by 63.8 mm.
pub const CASSETTE_RATIO: f32 = 63.8 / 100.4;

pub fn paint_cassette(painter: &Painter, center: Pos2, width: f32, look: &Cassette, tilt: f32, turn: f32) {
    let size = vec2(width, width * CASSETTE_RATIO);
    let body = Rect::from_center_size(center, size);
    let t = Turned::new(painter, center, tilt);
    let at = |x: f32, y: f32| pos2(body.min.x + x * width, body.min.y + y * size.y);
    let part = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(at(x0, y0), at(x1, y1));
    let all = |r: f32| [r * width; 4];
    let dark = |c: Color32, amount: f32| theme::blend_rgb(c, Color32::BLACK, amount);

    kit::soft_shadow(painter, body, CornerRadius::same((width * 0.05) as u8), 4, 12, 125);
    t.rect(body.translate(vec2(0.0, width * 0.018)), all(0.045), dark(look.shell, 0.45));
    t.rect(body, all(0.045), look.shell);
    t.line(at(0.045, 0.012), at(0.955, 0.012), 1.0, Color32::from_white_alpha(48));
    // The thicker part at the bottom, where the tape comes out.
    t.poly([at(0.17, 1.0), at(0.215, 0.80), at(0.785, 0.80), at(0.83, 1.0)], dark(look.shell, 0.24));
    for x in [0.30, 0.70] {
        t.circle(at(x, 0.905), width * 0.017, dark(look.shell, 0.72));
    }
    for (x, y) in [(0.035, 0.065), (0.965, 0.065), (0.035, 0.935), (0.965, 0.935)] {
        t.circle(at(x, y), width * 0.012, dark(look.shell, 0.55));
    }

    // The paper label with its printed stripes.
    t.rect(part(0.07, 0.10, 0.93, 0.745), all(0.022), look.paper);
    t.rect(part(0.07, 0.57, 0.93, 0.66), [0.0; 4], look.stripes[0]);
    t.rect(part(0.07, 0.66, 0.93, 0.745), [0.0, 0.0, 0.022 * width, 0.022 * width], look.stripes[1]);
    if let Some(icon) = look.mark {
        let mark = t.at(at(0.5, 0.195));
        icons::paint_icon(painter, Rect::from_center_size(mark, Vec2::splat(width * 0.13)), icon, ink::CREAM);
    } else {
        for (y, to) in [(0.20, 0.84), (0.265, 0.62)] {
            t.line(at(0.16, y), at(to, y), (width * 0.011).max(1.0), theme::with_alpha(INK_DARK, 92));
        }
    }

    // The window with the two reels and the tape around them.
    let hole = part(0.235, 0.335, 0.765, 0.635);
    t.rect(hole.expand(width * 0.012), all(0.075), dark(look.paper, 0.22));
    t.rect(hole, all(0.066), Color32::from_rgb(0x1D, 0x18, 0x1C));
    let tape = Color32::from_rgb(0x5A, 0x3D, 0x33);
    t.rect(part(0.405, 0.375, 0.53, 0.595), all(0.004), tape);
    t.rect(part(0.53, 0.40, 0.575, 0.57), all(0.004), dark(tape, 0.35));
    for x in [0.335, 0.665] {
        let c = at(x, 0.485);
        let r = width * 0.078;
        t.circle(c, r, ink::CREAM);
        t.circle(c, r * 0.66, Color32::from_rgb(0x1D, 0x18, 0x1C));
        for i in 0..6 {
            let dir = Vec2::angled(turn + TAU * i as f32 / 6.0);
            t.line(c + dir * r * 0.70, c + dir * r * 0.34, (width * 0.017).max(1.2), ink::CREAM);
        }
    }
}

/// A playlist: its cover, with the tape in front. `rect` is square; the tape looks out on the right.
#[allow(clippy::too_many_arguments)]
pub fn paint_mixtape(app: &mut YtMusicApp, ui: &Ui, rect: Rect, url: Option<&str>, seed: &str, room: &AlbumPalette, lift_t: f32, turn: f32) {
    let inks = url.and_then(|u| app.art_cache.palette(u)).unwrap_or(*room);
    let side = rect.height();
    let cover = Rect::from_min_size(rect.min, Vec2::splat(side * 0.86));
    views::paint_sleeve(app, ui, cover, url, seed, lift_t);
    paint_front_tape(ui.painter(), rect, &Cassette::of(&inks), lift_t, turn);
}

/// Liked songs: a pink sleeve with a heart, and the tape to it.
pub fn paint_liked(painter: &Painter, rect: Rect, lift_t: f32, turn: f32) {
    let side = rect.height() * 0.86;
    let cover = Rect::from_min_size(rect.min, Vec2::splat(side));
    kit::sleeve_shadow(painter, cover, lift_t);
    painter.rect_filled(cover, CornerRadius::same(kit::SLEEVE_RADIUS), ink::PINK);
    kit::paint_halftone(painter, cover, cover.left_bottom(), Vec2::splat(side * 1.15), 10.0, Color32::from_rgb(0xF0, 0x5C, 0x8A));
    kit::paint_grain(painter, cover, CornerRadius::same(kit::SLEEVE_RADIUS), 1.0);
    let heart = Rect::from_center_size(cover.center() - vec2(side * 0.06, side * 0.10), Vec2::splat(side * 0.52));
    icons::paint_icon(painter, heart, Icon::HeartFilled, theme::TEXT_PRIMARY);
    kit::sleeve_edges(painter, cover);
    paint_front_tape(painter, rect, &Cassette::LIKED, lift_t, turn);
}

fn paint_front_tape(painter: &Painter, rect: Rect, look: &Cassette, lift_t: f32, turn: f32) {
    let side = rect.height();
    let width = side * 0.70;
    let low = rect.min + vec2(side * 1.085 - width * 0.5, side - width * CASSETTE_RATIO * 0.5 - side * 0.015);
    paint_cassette(painter, low - vec2(0.0, 4.0 * lift_t), width, look, -0.075 * (1.0 - lift_t), turn);
}

// ============================================================================
// Album: a CD in its case
// ============================================================================

/// An album: a CD case with its spine on the left. `out_t` pulls the disc out. `rect` is square.
#[allow(clippy::too_many_arguments)]
pub fn paint_album(app: &mut YtMusicApp, ui: &Ui, rect: Rect, url: Option<&str>, seed: &str, lift_t: f32, out_t: f32) {
    let side = rect.height();
    let spine = side * 0.075;
    let case = Rect::from_min_size(rect.min + vec2(0.0, spine * 0.5), vec2(side, side - spine));
    let r = case.height() * 0.468;
    kit::paint_compact_disc(ui.painter(), pos2(case.max.x - r + side * (0.115 + 0.10 * out_t), case.center().y), r);

    kit::sleeve_shadow(ui.painter(), case, lift_t);
    let cover = Rect::from_min_max(pos2(case.min.x + spine, case.min.y), case.max);
    app.art_cache.paint_thumbnail(ui, cover, url, CornerRadius { nw: 0, sw: 0, ne: 3, se: 3 }, seed);
    let painter = ui.painter();
    let back = Rect::from_min_max(case.min, pos2(cover.min.x, case.max.y));
    painter.rect_filled(back, CornerRadius { nw: 3, sw: 3, ne: 0, se: 0 }, Color32::from_rgb(0x25, 0x23, 0x2A));
    // Ribs on the spine, and the light on the clear plastic.
    let rib = Stroke::new(1.0_f32, Color32::from_white_alpha(34));
    for i in 1..4 {
        painter.vline(back.min.x + spine * i as f32 / 4.0, (back.min.y + 5.0)..=(back.max.y - 5.0), rib);
    }
    painter.vline(back.max.x, back.y_range(), Stroke::new(1.2_f32, Color32::from_black_alpha(130)));
    let (w, h) = (cover.width(), cover.height());
    let shine = |a: f32, b: f32, alpha: u8| {
        let points = vec![pos2(cover.min.x + w * a, cover.min.y), pos2(cover.min.x + w * b, cover.min.y), cover.min + vec2(0.0, h * b), cover.min + vec2(0.0, h * a)];
        painter.add(Shape::convex_polygon(points, Color32::from_white_alpha(alpha), Stroke::NONE));
    };
    shine(0.34, 0.62, 20);
    shine(0.67, 0.74, 14);
    painter.hline((case.min.x + 2.0)..=(case.max.x - 2.0), case.min.y + 0.5, Stroke::new(1.0_f32, Color32::from_white_alpha(80)));
    painter.hline((case.min.x + 2.0)..=(case.max.x - 2.0), case.max.y - 0.5, Stroke::new(1.0_f32, Color32::from_white_alpha(30)));
}

// ============================================================================
// Artist: a backstage pass
// ============================================================================

/// How far above the pass its pin is, for a pass that is 1 wide.
pub const PASS_STRAP: f32 = 0.17;

/// How high a pass is for its width. With words it also carries the name of the artist.
pub fn pass_height(width: f32, with_name: bool) -> f32 {
    width * if with_name { 1.30 } else { 1.12 }
}

/// An artist: a pass with a photo on a strap. The pin that holds it is above `rect`.
/// `name` prints the name and one line under it on the pass. The strap has the colour of the artist sticker.
#[allow(clippy::too_many_arguments)]
pub fn paint_pass(app: &mut YtMusicApp, ui: &Ui, rect: Rect, url: Option<&str>, seed: &str, name: Option<(&str, &str)>, room: &AlbumPalette, hover_t: f32, angle: f32) {
    let inks = url.and_then(|u| app.art_cache.palette(u)).unwrap_or(*room);
    let w = rect.width();
    let painter = ui.painter();
    let slot_y = rect.min.y + w * 0.068;
    let nail = pos2(rect.center().x, rect.min.y - w * PASS_STRAP);
    let t = Turned::new(painter, nail, angle);

    // The strap: a loop over the pin. Both halves meet in the clip.
    let strap = views::place::ARTIST.0;
    let band = w * 0.080;
    let low = pos2(nail.x, slot_y - w * 0.030);
    for (side, color) in [(1.0, theme::blend_rgb(strap, Color32::BLACK, 0.32)), (-1.0, strap)] {
        let mid = pos2(nail.x + side * w * 0.058, nail.y + w * 0.06);
        let half = vec2(band * 0.5, 0.0);
        // One mesh, so there is no seam in the fold.
        let mut cloth = Mesh::default();
        for (p, half) in [(nail, half * 0.7), (mid, half), (low, half)] {
            cloth.colored_vertex(t.at(p - half), color);
            cloth.colored_vertex(t.at(p + half), color);
        }
        for i in [0, 2] {
            cloth.add_triangle(i, i + 1, i + 2);
            cloth.add_triangle(i + 1, i + 3, i + 2);
        }
        painter.add(Shape::mesh(cloth));
    }
    painter.circle_filled(nail + vec2(0.0, 1.5), w * 0.036, Color32::from_black_alpha(110));
    painter.circle_filled(nail, w * 0.034, Color32::from_rgb(0xC9, 0xCD, 0xD6));
    painter.circle_filled(nail - vec2(w * 0.010, w * 0.010), w * 0.011, Color32::WHITE);

    let card = Rect::from_min_size(rect.min, vec2(w, pass_height(w, name.is_some())));
    let shadow = Rect::from_center_size(t.at(card.center()), card.size());
    kit::soft_shadow(painter, shadow, CornerRadius::same((w * 0.08) as u8), 5, 16, 115);
    t.rect(card.translate(vec2(0.0, 2.0)), [w * 0.075; 4], theme::blend_rgb(ink::CREAM, INK_DARK, 0.38));
    t.rect(card, [w * 0.075; 4], ink::CREAM);
    let margin = w * 0.055;
    let photo = Rect::from_min_size(card.min + vec2(margin, w * 0.145), vec2(w - margin * 2.0, w * 0.86));
    let photo = if name.is_none() { Rect::from_min_max(photo.min, pos2(photo.max.x, card.max.y - margin)) } else { photo };

    match url.and_then(|u| app.art_cache.photo(ui.ctx(), u)) {
        Some((texture, alpha)) => {
            t.rect(photo, [0.0; 4], inks.primary);
            // Photos are square. Faces are mostly in the upper part.
            let keep = photo.height() / photo.width();
            let top = (1.0 - keep) * 0.3;
            let uv = Rect::from_min_max(pos2(0.0, top), pos2(1.0, top + keep));
            t.picture(texture, photo, uv, Color32::from_white_alpha((alpha * 255.0) as u8));
        }
        None => {
            let ink = icons::seed_color(seed);
            t.rect(photo, [0.0; 4], ink);
            icons::paint_icon(painter, Rect::from_center_size(t.at(photo.center()), Vec2::splat(w * 0.36)), Icon::Artist, theme::with_alpha(theme::TEXT_PRIMARY, 200));
        }
    }

    // The slot with the clip through it.
    t.rect(Rect::from_center_size(pos2(nail.x, slot_y), vec2(w * 0.24, w * 0.052)), [w * 0.026; 4], theme::blend_rgb(ink::CREAM, INK_DARK, 0.82));
    let steel = Color32::from_rgb(0xC9, 0xCD, 0xD6);
    let clip = Rect::from_center_size(pos2(nail.x, slot_y - w * 0.036), vec2(w * 0.125, w * 0.085));
    t.rect(clip.translate(vec2(0.0, 1.5)), [w * 0.018; 4], Color32::from_black_alpha(90));
    t.rect(clip, [w * 0.018; 4], steel);
    t.rect(Rect::from_min_max(clip.min, pos2(clip.max.x, clip.min.y + clip.height() * 0.42)), [w * 0.018, w * 0.018, 0.0, 0.0], theme::blend_rgb(steel, Color32::WHITE, 0.55));
    t.circle(clip.center() + vec2(0.0, clip.height() * 0.14), w * 0.013, theme::blend_rgb(steel, INK_DARK, 0.6));

    if let Some((name, about)) = name {
        let room = card.width() - margin * 2.0;
        let mid = (photo.max.y + card.max.y) * 0.5;
        let title = kit::layout_rows(ui, name, kit::bold(w * 0.103), INK_DARK, room, 1);
        let line = kit::layout_rows(ui, about, egui::FontId::proportional((w * 0.083).max(11.5)), INK_DARK, room, 1);
        t.text(pos2(card.center().x, mid - w * 0.052), title, INK_DARK);
        t.text(pos2(card.center().x, mid + w * 0.068), line, theme::blend_rgb(INK_DARK, ink::CREAM, 0.34));
    }
    if hover_t > 0.01 {
        kit::paint_play_badge(painter, room, t.at(photo.max - vec2(w * 0.15, w * 0.14)), 17.0, Icon::ChevronRight, hover_t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn albums_and_playlists_are_told_apart() {
        assert!(is_album("MPREb_abc", ""));
        assert!(is_album("VLOLAK5uy_x", "Album • Molchat Doma • 2018"));
        assert!(is_album("x", "EP • 2021"));
        assert!(is_album("x", "Single"));
        assert!(!is_album("VLPL123", "Playlist • 40 songs"));
        // Words that only contain the short ones.
        assert!(!is_album("VLPL123", "Deep sleep • 12 songs"));
    }

    #[test]
    fn a_turned_painter_keeps_distances_and_turns_with_the_clock() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let painter = ctx.debug_painter();
            let nail = pos2(100.0, 50.0);
            let straight = Turned::new(&painter, nail, 0.0);
            assert_eq!(straight.at(pos2(120.0, 90.0)), pos2(120.0, 90.0));
            let quarter = Turned::new(&painter, nail, TAU / 4.0).at(pos2(100.0, 80.0));
            assert!((quarter - pos2(70.0, 50.0)).length() < 1e-3, "{quarter:?}");
        });
    }

    fn frame(ctx: &egui::Context, time: f64, pointer: Option<Pos2>, mut add: impl FnMut(&egui::Context)) {
        let mut input = egui::RawInput { time: Some(time), ..Default::default() };
        if let Some(p) = pointer {
            input.events.push(egui::Event::PointerMoved(p));
        }
        let _ = ctx.run(input, |ctx| {
            anim::sync_frame_state(ctx, true, false, true);
            add(ctx);
        });
    }

    #[test]
    fn a_pushed_pass_swings_both_ways_and_comes_to_rest() {
        let ctx = egui::Context::default();
        let id = Id::new("pass");
        let (mut left, mut right, mut last) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..900 {
            let touched = (3..30).contains(&i);
            let x = 10.0 + i.min(30) as f32 * 8.0;
            frame(&ctx, f64::from(i) / 60.0, Some(pos2(x, 10.0)), |ctx| last = swing(ctx, id, touched));
            left = left.min(last);
            right = right.max(last);
        }
        assert!(left < -0.02 && right > 0.02, "it must swing both ways: {left} {right}");
        assert!(left > -0.2 && right < 0.2, "it must not turn over: {left} {right}");
        assert_eq!(last, 0.0, "it must stop");
        assert!(!ctx.data(|d| d.is_empty()) || last == 0.0);
    }

    #[test]
    fn nothing_moves_without_animations() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            anim::sync_frame_state(ctx, false, false, true);
            assert_eq!(swing(ctx, Id::new("a"), true), 0.0);
            let rest = reels(ctx, Id::new("b"), false);
            assert_eq!(reels(ctx, Id::new("b"), true), rest);
        });
    }
}
