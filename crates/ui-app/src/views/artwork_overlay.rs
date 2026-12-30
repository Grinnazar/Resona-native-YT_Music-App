use std::time::{Duration, Instant};

use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Id, Layout, Margin, Order, Pos2, Rect,
    RichText, Sense, TextStyle, TextWrapMode, Ui, Vec2, WidgetText, pos2, vec2,
};
use ytm_core::{ArtistRef, LikeStatus, PlaybackStatus, Track, format_ms};

use crate::anim::{self, ReactiveFrame};
use crate::app::{UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::kit::{self, Label, Tone};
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

/// In front of a scene, which needs the rest of the screen for itself.
const ART_MAX_SIDE: f32 = 340.0;
const ART_MIN_SIDE: f32 = 70.0;
const SCRUB_ROW_HEIGHT: f32 = 26.0;
/// Row around the rail of a custom progress bar, with the times at its ends.
const CUSTOM_RAIL_ROW: f32 = 40.0;
/// The custom progress bar needs room for splashes, sparks and leaves, all of it inside the deck.
const CUSTOM_SCRUB_ROW_HEIGHT: f32 = BAR_UP - DECK_PAD_Y + CUSTOM_RAIL_ROW * 0.5;
/// Small windows get a lower picture.
const COMPACT_BAR_UP: f32 = BAR_UP - 14.0;
const COMPACT_DECK_PAD_Y: f32 = 10.0;
const COMPACT_SCRUB_ROW_HEIGHT: f32 = COMPACT_BAR_UP - COMPACT_DECK_PAD_Y + CUSTOM_RAIL_ROW * 0.5;
const TRANSPORT_ROW_HEIGHT: f32 = 54.0;
const VOLUME_ROW_HEIGHT: f32 = 30.0;

/// The largest cover: small in front of a scene, half the height of the screen on the plain wall.
fn art_max(screen: Rect, scene: bool) -> f32 {
    if scene { ART_MAX_SIDE } else { (screen.height() * 0.5).clamp(ART_MAX_SIDE, 620.0) }
}

fn title_size(screen: Rect, scene: bool) -> f32 {
    match screen.height() {
        h if h < 560.0 => 19.0,
        h if h < 900.0 || scene => 26.0,
        _ => 36.0,
    }
}

fn stage_width(screen: Rect, scene: bool) -> f32 {
    (screen.width() - 64.0).clamp(280.0, if scene { 560.0 } else { 980.0 })
}

const DECK_PAD_Y: f32 = 16.0;
/// How far the record looks out of its sleeve, in parts of the sleeve.
const RECORD_OUT: f32 = 0.34;
const DECK_GAP_SCRUB_TO_TRANSPORT: f32 = 14.0;
const DECK_GAP_TRANSPORT_TO_VOLUME: f32 = 12.0;
const TRANSPORT_BTN_RATE: f32 = 36.0;
const TRANSPORT_BTN_SKIP: f32 = 38.0;
const TRANSPORT_BTN_PLAY: f32 = 48.0;
const TRANSPORT_BTN_GAP: f32 = 12.0;
const TRANSPORT_ROW_WIDTH: f32 = TRANSPORT_BTN_RATE * 2.0
    + TRANSPORT_BTN_SKIP * 2.0
    + TRANSPORT_BTN_PLAY
    + TRANSPORT_BTN_GAP * 4.0;

#[allow(clippy::too_many_arguments)]
fn compute_stage_layout(
    screen: Rect,
    scene: bool,
    show_spectrum: bool,
    has_album: bool,
    title_h: f32,
    artist_h: f32,
    album_h: f32,
    scrub_h: f32,
) -> StageLayout {
    let compact = screen.height() < 560.0;
    let spec_h = if compact { 18.0 } else { 26.0 };
    let gap_art_to_spec = if compact { 14.0 } else { 32.0 };
    let gap_spec_to_title = if compact { 8.0 } else { 16.0 };
    let gap_art_to_title = if compact { 14.0 } else { 26.0 };
    let gap_title_to_artist = if compact { 3.0 } else { 6.0 };
    let gap_artist_to_album = if compact { 2.0 } else { 4.0 };
    let gap_meta_to_scrub = if compact { 10.0 } else { 20.0 };
    let deck_pad_y = if compact { COMPACT_DECK_PAD_Y } else { DECK_PAD_Y };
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
    let max_art_h = (safe_h - chrome_h).clamp(ART_MIN_SIDE, art_max(screen, scene));
    // Leave horizontal room so the artwork stays clear of the top-right close button.
    let max_art_w = (screen.width() - 140.0).clamp(ART_MIN_SIDE, art_max(screen, scene));
    let base_side = max_art_h.min(max_art_w);

    let stage_w = stage_width(screen, scene);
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

/// How long the slim bar stays after the pointer rests, and when a new song starts.
const BAR_STAYS: Duration = Duration::from_millis(2600);
const BAR_STAYS_FOR_NEW_SONG: Duration = Duration::from_millis(4200);
const BAR_H: f32 = 66.0;

/// Whether the slim bar is up. It comes with any move of the pointer or press of a key, and with a new
/// song, and leaves on its own while music plays.
fn bar_awake(app: &mut YtMusicApp, ctx: &egui::Context, bar: Rect, song: &str) -> bool {
    if app.demo_overlay_idle || anim::is_screenshot_mode(ctx) {
        return !app.demo_overlay_idle;
    }
    let now = Instant::now();
    let (touched, over_bar) = ctx.input(|i| {
        let touched = i.pointer.delta() != Vec2::ZERO || i.pointer.any_down() || i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. }));
        (touched, i.pointer.hover_pos().is_some_and(|p| bar.contains(p)))
    });
    let new_song = app.overlay_awake.as_ref().is_none_or(|(_, known)| known != song);
    let mut until = app.overlay_awake.as_ref().map_or(now, |(until, _)| *until);
    if new_song {
        until = now + BAR_STAYS_FOR_NEW_SONG;
    } else if touched || over_bar {
        until = until.max(now + BAR_STAYS);
    }
    app.overlay_awake = Some((until, song.to_owned()));
    let rests = !matches!(app.snapshot.status, PlaybackStatus::Playing);
    if rests || app.scrub_dragging_ms.is_some() {
        return true;
    }
    let left = until.saturating_duration_since(now);
    if left.is_zero() {
        return false;
    }
    ctx.request_repaint_after(left);
    true
}

fn slim_bar_rect(screen: Rect) -> Rect {
    let size = vec2((screen.width() - 32.0).min(860.0), BAR_H);
    Rect::from_center_size(pos2(screen.center().x, screen.max.y - 18.0 - BAR_H * 0.5), size)
}

/// All that is left of the controls while only the scene is shown: one slim bar.
fn render_slim_bar(app: &mut YtMusicApp, ui: &mut Ui, bar: Rect, track: &Track, palette: &AlbumPalette, shown_t: f32, actions: &mut Vec<UiAction>) {
    let bar = bar.translate(vec2(0.0, (1.0 - shown_t) * 22.0));
    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(bar));
    ui.multiply_opacity(shown_t);
    let ui = &mut ui;
    // Clicks beside the keys stay in the bar.
    ui.interact(bar, Id::new("slim_bar"), Sense::click());
    kit::paint_raised(ui.painter(), bar, 15.0, palette);

    let roomy = bar.width() > 640.0;
    let inner = bar.shrink2(vec2(11.0, 0.0));
    let cover = Rect::from_center_size(pos2(inner.min.x + 22.0, bar.center().y), Vec2::splat(44.0));
    app.art_cache.paint_thumbnail(ui, cover, track.thumbnail_url.as_deref(), CornerRadius::same(3), &track.video_id);

    let ends = Rect::from_min_max(pos2(inner.max.x - 80.0, bar.min.y), pos2(inner.max.x, bar.max.y));
    let mut ends_ui = ui.new_child(egui::UiBuilder::new().max_rect(ends).layout(Layout::right_to_left(Align::Center)));
    ends_ui.spacing_mut().item_spacing.x = 6.0;
    if kit::icon_key(&mut ends_ui, palette, Icon::Close, 36.0, 15.0, false, "Close (Esc)").clicked() {
        actions.push(UiAction::CloseArtworkOverlay);
    }
    if kit::icon_key(&mut ends_ui, palette, Icon::ChevronUp, 36.0, 15.0, false, "Show all controls (H)").clicked() {
        actions.push(UiAction::ToggleOverlayControls);
    }

    let text_w = if roomy { (inner.width() * 0.25).clamp(130.0, 210.0) } else { (ends.min.x - cover.max.x - 176.0).max(40.0) };
    let x = cover.max.x + 12.0;
    kit::paint_line(ui, pos2(x, bar.center().y - 9.0), Align2::LEFT_CENTER, &track.title, kit::bold(14.5), theme::TEXT_PRIMARY, text_w);
    kit::paint_line(ui, pos2(x, bar.center().y + 10.0), Align2::LEFT_CENTER, &track.artists.join(", "), FontId::proportional(13.0), theme::TEXT_SECONDARY, text_w);

    let keys = Rect::from_min_size(pos2(x + text_w + 14.0, bar.min.y), vec2(130.0, BAR_H));
    let mut keys_ui = ui.new_child(egui::UiBuilder::new().max_rect(keys).layout(Layout::left_to_right(Align::Center)));
    keys_ui.spacing_mut().item_spacing.x = 7.0;
    if kit::icon_key(&mut keys_ui, palette, Icon::Prev, 34.0, 15.0, false, "Previous song").clicked() {
        actions.push(UiAction::PrevTrack);
    }
    let (playing, waiting) = (matches!(app.snapshot.status, PlaybackStatus::Playing), matches!(app.snapshot.status, PlaybackStatus::Buffering));
    if kit::play_key(&mut keys_ui, palette, playing, waiting, 42.0).clicked() {
        actions.push(UiAction::TogglePlayPause);
    }
    if kit::icon_key(&mut keys_ui, palette, Icon::Next, 34.0, 15.0, false, "Next song").clicked() {
        actions.push(UiAction::NextTrack);
    }

    if roomy {
        let line = Rect::from_min_max(pos2(keys.max.x + 6.0, bar.min.y), pos2(ends.min.x - 10.0, bar.max.y));
        let mut line_ui = ui.new_child(egui::UiBuilder::new().max_rect(line).layout(Layout::left_to_right(Align::Center)));
        render_compact_scrub(app, &mut line_ui, palette, line.width(), 38.0, false, actions);
    }
}

/// The song on the whole screen: its cover (or the scene of its genre), its name and the controls. The
/// controls can go away, and then the scene has the screen for itself.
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
    let watching = app.settings.overlay_controls_hidden;
    let full_t = anim::active_t_with_duration(ctx, Id::new("overlay_controls"), !watching, 0.30);
    let slim = slim_bar_rect(screen);
    let slim_up = watching && bar_awake(app, ctx, slim, &track.video_id);
    let slim_t = anim::active_t_with_duration(ctx, Id::new("overlay_slim_bar"), slim_up, 0.22);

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
            // Expand slightly to prevent 1px fractional-DPI rounding seams at viewport edges.
            painter.rect_filled(screen.expand(1.0), CornerRadius::ZERO, palette.bg_canvas);

            // Measure exact text metrics up front so the vertical stage fits at every DPI/UI scale.
            let show_spectrum = reactive.active;
            let scene = app.metal_stage_wanted() || app.tale_theme().is_some();
            let max_text_w = (stage_width(screen, scene) - 24.0).max(120.0);
            let title_font = kit::display(title_size(screen, scene));
            let title_galley = kit::layout_rows(ui, &track.title, title_font.clone(), theme::TEXT_PRIMARY, max_text_w, 1);
            let title_h = title_galley.size().y.ceil();

            let links = track.artist_links();
            let (artist_measured_w, artist_measured_h) = measure_artists_size(painter, &links, 15.0);
            let artist_h = artist_measured_h.ceil().max(18.0);
            let artist_w = (artist_measured_w + 1.0).min(max_text_w);

            let album_text = track.album.as_deref().filter(|a| !a.is_empty());
            let album_h = album_text.map_or(0.0, |album| {
                WidgetText::from(RichText::new(album).size(13.5).color(theme::TEXT_SECONDARY))
                    .into_galley(ui, Some(TextWrapMode::Truncate), max_text_w, TextStyle::Body)
                    .size()
                    .y
                    .ceil()
                    .max(15.0)
            });

            let layout = compute_stage_layout(
                screen,
                scene,
                show_spectrum,
                album_text.is_some(),
                title_h,
                artist_h,
                album_h,
                if app.settings.custom_progress_bar_enabled { CUSTOM_SCRUB_ROW_HEIGHT } else { SCRUB_ROW_HEIGHT },
            );

            let boost = if reactive.active {
                (reactive.bass * 0.65 + reactive.rms * 0.35 + reactive.drop_flash * 0.55)
                    * reactive.intensity
            } else {
                0.0
            };
            let stage_on = app.metal_stage_wanted();
            if stage_on {
                if !app.metal_stage.has_art() {
                    // The band still tunes its instruments: the wall is better than an empty screen.
                    kit::paint_wall(painter, screen, &palette, boost);
                }
                // Behind the song title: from below the artwork down to the control deck.
                let shade = Rect::from_min_max(
                    pos2(layout.stage_rect.center().x - 210.0, layout.stage_rect.min.y + layout.base_side + 6.0),
                    pos2(layout.stage_rect.center().x + 210.0, layout.stage_rect.min.y + layout.base_side + 118.0),
                );
                app.metal_stage.paint(painter, screen, (!watching).then_some(shade));
            }
            let story_on = app.tale_theme().is_some();
            if story_on {
                let title = Rect::from_min_max(
                    pos2(layout.stage_rect.center().x - 190.0, layout.stage_rect.min.y + layout.base_side + 14.0),
                    pos2(layout.stage_rect.center().x + 190.0, layout.stage_rect.min.y + layout.base_side + 112.0),
                );
                // Some scenes show what is playing on a wall.
                let url = track.thumbnail_url.as_deref();
                let large = url.and_then(|u| app.art_cache.get_or_request_hires(u, ui.ctx())).map(|(id, _)| id);
                app.tale.cover = large.or_else(|| url.and_then(|u| app.art_cache.get_or_request(u, ui.ctx())));
                app.tale.paint(painter, screen, (!watching).then_some(title));
            }
            // Both bring their own light.
            let stage_on = stage_on || story_on;
            if !stage_on {
                kit::paint_wall(painter, screen, &palette, boost);
            }

            let base_side = layout.base_side;
            let small = Rect::from_min_size(pos2(layout.stage_rect.center().x - base_side * 0.5, layout.stage_rect.min.y), Vec2::splat(base_side));
            if stage_on {
                // A scene needs the room for itself: the cover comes and goes with the controls.
                if full_t > 0.01 {
                    let mut art_ui = ui.new_child(egui::UiBuilder::new().max_rect(small));
                    art_ui.multiply_opacity(full_t);
                    paint_cover(app, &art_ui, small, &track, &palette, &reactive, now_t, false);
                }
            } else {
                // Without controls the record grows into their place.
                let side = (screen.height() * 0.66).min(screen.width() * 0.52).max(ART_MIN_SIDE);
                let large = Rect::from_center_size(screen.center(), Vec2::splat(side));
                let mix = |a: Pos2, b: Pos2| a + (b - a) * full_t;
                paint_cover(app, ui, Rect::from_min_max(mix(large.min, small.min), mix(large.max, small.max)), &track, &palette, &reactive, now_t, true);
            }

            if slim_t > 0.01 {
                render_slim_bar(app, ui, slim, &track, &palette, slim_t, actions);
            }
            if watching && !slim_up && anim::is_window_focused(ctx) {
                ctx.set_cursor_icon(CursorIcon::None);
            }
            if full_t <= 0.01 {
                return;
            }

            let corner = Rect::from_min_max(pos2(screen.max.x - 320.0, screen.min.y + 14.0), pos2(screen.max.x - 18.0, screen.min.y + 54.0));
            let mut corner_ui = ui.new_child(egui::UiBuilder::new().max_rect(corner).layout(Layout::right_to_left(Align::Center)));
            corner_ui.multiply_opacity(full_t);
            corner_ui.spacing_mut().item_spacing.x = 8.0;
            let close = kit::icon_key(&mut corner_ui, &palette, Icon::Close, 38.0, 16.0, false, "Close (Esc)");
            if close.clicked() {
                actions.push(UiAction::CloseArtworkOverlay);
            }
            let hide = kit::key(&mut corner_ui, &palette, Some(Icon::ChevronDown), "Hide controls", Tone::Plain);
            let hide = hide.on_hover_text(if stage_on { "Only the show. Move the pointer to get a small bar back (H)" } else { "Only the record. Move the pointer to get a small bar back (H)" });
            if hide.clicked() {
                actions.push(UiAction::ToggleOverlayControls);
            }
            let corner = close.rect.union(hide.rect);

            let stage_w = layout.stage_rect.width();
            // Everything beside the cover, the title and the deck closes the overlay.
            let used_w = (base_side * (1.0 + RECORD_OUT)).max(title_galley.size().x).max(500.0).min(stage_w);
            content_rect_hit = Rect::from_center_size(layout.stage_rect.center(), vec2(used_w, layout.stage_rect.height())).expand(16.0);

            let mut stage_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(layout.stage_rect)
                    .layout(Layout::top_down(Align::Center)),
            );
            stage_ui.multiply_opacity(full_t);
            // Zero vertical item_spacing so compute_stage_layout accounts for every single pixel.
            stage_ui.spacing_mut().item_spacing.y = 0.0;
            Frame::new().inner_margin(Margin::ZERO).show(&mut stage_ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                // The cover is already there, see above.
                ui.allocate_exact_size(Vec2::splat(base_side), Sense::hover());
                if show_spectrum {
                    ui.add_space(layout.gap_art_to_spec);
                    let (spec_rect, _) = ui.allocate_exact_size(vec2(base_side.min(360.0), layout.spec_h), Sense::hover());
                    anim::paint_reactive_spectrum(ui.painter(), spec_rect, now_t, &palette, &reactive, 24);
                    ui.add_space(layout.gap_spec_to_title);
                } else {
                    ui.add_space(layout.gap_art_to_title);
                }

                // Title
                let (at, _) = ui.allocate_exact_size(title_galley.size(), Sense::hover());
                ui.painter().galley(at.min, title_galley, theme::TEXT_PRIMARY);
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
                            15.0,
                            theme::TEXT_PRIMARY,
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
                            RichText::new(album).size(13.5).color(theme::TEXT_SECONDARY),
                        )
                        .truncate(),
                    );
                }

                ui.add_space(layout.gap_meta_to_scrub);

                let deck_max = if app.settings.custom_progress_bar_enabled { 516.0 } else { 480.0 };
                let deck_w = (stage_w - 8.0).min(deck_max);
                let deck_h = layout.deck_pad_y * 2.0
                    + layout.scrub_h
                    + DECK_GAP_SCRUB_TO_TRANSPORT
                    + layout.transport_h
                    + DECK_GAP_TRANSPORT_TO_VOLUME
                    + VOLUME_ROW_HEIGHT;
                let (deck_rect, _) = ui.allocate_exact_size(vec2(deck_w, deck_h), Sense::hover());
                kit::paint_raised(ui.painter(), deck_rect, 16.0, &palette);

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
                    app.settings.custom_progress_bar_enabled,
                    actions,
                );
                deck_ui.add_space(DECK_GAP_SCRUB_TO_TRANSPORT);

                deck_ui.allocate_ui_with_layout(vec2(TRANSPORT_ROW_WIDTH, layout.transport_h), Layout::left_to_right(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = TRANSPORT_BTN_GAP;
                    let rate = |ui: &mut Ui, target: LikeStatus, on_icon, off_icon, add, remove| {
                        let on = track.like_status == target;
                        let lit = if target == LikeStatus::Liked { (kit::ink::PINK, theme::INK_DARK) } else { (palette.primary, palette.on_primary) };
                        if kit::icon_key_lit(ui, &palette, if on { on_icon } else { off_icon }, TRANSPORT_BTN_RATE, 16.5, on, lit, if on { remove } else { add }).clicked() {
                            Some(UiAction::RateTrack { video_id: track.video_id.clone(), target })
                        } else {
                            None
                        }
                    };
                    actions.extend(rate(ui, LikeStatus::Liked, Icon::ThumbsUpFilled, Icon::ThumbsUp, "Like", "Remove like"));
                    if kit::icon_key(ui, &palette, Icon::Prev, TRANSPORT_BTN_SKIP, 17.0, false, "Previous song").clicked() {
                        actions.push(UiAction::PrevTrack);
                    }
                    if kit::play_key(ui, &palette, is_playing, is_buffering, TRANSPORT_BTN_PLAY).clicked() {
                        actions.push(UiAction::TogglePlayPause);
                    }
                    if kit::icon_key(ui, &palette, Icon::Next, TRANSPORT_BTN_SKIP, 17.0, false, "Next song").clicked() {
                        actions.push(UiAction::NextTrack);
                    }
                    actions.extend(rate(ui, LikeStatus::Disliked, Icon::ThumbsDownFilled, Icon::ThumbsDown, "Dislike", "Remove dislike"));
                });

                deck_ui.add_space(DECK_GAP_TRANSPORT_TO_VOLUME);
                render_deck_volume_row(app, &mut deck_ui, &palette, inner_deck.width(), actions);
            });

            if backdrop_resp.clicked() {
                if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                    if !watching && !content_rect_hit.contains(pos) && !corner.expand(6.0).contains(pos) {
                        actions.push(UiAction::CloseArtworkOverlay);
                    }
                }
            }
        });
}

/// The cover on the screen, breathing a little with the bass. `record` puts its record beside it.
#[allow(clippy::too_many_arguments)]
fn paint_cover(app: &mut YtMusicApp, ui: &Ui, slot: Rect, track: &Track, palette: &AlbumPalette, reactive: &ReactiveFrame, now: f64, record: bool) {
    let bounce = if reactive.active {
        (1.0 + (reactive.bass * 0.028 + reactive.drop_flash * 0.022) * reactive.intensity).clamp(1.0, 1.06)
    } else {
        1.0
    };
    let side = slot.width() * bounce;
    let center = slot.center();
    let mut art = Rect::from_center_size(center, Vec2::splat(side));
    if record {
        art = art.translate(vec2(-side * RECORD_OUT * 0.5, 0.0));
        if reactive.active {
            anim::paint_drop_ripples(ui.painter(), center, side * 0.60, side * 0.36, palette, reactive);
            anim::paint_hot_aura_sparks(ui.painter(), center, side * 0.62, now, palette, reactive);
        }
        let label = track.thumbnail_url.as_deref().and_then(|u| app.art_cache.get_or_request(u, ui.ctx())).map_or(Label::Ink(palette.primary), Label::Art);
        let r = side * 0.48;
        let disc = pos2(art.max.x - r + side * RECORD_OUT, art.center().y);
        let playing = matches!(app.snapshot.status, PlaybackStatus::Playing);
        kit::soft_shadow(ui.painter(), Rect::from_center_size(disc, Vec2::splat(r * 2.0)), CornerRadius::same(r.min(255.0) as u8), 8, 22, 110);
        kit::paint_record(ui.painter(), disc, r, label, kit::record_turn(ui.ctx(), playing));
    }
    // The thumbnail is there at once, the large picture replaces it when it arrives.
    kit::soft_shadow(ui.painter(), art, CornerRadius::same(kit::SLEEVE_RADIUS), 12, 34, 150);
    app.art_cache.paint_hires_artwork(ui, art, track.thumbnail_url.as_deref(), CornerRadius::same(kit::SLEEVE_RADIUS), &track.video_id);
    kit::sleeve_edges(ui.painter(), art);
}

fn render_compact_scrub(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    width: f32,
    height: f32,
    custom_bar: bool,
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
    let dur_label = if dur_ms > 0 { format_ms(dur_ms) } else { "0:00".to_owned() };
    let font = kit::bold(13.0);
    let time_w = if dur_ms >= 3_600_000 { 56.0 } else { 38.0 };
    // The custom bars paint a little beyond both ends of their rail.
    let gap = if custom_bar { BAR_SIDE + 3.0 } else { 10.0 };
    let bar_w = (width - time_w * 2.0 - gap * 2.0).max(80.0);
    let bar_up = if height < CUSTOM_SCRUB_ROW_HEIGHT { COMPACT_BAR_UP } else { BAR_UP };
    let height = if custom_bar {
        ui.add_space(height - CUSTOM_RAIL_ROW);
        CUSTOM_RAIL_ROW
    } else {
        height
    };

    ui.allocate_ui_with_layout(
        vec2(width, height),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.allocate_ui_with_layout(
                vec2(time_w, height),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.label(RichText::new(&pos_label).font(font.clone()).color(theme::TEXT_PRIMARY));
                },
            );
            let bar_hit_h = if custom_bar { height - 6.0 } else { 24.0 };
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
                let bar = Rect::from_center_size(rect.center(), vec2(bar_w, 8.0));
                views::player_bar::paint_groove(ui.painter(), palette, bar, progress, 0.0, hover_t.max(drag_t), dur_ms > 0);
            }

            ui.allocate_ui_with_layout(
                vec2(time_w, height),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.label(RichText::new(&dur_label).font(font.clone()).color(theme::TEXT_SECONDARY));
                },
            );
        },
    );
}

fn render_deck_volume_row(app: &YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, width: f32, actions: &mut Vec<UiAction>) {
    let muted = app.snapshot.muted;
    let volume = if muted { 0.0 } else { app.snapshot.volume.clamp(0.0, 1.0) };
    let row_w = (width - 28.0).clamp(200.0, 340.0);
    ui.allocate_ui_with_layout(vec2(row_w, VOLUME_ROW_HEIGHT), Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let color = if muted { palette.pop } else { theme::TEXT_SECONDARY };
        if icons::icon_button(ui, views::player_bar::volume_icon(volume), 30.0, 17.0, color, theme::TEXT_PRIMARY, None, if muted { "Unmute (M)" } else { "Mute (M)" }).clicked() {
            actions.push(UiAction::ToggleMute);
        }
        if let Some(v) = views::player_bar::volume_slider(ui, palette, volume, row_w - 38.0) {
            actions.push(UiAction::SetVolume(v));
        }
    });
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
            for (scene, show_spectrum) in [(false, false), (false, true), (true, false), (true, true)] {
                for (has_album, scrub_h) in [(false, SCRUB_ROW_HEIGHT), (true, SCRUB_ROW_HEIGHT), (true, CUSTOM_SCRUB_ROW_HEIGHT)] {
                    let title_h = title_size(screen, scene) * 1.45;
                    let layout = compute_stage_layout(screen, scene, show_spectrum, has_album, title_h, 20.0, 16.0, scrub_h);
                    assert!(layout.base_side <= art_max(screen, scene) && layout.base_side * (1.0 + RECORD_OUT) < screen.width());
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
        let layout = compute_stage_layout(screen, true, true, true, 28.0, 20.0, 16.0, CUSTOM_SCRUB_ROW_HEIGHT);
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
                + TRANSPORT_BTN_PLAY
                + 4.0 * TRANSPORT_BTN_GAP
        );
    }
}
