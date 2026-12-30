use egui::{Align, Align2, Color32, CornerRadius, Id, Layout, Margin, Order, RichText, ScrollArea, Sense, TextEdit, Ui, Vec2, vec2};

use crate::app::{UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::kit::{self, Tone, Weight};
use crate::theme::{self, AlbumPalette};

/// Sign in through a temporary browser window, or by hand as a way out.
pub fn render(app: &mut YtMusicApp, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
    let screen = ctx.content_rect();
    let palette = app.palette();

    egui::Area::new(Id::new("auth_modal_backdrop")).fixed_pos(screen.min).order(Order::Middle).fade_in(false).show(ctx, |ui| {
        let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(170));
        if resp.clicked() {
            actions.push(UiAction::CloseAuthModal);
        }
    });

    let width = 500.0_f32.min((screen.width() - 48.0).max(340.0));
    egui::Area::new(Id::new("auth_modal_card")).anchor(Align2::CENTER_CENTER, vec2(0.0, -24.0)).order(Order::Foreground).fade_in(false).show(ctx, |ui| {
        kit::raised_frame(ui, &palette, 16.0, Margin::same(24), |ui| {
            ui.set_width(width - 48.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width() - 40.0);
                    ui.add(egui::Label::new(RichText::new("Bring your music").size(26.0).display().color(theme::TEXT_PRIMARY)).wrap());
                    ui.add_space(5.0);
                    body(ui, "Sign in with Google to see your liked songs and playlists, and to get better sound.", theme::TEXT_SECONDARY);
                });
                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                    if icons::icon_button(ui, Icon::Close, 30.0, 13.0, theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, None, "Close (Esc)").clicked() {
                        actions.push(UiAction::CloseAuthModal);
                    }
                });
            });
            ui.add_space(18.0);

            if app.auth_modal.browser_signing_in {
                render_waiting(app, ui, &palette, actions);
            } else if !app.auth_modal.detected_browsers.is_empty() {
                render_browsers(app, ui, &palette, actions);
            }
            if let Some(err) = &app.auth_modal.error {
                ui.add_space(14.0);
                body(ui, err, theme::DANGER);
            }
            ui.add_space(16.0);
            body(ui, "Resona opens a fresh browser window for this and wipes it afterwards. It never sees your password, and the sign-in stays on this computer.", theme::TEXT_SECONDARY);
            if !app.auth_modal.browser_signing_in {
                ui.add_space(14.0);
                render_by_hand(app, ui, &palette, actions);
            }
        });
    });
}

fn body(ui: &mut Ui, text: &str, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(14.0).color(color)).wrap());
}

fn render_browsers(app: &YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let browsers = &app.auth_modal.detected_browsers;
    ui.add_enabled_ui(!app.auth_modal.submitting, |ui| {
        let Some((first, others)) = browsers.split_first() else { return };
        if kit::key(ui, palette, Some(Icon::SignIn), &format!("Continue in {}", first.name), Tone::Accent).clicked() {
            actions.push(UiAction::StartBrowserSignIn(0));
        }
        if others.is_empty() {
            return;
        }
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 7.0);
            let or = ui.painter().layout_no_wrap("Or use".to_owned(), egui::FontId::proportional(14.0), theme::TEXT_SECONDARY);
            let (rect, _) = ui.allocate_exact_size(vec2(or.size().x + 4.0, 31.0), Sense::hover());
            ui.painter().galley(egui::pos2(rect.min.x, rect.center().y - 1.5 - or.size().y * 0.5), or, theme::TEXT_SECONDARY);
            for (idx, browser) in others.iter().enumerate() {
                if kit::small_key(ui, palette, None, &browser.name, Tone::Plain).clicked() {
                    actions.push(UiAction::StartBrowserSignIn(idx + 1));
                }
            }
        });
    });
}

fn render_waiting(app: &YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let browser = app.auth_modal.active_browser_name.as_deref().unwrap_or("your browser");
    kit::sheet_frame(ui, palette, 10.0, Margin::same(16), |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spinner();
            ui.add_space(4.0);
            ui.label(RichText::new(format!("Waiting for you in {browser}")).size(15.0).bold().color(theme::TEXT_PRIMARY));
        });
        ui.add_space(6.0);
        body(ui, "Sign in to Google in the window that just opened. It closes on its own when you are done.", theme::TEXT_SECONDARY);
        ui.add_space(6.0);
        body(ui, "Google says this browser is not supported? Cancel, then try Firefox or sign in by hand.", theme::TEXT_SECONDARY);
        ui.add_space(12.0);
        if kit::small_key(ui, palette, None, "Cancel", Tone::Plain).clicked() {
            actions.push(UiAction::CancelBrowserSignIn);
        }
    });
}

fn render_by_hand(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let icon = if app.auth_modal.show_manual { Icon::ChevronUp } else { Icon::ChevronDown };
    if kit::small_key(ui, palette, Some(icon), "Sign in by hand", Tone::Plain).clicked() {
        app.auth_modal.show_manual = !app.auth_modal.show_manual;
    }
    if !app.auth_modal.show_manual {
        return;
    }
    ui.add_space(12.0);
    // These really are steps, in this order.
    for (n, text) in [
        ("1", "Open music.youtube.com in a browser where you are signed in."),
        ("2", "Press F12, open the Network tab and type youtubei in the filter."),
        ("3", "Right-click a browse request and pick Copy as cURL. Paste it here."),
    ] {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, n, kit::bold(14.0), palette.pop);
            body(ui, text, theme::TEXT_PRIMARY);
        });
        ui.add_space(4.0);
    }
    ui.add_space(8.0);
    let (field, _) = ui.allocate_exact_size(vec2(ui.available_width(), 78.0), Sense::hover());
    kit::paint_tray(ui.painter(), field, 10.0, palette);
    let mut field_ui = ui.new_child(egui::UiBuilder::new().max_rect(field.shrink(8.0)));
    ScrollArea::vertical().id_salt("auth_paste_scroll").auto_shrink([false, false]).show(&mut field_ui, |ui| {
        ui.add_sized(
            vec2(ui.available_width(), 58.0),
            TextEdit::multiline(&mut app.auth_modal.input)
                .frame(false)
                .desired_rows(3)
                .font(egui::FontId::monospace(12.0))
                .hint_text(RichText::new("curl 'https://music.youtube.com/youtubei/v1/browse' -H 'Cookie: ...'").color(theme::TEXT_MUTED)),
        );
    });
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.add_enabled_ui(!app.auth_modal.submitting, |ui| {
            if kit::key(ui, palette, Some(Icon::SignIn), "Sign in", Tone::Accent).clicked() {
                actions.push(UiAction::SubmitSignIn(app.auth_modal.input.clone()));
            }
        });
        if app.auth_modal.submitting {
            ui.spinner();
            ui.label(RichText::new("Checking with YouTube Music").size(14.0).color(theme::TEXT_SECONDARY));
        }
    });
}
