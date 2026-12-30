use egui::load::SizedTexture;
use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Id, Image, Layout, Margin, Order, Pos2, Rect, RichText,
    ScrollArea, Sense, Ui, Vec2, pos2, vec2,
};

use crate::anim;
use crate::app::{DiscoverMode, NavTab, UiAction, UpdateUiStatus, YtMusicApp};
use crate::icons::{self, Icon};
use crate::kit::{self, Label, Tone, Weight};
use crate::media;
use crate::theme::{self, AlbumPalette, ThemeStyle};
use crate::updater;
use crate::views::place;

const EDGE: f32 = 12.0;

/// The menu. The open place is a tab cut out of the panel, so the page seems to grow out of it.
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
    // Short windows and big scales get tighter rows, so every place stays in sight.
    let compact = panel.height() < 560.0;
    let row_h = if compact { 32.0 } else { 40.0 };

    let head = Rect::from_min_size(panel.min + vec2(EDGE, if compact { 10.0 } else { 18.0 }), vec2(panel.width() - EDGE * 2.0, 40.0));
    render_brand(app, ui, palette, head, actions);

    let foot_h_id = ui.id().with("sidebar_foot_h");
    let foot_h = ui.data(|d| d.get_temp::<f32>(foot_h_id)).unwrap_or(96.0);
    let foot_top = panel.max.y - foot_h - 10.0;

    let nav = Rect::from_min_max(pos2(panel.min.x + EDGE, head.max.y + if compact { 8.0 } else { 14.0 }), pos2(panel.max.x, foot_top - 8.0));
    let mut nav_ui = ui.new_child(egui::UiBuilder::new().max_rect(nav).layout(Layout::top_down(Align::LEFT)));
    let gap = if compact { 8.0 } else { 18.0 };
    // Every group has a shape of its own, so the eye finds it without reading: a field to type in, rows
    // for the shop, printed boxes for what is yours, and keys for the song that plays.
    ScrollArea::vertical().id_salt("sidebar_nav_scroll").auto_shrink([false, false]).show(&mut nav_ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        if search_field(ui, palette, app.active_tab == NavTab::Search, if compact { 34.0 } else { 40.0 }) {
            actions.push(UiAction::Navigate(NavTab::Search));
        }
        ui.add_space(if compact { 6.0 } else { 12.0 });

        let discover = app.active_tab == NavTab::Discover;
        let home = discover && app.discover_mode == DiscoverMode::Home;
        if nav_item(ui, palette, place::HOME, "Home", home, row_h) {
            actions.push(UiAction::SwitchDiscover(DiscoverMode::Home));
        }
        if nav_item(ui, palette, place::EXPLORE, "Explore", discover && !home, row_h) {
            actions.push(UiAction::SwitchDiscover(DiscoverMode::Explore));
        }
        ui.add_space(gap);

        group_name(ui, "Your music", compact);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let size = vec2((ui.available_width() - EDGE - 8.0) * 0.5, if compact { 62.0 } else { 92.0 });
            if box_key(ui, size, place::LIKED.0, "Liked songs", app.active_tab == NavTab::LikedSongs, |painter, face, _, _| {
                let side = face.height() * 0.50;
                icons::paint_icon(painter, Rect::from_center_size(face.center() - vec2(0.0, 10.0), Vec2::splat(side)), Icon::HeartFilled, kit::ink::CREAM);
            }) {
                actions.push(UiAction::Navigate(NavTab::LikedSongs));
            }
            if box_key(ui, size, place::PLAYLISTS.0, "Playlists", app.active_tab == NavTab::Playlists, |painter, face, lift_t, turn| {
                let look = media::Cassette {
                    shell: Color32::from_rgb(0x2B, 0x3A, 0x38),
                    paper: kit::ink::CREAM,
                    stripes: [kit::ink::CORAL, kit::ink::BUTTER],
                    mark: None,
                };
                media::paint_cassette(painter, face.center() - vec2(0.0, 10.0), face.height() * 0.80, &look, -0.07 * (1.0 - lift_t), turn);
            }) {
                actions.push(UiAction::Navigate(NavTab::Playlists));
            }
        });
        ui.add_space(gap);

        group_name(ui, "This song", compact);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let size = vec2((ui.available_width() - EDGE - 8.0) * 0.5, if compact { 34.0 } else { 38.0 });
            if song_key(ui, palette, size, place::LYRICS.1, "Lyrics", "The words of the song that plays", app.active_tab == NavTab::Karaoke, 0) {
                actions.push(UiAction::OpenFullKaraoke);
            }
            if song_key(ui, palette, size, place::QUEUE.1, "Up next", "What plays after this song", app.show_queue_drawer, app.snapshot.queue.len()) {
                actions.push(UiAction::ToggleQueueDrawer);
            }
        });
        ui.add_space(8.0);
    });
    if foot_top - 8.0 < nav_ui.min_rect().max.y + 1.0 {
        // Soft end instead of a hard cut where the list goes under the footer.
        let fade = Rect::from_min_max(pos2(panel.min.x, foot_top - 26.0), pos2(panel.max.x, foot_top - 8.0));
        theme::paint_vertical_gradient(ui.painter(), fade, theme::with_alpha(palette.bg_sidebar, 0), palette.bg_sidebar);
    }

    let foot = Rect::from_min_max(pos2(panel.min.x + EDGE, foot_top), pos2(panel.max.x - EDGE, panel.max.y - 10.0));
    let mut foot_ui = ui.new_child(egui::UiBuilder::new().max_rect(foot).layout(Layout::top_down(Align::LEFT)));
    foot_ui.spacing_mut().item_spacing.y = 6.0;
    render_account(app, &mut foot_ui, palette, actions);
    if !app.installed_as_app && !app.demo_mode {
        let label = if app.installing_app { "Installing" } else { "Install on this computer" };
        if kit::small_key(&mut foot_ui, palette, Some(Icon::Download), label, Tone::Plain)
            .on_hover_text("Adds Resona to your applications, with its icon")
            .clicked()
            && !app.installing_app
        {
            actions.push(UiAction::InstallDesktopApp);
        }
    }
    render_footer(app, &mut foot_ui, palette, actions);
    let used = foot_ui.min_rect().height();
    if (used - foot_h).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(foot_h_id, used));
        ui.ctx().request_repaint();
    }
}

fn render_brand(app: &YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, rect: Rect, actions: &mut Vec<UiAction>) {
    let brand = Rect::from_min_max(rect.min, pos2(rect.max.x - 40.0, rect.max.y));
    let resp = ui.interact(brand, ui.id().with("brand"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let hover_t = anim::hover_t(ui.ctx(), resp.id.with("brand_h"), resp.hovered());
    let logo = Rect::from_center_size(pos2(brand.min.x + 18.0, brand.center().y), Vec2::splat(36.0));
    if let Some(tex) = &app.brand_icon_texture {
        Image::from_texture(SizedTexture::new(tex.id(), logo.size())).corner_radius(CornerRadius::same(9)).paint_at(ui, logo);
    } else {
        kit::paint_icon_sticker(ui.painter(), logo, theme::ACCENT, Icon::Play, 0.0);
    }
    let color = theme::lerp_rgba(theme::TEXT_PRIMARY, palette.pop, hover_t);
    ui.painter().text(pos2(logo.max.x + 10.0, brand.center().y), Align2::LEFT_CENTER, "Resona", kit::display(21.0), color);
    if resp.on_hover_text("Go to Home").clicked() {
        actions.push(UiAction::SwitchDiscover(DiscoverMode::Home));
    }
    let hide = Rect::from_center_size(pos2(rect.max.x - 15.0, rect.center().y), Vec2::splat(30.0));
    let mut hide_ui = ui.new_child(egui::UiBuilder::new().max_rect(hide).layout(Layout::left_to_right(Align::Center)));
    if icons::icon_button(&mut hide_ui, Icon::PanelClose, 30.0, 16.0, theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, None, "Hide menu (Tab)").clicked() {
        actions.push(UiAction::ToggleSidebar);
    }
}

/// The tab of the open place: wall colour, open towards the page.
fn paint_open_tab(ui: &Ui, palette: &AlbumPalette, rect: Rect, t: f32) {
    if t <= 0.01 {
        return;
    }
    let cr = CornerRadius { nw: 11, sw: 11, ne: 0, se: 0 };
    ui.painter().rect_filled(rect, cr, theme::with_alpha(palette.bg_canvas, (t * 255.0) as u8));
    kit::paint_grain(ui.painter(), rect, cr, t);
}

/// Name of a group in the menu. Short windows go without.
fn group_name(ui: &mut Ui, name: &str, compact: bool) {
    if !compact {
        ui.label(RichText::new(name).size(12.5).bold().color(theme::TEXT_MUTED));
        ui.add_space(5.0);
    }
}

/// Search looks like what it is: a field.
fn search_field(ui: &mut Ui, palette: &AlbumPalette, active: bool, h: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let p = kit::press_state(ui, rect, response, "Search");
    if ui.is_rect_visible(rect) {
        let active_t = anim::active_t(ui.ctx(), p.response.id.with("nav_a"), active);
        let field = Rect::from_min_max(rect.min, pos2(rect.max.x - EDGE, rect.max.y));
        kit::paint_tray(ui.painter(), field, 11.0, palette);
        if p.hover_t > 0.01 {
            ui.painter().rect_filled(field, CornerRadius::same(11), theme::with_alpha(palette.bg_hover, (p.hover_t * (1.0 - active_t) * 200.0) as u8));
        }
        paint_open_tab(ui, palette, rect, active_t);
        let lens = Rect::from_center_size(pos2(field.min.x + 21.0, field.center().y), Vec2::splat(17.0));
        icons::paint_icon(ui.painter(), lens, Icon::Search, theme::lerp_rgba(theme::TEXT_SECONDARY, place::SEARCH.0, active_t.max(p.hover_t)));
        let ink = theme::lerp_rgba(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, active_t.max(p.hover_t));
        let font = if active { kit::bold(14.5) } else { egui::FontId::proportional(14.5) };
        kit::paint_line(ui, pos2(lens.max.x + 11.0, field.center().y), Align2::LEFT_CENTER, "Search", font, ink, 100.0);
        kit::focus_ring(ui, &p.response, field, 11.0);
    }
    p.response.on_hover_text("Search (Ctrl+F)").clicked()
}

fn nav_item(ui: &mut Ui, palette: &AlbumPalette, (color, icon): (Color32, Icon), label: &str, active: bool, h: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let p = kit::press_state(ui, rect, response, label);
    if ui.is_rect_visible(rect) {
        let active_t = anim::active_t(ui.ctx(), p.response.id.with("nav_a"), active);
        paint_open_tab(ui, palette, rect, active_t);
        if p.hover_t > 0.01 && active_t < 0.99 {
            let patch = Rect::from_min_max(rect.min, pos2(rect.max.x - EDGE, rect.max.y));
            ui.painter().rect_filled(patch, CornerRadius::same(9), theme::with_alpha(palette.bg_hover, (p.hover_t * (1.0 - active_t) * 255.0) as u8));
        }
        let side = (h - 12.0).clamp(21.0, 28.0);
        let nudge = p.press_t * 1.5;
        let sticker = Rect::from_center_size(pos2(rect.min.x + 8.0 + side * 0.5, rect.center().y + nudge), Vec2::splat(side));
        kit::paint_icon_sticker(ui.painter(), sticker, color, icon, -0.10 * p.hover_t.max(active_t));

        let x = sticker.max.x + 12.0;
        let ink = theme::lerp_rgba(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, active_t.max(p.hover_t));
        kit::paint_line(ui, pos2(x, rect.center().y + nudge), Align2::LEFT_CENTER, label, kit::bold(15.5), ink, rect.max.x - x - 14.0);
        kit::focus_ring(ui, &p.response, rect.shrink(2.0), 9.0);
    }
    p.response.clicked()
}

/// A printed box you can press: a picture with its name under it. `paint` gets the face, how far the
/// pointer is over it (`0.0..=1.0`) and the angle of the reels.
fn box_key(ui: &mut Ui, size: Vec2, color: Color32, label: &str, open: bool, paint: impl FnOnce(&egui::Painter, Rect, f32, f32)) -> bool {
    let p = kit::pressable(ui, size, label);
    if ui.is_rect_visible(p.rect) {
        let open_t = anim::active_t(ui.ctx(), p.response.id.with("open"), open);
        let turn = media::reels(ui.ctx(), p.response.id.with("reels"), p.response.hovered());
        let color = theme::blend_rgb(color, Color32::WHITE, p.hover_t * 0.14);
        let top = kit::paint_key(ui.painter(), p.rect, 11.0, color, 4.0, p.press_t.max(open_t * 0.7));
        kit::paint_halftone(ui.painter(), top.shrink(2.0), top.left_bottom(), top.size() * 1.05, 7.0, theme::blend_rgb(color, Color32::BLACK, 0.12));
        kit::paint_grain(ui.painter(), top, CornerRadius::same(11), 1.0);
        paint(ui.painter(), top, p.hover_t, turn);
        kit::paint_line(ui, pos2(top.center().x, top.max.y - 13.0), Align2::CENTER_CENTER, label, kit::bold(13.5), theme::INK_DARK, top.width() - 8.0);
        if open_t > 0.01 {
            let ring = egui::Stroke::new(2.5_f32, theme::with_alpha(kit::ink::CREAM, (open_t * 255.0) as u8));
            ui.painter().rect_stroke(Rect::from_min_max(top.min, p.rect.max).expand(1.0), CornerRadius::same(12), ring, egui::StrokeKind::Outside);
        }
        kit::focus_ring(ui, &p.response, p.rect, 11.0);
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
            let badge = Rect::from_center_size(pos2(top.max.x - 7.0, top.min.y + 1.0), vec2((galley.size().x + 9.0).max(17.0), 17.0));
            ui.painter().rect_filled(badge, CornerRadius::same(8), kit::ink::CREAM);
            ui.painter().galley(badge.center() - galley.size() * 0.5, galley, theme::INK_DARK);
        }
        kit::focus_ring(ui, &p.response, p.rect, 9.0);
    }
    p.response.on_hover_text(tip).clicked()
}

fn render_account(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let Some(account) = app.account.clone() else {
        if !app.session_loading && kit::key(ui, palette, Some(Icon::SignIn), "Sign in with Google", Tone::Accent)
            .on_hover_text("Brings your liked songs and playlists")
            .clicked()
        {
            actions.push(UiAction::OpenAuthModal);
        }
        return;
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    let avatar = Rect::from_center_size(pos2(rect.min.x + 18.0, rect.center().y), Vec2::splat(34.0));
    if let Some(url) = account.avatar_url.as_deref() {
        app.art_cache.paint_thumbnail(ui, avatar, Some(url), CornerRadius::same(17), &account.name);
    } else {
        icons::paint_artist_placeholder(ui.painter(), avatar, &account.name);
    }
    let x = avatar.max.x + 10.0;
    let room = rect.max.x - x - 34.0;
    let name_y = if account.handle.is_some() { rect.center().y - 8.5 } else { rect.center().y };
    kit::paint_line(ui, pos2(x, name_y), Align2::LEFT_CENTER, &account.name, kit::bold(13.5), theme::TEXT_PRIMARY, room);
    if let Some(handle) = &account.handle {
        kit::paint_line(ui, pos2(x, rect.center().y + 8.5), Align2::LEFT_CENTER, handle, egui::FontId::proportional(12.0), theme::TEXT_MUTED, room);
    }
    let out = Rect::from_center_size(pos2(rect.max.x - 15.0, rect.center().y), Vec2::splat(30.0));
    let mut out_ui = ui.new_child(egui::UiBuilder::new().max_rect(out).layout(Layout::left_to_right(Align::Center)));
    if icons::icon_button(&mut out_ui, Icon::SignOut, 30.0, 14.0, theme::TEXT_MUTED, theme::TEXT_PRIMARY, None, "Sign out").clicked() {
        actions.push(UiAction::SignOut);
    }
}

/// Last row: settings, wall colour, updates.
fn render_footer(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    match app.update_status.clone() {
        UpdateUiStatus::Available(release) => {
            if kit::small_key(ui, palette, Some(Icon::Download), &format!("Update to {}", release.version), Tone::Accent)
                .on_hover_text("Downloads, checks and installs the new version, then restarts Resona")
                .clicked()
            {
                actions.push(UiAction::InstallAvailableUpdate);
            }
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

    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    let mut row_ui = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)));
    let ui = &mut row_ui;
    ui.spacing_mut().item_spacing.x = 6.0;
    let on = app.active_tab == NavTab::Settings;
    let p = kit::pressable(ui, vec2(row.width() - 78.0, 38.0), "Settings");
    let face = theme::blend_rgb(theme::blend_rgb(palette.key, palette.key_hover, p.hover_t), palette.primary, if on { 1.0 } else { 0.0 });
    let fg = if on { palette.on_primary } else { theme::TEXT_PRIMARY };
    let top = kit::paint_key(ui.painter(), p.rect, 9.0, face, kit::KEY_DEPTH, p.press_t.max(if on { 0.8 } else { 0.0 }));
    icons::paint_icon(ui.painter(), Rect::from_center_size(pos2(top.min.x + 21.0, top.center().y), Vec2::splat(17.0)), Icon::Settings, fg);
    ui.painter().text(pos2(top.min.x + 38.0, top.center().y), Align2::LEFT_CENTER, "Settings", kit::bold(14.0), fg);
    kit::focus_ring(ui, &p.response, p.rect, 9.0);
    if p.response.on_hover_text("Settings (Ctrl+,)").clicked() {
        actions.push(UiAction::Navigate(NavTab::Settings));
    }

    let roller = kit::icon_key(ui, palette, Icon::Roller, 38.0, 18.0, app.show_style_picker, "Paint the room");
    app.style_button_rect = Some(roller.rect);
    if roller.clicked() {
        actions.push(UiAction::ToggleStylePicker);
    }

    let (icon, tip) = match app.update_status {
        UpdateUiStatus::UpToDate => (Icon::Check, format!("Resona {} is the newest version", updater::CURRENT_VERSION)),
        _ => (Icon::Refresh, format!("Resona {}. Check for updates", updater::CURRENT_VERSION)),
    };
    if icons::icon_button(ui, icon, 30.0, 14.0, theme::TEXT_MUTED, theme::TEXT_PRIMARY, None, &tip).clicked() {
        actions.push(UiAction::CheckForUpdates);
    }
}

/// Wall colours beside the roller key.
pub fn render_style_picker_popover(app: &YtMusicApp, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    let screen = ctx.content_rect();
    let anchor = app.style_button_rect.unwrap_or(Rect::from_min_size(pos2(screen.min.x + 160.0, screen.max.y - app.player_bar_height() - 60.0), Vec2::splat(38.0)));

    let area = egui::Area::new(Id::new("theme_style_picker_popover"))
        .pivot(Align2::LEFT_BOTTOM)
        .fixed_pos(pos2(anchor.min.x, anchor.min.y - 10.0))
        .order(Order::Foreground)
        .fade_in(false)
        .show(ctx, |ui| {
            kit::raised_frame(ui, &palette, 14.0, Margin::same(16), |ui| {
                ui.set_width(332.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Paint the room").size(18.0).display().color(theme::TEXT_PRIMARY));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::icon_button(ui, Icon::Close, 28.0, 12.0, theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, None, "Close (Esc)").clicked() {
                            actions.push(UiAction::CloseStylePicker);
                        }
                    });
                });
                ui.add_space(8.0);
                if let Some(style) = style_grid(ui, &palette, app.theme_style, 5) {
                    actions.push(UiAction::SetThemeStyle(style));
                }
            });
        });

    let clicked_outside = ctx.input(|i| {
        i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !area.response.rect.contains(p) && !anchor.contains(p))
    });
    if clicked_outside {
        actions.push(UiAction::CloseStylePicker);
    }
}

/// All wall colours as records in their rooms. Also used in Settings.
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
