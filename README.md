<p align="center">
  <img src="assets/icons/resona.svg" alt="Resona" width="96" height="96" />
</p>

# Resona

**Resona** is a pure-Rust native desktop player for YouTube Music (`eframe`/`egui` + `symphonia` + `reqwest`/`rustls`) built for **Windows 10/11** and **Linux / Fedora**. Designed for instant startup, low RAM footprint, and **0.00% idle/minimized CPU overhead while gaming (e.g., CS2)** — with zero Electron, Chromium, WebView2, or C media library bloat.

---

## Install as an App

### Windows 10/11 (Download and Double-Click — Recommended)

1. Download [`resona-windows-x86_64.exe`](https://github.com/Grinnazar/yt-music-fast/releases/latest/download/resona-windows-x86_64.exe).
2. Double-click it. It is the whole app in one file, nothing has to be installed first.
3. If Windows shows a blue "Windows protected your PC" box, click **More info → Run anyway**. The file is not signed with a paid certificate.

For a Start Menu and Desktop shortcut, press **Install** in **Settings → App** (the card of the first start offers it too).

### Windows 10/11 (One-Line App Install)

Or open PowerShell and run:

```powershell
irm https://github.com/Grinnazar/yt-music-fast/releases/latest/download/install-windows.ps1 | iex
```

What it does:
- Downloads `resona-windows-x86_64.exe` and strictly verifies its SHA-256 hash against `SHA256SUMS.txt`.
- Installs Resona into `%LOCALAPPDATA%\Resona\resona.exe` (100% standalone, zero external DLLs).
- Creates **Start Menu** and **Desktop** shortcuts with the embedded Resona icon.
- Registers Resona in **Windows Installed Apps** (*Add or Remove Programs*) with clean uninstall support, and launches Resona immediately.

### Linux / Fedora (One-Line App Install — Recommended for 1-Click In-App Updates)

```bash
curl -fsSL https://github.com/Grinnazar/yt-music-fast/releases/latest/download/install-linux.sh | bash
```

What it does:
- Downloads `resona-linux-x86_64`, strictly verifies its SHA-256 hash against `SHA256SUMS.txt`, and installs to `~/.local/bin/resona` (no `sudo` required).
- Registers the Resona SVG/PNG icons and `~/.local/share/applications/resona.desktop` so Resona appears in your desktop Applications menu with its native icon and Wayland `StartupWMClass=resona`.
- Because it lives in your user directory, Resona can perform **instant 1-click self-updates** directly inside the app.

### Fedora Native `.rpm` Package

Download `resona-2.0.0-1.fc45.x86_64.rpm` from [GitHub Releases](https://github.com/Grinnazar/yt-music-fast/releases/latest) and install with DNF:

```bash
sudo dnf install ./resona-2.0.0-1.fc45.x86_64.rpm
```

Installs `/usr/bin/resona`, `/usr/share/applications/resona.desktop`, and `hicolor` SVG/PNG icons system-wide.

### Updating & Uninstalling

- **1-Click In-App Updates:** Resona quietly checks GitHub Releases on startup and whenever you press **Check for updates** in **Settings → About**. When a new version is available, click the blinking **`Update to X.Y.Z`** key (larger for bigger updates) to stream-download with live progress, verify the SHA-256 checksum, atomically replace the binary, and relaunch automatically. (If installed system-wide via `.rpm`, Resona detects the read-only system directory and points you to the release page / package manager.)
- **Updating from 1.2.2 or older:** the files of the Neon style used to be inside the program. The new version takes them out of the old one before it deletes it, so nothing has to be downloaded again and nothing is left behind.
- **Portable Binary -> App Registration:** If you launch a standalone downloaded binary directly, Resona offers to install itself at the first start and in **Settings → App** (or run `resona --install`) to register it into your OS app launcher.
- **Uninstalling:** Run `resona --uninstall` on Linux or Windows (or remove **Resona** from Windows **Settings → Apps → Installed apps**).

---

## Highlights & Architecture

- **Zero Browser Engine Overhead**: Native GPU-accelerated `eframe`/`egui` UI instead of Electron/Chromium (~120 MiB PSS live on Fedora 45 vs. 300–600 MiB for Electron clients, and **0.00% settled idle/minimized CPU**).
- **Dynamic Album-Art Colors + 10 Theme Styles**:
  - 36-bin HSL album-art extraction adapts canvas, surfaces, ambient glows, buttons, and scrub/karaoke accents to the playing cover — including true **Pitch Black** monochrome palettes for black/dark covers and **Graphite Platinum** for light/silver covers, all WCAG-contrast checked.
  - **Paint the room**: **Settings → Look** offers **10 room colours**: `Match the cover`, `Blackout` (real black for OLED), `Graphite`, `Cherry`, `Blueberry`, `Mint`, `Honey`, `Grape`, `Bubblegum` and `Lagoon` (saved to `settings.json`; choices made in older versions carry over).
  - Smooth 400 ms ease-out transitions that halt repaints completely once settled or minimized.
- **Settings (`Ctrl+,`) in six tabs**:
  - **Look** starts with one big knob: `Saver` (nothing moves, the default), `Balanced` (everything on except the style) and `Beautiful` (everything on). The same thing is a fader in the sidebar. Below it: the **style**, the room colour, a switch for each effect, the **resolution** (`Auto`, `540p` to `1440p`, `Full`) and the **most pictures per second** (`Auto`, `20`, `30`, `60`) of the 3D scenes, and the size of the interface from `85%` to `150%` (also `Ctrl++` / `Ctrl+-` / `Ctrl+0`).
  - **Sound**: quality (`Auto` / `High` / `Normal`), output device, similar songs after the list ends, remembered volume. **App**: tray, start with the computer, Explore country, limit for liked songs, install. **Account**: sign-in, cover memory, style files, settings folder. **Shortcuts** and **About** (updates, versions, fonts).
  - All preferences persist cleanly to `settings.json` with automatic backward compatibility.
- **On-Demand System Tray, Single-Instance Wakeup & Background Playback**:
  - Pure-Rust D-Bus `StatusNotifierItem` (`ksni`) on Linux and native Win32 notification area (`tray-icon`) on Windows — zero GTK or C system library requirements.
  - **On-demand tray icon**: no tray icon is shown while the window is open or minimized. When close-to-tray is enabled, clicking **Close** hides Resona into the tray while music, radio continuation, and OS media controls keep running with **0.00% hidden UI CPU**; restoring via the tray icon, `"Show Resona"`, dock/Alt+Tab, or relaunch removes the tray icon immediately.
  - Left-click / activate restores and focuses Resona immediately; right-click provides live track status, Show Resona, Play/Pause, Next, Previous, and Quit Resona (or press `Ctrl+Q` anytime for a full exit).
  - **Single-Instance Lock & Foreground Activation**: Launching Resona again from your desktop launcher, shortcut, or terminal wakes and focuses the already-running window/tray instance via local IPC (Unix domain socket on Linux; Windows named pipe + mutex on Windows) instead of spawning duplicate processes.
- **Redesigned Explore / Discover**:
  - Distinct discovery layout featuring a **Shuffle** button, colored **Mood & Genre** chip strip (with expandable `All (N)` view), **Featured Spotlight** hero card, responsive 2-column quick-pick track grid, and curated shelves — while keeping **Home** untouched.
  - Automatically uses your YouTube Music IP/account region (with an optional **Explore region** override in Settings).
  - Auto-rolls a fresh mix on entering Explore or clicking Shuffle (preserving history on Back/Forward): ~70% rotating genres/moods & new releases, ~30% fresh Liked Songs radio picks (excluding already-liked tracks) when signed in, plus occasional local (~20%) and rare global (~5%) charts — backed by persistent deduplication (`explore_history.json`).
- **Live Per-App Sound Output Switcher**:
  - Switch Resona's audio output directly from the floating output popover next to **Volume** in the bottom player bar (mirrored in **Settings → Sound**) without changing the OS default device for other apps.
  - Powered by runtime `libpulse.so.0` on Linux (PipeWire / PulseAudio) and `cpal` WASAPI on Windows. Remembered across restarts, with automatic fallback to **System Default** if a device disconnects (keeping your saved preference intact so wireless headsets reconnect when available).
- **Full-Screen Song Artwork Overlay**:
  - Click the bottom player-bar artwork or Karaoke focus-card cover to open an opaque full-window artwork showcase with on-demand high-resolution cover art (2-slot `1024×1024` LRU cache with instant cached-thumbnail preview), tinted glows, minimal title/clickable artists/album, compact scrub bar, and transport/like controls. Dismiss with `Esc`, the top-right close button, or a backdrop click.
  - The whole window belongs to the show: only a slim bar with the song, the keys, the progress and the sound is there. **Show controls** (top right, or `H`) brings back the large cover, title and keys. Resona remembers the choice.
- **Focused Playing, QoL & Music-Reactive Animations**:
  - **Interface animations**: live 3-bar organic playing equalizer, smooth sub-millisecond scrub-bar interpolation, subtle artwork & karaoke breathing accents, smooth album-art fade-ins, tactile hover/press feedback, like pulse, and crisp view/toast transitions.
  - **Opt-in Music-Reactive Animations**: **Settings → Look → Dance with the music** (off by default) with **Subtle**, **Dynamic**, and **Vivid** intensity levels driven by a lock-free, zero-allocation PCM analyzer — powering live reactive EQ bars, pulsing artwork aura/scale, ambient canvas wash, expanding peak/drop ripple rings, and an elevated symmetric spectrum + orbiting sparks in the full-screen artwork and Karaoke views (`Dynamic` / `Vivid`).
  - **Strictly focus-gated**: continuous playback and reactive repaints pause immediately to zero continuous repaints whenever unfocused, minimized/hidden in tray, paused, muted, or disabled in Settings.
- **Styles (Paper, Neon, Stars, Pixel, Goth)**:
  - One choice in **Settings → Look → Style**, or with the **Style** key in the corner of the full screen (`S`): `Plain`, `Fits the song`, or one style for every song. It sets what the full screen shows and, with **On the progress bar too**, the slider at the bottom. Plain by default.
  - The large files of Neon (17 MB) and the progress bars of Paper and Stars (1.4 MB together) are not part of the program. They come from the [`styles`](https://github.com/Grinnazar/yt-music-fast/releases/tag/styles) release of this repository the first time you choose such a style, are checked with SHA-256 and kept on the computer. **Settings → Account** shows their size and deletes them. See [`tools/styles`](tools/styles/README.md).
- **Animated Progress Bar (5 styles, one for every full-screen story)**:
  - Each bar is a small piece of its story, and the song's progress is the way through it:
    - **Paper** (rock, metal): the warrior runs through a village, a forest, snow and burning land to the temple at the end. The road ahead lies folded flat and jumps up to the beat as he runs past. He gets better gear on the way and fights when it gets loud.
    - **Neon** (synthwave, electronic): a car drives down a wet street at night. Behind it the signs of the town flicker on, each one plays its own part of the music, and the road mirrors them.
    - **Stars** (film music, orchestra): the wanderer gallops on the star horse along five shining lines. Behind them a printed night comes through, and the star animals in the sky light up one after the other.
    - **Pixel** (chiptune, games): a ship sails from a pink morning through a red evening into the night, to the lighthouse at the end of the song.
    - **Goth** (goth, darkwave): the girl with the lantern walks through the foggy graveyard.
  - Every song gets its own mix of places, people and events. Songs of other families keep the plain slider, unless you choose one bar for everything.
  - It listens closely while it is on screen: 32 frequency bands, the 88 piano notes, the waveform, kicks, snares and drops.
  - A frame costs well under a millisecond of CPU time. Nothing is computed while the window is in the background, minimized or the song is paused, and the `Subtle` animation level draws a third fewer frames.
  - The scenes (`crates/ui-app/src/progress_bar/scene` and `styles`) work at any size and know nothing about the bar around them. Their pictures are made by scripts (`tools/bars`).
- **Paper Story (full-screen artwork, for rock & metal)**:
  - A warrior wakes up on a lost battlefield with nothing left, and sets out for the top of a mountain. The whole world is a pop-up book: layers of cut, torn and folded paper, lit by one large lamp, with real soft shadows between them.
  - Every play of a song tells another tale. He can be a knight, a berserker, an assassin, a ranger, or a mage of fire, ice or storm. There are 45 events, 15 kinds of country, nine colour schemes, four seasons, day and night, rain and thunder. The first people he meets are villagers. After that it can be wolves, bandits, a blacksmith, a rope bridge, a mine with or without a torch, a giant spider, a golem, a griffin, a job as a carpenter, or a quiet meal by the fire.
  - Whatever he gets through makes him stronger: boots, legs, sleeves, chest, shoulders, helmet, cape and weapon, each in several qualities and made for what he is.
  - He may find companions. Some go with him to the end, some leave, and one may betray him. Sometimes he stays alone.
  - On the top waits a dragon, a treasure, a princess, a riddle, a rival, a throne, his peace of mind, or nothing at all. About every tenth song is not quite so serious.
  - The song is the clock. Fights belong to the loud parts and the deciding blow lands on the loudest second, he rests when it is quiet, and kicks, snares, bass and drops move flames, steps, shock waves, lightning and the layers of the frame.
  - It is one long road. He runs every step of it, and the next country grows out of the ground in front of him, so he is never suddenly somewhere else.
  - It ships nothing but code (`crates/ui-app/src/tale/saga`). It needs OpenGL 3.1 or OpenGL ES 3 and runs only while the overlay is open and focused. When a computer cannot keep up with 60 pictures per second, it runs at an even 45 instead.
- **Neon, Pixel, Goth & Star Stories (full-screen artwork, for synthwave, chiptune, goth and film music)**:
  - Every play of a song tells another story, in the world of its progress bar. The song's loudness is measured first and cut into chapters, so calm parts, wild parts and the biggest moment each get a scene that fits, and the big moment of the scene lands on the big moment of the song.
  - **Pixel, the voyage**: a captain and his cat bring a flame across the sea to a dark lighthouse. On the way they fish, sail through storms, meet pirates, mermaids, a kraken, whales, ghost ships, icebergs and glowing jellyfish. The lights they win on the way hang on the ship and light the lighthouse in the end.
  - **Goth, the night**: a girl with a lantern walks through a foggy graveyard in PS1 look. She opens the old gate, lights candles, dances with the dead, crosses the lake, rides with the headless horseman, flies on a raven, plays with Death, and what she wakes up stays awake until the dawn.
  - **Stars, the star carrier**: a star falls on the hills, a small wanderer puts it into a lantern and carries it through a world drawn like an ink print: snow under an aurora, a willow lake with giant koi, a round courtyard at night, a canal town where a whale swims through the sky, a ride above the clouds, a storm with a dragon, hills that turn like a record. A fox, a deer, an owl, a horse and other star animals join in and stay in the sky as constellations for the rest of the song. The biggest moment is a giant hunter who shoots the black sun, or a black hole that swallows the land; at the end the star is planted and grows into a tree.
  - **Laser, the neon quarter**: a story without a hero, about one night in one part of a town. It begins when the lights of a small street come on, sign by sign. It ends in the same street in the morning: the signs go out again, every beat brings a swallow that sits down on the power lines like a note on a staff, and the stripes of the rising sun are an equaliser. In between it goes to a bath house where cats hunt neon koi, to a wall whose neon cat gets up and walks away, into the last train with somebody asleep on the seat, over a crossing where a hundred umbrellas dance in rings, between the towers, down a road of loudspeakers, through a corridor of stone blocks that turns over with every drop, and to the bottom of the sea the town dreams of, where plankton lights up as every kick runs through the water. The biggest moment is a power surge that calls a whale of light, a laser show over the roofs with drones that draw animals, or the whole crossing.
    - It is real 3D: the places and animals were modelled and lit in Blender. Every lamp group of a place was lit on its own, so the music really plays the lamps: the walls, the wet asphalt and the fur of the cats change with them. Bands, single notes, kicks, snares and drops move signs, water, loudspeakers, straps, umbrellas and fish.
    - One place becomes the next in seven ways, and both go on living while it happens: through a shop window, a puddle or an umbrella, as rings of a record, as neon outlines, drawn by a laser, in the dark, or as a broken picture.
  - Things that happen stay for the rest of the song and are new in the next one. Guests, weather, order and camera change every time.
  - Told on a thread of their own, only while the overlay is open and focused, and gone from memory when it closes (`crates/ui-app/src/tale`). Pixel and Goth are drawn in software at about 270 lines; Stars writes a list of ink marks that the graphics card prints as sharp as the screen is (`tale/heavens`). These three ship nothing but code. The neon quarter (`tale/neon`) has 16 MB of models and baked light that are downloaded once, needs OpenGL 3.1 or OpenGL ES 3, measures how long the graphics card takes and draws fewer pixels when that is too long. Its art is made by scripts (`tools/neon-art`), with surfaces from [Poly Haven](https://polyhaven.com) (CC0). 60 pictures per second on `Vivid`, 30 on `Dynamic`, 20 on `Subtle`.
- **Clickable Artist Pages**:
  - Click any artist link (Player Bar, Karaoke stage, Discover, Search, Liked Songs, Playlists/Albums, Queue) to open full YouTube Music Artist pages with hero banners, subscriber counts, expandable bio, **Top Songs** (*See all songs*), **Albums**, **Singles & EPs**, and **Fans Might Also Like**.
- **Interactive UI Polish**:
  - Unclipped foreground scrub-bar thumb with floating timestamp preview pill, per-card album-color hover glows, right-click track context menus (`Play now`, `Play next`, `Add to queue`, `Go to artist`), and Back/Forward history (`Alt+Left` / `Alt+Right`, mouse side buttons).
- **Bounded 8 MiB Sliding-Window Audio Engine & Instant Playback**:
  - Direct MP4/AAC stream resolution via YouTube InnerTube (`VISIONOS` primary with mid-file Range verification and `IOS`/`ANDROID_VR` fallback), a persistent warm `boa_engine` JS cipher worker + disk cache, proactive startup warming & next-track stream prefetching, and pure-Rust `symphonia` decoding.
  - Streams audio with progressive chunk-0 playback start in 256 KiB HTTP `Range` chunks inside a strictly bounded **32-slot (8 MiB max) LRU cache** with a pinned 64 KiB header prefix for instant seeking and automatic HTTP 403/410 URL refresh.
  - Native audio output with warm device reuse across track switches: runtime `dlopen` of `libpulse-simple.so.0` (PipeWire / PulseAudio, ALSA fallback) on Linux; native `cpal` WASAPI with automatic resampling on Windows.
- **Live Karaoke Synchronized Lyrics**:
  - Dual-source zero-API-key pipeline: YouTube Music timed lyrics (`ANDROID_MUSIC`) with automatic fallback to [LRCLIB](https://lrclib.net) synced LRC lyrics and plain-text fallback. Names of video uploads are cleaned up first, a busy source is asked again, and found lyrics are kept on disk (`~/.cache/resona/lyrics` on Linux).
  - Full-stage Karaoke view and side panel with smooth intra-line progress fill, auto-centering scroll, click-to-seek, and `±0.25s` timing offset controls.
- **Native OS Media Controls**: Pure-Rust MPRIS (`zbus`) on Linux and native Windows SMTC (`HWND`) on Windows 10/11 for hardware media keys and OS now-playing overlays.
- **Modular 5-Crate Workspace**:
  - `crates/ytm-core`: Shared domain models, errors, and `StreamResolver` trait.
  - `crates/ytm-api`: InnerTube API client, one-click isolated-browser Google sign-in + manual Cookie/cURL fallback + `SAPISIDHASH`, stream resolver, and dual-source lyrics.
  - `crates/audio-engine`: Bounded 8 MiB HTTP source, `symphonia` decoder, lock-free `rtrb` audio ring buffer, Linux/Windows audio output, and OS media controls.
  - `crates/ui-app`: Native desktop GUI, dynamic theming, bounded 64-slot thumbnail texture cache, pure-Rust SHA-256 GitHub updater, and native OS app registration.

---

## One-Click Google Sign-In & Privacy

Guest mode works immediately out of the box for **Discover / Explore**, **Search**, **Artist Pages**, **Radio Queue**, **Playback**, and **Live Karaoke Lyrics**.

To access **Liked Songs**, **Library Playlists**, and **Like / Dislike** ratings, press **Sign in with Google** at the first start, or **Sign in** in **Settings → Account** later:

1. **One-Click Browser Sign-In (Recommended):** Click **Continue in Chrome / Edge / Firefox** — Resona opens a clean, isolated temporary login window (supporting native & Flatpak Chrome/Edge/Brave/Chromium and Firefox on Linux and Windows). Sign in to your Google account as normal, and the window automatically closes, wipes its temporary profile, and connects your library.
2. **Manual Paste Fallback (Advanced):** Press **Sign in by hand** in the sign-in dialog if you prefer pasting a DevTools `Copy as cURL`, `Copy as fetch`, or `Cookie` header.

**Zero spyware / zero browser snooping guarantee:**
- Resona **never** accesses your personal browser profiles, saved passwords, browsing history, DPAPI blobs, or OS keyrings — one-click sign-in strictly uses a brand-new temporary directory created for that login and deleted immediately afterward.
- Your session is verified against `music.youtube.com/youtubei/v1/account/account_menu` and stored locally at your OS config directory (`session.json`, restricted to `0o700` dir / `0o600` file permissions on Unix; automatically migrates existing legacy `yt-music-fast` sessions).
- Network traffic is strictly limited to `music.youtube.com`, `www.youtube.com`, `googlevideo.com`, `lrclib.net`, YouTube thumbnail hosts, and `api.github.com` / `github.com` for release checks, updates and style files (plus loopback `127.0.0.1` CDP only while a Chromium login popup is open).
- Click **Sign out** in **Settings → Account** at any time to immediately clear memory and delete `session.json` from disk.

---

## Building & Auditing from Source

### Linux (native)

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release
# Output: target/release/resona
```

### Windows 10/11 (native MSVC)

With standard Rust (`x86_64-pc-windows-msvc` toolchain):

```powershell
cargo test --workspace
cargo build --release
# Output: target\release\resona.exe
```

### Cross-Compiling Windows Binary from Fedora Linux (`x86_64-pc-windows-gnullvm`)

Requires the `x86_64-pc-windows-gnullvm` Rust target and `llvm-mingw` in `PATH`:

```bash
rustup target add x86_64-pc-windows-gnullvm
cargo build --release --target x86_64-pc-windows-gnullvm
# Output: target/x86_64-pc-windows-gnullvm/release/resona.exe (with embedded resona.ico & VERSIONINFO)
```

### Files for a Release

`cargo build --profile dist` makes the smallest program (about 3 MB less than `--release`, but it takes longer). When a style file has changed, run `tools/styles/publish.sh` **before** the release, see [`tools/styles`](tools/styles/README.md).

### Live API Smoke Tests (Optional)

```bash
cargo test -p ytm-api -- --ignored --nocapture
```

---

## Keyboard Shortcuts

Active whenever no text field is focused:

| Shortcut | Action |
| --- | --- |
| `Space` | Play / Pause |
| `Left` / `Right` | Seek backward / forward 5 seconds |
| `Ctrl+Left` / `Ctrl+Right` | Previous / Next track |
| `Up` / `Down` | Volume up / down 5% |
| `M` | Mute / Unmute |
| `L` | Toggle Live Karaoke Lyrics view |
| `H` | Hide or show the controls in full screen |
| `S` | Change the style in full screen |
| `Q` | Toggle Up Next Queue drawer |
| `Alt+Left` / `Alt+Right` | Navigate Back / Forward through page history |
| `Tab` | Hide or show the menu |
| `Shift+Tab`, then `Tab` | Walk over the buttons, `Enter` presses one |
| `Ctrl+F` | Focus Search bar (works from anywhere) |
| `Ctrl+,` | Open Settings (works from anywhere) |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Zoom UI scale up / down / reset to 100% (works from anywhere) |
| `Ctrl+Q` | Quit Resona completely (bypasses close-to-tray) |
| `Esc` | Dismiss full-screen artwork overlay or active popup |

## CLI Options

```text
resona [OPTIONS]

OPTIONS:
    --install                                                                       Register Resona as a native desktop app
    --uninstall                                                                     Remove desktop registration, shortcuts, and installed binary
    --screenshot <path>                                                             Render, save PNG screenshot, and exit
    --demo-view <home|explore|liked|playlists|playlist|guest|search|karaoke|artwork|watch|watch-idle|artist|auth|queue|lyrics-panel|settings|settings-<sound|app|account|keys|about>|bars>
                                                                                    Seed deterministic demo data for UI preview
                                                                                    (bars: every progress bar style on one page, for recordings)
    --demo-cover <indigo|emerald|amber|crimson|magenta|cyan|violet|black|silver|teal>
                                                                                    Select demo cover art palette
    --demo-scrub-hover                                                              Show hovered scrub knob & timestamp pill in demo mode
    --demo-reactive                                                                 Preview with the music-reactive visuals switched on
    --demo-scale <0.85..1.50>                                                       Override UI scale factor for screenshots & previews
    --demo-progress <paper|neon|stars|pixel|goth>
                                                                                    Select the style
    --demo-live <home|explore|liked|playlists|search=…|artist=…|list=…>
                                                                                    Screenshot of a real page instead of demo data
    --demo-record <out.mp4|out/%03d.png>                                            Render the artwork overlay to a video or stills (needs ffmpeg)
    --demo-audio <file.wav>                                                         16-bit WAV that drives the recording
    --demo-from <secs> / --demo-to <secs> / --demo-fps <n>                          Range and frame rate of the recording
    --demo-seek <0..1>                                                              Where in a longer song the recording pretends to start
    --demo-size <WxH>                                                               Window size for demos & recordings
    --demo-resolution <540p|720p|1080p|1440p|full>                                  Resolution of the 3D scenes in recordings
    --demo-update <version>                                                         Preview the update key as if this version was out
    --demo-seed <0..1>                                                              Always tell the same story (Paper, Neon, Stars, Pixel, Goth)
    -V, --version                                                                   Print version information
    -h, --help                                                                      Print help message
```
