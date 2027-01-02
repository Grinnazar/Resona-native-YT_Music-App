use egui::load::SizedTexture;
use egui::{Align, Align2, Color32, CornerRadius, FontId, Frame, Image, Layout, Margin, Rect, Response, RichText, ScrollArea, Sense, Stroke, Ui, Vec2, pos2, vec2};
use ytm_core::AudioQuality;

use crate::anim;
use crate::app::{UiAction, UpdateUiStatus, YtMusicApp};
use crate::icons::{self, Icon};
use crate::install::DesktopIntegrationStatus;
use crate::kit::{self, Tone, Weight, ink};
use crate::style_files;
use crate::theme::{self, AlbumPalette, Power, ReactiveLevel, SceneFps, SceneResolution, ThemeStyle};
use crate::updater;
use crate::views::{self, place, style_picker};

/// The home of the project, opened from "About".
pub const REPO_URL: &str = "https://github.com/Grinnazar/yt-music-fast";

/// The keys bound in `app::YtMusicApp::handle_keyboard_shortcuts`: what they do and which to press.
const KEYBOARD_SHORTCUTS: &[(&str, &[&[&str]])] = &[
    ("Play or pause", &[&["Space"]]),
    ("Back or ahead 5 seconds", &[&["Left"], &["Right"]]),
    ("Previous or next song", &[&["Ctrl", "Left"], &["Ctrl", "Right"]]),
    ("Louder or quieter", &[&["Up"], &["Down"]]),
    ("Mute", &[&["M"]]),
    ("Lyrics", &[&["L"]]),
    ("Up next", &[&["Q"]]),
    ("Search", &[&["Ctrl", "F"]]),
    ("Page back or forward", &[&["Alt", "Left"], &["Alt", "Right"]]),
    ("Hide or show the menu", &[&["Tab"]]),
    ("Hide or show the controls in full view", &[&["H"]]),
    ("Change the style in full view", &[&["S"]]),
    ("Walk over the buttons", &[&["Shift", "Tab"]]),
    ("Settings", &[&["Ctrl", ","]]),
    ("Bigger or smaller", &[&["Ctrl", "+"], &["Ctrl", "-"]]),
    ("Normal size", &[&["Ctrl", "0"]]),
    ("Quit Resona", &[&["Ctrl", "Q"]]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Look,
    Sound,
    App,
    Account,
    Keys,
    About,
}

const TABS: &[(SettingsTab, Option<Icon>, &str)] = &[
    (SettingsTab::Look, Some(Icon::Roller), "Look"),
    (SettingsTab::Sound, Some(Icon::VolumeHigh), "Sound"),
    (SettingsTab::App, Some(Icon::Settings), "App"),
    (SettingsTab::Account, Some(Icon::User), "Account"),
    (SettingsTab::Keys, Some(Icon::Keyboard), "Shortcuts"),
    (SettingsTab::About, Some(Icon::Info), "About"),
];

/// From this width on, a page of settings has two sides and needs little or no scrolling.
const TWO_SIDES_FROM: f32 = 1060.0;

type Part = fn(&mut YtMusicApp, &mut Ui, &AlbumPalette, &mut Vec<UiAction>);

/// Two parts beside each other where there is room, below each other where there is not.
fn two_sides(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>, parts: [Part; 2]) {
    let room = ui.available_width();
    if room < TWO_SIDES_FROM {
        for part in parts {
            part(app, ui, palette, actions);
        }
        return;
    }
    let gap = 28.0;
    let width = (room - gap) * 0.5;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for part in parts {
            ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::LEFT), |ui| {
                ui.set_width(width);
                part(app, ui, palette, actions);
            });
        }
    });
}

pub fn render(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    Frame::new().inner_margin(views::PAGE_MARGIN).show(ui, |ui| {
        views::page_header(app, ui, actions, place::SETTINGS, "Settings", |_, _| {});
        if let Some(tab) = kit::deck(ui, &palette, TABS, app.settings_tab, 37.0) {
            app.settings_tab = tab;
        }
        ui.add_space(16.0);
        ScrollArea::vertical().id_salt(("settings_scroll", app.settings_tab as u8)).auto_shrink([false, false]).show(ui, |ui| {
            let room = ui.available_width() - views::SCROLLBAR_ROOM;
            // Shortcuts stay narrow, so the eye finds the keys that belong to a name.
            let wide = room >= TWO_SIDES_FROM && app.settings_tab != SettingsTab::Keys;
            ui.set_max_width(room.min(if wide { 1400.0 } else { 900.0 }));
            match app.settings_tab {
                SettingsTab::Look => look(app, ui, &palette, actions),
                SettingsTab::Sound => sound(app, ui, &palette, actions),
                SettingsTab::App => program(app, ui, &palette, actions),
                SettingsTab::Account => account(app, ui, &palette, actions),
                SettingsTab::Keys => shortcuts(ui, &palette),
                SettingsTab::About => about(app, ui, &palette, actions),
            }
            ui.add_space(24.0);
        });
    });
}

// ============================================================================
// Look
// ============================================================================

fn look(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    if let Some(power) = power_poster(ui, palette, &app.settings) {
        actions.push(UiAction::SetPower(power));
    }
    ui.add_space(26.0);
    style(app, ui, palette, actions);
    two_sides(app, ui, palette, actions, [colour_and_size, motion]);
}

/// The look of the full view and the progress bar: one choice for both.
fn style(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    group(ui, palette, "Style", |ui| {
        Frame::new().inner_margin(Margin { left: 14, right: 14, top: 8, bottom: 6 }).show(ui, |ui| {
            ui.label(RichText::new("What full view shows, and what the progress bar looks like.").size(13.5).color(theme::TEXT_SECONDARY));
            ui.add_space(6.0);
            let columns = if ui.available_width() > 800.0 { 7 } else { 4 };
            style_picker::choices(app, ui, palette, columns, actions);
        });
        style_picker::bar_switch(app, ui, palette, actions);
    });
}

fn colour_and_size(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let style = app.settings.theme_style;
    group(ui, palette, "Paint the room", |ui| {
        Frame::new().inner_margin(Margin { left: 14, right: 14, top: 10, bottom: 12 }).show(ui, |ui| {
            let columns = if ui.available_width() > 720.0 { 10 } else { 5 };
            if let Some(next) = ui.scope(|ui| views::sidebar::style_grid(ui, palette, style, columns)).inner {
                actions.push(UiAction::SetThemeStyle(next));
            }
            ui.add_space(8.0);
            ui.label(RichText::new(style_note(style)).size(13.5).color(theme::TEXT_SECONDARY));
        });
    });

    group(ui, palette, "Size", |ui| {
        let scale = app.settings.sanitized_ui_scale();
        let names: Vec<String> = theme::UI_SCALE_PRESETS.iter().map(|&p| theme::format_ui_scale_percent(p)).collect();
        // Compared in whole percent, so a size set with the keyboard still finds its key.
        let percent = |v: f32| (v * 100.0).round() as u32;
        let choices: Vec<_> = theme::UI_SCALE_PRESETS.iter().zip(&names).map(|(&p, n)| (percent(p), None, n.as_str())).collect();
        let note = format!("Now at {}. Ctrl with + or - works on every page.", theme::format_ui_scale_percent(scale));
        control_row(ui, "Size of everything", &note, vec2(372.0, 32.0), |ui| {
            if let Some(next) = kit::deck(ui, palette, &choices, percent(scale), 32.0) {
                actions.push(UiAction::SetUiScale(next as f32 / 100.0));
            }
        });
    });
}

/// How much work the graphics card gets from the shows behind full-screen covers.
fn scenes(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let (resolution, fps) = (app.settings.scene_resolution, app.settings.scene_fps);
    group(ui, palette, "3D scenes", |ui| {
        let note = match resolution {
            SceneResolution::Auto => "As sharp as this computer can do smoothly. The pixel stories always keep their big pixels.",
            SceneResolution::Full => "Every pixel of the window. Needs a strong graphics card on a large screen.",
            _ => "Fewer lines are less work for the graphics card. Never more than the window has.",
        };
        let choices: Vec<_> = SceneResolution::ALL.iter().map(|&r| (r, None, r.display_name())).collect();
        control_row(ui, "Resolution", note, vec2(366.0, 32.0), |ui| {
            if let Some(next) = kit::deck(ui, palette, &choices, resolution, 32.0) {
                actions.push(UiAction::SetSceneResolution(next));
            }
        });
        let note = match fps {
            SceneFps::Auto => "20 to 60, by how strongly Resona dances.",
            SceneFps::F60 => "As smooth as it gets. If that is too much, the 3D stories run at an even 45.",
            _ => "Less smooth, and less work for the whole computer.",
        };
        let choices: Vec<_> = SceneFps::ALL.iter().map(|&f| (f, None, f.display_name())).collect();
        control_row(ui, "Most pictures per second (FPS)", note, vec2(190.0, 32.0), |ui| {
            if let Some(next) = kit::deck(ui, palette, &choices, fps, 32.0) {
                actions.push(UiAction::SetSceneFps(next));
            }
        });
    });
}

fn motion(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let s = app.settings.clone();
    group(ui, palette, "What moves and shines", |ui| {
        if toggle_row(ui, palette, "Moving interface", "Records turn and pages slide. Rests while Resona is in the background.", s.animations_enabled) {
            actions.push(UiAction::SetAnimationsEnabled(!s.animations_enabled));
        }
        if toggle_row(ui, palette, "Dance with the music", "The wall, the covers and the bars follow the beat.", s.music_reactive_enabled) {
            actions.push(UiAction::SetMusicReactiveEnabled(!s.music_reactive_enabled));
        }
        if s.music_reactive_enabled {
            let levels: Vec<_> = ReactiveLevel::ALL.iter().map(|&l| (l, None, l.display_name())).collect();
            indented(ui, |ui| {
                if let Some(next) = kit::deck(ui, palette, &levels, s.music_reactive_level, 31.0) {
                    actions.push(UiAction::SetMusicReactiveLevel(next));
                }
            });
        }
        if toggle_row(ui, palette, "Sharp covers everywhere", "Loads the large picture of every cover. Needs more data and graphics memory.", s.always_high_res_images) {
            actions.push(UiAction::SetAlwaysHighResImages(!s.always_high_res_images));
        }
    });
    scenes(app, ui, palette, actions);
}

fn style_note(style: ThemeStyle) -> &'static str {
    match style {
        ThemeStyle::AutoAlbum => "The walls take the colour of the cover that is playing.",
        ThemeStyle::PitchBlack => "Real black, the best choice for an OLED screen.",
        ThemeStyle::Monochrome => "Grey walls, so only the covers have colour.",
        _ => "This colour stays, whatever is playing.",
    }
}

const KNOB_SWING: f32 = 2.05;
const KNOB_DOTS: usize = 17;
/// Time for the way from one mark to another.
const KNOB_SECS: f32 = 0.22;

/// Where dot `i` of the dial stands. The first and the last one are the ends of the knob's way.
fn knob_dot(i: usize) -> f32 {
    (i as f32 / (KNOB_DOTS - 1) as f32 * 2.0 - 1.0) * KNOB_SWING
}

fn dot_is_lit(i: usize, angle: f32) -> bool {
    knob_dot(i) <= angle + 0.04
}

/// One big knob for everything that costs power. Pick one of three marks, or fine-tune below.
fn power_poster(ui: &mut Ui, palette: &AlbumPalette, settings: &theme::AppSettings) -> Option<Power> {
    let current = Power::of(settings);
    let mut picked = None;
    let width = ui.available_width();
    kit::poster_frame(ui, palette, Margin::same(20), None, |ui| {
        ui.set_width(width - 40.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 26.0;
            picked = knob(ui, palette, current, Power::place(settings));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.add_space(38.0);
                let (title, note) = match current {
                    Some(p) => (p.display_name(), p.note()),
                    None => ("Your own mix", "You changed something below. Turn the knob to go back to a ready-made setting."),
                };
                ui.label(RichText::new(title).size(29.0).display().color(theme::TEXT_PRIMARY));
                ui.scope(|ui| {
                    ui.set_max_width(ui.available_width().min(600.0));
                    ui.add(egui::Label::new(RichText::new(note).size(14.5).color(theme::TEXT_SECONDARY)).wrap());
                });
            });
        });
    });
    picked
}

/// Where the knob stands on its way to `target`. It also turns when it has just switched the
/// animations off: that is the end of a movement somebody asked for, and nothing moves after it.
pub(super) fn turned(ctx: &egui::Context, id: egui::Id, target: f32) -> f32 {
    if anim::is_screenshot_mode(ctx) || !anim::is_window_visible(ctx) {
        return target;
    }
    ctx.animate_value_with_time(id, target, KNOB_SECS)
}

fn knob(ui: &mut Ui, palette: &AlbumPalette, current: Option<Power>, place: f32) -> Option<Power> {
    let (rect, response) = ui.allocate_exact_size(vec2(248.0, 176.0), Sense::click_and_drag());
    let response = response.on_hover_cursor(egui::CursorIcon::Grab).on_hover_text("Turn it, or press a name");
    let center = rect.center() + vec2(0.0, 10.0);
    let r = 47.0;
    let mark = |i: usize| (i as f32 - 1.0) * KNOB_SWING;
    let at = |angle: f32, dist: f32| center + Vec2::angled(angle - std::f32::consts::FRAC_PI_2) * dist;

    // Turned to the pointer, it snaps to the nearest mark.
    let mut picked = None;
    if response.dragged() || response.clicked() {
        if let Some(p) = response.interact_pointer_pos().map(|p| p - center).filter(|v| v.length() > 6.0) {
            let angle = p.x.atan2(-p.y);
            let i = (0..3).min_by(|&a, &b| (mark(a) - angle).abs().total_cmp(&(mark(b) - angle).abs())).unwrap_or(1);
            picked = Some(Power::ALL[i]).filter(|&p| Some(p) != current);
        }
    }

    if ui.is_rect_visible(rect) {
        let target = (place * 2.0 - 1.0) * KNOB_SWING;
        let ctx = ui.ctx();
        let angle = turned(ctx, response.id.with("angle"), target);
        let painter = ui.painter();
        // The names stand where the knob points to. All of this is one thing to press.
        for (i, p) in Power::ALL.iter().enumerate() {
            let (spot, side) = match i {
                0 => (at(mark(0), r + 29.0), Align2::RIGHT_CENTER),
                1 => (at(0.0, r + 29.0), Align2::CENTER_CENTER),
                _ => (at(mark(2), r + 29.0), Align2::LEFT_CENTER),
            };
            // The outer ones begin below their last dot.
            let spot = if i == 1 { spot } else { spot + vec2(if i == 0 { 34.0 } else { -34.0 }, 15.0) };
            let color = if current == Some(*p) { theme::TEXT_PRIMARY } else { theme::with_alpha(theme::TEXT_PRIMARY, 150) };
            painter.text(spot, side, p.display_name(), kit::bold(14.0), color);
        }
        // The dial: dots that grow with the power, lit up to where the knob points.
        for i in 0..KNOB_DOTS {
            let color = if dot_is_lit(i, angle) { palette.pop } else { theme::with_alpha(theme::TEXT_PRIMARY, 60) };
            painter.circle_filled(at(knob_dot(i), r + 16.0), 1.9 + i as f32 * 0.18, color);
        }
        let hover_t = anim::hover_t(ctx, response.id.with("h"), response.hovered() || response.dragged());
        kit::soft_shadow(painter, Rect::from_center_size(center, Vec2::splat(r * 2.0)), CornerRadius::same(r as u8), 9, 18, 130);
        painter.circle_filled(center + vec2(0.0, 5.0), r, kit::edge_of(palette.key));
        painter.circle_filled(center, r, theme::blend_rgb(palette.key, palette.key_hover, 0.4 + hover_t * 0.6));
        // Notches for the fingers turn with the knob.
        for i in 0..20 {
            let a = angle + std::f32::consts::TAU * i as f32 / 20.0;
            painter.line_segment([at(a, r - 6.0), at(a, r - 1.0)], Stroke::new(2.0_f32, theme::with_alpha(kit::edge_of(palette.key), 190)));
        }
        painter.circle_filled(center, r - 11.0, theme::blend_rgb(palette.key, palette.key_hover, 0.8 + hover_t * 0.2));
        painter.line_segment([at(angle, 13.0), at(angle, r - 13.0)], Stroke::new(6.0_f32, ink::CREAM));
        let bolt = Rect::from_center_size(at(angle, -11.0), Vec2::splat(17.0));
        icons::paint_icon(painter, bolt, Icon::Bolt, theme::with_alpha(theme::TEXT_PRIMARY, 120));
    }
    picked
}

// ============================================================================
// Sound
// ============================================================================

fn sound(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    two_sides(app, ui, palette, actions, [quality_and_habits, play_on]);
}

fn play_on(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    group(ui, palette, "Play on", |ui| {
        ui.scope(|ui| views::output_picker::device_list(app, ui, palette, actions));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if kit::small_key(ui, palette, Some(Icon::Refresh), "Look for new devices", Tone::Plain).clicked() {
                actions.push(UiAction::RefreshOutputDevices);
            }
            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new("Only Resona moves. Everything else keeps its speakers.").size(13.5).color(theme::TEXT_SECONDARY)).truncate());
        });
    });
}

fn quality_and_habits(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let s = app.settings.clone();
    group(ui, palette, "Quality", |ui| {
        let note = match s.audio_quality {
            AudioQuality::Auto => "Good sound without wasting data, up to 256 kbps. Counts from the next song.",
            AudioQuality::High => "The best there is, 256 kbps when you are signed in. Counts from the next song.",
            AudioQuality::Normal => "About half the data, 128 kbps. Counts from the next song.",
        };
        let choices: Vec<_> = AudioQuality::ALL.iter().map(|&q| (q, None, q.display_name())).collect();
        control_row(ui, "Sound quality", note, vec2(196.0, 32.0), |ui| {
            if let Some(next) = kit::deck(ui, palette, &choices, s.audio_quality, 32.0) {
                actions.push(UiAction::SetAudioQuality(next));
            }
        });
    });

    group(ui, palette, "While you listen", |ui| {
        if toggle_row(ui, palette, "Keep the music going", "When the list ends, similar songs follow.", s.autoplay_radio) {
            actions.push(UiAction::SetAutoplayRadio(!s.autoplay_radio));
        }
        if toggle_row(ui, palette, "Remember the volume", "Resona starts as loud as you left it.", s.remember_volume) {
            actions.push(UiAction::SetRememberVolume(!s.remember_volume));
        }
    });
}

// ============================================================================
// App
// ============================================================================

fn program(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    two_sides(app, ui, palette, actions, [window, your_music]);
}

fn window(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let s = app.settings.clone();
    group(ui, palette, "Window", |ui| {
        if toggle_row(ui, palette, "Keep playing when the window closes", "Resona stays in the tray. Off means closing the window quits it.", s.close_to_tray) {
            actions.push(UiAction::SetCloseToTray(!s.close_to_tray));
        }
        if toggle_row(ui, palette, "Start with the computer", "Opens Resona when you log in.", s.launch_at_login) {
            actions.push(UiAction::SetLaunchAtLogin(!s.launch_at_login));
        }
    });

    group(ui, palette, "On this computer", |ui| {
        let (title, note) = match app.desktop_integration {
            DesktopIntegrationStatus::InstalledSystem => ("Installed", "Resona came with a system package. Remove it with your package manager."),
            DesktopIntegrationStatus::InstalledUser if cfg!(target_os = "windows") => ("Installed", "You find Resona in the Start menu and on the desktop."),
            DesktopIntegrationStatus::InstalledUser => ("Installed", "You find Resona among your applications."),
            DesktopIntegrationStatus::Portable => ("Not installed yet", "Resona runs from a single file. Install it to find it among your applications."),
        };
        control_row(ui, title, note, vec2(116.0, 34.0), |ui| {
            if app.installing_app {
                ui.spinner();
                return;
            }
            match app.desktop_integration {
                DesktopIntegrationStatus::Portable => {
                    if kit::key(ui, palette, Some(Icon::Download), "Install", Tone::Accent).clicked() {
                        actions.push(UiAction::InstallDesktopApp);
                    }
                }
                DesktopIntegrationStatus::InstalledUser => {
                    if kit::small_key(ui, palette, Some(Icon::Trash), "Uninstall", Tone::Plain).clicked() {
                        actions.push(UiAction::UninstallDesktopApp);
                    }
                }
                DesktopIntegrationStatus::InstalledSystem => {}
            }
        });
    });
}

fn your_music(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let s = app.settings.clone();
    group(ui, palette, "Your music", |ui| {
        let country = s.explore_country.clone();
        control_row(ui, "Country for Explore", "Automatic follows your YouTube Music account.", vec2(230.0, 32.0), |ui| {
            let mut name = theme::explore_country_label(country.as_deref());
            if country.is_none() {
                name = "Automatic".to_owned();
            }
            egui::ComboBox::from_id_salt("settings_explore_country_combo").width(214.0).height(320.0).selected_text(name).show_ui(ui, |ui| {
                if ui.selectable_label(country.is_none(), "Automatic").clicked() {
                    actions.push(UiAction::SetExploreCountry(None));
                }
                for &(code, name) in theme::EXPLORE_COUNTRIES {
                    let on = country.as_deref().is_some_and(|c| c.eq_ignore_ascii_case(code));
                    if ui.selectable_label(on, name).clicked() {
                        actions.push(UiAction::SetExploreCountry(Some(code.to_owned())));
                    }
                }
            });
        });
        let names: Vec<String> = theme::LIKED_FETCH_LIMIT_PRESETS.iter().map(|&n| with_thousands(n)).collect();
        let choices: Vec<_> = theme::LIKED_FETCH_LIMIT_PRESETS.iter().zip(&names).map(|(&n, name)| (n, None, name.as_str())).collect();
        control_row(ui, "Liked songs to load at most", "Used by \u{201c}Load all\u{201d} on the Liked songs page.", vec2(250.0, 32.0), |ui| {
            if let Some(next) = kit::deck(ui, palette, &choices, s.liked_fetch_limit, 32.0) {
                actions.push(UiAction::SetLikedFetchLimit(next));
            }
        });
    });
}

fn with_thousands(n: usize) -> String {
    if n >= 1000 { format!("{},{:03}", n / 1000, n % 1000) } else { n.to_string() }
}

// ============================================================================
// Account
// ============================================================================

fn account(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    two_sides(app, ui, palette, actions, [who_you_are, kept_here]);
}

/// Picture, name and a line about somebody. Returns the place for a key at the end.
fn account_row(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, user: Option<&ytm_core::AccountInfo>, note: &str) -> Ui {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 66.0), Sense::hover());
    let avatar = Rect::from_center_size(pos2(rect.min.x + 38.0, rect.center().y), Vec2::splat(48.0));
    let name = user.map_or("You are not signed in", |a| a.name.as_str());
    match user.and_then(|a| a.avatar_url.as_deref()) {
        Some(url) => app.art_cache.paint_thumbnail(ui, avatar, Some(url), CornerRadius::same(24), name),
        None if user.is_some() => icons::paint_artist_placeholder(ui.painter(), avatar, name),
        None => kit::paint_icon_sticker(ui.painter(), avatar.shrink(3.0), palette.key_hover, Icon::User, -0.06),
    }
    let x = avatar.max.x + 16.0;
    let room = rect.max.x - x - 130.0;
    kit::paint_line(ui, pos2(x, rect.center().y - 11.0), Align2::LEFT_CENTER, name, kit::bold(16.0), theme::TEXT_PRIMARY, room);
    kit::paint_line(ui, pos2(x, rect.center().y + 12.0), Align2::LEFT_CENTER, note, FontId::proportional(13.5), theme::TEXT_SECONDARY, room);
    right_side(ui, rect)
}

fn who_you_are(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    group(ui, palette, "Your YouTube Music account", |ui| {
        let user = app.account.clone();
        let note = match &user {
            Some(a) => a.handle.as_deref().unwrap_or("Signed in"),
            None => "Sign in for your liked songs, your playlists and better sound.",
        };
        let mut end = account_row(app, ui, palette, user.as_ref(), note);
        if user.is_some() {
            if kit::small_key(&mut end, palette, Some(Icon::SignOut), "Sign out", Tone::Plain).clicked() {
                actions.push(UiAction::SignOut);
            }
        } else if kit::key(&mut end, palette, Some(Icon::SignIn), "Sign in", Tone::Accent).clicked() {
            actions.push(UiAction::OpenAuthModal);
        }
    });
}

fn kept_here(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    group(ui, palette, "Kept on this computer", |ui| {
        let stats = app.art_cache.stats();
        let note = format!("{} covers in graphics memory, {}. They load again when you need them.", stats.texture_count, stats.vram_display());
        control_row(ui, "Covers", &note, vec2(96.0, 32.0), |ui| {
            if kit::small_key(ui, palette, Some(Icon::Trash), "Clear", Tone::Plain).clicked() {
                actions.push(UiAction::ClearArtworkCache);
            }
        });
        let kept = style_files::kept();
        if kept > 0 {
            let note = format!("{} from GitHub, for the styles you have used. Deleting them takes you back to the plain look.", style_files::megabytes(kept));
            control_row(ui, "Style files", &note, vec2(96.0, 32.0), |ui| {
                if kit::small_key(ui, palette, Some(Icon::Trash), "Delete", Tone::Plain).clicked() {
                    actions.push(UiAction::ForgetStyleFiles);
                }
            });
        }
        control_row(ui, "Settings and sign-in", &formatted_config_dir(), vec2(130.0, 32.0), |ui| {
            if kit::small_key(ui, palette, Some(Icon::Folder), "Open folder", Tone::Plain).clicked() {
                actions.push(UiAction::OpenConfigFolder);
            }
        });
    });
}

fn formatted_config_dir() -> String {
    let Ok(dir) = ytm_api::auth::config_dir() else {
        return "In the settings folder of your user account".to_owned();
    };
    directories::BaseDirs::new()
        .and_then(|base| dir.strip_prefix(base.home_dir()).ok().map(|rel| format!("~/{}", rel.display())))
        .unwrap_or_else(|| dir.display().to_string())
}

// ============================================================================
// Shortcuts
// ============================================================================

fn shortcuts(ui: &mut Ui, palette: &AlbumPalette) {
    group(ui, palette, "Without the mouse", |ui| {
        let columns = if ui.available_width() > 700.0 { 2 } else { 1 };
        let gap = 40.0;
        let w = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
        let per = KEYBOARD_SHORTCUTS.len().div_ceil(columns);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for part in KEYBOARD_SHORTCUTS.chunks(per) {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (what, ways) in part {
                        shortcut_row(ui, w, what, ways);
                    }
                });
            }
        });
    });
}

fn shortcut_row(ui: &mut Ui, w: f32, what: &str, ways: &[&[&str]]) {
    let (rect, _) = ui.allocate_exact_size(vec2(w, 42.0), Sense::hover());
    let mut x = rect.max.x - 10.0;
    for (i, way) in ways.iter().enumerate().rev() {
        for key in way.iter().rev() {
            // Drawn like the keys under your fingers, and those can be pressed.
            let galley = ui.painter().layout_no_wrap((*key).to_owned(), kit::bold(12.5), theme::INK_DARK);
            let size = vec2((galley.size().x + 15.0).max(28.0), 28.0);
            let cap = Rect::from_min_size(pos2(x - size.x, rect.center().y - size.y * 0.5), size);
            let top = kit::paint_key(ui.painter(), cap, 6.0, ink::CREAM, kit::KEY_DEPTH, 0.0);
            ui.painter().galley(top.center() - galley.size() * 0.5, galley, theme::INK_DARK);
            x = cap.min.x - 4.0;
        }
        if i > 0 {
            let or = ui.painter().text(pos2(x - 5.0, rect.center().y), Align2::RIGHT_CENTER, "or", FontId::proportional(13.0), theme::TEXT_MUTED);
            x = or.min.x - 9.0;
        }
    }
    kit::paint_line(ui, pos2(rect.min.x + 14.0, rect.center().y), Align2::LEFT_CENTER, what, FontId::proportional(14.5), theme::TEXT_PRIMARY, x - rect.min.x - 22.0);
}

// ============================================================================
// About
// ============================================================================

fn about(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let width = ui.available_width();
    kit::poster_frame(ui, palette, Margin::same(24), None, |ui| {
        ui.set_width(width - 48.0);
        ui.horizontal(|ui| {
            let (logo, _) = ui.allocate_exact_size(Vec2::splat(104.0), Sense::hover());
            if let Some(tex) = theme::logo(ui.ctx(), "about", logo.width()) {
                // On whole pixels, so none of them is smeared over two.
                let ppp = ui.ctx().pixels_per_point();
                let logo = Rect::from_min_size((logo.min.to_vec2() * ppp).round().to_pos2() / ppp, tex.size_vec2() / ppp);
                Image::from_texture(SizedTexture::new(tex.id(), logo.size())).paint_at(ui, logo);
            } else {
                kit::paint_icon_sticker(ui.painter(), logo, theme::ACCENT, Icon::Play, 0.0);
            }
            ui.add_space(18.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(RichText::new("Resona").size(38.0).display().color(theme::TEXT_PRIMARY));
                ui.label(RichText::new(format!("Version {}", updater::CURRENT_VERSION)).size(15.0).color(theme::TEXT_PRIMARY));
                ui.label(RichText::new("A small, fast player for YouTube Music, written in Rust.").size(14.5).color(theme::TEXT_SECONDARY));
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    update_key(app, ui, palette, actions);
                    if kit::key(ui, palette, Some(Icon::ExternalLink), "Open on GitHub", Tone::Plain).on_hover_text(REPO_URL).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(REPO_URL));
                    }
                });
            });
        });
    });
    ui.add_space(26.0);

    two_sides(app, ui, palette, actions, [updates, inside]);
}

fn updates(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let auto = app.settings.auto_check_updates;
    group(ui, palette, "Updates", |ui| {
        if toggle_row(ui, palette, "Look for updates at the start", "Asks GitHub once when Resona opens. Nothing is installed without you.", auto) {
            actions.push(UiAction::SetAutoCheckUpdates(!auto));
        }
    });
}

fn inside(_: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, _: &mut Vec<UiAction>) {
    group(ui, palette, "Inside", |ui| {
        control_row(ui, "Sound engine", &views::plain_facts(audio_engine::audio_backend_summary()), Vec2::ZERO, |_| {});
        control_row(ui, "Letters", "Onest and Dela Gothic One, both free under the SIL Open Font License.", Vec2::ZERO, |_| {});
    });
}

fn update_key(app: &YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let waiting = |ui: &mut Ui, text: String| {
        ui.spinner();
        ui.label(RichText::new(text).size(14.0).color(theme::TEXT_PRIMARY));
    };
    match &app.update_status {
        UpdateUiStatus::Checking => waiting(ui, "Looking for updates".to_owned()),
        UpdateUiStatus::Downloading { version, stage, .. } => waiting(ui, format!("Updating to {version}: {stage}")),
        UpdateUiStatus::Applying => waiting(ui, "Restarting Resona".to_owned()),
        UpdateUiStatus::Available(release) => {
            if kit::key(ui, palette, Some(Icon::Download), &format!("Update to {}", release.version), Tone::Accent).clicked() {
                actions.push(UiAction::InstallAvailableUpdate);
            }
        }
        UpdateUiStatus::UpToDate | UpdateUiStatus::Idle => {
            let done = matches!(app.update_status, UpdateUiStatus::UpToDate);
            let (icon, label) = if done { (Icon::Check, "This is the newest version") } else { (Icon::Refresh, "Check for updates") };
            if kit::key(ui, palette, Some(icon), label, Tone::Plain).clicked() {
                actions.push(UiAction::CheckForUpdates);
            }
        }
    }
}

// ============================================================================
// Rows
// ============================================================================

fn group(ui: &mut Ui, palette: &AlbumPalette, title: &str, add: impl FnOnce(&mut Ui)) {
    kit::section(ui, title);
    ui.add_space(6.0);
    let width = ui.available_width();
    kit::sheet_frame(ui, palette, 12.0, Margin::same(8), |ui| {
        ui.set_width(width - 16.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        add(ui);
    });
    ui.add_space(26.0);
}

fn indented(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    Frame::new().inner_margin(Margin { left: 14, right: 14, top: 4, bottom: 14 }).show(ui, add);
}

fn right_side(ui: &mut Ui, rect: Rect) -> Ui {
    ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(14.0, 0.0))).layout(Layout::right_to_left(Align::Center)))
}

/// Name and explanation on the left. Returns the row, its answer, and where the control goes.
fn row(ui: &mut Ui, title: &str, note: &str, control: Vec2, sense: Sense) -> (Rect, Response, Rect, impl FnOnce(&Ui, Rect) + use<>) {
    let total = ui.available_width();
    let pad = vec2(14.0, 11.0);
    let beside = total - control.x - pad.x * 2.0 - 20.0;
    let stacked = beside < 230.0;
    let text_w = if stacked { total - pad.x * 2.0 } else { beside };
    let title = kit::layout_rows(ui, title, kit::bold(15.0), theme::TEXT_PRIMARY, text_w, 1);
    // Under 80 letters on a line.
    let note = ui.painter().layout(note.to_owned(), FontId::proportional(13.5), theme::TEXT_SECONDARY, text_w.min(580.0));
    let text_h = title.size().y + 3.0 + note.size().y;
    let inner_h = if stacked { text_h + 10.0 + control.y } else { text_h.max(control.y) };
    let (rect, response) = ui.allocate_exact_size(vec2(total, inner_h + pad.y * 2.0), sense);
    let top = if stacked { rect.min.y + pad.y } else { rect.center().y - text_h * 0.5 };
    let spot = if stacked {
        Rect::from_min_size(pos2(rect.min.x + pad.x, rect.max.y - pad.y - control.y), control)
    } else {
        Rect::from_min_size(pos2(rect.max.x - pad.x - control.x, rect.center().y - control.y * 0.5), control)
    };
    let paint = move |ui: &Ui, rect: Rect| {
        let x = rect.min.x + pad.x;
        let note_y = top + title.size().y + 3.0;
        ui.painter().galley(pos2(x, top), title, theme::TEXT_PRIMARY);
        ui.painter().galley(pos2(x, note_y), note, theme::TEXT_SECONDARY);
    };
    (rect, response, spot, paint)
}

fn control_row(ui: &mut Ui, title: &str, note: &str, control: Vec2, add: impl FnOnce(&mut Ui)) {
    let (rect, _, spot, paint) = row(ui, title, note, control, Sense::hover());
    paint(ui, rect);
    if control != Vec2::ZERO {
        let right = spot.min.x > rect.center().x;
        let layout = if right { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
        add(&mut ui.new_child(egui::UiBuilder::new().max_rect(spot).layout(layout)));
    }
}

/// The whole row is the switch, not only the switch.
pub(super) fn toggle_row(ui: &mut Ui, palette: &AlbumPalette, title: &str, note: &str, on: bool) -> bool {
    let (rect, response, spot, paint) = row(ui, title, note, vec2(50.0, 28.0), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover_t = anim::hover_t(ui.ctx(), response.id.with("row"), ui.rect_contains_pointer(rect));
    if hover_t > 0.01 {
        let color: Color32 = theme::with_alpha(palette.bg_hover, (hover_t * 150.0) as u8);
        ui.painter().rect_filled(rect, CornerRadius::same(8), color);
    }
    paint(ui, rect);
    let mut end = ui.new_child(egui::UiBuilder::new().max_rect(spot).layout(Layout::left_to_right(Align::Center)));
    let switch = kit::switch(&mut end, palette, on, title);
    response.clicked() || switch.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_numbers_get_a_comma() {
        assert_eq!(with_thousands(500), "500");
        assert_eq!(with_thousands(2000), "2,000");
        assert_eq!(with_thousands(10_050), "10,050");
    }

    #[test]
    fn the_dial_is_empty_for_saver_and_full_for_beautiful() {
        let lit = |mark: f32| (0..KNOB_DOTS).filter(|&i| dot_is_lit(i, (mark - 1.0) * KNOB_SWING)).count();
        assert_eq!(lit(Power::Saver as usize as f32), 1);
        assert_eq!(lit(Power::Balanced as usize as f32), KNOB_DOTS / 2 + 1);
        assert_eq!(lit(Power::Beautiful as usize as f32), KNOB_DOTS);
    }

    #[test]
    fn the_knob_glides_between_all_marks_also_when_animations_are_off() {
        let mark = |p: Power| (p as usize as f32 - 1.0) * KNOB_SWING;
        let ctx = egui::Context::default();
        let mut time = 0.0;
        let mut frame = |to: f32, animations: bool| {
            time += 1.0 / 60.0;
            let mut angle = 0.0;
            let _ = ctx.run(egui::RawInput { time: Some(time), ..Default::default() }, |ctx| {
                anim::sync_frame_state(ctx, animations, false, true);
                angle = turned(ctx, egui::Id::new("knob"), to);
            });
            angle
        };
        let way = [Power::Beautiful, Power::Balanced, Power::Saver, Power::Balanced, Power::Beautiful];
        let mut at = frame(mark(way[0]), true);
        assert_eq!(at, mark(way[0]));
        for p in &way[1..] {
            let mut steps = 0;
            while at != mark(*p) {
                let next = frame(mark(*p), *p != Power::Saver);
                assert!((next - at).abs() < KNOB_SWING * 0.2, "{p:?}: jumps from {at} to {next}");
                (at, steps) = (next, steps + 1);
                assert!(steps < 40);
            }
            assert!(steps >= 10, "{p:?} takes {steps} frames");
        }
    }

    #[test]
    fn every_settings_tab_has_a_key() {
        use SettingsTab as T;
        for tab in [T::Look, T::Sound, T::App, T::Account, T::Keys, T::About] {
            assert_eq!(TABS.iter().filter(|(t, _, _)| *t == tab).count(), 1);
        }
    }
}
