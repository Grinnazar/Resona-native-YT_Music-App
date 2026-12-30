//! The parts every page is made of: type, printed textures, keys, records, stickers and tabs.
//!
//! One rule holds everywhere: **a thick edge underneath means it can be pressed**.
//! Information lies flat on the wall and never gets an edge, an outline or a glow.

use std::f32::consts::TAU;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

use egui::epaint::{Mesh, Shadow, Vertex};
use egui::{
    Align2, Color32, ColorImage, CornerRadius, CursorIcon, FontFamily, FontId, Frame, InnerResponse, Margin, Painter, Pos2, Rect,
    Response, RichText, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureId, TextureOptions,
    Ui, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::anim;
use crate::icons::{self, Icon};
use crate::theme::{self, AlbumPalette, INK_DARK};

// ============================================================================
// Type
// ============================================================================

pub const BOLD_FAMILY: &str = "bold";
pub const DISPLAY_FAMILY: &str = "display";

static BOLD: LazyLock<FontFamily> = LazyLock::new(|| FontFamily::Name(BOLD_FAMILY.into()));
static DISPLAY: LazyLock<FontFamily> = LazyLock::new(|| FontFamily::Name(DISPLAY_FAMILY.into()));

/// Onest Bold: titles, buttons and anything that names a thing.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, BOLD.clone())
}

/// Dela Gothic One: page names and song names shown big. Never below 18 px.
pub fn display(size: f32) -> FontId {
    FontId::new(size, DISPLAY.clone())
}

/// egui's own `strong()` only changes the colour, these change the letters.
pub trait Weight {
    fn bold(self) -> Self;
    fn display(self) -> Self;
}

impl Weight for RichText {
    fn bold(self) -> Self {
        self.family(BOLD.clone())
    }

    fn display(self) -> Self {
        self.family(DISPLAY.clone())
    }
}

/// Lays `text` out on at most `max_rows` rows, ending in an ellipsis when it does not fit.
pub fn layout_rows(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32, max_rows: usize) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, width.max(8.0));
    job.wrap.max_rows = max_rows;
    job.wrap.break_anywhere = max_rows == 1;
    ui.painter().layout_job(job)
}

/// Like `layout_rows`, but a title that needs a second row breaks before its bracket, so no single
/// word is left over: "Midnight Horizon" above "(Studio Edit)".
pub fn layout_title(ui: &Ui, text: &str, font: FontId, width: f32, max_rows: usize) -> Arc<egui::Galley> {
    let lay = |text: &str, rows: usize| layout_rows(ui, text, font.clone(), theme::TEXT_PRIMARY, width, rows);
    let one = lay(text, 1);
    if max_rows == 1 || !one.elided {
        return one;
    }
    if let Some(at) = text.find(" (").or_else(|| text.find(" [")) {
        let broken = lay(&format!("{}\n{}", &text[..at], &text[at + 1..]), max_rows);
        if !broken.elided {
            return broken;
        }
    }
    lay(text, max_rows)
}

// ============================================================================
// Sticker colours: one fixed colour per place, in every room
// ============================================================================

pub mod ink {
    use egui::Color32;

    /// "Play me". The yellow price sticker.
    pub const BUTTER: Color32 = Color32::from_rgb(0xFF, 0xD2, 0x4F);
    pub const CREAM: Color32 = Color32::from_rgb(0xFF, 0xF1, 0xDC);
    pub const TANGERINE: Color32 = Color32::from_rgb(0xFF, 0x9A, 0x4D);
    pub const SKY: Color32 = Color32::from_rgb(0x6C, 0xCB, 0xFF);
    pub const PINK: Color32 = Color32::from_rgb(0xFF, 0x7C, 0xA3);
    pub const MINT: Color32 = Color32::from_rgb(0x6F, 0xDD, 0xA4);
    pub const LILAC: Color32 = Color32::from_rgb(0xC3, 0xA9, 0xFF);
    pub const LEMON: Color32 = Color32::from_rgb(0xF4, 0xE2, 0x6B);
    pub const CORAL: Color32 = Color32::from_rgb(0xFF, 0x6B, 0x57);
}

// ============================================================================
// Printed textures, made once at start
// ============================================================================

struct Materials {
    grain: TextureHandle,
    vinyl: TextureHandle,
    disc: TextureHandle,
    dot: TextureHandle,
}

static MATERIALS: OnceLock<Materials> = OnceLock::new();

const GRAIN_SIDE: usize = 192;
const VINYL_SIDE: usize = 384;
const DISC_SIDE: usize = 288;
const DOT_SIDE: usize = 24;

pub fn load_materials(ctx: &egui::Context) {
    MATERIALS.get_or_init(|| Materials {
        grain: ctx.load_texture("resona_grain", grain_image(), TextureOptions::LINEAR_REPEAT),
        vinyl: ctx.load_texture("resona_vinyl", vinyl_image(), TextureOptions::LINEAR),
        disc: ctx.load_texture("resona_disc", disc_image(), TextureOptions::LINEAR),
        dot: ctx.load_texture("resona_dot", dot_image(), TextureOptions::LINEAR),
    });
}

fn hash(x: usize, y: usize, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65535.0
}

/// Uncoated card stock: fine tooth, soft blotches and a few short fibres. Tiles in both directions.
fn grain_image() -> ColorImage {
    let n = GRAIN_SIDE;
    let mut value = vec![0.0f32; n * n];
    for cells in [24usize, 48] {
        let step = n / cells;
        for y in 0..n {
            for x in 0..n {
                let (cx, cy) = (x / step, y / step);
                let (fx, fy) = ((x % step) as f32 / step as f32, (y % step) as f32 / step as f32);
                let corner = |i: usize, j: usize| hash((cx + i) % cells, (cy + j) % cells, cells as u32);
                let top = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * fx;
                let low = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * fx;
                value[y * n + x] += (top + (low - top) * fy - 0.5) * 0.42;
            }
        }
    }
    for y in 0..n {
        for x in 0..n {
            value[y * n + x] += (hash(x, y, 7) - 0.5) * 1.05;
        }
    }
    for f in 0..70 {
        let (mut x, mut y) = (hash(f, 1, 11) * n as f32, hash(f, 2, 11) * n as f32);
        let mut dir = hash(f, 3, 11) * TAU;
        let light = if hash(f, 4, 11) > 0.42 { 0.55 } else { -0.55 };
        for s in 0..(5 + (hash(f, 5, 11) * 9.0) as usize) {
            let i = (y as usize % n) * n + x as usize % n;
            value[i] += light;
            dir += (hash(f, 20 + s, 11) - 0.5) * 0.7;
            x = (x + dir.cos()).rem_euclid(n as f32);
            y = (y + dir.sin()).rem_euclid(n as f32);
        }
    }
    let pixels = value
        .iter()
        .map(|v| {
            let a = (v.abs() * 17.0).min(26.0) as u8;
            if *v > 0.0 { Color32::from_white_alpha(a) } else { Color32::from_black_alpha((a as f32 * 1.5) as u8) }
        })
        .collect();
    ColorImage::new([n, n], pixels)
}

/// A pressed record: fine grooves, darker gaps between songs and the two light wedges real vinyl shows.
/// The light belongs to the room, so this picture is never turned; only the label turns.
fn vinyl_image() -> ColorImage {
    let n = VINYL_SIDE;
    let c = n as f32 * 0.5;
    let mut pixels = Vec::with_capacity(n * n);
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let dist = dx.hypot(dy);
            let r = dist / (c - 1.0);
            let cover = (c - 1.0 - dist + 0.5).clamp(0.0, 1.0);
            let groove = (dist * 1.9).sin() * 0.5 + 0.5;
            let gap = [0.50f32, 0.66, 0.79, 0.965].iter().any(|g| (r - g).abs() < 0.007);
            let a = dy.atan2(dx);
            let wedge = |at: f32, tight: f32| (a - at).cos().abs().powf(tight);
            let light = wedge(-0.72, 26.0) * 0.40 + wedge(-0.50, 90.0) * 0.26 + wedge(0.95, 60.0) * 0.12;
            let mut v = 0.082 + groove * 0.022 + light * (0.62 + groove * 0.38);
            if gap {
                v = 0.055 + light * 0.22;
            }
            if r > 0.985 {
                v += 0.09;
            }
            let g = (v * 255.0).clamp(0.0, 255.0);
            pixels.push(Color32::from_rgba_unmultiplied(g as u8, (g * 0.97) as u8, (g * 1.02).min(255.0) as u8, (cover * 255.0) as u8));
        }
    }
    ColorImage::new([n, n], pixels)
}

/// The shiny side of a CD: silver, with the fans of colour that its tracks make out of the light.
fn disc_image() -> ColorImage {
    let n = DISC_SIDE;
    let c = n as f32 * 0.5;
    let mut pixels = Vec::with_capacity(n * n);
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let dist = dx.hypot(dy);
            let r = dist / (c - 1.0);
            let edge = |at: f32| ((dist - at * (c - 1.0)) + 0.5).clamp(0.0, 1.0);
            let a = dy.atan2(dx);
            let mut rgb = [0.70f32, 0.72, 0.77];
            for (at, tight, power) in [(-0.62f32, 5.0f32, 0.85f32), (2.35, 5.0, 0.7), (0.70, 16.0, 0.35), (-2.45, 16.0, 0.35)] {
                let mut off = (a - at).rem_euclid(TAU);
                if off > TAU / 2.0 {
                    off -= TAU;
                }
                let glow = (-(off * off) * tight).exp() * power;
                // The colour runs through the rainbow across the fan, and a little along the radius.
                let hue = (off * 1.25 + r * 0.55 + 0.42).rem_euclid(1.0) * TAU;
                for (i, v) in rgb.iter_mut().enumerate() {
                    let ink = 0.62 + 0.42 * (hue - i as f32 * TAU / 3.0).cos();
                    *v += (ink - *v) * glow;
                }
            }
            // The clear middle, the clamping ring and the hole.
            let clear = 1.0 - edge(0.335);
            let ring = if (r - 0.335).abs() < 0.012 || (r - 0.235).abs() < 0.010 { 0.16 } else { 0.0 };
            let v = rgb.map(|v| ((v + (0.86 - v) * clear * 0.75 - ring).clamp(0.0, 1.0) * 255.0) as u8);
            let alpha = (1.0 - edge(1.0)) * edge(0.13) * (1.0 - clear * 0.25);
            pixels.push(Color32::from_rgba_unmultiplied(v[0], v[1], v[2], (alpha * 255.0) as u8));
        }
    }
    ColorImage::new([n, n], pixels)
}

fn dot_image() -> ColorImage {
    let n = DOT_SIDE;
    let c = n as f32 * 0.5;
    let pixels = (0..n * n)
        .map(|i| {
            let (x, y) = ((i % n) as f32 + 0.5 - c, (i / n) as f32 + 0.5 - c);
            Color32::from_white_alpha(((c - 1.5 - x.hypot(y)).clamp(0.0, 1.0) * 255.0) as u8)
        })
        .collect();
    ColorImage::new([n, n], pixels)
}

fn uv_full() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
}

/// Outline of a rounded rectangle, clockwise from the top right corner.
pub fn rounded_outline(rect: Rect, radius: [f32; 4]) -> Vec<Pos2> {
    let max = rect.width().min(rect.height()) * 0.5;
    let [nw, ne, sw, se] = radius.map(|r| r.clamp(0.0, max));
    let mut pts = Vec::with_capacity(28);
    for (cc, r, a0) in [
        (pos2(rect.max.x - ne, rect.min.y + ne), ne, -TAU / 4.0),
        (pos2(rect.max.x - se, rect.max.y - se), se, 0.0),
        (pos2(rect.min.x + sw, rect.max.y - sw), sw, TAU / 4.0),
        (pos2(rect.min.x + nw, rect.min.y + nw), nw, TAU / 2.0),
    ] {
        for i in 0..=6 {
            let a = a0 + TAU / 4.0 * i as f32 / 6.0;
            pts.push(pos2(cc.x + a.cos() * r, cc.y + a.sin() * r));
        }
    }
    pts
}

fn fan(texture: TextureId, center: Pos2, ring: &[Pos2], color: Color32, uv: impl Fn(Pos2) -> Pos2) -> Mesh {
    let mut mesh = Mesh::with_texture(texture);
    mesh.vertices.push(Vertex { pos: center, uv: uv(center), color });
    mesh.vertices.extend(ring.iter().map(|&pos| Vertex { pos, uv: uv(pos), color }));
    let n = ring.len() as u32;
    for i in 0..n {
        mesh.indices.extend_from_slice(&[0, i + 1, (i + 1) % n + 1]);
    }
    mesh
}

fn grain_shape(pixels_per_point: f32, rect: Rect, radius: CornerRadius, strength: f32) -> Shape {
    let Some(m) = MATERIALS.get() else { return Shape::Noop };
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return Shape::Noop;
    }
    let scale = pixels_per_point / GRAIN_SIDE as f32;
    let ring = rounded_outline(rect, [radius.nw, radius.ne, radius.sw, radius.se].map(f32::from));
    let color = Color32::from_white_alpha((strength.clamp(0.0, 1.0) * 255.0) as u8);
    Shape::mesh(fan(m.grain.id(), rect.center(), &ring, color, |p| pos2((p.x - rect.min.x) * scale, (p.y - rect.min.y) * scale)))
}

/// Prints the paper grain over a surface that is already painted.
pub fn paint_grain(painter: &Painter, rect: Rect, radius: CornerRadius, strength: f32) {
    painter.add(grain_shape(painter.ctx().pixels_per_point(), rect, radius, strength));
}

#[derive(Clone, Copy, PartialEq)]
struct DotKey {
    rect: Rect,
    from: Pos2,
    reach: Vec2,
    cell: f32,
    color: Color32,
}

static DOTS: Mutex<Vec<(DotKey, Arc<Mesh>)>> = Mutex::new(Vec::new());

fn halftone_shape(rect: Rect, from: Pos2, reach: Vec2, cell: f32, color: Color32) -> Shape {
    let Some(m) = MATERIALS.get() else { return Shape::Noop };
    if rect.width() <= 1.0 || rect.height() <= 1.0 || reach.x <= 1.0 || reach.y <= 1.0 || color.a() == 0 {
        return Shape::Noop;
    }
    let key = DotKey { rect, from, reach, cell, color };
    let mut cache = DOTS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = cache.iter().position(|(k, _)| *k == key) {
        let hit = cache.remove(i);
        let mesh = hit.1.clone();
        cache.push(hit);
        return Shape::Mesh(mesh);
    }
    let mesh = Arc::new(halftone_mesh(m.dot.id(), &key));
    if cache.len() >= 10 {
        cache.remove(0);
    }
    cache.push((key, mesh.clone()));
    Shape::Mesh(mesh)
}

/// Halftone shading as on a gig poster: dots that shrink with the distance from `from`, cut off at `rect`.
/// The finished print is kept, so a still page costs nothing to repaint.
pub fn paint_halftone(painter: &Painter, rect: Rect, from: Pos2, reach: Vec2, cell: f32, color: Color32) {
    painter.add(halftone_shape(rect, from, reach, cell, color));
}

fn halftone_mesh(texture: TextureId, k: &DotKey) -> Mesh {
    let mut mesh = Mesh::with_texture(texture);
    // Printers turn the raster so the eye does not see rows.
    let (sin, cos) = 0.35f32.sin_cos();
    let span = (k.reach.x.max(k.reach.y) / k.cell).ceil() as i32 + 1;
    let edge = DOT_SIDE as f32 * 0.5 / (DOT_SIDE as f32 * 0.5 - 2.0);
    for j in -span..=span {
        for i in -span..=span {
            let (u, v) = ((i as f32 + (j & 1) as f32 * 0.5) * k.cell, j as f32 * k.cell * 0.866);
            let d = vec2(u * cos - v * sin, u * sin + v * cos);
            let far = vec2(d.x / k.reach.x, d.y / k.reach.y).length();
            if far >= 1.0 {
                continue;
            }
            let r = k.cell * 0.56 * (1.0 - far).powf(0.72);
            let c = k.from + d;
            if r < 0.45 || !k.rect.expand(r * 0.9).contains(c) {
                continue;
            }
            let dot = Rect::from_center_size(c, Vec2::splat(r * 2.0 * edge));
            let cut = dot.intersect(k.rect);
            let uv = |p: Pos2| ((p - dot.min) / dot.width()).to_pos2();
            mesh.add_rect_with_uv(cut, Rect::from_min_max(uv(cut.min), uv(cut.max)), k.color);
        }
    }
    mesh
}

/// The wall of the room: flat ink, halftone in the upper right corner, paper grain.
/// `boost` lets the print swell with the music.
pub fn paint_wall(painter: &Painter, rect: Rect, palette: &AlbumPalette, boost: f32) {
    painter.rect_filled(rect, CornerRadius::ZERO, palette.bg_canvas);
    let boost = (boost.clamp(0.0, 1.5) * 24.0).round() / 24.0;
    let reach = vec2((rect.width() * 0.62).min(980.0), (rect.height() * 0.72).min(640.0)) * (1.0 + boost * 0.16);
    paint_halftone(painter, rect, rect.right_top() + vec2(-24.0, 0.0), reach, 15.0, palette.dots);
    paint_grain(painter, rect, CornerRadius::ZERO, 1.0);
}

fn poster_shapes(ppp: f32, rect: Rect, palette: &AlbumPalette) -> Vec<Shape> {
    let cr = CornerRadius::same(SLEEVE_RADIUS);
    let reach = vec2((rect.width() * 0.70).min(780.0), (rect.height() * 1.45).min(420.0));
    vec![
        shadow_shape(rect, cr, 6, 20, 80),
        Shape::rect_filled(rect, cr, palette.poster),
        halftone_shape(rect, rect.right_bottom() + vec2(-10.0, 14.0), reach, 13.0, palette.poster_dots),
        grain_shape(ppp, rect, cr, 1.0),
    ]
}

/// A photo printed into the right side of a poster. It fades into the ink where the words are.
fn photo_shapes(rect: Rect, palette: &AlbumPalette, texture: TextureId, [w, h]: [usize; 2]) -> [Shape; 2] {
    let (aspect, own) = (rect.width() / rect.height().max(1.0), w as f32 / h.max(1) as f32);
    let uv = if own > aspect {
        let keep = aspect / own;
        Rect::from_min_max(pos2((1.0 - keep) * 0.5, 0.0), pos2((1.0 + keep) * 0.5, 1.0))
    } else {
        // Faces are mostly in the upper part of a photo.
        let keep = own / aspect;
        let top = (1.0 - keep) * 0.3;
        Rect::from_min_max(pos2(0.0, top), pos2(1.0, top + keep))
    };
    let mut photo = Mesh::with_texture(texture);
    photo.add_rect_with_uv(rect, uv, Color32::WHITE);
    let mut ink = Mesh::default();
    let stops = [(0.0, 255u8), (0.26, 246), (0.52, 176), (0.80, 44), (1.0, 26)];
    for (i, (x, a)) in stops.into_iter().enumerate() {
        let color = theme::with_alpha(palette.poster, a);
        let x = rect.min.x + rect.width() * x;
        ink.colored_vertex(pos2(x, rect.min.y), color);
        ink.colored_vertex(pos2(x, rect.max.y), color);
        if i > 0 {
            let n = i as u32 * 2;
            ink.add_triangle(n - 2, n - 1, n);
            ink.add_triangle(n - 1, n + 1, n);
        }
    }
    [Shape::mesh(photo), Shape::mesh(ink)]
}

/// A printed poster on the wall, for the top of a page. Cut square, like all printed matter here.
pub fn poster_frame<R>(
    ui: &mut Ui,
    palette: &AlbumPalette,
    margin: Margin,
    photo: Option<(TextureId, [usize; 2])>,
    add: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    framed(ui, margin, add, |ppp, rect| {
        let mut shapes = poster_shapes(ppp, rect, palette);
        if let Some((texture, size)) = photo {
            let grain = shapes.pop();
            shapes.extend(photo_shapes(rect, palette, texture, size));
            shapes.extend(grain);
        }
        shapes
    })
}

fn sheet_shapes(ppp: f32, rect: Rect, radius: f32, palette: &AlbumPalette) -> Vec<Shape> {
    let cr = CornerRadius::same(radius as u8);
    vec![Shape::rect_filled(rect, cr, palette.bg_sidebar), grain_shape(ppp, rect, cr, 0.8)]
}

fn raised_shapes(ppp: f32, rect: Rect, radius: f32, palette: &AlbumPalette) -> Vec<Shape> {
    let cr = CornerRadius::same(radius as u8);
    vec![shadow_shape(rect, cr, 12, 36, 130), Shape::rect_filled(rect, cr, palette.bg_surface), grain_shape(ppp, rect, cr, 0.9)]
}

/// Something that lies above the page (menus, drawers, dialogs): one clean shadow, grain, no outline.
pub fn paint_raised(painter: &Painter, rect: Rect, radius: f32, palette: &AlbumPalette) {
    painter.extend(raised_shapes(painter.ctx().pixels_per_point(), rect, radius, palette));
}

/// Auto-sized container on a raised surface.
pub fn raised_frame<R>(ui: &mut Ui, palette: &AlbumPalette, radius: f32, margin: Margin, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    framed(ui, margin, add, |ppp, rect| raised_shapes(ppp, rect, radius, palette))
}

/// Auto-sized container on a flat sheet.
pub fn sheet_frame<R>(ui: &mut Ui, palette: &AlbumPalette, radius: f32, margin: Margin, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    framed(ui, margin, add, |ppp, rect| sheet_shapes(ppp, rect, radius, palette))
}

/// Lays out the contents first, then slides the surface in behind them.
fn framed<R>(ui: &mut Ui, margin: Margin, add: impl FnOnce(&mut Ui) -> R, surface: impl FnOnce(f32, Rect) -> Vec<Shape>) -> InnerResponse<R> {
    let slot = ui.painter().add(Shape::Noop);
    let inner = Frame::new().inner_margin(margin).show(ui, add);
    ui.painter().set(slot, Shape::Vec(surface(ui.ctx().pixels_per_point(), inner.response.rect)));
    inner
}

/// A shallow tray that holds something you type or slide.
pub fn paint_tray(painter: &Painter, rect: Rect, radius: f32, palette: &AlbumPalette) {
    let cr = CornerRadius::same(radius.min(rect.height() * 0.5) as u8);
    painter.rect_filled(rect, cr, palette.tray);
}

pub fn soft_shadow(painter: &Painter, rect: Rect, radius: CornerRadius, drop: i8, blur: u8, alpha: u8) {
    painter.add(shadow_shape(rect, radius, drop, blur, alpha));
}

fn shadow_shape(rect: Rect, radius: CornerRadius, drop: i8, blur: u8, alpha: u8) -> Shape {
    Shadow { offset: [0, drop], blur, spread: 0, color: Color32::from_black_alpha(alpha) }.as_shape(rect, radius).into()
}

// ============================================================================
// Keys: everything that can be pressed
// ============================================================================

pub const KEY_DEPTH: f32 = 3.0;

/// The side of a key: the same ink, deeper.
pub fn edge_of(face: Color32) -> Color32 {
    theme::blend_rgb(face, Color32::BLACK, 0.42)
}

/// Paints a key and returns where its face ended up, so a label can ride on it.
pub fn paint_key(painter: &Painter, rect: Rect, radius: f32, face: Color32, depth: f32, press_t: f32) -> Rect {
    let cr = CornerRadius::same(radius.min(rect.height() * 0.5) as u8);
    let body = Rect::from_min_max(rect.min + vec2(0.0, depth), rect.max);
    if face.a() == 255 {
        painter.add(
            Shadow { offset: [0, 2], blur: 7, spread: 0, color: Color32::from_black_alpha((70.0 * (1.0 - press_t * 0.6)) as u8) }
                .as_shape(body, cr),
        );
    }
    painter.rect_filled(body, cr, edge_of(face));
    let top = Rect::from_min_max(rect.min, rect.max - vec2(0.0, depth)).translate(vec2(0.0, press_t * (depth - 0.75).max(0.0)));
    painter.rect_filled(top, cr, face);
    top
}

/// What a press looks like while it happens.
pub struct Press {
    pub rect: Rect,
    pub response: Response,
    pub hover_t: f32,
    pub press_t: f32,
    pub enabled: bool,
}

/// Room for something pressable, with pointer, keyboard focus, screen reader name and motion values.
pub fn pressable(ui: &mut Ui, size: Vec2, name: &str) -> Press {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    press_state(ui, rect, response, name)
}

pub fn press_state(ui: &Ui, rect: Rect, response: Response, name: &str) -> Press {
    let enabled = ui.is_enabled();
    let response = if enabled { response.on_hover_cursor(CursorIcon::PointingHand) } else { response };
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
    let ctx = ui.ctx();
    let hover_t = anim::hover_t(ctx, response.id.with("key_h"), enabled && response.hovered());
    let press_t = anim::hover_t_with_duration(ctx, response.id.with("key_p"), enabled && response.is_pointer_button_down_on(), 0.05);
    Press { rect, response, hover_t, press_t, enabled }
}

/// Tab is the key for the menu. Without this it would also put the focus on the first key of the page,
/// and then Space, L and the other shortcuts would no longer work. Shift+Tab still walks over the keys,
/// and from there Tab goes on.
pub fn stop_focus_step(ctx: &egui::Context) {
    ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
}

/// Shows where the keyboard is.
pub fn focus_ring(ui: &Ui, response: &Response, rect: Rect, radius: f32) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.5),
            CornerRadius::same((radius + 2.5) as u8),
            Stroke::new(2.0_f32, ink::CREAM),
            StrokeKind::Outside,
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The yellow sticker: play something.
    Pop,
    /// The colour of the record: confirm something.
    Accent,
    /// Everything else.
    Plain,
}

impl Tone {
    fn inks(self, p: &AlbumPalette, hover_t: f32) -> (Color32, Color32) {
        let lift = |c: Color32| theme::blend_rgb(c, Color32::WHITE, hover_t * 0.16);
        match self {
            Tone::Pop => (lift(p.pop), INK_DARK),
            Tone::Accent => (lift(p.primary), p.on_primary),
            Tone::Plain => (theme::blend_rgb(p.key, p.key_hover, hover_t), theme::TEXT_PRIMARY),
        }
    }
}

/// A labelled key.
pub fn key(ui: &mut Ui, palette: &AlbumPalette, icon: Option<Icon>, label: &str, tone: Tone) -> Response {
    key_sized(ui, palette, icon, label, tone, 37.0)
}

pub fn small_key(ui: &mut Ui, palette: &AlbumPalette, icon: Option<Icon>, label: &str, tone: Tone) -> Response {
    key_sized(ui, palette, icon, label, tone, 31.0)
}

fn key_sized(ui: &mut Ui, palette: &AlbumPalette, icon: Option<Icon>, label: &str, tone: Tone, height: f32) -> Response {
    let size = if height > 34.0 { 14.0 } else { 13.0 };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), bold(size), Color32::WHITE);
    let icon_w = if icon.is_some() { size + 8.0 } else { 0.0 };
    let pad = if height > 34.0 { 17.0 } else { 12.0 };
    let p = pressable(ui, vec2(galley.size().x + icon_w + pad * 2.0, height), label);
    if ui.is_rect_visible(p.rect) {
        let (face, fg) = tone.inks(palette, p.hover_t);
        let (face, fg) = if p.enabled { (face, fg) } else { (theme::blend_rgb(face, palette.bg_canvas, 0.6), theme::with_alpha(fg, 130)) };
        let top = paint_key(ui.painter(), p.rect, 9.0, face, KEY_DEPTH, p.press_t);
        let mut x = top.center().x - (galley.size().x + icon_w) * 0.5;
        if let Some(icon) = icon {
            icons::paint_icon(ui.painter(), Rect::from_center_size(pos2(x + size * 0.5, top.center().y), Vec2::splat(size)), icon, fg);
            x += icon_w;
        }
        ui.painter().galley_with_override_text_color(pos2(x, top.center().y - galley.size().y * 0.5), galley, fg);
        focus_ring(ui, &p.response, p.rect, 9.0);
    }
    p.response
}

/// A square key with a picture on it.
pub fn icon_key(ui: &mut Ui, palette: &AlbumPalette, icon: Icon, size: f32, icon_size: f32, active: bool, tooltip: &str) -> Response {
    icon_key_lit(ui, palette, icon, size, icon_size, active, (palette.primary, palette.on_primary), tooltip)
}

/// An `icon_key` that takes its own colours (face, sign) while it is switched on.
#[allow(clippy::too_many_arguments)]
pub fn icon_key_lit(ui: &mut Ui, palette: &AlbumPalette, icon: Icon, size: f32, icon_size: f32, active: bool, lit: (Color32, Color32), tooltip: &str) -> Response {
    let p = pressable(ui, Vec2::splat(size), tooltip);
    if ui.is_rect_visible(p.rect) {
        let active_t = anim::active_t(ui.ctx(), p.response.id.with("on"), active);
        let (rest, _) = Tone::Plain.inks(palette, p.hover_t);
        let face = theme::blend_rgb(rest, lit.0, active_t);
        let mut fg = theme::lerp_rgba(theme::TEXT_PRIMARY, lit.1, active_t);
        let radius = (size * 0.27).clamp(6.0, 10.0);
        // A key that is switched on stays down.
        let down = p.press_t.max(active_t * 0.8);
        let top = if p.enabled {
            paint_key(ui.painter(), p.rect, radius, face, KEY_DEPTH, down)
        } else {
            fg = theme::with_alpha(fg, 105);
            p.rect.translate(vec2(0.0, -KEY_DEPTH * 0.5))
        };
        icons::paint_icon(ui.painter(), Rect::from_center_size(top.center(), Vec2::splat(icon_size)), icon, fg);
        focus_ring(ui, &p.response, p.rect, radius);
    }
    if tooltip.is_empty() { p.response } else { p.response.on_hover_text(tooltip) }
}

/// Play and pause: the one round key.
pub fn play_key(ui: &mut Ui, palette: &AlbumPalette, playing: bool, buffering: bool, diameter: f32) -> Response {
    let depth = (diameter * 0.085).clamp(3.0, 5.0);
    let name = if playing { "Pause (Space)" } else { "Play (Space)" };
    let p = pressable(ui, vec2(diameter, diameter + depth), name);
    if ui.is_rect_visible(p.rect) {
        let (face, fg) = Tone::Pop.inks(palette, p.hover_t);
        let r = diameter * 0.5;
        let c = pos2(p.rect.center().x, p.rect.min.y + r);
        let painter = ui.painter();
        painter.add(
            Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(90) }
                .as_shape(Rect::from_center_size(c + vec2(0.0, depth), Vec2::splat(diameter)), CornerRadius::same(r as u8)),
        );
        painter.circle_filled(c + vec2(0.0, depth), r, edge_of(face));
        let c = c + vec2(0.0, p.press_t * (depth - 0.75));
        painter.circle_filled(c, r, face);
        if buffering {
            let ctx = ui.ctx();
            let t = if anim::animations_enabled(ctx) && anim::is_window_focused(ctx) { anim::anim_time(ctx) as f32 } else { 0.0 };
            let arc = (0..=12).map(|i| c + Vec2::angled(t * 5.0 + i as f32 / 12.0 * 1.9) * (r - 4.0)).collect();
            painter.add(Shape::line(arc, Stroke::new(2.5_f32, fg)));
        }
        let icon = if playing { Icon::Pause } else { Icon::Play };
        let nudge = if playing { 0.0 } else { diameter * 0.03 };
        let side = diameter * if buffering { 0.36 } else { 0.48 };
        icons::paint_icon(painter, Rect::from_center_size(c + vec2(nudge, 0.0), Vec2::splat(side)), icon, fg);
        if p.response.has_focus() {
            painter.circle_stroke(c, r + 3.5, Stroke::new(2.0_f32, ink::CREAM));
        }
    }
    p.response.on_hover_text(name)
}

/// The round "play this" sticker that shows up on a cover.
pub fn paint_play_badge(painter: &Painter, palette: &AlbumPalette, center: Pos2, radius: f32, icon: Icon, t: f32) {
    if t <= 0.02 {
        return;
    }
    let a = (t * 255.0) as u8;
    let r = radius * (0.7 + 0.3 * t);
    painter.circle_filled(center + vec2(0.0, 3.0), r, theme::with_alpha(edge_of(palette.pop), a));
    painter.circle_filled(center, r, theme::with_alpha(palette.pop, a));
    let nudge = if icon == Icon::Play { r * 0.07 } else { 0.0 };
    icons::paint_icon(painter, Rect::from_center_size(center + vec2(nudge, 0.0), Vec2::splat(r * 0.95)), icon, theme::with_alpha(INK_DARK, a));
}

/// Tape deck keys: pick one, it stays down. Used for every "one of these" choice. Wraps on narrow windows.
pub fn deck<T: Copy + PartialEq>(ui: &mut Ui, palette: &AlbumPalette, choices: &[(T, Option<Icon>, &str)], current: T, height: f32) -> Option<T> {
    let size = if height > 34.0 { 14.0 } else { 13.0 };
    let pad = if height > 34.0 { 15.0 } else { 11.0 };
    let gap = 3.0;
    let mut picked = None;
    let sized: Vec<_> = choices
        .iter()
        .map(|(value, icon, label)| {
            let galley = ui.painter().layout_no_wrap((*label).to_owned(), bold(size), Color32::WHITE);
            let icon_w = if icon.is_some() { size + 8.0 } else { 0.0 };
            let w = galley.size().x + icon_w + pad * 2.0;
            (*value, *icon, *label, galley, icon_w, w)
        })
        .collect();
    let room = ui.available_width();
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut x = 0.0;
    for (i, item) in sized.iter().enumerate() {
        if x > 0.0 && x + item.5 > room {
            rows.push(Vec::new());
            x = 0.0;
        }
        x += item.5 + gap;
        if let Some(row) = rows.last_mut() {
            row.push(i);
        }
    }
    let row_w = |row: &[usize]| row.iter().map(|&i| sized[i].5).sum::<f32>() + gap * (row.len().max(1) - 1) as f32;
    let total = vec2(rows.iter().map(|r| row_w(r)).fold(0.0, f32::max), rows.len() as f32 * (height + 5.0) - 5.0);
    let (area, _) = ui.allocate_exact_size(total, Sense::hover());
    for (r, row) in rows.iter().enumerate() {
        let mut x = area.min.x;
        for (n, &i) in row.iter().enumerate() {
            let (value, icon, label, galley, icon_w, w) = &sized[i];
            let rect = Rect::from_min_size(pos2(x, area.min.y + r as f32 * (height + 5.0)), vec2(*w, height));
            x += w + gap;
            let on = *value == current;
            let id = ui.id().with(("deck", i, *label));
            let p = press_state(ui, rect, ui.interact(rect, id, Sense::click()), label);
            let on_t = anim::active_t(ui.ctx(), id.with("on"), on);
            let (rest, _) = Tone::Plain.inks(palette, p.hover_t);
            let face = theme::blend_rgb(rest, palette.primary, on_t);
            let fg = theme::lerp_rgba(theme::TEXT_PRIMARY, palette.on_primary, on_t);
            let fg = if p.enabled { fg } else { theme::with_alpha(fg, 120) };
            let round = |end: bool| if end { 9 } else { 3 };
            let (l, e) = (round(n == 0), round(n + 1 == row.len()));
            let top = paint_deck_key(ui.painter(), rect, CornerRadius { nw: l, sw: l, ne: e, se: e }, face, p.press_t.max(on_t * 0.8));
            let mut tx = top.center().x - (galley.size().x + icon_w) * 0.5;
            if let Some(icon) = icon {
                icons::paint_icon(ui.painter(), Rect::from_center_size(pos2(tx + size * 0.5, top.center().y), Vec2::splat(size)), *icon, fg);
                tx += icon_w;
            }
            ui.painter().galley_with_override_text_color(pos2(tx, top.center().y - galley.size().y * 0.5), galley.clone(), fg);
            focus_ring(ui, &p.response, rect, 8.0);
            if p.response.clicked() && !on {
                picked = Some(*value);
            }
        }
    }
    picked
}

fn paint_deck_key(painter: &Painter, rect: Rect, cr: CornerRadius, face: Color32, down: f32) -> Rect {
    painter.rect_filled(Rect::from_min_max(rect.min + vec2(0.0, KEY_DEPTH), rect.max), cr, edge_of(face));
    let top = Rect::from_min_max(rect.min, rect.max - vec2(0.0, KEY_DEPTH)).translate(vec2(0.0, down * (KEY_DEPTH - 0.75)));
    painter.rect_filled(top, cr, face);
    top
}

/// On/off switch with a key for a thumb.
pub fn switch(ui: &mut Ui, palette: &AlbumPalette, on: bool, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(50.0, 28.0), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, on, name));
    let response = if enabled { response.on_hover_cursor(CursorIcon::PointingHand) } else { response };
    if ui.is_rect_visible(rect) {
        let t = anim::toggle_t(ui.ctx(), response.id.with("sw"), on);
        let hover = anim::hover_t(ui.ctx(), response.id.with("sw_h"), enabled && response.hovered());
        let track = theme::blend_rgb(palette.tray, palette.primary, t);
        ui.painter().rect_filled(rect, CornerRadius::same(9), track);
        let w = 24.0;
        let x = rect.min.x + 3.0 + (rect.width() - w - 6.0) * t;
        let thumb = Rect::from_min_size(pos2(x, rect.min.y + 3.0), vec2(w, rect.height() - 5.0));
        let off = theme::blend_rgb(palette.key_hover, Color32::WHITE, hover * 0.12);
        let face = theme::blend_rgb(off, theme::blend_rgb(ink::CREAM, Color32::WHITE, hover * 0.5), t);
        let top = paint_key(ui.painter(), thumb, 7.0, if enabled { face } else { theme::blend_rgb(face, palette.tray, 0.6) }, 2.5, 0.0);
        let mark = theme::lerp_rgba(theme::TEXT_MUTED, theme::INK_DARK, t);
        for dx in [-3.0, 0.0, 3.0] {
            ui.painter().vline(top.center().x + dx, (top.center().y - 4.0)..=(top.center().y + 4.0), Stroke::new(1.0_f32, theme::with_alpha(mark, 110)));
        }
        focus_ring(ui, &response, rect, 9.0);
    }
    response
}

// ============================================================================
// Records and sleeves
// ============================================================================

/// The label in the middle of a record.
#[derive(Clone, Copy)]
pub enum Label {
    Ink(Color32),
    Art(TextureId),
}

/// Paints a record. `turn` is the angle of the label; the light on the vinyl stays where it is.
pub fn paint_record(painter: &Painter, center: Pos2, radius: f32, label: Label, turn: f32) {
    let Some(m) = MATERIALS.get() else { return };
    let rect = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    painter.image(m.vinyl.id(), rect, uv_full(), Color32::WHITE);
    let r = radius * 0.36;
    match label {
        Label::Ink(color) => {
            painter.circle_filled(center, r, color);
            // A printed line and a dot, so the eye can follow the turn.
            let dark = theme::with_alpha(INK_DARK, 120);
            let dir = Vec2::angled(turn);
            painter.circle_filled(center + dir * r * 0.58, r * 0.13, dark);
            painter.line_segment([center - dir * r * 0.36 - dir.rot90() * r * 0.42, center - dir * r * 0.36 + dir.rot90() * r * 0.42], Stroke::new((r * 0.10).max(1.0), dark));
        }
        Label::Art(texture) => {
            let ring: Vec<Pos2> = (0..36).map(|i| center + Vec2::angled(TAU * i as f32 / 36.0) * r).collect();
            painter.add(Shape::mesh(fan(texture, center, &ring, Color32::WHITE, |p| {
                let d = (p - center) / (2.0 * r);
                let (s, c) = (-turn).sin_cos();
                pos2(0.5 + d.x * c - d.y * s, 0.5 + d.x * s + d.y * c)
            })));
            painter.circle_stroke(center, r, Stroke::new(1.4_f32, Color32::from_rgb(22, 20, 23)));
        }
    }
    painter.circle_filled(center, (radius * 0.035).max(1.2), Color32::from_rgb(20, 18, 21));
}

/// Paints a CD with its shiny side up.
pub fn paint_compact_disc(painter: &Painter, center: Pos2, radius: f32) {
    let Some(m) = MATERIALS.get() else { return };
    let rect = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    painter.image(m.disc.id(), rect, uv_full(), Color32::WHITE);
}

/// Angle of a record that turns at 33 rounds per minute. Stands still when nothing plays, when
/// animations are off and in the background.
pub fn record_turn(ctx: &egui::Context, playing: bool) -> f32 {
    if anim::should_animate_playing_visual(ctx, playing, anim::animations_enabled(ctx)) {
        (anim::anim_time(ctx) * f64::from(TAU) * 100.0 / 180.0).rem_euclid(f64::from(TAU)) as f32
    } else {
        0.6
    }
}

/// Shadow of a sleeve that leans on the wall.
pub fn sleeve_shadow(painter: &Painter, rect: Rect, lift_t: f32) {
    let r = CornerRadius::same(SLEEVE_RADIUS);
    painter.add(
        Shadow { offset: [0, (4.0 + lift_t * 5.0) as i8], blur: (10.0 + lift_t * 10.0) as u8, spread: 0, color: Color32::from_black_alpha(105) }
            .as_shape(rect, r),
    );
}

/// Record sleeves are cut square, so covers are almost square too.
pub const SLEEVE_RADIUS: u8 = 4;

/// The edges a printed sleeve has: light along the top, the opening on the right.
pub fn sleeve_edges(painter: &Painter, rect: Rect) {
    painter.hline(rect.min.x + 2.0..=rect.max.x - 2.0, rect.min.y + 0.5, Stroke::new(1.0_f32, Color32::from_white_alpha(46)));
    painter.vline(rect.max.x - 0.5, rect.min.y + 2.0..=rect.max.y - 2.0, Stroke::new(1.0_f32, Color32::from_black_alpha(70)));
}

// ============================================================================
// Stickers and headers
// ============================================================================

/// A small square sticker with a picture: the same one marks a place in the sidebar and on its page.
pub fn paint_icon_sticker(painter: &Painter, rect: Rect, color: Color32, icon: Icon, tilt: f32) {
    let side = rect.width();
    let half = Vec2::splat(side * 0.5);
    if tilt.abs() < 0.002 {
        painter.rect_filled(rect, CornerRadius::same((side * 0.26) as u8), color);
    } else {
        let (s, c) = tilt.sin_cos();
        let base = Rect::from_center_size(Pos2::ZERO, half * 2.0);
        let ring = rounded_outline(base, [side * 0.26; 4])
            .into_iter()
            .map(|p| rect.center() + vec2(p.x * c - p.y * s, p.x * s + p.y * c))
            .collect();
        painter.add(Shape::convex_polygon(ring, color, Stroke::NONE));
    }
    icons::paint_icon(painter, Rect::from_center_size(rect.center(), Vec2::splat(side * 0.56)), icon, INK_DARK);
}

/// A word sticker, put on by hand and so a little crooked. For things worth noticing, not for labels.
pub fn paint_word_sticker(painter: &Painter, center: Pos2, text: &str, color: Color32, size: f32, tilt: f32) {
    let galley = painter.layout_no_wrap(text.to_owned(), bold(size), INK_DARK);
    let (s, c) = tilt.sin_cos();
    let turn = |v: Vec2| center + vec2(v.x * c - v.y * s, v.x * s + v.y * c);
    let half = galley.size() * 0.5 + vec2(size * 0.75, size * 0.34);
    let base = Rect::from_center_size(Pos2::ZERO, half * 2.0);
    let ring = |grow: f32, down: f32| {
        rounded_outline(base.expand(grow), [half.y * 0.55; 4]).into_iter().map(|p| turn(p.to_vec2()) + vec2(0.0, down)).collect::<Vec<_>>()
    };
    painter.add(Shape::convex_polygon(ring(1.0, 2.5), Color32::from_black_alpha(80), Stroke::NONE));
    painter.add(Shape::convex_polygon(ring(0.0, 0.0), color, Stroke::NONE));
    let at = turn(-galley.size() * 0.5);
    painter.add(egui::epaint::TextShape::new(at, galley, INK_DARK).with_angle(tilt));
}

/// Name of a section on a page.
pub fn section(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).size(19.0).bold().color(theme::TEXT_PRIMARY));
}

/// Empty, loading and error pages: a record, what is going on, and what to do about it.
pub fn notice(ui: &mut Ui, palette: &AlbumPalette, (color, icon): (Color32, Icon), title: &str, text: &str) {
    ui.add_space((ui.available_height() * 0.16).clamp(24.0, 110.0));
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(132.0, 104.0), Sense::hover());
        let sleeve = Rect::from_min_size(rect.min + vec2(4.0, 4.0), Vec2::splat(92.0));
        paint_record(ui.painter(), pos2(sleeve.max.x - 12.0, sleeve.center().y), 43.0, Label::Ink(palette.primary), 0.6);
        sleeve_shadow(ui.painter(), sleeve, 0.0);
        ui.painter().rect_filled(sleeve, CornerRadius::same(SLEEVE_RADIUS), color);
        paint_halftone(ui.painter(), sleeve, sleeve.left_bottom(), Vec2::splat(100.0), 8.0, theme::blend_rgb(color, Color32::BLACK, 0.12));
        paint_grain(ui.painter(), sleeve, CornerRadius::same(SLEEVE_RADIUS), 1.0);
        icons::paint_icon(ui.painter(), Rect::from_center_size(sleeve.center(), Vec2::splat(42.0)), icon, theme::INK_DARK);
        sleeve_edges(ui.painter(), sleeve);
        ui.add_space(16.0);
        ui.label(RichText::new(title).size(22.0).display().color(theme::TEXT_PRIMARY));
        ui.add_space(2.0);
        ui.scope(|ui| {
            ui.set_max_width(440.0);
            ui.add(egui::Label::new(RichText::new(text).size(14.5).color(theme::TEXT_SECONDARY)).wrap());
        });
    });
}

/// Loading: a record that turns while we wait.
pub fn loading(ui: &mut Ui, palette: &AlbumPalette, text: &str) {
    ui.add_space((ui.available_height() * 0.18).clamp(24.0, 130.0));
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(84.0), Sense::hover());
        let ctx = ui.ctx();
        let live = anim::is_screenshot_mode(ctx) || (anim::is_window_focused(ctx) && anim::is_window_visible(ctx));
        let turn = if live { (anim::anim_time(ctx) * 3.49).rem_euclid(f64::from(TAU)) as f32 } else { 0.6 };
        paint_record(ui.painter(), rect.center(), 42.0, Label::Ink(palette.pop), turn);
        ui.add_space(12.0);
        ui.label(RichText::new(text).size(14.5).color(theme::TEXT_SECONDARY));
    });
}

/// Text that is cut with an ellipsis instead of running out of `rect`.
pub fn paint_line(ui: &Ui, at: Pos2, anchor: Align2, text: &str, font: FontId, color: Color32, width: f32) -> Rect {
    let galley = layout_rows(ui, text, font, color, width, 1);
    let rect = anchor.anchor_size(at, galley.size());
    ui.painter().galley(rect.min, galley, color);
    rect
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grain_has_no_seam_at_the_tile_edge() {
        let img = grain_image();
        let n = GRAIN_SIDE;
        let value = |x: usize, y: usize| {
            let c = img.pixels[y * n + x];
            if c.r() > 0 { f32::from(c.a()) } else { -f32::from(c.a()) }
        };
        let step = |x0: usize, x1: usize| (0..n).map(|y| (value(x0, y) - value(x1, y)).abs()).sum::<f32>() / n as f32;
        let inside = (10..60).map(|x| step(x, x + 1)).sum::<f32>() / 50.0;
        assert!((step(n - 1, 0) - inside).abs() < inside * 0.35, "seam {} vs inside {inside}", step(n - 1, 0));
    }

    #[test]
    fn grain_does_not_shift_the_brightness_of_a_surface() {
        let img = grain_image();
        let sum: f32 = img.pixels.iter().map(|c| if c.r() > 0 { f32::from(c.a()) } else { 0.0 }).sum();
        let mean = sum / img.pixels.len() as f32;
        assert!(mean < 6.0, "grain must stay a whisper, mean white alpha {mean}");
    }

    #[test]
    fn tab_for_the_menu_leaves_the_shortcuts_alone() {
        let focused_after_tab = |stop: bool| {
            let ctx = egui::Context::default();
            for tab in [false, true, false] {
                let mut input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0))), ..Default::default() };
                if tab {
                    input.events.push(egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
                }
                let _ = ctx.run(input, |ctx| {
                    if tab && stop {
                        stop_focus_step(ctx);
                    }
                    egui::CentralPanel::default().show(ctx, |ui| ui.button("Play"));
                });
            }
            ctx.wants_keyboard_input()
        };
        assert!(focused_after_tab(false), "egui no longer focuses with Tab, the guard can go");
        assert!(!focused_after_tab(true));
    }

    #[test]
    fn halftone_fades_out_and_stays_in_its_block() {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0));
        let key = DotKey { rect, from: rect.right_top(), reach: vec2(260.0, 200.0), cell: 14.0, color: Color32::WHITE };
        let mesh = halftone_mesh(TextureId::default(), &key);
        assert!(mesh.vertices.len() > 200);
        let size_near = |near: bool| {
            mesh.vertices
                .chunks(4)
                .filter(|q| ((q[0].pos + (q[3].pos - q[0].pos) * 0.5).distance(rect.right_top()) < 60.0) == near)
                .map(|q| (q[3].pos.x - q[0].pos.x).abs())
                .fold((0.0f32, 0u32), |(s, n), w| (s + w, n + 1))
        };
        let ((near, n1), (far, n2)) = (size_near(true), size_near(false));
        assert!(near / n1 as f32 > 1.5 * far / n2 as f32);
        assert!(mesh.vertices.iter().all(|v| rect.expand(0.01).contains(v.pos)));
    }
}
