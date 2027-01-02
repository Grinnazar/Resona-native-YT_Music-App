pub mod artist;
pub mod artwork_overlay;
pub mod auth_modal;
pub mod bar_gallery;
mod boxes;
pub mod explore;
pub mod home;
pub mod liked;
pub mod lyrics;
pub mod output_picker;
pub mod player_bar;
pub mod playlists;
pub mod queue;
pub mod search;
pub mod settings;
pub mod sidebar;
pub mod style_picker;
pub mod welcome;

use egui::{
    Align, Color32, CornerRadius, CursorIcon, FontId, Frame, Layout, Margin, Rect, RichText,
    Sense, Stroke, Ui, Vec2, pos2, vec2,
};
use ytm_core::{ArtistRef, ArtistSummary, LikeStatus, PlaybackStatus, PlaylistSummary, Track};

use crate::anim;
use crate::app::{NavTab, UiAction, UpdateUiStatus, YtMusicApp};
use crate::icons::{self, Icon};
use crate::kit::{self, Label, Tone, Weight, ink};
use crate::media;
use crate::theme::{self, AlbumPalette};

/// Space between the edge of a page and its content.
pub const PAGE_MARGIN: Margin = Margin { left: 30, right: 22, top: 20, bottom: 0 };

/// Kept free on the right of a page for the scrollbar.
pub const SCROLLBAR_ROOM: f32 = 8.0;

/// Back and forward keys, with a "show menu" key in front while the sidebar is hidden.
pub fn render_nav_history_buttons(app: &YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    ui.spacing_mut().item_spacing.x = 5.0;
    if app.settings.sidebar_collapsed {
        let menu = kit::icon_key(ui, &palette, Icon::PanelOpen, 34.0, 16.0, false, "Show menu (Tab)");
        if let UpdateUiStatus::Available(release) = &app.update_status {
            // The key that brings the update is behind this one.
            let flash = anim::attention(ui.ctx(), egui::Id::new(("update_dot", &release.version)), 2, 30.0);
            let at = menu.rect.right_top() + vec2(-3.0, 3.0);
            ui.painter().circle_filled(at, 6.0 + 2.5 * flash, theme::blend_rgb(palette.primary, kit::ink::CREAM, 0.4 * flash));
        }
        if menu.clicked() {
            actions.push(UiAction::ToggleSidebar);
        }
    }
    ui.add_enabled_ui(app.can_go_back(), |ui| {
        if kit::icon_key(ui, &palette, Icon::Back, 34.0, 15.0, false, "Back (Alt+Left)").clicked() {
            actions.push(UiAction::NavBack);
        }
    });
    ui.add_enabled_ui(app.can_go_forward(), |ui| {
        if kit::icon_key(ui, &palette, Icon::Forward, 34.0, 15.0, false, "Forward (Alt+Right)").clicked() {
            actions.push(UiAction::NavForward);
        }
    });
}

/// Top of every page: where you came from, the sticker of this place, its name, and page actions.
pub fn page_header(
    app: &YtMusicApp,
    ui: &mut Ui,
    actions: &mut Vec<UiAction>,
    (color, icon): (Color32, Icon),
    title: &str,
    trailing: impl FnOnce(&mut Ui, &mut Vec<UiAction>),
) {
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 46.0), Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_height(46.0);
        render_nav_history_buttons(app, ui, actions);
        ui.add_space(11.0);
        let (sticker, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
        kit::paint_icon_sticker(ui.painter(), sticker, color, icon, -0.09);
        ui.add_space(8.0);
        let title_w = (ui.available_width() - 40.0).max(80.0);
        let galley = kit::layout_rows(ui, title, kit::display(28.0), theme::TEXT_PRIMARY, title_w, 1);
        let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
        ui.painter().galley(rect.min, galley, theme::TEXT_PRIMARY);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            trailing(ui, actions);
        });
    });
    ui.add_space(14.0);
}

/// Renders a comma-separated line of clickable artist links with pointer cursor and accent underline on hover.
/// Returns `true` if any artist link was clicked (so parent row/card handlers can skip Play).
pub fn clickable_artists_line(
    ui: &mut Ui,
    palette: &AlbumPalette,
    artists: &[ArtistRef],
    font_size: f32,
    base_color: Color32,
    actions: &mut Vec<UiAction>,
) -> bool {
    if artists.is_empty() {
        ui.add(
            egui::Label::new(
                RichText::new("Unknown artist")
                    .size(font_size)
                    .color(base_color),
            )
            .truncate(),
        );
        return false;
    }

    let mut clicked_any = false;
    let max_w = ui.available_width().max(24.0);
    let font_id = FontId::proportional(font_size);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mut remaining_w = max_w;

        for (idx, artist) in artists.iter().enumerate() {
            if remaining_w <= 12.0 {
                break;
            }
            if idx > 0 {
                let sep_galley =
                    ui.painter()
                        .layout_no_wrap(", ".to_owned(), font_id.clone(), base_color);
                let sep_w = sep_galley.size().x;
                if remaining_w <= sep_w + 14.0 {
                    break;
                }
                let (sep_rect, _) = ui.allocate_exact_size(sep_galley.size(), Sense::hover());
                ui.painter().galley(sep_rect.min, sep_galley, base_color);
                remaining_w -= sep_w;
            }

            let raw_name = artist.name.trim();
            if raw_name.is_empty() {
                continue;
            }

            // Measure and truncate smoothly if this artist exceeds remaining width.
            let mut label_text = raw_name.to_owned();
            let full_galley =
                ui.painter()
                    .layout_no_wrap(label_text.clone(), font_id.clone(), base_color);
            let measured_w = full_galley.size().x;
            let text_h = full_galley.size().y;

            let draw_galley = if measured_w <= remaining_w {
                full_galley
            } else {
                // Binary-friendly char truncation with ellipsis
                let chars: Vec<char> = raw_name.chars().collect();
                let mut fit = chars.len();
                while fit > 1 {
                    fit -= 1;
                    let candidate: String = chars[..fit].iter().collect::<String>() + "…";
                    let g = ui
                        .painter()
                        .layout_no_wrap(candidate.clone(), font_id.clone(), base_color);
                    if g.size().x <= remaining_w {
                        label_text = candidate;
                        break;
                    }
                }
                ui.painter()
                    .layout_no_wrap(label_text, font_id.clone(), base_color)
            };

            let alloc_size = vec2(draw_galley.size().x.min(remaining_w), text_h);
            let (rect, resp) = ui.allocate_exact_size(alloc_size, Sense::click());
            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
            let hovered = resp.hovered();

            if ui.is_rect_visible(rect) {
                let hover_t = anim::hover_t_with_duration(
                    ui.ctx(),
                    resp.id.with("artist_link_h"),
                    hovered,
                    0.10,
                );
                let color = if hover_t > 0.01 {
                    theme::lerp_rgba(base_color, palette.primary_hover, hover_t)
                } else {
                    base_color
                };
                ui.painter()
                    .galley_with_override_text_color(rect.min, draw_galley, color);
                if hover_t > 0.02 {
                    let y = rect.max.y - 1.0;
                    ui.painter().line_segment(
                        [pos2(rect.min.x, y), pos2(rect.max.x, y)],
                        Stroke::new(
                            1.0_f32,
                            theme::with_alpha(palette.primary_hover, (hover_t * 255.0).round() as u8),
                        ),
                    );
                }
            }

            if resp.clicked() {
                clicked_any = true;
                actions.push(UiAction::OpenArtist {
                    name: raw_name.to_owned(),
                    browse_id: artist.browse_id.clone(),
                });
            }

            remaining_w -= alloc_size.x;
        }
    });

    clicked_any
}

/// Shared right-click context menu for any Track card, row, or queue item.
pub fn render_track_context_menu(ui: &mut Ui, track: &Track, actions: &mut Vec<UiAction>) {
    if ui.button("Play now").clicked() {
        actions.push(UiAction::PlayTrackWithRadio(track.clone()));
        ui.close();
    }
    if ui.button("Play next").clicked() {
        actions.push(UiAction::PlayNext(track.clone()));
        ui.close();
    }
    if ui.button("Add to queue").clicked() {
        actions.push(UiAction::Enqueue(track.clone()));
        ui.close();
    }

    let links = track.artist_links();
    if !links.is_empty() {
        ui.separator();
        for artist in links {
            let label = format!("Go to artist: {}", artist.name);
            if ui.button(label).clicked() {
                actions.push(UiAction::OpenArtist {
                    name: artist.name,
                    browse_id: artist.browse_id,
                });
                ui.close();
            }
        }
    }
}

// ============================================================================
// Covers on the wall
// ============================================================================

/// One place on a shelf: a cover plus room for the carrier looking out behind it.
pub const CARD_W: f32 = 196.0;
pub const CARD_GAP: f32 = 14.0;
pub const CARD_H: f32 = 214.0;
const COVER: f32 = 158.0;

fn card_text(ui: &mut Ui, rect: Rect, title: &str, title_color: Color32) -> Ui {
    let mut text_ui = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::LEFT)));
    text_ui.set_clip_rect(rect.expand(3.0).intersect(ui.clip_rect()));
    text_ui.spacing_mut().item_spacing.y = 2.0;
    text_ui.add(egui::Label::new(RichText::new(title).size(14.5).bold().color(title_color)).truncate());
    text_ui
}

/// A song: its sleeve with the record inside. The record looks out under the pointer, and it is out
/// and turning while the song plays.
pub fn render_track_card(app: &mut YtMusicApp, ui: &mut Ui, track: &Track, actions: &mut Vec<UiAction>) {
    let is_current = app.snapshot.current_track.as_ref().is_some_and(|c| c.video_id == track.video_id);
    let is_playing = is_current && matches!(app.snapshot.status, PlaybackStatus::Playing);
    let palette = app.palette();

    let (rect, response) = ui.allocate_exact_size(vec2(CARD_W, CARD_H), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &track.title));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let mut artist_clicked = false;

    if ui.is_rect_visible(rect) {
        let hovered = ui.rect_contains_pointer(rect) || response.has_focus();
        let hover_t = anim::hover_t_with_duration(ui.ctx(), response.id.with("card_h"), hovered, 0.18);
        let out_t = anim::active_t_with_duration(ui.ctx(), response.id.with("card_out"), is_current, 0.35).max(hover_t);
        let push = if response.is_pointer_button_down_on() { 2.0 } else { 0.0 };
        let cover = Rect::from_min_size(rect.min + vec2(0.0, 6.0 - 3.0 * hover_t + push), Vec2::splat(COVER));

        let label = track
            .thumbnail_url
            .as_deref()
            .and_then(|u| app.art_cache.get_or_request(u, ui.ctx()))
            .map_or(Label::Ink(palette.primary), Label::Art);
        let r = COVER * 0.475;
        let disc = pos2(cover.max.x - r + 16.0 + 16.0 * out_t, cover.center().y);
        let turn = if is_playing { kit::record_turn(ui.ctx(), true) } else { 0.6 + hover_t * 0.9 };
        kit::paint_record(ui.painter(), disc, r, label, turn);

        paint_sleeve(app, ui, cover, track.thumbnail_url.as_deref(), &track.video_id, hover_t);

        let badge = pos2(cover.max.x - 25.0, cover.max.y - 27.0);
        if is_current {
            let icon = if is_playing && hover_t > 0.5 { Icon::Pause } else { Icon::Play };
            if is_playing && hover_t <= 0.5 {
                ui.painter().circle_filled(badge, 18.0, palette.pop);
                anim::paint_playing_eq(ui, Rect::from_center_size(badge, Vec2::splat(15.0)), theme::INK_DARK, true, ("card_eq", &track.video_id));
            } else {
                kit::paint_play_badge(ui.painter(), &palette, badge, 18.0, icon, 1.0);
            }
        } else {
            kit::paint_play_badge(ui.painter(), &palette, badge, 18.0, Icon::Play, hover_t);
        }

        let text = Rect::from_min_max(pos2(rect.min.x, rect.min.y + COVER + 14.0), pos2(rect.min.x + COVER + 6.0, rect.max.y));
        let mut text_ui = card_text(ui, text, &track.title, if is_current { palette.pop } else { theme::TEXT_PRIMARY });
        artist_clicked = clickable_artists_line(&mut text_ui, &palette, &track.artist_links(), 13.0, theme::TEXT_SECONDARY, actions);
    }

    if response.clicked() && !artist_clicked {
        actions.push(if is_current { UiAction::TogglePlayPause } else { UiAction::PlayTrackWithRadio(track.clone()) });
    }
    response.context_menu(|ui| render_track_context_menu(ui, track, actions));
}

/// A cover as a printed sleeve: square cut, one shadow, light on its edges.
pub fn paint_sleeve(app: &mut YtMusicApp, ui: &Ui, rect: Rect, url: Option<&str>, seed: &str, lift_t: f32) {
    kit::sleeve_shadow(ui.painter(), rect, lift_t);
    app.art_cache.paint_thumbnail(ui, rect, url, CornerRadius::same(kit::SLEEVE_RADIUS), seed);
    kit::sleeve_edges(ui.painter(), rect);
}

/// A playlist is a mixtape and an album is a CD in its case. The reels turn and the disc comes out
/// under the pointer.
pub fn render_playlist_card(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    playlist: &PlaylistSummary,
    return_to: NavTab,
    actions: &mut Vec<UiAction>,
) {
    let palette = app.palette();
    let (rect, response) = ui.allocate_exact_size(vec2(CARD_W, CARD_H), Sense::click());
    let album = media::is_album(&playlist.browse_id, &playlist.subtitle);
    let kind = if album { "Album" } else { "Playlist" };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{kind}: {}", playlist.title)));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);

    if ui.is_rect_visible(rect) {
        let hovered = ui.rect_contains_pointer(rect) || response.has_focus();
        let hover_t = anim::hover_t_with_duration(ui.ctx(), response.id.with("pl_h"), hovered, 0.18);
        let push = if response.is_pointer_button_down_on() { 2.0 } else { 0.0 };
        let at = Rect::from_min_size(rect.min + vec2(0.0, 6.0 - 2.0 * hover_t + push), Vec2::splat(COVER));
        let (url, seed) = (playlist.thumbnail_url.as_deref(), playlist.browse_id.as_str());
        if album {
            media::paint_album(app, ui, at, url, seed, hover_t, hover_t);
        } else {
            let turn = media::reels(ui.ctx(), response.id.with("reels"), hovered);
            media::paint_mixtape(app, ui, at, url, seed, &palette, hover_t, turn);
        }

        let text = Rect::from_min_max(pos2(rect.min.x, rect.min.y + COVER + 14.0), pos2(rect.min.x + COVER + 6.0, rect.max.y));
        let mut text_ui = card_text(ui, text, &playlist.title, theme::TEXT_PRIMARY);
        let sub = if playlist.subtitle.is_empty() { playlist.track_count.clone().unwrap_or_default() } else { plain_facts(&playlist.subtitle) };
        text_ui.add(egui::Label::new(RichText::new(sub).size(13.0).color(theme::TEXT_SECONDARY)).truncate());
    }

    if response.clicked() {
        actions.push(UiAction::OpenPlaylist { summary: playlist.clone(), return_to });
    }
}

/// YouTube glues facts together with bullets. Commas read better.
pub fn plain_facts(text: &str) -> String {
    text.replace(" • ", ", ").replace(" · ", ", ")
}

/// A shelf of covers: a name, two keys to walk along it, and the covers.
pub fn shelf(ui: &mut Ui, palette: &AlbumPalette, id: impl std::hash::Hash + Copy + std::fmt::Debug, title: &str, add_covers: impl FnOnce(&mut Ui)) {
    let mem = ui.id().with(("shelf", id));
    // (offset, viewport, content) as measured in the last frame.
    let (offset, view, content) = ui.data(|d| d.get_temp::<(f32, f32, f32)>(mem)).unwrap_or_default();
    let mut walk = 0.0;
    ui.horizontal(|ui| {
        kit::section(ui, title);
        if content > view + 4.0 {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.add_space(6.0);
                ui.add_enabled_ui(offset < content - view - 2.0, |ui| {
                    if kit::icon_key(ui, palette, Icon::Forward, 30.0, 13.0, false, "More to the right").clicked() {
                        walk = -1.0;
                    }
                });
                ui.add_enabled_ui(offset > 2.0, |ui| {
                    if kit::icon_key(ui, palette, Icon::Back, 30.0, 13.0, false, "Back to the left").clicked() {
                        walk = 1.0;
                    }
                });
            });
        }
    });
    ui.add_space(6.0);
    let out = egui::ScrollArea::horizontal().id_salt(("shelf_scroll", id)).auto_shrink([false, true]).show(ui, |ui| {
        if walk != 0.0 {
            // Whole covers, so nothing is cut in half after a step.
            let step = CARD_W + CARD_GAP;
            ui.scroll_with_delta(vec2(walk * ((view * 0.85 / step).floor().max(1.0) * step), 0.0));
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = CARD_GAP;
            add_covers(ui);
        });
        ui.add_space(8.0);
    });
    let now = (out.state.offset.x, out.inner_rect.width(), out.content_size.x);
    ui.data_mut(|d| d.insert_temp(mem, now));
    if (now.2 > now.1 + 4.0) != (content > view + 4.0) {
        ui.ctx().request_repaint();
    }
    ui.add_space(20.0);
}

/// A song as a small tile: cover, title, artist.
pub const TILE_H: f32 = 66.0;

pub fn render_track_tile(app: &mut YtMusicApp, ui: &mut Ui, track: &Track, width: f32, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    let is_current = app.snapshot.current_track.as_ref().is_some_and(|c| c.video_id == track.video_id);
    let is_playing = is_current && matches!(app.snapshot.status, PlaybackStatus::Playing);
    let (rect, response) = ui.allocate_exact_size(vec2(width, TILE_H), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &track.title));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let mut artist_clicked = false;
    if ui.is_rect_visible(rect) {
        let hovered = ui.rect_contains_pointer(rect) || response.has_focus();
        let hover_t = anim::hover_t(ui.ctx(), response.id.with("tile_h"), hovered);
        if hover_t > 0.01 {
            ui.painter().rect_filled(rect, CornerRadius::same(9), theme::lerp_rgba(theme::with_alpha(palette.bg_hover, 0), palette.bg_hover, hover_t));
        }
        let cover = Rect::from_min_size(rect.min + vec2(7.0, 7.0), Vec2::splat(TILE_H - 14.0));
        app.art_cache.paint_thumbnail(ui, cover, track.thumbnail_url.as_deref(), CornerRadius::same(3), &track.video_id);
        if is_playing && hover_t < 0.5 {
            ui.painter().circle_filled(cover.center(), 15.0, palette.pop);
            anim::paint_playing_eq(ui, Rect::from_center_size(cover.center(), Vec2::splat(13.0)), theme::INK_DARK, true, ("tile_eq", &track.video_id));
        } else {
            let icon = if is_playing { Icon::Pause } else { Icon::Play };
            kit::paint_play_badge(ui.painter(), &palette, cover.center(), 15.0, icon, hover_t);
        }
        let text = Rect::from_min_max(pos2(cover.max.x + 12.0, rect.min.y + 13.0), pos2(rect.max.x - 8.0, rect.max.y));
        let mut text_ui = card_text(ui, text, &track.title, if is_current { palette.pop } else { theme::TEXT_PRIMARY });
        artist_clicked = clickable_artists_line(&mut text_ui, &palette, &track.artist_links(), 13.0, theme::TEXT_SECONDARY, actions);
    }
    if response.clicked() && !artist_clicked {
        actions.push(if is_current { UiAction::TogglePlayPause } else { UiAction::PlayTrackWithRadio(track.clone()) });
    }
    response.context_menu(|ui| render_track_context_menu(ui, track, actions));
}

/// Tiles in as many columns as fit.
pub fn track_tiles(app: &mut YtMusicApp, ui: &mut Ui, tracks: &[&Track], actions: &mut Vec<UiAction>) {
    let columns = ((ui.available_width() / 270.0).floor() as usize).clamp(1, 4);
    let gap = 8.0;
    let width = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
    ui.spacing_mut().item_spacing = vec2(gap, 2.0);
    for row in tracks.chunks(columns) {
        ui.horizontal(|ui| {
            for track in row {
                render_track_tile(app, ui, track, width, actions);
            }
        });
    }
}

/// What stands on the left of a poster.
pub enum HeroArt<'a> {
    /// A song: the sleeve with its record half out, turning while it plays.
    Record { url: Option<&'a str>, seed: &'a str, playing: bool },
    Mixtape { url: Option<&'a str>, seed: &'a str, playing: bool },
    Album { url: Option<&'a str>, seed: &'a str },
    Liked { playing: bool },
}

impl<'a> HeroArt<'a> {
    /// A playlist or an album, whichever it is.
    pub fn of_list(list: &'a PlaylistSummary) -> Self {
        let (url, seed) = (list.thumbnail_url.as_deref(), list.browse_id.as_str());
        if media::is_album(seed, &list.subtitle) { Self::Album { url, seed } } else { Self::Mixtape { url, seed, playing: false } }
    }
}

fn paint_hero_art(app: &mut YtMusicApp, ui: &Ui, rect: Rect, palette: &AlbumPalette, art: &HeroArt<'_>) {
    let side = rect.height();
    let cover = Rect::from_min_size(rect.min, Vec2::splat(side));
    match *art {
        HeroArt::Record { url, seed, playing } => {
            let label = url.and_then(|u| app.art_cache.get_or_request(u, ui.ctx())).map_or(Label::Ink(palette.primary), Label::Art);
            let disc = pos2(cover.max.x - side * 0.11, cover.center().y);
            kit::paint_record(ui.painter(), disc, side * 0.475, label, kit::record_turn(ui.ctx(), playing));
            paint_sleeve(app, ui, cover, url, seed, 0.4);
        }
        HeroArt::Mixtape { url, seed, playing } => media::paint_mixtape(app, ui, cover, url, seed, palette, 0.35, kit::record_turn(ui.ctx(), playing)),
        HeroArt::Album { url, seed } => media::paint_album(app, ui, cover, url, seed, 0.4, 1.6),
        HeroArt::Liked { playing } => media::paint_liked(ui.painter(), cover, 0.35, kit::record_turn(ui.ctx(), playing)),
    }
}

/// Words beside a cover, centred on it. Their height is known from the pass before.
pub fn beside_cover(ui: &mut Ui, cover_h: f32, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        let id = ui.id().with("words_h");
        let known = ui.data(|d| d.get_temp::<f32>(id));
        ui.spacing_mut().item_spacing = vec2(8.0, 5.0);
        ui.add_space(known.map_or(0.0, |h| ((cover_h - h) * 0.5).max(0.0)));
        let h = ui.scope(add).response.rect.height();
        if known.is_none_or(|k| (k - h).abs() > 0.5) {
            ui.data_mut(|d| d.insert_temp(id, h));
            ui.ctx().request_discard("words beside a cover changed their height");
        }
    });
}

/// The poster on top of a page: cover, name, a few facts and the keys that matter.
#[allow(clippy::too_many_arguments)]
pub fn hero(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    width: f32,
    art: HeroArt<'_>,
    title: &str,
    facts: impl FnOnce(&mut YtMusicApp, &mut Ui, &mut Vec<UiAction>),
    keys: impl FnOnce(&mut YtMusicApp, &mut Ui, &mut Vec<UiAction>),
    actions: &mut Vec<UiAction>,
) -> Rect {
    let side = if width > 560.0 { 168.0 } else { 116.0 };
    let peek = side
        * match art {
            HeroArt::Record { .. } => 0.38,
            HeroArt::Album { .. } => 0.28,
            HeroArt::Mixtape { .. } | HeroArt::Liked { .. } => media::TAPE_OUT + 0.025,
        };
    let out = kit::poster_frame(ui, palette, Margin::same(22), None, |ui| {
        ui.set_width(width - 44.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let (rect, _) = ui.allocate_exact_size(vec2(side + peek + 24.0, side), Sense::hover());
            paint_hero_art(app, ui, rect, palette, &art);
            beside_cover(ui, side, |ui| {
                let room = ui.available_width();
                let size = if room > 900.0 { 46.0 } else if room > 520.0 { 36.0 } else if room > 330.0 { 29.0 } else { 22.0 };
                let galley = kit::layout_title(ui, title, kit::display(size), room, 2);
                let (at, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
                ui.painter().galley(at.min, galley, theme::TEXT_PRIMARY);
                facts(app, ui, actions);
                ui.add_space(9.0);
                ui.horizontal_wrapped(|ui| keys(app, ui, actions));
            });
        });
    });
    out.response.rect
}

/// One song on a poster, with an optional sticker on its cover.
pub fn render_song_poster(app: &mut YtMusicApp, ui: &mut Ui, track: &Track, width: f32, sticker: &str, actions: &mut Vec<UiAction>) {
    let room = app.palette();
    let palette = track.thumbnail_url.as_deref().and_then(|u| app.art_cache.ensure_palette(ui.ctx(), u)).unwrap_or(room);
    let is_current = app.snapshot.current_track.as_ref().is_some_and(|c| c.video_id == track.video_id);
    let playing = is_current && matches!(app.snapshot.status, PlaybackStatus::Playing);
    let art = HeroArt::Record { url: track.thumbnail_url.as_deref(), seed: &track.video_id, playing };
    let rect = hero(
        app,
        ui,
        &palette,
        width,
        art,
        &track.title,
        |_, ui, actions| {
            clickable_artists_line(ui, &palette, &track.artist_links(), 15.0, theme::TEXT_SECONDARY, actions);
        },
        |_, ui, actions| {
            let (icon, name) = if playing { (Icon::Pause, "Pause") } else { (Icon::Play, "Play") };
            if kit::key(ui, &palette, Some(icon), name, Tone::Pop).clicked() {
                actions.push(if is_current { UiAction::TogglePlayPause } else { UiAction::PlayTrackWithRadio(track.clone()) });
            }
            if kit::key(ui, &palette, Some(Icon::PlayNext), "Play next", Tone::Plain).clicked() {
                actions.push(UiAction::PlayNext(track.clone()));
            }
        },
        actions,
    );
    if !sticker.is_empty() {
        let half = ui.painter().layout_no_wrap(sticker.to_owned(), kit::bold(13.5), Color32::WHITE).size().x * 0.5;
        kit::paint_word_sticker(ui.painter(), rect.min + vec2(18.0 + half, 24.0), sticker, palette.pop, 13.5, -0.09);
    }
}

/// A list of songs. Only the rows that are on screen are laid out, so a list of thousands costs the
/// same as a short one.
pub fn track_list(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    tracks: &[Track],
    show_album: bool,
    play: impl Fn(usize) -> UiAction,
    actions: &mut Vec<UiAction>,
) {
    let gap = 2.0;
    let step = ROW_H + gap;
    // The rows end where the poster above them ends.
    ui.set_max_width(ui.available_width() - SCROLLBAR_ROOM);
    let top = ui.cursor().min.y;
    let view = ui.clip_rect();
    let first = (((view.min.y - top) / step).floor().max(0.0) as usize).min(tracks.len());
    let last = (((view.max.y - top) / step).ceil().max(0.0) as usize + 1).min(tracks.len());
    ui.spacing_mut().item_spacing.y = gap;
    if first > 0 {
        ui.allocate_space(vec2(1.0, first as f32 * step - gap));
    }
    for (i, track) in tracks.iter().enumerate().take(last).skip(first) {
        ui.push_id(i, |ui| render_track_row(app, ui, i, track, show_album, || play(i), actions));
    }
    if last < tracks.len() {
        ui.allocate_space(vec2(1.0, (tracks.len() - last) as f32 * step - gap));
    }
}

/// A drawer on the right side, above the counter. `t` slides it in.
pub fn drawer(ctx: &egui::Context, id: &str, palette: &AlbumPalette, dock_h: f32, width: f32, t: f32, add: impl FnOnce(&mut Ui)) {
    let t = t.clamp(0.0, 1.0);
    let screen = ctx.content_rect();
    let size = vec2(width, (screen.height() - dock_h - 20.0).max(200.0));
    let at = pos2(screen.max.x - width - 10.0 + (1.0 - t) * (width + 24.0), screen.min.y + 10.0);
    egui::Area::new(egui::Id::new(id))
        .fixed_pos(at)
        .order(egui::Order::Foreground)
        .constrain(false)
        .fade_in(false)
        .interactable(t > 0.1)
        .show(ctx, |ui| {
            let rect = Rect::from_min_size(at, size);
            // The shadow stops at the counter.
            ui.set_clip_rect(Rect::from_min_max(screen.min, pos2(screen.max.x, screen.max.y - dock_h)));
            ui.multiply_opacity(t);
            ui.allocate_rect(rect, Sense::hover());
            kit::paint_raised(ui.painter(), rect, 14.0, palette);
            let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(14.0)).layout(Layout::top_down(Align::LEFT)));
            inner.set_clip_rect(rect.intersect(ui.clip_rect()));
            add(&mut inner);
        });
}

/// A small key with a stripe of its own colour, for moods and scenes.
pub fn striped_key(ui: &mut Ui, palette: &AlbumPalette, label: &str, stripe: Option<Color32>, on: bool) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), kit::bold(13.0), Color32::WHITE);
    let lead = if stripe.is_some() { 10.0 } else { 0.0 };
    let p = kit::pressable(ui, vec2(galley.size().x + 24.0 + lead, 31.0), label);
    if ui.is_rect_visible(p.rect) {
        let on_t = anim::active_t(ui.ctx(), p.response.id.with("on"), on);
        let face = theme::blend_rgb(theme::blend_rgb(palette.key, palette.key_hover, p.hover_t), palette.primary, on_t);
        let fg = theme::lerp_rgba(theme::TEXT_PRIMARY, palette.on_primary, on_t);
        let top = kit::paint_key(ui.painter(), p.rect, 8.0, face, kit::KEY_DEPTH, p.press_t.max(on_t * 0.8));
        if let Some(color) = stripe {
            let bar = Rect::from_center_size(pos2(top.min.x + 13.0, top.center().y), vec2(5.0, 14.0));
            ui.painter().rect_filled(bar, CornerRadius::same(2), color);
        }
        ui.painter().galley_with_override_text_color(pos2(top.min.x + 12.0 + lead, top.center().y - galley.size().y * 0.5), galley, fg);
        kit::focus_ring(ui, &p.response, p.rect, 8.0);
    }
    p.response
}

/// Plays a list from one of its songs.
pub fn play_from(tracks: &[Track], index: usize) -> UiAction {
    UiAction::PlayTrack { track: tracks[index].clone(), queue: tracks.to_vec(), index }
}

/// An artist: a round portrait in a dark record rim, with name and detail centred below.
pub fn render_artist_card(app: &mut YtMusicApp, ui: &mut Ui, artist: &ArtistSummary, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    let (rect, response) = ui.allocate_exact_size(vec2(CARD_W, CARD_H), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Artist: {}", artist.name)));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);

    if ui.is_rect_visible(rect) {
        let hovered = ui.rect_contains_pointer(rect) || response.has_focus();
        let hover_t = anim::hover_t_with_duration(ui.ctx(), response.id.with("art_h"), hovered, 0.20);
        let light_t = anim::hover_t_with_duration(ui.ctx(), response.id.with("art_light"), hovered, 0.55);
        let push = if response.is_pointer_button_down_on() { 2.0 } else { 0.0 };
        let radius = COVER * 0.5;
        let center = pos2(rect.center().x, rect.min.y + 6.0 - 2.0 * hover_t + push + radius);
        media::paint_artist(app, ui, center, radius, artist.thumbnail_url.as_deref(), &artist.browse_id, &palette, hover_t, light_t);

        let text_w = rect.width() - 8.0;
        let title_top = rect.min.y + COVER + 14.0;
        let title_rect = kit::paint_line(ui, pos2(rect.center().x, title_top), egui::Align2::CENTER_TOP, &artist.name, kit::bold(14.5), theme::TEXT_PRIMARY, text_w);
        let about = if artist.subtitle.is_empty() { "Artist".to_owned() } else { plain_facts(&artist.subtitle) };
        kit::paint_line(ui, pos2(rect.center().x, title_rect.max.y + 2.0), egui::Align2::CENTER_TOP, &about, FontId::proportional(13.0), theme::TEXT_SECONDARY, text_w);
    }

    if response.clicked() {
        actions.push(UiAction::OpenArtist {
            name: artist.name.clone(),
            browse_id: (!artist.browse_id.is_empty()).then(|| artist.browse_id.clone()),
        });
    }
}

pub const ROW_H: f32 = 58.0;

/// Shared scrollable track list row with index / animated equalizer, mini artwork, title,
/// clickable artists, optional album column, duration, hover quick-actions, and context menu.
#[allow(clippy::too_many_arguments)]
pub fn render_track_row(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    index: usize,
    track: &Track,
    show_album: bool,
    on_play: impl FnOnce() -> UiAction,
    actions: &mut Vec<UiAction>,
) {
    let is_current = app
        .snapshot
        .current_track
        .as_ref()
        .is_some_and(|c| c.video_id == track.video_id);
    let is_playing = is_current && matches!(app.snapshot.status, PlaybackStatus::Playing);
    let palette = app.palette();
    let row_height = ROW_H;
    let avail_w = ui.available_width();

    let (row_rect, row_resp) = ui.allocate_exact_size(vec2(avail_w, row_height), Sense::click());
    row_resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &track.title));
    let hovered = ui.rect_contains_pointer(row_rect);

    let mut clicked_sub_button = false;

    if ui.is_rect_visible(row_rect) {
        let hover_t = anim::hover_t(ui.ctx(), row_resp.id.with("row_hover"), hovered || row_resp.has_focus());
        let active_t = anim::active_t(ui.ctx(), row_resp.id.with("row_active"), is_current);
        let patch = theme::lerp_rgba(theme::with_alpha(palette.bg_hover, 0), palette.bg_hover, hover_t.max(active_t * 0.85));
        if patch.a() > 0 {
            ui.painter().rect_filled(row_rect, CornerRadius::same(9), patch);
        }

        // Left column: smooth crossfade between index / focus-gated equalizer and hover Play/Pause
        let idx_rect = Rect::from_min_size(
            pos2(row_rect.min.x + 8.0, row_rect.min.y),
            vec2(28.0, row_height),
        );
        let rest_alpha = ((1.0 - hover_t) * 255.0).round() as u8;
        if rest_alpha > 4 {
            if is_current {
                let eq_rect = Rect::from_center_size(idx_rect.center(), vec2(14.0, 14.0));
                anim::paint_playing_eq(
                    ui,
                    eq_rect,
                    theme::with_alpha(palette.pop, rest_alpha),
                    is_playing,
                    ("row_eq", index, &track.video_id),
                );
            } else {
                ui.painter().text(
                    idx_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{}", index + 1),
                    kit::bold(14.0),
                    theme::with_alpha(theme::TEXT_MUTED, (150.0 * (1.0 - hover_t)) as u8),
                );
            }
        }
        let hover_icon_alpha = (hover_t * 255.0).round() as u8;
        if hover_icon_alpha > 4 {
            let icon = if is_playing { Icon::Pause } else { Icon::Play };
            let icon_rect = Rect::from_center_size(
                idx_rect.center(),
                Vec2::splat(13.0 * (0.90 + 0.10 * hover_t)),
            );
            icons::paint_icon(ui.painter(), icon_rect, icon, theme::with_alpha(palette.pop, hover_icon_alpha));
        }

        let art_rect = Rect::from_min_size(pos2(row_rect.min.x + 44.0, row_rect.min.y + 7.0), Vec2::splat(row_height - 14.0));
        app.art_cache.paint_thumbnail(ui, art_rect, track.thumbnail_url.as_deref(), CornerRadius::same(3), &track.video_id);

        // Right-aligned action cluster + duration
        let right_cluster_w = 190.0;
        let album_w = if show_album && avail_w > 640.0 {
            (avail_w * 0.24).clamp(120.0, 220.0)
        } else {
            0.0
        };
        let title_left = art_rect.max.x + 12.0;
        let title_right =
            (row_rect.max.x - right_cluster_w - album_w - 12.0).max(title_left + 80.0);

        let title_rect = Rect::from_min_max(
            pos2(title_left, row_rect.min.y + 9.0),
            pos2(title_right, row_rect.max.y - 6.0),
        );
        let mut title_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(title_rect)
                .layout(Layout::top_down(Align::LEFT)),
        );
        title_ui.set_clip_rect(title_rect.intersect(ui.clip_rect()));
        title_ui.spacing_mut().item_spacing.y = 2.0;
        title_ui.add(
            egui::Label::new(
                RichText::new(&track.title)
                    .size(14.5)
                    .bold()
                    .color(if is_current { palette.pop } else { theme::TEXT_PRIMARY }),
            )
            .truncate(),
        );
        let links = track.artist_links();
        if clickable_artists_line(
            &mut title_ui,
            &palette,
            &links,
            13.0,
            theme::TEXT_SECONDARY,
            actions,
        ) {
            clicked_sub_button = true;
        }

        // Optional album column
        if album_w > 0.0 {
            let album_rect = Rect::from_min_max(
                pos2(title_right + 10.0, row_rect.min.y),
                pos2(title_right + 10.0 + album_w - 10.0, row_rect.max.y),
            );
            let mut album_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(album_rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            album_ui.set_clip_rect(album_rect.intersect(ui.clip_rect()));
            album_ui.add(
                egui::Label::new(
                    RichText::new(track.album.as_deref().unwrap_or(""))
                        .size(13.0)
                        .color(theme::TEXT_SECONDARY),
                )
                .truncate(),
            );
        }

        // Right-side controls (Play Next, Add to Queue, Like, Dislike, Duration)
        let actions_rect = Rect::from_min_max(
            pos2(row_rect.max.x - right_cluster_w, row_rect.min.y),
            pos2(row_rect.max.x - 10.0, row_rect.max.y),
        );
        let mut actions_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(actions_rect)
                .layout(Layout::right_to_left(Align::Center)),
        );
        actions_ui.spacing_mut().item_spacing.x = 4.0;
        {
            let ui = &mut actions_ui;
            ui.allocate_ui_with_layout(
                vec2(44.0, row_height),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.label(
                        RichText::new(track.duration_display())
                            .size(13.0)
                            .color(theme::TEXT_SECONDARY),
                    );
                },
            );

            let disliked = track.like_status == LikeStatus::Disliked;
            let dislike_color = if disliked {
                theme::TEXT_PRIMARY
            } else {
                theme::lerp_rgba(theme::TEXT_MUTED, theme::TEXT_SECONDARY, hover_t)
            };
            if icons::icon_button(
                ui,
                if disliked {
                    Icon::ThumbsDownFilled
                } else {
                    Icon::ThumbsDown
                },
                28.0,
                16.0,
                dislike_color,
                theme::TEXT_PRIMARY,
                None,
                "Dislike",
            )
            .clicked()
            {
                clicked_sub_button = true;
                actions.push(UiAction::RateTrack {
                    video_id: track.video_id.clone(),
                    target: LikeStatus::Disliked,
                });
            }

            let liked = track.like_status == LikeStatus::Liked;
            let like_color = if liked {
                ink::PINK
            } else {
                theme::lerp_rgba(theme::TEXT_MUTED, theme::TEXT_SECONDARY, hover_t)
            };
            if icons::like_icon_button(
                ui,
                if liked {
                    Icon::ThumbsUpFilled
                } else {
                    Icon::ThumbsUp
                },
                28.0,
                16.0,
                like_color,
                ink::PINK,
                None,
                "Like",
                &track.video_id,
            )
            .clicked()
            {
                clicked_sub_button = true;
                actions.push(UiAction::RateTrack {
                    video_id: track.video_id.clone(),
                    target: LikeStatus::Liked,
                });
            }

            // Inline quick-action buttons fading smoothly in on row hover
            if hover_t > 0.02 {
                ui.scope(|ui| {
                    ui.multiply_opacity(hover_t);
                    if icons::icon_button(
                        ui,
                        Icon::Plus,
                        26.0,
                        13.0,
                        theme::TEXT_SECONDARY,
                        theme::TEXT_PRIMARY,
                        None,
                        "Add to queue",
                    )
                    .clicked()
                    {
                        clicked_sub_button = true;
                        actions.push(UiAction::Enqueue(track.clone()));
                    }
                    if icons::icon_button(
                        ui,
                        Icon::PlayNext,
                        26.0,
                        13.0,
                        theme::TEXT_SECONDARY,
                        theme::TEXT_PRIMARY,
                        None,
                        "Play next",
                    )
                    .clicked()
                    {
                        clicked_sub_button = true;
                        actions.push(UiAction::PlayNext(track.clone()));
                    }
                });
            }
        }
    }

    if row_resp.clicked() && !clicked_sub_button {
        if is_current {
            actions.push(UiAction::TogglePlayPause);
        } else {
            actions.push(on_play());
        }
    }

    row_resp.context_menu(|ui| render_track_context_menu(ui, track, actions));
}

/// Shown to guests on pages that need an account.
pub fn render_sign_in_prompt(
    ui: &mut Ui,
    palette: &AlbumPalette,
    sticker: (Color32, Icon),
    title: &str,
    description: &str,
    actions: &mut Vec<UiAction>,
) {
    kit::notice(ui, palette, sticker, title, description);
    ui.add_space(18.0);
    ui.vertical_centered(|ui| {
        if kit::key(ui, palette, Some(Icon::SignIn), "Sign in with Google", Tone::Accent).clicked() {
            actions.push(UiAction::OpenAuthModal);
        }
    });
}

/// What went wrong, and the key that fixes it.
pub fn render_error_banner(ui: &mut Ui, palette: &AlbumPalette, message: &str, on_retry: impl FnOnce()) {
    Frame::new()
        .fill(theme::tone(4.0, 0.55, 0.075))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(16, 11))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if kit::small_key(ui, palette, Some(Icon::Refresh), "Try again", Tone::Plain).clicked() {
                        on_retry();
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(egui::Label::new(RichText::new(message).size(14.0).color(theme::TEXT_PRIMARY)).wrap());
                    });
                });
            });
        });
}

/// The stickers of all places, shared by the sidebar and the page headers.
pub mod place {
    use super::{Color32, Icon, ink};

    pub const HOME: (Color32, Icon) = (ink::TANGERINE, Icon::Home);
    pub const EXPLORE: (Color32, Icon) = (ink::LILAC, Icon::Compass);
    pub const SEARCH: (Color32, Icon) = (ink::SKY, Icon::Search);
    pub const LIKED: (Color32, Icon) = (ink::PINK, Icon::HeartFilled);
    pub const PLAYLISTS: (Color32, Icon) = (ink::MINT, Icon::Cassette);
    pub const ARTIST: (Color32, Icon) = (ink::CORAL, Icon::Artist);
    pub const LYRICS: (Color32, Icon) = (ink::LEMON, Icon::Microphone);
    pub const QUEUE: (Color32, Icon) = (ink::CREAM, Icon::Queue);
    pub const SETTINGS: (Color32, Icon) = (Color32::from_rgb(0xC9, 0xD3, 0xDC), Icon::Settings);
}
