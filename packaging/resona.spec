%global debug_package %{nil}

Name:           resona
Version:        0.4.3
Release:        1%{?dist}
Summary:        Native YouTube Music Studio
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
Resona is an ultra-low-overhead, pure-Rust native YouTube Music desktop client
with dynamic album theming, karaoke-synced lyrics, and native MPRIS media
controls — zero Electron, Chromium, or WebView overhead.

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
* Tue Dec 22 2026 Grinnazar <grinnazar@users.noreply.github.com> - 0.4.3-1
- Upgrade song, playlist, artist, and Explore quick-pick cards into floating 3D Windows-style tiles with deep 4-pass drop shadows, underside slab lip, lifted vertical studio lighting, and bright overhead Fluent specular rims
- Add physical Z-axis hover lift and tactile click depression with expanded shelf/grid shadow clearance across Discover, Explore, Search, Artist, and Playlists

* Mon Dec 21 2026 Grinnazar <grinnazar@users.noreply.github.com> - 0.4.2-1
- Add full-screen artwork overlay volume controls (Mute toggle, -/+ 5% buttons, interactive slider, live % readout, scroll-wheel support) and prominent circular Previous/Next skip-track buttons inside a sculpted glass control deck
- Fix Windows tray restore occasionally opening a tiny few-pixel or off-screen window by snapshotting healthy Win32 placement bounds, repairing collapsed/off-screen coordinates on restore, and enforcing a minimum 480x120 findable floor
- Redesign the Liked Songs heart vector icon with a symmetrical smooth cubic-Bezier silhouette for both outlined and filled states
- Add multi-layer Obsidian Studio depth across the UI (feathered drop shadows, directional vertical surface gradients, top specular catchlights, recessed control wells, etched dividers, cast panel edge shadows, and artwork sheen borders) with zero idle CPU overhead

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
