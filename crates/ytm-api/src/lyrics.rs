use std::time::Duration;

use reqwest::header::{RETRY_AFTER, USER_AGENT};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use tokio::time::Instant;
use tracing::{debug, warn};
use url::Url;
use ytm_core::{LyricLine, Lyrics, LyricsSource, SearchFilter, Track, YtmError};

use crate::browse::extract_text;
use crate::client::{InnerClient, LRCLIB_API_BASE, LRCLIB_USER_AGENT, YTM_API_BASE};
use crate::{player, search};

/// Up to this difference in length two recordings are the same one, and the timing fits.
const SAME_RECORDING_SECS: f64 = 8.0;
/// Up to this difference the timing is a little off, which is still better than none.
const CLOSE_RECORDING_SECS: f64 = 20.0;

/// LRCLIB allows a short burst and then about one request per second.
const LRCLIB_GAP: Duration = Duration::from_millis(250);
const LRCLIB_TRIES: u32 = 3;
const LRCLIB_MAX_WAIT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrcLibRecord {
    #[serde(default)]
    track_name: Option<String>,
    #[serde(default)]
    artist_name: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    instrumental: bool,
    #[serde(default)]
    plain_lyrics: Option<String>,
    #[serde(default)]
    synced_lyrics: Option<String>,
}

/// Finds the words of a song, with timing if anybody has it:
/// 1. YouTube Music's own timed lyrics (`ANDROID_MUSIC` browse on `MPLYt...`)
/// 2. LRCLIB, under every name the song may have there
/// 3. For uploads and videos: the timed lyrics of the same song in the YouTube Music catalogue
/// 4. Words without timing, from any of them
///
/// `Lyrics::Unavailable` means that everybody was asked and nobody has them. When a source could not
/// be reached and nothing else was found, the error is returned, so it can be tried again.
pub async fn get_lyrics(
    client: &InnerClient,
    track: &Track,
    lyrics_browse_id: Option<&str>,
) -> Result<Lyrics, YtmError> {
    let track_duration_ms = track.duration_secs.map(|s| s.saturating_mul(1000));
    let browse_id = lyrics_browse_id.map(str::trim).filter(|s| !s.is_empty());
    let mut plain: Option<(String, LyricsSource)> = None;
    let mut trouble: Option<YtmError> = None;

    if let Some(bid) = browse_id {
        match ytm_timed_with_retry(client, bid, track_duration_ms).await {
            Ok(Some(Lyrics::Plain { text, source })) => plain = Some((text, source)),
            Ok(Some(found)) => return Ok(found),
            Ok(None) => {}
            Err(err) => {
                warn!(browse_id = bid, error = %err, "ANDROID_MUSIC timed lyrics fetch failed");
                trouble = Some(err);
            }
        }
    }

    let names = song_names(track);
    let mut instrumental = false;
    match fetch_lrclib_lyrics(client, track, &names).await {
        Ok(Some(Lyrics::Plain { text, source })) => {
            plain.get_or_insert((text, source));
        }
        // Somebody marked it as instrumental, but YouTube may still know words.
        Ok(Some(Lyrics::Instrumental)) => instrumental = true,
        Ok(Some(found)) => return Ok(found),
        Ok(None) => {}
        Err(err) => {
            warn!(title = %track.title, error = %err, "LRCLIB lyrics fetch failed");
            trouble = Some(err);
        }
    }

    // Songs of the catalogue have an album. Everything else is an upload, whose twin may have words.
    if track.album.is_none() && !instrumental {
        match fetch_catalogue_twin(client, track, &names).await {
            Ok(Some(Lyrics::Plain { text, source })) => {
                plain.get_or_insert((text, source));
            }
            Ok(Some(found)) => return Ok(found),
            Ok(None) => {}
            Err(err) => debug!(title = %track.title, error = %err, "no catalogue twin for lyrics"),
        }
    }

    if let Some(bid) = browse_id {
        match fetch_web_remix_plain_lyrics(client, bid).await {
            Ok(Some(text)) => {
                return Ok(Lyrics::Plain {
                    text,
                    source: LyricsSource::PlainFallback,
                });
            }
            Ok(None) => {}
            Err(err) => debug!(browse_id = bid, error = %err, "WEB_REMIX plain lyrics fallback failed"),
        }
    }

    match (plain, instrumental, trouble) {
        (Some((text, source)), _, _) => Ok(Lyrics::Plain { text, source }),
        (None, true, _) => Ok(Lyrics::Instrumental),
        (None, false, Some(err)) => Err(err),
        (None, false, None) => Ok(Lyrics::Unavailable),
    }
}

/// The network hiccups now and then, and a second try costs less than a song without words.
async fn ytm_timed_with_retry(
    client: &InnerClient,
    browse_id: &str,
    track_duration_ms: Option<u64>,
) -> Result<Option<Lyrics>, YtmError> {
    match fetch_ytm_timed_lyrics(client, browse_id, track_duration_ms).await {
        Err(YtmError::Network(_) | YtmError::Http { status: 429 | 500..=599, .. }) => {
            tokio::time::sleep(Duration::from_millis(700)).await;
            fetch_ytm_timed_lyrics(client, browse_id, track_duration_ms).await
        }
        other => other,
    }
}

/// An uploaded video often is a song that the catalogue has too, with timed lyrics.
async fn fetch_catalogue_twin(
    client: &InnerClient,
    track: &Track,
    names: &[SongName],
) -> Result<Option<Lyrics>, YtmError> {
    let Some(name) = names.last() else {
        return Ok(None);
    };
    let found = search::search(client, &name.query(), SearchFilter::Songs).await?;
    let Some(twin) = found.tracks.into_iter().take(6).find(|t| {
        t.video_id != track.video_id
            && names.iter().any(|n| n.fits(&t.title, &t.artists.join(" ")))
    }) else {
        return Ok(None);
    };
    let next = player::get_next_queue(client, &twin.video_id, None).await?;
    let Some(bid) = next.lyrics_browse_id else {
        return Ok(None);
    };
    let twin_ms = twin.duration_secs.map(|s| s.saturating_mul(1000));
    let lyrics = fetch_ytm_timed_lyrics(client, &bid, twin_ms).await?;
    let gap = match (twin.duration_secs, track.duration_secs) {
        (Some(a), Some(b)) => Some(a.abs_diff(b) as f64),
        _ => None,
    };
    Ok(lyrics.map(|l| if timing_fits(gap, &track.title) { l } else { without_timing(l) }))
}

/// Whether the timing of one recording can be used for another one. `gap` is the difference in
/// length, `title` the name of the recording that plays.
fn timing_fits(gap: Option<f64>, title: &str) -> bool {
    match gap {
        Some(gap) if gap <= SAME_RECORDING_SECS => true,
        Some(gap) => gap <= CLOSE_RECORDING_SECS && !is_other_version(title),
        None => !is_other_version(title),
    }
}

fn without_timing(lyrics: Lyrics) -> Lyrics {
    match lyrics {
        Lyrics::Synced { lines, source } => Lyrics::Plain {
            text: lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n"),
            source,
        },
        other => other,
    }
}

async fn fetch_ytm_timed_lyrics(
    client: &InnerClient,
    lyrics_browse_id: &str,
    track_duration_ms: Option<u64>,
) -> Result<Option<Lyrics>, YtmError> {
    let vd = client.get_visitor_data(false).await.ok();
    let mut body = Map::new();
    body.insert("browseId".into(), json!(lyrics_browse_id));

    let val = client
        .native_client_post(
            YTM_API_BASE,
            "browse",
            &client.clients.android_music,
            vd.as_deref(),
            body,
        )
        .await?;

    let lines = parse_ytm_timed_lyrics_response(&val, track_duration_ms);
    if !lines.is_empty() {
        return Ok(Some(Lyrics::Synced {
            lines,
            source: LyricsSource::YouTubeMusic,
        }));
    }

    if let Some(plain) = parse_plain_lyrics_from_browse(&val) {
        return Ok(Some(Lyrics::Plain {
            text: plain,
            source: LyricsSource::PlainFallback,
        }));
    }

    Ok(None)
}

async fn fetch_web_remix_plain_lyrics(
    client: &InnerClient,
    lyrics_browse_id: &str,
) -> Result<Option<String>, YtmError> {
    let mut body = Map::new();
    body.insert("browseId".into(), json!(lyrics_browse_id));
    let val = client.web_remix_post("browse", body, false).await?;
    Ok(parse_plain_lyrics_from_browse(&val))
}

/// Extracts `timedLyricsData[]` from an `ANDROID_MUSIC` `/browse` payload using the verified
/// direct path first and a recursive key search fallback second.
pub fn parse_ytm_timed_lyrics_response(
    val: &Value,
    track_duration_ms: Option<u64>,
) -> Vec<LyricLine> {
    let direct = val.pointer(
        "/contents/elementRenderer/newElement/type/componentType/model/timedLyricsModel/lyricsData/timedLyricsData",
    );
    let arr = direct
        .and_then(Value::as_array)
        .or_else(|| find_key_recursive(val, "timedLyricsData").and_then(Value::as_array));

    let Some(entries) = arr else {
        return Vec::new();
    };

    let mut lines = Vec::with_capacity(entries.len());
    for entry in entries {
        let Some(cue) = entry.get("cueRange") else {
            continue;
        };
        let Some(start_ms) = cue.get("startTimeMilliseconds").and_then(parse_ms_value) else {
            continue;
        };
        let end_ms = cue
            .get("endTimeMilliseconds")
            .and_then(parse_ms_value)
            .unwrap_or(0);
        let text = entry
            .get("lyricLine")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();

        lines.push(LyricLine {
            start_ms,
            end_ms,
            text,
        });
    }

    lines.sort_by_key(|l| l.start_ms);
    fill_missing_end_times(&mut lines, track_duration_ms);
    lines
}

/// Extracts plain lyrics from a `WEB_REMIX` or `ANDROID_MUSIC` `MPLYt...` browse response.
pub fn parse_plain_lyrics_from_browse(val: &Value) -> Option<String> {
    if let Some(desc) = val
        .pointer("/contents/sectionListRenderer/contents/0/musicDescriptionShelfRenderer/description")
        .and_then(extract_text)
    {
        return Some(desc);
    }

    if let Some(shelf) = find_key_recursive(val, "musicDescriptionShelfRenderer") {
        if let Some(desc) = shelf.get("description").and_then(extract_text) {
            return Some(desc);
        }
    }

    None
}

fn find_key_recursive<'a>(val: &'a Value, target_key: &str) -> Option<&'a Value> {
    match val {
        Value::Object(map) => {
            if let Some(found) = map.get(target_key) {
                return Some(found);
            }
            for child in map.values() {
                if let Some(found) = find_key_recursive(child, target_key) {
                    return Some(found);
                }
            }
            None
        }
        Value::Array(items) => {
            for child in items {
                if let Some(found) = find_key_recursive(child, target_key) {
                    return Some(found);
                }
            }
            None
        }
        _ => None,
    }
}

fn parse_ms_value(v: &Value) -> Option<u64> {
    v.as_u64()
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<u64>().ok()))
}

fn fill_missing_end_times(lines: &mut [LyricLine], track_duration_ms: Option<u64>) {
    let len = lines.len();
    for i in 0..len {
        let start = lines[i].start_ms;
        if lines[i].end_ms <= start {
            lines[i].end_ms = if i + 1 < len {
                lines[i + 1].start_ms.max(start)
            } else {
                track_duration_ms
                    .filter(|&d| d >= start)
                    .unwrap_or_else(|| start.saturating_add(5000))
            };
        }
    }
}

/// Asks LRCLIB, politely: one request at a time with a short gap, and when it says "slow down" we wait
/// as long as it wants and ask again. `Ok(None)` is a real "not found".
async fn lrclib_get<T: DeserializeOwned>(client: &InnerClient, url: Url) -> Result<Option<T>, YtmError> {
    let mut problem = YtmError::Network("LRCLIB did not answer".into());
    for _ in 0..LRCLIB_TRIES {
        // Held until the answer is there, so requests of two songs never overlap.
        let mut free_at = client.lrclib_free_at.lock().await;
        if let Some(at) = *free_at {
            tokio::time::sleep_until(at).await;
        }
        let sent = client
            .http
            .get(url.clone())
            .header(USER_AGENT, LRCLIB_USER_AGENT)
            .timeout(Duration::from_secs(12))
            .send()
            .await;
        *free_at = Some(Instant::now() + LRCLIB_GAP);
        match sent {
            Ok(resp) if resp.status().is_success() => {
                return resp
                    .json()
                    .await
                    .map(Some)
                    .map_err(|e| YtmError::Parse(format!("LRCLIB sent something unreadable: {e}")));
            }
            Ok(resp) if resp.status().as_u16() == 404 => return Ok(None),
            Ok(resp) => {
                let status = resp.status().as_u16();
                problem = YtmError::Http {
                    status,
                    message: "LRCLIB is busy".into(),
                };
                if status != 429 && status < 500 {
                    return Err(problem);
                }
                let asked = resp.headers().get(RETRY_AFTER).and_then(|v| v.to_str().ok());
                *free_at = Some(Instant::now() + retry_wait(asked, rand::random::<f32>()));
            }
            Err(e) => {
                problem = YtmError::Network(format!("LRCLIB could not be reached: {e}"));
                *free_at = Some(Instant::now() + Duration::from_millis(800));
            }
        }
    }
    Err(problem)
}

/// `Retry-After` in seconds plus up to 30 % by chance, as LRCLIB asks its clients to do.
fn retry_wait(asked: Option<&str>, chance: f32) -> Duration {
    let secs = asked.and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(1.0).max(1.0);
    Duration::from_secs_f32(secs * (1.0 + 0.3 * chance.clamp(0.0, 1.0))).min(LRCLIB_MAX_WAIT)
}

fn lrclib_url(path: &str, params: &[(&str, &str)]) -> Result<Url, YtmError> {
    Url::parse_with_params(&format!("{LRCLIB_API_BASE}/{path}"), params)
        .map_err(|e| YtmError::Parse(format!("invalid LRCLIB url: {e}")))
}

async fn fetch_lrclib_lyrics(
    client: &InnerClient,
    track: &Track,
    names: &[SongName],
) -> Result<Option<Lyrics>, YtmError> {
    let mut best: Option<Lyrics> = None;
    for name in names {
        // The exact name first: one small answer.
        if !name.artist.is_empty() {
            let secs = track.duration_secs.map(|s| s.to_string());
            let mut params = vec![("artist_name", name.artist.as_str()), ("track_name", name.title.as_str())];
            if let Some(secs) = &secs {
                params.push(("duration", secs));
            }
            if let Some(rec) = lrclib_get::<LrcLibRecord>(client, lrclib_url("get", &params)?).await? {
                keep_better(&mut best, select_best_lrclib_record(&[rec], None, track));
            }
        }
        if matches!(best, Some(Lyrics::Synced { .. })) {
            return Ok(best);
        }
        let found: Option<Vec<LrcLibRecord>> = lrclib_get(client, lrclib_url("search", &[("q", &name.query())])?).await?;
        keep_better(&mut best, select_best_lrclib_record(&found.unwrap_or_default(), Some(name), track));
        if matches!(best, Some(Lyrics::Synced { .. })) {
            return Ok(best);
        }
    }
    Ok(best)
}

fn keep_better(best: &mut Option<Lyrics>, found: Option<Lyrics>) {
    let worth = |l: &Option<Lyrics>| match l {
        Some(Lyrics::Synced { .. }) => 3,
        Some(Lyrics::Plain { .. }) => 2,
        Some(Lyrics::Instrumental) => 1,
        Some(Lyrics::Unavailable) | None => 0,
    };
    if worth(&found) > worth(best) {
        *best = found;
    }
}

/// The best of what LRCLIB found: timed words of the same recording, then of one that is about as
/// long, then words without timing. With `name`, records of other songs are left out.
fn select_best_lrclib_record(records: &[LrcLibRecord], name: Option<&SongName>, track: &Track) -> Option<Lyrics> {
    let gap = |rec: &LrcLibRecord| Some((rec.duration? - track.duration_secs? as f64).abs());
    let mut fitting: Vec<(f64, &LrcLibRecord)> = records
        .iter()
        .filter(|rec| {
            let (title, artist) = (rec.track_name.as_deref().unwrap_or(""), rec.artist_name.as_deref().unwrap_or(""));
            // An artist can be written in another alphabet. Then the length has to be the same.
            name.is_none_or(|n| {
                n.fits(title, artist) || (n.fits_title(title) && other_alphabet(&n.artist, artist) && gap(rec).is_some_and(|g| g <= 2.0))
            })
        })
        .map(|rec| (gap(rec).unwrap_or(0.0), rec))
        .collect();
    fitting.sort_by(|a, b| a.0.total_cmp(&b.0));

    let track_duration_ms = track.duration_secs.map(|s| s.saturating_mul(1000));
    let timed = |rec: &LrcLibRecord| Some(parse_lrc(rec.synced_lyrics.as_deref()?, track_duration_ms)).filter(|l| !l.is_empty());
    let source = LyricsSource::LrcLib;
    if let Some(lines) = fitting.iter().filter(|(_, r)| timing_fits(gap(r), &track.title)).find_map(|(_, r)| timed(r)) {
        return Some(Lyrics::Synced { lines, source });
    }
    let words = |rec: &LrcLibRecord| rec.plain_lyrics.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned);
    if let Some(text) = fitting.iter().find_map(|(_, r)| words(r)) {
        return Some(Lyrics::Plain { text, source });
    }
    if let Some(lines) = fitting.iter().find_map(|(_, r)| timed(r)) {
        return Some(without_timing(Lyrics::Synced { lines, source }));
    }
    fitting.iter().any(|(g, r)| r.instrumental && *g <= SAME_RECORDING_SECS).then_some(Lyrics::Instrumental)
}

/// What a song may be called in a lyrics database.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SongName {
    artist: String,
    title: String,
}

impl SongName {
    fn query(&self) -> String {
        format!("{} {}", self.artist, self.title).trim().to_owned()
    }

    /// The same title, give or take what stands in brackets or behind a dash: "Leave (Demo)" is
    /// "Leave", but "Leave Me Alone" is not.
    fn fits_title(&self, title: &str) -> bool {
        let same = |a: &str, b: &str| {
            let (a, b) = (plain_name(a), plain_name(b));
            !a.is_empty() && a == b
        };
        let theirs = clean_track_title(title);
        same(&self.title, &theirs) || same(bare_title(&self.title), bare_title(&theirs))
    }

    fn fits(&self, title: &str, artist: &str) -> bool {
        // Whole words, so that "She" does not fit "The Shelters".
        let (ours, theirs) = (format!(" {} ", plain_name(&self.artist)), format!(" {} ", plain_name(artist)));
        let known = |name: &str| !name.trim().is_empty();
        self.fits_title(title) && (!known(&ours) || (known(&theirs) && (theirs.contains(&ours) || ours.contains(&theirs))))
    }
}

/// A title up to its first bracket or dash.
fn bare_title(title: &str) -> &str {
    let end = [" (", " [", " - "].iter().filter_map(|mark| title.find(mark)).min().unwrap_or(title.len());
    title[..end].trim()
}

fn other_alphabet(a: &str, b: &str) -> bool {
    let latin = |name: &str| name.chars().find(|c| c.is_alphabetic()).map(|c| c.is_ascii() || ('\u{c0}'..='\u{24f}').contains(&c));
    matches!((latin(a), latin(b)), (Some(a), Some(b)) if a != b)
}

/// Lower case letters and digits only, so different quotes, dots and dashes do not matter.
fn plain_name(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'ё' => out.push('е'),
            '\'' | '’' | 'ʼ' | '`' | '‘' => {}
            c if c.is_alphanumeric() => out.push(c),
            _ if !out.is_empty() && !out.ends_with(' ') => out.push(' '),
            _ => {}
        }
    }
    out.trim_end().to_owned()
}

/// The names to look for, the most likely one first. Uploads have the artist in the title
/// ("Artist - Song | Clip 2023"), and the channel is somebody else.
fn song_names(track: &Track) -> Vec<SongName> {
    let artist = track.artists.first().map(|a| clean_artist_name(a)).unwrap_or_default();
    let whole = clean_track_title(&track.title);
    let mut names: Vec<SongName> = Vec::new();
    let mut add = |artist: &str, title: &str| {
        let name = SongName { artist: artist.trim().to_owned(), title: title.trim().to_owned() };
        if !plain_name(&name.title).is_empty() && !names.contains(&name) {
            names.push(name);
        }
    };
    let parts: Vec<&str> = whole
        .split(['|', '•'])
        .flat_map(|p| p.split(" - "))
        .flat_map(|p| p.split(" – "))
        .flat_map(|p| p.split(" — "))
        .map(|p| p.trim().trim_matches(['"', '«', '»', '“', '”']))
        .filter(|p| !p.is_empty() && !is_noise(p))
        .collect();
    match parts.as_slice() {
        [first, second, ..] if track.album.is_none() => {
            if plain_name(first) == plain_name(&artist) {
                add(&artist, second);
            } else {
                add(first, second);
                add(&artist, &whole);
            }
        }
        // "Song - Remastered 2011" of the catalogue.
        [first, _, ..] => {
            add(&artist, &whole);
            add(&artist, first);
        }
        [only] => add(&artist, only),
        [] => add(&artist, &whole),
    }
    names.truncate(2);
    names
}

/// A part of a title that says something about the video and nothing about the song.
fn is_noise(part: &str) -> bool {
    const WORDS: &[&str] = &[
        "official", "video", "audio", "music", "clip", "lyric", "lyrics", "live", "hd", "hq", "4k", "mv", "visualizer", "remaster", "remastered",
        "клип", "клипа", "кліп", "премьера", "премєра", "відео", "видео", "офіційний", "официальный", "текст", "слова", "аудіо", "аудио", "премьеры", "караоке",
    ];
    let name = plain_name(part);
    let mut words = name.split(' ').peekable();
    // "Live from Germany" is about the video as well.
    if matches!(words.peek(), Some(&("live" | "official"))) {
        return true;
    }
    words.all(|w| WORDS.contains(&w) || (w.len() == 4 && w.bytes().all(|b| b.is_ascii_digit())))
}

/// Versions that go at their own speed. The timing of the studio recording does not fit them.
fn is_other_version(title: &str) -> bool {
    const MARKS: &[&str] = &[
        "live", "cover", "slowed", "sped", "speed", "nightcore", "remix", "acoustic", "orchestra", "mashup", "extended", "концерт", "наживо", "кавер", "ремикс", "ремікс",
    ];
    plain_name(title).split(' ').any(|w| MARKS.contains(&w))
}

/// Cleans YouTube Music track titles for lyrics lookup by stripping tags such as
/// `(Official Video)`, `[Official Audio]`, `(feat. ...)`, `(Remastered ...)`, etc.
pub fn clean_track_title(title: &str) -> String {
    let mut out = String::with_capacity(title.len());
    let chars: Vec<char> = title.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c == '(' || c == '[' {
            let close = if c == '(' { ')' } else { ']' };
            if let Some(end_rel) = chars[i + 1..].iter().position(|&ch| ch == close) {
                let inner: String = chars[i + 1..i + 1 + end_rel].iter().collect();
                if should_strip_bracketed_segment(&inner) {
                    i = i + 2 + end_rel;
                    continue;
                }
            }
        }
        out.push(c);
        i += 1;
    }

    // Strip unbracketed trailing " feat. ...", " ft. ...", " featuring ...".
    let lower = out.to_ascii_lowercase();
    for marker in [" feat. ", " feat ", " ft. ", " ft ", " featuring "] {
        if let Some(pos) = lower.find(marker) {
            out.truncate(pos);
            break;
        }
    }

    // Collapse duplicate whitespace and trim dangling separators.
    let collapsed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed
        .trim_end_matches(['-', '–', '—', '|', ' '])
        .trim()
        .to_string()
}

fn should_strip_bracketed_segment(inner: &str) -> bool {
    let lower = inner.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return true;
    }
    let prefixes = [
        "feat.",
        "feat ",
        "ft.",
        "ft ",
        "featuring ",
        "with ",
        "prod.",
        "prod ",
        "official",
        "lyric",
        "lyrics",
        "audio",
        "video",
        "music video",
        "visualizer",
        "remaster",
        "live",
        "explicit",
        "clean",
        "hd",
        "hq",
        "4k",
        "8k",
        "mv",
        "m/v",
        "bonus track",
        "radio edit",
        "single version",
        "album version",
        "original mix",
        "deluxe",
        "from \"",
        "from '",
        "cover",
        "vocal cover",
        "slowed",
        "sped up",
        "speed up",
        "432",
        "клип",
        "кліп",
        "премьера",
        "прем'єра",
        "прем’єра",
        "текст",
        "слова",
        "official",
    ];
    if prefixes.iter().any(|p| lower.starts_with(p)) {
        return true;
    }
    let keywords = [
        "official video",
        "official audio",
        "official music video",
        "official lyric video",
        "official visualizer",
        "lyric video",
        "music video",
        "remastered",
        "remaster",
        "audio only",
        "4k remaster",
        "high quality",
    ];
    keywords.iter().any(|k| lower.contains(k))
}

/// Cleans YouTube Music auto-generated artist suffixes like `" - Topic"`.
pub fn clean_artist_name(artist: &str) -> String {
    let trimmed = artist.trim();
    trimmed
        .strip_suffix(" - Topic")
        .or_else(|| trimmed.strip_suffix(" - topic"))
        .unwrap_or(trimmed)
        .trim()
        .to_string()
}

/// Full LRC parser supporting:
/// - `[mm:ss.xx]`, `[mm:ss.xxx]`, `[mm:ss.x]`, `[mm:ss]`, `[mm:ss:xx]`
/// - Multi-tag lines (`[00:12.00][01:04.50]Chorus`)
/// - Metadata tag skipping (`[ar:...]`, `[ti:...]`, `[al:...]`, `[by:...]`, `[length:...]`, etc.)
/// - Optional `[offset:±ms]` adjustment
/// - Stable sorting by `start_ms` and automatic `end_ms` derivation
pub fn parse_lrc(lrc: &str, track_duration_ms: Option<u64>) -> Vec<LyricLine> {
    let mut offset_ms: i64 = 0;
    let mut raw_entries: Vec<(u64, String)> = Vec::new();

    for raw_line in lrc.lines() {
        let mut rest = raw_line.trim();
        if rest.is_empty() {
            continue;
        }

        let mut timestamps: Vec<u64> = Vec::new();
        while rest.starts_with('[') {
            let Some(close_idx) = rest.find(']') else {
                break;
            };
            let tag = &rest[1..close_idx];

            if let Some(ms) = parse_lrc_timestamp(tag) {
                timestamps.push(ms);
                rest = &rest[close_idx + 1..];
            } else if timestamps.is_empty() {
                if let Some(val) = tag
                    .strip_prefix("offset:")
                    .or_else(|| tag.strip_prefix("OFFSET:"))
                {
                    if let Ok(parsed) = val.trim().parse::<i64>() {
                        offset_ms = parsed;
                    }
                }
                rest = &rest[close_idx + 1..];
            } else {
                // Non-timestamp bracket text after a timestamp (e.g. `[00:12.34][Chorus]`) belongs to the lyric text.
                break;
            }
        }

        if timestamps.is_empty() {
            continue;
        }

        let cleaned_text = strip_inline_word_timestamps(rest.trim());
        for ts in timestamps {
            raw_entries.push((ts, cleaned_text.clone()));
        }
    }

    if raw_entries.is_empty() {
        return Vec::new();
    }

    let mut lines: Vec<LyricLine> = raw_entries
        .into_iter()
        .map(|(ts, text)| {
            let adjusted = (ts as i64).saturating_add(offset_ms).max(0) as u64;
            LyricLine {
                start_ms: adjusted,
                end_ms: 0,
                text,
            }
        })
        .collect();

    lines.sort_by_key(|l| l.start_ms);
    fill_missing_end_times(&mut lines, track_duration_ms);
    lines
}

/// Parses an LRC timestamp inside `[...]` (`mm:ss.xx`, `mm:ss.xxx`, `mm:ss.x`, `mm:ss`, `mm:ss:xx`).
fn parse_lrc_timestamp(tag: &str) -> Option<u64> {
    let t = tag.trim();
    let (mins_str, sec_part) = t.split_once(':')?;
    if mins_str.is_empty() || !mins_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mins: u64 = mins_str.parse().ok()?;

    let (secs_str, frac_str) = if let Some((s, f)) = sec_part.split_once('.') {
        (s, Some(f))
    } else if let Some((s, f)) = sec_part.split_once(':') {
        (s, Some(f))
    } else {
        (sec_part, None)
    };

    if secs_str.is_empty() || !secs_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let secs: u64 = secs_str.parse().ok()?;
    if secs >= 60 {
        return None;
    }

    let millis: u64 = match frac_str {
        None => 0,
        Some(f) => {
            if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            match f.len() {
                1 => f.parse::<u64>().ok()?.saturating_mul(100),
                2 => f.parse::<u64>().ok()?.saturating_mul(10),
                3 => f.parse::<u64>().ok()?,
                _ => f[..3].parse::<u64>().ok()?,
            }
        }
    };

    Some(
        mins.saturating_mul(60_000)
            .saturating_add(secs.saturating_mul(1_000))
            .saturating_add(millis),
    )
}

/// Strips enhanced-LRC inline word tags like `<00:12.34>` so the line reads cleanly.
fn strip_inline_word_timestamps(s: &str) -> String {
    if !s.contains('<') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<' {
            let mut buf = String::new();
            let mut closed = false;
            for inner in chars.by_ref() {
                if inner == '>' {
                    closed = true;
                    break;
                }
                buf.push(inner);
            }
            if closed && parse_lrc_timestamp(&buf).is_some() {
                continue;
            }
            out.push('<');
            out.push_str(&buf);
            if closed {
                out.push('>');
            }
        } else {
            out.push(c);
        }
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(title: &str, artist: &str, album: Option<&str>, secs: Option<u64>) -> Track {
        Track {
            video_id: "id".into(),
            title: title.into(),
            artists: vec![artist.into()],
            album: album.map(str::to_owned),
            duration_secs: secs,
            ..Track::default()
        }
    }

    fn record(title: &str, artist: &str, secs: f64, synced: bool) -> LrcLibRecord {
        LrcLibRecord {
            track_name: Some(title.into()),
            artist_name: Some(artist.into()),
            duration: Some(secs),
            plain_lyrics: Some(format!("words of {title} at {secs}")),
            synced_lyrics: synced.then(|| format!("[00:01.00]{title} at {secs}")),
            ..LrcLibRecord::default()
        }
    }

    fn names(title: &str, artist: &str, album: Option<&str>) -> Vec<String> {
        song_names(&track(title, artist, album, None)).into_iter().map(|n| format!("{} / {}", n.artist, n.title)).collect()
    }

    fn pick(records: &[LrcLibRecord], wanted: &Track) -> String {
        let name = &song_names(wanted)[0];
        match select_best_lrclib_record(records, Some(name), wanted) {
            Some(Lyrics::Synced { lines, .. }) => format!("timed: {}", lines[0].text),
            Some(Lyrics::Plain { text, .. }) => format!("plain: {text}"),
            Some(Lyrics::Instrumental) => "instrumental".into(),
            _ => "nothing".into(),
        }
    }

    #[test]
    fn upload_titles_are_taken_apart() {
        assert_eq!(names("Король и Шут - Лесник | Клип 2023", "MA KHOV", None)[0], "Король и Шут / Лесник");
        assert_eq!(names("Ploho — Лиговский проспект (клип)", "Galstuchnik", None)[0], "Ploho / Лиговский проспект");
        assert_eq!(names("Bad Omens | Just Pretend | Live From Germany", "Veeps", None)[0], "Bad Omens / Just Pretend");
        assert_eq!(names("Duster - Inside Out [Vocal Cover]", "Toadpool", None)[0], "Duster / Inside Out");
        // The artist is in the title and is the channel as well.
        assert_eq!(names("Whirr - Leave", "Whirr", None), ["Whirr / Leave"]);
        assert_eq!(names("Лист До Друга", "Скрябін", None), ["Скрябін / Лист До Друга"]);
    }

    #[test]
    fn catalogue_songs_keep_their_artist() {
        assert_eq!(names("Hurt", "Nine Inch Nails - Topic", Some("The Downward Spiral")), ["Nine Inch Nails / Hurt"]);
        let both = names("Heroes - 2017 Remaster Edit", "David Bowie", Some("Heroes"));
        assert!(both.contains(&"David Bowie / Heroes".to_owned()), "{both:?}");
        assert!(both.iter().all(|n| n.starts_with("David Bowie")), "{both:?}");
    }

    #[test]
    fn similar_names_are_not_the_same_song() {
        let name = SongName { artist: "Whirr".into(), title: "Leave".into() };
        assert!(name.fits("Leave (Demo)", "Whirr"));
        assert!(name.fits("LEAVE", "whirr & Nothing"));
        assert!(!name.fits("Leave Me Alone", "Whirr"));
        assert!(!name.fits("Leave", "Whirring Machines"));
        let quotes = SongName { artist: "Скрябін".into(), title: "Прем’єра Ёлки".into() };
        assert!(quotes.fits("Прем'єра елки", "СКРЯБІН"));
    }

    #[test]
    fn timing_comes_from_a_recording_of_the_same_length() {
        let song = track("Zombie", "The Cranberries", Some("No Need to Argue"), Some(306));
        let studio = record("Zombie", "The Cranberries", 307.0, true);
        let other = record("Zombie", "Bad Wolves", 306.0, true);
        let long = record("Zombie", "The Cranberries", 322.0, true);
        assert_eq!(pick(&[other.clone(), long.clone(), studio], &song), "timed: Zombie at 307");
        // A bit longer is still better than no timing, the song of somebody else is not.
        assert_eq!(pick(&[other.clone(), long.clone()], &song), "timed: Zombie at 322");
        assert_eq!(pick(&[other], &song), "nothing");
        // A concert goes at its own speed: words yes, timing no.
        let concert = track("The Cranberries - Zombie (Live)", "Alt Vault", None, Some(306));
        assert_eq!(pick(&[long], &concert), "plain: words of Zombie at 322");
    }

    #[test]
    fn far_too_long_recordings_still_lend_their_words() {
        let song = track("Leave", "Whirr", Some("Sway"), Some(200));
        assert_eq!(pick(&[record("Leave", "Whirr", 300.0, true)], &song), "plain: words of Leave at 300");
        let only_timed = LrcLibRecord { plain_lyrics: None, ..record("Leave", "Whirr", 300.0, true) };
        assert_eq!(pick(&[only_timed], &song), "plain: Leave at 300");
    }

    #[test]
    fn an_artist_in_another_alphabet_needs_the_same_length() {
        let song = track("Тишина", "Molchat Doma", Some("Этажи"), Some(200));
        assert_eq!(pick(&[record("Тишина", "Молчат Дома", 201.0, true)], &song), "timed: Тишина at 201");
        assert_eq!(pick(&[record("Тишина", "Молчат Дома", 260.0, true)], &song), "nothing");
        assert_eq!(pick(&[record("Тишина", "Somebody Else", 200.0, true)], &song), "nothing");
    }

    #[test]
    fn an_unknown_length_trusts_the_title() {
        assert!(timing_fits(None, "Leave"));
        assert!(!timing_fits(None, "Leave (Slowed + Reverb)"));
        assert!(timing_fits(Some(3.0), "Leave (Live)"));
        assert!(!timing_fits(Some(15.0), "Leave (Live)"));
        assert!(!timing_fits(Some(40.0), "Leave"));
    }

    #[test]
    fn a_busy_service_is_asked_again_as_late_as_it_wants() {
        assert_eq!(retry_wait(Some("3"), 0.0), Duration::from_secs(3));
        assert_eq!(retry_wait(None, 0.0), Duration::from_secs(1));
        assert_eq!(retry_wait(Some("soon"), 0.0), Duration::from_secs(1));
        assert!((retry_wait(Some("1"), 1.0).as_secs_f32() - 1.3).abs() < 0.01);
        assert_eq!(retry_wait(Some("86400"), 1.0), LRCLIB_MAX_WAIT);
    }
}
