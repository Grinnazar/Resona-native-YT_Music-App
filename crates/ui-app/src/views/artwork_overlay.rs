use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Id, Layout, Margin, Order,
    Rect, RichText, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, Vec2, WidgetText, pos2,
    vec2,
};
use ytm_core::{ArtistRef, LikeStatus, PlaybackStatus, format_ms};

use crate::anim;
use crate::app::{UiAction, YtMusicApp};
use crate::icons::{self, Icon};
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
    gap_meta_to_deck: f32,
    deck_pad_y: f32,
    scrub_h: f32,
    gap_scrub_to_transport: f32,
    transport_h: f32,
    gap_transport_to_volume: f32,
    volume_h: f32,
    deck_h: f32,
}

const ART_MAX_SIDE: f32 = 400.0;
const ART_MIN_SIDE: f32 = 72.0;
const VOLUME_STEP: f32 = 0.05;

const TRANSPORT_BTN_RATE: f32 = 34.0;
const TRANSPORT_BTN_SKIP: f32 = 38.0;
const TRANSPORT_BTN_PLAY: f32 = 46.0;
const TRANSPORT_BTN_GAP: f32 = 12.0;
const TRANSPORT_ROW_WIDTH: f32 = TRANSPORT_BTN_RATE * 2.0
    + TRANSPORT_BTN_SKIP * 2.0
    + TRANSPORT_BTN_PLAY
    + TRANSPORT_BTN_GAP * 4.0;

#[inline]
fn step_volume(current: f32, muted: bool, delta: f32) -> f32 {
    let base = if muted { 0.0 } else { current };
    (base + delta).clamp(0.0, 1.0)
}

fn compute_stage_layout(
    screen: Rect,
    show_spectrum: bool,
    has_album: bool,
    title_h: f32,
    artist_h: f32,
    album_h: f32,
) -> StageLayout {
    let compact = screen.height() < 600.0;
    let title_size = if compact { 18.5 } else { 21.0 };
    let spec_h = if compact { 20.0 } else { 24.0 };
    let gap_art_to_spec = if compact { 20.0 } else { 26.0 };
    let gap_spec_to_title = if compact { 8.0 } else { 12.0 };
    let gap_art_to_title = if compact { 16.0 } else { 22.0 };
    let gap_title_to_artist = if compact { 3.0 } else { 5.0 };
    let gap_artist_to_album = if compact { 2.0 } else { 3.0 };
    let gap_meta_to_deck = if compact { 10.0 } else { 15.0 };

    let deck_pad_y = if compact { 9.0 } else { 13.0 };
    let scrub_h = if compact { 18.0 } else { 20.0 };
    let gap_scrub_to_transport = if compact { 8.0 } else { 10.0 };
    let transport_h = if compact { 46.0 } else { 48.0 };
    let gap_transport_to_volume = if compact { 8.0 } else { 10.0 };
    let volume_h = if compact { 28.0 } else { 30.0 };
    let deck_h = deck_pad_y * 2.0
        + scrub_h
        + gap_scrub_to_transport
        + transport_h
        + gap_transport_to_volume
        + volume_h;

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
    chrome_h += gap_meta_to_deck + deck_h;

    let outer_pad_y = (screen.height() * 0.04).clamp(12.0, 32.0);
    // Reserve modest extra headroom on top for reactive bass bounce (up to +3% above slot_rect).
    let top_pad = outer_pad_y + if show_spectrum { 5.0 } else { 0.0 };
    let bottom_pad = outer_pad_y;

    let safe_h = (screen.height() - top_pad - bottom_pad).max(1.0);
    let max_art_h = (safe_h - chrome_h).clamp(ART_MIN_SIDE, ART_MAX_SIDE);
    // Leave horizontal room so the artwork stays clear of the top-right close button.
    let max_art_w = (screen.width() - 140.0).clamp(ART_MIN_SIDE, ART_MAX_SIDE);
    let base_side = max_art_h.min(max_art_w);

    let stage_w = (screen.width() - 48.0).clamp(280.0, 560.0);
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
        gap_meta_to_deck,
        deck_pad_y,
        scrub_h,
        gap_scrub_to_transport,
        transport_h,
        gap_transport_to_volume,
        volume_h,
        deck_h,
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
/// reactive ambient stage, minimal metadata, and a sculpted Obsidian Glass playback + volume deck.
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
            let base_bg = theme::blend_rgb(palette.bg_canvas, Color32::BLACK, 0.42);
            // Expand slightly to prevent 1px fractional-DPI rounding seams at viewport edges.
            painter.rect_filled(screen.expand(1.0), CornerRadius::ZERO, base_bg);

            // Measure exact text metrics up front so the vertical stage fits at every DPI/UI scale.
            let show_spectrum = reactive.active;
            let compact = screen.height() < 600.0;
            let title_size = if compact { 18.5 } else { 21.0 };
            let stage_w_est = (screen.width() - 48.0).clamp(280.0, 560.0);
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
            let cx = screen.center().x;
            let cy = layout.stage_rect.min.y + layout.base_side * 0.5;
            theme::paint_radial_glow(
                painter,
                screen,
                pos2(cx - screen.width() * 0.08, cy),
                screen.width() * (0.42 + boost * 0.08),
                screen.height() * (0.46 + boost * 0.10),
                palette.primary_alpha((52.0 + boost * 42.0).clamp(16.0, 150.0) as u8),
                Color32::TRANSPARENT,
            );
            theme::paint_radial_glow(
                painter,
                screen,
                pos2(cx + screen.width() * 0.12, cy + screen.height() * 0.04),
                screen.width() * (0.34 + heat * 0.09),
                screen.height() * (0.38 + heat * 0.10),
                palette.secondary_alpha((34.0 + heat * 36.0 + boost * 18.0).clamp(12.0, 125.0) as u8),
                Color32::TRANSPARENT,
            );
            // Soft bottom studio depth vignette anchoring the floating control deck
            let vig_h = (screen.height() * 0.38).clamp(120.0, 320.0);
            theme::paint_vertical_gradient(
                painter,
                Rect::from_min_max(pos2(screen.min.x, screen.max.y - vig_h), screen.max),
                Color32::TRANSPARENT,
                Color32::from_black_alpha(120),
            );

            // Top-right close button (sculpted circular glass surface)
            let close_pos = pos2(screen.max.x - 36.0, screen.min.y + 32.0);
            let close_rect = Rect::from_center_size(close_pos, Vec2::splat(36.0));
            let mut close_ui = ui.new_child(egui::UiBuilder::new().max_rect(close_rect));
            if icons::icon_button(
                &mut close_ui,
                Icon::Close,
                36.0,
                16.0,
                theme::TEXT_SECONDARY,
                theme::TEXT_PRIMARY,
                Some(theme::with_alpha(palette.bg_surface, 225)),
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

                // Multi-pass feathered elevation drop shadow under the floating album artwork
                theme::paint_soft_shadow(ui.painter(), art_rect, 16.0, 16.0, 1.25);

                // High-res artwork (cached thumbnail renders immediately while hi-res loads)
                app.art_cache.paint_hires_artwork(
                    ui,
                    art_rect,
                    track.thumbnail_url.as_deref(),
                    CornerRadius::same(16),
                    &track.video_id,
                );
                let border_a = if reactive.active {
                    (72.0 + boost * 96.0).clamp(45.0, 215.0) as u8
                } else {
                    76
                };
                ui.painter().rect_stroke(
                    art_rect,
                    CornerRadius::same(16),
                    Stroke::new(1.2_f32, palette.primary_alpha(border_a)),
                    StrokeKind::Inside,
                );
                theme::paint_top_specular_rim(
                    ui.painter(),
                    art_rect,
                    16.0,
                    Color32::from_white_alpha(52),
                );

                // Symmetric reactive spectrum bar stage
                if show_spectrum {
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
                } else {
                    ui.add_space(layout.gap_art_to_title);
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

                ui.add_space(layout.gap_meta_to_deck);

                // Sculpted Obsidian Glass Control Deck housing Scrub Bar, Skip-Track Transport,
                // and Dedicated Volume Controls (Mute, Volume -, Slider, Volume +, live %).
                let deck_w = (stage_w - 8.0).clamp(276.0, 488.0);
                let (deck_rect, _) =
                    ui.allocate_exact_size(vec2(deck_w, layout.deck_h), Sense::hover());
                let deck_top = theme::with_alpha(
                    theme::blend_rgb(palette.bg_surface, Color32::WHITE, 0.05),
                    224,
                );
                let deck_bot = theme::with_alpha(
                    theme::blend_rgb(palette.bg_canvas, palette.bg_sidebar, 0.55),
                    236,
                );
                let deck_border = theme::with_alpha(
                    theme::blend_rgb(palette.border_strong, palette.primary, 0.24),
                    190,
                );
                theme::paint_elevated_surface(
                    ui.painter(),
                    deck_rect,
                    18.0,
                    deck_top,
                    deck_bot,
                    deck_border,
                    1.0,
                    38,
                    10.0,
                );

                let deck_pad_x = 18.0;
                let inner_deck_rect = Rect::from_min_max(
                    pos2(deck_rect.min.x + deck_pad_x, deck_rect.min.y + layout.deck_pad_y),
                    pos2(deck_rect.max.x - deck_pad_x, deck_rect.max.y - layout.deck_pad_y),
                );
                let inner_deck_w = inner_deck_rect.width().max(220.0);

                let mut deck_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(inner_deck_rect)
                        .layout(Layout::top_down(Align::Center)),
                );
                deck_ui.spacing_mut().item_spacing.y = 0.0;

                // Row 1: Interactive scrub bar
                render_compact_scrub(
                    app,
                    &mut deck_ui,
                    &palette,
                    inner_deck_w,
                    layout.scrub_h,
                    actions,
                );
                deck_ui.add_space(layout.gap_scrub_to_transport);

                // Row 2: Transport row — Like · Elevated Prev Track · Play/Pause · Elevated Next Track · Dislike
                let skip_bg = Some(theme::with_alpha(palette.bg_hover, 232));
                deck_ui.allocate_ui_with_layout(
                    vec2(TRANSPORT_ROW_WIDTH, layout.transport_h),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = TRANSPORT_BTN_GAP;
                        let liked = track.like_status == LikeStatus::Liked;
                        if icons::like_icon_button(
                            ui,
                            if liked {
                                Icon::ThumbsUpFilled
                            } else {
                                Icon::ThumbsUp
                            },
                            TRANSPORT_BTN_RATE,
                            16.0,
                            if liked {
                                palette.primary
                            } else {
                                theme::TEXT_SECONDARY
                            },
                            palette.primary_hover,
                            liked.then(|| theme::with_alpha(palette.primary_soft, 230)),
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
                            TRANSPORT_BTN_SKIP,
                            18.0,
                            theme::TEXT_PRIMARY,
                            Color32::WHITE,
                            skip_bg,
                            "Previous track (Ctrl+Left)",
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

                        if icons::icon_button(
                            ui,
                            Icon::Next,
                            TRANSPORT_BTN_SKIP,
                            18.0,
                            theme::TEXT_PRIMARY,
                            Color32::WHITE,
                            skip_bg,
                            "Next track (Ctrl+Right)",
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
                            TRANSPORT_BTN_RATE,
                            16.0,
                            if disliked {
                                palette.primary
                            } else {
                                theme::TEXT_SECONDARY
                            },
                            theme::TEXT_PRIMARY,
                            disliked.then(|| theme::with_alpha(palette.primary_soft, 230)),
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

                deck_ui.add_space(layout.gap_transport_to_volume);

                // Row 3: Dedicated volume controls — Mute · Volume − · Slider · Volume + · %
                render_overlay_volume_row(
                    app,
                    &mut deck_ui,
                    &palette,
                    inner_deck_w.min(340.0),
                    layout.volume_h,
                    actions,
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

fn render_overlay_volume_row(
    app: &YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    width: f32,
    height: f32,
    actions: &mut Vec<UiAction>,
) {
    let muted = app.snapshot.muted;
    let effective_vol = if muted {
        0.0
    } else {
        app.snapshot.volume.clamp(0.0, 1.0)
    };
    let vol_icon = if muted || effective_vol <= 0.005 {
        Icon::VolumeMute
    } else if effective_vol < 0.45 {
        Icon::VolumeLow
    } else {
        Icon::VolumeHigh
    };

    let btn_sz = (height - 2.0).clamp(24.0, 28.0);
    let pct_w = 34.0;
    let gap = 8.0;
    // Mute + VolDown + Slider + VolUp + Pct label
    let slider_w = (width - btn_sz * 3.0 - pct_w - gap * 4.0).max(76.0);
    let step_bg = Some(theme::with_alpha(palette.bg_hover, 215));

    let row_resp = ui.allocate_ui_with_layout(
        vec2(width, height),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = gap;

            if icons::icon_button(
                ui,
                vol_icon,
                btn_sz,
                14.5,
                if muted {
                    palette.primary_hover
                } else {
                    theme::TEXT_SECONDARY
                },
                theme::TEXT_PRIMARY,
                muted.then(|| theme::with_alpha(palette.primary_soft, 220)),
                if muted { "Unmute (M)" } else { "Mute (M)" },
            )
            .clicked()
            {
                actions.push(UiAction::ToggleMute);
            }

            if icons::icon_button(
                ui,
                Icon::Minus,
                btn_sz,
                13.0,
                theme::TEXT_PRIMARY,
                Color32::WHITE,
                step_bg,
                "Volume down (-5%)",
            )
            .clicked()
            {
                actions.push(UiAction::SetVolume(step_volume(
                    app.snapshot.volume,
                    muted,
                    -VOLUME_STEP,
                )));
            }

            // Interactive recessed volume slider
            let (rect, resp) =
                ui.allocate_exact_size(vec2(slider_w, height), Sense::click_and_drag());
            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
            let mut dragged_vol = None;
            if (resp.clicked() || resp.dragged()) && rect.width() > 0.0 {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let v = ((pos.x - rect.min.x) / rect.width()).clamp(0.0, 1.0);
                    dragged_vol = Some(v);
                    actions.push(UiAction::SetVolume(v));
                }
            }
            let display_vol = dragged_vol.unwrap_or(effective_vol);
            if ui.is_rect_visible(rect) {
                let hover_t = anim::hover_t_with_duration(
                    ui.ctx(),
                    resp.id.with("ov_vol_h"),
                    resp.hovered() || resp.dragged(),
                    0.12,
                );
                let track_h = 5.0 + hover_t * 1.5;
                let track = Rect::from_center_size(rect.center(), vec2(slider_w, track_h));
                let radius = track_h * 0.5;

                // Recessed groove well
                theme::paint_recessed_well(
                    ui.painter(),
                    track,
                    radius,
                    theme::blend_rgb(palette.bg_canvas, Color32::BLACK, 0.35),
                    theme::with_alpha(palette.border_strong, 175),
                );

                let fill_w = slider_w * display_vol;
                if fill_w > 0.5 {
                    let fill_rect = Rect::from_min_size(track.min, vec2(fill_w, track_h));
                    let fill_top = theme::blend_rgb(
                        theme::blend_rgb(theme::TEXT_PRIMARY, palette.primary_hover, 0.55 + hover_t * 0.45),
                        Color32::WHITE,
                        0.12,
                    );
                    let fill_bot = theme::blend_rgb(palette.primary, Color32::BLACK, 0.12);
                    theme::paint_rounded_gradient_rect(
                        ui.painter(),
                        fill_rect,
                        radius,
                        fill_top,
                        fill_top,
                        fill_bot,
                        Stroke::NONE,
                    );
                }

                // Always show a sleek subtle thumb (expanding crisply on hover/drag) so volume is
                // immediately recognizable as interactive.
                let thumb_r = 4.5 + hover_t * 2.0;
                let thumb_x = (track.min.x + fill_w).clamp(track.min.x + thumb_r, track.max.x - thumb_r);
                let thumb_pos = pos2(thumb_x, track.center().y);
                ui.painter().circle_filled(
                    thumb_pos + vec2(0.0, 1.5),
                    thumb_r + 1.0,
                    Color32::from_black_alpha(95),
                );
                if hover_t > 0.02 {
                    ui.painter().circle_filled(
                        thumb_pos,
                        thumb_r + 3.0,
                        palette.primary_alpha((hover_t * 82.0).round() as u8),
                    );
                }
                ui.painter().circle_filled(thumb_pos, thumb_r, Color32::WHITE);
                ui.painter()
                    .circle_stroke(thumb_pos, thumb_r, Stroke::new(1.3_f32, palette.primary));
            }

            if icons::icon_button(
                ui,
                Icon::Plus,
                btn_sz,
                13.0,
                theme::TEXT_PRIMARY,
                Color32::WHITE,
                step_bg,
                "Volume up (+5%)",
            )
            .clicked()
            {
                actions.push(UiAction::SetVolume(step_volume(
                    app.snapshot.volume,
                    muted,
                    VOLUME_STEP,
                )));
            }

            // Live monospace volume percentage readout
            let (pct_rect, _) = ui.allocate_exact_size(vec2(pct_w, height), Sense::hover());
            let pct_label = format!("{}%", (display_vol * 100.0).round() as u32);
            ui.painter().text(
                pos2(pct_rect.max.x, pct_rect.center().y),
                Align2::RIGHT_CENTER,
                pct_label,
                FontId::monospace(11.0),
                if muted {
                    theme::TEXT_MUTED
                } else {
                    theme::TEXT_SECONDARY
                },
            );
        },
    );

    // Mouse-wheel scroll over the volume strip smoothly adjusts volume by ±5%.
    if ui.rect_contains_pointer(row_resp.response.rect) {
        let scroll_y = ui.input(|i| i.raw_scroll_delta.y);
        if scroll_y.abs() > 0.5 {
            let delta = if scroll_y > 0.0 {
                VOLUME_STEP
            } else {
                -VOLUME_STEP
            };
            actions.push(UiAction::SetVolume(step_volume(
                app.snapshot.volume,
                muted,
                delta,
            )));
        }
    }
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
    let gap = 10.0;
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
            let h = 4.5 + hover_t * 2.0;
            let rail = Rect::from_center_size(rect.center(), vec2(bar_w, h));
            let radius = h * 0.5;
            theme::paint_recessed_well(
                ui.painter(),
                rail,
                radius,
                theme::blend_rgb(palette.bg_canvas, Color32::BLACK, 0.35),
                theme::with_alpha(palette.border_strong, 175),
            );
            let fill_w = bar_w * progress;
            if fill_w > 0.5 {
                let fill_rect = Rect::from_min_size(rail.min, vec2(fill_w, h));
                theme::paint_rounded_gradient_rect(
                    ui.painter(),
                    fill_rect,
                    radius,
                    palette.primary_hover,
                    palette.primary_hover,
                    palette.primary,
                    Stroke::NONE,
                );
            }
            if dur_ms > 0 {
                let thumb_r = 3.2 + hover_t * 2.8;
                let thumb = pos2(
                    (rail.min.x + fill_w).clamp(rail.min.x + thumb_r, rail.max.x - thumb_r),
                    rail.center().y,
                );
                if hover_t > 0.02 {
                    ui.painter().circle_filled(
                        thumb,
                        thumb_r + 3.0,
                        palette.primary_alpha((hover_t * 90.0).round() as u8),
                    );
                }
                ui.painter().circle_filled(thumb, thumb_r, Color32::WHITE);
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
                for has_album in [false, true] {
                    let layout =
                        compute_stage_layout(screen, show_spectrum, has_album, 26.0, 20.0, 16.0);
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
        let layout = compute_stage_layout(screen, true, true, 28.0, 20.0, 16.0);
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
            34.0 + 38.0 + 46.0 + 38.0 + 34.0 + 4.0 * 12.0
        );
    }

    #[test]
    fn overlay_volume_stepping_clamps_and_unmutes_cleanly() {
        assert!((step_volume(0.80, false, VOLUME_STEP) - 0.85).abs() < 1e-6);
        assert!((step_volume(0.80, false, -VOLUME_STEP) - 0.75).abs() < 1e-6);
        assert!((step_volume(0.98, false, VOLUME_STEP) - 1.0).abs() < 1e-6);
        assert!((step_volume(0.02, false, -VOLUME_STEP) - 0.0).abs() < 1e-6);
        // Stepping up from muted starts cleanly from 0 -> 5% rather than jumping loudly.
        assert!((step_volume(0.85, true, VOLUME_STEP) - 0.05).abs() < 1e-6);
        assert!((step_volume(0.85, true, -VOLUME_STEP) - 0.0).abs() < 1e-6);
    }
}
