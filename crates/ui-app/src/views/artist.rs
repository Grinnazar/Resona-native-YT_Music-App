use egui::{Align, Frame, Layout, Margin, RichText, ScrollArea, Sense, Ui, Vec2};
use ytm_core::{ArtistDetail, PlaylistSummary};

use crate::anim;
use crate::app::{NavTab, UiAction, YtMusicApp};
use crate::icons::Icon;
use crate::kit::{self, Tone};
use crate::media;
use crate::theme::{self, AlbumPalette};
use crate::views::{self, place};

/// One artist: a tour poster, the best songs, the records and who to try next.
pub fn render(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    Frame::new().inner_margin(views::PAGE_MARGIN).show(ui, |ui| {
        views::page_header(app, ui, actions, place::ARTIST, "Artist", |_, _| {});

        if let Some(err) = app.artist_page.error.clone() {
            views::render_error_banner(ui, &palette, &format!("This artist could not load. {err}"), || actions.push(UiAction::RetryArtist));
            ui.add_space(14.0);
        }
        let Some(artist) = app.artist_page.detail.clone() else {
            if app.artist_page.loading {
                let name = &app.artist_page.requested_name;
                kit::loading(ui, &palette, &if name.is_empty() { "Getting the artist".to_owned() } else { format!("Getting the records of {name}") });
            } else if app.artist_page.error.is_none() {
                kit::notice(ui, &palette, place::ARTIST, "No artist picked", "Click the name of an artist under any song to see their records.");
            }
            return;
        };

        let hero_pal = [&artist.banner_url, &artist.thumbnail_url]
            .into_iter()
            .find_map(|url| url.as_deref().and_then(|u| app.art_cache.palette(u)))
            .unwrap_or(palette);

        ScrollArea::vertical().id_salt(("artist_page_scroll", &artist.browse_id, &artist.name)).auto_shrink([false, false]).show(ui, |ui| {
            render_poster(app, ui, &artist, &hero_pal, actions);
            ui.add_space(26.0);

            if !artist.top_songs.is_empty() {
                ui.horizontal(|ui| {
                    kit::section(ui, "Most played songs");
                    let Some(browse_id) = artist.top_songs_browse_id.clone() else { return };
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(6.0);
                        if kit::small_key(ui, &palette, Some(Icon::Playlist), "All songs", Tone::Plain).clicked() {
                            actions.push(UiAction::OpenPlaylist { summary: all_songs(&artist, browse_id), return_to: NavTab::Artist });
                        }
                    });
                });
                ui.add_space(4.0);
                ui.scope(|ui| views::track_list(app, ui, &artist.top_songs, true, |i| views::play_from(&artist.top_songs, i), actions));
                ui.add_space(26.0);
            }
            for (id, title, lists) in [("artist_albums", "Albums", &artist.albums), ("artist_singles", "Singles and EPs", &artist.singles)] {
                if !lists.is_empty() {
                    views::shelf(ui, &palette, id, title, |ui| {
                        for list in lists {
                            views::render_playlist_card(app, ui, list, NavTab::Artist, actions);
                        }
                    });
                }
            }
            if !artist.related_artists.is_empty() {
                views::shelf(ui, &palette, "artist_related", "Fans also like", |ui| {
                    for other in &artist.related_artists {
                        views::render_artist_card(app, ui, other, actions);
                    }
                });
            }
        });
    });
}

fn all_songs(artist: &ArtistDetail, browse_id: String) -> PlaylistSummary {
    PlaylistSummary {
        playlist_id: browse_id.trim_start_matches("VL").to_owned(),
        browse_id,
        title: format!("All songs by {}", artist.name),
        subtitle: String::new(),
        track_count: None,
        thumbnail_url: artist.thumbnail_url.clone(),
        artist_refs: vec![ytm_core::ArtistRef { name: artist.name.clone(), browse_id: Some(artist.browse_id.clone()) }],
    }
}

fn render_poster(app: &mut YtMusicApp, ui: &mut Ui, artist: &ArtistDetail, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    let width = ui.available_width() - 8.0;
    let side = if width > 620.0 { 176.0 } else { 120.0 };
    let photo = artist.banner_url.as_deref().and_then(|u| app.art_cache.get_or_request_banner(u, ui.ctx()));
    kit::poster_frame(ui, palette, Margin::same(24), photo, |ui| {
        ui.set_width(width - 48.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let (space, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
            let hovered = response.hovered();
            let hover_t = anim::hover_t_with_duration(ui.ctx(), response.id.with("art_h"), hovered, 0.22);
            let light_t = anim::hover_t_with_duration(ui.ctx(), response.id.with("art_light"), hovered, 0.55);
            media::paint_artist(app, ui, space.center(), side * 0.5, artist.thumbnail_url.as_deref(), &artist.browse_id, palette, hover_t, light_t);
            ui.add_space(28.0);
            views::beside_cover(ui, side, |ui| {
                let room = ui.available_width();
                let size = if room > 900.0 { 50.0 } else if room > 560.0 { 42.0 } else if room > 330.0 { 32.0 } else { 23.0 };
                let galley = kit::layout_title(ui, &artist.name, kit::display(size), room, 2);
                let (at, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
                ui.painter().galley(at.min, galley, theme::TEXT_PRIMARY);
                if let Some(fans) = artist.subscribers.as_deref().filter(|s| !s.is_empty()) {
                    ui.label(RichText::new(views::plain_facts(fans)).size(15.0).color(theme::TEXT_PRIMARY));
                }
                render_bio(app, ui, artist.description.as_deref().unwrap_or_default().trim(), room, palette, actions);
                ui.add_space(9.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled_ui(!artist.top_songs.is_empty(), |ui| {
                        if kit::key(ui, palette, Some(Icon::Play), "Play top songs", Tone::Pop).clicked() {
                            actions.push(views::play_from(&artist.top_songs, 0));
                        }
                        if kit::key(ui, palette, Some(Icon::Shuffle), "Shuffle", Tone::Plain).clicked() {
                            actions.push(UiAction::ShufflePlayTracks(artist.top_songs.clone()));
                        }
                    });
                });
            });
        });
    });
}

fn render_bio(app: &YtMusicApp, ui: &mut Ui, bio: &str, room: f32, palette: &AlbumPalette, actions: &mut Vec<UiAction>) {
    if bio.is_empty() {
        return;
    }
    let font = egui::FontId::proportional(14.0);
    let open = app.artist_page.bio_expanded;
    // Under 80 letters on a line.
    let width = room.min(600.0);
    let short = kit::layout_rows(ui, bio, font.clone(), theme::TEXT_SECONDARY, width, 2);
    let cut = short.elided;
    let galley = if open { ui.painter().layout(bio.to_owned(), font, theme::TEXT_SECONDARY, width) } else { short };
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, theme::TEXT_SECONDARY);
    if cut {
        let (icon, label) = if open { (Icon::ChevronUp, "Read less") } else { (Icon::ChevronDown, "Read more") };
        ui.add_space(3.0);
        if kit::small_key(ui, palette, Some(icon), label, Tone::Plain).clicked() {
            actions.push(UiAction::ToggleArtistBio);
        }
    }
}
