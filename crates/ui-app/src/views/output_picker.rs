use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Id, Layout, Margin, Order,
    Rect, RichText, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::anim;
use crate::app::{UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::theme::{self, AlbumPalette};

/// Floating popover anchored above the bottom player bar's audio output button.
/// Lets the user switch Resona's own playback output live without changing the OS default.
pub fn render_popover(app: &YtMusicApp, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    let screen = ctx.content_rect();
    let pop_w = 296.0_f32.min((screen.width() - 24.0).max(220.0));
    let max_pop_h = (screen.height() - theme::PLAYER_BAR_HEIGHT - 28.0).max(160.0);
    let row_count = app.output_devices.len() + 1;
    let est_h = (74.0 + row_count as f32 * 40.0).min(max_pop_h).max(132.0);
    let list_max_h = (max_pop_h - 68.0).max(80.0);

    let anchor_x = app
        .output_button_rect
        .map(|r| r.right() - pop_w)
        .unwrap_or(screen.max.x - pop_w - 20.0);
    let anchor_y = app
        .output_button_rect
        .map(|r| r.top() - est_h - 10.0)
        .unwrap_or(screen.max.y - theme::PLAYER_BAR_HEIGHT - est_h - 12.0);

    let pop_pos = pos2(
        anchor_x.clamp(screen.min.x + 12.0, (screen.max.x - pop_w - 12.0).max(12.0)),
        anchor_y.clamp(screen.min.y + 12.0, (screen.max.y - est_h - theme::PLAYER_BAR_HEIGHT - 8.0).max(12.0)),
    );

    let default_name = app
        .output_devices
        .iter()
        .find(|d| d.is_default)
        .map(|d| d.name.as_str());
    let active_id = app.snapshot.output_device_id.as_deref();

    let area_resp = egui::Area::new(Id::new("audio_output_picker_popover"))
        .fixed_pos(pop_pos)
        .order(Order::Foreground)
        .fade_in(false)
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette.bg_surface)
                .stroke(Stroke::new(1.0_f32, palette.border_strong))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(12, 11))
                .shadow(egui::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 2,
                    color: Color32::from_black_alpha(150),
                })
                .show(ui, |ui| {
                    ui.set_min_width(pop_w - 24.0);
                    ui.set_max_width(pop_w - 24.0);

                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                RichText::new("Audio Output")
                                    .size(13.5)
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                RichText::new("Routes only Resona · live switch")
                                    .size(10.8)
                                    .color(theme::TEXT_MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if icons::icon_button(
                                ui,
                                Icon::Close,
                                22.0,
                                10.5,
                                theme::TEXT_MUTED,
                                theme::TEXT_PRIMARY,
                                None,
                                "Close (Esc)",
                            )
                            .clicked()
                            {
                                actions.push(UiAction::CloseOutputPicker);
                            }
                            if icons::icon_button(
                                ui,
                                Icon::Refresh,
                                22.0,
                                11.5,
                                theme::TEXT_MUTED,
                                palette.primary_hover,
                                None,
                                "Refresh output devices",
                            )
                            .clicked()
                            {
                                actions.push(UiAction::RefreshOutputDevices);
                            }
                        });
                    });

                    ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .id_salt("audio_output_picker_scroll")
                        .max_height(list_max_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;

                            let default_sub = match default_name {
                                Some(name) => format!("Follows OS · {name}"),
                                None => "Follows OS default output".to_owned(),
                            };
                            if device_row(
                                ui,
                                &palette,
                                "out_sys_default",
                                "System Default",
                                Some(&default_sub),
                                active_id.is_none(),
                                false,
                            ) {
                                actions.push(UiAction::SelectOutputDevice(None));
                                actions.push(UiAction::CloseOutputPicker);
                            }

                            if app.output_devices_loading && app.output_devices.is_empty() {
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new("Detecting audio devices…")
                                            .size(11.8)
                                            .color(theme::TEXT_MUTED),
                                    );
                                });
                            } else {
                                for dev in &app.output_devices {
                                    let selected = active_id == Some(dev.id.as_str());
                                    let sub = dev.is_default.then_some("OS default");
                                    if device_row(
                                        ui,
                                        &palette,
                                        &dev.id,
                                        &dev.name,
                                        sub,
                                        selected,
                                        dev.is_default,
                                    ) {
                                        actions.push(UiAction::SelectOutputDevice(Some(
                                            dev.id.clone(),
                                        )));
                                        actions.push(UiAction::CloseOutputPicker);
                                    }
                                }
                            }
                        });
                });
        });

    let clicked_outside = ctx.input(|i| {
        if !i.pointer.any_pressed() {
            return false;
        }
        let Some(pos) = i.pointer.interact_pos() else {
            return false;
        };
        let in_pop = area_resp.response.rect.contains(pos);
        let in_btn = app
            .output_button_rect
            .is_some_and(|btn_rect| btn_rect.contains(pos));
        !in_pop && !in_btn
    });
    if clicked_outside {
        actions.push(UiAction::CloseOutputPicker);
    }
}

fn device_row(
    ui: &mut egui::Ui,
    palette: &AlbumPalette,
    id_salt: &str,
    title: &str,
    subtitle: Option<&str>,
    selected: bool,
    is_os_default: bool,
) -> bool {
    let w = ui.available_width();
    let h = if subtitle.is_some() { 38.0 } else { 30.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let resp = resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(title);

    if ui.is_rect_visible(rect) {
        let hover_t = anim::hover_t(ui.ctx(), resp.id.with(("out_h", id_salt)), resp.hovered());
        let sel_t = anim::active_t(ui.ctx(), resp.id.with(("out_s", id_salt)), selected);

        if sel_t > 0.01 {
            ui.painter().rect(
                rect,
                CornerRadius::same(8),
                theme::with_alpha(palette.primary_soft, (sel_t * 255.0).round() as u8),
                Stroke::new(
                    1.0_f32,
                    theme::with_alpha(palette.primary, (sel_t * 255.0).round() as u8),
                ),
                StrokeKind::Inside,
            );
        } else if hover_t > 0.01 {
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(8),
                theme::with_alpha(palette.bg_hover, (hover_t * 235.0).round() as u8),
            );
        }

        let icon_rect = Rect::from_center_size(
            pos2(rect.min.x + 16.0, rect.center().y),
            Vec2::splat(13.5),
        );
        let icon_col = if selected {
            palette.primary_hover
        } else if is_os_default {
            theme::TEXT_PRIMARY
        } else {
            theme::TEXT_MUTED
        };
        icons::paint_icon(ui.painter(), icon_rect, Icon::AudioOutput, icon_col);

        let text_left = rect.min.x + 30.0;
        let text_right = rect.max.x - 28.0;
        let clip = Rect::from_min_max(pos2(text_left, rect.min.y), pos2(text_right, rect.max.y))
            .intersect(ui.clip_rect());
        let p = ui.painter().with_clip_rect(clip);
        let fg = theme::lerp_rgba(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, sel_t.max(hover_t));

        if let Some(sub) = subtitle {
            p.text(
                pos2(text_left, rect.min.y + 12.5),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(12.2),
                fg,
            );
            p.text(
                pos2(text_left, rect.min.y + 26.5),
                Align2::LEFT_CENTER,
                sub,
                FontId::proportional(10.5),
                theme::TEXT_MUTED,
            );
        } else {
            p.text(
                pos2(text_left, rect.center().y),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(12.2),
                fg,
            );
        }

        if sel_t > 0.02 {
            let check_rect = Rect::from_center_size(
                pos2(rect.max.x - 14.0, rect.center().y),
                Vec2::splat(12.0),
            );
            icons::paint_icon(
                ui.painter(),
                check_rect,
                Icon::Check,
                theme::with_alpha(palette.primary_hover, (sel_t * 255.0).round() as u8),
            );
        }
    }

    resp.clicked()
}
