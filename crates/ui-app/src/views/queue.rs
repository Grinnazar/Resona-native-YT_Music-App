use egui::{
    Align, Color32, CornerRadius, CursorIcon, Layout, Rect, RichText, ScrollArea,
    Sense, Stroke, Vec2, pos2, vec2,
};
use ytm_core::PlaybackStatus;

use crate::anim;
use crate::app::{UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::theme;
use crate::views;

/// Toggleable floating 3D Up Next Queue overlay drawer with smooth slide/fade animation,
/// dynamic palette tint, animated equalizer bars, clickable artists, and right-click context menus.
pub fn render(
    app: &mut YtMusicApp,
    ctx: &egui::Context,
    open_t: f32,
    actions: &mut Vec<UiAction>,
) {
    let palette = app.palette();
    let t = open_t.clamp(0.0, 1.0);
    let screen = ctx.content_rect();
    let drawer_w = (screen.width() * 0.34).clamp(250.0, 340.0);
    let dock_h = theme::PLAYER_BAR_HEIGHT + 16.0;
    let panel_h = (screen.height() - dock_h - 14.0).max(200.0);
    let slide_x = (1.0 - t) * (drawer_w + 16.0);
    let panel_pos = pos2(screen.max.x - drawer_w - 10.0 + slide_x, screen.min.y + 10.0);

    egui::Area::new(egui::Id::new("up_next_queue_drawer"))
        .fixed_pos(panel_pos)
        .order(egui::Order::Foreground)
        .constrain(false)
        .fade_in(false)
        .interactable(t > 0.1)
        .show(ctx, |ui| {
            let panel_rect = Rect::from_min_size(panel_pos, vec2(drawer_w, panel_h));
            // Clip above the bottom player dock so the drawer's drop shadow never overlaps the music progress bar.
            let drawer_clip = Rect::from_min_max(
                screen.min,
                pos2(screen.max.x, screen.max.y - dock_h + 2.0),
            );
            ui.set_clip_rect(drawer_clip);
            ui.multiply_opacity(t);
            theme::paint_floating_panel(ui.painter(), panel_rect, 16.0, &palette);

            let inner_rect = panel_rect.shrink2(vec2(14.0, 14.0));
            let mut panel_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(inner_rect)
                    .layout(Layout::top_down(Align::LEFT)),
            );
            panel_ui.set_clip_rect(panel_rect.intersect(screen));
            let ui = &mut panel_ui;
            ui.set_min_size(vec2(
                inner_rect.width().max(180.0),
                inner_rect.height().max(180.0),
            ));

                    // Drawer header
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Up Next")
                                .size(16.5)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.add_space(6.0);
                        theme::badge(
                            ui,
                            &palette,
                            &format!("{}", app.snapshot.queue.len()),
                            false,
                        );

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icons::keycap_icon_button(
                                ui,
                                &palette,
                                Icon::Close,
                                28.0,
                                13.0,
                                false,
                                "Close Queue (Q)",
                            )
                            .clicked()
                            {
                                actions.push(UiAction::ToggleQueueDrawer);
                            }
                            if !app.snapshot.queue.is_empty()
                                && theme::pill_button(ui, &palette, "Clear", false).clicked()
                            {
                                actions.push(UiAction::ClearQueue);
                            }
                        });
                    });

                    ui.add_space(10.0);

            if app.snapshot.queue.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                    icons::paint_icon(ui.painter(), r, Icon::Queue, theme::TEXT_MUTED);
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Your queue is empty")
                            .size(14.5)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Play a song or add tracks to build your Up Next list.")
                            .size(12.5)
                            .color(theme::TEXT_MUTED),
                    );
                });
                return;
            }

            let queue = app.snapshot.queue.clone();
            let current_idx = app.snapshot.queue_index;
            let is_playing_global = matches!(app.snapshot.status, PlaybackStatus::Playing);

            ScrollArea::vertical()
                .id_salt("queue_drawer_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (idx, track) in queue.iter().enumerate() {
                        let is_active = current_idx == Some(idx);
                        let row_h = 54.0;
                        let (rect, resp) = ui.allocate_exact_size(
                            vec2(ui.available_width(), row_h),
                            Sense::click(),
                        );
                        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                        let mut artist_clicked = false;

                        if ui.is_rect_visible(rect) {
                            let hovered = ui.rect_contains_pointer(rect);
                            let hover_t = anim::hover_t(ui.ctx(), resp.id.with("q_h"), hovered);
                            let active_t = anim::active_t(ui.ctx(), resp.id.with("q_a"), is_active);

                            if hover_t > 0.01 && active_t < 0.99 {
                                ui.painter().rect_filled(
                                    rect,
                                    CornerRadius::same(8),
                                    theme::with_alpha(
                                        palette.bg_surface,
                                        (hover_t * (1.0 - active_t) * 230.0).round() as u8,
                                    ),
                                );
                            }
                            if active_t > 0.01 {
                                let act_top = palette.primary_alpha(((34.0 + hover_t * 14.0) * active_t).round() as u8);
                                let act_bot = palette.primary_alpha(((16.0 + hover_t * 10.0) * active_t).round() as u8);
                                theme::paint_rounded_gradient_rect(
                                    ui.painter(),
                                    rect,
                                    8.0,
                                    act_top,
                                    act_top,
                                    act_bot,
                                    Stroke::new(
                                        1.0_f32,
                                        palette.primary_alpha((active_t * 60.0).round() as u8),
                                    ),
                                );
                                let bar_h = (row_h - 20.0) * active_t;
                                let bar = Rect::from_center_size(
                                    pos2(rect.min.x + 1.5, rect.center().y),
                                    vec2(3.0, bar_h.max(2.0)),
                                );
                                ui.painter().rect_filled(
                                    bar,
                                    CornerRadius::same(2),
                                    theme::with_alpha(
                                        palette.primary,
                                        (active_t * 255.0).round() as u8,
                                    ),
                                );
                            }

                            let art_rect = Rect::from_min_size(
                                pos2(rect.min.x + 8.0, rect.min.y + 8.0),
                                Vec2::splat(38.0),
                            );
                            theme::paint_soft_shadow(ui.painter(), art_rect, 6.0, 2.8, 0.9);
                            app.art_cache.paint_thumbnail(
                                ui,
                                art_rect,
                                track.thumbnail_url.as_deref(),
                                CornerRadius::same(6),
                                &track.video_id,
                            );
                            theme::paint_artwork_sheen_border(ui.painter(), art_rect, 6.0);

                            // Focus-gated equalizer overlay on active queue track artwork
                            if active_t > 0.02 {
                                ui.painter().rect_filled(
                                    art_rect,
                                    CornerRadius::same(6),
                                    Color32::from_black_alpha((active_t * 135.0).round() as u8),
                                );
                                let eq_rect =
                                    Rect::from_center_size(art_rect.center(), vec2(15.0, 15.0));
                                anim::paint_playing_eq(
                                    ui,
                                    eq_rect,
                                    theme::with_alpha(
                                        palette.primary_hover,
                                        (active_t * 255.0).round() as u8,
                                    ),
                                    is_playing_global,
                                    ("queue_eq", idx, &track.video_id),
                                );
                            }

                            let dur_w = 42.0;
                            let text_rect = Rect::from_min_max(
                                pos2(art_rect.max.x + 10.0, rect.min.y + 7.0),
                                pos2(rect.max.x - dur_w - 8.0, rect.max.y - 7.0),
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
                                        .color(if is_active {
                                            palette.primary_hover
                                        } else {
                                            theme::TEXT_PRIMARY
                                        }),
                                )
                                .truncate(),
                            );
                            let links = track.artist_links();
                            artist_clicked = views::clickable_artists_line(
                                &mut text_ui,
                                &palette,
                                &links,
                                11.5,
                                theme::TEXT_SECONDARY,
                                actions,
                            );

                            ui.painter().text(
                                pos2(rect.max.x - 8.0, rect.center().y),
                                egui::Align2::RIGHT_CENTER,
                                track.duration_display(),
                                egui::FontId::monospace(11.5),
                                if is_active {
                                    palette.primary_hover
                                } else {
                                    theme::TEXT_MUTED
                                },
                            );
                        }

                        if resp.clicked() && !artist_clicked {
                            actions.push(UiAction::PlayQueueIndex(idx));
                        }

                        resp.context_menu(|ui| {
                            views::render_track_context_menu(ui, track, actions);
                        });
                    }
                });
        });
}
