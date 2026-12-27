//! Async, disk-cached music genre lookup using free public APIs:
//! 1. Local disk cache (`<config_dir>/genre_cache.json`) — instant, 0 network.
//! 2. iTunes Search API (no API key, ~150ms, clean `primaryGenreName`).
//! 3. MusicBrainz API backup (no API key, polite 1 req/s rate limit, rich community tags).

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio::runtime::Handle;
use tokio::sync::mpsc;

use super::classifier::ProgressGenre;

const MAX_CACHED_TRACKS: usize = 2000;
const MAX_CACHED_ARTISTS: usize = 1000;
const MB_MIN_INTERVAL: Duration = Duration::from_millis(1100);
const MB_USER_AGENT: &str =
    "Resona/1.1.3 (https://github.com/Grinnazar/Resona-native-YT_Music-App)";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedGenre {
    pub genre: ProgressGenre,
    pub raw_label: String,
    pub source: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct GenreDiskCache {
    #[serde(default)]
    tracks: HashMap<String, CachedGenre>,
    #[serde(default)]
    artists: HashMap<String, CachedGenre>,
}

#[derive(Debug, Clone)]
pub struct GenreLookupResult {
    pub video_id: String,
    pub artist_key: Option<String>,
    pub resolved: Option<CachedGenre>,
}

pub struct GenreLookupService {
    rt_handle: Handle,
    http: reqwest::Client,
    mb_last_req: Arc<Mutex<Option<Instant>>>,
    cache: GenreDiskCache,
    in_flight: HashSet<String>,
    failed_session: HashSet<String>,
    tx: mpsc::UnboundedSender<GenreLookupResult>,
    rx: mpsc::UnboundedReceiver<GenreLookupResult>,
}

impl GenreLookupService {
    pub fn new(rt_handle: Handle) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .user_agent(MB_USER_AGENT)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let (tx, rx) = mpsc::unbounded_channel();
        let cache = load_disk_cache();
        Self {
            rt_handle,
            http,
            mb_last_req: Arc::new(Mutex::new(None)),
            cache,
            in_flight: HashSet::new(),
            failed_session: HashSet::new(),
            tx,
            rx,
        }
    }

    /// Synchronous cache lookup by `video_id`, falling back to primary artist name.
    pub fn cached_lookup(&self, video_id: &str, primary_artist: Option<&str>) -> Option<&CachedGenre> {
        if let Some(hit) = self.cache.tracks.get(video_id) {
            return Some(hit);
        }
        if let Some(artist) = primary_artist {
            let key = normalize_artist_key(artist);
            if !key.is_empty() {
                if let Some(hit) = self.cache.artists.get(&key) {
                    return Some(hit);
                }
            }
        }
        None
    }

    /// Queues a non-blocking background lookup (iTunes -> MusicBrainz) if not cached or in-flight.
    pub fn request_lookup(&mut self, video_id: &str, title: &str, primary_artist: Option<&str>) {
        if video_id.is_empty()
            || self.cache.tracks.contains_key(video_id)
            || self.failed_session.contains(video_id)
            || !self.in_flight.insert(video_id.to_owned())
        {
            return;
        }

        let artist_raw = primary_artist.unwrap_or("").trim().to_owned();
        let artist_key = {
            let k = normalize_artist_key(&artist_raw);
            if k.is_empty() { None } else { Some(k) }
        };
        let vid = video_id.to_owned();
        let title_owned = title.to_owned();
        let http = self.http.clone();
        let mb_last_req = Arc::clone(&self.mb_last_req);
        let tx = self.tx.clone();

        self.rt_handle.spawn(async move {
            let resolved =
                lookup_remote_genre(&http, &mb_last_req, &title_owned, &artist_raw).await;
            let _ = tx.send(GenreLookupResult {
                video_id: vid,
                artist_key,
                resolved,
            });
        });
    }

    /// Drains any completed background lookups, persists new hits to disk, and returns them.
    pub fn poll(&mut self) -> Vec<GenreLookupResult> {
        let mut results = Vec::new();
        let mut dirty = false;

        while let Ok(res) = self.rx.try_recv() {
            self.in_flight.remove(&res.video_id);
            if let Some(ref hit) = res.resolved {
                if self.cache.tracks.len() >= MAX_CACHED_TRACKS {
                    self.cache.tracks.clear();
                }
                self.cache.tracks.insert(res.video_id.clone(), hit.clone());
                if let Some(ref artist_key) = res.artist_key {
                    if self.cache.artists.len() >= MAX_CACHED_ARTISTS {
                        self.cache.artists.clear();
                    }
                    self.cache
                        .artists
                        .entry(artist_key.clone())
                        .or_insert_with(|| hit.clone());
                }
                dirty = true;
            } else {
                self.failed_session.insert(res.video_id.clone());
            }
            results.push(res);
        }

        if dirty {
            let snapshot = self.cache.clone();
            self.rt_handle.spawn_blocking(move || {
                save_disk_cache(&snapshot);
            });
        }

        results
    }
}

fn cache_file_path() -> Option<PathBuf> {
    ytm_api::auth::config_dir()
        .ok()
        .map(|d| d.join("genre_cache.json"))
}

fn load_disk_cache() -> GenreDiskCache {
    let Some(path) = cache_file_path() else {
        return GenreDiskCache::default();
    };
    let Ok(text) = fs::read_to_string(&path) else {
        return GenreDiskCache::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

fn save_disk_cache(cache: &GenreDiskCache) {
    let Some(path) = cache_file_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(cache) {
        let _ = fs::write(&path, json);
    }
}

pub fn normalize_artist_key(artist: &str) -> String {
    let trimmed = artist.trim();
    let stripped = trimmed
        .strip_suffix(" - Topic")
        .or_else(|| trimmed.strip_suffix(" - topic"))
        .unwrap_or(trimmed);
    stripped.to_lowercase().trim().to_owned()
}

/// Strips noisy YouTube suffixes like `(Official Video)`, `[HD]`, `(Lyrics)` before searching.
pub fn clean_track_title(title: &str) -> String {
    let mut out = title.trim().to_owned();
    for (open, close) in [('(', ')'), ('[', ']')] {
        while let Some(start) = out.rfind(open) {
            let Some(end_rel) = out[start..].find(close) else {
                break;
            };
            let end = start + end_rel;
            let inside = out[start + 1..end].to_lowercase();
            let noisy = inside.contains("official")
                || inside.contains("video")
                || inside.contains("audio")
                || inside.contains("lyric")
                || inside.contains("remaster")
                || inside.contains("visualizer")
                || inside.contains("hd")
                || inside.contains("4k")
                || inside.contains("mv")
                || inside.contains("topic");
            if noisy {
                out.replace_range(start..=end, "");
                out = out.trim().to_owned();
            } else {
                break;
            }
        }
    }
    out
}

async fn lookup_remote_genre(
    http: &reqwest::Client,
    mb_last_req: &Arc<Mutex<Option<Instant>>>,
    title: &str,
    artist: &str,
) -> Option<CachedGenre> {
    let clean_title = clean_track_title(title);
    let clean_artist = artist
        .trim()
        .strip_suffix(" - Topic")
        .unwrap_or(artist.trim());

    // 1. iTunes Search API (fast, free, no API key)
    if let Some(hit) = query_itunes(http, &clean_title, clean_artist).await {
        return Some(hit);
    }

    // 2. MusicBrainz API backup (free, no API key, 1 req/s rate limit)
    if let Some(hit) = query_musicbrainz(http, mb_last_req, &clean_title, clean_artist).await {
        return Some(hit);
    }

    None
}

#[derive(Debug, Deserialize)]
struct ItunesResponse {
    #[serde(default)]
    results: Vec<ItunesTrack>,
}

#[derive(Debug, Deserialize)]
struct ItunesTrack {
    #[serde(rename = "artistName", default)]
    artist_name: String,
    #[serde(rename = "primaryGenreName", default)]
    primary_genre_name: String,
}

async fn query_itunes(
    http: &reqwest::Client,
    clean_title: &str,
    clean_artist: &str,
) -> Option<CachedGenre> {
    let term = if clean_artist.is_empty() {
        clean_title.to_owned()
    } else {
        format!("{clean_artist} {clean_title}")
    };
    if term.trim().is_empty() {
        return None;
    }

    let resp = http
        .get("https://itunes.apple.com/search")
        .query(&[
            ("term", term.as_str()),
            ("entity", "song"),
            ("limit", "3"),
        ])
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let parsed: ItunesResponse = resp.json().await.ok()?;
    if parsed.results.is_empty() {
        return None;
    }

    let artist_l = clean_artist.to_lowercase();
    let best = parsed
        .results
        .iter()
        .find(|r| {
            !artist_l.is_empty()
                && (r.artist_name.to_lowercase().contains(&artist_l)
                    || artist_l.contains(&r.artist_name.to_lowercase()))
        })
        .unwrap_or(&parsed.results[0]);

    let raw = best.primary_genre_name.trim();
    let genre = map_external_genre_tags(&[raw])?;
    Some(CachedGenre {
        genre,
        raw_label: raw.to_owned(),
        source: "itunes".to_owned(),
    })
}

#[derive(Debug, Deserialize)]
struct MbArtistSearchResp {
    #[serde(default)]
    artists: Vec<MbArtist>,
}

#[derive(Debug, Deserialize)]
struct MbArtist {
    #[serde(default)]
    tags: Vec<MbTag>,
}

#[derive(Debug, Deserialize)]
struct MbRecordingSearchResp {
    #[serde(default)]
    recordings: Vec<MbRecording>,
}

#[derive(Debug, Deserialize)]
struct MbRecording {
    #[serde(default)]
    tags: Vec<MbTag>,
}

#[derive(Debug, Deserialize)]
struct MbTag {
    name: String,
    #[serde(default)]
    count: i32,
}

async fn wait_mb_rate_limit(mb_last_req: &Arc<Mutex<Option<Instant>>>) {
    let wait = {
        let mut guard = mb_last_req.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        let delay = guard
            .and_then(|last| MB_MIN_INTERVAL.checked_sub(now.saturating_duration_since(last)))
            .unwrap_or(Duration::ZERO);
        *guard = Some(now + delay);
        delay
    };
    if !wait.is_zero() {
        tokio::time::sleep(wait).await;
    }
}

async fn query_musicbrainz(
    http: &reqwest::Client,
    mb_last_req: &Arc<Mutex<Option<Instant>>>,
    clean_title: &str,
    clean_artist: &str,
) -> Option<CachedGenre> {
    // Prefer artist tags first when artist is known (much better tag coverage on MusicBrainz).
    if !clean_artist.is_empty() {
        wait_mb_rate_limit(mb_last_req).await;
        let q = format!("artist:\"{}\"", clean_artist.replace('"', ""));
        if let Ok(resp) = http
            .get("https://musicbrainz.org/ws/2/artist/")
            .query(&[("query", q.as_str()), ("fmt", "json"), ("limit", "1")])
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(parsed) = resp.json::<MbArtistSearchResp>().await {
                    if let Some(artist) = parsed.artists.first() {
                        if let Some(hit) = pick_from_mb_tags(&artist.tags) {
                            return Some(hit);
                        }
                    }
                }
            }
        }
    }

    // Fallback: recording search on MusicBrainz
    if !clean_title.is_empty() {
        wait_mb_rate_limit(mb_last_req).await;
        let q = if clean_artist.is_empty() {
            format!("recording:\"{}\"", clean_title.replace('"', ""))
        } else {
            format!(
                "recording:\"{}\" AND artist:\"{}\"",
                clean_title.replace('"', ""),
                clean_artist.replace('"', "")
            )
        };
        if let Ok(resp) = http
            .get("https://musicbrainz.org/ws/2/recording/")
            .query(&[("query", q.as_str()), ("fmt", "json"), ("limit", "3")])
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(parsed) = resp.json::<MbRecordingSearchResp>().await {
                    for rec in &parsed.recordings {
                        if let Some(hit) = pick_from_mb_tags(&rec.tags) {
                            return Some(hit);
                        }
                    }
                }
            }
        }
    }

    None
}

fn pick_from_mb_tags(tags: &[MbTag]) -> Option<CachedGenre> {
    if tags.is_empty() {
        return None;
    }
    let mut sorted: Vec<&MbTag> = tags.iter().collect();
    sorted.sort_by_key(|t| std::cmp::Reverse(t.count));
    let names: Vec<&str> = sorted.iter().map(|t| t.name.as_str()).collect();
    let genre = map_external_genre_tags(&names)?;
    Some(CachedGenre {
        genre,
        raw_label: names.first().copied().unwrap_or("").to_owned(),
        source: "musicbrainz".to_owned(),
    })
}

/// Maps iTunes `primaryGenreName` or MusicBrainz community tags to one of the `ProgressGenre` styles.
pub fn map_external_genre_tags(tags: &[&str]) -> Option<ProgressGenre> {
    for &raw in tags {
        let t = raw.trim().to_lowercase();
        if t.is_empty() {
            continue;
        }

        // Specific subgenres first (order matters: e.g. "synth-pop" before "pop", "folk rock" before "rock")
        if t.contains("lo-fi")
            || t.contains("lofi")
            || t.contains("chillhop")
            || t.contains("trip-hop")
            || t.contains("trip hop")
            || t.contains("chillwave")
            || t.contains("bedroom pop")
        {
            return Some(ProgressGenre::LofiChillhop);
        }

        if t.contains("synthwave")
            || t.contains("retrowave")
            || t.contains("outrun")
            || t.contains("darksynth")
            || t.contains("vaporwave")
            || t.contains("synth-pop")
            || t.contains("synthpop")
            || t.contains("new wave")
            || t.contains("electropop")
            || t.contains("electro-pop")
            || t.contains("cyberpunk")
        {
            return Some(ProgressGenre::SynthwaveRetro);
        }

        if t.contains("chiptune")
            || t.contains("8-bit")
            || t.contains("8bit")
            || t.contains("bitpop")
            || t.contains("nintendocore")
        {
            return Some(ProgressGenre::ChiptunePixel);
        }

        // "Gothic metal" is metal first.
        if !t.contains("metal")
            && (t.contains("goth")
                || t.contains("darkwave")
                || t.contains("dark wave")
                || t.contains("coldwave")
                || t.contains("cold wave")
                || t.contains("deathrock")
                || t.contains("death rock")
                || t.contains("post-punk")
                || t.contains("post punk")
                || t.contains("witch house")
                || t == "emo"
                || t.contains("emo rap")
                || t.contains("emo rock"))
        {
            return Some(ProgressGenre::GothDarkwave);
        }

        if t.contains("ambient")
            || t.contains("new age")
            || t.contains("meditation")
            || t.contains("downtempo")
            || t.contains("chillout")
            || t.contains("drone")
            || t.contains("sleep")
            || t.contains("relaxation")
        {
            return Some(ProgressGenre::CalmAmbient);
        }

        if t.contains("soundtrack")
            || t.contains("film score")
            || t.contains("score")
            || t.contains("cinematic")
            || t.contains("video game")
            || t.contains("anime")
            || t.contains("ost")
            || t.contains("musical")
        {
            return Some(ProgressGenre::CinematicScore);
        }

        if t.contains("classical")
            || t.contains("piano")
            || t.contains("baroque")
            || t.contains("symphony")
            || t.contains("opera")
            || t.contains("chamber")
            || t.contains("neoclassical")
            || t.contains("orchestral")
        {
            return Some(ProgressGenre::ClassicalPiano);
        }

        if t.contains("metal")
            || t.contains("punk")
            || t.contains("hard rock")
            || t.contains("grunge")
            || t.contains("hardcore")
            || t.contains("post-rock")
            || t.contains("math rock")
            || t.contains("prog rock")
            || t.contains("progressive rock")
            || t.contains("alternative rock")
            || t.contains("indie rock")
            || t.contains("shoegaze")
            || t.contains("emo")
            || t == "rock"
            || t == "alternative"
        {
            return Some(ProgressGenre::MetalHardRock);
        }

        if t.contains("hip-hop")
            || t.contains("hip hop")
            || t.contains("rap")
            || t.contains("trap")
            || t.contains("drill")
            || t.contains("grime")
            || t.contains("phonk")
            || t.contains("boom bap")
        {
            return Some(ProgressGenre::HipHopTrap);
        }

        if t.contains("electronic")
            || t.contains("edm")
            || t.contains("house")
            || t.contains("techno")
            || t.contains("trance")
            || t.contains("dubstep")
            || t.contains("drum and bass")
            || t.contains("dnb")
            || t.contains("dance")
            || t.contains("electro")
            || t.contains("breakbeat")
            || t.contains("idm")
            || t.contains("hardstyle")
            || t.contains("garage")
        {
            return Some(ProgressGenre::ElectronicEdm);
        }

        if t.contains("jazz")
            || t.contains("soul")
            || t.contains("r&b")
            || t.contains("funk")
            || t.contains("blues")
            || t.contains("bossa")
            || t.contains("swing")
            || t.contains("motown")
            || t.contains("disco")
            || t.contains("gospel")
        {
            return Some(ProgressGenre::JazzSoul);
        }

        if t.contains("folk")
            || t.contains("acoustic")
            || t.contains("singer/songwriter")
            || t.contains("singer-songwriter")
            || t.contains("country")
            || t.contains("bluegrass")
            || t.contains("americana")
            || t.contains("chanson")
            || t.contains("indie")
        {
            return Some(ProgressGenre::AcousticFolk);
        }

        if t.contains("pop") || t.contains("latin") || t.contains("reggaeton") || t.contains("eurovision") {
            return Some(ProgressGenre::PopDance);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_youtube_title_suffixes() {
        assert_eq!(
            clean_track_title("Knights (Official Music Video)"),
            "Knights"
        );
        assert_eq!(
            clean_track_title("Lesnik [Official Audio] [HD]"),
            "Lesnik"
        );
        assert_eq!(
            clean_track_title("Track (Acoustic Version)"),
            "Track (Acoustic Version)"
        );
    }

    #[test]
    fn maps_itunes_and_musicbrainz_genres() {
        assert_eq!(
            map_external_genre_tags(&["Metal"]),
            Some(ProgressGenre::MetalHardRock)
        );
        assert_eq!(
            map_external_genre_tags(&["horror punk", "russian rock"]),
            Some(ProgressGenre::MetalHardRock)
        );
        assert_eq!(
            map_external_genre_tags(&["Hip-Hop/Rap"]),
            Some(ProgressGenre::HipHopTrap)
        );
        assert_eq!(
            map_external_genre_tags(&["Soundtrack"]),
            Some(ProgressGenre::CinematicScore)
        );
        assert_eq!(
            map_external_genre_tags(&["R&B/Soul"]),
            Some(ProgressGenre::JazzSoul)
        );
        assert_eq!(
            map_external_genre_tags(&["Singer/Songwriter"]),
            Some(ProgressGenre::AcousticFolk)
        );
        assert_eq!(
            map_external_genre_tags(&["Electronic"]),
            Some(ProgressGenre::ElectronicEdm)
        );
        assert_eq!(
            map_external_genre_tags(&["synthpop", "pop"]),
            Some(ProgressGenre::SynthwaveRetro)
        );
        assert_eq!(
            map_external_genre_tags(&["lo-fi hip hop"]),
            Some(ProgressGenre::LofiChillhop)
        );
        for (tag, genre) in [
            ("Pop", ProgressGenre::PopDance),
            ("K-Pop", ProgressGenre::PopDance),
            ("Latin", ProgressGenre::PopDance),
            ("chiptune", ProgressGenre::ChiptunePixel),
            ("darkwave", ProgressGenre::GothDarkwave),
            ("post-punk", ProgressGenre::GothDarkwave),
            ("gothic metal", ProgressGenre::MetalHardRock),
            ("emo", ProgressGenre::GothDarkwave),
            ("punk rock", ProgressGenre::MetalHardRock),
        ] {
            assert_eq!(map_external_genre_tags(&[tag]), Some(genre), "{tag}");
        }
        assert_eq!(map_external_genre_tags(&["unknown-xyz"]), None);
    }
}
