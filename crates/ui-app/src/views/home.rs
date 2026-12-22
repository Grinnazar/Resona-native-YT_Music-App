use egui::{
    Align, Align2, CursorIcon, FontId, Frame, Layout, Margin, Rect, RichText, ScrollArea, Sense,
    Stroke, Ui, pos2, vec2,
};
use ytm_core::HomeItem;

use crate::anim;
use crate::app::{DiscoverMode, NavTab, UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::theme::{self, AlbumPalette};
use crate::views;

/// Discover view with browser-style nav buttons, Home / Explore switcher, Refresh, and interactive shelves.
pub fn render(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();

    Frame::new()
        .inner_margin(Margin::symmetric(28, 20))
        .show(ui, |ui| {
            // Top bar: Back/Forward + title + Home/Explore pill switcher + Refresh button
            ui.horizontal(|ui| {
                views::render_nav_history_buttons(app, ui, actions);
                ui.add_space(10.0);

                ui.label(
                    RichText::new("Discover")
                        .size(25.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );

                ui.add_space(14.0);

                // Recessed 3D segmented Home / Explore switcher with glowing active dot
                render_discover_mode_switch(ui, &palette, app.discover_mode, actions);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if app.discover_mode == DiscoverMode::Explore {
                        if theme::clean_pill_button(ui, &palette, "Shuffle")
                            .on_hover_text("Roll fresh genres, moods & songs")
                            .clicked()
                        {
                            actions.push(UiAction::RefreshDiscover);
                        }
                    } else if icons::icon_button(
                        ui,
                        Icon::Refresh,
                        32.0,
                        16.0,
                        theme::TEXT_SECONDARY,
                        palette.primary_hover,
                        None,
                        "Refresh feed",
                    )
                    .clicked()
                    {
                        actions.push(UiAction::RefreshDiscover);
                    }
                });
            });

            ui.add_space(16.0);

            if app.discover_mode == DiscoverMode::Explore {
                views::explore::render(app, ui, actions);
                return;
            }

            let loading = app.home_loading;
            let loading_more = app.home_loading_more;
            let error = app.home_error.clone();
            let sections = app.home_feed.sections.clone();
            let has_more = app.home_feed.continuation.is_some();

            if let Some(err) = error {
                views::render_error_banner(
                    ui,
                    &palette,
                    &format!("Couldn't load feed: {err}"),
                    || actions.push(UiAction::RefreshDiscover),
                );
                ui.add_space(12.0);
            }

            if loading && sections.is_empty() {
                ui.add_space(32.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Loading recommendations from YouTube Music…")
                            .size(14.0)
                            .color(theme::TEXT_SECONDARY),
                    );
                });
                return;
            }

            if sections.is_empty() {
                ui.add_space(32.0);
                ui.label(
                    RichText::new("No items available yet. Press Refresh to try again.")
                        .size(14.0)
                        .color(theme::TEXT_MUTED),
                );
                return;
            }

            ScrollArea::vertical()
                .id_salt(("discover_scroll", app.discover_mode as u8))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (sec_idx, section) in sections.iter().enumerate() {
                        if section.items.is_empty() {
                            continue;
                        }
                        let count_label = format!("{} items", section.items.len());
                        theme::section_header(ui, &section.title, Some(&count_label));
                        ui.add_space(10.0);

                        ScrollArea::horizontal()
                            .id_salt(("discover_shelf", app.discover_mode as u8, sec_idx))
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 14.0;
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
                                });
                            });

                        ui.add_space(24.0);
                    }

                    if has_more {
                        ui.vertical_centered(|ui| {
                            if loading_more {
                                ui.spinner();
                            } else if theme::pill_button(
                                ui,
                                &palette,
                                "Load more recommendations",
                                false,
                            )
                            .clicked()
                            {
                                actions.push(UiAction::LoadMoreDiscover);
                            }
                        });
                        ui.add_space(20.0);
                    }
                });
        });
}

fn render_discover_mode_switch(
    ui: &mut Ui,
    palette: &AlbumPalette,
    current: DiscoverMode,
    actions: &mut Vec<UiAction>,
) {
    let seg_w = 78.0;
    let seg_h = 26.0;
    let pad = 3.0;
    let gap = 3.0;
    let total_w = pad * 2.0 + seg_w * 2.0 + gap;
    let total_h = pad * 2.0 + seg_h;

    let (rail_rect, _) = ui.allocate_exact_size(vec2(total_w, total_h), Sense::hover());
    if ui.is_rect_visible(rail_rect) {
        theme::paint_recessed_well(ui.painter(), rail_rect, 10.0, palette);
    }

    let modes = [(DiscoverMode::Home, "Home"), (DiscoverMode::Explore, "Explore")];
    for (idx, (mode, label)) in modes.into_iter().enumerate() {
        let x = rail_rect.min.x + pad + idx as f32 * (seg_w + gap);
        let seg_rect = Rect::from_min_size(pos2(x, rail_rect.min.y + pad), vec2(seg_w, seg_h));
        let resp = ui
            .interact(seg_rect, ui.id().with(("disc_mode_seg", idx)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let active = current == mode;

        if ui.is_rect_visible(seg_rect) {
            let hover_t = anim::hover_t(ui.ctx(), resp.id.with("dm_h"), resp.hovered());
            let active_t = anim::active_t(ui.ctx(), resp.id.with("dm_a"), active);

            if active_t > 0.01 {
                let top = theme::blend_rgb(palette.bg_surface, palette.bg_hover, active_t);
                let bot = theme::blend_rgb(palette.bg_sidebar, palette.bg_surface, active_t);
                let border = theme::with_alpha(
                    theme::blend_rgb(palette.border_strong, theme::ACTION_BRIGHT, 0.55),
                    (active_t * 215.0).round() as u8,
                );
                theme::paint_rounded_gradient_rect(
                    ui.painter(),
                    seg_rect,
                    7.0,
                    top,
                    top,
                    bot,
                    Stroke::new(1.0_f32, border),
                );
                theme::paint_top_specular_line(
                    ui.painter(),
                    seg_rect,
                    7.0,
                    (active_t * 64.0).round() as u8,
                );
                // Glowing active indicator dot
                let dot_pos = pos2(seg_rect.min.x + 14.0, seg_rect.center().y);
                ui.painter().circle_filled(
                    dot_pos,
                    4.5,
                    palette.primary_alpha((active_t * 95.0).round() as u8),
                );
                ui.painter().circle_filled(
                    dot_pos,
                    2.6,
                    theme::with_alpha(palette.primary, (active_t * 255.0).round() as u8),
                );
            } else if hover_t > 0.01 {
                ui.painter().rect_filled(
                    seg_rect,
                    egui::CornerRadius::same(7),
                    theme::with_alpha(palette.bg_hover, (hover_t * 140.0).round() as u8),
                );
            }

            let fg = theme::lerp_rgba(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, active_t.max(hover_t));
            let text_x = if active_t > 0.2 {
                seg_rect.center().x + 5.0
            } else {
                seg_rect.center().x
            };
            ui.painter().text(
                pos2(text_x, seg_rect.center().y),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(12.2),
                fg,
            );
        }

        if resp.clicked() && !active {
            actions.push(UiAction::SwitchDiscover(mode));
        }
    }
}
