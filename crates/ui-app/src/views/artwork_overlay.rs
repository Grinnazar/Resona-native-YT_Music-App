use egui::{
    Align, Color32, CornerRadius, CursorIcon, FontId, Frame, Id, Layout, Margin, Order, Rect,
    RichText, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, Vec2, WidgetText, pos2, vec2,
};
use ytm_core::{ArtistRef, LikeStatus, PlaybackStatus, format_ms};

use crate::anim;
use crate::app::{UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::progress_bar::{BAR_DOWN, BAR_SIDE, BAR_UP, BarTouch};
use crate::theme::{self, AlbumPalette};
use crate::views;

#[derive(Debug, Clone, Copy)]
struct StageLayout {
    base_side: f32,
    stage_rect: Rect,
    #[cfg_attr(not(test), allow(dead_code))]
    top_pad: f32,
    #[cfg_attr(not(test), allow(dead_code))]
    bottom_pad: f32,
    #[cfg_attr(not(test), allow(dead_code))]
    chrome_h: f32,
    title_size: f32,
    spec_h: f32,
    gap_art_to_spec: f32,
    gap_spec_to_title: f32,
    gap_art_to_title: f32,
    gap_title_to_artist: f32,
    gap_artist_to_album: f32,
    gap_meta_to_scrub: f32,
    deck_pad_y: f32,
    scrub_h: f32,
    transport_h: f32,
}

const ART_MAX_SIDE: f32 = 340.0;
const ART_MIN_SIDE: f32 = 80.0;
const SCRUB_ROW_HEIGHT: f32 = 26.0;
/// The custom progress bar needs room for splashes, sparks and leaves.
const CUSTOM_SCRUB_ROW_HEIGHT: f32 = 46.0;
const COMPACT_SCRUB_ROW_HEIGHT: f32 = 38.0;
const TRANSPORT_ROW_HEIGHT: f32 = 54.0;
const VOLUME_ROW_HEIGHT: f32 = 30.0;
const DECK_PAD_Y: f32 = 16.0;
const DECK_GAP_SCRUB_TO_TRANSPORT: f32 = 14.0;
const DECK_GAP_TRANSPORT_TO_VOLUME: f32 = 12.0;
const TRANSPORT_BTN_RATE: f32 = 36.0;
const TRANSPORT_BTN_SKIP: f32 = 38.0;
const TRANSPORT_BTN_PLAY: f32 = 46.0;
const TRANSPORT_BTN_GAP: f32 = 12.0;
const TRANSPORT_ROW_WIDTH: f32 = TRANSPORT_BTN_RATE * 2.0
    + TRANSPORT_BTN_SKIP * 2.0
    + (TRANSPORT_BTN_PLAY + 8.0)
    + TRANSPORT_BTN_GAP * 4.0;

fn compute_stage_layout(
    screen: Rect,
    show_spectrum: bool,
    has_album: bool,
    title_h: f32,
    artist_h: f32,
    album_h: f32,
    scrub_h: f32,
) -> StageLayout {
    let compact = screen.height() < 560.0;
    let title_size = if compact { 18.0 } else { 21.0 };
    let spec_h = if compact { 18.0 } else { 26.0 };
    let gap_art_to_spec = if compact { 14.0 } else { 32.0 };
    let gap_spec_to_title = if compact { 8.0 } else { 16.0 };
    let gap_art_to_title = if compact { 14.0 } else { 26.0 };
    let gap_title_to_artist = if compact { 3.0 } else { 6.0 };
    let gap_artist_to_album = if compact { 2.0 } else { 4.0 };
    let gap_meta_to_scrub = if compact { 10.0 } else { 20.0 };
    let deck_pad_y = if compact { 10.0 } else { DECK_PAD_Y };
    let scrub_h = if compact { scrub_h.min(COMPACT_SCRUB_ROW_HEIGHT) } else { scrub_h };

    // Exact height below the artwork slot (stage_ui uses item_spacing.y = 0.0).
    let mut chrome_h = if show_spectrum {
        gap_art_to_spec + spec_h + gap_spec_to_title
    } else {
        gap_art_to_title
    };
    chrome_h += title_h + gap_title_to_artist + artist_h;
    if has_album {
        chrome_h += gap_artist_to_album + album_h;
    }
    let deck_h = deck_pad_y * 2.0
        + scrub_h
        + DECK_GAP_SCRUB_TO_TRANSPORT
        + TRANSPORT_ROW_HEIGHT
        + DECK_GAP_TRANSPORT_TO_VOLUME
        + VOLUME_ROW_HEIGHT;
    chrome_h += gap_meta_to_scrub + deck_h;

    let outer_pad_y = (screen.height() * 0.045).clamp(16.0, 36.0);
    // Reserve modest extra headroom on top for reactive bass bounce (up to +3% above slot_rect).
    let top_pad = outer_pad_y + if show_spectrum { 6.0 } else { 0.0 };
    let bottom_pad = outer_pad_y;

    let safe_h = (screen.height() - top_pad - bottom_pad).max(1.0);
    let max_art_h = (safe_h - chrome_h).clamp(ART_MIN_SIDE, ART_MAX_SIDE);
    // Leave horizontal room so the artwork stays clear of the top-right close button.
    let max_art_w = (screen.width() - 140.0).clamp(ART_MIN_SIDE, ART_MAX_SIDE);
    let base_side = max_art_h.min(max_art_w);

    let stage_w = (screen.width() - 64.0).clamp(280.0, 560.0);
    let total_h = base_side + chrome_h;
    let stage_h = total_h.min(safe_h);
    let safe_top = screen.min.y + top_pad;
    let top_y = safe_top + ((safe_h - stage_h) * 0.5).max(0.0);

    let stage_rect = Rect::from_min_size(
        pos2(screen.center().x - stage_w * 0.5, top_y),
        vec2(stage_w, stage_h),
    );

    StageLayout {
        base_side,
        stage_rect,
        top_pad,
        bottom_pad,
        chrome_h,
        title_size,
        spec_h,
        gap_art_to_spec,
        gap_spec_to_title,
        gap_art_to_title,
        gap_title_to_artist,
        gap_artist_to_album,
        gap_meta_to_scrub,
        deck_pad_y,
        scrub_h,
        transport_h: TRANSPORT_ROW_HEIGHT,
    }
}

fn measure_artists_size(
    painter: &egui::Painter,
    artists: &[ArtistRef],
    font_size: f32,
) -> (f32, f32) {
    let font_id = FontId::proportional(font_size);
    if artists.is_empty() {
        let g = painter.layout_no_wrap("Unknown Artist".to_owned(), font_id, Color32::WHITE);
        return (g.size().x, g.size().y);
    }
    let sep_w = painter
        .layout_no_wrap(", ".to_owned(), font_id.clone(), Color32::WHITE)
        .size()
        .x;
    let mut total_w = 0.0_f32;
    let mut max_h = 0.0_f32;
    for (idx, artist) in artists.iter().enumerate() {
        if idx > 0 {
            total_w += sep_w;
        }
        let name = artist.name.trim();
        if name.is_empty() {
            continue;
        }
        let g = painter.layout_no_wrap(name.to_owned(), font_id.clone(), Color32::WHITE);
        total_w += g.size().x;
        max_h = max_h.max(g.size().y);
    }
    (total_w, max_h)
}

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
        .constrain(false)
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
            // Expand slightly to prevent 1px fractional-DPI rounding seams at viewport edges.
            painter.rect_filled(screen.expand(1.0), CornerRadius::ZERO, base_bg);

            // Measure exact text metrics up front so the vertical stage fits at every DPI/UI scale.
            let show_spectrum = reactive.active;
            let compact = screen.height() < 560.0;
            let title_size = if compact { 19.0 } else { 21.0 };
            let stage_w_est = (screen.width() - 64.0).clamp(280.0, 560.0);
            let max_text_w = (stage_w_est - 24.0).max(120.0);
            let title_galley = WidgetText::from(
                RichText::new(&track.title)
                    .size(title_size)
                    .strong()
                    .color(theme::TEXT_PRIMARY),
            )
            .into_galley(ui, Some(TextWrapMode::Truncate), max_text_w, TextStyle::Body);
            let title_h = title_galley.size().y.ceil().max(title_size * 1.2);

            let links = track.artist_links();
            let (artist_measured_w, artist_measured_h) = measure_artists_size(painter, &links, 13.5);
            let artist_h = artist_measured_h.ceil().max(18.0);
            let artist_w = (artist_measured_w + 1.0).min(max_text_w);

            let album_text = track.album.as_deref().filter(|a| !a.is_empty());
            let album_h = album_text.map_or(0.0, |album| {
                WidgetText::from(RichText::new(album).size(11.8).color(theme::TEXT_MUTED))
                    .into_galley(ui, Some(TextWrapMode::Truncate), max_text_w, TextStyle::Body)
                    .size()
                    .y
                    .ceil()
                    .max(15.0)
            });

            let layout = compute_stage_layout(
                screen,
                show_spectrum,
                album_text.is_some(),
                title_h,
                artist_h,
                album_h,
                if app.settings.custom_progress_bar_enabled { CUSTOM_SCRUB_ROW_HEIGHT } else { SCRUB_ROW_HEIGHT },
            );

            // Dual atmospheric radial glows centered behind the artwork, modulated by reactive energy.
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
            let stage_on = app.metal_stage_wanted();
            if stage_on {
                // Behind the song title: from below the artwork down to the control deck.
                let shade = Rect::from_min_max(
                    pos2(layout.stage_rect.center().x - 210.0, layout.stage_rect.min.y + layout.base_side + 6.0),
                    pos2(layout.stage_rect.center().x + 210.0, layout.stage_rect.min.y + layout.base_side + 118.0),
                );
                app.metal_stage.paint(painter, screen, shade);
            }
            let story_on = app.tale_theme().is_some();
            if story_on {
                let title = Rect::from_min_max(
                    pos2(layout.stage_rect.center().x - 190.0, layout.stage_rect.min.y + layout.base_side + 14.0),
                    pos2(layout.stage_rect.center().x + 190.0, layout.stage_rect.min.y + layout.base_side + 112.0),
                );
                app.tale.paint(painter, screen, title);
            }
            // Both bring their own light.
            let stage_on = stage_on || story_on;
            let cx = screen.center().x;
            let cy = layout.stage_rect.min.y + layout.base_side * 0.5;
            // Album-coloured glows are for the plain backdrop.
            if !stage_on {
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
            }

            // Top-right floating 3D machined close keycap matching Stitch
            let close_pos = pos2(screen.max.x - 38.0, screen.min.y + 34.0);
            let close_rect = Rect::from_center_size(close_pos, Vec2::splat(38.0));
            let mut close_ui = ui.new_child(egui::UiBuilder::new().max_rect(close_rect));
            if icons::keycap_icon_button(
                &mut close_ui,
                &palette,
                Icon::Close,
                38.0,
                18.0,
                false,
                "Close artwork (Esc)",
            )
            .clicked()
            {
                actions.push(UiAction::CloseArtworkOverlay);
            }

            let base_side = layout.base_side;
            let stage_w = layout.stage_rect.width();
            content_rect_hit = layout.stage_rect.expand(16.0);

            let mut stage_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(layout.stage_rect)
                    .layout(Layout::top_down(Align::Center)),
            );
            // Zero vertical item_spacing so compute_stage_layout accounts for every single pixel.
            stage_ui.spacing_mut().item_spacing.y = 0.0;
            Frame::new().inner_margin(Margin::ZERO).show(&mut stage_ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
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
                if stage_on {
                    // Only the bezel's own shadow over the scene.
                } else if reactive.active {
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

                // Floating 3D metallic-bezel frame around high-res artwork (Stitch)
                let bezel_rect = art_rect.expand(4.0);
                theme::paint_3d_card_surface(
                    ui.painter(),
                    bezel_rect,
                    18.0,
                    palette.bg_hover,
                    palette.bg_surface,
                    palette.border_strong,
                    1.0,
                    0.8,
                    78,
                );
                // High-res artwork (cached thumbnail renders immediately while hi-res loads)
                app.art_cache.paint_hires_artwork(
                    ui,
                    art_rect,
                    track.thumbnail_url.as_deref(),
                    CornerRadius::same(14),
                    &track.video_id,
                );
                let border_a = if reactive.active {
                    (64.0 + boost * 96.0).clamp(40.0, 210.0) as u8
                } else {
                    48
                };
                ui.painter().rect_stroke(
                    art_rect,
                    CornerRadius::same(14),
                    Stroke::new(1.0_f32, palette.primary_alpha(border_a)),
                    StrokeKind::Inside,
                );

                // Subtle queue carousel dot indicator matching Stitch (`• • • ● • • •`)
                if !show_spectrum {
                    ui.add_space(10.0);
                    let dot_row_h = 8.0;
                    let (dots_rect, _) = ui.allocate_exact_size(vec2(120.0, dot_row_h), Sense::hover());
                    let total_dots = 7usize;
                    let active_dot = app
                        .snapshot
                        .queue_index
                        .map(|idx| idx % total_dots)
                        .unwrap_or(3);
                    let dot_gap = 6.0;
                    let total_w = (total_dots as f32) * 8.0 + ((total_dots - 1) as f32) * dot_gap;
                    let mut dx = dots_rect.center().x - total_w * 0.5;
                    for i in 0..total_dots {
                        let is_cur = i == active_dot;
                        let dw = if is_cur { 10.0 } else { 7.0 };
                        let dh = if is_cur { 7.0 } else { 3.5 };
                        let dr = Rect::from_center_size(
                            pos2(dx + dw * 0.5, dots_rect.center().y),
                            vec2(dw, dh),
                        );
                        let col = if is_cur {
                            theme::ACTION_BRIGHT
                        } else {
                            palette.border_strong
                        };
                        ui.painter()
                            .rect_filled(dr, CornerRadius::same(4), col);
                        dx += dw + dot_gap;
                    }
                    ui.add_space((layout.gap_art_to_title - 18.0).max(4.0));
                } else {
                    ui.add_space(layout.gap_art_to_spec);
                    let spec_w = base_side.min(360.0);
                    let (spec_rect, _) =
                        ui.allocate_exact_size(vec2(spec_w, layout.spec_h), Sense::hover());
                    anim::paint_reactive_spectrum(
                        ui.painter(),
                        spec_rect,
                        now_t,
                        &palette,
                        &reactive,
                        24,
                    );
                    ui.add_space(layout.gap_spec_to_title);
                }

                // Title
                ui.add(
                    egui::Label::new(
                        RichText::new(&track.title)
                            .size(layout.title_size)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    )
                    .truncate(),
                );
                ui.add_space(layout.gap_title_to_artist);

                // Clickable artist line (centered using exact measured galley width)
                let before_len = actions.len();
                ui.allocate_ui_with_layout(
                    vec2(artist_w, artist_h),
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

                if let Some(album) = album_text {
                    ui.add_space(layout.gap_artist_to_album);
                    ui.add(
                        egui::Label::new(
                            RichText::new(album).size(11.8).color(theme::TEXT_MUTED),
                        )
                        .truncate(),
                    );
                }

                ui.add_space(layout.gap_meta_to_scrub);

                // Floating Obsidian Glass Control Deck (r=18)
                let deck_max = if app.settings.custom_progress_bar_enabled { 516.0 } else { 480.0 };
                let deck_w = (stage_w - 8.0).min(deck_max);
                let deck_h = layout.deck_pad_y * 2.0
                    + layout.scrub_h
                    + DECK_GAP_SCRUB_TO_TRANSPORT
                    + layout.transport_h
                    + DECK_GAP_TRANSPORT_TO_VOLUME
                    + VOLUME_ROW_HEIGHT;
                let (deck_rect, _) = ui.allocate_exact_size(vec2(deck_w, deck_h), Sense::hover());
                theme::paint_floating_panel(ui.painter(), deck_rect, 18.0, &palette);

                let inner_deck = deck_rect.shrink2(vec2(20.0, layout.deck_pad_y));
                let mut deck_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(inner_deck)
                        .layout(Layout::top_down(Align::Center)),
                );
                deck_ui.spacing_mut().item_spacing.y = 0.0;

                render_compact_scrub(
                    app,
                    &mut deck_ui,
                    &palette,
                    inner_deck.width(),
                    layout.scrub_h,
                    actions,
                );
                deck_ui.add_space(DECK_GAP_SCRUB_TO_TRANSPORT);

                // Transport row: Machined Like · Prev · Rotary Play/Pause · Next · Dislike
                deck_ui.allocate_ui_with_layout(
                    vec2(TRANSPORT_ROW_WIDTH, layout.transport_h),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = TRANSPORT_BTN_GAP;
                        let liked = track.like_status == LikeStatus::Liked;
                        if icons::keycap_icon_button(
                            ui,
                            &palette,
                            if liked {
                                Icon::ThumbsUpFilled
                            } else {
                                Icon::ThumbsUp
                            },
                            TRANSPORT_BTN_RATE,
                            16.5,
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

                        if icons::keycap_icon_button(
                            ui,
                            &palette,
                            Icon::Prev,
                            TRANSPORT_BTN_SKIP,
                            17.0,
                            false,
                            "Previous",
                        )
                        .clicked()
                        {
                            actions.push(UiAction::PrevTrack);
                        }

                        if icons::play_circle_button(
                            ui,
                            &palette,
                            is_playing,
                            is_buffering,
                            TRANSPORT_BTN_PLAY,
                        )
                        .clicked()
                        {
                            actions.push(UiAction::TogglePlayPause);
                        }

                        if icons::keycap_icon_button(
                            ui,
                            &palette,
                            Icon::Next,
                            TRANSPORT_BTN_SKIP,
                            17.0,
                            false,
                            "Next",
                        )
                        .clicked()
                        {
                            actions.push(UiAction::NextTrack);
                        }

                        let disliked = track.like_status == LikeStatus::Disliked;
                        if icons::keycap_icon_button(
                            ui,
                            &palette,
                            if disliked {
                                Icon::ThumbsDownFilled
                            } else {
                                Icon::ThumbsDown
                            },
                            TRANSPORT_BTN_RATE,
                            16.5,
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
                    },
                );

                deck_ui.add_space(DECK_GAP_TRANSPORT_TO_VOLUME);
                render_deck_volume_row(app, &mut deck_ui, &palette, inner_deck.width(), actions);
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
    height: f32,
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

    let pos_label = format_ms(pos_ms);
    let dur_label = if dur_ms > 0 {
        format_ms(dur_ms)
    } else {
        "--:--".to_owned()
    };
    let font_id = FontId::monospace(11.0);
    let pos_w = ui
        .painter()
        .layout_no_wrap(pos_label.clone(), font_id.clone(), theme::TEXT_MUTED)
        .size()
        .x;
    let dur_w = ui
        .painter()
        .layout_no_wrap(dur_label.clone(), font_id, theme::TEXT_MUTED)
        .size()
        .x;
    let time_w = pos_w.max(dur_w).ceil().max(36.0);
    // The custom bars paint a little beyond both ends of their rail.
    let gap = if app.settings.custom_progress_bar_enabled { BAR_SIDE + 3.0 } else { 10.0 };
    let bar_w = (width - time_w * 2.0 - gap * 2.0).max(80.0);

    ui.allocate_ui_with_layout(
        vec2(width, height),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.allocate_ui_with_layout(
                vec2(time_w, height),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.label(
                        RichText::new(&pos_label)
                            .size(11.0)
                            .monospace()
                            .color(theme::TEXT_MUTED),
                    );
                },
            );
            let custom_bar = app.settings.custom_progress_bar_enabled;
            let bar_hit_h = if custom_bar { height - 6.0 } else { 16.0 };
            let (rect, resp) =
                ui.allocate_exact_size(vec2(bar_w, bar_hit_h), Sense::click_and_drag());
            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
            let mut clicked_frac = None;
            if dur_ms > 0 {
                if let Some(ptr) = resp.interact_pointer_pos() {
                    let frac = ((ptr.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
                    let target = (frac as f64 * dur_ms as f64).round() as u64;
                    if resp.dragged() {
                        app.scrub_dragging_ms = Some(target);
                    } else if resp.drag_stopped() || resp.clicked() {
                        app.scrub_dragging_ms = None;
                        clicked_frac = Some(frac);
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
            let drag_t = anim::active_t(ui.ctx(), resp.id.with("ov_scrub_d"), resp.dragged());
            if custom_bar {
                let pointer = ui
                    .input(|i| i.pointer.hover_pos())
                    .filter(|p| rect.expand(8.0).contains(*p));
                let hover_x_norm = pointer
                    .map_or(progress, |p| ((p.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0));
                app.progress_bar.report_interaction(BarTouch {
                    hover: hover_t,
                    x: hover_x_norm,
                    y: pointer.map_or(0.0, |p| rect.center().y - p.y),
                    dragging: resp.dragged(),
                    clicked: clicked_frac,
                });
                // Small windows have the song title right above the deck.
                let bar_up = if height < CUSTOM_SCRUB_ROW_HEIGHT { BAR_UP - 14.0 } else { BAR_UP };
                app.progress_bar.paint(
                    ui.painter(),
                    rect,
                    palette,
                    progress,
                    hover_t,
                    hover_x_norm,
                    drag_t,
                    dur_ms > 0,
                    bar_up,
                    BAR_DOWN,
                );
            } else {
                let track_h = 6.5;
                let rail = Rect::from_center_size(rect.center(), vec2(bar_w, track_h));
                let r = track_h * 0.5;
                let cr = CornerRadius::same(r.round() as u8);
                theme::paint_studio_well(ui.painter(), rail, r, palette);
                let fill_w = (bar_w * progress).clamp(0.0, bar_w);
                if fill_w > 1.5 {
                    let fill_rect = Rect::from_min_size(
                        rail.min + vec2(1.0, 1.5),
                        vec2((fill_w - 2.0).max(1.0), (track_h - 3.0).max(2.0)),
                    );
                    ui.painter()
                        .rect_filled(fill_rect.expand(1.2), cr, palette.primary_alpha(52));
                    ui.painter().rect_filled(fill_rect, cr, palette.primary);
                }
                if dur_ms > 0 {
                    let cap_x = (rail.min.x + fill_w).clamp(rail.min.x + 3.0, rail.max.x - 3.0);
                    theme::paint_fader_cap(
                        ui.painter(),
                        pos2(cap_x, rail.center().y),
                        13.5,
                        palette,
                        palette.primary,
                        (hover_t + drag_t * 0.4).clamp(0.0, 1.0),
                    );
                }
            }

            ui.allocate_ui_with_layout(
                vec2(time_w, height),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.label(
                        RichText::new(&dur_label)
                            .size(11.0)
                            .monospace()
                            .color(theme::TEXT_MUTED),
                    );
                },
            );
        },
    );
}

fn render_deck_volume_row(
    app: &YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    width: f32,
    actions: &mut Vec<UiAction>,
) {
    let row_w = (width - 28.0).max(200.0);
    let vol = if app.snapshot.muted {
        0.0
    } else {
        app.snapshot.volume.clamp(0.0, 1.0)
    };
    let vol_icon = if app.snapshot.muted || vol <= 0.005 {
        Icon::VolumeMute
    } else if vol < 0.45 {
        Icon::VolumeLow
    } else {
        Icon::VolumeHigh
    };

    ui.allocate_ui_with_layout(
        vec2(row_w, VOLUME_ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;

            if icons::icon_button(
                ui,
                vol_icon,
                26.0,
                15.0,
                theme::TEXT_SECONDARY,
                theme::TEXT_PRIMARY,
                None,
                if app.snapshot.muted { "Unmute" } else { "Mute" },
            )
            .clicked()
            {
                actions.push(UiAction::ToggleMute);
            }

            if icons::keycap_icon_button(
                ui,
                palette,
                Icon::Minus,
                26.0,
                12.5,
                false,
                "Decrease volume",
            )
            .clicked()
            {
                actions.push(UiAction::SetVolume((vol - 0.05).clamp(0.0, 1.0)));
            }

            let slider_w = (row_w - 26.0 - 26.0 - 26.0 - 36.0 - 32.0).max(80.0);
            let (srect, sresp) =
                ui.allocate_exact_size(vec2(slider_w, 22.0), Sense::click_and_drag());
            let sresp = sresp.on_hover_cursor(CursorIcon::PointingHand);
            if (sresp.clicked() || sresp.dragged()) && srect.width() > 0.0 {
                if let Some(pos) = sresp.interact_pointer_pos() {
                    let next = ((pos.x - srect.min.x) / srect.width()).clamp(0.0, 1.0);
                    actions.push(UiAction::SetVolume(next));
                }
            }
            let hover_t = anim::hover_t(
                ui.ctx(),
                sresp.id.with("deck_vol_h"),
                sresp.hovered() || sresp.dragged(),
            );
            let track_h = 6.5;
            let track = Rect::from_center_size(srect.center(), vec2(slider_w, track_h));
            let r = track_h * 0.5;
            let cr = CornerRadius::same(r.round() as u8);
            theme::paint_studio_well(ui.painter(), track, r, palette);
            let fill_w = (slider_w * vol).clamp(0.0, slider_w);
            if fill_w > 1.5 {
                let fill_rect = Rect::from_min_size(
                    track.min + vec2(1.0, 1.5),
                    vec2((fill_w - 2.0).max(1.0), (track_h - 3.0).max(2.0)),
                );
                ui.painter().rect_filled(fill_rect.expand(1.2), cr, palette.primary_alpha(56));
                ui.painter().rect_filled(fill_rect, cr, palette.primary);
            }
            let cap_x = (track.min.x + fill_w).clamp(track.min.x + 3.0, track.max.x - 3.0);
            theme::paint_fader_cap(
                ui.painter(),
                pos2(cap_x, track.center().y),
                12.5,
                palette,
                palette.primary,
                hover_t,
            );

            if icons::keycap_icon_button(
                ui,
                palette,
                Icon::Plus,
                26.0,
                12.5,
                false,
                "Increase volume",
            )
            .clicked()
            {
                actions.push(UiAction::SetVolume((vol + 0.05).clamp(0.0, 1.0)));
            }

            let pct = (vol * 100.0).round() as u32;
            ui.allocate_ui_with_layout(
                vec2(34.0, VOLUME_ROW_HEIGHT),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.label(
                        RichText::new(format!("{pct}%"))
                            .size(11.0)
                            .monospace()
                            .color(theme::TEXT_SECONDARY),
                    );
                },
            );
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_layout_fits_inside_viewport_across_scales_and_modes() {
        let viewports = [
            (1910.0, 1000.0),
            (1528.0, 800.0),
            (1280.0, 760.0),
            (1222.0, 640.0),
            (1018.0, 533.0),
            (960.0, 620.0),
            (640.0, 413.0),
        ];
        for (w, h) in viewports {
            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h));
            for show_spectrum in [false, true] {
                for (has_album, scrub_h) in [(false, SCRUB_ROW_HEIGHT), (true, SCRUB_ROW_HEIGHT), (true, CUSTOM_SCRUB_ROW_HEIGHT)] {
                    let layout = compute_stage_layout(screen, show_spectrum, has_album, 28.0, 20.0, 16.0, scrub_h);
                    assert!(
                        layout.stage_rect.min.y >= screen.min.y + layout.top_pad - 0.01,
                        "top clipped for {w}x{h} spec={show_spectrum} album={has_album}: {layout:?}"
                    );
                    assert!(
                        layout.stage_rect.max.y <= screen.max.y - layout.bottom_pad + 0.01,
                        "bottom clipped for {w}x{h} spec={show_spectrum} album={has_album}: {layout:?}"
                    );
                    assert!(
                        layout.stage_rect.height() >= layout.base_side + layout.chrome_h - 0.01,
                        "stage shorter than content for {w}x{h} spec={show_spectrum} album={has_album}: {layout:?}"
                    );
                    assert!(
                        layout.stage_rect.center().x.abs() > 0.0
                            && (layout.stage_rect.center().x - screen.center().x).abs() < 0.01
                    );
                }
            }
        }
    }

    #[test]
    fn stage_layout_centers_vertically_when_headroom_available() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1528.0, 800.0));
        let layout = compute_stage_layout(screen, true, true, 28.0, 20.0, 16.0, CUSTOM_SCRUB_ROW_HEIGHT);
        assert_eq!(layout.base_side, ART_MAX_SIDE);
        let safe_top_gap = layout.stage_rect.min.y - (screen.min.y + layout.top_pad);
        let safe_bottom_gap = (screen.max.y - layout.bottom_pad) - layout.stage_rect.max.y;
        assert!(
            (safe_top_gap - safe_bottom_gap).abs() < 0.5,
            "unbalanced gaps: top={safe_top_gap}, bottom={safe_bottom_gap}"
        );
    }

    #[test]
    fn transport_row_width_matches_exact_button_sum() {
        assert_eq!(
            TRANSPORT_ROW_WIDTH,
            TRANSPORT_BTN_RATE * 2.0
                + TRANSPORT_BTN_SKIP * 2.0
                + (TRANSPORT_BTN_PLAY + 8.0)
                + 4.0 * TRANSPORT_BTN_GAP
        );
    }
}
