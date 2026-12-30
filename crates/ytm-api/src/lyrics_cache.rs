//! Lyrics that were found once stay found: one small file per song, so they are there at once, without
//! a network, and also on a day when a lyrics service is slow.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use directories::ProjectDirs;
use tracing::debug;
use ytm_core::Lyrics;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
/// Timed lyrics are as good as it gets.
const TIMED_FOR: Duration = Duration::from_secs(90 * DAY.as_secs());
/// Somebody may add the timing later, so these are looked up again soon.
const UNTIMED_FOR: Duration = Duration::from_secs(3 * DAY.as_secs());
const MAX_FILES: usize = 1500;

fn folder() -> Option<PathBuf> {
    ProjectDirs::from("io", "resona", "resona").map(|dirs| dirs.cache_dir().join("lyrics"))
}

fn file_in(folder: &Path, video_id: &str) -> Option<PathBuf> {
    let safe = !video_id.is_empty() && video_id.len() <= 64 && video_id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    safe.then(|| folder.join(format!("{video_id}.json")))
}

pub async fn load(video_id: &str) -> Option<Lyrics> {
    let path = file_in(&folder()?, video_id)?;
    tokio::task::spawn_blocking(move || load_from(&path)).await.ok()?
}

pub async fn save(video_id: &str, lyrics: &Lyrics) {
    let Some((folder, path)) = folder().and_then(|f| Some((f.clone(), file_in(&f, video_id)?))) else {
        return;
    };
    let lyrics = lyrics.clone();
    let done = tokio::task::spawn_blocking(move || save_to(&folder, &path, &lyrics)).await;
    if let Ok(Err(err)) = done {
        debug!(error = %err, "lyrics were not kept on disk");
    }
}

fn load_from(path: &Path) -> Option<Lyrics> {
    let age = SystemTime::now().duration_since(fs::metadata(path).ok()?.modified().ok()?).unwrap_or_default();
    let lyrics: Lyrics = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
    (age <= keep_for(&lyrics)?).then_some(lyrics)
}

/// `None` for "nobody has them", which is worth asking again every time.
fn keep_for(lyrics: &Lyrics) -> Option<Duration> {
    match lyrics {
        Lyrics::Synced { .. } => Some(TIMED_FOR),
        Lyrics::Plain { .. } | Lyrics::Instrumental => Some(UNTIMED_FOR),
        Lyrics::Unavailable => None,
    }
}

fn save_to(folder: &Path, path: &Path, lyrics: &Lyrics) -> std::io::Result<()> {
    if keep_for(lyrics).is_none() {
        return Ok(());
    }
    fs::create_dir_all(folder)?;
    let part = path.with_extension("part");
    fs::write(&part, serde_json::to_vec(lyrics)?)?;
    fs::rename(&part, path)?;
    drop_oldest(folder, MAX_FILES)
}

/// Keeps the folder small. Goes a bit below the limit, so it does not run for every song.
fn drop_oldest(folder: &Path, max: usize) -> std::io::Result<()> {
    let mut files: Vec<(SystemTime, PathBuf)> = fs::read_dir(folder)?
        .flatten()
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    if files.len() <= max {
        return Ok(());
    }
    files.sort();
    for (_, path) in files.iter().take(files.len() - max * 9 / 10) {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ytm_core::{LyricLine, LyricsSource};

    fn timed() -> Lyrics {
        let line = LyricLine { start_ms: 0, end_ms: 900, text: "Привіт".into() };
        Lyrics::Synced { lines: vec![line], source: LyricsSource::LrcLib }
    }

    fn test_folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("resona-lyrics-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn found_lyrics_come_back_and_misses_are_not_kept() {
        let dir = test_folder("roundtrip");
        let path = file_in(&dir, "abc_DEF-123").unwrap();
        save_to(&dir, &path, &timed()).unwrap();
        assert_eq!(load_from(&path), Some(timed()));

        let miss = file_in(&dir, "missing").unwrap();
        save_to(&dir, &miss, &Lyrics::Unavailable).unwrap();
        assert!(!miss.exists());
        assert_eq!(file_in(&dir, "../session"), None);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn words_without_timing_are_looked_up_again_after_a_few_days() {
        let dir = test_folder("age");
        let plain = Lyrics::Plain { text: "la la".into(), source: LyricsSource::LrcLib };
        for (id, lyrics, still_there) in [("plain", plain, false), ("timed", timed(), true)] {
            let path = file_in(&dir, id).unwrap();
            save_to(&dir, &path, &lyrics).unwrap();
            fs::File::options().write(true).open(&path).unwrap().set_modified(SystemTime::now() - 5 * DAY).unwrap();
            assert_eq!(load_from(&path).is_some(), still_there, "{id}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_folder_does_not_grow_for_ever() {
        let dir = test_folder("prune");
        for i in 0..12 {
            let path = file_in(&dir, &format!("song{i}")).unwrap();
            save_to(&dir, &path, &timed()).unwrap();
            fs::File::options().write(true).open(&path).unwrap().set_modified(SystemTime::now() - DAY * (12 - i)).unwrap();
        }
        drop_oldest(&dir, 10).unwrap();
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 9);
        assert!(!dir.join("song0.json").exists() && dir.join("song11.json").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
