use egui::{
    Align, Color32, CornerRadius, CursorIcon, Frame, Layout, Margin, Rect, RichText, Sense, Stroke,
    Ui, Vec2, pos2, vec2,
};
use ytm_core::{LikeStatus, PlaybackStatus, RepeatMode, format_ms};

use crate::anim;
use crate::app::{NavTab, UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::progress_bar::{BAR_DOWN, BAR_SIDE, BAR_UP, BarTouch};
use crate::theme::{self, AlbumPalette};
use crate::views;

/// Floating 3D Obsidian Studio bottom player dock with recessed glowing scrub fader,
/// clickable track artists, machined squircle keycaps, rotary Play/Pause dial, and recessed volume fader.
pub fn render(app: &mut YtMusicApp, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
    let palette = app.palette();

    egui::TopBottomPanel::bottom("bottom_player_bar")
        .exact_height(app.player_bar_height() + 16.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(Margin {
                    left: 10,
                    right: 10,
                    top: 6,
                    bottom: 10,
                }),
        )
        .show(ctx, |ui| {
            let dock_rect = ui.available_rect_before_wrap();
            theme::paint_floating_panel(ui.painter(), dock_rect, 16.0, &palette);

            // Subtle ambient album-color wash along the top edge of the floating dock
            let wash_rect = Rect::from_min_size(
                dock_rect.min + vec2(4.0, 2.0),
                vec2((dock_rect.width() - 8.0).max(1.0), 28.0),
            );
            theme::paint_vertical_gradient(
                ui.painter(),
                wash_rect,
                palette.primary_alpha(24),
                Color32::TRANSPARENT,
            );

            // 1. Top-edge recessed glowing interactive scrub bar
            render_scrub_bar(app, ui, &palette, actions);

            // 2. Three-column player controls row (never overflows at 125% / 150% zoom)
            let content_rect = ui.available_rect_before_wrap().shrink2(vec2(16.0, 2.0));
            let total_w = content_rect.width().max(300.0);
            let center_min = 248.0;
            let min_left = if total_w < 680.0 { 170.0 } else { 206.0 };
            let min_right = if total_w < 680.0 { 220.0 } else { 264.0 };
            let mut left_w = (total_w * 0.31).clamp(min_left, 360.0);
            let mut right_w = (total_w * 0.31).clamp(min_right, 360.0);
            let max_sides = (total_w - center_min).max(160.0);
            if left_w + right_w > max_sides {
                let scale = max_sides / (left_w + right_w);
                left_w *= scale;
                right_w *= scale;
            }
            let center_w = (total_w - left_w - right_w).max(0.0);

            let left_rect =
                Rect::from_min_size(content_rect.min, vec2(left_w, content_rect.height()));
            let center_rect = Rect::from_min_size(
                pos2(left_rect.max.x, content_rect.min.y),
                vec2(center_w, content_rect.height()),
            );
            let right_rect = Rect::from_min_size(
                pos2(center_rect.max.x, content_rect.min.y),
                vec2(right_w, content_rect.height()),
            );

            let mut left_ui = ui.new_child(egui::UiBuilder::new().max_rect(left_rect));
            render_left_track_cluster(app, &mut left_ui, &palette, actions);

            let mut center_ui = ui.new_child(egui::UiBuilder::new().max_rect(center_rect));
            render_center_transport(app, &mut center_ui, &palette, actions);

            let mut right_ui = ui.new_child(egui::UiBuilder::new().max_rect(right_rect));
            render_right_tools(app, &mut right_ui, &palette, actions);
        });
}

fn render_scrub_bar(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    actions: &mut Vec<UiAction>,
) {
    let custom_bar = app.settings.custom_progress_bar_enabled;
    let w = ui.available_width();
    let hit_h = if custom_bar { 40.0 } else { 12.0 };
    let (hit_rect, response) = ui.allocate_exact_size(vec2(w, hit_h), Sense::click_and_drag());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);

    let dur_ms = app.snapshot.duration_ms;
    let pos_ms_f64 = app.effective_position_ms_f64();
    let pos_ms = pos_ms_f64.round().max(0.0) as u64;
    let forced_hover = app.demo_scrub_hover && !app.auth_modal.open;
    let hovered = response.hovered() || response.dragged() || forced_hover;

    let bar_h_classic = 5.5;
    // The custom bars paint a little beyond both ends of their rail, but stay on the dock.
    let inset = if custom_bar { BAR_SIDE + 2.0 } else { 12.0 };
    let bar_left = hit_rect.min.x + inset;
    let bar_right = hit_rect.max.x - inset;
    let bar_w = (bar_right - bar_left).max(1.0);

    let mut clicked_frac: Option<f32> = None;
    if dur_ms > 0 {
        if let Some(pointer_pos) = response.interact_pointer_pos() {
            let frac = ((pointer_pos.x - bar_left) / bar_w).clamp(0.0, 1.0);
            let target_ms = (frac as f64 * dur_ms as f64).round() as u64;
            if response.dragged() {
                app.scrub_dragging_ms = Some(target_ms);
            } else if response.drag_stopped() || response.clicked() {
                app.scrub_dragging_ms = None;
                clicked_frac = Some(frac);
                actions.push(UiAction::SeekMs(target_ms));
            }
        } else if response.drag_stopped() {
            if let Some(ms) = app.scrub_dragging_ms.take() {
                actions.push(UiAction::SeekMs(ms));
            }
        }
    }

    if ui.is_rect_visible(hit_rect) {
        let hover_t = if forced_hover {
            1.0
        } else {
            anim::hover_t_with_duration(ui.ctx(), response.id.with("scrub_h"), hovered, 0.14)
        };
        let drag_t = anim::active_t_with_duration(
            ui.ctx(),
            response.id.with("scrub_d"),
            response.dragged(),
            0.10,
        );

        let progress = if dur_ms > 0 {
            (pos_ms_f64 / dur_ms as f64).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };

        let bar_rect = if custom_bar {
            Rect::from_min_max(
                pos2(bar_left, hit_rect.center().y - 10.0),
                pos2(bar_right, hit_rect.center().y + 10.0),
            )
        } else {
            let bar_h = bar_h_classic + hover_t * 1.8;
            Rect::from_min_max(
                pos2(hit_rect.min.x + 8.0, hit_rect.min.y + 1.0),
                pos2(hit_rect.max.x - 8.0, hit_rect.min.y + 1.0 + bar_h),
            )
        };

        let hover_pointer = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|p| hit_rect.expand(8.0).contains(*p));
        let hover_pointer_x = hover_pointer.map(|p| p.x);
        let hover_x_norm = hover_pointer_x
            .map(|px| ((px - bar_rect.min.x) / bar_rect.width().max(1.0)).clamp(0.0, 1.0))
            .unwrap_or(progress);

        if custom_bar {
            app.progress_bar.report_interaction(BarTouch {
                hover: hover_t,
                x: hover_x_norm,
                y: hover_pointer.map_or(0.0, |p| bar_rect.center().y - p.y),
                dragging: response.dragged(),
                clicked: clicked_frac,
            });

            // Paint the unclipped GPU Genre-Adaptive Progress Line on `Order::Middle`
            // (above main scroll content & player dock so leaves/flames/sparks/dust break out
            // freely, while staying cleanly below modals, popups, drawers, and tooltips!)
            if !app.show_artwork_overlay && !app.auth_modal.open {
                let stage_painter = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Middle,
                    egui::Id::new("player_bar_adaptive_progress"),
                ));
                app.progress_bar.paint(
                    &stage_painter,
                    bar_rect,
                    palette,
                    progress,
                    hover_t,
                    hover_x_norm,
                    drag_t,
                    dur_ms > 0,
                    BAR_UP,
                    BAR_DOWN,
                );
            }
        } else {
            let bar_h = bar_rect.height();
            let cr = CornerRadius::same((bar_h * 0.5).round() as u8);
            let buffered_frac = if dur_ms > 0 && app.snapshot.buffered_bytes > 0 {
                let est_total_bytes = ((dur_ms as f32 / 1000.0) * 16_384.0).max(1.0);
                (progress + (app.snapshot.buffered_bytes as f32 / est_total_bytes))
                    .clamp(progress, 1.0)
            } else {
                progress
            };

            let painter = ui.painter();
            theme::paint_studio_well(painter, bar_rect, bar_h * 0.5, palette);

            if buffered_frac > progress + 0.005 {
                let buf_w = (bar_rect.width() * buffered_frac).clamp(0.0, bar_rect.width());
                let buf_rect = Rect::from_min_size(bar_rect.min, vec2(buf_w, bar_h));
                painter.rect_filled(buf_rect, cr, theme::with_alpha(palette.border_strong, 110));
            }

            let fill_w = (bar_rect.width() * progress).clamp(0.0, bar_rect.width());
            if fill_w > 1.0 {
                let fill_rect = Rect::from_min_size(bar_rect.min, vec2(fill_w, bar_h));
                painter.rect_filled(
                    fill_rect.expand(1.5),
                    cr,
                    palette.primary_alpha((44.0 + hover_t * 42.0).round() as u8),
                );
                painter.rect_filled(
                    fill_rect,
                    cr,
                    theme::blend_rgb(palette.primary, palette.primary_hover, hover_t * 0.35),
                );
            }

            if dur_ms > 0 && !app.show_artwork_overlay {
                let overlay = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("player_bar_scrub_overlay"),
                ));
                let cap_x =
                    (bar_rect.min.x + fill_w).clamp(bar_rect.min.x + 3.0, bar_rect.max.x - 3.0);
                let cap_center = pos2(cap_x, bar_rect.center().y);
                theme::paint_fader_cap(
                    &overlay,
                    cap_center,
                    12.5,
                    palette,
                    palette.primary,
                    (hover_t + drag_t * 0.4).clamp(0.0, 1.0),
                );
            }
        }

        // Hover timestamp tooltip pill on `Order::Tooltip` (for both custom & classic scrub bars)
        if dur_ms > 0 && !app.show_artwork_overlay && (hover_t > 0.02 || hovered) {
            let cap_x = (bar_rect.min.x + bar_rect.width() * progress)
                .clamp(bar_rect.min.x + 3.0, bar_rect.max.x - 3.0);
            let tip_mem_id = response.id.with("scrub_tip_mem");
            let tip_state = if hovered {
                let (px, pms) = if let Some(px) = hover_pointer_x {
                    let hf = ((px - bar_rect.min.x) / bar_rect.width().max(1.0)).clamp(0.0, 1.0);
                    let hms = (hf as f64 * dur_ms as f64).round() as u64;
                    (px, hms)
                } else {
                    (cap_x, pos_ms)
                };
                ui.ctx().data_mut(|d| d.insert_temp(tip_mem_id, (px, pms)));
                Some((px, pms))
            } else {
                ui.ctx().data(|d| d.get_temp::<(f32, u64)>(tip_mem_id))
            };

            if let Some((preview_x, preview_ms)) = tip_state {
                let tip_alpha = hover_t.clamp(0.0, 1.0);
                if tip_alpha > 0.02 {
                    let tip_overlay = ui.ctx().layer_painter(egui::LayerId::new(
                        egui::Order::Tooltip,
                        egui::Id::new("player_bar_scrub_tooltip"),
                    ));
                    let tip_text = if custom_bar {
                        format!(
                            "{} · {}",
                            format_ms(preview_ms),
                            app.active_progress_genre().genre_badge()
                        )
                    } else {
                        format_ms(preview_ms)
                    };
                    let tip_font = egui::FontId::monospace(10.8);
                    let tip_galley = tip_overlay.layout_no_wrap(
                        tip_text.clone(),
                        tip_font.clone(),
                        theme::TEXT_PRIMARY,
                    );
                    let pill_w = (tip_galley.size().x + 18.0).max(52.0);
                    let tip_x = preview_x
                        .clamp(bar_rect.left() + pill_w * 0.5, bar_rect.right() - pill_w * 0.5);
                    let lift_y = if custom_bar { 46.0 } else { 24.0 };
                    let slide_y = (1.0 - tip_alpha) * 3.0;
                    let tip_rect = Rect::from_center_size(
                        pos2(tip_x, bar_rect.center().y - lift_y + slide_y),
                        vec2(pill_w, 22.0),
                    );
                    let a_u8 = (tip_alpha * 255.0).round() as u8;
                    let border_col = if custom_bar {
                        app.active_progress_genre().playhead_glow()
                    } else {
                        palette.primary
                    };
                    tip_overlay.rect_filled(
                        tip_rect,
                        CornerRadius::same(7),
                        theme::with_alpha(palette.bg_hover, a_u8),
                    );
                    tip_overlay.rect_stroke(
                        tip_rect,
                        CornerRadius::same(7),
                        Stroke::new(1.0_f32, theme::with_alpha(border_col, a_u8)),
                        egui::StrokeKind::Inside,
                    );
                    tip_overlay.text(
                        tip_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        tip_text,
                        tip_font,
                        theme::with_alpha(theme::TEXT_PRIMARY, a_u8),
                    );
                }
            }
        }
    }
}

fn render_left_track_cluster(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    actions: &mut Vec<UiAction>,
) {
    let Some(track) = app.snapshot.current_track.clone() else {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let (art_rect, _) = ui.allocate_exact_size(Vec2::splat(48.0), Sense::hover());
            icons::paint_art_placeholder(ui.painter(), art_rect, CornerRadius::same(8), "idle");
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("No track playing")
                        .size(13.0)
                        .strong()
                        .color(theme::TEXT_SECONDARY),
                );
                ui.label(
                    RichText::new("Choose a song from Discover or Search")
                        .size(11.5)
                        .color(theme::TEXT_MUTED),
                );
            });
        });
        return;
    };

    let is_playing = matches!(app.snapshot.status, PlaybackStatus::Playing);

    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
        // Clickable 50x50 album artwork opens the immersive full-screen artwork overlay
        // (Karaoke Lyrics remains accessible via the mic button and `L` shortcut).
        let (art_rect, art_resp) = ui.allocate_exact_size(Vec2::splat(50.0), Sense::click());
        let art_resp = art_resp
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("View artwork full screen");

        // Restrained breathing (or real audio-reactive) accent halo/border while playing & focused
        let breath = anim::playing_breath(ui.ctx(), art_resp.id.with("art_breath"), is_playing);
        let reactive = anim::reactive_frame(ui.ctx());
        let art_hover_t = anim::hover_t(ui.ctx(), art_resp.id.with("art_h"), art_resp.hovered());
        let halo_alpha = (22.0 + breath * 30.0 + art_hover_t * 18.0).min(150.0).round() as u8;
        if reactive.active {
            anim::paint_drop_ripples(
                ui.painter(),
                art_rect.center(),
                26.0,
                18.0,
                palette,
                &reactive,
            );
        }
        ui.painter().rect_filled(
            art_rect.expand(1.5 + breath * 1.1),
            CornerRadius::same(10),
            palette.primary_alpha(halo_alpha),
        );
        app.art_cache.paint_thumbnail(
            ui,
            art_rect,
            track.thumbnail_url.as_deref(),
            CornerRadius::same(8),
            &track.video_id,
        );
        let border_alpha = (38.0 + breath * 78.0 + art_hover_t * 50.0).min(210.0).round() as u8;
        ui.painter().rect_stroke(
            art_rect,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, palette.primary_alpha(border_alpha)),
            egui::StrokeKind::Inside,
        );

        if art_hover_t > 0.02 {
            ui.painter().rect_filled(
                art_rect,
                CornerRadius::same(8),
                Color32::from_black_alpha((art_hover_t * 150.0).round() as u8),
            );
            let ir = Rect::from_center_size(
                art_rect.center(),
                Vec2::splat(16.0 + art_hover_t * 2.0),
            );
            icons::paint_icon(
                ui.painter(),
                ir,
                Icon::Expand,
                Color32::from_white_alpha((art_hover_t * 255.0).round() as u8),
            );
        }
        if art_resp.clicked() {
            actions.push(UiAction::OpenArtworkOverlay);
        }

        ui.add_space(10.0);

        // Title (+ compact inline playing equalizer bars) + Clickable Artists (flex width)
        let text_w = (ui.available_width() - 80.0).max(56.0);
        ui.allocate_ui_with_layout(
            vec2(text_w, 46.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.add_space(4.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (eq_slot, _) = ui.allocate_exact_size(vec2(12.0, 14.0), Sense::hover());
                    let eq_rect = Rect::from_center_size(
                        pos2(eq_slot.center().x, eq_slot.center().y + 0.5),
                        vec2(12.0, 12.0),
                    );
                    let eq_color = if is_playing {
                        palette.primary
                    } else {
                        theme::TEXT_MUTED
                    };
                    anim::paint_playing_eq(ui, eq_rect, eq_color, is_playing, "player_bar_eq");
                    ui.add(
                        egui::Label::new(
                            RichText::new(&track.title)
                                .size(13.5)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        )
                        .truncate(),
                    );
                });
                let links = track.artist_links();
                views::clickable_artists_line(
                    ui,
                    palette,
                    &links,
                    12.0,
                    theme::TEXT_SECONDARY,
                    actions,
                );
            },
        );

        // Machined 3D Like / Dislike keycaps matching Stitch
        let liked = track.like_status == LikeStatus::Liked;
        if icons::keycap_icon_button(
            ui,
            palette,
            if liked {
                Icon::ThumbsUpFilled
            } else {
                Icon::ThumbsUp
            },
            28.0,
            14.5,
            liked,
            if liked { "Remove Like" } else { "Like song" },
        )
        .clicked()
        {
            actions.push(UiAction::RateTrack {
                video_id: track.video_id.clone(),
                target: LikeStatus::Liked,
            });
        }

        let disliked = track.like_status == LikeStatus::Disliked;
        if icons::keycap_icon_button(
            ui,
            palette,
            if disliked {
                Icon::ThumbsDownFilled
            } else {
                Icon::ThumbsDown
            },
            28.0,
            14.5,
            disliked,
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
    });
}

fn render_center_transport(
    app: &YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    actions: &mut Vec<UiAction>,
) {
    let is_playing = matches!(app.snapshot.status, PlaybackStatus::Playing);
    let is_buffering = matches!(app.snapshot.status, PlaybackStatus::Buffering);
    let pos_ms = app.effective_position_ms();
    let dur_ms = app.snapshot.duration_ms;

    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.allocate_ui_with_layout(
            vec2(246.0, 48.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 9.0;

                // Shuffle machined squircle keycap
                if icons::keycap_icon_button(
                    ui,
                    palette,
                    Icon::Shuffle,
                    32.0,
                    15.0,
                    app.snapshot.shuffle,
                    if app.snapshot.shuffle {
                        "Shuffle: On"
                    } else {
                        "Shuffle: Off"
                    },
                )
                .clicked()
                {
                    actions.push(UiAction::ToggleShuffle);
                }

                // Prev machined squircle keycap
                if icons::keycap_icon_button(
                    ui,
                    palette,
                    Icon::Prev,
                    34.0,
                    16.0,
                    false,
                    "Previous",
                )
                .clicked()
                {
                    actions.push(UiAction::PrevTrack);
                }

                // Machined rotary Play / Pause dial in recessed well
                if icons::play_circle_button(ui, palette, is_playing, is_buffering, 40.0).clicked()
                {
                    actions.push(UiAction::TogglePlayPause);
                }

                // Next machined squircle keycap
                if icons::keycap_icon_button(
                    ui,
                    palette,
                    Icon::Next,
                    34.0,
                    16.0,
                    false,
                    "Next",
                )
                .clicked()
                {
                    actions.push(UiAction::NextTrack);
                }

                // Repeat machined squircle keycap
                let (rep_icon, rep_tip) = match app.snapshot.repeat {
                    RepeatMode::Off => (Icon::Repeat, "Repeat: Off"),
                    RepeatMode::All => (Icon::Repeat, "Repeat: All"),
                    RepeatMode::One => (Icon::RepeatOne, "Repeat: One"),
                };
                let rep_active = app.snapshot.repeat != RepeatMode::Off;
                if icons::keycap_icon_button(
                    ui,
                    palette,
                    rep_icon,
                    32.0,
                    15.0,
                    rep_active,
                    rep_tip,
                )
                .clicked()
                {
                    actions.push(UiAction::CycleRepeat);
                }
            },
        );

        let time_text = if dur_ms > 0 {
            format!("{} / {}", format_ms(pos_ms), format_ms(dur_ms))
        } else {
            "0:00 / --:--".to_owned()
        };
        ui.label(
            RichText::new(time_text)
                .size(11.5)
                .monospace()
                .color(theme::TEXT_MUTED),
        );
    });
}

fn render_right_tools(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    actions: &mut Vec<UiAction>,
) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 7.0;

        // Custom interactive volume slider with expanding thumb & live `%` tooltip
        let vol = if app.snapshot.muted {
            0.0
        } else {
            app.snapshot.volume
        };
        if let Some(new_vol) = render_volume_slider(ui, palette, vol) {
            actions.push(UiAction::SetVolume(new_vol));
        }

        // Mute / Volume machined keycap
        let vol_icon = if app.snapshot.muted || app.snapshot.volume <= 0.005 {
            Icon::VolumeMute
        } else if app.snapshot.volume < 0.45 {
            Icon::VolumeLow
        } else {
            Icon::VolumeHigh
        };
        if icons::keycap_icon_button(
            ui,
            palette,
            vol_icon,
            32.0,
            15.5,
            app.snapshot.muted,
            if app.snapshot.muted { "Unmute" } else { "Mute" },
        )
        .clicked()
        {
            actions.push(UiAction::ToggleMute);
        }

        // Audio output device picker machined keycap
        let out_open = app.show_output_picker;
        let out_custom = app.snapshot.output_device_id.is_some();
        let out_tip = if out_open {
            String::new()
        } else {
            format!("Audio output: {}", app.active_output_device_label())
        };
        let out_resp = icons::keycap_icon_button(
            ui,
            palette,
            Icon::AudioOutput,
            32.0,
            15.5,
            out_open || out_custom,
            &out_tip,
        );
        app.output_button_rect = Some(out_resp.rect);
        if out_resp.clicked() {
            actions.push(UiAction::ToggleOutputPicker);
        }

        // Queue drawer machined keycap
        if icons::keycap_icon_button(
            ui,
            palette,
            Icon::Queue,
            32.0,
            16.0,
            app.show_queue_drawer,
            "Up Next Queue (Q)",
        )
        .clicked()
        {
            actions.push(UiAction::ToggleQueueDrawer);
        }

        // Karaoke lyrics machined keycap
        let karaoke_open = app.active_tab == NavTab::Karaoke || app.show_karaoke_panel;
        if icons::keycap_icon_button(
            ui,
            palette,
            Icon::Microphone,
            32.0,
            16.0,
            karaoke_open,
            "Karaoke Lyrics (L)",
        )
        .clicked()
        {
            actions.push(UiAction::ToggleKaraokePanel);
        }
    });
}

fn render_volume_slider(ui: &mut Ui, palette: &AlbumPalette, value: f32) -> Option<f32> {
    // Leaves room for Mute (32) + Output (32) + Queue (32) + Karaoke (32) + 4×7px spacing = 156px.
    let slider_w = (ui.available_width() - 160.0).clamp(54.0, 96.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(slider_w, 24.0), Sense::click_and_drag());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

    let mut changed = None;
    if (resp.clicked() || resp.dragged()) && rect.width() > 0.0 {
        if let Some(pos) = resp.interact_pointer_pos() {
            let v = ((pos.x - rect.min.x) / rect.width()).clamp(0.0, 1.0);
            changed = Some(v);
        }
    }

    let display = changed.unwrap_or(value).clamp(0.0, 1.0);
    let active = resp.hovered() || resp.dragged();

    if ui.is_rect_visible(rect) {
        let hover_t = anim::hover_t_with_duration(ui.ctx(), resp.id.with("vol_hover"), active, 0.13);
        let drag_t =
            anim::active_t_with_duration(ui.ctx(), resp.id.with("vol_drag"), resp.dragged(), 0.10);
        let track_h = 6.5;
        let track = Rect::from_center_size(rect.center(), vec2(slider_w, track_h));
        let r = track_h * 0.5;
        let cr = CornerRadius::same(r.round() as u8);

        // Recessed hardware fader groove
        theme::paint_studio_well(ui.painter(), track, r, palette);

        // Glowing accent fill inside recessed groove
        let fill_w = (slider_w * display).clamp(0.0, slider_w);
        if fill_w > 1.5 {
            let fill_rect = Rect::from_min_size(
                track.min + vec2(1.0, 1.5),
                vec2((fill_w - 2.0).max(1.0), (track_h - 3.0).max(2.0)),
            );
            ui.painter().rect_filled(
                fill_rect.expand(1.2),
                cr,
                palette.primary_alpha((48.0 + hover_t * 48.0).round() as u8),
            );
            ui.painter().rect_filled(fill_rect, cr, palette.primary);
        }

        // Machined vertical metallic fader cap (always visible, brightens on hover/drag)
        let cap_x = (track.min.x + fill_w).clamp(track.min.x + 3.0, track.max.x - 3.0);
        let thumb_pos = pos2(cap_x, track.center().y);
        theme::paint_fader_cap(
            ui.painter(),
            thumb_pos,
            12.0,
            palette,
            palette.primary,
            (hover_t + drag_t * 0.4).clamp(0.0, 1.0),
        );

        if hover_t > 0.02 {
            // Smoothly fading live `%` tooltip directly above thumb on hover/drag
            let tip_alpha = hover_t.clamp(0.0, 1.0);
            let a_u8 = (tip_alpha * 255.0).round() as u8;
            let pct = (display * 100.0).round() as u32;
            let tip_x = cap_x.clamp(track.min.x + 18.0, track.max.x - 18.0);
            let slide_y = (1.0 - tip_alpha) * 2.5;
            let tip_rect = Rect::from_center_size(
                pos2(tip_x, track.min.y - 18.0 + slide_y),
                vec2(42.0, 20.0),
            );
            let overlay = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                egui::Id::new("volume_hover_tip"),
            ));
            overlay.rect_filled(
                tip_rect,
                CornerRadius::same(6),
                theme::with_alpha(palette.bg_hover, a_u8),
            );
            overlay.rect_stroke(
                tip_rect,
                CornerRadius::same(6),
                Stroke::new(1.0_f32, theme::with_alpha(palette.primary, a_u8)),
                egui::StrokeKind::Inside,
            );
            overlay.text(
                tip_rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("{pct}%"),
                egui::FontId::monospace(10.8),
                theme::with_alpha(theme::TEXT_PRIMARY, a_u8),
            );
        }
    }

    changed
}
