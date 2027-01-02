use egui::load::SizedTexture;
use egui::{Align2, Color32, CornerRadius, Id, Image, Margin, Order, Rect, RichText, Sense, Ui, Vec2, vec2};

use crate::app::{UiAction, YtMusicApp};
use crate::icons::Icon;
use crate::kit::{self, Tone, Weight};
use crate::theme;
use crate::views::place;

/// The first thing a new listener sees: how to bring their music, and that it also works without.
pub fn render(app: &mut YtMusicApp, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
    let screen = ctx.content_rect();
    let palette = app.palette();

    egui::Area::new(Id::new("welcome_backdrop")).fixed_pos(screen.min).order(Order::Middle).fade_in(false).show(ctx, |ui| {
        let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(170));
    });

    let width = 540.0_f32.min((screen.width() - 48.0).max(340.0));
    egui::Area::new(Id::new("welcome_card")).anchor(Align2::CENTER_CENTER, vec2(0.0, -16.0)).order(Order::Foreground).fade_in(false).show(ctx, |ui| {
        kit::raised_frame(ui, &palette, 16.0, Margin::same(26), |ui| {
            ui.set_width(width - 52.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                let (logo, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                if let Some(tex) = theme::logo(ui.ctx(), "welcome", logo.width()) {
                    Image::from_texture(SizedTexture::new(tex.id(), logo.size())).paint_at(ui, logo);
                }
                ui.label(RichText::new("Welcome to Resona").size(28.0).display().color(theme::TEXT_PRIMARY));
            });
            ui.add_space(22.0);

            ui.label(RichText::new("Bring your music from YouTube Music").size(17.0).bold().color(theme::TEXT_PRIMARY));
            ui.add_space(6.0);
            body(ui, "Sign in with the Google account you use there, and your liked songs and playlists are here in a moment.", theme::TEXT_SECONDARY);
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                // The card stays until somebody is signed in, so closing the next window leads back here.
                if kit::key(ui, &palette, Some(Icon::SignIn), "Sign in with Google", Tone::Accent).clicked() {
                    actions.push(UiAction::OpenAuthModal);
                }
                if kit::key(ui, &palette, None, "Start without an account", Tone::Plain).clicked() {
                    actions.push(UiAction::FinishWelcome);
                }
            });
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (sticker, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                let (color, icon) = place::SETTINGS;
                kit::paint_icon_sticker(ui.painter(), sticker, color, icon, -0.08);
                body(ui, "Everything else works without one. You can sign in later in Settings, under Account.", theme::TEXT_PRIMARY);
            });
            if !app.installed_as_app {
                ui.add_space(20.0);
                let rule = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 1.0));
                ui.painter().rect_filled(rule, CornerRadius::ZERO, theme::with_alpha(theme::TEXT_PRIMARY, 26));
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let label = if app.installing_app { "Installing" } else { "Install on this computer" };
                    if kit::small_key(ui, &palette, Some(Icon::Download), label, Tone::Plain).clicked() && !app.installing_app {
                        actions.push(UiAction::InstallDesktopApp);
                    }
                    body(ui, "Puts Resona among your applications.", theme::TEXT_SECONDARY);
                });
            }
        });
    });
}

fn body(ui: &mut Ui, text: &str, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(14.0).color(color)).wrap());
}
