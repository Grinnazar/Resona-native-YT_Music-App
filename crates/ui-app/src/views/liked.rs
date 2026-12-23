use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, ScrollArea, Sense, Stroke,
    Ui, Vec2, vec2,
};

use crate::app::{UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::theme::{self, AlbumPalette};
use crate::views;

/// Liked Songs page: guest sign-in prompt OR dynamic-gradient hero card + interactive track table.
pub fn render(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();

    Frame::new()
        .inner_margin(Margin::symmetric(28, 20))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                views::render_nav_history_buttons(app, ui, actions);
            });
            ui.add_space(12.0);

            if app.account.is_none() {
                views::render_sign_in_prompt(
                    ui,
                    &palette,
                    Icon::HeartFilled,
                    "Sign in to access your Liked Songs",
                    "Connect your YouTube Music account to browse, shuffle, and rate your personal Liked Songs library.",
                    actions,
                );
                return;
            }

            if let Some(err) = app.liked_error.clone() {
                views::render_error_banner(
                    ui,
                    &palette,
                    &format!("Couldn't load Liked Songs: {err}"),
                    || actions.push(UiAction::RefreshLiked),
                );
                ui.add_space(12.0);
            }

            if app.liked_loading && app.liked_songs.is_none() {
                ui.add_space(32.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Loading your Liked Songs…")
                            .size(14.0)
                            .color(theme::TEXT_SECONDARY),
                    );
                });
                return;
            }

            let detail = app.liked_songs.clone().unwrap_or_default();
            let track_count = detail.tracks.len();

            ScrollArea::vertical()
                .id_salt("liked_songs_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Lush dynamic-palette hero header card
                    let avail_w = ui.available_width();
                    let hero_h_id = ui.id().with("liked_hero_h");
                    let prev_h = ui
                        .ctx()
                        .data_mut(|d| d.get_temp::<f32>(hero_h_id))
                        .unwrap_or(164.0);
                    let hero_origin = ui.cursor().min;
                    let hero_bg_rect = Rect::from_min_size(hero_origin, vec2(avail_w, prev_h));
                    theme::paint_hero_card_backdrop(ui.painter(), hero_bg_rect, 14.0, &palette);

                    let resp = Frame::new()
                        .fill(Color32::TRANSPARENT)
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::same(22))
                        .show(ui, |ui| {
                            ui.set_width((avail_w - 44.0).max(200.0));
                            ui.horizontal(|ui| {
                                // Brushed light-silver metallic square emblem with dark obsidian heart (Stitch)
                                let (tile_rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(114.0), Sense::hover());
                                ui.painter().rect_filled(
                                    tile_rect.translate(vec2(0.0, 6.0)),
                                    CornerRadius::same(12),
                                    Color32::from_black_alpha(120),
                                );
                                theme::paint_rounded_gradient_rect(
                                    ui.painter(),
                                    tile_rect,
                                    12.0,
                                    theme::ACTION_BRIGHT,
                                    Color32::from_rgb(0xE2, 0xE6, 0xEE),
                                    theme::TEXT_SECONDARY,
                                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 175)),
                                );
                                let hr =
                                    Rect::from_center_size(tile_rect.center(), Vec2::splat(48.0));
                                icons::paint_icon(
                                    ui.painter(),
                                    hr,
                                    Icon::HeartFilled,
                                    theme::INK_DARK,
                                );

                                ui.add_space(18.0);
                                ui.vertical(|ui| {
                                    theme::badge(ui, &palette, "LIBRARY PLAYLIST", false);
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new("Liked Songs")
                                            .size(28.0)
                                            .strong()
                                            .color(theme::TEXT_PRIMARY),
                                    );
                                    ui.add_space(2.0);
                                    let meta = format!(
                                        "{} {}",
                                        track_count,
                                        if track_count == 1 { "song" } else { "songs" }
                                    );
                                    ui.label(
                                        RichText::new(meta)
                                            .size(13.5)
                                            .color(theme::TEXT_SECONDARY),
                                    );
                                    ui.add_space(12.0);

                                    ui.horizontal(|ui| {
                                        if theme::bright_pill_button(ui, &palette, "Play All")
                                            .clicked()
                                            && !detail.tracks.is_empty()
                                        {
                                            actions.push(UiAction::PlayTrack {
                                                track: detail.tracks[0].clone(),
                                                queue: detail.tracks.clone(),
                                                index: 0,
                                            });
                                        }
                                        if theme::clean_pill_button(ui, &palette, "Shuffle Play")
                                            .clicked()
                                            && !detail.tracks.is_empty()
                                        {
                                            actions.push(UiAction::ShufflePlayTracks(
                                                detail.tracks.clone(),
                                            ));
                                        }
                                        if app.liked_fetching_all {
                                            ui.horizontal(|ui| {
                                                ui.spinner();
                                                ui.label(
                                                    RichText::new(format!(
                                                        "Fetching ({track_count})…"
                                                    ))
                                                    .size(12.2)
                                                    .color(theme::TEXT_SECONDARY),
                                                );
                                            });
                                        } else if detail.continuation.is_some()
                                            && track_count < app.settings.liked_fetch_limit
                                        {
                                            let tip = format!(
                                                "Fetch up to {} liked songs (configurable in Settings → Advanced)",
                                                app.settings.liked_fetch_limit
                                            );
                                            if theme::clean_pill_button(ui, &palette, "Fetch All")
                                                .on_hover_text(tip)
                                                .clicked()
                                            {
                                                actions.push(UiAction::FetchAllLiked);
                                            }
                                        }
                                        if icons::keycap_icon_button(
                                            ui,
                                            &palette,
                                            Icon::Refresh,
                                            34.0,
                                            15.5,
                                            false,
                                            "Refresh Liked Songs",
                                        )
                                        .clicked()
                                        {
                                            actions.push(UiAction::RefreshLiked);
                                        }
                                    });
                                });
                            });
                        });
                    let actual_h = resp.response.rect.height();
                    ui.ctx().data_mut(|d| d.insert_temp(hero_h_id, actual_h));
                    if (actual_h - prev_h).abs() > 0.5 {
                        ui.ctx().request_repaint();
                    }

                    ui.add_space(18.0);

                    if detail.tracks.is_empty() {
                        ui.label(
                            RichText::new("No liked songs found yet.")
                                .size(14.0)
                                .color(theme::TEXT_MUTED),
                        );
                        return;
                    }

                    render_table_header(ui, &palette, true);
                    ui.add_space(6.0);

                    for (idx, track) in detail.tracks.iter().enumerate() {
                        let queue_clone = detail.tracks.clone();
                        let track_clone = track.clone();
                        views::render_track_row(
                            app,
                            ui,
                            idx,
                            track,
                            true,
                            move || UiAction::PlayTrack {
                                track: track_clone,
                                queue: queue_clone,
                                index: idx,
                            },
                            actions,
                        );
                    }

                    if detail.continuation.is_some() {
                        ui.add_space(16.0);
                        ui.vertical_centered(|ui| {
                            if app.liked_loading_more {
                                ui.spinner();
                            } else if theme::pill_button(ui, &palette, "Load more songs", false)
                                .clicked()
                            {
                                actions.push(UiAction::LoadMoreLiked);
                            }
                        });
                        ui.add_space(16.0);
                    }
                });
        });
}

pub fn render_table_header(ui: &mut Ui, _palette: &AlbumPalette, show_album: bool) {
    let avail_w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(avail_w, 24.0), Sense::hover());

    theme::paint_studio_divider(ui.painter(), rect.min.x, rect.max.x, rect.max.y - 1.0);

    ui.painter().text(
        egui::pos2(rect.min.x + 22.0, rect.center().y),
        egui::Align2::CENTER_CENTER,
        "#",
        egui::FontId::proportional(11.0),
        theme::TEXT_MUTED,
    );
    ui.painter().text(
        egui::pos2(rect.min.x + 94.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "TITLE",
        egui::FontId::proportional(11.0),
        theme::TEXT_MUTED,
    );

    let right_cluster_w = 186.0;
    if show_album && avail_w > 640.0 {
        let album_w = (avail_w * 0.24).clamp(120.0, 220.0);
        let album_x = (rect.max.x - right_cluster_w - album_w - 2.0).max(rect.min.x + 240.0);
        ui.painter().text(
            egui::pos2(album_x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            "ALBUM",
            egui::FontId::proportional(11.0),
            theme::TEXT_MUTED,
        );
    }

    ui.painter().text(
        egui::pos2(rect.max.x - 14.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        "TIME",
        egui::FontId::proportional(11.0),
        theme::TEXT_MUTED,
    );
    let _ = Align::Center;
    let _ = Layout::default();
}
