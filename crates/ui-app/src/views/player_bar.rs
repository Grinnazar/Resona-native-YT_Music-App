use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Layout, Rect, RichText, Sense, Ui, Vec2, pos2, vec2,
};
use ytm_core::{LikeStatus, PlaybackStatus, RepeatMode, format_ms};

use crate::anim;
use crate::app::{NavTab, UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::kit::{self, Label, Weight, ink};
use crate::progress_bar::{BAR_DOWN, BAR_SIDE, BAR_UP, BarTouch};
use crate::theme::{self, AlbumPalette};
use crate::views;

/// Height of the front edge of the counter.
const LIP: f32 = 3.0;
/// Height of the row around the rail of an animated genre bar that listens to the pointer.
const CUSTOM_ROW: f32 = 46.0;

/// The counter: what is playing on the left, the keys in the middle, tools on the right.
pub fn render(app: &mut YtMusicApp, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    let custom = app.settings.custom_progress_bar_enabled;

    egui::TopBottomPanel::bottom("bottom_player_bar")
        .exact_height(app.player_bar_height())
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new())
        .show(ctx, |ui| {
            let dock = ui.max_rect();
            ui.painter().rect_filled(dock, CornerRadius::ZERO, palette.bg_surface);
            kit::paint_grain(ui.painter(), dock, CornerRadius::ZERO, 1.0);
            // The front edge of the counter catches the light.
            let lip = Rect::from_min_size(dock.min, vec2(dock.width(), LIP));
            ui.painter().rect_filled(lip, CornerRadius::ZERO, palette.key);

            let mut content = dock.shrink2(vec2(18.0, 0.0));
            content.min.y += LIP;
            if custom {
                // Waves, leaves and sparks reach this far up: all of it is still on the counter.
                let rail = dock.min.y + LIP + BAR_UP;
                let row = Rect::from_center_size(pos2(dock.center().x, rail), vec2(dock.width() - 20.0, CUSTOM_ROW));
                render_scrub(app, ui, &palette, row, actions);
                content.min.y = row.max.y;
            }

            // Three columns that never overflow, also at 150 % scale.
            let total = content.width().max(300.0);
            let small = total < 760.0;
            let mut left_w = (total * 0.28).clamp(if small { 170.0 } else { 236.0 }, 400.0);
            let mut right_w = (total * 0.28).clamp(if small { 214.0 } else { 268.0 }, 400.0);
            if !small {
                // On a middle-sized window the name of the song gets the room that the slider can spare.
                left_w = left_w.max((total - right_w - 340.0).min(320.0));
            }
            let sides = (total - 250.0).max(160.0);
            if left_w + right_w > sides {
                let k = sides / (left_w + right_w);
                left_w *= k;
                right_w *= k;
            }
            let column = |x: f32, w: f32| Rect::from_min_size(pos2(x, content.min.y), vec2(w, content.height()));
            let left = column(content.min.x, left_w);
            let right = column(content.max.x - right_w, right_w);
            let center = column(left.max.x, total - left_w - right_w);

            let mut left_ui = ui.new_child(egui::UiBuilder::new().max_rect(left));
            render_now_playing(app, &mut left_ui, &palette, actions);
            render_transport(app, ui, &palette, center, custom, actions);
            let mut right_ui = ui.new_child(egui::UiBuilder::new().max_rect(right));
            render_tools(app, &mut right_ui, &palette, actions);
        });
}

/// The progress bar: a groove with a slider by default, or the animated bar of the song's genre when
/// that extra is switched on. Click or drag anywhere on it to move in the song.
fn render_scrub(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, hit_rect: Rect, actions: &mut Vec<UiAction>) {
    let custom_bar = app.settings.custom_progress_bar_enabled;
    let response = ui.interact(hit_rect, ui.id().with("scrub"), Sense::click_and_drag());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);

    let dur_ms = app.snapshot.duration_ms;
    let pos_ms_f64 = app.effective_position_ms_f64();
    let pos_ms = pos_ms_f64.round().max(0.0) as u64;
    let forced_hover = app.demo_scrub_hover && !app.auth_modal.open;
    let hovered = response.hovered() || response.dragged() || forced_hover;

    // The custom bars paint a little beyond both ends of their rail, but stay on the counter.
    let inset = if custom_bar { BAR_SIDE + 2.0 } else { SLIDER_W * 0.5 };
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
            Rect::from_min_max(pos2(hit_rect.min.x, hit_rect.center().y - 4.0), pos2(hit_rect.max.x, hit_rect.center().y + 4.0))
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

            // On `Order::Middle`, so splashes may fall in front of the cover and the keys, but stay
            // below popups, drawers and tooltips.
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
            let buffered = if dur_ms > 0 && app.snapshot.buffered_bytes > 0 {
                let est_total_bytes = ((dur_ms as f32 / 1000.0) * 16_384.0).max(1.0);
                (progress + (app.snapshot.buffered_bytes as f32 / est_total_bytes)).clamp(progress, 1.0)
            } else {
                progress
            };
            paint_groove(ui.painter(), palette, bar_rect, progress, buffered, hover_t.max(drag_t), dur_ms > 0);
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
                    let galley = tip_overlay.layout_no_wrap(format_ms(preview_ms), kit::bold(13.0), theme::INK_DARK);
                    let size = galley.size() + vec2(16.0, 6.0);
                    let tip_x = preview_x.clamp(bar_rect.left() + size.x * 0.5, bar_rect.right() - size.x * 0.5);
                    let lift = if custom_bar { 46.0 } else { 27.0 } - (1.0 - tip_alpha) * 3.0;
                    let tip_rect = Rect::from_center_size(pos2(tip_x, bar_rect.center().y - lift), size);
                    let a = (tip_alpha * 255.0) as u8;
                    tip_overlay.rect_filled(tip_rect, CornerRadius::same(6), theme::with_alpha(kit::ink::CREAM, a));
                    tip_overlay.galley_with_override_text_color(tip_rect.min + vec2(8.0, 3.0), galley, theme::with_alpha(theme::INK_DARK, a));
                }
            }
        }
    }
}

const SLIDER_W: f32 = 12.0;

/// A groove cut into the counter, filled with the colour of the record up to a sliding key.
pub fn paint_groove(painter: &egui::Painter, palette: &AlbumPalette, bar: Rect, progress: f32, buffered: f32, hover_t: f32, live: bool) {
    let cr = CornerRadius::same((bar.height() * 0.5) as u8);
    let part = |f: f32| Rect::from_min_size(bar.min, vec2((bar.width() * f.clamp(0.0, 1.0)).max(bar.height()), bar.height()));
    painter.rect_filled(bar, cr, palette.tray);
    if buffered > progress + 0.005 {
        painter.rect_filled(part(buffered), cr, palette.key);
    }
    if !live {
        return;
    }
    if progress > 0.0 {
        painter.rect_filled(part(progress), cr, theme::blend_rgb(palette.primary, Color32::WHITE, hover_t * 0.14));
    }
    let x = (bar.min.x + bar.width() * progress).clamp(bar.min.x + SLIDER_W * 0.5, bar.max.x - SLIDER_W * 0.5);
    let size = vec2(SLIDER_W, 20.0) + Vec2::splat(hover_t * 2.0);
    let knob = Rect::from_center_size(pos2(x, bar.center().y + 0.5), size);
    let top = kit::paint_key(painter, knob, 4.0, kit::ink::CREAM, 2.5, 0.0);
    painter.vline(top.center().x, top.shrink(5.0).y_range(), egui::Stroke::new(1.4_f32, theme::with_alpha(theme::INK_DARK, 90)));
}

fn render_now_playing(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let area = ui.max_rect();
    let side = (area.height() - 24.0).clamp(46.0, 62.0);
    let cover = Rect::from_min_size(pos2(area.min.x, area.center().y - side * 0.5), Vec2::splat(side));
    let Some(track) = app.snapshot.current_track.clone() else {
        ui.painter().rect_filled(cover, CornerRadius::same(kit::SLEEVE_RADIUS), palette.key);
        kit::paint_record(ui.painter(), cover.center(), side * 0.40, Label::Ink(palette.primary), 0.6);
        let x = cover.max.x + 14.0;
        let room = area.max.x - x - 6.0;
        kit::paint_line(ui, pos2(x, area.center().y - 10.0), Align2::LEFT_CENTER, "Nothing playing", kit::bold(14.5), theme::TEXT_PRIMARY, room);
        kit::paint_line(ui, pos2(x, area.center().y + 10.0), Align2::LEFT_CENTER, "Pick any cover to start", egui::FontId::proportional(13.0), theme::TEXT_SECONDARY, room);
        return;
    };
    let is_playing = matches!(app.snapshot.status, PlaybackStatus::Playing);

    // The record is out of its sleeve and turns while the song plays. Click to see it big.
    let out = side * 0.30;
    let hit = Rect::from_min_max(cover.min, pos2(cover.max.x + out, cover.max.y));
    let resp = ui.interact(hit, ui.id().with("cover"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let hover_t = anim::hover_t(ui.ctx(), resp.id.with("h"), resp.hovered());
    let reactive = anim::reactive_frame(ui.ctx());
    if reactive.active {
        anim::paint_drop_ripples(ui.painter(), cover.center(), side * 0.52, 18.0, palette, &reactive);
    }
    let label = track.thumbnail_url.as_deref().and_then(|u| app.art_cache.get_or_request(u, ui.ctx())).map_or(Label::Ink(palette.primary), Label::Art);
    let r = side * 0.475;
    kit::paint_record(ui.painter(), pos2(cover.max.x - r + out, cover.center().y), r, label, kit::record_turn(ui.ctx(), is_playing));
    views::paint_sleeve(app, ui, cover, track.thumbnail_url.as_deref(), &track.video_id, hover_t);
    if hover_t > 0.02 {
        ui.painter().rect_filled(cover, CornerRadius::same(kit::SLEEVE_RADIUS), Color32::from_black_alpha((hover_t * 130.0) as u8));
        let icon = Rect::from_center_size(cover.center(), Vec2::splat(22.0));
        icons::paint_icon(ui.painter(), icon, Icon::Expand, theme::with_alpha(theme::TEXT_PRIMARY, (hover_t * 255.0) as u8));
    }
    if resp.on_hover_text("Open full screen").clicked() {
        actions.push(UiAction::OpenArtworkOverlay);
    }

    let x = hit.max.x + 12.0;
    let thumbs = 72.0;
    let text = Rect::from_min_max(pos2(x, area.center().y - 20.0), pos2(area.max.x - thumbs - 8.0, area.center().y + 22.0));
    let mut text_ui = ui.new_child(egui::UiBuilder::new().max_rect(text).layout(Layout::top_down(Align::LEFT)));
    text_ui.spacing_mut().item_spacing.y = 2.0;
    text_ui.add(egui::Label::new(RichText::new(&track.title).size(14.5).bold().color(theme::TEXT_PRIMARY)).truncate()).on_hover_text(&track.title);
    views::clickable_artists_line(&mut text_ui, palette, &track.artist_links(), 13.0, theme::TEXT_SECONDARY, actions);

    let rate = Rect::from_min_max(pos2(area.max.x - thumbs, area.center().y - 17.0), pos2(area.max.x, area.center().y + 17.0));
    let mut rate_ui = ui.new_child(egui::UiBuilder::new().max_rect(rate).layout(Layout::left_to_right(Align::Center)));
    rate_ui.spacing_mut().item_spacing.x = 4.0;
    for (target, on_icon, off_icon, add, remove) in [
        (LikeStatus::Liked, Icon::ThumbsUpFilled, Icon::ThumbsUp, "Like", "Remove like"),
        (LikeStatus::Disliked, Icon::ThumbsDownFilled, Icon::ThumbsDown, "Dislike", "Remove dislike"),
    ] {
        let on = track.like_status == target;
        // Liked is pink everywhere, like the heart of the Liked songs page.
        let lit = if target == LikeStatus::Liked { ink::PINK } else { theme::TEXT_PRIMARY };
        let color = if on { lit } else { theme::TEXT_SECONDARY };
        let clicked = icons::like_icon_button(
            &mut rate_ui,
            if on { on_icon } else { off_icon },
            32.0,
            16.0,
            color,
            if on { lit } else { theme::TEXT_PRIMARY },
            None,
            if on { remove } else { add },
            &track.video_id,
        )
        .clicked();
        if clicked {
            actions.push(UiAction::RateTrack { video_id: track.video_id.clone(), target });
        }
    }
}

fn render_transport(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, area: Rect, custom: bool, actions: &mut Vec<UiAction>) {
    let playing = matches!(app.snapshot.status, PlaybackStatus::Playing);
    let buffering = matches!(app.snapshot.status, PlaybackStatus::Buffering);
    let dur_ms = app.snapshot.duration_ms;

    let (play, row_h) = (46.0, 50.0);
    let gap = 8.0;
    let row_w = play + 36.0 * 4.0 + gap * 4.0;
    let time_h = 22.0;
    let top = area.center().y - (row_h + time_h) * 0.5 + 1.0;
    let row = Rect::from_min_size(pos2(area.center().x - row_w * 0.5, top), vec2(row_w, row_h));
    let mut keys = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)));
    keys.spacing_mut().item_spacing.x = gap;
    {
        let ui = &mut keys;
        let shuffle = app.snapshot.shuffle;
        if kit::icon_key(ui, palette, Icon::Shuffle, 36.0, 16.0, shuffle, if shuffle { "Shuffle is on" } else { "Shuffle is off" }).clicked() {
            actions.push(UiAction::ToggleShuffle);
        }
        if kit::icon_key(ui, palette, Icon::Prev, 36.0, 18.0, false, "Previous song").clicked() {
            actions.push(UiAction::PrevTrack);
        }
        if kit::play_key(ui, palette, playing, buffering, play).clicked() {
            actions.push(UiAction::TogglePlayPause);
        }
        if kit::icon_key(ui, palette, Icon::Next, 36.0, 18.0, false, "Next song").clicked() {
            actions.push(UiAction::NextTrack);
        }
        let (icon, tip) = match app.snapshot.repeat {
            RepeatMode::Off => (Icon::Repeat, "Repeat is off"),
            RepeatMode::All => (Icon::Repeat, "Repeats the queue"),
            RepeatMode::One => (Icon::RepeatOne, "Repeats this song"),
        };
        if kit::icon_key(ui, palette, icon, 36.0, 16.0, app.snapshot.repeat != RepeatMode::Off, tip).clicked() {
            actions.push(UiAction::CycleRepeat);
        }
    }

    let (now, end) = if dur_ms > 0 { (format_ms(app.effective_position_ms()), format_ms(dur_ms)) } else { ("0:00".to_owned(), "0:00".to_owned()) };
    let y = row.max.y + time_h * 0.5;
    let font = kit::bold(13.0);
    if custom {
        ui.painter().text(pos2(area.center().x, y), Align2::CENTER_CENTER, format!("{now} of {end}"), font, theme::TEXT_SECONDARY);
        return;
    }
    let w = (area.width() - 36.0).min(720.0);
    let line = Rect::from_center_size(pos2(area.center().x, y), vec2(w, time_h));
    let label_w = if dur_ms >= 3_600_000 { 62.0 } else { 44.0 };
    ui.painter().text(line.left_center(), Align2::LEFT_CENTER, now, font.clone(), theme::TEXT_PRIMARY);
    ui.painter().text(line.right_center(), Align2::RIGHT_CENTER, end, font, theme::TEXT_SECONDARY);
    render_scrub(app, ui, palette, line.shrink2(vec2(label_w, 0.0)), actions);
}

fn render_tools(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let muted = app.snapshot.muted;
        let volume = if muted { 0.0 } else { app.snapshot.volume };
        // Room for four buttons beside it.
        let w = (ui.available_width() - 172.0).clamp(52.0, 108.0);
        if let Some(v) = volume_slider(ui, palette, volume, w) {
            actions.push(UiAction::SetVolume(v));
        }
        let quiet = |on: bool| if on { palette.primary_hover } else { theme::TEXT_SECONDARY };
        if icons::icon_button(ui, volume_icon(volume), 34.0, 18.0, quiet(muted), theme::TEXT_PRIMARY, None, if muted { "Unmute (M)" } else { "Mute (M)" }).clicked() {
            actions.push(UiAction::ToggleMute);
        }
        ui.add_space(6.0);

        let tip = if app.show_output_picker { String::new() } else { format!("Plays on {}", app.active_output_device_label()) };
        let out = kit::icon_key(ui, palette, Icon::AudioOutput, 36.0, 17.0, app.show_output_picker, &tip);
        app.output_button_rect = Some(out.rect);
        if out.clicked() {
            actions.push(UiAction::ToggleOutputPicker);
        }
        if kit::icon_key(ui, palette, Icon::Queue, 36.0, 17.0, app.show_queue_drawer, "Up next (Q)").clicked() {
            actions.push(UiAction::ToggleQueueDrawer);
        }
        let lyrics = app.active_tab == NavTab::Karaoke || app.show_karaoke_panel;
        if kit::icon_key(ui, palette, Icon::Microphone, 36.0, 17.0, lyrics, "Lyrics (L)").clicked() {
            actions.push(UiAction::ToggleKaraokePanel);
        }
    });
}

pub fn volume_icon(volume: f32) -> Icon {
    if volume <= 0.005 {
        Icon::VolumeMute
    } else if volume < 0.45 {
        Icon::VolumeLow
    } else {
        Icon::VolumeHigh
    }
}

pub fn volume_slider(ui: &mut Ui, palette: &AlbumPalette, value: f32, w: f32) -> Option<f32> {
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click_and_drag());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let changed = (resp.clicked() || resp.dragged())
        .then(|| resp.interact_pointer_pos().map(|p| ((p.x - rect.min.x) / rect.width()).clamp(0.0, 1.0)))
        .flatten();
    let shown = changed.unwrap_or(value).clamp(0.0, 1.0);
    if ui.is_rect_visible(rect) {
        let hover_t = anim::hover_t(ui.ctx(), resp.id.with("vol"), resp.hovered() || resp.dragged());
        let bar = Rect::from_center_size(rect.center(), vec2(w, 8.0));
        paint_groove(ui.painter(), palette, bar, shown, 0.0, hover_t, true);
        if hover_t > 0.02 {
            let tip = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("volume_tip")));
            let a = (hover_t * 255.0) as u8;
            let galley = tip.layout_no_wrap(format!("{}%", (shown * 100.0).round() as u32), kit::bold(13.0), theme::INK_DARK);
            let at = pos2(bar.min.x + bar.width() * shown, bar.min.y - 21.0);
            let patch = Rect::from_center_size(at, galley.size() + vec2(16.0, 6.0));
            tip.rect_filled(patch, CornerRadius::same(6), theme::with_alpha(kit::ink::CREAM, a));
            tip.galley_with_override_text_color(patch.min + vec2(8.0, 3.0), galley, theme::with_alpha(theme::INK_DARK, a));
        }
    }
    changed
}
