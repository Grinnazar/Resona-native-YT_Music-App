use egui::{Align, Align2, CornerRadius, FontId, Id, Layout, Margin, Order, Rect, RichText, Sense, Ui, Vec2, pos2, vec2};

use crate::anim;
use crate::app::{UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::kit::{self, Weight};
use crate::theme::{self, AlbumPalette};

/// Speakers and headphones, above their key on the counter.
pub fn render_popover(app: &YtMusicApp, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    let screen = ctx.content_rect();
    let width = 316.0_f32.min((screen.width() - 24.0).max(220.0));
    let half = width * 0.5;
    let (min_x, max_x) = (screen.min.x + half + 12.0, screen.max.x - half - 12.0);
    let key = app.output_button_rect;
    let x = key.map_or(max_x, |r| r.center().x).clamp(min_x, max_x.max(min_x));
    let y = key.map_or(screen.max.y - app.player_bar_height(), |r| r.top()) - 12.0;
    let list_h = (y - screen.min.y - 96.0).clamp(80.0, 330.0);

    let area = egui::Area::new(Id::new("audio_output_picker_popover"))
        .pivot(Align2::CENTER_BOTTOM)
        .fixed_pos(pos2(x, y))
        .order(Order::Foreground)
        .fade_in(false)
        .show(ctx, |ui| {
            kit::raised_frame(ui, &palette, 14.0, Margin::same(14), |ui| {
                ui.set_width(width - 28.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Play on").size(18.0).display().color(theme::TEXT_PRIMARY));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if icons::icon_button(ui, Icon::Close, 28.0, 12.0, theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, None, "Close (Esc)").clicked() {
                            actions.push(UiAction::CloseOutputPicker);
                        }
                        if icons::icon_button(ui, Icon::Refresh, 28.0, 13.0, theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, None, "Look for new devices").clicked() {
                            actions.push(UiAction::RefreshOutputDevices);
                        }
                    });
                });
                ui.add_space(6.0);
                egui::ScrollArea::vertical().id_salt("audio_output_picker_scroll").max_height(list_h).auto_shrink([false, true]).show(ui, |ui| {
                    if device_list(app, ui, &palette, actions) {
                        actions.push(UiAction::CloseOutputPicker);
                    }
                });
            });
        });

    let outside = ctx.input(|i| {
        i.pointer.any_pressed()
            && i.pointer.interact_pos().is_some_and(|p| !area.response.rect.contains(p) && !key.is_some_and(|r| r.contains(p)))
    });
    if outside {
        actions.push(UiAction::CloseOutputPicker);
    }
}

/// All places the sound can go. Returns `true` when one was picked. Also used in Settings.
pub(crate) fn device_list(app: &YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) -> bool {
    ui.spacing_mut().item_spacing.y = 3.0;
    let active = app.snapshot.output_device_id.as_deref();
    let system = app.output_devices.iter().find(|d| d.is_default);
    let now = system.map_or_else(|| "Follows this computer".to_owned(), |d| format!("Follows this computer, now {}", d.name));
    let mut picked = false;
    if device_row(ui, palette, "Same as the computer", Some(&now), active.is_none()) {
        actions.push(UiAction::SelectOutputDevice(None));
        picked = true;
    }
    if app.output_devices_loading && app.output_devices.is_empty() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new("Looking for speakers").size(13.0).color(theme::TEXT_SECONDARY));
        });
    }
    for device in &app.output_devices {
        let on = active == Some(device.id.as_str());
        if ui.push_id(&device.id, |ui| device_row(ui, palette, &device.name, None, on)).inner {
            actions.push(UiAction::SelectOutputDevice(Some(device.id.clone())));
            picked = true;
        }
    }
    picked
}

fn device_row(ui: &mut Ui, palette: &AlbumPalette, title: &str, note: Option<&str>, on: bool) -> bool {
    let h = if note.is_some() { 50.0 } else { 38.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let p = kit::press_state(ui, rect, response, title);
    if ui.is_rect_visible(rect) {
        let on_t = anim::active_t(ui.ctx(), p.response.id.with("on"), on);
        let rest = theme::with_alpha(palette.bg_hover, (p.hover_t * 255.0) as u8);
        ui.painter().rect_filled(rect, CornerRadius::same(9), theme::lerp_rgba(rest, palette.primary, on_t));
        let ink = theme::lerp_rgba(theme::TEXT_PRIMARY, palette.on_primary, on_t);
        let icon = Rect::from_center_size(pos2(rect.min.x + 21.0, rect.center().y), Vec2::splat(16.0));
        icons::paint_icon(ui.painter(), icon, if on { Icon::Check } else { Icon::AudioOutput }, ink);
        let x = rect.min.x + 40.0;
        let room = rect.max.x - x - 10.0;
        let y = rect.center().y - if note.is_some() { 9.0 } else { 0.0 };
        kit::paint_line(ui, pos2(x, y), Align2::LEFT_CENTER, title, kit::bold(14.0), ink, room);
        if let Some(note) = note {
            let ink = theme::lerp_rgba(theme::TEXT_SECONDARY, theme::with_alpha(palette.on_primary, 200), on_t);
            kit::paint_line(ui, pos2(x, rect.center().y + 10.0), Align2::LEFT_CENTER, note, FontId::proportional(12.5), ink, room);
        }
        kit::focus_ring(ui, &p.response, rect.shrink(2.0), 9.0);
    }
    p.response.on_hover_text(title).clicked()
}
