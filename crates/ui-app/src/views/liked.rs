use egui::{Frame, RichText, ScrollArea, Ui};

use crate::app::{UiAction, YtMusicApp};
use crate::icons::Icon;
use crate::kit::{self, Tone};
use crate::theme;
use crate::views::{self, HeroArt, place};

pub fn render(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();

    Frame::new().inner_margin(views::PAGE_MARGIN).show(ui, |ui| {
        let signed_in = app.account.is_some();
        views::page_header(app, ui, actions, place::LIKED, "Liked songs", |ui, actions| {
            if signed_in && kit::icon_key(ui, &palette, Icon::Refresh, 34.0, 16.0, false, "Refresh").clicked() {
                actions.push(UiAction::RefreshLiked);
            }
        });

        if !signed_in {
            views::render_sign_in_prompt(
                ui,
                &palette,
                place::LIKED,
                "Your liked songs live here",
                "Sign in and every song you ever gave a thumbs up on YouTube Music shows up on this page.",
                actions,
            );
            return;
        }
        if let Some(err) = app.liked_error.clone() {
            views::render_error_banner(ui, &palette, &format!("Your liked songs could not load. {err}"), || actions.push(UiAction::RefreshLiked));
            ui.add_space(14.0);
        }
        // Taken out for this frame instead of copied: the list can hold thousands of songs.
        let Some(detail) = app.liked_songs.take() else {
            if app.liked_loading {
                kit::loading(ui, &palette, "Getting your liked songs");
            }
            return;
        };

        ScrollArea::vertical().id_salt("liked_songs_scroll").auto_shrink([false, false]).show(ui, |ui| {
            let count = detail.tracks.len();
            let more = detail.continuation.is_some();
            let width = ui.available_width() - 8.0;
            views::hero(
                app,
                ui,
                &palette,
                width,
                HeroArt::Liked { playing: false },
                &if count == 1 { "1 song you like".to_owned() } else { format!("{count}{} songs you like", if more { "+" } else { "" }) },
                |_, _, _| {},
                |app, ui, actions| {
                    ui.add_enabled_ui(count > 0, |ui| {
                        if kit::key(ui, &palette, Some(Icon::Play), "Play all", Tone::Pop).clicked() {
                            actions.push(views::play_from(&detail.tracks, 0));
                        }
                        if kit::key(ui, &palette, Some(Icon::Shuffle), "Shuffle", Tone::Plain).clicked() {
                            actions.push(UiAction::ShufflePlayTracks(detail.tracks.clone()));
                        }
                    });
                    if app.liked_fetching_all {
                        ui.spinner();
                        ui.label(RichText::new(format!("Loading, {count} so far")).size(13.0).color(theme::TEXT_SECONDARY));
                    } else if more && count < app.settings.liked_fetch_limit {
                        let tip = format!("Loads up to {} songs. Change the limit in Settings, under App.", app.settings.liked_fetch_limit);
                        if kit::key(ui, &palette, Some(Icon::Download), "Load all", Tone::Plain).on_hover_text(tip).clicked() {
                            actions.push(UiAction::FetchAllLiked);
                        }
                    }
                },
                actions,
            );
            ui.add_space(18.0);

            if detail.tracks.is_empty() {
                kit::notice(ui, &palette, (place::LIKED.0, Icon::ThumbsUp), "No likes yet", "Press the thumbs up on a song you enjoy and it lands here.");
                return;
            }
            views::track_list(app, ui, &detail.tracks, true, |i| views::play_from(&detail.tracks, i), actions);
            if more {
                ui.add_space(14.0);
                ui.vertical_centered(|ui| {
                    if app.liked_loading_more {
                        ui.spinner();
                    } else if kit::key(ui, &palette, Some(Icon::ChevronDown), "Show more", Tone::Plain).clicked() {
                        actions.push(UiAction::LoadMoreLiked);
                    }
                });
            }
            ui.add_space(24.0);
        });
        app.liked_songs = Some(detail);
    });
}
