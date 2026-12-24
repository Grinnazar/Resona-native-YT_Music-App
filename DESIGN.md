---
name: "Resona — Obsidian Studio"
description: "Tactile dark minimalism and soft skeuomorphism for the Resona native music studio, featuring a seamless full-viewport reactive obsidian canvas, floating 3D chrome panels, dynamic album-art tinting, machined keycaps, and recessed hardware grooves."
---

# Resona — Design System ("Obsidian Studio")

## 1. Visual Style & Aesthetic

- **Theme**: Obsidian Studio — Tactile Dark Minimalism / Soft Skeuomorphism with Adaptive Album-Art Color Tinting and Dark Glassmorphism overlays (inspired by Apple Pro Apps, Linear, and studio audio hardware).
- **Depth Philosophy**: Layered Z-planes floating over one continuous full-viewport ambient background — never flat, no hard panel separator seams.
- **Full-Viewport Recessed Canvas (lowest)**: Deep obsidian `#0D0E12` (AMOLED Pitch Black: `#000000`) painted across the entire window with a continuous top-down album-color radial ambient wash (modulated by real-time audio bass/RMS energy when music-reactive animations are enabled).
- **Floating 3D Chrome Panels (mid)**: Left sidebar (`224px`), bottom player dock (`86px`), Up Next Queue drawer (`250–340px`), and Karaoke side panel (`260–356px`) float cleanly over the seamless canvas (`r=16px`, vertical `#1A1D25` → `#13151B` gradient, feathered shadow, 2px dark underside slab lip `#07080A`, 1px `#363D4E` border, fading 1px top specular catchlight).
- **Floating 3D Cards & Machined Keycaps (high)**: Vertical `#232734` → `#1A1D25` studio gradient, multi-pass feathered drop shadow, 2px dark underside lip, crisp `#363D4E` border, and 1px fading white top specular catchlight. Cards lift `-4.5px` on hover and depress `+1.4px` on press; disabled keycaps flatten to subtle translucent surface without drop shadow.
- **Recessed Control Wells**: Dark inner-shaded hardware grooves (`#07080A` / `#0D0E12` blend with inner top shadow and faint bottom catchlight) for segmented switches, search inputs, toggle tracks, scrub bars, and volume faders.
- **Rotary Play/Pause Dial**: Circular brushed light-metallic dial (`#F4F5F7` → `#A2AAB9`) recessed inside a dark hardware well with subtle dynamic accent halo and dark obsidian icon (`#0E0F12`).
- **Anti-Aliased Fader Caps**: Hardware-feathered brushed-silver pill thumbs (`#DCE1EC` → `#F4F5F7`) with subtle top specular highlight and soft hover-only accent halo (no hard dark strokes).

## 2. Color Palette (Default: Obsidian Crimson + Dynamic Album Art)

- **Canvas**: `#0D0E12` (Pitch Black AMOLED preset: `#000000`)
- **Sidebar / Player Dock / Right Drawers**: `#13151B` (top highlight blended toward `#1A1D25`)
- **Card / Surface**: `#1A1D25`
- **Elevated / Hover Surface**: `#232734`
- **Border Subtle / Strong**: `#262B37` / `#363D4E`
- **Etched Underside Lip / Recessed Groove**: `#07080A`
- **Action Bright (Rotary Dial, Play All Pill)**: `#F4F5F7`
- **Primary Accent**: `#FF3B5C` (Hover: `#FF5C78`, Soft Tint: `#3B1620`) — dynamically adapts to active album art across 10 presets configured in Settings (Auto Album, Pitch Black AMOLED, Graphite Mono, Obsidian Crimson, Midnight Cobalt, Emerald Night, Warm Amber, Violet Synth, Rose Quartz, Teal Wave).
- **Text**: Primary `#F4F5F7`, Secondary `#A2AAB9`, Muted `#6B7487`, Dark Ink on Bright Accent `#0E0F12`.
- **Semantic**: Warning `#FBBF24`, Danger `#F87171`.

```yaml
colors:
  canvas: "#0D0E12"
  on-canvas: "#F4F5F7"
  canvas-amoled: "#000000"
  chrome: "#13151B"
  on-chrome: "#F4F5F7"
  surface: "#1A1D25"
  on-surface: "#F4F5F7"
  surface-elevated: "#232734"
  on-surface-elevated: "#F4F5F7"
  border-subtle: "#262B37"
  border-strong: "#363D4E"
  etched-dark: "#07080A"
  primary: "#FF3B5C"
  on-primary: "#FFFFFF"
  primary-hover: "#FF5C78"
  on-primary-hover: "#FFFFFF"
  primary-soft: "#3B1620"
  on-primary-soft: "#F4F5F7"
  action-bright: "#F4F5F7"
  on-action-bright: "#0E0F12"
  text-primary: "#F4F5F7"
  text-secondary: "#A2AAB9"
  text-muted: "#6B7487"
  ink-dark: "#0E0F12"
  warning: "#FBBF24"
  on-warning: "#0E0F12"
  danger: "#F87171"
  on-danger: "#0E0F12"
```

## 3. Typography

- **UI Sans-Serif**: System proportional sans (`Inter` / Segoe UI / SF Pro equivalent with automatic system Unicode fallbacks).
- **Monospace**: `JetBrains Mono` / system monospace for playback timestamps (`1:02 / 4:03`), volume percentages (`82%`), keyboard shortcut hints (`Ctrl+F`, `L`, `Ctrl+,`), queue counts, and version badges.
- **Scale**:
  - Hero Title: `28–30px` Bold (`#F4F5F7`)
  - Page Title: `25px` Bold (`#F4F5F7`)
  - Section Header: `18–20px` Bold + muted item count (`12px`)
  - Card / Track Title: `13.5px` SemiBold
  - Body / Subtitle / Artist: `12–13px` Regular (`#A2AAB9`)
  - Section Caption / Badge: `10.5–11px` Bold uppercase (`#6B7487`)

```yaml
typography:
  hero-title:
    fontFamily: "Inter"
    fontSize: 30px
    fontWeight: 700
    lineHeight: 36px
    letterSpacing: -0.5px
  page-title:
    fontFamily: "Inter"
    fontSize: 25px
    fontWeight: 700
    lineHeight: 32px
    letterSpacing: -0.4px
  section-header:
    fontFamily: "Inter"
    fontSize: 19px
    fontWeight: 700
    lineHeight: 24px
    letterSpacing: -0.2px
  card-title:
    fontFamily: "Inter"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 20px
  body-md:
    fontFamily: "Inter"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 18px
  body-sm:
    fontFamily: "Inter"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
  label-sm:
    fontFamily: "Inter"
    fontSize: 11px
    fontWeight: 700
    lineHeight: 14px
    letterSpacing: 0.8px
  mono-xs:
    fontFamily: "JetBrains Mono"
    fontSize: 11px
    fontWeight: 500
    lineHeight: 14px
```

## 4. Layout & Screens (Default Desktop: 1280×760)

- **Floating Left Sidebar (`224px`, collapsible with 220ms slide/fade)**:
  - Top: Clickable Resona Obsidian Studio logo (`28×28`, `r=7`, navigates to Discover → Home) + `Resona / STUDIO` + Hide Menu machined keycap (`Tab`).
  - Nav Groups: `LIBRARY` (Discover, Liked Songs, Playlists, Search `Ctrl+F`), `NOW PLAYING` (Karaoke Lyrics `L`, Up Next Queue `Q`), `SYSTEM` (Settings `Ctrl+,`).
  - Bottom Pinned: 3D Account card, optional Install App button, and version/update strip (`Resona v1.0.0`). Theme Style lives exclusively in Settings.
- **Floating Bottom Player Dock (`86px` + scrub bar)**:
  - Top-edge recessed glowing scrub bar with smooth anti-aliased metallic fader cap and hover timestamp tooltip.
  - 3-Column Row: Left (`50×50` clickable album art, title + animated EQ bars, clickable artist links, machined Like/Dislike keycaps), Center (Shuffle, Prev, `40px` rotary Play/Pause dial in recessed well, Next, Repeat + monospace `pos / dur`), Right (Karaoke, Queue, Audio Output device picker, Mute, recessed glowing Volume fader).
- **Floating Right Drawers (220ms slide/fade from right edge)**:
  - Up Next Queue (`250–340px`) and Karaoke Side Panel (`260–356px`), floating on the same seamless canvas with machined header keycaps.
- **Main Content Views (`28px` horizontal / `20px` vertical margin)**:
  - **Discover (Home & Explore)**: Machined Back/Forward keycaps, Home/Explore recessed segmented switch, Refresh/Shuffle control, horizontal floating `168×228` media card shelves; Explore adds Mood/Genre chips, Spotlight hero card, and 2-column Quick-Pick tiles.
  - **Liked Songs**: Brushed-silver metallic Heart hero card + `Play All`, `Shuffle Play`, `Fetch All` (configurable 2K default limit), machined Refresh keycap, and `54px` track table.
  - **Playlists & Artist**: Dynamic album-gradient Hero cards, floating `168×232` cards, and track tables.
  - **Search**: Recessed 3D search input well, category filter rail, and result cards/rows.
  - **Karaoke Lyrics (Full Stage)**: Split layout with Now Playing focus card + synchronized lyrics sweep stage and `-0.25s / 0.0s / +0.25s` sync controls.
  - **Full-Screen Artwork Overlay**: Ambient dual-glow vignette, 3D metallic-bezel framed high-res square cover, reactive spectrum/dots, metadata, and Floating Obsidian Glass Control Deck (`r=18`) with scrub bar, machined transport row, and volume row.
  - **Metal Stage** (rock & metal tracks only): painted lava landscape behind the same overlay layout. Ink-outlined cut-out characters, embers `#FF8C1A`→`#FFDB66` on bruised purple `#3A3245`; the scene stays dim in quiet parts so the metadata and control deck keep their contrast.
  - **Settings**: 3D studio cards for Appearance (10 theme presets, UI scale, animations, music-reactive intensity), Window & System, Playback & Audio, Account & Storage, collapsible **Advanced Settings** (hidden by default; Liked Songs fetch limit & update checks), Shortcuts, and About.

```yaml
spacing:
  gutter-xs: 4px
  gutter-sm: 8px
  gutter-md: 16px
  gutter-lg: 24px
  gutter-xl: 32px
  margin-x: 28px
  margin-y: 20px
  sidebar-w: 224px
  player-h: 86px
  row-h: 54px
rounded:
  artwork-sm: 6px
  artwork: 8px
  badge: 11px
  card: 12px
  hero: 16px
  deck: 18px
  pill: 9999px
motion:
  card-lift: "180ms cubic-bezier(0.2, 0, 0, 1)"
  card-press: "90ms ease-out"
  drawer-slide: "220ms cubic-bezier(0.2, 0, 0, 1)"
  scrub-expand: "120ms ease-out"
```
