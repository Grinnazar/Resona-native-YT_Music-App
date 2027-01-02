use egui::{Frame, ScrollArea, Ui};
use ytm_core::{HomeItem, HomeSection, Track};

use crate::app::{DiscoverMode, NavTab, UiAction, YtMusicApp};
use crate::icons::Icon;
use crate::kit::{self, Tone};
use crate::views::{self, place};

/// Home and Explore share this page frame; the sidebar opens either one directly.
pub fn render(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    let explore = app.discover_mode == DiscoverMode::Explore;

    Frame::new().inner_margin(views::PAGE_MARGIN).show(ui, |ui| {
        let (sticker, title) = if explore { (place::EXPLORE, "Explore") } else { (place::HOME, "Home") };
        views::page_header(app, ui, actions, sticker, title, |ui, actions| {
            if explore {
                if kit::key(ui, &palette, Some(Icon::Shuffle), "Shuffle this page", Tone::Plain)
                    .on_hover_text("Get other genres, moods and songs")
                    .clicked()
                {
                    actions.push(UiAction::RefreshDiscover);
                }
            } else if kit::icon_key(ui, &palette, Icon::Refresh, 34.0, 16.0, false, "Refresh").clicked() {
                actions.push(UiAction::RefreshDiscover);
            }
        });

        if explore {
            views::explore::render(app, ui, actions);
            return;
        }

        let sections = app.home_feed.sections.clone();
        if let Some(err) = app.home_error.clone() {
            views::render_error_banner(ui, &palette, &format!("Home could not load. {err}"), || actions.push(UiAction::RefreshDiscover));
            ui.add_space(14.0);
        }
        if sections.is_empty() {
            if app.home_loading {
                kit::loading(ui, &palette, "Looking for music you might like");
            } else if app.home_error.is_none() {
                kit::notice(ui, &palette, place::HOME, "Nothing here yet", "Press the refresh key at the top right, or search for a song you know.");
            }
            return;
        }

        let mut shelves = ScrollArea::vertical().id_salt("home_scroll").auto_shrink([false, false]);
        if std::mem::take(&mut app.home_from_top) {
            shelves = shelves.vertical_scroll_offset(0.0);
        }
        shelves.show(ui, |ui| {
            for (idx, section) in sections.iter().filter(|s| !s.items.is_empty()).enumerate() {
                if idx == 0 && ui.available_width() > 720.0 && render_front_shelf(app, ui, section, actions) {
                    continue;
                }
                views::shelf(ui, &palette, ("home", idx), &section.title, |ui| render_items(app, ui, &section.items, actions));
            }

            if app.home_feed.continuation.is_some() {
                ui.vertical_centered(|ui| {
                    if app.home_loading_more {
                        ui.spinner();
                    } else if kit::key(ui, &palette, Some(Icon::ChevronDown), "Show more", Tone::Plain).clicked() {
                        actions.push(UiAction::LoadMoreDiscover);
                    }
                });
                ui.add_space(24.0);
            }
        });
    });
}

pub fn render_items(app: &mut YtMusicApp, ui: &mut Ui, items: &[HomeItem], actions: &mut Vec<UiAction>) {
    for item in items {
        match item {
            HomeItem::Track(track) => views::render_track_card(app, ui, track, actions),
            HomeItem::Playlist(pl) => views::render_playlist_card(app, ui, pl, NavTab::Discover, actions),
            HomeItem::Artist(artist) => views::render_artist_card(app, ui, artist, actions),
        }
    }
}

/// The first section is the front of the shop: one song on a poster, the others within reach beside it.
/// Returns `false` when the section has too few songs for that.
fn render_front_shelf(app: &mut YtMusicApp, ui: &mut Ui, section: &HomeSection, actions: &mut Vec<UiAction>) -> bool {
    let tracks: Vec<&Track> = section.items.iter().filter_map(|i| if let HomeItem::Track(t) = i { Some(t) } else { None }).collect();
    if tracks.len() < 4 || tracks.len() < section.items.len() {
        return false;
    }
    kit::section(ui, &section.title);
    ui.add_space(6.0);
    let room = ui.available_width() - 8.0;
    let gap = 14.0;
    let poster_w = (room * 0.52).clamp(430.0, 760.0);
    let columns = if room - poster_w - gap > 520.0 { 2 } else { 1 };
    let tile_w = (room - poster_w - gap - 6.0 * (columns - 1) as f32) / columns as f32;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let on_now = app.snapshot.current_track.as_ref().is_some_and(|c| c.video_id == tracks[0].video_id);
        views::render_song_poster(app, ui, tracks[0], poster_w, if on_now { "On now" } else { "Start here" }, actions);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 7.0);
            for row in tracks[1..].chunks(columns).take(3) {
                ui.horizontal(|ui| {
                    for track in row {
                        views::render_track_tile(app, ui, track, tile_w, actions);
                    }
                });
            }
        });
    });
    ui.add_space(26.0);
    let left = tracks.get(1 + columns * 3..).unwrap_or_default();
    if (1..=4).contains(&left.len()) {
        // Too few for a shelf of their own.
        ui.scope(|ui| views::track_tiles(app, ui, left, actions));
        ui.add_space(24.0);
    } else if !left.is_empty() {
        ui.horizontal(|ui| {
            egui::ScrollArea::horizontal().id_salt("home_front_rest").auto_shrink([false, true]).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = views::CARD_GAP;
                    for track in left {
                        views::render_track_card(app, ui, track, actions);
                    }
                });
            });
        });
        ui.add_space(24.0);
    }
    true
}
