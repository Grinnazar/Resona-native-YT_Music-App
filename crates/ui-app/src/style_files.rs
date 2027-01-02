//! The large files of the styles: models, places and sheets of cut-outs.
//!
//! They are not part of the program. Each style has its packs, which `tools/styles` puts on GitHub, and
//! the app fetches them when a style is chosen for the first time. `assets/styles.json` is built into the
//! app and says what belongs into every pack, so nothing that was damaged or swapped is ever read.
//!
//! Up to version 1.2.2 the same files were inside the program. Whoever updates from there still has
//! them on the disk, so [`start`] takes them out of the old program before that is deleted.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use serde::Deserialize;
use tokio::runtime::Handle;

use crate::progress_bar::ProgressGenre;
use crate::updater::{Sha256, CURRENT_VERSION, REPO_NAME, REPO_OWNER};

/// The release on GitHub that holds the packs of all versions.
const RELEASE: &str = "styles";
/// A download that failed is tried again after this, if the style is still wanted.
const PATIENCE: Duration = Duration::from_secs(60);

/// One file of a style.
#[derive(Deserialize)]
struct Part {
    name: String,
    bytes: usize,
    sha256: String,
    /// Its first bytes.
    head: String,
}

/// One download: its parts one after the other.
#[derive(Deserialize)]
struct Pack {
    name: String,
    /// The name on GitHub and on the disk. It changes with the content.
    file: String,
    bytes: u64,
    sha256: String,
    parts: Vec<Part>,
}

#[derive(Debug, Clone, PartialEq)]
enum State {
    Here,
    Missing,
    /// Somebody looks for it in an old program.
    Moving,
    Coming(u64),
    Failed(Instant, String),
}

/// How a style is doing.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Here,
    /// Has to be downloaded; so many bytes.
    Missing(u64),
    /// On its way, from 0 to 1.
    Coming(f32),
    Failed(String),
}

struct Store {
    packs: Vec<Pack>,
    /// Where the downloads are kept.
    dir: PathBuf,
    /// The folder with the single files, when the app runs from its source code.
    source: Option<PathBuf>,
    /// Where the downloads come from.
    url: String,
    states: Mutex<Vec<State>>,
    runtime: OnceLock<Handle>,
    window: OnceLock<egui::Context>,
}

fn store() -> &'static Store {
    static STORE: OnceLock<Store> = OnceLock::new();
    STORE.get_or_init(Store::open)
}

/// The packs that a style needs for its full-screen story and for its progress bar.
fn needs(genre: ProgressGenre, story: bool, bar: bool) -> impl Iterator<Item = &'static str> {
    let (of_story, of_bar) = match genre {
        ProgressGenre::SynthwaveRetro => (Some("neon"), Some("neon-bar")),
        ProgressGenre::MetalHardRock => (None, Some("paper-bar")),
        ProgressGenre::CinematicScore => (None, Some("stars-bar")),
        _ => (None, None),
    };
    of_story.filter(|_| story).into_iter().chain(of_bar.filter(|_| bar))
}

/// Call once at the start, with the program that was replaced by this one if it could still be opened.
pub fn start(runtime: Handle, old: Option<File>) {
    let store = store();
    let _ = store.runtime.set(runtime);
    let moving = {
        let mut states = store.states();
        for s in states.iter_mut().filter(|s| **s == State::Missing) {
            *s = State::Moving;
        }
        states.contains(&State::Moving)
    };
    let work = move || {
        if moving {
            store.move_in(old, crate::install::older_programs());
        }
        if store.source.is_none() {
            tidy(&store.dir, &store.packs);
        }
        crate::updater::remove_old_program();
        store.wake();
    };
    if let Err(err) = std::thread::Builder::new().name("resona-styles".into()).spawn(work) {
        tracing::warn!("no thread to look after the style files: {err}");
        for s in store.states().iter_mut().filter(|s| **s == State::Moving) {
            *s = State::Missing;
        }
    }
}

/// The window that wants to know when a style has arrived.
pub fn watch(ctx: &egui::Context) {
    let _ = store().window.set(ctx.clone());
}

/// A file of a style, such as `neon/cat.nm`.
pub fn read(name: &str) -> Result<Vec<u8>, String> {
    store().read(name)
}

/// Whether everything is here that the style needs.
pub fn ready(genre: ProgressGenre, story: bool, bar: bool) -> bool {
    let store = store();
    let mut needs = needs(genre, story, bar).peekable();
    needs.peek().is_none() || {
        let states = store.states();
        needs.all(|n| store.index(n).is_some_and(|i| states[i] == State::Here))
    }
}

pub fn status(genre: ProgressGenre, story: bool, bar: bool) -> Status {
    store().status(needs(genre, story, bar))
}

/// Fetches what the style needs and is not here yet. Cheap enough to ask in every frame.
pub fn want(genre: ProgressGenre, story: bool, bar: bool) {
    let store = store();
    for name in needs(genre, story, bar) {
        store.fetch(name, false);
    }
}

/// The same after a click: a failed download is tried again at once.
pub fn insist(genre: ProgressGenre, story: bool, bar: bool) {
    let store = store();
    for name in needs(genre, story, bar) {
        store.fetch(name, true);
    }
}

/// Bytes of all downloads on this computer.
pub fn kept() -> u64 {
    let store = store();
    if store.source.is_some() {
        return 0;
    }
    store.packs.iter().zip(store.states().iter()).filter(|(_, s)| **s == State::Here).map(|(p, _)| p.bytes).sum()
}

/// Deletes the downloads.
pub fn forget() {
    let store = store();
    if store.source.is_some() {
        return;
    }
    for (pack, state) in store.packs.iter().zip(store.states().iter_mut()) {
        if *state == State::Here {
            let _ = fs::remove_file(store.dir.join(&pack.file));
            *state = State::Missing;
        }
    }
}

/// Deletes the whole folder when the app is uninstalled.
pub fn uninstall() {
    if let Some(dir) = folder() {
        let _ = fs::remove_dir_all(&dir);
        // The folders around it go as well, if nothing else is in there.
        for around in dir.ancestors().skip(1).take(if cfg!(windows) { 2 } else { 1 }) {
            let _ = fs::remove_dir(around);
        }
    }
}

fn folder() -> Option<PathBuf> {
    directories::ProjectDirs::from("io", "resona", "resona").map(|d| d.data_local_dir().join("styles"))
}

/// The assets next to the source code this program was built from.
fn source() -> Option<PathBuf> {
    if cfg!(test) {
        return Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets"));
    }
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().skip(2).take(4).map(|d| d.join("assets")).find(|d| d.join("styles.json").is_file())
}

impl Store {
    fn open() -> Self {
        let other = std::env::var("RESONA_STYLES_URL").ok().filter(|u| !u.is_empty());
        let source = if other.is_some() { None } else { source() };
        let url = other.unwrap_or_else(|| format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/releases/download/{RELEASE}"));
        let dir = folder().unwrap_or_else(|| std::env::temp_dir().join("resona-styles"));
        Self::at(dir, source, url)
    }

    fn at(dir: PathBuf, source: Option<PathBuf>, url: String) -> Self {
        let packs: Vec<Pack> = serde_json::from_str(include_str!("../../../assets/styles.json")).unwrap_or_else(|e| {
            tracing::error!("the list of the style files cannot be read: {e}");
            Vec::new()
        });
        let states = packs
            .iter()
            .map(|p| match source.is_some() || fs::metadata(dir.join(&p.file)).is_ok_and(|m| m.len() == p.bytes) {
                true => State::Here,
                false => State::Missing,
            })
            .collect();
        Self { packs, dir, source, url, states: Mutex::new(states), runtime: OnceLock::new(), window: OnceLock::new() }
    }

    fn states(&self) -> MutexGuard<'_, Vec<State>> {
        self.states.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn set(&self, pack: usize, state: State) {
        self.states()[pack] = state;
        self.wake();
    }

    fn wake(&self) {
        if let Some(ctx) = self.window.get() {
            ctx.request_repaint();
        }
    }

    fn index(&self, name: &str) -> Option<usize> {
        self.packs.iter().position(|p| p.name == name)
    }

    fn status(&self, needs: impl Iterator<Item = &'static str>) -> Status {
        let states = self.states();
        let (mut all, mut got, mut missing, mut coming) = (0, 0, 0, false);
        for i in needs.filter_map(|n| self.index(n)) {
            let bytes = self.packs[i].bytes;
            all += bytes;
            match &states[i] {
                State::Here => got += bytes,
                State::Missing => missing += bytes,
                State::Moving => coming = true,
                State::Coming(n) => {
                    coming = true;
                    got += n;
                }
                State::Failed(_, why) => return Status::Failed(why.clone()),
            }
        }
        match (coming, missing) {
            (true, _) => Status::Coming(got as f32 / all.max(1) as f32),
            (false, 0) => Status::Here,
            (false, n) => Status::Missing(n),
        }
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        let (i, at) = self
            .packs
            .iter()
            .enumerate()
            .find_map(|(i, p)| p.parts.iter().position(|q| q.name == name).map(|at| (i, at)))
            .ok_or_else(|| format!("no pack has a file {name}"))?;
        let (pack, part) = (&self.packs[i], &self.packs[i].parts[at]);
        let data = match &self.source {
            Some(assets) => fs::read(assets.join(name)),
            None => {
                let from: usize = pack.parts[..at].iter().map(|p| p.bytes).sum();
                cut_out(&self.dir.join(&pack.file), from as u64, part.bytes)
            }
        };
        let data = data.map_err(|e| format!("{name}: {e}")).and_then(|d| match Sha256::of(&d) == part.sha256 {
            true => Ok(d),
            false if self.source.is_some() => Err(format!("{name} is not the one on the list, run tools/styles/pack.py")),
            false => Err(format!("{name} is damaged")),
        });
        if let Err(why) = &data {
            if self.source.is_some() {
                self.set(i, State::Failed(Instant::now(), why.clone()));
            } else {
                // It is fetched again when somebody wants it.
                let _ = fs::remove_file(self.dir.join(&pack.file));
                self.set(i, State::Missing);
            }
        }
        data
    }

    fn fetch(&'static self, name: &str, now: bool) {
        if self.source.is_some() {
            return;
        }
        let (Some(i), Some(runtime)) = (self.index(name), self.runtime.get()) else { return };
        {
            let mut states = self.states();
            match &states[i] {
                State::Missing => {}
                State::Failed(at, _) if now || at.elapsed() > PATIENCE => {}
                _ => return,
            }
            states[i] = State::Coming(0);
        }
        runtime.spawn(async move {
            let pack = &self.packs[i];
            let state = match self.download(i).await {
                Ok(()) => {
                    tracing::info!("{} is here", pack.file);
                    State::Here
                }
                Err(why) => {
                    tracing::warn!("{} could not be downloaded: {why}", pack.file);
                    State::Failed(Instant::now(), why)
                }
            };
            self.set(i, state);
        });
    }

    async fn download(&self, i: usize) -> Result<(), String> {
        let pack = &self.packs[i];
        let client = reqwest::Client::builder()
            .user_agent(format!("Resona/{CURRENT_VERSION}"))
            .connect_timeout(Duration::from_secs(15))
            .read_timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| e.to_string())?;
        let offline = |_| "No connection to GitHub".to_owned();
        let mut answer = client.get(format!("{}/{}", self.url, pack.file)).send().await.map_err(offline)?;
        if !answer.status().is_success() {
            return Err(format!("GitHub answered {}", answer.status()));
        }
        let mut file = Draft::new(&self.dir, &pack.file)?;
        let (mut sum, mut got, mut told) = (Sha256::new(), 0, 0);
        while let Some(piece) = answer.chunk().await.map_err(offline)? {
            got += piece.len() as u64;
            if got > pack.bytes {
                return Err("The file is too long".to_owned());
            }
            sum.update(&piece);
            file.write(&piece)?;
            if got - told > pack.bytes / 100 {
                told = got;
                self.set(i, State::Coming(got));
            }
        }
        if got != pack.bytes || sum.finalize_hex() != pack.sha256 {
            return Err("The file arrived damaged".to_owned());
        }
        file.finish()
    }

    /// Looks for the missing packs in everything older versions have left on this computer.
    fn move_in(&self, old: Option<File>, others: Vec<PathBuf>) {
        let wanted: Vec<usize> = self.states().iter().enumerate().filter(|(_, s)| **s == State::Moving).map(|(i, _)| i).collect();
        let mut finds: Vec<Vec<Option<Vec<u8>>>> = wanted.iter().map(|&i| self.packs[i].parts.iter().map(|_| None).collect()).collect();
        let complete = |finds: &[Vec<Option<Vec<u8>>>]| finds.iter().all(|f| f.iter().all(Option::is_some));
        let stale = packs_in(&self.dir).into_iter().filter(|f| !self.packs.iter().any(|p| f.ends_with(&p.file)));
        let files = old.into_iter().chain(stale.chain(others).filter_map(|p| File::open(p).ok()));
        for mut file in files {
            let mut content = Vec::new();
            if file.read_to_end(&mut content).is_err() {
                continue;
            }
            for (&i, found) in wanted.iter().zip(&mut finds) {
                for (part, slot) in self.packs[i].parts.iter().zip(found).filter(|(_, s)| s.is_none()) {
                    *slot = find(&content, part).map(<[u8]>::to_vec);
                }
            }
            if complete(&finds) {
                break;
            }
        }
        for (i, found) in wanted.into_iter().zip(finds) {
            let pack = &self.packs[i];
            let whole: Option<Vec<Vec<u8>>> = found.into_iter().collect();
            let kept = whole.map(|parts| {
                let mut file = Draft::new(&self.dir, &pack.file)?;
                parts.iter().try_for_each(|p| file.write(p))?;
                file.finish()
            });
            let state = match kept {
                Some(Ok(())) => {
                    tracing::info!("{} was taken over from the last version", pack.file);
                    State::Here
                }
                Some(Err(why)) => {
                    tracing::warn!("{} cannot be kept: {why}", pack.file);
                    State::Missing
                }
                None => State::Missing,
            };
            self.set(i, state);
        }
    }
}

/// Finds a part in a larger file.
fn find<'a>(content: &'a [u8], part: &Part) -> Option<&'a [u8]> {
    let head: Vec<u8> = (0..part.head.len() / 2).filter_map(|i| u8::from_str_radix(part.head.get(i * 2..i * 2 + 2)?, 16).ok()).collect();
    if head.len() < 16 {
        return None;
    }
    memchr::memmem::find_iter(content, &head).filter_map(|at| content.get(at..at + part.bytes)).find(|d| Sha256::of(d) == part.sha256)
}

fn cut_out(file: &Path, from: u64, bytes: usize) -> std::io::Result<Vec<u8>> {
    let mut file = File::open(file)?;
    file.seek(SeekFrom::Start(from))?;
    let mut data = vec![0; bytes];
    file.read_exact(&mut data)?;
    Ok(data)
}

/// All packs in the folder, also those of other versions.
fn packs_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(files) = fs::read_dir(dir) else { return Vec::new() };
    files.filter_map(|f| f.ok().map(|f| f.path())).filter(|p| p.extension().is_some_and(|e| e == "pack")).collect()
}

/// Deletes downloads that were cut off, and packs that have been replaced by newer ones.
fn tidy(dir: &Path, packs: &[Pack]) {
    let Ok(files) = fs::read_dir(dir) else { return };
    for file in files.filter_map(Result::ok) {
        let name = file.file_name().to_string_lossy().into_owned();
        // An old pack stays as long as the new one is not here: most of it may still be good.
        let replaced = name.strip_suffix(".pack").and_then(|n| n.rsplit_once('-')).is_some_and(|(kind, _)| {
            packs.iter().find(|p| p.name == kind).is_none_or(|p| p.file != name && dir.join(&p.file).is_file())
        });
        if replaced || name.ends_with(DRAFT) && !name.ends_with(&draft_end()) {
            let _ = fs::remove_file(file.path());
        }
    }
}

const DRAFT: &str = ".part";

fn draft_end() -> String {
    format!(".{}{DRAFT}", std::process::id())
}

/// A file that only gets its name once it is complete.
struct Draft {
    file: Option<File>,
    path: PathBuf,
    goal: PathBuf,
}

impl Draft {
    fn new(dir: &Path, name: &str) -> Result<Self, String> {
        fs::create_dir_all(dir).map_err(unwritten)?;
        let path = dir.join(format!("{name}{}", draft_end()));
        let file = File::create(&path).map_err(unwritten)?;
        Ok(Self { file: Some(file), path, goal: dir.join(name) })
    }

    fn write(&mut self, data: &[u8]) -> Result<(), String> {
        self.file.as_mut().map_or(Ok(()), |f| f.write_all(data)).map_err(unwritten)
    }

    fn finish(mut self) -> Result<(), String> {
        if let Some(file) = self.file.take() {
            file.sync_all().map_err(unwritten)?;
        }
        fs::rename(&self.path, &self.goal).map_err(unwritten)
    }
}

impl Drop for Draft {
    fn drop(&mut self) {
        drop(self.file.take());
        let _ = fs::remove_file(&self.path);
    }
}

fn unwritten(e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::StorageFull { "The disk is full".to_owned() } else { format!("Cannot save it: {e}") }
}

/// The size of a download, to read.
pub fn megabytes(bytes: u64) -> String {
    format!("{} MB", bytes.div_ceil(1_000_000))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own that is gone after the test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("resona-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn assets(name: &str) -> Vec<u8> {
        fs::read(source().unwrap().join(name)).unwrap()
    }

    #[test]
    fn the_list_matches_the_files() {
        let store = store();
        assert!(!store.packs.is_empty());
        for pack in &store.packs {
            let parts: Vec<Vec<u8>> = pack.parts.iter().map(|p| store.read(&p.name).unwrap_or_else(|e| panic!("{e}"))).collect();
            let whole = parts.concat();
            assert_eq!(whole.len() as u64, pack.bytes, "{}", pack.name);
            assert_eq!(Sha256::of(&whole), pack.sha256, "{}", pack.name);
            assert!(pack.file.contains(&pack.sha256[..12]), "{}", pack.file);
        }
        for genre in ProgressGenre::BARS {
            assert!(needs(genre, true, true).all(|n| store.index(n).is_some()), "{genre:?}");
        }
    }

    /// Whoever updates has the files inside the old program, somewhere.
    #[test]
    fn files_are_taken_out_of_an_old_program() {
        let dir = Folder::new("move");
        let store = Store::at(dir.0.join("styles"), None, String::new());
        let bar = store.index("stars-bar").unwrap();
        let other = store.index("paper-bar").unwrap();
        assert_eq!(store.status(["stars-bar"].into_iter()), Status::Missing(store.packs[bar].bytes));
        let mut program = vec![7; 4321];
        // Something that only begins like the file.
        program.extend(&assets("bars/stars.webp")[..64]);
        program.extend([1; 99]);
        program.extend(assets("bars/stars.webp"));
        program.extend([9; 1234]);
        let path = dir.0.join("resona.old");
        fs::write(&path, &program).unwrap();
        for s in store.states().iter_mut() {
            *s = State::Moving;
        }
        store.move_in(None, vec![path]);
        assert_eq!(store.states()[bar], State::Here);
        assert_eq!(store.states()[other], State::Missing);
        assert!(store.read("bars/stars.webp").unwrap() == assets("bars/stars.webp"));
        assert_eq!(packs_in(&store.dir).len(), 1);
    }

    #[test]
    fn damaged_and_old_files_are_thrown_away() {
        let dir = Folder::new("tidy");
        let first = Store::at(dir.0.clone(), None, String::new());
        let pack = &first.packs[first.index("stars-bar").unwrap()];
        let mut data = assets("bars/stars.webp");
        data[5000] ^= 1;
        fs::write(dir.0.join(&pack.file), &data).unwrap();
        fs::write(dir.0.join("stars-bar-000000000000.pack"), "old").unwrap();
        fs::write(dir.0.join("paper-bar-000000000000.pack"), "old, but nothing newer is here").unwrap();
        fs::write(dir.0.join("gone-000000000000.pack"), "a style that is no more").unwrap();
        fs::write(dir.0.join("neon.pack.1.part"), "cut off").unwrap();
        let store = Store::at(dir.0.clone(), None, String::new());
        assert_eq!(store.status(["stars-bar"].into_iter()), Status::Here);
        tidy(&store.dir, &store.packs);
        let mut left: Vec<String> = fs::read_dir(&dir.0).unwrap().map(|f| f.unwrap().file_name().to_string_lossy().into_owned()).collect();
        left.sort();
        assert_eq!(left, ["paper-bar-000000000000.pack".to_owned(), pack.file.clone()]);
        assert!(store.read("bars/stars.webp").is_err());
        assert_eq!(store.status(["stars-bar"].into_iter()), Status::Missing(pack.bytes));
        assert!(!dir.0.join(&pack.file).exists());
    }

    /// Serves one file the way GitHub does, and checks that it arrives.
    #[test]
    fn a_pack_is_downloaded_and_checked() {
        use std::io::{BufRead, BufReader};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (good, mut bad) = (assets("bars/stars.webp"), assets("bars/stars.webp"));
        *bad.last_mut().unwrap() ^= 1;
        std::thread::spawn(move || {
            for body in [bad, good] {
                let (mut stream, _) = listener.accept().unwrap();
                let lines = BufReader::new(stream.try_clone().unwrap()).lines();
                assert!(lines.map_while(Result::ok).take_while(|l| !l.is_empty()).count() > 0);
                write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
                stream.write_all(&body).unwrap();
            }
        });
        let dir = Folder::new("fetch");
        let store: &'static Store = Box::leak(Box::new(Store::at(dir.0.clone(), None, url)));
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        store.runtime.set(runtime.handle().clone()).unwrap();
        let wait = || {
            let from = Instant::now();
            while matches!(store.status(["stars-bar"].into_iter()), Status::Coming(_)) {
                assert!(from.elapsed() < Duration::from_secs(20));
                std::thread::sleep(Duration::from_millis(5));
            }
            store.status(["stars-bar"].into_iter())
        };
        store.fetch("stars-bar", false);
        assert!(matches!(wait(), Status::Failed(_)));
        assert!(fs::read_dir(&dir.0).unwrap().next().is_none(), "the damaged file was kept");
        // It does not ask again and again by itself.
        store.fetch("stars-bar", false);
        assert!(matches!(wait(), Status::Failed(_)));
        store.fetch("stars-bar", true);
        assert_eq!(wait(), Status::Here);
        assert!(store.read("bars/stars.webp").is_ok());
    }
}
