%global debug_package %{nil}

Name:           resona
Version:        2.0.0
Release:        1%{?dist}
Summary:        Fast native player for YouTube Music
License:        MIT
URL:            https://github.com/Grinnazar/yt-music-fast
ExclusiveArch:  x86_64

Source0:        resona-linux-x86_64
Source1:        resona.desktop
Source2:        resona.svg
Source3:        resona-256.png
Source4:        resona-64.png

Requires:       hicolor-icon-theme

%description
Resona is a small and fast desktop player for YouTube Music,
written in Rust, with colours taken from the cover, lyrics that follow the song,
and media keys. It uses no Electron, Chromium or WebView.

%prep
# Prebuilt release binary and assets are supplied directly via _sourcedir.

%build
# No-op: binary is built ahead of time with Cargo release profile.

%install
install -Dm0755 %{SOURCE0} %{buildroot}%{_bindir}/resona
install -Dm0644 %{SOURCE1} %{buildroot}%{_datadir}/applications/resona.desktop
install -Dm0644 %{SOURCE2} %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/resona.svg
install -Dm0644 %{SOURCE3} %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/resona.png
install -Dm0644 %{SOURCE4} %{buildroot}%{_datadir}/icons/hicolor/64x64/apps/resona.png

%files
%{_bindir}/resona
%{_datadir}/applications/resona.desktop
%{_datadir}/icons/hicolor/scalable/apps/resona.svg
%{_datadir}/icons/hicolor/256x256/apps/resona.png
%{_datadir}/icons/hicolor/64x64/apps/resona.png

%changelog
* Sat Jan 02 2027 Grinnazar <grinnazar@users.noreply.github.com> - 2.0.0-1
- One choice, "Style", for full view and the progress bar; change it in full view with the key in the corner or S
- Add a paper-cut warrior story for rock and metal in place of the metal stage
- Much smaller program: the large files of the styles are downloaded from GitHub the first time a style is chosen
- Calmer menu: the open page is a coloured tab, Liked songs and Playlists move, and one fader sets the effects
- A first start opens with a card for the sign-in
- "Load all" loads 500 liked songs unless another number is chosen in Settings -> App
- Skipped songs no longer stay in memory

* Wed Dec 30 2026 Grinnazar <grinnazar@users.noreply.github.com> - 1.2.2-1
- Start with no effects: the power knob in Settings -> Look stands on "Saver" until it is turned
- Redraw the whole interface, with settings in six tabs and one big power knob
- Add full-screen Stars and Neon stories, and "Hide controls" for the full-screen view
- Find lyrics more often and keep them on disk
- Ship the Windows program again and fix the Windows install script

* Sun Dec 27 2026 Grinnazar <grinnazar@users.noreply.github.com> - 1.2.1-1
- Add full-screen Pixel story: a pixel-art sea voyage for chiptune songs that follows the loudness, drums and notes of the song
- Add full-screen Goth story: a 3D graveyard night for goth / darkwave / emo songs
- Add "Pixel & Goth stories" toggle in Settings -> Appearance

* Sun Dec 27 2026 Grinnazar <grinnazar@users.noreply.github.com> - 1.2.0-1
- Rebuild all 10 custom progress bar styles as small living scenes with real physics (particle liquids, smoke, springs, strings) that follow the real spectrum, notes and drums of the song
- Add 3 progress bar styles: Pixel Sea (chiptune), Candle Fog (goth / darkwave / emo) and Jelly Candy (pop / K-pop / latin)
- Redraw the Metal Stage band and crowd: new singer, skeleton drummer and pit, simulated hair, and powers for guitar and microphone
- Pick volcano eruptions from the loudness of the whole song: one per song, sometimes two, and a second volcano that erupts along

* Thu Dec 24 2026 Grinnazar <grinnazar@users.noreply.github.com> - 1.1.3-1
- Add Metal Stage: a music-reactive volcano concert behind the full-screen artwork for rock & metal tracks
- Add "Metal stage" toggle in Settings -> Appearance
- Add --demo-record to render the full-screen artwork view for a WAV file into a video

* Thu Dec 24 2026 Grinnazar <grinnazar@users.noreply.github.com> - 1.1.2-1
- Fix square hover shadow clipping on Explore hero pill buttons (#11)
- Replace protruding straight top specular lines with rounded frame border highlights (#14)
- Add Save Playlist / Save Album button to save or remove collections in YouTube Music library (#15)

* Thu Dec 24 2026 Grinnazar <grinnazar@users.noreply.github.com> - 1.1.1-1
- Fix Audio Output popover positioning directly above the output button without shadow over buttons
- Add "Always use high-resolution images" option for medium+ artwork & banners
- Add cached iTunes + MusicBrainz music genre classifier for adaptive progress bars
- Fix custom music progress bar synchronization on track change, seek, pause, and focus restore

* Wed Dec 23 2026 Grinnazar <grinnazar@users.noreply.github.com> - 1.0.0-1
- Resona 1.0.0 Obsidian Studio release: seamless full-viewport reactive ambient background, floating 3D Queue & Karaoke overlay drawers with 220ms slide/fade animations, machined 3D keycaps, smooth hardware-anti-aliased fader caps, and recreated Obsidian Studio app logo
- Add Fetch All Liked Songs with configurable limit (default 2,000) and collapsible Advanced Settings card
- Preload next track HTTP stream, decoder, and initial PCM in the background for instant gapless track transitions
- Clickable sidebar Resona logo (navigates to Discover -> Home) and Tab shortcut to hide/show the sidebar

* Tue Dec 22 2026 Grinnazar <grinnazar@users.noreply.github.com> - 0.5.1-1
- Fix a re-entrant egui::Context write-lock deadlock in WindowWakeTarget::verify_visible_window_size on Linux Wayland startup when inner_rect is None on the first frame

* Tue Dec 22 2026 Grinnazar <grinnazar@users.noreply.github.com> - 0.5.0-1
- Transform Resona with the Obsidian Studio floating 3D dark aesthetic: floating rounded sidebar and bottom player dock, machined squircle keycaps, glowing recessed faders, rotary Play/Pause dial, and clean borderless navigation/action buttons
- Add Hide / Show Menu sidebar toggle (Ctrl+B) persisted in settings.json for extra workspace
- Add 10 genre-adaptive animated 2.5D unclipped progress bar styles (Botanical Vine, Silent Piano, Molten Lava, Electric Spark, Liquid Water, Vacuum Tube, Hydraulic 808, Neon Horizon, Firefly Trail, Starlight Constellation) across the bottom dock and fullscreen control deck
- Upgrade Full-Screen Now Playing with a Floating Obsidian Glass Control Deck including recessed volume fader and +/- keycaps

* Fri Dec 18 2026 Grinnazar <grinnazar@users.noreply.github.com> - 0.4.1-1
- Fix full-screen song artwork overlay clipping the bottom transport controls on scaled/shorter Linux viewports by zeroing vertical item spacing, measuring actual rendered text heights, and reserving adaptive top/bottom margins and reactive bounce clearance
- Center the artwork overlay artist line, scrub bar timestamps/rail, and transport button row accurately across Latin and Cyrillic/fallback fonts, and expand the opaque backdrop by 1 px to avoid fractional-DPI edge seams

* Thu Dec 17 2026 Grinnazar <grinnazar@users.noreply.github.com> - 0.4.0-1
- Make the system tray icon on-demand: hidden while Resona is open or minimized, shown only when closing to tray, and removed immediately on restore
- Add live per-app audio output device switching (player-bar popover and Settings -> Playback & Audio) via libpulse on Linux and cpal on Windows, leaving the OS default untouched, with remembered selection and automatic System Default fallback
- Redesign Explore / Discover with auto-detected region (plus optional country override), Shuffle, colored Mood & Genre chips, Featured Spotlight hero card, 2-column quick-pick grid, fresh Liked Songs radio picks, rare local/global charts, and persistent deduplication history
- Add full-screen song artwork overlay on clicking the player-bar or Karaoke cover art with on-demand 1024x1024 artwork, minimal track metadata, compact scrub bar, and playback/like controls (Esc to dismiss)
- Add opt-in music-reactive playback animations (Off by default) with Subtle, Dynamic, and Vivid intensity levels driven by a lock-free PCM analyzer, strictly paused when unfocused, minimized, hidden, paused, or muted

* Sun Dec 06 2026 Grinnazar <grinnazar@users.noreply.github.com> - 0.3.1-1
- Add cross-platform single-instance lock & foreground activation IPC so relaunching Resona wakes and focuses the running tray/window instance cleanly
- Cut first-song cold delay and track-switch playback latency (~55x faster) via base.js cipher slicer fix, persistent warm boa_engine JS worker + disk cache, proactive startup/next-track prefetching, progressive chunk-0 streaming, and warm audio output reuse
- Add optional UI Scale setting (85%-150%, presets 90%-150%, Ctrl++ / Ctrl+- / Ctrl+0 shortcuts) with high-scale layout polish

* Fri Dec 04 2026 Grinnazar <grinnazar@users.noreply.github.com> - 0.3.0-1
- Add Obsidian Studio Settings menu (Ctrl+,) with theme presets, audio quality selector, launch-at-login, autoplay radio, remembered volume, cache tools, and desktop integration controls
- Add cross-platform system tray & minimize-to-tray background playback (Linux StatusNotifierItem via ksni; Windows native tray-icon) with live media menu and Ctrl+Q explicit exit
- Add focus-gated playing equalizer and tasteful QoL micro-animations that pause to zero continuous repaints when unfocused, hidden, paused, or disabled

* Thu Dec 03 2026 Grinnazar <grinnazar@users.noreply.github.com> - 0.2.1-1
- Fix LOGIN_REQUIRED playback failures by resolving authenticated WEB_REMIX/TVHTML5/WEB_CREATOR streams with pure-Rust base.js cipher execution
- Wrap long error toasts cleanly and invalidate stream caches on sign-in/sign-out

* Wed Dec 02 2026 Grinnazar <grinnazar@users.noreply.github.com> - 0.2.0-1
- Rebrand to Resona v0.2.0 with native desktop integration, dynamic album theming, and in-app updater
