use std::time::{Duration, Instant};

use egui::{Align, Align2, CornerRadius, CursorIcon, FontId, Frame, Layout, Rect, RichText, ScrollArea, Sense, Ui, Vec2, pos2, vec2};
use ytm_core::{LyricLine, Lyrics, PlaybackStatus};

use crate::anim;
use crate::app::{UiAction, YtMusicApp};
use crate::icons::Icon;
use crate::kit::{self, Label, Tone, Weight};
use crate::theme::{self, AlbumPalette};
use crate::views::{self, place};

const MANUAL_SCROLL_PAUSE: Duration = Duration::from_secs(4);
/// How far one press moves the words in time.
const TIMING_STEP_MS: i64 = 250;

/// The words of the song, big enough to sing along from the other side of the room.
pub fn render_full(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    Frame::new().inner_margin(views::PAGE_MARGIN).show(ui, |ui| {
        let timed = matches!(app.lyrics_state.lyrics, Lyrics::Synced { .. }) && app.snapshot.current_track.is_some();
        let offset = app.lyrics_state.offset_ms;
        views::page_header(app, ui, actions, place::LYRICS, "Lyrics", |ui, actions| {
            if timed {
                render_timing(ui, &palette, offset, actions);
            }
        });

        if ui.available_width() < 640.0 || app.snapshot.current_track.is_none() {
            render_words(app, ui, &palette, false, actions);
            return;
        }
        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 34.0;
            ui.allocate_ui_with_layout(vec2(264.0, height), Layout::top_down(Align::LEFT), |ui| render_record_column(app, ui, &palette, actions));
            ui.allocate_ui_with_layout(vec2(ui.available_width(), height), Layout::top_down(Align::LEFT), |ui| {
                render_words(app, ui, &palette, false, actions);
            });
        });
    });
}

/// The same words in a drawer, to keep the page beside it in use.
pub fn render_side_panel(app: &mut YtMusicApp, ctx: &egui::Context, open_t: f32, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    let width = (ctx.content_rect().width() * 0.36).clamp(280.0, 380.0);
    views::drawer(ctx, "karaoke_side_panel", &palette, app.player_bar_height(), width, open_t, |ui| {
        ui.horizontal(|ui| {
            let (sticker, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
            kit::paint_icon_sticker(ui.painter(), sticker, place::LYRICS.0, place::LYRICS.1, -0.09);
            ui.label(RichText::new("Lyrics").size(20.0).display().color(theme::TEXT_PRIMARY));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if kit::icon_key(ui, &palette, Icon::Close, 31.0, 13.0, false, "Close (L)").clicked() {
                    actions.push(UiAction::ToggleKaraokePanel);
                }
                if kit::icon_key(ui, &palette, Icon::Expand, 31.0, 14.0, false, "Open as a page").clicked() {
                    actions.push(UiAction::OpenFullKaraoke);
                }
            });
        });
        ui.add_space(10.0);
        if matches!(app.lyrics_state.lyrics, Lyrics::Synced { .. }) {
            ui.horizontal(|ui| render_timing(ui, &palette, app.lyrics_state.offset_ms, actions));
            ui.add_space(6.0);
        }
        render_words(app, ui, &palette, true, actions);
    });
}

/// The record that plays, with its name, beside the words.
fn render_record_column(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let Some(track) = app.snapshot.current_track.clone() else { return };
    let playing = matches!(app.snapshot.status, PlaybackStatus::Playing);
    let side = 198.0;
    ui.add_space(8.0);
    let (rect, response) = ui.allocate_exact_size(vec2(side * 1.33, side), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Open full screen");
    let hover_t = anim::hover_t(ui.ctx(), response.id.with("h"), response.hovered());
    let cover = Rect::from_min_size(rect.min, Vec2::splat(side));
    let reactive = anim::reactive_frame(ui.ctx());
    if reactive.active {
        anim::paint_drop_ripples(ui.painter(), cover.center(), side * 0.52, side * 0.30, palette, &reactive);
    }
    let label = track.thumbnail_url.as_deref().and_then(|u| app.art_cache.get_or_request(u, ui.ctx())).map_or(Label::Ink(palette.primary), Label::Art);
    let disc = pos2(cover.max.x - side * (0.19 - 0.04 * hover_t), cover.center().y);
    kit::paint_record(ui.painter(), disc, side * 0.475, label, kit::record_turn(ui.ctx(), playing));
    views::paint_sleeve(app, ui, cover, track.thumbnail_url.as_deref(), &track.video_id, hover_t);
    if response.clicked() {
        actions.push(UiAction::OpenArtworkOverlay);
    }

    ui.add_space(18.0);
    let galley = kit::layout_title(ui, &track.title, kit::display(23.0), ui.available_width(), 3);
    let (at, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(at.min, galley, theme::TEXT_PRIMARY);
    ui.add_space(2.0);
    views::clickable_artists_line(ui, palette, &track.artist_links(), 15.0, theme::TEXT_SECONDARY, actions);
    if let Some(album) = track.album.as_deref().filter(|a| !a.is_empty()) {
        ui.add(egui::Label::new(RichText::new(album).size(13.5).color(theme::TEXT_MUTED)).truncate());
    }
    if reactive.active {
        ui.add_space(14.0);
        let (bars, _) = ui.allocate_exact_size(vec2(side, 22.0), Sense::hover());
        anim::paint_reactive_spectrum(ui.painter(), bars, anim::anim_time(ui.ctx()), palette, &reactive, 16);
    }
    ui.add_space(14.0);
    let hint = match app.lyrics_state.lyrics {
        Lyrics::Synced { .. } => "Click a line to jump there.",
        Lyrics::Plain { .. } => "These words have no timing, so they do not move with the song.",
        _ => return,
    };
    ui.add(egui::Label::new(RichText::new(hint).size(13.5).color(theme::TEXT_SECONDARY)).wrap());
}

/// Moves the words in time when they come too early or too late.
fn render_timing(ui: &mut Ui, palette: &AlbumPalette, offset_ms: i64, actions: &mut Vec<UiAction>) {
    ui.spacing_mut().item_spacing.x = 5.0;
    // Minus stays on the left, also in a row that fills up from the right.
    let order = if ui.layout().prefer_right_to_left() { [2, 1, 0] } else { [0, 1, 2] };
    for part in order {
        match part {
            0 => {
                if kit::small_key(ui, palette, None, "-0.25", Tone::Plain).on_hover_text("The words come too early: show them 0.25 seconds later").clicked() {
                    actions.push(UiAction::AdjustLyricsOffset(-TIMING_STEP_MS));
                }
            }
            1 => {
                let text = timing_text(offset_ms);
                if offset_ms == 0 {
                    let (rect, _) = ui.allocate_exact_size(vec2(58.0, 31.0), Sense::hover());
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(13.0), theme::TEXT_SECONDARY);
                } else if kit::small_key(ui, palette, None, &text, Tone::Accent).on_hover_text("Back to the original timing").clicked() {
                    actions.push(UiAction::ResetLyricsOffset);
                }
            }
            _ => {
                if kit::small_key(ui, palette, None, "+0.25", Tone::Plain).on_hover_text("The words come too late: show them 0.25 seconds sooner").clicked() {
                    actions.push(UiAction::AdjustLyricsOffset(TIMING_STEP_MS));
                }
            }
        }
    }
}

/// The offset is added to the clock of the song, so a positive one brings the words sooner.
fn timing_text(offset_ms: i64) -> String {
    match offset_ms {
        0 => "0.00 s".to_owned(),
        o => format!("{:+.2} s", o as f32 / 1000.0),
    }
}

fn render_words(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, compact: bool, actions: &mut Vec<UiAction>) {
    if app.snapshot.current_track.is_none() {
        kit::notice(ui, palette, place::LYRICS, "Ready to sing", "Play a song and its words show up here, moving with the music.");
        return;
    }
    if app.lyrics_state.loading {
        kit::loading(ui, palette, "Looking for the words");
        return;
    }
    // Taken out for this frame instead of copied.
    let lyrics = std::mem::replace(&mut app.lyrics_state.lyrics, Lyrics::Unavailable);
    match &lyrics {
        Lyrics::Synced { lines, .. } if !lines.is_empty() => {
            let clock = (app.effective_position_ms() as i64 + app.lyrics_state.offset_ms).max(0) as u64;
            render_timed(app, ui, palette, lines, lyrics.active_line_index(clock), clock, compact, actions);
        }
        Lyrics::Plain { text, .. } => {
            ScrollArea::vertical().id_salt(("plain_lyrics", compact)).auto_shrink([false, false]).show(ui, |ui| {
                ui.add_space(8.0);
                ui.spacing_mut().item_spacing.y = if compact { 5.0 } else { 7.0 };
                for line in text.lines() {
                    if line.trim().is_empty() {
                        ui.add_space(14.0);
                    } else {
                        ui.label(RichText::new(line).size(if compact { 16.0 } else { 20.0 }).color(theme::TEXT_PRIMARY));
                    }
                }
                ui.add_space(60.0);
            });
        }
        Lyrics::Instrumental => kit::notice(ui, palette, (place::LYRICS.0, Icon::MusicNote), "No words in this one", "It is an instrumental. Hum along."),
        Lyrics::Synced { .. } | Lyrics::Unavailable => {
            let (title, text) = if app.lyrics_state.failed {
                ("Lyrics did not arrive", "One of the lyrics services does not answer right now.")
            } else {
                ("No lyrics found", "Neither YouTube Music nor LRCLIB has the words of this song.")
            };
            kit::notice(ui, palette, place::LYRICS, title, text);
            ui.vertical_centered(|ui| {
                if kit::key(ui, palette, Some(Icon::Refresh), "Look again", Tone::Accent).clicked() {
                    actions.push(UiAction::FindLyricsAgain);
                }
            });
        }
    }
    app.lyrics_state.lyrics = lyrics;
}

#[allow(clippy::too_many_arguments)]
fn render_timed(
    app: &mut YtMusicApp,
    ui: &mut Ui,
    palette: &AlbumPalette,
    lines: &[LyricLine],
    active_idx: Option<usize>,
    clock_ms: u64,
    compact: bool,
    actions: &mut Vec<UiAction>,
) {
    let stage = ui.available_rect_before_wrap();
    let pointer_in = ui.rect_contains_pointer(stage);
    let wheel = ui.input(|i| i.raw_scroll_delta.y.abs());
    let dragging = pointer_in && ui.input(|i| i.pointer.is_decidedly_dragging());
    if (pointer_in && wheel > 0.5) || dragging {
        app.lyrics_state.manual_scroll_until = Some(Instant::now() + MANUAL_SCROLL_PAUSE);
    }
    let manual = app.lyrics_state.manual_scroll_until.is_some_and(|until| Instant::now() < until);
    if !manual {
        app.lyrics_state.manual_scroll_until = None;
    }

    let jump = app.lyrics_state.force_resync;
    let follow = !manual && (active_idx != app.lyrics_state.last_active_idx || jump);
    let mut centered = false;

    ScrollArea::vertical().id_salt(("synced_karaoke_scroll", compact)).auto_shrink([false, false]).show(ui, |ui| {
        let view = ui.clip_rect();
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.add_space(if compact { 16.0 } else { (view.height() * 0.20).clamp(16.0, 130.0) });
        for (idx, line) in lines.iter().enumerate() {
            let active = active_idx == Some(idx);
            let past = active_idx.is_some_and(|a| idx < a);
            let done = if active { compute_line_progress(clock_ms, line.start_ms, line.end_ms) } else { f32::from(u8::from(past)) };
            let response = if is_interlude_line(&line.text) {
                render_break(ui, palette, active, past, done, compact)
            } else {
                render_line(ui, palette, idx, compact, &line.text, active, past, done)
            };
            if active {
                centered = (response.rect.center().y - view.center().y).abs() < 40.0;
                if follow {
                    let target = response.rect.expand2(vec2(0.0, 20.0));
                    if jump {
                        ui.scroll_to_rect_animation(target, Some(Align::Center), egui::style::ScrollAnimation::none());
                    } else {
                        ui.scroll_to_rect(target, Some(Align::Center));
                    }
                }
            }
            if response.clicked() {
                app.lyrics_state.manual_scroll_until = None;
                app.lyrics_state.force_resync = true;
                actions.push(UiAction::SeekMs(compute_seek_target_ms(line.start_ms, app.lyrics_state.offset_ms)));
            }
        }
        ui.add_space(if compact { 80.0 } else { view.height() * 0.45 });
    });

    app.lyrics_state.last_active_idx = active_idx;
    if follow && (!jump || centered) {
        app.lyrics_state.force_resync = false;
    }
    if manual {
        let at = Rect::from_center_size(pos2(stage.center().x, stage.max.y - 34.0), vec2(170.0, 37.0));
        let mut key_ui = ui.new_child(egui::UiBuilder::new().max_rect(at).layout(Layout::top_down(Align::Center)));
        if kit::key(&mut key_ui, palette, Some(Icon::Microphone), "Follow the song", Tone::Accent).clicked() {
            app.lyrics_state.manual_scroll_until = None;
            app.lyrics_state.force_resync = true;
        }
    }
}

/// Computes normalized intra-line karaoke sweep progress in `[0.0, 1.0]`.
pub fn compute_line_progress(effective_ms: u64, start_ms: u64, end_ms: u64) -> f32 {
    let span = end_ms.saturating_sub(start_ms).max(1);
    let elapsed = effective_ms.saturating_sub(start_ms);
    (elapsed as f32 / span as f32).clamp(0.0, 1.0)
}

/// Computes playback seek target in milliseconds when clicking a lyric line with `offset_ms` active.
pub fn compute_seek_target_ms(line_start_ms: u64, offset_ms: i64) -> u64 {
    (line_start_ms as i64 - offset_ms).max(0) as u64
}

fn is_interlude_line(text: &str) -> bool {
    matches!(text.trim(), "" | "♪" | "♫" | "•••" | "...")
}

/// A break without words: three beats that fill up.
fn render_break(ui: &mut Ui, palette: &AlbumPalette, active: bool, past: bool, done: f32, compact: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), if compact { 34.0 } else { 46.0 }), Sense::click());
    if ui.is_rect_visible(rect) {
        let r = if compact { 4.5 } else { 6.0 };
        for i in 0..3 {
            let fill = if active { (done * 3.0 - i as f32).clamp(0.0, 1.0) } else { 0.0 };
            let rest = theme::with_alpha(theme::TEXT_PRIMARY, if past { 70 } else { 110 });
            let at = pos2(rect.min.x + 14.0 + r + i as f32 * r * 3.6, rect.center().y);
            ui.painter().circle_filled(at, r * (1.0 + 0.35 * fill), theme::lerp_rgba(rest, palette.pop, fill));
        }
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// One line. The one being sung is set in the poster letter and fills with yellow, word by word.
#[allow(clippy::too_many_arguments)]
fn render_line(ui: &mut Ui, palette: &AlbumPalette, idx: usize, compact: bool, text: &str, active: bool, past: bool, done: f32) -> egui::Response {
    let id = ui.make_persistent_id(("karaoke_line", compact, idx));
    let active_t = anim::active_t_with_duration(ui.ctx(), id.with("act"), active, 0.20);
    let pad = vec2(14.0, if active { 9.0 } else { 6.0 });
    let font = match (active, compact) {
        (true, false) => kit::display(31.0),
        (true, true) => kit::display(21.0),
        (false, false) => kit::bold(21.0),
        (false, true) => kit::bold(16.0),
    };
    let rest = theme::with_alpha(theme::TEXT_PRIMARY, if past { 92 } else { 150 });
    let base = theme::lerp_rgba(rest, theme::with_alpha(theme::TEXT_PRIMARY, 140), active_t);
    let width = ui.available_width();
    let galley = ui.painter().layout(text.to_owned(), font, base, (width - pad.x * 2.0).max(120.0));
    let (rect, response) = ui.allocate_exact_size(vec2(width, galley.size().y + pad.y * 2.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover_t = anim::hover_t(ui.ctx(), id.with("hov"), response.hovered());
        if hover_t > 0.01 && !active {
            let patch = Rect::from_min_size(rect.min, vec2((galley.size().x + pad.x * 2.0).min(width), rect.height()));
            ui.painter().rect_filled(patch, CornerRadius::same(9), theme::with_alpha(palette.bg_hover, (hover_t * 255.0) as u8));
        }
        let at = rect.min + pad;
        ui.painter().galley_with_override_text_color(at, galley.clone(), theme::lerp_rgba(base, theme::TEXT_PRIMARY, if active { 0.0 } else { hover_t }));
        if active {
            let total: f32 = galley.rows.iter().map(|r| r.rect().width()).sum();
            let mut left = total * done;
            for row in &galley.rows {
                let row = row.rect().translate(at.to_vec2());
                let sung = left.clamp(0.0, row.width());
                left = (left - row.width()).max(0.0);
                if sung > 0.5 {
                    let clip = Rect::from_min_max(row.min - vec2(2.0, 3.0), pos2(row.min.x + sung, row.max.y + 4.0)).intersect(ui.clip_rect());
                    ui.painter().with_clip_rect(clip).galley_with_override_text_color(at, galley.clone(), palette.pop);
                }
            }
        }
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn karaoke_progress_clamps_smoothly() {
        assert_eq!(compute_line_progress(1000, 2000, 4000), 0.0);
        assert!((compute_line_progress(3000, 2000, 4000) - 0.5).abs() < 1e-5);
        assert_eq!(compute_line_progress(5000, 2000, 4000), 1.0);
        assert_eq!(compute_line_progress(2000, 2000, 2000), 0.0);
    }

    #[test]
    fn karaoke_seek_applies_timing_offset() {
        assert_eq!(compute_seek_target_ms(10_000, 0), 10_000);
        assert_eq!(compute_seek_target_ms(10_000, 500), 9_500);
        assert_eq!(compute_seek_target_ms(10_000, -500), 10_500);
        assert_eq!(compute_seek_target_ms(200, 500), 0);
    }

    #[test]
    fn timing_keys_match_what_the_offset_does() {
        // A line that starts at 10 s is already on at 9.75 s when the offset is +250 ms.
        assert_eq!(compute_seek_target_ms(10_000, TIMING_STEP_MS), 9_750);
        assert_eq!(timing_text(TIMING_STEP_MS), "+0.25 s");
        assert_eq!(timing_text(-TIMING_STEP_MS), "-0.25 s");
        assert_eq!(timing_text(0), "0.00 s");
    }
}
