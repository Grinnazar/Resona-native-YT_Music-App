use egui::{Align, Align2, Color32, CornerRadius, Layout, Rect, RichText, ScrollArea, Sense, Ui, Vec2, pos2, vec2};
use ytm_core::{PlaybackStatus, Track};

use crate::anim;
use crate::app::{UiAction, YtMusicApp};
use crate::icons::Icon;
use crate::kit::{self, Tone, Weight};
use crate::theme::{self, AlbumPalette};
use crate::views::{self, place};

const ROW: f32 = 56.0;
const GAP: f32 = 2.0;

/// What plays after this song. Opens at the song that is on.
pub fn render(app: &mut YtMusicApp, ctx: &egui::Context, open_t: f32, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    let width = (ctx.content_rect().width() * 0.34).clamp(262.0, 364.0);
    views::drawer(ctx, "up_next_queue_drawer", &palette, app.player_bar_height(), width, open_t, |ui| {
        let count = app.snapshot.queue.len();
        ui.horizontal(|ui| {
            let (sticker, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
            kit::paint_icon_sticker(ui.painter(), sticker, place::QUEUE.0, place::QUEUE.1, -0.09);
            ui.label(RichText::new("Up next").size(20.0).display().color(theme::TEXT_PRIMARY));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if kit::icon_key(ui, &palette, Icon::Close, 31.0, 13.0, false, "Close (Q)").clicked() {
                    actions.push(UiAction::ToggleQueueDrawer);
                }
                if count > 0 && kit::small_key(ui, &palette, None, "Clear", Tone::Plain).on_hover_text("Removes every song from this list").clicked() {
                    actions.push(UiAction::ClearQueue);
                }
            });
        });
        ui.add_space(10.0);
        if count == 0 {
            kit::notice(ui, &palette, place::QUEUE, "Nothing lined up", "Right-click a song and pick \u{201c}Add to queue\u{201d}, or just press play on anything.");
            return;
        }

        // Taken out for this frame instead of copied: the queue can hold thousands of songs.
        let queue = std::mem::take(&mut app.snapshot.queue);
        let current = app.snapshot.queue_index;
        let step = ROW + GAP;
        let mut area = ScrollArea::vertical().id_salt("queue_drawer_scroll").auto_shrink([false, false]);
        if just_opened(ctx) {
            area = area.vertical_scroll_offset(current.unwrap_or(0).saturating_sub(1) as f32 * step);
        }
        area.show_viewport(ui, |ui, view| {
            ui.spacing_mut().item_spacing.y = GAP;
            ui.set_height(count as f32 * step + 10.0);
            let first = ((view.min.y / step).floor().max(0.0) as usize).min(count);
            let last = ((view.max.y / step).ceil().max(0.0) as usize).min(count);
            ui.add_space(first as f32 * step);
            for (i, track) in queue.iter().enumerate().take(last).skip(first) {
                ui.push_id(i, |ui| render_row(app, ui, &palette, i, track, current == Some(i), actions));
            }
        });
        app.snapshot.queue = queue;
    });
}

/// `true` in the first frame after the drawer was closed.
fn just_opened(ctx: &egui::Context) -> bool {
    let id = egui::Id::new("queue_last_frame");
    let now = ctx.cumulative_frame_nr();
    let last = ctx.data_mut(|d| {
        let last = d.get_temp::<u64>(id);
        d.insert_temp(id, now);
        last
    });
    last.is_none_or(|n| now > n + 1)
}

fn render_row(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, idx: usize, track: &Track, current: bool, actions: &mut Vec<UiAction>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width() - 4.0, ROW), Sense::click());
    let p = kit::press_state(ui, rect, response, &track.title);
    let mut artist_clicked = false;
    if ui.is_rect_visible(rect) {
        let hover_t = anim::hover_t(ui.ctx(), p.response.id.with("row"), ui.rect_contains_pointer(rect) || p.response.has_focus());
        let patch_t = hover_t.max(if current { 0.85 } else { 0.0 });
        ui.painter().rect_filled(rect, CornerRadius::same(9), theme::with_alpha(palette.bg_hover, (patch_t * 255.0) as u8));

        let cover = Rect::from_min_size(rect.min + vec2(7.0, 7.0), Vec2::splat(ROW - 14.0));
        app.art_cache.paint_thumbnail(ui, cover, track.thumbnail_url.as_deref(), CornerRadius::same(3), &track.video_id);
        if current {
            let playing = matches!(app.snapshot.status, PlaybackStatus::Playing);
            ui.painter().circle_filled(cover.center(), 14.0, palette.pop);
            anim::paint_playing_eq(ui, Rect::from_center_size(cover.center(), Vec2::splat(12.0)), theme::INK_DARK, playing, ("queue_eq", idx));
        } else {
            kit::paint_play_badge(ui.painter(), palette, cover.center(), 14.0, Icon::Play, hover_t);
        }

        let time = ui.painter().text(
            pos2(rect.max.x - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            track.duration_display(),
            egui::FontId::proportional(13.0),
            theme::TEXT_SECONDARY,
        );
        let text = Rect::from_min_max(pos2(cover.max.x + 11.0, rect.min.y + 9.0), pos2(time.min.x - 8.0, rect.max.y));
        let mut text_ui = ui.new_child(egui::UiBuilder::new().max_rect(text).layout(Layout::top_down(Align::LEFT)));
        text_ui.set_clip_rect(text.intersect(ui.clip_rect()));
        text_ui.spacing_mut().item_spacing.y = 1.0;
        let ink: Color32 = if current { palette.pop } else { theme::TEXT_PRIMARY };
        text_ui.add(egui::Label::new(RichText::new(&track.title).size(14.0).bold().color(ink)).truncate());
        artist_clicked = views::clickable_artists_line(&mut text_ui, palette, &track.artist_links(), 12.5, theme::TEXT_SECONDARY, actions);
        kit::focus_ring(ui, &p.response, rect.shrink(2.0), 9.0);
    }
    if p.response.clicked() && !artist_clicked {
        actions.push(if current { UiAction::TogglePlayPause } else { UiAction::PlayQueueIndex(idx) });
    }
    p.response.context_menu(|ui| views::render_track_context_menu(ui, track, actions));
}
