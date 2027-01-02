//! The things music comes on. Each kind has its own object, so you see what you will get before you
//! read a word: a song is a record, a playlist is a mixtape, an album is a CD in its case, and an
//! artist is a round portrait in a dark record rim.

use std::f32::consts::{FRAC_PI_2, TAU};

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, CornerRadius, Id, Painter, Pos2, Rect, Shape, Stroke, TextureId, Ui, Vec2, pos2, vec2};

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

/// A painter for something that stands or lies at an angle: everything is laid out straight and
/// turned around `pivot` on the way to the screen.
struct Turned<'a> {
    painter: &'a Painter,
    pivot: Pos2,
    sin: f32,
    cos: f32,
}

impl<'a> Turned<'a> {
    fn new(painter: &'a Painter, pivot: Pos2, angle: f32) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self { painter, pivot, sin, cos }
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

    let shadow_size = cassette_shadow_size(size, tilt);
    kit::soft_shadow(painter, Rect::from_center_size(center, shadow_size), CornerRadius::same((width * 0.05) as u8), 4, 12, 125);
    // Keep the darker underside edge pointing downward on screen even when the tape stands upright.
    let drop = vec2(t.sin, t.cos) * (width * 0.018);
    t.rect(body.translate(drop), all(0.045), dark(look.shell, 0.45));
    t.rect(body, all(0.045), look.shell);
    t.line(at(0.045, 0.012), at(0.955, 0.012), 1.0, Color32::from_white_alpha(52));
    if t.sin.abs() > t.cos.abs() {
        t.line(at(0.012, 0.045), at(0.012, 0.955), 1.0, Color32::from_white_alpha(38));
    }
    // The thicker part at the bottom, where the tape comes out.
    t.poly([at(0.17, 1.0), at(0.215, 0.79), at(0.785, 0.79), at(0.83, 1.0)], dark(look.shell, 0.24));
    for x in [0.30, 0.70] {
        t.circle(at(x, 0.90), width * 0.017, dark(look.shell, 0.72));
    }
    for (x, y) in [(0.036, 0.055), (0.964, 0.055), (0.036, 0.94), (0.964, 0.94)] {
        t.circle(at(x, y), width * 0.011, dark(look.shell, 0.55));
    }

    // The paper label with its printed stripes along the edge, so upright mixtapes show their colours.
    t.rect(part(0.065, 0.075, 0.935, 0.745), all(0.022), look.paper);
    t.rect(part(0.065, 0.075, 0.935, 0.125), [0.022 * width, 0.022 * width, 0.0, 0.0], look.stripes[0]);
    t.rect(part(0.065, 0.125, 0.935, 0.160), [0.0; 4], look.stripes[1]);
    t.rect(part(0.065, 0.690, 0.935, 0.745), [0.0, 0.0, 0.022 * width, 0.022 * width], look.stripes[0]);
    if let Some(icon) = look.mark {
        let mark = t.at(at(0.5, 0.225));
        icons::paint_icon(painter, Rect::from_center_size(mark, Vec2::splat(width * 0.095)), icon, ink::CREAM);
    } else {
        for (y, to) in [(0.205, 0.85), (0.252, 0.63)] {
            t.line(at(0.14, y), at(to, y), (width * 0.010).max(1.0), theme::with_alpha(INK_DARK, 92));
        }
    }

    // The window with the two reels and the tape around them.
    let hole = part(0.215, 0.305, 0.785, 0.595);
    t.rect(hole.expand(width * 0.010), all(0.072), dark(look.paper, 0.22));
    t.rect(hole, all(0.064), Color32::from_rgb(0x1D, 0x18, 0x1C));
    let tape = Color32::from_rgb(0x5A, 0x3D, 0x33);
    t.rect(part(0.395, 0.345, 0.54, 0.555), all(0.004), tape);
    t.rect(part(0.54, 0.37, 0.585, 0.53), all(0.004), dark(tape, 0.35));
    for x in [0.325, 0.675] {
        let c = at(x, 0.450);
        let r = width * 0.076;
        t.circle(c, r, ink::CREAM);
        t.circle(c, r * 0.65, Color32::from_rgb(0x1D, 0x18, 0x1C));
        for i in 0..6 {
            let dir = Vec2::angled(turn + TAU * i as f32 / 6.0);
            t.line(c + dir * r * 0.70, c + dir * r * 0.33, (width * 0.016).max(1.2), ink::CREAM);
        }
    }
}

fn cassette_shadow_size(size: Vec2, tilt: f32) -> Vec2 {
    let (s, c) = tilt.sin_cos();
    if s.abs() > c.abs() { vec2(size.y, size.x) } else { size }
}

/// A playlist: its cover, with the upright tape looking out behind it. `rect` is square.
#[allow(clippy::too_many_arguments)]
pub fn paint_mixtape(app: &mut YtMusicApp, ui: &Ui, rect: Rect, url: Option<&str>, seed: &str, room: &AlbumPalette, lift_t: f32, turn: f32) {
    let inks = url.and_then(|u| app.art_cache.palette(u)).unwrap_or(*room);
    paint_tape_behind(ui.painter(), rect, &Cassette::of(&inks), lift_t, turn);
    views::paint_sleeve(app, ui, rect, url, seed, lift_t);
}

/// Liked songs: a pink sleeve with a heart, and the upright tape to it.
pub fn paint_liked(painter: &Painter, rect: Rect, lift_t: f32, turn: f32) {
    paint_tape_behind(painter, rect, &Cassette::LIKED, lift_t, turn);
    let (side, cover) = (rect.height(), rect);
    kit::sleeve_shadow(painter, cover, lift_t);
    painter.rect_filled(cover, CornerRadius::same(kit::SLEEVE_RADIUS), ink::PINK);
    kit::paint_halftone(painter, cover, cover.left_bottom(), Vec2::splat(side * 1.15), 10.0, Color32::from_rgb(0xF0, 0x5C, 0x8A));
    kit::paint_grain(painter, cover, CornerRadius::same(kit::SLEEVE_RADIUS), 1.0);
    let heart = Rect::from_center_size(cover.center(), Vec2::splat(side * 0.52));
    icons::paint_icon(painter, heart, Icon::HeartFilled, theme::TEXT_PRIMARY);
    kit::sleeve_edges(painter, cover);
}

/// How far the upright tape looks out from behind a cover that is 1 wide: shell edge, label and a
/// good share of both reels.
pub const TAPE_OUT: f32 = 0.270;

/// How far the tape slides out further under the pointer, for a cover that is 1 wide.
const TAPE_SLIDE: f32 = 0.065;

/// The cover hides nothing of itself: the tape stands upright behind it and slides out under the pointer.
fn paint_tape_behind(painter: &Painter, rect: Rect, look: &Cassette, lift_t: f32, turn: f32) {
    let side = rect.height();
    // Same height as the CD disc behind an album cover (about 86 % of the cover).
    let length = side * 0.86;
    let thickness = length * CASSETTE_RATIO;
    let center = pos2(rect.max.x + side * (TAPE_OUT + TAPE_SLIDE * lift_t) - thickness * 0.5, rect.center().y);
    paint_cassette(painter, center, length, look, FRAC_PI_2 + 0.025 * (1.0 - lift_t), turn);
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
// Artist: a round portrait in a dark record rim
// ============================================================================

/// Fraction of the outer radius taken by the photo inside the record rim.
const PORTRAIT_INNER: f32 = 0.882;

/// An artist: a round portrait framed by a slim dark record rim with fine grooves.
/// `hover_t` brings the photo slightly closer; `light_t` turns the soft light on the rim while the
/// photo stays upright.
#[allow(clippy::too_many_arguments)]
pub fn paint_artist(
    app: &mut YtMusicApp,
    ui: &Ui,
    center: Pos2,
    radius: f32,
    url: Option<&str>,
    seed: &str,
    room: &AlbumPalette,
    hover_t: f32,
    light_t: f32,
) {
    let painter = ui.painter();
    let outer = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    let drop = (5.0 + 3.0 * hover_t).round() as i8;
    let blur = (14.0 + 6.0 * hover_t).round() as u8;
    let shadow_a = (108.0 + 18.0 * hover_t).round() as u8;
    kit::soft_shadow(painter, outer, CornerRadius::same(radius.round().min(255.0) as u8), drop, blur, shadow_a);

    let inner_r = radius * PORTRAIT_INNER;
    let rim_w = radius - inner_r;
    let vinyl = theme::blend_rgb(room.tray, Color32::from_rgb(0x15, 0x14, 0x19), 0.52);
    let sheen_ink = theme::blend_rgb(theme::blend_rgb(room.primary, ink::CREAM, 0.58), Color32::WHITE, 0.12);
    let light_angle = -0.78 + 0.92 * light_t;

    // Dark record body, calm broad sheen, then crisp dark groove troughs and lit groove ridges.
    painter.circle_filled(center, radius, vinyl);
    paint_rim_sheen(painter, center, inner_r + 0.5, radius - 0.7, light_angle, sheen_ink, 42.0);
    for frac in [0.23, 0.50, 0.77] {
        let gr = inner_r + rim_w * frac;
        painter.circle_stroke(center, gr, Stroke::new(0.9_f32, Color32::from_black_alpha(175)));
        let ridge = (gr + 0.75).min(radius - 0.7);
        paint_rim_sheen(painter, center, (ridge - 0.38).max(inner_r), (ridge + 0.38).min(radius - 0.5), light_angle, sheen_ink, 96.0);
    }

    // Calm outer bevel so the dark rim stays distinct on dark rooms too.
    let edge_ink = theme::blend_rgb(room.border_strong, ink::CREAM, 0.25);
    painter.circle_stroke(center, radius - 0.5, Stroke::new(1.0_f32, theme::with_alpha(edge_ink, 62)));

    // Portrait photo (or artist fallback) filling the inner circle, always upright.
    let inner_rect = Rect::from_center_size(center, Vec2::splat(inner_r * 2.0));
    match url.and_then(|u| app.art_cache.photo(ui.ctx(), u)) {
        Some((texture, alpha)) => {
            if alpha < 0.999 {
                icons::paint_artist_placeholder(painter, inner_rect, seed);
            } else {
                painter.circle_filled(center, inner_r, vinyl);
            }
            // Slight base crop lets us bias upward toward faces and zoom 3.5 % under the pointer
            // without ever leaving the 0..1 texture bounds.
            let zoom = 1.06 * (1.0 + 0.035 * hover_t);
            let tint = Color32::from_white_alpha((alpha * 255.0).round() as u8);
            paint_photo_circle(painter, center, inner_r + 0.4, texture, zoom, 0.472, tint);
        }
        None => {
            icons::paint_artist_placeholder(painter, inner_rect, seed);
        }
    }

    // Clean recessed seam between the photo and the dark vinyl rim (also anti-aliases the mesh edge).
    painter.circle_stroke(center, inner_r + 0.4, Stroke::new(1.6_f32, vinyl));
    painter.circle_stroke(center, inner_r - 0.15, Stroke::new(0.75_f32, theme::with_alpha(sheen_ink, 22)));
}

/// Smooth directional sheen band around a ring, symmetric across the centre like light on grooves.
fn paint_rim_sheen(painter: &Painter, center: Pos2, r_in: f32, r_out: f32, angle: f32, ink: Color32, max_alpha: f32) {
    const STEPS: u32 = 72;
    let [r, g, b, _] = ink.to_srgba_unmultiplied();
    let mut mesh = Mesh::default();
    mesh.vertices.reserve(((STEPS + 1) * 2) as usize);
    mesh.indices.reserve((STEPS * 6) as usize);
    for i in 0..=STEPS {
        let a = TAU * i as f32 / STEPS as f32;
        let dir = Vec2::angled(a);
        let c1 = (a - angle).cos().abs();
        let c2 = (a - (angle + 1.05)).cos().abs();
        let power = (c1.powf(5.5) * 0.56 + c1.powf(20.0) * 0.44 + c2.powf(10.0) * 0.12).clamp(0.0, 1.0);
        let alpha = (power * max_alpha).round().clamp(0.0, 255.0) as u8;
        let color = Color32::from_rgba_unmultiplied(r, g, b, alpha);
        mesh.vertices.push(Vertex { pos: center + dir * r_in, uv: WHITE_UV, color });
        mesh.vertices.push(Vertex { pos: center + dir * r_out, uv: WHITE_UV, color });
    }
    for i in 0..STEPS {
        let k = i * 2;
        mesh.indices.extend_from_slice(&[k, k + 1, k + 2, k + 1, k + 3, k + 2]);
    }
    painter.add(Shape::mesh(mesh));
}

/// Paints a square texture clipped to a circle, upright, with optional zoom and vertical bias.
fn paint_photo_circle(painter: &Painter, center: Pos2, radius: f32, texture: TextureId, zoom: f32, v_center: f32, tint: Color32) {
    const STEPS: u32 = 64;
    let half_uv = 0.5 / zoom.max(1.0);
    let vc = v_center.clamp(half_uv, 1.0 - half_uv);
    let mut mesh = Mesh::with_texture(texture);
    mesh.vertices.reserve(STEPS as usize + 1);
    mesh.indices.reserve(STEPS as usize * 3);
    mesh.vertices.push(Vertex { pos: center, uv: pos2(0.5, vc), color: tint });
    for i in 0..STEPS {
        let a = TAU * i as f32 / STEPS as f32;
        let dir = Vec2::angled(a);
        mesh.vertices.push(Vertex {
            pos: center + dir * radius,
            uv: pos2(0.5 + dir.x * half_uv, vc + dir.y * half_uv),
            color: tint,
        });
    }
    for i in 0..STEPS {
        mesh.indices.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % STEPS]);
    }
    painter.add(Shape::mesh(mesh));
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

    #[test]
    fn upright_cassette_shadow_matches_its_upright_shape() {
        let size = vec2(140.0, 140.0 * CASSETTE_RATIO);
        let flat = cassette_shadow_size(size, -0.07);
        assert!(flat.x > flat.y);
        let upright = cassette_shadow_size(size, FRAC_PI_2 + 0.025);
        assert!(upright.y > upright.x);
        assert!((upright.x - size.y).abs() < 1e-4 && (upright.y - size.x).abs() < 1e-4);
    }

    #[test]
    fn upright_cassette_stays_within_cover_height_and_behind_left_edge() {
        let length = 0.86_f32;
        let thickness = length * CASSETTE_RATIO;
        assert!(length < 1.0 && length > 0.80, "tape should match CD disc height: {length}");
        for lift_t in [0.0_f32, 1.0] {
            let right_out = TAPE_OUT + TAPE_SLIDE * lift_t;
            let left_edge = 1.0 + right_out - thickness;
            assert!(left_edge > 0.0, "tape must stay behind the cover on the left: {left_edge}");
            assert!(right_out > 0.22, "tape must peek out far enough to show shell, label and reels: {right_out}");
        }
    }

    #[test]
    fn artist_photo_crop_stays_inside_texture_bounds() {
        for hover_t in [0.0_f32, 0.5, 1.0] {
            let zoom = 1.06 * (1.0 + 0.035 * hover_t);
            let half_uv = 0.5 / zoom;
            let vc = 0.472_f32.clamp(half_uv, 1.0 - half_uv);
            assert!(vc - half_uv >= 0.0 && vc + half_uv <= 1.0);
            assert!(0.5 - half_uv >= 0.0 && 0.5 + half_uv <= 1.0);
        }
    }

    #[test]
    fn nothing_moves_without_animations() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            anim::sync_frame_state(ctx, false, false, true);
            let rest = reels(ctx, Id::new("b"), false);
            assert_eq!(reels(ctx, Id::new("b"), true), rest);
            assert_eq!(anim::hover_t_with_duration(ctx, Id::new("art_light"), false, 0.55), 0.0);
        });
    }
}
