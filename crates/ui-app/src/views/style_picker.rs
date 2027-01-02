//! The styles to choose from: a picture for each of them. In the settings, and over the full view.

use egui::epaint::{Mesh, Vertex};
use egui::{
    Align, Align2, Area, Color32, CornerRadius, FontId, Id, Layout, Margin, Order, Rect, RichText, Sense, Shape, TextureHandle, TextureId,
    TextureOptions, Ui, Vec2, pos2, vec2,
};

use crate::anim;
use crate::app::{UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::kit::{self, Label, Tone, Weight};
use crate::progress_bar::{ProgressBarStyle, ProgressGenre};
use crate::style_files::{self, Status};
use crate::theme::{self, AlbumPalette};
use crate::views::settings;

/// A moment of every story, in the order of [`ProgressGenre::BARS`].
const PICTURES: [&[u8]; ProgressGenre::BARS.len()] = [
    include_bytes!("../../../../assets/previews/paper.webp"),
    include_bytes!("../../../../assets/previews/neon.webp"),
    include_bytes!("../../../../assets/previews/stars.webp"),
    include_bytes!("../../../../assets/previews/pixel.webp"),
    include_bytes!("../../../../assets/previews/goth.webp"),
];
/// Height of a picture for every point of its width.
const FLAT: f32 = 9.0 / 16.0;
const FRAME: f32 = 5.0;
const NAME_H: f32 = 30.0;
const GAP: f32 = 10.0;

fn pictures(ctx: &egui::Context) -> Vec<TextureHandle> {
    let id = Id::new("style_pictures");
    if let Some(known) = ctx.data(|d| d.get_temp::<Vec<TextureHandle>>(id)) {
        return known;
    }
    let load = |(i, file): (usize, &&[u8])| {
        let picture = image::load_from_memory(file).map(image::DynamicImage::into_rgba8).unwrap_or_default();
        let size = [picture.width() as usize, picture.height() as usize];
        let pixels = egui::ColorImage::from_rgba_unmultiplied(size, picture.as_raw());
        ctx.load_texture(format!("style_{i}"), pixels, TextureOptions::LINEAR)
    };
    let all: Vec<_> = PICTURES.iter().enumerate().map(load).collect();
    ctx.data_mut(|d| d.insert_temp(id, all.clone()));
    all
}

fn name(style: Option<ProgressBarStyle>) -> &'static str {
    match style {
        None => "Plain",
        Some(ProgressBarStyle::Auto) => "Fits the song",
        Some(ProgressBarStyle::Fixed(genre)) => genre.short_label(),
    }
}

/// What the chosen style does, in a sentence or two.
fn note(app: &YtMusicApp) -> String {
    let style = app.settings.chosen_style();
    let plain = "Full view shows the cover with its record, and the progress bar is a plain slider.";
    match style {
        None => plain.to_owned(),
        Some(ProgressBarStyle::Fixed(genre)) => format!("{} Every play tells another tale, whatever song it is.", genre.story()),
        Some(ProgressBarStyle::Auto) => {
            let rule = "Paper for rock and metal, Neon for synthwave, Stars for film music, Pixel for chiptunes, Goth for goth and darkwave. Other songs stay plain.";
            match app.snapshot.current_track {
                Some(_) => format!("{rule} This song: {}.", app.active_progress_genre().short_label()),
                None => rule.to_owned(),
            }
        }
    }
}

/// All styles as pictures, what the chosen one does, and where it goes.
pub fn choices(app: &YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, columns: usize, actions: &mut Vec<UiAction>) {
    let (now, on_bar) = (app.settings.chosen_style(), app.settings.style_on_bar);
    let all = [None, Some(ProgressBarStyle::Auto)].into_iter().chain(ProgressGenre::BARS.map(|g| Some(ProgressBarStyle::Fixed(g))));
    let w = ((ui.available_width() - GAP * (columns - 1) as f32) / columns as f32).floor();
    let picture_h = ((w - FRAME * 2.0) * FLAT).round();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(GAP);
        for style in all {
            // On two rows the one that stands for all of them takes the place that would stay empty.
            let wide = columns == 4 && style == Some(ProgressBarStyle::Auto);
            let size = vec2(if wide { w * 2.0 + GAP } else { w }, picture_h);
            if tile(ui, palette, style, style == now, on_bar, size) {
                actions.push(UiAction::SetStyle(style));
            }
        }
    });
    ui.add_space(8.0);
    ui.scope(|ui| {
        ui.set_max_width(ui.available_width().min(620.0));
        ui.add(egui::Label::new(RichText::new(note(app)).size(13.5).color(theme::TEXT_SECONDARY)).wrap());
    });
    if let Some(style) = now {
        let genre = match style {
            ProgressBarStyle::Auto => app.active_progress_genre(),
            ProgressBarStyle::Fixed(genre) => genre,
        };
        arrival(ui, palette, genre, on_bar, actions);
    }
}

/// The switch for the progress bar; the plain look has nothing to switch.
pub fn bar_switch(app: &YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    if !app.settings.style_enabled {
        return;
    }
    let on = app.settings.style_on_bar;
    let note = "The slider at the bottom of the app becomes a small piece of the story. Off: only full view has the style.";
    if settings::toggle_row(ui, palette, "On the progress bar too", note, on) {
        actions.push(UiAction::SetStyleOnBar(!on));
    }
}

/// How far the download is, if there is one.
fn arrival(ui: &mut Ui, palette: &AlbumPalette, genre: ProgressGenre, on_bar: bool, actions: &mut Vec<UiAction>) {
    match style_files::status(genre, true, on_bar) {
        Status::Coming(t) => {
            ui.add_space(8.0);
            ui.label(RichText::new(format!("{} is on its way from GitHub, {:.0}%", genre.short_label(), t * 100.0)).size(13.0).color(theme::TEXT_PRIMARY));
            ui.add_space(4.0);
            let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width().min(300.0), 7.0), Sense::hover());
            kit::paint_tray(ui.painter(), bar, 4.0, palette);
            let done = Rect::from_min_size(bar.min, vec2((bar.width() * t.clamp(0.0, 1.0)).max(7.0), bar.height()));
            ui.painter().rect_filled(done, CornerRadius::same(4), palette.primary);
        }
        Status::Failed(why) => {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} did not arrive. {why}.", genre.short_label())).size(13.0).color(theme::TEXT_PRIMARY));
                if kit::small_key(ui, palette, Some(Icon::Refresh), "Try again", Tone::Plain).clicked() {
                    actions.push(UiAction::FetchStyle(genre));
                }
            });
        }
        Status::Here | Status::Missing(_) => {}
    }
}

fn tile(ui: &mut Ui, palette: &AlbumPalette, style: Option<ProgressBarStyle>, on: bool, on_bar: bool, size: Vec2) -> bool {
    let picture = vec2(size.x - FRAME * 2.0, size.y);
    let p = kit::pressable(ui, vec2(size.x, picture.y + FRAME + NAME_H + kit::KEY_DEPTH), name(style));
    let genre = match style {
        Some(ProgressBarStyle::Fixed(genre)) => Some(genre),
        _ => None,
    };
    let status = genre.map_or(Status::Here, |g| style_files::status(g, true, on_bar));
    if ui.is_rect_visible(p.rect) {
        let on_t = anim::active_t(ui.ctx(), p.response.id.with("on"), on);
        let face = theme::blend_rgb(theme::blend_rgb(palette.key, palette.key_hover, p.hover_t), palette.primary, on_t);
        let fg = theme::lerp_rgba(theme::TEXT_PRIMARY, palette.on_primary, on_t);
        let top = kit::paint_key(ui.painter(), p.rect, 10.0, face, kit::KEY_DEPTH, p.press_t.max(on_t * 0.8));
        let spot = Rect::from_min_size(top.min + Vec2::splat(FRAME), picture);
        let all = pictures(ui.ctx());
        match style {
            None => paint_plain(ui, spot, palette),
            Some(ProgressBarStyle::Auto) => paint_slices(ui, spot, &all),
            Some(ProgressBarStyle::Fixed(genre)) => {
                // Dimmed as long as it is not on this computer.
                let light = if status == Status::Here { Color32::WHITE } else { Color32::from_gray(120 + (60.0 * p.hover_t) as u8) };
                if let Some(t) = genre.bar().and_then(|i| all.get(i)) {
                    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                    ui.painter().add(egui::epaint::RectShape::filled(spot, CornerRadius::same(6), light).with_texture(t.id(), whole));
                }
                if let Status::Coming(t) = status {
                    let line = Rect::from_min_size(pos2(spot.min.x + 7.0, spot.max.y - 12.0), vec2(spot.width() - 14.0, 5.0));
                    ui.painter().rect_filled(line, CornerRadius::same(3), Color32::from_black_alpha(150));
                    ui.painter().rect_filled(Rect::from_min_size(line.min, vec2((line.width() * t).max(5.0), 5.0)), CornerRadius::same(3), palette.pop);
                }
            }
        }
        let y = (spot.max.y + top.max.y) * 0.5;
        let title = ui.painter().layout_no_wrap(name(style).to_owned(), kit::bold(14.0), fg);
        let room = spot.width() - 14.0 - title.size().x;
        let side = match &status {
            Status::Missing(bytes) => Some(style_files::megabytes(*bytes)),
            Status::Coming(t) => Some(format!("{:.0}%", t * 100.0)),
            Status::Failed(_) => Some("Missing".to_owned()),
            Status::Here => None,
        };
        if let Some(text) = side {
            let arrow = if matches!(status, Status::Missing(_)) { 17.0 } else { 0.0 };
            let words = ui.painter().layout_no_wrap(text, FontId::proportional(12.5), theme::with_alpha(fg, 190));
            let wide = words.size().x + arrow;
            // The name comes first. What does not fit next to it goes into the corner of the picture.
            let (end, colour) = if wide <= room {
                (pos2(spot.max.x - 4.0, y), theme::with_alpha(fg, 190))
            } else {
                let label = Rect::from_min_max(pos2(spot.max.x - wide - 15.0, spot.min.y + 5.0), pos2(spot.max.x - 5.0, spot.min.y + 24.0));
                ui.painter().rect_filled(label, CornerRadius::same(5), Color32::from_black_alpha(190));
                (label.right_center() - vec2(5.0, 0.0), kit::ink::CREAM)
            };
            ui.painter().galley_with_override_text_color(pos2(end.x - words.size().x, end.y - words.size().y * 0.5), words, colour);
            if arrow > 0.0 {
                icons::paint_icon(ui.painter(), Rect::from_center_size(pos2(end.x - wide + 6.0, end.y), Vec2::splat(12.0)), Icon::Download, colour);
            }
        } else if on && room >= 13.0 {
            icons::paint_icon(ui.painter(), Rect::from_center_size(pos2(spot.max.x - 10.0, y), Vec2::splat(13.0)), Icon::Check, fg);
        }
        let x = spot.min.x + 4.0;
        kit::paint_line(ui, pos2(x, y), Align2::LEFT_CENTER, name(style), kit::bold(14.0), fg, spot.max.x - x);
        kit::focus_ring(ui, &p.response, p.rect, 10.0);
    }
    let tip = match (&style, &status) {
        (_, Status::Failed(why)) => format!("Could not be downloaded. {why}"),
        (_, Status::Missing(bytes)) => format!("Downloads {} from GitHub, once", style_files::megabytes(*bytes)),
        (None, _) => "The cover and a plain slider".to_owned(),
        (Some(ProgressBarStyle::Auto), _) => "Every song gets the style of its music".to_owned(),
        (Some(ProgressBarStyle::Fixed(genre)), _) => genre.story().to_owned(),
    };
    let clicked = p.response.on_hover_text(tip).clicked();
    clicked && (!on || status != Status::Here)
}

/// The cover with its record and the plain slider.
fn paint_plain(ui: &Ui, rect: Rect, palette: &AlbumPalette) {
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect_filled(rect, CornerRadius::same(6), palette.bg_canvas);
    kit::paint_grain(&painter, rect, CornerRadius::same(6), 0.8);
    let side = rect.height() * 0.50;
    let cover = Rect::from_center_size(rect.center() - vec2(side * 0.17, rect.height() * 0.09), Vec2::splat(side));
    kit::paint_record(&painter, pos2(cover.max.x - side * 0.14, cover.center().y), side * 0.48, Label::Ink(palette.pop), 0.6);
    painter.rect_filled(cover, CornerRadius::same(3), palette.primary);
    kit::paint_halftone(&painter, cover, cover.left_bottom(), vec2(side * 0.9, side * 0.9), side / 11.0, theme::with_alpha(Color32::BLACK, 90));
    let line = Rect::from_center_size(pos2(rect.center().x, rect.max.y - rect.height() * 0.15), vec2(rect.width() * 0.62, 4.0));
    painter.rect_filled(line, CornerRadius::same(2), palette.tray);
    let done = Rect::from_min_max(line.min, pos2(line.min.x + line.width() * 0.45, line.max.y));
    painter.rect_filled(done, CornerRadius::same(2), palette.primary);
    painter.circle_filled(pos2(done.max.x, line.center().y), 4.0, kit::ink::CREAM);
}

/// A slice of every picture, cut at a slant.
fn paint_slices(ui: &Ui, rect: Rect, all: &[TextureHandle]) {
    let n = all.len() as f32;
    let (wide, lean) = (rect.width() / n, rect.height() * 0.22);
    for (i, texture) in all.iter().enumerate() {
        let (x0, x1) = (rect.min.x + wide * i as f32, rect.min.x + wide * (i + 1) as f32);
        // The outer edges stay upright.
        let (l, r) = (if i == 0 { 0.0 } else { lean * 0.5 }, if i + 1 == all.len() { 0.0 } else { lean * 0.5 });
        let corners = [pos2(x0 + l, rect.min.y), pos2(x1 + r, rect.min.y), pos2(x1 - r, rect.max.y), pos2(x0 - l, rect.max.y)];
        ui.painter().add(slice(texture.id(), corners, rect, (x0 + x1) * 0.5));
        if i > 0 {
            ui.painter().line_segment([corners[0], corners[3]], egui::Stroke::new(1.5_f32, Color32::from_black_alpha(170)));
        }
    }
}

/// Shows the middle of a picture between four corners, as high as the tile.
fn slice(texture: TextureId, corners: [egui::Pos2; 4], tile: Rect, middle: f32) -> Shape {
    let mut mesh = Mesh::with_texture(texture);
    for c in corners {
        let uv = pos2(0.5 + (c.x - middle) * FLAT / tile.height(), (c.y - tile.min.y) / tile.height());
        mesh.vertices.push(Vertex { pos: c, uv, color: Color32::WHITE });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    Shape::mesh(mesh)
}

/// The key in the corner of the full view, and all styles below it once it is pressed. `right` is where
/// the key ends, `shown_t` how visible it is. Returns the room it takes.
pub fn corner(app: &YtMusicApp, ctx: &egui::Context, palette: &AlbumPalette, right: f32, shown_t: f32, actions: &mut Vec<UiAction>) -> Rect {
    let (screen, open) = (ctx.content_rect(), app.show_style_picker);
    if shown_t <= 0.01 && !open {
        return Rect::NOTHING;
    }
    let area = Area::new(Id::new("style_key")).pivot(Align2::RIGHT_TOP).fixed_pos(pos2(right, screen.min.y + 15.5)).order(Order::Foreground).fade_in(false).show(ctx, |ui| {
        ui.multiply_opacity(if open { 1.0 } else { shown_t });
        let tone = if open { Tone::Accent } else { Tone::Plain };
        let tip = if open { String::new() } else { format!("{}. Change what you see here and on the progress bar (S)", name(app.settings.chosen_style())) };
        let key = kit::key(ui, palette, Some(Icon::Roller), "Style", tone);
        if (if tip.is_empty() { key } else { key.on_hover_text(tip) }).clicked() {
            actions.push(UiAction::ToggleStylePicker);
        }
    });
    // The full view is as large as the window and comes to the front with every click on it.
    ctx.move_to_top(area.response.layer_id);
    let key = area.response.rect;
    if !open {
        return key;
    }
    let width = 640.0_f32.min(screen.width() - 32.0);
    let sheet = Area::new(Id::new("style_sheet"))
        .pivot(Align2::RIGHT_TOP)
        .fixed_pos(pos2(screen.max.x - 16.0, key.max.y + 10.0))
        .order(Order::Foreground)
        .fade_in(false)
        .show(ctx, |ui| {
            kit::raised_frame(ui, palette, 14.0, Margin::same(16), |ui| {
                ui.set_width(width - 32.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Style").size(21.0).display().color(theme::TEXT_PRIMARY));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::icon_button(ui, Icon::Close, 28.0, 12.0, theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, None, "Close (Esc)").clicked() {
                            actions.push(UiAction::ToggleStylePicker);
                        }
                    });
                });
                ui.label(RichText::new("What full view shows, and what the progress bar looks like.").size(13.5).color(theme::TEXT_SECONDARY));
                ui.add_space(10.0);
                // Everything else in this sheet, and the slim bar below it, which stays in sight.
                let room = (screen.max.y - 92.0 - key.max.y - 210.0).max(120.0);
                egui::ScrollArea::vertical().id_salt("style_sheet_scroll").max_height(room).auto_shrink([false, true]).show(ui, |ui| {
                    choices(app, ui, palette, 4, actions);
                });
                ui.add_space(4.0);
                // Its text lines up with the text above.
                let row = ui.available_rect_before_wrap().expand2(vec2(14.0, 0.0));
                let mut row_ui = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(Layout::top_down(Align::LEFT)));
                bar_switch(app, &mut row_ui, palette, actions);
                let used = row_ui.min_rect().height();
                ui.allocate_space(vec2(1.0, used));
            });
        });
    ctx.move_to_top(sheet.response.layer_id);
    let all = key.union(sheet.response.rect);
    let outside = ctx.input(|i| i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|p| !key.contains(p) && !sheet.response.rect.contains(p)));
    if outside {
        actions.push(UiAction::ToggleStylePicker);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_has_a_picture() {
        for (file, genre) in PICTURES.iter().zip(ProgressGenre::BARS) {
            let p = image::load_from_memory(file).expect("a picture");
            assert!((p.height() as f32 / p.width() as f32 - FLAT).abs() < 0.01, "{genre:?}");
            assert!(p.width() >= 320 && file.len() < 40_000, "{genre:?} {} {}", p.width(), file.len());
        }
    }
}
