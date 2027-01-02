use std::f32::consts::TAU;

use egui::load::SizedTexture;
use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Id, Image, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Ui, Vec2, pos2, vec2,
};

use crate::anim;
use crate::app::{DiscoverMode, NavTab, UiAction, UpdateUiStatus, YtMusicApp};
use crate::icons::{self, Icon};
use crate::kit::{self, Label};
use crate::theme::{self, AlbumPalette, AppSettings, Power, ThemeStyle};
use crate::updater::{self, UpdateSize};
use crate::views::settings::turned;
use crate::views::{boxes, place};

const EDGE: f32 = 12.0;

/// The menu. The open place is a tab in its own colour that reaches over to the page.
/// `open_t` (`0.0..=1.0`) slides the panel in and out.
pub fn render(app: &mut YtMusicApp, ctx: &egui::Context, open_t: f32, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    let t = open_t.clamp(0.0, 1.0);
    let full_w = theme::SIDEBAR_WIDTH;
    let cur_w = (full_w * t).max(1.0);

    egui::SidePanel::left("sidebar_rail")
        .exact_width(cur_w)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new())
        .show(ctx, |ui| {
            let clip = ui.max_rect();
            ui.set_clip_rect(clip);
            ui.multiply_opacity(t);
            // Full width while sliding, so nothing wraps on the way.
            let panel = Rect::from_min_size(pos2(clip.max.x - full_w, clip.min.y), vec2(full_w, clip.height()));
            ui.painter().rect_filled(panel, CornerRadius::ZERO, palette.bg_sidebar);
            kit::paint_grain(ui.painter(), panel, CornerRadius::ZERO, 0.9);

            let mut panel_ui = ui.new_child(egui::UiBuilder::new().max_rect(panel).layout(Layout::top_down(Align::LEFT)));
            panel_ui.set_clip_rect(clip);
            panel_ui.set_min_size(panel.size());
            render_contents(app, &mut panel_ui, &palette, actions);
        });
}

fn render_contents(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let panel = ui.max_rect();
    let foot_h_id = ui.id().with("sidebar_foot_h");
    let foot_h = ui.data(|d| d.get_temp::<f32>(foot_h_id)).unwrap_or(102.0);
    // What is left between the logo and the footer. A lot of it goes into the gaps first. With little, for
    // example under a large update key, every place is still in sight.
    let airy = ((panel.height() - foot_h - 362.0) / 150.0).clamp(0.0, 1.0);
    let room = |low: f32, tall: f32| (low + (tall - low) * airy).round();

    let head = Rect::from_min_size(panel.min + vec2(EDGE, room(12.0, 18.0)), vec2(panel.width() - EDGE * 2.0, 40.0));
    render_brand(app, ui, palette, head, actions);

    let foot_top = panel.max.y - foot_h - 12.0;

    let nav = Rect::from_min_max(pos2(panel.min.x + EDGE, head.max.y + room(12.0, 20.0)), pos2(panel.max.x, foot_top - 8.0));
    let mut nav_ui = ui.new_child(egui::UiBuilder::new().max_rect(nav).layout(Layout::top_down(Align::LEFT)));
    // Every group has a shape of its own, so the eye finds it without reading: a field to type in, rows
    // for the shop, printed boxes for what is yours, and keys for the song that plays.
    ScrollArea::vertical().id_salt("sidebar_nav_scroll").auto_shrink([false, false]).show(&mut nav_ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        if search_field(ui, palette, app.active_tab == NavTab::Search, room(36.0, 42.0)) {
            actions.push(UiAction::Navigate(NavTab::Search));
        }
        ui.add_space(room(14.0, 22.0));

        let discover = app.active_tab == NavTab::Discover;
        let home = discover && app.discover_mode == DiscoverMode::Home;
        if nav_item(ui, palette, place::HOME, "Home", home, room(40.0, 48.0)) {
            actions.push(UiAction::SwitchDiscover(DiscoverMode::Home));
        }
        ui.add_space(4.0);
        if nav_item(ui, palette, place::EXPLORE, "Explore", discover && !home, room(40.0, 48.0)) {
            actions.push(UiAction::SwitchDiscover(DiscoverMode::Explore));
        }
        ui.add_space(room(18.0, 30.0));

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let size = vec2((ui.available_width() - EDGE - 10.0) * 0.5, room(66.0, 96.0));
            if boxes::show(app, ui, size, boxes::Kind::Liked, app.active_tab == NavTab::LikedSongs) {
                actions.push(UiAction::Navigate(NavTab::LikedSongs));
            }
            if boxes::show(app, ui, size, boxes::Kind::Playlists, app.active_tab == NavTab::Playlists) {
                actions.push(UiAction::Navigate(NavTab::Playlists));
            }
        });
        ui.add_space(room(18.0, 26.0));

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let size = vec2((ui.available_width() - EDGE - 10.0) * 0.5, room(34.0, 38.0));
            if song_key(ui, palette, size, place::LYRICS.1, "Lyrics", "The words of the song that plays", app.active_tab == NavTab::Karaoke, 0) {
                actions.push(UiAction::OpenFullKaraoke);
            }
            if song_key(ui, palette, size, place::QUEUE.1, "Up next", "What plays after this song", app.show_queue_drawer, app.snapshot.queue.len()) {
                actions.push(UiAction::ToggleQueueDrawer);
            }
        });
        ui.add_space(6.0);
    });
    if foot_top - 8.0 < nav_ui.min_rect().max.y + 1.0 {
        // Soft end instead of a hard cut where the list goes under the footer.
        let fade = Rect::from_min_max(pos2(panel.min.x, foot_top - 26.0), pos2(panel.max.x, foot_top - 8.0));
        theme::paint_vertical_gradient(ui.painter(), fade, theme::with_alpha(palette.bg_sidebar, 0), palette.bg_sidebar);
    }

    let foot = Rect::from_min_max(pos2(panel.min.x + EDGE, foot_top), pos2(panel.max.x - EDGE, panel.max.y - 12.0));
    let mut foot_ui = ui.new_child(egui::UiBuilder::new().max_rect(foot).layout(Layout::top_down(Align::LEFT)));
    foot_ui.spacing_mut().item_spacing.y = 6.0;
    render_footer(app, &mut foot_ui, palette, actions);
    let used = foot_ui.min_rect().height();
    if (used - foot_h).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(foot_h_id, used));
        ui.ctx().request_repaint();
    }
}

/// The logo is a key with a record on it. Pressed, it brings you Home, loads new music, and its record
/// gets a push that lasts at least until the music is there.
fn render_brand(app: &YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, rect: Rect, actions: &mut Vec<UiAction>) {
    let brand = Rect::from_min_max(rect.min, pos2(rect.max.x - 40.0, rect.max.y));
    let response = ui.interact(brand, ui.id().with("brand"), Sense::click());
    let p = kit::press_state(ui, brand, response, "Resona");
    let (turn, since) = flick(ui.ctx(), p.response.id.with("flick"), p.response.clicked(), app.home_loading);

    let side = 36.0 * (1.0 + 0.06 * p.hover_t - 0.09 * p.press_t);
    let logo = Rect::from_center_size(pos2(brand.min.x + 18.0, brand.center().y + p.press_t * 1.5), Vec2::splat(side));
    if let Some(tex) = theme::logo(ui.ctx(), "menu", 36.0) {
        Image::from_texture(SizedTexture::new(tex.id(), logo.size())).paint_at(ui, logo);
        if turn != 0.0 {
            paint_turned_record(ui.painter(), tex.id(), logo, turn);
        }
    } else {
        kit::paint_icon_sticker(ui.painter(), logo, theme::ACCENT, Icon::Play, turn);
    }

    let color = theme::lerp_rgba(theme::TEXT_PRIMARY, palette.pop, p.hover_t);
    let at = pos2(brand.min.x + 46.0, brand.center().y + p.press_t * 1.5);
    paint_hopping(ui.painter(), at, "Resona", kit::display(21.0), color, since);
    kit::focus_ring(ui, &p.response, brand, 9.0);
    if p.response.on_hover_text("Home, with new music").clicked() {
        actions.push(UiAction::FreshHome);
    }

    let hide = Rect::from_center_size(pos2(rect.max.x - 15.0, rect.center().y), Vec2::splat(30.0));
    let mut hide_ui = ui.new_child(egui::UiBuilder::new().max_rect(hide).layout(Layout::left_to_right(Align::Center)));
    if icons::icon_button(&mut hide_ui, Icon::PanelClose, 30.0, 16.0, theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, None, "Hide menu (Tab)").clicked() {
        actions.push(UiAction::ToggleSidebar);
    }
}

/// Angle of a record that gets a push with the finger, and the seconds since then. It always comes to
/// rest upright. A push is something you asked for, so it also turns while the interface rests; the
/// turning while something loads does not.
fn flick(ctx: &egui::Context, id: Id, pushed: bool, loading: bool) -> (f32, f32) {
    #[derive(Clone, Copy)]
    struct Flick {
        /// Way that is left.
        left: f32,
        time: f64,
        since: f32,
    }
    const LONG_AGO: f32 = 99.0;
    let rest = (0.0, LONG_AGO);
    if anim::is_screenshot_mode(ctx) || !anim::is_window_visible(ctx) {
        return rest;
    }
    let loading = loading && anim::animations_enabled(ctx) && anim::is_window_focused(ctx);
    let known = ctx.data(|d| d.get_temp::<Flick>(id));
    if known.is_none() && !pushed && !loading {
        return rest;
    }
    let now = ctx.input(|i| i.time);
    let mut f = known.unwrap_or(Flick { left: 0.0, time: now, since: LONG_AGO });
    let dt = (now - f.time).clamp(0.0, 0.05) as f32;
    f.time = now;
    f.since += dt;
    if pushed {
        f.left = (f.left + 2.0 * TAU).min(4.0 * TAU);
        f.since = 0.0;
    }
    if loading && f.left < TAU {
        f.left += TAU;
    }
    f.left = (f.left - (f.left * 3.2 + 0.5).min(12.0) * dt).max(0.0);
    if f.left == 0.0 && f.since > HOP_ALL {
        ctx.data_mut(|d| d.remove::<Flick>(id));
        return rest;
    }
    ctx.data_mut(|d| d.insert_temp(id, f));
    ctx.request_repaint();
    (-f.left.rem_euclid(TAU), f.since)
}

/// The record of the app icon once more, turned. Middle and size are those in `resona.svg`.
fn paint_turned_record(painter: &egui::Painter, icon: egui::TextureId, logo: Rect, turn: f32) {
    const MIDDLE: Vec2 = vec2(0.5, 236.0 / 512.0);
    const RADIUS: f32 = 185.0 / 512.0;
    const CORNERS: u32 = 40;
    let mut disc = egui::Mesh::with_texture(icon);
    let mut corner = |way: Vec2, from: Vec2| {
        let uv = (MIDDLE + from * RADIUS).to_pos2();
        disc.vertices.push(egui::epaint::Vertex { pos: logo.min + (MIDDLE + way * RADIUS) * logo.size(), uv, color: Color32::WHITE });
    };
    corner(Vec2::ZERO, Vec2::ZERO);
    for i in 0..CORNERS {
        let a = TAU * i as f32 / CORNERS as f32;
        corner(Vec2::angled(a), Vec2::angled(a - turn));
    }
    for i in 0..CORNERS {
        disc.add_triangle(0, 1 + i, 1 + (i + 1) % CORNERS);
    }
    painter.add(egui::Shape::mesh(disc));
}

/// Seconds one letter is in the air, how much later the next one jumps, and all of them together.
const HOP: f32 = 0.30;
const HOP_NEXT: f32 = 0.045;
const HOP_ALL: f32 = 0.60;

/// A word whose letters jump one after the other, `since` seconds after somebody pressed it.
fn paint_hopping(painter: &egui::Painter, at: Pos2, word: &str, font: egui::FontId, color: Color32, since: f32) {
    if since >= HOP_ALL {
        painter.text(at, Align2::LEFT_CENTER, word, font, color);
        return;
    }
    for (n, (i, letter)) in word.char_indices().enumerate() {
        let before = painter.layout_no_wrap(word[..i].to_owned(), font.clone(), color).size().x;
        let k = ((since - n as f32 * HOP_NEXT) / HOP).clamp(0.0, 1.0);
        let up = (k * std::f32::consts::PI).sin() * 6.0;
        painter.text(at + vec2(before, -up), Align2::LEFT_CENTER, letter, font.clone(), color);
    }
}

/// Shows the open place: its colour floods out of the sticker, up to the page on the right.
fn paint_open_tab(ui: &Ui, rect: Rect, sticker: Rect, color: Color32, t: f32) {
    if t <= 0.01 {
        return;
    }
    let tab = Rect::from_min_max(sticker.min.lerp(rect.min, t), sticker.max.lerp(rect.max, t));
    let end = (11.0 * (1.0 - t)) as u8;
    let cr = CornerRadius { nw: 11, sw: 11, ne: end, se: end };
    ui.painter().rect_filled(tab, cr, color);
    kit::paint_grain(ui.painter(), tab, cr, 1.0);
}

/// Seconds the colour needs to get there.
const FLOOD_SECS: f32 = 0.24;

/// Search looks like what it is: a field.
fn search_field(ui: &mut Ui, palette: &AlbumPalette, active: bool, h: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let p = kit::press_state(ui, rect, response, "Search");
    if ui.is_rect_visible(rect) {
        let active_t = anim::active_t_with_duration(ui.ctx(), p.response.id.with("nav_a"), active, FLOOD_SECS);
        let field = Rect::from_min_max(rect.min, pos2(rect.max.x - EDGE, rect.max.y));
        kit::paint_tray(ui.painter(), field, 11.0, palette);
        if p.hover_t > 0.01 {
            ui.painter().rect_filled(field, CornerRadius::same(11), theme::with_alpha(palette.bg_hover, (p.hover_t * (1.0 - active_t) * 200.0) as u8));
        }
        let lens = Rect::from_center_size(pos2(field.min.x + 21.0, field.center().y), Vec2::splat(17.0));
        paint_open_tab(ui, rect, lens.expand(6.0), place::SEARCH.0, active_t);
        let rest = theme::lerp_rgba(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, p.hover_t);
        let ink = theme::lerp_rgba(rest, theme::INK_DARK, active_t);
        icons::paint_icon(ui.painter(), lens, Icon::Search, ink);
        let font = if active { kit::bold(14.5) } else { egui::FontId::proportional(14.5) };
        kit::paint_line(ui, pos2(lens.max.x + 11.0, field.center().y), Align2::LEFT_CENTER, "Search", font, ink, 100.0);
        kit::focus_ring(ui, &p.response, field, 11.0);
    }
    p.response.on_hover_text("Search (Ctrl+F)").clicked()
}

/// A way into the shop. The one you are in is a tab in its own colour, and the page on the right wears
/// the same sticker.
fn nav_item(ui: &mut Ui, palette: &AlbumPalette, (color, icon): (Color32, Icon), label: &str, active: bool, h: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let p = kit::press_state(ui, rect, response, label);
    if ui.is_rect_visible(rect) {
        let active_t = anim::active_t_with_duration(ui.ctx(), p.response.id.with("nav_a"), active, FLOOD_SECS);
        if p.hover_t > 0.01 && active_t < 0.99 {
            let patch = Rect::from_min_max(rect.min, pos2(rect.max.x - EDGE, rect.max.y));
            ui.painter().rect_filled(patch, CornerRadius::same(11), theme::with_alpha(palette.bg_hover, (p.hover_t * (1.0 - active_t) * 255.0) as u8));
        }
        let side = (h - 14.0).clamp(21.0, 34.0);
        let nudge = p.press_t * 1.5;
        let sticker = Rect::from_center_size(pos2(rect.min.x + 7.0 + side * 0.5, rect.center().y + nudge), Vec2::splat(side));
        paint_open_tab(ui, rect, sticker, color, active_t);
        kit::paint_icon_sticker(ui.painter(), sticker, theme::blend_rgb(color, kit::ink::CREAM, active_t), icon, -0.10 * p.hover_t.max(active_t));

        let x = sticker.max.x + 12.0;
        let rest = theme::lerp_rgba(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, p.hover_t);
        let ink = theme::lerp_rgba(rest, theme::INK_DARK, active_t);
        kit::paint_line(ui, pos2(x, rect.center().y + nudge), Align2::LEFT_CENTER, label, kit::bold((h * 0.36).clamp(15.0, 17.0)), ink, rect.max.x - x - 14.0);
        kit::focus_ring(ui, &p.response, rect.shrink(2.0), 9.0);
    }
    p.response.clicked()
}

/// A key for the song that plays. `count` above zero shows as a small badge.
#[allow(clippy::too_many_arguments)]
fn song_key(ui: &mut Ui, palette: &AlbumPalette, size: Vec2, icon: Icon, label: &str, tip: &str, on: bool, count: usize) -> bool {
    let p = kit::pressable(ui, size, label);
    if ui.is_rect_visible(p.rect) {
        let on_t = anim::active_t(ui.ctx(), p.response.id.with("on"), on);
        let face = theme::blend_rgb(theme::blend_rgb(palette.key, palette.key_hover, p.hover_t), palette.primary, on_t);
        let fg = theme::lerp_rgba(theme::TEXT_PRIMARY, palette.on_primary, on_t);
        let top = kit::paint_key(ui.painter(), p.rect, 9.0, face, kit::KEY_DEPTH, p.press_t.max(on_t * 0.8));
        icons::paint_icon(ui.painter(), Rect::from_center_size(pos2(top.min.x + 18.0, top.center().y), Vec2::splat(16.0)), icon, fg);
        kit::paint_line(ui, pos2(top.min.x + 32.0, top.center().y), Align2::LEFT_CENTER, label, kit::bold(13.5), fg, top.width() - 36.0);
        if count > 0 {
            let text = if count > 99 { "99+".to_owned() } else { count.to_string() };
            let galley = ui.painter().layout_no_wrap(text, kit::bold(11.0), theme::INK_DARK);
            let size = vec2((galley.size().x + 9.0).max(17.0), 17.0);
            let badge = Rect::from_min_size(pos2(top.max.x + 4.0 - size.x, top.min.y - 8.0), size);
            ui.painter().rect_filled(badge, CornerRadius::same(8), kit::ink::CREAM);
            ui.painter().galley(badge.center() - galley.size() * 0.5, galley, theme::INK_DARK);
        }
        kit::focus_ring(ui, &p.response, p.rect, 9.0);
    }
    p.response.on_hover_text(tip).clicked()
}

/// The end of the menu: updates, how much show there is, settings.
fn render_footer(app: &YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    match app.update_status.clone() {
        UpdateUiStatus::Available(release) => {
            // Room for the ring that runs around the key.
            ui.add_space(3.0);
            if update_key(ui, palette, &release.version) {
                actions.push(UiAction::InstallAvailableUpdate);
            }
            ui.add_space(3.0);
        }
        UpdateUiStatus::Downloading { version, progress, stage } => {
            ui.label(RichText::new(format!("Updating to {version}: {stage}")).size(12.5).color(theme::TEXT_SECONDARY));
            let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
            kit::paint_tray(ui.painter(), bar, 4.0, palette);
            let done = Rect::from_min_size(bar.min, vec2((bar.width() * progress.clamp(0.0, 1.0)).max(7.0), bar.height()));
            ui.painter().rect_filled(done, CornerRadius::same(4), palette.primary);
        }
        UpdateUiStatus::Applying => {
            ui.label(RichText::new("Restarting Resona").size(12.5).color(theme::TEXT_SECONDARY));
        }
        UpdateUiStatus::Idle | UpdateUiStatus::UpToDate | UpdateUiStatus::Checking => {}
    }

    if let Some(power) = power_fader(ui, palette, &app.settings) {
        actions.push(UiAction::SetPower(power));
    }
    ui.add_space(6.0);

    let on = app.active_tab == NavTab::Settings;
    let p = kit::pressable(ui, vec2(ui.available_width(), 38.0), "Settings");
    let face = theme::blend_rgb(theme::blend_rgb(palette.key, palette.key_hover, p.hover_t), palette.primary, if on { 1.0 } else { 0.0 });
    let fg = if on { palette.on_primary } else { theme::TEXT_PRIMARY };
    let top = kit::paint_key(ui.painter(), p.rect, 9.0, face, kit::KEY_DEPTH, p.press_t.max(if on { 0.8 } else { 0.0 }));
    icons::paint_icon(ui.painter(), Rect::from_center_size(pos2(top.min.x + 21.0, top.center().y), Vec2::splat(17.0)), Icon::Settings, fg);
    ui.painter().text(pos2(top.min.x + 38.0, top.center().y), Align2::LEFT_CENTER, "Settings", kit::bold(14.0), fg);
    kit::focus_ring(ui, &p.response, p.rect, 9.0);
    if p.response.on_hover_text("Settings, and your account (Ctrl+,)").clicked() {
        actions.push(UiAction::Navigate(NavTab::Settings));
    }
}

/// How much show there is, as on a mixing desk: a groove that grows from nearly nothing to a lot, and a
/// cap that stops at three marks. Push it, or press a name.
fn power_fader(ui: &mut Ui, palette: &AlbumPalette, settings: &AppSettings) -> Option<Power> {
    let current = Power::of(settings);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::click_and_drag());
    let value = current.map_or("Your own mix", Power::display_name);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, format!("Effects: {value}")));
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let (from, to, y) = (rect.min.x + 9.0, rect.max.x - 9.0, rect.min.y + 15.0);
    let held = response.interact_pointer_pos().filter(|_| response.dragged() || response.clicked());
    let held = held.map(|p| ((p.x - from) / (to - from)).clamp(0.0, 1.0));
    let mut picked = held.map(|t| Power::ALL[(t * 2.0).round() as usize]);
    if held.is_none() && response.clicked() {
        // With the keyboard it goes on to the next mark.
        picked = Some(current.map_or(Power::Balanced, |p| Power::ALL[(p as usize + 1) % Power::ALL.len()]));
    }

    if ui.is_rect_visible(rect) {
        // Under the finger it goes everywhere, and then it glides to the nearest mark.
        let glide = response.id.with("at");
        let t = match held.filter(|_| response.dragged()) {
            Some(t) => ui.ctx().animate_value_with_time(glide, t, 0.0),
            None => turned(ui.ctx(), glide, picked.map_or(Power::place(settings), |p| p as usize as f32 * 0.5)),
        };
        let hover_t = anim::hover_t(ui.ctx(), response.id.with("h"), response.hovered() || response.dragged());
        let painter = ui.painter();
        let half = |t: f32| 1.6 + 6.9 * t;
        let wedge = |to_t: f32, color: Color32| {
            let x = from + (to - from) * to_t;
            let edge = vec![pos2(from, y - half(0.0)), pos2(x, y - half(to_t)), pos2(x, y + half(to_t)), pos2(from, y + half(0.0))];
            painter.circle_filled(pos2(from, y), half(0.0), color);
            painter.circle_filled(pos2(x, y), half(to_t), color);
            painter.add(egui::Shape::convex_polygon(edge, color, egui::Stroke::NONE));
        };
        wedge(1.0, palette.tray);
        wedge(t.max(0.02), theme::blend_rgb(palette.primary, Color32::WHITE, hover_t * 0.14));
        for (i, p) in Power::ALL.iter().enumerate() {
            let x = from + (to - from) * i as f32 * 0.5;
            let on = current == Some(*p);
            if (t - i as f32 * 0.5).abs() > 0.06 {
                painter.circle_filled(pos2(x, y), 1.7, if t > i as f32 * 0.5 { palette.on_primary } else { theme::TEXT_MUTED });
            }
            let (at, side) = match i {
                0 => (rect.min.x, Align2::LEFT_BOTTOM),
                1 => (rect.center().x, Align2::CENTER_BOTTOM),
                _ => (rect.max.x, Align2::RIGHT_BOTTOM),
            };
            painter.text(pos2(at, rect.max.y), side, p.display_name(), kit::bold(12.5), if on { theme::TEXT_PRIMARY } else { theme::TEXT_MUTED });
        }
        let cap = Rect::from_center_size(pos2(from + (to - from) * t, y + 0.5), vec2(15.0, 26.0) + Vec2::splat(hover_t * 2.0));
        let top = kit::paint_key(painter, cap, 5.0, kit::ink::CREAM, 2.5, 0.0);
        painter.vline(top.center().x, top.shrink(6.0).y_range(), egui::Stroke::new(1.6_f32, theme::with_alpha(theme::INK_DARK, 110)));
        kit::focus_ring(ui, &response, rect, 9.0);
    }
    if !response.dragged() {
        response.on_hover_ui(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(RichText::new("How much Resona shows").font(kit::bold(13.5)).color(theme::TEXT_PRIMARY));
            for p in Power::ALL {
                ui.label(RichText::new(format!("{}: {}", p.display_name(), p.in_short())).size(13.0));
            }
            if current.is_none() {
                ui.label(RichText::new("Right now it is your own mix from the settings").size(13.0));
            }
        });
    }
    picked.filter(|&p| Some(p) != current)
}

/// The key that brings an update. A patch gets a small one, new functions a larger one and a new
/// generation a whole poster. All of them blink, so nobody overlooks them.
fn update_key(ui: &mut Ui, palette: &AlbumPalette, version: &str) -> bool {
    let size = UpdateSize::between(updater::CURRENT_VERSION, version);
    let (h, flashes, every) = match size {
        UpdateSize::Patch => (33.0, 2, 30.0),
        UpdateSize::Minor => (52.0, 3, 14.0),
        UpdateSize::Major => (96.0, 3, 7.0),
    };
    let label = format!("Update to {version}");
    let p = kit::pressable(ui, vec2(ui.available_width(), h), &label);
    let flash = anim::attention(ui.ctx(), Id::new(("update_flash", version)), flashes, every);
    if ui.is_rect_visible(p.rect) {
        let painter = ui.painter();
        let radius = if size == UpdateSize::Major { 13.0 } else { 9.0 };
        let face = theme::blend_rgb(palette.primary, Color32::WHITE, 0.12 * p.hover_t + 0.30 * flash);
        // A ring that runs away from the key.
        let ring = egui::Stroke::new(1.0 + 2.0 * flash, theme::with_alpha(kit::ink::CREAM, (flash * 235.0) as u8));
        painter.with_clip_rect(p.rect.expand(EDGE)).rect_stroke(p.rect.expand(1.0 + 3.0 * flash), CornerRadius::same(radius as u8 + 3), ring, egui::StrokeKind::Outside);
        let depth = if size == UpdateSize::Major { 5.0 } else { kit::KEY_DEPTH };
        let top = kit::paint_key(painter, p.rect, radius, face, depth, p.press_t);
        let fg = palette.on_primary;
        let faint = theme::blend_rgb(fg, face, 0.22);
        match size {
            UpdateSize::Patch => {
                let galley = painter.layout_no_wrap(label.clone(), kit::bold(13.5), fg);
                let x = top.center().x - (galley.size().x + 22.0) * 0.5;
                icons::paint_icon(painter, Rect::from_center_size(pos2(x + 7.0, top.center().y), Vec2::splat(14.0)), Icon::Download, fg);
                painter.galley(pos2(x + 22.0, top.center().y - galley.size().y * 0.5), galley, fg);
            }
            UpdateSize::Minor => {
                icons::paint_icon(painter, Rect::from_center_size(pos2(top.min.x + 23.0, top.center().y), Vec2::splat(20.0)), Icon::Download, fg);
                let x = top.min.x + 44.0;
                kit::paint_line(ui, pos2(x, top.center().y - 8.5), Align2::LEFT_CENTER, &label, kit::bold(15.0), fg, top.max.x - x - 6.0);
                kit::paint_line(ui, pos2(x, top.center().y + 9.5), Align2::LEFT_CENTER, "There is something new in it", egui::FontId::proportional(12.0), faint, top.max.x - x - 6.0);
            }
            UpdateSize::Major => {
                kit::paint_halftone(painter, top.shrink(2.0), top.right_bottom(), top.size() * 1.1, 8.0, theme::blend_rgb(face, Color32::BLACK, 0.14));
                kit::paint_grain(painter, top, CornerRadius::same(radius as u8), 1.0);
                let x = top.min.x + 14.0;
                let room = top.width() - 28.0;
                kit::paint_line(ui, pos2(x, top.min.y + 22.0), Align2::LEFT_CENTER, &format!("Resona {version}"), kit::display(20.0), fg, room);
                kit::paint_line(ui, pos2(x, top.min.y + 44.0), Align2::LEFT_CENTER, "A whole new record is out", egui::FontId::proportional(13.0), faint, room);
                icons::paint_icon(painter, Rect::from_center_size(pos2(x + 8.0, top.max.y - 20.0), Vec2::splat(15.0)), Icon::Download, fg);
                kit::paint_line(ui, pos2(x + 23.0, top.max.y - 20.0), Align2::LEFT_CENTER, "Update now", kit::bold(14.5), fg, room - 23.0);
            }
        }
        kit::focus_ring(ui, &p.response, p.rect, radius);
    }
    p.response.on_hover_text("Downloads, checks and installs the new version, then restarts Resona").clicked()
}

/// All wall colours as records in their rooms, for Settings.
pub(crate) fn style_grid(ui: &mut Ui, live: &AlbumPalette, current: ThemeStyle, columns: usize) -> Option<ThemeStyle> {
    let mut picked = None;
    let gap = 8.0;
    let w = ((ui.available_width() - gap * (columns - 1) as f32) / columns as f32).floor();
    let tile = w.min(76.0);
    ui.spacing_mut().item_spacing = vec2(gap, 8.0);
    for row in ThemeStyle::ALL.chunks(columns) {
        ui.horizontal(|ui| {
            for &style in row {
                let (rect, response) = ui.allocate_exact_size(vec2(w, tile + 20.0), Sense::click());
                let p = kit::press_state(ui, rect, response, style.display_name());
                if ui.is_rect_visible(rect) {
                    let on = style == current;
                    let swatch = Rect::from_min_size(rect.min, vec2(w, tile)).translate(vec2(0.0, -2.0 * p.hover_t + 2.0 * p.press_t));
                    paint_theme_swatch(ui.painter(), swatch, style, live, p.hover_t);
                    if on {
                        ui.painter().rect_stroke(swatch.expand(1.0), CornerRadius::same(9), egui::Stroke::new(2.5_f32, kit::ink::CREAM), egui::StrokeKind::Outside);
                    }
                    let name = if style == ThemeStyle::AutoAlbum { "Cover" } else { style.display_name() };
                    let ink = if on { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY };
                    kit::paint_line(ui, pos2(rect.center().x, rect.max.y - 7.0), Align2::CENTER_CENTER, name, if on { kit::bold(11.5) } else { egui::FontId::proportional(11.5) }, ink, w + 6.0);
                    kit::focus_ring(ui, &p.response, swatch, 8.0);
                }
                let tip = if style == ThemeStyle::AutoAlbum { "The walls take the colour of the cover that is playing" } else { style.display_name() };
                if p.response.on_hover_text(tip).clicked() && style != current {
                    picked = Some(style);
                }
            }
        });
    }
    picked
}

/// A corner of the room in that colour, with a record on the wall.
pub(crate) fn paint_theme_swatch(painter: &egui::Painter, rect: Rect, style: ThemeStyle, live: &AlbumPalette, hover_t: f32) {
    let room = style.preset_palette().unwrap_or(*live);
    let cr = CornerRadius::same(8);
    if style == ThemeStyle::AutoAlbum {
        // Four walls at once: this one changes.
        let rooms = [ThemeStyle::RoseQuartz, ThemeStyle::WarmAmber, ThemeStyle::TealWave, ThemeStyle::VioletSynth];
        let c = rect.center();
        let quarters = [
            (Rect::from_min_max(rect.min, c), CornerRadius { nw: 8, ne: 0, sw: 0, se: 0 }),
            (Rect::from_min_max(pos2(c.x, rect.min.y), pos2(rect.max.x, c.y)), CornerRadius { nw: 0, ne: 8, sw: 0, se: 0 }),
            (Rect::from_min_max(pos2(rect.min.x, c.y), pos2(c.x, rect.max.y)), CornerRadius { nw: 0, ne: 0, sw: 8, se: 0 }),
            (Rect::from_min_max(c, rect.max), CornerRadius { nw: 0, ne: 0, sw: 0, se: 8 }),
        ];
        for (style, (part, cr)) in rooms.iter().zip(quarters) {
            painter.rect_filled(part, cr, style.preset_palette().unwrap_or(*live).poster);
        }
    } else {
        painter.rect_filled(rect, cr, if room.bg_canvas == Color32::BLACK { Color32::BLACK } else { room.poster });
    }
    kit::paint_grain(painter, rect, cr, 1.0);
    let r = rect.height().min(rect.width()) * (0.33 + 0.03 * hover_t);
    let c: Pos2 = rect.center();
    kit::paint_record(painter, c, r, Label::Ink(room.primary), 0.6 + hover_t * 2.2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pushed_record_turns_and_comes_to_rest_upright_also_when_the_interface_rests() {
        for animations in [true, false] {
            let ctx = egui::Context::default();
            let frame = |i: u32, loading: bool| {
                let mut out = (0.0, 0.0);
                let _ = ctx.run(egui::RawInput { time: Some(f64::from(i) / 60.0), focused: true, ..Default::default() }, |ctx| {
                    anim::sync_frame_state(ctx, animations, false, true);
                    out = flick(ctx, Id::new("logo"), i == 10, loading);
                });
                out.0
            };
            assert_eq!(frame(5, false), 0.0);
            let way: Vec<f32> = (10..200).map(|i| frame(i, false)).collect();
            assert!(way[..60].iter().any(|a| a.abs() > 1.0), "{animations}: it must turn");
            assert_eq!(way.last(), Some(&0.0), "{animations}: it must stop");
            // Only an interface that moves shows that something loads.
            let turns = (200..400).filter(|&i| frame(i, true) != 0.0).count();
            assert_eq!(turns > 150, animations);
        }
    }

    #[test]
    fn the_fader_can_be_dragged_clicked_and_stepped() {
        let ctx = egui::Context::default();
        theme::configure_context(&ctx);
        let mut settings = AppSettings::default();
        Power::Saver.apply(&mut settings);
        let mut time = 0.0;
        let mut frame = |events: Vec<egui::Event>, focus: bool| {
            time += 1.0 / 60.0;
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(212.0, 300.0));
            let _ = ctx.run(egui::RawInput { time: Some(time), screen_rect: Some(screen), focused: true, events, ..Default::default() }, |ctx| {
                egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
                    if focus {
                        ui.memory_mut(|m| m.move_focus(egui::FocusDirection::Next));
                    }
                    if let Some(p) = power_fader(ui, &AlbumPalette::default(), &settings) {
                        p.apply(&mut settings);
                    }
                });
            });
            Power::of(&settings)
        };
        let to = |x: f32| egui::Event::PointerMoved(pos2(x, 15.0));
        let button = |x: f32, pressed: bool| egui::Event::PointerButton { pos: pos2(x, 15.0), button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        assert_eq!(frame(vec![to(12.0)], false), Some(Power::Saver));
        // From the left end to the middle and on to the right end, without letting go.
        frame(vec![button(12.0, true)], false);
        for x in [40.0, 70.0, 100.0] {
            frame(vec![to(x)], false);
        }
        assert_eq!(frame(vec![to(106.0)], false), Some(Power::Balanced));
        assert_eq!(frame(vec![to(400.0)], false), Some(Power::Beautiful), "it holds on outside of the groove");
        frame(vec![button(400.0, false)], false);
        assert_eq!(frame(vec![], false), Some(Power::Beautiful), "it stays where it was let go");
        // A click on a name.
        frame(vec![to(14.0)], false);
        frame(vec![button(14.0, true)], false);
        assert_eq!(frame(vec![button(14.0, false)], false), Some(Power::Saver));
        // And from the keyboard.
        frame(vec![], true);
        frame(vec![], false);
        let enter = egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
        assert_eq!(frame(vec![enter], false), Some(Power::Balanced));
    }
}
