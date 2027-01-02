use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};
use ytm_core::{
    ExploreFeed, ExploreSection, ExploreSectionKind, HomeFeed, HomeItem, MoodCategory, Track,
    YtmError,
};

use crate::auth;
use crate::browse;
use crate::client::InnerClient;
use crate::player;

pub const MAX_RECENT_EXPLORE_IDS: usize = 200;
pub const MAX_RECENT_GENRES: usize = 6;
const QUICK_PICK_TARGET: usize = 12;
const LOCAL_CHART_CHANCE: f32 = 0.20;
const GLOBAL_CHART_CHANCE: f32 = 0.05;

/// Persisted lightweight deduplication memory stored in `<config_dir>/explore_history.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ExploreHistory {
    pub recent_ids: VecDeque<String>,
    pub recent_genres: VecDeque<String>,
}

impl ExploreHistory {
    pub fn load() -> Self {
        let Ok(dir) = auth::config_dir() else {
            return Self::default();
        };
        Self::load_from_path(&dir.join("explore_history.json"))
    }

    pub fn load_from_path(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut hist: Self = serde_json::from_str(&raw).unwrap_or_default();
        while hist.recent_ids.len() > MAX_RECENT_EXPLORE_IDS {
            hist.recent_ids.pop_front();
        }
        while hist.recent_genres.len() > MAX_RECENT_GENRES {
            hist.recent_genres.pop_front();
        }
        hist
    }

    pub fn save(&self) {
        let Ok(dir) = auth::config_dir() else {
            return;
        };
        if let Err(err) = self.save_to_path(&dir.join("explore_history.json")) {
            debug!(error = %err, "failed saving explore_history.json");
        }
    }

    pub fn save_to_path(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json.as_bytes())?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn seen_set(&self) -> HashSet<String> {
        self.recent_ids.iter().cloned().collect()
    }

    pub fn recent_genres_vec(&self) -> Vec<String> {
        self.recent_genres.iter().cloned().collect()
    }

    pub fn record_roll(&mut self, surfaced_ids: &[String], rolled_genres: &[String]) {
        for id in surfaced_ids {
            if id.is_empty() {
                continue;
            }
            if let Some(pos) = self.recent_ids.iter().position(|x| x == id) {
                self.recent_ids.remove(pos);
            }
            self.recent_ids.push_back(id.clone());
            while self.recent_ids.len() > MAX_RECENT_EXPLORE_IDS {
                self.recent_ids.pop_front();
            }
        }
        for genre in rolled_genres {
            if genre.is_empty() {
                continue;
            }
            if let Some(pos) = self.recent_genres.iter().position(|x| x == genre) {
                self.recent_genres.remove(pos);
            }
            self.recent_genres.push_back(genre.clone());
            while self.recent_genres.len() > MAX_RECENT_GENRES {
                self.recent_genres.pop_front();
            }
        }
    }
}

/// Request context for building a freshly rolled or mood-filtered [`ExploreFeed`].
#[derive(Debug, Clone, Default)]
pub struct ExploreRequest {
    pub selected_mood: Option<MoodCategory>,
    pub cached_moods: Vec<MoodCategory>,
    pub liked_seeds: Vec<Track>,
    pub liked_ids: HashSet<String>,
    pub recently_seen: HashSet<String>,
    pub recent_genres: Vec<String>,
}

/// Optional chart flavor selected probabilistically on a default Explore roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartRoll {
    None,
    Local,
    Global,
}

pub fn pick_chart_roll(sample_unit: f32) -> ChartRoll {
    if sample_unit < GLOBAL_CHART_CHANCE {
        ChartRoll::Global
    } else if sample_unit < GLOBAL_CHART_CHANCE + LOCAL_CHART_CHANCE {
        ChartRoll::Local
    } else {
        ChartRoll::None
    }
}

pub fn item_key(item: &HomeItem) -> &str {
    match item {
        HomeItem::Track(t) => &t.video_id,
        HomeItem::Playlist(p) => &p.browse_id,
        HomeItem::Artist(a) => &a.browse_id,
    }
}

pub fn is_chart_or_trending_title(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    lower.contains("trending")
        || lower.contains("chart")
        || lower.contains("top songs")
        || lower.contains("top artists")
        || lower.contains("top music video")
        || lower.contains("top 100")
        || lower.contains("global")
}

fn is_podcast_title(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    lower.contains("podcast") || lower.contains("episode")
}

fn is_new_releases_title(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    lower.contains("new album")
        || lower.contains("new release")
        || lower.contains("new music")
        || lower.contains("single")
}

/// Shuffles `items` with unseen entries placed ahead of recently seen entries.
pub fn prioritize_unseen<T, F, R>(
    items: Vec<T>,
    key_fn: F,
    seen: &HashSet<String>,
    rng: &mut R,
) -> Vec<T>
where
    F: Fn(&T) -> &str,
    R: Rng + ?Sized,
{
    let mut unseen = Vec::new();
    let mut old = Vec::new();
    let mut dedup = HashSet::new();
    for item in items {
        let key = key_fn(&item).to_owned();
        if key.is_empty() || !dedup.insert(key.clone()) {
            continue;
        }
        if seen.contains(&key) {
            old.push(item);
        } else {
            unseen.push(item);
        }
    }
    unseen.shuffle(rng);
    old.shuffle(rng);
    unseen.extend(old);
    unseen
}

/// Selects up to `count` distinct mood/genre categories (2 genres + 1 mood when available),
/// strongly preferring entries absent from `recent_genres`.
pub fn select_fresh_categories<R: Rng + ?Sized>(
    moods: &[MoodCategory],
    recent_genres: &[String],
    count: usize,
    rng: &mut R,
) -> Vec<MoodCategory> {
    if moods.is_empty() || count == 0 {
        return Vec::new();
    }
    let recent: HashSet<&str> = recent_genres.iter().map(String::as_str).collect();
    let mut genres: Vec<MoodCategory> = moods
        .iter()
        .filter(|m| m.is_genre && !is_podcast_title(&m.title))
        .cloned()
        .collect();
    let mut moments: Vec<MoodCategory> = moods
        .iter()
        .filter(|m| !m.is_genre && !is_podcast_title(&m.title))
        .cloned()
        .collect();

    let sort_fresh = |list: &mut Vec<MoodCategory>, rng: &mut R| {
        let mut fresh: Vec<MoodCategory> = Vec::new();
        let mut stale: Vec<MoodCategory> = Vec::new();
        for m in list.drain(..) {
            if recent.contains(m.title.as_str()) {
                stale.push(m);
            } else {
                fresh.push(m);
            }
        }
        fresh.shuffle(rng);
        stale.shuffle(rng);
        list.extend(fresh);
        list.extend(stale);
    };

    sort_fresh(&mut genres, rng);
    sort_fresh(&mut moments, rng);

    let mut chosen = Vec::with_capacity(count);
    let mut used = HashSet::new();

    // Target 2 genres + 1 mood when count == 3.
    let target_genres = if count >= 3 { 2 } else { count };
    for g in genres.iter().take(target_genres) {
        if used.insert(g.title.clone()) {
            chosen.push(g.clone());
        }
    }
    for m in moments.iter() {
        if chosen.len() >= count {
            break;
        }
        if used.insert(m.title.clone()) {
            chosen.push(m.clone());
        }
    }
    for g in genres.iter() {
        if chosen.len() >= count {
            break;
        }
        if used.insert(g.title.clone()) {
            chosen.push(g.clone());
        }
    }
    chosen
}

/// Blends ~70% exploratory genre/new-release tracks with ~30% fresh taste-adjacent radio tracks
/// (excluding already-liked songs from the radio slice), avoiding consecutive duplicate artists.
pub fn blend_quick_picks<R: Rng + ?Sized>(
    genre_tracks: Vec<Track>,
    radio_tracks: Vec<Track>,
    liked_ids: &HashSet<String>,
    seen: &HashSet<String>,
    target_count: usize,
    rng: &mut R,
) -> Vec<Track> {
    if target_count == 0 {
        return Vec::new();
    }

    let filtered_radio: Vec<Track> = radio_tracks
        .into_iter()
        .filter(|t| !liked_ids.contains(&t.video_id))
        .collect();
    let radio_pool = prioritize_unseen(filtered_radio, |t| &t.video_id, seen, rng);
    let genre_pool = prioritize_unseen(genre_tracks, |t| &t.video_id, seen, rng);

    let radio_quota = if radio_pool.is_empty() {
        0
    } else {
        ((target_count * 3) + 5) / 10
    };
    let genre_quota = target_count.saturating_sub(radio_quota);

    let mut picked: Vec<Track> = Vec::with_capacity(target_count);
    let mut used_ids: HashSet<String> = HashSet::new();

    for t in genre_pool.iter() {
        if picked.len() >= genre_quota {
            break;
        }
        if used_ids.insert(t.video_id.clone()) {
            picked.push(t.clone());
        }
    }
    let mut radio_added = 0usize;
    for t in radio_pool.iter() {
        if radio_added >= radio_quota || picked.len() >= target_count {
            break;
        }
        if used_ids.insert(t.video_id.clone()) {
            picked.push(t.clone());
            radio_added += 1;
        }
    }
    // Top up if either pool came up short.
    for t in genre_pool.iter().chain(radio_pool.iter()) {
        if picked.len() >= target_count {
            break;
        }
        if used_ids.insert(t.video_id.clone()) {
            picked.push(t.clone());
        }
    }

    picked.shuffle(rng);
    // Gentle pass so adjacent picks don't share the exact same primary artist when avoidable.
    for i in 1..picked.len() {
        let prev_artist = picked[i - 1].artists.first().map(String::as_str);
        let cur_artist = picked[i].artists.first().map(String::as_str);
        if prev_artist.is_some() && prev_artist == cur_artist {
            if let Some(swap_idx) = (i + 1..picked.len())
                .find(|&j| picked[j].artists.first().map(String::as_str) != prev_artist)
            {
                picked.swap(i, swap_idx);
            }
        }
    }

    picked
}

fn collect_playlist_browse_ids(feed: &HomeFeed) -> Vec<String> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    for sec in &feed.sections {
        if is_podcast_title(&sec.title) {
            continue;
        }
        for item in &sec.items {
            if let HomeItem::Playlist(pl) = item {
                if !pl.browse_id.is_empty() && seen.insert(pl.browse_id.clone()) {
                    ids.push(pl.browse_id.clone());
                }
            }
        }
    }
    ids
}

fn collect_tracks(feed: &HomeFeed) -> Vec<Track> {
    let mut out = Vec::new();
    for sec in &feed.sections {
        if is_podcast_title(&sec.title) {
            continue;
        }
        for item in &sec.items {
            if let HomeItem::Track(t) = item {
                out.push(t.clone());
            }
        }
    }
    out
}

async fn sample_playlist_tracks(client: &Arc<InnerClient>, browse_ids: Vec<String>) -> Vec<Track> {
    let mut handles = Vec::new();
    for bid in browse_ids.into_iter().take(3) {
        let c = Arc::clone(client);
        handles.push(tokio::spawn(async move {
            browse::get_playlist(&c, &bid, None).await
        }));
    }
    let mut tracks = Vec::new();
    for h in handles {
        if let Ok(Ok(detail)) = h.await {
            tracks.extend(detail.tracks);
        }
    }
    tracks
}

/// Builds a freshly rolled, varied [`ExploreFeed`] (or a dedicated category view when
/// `req.selected_mood` is set).
pub async fn build_explore_feed(
    client: &Arc<InnerClient>,
    req: ExploreRequest,
) -> Result<ExploreFeed, YtmError> {
    // 1. Ensure moods & genres chip catalog is available (cached across rolls).
    let moods = if !req.cached_moods.is_empty() {
        req.cached_moods.clone()
    } else {
        match browse::get_moods_and_genres(client).await {
            Ok(list) => list,
            Err(err) => {
                warn!(error = %err, "failed loading moods & genres; continuing without chips");
                Vec::new()
            }
        }
    };

    // 2. Filtered single mood/genre view.
    if let Some(cat) = req.selected_mood {
        let cat_feed = browse::get_mood_category(client, &cat.browse_id, &cat.params).await?;
        let pl_ids = {
            let mut rng = rand::rng();
            let mut ids = prioritize_unseen(
                collect_playlist_browse_ids(&cat_feed),
                String::as_str,
                &req.recently_seen,
                &mut rng,
            );
            ids.truncate(2);
            ids
        };
        let direct_tracks = collect_tracks(&cat_feed);
        let sampled_tracks = sample_playlist_tracks(client, pl_ids).await;

        let mut all_tracks = direct_tracks;
        all_tracks.extend(sampled_tracks);
        let mut rng = rand::rng();
        let picks = blend_quick_picks(
            all_tracks,
            Vec::new(),
            &req.liked_ids,
            &req.recently_seen,
            QUICK_PICK_TARGET,
            &mut rng,
        );

        let mut sections = Vec::new();
        let mut surfaced_ids = Vec::new();

        if !picks.is_empty() {
            for t in &picks {
                surfaced_ids.push(t.video_id.clone());
            }
            sections.push(ExploreSection {
                title: format!("{}: fresh tracks", cat.title),
                subtitle: Some("Shuffled directly from curated playlists".to_owned()),
                kind: ExploreSectionKind::TrackGrid,
                items: picks.into_iter().map(HomeItem::Track).collect(),
            });
        }

        let mut spotlight = None;
        for sec in cat_feed.sections.into_iter().take(6) {
            if is_podcast_title(&sec.title) || sec.items.is_empty() {
                continue;
            }
            let items = prioritize_unseen(sec.items, item_key, &req.recently_seen, &mut rng);
            if spotlight.is_none() {
                spotlight = items.first().cloned();
            }
            for it in items.iter().take(12) {
                surfaced_ids.push(item_key(it).to_owned());
            }
            sections.push(ExploreSection {
                title: sec.title,
                subtitle: None,
                kind: ExploreSectionKind::Shelf,
                items,
            });
        }

        return Ok(ExploreFeed {
            spotlight,
            spotlight_label: Some(format!("Featured in {}", cat.title)),
            active_mood: Some(cat.title),
            moods,
            sections,
            rolled_genres: Vec::new(),
            surfaced_ids,
        });
    }

    // 3. Default randomized "Fresh Mix" roll.
    let (rolled_cats, chart_roll, radio_seeds) = {
        let mut rng = rand::rng();
        let cats = select_fresh_categories(&moods, &req.recent_genres, 3, &mut rng);
        let chart = pick_chart_roll(rng.random::<f32>());
        let mut seeds = req.liked_seeds.clone();
        seeds.shuffle(&mut rng);
        seeds.truncate(2);
        (cats, chart, seeds)
    };

    // Fetch base FEmusic_explore + rolled mood categories + optional radio seeds + optional global chart in parallel.
    let explore_fut = browse::get_explore(client);
    let mut cat_handles = Vec::new();
    for cat in &rolled_cats {
        let c = Arc::clone(client);
        let bid = cat.browse_id.clone();
        let params = cat.params.clone();
        let title = cat.title.clone();
        cat_handles.push(tokio::spawn(async move {
            let res = browse::get_mood_category(&c, &bid, &params).await;
            (title, res)
        }));
    }

    let mut radio_handles = Vec::new();
    for seed in radio_seeds {
        let c = Arc::clone(client);
        radio_handles.push(tokio::spawn(async move {
            player::get_next_queue(&c, &seed.video_id, None).await
        }));
    }

    let global_chart_handle = if chart_roll == ChartRoll::Global {
        let c = Arc::clone(client);
        Some(tokio::spawn(async move {
            browse::get_charts(&c, Some("ZZ")).await
        }))
    } else {
        None
    };

    let base_explore = explore_fut.await;
    let mut cat_feeds: Vec<(String, HomeFeed)> = Vec::new();
    for h in cat_handles {
        if let Ok((title, Ok(feed))) = h.await {
            if !feed.sections.is_empty() {
                cat_feeds.push((title, feed));
            }
        }
    }

    let mut radio_tracks = Vec::new();
    for h in radio_handles {
        if let Ok(Ok(nq)) = h.await {
            radio_tracks.extend(nq.tracks);
        }
    }

    let global_chart_feed = match global_chart_handle {
        Some(h) => h.await.ok().and_then(Result::ok),
        None => None,
    };

    let base_feed = match base_explore {
        Ok(f) => f,
        Err(err) if !cat_feeds.is_empty() => {
            warn!(error = %err, "base FEmusic_explore failed; assembling from rolled categories");
            HomeFeed::default()
        }
        Err(err) => return Err(err),
    };

    // Separate new releases & local trending from base_feed.
    let mut new_release_items: Vec<HomeItem> = Vec::new();
    let mut new_release_tracks: Vec<Track> = Vec::new();
    let mut local_chart_items: Vec<HomeItem> = Vec::new();
    for sec in &base_feed.sections {
        if is_podcast_title(&sec.title) {
            continue;
        }
        if is_chart_or_trending_title(&sec.title) {
            if chart_roll == ChartRoll::Local && local_chart_items.is_empty() {
                local_chart_items.extend(sec.items.clone());
            }
            continue;
        }
        if is_new_releases_title(&sec.title) {
            for item in &sec.items {
                match item {
                    HomeItem::Track(t) => new_release_tracks.push(t.clone()),
                    HomeItem::Playlist(_) => new_release_items.push(item.clone()),
                    HomeItem::Artist(_) => {}
                }
            }
        }
    }

    // Pick 1 playlist from up to 2 rolled genres + 1 fresh release album to harvest playable songs.
    let sample_playlist_ids = {
        let mut rng = rand::rng();
        let mut ids = Vec::new();
        for (_, feed) in cat_feeds.iter().take(2) {
            let candidates = prioritize_unseen(
                collect_playlist_browse_ids(feed),
                String::as_str,
                &req.recently_seen,
                &mut rng,
            );
            if let Some(first) = candidates.into_iter().next() {
                ids.push(first);
            }
        }
        let fresh_albums: Vec<String> = new_release_items
            .iter()
            .filter_map(|it| match it {
                HomeItem::Playlist(p) => Some(p.browse_id.clone()),
                HomeItem::Track(_) | HomeItem::Artist(_) => None,
            })
            .collect();
        let fresh_albums = prioritize_unseen(fresh_albums, String::as_str, &req.recently_seen, &mut rng);
        if let Some(album_id) = fresh_albums.into_iter().next() {
            ids.push(album_id);
        }
        ids
    };

    let sampled_tracks = sample_playlist_tracks(client, sample_playlist_ids).await;

    let mut rng = rand::rng();
    let mut genre_tracks = sampled_tracks;
    for (_, feed) in &cat_feeds {
        genre_tracks.extend(collect_tracks(feed));
    }
    genre_tracks.extend(new_release_tracks.into_iter().take(8));

    let quick_picks = blend_quick_picks(
        genre_tracks,
        radio_tracks,
        &req.liked_ids,
        &req.recently_seen,
        QUICK_PICK_TARGET,
        &mut rng,
    );

    let mut sections = Vec::new();
    let mut surfaced_ids = Vec::new();
    let mut spotlight: Option<HomeItem> = None;
    let mut spotlight_label: Option<String> = None;

    // 4a. Quick-pick 2-column song grid
    if !quick_picks.is_empty() {
        for t in &quick_picks {
            surfaced_ids.push(t.video_id.clone());
        }
        let has_taste = !req.liked_seeds.is_empty();
        sections.push(ExploreSection {
            title: "Fresh Picks for Right Now".to_owned(),
            subtitle: Some(if has_taste {
                "Mostly new genres & releases, with a touch of your taste".to_owned()
            } else {
                "Sampled across today's rotating genres & fresh releases".to_owned()
            }),
            kind: ExploreSectionKind::TrackGrid,
            items: quick_picks.into_iter().map(HomeItem::Track).collect(),
        });
    }

    // 4b. Curated shelves from each rolled genre/mood (1–2 random non-empty shelves each).
    for (idx, (cat_title, feed)) in cat_feeds.into_iter().enumerate() {
        let mut eligible: Vec<_> = feed
            .sections
            .into_iter()
            .filter(|s| !is_podcast_title(&s.title) && !s.items.is_empty())
            .collect();
        eligible.shuffle(&mut rng);
        for sec in eligible.into_iter().take(1) {
            let items = prioritize_unseen(sec.items, item_key, &req.recently_seen, &mut rng);
            if idx == 0 && spotlight.is_none() {
                if let Some(first) = items.first().cloned() {
                    surfaced_ids.push(item_key(&first).to_owned());
                    spotlight = Some(first);
                    spotlight_label = Some(format!("Featured in {cat_title}"));
                }
            }
            for it in items.iter().take(10) {
                surfaced_ids.push(item_key(it).to_owned());
            }
            let title = if sec.title.eq_ignore_ascii_case(&cat_title) {
                cat_title.clone()
            } else {
                format!("{cat_title}: {}", sec.title)
            };
            sections.push(ExploreSection {
                title,
                subtitle: None,
                kind: ExploreSectionKind::Shelf,
                items,
            });
        }
    }

    // 4c. Fresh New Releases shelf
    if !new_release_items.is_empty() {
        let items = prioritize_unseen(new_release_items, item_key, &req.recently_seen, &mut rng);
        if spotlight.is_none() {
            if let Some(first) = items.first().cloned() {
                surfaced_ids.push(item_key(&first).to_owned());
                spotlight = Some(first);
                spotlight_label = Some("Fresh Release".to_owned());
            }
        }
        for it in items.iter().take(10) {
            surfaced_ids.push(item_key(it).to_owned());
        }
        sections.push(ExploreSection {
            title: "New Albums & Singles".to_owned(),
            subtitle: Some("Fresh releases shuffled for your region".to_owned()),
            kind: ExploreSectionKind::Shelf,
            items,
        });
    }

    // 4d. Rare local (~20%) or extremely rare global (~5%) chart shelf placed at the bottom.
    match chart_roll {
        ChartRoll::Local if !local_chart_items.is_empty() => {
            let items =
                prioritize_unseen(local_chart_items, item_key, &req.recently_seen, &mut rng);
            for it in items.iter().take(8) {
                surfaced_ids.push(item_key(it).to_owned());
            }
            sections.push(ExploreSection {
                title: "Trending in Your Region".to_owned(),
                subtitle: Some("Occasional local pulse".to_owned()),
                kind: ExploreSectionKind::Shelf,
                items: items.into_iter().take(12).collect(),
            });
        }
        ChartRoll::Global => {
            if let Some(gf) = global_chart_feed {
                let raw_items: Vec<HomeItem> = gf
                    .sections
                    .into_iter()
                    .flat_map(|s| s.items)
                    .collect();
                if !raw_items.is_empty() {
                    let items =
                        prioritize_unseen(raw_items, item_key, &req.recently_seen, &mut rng);
                    for it in items.iter().take(8) {
                        surfaced_ids.push(item_key(it).to_owned());
                    }
                    sections.push(ExploreSection {
                        title: "Global Spotlight".to_owned(),
                        subtitle: Some("Rare worldwide chart pick".to_owned()),
                        kind: ExploreSectionKind::Shelf,
                        items: items.into_iter().take(10).collect(),
                    });
                }
            }
        }
        _ => {}
    }

    let rolled_genres: Vec<String> = rolled_cats.into_iter().map(|c| c.title).collect();

    Ok(ExploreFeed {
        spotlight,
        spotlight_label,
        active_mood: None,
        moods,
        sections,
        rolled_genres,
        surfaced_ids,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::SmallRng;
    use rand::SeedableRng;

    fn mk_track(id: &str, artist: &str) -> Track {
        Track {
            video_id: id.to_owned(),
            title: format!("Track {id}"),
            artists: vec![artist.to_owned()],
            ..Track::default()
        }
    }

    fn mk_cat(title: &str, is_genre: bool) -> MoodCategory {
        MoodCategory {
            title: title.to_owned(),
            browse_id: "FEmusic_moods_and_genres_category".to_owned(),
            params: format!("p_{title}"),
            is_genre,
            accent_argb: None,
        }
    }

    #[test]
    fn chart_roll_probabilities_match_thresholds() {
        assert_eq!(pick_chart_roll(0.0), ChartRoll::Global);
        assert_eq!(pick_chart_roll(0.049), ChartRoll::Global);
        assert_eq!(pick_chart_roll(0.05), ChartRoll::Local);
        assert_eq!(pick_chart_roll(0.249), ChartRoll::Local);
        assert_eq!(pick_chart_roll(0.25), ChartRoll::None);
        assert_eq!(pick_chart_roll(0.99), ChartRoll::None);
    }

    #[test]
    fn blend_respects_ratio_and_excludes_liked_radio_tracks() {
        let mut rng = SmallRng::seed_from_u64(42);
        let genre: Vec<Track> = (0..15).map(|i| mk_track(&format!("g{i}"), &format!("GA{i}"))).collect();
        let radio: Vec<Track> = (0..10).map(|i| mk_track(&format!("r{i}"), &format!("RA{i}"))).collect();
        let mut liked = HashSet::new();
        liked.insert("r0".to_owned());
        liked.insert("r1".to_owned());
        let seen = HashSet::new();

        let blended = blend_quick_picks(genre, radio, &liked, &seen, 10, &mut rng);
        assert_eq!(blended.len(), 10);
        assert!(blended.iter().all(|t| t.video_id != "r0" && t.video_id != "r1"));
        let radio_count = blended.iter().filter(|t| t.video_id.starts_with('r')).count();
        assert_eq!(radio_count, 3, "expected ~30% (3/10) radio tracks");
    }

    #[test]
    fn prioritize_unseen_places_fresh_first() {
        let mut rng = SmallRng::seed_from_u64(7);
        let items = vec!["a", "b", "c", "d"];
        let seen: HashSet<String> = ["a".to_owned(), "c".to_owned()].into_iter().collect();
        let ordered = prioritize_unseen(items, |s| s, &seen, &mut rng);
        assert_eq!(ordered.len(), 4);
        assert!(!seen.contains(ordered[0]) && !seen.contains(ordered[1]));
        assert!(seen.contains(ordered[2]) && seen.contains(ordered[3]));
    }

    #[test]
    fn select_fresh_categories_avoids_recent_and_mixes_genres_and_mood() {
        let mut rng = SmallRng::seed_from_u64(99);
        let moods = vec![
            mk_cat("Jazz", true),
            mk_cat("Rock", true),
            mk_cat("Indie", true),
            mk_cat("Chill", false),
            mk_cat("Focus", false),
        ];
        let recent = vec!["Jazz".to_owned(), "Chill".to_owned()];
        let picked = select_fresh_categories(&moods, &recent, 3, &mut rng);
        assert_eq!(picked.len(), 3);
        let titles: HashSet<&str> = picked.iter().map(|c| c.title.as_str()).collect();
        assert!(titles.contains("Rock"));
        assert!(titles.contains("Indie"));
        assert!(titles.contains("Focus"));
    }

    #[test]
    fn explore_history_caps_and_dedups() {
        let mut hist = ExploreHistory::default();
        let ids: Vec<String> = (0..250).map(|i| format!("v{i}")).collect();
        hist.record_roll(&ids, &[]);
        assert_eq!(hist.recent_ids.len(), MAX_RECENT_EXPLORE_IDS);
        assert!(!hist.seen_set().contains("v0"));
        assert!(hist.seen_set().contains("v249"));

        let genres: Vec<String> = (0..10).map(|i| format!("G{i}")).collect();
        hist.record_roll(&[], &genres);
        assert_eq!(hist.recent_genres.len(), MAX_RECENT_GENRES);
    }

    #[test]
    fn parses_moods_and_genres_fixture_and_optional_gl() {
        let payload = serde_json::json!({
            "contents": {
                "singleColumnBrowseResultsRenderer": {
                    "tabs": [{
                        "tabRenderer": {
                            "content": {
                                "sectionListRenderer": {
                                    "contents": [
                                        {
                                            "gridRenderer": {
                                                "header": { "gridHeaderRenderer": { "title": { "runs": [{ "text": "Moods & moments" }] } } },
                                                "items": [{
                                                    "musicNavigationButtonRenderer": {
                                                        "buttonText": { "runs": [{ "text": "Chill" }] },
                                                        "solid": { "leftStripeColor": 4288988671u64 },
                                                        "clickCommand": { "browseEndpoint": { "browseId": "FEmusic_moods_and_genres_category", "params": "p_chill" } }
                                                    }
                                                }]
                                            }
                                        },
                                        {
                                            "gridRenderer": {
                                                "header": { "gridHeaderRenderer": { "title": { "runs": [{ "text": "Genres" }] } } },
                                                "items": [{
                                                    "musicNavigationButtonRenderer": {
                                                        "buttonText": { "runs": [{ "text": "Jazz" }] },
                                                        "solid": { "leftStripeColor": 4278232339u64 },
                                                        "clickCommand": { "browseEndpoint": { "browseId": "FEmusic_moods_and_genres_category", "params": "p_jazz" } }
                                                    }
                                                }]
                                            }
                                        }
                                    ]
                                }
                            }
                        }
                    }]
                }
            }
        });
        let cats = browse::parse_moods_and_genres_response(&payload);
        assert_eq!(cats.len(), 2);
        assert_eq!(cats[0].title, "Chill");
        assert!(!cats[0].is_genre);
        assert_eq!(cats[1].title, "Jazz");
        assert!(cats[1].is_genre);
        assert_eq!(cats[1].accent_argb, Some(4278232339));

        // Optional gl omits "gl" field when None
        let profile = crate::client::PlayerClientProfile::visionos();
        let no_gl = profile.build_context_client("en", None, None);
        assert!(no_gl.get("gl").is_none());
        let with_gl = profile.build_context_client("en", Some("PL"), None);
        assert_eq!(with_gl.get("gl").and_then(|v| v.as_str()), Some("PL"));
        assert_eq!(crate::client::ClientsConfig::default().gl, None);
    }
}
