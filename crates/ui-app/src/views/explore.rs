use egui::{Color32, RichText, ScrollArea, Ui, vec2};
use ytm_core::{ExploreSection, ExploreSectionKind, HomeItem, MoodCategory, Track};

use crate::app::{NavTab, UiAction, YtMusicApp};
use crate::icons::Icon;
use crate::kit::{self, Tone};
use crate::theme::{self, AlbumPalette};
use crate::views::{self, HeroArt, place};

/// Moods and genres to pick from, one song or playlist on a poster, then what the shuffle found.
pub fn render(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    if let Some(err) = app.explore_error.clone() {
        views::render_error_banner(ui, &palette, &format!("Explore could not load. {err}"), || actions.push(UiAction::RefreshDiscover));
        ui.add_space(14.0);
    }

    let moods = app.explore_feed.moods.clone();
    let active = app.explore_feed.active_mood.clone();
    if !moods.is_empty() {
        render_moods(ui, &palette, &moods, active.as_deref(), &mut app.explore_show_all_moods, actions);
        ui.add_space(14.0);
    }

    let has_content = app.explore_feed.spotlight.is_some() || !app.explore_feed.sections.is_empty();
    if !has_content {
        if app.explore_loading {
            kit::loading(ui, &palette, "Digging through the crates");
        } else {
            kit::notice(ui, &palette, place::EXPLORE, "Nothing dug up yet", "Press \u{201c}Shuffle this page\u{201d} or pick a mood above.");
        }
        return;
    }

    let spotlight = app.explore_feed.spotlight.clone();
    let label = app.explore_feed.spotlight_label.clone().unwrap_or_default();
    let sections = app.explore_feed.sections.clone();
    let genres = app.explore_feed.rolled_genres.clone();

    ScrollArea::vertical().id_salt("explore_scroll").auto_shrink([false, false]).show(ui, |ui| {
        if app.explore_loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Digging through the crates").size(14.0).color(theme::TEXT_SECONDARY));
            });
            ui.add_space(8.0);
        } else if !genres.is_empty() {
            ui.label(RichText::new(format!("In this mix: {}", in_words(&genres))).size(14.0).color(theme::TEXT_SECONDARY));
            ui.add_space(6.0);
        }
        if let Some(item) = &spotlight {
            render_spotlight(app, ui, item, &label, actions);
            ui.add_space(26.0);
        }
        for (idx, section) in sections.iter().enumerate().filter(|(_, s)| !s.items.is_empty()) {
            render_section(app, ui, &palette, idx, section, actions);
        }
    });
}

fn in_words(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

fn render_moods(ui: &mut Ui, palette: &AlbumPalette, moods: &[MoodCategory], active: Option<&str>, show_all: &mut bool, actions: &mut Vec<UiAction>) {
    let mut chips = |ui: &mut Ui| {
        if views::striped_key(ui, palette, "Fresh mix", None, active.is_none()).clicked() {
            actions.push(UiAction::SelectExploreMood(None));
        }
        for mood in moods {
            if views::striped_key(ui, palette, &mood.title, mood.accent_argb.map(argb), active == Some(mood.title.as_str())).clicked() {
                actions.push(UiAction::SelectExploreMood(Some(mood.clone())));
            }
        }
    };
    if *show_all {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 7.0);
            chips(ui);
            if kit::small_key(ui, palette, Some(Icon::ChevronUp), "Show fewer", Tone::Plain).clicked() {
                *show_all = false;
            }
        });
        return;
    }
    // The key to show all of them is only there when they do not fit on one line.
    let mem = ui.id().with("moods_overflow");
    let overflow = ui.data(|d| d.get_temp::<bool>(mem)).unwrap_or(false);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let room = ui.available_width();
        let row = ScrollArea::horizontal()
            .id_salt("explore_moods")
            .max_width(if overflow { room - 104.0 } else { room })
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    chips(ui);
                });
            });
        if overflow && kit::small_key(ui, palette, Some(Icon::ChevronDown), &format!("All {}", moods.len()), Tone::Plain).on_hover_text("Show every mood and genre").clicked() {
            *show_all = true;
        }
        if (row.content_size.x > room) != overflow {
            ui.data_mut(|d| d.insert_temp(mem, !overflow));
            ui.ctx().request_discard("the moods fit differently");
        }
    });
}

fn render_spotlight(app: &mut YtMusicApp, ui: &mut Ui, item: &HomeItem, label: &str, actions: &mut Vec<UiAction>) {
    let width = ui.available_width() - 8.0;
    match item {
        HomeItem::Track(track) => views::render_song_poster(app, ui, track, width, label, actions),
        HomeItem::Artist(artist) => views::search::render_top_artist(app, ui, artist, width, label, actions),
        HomeItem::Playlist(list) => {
            let room = app.palette();
            let palette = list.thumbnail_url.as_deref().and_then(|u| app.art_cache.ensure_palette(ui.ctx(), u)).unwrap_or(room);
            let rect = views::hero(
                app,
                ui,
                &palette,
                width,
                HeroArt::of_list(list),
                &list.title,
                |_, ui, _| {
                    if !list.subtitle.is_empty() {
                        ui.label(RichText::new(views::plain_facts(&list.subtitle)).size(15.0).color(theme::TEXT_SECONDARY));
                    }
                },
                |_, ui, actions| {
                    if kit::key(ui, &palette, Some(Icon::Playlist), "Look inside", Tone::Accent).clicked() {
                        actions.push(UiAction::OpenPlaylist { summary: list.clone(), return_to: NavTab::Discover });
                    }
                },
                actions,
            );
            if !label.is_empty() {
                let half = ui.painter().layout_no_wrap(label.to_owned(), kit::bold(13.5), Color32::WHITE).size().x * 0.5;
                kit::paint_word_sticker(ui.painter(), rect.min + vec2(18.0 + half, 24.0), label, palette.pop, 13.5, -0.09);
            }
        }
    }
}

fn render_section(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette, idx: usize, section: &ExploreSection, actions: &mut Vec<UiAction>) {
    let tracks: Vec<&Track> = section.items.iter().filter_map(|i| if let HomeItem::Track(t) = i { Some(t) } else { None }).collect();
    if section.kind == ExploreSectionKind::TrackGrid && !tracks.is_empty() {
        kit::section(ui, &section.title);
        ui.add_space(4.0);
        ui.scope(|ui| views::track_tiles(app, ui, &tracks, actions));
        ui.add_space(24.0);
    } else {
        views::shelf(ui, palette, ("explore", idx), &section.title, |ui| views::home::render_items(app, ui, &section.items, actions));
    }
}

fn argb(argb: u32) -> Color32 {
    Color32::from_rgb((argb >> 16) as u8, (argb >> 8) as u8, argb as u8)
}
