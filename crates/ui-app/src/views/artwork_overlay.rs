use egui::{
    Align, Color32, CornerRadius, CursorIcon, Frame, Id, Layout, Margin, Order, Rect, RichText,
    Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};
use ytm_core::{LikeStatus, PlaybackStatus, format_ms};

use crate::anim;
use crate::app::{UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::theme::{self, AlbumPalette};
use crate::views;

/// Immersive in-window full-screen song artwork overlay with crisp on-demand high-res cover art,
/// reactive ambient stage, minimal metadata, and compact playback/scrub controls.
pub fn render(app: &mut YtMusicApp, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
    let Some(track) = app.snapshot.current_track.clone() else {
        app.show_artwork_overlay = false;
        return;
    };

    let palette = app.palette();
    let screen = ctx.content_rect();
    let is_playing = matches!(app.snapshot.status, PlaybackStatus::Playing);
    let is_buffering = matches!(app.snapshot.status, PlaybackStatus::Buffering);
    let reactive = anim::reactive_frame(ctx);
    let now_t = anim::anim_time(ctx);

    let mut content_rect_hit = Rect::NOTHING;

    egui::Area::new(Id::new("artwork_fullscreen_overlay"))
        .fixed_pos(screen.min)
        .order(Order::Foreground)
        .fade_in(false)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            ui.set_max_size(screen.size());

            // Absorb pointer events behind the overlay and detect backdrop clicks.
            let backdrop_resp =
                ui.interact(screen, Id::new("artwork_overlay_backdrop"), Sense::click());

            let painter = ui.painter();
            let base_bg = theme::blend_rgb(palette.bg_canvas, Color32::BLACK, 0.34);
            painter.rect_filled(screen, CornerRadius::ZERO, base_bg);

            // Dual atmospheric radial glows modulated by music-reactive energy when active.
            let boost = if reactive.active {
                (reactive.bass * 0.65 + reactive.rms * 0.35 + reactive.drop_flash * 0.55)
                    * reactive.intensity
            } else {
                0.0
            };
            let heat = if reactive.active {
                reactive.heat * reactive.intensity
            } else {
                0.0
            };
            let cx = screen.center().x;
            let cy = screen.min.y + screen.height() * 0.43;
            theme::paint_radial_glow(
                painter,
                screen,
                pos2(cx - screen.width() * 0.08, cy),
                screen.width() * (0.42 + boost * 0.08),
                screen.height() * (0.46 + boost * 0.10),
                palette.primary_alpha((48.0 + boost * 42.0).clamp(16.0, 145.0) as u8),
                Color32::TRANSPARENT,
            );
            theme::paint_radial_glow(
                painter,
                screen,
                pos2(cx + screen.width() * 0.12, cy + screen.height() * 0.04),
                screen.width() * (0.34 + heat * 0.09),
                screen.height() * (0.38 + heat * 0.10),
                palette.secondary_alpha((32.0 + heat * 36.0 + boost * 18.0).clamp(12.0, 120.0) as u8),
                Color32::TRANSPARENT,
            );

            // Top-right close button
            let close_pos = pos2(screen.max.x - 42.0, screen.min.y + 34.0);
            let close_rect = Rect::from_center_size(close_pos, Vec2::splat(36.0));
            let mut close_ui = ui.new_child(egui::UiBuilder::new().max_rect(close_rect));
            if icons::icon_button(
                &mut close_ui,
                Icon::Close,
                36.0,
                16.0,
                theme::TEXT_SECONDARY,
                theme::TEXT_PRIMARY,
                Some(theme::with_alpha(palette.bg_surface, 210)),
                "Close artwork (Esc)",
            )
            .clicked()
            {
                actions.push(UiAction::CloseArtworkOverlay);
            }

            // Centered stage: large artwork + spectrum + minimal title/artist + scrub + transport
            let show_spectrum = reactive.active;
            let chrome_reserve = if show_spectrum { 276.0 } else { 228.0 };
            let max_art_h = (screen.height() - chrome_reserve).clamp(160.0, 420.0);
            let max_art_w = (screen.width() - 120.0).clamp(160.0, 420.0);
            let base_side = max_art_h.min(max_art_w);
            let stage_w = (screen.width() - 64.0).clamp(280.0, 560.0);
            let total_h = base_side + if show_spectrum { 218.0 } else { 174.0 };
            let top_y = (screen.center().y - total_h * 0.50).max(screen.min.y + 36.0);
            let stage_rect = Rect::from_min_size(
                pos2(screen.center().x - stage_w * 0.5, top_y),
                vec2(stage_w, total_h.min(screen.height() - 48.0)),
            );
            content_rect_hit = stage_rect.expand(16.0);

            let mut stage_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(stage_rect)
                    .layout(Layout::top_down(Align::Center)),
            );
            Frame::new().inner_margin(Margin::ZERO).show(&mut stage_ui, |ui| {
                // Artwork slot (pulse-scaled gently on bass hits when reactive is active)
                let (slot_rect, _) = ui.allocate_exact_size(Vec2::splat(base_side), Sense::hover());
                let bounce = if reactive.active {
                    (1.0 + (reactive.bass * 0.028 + reactive.drop_flash * 0.022)
                        * reactive.intensity)
                        .clamp(1.0, 1.06)
                } else {
                    1.0
                };
                let art_side = base_side * bounce;
                let art_rect = Rect::from_center_size(slot_rect.center(), Vec2::splat(art_side));
                let center = art_rect.center();

                // Reactive halo, drop ripples, and hot-section orbiting sparks behind artwork
                if reactive.active {
                    theme::paint_radial_glow(
                        ui.painter(),
                        art_rect.expand(art_side * 0.48),
                        center,
                        art_side * (0.72 + boost * 0.14),
                        art_side * (0.72 + boost * 0.14),
                        palette.primary_alpha((54.0 + boost * 62.0).clamp(20.0, 175.0) as u8),
                        Color32::TRANSPARENT,
                    );
                    anim::paint_drop_ripples(
                        ui.painter(),
                        center,
                        art_side * 0.54,
                        art_side * 0.36,
                        &palette,
                        &reactive,
                    );
                    anim::paint_hot_aura_sparks(
                        ui.painter(),
                        center,
                        art_side * 0.54,
                        now_t,
                        &palette,
                        &reactive,
                    );
                } else {
                    let breath = anim::playing_breath(
                        ui.ctx(),
                        ui.id().with("overlay_art_breath"),
                        is_playing,
                    );
                    theme::paint_radial_glow(
                        ui.painter(),
                        art_rect.expand(64.0),
                        center,
                        art_side * (0.66 + breath * 0.04),
                        art_side * (0.66 + breath * 0.04),
                        palette.primary_alpha((34.0 + breath * 26.0).round() as u8),
                        Color32::TRANSPARENT,
                    );
                }

                // Soft grounded shadow
                ui.painter().rect_filled(
                    art_rect.translate(vec2(0.0, 12.0)).expand(4.0),
                    CornerRadius::same(20),
                    Color32::from_black_alpha(135),
                );
                // High-res artwork (cached thumbnail renders immediately while hi-res loads)
                app.art_cache.paint_hires_artwork(
                    ui,
                    art_rect,
                    track.thumbnail_url.as_deref(),
                    CornerRadius::same(16),
                    &track.video_id,
                );
                let border_a = if reactive.active {
                    (64.0 + boost * 96.0).clamp(40.0, 210.0) as u8
                } else {
                    68
                };
                ui.painter().rect_stroke(
                    art_rect,
                    CornerRadius::same(16),
                    Stroke::new(1.2_f32, palette.primary_alpha(border_a)),
                    StrokeKind::Inside,
                );

                // Symmetric reactive spectrum bar stage
                if show_spectrum {
                    ui.add_space(26.0);
                    let spec_w = base_side.min(360.0);
                    let (spec_rect, _) =
                        ui.allocate_exact_size(vec2(spec_w, 26.0), Sense::hover());
                    anim::paint_reactive_spectrum(
                        ui.painter(),
                        spec_rect,
                        now_t,
                        &palette,
                        &reactive,
                        24,
                    );
                    ui.add_space(10.0);
                } else {
                    ui.add_space(24.0);
                }

                // Title
                ui.add(
                    egui::Label::new(
                        RichText::new(&track.title)
                            .size(21.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    )
                    .truncate(),
                );
                ui.add_space(3.0);

                // Clickable artist line (centered)
                let links = track.artist_links();
                let artist_text = track.artists_display();
                let est_w = (artist_text.chars().count() as f32 * 7.6 + 16.0).min(stage_w - 24.0);
                let before_len = actions.len();
                ui.allocate_ui_with_layout(
                    vec2(est_w, 20.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        views::clickable_artists_line(
                            ui,
                            &palette,
                            &links,
                            13.5,
                            theme::TEXT_SECONDARY,
                            actions,
                        );
                    },
                );
                if actions[before_len..]
                    .iter()
                    .any(|a| matches!(a, UiAction::OpenArtist { .. }))
                {
                    actions.push(UiAction::CloseArtworkOverlay);
                }

                if let Some(ref album) = track.album {
                    if !album.is_empty() {
                        ui.add_space(1.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(album).size(11.8).color(theme::TEXT_MUTED),
                            )
                            .truncate(),
                        );
                    }
                }

                ui.add_space(14.0);
                render_compact_scrub(app, ui, &palette, (stage_w - 24.0).min(440.0), actions);
                ui.add_space(10.0);

                // Compact transport row: Like · Prev · Play/Pause · Next · Dislike
                ui.allocate_ui_with_layout(
                    vec2(232.0, 46.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let liked = track.like_status == LikeStatus::Liked;
                        if icons::like_icon_button(
                            ui,
                            if liked {
                                Icon::ThumbsUpFilled
                            } else {
                                Icon::ThumbsUp
                            },
                            32.0,
                            16.0,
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
                            actions.push(UiAction::RateTrack {
                                video_id: track.video_id.clone(),
                                target: LikeStatus::Liked,
                            });
                        }

                        if icons::icon_button(
                            ui,
                            Icon::Prev,
                            34.0,
                            17.0,
                            theme::TEXT_PRIMARY,
                            Color32::WHITE,
                            None,
                            "Previous",
                        )
                        .clicked()
                        {
                            actions.push(UiAction::PrevTrack);
                        }

                        if icons::play_circle_button(ui, &palette, is_playing, is_buffering, 44.0)
                            .clicked()
                        {
                            actions.push(UiAction::TogglePlayPause);
                        }

                        if icons::icon_button(
                            ui,
                            Icon::Next,
                            34.0,
                            17.0,
                            theme::TEXT_PRIMARY,
                            Color32::WHITE,
                            None,
                            "Next",
                        )
                        .clicked()
                        {
                            actions.push(UiAction::NextTrack);
                        }

                        let disliked = track.like_status == LikeStatus::Disliked;
                        if icons::icon_button(
                            ui,
                            if disliked {
                                Icon::ThumbsDownFilled
                            } else {
                                Icon::ThumbsDown
                            },
                            32.0,
                            16.0,
                            if disliked {
                                palette.primary
                            } else {
                                theme::TEXT_SECONDARY
                            },
                            theme::TEXT_PRIMARY,
                            None,
                            if disliked {
                                "Remove Dislike"
                            } else {
                                "Dislike song"
                            },
                        )
                        .clicked()
                        {
                            actions.push(UiAction::RateTrack {
                                video_id: track.video_id.clone(),
                                target: LikeStatus::Disliked,
                            });
                        }
                    },
                );
            });

            if backdrop_resp.clicked() {
                if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                    if !content_rect_hit.contains(pos) && !close_rect.expand(4.0).contains(pos) {
                        actions.push(UiAction::CloseArtworkOverlay);
                    }
                }
            }
        });
}

fn render_compact_scrub(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    width: f32,
    actions: &mut Vec<UiAction>,
) {
    let dur_ms = app.snapshot.duration_ms;
    let pos_ms_f64 = app.effective_position_ms_f64();
    let pos_ms = pos_ms_f64.round().max(0.0) as u64;
    let progress = if dur_ms > 0 {
        (pos_ms_f64 / dur_ms as f64).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    ui.allocate_ui_with_layout(
        vec2(width, 20.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.label(
                RichText::new(format_ms(pos_ms))
                    .size(11.0)
                    .monospace()
                    .color(theme::TEXT_MUTED),
            );
            let bar_w = (ui.available_width() - 48.0).max(80.0);
            let (rect, resp) =
                ui.allocate_exact_size(vec2(bar_w, 16.0), Sense::click_and_drag());
            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
            if dur_ms > 0 {
                if let Some(ptr) = resp.interact_pointer_pos() {
                    let frac = ((ptr.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
                    let target = (frac as f64 * dur_ms as f64).round() as u64;
                    if resp.dragged() {
                        app.scrub_dragging_ms = Some(target);
                    } else if resp.drag_stopped() || resp.clicked() {
                        app.scrub_dragging_ms = None;
                        actions.push(UiAction::SeekMs(target));
                    }
                } else if resp.drag_stopped() {
                    if let Some(ms) = app.scrub_dragging_ms.take() {
                        actions.push(UiAction::SeekMs(ms));
                    }
                }
            }
            let hover_t = anim::hover_t(
                ui.ctx(),
                resp.id.with("ov_scrub_h"),
                resp.hovered() || resp.dragged(),
            );
            let h = 4.0 + hover_t * 2.0;
            let rail = Rect::from_center_size(rect.center(), vec2(bar_w, h));
            let cr = CornerRadius::same(3);
            ui.painter().rect_filled(rail, cr, palette.border_strong);
            let fill_w = bar_w * progress;
            if fill_w > 0.0 {
                ui.painter().rect_filled(
                    Rect::from_min_size(rail.min, vec2(fill_w, h)),
                    cr,
                    palette.primary,
                );
            }
            if hover_t > 0.02 && dur_ms > 0 {
                let thumb = pos2(rail.min.x + fill_w, rail.center().y);
                ui.painter()
                    .circle_filled(thumb, 5.5 * hover_t, Color32::WHITE);
            }

            let dur_label = if dur_ms > 0 {
                format_ms(dur_ms)
            } else {
                "--:--".to_owned()
            };
            ui.label(
                RichText::new(dur_label)
                    .size(11.0)
                    .monospace()
                    .color(theme::TEXT_MUTED),
            );
        },
    );
}
