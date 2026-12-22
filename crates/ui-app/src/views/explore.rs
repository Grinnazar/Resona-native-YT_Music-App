use egui::{
    Align, Color32, CornerRadius, CursorIcon, FontId, Layout, Rect, RichText, ScrollArea, Sense,
    Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};
use ytm_core::{
    ExploreSection, ExploreSectionKind, HomeItem, LikeStatus, MoodCategory, PlaybackStatus, Track,
};

use crate::anim;
use crate::app::{NavTab, UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::theme::{self, AlbumPalette};
use crate::views;

/// Redesigned Explore view: clickable Mood & Genre chips, featured Spotlight hero card,
/// 2-column compact quick-pick song grid, and varied horizontal genre/release shelves.
pub fn render(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();

    if let Some(err) = app.explore_error.clone() {
        views::render_error_banner(
            ui,
            &palette,
            &format!("Couldn't load Explore: {err}"),
            || actions.push(UiAction::RefreshDiscover),
        );
        ui.add_space(12.0);
    }

    let moods = app.explore_feed.moods.clone();
    let active_mood = app.explore_feed.active_mood.clone();
    let rolled_genres = app.explore_feed.rolled_genres.clone();
    let has_content =
        app.explore_feed.spotlight.is_some() || !app.explore_feed.sections.is_empty();

    if !moods.is_empty() {
        render_mood_chip_bar(
            ui,
            &palette,
            &moods,
            active_mood.as_deref(),
            &mut app.explore_show_all_moods,
            actions,
        );
        ui.add_space(12.0);
    }

    if app.explore_loading && !has_content {
        ui.add_space(36.0);
        ui.horizontal(|ui| {
            ui.spinner();
            ui.add_space(10.0);
            ui.label(
                RichText::new("Rolling fresh genres, moods & tracks for you…")
                    .size(14.0)
                    .color(theme::TEXT_SECONDARY),
            );
        });
        return;
    }

    if !has_content {
        ui.add_space(32.0);
        ui.label(
            RichText::new("Nothing loaded yet. Click Shuffle to roll a fresh Explore mix.")
                .size(14.0)
                .color(theme::TEXT_MUTED),
        );
        return;
    }

    let spotlight = app.explore_feed.spotlight.clone();
    let spotlight_label = app.explore_feed.spotlight_label.clone();
    let sections = app.explore_feed.sections.clone();

    ScrollArea::vertical()
        .id_salt("discover_scroll_explore_v2")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Subtle status line listing the currently rolled genres (or loading spinner on re-roll)
            if !rolled_genres.is_empty() || app.explore_loading {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if app.explore_loading {
                        ui.spinner();
                        ui.label(
                            RichText::new("Rolling a fresh mix…")
                                .size(12.0)
                                .color(theme::TEXT_SECONDARY),
                        );
                    } else if !rolled_genres.is_empty() {
                        ui.label(
                            RichText::new(format!("Today's roll: {}", rolled_genres.join(" · ")))
                                .size(12.0)
                                .color(theme::TEXT_MUTED),
                        );
                    }
                });
                ui.add_space(10.0);
            }

            if let Some(ref item) = spotlight {
                render_spotlight_card(app, ui, item, spotlight_label.as_deref(), actions);
                ui.add_space(24.0);
            }

            for (sec_idx, section) in sections.iter().enumerate() {
                if section.items.is_empty() {
                    continue;
                }
                render_section(app, ui, &palette, sec_idx, section, actions);
                ui.add_space(24.0);
            }
        });
}

fn render_mood_chip_bar(
    ui: &mut Ui,
    palette: &AlbumPalette,
    moods: &[MoodCategory],
    active_mood: Option<&str>,
    show_all: &mut bool,
    actions: &mut Vec<UiAction>,
) {
    if *show_all {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(7.0, 7.0);
            if mood_chip(ui, palette, "Fresh Mix", None, active_mood.is_none()).clicked() {
                actions.push(UiAction::SelectExploreMood(None));
            }
            for cat in moods {
                let selected = active_mood == Some(cat.title.as_str());
                let dot = cat.accent_argb.map(argb_to_color32);
                if mood_chip(ui, palette, &cat.title, dot, selected).clicked() {
                    actions.push(UiAction::SelectExploreMood(Some(cat.clone())));
                }
            }
            if theme::pill_button(ui, palette, "Less", false).clicked() {
                *show_all = false;
            }
        });
    } else {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let scroll_w = (ui.available_width() - 96.0).max(160.0);
            ui.allocate_ui_with_layout(
                vec2(scroll_w, 34.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ScrollArea::horizontal()
                        .id_salt("explore_mood_chips_strip")
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 7.0;
                                if mood_chip(ui, palette, "Fresh Mix", None, active_mood.is_none())
                                    .clicked()
                                {
                                    actions.push(UiAction::SelectExploreMood(None));
                                }
                                for cat in moods {
                                    let selected = active_mood == Some(cat.title.as_str());
                                    let dot = cat.accent_argb.map(argb_to_color32);
                                    if mood_chip(ui, palette, &cat.title, dot, selected).clicked() {
                                        actions.push(UiAction::SelectExploreMood(Some(cat.clone())));
                                    }
                                }
                            });
                        });
                },
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = format!("All ({})", moods.len());
                if theme::pill_button(ui, palette, &label, false)
                    .on_hover_text("Expand all moods & genres")
                    .clicked()
                {
                    *show_all = true;
                }
            });
        });
    }
}

fn mood_chip(
    ui: &mut Ui,
    palette: &AlbumPalette,
    label: &str,
    accent_dot: Option<Color32>,
    selected: bool,
) -> egui::Response {
    let font = FontId::proportional(12.2);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, theme::TEXT_PRIMARY);
    let dot_space = if accent_dot.is_some() { 13.0 } else { 0.0 };
    let size = vec2(galley.size().x + 22.0 + dot_space, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

    if ui.is_rect_visible(rect) {
        let hover_t = anim::hover_t(ui.ctx(), resp.id.with(("mc_h", label)), resp.hovered());
        let sel_t = anim::active_t(ui.ctx(), resp.id.with(("mc_s", label)), selected);
        let (base_top, base_bot) = theme::elevated_surface_tones(palette, hover_t);
        let sel_top = theme::blend_rgb(palette.primary_soft, Color32::WHITE, 0.08);
        let sel_bot = theme::blend_rgb(palette.primary_soft, palette.bg_canvas, 0.25);
        let top_fill = theme::blend_rgb(base_top, sel_top, sel_t);
        let bot_fill = theme::blend_rgb(base_bot, sel_bot, sel_t);
        let border_col = if sel_t > 0.01 {
            palette.primary
        } else if let Some(dot) = accent_dot {
            theme::blend_rgb(palette.border_subtle, dot, 0.25 + hover_t * 0.45)
        } else {
            theme::blend_rgb(palette.border_subtle, palette.border_strong, hover_t)
        };
        theme::paint_elevated_surface(
            ui.painter(),
            rect,
            14.0,
            top_fill,
            bot_fill,
            border_col,
            1.0 + sel_t * 0.3,
            (22.0 + sel_t.max(hover_t) * 20.0).round() as u8,
            2.2 + hover_t * 1.4,
        );
        let mut text_x = rect.min.x + 11.0;
        if let Some(dot) = accent_dot {
            ui.painter()
                .circle_filled(pos2(text_x + 3.5, rect.center().y), 3.5, dot);
            text_x += dot_space;
        }
        let fg = theme::lerp_rgba(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, sel_t.max(hover_t));
        ui.painter().galley_with_override_text_color(
            pos2(text_x, rect.center().y - galley.size().y * 0.5),
            galley,
            fg,
        );
    }

    resp
}

fn render_spotlight_card(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    item: &HomeItem,
    label: Option<&str>,
    actions: &mut Vec<UiAction>,
) {
    let global_pal = app.palette();
    let thumb_url = match item {
        HomeItem::Track(t) => t.thumbnail_url.as_deref(),
        HomeItem::Playlist(p) => p.thumbnail_url.as_deref(),
    };
    let card_pal = thumb_url
        .and_then(|u| app.art_cache.palette(u))
        .unwrap_or(global_pal);

    let avail_w = ui.available_width();
    let compact = avail_w < 540.0;
    let art_side: f32 = if compact { 96.0 } else { 132.0 };
    let card_h = (art_side + 36.0).max(if compact { 156.0 } else { 172.0 });
    let (rect, _) = ui.allocate_exact_size(vec2(avail_w, card_h), Sense::hover());

    theme::paint_hero_card_backdrop(ui.painter(), rect, 14.0, &card_pal);
    theme::paint_radial_glow(
        ui.painter(),
        rect,
        pos2(rect.min.x + art_side, rect.center().y),
        avail_w * 0.45,
        card_h * 0.9,
        card_pal.primary_alpha(38),
        Color32::TRANSPARENT,
    );

    let inner = rect.shrink2(vec2(16.0, 14.0));
    let art_y = inner.center().y - art_side * 0.5;
    let art_rect = Rect::from_min_size(pos2(inner.min.x, art_y), Vec2::splat(art_side));
    let seed = match item {
        HomeItem::Track(t) => t.video_id.as_str(),
        HomeItem::Playlist(p) => p.browse_id.as_str(),
    };
    theme::paint_soft_shadow(ui.painter(), art_rect, 10.0, 7.5, 1.1);
    app.art_cache
        .paint_thumbnail(ui, art_rect, thumb_url, CornerRadius::same(10), seed);
    theme::paint_artwork_sheen_border(ui.painter(), art_rect, 10.0);
    ui.painter().rect_stroke(
        art_rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, card_pal.primary_alpha(95)),
        StrokeKind::Inside,
    );

    let text_rect = Rect::from_min_max(
        pos2(art_rect.max.x + 18.0, inner.min.y + 4.0),
        pos2(inner.max.x - 4.0, inner.max.y),
    );
    let mut text_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(text_rect)
            .layout(Layout::top_down(Align::LEFT)),
    );
    text_ui.set_clip_rect(text_rect.intersect(ui.clip_rect()));

    if let Some(eyebrow) = label {
        theme::badge(&mut text_ui, &card_pal, eyebrow, true);
        text_ui.add_space(5.0);
    }

    match item {
        HomeItem::Track(track) => {
            text_ui.add(
                egui::Label::new(
                    RichText::new(&track.title)
                        .size(if compact { 17.0 } else { 21.0 })
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                )
                .truncate(),
            );
            text_ui.add_space(2.0);
            let links = track.artist_links();
            views::clickable_artists_line(
                &mut text_ui,
                &card_pal,
                &links,
                13.0,
                theme::TEXT_SECONDARY,
                actions,
            );
            text_ui.add_space(8.0);
            text_ui.horizontal(|ui| {
                if theme::accent_pill_button(ui, &card_pal, "Play now").clicked() {
                    actions.push(UiAction::PlayTrackWithRadio(track.clone()));
                }
                if theme::pill_button(ui, &card_pal, "Play next", false).clicked() {
                    actions.push(UiAction::PlayNext(track.clone()));
                }
            });
        }
        HomeItem::Playlist(pl) => {
            text_ui.add(
                egui::Label::new(
                    RichText::new(&pl.title)
                        .size(if compact { 17.0 } else { 21.0 })
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                )
                .truncate(),
            );
            if !pl.subtitle.is_empty() {
                text_ui.add_space(2.0);
                text_ui.add(
                    egui::Label::new(
                        RichText::new(&pl.subtitle)
                            .size(13.0)
                            .color(theme::TEXT_SECONDARY),
                    )
                    .truncate(),
                );
            }
            text_ui.add_space(8.0);
            text_ui.horizontal(|ui| {
                if theme::accent_pill_button(ui, &card_pal, "Open collection").clicked() {
                    actions.push(UiAction::OpenPlaylist {
                        summary: pl.clone(),
                        return_to: NavTab::Discover,
                    });
                }
            });
        }
    }
}

fn render_section(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    sec_idx: usize,
    section: &ExploreSection,
    actions: &mut Vec<UiAction>,
) {
    let count_label = format!("{} items", section.items.len());
    theme::section_header(ui, &section.title, Some(&count_label));
    if let Some(ref sub) = section.subtitle {
        ui.add_space(2.0);
        ui.label(RichText::new(sub).size(12.0).color(theme::TEXT_MUTED));
    }
    ui.add_space(10.0);

    match section.kind {
        ExploreSectionKind::TrackGrid => {
            let tracks: Vec<&Track> = section
                .items
                .iter()
                .filter_map(|it| match it {
                    HomeItem::Track(t) => Some(t),
                    HomeItem::Playlist(_) => None,
                })
                .collect();
            let avail_w = ui.available_width();
            let cols = if avail_w >= 680.0 { 2 } else { 1 };
            let gap = 10.0;
            let col_w = ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32).max(220.0);

            for (row_idx, chunk) in tracks.chunks(cols).enumerate() {
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    ui.spacing_mut().item_spacing.x = gap + 4.0;
                    for (c_idx, track) in chunk.iter().enumerate() {
                        render_quick_pick_tile(
                            app,
                            ui,
                            palette,
                            (col_w - 8.0).max(200.0),
                            sec_idx * 100 + row_idx * cols + c_idx,
                            track,
                            actions,
                        );
                    }
                });
                ui.add_space(12.0);
            }
        }
        ExploreSectionKind::Shelf => {
            ScrollArea::horizontal()
                .id_salt(("explore_shelf_v2", sec_idx))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.add_space(7.0);
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            ui.spacing_mut().item_spacing.x = 16.0;
                            for item in &section.items {
                                match item {
                                    HomeItem::Track(track) => {
                                        views::render_track_card(app, ui, track, actions);
                                    }
                                    HomeItem::Playlist(pl) => {
                                        views::render_playlist_card(
                                            app,
                                            ui,
                                            pl,
                                            NavTab::Discover,
                                            actions,
                                        );
                                    }
                                }
                            }
                            ui.add_space(10.0);
                        });
                        ui.add_space(16.0);
                    });
                });
        }
    }
}

fn render_quick_pick_tile(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    width: f32,
    salt: usize,
    track: &Track,
    actions: &mut Vec<UiAction>,
) {
    let is_current = app
        .snapshot
        .current_track
        .as_ref()
        .is_some_and(|c| c.video_id == track.video_id);
    let is_playing = is_current && matches!(app.snapshot.status, PlaybackStatus::Playing);

    let (rect, resp) = ui.allocate_exact_size(vec2(width, 58.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let mut sub_clicked = false;

    if ui.is_rect_visible(rect) {
        let hovered = ui.rect_contains_pointer(rect);
        let pressed = resp.is_pointer_button_down_on();
        let hover_t = anim::hover_t(ui.ctx(), resp.id.with(("qp_h", salt)), hovered);
        let press_t = anim::active_t_with_duration(ui.ctx(), resp.id.with(("qp_p", salt)), pressed, 0.08);
        let active_t = anim::active_t(ui.ctx(), resp.id.with(("qp_a", salt)), is_current);
        let lift_px = (hover_t * 2.5 - press_t * 1.4).max(0.0);
        let draw_rect = rect.translate(vec2(0.0, -lift_px + press_t * 1.0));

        let (base_top, base_bot) = theme::floating_card_tones(palette, hover_t);
        let act_top = theme::blend_rgb(palette.primary_soft, Color32::WHITE, 0.10);
        let act_bot = theme::blend_rgb(palette.primary_soft, palette.bg_canvas, 0.20);
        let top_fill = theme::blend_rgb(base_top, act_top, active_t);
        let bot_fill = theme::blend_rgb(base_bot, act_bot, active_t);
        let rest_border = theme::blend_rgb(palette.border_strong, Color32::WHITE, 0.06);
        let border = if active_t > 0.01 {
            palette.primary
        } else {
            theme::blend_rgb(rest_border, palette.primary, hover_t * 0.65)
        };
        theme::paint_floating_card_surface(
            ui.painter(),
            draw_rect,
            11.0,
            top_fill,
            bot_fill,
            border,
            1.0 + active_t * 0.25,
            (48.0 + hover_t.max(active_t) * 34.0).round() as u8,
            (6.0 + hover_t * 3.0 - press_t * 2.0).max(2.5),
            lift_px,
        );

        let art_rect = Rect::from_min_size(draw_rect.min + vec2(7.0, 7.0), Vec2::splat(44.0));
        theme::paint_soft_shadow(ui.painter(), art_rect, 7.0, 4.0, 1.1);
        app.art_cache.paint_thumbnail(
            ui,
            art_rect,
            track.thumbnail_url.as_deref(),
            CornerRadius::same(7),
            &track.video_id,
        );
        theme::paint_artwork_sheen_border(ui.painter(), art_rect, 7.0);
        if hover_t > 0.02 || is_current {
            let scrim_a = if hover_t > 0.02 {
                (hover_t * 145.0).round() as u8
            } else {
                105
            };
            ui.painter().rect_filled(
                art_rect,
                CornerRadius::same(7),
                Color32::from_black_alpha(scrim_a),
            );
            if is_current && hover_t < 0.35 {
                let eq_r = Rect::from_center_size(art_rect.center(), Vec2::splat(14.0));
                anim::paint_playing_eq(ui, eq_r, palette.primary_hover, is_playing, ("qp_eq", salt));
            } else {
                let icon = if is_playing { Icon::Pause } else { Icon::Play };
                let off = if matches!(icon, Icon::Play) { 1.0 } else { 0.0 };
                icons::paint_icon(
                    ui.painter(),
                    Rect::from_center_size(art_rect.center() + vec2(off, 0.0), Vec2::splat(14.0)),
                    icon,
                    Color32::WHITE,
                );
            }
        }

        let right_reserve = 38.0;
        let text_rect = Rect::from_min_max(
            pos2(art_rect.max.x + 10.0, draw_rect.min.y + 8.0),
            pos2(draw_rect.max.x - right_reserve, draw_rect.max.y - 8.0),
        );
        let mut text_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(text_rect)
                .layout(Layout::top_down(Align::LEFT)),
        );
        text_ui.set_clip_rect(text_rect.intersect(ui.clip_rect()));
        text_ui.spacing_mut().item_spacing.y = 2.0;
        text_ui.add(
            egui::Label::new(
                RichText::new(&track.title)
                    .size(13.0)
                    .strong()
                    .color(if is_current {
                        palette.primary_hover
                    } else {
                        theme::TEXT_PRIMARY
                    }),
            )
            .truncate(),
        );
        let links = track.artist_links();
        if views::clickable_artists_line(
            &mut text_ui,
            palette,
            &links,
            11.5,
            theme::TEXT_SECONDARY,
            actions,
        ) {
            sub_clicked = true;
        }

        let liked = track.like_status == LikeStatus::Liked;
        if liked || hover_t > 0.05 {
            let btn_rect = Rect::from_center_size(
                pos2(draw_rect.max.x - 20.0, draw_rect.center().y),
                Vec2::splat(26.0),
            );
            let mut btn_ui = ui.new_child(egui::UiBuilder::new().max_rect(btn_rect));
            if icons::like_icon_button(
                &mut btn_ui,
                if liked {
                    Icon::ThumbsUpFilled
                } else {
                    Icon::ThumbsUp
                },
                26.0,
                14.0,
                if liked {
                    palette.primary
                } else {
                    theme::TEXT_SECONDARY
                },
                palette.primary_hover,
                None,
                if liked { "Remove Like" } else { "Like song" },
                &track.video_id,
            )
            .clicked()
            {
                sub_clicked = true;
                actions.push(UiAction::RateTrack {
                    video_id: track.video_id.clone(),
                    target: LikeStatus::Liked,
                });
            }
        }
    }

    if resp.clicked() && !sub_clicked {
        if is_current {
            actions.push(UiAction::TogglePlayPause);
        } else {
            actions.push(UiAction::PlayTrackWithRadio(track.clone()));
        }
    }
    resp.context_menu(|ui| views::render_track_context_menu(ui, track, actions));
}

fn argb_to_color32(argb: u32) -> Color32 {
    let r = ((argb >> 16) & 0xFF) as u8;
    let g = ((argb >> 8) & 0xFF) as u8;
    let b = (argb & 0xFF) as u8;
    Color32::from_rgb(r, g, b)
}
