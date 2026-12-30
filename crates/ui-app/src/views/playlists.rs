use egui::{Frame, RichText, ScrollArea, Ui, vec2};

use crate::app::{NavTab, UiAction, YtMusicApp};
use crate::icons::Icon;
use crate::kit::{self, Tone};
use crate::media;
use crate::theme;
use crate::views::{self, HeroArt, place};

/// All playlists, or one of them.
pub fn render(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    if app.playlist_detail.browse_id.is_some() {
        render_detail(app, ui, actions);
    } else {
        render_grid(app, ui, actions);
    }
}

fn render_grid(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    Frame::new().inner_margin(views::PAGE_MARGIN).show(ui, |ui| {
        let signed_in = app.account.is_some();
        views::page_header(app, ui, actions, place::PLAYLISTS, "Playlists", |ui, actions| {
            if signed_in && kit::icon_key(ui, &palette, Icon::Refresh, 34.0, 16.0, false, "Refresh").clicked() {
                actions.push(UiAction::RefreshPlaylists);
            }
        });
        if !signed_in {
            views::render_sign_in_prompt(
                ui,
                &palette,
                place::PLAYLISTS,
                "Your playlists live here",
                "Sign in to see the playlists and albums you made or saved on YouTube Music.",
                actions,
            );
            return;
        }
        if let Some(err) = app.playlists_error.clone() {
            views::render_error_banner(ui, &palette, &format!("Your playlists could not load. {err}"), || actions.push(UiAction::RefreshPlaylists));
            ui.add_space(14.0);
        }
        if app.playlists.is_empty() {
            if app.playlists_loading {
                kit::loading(ui, &palette, "Getting your playlists");
            } else {
                kit::notice(ui, &palette, place::PLAYLISTS, "No playlists yet", "Open a playlist or album you like and press Save. It will show up here and in the menu.");
            }
            return;
        }
        let playlists = app.playlists.clone();
        ScrollArea::vertical().id_salt("playlists_grid_scroll").auto_shrink([false, false]).show(ui, |ui| {
            card_grid(app, ui, &playlists, NavTab::Playlists, actions);
        });
    });
}

/// Covers in rows that use the full width.
pub fn card_grid(app: &mut YtMusicApp, ui: &mut Ui, lists: &[ytm_core::PlaylistSummary], return_to: NavTab, actions: &mut Vec<UiAction>) {
    let room = ui.available_width();
    let cols = (((room + views::CARD_GAP) / (views::CARD_W + views::CARD_GAP)).floor() as usize).max(1);
    let gap = if lists.len() > cols && cols > 1 { ((room - 6.0 - views::CARD_W * cols as f32) / (cols - 1) as f32).min(40.0) } else { views::CARD_GAP };
    for row in lists.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for pl in row {
                views::render_playlist_card(app, ui, pl, return_to, actions);
            }
        });
        ui.add_space(16.0);
    }
}

fn render_detail(app: &mut YtMusicApp, ui: &mut Ui, actions: &mut Vec<UiAction>) {
    let palette = app.palette();
    Frame::new().inner_margin(views::PAGE_MARGIN).show(ui, |ui| {
        let fallback = app.playlist_detail.summary_fallback.clone();
        let return_to = app.playlist_detail.return_to;
        // Taken out for this frame instead of copied: a playlist can hold thousands of songs.
        let detail = app.playlist_detail.detail.take();
        let title = detail.as_ref().map(|d| d.title.clone()).or_else(|| fallback.as_ref().map(|s| s.title.clone())).unwrap_or_else(|| "Playlist".to_owned());
        let subtitle = detail.as_ref().map(|d| d.subtitle.clone()).or_else(|| fallback.as_ref().map(|s| s.subtitle.clone())).unwrap_or_default();
        let thumb = detail.as_ref().and_then(|d| d.thumbnail_url.clone()).or_else(|| fallback.as_ref().and_then(|s| s.thumbnail_url.clone()));
        let seed = app.playlist_detail.browse_id.clone().unwrap_or_else(|| title.clone());
        let description = detail.as_ref().and_then(|d| d.description.clone()).filter(|d| !d.trim().is_empty());
        let tracks = detail.as_ref().map(|d| d.tracks.as_slice()).unwrap_or_default();
        let has_more = detail.as_ref().is_some_and(|d| d.continuation.is_some());
        let artists = fallback.as_ref().map(|s| s.artist_refs.clone()).unwrap_or_default();
        let is_album = media::is_album(&seed, &subtitle);

        let place_name = if is_album { "Album" } else { "Playlist" };
        views::page_header(app, ui, actions, place::PLAYLISTS, place_name, |ui, actions| {
            let back = match return_to {
                Some(NavTab::Artist) => "Back to artist",
                Some(NavTab::Discover) => "Back to browsing",
                Some(NavTab::Search) => "Back to search",
                Some(NavTab::LikedSongs) => "Back to liked songs",
                _ => "All playlists",
            };
            if kit::small_key(ui, &palette, Some(Icon::Back), back, Tone::Plain).clicked() {
                actions.push(UiAction::ClosePlaylistDetail);
            }
        });

        if let Some(err) = app.playlist_detail.error.clone() {
            let summary = fallback.clone();
            views::render_error_banner(ui, &palette, &format!("This playlist could not load. {err}"), || {
                if let Some(summary) = summary {
                    actions.push(UiAction::OpenPlaylist { summary, return_to: return_to.unwrap_or(NavTab::Playlists) });
                }
            });
            ui.add_space(14.0);
        }

        let hero_pal = thumb.as_deref().and_then(|u| app.art_cache.palette(u)).unwrap_or(palette);
        let playlist_id = resolve_playlist_id(fallback.as_ref().map(|s| s.playlist_id.as_str()), tracks.first().and_then(|t| t.playlist_id.as_deref()), &seed);

        ScrollArea::vertical().id_salt(("playlist_detail_scroll", &seed)).auto_shrink([false, false]).show(ui, |ui| {
            let width = ui.available_width() - 8.0;
            views::hero(
                app,
                ui,
                &hero_pal,
                width,
                if is_album { HeroArt::Album { url: thumb.as_deref(), seed: &seed } } else { HeroArt::Mixtape { url: thumb.as_deref(), seed: &seed, playing: false } },
                &title,
                |_, ui, actions| {
                    if !artists.is_empty() {
                        views::clickable_artists_line(ui, &hero_pal, &artists, 15.0, theme::TEXT_PRIMARY, actions);
                    }
                    let mut facts = views::plain_facts(&subtitle);
                    if !tracks.is_empty() && !facts.contains("song") && !facts.contains("track") {
                        let more = if has_more { "+" } else { "" };
                        let count = if tracks.len() == 1 { "1 song".to_owned() } else { format!("{}{more} songs", tracks.len()) };
                        facts = if facts.is_empty() { count } else { format!("{facts}, {count}") };
                    }
                    if !facts.is_empty() {
                        ui.label(RichText::new(facts).size(14.0).color(theme::TEXT_SECONDARY));
                    }
                    if let Some(text) = &description {
                        let room = ui.available_width().min(620.0);
                        let galley = kit::layout_rows(ui, text, egui::FontId::proportional(13.5), theme::TEXT_SECONDARY, room, 2);
                        let (rect, resp) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
                        ui.painter().galley(rect.min, galley, theme::TEXT_SECONDARY);
                        resp.on_hover_text(text);
                    }
                },
                |app, ui, actions| {
                    ui.add_enabled_ui(!tracks.is_empty(), |ui| {
                        if kit::key(ui, &hero_pal, Some(Icon::Play), "Play all", Tone::Pop).clicked() {
                            actions.push(views::play_from(tracks, 0));
                        }
                        if kit::key(ui, &hero_pal, Some(Icon::Shuffle), "Shuffle", Tone::Plain).clicked() {
                            actions.push(UiAction::ShufflePlayTracks(tracks.to_vec()));
                        }
                    });
                    // Liked songs is always saved.
                    if let Some(pid) = playlist_id.filter(|p| p != "LM" && seed != "VLLM") {
                        let saved = app.is_playlist_saved(&seed, &pid);
                        let busy = app.saving_playlists.contains(&pid);
                        let (icon, label) = match (busy, saved) {
                            (true, true) => (Icon::Refresh, "Removing"),
                            (true, false) => (Icon::Refresh, "Saving"),
                            (false, true) => (Icon::Check, "Saved"),
                            (false, false) => (Icon::Plus, "Save"),
                        };
                        let tip = if saved { "Remove from your playlists" } else { "Keep it in your playlists" };
                        let resp = ui.add_enabled_ui(!busy, |ui| kit::key(ui, &hero_pal, Some(icon), label, Tone::Plain).on_hover_text(tip)).inner;
                        if resp.clicked() {
                            actions.push(UiAction::ToggleSavePlaylist { playlist_id: pid, browse_id: seed.clone(), title: title.clone(), save: !saved });
                        }
                    }
                },
                actions,
            );
            ui.add_space(18.0);

            if tracks.is_empty() {
                if app.playlist_detail.loading {
                    kit::loading(ui, &palette, "Getting the songs");
                } else {
                    kit::notice(ui, &palette, (place::PLAYLISTS.0, Icon::MusicNote), "No songs to play", "This one is empty, or its songs are not available in your country.");
                }
                return;
            }
            views::track_list(app, ui, tracks, !is_album, |i| views::play_from(tracks, i), actions);
            if has_more {
                ui.add_space(14.0);
                ui.vertical_centered(|ui| {
                    if app.playlist_detail.loading_more {
                        ui.spinner();
                    } else if kit::key(ui, &palette, Some(Icon::ChevronDown), "Show more", Tone::Plain).clicked() {
                        actions.push(UiAction::LoadMorePlaylistDetail);
                    }
                });
            }
            ui.allocate_space(vec2(1.0, 24.0));
        });
        app.playlist_detail.detail = detail;
    });
}

/// Finds the id YouTube wants for saving. Album pages only know it from their songs.
fn resolve_playlist_id(from_summary: Option<&str>, from_track: Option<&str>, browse_id: &str) -> Option<String> {
    let is_list = |id: &&str| !id.is_empty() && !id.starts_with("MPREb_");
    from_summary
        .filter(is_list)
        .or_else(|| from_track.filter(|id| !id.is_empty()))
        .or_else(|| Some(browse_id.strip_prefix("VL").unwrap_or(browse_id)).filter(is_list))
        .map(str::to_owned)
}
