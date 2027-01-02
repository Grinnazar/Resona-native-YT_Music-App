use egui::{Align, Color32, CornerRadius, Frame, Layout, Rect, RichText, ScrollArea, Sense, TextEdit, Ui, Vec2, vec2};
use ytm_core::{ArtistSummary, HomeItem, SearchFilter};

use crate::anim;
use crate::app::{NavTab, UiAction, YtMusicApp};
use crate::icons::{self, Icon};
use crate::kit::{self, Tone};
use crate::media;
use crate::theme::{self, AlbumPalette};
use crate::views::{self, HeroArt, place};

pub fn render(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    Frame::new().inner_margin(views::PAGE_MARGIN).show(ui, |ui| {
        views::page_header(app, ui, actions, place::SEARCH, "Search", |_, _| {});
        if render_field(app, ui, &palette) {
            actions.push(UiAction::SubmitSearch);
        }
        ui.add_space(11.0);
        let filters = [
            (SearchFilter::All, None, "Everything"),
            (SearchFilter::Songs, None, "Songs"),
            (SearchFilter::Artists, None, "Artists"),
            (SearchFilter::Albums, None, "Albums"),
            (SearchFilter::Playlists, None, "Playlists"),
        ];
        if let Some(filter) = kit::deck(ui, &palette, &filters, app.search_filter, 32.0) {
            actions.push(UiAction::SetSearchFilter(filter));
        }
        ui.add_space(18.0);

        if let Some(err) = app.search_error.clone() {
            views::render_error_banner(ui, &palette, &format!("The search did not work. {err}"), || actions.push(UiAction::SubmitSearch));
            ui.add_space(14.0);
        }
        if app.search_loading {
            kit::loading(ui, &palette, "Flipping through the records");
            return;
        }
        let Some(results) = app.search_results.clone() else {
            kit::notice(ui, &palette, place::SEARCH, "What do you want to hear?", "Type a song, an artist or an album and press Enter. Ctrl+F brings you here from anywhere.");
            return;
        };
        if results.top_result.is_none() && results.top_artist.is_none() && results.tracks.is_empty() && results.artists.is_empty() && results.playlists.is_empty() {
            kit::notice(ui, &palette, place::SEARCH, "Nothing found", "Check the spelling, or pick \u{201c}Everything\u{201d} above to look in all shelves.");
            return;
        }

        ScrollArea::vertical().id_salt("search_results_scroll").auto_shrink([false, false]).show(ui, |ui| {
            let width = (ui.available_width() - 8.0).min(900.0);
            if let Some(artist) = &results.top_artist {
                render_top_artist(app, ui, artist, width, "Best match", actions);
                ui.add_space(24.0);
            } else if let Some(top) = &results.top_result {
                match top {
                    HomeItem::Track(track) => views::render_song_poster(app, ui, track, width, "Best match", actions),
                    HomeItem::Playlist(list) => {
                        let list_pal = list.thumbnail_url.as_deref().and_then(|u| app.art_cache.palette(u)).unwrap_or(palette);
                        views::hero(
                            app,
                            ui,
                            &list_pal,
                            width,
                            HeroArt::of_list(list),
                            &list.title,
                            |_, ui, _| {
                                ui.label(RichText::new(views::plain_facts(&list.subtitle)).size(15.0).color(theme::TEXT_SECONDARY));
                            },
                            |_, ui, actions| {
                                if kit::key(ui, &list_pal, Some(Icon::Playlist), "Look inside", Tone::Accent).clicked() {
                                    actions.push(UiAction::OpenPlaylist { summary: list.clone(), return_to: NavTab::Search });
                                }
                            },
                            actions,
                        );
                    }
                    HomeItem::Artist(artist) => render_top_artist(app, ui, artist, width, "Best match", actions),
                }
                ui.add_space(24.0);
            }

            if !results.tracks.is_empty() {
                kit::section(ui, "Songs");
                ui.add_space(4.0);
                ui.scope(|ui| views::track_list(app, ui, &results.tracks, true, |i| UiAction::PlayTrackWithRadio(results.tracks[i].clone()), actions));
                ui.add_space(24.0);
            }
            if !results.artists.is_empty() {
                views::shelf(ui, &palette, "search_artists", "Artists", |ui| {
                    for artist in &results.artists {
                        views::render_artist_card(app, ui, artist, actions);
                    }
                });
            }
            if !results.playlists.is_empty() {
                kit::section(ui, "Playlists and albums");
                ui.add_space(6.0);
                views::playlists::card_grid(app, ui, &results.playlists, NavTab::Search, actions);
            }
        });
    });
}

/// The search field. Returns `true` when the search should start.
fn render_field(app: &mut YtMusicApp, ui: &mut Ui, palette: &AlbumPalette) -> bool {
    let mut go = false;
    let hint = "Songs, artists, albums, playlists";
    let (rect, _) = ui.allocate_exact_size(vec2((ui.available_width() - 8.0).min(760.0), 52.0), Sense::hover());
    kit::paint_tray(ui.painter(), rect, 13.0, palette);
    let mut row = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(8.0, 7.0))).layout(Layout::left_to_right(Align::Center)));
    let ui = &mut row;
    ui.spacing_mut().item_spacing.x = 8.0;
    let (icon, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
    icons::paint_icon(ui.painter(), Rect::from_center_size(icon.center(), Vec2::splat(20.0)), Icon::Search, theme::TEXT_SECONDARY);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if kit::key(ui, palette, None, "Search", Tone::Accent).clicked() {
            go = true;
        }
        if !app.search_query.is_empty() && icons::icon_button(ui, Icon::Close, 30.0, 13.0, theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, None, "Clear").clicked() {
            app.search_query.clear();
            app.focus_search_input = true;
        }
        let edit = ui.add_sized(
            vec2(ui.available_width(), 30.0),
            TextEdit::singleline(&mut app.search_query)
                .frame(false)
                .vertical_align(Align::Center)
                .hint_text(RichText::new(hint).color(theme::TEXT_MUTED))
                .font(egui::FontId::proportional(18.0)),
        );
        if app.focus_search_input {
            edit.request_focus();
            app.focus_search_input = false;
        }
        if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            go = true;
        }
        if edit.has_focus() {
            ui.painter().with_clip_rect(Rect::EVERYTHING).rect_stroke(rect, CornerRadius::same(13), egui::Stroke::new(2.0_f32, palette.primary), egui::StrokeKind::Outside);
        }
    });
    go
}

/// An artist on a poster, with `label` on a sticker.
pub fn render_top_artist(app: &mut YtMusicApp, ui: &mut Ui, artist: &ArtistSummary, width: f32, label: &str, actions: &mut Vec<UiAction>) {
    let room = app.palette();
    let palette = artist.thumbnail_url.as_deref().and_then(|u| app.art_cache.palette(u)).unwrap_or(room);
    let out = kit::poster_frame(ui, &palette, egui::Margin::same(20), None, |ui| {
        ui.set_width(width - 40.0);
        ui.horizontal(|ui| {
            let side = 148.0;
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
            let hovered = response.hovered();
            let hover_t = anim::hover_t_with_duration(ui.ctx(), response.id.with("art_h"), hovered, 0.22);
            let light_t = anim::hover_t_with_duration(ui.ctx(), response.id.with("art_light"), hovered, 0.55);
            media::paint_artist(app, ui, rect.center(), side * 0.5, artist.thumbnail_url.as_deref(), &artist.browse_id, &palette, hover_t, light_t);
            ui.add_space(22.0);
            views::beside_cover(ui, side, |ui| {
                let galley = kit::layout_rows(ui, &artist.name, kit::display(34.0), theme::TEXT_PRIMARY, ui.available_width(), 1);
                let (at, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
                ui.painter().galley(at.min, galley, theme::TEXT_PRIMARY);
                if !artist.subtitle.is_empty() {
                    ui.label(RichText::new(views::plain_facts(&artist.subtitle)).size(14.0).color(theme::TEXT_SECONDARY));
                }
                ui.add_space(8.0);
                if kit::key(ui, &palette, Some(Icon::Artist), "Open artist", Tone::Accent).clicked() {
                    actions.push(UiAction::OpenArtist {
                        name: artist.name.clone(),
                        browse_id: (!artist.browse_id.is_empty()).then(|| artist.browse_id.clone()),
                    });
                }
            });
        });
    });
    if !label.is_empty() {
        let half = ui.painter().layout_no_wrap(label.to_owned(), kit::bold(13.5), Color32::WHITE).size().x * 0.5;
        kit::paint_word_sticker(ui.painter(), out.response.rect.right_top() + vec2(-(16.0 + half), 24.0), label, palette.pop, 13.5, 0.07);
    }
}
